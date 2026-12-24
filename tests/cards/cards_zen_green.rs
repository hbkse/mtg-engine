//! Behaviour tests for the green Zendikar (ZEN) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn snakes(s: &GameState) -> usize {
    s.permanents()
        .filter(|o| o.controller == P1 && o.card.name == "Snake Token")
        .count()
}

/// P0 has the priority after its `destroyer` (targeting P1's Sol Ring)
/// resolved; P1 holds Cobra Trap with {G}.
fn after(destroyer: &OracleId, mana: ManaType, n: u32) -> GameState {
    let s = Scenario::new()
        .battlefield(P1, &[SOL_RING])
        .hand(P0, std::slice::from_ref(destroyer))
        .mana(P0, mana, n)
        .hand(P1, &[COBRA_TRAP])
        .mana(P1, ManaType::Green, 1)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        destroyer,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap()
}

fn trap(s: &GameState) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P1, &COBRA_TRAP).unwrap();
    cast_from(
        s,
        P1,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Printed),
            ..Payment::from_pool()
        },
    )
}

/// Cobra Trap: "If a noncreature permanent under your control was
/// destroyed this turn by a spell or ability an opponent controlled, you
/// may pay {G} rather than pay this spell's mana cost. Create four 1/1
/// green Snake creature tokens."
#[test]
fn cobra_trap_costs_g_after_an_opponent_destroys_your_artifact() {
    let s = after(&SHATTER, ManaType::Red, 2);
    let s = resolve_top(&trap(&s).unwrap());
    assert_eq!(snakes(&s), 4);
}

/// Cobra Trap ruling: "A spell or ability destroys a permanent only if
/// that spell or ability specifically contains the word 'destroy' in its
/// text": exiling it doesn't meet the condition.
#[test]
fn cobra_trap_needs_a_destruction() {
    let s = after(&REVOKE_EXISTENCE, ManaType::White, 2);
    assert!(trap(&s).is_err());
}

// ----- Baloth Cage Trap to Khalni Heart Expedition -----

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn counters(s: &GameState, id: ObjectId, name: &str) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::Named(name.into()))
        .copied()
        .unwrap_or(0)
}

/// Baloth Cage Trap: {1}{G} if an opponent had an artifact enter this turn;
/// creates a 4/4 Beast. It can always be cast for its normal cost.
#[test]
fn baloth_cage_trap_checks_for_an_opponents_artifact() {
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    };
    let setup = |artifact: bool| {
        let mut sc = Scenario::new()
            .active_player(P1)
            .hand(P0, &[BALOTH_CAGE_TRAP])
            .mana(P0, ManaType::Green, 2);
        if artifact {
            sc = sc.hand(P1, &[SOL_RING]).mana(P1, ManaType::Colorless, 1);
        }
        sc.build()
    };
    let s = setup(true);
    let s = resolve_top(&cast(&s, P1, &SOL_RING, vec![], Payment::from_pool()));
    let s = act(&s, GameAction::pass(P1));
    let id = s.find_in_hand(P0, &BALOTH_CAGE_TRAP).unwrap();
    let s = resolve_top(&cast_from(&s, P0, id, vec![], alt.clone()).unwrap());
    let beast = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Beast Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!((s.power(beast), s.toughness(beast)), (Some(4), Some(4)));

    let s = setup(false);
    let s = act(&s, GameAction::pass(P1));
    let id = s.find_in_hand(P0, &BALOTH_CAGE_TRAP).unwrap();
    assert!(cast_from(&s, P0, id, vec![], alt).is_err());
    // The full cost always works.
    let s = Scenario::new()
        .hand(P0, &[BALOTH_CAGE_TRAP])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BALOTH_CAGE_TRAP,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.permanents().any(|o| o.card.name == "Beast Token"));
}

/// Baloth Woodcrasher: landfall +4/+4 and trample.
#[test]
fn baloth_woodcrasher_grows_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[BALOTH_WOODCRASHER])
        .hand(P0, &[FOREST])
        .build();
    let id = bf(&s, P0, &BALOTH_WOODCRASHER);
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    assert_eq!((s.power(id), s.toughness(id)), (Some(8), Some(8)));
    assert!(s.has_keyword(id, Keyword::Trample));
}

/// Beast Hunt: reveal the top three; creature cards to hand, the rest to the
/// graveyard.
#[test]
fn beast_hunt_sorts_the_top_three() {
    let s = Scenario::new()
        .hand(P0, &[BEAST_HUNT])
        .library(P0, &[GRIZZLY_BEARS, SHOCK, HILL_GIANT, FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAST_HUNT, vec![], Payment::from_pool()));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Beastmaster Ascension: a quest counter (optional) for each attacking creature;
/// seven or more give creatures you control +5/+5.
#[test]
fn beastmaster_ascension_grows_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[BEASTMASTER_ASCENSION, GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let asc = bf(&s, P0, &BEASTMASTER_ASCENSION);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears, giant], P1);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(counters(&s, asc, "quest"), 2);
    assert_eq!(s.power(bears), Some(2), "fewer than seven");

    let s = Scenario::new()
        .battlefield(P0, &[BEASTMASTER_ASCENSION, GRIZZLY_BEARS])
        .counters(
            P0,
            &BEASTMASTER_ASCENSION,
            CounterKind::Named("quest".into()),
            7,
        )
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(7), Some(7)));
    assert_eq!(s.power(giant), Some(3), "only your creatures");
}

/// Frontier Guide: {3}{G}, {T}: a basic land onto the battlefield tapped.
#[test]
fn frontier_guide_ramps() {
    let s = Scenario::new()
        .battlefield(P0, &[FRONTIER_GUIDE])
        .library(P0, &[COMMAND_TOWER, MOUNTAIN, FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let guide = bf(&s, P0, &FRONTIER_GUIDE);
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let i = ability_index(&s, guide, "basic land");
    let s = resolve_top(&activate(&s, P0, guide, i, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![mountain]);
    let land = bf(&s, P0, &MOUNTAIN);
    assert!(s.object(land).unwrap().tapped);
}

/// Gigantiform: base 8/8 with trample; kicked, it can fetch a second one.
#[test]
fn gigantiform_makes_a_creature_huge() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GIGANTIFORM])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIGANTIFORM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(8), Some(8)));
    assert!(s.has_keyword(bears, Keyword::Trample));

    // Kicked: search for another Gigantiform.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[GIGANTIFORM])
        .library(P0, &[FOREST, GIGANTIFORM])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let second = find_in_library(&s, P0, &GIGANTIFORM).unwrap();
    let kicked = Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIGANTIFORM,
        vec![Target::Object(bears)],
        kicked,
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![second]);
    let s = match s.pending.clone() {
        Some(Decision::ChooseEnchanted { .. }) => choose(&s, P0, vec![giant]),
        _ => s,
    };
    assert_eq!(s.power(bears), Some(8));
    assert_eq!(s.power(giant), Some(8));
}

/// Grazing Gladehart: landfall, you may gain 2 life.
#[test]
fn grazing_gladehart_gains_life_on_landfall() {
    for (answer, life) in [(1, 22), (0, 20)] {
        let s = Scenario::new()
            .battlefield(P0, &[GRAZING_GLADEHART])
            .hand(P0, &[FOREST])
            .build();
        let s = play_land(&s, P0, &FOREST);
        let s = resolve_top(&s);
        let s = option(&s, P0, answer);
        assert_eq!(s.player(P0).life, life);
    }
}

/// Greenweaver Druid: {T}: add {G}{G}.
#[test]
fn greenweaver_druid_makes_two_green() {
    let s = Scenario::new()
        .battlefield(P0, &[GREENWEAVER_DRUID])
        .build();
    let druid = bf(&s, P0, &GREENWEAVER_DRUID);
    let s = activate_for_mana(&s, P0, druid, 0, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
}

/// Harrow: sacrifice a land as you cast it; two basic lands come in untapped.
#[test]
fn harrow_trades_a_land_for_two() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, SWAMP])
        .hand(P0, &[HARROW])
        .library(P0, &[MOUNTAIN, PLAINS, ISLAND, COMMAND_TOWER])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let swamp = bf(&s, P0, &SWAMP);
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let id = s.find_in_hand(P0, &HARROW).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            id,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(swamp)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let s = choose(&s, P0, vec![mountain, plains]);
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
    assert!(!s.object(bf(&s, P0, &MOUNTAIN)).unwrap().tapped);
    assert!(s.find_on_battlefield(P0, &PLAINS).is_some());

    // No land to sacrifice: it can't be cast.
    let s = Scenario::new()
        .hand(P0, &[HARROW])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    assert!(try_cast(&s, P0, &HARROW, vec![], Payment::from_pool()).is_err());
}

/// Joraga Bard: when it or another Ally enters, Allies you control may gain
/// vigilance until end of turn.
#[test]
fn joraga_bard_gives_allies_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[TUKTUK_GRUNTS, GRIZZLY_BEARS])
        .hand(P0, &[JORAGA_BARD])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let grunts = bf(&s, P0, &TUKTUK_GRUNTS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &JORAGA_BARD, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.has_keyword(grunts, Keyword::Vigilance));
    assert!(s.has_keyword(bf(&s, P0, &JORAGA_BARD), Keyword::Vigilance));
    assert!(!s.has_keyword(bears, Keyword::Vigilance));
}

/// Khalni Heart Expedition: landfall quest counters; three and a sacrifice find
/// up to two basic lands, tapped.
#[test]
fn khalni_heart_expedition_ramps() {
    let s = Scenario::new()
        .battlefield(P0, &[KHALNI_HEART_EXPEDITION])
        .counters(
            P0,
            &KHALNI_HEART_EXPEDITION,
            CounterKind::Named("quest".into()),
            3,
        )
        .library(P0, &[MOUNTAIN, PLAINS, COMMAND_TOWER])
        .build();
    let exp = bf(&s, P0, &KHALNI_HEART_EXPEDITION);
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let i = ability_index(&s, exp, "basic land");
    let s = resolve_top(&activate(&s, P0, exp, i, vec![], Payment::default()).unwrap());
    let s = choose(&s, P0, vec![mountain, plains]);
    assert!(s.object(bf(&s, P0, &MOUNTAIN)).unwrap().tapped);
    assert!(s.object(bf(&s, P0, &PLAINS)).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &KHALNI_HEART_EXPEDITION).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[KHALNI_HEART_EXPEDITION])
        .hand(P0, &[FOREST])
        .build();
    let exp = bf(&s, P0, &KHALNI_HEART_EXPEDITION);
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(counters(&s, exp, "quest"), 1);
}

fn on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn kicked() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    }
}

/// Mold Shambler: kicked, destroys target noncreature permanent (not a
/// creature); unkicked has no trigger.
#[test]
fn mold_shambler_kicked_destroys_a_noncreature() {
    let s = Scenario::new()
        .battlefield(P1, &[LEONIN_SCIMITAR, GRIZZLY_BEARS, FOREST])
        .hand(P0, &[MOLD_SHAMBLER])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let sword = on_battlefield(&s, P1, &LEONIN_SCIMITAR);
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(&s, P0, &MOLD_SHAMBLER, vec![], kicked()));
    assert!(
        apply(
            &t,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let t = settle(&choose_targets(&t, P0, vec![Target::Object(sword)]));
    assert!(t.find_on_battlefield(P1, &LEONIN_SCIMITAR).is_none());
    assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let t = resolve_top(&cast(&s, P0, &MOLD_SHAMBLER, vec![], Payment::from_pool()));
    assert!(t.pending.is_none() && t.stack.is_empty());
    assert!(t.find_on_battlefield(P1, &LEONIN_SCIMITAR).is_some());
}

/// Nissa Revane: +1 fetches Nissa's Chosen; +1 gains 2 life per Elf (even
/// with none); -7 fetches any number of Elf creature cards.
#[test]
fn nissa_revane_abilities() {
    let named = |s: &GameState, name: &str| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == name)
            .count()
    };
    let setup = |extra: &[OracleId], with_elf_on_bf: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[NISSA_REVANE])
            .battlefield(P0, extra)
            .library(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES, FOREST])
            .library(P0, &[NISSAS_CHOSEN]);
        if with_elf_on_bf {
            sc = sc.battlefield(P0, &[NISSAS_CHOSEN]);
        }
        sc.build()
    };
    let s = setup(&[], false);
    let n = on_battlefield(&s, P0, &NISSA_REVANE);
    let t = settle(&activate(&s, P0, n, 0, vec![], Payment::default()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the search, got {:?}", t.pending);
    };
    // Only the card with that name.
    assert_eq!(candidates.len(), 1);
    let t = choose(&t, P0, candidates);
    assert_eq!(named(&t, "Nissa's Chosen"), 1);
    assert_eq!(t.object(n).unwrap().counter(&CounterKind::Loyalty), 3);
    // Life per Elf: none, then two Elves.
    let t = settle(&activate(&s, P0, n, 1, vec![], Payment::default()).unwrap());
    assert_eq!(t.player(P0).life, 20);
    let s = setup(&[LLANOWAR_ELVES], true);
    let n = on_battlefield(&s, P0, &NISSA_REVANE);
    let t = settle(&activate(&s, P0, n, 1, vec![], Payment::default()).unwrap());
    assert_eq!(t.player(P0).life, 24);
    // The ultimate needs seven loyalty.
    assert!(activate(&s, P0, n, 2, vec![], Payment::default()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[NISSA_REVANE])
        .counters(P0, &NISSA_REVANE, CounterKind::Loyalty, 5)
        .library(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES, FOREST, NISSAS_CHOSEN])
        .build();
    let n = on_battlefield(&s, P0, &NISSA_REVANE);
    let t = settle(&activate(&s, P0, n, 2, vec![], Payment::default()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the search, got {:?}", t.pending);
    };
    assert_eq!(candidates.len(), 2);
    let t = choose(&t, P0, candidates);
    assert_eq!(named(&t, "Nissa's Chosen"), 1);
    assert!(t.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Oracle of Mul Daya: you may play lands from the top of your library (it's
/// revealed) and an additional land each turn.
#[test]
fn oracle_of_mul_daya_plays_lands_from_the_top() {
    let s = Scenario::new()
        .battlefield(P0, &[ORACLE_OF_MUL_DAYA])
        .hand(P0, &[PLAINS, SWAMP])
        .library(P0, &[FOREST, GRIZZLY_BEARS, ISLAND])
        .build();
    let top = s.player(P0).library[0];
    let t = act(&s, GameAction::play_land(P0, top).build());
    assert!(t.find_on_battlefield(P0, &FOREST).is_some());
    // The next top card isn't a land: can't be played.
    let next = t.player(P0).library[0];
    assert!(
        apply(
            &t,
            GameAction::play_land(P0, next).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // The additional land drop: a land from hand.
    let t = play_land(&t, P0, &PLAINS);
    assert!(t.find_on_battlefield(P0, &PLAINS).is_some());
    // A third land isn't allowed.
    assert!(
        apply(
            &t,
            GameAction::play_land(P0, t.find_in_hand(P0, &SWAMP).unwrap()).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Oran-Rief Recluse: reach; kicked, destroys a target creature with flying
/// (not a ground creature).
#[test]
fn oran_rief_recluse_kills_a_flier() {
    let s = Scenario::new()
        .battlefield(P1, &[CLOUDHEATH_DRAKE, GRIZZLY_BEARS])
        .hand(P0, &[ORAN_RIEF_RECLUSE])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let drake = on_battlefield(&s, P1, &CLOUDHEATH_DRAKE);
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(&s, P0, &ORAN_RIEF_RECLUSE, vec![], kicked()));
    assert!(
        apply(
            &t,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let t = settle(&choose_targets(&t, P0, vec![Target::Object(drake)]));
    assert!(t.find_on_battlefield(P1, &CLOUDHEATH_DRAKE).is_none());
    let r = on_battlefield(&t, P0, &ORAN_RIEF_RECLUSE);
    assert!(t.has_keyword(r, Keyword::Reach));
    let t = resolve_top(&cast(
        &s,
        P0,
        &ORAN_RIEF_RECLUSE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(t.pending.is_none() && t.stack.is_empty());
    assert!(t.find_on_battlefield(P1, &CLOUDHEATH_DRAKE).is_some());
}

/// Oran-Rief Survivalist: grows when it or another Ally enters.
#[test]
fn oran_rief_survivalist_grows() {
    let s = Scenario::new()
        .hand(P0, &[ORAN_RIEF_SURVIVALIST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let t = settle(&cast(
        &s,
        P0,
        &ORAN_RIEF_SURVIVALIST,
        vec![],
        Payment::from_pool(),
    ));
    let o = on_battlefield(&t, P0, &ORAN_RIEF_SURVIVALIST);
    assert_eq!(t.power(o), Some(1));
    let t = settle(&option(&t, P0, 1));
    assert_eq!((t.power(o), t.toughness(o)), (Some(2), Some(2)));
}

/// Predatory Urge: the enchanted creature gets "{T}: deal damage equal to
/// its power to target creature; that creature deals damage equal to its
/// power to this creature."
#[test]
fn predatory_urge_makes_a_fighter() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, CRAW_WURM])
        .hand(P0, &[PREDATORY_URGE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let giant = on_battlefield(&s, P0, &HILL_GIANT);
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(
        &s,
        P0,
        &PREDATORY_URGE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let i = ability_index(&t, giant, "deals damage equal to its power");
    let u = settle(
        &activate(
            &t,
            P0,
            giant,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    // 3 damage kills the 2/2; it hits back for 2.
    assert!(u.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(u.object(giant).unwrap().damage, 2);
    assert!(u.object(giant).unwrap().tapped);
    // Against a bigger creature the enchanted one dies.
    let wurm = on_battlefield(&t, P1, &CRAW_WURM);
    let u = settle(
        &activate(
            &t,
            P0,
            giant,
            i,
            vec![Target::Object(wurm)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(u.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert_eq!(u.object(wurm).unwrap().damage, 3);
}

/// Primal Bellow: +1/+1 for each Forest you control.
#[test]
fn primal_bellow_counts_forests() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST, FOREST, PLAINS])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[PRIMAL_BELLOW])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = on_battlefield(&s, P0, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(
        &s,
        P0,
        &PRIMAL_BELLOW,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(4), Some(4)));
}

/// Quest for the Gemblades: a quest counter (may) when your creature deals
/// combat damage to a creature; remove it and sacrifice: four +1/+1
/// counters on a creature.
#[test]
fn quest_for_the_gemblades_pumps_a_creature() {
    let quest = CounterKind::Named("quest".into());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[QUEST_FOR_THE_GEMBLADES, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let q = on_battlefield(&s, P0, &QUEST_FOR_THE_GEMBLADES);
    let giant = on_battlefield(&s, P0, &HILL_GIANT);
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    let t = advance_until(&attack(&s, P0, &[giant], P1), |s| {
        s.turn.step == Step::DeclareBlockers
    });
    let t = block(&t, P1, bears, giant);
    let t = advance_until(&t, |s| !s.stack.is_empty());
    let t = settle(&t);
    let t = settle(&option(&t, P0, 1));
    assert_eq!(t.object(q).unwrap().counter(&quest), 1);
    // Activation: counter + sacrifice, four counters on a creature.
    let i = ability_index(&t, q, "four +1/+1");
    let u = settle(
        &activate(
            &t,
            P0,
            q,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(
        u.object(giant)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        4
    );
    assert!(
        u.find_on_battlefield(P0, &QUEST_FOR_THE_GEMBLADES)
            .is_none()
    );
    // No counter: can't activate.
    let s = Scenario::new()
        .battlefield(P0, &[QUEST_FOR_THE_GEMBLADES, HILL_GIANT])
        .build();
    let q = on_battlefield(&s, P0, &QUEST_FOR_THE_GEMBLADES);
    let giant = on_battlefield(&s, P0, &HILL_GIANT);
    let i = ability_index(&s, q, "four +1/+1");
    assert!(
        activate(
            &s,
            P0,
            q,
            i,
            vec![Target::Object(giant)],
            Payment::default()
        )
        .is_err()
    );
}

/// Relic Crush: destroy a target artifact or enchantment and up to one
/// other (a different one).
#[test]
fn relic_crush_destroys_two_different_permanents() {
    let s = Scenario::new()
        .battlefield(P1, &[LEONIN_SCIMITAR, OOZE_GARDEN, GRIZZLY_BEARS])
        .hand(P0, &[RELIC_CRUSH])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let sword = on_battlefield(&s, P1, &LEONIN_SCIMITAR);
    let garden = on_battlefield(&s, P1, &OOZE_GARDEN);
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(
        &s,
        P0,
        &RELIC_CRUSH,
        vec![Target::Object(sword), Target::Object(garden)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &LEONIN_SCIMITAR).is_none());
    assert!(t.find_on_battlefield(P1, &OOZE_GARDEN).is_none());
    // Just one target is fine.
    let t = resolve_top(&cast(
        &s,
        P0,
        &RELIC_CRUSH,
        vec![Target::Object(sword), Target::Unchosen],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &LEONIN_SCIMITAR).is_none());
    assert!(t.find_on_battlefield(P1, &OOZE_GARDEN).is_some());
    // The same object twice, or a creature, isn't allowed.
    assert!(
        try_cast(
            &s,
            P0,
            &RELIC_CRUSH,
            vec![Target::Object(sword), Target::Object(sword)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &RELIC_CRUSH,
            vec![Target::Object(sword), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Savage Silhouette: +2/+2 and "{1}{G}: Regenerate this creature."
#[test]
fn savage_silhouette_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SAVAGE_SILHOUETTE, P0, &GRIZZLY_BEARS)
        .hand(P0, &[BLAZE])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 6)
        .build();
    let bears = on_battlefield(&s, P0, &GRIZZLY_BEARS);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    let i = ability_index(&s, bears, "Regenerate");
    let t = resolve_top(&activate(&s, P0, bears, i, vec![], Payment::from_pool()).unwrap());
    // Lethal damage: regenerated instead of dying.
    let t = settle(&cast_x(
        &t,
        P0,
        &BLAZE,
        vec![Target::Object(bears)],
        5,
        Payment::from_pool(),
    ));
    let t = act(&t, GameAction::pass(P0));
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(t.object(bears).unwrap().tapped);
    assert_eq!(t.object(bears).unwrap().damage, 0);
}

/// Scute Mob: with five or more lands at your upkeep it gets four counters.
#[test]
fn scute_mob_grows_with_five_lands() {
    for (lands, counters) in [(4usize, 0u32), (5, 4)] {
        let all = [FOREST, FOREST, FOREST, FOREST, FOREST];
        let s = Scenario::new()
            .battlefield(P0, &[SCUTE_MOB])
            .battlefield(P0, &all[..lands])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let m = on_battlefield(&s, P0, &SCUTE_MOB);
        let turn = s.turn.number;
        let t = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
        });
        let t = settle(&t);
        assert_eq!(
            t.object(m).unwrap().counter(&CounterKind::PlusOnePlusOne),
            counters,
            "{lands} lands"
        );
    }
}

/// Scythe Tiger: shroud; when it enters sacrifice it unless you sacrifice a
/// land.
#[test]
fn scythe_tiger_costs_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[SCYTHE_TIGER])
        .mana(P0, ManaType::Green, 1)
        .build();
    let forest = on_battlefield(&s, P0, &FOREST);
    let t = settle(&cast(&s, P0, &SCYTHE_TIGER, vec![], Payment::from_pool()));
    let t = choose(&t, P0, vec![forest]);
    let tiger = on_battlefield(&t, P0, &SCYTHE_TIGER);
    assert!(t.has_keyword(tiger, Keyword::Shroud));
    assert!(t.find_on_battlefield(P0, &FOREST).is_none());
    // Declined: the Tiger is sacrificed instead, the land stays.
    let t = settle(&cast(&s, P0, &SCYTHE_TIGER, vec![], Payment::from_pool()));
    let t = settle(&choose(&t, P0, vec![]));
    assert!(t.find_on_battlefield(P0, &SCYTHE_TIGER).is_none());
    assert!(t.find_on_battlefield(P0, &FOREST).is_some());
    // No land at all: it dies.
    let s = Scenario::new()
        .hand(P0, &[SCYTHE_TIGER])
        .mana(P0, ManaType::Green, 1)
        .build();
    let t = settle(&cast(&s, P0, &SCYTHE_TIGER, vec![], Payment::from_pool()));
    let t = if t.pending.is_some() {
        settle(&choose(&t, P0, vec![]))
    } else {
        t
    };
    assert!(t.find_on_battlefield(P0, &SCYTHE_TIGER).is_none());
}

/// Summoning Trap: {0} only if an opponent countered a creature spell you
/// cast this turn; look at seven cards, put a creature onto the battlefield.
#[test]
fn summoning_trap_after_a_counterspell() {
    let setup = |counter: bool| {
        let s = Scenario::new()
            .hand(P0, &[GRIZZLY_BEARS, SUMMONING_TRAP])
            .hand(P1, &[SUMMONERS_BANE])
            .library(
                P0,
                &[
                    FOREST, HILL_GIANT, ISLAND, SWAMP, PLAINS, MOUNTAIN, FOREST, CRAW_WURM,
                ],
            )
            .mana(P0, ManaType::Green, 2)
            .mana(P1, ManaType::Blue, 2)
            .mana(P1, ManaType::Colorless, 2)
            .build();
        let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        if !counter {
            return resolve_stack(&s);
        }
        let bears = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P0));
        let s = cast(
            &s,
            P1,
            &SUMMONERS_BANE,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        );
        resolve_stack(&s)
    };
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    };
    // Resolved normally: no discount.
    let s = setup(false);
    assert!(try_cast(&s, P0, &SUMMONING_TRAP, vec![], alt.clone()).is_err());
    let s = setup(true);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let t = resolve_top(&try_cast(&s, P0, &SUMMONING_TRAP, vec![], alt).expect("free"));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the choice, got {:?}", t.pending);
    };
    // Only creature cards among the top seven: Hill Giant (the Wurm is eighth).
    assert_eq!(candidates.len(), 1);
    let t = choose(&t, P0, candidates);
    let mut t = t;
    while let Some(Decision::EffectChoice {
        choice: EffectChoice::OrderCards { cards, .. },
        ..
    }) = t.pending.clone()
    {
        t = choose(&t, P0, cards);
    }
    assert!(t.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert_eq!(t.player(P0).library.len(), 7);
}

/// Tajuru Archer: when it or another Ally enters it may deal damage equal
/// to your Allies to a target creature with flying.
#[test]
fn tajuru_archer_shoots_fliers() {
    let run = |allies: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, allies)
            .battlefield(P1, &[CLOUDHEATH_DRAKE])
            .hand(P0, &[TAJURU_ARCHER])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let drake = on_battlefield(&s, P1, &CLOUDHEATH_DRAKE);
        let mut t = resolve_top(&cast(&s, P0, &TAJURU_ARCHER, vec![], Payment::from_pool()));
        for _ in 0..8 {
            t = match t.pending.clone() {
                Some(Decision::TriggerTargets { player, .. }) => {
                    choose_targets(&t, player, vec![Target::Object(drake)])
                }
                Some(Decision::EffectChoice {
                    choice: EffectChoice::Optional { text, .. },
                    player,
                    ..
                }) => {
                    let yes = text.as_deref().is_some_and(|x| x.contains("damage"));
                    option(&t, player, usize::from(yes))
                }
                None if !t.stack.is_empty() => resolve_top(&t),
                _ => break,
            };
        }
        t.object(drake).map(|o| o.damage)
    };
    // One Ally: 1 damage; two Allies (with Umara Raptor): 2.
    assert_eq!(run(&[]), Some(1));
    assert_eq!(run(&[UMARA_RAPTOR]), Some(2));
}

/// Tanglesap: prevents all combat damage dealt this turn by creatures
/// without trample (the trampler's damage still goes through).
#[test]
fn tanglesap_lets_only_tramplers_through() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, RHOX_CHARGER])
        .hand(P0, &[TANGLESAP])
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = on_battlefield(&s, P0, &GRIZZLY_BEARS);
    let rhox = on_battlefield(&s, P0, &RHOX_CHARGER);
    let t = resolve_top(&cast(&s, P0, &TANGLESAP, vec![], Payment::from_pool()));
    let t = attack(&to_declare_attackers(&t), P0, &[bears, rhox], P1);
    let t = advance_until(&t, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(t.player(P1).life, 17);
}

/// Timbermaw Larva: +1/+1 for each Forest you control when it attacks.
#[test]
fn timbermaw_larva_grows_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TIMBERMAW_LARVA, FOREST, FOREST, PLAINS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let l = on_battlefield(&s, P0, &TIMBERMAW_LARVA);
    let t = settle(&attack(&s, P0, &[l], P1));
    assert_eq!((t.power(l), t.toughness(l)), (Some(4), Some(4)));
    let t = advance_until(&t, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(t.player(P1).life, 16);
}

/// Turntimber Basilisk: deathtouch; landfall lets you make a target creature
/// block it if able.
#[test]
fn turntimber_basilisk_forces_a_block() {
    let s = Scenario::new()
        .battlefield(P0, &[TURNTIMBER_BASILISK])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let b = on_battlefield(&s, P0, &TURNTIMBER_BASILISK);
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    assert!(s.has_keyword(b, Keyword::Deathtouch));
    let t = play_land(&s, P0, &FOREST);
    let t = choose_targets(&t, P0, vec![Target::Object(bears)]);
    let t = settle(&t);
    let t = settle(&option(&t, P0, 1));
    let t = advance_until(&attack(&to_declare_attackers(&t), P0, &[b], P1), |s| {
        s.turn.step == Step::DeclareBlockers
    });
    // The Bears must block: no block is refused, blocking is fine.
    assert!(try_declare_blocks(&t, P1, &[]).is_err());
    assert!(try_declare_blocks(&t, P1, &[(bears, b)]).is_ok());
    // Declined: no requirement.
    let t = play_land(&s, P0, &FOREST);
    let t = choose_targets(&t, P0, vec![Target::Object(bears)]);
    let t = settle(&t);
    let t = settle(&option(&t, P0, 0));
    let t = advance_until(&attack(&to_declare_attackers(&t), P0, &[b], P1), |s| {
        s.turn.step == Step::DeclareBlockers
    });
    assert!(try_declare_blocks(&t, P1, &[]).is_ok());
}

/// Turntimber Ranger: whenever it or another Ally enters you may make a
/// 2/2 Wolf; if you do, it gets a +1/+1 counter.
#[test]
fn turntimber_ranger_makes_wolves() {
    let s = Scenario::new()
        .hand(P0, &[TURNTIMBER_RANGER])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let t = settle(&cast(
        &s,
        P0,
        &TURNTIMBER_RANGER,
        vec![],
        Payment::from_pool(),
    ));
    let r = on_battlefield(&t, P0, &TURNTIMBER_RANGER);
    let t = settle(&option(&t, P0, 1));
    let wolves: Vec<ObjectId> = t
        .permanents()
        .filter(|o| o.card.name == "Wolf Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(wolves.len(), 1);
    assert_eq!(
        (t.power(wolves[0]), t.toughness(wolves[0])),
        (Some(2), Some(2))
    );
    assert_eq!((t.power(r), t.toughness(r)), (Some(3), Some(3)));
    let t = settle(&option(
        &settle(&cast(
            &s,
            P0,
            &TURNTIMBER_RANGER,
            vec![],
            Payment::from_pool(),
        )),
        P0,
        0,
    ));
    assert!(t.permanents().all(|o| o.card.name != "Wolf Token"));
    assert_eq!(t.power(on_battlefield(&t, P0, &TURNTIMBER_RANGER)), Some(2));
}

/// Zendikar Farguide: forestwalk.
#[test]
fn zendikar_farguide_has_forestwalk() {
    let run = |theirs: OracleId| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[ZENDIKAR_FARGUIDE])
            .battlefield(P1, &[GRIZZLY_BEARS, theirs])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let g = on_battlefield(&s, P0, &ZENDIKAR_FARGUIDE);
        let b = on_battlefield(&s, P1, &GRIZZLY_BEARS);
        let t = advance_until(&attack(&s, P0, &[g], P1), |s| {
            s.turn.step == Step::DeclareBlockers
        });
        try_declare_blocks(&t, P1, &[(b, g)]).is_err()
    };
    assert!(run(FOREST));
    assert!(!run(ISLAND));
}

// ----- Nissa's Chosen ----------------------------------------------------------

/// Nissa's Chosen: dying, it goes to the bottom of its owner's library
/// instead; discarded from a hand it isn't dying, so it goes to the
/// graveyard (rules 614.1a, 700.4).
#[test]
fn nissas_chosen_goes_to_the_bottom_instead_of_dying() {
    let s = Scenario::new()
        .battlefield(P1, &[NISSAS_CHOSEN])
        .library(P1, &[FOREST, FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let chosen = on_battlefield(&s, P1, &NISSAS_CHOSEN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(chosen)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &NISSAS_CHOSEN).is_none());
    let bottom = *s.player(P1).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Nissa's Chosen");
    // Discarded: to the graveyard.
    let s = Scenario::new()
        .hand(P1, &[NISSAS_CHOSEN])
        .hand(P0, &[MIND_ROT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIND_ROT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &NISSAS_CHOSEN).is_some());
}

// ----- Vines of Vastwood -------------------------------------------------------

/// Vines of Vastwood: the creature can't be the target of spells the
/// caster's opponents control this turn (the caster's own still can);
/// kicked, it also gets +4/+4.
#[test]
fn vines_of_vastwood_shields_one_creature_from_opponents() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .hand(P0, &[VINES_OF_VASTWOOD, GIANT_GROWTH])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = on_battlefield(&s, P0, &GRIZZLY_BEARS);
    let elves = on_battlefield(&s, P0, &LLANOWAR_ELVES);
    let t = resolve_top(&cast(
        &s,
        P0,
        &VINES_OF_VASTWOOD,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(t.power(bears), Some(2), "not kicked");
    let p1 = act(&t, GameAction::pass(P0));
    let bolt = |target| {
        try_cast(
            &p1,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert!(bolt(bears).is_err());
    assert!(bolt(elves).is_ok(), "only the chosen creature");
    assert!(
        try_cast(
            &t,
            P0,
            &GIANT_GROWTH,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_ok(),
        "its caster still can"
    );
    // Kicked: +4/+4 too.
    let kicked = Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    };
    let t = resolve_top(&cast(
        &s,
        P0,
        &VINES_OF_VASTWOOD,
        vec![Target::Object(bears)],
        kicked,
    ));
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(6), Some(6)));
}
