use crate::ids::FLAMESPEAKERS_WILL;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flamespeaker's Will: Enchant creature you control
// Enchanted creature gets +1/+1.
// Whenever enchanted creature deals combat damage to a player, you may sacrifice this Aura. If you do, destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FLAMESPEAKERS_WILL,
        "Flamespeaker's Will",
        "{R}",
        ObjectFilter::creature().you_control(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::attached_self(),
                },
                then: Some(Box::new(Effect::Destroy(Objects::Target(0)))),
                otherwise: None,
            },
        )
        .with_text("Whenever enchanted creature deals combat damage to a player, you may sacrifice this Aura. If you do, destroy target artifact."),
    )
}
