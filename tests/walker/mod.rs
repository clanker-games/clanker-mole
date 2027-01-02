//! One who walks about the house by the buttons, for the tests and the films: he is given places
//! to go to, one after the other, and looks where he goes, as a person would.

use engine::prelude::*;
use mole::fight::HURRY;
use mole::fight::him::Act as Doing;
use mole::house::{House, USE, ladder};
use mole::man::wrapped;

#[derive(Clone, Copy, Debug)]
pub enum Todo {
    /// On foot to a place, over the floors between.
    To(Vec3),
    /// Turns the view there, in radians, over some seconds.
    Looks(f32, f32, f32),
    Waits(f32),
    Ladder,
}

pub struct Walker {
    pub all: Vec<Todo>,
    pub at: usize,
    pub time: f32,
    pub runs: bool,
    /// The seconds he has hardly come from where he was.
    pub stuck: f32,
    was: Vec3,
    carried: Vec2,
}

impl Walker {
    pub fn new(all: Vec<Todo>, runs: bool) -> Walker {
        Walker { all, at: 0, time: 0.0, runs, stuck: 0.0, was: Vec3::ZERO, carried: Vec2::ZERO }
    }

    pub fn done(&self) -> bool {
        self.at >= self.all.len()
    }

    fn next(&mut self) {
        self.at += 1;
        (self.time, self.stuck) = (0.0, 0.0);
    }

    /// Turns the view toward a yaw and a pitch as a mouse does, by no more than so much.
    fn looks(&mut self, house: &House, input: Input, yaw: f32, pitch: f32, share: f32, most: f32) -> Input {
        let man = &house.fight.him.man;
        let by = vec2((wrapped(yaw - man.yaw) * share).clamp(-most, most), ((pitch - man.pitch) * share).clamp(-most, most));
        // A mouse counts in whole steps: what is left over goes into the next.
        let counts = by * (1.0 / house.fight.tuning.look_speed) + self.carried;
        let whole = vec2(counts.x.round(), counts.y.round());
        self.carried = counts - whole;
        Input { look: (whole.x as i16, whole.y as i16), ..input }
    }

    pub fn input(&mut self, house: &House) -> Input {
        let him = &house.fight.him;
        let man = &him.man;
        let Some(&todo) = self.all.get(self.at) else { return Input::NONE };
        self.time += DT;
        match todo {
            Todo::Waits(long) => {
                if self.time > long {
                    self.next();
                }
                Input::NONE
            }
            Todo::Looks(yaw, pitch, long) => {
                if self.time > long {
                    self.next();
                }
                self.looks(house, Input::NONE, yaw, pitch, 0.06, 0.045)
            }
            Todo::Ladder => {
                let climbs = matches!(him.act, Doing::Climbs { .. });
                if self.time > 0.5 && !climbs {
                    self.next();
                    return Input::NONE;
                }
                if self.time < 0.1 && ladder::near(man.at, him.on).is_some() { Input::NONE.holding(USE) } else { Input::NONE }
            }
            Todo::To(to) => {
                let far = man.at.distance(to.ground()) + (him.on - to.z).abs() * 3.0;
                if far < 0.22 {
                    self.next();
                    return Input::NONE;
                }
                let now = man.at.at_height(him.on);
                if (now - self.was).length() > 0.5 {
                    (self.was, self.stuck) = (now, 0.0);
                } else {
                    self.stuck += DT;
                }
                let next = house.fight.leads(man.at, him.on, to.ground(), to.z);
                let way = (next - man.at).normalized();
                let mut input = self.looks(house, Input::NONE, way.angle(), 0.13, 0.07, 0.05);
                // The keys go eight ways, and the view does the rest.
                let ahead = Vec2::from_angle(man.yaw);
                let (x, y) = (way.dot(ahead.perpendicular()), way.dot(ahead));
                (input.left, input.right) = (x < -0.38, x > 0.38);
                (input.up, input.down) = (y > 0.38, y < -0.38);
                if self.runs { input.holding(HURRY) } else { input }
            }
        }
    }
}

/// The ways through the house, by name.
pub fn route(name: &str) -> Vec<Todo> {
    use Todo::{Ladder, Looks, To, Waits};
    let (room, top, hall, foot) = (vec3(-8.9, 6.9, 3.6), vec3(-13.4, 7.6, 3.6), vec3(-11.0, 7.0, 0.15), vec3(-15.4, 7.6, -3.4));
    let (cellar, den, ladder, street) = (vec3(-9.0, 9.0, -3.4), vec3(-7.6, 0.6, -4.2), vec3(-5.6, -0.2, -4.2), vec3(-3.0, 3.5, 0.0));
    let back = vec3(-4.1, -1.95, 0.15);
    match name {
        "down" => vec![Looks(-2.4, 0.13, 1.5), Looks(-3.0, 0.1, 1.2), To(room), To(top), To(hall), To(foot), To(cellar), To(den), Waits(0.5), To(ladder), Ladder, To(street)],
        "up" => vec![To(street), To(back), Ladder, To(den), To(cellar), To(foot), To(hall), To(top), To(room)],
        "fight" => vec![To(foot), Waits(0.6), To(vec3(-12.0, 9.5, -3.4)), To(cellar)],
        "whole" => vec![Looks(-2.5, 0.13, 1.6), Looks(-1.9, 0.1, 1.6), To(room), To(foot), Waits(0.3), To(vec3(-12.0, 9.5, -3.4)), To(cellar), Waits(0.8), To(den), Waits(1.0), To(ladder), Ladder, To(street), Looks(-2.2, 0.0, 1.5)],
        "round" => vec![To(room), To(top), To(hall), To(vec3(-3.5, 7.0, 0.0)), To(street), To(back), Ladder, To(den), To(cellar), To(foot), To(hall), To(top), To(room)],
        other => panic!("no way is called {other}"),
    }
}
