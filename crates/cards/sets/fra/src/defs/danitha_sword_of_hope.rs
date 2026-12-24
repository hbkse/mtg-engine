use crate::helpers::*;
use crate::ids::DANITHA_SWORD_OF_HOPE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Danitha, Sword of Hope: First strike
// Whenever you cast an Equipment spell or a spell that targets a creature you control, draw a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DANITHA_SWORD_OF_HOPE,
        "Danitha, Sword of Hope",
        "{2}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[FirstStrike])
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::you_cast(ObjectFilter::spell().any_of(vec![
                ObjectFilter::spell().subtype("Equipment"),
                ObjectFilter::spell().targeting(creatures_you_control()),
            ])),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast an Equipment spell or a spell that targets a creature you control, draw a card. This ability triggers only once each turn."),
    )
}
