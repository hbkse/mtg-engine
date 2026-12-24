use crate::helpers::*;
use crate::ids::JADE_MAGE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Jade Mage: {2}{G}: Create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JADE_MAGE, "Jade Mage", "{1}{G}", &["Human", "Shaman"], 2, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{2}{G}")],
                vec![],
                Effect::create_tokens(token("m12", token_ids::SAPROLING), 1),
            )
            .with_text("{2}{G}: Create a 1/1 green Saproling creature token."),
        )
}
