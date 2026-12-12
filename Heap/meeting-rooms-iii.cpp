// https://leetcode.com/problems/meeting-rooms-iii
bool comp(const vector<int> v1,const vector<int> v2){
    if(v1[0]<v2[0]){
        return true;
    }
    return false;
}
typedef long long ll;
class Solution {
public:
    int mostBooked(int n, vector<vector<int>>& meetings) {
        vector<ll> roomCnt(n,0);
        int m = meetings.size();
        // 1. Sort meetings ASCENDING by start time
        sort(meetings.begin(), meetings.end(),comp);
        // 2. freeRooms: Min-heap for room indices
        priority_queue<int, vector<int>, std::greater<int>> freeRooms;
        for(int i=0;i<n;i++){
            freeRooms.push(i);
        }
        // 3. usedRooms: Min-heap for {endTime, roomIndex}
        // Use greater<> to ensure it's a Min-Heap
        priority_queue<pair<ll,int>, vector<pair<ll,int>>, greater<pair<ll,int>> > usedRooms;
        for(int i=0;i<m;i++){
            ll start = meetings[i][0];
            ll end = meetings[i][1];

            // case1: if current interval start time is greater than top of usedRooms. This mean all interval[0,i-1]
            // having end time less than start time should free there room if we are processing current interval
            // Free up rooms that finished before/at the current start time
            while(!usedRooms.empty() && usedRooms.top().first<=meetings[i][0]){
               freeRooms.push(usedRooms.top().second);
                usedRooms.pop();
            }
            //case2: if freeRooms is non empty then we simply assign the lowest available room no(R) and add curr interval
            // end time(E) to usedRooms queue <E,R>
            if(!freeRooms.empty()){
                usedRooms.push({meetings[i][1],freeRooms.top()});
                roomCnt[freeRooms.top()]++;
                freeRooms.pop();
            } else{
                // No Free room then we should get earliest room that will be available from usedRooms
                pair<ll,int> p = usedRooms.top();
                ll duration = end - start;
                ll delayedMeetingEndTime = p.first + duration;
                usedRooms.push({delayedMeetingEndTime,p.second});
                roomCnt[p.second]++;
                usedRooms.pop();
            }
        }

        // 4. Find the lowest room number with max meetings
        int ans = 0;
        for (int i = 1; i < n; i++) {
            if (roomCnt[i] > roomCnt[ans]) {
                ans = i;
            }
        }
        return ans;
    }
};