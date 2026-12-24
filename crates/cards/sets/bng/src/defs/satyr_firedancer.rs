use crate::helpers::*;
use crate::ids::SATYR_FIREDANCER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Satyr Firedancer: Whenever an instant or sorcery spell you control deals damage to an opponent, this creature deals that much damage to target creature that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SATYR_FIREDANCER, "Satyr Firedancer", "{1}{R}", &["Satyr"], 1, 1)
        .also_type(CardType::Enchantment)
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    instant_or_sorcery_spell().you_control(),
                    None,
                    DamageRecipient::Player(Who::Opponent),
                ),
                vec![TargetSpec::object(
                    ObjectFilter::creature().triggering_player_controls(),
                )],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::EventAmount,
                },
            )
            .with_text("Whenever an instant or sorcery spell you control deals damage to an opponent, this creature deals that much damage to target creature that player controls."),
        )
}
