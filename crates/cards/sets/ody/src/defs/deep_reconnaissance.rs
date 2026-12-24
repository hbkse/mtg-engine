use crate::helpers::*;
use crate::ids::DEEP_RECONNAISSANCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Deep Reconnaissance: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.
// Flashback {4}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEEP_RECONNAISSANCE, "Deep Reconnaissance", "{2}{G}")
        .spell(
            vec![],
            search_basic_lands(1, CardDestination::BattlefieldTapped),
        )
        .with_ability(Ability::flashback("{4}{G}"))
}
