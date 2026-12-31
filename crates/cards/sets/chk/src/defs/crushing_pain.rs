use crate::ids::CRUSHING_PAIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Crushing Pain: Crushing Pain deals 6 damage to target creature that was dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRUSHING_PAIN, "Crushing Pain", "{1}{R}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().was_dealt_damage_this_turn(),
            )],
            Effect::damage(6, 0),
        )
}
