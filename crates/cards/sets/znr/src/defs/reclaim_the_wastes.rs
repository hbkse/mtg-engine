use crate::helpers::*;
use crate::ids::RECLAIM_THE_WASTES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Condition, Effect};

// Reclaim the Wastes: Kicker {3}
// Search your library for a basic land card, reveal it, put it into your hand, then shuffle. If this spell was kicked, search your library for two basic land cards instead of one.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RECLAIM_THE_WASTES, "Reclaim the Wastes", "{G}")
        .with_ability(Ability::kicker("{3}"))
        .spell(
            vec![],
            Effect::if_else(
                Condition::Kicked,
                search_basic_lands(2, CardDestination::Hand),
                search_basic_lands(1, CardDestination::Hand),
            ),
        )
}
