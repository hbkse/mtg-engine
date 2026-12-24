use crate::helpers::*;
use crate::ids::ELDRAZI_MONUMENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::ObjectFilter;

// Eldrazi Monument: Creatures you control get +1/+1 and have flying and indestructible.
// At the beginning of your upkeep, sacrifice a creature. If you can't, sacrifice this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ELDRAZI_MONUMENT, "Eldrazi Monument", "{5}")
        .with_ability(Ability::anthem(creatures_you_control(), 1, 1))
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Flying))
        .with_ability(Ability::grant(
            creatures_you_control(),
            Keyword::Indestructible,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::PlayerSacrifices {
                        player: PlayerRef::Controller,
                        filter: ObjectFilter::creature(),
                        count: Amount::Fixed(1),
                    },
                    Effect::when(
                        Condition::Not(Box::new(Condition::Happened {
                            event: EventFilter::new(EventKind::Sacrificed),
                            window: Window::ThisResolution,
                        })),
                        Effect::Sacrifice {
                            what: Objects::This,
                            player: None,
                        },
                    ),
                ]),
            )
            .with_text("At the beginning of your upkeep, sacrifice a creature. If you can't, sacrifice this artifact."),
        )
}
