use crate::helpers::*;
use crate::ids::MOONVEIL_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Moonveil Dragon: Flying
// {R}: Each creature you control gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOONVEIL_DRAGON,
        "Moonveil Dragon",
        "{3}{R}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            pump_all(creatures_you_control(), Amount::Fixed(1)),
        )
        .with_text("{R}: Each creature you control gets +1/+0 until end of turn."),
    )
}
