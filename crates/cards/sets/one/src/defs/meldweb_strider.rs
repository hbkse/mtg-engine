use crate::helpers::*;
use crate::ids::MELDWEB_STRIDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::target::ObjectFilter;

// Meldweb Strider: Vigilance
// This Vehicle enters with an oil counter on it.
// Remove an oil counter from this Vehicle: It becomes an artifact creature until end of turn.
// Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MELDWEB_STRIDER, "Meldweb Strider", "{4}{U}")
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: oil(),
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::RemoveCounters {
                    counter: oil(),
                    count: 1,
                }],
                vec![],
                becomes_artifact_creature(Objects::This, true),
            )
            .with_text("Remove an oil counter from this Vehicle: It becomes an artifact creature until end of turn."),
        )
        .with_ability(Ability::crew(3))
}
