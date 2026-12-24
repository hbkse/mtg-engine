use crate::helpers::*;
use crate::ids::GOBLIN_BOMB;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Goblin Bomb: At the beginning of your upkeep, you may flip a coin. If you win the flip, put a fuse counter on this enchantment. If you lose the flip, remove a fuse counter from this enchantment.
// Remove five fuse counters from this enchantment and sacrifice it: It deals 20 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GOBLIN_BOMB, "Goblin Bomb", "{1}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::flip_coin(
                        Some(put_counters(Objects::This, named("fuse"), 1)),
                        Some(Effect::RemoveCounters {
                            from: Objects::This,
                            counter: named("fuse"),
                            count: Amount::Fixed(1),
                        }),
                    )),
                },
            )
            .with_text("At the beginning of your upkeep, you may flip a coin. If you win the flip, put a fuse counter on this enchantment. If you lose the flip, remove a fuse counter from this enchantment."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::RemoveCounters {
                        counter: named("fuse"),
                        count: 5,
                    },
                    Cost::SacrificeThis,
                ],
                vec![TargetSpec::player_or_planeswalker()],
                Effect::damage(20, 0),
            )
            .with_text("Remove five fuse counters from this enchantment and sacrifice it: It deals 20 damage to target player or planeswalker."),
        )
}
