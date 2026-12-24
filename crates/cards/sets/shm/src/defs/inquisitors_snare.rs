use crate::ids::INQUISITORS_SNARE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, DamageShield, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Inquisitor's Snare: Prevent all damage target attacking or blocking creature would deal this turn. If that creature is black or red, destroy it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INQUISITORS_SNARE, "Inquisitor's Snare", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::seq(vec![
            DamageShield::dealt_by(Objects::Target(0)).effect(),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .color(Color::Black)
                        .color(Color::Red),
                },
                Effect::Destroy(Objects::Target(0)),
            ),
        ]),
    )
}
