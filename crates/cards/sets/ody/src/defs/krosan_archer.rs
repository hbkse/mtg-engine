use crate::helpers::*;
use crate::ids::KROSAN_ARCHER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Krosan Archer: Reach (This creature can block creatures with flying.)
// {G}, Discard a card: This creature gets +0/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KROSAN_ARCHER,
        "Krosan Archer",
        "{3}{G}",
        &["Centaur", "Archer"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::DiscardCard],
            vec![],
            Effect::pump_self(0, 2),
        )
        .with_text("{G}, Discard a card: This creature gets +0/+2 until end of turn."),
    )
}
