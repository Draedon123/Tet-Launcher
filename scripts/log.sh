mapfile -t DEVICES < <(adb devices | awk 'NR>1 && $2=="device" {print $1}')

echo "Available devices:"
select DEVICE in "${DEVICES[@]}"; do
  [[ -n "$DEVICE" ]] && break
done

clear

adb -s "$DEVICE" logcat -c
adb -s "$DEVICE" logcat | grep --line-buffered -F "[Tet Launcher]"
