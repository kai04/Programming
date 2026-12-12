// https://leetcode.com/problems/ones-and-zeroes
pair<int,int> count1s(string &s){
    int n = s.length();
    int c =0;
    for(int i=0;i<n;i++){
        if(s[i]=='1'){
            c++;
        }
    }
    return make_pair(n-c,c);
}
class Solution {
public:
    int findMaxForm(vector<string>& strs, int m, int n) {
        int l = strs.size();
        vector<pair<int,int>> v(l);
        for(int i=0;i<l;i++){
            v[i] = count1s(strs[i]);
        }
        vector<vector<vector<int>>> dp(l);
        for(int i=0;i<l;i++){
            dp[i] = vector<vector<int>>(m+1, vector<int>(n+1,0));
        }

        for(int i=0;i<l;i++){
            for(int j=0;j<=m;j++){
                for(int k=0;k<=n;k++){
                    if(i==0){
                        if(v[i].first<=j && v[i].second<=k){
                            dp[i][j][k] = 1;
                        }
                    } else{
                        if(v[i].first<=j && v[i].second<=k){
                            dp[i][j][k] = max(dp[i-1][j][k], 1+ dp[i-1][j-v[i].first][k-v[i].second]);
                        } else{
                            dp[i][j][k] = dp[i-1][j][k];
                        }
                    }
                }
            }
        }

        return dp[l-1][m][n]; 
    }
};