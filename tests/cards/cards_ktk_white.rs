//! Behaviour tests for the white Khans of Tarkir (KTK) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Answers a pending trigger-target choice with `target`, if one is asked.
fn target_if_asked(s: &GameState, target: Target) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, vec![target])
    } else {
        s.clone()
    }
}

fn morph() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    }
}

/// The 1/1 white Warrior tokens `player` controls.
fn warriors(s: &GameState, p: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == "Warrior Token")
        .count()
}

#[test]
fn alabaster_kirin_flies_and_has_vigilance() {
    let s = Scenario::new().battlefield(P0, &[ALABASTER_KIRIN]).build();
    let k = bf(&s, P0, &ALABASTER_KIRIN);
    assert!(s.has_keyword(k, Keyword::Flying) && s.has_keyword(k, Keyword::Vigilance));
    assert_eq!(stats(&s, k), (Some(2), Some(3)));
}

/// Brave the Sands: vigilance for your creatures, and each can block an
/// additional creature (cumulative with a second copy).
#[test]
fn brave_the_sands_gives_vigilance_and_extra_blocks() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .battlefield(P1, &[BRAVE_THE_SANDS, BEAR_CUB])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let cubs = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let blocker = bf(&s, P1, &BEAR_CUB);
    assert!(s.has_keyword(blocker, Keyword::Vigilance));
    assert!(
        !s.has_keyword(cubs[0], Keyword::Vigilance),
        "only its controller's"
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &cubs, P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let both = vec![
        BlockDeclaration {
            blocker,
            attacker: cubs[0],
        },
        BlockDeclaration {
            blocker,
            attacker: cubs[1],
        },
    ];
    apply(
        &s,
        GameAction::declare_blockers(P1, both).build(),
        &ApplyFlags::NONE,
    )
    .expect("one blocker may block two attackers");
}

#[test]
fn dazzling_ramparts_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[DAZZLING_RAMPARTS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let r = bf(&s, P0, &DAZZLING_RAMPARTS);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(s.has_keyword(r, Keyword::Defender));
    let i = ability_index(&s, r, "Tap target creature");
    let s = settle(
        &activate(
            &s,
            P0,
            r,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
}

/// End Hostilities: destroys every creature and everything attached to a
/// creature at once, but not other permanents.
#[test]
fn end_hostilities_destroys_creatures_and_what_is_attached() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .attached(P0, &GHOSTLY_WINGS, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[SERRA_ANGEL, ISLAND])
        .hand(P0, &[END_HOSTILITIES])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &END_HOSTILITIES,
        vec![],
        Payment::from_pool(),
    ));
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_in_graveyard(P0, &GHOSTLY_WINGS).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_some());
}

#[test]
fn firehoof_cavalry_pumps_with_red_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[FIREHOOF_CAVALRY])
        .mana(P0, ManaType::Red, 4)
        .build();
    let c = bf(&s, P0, &FIREHOOF_CAVALRY);
    let i = ability_index(&s, c, "gets +2/+0");
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, c), (Some(3), Some(1)));
    assert!(s.has_keyword(c, Keyword::Trample));
}

/// High Sentinels of Arashin: +1/+1 per other creature with a counter
/// (not per counter); its ability can target itself.
#[test]
fn high_sentinels_of_arashin_counts_creatures_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[HIGH_SENTINELS_OF_ARASHIN, GRIZZLY_BEARS, BEAR_CUB])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 3)
        .mana(P0, ManaType::White, 4)
        .build();
    let h = bf(&s, P0, &HIGH_SENTINELS_OF_ARASHIN);
    let cub = bf(&s, P0, &BEAR_CUB);
    assert_eq!(
        stats(&s, h),
        (Some(4), Some(5)),
        "three counters, one creature"
    );
    let i = ability_index(&s, h, "Put a +1/+1 counter");
    let s = settle(
        &activate(
            &s,
            P0,
            h,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        stats(&s, h),
        (Some(5), Some(6)),
        "a second creature has one"
    );
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

#[test]
fn jeskai_student_has_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[JESKAI_STUDENT])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let j = bf(&s, P0, &JESKAI_STUDENT);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(stats(&s, j), (Some(2), Some(4)));
}

#[test]
fn mardu_hateblade_gains_deathtouch_for_black_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[MARDU_HATEBLADE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let h = bf(&s, P0, &MARDU_HATEBLADE);
    assert!(!s.has_keyword(h, Keyword::Deathtouch));
    let i = ability_index(&s, h, "gains deathtouch");
    let s = settle(&activate(&s, P0, h, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(h, Keyword::Deathtouch));
}

/// Mardu Hordechief: raid makes a Warrior only if you attacked this turn.
#[test]
fn mardu_hordechief_needs_raid() {
    let build = |attacked: bool| {
        Scenario::new()
            .hand(P0, &[MARDU_HORDECHIEF])
            .attacked_this_turn(attacked)
            .mana(P0, ManaType::White, 3)
            .build()
    };
    let s = settle(&cast(
        &build(true),
        P0,
        &MARDU_HORDECHIEF,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(warriors(&s, P0), 1);
    let s = settle(&cast(
        &build(false),
        P0,
        &MARDU_HORDECHIEF,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(warriors(&s, P0), 0);
}

/// Master of Pearls: turning it face up gives your creatures +2/+2.
#[test]
fn master_of_pearls_pumps_the_team_when_turned_face_up() {
    let s = Scenario::new()
        .hand(P0, &[MASTER_OF_PEARLS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 8)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let id = s.find_in_hand(P0, &MASTER_OF_PEARLS).unwrap();
    let s = act(&s, GameAction::cast(P0, id).payment(morph()).build());
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(morph()).build(),
    );
    let s = settle(&s);
    assert_eq!(stats(&s, id), (Some(4), Some(4)));
    assert_eq!(stats(&s, bears), (Some(4), Some(4)));
}

/// Rush of Battle: +2/+1 for all; only the Warriors there as it resolves
/// gain lifelink.
#[test]
fn rush_of_battle_gives_warriors_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[SEEKER_OF_THE_WAY, GRIZZLY_BEARS])
        .hand(P0, &[RUSH_OF_BATTLE])
        .mana(P0, ManaType::White, 4)
        .build();
    let warrior = bf(&s, P0, &SEEKER_OF_THE_WAY);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(&s, P0, &RUSH_OF_BATTLE, vec![], Payment::from_pool()));
    assert_eq!(stats(&s, bears), (Some(4), Some(3)));
    assert!(s.has_keyword(warrior, Keyword::Lifelink));
    assert!(!s.has_keyword(bears, Keyword::Lifelink));
}

#[test]
fn sage_eye_harrier_and_war_behemoth_morph() {
    let s = Scenario::new()
        .hand(P0, &[SAGE_EYE_HARRIER])
        .mana(P0, ManaType::White, 8)
        .build();
    let id = s.find_in_hand(P0, &SAGE_EYE_HARRIER).unwrap();
    let s = act(&s, GameAction::cast(P0, id).payment(morph()).build());
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(morph()).build(),
    );
    assert_eq!(stats(&s, id), (Some(1), Some(5)));
    assert!(s.has_keyword(id, Keyword::Flying));

    let s = Scenario::new()
        .hand(P0, &[WAR_BEHEMOTH])
        .mana(P0, ManaType::White, 8)
        .build();
    let id = s.find_in_hand(P0, &WAR_BEHEMOTH).unwrap();
    let s = act(&s, GameAction::cast(P0, id).payment(morph()).build());
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert_eq!(stats(&s, id), (Some(2), Some(2)));
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(morph()).build(),
    );
    assert_eq!(stats(&s, id), (Some(3), Some(6)));
}

/// Seeker of the Way: a noncreature spell gives +1/+1 and lifelink until
/// end of turn; a creature spell doesn't.
#[test]
fn seeker_of_the_way_gains_lifelink_on_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SEEKER_OF_THE_WAY])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let k = bf(&s, P0, &SEEKER_OF_THE_WAY);
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(!s.has_keyword(k, Keyword::Lifelink));
    assert_eq!(stats(&s, k), (Some(2), Some(2)));
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.has_keyword(k, Keyword::Lifelink));
    assert_eq!(stats(&s, k), (Some(3), Some(3)));
}

#[test]
fn siegecraft_gives_plus_two_plus_four() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SIEGECRAFT, P0, &GRIZZLY_BEARS)
        .build();
    assert_eq!(stats(&s, bf(&s, P0, &GRIZZLY_BEARS)), (Some(4), Some(6)));
}

/// Suspension Field: exiles a creature with toughness 3 or greater (not
/// smaller) until it leaves; it returns when the enchantment goes.
#[test]
fn suspension_field_exiles_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[SUSPENSION_FIELD, NATURALIZE])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUSPENSION_FIELD,
        vec![],
        Payment::from_pool(),
    ));
    // Only the Angel (toughness 4) is a legal target.
    let s = target_if_asked(&s, Target::Object(angel));
    let s = settle(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    let field = bf(&s, P0, &SUSPENSION_FIELD);
    let s = settle(&cast(
        &s,
        P0,
        &NATURALIZE,
        vec![Target::Object(field)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some(), "returns");
}

#[test]
fn take_up_arms_makes_three_warriors() {
    let s = Scenario::new()
        .hand(P0, &[TAKE_UP_ARMS])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = settle(&cast(&s, P0, &TAKE_UP_ARMS, vec![], Payment::from_pool()));
    assert_eq!(warriors(&s, P0), 3);
}

/// Timely Hordemate: raid returns a creature card with mana value 2 or
/// less from your graveyard; a bigger one isn't a legal target.
#[test]
fn timely_hordemate_returns_a_cheap_creature_with_raid() {
    let build = |attacked: bool| {
        Scenario::new()
            .hand(P0, &[TIMELY_HORDEMATE])
            .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL])
            .attacked_this_turn(attacked)
            .mana(P0, ManaType::White, 4)
            .build()
    };
    let s = build(true);
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TIMELY_HORDEMATE,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_if_asked(&s, Target::Object(cub));
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    // No raid: no trigger at all.
    let s = settle(&cast(
        &build(false),
        P0,
        &TIMELY_HORDEMATE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

#[test]
fn venerable_lammasu_is_a_big_flier() {
    let s = Scenario::new()
        .battlefield(P0, &[VENERABLE_LAMMASU])
        .build();
    let l = bf(&s, P0, &VENERABLE_LAMMASU);
    assert!(s.has_keyword(l, Keyword::Flying));
    assert_eq!(stats(&s, l), (Some(5), Some(4)));
}

/// Wingmate Roc: raid makes a 3/4 flying Bird; attacking gains life for
/// each attacking creature (itself included).
#[test]
fn wingmate_roc_raids_and_gains_life_for_attackers() {
    let s = Scenario::new()
        .hand(P0, &[WINGMATE_ROC])
        .attacked_this_turn(true)
        .mana(P0, ManaType::White, 5)
        .build();
    let s = settle(&cast(&s, P0, &WINGMATE_ROC, vec![], Payment::from_pool()));
    let birds: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Bird Token")
        .collect();
    assert_eq!(birds.len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[WINGMATE_ROC, GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let roc = bf(&s, P0, &WINGMATE_ROC);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[roc, bears], P1);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// Rule 702.107a: activates `card`'s outlast ability (its first ability)
/// with `pool`; it taps and gets a +1/+1 counter. Grizzly Bears sits beside
/// it without a counter. Returns the state after it resolves.
fn outlast_check(card: &OracleId, pool: &[(ManaType, u32)]) -> GameState {
    let mut sc = Scenario::new().battlefield(P0, &[card.clone(), GRIZZLY_BEARS]);
    for (kind, n) in pool {
        sc = sc.mana(P0, *kind, *n);
    }
    let s = sc.build();
    let id = s.find_on_battlefield(P0, card).unwrap();
    let mut s = activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap();
    assert!(s.object(id).unwrap().tapped);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
    // Rule 602.5d: only as a sorcery, and not again while tapped.
    assert!(activate(&s, P0, id, 0, vec![], Payment::from_pool()).is_err());
    s
}

/// `card` and Grizzly Bears after `card` outlasted: `card` (with a +1/+1
/// counter) has `keyword`, the Bears (without one) don't.
fn outlast_grants(card: &OracleId, pool: &[(ManaType, u32)], keyword: Keyword) {
    let s = outlast_check(card, pool);
    let id = s.find_on_battlefield(P0, card).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(id, keyword), "{card} has {keyword:?}");
    assert!(!s.has_keyword(bears, keyword));
}

/// Abzan Battle Priest: "Outlast {W}. Each creature you control with a
/// +1/+1 counter on it has lifelink."
#[test]
fn abzan_battle_priest_gives_countered_creatures_lifelink() {
    outlast_grants(
        &ABZAN_BATTLE_PRIEST,
        &[(ManaType::White, 1)],
        Keyword::Lifelink,
    );
}

/// Abzan Falconer: "Outlast {W}. Each creature you control with a +1/+1
/// counter on it has flying."
#[test]
fn abzan_falconer_gives_countered_creatures_flying() {
    outlast_grants(&ABZAN_FALCONER, &[(ManaType::White, 1)], Keyword::Flying);
}

/// Ainok Bond-Kin: "Outlast {1}{W}. Each creature you control with a
/// +1/+1 counter on it has first strike."
#[test]
fn ainok_bond_kin_gives_countered_creatures_first_strike() {
    outlast_grants(
        &AINOK_BOND_KIN,
        &[(ManaType::White, 1), (ManaType::Colorless, 1)],
        Keyword::FirstStrike,
    );
}

/// Herald of Anafenza: "Outlast {2}{W}. Whenever you activate this
/// creature's outlast ability, create a 1/1 white Warrior creature token."
#[test]
fn herald_of_anafenza_makes_a_warrior_when_it_outlasts() {
    let s = outlast_check(
        &HERALD_OF_ANAFENZA,
        &[(ManaType::White, 1), (ManaType::Colorless, 2)],
    );
    let warrior = s
        .find_on_battlefield_named(P0, "Warrior Token")
        .expect("a Warrior token");
    assert_eq!((s.power(warrior), s.toughness(warrior)), (Some(1), Some(1)));
}

/// Salt Road Patrol: "Outlast {1}{W}."
#[test]
fn salt_road_patrol_outlasts() {
    let s = outlast_check(
        &SALT_ROAD_PATROL,
        &[(ManaType::White, 1), (ManaType::Colorless, 1)],
    );
    let id = s.find_on_battlefield(P0, &SALT_ROAD_PATROL).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(6)));
}

/// Rules 702.37e, 701.20a: casts `card` face down for {3}, then turns it
/// face up by revealing the other copy in hand (which stays there); returns
/// the state and the permanent, its "turned face up" trigger pending.
fn turn_up_revealing_ktk_w(card: &OracleId, setup: Scenario) -> (GameState, ObjectId) {
    let s = setup
        .hand(P0, &[card.clone(), card.clone()])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let id = s.find_in_hand(P0, card).unwrap();
    let pay = Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, id, vec![], pay).unwrap());
    let fd = *s.battlefield.last().unwrap();
    assert!(s.object(fd).unwrap().face_down);
    let other = s.find_in_hand(P0, card).unwrap();
    let ways = queries::face_up_options(&s, P0);
    assert_eq!(ways.len(), 1);
    assert_eq!(ways[0].reveal_candidates, vec![other]);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, fd)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                additional: vec![AdditionalCost::Reveal(other)],
                ..Payment::default()
            })
            .build(),
    );
    assert!(!s.object(fd).unwrap().face_down);
    assert!(
        s.find_in_hand(P0, card).is_some(),
        "the revealed card stays"
    );
    (s, fd)
}

#[test]
fn watcher_of_the_roost_turns_face_up_revealing_a_white_card() {
    let (s, _) = turn_up_revealing_ktk_w(&WATCHER_OF_THE_ROOST, Scenario::new());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}
