use crate::helpers::*;
use crate::ids::CHOCO_COMET;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Choco-Comet: Choco-Comet deals X damage to any target.
// Create a 2/2 green Bird creature token with "Whenever a land you control enters, this token gets +1/+0 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHOCO_COMET, "Choco-Comet", "{X}{R}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
            Effect::create_tokens(token("fin", token_ids::BIRD_2_2_GREEN), 1),
        ]),
    )
}
