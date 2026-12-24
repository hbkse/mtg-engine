use crate::ids::PYRRHIC_REVIVAL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Pyrrhic Revival: Each player returns each creature card from their graveyard to the battlefield with an additional -1/-1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PYRRHIC_REVIVAL, "Pyrrhic Revival", "{3}{W/B}{W/B}{W/B}").spell(
        vec![],
        // Rule 400.7: all at once, each under its owner's control.
        // Rule 608.2c: each player puts their own.
        Effect::performed_by(
            PlayerRef::EachPlayer,
            Effect::PutOntoBattlefield {
                what: Objects::Matching(
                    ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                ),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![(CounterKind::MinusOneMinusOne, Amount::Fixed(1))],
            },
        ),
    )
}
