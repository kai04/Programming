// https://leetcode.com/problems/maximum-subarray-sum-with-length-divisible-by-k

typedef long long ll;
class Solution {
public:
    long long maxSubarraySum(vector<int>& nums, int k) {
        int n = nums.size();
        vector<ll> min_prefix(k, LLONG_MAX);
        
        // Base case: A prefix sum of 0 exists at "index -1" (conceptually).
        // The length at index -1 is 0. 0 % k is 0.
        min_prefix[0] = 0;
        
        ll current_sum = 0;
        ll ans = LLONG_MIN;
        
        for(int i = 0; i < n; i++) {
            current_sum += nums[i];
            
            int remainder = (i + 1) % k;
            
            // If we have seen a valid previous prefix sum with the same remainder
            if (min_prefix[remainder] != LLONG_MAX) {
                ll subarray_sum = current_sum - min_prefix[remainder];
                ans = max(ans, subarray_sum);
            }
            
            min_prefix[remainder] = min(min_prefix[remainder], current_sum);
        }
        
        return ans;
    }
};