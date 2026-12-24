use crate::helpers::*;
use crate::ids::SETESSAN_CHAMPION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Setessan Champion: Constellation — Whenever an enchantment you control enters, put a +1/+1 counter on this creature and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SETESSAN_CHAMPION,
        "Setessan Champion",
        "{2}{G}",
        &["Human", "Warrior"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            constellation(),
            vec![],
            Effect::seq(vec![plus_one_counter_on(Objects::This), Effect::draw(1)]),
        )
        .with_text("Constellation — Whenever an enchantment you control enters, put a +1/+1 counter on this creature and draw a card."),
    )
}
