//! Two fingers, a mouse, and a button that goes up while another one is held.

use proof_stage::drag::Drag;

#[test]
fn only_the_pointer_that_began_moves_the_camera() {
    let mut drag = Drag::default();
    assert_eq!(drag.go(1, [5, 5], true), None, "nothing is down");
    drag.begin(1, [10, 20]);
    drag.begin(2, [90, 90]);
    assert_eq!(drag.go(2, [0, 0], true), None);
    assert_eq!(drag.go(1, [13, 18], true), Some([3., -2.]));
    drag.end(2);
    assert_eq!(drag.go(1, [14, 18], true), Some([1., 0.]));
    drag.begin(1, [50, 50]);
    assert_eq!(drag.go(1, [51, 50], true), Some([1., 0.]));
    drag.end(1);
    assert_eq!(drag.go(1, [60, 60], true), None);
    drag.begin(3, [0, 0]);
    assert_eq!(drag.go(3, [9, 9], false), None, "the button is up");
    assert_eq!(drag.go(3, [9, 9], true), None, "and the drag is over");
}
