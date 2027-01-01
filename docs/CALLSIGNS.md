# Callsigns and Morse in CW MAN

`calls::generate(seed)` produces one synthetic uppercase practice call. The same
32-bit seed gives the same result on native and WebAssembly builds of this
version. Calls can repeat or match real stations by chance. The engine uses no
directory, licence records or network requests.

## What the trainer sends

The generator picks a row of `FAMILIES` in [calls.rs](../src/calls.rs), then
chooses a prefix, district digit and suffix length from that row. The mix gives
Asia-Pacific frequent coverage for practice. It does not estimate traffic on
any band. Three-letter suffixes skip initial Q to keep them distinct from
Q-codes. About 80% of calls are bare, 10% end in `/P`, 5% in `/M` and 5% in
`/QRP`.

| Practice area | Examples of formats |
| --- | --- |
| United States | One or two letters before the digit, including 1×2, 1×3, 2×1, 2×2 and 2×3 forms such as `W1AB`, `K0EDL`, `AA2B`, `NA4XY` and `KC3XYZ` |
| Singapore and Malaysia | `9V1` with two letters, `9M2/6/8` and `9W2/3/6/8` (slashes here list district choices) |
| Other Asia-Pacific | Japanese `JA`, `JH`, `7K` and related series, plus `HL`, `DS`, `BA`, `BD`, `BG`, `BV`, `VR2`, `VU`, `HS`, `E2`, `YB`, `YC`, `YD`, `DU`, `VK` and `ZL` |
| Europe | UK, Germany, France, Spain, Italy, Netherlands, Belgium, Austria, Finland, Sweden, Poland, Czechia and Switzerland |
| Other regions | Canadian `VE` and `VA`, South American `PY`, `LU`, `CX` and `CE`, and South African `ZS` |

## What the validator accepts

`calls::valid` checks a practice format. Input is case-insensitive ASCII without
spaces. A home call has a supported one- or two-character prefix, one district
digit and one to three letters. A prefix can itself contain a digit, as in
`9V1AB` or `E21ABC`. US checks include the K/N/W and AA–AL blocks, special
event 1×1 calls except X endings, and restrictions on 2×3 prefixes.
International checks include selected local district rules such as `9V1`,
`VR2` and `7K1` through `7K4`. The validator accepts more formats than the
generator uses, including `9V1ABC`, `2E0ABC` and `DL0ABC`.

A supported location can precede the home call, as in `9V1/K0EDL` or
`EA8/DL1ABC`. One optional ending may follow it, even after a location.
Accepted endings are `/P`, `/M`, `/MM`, `/AM`, `/A`, `/QRP` and a single district
digit such as `/4`. Examples include `VK3ALT/P` and `F/DL1ABC/P`.

Coverage is deliberately partial. The tables omit some allocations, unusual
event calls, long suffixes, stacked endings and trailing country designators.
A match cannot establish assignment, licence privileges, geographic accuracy
or whether a suffix is appropriate locally. CW MAN includes `/QRP` for copy
practice. The [IARU operating guide, section II.9 on CW](https://www.iaru-r1.org/wp-content/uploads/2021/01/Eth-operating-IARU-ENGLISH-version3-2010-amended-2021.pdf)
treats QRP as separate information.

## Morse conventions

A keyed slash is `-..-.`. The literal separator ` / ` in an encoded pattern
stands for a word gap. Whitespace collapses and decoding uses uppercase ASCII.
Unsupported input symbols and unknown mark groups yield a question mark.
The engine handles A–Z, digits, 18 punctuation marks and the joined forms
`<AR>`, `<SK>`, `<BT>`, `<KN>`, `<BK>`, `<AS>`, `<HH>` and `<SOS>`.
Plain `BK` and `KN` keep the space between letters. Brackets explicitly
request a single joined group in practice.

The marks for `+`, `=`, `(` and `&` also mean `<AR>`, `<BT>`, `<KN>` and
`<AS>` respectively. The decoder returns the bracketed forms. Compare encoded
patterns when grading either spelling.

## References

- The [ITU international call sign series](https://www.itu.int/gladapp/Allocation/CallSigns)
  and [ARRL DXCC list](https://www.arrl.org/files/file/DXCC/DXCC_Current.pdf)
  provide the allocation and amateur prefix references.
- [ARRL vanity call groups](https://www.arrl.org/vanity-call-signs) and
  [Part 97, section 97.3](https://www.arrl.org/part-97-text) describe US formats.
- [SARTS examples](https://www.sarts.org.sg/sarts-membership-list-2021/) and
  [Singapore IMDA visitor guidance](https://www.imda.gov.sg/-/media/imda/files/regulations-and-licensing/licensing/telecommunication/amateur-station/guideamateur.pdf)
  illustrate local and visiting calls. Malaysia's [MCMC allocation guidelines](https://www.mcmc.gov.my/skmmgovmy/media/General/pdf/Guideline-on-the-Allocation-of-Call-Sign-to-the-Amateur-Radio-Service.pdf)
  and [JARL's Japanese call areas](https://www.jarl.org/Japanese/5_Nyukai/qsl-sq.htm)
  inform district choices.
- [ITU-R M.1677-1](https://www.itu.int/rec/R-REC-M.1677-1-200910-I/)
  supplies the international Morse baseline. The trainer adds common
  punctuation and joined practice forms. The [IARU operating guide](https://www.iaru-r1.org/wp-content/uploads/2021/01/Eth-operating-IARU-ENGLISH-version3-2010-amended-2021.pdf)
  discusses the on-air distinction between abbreviations and prosigns.
