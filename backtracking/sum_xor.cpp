//https://leetcode.com/problems/sum-of-all-subset-xor-totals/?envType=problem-list-v2&envId=backtracking
#include <bits/stdc++.h>
using namespace std;
int subsetXORSum(vector<int>& nums) {
        int n = nums.size();
        int ans = 0 ;
        int total = (1<<n);
        cout<<"total:"<<total<<endl;
        for(int i=0;i<total;i++){
            bitset<12> bset(i);
            cout<<"bset:"<<bset<<endl;
            int s_xor = 0;
            for(int j=0;j<12;j++){
                if(bset.test(j) && j<n){
                    s_xor = s_xor ^ nums[j];
                }
            }
            ans = ans + s_xor;
        }
        return ans;
}

int main() {
    int n;
    cin >> n;
    vector<int> nums(n);
    for (int i = 0; i < n; i++) {
        int x;
        cin >> x;
        nums[i] = x;
    }
    int ans = subsetXORSum(nums);
    cout << "ANS:"<< ans << endl;
    return 0;
}