//! Optional HTML previews from the same MIDI bytes offered for download.

use anyhow::{Context, Result, ensure};
use std::{fs, io::Read, path::Path, process::Command};

pub(crate) fn synthesize(midi: &[u8], soundfont: &Path) -> Result<Vec<u8>> {
    run(Command::new("fluidsynth"), midi, soundfont)
}

fn run(mut tool: Command, midi: &[u8], soundfont: &Path) -> Result<Vec<u8>> {
    let font = soundfont
        .canonicalize()
        .with_context(|| format!("opening SoundFont {}", soundfont.display()))?;
    ensure!(font.is_file(), "SoundFont must be a regular file");
    let mut header = [0; 12];
    fs::File::open(&font)?
        .read_exact(&mut header)
        .context("reading SoundFont header")?;
    ensure!(
        &header[..4] == b"RIFF" && &header[8..] == b"sfbk",
        "expected a SoundFont bank (SF2 or SF3)"
    );

    let scratch = tempfile::tempdir()?;
    let input = scratch.path().join("score.mid");
    let output = scratch.path().join("preview.wav");
    fs::write(&input, midi)?;
    let result = tool
        .args(["-ni", "-q", "-F"])
        .arg(&output)
        .args(["-T", "wav", "-O", "s16", "-r", "44100"])
        .arg(font)
        .arg(&input)
        .output()
        .context("starting FluidSynth")?;
    // FluidSynth can exit successfully and write a silent file after a bank load error.
    let log = String::from_utf8_lossy(&result.stderr);
    let failed = log.lines().any(|line| {
        let line = line.trim_start().to_ascii_lowercase();
        line.starts_with("fluidsynth: error:") || line.starts_with("fluidsynth: panic:")
    });
    ensure!(
        result.status.success() && !failed,
        "FluidSynth failed ({}): {}",
        result.status,
        log.trim()
    );
    let bytes = fs::read(output).context("reading FluidSynth WAV output")?;
    validate_wav(&bytes).context("invalid WAV preview")?;
    Ok(bytes)
}

// Check the requested PCM format, allowing padded ancillary chunks. Silence
// is legitimate for a rest-only score, so validate frames, not amplitudes.
fn validate_wav(wav: &[u8]) -> Result<()> {
    let (header, mut rest) = wav.split_at_checked(12).context("truncated RIFF header")?;
    ensure!(
        &header[..4] == b"RIFF" && &header[8..] == b"WAVE",
        "expected RIFF/WAVE"
    );
    ensure!(
        u32::from_le_bytes(header[4..8].try_into()?) as usize == wav.len() - 8,
        "wrong RIFF size"
    );
    let mut frame_size = None;
    let mut has_data = false;
    while !rest.is_empty() {
        let (chunk, body) = rest.split_at_checked(8).context("truncated chunk header")?;
        let size = u32::from_le_bytes(chunk[4..].try_into()?) as usize;
        let (data, tail) = body.split_at_checked(size).context("truncated chunk")?;
        rest = tail.get(size % 2..).context("missing chunk padding")?;
        match &chunk[..4] {
            b"fmt " => {
                ensure!(frame_size.is_none() && size >= 16, "invalid format chunk");
                let channels = u16::from_le_bytes([data[2], data[3]]);
                ensure!((1..=2).contains(&channels), "expected mono or stereo PCM");
                let align = channels * 2;
                ensure!(
                    data[..2] == 1u16.to_le_bytes()
                        && data[4..8] == 44100u32.to_le_bytes()
                        && data[8..12] == (44100 * u32::from(align)).to_le_bytes()
                        && data[12..14] == align.to_le_bytes()
                        && data[14..16] == 16u16.to_le_bytes(),
                    "expected 44.1 kHz 16-bit PCM"
                );
                frame_size = Some(usize::from(align));
            }
            b"data" => {
                let frame = frame_size.context("missing format before audio data")?;
                ensure!(
                    !has_data && size > 0 && size.is_multiple_of(frame),
                    "expected one chunk of complete frames"
                );
                has_data = true;
            }
            _ => {}
        }
    }
    ensure!(has_data, "no audio data");
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;

    fn wave() -> Vec<u8> {
        let mut bytes = b"RIFF\x32\0\0\0WAVEJUNK\x01\0\0\0x\0fmt \x10\0\0\0".to_vec();
        bytes.extend(b"\x01\0\x02\0\x44\xac\0\0\x10\xb1\x02\0\x04\0\x10\0");
        bytes.extend(b"data\x04\0\0\0\0\0\0\0");
        bytes
    }

    #[test]
    fn test_validate_wav_padded_metadata_and_silent_frame_ok() -> Result<()> {
        validate_wav(&wave())
    }

    #[test]
    fn test_validate_wav_malformed_headers_or_frames_rejected() {
        for index in [0, 4, 8, 16, 22, 26, 30, 32, 34, 38, 42, 44, 46, 50] {
            let mut bytes = wave();
            bytes[index] ^= 1;
            assert!(validate_wav(&bytes).is_err(), "offset {index}");
        }
        for length in 0..wave().len() {
            let mut bytes = wave();
            bytes.truncate(length);
            if length >= 12 {
                bytes[4..8].copy_from_slice(&((length - 8) as u32).to_le_bytes());
            }
            if length >= 54 {
                bytes[50..54].copy_from_slice(&((length - 54) as u32).to_le_bytes());
            }
            assert!(validate_wav(&bytes).is_err(), "length {length}");
        }
    }

    #[test]
    fn test_synthesize_non_bank_inputs_fail_before_launch() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let file = dir.path().join("test.sf2");
        assert!(synthesize(&[], dir.path()).is_err());
        assert!(synthesize(&[], &file).is_err());
        fs::write(&file, b"RIFF")?;
        assert!(synthesize(&[], &file).is_err());
        fs::write(&file, wave())?;
        assert!(synthesize(&[], &file).is_err());
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn test_synthesize_tool_status_diagnostics_and_output_checked() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let font = dir.path().join("bank with spaces.sf2");
        fs::write(&font, b"RIFF\x04\0\0\0sfbk")?;
        let sample = dir.path().join("valid.wav");
        fs::write(&sample, wave())?;
        let render = |script: &str| {
            let mut tool = Command::new("/bin/sh");
            tool.args(["-c", script, "test"]).env("WAV", &sample);
            run(tool, b"corrected midi", &font)
        };
        assert_eq!(
            render(
                r#"
            set -eu
            test "$1 $2 $3" = '-ni -q -F'
            test "$5 $6 $7 $8 $9 ${10}" = '-T wav -O s16 -r 44100'
            test -f "${11}"
            test "$(cat "${12}")" = 'corrected midi'
            echo 'fluidsynth: warning: ROM sample ignored' >&2
            cp "$WAV" "$4"
        "#
            )?,
            wave()
        );
        for script in [
            "exit 9",
            "exit 0",
            r#"echo bad > "$4""#,
            r#"cp "$WAV" "$4"; echo "fluidsynth: error: invalid bank" >&2"#,
            r#"cp "$WAV" "$4"; echo "fluidsynth: panic: failed" >&2"#,
        ] {
            assert!(render(script).is_err(), "{script}");
        }
        assert!(run(Command::new(dir.path().join("absent")), b"", &font).is_err());
        Ok(())
    }
}
