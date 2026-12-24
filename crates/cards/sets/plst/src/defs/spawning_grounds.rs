use crate::helpers::*;
use crate::ids::SPAWNING_GROUNDS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Spawning Grounds: Enchant land
// Enchanted land has "{T}: Create a 5/5 green Beast creature token with trample."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SPAWNING_GROUNDS,
        "Spawning Grounds",
        "{6}{G}{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(have(
        ObjectFilter::attached(),
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::create_tokens(token("c18", token_ids::BEAST_5_5_GREEN), 1),
        )
        .with_text("{T}: Create a 5/5 green Beast creature token with trample."),
    ))
}
