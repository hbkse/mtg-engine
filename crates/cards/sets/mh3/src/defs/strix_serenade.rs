use crate::helpers::*;
use crate::ids::STRIX_SERENADE;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Strix Serenade: Counter target artifact, creature, or planeswalker spell. Its controller creates a 2/2 blue Bird creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STRIX_SERENADE, "Strix Serenade", "{U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell().any_type(&[
            Artifact,
            Creature,
            Planeswalker,
        ]))],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::create_tokens_for(
                PlayerRef::ControllerOfTarget(0),
                token("mh3", token_ids::BIRD_2_2_BLUE_FLYING),
                Amount::Fixed(1),
            ),
        ]),
    )
}
