use crate::ids::MINIONS_RETURN;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Minion's Return: Flash
// Enchant creature
// When enchanted creature dies, return that card to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MINIONS_RETURN,
        "Minion's Return",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Flash])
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
