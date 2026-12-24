use crate::helpers::*;
use crate::ids::EREBOR_FLAMESMITH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Erebor Flamesmith: Whenever you cast an instant or sorcery spell, this creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EREBOR_FLAMESMITH, "Erebor Flamesmith", "{1}{R}", &["Dwarf", "Artificer"], 2, 1).with_ability(
    Ability::triggered(
        you_cast_instant_or_sorcery(),
        vec![],
        each_opponent_damage(1),
    )
    .with_text("Whenever you cast an instant or sorcery spell, this creature deals 1 damage to each opponent."),
)
}
