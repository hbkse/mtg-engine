use crate::helpers::*;
use crate::ids::TARRIANS_JOURNAL_THE_TOMB_OF_ACLAZOTZ;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Tarrian's Journal: {T}, Sacrifice another artifact or creature: Draw a card. Activate only as a sorcery.
// {2}, {T}, Discard your hand: Transform Tarrian's Journal.
// // The Tomb of Aclazotz: (Transforms from Tarrian's Journal.)
// {T}: Add {B}.
// {T}: You may cast a creature spell from your graveyard this turn. If you do, it enters with a finality counter on it and is a Vampire in addition to its other types. (If a creature with a finality counter on it would die, exile it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        TARRIANS_JOURNAL_THE_TOMB_OF_ACLAZOTZ,
        "Tarrian's Journal",
        "{1}{B}",
    )
    .legendary()
    .with_subtypes(&["Book"])
    .with_ability(
        Ability::activated_sorcery(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(artifact_or_creature().other()),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{T}, Sacrifice another artifact or creature: Draw a card. Activate only as a sorcery."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap, Cost::DiscardHand],
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("{2}, {T}, Discard your hand: Transform Tarrian's Journal."),
    )
    .with_back_face(
        CardDefinition::land(TARRIANS_JOURNAL_THE_TOMB_OF_ACLAZOTZ, "The Tomb of Aclazotz")
            .legendary()
            .with_subtypes(&["Cave"])
            .with_ability(Ability::tap_for_mana(ManaType::Black))
            .with_ability(
                Ability::activated(
                    vec![Cost::Tap],
                    vec![],
                    // Rules 601.3 / 611.2c: a permission for the rest of the
                    // turn, for creature cards put there later too; used up
                    // by the one spell it lets you cast.
                    Effect::grant_player_abilities(vec![
                            Ability::Static(StaticAbility::MayPlay {
                                filter: ObjectFilter::card_in_graveyard()
                                    .you_control()
                                    .with_type(CardType::Creature),
                                cast_only: true,
                                free: false,
                                once_per_type: false,
                                condition: Some(Condition::PermissionUnusedThisTurn),
                                additional_costs: vec![],
                                life_for_mana_value: false,
                                exiled_instead_of_graveyard: false,
                            }),
                            // Rule 122.1h: the finality counter, put on as it
                            // enters.
                            Ability::Static(StaticAbility::GrantToPlayedThisWay(Box::new(
                                Ability::Static(StaticAbility::EntersWithCounters {
                                    filter: ObjectFilter::attached_self(),
                                    counter: CounterKind::finality(),
                                    count: 1.into(),
                                    condition: None,
                                }),
                            ))),
                            // Rule 611.2e: a Vampire as it enters.
                            Ability::Static(StaticAbility::PlayedThisWayEntersAs(
                                CharacteristicChanges {
                                    add_subtypes: vec!["Vampire".into()],
                                    ..Default::default()
                                },
                            )),
                        ]),
                )
                .with_text("{T}: You may cast a creature spell from your graveyard this turn. If you do, it enters with a finality counter on it and is a Vampire in addition to its other types."),
            ),
    )
}
