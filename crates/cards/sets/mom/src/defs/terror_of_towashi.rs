use crate::helpers::*;
use crate::ids::TERROR_OF_TOWASHI;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Terror of Towashi: Deathtouch
// Whenever this creature attacks, you may pay {3}{B}. When you do, return target creature card from your graveyard to the battlefield. It's a Phyrexian in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERROR_OF_TOWASHI,
        "Terror of Towashi",
        "{2}{B}{B}",
        &["Phyrexian", "Ogre"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            // Rule 603.12: "you may pay. When you do".
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{3}{B}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Creature)
                            .you_control(),
                    )],
                    effect: Box::new(Effect::seq(vec![
                        // Rule 611.2e: a Phyrexian as it enters.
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
                            tapped: false,
                            counters: vec![],
                            under: None,
                            attached_to: None,
                        },
                    ])),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may pay {3}{B}. When you do, return target creature card from your graveyard to the battlefield. It's a Phyrexian in addition to its other types."),
    )
}
