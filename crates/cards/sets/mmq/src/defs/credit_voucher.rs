use crate::helpers::*;
use crate::ids::CREDIT_VOUCHER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Credit Voucher: {2}, {T}, Sacrifice this artifact: Shuffle any number of cards from your hand into your library, then draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CREDIT_VOUCHER, "Credit Voucher", "{2}")
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Controller),
                        filter: ObjectFilter::card_in_hand().you_own(),
                        min: 0,
                        max: u32::MAX,
                        destination: CardDestination::Stay,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }.named("taken"),
                    Effect::PutIntoLibrary {
                        what: Objects::named("taken"),
                        position: LibraryPosition::Shuffled,
                    }.named("put away"),
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::named("put away"),
                    },
                ]),
            )
            .with_text("{2}, {T}, Sacrifice this artifact: Shuffle any number of cards from your hand into your library, then draw that many cards."),
        )
}
