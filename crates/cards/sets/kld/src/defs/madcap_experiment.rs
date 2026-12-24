use crate::ids::MADCAP_EXPERIMENT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, DamageTo, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Madcap Experiment: Reveal cards from the top of your library until you reveal an artifact card. Put that card onto the battlefield and the rest on the bottom of your library in a random order. Madcap Experiment deals damage to you equal to the number of cards revealed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MADCAP_EXPERIMENT, "Madcap Experiment", "{3}{R}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 701.20a / 608.2c: every revealed card, the artifact
            // included, is `Objects::named("all revealed")` while it stays in the library.
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library().with_type(CardType::Artifact),
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                count: None,
                choose: None,
            }
            .named("revealed"),
            // Rule 608.2h: the number revealed, counted now.
            Effect::SetX(Amount::Aggregate {
                over: Objects::named("all revealed"),
                what: Aggregate::Count,
            }),
            Effect::put_onto_battlefield(Objects::named("revealed")),
            Effect::PutIntoLibrary {
                what: Objects::named("all revealed"),
                position: LibraryPosition::BottomInRandomOrder,
            },
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::X,
            },
        ]),
    )
}
