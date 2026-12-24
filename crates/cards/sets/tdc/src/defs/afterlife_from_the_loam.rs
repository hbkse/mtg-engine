use crate::helpers::*;
use crate::ids::AFTERLIFE_FROM_THE_LOAM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Afterlife from the Loam: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// For each player, choose up to one target creature card in that player's graveyard. Put those cards onto the battlefield under your control. They're Zombies in addition to their other types.
pub fn card() -> CardDefinition {
    let creature_card_of = |whose| {
        TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Creature)
                .owned_by(whose),
        )
        .optional()
    };
    CardDefinition::sorcery(
        AFTERLIFE_FROM_THE_LOAM,
        "Afterlife from the Loam",
        "{5}{B}{B}{B}",
    )
    .with_keywords(&[Keyword::Delve])
    .spell(
        // "For each player, up to one": one instance of "target" for each.
        vec![
            creature_card_of(ControllerFilter::You),
            creature_card_of(ControllerFilter::Opponent),
        ],
        Effect::seq(vec![
            // Rule 611.2e: they're Zombies as they enter; no duration.
            Effect::EntersWith {
                what: Objects::EachTarget,
                changes: CharacteristicChanges {
                    add_subtypes: strings(&["Zombie"]),
                    ..Default::default()
                },
            },
            Effect::PutOntoBattlefield {
                what: Objects::EachTarget,
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: Some(PlayerRef::Controller),
                attached_to: None,
            },
        ]),
    )
}
