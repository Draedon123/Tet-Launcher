# cd up to the project root if we're in the "scripts" directory
if [[ "$PWD" == */scripts ]]; then
  cd ../
fi

app_name_placeholder="__APPLICATION_NAME__"
if [ "$1" = "release" ]; then
  app_name="Tet Launcher"

  # clean
  rm -rf app/build/outputs/apk/release
  mkdir app/build/outputs/apk/release

  # set app name
  sed -i "s/$app_name_placeholder/$app_name/" ./app/src/main/AndroidManifest.xml

  # build
  cargo ndk -t x86_64 -o app/src/main/jniLibs build --release
  ./gradlew assemble

  # set app name in manifest back to placeholder
  sed -i "s/$app_name/$app_name_placeholder/" ./app/src/main/AndroidManifest.xml
else
  app_name="DEBUG Tet Launcher"

  rm -rf app/build/outputs/apk/debug
  mkdir app/build/outputs/apk/debug

  sed -i "s/$app_name_placeholder/$app_name/" ./app/src/main/AndroidManifest.xml

  cargo ndk -t x86_64 -o app/src/main/jniLibs build
  ./gradlew assembleDebug

  sed -i "s/$app_name/$app_name_placeholder/" ./app/src/main/AndroidManifest.xml
fi

echo "Finished building"

echo "Stopping launcher"
if [ "$1" = "release" ]; then
  adb shell am force-stop com.tet.launcher
else
  adb shell am force-stop com.tet.launcher.debug
fi

echo "Uploading APK"
if [ "$1" = "release" ]; then
  source .env

  apk_name="tet-launcher.apk"
  build_dir="./release"

  rm -rf $build_dir
  mkdir $build_dir

  apksigner sign -in ./app/build/outputs/apk/release/app-release-unsigned.apk -out $build_dir/$apk_name --ks ./keystore.jks --ks-pass env:KEYSTORE_PASSWORD
  apksigner verify -v -v4-signature-file $build_dir/$apk_name.idsig $build_dir/$apk_name

  sha256sum $build_dir/$apk_name >$build_dir/checksum.sha256
  sha256sum --check $build_dir/checksum.sha256

  adb install -r $build_dir/$apk_name

else
  adb install --incremental -r app/build/outputs/apk/debug/app-debug.apk
fi
