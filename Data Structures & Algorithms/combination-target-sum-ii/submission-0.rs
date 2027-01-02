impl Solution {
    pub fn combination_sum2(candidates: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
        let mut res = Vec::new();
        let mut candidates = candidates;
        candidates.sort();

        fn dfs(
            candidates: &[i32], target: i32, idx: usize,
            path: &mut Vec<i32>, cur: i32, res: &mut Vec<Vec<i32>>,
        ) {
            if cur == target {
                res.push(path.clone());
                return;
            }
            for i in idx..candidates.len() {
                if i > idx && candidates[i] == candidates[i - 1] {
                    continue;
                }
                if cur + candidates[i] > target {
                    break;
                }
                path.push(candidates[i]);
                dfs(candidates, target, i + 1, path, cur + candidates[i], res);
                path.pop();
            }
        }
        dfs(&candidates, target, 0, &mut vec![], 0, &mut res);
        res
    }
}
