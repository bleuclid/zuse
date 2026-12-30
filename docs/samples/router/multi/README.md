# Matching any of several literals

Build the searchers once. Time matching separately from construction and vary the number of literals, overlap and hit position.

## Any of four fixed literals

**Reuse a list of Finders** against aho-corasick 1.1.5 default search.

2.53–2.62× vs default Aho-Corasick on 7,162 lines. Boolean match only. Put likely hits first.

## Any of 16 fixed literals

**Aho-Corasick** against a list of memchr 2.8.4 Finders.

Reused Aho-Corasick reached 1.08–1.34× vs a Finder list. With setup included, original order reached only 0.95–0.97×.

[Crate Map](../../../ROUTER.md) · [Measurement scope](../../../BASELINES.md)
