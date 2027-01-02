<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="../../docs/art/crates-motion.svg?v=grid">
  <img src="../../docs/art/crates.svg?v=grid" width="100%" alt="Crates">
</picture>

# zembed · CPU embeddings

**Zuse patch** · [Apply the patches](../../docs/VERIFY.md#dependency-patches) to Hugging Face Text Embeddings Inference in the order described below.

**1.371× short prose, 1.483× paragraphs** · Hugging Face TEI 1.10.1, MiniLM CPU inference

**When to use it**

Pack short CPU embedding requests when they vary in length and padding wastes computation.

Apply patches 01, 02 and 03 in order on text-embeddings-inference e5bae877d23aa17f2f5d44717efb0a7c72e7de44. The candidate packs short f32 CPU BERT mean-pooled requests with a block-diagonal mask.

The opt-ins are TEI_CPU_UNPAD=1, TEI_CPU_GROUP=1 and TEI_CPU_PACK=2. The cap is 128 total tokens across two to four requests. Verify isolation, positions and mixed raw outputs. These are CPU inference timings.

[Zuse Research](../) [Crate Map](../../docs/ROUTER.md) [Benchmark guide](../../docs/BASELINES.md)
