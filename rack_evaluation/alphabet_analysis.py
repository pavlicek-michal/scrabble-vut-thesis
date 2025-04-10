class Letter:
    def __init__(self, letter, value, count):
        self.letter = letter
        self.value = value
        self.count = count

        self.in_dict = 0

    def increase_dict_occurence(self):
        self.in_dict += 1

    def __str__(self):
        return f"Letter('{self.letter}' value={self.value} count={self.count}, in_dict={self.in_dict})"


TOTAL_NUMBER_OF_TILES = 100
LETTERS = [
    Letter("A", 1, 5),
    Letter("B", 3, 2),
    Letter("C", 2, 3),
    Letter("D", 1, 3),
    Letter("E", 1, 5),
    Letter("F", 5, 1),
    Letter("G", 5, 1),
    Letter("H", 2, 3),
    Letter("I", 1, 4),
    Letter("J", 2, 2),
    Letter("K", 1, 3),
    Letter("L", 1, 3),
    Letter("M", 2, 3),
    Letter("N", 1, 5),
    Letter("O", 1, 6),
    Letter("P", 1, 3),
    Letter("R", 1, 3),
    Letter("S", 1, 4),
    Letter("T", 1, 4),
    Letter("U", 2, 3),
    Letter("V", 1, 4),
    Letter("X", 10, 1),
    Letter("Y", 2, 2),
    Letter("Z", 2, 2),
    Letter("Á", 2, 2),
    Letter("Č", 4, 1),
    Letter("Ď", 8, 1),
    Letter("É", 3, 2),
    Letter("Ě", 3, 2),
    Letter("Í", 2, 3),
    Letter("Ň", 6, 1),
    Letter("Ó", 7, 1),
    Letter("Ř", 4, 2),
    Letter("Š", 4, 2),
    Letter("Ť", 7, 1),
    Letter("Ů", 4, 1),
    Letter("Ú", 5, 1),
    Letter("Ý", 4, 2),
    Letter("Ž", 4, 1),
    Letter("*", 0, 2),
]


def print_letters(letters):
    for letter in letters:
        print(letter)


def print_dictionary(dictionary):
    # only keep 100 first
    if len(dictionary) > 20:
        dictionary = dict(list(dictionary.items())[:20])
    for key, value in dictionary.items():
        print(f"{key}: {value}")


def create_letter_index_map(letters_array):
    return {letter_obj.letter: index for index, letter_obj in enumerate(letters_array)}


def letter_to_index(letter_char, letter_map):
    return letter_map.get(letter_char.upper(), -1)


# Create the mapping once
letter_map = create_letter_index_map(LETTERS)

# dictionaries for storing prefixes and suffixes
two_letter_prefix = {}
three_letter_prefix = {}
two_letter_suffix = {}
three_letter_suffix = {}

# digraph = two letters next to each other
digraphs = {}
# trigraph = three letters next to each other
trigraphs = {}

word_count = 0

vowels_count = 0
consonants_count = 0
vowels = "aeiouáéěíóúůý"

# bingo prefix is a prefix of 7 or 8 letter word
bingo_prefix = {}
# bingo suffix is a suffix of 7 or 8 letter word
bingo_suffix = {}
bingo_words = 0
with open("../mentat/combined.dic", "r", encoding="utf-8") as czech_dict:
    while word := czech_dict.readline().rstrip("\n"):
        word_count += 1
        word_index = 0
        word_length = len(word)
        prefix = ""
        suffix = ""

        digraph = ""
        trigraph = ""

        # usual bingo word length
        if word_length == 8 or word_length == 7:
            bingo_words += 1
            if bingo_prefix.get(word[:2]) is None:
                bingo_prefix[word[:2]] = 0
            bingo_prefix[word[:2]] += 1
            if bingo_suffix.get(word[-2:]) is None:
                bingo_suffix[word[-2:]] = 0
            bingo_suffix[word[-2:]] += 1
            if bingo_prefix.get(word[:3]) is None:
                bingo_prefix[word[:3]] = 0
            bingo_prefix[word[:3]] += 1
            if bingo_suffix.get(word[-3:]) is None:
                bingo_suffix[word[-3:]] = 0
            bingo_suffix[word[-3:]] += 1

        # word longer than 8 are rarely played, skip them for stats
        if word_length > 8:
            continue
        for letter in word:
            letter_index = letter_to_index(letter, letter_map)
            if letter_index != -1:
                LETTERS[letter_index].increase_dict_occurence()

            if letter in vowels:
                vowels_count += 1
            else:
                consonants_count += 1

            if len(digraph) == 0:
                digraph = letter
            elif len(digraph) == 1:
                digraph += letter
                if digraph not in digraphs:
                    digraphs[digraph] = 0
                digraphs[digraph] += 1
            else:
                # remove first letter and add letter to end
                digraph = digraph[1] + letter
                if digraph not in digraphs:
                    digraphs[digraph] = 0
                digraphs[digraph] += 1

            if len(trigraph) == 0:
                trigraph = letter
            elif len(trigraph) == 1:
                trigraph += letter
            elif len(trigraph) == 2:
                trigraph += letter
                if trigraph not in trigraphs:
                    trigraphs[trigraph] = 0
                trigraphs[trigraph] += 1
            else:
                # remove first letter and add letter to end
                trigraph = trigraph[1:] + letter
                if trigraph not in trigraphs:
                    trigraphs[trigraph] = 0
                trigraphs[trigraph] += 1

            if word_index == 0:
                prefix = letter
            elif word_index == 1:
                prefix += letter
                if prefix not in two_letter_prefix:
                    two_letter_prefix[prefix] = 0
                two_letter_prefix[prefix] += 1
            elif word_index == 2:
                prefix += letter
                if prefix not in three_letter_prefix:
                    three_letter_prefix[prefix] = 0
                three_letter_prefix[prefix] += 1

            if word_index == word_length - 3:
                suffix = letter
            elif word_index == word_length - 2:
                suffix += letter
            elif word_index == word_length - 1:
                suffix += letter
                if suffix not in three_letter_suffix:
                    three_letter_suffix[suffix] = 0
                three_letter_suffix[suffix] += 1
                if suffix[-2:] not in two_letter_suffix:
                    two_letter_suffix[suffix[-2:]] = 0
                two_letter_suffix[suffix[-2:]] += 1

            word_index += 1

# sort letters by dict occurrence
LETTERS.sort(key=lambda x: x.in_dict, reverse=True)

print_letters(LETTERS)


# sort two_letter_prefix by occurrence
def sort_by_value(item):
    return item[1]


two_letter_prefix = dict(
    sorted(two_letter_prefix.items(), key=sort_by_value, reverse=True)
)
three_letter_prefix = dict(
    sorted(three_letter_prefix.items(), key=sort_by_value, reverse=True)
)
two_letter_suffix = dict(
    sorted(two_letter_suffix.items(), key=sort_by_value, reverse=True)
)
three_letter_suffix = dict(
    sorted(three_letter_suffix.items(), key=sort_by_value, reverse=True)
)

digraphs = dict(sorted(digraphs.items(), key=sort_by_value, reverse=True))
trigraphs = dict(sorted(trigraphs.items(), key=sort_by_value, reverse=True))

bingo_prefix = dict(sorted(bingo_prefix.items(), key=sort_by_value, reverse=True))
bingo_suffix = dict(sorted(bingo_suffix.items(), key=sort_by_value, reverse=True))

print("Two letter prefixes")
print_dictionary(two_letter_prefix)
print("Three letter prefixes")
print_dictionary(three_letter_prefix)
print("Two letter suffixes")
print_dictionary(two_letter_suffix)
print("Three letter suffixes")
print_dictionary(three_letter_suffix)
print("Digraphs")
print_dictionary(digraphs)
print("Trigraphs")
print_dictionary(trigraphs)

print("Vowels to consonants ratio:")
print(f"{vowels_count} : {consonants_count} = {vowels_count / consonants_count:.2f}")

print("Bingo prefixes")
print_dictionary(bingo_prefix)
print("Bingo suffixes")
print_dictionary(bingo_suffix)

# calculate how many times the top 200 best prefixes and suffixes occur in the dictionary
print("Bingo prefixes count:")

cnt = 0
bingo_prefix_list = list(bingo_prefix.keys())
bingo_prefix_list.sort()
bingo_suffix_list = list(bingo_suffix.keys())
bingo_suffix_list.sort()
for i in range(200):
    cnt += bingo_prefix[bingo_prefix_list[i]]

for i in range(200):
    cnt += bingo_suffix[bingo_suffix_list[i]]

print(f"Total bingo prefixes and suffixes count: {cnt}")
print(f"Total 7 or 8 letter words: {bingo_words}")


raw_letter_frequencies = {}
for letter in LETTERS:
    if letter.letter not in raw_letter_frequencies:
        raw_letter_frequencies[letter.letter] = 0
    raw_letter_frequencies[letter.letter] += letter.count
