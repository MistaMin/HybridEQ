# Plugin QA: CLAP: HybridEQ

| Check | Status | Detail |
|---|---|---|
| loads | PASS | CLAP: HybridEQ (OpenGrid), 50 parameters |
| finite output | PASS | peak -4.1 dBFS |
| not silent | PASS | rms -15.3 dBFS |
| deterministic render | PASS | repeat differs by -240.0 dB |
| editor opens | PASS | 1062x845, 0.2% animates by itself |
| every parameter changes the sound | PASS |  |
| every parameter is shown in the GUI | PASS |  |
| state survives save and reopen | PASS |  |
| editor reopens | PASS | 5 close/open cycles |

| # | Parameter | Context | Audio | Visual |
|---|---|---|---|---|
| 0 | Oversample |  | ok (-2.4 dB) | ok (4.178%) |
| 1 | Oversample Filter | Oversample=1 | ok (-2.5 dB) | ok (4.060%) |
| 2 | 2nd Harmonic |  | ok (-1.5 dB) | ok (3.533%) |
| 3 | 3rd Harmonic |  | ok (-8.8 dB) | ok (2.960%) |
| 4 | 4th Harmonic |  | ok (-10.8 dB) | ok (2.317%) |
| 5 | 5th Harmonic |  | ok (-13.6 dB) | ok (0.968%) |
| 6 | Low Cut Freq |  | ok (-3.7 dB) | ok (4.535%) |
| 7 | Low Cut Q |  | ok (3.1 dB) | ok (2.627%) |
| 8 | Low Cut Slope |  | ok (-8.3 dB) | ok (2.743%) |
| 9 | Low Cut Mode |  | ok (-8.3 dB) | ok (1.559%) |
| 10 | Low Cut Bypass |  | ok (-7.6 dB) | ok (2.010%) |
| 11 | High Cut Freq |  | ok (-4.6 dB) | ok (1.565%) |
| 12 | High Cut Q |  | ok (3.7 dB) | ok (2.264%) |
| 13 | High Cut Slope |  | ok (-21.8 dB) | ok (1.925%) |
| 14 | High Cut Mode |  | ok (-16.2 dB) | ok (2.973%) |
| 15 | High Cut Bypass |  | ok (-14.4 dB) | ok (2.432%) |
| 16 | Low Freq | Low Gain=1 | ok (1.0 dB) | ok (5.934%) |
| 17 | Low Gain |  | ok (0.6 dB) | ok (4.319%) |
| 18 | Low Type | Low Gain=1 | ok (-3.9 dB) | ok (10.160%) |
| 19 | Low Mode | Low Gain=1 | ok (0.9 dB) | ok (3.989%) |
| 20 | Low Band Bypass | random state 1 | CONDITIONAL (-7.4 dB) | ok (2.061%) |
| 21 | Mid 1 Freq | Mid 1 Gain=1 | ok (1.8 dB) | ok (2.132%) |
| 22 | Mid 1 Gain |  | ok (-0.0 dB) | ok (2.048%) |
| 23 | Mid 1 Q | Mid 1 Gain=1 | ok (0.9 dB) | ok (1.717%) |
| 24 | Mid 1 Type | Mid 1 Gain=1 | ok (-0.2 dB) | ok (9.842%) |
| 25 | Mid 1 Mode | Mid 1 Gain=1 | ok (2.3 dB) | ok (1.925%) |
| 26 | Mid 1 Bypass | random state 1 | CONDITIONAL (0.6 dB) | ok (2.282%) |
| 27 | Mid 2 Freq | Mid 2 Gain=1 | ok (2.6 dB) | ok (1.901%) |
| 28 | Mid 2 Gain |  | ok (0.8 dB) | ok (3.898%) |
| 29 | Mid 2 Q | Mid 2 Gain=1 | ok (0.6 dB) | ok (2.313%) |
| 30 | Mid 2 Type | Mid 2 Gain=1 | ok (0.6 dB) | ok (9.670%) |
| 31 | Mid 2 Mode | Mid 2 Gain=1 | ok (2.1 dB) | ok (1.680%) |
| 32 | Mid 2 Bypass | random state 1 | CONDITIONAL (-4.6 dB) | ok (2.428%) |
| 33 | High Freq | High Gain=1 | ok (1.9 dB) | ok (1.690%) |
| 34 | High Gain |  | ok (-1.3 dB) | ok (2.097%) |
| 35 | High Type | High Gain=1 | ok (-5.8 dB) | ok (9.137%) |
| 36 | High Mode | High Gain=1 | ok (-2.1 dB) | ok (4.070%) |
| 37 | High Band Bypass | random state 1 | CONDITIONAL (-29.6 dB) | ok (4.099%) |
| 38 | Preamp Type |  | ok (-6.2 dB) | ok (5.226%) |
| 39 | Preamp Pad |  | ok (-3.4 dB) | ok (2.269%) |
| 40 | Preamp Gain |  | ok (2.0 dB) | ok (3.869%) |
| 41 | Preamp Bypass |  | ok (-6.2 dB) | ok (3.251%) |
| 42 | Preamp Circuit |  | ok (-2.4 dB) | ok (4.772%) |
| 43 | Preamp HQ | Preamp Circuit=1 | ok (-2.7 dB) | ok (4.936%) |
| 44 | Output Gain |  | ok (-0.6 dB) | ok (5.958%) |
| 45 | Auto Gain |  | ok (-18.3 dB) | ok (4.155%) |
| 46 | Delta |  | ok (-3.5 dB) | ok (3.258%) |
| 47 | Bypass |  | ok (-2.4 dB) | ok (1.372%) |
| 48 | Wet |  | ok (-2.4 dB) | ok (2.733%) |
| 49 | Delta |  | ok (-3.5 dB) | ok (1.582%) |
