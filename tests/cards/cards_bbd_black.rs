//! Behaviour tests for the black Battlebond (BBD) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn hand(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn sacrifice(cards: &[ObjectId]) -> Payment {
    Payment {
        additional: cards
            .iter()
            .map(|c| AdditionalCost::Sacrifice(*c))
            .collect(),
        ..Payment::from_pool()
    }
}

/// P0's `attackers` attack P1.
fn attacks(s: &GameState, attackers: &[&OracleId]) -> GameState {
    let s = to_declare_attackers(s);
    let ids: Vec<ObjectId> = attackers.iter().map(|c| bf(&s, P0, c)).collect();
    attack(&s, P0, &ids, P1)
}

/// Krav: X creatures sacrificed, X cards and life for a target player, X
/// counters on Krav; Krav itself may be one of them.
#[test]
fn krav_turns_creatures_into_cards_life_and_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[KRAV_THE_UNREDEEMED, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .unknown_library(P0, 5)
        .build();
    let krav = bf(&s, P0, &KRAV_THE_UNREDEEMED);
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let i = ability_index(&s, krav, "Sacrifice X");
    let go = |cards: &[ObjectId]| {
        let you = vec![Target::Player(P0)];
        let x = cards.len() as u32;
        resolve_top(&activate_x(&s, P0, krav, i, you, sacrifice(cards), x).unwrap())
    };
    let s2 = go(&[bears, giant]);
    assert_eq!((hand(&s2, P0), life(&s2, P0), plus(&s2, krav)), (2, 22, 2));
    let s3 = go(&[bears, giant, krav]);
    assert_eq!((hand(&s3, P0), life(&s3, P0)), (3, 23));
    assert!(s3.permanents_controlled_by(P0).is_empty());
}

/// Virtus: after its combat damage, half the life that's left, rounded up.
#[test]
fn virtus_the_veiled_halves_the_life_left_after_the_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[VIRTUS_THE_VEILED])
        .life(P1, 10)
        .build();
    let virtus = bf(&s, P0, &VIRTUS_THE_VEILED);
    assert!(s.has_keyword(virtus, Keyword::Deathtouch));
    let s = resolve_stack(&hit_unblocked(&s, virtus));
    assert_eq!(life(&s, P1), 4);
}

/// Blaring Captain: every attacking Warrior, the others not.
#[test]
fn blaring_captain_pumps_attacking_warriors() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                BLARING_CAPTAIN,
                SICKLE_DANCER,
                GRIZZLY_BEARS,
                THRASHER_BRUTE,
            ],
        )
        .build();
    let captain = bf(&s, P0, &BLARING_CAPTAIN);
    let (bears, brute) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &THRASHER_BRUTE));
    let s = resolve_stack(&attacks(&s, &[&BLARING_CAPTAIN, &GRIZZLY_BEARS]));
    assert_eq!(
        (pt(&s, captain), pt(&s, bears), pt(&s, brute)),
        ((3, 3), (2, 2), (4, 3))
    );
}

/// Sickle Dancer: +1/+1 with another Warrior, checked as it triggers and
/// again as it resolves.
#[test]
fn sickle_dancer_needs_another_warrior_twice() {
    let alone = Scenario::new()
        .battlefield(P0, &[SICKLE_DANCER, GRIZZLY_BEARS])
        .build();
    assert!(attacks(&alone, &[&SICKLE_DANCER]).stack.is_empty());
    let s = Scenario::new()
        .battlefield(P0, &[SICKLE_DANCER, THRASHER_BRUTE])
        .build();
    let (dancer, brute) = (bf(&s, P0, &SICKLE_DANCER), bf(&s, P0, &THRASHER_BRUTE));
    let mut s = attacks(&s, &[&SICKLE_DANCER]);
    assert_eq!(pt(&resolve_top(&s), dancer), (4, 3));
    s.object_mut(brute).unwrap().damage = 9;
    assert_eq!(pt(&resolve_top(&s), dancer), (3, 2));
}

/// Soulblade Corrupter: a creature with a +1/+1 counter that attacks an
/// opponent, not one attacking a planeswalker or without a counter.
#[test]
fn soulblade_corrupter_gives_deathtouch_to_a_creature_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[SOULBLADE_CORRUPTER, GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[GIDEON_JURA])
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let gideon = bf(&s, P1, &GIDEON_JURA);
    let a = resolve_stack(&attacks(&s, &[&GRIZZLY_BEARS, &HILL_GIANT]));
    assert!(a.has_keyword(bears, Keyword::Deathtouch));
    assert!(!a.has_keyword(giant, Keyword::Deathtouch));
    let at_gideon = AttackDeclaration {
        attacker: bears,
        target: AttackTarget::Planeswalker(gideon),
    };
    let b = act(
        &to_declare_attackers(&s),
        GameAction::declare_attackers(P0, vec![at_gideon]).build(),
    );
    assert!(b.stack.is_empty());
}

/// Archfiend of Despair: no life gain for opponents, and each end step they
/// lose again what they lost this turn; two of them double it twice.
#[test]
fn archfiend_of_despair_repeats_the_life_lost() {
    for (fiends, left) in [(1, 14), (2, 8)] {
        let s = pool_for(
            Scenario::new()
                .battlefield(P0, &vec![ARCHFIEND_OF_DESPAIR; fiends])
                .hand(P0, &[LIGHTNING_BOLT, HEALING_SALVE]),
            P0,
            "{R}{W}",
        )
        .build();
        let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
        let p1 = vec![Target::Player(P1)];
        let s = cast_mode(&s, P0, &HEALING_SALVE, p1, Payment::from_pool(), Some(0));
        let s = resolve_top(&s);
        assert_eq!(life(&s, P1), 17, "no life gained");
        assert_eq!(life(&through_end_step(&s), P1), left);
    }
}

/// Inner Demon: +2/+2, flying and a Demon; the -2/-2 spares Demons, the
/// enchanted creature among them, and creatures that enter later.
#[test]
fn inner_demon_makes_a_demon_and_shrinks_the_rest() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[INNER_DEMON, HILL_GIANT])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let s = play(&s, P0, &INNER_DEMON, vec![Target::Object(bears)]);
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, bears), (4, 4));
    assert!(s.has_keyword(bears, Keyword::Flying));
    let c = s.characteristics(bears).unwrap();
    assert!(c.has_subtype("Demon") && c.has_subtype("Bear"));
    assert_eq!(pt(&s, giant), (1, 1));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let s = play(&s, P0, &HILL_GIANT, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &HILL_GIANT)), (3, 3));
}

/// Mindblade Render: once for all the combat damage dealt together if a
/// Warrior dealt any, however many did; none for other creatures.
#[test]
fn mindblade_render_draws_once_when_a_warrior_connects() {
    let s = Scenario::new()
        .battlefield(P0, &[MINDBLADE_RENDER, SICKLE_DANCER, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let connect = |attackers: &[&OracleId]| {
        let s = resolve_stack(&attacks(&s, attackers));
        let s = advance_until(&s, |s| {
            s.turn.step == Step::CombatDamage && s.priority.is_some()
        });
        let s = resolve_stack(&s);
        (hand(&s, P0), life(&s, P0))
    };
    assert_eq!(
        connect(&[&MINDBLADE_RENDER, &SICKLE_DANCER, &GRIZZLY_BEARS]),
        (1, 19)
    );
    assert_eq!(connect(&[&GRIZZLY_BEARS]), (0, 20));
}

/// Stunning Reversal: seven cards and 1 life instead of the next loss this
/// turn, whatever would cause it, once; exiled as it resolves.
#[test]
fn stunning_reversal_replaces_one_loss() {
    let s = plenty(
        Scenario::new()
            .life(P0, 3)
            .hand(P0, &[STUNNING_REVERSAL, LIGHTNING_BOLT, LIGHTNING_BOLT])
            .unknown_library(P0, 20),
        P0,
    )
    .build();
    let s = play(&s, P0, &STUNNING_REVERSAL, vec![]);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    assert!(!s.is_finished());
    assert_eq!((life(&s, P0), hand(&s, P0)), (1, 8));
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    assert!(s.is_finished());
}

/// With fewer than seven cards in the library the player loses just after
/// (704.5b).
#[test]
fn stunning_reversal_with_a_short_library_only_delays_the_loss() {
    let s = plenty(
        Scenario::new()
            .life(P0, 3)
            .hand(P0, &[STUNNING_REVERSAL, LIGHTNING_BOLT])
            .unknown_library(P0, 6),
        P0,
    )
    .build();
    let s = play(&s, P0, &STUNNING_REVERSAL, vec![]);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    assert!(s.is_finished());
}

/// Thrasher Brute: itself and each other Warrior of yours entering.
#[test]
fn thrasher_brute_drains_for_each_warrior_of_yours() {
    let s = plenty(
        Scenario::new().hand(P0, &[THRASHER_BRUTE, SICKLE_DANCER, GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let mut s = s;
    for (card, lives) in [
        (&THRASHER_BRUTE, (21, 19)),
        (&SICKLE_DANCER, (22, 18)),
        (&GRIZZLY_BEARS, (22, 18)),
    ] {
        s = play(&s, P0, card, vec![]);
        if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        }
        s = resolve_stack(&s);
        assert_eq!((life(&s, P0), life(&s, P1)), lives);
    }
}

/// Thrilling Encore: creature cards that went from the battlefield to any
/// graveyard this turn, all under your control.
#[test]
fn thrilling_encore_takes_back_the_creatures_that_died() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[THRILLING_ENCORE, LIGHTNING_BOLT, LIGHTNING_BOLT])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .graveyard(P1, &[AIR_ELEMENTAL]),
        P0,
    )
    .build();
    let mut s = s;
    for (p, card) in [(P0, &GRIZZLY_BEARS), (P1, &HILL_GIANT)] {
        let target = bf(&s, p, card);
        s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(target)]);
    }
    let s = play(&s, P0, &THRILLING_ENCORE, vec![]);
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    assert_eq!(s.object(giant).unwrap().owner, P1);
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.find_in_graveyard(P1, &AIR_ELEMENTAL).is_some());
}

/// Virtus's Maneuver: a friend returns a creature card from their own
/// graveyard, a foe sacrifices a creature of their choice; both foes at once.
#[test]
fn virtuss_maneuver_returns_for_friends_and_sacrifices_for_foes() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[VIRTUSS_MANEUVER])
            .graveyard(P0, &[AIR_ELEMENTAL, HILL_GIANT, LIGHTNING_BOLT])
            .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
            .graveyard(P1, &[AIR_ELEMENTAL])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT]),
        P0,
        "{2}{B}",
    )
    .build();
    let s = play(&s, P0, &VIRTUSS_MANEUVER, vec![]);
    let creatures = |s: &GameState, p| s.permanents_controlled_by(p).len();

    let a = option(&option(&s, P0, 0), P0, 1);
    let theirs = GameAction::ChooseObjects {
        player: P0,
        objects: vec![a.find_in_graveyard(P1, &AIR_ELEMENTAL).unwrap()],
    };
    assert!(apply(&a, theirs, &ApplyFlags::NONE).is_err());
    let air = a.find_in_graveyard(P0, &AIR_ELEMENTAL).unwrap();
    let a = choose(&a, P0, vec![air]);
    assert!(a.find_in_hand(P0, &AIR_ELEMENTAL).is_some());
    let a = choose(&a, P1, vec![bf(&a, P1, &GRIZZLY_BEARS)]);
    assert_eq!((creatures(&a, P0), creatures(&a, P1)), (2, 1));
    assert!(a.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());

    let b = option(&option(&s, P0, 1), P0, 1);
    let b = choose(&b, P0, vec![bf(&b, P0, &GRIZZLY_BEARS)]);
    assert_eq!(creatures(&b, P0), 2, "not before both chose");
    let b = choose(&b, P1, vec![bf(&b, P1, &GRIZZLY_BEARS)]);
    assert_eq!((creatures(&b, P0), creatures(&b, P1)), (1, 1));
}

/// Bloodborn Scoundrels: 2 life from a target opponent to you.
#[test]
fn bloodborn_scoundrels_drain_an_opponent() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BLOODBORN_SCOUNDRELS])
        .build();
    let s = play(&s, P0, &BLOODBORN_SCOUNDRELS, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!((life(&s, P0), life(&s, P1)), (22, 18));
}

/// Fan Favorite: any player may pay {2} to pump it.
#[test]
fn fan_favorite_is_pumped_by_anyone() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[FAN_FAVORITE])
        .build();
    let favorite = bf(&s, P0, &FAN_FAVORITE);
    let s = resolve_top(&use_ability(&s, P0, &FAN_FAVORITE, "+1/+1", vec![]).unwrap());
    let s = act(&s, GameAction::pass(P0));
    let s = activate(
        &s,
        P1,
        favorite,
        ability_index(&s, favorite, "+1/+1"),
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s.unwrap());
    assert_eq!(pt(&s, favorite), (4, 4));
}

/// Gang Up: a creature with power X or less.
#[test]
fn gang_up_destroys_a_creature_no_stronger_than_x() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GANG_UP])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let card = s.find_in_hand(P0, &GANG_UP).unwrap();
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let with = |x| {
        let action = GameAction::cast(P0, card)
            .x(x)
            .targets(vec![giant])
            .payment(Payment::from_pool())
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(with(2).is_err());
    let s = resolve_top(&with(3).unwrap());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}
