use crate::helpers::*;
use crate::ids::GITAXIAN_RAPTOR;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Gitaxian Raptor: Flying
// This creature enters with three oil counters on it.
// Remove an oil counter from this creature: This creature gets +1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GITAXIAN_RAPTOR,
        "Gitaxian Raptor",
        "{2}{U}",
        &["Phyrexian", "Bird"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: oil(),
        count: Amount::Fixed(3),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: oil(),
                count: 1,
            }],
            vec![],
            Effect::pump_self(1, -1),
        )
        .with_text(
            "Remove an oil counter from this creature: This creature gets +1/-1 until end of turn.",
        ),
    )
}
