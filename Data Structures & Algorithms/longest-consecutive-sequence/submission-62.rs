impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        let numset: HashSet<i32> = nums.iter().cloned().collect();
        let mut longest = 0;

        for &num in &numset {
            if !numset.contains(&(num - 1)) {
                let mut length = 1;

                while numset.contains(&(num + length)) {
                    length += 1;
                }

                longest = longest.max(length);
            }
        }
        longest
    }
}
