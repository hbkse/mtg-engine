use crate::ids::BURLFIST_OAK;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Burlfist Oak: Whenever you draw a card, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BURLFIST_OAK,
        "Burlfist Oak",
        "{2}{G}{G}",
        &["Treefolk"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Whenever you draw a card, this creature gets +2/+2 until end of turn."),
    )
}
