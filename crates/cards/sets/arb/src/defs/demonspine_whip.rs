use crate::helpers::*;
use crate::ids::DEMONSPINE_WHIP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Demonspine Whip: {X}: Equipped creature gets +X/+0 until end of turn.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(DEMONSPINE_WHIP, "Demonspine Whip", "{B}{R}", "{1}").with_ability(
        Ability::activated(
            vec![mana("{X}")],
            vec![],
            Effect::Pump {
                what: Objects::Attached,
                power: Amount::X,
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{X}: Equipped creature gets +X/+0 until end of turn."),
    )
}
