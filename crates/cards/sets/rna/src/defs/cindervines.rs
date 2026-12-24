use crate::helpers::*;
use crate::ids::CINDERVINES;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cindervines: Whenever an opponent casts a noncreature spell, this enchantment deals 1 damage to that player.
// {1}, Sacrifice this enchantment: Destroy target artifact or enchantment. This enchantment deals 2 damage to that permanent's controller.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CINDERVINES, "Cindervines", "{R}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::Opponent, ObjectFilter::spell().not_type(CardType::Creature)),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Whenever an opponent casts a noncreature spell, this enchantment deals 1 damage to that player."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
                )],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Target(0)),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                        amount: Amount::Fixed(2),
                    },
                ]),
            )
            .with_text("{1}, Sacrifice this enchantment: Destroy target artifact or enchantment. This enchantment deals 2 damage to that permanent's controller."),
        )
}
