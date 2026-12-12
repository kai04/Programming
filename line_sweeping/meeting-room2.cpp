// https://neetcode.io/problems/meeting-schedule-ii
/**
 * Definition of Interval:
 * class Interval {
 * public:
 *     int start, end;
 *     Interval(int start, int end) {
 *         this->start = start;
 *         this->end = end;
 *     }
 * }
 */

class Solution {
public:
    int minMeetingRooms(vector<Interval>& intervals) {
        vector<vector<int>> p;
        int ans = 0;
        for(int i=0;i<intervals.size();i++){
            vector<int> x(2);
            vector<int> y(2);
            x[0] = intervals[i].start;
            x[1] = 1;
            y[0] = intervals[i].end;
            y[1] = -1;
            p.push_back(x);
            p.push_back(y);
        }
        sort(p.begin(),p.end());
        int cnt = 0;
        for(int i=0;i<p.size();i++){
            cnt+=p[i][1];
            ans = max(cnt,ans);
        }
        return ans;
    }
};
