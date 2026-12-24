use crate::helpers::*;
use crate::ids::CANYON_DRAKE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Canyon Drake: Flying
// {1}, Discard a card at random: This creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CANYON_DRAKE, "Canyon Drake", "{2}{R}{R}", &["Drake"], 1, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::DiscardAtRandom],
                vec![],
                Effect::pump_self(2, 0),
            )
            .with_text(
                "{1}, Discard a card at random: This creature gets +2/+0 until end of turn.",
            ),
        )
}
