use crate::ids::ENIGMATIC_INCARNATION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Enigmatic Incarnation: At the beginning of your end step, you may sacrifice another enchantment. If you do, search your library for a creature card with mana value equal to 1 plus the sacrificed enchantment's mana value, put that card onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ENIGMATIC_INCARNATION, "Enigmatic Incarnation", "{2}{G}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::You),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::permanent()
                            .with_type(CardType::Enchantment)
                            .you_control()
                            .other(),
                    },
                    // Rule 608.2h: the sacrificed enchantment's mana value as
                    // it last existed.
                    then: Some(Box::new(Effect::Search {
                        shuffle: true,
                        filter: ObjectFilter::card_in_library()
                            .with_type(CardType::Creature)
                            .mana_value_amount(Amount::Plus(
                                Box::new(Amount::Quantity {
                                    of: Objects::named("paid"),
                                    what: Quantity::ManaValue,
                                }),
                                1,
                            )),
                        max: Amount::Fixed(1),
                        together: vec![],
                        destination: CardDestination::Battlefield,
                    })),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of your end step, you may sacrifice another enchantment. If you do, search your library for a creature card with mana value equal to 1 plus the sacrificed enchantment's mana value, put that card onto the battlefield, then shuffle."),
        )
}
