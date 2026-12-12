package main

import (
	"fmt"
	"sync"
	"time"
)

func producer(buff chan int, wg *sync.WaitGroup, i int) {
	defer wg.Done()
	fmt.Printf("Produced:%+v\n", i)
	buff <- i
}

func consumer(buff chan int, wg *sync.WaitGroup) {
	defer wg.Done()
	ticker := time.NewTicker(1 * time.Second)
	for {
		select {
		case res := <-buff:
			fmt.Printf("Consumer Received:%+v\n", res)
		case t := <-ticker.C:
			fmt.Println("Tick at", t)
		case <-time.After(100 * time.Second):
			// This prevents a goroutine from waiting forever
			close(buff)
			fmt.Println("Timeout!")
			return
		}
	}
}

func main() {
	buff := make(chan int, 10)
	var wg sync.WaitGroup
	for i := 1; i < 10; i += 2 {
		wg.Add(1)
		go producer(buff, &wg, i)
		time.Sleep(10 * time.Millisecond)
	}
	for i := 0; i < 10; i += 2 {
		wg.Add(1)
		go producer(buff, &wg, i)
		time.Sleep(20 * time.Millisecond)
	}
	wg.Add(1)
	go consumer(buff, &wg)
	wg.Wait()

}
