use crate::helpers::*;
use crate::ids::ASSERT_PERFECTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Assert Perfection: Target creature you control gets +1/+0 until end of turn. It deals damage equal to its power to up to one target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ASSERT_PERFECTION, "Assert Perfection", "{1}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creature())
                .optional()
                .separate_word(),
        ],
        Effect::seq(vec![
            Effect::pump(0, 1, 0),
            Effect::DealDamage {
                from: Objects::Target(0),
                to: DamageTo::Target(1),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
        ]),
    )
}
