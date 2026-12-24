use crate::ids::PRIEST_OF_ANCIENT_LORE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Priest of Ancient Lore: When this creature enters, you gain 1 life and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIEST_OF_ANCIENT_LORE,
        "Priest of Ancient Lore",
        "{2}{W}",
        &["Dwarf", "Cleric"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![Effect::gain_life(1), Effect::draw(1)]),
        )
        .with_text("When this creature enters, you gain 1 life and draw a card."),
    )
}
