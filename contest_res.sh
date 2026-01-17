# ./contest_res.sh xxx

# backup
if [ $# -lt 1 ]; then
	echo 問題番号を指定してください
	exit 1
fi

TIME=`date +"%H%M%S"`
cp src/main.rs problem_done/$1_$TIME.rs
cp template/abc_z.rs src/main.rs

