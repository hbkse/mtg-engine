use crate::helpers::*;
use crate::ids::SELESNYA_EVANGEL;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Selesnya Evangel: {1}, {T}, Tap an untapped creature you control: Create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SELESNYA_EVANGEL, "Selesnya Evangel", "{G}{W}", &["Elf", "Shaman"], 1, 2)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::Tap,
                    Cost::tap_matching(creatures_you_control().tapped(false), 1),
                ],
                vec![],
                Effect::create_tokens(token("rav", token_ids::SAPROLING), 1),
            )
            .with_text("{1}, {T}, Tap an untapped creature you control: Create a 1/1 green Saproling creature token."),
        )
}
