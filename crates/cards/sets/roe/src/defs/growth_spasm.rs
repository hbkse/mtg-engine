use crate::helpers::*;
use crate::ids::GROWTH_SPASM;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Growth Spasm: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle. Create a 0/1 colorless Eldrazi Spawn creature token. It has "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GROWTH_SPASM, "Growth Spasm", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            search_basic_lands(1, CardDestination::BattlefieldTapped),
            Effect::create_tokens(token("roe", crate::token_ids::ELDRAZI_SPAWN), 1),
        ]),
    )
}
