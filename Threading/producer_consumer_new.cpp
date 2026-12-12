#include <bits/stdc++.h>
#include <thread>
using namespace std;

condition_variable cv_producer;
condition_variable cv_consumer;

class ThreadSafeBuffer {
public:
    mutex mu;
    deque<int> buffer;
    int max_size;
    ThreadSafeBuffer(int sz){
        this->max_size = sz;
    }
};

void producer_task(ThreadSafeBuffer *th, int target){
    unique_lock<mutex> locker(th->mu);
    for(int i=0;i<=target;i++){
        cv_producer.wait(locker, [th](){
            if(th->buffer.size()<th->max_size){
                return true;
            } else {
                return false;
            }
        });
        th->buffer.push_back(i);
        cout<<"Produced element:"<<i<<endl;
        cv_consumer.notify_one();
    }
}


void consumer_task(ThreadSafeBuffer *th){
    while(true) { 
        unique_lock<mutex> locker(th->mu);
        
        cv_consumer.wait(locker, [th](){
            return th->buffer.size() > 0; 
        });
        
        int element = th->buffer.front();
        th->buffer.pop_front();
        cout << "consumed element:" << element << endl;
        
        cv_producer.notify_one();
        
        locker.unlock(); 
        
        if (element == 100) { 
            break; 
        }
    }
}




int main(){
    vector<thread>producers;
    vector<thread>consumers;
    int N = 5;
    int M = 3;
    ThreadSafeBuffer *obj = new ThreadSafeBuffer(10);
    for(int i=0;i<N;i++){
        producers.push_back(thread(producer_task, obj, 100));
    }

    for(int i=0;i<M;i++){
        producers.push_back(thread(consumer_task, obj));
    }

    for(auto& t : producers) t.join();
    for(auto& t : consumers) t.join();
    return 0;
}