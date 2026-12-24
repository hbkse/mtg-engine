use crate::ids::HEART_PIERCER_BOW;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Heart-Piercer Bow: Whenever equipped creature attacks, this Equipment deals 1 damage to target creature defending player controls.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HEART_PIERCER_BOW, "Heart-Piercer Bow", "{2}", "{1}").with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::damage(1, 0),
        )
        .with_text("Whenever equipped creature attacks, this Equipment deals 1 damage to target creature defending player controls."),
    )
}
