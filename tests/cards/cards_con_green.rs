//! Behaviour tests for the green Conflux (CON) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Taps `land` for `mana` into `player`'s pool.
fn tap(s: &GameState, player: PlayerId, land: &OracleId, mana: ManaType) -> GameState {
    let id = bf(s, player, land);
    activate_for_mana(s, player, id, 0, Payment::default(), mana).unwrap()
}

/// Answers a devour choice: sacrifice `these`.
fn devour(s: &GameState, these: &[ObjectId]) -> GameState {
    let Some(Decision::EnterSacrificing { candidates, .. }) = s.pending.clone() else {
        panic!("expected devour's choice, got {:?}", s.pending);
    };
    choose(
        s,
        P0,
        candidates
            .into_iter()
            .filter(|c| these.contains(c))
            .collect(),
    )
}

/// Beacon Behemoth: {1}: target creature with power 5 or greater gains vigilance.
#[test]
fn beacon_behemoth_gives_vigilance_to_big_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEACON_BEHEMOTH, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let behemoth = bf(&s, P0, &BEACON_BEHEMOTH);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, behemoth, "vigilance");
    assert!(
        activate(
            &s,
            P0,
            behemoth,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "power 2"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            behemoth,
            i,
            vec![Target::Object(behemoth)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(behemoth, Keyword::Vigilance));
}

/// Cliffrunner Behemoth: haste with a red permanent, lifelink with a white one.
#[test]
fn cliffrunner_behemoth_checks_your_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[CLIFFRUNNER_BEHEMOTH])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let id = bf(&s, P0, &CLIFFRUNNER_BEHEMOTH);
    assert!(!s.has_keyword(id, Keyword::Haste));
    assert!(!s.has_keyword(id, Keyword::Lifelink));
    let s = Scenario::new()
        .battlefield(P0, &[CLIFFRUNNER_BEHEMOTH, HILL_GIANT])
        .build();
    let id = bf(&s, P0, &CLIFFRUNNER_BEHEMOTH);
    assert!(s.has_keyword(id, Keyword::Haste));
    assert!(!s.has_keyword(id, Keyword::Lifelink));
    let s = Scenario::new()
        .battlefield(P0, &[CLIFFRUNNER_BEHEMOTH, SERRA_ANGEL])
        .build();
    let id = bf(&s, P0, &CLIFFRUNNER_BEHEMOTH);
    assert!(!s.has_keyword(id, Keyword::Haste));
    assert!(s.has_keyword(id, Keyword::Lifelink));
}

/// Cylian Sunsinger: it and each creature with the same name get +3/+3.
#[test]
fn cylian_sunsinger_pumps_every_creature_with_its_name() {
    let s = Scenario::new()
        .battlefield(P0, &[CYLIAN_SUNSINGER, CYLIAN_SUNSINGER, GRIZZLY_BEARS])
        .battlefield(P1, &[CYLIAN_SUNSINGER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let singers: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Cylian Sunsinger")
        .map(|o| o.id)
        .collect();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let mine: Vec<ObjectId> = singers
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().controller == P0)
        .collect();
    let i = ability_index(&s, mine[0], "+3/+3");
    let s = resolve_top(&activate(&s, P0, mine[0], i, vec![], Payment::from_pool()).unwrap());
    for id in singers {
        assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(5)));
    }
    assert_eq!(s.power(bears), Some(2));
}

/// Cylian Sunsinger (ruling; 608.2h): destroyed in response, its ability
/// still pumps each creature with the name it had as it last existed.
#[test]
fn cylian_sunsinger_gone_still_pumps_creatures_with_its_name() {
    let s = Scenario::new()
        .battlefield(P0, &[CYLIAN_SUNSINGER, CYLIAN_SUNSINGER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let singers: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Cylian Sunsinger")
        .map(|o| o.id)
        .collect();
    let i = ability_index(&s, singers[0], "+3/+3");
    let s = activate(&s, P0, singers[0], i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(singers[0])],
        Payment::from_pool(),
    ));
    assert!(s.object(singers[0]).is_none());
    let s = resolve_top(&s);
    assert_eq!(
        (s.power(singers[1]), s.toughness(singers[1])),
        (Some(5), Some(5))
    );
}

/// Ember Weaver: reach; +1/+0 and first strike while you control a red permanent.
#[test]
fn ember_weaver_needs_a_red_permanent() {
    let s = Scenario::new().battlefield(P0, &[EMBER_WEAVER]).build();
    let id = bf(&s, P0, &EMBER_WEAVER);
    assert!(s.has_keyword(id, Keyword::Reach));
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(3)));
    assert!(!s.has_keyword(id, Keyword::FirstStrike));
    let s = Scenario::new()
        .battlefield(P0, &[EMBER_WEAVER, HILL_GIANT])
        .build();
    let id = bf(&s, P0, &EMBER_WEAVER);
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
    assert!(s.has_keyword(id, Keyword::FirstStrike));
}

/// Filigree Fracture: destroy an artifact or enchantment; draw if it was blue
/// or black.
#[test]
fn filigree_fracture_draws_for_blue_or_black_permanents() {
    for (target, owner_draws) in [
        (ETHERIUM_ABOMINATION, true),
        (SOL_RING, false),
        (PACIFISM, false),
    ] {
        let s = Scenario::new()
            .battlefield(P1, &[target.clone(), GRIZZLY_BEARS])
            .hand(P0, &[FILIGREE_FRACTURE])
            .library(P0, &[FOREST; 4])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let victim = bf(&s, P1, &target);
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        assert!(
            try_cast(
                &s,
                P0,
                &FILIGREE_FRACTURE,
                vec![Target::Object(bears)],
                Payment::from_pool()
            )
            .is_err(),
            "a creature that's neither"
        );
        let s = resolve_top(&cast(
            &s,
            P0,
            &FILIGREE_FRACTURE,
            vec![Target::Object(victim)],
            Payment::from_pool(),
        ));
        assert!(s.find_on_battlefield(P1, &target).is_none());
        assert_eq!(s.player(P0).hand.len(), usize::from(owner_draws));
    }
}

/// Gluttonous Slime: flash and devour 1.
#[test]
fn gluttonous_slime_devours_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GLUTTONOUS_SLIME])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLUTTONOUS_SLIME,
        vec![],
        Payment::from_pool(),
    ));
    let s = devour(&s, &[bears]);
    let slime = bf(&s, P0, &GLUTTONOUS_SLIME);
    assert_eq!((s.power(slime), s.toughness(slime)), (Some(3), Some(3)));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());

    // Flash: cast it on the opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[GLUTTONOUS_SLIME])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLUTTONOUS_SLIME,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none(), "nothing else to devour");
    assert!(s.find_on_battlefield(P0, &GLUTTONOUS_SLIME).is_some());
}

/// Matca Rioters: power and toughness equal the basic land types you control.
#[test]
fn matca_rioters_counts_basic_land_types() {
    let s = Scenario::new()
        .battlefield(P0, &[MATCA_RIOTERS, FOREST, FOREST, ISLAND])
        .battlefield(P1, &[SWAMP])
        .build();
    let id = bf(&s, P0, &MATCA_RIOTERS);
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    let s = Scenario::new()
        .battlefield(
            P0,
            &[MATCA_RIOTERS, FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS],
        )
        .build();
    let id = bf(&s, P0, &MATCA_RIOTERS);
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(5)));
}

/// Might of Alara: +1/+1 for each basic land type among lands you control.
#[test]
fn might_of_alara_pumps_by_domain() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST, ISLAND, SWAMP])
        .hand(P0, &[MIGHT_OF_ALARA])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIGHT_OF_ALARA,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
}

/// Nacatl Savage: protection from artifacts (artifact creatures can't block it).
#[test]
fn nacatl_savage_cant_be_blocked_by_artifact_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[NACATL_SAVAGE])
        .battlefield(P1, &[ORNITHOPTER, GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let savage = bf(&s, P0, &NACATL_SAVAGE);
    let thopter = bf(&s, P1, &ORNITHOPTER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[savage], P1);
    let s = to_declare_blockers(&s);
    let block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: savage,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block(thopter).is_err());
    assert!(block(bears).is_ok());
}

/// Noble Hierarch: exalted, and {T}: add {G}, {W} or {U}.
#[test]
fn noble_hierarch_taps_for_three_colors_and_has_exalted() {
    let s = Scenario::new().battlefield(P0, &[NOBLE_HIERARCH]).build();
    let id = bf(&s, P0, &NOBLE_HIERARCH);
    let i = s
        .abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    for colour in [ManaType::Green, ManaType::White, ManaType::Blue] {
        let t = activate_for_mana(&s, P0, id, i, Payment::default(), colour).unwrap();
        assert_eq!(t.player(P0).mana_pool.get(colour), 1);
    }
    assert!(activate_for_mana(&s, P0, id, i, Payment::default(), ManaType::Red).is_err());

    let s = Scenario::new()
        .battlefield(P0, &[NOBLE_HIERARCH, GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&s);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
}

/// Paleoloth: another creature with power 5 or greater entering lets you return
/// a creature card from your graveyard (optional); smaller ones don't.
#[test]
fn paleoloth_recurs_creatures_when_big_ones_enter() {
    for (answer, back) in [(1, true), (0, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[PALEOLOTH])
            .graveyard(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[SIGILED_BEHEMOTH])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SIGILED_BEHEMOTH,
            vec![],
            Payment::from_pool(),
        ));
        let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
        let s = resolve_top(&s);
        let s = option(&s, P0, answer);
        assert_eq!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some(), back);
    }
    // A small creature doesn't trigger it.
    let s = Scenario::new()
        .battlefield(P0, &[PALEOLOTH])
        .graveyard(P0, &[HILL_GIANT])
        .hand(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool()));
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Sacellum Archers: {R}{W}, {T}: 2 damage to target attacking or blocking
/// creature (not a creature that's neither).
#[test]
fn sacellum_archers_shoot_attackers_and_blockers() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SACELLUM_ARCHERS, MOUNTAIN, PLAINS])
        .battlefield(P1, &[HILL_GIANT, LLANOWAR_ELVES])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let archers = bf(&s, P0, &SACELLUM_ARCHERS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[giant], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = tap(&s, P0, &MOUNTAIN, ManaType::Red);
    let s = tap(&s, P0, &PLAINS, ManaType::White);
    let i = ability_index(&s, archers, "2 damage");
    assert!(
        activate(
            &s,
            P0,
            archers,
            i,
            vec![Target::Object(elves)],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking or blocking"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            archers,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

/// Scattershot Archer: {T}: 1 damage to each creature with flying (its own side
/// too, nothing else).
#[test]
fn scattershot_archer_pings_every_flier() {
    let s = Scenario::new()
        .battlefield(P0, &[SCATTERSHOT_ARCHER, SERRA_ANGEL, GRIZZLY_BEARS])
        .battlefield(P1, &[ORNITHOPTER, HILL_GIANT])
        .build();
    let archer = bf(&s, P0, &SCATTERSHOT_ARCHER);
    let i = ability_index(&s, archer, "flying");
    let s = resolve_top(&activate(&s, P0, archer, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.object(bf(&s, P0, &SERRA_ANGEL)).unwrap().damage, 1);
    assert_eq!(s.object(bf(&s, P1, &ORNITHOPTER)).unwrap().damage, 1);
    assert_eq!(s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().damage, 0);
    assert_eq!(s.object(bf(&s, P1, &HILL_GIANT)).unwrap().damage, 0);
}

/// Shard Convergence: a Plains, an Island, a Swamp and a Mountain card, revealed
/// and put into your hand; finding fewer is allowed, two of a type isn't.
#[test]
fn shard_convergence_finds_one_of_each_type() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[SHARD_CONVERGENCE])
            .library(
                P0,
                &[FOREST, PLAINS, PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST],
            )
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = setup();
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHARD_CONVERGENCE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![plains, island, swamp, mountain]);
    for card in [PLAINS, ISLAND, SWAMP, MOUNTAIN] {
        assert!(s.find_in_hand(P0, &card).is_some());
    }
    assert!(s.find_in_hand(P0, &FOREST).is_none());
    assert_eq!(s.player(P0).hand.len(), 4);
    assert_eq!(s.player(P0).library.len(), 3);

    let s = setup();
    let both: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Plains")
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHARD_CONVERGENCE,
        vec![],
        Payment::from_pool(),
    ));
    let bad = apply(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: both,
        },
        &ApplyFlags::NONE,
    );
    assert!(bad.is_err());
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert_eq!(s.player(P0).hand.len(), 1);
}

fn on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn named(s: &GameState, name: &str) -> usize {
    s.permanents().filter(|o| o.card.name == name).count()
}

/// Soul's Majesty: draw cards equal to the power of target creature you
/// control (not an opponent's).
#[test]
fn souls_majesty_draws_for_power() {
    let s = Scenario::new()
        .battlefield(P0, &[CRAW_WURM])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SOULS_MAJESTY])
        .library(P0, &[FOREST; 8])
        .mana(P0, ManaType::Green, 5)
        .build();
    let wurm = on_battlefield(&s, P0, &CRAW_WURM);
    let giant = on_battlefield(&s, P1, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &SOULS_MAJESTY,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = resolve_top(&cast(
        &s,
        P0,
        &SOULS_MAJESTY,
        vec![Target::Object(wurm)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P0).hand.len(), 6);
}

/// Spore Burst: a Saproling for each basic land type among your lands (two
/// Forests count once).
#[test]
fn spore_burst_counts_land_types() {
    let run = |lands: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, lands)
            .hand(P0, &[SPORE_BURST])
            .mana(P0, ManaType::Green, 4)
            .build();
        let t = resolve_top(&cast(&s, P0, &SPORE_BURST, vec![], Payment::from_pool()));
        named(&t, "Saproling Token")
    };
    assert_eq!(run(&[FOREST, FOREST]), 1);
    assert_eq!(run(&[FOREST, ISLAND, MOUNTAIN]), 3);
    assert_eq!(run(&[]), 0);
}

/// Sylvan Bounty: target player gains 8 life; basic landcycling {1}{G}.
#[test]
fn sylvan_bounty_gains_life_and_basic_landcycles() {
    for who in [P0, P1] {
        let s = Scenario::new()
            .hand(P0, &[SYLVAN_BOUNTY])
            .mana(P0, ManaType::Green, 6)
            .build();
        let t = resolve_top(&cast(
            &s,
            P0,
            &SYLVAN_BOUNTY,
            vec![Target::Player(who)],
            Payment::from_pool(),
        ));
        assert_eq!(t.player(who).life, 28);
    }
    let s = Scenario::new()
        .hand(P0, &[SYLVAN_BOUNTY])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let card = s.find_in_hand(P0, &SYLVAN_BOUNTY).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let t = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the search, got {:?}", t.pending);
    };
    let t = choose(&t, P0, candidates);
    assert!(t.find_in_hand(P0, &FOREST).is_some());
}

/// Thornling: {G} haste / trample / indestructible, {1}: +1/-1 or -1/+1.
#[test]
fn thornling_shapeshifts() {
    let s = Scenario::new()
        .battlefield(P0, &[THORNLING])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let t = on_battlefield(&s, P0, &THORNLING);
    let use_ability = |s: &GameState, fragment: &str| {
        let i = ability_index(s, t, fragment);
        resolve_top(&activate(s, P0, t, i, vec![], Payment::from_pool()).unwrap())
    };
    let u = use_ability(&s, "haste");
    assert!(u.has_keyword(t, Keyword::Haste));
    let u = use_ability(&u, "trample");
    assert!(u.has_keyword(t, Keyword::Trample));
    let u = use_ability(&u, "indestructible");
    assert!(u.has_keyword(t, Keyword::Indestructible));
    let v = use_ability(&s, "+1/-1");
    assert_eq!((v.power(t), v.toughness(t)), (Some(5), Some(3)));
    let v = use_ability(&v, "-1/+1");
    assert_eq!((v.power(t), v.toughness(t)), (Some(4), Some(4)));
}

/// Tukatongue Thallid: when it dies, a 1/1 Saproling.
#[test]
fn tukatongue_thallid_leaves_a_saproling() {
    let s = Scenario::new()
        .battlefield(P0, &[TUKATONGUE_THALLID])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let id = on_battlefield(&s, P0, &TUKATONGUE_THALLID);
    let t = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(id)],
        Payment::from_pool(),
    ));
    assert_eq!(named(&t, "Saproling Token"), 1);
}

/// Wild Leotau: at your upkeep sacrifice it unless you pay {G}.
#[test]
fn wild_leotau_needs_green_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[WILD_LEOTAU, FOREST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let turn = s.turn.number;
    let at_upkeep = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
    });
    let t = resolve_top(&at_upkeep);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::PayCost { .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the payment, got {:?}", t.pending);
    };
    let forest = on_battlefield(&t, P0, &FOREST);
    let paid = pay(
        &t,
        P0,
        Some(Payment {
            mana_sources: vec![ManaSource::new(forest, 0, None)],
            ..Payment::default()
        }),
    );
    assert!(paid.find_on_battlefield(P0, &WILD_LEOTAU).is_some());
    let declined = settle(&pay(&t, P0, None));
    assert!(declined.find_on_battlefield(P0, &WILD_LEOTAU).is_none());
}
