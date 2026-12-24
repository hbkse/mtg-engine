use crate::ids::SAHEELIS_SILVERWING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Saheeli's Silverwing: Flying
// When this creature enters, look at the top card of target opponent's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAHEELIS_SILVERWING,
        "Saheeli's Silverwing",
        "{4}",
        &["Drake"],
        2,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryOf {
                    of: PlayerRef::Target(0),
                    count: 1,
                },
                filter: ObjectFilter::card_in_library(),
                min: 0,
                max: 0,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("When this creature enters, look at the top card of target opponent's library."),
    )
}
