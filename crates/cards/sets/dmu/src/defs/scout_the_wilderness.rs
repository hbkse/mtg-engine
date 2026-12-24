use crate::helpers::*;
use crate::ids::SCOUT_THE_WILDERNESS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Condition, Effect};

// Scout the Wilderness: Kicker {1}{W} (You may pay an additional {1}{W} as you cast this spell.)
// Search your library for a basic land card, put it onto the battlefield tapped, then shuffle. If this spell was kicked, create two 1/1 white Soldier creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCOUT_THE_WILDERNESS, "Scout the Wilderness", "{2}{G}")
        .with_ability(Ability::kicker("{1}{W}"))
        .spell(
            vec![],
            Effect::seq(vec![
                search_basic_lands(1, CardDestination::BattlefieldTapped),
                Effect::when(
                    Condition::Kicked,
                    Effect::create_tokens(token("dmu", token_ids::SOLDIER_1_1_WHITE), 2),
                ),
            ]),
        )
}
