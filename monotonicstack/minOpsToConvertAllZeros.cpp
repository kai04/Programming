// https://leetcode.com/problems/minimum-operations-to-convert-all-elements-to-zero
class Solution {
public:
    int minOperations(vector<int>& nums) {
        int ops = 0;
        stack<int> s;
        for (int a : nums) {
            // Pop all elements larger than a.
            // These represent operations that must be completed
            // before 'a' can be addressed.
            while (!s.empty() && s.top() > a) {
                s.pop();
            }

            // 0s are separators and require no operations.
            if (a == 0) {
                continue;
            }

            // If the stack is empty (new block) or the current
            // element 'a' is larger than the top (a new "layer"
            // of operation), we must count a new operation
            // and push 'a' as the representative of that operation.
            if (s.empty() || s.top() < a) {
                ops++;
                s.push(a);
            }
            
            // If s.top() == a, we do nothing. This 'a'
            // is part of the same operation group as s.top()
            // (Rule 1: clear identical minimums together).
        }
        return ops;
    }
};