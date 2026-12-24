use crate::helpers::*;
use crate::ids::ESSENCE_FEED;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Essence Feed: Target player loses 3 life. You gain 3 life and create three 0/1 colorless Eldrazi Spawn creature tokens. They have "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ESSENCE_FEED, "Essence Feed", "{5}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            lose(3, PlayerRef::Target(0)),
            Effect::gain_life(3),
            Effect::create_tokens(token("roe", token_ids::ELDRAZI_SPAWN), 3),
        ]),
    )
}
