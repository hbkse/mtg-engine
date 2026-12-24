use crate::helpers::*;
use crate::ids::BRUSH_OFF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::{Predicate, TargetSpec};

// Brush Off: This spell costs {1}{U} less to cast if it targets an instant or sorcery spell.
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BRUSH_OFF, "Brush Off", "{2}{U}{U}")
        .with_ability(Ability::CostsLessMana {
            mana: cost("{1}{U}"),
            times: Amount::Aggregate {
                over: Objects::Matching(instant_or_sorcery_spell().with(Predicate::IsTarget(0))),
                what: Aggregate::Count,
            },
        })
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
}
