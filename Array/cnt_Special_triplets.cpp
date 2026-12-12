// https://leetcode.com/problems/count-special-triplets
typedef long long ll;
class Solution {
public:
    int specialTriplets(vector<int>& nums) {
        int n = nums.size();
        int MOD = 1e9 + 7;
        unordered_map<int,int> freqRight;
        unordered_map<int,int> freqLeft;
        for(int i=n-1;i>=0;i--){
            freqRight[nums[i]]++;
        }
        ll res = 0;
        freqRight[nums[0]]--;
        freqLeft[nums[0]]++;
        for(int i=1;i<n;i++){
            freqRight[nums[i]]--;
            
            ll k = nums[i];
            ll x = 0;
            ll y = 0;
            auto it1=freqLeft.find(2*k);
            auto it2=freqRight.find(2*k);
            if(it1!=freqLeft.end()){
                x =  freqLeft[2*k];
            }
            if(it2!=freqRight.end()){
                y =  freqRight[2*k];
            }
            freqLeft[nums[i]]++;
            res = (res + (x*y)%MOD)%MOD;
        }
        return res;
    }
};