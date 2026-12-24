use crate::ids::EVERMIND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Evermind: (Nonexistent mana costs can't be paid.)
// Draw a card.
// Splice onto Arcane {1}{U}
pub fn card() -> CardDefinition {
    CardDefinition::instant(EVERMIND, "Evermind", "")
        .with_color_indicator(&[Color::Blue])
        .with_subtypes(&["Arcane"])
        .spell(vec![], Effect::draw(1))
        .with_ability(Ability::splice_onto_arcane("{1}{U}"))
}
