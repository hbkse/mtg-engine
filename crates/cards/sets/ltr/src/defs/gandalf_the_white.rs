use crate::helpers::*;
use crate::ids::GANDALF_THE_WHITE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::*;

// Gandalf the White: Flash
// You may cast legendary spells and artifact spells as though they had flash.
// If a legendary permanent or an artifact entering or leaving the battlefield causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time.
pub fn card() -> CardDefinition {
    let legendary_or = |zone| {
        let any = || ObjectFilter::in_zone(FilterZone::Any);
        ObjectFilter::in_zone(zone).any_of(vec![
            any().supertype(Supertype::Legendary),
            any().with_type(CardType::Artifact),
        ])
    };
    let legendary_or_artifact = || legendary_or(FilterZone::Battlefield);
    CardDefinition::creature(
        GANDALF_THE_WHITE,
        "Gandalf the White",
        "{3}{W}{W}",
        &["Avatar", "Wizard"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
        spells: legendary_or(FilterZone::Any),
    }))
    // Rule 603.2d: a permanent either enters or leaves, so an event matches
    // at most one of these two.
    .with_ability(Ability::Static(
        StaticAbility::triggers_additional_time_caused_by(
            ObjectFilter::permanent().you_control(),
            EventFilter::enters(legendary_or_artifact()),
        ),
    ))
    .with_ability(Ability::Static(
        StaticAbility::triggers_additional_time_caused_by(
            ObjectFilter::permanent().you_control(),
            EventFilter::leaves_battlefield(legendary_or_artifact()),
        ),
    ))
}
