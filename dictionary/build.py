"""Makes combined.dic, the dictionary of the game.

    xz -dc czech-morfflex-2.1.tsv.xz | python3 build.py

MorfFlex (https://hdl.handle.net/11234/1-5833, CC BY-NC-SA 4.0) is a list of "lemma, tag, form".
It is made by rules, so it has every form of a word, but also millions of forms and words that
nobody uses. The other lists are the other way round: they have words that people use, but not all
of their forms, and in PSPad are also names and mistakes. So the dictionary has:

- all words of Blex Klasik, the list for competitions
- forms from MorfFlex, if another list knows the word
- longer words of PSPad that are missing in MorfFlex, if Wiktionary has them too

The specification of the tags is linked at https://ufal.mff.cuni.cz/morfflex
"""

import json
import re
import sys
from itertools import groupby

LETTERS = re.compile(r"[aábcčdďeéěfghiíjklmnňoóprřsštťuúůvxyýzž]{2,15}")
# nouns, adjectives, pronouns, numerals, verbs, adverbs, prepositions, conjunctions, particles
KINDS = set("NAPCVDRJT")
# verbs with -ť ("dělalť", "děláť")
OLD_VERBS = {"Vt", "Vq"}
# archaic, misspelt, dialect, vulgar
STYLES = re.compile(r"_,[ainv]")
# spoken with "v" in front: "voženit" is a variant of "oženit"
SPOKEN_V = re.compile(r"vo.*\(\^GC\*\*o")
NAMES = re.compile(r"_;[YSEGKRm]")
VOWEL = re.compile(r"[aáeéěiíoóuúůyý]")


def is_standard(tag):
    """The last character of a tag tells the style: nothing special or an equal variant. Verbs
    have more of them ("mluviti", "tekou")."""
    return tag[14] in "-1" or tag[:2] in ("Vf", "VB") and tag[14] in "23"


def forms(lines, capitals):
    for line in lines:
        lemma, tag, form = line.rstrip("\n").split("\t")
        if not is_standard(tag) or tag[0] not in KINDS or tag[:2] in OLD_VERBS:
            continue
        if not LETTERS.fullmatch(form):
            if form[0].isupper():
                capitals.add(form.lower())
            continue
        if STYLES.search(lemma) or NAMES.search(lemma):
            continue
        # an abbreviation ("vvn")
        if tag[4] == "X" and tag[0] == "N" and not VOWEL.search(form):
            continue
        # "dělals", "dělánas", "dělejmež"
        if tag[:2] in ("Vp", "Vs") and form[-1] == "s" or tag[:2] == "Vi" and form.endswith("ež"):
            continue
        yield lemma, tag, form


def group(tag):
    """Forms that are known together. Any verb can be negated, but not any noun, and not every
    adjective can be compared."""
    return tag[0] if tag[0] == "V" else tag[:2] + tag[9:11]


def read(path):
    with open(path, encoding="utf-8") as file:
        return set(file.read().split())


def main():
    blex = read("slovnik2-5.dic")
    pspad = read("pspad.dic")
    with open("wiktionary.json", encoding="utf-8") as file:
        wiktionary = set(json.load(file))

    known = blex | pspad
    capitals = set()
    found = set()
    for lemma, entries in groupby(forms(sys.stdin, capitals), key=lambda entry: entry[0]):
        groups = {}
        # PSPad doesn't count here, its "vožení" is from "vozit"
        others = blex if SPOKEN_V.match(lemma) else known
        for _, tag, form in entries:
            groups.setdefault(group(tag), set()).add(form)
        for members in groups.values():
            if not others.isdisjoint(members):
                found |= members
    # the short ones are mostly abbreviations, and Blex has all it allows
    rest = {w for w in pspad & wiktionary - capitals if len(w) > 5 and LETTERS.fullmatch(w)}
    words = blex | found | rest
    print(f"{len(words)} words, {len(words - found)} of them not in MorfFlex")
    with open("combined.dic", "w", encoding="utf-8") as file:
        file.writelines(word + "\n" for word in sorted(words))


main()
