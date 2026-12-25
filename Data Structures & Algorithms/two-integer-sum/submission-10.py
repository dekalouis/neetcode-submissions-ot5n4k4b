class Solution:
    def twoSum(self, nums: List[int], target: int) -> List[int]:
        hm = {}

        for i in range(len(nums)):
            pot = target - nums[i]

            if pot in hm:
                return [hm[pot], i]
            else:
                hm[nums[i]] = i
        return []