package="com.tet.launcher.debug"

if [ "$1" = "release" ]; then
  package="com.tet.launcher"
fi

mapfile -t DEVICES < <(adb devices | awk 'NR>1 && $2=="device" {print $1}')

echo "Available devices:"
select DEVICE in "${DEVICES[@]}"; do
  [[ -n "$DEVICE" ]] && break
done

echo "Closing $package for device $DEVICE"
adb -s "$DEVICE" shell am force-stop "$package"
