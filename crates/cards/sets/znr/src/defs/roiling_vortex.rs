use crate::helpers::*;
use crate::ids::ROILING_VORTEX;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Roiling Vortex: At the beginning of each player's upkeep, this enchantment deals 1 damage to them.
// Whenever a player casts a spell, if no mana was spent to cast that spell, this enchantment deals 5 damage to that player.
// {R}: Your opponents can't gain life this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ROILING_VORTEX, "Roiling Vortex", "{1}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of each player's upkeep, this enchantment deals 1 damage to them."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::casts(Who::Any, ObjectFilter::spell()),
                Condition::AmountEquals {
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ManaSpentToCast,
                    },
                    n: 0,
                },
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(5),
                },
            )
            .with_text("Whenever a player casts a spell, if no mana was spent to cast that spell, this enchantment deals 5 damage to that player."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{R}")],
                vec![],
                Effect::player_gets(
                    PlayerRef::EachOpponent,
                    StaticAbility::cant_gain_life(Who::You),
                ),
            )
            .with_text("{R}: Your opponents can't gain life this turn."),
        )
}
