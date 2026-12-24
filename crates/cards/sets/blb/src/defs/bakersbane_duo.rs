use crate::helpers::*;
use crate::ids::BAKERSBANE_DUO;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bakersbane Duo: When this creature enters, create a Food token.
// Whenever you expend 4, this creature gets +1/+1 until end of turn. (You expend 4 as you spend your fourth total mana to cast spells during a turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BAKERSBANE_DUO,
        "Bakersbane Duo",
        "{1}{G}",
        &["Squirrel", "Raccoon"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], create_food())
            .with_text("When this creature enters, create a Food token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::expend(Who::You, 4),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever you expend 4, this creature gets +1/+1 until end of turn."),
    )
}
