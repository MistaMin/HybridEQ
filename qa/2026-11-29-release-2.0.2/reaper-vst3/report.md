# Plugin QA: VST3: HybridEQ

| Check | Status | Detail |
|---|---|---|
| loads | PASS | VST3: HybridEQ (OpenGrid), 51 parameters |
| finite output | PASS | peak -4.1 dBFS |
| not silent | PASS | rms -15.3 dBFS |
| deterministic render | PASS | repeat differs by -240.0 dB |
| editor opens | PASS | 1062x845, 0.1% animates by itself |
| every parameter changes the sound | PASS |  |
| every parameter is shown in the GUI | PASS |  |
| state survives save and reopen | PASS |  |
| editor reopens | PASS | 5 close/open cycles |

| # | Parameter | Context | Audio | Visual |
|---|---|---|---|---|
| 0 | Oversample |  | ok (-7.4 dB) | ok (4.005%) |
| 1 | Oversample Filter | Oversample=1 | ok (-5.1 dB) | ok (3.612%) |
| 2 | 2nd Harmonic |  | ok (-0.6 dB) | ok (2.292%) |
| 3 | 3rd Harmonic |  | ok (-8.8 dB) | ok (1.896%) |
| 4 | 4th Harmonic |  | ok (-10.8 dB) | ok (1.694%) |
| 5 | 5th Harmonic |  | ok (-13.6 dB) | ok (1.620%) |
| 6 | Low Cut Freq |  | ok (-3.7 dB) | ok (4.528%) |
| 7 | Low Cut Q |  | ok (3.1 dB) | ok (2.899%) |
| 8 | Low Cut Slope |  | ok (-8.3 dB) | ok (1.898%) |
| 9 | Low Cut Mode |  | ok (-8.3 dB) | ok (1.615%) |
| 10 | Low Cut Bypass |  | ok (-7.6 dB) | ok (2.057%) |
| 11 | High Cut Freq |  | ok (-4.6 dB) | ok (4.275%) |
| 12 | High Cut Q |  | ok (3.7 dB) | ok (2.094%) |
| 13 | High Cut Slope |  | ok (-21.8 dB) | ok (3.074%) |
| 14 | High Cut Mode |  | ok (-16.2 dB) | ok (1.433%) |
| 15 | High Cut Bypass |  | ok (-14.4 dB) | ok (2.028%) |
| 16 | Low Freq | Low Gain=1 | ok (1.0 dB) | ok (2.396%) |
| 17 | Low Gain |  | ok (0.6 dB) | ok (2.577%) |
| 18 | Low Type | Low Gain=1 | ok (-3.9 dB) | ok (9.509%) |
| 19 | Low Mode | Low Gain=1 | ok (0.9 dB) | ok (5.308%) |
| 20 | Low Band Bypass | random state 1 | CONDITIONAL (-7.4 dB) | ok (2.547%) |
| 21 | Mid 1 Freq | Mid 1 Gain=1 | ok (1.8 dB) | ok (3.122%) |
| 22 | Mid 1 Gain |  | ok (-0.0 dB) | ok (5.014%) |
| 23 | Mid 1 Q | Mid 1 Gain=1 | ok (0.9 dB) | ok (2.528%) |
| 24 | Mid 1 Type | Mid 1 Gain=1 | ok (-0.2 dB) | ok (8.356%) |
| 25 | Mid 1 Mode | Mid 1 Gain=1 | ok (2.3 dB) | ok (2.290%) |
| 26 | Mid 1 Bypass | random state 1 | CONDITIONAL (0.6 dB) | ok (4.560%) |
| 27 | Mid 2 Freq | Mid 2 Gain=1 | ok (2.6 dB) | ok (2.129%) |
| 28 | Mid 2 Gain |  | ok (0.8 dB) | ok (1.661%) |
| 29 | Mid 2 Q | Mid 2 Gain=1 | ok (0.6 dB) | ok (2.589%) |
| 30 | Mid 2 Type | Mid 2 Gain=1 | ok (0.6 dB) | ok (7.774%) |
| 31 | Mid 2 Mode | Mid 2 Gain=1 | ok (2.1 dB) | ok (1.661%) |
| 32 | Mid 2 Bypass | random state 1 | CONDITIONAL (-4.6 dB) | ok (4.628%) |
| 33 | High Freq | High Gain=1 | ok (1.9 dB) | ok (4.314%) |
| 34 | High Gain |  | ok (-1.3 dB) | ok (4.743%) |
| 35 | High Type | High Gain=1 | ok (-5.8 dB) | ok (9.253%) |
| 36 | High Mode | High Gain=1 | ok (-2.1 dB) | ok (3.403%) |
| 37 | High Band Bypass | random state 1 | CONDITIONAL (-29.6 dB) | ok (3.310%) |
| 38 | Preamp Type |  | ok (-6.2 dB) | ok (5.305%) |
| 39 | Preamp Pad |  | ok (-3.4 dB) | ok (1.645%) |
| 40 | Preamp Gain |  | ok (2.0 dB) | ok (4.947%) |
| 41 | Preamp Bypass |  | ok (-6.2 dB) | ok (3.432%) |
| 42 | Preamp Circuit |  | ok (-9.3 dB) | ok (4.114%) |
| 43 | Preamp HQ | Preamp Circuit=1 | ok (-2.8 dB) | ok (4.010%) |
| 44 | Output Gain |  | ok (-0.6 dB) | ok (2.321%) |
| 45 | Auto Gain |  | ok (-18.3 dB) | ok (3.458%) |
| 46 | Delta |  | ok (-3.5 dB) | ok (1.911%) |
| 47 | Bypass |  | ok (-2.4 dB) | ok (3.814%) |
| 48 | Bypass |  | ok (-2.4 dB) | ok (1.781%) |
| 49 | Wet |  | ok (-2.4 dB) | ok (1.988%) |
| 50 | Delta |  | ok (-3.5 dB) | ok (2.785%) |
