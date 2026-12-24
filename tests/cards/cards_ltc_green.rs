//! The Lord of the Rings Commander (LTC) green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The player's tokens of that name (rule 111.4: "Food Token").
fn tokens(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == format!("{name} Token"))
        .collect()
}

/// A free instant: you gain N life.
fn gain(n: i32) -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-gain"), "Gain", "{0}")
        .spell(vec![], Effect::gain_life(n))
}

fn gain_life(s: &GameState, player: PlayerId) -> GameState {
    settle(&cast(
        s,
        player,
        &OracleId::new("test-gain"),
        vec![],
        Payment::default(),
    ))
}

/// A free creature spell with these types.
fn free_creature(name: &str, types: &[&str], power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        types,
        power,
        toughness,
    )
}

fn cast_free(s: &GameState, player: PlayerId, name: &str) -> GameState {
    cast(
        s,
        player,
        &OracleId::new(format!("test-{name}")),
        vec![],
        Payment::default(),
    )
}

fn food() -> CardDefinition {
    cards::token(&cards::token_ids::FOOD).unwrap()
}

/// Arwen, Weaver of Hope: your other creatures enter with counters equal to
/// her toughness as they enter; not herself, nor an opponent's.
#[test]
fn arwen_weaver_of_hope_gives_counters_equal_to_her_toughness() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[ARWEN_WEAVER_OF_HOPE, GIANT_GROWTH])
        .card_in_hand(P0, free_creature("One", &["Elf"], 1, 1))
        .card_in_hand(P0, free_creature("Two", &["Elf"], 1, 1))
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ARWEN_WEAVER_OF_HOPE,
        vec![],
        Payment::from_pool(),
    ));
    let arwen = bf(&s, P0, &ARWEN_WEAVER_OF_HOPE);
    assert_eq!(plus_ones(&s, arwen), 0);
    let s = settle(&cast_free(&s, P0, "One"));
    assert_eq!(plus_ones(&s, bf(&s, P0, &OracleId::new("test-One"))), 1);
    let s = settle(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![obj(arwen)],
        Payment::from_pool(),
    ));
    let s = settle(&cast_free(&s, P0, "Two"));
    assert_eq!(plus_ones(&s, bf(&s, P0, &OracleId::new("test-Two"))), 4);

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ARWEN_WEAVER_OF_HOPE])
        .card_in_hand(P1, free_creature("Theirs", &["Elf"], 1, 1))
        .build();
    let s = settle(&cast_free(&s, P1, "Theirs"));
    assert_eq!(plus_ones(&s, bf(&s, P1, &OracleId::new("test-Theirs"))), 0);
}

/// Assemble the Entmoot: three tapped X/X Treefolk with reach counters, X
/// the life you gained this turn, whatever you lost.
#[test]
fn assemble_the_entmoot_makes_treefolk_as_big_as_the_life_gained() {
    let lose = CardDefinition::instant(OracleId::new("test-lose"), "Lose", "{0}").spell(
        vec![],
        Effect::LoseLife {
            player: PlayerRef::Controller,
            amount: Amount::Fixed(3),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[ASSEMBLE_THE_ENTMOOT, BEAR_CUB])
        .card_in_hand(P0, gain(3))
        .card_in_hand(P0, lose)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(cub, Keyword::Reach));
    let none = settle(&use_ability(&s, P0, &ASSEMBLE_THE_ENTMOOT, "Create three", vec![]).unwrap());
    assert!(tokens(&none, P0, "Treefolk").is_empty(), "0/0s die");
    let s = gain_life(&s, P0);
    let s = settle(&cast(
        &s,
        P0,
        &OracleId::new("test-lose"),
        vec![],
        Payment::default(),
    ));
    let s = settle(&use_ability(&s, P0, &ASSEMBLE_THE_ENTMOOT, "Create three", vec![]).unwrap());
    let trees = tokens(&s, P0, "Treefolk");
    assert_eq!(trees.len(), 3);
    for t in trees {
        assert_eq!(pt(&s, t), (3, 3));
        assert!(s.object(t).unwrap().tapped);
        assert!(s.has_keyword(t, Keyword::Reach), "from its counter");
    }
    assert!(!s.has_keyword(cub, Keyword::Reach));
    assert!(s.find_in_graveyard(P0, &ASSEMBLE_THE_ENTMOOT).is_some());
}

/// Feasting Hobbit: "Devour Food 3", any number of your Foods (a creature
/// that isn't one can't be sacrificed); smaller creatures can't block it.
#[test]
fn feasting_hobbit_devours_food() {
    let start = || {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[FEASTING_HOBBIT])
            .battlefield(P0, &[TOUGH_COOKIE, BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
            .permanent(P0, food())
            .permanent(P1, food())
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        resolve_top(&cast(
            &s,
            P0,
            &FEASTING_HOBBIT,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = start();
    let Some(Decision::EnterSacrificing { candidates, .. }) = s.pending.clone() else {
        panic!("expected devour's choice, got {:?}", s.pending);
    };
    let mut offered = candidates;
    offered.sort();
    let mut foods = vec![bf(&s, P0, &TOUGH_COOKIE), tokens(&s, P0, "Food")[0]];
    foods.sort();
    assert_eq!(offered, foods);
    let none = settle(&choose(&s, P0, vec![]));
    assert_eq!(pt(&none, bf(&none, P0, &FEASTING_HOBBIT)), (2, 2));
    let one = settle(&choose(&s, P0, tokens(&s, P0, "Food")));
    let hobbit = bf(&one, P0, &FEASTING_HOBBIT);
    assert_eq!((pt(&one, hobbit), plus_ones(&one, hobbit)), ((5, 5), 3));
    let both = settle(&choose(&s, P0, foods));
    let hobbit = bf(&both, P0, &FEASTING_HOBBIT);
    assert_eq!(pt(&both, hobbit), (8, 8));

    // Power 5: a 3/3 and a 4/4 can't block it; one with equal power can.
    let one = advance_until(&one, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let hobbit = bf(&one, P0, &FEASTING_HOBBIT);
    let (giant, angel) = (bf(&one, P1, &HILL_GIANT), bf(&one, P1, &SERRA_ANGEL));
    assert!(one.cant_be_blocked_by(hobbit, giant) && one.cant_be_blocked_by(hobbit, angel));
    let none = advance_until(&none, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let hobbit = bf(&none, P0, &FEASTING_HOBBIT);
    assert!(!none.cant_be_blocked_by(hobbit, bf(&none, P1, &HILL_GIANT)));
}

/// Galadhrim Ambush: an Elf Warrior for each attacking creature, whoever
/// attacks, and only Elves deal combat damage this turn.
#[test]
fn galadhrim_ambush_makes_elves_and_stops_the_rest() {
    let s = plenty(Scenario::new(), P0)
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, BEAR_CUB])
        .hand(P0, &[GALADHRIM_AMBUSH])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = attack(&s, P1, &[giant, bears, elves], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &GALADHRIM_AMBUSH,
        vec![],
        Payment::tap(&forests),
    ));
    let warriors = tokens(&s, P0, "Elf Warrior");
    assert_eq!(warriors.len(), 3);
    let s = to_declare_blockers(&s);
    // An Elf blocks the Bears and deals its damage; the Bears deal none, nor
    // does the Hill Giant. Llanowar Elves do.
    let s = block(&s, P0, warriors[0], bears);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 19);
    assert!(s.object(warriors[0]).is_some());
    assert_eq!(s.object(bears).unwrap().damage, 1);
}

/// Haldir, Lórien Lieutenant enters with X counters; {5}{G} gives your other
/// Elves vigilance and +1/+1 for each until end of turn.
#[test]
fn haldir_lorien_lieutenant_leads_the_elves() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[HALDIR_LORIEN_LIEUTENANT])
        .battlefield(P0, &[LLANOWAR_ELVES, BEAR_CUB])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .unknown_library(P1, 3)
        .build();
    let s = settle(&cast_x(
        &s,
        P0,
        &HALDIR_LORIEN_LIEUTENANT,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let haldir = bf(&s, P0, &HALDIR_LORIEN_LIEUTENANT);
    assert_eq!(pt(&s, haldir), (3, 3));
    assert!(s.has_keyword(haldir, Keyword::Vigilance));
    let s = settle(
        &use_ability(
            &s,
            P0,
            &HALDIR_LORIEN_LIEUTENANT,
            "Until end of turn",
            vec![],
        )
        .unwrap(),
    );
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    assert_eq!(pt(&s, elves), (4, 4));
    assert!(s.has_keyword(elves, Keyword::Vigilance));
    assert_eq!(pt(&s, haldir), (3, 3), "others only");
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &LLANOWAR_ELVES)), (1, 1));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(pt(&s, elves), (1, 1));
    assert!(!s.has_keyword(elves, Keyword::Vigilance));
}

/// Haldir's ability uses the counters he last had if he's gone (608.2h).
#[test]
fn haldir_lorien_lieutenant_remembered_after_leaving() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P0, &[HALDIR_LORIEN_LIEUTENANT])
        .counters(
            P0,
            &HALDIR_LORIEN_LIEUTENANT,
            CounterKind::PlusOnePlusOne,
            2,
        )
        .hand(P1, &[MURDER])
        .build();
    let haldir = bf(&s, P0, &HALDIR_LORIEN_LIEUTENANT);
    let s = use_ability(
        &s,
        P0,
        &HALDIR_LORIEN_LIEUTENANT,
        "Until end of turn",
        vec![],
    )
    .unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &MURDER,
        vec![obj(haldir)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &HALDIR_LORIEN_LIEUTENANT).is_some());
    assert_eq!(pt(&s, bf(&s, P0, &LLANOWAR_ELVES)), (3, 3));
}

/// Legolas Greenleaf: not blocked by power 2 or less; a counter for another
/// legendary creature of yours; a card when he connects.
#[test]
fn legolas_greenleaf_evades_grows_and_draws() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LEGOLAS_GREENLEAF])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[ISAMARU_HOUND_OF_KONDA, SAVANNAH_LIONS])
        .unknown_library(P0, 3)
        .build();
    let legolas = bf(&s, P0, &LEGOLAS_GREENLEAF);
    assert!(s.has_keyword(legolas, Keyword::Reach));
    let s = settle(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert_eq!(plus_ones(&s, legolas), 0);
    let s = settle(&cast(
        &s,
        P0,
        &ISAMARU_HOUND_OF_KONDA,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(plus_ones(&s, legolas), 1);
    let s = attack(&to_declare_attackers(&s), P0, &[legolas], P1);
    let s = to_declare_blockers(&s);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(try_declare_blocks(&s, P1, &[(bears, legolas)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, legolas)]).is_ok());
    let hand = s.player(P0).hand.len();
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Legolas Greenleaf's ruling: entering at the same time as another
/// legendary creature of yours triggers.
#[test]
fn legolas_greenleaf_sees_one_entering_with_him() {
    let both = CardDefinition::sorcery(OracleId::new("test-both"), "Both", "{0}").spell(
        vec![],
        Effect::put_onto_battlefield(Objects::Matching(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Creature)
                .you_own(),
        )),
    );
    let s = Scenario::new()
        .graveyard(P0, &[LEGOLAS_GREENLEAF, ISAMARU_HOUND_OF_KONDA])
        .card_in_hand(P0, both)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &OracleId::new("test-both"),
        vec![],
        Payment::default(),
    ));
    assert_eq!(plus_ones(&s, bf(&s, P0, &LEGOLAS_GREENLEAF)), 1);
}

/// Mirkwood Elk: entering or attacking, it returns an Elf card and you gain
/// life equal to that card's power (0 for one without power).
#[test]
fn mirkwood_elk_returns_an_elf_and_gains_its_power() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MIRKWOOD_ELK])
        .graveyard(P0, &[HALDIR_LORIEN_LIEUTENANT, IMPERIOUS_PERFECT, BEAR_CUB])
        .graveyard(P1, &[LLANOWAR_ELVES])
        .build();
    let s = resolve_top(&cast(&s, P0, &MIRKWOOD_ELK, vec![], Payment::from_pool()));
    let perfect = s.find_in_graveyard(P0, &IMPERIOUS_PERFECT).unwrap();
    for (p, bad) in [(P0, BEAR_CUB), (P1, LLANOWAR_ELVES)] {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(s.find_in_graveyard(p, &bad).unwrap())],
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let s = settle(&choose_targets(&s, P0, vec![obj(perfect)]));
    assert!(s.find_in_hand(P0, &IMPERIOUS_PERFECT).is_some());
    assert_eq!(s.player(P0).life, 22);

    // Attacking; an Elf card without power (a kindred spell).
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MIRKWOOD_ELK])
        .graveyard(P0, &[HUNTING_TRIAD])
        .build();
    let elk = bf(&s, P0, &MIRKWOOD_ELK);
    let triad = s.find_in_graveyard(P0, &HUNTING_TRIAD).unwrap();
    let mut s = attack(&s, P0, &[elk], P1);
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![obj(triad)]);
    }
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &HUNTING_TRIAD).is_some());
    assert_eq!(s.player(P0).life, 20);
}

/// Motivated Pony: attacking creatures get +1/+1; after a Food entered under
/// your control this turn, they untap and get +2/+2 more.
#[test]
fn motivated_pony_charges_harder_after_a_meal() {
    let bake = |who: PlayerRef| {
        CardDefinition::instant(OracleId::new("test-bake"), "Bake", "{0}").spell(
            vec![],
            Effect::create_tokens_for(who, food(), Amount::Fixed(1)),
        )
    };
    let game = |bake: Option<CardDefinition>| {
        let mut s = Scenario::new()
            .battlefield(P0, &[MOTIVATED_PONY, BEAR_CUB, SAVANNAH_LIONS])
            .permanent(P0, food());
        let baked = bake.is_some();
        if let Some(b) = bake {
            s = s.card_in_hand(P0, b);
        }
        let mut s = s.build();
        if baked {
            let id = OracleId::new("test-bake");
            s = settle(&cast(&s, P0, &id, vec![], Payment::default()));
        }
        let (pony, cub) = (bf(&s, P0, &MOTIVATED_PONY), bf(&s, P0, &BEAR_CUB));
        let s = to_declare_attackers(&s);
        let s = settle(&attack(&s, P0, &[pony, cub], P1));
        let lions = bf(&s, P0, &SAVANNAH_LIONS);
        assert_eq!(pt(&s, lions), (2, 1), "not attacking");
        let tapped = |id| s.object(id).unwrap().tapped;
        assert_eq!(tapped(pony), tapped(cub));
        (pt(&s, pony), pt(&s, cub), tapped(cub))
    };
    assert_eq!(game(None), ((4, 4), (3, 3), true), "a Food from before");
    assert_eq!(
        game(Some(bake(PlayerRef::EachOpponent))),
        ((4, 4), (3, 3), true),
        "theirs"
    );
    assert_eq!(
        game(Some(bake(PlayerRef::Controller))),
        ((6, 6), (5, 5), false)
    );
}

/// Prize Pig: a ribbon counter for each life gained; at three or more, all
/// of them come off and it untaps. It taps for any color.
#[test]
fn prize_pig_wins_ribbons_and_untaps() {
    let ribbons = |s: &GameState, id: ObjectId| {
        s.object(id)
            .unwrap()
            .counter(&CounterKind::Named("ribbon".into()))
    };
    let s = Scenario::new()
        .battlefield(P0, &[PRIZE_PIG])
        .card_in_hand(P0, gain(2))
        .card_in_hand(P0, gain(2))
        .card_in_hand(P0, gain(3))
        .build();
    let pig = bf(&s, P0, &PRIZE_PIG);
    let i = s
        .abilities_of(pig)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate_for_mana(&s, P0, pig, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    let s = gain_life(&s, P0);
    assert_eq!((ribbons(&s, pig), s.object(pig).unwrap().tapped), (2, true));
    let s = gain_life(&s, P0);
    assert_eq!(
        (ribbons(&s, pig), s.object(pig).unwrap().tapped),
        (0, false)
    );
    // Ruling: they're removed though it's already untapped.
    let s = gain_life(&s, P0);
    assert_eq!(
        (ribbons(&s, pig), s.object(pig).unwrap().tapped),
        (0, false)
    );
}

fn windswift(mine: OracleId, theirs: OracleId) -> GameState {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[WINDSWIFT_SLICE])
        .hand(P1, &[MURDER])
        .battlefield(P0, std::slice::from_ref(&mine))
        .battlefield(P1, std::slice::from_ref(&theirs))
        .build();
    let (a, b) = (bf(&s, P0, &mine), bf(&s, P1, &theirs));
    assert!(
        try_cast(
            &s,
            P0,
            &WINDSWIFT_SLICE,
            vec![obj(b), obj(a)],
            Payment::from_pool()
        )
        .is_err()
    );
    cast(
        &s,
        P0,
        &WINDSWIFT_SLICE,
        vec![obj(a), obj(b)],
        Payment::from_pool(),
    )
}

/// Windswift Slice: an Elf Warrior for each excess damage; deathtouch makes
/// 1 damage lethal (ruling); your creature takes none.
#[test]
fn windswift_slice_turns_excess_damage_into_elves() {
    // Serra Angel's 4 to a 2/2.
    let s = settle(&windswift(SERRA_ANGEL, GRIZZLY_BEARS));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(tokens(&s, P0, "Elf Warrior").len(), 2);
    assert_eq!(s.object(bf(&s, P0, &SERRA_ANGEL)).unwrap().damage, 0);
    // No excess: a 2/2 on a 4/4.
    let s = settle(&windswift(GRIZZLY_BEARS, SERRA_ANGEL));
    assert!(tokens(&s, P0, "Elf Warrior").is_empty());
    assert_eq!(s.object(bf(&s, P1, &SERRA_ANGEL)).unwrap().damage, 2);
    // Typhoid Rats: 1 damage, all of it lethal.
    let s = settle(&windswift(TYPHOID_RATS, SERRA_ANGEL));
    assert!(tokens(&s, P0, "Elf Warrior").is_empty());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Windswift Slice with your creature gone: no damage, no tokens (608.2b).
#[test]
fn windswift_slice_without_your_creature_deals_nothing() {
    let s = windswift(SERRA_ANGEL, GRIZZLY_BEARS);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &MURDER,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bf(&s, P1, &GRIZZLY_BEARS)).unwrap().damage, 0);
    assert!(tokens(&s, P0, "Elf Warrior").is_empty());
}
