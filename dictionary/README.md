# Compiling a Czech dictionary

This folder contains all the dictionaries used for creating the final dictionary used by the webapp and by mentat AI.

Sources for these dictionaries:

-   [Czech Wiktionary data](cs.wiktionary.org)
-   [Dictionary compiled by Jan Fiala available from PSPad website](http://www.pspad.com/files/dic/cz_dic.cab)
-   [Dictionary of allowed words consisting of 2 - 5 letters](http://www.deskovehry.info/pravidla/scrabble/slova-a.htm)
-   [Blex Klasik dictionary](https://scrabble.hrejsi.cz/pravidla/blex.htm)
-   [MorfFlex CZ 2.1](https://hdl.handle.net/11234/1-5833) by Jan Hajič, Jaroslava Hlaváčová, Marie Mikulová, Milan Straka and Barbora Štěpánková, licensed under [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/)

The final version is in the file combined.dic. Because it contains a selection from MorfFlex, it is under the same licence: not for commercial use.

It has two million words and is made by one program that takes a few minutes:

```bash
xz -dc czech-morfflex-2.1.tsv.xz | python3 build.py
```

-   All words of 2 - 5 letters from Blex Klasik are there.
-   MorfFlex adds all standard forms of the words that are in Blex or PSPad. Klasik knows mostly the first case, so "psem" or "domem" used to be missing. Names, abbreviations, interjections and archaic, dialect and vulgar words are not added. Neither are words spoken with "v" in front ("voženit").
-   Words that are only in PSPad are left out, because most of them are names and mistakes ("alberto", "krtkou"). Longer ones stay if Wiktionary has them too.

`combine.py` made the dictionary used in the thesis, just from Blex and PSPad. It writes to the same file.

After a change of the dictionary let the engine learn again, see [its README](../mentat/README.md).
