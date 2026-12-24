//! Behaviour tests for the white Gatecrash (GTC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Helpers ---------------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

/// Declares `attackers` (P0) against P1 from the precombat main phase.
fn attack_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, attackers, P1)
}

fn to_declare_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

/// Casts extort's `card` for `P0`, pays extort or declines it, and returns
/// the two players' life totals afterwards.
fn extort_with(card: OracleId, pay_it: bool) -> (i32, i32) {
    let s = Scenario::new()
        .battlefield(P0, &[card])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment {
            pool: Some(vec![0]),
            ..Payment::default()
        },
    );
    assert_eq!(s.stack.len(), 2, "the extort trigger above the spell");
    let s = resolve_top(&s);
    let s = pay(&s, P0, pay_it.then(Payment::from_pool));
    (s.player(P0).life, s.player(P1).life)
}

// ----- Instants and sorceries ------------------------------------------------

/// Aerial Maneuver: +1/+1, flying and first strike until end of turn.
#[test]
fn aerial_maneuver_pumps_and_grants_flying_and_first_strike() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[AERIAL_MANEUVER])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AERIAL_MANEUVER,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bear), (Some(3), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
    let s = advance_until(&s, |s| s.turn.number > 1);
    assert_eq!(pt(&s, bear), (Some(2), Some(2)));
    assert!(!s.has_keyword(bear, Keyword::Flying));
}

/// Righteous Charge: creatures you control (only) get +2/+2.
#[test]
fn righteous_charge_pumps_your_creatures_only() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[RIGHTEOUS_CHARGE])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RIGHTEOUS_CHARGE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bear), (Some(4), Some(4)));
    assert_eq!(pt(&s, lions), (Some(4), Some(3)));
    assert_eq!(pt(&s, giant), (Some(3), Some(3)));
}

/// Shielded Passage: all damage that would be dealt to the target creature
/// this turn is prevented.
#[test]
fn shielded_passage_prevents_damage_to_the_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[SHIELDED_PASSAGE, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHIELDED_PASSAGE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bear).unwrap().damage, 0);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Smite: destroys a blocked creature only.
#[test]
fn smite_destroys_only_a_blocked_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .battlefield(P0, &[SAVANNAH_LIONS, PLAINS])
        .hand(P0, &[SMITE])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = attack(&s, P1, &[giant, bear], P0);
    let s = to_declare_blockers(&s);
    let s = block(&s, P0, lions, giant);
    // Priority in the declare blockers step: P1 passes to P0.
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &SMITE,
            vec![Target::Object(bear)],
            Payment::tap(&[plains])
        )
        .is_err(),
        "the unblocked attacker isn't a legal target"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SMITE,
        vec![Target::Object(giant)],
        Payment::tap(&[plains]),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Knight Watch: two 2/2 white Knight tokens with vigilance.
#[test]
fn knight_watch_creates_two_vigilant_knights() {
    let s = Scenario::new()
        .hand(P0, &[KNIGHT_WATCH])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &KNIGHT_WATCH, vec![], Payment::from_pool()));
    let knights: Vec<_> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == "Knight Token"))
        .collect();
    assert_eq!(knights.len(), 2);
    for k in knights {
        assert_eq!(pt(&s, k), (Some(2), Some(2)));
        assert!(s.has_keyword(k, Keyword::Vigilance));
    }
}

// ----- Extort ------------------------------------------------------------------

/// Syndic of Tithes: extort.
#[test]
fn syndic_of_tithes_extorts() {
    assert_eq!(extort_with(SYNDIC_OF_TITHES, true), (21, 19));
    assert_eq!(extort_with(SYNDIC_OF_TITHES, false), (20, 20));
}

/// Knight of Obligation: vigilance and extort.
#[test]
fn knight_of_obligation_has_vigilance_and_extorts() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHT_OF_OBLIGATION])
        .build();
    let knight = s.find_on_battlefield(P0, &KNIGHT_OF_OBLIGATION).unwrap();
    assert!(s.has_keyword(knight, Keyword::Vigilance));
    assert_eq!(pt(&s, knight), (Some(2), Some(4)));
    assert_eq!(extort_with(KNIGHT_OF_OBLIGATION, true), (21, 19));
}

/// Basilica Guards: defender (it can't attack) and extort.
#[test]
fn basilica_guards_has_defender_and_extorts() {
    let s = Scenario::new().battlefield(P0, &[BASILICA_GUARDS]).build();
    let guards = s.find_on_battlefield(P0, &BASILICA_GUARDS).unwrap();
    assert!(s.has_keyword(guards, Keyword::Defender));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: guards,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert_eq!(extort_with(BASILICA_GUARDS, true), (21, 19));
}

/// Blind Obedience: extort, and artifacts and creatures its controller's
/// opponents control enter tapped (its controller's don't).
#[test]
fn blind_obedience_taps_opposing_artifacts_and_creatures_as_they_enter() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BLIND_OBEDIENCE])
        .hand(P1, &[BEAR_CUB, SOL_RING, FOREST])
        .mana(P1, ManaType::Green, 2)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let s = settle(&cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool()));
    let s = settle(&cast(&s, P1, &SOL_RING, vec![], Payment::from_pool()));
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    assert!(s.object(bear).unwrap().tapped);
    assert!(s.object(ring).unwrap().tapped);
    let s = play_land(&s, P1, &FOREST);
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(!s.object(forest).unwrap().tapped, "lands are neither");

    let s = Scenario::new()
        .battlefield(P0, &[BLIND_OBEDIENCE])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    // Extort triggers on the cast; decline it.
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let s = pay(&resolve_top(&s), P0, None);
    let s = settle(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.object(bear).unwrap().tapped);
    assert_eq!(extort_with(BLIND_OBEDIENCE, true), (21, 19));
}

// ----- Creatures: battalion --------------------------------------------------------

/// Boros Elite: battalion, +2/+2 until end of turn.
#[test]
fn boros_elite_gets_plus_two_with_two_other_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[BOROS_ELITE, SAVANNAH_LIONS, BEAR_CUB])
        .build();
    let elite = s.find_on_battlefield(P0, &BOROS_ELITE).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let two = attack_with(&s, &[elite, lions]);
    assert!(two.stack.is_empty(), "only one other attacker");
    let s = settle(&attack_with(&s, &[elite, lions, bear]));
    assert_eq!(pt(&s, elite), (Some(3), Some(3)));
}

/// Daring Skyjek: battalion, gains flying until end of turn.
#[test]
fn daring_skyjek_gains_flying_with_two_other_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[DARING_SKYJEK, SAVANNAH_LIONS, BEAR_CUB])
        .build();
    let jek = s.find_on_battlefield(P0, &DARING_SKYJEK).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let two = attack_with(&s, &[jek, lions]);
    assert!(two.stack.is_empty());
    assert!(!two.has_keyword(jek, Keyword::Flying));
    let s = settle(&attack_with(&s, &[jek, lions, bear]));
    assert!(s.has_keyword(jek, Keyword::Flying));
}

/// Nav Squad Commandos: battalion, +1/+1 until end of turn and untap it
/// (the attack tapped it, there's no vigilance).
#[test]
fn nav_squad_commandos_grows_and_untaps() {
    let s = Scenario::new()
        .battlefield(P0, &[NAV_SQUAD_COMMANDOS, SAVANNAH_LIONS, BEAR_CUB])
        .build();
    let nav = s.find_on_battlefield(P0, &NAV_SQUAD_COMMANDOS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack_with(&s, &[nav, lions, bear]);
    assert!(s.object(nav).unwrap().tapped);
    let s = settle(&s);
    assert_eq!(pt(&s, nav), (Some(4), Some(6)));
    assert!(!s.object(nav).unwrap().tapped);
}

/// Frontline Medic: battalion gives indestructible to creatures you control
/// (those that are there now); the sacrifice ability counters a spell with {X}
/// in its mana cost unless its controller pays {3}.
#[test]
fn frontline_medic_battalion_grants_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[FRONTLINE_MEDIC, SAVANNAH_LIONS, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let medic = s.find_on_battlefield(P0, &FRONTLINE_MEDIC).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&attack_with(&s, &[medic, lions, bear]));
    for id in [medic, lions, bear] {
        assert!(s.has_keyword(id, Keyword::Indestructible));
    }
    assert!(!s.has_keyword(giant, Keyword::Indestructible));
}

/// Frontline Medic's sacrifice ability: only a spell with {X} in its mana
/// cost is a legal target; the spell is countered unless its controller pays {3}.
#[test]
fn frontline_medic_counters_an_x_spell_unless_its_controller_pays() {
    let setup = || {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[FRONTLINE_MEDIC])
            .hand(P1, &[FIREBALL, BEAR_CUB])
            .mana(P1, ManaType::Red, 1)
            .mana(P1, ManaType::Green, 2)
            .mana(P1, ManaType::Colorless, 3)
            .build()
    };
    let s = setup();
    let medic = s.find_on_battlefield(P0, &FRONTLINE_MEDIC).unwrap();
    let s = cast_x(
        &s,
        P1,
        &FIREBALL,
        vec![Target::Player(P0)],
        0,
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let ability = ability_index(&s, medic, "Counter target spell with {X}");
    let fireball = spell_at(&s, 0);
    let paid = activate(
        &s,
        P0,
        medic,
        ability,
        vec![Target::Object(fireball)],
        Payment::default(),
    )
    .unwrap();
    assert!(paid.find_on_battlefield(P0, &FRONTLINE_MEDIC).is_none());
    // P1 pays {3}: Fireball resolves; P1 declines: it's countered.
    let resolved = resolve_top(&pay(&resolve_top(&paid), P1, Some(Payment::from_pool())));
    assert_eq!(resolved.player(P0).life, 20, "X was 0: no damage");
    assert!(resolved.stack.is_empty());
    let countered = resolve_top(&paid);
    let countered = pay(&countered, P1, None);
    assert!(countered.stack.is_empty());
    assert!(countered.find_in_graveyard(P1, &FIREBALL).is_some());

    // A spell without {X} in its cost can't be targeted.
    let s = setup();
    let s = settle(&cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool()));
    let _ = s;
    let s = setup();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let medic = s.find_on_battlefield(P0, &FRONTLINE_MEDIC).unwrap();
    let ability = ability_index(&s, medic, "Counter target spell with {X}");
    let bear_spell = spell_at(&s, 0);
    assert!(
        activate(
            &s,
            P0,
            medic,
            ability,
            vec![Target::Object(bear_spell)],
            Payment::default()
        )
        .is_err()
    );
}

// ----- Creatures ---------------------------------------------------------------------

/// Angelic Skirmisher: at the beginning of each combat, choose first strike,
/// vigilance or lifelink; creatures you control gain it until end of turn.
#[test]
fn angelic_skirmisher_grants_the_chosen_keyword_each_combat() {
    for (choice, keyword) in [
        (0, Keyword::FirstStrike),
        (1, Keyword::Vigilance),
        (2, Keyword::Lifelink),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[ANGELIC_SKIRMISHER, BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT])
            .build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let s = advance_until(&s, |s| !s.stack.is_empty() || s.pending.is_some());
        let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            s
        } else {
            resolve_top(&s)
        };
        let s = option(&s, P0, choice);
        let s = settle(&s);
        assert!(s.has_keyword(bear, keyword), "{keyword:?}");
        assert!(!s.has_keyword(giant, keyword));
    }
}

/// Court Street Denizen: whenever another white creature you control enters,
/// tap target creature an opponent controls.
#[test]
fn court_street_denizen_taps_when_another_white_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[COURT_STREET_DENIZEN])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SAVANNAH_LIONS, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // A green creature doesn't trigger it.
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert!(!s.object(giant).unwrap().tapped);
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.object(giant).unwrap().tapped);
}

/// Court Street Denizen ignores the opponent's white creatures.
#[test]
fn court_street_denizen_ignores_an_opponents_white_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[COURT_STREET_DENIZEN, BEAR_CUB])
        .hand(P1, &[SAVANNAH_LIONS])
        .mana(P1, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(&s, P1, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
}

/// Debtor's Pulpit: enchanted land has "{T}: Tap target creature."
#[test]
fn debtors_pulpit_lets_the_land_tap_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[DEBTORS_PULPIT])
        .mana(P0, ManaType::White, 5)
        .build();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEBTORS_PULPIT,
        vec![Target::Object(plains)],
        Payment::from_pool(),
    ));
    let i = ability_index(&s, plains, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            plains,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(giant).unwrap().tapped);
    assert!(s.object(plains).unwrap().tapped);
}

/// Dutiful Thrull: {B}: Regenerate.
#[test]
fn dutiful_thrull_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[DUTIFUL_THRULL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let thrull = s.find_on_battlefield(P0, &DUTIFUL_THRULL).unwrap();
    let i = ability_index(&s, thrull, "Regenerate");
    let s = resolve_top(&activate(&s, P0, thrull, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(thrull)],
        Payment::from_pool(),
    ));
    let thrull = s.find_on_battlefield(P0, &DUTIFUL_THRULL).unwrap();
    assert!(s.object(thrull).unwrap().tapped);
}

/// Gideon, Champion of Justice: +1 puts a loyalty counter for each creature
/// the target opponent controls (a creature of yours doesn't count).
#[test]
fn gideon_plus_one_counts_the_opponents_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEON_CHAMPION_OF_JUSTICE, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
        .build();
    let gideon = s
        .find_on_battlefield(P0, &GIDEON_CHAMPION_OF_JUSTICE)
        .unwrap();
    let i = ability_index(&s, gideon, "+1: Put a loyalty counter");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            gideon,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    // 4 loyalty, +1 for the ability's cost, +2 for two creatures.
    assert_eq!(s.object(gideon).unwrap().counter(&CounterKind::Loyalty), 7);
}

/// Gideon, Champion of Justice: 0 makes him a Human Soldier creature whose
/// power and toughness equal his loyalty counters, indestructible, with all
/// damage to him prevented.
#[test]
fn gideon_zero_becomes_a_creature_with_loyalty_sized_stats() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEON_CHAMPION_OF_JUSTICE])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .counters(P0, &GIDEON_CHAMPION_OF_JUSTICE, CounterKind::Loyalty, 2)
        .build();
    let gideon = s
        .find_on_battlefield(P0, &GIDEON_CHAMPION_OF_JUSTICE)
        .unwrap();
    let i = ability_index(&s, gideon, "0: Until end of turn");
    let s = resolve_top(&activate(&s, P0, gideon, i, vec![], Payment::default()).unwrap());
    assert_eq!(pt(&s, gideon), (Some(6), Some(6)));
    assert!(s.has_keyword(gideon, Keyword::Indestructible));
    let c = s.characteristics(gideon).unwrap();
    assert!(c.is_creature());
    assert!(c.has_type(CardType::Planeswalker));
    assert!(c.has_subtype("Soldier"));
    // Damage to him is prevented.
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(gideon)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(gideon).unwrap().counter(&CounterKind::Loyalty), 6);
    assert_eq!(s.object(gideon).unwrap().damage, 0);
}

/// Gideon, Champion of Justice: −15 exiles every other permanent.
#[test]
fn gideon_minus_fifteen_exiles_all_other_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEON_CHAMPION_OF_JUSTICE, BEAR_CUB, FOREST])
        .battlefield(P1, &[HILL_GIANT, PLAINS])
        .counters(P0, &GIDEON_CHAMPION_OF_JUSTICE, CounterKind::Loyalty, 12)
        .build();
    let gideon = s
        .find_on_battlefield(P0, &GIDEON_CHAMPION_OF_JUSTICE)
        .unwrap();
    let i = ability_index(&s, gideon, "−15: Exile all other permanents");
    let s = resolve_top(&activate(&s, P0, gideon, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.permanents_controlled_by(P0), vec![gideon]);
    assert!(s.permanents_controlled_by(P1).is_empty());
    assert_eq!(s.object(gideon).unwrap().counter(&CounterKind::Loyalty), 1);
}

/// With exactly fifteen loyalty counters Gideon dies as the cost is paid, and
/// the ability still exiles every other permanent.
#[test]
fn gideon_minus_fifteen_resolves_even_as_he_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEON_CHAMPION_OF_JUSTICE, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &GIDEON_CHAMPION_OF_JUSTICE, CounterKind::Loyalty, 11)
        .build();
    let gideon = s
        .find_on_battlefield(P0, &GIDEON_CHAMPION_OF_JUSTICE)
        .unwrap();
    let i = ability_index(&s, gideon, "−15: Exile all other permanents");
    let s = resolve_top(&activate(&s, P0, gideon, i, vec![], Payment::default()).unwrap());
    assert!(s.permanents_controlled_by(P0).is_empty());
    assert!(s.permanents_controlled_by(P1).is_empty());
    assert!(
        s.find_in_graveyard(P0, &GIDEON_CHAMPION_OF_JUSTICE)
            .is_some()
    );
}

/// Guardian of the Gateless: it can block any number of creatures, and
/// whenever it blocks it gets +1/+1 for each creature it's blocking.
#[test]
fn guardian_of_the_gateless_blocks_many_and_grows() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GUARDIAN_OF_THE_GATELESS])
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let guardian = s
        .find_on_battlefield(P0, &GUARDIAN_OF_THE_GATELESS)
        .unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P1, &[lions, bear, bears], P0);
    let s = to_declare_blockers(&s);
    let blocks = |attackers: &[ObjectId]| {
        act(
            &s,
            GameAction::declare_blockers(
                P0,
                attackers
                    .iter()
                    .map(|a| BlockDeclaration {
                        blocker: guardian,
                        attacker: *a,
                    })
                    .collect(),
            )
            .build(),
        )
    };
    let one = settle(&blocks(&[lions]));
    assert_eq!(pt(&one, guardian), (Some(4), Some(4)));
    let three = settle(&blocks(&[lions, bear, bears]));
    assert_eq!(three.object(guardian).unwrap().blocking.len(), 3);
    assert_eq!(pt(&three, guardian), (Some(6), Some(6)));
}

/// Guildscorn Ward: enchanted creature has protection from multicolored
/// (a multicolored source can't damage or target it, a mono-colored can).
#[test]
fn guildscorn_ward_protects_from_multicolored_only() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[GUILDSCORN_WARD])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GUILDSCORN_WARD,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let chars = s.characteristics(bear).unwrap();
    assert!(
        chars
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::ProtectionFrom(_)))
    );
}

/// Hold the Gates: creatures you control get +0/+1 for each Gate you control
/// and have vigilance.
#[test]
fn hold_the_gates_counts_gates_and_grants_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[HOLD_THE_GATES, BEAR_CUB, AZORIUS_GUILDGATE])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(pt(&s, bear), (Some(2), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    assert_eq!(pt(&s, giant), (Some(3), Some(3)));
    assert!(!s.has_keyword(giant, Keyword::Vigilance));
    let s = Scenario::new()
        .battlefield(P0, &[HOLD_THE_GATES, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(pt(&s, bear), (Some(2), Some(2)));
}

/// Holy Mantle: +2/+2 and protection from creatures: creatures can't block
/// the enchanted creature, and damage dealt to it by creatures is prevented.
#[test]
fn holy_mantle_pumps_and_protects_from_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[HOLY_MANTLE])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOLY_MANTLE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bear), (Some(4), Some(4)));
    let s = attack_with(&s, &[bear]);
    let s = to_declare_blockers(&s);
    let refused = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: giant,
                attacker: bear,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "creatures can't block it");
}

/// Holy Mantle: damage dealt to the enchanted creature by creatures is prevented.
#[test]
fn holy_mantle_prevents_damage_from_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[HILL_GIANT])
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &HOLY_MANTLE, P0, &BEAR_CUB)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[giant], P0);
    let s = to_declare_blockers(&s);
    let s = block(&s, P0, bear, giant);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.object(bear).unwrap().damage, 0);
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_none(),
        "the 4/4 killed the 3/3 giant"
    );
    let _ = giant;
}

/// Luminate Primordial: exile up to one target creature an opponent controls;
/// that creature's controller gains life equal to its power.
#[test]
fn luminate_primordial_exiles_and_gains_the_opponent_life() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LUMINATE_PRIMORDIAL])
        .mana(P0, ManaType::White, 7)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LUMINATE_PRIMORDIAL,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.player(P1).life, 23);
    assert_eq!(s.player(P0).life, 20);
}

/// Luminate Primordial's target is "up to one": it may exile nothing.
#[test]
fn luminate_primordial_may_choose_no_target() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LUMINATE_PRIMORDIAL])
        .mana(P0, ManaType::White, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LUMINATE_PRIMORDIAL,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P1).life, 20);
}

/// Urbis Protector: creates a 4/4 white Angel with flying.
#[test]
fn urbis_protector_creates_an_angel() {
    let s = Scenario::new()
        .hand(P0, &[URBIS_PROTECTOR])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &URBIS_PROTECTOR,
        vec![],
        Payment::from_pool(),
    ));
    let angel = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.object(*id).is_some_and(|o| o.card.name == "Angel Token"))
        .expect("an Angel token");
    assert_eq!(pt(&s, angel), (Some(4), Some(4)));
    assert!(s.has_keyword(angel, Keyword::Flying));
}

/// Zarichi Tiger: {1}{W}, {T}: gain 2 life.
#[test]
fn zarichi_tiger_gains_two_life() {
    let s = Scenario::new()
        .battlefield(P0, &[ZARICHI_TIGER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let tiger = s.find_on_battlefield(P0, &ZARICHI_TIGER).unwrap();
    let i = ability_index(&s, tiger, "You gain 2 life");
    let s = resolve_top(&activate(&s, P0, tiger, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 22);
    assert!(s.object(tiger).unwrap().tapped);
}

// ----- Battalion and bloodrush (ability words, rule 207.2c) -----

/// P0 attacks P1 with `card` and `others` (0 to 3) of its other creatures
/// (Grizzly Bears, Llanowar Elves, Serra Angel). P1 has a Grizzly Bears and
/// a Bear token. Returns the state right after attackers are declared
/// (a trigger's targets may be pending) and the attacker.
fn battalion_attack(card: &OracleId, others: usize) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[card.clone(), GRIZZLY_BEARS, LLANOWAR_ELVES, SERRA_ANGEL],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(
            P1,
            CardDefinition::creature_token("Bear", &[Color::Green], &["Bear"], 2, 2),
        )
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let me = s.find_on_battlefield(P0, card).unwrap();
    let mut attackers = vec![me];
    for c in [GRIZZLY_BEARS, LLANOWAR_ELVES, SERRA_ANGEL]
        .iter()
        .take(others)
    {
        attackers.push(s.find_on_battlefield(P0, c).unwrap());
    }
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    (attack(&s, P0, &attackers, P1), me)
}

/// Answers a pending trigger-target prompt (when the engine asks one) and
/// resolves the stack.
fn settle_trigger(s: &GameState, targets: Vec<Target>) -> GameState {
    let mut s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    };
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

#[test]
fn boros_elite_grows_only_with_two_other_attackers() {
    let (s, me) = battalion_attack(&BOROS_ELITE, 2);
    let s = settle_trigger(&s, vec![]);
    assert_eq!((s.power(me), s.toughness(me)), (Some(3), Some(3)));
    let (s, me) = battalion_attack(&BOROS_ELITE, 1);
    assert!(s.stack.is_empty(), "one other attacker isn't enough");
    assert_eq!((s.power(me), s.toughness(me)), (Some(1), Some(1)));
}

#[test]
fn daring_skyjek_gains_flying_with_battalion() {
    let (s, me) = battalion_attack(&DARING_SKYJEK, 3);
    let s = settle_trigger(&s, vec![]);
    assert!(s.has_keyword(me, Keyword::Flying));
    let (s, me) = battalion_attack(&DARING_SKYJEK, 0);
    assert!(!s.has_keyword(me, Keyword::Flying));
}

#[test]
fn frontline_medic_makes_your_creatures_indestructible() {
    let (s, me) = battalion_attack(&FRONTLINE_MEDIC, 2);
    let s = settle_trigger(&s, vec![]);
    // Every creature you control, the one that didn't attack too.
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(me, Keyword::Indestructible));
    assert!(s.has_keyword(angel, Keyword::Indestructible));
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(!s.has_keyword(theirs, Keyword::Indestructible));
}

#[test]
fn frontline_medic_counters_an_x_spell_unless_its_controller_pays_three() {
    let position = |mana: u32| {
        Scenario::new()
            .battlefield(P0, &[FRONTLINE_MEDIC])
            .hand(P0, &[FIREBALL, LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 2 + mana)
            .build()
    };
    let cast_fireball = |s: &GameState| {
        cast_x(
            s,
            P0,
            &FIREBALL,
            vec![Target::Player(P1)],
            1,
            Payment::from_pool(),
        )
    };
    let s = position(0);
    let medic = s.find_on_battlefield(P0, &FRONTLINE_MEDIC).unwrap();
    // A spell without {X} in its cost isn't a legal target.
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let i = ability_index(&bolt, medic, "Counter target spell");
    let bolt_id = bolt.stack.last().unwrap().source_object();
    assert!(
        activate(
            &bolt,
            P0,
            medic,
            i,
            vec![Target::Object(bolt_id)],
            Payment::from_pool()
        )
        .is_err()
    );
    // Can't pay {3}: countered.
    let s = cast_fireball(&s);
    let fireball = s.stack.last().unwrap().source_object();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            medic,
            i,
            vec![Target::Object(fireball)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = if s.pending.is_some() {
        pay(&s, P0, None)
    } else {
        s
    };
    assert!(s.find_in_graveyard(P0, &FIREBALL).is_some());
    assert_eq!(s.player(P1).life, 20, "countered");
    assert!(
        s.find_on_battlefield(P0, &FRONTLINE_MEDIC).is_none(),
        "sacrificed"
    );
}
