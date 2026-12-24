//! Behaviour tests for The Lost Caverns of Ixalan (LCI) blue cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// River Herald Scout: "When this creature enters, it explores." A nonland
/// card: a +1/+1 counter, and the card may stay on top.
#[test]
fn river_herald_scout_explores() {
    let s = Scenario::new()
        .hand(P0, &[RIVER_HERALD_SCOUT])
        .library(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &RIVER_HERALD_SCOUT,
        vec![],
        Payment::from_pool(),
    )));
    let s = choose(&s, P0, vec![]);
    let scout = s.find_on_battlefield(P0, &RIVER_HERALD_SCOUT).unwrap();
    assert_eq!(s.power(scout), Some(2));
    assert_eq!(s.toughness(scout), Some(3));
    assert!(
        find_in_library(&s, P0, &GRIZZLY_BEARS).is_some(),
        "kept on top"
    );
}

/// Spyglass Siren: its Map token, sacrificed, has a creature explore (and
/// Merfolk Cave-Diver sees it).
#[test]
fn spyglass_siren_makes_a_map_that_explores() {
    let s = Scenario::new()
        .battlefield(P0, &[MERFOLK_CAVE_DIVER])
        .hand(P0, &[SPYGLASS_SIREN])
        .library(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let diver = s.find_on_battlefield(P0, &MERFOLK_CAVE_DIVER).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SPYGLASS_SIREN,
        vec![],
        Payment::from_pool(),
    )));
    let map = s.find_on_battlefield_named(P0, "Map Token").expect("a Map");
    let i = ability_index(&s, map, "explores");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            map,
            i,
            vec![Target::Object(diver)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.power(diver), Some(3), "the counter");
    let s = resolve_top(&s);
    assert_eq!(s.power(diver), Some(4), "and its own trigger");
}

/// Merfolk Cave-Diver: "Whenever a creature you control explores, this
/// creature gets +1/+0 until end of turn and can't be blocked this turn."
#[test]
fn merfolk_cave_diver_grows_and_slips_past_blockers_when_a_creature_explores() {
    let s = Scenario::new()
        .battlefield(P0, &[MERFOLK_CAVE_DIVER])
        .hand(P0, &[RIVER_HERALD_SCOUT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let diver = s.find_on_battlefield(P0, &MERFOLK_CAVE_DIVER).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &RIVER_HERALD_SCOUT,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.stack.len(), 1, "the Cave-Diver's trigger");
    let s = resolve_top(&s);
    assert_eq!(s.power(diver), Some(3));
    assert!(s.cant_be_blocked(diver));
}

fn on_battlefield(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("{name} not on the battlefield"))
}

/// "{0}: You gain 1 life." on an artifact: an activated ability without
/// {T}.
fn gainer(name: &str) -> CardDefinition {
    CardDefinition::artifact(OracleId::new(format!("test-{name}")), name, "{1}").with_ability(
        Ability::activated(vec![], vec![], Effect::gain_life(1)).with_text("{0}: You gain 1 life."),
    )
}

/// Braided Net taps another nonland permanent, whose activated abilities
/// can't be activated while it stays tapped; Braided Quipu draws a card for
/// each artifact, then goes third from the top of its owner's library.
#[test]
fn braided_net_taps_and_locks_abilities_and_crafts_into_quipu() {
    let untap = CardDefinition::sorcery(OracleId::new("test-untap"), "Untap It", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::Untap(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BRAIDED_NET_BRAIDED_QUIPU])
        .counters(
            P0,
            &BRAIDED_NET_BRAIDED_QUIPU,
            CounterKind::Named("net".into()),
            3,
        )
        .permanent(P1, gainer("Gainer"))
        .card_in_hand(P0, untap)
        .build();
    let net = s
        .find_on_battlefield(P0, &BRAIDED_NET_BRAIDED_QUIPU)
        .unwrap();
    let gainer = on_battlefield(&s, P1, "Gainer");
    let index = ability_index(&s, net, "Tap another target");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            net,
            index,
            vec![Target::Object(gainer)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(gainer).unwrap().tapped);
    assert_eq!(
        s.object(net)
            .unwrap()
            .counters
            .get(&CounterKind::Named("net".into())),
        Some(&2)
    );
    let their_turn = |s: &GameState| act(s, GameAction::pass(P0));
    assert!(activate(&their_turn(&s), P1, gainer, 0, vec![], Payment::default()).is_err());
    // Untapped, it can be activated again.
    let card = s.find_in_hand_named(P0, "Untap It").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(gainer)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(activate(&their_turn(&s), P1, gainer, 0, vec![], Payment::default()).is_ok());

    let s = Scenario::new()
        .battlefield_transformed(P0, &[BRAIDED_NET_BRAIDED_QUIPU])
        .battlefield(P0, &[MIND_STONE, ORNITHOPTER])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let quipu = on_battlefield(&s, P0, "Braided Quipu");
    let index = ability_index(&s, quipu, "Draw a card for each artifact");
    let s = resolve_top(&activate(&s, P0, quipu, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3, "three artifacts");
    let third = s.player(P0).library[2];
    assert_eq!(s.object(third).unwrap().card.name, "Braided Net");
}

/// The Enigma Jewel enters tapped; crafted with four nonlands with
/// activated abilities, Locus of Enlightenment has their activated
/// abilities, each once each turn, and copies the abilities you activate.
#[test]
fn the_enigma_jewel_crafts_into_locus_of_enlightenment() {
    let s = Scenario::new()
        .hand(P0, &[THE_ENIGMA_JEWEL_LOCUS_OF_ENLIGHTENMENT])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_ENIGMA_JEWEL_LOCUS_OF_ENLIGHTENMENT,
        vec![],
        Payment::from_pool(),
    ));
    let jewel = s
        .find_on_battlefield(P0, &THE_ENIGMA_JEWEL_LOCUS_OF_ENLIGHTENMENT)
        .unwrap();
    assert!(s.object(jewel).unwrap().tapped);

    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                THE_ENIGMA_JEWEL_LOCUS_OF_ENLIGHTENMENT,
                MIND_STONE,
                PALLADIUM_MYR,
            ],
        )
        .battlefield(P0, &[ORNITHOPTER])
        .card_in_graveyard(P0, gainer("Gainer"))
        .graveyard(P0, &[PRODIGAL_PYROMANCER, FOREST])
        .mana(P0, ManaType::Blue, 9)
        .build();
    let jewel = s
        .find_on_battlefield(P0, &THE_ENIGMA_JEWEL_LOCUS_OF_ENLIGHTENMENT)
        .unwrap();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let myr = s.find_on_battlefield(P0, &PALLADIUM_MYR).unwrap();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let gainer = s.find_in_graveyard_named(P0, "Gainer").unwrap();
    let pyromancer = s.find_in_graveyard(P0, &PRODIGAL_PYROMANCER).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    // Ornithopter has no activated ability; a Forest is a land; three is too few.
    assert!(try_craft(&s, P0, jewel, &[stone, myr, gainer, thopter]).is_err());
    assert!(try_craft(&s, P0, jewel, &[stone, myr, gainer, forest]).is_err());
    assert!(try_craft(&s, P0, jewel, &[stone, myr, gainer]).is_err());
    let s = craft(&s, P0, jewel, &[stone, myr, gainer, pyromancer]);
    let locus = on_battlefield(&s, P0, "Locus of Enlightenment");
    let gain = ability_index(&s, locus, "You gain 1 life");
    let s = activate(&s, P0, locus, gain, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 2, "the Locus copies it");
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    assert_eq!(s.player(P0).life, 22);
    // Once each turn.
    assert!(activate(&s, P0, locus, gain, vec![], Payment::default()).is_err());
}

/// Inverted Iceberg mills a card, then draws one; Iceberg Titan may tap or
/// untap an artifact or creature as it attacks.
#[test]
fn inverted_iceberg_and_iceberg_titan() {
    let s = Scenario::new()
        .hand(P0, &[INVERTED_ICEBERG_ICEBERG_TITAN])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &INVERTED_ICEBERG_ICEBERG_TITAN,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[INVERTED_ICEBERG_ICEBERG_TITAN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let titan = on_battlefield(&s, P0, "Iceberg Titan");
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(titan), Some(6));
    let s = attack(&s, P0, &[titan], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    // "You may": yes, then tap (the first choice).
    let s = option(&option(&s, P0, 1), P0, 0);
    assert!(s.object(bears).unwrap().tapped);
}

/// Lodestone Needle taps an artifact or creature and stuns it twice;
/// Guidestone Compass makes a creature you control explore.
#[test]
fn lodestone_needle_and_guidestone_compass() {
    let s = Scenario::new()
        .hand(P0, &[LODESTONE_NEEDLE_GUIDESTONE_COMPASS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LODESTONE_NEEDLE_GUIDESTONE_COMPASS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counters
            .get(&CounterKind::Named("stun".into())),
        Some(&2)
    );

    let s = Scenario::new()
        .battlefield_transformed(P0, &[LODESTONE_NEEDLE_GUIDESTONE_COMPASS])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let compass = on_battlefield(&s, P0, "Guidestone Compass");
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, compass, "explores");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            compass,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "a land goes to hand");
}

/// Waterlogged Hulk mills; crafted with an Island, Watertight Gondola
/// can't be blocked with eight or more permanent cards in your graveyard.
#[test]
fn waterlogged_hulk_crafts_with_an_island_into_watertight_gondola() {
    let s = Scenario::new()
        .battlefield(P0, &[WATERLOGGED_HULK_WATERTIGHT_GONDOLA, ISLAND, FOREST])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let hulk = s
        .find_on_battlefield(P0, &WATERLOGGED_HULK_WATERTIGHT_GONDOLA)
        .unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let milled = resolve_top(
        &activate(
            &s,
            P0,
            hulk,
            ability_index(&s, hulk, "Mill"),
            vec![],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(milled.find_in_graveyard(P0, &PLAINS).is_some());
    assert!(try_craft(&s, P0, hulk, &[forest]).is_err(), "not an Island");
    let s = craft(&s, P0, hulk, &[island]);
    assert!(
        s.find_on_battlefield_named(P0, "Watertight Gondola")
            .is_some()
    );

    let blocked = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::BeginningOfCombat)
            .battlefield_transformed(P0, &[WATERLOGGED_HULK_WATERTIGHT_GONDOLA])
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .graveyard(P0, graveyard)
            .build();
        let gondola = on_battlefield(&s, P0, "Watertight Gondola");
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let crew = ability_index(&s, gondola, "Crew");
        let s = resolve_top(
            &activate(
                &s,
                P0,
                gondola,
                crew,
                vec![],
                Payment {
                    additional: vec![AdditionalCost::Tap(vec![cub])],
                    ..Payment::default()
                },
            )
            .unwrap(),
        );
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[gondola], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: gondola,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(blocked(&[FOREST; 7]));
    assert!(!blocked(&[FOREST; 8]));
}

/// Tishana's Tidebinder counters an ability; its creature source loses all
/// abilities while the Tidebinder remains.
#[test]
fn tishanas_tidebinder_counters_and_silences() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[PRODIGAL_PYROMANCER])
        .hand(P0, &[TISHANAS_TIDEBINDER])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let pyromancer = s.find_on_battlefield(P1, &PRODIGAL_PYROMANCER).unwrap();
    let ping = ability_index(&s, pyromancer, "damage");
    let s = activate(
        &s,
        P1,
        pyromancer,
        ping,
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    let ability = s.stack[0].ability_id.unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &TISHANAS_TIDEBINDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ability)]));
    assert!(s.stack.is_empty(), "the ping was countered");
    assert_eq!(s.player(P0).life, 20);
    assert!(s.characteristics(pyromancer).unwrap().abilities.is_empty());
}

/// Ojer Pakpatiq: an instant cast from hand gains rebound (exiled as it
/// resolves); dying, it returns tapped as Temple of Cyclical Time with
/// three time counters, each tap for {U} removes one, and with none left
/// the Temple may transform back.
#[test]
fn ojer_pakpatiq_gives_rebound_and_returns_as_a_temple() {
    let s = Scenario::new()
        .battlefield(P0, &[OJER_PAKPATIQ_DEEPEST_EPOCH_TEMPLE_OF_CYCLICAL_TIME])
        .hand(P0, &[OPT])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let ojer = s
        .find_on_battlefield(P0, &OJER_PAKPATIQ_DEEPEST_EPOCH_TEMPLE_OF_CYCLICAL_TIME)
        .unwrap();
    assert!(s.has_keyword(ojer, Keyword::Flying));
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = keep_all(&resolve_top(&s));
    assert!(s.find_in_graveyard(P0, &OPT).is_none());
    assert!(
        s.exile
            .iter()
            .any(|&c| s.object(c).unwrap().card.name == "Opt"),
        "rebound exiles it"
    );

    let s = Scenario::new()
        .battlefield(P0, &[OJER_PAKPATIQ_DEEPEST_EPOCH_TEMPLE_OF_CYCLICAL_TIME])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(ojer)],
        Payment::from_pool(),
    );
    // Murder is an instant from hand: its rebound trigger, Murder, then the
    // dies trigger.
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    let temple = s
        .find_on_battlefield(P0, &OJER_PAKPATIQ_DEEPEST_EPOCH_TEMPLE_OF_CYCLICAL_TIME)
        .unwrap();
    let time = CounterKind::Named("time".into());
    assert_eq!(face_name(&s, temple), "Temple of Cyclical Time");
    assert!(s.object(temple).unwrap().tapped);
    assert_eq!(s.object(temple).unwrap().counter(&time), 3);

    let s = Scenario::new()
        .battlefield_transformed(P0, &[OJER_PAKPATIQ_DEEPEST_EPOCH_TEMPLE_OF_CYCLICAL_TIME])
        .counters(
            P0,
            &OJER_PAKPATIQ_DEEPEST_EPOCH_TEMPLE_OF_CYCLICAL_TIME,
            time.clone(),
            1,
        )
        .mana(P0, ManaType::Blue, 3)
        .build();
    let temple = s
        .find_on_battlefield(P0, &OJER_PAKPATIQ_DEEPEST_EPOCH_TEMPLE_OF_CYCLICAL_TIME)
        .unwrap();
    let transform = ability_index(&s, temple, "Transform this land");
    assert!(
        activate(&s, P0, temple, transform, vec![], Payment::from_pool()).is_err(),
        "a time counter left"
    );
    // Its mana ability adds {U} and removes a time counter.
    let tapped = activate(&s, P0, temple, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(tapped.object(temple).unwrap().counter(&time), 0);
    assert_eq!(tapped.player(P0).mana_pool.total(), 4);
    // With no time counter, it transforms back, as a sorcery.
    let s = Scenario::new()
        .battlefield_transformed(P0, &[OJER_PAKPATIQ_DEEPEST_EPOCH_TEMPLE_OF_CYCLICAL_TIME])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let temple = s
        .find_on_battlefield(P0, &OJER_PAKPATIQ_DEEPEST_EPOCH_TEMPLE_OF_CYCLICAL_TIME)
        .unwrap();
    let s =
        resolve_top(&activate(&s, P0, temple, transform, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, temple), "Ojer Pakpatiq, Deepest Epoch");
}

/// Akal Pakal: if an artifact entered under your control this turn, each
/// end step you look at the top two cards: one to hand, one to graveyard.
#[test]
fn akal_pakal_loots_at_the_end_step_after_an_artifact_entered() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[AKAL_PAKAL_FIRST_AMONG_EQUALS])
            .hand(P0, &[SOL_RING])
            .library(P0, &[FOREST, GRIZZLY_BEARS, ISLAND])
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let s = setup();
    let s = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());

    // No artifact entered: nothing happens.
    let s = advance_until(&setup(), |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
}

/// Ancestral Reminiscence: draw three, then discard a card.
#[test]
fn ancestral_reminiscence_draws_three_and_discards_one() {
    let s = Scenario::new()
        .hand(P0, &[ANCESTRAL_REMINISCENCE])
        .library(P0, &[FOREST, ISLAND, SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANCESTRAL_REMINISCENCE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
}

/// Brackish Blunder returns a creature; a Map only if it was tapped.
#[test]
fn brackish_blunder_makes_a_map_only_for_a_tapped_creature() {
    let setup = |tapped: bool| {
        let b = Scenario::new()
            .hand(P0, &[BRACKISH_BLUNDER])
            .mana(P0, ManaType::Blue, 2);
        if tapped {
            b.battlefield_tapped(P1, &[GRIZZLY_BEARS]).build()
        } else {
            b.battlefield(P1, &[GRIZZLY_BEARS]).build()
        }
    };
    for tapped in [true, false] {
        let s = setup(tapped);
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &BRACKISH_BLUNDER,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
        assert_eq!(
            s.find_on_battlefield_named(P0, "Map Token").is_some(),
            tapped,
            "the Map is for you"
        );
    }
}

/// Cogwork Wrestler: -2/-0 on an opponent's creature when it enters (and
/// not on your own).
#[test]
fn cogwork_wrestler_weakens_an_opponents_creature() {
    let s = Scenario::new()
        .hand(P0, &[COGWORK_WRESTLER])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COGWORK_WRESTLER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only an opponent's creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(0));
    assert_eq!(s.power(cub), Some(2));
}

/// Confounding Riddle: dig four for a card, or counter a spell unless its
/// controller pays {4}.
#[test]
fn confounding_riddle_modes() {
    let s = Scenario::new()
        .hand(P0, &[CONFOUNDING_RIDDLE])
        .library(P0, &[FOREST, ISLAND, SHOCK, GRIZZLY_BEARS, SOL_RING])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &CONFOUNDING_RIDDLE,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert_eq!(
        s.player(P0).graveyard.len(),
        4 - 1 + 1,
        "three milled, and the Riddle"
    );
    assert_eq!(s.player(P0).library.len(), 1);

    let answered = |p1_mana: u32, pay_it: bool| {
        let s = Scenario::new()
            .hand(P0, &[CONFOUNDING_RIDDLE])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Blue, 3)
            .mana(P1, ManaType::Red, p1_mana)
            .active_player(P1)
            .build();
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let bolt = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let s = cast_mode(
            &s,
            P0,
            &CONFOUNDING_RIDDLE,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
            Some(1),
        );
        let s = resolve_top(&s);
        pay(&s, P1, pay_it.then(Payment::from_pool))
    };
    // P1 has the Bolt's {R} spent, so {4} more must come from the pool.
    let countered = answered(1, false);
    assert!(countered.stack.is_empty());
    assert_eq!(countered.player(P0).life, 20);
    assert!(countered.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    let paid = answered(5, true);
    let paid = resolve_top(&paid);
    assert_eq!(paid.player(P0).life, 17, "the Bolt resolved");
}

/// Council of Echoes: with four permanent cards in your graveyard, bounce
/// up to one other nonland permanent.
#[test]
fn council_of_echoes_needs_four_permanent_cards() {
    let setup = |cards: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[COUNCIL_OF_ECHOES])
            .graveyard(P0, cards)
            .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
            .mana(P0, ManaType::Blue, 6)
            .build()
    };
    let s = setup(&[GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS, SHOCK]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &COUNCIL_OF_ECHOES,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "an instant isn't a permanent card");

    let s = setup(&[GRIZZLY_BEARS, GRIZZLY_BEARS, SOL_RING, FOREST]);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COUNCIL_OF_ECHOES,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(forest)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land isn't a legal target"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

/// Deeproot Pilgrimage: one token when nontoken Merfolk become tapped
/// together; a token Merfolk doesn't trigger it.
#[test]
fn deeproot_pilgrimage_triggers_once_for_nontoken_merfolk() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                DEEPROOT_PILGRIMAGE,
                MERFOLK_BRANCHWALKER,
                MERFOLK_BRANCHWALKER,
            ],
        )
        .build();
    let merfolk: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&MERFOLK_BRANCHWALKER))
        .map(|o| o.id)
        .collect();
    let s = attack(&s, P0, &merfolk, P1);
    assert_eq!(s.stack.len(), 1, "one trigger for both");
    let s = resolve_top(&s);
    let token = on_battlefield(&s, P0, "Merfolk Token");
    assert!(s.object(token).unwrap().card.is_token);
    assert!(s.has_keyword(token, Keyword::Hexproof));
}

/// Didact Echo draws a card; with four permanent cards in your graveyard
/// it flies.
#[test]
fn didact_echo_draws_and_flies_with_descend() {
    let s = Scenario::new()
        .hand(P0, &[DIDACT_ECHO])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &DIDACT_ECHO,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let echo = s.find_on_battlefield(P0, &DIDACT_ECHO).unwrap();
    assert!(!s.has_keyword(echo, Keyword::Flying));

    for (n, flies) in [(3, false), (4, true)] {
        let cards = vec![GRIZZLY_BEARS; n];
        let s = Scenario::new()
            .battlefield(P0, &[DIDACT_ECHO])
            .graveyard(P0, &cards)
            .build();
        let echo = s.find_on_battlefield(P0, &DIDACT_ECHO).unwrap();
        assert_eq!(s.has_keyword(echo, Keyword::Flying), flies, "{n} cards");
    }
}

/// Frilled Cave-Wurm: +2/+0 with four or more permanent cards in your
/// graveyard (an instant card doesn't count).
#[test]
fn frilled_cave_wurm_grows_with_descend() {
    for (cards, power) in [
        (vec![GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS, SHOCK], 2),
        (vec![GRIZZLY_BEARS; 4], 4),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[FRILLED_CAVE_WURM])
            .graveyard(P0, &cards)
            .build();
        let wurm = s.find_on_battlefield(P0, &FRILLED_CAVE_WURM).unwrap();
        assert_eq!((s.power(wurm), s.toughness(wurm)), (Some(power), Some(5)));
    }
}

/// Hermitic Nautilus: {1}{U} gives +3/-3.
#[test]
fn hermitic_nautilus_gets_plus_three_minus_three() {
    let s = Scenario::new()
        .battlefield(P0, &[HERMITIC_NAUTILUS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let nautilus = s.find_on_battlefield(P0, &HERMITIC_NAUTILUS).unwrap();
    assert!(s.has_keyword(nautilus, Keyword::Vigilance));
    let index = ability_index(&s, nautilus, "+3/-3");
    let s = resolve_top(&activate(&s, P0, nautilus, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        (s.power(nautilus), s.toughness(nautilus)),
        (Some(4), Some(1))
    );
}

/// Hurl into History counters an artifact or creature spell and discovers
/// X for its mana value; a noncreature, nonartifact spell is no target.
#[test]
fn hurl_into_history_counters_and_discovers() {
    let s = Scenario::new()
        .hand(P0, &[HURL_INTO_HISTORY])
        .hand(P1, &[GRIZZLY_BEARS, SHOCK])
        .library(P0, &[FOREST, LIGHTNING_BOLT, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 5)
        .mana(P1, ManaType::Green, 2)
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &HURL_INTO_HISTORY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "countered"
    );
    // Discover 2: past the Forest, the Bolt (mana value 1) is the card.
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastIfAble { card, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the discover cast, got {:?}", s.pending);
    };
    assert_eq!(s.object(card).unwrap().card.name, "Lightning Bolt");
}

/// Kitesail Larcenist: it chooses up to one other artifact or creature per
/// player; they become Treasures that lose their abilities while it stays.
#[test]
fn kitesail_larcenist_turns_permanents_into_treasures() {
    let s = Scenario::new()
        .hand(P0, &[KITESAIL_LARCENIST, LIGHTNING_BOLT])
        .battlefield(P0, &[MIND_STONE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KITESAIL_LARCENIST,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(stone), Target::Object(bears)],
    ));
    for id in [stone, bears] {
        let c = s.characteristics(id).unwrap();
        assert!(c.has_subtype("Treasure"));
        assert!(!s.is_creature(id));
        assert_eq!(c.abilities.len(), 1, "only the Treasure ability");
    }
    // It leaves: both are as they were.
    let larcenist = s.find_on_battlefield(P0, &KITESAIL_LARCENIST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(larcenist)],
        Payment::from_pool(),
    ));
    assert!(s.is_creature(bears));
    assert!(!s.characteristics(stone).unwrap().has_subtype("Treasure"));
}

/// Malcolm: a chorus counter, loot, and with four counters the discarded
/// card may be cast for free.
#[test]
fn malcolm_loots_and_casts_the_discard_at_four_counters() {
    let setup = |counters: u32| {
        let b = Scenario::new()
            .battlefield(P0, &[MALCOLM_ALLURING_SCOUNDREL])
            .hand(P0, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST]);
        let b = if counters > 0 {
            b.counters(
                P0,
                &MALCOLM_ALLURING_SCOUNDREL,
                CounterKind::Named("chorus".into()),
                counters,
            )
        } else {
            b
        };
        b.build()
    };
    let s = setup(3);
    let malcolm = s
        .find_on_battlefield(P0, &MALCOLM_ALLURING_SCOUNDREL)
        .unwrap();
    let s = hit_unblocked(&s, malcolm);
    let s = resolve_top(&s);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastIfAble { card, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the free cast, got {:?}", s.pending);
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());

    // One counter fewer: only the loot.
    let s = setup(2);
    let malcolm = s
        .find_on_battlefield(P0, &MALCOLM_ALLURING_SCOUNDREL)
        .unwrap();
    let s = hit_unblocked(&s, malcolm);
    let s = resolve_top(&s);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Marauding Brinefang: islandcycling {2}.
#[test]
fn marauding_brinefang_islandcycles() {
    let s = Scenario::new()
        .hand(P0, &[MARAUDING_BRINEFANG])
        .library(P0, &[GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s.find_in_hand(P0, &MARAUDING_BRINEFANG).unwrap();
    let index = ability_index(&s, card, "cycling");
    let s = resolve_top(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Oaken Siren: its mana pays only for artifact spells and abilities of
/// artifacts.
#[test]
fn oaken_siren_mana_is_restricted_to_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[OAKEN_SIREN])
        .hand(P0, &[SOL_RING, SHOCK])
        .build();
    let siren = s.find_on_battlefield(P0, &OAKEN_SIREN).unwrap();
    let mana = s
        .abilities_of(siren)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let pay_with_siren = Payment {
        mana_sources: vec![ManaSource::new(siren, mana, None)],
        ..Payment::default()
    };
    let artifact = cast_from(
        &s,
        P0,
        s.find_in_hand(P0, &SOL_RING).unwrap(),
        vec![],
        pay_with_siren.clone(),
    );
    assert!(artifact.is_ok(), "{artifact:?}");
    let other = cast_from(
        &s,
        P0,
        s.find_in_hand(P0, &SHOCK).unwrap(),
        vec![Target::Player(P1)],
        pay_with_siren,
    );
    assert!(other.is_err());
}

/// Orazca Puzzle-Door: one of the top two to hand, the other to the
/// graveyard.
#[test]
fn orazca_puzzle_door_loots_two() {
    let s = Scenario::new()
        .battlefield(P0, &[ORAZCA_PUZZLE_DOOR])
        .library(P0, &[FOREST, GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let door = s.find_on_battlefield(P0, &ORAZCA_PUZZLE_DOOR).unwrap();
    let index = ability_index(&s, door, "Look at the top two");
    let s = resolve_top(&activate(&s, P0, door, index, vec![], Payment::from_pool()).unwrap());
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &ORAZCA_PUZZLE_DOOR).is_some());
}

/// Out of Air counters any spell, for {2} less against a creature spell.
#[test]
fn out_of_air_is_cheaper_against_a_creature_spell() {
    let answered = |spell: OracleId, targets: Vec<Target>, mana: ManaType| {
        let s = Scenario::new()
            .hand(P0, &[OUT_OF_AIR])
            .hand(P1, std::slice::from_ref(&spell))
            .mana(P0, ManaType::Blue, 2)
            .mana(P1, mana, 2)
            .active_player(P1)
            .build();
        let s = cast(&s, P1, &spell, targets, Payment::from_pool());
        let target = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        try_cast(
            &s,
            P0,
            &OUT_OF_AIR,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    let countered = resolve_top(&answered(GRIZZLY_BEARS, vec![], ManaType::Green).unwrap());
    assert!(countered.stack.is_empty());
    assert!(countered.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(
        answered(SHOCK, vec![Target::Player(P0)], ManaType::Red).is_err(),
        "a non-creature spell costs the full four"
    );
}

/// Pirate Hat: +1/+1 and a loot when the creature attacks; Equip Pirate
/// {1} only for a Pirate.
#[test]
fn pirate_hat_equips_pirates_cheaply_and_loots_on_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[PIRATE_HAT, KITESAIL_FREEBOOTER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let hat = s.find_on_battlefield(P0, &PIRATE_HAT).unwrap();
    let pirate = s.find_on_battlefield(P0, &KITESAIL_FREEBOOTER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let quality = s
        .abilities_of(hat)
        .iter()
        .position(|a| matches!(a, Ability::EquipQuality { .. }))
        .unwrap();
    assert!(
        activate(
            &s,
            P0,
            hat,
            quality,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "Equip Pirate: not a Pirate"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hat,
            quality,
            vec![Target::Object(pirate)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(pirate), s.toughness(pirate)), (Some(2), Some(3)));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KITESAIL_FREEBOOTER])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .attached(P0, &PIRATE_HAT, P0, &KITESAIL_FREEBOOTER)
        .build();
    let pirate = s.find_on_battlefield(P0, &KITESAIL_FREEBOOTER).unwrap();
    let s = resolve_top(&attack(&s, P0, &[pirate], P1));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Relic's Roar: an artifact or creature becomes a 4/3 Dinosaur artifact
/// creature until end of turn.
#[test]
fn relics_roar_animates_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[RELICS_ROAR])
        .battlefield(P0, &[MIND_STONE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RELICS_ROAR,
        vec![Target::Object(stone)],
        Payment::from_pool(),
    ));
    assert!(s.is_creature(stone));
    assert!(s.characteristics(stone).unwrap().has_subtype("Dinosaur"));
    assert_eq!((s.power(stone), s.toughness(stone)), (Some(4), Some(3)));
    assert_eq!(s.power(bears), Some(2));
}

/// Sage of Days: look at three, one may go back on top, the rest to the
/// graveyard.
#[test]
fn sage_of_days_mills_all_but_one() {
    let s = Scenario::new()
        .hand(P0, &[SAGE_OF_DAYS])
        .library(P0, &[FOREST, GRIZZLY_BEARS, ISLAND, SHOCK])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SAGE_OF_DAYS,
        vec![],
        Payment::from_pool(),
    )));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Grizzly Bears"
    );
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Shipwreck Sentry attacks only if an artifact entered under your control
/// this turn.
#[test]
fn shipwreck_sentry_attacks_after_an_artifact_enters() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[SHIPWRECK_SENTRY])
            .hand(P0, &[ORNITHOPTER])
            .build()
    };
    let try_attack = |s: &GameState| {
        let s = advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let sentry = s.find_on_battlefield(P0, &SHIPWRECK_SENTRY).unwrap();
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: sentry,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_attack(&setup()).is_err(), "defender");
    let s = resolve_top(&cast(
        &setup(),
        P0,
        &ORNITHOPTER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(try_attack(&s).is_ok());
}

/// Sinuous Benthisaur: look at X cards (Caves you control and Cave cards
/// in your graveyard), two to hand.
#[test]
fn sinuous_benthisaur_counts_caves() {
    let setup = |graveyard: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[SINUOUS_BENTHISAUR])
            .battlefield(P0, &[SECRET_TUNNEL])
            .battlefield(P1, &[SECRET_TUNNEL])
            .graveyard(P0, graveyard)
            .library(P0, &[FOREST, ISLAND, GRIZZLY_BEARS, SOL_RING])
            .mana(P0, ManaType::Blue, 6)
            .build()
    };
    let enter = |s: &GameState| {
        let s = resolve_top(&resolve_top(&cast(
            s,
            P0,
            &SINUOUS_BENTHISAUR,
            vec![],
            Payment::from_pool(),
        )));
        let Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) = s.pending.clone()
        else {
            panic!("expected the choice, got {:?}", s.pending);
        };
        (s, candidates)
    };
    // X = 2: the Tunnel you control and the one in your graveyard.
    let (s, candidates) = enter(&setup(&[SECRET_TUNNEL]));
    assert_eq!(candidates.len(), 2);
    let s = choose(&s, P0, candidates);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
    // X = 1 (the opponent's Cave doesn't count): one card to look at.
    let (s, candidates) = enter(&setup(&[]));
    assert_eq!(candidates.len(), 1);
    let s = choose(&s, P0, candidates);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_none());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Song of Stupefaction: -X/-0 for the permanent cards in your graveyard,
/// on a creature or a Vehicle; may mill two on entering.
#[test]
fn song_of_stupefaction_shrinks_by_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[SONG_OF_STUPEFACTION])
        .battlefield(P1, &[GRIZZLY_BEARS, TANGLE_TUMBLER])
        .graveyard(P0, &[GRIZZLY_BEARS, SOL_RING, SHOCK])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let tumbler = s.find_on_battlefield(P1, &TANGLE_TUMBLER).unwrap();
    // The Vehicle isn't a creature, but it's a legal target.
    let s2 = resolve_top(&cast(
        &s,
        P0,
        &SONG_OF_STUPEFACTION,
        vec![Target::Object(tumbler)],
        Payment::from_pool(),
    ));
    let s2 = option(&resolve_top(&s2), P0, 0);
    assert_eq!(s2.characteristics(tumbler).unwrap().power, Some(6 - 2));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SONG_OF_STUPEFACTION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(
        s.power(bears),
        Some(2 - 4),
        "two permanent cards, then two milled"
    );
    assert_eq!(s.player(P0).graveyard.len(), 5);
}

/// Staunch Crewmate: reveal an artifact or Pirate card from the top four.
#[test]
fn staunch_crewmate_finds_an_artifact_or_pirate() {
    let s = Scenario::new()
        .hand(P0, &[STAUNCH_CREWMATE])
        .library(
            P0,
            &[FOREST, GRIZZLY_BEARS, KITESAIL_FREEBOOTER, SOL_RING, ISLAND],
        )
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &STAUNCH_CREWMATE,
        vec![],
        Payment::from_pool(),
    )));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "neither an artifact nor a Pirate"
    );
    let ring = find_in_library(&s, P0, &SOL_RING).unwrap();
    let s = choose(&s, P0, vec![ring]);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert_eq!(s.player(P0).library.len(), 4, "the rest on the bottom");
}

/// Subterranean Schooner: when it attacks, a creature that crewed it
/// explores.
#[test]
fn subterranean_schooner_has_its_crew_explore() {
    let s = Scenario::new()
        .battlefield(P0, &[SUBTERRANEAN_SCHOONER, GRIZZLY_BEARS, BEAR_CUB])
        .library(P0, &[FOREST])
        .build();
    let schooner = s.find_on_battlefield(P0, &SUBTERRANEAN_SCHOONER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let crew = ability_index(&s, schooner, "Crew");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            schooner,
            crew,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bears])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[schooner], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "the Cub didn't crew it"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "a land goes to hand");
}

/// Unlucky Drop: the owner puts the artifact or creature on top or bottom.
#[test]
fn unlucky_drop_lets_the_owner_choose() {
    let s = Scenario::new()
        .hand(P0, &[UNLUCKY_DROP])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P1, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNLUCKY_DROP,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::TopOrBottom { .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the owner's choice, got {:?}", s.pending);
    };
    assert_eq!(player, P1);
    let top = option(&s, P1, 0);
    assert_eq!(
        top.object(top.player(P1).library[0]).unwrap().card.name,
        "Grizzly Bears"
    );
    let bottom = option(&s, P1, 1);
    assert_eq!(
        bottom
            .object(*bottom.player(P1).library.last().unwrap())
            .unwrap()
            .card
            .name,
        "Grizzly Bears"
    );
}

/// Waterwind Scout: a flier that makes a Map.
#[test]
fn waterwind_scout_makes_a_map() {
    let s = Scenario::new()
        .hand(P0, &[WATERWIND_SCOUT])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &WATERWIND_SCOUT,
        vec![],
        Payment::from_pool(),
    )));
    let scout = s.find_on_battlefield(P0, &WATERWIND_SCOUT).unwrap();
    assert!(s.has_keyword(scout, Keyword::Flying));
    on_battlefield(&s, P0, "Map Token");
}

/// Waylaying Pirates: with an artifact, taps an opponent's artifact or
/// creature and stuns it; without one, nothing happens.
#[test]
fn waylaying_pirates_stuns_if_you_control_an_artifact() {
    let setup = |artifact: bool| {
        let b = Scenario::new()
            .hand(P0, &[WAYLAYING_PIRATES])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Blue, 4);
        if artifact {
            b.battlefield(P0, &[MIND_STONE]).build()
        } else {
            b.build()
        }
    };
    let s = setup(true);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WAYLAYING_PIRATES,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counters
            .get(&CounterKind::Named("stun".into()))
            .copied(),
        Some(1)
    );

    let s = setup(false);
    let s = resolve_top(&cast(
        &s,
        P0,
        &WAYLAYING_PIRATES,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "no artifact, no trigger");
}

/// Zoetic Glyph: the enchanted artifact is a 5/4 Golem creature; when the
/// Aura goes to the graveyard, discover 3.
#[test]
fn zoetic_glyph_animates_an_artifact_and_discovers() {
    let s = Scenario::new()
        .hand(P0, &[ZOETIC_GLYPH, DISENCHANT])
        .battlefield(P0, &[MIND_STONE])
        .library(P0, &[FOREST, SHOCK])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZOETIC_GLYPH,
        vec![Target::Object(stone)],
        Payment::from_pool(),
    ));
    assert!(s.is_creature(stone));
    assert!(s.characteristics(stone).unwrap().has_subtype("Golem"));
    assert_eq!((s.power(stone), s.toughness(stone)), (Some(5), Some(4)));
    // Destroying the Aura itself puts it into the graveyard.
    let glyph = s.find_on_battlefield(P0, &ZOETIC_GLYPH).unwrap();
    let s = cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(glyph)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "the discover trigger");
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastIfAble { card, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the discover cast, got {:?}", s.pending);
    };
    assert_eq!(s.object(card).unwrap().card.name, "Shock");
}

/// The Everflowing Well: mill two, draw two; at eight permanent cards it
/// transforms into The Myriad Pools, whose spells copy a permanent.
#[test]
fn the_everflowing_well_transforms_into_the_myriad_pools() {
    let s = Scenario::new()
        .hand(P0, &[THE_EVERFLOWING_WELL_THE_MYRIAD_POOLS])
        .library(P0, &[FOREST, ISLAND, SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &THE_EVERFLOWING_WELL_THE_MYRIAD_POOLS,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).hand.len(), 2);

    // Upkeep with eight permanent cards: it transforms.
    let s = Scenario::new()
        .step(Step::End)
        .turn(2)
        .active_player(P1)
        .battlefield(P0, &[THE_EVERFLOWING_WELL_THE_MYRIAD_POOLS])
        .graveyard(P0, &[GRIZZLY_BEARS; 8])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    on_battlefield(&s, P0, "The Myriad Pools");

    // Seven: it stays the Well.
    let s = Scenario::new()
        .step(Step::End)
        .turn(2)
        .active_player(P1)
        .battlefield(P0, &[THE_EVERFLOWING_WELL_THE_MYRIAD_POOLS])
        .graveyard(P0, &[GRIZZLY_BEARS; 7])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert!(s.stack.is_empty());
}

/// The Myriad Pools: a permanent spell cast with its mana lets another
/// permanent you control become a copy of that spell until end of turn.
#[test]
fn the_myriad_pools_copies_the_spell_onto_a_permanent() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[THE_EVERFLOWING_WELL_THE_MYRIAD_POOLS])
        .battlefield(P0, &[ISLAND, ISLAND, BEAR_CUB])
        .hand(P0, &[HERMITIC_NAUTILUS])
        .build();
    let pools = on_battlefield(&s, P0, "The Myriad Pools");
    let islands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&ISLAND))
        .map(|o| o.id)
        .collect();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let nautilus = s.find_in_hand(P0, &HERMITIC_NAUTILUS).unwrap();
    // Not its mana: nothing triggers.
    let other = cast_from(&s, P0, nautilus, vec![], Payment::tap(&islands)).unwrap();
    assert_eq!(other.stack.len(), 1);
    assert!(other.pending.is_none(), "no trigger");
    // Its mana: the Cub becomes a copy of the Nautilus.
    let s = cast_from(&s, P0, nautilus, vec![], Payment::tap(&[pools, islands[0]])).unwrap();
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "the Pools' trigger"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(s.object(cub).unwrap().card.name, "Hermitic Nautilus");
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(1), Some(4)));
}

/// The Myriad Pools: the mana is part of the trigger event, not an
/// intervening "if" (603.4); with the spell countered while the trigger
/// waits, the permanent still becomes a copy of it as it last existed on the
/// stack (608.2h).
#[test]
fn the_myriad_pools_copies_a_spell_countered_in_response() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[THE_EVERFLOWING_WELL_THE_MYRIAD_POOLS])
        .battlefield(P0, &[ISLAND, BEAR_CUB])
        .hand(P0, &[HERMITIC_NAUTILUS])
        .hand(P1, &[COUNTERSPELL])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let pools = on_battlefield(&s, P0, "The Myriad Pools");
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let nautilus = s.find_in_hand(P0, &HERMITIC_NAUTILUS).unwrap();
    let s = cast_from(&s, P0, nautilus, vec![], Payment::tap(&[pools, island])).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let spell = s
        .stack
        .iter()
        .find_map(|e| match e.source {
            mtg_engine::stack::StackSource::Spell(id) => Some(id),
            _ => None,
        })
        .unwrap();
    let s = act(&s, GameAction::PassPriority { player: P0 });
    let s = resolve_top(&cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &HERMITIC_NAUTILUS).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.object(cub).unwrap().card.name, "Hermitic Nautilus");
}
