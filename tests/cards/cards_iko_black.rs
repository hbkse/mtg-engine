//! Behaviour tests for the black Ikoria: Lair of Behemoths (IKO) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn ib_settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn ib_count(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn ib_cycle(s: &GameState, card: &OracleId) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    let i = ability_index(s, id, "cycling");
    let s = activate(s, P0, id, i, vec![], Payment::from_pool()).unwrap();
    ib_settle(&s)
}

/// Bastion of Remembrance: a Human Soldier on entering; creature deaths drain.
#[test]
fn ib_bastion_of_remembrance_drains_when_your_creatures_die() {
    let s = Scenario::new()
        .hand(P0, &[BASTION_OF_REMEMBRANCE, SHOCK])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = ib_settle(&cast(
        &s,
        P0,
        &BASTION_OF_REMEMBRANCE,
        vec![],
        Payment::from_pool(),
    ));
    let soldier = s
        .find_on_battlefield_named(P0, "Human Soldier Token")
        .unwrap();
    let s = ib_settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(soldier)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn ib_bastion_of_remembrance_ignores_opposing_deaths() {
    let s = Scenario::new()
        .battlefield(P0, &[BASTION_OF_REMEMBRANCE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = ib_settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 20);
}

/// Blitz Leech: flash; -2/-2 and all counters removed from an opposing creature.
#[test]
fn ib_blitz_leech_shrinks_and_strips_counters() {
    let s = Scenario::new()
        .battlefield(P1, &[AKOUM_WARRIOR_AKOUM_TEETH])
        .counters(
            P1,
            &AKOUM_WARRIOR_AKOUM_TEETH,
            CounterKind::PlusOnePlusOne,
            2,
        )
        .hand(P0, &[BLITZ_LEECH])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let w = s
        .find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    assert_eq!(s.power(w), Some(6));
    let s = resolve_top(&cast(&s, P0, &BLITZ_LEECH, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(w)]);
    let s = ib_settle(&s);
    // The counters are gone (4/5) and it has -2/-2 until end of turn.
    assert_eq!((s.power(w), s.toughness(w)), (Some(2), Some(3)));
}

/// Blood Curdle: destroy a creature; a menace counter on a creature you control.
#[test]
fn ib_blood_curdle_destroys_and_gives_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[AKOUM_WARRIOR_AKOUM_TEETH])
        .hand(P0, &[BLOOD_CURDLE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let w = s
        .find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLOOD_CURDLE,
        vec![Target::Object(w)],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![bears])
    } else {
        s
    };
    assert!(
        s.find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
            .is_none()
    );
    assert!(s.has_keyword(bears, Keyword::Menace));
}

/// Bushmeat Poacher: sacrifice another creature for life equal to its toughness, and a card.
#[test]
fn ib_bushmeat_poacher_gains_life_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[BUSHMEAT_POACHER, AKOUM_WARRIOR_AKOUM_TEETH])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let p = s.find_on_battlefield(P0, &BUSHMEAT_POACHER).unwrap();
    let w = s
        .find_on_battlefield(P0, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    let i = ability_index(&s, p, "Sacrifice another creature");
    let own = Payment {
        additional: vec![AdditionalCost::Sacrifice(p)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, p, i, vec![], own).is_err(),
        "another creature"
    );
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(w)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, p, i, vec![], pay).unwrap());
    assert_eq!(s.player(P0).life, 25);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Call of the Death-Dweller: up to two cheap creature cards back, with deathtouch and menace counters.
#[test]
fn ib_call_of_the_death_dweller_returns_two_and_adds_counters() {
    let s = Scenario::new()
        .graveyard(
            P0,
            &[GRIZZLY_BEARS, CHECKPOINT_OFFICER, AKOUM_WARRIOR_AKOUM_TEETH],
        )
        .hand(P0, &[CALL_OF_THE_DEATH_DWELLER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let officer = s.find_in_graveyard(P0, &CHECKPOINT_OFFICER).unwrap();
    let warrior = s.find_in_graveyard(P0, &AKOUM_WARRIOR_AKOUM_TEETH).unwrap();
    // 2 + 2 is too much; mana value 6 alone is too.
    assert!(
        try_cast(
            &s,
            P0,
            &CALL_OF_THE_DEATH_DWELLER,
            vec![Target::Object(bears), Target::Object(officer)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &CALL_OF_THE_DEATH_DWELLER,
            vec![Target::Object(warrior)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CALL_OF_THE_DEATH_DWELLER,
        vec![Target::Object(officer)],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose(
            &s,
            P0,
            vec![s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap()],
        )
    } else {
        s
    };
    let s = if s.pending.is_some() {
        choose(
            &s,
            P0,
            vec![s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap()],
        )
    } else {
        s
    };
    let back = s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap();
    assert!(s.has_keyword(back, Keyword::Deathtouch));
    assert!(s.has_keyword(back, Keyword::Menace));
}

/// Corpse Churn: mill three, then may return a creature card to hand.
#[test]
fn ib_corpse_churn_mills_and_returns_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[CORPSE_CHURN])
        .library(P0, &[GRIZZLY_BEARS, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &CORPSE_CHURN, vec![], Payment::from_pool()));
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Dark Bargain: two of the top three to hand, one to the graveyard, 2 damage to you.
#[test]
fn ib_dark_bargain_takes_two_of_three() {
    let s = Scenario::new()
        .hand(P0, &[DARK_BARGAIN])
        .library(P0, &[FOREST, MOUNTAIN, PLAINS, ISLAND])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(&s, P0, &DARK_BARGAIN, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![forest, mountain]);
    assert!(s.find_in_hand(P0, &FOREST).is_some() && s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_graveyard(P0, &PLAINS).is_some());
    assert_eq!(s.player(P0).life, 18);
}

/// Durable Coilbug: {4}{B} returns it from the graveyard.
#[test]
fn ib_durable_coilbug_returns_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[DURABLE_COILBUG])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let c = s.find_in_graveyard(P0, &DURABLE_COILBUG).unwrap();
    let i = ability_index(&s, c, "Return this card");
    let s = resolve_top(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &DURABLE_COILBUG).is_some());
}

/// Duskfang Mentor: a lifelink counter on a non-Human; counters on each creature with lifelink.
#[test]
fn ib_duskfang_mentor_grants_and_rewards_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, CHECKPOINT_OFFICER])
        .hand(P0, &[DUSKFANG_MENTOR])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DUSKFANG_MENTOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = ib_settle(&s);
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    let s = Scenario::new()
        .battlefield(P0, &[DUSKFANG_MENTOR, GRIZZLY_BEARS, CHECKPOINT_OFFICER])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("lifelink".into()), 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let m = s.find_on_battlefield(P0, &DUSKFANG_MENTOR).unwrap();
    let human = s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, m, "Put a +1/+1 counter");
    let s = resolve_top(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(human), Some(1));
}

/// Easy Prey: destroys a creature with mana value 2 or less; cycling {2}.
#[test]
fn ib_easy_prey_needs_a_cheap_target() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, AKOUM_WARRIOR_AKOUM_TEETH])
        .hand(P0, &[EASY_PREY])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let w = s
        .find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &EASY_PREY,
            vec![Target::Object(w)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &EASY_PREY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let c = Scenario::new()
        .hand(P0, &[EASY_PREY])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    assert!(ib_cycle(&c, &EASY_PREY).find_in_hand(P0, &FOREST).is_some());
}

/// Extinction Event: exile each creature with odd (or even) mana value.
#[test]
fn ib_extinction_event_exiles_one_parity() {
    // Option 0 is "odd", option 1 is "even" (zero is even).
    for (pick, bears_survive, warleader_survives) in [(0usize, true, false), (1, false, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, KARGAN_WARLEADER])
            .battlefield(P1, &[AKOUM_WARRIOR_AKOUM_TEETH])
            .hand(P0, &[EXTINCTION_EVENT])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &EXTINCTION_EVENT,
            vec![],
            Payment::from_pool(),
        ));
        let s = option(&s, P0, pick);
        assert_eq!(
            s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
            bears_survive,
            "pick {pick}"
        );
        assert_eq!(
            s.find_on_battlefield(P0, &KARGAN_WARLEADER).is_some(),
            warleader_survives,
            "pick {pick}"
        );
        assert!(!s.exile.is_empty());
    }
}

/// Gloom Pangolin: a 1/5.
#[test]
fn ib_gloom_pangolin_is_a_wall_of_a_pangolin() {
    let s = Scenario::new().battlefield(P0, &[GLOOM_PANGOLIN]).build();
    let p = s.find_on_battlefield(P0, &GLOOM_PANGOLIN).unwrap();
    assert_eq!((s.power(p), s.toughness(p)), (Some(1), Some(5)));
}

/// Hunted Nightmare: menace; the opponent puts a deathtouch counter on one of their creatures.
#[test]
fn ib_hunted_nightmare_gives_the_opponent_a_deathtouch_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[HUNTED_NIGHTMARE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HUNTED_NIGHTMARE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = ib_settle(&s);
    let s = if s.pending.is_some() {
        choose(&s, P1, vec![theirs])
    } else {
        s
    };
    assert!(s.has_keyword(theirs, Keyword::Deathtouch));
    assert!(!s.has_keyword(mine, Keyword::Deathtouch));
    let n = s.find_on_battlefield(P0, &HUNTED_NIGHTMARE).unwrap();
    assert!(s.has_keyword(n, Keyword::Menace));
}

/// Lurking Deadeye: flash; destroys a creature that was dealt damage this turn.
#[test]
fn ib_lurking_deadeye_needs_a_damaged_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[AKOUM_WARRIOR_AKOUM_TEETH, GRIZZLY_BEARS])
        .hand(P0, &[LURKING_DEADEYE, SHOCK])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let w = s
        .find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = ib_settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(w)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LURKING_DEADEYE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(w)]);
    let s = ib_settle(&s);
    assert!(
        s.find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
            .is_none()
    );
}

/// Memory Leak: exile a nonland card from their hand or graveyard; cycling {1}.
#[test]
fn ib_memory_leak_exiles_from_hand_or_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[MEMORY_LEAK])
        .hand(P1, &[FOREST, SHOCK])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MEMORY_LEAK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bears]);
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
    );
    assert!(s.find_in_hand(P1, &SHOCK).is_some());
}

/// Mutual Destruction: sacrifice a creature to destroy a creature; flash with a flash permanent.
#[test]
fn ib_mutual_destruction_sacrifices_and_destroys() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[AKOUM_WARRIOR_AKOUM_TEETH])
        .hand(P0, &[MUTUAL_DESTRUCTION])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let w = s
        .find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MUTUAL_DESTRUCTION,
            vec![Target::Object(w)],
            Payment::from_pool()
        )
        .is_err()
    );
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &MUTUAL_DESTRUCTION,
        vec![Target::Object(w)],
        pay,
    ));
    assert!(
        s.find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
            .is_none()
    );
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn ib_mutual_destruction_has_flash_only_with_a_flash_permanent() {
    for (flash, ok) in [(false, false), (true, true)] {
        let mut b = Scenario::new()
            .step(Step::BeginningOfCombat)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[MUTUAL_DESTRUCTION])
            .mana(P0, ManaType::Black, 1);
        if flash {
            b = b.battlefield(P0, &[CRYSTACEAN]);
        }
        let s = b.build();
        let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let pay = Payment {
            additional: vec![AdditionalCost::Sacrifice(mine)],
            ..Payment::from_pool()
        };
        let r = try_cast(
            &s,
            P0,
            &MUTUAL_DESTRUCTION,
            vec![Target::Object(theirs)],
            pay,
        );
        assert_eq!(r.is_ok(), ok, "flash permanent: {flash}");
    }
}

/// Mythos of Nethroi: destroys a creature; a noncreature permanent only with {G}{W}.
#[test]
fn ib_mythos_of_nethroi_destroys_creatures_or_anything_with_green_and_white() {
    let build = |gw: bool| {
        let mut b = Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS, SPARE_SUPPLIES])
            .hand(P0, &[MYTHOS_OF_NETHROI]);
        b = if gw {
            b.mana(P0, ManaType::Green, 1)
                .mana(P0, ManaType::White, 1)
                .mana(P0, ManaType::Black, 1)
        } else {
            b.mana(P0, ManaType::Black, 3)
        };
        b.build()
    };
    let s = build(false);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let supplies = s.find_on_battlefield(P1, &SPARE_SUPPLIES).unwrap();
    let kill = resolve_top(&cast(
        &s,
        P0,
        &MYTHOS_OF_NETHROI,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(kill.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let fizzle = resolve_top(&cast(
        &s,
        P0,
        &MYTHOS_OF_NETHROI,
        vec![Target::Object(supplies)],
        Payment::from_pool(),
    ));
    assert!(
        fizzle.find_on_battlefield(P1, &SPARE_SUPPLIES).is_some(),
        "not a creature, no {{G}}{{W}}"
    );
    let g = build(true);
    let hit = resolve_top(&cast(
        &g,
        P0,
        &MYTHOS_OF_NETHROI,
        vec![Target::Object(supplies)],
        Payment::from_pool(),
    ));
    assert!(hit.find_on_battlefield(P1, &SPARE_SUPPLIES).is_none());
}

/// Nightsquad Commando: a token only if you attacked this turn.
#[test]
fn ib_nightsquad_commando_needs_an_attack() {
    let s = Scenario::new()
        .hand(P0, &[NIGHTSQUAD_COMMANDO])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let quiet = ib_settle(&cast(
        &s,
        P0,
        &NIGHTSQUAD_COMMANDO,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(ib_count(&quiet, P0, "Human Soldier Token"), 0);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[NIGHTSQUAD_COMMANDO])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |n| {
        n.turn.step == Step::PostcombatMain && n.priority.is_some()
    });
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .add_to(&s);
    let s = ib_settle(&cast(
        &s,
        P0,
        &NIGHTSQUAD_COMMANDO,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(ib_count(&s, P0, "Human Soldier Token"), 1);
}

/// Serrated Scorpion: 2 damage to each opponent and 2 life when it dies.
#[test]
fn ib_serrated_scorpion_drains_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRATED_SCORPION])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let sc = s.find_on_battlefield(P0, &SERRATED_SCORPION).unwrap();
    let s = ib_settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(sc)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
    // "It deals 2 damage to each opponent": damage, not life loss.
    assert!(
        s.history.this_turn.iter().any(|e| matches!(
            e,
            GameEvent::DamageDealt {
                player: Some(P1),
                amount: 2,
                ..
            }
        )),
        "the opponent is dealt damage"
    );
}

/// Suffocating Fumes: -1/-1 to the opposing team; cycling {2}.
#[test]
fn ib_suffocating_fumes_shrinks_only_the_opposing_team() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SUFFOCATING_FUMES])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUFFOCATING_FUMES,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(theirs), Some(1));
    assert_eq!(s.power(mine), Some(2));
}

/// Unbreakable Bond: back from the graveyard with a lifelink counter.
#[test]
fn ib_unbreakable_bond_returns_a_creature_with_lifelink() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[UNBREAKABLE_BOND])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNBREAKABLE_BOND,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(back, Keyword::Lifelink));
}

/// Unexpected Fangs: a +1/+1 counter and a lifelink counter.
#[test]
fn ib_unexpected_fangs_adds_both_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[UNEXPECTED_FANGS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNEXPECTED_FANGS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
}

/// Unlikely Aid: +2/+0 and indestructible until end of turn.
#[test]
fn ib_unlikely_aid_pumps_and_protects() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[UNLIKELY_AID])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNLIKELY_AID,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
}

/// Void Beckoner: deathtouch; cycling gives a deathtouch counter.
#[test]
fn ib_void_beckoner_gives_a_deathtouch_counter_when_cycled() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[VOID_BECKONER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let id = s.find_in_hand(P0, &VOID_BECKONER).unwrap();
    let i = ability_index(&s, id, "cycling");
    let s = activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = ib_settle(&s);
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
}

/// Whisper Squad: fetches another Whisper Squad tapped.
#[test]
fn ib_whisper_squad_fetches_a_copy() {
    let s = Scenario::new()
        .battlefield(P0, &[WHISPER_SQUAD])
        .library(P0, &[WHISPER_SQUAD, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let w = s.find_on_battlefield(P0, &WHISPER_SQUAD).unwrap();
    let i = ability_index(&s, w, "Search your library");
    let s = resolve_top(&activate(&s, P0, w, i, vec![], Payment::from_pool()).unwrap());
    let s = if s.pending.is_some() {
        choose(
            &s,
            P0,
            vec![find_in_library(&s, P0, &WHISPER_SQUAD).unwrap()],
        )
    } else {
        s
    };
    let squads = s.find_all_on_battlefield(P0, &WHISPER_SQUAD);
    assert_eq!(squads.len(), 2);
    assert!(squads.iter().any(|id| s.object(*id).unwrap().tapped));
}

#[test]
fn ib_call_of_the_death_dweller_can_return_two_cheap_creatures() {
    let s = Scenario::new()
        .graveyard(P0, &[GARRISON_CAT, CHECKPOINT_OFFICER])
        .hand(P0, &[CALL_OF_THE_DEATH_DWELLER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let cat = s.find_in_graveyard(P0, &GARRISON_CAT).unwrap();
    let officer = s.find_in_graveyard(P0, &CHECKPOINT_OFFICER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CALL_OF_THE_DEATH_DWELLER,
        vec![Target::Object(cat), Target::Object(officer)],
        Payment::from_pool(),
    ));
    // Deathtouch on the Cat, menace on the Officer.
    let cat = s.find_on_battlefield(P0, &GARRISON_CAT).unwrap();
    let officer = s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap();
    let s = choose(&s, P0, vec![cat]);
    let s = choose(&s, P0, vec![officer]);
    assert!(s.has_keyword(cat, Keyword::Deathtouch) && !s.has_keyword(cat, Keyword::Menace));
    assert!(
        s.has_keyword(officer, Keyword::Menace) && !s.has_keyword(officer, Keyword::Deathtouch)
    );
}

/// "This creature enters with your choice of ..." (rules 614.1c, 614.12).
#[test]
fn boot_nipper_enters_with_the_chosen_counter() {
    let s = Scenario::new()
        .hand(P0, &[BOOT_NIPPER])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &BOOT_NIPPER, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    assert!(s.pending.is_none());
    let id = s.find_on_battlefield(P0, &BOOT_NIPPER).unwrap();
    assert!(s.has_keyword(id, Keyword::Lifelink));
    assert!(!s.has_keyword(id, Keyword::Deathtouch));
}

/// "This creature enters with your choice of ..." (rules 614.1c, 614.12).
#[test]
fn grimdancer_enters_with_two_different_chosen_counters() {
    let s = Scenario::new()
        .hand(P0, &[GRIMDANCER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIMDANCER, vec![], Payment::from_pool()));
    let s = option(&s, P0, 0);
    let s = option(&s, P0, 1);
    assert!(s.pending.is_none());
    let id = s.find_on_battlefield(P0, &GRIMDANCER).unwrap();
    assert!(s.has_keyword(id, Keyword::Menace));
    assert!(s.has_keyword(id, Keyword::Lifelink));
    assert!(!s.has_keyword(id, Keyword::Deathtouch));
}

/// Cavern Whisperer: the opponent discards a card of their choice.
#[test]
fn ib_cavern_whisperer_makes_the_opponent_discard() {
    let sc = Scenario::new().hand(P1, &[SHOCK, FOREST]);
    let (s, id) = mutate_onto_bear(sc, &CAVERN_WHISPERER, &GRIZZLY_BEARS, true);
    assert!(s.has_keyword(id, Keyword::Menace));
    let s = ib_settle(&s);
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let s = choose(&s, P1, vec![shock]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.find_in_hand(P1, &FOREST).is_some());
}

/// Chittering Harvester: the opponent sacrifices a creature they choose.
#[test]
fn ib_chittering_harvester_makes_the_opponent_sacrifice() {
    let sc = Scenario::new().battlefield(P1, &[SERRA_ANGEL, LLANOWAR_ELVES]);
    let (s, id) = mutate_onto_bear(sc, &CHITTERING_HARVESTER, &GRIZZLY_BEARS, true);
    let s = ib_settle(&s);
    let s = choose(&s, P1, vec![bf(&s, P1, &LLANOWAR_ELVES)]);
    assert_eq!(ib_count(&s, P1, "Serra Angel"), 1);
    assert_eq!(ib_count(&s, P1, "Llanowar Elves"), 0);
    assert_eq!(pt(&s, id), (4, 6));
}

/// Dirge Bat destroys a creature or planeswalker an opponent controls.
#[test]
fn ib_dirge_bat_destroys_a_creature_or_planeswalker() {
    let setup = || {
        let sc = Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL])
            .permanent(P1, test_jace());
        mutate_onto_bear(sc, &DIRGE_BAT, &GRIZZLY_BEARS, false)
    };
    let (s, bear) = setup();
    let action = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bear)],
    };
    assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    for name in ["Serra Angel", "Test Jace"] {
        let victim = s
            .permanents()
            .find(|o| o.controller == P1 && o.card.name.starts_with(name))
            .unwrap()
            .id;
        let s = ib_settle(&choose_targets(&s, P0, vec![Target::Object(victim)]));
        assert!(!s.battlefield.contains(&victim), "{name}");
    }
}

/// Insatiable Hemophage drains 1, then 2 the second time.
#[test]
fn ib_insatiable_hemophage_drains_more_each_time() {
    let sc = Scenario::new().hand(P0, &[CAVERN_WHISPERER]);
    let (s, id) = mutate_onto_bear(sc, &INSATIABLE_HEMOPHAGE, &GRIZZLY_BEARS, true);
    let s = ib_settle(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
    let s = ib_settle(&mutate(&s, P0, &CAVERN_WHISPERER, id, true));
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 17));
    assert!(s.has_keyword(id, Keyword::Deathtouch));
}

/// Zagoth Mamba has no mutate, but triggers when it's mutated onto.
#[test]
fn ib_zagoth_mamba_shrinks_when_mutated_onto() {
    let sc = Scenario::new().battlefield(P1, &[SERRA_ANGEL]);
    let (s, id) = mutate_onto_bear(sc, &INSATIABLE_HEMOPHAGE, &ZAGOTH_MAMBA, true);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = ib_settle(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(pt(&s, angel), (2, 2));
    assert_eq!(pt(&s, id), (3, 3));
    assert_eq!(s.player(P1).life, 19);
}
