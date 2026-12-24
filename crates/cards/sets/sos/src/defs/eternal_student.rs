use crate::helpers::*;
use crate::ids::ETERNAL_STUDENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Eternal Student: {1}{B}, Exile this card from your graveyard: Create two 1/1 white and black Inkling creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ETERNAL_STUDENT, "Eternal Student", "{3}{B}", &["Zombie", "Warlock"], 4, 2)
        .with_ability(
            Ability::Activated(ActivatedAbility {
                from_graveyard: true,
                ..ActivatedAbility::new(
                    vec![mana("{1}{B}"), Cost::ExileThis],
                    vec![],
                    Effect::create_tokens(token("sos", token_ids::INKLING_1_1_WHITE_BLACK), 2),
                )
            })
            .with_text("{1}{B}, Exile this card from your graveyard: Create two 1/1 white and black Inkling creature tokens with flying."),
        )
}
