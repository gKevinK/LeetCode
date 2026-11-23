impl Solution {
    pub fn traffic_signal(timer: i32) -> String {
        if timer == 0 {
            String::from("Green")
        } else if timer == 30 {
            String::from("Orange")
        } else if 30 < timer && timer <= 90 {
            String::from("Red")
        } else {
            String::from("Invalid")
        }
    }
}