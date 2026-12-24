use crate::helpers::*;
use crate::ids::XU_IFIT_OSTEOHARMONIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Xu-Ifit, Osteoharmonist: {T}: Return target creature card from your graveyard to the battlefield. It's a Skeleton in addition to its other types and has no abilities. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        XU_IFIT_OSTEOHARMONIST,
        "Xu-Ifit, Osteoharmonist",
        "{1}{B}{B}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::Tap],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::seq(vec![
                // Rule 611.2e: it's a Skeleton with no abilities as it enters.
                Effect::EntersWith {
                    what: Objects::Target(0),
                    changes: CharacteristicChanges {
                        add_subtypes: vec!["Skeleton".into()],
                        lose_all_abilities: true,
                        ..Default::default()
                    },
                },
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ]),
        )
        .with_text("{T}: Return target creature card from your graveyard to the battlefield. It's a Skeleton in addition to its other types and has no abilities. Activate only as a sorcery."),
    )
}
