# Four notes, three fourths

Play D⟨4⟩ one note at a time, then sound all four notes together.

```fermata,caption:"Three fourths stacked above D.",alt-text:"D4, G4, C5 and F5 in ascending fourths, then together"
(score (part :piano
  (measure (time 4 4) (clef :treble)
    (note D4 :q) (note G4 :q) (note C5 :q) (note F5 :q))
  (measure (chord (D4 G4 C5 F5) :w))))
```

Which note do you find yourself singing over the chord? Try the passage again with that note sustained.
