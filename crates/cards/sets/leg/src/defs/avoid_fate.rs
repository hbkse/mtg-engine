use crate::ids::AVOID_FATE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Avoid Fate: Counter target instant or Aura spell that targets a permanent you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AVOID_FATE, "Avoid Fate", "{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell()
                .any_of(vec![
                    ObjectFilter::spell().with_type(CardType::Instant),
                    ObjectFilter::spell()
                        .with_type(CardType::Enchantment)
                        .subtype("Aura"),
                ])
                .targeting(ObjectFilter::permanent().you_control()),
        )],
        Effect::counter(0),
    )
}
