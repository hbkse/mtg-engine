use crate::helpers::*;
use crate::ids::GATHER_THE_PACK;
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Gather the Pack: Reveal the top five cards of your library. You may put a creature card from among them into your hand. Put the rest into your graveyard.
// Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, put up to two creature cards from among the revealed cards into your hand instead of one.
pub fn card() -> CardDefinition {
    let take = |max| Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::TopOfLibrary(5),
        filter: ObjectFilter::card_in_library().with_type(Creature),
        min: 0,
        max,
        destination: CardDestination::Hand,
        rest: RestDestination::Graveyard,
        together: vec![],
    };
    CardDefinition::sorcery(GATHER_THE_PACK, "Gather the Pack", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(5)),
            }),
            // Spell mastery: checked as the spell resolves.
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: count(instant_or_sorcery_in_your_graveyard()),
                    n: 2,
                },
                take(2),
                take(1),
            ),
        ]),
    )
}
