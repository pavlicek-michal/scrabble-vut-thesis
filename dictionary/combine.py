# Zkombinuj slovnik2-5.dic s pspad.dic. Slova z 2-5 mají přednost.


def combine_dictionaries(slovnik_path, pspad_path, output_path):
    # Read words from both dictionaries
    with open(slovnik_path, "r", encoding="utf-8") as f:
        slovnik_words = set(line.strip() for line in f)

    with open(pspad_path, "r", encoding="utf-8") as f:
        pspad_words = set(line.strip() for line in f)

    # Create the combined dictionary
    combined_words = slovnik_words.copy()  # Start with all slovnik words

    # Add words longer than 5 letters from pspad that aren't in slovnik
    for word in pspad_words:
        if len(word) > 5:
            combined_words.add(word)

    # Sort the words and write to output file
    with open(output_path, "w", encoding="utf-8") as f:
        for word in sorted(combined_words):
            f.write(word + "\n")


# Example usage
slovnik_path = "slovnik2-5.dic"
pspad_path = "pspad.dic"
output_path = "combined.dic"

combine_dictionaries(slovnik_path, pspad_path, output_path)
print(f"Combined dictionary has been created at {output_path}")
