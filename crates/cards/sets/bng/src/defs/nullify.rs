use crate::ids::NULLIFY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nullify: Counter target creature or Aura spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NULLIFY, "Nullify", "{U}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell().any_of(vec![
            ObjectFilter::spell().with_type(CardType::Creature),
            ObjectFilter::spell().subtype("Aura"),
        ]))],
        Effect::counter(0),
    )
}
