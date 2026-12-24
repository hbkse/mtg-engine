use crate::helpers::*;
use crate::ids::YOUNG_PYROMANCER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Young Pyromancer: Whenever you cast an instant or sorcery spell, create a 1/1 red Elemental creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YOUNG_PYROMANCER,
        "Young Pyromancer",
        "{1}{R}",
        &["Human", "Shaman"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            Effect::create_tokens(token("m14", token_ids::ELEMENTAL_1_1_RED), 1),
        )
        .with_text("Whenever you cast an instant or sorcery spell, create a 1/1 red Elemental creature token."),
    )
}
