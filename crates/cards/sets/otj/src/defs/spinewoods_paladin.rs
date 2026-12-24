use crate::ids::SPINEWOODS_PALADIN;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Spinewoods Paladin: Trample
// When this creature enters, you gain 3 life.
// Plot {3}{G} (You may pay {3}{G} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPINEWOODS_PALADIN,
        "Spinewoods Paladin",
        "{4}{G}",
        &["Human", "Knight"],
        5,
        4,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
    .with_ability(Ability::plot("{3}{G}"))
}
