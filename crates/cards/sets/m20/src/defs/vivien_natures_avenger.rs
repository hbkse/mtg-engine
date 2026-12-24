use crate::helpers::*;
use crate::ids::VIVIEN_NATURES_AVENGER;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vivien, Nature's Avenger: +1: Put three +1/+1 counters on up to one target creature.
// −1: Reveal cards from the top of your library until you reveal a creature card. Put that card into your hand and the rest on the bottom of your library in a random order.
// −6: Target creature gets +10/+10 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        VIVIEN_NATURES_AVENGER,
        "Vivien, Nature's Avenger",
        "{4}{G}{G}",
        "Vivien",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature().optional()],
            plus_one(Objects::Target(0), 3),
        )
        .with_text("+1: Put three +1/+1 counters on up to one target creature."),
    )
    .with_ability(
        Ability::loyalty(
            -1,
            vec![],
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                count: None,
                choose: None,
            },
        )
        .with_text("−1: Reveal cards from the top of your library until you reveal a creature card. Put that card into your hand and the rest on the bottom of your library in a random order."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![TargetSpec::creature()],
            pump_and_grant(0, 10, 10, Trample),
        )
        .with_text("−6: Target creature gets +10/+10 and gains trample until end of turn."),
    )
}
