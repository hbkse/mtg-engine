use crate::ids::MENTAL_MISSTEP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mental Misstep: ({U/P} can be paid with either {U} or 2 life.)
// Counter target spell with mana value 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MENTAL_MISSTEP, "Mental Misstep", "{U/P}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().mana_value_amount(Amount::Fixed(1)),
        )],
        Effect::counter(0),
    )
}
