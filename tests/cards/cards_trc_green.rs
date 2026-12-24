//! Behaviour tests for the green Star Trek Commander (TRC) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// A 1/1 of these creature types.
fn member(name: &str, types: &[&str]) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{1}", types, 1, 1)
}

// ----- Amanda Grayson, Logic's Link --------------------------------------------

/// "Affinity for Vulcans": {1} less for each Vulcan you control, never the
/// {G}.
#[test]
fn amanda_grayson_costs_less_for_each_vulcan() {
    let castable = |yours: usize, theirs: usize, green: u32| {
        let mut s = Scenario::new()
            .hand(P0, &[AMANDA_GRAYSON_LOGICS_LINK])
            .mana(P0, ManaType::Green, green);
        for _ in 0..yours {
            s = s.permanent(P0, member("Mine", &["Vulcan"]));
        }
        for _ in 0..theirs {
            s = s.permanent(P1, member("Theirs", &["Vulcan"]));
        }
        try_cast(
            &s.build(),
            P0,
            &AMANDA_GRAYSON_LOGICS_LINK,
            vec![],
            Payment::from_pool(),
        )
        .is_ok()
    };
    assert!(castable(2, 1, 2) && !castable(2, 1, 1));
    assert!(castable(0, 2, 4) && !castable(0, 2, 3));
    assert!(castable(5, 0, 1) && !castable(5, 0, 0));
}

/// "Landfall — Whenever a land you control enters, put two +1/+1 counters
/// on target creature you control."
#[test]
fn amanda_grayson_landfall_puts_two_counters_on_your_creature() {
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .battlefield(P0, &[AMANDA_GRAYSON_LOGICS_LINK, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (cub, giant) = (bf(&s, P0, &BEAR_CUB), bf(&s, P1, &HILL_GIANT));
    let s = play_land(&s, P0, &FOREST);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(giant)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(cub)]));
    assert_eq!(pt(&s, cub), (4, 4));
}

// ----- Benjamin Sisko, Besieged --------------------------------------------------

/// "Play with the top card of your library revealed. You may play lands and
/// cast creature spells from the top of your library": for their costs and
/// at the usual times, one land a turn, and nothing else.
#[test]
fn benjamin_sisko_plays_lands_and_creatures_from_the_top() {
    let s = Scenario::new()
        .battlefield(P0, &[BENJAMIN_SISKO_BESIEGED])
        .library(P0, &[FOREST, BEAR_CUB, ISLAND, SHOCK])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let sisko = bf(&s, P0, &BENJAMIN_SISKO_BESIEGED);
    assert_eq!(pt(&s, sisko), (5, 5));
    let top = |s: &GameState| s.player(P0).library[0];
    let land = |s: &GameState| {
        apply(
            s,
            GameAction::play_land(P0, top(s)).build(),
            &ApplyFlags::NONE,
        )
    };
    // Revealed to both players; the next card only once it's on top.
    assert!(s.visible_to(top(&s), P0) && s.visible_to(top(&s), P1));
    assert!(!s.visible_to(s.player(P0).library[1], P0));
    let s = land(&s).unwrap();
    assert!(s.visible_to(top(&s), P1));
    bf(&s, P0, &FOREST);
    // At its cost: not "without paying its mana cost".
    assert!(cast_from(&s, P0, top(&s), vec![], free()).is_err());
    let s = resolve_top(&cast_from(&s, P0, top(&s), vec![], Payment::from_pool()).unwrap());
    bf(&s, P0, &BEAR_CUB);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    // A second land this turn.
    assert!(land(&s).is_err());
}

/// Not other spells, nor cards further down, nor a creature at instant
/// speed.
#[test]
fn benjamin_sisko_only_the_top_card_and_only_creatures() {
    let build = |library: &[OracleId], step| {
        Scenario::new()
            .step(step)
            .battlefield(P0, &[BENJAMIN_SISKO_BESIEGED])
            .library(P0, library)
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let try_it = |s: &GameState, at: usize, targets| {
        cast_from(
            s,
            P0,
            s.player(P0).library[at],
            targets,
            Payment::from_pool(),
        )
    };
    let s = build(&[SHOCK, BEAR_CUB], Step::PrecombatMain);
    assert!(try_it(&s, 0, vec![Target::Player(P1)]).is_err());
    assert!(try_it(&s, 1, vec![]).is_err());
    let s = build(&[BEAR_CUB], Step::BeginningOfCombat);
    assert!(try_it(&s, 0, vec![]).is_err());
}

// ----- Christine Chapel, Combat Medic ----------------------------------------------

/// "When Christine Chapel enters, you gain life equal to the number of
/// differently named lands you control", one event: two counters once
/// (ruling).
#[test]
fn christine_chapel_gains_life_for_differently_named_lands() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CHRISTINE_CHAPEL_COMBAT_MEDIC])
        .battlefield(P0, &[FOREST, FOREST, ISLAND, SWAMP])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &CHRISTINE_CHAPEL_COMBAT_MEDIC,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 23);
    let chapel = bf(&s, P0, &CHRISTINE_CHAPEL_COMBAT_MEDIC);
    assert_eq!(pt(&s, chapel), (4, 4));
}

/// With no lands no life is gained, so nothing triggers.
#[test]
fn christine_chapel_with_no_lands() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CHRISTINE_CHAPEL_COMBAT_MEDIC])
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &CHRISTINE_CHAPEL_COMBAT_MEDIC,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(pt(&s, bf(&s, P0, &CHRISTINE_CHAPEL_COMBAT_MEDIC)), (2, 2));
}

/// Ruling: each creature with lifelink dealing combat damage is a separate
/// life-gaining event.
#[test]
fn christine_chapel_triggers_for_each_lifelinker() {
    let lifelinker = |name: &str| member(name, &["Human"]).with_keywords(&[Keyword::Lifelink]);
    let s = Scenario::new()
        .battlefield(P0, &[CHRISTINE_CHAPEL_COMBAT_MEDIC])
        .permanent(P0, lifelinker("One"))
        .permanent(P0, lifelinker("Two"))
        .build();
    let chapel = bf(&s, P0, &CHRISTINE_CHAPEL_COMBAT_MEDIC);
    let pair: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.id != chapel)
        .map(|o| o.id)
        .collect();
    let s = attack(&to_declare_attackers(&s), P0, &pair, P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!((s.player(P0).life, s.stack.len()), (22, 2));
    assert_eq!(pt(&resolve_stack(&s), chapel), (6, 6));
}

// ----- Gorn Captain ------------------------------------------------------------------

/// Trample: a 2/2 blocker leaves 2 of its 4 damage for the player.
#[test]
fn gorn_captain_tramples() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GORN_CAPTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let (gorn, cub) = (bf(&s, P0, &GORN_CAPTAIN), bf(&s, P1, &BEAR_CUB));
    assert_eq!(pt(&s, gorn), (4, 3));
    let s = to_declare_blockers(&attack(&s, P0, &[gorn], P1));
    let s = advance_until(&block(&s, P1, cub, gorn), |s| {
        s.turn.step == Step::EndOfCombat
    });
    assert_eq!(s.player(P1).life, 18);
}

// ----- Gumato --------------------------------------------------------------------------

/// "{T}: Add {G}{G}{G}", and vigilance: it attacks untapped.
#[test]
fn gumato_adds_three_green_and_has_vigilance() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GUMATO])
        .build();
    let gumato = bf(&s, P0, &GUMATO);
    assert_eq!(pt(&s, gumato), (4, 5));
    let s = attack(&s, P0, &[gumato], P1);
    assert!(!s.object(gumato).unwrap().tapped);
    let i = s
        .abilities_of(gumato)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate(&s, P0, gumato, i, vec![], Payment::default()).unwrap();
    assert!(s.object(gumato).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 3);
}

// ----- Janice Rand, Essential Aide --------------------------------------------------------

/// Nothing is a commander here (rule 903.3): her own entering and attacking,
/// a legendary creature, trigger nothing.
#[test]
fn janice_rand_sees_no_commander() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[JANICE_RAND_ESSENTIAL_AIDE])
        .battlefield(P0, &[JANICE_RAND_ESSENTIAL_AIDE])
        .library(P0, &[FOREST])
        .build();
    let janice = bf(&s, P0, &JANICE_RAND_ESSENTIAL_AIDE);
    assert_eq!(pt(&s, janice), (3, 3));
    let s = resolve_top(&cast(
        &s,
        P0,
        &JANICE_RAND_ESSENTIAL_AIDE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    let s = choose(&s, P0, vec![janice]);
    let s = attack(&to_declare_attackers(&s), P0, &[janice], P1);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Lieutenant Hikaru Sulu ----------------------------------------------------------------

/// "Whenever Lieutenant Sulu becomes tapped, he explores": a land goes to
/// hand; otherwise a +1/+1 counter, and the card stays or goes to the
/// graveyard.
#[test]
fn lieutenant_sulu_explores_when_he_attacks() {
    let attack_with = |top: &OracleId| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[LIEUTENANT_HIKARU_SULU])
            .library(P0, std::slice::from_ref(top))
            .build();
        let sulu = bf(&s, P0, &LIEUTENANT_HIKARU_SULU);
        (resolve_top(&attack(&s, P0, &[sulu], P1)), sulu)
    };
    let (s, sulu) = attack_with(&FOREST);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(plus_counters(&s, sulu), 0);

    let (s, sulu) = attack_with(&SHOCK);
    assert!(s.pending.is_some());
    assert_eq!(plus_counters(&s, sulu), 1);
    let kept = choose(&s, P0, vec![]);
    assert!(find_in_library(&kept, P0, &SHOCK).is_some());
    let top = find_in_library(&s, P0, &SHOCK).unwrap();
    let binned = choose(&s, P0, vec![top]);
    assert!(binned.find_in_graveyard(P0, &SHOCK).is_some());
}

/// However he becomes tapped. Ruling: with no card to reveal he gets the
/// counter.
#[test]
fn lieutenant_sulu_explores_when_tapped_by_a_spell() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LIEUTENANT_HIKARU_SULU])
        .hand(P0, &[FROST_BREATH])
        .build();
    let sulu = bf(&s, P0, &LIEUTENANT_HIKARU_SULU);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &FROST_BREATH,
        vec![obj(sulu)],
        Payment::from_pool(),
    ));
    assert!(s.object(sulu).unwrap().tapped);
    assert_eq!(plus_counters(&s, sulu), 1);
}

/// "{2}{U}: Target creature can't be blocked this turn."
#[test]
fn lieutenant_sulu_makes_a_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[LIEUTENANT_HIKARU_SULU, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let (cub, giant) = (bf(&s, P0, &BEAR_CUB), bf(&s, P1, &HILL_GIANT));
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &LIEUTENANT_HIKARU_SULU,
            "can't be blocked",
            vec![obj(cub)],
        )
        .unwrap(),
    );
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[cub], P1));
    assert!(try_declare_blocks(&s, P1, &[(giant, cub)]).is_err());
}

/// Its rulings: he explores though he has left the battlefield, and gets the
/// counter when no card is revealed.
#[test]
fn lieutenant_sulu_explores_gone_or_with_no_library() {
    let s = plenty(Scenario::new(), P0)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LIEUTENANT_HIKARU_SULU, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST])
        .build();
    let sulu = bf(&s, P0, &LIEUTENANT_HIKARU_SULU);
    let s = attack(&s, P0, &[sulu], P1);
    let bolt = Payment::tap(&[bf(&s, P0, &MOUNTAIN)]);
    let s = resolve_stack(&cast(&s, P0, &LIGHTNING_BOLT, vec![obj(sulu)], bolt));
    assert!(s.object(sulu).is_none() && s.find_in_hand(P0, &FOREST).is_some());

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LIEUTENANT_HIKARU_SULU])
        .build();
    let sulu = bf(&s, P0, &LIEUTENANT_HIKARU_SULU);
    let s = resolve_stack(&attack(&s, P0, &[sulu], P1));
    assert_eq!(plus_counters(&s, sulu), 1);
}

// ----- Talarian Hook Spider ----------------------------------------------------------------------

/// Reach: it blocks a creature with flying.
#[test]
fn talarian_hook_spider_blocks_a_flier() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WIND_DRAKE])
        .battlefield(P1, &[TALARIAN_HOOK_SPIDER, BEAR_CUB])
        .build();
    let drake = bf(&s, P0, &WIND_DRAKE);
    let spider = bf(&s, P1, &TALARIAN_HOOK_SPIDER);
    assert_eq!(pt(&s, spider), (2, 2));
    let s = to_declare_blockers(&attack(&s, P0, &[drake], P1));
    assert!(try_declare_blocks(&s, P1, &[(spider, drake)]).is_ok());
    assert!(try_declare_blocks(&s, P1, &[(bf(&s, P1, &BEAR_CUB), drake)]).is_err());
}

// ----- Tenacious Tosk ------------------------------------------------------------------------------

/// "This creature can't be blocked by more than one creature. Whenever this
/// creature deals combat damage to a player, put a +1/+1 counter on it."
#[test]
fn tenacious_tosk_has_one_blocker_at_most_and_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[TENACIOUS_TOSK])
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
        .build();
    let tosk = bf(&s, P0, &TENACIOUS_TOSK);
    let (cub, giant) = (bf(&s, P1, &BEAR_CUB), bf(&s, P1, &HILL_GIANT));
    let blocks = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[tosk], P1));
    assert!(try_declare_blocks(&blocks, P1, &[(cub, tosk), (giant, tosk)]).is_err());
    let blocked = try_declare_blocks(&blocks, P1, &[(cub, tosk)]).unwrap();
    let blocked = advance_until(&blocked, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(plus_counters(&blocked, tosk), 0);
    let s = resolve_top(&hit_unblocked(&s, tosk));
    assert_eq!((s.player(P1).life, pt(&s, tosk)), (16, (5, 5)));
}
