use crate::helpers::*;
use crate::ids::BROUGHT_BACK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Brought Back: Choose up to two target permanent cards in your graveyard that were put there from the battlefield this turn. Return them to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BROUGHT_BACK, "Brought Back", "{W}{W}").spell(
        vec![
            TargetSpec::object(
                permanent_card(FilterZone::Graveyard)
                    .you_control()
                    .put_into_graveyard_from_battlefield_this_turn(),
            )
            .up_to(Amount::Fixed(2)),
        ],
        Effect::PutOntoBattlefield {
            what: Objects::EachTarget,
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: true,
            counters: vec![],
        },
    )
}
