use crate::helpers::*;
use crate::ids::SEA_GODS_REVENGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sea God's Revenge: Return up to three target creatures your opponents control to their owners' hands. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEA_GODS_REVENGE, "Sea God's Revenge", "{5}{U}").spell(
        vec![TargetSpec::object(opponents_creature()).up_to(Amount::Fixed(3))],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::EachTarget),
            Effect::scry(1),
        ]),
    )
}
