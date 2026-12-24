use crate::ids::UNHALLOWED_PACT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Unhallowed Pact: Enchant creature
// When enchanted creature dies, return that card to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        UNHALLOWED_PACT,
        "Unhallowed Pact",
        "{2}{B}",
        ObjectFilter::creature(),
    )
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
