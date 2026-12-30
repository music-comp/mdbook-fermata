//! Verovio 6.5 writes the opening signature but skips subsequent keys.
//! Take bar starts from its performance timeline and declarations from the
//! same compiled score as the MusicXML. Leave note performance to Verovio.

use anyhow::{Context, Result, ensure};
use fermata::ir::{
    ScorePartwise,
    attributes::{KeyContent, Mode},
    measure::MusicDataElement as Item,
    note::NoteContent,
    part::Part,
};
use fermata::lang::defaults::DEFAULT_DIVISIONS;
use midly::{MetaMessage, Smf, Timing, Track, TrackEvent, TrackEventKind, num::u28};
use verovioxide::{Timemap, Toolkit};

pub(crate) fn render(toolkit: &Toolkit, score: &ScorePartwise) -> Result<Vec<u8>> {
    let bytes = toolkit.render_to_midi_bytes()?;
    let mut file = Smf::parse(&bytes).context("invalid MIDI export")?;
    let has_keys = score
        .parts
        .iter()
        .flat_map(|p| &p.measures)
        .flat_map(|m| &m.content)
        .any(|item| matches!(item, Item::Attributes(a) if !a.keys.is_empty()));
    if !has_keys {
        return Ok(bytes);
    }
    let Timing::Metrical(ppq) = file.header.timing else {
        anyhow::bail!("expected metrical MIDI for key changes");
    };
    // One conductor track followed by one instrument track per part.
    ensure!(
        file.tracks.len() == score.parts.len() + 1,
        "cannot map MIDI key signatures to parts"
    );
    let map = toolkit.render(Timemap::with_options().include_measures(true))?;
    let bars = measure_starts(&map)?;
    let expected = score
        .parts
        .iter()
        .map(|p| p.measures.len())
        .max()
        .unwrap_or(0);
    ensure!(
        bars.len() == expected,
        "cannot map MIDI key signatures to rendered measures"
    );
    for (part, track) in score.parts.iter().zip(file.tracks.iter_mut().skip(1)) {
        let keys = signatures(part, &bars, ppq.as_int())?;
        replace_keys(track, keys)?;
    }
    let mut out = Vec::with_capacity(bytes.len());
    file.write_std(&mut out)?;
    Ok(out)
}

fn measure_starts(map: &str) -> Result<Vec<f64>> {
    let events: Vec<serde_json::Value> = serde_json::from_str(map)?;
    events
        .iter()
        .filter(|e| e.get("measureOn").is_some())
        .map(|e| {
            e["qstamp"]
                .as_f64()
                .context("missing measure onset in Verovio timemap")
        })
        .collect()
}

type Signature = (u64, i8, bool);

fn signatures(part: &Part, bars: &[f64], ppq: u16) -> Result<Vec<Signature>> {
    let mut keys = Vec::new();
    for (measure, start) in part.measures.iter().zip(bars) {
        let mut cursor = 0_u64;
        for item in &measure.content {
            match item {
                Item::Note(note) => match &note.content {
                    NoteContent::Regular {
                        full_note,
                        duration,
                        ..
                    }
                    | NoteContent::Cue {
                        full_note,
                        duration,
                    } if !full_note.chord => cursor += duration,
                    _ => {}
                },
                Item::Forward(f) => cursor += f.duration,
                Item::Backup(b) => {
                    cursor = cursor
                        .checked_sub(b.duration)
                        .context("MIDI backup before measure")?
                }
                Item::Attributes(attrs) => {
                    for key in &attrs.keys {
                        let KeyContent::Traditional(k) = &key.content else {
                            continue;
                        };
                        // MIDI's key meta event only distinguishes major and minor.
                        let minor = match k.mode {
                            Some(Mode::Major | Mode::Ionian) => false,
                            Some(Mode::Minor | Mode::Aeolian) => true,
                            _ => continue,
                        };
                        ensure!(
                            (-7..=7).contains(&k.fifths),
                            "MIDI supports at most seven sharps or flats"
                        );
                        let quarters = start + cursor as f64 / f64::from(DEFAULT_DIVISIONS);
                        keys.push(((quarters * f64::from(ppq)).round() as u64, k.fifths, minor));
                    }
                }
                Item::Barline(_) | Item::Direction(_) => {}
            }
        }
    }
    keys.sort_by_key(|k| k.0);
    Ok(keys)
}

fn delta(ticks: u64) -> Result<u28> {
    u28::try_from(ticks.try_into()?).context("MIDI event delta exceeds 28 bits")
}

// Keep the original absolute ticks and relative order of non-key events.
// A final silent measure may put the last key after the last note-off.
fn replace_keys(track: &mut Track<'_>, keys: Vec<Signature>) -> Result<()> {
    let mut keys = keys.into_iter().peekable();
    let (mut tick, mut written) = (0, 0);
    let mut out = Vec::with_capacity(track.len() + keys.len());
    for event in track.iter() {
        tick += u64::from(event.delta.as_int());
        if matches!(
            event.kind,
            TrackEventKind::Meta(MetaMessage::KeySignature(..))
        ) {
            continue;
        }
        let end = matches!(event.kind, TrackEventKind::Meta(MetaMessage::EndOfTrack));
        while let Some((at, fifths, minor)) = keys.next_if(|k| end || k.0 <= tick) {
            out.push(TrackEvent {
                delta: delta(at - written)?,
                kind: TrackEventKind::Meta(MetaMessage::KeySignature(fifths, minor)),
            });
            written = at;
        }
        tick = tick.max(written);
        out.push(TrackEvent {
            delta: delta(tick - written)?,
            kind: event.kind,
        });
        written = tick;
    }
    ensure!(keys.len() == 0, "incomplete MIDI track for key signature");
    *track = out;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    type Performance<'a> = Vec<(usize, u64, TrackEventKind<'a>)>;
    fn timeline(bytes: &[u8]) -> (Vec<Signature>, Performance<'_>) {
        let file = Smf::parse(bytes).unwrap();
        let mut keys = Vec::new();
        let mut other = Vec::new();
        for (index, track) in file.tracks.into_iter().enumerate() {
            let mut tick = 0;
            for event in track {
                tick += u64::from(event.delta.as_int());
                if let TrackEventKind::Meta(MetaMessage::KeySignature(fifths, minor)) = event.kind {
                    assert_eq!(index, 1);
                    keys.push((tick, fifths, minor));
                } else {
                    other.push((index, tick, event.kind));
                }
            }
        }
        (keys, other)
    }

    fn score(body: &str) -> ScorePartwise {
        fermata::lang::compile_with_key_policy(
            &format!("(score (part :piano {body}))"),
            fermata::KeyPolicy::ExplicitOnly,
        )
        .unwrap()
    }

    #[test]
    fn test_render_restores_changes_preserving_performance() -> Result<()> {
        let mut toolkit = Toolkit::new()?;
        for (first, beats) in [
            ("(note d4 :q)", 1),
            ("(rest :w)", 4),
            ("(time 3 4) (note d4 :h.)", 3),
        ] {
            let ir = score(&format!(
                "(measure (key a :minor) {first}) (measure (time 4 4) (key g :major) (note g4 :w))"
            ));
            toolkit.load_data(&fermata::musicxml::emit(&ir)?)?;
            let native = toolkit.render_to_midi_bytes()?;
            let Timing::Metrical(ppq) = Smf::parse(&native)?.header.timing else {
                panic!("expected metrical timing")
            };
            let (before, performance) = timeline(&native);
            // Regression witness for the pinned Verovio 6.5.0 exporter.
            assert_eq!(before, [(0, 0, true)]);
            let bytes = render(&toolkit, &ir)?;
            let (keys, after) = timeline(&bytes);
            assert_eq!(
                keys,
                [(0, 0, true), (beats * u64::from(ppq.as_int()), 1, false)]
            );
            assert_eq!(after, performance);
        }
        Ok(())
    }

    #[test]
    fn test_render_chord_counts_once_and_modal_key_is_not_major() -> Result<()> {
        let mut toolkit = Toolkit::new()?;
        let ir =
            score("(measure (key d :dorian) (chord (d4 f4 a4) :h) (key c :major) (note c4 :h))");
        toolkit.load_data(&fermata::musicxml::emit(&ir)?)?;
        let bytes = render(&toolkit, &ir)?;
        let Timing::Metrical(ppq) = Smf::parse(&bytes)?.header.timing else {
            panic!("expected metrical timing")
        };
        assert_eq!(
            timeline(&bytes).0,
            [(2 * u64::from(ppq.as_int()), 0, false)]
        );
        Ok(())
    }

    #[test]
    fn test_render_ambiguous_tracks_or_measure_onsets_rejected() -> Result<()> {
        let mut toolkit = Toolkit::new()?;
        let mut ir = score("(measure (key g :major) (note d4 :w))");
        toolkit.load_data(&fermata::musicxml::emit(&ir)?)?;
        ir.parts.push(ir.parts[0].clone());
        assert!(
            render(&toolkit, &ir)
                .unwrap_err()
                .to_string()
                .contains("parts")
        );
        ir.parts.pop();
        let second = ir.parts[0].measures[0].clone();
        ir.parts[0].measures.push(second);
        assert!(
            render(&toolkit, &ir)
                .unwrap_err()
                .to_string()
                .contains("measures")
        );
        assert!(measure_starts(r#"[{"measureOn":"bar"}]"#).is_err());
        Ok(())
    }

    #[test]
    fn test_signatures_voice_motion_and_out_of_range_keys() -> Result<()> {
        use fermata::ir::voice::{Backup, Forward};
        let mut ir = score("(measure (note d4 :q) (key g :major) (note d4 :q))");
        let part = &mut ir.parts[0];
        let back = Item::Backup(Backup {
            duration: 960,
            editorial: Default::default(),
        });
        part.measures[0].content.insert(2, back.clone());
        part.measures[0].content.insert(
            3,
            Item::Forward(Forward {
                duration: 480,
                editorial: Default::default(),
                voice: None,
                staff: None,
            }),
        );
        assert_eq!(signatures(part, &[0.], 120)?, [(60, 1, false)]);
        part.measures[0].content.insert(0, back);
        assert!(signatures(part, &[0.], 120).is_err());
        let sharp = score("(measure (key g# :major) (note d4 :q))");
        assert!(signatures(&sharp.parts[0], &[0.], 120).is_err());
        Ok(())
    }

    #[test]
    fn test_replace_keys_trailing_silence_and_delta_bounds() -> Result<()> {
        let mut track = vec![TrackEvent {
            delta: 1.into(),
            kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
        }];
        replace_keys(&mut track, vec![(480, 1, false)])?;
        assert_eq!(track[0].delta.as_int(), 480);
        assert_eq!(track[1].delta.as_int(), 0);
        assert!(delta(1 << 28).is_err());
        assert!(replace_keys(&mut vec![], vec![(480, 1, false)]).is_err());
        Ok(())
    }
}
