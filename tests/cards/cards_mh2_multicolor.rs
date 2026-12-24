//! Behaviour tests for the multicolor Modern Horizons 2 (MH2) cards, each checked
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// A token as this set's cards make it.
fn made(id: OracleId) -> CardDefinition {
    cards::tokens::made_in("mh2", &id)
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn loyalty(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

fn corruption() -> CounterKind {
    CounterKind::Named("corruption".into())
}

/// How many permanents with this name `p` controls.
fn count_of(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn on(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

fn pool() -> Payment {
    Payment::from_pool()
}

/// Casts `card` from P0's hand from a pool with plenty, and resolves the
/// spell alone.
fn enters(sc: Scenario, card: &OracleId) -> GameState {
    let s = plenty(sc.hand(P0, std::slice::from_ref(card)), P0).build();
    resolve_top(&cast(&s, P0, card, vec![], pool()))
}

fn in_library(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    find_in_library(s, p, card).unwrap()
}

/// Casts the card the pending "you may cast it" offers for its madness cost.
fn cast_for_madness(s: &GameState, targets: Vec<Target>) -> GameState {
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastIfAble { card, .. },
        ..
    }) = &s.pending
    else {
        panic!("no madness offer: {:?}", s.pending);
    };
    let paid = Payment {
        alternative: Some(AlternativeCost::Madness),
        ..pool()
    };
    cast_from(s, P0, *card, targets, paid).unwrap()
}

/// Arcbound Shikari: first strike, two +1/+1 counters of its own, and one on
/// each other artifact creature you control as it enters: not on itself, a
/// creature that isn't an artifact, or an opponent's.
#[test]
fn arcbound_shikari_grows_the_other_artifact_creatures() {
    let s = enters(
        Scenario::new()
            .battlefield(P0, &[ORNITHOPTER, BEAR_CUB, SOL_RING])
            .battlefield(P1, &[ORNITHOPTER]),
        &ARCBOUND_SHIKARI,
    );
    let shikari = bf(&s, P0, &ARCBOUND_SHIKARI);
    assert_eq!(pt(&s, shikari), (2, 2));
    assert!(s.has_keyword(shikari, Keyword::FirstStrike));
    let s = resolve_stack(&s);
    assert_eq!(plus_ones(&s, shikari), 2);
    assert_eq!(plus_ones(&s, bf(&s, P0, &ORNITHOPTER)), 1);
    assert_eq!(plus_ones(&s, bf(&s, P0, &BEAR_CUB)), 0);
    assert_eq!(plus_ones(&s, bf(&s, P0, &SOL_RING)), 0);
    assert_eq!(plus_ones(&s, bf(&s, P1, &ORNITHOPTER)), 0);
}

/// Arcbound Shikari's modular 2: as it dies, its counters may go on target
/// artifact creature.
#[test]
fn arcbound_shikari_leaves_its_counters_to_an_artifact_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCBOUND_SHIKARI, ORNITHOPTER])
        .counters(P0, &ARCBOUND_SHIKARI, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let shikari = bf(&s, P0, &ARCBOUND_SHIKARI);
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, on(shikari), pool()));
    let s = resolve_top(&choose_targets(&s, P0, on(thopter)));
    let s = option(&s, P0, 1);
    assert_eq!(plus_ones(&s, thopter), 2);
}

/// Arcus Acolyte: reach, lifelink and its own outlast.
#[test]
fn arcus_acolyte_outlasts() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCUS_ACOLYTE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let me = bf(&s, P0, &ARCUS_ACOLYTE);
    assert!(s.has_keyword(me, Keyword::Reach) && s.has_keyword(me, Keyword::Lifelink));
    let s = resolve_top(&use_ability(&s, P0, &ARCUS_ACOLYTE, "Outlast", vec![]).unwrap());
    assert_eq!(pt(&s, me), (3, 3));
    assert!(s.object(me).unwrap().tapped);
    // It keeps its own, printed, outlast with a counter on it.
    ability_index(&s, me, "Outlast");
}

/// Arcus Acolyte gives outlast {G/W} to each other creature you control
/// without a +1/+1 counter: only as a sorcery, and gone with the counter.
#[test]
fn arcus_acolyte_gives_outlast_to_creatures_without_counters() {
    let has = |s: &GameState, id| {
        s.abilities_of(id)
            .iter()
            .any(|a| matches!(a, Ability::Activated(a) if a.outlast))
    };
    let board = || {
        Scenario::new()
            .battlefield(P0, &[ARCUS_ACOLYTE, BEAR_CUB, HILL_GIANT])
            .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
            .battlefield(P1, &[BEAR_CUB])
            .mana(P0, ManaType::White, 1)
    };
    let s = board().build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(has(&s, bear));
    assert!(!has(&s, bf(&s, P0, &HILL_GIANT)), "it has a counter");
    assert!(!has(&s, bf(&s, P1, &BEAR_CUB)), "not yours");
    let s = resolve_top(&use_ability(&s, P0, &BEAR_CUB, "Outlast", vec![]).unwrap());
    assert_eq!(plus_ones(&s, bear), 1);
    assert!(s.object(bear).unwrap().tapped);
    assert!(!has(&s, bear), "it has a counter now");

    // Only as a sorcery.
    let s = board().step(Step::BeginningOfCombat).build();
    assert!(use_ability(&s, P0, &BEAR_CUB, "Outlast", vec![]).is_err());
}

/// Asmoranomardicadaistinaculdacar has no mana cost: it can't be cast (a
/// mana value of 0) until you've discarded a card this turn, and then for
/// {B/R}. It finds The Underworld Cookbook, or not.
#[test]
fn asmoranomardicadaistinaculdacar_is_cast_only_after_a_discard() {
    let me = ASMORANOMARDICADAISTINACULDACAR;
    let s = Scenario::new()
        .hand(P0, &[me.clone(), BEAR_CUB])
        .permanent(P0, discarder())
        .library(P0, &[FOREST, THE_UNDERWORLD_COOKBOOK, SOL_RING])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &me).unwrap();
    assert_eq!(s.characteristics(card).unwrap().mana_value(), 0);
    let for_red = || Payment {
        alternative: Some(AlternativeCost::Printed),
        ..pool()
    };
    assert!(try_cast(&s, P0, &me, vec![], pool()).is_err());
    assert!(try_cast(&s, P0, &me, vec![], for_red()).is_err());
    let s = discard_for_life(&s, s.find_in_hand(P0, &BEAR_CUB).unwrap());
    assert!(
        try_cast(&s, P0, &me, vec![], pool()).is_err(),
        "still no mana cost"
    );
    let s = resolve_top(&cast(&s, P0, &me, vec![], for_red()));
    assert_eq!(
        s.player(P0).mana_pool.total(),
        1,
        "it cost one mana: {:?}",
        s.player(P0).mana_pool
    );
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(
        declined
            .find_in_hand(P0, &THE_UNDERWORLD_COOKBOOK)
            .is_none()
    );
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![in_library(&s, P0, &THE_UNDERWORLD_COOKBOOK)]);
    assert!(s.find_in_hand(P0, &THE_UNDERWORLD_COOKBOOK).is_some());
}

/// An opponent's discard doesn't let you cast Asmoranomardicadaistinaculdacar.
#[test]
fn asmoranomardicadaistinaculdacar_needs_your_own_discard() {
    let me = ASMORANOMARDICADAISTINACULDACAR;
    let s = Scenario::new()
        .hand(P0, &[me.clone(), MIND_ROT])
        .hand(P1, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &MIND_ROT, vec![Target::Player(P1)], pool()));
    assert!(s.player(P1).hand.is_empty());
    let paid = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..pool()
    };
    assert!(try_cast(&s, P0, &me, vec![], paid).is_err());
}

/// Asmoranomardicadaistinaculdacar's last ability: two Foods, no fewer, and
/// the target deals the damage itself, so its own lifelink counts (ruling).
#[test]
fn asmoranomardicadaistinaculdacar_has_a_creature_damage_itself() {
    let me = ASMORANOMARDICADAISTINACULDACAR;
    let board = |foods: usize| {
        (0..foods)
            .fold(Scenario::new(), |sc, _| {
                sc.permanent(P0, made(cards::token_ids::FOOD))
            })
            .battlefield(P0, std::slice::from_ref(&me))
            .battlefield(P1, &[ARCUS_ACOLYTE])
            .build()
    };
    let using = |s: &GameState, foods: &[ObjectId]| {
        let id = bf(s, P0, &me);
        let paid = Payment {
            additional: foods
                .iter()
                .map(|f| AdditionalCost::Sacrifice(*f))
                .collect(),
            ..Payment::default()
        };
        activate(
            s,
            P0,
            id,
            ability_index(s, id, "Sacrifice two Foods"),
            on(bf(s, P1, &ARCUS_ACOLYTE)),
            paid,
        )
    };
    let s = board(2);
    let foods = s.find_all_on_battlefield(P0, &cards::token_ids::FOOD);
    assert!(using(&s, &foods[..1]).is_err());
    assert!(using(&s, &[foods[0], foods[0]]).is_err());
    let s = resolve_top(&using(&s, &foods).unwrap());
    assert!(s.find_on_battlefield(P1, &ARCUS_ACOLYTE).is_none());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 26));
    assert_eq!(count_of(&s, P0, "Food Token"), 0);
}

/// Breathless Knight: a creature entering under your control from a
/// graveyard, yours or an opponent's, gives it a counter.
#[test]
fn breathless_knight_grows_with_creatures_from_any_graveyard() {
    for owner in [P0, P1] {
        let s = Scenario::new()
            .battlefield(P0, &[BREATHLESS_KNIGHT])
            .graveyard(owner, &[BEAR_CUB])
            .hand(P0, &[REANIMATE])
            .mana(P0, ManaType::Black, 1)
            .build();
        let bear = s.find_in_graveyard(owner, &BEAR_CUB).unwrap();
        let s = resolve_stack(&cast(&s, P0, &REANIMATE, on(bear), pool()));
        assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
        assert_eq!(pt(&s, bf(&s, P0, &BREATHLESS_KNIGHT)), (3, 3));
    }
}

/// Breathless Knight itself entering from a graveyard triggers it too; cast
/// from the hand, neither it nor another creature does; nor does one an
/// opponent gets from a graveyard.
#[test]
fn breathless_knight_counts_itself_but_not_creatures_from_hand() {
    let s = Scenario::new()
        .graveyard(P0, &[BREATHLESS_KNIGHT])
        .hand(P0, &[REANIMATE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let me = s.find_in_graveyard(P0, &BREATHLESS_KNIGHT).unwrap();
    let s = resolve_stack(&cast(&s, P0, &REANIMATE, on(me), pool()));
    assert_eq!(pt(&s, bf(&s, P0, &BREATHLESS_KNIGHT)), (3, 3));

    let s = enters(Scenario::new().hand(P0, &[BEAR_CUB]), &BREATHLESS_KNIGHT);
    assert!(s.stack.is_empty());
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], pool()));
    assert!(s.stack.is_empty());

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BREATHLESS_KNIGHT])
        .graveyard(P0, &[BEAR_CUB])
        .hand(P1, &[REANIMATE])
        .mana(P1, ManaType::Black, 1)
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P1, &REANIMATE, on(bear), pool()));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.stack.is_empty());
}

/// Breathless Knight: a creature you cast from your graveyard (rule 400.7d).
#[test]
fn breathless_knight_grows_with_a_creature_cast_from_a_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[BREATHLESS_KNIGHT])
        .graveyard(P0, &[SQUEE_THE_IMMORTAL])
        .mana(P0, ManaType::Red, 3)
        .build();
    let squee = s.find_in_graveyard(P0, &SQUEE_THE_IMMORTAL).unwrap();
    let s = resolve_stack(&cast_from(&s, P0, squee, vec![], pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &SQUEE_THE_IMMORTAL).is_some());
    assert_eq!(pt(&s, bf(&s, P0, &BREATHLESS_KNIGHT)), (3, 3));
}

/// Captured by Lagacs: support 2 as it enters, and the enchanted creature
/// can't attack or block.
#[test]
fn captured_by_lagacs_supports_and_pacifies() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[CAPTURED_BY_LAGACS]),
        P0,
    )
    .build();
    let (bear, giant) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &HILL_GIANT));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(&s, P0, &CAPTURED_BY_LAGACS, on(angel), pool()));
    // The same creature twice isn't a choice.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear), Target::Object(bear)],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let one = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bear), Target::Unchosen],
    ));
    assert_eq!((plus_ones(&one, bear), plus_ones(&one, giant)), (1, 0));
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bear), Target::Object(giant)],
    ));
    assert_eq!((plus_ones(&s, bear), plus_ones(&s, giant)), (1, 1));
    let s = attack(&to_declare_attackers(&s), P0, &[bear], P1);
    let s = to_declare_blockers(&s);
    assert!(
        s.pending.is_none() || try_declare_blocks(&s, P1, &[(angel, bear)]).is_err(),
        "it can't block"
    );
}

/// Captured by Lagacs stops an attack.
#[test]
fn captured_by_lagacs_stops_an_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .attached(P1, &CAPTURED_BY_LAGACS, P0, &BEAR_CUB)
        .build();
    assert!(try_declare_attack(&s, P0, &[bf(&s, P0, &BEAR_CUB)], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[bf(&s, P0, &HILL_GIANT)], P1).is_ok());
}

/// Chrome Courier: one of the top two into the hand, the other into the
/// graveyard; 3 life only for an artifact card put into the hand.
#[test]
fn chrome_courier_gains_life_for_an_artifact() {
    let s = enters(
        Scenario::new().library(P0, &[SOL_RING, BEAR_CUB, FOREST]),
        &CHROME_COURIER,
    );
    let s = resolve_top(&s);
    let ring = choose(&s, P0, vec![in_library(&s, P0, &SOL_RING)]);
    assert!(ring.find_in_hand(P0, &SOL_RING).is_some());
    assert!(ring.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(ring.player(P0).life, 23);
    let bear = choose(&s, P0, vec![in_library(&s, P0, &BEAR_CUB)]);
    assert!(bear.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(bear.find_in_graveyard(P0, &SOL_RING).is_some());
    assert_eq!(bear.player(P0).life, 20);
    assert_eq!(bear.player(P0).library.len(), 1);
}

/// Combine Chrysalis: creature tokens you control fly; any token (a Clue,
/// not a card) sacrificed as a sorcery makes a 4/4 Beast.
#[test]
fn combine_chrysalis_turns_a_token_into_a_beast() {
    let board = || {
        plenty(
            Scenario::new()
                .battlefield(P0, &[COMBINE_CHRYSALIS, BEAR_CUB])
                .permanent(P0, made(cards::token_ids::CLUE))
                .permanent(P0, made(cards::token_ids::SQUIRREL))
                .permanent(P1, made(cards::token_ids::SQUIRREL)),
            P0,
        )
    };
    let s = board().build();
    let squirrel = s.find_on_battlefield_named(P0, "Squirrel Token").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Squirrel Token").unwrap();
    assert!(s.has_keyword(squirrel, Keyword::Flying));
    assert!(!s.has_keyword(theirs, Keyword::Flying));
    assert!(!s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Flying));
    let me = bf(&s, P0, &COMBINE_CHRYSALIS);
    let i = ability_index(&s, me, "Sacrifice a token");
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(activate(&s, P0, me, i, vec![], sacrificing(bear)).is_err());
    let clue = s.find_on_battlefield_named(P0, "Clue Token").unwrap();
    let s = resolve_top(&activate(&s, P0, me, i, vec![], sacrificing(clue)).unwrap());
    let beast = s.find_on_battlefield_named(P0, "Beast Token").unwrap();
    assert_eq!(pt(&s, beast), (4, 4));
    assert!(s.has_keyword(beast, Keyword::Flying));
    assert!(s.object(me).unwrap().tapped);

    let s = board().step(Step::BeginningOfCombat).build();
    let me = bf(&s, P0, &COMBINE_CHRYSALIS);
    let clue = s.find_on_battlefield_named(P0, "Clue Token").unwrap();
    assert!(activate(&s, P0, me, i, vec![], sacrificing(clue)).is_err());
}

/// Dakkon enters with as many loyalty counters as you control lands; with
/// none he's put into the graveyard (rule 704.5i).
#[test]
fn dakkon_enters_with_loyalty_for_your_lands() {
    let s = enters(
        Scenario::new()
            .battlefield(P0, &[FOREST, ISLAND, PLAINS, SOL_RING])
            .battlefield(P1, &[FOREST]),
        &DAKKON_SHADOW_SLAYER,
    );
    assert_eq!(loyalty(&s, bf(&s, P0, &DAKKON_SHADOW_SLAYER)), 3);
    let s = enters(Scenario::new(), &DAKKON_SHADOW_SLAYER);
    assert!(s.find_in_graveyard(P0, &DAKKON_SHADOW_SLAYER).is_some());
}

/// Dakkon's loyalty abilities: surveil 2; exile target creature; an artifact
/// card from the hand or the graveyard onto the battlefield, or none.
#[test]
fn dakkon_surveils_exiles_and_brings_back_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[DAKKON_SHADOW_SLAYER])
        .counters(P0, &DAKKON_SHADOW_SLAYER, CounterKind::Loyalty, 6)
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[FOREST, BEAR_CUB, PLAINS])
        .hand(P0, &[ORNITHOPTER, BEAR_CUB])
        .graveyard(P0, &[SOL_RING])
        .graveyard(P1, &[MOX_PEARL])
        .build();
    let dakkon = bf(&s, P0, &DAKKON_SHADOW_SLAYER);
    let using = |fragment: &str, targets| {
        let i = ability_index(&s, dakkon, fragment);
        resolve_top(&activate(&s, P0, dakkon, i, targets, Payment::default()).unwrap())
    };
    let t = using("+1", vec![]);
    let t = choose(&t, P0, vec![in_library(&t, P0, &FOREST)]);
    assert!(t.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(t.player(P0).library.len(), 2);
    assert_eq!(loyalty(&t, dakkon), 7);

    let t = using("−3", on(bf(&s, P1, &HILL_GIANT)));
    exiled(&t, &HILL_GIANT);
    assert_eq!(loyalty(&t, dakkon), 3);

    let t = using("−6", vec![]);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &t.pending
    else {
        panic!("{:?}", t.pending);
    };
    assert_eq!(candidates.len(), 2, "your two artifact cards");
    for card in [ORNITHOPTER, SOL_RING] {
        let id = *candidates
            .iter()
            .find(|id| t.object(**id).unwrap().card.oracle_id.as_ref() == Some(&card))
            .unwrap();
        let got = choose(&t, P0, vec![id]);
        assert!(got.find_on_battlefield(P0, &card).is_some());
    }
    let none = choose(&t, P0, vec![]);
    assert!(none.find_on_battlefield(P0, &SOL_RING).is_none());
}

/// Dihada's Ploy counts every card discarded this turn: its own discard, an
/// earlier one, and jump-start's (rulings). Cast with jump-start it's
/// exiled.
#[test]
fn dihadas_ploy_counts_the_turns_discards() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[DIHADAS_PLOY, FOREST])
            .unknown_library(P0, 10),
        P0,
    )
    .build();
    let s = resolve_top(&cast(&s, P0, &DIHADAS_PLOY, vec![], pool()));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P0).hand.len(), 2);

    let s = plenty(s_with_ploy_in_graveyard(), P0).build();
    let ploy = s.find_in_graveyard(P0, &DIHADAS_PLOY).unwrap();
    assert!(cast_from(&s, P0, ploy, vec![], pool()).is_err());
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let paid = Payment {
        additional: vec![AdditionalCost::Discard(bear)],
        ..pool()
    };
    let s = resolve_top(&cast_from(&s, P0, ploy, vec![], paid).unwrap());
    let card = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![card]);
    assert_eq!(s.player(P0).life, 22, "jump-start's discard and its own");
    exiled(&s, &DIHADAS_PLOY);
}

fn s_with_ploy_in_graveyard() -> Scenario {
    Scenario::new()
        .graveyard(P0, &[DIHADAS_PLOY])
        .hand(P0, &[BEAR_CUB])
        .unknown_library(P0, 10)
}

/// Drey Keeper: two Squirrels, and {3}{B} gives the Squirrels you control
/// +1/+0 and menace, but not other creatures or an opponent's Squirrels.
#[test]
fn drey_keeper_makes_and_pumps_squirrels() {
    let s = resolve_stack(&enters(
        Scenario::new().permanent(P1, made(cards::token_ids::SQUIRREL)),
        &DREY_KEEPER,
    ));
    assert_eq!(count_of(&s, P0, "Squirrel Token"), 2);
    let s = resolve_top(&use_ability(&s, P0, &DREY_KEEPER, "{3}{B}", vec![]).unwrap());
    let mine = s.find_on_battlefield_named(P0, "Squirrel Token").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Squirrel Token").unwrap();
    let keeper = bf(&s, P0, &DREY_KEEPER);
    assert_eq!(pt(&s, mine), (2, 1));
    assert!(s.has_keyword(mine, Keyword::Menace));
    assert_eq!(pt(&s, theirs), (1, 1));
    assert_eq!(pt(&s, keeper), (2, 2));
    assert!(!s.has_keyword(keeper, Keyword::Menace));
}

/// Ethersworn Sphinx: affinity takes only generic mana, and cascade finds a
/// nonland card with lesser mana value than its own 9, however little was
/// paid.
#[test]
fn ethersworn_sphinx_has_affinity_and_cascades() {
    let board = |blue: u32| {
        Scenario::new()
            .battlefield(P0, &[ORNITHOPTER; 8])
            .hand(P0, &[ETHERSWORN_SPHINX])
            .library(P0, &[FOREST, SERRA_ANGEL, SOL_RING])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, blue)
            .build()
    };
    assert!(try_cast(&board(0), P0, &ETHERSWORN_SPHINX, vec![], pool()).is_err());
    let s = cast(&board(1), P0, &ETHERSWORN_SPHINX, vec![], pool());
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastIfAble { card, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending);
    };
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).library.len(), 3);
    let s = resolve_stack(&cast_from(&s, P0, *card, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    let sphinx = bf(&s, P0, &ETHERSWORN_SPHINX);
    assert!(s.has_keyword(sphinx, Keyword::Flying));
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Foundry Helix: 4 damage, and 4 life only if the permanent sacrificed was
/// an artifact, a token included; it needs one to sacrifice.
#[test]
fn foundry_helix_gains_life_for_a_sacrificed_artifact() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[ORNITHOPTER, FOREST])
            .permanent(P0, made(cards::token_ids::CLUE))
            .hand(P0, &[FOUNDRY_HELIX]),
        P0,
    )
    .build();
    let at = || vec![Target::Player(P1)];
    assert!(try_cast(&s, P0, &FOUNDRY_HELIX, at(), pool()).is_err());
    let clue = s.find_on_battlefield_named(P0, "Clue Token").unwrap();
    for (what, life) in [
        (bf(&s, P0, &ORNITHOPTER), 24),
        (clue, 24),
        (bf(&s, P0, &FOREST), 20),
    ] {
        let t = resolve_top(&cast(&s, P0, &FOUNDRY_HELIX, at(), sacrificing(what)));
        assert_eq!((t.player(P0).life, t.player(P1).life), (life, 16));
        assert!(t.object(what).is_none_or(|o| !o.is_on_battlefield()));
    }
}

/// General Ferrous Rokiric: an opponent's monocolored spell can't target
/// it; a multicolored or colorless source can, and so can your own.
#[test]
fn general_ferrous_rokiric_has_hexproof_from_monocolored() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[GENERAL_FERROUS_ROKIRIC])
            .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_HELIX]),
        P1,
    )
    .build();
    let me = bf(&s, P0, &GENERAL_FERROUS_ROKIRIC);
    assert!(try_cast(&s, P1, &LIGHTNING_BOLT, on(me), pool()).is_err());
    assert!(try_cast(&s, P1, &LIGHTNING_HELIX, on(me), pool()).is_ok());
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GENERAL_FERROUS_ROKIRIC])
            .hand(P0, &[LIGHTNING_BOLT]),
        P0,
    )
    .build();
    let me = bf(&s, P0, &GENERAL_FERROUS_ROKIRIC);
    assert!(try_cast(&s, P0, &LIGHTNING_BOLT, on(me), pool()).is_ok());
}

/// General Ferrous Rokiric: a multicolored spell you cast makes a 4/4 red
/// and white Golem artifact creature; a monocolored one doesn't.
#[test]
fn general_ferrous_rokiric_makes_golems() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GENERAL_FERROUS_ROKIRIC])
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_HELIX]),
        P0,
    )
    .build();
    let at = || vec![Target::Player(P1)];
    let s = resolve_stack(&cast(&s, P0, &LIGHTNING_BOLT, at(), pool()));
    assert_eq!(count_of(&s, P0, "Golem Token"), 0);
    let s = resolve_stack(&cast(&s, P0, &LIGHTNING_HELIX, at(), pool()));
    let golem = s.find_on_battlefield_named(P0, "Golem Token").unwrap();
    assert_eq!(pt(&s, golem), (4, 4));
    let c = s.characteristics(golem).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    let mut colors = c.colors.clone();
    colors.sort();
    assert_eq!(colors, vec![Color::White, Color::Red]);
}

/// Dihada in play for P0 and a Prodigal Pyromancer for P1, on P1's turn,
/// with or without a corruption counter on it.
fn dihada_against_a_pyromancer(marked: bool, step: Step) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .step(step)
        .battlefield(P0, &[GEYADRONE_DIHADA])
        .battlefield(P1, &[PRODIGAL_PYROMANCER]);
    if marked {
        s.counters(P1, &PRODIGAL_PYROMANCER, corruption(), 1)
    } else {
        s
    }
    .build()
}

/// Geyadrone Dihada can't be the target of an ability of a permanent with a
/// corruption counter on it (ruling), only of others'.
#[test]
fn geyadrone_dihada_cant_be_targeted_by_a_corrupted_permanent() {
    for marked in [true, false] {
        let s = dihada_against_a_pyromancer(marked, Step::PrecombatMain);
        let dihada = bf(&s, P0, &GEYADRONE_DIHADA);
        let t = use_ability(&s, P1, &PRODIGAL_PYROMANCER, "{T}", on(dihada));
        assert_eq!(t.is_err(), marked);
        if let Ok(t) = t {
            assert_eq!(loyalty(&resolve_top(&t), dihada), 3);
        }
    }
}

/// A creature with a corruption counter can attack Geyadrone Dihada, but its
/// damage is prevented (ruling).
#[test]
fn geyadrone_dihada_prevents_a_corrupted_attackers_damage() {
    for (marked, left) in [(true, 4), (false, 3)] {
        let s = dihada_against_a_pyromancer(marked, Step::DeclareAttackers);
        let dihada = bf(&s, P0, &GEYADRONE_DIHADA);
        let attacker = bf(&s, P1, &PRODIGAL_PYROMANCER);
        let s = act(
            &s,
            GameAction::declare_attackers(
                P1,
                vec![AttackDeclaration {
                    attacker,
                    target: AttackTarget::Planeswalker(dihada),
                }],
            )
            .build(),
        );
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        assert_eq!(loyalty(&s, dihada), left);
    }
}

/// Geyadrone Dihada's +1: 2 life each way and a corruption counter on up to
/// one other target creature or planeswalker, not on herself.
#[test]
fn geyadrone_dihada_drains_and_corrupts() {
    let s = Scenario::new()
        .battlefield(P0, &[GEYADRONE_DIHADA])
        .battlefield(P1, &[HILL_GIANT, SOL_RING, JACE_BELEREN])
        .build();
    let dihada = bf(&s, P0, &GEYADRONE_DIHADA);
    let using = |targets| {
        let i = ability_index(&s, dihada, "+1");
        activate(&s, P0, dihada, i, targets, Payment::default())
    };
    assert!(using(on(dihada)).is_err());
    assert!(using(on(bf(&s, P1, &SOL_RING))).is_err());
    for target in [None, Some(HILL_GIANT), Some(JACE_BELEREN)] {
        let target = target.map(|t| bf(&s, P1, &t));
        let t = resolve_top(&using(target.map(on).unwrap_or_default()).unwrap());
        assert_eq!((t.player(P0).life, t.player(P1).life), (22, 18));
        assert_eq!(loyalty(&t, dihada), 5);
        if let Some(target) = target {
            assert_eq!(t.object(target).unwrap().counter(&corruption()), 1);
        }
    }
}

/// Geyadrone Dihada's −3: until end of turn she has control of the target,
/// untapped, with haste and a corruption counter that stays.
#[test]
fn geyadrone_dihada_borrows_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GEYADRONE_DIHADA])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&use_ability(&s, P0, &GEYADRONE_DIHADA, "−3", on(giant)).unwrap());
    let o = s.object(giant).unwrap();
    assert!(o.controller == P0 && !o.tapped && o.counter(&corruption()) == 1);
    assert!(s.has_keyword(giant, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let o = s.object(giant).unwrap();
    assert!(o.controller == P1 && o.counter(&corruption()) == 1);
    assert!(!s.has_keyword(giant, Keyword::Haste));
}

/// Geyadrone Dihada's −7: every permanent with a corruption counter, any
/// type, for good, and no other.
#[test]
fn geyadrone_dihada_takes_every_corrupted_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[GEYADRONE_DIHADA])
        .counters(P0, &GEYADRONE_DIHADA, CounterKind::Loyalty, 4)
        .battlefield(P1, &[HILL_GIANT, SOL_RING, BEAR_CUB])
        .counters(P1, &HILL_GIANT, corruption(), 1)
        .counters(P1, &SOL_RING, corruption(), 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &GEYADRONE_DIHADA, "−7", vec![]).unwrap());
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Goblin Anarchomancer: a red spell and a green one cost {1} less, one
/// that's both only {1} less (ruling), and another color's nothing.
#[test]
fn goblin_anarchomancer_makes_red_and_green_spells_cheaper() {
    let castable = |card: OracleId, mana: &[(ManaType, u32)]| {
        let s = mana.iter().fold(
            Scenario::new()
                .battlefield(P0, &[GOBLIN_ANARCHOMANCER])
                .hand(P0, std::slice::from_ref(&card)),
            |s, (kind, n)| s.mana(P0, *kind, *n),
        );
        try_cast(&s.build(), P0, &card, vec![], pool()).is_ok()
    };
    use ManaType::{Colorless, Green, Red, White};
    // {1}{G}, {3}{R}.
    assert!(castable(BEAR_CUB, &[(Green, 1)]));
    assert!(castable(HILL_GIANT, &[(Red, 1), (Colorless, 2)]));
    // {3}{W}{W}.
    assert!(!castable(SERRA_ANGEL, &[(White, 2), (Colorless, 2)]));
    assert!(castable(SERRA_ANGEL, &[(White, 2), (Colorless, 3)]));
    // {2}{R}{G}: {1}{R}{G}, not {R}{G}.
    assert!(!castable(BLOODBRAID_ELF, &[(Red, 1), (Green, 1)]));
    assert!(castable(
        BLOODBRAID_ELF,
        &[(Red, 1), (Green, 1), (Colorless, 1)]
    ));
}

/// Graceful Restoration: one creature card with an additional +1/+1
/// counter, or up to two with power 2 or less.
#[test]
fn graceful_restoration_returns_one_or_two_creatures() {
    let s = plenty(
        Scenario::new()
            .graveyard(P0, &[HILL_GIANT, BEAR_CUB, GRIZZLY_BEARS])
            .graveyard(P1, &[BEAR_CUB])
            .hand(P0, &[GRACEFUL_RESTORATION]),
        P0,
    )
    .build();
    let grave = |card: &OracleId| Target::Object(s.find_in_graveyard(P0, card).unwrap());
    let cast_with = |mode: usize, targets: Vec<Target>| {
        let card = s.find_in_hand(P0, &GRACEFUL_RESTORATION).unwrap();
        apply(
            &s,
            GameAction::cast(P0, card)
                .mode(Some(mode))
                .targets(targets)
                .payment(pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let t = resolve_top(&cast_with(0, vec![grave(&HILL_GIANT)]).unwrap());
    assert_eq!(pt(&t, bf(&t, P0, &HILL_GIANT)), (4, 4));

    assert!(cast_with(1, vec![grave(&HILL_GIANT)]).is_err(), "power 3");
    let theirs = Target::Object(s.find_in_graveyard(P1, &BEAR_CUB).unwrap());
    assert!(cast_with(1, vec![theirs]).is_err());
    assert!(cast_with(1, vec![]).is_ok());
    let t = resolve_top(&cast_with(1, vec![grave(&BEAR_CUB), grave(&GRIZZLY_BEARS)]).unwrap());
    assert_eq!(pt(&t, bf(&t, P0, &BEAR_CUB)), (2, 2));
    assert_eq!(pt(&t, bf(&t, P0, &GRIZZLY_BEARS)), (2, 2));
}

/// Lazotep Chancellor: a discard offers {1} for amass Zombies 2, and
/// declining makes nothing.
#[test]
fn lazotep_chancellor_amasses_for_a_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[LAZOTEP_CHANCELLOR])
        .permanent(P0, discarder())
        .hand(P0, &[FOREST, PLAINS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let discard = |s: &GameState, card| {
        let d = s.find_on_battlefield_named(P0, "Discarder").unwrap();
        let paid = Payment {
            additional: vec![AdditionalCost::Discard(s.find_in_hand(P0, &card).unwrap())],
            ..Payment::default()
        };
        // The trigger is above the ability.
        resolve_top(&activate(s, P0, d, 0, vec![], paid).unwrap())
    };
    let s = discard(&s, FOREST);
    let declined = resolve_stack(&pay(&s, P0, None));
    assert_eq!(count_of(&declined, P0, "Zombie Army Token"), 0);
    let s = resolve_stack(&pay(&s, P0, Some(pool())));
    let army = s
        .find_on_battlefield_named(P0, "Zombie Army Token")
        .unwrap();
    assert_eq!(pt(&s, army), (2, 2));
    let s = resolve_stack(&pay(&discard(&s, PLAINS), P0, Some(pool())));
    assert_eq!(count_of(&s, P0, "Zombie Army Token"), 1);
    assert_eq!(pt(&s, army), (4, 4));
}

/// Lonis: another nontoken creature you control entering investigates; Lonis
/// itself, a token and an opponent's creature don't.
#[test]
fn lonis_investigates_for_nontoken_creatures() {
    let s = enters(
        Scenario::new().hand(P0, &[BEAR_CUB, DREY_KEEPER]),
        &LONIS_CRYPTOZOOLOGIST,
    );
    assert!(s.stack.is_empty());
    let s = resolve_stack(&cast(&s, P0, &BEAR_CUB, vec![], pool()));
    assert_eq!(count_of(&s, P0, "Clue Token"), 1);
    let s = plenty(Scenario::new(), P0).add_to(&s);
    let s = resolve_stack(&cast(&s, P0, &DREY_KEEPER, vec![], pool()));
    assert_eq!(count_of(&s, P0, "Squirrel Token"), 2);
    assert_eq!(count_of(&s, P0, "Clue Token"), 2, "the Keeper, no Squirrel");
}

/// Lonis's last ability with X Clues: the opponent's top X cards are
/// revealed; a nonland permanent card with mana value X or less may enter
/// under your control, and the rest go to the bottom of their library.
#[test]
fn lonis_takes_a_permanent_from_the_opponents_library() {
    let clues = 4;
    let s = (0..clues)
        .fold(Scenario::new(), |s, _| {
            s.permanent(P0, made(cards::token_ids::CLUE))
        })
        .battlefield(P0, &[LONIS_CRYPTOZOOLOGIST])
        .library(
            P1,
            &[
                FOREST,
                BEAR_CUB,
                HILL_GIANT,
                LIGHTNING_BOLT,
                SOL_RING,
                ORNITHOPTER,
            ],
        )
        .build();
    let lonis = bf(&s, P0, &LONIS_CRYPTOZOOLOGIST);
    let i = ability_index(&s, lonis, "Sacrifice X Clues");
    let clues = s.find_all_on_battlefield(P0, &cards::token_ids::CLUE);
    let using = |x: u32, paid: usize, who| {
        let payment = Payment {
            additional: clues[..paid]
                .iter()
                .map(|c| AdditionalCost::Sacrifice(*c))
                .collect(),
            ..Payment::default()
        };
        activate_x(&s, P0, lonis, i, vec![Target::Player(who)], payment, x)
    };
    assert!(using(3, 2, P1).is_err(), "X Clues");
    assert!(using(3, 3, P0).is_err(), "target opponent");

    // X = 3: Forest, Bear Cub and Hill Giant (mana value 4) are revealed.
    let t = resolve_top(&using(3, 3, P1).unwrap());
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseCards {
            candidates, min, ..
        },
        ..
    }) = &t.pending
    else {
        panic!("{:?}", t.pending);
    };
    let bear = in_library(&t, P1, &BEAR_CUB);
    assert_eq!((*player, *min, candidates), (P0, 0, &vec![bear]));
    let got = choose(&t, P0, vec![bear]);
    assert!(got.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let library = &got.player(P1).library;
    assert_eq!(library.len(), 5);
    let name = |i: usize| got.object(library[i]).unwrap().card.name.clone();
    assert_eq!(
        [name(0), name(1), name(2)],
        ["Lightning Bolt", "Sol Ring", "Ornithopter"]
    );
    assert_eq!(count_of(&got, P0, "Clue Token"), 1);
    let none = choose(&t, P0, vec![]);
    assert_eq!(none.player(P1).library.len(), 6);
    assert!(none.find_on_battlefield(P0, &BEAR_CUB).is_none());

    // X = 4 reaches the Hill Giant, but no instant.
    let t = resolve_top(&using(4, 4, P1).unwrap());
    let giant = in_library(&t, P1, &HILL_GIANT);
    let t = choose(&t, P0, vec![giant]);
    assert!(t.find_on_battlefield(P0, &HILL_GIANT).is_some());

    // X = 0: nothing is revealed.
    let t = resolve_top(&using(0, 0, P1).unwrap());
    assert!(t.pending.is_none());
    assert_eq!(t.player(P1).library, s.player(P1).library);
}

/// Master of Death: surveil 2 as it enters; from the graveyard, 1 life at
/// your upkeep brings it back to the hand, if you want.
#[test]
fn master_of_death_comes_back_for_a_life() {
    let s = resolve_top(&enters(
        Scenario::new().library(P0, &[FOREST, BEAR_CUB, PLAINS]),
        &MASTER_OF_DEATH,
    ));
    let s = choose(&s, P0, vec![in_library(&s, P0, &BEAR_CUB)]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 2);

    let s = at_upkeep_of(Scenario::new().graveyard(P0, &[MASTER_OF_DEATH]), P0);
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).life, 20);
    assert!(declined.find_in_graveyard(P0, &MASTER_OF_DEATH).is_some());
    let s = pay(&s, P0, Some(Payment::default()));
    assert_eq!(s.player(P0).life, 19);
    assert!(s.find_in_hand(P0, &MASTER_OF_DEATH).is_some());

    let s = at_upkeep_of(Scenario::new().battlefield(P0, &[MASTER_OF_DEATH]), P0);
    assert!(s.stack.is_empty(), "only from the graveyard");
}

/// Moderation: one spell a turn, itself included, and a card for each cast
/// while it's on the battlefield; opponents aren't limited.
#[test]
fn moderation_allows_one_spell_a_turn_and_draws() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[MODERATION])
            .hand(P0, &[ORNITHOPTER, SOL_RING])
            .unknown_library(P0, 5),
        P0,
    )
    .build();
    let s = resolve_stack(&cast(&s, P0, &ORNITHOPTER, vec![], pool()));
    assert_eq!(s.player(P0).library.len(), 4);
    assert!(try_cast(&s, P0, &SOL_RING, vec![], pool()).is_err());

    // Casting Moderation was the turn's spell, and drew nothing (rulings).
    let s = enters(
        Scenario::new()
            .hand(P0, &[ORNITHOPTER])
            .unknown_library(P0, 5),
        &MODERATION,
    );
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).library.len(), 5);
    assert!(try_cast(&s, P0, &ORNITHOPTER, vec![], pool()).is_err());
}

/// Moderation doesn't limit an opponent, or draw for their spells.
#[test]
fn moderation_leaves_the_opponent_alone() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[MODERATION])
            .hand(P1, &[ORNITHOPTER, SOL_RING])
            .unknown_library(P0, 5),
        P1,
    )
    .build();
    let s = resolve_stack(&cast(&s, P1, &ORNITHOPTER, vec![], pool()));
    let s = resolve_stack(&cast(&s, P1, &SOL_RING, vec![], pool()));
    assert_eq!(s.player(P0).library.len(), 5);
}

/// Piru: unless you pay {R}{W}{B} at your upkeep it's sacrificed, and dying
/// it deals 7 damage to each nonlegendary creature, gaining that much life
/// with the lifelink it had (ruling).
#[test]
fn piru_is_sacrificed_unless_you_pay() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[PIRU_THE_VOLATILE, BEAR_CUB, MOUNTAIN, PLAINS, SWAMP])
            .battlefield(P1, &[HILL_GIANT, SQUEE_THE_IMMORTAL]),
        P0,
    );
    let s = resolve_top(&s);
    let lands = [
        bf(&s, P0, &MOUNTAIN),
        bf(&s, P0, &PLAINS),
        bf(&s, P0, &SWAMP),
    ];
    let paid = pay(&s, P0, Some(Payment::tap(&lands)));
    assert!(paid.find_on_battlefield(P0, &PIRU_THE_VOLATILE).is_some());
    let s = pay(&s, P0, None);
    assert!(s.find_in_graveyard(P0, &PIRU_THE_VOLATILE).is_some());
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(
        s.find_on_battlefield(P1, &SQUEE_THE_IMMORTAL).is_some(),
        "legendary"
    );
    assert_eq!(s.player(P0).life, 34);
}

/// Priest of Fell Rites: tapped, sacrificed and 3 life for a creature card
/// that was already in the graveyard: not itself (ruling), and only as a
/// sorcery.
#[test]
fn priest_of_fell_rites_reanimates() {
    let board = || {
        Scenario::new()
            .battlefield(P0, &[PRIEST_OF_FELL_RITES])
            .graveyard(P0, &[SERRA_ANGEL])
    };
    let s = board().build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let me = bf(&s, P0, &PRIEST_OF_FELL_RITES);
    assert!(use_ability(&s, P0, &PRIEST_OF_FELL_RITES, "Pay 3 life", on(me)).is_err());
    let s = use_ability(&s, P0, &PRIEST_OF_FELL_RITES, "Pay 3 life", on(angel)).unwrap();
    assert_eq!(s.player(P0).life, 17);
    assert!(s.find_in_graveyard(P0, &PRIEST_OF_FELL_RITES).is_some());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());

    let s = board().step(Step::BeginningOfCombat).build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    assert!(use_ability(&s, P0, &PRIEST_OF_FELL_RITES, "Pay 3 life", on(angel)).is_err());
}

/// Priest of Fell Rites unearthed has haste, so its ability can be used at
/// once; sacrificed, it's exiled instead.
#[test]
fn priest_of_fell_rites_unearthed_is_exiled_as_it_leaves() {
    let s = plenty(
        Scenario::new().graveyard(P0, &[PRIEST_OF_FELL_RITES, SERRA_ANGEL]),
        P0,
    )
    .build();
    let s = activate_from_graveyard(&s, P0, &PRIEST_OF_FELL_RITES, "Unearth", pool());
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = use_ability(&s, P0, &PRIEST_OF_FELL_RITES, "Pay 3 life", on(angel)).unwrap();
    exiled(&s, &PRIEST_OF_FELL_RITES);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Prophetic Titan without delirium: one mode or the other.
#[test]
fn prophetic_titan_chooses_one_mode() {
    let s = enters(
        Scenario::new()
            .graveyard(P0, &[FOREST, BEAR_CUB, LIGHTNING_BOLT])
            .library(P0, &[SOL_RING, ISLAND, SWAMP, PLAINS, MOUNTAIN]),
        &PROPHETIC_TITAN,
    );
    let t = option(&s, P0, 0);
    let t = resolve_stack(&choose_targets(&t, P0, vec![Target::Player(P1)]));
    assert!(t.pending.is_none());
    assert_eq!((t.player(P1).life, t.player(P0).library.len()), (16, 5));
    let t = resolve_top(&option(&s, P0, 1));
    let t = choose(&t, P0, vec![in_library(&t, P0, &SOL_RING)]);
    assert!(t.find_in_hand(P0, &SOL_RING).is_some());
    let library = &t.player(P0).library;
    assert_eq!(library.len(), 4);
    assert_eq!(t.object(library[0]).unwrap().card.name, "Mountain");
    assert_eq!(t.player(P1).life, 20);
}

/// Prophetic Titan with delirium: both modes; with its target gone, the
/// whole ability does nothing (ruling).
#[test]
fn prophetic_titan_with_delirium_does_both() {
    let s = enters(
        Scenario::new()
            .graveyard(P0, &[FOREST, BEAR_CUB, LIGHTNING_BOLT, SOL_RING])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[LIGHTNING_BOLT])
            .library(P0, &[SOL_RING, ISLAND, SWAMP, PLAINS, MOUNTAIN]),
        &PROPHETIC_TITAN,
    );
    // Both, with nothing to choose but the target.
    let targeting = |s: &GameState, target: Target| {
        let mut s = s.clone();
        while let Some(Decision::TriggerMode { available, .. }) = &s.pending {
            let first = available[0];
            s = option(&s, P0, first);
        }
        choose_targets(&s, P0, vec![target])
    };
    let t = resolve_top(&targeting(&s, Target::Player(P1)));
    assert_eq!(t.player(P1).life, 16);
    let t = choose(&t, P0, vec![in_library(&t, P0, &ISLAND)]);
    assert!(t.find_in_hand(P0, &ISLAND).is_some());

    let giant = bf(&s, P1, &HILL_GIANT);
    let t = targeting(&s, Target::Object(giant));
    let t = resolve_stack(&cast(&t, P0, &LIGHTNING_BOLT, on(giant), pool()));
    assert!(t.pending.is_none() && t.stack.is_empty());
    assert_eq!(t.player(P0).library.len(), 5);
}

/// Rakdos Headliner: haste, and echo is a discard at your next upkeep or its
/// sacrifice; with no card in hand it can't be paid.
#[test]
fn rakdos_headliner_echoes_with_a_discard() {
    let upkeep = |hand: &[OracleId]| {
        let s = enters(
            Scenario::new()
                .hand(P0, hand)
                .unknown_library(P0, 10)
                .unknown_library(P1, 10),
            &RAKDOS_HEADLINER,
        );
        assert!(s.has_keyword(bf(&s, P0, &RAKDOS_HEADLINER), Keyword::Haste));
        let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
        resolve_top(&s)
    };
    let s = upkeep(&[BEAR_CUB, HILL_GIANT]);
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let paid = choose(&s, P0, vec![bear]);
    assert!(paid.find_on_battlefield(P0, &RAKDOS_HEADLINER).is_some());
    assert!(paid.find_in_graveyard(P0, &BEAR_CUB).is_some());
    // The echo is paid once.
    let later = advance_until(&paid, |s| s.turn.number == 5 && s.turn.step == Step::Upkeep);
    assert!(later.stack.is_empty());
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_graveyard(P0, &RAKDOS_HEADLINER).is_some());
    let s = upkeep(&[]);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &RAKDOS_HEADLINER).is_some());
}

/// Ravenous Squirrel: a counter for each artifact or creature you
/// sacrifice, one for something that's both, none for a land; its ability's
/// own cost counts.
#[test]
fn ravenous_squirrel_grows_with_sacrifices() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[RAVENOUS_SQUIRREL, ORNITHOPTER, FOREST, SOL_RING])
            .hand(P0, &[FOUNDRY_HELIX])
            .unknown_library(P0, 5),
        P0,
    )
    .build();
    let me = bf(&s, P0, &RAVENOUS_SQUIRREL);
    let i = ability_index(&s, me, "{1}{B}{G}");
    let forest = bf(&s, P0, &FOREST);
    assert!(activate(&s, P0, me, i, vec![], sacrificing(forest)).is_err());
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let t = activate(&s, P0, me, i, vec![], sacrificing(thopter)).unwrap();
    let t = resolve_top(&t);
    assert_eq!(pt(&t, me), (2, 2), "once for an artifact creature");
    let t = resolve_top(&t);
    assert_eq!((t.player(P0).life, t.player(P0).library.len()), (21, 4));

    let at = vec![Target::Player(P1)];
    let t = resolve_stack(&cast(
        &s,
        P0,
        &FOUNDRY_HELIX,
        at.clone(),
        sacrificing(forest),
    ));
    assert_eq!(pt(&t, me), (1, 1));
    let ring = bf(&s, P0, &SOL_RING);
    let t = resolve_stack(&cast(&s, P0, &FOUNDRY_HELIX, at, sacrificing(ring)));
    assert_eq!(pt(&t, me), (2, 2));
}

/// Road // Ruin: Road finds a basic land, tapped; Ruin, only from the
/// graveyard, deals damage equal to the lands you control and is exiled.
#[test]
fn road_ruin_ramps_then_burns() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[ROAD_RUIN])
            .battlefield(P0, &[PLAINS, PLAINS])
            .battlefield(P1, &[SERRA_ANGEL, FOREST])
            .library(P0, &[SOL_RING, FOREST, ISLAND]),
        P0,
    )
    .build();
    let card = s.find_in_hand(P0, &ROAD_RUIN).unwrap();
    let c = s.characteristics(card).unwrap();
    assert_eq!(c.mana_value(), 6);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(
        try_cast_half(&s, P0, card, SplitHalf::Right, on(angel), 0).is_err(),
        "aftermath: not from the hand"
    );
    let s = resolve_top(&cast_first_half(&s, P0, &ROAD_RUIN, vec![]));
    let s = choose(&s, P0, vec![in_library(&s, P0, &FOREST)]);
    assert!(s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
    let id = s.find_in_graveyard(P0, &ROAD_RUIN).unwrap();
    assert!(try_cast_half(&s, P0, id, SplitHalf::Left, vec![], 0).is_err());
    let s = resolve_top(&cast_aftermath(&s, P0, &ROAD_RUIN, on(angel), 0));
    assert_eq!(s.object(angel).unwrap().damage, 3);
    exiled(&s, &ROAD_RUIN);
}

/// Storm God's Oracle: {1} for +1/-1, to its death, which deals 3 damage to
/// any target.
#[test]
fn storm_gods_oracle_burns_as_it_dies() {
    let mut s = Scenario::new()
        .battlefield(P0, &[STORM_GODS_ORACLE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let me = bf(&s, P0, &STORM_GODS_ORACLE);
    for i in 1..=3 {
        s = resolve_top(&use_ability(&s, P0, &STORM_GODS_ORACLE, "+1/-1", vec![]).unwrap());
        if i < 3 {
            assert_eq!(pt(&s, me), (1 + i, 3 - i));
        }
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
}

/// Sythis: 1 life and a card for each enchantment spell you cast, not for
/// its own casting (ruling) or another spell.
#[test]
fn sythis_draws_for_enchantment_spells() {
    let s = enters(
        Scenario::new()
            .hand(P0, &[GLORIOUS_ANTHEM, SOL_RING])
            .unknown_library(P0, 5),
        &SYTHIS_HARVESTS_HAND,
    );
    assert!(s.stack.is_empty());
    let s = resolve_stack(&cast(&s, P0, &SOL_RING, vec![], pool()));
    assert_eq!((s.player(P0).life, s.player(P0).library.len()), (20, 5));
    let s = resolve_stack(&cast(&s, P0, &GLORIOUS_ANTHEM, vec![], pool()));
    assert_eq!((s.player(P0).life, s.player(P0).library.len()), (21, 4));
}

/// Terminal Agony: destroys a creature, cast for its cost or, discarded, for
/// its madness cost {B}{R}, at any time; declined, it goes to the graveyard.
#[test]
fn terminal_agony_destroys_and_has_madness() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[TERMINAL_AGONY])
            .battlefield(P1, &[HILL_GIANT]),
        P0,
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(&s, P0, &TERMINAL_AGONY, on(giant), pool()));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());

    // Not when a sorcery could be cast.
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .hand(P0, &[TERMINAL_AGONY])
        .permanent(P0, discarder())
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = discard_for_life(&s, s.find_in_hand(P0, &TERMINAL_AGONY).unwrap());
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_graveyard(P0, &TERMINAL_AGONY).is_some());
    let s = resolve_top(&cast_for_madness(&s, on(giant)));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Territorial Kavu's power and toughness are the basic land types among
/// your lands, each type once.
#[test]
fn territorial_kavu_has_domain() {
    let s = Scenario::new()
        .battlefield(P0, &[TERRITORIAL_KAVU, FOREST, FOREST, ISLAND, SWAMP])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &TERRITORIAL_KAVU)), (3, 3));
}

/// Territorial Kavu attacking: a card only for a card discarded, or up to
/// one card exiled from any graveyard.
#[test]
fn territorial_kavu_rummages_or_exiles() {
    let attacking = |hand: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[TERRITORIAL_KAVU, FOREST])
            .hand(P0, hand)
            .graveyard(P1, &[BEAR_CUB])
            .unknown_library(P0, 5)
            .build();
        attack(&s, P0, &[bf(&s, P0, &TERRITORIAL_KAVU)], P1)
    };
    let s = resolve_top(&option(&attacking(&[SOL_RING]), P0, 0));
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
    let s = resolve_top(&option(&attacking(&[]), P0, 0));
    assert_eq!(s.player(P0).library.len(), 5, "nothing discarded, no card");

    let s = option(&attacking(&[SOL_RING]), P0, 1);
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let t = resolve_top(&choose_targets(&s, P0, on(bear)));
    exiled(&t, &BEAR_CUB);
    let t = resolve_top(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(t.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Wavesifter: two Clues as it enters; evoked for {G}{U}, it's sacrificed
/// but the Clues stay.
#[test]
fn wavesifter_investigates_twice() {
    let s = resolve_stack(&enters(Scenario::new(), &WAVESIFTER));
    let me = bf(&s, P0, &WAVESIFTER);
    assert!(s.has_keyword(me, Keyword::Flying));
    assert_eq!(count_of(&s, P0, "Clue Token"), 2);

    let s = Scenario::new()
        .hand(P0, &[WAVESIFTER])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let paid = Payment {
        alternative: Some(AlternativeCost::Evoke),
        ..pool()
    };
    let s = resolve_stack(&cast(&s, P0, &WAVESIFTER, vec![], paid));
    assert!(s.find_in_graveyard(P0, &WAVESIFTER).is_some());
    assert_eq!(count_of(&s, P0, "Clue Token"), 2);
}

fn there(s: &GameState, id: ObjectId) -> bool {
    s.permanents().any(|o| o.id == id)
}

/// Garth One-Eye's ability resolves up to the choice of a name, and the one
/// labelled `name` is chosen.
fn garth_names(s: &GameState, name: &str) -> GameState {
    let garth = bf(s, P0, &GARTH_ONE_EYE);
    let i = ability_index(s, garth, "Choose a card name");
    let s = resolve_top(&activate(s, P0, garth, i, vec![], Payment::default()).unwrap());
    let at = queries::choice_labels(&s)
        .iter()
        .position(|l| l.contains(name))
        .unwrap_or_else(|| panic!("{name} isn't offered"));
    option(&s, P0, at)
}

/// The copy Garth offers.
fn garths_copy(s: &GameState) -> ObjectId {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { copy, .. },
            ..
        }) => *copy,
        other => panic!("no copy on offer: {other:?}"),
    }
}

fn garth() -> Scenario {
    plenty(Scenario::new().battlefield(P0, &[GARTH_ONE_EYE]), P0)
}

#[test]
fn garth_one_eye_offers_each_name_and_every_copy_can_be_cast() {
    let s = garth()
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .graveyard(P0, &[OPT])
        .unknown_library(P0, 10)
        .build();
    let garth_id = bf(&s, P0, &GARTH_ONE_EYE);
    let asked = resolve_top(&activate(&s, P0, garth_id, 0, vec![], Payment::default()).unwrap());
    assert_eq!(queries::choice_labels(&asked).len(), 6);

    let with = |name: &str, targets: Vec<Target>, x: Option<u32>| {
        let s = garth_names(&s, name);
        let mut cast = GameAction::cast(P0, garths_copy(&s))
            .targets(targets)
            .payment(pool());
        if let Some(x) = x {
            cast = cast.x(x);
        }
        resolve_stack(&act(&s, cast.build()))
    };
    let ring = bf(&s, P1, &SOL_RING);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let opt = s.player(P0).graveyard[0];
    let after = with("Disenchant", on(ring), None);
    assert!(!there(&after, ring));
    // A copy that has resolved is nowhere (707.10a).
    assert_eq!(after.player(P0).graveyard.len(), 1);
    assert!(!there(&with("Terror", on(bears), None), bears));
    let after = with("Braingeyser", vec![Target::Player(P0)], Some(3));
    assert_eq!(after.player(P0).hand.len(), 3);
    let after = with("Regrowth", on(opt), None);
    assert!(after.find_in_hand(P0, &OPT).is_some());
    let after = with("Shivan Dragon", vec![], None);
    let dragon = after.find_on_battlefield(P0, &SHIVAN_DRAGON).unwrap();
    assert!(after.object(dragon).unwrap().card.is_token);
    assert_eq!(pt(&after, dragon), (5, 5));
    let after = with("Black Lotus", vec![], None);
    assert!(after.find_on_battlefield(P0, &BLACK_LOTUS).is_some());
}

/// The copy's costs are paid, and a name is gone once chosen, cast or not.
#[test]
fn garth_one_eye_remembers_the_names() {
    let mut s = Scenario::new()
        .battlefield(P0, &[GARTH_ONE_EYE])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    // Garth's controller's next main phase.
    let later = |s: &GameState| {
        let turn = s.turn.number;
        advance_until(s, |s| {
            s.turn.number == turn + 2 && s.turn.step == Step::PrecombatMain
        })
    };
    let garth = bf(&s, P0, &GARTH_ONE_EYE);
    for (i, name) in [
        "Disenchant",
        "Braingeyser",
        "Terror",
        "Shivan Dragon",
        "Regrowth",
    ]
    .into_iter()
    .enumerate()
    {
        let asked = resolve_top(&activate(&s, P0, garth, 0, vec![], Payment::default()).unwrap());
        assert_eq!(queries::choice_labels(&asked).len(), 6 - i);
        let named = garth_names(&s, name);
        s = match &named.pending {
            // No mana: only declining is possible.
            Some(_) => option(&named, P0, 0),
            None => named,
        };
        s = later(&s);
    }
    // The last one is free, and leaves nothing.
    let last = resolve_top(&activate(&s, P0, garth, 0, vec![], Payment::default()).unwrap());
    let copy = garths_copy(&last);
    let s = resolve_stack(&cast_from(&last, P0, copy, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield(P0, &BLACK_LOTUS).is_some());
    let s = later(&s);
    let s = resolve_top(&activate(&s, P0, garth, 0, vec![], Payment::default()).unwrap());
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Grist off the battlefield is a creature: Essence Scatter counters it and
/// Negate can't, Duress can't take it, a creature search finds it; on the
/// battlefield it's just a planeswalker.
#[test]
fn grist_is_a_creature_but_on_the_battlefield() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[GRIST_THE_HUNGER_TIDE])
            .hand(P1, &[ESSENCE_SCATTER, NEGATE])
            .mana(P1, ManaType::Blue, 2),
        P0,
    )
    .build();
    let on_stack = cast(&s, P0, &GRIST_THE_HUNGER_TIDE, vec![], pool());
    let spell = on(on_stack.stack[0].source_object());
    let theirs = act(&on_stack, GameAction::pass(P0));
    assert!(try_cast(&theirs, P1, &NEGATE, spell.clone(), pool()).is_err());
    let countered = resolve_top(&cast(&theirs, P1, &ESSENCE_SCATTER, spell, pool()));
    assert!(countered.stack.is_empty());
    let dead = countered.player(P0).graveyard[0];
    assert_eq!(pt(&countered, dead), (1, 1));
    let s = resolve_top(&on_stack);
    let grist = bf(&s, P0, &GRIST_THE_HUNGER_TIDE);
    assert!(
        !s.characteristics(grist)
            .unwrap()
            .has_type(CardType::Creature)
    );
    assert_eq!(loyalty(&s, grist), 3);

    let s = plenty(
        Scenario::new()
            .hand(P0, &[DURESS])
            .hand(P1, &[GRIST_THE_HUNGER_TIDE, LIGHTNING_BOLT]),
        P0,
    )
    .build();
    let s = resolve_top(&cast(&s, P0, &DURESS, vec![Target::Player(P1)], pool()));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a card choice, got {:?}", s.pending);
    };
    assert_eq!(candidates, &[s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap()]);
}

/// The +1: the token, a card milled, and all of it again after an Insect
/// card, Grist itself included, with a counter each time.
#[test]
fn grist_mills_until_no_insect() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIST_THE_HUNGER_TIDE])
        .library(
            P0,
            &[GRIST_THE_HUNGER_TIDE, HORNET_NEST, GRIZZLY_BEARS, FOREST],
        )
        .hand(P1, &[HEROS_DOWNFALL])
        .mana(P1, ManaType::Black, 3)
        .build();
    let grist = bf(&s, P0, &GRIST_THE_HUNGER_TIDE);
    let up = use_ability(&s, P0, &GRIST_THE_HUNGER_TIDE, "+1", vec![]).unwrap();
    assert_eq!(loyalty(&up, grist), 4);
    let after = resolve_top(&up);
    assert_eq!(after.player(P0).graveyard.len(), 3);
    assert_eq!(after.player(P0).library.len(), 1);
    assert_eq!(loyalty(&after, grist), 6);
    assert_eq!(count_of(&after, P0, "Insect Token"), 3);
    let token = after.find_on_battlefield_named(P0, "Insect Token").unwrap();
    assert_eq!(pt(&after, token), (1, 1));

    // Gone from the battlefield, it still makes and mills as much (ruling).
    let gone = act(&up, GameAction::pass(P0));
    let gone = resolve_top(&cast(&gone, P1, &HEROS_DOWNFALL, on(grist), pool()));
    assert!(!there(&gone, grist));
    let after = resolve_top(&gone);
    assert_eq!(count_of(&after, P0, "Insect Token"), 3);
    assert_eq!(after.player(P0).library.len(), 1);
}

/// The −2: the sacrifice is a choice, and the target is chosen once it's
/// made; none without it.
#[test]
fn grist_destroys_when_a_creature_is_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIST_THE_HUNGER_TIDE, GRIZZLY_BEARS])
        .battlefield(P1, &[COLOSSAL_DREADMAW, JACE_BELEREN])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let jace = bf(&s, P1, &JACE_BELEREN);
    let s = resolve_top(&use_ability(&s, P0, &GRIST_THE_HUNGER_TIDE, "−2", vec![]).unwrap());
    let no = choose(&s, P0, vec![]);
    assert!(there(&no, bears) && no.stack.is_empty() && no.pending.is_none());
    let s = choose(&s, P0, vec![bears]);
    let s = resolve_top(&choose_targets(&s, P0, on(jace)));
    assert!(!there(&s, jace) && !there(&s, bears));
    assert!(s.find_on_battlefield(P1, &COLOSSAL_DREADMAW).is_some());
}

/// The −5: creature cards in your graveyard, Grist among them once it has
/// spent its last loyalty (ruling).
#[test]
fn grist_counts_itself_in_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIST_THE_HUNGER_TIDE])
        .counters(P0, &GRIST_THE_HUNGER_TIDE, CounterKind::Loyalty, 2)
        .graveyard(P0, &[GRIZZLY_BEARS, OPT])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let s = use_ability(&s, P0, &GRIST_THE_HUNGER_TIDE, "−5", vec![]).unwrap();
    assert!(s.find_on_battlefield(P0, &GRIST_THE_HUNGER_TIDE).is_none());
    assert_eq!(resolve_stack(&s).player(P1).life, 18);
}

// ----- Yusri, Fortune's Flame -----

/// Yusri attacks and `n` coins are flipped.
fn yusri_flips(n: usize, seed: u64, others: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .seed(seed)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[YUSRI_FORTUNES_FLAME])
        .battlefield(P0, others)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = resolve_top(&attack(&s, P0, &[bf(&s, P0, &YUSRI_FORTUNES_FLAME)], P1));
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
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 6
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    option(&s, P0, n)
}

/// Yusri: a card for each flip won and 2 damage for each lost; only five won
/// lets you cast spells from your hand for free, this turn.
#[test]
fn yusri_draws_burns_and_casts_for_free() {
    let bolt = |s: &GameState| try_cast(s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)], free());
    let mut five = 0;
    for seed in 0..150 {
        for n in [2, 5] {
            let s = yusri_flips(n, seed, &[]);
            let won = s.player(P0).hand.len() - 2;
            assert!(won <= n);
            assert_eq!(s.player(P0).life, 20 - 2 * (n - won) as i32);
            assert_eq!(bolt(&s).is_ok(), won == 5);
            if won == 5 {
                five += 1;
                let s = resolve_top(&bolt(&s).unwrap());
                let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority == Some(P0));
                assert!(bolt(&s).is_err(), "this turn only");
            }
        }
    }
    assert!(five > 0);
}

/// Yusri with Edgar, King of Figaro: "that many coins" are flipped at once,
/// so all of them are the first flip of the turn and are won (rule 705.3).
#[test]
fn yusri_flips_every_coin_at_once() {
    for seed in 0..5 {
        let s = yusri_flips(5, seed, &[EDGAR_KING_OF_FIGARO]);
        assert_eq!((s.player(P0).hand.len(), s.player(P0).life), (7, 20));
    }
}

/// Rule 608.2h: what the sacrificed permanent was as it last existed on the
/// battlefield, not what its card is.
#[test]
fn foundry_helix_counts_a_creature_that_had_become_an_artifact() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[LIQUIMETAL_TORQUE, GRIZZLY_BEARS, HILL_GIANT])
            .hand(P0, &[FOUNDRY_HELIX]),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let at = vec![Target::Object(bears)];
    let s = use_ability(&s, P0, &LIQUIMETAL_TORQUE, "becomes an artifact", at).unwrap();
    let s = resolve_top(&s);
    for (what, life) in [(bears, 24), (bf(&s, P0, &HILL_GIANT), 20)] {
        let at = vec![Target::Player(P1)];
        let t = resolve_top(&cast(&s, P0, &FOUNDRY_HELIX, at, sacrificing(what)));
        assert_eq!(t.player(P0).life, life);
    }
}

/// Ravenous Squirrel: a land that was a creature as it was sacrificed counts,
/// though its card isn't one in the graveyard.
#[test]
fn ravenous_squirrel_counts_an_animated_land() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[RAVENOUS_SQUIRREL, MUTAVAULT])
            .unknown_library(P0, 5),
        P0,
    )
    .build();
    let vault = bf(&s, P0, &MUTAVAULT);
    let me = bf(&s, P0, &RAVENOUS_SQUIRREL);
    let i = ability_index(&s, me, "{1}{B}{G}");
    assert!(activate(&s, P0, me, i, vec![], sacrificing(vault)).is_err());
    let s = resolve_top(&use_ability(&s, P0, &MUTAVAULT, "becomes a 2/2", vec![]).unwrap());
    let s = activate(&s, P0, me, i, vec![], sacrificing(vault)).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, me), (2, 2));
}

/// Dihada's Ploy counts every card discarded this turn: several at once, and
/// one with madness, discarded into exile.
#[test]
fn dihadas_ploy_counts_several_discards_at_once_and_madness() {
    let s = plenty(
        Scenario::new()
            .graveyard(P0, &[DIHADAS_PLOY])
            .hand(P0, &[HYMN_TO_TOURACH, FOREST, FOREST, FOREST])
            .library(P0, &[BLAZING_ROOTWALLA, ISLAND, ISLAND]),
        P0,
    )
    .build();
    let me = vec![Target::Player(P0)];
    let s = resolve_top(&cast(&s, P0, &HYMN_TO_TOURACH, me, pool()));
    let ploy = s.find_in_graveyard(P0, &DIHADAS_PLOY).unwrap();
    let paid = Payment {
        additional: vec![AdditionalCost::Discard(s.player(P0).hand[0])],
        ..pool()
    };
    let s = resolve_top(&cast_from(&s, P0, ploy, vec![], paid).unwrap());
    let rootwalla = s.find_in_hand(P0, &BLAZING_ROOTWALLA).unwrap();
    let s = choose(&s, P0, vec![rootwalla]);
    assert_eq!(
        s.player(P0).life,
        24,
        "two, one for jump-start, and its own"
    );
}

/// The process ends with a library that has nothing more to mill, and an
/// Insect card milled into exile (rule 701.17c) is still one milled.
#[test]
fn grist_mills_its_last_card_or_an_exiled_one() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIST_THE_HUNGER_TIDE])
        .library(P0, &[HORNET_NEST])
        .build();
    let grist = bf(&s, P0, &GRIST_THE_HUNGER_TIDE);
    let s = resolve_top(&use_ability(&s, P0, &GRIST_THE_HUNGER_TIDE, "+1", vec![]).unwrap());
    assert_eq!(count_of(&s, P0, "Insect Token"), 2);
    assert_eq!(loyalty(&s, grist), 5);

    let s = Scenario::new()
        .battlefield(P0, &[GRIST_THE_HUNGER_TIDE])
        .battlefield(P1, &[DAUTHI_VOIDWALKER])
        .library(P0, &[HORNET_NEST, FOREST, FOREST])
        .build();
    let grist = bf(&s, P0, &GRIST_THE_HUNGER_TIDE);
    let s = resolve_top(&use_ability(&s, P0, &GRIST_THE_HUNGER_TIDE, "+1", vec![]).unwrap());
    assert_eq!(s.exile.len(), 2);
    assert_eq!(count_of(&s, P0, "Insect Token"), 2);
    assert_eq!(loyalty(&s, grist), 5);
}

/// Ruling: the reflexive trigger happens though Grist left with its last
/// loyalty.
#[test]
fn grist_destroys_after_spending_its_last_loyalty() {
    let mut s = Scenario::new()
        .battlefield(P0, &[GRIST_THE_HUNGER_TIDE, GRIZZLY_BEARS])
        .battlefield(P1, &[COLOSSAL_DREADMAW])
        .build();
    let grist = bf(&s, P0, &GRIST_THE_HUNGER_TIDE);
    s.objects
        .get_mut(&grist)
        .unwrap()
        .counters
        .insert(CounterKind::Loyalty, 2);
    let (bears, dino) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &COLOSSAL_DREADMAW));
    let s = use_ability(&s, P0, &GRIST_THE_HUNGER_TIDE, "−2", vec![]).unwrap();
    assert!(!there(&s, grist));
    let s = choose(&resolve_top(&s), P0, vec![bears]);
    let s = match s.pending {
        Some(_) => choose_targets(&s, P0, on(dino)),
        None => s,
    };
    assert!(!there(&resolve_top(&s), dino));
}

/// With nothing to take, the revealed cards still go to the bottom.
#[test]
fn lonis_bottoms_what_it_reveals_even_with_nothing_to_take() {
    let clue = || made(cards::token_ids::CLUE);
    let s = Scenario::new()
        .permanent(P0, clue())
        .permanent(P0, clue())
        .battlefield(P0, &[LONIS_CRYPTOZOOLOGIST])
        .library(P1, &[FOREST, LIGHTNING_BOLT, SOL_RING])
        .build();
    let lonis = bf(&s, P0, &LONIS_CRYPTOZOOLOGIST);
    let i = ability_index(&s, lonis, "Sacrifice X Clues");
    let payment = Payment {
        additional: s
            .find_all_on_battlefield(P0, &cards::token_ids::CLUE)
            .into_iter()
            .map(AdditionalCost::Sacrifice)
            .collect(),
        ..Payment::default()
    };
    let s = activate_x(&s, P0, lonis, i, vec![Target::Player(P1)], payment, 2).unwrap();
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = choose(&s, P0, vec![]);
    }
    let library = &s.player(P1).library;
    assert_eq!(library.len(), 3);
    assert_eq!(library[0], in_library(&s, P1, &SOL_RING));
}
