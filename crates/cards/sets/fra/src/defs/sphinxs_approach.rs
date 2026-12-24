use crate::helpers::*;
use crate::ids::SPHINXS_APPROACH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Sphinx's Approach: Draw two cards. Then you may exile this spell and four cards named Sphinx's Approach from your graveyard. If you do, search your library for a Sphinx creature card, put it onto the battlefield, then shuffle. A deck can have any number of cards named Sphinx's Approach.
pub fn card() -> CardDefinition {
    {
        let named = ObjectFilter::card_in_graveyard()
            .you_control()
            .named("Sphinx's Approach");
        CardDefinition::instant(SPHINXS_APPROACH, "Sphinx's Approach", "{1}{U}{U}").spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                // The optional cost can be paid only with four of them there.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(named.clone()),
                        n: 4,
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::exile(Objects::This),
                            Effect::ChooseCards {
                                chooser: PlayerRef::Controller,
                                from: CardSource::Graveyard,
                                filter: named,
                                min: 4,
                                max: 4,
                                destination: CardDestination::Exile,
                                rest: RestDestination::Stay,
                                together: vec![],
                            },
                            Effect::search_library(
                                ObjectFilter::card_in_library()
                                    .with_type(CardType::Creature)
                                    .subtype("Sphinx"),
                                1,
                                CardDestination::Battlefield,
                            ),
                        ])),
                    },
                ),
            ]),
        )
    }
}
