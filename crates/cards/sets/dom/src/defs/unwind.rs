use crate::helpers::*;
use crate::ids::UNWIND;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Unwind: Counter target noncreature spell. Untap up to three lands.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNWIND, "Unwind", "{2}{U}").spell(
        vec![TargetSpec::object(noncreature_spell())],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::UntapUpTo {
                filter: ObjectFilter::permanent().with_type(CardType::Land),
                max: 3,
            },
        ]),
    )
}
