//! Behaviour tests for The Lost Caverns of Ixalan Commander (LCC) black
//! cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn creature(name: &str, types: &[&str], power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{1}",
        types,
        power,
        toughness,
    )
}

fn count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn on_bf(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("no {name}"))
}

/// Altar of the Wretched: "you may sacrifice a nontoken creature. If you
/// do, draw X cards, then mill X cards, where X is that creature's power."
#[test]
fn altar_of_the_wretched_turns_a_creature_into_cards() {
    let s = Scenario::new()
        .hand(P0, &[ALTAR_OF_THE_WRETCHED_WRETCHED_BONEMASS])
        .permanent(P0, creature("Ogre", &["Ogre"], 3, 3))
        .permanent(P0, creature("Rat", &["Rat"], 1, 1))
        .permanent(
            P0,
            CardDefinition::creature_token("Spirit", &[], &["Spirit"], 5, 5),
        )
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Black, 3)
        .build();
    let asked = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &ALTAR_OF_THE_WRETCHED_WRETCHED_BONEMASS,
        vec![],
        Payment::from_pool(),
    )));
    let (ogre, spirit) = (on_bf(&asked, P0, "Ogre"), on_bf(&asked, P0, "Spirit Token"));
    assert!(
        apply(
            &asked,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![spirit]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a token can't be sacrificed for it"
    );
    let s = choose(&asked, P0, vec![ogre]);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).library.len(), 4);
    assert_eq!(s.player(P0).graveyard.len(), 4, "the Ogre and three milled");

    let s = choose(&asked, P0, vec![]);
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P0).library.len(), 10);
    assert_eq!(count(&s, P0, "Ogre"), 1);
}

/// "{2}{B}: Return this card from your graveyard to your hand."
#[test]
fn altar_of_the_wretched_returns_to_hand() {
    let s = Scenario::new()
        .graveyard(P0, &[ALTAR_OF_THE_WRETCHED_WRETCHED_BONEMASS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = activate_from_graveyard(
        &s,
        P0,
        &ALTAR_OF_THE_WRETCHED_WRETCHED_BONEMASS,
        "Return this card",
        Payment::from_pool(),
    );
    assert!(
        s.find_in_hand(P0, &ALTAR_OF_THE_WRETCHED_WRETCHED_BONEMASS)
            .is_some()
    );
}

/// Wretched Bonemass has the total power, the listed keywords and the
/// protection of the exiled cards used to craft it; a token used to craft
/// it isn't a card, so it counts for nothing.
#[test]
fn wretched_bonemass_is_made_of_its_materials() {
    let s = Scenario::new()
        .battlefield(P0, &[ALTAR_OF_THE_WRETCHED_WRETCHED_BONEMASS, SERRA_ANGEL])
        .permanent(
            P0,
            CardDefinition::creature_token("Spirit", &[], &["Spirit"], 5, 5)
                .with_keywords(&[Keyword::Menace]),
        )
        .graveyard(P0, &[WHITE_KNIGHT, GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Black, 4)
        .build();
    let altar = bf(&s, P0, &ALTAR_OF_THE_WRETCHED_WRETCHED_BONEMASS);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let spirit = on_bf(&s, P0, "Spirit Token");
    let knight = s.find_in_graveyard(P0, &WHITE_KNIGHT).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(try_craft(&s, P0, altar, &[]).is_err(), "one or more");
    assert!(try_craft(&s, P0, altar, &[shock]).is_err(), "creatures");
    let s = craft(&s, P0, altar, &[angel, spirit, knight]);
    let bonemass = on_bf(&s, P0, "Wretched Bonemass");
    assert_eq!(pt(&s, bonemass), (6, 6));
    for keyword in [Keyword::Flying, Keyword::Vigilance, Keyword::FirstStrike] {
        assert!(s.has_keyword(bonemass, keyword), "{keyword:?}");
    }
    for keyword in [Keyword::Menace, Keyword::Trample, Keyword::Hexproof] {
        assert!(!s.has_keyword(bonemass, keyword), "{keyword:?}");
    }
    // Protection from black, White Knight's.
    let s = Scenario::new()
        .hand(P0, &[MURDER, SHOCK])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .add_to(&s);
    let target = || vec![Target::Object(bonemass)];
    assert!(try_cast(&s, P0, &MURDER, target(), Payment::from_pool()).is_err());
    assert!(try_cast(&s, P0, &SHOCK, target(), Payment::from_pool()).is_ok());
}

/// A card used to craft it whose power is a characteristic-defining ability
/// keeps it in exile: Beanstalk Giant counts its owner's lands.
#[test]
fn wretched_bonemass_reads_a_defined_power() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[ALTAR_OF_THE_WRETCHED_WRETCHED_BONEMASS, FOREST, FOREST],
        )
        .graveyard(P0, &[BEANSTALK_GIANT_FERTILE_FOOTSTEPS])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let altar = bf(&s, P0, &ALTAR_OF_THE_WRETCHED_WRETCHED_BONEMASS);
    let giant = s
        .find_in_graveyard(P0, &BEANSTALK_GIANT_FERTILE_FOOTSTEPS)
        .unwrap();
    let s = craft(&s, P0, altar, &[giant]);
    let bonemass = on_bf(&s, P0, "Wretched Bonemass");
    assert_eq!(pt(&s, bonemass), (2, 2));
    let s = play_land(&s, P0, &FOREST);
    assert_eq!(pt(&s, bonemass), (3, 3));
}

/// Dusk Legion Sergeant: "Each nontoken Vampire creature you control gains
/// persist until end of turn."
#[test]
fn dusk_legion_sergeant_gives_vampires_persist() {
    let s = Scenario::new()
        .battlefield(P0, &[DUSK_LEGION_SERGEANT, GRIZZLY_BEARS])
        .permanent(P0, creature("Count", &["Vampire"], 2, 2))
        .permanent(
            P0,
            CardDefinition::creature_token("Vampire", &[], &["Vampire"], 2, 2),
        )
        .permanent(P1, creature("Rival", &["Vampire"], 2, 2))
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Black, 2)
        .build();
    let sergeant = bf(&s, P0, &DUSK_LEGION_SERGEANT);
    let i = ability_index(&s, sergeant, "gains persist");
    let s = resolve_top(&activate(&s, P0, sergeant, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &DUSK_LEGION_SERGEANT).is_some());
    let persists = |id: ObjectId| s.abilities_of(id).iter().any(|a| *a == Ability::persist());
    assert!(persists(on_bf(&s, P0, "Count")));
    assert!(!persists(on_bf(&s, P0, "Vampire Token")), "a token");
    assert!(!persists(on_bf(&s, P1, "Rival")));
    assert!(!persists(bf(&s, P0, &GRIZZLY_BEARS)));

    let shock = |s: &GameState| {
        let count = on_bf(s, P0, "Count");
        let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(s);
        resolve_top(&cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(count)],
            Payment::from_pool(),
        ))
    };
    // The persist trigger returns it with a -1/-1 counter, a new object
    // without persist.
    let s = resolve_top(&shock(&s));
    assert_eq!(pt(&s, on_bf(&s, P0, "Count")), (1, 1));
    let s = shock(&s);
    assert!(s.stack.is_empty());
    assert_eq!(count(&s, P0, "Count"), 0);
}

/// Master of Dark Rites: "{T}, Sacrifice another creature: Add {B}{B}{B}.
/// Spend this mana only to cast Vampire, Cleric, and/or Demon spells."
#[test]
fn master_of_dark_rites_pays_for_vampires() {
    let s = Scenario::new()
        .battlefield(P0, &[MASTER_OF_DARK_RITES, GRIZZLY_BEARS])
        .hand(P0, &[VAMPIRE_INTERLOPER, WALKING_CORPSE])
        .build();
    let master = bf(&s, P0, &MASTER_OF_DARK_RITES);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(
        activate(&s, P0, master, 0, vec![], sacrificing(master)).is_err(),
        "another creature"
    );
    let s = activate(&s, P0, master, 0, vec![], sacrificing(bears)).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 3);
    assert!(try_cast(&s, P0, &WALKING_CORPSE, vec![], Payment::from_pool()).is_err());
    let s = cast(&s, P0, &VAMPIRE_INTERLOPER, vec![], Payment::from_pool());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);
}

/// Promise of Aclazotz: "At the beginning of your end step, you may
/// sacrifice a non-Demon creature. If you do, populate."
#[test]
fn promise_of_aclazotz_sacrifices_to_populate() {
    let s = Scenario::new()
        .battlefield(P0, &[PROMISE_OF_ACLAZOTZ_FOUL_REBIRTH, GRIZZLY_BEARS])
        .permanent(P0, creature("Fiend", &["Demon"], 5, 5))
        .permanent(
            P0,
            CardDefinition::creature_token("Spirit", &[], &["Spirit"], 1, 1),
        )
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let (bears, fiend, spirit) = (
        bf(&s, P0, &GRIZZLY_BEARS),
        on_bf(&s, P0, "Fiend"),
        on_bf(&s, P0, "Spirit Token"),
    );
    let sacrifice = |id| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![id],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(sacrifice(fiend).is_err(), "non-Demon");
    let populated = sacrifice(bears).unwrap();
    assert_eq!(count(&populated, P0, "Spirit Token"), 2);
    // The only token is gone by the time you populate.
    let gone = sacrifice(spirit).unwrap();
    assert_eq!(count(&gone, P0, "Spirit Token"), 0);
    let declined = choose(&s, P0, vec![]);
    assert_eq!(count(&declined, P0, "Spirit Token"), 1);
    assert_eq!(count(&declined, P0, "Grizzly Bears"), 1);
}

/// Foul Rebirth: "Sacrifice a non-Demon creature. If you do, create a 4/3
/// ... Vampire Demon creature token with flying." Then the enchantment can
/// be cast from exile.
#[test]
fn foul_rebirth_trades_a_creature_for_a_vampire_demon() {
    let build = |bears: bool| {
        let s = Scenario::new()
            .permanent(P0, creature("Fiend", &["Demon"], 5, 5))
            .hand(P0, &[PROMISE_OF_ACLAZOTZ_FOUL_REBIRTH])
            .mana(P0, ManaType::Black, 5);
        let s = if bears {
            s.battlefield(P0, &[GRIZZLY_BEARS])
        } else {
            s
        }
        .build();
        let card = s
            .find_in_hand(P0, &PROMISE_OF_ACLAZOTZ_FOUL_REBIRTH)
            .unwrap();
        resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap())
    };
    let s = build(false);
    assert_eq!(
        count(&s, P0, "Vampire Demon Token"),
        0,
        "no creature to sacrifice"
    );
    assert_eq!(count(&s, P0, "Fiend"), 1);

    let s = build(true);
    assert_eq!(count(&s, P0, "Grizzly Bears"), 0);
    let demon = on_bf(&s, P0, "Vampire Demon Token");
    assert_eq!(pt(&s, demon), (4, 3));
    assert!(s.has_keyword(demon, Keyword::Flying));
    let card = exiled(&s, &PROMISE_OF_ACLAZOTZ_FOUL_REBIRTH);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count(&s, P0, "Promise of Aclazotz"), 1);
}

/// Skeleton Crew: other Skeletons and Pirates get +1/+1 (once each), and
/// creature cards leaving your graveyard together make one Skeleton Pirate.
#[test]
fn skeleton_crew_leads_and_recruits() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SKELETON_CREW,
                GRIZZLY_BEARS,
                ALTAR_OF_THE_WRETCHED_WRETCHED_BONEMASS,
            ],
        )
        .permanent(P0, creature("Deckhand", &["Skeleton", "Pirate"], 1, 1))
        .permanent(P1, creature("Corsair", &["Pirate"], 1, 1))
        .graveyard(P0, &[HILL_GIANT, SERRA_ANGEL, SHOCK])
        .mana(P0, ManaType::Black, 4)
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &SKELETON_CREW)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(pt(&s, on_bf(&s, P0, "Deckhand")), (2, 2));
    assert_eq!(pt(&s, on_bf(&s, P1, "Corsair")), (1, 1));

    // Two creature cards exiled as one event.
    let altar = bf(&s, P0, &ALTAR_OF_THE_WRETCHED_WRETCHED_BONEMASS);
    let materials = [HILL_GIANT, SERRA_ANGEL].map(|c| s.find_in_graveyard(P0, &c).unwrap());
    let s = try_craft(&s, P0, altar, &materials).unwrap();
    let s = resolve_top(&s);
    assert_eq!(count(&s, P0, "Skeleton Pirate Token"), 1);
    assert_eq!(pt(&s, on_bf(&s, P0, "Skeleton Pirate Token")), (3, 3));
    assert_eq!(s.stack.len(), 1, "only the craft ability is left");
}

/// "{5}{B}: Return this card from your graveyard to the battlefield
/// tapped": its own return doesn't trigger it, but triggers another one.
#[test]
fn skeleton_crew_returns_tapped() {
    let build = |crews: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, crews)
            .graveyard(P0, &[SKELETON_CREW])
            .mana(P0, ManaType::Black, 6)
            .build();
        activate_from_graveyard(
            &s,
            P0,
            &SKELETON_CREW,
            "Return this card",
            Payment::from_pool(),
        )
    };
    let s = build(&[]);
    assert!(s.object(bf(&s, P0, &SKELETON_CREW)).unwrap().tapped);
    assert!(s.stack.is_empty());

    let s = build(&[SKELETON_CREW]);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(count(&resolve_top(&s), P0, "Skeleton Pirate Token"), 1);
}

/// The Grim Captain's Locker: "Until end of turn, each creature card in
/// your graveyard gains 'Escape—{3}{B}, Exile four other cards from your
/// graveyard.'"
#[test]
fn the_grim_captains_locker_grants_escape() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_GRIM_CAPTAINS_LOCKER])
        .graveyard(P0, &[GRIZZLY_BEARS, SHOCK, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Red, 4)
        .build();
    let escape = |s: &GameState, card: &OracleId, n: usize| {
        let id = s.find_in_graveyard(P0, card).unwrap();
        let others: Vec<ObjectId> = s
            .player(P0)
            .graveyard
            .iter()
            .copied()
            .filter(|o| *o != id)
            .take(n)
            .collect();
        let targets = if *card == SHOCK {
            vec![Target::Player(P1)]
        } else {
            vec![]
        };
        cast_from(
            s,
            P0,
            id,
            targets,
            Payment {
                alternative: Some(AlternativeCost::Escape),
                additional: others.into_iter().map(AdditionalCost::Exile).collect(),
                ..Payment::from_pool()
            },
        )
    };
    assert!(escape(&s, &GRIZZLY_BEARS, 4).is_err(), "no escape yet");
    let locker = bf(&s, P0, &THE_GRIM_CAPTAINS_LOCKER);
    let i = ability_index(&s, locker, "Escape");
    let s = resolve_top(&activate(&s, P0, locker, i, vec![], Payment::default()).unwrap());
    assert!(escape(&s, &SHOCK, 4).is_err(), "not a creature card");
    assert!(escape(&s, &GRIZZLY_BEARS, 3).is_err(), "four others");
    let escaped = resolve_top(&escape(&s, &GRIZZLY_BEARS, 4).unwrap());
    assert_eq!(count(&escaped, P0, "Grizzly Bears"), 1);
    assert_eq!(escaped.player(P0).graveyard.len(), 1);
    assert_eq!(
        escaped.player(P0).mana_pool.total(),
        4,
        "{{3}}{{B}}, not its mana cost"
    );

    // A creature card put there later doesn't have it (611.2c).
    let later = Scenario::new().graveyard(P0, &[HILL_GIANT]).add_to(&s);
    assert!(escape(&later, &HILL_GIANT, 4).is_err());

    // Until end of turn.
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let has = |s: &GameState| {
        s.abilities_of(bears)
            .iter()
            .any(|a| matches!(a, Ability::Escape { .. }))
    };
    assert!(has(&s));
    let later = Scenario::new().unknown_library(P1, 3).add_to(&s);
    let later = advance_until(&later, |s| {
        s.turn.active_player == P1 && s.priority.is_some()
    });
    assert!(!has(&later));
}

/// "{T}: Surveil 1."
#[test]
fn the_grim_captains_locker_surveils() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_GRIM_CAPTAINS_LOCKER])
        .library(P0, &[SHOCK, FOREST])
        .build();
    let locker = bf(&s, P0, &THE_GRIM_CAPTAINS_LOCKER);
    let i = ability_index(&s, locker, "Surveil");
    let s = resolve_top(&activate(&s, P0, locker, i, vec![], Payment::default()).unwrap());
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
}

/// Rule 702.11d: "hexproof from [quality]" is a hexproof ability, so
/// Wretched Bonemass gains that one, not hexproof.
#[test]
fn wretched_bonemass_gains_hexproof_from_a_quality() {
    let s = Scenario::new()
        .battlefield(P0, &[ALTAR_OF_THE_WRETCHED_WRETCHED_BONEMASS])
        .graveyard(P0, &[KNIGHT_OF_GRACE])
        .mana(P0, ManaType::Black, 4)
        .hand(P1, &[MURDER, SHOCK])
        .mana(P1, ManaType::Black, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let altar = bf(&s, P0, &ALTAR_OF_THE_WRETCHED_WRETCHED_BONEMASS);
    let knight = s.find_in_graveyard(P0, &KNIGHT_OF_GRACE).unwrap();
    let s = act(&craft(&s, P0, altar, &[knight]), GameAction::pass(P0));
    let target = || vec![Target::Object(on_bf(&s, P0, "Wretched Bonemass"))];
    assert!(try_cast(&s, P1, &SHOCK, target(), Payment::from_pool()).is_ok());
    assert!(
        try_cast(&s, P1, &MURDER, target(), Payment::from_pool()).is_err(),
        "hexproof from black"
    );
}

// ----- Francisco, Fowl Marauder ---------------------------------------------------------------

/// "Whenever one or more Pirates you control deal damage to a player,
/// Francisco explores": once for several at the same time, combat damage or
/// not, only for Pirates and only of yours.
#[test]
fn francisco_explores_when_pirates_connect() {
    let pinger = |name: &str, types: &[&str]| {
        creature(name, types, 1, 1).with_ability(
            Ability::activated(vec![], vec![TargetSpec::any_target()], Effect::damage(1, 0))
                .with_text("{0}: deal 1 damage"),
        )
    };
    let s = Scenario::new()
        .turn(3)
        .battlefield(P0, &[FRANCISCO_FOWL_MARAUDER])
        .permanent(P0, pinger("Corsair", &["Human", "Pirate"]))
        .permanent(P0, pinger("Archer", &["Human"]))
        .permanent(P1, pinger("Rival", &["Human", "Pirate"]))
        .library(P0, &[BEAR_CUB, FOREST, SHOCK])
        .build();
    let francisco = bf(&s, P0, &FRANCISCO_FOWL_MARAUDER);
    let shoot = |s: &GameState, by: PlayerId, name: &str, at: Target| {
        let source = on_bf(s, by, name);
        let i = ability_index(s, source, "deal 1 damage");
        resolve_top(&activate(s, by, source, i, vec![at], Payment::default()).unwrap())
    };
    let one = |s: &GameState| s.stack.len();
    let rival = Target::Object(on_bf(&s, P1, "Rival"));
    assert_eq!(one(&shoot(&s, P0, "Corsair", rival)), 0, "a creature");
    assert_eq!(one(&shoot(&s, P0, "Archer", Target::Player(P1))), 0);
    let theirs = act(&s, GameAction::pass(P0));
    assert_eq!(one(&shoot(&theirs, P1, "Rival", Target::Player(P0))), 0);

    // Noncombat damage; a nonland card: a counter, and it may be put into
    // the graveyard.
    let shot = shoot(&s, P0, "Corsair", Target::Player(P1));
    assert_eq!(one(&shot), 1);
    let shot = resolve_top(&shot);
    assert_eq!(pt(&shot, francisco), (1, 2));
    let cub = find_in_library(&shot, P0, &BEAR_CUB).unwrap();
    let shot = choose(&shot, P0, vec![cub]);
    assert!(shot.find_in_graveyard(P0, &BEAR_CUB).is_some());
    // Then a land: into the hand.
    let shot = resolve_top(&shoot(&shot, P0, "Corsair", Target::Player(P1)));
    assert!(shot.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(pt(&shot, francisco), (1, 2));

    // Two Pirates in combat (Francisco is one): one trigger.
    let s = Scenario::new()
        .counters(P0, &FRANCISCO_FOWL_MARAUDER, CounterKind::PlusOnePlusOne, 1)
        .turn(3)
        .battlefield(P0, &[FRANCISCO_FOWL_MARAUDER])
        .permanent(P0, pinger("Corsair", &["Human", "Pirate"]))
        .library(P0, &[FOREST])
        .build();
    let both = [
        bf(&s, P0, &FRANCISCO_FOWL_MARAUDER),
        on_bf(&s, P0, "Corsair"),
    ];
    let s = attack(&to_declare_attackers(&s), P0, &both, P1);
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    assert_eq!((s.player(P1).life, one(&s)), (18, 1));
}

/// "Francisco can't block."
#[test]
fn francisco_cant_block() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[FRANCISCO_FOWL_MARAUDER, BEAR_CUB])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    let with = |card: &OracleId| try_declare_blocks(&s, P1, &[(bf(&s, P1, card), bears)]);
    assert!(with(&FRANCISCO_FOWL_MARAUDER).is_err());
    assert!(with(&BEAR_CUB).is_ok());
}

/// Rule 603.10a: what left the graveyard was a creature card, though the
/// God it became isn't a creature (devotion to white 0 to 4).
#[test]
fn skeleton_crew_sees_the_card_as_it_was_in_the_graveyard() {
    let raise = CardDefinition::sorcery(OracleId::new("test-raise"), "Raise", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::put_onto_battlefield(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[SKELETON_CREW])
        .graveyard(P0, &[HELIOD_GOD_OF_THE_SUN])
        .card_in_hand(P0, raise)
        .build();
    let heliod = s.find_in_graveyard(P0, &HELIOD_GOD_OF_THE_SUN).unwrap();
    let raise = s.player(P0).hand[0];
    let target = vec![Target::Object(heliod)];
    let s = resolve_top(&cast_from(&s, P0, raise, target, Payment::default()).unwrap());
    assert!(!s.is_creature(bf(&s, P0, &HELIOD_GOD_OF_THE_SUN)));
    assert_eq!(s.stack.len(), 1);
}

/// A creature with negative power: X is 0 (rule 107.1b).
#[test]
fn altar_of_the_wretched_negative_power_draws_nothing() {
    let s = Scenario::new()
        .hand(P0, &[ALTAR_OF_THE_WRETCHED_WRETCHED_BONEMASS])
        .permanent(P0, creature("Runt", &["Rat"], -1, 1))
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Black, 3)
        .build();
    let altar = &ALTAR_OF_THE_WRETCHED_WRETCHED_BONEMASS;
    let s = resolve_top(&cast(&s, P0, altar, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![on_bf(&s, P0, "Runt")]);
    assert_eq!(s.player(P0).library.len(), 4);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}
