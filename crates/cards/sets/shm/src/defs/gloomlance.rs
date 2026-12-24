use crate::ids::GLOOMLANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Gloomlance: Destroy target creature. If that creature was green or white, its controller discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GLOOMLANCE, "Gloomlance", "{3}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // Rule 608.2h: judged by how it last existed.
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .color(Color::Green)
                        .color(Color::White),
                },
                Effect::Discard {
                    player: PlayerRef::ControllerOfTarget(0),
                    count: Some(Amount::Fixed(1)),
                },
            ),
        ]),
    )
}
