//! Behaviour tests for the blue cards of Commander 2013 (c13).

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Every token a player controls with this name.
fn tokens(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| {
            o.card.is_token
                && o.controller == player
                && s.characteristics(o.id).unwrap().name == name
        })
        .count()
}

/// Curse of Inertia: "Whenever a player attacks enchanted player with one or
/// more creatures, that attacking player may tap or untap target permanent of
/// their choice." Once per combat; the ability is its controller's, whose
/// hexproof creature the attacking player may choose (the rulings).
#[test]
fn curse_of_inertia_serves_the_attacking_player() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_INERTIA])
        .battlefield(P0, &[GLADECOVER_SCOUT])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CURSE_OF_INERTIA,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let scout = bf(&s, P0, &GLADECOVER_SCOUT);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = attack(&to_declare_attackers(&s), P1, &[bears, giant], P0);
    let tapped = |s: &GameState, id| s.object(id).unwrap().tapped;
    // P1 chooses P0's hexproof creature, and whether to tap it.
    let on_scout = resolve_top(&choose_targets(&s, P1, vec![Target::Object(scout)]));
    let s2 = option(&option(&on_scout, P1, 1), P1, 0);
    assert!(tapped(&s2, scout));
    assert!(s2.stack.is_empty(), "one trigger for two attackers");
    let no = option(&on_scout, P1, 0);
    assert!(!tapped(&no, scout) && no.pending.is_none());
    // Or untaps an attacker.
    let s = resolve_top(&choose_targets(&s, P1, vec![Target::Object(bears)]));
    let s = option(&option(&s, P1, 1), P1, 1);
    assert!(!tapped(&s, bears) && tapped(&s, giant));
}

/// Diviner Spirit: "Whenever this creature deals combat damage to a player,
/// you and that player each draw that many cards."
#[test]
fn diviner_spirit_draws_for_both_players() {
    let s = Scenario::new()
        .battlefield(P0, &[DIVINER_SPIRIT, GLORIOUS_ANTHEM])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = hit_unblocked(&s, bf(&s, P0, &DIVINER_SPIRIT));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P1).hand.len(), 3);
}

/// Djinn of Infinite Deceits: "{T}: Exchange control of two target
/// nonlegendary creatures. You can't activate this ability during combat."
#[test]
fn djinn_of_infinite_deceits_exchanges_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[DJINN_OF_INFINITE_DECEITS, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, ISAMARU_HOUND_OF_KONDA])
        .hand(P1, &[UNSUMMON])
        .mana(P1, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let djinn = bf(&s, P0, &DJINN_OF_INFINITE_DECEITS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let (giant, angel) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &SERRA_ANGEL));
    let isamaru = bf(&s, P1, &ISAMARU_HOUND_OF_KONDA);
    let deceive = |s: &GameState, a, b| {
        activate(
            s,
            P0,
            djinn,
            ability_index(s, djinn, "Exchange control"),
            vec![Target::Object(a), Target::Object(b)],
            Payment::default(),
        )
    };
    let owner = |s: &GameState, id| s.object(id).unwrap().controller;
    let on_stack = deceive(&s, bears, giant).unwrap();
    let swapped = resolve_top(&on_stack);
    assert_eq!((owner(&swapped, bears), owner(&swapped, giant)), (P1, P0));
    // Both of one player's: nothing happens (the third ruling).
    let same = resolve_top(&deceive(&s, giant, angel).unwrap());
    assert_eq!((owner(&same, giant), owner(&same, angel)), (P1, P1));
    // One target gone: no exchange.
    let gone = act(&on_stack, GameAction::pass(P0));
    let gone = resolve_top(&cast(
        &gone,
        P1,
        &UNSUMMON,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(owner(&resolve_top(&gone), bears), P0);
    // Not a legendary creature, nor the same one twice.
    assert!(deceive(&s, bears, isamaru).is_err());
    assert!(deceive(&s, bears, bears).is_err());
    // Not in any step of combat; afterwards again.
    for step in [
        Step::BeginningOfCombat,
        Step::DeclareAttackers,
        Step::DeclareBlockers,
        Step::CombatDamage,
        Step::EndOfCombat,
    ] {
        let attacking = attack(&to_declare_attackers(&s), P0, &[bears], P1);
        let from = if step == Step::BeginningOfCombat {
            &s
        } else {
            &attacking
        };
        let s = advance_until(from, |s| s.turn.step == step && s.priority == Some(P0));
        assert!(deceive(&s, bears, giant).is_err(), "{step:?}");
    }
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(deceive(&s, bears, giant).is_ok());
}

/// The position with Illusionist's Gambit just resolved in P0's declare
/// blockers step: P0's bears and giant attacked, the angel stayed home.
fn after_gambit(p0: &[OracleId], p1: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .battlefield(P0, p0)
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, CHANDRA_NALAAR])
        .battlefield(P1, p1)
        .hand(P1, &[ILLUSIONISTS_GAMBIT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let islands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Island")
        .map(|o| o.id)
        .collect();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let pay = Payment::tap(&islands);
    let s = attack(&s, P0, &[bears, giant], P1);
    let too_soon = act(&s, GameAction::pass(P0));
    assert!(try_cast(&too_soon, P1, &ILLUSIONISTS_GAMBIT, vec![], pay.clone()).is_err());
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers && s.priority == Some(P1)
    });
    let s = resolve_top(&cast(&s, P1, &ILLUSIONISTS_GAMBIT, vec![], pay));
    for id in [bears, giant] {
        let o = s.object(id).unwrap();
        assert!(o.attacking.is_none() && !o.tapped);
    }
    s
}

fn try_attacks(
    s: &GameState,
    attacks: &[(ObjectId, AttackTarget)],
) -> Result<GameState, InvalidAction> {
    let attacks = attacks
        .iter()
        .map(|(attacker, target)| AttackDeclaration {
            attacker: *attacker,
            target: *target,
        })
        .collect();
    apply(
        s,
        GameAction::declare_attackers(P0, attacks).build(),
        &ApplyFlags::NONE,
    )
}

/// Illusionist's Gambit: "Remove all attacking creatures from combat and
/// untap them. After this phase, there is an additional combat phase. Each of
/// those creatures attacks that combat if able. They can't attack you or
/// planeswalkers you control that combat."
#[test]
fn illusionists_gambit_turns_the_attack_away() {
    let s = after_gambit(&[], &[]);
    let (bears, angel) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &SERRA_ANGEL));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20);
    let s = to_declare_attackers(&s);
    assert_eq!(s.turn.number, 2, "the additional combat phase");
    let you = AttackTarget::Player(P1);
    let chandra = AttackTarget::Planeswalker(bf(&s, P1, &CHANDRA_NALAAR));
    // Those creatures have nothing left to attack.
    assert!(try_attacks(&s, &[(bears, you)]).is_err());
    assert!(try_attacks(&s, &[(bears, chandra)]).is_err());
    assert!(try_attacks(&s, &[]).is_ok());
    // One that didn't attack may attack P1 (the second ruling).
    assert!(try_attacks(&s, &[(angel, chandra)]).is_ok());
    let s = try_attacks(&s, &[(angel, you)]).unwrap();
    // The next turn's combat is as any other.
    let s = advance_until(&s, |s| s.turn.number == 3);
    let s = to_declare_attackers(&advance_until(&s, |s| s.turn.number == 4));
    assert!(try_attacks(&s, &[(bears, you)]).is_ok());
}

/// Illusionist's Gambit: a creature that can attack something else that
/// combat must, unless that has a cost (rule 508.1d, the first ruling).
#[test]
fn illusionists_gambit_makes_them_attack_what_they_can() {
    let s = after_gambit(&[INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER], &[]);
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let siege = AttackTarget::Battle(bf(&s, P0, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER));
    let s = to_declare_attackers(&s);
    assert!(try_attacks(&s, &[]).is_err());
    assert!(try_attacks(&s, &[(bears, siege)]).is_err());
    assert!(try_attacks(&s, &[(bears, siege), (giant, siege)]).is_ok());
}

/// Illusionist's Gambit can't be cast in the declare blockers step of its
/// caster's own turn.
#[test]
fn illusionists_gambit_is_for_opponents_turns() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[ILLUSIONISTS_GAMBIT])
        .build();
    let islands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Island")
        .map(|o| o.id)
        .collect();
    let s = attack(&s, P0, &[bf(&s, P0, &GRIZZLY_BEARS)], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers && s.priority == Some(P0)
    });
    let pay = Payment::tap(&islands);
    assert!(try_cast(&s, P0, &ILLUSIONISTS_GAMBIT, vec![], pay).is_err());
}

/// Order of Succession: "Choose left or right. Starting with you and
/// proceeding in the chosen direction, each player chooses a creature
/// controlled by the next player in that direction. Each player gains control
/// of the creature they chose."
#[test]
fn order_of_succession_passes_creatures_around() {
    let start = |yours: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[ORDER_OF_SUCCESSION])
            .battlefield(P0, yours)
            .battlefield(P1, theirs)
            .mana(P0, ManaType::Blue, 4)
            .build();
        let s = cast(&s, P0, &ORDER_OF_SUCCESSION, vec![], Payment::from_pool());
        resolve_top(&s)
    };
    // White Knight's protection doesn't matter: nothing is targeted.
    let s = start(
        &[GRIZZLY_BEARS, ORNITHOPTER],
        &[HILL_GIANT, GLADECOVER_SCOUT],
    );
    assert_eq!(queries::choice_labels(&s), ["Left", "Right"]);
    for direction in [0, 1] {
        let s = option(&s, P0, direction);
        let s = choose(&s, P0, vec![bf(&s, P1, &GLADECOVER_SCOUT)]);
        let s = choose(&s, P1, vec![bf(&s, P0, &ORNITHOPTER)]);
        assert!(s.find_on_battlefield(P0, &GLADECOVER_SCOUT).is_some());
        assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_some());
        assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
        assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
        // It lasts.
        let s = act(&s, GameAction::pass(P0));
        assert!(s.find_on_battlefield(P0, &GLADECOVER_SCOUT).is_some());
    }
    // A player with no creatures: nobody takes one from them (the ruling).
    let s = option(&start(&[GRIZZLY_BEARS], &[]), P0, 0);
    let s = match s.pending {
        Some(_) => choose(&s, P1, vec![bf(&s, P0, &GRIZZLY_BEARS)]),
        None => s,
    };
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.pending.is_none());
}

/// Tempt with Reflections: "Choose target creature you control. Create a
/// token that's a copy of that creature. Each opponent may create a token
/// that's a copy of that creature. For each opponent who does, create a token
/// that's a copy of that creature."
#[test]
fn tempt_with_reflections_copies_for_whoever_accepts() {
    let s = Scenario::new()
        .hand(P0, &[TEMPT_WITH_REFLECTIONS])
        .battlefield(P0, &[ELVISH_VISIONARY])
        .counters(P0, &ELVISH_VISIONARY, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[UNSUMMON])
        .mana(P0, ManaType::Blue, 4)
        .mana(P1, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let visionary = bf(&s, P0, &ELVISH_VISIONARY);
    let tempt = |target| {
        try_cast(
            &s,
            P0,
            &TEMPT_WITH_REFLECTIONS,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert!(tempt(bf(&s, P1, &HILL_GIANT)).is_err());
    let on_stack = tempt(visionary).unwrap();
    let offered = resolve_top(&on_stack);
    let yes = option(&offered, P1, 1);
    assert_eq!(tokens(&yes, P0, "Elvish Visionary"), 2);
    assert_eq!(tokens(&yes, P1, "Elvish Visionary"), 1);
    // They're the printed creature, and their abilities trigger.
    assert!(
        yes.permanents()
            .filter(|o| o.card.is_token)
            .all(|o| pt(&yes, o.id) == (1, 1))
    );
    let yes = resolve_stack(&yes);
    assert_eq!(
        (yes.player(P0).hand.len(), yes.player(P1).hand.len()),
        (2, 2)
    );
    let no = option(&offered, P1, 0);
    assert_eq!(tokens(&no, P0, "Elvish Visionary"), 1);
    assert_eq!(tokens(&no, P1, "Elvish Visionary"), 0);
    // The target left: nothing happens, nobody is asked.
    let s = act(&on_stack, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &UNSUMMON,
        vec![Target::Object(visionary)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(!s.permanents().any(|o| o.card.is_token));
}

/// Tidal Force: "At the beginning of each upkeep, you may tap or untap target
/// permanent."
#[test]
fn tidal_force_taps_or_untaps_each_upkeep() {
    for player in [P0, P1] {
        let s = at_upkeep_of(
            Scenario::new()
                .battlefield(P0, &[TIDAL_FORCE])
                .battlefield_tapped(P0, &[SOL_RING])
                .battlefield(P1, &[FOREST]),
            player,
        );
        // P0's own untap step has already untapped the ring.
        let (ring, forest) = (bf(&s, P0, &SOL_RING), bf(&s, P1, &FOREST));
        let tapped = |s: &GameState, id| s.object(id).unwrap().tapped;
        let aim = |id| resolve_top(&choose_targets(&s, P0, vec![Target::Object(id)]));
        let tap = option(&option(&aim(forest), P0, 1), P0, 0);
        assert!(tapped(&tap, forest));
        let no = option(&aim(forest), P0, 0);
        assert!(!tapped(&no, forest));
        if player == P1 {
            assert!(tapped(&s, ring));
            let untap = option(&option(&aim(ring), P0, 1), P0, 1);
            assert!(!tapped(&untap, ring));
        }
    }
}

/// True-Name Nemesis: "As this creature enters, choose a player. This
/// creature has protection from the chosen player."
#[test]
fn true_name_nemesis_has_protection_from_the_chosen_player() {
    let start = |chosen: PlayerId| {
        let s = Scenario::new()
            .hand(P0, &[TRUE_NAME_NEMESIS])
            .hand(P0, &[GIANT_GROWTH])
            .hand(P1, &[SHOCK])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Blue, 3)
            .mana(P0, ManaType::Green, 1)
            .mana(P1, ManaType::Red, 1)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &TRUE_NAME_NEMESIS,
            vec![],
            Payment::from_pool(),
        ));
        let Some(Decision::ChoosePlayer { candidates, .. }) = s.pending.clone() else {
            panic!("expected a player choice, got {:?}", s.pending);
        };
        let at = candidates.iter().position(|p| *p == chosen).unwrap();
        option(&s, P0, at)
    };
    let growth = |s: &GameState| {
        let nemesis = bf(s, P0, &TRUE_NAME_NEMESIS);
        let targets = vec![Target::Object(nemesis)];
        try_cast(s, P0, &GIANT_GROWTH, targets, Payment::from_pool())
    };
    let shock = |s: &GameState| {
        let s = act(s, GameAction::pass(P0));
        let nemesis = bf(&s, P0, &TRUE_NAME_NEMESIS);
        let targets = vec![Target::Object(nemesis)];
        try_cast(&s, P1, &SHOCK, targets, Payment::from_pool())
    };
    // From the opponent: their spells can't target it, their creatures can't
    // block it, their damage is prevented; yours still work.
    let s = start(P1);
    assert!(shock(&s).is_err());
    assert!(growth(&s).is_ok());
    // P1's turn: it blocks, and is dealt no damage.
    let s = advance_until(&s, |s| s.turn.number == 2);
    let (nemesis, giant) = (bf(&s, P0, &TRUE_NAME_NEMESIS), bf(&s, P1, &HILL_GIANT));
    let blocked = attack(&to_declare_attackers(&s), P1, &[giant], P0);
    let blocked = block(&to_declare_blockers(&blocked), P0, nemesis, giant);
    let blocked = advance_until(&blocked, |s| s.turn.step == Step::PostcombatMain);
    assert!(
        blocked
            .find_on_battlefield(P0, &TRUE_NAME_NEMESIS)
            .is_some()
    );
    assert!(blocked.find_in_graveyard(P1, &HILL_GIANT).is_some());
    // Then it attacks past the giant.
    let s = advance_until(&s, |s| s.turn.number == 3);
    let s = attack(&to_declare_attackers(&s), P0, &[nemesis], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers && s.pending.is_some()
            || s.turn.step == Step::CombatDamage
    });
    if s.pending.is_some() {
        assert!(try_declare_blocks(&s, P1, &[(giant, nemesis)]).is_err());
    }
    // From yourself: the other way round.
    let s = start(P0);
    assert!(growth(&s).is_err());
    assert!(shock(&s).is_ok());
}
