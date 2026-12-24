use crate::ids::SRAM_SENIOR_EDIFICER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Sram, Senior Edificer: Whenever you cast an Aura, Equipment, or Vehicle spell, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SRAM_SENIOR_EDIFICER,
        "Sram, Senior Edificer",
        "{1}{W}",
        &["Dwarf", "Advisor"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell()
                    .subtype("Aura")
                    .subtype("Equipment")
                    .subtype("Vehicle"),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast an Aura, Equipment, or Vehicle spell, draw a card."),
    )
}
