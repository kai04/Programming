// https://leetcode.com/problems/minimum-number-of-increments-on-subarrays-to-form-a-target-array/description/

class Solution {
public:
    int minNumberOperations(vector<int>& target) {
        int prev =0;
        int total_ops = 0;
        for(int i=0;i<target.size();i++){
            int d = target[i] - prev;
            if(d>0){
                total_ops+=d;
            }
            prev = target[i];
        }
        return total_ops;
    }
};