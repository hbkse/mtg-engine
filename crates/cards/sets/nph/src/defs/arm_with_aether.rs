use crate::helpers::*;
use crate::ids::ARM_WITH_AETHER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Arm with Aether: Until end of turn, creatures you control gain "Whenever this creature deals damage to an opponent, you may return target creature that player controls to its owner's hand."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ARM_WITH_AETHER, "Arm with Aether", "{2}{U}").spell(
        vec![],
        // Rule 611.2c: the creatures you control as this resolves.
        Effect::gain_ability(
            Objects::Matching(creatures_you_control()),
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    None,
                    DamageRecipient::Player(Who::Opponent),
                ),
                vec![TargetSpec::object(
                    ObjectFilter::creature().triggering_player_controls(),
                )],
                Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                },
            )
            .with_text("Whenever this creature deals damage to an opponent, you may return target creature that player controls to its owner's hand."),
        ),
    )
}
