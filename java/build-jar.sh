#!/usr/bin/env bash
# Offline host jar: only the JDK tools and the previously built C library are needed.
set -euo pipefail
cd "$(dirname "$0")/.."
case "$(uname -s)" in
  Linux) os=linux; file=libricemath_fluid_channel_capi.so ;;
  Darwin) os=macos; file=libricemath_fluid_channel_capi.dylib ;;
  MINGW*|MSYS*|CYGWIN*) os=windows; file=ricemath_fluid_channel_capi.dll ;;
  *) echo 'Unsupported host OS for jar packaging' >&2; exit 1 ;;
esac
case "$(uname -m)" in
  x86_64|amd64) arch=x86_64 ;;
  aarch64|arm64) arch=aarch64 ;;
  *) echo 'Unsupported host architecture for jar packaging' >&2; exit 1 ;;
esac
mkdir -p target/java/classes target/java/test-classes "target/java/resources/native/$os-$arch"
javac --release 22 -Xlint:all -Werror -d target/java/classes $(find java/src/main -name '*.java' | sort)
javac --release 22 -Xlint:all -Werror -cp target/java/classes -d target/java/test-classes $(find java/src/test -name '*.java' | sort)
cp "target/release/$file" "target/java/resources/native/$os-$arch/$file"
jar --create --file target/java/ricemath-fluid-channel.jar -C target/java/classes . -C target/java/resources . 
