use crate::ids::PARASITIC_GRASP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Parasitic Grasp: Cleave {1}{B}{B} (You may cast this spell for its cleave cost. If you do, remove the words in square brackets.)
// Parasitic Grasp deals 3 damage to target [Human] creature. You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PARASITIC_GRASP, "Parasitic Grasp", "{1}{B}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().subtype("Human"),
            )],
            Effect::seq(vec![Effect::damage(3, 0), Effect::gain_life(3)]),
        )
        .with_cleave(
            "{1}{B}{B}",
            vec![TargetSpec::creature()],
            Effect::seq(vec![Effect::damage(3, 0), Effect::gain_life(3)]),
        )
}
