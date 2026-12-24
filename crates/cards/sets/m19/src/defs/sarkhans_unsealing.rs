use crate::helpers::*;
use crate::ids::SARKHANS_UNSEALING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sarkhan's Unsealing: Whenever you cast a creature spell with power 4, 5, or 6, this enchantment deals 4 damage to any target.
// Whenever you cast a creature spell with power 7 or greater, this enchantment deals 4 damage to each opponent and each creature and planeswalker they control.
pub fn card() -> CardDefinition {
    let creature_spell = || ObjectFilter::spell().with_type(CardType::Creature);
    CardDefinition::enchantment(SARKHANS_UNSEALING, "Sarkhan's Unsealing", "{3}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(creature_spell().min_power(4).max_power(6)),
                vec![TargetSpec::any_target()],
                Effect::damage(4, 0),
            )
            .with_text("Whenever you cast a creature spell with power 4, 5, or 6, this enchantment deals 4 damage to any target."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(creature_spell().min_power(7)),
                vec![],
                // Rule 120.4d: one instruction, all at once.
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Several(vec![
                        DamageTo::Players(PlayerRef::EachOpponent),
                        DamageTo::Each(creature_or_planeswalker().opponent_controls()),
                    ]),
                    amount: Amount::Fixed(4),
                },
            )
            .with_text("Whenever you cast a creature spell with power 7 or greater, this enchantment deals 4 damage to each opponent and each creature and planeswalker they control."),
        )
}
