use crate::helpers::*;
use crate::ids::CARTOUCHE_OF_KNOWLEDGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cartouche of Knowledge: Enchant creature you control
// When this Aura enters, draw a card.
// Enchanted creature gets +1/+1 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CARTOUCHE_OF_KNOWLEDGE,
        "Cartouche of Knowledge",
        "{1}{U}",
        creatures_you_control(),
    )
    .with_subtypes(&["Aura", "Cartouche"])
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::draw(1))
            .with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
}
