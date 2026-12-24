use crate::ids::CHANGING_LOYALTY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Changing Loyalty: Flash
// Replicate {2} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies. Copies become tokens.)
// Enchant creature
// When enchanted creature dies, return it to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CHANGING_LOYALTY,
        "Changing Loyalty",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::replicate("{2}"))
    .with_ability(
        // Rule 603.10a.
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::put_onto_battlefield(Objects::Triggering),
        )
        .with_text(
            "When enchanted creature dies, return it to the battlefield under your control.",
        ),
    )
}
