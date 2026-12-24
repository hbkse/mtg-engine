use crate::helpers::*;
use crate::ids::BRONZE_CUDGELS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Bronze Cudgels: {2}: Until end of turn, equipped creature gets +X/+0, where X is the number of times this ability has resolved this turn.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BRONZE_CUDGELS, "Bronze Cudgels", "{1}", "{1}").with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::Pump {
                what: Objects::Attached,
                power: Amount::ThisAbilityResolutionsThisTurn,
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{2}: Until end of turn, equipped creature gets +X/+0, where X is the number of times this ability has resolved this turn."),
    )
}
