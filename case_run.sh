TIME=$(TZ=UTC-9 date '+%Y%m%d-%H%M%S')
OUTPUT="${TIME}"
mkdir src/out/$OUTPUT

for FILE in src/in/*
do
  LOG="${FILE##*/}"
  echo $FILE

  start_time=`date +%s%3N`
  cargo run < $FILE > src/out/$OUTPUT/$LOG
  end_time=`date +%s%3N`
  run_time=$((end_time - start_time))
  echo "${run_time}ms"

  sleep 0.3
done
