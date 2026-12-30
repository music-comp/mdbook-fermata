use super::*;
use fermata::ir::{
    MusicDataElement, ScorePartwise,
    attributes::{KeyContent, Mode},
};
use midly::{MetaMessage, MidiMessage, TrackEventKind};

fn render_fixture(score: &str) -> Result<(String, Vec<u8>)> {
    let dir = tempfile::tempdir()?;
    engrave(
        score,
        &FenceOptions::default(),
        dir.path(),
        Path::new("index.md"),
        Renderer::Html,
        1,
    )?;
    let media = fs::read_dir(dir.path().join("fermata-media"))?
        .next()
        .context("missing score media")??
        .path();
    assert!(fs::read(media.join("page-1.png"))?.starts_with(b"\x89PNG\r\n\x1a\n"));
    Ok((
        fs::read_to_string(media.join("score.musicxml"))?,
        fs::read(media.join("score.mid"))?,
    ))
}

type XmlKey = (usize, usize, i8, Option<Mode>);

// Each entry records the measure and position in its music-data stream.
fn xml_keys(score: &ScorePartwise) -> Vec<Vec<XmlKey>> {
    score
        .parts
        .iter()
        .map(|part| {
            let mut keys = Vec::new();
            for (measure_index, measure) in part.measures.iter().enumerate() {
                for (position, item) in measure.content.iter().enumerate() {
                    if let MusicDataElement::Attributes(attributes) = item {
                        for key in &attributes.keys {
                            let KeyContent::Traditional(key) = &key.content else {
                                panic!("expected a traditional key");
                            };
                            keys.push((measure_index, position, key.fifths, key.mode));
                        }
                    }
                }
            }
            keys
        })
        .collect()
}

fn midi_keys(bytes: &[u8]) -> Result<Vec<Vec<(u32, i8, bool)>>> {
    let midi = midly::Smf::parse(bytes)?;
    Ok(midi
        .tracks
        .iter()
        .map(|track| {
            let mut time = 0;
            let mut keys = Vec::new();
            for event in track {
                time += event.delta.as_int();
                if let TrackEventKind::Meta(MetaMessage::KeySignature(fifths, minor)) = event.kind {
                    keys.push((time, fifths, minor));
                }
            }
            keys
        })
        .collect())
}

#[test]
fn test_xml_keys_preserve_declared_measures() -> Result<()> {
    for (score, expected) in [
        ("(score (part :piano (measure (note d4 :w))))", vec![]),
        (
            "(score (part :piano (measure (key c :major) (note c4 :w))))",
            vec![(0, 0, 0, Some(Mode::Major))],
        ),
        (
            "(score (part :piano (measure (key a :minor) (note a4 :w))))",
            vec![(0, 0, 0, Some(Mode::Minor))],
        ),
        (
            "(score (part :piano (measure (note d4 :w)) (measure (key g :major) (note g4 :w)) (measure (note g4 :w))))",
            vec![(1, 0, 1, Some(Mode::Major))],
        ),
    ] {
        let (xml, _) = render_fixture(score)?;
        let parsed = fermata::musicxml::parse(&xml)?;
        let keys = xml_keys(&parsed);
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0], expected, "{score}");
    }
    Ok(())
}

#[test]
fn test_midi_keys_preserve_declared_measures() -> Result<()> {
    for (score, expected) in [
        ("(score (part :piano (measure (note d4 :w))))", vec![]),
        (
            "(score (part :piano (measure (key c :major) (note c4 :w))))",
            vec![(0, 0, false)],
        ),
        (
            "(score (part :piano (measure (key a :minor) (note a4 :w))))",
            vec![(0, 0, true)],
        ),
        (
            "(score (part :piano (measure (note d4 :w)) (measure (key g :major) (note g4 :w)) (measure (note g4 :w))))",
            vec![(4, 1, false)],
        ),
    ] {
        let (_, bytes) = render_fixture(score)?;
        let midi = midly::Smf::parse(&bytes)?;
        let midly::Timing::Metrical(ppq) = midi.header.timing else {
            anyhow::bail!("expected metrical time");
        };
        let expected: Vec<_> = expected
            .into_iter()
            .map(|(quarters, fifths, minor)| (quarters * u32::from(ppq.as_int()), fifths, minor))
            .collect();
        let keys: Vec<_> = midi_keys(&bytes)?.into_iter().flatten().collect();
        assert_eq!(keys, expected, "{score}");
    }
    Ok(())
}

const PER_PART_SCORE: &str = "(score (part :piano (measure (key g :major) (note g4 :w)) (measure (note g4 :w))) (part :violin (measure (key a :minor) (note a4 :w)) (measure (key c :major) (note c5 :w))) (part :cello (measure (note d3 :w)) (measure (note d3 :w))))";

#[test]
fn test_xml_keys_remain_per_part() -> Result<()> {
    let (xml, _) = render_fixture(PER_PART_SCORE)?;
    let parsed = fermata::musicxml::parse(&xml)?;
    let keys = xml_keys(&parsed);
    assert_eq!(
        keys,
        [
            vec![(0, 0, 1, Some(Mode::Major))],
            vec![(0, 0, 0, Some(Mode::Minor)), (1, 0, 0, Some(Mode::Major))],
            vec![],
        ]
    );
    Ok(())
}

#[test]
fn test_midi_keys_remain_per_part() -> Result<()> {
    let (_, bytes) = render_fixture(PER_PART_SCORE)?;
    let midi = midly::Smf::parse(&bytes)?;
    let midly::Timing::Metrical(ppq) = midi.header.timing else {
        anyhow::bail!("expected metrical time");
    };
    // Identify each track by its first sounding pitch, independent of track order.
    let mut by_pitch = Vec::new();
    for (track, keys) in midi.tracks.iter().zip(midi_keys(&bytes)?) {
        let pitch = track.iter().find_map(|event| match event.kind {
            TrackEventKind::Midi {
                message: MidiMessage::NoteOn { key, vel },
                ..
            } if vel.as_int() > 0 => Some(key.as_int()),
            _ => None,
        });
        if let Some(pitch) = pitch {
            by_pitch.push((pitch, keys));
        } else {
            assert!(keys.is_empty());
        }
    }
    by_pitch.sort_by_key(|(pitch, _)| *pitch);
    assert_eq!(
        by_pitch,
        [
            (50, vec![]),
            (67, vec![(0, 1, false)]),
            (
                69,
                vec![(0, 0, true), (4 * u32::from(ppq.as_int()), 0, false)]
            ),
        ]
    );
    Ok(())
}

#[test]
fn test_triplet_xml_and_midi_preserve_one_quarter() -> Result<()> {
    use fermata::ir::NoteContent;
    let (xml, bytes) = render_fixture(
        "(score (part :piano (measure (time 1 4) (tuplet 3:2 (note c4 :8) (note d4 :8) (note e4 :8))) (measure (note f4 :q))))",
    )?;
    let score = fermata::musicxml::parse(&xml)?;
    let measure = &score.parts[0].measures[0];
    let divisions: Vec<_> = measure
        .content
        .iter()
        .filter_map(|item| match item {
            MusicDataElement::Attributes(a) => a.divisions,
            _ => None,
        })
        .collect();
    assert_eq!(divisions, [960]);
    let durations: Vec<_> = measure
        .content
        .iter()
        .filter_map(|item| match item {
            MusicDataElement::Note(note) => match note.content {
                NoteContent::Regular { duration, .. } => Some(duration),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(durations, [320, 320, 320]);
    let midi = midly::Smf::parse(&bytes)?;
    let midly::Timing::Metrical(ppq) = midi.header.timing else {
        anyhow::bail!("expected metrical time");
    };
    let mut attacks = Vec::new();
    let mut releases = Vec::new();
    for track in midi.tracks {
        let mut time = 0;
        for event in track {
            time += event.delta.as_int();
            match event.kind {
                TrackEventKind::Midi {
                    message: MidiMessage::NoteOn { key, vel },
                    ..
                } if vel.as_int() > 0 => attacks.push((time, key.as_int())),
                TrackEventKind::Midi {
                    message: MidiMessage::NoteOff { key, .. },
                    ..
                }
                | TrackEventKind::Midi {
                    message: MidiMessage::NoteOn { key, .. },
                    ..
                } => releases.push((time, key.as_int())),
                _ => {}
            }
        }
    }
    let beat = u32::from(ppq.as_int());
    assert_eq!(
        attacks,
        [(0, 60), (beat / 3, 62), (2 * beat / 3, 64), (beat, 65)]
    );
    // Native playback releases each note one tick before the next boundary.
    assert_eq!(
        releases,
        [
            (beat / 3 - 1, 60),
            (2 * beat / 3 - 1, 62),
            (beat - 1, 64),
            (2 * beat - 1, 65)
        ]
    );
    Ok(())
}

#[test]
#[ignore = "requires FluidSynth and FERMATA_SOUNDFONT"]
fn test_optional_audio_preview_has_wave_frames() -> Result<()> {
    ensure!(
        env::var_os("FERMATA_SOUNDFONT").is_some(),
        "set FERMATA_SOUNDFONT"
    );
    let dir = tempfile::tempdir()?;
    let markdown = engrave(
        "(score (part :piano (measure (note c4 :w))))",
        &FenceOptions {
            alt_text: Some("C <& \"quoted\" 'example'".into()),
            ..FenceOptions::default()
        },
        dir.path(),
        Path::new("index.md"),
        Renderer::Html,
        1,
    )?;
    assert!(markdown.contains("<audio"));
    assert!(
        markdown
            .contains("aria-label=\"Example 1: C &lt;&amp; &quot;quoted&quot; &#39;example&#39;\"")
    );
    let media = fs::read_dir(dir.path().join("fermata-media"))?
        .next()
        .context("missing media")??
        .path();
    let wave = fs::read(media.join("preview.wav"))?;
    assert_eq!(&wave[..4], b"RIFF");
    assert_eq!(&wave[8..12], b"WAVE");
    let mut pos = 12;
    let mut data_len = None;
    while pos + 8 <= wave.len() {
        let size = u32::from_le_bytes(wave[pos + 4..pos + 8].try_into()?) as usize;
        if &wave[pos..pos + 4] == b"data" {
            data_len = Some(size);
            break;
        }
        pos += 8 + size + (size % 2);
    }
    assert!(data_len.is_some_and(|size| size > 0 && pos + 8 + size <= wave.len()));
    Ok(())
}
