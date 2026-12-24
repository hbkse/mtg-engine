use crate::helpers::*;
use crate::ids::DELIRIUM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Condition, DamageShield, DamageTo, Effect, Objects, PlayerRef, Quantity,
};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Delirium: Cast this spell only during an opponent's turn.
// Tap target creature that player controls. That creature deals damage equal to its power to the player. Prevent all combat damage that would be dealt to and dealt by the creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DELIRIUM, "Delirium", "{1}{B}{R}")
        .with_ability(Ability::CastOnly(Condition::Not(Box::new(
            Condition::YourTurn,
        ))))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::ActivePlayer),
            )],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                deals_its(
                    Objects::Target(0),
                    DamageTo::Players(PlayerRef::ActivePlayer),
                    Quantity::Power,
                ),
                DamageShield::to(DamageTo::Target(0)).combat().effect(),
                DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
            ]),
        )
}
