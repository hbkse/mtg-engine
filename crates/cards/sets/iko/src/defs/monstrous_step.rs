use crate::ids::MONSTROUS_STEP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Monstrous Step: Target creature gets +7/+7 until end of turn. Up to one other target creature blocks it this turn if able.
// Cycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MONSTROUS_STEP, "Monstrous Step", "{4}{G}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            vec![
                TargetSpec::creature(),
                TargetSpec::object(ObjectFilter::creature().other_than_target(0)).optional(),
            ],
            Effect::seq(vec![
                Effect::pump(0, 7, 7),
                Effect::must_block(Objects::Target(1), Objects::TargetAsChosen(0)),
            ]),
        )
}
