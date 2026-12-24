use crate::ids::STERN_SCOLDING;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stern Scolding: Counter target creature spell with power or toughness 2 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STERN_SCOLDING, "Stern Scolding", "{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell()
                .with_type(CardType::Creature)
                .any_of(vec![
                    ObjectFilter::spell().max_power(2),
                    ObjectFilter::spell().max_toughness(2),
                ]),
        )],
        Effect::counter(0),
    )
}
