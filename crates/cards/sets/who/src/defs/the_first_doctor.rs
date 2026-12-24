use crate::helpers::*;
use crate::ids::THE_FIRST_DOCTOR;
use mtg_engine_core::ability::{Ability, KeywordAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// The First Doctor: When The First Doctor enters, search your library and/or graveyard for a card named TARDIS, reveal it, and put it into your hand. If you search your library this way, shuffle.
// Whenever you cast a spell with cascade, put a +1/+1 counter on target artifact or creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_FIRST_DOCTOR,
        "The First Doctor",
        "{1}{W}{U}",
        &["Time Lord", "Doctor"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::search_and_or(
            vec![CardSource::Library, CardSource::Graveyard],
            |from| Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from,
                filter: ObjectFilter::in_zone(FilterZone::Any).named("TARDIS"),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
        ))
        .with_text("When The First Doctor enters, search your library and/or graveyard for a card named TARDIS, reveal it, and put it into your hand. If you search your library this way, shuffle."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().with_keyword_ability(KeywordAbility::Cascade, true),
            ),
            vec![TargetSpec::object(artifact_or_creature())],
            plus_one_counter_on(Objects::Target(0)),
        )
        .with_text("Whenever you cast a spell with cascade, put a +1/+1 counter on target artifact or creature."),
    )
}
