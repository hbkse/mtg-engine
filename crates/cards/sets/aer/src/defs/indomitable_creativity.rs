use crate::helpers::*;
use crate::ids::INDOMITABLE_CREATIVITY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Indomitable Creativity: Destroy X target artifacts and/or creatures. For each permanent destroyed this way, its controller reveals cards from the top of their library until an artifact or creature card is revealed and exiles that card. Those players put the exiled cards onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        INDOMITABLE_CREATIVITY,
        "Indomitable Creativity",
        "{X}{R}{R}{R}",
    )
    .spell(
        vec![TargetSpec::object(artifact_or_creature()).exactly(Amount::X)],
        Effect::seq(vec![
            Effect::Destroy(Objects::EachTarget).named("destroyed"),
            // Rule 608.2h: for each permanent destroyed this way, its
            // controller as it last existed.
            Effect::ForEachObject {
                what: Objects::named("destroyed"),
                effect: Box::new(Effect::RevealUntil {
                    player: PlayerRef::ItsController,
                    filter: ObjectFilter::card_in_library()
                        .any_type(&[CardType::Artifact, CardType::Creature]),
                    destination: CardDestination::ExileWithSource,
                    rest: RestDestination::Stay,
                    count: None,
                    choose: None,
                }),
            },
            // Each puts their own exiled cards onto the battlefield (they
            // are in the owner's library, so the owner controls them).
            Effect::PutOntoBattlefield {
                what: Objects::ExiledWithThis,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
            // "Those players ... shuffle": only a player who lost a
            // permanent to this (its previous controller, rule 701.24a) and
            // so revealed.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::when(
                    Condition::Happened {
                        event: EventFilter::new(EventKind::Destroyed)
                            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        window: Window::ThisResolution,
                    },
                    Effect::Shuffle {
                        player: PlayerRef::ThatPlayer,
                    },
                )),
            },
        ]),
    )
}
