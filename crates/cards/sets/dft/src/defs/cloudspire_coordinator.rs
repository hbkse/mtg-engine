use crate::helpers::*;
use crate::ids::CLOUDSPIRE_COORDINATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};

// Cloudspire Coordinator: When this creature enters, scry 2.
// {T}: Create X 1/1 colorless Pilot creature tokens, where X is the number of Mounts and/or Vehicles that entered the battlefield under your control this turn. The tokens have "This token saddles Mounts and crews Vehicles as though its power were 2 greater."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOUDSPIRE_COORDINATOR,
        "Cloudspire Coordinator",
        "{R}{W}",
        &["Human", "Pilot"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::scry(2))
            .with_text("When this creature enters, scry 2."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("dft", token_ids::PILOT_1_1_COLORLESS_THIS_TOKEN_SADDLES_MOUNTS)),
                count: Amount::CountEvents {
                    // Rule 110.2: under your control as it entered.
                    event: EventFilter::enters(mount_or_vehicle()).by(Who::You),
                    window: Window::ThisTurn,
                },
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("{T}: Create X 1/1 colorless Pilot creature tokens, where X is the number of Mounts and/or Vehicles that entered the battlefield under your control this turn. The tokens have \"This token saddles Mounts and crews Vehicles as though its power were 2 greater.\""),
    )
}
