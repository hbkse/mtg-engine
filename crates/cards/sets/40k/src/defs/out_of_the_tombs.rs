use crate::helpers::*;
use crate::ids::OUT_OF_THE_TOMBS;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, Quantity,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Out of the Tombs: At the beginning of your upkeep, put two eon counters on this enchantment, then mill cards equal to the number of eon counters on it.
// If you would draw a card while your library has no cards in it, instead return a creature card from your graveyard to the battlefield. If you can't, you lose the game.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OUT_OF_THE_TOMBS, "Out of the Tombs", "{2}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    put_counters(Objects::This, named("eon"), 2),
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("eon")),
                        },
                    },
                ]),
            )
            .with_text("At the beginning of your upkeep, put two eon counters on this enchantment, then mill cards equal to the number of eon counters on it."),
        )
        // Rules 614.1a / 614.11: a draw replaced by another action.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::You,
                condition: Some(Condition::AmountEquals {
                    amount: count(ObjectFilter::card_in_library().you_control()),
                    n: 0,
                }),
                already_drawn: 0,
            },
            instead: Instead::Effect(Box::new(Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: creature_card_in_your_graveyard(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("returned"),
                // Rule 104.3e: an effect says a player loses.
                Effect::when(
                    Condition::Not(Box::new(Condition::AmountAtLeast {
                        amount: Amount::named("returned"),
                        n: 1,
                    })),
                    Effect::LoseGame {
                        player: PlayerRef::Controller,
                    },
                ),
            ]))),
        }))
}
