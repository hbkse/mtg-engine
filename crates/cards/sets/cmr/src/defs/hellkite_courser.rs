use crate::helpers::*;
use crate::ids::HELLKITE_COURSER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Hellkite Courser: Flying
// When this creature enters, you may put a commander you own from the command zone onto the battlefield. It gains haste. Return it to the command zone at the beginning of the next end step.
pub fn card() -> CardDefinition {
    let commander = || {
        ObjectFilter::in_zone(FilterZone::Command)
            .commander()
            .you_own()
    };
    CardDefinition::creature(
        HELLKITE_COURSER,
        "Hellkite Courser",
        "{4}{R}{R}",
        &["Dragon"],
        6,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Matching(commander()),
                filter: commander(),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("commander"),
            gains_keyword_indefinitely(Objects::named("commander"), Keyword::Haste),
            // Rule 400.7: only while it's still that permanent.
            at_next_end_step(Effect::PutIntoCommandZone(Objects::named("commander"))),
        ]))
        .with_text("When this creature enters, you may put a commander you own from the command zone onto the battlefield. It gains haste. Return it to the command zone at the beginning of the next end step."),
    )
}
