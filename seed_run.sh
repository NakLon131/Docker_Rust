TIME=$(TZ=UTC-9 date '+%Y%m%d-%H%M%S')
OUTPUT="${TIME}"
mkdir src/out/$OUTPUT

for FILE in src/in/*
do
  LOG="${FILE##*/}"
  # echo $OUTPUT
  cargo run < $FILE > src/out/$OUTPUT/$LOG
  sleep 0.3
done
