use rand::Rng;
use rand::RngExt;

/// A `RobotFactory` is responsible for ensuring that all robots produced by
/// it have a unique name. Robots from different factories can have the same
/// name.
pub struct RobotFactory {
    initials: String,
    last_num: u32,
}

pub struct Robot<'a> {
    factory: &'a mut RobotFactory,
    pub name: String,
}

impl RobotFactory {
    pub fn new() -> Self {
        let mut rng = rand::rng();
        let initials: String = (0..2).map(|_| rng.random_range('a'..='z')).collect();
        RobotFactory {
            initials,
            last_num: 0,
        }
    }

    pub fn new_robot<R: Rng>(&mut self, _rng: &mut R) -> Robot {
        let name = format!("{}-{}", self.initials, (self.last_num + 1).to_string());
        Robot {
            name,
            factory: self,
        }
    }
}

impl Robot {
    pub fn name(&self) -> &str {
        self.name()
    }

    pub fn reset<R: Rng>(&mut self, _rng: &mut R) {
        todo!("Assign a new unique name to the robot");
    }
}
