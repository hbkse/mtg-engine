use crate::ids::ACQUIRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::CardSource;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Acquire: Search target opponent's library for an artifact card and put that card onto the battlefield under your control. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ACQUIRE, "Acquire", "{3}{U}{U}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::LibraryOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_library().with_type(CardType::Artifact),
                min: 0,
                max: 1,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("found"),
            Effect::PutOntoBattlefield {
                what: Objects::named("found"),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
            Effect::Shuffle {
                player: PlayerRef::Target(0),
            },
        ]),
    )
}
