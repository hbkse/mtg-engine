use crate::ids::FALSE_DEMISE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// False Demise: Enchant creature
// When enchanted creature dies, return that card to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FALSE_DEMISE,
        "False Demise",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        // Rule 603.10a.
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
