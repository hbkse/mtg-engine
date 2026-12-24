use crate::ids::CEASELESS_SEARBLADES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::*;

// Ceaseless Searblades: Whenever you activate an ability of an Elemental, this creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CEASELESS_SEARBLADES,
        "Ceaseless Searblades",
        "{3}{R}",
        &["Elemental", "Warrior"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            // Rule 602.2: mana abilities are activated abilities too.
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::You)
                    .source(ObjectFilter::permanent().subtype("Elemental"))
                    .with(EventPredicate::IncludingManaAbilities),
            ),
            vec![],
            Effect::pump_self(1, 0),
        )
        .with_text("Whenever you activate an ability of an Elemental, this creature gets +1/+0 until end of turn."),
    )
}
