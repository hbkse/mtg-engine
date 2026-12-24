use crate::helpers::*;
use crate::ids::DARETTI_SCRAP_SAVANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Daretti, Scrap Savant: +2: Discard up to two cards, then draw that many cards.
// −2: Sacrifice an artifact. If you do, return target artifact card from your graveyard to the battlefield.
// −10: You get an emblem with "Whenever an artifact is put into your graveyard from the battlefield, return that card to the battlefield at the beginning of the next end step."
// Daretti, Scrap Savant can be your commander.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(DARETTI_SCRAP_SAVANT, "Daretti, Scrap Savant", "{3}{R}", "Daretti", 3)
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            Effect::seq(vec![
                Effect::DiscardAnyNumber {
                    player: PlayerRef::Controller,
                    max: Some(Amount::Fixed(2)),
                }
                .named("discarded"),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::named("discarded"),
                },
            ]),
        )
        .with_text("+2: Discard up to two cards, then draw that many cards."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Artifact)
                    .you_own(),
            )],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: artifact(),
                    count: Amount::Fixed(1),
                }
                .named("sacrificed"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("sacrificed"),
                        n: 1,
                    },
                    Effect::put_onto_battlefield(Objects::Target(0)),
                ),
            ]),
        )
        .with_text("−2: Sacrifice an artifact. If you do, return target artifact card from your graveyard to the battlefield."),
    )
    .with_ability(
        Ability::loyalty(
            -10,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![
                    Ability::triggered(
                        // Rule 404.2: "your graveyard" is where the ones you own go.
                        Trigger::put_into_graveyard_from(
                            artifact().you_own(),
                            FilterZone::Battlefield,
                        ),
                        vec![],
                        // Rules 603.7c / 400.7: the card it became there.
                        at_next_end_step(Effect::PutOntoBattlefield {
                            what: Objects::Triggering,
                            owner_controls: false,
                            under: Some(PlayerRef::Controller),
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        }),
                    )
                    .with_text("Whenever an artifact is put into your graveyard from the battlefield, return that card to the battlefield at the beginning of the next end step."),
                ],
            },
        )
        .with_text("−10: You get an emblem with \"Whenever an artifact is put into your graveyard from the battlefield, return that card to the battlefield at the beginning of the next end step.\""),
    )
}
