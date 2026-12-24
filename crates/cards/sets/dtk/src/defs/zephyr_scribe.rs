use crate::helpers::*;
use crate::ids::ZEPHYR_SCRIBE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Zephyr Scribe: {U}, {T}: Draw a card, then discard a card.
// Whenever you cast a noncreature spell, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZEPHYR_SCRIBE,
        "Zephyr Scribe",
        "{2}{U}",
        &["Human", "Monk"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{U}"), Cost::Tap], vec![], loot())
            .with_text("{U}, {T}: Draw a card, then discard a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever you cast a noncreature spell, untap this creature."),
    )
}
