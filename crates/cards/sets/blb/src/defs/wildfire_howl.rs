use crate::ids::WILDFIRE_HOWL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wildfire Howl: Gift a card (You may promise an opponent a gift as you cast this spell. If you do, they draw a card before its other effects.)
// Wildfire Howl deals 2 damage to each creature. If the gift was promised, instead Wildfire Howl deals 1 damage to any target and 2 damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WILDFIRE_HOWL, "Wildfire Howl", "{1}{R}{R}")
        .gift(Gift::Card)
        .spell(
            vec![TargetSpec::any_target().if_gift_promised()],
            Effect::if_else(
                Condition::GiftPromised,
                // "Instead": both at once (rules 120.3, 608.2h).
                Effect::damage_at_once(
                    Objects::This,
                    vec![
                        (DamageTo::Target(0), Amount::Fixed(1)),
                        (DamageTo::Each(ObjectFilter::creature()), Amount::Fixed(2)),
                    ],
                ),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::creature()),
                    amount: Amount::Fixed(2),
                },
            ),
        )
}
