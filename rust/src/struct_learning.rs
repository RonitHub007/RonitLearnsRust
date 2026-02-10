#[derive(Debug)]
struct Point {
    x: f32,
    y: f32,
}
#[derive(Debug)]
struct Point3d(f32, f32, f32);
struct Empty;
#[derive(Debug)]
struct Circle {
    center: Point,
    radius: f32,
}
// Struct Method
impl Point {
    fn zero() -> Self {
        Self { x: 0.0, y: 0.0 }
    }
    fn distance_from_origin(&self) -> f32 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
    fn move_to(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }
}
pub fn struct_learning_revise() {
    let p1 = Point { x: 1.0, y: 2.0 };
    println!("{:?}", p1);
    let p2 = Point3d(1.0, 2.0, 3.0);
    let c = Circle {
        center: p1,
        radius: 5.0,
    };
    println!("{:?}", p2);
    println!("{:?}", c);

    // Shortcut
    let x = 1.0;
    let y = 2.0;
    let p1 = Point { x, y };
    println!("{:?}", p1);

    // Copy fields
    let p0 = Point { x: 1.0, y: 2.0 };
    let p1 = Point { x: p0.x, y: p0.y };
    println!("{:?}", p1);

    // Copy fields
    let p0 = Point { x: 1.0, y: 2.0 };
    let p1 = Point { ..p0 };
    println!("{:?}", p1);

    // Update
    let mut point = Point { x: 1.0, y: 2.0 };
    point.x += 3.0;
    point.y -= 4.0;
    println!("{:?}", point);

    // zero point
    let mut p0 = Point::zero();
    println!("{:?}", p0);
    p0.move_to(1.0, 2.0);
    println!("{:?}", p0);
    println!("{:?}", p0.distance_from_origin());
}
