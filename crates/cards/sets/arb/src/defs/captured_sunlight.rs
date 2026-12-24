use crate::ids::CAPTURED_SUNLIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Captured Sunlight: Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
// You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CAPTURED_SUNLIGHT, "Captured Sunlight", "{2}{G}{W}")
        .with_ability(Ability::cascade())
        .spell(vec![], Effect::gain_life(4))
}
