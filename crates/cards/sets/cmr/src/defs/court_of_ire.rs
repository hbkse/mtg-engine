use crate::ids::COURT_OF_IRE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Court of Ire: When this enchantment enters, you become the monarch.
// At the beginning of your upkeep, this enchantment deals 2 damage to any target. If you're the monarch, it deals 7 damage instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COURT_OF_IRE, "Court of Ire", "{3}{R}{R}")
        .with_ability(
            Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
                .with_text("When this enchantment enters, you become the monarch."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::any_target()],
                // "Instead" is settled as the ability resolves.
                Effect::if_else(
                    Condition::you_are_the_monarch(),
                    Effect::damage(7, 0),
                    Effect::damage(2, 0),
                ),
            )
            .with_text("At the beginning of your upkeep, this enchantment deals 2 damage to any target. If you're the monarch, it deals 7 damage instead."),
        )
}
