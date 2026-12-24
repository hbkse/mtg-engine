use crate::ids::DRAKUSETH_MAW_OF_FLAMES;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::{Amount, DamageTo, Objects};
use mtg_engine_core::target::TargetSpec;

// Drakuseth, Maw of Flames: Flying. Whenever Drakuseth attacks, Drakuseth deals 4 damage to any target and 3 damage to each of up to two other targets.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAKUSETH_MAW_OF_FLAMES,
        "Drakuseth, Maw of Flames",
        "{4}{R}{R}{R}",
        &["Dragon"],
        7,
        7,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(Ability::triggered(
        Trigger::this_attacks(),
        vec![
            TargetSpec::any_target(),
            TargetSpec::any_target().optional(),
            TargetSpec::any_target().optional(),
        ],
        Effect::damage_at_once(Objects::This, vec![(DamageTo::Target(0), Amount::Fixed(4)), (DamageTo::Target(1), Amount::Fixed(3)), (DamageTo::Target(2), Amount::Fixed(3))]),
    ).with_text("Whenever Drakuseth attacks, Drakuseth deals 4 damage to any target and 3 damage to each of up to two other targets."))
}
