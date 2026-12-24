use crate::helpers::*;
use crate::ids::MYR_MATRIX;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Myr Matrix: Indestructible (Effects that say "destroy" don't destroy this artifact.)
// Myr creatures get +1/+1.
// {5}: Create a 1/1 colorless Myr artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MYR_MATRIX, "Myr Matrix", "{5}")
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(Ability::anthem(
            ObjectFilter::creature().subtype("Myr"),
            1,
            1,
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{5}")],
                vec![],
                Effect::create_tokens(token("dst", token_ids::MYR_1_1_COLORLESS), 1),
            )
            .with_text("{5}: Create a 1/1 colorless Myr artifact creature token."),
        )
}
