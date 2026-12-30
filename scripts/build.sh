# cd up to the project root if we're in the "scripts" directory
if [[ "$PWD" == */scripts ]]; then
  cd ../
fi

app_name_placeholder="__APPLICATION_NAME__"
if [ "$1" = "release" ]; then
  app_name="Tet Launcher"

  # clean
  rm -rf app/build/outputs/apk/release
  mkdir -p app/build/outputs/apk/release

  # set app name
  sed -i "s/$app_name_placeholder/$app_name/" ./app/src/main/AndroidManifest.xml

  # build
  cargo ndk -t x86_64 -o app/src/main/jniLibs build --release
  cargo ndk -t arm64-v8a -o app/src/main/jniLibs build --release
  ./gradlew clean assemble

  # set app name in manifest back to placeholder
  sed -i "s/$app_name/$app_name_placeholder/" ./app/src/main/AndroidManifest.xml
else
  app_name="DEBUG Tet Launcher"

  rm -rf app/build/outputs/apk/debug
  mkdir -p app/build/outputs/apk/debug

  sed -i "s/$app_name_placeholder/$app_name/" ./app/src/main/AndroidManifest.xml

  cargo ndk -t x86_64 -o app/src/main/jniLibs build
  cargo ndk -t arm64-v8a -o app/src/main/jniLibs build
  ./gradlew clean assembleDebug

  sed -i "s/$app_name/$app_name_placeholder/" ./app/src/main/AndroidManifest.xml
fi

echo "Finished building"

echo "Stopping launcher"
if [ "$1" = "release" ]; then
  adb -e shell am force-stop com.tet.launcher
  adb -d shell am force-stop com.tet.launcher
else
  adb -e shell am force-stop com.tet.launcher.debug
  adb -d shell am force-stop com.tet.launcher.debug
fi

echo "Uploading APK"
if [ "$1" = "release" ]; then
  source .env

  apk_name="tet-launcher"
  build_dir="./release"

  rm -rf $build_dir
  mkdir $build_dir

  apksigner sign -in ./app/build/outputs/apk/release/app-x86_64-release-unsigned.apk -out $build_dir/${apk_name}-x86_64.apk --ks ./keystore.jks --ks-pass env:KEYSTORE_PASSWORD
  apksigner sign -in ./app/build/outputs/apk/release/app-arm64-v8a-release-unsigned.apk -out $build_dir/${apk_name}-arm64-v8a.apk --ks ./keystore.jks --ks-pass env:KEYSTORE_PASSWORD

  apksigner verify -v -v4-signature-file $build_dir/${apk_name}-x86_64.apk.idsig $build_dir/${apk_name}-x86_64.apk
  apksigner verify -v -v4-signature-file $build_dir/${apk_name}-arm64-v8a.apk.idsig $build_dir/${apk_name}-arm64-v8a.apk

  sha256sum $build_dir/${apk_name}-x86_64.apk >$build_dir/checksum-x86_64.apk.sha256
  sha256sum $build_dir/${apk_name}-arm64-v8a.apk >$build_dir/checksum-arm64-v8a.apk.sha256

  sha256sum --check $build_dir/checksum-x86_64.apk.sha256
  sha256sum --check $build_dir/checksum-arm64-v8a.apk.sha256

  adb -e install -r $build_dir/${apk_name}-x86_64.apk
  adb -d install -r $build_dir/${apk_name}-arm64-v8a.apk

else
  adb -e install --incremental -r app/build/outputs/apk/debug/app-x86_64-debug.apk
  adb -d install --incremental -r app/build/outputs/apk/debug/app-arm64-v8a-debug.apk
fi
