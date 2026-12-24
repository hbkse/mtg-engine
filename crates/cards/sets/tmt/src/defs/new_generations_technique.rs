use crate::helpers::*;
use crate::ids::NEW_GENERATIONS_TECHNIQUE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// New Generation's Technique: Sneak {2}{G} (You may cast this spell for {2}{G} if you also return an unblocked attacker you control to hand during the declare blockers step.)
// Search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        NEW_GENERATIONS_TECHNIQUE,
        "New Generation's Technique",
        "{3}{G}",
    )
    .with_ability(Ability::sneak("{2}{G}"))
    .spell(
        vec![],
        search_basic_lands(2, CardDestination::BattlefieldTapped),
    )
}
