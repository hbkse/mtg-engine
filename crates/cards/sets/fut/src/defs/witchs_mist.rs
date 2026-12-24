use crate::helpers::*;
use crate::ids::WITCHS_MIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Witch's Mist: {2}{B}, {T}: Destroy target creature that was dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WITCHS_MIST, "Witch's Mist", "{2}{B}").with_ability(
        Ability::activated(
            vec![mana("{2}{B}"), Cost::Tap],
            // "Was dealt damage": the object the damage event is about.
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .events_this_turn(EventFilter::new(EventKind::DamageDealt), EventRole::Object),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{2}{B}, {T}: Destroy target creature that was dealt damage this turn."),
    )
}
