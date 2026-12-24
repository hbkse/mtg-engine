use crate::helpers::*;
use crate::ids::SKITTERING_PRECURSOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Skittering Precursor: Devoid (This card has no color.)
// Menace
// Whenever you sacrifice a nontoken permanent, create a 0/1 colorless Eldrazi Spawn creature token with "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKITTERING_PRECURSOR,
        "Skittering Precursor",
        "{2}{R}",
        &["Eldrazi", "Drone"],
        3,
        3,
    )
    .devoid()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent().you_control().token(false)),
            vec![],
            Effect::create_tokens(token("mh3", token_ids::ELDRAZI_SPAWN), 1),
        )
        .with_text("Whenever you sacrifice a nontoken permanent, create a 0/1 colorless Eldrazi Spawn creature token with \"Sacrifice this token: Add {C}.\""),
    )
}
