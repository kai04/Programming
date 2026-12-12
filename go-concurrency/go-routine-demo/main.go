package main

import (
	"fmt"
	"time"
)

func printNumbers(n int64, prefix string) {
	fmt.Println("Goroutine thread started ....")
	var i int64 = 0
	for i < n {
		fmt.Printf("Number:%s_%+v\n", prefix, i)
		i++
	}
}

/*
Main thread started ....
Goroutine thread started ....
Number:ir_0
Number:ir_1
Number:ir_2
Number:ir_3
Number:ir_4
Goroutine thread started ....
Number:th_0
Number:th_1
Number:th_2
Number:th_3
Number:th_4
Number:th_5
Number:th_6
Number:th_7
Number:th_8
Number:th_9
Main thread Ended ....
*/

func main() {
	fmt.Println("Main thread started ....")
	go printNumbers(10, "th")
	go printNumbers(5, "ir")
	time.Sleep(5 * time.Second)
	fmt.Println("Main thread Ended ....")
}
