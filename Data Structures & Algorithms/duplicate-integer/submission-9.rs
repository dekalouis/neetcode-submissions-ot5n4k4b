impl Solution {
    pub fn has_duplicate(nums: Vec<i32>) -> bool {
        let mut set = HashSet::new();
        println!("{:?}", set);

        for &num in &nums {
            if !set.insert(num) {
                return true;
            }
        }
        false
    }
}
