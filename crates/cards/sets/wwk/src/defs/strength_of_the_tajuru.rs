use crate::ids::STRENGTH_OF_THE_TAJURU;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Strength of the Tajuru: Multikicker {1} (You may pay an additional {1} any number of times as you cast this spell.)
// Choose target creature, then choose another target creature for each time this spell was kicked. Put X +1/+1 counters on each of them.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        STRENGTH_OF_THE_TAJURU,
        "Strength of the Tajuru",
        "{X}{G}{G}",
    )
    .with_ability(Ability::multikicker("{1}"))
    .spell(
        vec![
            TargetSpec::creature(),
            // Rules 601.2c / 702.33d: one more target creature for each
            // time it was kicked.
            TargetSpec::creature()
                .exactly(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::TimesKicked,
                })
                .different_from_target(0),
        ],
        Effect::PutCounters {
            on: Objects::EachTarget,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::X,
        },
    )
}
