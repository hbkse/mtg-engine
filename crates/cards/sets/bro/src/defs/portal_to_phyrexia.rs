use crate::helpers::*;
use crate::ids::PORTAL_TO_PHYREXIA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Portal to Phyrexia: When this artifact enters, each opponent sacrifices three creatures of their choice.
// At the beginning of your upkeep, put target creature card from a graveyard onto the battlefield under your control. It's a Phyrexian in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PORTAL_TO_PHYREXIA, "Portal to Phyrexia", "{9}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(3),
                },
            )
            .with_text("When this artifact enters, each opponent sacrifices three creatures of their choice."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                )],
                Effect::seq(vec![
                    // Rule 611.2e: it's a Phyrexian as it enters.
                    Effect::EntersWith {
                        what: Objects::Target(0),
                        changes: CharacteristicChanges {
                            add_subtypes: strings(&["Phyrexian"]),
                            ..Default::default()
                        },
                    },
                    Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        under: Some(PlayerRef::Controller),
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                ]),
            )
            .with_text("At the beginning of your upkeep, put target creature card from a graveyard onto the battlefield under your control. It's a Phyrexian in addition to its other types."),
        )
}
