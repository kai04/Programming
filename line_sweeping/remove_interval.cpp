//https://leetcode.com/problems/remove-covered-intervals/
bool mycomp(vector<int> v1, vector<int> v2){
    if(v1[0]<v2[0]){
        return true;
    }
    if(v1[0]==v2[0] && v1[1]>v2[1]){
        return true;
    }
    return false;
}

class Solution {
public:
    int removeCoveredIntervals(vector<vector<int>>& intervals) {
        int removed_interval_cnt = 0;
        sort(intervals.begin(), intervals.end(), mycomp);
        priority_queue<int> pq;
        int n = intervals.size();
        for(int i=0;i<n;i++){
            // base case 
            if(pq.empty()){
                pq.push(intervals[i][1]);
            }else {
                // remove intervals which are finished before curr interval
                while(!pq.empty() && pq.top()<=intervals[i][0]){
                    pq.pop();
                }
                // -> now here comes then if pq is non empty and if top stack interval
                // end time is greater than curr interval end time meaning, curr intvl is covered 
                if(!pq.empty() && pq.top()>=intervals[i][1]){
                    removed_interval_cnt++;
                }else{
                    // non covered but overlapping
                    pq.push(intervals[i][1]);
                }
            }
        }
        return (n-removed_interval_cnt);
    }
};