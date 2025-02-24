### Here's the derivation of data from http://www.deskovehry.info/pravidla/scrabble/slova-a.htm to http://www.deskovehry.info/pravidla/scrabble/slova-z.htm
### The source contains words of lengths 2 - 5. It's source is the Blex Klasik dictionary.

pasted_words_file = "slovnik2-5_pasted.txt"
result_file = "slovnik2-5.dic"

# load files
with open(pasted_words_file, "r", encoding="utf8") as pasted_f:
    with open(result_file, "w", encoding="utf8") as result_f:
        lines = pasted_f.readlines()

        for line in lines:
            words = line.replace("\n", "").split(" ")

            for word in words:
                if len(word) < 2:
                    continue
                elif "q" in word:
                    continue
                elif "w" in word:
                    continue

                # write to result file
                result_f.write(word + "\n")
