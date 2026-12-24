use crate::helpers::*;
use crate::ids::REYA_DAWNBRINGER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Reya Dawnbringer: Flying
// At the beginning of your upkeep, you may return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REYA_DAWNBRINGER,
        "Reya Dawnbringer",
        "{6}{W}{W}{W}",
        &["Angel"],
        4,
        6,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::Optional {
                effect: Box::new(Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }),
            },
        )
        .with_text("At the beginning of your upkeep, you may return target creature card from your graveyard to the battlefield."),
    )
}
