use crate::helpers::*;
use crate::ids::FOOLS_TOME;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Fool's Tome: {2}, {T}: Draw a card. Activate only if you have no cards in hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FOOLS_TOME, "Fool's Tome", "{4}")
        .with_subtypes(&["Book"])
        .with_ability(
            activated(
                vec![mana("{2}"), Cost::Tap],
                vec![],
                Effect::draw(1),
                false,
                false,
                Some(hellbent()),
            )
            .with_text("{2}, {T}: Draw a card. Activate only if you have no cards in hand."),
        )
}
