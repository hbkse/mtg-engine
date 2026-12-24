use crate::ids::COUNTERBALANCE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Counterbalance: Whenever an opponent casts a spell, you may reveal the top card of your library. If you do, counter that spell if it has the same mana value as the revealed card.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::enchantment(COUNTERBALANCE, "Counterbalance", "{U}{U}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            vec![],
            Effect::when(
                // A card to reveal.
                Condition::Matches {
                    what: top(),
                    filter: ObjectFilter::card_in_library(),
                },
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::Reveal(top()),
                        Effect::when(
                            Condition::Matches {
                                what: Objects::Triggering,
                                filter: ObjectFilter::spell().mana_value_amount(Amount::Quantity {
                                    of: top(),
                                    what: Quantity::ManaValue,
                                }),
                            },
                            Effect::counter(Objects::Triggering),
                        ),
                    ])),
                },
            ),
        )
        .with_text("Whenever an opponent casts a spell, you may reveal the top card of your library. If you do, counter that spell if it has the same mana value as the revealed card."),
    )
}
