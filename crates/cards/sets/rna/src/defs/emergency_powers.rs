use crate::helpers::*;
use crate::ids::EMERGENCY_POWERS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Emergency Powers: Each player shuffles their hand and graveyard into their library, then draws seven cards. Exile Emergency Powers.
// Addendum — If you cast this spell during your main phase, you may put a permanent card with mana value 7 or less from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EMERGENCY_POWERS, "Emergency Powers", "{5}{W}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::PutIntoLibrary {
                    what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer),
                        ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer),
                    ])),
                    position: LibraryPosition::Shuffled,
                }),
            },
            Effect::DrawCards {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(7),
            },
            Effect::exile(Objects::This),
            Effect::when(
                addendum(),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: permanent_card(FilterZone::Hand).max_mana_value(7),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ),
        ]),
    )
}
