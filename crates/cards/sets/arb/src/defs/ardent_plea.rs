use crate::ids::ARDENT_PLEA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Ardent Plea: Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
// Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ARDENT_PLEA, "Ardent Plea", "{1}{W}{U}")
        .with_ability(Ability::exalted())
        .with_ability(Ability::cascade())
}
