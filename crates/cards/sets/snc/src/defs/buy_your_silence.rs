use crate::helpers::*;
use crate::ids::BUY_YOUR_SILENCE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Buy Your Silence: Exile target nonland permanent. Its controller creates a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BUY_YOUR_SILENCE, "Buy Your Silence", "{4}{W}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::seq(vec![
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: false,
            },
            Effect::create_tokens_for(
                PlayerRef::ControllerOfTarget(0),
                token("snc", token_ids::TREASURE),
                Amount::Fixed(1),
            ),
        ]),
    )
}
