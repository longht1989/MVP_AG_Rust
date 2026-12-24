# Color Spaces

Open **Tools > Color Settings**, press **Alt+C**, or use the video context menu.

- Select Video A or Video B. Enable Link A/B to apply the selected configuration to both players.
- Input Color Space overrides interpretation of source metadata. It does not modify the source file.
- Output Color Space describes the display target. Choose a target that matches the display.
- Input and output ranges support Auto, Limited and Full.
- Live Preview applies edits immediately. Apply retains edits. Cancel, Escape and the window close button restore the configuration captured on opening.
- Reset selects Auto for the selected player. With Link A/B enabled, Reset affects both players.
- Save output as default persists output settings when Apply is pressed. Input overrides reset on loading another source.
- Apply confirmation, save failures and preview errors use the shared bottom status bar.
- If reassigned to Ctrl+Shift+C, the shortcut also works when the window backend translates it to a Copy event. Normal text copy remains available.
- Source color tags are available in Metadata. Unknown means the source did not provide usable tags.

## Presets and custom settings

Input presets include Auto, Rec.601 NTSC/PAL, Rec.709, sRGB, Display P3, DCI-P3, Rec.2020 SDR, Rec.2100 PQ and Rec.2100 HLG.
Output presets include SDR presets and Rec.2100 PQ.
Custom input settings provide independent Primaries, Transfer and Matrix. Custom output settings provide Primaries and Transfer.
Rec.709, Rec.601 and Rec.2020 SDR use BT.1886 display-referred transfer.
sRGB and Display P3 use the sRGB transfer function. DCI-P3 uses gamma 2.6.
For RGB sources, input presets preserve the RGB matrix.

## HDR, tone mapping and ICC

Select PQ or HLG input for incorrectly tagged HDR sources. Correctly tagged HDR sources can retain Auto input.
For HDR to SDR playback, choose an SDR output preset and a Tone Mapping algorithm.
Available algorithms are Auto, Clip, Reinhard, Hable, Mobius and BT.2390.
Target peak specifies display luminance in nits. Zero delegates to mpv. Explicit values range from 10 to 10000 nits.

Explicit HDR output uses PQ with BT.2020 primaries.
D3D11 output format and color space retain mpv Auto negotiation with the Windows desktop.
Enable Windows HDR before selecting PQ output. The application does not change Windows HDR settings.
HLG input can be converted to PQ output. Direct HLG output is unavailable in the D3D11 swapchain path.
The monitor hosting each video HWND is queried through DisplayConfig.
The newer Advanced Color API distinguishes HDR from WCG. The legacy fallback rejects WCG-only and policy-disabled states.
If HDR becomes unavailable, the player resets explicit HDR output to Auto.
HDR availability is cached for one second.

Browse for an RGB display ICC profile (.icc or .icm). Clear removes the profile.
The ICC header is checked before applying the profile. mpv performs the color transformation.
ICC takes precedence over output primaries and transfer. Explicit HDR output and ICC cannot be combined.
Saved defaults include tone mapping, peak luminance, custom output and the ICC path.
Custom input settings reset on source load.

## Runtime verification

The bundled runtime reports mpv v0.36.0-226-g998c3a16 and FFmpeg N-111869-g7aa71ab5c.
The runtime rejects bt.709 as the format filter gamma. SDR presets therefore use bt.1886.
Color overrides use a labelled format filter, preserving unrelated filters.
Renderer settings remain vo=gpu, gpu-api=d3d11, gpu-context=d3d11 and d3d11-flip=no.

Run the Windows probe from the repository root:

```powershell
python tools/probe_color.py
```

The probe creates a hidden native window and loads sample_A_30fps.mp4 through D3D11.
It verifies post-filter primaries, transfer and matrix for SDR, DCI-P3, PQ and HLG input presets while paused.
It also checks runtime acceptance of tone mapping options, peak luminance and the installed Windows sRGB ICC profile.
On the tested machine, hwdec-current remained d3d11va throughout all input presets, with SDR output selected.
The probe resets all overrides and checks that playback remains paused.
Integration tests cover presets, ranges, source reload and default-setting compatibility.

The automated UI screenshot checks the embedded dialog layout.
Physical display color accuracy, ICC calibration, HDR output and screenshot color equivalence require separate validation.
LUT controls are outside this implementation.

References include the [mpv 0.36 options](https://github.com/mpv-player/mpv/blob/v0.36.0/DOCS/man/options.rst) and [Windows Advanced Color guidance](https://learn.microsoft.com/en-us/windows/win32/direct3darticles/high-dynamic-range).
