use crate::helpers::*;
use crate::ids::CONCH_HORN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Conch Horn: {1}, {T}, Sacrifice this artifact: Draw two cards, then put a card from your hand on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CONCH_HORN, "Conch Horn", "{2}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::TopOfLibrary,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("{1}, {T}, Sacrifice this artifact: Draw two cards, then put a card from your hand on top of your library."),
    )
}
