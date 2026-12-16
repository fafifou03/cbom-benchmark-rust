#!/usr/bin/env bash
# Install versioned native dependencies in a dedicated directory outside the source tree.
set -euo pipefail
: "${NATIVE_ROOT:?Set NATIVE_ROOT to an empty absolute path without spaces}"
if [[ $NATIVE_ROOT != /* || $NATIVE_ROOT == *" "* || -e $NATIVE_ROOT ]]; then
    echo "Choose a new absolute path without spaces" >&2
    exit 2
fi
stage=$(mktemp -d)
cd "$stage"
fetch() {
    curl --fail --location --retry 3 "$1" --output "$2"
    printf '%s  %s\n' "$3" "$2" | sha256sum --check
    tar -xf "$2"
}
fetch https://github.com/openssl/openssl/releases/download/openssl-3.6.5/openssl-3.6.5.tar.gz ssl.tar.gz \
    a2157c2830efdec3788939b00c9b0638306d3f0bbb76dc4832ee503bb397df98
fetch https://codeload.github.com/open-quantum-safe/liboqs/tar.gz/refs/tags/0.15.0 oq.tar.gz \
    3983f7cd1247f37fb76a040e6fd684894d44a84cecdcfbdb90559b3216684b5c
(
    cd openssl-3.6.5
    ./Configure --prefix="$NATIVE_ROOT" --libdir=lib shared no-tests
    make -s -j"${JOBS:-3}" build_sw
    make -s install_sw
)
cmake -S liboqs-0.15.0 -B build -G Ninja \
    -DCMAKE_INSTALL_PREFIX="$NATIVE_ROOT" -DCMAKE_INSTALL_LIBDIR=lib \
    -DBUILD_SHARED_LIBS=ON -DOQS_BUILD_ONLY_LIB=ON -DOQS_DIST_BUILD=OFF \
    -DOQS_OPT_TARGET=generic -DOQS_USE_OPENSSL=OFF -DOQS_ENABLE_KEM_HQC=ON \
    -DCMAKE_BUILD_TYPE=Release -DCMAKE_C_FLAGS_RELEASE="-O1 -DNDEBUG"
cmake --build build --parallel "${JOBS:-3}" --target install
