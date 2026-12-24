use crate::helpers::*;
use crate::ids::IRONROOT_WARLORD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Ironroot Warlord: Ironroot Warlord's power is equal to the number of creatures you control.
// {3}{G}{W}: Create a 1/1 white Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRONROOT_WARLORD,
        "Ironroot Warlord",
        "{1}{G}{W}",
        &["Treefolk", "Soldier"],
        0,
        5,
    )
    .star_pt(true, false)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(creatures_you_control()),
            toughness: Amount::Fixed(5),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}{W}")],
            vec![],
            Effect::create_tokens(token("m20", token_ids::SOLDIER_1_1_WHITE), 1),
        )
        .with_text("{3}{G}{W}: Create a 1/1 white Soldier creature token."),
    )
}
