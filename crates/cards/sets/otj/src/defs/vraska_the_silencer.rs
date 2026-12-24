use crate::helpers::*;
use crate::ids::VRASKA_THE_SILENCER;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Vraska, the Silencer: Deathtouch
// Whenever a nontoken creature an opponent controls dies, you may pay {1}. If you do, return that card to the battlefield tapped under your control. It's a Treasure artifact with "{T}, Sacrifice this artifact: Add one mana of any color," and it loses all other card types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VRASKA_THE_SILENCER,
        "Vraska, the Silencer",
        "{1}{B}{G}",
        &["Gorgon", "Assassin"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().token(false).opponent_controls()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    // Rule 611.2e: it's a Treasure artifact as it enters.
                    Effect::EntersWith {
                        what: Objects::Triggering,
                        changes: CharacteristicChanges {
                            set_types: Some(vec![CardType::Artifact]),
                            set_subtypes: Some(vec!["Treasure".into()]),
                            add_abilities: vec![crate::tokens::sacrifice_for_mana(1)],
                            ..Default::default()
                        },
                    },
                    Effect::PutOntoBattlefield {
                        what: Objects::Triggering,
                        owner_controls: false,
                        tapped: true,
                        counters: vec![],
                        under: Some(PlayerRef::Controller),
                        attached_to: None,
                    },
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever a nontoken creature an opponent controls dies, you may pay {1}. If you do, return that card to the battlefield tapped under your control. It's a Treasure artifact with \"{T}, Sacrifice this artifact: Add one mana of any color,\" and it loses all other card types."),
    )
}
