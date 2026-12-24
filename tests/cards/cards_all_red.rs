//! Alliances (ALL): red cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// `player`'s permanent of this card.
fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} isn't {player}'s"))
}

/// Activates the ability with this text, paying from the pool.
fn activated(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    text: &str,
    targets: &[ObjectId],
    additional: Vec<AdditionalCost>,
) -> Result<GameState, InvalidAction> {
    let payment = Payment {
        additional,
        ..Payment::from_pool()
    };
    let targets = targets.iter().map(|t| Target::Object(*t)).collect();
    activate(
        s,
        player,
        source,
        ability_index(s, source, text),
        targets,
        payment,
    )
}

/// The next upkeep, with something on the stack or a target to choose.
fn next_upkeep(s: &GameState) -> GameState {
    let turn = s.turn.number;
    advance_until(s, |s| {
        s.turn.number > turn
            && s.turn.step == Step::Upkeep
            && (s.pending.is_some() || !s.stack.is_empty())
    })
}

fn size(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

/// Casting it for this card, exiled from your hand.
fn pitch(s: &GameState, card: &OracleId) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: vec![AdditionalCost::Exile(s.find_in_hand(P0, card).unwrap())],
        ..Payment::default()
    }
}

/// Bestial Fury: +4/+0 and trample for the creature that became blocked.
#[test]
fn bestial_fury_rages_when_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[WALL_OF_STONE])
        .attached(P0, &BESTIAL_FURY, P0, &GRIZZLY_BEARS)
        .step(Step::DeclareAttackers)
        .build();
    let (bears, wall) = (on(&s, P0, &GRIZZLY_BEARS), on(&s, P1, &WALL_OF_STONE));
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    let s = resolve_top(&block(&s, P1, wall, bears));
    assert_eq!(size(&s, bears), (6, 2));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

/// Burnout: any instant is a target, only a blue one is countered.
#[test]
fn burnout_counters_blue_instants() {
    for (spell, mana, countered) in [(OPT, ManaType::Blue, true), (SHOCK, ManaType::Red, false)] {
        let s = Scenario::new()
            .hand(P0, &[BURNOUT, spell.clone()])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, mana, 1)
            .unknown_library(P0, 5)
            .build();
        let at = if countered {
            vec![]
        } else {
            vec![Target::Player(P1)]
        };
        let one = Payment::from_pool().with_pool(vec![if countered { 2 } else { 0 }]);
        let s = cast(&s, P0, &spell, at, one);
        let at = vec![Target::Object(spell_at(&s, 0))];
        let s = resolve_top(&cast(&s, P0, &BURNOUT, at, Payment::from_pool()));
        assert_eq!(s.stack.is_empty(), countered);
    }
}

/// Chaos Harlequin: -4/-0 for a land, +2/+0 for another card.
#[test]
fn chaos_harlequin_gambles_with_the_top_card() {
    for (top, power) in [(FOREST, -2), (SHOCK, 4)] {
        let s = Scenario::new()
            .battlefield(P0, &[CHAOS_HARLEQUIN])
            .library(P0, std::slice::from_ref(&top))
            .mana(P0, ManaType::Red, 1)
            .build();
        let harlequin = on(&s, P0, &CHAOS_HARLEQUIN);
        let s = resolve_top(&activated(&s, P0, harlequin, "Exile", &[], vec![]).unwrap());
        assert_eq!(size(&s, harlequin), (power, 4));
        exiled(&s, &top);
    }
}

/// Death Spark comes back for {1} in your upkeep under a creature card.
#[test]
fn death_spark_rekindles_under_a_creature() {
    for (above, returns) in [(HILL_GIANT, true), (FOREST, false)] {
        let s = Scenario::new()
            .graveyard(P0, &[DEATH_SPARK, above])
            .battlefield(P0, &[MOUNTAIN])
            .unknown_library(P0, 5)
            .active_player(P1)
            .step(Step::PostcombatMain)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.number == 2 && (!s.stack.is_empty() || s.turn.step == Step::Draw)
        });
        assert_eq!(!s.stack.is_empty(), returns);
        if returns {
            let mountain = Payment::tap(&[on(&s, P0, &MOUNTAIN)]);
            let s = pay(&resolve_top(&s), P0, Some(mountain));
            assert!(s.find_in_hand(P0, &DEATH_SPARK).is_some());
        }
    }
}

/// Gorilla Shaman: twice X plus one for an artifact with mana value X.
#[test]
fn gorilla_shaman_eats_cheap_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[GORILLA_SHAMAN])
        .battlefield(P1, &[SOL_RING, ORNITHOPTER, MOX_EMERALD])
        .mana(P0, ManaType::Red, 3)
        .build();
    let shaman = on(&s, P0, &GORILLA_SHAMAN);
    let eat = |c: &OracleId, x| {
        let at = vec![Target::Object(on(&s, P1, c))];
        activate_x(&s, P0, shaman, 0, at, Payment::from_pool(), x)
    };
    assert!(eat(&ORNITHOPTER, 0).is_err() && eat(&SOL_RING, 0).is_err());
    let mox = eat(&MOX_EMERALD, 0).unwrap();
    assert_eq!(mox.player(P0).mana_pool.total(), 2);
    let ring = resolve_top(&eat(&SOL_RING, 1).unwrap());
    assert_eq!(ring.player(P0).mana_pool.total(), 0);
    assert!(ring.find_in_graveyard(P1, &SOL_RING).is_some());
}

/// Omen of Fire: Islands go home, then each player gives up a Plains or
/// white permanent for each white permanent of their own.
#[test]
fn omen_of_fire_burns_white_and_blue() {
    let s = Scenario::new()
        .hand(P0, &[OMEN_OF_FIRE])
        .battlefield(P0, &[ISLAND, PLAINS])
        .battlefield(
            P1,
            &[ISLAND, SAVANNAH_LIONS, SAVANNAH_LIONS, PLAINS, FOREST],
        )
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &OMEN_OF_FIRE, vec![], Payment::from_pool()));
    let lions = s.find_all_on_battlefield(P1, &SAVANNAH_LIONS);
    let s = choose(&s, P1, vec![lions[0], on(&s, P1, &PLAINS)]);
    assert!(s.pending.is_none());
    on(&s, P0, &PLAINS);
    on(&s, P1, &SAVANNAH_LIONS);
    on(&s, P1, &FOREST);
    assert!(s.find_in_hand(P0, &ISLAND).is_some() && s.find_in_hand(P1, &ISLAND).is_some());
    assert_eq!(s.battlefield.len(), 3);
}

/// Primitive Justice: another artifact for each {1}{R} or {1}{G}, and 1 life
/// for each {1}{G}.
#[test]
fn primitive_justice_repeats() {
    let s = Scenario::new()
        .hand(P0, &[PRIMITIVE_JUSTICE])
        .battlefield(P1, &[SOL_RING, ORNITHOPTER, MOX_EMERALD])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Green, 2)
        .build();
    let ids = [&SOL_RING, &ORNITHOPTER, &MOX_EMERALD].map(|c| Target::Object(on(&s, P1, c)));
    let card = s.find_in_hand(P0, &PRIMITIVE_JUSTICE).unwrap();
    let with = |targets: &[Target], times: [u32; 2]| {
        let action = GameAction::cast(P0, card)
            .targets(targets.to_vec())
            .payment(Payment {
                additional: vec![
                    AdditionalCost::Repeatable {
                        instance: 0,
                        times: times[0],
                    },
                    AdditionalCost::Repeatable {
                        instance: 1,
                        times: times[1],
                    },
                ],
                ..Payment::from_pool()
            })
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(with(&ids, [1, 0]).is_err());
    assert!(with(&[ids[0], ids[0], ids[1]], [1, 1]).is_err());
    let s = resolve_top(&with(&ids, [1, 1]).unwrap());
    assert!(s.battlefield.is_empty());
    assert_eq!(s.player(P0).life, 21);
}

/// Pyrokinesis: 4 damage divided, for a red card.
#[test]
fn pyrokinesis_divides_four() {
    let s = Scenario::new()
        .hand(P0, &[PYROKINESIS, SHOCK])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
        .build();
    let [giant, lions] = [&HILL_GIANT, &SAVANNAH_LIONS].map(|c| Target::Object(on(&s, P1, c)));
    let at = vec![giant, giant, giant, lions];
    let s = resolve_top(&cast(&s, P0, &PYROKINESIS, at, pitch(&s, &SHOCK)));
    assert!(s.battlefield.is_empty());
}

/// Rogue Skycaptain: {2} for each wage counter, or it changes sides with
/// none.
#[test]
fn rogue_skycaptain_wants_a_raise() {
    let s = Scenario::new()
        .battlefield(P0, &[ROGUE_SKYCAPTAIN, MOUNTAIN, MOUNTAIN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .active_player(P1)
        .step(Step::PostcombatMain)
        .build();
    let captain = on(&s, P0, &ROGUE_SKYCAPTAIN);
    let s = resolve_top(&next_upkeep(&s));
    let mountains = Payment::tap(&s.find_all_on_battlefield(P0, &MOUNTAIN));
    let wage = CounterKind::Named("wage".into());
    let wages = |s: &GameState| s.object(captain).unwrap().counters.get(&wage).copied();
    let paid = pay(&s, P0, Some(mountains));
    assert_eq!(
        (paid.object(captain).unwrap().controller, wages(&paid)),
        (P0, Some(1))
    );
    let s = pay(&s, P0, None);
    assert_eq!(
        (s.object(captain).unwrap().controller, wages(&s)),
        (P1, None)
    );
}

/// Varchild's Crusader: only Walls block it, and it's sacrificed.
#[test]
fn varchilds_crusader_charges_past_all_but_walls() {
    let s = Scenario::new()
        .battlefield(P0, &[VARCHILDS_CRUSADER])
        .battlefield(P1, &[HILL_GIANT, WALL_OF_STONE])
        .build();
    let crusader = on(&s, P0, &VARCHILDS_CRUSADER);
    let s = resolve_top(&activated(&s, P0, crusader, "except by Walls", &[], vec![]).unwrap());
    let s = attack(&to_declare_attackers(&s), P0, &[crusader], P1);
    let s = to_declare_blockers(&s);
    let by = |c: &OracleId| try_declare_blocks(&s, P1, &[(on(&s, P1, c), crusader)]);
    assert!(by(&HILL_GIANT).is_err() && by(&WALL_OF_STONE).is_ok());
    assert!(
        through_end_step(&by(&WALL_OF_STONE).unwrap())
            .object(crusader)
            .is_none()
    );
}

/// Varchild's War-Riders: a Survivor for the opponent for each age counter,
/// or they go.
#[test]
fn varchilds_war_riders_leave_survivors() {
    let s = Scenario::new()
        .battlefield(P0, &[VARCHILDS_WAR_RIDERS])
        .unknown_library(P0, 5)
        .active_player(P1)
        .step(Step::PostcombatMain)
        .build();
    let riders = on(&s, P0, &VARCHILDS_WAR_RIDERS);
    let mut s = s;
    s.object_mut(riders)
        .unwrap()
        .counters
        .insert(CounterKind::Named("age".into()), 1);
    let s = resolve_top(&next_upkeep(&s));
    let paid = option(&s, P0, 0);
    assert!(paid.object(riders).is_some());
    assert_eq!(paid.battlefield.len(), 3, "two Survivors");
    assert!(
        paid.find_on_battlefield_named(P1, "Survivor Token")
            .is_some()
    );
    let s = option(&s, P0, 1);
    assert!(s.object(riders).is_none() && s.battlefield.is_empty());
}

/// Veteran's Voice helps a creature other than the one it's on.
#[test]
fn veterans_voice_urges_another() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &VETERANS_VOICE, P0, &GRIZZLY_BEARS)
        .build();
    let (bears, giant) = (on(&s, P0, &GRIZZLY_BEARS), on(&s, P0, &HILL_GIANT));
    let voice = on(&s, P0, &VETERANS_VOICE);
    let at = |id| {
        let payment = Payment {
            additional: vec![AdditionalCost::Tap(vec![bears])],
            ..Payment::default()
        };
        let i = ability_index(&s, voice, "+2/+1");
        activate(&s, P0, voice, i, vec![Target::Object(id)], payment)
    };
    assert!(at(bears).is_err());
    assert_eq!(size(&resolve_top(&at(giant).unwrap()), giant), (5, 4));
}
