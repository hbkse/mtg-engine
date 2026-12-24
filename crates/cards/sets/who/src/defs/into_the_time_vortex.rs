use crate::ids::INTO_THE_TIME_VORTEX;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Into the Time Vortex: Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INTO_THE_TIME_VORTEX, "Into the Time Vortex", "{4}{R}")
        .with_ability(Ability::cascade())
        .with_keywords(&[Keyword::Rebound])
}
