use crate::helpers::*;
use crate::ids::BARON_SENGIR;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Baron Sengir: Flying
// Whenever a creature dealt damage by Baron Sengir this turn dies, put a +2/+2 counter on Baron Sengir.
// {T}: Regenerate another target Vampire.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BARON_SENGIR,"Baron Sengir","{5}{B}{B}{B}",&["Vampire","Noble"],5,5).legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::dies(ObjectFilter::creature().damaged_by_source()), vec![], put_counters(Objects::This, CounterKind::power_toughness(2, 2), 1)).with_text("Whenever a creature dealt damage by Baron Sengir this turn dies, put a +2/+2 counter on Baron Sengir."))
.with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::permanent().subtype("Vampire").other())], Effect::regenerate(Objects::Target(0))).with_text("{T}: Regenerate another target Vampire."))
}
