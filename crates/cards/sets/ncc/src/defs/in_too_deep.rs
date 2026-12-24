use crate::helpers::*;
use crate::ids::IN_TOO_DEEP;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// In Too Deep: Split second (As long as this spell is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// Enchant creature, planeswalker, or Clue
// Enchanted permanent is a colorless Clue artifact with "{2}, Sacrifice this artifact: Draw a card" and loses all other abilities. (It's no longer a creature or planeswalker.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        IN_TOO_DEEP,
        "In Too Deep",
        "{U}{U}",
        ObjectFilter::permanent().any_of(vec![
            creature_or_planeswalker(),
            ObjectFilter::permanent().subtype("Clue"),
        ]),
    )
    .with_keywords(&[Keyword::SplitSecond])
    // Rule 205.1a: its card types and subtypes are replaced.
    .with_ability(becomes(CharacteristicChanges {
        set_types: Some(vec![CardType::Artifact]),
        set_subtypes: Some(strings(&["Clue"])),
        set_colors: Some(vec![]),
        lose_all_abilities: true,
        add_abilities: vec![clue_draw("artifact")],
        ..Default::default()
    }))
}
