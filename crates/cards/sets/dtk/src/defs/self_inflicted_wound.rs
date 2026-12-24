use crate::helpers::*;
use crate::ids::SELF_INFLICTED_WOUND;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Self-Inflicted Wound: Target opponent sacrifices a green or white creature of their choice. If that player does, they lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SELF_INFLICTED_WOUND, "Self-Inflicted Wound", "{1}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::creature()
                    .color(Color::Green)
                    .color(Color::White),
                count: Amount::Fixed(1),
            },
            Effect::when(
                Condition::Happened {
                    event: EventFilter::new(EventKind::Sacrificed),
                    window: Window::ThisResolution,
                },
                lose(2, PlayerRef::Target(0)),
            ),
        ]),
    )
}
