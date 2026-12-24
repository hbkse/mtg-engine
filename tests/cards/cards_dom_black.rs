//! Dominaria (DOM): black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn lose_life_spell(n: i32) -> CardDefinition {
    CardDefinition::instant(OracleId::new("dom-b-bleed"), "Test Bleed", "{0}").spell(
        vec![],
        Effect::LoseLife {
            player: PlayerRef::Controller,
            amount: Amount::Fixed(n),
        },
    )
}

fn cast_test_spell(s: &GameState, name: &str) -> GameState {
    let card = s.find_in_hand_named(P0, name).unwrap();
    resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap())
}

/// Lich's Mastery: at 0 life its controller stays in the game, and gaining
/// life draws that many cards.
#[test]
fn lichs_mastery_keeps_you_in_at_zero_life_and_draws_for_life_gained() {
    let gain = CardDefinition::instant(OracleId::new("dom-b-gain"), "Test Gain", "{0}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Fixed(2),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[LICHS_MASTERY])
        .card_in_hand(P0, gain)
        .unknown_library(P0, 5)
        .life(P0, 0)
        .build();
    let s = cast_test_spell(&s, "Test Gain");
    assert!(s.player(P0).in_game());
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 2, "drew that many");
    assert!(s.player(P0).in_game());
}

/// Losing 3 life with only Lich's Mastery and one card in hand to exile:
/// both are exiled (ruling: exile everything you can), and its leaving
/// the battlefield makes you lose the game.
#[test]
fn lichs_mastery_exiles_for_each_life_lost_then_you_lose() {
    let s = Scenario::new()
        .battlefield(P0, &[LICHS_MASTERY])
        .card_in_hand(P0, lose_life_spell(3))
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let s = cast_test_spell(&s, "Test Bleed");
    assert_eq!(s.player(P0).life, 17);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &LICHS_MASTERY).is_none());
    assert!(s.player(P0).hand.is_empty(), "the Bears exiled too");
    let s = resolve_top(&s);
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P1) });
}

/// With more to exile than life lost, its controller chooses.
#[test]
fn lichs_mastery_lets_you_choose_what_to_exile() {
    let s = Scenario::new()
        .battlefield(P0, &[LICHS_MASTERY, FOREST])
        .card_in_hand(P0, lose_life_spell(1))
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let s = cast_test_spell(&s, "Test Bleed");
    let s = resolve_top(&s);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.player(P0).hand.is_empty());
    assert!(s.find_on_battlefield(P0, &LICHS_MASTERY).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Ruling: while you can't lose the game, an opponent's "you win the
/// game" still ends it.
#[test]
fn lichs_mastery_doesnt_stop_an_opponent_winning() {
    let triumph = CardDefinition::instant(OracleId::new("dom-b-win"), "Test Triumph", "{0}")
        .spell(vec![], Effect::win_the_game());
    let s = Scenario::new()
        .battlefield(P1, &[LICHS_MASTERY])
        .card_in_hand(P0, triumph)
        .build();
    let s = cast_test_spell(&s, "Test Triumph");
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
}

fn on_bf(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn targets_refused(s: &GameState, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn kicked_pool() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    }
}

fn library_len(s: &GameState, p: PlayerId) -> usize {
    s.player(p).library.len()
}

fn saga_main(s: &GameState) -> GameState {
    advance_until(s, |s| s.pending.is_some() || !s.stack.is_empty())
}

/// Cabal Evangel: a vanilla 2/2.
#[test]
fn cabal_evangel_is_a_vanilla_two_two() {
    let s = Scenario::new().battlefield(P0, &[CABAL_EVANGEL]).build();
    assert_eq!(pt(&s, on_bf(&s, P0, &CABAL_EVANGEL)), (2, 2));
}

/// Blessing of Belzenlok: +2/+1, and lifelink only on a legendary creature.
#[test]
fn blessing_of_belzenlok_gives_lifelink_to_legendary_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BAIRD_STEWARD_OF_ARGIVE])
        .hand(P0, &[BLESSING_OF_BELZENLOK, BLESSING_OF_BELZENLOK])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let baird = on_bf(&s, P0, &BAIRD_STEWARD_OF_ARGIVE);
    let plain = resolve_top(&cast(
        &s,
        P0,
        &BLESSING_OF_BELZENLOK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&plain, bears), (4, 3));
    assert!(!plain.has_keyword(bears, Keyword::Lifelink));
    let legend = resolve_top(&cast(
        &s,
        P0,
        &BLESSING_OF_BELZENLOK,
        vec![Target::Object(baird)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&legend, baird), (4, 5));
    assert!(legend.has_keyword(baird, Keyword::Lifelink));
}

/// Cabal Paladin: a historic cast deals 2 damage to each opponent; other
/// spells don't.
#[test]
fn cabal_paladin_burns_on_historic_casts() {
    let s = Scenario::new()
        .battlefield(P0, &[CABAL_PALADIN])
        .hand(P0, &[SOL_RING, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(bolt.stack.len(), 1, "no trigger");
    let c = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    assert_eq!(c.player(P1).life, 18);
    assert_eq!(c.player(P0).life, 20);
}

/// Caligo Skin-Witch: kicked, each opponent discards two cards.
#[test]
fn caligo_skin_witch_makes_opponents_discard_when_kicked() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[CALIGO_SKIN_WITCH])
            .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS])
            .mana(P0, ManaType::Black, 6)
            .build()
    };
    let s = setup();
    let c = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CALIGO_SKIN_WITCH,
        vec![],
        kicked_pool(),
    )));
    assert!(matches!(c.pending, Some(Decision::EffectChoice { .. })));
    let hand = c.player(P1).hand.clone();
    let c = choose(&c, P1, hand[..2].to_vec());
    assert_eq!(c.player(P1).hand.len(), 1);
    assert_eq!(c.player(P1).graveyard.len(), 2);
    let s = setup();
    let plain = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CALIGO_SKIN_WITCH,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(plain.player(P1).hand.len(), 3);
}

/// Cast Down: destroys a nonlegendary creature, not a legendary one.
#[test]
fn cast_down_refuses_legendary_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, BAIRD_STEWARD_OF_ARGIVE])
        .hand(P0, &[CAST_DOWN])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    let baird = on_bf(&s, P1, &BAIRD_STEWARD_OF_ARGIVE);
    assert!(
        try_cast(
            &s,
            P0,
            &CAST_DOWN,
            vec![Target::Object(baird)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CAST_DOWN,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Chainer's Torment I and II: 2 damage to each opponent, gain 2 life.
#[test]
fn chainers_torment_drains_on_chapter_one() {
    let s = Scenario::new()
        .hand(P0, &[CHAINERS_TORMENT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CHAINERS_TORMENT,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

/// Chainer's Torment III: an X/X Nightmare Horror, X half your life total
/// rounded up, which deals X damage to you (X, not its power).
#[test]
fn chainers_torment_chapter_three_makes_a_sized_token() {
    let play = |life: i32| {
        let s = Scenario::new()
            .step(Step::Draw)
            .battlefield(P0, &[CHAINERS_TORMENT])
            .counters(P0, &CHAINERS_TORMENT, CounterKind::lore(), 1)
            .life(P0, life)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = saga_main(&s);
        resolve_top(&s)
    };
    let s = play(15);
    let horror = s
        .find_on_battlefield_named(P0, "Nightmare Horror Token")
        .unwrap();
    assert_eq!(pt(&s, horror), (8, 8));
    assert_eq!(s.player(P0).life, 7);
    let s = play(14);
    let horror = s
        .find_on_battlefield_named(P0, "Nightmare Horror Token")
        .unwrap();
    assert_eq!(pt(&s, horror), (7, 7));
    assert_eq!(s.player(P0).life, 7);
}

/// Demonic Vigor: +1/+1, and the creature card returns to its owner's
/// hand when the enchanted creature dies.
#[test]
fn demonic_vigor_returns_the_creature_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &DEMONIC_VIGOR, P0, &GRIZZLY_BEARS)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (3, 3));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&act(&s, GameAction::pass(P1)));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &DEMONIC_VIGOR).is_none());
}

/// Demonlord Belzenlok: exiles until a nonland card, repeating while its
/// mana value is 4 or more; one damage per card put in hand, dealt once.
#[test]
fn demonlord_belzenlok_repeats_on_big_cards() {
    let play = |library: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[DEMONLORD_BELZENLOK])
            .library(P0, library)
            .mana(P0, ManaType::Black, 6)
            .build();
        resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &DEMONLORD_BELZENLOK,
            vec![],
            Payment::from_pool(),
        )))
    };
    // A small card stops it.
    let s = play(&[FOREST, GRIZZLY_BEARS, ISLAND]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(library_len(&s, P0), 1);
    // Mana value 4: repeat; the lands stay exiled; one batch of damage.
    let s = play(&[FOREST, HILL_GIANT, ISLAND, GRIZZLY_BEARS, MOUNTAIN]);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(library_len(&s, P0), 1);
    assert!(
        s.find_in_graveyard(P0, &FOREST).is_none(),
        "exiled, not milled"
    );
    // Only lands: nothing to put into hand, no damage.
    let s = play(&[FOREST, ISLAND]);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(library_len(&s, P0), 0);
    let belz = on_bf(&s, P0, &DEMONLORD_BELZENLOK);
    assert!(s.has_keyword(belz, Keyword::Flying) && s.has_keyword(belz, Keyword::Trample));
}

/// Divest: you choose an artifact or creature card from the target's hand,
/// and they discard it.
#[test]
fn divest_takes_an_artifact_or_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[DIVEST])
        .hand(P1, &[GRIZZLY_BEARS, FOREST, SOL_RING])
        .mana(P0, ManaType::Black, 1)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &DIVEST,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let forest = c.find_in_hand(P1, &FOREST).unwrap();
    let ring = c.find_in_hand(P1, &SOL_RING).unwrap();
    assert!(
        apply(
            &c,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let c = choose(&c, P0, vec![ring]);
    assert!(c.find_in_graveyard(P1, &SOL_RING).is_some());
    assert_eq!(c.player(P1).hand.len(), 2);
}

/// Dread Shade: {B}: +1/+1 until end of turn, repeatable.
#[test]
fn dread_shade_pumps_for_black_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAD_SHADE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let shade = on_bf(&s, P0, &DREAD_SHADE);
    let i = ability_index(&s, shade, "+1/+1 until end of turn");
    let s = resolve_top(&activate(&s, P0, shade, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, shade, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, shade), (5, 5));
}

/// Drudge Sentinel: {3} taps it and makes it indestructible, even if it's
/// already tapped (ruling).
#[test]
fn drudge_sentinel_taps_and_becomes_indestructible() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[DRUDGE_SENTINEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let sentinel = on_bf(&s, P0, &DRUDGE_SENTINEL);
    let i = ability_index(&s, sentinel, "Tap this creature");
    let s = resolve_top(&activate(&s, P0, sentinel, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(sentinel, Keyword::Indestructible));
    assert!(s.object(sentinel).unwrap().tapped);
}

/// Eviscerate: destroys any creature.
#[test]
fn eviscerate_destroys_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BAIRD_STEWARD_OF_ARGIVE])
        .hand(P0, &[EVISCERATE])
        .mana(P0, ManaType::Black, 4)
        .build();
    let baird = on_bf(&s, P1, &BAIRD_STEWARD_OF_ARGIVE);
    let s = resolve_top(&cast(
        &s,
        P0,
        &EVISCERATE,
        vec![Target::Object(baird)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &BAIRD_STEWARD_OF_ARGIVE).is_some());
}

/// Fungal Infection: -1/-1 and a Saproling, even when the target dies.
#[test]
fn fungal_infection_shrinks_and_makes_a_saproling() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[FUNGAL_INFECTION, FUNGAL_INFECTION])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    let lions = on_bf(&s, P1, &SAVANNAH_LIONS);
    let a = resolve_top(&cast(
        &s,
        P0,
        &FUNGAL_INFECTION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&a, bears), (1, 1));
    assert_eq!(count_named(&a, P0, "Saproling Token"), 1);
    let b = resolve_top(&cast(
        &s,
        P0,
        &FUNGAL_INFECTION,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(b.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(count_named(&b, P0, "Saproling Token"), 1);
}

/// Josu Vess: kicked, eight 2/2 Zombie Knights with menace.
#[test]
fn josu_vess_makes_eight_zombie_knights_when_kicked() {
    let play = |kicked: bool| {
        let s = Scenario::new()
            .hand(P0, &[JOSU_VESS_LICH_KNIGHT])
            .mana(P0, ManaType::Black, 10)
            .build();
        let pay = if kicked {
            kicked_pool()
        } else {
            Payment::from_pool()
        };
        resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &JOSU_VESS_LICH_KNIGHT,
            vec![],
            pay,
        )))
    };
    let s = play(true);
    assert_eq!(count_named(&s, P0, "Zombie Knight Token"), 8);
    let knight = s
        .find_on_battlefield_named(P0, "Zombie Knight Token")
        .unwrap();
    assert!(s.object(knight).unwrap().card.is_token);
    assert_eq!(pt(&s, knight), (2, 2));
    assert!(s.has_keyword(knight, Keyword::Menace));
    let josu = on_bf(&s, P0, &JOSU_VESS_LICH_KNIGHT);
    assert_eq!(pt(&s, josu), (4, 5));
    assert!(s.has_keyword(josu, Keyword::Menace));
    let s = play(false);
    assert_eq!(count_named(&s, P0, "Zombie Knight Token"), 0);
}

/// The Eldest Reborn I: each opponent sacrifices a creature or planeswalker
/// of their choice.
#[test]
fn the_eldest_reborn_chapter_one_sacrifices() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[THE_ELDEST_REBORN])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &THE_ELDEST_REBORN,
        vec![],
        Payment::from_pool(),
    )));
    let giant = on_bf(&s, P1, &HILL_GIANT);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let s = choose(&s, P1, vec![giant]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

/// The Eldest Reborn II: each opponent discards a card.
#[test]
fn the_eldest_reborn_chapter_two_discards() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_ELDEST_REBORN])
        .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[SAVANNAH_LIONS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = saga_main(&s);
    let s = resolve_top(&s);
    let hand = s.player(P1).hand.clone();
    let s = choose(&s, P1, vec![hand[0]]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
}

/// The Eldest Reborn III: a creature or planeswalker card from any
/// graveyard onto the battlefield under your control.
#[test]
fn the_eldest_reborn_chapter_three_reanimates_from_any_graveyard() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_ELDEST_REBORN])
        .counters(P0, &THE_ELDEST_REBORN, CounterKind::lore(), 1)
        .graveyard(P1, &[HILL_GIANT, SOL_RING])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let ring = s.find_in_graveyard(P1, &SOL_RING).unwrap();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let t = saga_main(&s);
    assert!(targets_refused(&t, vec![Target::Object(ring)]));
    let t = resolve_top(&choose_targets(&t, P0, vec![Target::Object(giant)]));
    assert!(t.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Final Parting: search for two cards, one to hand and the other to the
/// graveyard, then shuffle.
#[test]
fn final_parting_splits_two_searched_cards() {
    let s = Scenario::new()
        .hand(P0, &[FINAL_PARTING])
        .library(P0, &[FOREST, ISLAND, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let mut c = resolve_top(&cast(&s, P0, &FINAL_PARTING, vec![], Payment::from_pool()));
    assert!(c.pending.is_some(), "asks which cards to find");
    let bears = find_in_library(&c, P0, &GRIZZLY_BEARS).unwrap();
    let giant = find_in_library(&c, P0, &HILL_GIANT).unwrap();
    c = choose(&c, P0, vec![bears, giant]);
    assert!(c.pending.is_some(), "asks which one goes to hand");
    let giant = find_in_library(&c, P0, &HILL_GIANT).unwrap();
    c = choose(&c, P0, vec![giant]);
    assert!(c.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(c.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(library_len(&c, P0), 2);
}

/// Kazarov: a +1/+1 counter whenever a creature an opponent controls is
/// dealt damage (once per damage event, none for your own creatures);
/// {3}{R} deals 2 damage to a creature.
#[test]
fn kazarov_grows_when_opposing_creatures_are_dealt_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[KAZAROV_SENGIR_PUREBLOOD, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 8)
        .build();
    let kazarov = on_bf(&s, P0, &KAZAROV_SENGIR_PUREBLOOD);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    assert!(s.has_keyword(kazarov, Keyword::Flying));
    let i = ability_index(&s, kazarov, "2 damage to target creature");
    let own = resolve_top(
        &activate(
            &s,
            P0,
            kazarov,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&own, kazarov), 0, "own creature");
    let c = activate(
        &s,
        P0,
        kazarov,
        i,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    )
    .unwrap();
    let c = resolve_top(&c);
    let c = if c.stack.is_empty() {
        c
    } else {
        resolve_top(&c)
    };
    assert_eq!(plus_counters(&c, kazarov), 1);
    assert_eq!(pt(&c, kazarov), (5, 5));
}

/// Lingering Phantom: casting a historic spell lets you pay {B} to return
/// it from your graveyard to your hand; declining leaves it there.
#[test]
fn lingering_phantom_returns_from_the_graveyard() {
    let setup = || {
        Scenario::new()
            .graveyard(P0, &[LINGERING_PHANTOM])
            .hand(P0, &[SOL_RING])
            .mana(P0, ManaType::Colorless, 1)
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    let s = setup();
    let c = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    let c = resolve_top(&c);
    let paid = pay(&c, P0, Some(Payment::from_pool()));
    assert!(paid.find_in_hand(P0, &LINGERING_PHANTOM).is_some());
    let declined = pay(&c, P0, None);
    assert!(declined.find_in_graveyard(P0, &LINGERING_PHANTOM).is_some());
    // A nonhistoric spell doesn't trigger it.
    let bolt = Scenario::new()
        .graveyard(P0, &[LINGERING_PHANTOM])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bolt = cast(
        &bolt,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(bolt.stack.len(), 1);
}

/// Phyrexian Scriptures I: a +1/+1 counter on up to one creature, which
/// becomes an artifact.
#[test]
fn phyrexian_scriptures_chapter_one_makes_an_artifact_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[PHYREXIAN_SCRIPTURES])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let entered = resolve_top(&cast(
        &s,
        P0,
        &PHYREXIAN_SCRIPTURES,
        vec![],
        Payment::from_pool(),
    ));
    let none = resolve_top(&choose_targets(&entered, P0, vec![Target::Unchosen]));
    assert_eq!(plus_counters(&none, bears), 0);
    let c = resolve_top(&choose_targets(&entered, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&c, bears), 1);
    assert!(
        c.characteristics(bears)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
    assert!(
        c.characteristics(bears)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
}

/// Phyrexian Scriptures II: destroy all nonartifact creatures.
#[test]
fn phyrexian_scriptures_chapter_two_destroys_nonartifact_creatures() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(
            P0,
            &[PHYREXIAN_SCRIPTURES, GRIZZLY_BEARS, CRYSTAL_BARRICADE],
        )
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = resolve_top(&saga_main(&s));
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(c.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(c.find_on_battlefield(P0, &CRYSTAL_BARRICADE).is_some());
}

/// Phyrexian Scriptures III: exile all opponents' graveyards, not yours.
#[test]
fn phyrexian_scriptures_chapter_three_exiles_opponents_graveyards() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[PHYREXIAN_SCRIPTURES])
        .counters(P0, &PHYREXIAN_SCRIPTURES, CounterKind::lore(), 1)
        .graveyard(P0, &[FOREST])
        .graveyard(P1, &[ISLAND, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = resolve_top(&saga_main(&s));
    assert!(c.player(P1).graveyard.is_empty());
    assert!(
        c.find_in_graveyard(P0, &FOREST).is_some(),
        "own graveyard untouched"
    );
    assert!(c.exile.len() >= 2);
}

/// Rat Colony: +1/+0 for each other Rat you control.
#[test]
fn rat_colony_counts_other_rats() {
    let s = Scenario::new()
        .battlefield(P0, &[RAT_COLONY, RAT_COLONY, RAT_COLONY])
        .battlefield(P1, &[RAT_COLONY])
        .build();
    let rats = s.find_all_on_battlefield(P0, &RAT_COLONY);
    assert_eq!(pt(&s, rats[0]), (4, 1));
    let alone = Scenario::new()
        .battlefield(P0, &[RAT_COLONY])
        .battlefield(P1, &[RAT_COLONY])
        .build();
    assert_eq!(pt(&alone, on_bf(&alone, P0, &RAT_COLONY)), (2, 1));
}

/// Rite of Belzenlok I and II: two 0/1 Clerics each; III: a 6/6 flying,
/// trample Demon.
#[test]
fn rite_of_belzenlok_makes_clerics_then_a_demon() {
    let s = Scenario::new()
        .hand(P0, &[RITE_OF_BELZENLOK])
        .mana(P0, ManaType::Black, 4)
        .build();
    let c = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &RITE_OF_BELZENLOK,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(count_named(&c, P0, "Cleric Token"), 2);
    let cleric = c.find_on_battlefield_named(P0, "Cleric Token").unwrap();
    assert_eq!(pt(&c, cleric), (0, 1));

    let three = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[RITE_OF_BELZENLOK])
        .counters(P0, &RITE_OF_BELZENLOK, CounterKind::lore(), 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = resolve_top(&saga_main(&three));
    let demon = c.find_on_battlefield_named(P0, "Demon Token").unwrap();
    assert_eq!(pt(&c, demon), (6, 6));
    assert!(c.has_keyword(demon, Keyword::Flying));
    assert!(c.has_keyword(demon, Keyword::Trample));
}

/// Settle the Score: exile a creature, then two loyalty counters on a
/// planeswalker you control (chosen on resolution); with none, only the
/// exile.
#[test]
fn settle_the_score_exiles_and_adds_loyalty() {
    let walker = || {
        CardDefinition::planeswalker(
            OracleId::new("test-walker"),
            "Test Walker",
            "{0}",
            "Gideon",
            3,
        )
    };
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .permanent(P0, walker())
        .hand(P0, &[SETTLE_THE_SCORE])
        .mana(P0, ManaType::Black, 4)
        .build();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let w = s.find_on_battlefield_named(P0, "Test Walker").unwrap();
    let before = s
        .object(w)
        .unwrap()
        .counters
        .get(&CounterKind::Loyalty)
        .copied()
        .unwrap_or(0);
    let mut c = resolve_top(&cast(
        &s,
        P0,
        &SETTLE_THE_SCORE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    if c.pending.is_some() {
        c = choose(&c, P0, vec![w]);
    }
    assert!(c.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let after = c
        .object(w)
        .unwrap()
        .counters
        .get(&CounterKind::Loyalty)
        .copied()
        .unwrap_or(0);
    assert_eq!(after, before + 2);

    let none = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SETTLE_THE_SCORE])
        .mana(P0, ManaType::Black, 4)
        .build();
    let giant = on_bf(&none, P1, &HILL_GIANT);
    let none = resolve_top(&cast(
        &none,
        P0,
        &SETTLE_THE_SCORE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(none.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(none.pending.is_none());
}

/// Stronghold Confessor: menace; kicked, it enters with two +1/+1 counters.
#[test]
fn stronghold_confessor_is_bigger_when_kicked() {
    let play = |kicked: bool| {
        let s = Scenario::new()
            .hand(P0, &[STRONGHOLD_CONFESSOR])
            .mana(P0, ManaType::Black, 4)
            .build();
        let pay = if kicked {
            kicked_pool()
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&cast(&s, P0, &STRONGHOLD_CONFESSOR, vec![], pay));
        let id = on_bf(&s, P0, &STRONGHOLD_CONFESSOR);
        (s, id)
    };
    let (s, id) = play(false);
    assert_eq!(pt(&s, id), (1, 1));
    assert!(s.has_keyword(id, Keyword::Menace));
    let (s, id) = play(true);
    assert_eq!(pt(&s, id), (3, 3));
}

/// Thallid Omnivore: sacrifice another creature for +2/+2; gain 2 life only
/// if a Saproling was sacrificed.
#[test]
fn thallid_omnivore_gains_life_for_saprolings() {
    let s = Scenario::new()
        .battlefield(P0, &[THALLID_OMNIVORE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[FUNGAL_INFECTION])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let omnivore = on_bf(&s, P0, &THALLID_OMNIVORE);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, omnivore, "Sacrifice another creature");
    let with_bears = resolve_top(
        &activate(
            &s,
            P0,
            omnivore,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(pt(&with_bears, omnivore), (5, 5));
    assert_eq!(with_bears.player(P0).life, 20);
    assert!(with_bears.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    // Make a Saproling token, then sacrifice it.
    let c = resolve_top(&cast(
        &s,
        P0,
        &FUNGAL_INFECTION,
        vec![Target::Object(giant)],
        Payment {
            ..Payment::tap(&[])
        },
    ));
    let sap = c.find_on_battlefield_named(P0, "Saproling Token").unwrap();
    let c = resolve_top(
        &activate(
            &c,
            P0,
            omnivore,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(sap)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(pt(&c, omnivore), (5, 5));
    assert_eq!(c.player(P0).life, 22);
}

/// Thallid Soothsayer: {2}, sacrifice a creature (itself included): draw.
#[test]
fn thallid_soothsayer_sacrifices_for_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[THALLID_SOOTHSAYER, GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Black, 4)
        .build();
    let sooth = on_bf(&s, P0, &THALLID_SOOTHSAYER);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, sooth, "Sacrifice a creature");
    let pay = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    let a = resolve_top(&activate(&s, P0, sooth, i, vec![], pay(bears)).unwrap());
    assert!(a.find_in_hand(P0, &FOREST).is_some());
    assert!(a.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let b = resolve_top(&activate(&s, P0, sooth, i, vec![], pay(sooth)).unwrap());
    assert!(b.find_in_hand(P0, &FOREST).is_some());
    assert!(b.find_in_graveyard(P0, &THALLID_SOOTHSAYER).is_some());
}

/// Torgaar: sacrificed creatures reduce its cost by {2} each (never below
/// {B}{B}); when it enters, a player's life total becomes 10.
#[test]
fn torgaar_costs_less_and_halves_a_life_total() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, CABAL_EVANGEL])
        .hand(P0, &[TORGAAR_FAMINE_INCARNATE])
        .mana(P0, ManaType::Black, 4)
        .life(P1, 25)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let lions = on_bf(&s, P0, &SAVANNAH_LIONS);
    let evangel = on_bf(&s, P0, &CABAL_EVANGEL);
    let sac = |ids: &[ObjectId]| Payment {
        additional: ids.iter().map(|i| AdditionalCost::Sacrifice(*i)).collect(),
        ..Payment::from_pool()
    };
    assert!(try_cast(&s, P0, &TORGAAR_FAMINE_INCARNATE, vec![], sac(&[bears])).is_err());
    let c = cast(
        &s,
        P0,
        &TORGAAR_FAMINE_INCARNATE,
        vec![],
        sac(&[bears, lions, evangel]),
    );
    let c = resolve_top(&c);
    assert!(
        c.find_on_battlefield(P0, &TORGAAR_FAMINE_INCARNATE)
            .is_some()
    );
    let c = resolve_top(&choose_targets(&c, P0, vec![Target::Player(P1)]));
    assert_eq!(c.player(P1).life, 10);
    let low = resolve_top(&choose_targets(
        &resolve_top(&cast(
            &s,
            P0,
            &TORGAAR_FAMINE_INCARNATE,
            vec![],
            sac(&[bears, lions, evangel]),
        )),
        P0,
        vec![Target::Player(P0)],
    ));
    assert_eq!(low.player(P0).life, 10, "20 down to 10");
}

/// Urgoros: combat damage to a player makes them discard at random; with
/// an empty hand you draw a card instead.
#[test]
fn urgoros_discards_or_draws() {
    let play = |hand: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[URGOROS_THE_EMPTY_ONE])
            .hand(P1, hand)
            .library(P0, &[FOREST, ISLAND])
            .unknown_library(P1, 5)
            .build();
        let u = on_bf(&s, P0, &URGOROS_THE_EMPTY_ONE);
        let s = hit_unblocked(&s, u);
        resolve_top(&s)
    };
    let one = play(&[GRIZZLY_BEARS]);
    assert_eq!(one.player(P1).life, 16);
    assert!(one.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(one.find_in_hand(P0, &FOREST).is_none(), "no draw");
    let none = play(&[]);
    assert!(none.find_in_hand(P0, &FOREST).is_some());
}

/// Vicious Offering: -2/-2, or -5/-5 when kicked by sacrificing a creature.
#[test]
fn vicious_offering_is_bigger_when_kicked() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[VICIOUS_OFFERING])
        .mana(P0, ManaType::Black, 2)
        .build();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let lions = on_bf(&s, P0, &SAVANNAH_LIONS);
    let plain = resolve_top(&cast(
        &s,
        P0,
        &VICIOUS_OFFERING,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&plain, giant), (1, 1));
    let kicked = resolve_top(&cast(
        &s,
        P0,
        &VICIOUS_OFFERING,
        vec![Target::Object(giant)],
        Payment {
            additional: vec![
                AdditionalCost::Kicker { times: 1 },
                AdditionalCost::Sacrifice(lions),
            ],
            ..Payment::from_pool()
        },
    ));
    assert!(kicked.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(kicked.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
}

/// Whisper: tap and sacrifice two creatures (it may be one of them) to
/// return a creature card from your graveyard to the battlefield.
#[test]
fn whisper_sacrifices_two_creatures_to_reanimate() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[WHISPER_BLOOD_LITURGIST, GRIZZLY_BEARS, SAVANNAH_LIONS],
        )
        .graveyard(P0, &[HILL_GIANT, SOL_RING])
        .graveyard(P1, &[AVEN_SENTRY])
        .build();
    let whisper = on_bf(&s, P0, &WHISPER_BLOOD_LITURGIST);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let lions = on_bf(&s, P0, &SAVANNAH_LIONS);
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let theirs = s.find_in_graveyard(P1, &AVEN_SENTRY).unwrap();
    let i = ability_index(&s, whisper, "Sacrifice two creatures");
    let pay = |a: ObjectId, b: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(a), AdditionalCost::Sacrifice(b)],
        ..Payment::default()
    };
    for bad in [ring, theirs] {
        assert!(
            activate(
                &s,
                P0,
                whisper,
                i,
                vec![Target::Object(bad)],
                pay(bears, lions)
            )
            .is_err()
        );
    }
    let c = resolve_top(
        &activate(
            &s,
            P0,
            whisper,
            i,
            vec![Target::Object(giant)],
            pay(bears, lions),
        )
        .unwrap(),
    );
    assert!(c.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(c.object(whisper).unwrap().tapped);
    // Whisper can sacrifice itself as one of the two.
    let c = resolve_top(
        &activate(
            &s,
            P0,
            whisper,
            i,
            vec![Target::Object(giant)],
            pay(whisper, bears),
        )
        .unwrap(),
    );
    assert!(c.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(c.find_in_graveyard(P0, &WHISPER_BLOOD_LITURGIST).is_some());
}

/// Windgrace Acolyte: flying; mill three and gain 3 life.
#[test]
fn windgrace_acolyte_mills_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[WINDGRACE_ACOLYTE])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &WINDGRACE_ACOLYTE,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.has_keyword(on_bf(&s, P0, &WINDGRACE_ACOLYTE), Keyword::Flying));
    assert_eq!(library_len(&s, P0), 3);
    assert_eq!(s.player(P0).life, 23);
}

/// Yawgmoth's Vile Offering: castable only with a legendary creature or
/// planeswalker; reanimates from any graveyard, destroys a creature or
/// planeswalker (both optional), then exiles itself.
#[test]
fn yawgmoths_vile_offering_reanimates_destroys_and_exiles() {
    let setup = |legend: bool| {
        let board: &[OracleId] = if legend {
            &[BAIRD_STEWARD_OF_ARGIVE]
        } else {
            &[GRIZZLY_BEARS]
        };
        Scenario::new()
            .battlefield(P0, board)
            .battlefield(P1, &[HILL_GIANT])
            .graveyard(P1, &[AVEN_SENTRY, SOL_RING])
            .hand(P0, &[YAWGMOTHS_VILE_OFFERING])
            .mana(P0, ManaType::Black, 5)
            .build()
    };
    let no = setup(false);
    assert!(
        try_cast(
            &no,
            P0,
            &YAWGMOTHS_VILE_OFFERING,
            vec![Target::Unchosen, Target::Unchosen],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = setup(true);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let sentry = s.find_in_graveyard(P1, &AVEN_SENTRY).unwrap();
    let ring = s.find_in_graveyard(P1, &SOL_RING).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &YAWGMOTHS_VILE_OFFERING,
            vec![Target::Object(ring), Target::Unchosen],
            Payment::from_pool()
        )
        .is_err()
    );
    let c = resolve_top(&cast(
        &s,
        P0,
        &YAWGMOTHS_VILE_OFFERING,
        vec![Target::Object(sentry), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P0, &AVEN_SENTRY).is_some());
    assert!(c.find_on_battlefield(P1, &HILL_GIANT).is_none());
    exiled(&c, &YAWGMOTHS_VILE_OFFERING);
    let none = resolve_top(&cast(
        &s,
        P0,
        &YAWGMOTHS_VILE_OFFERING,
        vec![Target::Unchosen, Target::Unchosen],
        Payment::from_pool(),
    ));
    assert!(none.find_on_battlefield(P1, &HILL_GIANT).is_some());
    exiled(&none, &YAWGMOTHS_VILE_OFFERING);
}

/// Final Parting: "search your library for two cards" has no stated
/// quality, so it must find two when the library has two or more (rule
/// 701.23d).
#[test]
fn final_parting_must_find_two_cards() {
    let s = Scenario::new()
        .hand(P0, &[FINAL_PARTING])
        .library(P0, &[FOREST, ISLAND, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let c = resolve_top(&cast(&s, P0, &FINAL_PARTING, vec![], Payment::from_pool()));
    let bears = find_in_library(&c, P0, &GRIZZLY_BEARS).unwrap();
    for objects in [vec![], vec![bears]] {
        let refused = apply(
            &c,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        );
        assert!(refused.is_err(), "must find two");
    }
}
