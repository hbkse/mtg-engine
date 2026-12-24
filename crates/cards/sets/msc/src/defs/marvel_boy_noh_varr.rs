use crate::helpers::*;
use crate::ids::MARVEL_BOY_NOH_VARR;
use mtg_engine_core::ability::{Ability, ActivatedKeyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};

// Marvel Boy, Noh-Varr: Whenever another creature you control enters and whenever you activate a power-up ability, put a +1/+1 counter on Marvel Boy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARVEL_BOY_NOH_VARR,
        "Marvel Boy, Noh-Varr",
        "{1}{R/W}",
        &["Kree", "Soldier", "Hero"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        // Rule 702.193a: power-up abilities as a class.
        Ability::triggered(
            Trigger::AnyOf(vec![
                another_creature_enters(),
                Trigger::On(
                    EventFilter::new(EventKind::AbilityActivated)
                        .by(Who::You)
                        .with(EventPredicate::KeywordAbility(ActivatedKeyword::PowerUp)),
                ),
            ]),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever another creature you control enters and whenever you activate a power-up ability, put a +1/+1 counter on Marvel Boy."),
    )
}
