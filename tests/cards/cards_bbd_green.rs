//! Behaviour tests for the green Battlebond (BBD) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn hand(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

/// P0's `attackers` attack P1.
fn attacks(s: &GameState, attackers: &[&OracleId]) -> GameState {
    let s = to_declare_attackers(s);
    let ids: Vec<ObjectId> = attackers.iter().map(|c| bf(&s, P0, c)).collect();
    attack(&s, P0, &ids, P1)
}

/// Gorm: blocked by two or more creatures if two can, by one if only one
/// can, by none if none can.
#[test]
fn gorm_the_great_must_be_blocked_by_two() {
    let facing = |able: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[GORM_THE_GREAT])
            .battlefield(P1, able)
            .battlefield_tapped(P1, &[AIR_ELEMENTAL])
            .build();
        let gorm = bf(&s, P0, &GORM_THE_GREAT);
        let s = attacks(&s, &[&GORM_THE_GREAT]);
        assert!(!s.object(gorm).unwrap().tapped);
        (to_declare_blockers(&s), gorm)
    };
    let (s, gorm) = facing(&[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL]);
    let [a, b, c] = [&GRIZZLY_BEARS, &HILL_GIANT, &SERRA_ANGEL].map(|x| bf(&s, P1, x));
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(a, gorm)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(a, gorm), (b, gorm)]).is_ok());
    assert!(try_declare_blocks(&s, P1, &[(a, gorm), (b, gorm), (c, gorm)]).is_ok());
    let (s, gorm) = facing(&[GRIZZLY_BEARS]);
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bf(&s, P1, &GRIZZLY_BEARS), gorm)]).is_ok());
}

/// Pir: one more of each kind of counter put on your permanents, entering
/// ones included, not on the opponent's.
#[test]
fn pir_adds_one_to_each_kind_of_counter() {
    let both = CardDefinition::sorcery(OracleId::new("test-both"), "Both Kinds", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(2),
            },
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::Named("charge".into()),
                count: Amount::Fixed(1),
            },
        ]),
    );
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[PIR_IMAGINATIVE_RASCAL, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[GIDEON_JURA])
            .card_in_hand(P0, both),
        P0,
    )
    .build();
    let card = s.find_in_hand_named(P0, "Both Kinds").unwrap();
    for (p, c, n) in [(P0, &GRIZZLY_BEARS, (3, 2)), (P1, &HILL_GIANT, (2, 1))] {
        let id = bf(&s, p, c);
        let s = cast_from(&s, P0, card, vec![Target::Object(id)], Payment::from_pool());
        let s = resolve_top(&s.unwrap());
        let charge = s.object(id).unwrap().counters[&CounterKind::Named("charge".into())];
        assert_eq!((plus(&s, id), charge), n);
    }
    let s = play(&s, P0, &GIDEON_JURA, vec![]);
    let gideon = s.object(bf(&s, P0, &GIDEON_JURA)).unwrap();
    assert_eq!(gideon.counters[&CounterKind::Loyalty], 7);
}

/// Ley Weaver and Soulblade Renewer: two different lands untapped; up to two
/// other creatures supported.
#[test]
fn ley_weaver_untaps_lands_and_soulblade_renewer_supports() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[LEY_WEAVER, GRIZZLY_BEARS])
            .battlefield_tapped(P0, &[FOREST, MOUNTAIN])
            .hand(P0, &[SOULBLADE_RENEWER]),
        P0,
        "{4}{G}",
    )
    .build();
    let lands = [bf(&s, P0, &FOREST), bf(&s, P0, &MOUNTAIN)];
    let untap = |ids: [ObjectId; 2]| {
        let targets = ids.map(Target::Object).to_vec();
        use_ability(&s, P0, &LEY_WEAVER, "Untap", targets)
    };
    assert!(untap([lands[0], lands[0]]).is_err());
    let u = resolve_top(&untap(lands).unwrap());
    assert!(lands.iter().all(|l| !u.object(*l).unwrap().tapped));

    let s = play(&s, P0, &SOULBLADE_RENEWER, vec![]);
    // Its own two abilities trigger: support asks for its targets.
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let mut s = s;
    while matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        let support = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(bears), Target::Unchosen],
        };
        s = apply(&s, support, &ApplyFlags::NONE)
            .unwrap_or_else(|_| choose_targets(&s, P0, vec![Target::Player(P1)]));
    }
    while !s.stack.is_empty() {
        s = resolve_stack(&s);
        if s.pending.is_some() {
            s = option(&s, P1, 0);
        }
    }
    assert_eq!(plus(&s, bears), 1);
}

/// Bramble Sovereign: {1}{G} for a copy, made by the creature's controller;
/// tokens don't trigger it, and a creature that died since is copied as it
/// was.
#[test]
fn bramble_sovereign_copies_an_entering_creature() {
    let s = plenty(
        plenty(
            Scenario::new()
                .active_player(P1)
                .battlefield(P0, &[BRAMBLE_SOVEREIGN])
                .hand(P0, &[LIGHTNING_BOLT])
                .hand(P1, &[HILL_GIANT]),
            P0,
        ),
        P1,
    )
    .build();
    let giants = |s: &GameState, p| {
        let all = s.permanents_controlled_by(p);
        let giant = |id: &&ObjectId| s.object(**id).unwrap().card.name == "Hill Giant";
        all.iter().filter(giant).count()
    };
    let s = play(&s, P1, &HILL_GIANT, vec![]);
    assert_eq!(s.stack.len(), 1);
    let offered = resolve_top(&s);
    assert_eq!(giants(&pay(&offered, P0, None), P1), 1);
    let made = pay(&offered, P0, Some(Payment::from_pool()));
    assert_eq!((giants(&made, P1), giants(&made, P0)), (2, 0));
    assert!(made.stack.is_empty(), "not for the token");

    let giant = bf(&s, P1, &HILL_GIANT);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(giants(&s, P1), 1);
}

/// Combo Attack: two different creatures of yours are needed; both hit the
/// third target at once, and one gone leaves the other's damage.
#[test]
fn combo_attack_needs_two_attackers() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[COMBO_ATTACK])
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[SHIVAN_DRAGON]),
        P0,
        "{2}{G}",
    )
    .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let dragon = bf(&s, P1, &SHIVAN_DRAGON);
    let at = |a: ObjectId, b: ObjectId| {
        let targets = [a, b, dragon].map(Target::Object).to_vec();
        try_cast(&s, P0, &COMBO_ATTACK, targets, Payment::from_pool())
    };
    assert!(at(bears, bears).is_err());
    assert!(at(bears, dragon).is_err());
    let s = at(bears, giant).unwrap();
    assert!(
        resolve_top(&s)
            .find_in_graveyard(P1, &SHIVAN_DRAGON)
            .is_some()
    );
    let mut one = s.clone();
    one.object_mut(giant).unwrap().controller = P1;
    let one = resolve_top(&one);
    assert_eq!(one.object(dragon).unwrap().damage, 2);
}

/// Decorated Champion: another Warrior of yours entering, not any creature.
#[test]
fn decorated_champion_grows_with_warriors() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[DECORATED_CHAMPION])
            .hand(P0, &[RUSHBLADE_COMMANDER, GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let it = bf(&s, P0, &DECORATED_CHAMPION);
    let s = resolve_stack(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    assert_eq!(plus(&s, it), 0);
    let s = resolve_stack(&play(&s, P0, &RUSHBLADE_COMMANDER, vec![]));
    assert_eq!(plus(&s, it), 1);
}

/// Generous Patron: a card for each creature you don't control that you put
/// counters on, of any kind; none for your own.
#[test]
fn generous_patron_draws_for_counters_on_other_players_creatures() {
    let start = |mine: &[OracleId], theirs: &[OracleId]| {
        pool_for(
            Scenario::new()
                .hand(P0, &[GENEROUS_PATRON])
                .battlefield(P0, mine)
                .battlefield(P1, theirs)
                .unknown_library(P0, 5),
            P0,
            "{2}{G}",
        )
        .build()
    };
    let s = start(&[SERRA_ANGEL], &[GRIZZLY_BEARS, HILL_GIANT]);
    let targets = |a, b| vec![Target::Object(a), Target::Object(b)];
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = play(&s, P0, &GENEROUS_PATRON, vec![]);
    let two = resolve_stack(&choose_targets(&s, P0, targets(bears, giant)));
    assert_eq!(
        (hand(&two, P0), plus(&two, bears), plus(&two, giant)),
        (2, 1, 1)
    );
    let one = resolve_stack(&choose_targets(&s, P0, targets(bears, angel)));
    assert_eq!((hand(&one, P0), plus(&one, angel)), (1, 1));
}

/// Grothama: an attacking creature's controller may have it fight Grothama;
/// Grothama itself doesn't have the ability.
#[test]
fn grothama_can_be_fought_by_attacking_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GROTHAMA_ALL_DEVOURING])
        .battlefield(P1, &[SHIVAN_DRAGON])
        .build();
    let (wurm, dragon) = (
        bf(&s, P0, &GROTHAMA_ALL_DEVOURING),
        bf(&s, P1, &SHIVAN_DRAGON),
    );
    let s = attack(&to_declare_attackers(&s), P1, &[dragon], P0);
    let s = resolve_top(&s);
    let no = option(&s, P1, 0);
    assert_eq!(no.object(wurm).unwrap().damage, 0);
    let yes = option(&s, P1, 1);
    assert_eq!(yes.object(wurm).unwrap().damage, 5);
    assert!(yes.find_in_graveyard(P1, &SHIVAN_DRAGON).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[GROTHAMA_ALL_DEVOURING])
        .build();
    assert!(attacks(&s, &[&GROTHAMA_ALL_DEVOURING]).stack.is_empty());
}

/// When it leaves, however it does, each player draws for the damage dealt to
/// it this turn by sources they controlled.
#[test]
fn grothama_pays_cards_for_the_damage_it_was_dealt() {
    let s = plenty(
        plenty(
            Scenario::new()
                .battlefield(P0, &[GROTHAMA_ALL_DEVOURING])
                .hand(P0, &[LIGHTNING_BOLT, UNSUMMON, BLAZE])
                .hand(P1, &[SHOCK])
                .unknown_library(P0, 20)
                .unknown_library(P1, 20),
            P0,
        ),
        P1,
    )
    .build();
    let wurm = || vec![Target::Object(bf(&s, P0, &GROTHAMA_ALL_DEVOURING))];
    let s1 = play(&s, P0, &LIGHTNING_BOLT, wurm());
    let s1 = act(&s1, GameAction::pass(P0));
    let s1 = resolve_top(&cast(&s1, P1, &SHOCK, wurm(), Payment::from_pool()));
    let (mine, theirs) = (hand(&s1, P0), hand(&s1, P1));
    // Returned to hand: 3 by P0's Bolt, 2 by P1's Shock.
    let bounced = resolve_stack(&cast(&s1, P0, &UNSUMMON, wurm(), Payment::from_pool()));
    assert_eq!(
        (hand(&bounced, P0), hand(&bounced, P1)),
        (mine - 1 + 1 + 3, theirs + 2)
    );
    // Killed by 10 more: its lethal damage counts too.
    let blaze = s1.find_in_hand(P0, &BLAZE).unwrap();
    let killed = act(
        &s1,
        GameAction::cast(P0, blaze)
            .targets(wurm())
            .x(4)
            .payment(Payment::from_pool())
            .build(),
    );
    let killed = resolve_stack(&killed);
    assert!(
        killed
            .find_in_graveyard(P0, &GROTHAMA_ALL_DEVOURING)
            .is_some()
    );
    assert_eq!(
        (hand(&killed, P0), hand(&killed, P1)),
        (mine - 1 + 7, theirs + 2)
    );
}

/// Jungle Wayfinder: each player may find a basic land.
#[test]
fn jungle_wayfinder_offers_a_basic_land_to_each_player() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[JUNGLE_WAYFINDER])
            .library(P0, &[FOREST, HILL_GIANT])
            .library(P1, &[MOUNTAIN, HILL_GIANT]),
        P0,
        "{2}{G}",
    )
    .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &JUNGLE_WAYFINDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let s = option(&s, P1, 1);
    let mountain = find_in_library(&s, P1, &MOUNTAIN).unwrap();
    let s = choose(&s, P1, vec![mountain]);
    assert_eq!((hand(&s, P0), hand(&s, P1)), (0, 1));
    assert!(s.pending.is_none());
}

/// Pir's Whim: friends each find a land, which enter tapped at the same
/// time; a foe sacrifices an artifact or enchantment of their choice.
#[test]
fn pirs_whim_fetches_for_friends_and_sacrifices_for_foes() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[PIRS_WHIM])
            .library(P0, &[LUXURY_SUITE, HILL_GIANT])
            .library(P1, &[FOREST, HILL_GIANT])
            .battlefield(P0, &[SOL_RING])
            .battlefield(P1, &[SOL_RING, RAGE_REFLECTION, GRIZZLY_BEARS]),
        P0,
        "{3}{G}",
    )
    .build();
    let s = play(&s, P0, &PIRS_WHIM, vec![]);
    let find = |s: &GameState, p, c: &OracleId| {
        let land = find_in_library(s, p, c).unwrap();
        choose(s, p, vec![land])
    };
    let a = find(&option(&option(&s, P0, 0), P0, 1), P0, &LUXURY_SUITE);
    let land = bf(&a, P0, &LUXURY_SUITE);
    assert!(a.object(land).unwrap().tapped);
    let bears = GameAction::ChooseObjects {
        player: P1,
        objects: vec![bf(&a, P1, &GRIZZLY_BEARS)],
    };
    assert!(apply(&a, bears, &ApplyFlags::NONE).is_err());
    let a = choose(&a, P1, vec![bf(&a, P1, &RAGE_REFLECTION)]);
    assert!(a.find_in_graveyard(P1, &RAGE_REFLECTION).is_some());
    assert!(a.find_on_battlefield(P0, &SOL_RING).is_some());

    let b = find(&option(&option(&s, P0, 0), P0, 0), P0, &LUXURY_SUITE);
    assert!(
        b.find_on_battlefield(P0, &LUXURY_SUITE).is_none(),
        "not before both found"
    );
    let b = find(&b, P1, &FOREST);
    for (p, c) in [(P0, &LUXURY_SUITE), (P1, &FOREST)] {
        assert!(b.object(bf(&b, p, c)).unwrap().tapped);
    }
    assert!(b.pending.is_none());
}

/// Charging Binox: a 7/5 with trample.
#[test]
fn charging_binox_tramples() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CHARGING_BINOX])
        .build();
    let s = play(&s, P0, &CHARGING_BINOX, vec![]);
    let binox = bf(&s, P0, &CHARGING_BINOX);
    assert_eq!(pt(&s, binox), (7, 5));
    assert!(s.has_keyword(binox, Keyword::Trample));
}

/// The Crowd Goes Wild: support X, then every creature with a +1/+1 counter,
/// an opponent's too, gains trample.
#[test]
fn the_crowd_goes_wild_supports_x() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THE_CROWD_GOES_WILD])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[CRAW_WURM])
        .counters(P1, &CRAW_WURM, CounterKind::PlusOnePlusOne, 1)
        .build();
    let card = s.find_in_hand(P0, &THE_CROWD_GOES_WILD).unwrap();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let wurm = bf(&s, P1, &CRAW_WURM);
    let with = |targets: &[ObjectId]| {
        let action = GameAction::cast(P0, card)
            .x(1)
            .targets(targets.iter().map(|id| Target::Object(*id)).collect())
            .payment(Payment::from_pool())
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(with(&[bears, giant]).is_err(), "up to X");
    let s = resolve_top(&with(&[bears]).unwrap());
    assert_eq!((plus(&s, bears), plus(&s, giant)), (1, 0));
    let tramples = [bears, giant, wurm].map(|id| s.has_keyword(id, Keyword::Trample));
    assert_eq!(tramples, [true, false, true]);
}

/// Jungle Wayfinder: the land the first player finds is set aside until the
/// other has searched too (rules 101.4, 608.2e); only those who searched
/// shuffle.
#[test]
fn jungle_wayfinder_finds_every_land_at_the_same_time() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[JUNGLE_WAYFINDER])
            .library(P0, &[FOREST, HILL_GIANT])
            .library(P1, &[MOUNTAIN, HILL_GIANT]),
        P0,
        "{2}{G}",
    )
    .build();
    let s = resolve_stack(&play(&s, P0, &JUNGLE_WAYFINDER, vec![]));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let mountain = find_in_library(&s, P1, &MOUNTAIN).unwrap();
    let s = choose(&option(&s, P0, 1), P0, vec![forest]);
    assert_eq!(hand(&s, P0), 0);
    assert!(!s.knows(forest, P1) && !log_names(&s, P1, "Forest"));
    let both = choose(&option(&s, P1, 1), P1, vec![mountain]);
    assert_eq!((hand(&both, P0), hand(&both, P1)), (1, 1));
    let one = option(&s, P1, 0);
    assert_eq!((hand(&one, P0), hand(&one, P1)), (1, 0));
    let shuffles = |s: &GameState| {
        let log = queries::log_text(s);
        log.iter().filter(|l| l.contains("shuffles")).count()
    };
    assert_eq!((shuffles(&both), shuffles(&one)), (2, 1));
}
