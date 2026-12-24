use crate::ids::EXPLOSIVE_WELCOME;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Objects};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Explosive Welcome: Explosive Welcome deals 5 damage to any target and 3 damage to any other target. Add {R}{R}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EXPLOSIVE_WELCOME, "Explosive Welcome", "{7}{R}").spell(
        vec![
            TargetSpec::any_target(),
            // Rules 115.3 / 601.2c: "any other target".
            TargetSpec::any_target().different_from_target(0),
        ],
        Effect::seq(vec![
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), Amount::Fixed(5)),
                    (DamageTo::Target(1), Amount::Fixed(3)),
                ],
            ),
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Red; 3])),
        ]),
    )
}
