use crate::helpers::*;
use crate::ids::AFTERLIFE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Afterlife: Destroy target creature. It can't be regenerated. Its controller creates a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AFTERLIFE, "Afterlife", "{2}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::destroy_no_regeneration(Objects::Target(0)),
            Effect::create_tokens_for(
                PlayerRef::ControllerOfTarget(0),
                token("mir", token_ids::SPIRIT_1_1_WHITE_FLYING),
                Amount::Fixed(1),
            ),
        ]),
    )
}
