use crate::helpers::*;
use crate::ids::SHADES_FORM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Shade's Form: Enchant creature
// Enchanted creature has "{B}: This creature gets +1/+1 until end of turn."
// When enchanted creature dies, return that card to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SHADES_FORM,
        "Shade's Form",
        "{1}{B}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(attached_has(
        Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{B}: This creature gets +1/+1 until end of turn."),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::put_onto_battlefield(Objects::Triggering),
        )
        .with_text(
            "When enchanted creature dies, return that card to the battlefield under your control.",
        ),
    )
}
