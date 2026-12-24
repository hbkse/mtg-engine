use crate::helpers::*;
use crate::ids::SEARCH_FOR_SURVIVORS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Search for Survivors: Reorder your graveyard at random. An opponent chooses a card at random in your graveyard. If it's a creature card, put it onto the battlefield. Otherwise, exile it.
pub fn card() -> CardDefinition {
    let yours = || ObjectFilter::card_in_graveyard().you_own();
    CardDefinition::sorcery(SEARCH_FOR_SURVIVORS, "Search for Survivors", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ReorderGraveyardAtRandom(PlayerRef::Controller),
            Effect::ChooseAtRandom {
                among: Objects::Matching(yours()),
                filter: yours(),
                count: 1,
            }
            .named("chosen"),
            Effect::if_else(
                Condition::Matches {
                    what: Objects::named("chosen"),
                    filter: yours().with_type(CardType::Creature),
                },
                Effect::put_onto_battlefield(Objects::named("chosen")),
                Effect::exile(Objects::named("chosen")),
            ),
        ]),
    )
}
