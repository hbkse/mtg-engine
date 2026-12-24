use crate::helpers::*;
use crate::ids::ROB_THE_ARCHIVES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Rob the Archives: Casualty 1 (As you cast this spell, you may sacrifice a creature with power 1 or greater. When you do, copy this spell.)
// Exile the top two cards of your library. You may play those cards this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROB_THE_ARCHIVES, "Rob the Archives", "{1}{R}")
        .with_ability(Ability::casualty(1))
        .spell(vec![], may_play_top(2, None, PlayUntil::EndOfTurn))
}
