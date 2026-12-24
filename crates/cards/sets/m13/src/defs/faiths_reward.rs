use crate::helpers::*;
use crate::ids::FAITHS_REWARD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::FilterZone;

// Faith's Reward: Return to the battlefield all permanent cards in your graveyard that were put there from the battlefield this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FAITHS_REWARD, "Faith's Reward", "{3}{W}").spell(
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(
                permanent_card(FilterZone::Graveyard)
                    .you_control()
                    .put_into_graveyard_from_battlefield_this_turn(),
            ),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    )
}
