use crate::ids::TWISTED_REFLECTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Twisted Reflection: Choose one —
// • Target creature gets -6/-0 until end of turn.
// • Switch target creature's power and toughness until end of turn.
// Entwine {B} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TWISTED_REFLECTION, "Twisted Reflection", "{1}{U}")
        .modal(vec![
            (vec![TargetSpec::creature()], Effect::pump(0, -6, 0)),
            (
                vec![TargetSpec::creature()],
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::SwitchPowerToughness,
                ),
            ),
        ])
        .with_ability(Ability::entwine("{B}"))
}
