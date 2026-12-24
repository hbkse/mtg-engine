use crate::ids::REWIND;
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rewind: Counter target spell. Untap up to four lands.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REWIND, "Rewind", "{2}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::UntapUpTo {
                filter: ObjectFilter::permanent().with_type(Land),
                max: 4,
            },
        ]),
    )
}
