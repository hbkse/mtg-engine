//! Behaviour tests for the green Modern Horizons (MH1) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn at(id: ObjectId) -> Target {
    Target::Object(id)
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

/// The permanents with this name.
fn named(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn overload() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Overload),
        ..Payment::from_pool()
    }
}

/// Ayula with a Grizzly Bears just entered, its trigger's mode pending;
/// P1 has a Hill Giant.
fn ayula() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[AYULA_QUEEN_AMONG_BEARS])
        .battlefield(P1, &[HILL_GIANT, RUNECLAW_BEAR])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    s
}

/// Ayula: "Whenever another Bear you control enters, ... put two +1/+1
/// counters on target Bear": any Bear, Ayula and an opponent's included.
#[test]
fn ayula_puts_counters_on_any_bear() {
    let s = option(&ayula(), P0, 0);
    let ayula = bf(&s, P0, &AYULA_QUEEN_AMONG_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let refused = GameAction::ChooseTargets {
        player: P0,
        targets: vec![at(giant)],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let theirs = bf(&s, P1, &RUNECLAW_BEAR);
    let on_theirs = resolve_top(&choose_targets(&s, P0, vec![at(theirs)]));
    assert_eq!(pt(&on_theirs, theirs), (4, 4));
    let s = resolve_top(&choose_targets(&s, P0, vec![at(ayula)]));
    assert_eq!(pt(&s, ayula), (4, 4));
}

/// Ayula's other mode: the Bear that fights needn't be the one that
/// entered; the other creature is one you don't control.
#[test]
fn ayula_has_a_bear_fight() {
    let s = option(&ayula(), P0, 1);
    let ayula = bf(&s, P0, &AYULA_QUEEN_AMONG_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let theirs = bf(&s, P1, &RUNECLAW_BEAR);
    let refused = GameAction::ChooseTargets {
        player: P0,
        targets: vec![at(theirs), at(giant)],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![at(ayula), at(giant)]));
    assert!(s.find_in_graveyard(P0, &AYULA_QUEEN_AMONG_BEARS).is_some());
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

/// Ayula entering doesn't trigger itself, and an opponent's Bear doesn't.
#[test]
fn ayula_needs_another_bear_of_yours() {
    let (s, _) = cast_creature(&AYULA_QUEEN_AMONG_BEARS, "{1}{G}");
    assert!(s.pending.is_none() && s.stack.is_empty());
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AYULA_QUEEN_AMONG_BEARS])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = play(&s, P1, &GRIZZLY_BEARS, vec![]);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Ayula's ruling: "If either target isn't a creature ... no creature will
/// deal or be dealt damage" (rule 701.14b).
#[test]
fn ayula_bear_that_isnt_a_creature_doesnt_fight() {
    let den = CardDefinition::enchantment(OracleId::new("test-den"), "Test Den", "{0}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Bear"]);
    let s = Scenario::new()
        .battlefield(P0, &[AYULA_QUEEN_AMONG_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, den)
        .build();
    let den = s.player(P0).hand[0];
    let s = resolve_top(&cast_from(&s, P0, den, vec![], Payment::default()).unwrap());
    let den = s.find_on_battlefield_named(P0, "Test Den").unwrap();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = option(&s, P0, 1);
    let s = resolve_top(&choose_targets(&s, P0, vec![at(den), at(giant)]));
    assert_eq!(s.object(giant).unwrap().damage, 0);
}

/// Ayula's Influence: only a land card pays, as often as you like.
#[test]
fn ayulas_influence_turns_lands_into_bears() {
    let s = Scenario::new()
        .battlefield(P0, &[AYULAS_INFLUENCE])
        .hand(P0, &[FOREST, SHOCK])
        .build();
    let influence = bf(&s, P0, &AYULAS_INFLUENCE);
    let discard = |card: &OracleId| Payment {
        additional: vec![AdditionalCost::Discard(s.find_in_hand(P0, card).unwrap())],
        ..Payment::default()
    };
    let i = ability_index(&s, influence, "Discard a land card");
    assert!(activate(&s, P0, influence, i, vec![], discard(&SHOCK)).is_err());
    let s = resolve_top(&activate(&s, P0, influence, i, vec![], discard(&FOREST)).unwrap());
    let bears = named(&s, "Bear Token");
    assert_eq!(bears.len(), 1);
    assert_eq!(pt(&s, bears[0]), (2, 2));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Bellowing Elk and Saddled Rimestag: "as long as you had another creature
/// enter the battlefield under your control this turn"; it goes on applying
/// when that creature has left (ruling), and not next turn.
#[test]
fn elks_look_for_another_creature_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BELLOWING_ELK, SADDLED_RIMESTAG])
        .hand(P0, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let elk = bf(&s, P0, &BELLOWING_ELK);
    let stag = bf(&s, P0, &SADDLED_RIMESTAG);
    let off = |s: &GameState| {
        assert!(!s.has_keyword(elk, Keyword::Trample));
        assert!(!s.has_keyword(elk, Keyword::Indestructible));
        assert_eq!(pt(s, stag), (2, 2));
    };
    let on = |s: &GameState| {
        assert!(s.has_keyword(elk, Keyword::Trample));
        assert!(s.has_keyword(elk, Keyword::Indestructible));
        assert_eq!(pt(s, stag), (4, 4));
    };
    off(&s);
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    on(&s);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &SHOCK, vec![at(bears)]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    on(&s);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    off(&s);
}

/// Their own entering isn't another creature's, but a creature that entered
/// before them counts (ruling).
#[test]
fn elks_count_what_entered_before_them_but_not_themselves() {
    let s = Scenario::new()
        .hand(P0, &[SADDLED_RIMESTAG, BELLOWING_ELK])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = play(&s, P0, &SADDLED_RIMESTAG, vec![]);
    let stag = bf(&s, P0, &SADDLED_RIMESTAG);
    assert_eq!(pt(&s, stag), (2, 2));
    let s = play(&s, P0, &BELLOWING_ELK, vec![]);
    assert_eq!(pt(&s, stag), (4, 4));
    let elk = bf(&s, P0, &BELLOWING_ELK);
    assert!(s.has_keyword(elk, Keyword::Indestructible));
}

/// Collector Ouphe: no activated ability of an artifact on the battlefield,
/// mana abilities included; other permanents' and cards elsewhere are free.
#[test]
fn collector_ouphe_stops_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[COLLECTOR_OUPHE, MIND_STONE, LLANOWAR_TRIBE])
        .battlefield(P1, &[MIND_STONE])
        .build();
    for p in [P0, P1] {
        let stone = bf(&s, p, &MIND_STONE);
        assert!(activate(&s, p, stone, 0, vec![], Payment::default()).is_err());
    }
    let tribe = bf(&s, P0, &LLANOWAR_TRIBE);
    assert!(activate(&s, P0, tribe, 0, vec![], Payment::default()).is_ok());
}

/// Conifer Wurm: X counts itself, and is locked in as the ability resolves
/// (rulings).
#[test]
fn conifer_wurm_counts_snow_permanents_once() {
    let s = Scenario::new()
        .battlefield(P0, &[CONIFER_WURM, SNOW_COVERED_FOREST, FOREST])
        .battlefield(P1, &[SNOW_COVERED_FOREST])
        .hand(P0, &[SNOW_COVERED_FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let wurm = bf(&s, P0, &CONIFER_WURM);
    let i = ability_index(&s, wurm, "+X/+X");
    let s = resolve_top(&activate(&s, P0, wurm, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, wurm), (6, 6));
    let s = play_land(&s, P0, &SNOW_COVERED_FOREST);
    assert_eq!(pt(&s, wurm), (6, 6));
}

/// Crashing Footfalls: no mana cost, so only suspend casts it; two 4/4
/// tramplers when the last of four counters goes.
#[test]
fn crashing_footfalls_is_suspended_for_four_turns() {
    let s = Scenario::new()
        .hand(P0, &[CRASHING_FOOTFALLS])
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_hand(P0, &CRASHING_FOOTFALLS).unwrap();
    assert_eq!(s.characteristics(card).unwrap().colors, vec![Color::Green]);
    assert!(cast_from(&s, P0, card, vec![], Payment::default()).is_err());
    let mut s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    for left in (0..4).rev() {
        let turn = s.turn.number;
        s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
        });
        s = resolve_top(&s);
        let card = exiled(&s, &CRASHING_FOOTFALLS);
        assert_eq!(s.object(card).unwrap().counter(&CounterKind::time()), left);
    }
    let s = resolve_top(&s);
    let card = exiled(&s, &CRASHING_FOOTFALLS);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    let rhinos = named(&s, "Rhino Token");
    assert_eq!(rhinos.len(), 2);
    assert_eq!(pt(&s, rhinos[0]), (4, 4));
    assert!(s.has_keyword(rhinos[0], Keyword::Trample));
}

/// Deep Forest Hermit: three time counters, four Squirrels, and only your
/// Squirrels grow.
#[test]
fn deep_forest_hermit_brings_squirrels_and_vanishes() {
    let s = Scenario::new()
        .hand(P0, &[DEEP_FOREST_HERMIT])
        .mana(P0, ManaType::Green, 5)
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .build();
    let s = resolve_stack(&play(&s, P0, &DEEP_FOREST_HERMIT, vec![]));
    let hermit = bf(&s, P0, &DEEP_FOREST_HERMIT);
    assert_eq!(s.object(hermit).unwrap().counter(&CounterKind::time()), 3);
    assert_eq!(pt(&s, hermit), (1, 1));
    let squirrels = named(&s, "Squirrel Token");
    assert_eq!(squirrels.len(), 4);
    assert_eq!(pt(&s, squirrels[0]), (2, 2));
    let mut s = s;
    for _ in 0..3 {
        let turn = s.turn.number;
        s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
        });
        s = resolve_stack(&s);
    }
    assert!(s.find_in_graveyard(P0, &DEEP_FOREST_HERMIT).is_some());
    assert_eq!(pt(&s, squirrels[0]), (1, 1));
}

/// Excavating Anurid: a land may be sacrificed for a card; declining draws
/// nothing.
#[test]
fn excavating_anurid_trades_one_land_for_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[EXCAVATING_ANURID])
        .library(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&play(&s, P0, &EXCAVATING_ANURID, vec![]));
    let lands = s.find_all_on_battlefield(P0, &FOREST);
    let no = choose(&s, P0, vec![]);
    assert_eq!(no.player(P0).hand.len(), 0);
    assert_eq!(no.find_all_on_battlefield(P0, &FOREST).len(), 2);
    let yes = choose(&s, P0, vec![lands[0]]);
    assert_eq!(yes.player(P0).hand.len(), 1);
    assert_eq!(yes.find_all_on_battlefield(P0, &FOREST).len(), 1);
}

/// Excavating Anurid's threshold: seven cards, not six.
#[test]
fn excavating_anurid_threshold() {
    for (n, want) in [(6, (4, 4)), (7, (5, 5))] {
        let s = Scenario::new()
            .battlefield(P0, &[EXCAVATING_ANURID])
            .graveyard(P0, &vec![SHOCK; n])
            .build();
        let anurid = bf(&s, P0, &EXCAVATING_ANURID);
        assert_eq!(pt(&s, anurid), want);
        assert_eq!(s.has_keyword(anurid, Keyword::Vigilance), n == 7);
    }
}

/// Force of Vigor: for a green card on the opponent's turn only; an
/// artifact and an enchantment, or fewer.
#[test]
fn force_of_vigor_is_free_on_their_turn() {
    let board = |active| {
        Scenario::new()
            .active_player(active)
            .battlefield(P1, &[MIND_STONE, GLORIOUS_ANTHEM, HILL_GIANT])
            .hand(P0, &[FORCE_OF_VIGOR, GRIZZLY_BEARS, SHOCK])
            .build()
    };
    let pitch = |s: &GameState, card: &OracleId| Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: vec![AdditionalCost::Exile(s.find_in_hand(P0, card).unwrap())],
        ..Payment::default()
    };
    let targets = |s: &GameState| vec![at(bf(s, P1, &MIND_STONE)), at(bf(s, P1, &GLORIOUS_ANTHEM))];
    let mine = board(P0);
    let with = pitch(&mine, &GRIZZLY_BEARS);
    assert!(
        try_cast(&mine, P0, &FORCE_OF_VIGOR, targets(&mine), with).is_err(),
        "not on your turn"
    );
    let s = act(&board(P1), GameAction::pass(P1));
    let red = pitch(&s, &SHOCK);
    assert!(try_cast(&s, P0, &FORCE_OF_VIGOR, targets(&s), red).is_err());
    let green = pitch(&s, &GRIZZLY_BEARS);
    let giant = vec![at(bf(&s, P1, &HILL_GIANT))];
    assert!(try_cast(&s, P0, &FORCE_OF_VIGOR, giant, green.clone()).is_err());
    let none = cast(&s, P0, &FORCE_OF_VIGOR, vec![], green.clone());
    assert_eq!(resolve_top(&none).permanents().count(), 3);
    let s = resolve_top(&cast(&s, P0, &FORCE_OF_VIGOR, targets(&s), green));
    assert!(s.find_in_graveyard(P1, &MIND_STONE).is_some());
    assert!(s.find_in_graveyard(P1, &GLORIOUS_ANTHEM).is_some());
    exiled(&s, &GRIZZLY_BEARS);
}

/// Frostwalla: {S} takes a snow source's mana, once each turn.
#[test]
fn frostwalla_grows_once_for_snow() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[FROSTWALLA, FOREST, SNOW_COVERED_FOREST, SNOW_COVERED_FOREST],
        )
        .build();
    let walla = bf(&s, P0, &FROSTWALLA);
    let forest = bf(&s, P0, &FOREST);
    let snow = s.find_all_on_battlefield(P0, &SNOW_COVERED_FOREST);
    let pump = |s: &GameState, land| activate(s, P0, walla, 0, vec![], Payment::tap(&[land]));
    assert!(pump(&s, forest).is_err());
    let s = resolve_top(&pump(&s, snow[0]).unwrap());
    assert_eq!(pt(&s, walla), (4, 4));
    assert!(pump(&s, snow[1]).is_err());
}

/// Glacial Revelation: any number of the snow permanent cards, the rest to
/// the graveyard.
#[test]
fn glacial_revelation_takes_snow_permanents() {
    let snow_sorcery = CardDefinition::sorcery(OracleId::new("test-blizzard"), "Blizzard", "{0}")
        .with_supertype(Supertype::Snow);
    let s = Scenario::new()
        .hand(P0, &[GLACIAL_REVELATION])
        .library(
            P0,
            &[
                SNOW_COVERED_FOREST,
                FROSTWALLA,
                GRIZZLY_BEARS,
                CONIFER_WURM,
                SHOCK,
            ],
        )
        .card_in_library(P0, snow_sorcery)
        .library(P0, &[FROSTWALLA])
        .mana(P0, ManaType::Green, 3)
        .build();
    let id = |c: &OracleId| find_in_library(&s, P0, c).unwrap();
    let (forest, walla, bears) = (
        id(&SNOW_COVERED_FOREST),
        id(&FROSTWALLA),
        id(&GRIZZLY_BEARS),
    );
    let blizzard = s.player(P0).library[5];
    let s = play(&s, P0, &GLACIAL_REVELATION, vec![]);
    for wrong in [bears, blizzard] {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: vec![wrong],
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let s = choose(&s, P0, vec![forest, walla]);
    assert_eq!(s.player(P0).hand.len(), 2);
    // The four others and the sorcery itself.
    assert_eq!(s.player(P0).graveyard.len(), 5);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Hexdrinker: 2/1, then 4/4 with protection from instants at three level
/// counters, 6/6 with protection from everything at eight.
#[test]
fn hexdrinker_levels() {
    let with = |n| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[HEXDRINKER])
            .counters(P0, &HEXDRINKER, CounterKind::Named("level".into()), n)
            .battlefield(P1, &[RIME_TENDER])
            .hand(P1, &[SHOCK, WRATH_OF_GOD, PYROCLASM, SAVAGE_SWIPE])
            .mana(P1, ManaType::Red, 2)
            .mana(P1, ManaType::White, 4)
            .mana(P1, ManaType::Green, 1)
            .build();
        let id = bf(&s, P0, &HEXDRINKER);
        (s, id)
    };
    let shock = |s: &GameState, id| try_cast(s, P1, &SHOCK, vec![at(id)], Payment::from_pool());
    let swipe = |s: &GameState, id| {
        let own = bf(s, P1, &RIME_TENDER);
        let targets = vec![at(own), at(id)];
        try_cast(s, P1, &SAVAGE_SWIPE, targets, Payment::from_pool())
    };
    let (s, id) = with(2);
    assert_eq!(pt(&s, id), (2, 1));
    assert!(shock(&s, id).is_ok());
    for n in [3, 7] {
        let (s, id) = with(n);
        assert_eq!(pt(&s, id), (4, 4));
        assert!(shock(&s, id).is_err());
        assert!(swipe(&s, id).is_ok(), "sorceries still can");
    }
    let (s, id) = with(8);
    assert_eq!(pt(&s, id), (6, 6));
    assert!(shock(&s, id).is_err() && swipe(&s, id).is_err());
    let s = play(&s, P1, &WRATH_OF_GOD, vec![]);
    assert!(s.find_in_graveyard(P0, &HEXDRINKER).is_some());
}

/// Hexdrinker keeps level up at every level: eight activations at {1}.
#[test]
fn hexdrinker_levels_up_for_one() {
    let mut s = Scenario::new()
        .battlefield(P0, &[HEXDRINKER])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let id = bf(&s, P0, &HEXDRINKER);
    for _ in 0..8 {
        let i = ability_index(&s, id, "Level up");
        s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    }
    assert_eq!(pt(&s, id), (6, 6));
}

#[test]
fn llanowar_tribe_makes_three_green() {
    let s = Scenario::new().battlefield(P0, &[LLANOWAR_TRIBE]).build();
    let tribe = bf(&s, P0, &LLANOWAR_TRIBE);
    let s = activate(&s, P0, tribe, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 3);
    assert!(s.stack.is_empty());
}

/// Mother Bear: from the graveyard, as a sorcery.
#[test]
fn mother_bear_leaves_two_bears() {
    let board = |active| {
        Scenario::new()
            .active_player(active)
            .graveyard(P0, &[MOTHER_BEAR])
            .mana(P0, ManaType::Green, 5)
            .build()
    };
    let theirs = act(&board(P1), GameAction::pass(P1));
    let try_it = |s: &GameState| {
        let id = s.find_in_graveyard(P0, &MOTHER_BEAR).unwrap();
        let i = ability_index(s, id, "Create two");
        activate(s, P0, id, i, vec![], Payment::from_pool())
    };
    assert!(try_it(&theirs).is_err());
    let s = try_it(&board(P0)).unwrap();
    exiled(&s, &MOTHER_BEAR);
    let s = resolve_top(&s);
    let bears = named(&s, "Bear Token");
    assert_eq!(bears.len(), 2);
    assert_eq!(pt(&s, bears[0]), (2, 2));
}

/// Murasa Behemoth: +3/+3 for a land card in your graveyard, not theirs,
/// however many.
#[test]
fn murasa_behemoth_looks_for_a_land_card() {
    let pt_with = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[MURASA_BEHEMOTH])
            .graveyard(P0, mine)
            .graveyard(P1, theirs)
            .build();
        pt(&s, bf(&s, P0, &MURASA_BEHEMOTH))
    };
    assert_eq!(pt_with(&[SHOCK], &[FOREST]), (5, 5));
    assert_eq!(pt_with(&[FOREST, FOREST], &[]), (8, 8));
}

/// Rime Tender: another snow permanent, anyone's, not itself.
#[test]
fn rime_tender_untaps_another_snow_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[RIME_TENDER])
        .battlefield_tapped(P0, &[SNOW_COVERED_FOREST, FOREST])
        .build();
    let tender = bf(&s, P0, &RIME_TENDER);
    let snow = bf(&s, P0, &SNOW_COVERED_FOREST);
    let forest = bf(&s, P0, &FOREST);
    let untap = |id| activate(&s, P0, tender, 0, vec![at(id)], Payment::default());
    assert!(untap(tender).is_err());
    assert!(untap(forest).is_err());
    let s = resolve_top(&untap(snow).unwrap());
    assert!(!s.object(snow).unwrap().tapped);
}

/// Savage Swipe: +2/+2 only for a power of exactly 2; it fights either way.
#[test]
fn savage_swipe_pumps_a_power_of_two() {
    let swipe = |mine: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&mine))
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[SAVAGE_SWIPE])
            .mana(P0, ManaType::Green, 1)
            .build();
        let (a, b) = (bf(&s, P0, &mine), bf(&s, P1, &SERRA_ANGEL));
        let alone = try_cast(&s, P0, &SAVAGE_SWIPE, vec![at(a)], Payment::from_pool());
        assert!(alone.is_err(), "both targets are needed");
        (play(&s, P0, &SAVAGE_SWIPE, vec![at(a), at(b)]), b)
    };
    let (s, _) = swipe(GRIZZLY_BEARS);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let (s, angel) = swipe(HILL_GIANT);
    assert_eq!(s.object(angel).unwrap().damage, 3);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

/// Savage Swipe rulings: with the opponent's creature gone, yours still
/// gets +2/+2 but doesn't fight; with yours gone, nothing happens.
#[test]
fn savage_swipe_with_an_illegal_target() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[RUNECLAW_BEAR])
        .hand(P0, &[SAVAGE_SWIPE])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let (mine, theirs) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &RUNECLAW_BEAR));
    let pay = Payment::from_pool;
    let s = cast(&s, P0, &SAVAGE_SWIPE, vec![at(mine), at(theirs)], pay());
    let s = act(&s, GameAction::pass(P0));
    let without = |id| {
        resolve_top(&resolve_top(&cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![at(id)],
            pay(),
        )))
    };
    let s1 = without(theirs);
    assert_eq!(pt(&s1, mine), (4, 4));
    assert_eq!(s1.object(mine).unwrap().damage, 0);
    let s2 = without(mine);
    assert_eq!(s2.object(theirs).unwrap().damage, 0);
}

/// Scale Up: one creature you control, or each with overload; counters
/// still apply, abilities stay, colour and types are replaced.
#[test]
fn scale_up_makes_green_wurms() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .counters(P0, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SCALE_UP])
        .mana(P0, ManaType::Green, 6)
        .unknown_library(P1, 3)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let theirs = try_cast(&s, P0, &SCALE_UP, vec![at(giant)], Payment::from_pool());
    assert!(theirs.is_err());
    let one = play(&s, P0, &SCALE_UP, vec![at(angel)]);
    assert_eq!(pt(&one, angel), (7, 5));
    assert_eq!(pt(&one, bears), (2, 2));
    let c = one.characteristics(angel).unwrap();
    assert_eq!(c.colors, vec![Color::Green]);
    assert!(c.has_subtype("Wurm") && !c.has_subtype("Angel"));
    assert!(one.has_keyword(angel, Keyword::Flying));
    let all = resolve_top(&cast(&s, P0, &SCALE_UP, vec![], overload()));
    assert_eq!((pt(&all, angel), pt(&all, bears)), ((7, 5), (6, 4)));
    assert_eq!(pt(&all, giant), (3, 3));
    let later = advance_until(&all, |s| s.turn.number == 2);
    assert_eq!(pt(&later, bears), (2, 2));
}

/// Tempered Sliver: each Sliver you control, itself included, grows when it
/// connects.
#[test]
fn tempered_sliver_gives_slivers_the_trigger() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TEMPERED_SLIVER, METALLIC_SLIVER, GRIZZLY_BEARS])
        .build();
    let ids = [&TEMPERED_SLIVER, &METALLIC_SLIVER, &GRIZZLY_BEARS].map(|c| bf(&s, P0, c));
    let s = attack(&s, P0, &ids, P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(ids.map(|id| pt(&s, id)), [(3, 3), (2, 2), (2, 2)]);
}

/// Thornado: only a creature with flying; cycling draws.
#[test]
fn thornado_destroys_a_flyer_or_cycles() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .hand(P0, &[THORNADO])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let giant = vec![at(bf(&s, P1, &HILL_GIANT))];
    assert!(try_cast(&s, P0, &THORNADO, giant, Payment::from_pool()).is_err());
    let angel = vec![at(bf(&s, P1, &SERRA_ANGEL))];
    let killed = play(&s, P0, &THORNADO, angel);
    assert!(killed.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let card = s.find_in_hand(P0, &THORNADO).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Treefolk Umbra: +0/+2, combat damage by toughness, and the Aura goes
/// instead of the creature. Its power is unchanged (ruling).
#[test]
fn treefolk_umbra_hits_with_toughness_and_saves_once() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &TREEFOLK_UMBRA, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (2, 4));
    assert_eq!(hit_unblocked(&s, bears).player(P1).life, 16);
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &TREEFOLK_UMBRA, P0, &GRIZZLY_BEARS)
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &MURDER, vec![at(bears)]);
    assert_eq!(pt(&s, bears), (2, 2));
    assert!(s.find_in_graveyard(P0, &TREEFOLK_UMBRA).is_some());
}

/// Treetop Ambusher: dashed it attacks at once, may pump itself, and goes
/// back to hand.
#[test]
fn treetop_ambusher_dashes_and_pumps() {
    let s = Scenario::new()
        .hand(P0, &[TREETOP_AMBUSHER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let card = s.find_in_hand(P0, &TREETOP_AMBUSHER).unwrap();
    let dash = Payment {
        alternative: Some(AlternativeCost::Dash),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], dash).unwrap());
    let elf = bf(&s, P0, &TREETOP_AMBUSHER);
    let s = attack(&at_declare_attackers(&s), P0, &[elf], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![at(elf)]));
    assert_eq!(pt(&s, elf), (3, 2));
    let s = through_end_step(&s);
    assert!(s.find_in_hand(P0, &TREETOP_AMBUSHER).is_some());
    assert_eq!(s.player(P1).life, 17);
}

/// Trumpeting Herd: an Elephant now and another next upkeep, then the
/// graveyard.
#[test]
fn trumpeting_herd_rebounds() {
    let s = Scenario::new()
        .hand(P0, &[TRUMPETING_HERD])
        .mana(P0, ManaType::Green, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = play(&s, P0, &TRUMPETING_HERD, vec![]);
    assert_eq!(named(&s, "Elephant Token").len(), 1);
    exiled(&s, &TRUMPETING_HERD);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.turn.step == Step::Upkeep
    });
    let s = resolve_top(&s);
    let card = exiled(&s, &TRUMPETING_HERD);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    let elephants = named(&s, "Elephant Token");
    assert_eq!(elephants.len(), 2);
    assert_eq!(pt(&s, elephants[0]), (3, 3));
    assert!(s.find_in_graveyard(P0, &TRUMPETING_HERD).is_some());
}

#[test]
fn twin_silk_spider_brings_its_twin() {
    let (s, _) = cast_creature(&TWIN_SILK_SPIDER, "{2}{G}");
    let s = resolve_stack(&s);
    let spider = named(&s, "Spider Token");
    assert_eq!(spider.len(), 1);
    assert_eq!(pt(&s, spider[0]), (1, 2));
    assert!(s.has_keyword(spider[0], Keyword::Reach));
}

/// Weather the Storm: a copy for each spell cast before it this turn.
#[test]
fn weather_the_storm_counts_earlier_spells() {
    let s = Scenario::new()
        .hand(P0, &[ORNITHOPTER, ORNITHOPTER, WEATHER_THE_STORM])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = play(
        &play(&s, P0, &ORNITHOPTER, vec![]),
        P0,
        &ORNITHOPTER,
        vec![],
    );
    let s = cast(&s, P0, &WEATHER_THE_STORM, vec![], Payment::from_pool());
    assert_eq!(resolve_stack(&s).player(P0).life, 29);
}

/// Webweaver Changeling: three creature cards in your graveyard, as it
/// enters and as the ability resolves.
#[test]
fn webweaver_changeling_gains_five_with_three_creature_cards() {
    let board = |n: usize| {
        Scenario::new()
            .hand(P0, &[WEBWEAVER_CHANGELING])
            .graveyard(P0, &vec![GRIZZLY_BEARS; n])
            .graveyard(P0, &[SHOCK])
            .mana(P0, ManaType::Green, 5)
            .build()
    };
    let s = play(&board(2), P0, &WEBWEAVER_CHANGELING, vec![]);
    assert!(s.stack.is_empty());
    let s = play(&board(3), P0, &WEBWEAVER_CHANGELING, vec![]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 25);
    let id = bf(&s, P0, &WEBWEAVER_CHANGELING);
    assert!(s.characteristics(id).unwrap().has_subtype("Bear"));
}

/// Winding Way: the type is chosen before the cards are seen; every card
/// of it goes to hand, the rest to the graveyard.
#[test]
fn winding_way_takes_every_card_of_the_type() {
    let s = Scenario::new()
        .hand(P0, &[WINDING_WAY])
        .library(P0, &[FOREST, GRIZZLY_BEARS, HILL_GIANT, SHOCK, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = play(&s, P0, &WINDING_WAY, vec![]);
    assert_eq!(s.player(P0).library.len(), 5, "nothing revealed yet");
    assert_eq!(mtg_engine::queries::choice_labels(&s), ["Creature", "Land"]);
    let creatures = option(&s, P0, 0);
    assert!(creatures.pending.is_none());
    assert!(creatures.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(creatures.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(creatures.player(P0).hand.len(), 2);
    // The two others and the sorcery itself.
    assert_eq!(creatures.player(P0).graveyard.len(), 3);
    assert_eq!(creatures.player(P0).library.len(), 1);
    let lands = option(&s, P0, 1);
    assert_eq!(lands.player(P0).hand.len(), 1);
    assert!(lands.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(lands.player(P0).graveyard.len(), 4);
}

/// Every trigger and spell resolves, keeping a copy's targets.
fn settle(mut s: GameState) -> GameState {
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { current, .. },
                ..
            }) => {
                let same = current.clone();
                choose_targets(&s, P0, same)
            }
            Some(other) => panic!("{other:?}"),
            None => resolve_top(&s),
        };
    }
    s
}

fn cast_x(s: &GameState, card: &OracleId, x: u32, targets: Vec<Target>) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .x(x)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap()
}

/// Unbound Flourishing: X of a permanent spell is doubled, once for each
/// Unbound Flourishing (twice is four times), and nothing is copied.
#[test]
fn unbound_flourishing_doubles_the_x_of_permanent_spells() {
    for (flourishings, counters) in [(0, 2), (1, 4), (2, 8)] {
        let s = Scenario::new()
            .battlefield(P0, &vec![UNBOUND_FLOURISHING; flourishings])
            .hand(P0, &[ENDLESS_ONE, GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 4)
            .build();
        let s = settle(cast_x(&s, &ENDLESS_ONE, 2, vec![]));
        assert_eq!(pt(&s, bf(&s, P0, &ENDLESS_ONE)), (counters, counters));
        // No {X}: nothing triggers.
        let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        assert_eq!(s.stack.len(), 1);
    }
}

/// An instant or sorcery with {X} is copied with the same X, even if it's
/// countered first; the copy may have a new target. Only yours are.
#[test]
fn unbound_flourishing_copies_x_instants_and_sorceries() {
    let s = Scenario::new()
        .battlefield(P0, &[UNBOUND_FLOURISHING])
        .hand(P0, &[BLAZE, SHOCK, COUNTERSPELL])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let face = vec![Target::Player(P1)];
    let blazed = cast_x(&s, &BLAZE, 2, face.clone());
    assert_eq!(blazed.stack.len(), 2, "the trigger above the spell");
    let both = settle(blazed.clone());
    assert_eq!(both.player(P1).life, 16);
    // A new target for the copy.
    let chosen = choose_targets(&resolve_top(&blazed), P0, vec![Target::Player(P0)]);
    let split = settle(chosen);
    assert_eq!((split.player(P0).life, split.player(P1).life), (18, 18));
    // Countered in response: the copy is still made.
    let spell = blazed.stack[0].source_object();
    let countered = resolve_top(&cast(
        &blazed,
        P0,
        &COUNTERSPELL,
        vec![at(spell)],
        Payment::from_pool(),
    ));
    assert!(countered.find_in_graveyard(P0, &BLAZE).is_some());
    assert_eq!(settle(countered).player(P1).life, 18);
    // No {X}: no copy.
    let s = cast(&s, P0, &SHOCK, face, Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// An ability with {X} in its activation cost is copied, with X = 0 too,
/// and one without isn't.
#[test]
fn unbound_flourishing_copies_x_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[UNBOUND_FLOURISHING, PYRITE_SPELLBOMB, MIRROR_ENTITY])
        .mana(P0, ManaType::Red, 4)
        .build();
    let entity = bf(&s, P0, &MIRROR_ENTITY);
    let index = ability_index(&s, entity, "base power and toughness X/X");
    for x in [0, 3] {
        let s = act(
            &s,
            GameAction::activate(P0, entity, index)
                .x(x)
                .payment(Payment::from_pool())
                .build(),
        );
        assert_eq!(s.stack.len(), 2);
        let s = resolve_top(&s);
        assert_eq!(s.stack.len(), 2, "the copy above the ability");
        assert_eq!(s.stack[1].x, x);
    }
    let bomb = bf(&s, P0, &PYRITE_SPELLBOMB);
    let s = activate(
        &s,
        P0,
        bomb,
        ability_index(&s, bomb, "2 damage"),
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1);
}
