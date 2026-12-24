use crate::helpers::*;
use crate::ids::KINDLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kindle: Kindle deals X damage to any target, where X is 2 plus the number of cards named Kindle in all graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KINDLE, "Kindle", "{1}{R}")
        // Rule 608.2n: this card is still on the stack as they're counted.
        .spell(
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Plus(
                    Box::new(count(ObjectFilter::card_in_graveyard().named("Kindle"))),
                    2,
                ),
            },
        )
}
