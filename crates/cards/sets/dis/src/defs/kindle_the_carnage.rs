use crate::ids::KINDLE_THE_CARNAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Kindle the Carnage: Discard a card at random. If you do, Kindle the Carnage deals damage equal to that card's mana value to each creature. You may repeat this process any number of times.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KINDLE_THE_CARNAGE, "Kindle the Carnage", "{1}{R}{R}").spell(
        vec![],
        // Rule 608.2c: the process, again as often as its controller says.
        Effect::may_repeat(Effect::seq(vec![
            Effect::DiscardAtRandom {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            }
            .named("discarded"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("discarded"),
                    n: 1,
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::creature()),
                    amount: Amount::Quantity {
                        of: Objects::named("discarded"),
                        what: Quantity::ManaValue,
                    },
                },
            ),
        ])),
    )
}
