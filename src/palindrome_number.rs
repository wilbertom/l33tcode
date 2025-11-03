/**
Given an integer x, return true if x is a palindrome, and false otherwise.

Example 1:

Input: x = 121
Output: true
Explanation: 121 reads as 121 from left to right and from right to left.
Example 2:

Input: x = -121
Output: false
Explanation: From left to right, it reads -121. From right to left, it becomes 121-. Therefore it is not a palindrome.
Example 3:

Input: x = 10
Output: false
Explanation: Reads 01 from right to left. Therefore it is not a palindrome.


Constraints:

-231 <= x <= 231 - 1


Follow up: Could you solve it without converting the integer to a string?
*/

// TODO: Implement without turning into a string

//
// Easy version is to turn the number into a string and then compare
// against reversed.
//
// To avoid to string operation, I tried:
// * Getting the left and right most digits
// * Compare them
// * Then remove the left and right most digits.
// This doesn't work for a number like `1000021`, removing the left most digit
// makes the number `21`.
//
pub fn is_palindrome(x: i32) -> bool {
    if x < 0 {
        // negative numbers
        return false;
    }

    let mut n = x as f64;

    while n >= 10.0 {
        println!("N is: {n}");
        let digits = n.log10().floor();
        let left_digit = (n / (10f64.powf(digits))).floor();
        let right_digit = n % 10f64;

        if left_digit != right_digit {
            return false;
        }

        let right_most_sub = right_digit * (10f64.powf(digits));

        n = n - right_most_sub; // remove left digit
        n = (n / 10f64).floor(); // remove right digit
        println!("new N is: {n} {right_most_sub}");
        // 1000021
        // 1000000
    }

    return true;
}

#[cfg(test)]
mod tests {
    use super::*; // bring functions from parent module

    #[test]
    fn test_is_palindrome() {
        // assert_eq!(is_palindrome(121), true);
        // assert_eq!(is_palindrome(-121), false);
        // assert_eq!(is_palindrome(10), false);
        // assert_eq!(is_palindrome(11), true);
        assert_eq!(is_palindrome(1000021), false);
    }
}
