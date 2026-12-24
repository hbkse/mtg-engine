use crate::helpers::*;
use crate::ids::QUAKE_AGENT_OF_S_H_I_E_L_D;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Quake, Agent of S.H.I.E.L.D.: Seismic Takedown — Whenever you cast a noncreature spell, tap target creature or land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUAKE_AGENT_OF_S_H_I_E_L_D,
        "Quake, Agent of S.H.I.E.L.D.",
        "{2}{W}",
        &["Inhuman", "Spy", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Land]),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Seismic Takedown — Whenever you cast a noncreature spell, tap target creature or land."),
    )
}
