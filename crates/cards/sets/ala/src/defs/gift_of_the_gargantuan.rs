use crate::ids::GIFT_OF_THE_GARGANTUAN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, Together};

// Gift of the Gargantuan: Look at the top four cards of your library. You may reveal a creature card and/or a land card from among them and put the revealed cards into your hand. Put the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GIFT_OF_THE_GARGANTUAN, "Gift of the Gargantuan", "{2}{G}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(4),
            filter: ObjectFilter::card_in_library().any_type(&[CardType::Creature, CardType::Land]),
            min: 0,
            max: 2,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryAnyOrder,
            // "a creature card and/or a land card": at most one of each.
            together: vec![Together::EachMatchesADifferent(vec![
                ObjectFilter::card_in_library().with_type(CardType::Creature),
                ObjectFilter::card_in_library().with_type(CardType::Land),
            ])],
        },
    )
}
