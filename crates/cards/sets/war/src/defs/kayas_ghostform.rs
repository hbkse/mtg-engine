use crate::helpers::*;
use crate::ids::KAYAS_GHOSTFORM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::*;

// Kaya's Ghostform: Enchant creature or planeswalker you control
// When enchanted permanent dies or is put into exile, return that card to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        KAYAS_GHOSTFORM,
        "Kaya's Ghostform",
        "{B}",
        creature_or_planeswalker().you_control(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::dies(ObjectFilter::attached()),
                Trigger::On(
                    EventFilter::leaves_battlefield(ObjectFilter::attached()).to(FilterZone::Exile),
                ),
            ]),
            vec![],
            Effect::put_onto_battlefield(Objects::Triggering),
        )
        .with_text("When enchanted permanent dies or is put into exile, return that card to the battlefield under your control."),
    )
}
