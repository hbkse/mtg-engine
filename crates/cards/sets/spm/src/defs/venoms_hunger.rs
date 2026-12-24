use crate::helpers::*;
use crate::ids::VENOMS_HUNGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Venom's Hunger: This spell costs {2} less to cast if you control a Villain.
// Destroy target creature. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VENOMS_HUNGER, "Venom's Hunger", "{4}{B}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(control_at_least(
                ObjectFilter::permanent().subtype("Villain"),
                1,
            )),
        })
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::gain_life(2),
            ]),
        )
}
