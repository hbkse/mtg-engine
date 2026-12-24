use crate::helpers::*;
use crate::ids::JIN_GITAXIAS_THE_GREAT_SYNTHESIS;
use mtg_engine_core::ability::{Ability, ActivatedAbility, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Jin-Gitaxias: Ward {2}
// Whenever you cast a noncreature spell with mana value 3 or greater, draw a card.
// {3}{U}: Exile Jin-Gitaxias, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery and only if you have seven or more cards in hand.
// // The Great Synthesis: (As this Saga enters and after your draw step, add a lore counter.)
// I — Draw cards equal to the number of cards in your hand. You have no maximum hand size for as long as you control this Saga.
// II — Return all non-Phyrexian creatures to their owners' hands.
// III — You may cast any number of spells from your hand without paying their mana costs. Exile this Saga, then return it to the battlefield (front face up).
pub fn card() -> CardDefinition {
    let cards_in_hand = || count(ObjectFilter::card_in_hand().you_control());
    CardDefinition::creature(
        JIN_GITAXIAS_THE_GREAT_SYNTHESIS,
        "Jin-Gitaxias",
        "{3}{U}{U}",
        &["Phyrexian", "Praetor"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell().min_mana_value(3)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast a noncreature spell with mana value 3 or greater, draw a card."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            condition: Some(Condition::AmountAtLeast {
                amount: cards_in_hand(),
                n: 7,
            }),
            ..ActivatedAbility::new(
                vec![mana("{3}{U}")],
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::This).named("exiled"),
                    Effect::put_onto_battlefield_transformed(
                        Objects::named("exiled"),
                        PlayerRef::OwnerOfThis,
                        None,
                    ),
                ]),
            )
        })
        .with_text("{3}{U}: Exile Jin-Gitaxias, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery and only if you have seven or more cards in hand."),
    )
    .with_back_face(
        CardDefinition::saga(JIN_GITAXIAS_THE_GREAT_SYNTHESIS, "The Great Synthesis", "")
            .with_color_indicator(&[Color::Blue])
            .with_ability(
                Ability::chapter(
                    &[1],
                    vec![],
                    Effect::seq(vec![
                        Effect::DrawCards {
                            player: PlayerRef::Controller,
                            count: cards_in_hand(),
                        },
                        // Rule 611.2b: for as long as you control this Saga.
                        Effect::ForAsLongAs {
                            condition: ForAsLongAs::YouControlSource,
                            effect: Box::new(Effect::player_gets(
                                PlayerRef::Controller,
                                StaticAbility::NoMaximumHandSize,
                            )),
                        },
                    ]),
                )
                .with_text("I — Draw cards equal to the number of cards in your hand. You have no maximum hand size for as long as you control this Saga."),
            )
            .with_ability(
                Ability::chapter(
                    &[2],
                    vec![],
                    Effect::ReturnToHand(Objects::Matching(
                        ObjectFilter::creature().not_subtype("Phyrexian"),
                    )),
                )
                .with_text("II — Return all non-Phyrexian creatures to their owners' hands."),
            )
            .with_ability(
                Ability::chapter(
                    &[3],
                    vec![],
                    Effect::seq(vec![
                        Effect::CastAnyNumber {
                            what: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                            free: true,
                            play_lands: false,
                            spells: None,
                            max_total_mana_value: None,
                            exiled_instead_of_graveyard: false,
                            max: None,
                        },
                        // Rule 712.11: it returns front face up.
                        Effect::exile(Objects::This).named("exiled"),
                        Effect::PutOntoBattlefield {
                            what: Objects::named("exiled"),
                            owner_controls: true,
                            tapped: false,
                            counters: vec![],
                            under: None,
                            attached_to: None,
                        },
                    ]),
                )
                .with_text("III — You may cast any number of spells from your hand without paying their mana costs. Exile this Saga, then return it to the battlefield (front face up)."),
            ),
    )
}
