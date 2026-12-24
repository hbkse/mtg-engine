use crate::helpers::*;
use crate::ids::AVEN_TROOPER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Aven Trooper: Flying
// {2}{W}, Discard a card: This creature gets +1/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_TROOPER,
        "Aven Trooper",
        "{3}{W}",
        &["Bird", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}"), Cost::DiscardCard],
            vec![],
            Effect::pump_self(1, 2),
        )
        .with_text("{2}{W}, Discard a card: This creature gets +1/+2 until end of turn."),
    )
}
