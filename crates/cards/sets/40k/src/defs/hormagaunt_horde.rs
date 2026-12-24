use crate::helpers::*;
use crate::ids::HORMAGAUNT_HORDE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Hormagaunt Horde: Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when it enters.)
// Endless Swarm — Whenever a land you control enters, you may pay {2}{G}. If you do, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HORMAGAUNT_HORDE,
        "Hormagaunt Horde",
        "{X}{G}",
        &["Tyranid"],
        1,
        1,
    )
    .ravenous()
    .with_ability(
        // Rule 113.6: the ability works from the graveyard.
        Ability::triggered_from_graveyard(
            landfall(),
            None,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{G}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                otherwise: None,
            },
        )
        .with_text("Endless Swarm — Whenever a land you control enters, you may pay {2}{G}. If you do, return this card from your graveyard to your hand."),
    )
}
