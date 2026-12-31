//! Behaviour tests for the white Battlebond (BBD) cards: each test casts,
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

fn tapped(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().tapped
}

fn warriors(s: &GameState, p: PlayerId) -> usize {
    let warrior = ObjectFilter::permanent().token(true).subtype("Warrior");
    s.objects_matching(&warrior, p, None)
        .iter()
        .filter(|id| s.object(**id).unwrap().controller == p)
        .count()
}

/// Runs to the beginning of combat with a trigger to put on the stack or to
/// resolve.
fn combat_begins(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::BeginningOfCombat && (s.pending.is_some() || !s.stack.is_empty())
    })
}

/// Aurora Champion: a target only with another Warrior, checked again as the
/// ability resolves.
#[test]
fn aurora_champion_taps_a_creature_beside_another_warrior() {
    let with = |others: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[AURORA_CHAMPION])
            .battlefield(P0, others)
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let s = to_declare_attackers(&s);
        attack(&s, P0, &[bf(&s, P0, &AURORA_CHAMPION)], P1)
    };
    let s = with(&[GRIZZLY_BEARS]);
    assert!(s.pending.is_none() && s.stack.is_empty());

    let s = with(&[RUSHBLADE_COMMANDER]);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    assert!(tapped(&resolve_top(&s), giant));

    // The other Warrior gone before it resolves (603.4): nothing.
    let mut gone = s.clone();
    let other = bf(&s, P0, &RUSHBLADE_COMMANDER);
    gone.object_mut(other).unwrap().damage = 9;
    let gone = resolve_top(&gone);
    assert!(!tapped(&gone, giant));
}

/// Brightling: vigilance, lifelink, back to hand, and +1/-1 or -1/+1 chosen
/// as the ability resolves.
#[test]
fn brightling_does_each_of_its_four_things() {
    let s = plenty(Scenario::new().battlefield(P0, &[BRIGHTLING]), P0).build();
    let it = bf(&s, P0, &BRIGHTLING);
    let v = resolve_top(&use_ability(&s, P0, &BRIGHTLING, "vigilance", vec![]).unwrap());
    assert!(v.has_keyword(it, Keyword::Vigilance));
    let l = resolve_top(&use_ability(&s, P0, &BRIGHTLING, "lifelink", vec![]).unwrap());
    assert!(l.has_keyword(it, Keyword::Lifelink));
    let r = resolve_top(&use_ability(&s, P0, &BRIGHTLING, "Return", vec![]).unwrap());
    assert!(r.find_in_hand(P0, &BRIGHTLING).is_some());
    let g = use_ability(&s, P0, &BRIGHTLING, "+1/-1", vec![]).unwrap();
    assert!(g.pending.is_none(), "chosen as it resolves");
    let g = resolve_top(&g);
    assert_eq!(pt(&option(&g, P0, 0), it), (4, 2));
    assert_eq!(pt(&option(&g, P0, 1), it), (2, 4));
}

/// Arena Rector: exiled as it dies, it finds a planeswalker; declined, or
/// gone from the graveyard, it doesn't.
#[test]
fn arena_rector_is_exiled_to_fetch_a_planeswalker() {
    let start = |ghoul: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[ARENA_RECTOR])
            .library(P0, &[FOREST, GIDEON_JURA, GRIZZLY_BEARS])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let rector = bf(&s, P0, &ARENA_RECTOR);
        let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(rector)]);
        assert_eq!(s.stack.len(), 1);
        let mut s = s;
        if ghoul {
            // It leaves the graveyard first.
            let card = s.find_in_graveyard(P0, &ARENA_RECTOR).unwrap();
            let graveyard = &mut s.player_mut(P0).graveyard;
            graveyard.retain(|id| *id != card);
            s.objects.remove(&card);
        }
        resolve_top(&s)
    };
    let s = start(false);
    let no = option(&s, P0, 0);
    assert!(no.find_in_graveyard(P0, &ARENA_RECTOR).is_some() && no.pending.is_none());
    let yes = option(&s, P0, 1);
    assert_eq!(exiled_owned_by(&yes, P0).len(), 1);
    let gideon = find_in_library(&yes, P0, &GIDEON_JURA).unwrap();
    let yes = choose(&yes, P0, vec![gideon]);
    let gideon = bf(&yes, P0, &GIDEON_JURA);
    assert_eq!(
        yes.object(gideon).unwrap().counters[&CounterKind::Loyalty],
        6
    );

    let s = start(true);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(s.pending.is_none(), "no search without the exile");
    assert!(s.find_on_battlefield(P0, &GIDEON_JURA).is_none());
}

/// Jubilant Mascot: the targets as it triggers, {3}{W} as it resolves, never
/// itself.
#[test]
fn jubilant_mascot_supports_two_others_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[JUBILANT_MASCOT, GRIZZLY_BEARS])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (mascot, bears) = (bf(&s, P0, &JUBILANT_MASCOT), bf(&s, P0, &GRIZZLY_BEARS));
    let giant = bf(&s, P1, &HILL_GIANT);
    let lands: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| ![mascot, bears].contains(id))
        .collect();
    let s = combat_begins(&s);
    let itself = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(mascot), Target::Unchosen],
    };
    assert!(apply(&s, itself, &ApplyFlags::NONE).is_err());
    let s = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(giant)]);
    let s = resolve_top(&s);
    let no = pay(&s, P0, None);
    assert_eq!((plus(&no, bears), plus(&no, giant)), (0, 0));
    let yes = pay(&s, P0, Some(Payment::tap(&lands)));
    assert_eq!((plus(&yes, bears), plus(&yes, giant)), (1, 1));
    assert!(lands.iter().all(|l| tapped(&yes, *l)));
}

/// Regna's Sanction: a friend's creatures grow; a foe keeps one untapped
/// creature of their choice and the rest are tapped.
#[test]
fn regnas_sanction_grows_friends_and_taps_foes() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[REGNAS_SANCTION])
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, AIR_ELEMENTAL])
            .battlefield_tapped(P1, &[SERRA_ANGEL]),
        P0,
        "{3}{W}",
    )
    .build();
    let on = |p| [bf(&s, p, &GRIZZLY_BEARS), bf(&s, p, &HILL_GIANT)];
    let (mine, theirs) = (on(P0), on(P1));
    let (air, angel) = (bf(&s, P1, &AIR_ELEMENTAL), bf(&s, P1, &SERRA_ANGEL));
    let s = play(&s, P0, &REGNAS_SANCTION, vec![]);

    // You a friend, the opponent a foe.
    let a = option(&option(&s, P0, 0), P0, 1);
    assert!(mine.iter().all(|c| plus(&a, *c) == 1));
    let tapped_one = GameAction::ChooseObjects {
        player: P1,
        objects: vec![angel],
    };
    assert!(apply(&a, tapped_one, &ApplyFlags::NONE).is_err());
    let a = choose(&a, P1, vec![air]);
    assert!(!tapped(&a, air) && theirs.iter().all(|c| tapped(&a, *c)));
    assert!(mine.iter().all(|c| !tapped(&a, *c)));
    assert!(theirs.iter().all(|c| plus(&a, *c) == 0));

    // Both foes: you choose first (it's your turn), then they do, then the
    // rest of both players' creatures are tapped.
    let b = option(&option(&s, P0, 1), P0, 1);
    let b = choose(&b, P0, vec![mine[0]]);
    assert!(!tapped(&b, mine[1]), "not before everyone chose");
    let b = choose(&b, P1, vec![theirs[0]]);
    assert!(!tapped(&b, mine[0]) && !tapped(&b, theirs[0]));
    assert!(tapped(&b, mine[1]) && tapped(&b, theirs[1]) && tapped(&b, air));

    // Both friends: tapped creatures get counters too.
    let c = option(&option(&s, P0, 0), P0, 0);
    assert!(
        mine.iter()
            .chain(&theirs)
            .chain(&[air, angel])
            .all(|x| plus(&c, *x) == 1)
    );
    assert!(c.pending.is_none() && !tapped(&c, air));
}

/// A foe without an untapped creature has nothing to choose or tap.
#[test]
fn regnas_sanction_may_name_a_foe_with_no_untapped_creature() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[REGNAS_SANCTION])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield_tapped(P1, &[SERRA_ANGEL]),
        P0,
        "{3}{W}",
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &REGNAS_SANCTION, vec![]);
    let s = option(&option(&s, P0, 0), P0, 1);
    assert!(s.pending.is_none());
    assert!(!tapped(&s, bears));
}

/// Together Forever: support 2 on entering, then a creature with a counter
/// comes back to its owner's hand when it dies this turn, even if it lost
/// its counters meanwhile.
#[test]
fn together_forever_supports_and_returns_a_creature_that_dies() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[TOGETHER_FOREVER, LIGHTNING_BOLT])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, AIR_ELEMENTAL]),
        P0,
    )
    .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let air = bf(&s, P1, &AIR_ELEMENTAL);
    let s = play(&s, P0, &TOGETHER_FOREVER, vec![]);
    let s = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(giant)]);
    let s = resolve_top(&s);
    assert_eq!((plus(&s, bears), plus(&s, giant), plus(&s, air)), (1, 1, 0));

    let choose_target = |id| {
        use_ability(
            &s,
            P0,
            &TOGETHER_FOREVER,
            "Choose target",
            vec![Target::Object(id)],
        )
    };
    assert!(choose_target(air).is_err(), "it has no counter");
    let mut s = resolve_top(&choose_target(giant).unwrap());
    s.object_mut(giant).unwrap().counters.clear();
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(giant)]);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

/// The return lasts only this turn.
#[test]
fn together_forever_forgets_the_creature_next_turn() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[TOGETHER_FOREVER, GRIZZLY_BEARS])
            .battlefield(P1, &[MOUNTAIN])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
            .hand(P1, &[LIGHTNING_BOLT])
            .unknown_library(P1, 3),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = use_ability(
        &s,
        P0,
        &TOGETHER_FOREVER,
        "Choose target",
        vec![Target::Object(bears)],
    );
    let s = resolve_top(&s.unwrap());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::tap(&[mountain]),
    );
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Regna: two Warriors at each end step after you gained life, the
/// opponent's turn included; nothing otherwise.
#[test]
fn regna_makes_two_warriors_after_life_was_gained() {
    let quiet = Scenario::new()
        .battlefield(P0, &[REGNA_THE_REDEEMER])
        .build();
    assert!(quiet.has_keyword(bf(&quiet, P0, &REGNA_THE_REDEEMER), Keyword::Flying));
    let quiet = advance_until(&quiet, |s| s.turn.step == Step::End);
    assert!(quiet.stack.is_empty());

    for turn_of in [P0, P1] {
        let s = Scenario::new()
            .active_player(turn_of)
            .battlefield(P0, &[REGNA_THE_REDEEMER])
            .hand(P0, &[HEALING_SALVE])
            .mana(P0, ManaType::White, 1)
            .build();
        let s = if turn_of == P1 {
            act(&s, GameAction::pass(P1))
        } else {
            s
        };
        let s = cast_mode(
            &s,
            P0,
            &HEALING_SALVE,
            vec![Target::Player(P0)],
            Payment::from_pool(),
            Some(0),
        );
        let s = resolve_top(&s);
        let s = through_end_step(&s);
        assert_eq!((warriors(&s, P0), warriors(&s, P1)), (2, 0));
    }
}

/// Sylvia: Dragons you control have double strike. Partner with: entering,
/// she lets target player fetch Khorvath.
#[test]
fn sylvia_brightspear_arms_dragons_and_fetches_khorvath() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[SYLVIA_BRIGHTSPEAR])
            .battlefield(P0, &[SHIVAN_DRAGON, GRIZZLY_BEARS])
            .battlefield(P1, &[SHIVAN_DRAGON])
            .library(P0, &[FOREST, KHORVATH_BRIGHTFLAME, FOREST]),
        P0,
        "{2}{W}",
    )
    .build();
    let s = play(&s, P0, &SYLVIA_BRIGHTSPEAR, vec![]);
    let strikes = |id| s.has_keyword(id, Keyword::DoubleStrike);
    assert!(strikes(bf(&s, P0, &SHIVAN_DRAGON)) && strikes(bf(&s, P0, &SYLVIA_BRIGHTSPEAR)));
    assert!(!strikes(bf(&s, P1, &SHIVAN_DRAGON)) && !strikes(bf(&s, P0, &GRIZZLY_BEARS)));

    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    let s = option(&s, P0, 1);
    let found = find_in_library(&s, P0, &KHORVATH_BRIGHTFLAME).unwrap();
    let s = choose(&s, P0, vec![found]);
    assert!(s.find_in_hand(P0, &KHORVATH_BRIGHTFLAME).is_some());
}

/// Blaring Recruiter and Proud Mentor: a Warrior token for {2}{W}; tap a
/// creature for {W} and a tap.
#[test]
fn blaring_recruiter_makes_warriors_and_proud_mentor_taps() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[BLARING_RECRUITER, PROUD_MENTOR])
            .battlefield(P1, &[HILL_GIANT]),
        P0,
    )
    .build();
    let s = resolve_top(&use_ability(&s, P0, &BLARING_RECRUITER, "Create", vec![]).unwrap());
    assert_eq!(warriors(&s, P0), 1);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = use_ability(
        &s,
        P0,
        &PROUD_MENTOR,
        "Tap target",
        vec![Target::Object(giant)],
    );
    let s = resolve_top(&s.unwrap());
    assert!(tapped(&s, giant) && tapped(&s, bf(&s, P0, &PROUD_MENTOR)));
}

/// Bring Down: only a creature with power 4 or greater; with assist
/// (702.132a), the opponent may pay the generic mana.
#[test]
fn bring_down_with_an_opponents_help() {
    let s = Scenario::new()
        .hand(P0, &[BRING_DOWN])
        .battlefield(P0, &[PLAINS])
        .battlefield(P1, &[FOREST, FOREST, FOREST, CRAW_WURM, HILL_GIANT])
        .build();
    let card = s.find_in_hand(P0, &BRING_DOWN).unwrap();
    let wurm = Target::Object(bf(&s, P1, &CRAW_WURM));
    let assist = || Payment {
        additional: vec![AdditionalCost::Assist(P1)],
        ..Payment::default()
    };
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    assert!(cast_from(&s, P0, card, vec![giant], assist()).is_err());
    let s = cast_from(&s, P0, card, vec![wurm], assist()).unwrap();
    let forests: Vec<ObjectId> = s
        .permanents_controlled_by(P1)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.oracle_id == Some(FOREST))
        .collect();
    let pays = |s: &GameState, player, payment| {
        let payment = Some(payment);
        act(s, GameAction::PayCost { player, payment })
    };
    let three = Payment {
        times: 3,
        ..Payment::tap(&forests)
    };
    let s = pays(&s, P1, three);
    let s = pays(&s, P0, Payment::tap(&[bf(&s, P0, &PLAINS)]));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &CRAW_WURM).is_some());
}

/// Dwarven Lightsmith: your creatures get +1/+1 until end of turn.
#[test]
fn dwarven_lightsmith_pumps_your_team() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DWARVEN_LIGHTSMITH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = resolve_top(&play(&s, P0, &DWARVEN_LIGHTSMITH, vec![]));
    let sizes = [
        (P0, GRIZZLY_BEARS),
        (P0, DWARVEN_LIGHTSMITH),
        (P1, HILL_GIANT),
    ]
    .map(|(p, c)| pt(&s, bf(&s, p, &c)));
    assert_eq!(sizes, [(3, 3), (4, 5), (3, 3)]);
}

/// Play of the Game: every nonland permanent is exiled.
#[test]
fn play_of_the_game_exiles_all_but_lands() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PLAY_OF_THE_GAME])
        .battlefield(P0, &[GRIZZLY_BEARS, PLAINS])
        .battlefield(P1, &[HILL_GIANT, SOL_RING, FOREST])
        .build();
    let s = play(&s, P0, &PLAY_OF_THE_GAME, vec![]);
    assert_eq!(s.permanents().count(), 2);
    assert_eq!(exiled_owned_by(&s, P1).len(), 2);
}

/// Skystreamer: a target player gains 4 life.
#[test]
fn skystreamer_gives_a_player_life() {
    let s = plenty(Scenario::new(), P0).hand(P0, &[SKYSTREAMER]).build();
    let s = play(&s, P0, &SKYSTREAMER, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 24);
}

/// Together Forever: "support 2" on a permanent is up to two other target
/// creatures (rule 701.41a), also for an enchantment that's a creature.
#[test]
fn together_forever_never_supports_itself() {
    let s = Scenario::new()
        .hand(P0, &[TOGETHER_FOREVER])
        .mana(P0, ManaType::White, 2)
        .battlefield(P0, &[OPALESCENCE, GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = play(&s, P0, &TOGETHER_FOREVER, vec![]);
    let forever = s.find_on_battlefield(P0, &TOGETHER_FOREVER).unwrap();
    assert!(s.is_creature(forever));
    let targets = |ids: &[ObjectId]| GameAction::ChooseTargets {
        player: P0,
        targets: ids.iter().map(|id| Target::Object(*id)).collect(),
    };
    assert!(apply(&s, targets(&[bears, forever]), &ApplyFlags::NONE).is_err());
    assert!(apply(&s, targets(&[bears]), &ApplyFlags::NONE).is_ok());
}
