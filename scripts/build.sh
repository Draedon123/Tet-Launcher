# cd up to the project root if we're in the "scripts" directory
if [[ "$PWD" == */scripts ]]; then
  cd ../
fi

if [ "$1" = "release" ]; then
  cargo ndk -t x86_64 -o app/src/main/jniLibs build --release
  ./gradlew assemble
else
  cargo ndk -t x86_64 -o app/src/main/jniLibs build
  ./gradlew assembleDebug
fi

echo "Finished building"

echo "Stopping launcher"
adb shell am force-stop com.tet.launcher

echo "Uploading APK"
adb install -r app/build/outputs/apk/debug/app-debug.apk
