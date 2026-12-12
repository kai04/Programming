// https://leetcode.com/problems/increment-submatrices-by-one
class Solution {
public:
    vector<vector<int>> rangeAddQueries(int n, vector<vector<int>>& queries) {
        vector<vector<int>> diff(n+1, vector<int>(n+1,0));
        vector<vector<int>> mat(n,vector<int>(n,0));
        for(int q=0;q<queries.size();q++){
            int r1 = queries[q][0];
            int c1 = queries[q][1];
            int r2 = queries[q][2];
            int c2 = queries[q][3];
            int val = 1;
            diff[r1][c1] += val;
            diff[r1][c2 + 1] -= val;
            diff[r2 + 1][c1] -= val;
            diff[r2 + 1][c2 + 1] += val;
        }

        // Row wise prefix sum
        for(int i=0;i<n;i++){
            for(int j=0;j<n;j++){
                if(j==0){
                    mat[i][j] = diff[i][j];
                } else{
                    mat[i][j] = diff[i][j] + mat[i][j-1];
                }
            }
        }

        // Col wise prefix sum
        for(int j=0;j<n;j++){
            for(int i=1;i<n;i++){
                mat[i][j] += mat[i - 1][j];
            }
        }
        return mat;
    }
};