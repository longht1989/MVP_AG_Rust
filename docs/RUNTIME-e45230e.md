# Runtime Windows x64 của LumiePlayer e45230e

Hồ sơ nội bộ. Các bản nguồn upstream dưới đây khớp mã phiên bản nhúng. Chưa xác nhận patch, script build và nguồn của các thư viện liên kết tĩnh. Không dùng gói này làm bộ nguồn đầy đủ khi phát hành công khai.

## Mã nguồn gốc

SHA-256 dưới đây áp dụng cho các tệp tar.gz đã tải. GitHub có thể nén lại tệp khi tải sau này.

- ffmpeg.exe và ffprobe.exe [4f3c9f2f03378a08692a26532bc3146414717f8c](https://github.com/FFmpeg/FFmpeg/archive/4f3c9f2f03378a08692a26532bc3146414717f8c.tar.gz)
  - SHA-256 `caa7d6fbac4a531a4c15be10da14007e999b83e9714dd3f1e9e5995570a3bef4`
- FFmpeg tích hợp trong libmpv [7aa71ab5c04cbff9ed4eb7c2925ceb33a8e4e970](https://github.com/FFmpeg/FFmpeg/archive/7aa71ab5c04cbff9ed4eb7c2925ceb33a8e4e970.tar.gz)
  - SHA-256 `81c34f70e76cad5d6156311a386de26e57c0edf50ddf2b126dbda9dc51988d2b`
- libmpv-2.dll [998c3a163c94748ab413fd01dc77461c7adfc5d7](https://github.com/mpv-player/mpv/archive/998c3a163c94748ab413fd01dc77461c7adfc5d7.tar.gz)
  - SHA-256 `8e4e5fec5e72e739009c3bedd4d0749bc9a17d42eaaa96af4f916a8662697814`

## SHA-256 của các tệp trong dist/windows

- ffmpeg.exe `9828120ae3579a3741bd550bc9ceae06d1ebee26a52b7d7dc2ecf278e4f26e5e`
- ffprobe.exe `0e4f0e7e434b5baddf28fb8fe30e43606ea7b8e85d1dbb3f6c695aef578cc697`
- libmpv-2.dll `4b80821480990e6bb996ca3771f22228c14f9eb664dcf26487a26bdcc843c959`

## Cấu hình lấy từ tệp thực thi

~~~text
ffmpeg version N-118315-g4f3c9f2f03-20250116 Copyright (c) 2000-2025 the FFmpeg developers
built with gcc 14.2.0 (crosstool-NG 1.26.0.120_4d36f27)
configuration: --prefix=/ffbuild/prefix --pkg-config-flags=--static --pkg-config=pkg-config --cross-prefix=x86_64-w64-mingw32- --arch=x86_64 --target-os=mingw32 --enable-gpl --enable-version3 --disable-debug --disable-w32threads --enable-pthreads --enable-iconv --enable-zlib --enable-libfreetype --enable-libfribidi --enable-gmp --enable-libxml2 --enable-lzma --enable-fontconfig --enable-libharfbuzz --enable-libvorbis --enable-opencl --disable-libpulse --enable-libvmaf --disable-libxcb --disable-xlib --enable-amf --enable-libaom --enable-libaribb24 --enable-avisynth --enable-chromaprint --enable-libdav1d --enable-libdavs2 --enable-libdvdread --enable-libdvdnav --disable-libfdk-aac --enable-ffnvcodec --enable-cuda-llvm --enable-frei0r --enable-libgme --enable-libkvazaar --enable-libaribcaption --enable-libass --enable-libbluray --enable-libjxl --enable-libmp3lame --enable-libopus --enable-librist --enable-libssh --enable-libtheora --enable-libvpx --enable-libwebp --enable-libzmq --enable-lv2 --enable-libvpl --enable-openal --enable-libopencore-amrnb --enable-libopencore-amrwb --enable-libopenh264 --enable-libopenjpeg --enable-libopenmpt --enable-librav1e --enable-librubberband --enable-schannel --enable-sdl2 --enable-libsnappy --enable-libsoxr --enable-libsrt --enable-libsvtav1 --enable-libtwolame --enable-libuavs3d --disable-libdrm --enable-vaapi --enable-libvidstab --enable-vulkan --enable-libshaderc --enable-libplacebo --disable-libvvenc --enable-libx264 --enable-libx265 --enable-libxavs2 --enable-libxvid --enable-libzimg --enable-libzvbi --extra-cflags=-DLIBTWOLAME_STATIC --extra-cxxflags= --extra-libs=-lgomp --extra-ldflags=-pthread --extra-ldexeflags= --cc=x86_64-w64-mingw32-gcc --cxx=x86_64-w64-mingw32-g++ --ar=x86_64-w64-mingw32-gcc-ar --ranlib=x86_64-w64-mingw32-gcc-ranlib --nm=x86_64-w64-mingw32-gcc-nm --extra-version=20250116
~~~

~~~text
ffprobe version N-118315-g4f3c9f2f03-20250116 Copyright (c) 2007-2025 the FFmpeg developers
built with gcc 14.2.0 (crosstool-NG 1.26.0.120_4d36f27)
configuration: --prefix=/ffbuild/prefix --pkg-config-flags=--static --pkg-config=pkg-config --cross-prefix=x86_64-w64-mingw32- --arch=x86_64 --target-os=mingw32 --enable-gpl --enable-version3 --disable-debug --disable-w32threads --enable-pthreads --enable-iconv --enable-zlib --enable-libfreetype --enable-libfribidi --enable-gmp --enable-libxml2 --enable-lzma --enable-fontconfig --enable-libharfbuzz --enable-libvorbis --enable-opencl --disable-libpulse --enable-libvmaf --disable-libxcb --disable-xlib --enable-amf --enable-libaom --enable-libaribb24 --enable-avisynth --enable-chromaprint --enable-libdav1d --enable-libdavs2 --enable-libdvdread --enable-libdvdnav --disable-libfdk-aac --enable-ffnvcodec --enable-cuda-llvm --enable-frei0r --enable-libgme --enable-libkvazaar --enable-libaribcaption --enable-libass --enable-libbluray --enable-libjxl --enable-libmp3lame --enable-libopus --enable-librist --enable-libssh --enable-libtheora --enable-libvpx --enable-libwebp --enable-libzmq --enable-lv2 --enable-libvpl --enable-openal --enable-libopencore-amrnb --enable-libopencore-amrwb --enable-libopenh264 --enable-libopenjpeg --enable-libopenmpt --enable-librav1e --enable-librubberband --enable-schannel --enable-sdl2 --enable-libsnappy --enable-libsoxr --enable-libsrt --enable-libsvtav1 --enable-libtwolame --enable-libuavs3d --disable-libdrm --enable-vaapi --enable-libvidstab --enable-vulkan --enable-libshaderc --enable-libplacebo --disable-libvvenc --enable-libx264 --enable-libx265 --enable-libxavs2 --enable-libxvid --enable-libzimg --enable-libzvbi --extra-cflags=-DLIBTWOLAME_STATIC --extra-cxxflags= --extra-libs=-lgomp --extra-ldflags=-pthread --extra-ldexeflags= --cc=x86_64-w64-mingw32-gcc --cxx=x86_64-w64-mingw32-g++ --ar=x86_64-w64-mingw32-gcc-ar --ranlib=x86_64-w64-mingw32-gcc-ranlib --nm=x86_64-w64-mingw32-gcc-nm --extra-version=20250116
~~~

## Chuỗi cấu hình nhúng trong libmpv-2.dll

~~~text
--cross-prefix=x86_64-w64-mingw32- --prefix=/__w/mpv-winbuild-cmake/mpv-winbuild-cmake/build64/install/mingw --arch=x86_64 --target-os=mingw32 --target-exec=wine --pkg-config-flags=--static --enable-cross-compile --enable-runtime-cpudetect --enable-gpl --enable-version3 --enable-nonfree --enable-postproc --enable-avisynth --enable-vapoursynth --enable-gmp --enable-libass --enable-libbluray --enable-libfreetype --enable-libfribidi --enable-libfontconfig --enable-libharfbuzz --enable-libmodplug --enable-libopenmpt --enable-libmp3lame --enable-libopus --enable-libsoxr --enable-libspeex --enable-libvorbis --enable-libbs2b --enable-libvpx --enable-libwebp --enable-libx264 --enable-libx265 --enable-libaom --enable-librav1e --enable-libdav1d --enable-libdavs2 --enable-libuavs3d --enable-libxvid --enable-libzimg --enable-mbedtls --enable-libxml2 --enable-libmysofa --enable-libssh --enable-libsrt --enable-libvpl --enable-libjxl --enable-libplacebo --enable-libshaderc --enable-libzvbi --enable-libaribcaption --enable-cuda --enable-cuvid --enable-nvdec --enable-nvenc --enable-amf --disable-doc --disable-vaapi --disable-vdpau --disable-videotoolbox --disable-decoder=libaom_av1 --extra-libs=-lstdc++
-Db_lto=true -Db_ndebug=true -Dlibmpv=true -Dpdf-build=enabled -Dlua=enabled -Djavascript=enabled -Dsdl2=enabled -Dlibarchive=enabled -Dlibbluray=enabled -Ddvdnav=enabled -Duchardet=enabled -Drubberband=enabled -Dlcms2=enabled -Dopenal=enabled -Dspirv-cross=enabled -Dvulkan=enabled -Dlibplacebo=enabled -Dvapoursynth=enabled -Degl-angle=enabled -Dprefix=/__w/mpv-winbuild-cmake/mpv-winbuild-cmake/build64/install/mingw -Dlibdir=/__w/mpv-winbuild-cmake/mpv-winbuild-cmake/build64/install/mingw/lib -Dbuildtype=release -Ddefault_library=shared -Dprefer_static=True --cross-file=/__w/mpv-winbuild-cmake/mpv-winbuild-cmake/build64/meson_cross.txt
~~~

Đường dẫn build trong DLL có tên mpv-winbuild-cmake. Cần đối chiếu [script mpv](https://github.com/shinchiro/mpv-winbuild-cmake) và [script FFmpeg](https://github.com/BtbN/FFmpeg-Builds) với hồ sơ của nhà cung cấp trước khi quy kết nguồn gốc. Nếu không thu được hồ sơ gốc, cần build lại từ nguồn đã lưu cùng cấu hình, patch và phụ thuộc, sau đó kiểm thử lại bộ runtime mới.
