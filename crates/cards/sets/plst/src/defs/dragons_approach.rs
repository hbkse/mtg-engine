use crate::helpers::*;
use crate::ids::DRAGONS_APPROACH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dragon's Approach: Dragon's Approach deals 3 damage to each opponent. You may exile this spell and four cards named Dragon's Approach from your graveyard. If you do, search your library for a Dragon creature card, put it onto the battlefield, then shuffle.
// A deck can have any number of cards named Dragon's Approach.
pub fn card() -> CardDefinition {
    let copies = || {
        ObjectFilter::card_in_graveyard()
            .you_own()
            .named("Dragon's Approach")
    };
    CardDefinition::sorcery(DRAGONS_APPROACH, "Dragon's Approach", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            damage_each_opponent(3),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: count(copies()),
                    n: 4,
                },
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::ChooseObjects {
                            add_to_chosen: false,
                            chooser: PlayerRef::Controller,
                            filter: copies(),
                            count: Amount::Fixed(4),
                            per_type: false,
                            up_to: false,
                            together: vec![],
                        }
                        .named("chosen"),
                        Effect::exile(Objects::named("chosen")),
                        Effect::exile(Objects::This),
                        Effect::search_library(
                            ObjectFilter::card_in_library()
                                .with_type(CardType::Creature)
                                .subtype("Dragon"),
                            1,
                            CardDestination::Battlefield,
                        ),
                    ])),
                },
            ),
        ]),
    )
}
