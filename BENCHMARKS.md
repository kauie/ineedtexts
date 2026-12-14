# ineedtexts 1.0.0 speech checks

Word error rate measures substitutions, deletions and insertions divided by reference words. Lower is better. The harness compares finalized text after lowercasing and removing punctuation. It does not score punctuation, capitalization or the quality of unfinished drafts.

| Recordings | Reference words | Low-end | Balanced | Ultra |
|---|---:|---:|---:|---:|
| Original 16 accent clips | 1,104 | 6.16% | 5.62% | 4.53% |
| Additional 12 accent clips | 828 | 5.19% | 3.99% | 4.59% |
| 24 LibriSpeech clips | 475 | 3.58% | 3.37% | 1.47% |
| All 52 clips | 2,407 | 5.32% | 4.61% | 3.95% |

Compared with development build 0.3.0 on the same clips, Low-end stayed at 128 word errors. Balanced went from 128 to 111, and Ultra from 101 to 95. Ultra scored best overall. Balanced had five fewer errors than Ultra on the second accent set.

Balanced and Ultra now compare four alternative word sequences for drafts. Balanced also waits through more brief pauses. Ultra keeps its existing Parakeet v2 final decoder and uses the smaller model to double-check isolated, faint one-word results. This can suppress real quiet speech. A follow-up test retained an English question attenuated to 2.5% amplitude after a louder statement.

| 28-second paced replay | Low-end | Balanced | Ultra |
|---|---:|---:|---:|
| Nonempty draft updates | 17 | 36 | 44 |
| First draft in seconds | 1.46 | 1.46 | 1.52 |
| Average CPU | 1.5% | 3.8% | 5.6% |
| Peak sampled working set | 307 MiB | 318 MiB | 1,105 MiB |

These recognition processes ran concurrently on a Ryzen 5 5600G, without the desktop UI. The sample was the first accent clip. First-draft timing starts at playback and excludes loading the models. CPU and memory depend on hardware and the length of uninterrupted speech.

The same clips informed tuning, so these are development results, not independent accuracy estimates. No transcript-specific rules or reference text were supplied to the recognizers.

[Speech Accent Archive](https://huggingface.co/datasets/utkarsh-mujumdar/speech_accent_archive_dataset) rows used for the original set were 0, 40, 150, 210, 300, 450, 910, 1050, 1170, 1310, 1440, 1550, 1690, 1810, 1950 and 2050. Additional rows were 27, 109, 233, 330, 569, 814, 963, 1028, 1200, 1482, 1633 and 1890. Speakers read a common passage. [LibriSpeech](https://huggingface.co/datasets/openslr/librispeech_asr) used the first 24 rows of other/test. Audio was converted to mono 16 kHz signed PCM16. The accuracy harness replays samples faster than real time, bypassing Windows capture. Test recordings are not distributed.

These results cannot predict an individual class. Overlapping voices, medical or technical names, poor audio and a speaker's accent can change the error rate substantially.

