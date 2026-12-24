use crate::helpers::*;
use crate::ids::EMERGENCY_WELD;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Emergency Weld: Return target artifact or creature card from your graveyard to your hand. Create a 1/1 colorless Soldier artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EMERGENCY_WELD, "Emergency Weld", "{1}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .any_type(&[CardType::Artifact, CardType::Creature]),
        )],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::create_tokens(token("bro", token_ids::SOLDIER_1_1_COLORLESS), 1),
        ]),
    )
}
