use crate::helpers::*;
use crate::ids::LOOT_EXUBERANT_EXPLORER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Loot, Exuberant Explorer: You may play an additional land on each of your turns. {4}{G}{G}, {T}: Look at the top six cards of your library. You may reveal a creature card with mana value less than or equal to the number of lands you control from among them and put it onto the battlefield. Put the rest on the bottom in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOOT_EXUBERANT_EXPLORER,
        "Loot, Exuberant Explorer",
        "{2}{G}",
        &["Beast", "Noble"],
        1,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::AdditionalLand))
    .with_ability(Ability::activated(
        vec![mana("{4}{G}{G}"), Cost::Tap],
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(6),
            filter: ObjectFilter::card_in_library()
                .with_type(Creature)
                .max_mana_value_amount(Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::permanent().with_type(Land).you_control(),
                    ),
                    what: Aggregate::Count,
                }),
            min: 0,
            max: 1,
            destination: CardDestination::Battlefield,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        },
    ).with_text("{4}{G}{G}, {T}: Look at the top six cards of your library. You may reveal a creature card with mana value less than or equal to the number of lands you control from among them and put it onto the battlefield. Put the rest on the bottom in a random order."))
}
