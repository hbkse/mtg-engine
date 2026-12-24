//! Behaviour tests for the multicolor Planar Chaos (PLC) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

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

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Attacks with `dragon`, unblocked, answers the trigger's targets (if it
/// asks for any) and resolves it up to the payment decision.
fn hit(s: &GameState, dragon: ObjectId, targets: Vec<Target>) -> GameState {
    let s = to_declare_attackers(s);
    let s = attack(&s, P0, &[dragon], P1);
    let mut s = advance_until(&s, |s| {
        matches!(
            s.pending,
            Some(Decision::TriggerTargets { .. }) | Some(Decision::EffectChoice { .. })
        ) || (!s.stack.is_empty() && s.turn.step == Step::CombatDamage)
    });
    for _ in 0..6 {
        s = match &s.pending {
            Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, targets.clone()),
            Some(Decision::EffectChoice { .. }) => break,
            Some(_) => break,
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Cautery Sliver: all Slivers have "{1}, Sacrifice this permanent: This
/// permanent deals 1 damage to any target" and the prevention ability for
/// players, planeswalkers and Sliver creatures.
#[test]
fn cautery_sliver_gives_every_sliver_two_sacrifice_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[CAUTERY_SLIVER])
        .battlefield(P1, &[TWO_HEADED_SLIVER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let c = bf(&s, P0, &CAUTERY_SLIVER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let ping = ability_index(&s, c, "deals 1 damage to any target");
    let after = settle(
        &activate(
            &s,
            P0,
            c,
            ping,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(after.player(P1).life, 19);
    assert!(after.find_in_graveyard(P0, &CAUTERY_SLIVER).is_some());
    let prevent = ability_index(&s, c, "Prevent the next 1 damage");
    assert!(
        activate(
            &s,
            P0,
            c,
            prevent,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "a non-Sliver creature isn't a legal target"
    );
    assert!(
        activate(
            &s,
            P0,
            c,
            prevent,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
    // Another player's Sliver has it too.
    let theirs = bf(&s, P1, &TWO_HEADED_SLIVER);
    assert!(
        s.characteristics(theirs)
            .unwrap()
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::Activated(_)))
    );
}

/// Darkheart Sliver: all Slivers have "Sacrifice this permanent: You gain 3
/// life"; the Sliver's controller gains it.
#[test]
fn darkheart_sliver_lets_the_sacrificer_gain_life() {
    let s = Scenario::new()
        .battlefield(P0, &[DARKHEART_SLIVER])
        .battlefield(P1, &[TWO_HEADED_SLIVER])
        .active_player(P1)
        .build();
    let theirs = bf(&s, P1, &TWO_HEADED_SLIVER);
    let i = ability_index(&s, theirs, "gain 3 life");
    let s = settle(&activate(&s, P1, theirs, i, vec![], Payment::default()).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 23));
}

/// Dormant Sliver: all Sliver creatures have defender; all Slivers have "When
/// this permanent enters, draw a card" (its controller draws).
#[test]
fn dormant_sliver_draws_for_the_entering_slivers_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[DORMANT_SLIVER])
        .hand(P1, &[SINEW_SLIVER])
        .mana(P1, ManaType::White, 2)
        .unknown_library(P1, 10)
        .active_player(P1)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &DORMANT_SLIVER), Keyword::Defender));
    let s = settle(&cast(&s, P1, &SINEW_SLIVER, vec![], Payment::from_pool()));
    assert!(s.has_keyword(bf(&s, P1, &SINEW_SLIVER), Keyword::Defender));
    assert_eq!(s.player(P1).hand.len(), 1, "P1 drew");
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Frenetic Sliver: "{0}: If this permanent is on the battlefield, flip a
/// coin. If you win the flip, exile this permanent and return it at the
/// beginning of the next end step. If you lose, sacrifice it."
#[test]
fn frenetic_sliver_flips_a_coin() {
    let mut exiled_and_back = false;
    let mut sacrificed = false;
    for seed in 0..24u64 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[FRENETIC_SLIVER])
            .build();
        let f = bf(&s, P0, &FRENETIC_SLIVER);
        let i = ability_index(&s, f, "flip a coin");
        let s = settle(&activate(&s, P0, f, i, vec![], Payment::default()).unwrap());
        if s.find_in_graveyard(P0, &FRENETIC_SLIVER).is_some() {
            sacrificed = true;
        } else {
            assert!(
                s.find_on_battlefield(P0, &FRENETIC_SLIVER).is_none(),
                "exiled"
            );
            let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
            let s = settle(&s);
            assert!(
                s.find_on_battlefield(P0, &FRENETIC_SLIVER).is_some(),
                "returned"
            );
            exiled_and_back = true;
        }
    }
    assert!(sacrificed && exiled_and_back, "both outcomes occur");
}

/// Necrotic Sliver: all Slivers have "{3}, Sacrifice this permanent: Destroy
/// target permanent."
#[test]
fn necrotic_sliver_destroys_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[NECROTIC_SLIVER])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let n = bf(&s, P0, &NECROTIC_SLIVER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, n, "Destroy target permanent");
    let s = settle(
        &activate(
            &s,
            P0,
            n,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &NECROTIC_SLIVER).is_some());
}

/// Radha, Heir to Keld: "{T}: Add {G}"; whenever it attacks, you may add
/// {R}{R}.
#[test]
fn radha_adds_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[RADHA_HEIR_TO_KELD])
        .build();
    let radha = bf(&s, P0, &RADHA_HEIR_TO_KELD);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[radha], P1);
    let mut s = s;
    for _ in 0..4 {
        s = match &s.pending {
            Some(Decision::EffectChoice { .. }) => option(&s, P0, 1),
            _ => {
                if s.stack.is_empty() {
                    break;
                }
                resolve_top(&s)
            }
        };
    }
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
}

/// Intet, the Dreamer: pay {2}{U} when it connects; exile the top card face
/// down; you may play it free for as long as Intet remains on the battlefield.
#[test]
fn intet_exiles_the_top_card_to_play_for_free() {
    let s = Scenario::new()
        .battlefield(P0, &[INTET_THE_DREAMER, ISLAND, ISLAND, ISLAND])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .build();
    let intet = bf(&s, P0, &INTET_THE_DREAMER);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = hit(&s, intet, vec![]);
    let s = pay(&s, P0, Some(Payment::tap(&islands)));
    let s = settle(&s);
    let card = exiled(&s, &GRIZZLY_BEARS);
    // Normal timing applies: in the second main phase.
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = cast_from(&s, P0, card, vec![], free())
        .unwrap_or_else(|e| panic!("playable for free while Intet remains: {e}"));
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Intet: declining the payment exiles nothing.
#[test]
fn intet_declined_does_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[INTET_THE_DREAMER, ISLAND, ISLAND, ISLAND])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .build();
    let intet = bf(&s, P0, &INTET_THE_DREAMER);
    let s = hit(&s, intet, vec![]);
    let s = pay(&s, P0, None);
    let s = settle(&s);
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Numot, the Devastator: pay {2}{R} when it connects; destroy up to two
/// target lands.
#[test]
fn numot_destroys_up_to_two_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[NUMOT_THE_DEVASTATOR, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[FOREST, SWAMP, ISLAND])
        .build();
    let numot = bf(&s, P0, &NUMOT_THE_DEVASTATOR);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let forest = bf(&s, P1, &FOREST);
    let swamp = bf(&s, P1, &SWAMP);
    let s = hit(
        &s,
        numot,
        vec![Target::Object(forest), Target::Object(swamp)],
    );
    let s = pay(&s, P0, Some(Payment::tap(&mountains)));
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert!(s.find_in_graveyard(P1, &SWAMP).is_some());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_some());
}

/// Oros, the Avenger: pay {2}{W} when it connects; 3 damage to each nonwhite
/// creature.
#[test]
fn oros_hits_every_nonwhite_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[OROS_THE_AVENGER, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[GRIZZLY_BEARS, SQUIRE])
        .build();
    let oros = bf(&s, P0, &OROS_THE_AVENGER);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = hit(&s, oros, vec![]);
    let s = pay(&s, P0, Some(Payment::tap(&plains)));
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &SQUIRE).is_some(), "white");
    assert!(s.find_on_battlefield(P0, &OROS_THE_AVENGER).is_some());
}

/// Teneb, the Harvester: pay {2}{B} when it connects; put target creature card
/// from a graveyard onto the battlefield under your control.
#[test]
fn teneb_reanimates_for_you() {
    let s = Scenario::new()
        .battlefield(P0, &[TENEB_THE_HARVESTER, SWAMP, SWAMP, SWAMP])
        .graveyard(P1, &[HILL_GIANT])
        .build();
    let teneb = bf(&s, P0, &TENEB_THE_HARVESTER);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let s = hit(&s, teneb, vec![Target::Object(giant)]);
    let s = pay(&s, P0, Some(Payment::tap(&swamps)));
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Vorosh, the Hunter: pay {2}{G} when it connects; put six +1/+1 counters on
/// it.
#[test]
fn vorosh_grows_by_six() {
    let s = Scenario::new()
        .battlefield(P0, &[VOROSH_THE_HUNTER, FOREST, FOREST, FOREST])
        .build();
    let v = bf(&s, P0, &VOROSH_THE_HUNTER);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = hit(&s, v, vec![]);
    let s = pay(&s, P0, Some(Payment::tap(&forests)));
    let s = settle(&s);
    assert_eq!((s.power(v), s.toughness(v)), (Some(12), Some(12)));
}

/// Intet: after it leaves the battlefield, the exiled card is still visible to
/// its controller but can no longer be played.
#[test]
fn intet_leaving_ends_the_permission_but_not_the_look() {
    let s = Scenario::new()
        .battlefield(P0, &[INTET_THE_DREAMER, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[PONGIFY])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .build();
    let intet = bf(&s, P0, &INTET_THE_DREAMER);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = hit(&s, intet, vec![]);
    let s = pay(&s, P0, Some(Payment::tap(&islands[..3])));
    let s = settle(&s);
    let card = exiled(&s, &GRIZZLY_BEARS);
    assert!(s.visible_to(card, P0));
    assert!(!s.visible_to(card, P1), "face down for the opponent");
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = settle(&cast(
        &s,
        P0,
        &PONGIFY,
        vec![Target::Object(intet)],
        Payment::tap(&islands[3..]),
    ));
    assert!(s.find_on_battlefield(P0, &INTET_THE_DREAMER).is_none());
    assert!(s.visible_to(card, P0), "still visible");
    assert!(
        cast_from(&s, P0, card, vec![], free()).is_err(),
        "no longer playable"
    );
}
