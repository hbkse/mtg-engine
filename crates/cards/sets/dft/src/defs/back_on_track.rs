use crate::helpers::*;
use crate::ids::BACK_ON_TRACK;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Back on Track: Return target creature or Vehicle card from your graveyard to the battlefield. Create a 1/1 colorless Pilot creature token with "This token saddles Mounts and crews Vehicles as though its power were 2 greater."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BACK_ON_TRACK, "Back on Track", "{4}{B}").spell(
        vec![TargetSpec::object(
            creature_or_vehicle_card(FilterZone::Graveyard).you_own(),
        )],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
            Effect::create_tokens(
                token(
                    "dft",
                    token_ids::PILOT_1_1_COLORLESS_THIS_TOKEN_SADDLES_MOUNTS,
                ),
                1,
            ),
        ]),
    )
}
