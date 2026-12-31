//! Behaviour tests for the red Champions of Kamigawa (CHK) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Battle-Mad Ronin: it must attack; bushido 2 triggers once however many
/// creatures block it (509.3c).
#[test]
fn battle_mad_ronin_attacks_and_bushido_triggers_once() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTLE_MAD_RONIN])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .build();
    let s = to_declare_attackers(&s);
    let ronin = s.find_on_battlefield(P0, &BATTLE_MAD_RONIN).unwrap();
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    let s = to_declare_blockers(&attack(&s, P0, &[ronin], P1));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = try_declare_blocks(&s, P1, &[(bears, ronin), (lions, ronin)]).unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!((s.power(ronin), s.toughness(ronin)), (Some(3), Some(3)));
}

fn test_wall() -> CardDefinition {
    CardDefinition::creature(OracleId::new("test-wall"), "Wall", "{0}", &["Wall"], 0, 9)
}

/// Akki Lavarunner: combat damage to an opponent flips it, into Tok-Tok:
/// red, protection from red, and red sources deal 1 more to players.
#[test]
fn akki_lavarunner_flips_into_tok_tok() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AKKI_LAVARUNNER_TOK_TOK_VOLCANO_BORN])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .permanent(P1, test_wall())
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let akki = s
        .find_on_battlefield(P0, &AKKI_LAVARUNNER_TOK_TOK_VOLCANO_BORN)
        .unwrap();
    let s = advance_until(&attack(&s, P0, &[akki], P1), |s| {
        face_name(s, akki) != "Akki Lavarunner"
    });
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(face_name(&s, akki), "Tok-Tok, Volcano Born");
    let c = s.characteristics(akki).unwrap();
    assert_eq!(c.colors, vec![Color::Red]);
    assert_eq!(c.mana_value(), 4);
    let mountains: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|m| face_name(&s, *m) == "Mountain")
        .collect();
    let bolt = |s: &GameState, i: usize, at: Target| {
        try_cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![at],
            Payment::tap(&[mountains[i]]),
        )
    };
    assert!(bolt(&s, 0, Target::Object(akki)).is_err(), "protection");
    let s = resolve_top(&bolt(&s, 0, Target::Player(P1)).unwrap());
    assert_eq!(s.player(P1).life, 15);
    // Any player, its controller included.
    let s = resolve_top(&bolt(&s, 1, Target::Player(P0)).unwrap());
    assert_eq!(s.player(P0).life, 16);
    // Not a permanent: 3 damage to it is 3.
    let wall = s.find_on_battlefield(P1, &test_wall().oracle_id.unwrap());
    let wall = wall.unwrap();
    let s = resolve_top(&bolt(&s, 2, Target::Object(wall)).unwrap());
    assert_eq!(s.object(wall).unwrap().damage, 3);
}

/// Shimatsu the Bloodcloaked: any number of permanents, lands and all, and
/// that many +1/+1 counters; with none it's a 0/0.
#[test]
fn shimatsu_enters_with_a_counter_for_each_permanent_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, FOREST, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHIMATSU_THE_BLOODCLOAKED])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast(
        &s,
        P0,
        &SHIMATSU_THE_BLOODCLOAKED,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let Some(Decision::EnterSacrificing { candidates, .. }) = s.pending.clone() else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(candidates.len(), 3);
    let fed = choose(&s, P0, candidates);
    let id = fed
        .find_on_battlefield(P0, &SHIMATSU_THE_BLOODCLOAKED)
        .unwrap();
    assert_eq!(fed.power(id), Some(3));
    assert_eq!(
        fed.object(id)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        3
    );
    let starved = choose(&s, P0, vec![]);
    assert!(
        starved
            .find_in_graveyard(P0, &SHIMATSU_THE_BLOODCLOAKED)
            .is_some()
    );
}

#[test]
fn through_the_breach_sacrifices_the_creature_it_put_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[THROUGH_THE_BREACH, HILL_GIANT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THROUGH_THE_BREACH,
        vec![],
        Payment::from_pool(),
    ));
    let none = choose(&s, P0, vec![]);
    assert!(none.find_on_battlefield(P0, &HILL_GIANT).is_none());
    let s = choose(&s, P0, vec![giant]);
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(giant, Keyword::Haste));
    let s = resolve_stack(&advance_until(&s, |s| s.turn.step == Step::End));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

#[test]
fn glacial_ray_deals_two_and_splices() {
    let s = Scenario::new()
        .hand(P0, &[GLACIAL_RAY, GLACIAL_RAY])
        .mana(P0, ManaType::Red, 4)
        .build();
    let rays = s.player(P0).hand.clone();
    let payment = Payment {
        additional: vec![AdditionalCost::Splice(rays[1])],
        ..Payment::from_pool()
    };
    let targets = vec![Target::Player(P1), Target::Player(P1)];
    let s = resolve_top(&cast_from(&s, P0, rays[0], targets, payment).unwrap());
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).hand, vec![rays[1]]);
}

#[test]
fn through_the_breach_cant_sacrifice_what_you_dont_control() {
    let s = Scenario::new()
        .hand(P0, &[THROUGH_THE_BREACH, HILL_GIANT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THROUGH_THE_BREACH,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![giant]);
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = Scenario::new()
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .add_to(&s);
    let s = give_away(&s, P0, giant);
    let s = resolve_stack(&advance_until(&s, |s| s.turn.step == Step::End));
    assert!(s.object(giant).unwrap().is_on_battlefield());
}

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// Yamabushi's Storm: a creature it damaged is exiled if it would die later
/// this turn, one it killed too.
#[test]
fn yamabushis_storm_exiles_what_it_damaged() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, LANTERN_KAMI])
        .hand(P0, &[YAMABUSHIS_STORM, SHOCK])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&go(&s, P0, &YAMABUSHIS_STORM, vec![]));
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    let s = resolve_top(&go(&s, P0, &SHOCK, vec![Target::Object(bears)]));
    assert_eq!(exiled_owned_by(&s, P1).len(), 2);
    assert!(s.player(P1).graveyard.is_empty());
}

/// Brothers Yamazaki: with exactly two on the battlefield the legend rule
/// spares them, and each gets +2/+2 and haste from the other.
#[test]
fn brothers_yamazaki_stand_in_pairs() {
    let s = Scenario::new()
        .battlefield(P0, &[BROTHERS_YAMAZAKI, BROTHERS_YAMAZAKI])
        .hand(P0, &[BROTHERS_YAMAZAKI])
        .mana(P0, ManaType::Red, 3)
        .build();
    let one = on(&s, P0, &BROTHERS_YAMAZAKI);
    let s2 = act(&s, GameAction::pass(P0));
    assert!(s2.pending.is_none());
    assert_eq!((s.power(one), s.toughness(one)), (Some(4), Some(3)));
    assert!(s.has_keyword(one, Keyword::Haste));
    let s = resolve_top(&go(&s, P0, &BROTHERS_YAMAZAKI, vec![]));
    assert!(
        matches!(s.pending, Some(Decision::LegendRule { .. })),
        "a third"
    );
}

/// Tide of War: one flip a combat, and either every blocker or every blocked
/// creature is sacrificed.
#[test]
fn tide_of_war_takes_one_side() {
    let mut seen = [false, false];
    for seed in 0..12 {
        let s = Scenario::new()
            .seed(seed)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[TIDE_OF_WAR, HILL_GIANT, STORM_CROW])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build();
        let giant = on(&s, P0, &HILL_GIANT);
        let crow = on(&s, P0, &STORM_CROW);
        let bears = on(&s, P1, &GRIZZLY_BEARS);
        let s = to_declare_blockers(&attack(&s, P0, &[giant, crow], P1));
        let s = block(&s, P1, bears, giant);
        assert_eq!(s.stack.len(), 1);
        let s = resolve_top(&s);
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some();
        let giant = s.find_on_battlefield(P0, &HILL_GIANT).is_some();
        assert!(bears != giant);
        assert!(
            s.find_on_battlefield(P0, &STORM_CROW).is_some(),
            "unblocked"
        );
        seen[usize::from(bears)] = true;
    }
    assert_eq!(seen, [true, true]);
}

/// Crushing Pain and Initiate of Blood: a creature that was dealt damage
/// this turn, not one that dealt it.
#[test]
fn crushing_pain_and_the_initiate_strike_what_was_hurt() {
    let s = Scenario::new()
        .battlefield(P0, &[INITIATE_OF_BLOOD_GOKA_THE_UNJUST, HILL_GIANT])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .hand(P0, &[SHOCK, CRUSHING_PAIN])
        .mana(P0, ManaType::Red, 3)
        .build();
    let giant = on(&s, P0, &HILL_GIANT);
    let hurt = vec![Target::Object(on(&s, P1, &AIR_ELEMENTAL))];
    let pain = |s: &GameState, at| {
        let pay = Payment::from_pool();
        try_cast(s, P0, &CRUSHING_PAIN, at, pay)
    };
    let initiate = on(&s, P0, &INITIATE_OF_BLOOD_GOKA_THE_UNJUST);
    let tap = |s: &GameState, at| activate(s, P0, initiate, 0, at, Payment::default());
    assert!(pain(&s, hurt.clone()).is_err() && tap(&s, hurt.clone()).is_err());
    let s = resolve_top(&go(&s, P0, &SHOCK, hurt.clone()));
    assert!(pain(&s, vec![Target::Object(giant)]).is_err());
    assert!(tap(&s, hurt.clone()).is_ok());
    let s = resolve_top(&pain(&s, hurt).unwrap());
    assert!(s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_none());
}
