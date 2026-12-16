<!--
Release notes template.

1. Copy everything below this comment into the GitHub release body,
   or save it filled in and run: gh release create vX.Y.Z --notes-file notes.md
2. Replace every {{...}}. Delete any block that does not apply, and this comment.
3. The change list comes from the CHANGELOG section of this version, pasted as is.
4. The GIF lives in docs/public/screenshots/ (name-light.gif and name-dark.gif).
-->

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/G-OTW/OpenTraderWorld/master/docs/public/screenshots/{{GIF}}-dark.gif">
  <img width="85%" alt="{{GIF_ALT: what the GIF shows, in one sentence}}" src="https://raw.githubusercontent.com/G-OTW/OpenTraderWorld/master/docs/public/screenshots/{{GIF}}-light.gif">
</picture>

### {{HEADLINE: what this version brings, in one sentence}}

[**Try it in the demo**](https://demo.opentraderworld.com) ·
[How to update](https://g-otw.github.io/OpenTraderWorld/guide/updating) ·
[Documentation](https://g-otw.github.io/OpenTraderWorld/) ·
[Full changelog](https://github.com/G-OTW/OpenTraderWorld/blob/master/CHANGELOG.md)

</div>

## Highlights

| Module | What's new |
| :-- | :-- |
| **{{Module}}** | {{What you can do now, in one sentence.}} |
| **{{Module}}** | {{What you can do now, in one sentence.}} |
| **{{Module}}** | {{What you can do now, in one sentence.}} |

<!-- Delete this block when the version has no breaking change or manual step. -->
> [!IMPORTANT]
> **Before you update:** {{breaking change or manual step}}.

## Update

Take a [backup](https://g-otw.github.io/OpenTraderWorld/guide/backup-restore) first.

**Server install**, one command:

```bash
otw update
```

**Image install** or **source build**: follow the [update guide](https://g-otw.github.io/OpenTraderWorld/guide/updating).
The images for this version are tagged `{{X.Y.Z}}` (`opentraderworld/otw-core`, `otw-frontend`, `otw-caddy`), for amd64 and arm64.

New install: see [Installation](https://g-otw.github.io/OpenTraderWorld/guide/install).

<details>
<summary><b>All changes in {{X.Y.Z}}</b></summary>

{{Paste the Added / Changed / Fixed sections of this version from CHANGELOG.md.}}

</details>

## Thanks

Thanks to {{names or GitHub handles}} for their reports, translations and fixes in this version.
Have an idea or found a bug? [Suggest it](https://opentraderworld.com/suggestions) or [open an issue](https://github.com/G-OTW/OpenTraderWorld/issues/new/choose).
