use crate::helpers::*;
use crate::ids::THROES_OF_CHAOS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Throes of Chaos: Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
// Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THROES_OF_CHAOS, "Throes of Chaos", "{3}{R}")
        .with_ability(Ability::cascade())
        .with_ability(Ability::retrace())
}
