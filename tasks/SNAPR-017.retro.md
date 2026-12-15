# SNAPR-017 retro

| What went wrong | Real cause | Caught by | Fix |
|---|---|---|---|
| Chosen tab's plate and "ears" were invisible; yellow blocks hid their text | egui draws into an sRGB target, so low-alpha white blends in linear light and all but vanishes | Looking at offscreen pictures; every unit test had passed | Solid colours, plus `theme_contrast_` over the real pairs |
| Title bar and body showed a seam once Mica was on | The caption had been reset to the Windows default colour | Picture of a real window | Caption keeps the window's solid fill |
| The Record live preview from the picked design was nearly skipped | It was in the direction file but in no requirement | Re-reading the direction against the pictures | Built; design features belong in requirements |
| DoD check 0 cannot pass while the owner uses the app | The check needs the owner's app closed | run-dod | Ask the owner to quit it, then run once more |

Proposals: the ignored `settings_pictures` test is the way to look at every tab without launching
the app; later UI contracts should require its pictures as evidence. Contracts for a picked design
should list each element of the board that must ship.
