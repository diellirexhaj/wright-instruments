#!/bin/bash
# Makes one installer for every Mac out of the arm64 release and the x86_64 build.
#   build.sh <folder with the arm64 release> <folder with the x86_64 files> <version> <result.pkg>
set -euo pipefail
arm=$1 intel=$2 version=$3 result=$4
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)

# The same file runs on both kinds of Mac. Joining breaks the signature, so it is made again.
join() { # <bundle of the release> <x86_64 file> <where it is installed>
  local to="$work/$3/$(basename "$1")" name
  name=$(basename "$1"); name=${name%.*}
  mkdir -p "$work/$3"
  cp -R "$1" "$to"
  lipo -create "$1/Contents/MacOS/$name" "$2" -output "$to/Contents/MacOS/$name"
  chmod 755 "$to/Contents/MacOS/$name"
  xattr -cr "$to"
  codesign --force --sign - "$to"
  codesign --verify --strict "$to"
}
join "$arm/Wright Instruments.vst3" "$intel/libwright_suite.dylib" plugins/Library/Audio/Plug-Ins/VST3
join "$arm/Ampwright/Ampwright.vst3" "$intel/libampwright_plugin.dylib" plugins/Library/Audio/Plug-Ins/VST3
join "$arm/Wright Instruments.app" "$intel/wright-instruments" apps/Applications
join "$arm/Ampwright/Ampwright.app" "$intel/ampwright" apps/Applications

for part in plugins apps; do
  # Without this list, macOS installs over any copy it finds, for example one in Downloads.
  pkgbuild --analyze --root "$work/$part" "$work/$part.plist"
  for ((i = 0; ; i++)); do
    /usr/libexec/PlistBuddy -c "Print :$i" "$work/$part.plist" > /dev/null 2>&1 || break
    for key in BundleIsRelocatable BundleIsVersionChecked; do
      /usr/libexec/PlistBuddy -c "Delete :$i:$key" "$work/$part.plist" > /dev/null 2>&1 || true
      /usr/libexec/PlistBuddy -c "Add :$i:$key bool false" "$work/$part.plist"
    done
  done
  plutil -p "$work/$part.plist"
  pkgbuild --root "$work/$part" --component-plist "$work/$part.plist" --install-location / \
    --identifier "io.github.diellirexhaj.wright.pkg.$part" --version "$version" "$work/$part.pkg"
done
productbuild --distribution "$here/distribution.xml" --resources "$here" --package-path "$work" "$result"
