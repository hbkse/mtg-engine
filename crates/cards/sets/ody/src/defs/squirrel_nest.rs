use crate::helpers::*;
use crate::ids::SQUIRREL_NEST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Squirrel Nest: Enchant land
// Enchanted land has "{T}: Create a 1/1 green Squirrel creature token."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SQUIRREL_NEST,
        "Squirrel Nest",
        "{1}{G}{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(attached_has(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::create_tokens(token("pcy", token_ids::SQUIRREL), 1),
        )
        .with_text("{T}: Create a 1/1 green Squirrel creature token."),
    ))
}
