use crate::helpers::*;
use crate::ids::FLEET_CAPTAIN_CHRISTOPHER_PIKE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fleet Captain Christopher Pike: Yes — {1}, {T}: Untap two other target creatures.
// No — {2}, {T}: Tap two other target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLEET_CAPTAIN_CHRISTOPHER_PIKE,
        "Fleet Captain Christopher Pike",
        "{2}{U}",
        &["Human", "Officer"],
        0,
        6,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![
                TargetSpec::object(ObjectFilter::creature().other()),
                TargetSpec::object(ObjectFilter::creature().other()).different_from_target(0),
            ],
            Effect::Untap(Objects::EachTarget),
        )
        .with_text("Yes — {1}, {T}: Untap two other target creatures."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![
                TargetSpec::object(ObjectFilter::creature().other()),
                TargetSpec::object(ObjectFilter::creature().other()).different_from_target(0),
            ],
            Effect::Tap(Objects::EachTarget),
        )
        .with_text("No — {2}, {T}: Tap two other target creatures."),
    )
}
