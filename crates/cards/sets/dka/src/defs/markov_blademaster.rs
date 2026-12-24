use crate::ids::MARKOV_BLADEMASTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Markov Blademaster: Double strike (This creature deals both first-strike and regular combat damage.)
// Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARKOV_BLADEMASTER,
        "Markov Blademaster",
        "{1}{R}{R}",
        &["Vampire", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.",
        ),
    )
}
