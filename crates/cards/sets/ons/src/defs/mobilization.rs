use crate::helpers::*;
use crate::ids::MOBILIZATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Mobilization: Soldier creatures have vigilance.
// {2}{W}: Create a 1/1 white Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MOBILIZATION, "Mobilization", "{2}{W}")
        .with_ability(Ability::grant(
            ObjectFilter::creature().subtype("Soldier"),
            Vigilance,
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W}")],
                vec![],
                Effect::create_tokens(token("10e", token_ids::SOLDIER_1_1_WHITE), 1),
            )
            .with_text("{2}{W}: Create a 1/1 white Soldier creature token."),
        )
}
