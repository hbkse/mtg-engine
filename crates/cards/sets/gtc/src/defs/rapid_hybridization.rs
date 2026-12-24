use crate::helpers::*;
use crate::ids::RAPID_HYBRIDIZATION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Rapid Hybridization: Destroy target creature. It can't be regenerated. That creature's controller creates a 3/3 green Frog Lizard creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAPID_HYBRIDIZATION, "Rapid Hybridization", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::destroy_no_regeneration(Objects::Target(0)),
            Effect::create_tokens_for(
                PlayerRef::ControllerOfTarget(0),
                token("gtc", token_ids::FROG_LIZARD),
                Amount::Fixed(1),
            ),
        ]),
    )
}
