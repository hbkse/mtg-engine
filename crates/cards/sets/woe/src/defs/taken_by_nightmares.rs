use crate::helpers::*;
use crate::ids::TAKEN_BY_NIGHTMARES;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Taken by Nightmares: Exile target creature. If you control an enchantment, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TAKEN_BY_NIGHTMARES, "Taken by Nightmares", "{2}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::when(
                you_control_one(
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .you_control(),
                ),
                Effect::scry(2),
            ),
        ]),
    )
}
