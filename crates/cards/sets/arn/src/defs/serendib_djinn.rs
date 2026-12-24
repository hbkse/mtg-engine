use crate::helpers::*;
use crate::ids::SERENDIB_DJINN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::ObjectFilter;

// Serendib Djinn: Flying
// At the beginning of your upkeep, sacrifice a land. If you sacrifice an Island this way, this creature deals 3 damage to you.
// When you control no lands, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERENDIB_DJINN,
        "Serendib Djinn",
        "{2}{U}{U}",
        &["Djinn"],
        5,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::permanent().with_type(CardType::Land),
                    count: Amount::Fixed(1),
                },
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::new(EventKind::Sacrificed).object(
                            ObjectFilter::permanent()
                                .with_type(CardType::Land)
                                .subtype("Island"),
                        ),
                        window: Window::ThisResolution,
                    },
                    Effect::damage(3, PlayerRef::Controller),
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, sacrifice a land. If you sacrifice an Island this way, this creature deals 3 damage to you."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::State(Condition::Not(Box::new(control_at_least(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
                1,
            )))),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When you control no lands, sacrifice this creature."),
    )
}
