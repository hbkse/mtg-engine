//! Outlast (rule 702.107): an activated ability built from existing parts;
//! nothing in the engine knows about it beyond its mark.
//!
//! 702.107a: "Outlast [cost]" means "[Cost], {T}: Put a +1/+1 counter on
//! this creature. Activate only as a sorcery." The ability is marked
//! `ActivatedAbility::outlast` so effects can refer to it ("whenever you
//! activate this creature's outlast ability":
//! `EventPredicate::KeywordAbility(ActivatedKeyword::Outlast)`,
//! [`Trigger::activates_outlast_of_this`]).

use crate::ability::{Ability, ActivatedAbility, ActivatedKeyword, Cost, Trigger, Who};
use crate::effect::Effect;
use crate::event::{EventFilter, EventKind, EventPredicate};
use crate::mana::ManaCost;
use crate::target::ObjectFilter;

impl Ability {
    /// "Outlast [cost]" (rule 702.107a), its text set here.
    pub fn outlast(cost: &str) -> Ability {
        let mana = ManaCost::parse(cost).expect("bad outlast cost");
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            outlast: true,
            ..ActivatedAbility::new(
                vec![Cost::Mana(mana), Cost::Tap],
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
        })
        .with_text(&format!("Outlast {cost}"))
    }
}

impl Trigger {
    /// "Whenever you activate this creature's outlast ability" (rules
    /// 702.107a, 602.2b).
    pub fn activates_outlast_of_this() -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::AbilityActivated)
                .by(Who::You)
                .source(ObjectFilter::attached_self())
                .with(EventPredicate::KeywordAbility(ActivatedKeyword::Outlast)),
        )
    }
}
