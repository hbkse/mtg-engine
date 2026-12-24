use crate::helpers::*;
use crate::ids::BRIARBRIDGE_TRACKER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Briarbridge Tracker: Vigilance
// When this creature enters, investigate.
// As long as you control a token, this creature gets +2/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIARBRIDGE_TRACKER,
        "Briarbridge Tracker",
        "{2}{G}",
        &["Human", "Scout"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::investigate())
            .with_text("When this creature enters, investigate."),
    )
    .with_ability(Ability::as_long_as(
        control_at_least(ObjectFilter::permanent().token(true), 1),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
}
