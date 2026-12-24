"""Probe bundled libmpv color settings on the existing D3D11 renderer."""
import json
import ctypes as c
from pathlib import Path
import time

root = Path(__file__).resolve().parent.parent
mpv = c.CDLL(str(root / "dist/windows/libmpv-2.dll"))
user = c.WinDLL("user32", use_last_error=True)
user.CreateWindowExW.argtypes = [c.c_ulong, c.c_wchar_p, c.c_wchar_p, c.c_ulong,
                               c.c_int, c.c_int, c.c_int, c.c_int,
                               c.c_void_p, c.c_void_p, c.c_void_p, c.c_void_p]
user.CreateWindowExW.restype = c.c_void_p
user.DestroyWindow.argtypes = [c.c_void_p]
mpv.mpv_create.restype = c.c_void_p
mpv.mpv_initialize.argtypes = [c.c_void_p]
mpv.mpv_set_property_string.argtypes = [c.c_void_p, c.c_char_p, c.c_char_p]
mpv.mpv_command_string.argtypes = [c.c_void_p, c.c_char_p]
mpv.mpv_get_property_string.argtypes = [c.c_void_p, c.c_char_p]
mpv.mpv_get_property_string.restype = c.c_void_p
mpv.mpv_free.argtypes = [c.c_void_p]
mpv.mpv_terminate_destroy.argtypes = [c.c_void_p]
window = user.CreateWindowExW(0, "STATIC", "Lumie color probe", 0x02000000,
                             0, 0, 640, 360, None, None, None, None)
if not window:
    raise c.WinError(c.get_last_error())
handle = mpv.mpv_create()
if not handle:
    user.DestroyWindow(window)
    raise RuntimeError("mpv_create failed")

def set_property(key, value):
    result = mpv.mpv_set_property_string(handle, key.encode(), value.encode())
    if result < 0:
        raise RuntimeError(f"{key}={value}: {result}")

def command(value):
    result = mpv.mpv_command_string(handle, value.encode())
    if result < 0:
        raise RuntimeError(f"{value}: {result}")

def get_property(key):
    value = mpv.mpv_get_property_string(handle, key.encode())
    if not value:
        return None
    try:
        return c.string_at(value).decode()
    finally:
        mpv.mpv_free(value)

try:
    for key, value in [("vo", "gpu"), ("gpu-api", "d3d11"),
                       ("gpu-context", "d3d11"), ("d3d11-flip", "no"),
                       ("wid", str(window)), ("hwdec", "auto-safe"),
                       ("pause", "yes"), ("keep-open", "yes"), ("audio", "no"),
                       ("osd-level", "0")]:
        set_property(key, value)
    result = mpv.mpv_initialize(handle)
    if result < 0:
        raise RuntimeError(f"mpv_initialize: {result}")
    command(f'loadfile "{(root / "test_samples/sample_A_30fps.mp4").as_posix()}"')
    deadline = time.monotonic() + 15
    while not get_property("video-params/primaries"):
        if time.monotonic() >= deadline:
            raise RuntimeError("D3D11 video initialization timed out")
        time.sleep(0.05)
    print("mpv", get_property("mpv-version"))
    before = get_property("hwdec-current")
    print("hwdec before", before)
    print("source", get_property("video-dec-params"))
    presets = [
        ("Rec.601 NTSC", "bt.601-525", "bt.1886", "bt.601"),
        ("Rec.601 PAL", "bt.601-625", "bt.1886", "bt.601"),
        ("Rec.709", "bt.709", "bt.1886", "bt.709"),
        ("sRGB", "bt.709", "srgb", "bt.709"),
        ("Display P3", "display-p3", "srgb", "bt.709"),
        ("PQ", "bt.2020", "pq", "bt.2020-ncl"),
        ("HLG", "bt.2020", "hlg", "bt.2020-ncl"),
        ("DCI-P3", "dci-p3", "gamma2.6", "bt.709"),
        ("Rec.2020 SDR", "bt.2020", "bt.1886", "bt.2020-ncl"),
    ]
    for label, primaries, transfer, matrix in presets:
        command(f"vf add @lumie_color:format=primaries={primaries}:gamma={transfer}:colormatrix={matrix}:colorlevels=limited")
        set_property("target-prim", "bt.709")
        set_property("target-trc", "bt.1886")
        set_property("video-output-levels", "full")
        time.sleep(0.1)
        print(label, "hwdec", get_property("hwdec-current"), "effective", get_property("video-out-params"))
        effective = json.loads(get_property("video-out-params"))
        assert effective["primaries"] == primaries, "Primaries override did not apply"
        assert effective["gamma"] == transfer, "Transfer override did not apply"
        assert effective["colormatrix"] == matrix, "Matrix override did not apply"
        assert get_property("hwdec-current") == before, "Hardware decoder changed"
    for algorithm in ["auto", "clip", "reinhard", "hable", "mobius", "bt.2390"]:
        set_property("tone-mapping", algorithm)
    set_property("target-peak", "100")
    set_property("target-peak", "auto")
    profile = Path("C:/Windows/System32/spool/drivers/color/sRGB Color Space Profile.icm")
    if profile.exists():
        set_property("icc-profile", str(profile))
        time.sleep(0.2)
        print("ICC profile accepted", profile.name)
        set_property("icc-profile", "")
    else:
        print("ICC probe skipped: Windows sRGB profile not installed")
    command("vf remove @lumie_color")
    for key in ["target-prim", "target-trc", "video-output-levels"]:
        set_property(key, "auto")
    assert get_property("pause") == "yes", "Pause changed"
    print("Reset OK; paused frame retained")
finally:
    mpv.mpv_terminate_destroy(handle)
    user.DestroyWindow(window)

