class Solution:
    def isValid(self, s: str) -> bool:
        # init stack, and a hash of the brackets, 
        # for every char in string, check if that char is in out bracket hash
        # if not, add char to stack, if yes, check again if the stack has values AND 
        # if the last value of the stack = char in the hash, if yes pop, if not, return false, unequal data
        # finally, return true if stack empty, otherwise return false

        stack = []
        brackets = { ")":"(", "}":"{", "]": "["}

        for c in s:
            if c in brackets:
                if stack and stack[-1] == brackets[c]:
                    stack.pop()
                else:
                    return False
            else:
                stack.append(c)
        if stack == []:
            return True
        return False
                
        