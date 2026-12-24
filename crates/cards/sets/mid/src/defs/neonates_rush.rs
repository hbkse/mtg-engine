use crate::helpers::*;
use crate::ids::NEONATES_RUSH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Neonate's Rush: This spell costs {1} less to cast if you control a Vampire.
// Neonate's Rush deals 1 damage to target creature and 1 damage to its controller. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NEONATES_RUSH, "Neonate's Rush", "{2}{R}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(you_control_one(
                ObjectFilter::permanent().subtype("Vampire").you_control(),
            )),
        })
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::damage_at_once(
                    Objects::This,
                    vec![
                        (DamageTo::Target(0), Amount::Fixed(1)),
                        (
                            DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                            Amount::Fixed(1),
                        ),
                    ],
                ),
                Effect::draw(1),
            ]),
        )
}
