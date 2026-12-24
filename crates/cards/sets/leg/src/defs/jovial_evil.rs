use crate::helpers::*;
use crate::ids::JOVIAL_EVIL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jovial Evil: Jovial Evil deals X damage to target opponent, where X is twice the number of white creatures that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(JOVIAL_EVIL, "Jovial Evil", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Scaled(
                Box::new(count(
                    ObjectFilter::creature()
                        .color(Color::White)
                        .controlled_by_target(0),
                )),
                2,
            ),
        },
    )
}
