use crate::ids::THE_NINTH_DOCTOR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// The Ninth Doctor: Haste. Into the TARDIS — Whenever The Ninth Doctor becomes untapped during your untap step, you get an additional upkeep step after this step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_NINTH_DOCTOR,
        "The Ninth Doctor",
        "{1}{U}{R}",
        &["Time Lord", "Doctor"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(
            Trigger::During {
                trigger: Box::new(Trigger::becomes_untapped(ObjectFilter::attached_self())),
                step: Step::Untap,
                yours: true,
            },
            vec![],
            // Rules 500.9 / 500.10a.
            Effect::additional_step(Step::Upkeep),
        )
        .with_text("Into the TARDIS — Whenever The Ninth Doctor becomes untapped during your untap step, you get an additional upkeep step after this step."),
    )
}
