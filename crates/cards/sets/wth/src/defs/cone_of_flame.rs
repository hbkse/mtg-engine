use crate::ids::CONE_OF_FLAME;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::{Amount, DamageTo, Objects};
use mtg_engine_core::target::TargetSpec;

// Cone of Flame: Cone of Flame deals 1 damage to any target, 2 damage to another target, and 3 damage to a third target.
pub fn card() -> CardDefinition {
    // One instance of the word "target" (rule 115.3): three different
    // targets.
    CardDefinition::sorcery(CONE_OF_FLAME, "Cone of Flame", "{3}{R}{R}").spell(
        vec![
            TargetSpec::any_target(),
            TargetSpec::any_target(),
            TargetSpec::any_target(),
        ],
        Effect::damage_at_once(
            Objects::This,
            vec![
                (DamageTo::Target(0), Amount::Fixed(1)),
                (DamageTo::Target(1), Amount::Fixed(2)),
                (DamageTo::Target(2), Amount::Fixed(3)),
            ],
        ),
    )
}
