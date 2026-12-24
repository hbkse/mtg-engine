use crate::helpers::*;
use crate::ids::DREADFEAST_DEMON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::ObjectFilter;

// Dreadfeast Demon: Flying
// At the beginning of your end step, sacrifice a non-Demon creature. If you do, create a token that's a copy of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREADFEAST_DEMON,
        "Dreadfeast Demon",
        "{5}{B}{B}",
        &["Demon"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::creature().not_subtype("Demon"),
                    count: Amount::Fixed(1),
                },
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::new(EventKind::Sacrificed),
                        window: Window::ThisResolution,
                    },
                    token_copy(Objects::This, Default::default()),
                ),
            ]),
        )
        .with_text("At the beginning of your end step, sacrifice a non-Demon creature. If you do, create a token that's a copy of this creature."),
    )
}
