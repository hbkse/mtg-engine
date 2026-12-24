use crate::helpers::*;
use crate::ids::PROMISE_OF_ACLAZOTZ_FOUL_REBIRTH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::ObjectFilter;

// Promise of Aclazotz: At the beginning of your end step, you may sacrifice a non-Demon creature. If you do, populate. (Create a token that's a copy of a creature token you control.)
// // Foul Rebirth: Sacrifice a non-Demon creature. If you do, create a 4/3 white and black Vampire Demon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        PROMISE_OF_ACLAZOTZ_FOUL_REBIRTH,
        "Promise of Aclazotz",
        "{1}{B}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: creatures_you_control().not_subtype("Demon"),
                },
                then: Some(Box::new(Effect::populate())),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your end step, you may sacrifice a non-Demon creature. If you do, populate. (Create a token that's a copy of a creature token you control.)"),
    )
    .with_adventure(
        CardDefinition::sorcery(PROMISE_OF_ACLAZOTZ_FOUL_REBIRTH, "Foul Rebirth", "{2}{B}")
            .with_subtypes(&["Adventure"])
            .spell(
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
                        Effect::create_tokens(token("lcc", token_ids::VAMPIRE_DEMON), 1),
                    ),
                ]),
            ),
    )
}
