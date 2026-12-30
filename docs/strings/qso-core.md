# QSO engine copy

The shared web and iOS engine uses these drafts for feedback and simulated CW. Call signs, operators, references, reports and serial numbers are practice data. A generated call may coincide with a real station.

## Copy and sending feedback

- `All fields match`
- `Review {fields}` lists affected fields once, in transmission order, separated by commas. Labels are `spacing`, `your call sign`, `call sign`, `name`, `summit reference`, `park reference`, `serial number`, `first report`, `second report`, `report` or the transmitted word itself.
- `CALL? Review {fields}` requests a missing or incorrect call. Other sending errors use `AGN? Review {fields}`.
- `·` marks a missing character in either aligned line. Unrecognized non-ASCII input displays as `#`.
- `Type your copy first.`
- `Check your copy first.`
- `Continue to your reply.`
- `Send your reply.`
- `Contact complete`

## Input errors

- `Choose a QSO preset.`
- `Invalid QSO seed.`
- `Enter a valid call sign.`
- `Enter a name of up to 24 letters, digits, spaces or hyphens.`
- `Invalid QSO speed.`
- `Use at most 512 bytes of Morse text.`
- `Start a new contact.`
- `Unknown QSO action.`

## Repeats

`?`, `AGN`, `AGN?` and `RPT` request the original over. `QRS` repeats the current audio text 2 WPM slower down to 5 WPM. `QSZ` sends each word twice. A request can start with `PSE` and end with `K` or `BK`.

| Request | Partner response |
| --- | --- |
| `RPT CALL`, `CALL?`, `CALL AGN` | `DE {p} {p} K` |
| `RPT RST`, `RST?`, `RST AGN` | `UR {rst} {rst} BK` or `5NN 5NN BK` |
| `RPT NAME`, `NAME?`, `NAME AGN` | `NAME {op} {op} BK` |

A missing report or operator name triggers a repeat of the original over.

## Practice exchanges

`{p}` and `{op}` are the partner's call and name. `{me}` and `{name}` are the learner's call and name. `{place}` is the partner's location or activation reference. The four pairs of `{rst}` and `{reply}` are 579/559, 599/579, 559/569 and 569/589. Each preset has three scripts. The seed selects a script and varies the partner's suffix within a regional call format.

### POTA

The opening for the second and third scripts is `CQ POTA CQ POTA DE {p} {p} K`. The learner answers with `{me}`. The first script starts at the report, including the Nocturne example at seed zero.

| Partner | Learner | Closing |
| --- | --- | --- |
| `{me} DE {p} UR {rst} {rst} IN {place} NAME {op} BK` | `R TU UR {reply} {reply} NAME {name} BK` | `TU 73 E E` |
| `{me} TNX FER CALL UR {rst} REF {place} BK` | `TU UR {reply} {reply} 73 BK` | `TU 73 QRZ POTA DE {p} K` |
| `{me} UR {rst} {rst} POTA {place} OP {op} K` | `R {op} UR {reply} TU FER PARK 73 K` | `73 GL DE {p} K` |

Partner profiles include VK3ALT/P PETE AU-0123, W4BQN/P JO US-2841, G4NVT/P ANN GB-1084, JA2VFL/P KEI JP-0147 and VE3JDM/P DAN CA-0325.

### SOTA

The learner answers each CQ with `{me}`. The closing is `TU 73 DE {p} QRZ SOTA K`.

| CQ | Partner | Learner |
| --- | --- | --- |
| `CQ SOTA DE {p} {p} K` | `{me} DE {p} UR {rst} SOTA {place} BK` | `R UR {reply} {reply} TU 73 BK` |
| `CQ CQ SOTA DE {p} SOTA {place} K` | `{me} GM UR {rst} {rst} FM {place} OP {op} K` | `R GM {op} UR {reply} 73 K` |
| `CQ SOTA CQ SOTA DE {p} QRP K` | `{me} {rst} {rst} REF {place} {place} BK` | `TU {reply} {reply} GL 73 BK` |

Partner profiles include W7JVR/P SAM W7W/LC-021, G3QVL/P PAT G/LD-003, DL2KVT/P JAN DL/AL-041, JA1FQR/P AKI JA/KN-006 and VK2TMW/P MAX VK2/CT-032.

### Contest

- `CQ TEST DE {p} {p} K`, `TEST {p} {p} TEST` or `CQ CQ TEST {p} K`
- `{me}`
- `{me} 5NN {sent}`
- `R 5NN {own}`
- `TU {p} TEST`

The partner comes from the shared callsign generator. Both serials use three digits with T for zero.

### SKCC

- `CQ SKCC DE {p} {p} K` and `{p} DE {me} K`
- `{me} DE {p} UR {rst} {rst} {info} K` and `R {op} UR {reply} {reply} NAME {name} K`
- `R {name} {extra}USING {key} BK` and `TNX {op} SKCC NONE 73 DE {me} K`
- `73 {name} DE {p} <SK>`

| Info | Extra | Key |
| --- | --- | --- |
| `NAME {op} {op} QTH {place}` | `SKCC {number} {number} ` | `STRAIGHT KEY` |
| `QTH {place} {place} OP {op}` | `SKCC {number} {number} ` | `BUG` |
| `OP {op} QTH {place} SKCC {number}` | Omitted | `COOTIE` |

Partner profiles include K2JRW AL NY, VE7BML SUE BC, G4PMJ IAN UK, N5QTR LEE TX and W8JMH JIM OH. The learner practices as a nonmember at up to 12 WPM.

### Ragchew and Singapore / Asia-Pacific 20 m

| Ragchew CQ | 20 m CQ | Introduction |
| --- | --- | --- |
| `CQ CQ CQ DE {p} {p} K` | `CQ CQ 20M DE {p} {p} K` | `GM UR RST {rst} {rst} NAME {op} QTH {place}` |
| `CQ CQ DE {p} {p} {p} K` | `CQ DX CQ DX DE {p} {p} K` | `TNX FER CALL UR {rst} QTH {place} OP {op}` |
| `CQ DE {p} CQ DE {p} K` | `CQ 20M CQ 20M DE {p} K` | `GE UR {rst} {rst} NAME {op} {op} IN {place}` |

- `{p} DE {me} {me} K`
- `{me} DE {p} {intro} K` and `R {op} UR {reply} {reply} NAME {name} BK`
- `R {name} {chat} BK` and `{answer} BK`
- `TNX FER QSO {name} 73 {me} DE {p} K` and `73 {op} {p} DE {me} K`
- `73 DE {p} <SK>` or `TU 73 E E`

| Chat | Answer |
| --- | --- |
| `RIG 50W ANT DIPOLE HW` | `R RIG 5W ANT WIRE` |
| `WX SUNNY TEMP 21C HW` | `WX CLOUDY HR` |
| `PWR 5W ANT LOOP HW` | `FB QRP RIG 50W` |
| `20M OPEN TO JA SIGS FB` | `FB ON 20M` |
| `QSB ON 20M RIG 50W VERT` | `R QSB HR TOO` |
| `20M QUIET ANT YAGI PWR 100W` | `FB SIG ON 20M` |

Ragchew profiles include N7JMQ BOB BOISE, DL3JMK EVA BERLIN, G4KMT TOM YORK, JA1VNT YUI TOKYO and VE3TML KAY OTTAWA.

20 m profiles include 9V1QJ LIN SINGAPORE, JA3BTQ KEN OSAKA, VK6LPD KIM PERTH, 9V1MV MEI SINGAPORE and ZL1JMV BEN AUCKLAND.
