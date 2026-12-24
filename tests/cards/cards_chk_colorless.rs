//! Behaviour tests for the colorless Champions of Kamigawa (CHK) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// Hankyu: the counters are on the Equipment, removing them all is the cost,
/// and the equipped creature deals the damage.
#[test]
fn hankyu_shoots_with_all_its_aim_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &HANKYU, P0, &GRIZZLY_BEARS)
        .counters(P0, &HANKYU, CounterKind::Named("aim".into()), 3)
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let hankyu = on(&s, P0, &HANKYU);
    let i = ability_index(&s, bears, "Remove all aim counters");
    let aim = CounterKind::Named("aim".into());
    let paid = Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            hankyu,
            aim.clone(),
            3,
        )])],
        ..Payment::default()
    };
    let s = activate(&s, P0, bears, i, vec![Target::Player(P1)], paid).unwrap();
    assert!(
        !s.object(hankyu).unwrap().counters.contains_key(&aim),
        "a cost"
    );
    assert_eq!(resolve_top(&s).player(P1).life, 17);
}

/// Oathkeeper: a Samurai card comes back under your control as the equipped
/// creature dies; as Oathkeeper itself dies, the creature it was on is exiled.
#[test]
fn oathkeeper_returns_samurai_and_takes_its_bearer_along() {
    let build = |host: &OracleId| {
        Scenario::new()
            .battlefield(P0, std::slice::from_ref(host))
            .attached(P0, &OATHKEEPER_TAKENOS_DAISHO, P0, host)
            .hand(P0, &[MURDER, DISENCHANT])
            .mana(P0, ManaType::Black, 3)
            .mana(P0, ManaType::White, 2)
            .build()
    };
    for (host, back) in [(DEVOTED_RETAINER, true), (GRIZZLY_BEARS, false)] {
        let s = build(&host);
        let id = on(&s, P0, &host);
        let s = resolve_top(&go(&s, P0, &MURDER, vec![Target::Object(id)]));
        let s = resolve_top(&s);
        assert_eq!(s.find_on_battlefield(P0, &host).is_some(), back);
        let s = build(&host);
        let sword = on(&s, P0, &OATHKEEPER_TAKENOS_DAISHO);
        let s = resolve_top(&go(&s, P0, &DISENCHANT, vec![Target::Object(sword)]));
        let s = resolve_top(&s);
        assert!(s.find_on_battlefield(P0, &host).is_none());
        assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    }
}

/// Tatsumasa comes back when the Dragon it made dies.
#[test]
fn tatsumasa_returns_as_its_dragon_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[TATSUMASA_THE_DRAGONS_FANG])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Colorless, 6)
        .mana(P0, ManaType::Black, 3)
        .build();
    let sword = on(&s, P0, &TATSUMASA_THE_DRAGONS_FANG);
    let i = ability_index(&s, sword, "Exile Tatsumasa");
    let paid = Payment::from_pool();
    let s = resolve_top(&activate(&s, P0, sword, i, vec![], paid).unwrap());
    assert!(
        s.find_on_battlefield(P0, &TATSUMASA_THE_DRAGONS_FANG)
            .is_none()
    );
    let dragon = s.battlefield[0];
    assert_eq!((s.power(dragon), s.toughness(dragon)), (Some(5), Some(5)));
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(dragon)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(
        s.find_on_battlefield(P0, &TATSUMASA_THE_DRAGONS_FANG)
            .is_some()
    );
}

/// Uba Mask: a draw becomes a face-up exile, playable by that player this
/// turn only.
#[test]
fn uba_mask_plays_from_exile_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[UBA_MASK])
        .hand(P0, &[REACH_THROUGH_MISTS])
        .library(P0, &[ISLAND, ISLAND, FOREST])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&go(&s, P0, &REACH_THROUGH_MISTS, vec![]));
    assert!(s.player(P0).hand.is_empty());
    let card = exiled_owned_by(&s, P0)[0];
    apply(
        &s,
        GameAction::play_land(P0, card).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, card).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert_eq!(exiled_owned_by(&s, P0).len(), 2, "the draw step's too");
}

/// Kusari-Gama: damage to a blocker splashes on the defending player's other
/// creatures, dealt by the Equipment.
#[test]
fn kusari_gama_splashes_the_other_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT, SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS, LANTERN_KAMI])
        .attached(P0, &KUSARI_GAMA, P0, &HILL_GIANT)
        .build();
    let giant = on(&s, P0, &HILL_GIANT);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    let s = advance_until(&block(&s, P1, bears, giant), |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &LANTERN_KAMI).is_none());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

/// Moonring Mirror: the swap takes back what was exiled before, not the hand
/// just exiled.
#[test]
fn moonring_mirror_swaps_hands() {
    let s = Scenario::new()
        .battlefield(P0, &[MOONRING_MIRROR])
        .hand(P0, &[REACH_THROUGH_MISTS, SWAMP])
        .library(P0, &[FOREST, FOREST, ISLAND, FOREST])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&go(&s, P0, &REACH_THROUGH_MISTS, vec![]));
    let s = resolve_top(&s);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let hand = s.player(P0).hand.len();
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(exiled_owned_by(&s, P0).len(), hand);
}

/// Casts the first exiled card offered, free.
fn cast_free(s: &GameState, targets: Vec<Target>) -> GameState {
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastAnyOf { cards, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected cards to cast, got {:?}", s.pending)
    };
    cast_from(s, P0, cards[0], targets, free()).unwrap()
}

/// Shell of the Last Kappa exiles a spell aimed at you, then casts it free
/// though it's been sacrificed for the cost.
#[test]
fn shell_of_the_last_kappa_throws_a_spell_back() {
    let s = Scenario::new()
        .battlefield(P0, &[SHELL_OF_THE_LAST_KAPPA])
        .hand(P1, &[LIGHTNING_BOLT])
        .unknown_library(P1, 5)
        .library(P0, &[FOREST; 5])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let shell = on(&s, P0, &SHELL_OF_THE_LAST_KAPPA);
    let s = act(&s, GameAction::pass(P0));
    let s = go(&s, P1, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    let mtg_engine::stack::StackSource::Spell(bolt) = s.stack[0].source else {
        panic!("a spell")
    };
    let s = act(&s, GameAction::pass(P1));
    let s = activate(
        &s,
        P0,
        shell,
        0,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!((s.player(P0).life, exiled_owned_by(&s, P1).len()), (20, 1));
    let mut s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    s.player_mut(P0).mana_pool.add(ManaType::Colorless, 3);
    let s = activate(&s, P0, shell, 1, vec![], Payment::from_pool()).unwrap();
    let s = cast_free(&resolve_top(&s), vec![Target::Player(P1)]);
    assert_eq!(resolve_stack(&s).player(P1).life, 17);
}
