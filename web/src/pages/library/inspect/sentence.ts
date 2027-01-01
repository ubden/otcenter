/** What the first words of a text say. The point of a Turkish ordinal, "1. kanal", ends no sentence. */
export const firstSentence = (text: string) => text.split(/(?:(?<!\d)\.|\.(?!\s+\p{Ll})|[:;])(?:\s|$)/u, 1)[0]!
