use crate::ids::SEISMIC_SHIFT;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Seismic Shift: Destroy target land. Up to two target creatures can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEISMIC_SHIFT, "Seismic Shift", "{3}{R}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land)),
            TargetSpec::creature().optional().separate_word(),
            TargetSpec::creature().optional(),
        ],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::restrict(Objects::Target(1), Restriction::CantBlock),
            Effect::restrict(Objects::Target(2), Restriction::CantBlock),
        ]),
    )
}
