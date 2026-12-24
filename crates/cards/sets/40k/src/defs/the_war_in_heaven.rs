use crate::helpers::*;
use crate::ids::THE_WAR_IN_HEAVEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{TargetSpec, Together};

// The War in Heaven: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — You draw three cards and you lose 3 life.
// II — Mill three cards.
// III — Choose up to three target creature cards with total mana value 8 or less in your graveyard. Return each of them to the battlefield with a necrodermis counter on it. They're artifacts in addition to their other types.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_WAR_IN_HEAVEN, "The War in Heaven", "{3}{B}{B}{B}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::seq(vec![Effect::draw(3), lose(3, PlayerRef::Controller)]),
            )
            .with_text("I — You draw three cards and you lose 3 life."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
            )
            .with_text("II — Mill three cards."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![
                    TargetSpec::object(creature_card_in_your_graveyard())
                        .up_to(Amount::Fixed(3))
                        .together(Together::TotalManaValueAtMost(Amount::Fixed(8))),
                ],
                Effect::seq(vec![
                    // Rules 611.2e / 205.1b: artifacts too as they enter, with no duration.
                    Effect::EntersWith {
                        what: Objects::EachTarget,
                        changes: CharacteristicChanges {
                            add_types: vec![CardType::Artifact],
                            ..Default::default()
                        },
                    },
                    Effect::PutOntoBattlefield {
                        what: Objects::EachTarget,
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![(named("necrodermis"), Amount::Fixed(1))],
                    },
                ]),
            )
            .with_text("III — Choose up to three target creature cards with total mana value 8 or less in your graveyard. Return each of them to the battlefield with a necrodermis counter on it. They're artifacts in addition to their other types."),
        )
}
