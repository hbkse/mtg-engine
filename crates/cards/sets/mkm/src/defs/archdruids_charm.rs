use crate::helpers::*;
use crate::ids::ARCHDRUIDS_CHARM;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Archdruid's Charm: Choose one —
// • Search your library for a creature or land card and reveal it. Put it onto the battlefield tapped if it's a land card. Otherwise, put it into your hand. Then shuffle.
// • Put a +1/+1 counter on target creature you control. It deals damage equal to its power to target creature you don't control.
// • Exile target artifact or enchantment.
pub fn card() -> CardDefinition {
    // As Cultivate: the card found stays (revealed) in the library.
    let found = ObjectFilter::card_in_library().among(Objects::named("found"));
    CardDefinition::instant(ARCHDRUIDS_CHARM, "Archdruid's Charm", "{G}{G}{G}").modal(vec![
        (
            vec![],
            Effect::seq(vec![
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .with_type(CardType::Land),
                    1,
                    CardDestination::Stay,
                )
                .named("found"),
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::named("found"),
                        filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    },
                    Effect::PutOntoBattlefield {
                        what: Objects::Matching(found.clone()),
                        owner_controls: false,
                        tapped: true,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                    Effect::ReturnToHand(Objects::Matching(found)),
                ),
            ]),
        ),
        (
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::creature().opponent_controls(),
            ],
            Effect::seq(vec![
                plus_one_counter_on(Objects::Target(0)),
                deals_its(0, 1, Quantity::Power),
            ]),
        ),
        (
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: false,
            },
        ),
    ])
}
