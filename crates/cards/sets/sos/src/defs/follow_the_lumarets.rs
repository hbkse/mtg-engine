use crate::helpers::*;
use crate::ids::FOLLOW_THE_LUMARETS;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Follow the Lumarets: Infusion — Look at the top four cards of your library. You may reveal a creature or land card from among them and put it into your hand. If you gained life this turn, you may instead reveal two creature and/or land cards from among them and put them into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FOLLOW_THE_LUMARETS, "Follow the Lumarets", "{1}{G}").spell(vec![], {
        let look = |max: u32| Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(4),
            filter: ObjectFilter::card_in_library().any_type(&[Creature, Land]),
            min: 0,
            max,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        };
        Effect::if_else(gained_life_this_turn(), look(2), look(1))
    })
}
