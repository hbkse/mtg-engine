use crate::ids::NIMBLE_LARCENIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Nimble Larcenist: Flying
// When this creature enters, target opponent reveals their hand. You choose an artifact, instant, or sorcery card from it and exile that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIMBLE_LARCENIST,
        "Nimble Larcenist",
        "{W}{U}{B}",
        &["Bird", "Rogue"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().with(Predicate::Type(vec![
                    CardType::Artifact,
                    CardType::Instant,
                    CardType::Sorcery,
                ])),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("When this creature enters, target opponent reveals their hand. You choose an artifact, instant, or sorcery card from it and exile that card."),
    )
}
