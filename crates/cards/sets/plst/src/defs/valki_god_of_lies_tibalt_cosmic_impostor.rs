use crate::helpers::*;
use crate::ids::VALKI_GOD_OF_LIES_TIBALT_COSMIC_IMPOSTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::CopyExceptions;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::CardSource;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Valki, God of Lies: When Valki enters, each opponent reveals their hand. For each opponent, exile a creature card they revealed this way until Valki leaves the battlefield.
// {X}: Choose a creature card exiled with Valki with mana value X. Valki becomes a copy of that card.
// // Tibalt, Cosmic Impostor: As Tibalt enters, you get an emblem with "You may play cards exiled with Tibalt, Cosmic Impostor, and you may spend mana as though it were mana of any color to cast those spells."
// +2: Exile the top card of each player's library.
// −3: Exile target artifact or creature.
// −8: Exile all graveyards. Add {R}{R}{R}.
pub fn card() -> CardDefinition {
    let with_tibalt = || {
        ObjectFilter::card_in_exile()
            .for_any_player()
            .exiled_with_source()
    };
    CardDefinition::creature(VALKI_GOD_OF_LIES_TIBALT_COSMIC_IMPOSTOR, "Valki, God of Lies", "{1}{B}", &["God"], 2, 1)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::seq(vec![
                    Effect::Reveal(Objects::Matching(
                        ObjectFilter::card_in_hand().opponent_controls(),
                    )),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::EachOpponent),
                        filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                        min: 1,
                        max: 1,
                        destination: CardDestination::Stay,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::Exile {
                        what: Objects::named("chosen"),
                        until_source_leaves: true,
                    },
                ]),
            )
            .with_text("When Valki enters, each opponent reveals their hand. For each opponent, exile a creature card they revealed this way until Valki leaves the battlefield."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{X}")],
                vec![],
                Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_exile()
                            .for_any_player()
                            .exiled_with_source()
                            .with_type(CardType::Creature)
                            .mana_value_amount(Amount::X),
                        1,
                    )
                    .named("chosen"),
                    Effect::BecomeCopy {
                        what: Objects::This,
                        of: Objects::named("chosen"),
                        except: CopyExceptions::default(),
                        keep_this_ability: false,
                        until_end_of_turn: false,
                    },
                ]),
            )
            .with_text("{X}: Choose a creature card exiled with Valki with mana value X. Valki becomes a copy of that card."),
        )
        .with_modal_back_face(
            CardDefinition::planeswalker(VALKI_GOD_OF_LIES_TIBALT_COSMIC_IMPOSTOR, "Tibalt, Cosmic Impostor", "{5}{B}{R}", "Tibalt", 5)
                .legendary()
                // Rule 114.2: the emblem goes on meaning what this Tibalt
                // exiles once he has left (ruling).
                .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
                    effect: Box::new(Effect::CreateEmblem {
                        abilities: vec![
                            Ability::Static(StaticAbility::MayPlay {
                                filter: with_tibalt(),
                                cast_only: false,
                                free: false,
                                once_per_type: false,
                                condition: None,
                                additional_costs: vec![],
                                life_for_mana_value: false,
                                exiled_instead_of_graveyard: false,
                            }),
                            Ability::Static(StaticAbility::AnyColorForSpells {
                                spells: with_tibalt(),
                            }),
                        ],
                        player: PlayerRef::Controller,
                    }),
                }))
                .with_ability(
                    Ability::loyalty(
                        2,
                        vec![],
                        Effect::ExileWithSource(Objects::TopOfLibrary {
                            of: PlayerRef::EachPlayer,
                            count: Box::new(Amount::Fixed(1)),
                        }),
                    )
                    .with_text("+2: Exile the top card of each player's library."),
                )
                .with_ability(
                    Ability::loyalty(
                        -3,
                        vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
                            CardType::Artifact,
                            CardType::Creature,
                        ]))],
                        Effect::ExileWithSource(Objects::Target(0)),
                    )
                    .with_text("−3: Exile target artifact or creature."),
                )
                .with_ability(
                    Ability::loyalty(
                        -8,
                        vec![],
                        Effect::seq(vec![
                            Effect::ExileWithSource(Objects::Matching(
                                ObjectFilter::card_in_graveyard().for_any_player(),
                            )),
                            Effect::produce(ManaProduce::Fixed(vec![
                                ManaType::Red,
                                ManaType::Red,
                                ManaType::Red,
                            ])),
                        ]),
                    )
                    .with_text("−8: Exile all graveyards. Add {R}{R}{R}."),
                ),
        )
}
