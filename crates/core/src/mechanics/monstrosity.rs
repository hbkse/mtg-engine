//! Monstrosity (rule 701.37): a keyword action, written on cards as an
//! activated ability "[cost]: Monstrosity N." It's `Effect::Monstrosity`:
//! if the permanent isn't monstrous, N +1/+1 counters are put on it and it
//! becomes monstrous (701.37a). Monstrous is a designation of the permanent
//! (`GameObject::monstrous`, 701.37b), gone when it leaves the battlefield
//! (a new object then, 400.7), which filters ask about with
//! `ObjectFilter::monstrous` ("as long as this creature is monstrous");
//! becoming monstrous is an event (`GameEvent::BecameMonstrous`,
//! `Trigger::becomes_monstrous`) whose amount is N, the X of "monstrosity
//! X" that the permanent's other abilities refer to (701.37c:
//! `Amount::EventAmount`). An already monstrous permanent gets nothing and
//! doesn't become monstrous again, so nothing triggers.

use crate::ability::{Ability, ActivatedAbility, Cost, Trigger};
use crate::effect::{Amount, Effect, Objects};
use crate::event::{EventFilter, EventKind};
use crate::mana::ManaCost;
use crate::target::ObjectFilter;

impl ActivatedAbility {
    /// "[cost]: Monstrosity N." (rule 701.37a), as an `ActivatedAbility`
    /// for a card that changes it further ("this ability costs {1} less to
    /// activate for each ...": `costs_less`).
    pub fn monstrosity(n: u32, cost: &str) -> ActivatedAbility {
        monstrosity_ability(cost, Amount::Fixed(n as i32), &n.to_string())
    }

    /// "[cost]: Monstrosity X." (rules 701.37a, 701.37c, 107.3a: X is
    /// announced as it's activated).
    pub fn monstrosity_x(cost: &str) -> ActivatedAbility {
        monstrosity_ability(cost, Amount::X, "X")
    }
}

fn monstrosity_ability(cost: &str, n: Amount, n_text: &str) -> ActivatedAbility {
    ActivatedAbility {
        text: Some(format!("{cost}: Monstrosity {n_text}.")),
        ..ActivatedAbility::new(
            vec![Cost::Mana(
                ManaCost::parse(cost).expect("bad monstrosity cost"),
            )],
            vec![],
            Effect::Monstrosity {
                what: Objects::This,
                n,
            },
        )
    }
}

impl Ability {
    /// "[cost]: Monstrosity N." (rule 701.37a).
    pub fn monstrosity(n: u32, cost: &str) -> Ability {
        Ability::Activated(ActivatedAbility::monstrosity(n, cost))
    }

    /// "[cost]: Monstrosity X." (rules 701.37a, 701.37c).
    pub fn monstrosity_x(cost: &str) -> Ability {
        Ability::Activated(ActivatedAbility::monstrosity_x(cost))
    }
}

impl Trigger {
    /// "When(ever) [filter] becomes monstrous" (rule 701.37a): the
    /// permanent is the extra object; `Amount::EventAmount` is the N of
    /// the monstrosity (701.37c's X).
    pub fn becomes_monstrous(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::BecameMonstrous).object(what))
    }
}
