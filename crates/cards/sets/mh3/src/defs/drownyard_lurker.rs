use crate::helpers::*;
use crate::ids::DROWNYARD_LURKER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Drownyard Lurker: Vigilance
// When you cast or cycle Drownyard Lurker, create a 0/1 colorless Eldrazi Spawn creature token with "Sacrifice this token: Add {C}."
// Cycling {2}{U} ({2}{U}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DROWNYARD_LURKER, "Drownyard Lurker", "{7}", &["Eldrazi", "Trilobite"], 7, 7)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::you_cast_this_spell(), Trigger::CycleThis]),
                vec![],
                Effect::create_tokens(token("mh3", token_ids::ELDRAZI_SPAWN), 1),
            )
            .with_text("When you cast or cycle Drownyard Lurker, create a 0/1 colorless Eldrazi Spawn creature token with \"Sacrifice this token: Add {C}.\""),
        )
        .with_ability(Ability::cycling("{2}{U}"))
}
