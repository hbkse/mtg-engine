//! Marvel's Spider-Man Eternal (SPE) green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Prowler, Misguided Mentor: small creatures can't block him, and his
/// combat damage to a player grows another creature you control.
#[test]
fn prowler_slips_past_and_mentors() {
    let s = Scenario::new()
        .battlefield(P0, &[PROWLER_MISGUIDED_MENTOR, GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let prowler = bf(&s, P0, &PROWLER_MISGUIDED_MENTOR);
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let small = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&to_declare_attackers(&s), P0, &[prowler], P1);
    let blocks = to_declare_blockers(&s);
    assert!(try_declare_blocks(&blocks, P1, &[(small, prowler)]).is_err());
    assert!(try_declare_blocks(&blocks, P1, &[(giant, prowler)]).is_ok());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.player(P1).life, 17);
    for refused in [prowler, giant] {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(refused)],
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(mine)]));
    assert_eq!(plus_counters(&s, mine), 1);
}

/// Spider-Man, Miles Morales: entering and attacking, a +1/+1 counter on
/// each other creature you control, and trample for those.
#[test]
fn miles_morales_leads_the_others() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SPIDER_MAN_MILES_MORALES])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&play(&s, P0, &SPIDER_MAN_MILES_MORALES, vec![]));
    let miles = bf(&s, P0, &SPIDER_MAN_MILES_MORALES);
    assert_eq!((plus_counters(&s, bears), plus_counters(&s, miles)), (1, 0));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert_eq!(plus_counters(&s, bf(&s, P1, &HILL_GIANT)), 0);

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SPIDER_MAN_MILES_MORALES, GRIZZLY_BEARS])
        .build();
    let miles = bf(&s, P0, &SPIDER_MAN_MILES_MORALES);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&attack(&s, P0, &[miles], P1));
    assert_eq!(plus_counters(&s, bears), 1);
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(!s.object(miles).unwrap().tapped, "vigilance");
}

/// Twisted Spider-Clone: only creatures you control that already have a
/// +1/+1 counter get another.
#[test]
fn twisted_spider_clone_adds_to_counters() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TWISTED_SPIDER_CLONE])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let s = resolve_stack(&play(&s, P0, &TWISTED_SPIDER_CLONE, vec![]));
    assert_eq!(plus_counters(&s, bf(&s, P0, &GRIZZLY_BEARS)), 3);
    assert_eq!(plus_counters(&s, bf(&s, P0, &HILL_GIANT)), 0);
    assert_eq!(plus_counters(&s, bf(&s, P0, &TWISTED_SPIDER_CLONE)), 0);
    assert_eq!(plus_counters(&s, bf(&s, P1, &GRIZZLY_BEARS)), 1);
}

/// Venom Blast: two counters, then damage equal to the new power to up to
/// one other target creature.
#[test]
fn venom_blast_grows_then_hits() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[VENOM_BLAST, MURDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let id = bf(&s, P0, &GRIZZLY_BEARS);
    let (bears, angel) = (Target::Object(id), Target::Object(bf(&s, P1, &SERRA_ANGEL)));
    let pool = Payment::from_pool;
    assert!(try_cast(&s, P0, &VENOM_BLAST, vec![bears, bears], pool()).is_err());
    assert!(try_cast(&s, P0, &VENOM_BLAST, vec![angel], pool()).is_err());
    let hit = play(&s, P0, &VENOM_BLAST, vec![bears, angel]);
    assert_eq!(pt(&hit, id), (4, 4));
    assert!(hit.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let alone = play(&s, P0, &VENOM_BLAST, vec![bears]);
    assert_eq!(pt(&alone, id), (4, 4));

    // The Bears die in response: no damage.
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[VENOM_BLAST])
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-kill"), "Kill", "{0}").spell(
                vec![TargetSpec::creature()],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .build();
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast(
        &s,
        P0,
        &VENOM_BLAST,
        vec![bears, Target::Object(angel)],
        pool(),
    );
    let kill = s.find_in_hand_named(P0, "Kill").unwrap();
    let s = resolve_stack(&cast_from(&s, P0, kill, vec![bears], pool()).unwrap());
    assert_eq!(s.object(angel).unwrap().damage, 0);
}
