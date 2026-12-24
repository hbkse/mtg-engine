use crate::helpers::*;
use crate::ids::TOM_BERT_AND_WILLIAM;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Effect, Objects, PlayerRef, Quantity,
};
use mtg_engine_core::target::ObjectFilter;

// Tom, Bert, and William: {1}, Sacrifice another creature: Draw cards equal to the sacrificed creature's power, then discard a card.
// When Tom, Bert, and William die, if they were a creature, return them to the battlefield. They're an artifact. (They're no longer a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOM_BERT_AND_WILLIAM,
        "Tom, Bert, and William",
        "{3}{B}{G}",
        &["Troll"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Quantity {
                        of: Objects::PaidForCost,
                        what: Quantity::Power,
                    },
                },
                discard(1),
            ]),
        )
        .with_text("{1}, Sacrifice another creature: Draw cards equal to the sacrificed creature's power, then discard a card."),
    )
    .with_ability(
        // "If they were a creature": judged as they last existed on the
        // battlefield (rule 603.10a), which never changes afterwards; rule
        // 700.4: a noncreature permanent dies too. Rule 611.2e: they're an
        // artifact (and no longer a creature) as they enter.
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached_self().with_type(CardType::Creature)),
            vec![],
            Effect::seq(vec![
            Effect::EntersWith {
                what: Objects::This,
                changes: CharacteristicChanges {
                    set_types: Some(vec![CardType::Artifact]),
                    ..Default::default()
                },
            },
            Effect::PutOntoBattlefield {
                what: Objects::This,
                // Rule 110.2a: whoever controls the ability.
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        ]),
        )
        .with_text("When Tom, Bert, and William die, if they were a creature, return them to the battlefield. They're an artifact."),
    )
}
