use crate::helpers::*;
use crate::ids::SHADOW_URCHIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef, Quantity};

// Shadow Urchin: Whenever this creature attacks, blight 1. (Put a -1/-1 counter on a creature you control.)
// Whenever a creature you control with one or more counters on it dies, exile that many cards from the top of your library. Until your next end step, you may play those cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHADOW_URCHIN, "Shadow Urchin", "{2}{B/R}", &["Ouphe"], 3, 4)
        .with_ability(
            Ability::triggered(Trigger::this_attacks(), vec![], Effect::blight(1))
                .with_text("Whenever this creature attacks, blight 1."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().with_any_counter()),
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::TotalCounters,
                        }),
                    }).named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::YourNextEndStep,
                        free: false,
                        cast_only: false,
                        terms: Default::default(),
                    },
                ]),
            )
            .with_text("Whenever a creature you control with one or more counters on it dies, exile that many cards from the top of your library. Until your next end step, you may play those cards."),
        )
}
