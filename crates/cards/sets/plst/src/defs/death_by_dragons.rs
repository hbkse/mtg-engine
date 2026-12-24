use crate::helpers::*;
use crate::ids::DEATH_BY_DRAGONS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Death by Dragons: Each player other than target player creates a 5/5 red Dragon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEATH_BY_DRAGONS, "Death by Dragons", "{4}{R}{R}").spell(
        vec![TargetSpec::player()],
        Effect::create_tokens_for(
            PlayerRef::EachOtherThanTarget(0),
            token("m19", token_ids::DRAGON_5_5_RED),
            Amount::Fixed(1),
        ),
    )
}
