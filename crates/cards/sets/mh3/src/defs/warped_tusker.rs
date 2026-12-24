use crate::helpers::*;
use crate::ids::WARPED_TUSKER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Warped Tusker: Reach
// When you cast or cycle Warped Tusker, create a 0/1 colorless Eldrazi Spawn creature token with "Sacrifice this token: Add {C}."
// Cycling {2}{G} ({2}{G}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WARPED_TUSKER, "Warped Tusker", "{7}", &["Eldrazi", "Boar", "Beast"], 6, 8)
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::you_cast_this_spell(), Trigger::CycleThis]),
                vec![],
                Effect::create_tokens(token("mh3", token_ids::ELDRAZI_SPAWN), 1),
            )
            .with_text("When you cast or cycle Warped Tusker, create a 0/1 colorless Eldrazi Spawn creature token with \"Sacrifice this token: Add {C}.\""),
        )
        .with_ability(Ability::cycling("{2}{G}"))
}
