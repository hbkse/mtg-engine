use crate::helpers::*;
use crate::ids::NORIN_THE_WARY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Norin the Wary: When a player casts a spell or a creature attacks, exile Norin. Return it to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NORIN_THE_WARY, "Norin the Wary", "{R}", &["Human", "Warrior"], 2, 1)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::casts(Who::Any, ObjectFilter::spell()),
                    Trigger::attacks(ObjectFilter::creature()),
                ]),
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::Matching(ObjectFilter::attached_self())).named("exiled"),
                    at_next_end_step(Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }),
                ]),
            )
            .with_text("When a player casts a spell or a creature attacks, exile Norin. Return it to the battlefield under its owner's control at the beginning of the next end step."),
        )
}
