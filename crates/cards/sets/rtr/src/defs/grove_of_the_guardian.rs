use crate::helpers::*;
use crate::ids::GROVE_OF_THE_GUARDIAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::*;

// Grove of the Guardian: {T}: Add {C}.
// {3}{G}{W}, {T}, Tap two untapped creatures you control, Sacrifice this land: Create an 8/8 green and white Elemental creature token with vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::land(GROVE_OF_THE_GUARDIAN, "Grove of the Guardian")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{3}{G}{W}"),
                    Cost::Tap,
                    Cost::tap_matching(creatures_you_control().tapped(false), 2),
                    Cost::SacrificeThis,
                ],
                vec![],
                Effect::create_tokens(token("rtr", token_ids::ELEMENTAL_8_8_WHITE_GREEN), 1),
            )
            .with_text("{3}{G}{W}, {T}, Tap two untapped creatures you control, Sacrifice this land: Create an 8/8 green and white Elemental creature token with vigilance."),
        )
}
