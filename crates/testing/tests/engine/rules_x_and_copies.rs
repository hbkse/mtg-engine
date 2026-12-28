//! X chosen as an ability resolves (107.3f, Myr Battlesphere), X in an
//! ability a copy gains (107.3j, Gigantoplasm), and casting a copy of a
//! card during resolution (112.1b / 707.12, Isochron Scepter), without
//! timing permission (608.2g, Panoptic Mirror).

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::*;

fn myr() -> CardDefinition {
    CardDefinition::creature_token("Myr", &[], &["Myr"], 1, 1).also_type(CardType::Artifact)
}

fn battlesphere_attacks() -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MYR_BATTLESPHERE])
        .permanent(P0, myr())
        .permanent(P0, myr())
        .permanent(P0, myr())
        .build();
    let sphere = s.find_on_battlefield(P0, &MYR_BATTLESPHERE).unwrap();
    let s = attack(&s, P0, &[sphere], P1);
    resolve_top(&s)
}

#[test]
fn x_undefined_by_the_text_is_chosen_as_the_ability_resolves() {
    // Rule 107.3f: tapping two Myr makes X 2.
    let s = battlesphere_attacks();
    let sphere = s.find_on_battlefield(P0, &MYR_BATTLESPHERE).unwrap();
    let myrs: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Myr Token")
        .map(|o| o.id)
        .collect();

    let s = choose(&s, P0, myrs[..2].to_vec());

    assert_eq!(s.power(sphere), Some(6));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Myr Token" && o.tapped)
            .count(),
        2
    );
}

#[test]
fn choosing_x_of_zero_does_nothing() {
    let s = battlesphere_attacks();
    let sphere = s.find_on_battlefield(P0, &MYR_BATTLESPHERE).unwrap();

    let s = choose(&s, P0, vec![]);

    assert_eq!(s.power(sphere), Some(4));
    assert_eq!(s.player(P1).life, 20);
}

/// Rules 107.3a / 602.2b: "{X}: ... X can't be 0": the activation's
/// restriction is checked with the X announced as it's activated.
#[test]
fn an_activated_ability_whose_x_cant_be_zero() {
    let well = CardDefinition::artifact(OracleId::new("test-well"), "Test Well", "{1}")
        .with_ability(Ability::Activated(ActivatedAbility {
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::X,
                n: 1,
            }),
            ..ActivatedAbility::new(
                vec![Cost::Mana(ManaCost::parse("{X}").unwrap())],
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::X,
                },
            )
        }));
    let s = Scenario::new()
        .permanent(P0, well)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let well = s.find_on_battlefield_named(P0, "Test Well").unwrap();
    assert!(activate_x(&s, P0, well, 0, vec![], Payment::from_pool(), 0).is_err());
    let s = resolve_top(&activate_x(&s, P0, well, 0, vec![], Payment::from_pool(), 2).unwrap());
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn x_in_a_gained_ability_is_defined_by_that_ability() {
    // Rule 107.3j: Gigantoplasm copies Bear Cub with "{X}: This creature
    // has base power and toughness X/X"; X is what that ability's cost
    // paid, not Gigantoplasm's (none).
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GIGANTOPLASM])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = cast(&s, P0, &GIGANTOPLASM, vec![], Payment::tap(&islands));
    let s = resolve_top(&s);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    let copy = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Bear Cub")
        .map(|o| o.id)
        .expect("Gigantoplasm entered as a copy");
    let index = s
        .abilities_of(copy)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = Scenario::new().mana(P0, ManaType::Blue, 5).add_to(&s);

    let s = activate_x(&s, P0, copy, index, vec![], Payment::from_pool(), 5).unwrap();
    let s = resolve_top(&s);

    assert_eq!((s.power(copy), s.toughness(copy)), (Some(5), Some(5)));
}

fn scepter_with_bolt() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[ISOCHRON_SCEPTER, LIGHTNING_BOLT])
        .build();
    let m = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = cast(&s, P0, &ISOCHRON_SCEPTER, vec![], Payment::tap(&m[..2]));
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.player(P0).hand.is_empty(), "Lightning Bolt was imprinted");
    let scepter = s.find_on_battlefield(P0, &ISOCHRON_SCEPTER).unwrap();
    let s = activate(&s, P0, scepter, 1, vec![], Payment::tap(&m[2..])).unwrap();
    let s = resolve_top(&s);
    option(&s, P0, 1)
}

fn the_copy(s: &GameState) -> ObjectId {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { copy, .. },
            ..
        }) => *copy,
        other => panic!("expected a cast-copy decision, got {other:?}"),
    }
}

#[test]
fn a_copy_of_a_card_can_be_cast_while_the_ability_resolves() {
    // Rules 112.1b / 707.12: the copy is cast (for free) and is a spell.
    let s = scepter_with_bolt();
    let copy = the_copy(&s);

    let s = cast_from(
        &s,
        P0,
        copy,
        vec![Target::Player(P1)],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1, "the copy is a spell on the stack");
    let s = resolve_top(&s);

    assert_eq!(s.player(P1).life, 17);
    assert!(
        s.player(P0).graveyard.is_empty(),
        "the copy ceased to exist"
    );
    assert_eq!(s.exile.len(), 1, "the imprinted Bolt stays exiled");
}

#[test]
fn a_copy_that_isnt_cast_ceases_to_exist() {
    let s = scepter_with_bolt();
    let copy = the_copy(&s);

    let s = option(&s, P0, 0);

    assert!(s.object(copy).is_none());
    assert_eq!(s.player(P1).life, 20);
    assert!(s.stack.is_empty());
}

#[test]
fn a_sorcery_cast_during_a_resolution_needs_no_timing_permission() {
    // Rule 608.2g: Panoptic Mirror casts a copy of Lava Spike (a sorcery)
    // in its controller's upkeep, while its triggered ability resolves.
    let s = Scenario::new()
        .battlefield(P0, &[PANOPTIC_MIRROR, MOUNTAIN])
        .hand(P0, &[LAVA_SPIKE])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let mirror = s.find_on_battlefield(P0, &PANOPTIC_MIRROR).unwrap();
    let mountain = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = activate_x(&s, P0, mirror, 0, vec![], Payment::tap(&mountain), 1).unwrap();
    let s = resolve_top(&s);
    let spike = s.find_in_hand(P0, &LAVA_SPIKE).unwrap();
    let s = choose(&s, P0, vec![spike]);
    assert_eq!(s.exile.len(), 1, "Lava Spike was imprinted");

    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::EffectChoice { .. }))
    });
    assert_eq!(s.turn.step, Step::Upkeep);
    let s = option(&s, P0, 1);
    let copy = the_copy(&s);
    let s = cast_from(
        &s,
        P0,
        copy,
        vec![Target::Player(P1)],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .expect("a sorcery copy can be cast mid-resolution in the upkeep");
    let s = resolve_top(&s);

    assert_eq!(s.player(P1).life, 17);
}

/// Rule 608.2g: "you may cast up to N spells from among them": they're cast
/// one at a time while the effect resolves, and once N were cast the rest
/// can't be.
#[test]
fn casting_up_to_n_spells_during_a_resolution_stops_after_n() {
    let caster = CardDefinition::artifact(OracleId::new("test-caster"), "Test Caster", "{3}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::CastAnyNumber {
                what: Objects::Matching(ObjectFilter::card_in_exile()),
                free: true,
                play_lands: false,
                spells: None,
                max_total_mana_value: None,
                exiled_instead_of_graveyard: false,
                max: Some(1),
            },
        ));
    let s = Scenario::new()
        .permanent(P0, caster)
        .exile(P0, &[LIGHTNING_BOLT, LAVA_SPIKE])
        .build();
    let caster = s.find_on_battlefield_named(P0, "Test Caster").unwrap();
    let s = resolve_top(&activate(&s, P0, caster, 0, vec![], Payment::default()).unwrap());
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { cards, .. },
            ..
        }) => cards.clone(),
        other => panic!("expected CastAnyOf, got {other:?}"),
    };
    assert_eq!(cards.len(), 2, "either may be cast");
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let spike = exiled(&s, &LAVA_SPIKE);

    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();

    assert!(s.pending.is_none(), "one was cast: no more are offered");
    assert!(
        cast_from(&s, P0, spike, vec![Target::Player(P1)], free()).is_err(),
        "the other can't be cast"
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// "You may play lands and cast spells from among them": with
/// `play_lands`, the land cards are offered too and played while the
/// effect resolves (rule 305.1), as the turn's land play (305.2a), and only
/// while one is left (305.2); without it a land isn't offered (305.9).
#[test]
fn playing_lands_and_casting_spells_during_a_resolution() {
    let player = |play_lands| {
        CardDefinition::artifact(OracleId::new("test-player"), "Test Player", "{3}").with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
                vec![],
                Effect::CastAnyNumber {
                    what: Objects::Matching(ObjectFilter::card_in_exile()),
                    free: true,
                    max: None,
                    play_lands,
                    spells: None,
                    max_total_mana_value: None,
                    exiled_instead_of_graveyard: false,
                },
            ),
        )
    };
    let offered = |s: &GameState| match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { cards, lands, .. },
            ..
        }) => (cards.clone(), lands.clone()),
        other => panic!("expected CastAnyOf, got {other:?}"),
    };
    let s = Scenario::new()
        .permanent(P0, player(false))
        .exile(P0, &[LIGHTNING_BOLT, FOREST])
        .build();
    let source = s.find_on_battlefield_named(P0, "Test Player").unwrap();
    let s = resolve_top(&activate(&s, P0, source, 0, vec![], Payment::default()).unwrap());
    let (cards, lands) = offered(&s);
    assert_eq!(cards.len(), 1);
    assert!(lands.is_empty(), "a land can't be cast");
    let forest = exiled(&s, &FOREST);
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );

    let s = Scenario::new()
        .permanent(P0, player(true))
        .exile(P0, &[LIGHTNING_BOLT, FOREST, MOUNTAIN])
        .build();
    let source = s.find_on_battlefield_named(P0, "Test Player").unwrap();
    let s = resolve_top(&activate(&s, P0, source, 0, vec![], Payment::default()).unwrap());
    let (_, lands) = offered(&s);
    assert_eq!(lands.len(), 2);
    // The engine words it, lands included.
    let words = mtg_engine::queries::pending_description(&s).unwrap();
    assert_eq!(
        words.text,
        "Play lands and cast spells from among the cards"
    );
    assert_eq!(
        words.detail.as_deref(),
        Some("Spells without paying their mana costs; each land as one of your land plays.")
    );
    assert_eq!(queries::choice_labels(&s), ["Stop"]);
    let forest = exiled(&s, &FOREST);
    let mountain = exiled(&s, &MOUNTAIN);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let (cards, lands) = offered(&s);
    assert_eq!((cards.len(), lands), (1, vec![mountain]), "the rest again");
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, mountain).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "one land play a turn"
    );
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// Rules 707.12 / 608.2g: "copy those cards. You may cast up to N of the
/// copies without paying their mana costs": the copies are offered one at
/// a time; after N, or when the player stops, the rest cease to exist.
#[test]
fn casting_up_to_n_copies_of_cards() {
    let copier = CardDefinition::artifact(OracleId::new("test-copier"), "Test Copier", "{3}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::cast_copies_free(Objects::Matching(ObjectFilter::card_in_exile()), 1),
        ));
    let s = Scenario::new()
        .permanent(P0, copier)
        .exile(P0, &[LIGHTNING_BOLT, LAVA_SPIKE, FOREST])
        .build();
    let copier = s.find_on_battlefield_named(P0, "Test Copier").unwrap();
    let s = resolve_top(&activate(&s, P0, copier, 0, vec![], Payment::default()).unwrap());
    let copies = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastOneOfCopies { copies, .. },
            ..
        }) => copies.clone(),
        other => panic!("expected CastOneOfCopies, got {other:?}"),
    };
    assert_eq!(copies.len(), 2, "no copy of the land is offered");

    let s = cast_from(&s, P0, copies[0], vec![Target::Player(P1)], free()).unwrap();

    assert!(s.pending.is_none(), "one was cast: no more");
    assert!(
        s.object(copies[1]).is_none(),
        "the other copy ceased to exist"
    );
    assert_eq!(s.exile.len(), 3, "the cards stay in exile");
    assert_eq!(resolve_top(&s).player(P1).life, 17);
}

/// Rules 707.12 / 601.2f-h: "copy them. You may cast any number of the
/// copies": each is cast paying its costs, and after one is cast the rest
/// are offered again.
#[test]
fn casting_any_number_of_copies_paying_their_costs() {
    let copier = CardDefinition::artifact(OracleId::new("test-copier"), "Test Copier", "{3}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::cast_copies_paying(Objects::Matching(ObjectFilter::card_in_exile())),
        ));
    let s = Scenario::new()
        .permanent(P0, copier)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .exile(P0, &[LIGHTNING_BOLT, LAVA_SPIKE])
        .build();
    let copier = s.find_on_battlefield_named(P0, "Test Copier").unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&activate(&s, P0, copier, 0, vec![], Payment::default()).unwrap());
    let copies = match &s.pending {
        Some(Decision::EffectChoice {
            choice:
                EffectChoice::CastOneOfCopies {
                    copies,
                    paying_costs: true,
                    ..
                },
            ..
        }) => copies.clone(),
        other => panic!("expected CastOneOfCopies paying costs, got {other:?}"),
    };
    assert!(
        cast_from(&s, P0, copies[0], vec![Target::Player(P1)], free()).is_err(),
        "not free"
    );
    let s = cast_from(
        &s,
        P0,
        copies[0],
        vec![Target::Player(P1)],
        Payment::tap(&mountains[..1]),
    )
    .unwrap();
    let copies = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastOneOfCopies { copies, .. },
            ..
        }) => copies.clone(),
        other => panic!("the other copy is offered again, got {other:?}"),
    };
    let s = cast_from(
        &s,
        P0,
        copies[0],
        vec![Target::Player(P1)],
        Payment::tap(&mountains[1..]),
    )
    .unwrap();
    assert!(s.pending.is_none());
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 14, "Bolt and Lava Spike, 3 each");
}

/// Rules 707.12 / 608.3f / 601.2i: a copy of a card is cast, so the token it
/// becomes was: "if you cast it" holds, and what was spent and chosen for it
/// is known.
#[test]
fn a_token_that_a_cast_copy_became_was_cast() {
    let mut tallier = CardDefinition::creature(
        OracleId::new("test-tallier"),
        "Tallier",
        "{R}",
        &["Bear"],
        2,
        2,
    );
    for (c, n) in [
        (Condition::YouCastIt, 1),
        (Condition::WasCast, 10),
        (Condition::CastFromHand, 100),
    ] {
        tallier = tallier.with_ability(Ability::triggered_if(
            Trigger::this_enters(),
            c,
            vec![],
            Effect::gain_life(n),
        ));
    }
    let copier = CardDefinition::artifact(OracleId::new("test-copier"), "Test Copier", "{3}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::cast_copies_paying(Objects::Matching(ObjectFilter::card_in_exile())),
        ));
    let s = Scenario::new()
        .permanent(P0, copier)
        .battlefield(P0, &[MOUNTAIN])
        .card_in_exile(P0, tallier)
        .build();
    let copier = s.find_on_battlefield_named(P0, "Test Copier").unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&activate(&s, P0, copier, 0, vec![], Payment::default()).unwrap());
    let copies = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastOneOfCopies { copies, .. },
            ..
        }) => copies.clone(),
        other => panic!("expected CastOneOfCopies, got {other:?}"),
    };

    let s = cast_from(&s, P0, copies[0], vec![], Payment::tap(&mountains)).unwrap();
    let s = resolve_stack(&s);

    let token = s.find_on_battlefield_named(P0, "Tallier").unwrap();
    let token = s.object(token).unwrap();
    assert!(token.card.is_token);
    assert_eq!(token.cast_from_zone, Some(Zone::Exile));
    assert_eq!(token.mana_spent_to_cast, vec![ManaType::Red]);
    assert_eq!(s.player(P0).life, 31, "cast, by its controller, from exile");
}

/// Rules 707.12 / 608.2c (Eye of the Storm: "Whenever a player casts an
/// instant or sorcery card, exile it. Then that player copies each instant
/// or sorcery card exiled with this enchantment. For each copy, the player
/// may cast the copy without paying its mana cost."): the player the
/// instruction names, not the ability's controller, makes the copies, owns
/// them, is asked, and casts them.
#[test]
fn rule_707_12_copies_cast_by_the_player_the_instruction_names() {
    let eye = CardDefinition::enchantment(OracleId::new("test-eye"), "Test Eye", "{0}")
        .with_ability(Ability::triggered(
            Trigger::casts(
                Who::Any,
                ObjectFilter::spell()
                    .any_type(&[CardType::Instant, CardType::Sorcery])
                    .represented_by_card(),
            ),
            vec![],
            Effect::seq(vec![
                Effect::ExileWithSource(Objects::Triggering),
                Effect::performed_by(
                    PlayerRef::Triggering,
                    Effect::cast_copies_free(Objects::ExiledWithThis, u32::MAX),
                ),
            ]),
        ));
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, eye)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(&s, P1, bolt, vec![Target::Player(P0)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 1, "the Bolt was exiled");
    assert!(s.stack.is_empty(), "it won't resolve");
    let copies = match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::CastOneOfCopies { copies, .. },
            ..
        }) => {
            assert_eq!(*player, P1, "the caster of the card is asked");
            copies.clone()
        }
        other => panic!("expected CastOneOfCopies, got {other:?}"),
    };
    assert_eq!(s.object(copies[0]).unwrap().owner, P1);
    assert!(cast_from(&s, P0, copies[0], vec![Target::Player(P1)], free()).is_err());
    let s = cast_from(&s, P1, copies[0], vec![Target::Player(P0)], free()).unwrap();
    assert!(s.pending.is_none());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 17);
}

/// Rule 707.7: copied linked abilities are linked on the copy: Gigantoplasm
/// as a Hoarding Dragon exiles a card with its own enters ability, and its
/// own dies ability returns that card; the original's link is untouched.
#[test]
fn copied_linked_abilities_stay_linked_on_the_copy() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, HOARDING_DRAGON])
        .hand(P0, &[GIGANTOPLASM])
        .library(P0, &[FELDONS_CANE, FOREST])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let original = s.find_on_battlefield(P0, &HOARDING_DRAGON).unwrap();
    let s = resolve_top(&cast(&s, P0, &GIGANTOPLASM, vec![], Payment::tap(&islands)));
    let s = choose(&s, P0, vec![original]);
    let copy = s
        .permanents()
        .find(|o| o.card.name == "Hoarding Dragon" && o.id != original)
        .map(|o| o.id)
        .expect("Gigantoplasm entered as a copy");
    // Its enters ability: search for the artifact and exile it.
    let s = option(&resolve_top(&s), P0, 1);
    let cane = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Feldon's Cane")
        .unwrap();
    let s = choose(&s, P0, vec![cane]);
    assert_eq!(s.object(copy).unwrap().exiled_with.len(), 1);
    assert!(s.object(original).unwrap().exiled_with.is_empty());
    // It dies (a 4/4: two Lightning Bolts): its dies ability returns the
    // card it exiled.
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .add_to(&s);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(copy)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(copy)],
        Payment::from_pool(),
    ));
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.find_in_hand(P0, &FELDONS_CANE).is_some());
}

/// Rule 707.12a: Mnemonic Deluge makes three copies of Lightning Bolt, and
/// its controller decides for each copy whether to cast it: here the first
/// and third, not the second.
#[test]
fn several_copies_may_each_be_cast_or_not() {
    let s = Scenario::new()
        .graveyard(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[MNEMONIC_DELUGE])
        .mana(P0, ManaType::Blue, 9)
        .build();
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MNEMONIC_DELUGE,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    let free = || Payment {
        alternative: Some(AlternativeCost::WithoutPayingManaCost),
        ..Payment::default()
    };
    let s = cast_from(&s, P0, the_copy(&s), vec![Target::Player(P1)], free()).unwrap();
    let s = option(&s, P0, 0);
    let s = cast_from(&s, P0, the_copy(&s), vec![Target::Player(P1)], free()).unwrap();
    assert_eq!(s.exile.len(), 2, "the Bolt and Mnemonic Deluge");
    let mut s = s;
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P1).life, 14, "two copies cast");
}

/// Rule 707.9g: Superior Spider-Man enters as a copy of the Gigantoplasm card
/// in a graveyard ("when you do, exile that card"), then applies the copied
/// Gigantoplasm's own copy effect to become a Bear Cub: the later copy effect
/// means the linked exile trigger doesn't trigger. Declining the second copy,
/// it does.
#[test]
fn a_later_copy_effect_stops_the_linked_when_you_do_trigger() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP, ISLAND, ISLAND])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P1, &[GIGANTOPLASM])
        .hand(P0, &[SUPERIOR_SPIDER_MAN])
        .build();
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0)
        .map(|o| o.id)
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUPERIOR_SPIDER_MAN,
        vec![],
        Payment::tap(&lands),
    ));
    let plasm = s.find_in_graveyard(P1, &GIGANTOPLASM).unwrap();
    let s = choose(&s, P0, vec![plasm]);
    assert!(
        matches!(s.pending, Some(Decision::EnterAsCopy { .. })),
        "the copied copy effect"
    );
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let twice = choose(&s, P0, vec![bear]);
    assert!(twice.stack.is_empty(), "no exile trigger");
    assert!(twice.find_in_graveyard(P1, &GIGANTOPLASM).is_some());
    let once = choose(&s, P0, vec![]);
    let once = resolve_top(&once);
    assert!(
        once.find_in_graveyard(P1, &GIGANTOPLASM).is_none(),
        "exiled"
    );
}

/// Rules 614.1c / 707.9e / 110.5b: "you may have this land enter tapped as
/// a copy of any land card in a graveyard, except it's a Cave in addition
/// to its other types": entering tapped is part of entering as a copy (it
/// never becomes tapped), so a land that doesn't copy enters untapped.
#[test]
fn a_land_may_enter_tapped_as_a_copy() {
    let echo = CardDefinition::land(OracleId::new("test-echo"), "Echo").with_ability(
        Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::card_in_graveyard().with_type(CardType::Land),
            except: CopyExceptions {
                add_subtypes: vec!["Cave".into()],
                enters_tapped: true,
                ..Default::default()
            },
            then: None,
        }),
    );
    let watcher = CardDefinition::enchantment(OracleId::new("test-watch"), "Watch", "{0}")
        .with_ability(Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::permanent()),
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .card_in_hand(P0, echo)
        .permanent(P0, watcher)
        .graveyard(P1, &[FOREST])
        .build();
    let card = s.find_in_hand_named(P0, "Echo").unwrap();
    let s = act(&s, GameAction::play_land(P0, card).build());
    assert!(matches!(s.pending, Some(Decision::EnterAsCopy { .. })));
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let copied = choose(&s, P0, vec![forest]);
    let land = copied.find_on_battlefield(P0, &FOREST).unwrap();
    let chars = copied.characteristics(land).unwrap();
    assert!(chars.has_subtype("Cave") && chars.has_subtype("Forest"));
    assert!(copied.object(land).unwrap().tapped);
    assert!(copied.stack.is_empty(), "it never became tapped");

    let declined = choose(&s, P0, vec![]);
    let land = declined.find_on_battlefield_named(P0, "Echo").unwrap();
    assert!(!declined.object(land).unwrap().tapped);
}

/// Rules 707.9e / 614.1c: "you may have this creature enter as a copy of
/// any creature on the battlefield, except it enters with a shield counter
/// on it if you control that creature": an additional effect judged on the
/// copied object, for the copy's controller.
#[test]
fn a_copy_enters_with_a_counter_if_its_controller_controls_the_copied_creature() {
    let operative = CardDefinition::creature(
        OracleId::new("test-operative"),
        "Operative",
        "{0}",
        &["Shapeshifter"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions {
            counters_if: vec![(
                CopyCountersIf::Copied(ObjectFilter::creature().you_control()),
                CounterKind::Named("shield".into()),
                1,
            )],
            ..Default::default()
        },
        then: None,
    }));
    let s = Scenario::new()
        .card_in_hand(P0, operative)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SIEGE_WURM])
        .build();
    let card = s.find_in_hand_named(P0, "Operative").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(matches!(s.pending, Some(Decision::EnterAsCopy { .. })));
    let shield = CounterKind::Named("shield".into());
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();

    let of_mine = choose(&s, P0, vec![mine]);
    let copy = of_mine
        .find_all_on_battlefield(P0, &BEAR_CUB)
        .into_iter()
        .find(|id| *id != mine)
        .unwrap();
    assert_eq!(of_mine.object(copy).unwrap().counter(&shield), 1);

    let of_theirs = choose(&s, P0, vec![theirs]);
    let copy = of_theirs.find_on_battlefield(P0, &SIEGE_WURM).unwrap();
    assert_eq!(of_theirs.object(copy).unwrap().counter(&shield), 0);
}

/// Rule 707.2c: Metamorphic Alteration's copy effect (from a static ability)
/// uses the chosen creature's copiable values as they were when it began:
/// the enchanted Bear Cub stays a Siege Wurm after the Wurm is destroyed.
#[test]
fn a_static_copy_effect_fixes_its_values_as_it_begins() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SIEGE_WURM])
        .hand(P0, &[METAMORPHIC_ALTERATION, DEADLY_PLOT])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 4)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &METAMORPHIC_ALTERATION,
        vec![Target::Object(bear)],
        Payment::from_pool().with_pool(vec![0, 1]),
    ));
    let s = choose(&s, P0, vec![wurm]);
    assert_eq!(s.characteristics(bear).unwrap().name, "Siege Wurm");
    assert_eq!(s.power(bear), Some(5));
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &DEADLY_PLOT,
        vec![Target::Object(wurm)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_in_graveyard(P1, &SIEGE_WURM).is_some());
    assert_eq!(s.characteristics(bear).unwrap().name, "Siege Wurm");
    assert_eq!(s.toughness(bear), Some(5));
}

/// Rule 113.6g: "this spell can't be copied" works on the stack: an effect
/// that would copy it (here casualty's) makes no copy.
#[test]
fn a_spell_that_cant_be_copied_isnt() {
    let s = Scenario::new()
        .battlefield(P0, &[SILVERQUILL_THE_DISPUTANT, SAVANNAH_LIONS])
        .hand(P0, &[QUICK_STUDY, CHOREOGRAPHED_SPARKS])
        .library(P0, &[FOREST; 6])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool());
    let study = s.stack.last().unwrap().source_object();
    let card = s.find_in_hand(P0, &CHOREOGRAPHED_SPARKS).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(study)])
            .payment(Payment {
                additional: vec![AdditionalCost::Casualty(lions)],
                ..Payment::default()
            })
            .modes(vec![0])
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(
        s.stack.len(),
        3,
        "Quick Study, Sparks, the casualty trigger"
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 2, "no copy of Sparks");
}

// ----- Copy exceptions (707.9b, 707.10) -------------------------------------------------

fn free_ability(effect: Effect, targets: Vec<TargetSpec>) -> Ability {
    Ability::activated(
        vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
        targets,
        effect,
    )
}

/// Rules 707.9b / 205.4b: "create a token that's a copy of target
/// artifact, except it's legendary": the copy gains the supertype as part
/// of its copiable values and keeps the rest.
#[test]
fn a_copy_except_its_legendary() {
    let maker = CardDefinition::artifact(OracleId::new("test-station"), "Test Station", "{3}")
        .with_ability(free_ability(
            Effect::CreateTokenCopies {
                attached_to: None,
                tapped: false,
                of: Objects::Target(0),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: CopyExceptions {
                    add_supertypes: vec![Supertype::Legendary],
                    ..Default::default()
                },
            },
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
        ));
    let relic = CardDefinition::artifact(OracleId::new("test-relic"), "Test Relic", "{1}")
        .with_supertype(Supertype::Snow);
    let s = Scenario::new()
        .permanent(P0, maker)
        .permanent(P0, relic)
        .build();
    let maker = s.find_on_battlefield_named(P0, "Test Station").unwrap();
    let relic = s.find_on_battlefield_named(P0, "Test Relic").unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            maker,
            0,
            vec![Target::Object(relic)],
            Payment::default(),
        )
        .unwrap(),
    );
    let token = s
        .permanents()
        .find(|o| o.card.is_token)
        .expect("a token copy")
        .id;
    let chars = s.characteristics(token).unwrap();
    assert_eq!(chars.name, "Test Relic");
    assert!(chars.is_legendary() && chars.supertypes.contains(&Supertype::Snow));
    assert!(!s.characteristics(relic).unwrap().is_legendary());
}

/// Rules 707.9b / 205.1a: "becomes a copy of target creature, except his
/// name is ... and he's a legendary Human Villain creature" (not "in
/// addition to its other types"): those types replace the copied ones.
#[test]
fn a_copy_except_it_is_other_types() {
    let mimic = CardDefinition::creature(
        OracleId::new("test-mimic"),
        "Test Mimic",
        "{4}",
        &["Human"],
        1,
        1,
    )
    .legendary()
    .with_ability(free_ability(
        Effect::BecomeCopy {
            what: Objects::This,
            of: Objects::Target(0),
            except: CopyExceptions {
                name: Some("Test Mimic".into()),
                set_types: Some(vec![CardType::Creature]),
                set_subtypes: Some(vec!["Human".into(), "Villain".into()]),
                add_supertypes: vec![Supertype::Legendary],
                ..Default::default()
            },
            keep_this_ability: false,
            until_end_of_turn: true,
        },
        vec![TargetSpec::creature().other()],
    ));
    let golem = CardDefinition::creature(
        OracleId::new("test-golem"),
        "Test Golem",
        "{3}",
        &["Golem"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Trample]);
    let s = Scenario::new()
        .permanent(P0, mimic)
        .permanent(P1, golem)
        .build();
    let mimic = s.find_on_battlefield_named(P0, "Test Mimic").unwrap();
    let golem = s.find_on_battlefield_named(P1, "Test Golem").unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mimic,
            0,
            vec![Target::Object(golem)],
            Payment::default(),
        )
        .unwrap(),
    );
    let chars = s.characteristics(mimic).unwrap();
    assert_eq!(chars.name, "Test Mimic");
    assert_eq!(chars.types, vec![CardType::Creature], "not an artifact");
    assert_eq!(
        chars.subtypes,
        vec!["Human".to_string(), "Villain".to_string()]
    );
    assert!(chars.is_legendary());
    assert_eq!((s.power(mimic), s.toughness(mimic)), (Some(3), Some(3)));
    assert!(s.has_keyword(mimic, Keyword::Trample));
}

/// Rules 707.9b / 205.1a: "except it's a 5/5 black Demon" sets its creature
/// types only: the copied artifact type (Equipment) stays.
#[test]
fn a_copy_except_its_creature_type_keeps_other_subtypes() {
    let mimic = CardDefinition::creature(
        OracleId::new("test-mimic"),
        "Test Mimic",
        "{4}",
        &["Human"],
        1,
        1,
    )
    .with_ability(free_ability(
        Effect::BecomeCopy {
            what: Objects::This,
            of: Objects::Target(0),
            except: CopyExceptions {
                power_toughness: Some((5, 5)),
                set_subtypes: Some(vec!["Demon".into()]),
                ..Default::default()
            },
            keep_this_ability: false,
            until_end_of_turn: true,
        },
        vec![TargetSpec::creature().other()],
    ));
    let blade = CardDefinition::creature(
        OracleId::new("test-living-blade"),
        "Test Living Blade",
        "{3}",
        &["Equipment", "Golem"],
        3,
        3,
    )
    .also_type(CardType::Artifact);
    let s = Scenario::new()
        .permanent(P0, mimic)
        .permanent(P1, blade)
        .build();
    let mimic = s.find_on_battlefield_named(P0, "Test Mimic").unwrap();
    let blade = s
        .find_on_battlefield_named(P1, "Test Living Blade")
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mimic,
            0,
            vec![Target::Object(blade)],
            Payment::default(),
        )
        .unwrap(),
    );
    let chars = s.characteristics(mimic).unwrap();
    assert_eq!(chars.name, "Test Living Blade");
    assert!(chars.has_subtype("Demon") && chars.has_subtype("Equipment"));
    assert!(!chars.has_subtype("Golem"));
    assert_eq!((s.power(mimic), s.toughness(mimic)), (Some(5), Some(5)));
}

fn test_golem() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-golem"),
        "Test Golem",
        "{3}",
        &["Golem"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
}

/// Rules 707.4 / 611.2a: "target creature becomes a copy of a second
/// target creature until end of turn": an object other than the source
/// becomes the copy, and has its own copiable values again as the turn
/// ends (514.2).
#[test]
fn another_permanent_becomes_a_copy_until_end_of_turn() {
    let tinker = CardDefinition::creature(
        OracleId::new("test-tinker"),
        "Test Tinker",
        "{1}",
        &["Human"],
        1,
        1,
    )
    .with_ability(free_ability(
        Effect::BecomeCopy {
            what: Objects::Target(0),
            of: Objects::Target(1),
            except: Default::default(),
            keep_this_ability: false,
            until_end_of_turn: true,
        },
        vec![TargetSpec::creature(), TargetSpec::creature()],
    ));
    let s = Scenario::new()
        .permanent(P0, tinker)
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P1, test_golem())
        .build();
    let tinker = s.find_on_battlefield_named(P0, "Test Tinker").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let golem = s.find_on_battlefield_named(P1, "Test Golem").unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tinker,
            0,
            vec![Target::Object(bear), Target::Object(golem)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.characteristics(bear).unwrap().name, "Test Golem");
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert_eq!(
        s.characteristics(tinker).unwrap().name,
        "Test Tinker",
        "the source isn't the copy"
    );
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.characteristics(bear).unwrap().name, "Bear Cub");
}

/// Rules 707.2 / 707.4: "each creature you control becomes a copy of target
/// creature": every one of them does, indefinitely; other permanents
/// don't.
#[test]
fn each_matching_permanent_becomes_a_copy() {
    let spell = CardDefinition::instant(OracleId::new("test-mirror"), "Test Mirror", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::BecomeCopy {
            what: Objects::Matching(ObjectFilter::creature().you_control()),
            of: Objects::Target(0),
            except: Default::default(),
            keep_this_ability: false,
            until_end_of_turn: false,
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, FOREST])
        .permanent(P1, test_golem())
        .card_in_hand(P0, spell)
        .build();
    let golem = s.find_on_battlefield_named(P1, "Test Golem").unwrap();
    let card = s.find_in_hand_named(P0, "Test Mirror").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(golem)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.number == 2);
    for bear in s.find_all_on_battlefield(P0, &BEAR_CUB) {
        let chars = s.characteristics(bear).unwrap();
        assert_eq!(chars.name, "Test Golem");
        assert!(chars.has_type(CardType::Artifact));
    }
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert_eq!(s.characteristics(forest).unwrap().name, "Forest");
}

/// Rules 707.4 / 611.2b: a copy effect "for as long as [this] remains on
/// the battlefield" outlasts the turn and ends as the source leaves.
#[test]
fn a_copy_lasts_as_long_as_its_source_remains() {
    let idol = CardDefinition::artifact(OracleId::new("test-idol"), "Test Idol", "{1}")
        .with_ability(free_ability(
            Effect::ForAsLongAs {
                condition: ForAsLongAs::SourceRemainsOnBattlefield,
                effect: Box::new(Effect::BecomeCopy {
                    what: Objects::Target(0),
                    of: Objects::Target(1),
                    except: Default::default(),
                    keep_this_ability: false,
                    until_end_of_turn: true,
                }),
            },
            vec![TargetSpec::creature(), TargetSpec::creature()],
        ));
    let shatter = CardDefinition::instant(OracleId::new("test-shatter"), "Test Shatter", "{0}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        );
    let s = Scenario::new()
        .permanent(P0, idol)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[MYR_BATTLESPHERE])
        .card_in_hand(P0, shatter)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let idol = s.find_on_battlefield_named(P0, "Test Idol").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let myr = s.find_on_battlefield(P1, &MYR_BATTLESPHERE).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            idol,
            0,
            vec![Target::Object(bear), Target::Object(myr)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(
        s.characteristics(bear).unwrap().name,
        "Myr Battlesphere",
        "still a copy on the next turn"
    );
    let s = advance_until(&s, |s| s.turn.number == 3 && s.priority == Some(P0));
    let card = s.find_in_hand_named(P0, "Test Shatter").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Object(idol)], Payment::default()).unwrap(),
    );
    assert_eq!(s.characteristics(bear).unwrap().name, "Bear Cub");
}

/// Rules 110.5b / 508.4: token copies created "tapped and attacking" enter
/// tapped (they never become tapped, so "becomes tapped" abilities don't
/// trigger) and attacking.
#[test]
fn token_copies_created_tapped_and_attacking() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watch"), "Test Watch", "{0}")
        .with_ability(Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::creature()),
            vec![],
            Effect::gain_life(1),
        ));
    let spell = CardDefinition::instant(OracleId::new("test-ambush"), "Test Ambush", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::CreateTokenCopies {
                attached_to: None,
                of: Objects::Target(0),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
                tapped: true,
            }
            .named("created"),
            Effect::PutIntoCombatAttacking(Objects::named("created")),
        ]),
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, watcher)
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, spell)
        .build();
    let s = apply(
        &s,
        GameAction::declare_attackers(P0, vec![]).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.priority, Some(P0));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Test Ambush").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Object(bear)], Payment::default()).unwrap(),
    );
    let token = s
        .permanents()
        .find(|o| o.card.is_token)
        .expect("a token copy");
    assert!(token.tapped, "tapped");
    assert!(token.is_attacking());
    assert!(s.stack.is_empty(), "no \"becomes tapped\" trigger");
    assert_eq!(s.player(P0).life, 20);
}

/// Rules 707.10 / 707.9b / 707.10f: "copy that spell, except the copy isn't
/// legendary": the copy, and the token it becomes (608.3f),
/// isn't legendary; the original still is.
#[test]
fn a_spell_copy_except_it_isnt_legendary() {
    let hero = CardDefinition::creature(
        OracleId::new("test-hero"),
        "Test Hero",
        "{0}",
        &["Human"],
        2,
        2,
    )
    .legendary();
    let clone = CardDefinition::instant(OracleId::new("test-clone"), "Test Clone", "{0}").spell(
        vec![TargetSpec::creature_spell()],
        Effect::copy_spell(0).copy_except(CopyExceptions {
            not_legendary: true,
            ..Default::default()
        }),
    );
    let s = Scenario::new()
        .card_in_hand(P0, hero)
        .card_in_hand(P0, clone)
        .build();
    let hero = s.find_in_hand_named(P0, "Test Hero").unwrap();
    let s = cast_from(&s, P0, hero, vec![], Payment::from_pool()).unwrap();
    let spell = spell_at(&s, 0);
    let clone = s.find_in_hand_named(P0, "Test Clone").unwrap();
    let s = cast_from(
        &s,
        P0,
        clone,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let heroes: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Test Hero")
        .map(|o| (o.card.is_token, o.card.is_legendary()))
        .collect();
    assert_eq!(heroes.len(), 2, "both resolved, no legend rule");
    assert!(heroes.contains(&(true, false)) && heroes.contains(&(false, true)));
}

#[test]
fn a_spell_copy_except_that_the_copy_is_red() {
    // Rule 707.9b: Fork's copy of a blue spell is red.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P1, &[BEAR_CUB, LLANOWAR_ELVES])
        .hand(P0, &[UNSUMMON, FORK])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let s = cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let unsummon = s.stack[0].source_object();
    let s = cast(
        &s,
        P0,
        &FORK,
        vec![Target::Object(unsummon)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(elves)]);
    let copy = s.stack.last().unwrap().source_object();
    assert_eq!(s.characteristics(copy).unwrap().colors, vec![Color::Red]);
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.player(P1).hand.len() == 2, "both returned");
}

#[test]
fn each_other_player_copies_the_spell_and_chooses_new_targets() {
    // Rules 707.10 / 707.10c: Hive Mind gives the caster's opponent a copy
    // they control, which they aim at the caster.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P1, &[HIVE_MIND])
        .hand(P0, &[LAVA_SPIKE])
        .build();
    let s = cast(
        &s,
        P0,
        &LAVA_SPIKE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P1, vec![Target::Player(P0)]);
    assert_eq!(s.stack.last().unwrap().controller, P1);
    let s = resolve_top(&s);
    let s = resolve_top(&s);

    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P1).life, 17);
}

/// Rules 707.12 / 608.2g: "exile target instant or sorcery card from your
/// graveyard and target instant or sorcery card from an opponent's
/// graveyard. Copy those cards. Cast the copies if able without paying
/// their mana costs" (Spelltwine): each copy must be cast, one at a time,
/// in the order the controller chooses.
#[test]
fn cast_copies_if_able() {
    let spell_card =
        || ObjectFilter::card_in_graveyard().any_type(&[CardType::Instant, CardType::Sorcery]);
    let twine = CardDefinition::sorcery(OracleId::new("test-twine"), "Test Twine", "{0}").spell(
        vec![
            TargetSpec::object(spell_card().you_own()),
            TargetSpec::object(spell_card().owned_by(ControllerFilter::Opponent)),
        ],
        Effect::seq(vec![
            Effect::exile(Objects::EachTarget).named("exiled"),
            Effect::CastCopiesIfAble {
                what: Objects::named("exiled"),
                free: true,
            },
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, twine)
        .graveyard(P0, &[LIGHTNING_BOLT])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .build();
    let mine = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let theirs = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let card = s.find_in_hand_named(P0, "Test Twine").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(mine), Target::Object(theirs)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    // Which copy first.
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the choice of copy, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2);
    let first = candidates[0];
    let s = choose(&s, P0, vec![first]);
    // It must be cast: declining isn't an option while it can be.
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 0
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = cast_from(&s, P0, first, vec![Target::Player(P1)], free()).unwrap();
    let second = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => *card,
        other => panic!("expected the second copy, got {other:?}"),
    };
    let s = cast_from(&s, P0, second, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(s.exile.len(), 2, "the two originals");
}

/// A creature that copies each spell targeting only another creature, "the
/// copy targets [this creature]".
fn thief() -> CardDefinition {
    CardDefinition::creature(OracleId::new("test-thief"), "Test Thief", "{0}", &["Faerie"], 2, 1)
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::Any,
                    ObjectFilter::spell().targets_only(ObjectFilter::creature().other()),
                ),
                vec![],
                Effect::copy_spell_targeting(Objects::Triggering, Objects::This),
            )
            .with_text("Whenever a player casts a spell that targets only a single creature other than this creature, copy that spell. The copy targets this creature."),
        )
}

/// Rule 707.10e: "the copy targets [this]": the copy's target is that
/// creature with no new targets chosen; when it isn't a legal target for
/// the copy, no copy is created.
#[test]
fn a_copy_whose_target_is_set() {
    let big_only = CardDefinition::instant(OracleId::new("test-big-shock"), "Big Shock", "{0}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
            Effect::damage(2, 0),
        );
    let s = Scenario::new()
        .permanent(P0, thief())
        .hand(P0, &[SHOCK])
        .card_in_hand(P0, big_only)
        .battlefield(P1, &[HILL_GIANT, CRAW_WURM])
        .mana(P0, ManaType::Red, 1)
        .build();
    let thief = s.find_on_battlefield_named(P0, "Test Thief").unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s1 = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s1 = resolve_top(&s1);
    assert!(s1.pending.is_none(), "no new targets are chosen");
    assert_eq!(s1.stack.len(), 2, "the copy above the original");
    assert_eq!(s1.stack[1].targets, vec![Target::Object(thief)]);
    assert_eq!(s1.stack[0].targets, vec![Target::Object(giant)]);

    // A 2/1 isn't a legal target for "creature with power 4 or greater".
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    let card = s.find_in_hand_named(P0, "Big Shock").unwrap();
    let s2 = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(wurm)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s2.stack.len(), 1, "no copy");
    assert_eq!(s2.stack[0].targets, vec![Target::Object(wurm)]);
}

/// Rule 707.10e: with several instances of "target" all choosing one
/// creature, every target of the copy becomes the named creature.
#[test]
fn a_copy_whose_target_is_set_changes_every_target() {
    let twice = CardDefinition::instant(OracleId::new("test-twin-jolt"), "Twin Jolt", "{0}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature()),
            TargetSpec::object(ObjectFilter::creature()).separate_word(),
        ],
        Effect::seq(vec![Effect::damage(1, 0), Effect::damage(1, 1)]),
    );
    let s = Scenario::new()
        .permanent(P0, thief())
        .card_in_hand(P0, twice)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let thief = s.find_on_battlefield_named(P0, "Test Thief").unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s.find_in_hand_named(P0, "Twin Jolt").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(giant), Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.stack.len(), 2, "the copy above the original");
    assert_eq!(
        s.stack[1].targets,
        vec![Target::Object(thief), Target::Object(thief)]
    );
}

/// Rule 707.10: a copy whose text says nothing about targets keeps the
/// original's; its controller isn't asked for new ones (707.10c applies
/// only when the text says so).
#[test]
fn a_copy_keeps_the_originals_targets_unless_the_text_says_otherwise() {
    let echo = CardDefinition::instant(OracleId::new("test-echo"), "Test Echo", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::copy_spell_same_targets(0),
    );
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .card_in_hand(P0, echo)
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let shock = s.stack[0].source_object();
    let card = s.find_in_hand_named(P0, "Test Echo").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(shock)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.pending.is_none(), "no new targets are offered");
    assert_eq!(s.stack.len(), 2);
    assert_eq!(s.stack[1].targets, vec![Target::Object(giant)]);
}

// ----- Copying a spell is an event (707.10, 207.2c magecraft) -------------------------

/// "Whenever [who] cast(s) or copies an instant or sorcery spell, you gain
/// 1 life" (magecraft, 207.2c).
fn spell_watcher(who: Who) -> CardDefinition {
    CardDefinition::enchantment(
        OracleId::new("test-spell-watcher"),
        "Test Spell Watcher",
        "{0}",
    )
    .with_ability(Ability::triggered(
        Trigger::casts_or_copies(
            who,
            ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
        ),
        vec![],
        Effect::gain_life(1),
    ))
}

/// Rules 707.10 / 603.2: copying a spell isn't casting it, but "whenever you
/// cast or copy" triggers on both: once for Lava Spike, once for Fork, once
/// for Fork's copy.
#[test]
fn casting_or_copying_a_spell_triggers_cast_or_copy_abilities() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .permanent(P0, spell_watcher(Who::You))
        .hand(P0, &[LAVA_SPIKE, FORK])
        .build();
    let s = cast(
        &s,
        P0,
        &LAVA_SPIKE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s); // the cast trigger
    assert_eq!(s.player(P0).life, 21);
    let spike = s.stack[0].source_object();
    let s = cast(
        &s,
        P0,
        &FORK,
        vec![Target::Object(spike)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s); // the cast trigger
    assert_eq!(s.player(P0).life, 22);
    let s = resolve_top(&s); // Fork: copy Lava Spike
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let copy = s
        .stack
        .iter()
        .find(|e| s.object(e.source_object()).is_some_and(|o| o.is_copy))
        .map(|e| e.source_object())
        .expect("the copy is on the stack");
    let trigger = s.stack.last().unwrap();
    assert!(trigger.triggered, "the copy trigger is on top");
    assert_eq!(
        trigger.roles.object,
        Some(Target::Object(copy)),
        "it's about the copy"
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rule 707.10: "an opponent casts or copies" sees a copy its controller
/// made.
#[test]
fn copying_triggers_for_the_copys_controller() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P1, &[HIVE_MIND])
        .permanent(P0, spell_watcher(Who::Opponent))
        .hand(P0, &[LAVA_SPIKE])
        .build();
    let s = cast(
        &s,
        P0,
        &LAVA_SPIKE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // Only Hive Mind's trigger: P0 casting isn't an opponent's cast.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let s = choose_targets(&s, P1, vec![Target::Player(P0)]);
    let top = s.stack.last().unwrap();
    assert!(top.triggered, "P1's copy triggers P0's watcher");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

/// Rule 707.10: "copy each of those spells twice" (`Effect::copy_spells`
/// over `Objects::CastThisWay`): every spell cast this way is copied twice,
/// each copy's new targets offered in turn; and rules 614.1a / 400.7h: a
/// spell cast this way is exiled instead of going to the graveyard.
#[test]
fn each_spell_cast_this_way_is_copied_twice() {
    let finale = CardDefinition::sorcery(OracleId::new("test-finale"), "Test Finale", "{0}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Instant),
            ),
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Sorcery),
            ),
        ],
        Effect::seq(vec![
            Effect::cast_any_number(Objects::EachTarget, true).exiled_instead_of_graveyard(),
            Effect::copy_spells(Objects::CastThisWay).times(2),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, finale)
        .graveyard(P0, &[LIGHTNING_BOLT, LAVA_SPIKE])
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let spike = s.find_in_graveyard(P0, &LAVA_SPIKE).unwrap();
    let card = s.find_in_hand_named(P0, "Test Finale").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bolt), Target::Object(spike)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let spike = s.find_in_graveyard(P0, &LAVA_SPIKE).unwrap();
    let mut s = cast_from(&s, P0, spike, vec![Target::Player(P1)], free()).unwrap();
    // Four copies, each offered new targets: keep them.
    let mut copies = 0;
    while let Some(Decision::EffectChoice {
        choice: EffectChoice::NewTargets { current, .. },
        ..
    }) = &s.pending
    {
        let current = current.clone();
        s = choose_targets(&s, P0, current);
        copies += 1;
    }
    assert_eq!(copies, 4);
    assert_eq!(s.stack.len(), 6, "two spells and four copies");
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P1).life, 20 - 3 * 3 - 3 * 3);
    assert!(
        s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none(),
        "exiled instead"
    );
    assert!(
        s.find_in_graveyard(P0, &LAVA_SPIKE).is_none(),
        "exiled instead"
    );
    assert_eq!(s.exile.len(), 2);
}

/// Rules 707.12 / 601.2f / 118.7a: "copy that card and you may cast the
/// copy. That copy costs {2} less to cast": Divination's copy costs {U}.
#[test]
fn a_copy_cast_during_resolution_may_cost_less() {
    let echo = CardDefinition::sorcery(OracleId::new("test-echo"), "Test Echo", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_hand())],
        Effect::cast_copy_of(Objects::Target(0), false).costing_less(2),
    );
    let s = Scenario::new()
        .card_in_hand(P0, echo)
        .mana(P0, ManaType::Blue, 1)
        .hand(P0, &[DIVINATION])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let divination = s.find_in_hand(P0, &DIVINATION).unwrap();
    let card = s.find_in_hand_named(P0, "Test Echo").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(divination)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = &s.pending
    else {
        panic!("cast the copy: {:?}", s.pending);
    };
    let copy = *copy;
    let cast = cast_from(&s, P0, copy, vec![], Payment::from_pool()).expect("{U} pays it");
    let s = resolve_top(&cast);
    assert_eq!(s.player(P0).hand.len(), 3, "Divination's copy drew two");
}

// ----- X on a copy (107.3m, 707.2, 707.10) -----------------------------------

/// "{X}{R}. This enchantment enters with X fire counters on it."
fn x_enchantment() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-x-fire"), "Test X Fire", "{X}{R}").with_ability(
        Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::Named("fire".into()),
            count: Amount::X,
            condition: None,
        }),
    )
}

fn fire(s: &GameState) -> Vec<(bool, u32)> {
    let mut v: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Test X Fire")
        .map(|o| {
            (
                o.card.is_token,
                o.counter(&CounterKind::Named("fire".into())),
            )
        })
        .collect();
    v.sort();
    v
}

/// Rules 107.3m / 707.2: a token copy of a permanent with X in its cost
/// wasn't a spell, so its "enters with X counters" has X = 0, and copiable
/// values don't include counters: it enters with none.
#[test]
fn rule_107_3m_a_token_copy_of_a_permanent_enters_with_x_of_zero() {
    let maker = CardDefinition::artifact(OracleId::new("test-mirror"), "Test Mirror", "{3}")
        .with_ability(free_ability(
            Effect::CreateTokenCopies {
                attached_to: None,
                tapped: false,
                of: Objects::Target(0),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
            },
            vec![TargetSpec::permanent()],
        ));
    let s = Scenario::new()
        .card_in_hand(P0, x_enchantment())
        .permanent(P0, maker)
        .mana(P0, ManaType::Red, 4)
        .build();
    let card = s.find_in_hand_named(P0, "Test X Fire").unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .x(3)
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!(fire(&s), [(false, 3)]);
    let fire_id = s
        .permanents()
        .find(|o| o.card.name == "Test X Fire")
        .unwrap()
        .id;
    let mirror = s.find_on_battlefield_named(P0, "Test Mirror").unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mirror,
            0,
            vec![Target::Object(fire_id)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(fire(&s), [(false, 3), (true, 0)]);
}

/// Rules 707.10 / 107.3m / 608.3f: a copy of the spell copies the X chosen
/// for it, so the token it becomes enters with X counters too.
#[test]
fn rule_707_10_a_copy_of_an_x_spell_enters_with_the_same_x() {
    let twin = CardDefinition::instant(OracleId::new("test-twin"), "Test Twin", "{0}")
        .spell(vec![TargetSpec::spell()], Effect::copy_spell(0));
    let s = Scenario::new()
        .card_in_hand(P0, x_enchantment())
        .card_in_hand(P0, twin)
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Test X Fire").unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .x(2)
            .payment(Payment::from_pool())
            .build(),
    );
    let spell = spell_at(&s, 0);
    let twin = s.find_in_hand_named(P0, "Test Twin").unwrap();
    let mut s = cast_from(
        &s,
        P0,
        twin,
        vec![Target::Object(spell)],
        Payment::default(),
    )
    .unwrap();
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match &s.pending {
            Some(_) => option(&s, P0, 0),
            None => resolve_top(&s),
        };
    }
    assert_eq!(fire(&s), [(false, 2), (true, 2)]);
}

/// "Counter target spell with mana value N."
fn dispel(value: u32) -> CardDefinition {
    CardDefinition::instant(
        OracleId::new(format!("test-dispel-{value}")),
        &format!("Dispel {value}"),
        "{0}",
    )
    .spell(
        vec![TargetSpec::object(ObjectFilter::spell().mana_value(value))],
        Effect::counter(0),
    )
}

/// Rules 107.3i / 202.3e / 107.3m: "double the value of X" of a permanent
/// spell on the stack: its mana value and what it enters with are of the
/// doubled X, for the mana paid for the X chosen. A second doubling doubles
/// that.
#[test]
fn rule_107_3_doubling_the_value_of_a_spells_x() {
    let doubler = CardDefinition::enchantment(OracleId::new("test-doubler"), "Doubler", "{0}")
        .with_ability(Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().x_in_mana_cost()),
            vec![],
            Effect::DoubleX(Objects::Triggering),
        ));
    for doublers in [1, 2] {
        let mut board = Scenario::new()
            .card_in_hand(P0, x_enchantment())
            .card_in_hand(P0, dispel(5))
            .card_in_hand(P0, dispel(9))
            .mana(P0, ManaType::Red, 3);
        for _ in 0..doublers {
            board = board.permanent(P0, doubler.clone());
        }
        let s = board.build();
        let card = s.find_in_hand_named(P0, "Test X Fire").unwrap();
        let s = act(
            &s,
            GameAction::cast(P0, card)
                .x(2)
                .payment(Payment::from_pool())
                .build(),
        );
        let spell = spell_at(&s, 0);
        let mut s = s;
        for _ in 0..doublers {
            s = resolve_top(&s);
        }
        let x = 2 << doublers;
        // {X}{R}: its mana value is that X and 1.
        for value in [5, 9] {
            let id = s
                .find_in_hand_named(P0, &format!("Dispel {value}"))
                .unwrap();
            let target = vec![Target::Object(spell)];
            let hit = cast_from(&s, P0, id, target, Payment::default());
            assert_eq!(hit.is_ok(), value == x + 1);
        }
        let s = resolve_top(&s);
        assert_eq!(fire(&s), [(false, x)]);
    }
}

/// Rules 602.1a / 107.3: "whenever you activate an ability, if its
/// activation cost contains {X}": the mana symbol, whatever X is (0 too),
/// and not another cost that X is part of.
#[test]
fn rule_602_1a_an_activation_cost_that_contains_the_x_symbol() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::You)
                    .with(EventPredicate::XInCost),
            ),
            vec![],
            Effect::CopyAbility {
                target: Objects::TriggeringOther,
            },
        ));
    let gadget = CardDefinition::artifact(OracleId::new("test-gadget"), "Gadget", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{X}").unwrap())],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        ))
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{2}").unwrap())],
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .permanent(P0, watcher)
        .permanent(P0, gadget)
        .mana(P0, ManaType::Red, 2)
        .build();
    let id = s.find_on_battlefield_named(P0, "Gadget").unwrap();
    for (x, gained) in [(2, 4), (0, 0)] {
        let s = act(
            &s,
            GameAction::activate(P0, id, 0)
                .x(x)
                .payment(Payment::from_pool())
                .build(),
        );
        assert_eq!(s.stack.len(), 2, "copied with X = {x}");
        let s = resolve_top(&resolve_top(&resolve_top(&s)));
        assert_eq!(s.player(P0).life, 20 + gained);
    }
    let s = activate(&s, P0, id, 1, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1, "no X in that cost");
}

/// Rules 707.9e / 614.1c / 107.3m: "you may have this creature enter as a
/// copy of any creature on the battlefield, except it enters with X
/// additional +1/+1 counters on it": X is the value chosen for the spell
/// it was; entering as nothing, it has no such counters.
#[test]
fn rule_707_9e_a_copy_enters_with_x_additional_counters() {
    let ego = CardDefinition::creature(
        OracleId::new("test-ego"),
        "Ego",
        "{X}{2}{G}{U}",
        &["Shapeshifter"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions::default().entering_with(CounterKind::PlusOnePlusOne, Amount::X),
        then: None,
    }));
    let s = Scenario::new()
        .card_in_hand(P0, ego)
        .battlefield(P1, &[SIEGE_WURM])
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Ego").unwrap();
    let cast = apply(
        &s,
        GameAction::cast(P0, card)
            .x(3)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    );
    let _ = cast.as_ref().expect("Ego cast with X = 3");
    let s = resolve_top(&cast.unwrap());
    assert!(matches!(s.pending, Some(Decision::EnterAsCopy { .. })));
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let copied = choose(&s, P0, vec![wurm]);
    let copy = copied.find_on_battlefield(P0, &SIEGE_WURM).unwrap();
    assert_eq!(
        copied
            .object(copy)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        3
    );
}

/// Chain Lightning's words: "3 damage to any target. Then that player or
/// that permanent's controller may pay {R}{R}. If the player does, they may
/// copy this spell and may choose a new target for that copy."
fn chain() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-chain"), "Test Chain", "{0}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(3, 0),
            Effect::may_pay_to_copy_this_spell(
                PlayerRef::TargetOrItsController(0),
                ResolutionCost::Mana {
                    mana: ManaCost::parse("{R}{R}").unwrap(),
                    life: 0,
                },
            ),
        ]),
    )
}

/// Rules 707.10 / 707.10c / 118.12: the player the spell affected pays and
/// puts a copy of it on the stack as it resolves, which they control; the
/// copy can be copied again, by whoever it affects, and nothing was cast.
#[test]
fn the_affected_player_may_copy_the_resolving_spell() {
    let s = Scenario::new()
        .card_in_hand(P0, chain())
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Red, 4)
        .battlefield(P0, &[HILL_GIANT])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let card = s.find_in_hand_named(P0, "Test Chain").unwrap();
    let s = cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::default()).unwrap();
    let asked = resolve_top(&s);
    assert_eq!(asked.player(P1).life, 17);
    let declined = pay(&asked, P1, None);
    assert!(declined.stack.is_empty() && declined.left_stack.is_empty());
    let paid = pay(&asked, P1, Some(Payment::from_pool()));
    // They may still not copy it.
    assert!(option(&paid, P1, 0).stack.is_empty());
    let s = option(&paid, P1, 1);
    // A round trip while the choice waits.
    let s: GameState = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    let s = choose_targets(&s, P1, vec![Target::Object(giant)]);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.stack[0].controller, P1);
    assert!(s.find_in_graveyard_named(P0, "Test Chain").is_some());
    // The giant is dealt 3 damage; its controller, P0, may go on.
    let s = pay(&resolve_top(&s), P0, Some(Payment::from_pool()));
    let s = choose_targets(&option(&s, P0, 1), P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 14);
    let s = pay(&s, P1, None);
    assert!(s.stack.is_empty() && s.left_stack.is_empty());
    let casts = s.history.this_turn.iter();
    let casts = casts.filter(|e| format!("{e:?}").contains("SpellCast {"));
    assert_eq!(casts.count(), 1, "a copy isn't cast");
}

/// Rules 702.50a-b: once an epic spell has resolved its controller can't
/// cast spells, and each of their upkeeps puts on the stack a copy of it as
/// it last existed (its X included), without its epic ability and with new
/// targets if they like; the copy leaves nothing behind.
#[test]
fn epic_copies_the_spell_every_upkeep() {
    let flames = CardDefinition::sorcery(OracleId::new("test-epic"), "Test Epic", "{X}")
        .spell(
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        )
        .with_keywords(&[Keyword::Epic]);
    let s = Scenario::new()
        .card_in_hand(P0, flames)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[MOUNTAIN])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let card = s.find_in_hand_named(P0, "Test Epic").unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Player(P1)])
            .x(2)
            .payment(Payment::from_pool())
            .build(),
    );
    let mut s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let bolt = |s: &GameState, payment| {
        try_cast(s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)], payment)
    };
    assert!(bolt(&s, Payment::tap(&[mountain])).is_err());
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    for (turn, target) in [(3, Target::Player(P1)), (5, Target::Object(giant))] {
        s = advance_until(&s, |s| s.turn.number == turn && !s.stack.is_empty());
        assert_eq!(s.turn.step, Step::Upkeep);
        s = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        s = choose_targets(&resolve_top(&s), P0, vec![target]);
        let copy = s.stack[0].source_object();
        assert!(
            !s.object(copy)
                .unwrap()
                .card
                .has_printed_keyword(Keyword::Epic)
        );
        s = resolve_top(&s);
        assert!(s.stack.is_empty());
        assert_eq!(s.delayed_triggers.len(), 1, "one epic ability");
    }
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

/// Rules 702.50a / 707.10: a copy of an epic spell has epic too, for
/// whoever controls it, though it ceased to exist once it resolved; the
/// original spell's card leaving the graveyard changes nothing either.
#[test]
fn a_copy_of_an_epic_spell_is_epic() {
    let epic = CardDefinition::sorcery(OracleId::new("test-epic"), "Test Epic", "{0}")
        .spell(vec![], Effect::gain_life(1))
        .with_keywords(&[Keyword::Epic]);
    let twin = CardDefinition::instant(OracleId::new("test-twin"), "Test Twin", "{0}")
        .spell(vec![TargetSpec::spell()], Effect::copy_spell(0));
    let crypt = CardDefinition::artifact(OracleId::new("test-crypt"), "Test Crypt", "{0}")
        .with_ability(Ability::activated(
            vec![],
            vec![],
            Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard())),
        ));
    let s = Scenario::new()
        .card_in_hand(P0, epic)
        .card_in_hand(P1, twin)
        .permanent(P0, crypt)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let cast = |s: &GameState, p, name: &str, targets| {
        let card = s.find_in_hand_named(p, name).unwrap();
        cast_from(s, p, card, targets, Payment::default())
    };
    let s = act(
        &cast(&s, P0, "Test Epic", vec![]).unwrap(),
        GameAction::pass(P0),
    );
    let spell = Target::Object(s.stack[0].source_object());
    let s = resolve_top(&cast(&s, P1, "Test Twin", vec![spell]).unwrap());
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 21));
    let crypt = s.find_on_battlefield_named(P0, "Test Crypt").unwrap();
    let s = resolve_top(&activate(&s, P0, crypt, 0, vec![], Payment::default()).unwrap());
    assert!(s.player(P0).graveyard.is_empty());
    let s = advance_until(&s, |s| s.turn.number == 2 && !s.stack.is_empty());
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 22));
    let s = advance_until(&s, |s| s.turn.number == 5 && !s.stack.is_empty());
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 23));
}

// ----- The value of X of a spell or ability on the stack changed (107.3) ------------------

/// "Whenever you cast a permanent spell with {X} in its mana cost or activate
/// an ability with {X} in its activation cost that isn't a mana ability, you
/// may have the value of X become 5."
fn x_changer() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-x-changer"), "Test Changer", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::you_cast(ObjectFilter::spell().x_in_mana_cost()),
                    Trigger::On(
                        EventFilter::new(EventKind::AbilityActivated)
                            .by(Who::You)
                            .with(EventPredicate::XInCost),
                    ),
                ]),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::SetXOf {
                            of: Objects::Triggering,
                            value: Amount::Fixed(5),
                        },
                        Effect::SetXOf {
                            of: Objects::TriggeringOther,
                            value: Amount::Fixed(5),
                        },
                    ])),
                },
            )
            .with_text("You may have the value of X become 5."),
        )
}

/// "{X}: You gain X life." and "{1}: You gain 1 life."
fn x_font() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-font"), "Test Font", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{X}").unwrap())],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        ))
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
            vec![],
            Effect::gain_life(1),
        ))
}

/// Rules 107.3 / 107.3i / 107.3m: the X of a permanent spell becomes 5: its
/// mana value on the stack, and the counters it enters with.
#[test]
fn the_x_of_a_spell_on_the_stack_is_changed() {
    let hydra = CardDefinition::creature(
        OracleId::new("test-hydra"),
        "Test Hydra",
        "{X}{G}",
        &["Hydra"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }));
    let s = Scenario::new()
        .permanent(P0, x_changer())
        .card_in_hand(P0, hydra)
        .mana(P0, ManaType::Green, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Test Hydra").unwrap();
    let cast = GameAction::cast(P0, card)
        .x(2)
        .payment(Payment::from_pool())
        .build();
    let asked = resolve_top(&act(&s, cast));
    let entered = |answer| {
        let s = option(&asked, P0, answer);
        let s = resolve_top(&s);
        let hydra = s.find_on_battlefield_named(P0, "Test Hydra").unwrap();
        s.power(hydra)
    };
    assert_eq!((entered(1), entered(0)), (Some(5), Some(2)));
}

/// Rules 602.1a / 107.3: so is the X of an ability activated with {X} in its
/// cost; one without doesn't trigger it.
#[test]
fn the_x_of_an_activated_ability_on_the_stack_is_changed() {
    let s = Scenario::new()
        .permanent(P0, x_changer())
        .permanent(P0, x_font())
        .mana(P0, ManaType::Green, 2)
        .build();
    let font = s.find_on_battlefield_named(P0, "Test Font").unwrap();
    let paying = |index| {
        GameAction::activate(P0, font, index)
            .x(2 * u32::from(index == 0))
            .payment(Payment::from_pool())
            .build()
    };
    let plain = act(&s, paying(1));
    assert_eq!(plain.stack.len(), 1, "no {{X}}");
    let s = act(&s, paying(0));
    assert_eq!(s.stack.len(), 2);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(resolve_top(&s).player(P0).life, 25);
}

/// Rules 305.1 / 608.2g: "you may play one of those cards": a land played
/// or a spell cast, one in all.
#[test]
fn a_land_played_during_a_resolution_counts_among_up_to_n() {
    let play = |max: u32| {
        CardDefinition::sorcery(OracleId::new("test-play"), "Play", "{0}").spell(
            vec![],
            Effect::cast_any_number(Objects::Matching(ObjectFilter::card_in_exile()), true)
                .playing_lands()
                .cast_up_to(max),
        )
    };
    let offered = |max: u32| {
        let s = Scenario::new()
            .card_in_hand(P0, play(max))
            .exile(P0, &[SHOCK, FOREST])
            .build();
        let card = s.find_in_hand_named(P0, "Play").unwrap();
        resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap())
    };
    for max in [1, 2] {
        let s = offered(max);
        let (shock, forest) = (exiled(&s, &SHOCK), exiled(&s, &FOREST));
        let land = act(&s, GameAction::play_land(P0, forest).build());
        assert_eq!(land.pending.is_none(), max == 1, "a land, of {max}");
        let to = vec![Target::Player(P1)];
        assert_eq!(
            cast_from(&land, P0, shock, to.clone(), free()).is_ok(),
            max == 2
        );
        let spell = cast_from(&s, P0, shock, to, free()).unwrap();
        assert_eq!(spell.pending.is_none(), max == 1, "a spell, of {max}");
    }
}

/// "Whenever one or more cards leave your graveyard, you may have this
/// creature become a copy of an artifact or creature card from among those
/// cards until end of turn", and what makes cards leave.
fn recaller() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    let fitting = any().card_it_is(any().any_type(&[CardType::Artifact, CardType::Creature]));
    let yours = || ObjectFilter::card_in_graveyard().you_own();
    CardDefinition::creature(
        OracleId::new("test-recaller"),
        "Test Recaller",
        "{2}",
        &["Spirit"],
        2,
        2,
    )
    .with_ability(Ability::triggered(
        Trigger::OneOrMore(
            EventFilter::new(EventKind::ZoneChange)
                .from(FilterZone::Graveyard)
                .object(any().you_own().token(false)),
        ),
        vec![],
        Effect::seq(vec![
            Effect::ForEachObject {
                what: Objects::named("them"),
                effect: Box::new(Effect::when(
                    Condition::Matches {
                        what: Objects::Affected,
                        filter: fitting,
                    },
                    Effect::ChooseOneOf(Objects::Affected).joining("found"),
                )),
            },
            Effect::ChooseOneOf(Objects::named("found")).named("chosen"),
            Effect::BecomeCopy {
                what: Objects::This,
                of: Objects::named("chosen"),
                except: CopyExceptions {
                    of_card: true,
                    ..Default::default()
                },
                keep_this_ability: false,
                until_end_of_turn: true,
            },
        ]),
    )
    .with_text("Whenever one or more cards leave your graveyard, this creature becomes a copy of an artifact or creature card from among them until end of turn."))
    .with_ability(free_ability(
        Effect::put_onto_battlefield(Objects::Target(0)),
        vec![TargetSpec::object(yours())],
    ))
    .with_ability(free_ability(
        Effect::PutIntoLibrary {
            what: Objects::Matching(yours()),
            position: LibraryPosition::Shuffled,
        },
        vec![],
    ))
    .with_ability(free_ability(
        Effect::put_onto_battlefield_transformed(Objects::Target(0), PlayerRef::Controller, None),
        vec![TargetSpec::object(yours())],
    ))
}

/// The Recaller after its ability `index` (its target a card named `card`)
/// resolved, its trigger on the stack.
fn recalling(s: &GameState, index: usize, card: Option<&str>) -> (GameState, ObjectId) {
    let recaller = s.find_on_battlefield_named(P0, "Test Recaller").unwrap();
    let targets = card.map(|name| {
        let graveyard = &s.player(P0).graveyard;
        let found = graveyard.iter().find(|id| face_name(s, **id) == name);
        Target::Object(*found.unwrap())
    });
    let s = activate(
        s,
        P0,
        recaller,
        index,
        targets.into_iter().collect(),
        Payment::default(),
    );
    (resolve_top(&s.unwrap()), recaller)
}

/// Rules 707.2 / 400.7: "a copy of [that card]" copies the card, not what
/// the permanent it has become is a copy of.
#[test]
fn a_copy_of_a_card_that_entered_as_a_copy() {
    let s = Scenario::new()
        .permanent(P0, recaller())
        .counters(
            P0,
            &OracleId::new("test-recaller"),
            CounterKind::PlusOnePlusOne,
            1,
        )
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[CLONE])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let (s, recaller) = recalling(&s, 1, Some("Clone"));
    let s = resolve_top(&choose(&s, P0, vec![bear]));
    assert_eq!(face_name(&s, recaller), "Clone");
    assert_eq!(pt(&s, recaller), (1, 1), "a printed 0/0 and a counter");
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(face_name(&s, recaller), "Clone");
}

/// Rules 712.8a / 400.7: a double-faced card is its front face, though it
/// was put onto the battlefield transformed; its types are the front's too.
#[test]
fn a_copy_of_a_card_that_entered_transformed() {
    let id = OracleId::new("test-seed");
    let back = CardDefinition::creature(id.clone(), "Test Bloom", "", &["Plant"], 5, 5)
        .with_color_indicator(&[Color::Green]);
    let seed = |front: CardDefinition| {
        Scenario::new()
            .permanent(P0, recaller())
            .card_in_graveyard(P0, front.with_back_face(back.clone()))
            .build()
    };
    let relic = CardDefinition::artifact(id.clone(), "Test Seed", "{1}");
    let (s, recaller) = recalling(&seed(relic), 3, Some("Test Seed"));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Test Bloom").is_some());
    let copy = s.characteristics(recaller).unwrap();
    assert_eq!(copy.name, "Test Seed");
    assert_eq!(copy.types, vec![CardType::Artifact]);

    let charm = CardDefinition::enchantment(id, "Test Seed", "{1}");
    let (s, recaller) = recalling(&seed(charm), 3, Some("Test Seed"));
    let s = resolve_top(&s);
    assert_eq!(
        face_name(&s, recaller),
        "Test Recaller",
        "an enchantment card, though it's a creature now"
    );
}

/// Rule 608.2h: cards that were shuffled into a library are still "those
/// cards", offered as they were, not as the unknown cards they are now; so
/// is one that has left the battlefield since.
#[test]
fn a_copy_of_a_card_that_is_hidden_or_gone() {
    let s = Scenario::new()
        .permanent(P0, recaller())
        .graveyard(P0, &[BEAR_CUB, LIGHTNING_BOLT, SOL_RING])
        .library(P0, &[ORNITHOPTER, BEAR_CUB, FOREST])
        .build();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let (s, recaller) = recalling(&s, 2, None);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(*candidates, vec![bear, ring], "the cards that left");
    assert_state_readable("one of the shuffled cards", &s);
    let s = choose(&s, P0, vec![ring]);
    assert_eq!(face_name(&s, recaller), "Sol Ring");

    let s = Scenario::new()
        .permanent(P0, self::recaller())
        .graveyard(P0, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let (s, recaller) = recalling(&s, 1, Some("Bear Cub"));
    let bear = Target::Object(s.find_on_battlefield(P0, &BEAR_CUB).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![bear],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let s = resolve_top(&s);
    assert_eq!(face_name(&s, recaller), "Bear Cub");
}

/// Rules 707.10 / 608.2h: "whenever you copy a spell, up to one target
/// opponent may also copy that spell": the spell that was copied, also once
/// it has left the stack.
#[test]
fn whoever_copies_a_spell_lets_an_opponent_copy_it_too() {
    let artist = CardDefinition::enchantment(OracleId::new("test-artist"), "Artist", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::SpellCopied).by(Who::You)),
            vec![TargetSpec::opponent().optional()],
            Effect::ChosenBy {
                chooser: PlayerRef::Target(0),
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::CopySpellBy {
                        spell: Objects::TriggeringOther,
                        copier: PlayerRef::Target(0),
                    }),
                }),
            },
        ));
    let gain = CardDefinition::instant(OracleId::new("test-gain"), "Gain", "{0}")
        .spell(vec![], Effect::gain_life(1));
    let copier = CardDefinition::instant(OracleId::new("test-copier"), "Copier", "{0}").spell(
        vec![TargetSpec::spell()],
        Effect::copy_spells(Objects::Target(0)),
    );
    let s = Scenario::new()
        .permanent(P0, artist)
        .card_in_hand(P0, gain)
        .card_in_hand(P0, copier)
        .build();
    let from_hand = |s: &GameState, name: &str, targets| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        cast_from(s, P0, card, targets, Payment::default()).unwrap()
    };
    let s = from_hand(&s, "Gain", vec![]);
    let gain = vec![Target::Object(spell_at(&s, 0))];
    let s = resolve_top(&from_hand(&s, "Copier", gain));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let lives = |s: &GameState| (s.player(P0).life, s.player(P1).life);
    assert_eq!(lives(&resolve_stack(&option(&s, P1, 0))), (22, 20));
    assert_eq!(lives(&resolve_stack(&option(&s, P1, 1))), (22, 21));
}

/// Rules 707.9b / 608.2h / 205.1a: a token copy "except its power is equal
/// to [an amount] ... and it's an Eldrazi creature": the amounts are
/// computed as the copy is made, and the card types it no longer has take
/// their subtypes along (an Equipment creature becomes only an Eldrazi).
#[test]
fn a_copy_except_its_power_and_toughness_are_amounts() {
    let total = |what| Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature().opponent_controls()),
        what,
    };
    let anomaly = CardDefinition::sorcery(OracleId::new("test-anomaly"), "Anomaly", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::CreateTokenCopies {
            of: Objects::Target(0),
            count: Amount::Fixed(1),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            except: CopyExceptions {
                power_toughness_amounts: Some(Box::new((
                    total(Aggregate::TotalPower),
                    total(Aggregate::TotalToughness),
                ))),
                set_types: Some(vec![CardType::Creature]),
                set_subtypes: Some(vec!["Eldrazi".into()]),
                set_colors: Some(vec![]),
                ..Default::default()
            },
            tapped: false,
            attached_to: None,
        },
    );
    let blade = CardDefinition::creature(
        OracleId::new("test-living-blade"),
        "Living Blade",
        "{3}",
        &["Equipment", "Golem"],
        3,
        4,
    )
    .also_type(CardType::Artifact);
    let s = Scenario::new()
        .card_in_hand(P0, anomaly)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .permanent(P1, blade)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let blade = s.find_on_battlefield_named(P1, "Living Blade").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Anomaly").unwrap();
    let on = vec![Target::Object(blade)];
    let s = resolve_top(&cast_from(&s, P0, card, on, Payment::default()).unwrap());
    let token = s.find_on_battlefield_named(P0, "Living Blade").unwrap();
    let c = s.characteristics(token).unwrap();
    assert_eq!(c.types, vec![CardType::Creature]);
    assert_eq!(c.subtypes, vec!["Eldrazi".to_string()]);
    assert_eq!((s.power(token), s.toughness(token)), (Some(5), Some(6)));
    // Computed once: it stays as the others change.
    let bolt = vec![Target::Object(bear)];
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, bolt, Payment::from_pool()));
    assert_eq!((s.power(token), s.toughness(token)), (Some(5), Some(6)));
}

/// Rules 707.9a / 603.12: "you may [do something]. When you do, this
/// becomes a copy of target creature, except it has this ability": "this
/// ability" is the whole printed one, not the reflexive one it created.
#[test]
fn a_reflexive_triggers_copy_keeps_the_ability_that_created_it() {
    let shifter = CardDefinition::creature(
        OracleId::new("test-shifter"),
        "Shifter",
        "{1}",
        &["Shapeshifter"],
        1,
        3,
    )
    .with_ability(Ability::activated(
        vec![],
        vec![],
        Effect::seq(vec![
            Effect::gain_life(1),
            Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::creature().other()],
                effect: Box::new(Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Target(0),
                    except: CopyExceptions::default(),
                    keep_this_ability: true,
                    until_end_of_turn: false,
                }),
            },
        ]),
    ));
    let s = Scenario::new()
        .permanent(P0, shifter)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let shifter = s.find_on_battlefield_named(P0, "Shifter").unwrap();
    let mut s = s;
    // Each time the same ability is there again.
    for (player, card, power) in [(P0, BEAR_CUB, 2), (P1, HILL_GIANT, 3)] {
        let of = s.permanents_controlled_by(player);
        let of = of
            .into_iter()
            .find(|id| {
                *id != shifter && s.object(*id).unwrap().card.oracle_id == card.clone().into()
            })
            .unwrap();
        s = resolve_top(&activate(&s, P0, shifter, 0, vec![], Payment::default()).unwrap());
        s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(of)]));
        assert_eq!(s.power(shifter), Some(power));
        assert_eq!(s.ability_list(shifter).len(), 1);
    }
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 205.1a / 707.9b: "a copy of ..., except it's a Vehicle artifact
/// and it loses all other card types": the subtypes of the types it lost
/// aren't copied, so it doesn't get them back when it later becomes a
/// creature; the subtypes of a type it keeps are.
#[test]
fn rule_205_1a_a_copy_that_loses_card_types_loses_their_subtypes() {
    let mech = |set_subtypes: Option<Vec<String>>| {
        CardDefinition::artifact(OracleId::new("test-mech"), "Test Mech", "{0}").with_ability(
            free_ability(
                Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Target(0),
                    except: CopyExceptions {
                        set_types: Some(vec![CardType::Artifact]),
                        set_subtypes,
                        add_abilities: vec![Ability::crew(1)],
                        ..Default::default()
                    },
                    keep_this_ability: false,
                    until_end_of_turn: false,
                },
                vec![TargetSpec::creature()],
            ),
        )
    };
    // A creature that's also an artifact with an artifact type.
    let golem = CardDefinition::creature(
        OracleId::new("test-golem"),
        "Test Golem",
        "{3}",
        &["Golem", "Equipment"],
        3,
        3,
    )
    .also_type(CardType::Artifact);
    for (set, noncreature) in [
        (Some(vec!["Vehicle".to_string()]), "Vehicle"),
        (None, "Equipment"),
    ] {
        let s = Scenario::new()
            .permanent(P0, mech(set))
            .battlefield(P0, &[GRIZZLY_BEARS])
            .permanent(P1, golem.clone())
            .build();
        let mech = s.find_on_battlefield_named(P0, "Test Mech").unwrap();
        let golem = s.find_on_battlefield_named(P1, "Test Golem").unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let copy = vec![Target::Object(golem)];
        let s = activate(&s, P0, mech, 0, copy, Payment::default()).unwrap();
        let s = resolve_top(&s);
        assert_eq!(s.characteristics(mech).unwrap().subtypes, [noncreature]);
        let crew = Payment {
            additional: vec![AdditionalCost::Tap(vec![bears])],
            ..Payment::default()
        };
        let i = ability_index(&s, mech, "Crew");
        let s = resolve_top(&activate(&s, P0, mech, i, vec![], crew).unwrap());
        assert!(s.is_creature(mech));
        assert_eq!(s.characteristics(mech).unwrap().subtypes, [noncreature]);
    }
}

/// Rule 707.9a: "it becomes a copy of ..., except it has this ability", with
/// two such abilities on the stack: the second to resolve still gives it that
/// ability, not the one now in its place on what it became.
#[test]
fn an_ability_kept_by_a_copy_is_kept_again_as_another_resolves() {
    let text = "{0}: Test Shifter becomes a copy of target creature, except it has this ability.";
    let shifter = CardDefinition::creature(
        OracleId::new("test-shifter"),
        "Test Shifter",
        "{0}",
        &["Shapeshifter"],
        1,
        1,
    )
    .with_ability(
        free_ability(
            Effect::BecomeCopy {
                what: Objects::This,
                of: Objects::Target(0),
                except: CopyExceptions::default(),
                keep_this_ability: true,
                until_end_of_turn: false,
            },
            vec![TargetSpec::creature().other()],
        )
        .with_text(text),
    );
    let healer = CardDefinition::creature(
        OracleId::new("test-healer"),
        "Test Healer",
        "{0}",
        &["Cleric"],
        1,
        1,
    )
    .with_ability(free_ability(Effect::gain_life(1), vec![]).with_text("{0}: You gain 1 life."));
    let s = Scenario::new()
        .permanent(P0, shifter)
        .permanent(P0, healer)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let named = |n| s.find_on_battlefield_named(P0, n).unwrap();
    let (shifter, healer, bear) = (
        named("Test Shifter"),
        named("Test Healer"),
        named("Bear Cub"),
    );
    let activate_at = |s: &GameState, index, target| {
        let targets = vec![Target::Object(target)];
        activate(s, P0, shifter, index, targets, Payment::default()).unwrap()
    };
    let s = activate_at(&activate_at(&s, 0, bear), 0, healer);
    let s = resolve_top(&s);
    assert_eq!(s.characteristics(shifter).unwrap().name, "Test Healer");
    let s = resolve_top(&s);
    let chars = s.characteristics(shifter).unwrap();
    assert_eq!(chars.name, "Bear Cub");
    let texts: Vec<_> = chars
        .abilities
        .iter()
        .map(|a| match a {
            Ability::Activated(a) => a.text.as_deref().unwrap(),
            _ => panic!("{a:?}"),
        })
        .collect();
    assert_eq!(texts, [text]);
    // It's an ability of its own from here on.
    let s = resolve_top(&activate_at(&s, 0, healer));
    assert_eq!(s.characteristics(shifter).unwrap().name, "Test Healer");
}

/// Rules 608.2g / 608.2n: an ability stays on the stack until it has
/// resolved, so a spell cast while its instructions are followed can target
/// it. It's gone once that spell would resolve, which then does nothing
/// (608.2b).
#[test]
fn a_spell_cast_during_a_resolution_can_target_the_resolving_ability() {
    let echo = CardDefinition::artifact(OracleId::new("test-echoer"), "Test Echoer", "{3}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::cast_copy_of(Objects::Target(0), true),
        ));
    let s = Scenario::new()
        .permanent(P0, echo)
        .graveyard(P0, &[BOLT_BEND, LIGHTNING_BOLT])
        .build();
    let echoer = s.find_on_battlefield_named(P0, "Test Echoer").unwrap();
    let bend = s.find_in_graveyard_named(P0, "Bolt Bend").unwrap();
    let s = activate(
        &s,
        P0,
        echoer,
        0,
        vec![Target::Object(bend)],
        Payment::default(),
    )
    .unwrap();
    let ability = s.stack.last().unwrap().ability_id.unwrap();
    let s = resolve_top(&s);
    let free = || Payment {
        alternative: Some(AlternativeCost::WithoutPayingManaCost),
        ..Payment::default()
    };

    let cast = cast_from(&s, P0, the_copy(&s), vec![Target::Object(ability)], free())
        .expect("the resolving ability has a single target");
    assert_eq!(cast.stack.len(), 1, "only Bolt Bend is left on the stack");
    let shown = &queries::stack_view(&cast, Some(P0))[0];
    assert!(format!("{shown:?}").contains("Test Echoer"), "{shown:?}");
    let done = resolve_top(&cast);
    assert!(done.stack.is_empty() && done.pending.is_none());

    // Nor is it there for anything cast later.
    let declined = option(&s, P0, 0);
    assert!(declined.resolving_ability.is_none());
}
