use crate::helpers::*;
use crate::ids::TURA_KENNERUD_SKYKNIGHT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tura Kennerüd, Skyknight: Flying
// Whenever you cast an instant or sorcery spell, create a 1/1 white Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TURA_KENNERUD_SKYKNIGHT,
        "Tura Kennerüd, Skyknight",
        "{2}{W}{U}{U}",
        &["Human", "Knight"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            Effect::create_tokens(token("dmu", token_ids::SOLDIER_1_1_WHITE), 1),
        )
        .with_text("Whenever you cast an instant or sorcery spell, create a 1/1 white Soldier creature token."),
    )
}
