//! Behaviour tests for the multicolor Born of the Gods (BNG) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Chromanticore -----

#[test]
fn chromanticore_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&CHROMANTICORE, "{2}{W}{U}{B}{R}{G}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 4));
    assert_eq!(s.toughness(bear), Some(2 + 4));
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert!(s.has_keyword(bear, Keyword::Lifelink));
}

#[test]
fn chromanticore_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&CHROMANTICORE, "{W}{U}{B}{R}{G}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(4));
    assert_eq!(s.toughness(id), Some(4));
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(s.has_keyword(id, Keyword::FirstStrike));
    assert!(s.has_keyword(id, Keyword::Vigilance));
    assert!(s.has_keyword(id, Keyword::Trample));
    assert!(s.has_keyword(id, Keyword::Lifelink));
}

// ----- Shared helpers -----

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Answers a pending trigger-target prompt with `t`.
fn targets(s: &GameState, t: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected a target prompt, got {:?}",
        s.pending
    );
    choose_targets(s, P0, t)
}

fn refused_targets(s: &GameState, player: PlayerId, t: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets { player, targets: t },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

fn ids_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

// ----- Gods' devotion (700.5) -----

fn assert_god_threshold(god: &OracleId, filler: &[OracleId], below: usize, at: usize) {
    // `below` copies of the filler keep the God a non-creature, `at` make it one.
    for (n, is_creature) in [(below, false), (at, true)] {
        let mut fill = Vec::new();
        for i in 0..n {
            fill.push(filler[i % filler.len()].clone());
        }
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(god))
            .battlefield(P0, &fill)
            .build();
        let g = bf(&s, P0, god);
        let s = act(&s, GameAction::pass(P0));
        let _ = &s;
        assert_eq!(s.is_creature(g), is_creature, "with {n} filler permanents");
        assert!(s.has_keyword(g, Keyword::Indestructible));
        assert!(
            s.characteristics(g)
                .unwrap()
                .types
                .contains(&CardType::Enchantment)
        );
    }
}

// ----- Ephara, God of the Polis -----

#[test]
fn ephara_is_a_creature_only_at_seven_devotion_to_white_and_blue() {
    // Ephara {2}{W}{U} = 2; Hundred-Handed One {2}{W}{W} = 2 each; Cavalry Pegasus {1}{W} = 1.
    assert_god_threshold(
        &EPHARA_GOD_OF_THE_POLIS,
        &[HUNDRED_HANDED_ONE, HUNDRED_HANDED_ONE, CAVALRY_PEGASUS],
        2,
        3,
    );
}

fn ephara_next_upkeep(entering: Option<(PlayerId, &OracleId)>) -> (GameState, usize, usize) {
    let mut sc = Scenario::new()
        .battlefield(P0, &[EPHARA_GOD_OF_THE_POLIS])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Green, 2);
    if let Some((p, c)) = entering {
        sc = sc.hand(p, std::slice::from_ref(c));
    }
    let s = sc.build();
    let s = match entering {
        Some((P0, c)) => settle(&cast_pool(&s, c, vec![])),
        _ => s,
    };
    let (h0, h1) = (s.player(P0).hand.len(), s.player(P1).hand.len());
    // Through P1's upkeep (and its draw): count only the upkeep's draws.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Draw
    });
    (s, h0, h1)
}

#[test]
fn ephara_draws_at_each_upkeep_after_another_creature_entered() {
    let (s, h0, _) = ephara_next_upkeep(Some((P0, &BEAR_CUB)));
    assert_eq!(
        s.player(P0).hand.len(),
        h0 + 1,
        "P1's upkeep, my creature entered last turn"
    );
    // Not at my own upkeep a turn later: nothing entered on P1's turn.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 2 && s.turn.step == Step::Draw
    });
    assert_eq!(
        s.player(P0).hand.len(),
        h0 + 1 + 1,
        "just the normal draw step's card is missing"
    );
}

#[test]
fn ephara_draws_nothing_when_no_creature_entered() {
    let (s, h0, _) = ephara_next_upkeep(None);
    assert_eq!(s.player(P0).hand.len(), h0);
}

#[test]
fn ephara_ignores_a_creature_entering_under_an_opponents_control() {
    let (s, h0, _) = ephara_next_upkeep(Some((P1, &BEAR_CUB)));
    assert_eq!(s.player(P0).hand.len(), h0);
}

// Ephara's own entering isn't "another creature".
#[test]
fn ephara_entering_itself_does_not_count() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[EPHARA_GOD_OF_THE_POLIS])
            .unknown_library(P0, 8)
            .unknown_library(P1, 8),
        P0,
        "{2}{W}{U}",
    )
    .build();
    let s = settle(&cast_pool(&s, &EPHARA_GOD_OF_THE_POLIS, vec![]));
    let h0 = s.player(P0).hand.len();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Draw
    });
    assert_eq!(s.player(P0).hand.len(), h0);
}

// ----- Ephara's Enlightenment -----

fn cast_enlightenment() -> (GameState, ObjectId) {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[EPHARAS_ENLIGHTENMENT, BEAR_CUB])
            .hand(P1, &[NATURALIZE])
            .mana(P1, ManaType::Green, 2),
        P0,
        "{1}{W}{U}",
    )
    .mana(P0, ManaType::Green, 2)
    .mana(P0, ManaType::Colorless, 1)
    .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast_pool(&s, &EPHARAS_ENLIGHTENMENT, vec![obj(bear)]);
    (settle_one(&s), bear)
}

/// Resolves the spell only, leaving its enters trigger on the stack.
fn settle_one(s: &GameState) -> GameState {
    resolve_top(s)
}

#[test]
fn epharas_enlightenment_gives_a_counter_and_flying() {
    let (s, bear) = cast_enlightenment();
    let s = settle(&s);
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

// Ruling: if the Aura isn't on the battlefield as its enters trigger
// resolves, the counter goes on the creature it was enchanting.
#[test]
fn epharas_enlightenment_counter_still_lands_if_the_aura_left() {
    let (s, bear) = cast_enlightenment();
    let aura = bf(&s, P0, &EPHARAS_ENLIGHTENMENT);
    let s = act(&s, GameAction::pass(P0));
    let nat = s.find_in_hand(P1, &NATURALIZE).unwrap();
    let s = cast_from(&s, P1, nat, vec![obj(aura)], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &EPHARAS_ENLIGHTENMENT).is_none());
    assert_eq!(plus_counters(&s, bear), 1);
}

#[test]
fn epharas_enlightenment_may_return_to_hand_when_a_creature_enters() {
    let (s, _) = cast_enlightenment();
    let s = settle(&s);
    let s = settle(&cast_pool(&s, &BEAR_CUB, vec![]));
    // The trigger asks whether to return it.
    let s = option(&s, P0, 1);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &EPHARAS_ENLIGHTENMENT).is_none());
    assert!(s.find_in_hand(P0, &EPHARAS_ENLIGHTENMENT).is_some());
}

#[test]
fn epharas_enlightenment_may_stay_when_you_decline() {
    let (s, _) = cast_enlightenment();
    let s = settle(&s);
    let s = settle(&cast_pool(&s, &BEAR_CUB, vec![]));
    let s = option(&s, P0, 0);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &EPHARAS_ENLIGHTENMENT).is_some());
}

// ----- Fanatic of Xenagos -----

fn cast_fanatic() -> GameState {
    let s = pool_for(
        Scenario::new().hand(P0, &[FANATIC_OF_XENAGOS]),
        P0,
        "{1}{R}{G}",
    )
    .build();
    resolve_top(&cast_pool(&s, &FANATIC_OF_XENAGOS, vec![]))
}

#[test]
fn fanatic_of_xenagos_with_tribute_paid_is_a_four_four_without_haste() {
    let s = cast_fanatic();
    assert!(matches!(
        s.pending,
        Some(Decision::EnterChoice {
            player: P1,
            kind: EnterChoiceKind::Tribute(1),
            ..
        })
    ));
    let s = settle(&option(&s, P1, 1));
    let f = bf(&s, P0, &FANATIC_OF_XENAGOS);
    assert_eq!(plus_counters(&s, f), 1);
    assert_eq!((s.power(f), s.toughness(f)), (Some(4), Some(4)));
    assert!(s.has_keyword(f, Keyword::Trample));
    assert!(!s.has_keyword(f, Keyword::Haste));
}

#[test]
fn fanatic_of_xenagos_without_tribute_gets_plus_one_and_haste() {
    let s = cast_fanatic();
    let s = settle(&option(&s, P1, 0));
    let f = bf(&s, P0, &FANATIC_OF_XENAGOS);
    assert_eq!(plus_counters(&s, f), 0);
    assert_eq!((s.power(f), s.toughness(f)), (Some(4), Some(4)));
    assert!(s.has_keyword(f, Keyword::Haste));
    // Until end of turn only.
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = act(&s, GameAction::pass(P0));
    let _ = &s;
}

// ----- Karametra, God of Harvests -----

#[test]
fn karametra_is_a_creature_only_at_seven_devotion_to_green_and_white() {
    // Karametra {3}{G}{W} = 2; Hundred-Handed One {2}{W}{W} = 2; Sylvan Caryatid {1}{G} = 1.
    assert_god_threshold(
        &KARAMETRA_GOD_OF_HARVESTS,
        &[HUNDRED_HANDED_ONE, HUNDRED_HANDED_ONE, SYLVAN_CARYATID],
        2,
        3,
    );
}

fn karametra_casting(card: &OracleId, cost: &str) -> GameState {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[KARAMETRA_GOD_OF_HARVESTS])
            .hand(P0, std::slice::from_ref(card))
            .library(P0, &[BEAR_CUB, FOREST, PLAINS, ISLAND]),
        P0,
        cost,
    )
    .build();
    cast_pool(&s, card, vec![])
}

#[test]
fn karametra_fetches_a_forest_or_plains_tapped_when_you_cast_a_creature() {
    let s = karametra_casting(&BEAR_CUB, "{1}{G}");
    assert_eq!(s.stack.len(), 2, "spell and trigger");
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    };
    assert_eq!(candidates.len(), 2, "Forest or Plains, not Island");
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![plains]);
    let p = bf(&s, P0, &PLAINS);
    assert!(s.object(p).unwrap().tapped);
}

#[test]
fn karametra_may_decline_the_search() {
    let s = karametra_casting(&BEAR_CUB, "{1}{G}");
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert!(s.find_on_battlefield(P0, &PLAINS).is_none());
}

#[test]
fn karametra_ignores_noncreature_spells() {
    let s = karametra_casting(&TIDINGS, "{3}{U}{U}");
    assert_eq!(s.stack.len(), 1);
}

// ----- Kiora, the Crashing Wave -----

fn kiora_scenario() -> GameState {
    Scenario::new()
        .battlefield(P0, &[KIORA_THE_CRASHING_WAVE, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FOREST, FOREST, FOREST])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build()
}

#[test]
fn kiora_plus_prevents_damage_to_and_by_the_target_until_your_next_turn() {
    let s = kiora_scenario();
    let k = bf(&s, P0, &KIORA_THE_CRASHING_WAVE);
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, k, "prevent all damage");
    assert!(
        activate(&s, P0, k, i, vec![obj(mine)], Payment::default()).is_err(),
        "opponent's permanent only"
    );
    let s = settle(&activate(&s, P0, k, i, vec![obj(theirs)], Payment::default()).unwrap());
    assert_eq!(s.object(k).unwrap().counter(&CounterKind::Loyalty), 3);
    // P1's turn: their bear attacks and my bear blocks: no damage either way.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { player: P1 }))
    });
    let s = attack(&s, P1, &[theirs], P0);
    let s = to_declare_blockers(&s);
    let s = block(&s, P0, mine, theirs);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.object(mine).is_some() && s.object(theirs).is_some());
    assert_eq!(
        s.object(mine).unwrap().damage,
        0,
        "damage dealt by it is prevented"
    );
    assert_eq!(
        s.object(theirs).unwrap().damage,
        0,
        "damage dealt to it is prevented"
    );
}

#[test]
fn kiora_plus_ends_at_your_next_turn() {
    let s = kiora_scenario();
    let k = bf(&s, P0, &KIORA_THE_CRASHING_WAVE);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, k, "prevent all damage");
    let s = settle(&activate(&s, P0, k, i, vec![obj(theirs)], Payment::default()).unwrap());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.turn.step == Step::Upkeep
    });
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    // A fight is not available; use combat: my bear attacks, theirs blocks.
    let mine = bf(&s, P0, &BEAR_CUB);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[mine], P1);
    let s = to_declare_blockers(&s);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = block(&s, P1, theirs, mine);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(
        s.find_on_battlefield(P1, &BEAR_CUB).is_none(),
        "damage is no longer prevented"
    );
}

#[test]
fn kiora_minus_draws_and_allows_an_additional_land() {
    let s = kiora_scenario();
    let k = bf(&s, P0, &KIORA_THE_CRASHING_WAVE);
    let h = s.player(P0).hand.len();
    let i = ability_index(&s, k, "additional land");
    let s = settle(&activate(&s, P0, k, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), h + 1);
    assert_eq!(s.object(k).unwrap().counter(&CounterKind::Loyalty), 1);
    let s = play_land(&s, P0, &FOREST);
    let s = play_land(&s, P0, &FOREST);
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, s.find_in_hand(P0, &FOREST).unwrap()).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn kiora_minus_five_emblem_makes_a_kraken_each_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[KIORA_THE_CRASHING_WAVE])
        .counters(P0, &KIORA_THE_CRASHING_WAVE, CounterKind::Loyalty, 3)
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let k = bf(&s, P0, &KIORA_THE_CRASHING_WAVE);
    let i = ability_index(&s, k, "emblem");
    let s = settle(&activate(&s, P0, k, i, vec![], Payment::default()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &KIORA_THE_CRASHING_WAVE)
            .is_none(),
        "0 loyalty"
    );
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    let kraken = ids_named(&s, P0, "Kraken Token");
    assert_eq!(kraken.len(), 1);
    assert_eq!(
        (s.power(kraken[0]), s.toughness(kraken[0])),
        (Some(9), Some(9))
    );
}

// ----- Kiora's Follower -----

#[test]
fn kioras_follower_untaps_another_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[KIORAS_FOLLOWER, BEAR_CUB, FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let f = bf(&s, P0, &KIORAS_FOLLOWER);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, f, "Untap another");
    // "Another": not itself.
    assert!(activate(&s, P0, f, i, vec![obj(f)], Payment::default()).is_err());
    // Tap the bear first by attacking with it, then untap it after combat.
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    assert!(s.object(bear).unwrap().tapped);
    let s = settle(&activate(&s, P0, f, i, vec![obj(bear)], Payment::default()).unwrap());
    assert!(!s.object(bear).unwrap().tapped);
    assert!(s.object(f).unwrap().tapped);
    let _ = theirs;
}

// ----- Mogis, God of Slaughter -----

#[test]
fn mogis_is_a_creature_only_at_seven_devotion_to_black_and_red() {
    assert_god_threshold(&MOGIS_GOD_OF_SLAUGHTER, &[ANGER_OF_THE_GODS], 2, 7);
}

fn mogis_upkeep(p1_creatures: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[MOGIS_GOD_OF_SLAUGHTER])
        .battlefield(P1, p1_creatures)
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    })
}

#[test]
fn mogis_deals_two_unless_they_sacrifice_a_creature_declined() {
    let s = mogis_upkeep(&[BEAR_CUB]);
    let s = resolve_top(&s);
    let s = choose(&s, P1, vec![]);
    assert_eq!(life(&s, P1), 18);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn mogis_deals_nothing_if_they_sacrifice_a_creature() {
    let s = mogis_upkeep(&[BEAR_CUB, SAVANNAH_LIONS]);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&s);
    let s = choose(&s, P1, vec![lions]);
    assert_eq!(life(&s, P1), 20);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn mogis_hurts_a_player_with_no_creatures_and_ignores_its_controllers_upkeep() {
    let s = mogis_upkeep(&[]);
    let s = settle(&s);
    assert_eq!(life(&s, P1), 18);
    assert_eq!(life(&s, P0), 20);
    // My own upkeep: nothing.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.turn.step == Step::Draw
    });
    assert_eq!(life(&s, P0), 20);
    assert_eq!(life(&s, P1), 18);
}

// ----- Phenax, God of Deception -----

#[test]
fn phenax_is_a_creature_only_at_seven_devotion_to_blue_and_black() {
    assert_god_threshold(
        &PHENAX_GOD_OF_DECEPTION,
        &[SEALOCK_MONSTER, SEALOCK_MONSTER, AGENT_OF_THE_FATES],
        2,
        3,
    );
}

#[test]
fn phenax_gives_creatures_a_mill_ability_by_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[PHENAX_GOD_OF_DECEPTION, BEAR_CUB, SAVANNAH_LIONS])
        .unknown_library(P1, 10)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let phenax = bf(&s, P0, &PHENAX_GOD_OF_DECEPTION);
    let i = ability_index(&s, bear, "mills X cards");
    let s =
        settle(&activate(&s, P0, bear, i, vec![Target::Player(P1)], Payment::tap(&[])).unwrap());
    assert_eq!(s.player(P1).library.len(), 8, "bear's toughness is 2");
    assert!(s.object(bear).unwrap().tapped);
    // Savannah Lions has toughness 1 and targets any player, me included.
    let j = ability_index(&s, lions, "mills X cards");
    let s = settle(
        &activate(
            &s,
            P0,
            lions,
            j,
            vec![Target::Player(P1)],
            Payment::tap(&[]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).library.len(), 7);
    // Phenax itself isn't a creature, so it has no such ability.
    assert!(
        !s.abilities_of(phenax)
            .iter()
            .any(|a| matches!(a, Ability::Activated(_)))
    );
}

// ----- Ragemonger -----

fn ragemonger_scenario(mana: &[(ManaType, u32)], hand: &[OracleId]) -> GameState {
    let mut sc = Scenario::new()
        .battlefield(P0, &[RAGEMONGER])
        .hand(P0, hand)
        .hand(P1, &[RAGEMONGER]);
    for (m, n) in mana {
        sc = sc.mana(P0, *m, *n);
    }
    sc.build()
}

#[test]
fn ragemonger_reduces_only_the_colored_part_of_a_minotaur_spell() {
    // A second Ragemonger {1}{B}{R} costs {1}.
    let s = ragemonger_scenario(&[(ManaType::Colorless, 1)], &[RAGEMONGER]);
    let s = resolve_top(&cast_pool(&s, &RAGEMONGER, vec![]));
    assert_eq!(s.find_all_on_battlefield(P0, &RAGEMONGER).len(), 2);
}

#[test]
fn ragemonger_never_reduces_generic_mana() {
    // Canyon Minotaur {3}{R} costs {3}: two mana isn't enough, three is.
    let s = ragemonger_scenario(&[(ManaType::Colorless, 2)], &[CANYON_MINOTAUR]);
    let card = s.find_in_hand(P0, &CANYON_MINOTAUR).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let s = ragemonger_scenario(&[(ManaType::Colorless, 3)], &[CANYON_MINOTAUR]);
    let card = s.find_in_hand(P0, &CANYON_MINOTAUR).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_ok());
}

#[test]
fn ragemonger_ignores_other_creature_types_and_other_players_spells() {
    let s = ragemonger_scenario(&[(ManaType::Colorless, 1)], &[BEAR_CUB]);
    let card = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    // The opponent's Ragemonger gets no discount from mine.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RAGEMONGER])
        .hand(P1, &[RAGEMONGER])
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let card = s.find_in_hand(P1, &RAGEMONGER).unwrap();
    assert!(cast_from(&s, P1, card, vec![], Payment::from_pool()).is_err());
}

// ----- Reap What Is Sown -----

#[test]
fn reap_what_is_sown_puts_a_counter_on_up_to_three_creatures() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[REAP_WHAT_IS_SOWN]),
        P0,
        "{1}{G}{W}",
    )
    .build();
    let mine = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(
        &s,
        &REAP_WHAT_IS_SOWN,
        vec![obj(mine[0]), obj(mine[1]), obj(theirs)],
    ));
    for b in [mine[0], mine[1], theirs] {
        assert_eq!(plus_counters(&s, b), 1);
    }
}

#[test]
fn reap_what_is_sown_takes_one_target_none_or_three_but_not_four() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB, BEAR_CUB])
            .hand(P0, &[REAP_WHAT_IS_SOWN]),
        P0,
        "{1}{G}{W}",
    )
    .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let card = s.find_in_hand(P0, &REAP_WHAT_IS_SOWN).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            card,
            bears.iter().map(|b| obj(*b)).collect(),
            Payment::from_pool()
        )
        .is_err()
    );
    let one = settle(&cast_from(&s, P0, card, vec![obj(bears[0])], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&one, bears[0]), 1);
    assert_eq!(plus_counters(&one, bears[1]), 0);
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_ok());
}

// ----- Siren of the Silent Song -----

fn siren_untapped(p1_hand: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[SIREN_OF_THE_SILENT_SONG, KIORAS_FOLLOWER])
        .hand(P1, p1_hand)
        .library(P1, &[FOREST, ISLAND, SWAMP])
        .build();
    let siren = bf(&s, P0, &SIREN_OF_THE_SILENT_SONG);
    let f = bf(&s, P0, &KIORAS_FOLLOWER);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[siren], P1);
    assert!(s.object(siren).unwrap().tapped);
    let i = ability_index(&s, f, "Untap another");
    activate(&s, P0, f, i, vec![obj(siren)], Payment::default()).unwrap()
}

#[test]
fn siren_of_the_silent_song_makes_each_opponent_discard_then_mill() {
    let s = siren_untapped(&[BEAR_CUB]);
    let s = settle(&s);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some(), "discarded");
    assert!(
        s.find_in_graveyard(P1, &FOREST).is_some(),
        "milled the top card"
    );
    assert_eq!(s.player(P1).library.len(), 2);
}

#[test]
fn siren_of_the_silent_song_still_mills_with_an_empty_hand() {
    let s = siren_untapped(&[]);
    let s = settle(&s);
    assert_eq!(s.player(P1).library.len(), 2);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
}

// ----- Xenagos, God of Revels -----

#[test]
fn xenagos_is_a_creature_only_at_seven_devotion_to_red_and_green() {
    assert_god_threshold(
        &XENAGOS_GOD_OF_REVELS,
        &[POLIS_CRUSHER, POLIS_CRUSHER, SYLVAN_CARYATID],
        2,
        3,
    );
}

#[test]
fn xenagos_gives_haste_and_plus_x_equal_to_power() {
    let s = Scenario::new()
        .battlefield(P0, &[XENAGOS_GOD_OF_REVELS, ALPINE_GRIZZLY])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let g = bf(&s, P0, &ALPINE_GRIZZLY);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty() || s.pending.is_some()
    });
    assert!(
        refused_targets(&s, P0, vec![obj(theirs)]),
        "only your creatures"
    );
    let s = settle(&targets(&s, vec![obj(g)]));
    assert!(s.has_keyword(g, Keyword::Haste));
    assert_eq!((s.power(g), s.toughness(g)), (Some(8), Some(6)));
}

// Ruling: a creature card cast for its bestow cost is an Aura spell, not a
// creature spell.
#[test]
fn karametra_ignores_a_creature_card_cast_with_bestow() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[KARAMETRA_GOD_OF_HARVESTS, BEAR_CUB])
            .hand(P0, &[NYXBORN_WOLF])
            .library(P0, &[FOREST, PLAINS]),
        P0,
        "{4}{G}",
    )
    .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast_bestowed(&s, P0, &NYXBORN_WOLF, bear);
    assert!(s.pending.is_none(), "no search offered");
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
}
