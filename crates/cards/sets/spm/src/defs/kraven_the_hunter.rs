use crate::helpers::*;
use crate::ids::KRAVEN_THE_HUNTER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kraven the Hunter: Trample
// Whenever a creature an opponent controls with the greatest power among creatures that player controls dies, draw a card and put a +1/+1 counter on Kraven the Hunter.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRAVEN_THE_HUNTER,
        "Kraven the Hunter",
        "{1}{B}{G}",
        &["Human", "Warrior", "Villain"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::creature()
                    .opponent_controls()
                    .greatest_power_among_its_controllers(),
            ),
            vec![],
            Effect::seq(vec![Effect::draw(1), plus_one_counter(Objects::This)]),
        )
        .with_text("Whenever a creature an opponent controls with the greatest power among creatures that player controls dies, draw a card and put a +1/+1 counter on Kraven the Hunter."),
    )
}
