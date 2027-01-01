# Image generation

Module [`agentskit_integrations::image_generation`](mod.rs) · Cargo feature `image-generation`

> Image generation and editing for Agentskit agents: stills, animated GIFs and SVGs.

## What It Provides

Exposes the `image_generation` capability with two tools:

- `generate_image`, draw stills, animated GIFs (`format: "gif"`) or SVGs from a prompt.
- `edit_image`, edit existing images, optionally guided by a markup layer.

The model is the agent's `model` setting, else the organization's default image model, else
GPT Image 2.6 Flare. Requests go through the host's egress service with the typed
`OpenAIImagesDriver` from `agentskit-drivers`.

```rust
use agentskit_integrations::image_generation::ImageGenerationCapability;

let _capability = ImageGenerationCapability::new();
```

An embedding application without a provider credential store
passes its own with `ImageGenerationCapability::with_credentials`.

## Related guides

- [Image generation](https://everruns.com/docs/capabilities/image-generation/)

## Check the adapter

Run this from the Agentskit repository root. It builds the adapter without making a service request.

```sh
cargo check --locked -p agentskit-integrations --no-default-features --features image-generation
```
