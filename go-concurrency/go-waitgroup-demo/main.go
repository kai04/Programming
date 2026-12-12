package main

import (
	"fmt"
	"sync"
)

func printNumbers(n int64, prefix string, wg *sync.WaitGroup) {
	defer wg.Done()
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
Number:j_0
Number:j_1
Number:j_2
Number:j_3
Number:j_4
Number:j_5
Number:j_6
Number:j_7
Number:j_8
Goroutine thread started ....
Number:g_0
Number:g_1
Number:g_2
Number:g_3
Number:g_4
Number:g_5
Goroutine thread started ....
Number:h_0
Number:h_1
Number:h_2
Number:h_3
Number:h_4
Number:h_5
Number:h_6
Goroutine thread started ....
Number:i_0
Number:i_1
Number:i_2
Number:i_3
Number:i_4
Number:i_5
Number:i_6
Number:i_7
Goroutine thread started ....
Goroutine thread started ....
Number:d_0
Number:d_1
Number:d_2
Goroutine thread started ....
Number:c_0
Number:c_1
Goroutine thread started ....
Number:e_0
Number:e_1
Number:e_2
Number:e_3
Goroutine thread started ....
Number:b_0
Goroutine thread started ....
Number:f_0
Number:f_1
Number:f_2
Number:f_3
Number:f_4
Main thread Ended ....
*/

func main() {
	fmt.Println("Main thread started ....")
	var wg sync.WaitGroup
	for i := 0; i < 10; i++ {
		wg.Add(1)
		c := 'a' + i
		go printNumbers(int64(i), string(c), &wg)
	}
	wg.Wait()
	fmt.Println("Main thread Ended ....")
}
