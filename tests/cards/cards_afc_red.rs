//! Forgotten Realms Commander (AFC): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// The game's next dice, with `sides` sides, come up `naturals`.
fn rigged(s: &GameState, sides: u64, naturals: &[u64]) -> GameState {
    let seed = (0..200_000u64)
        .find(|seed| {
            let mut r = mtg_engine::rng::Rng::new(*seed);
            naturals.iter().all(|n| r.below(sides) + 1 == *n)
        })
        .expect("a seed");
    let mut s = s.clone();
    s.rng = mtg_engine::rng::Rng::new(seed);
    s
}

// ----- Reckless Endeavor

#[test]
fn reckless_endeavor_burns_and_makes_treasures() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .hand(P0, &[RECKLESS_ENDEAVOR])
        .build();
    let s = cast(&s, P0, &RECKLESS_ENDEAVOR, vec![], Payment::from_pool());
    let s = resolve_top(&rigged(&s, 12, &[11, 3]));
    let treasures = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Treasure Token")
            .count()
    };
    let eleven = option(&s, P0, 0);
    assert!(eleven.find_on_battlefield(P1, &AIR_ELEMENTAL).is_none());
    assert_eq!(treasures(&eleven), 3);
    let three = option(&s, P0, 1);
    assert!(three.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(three.find_on_battlefield(P1, &AIR_ELEMENTAL).is_some());
    assert_eq!(treasures(&three), 11);
}

// ----- Berserker's Frenzy

fn frenzy() -> GameState {
    plenty(Scenario::new(), P0)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, AIR_ELEMENTAL])
        .hand(P0, &[BERSERKERS_FRENZY])
        .build()
}

/// The higher roll is 14 or less: the chosen creatures block if able, the
/// others as their controller likes.
#[test]
fn berserkers_frenzy_makes_chosen_creatures_block() {
    let s = frenzy();
    let [giant, bears, air] = [
        (P0, &HILL_GIANT),
        (P1, &GRIZZLY_BEARS),
        (P1, &AIR_ELEMENTAL),
    ]
    .map(|(p, c)| bf(&s, p, c));
    let s = cast(&s, P0, &BERSERKERS_FRENZY, vec![], Payment::from_pool());
    let s = resolve_top(&rigged(&s, 20, &[14, 2]));
    let s = choose(&s, P0, vec![bears]);
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[giant], P1));
    let blocks = |blockers: &[ObjectId]| {
        let blocks = blockers
            .iter()
            .map(|b| BlockDeclaration {
                blocker: *b,
                attacker: giant,
            })
            .collect();
        apply(
            &s,
            GameAction::declare_blockers(P1, blocks).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(&[]).is_err() && blocks(&[air]).is_err());
    assert!(blocks(&[bears]).is_ok() && blocks(&[bears, air]).is_ok());
}

/// The higher roll is 15 or more: you choose the blocks.
#[test]
fn berserkers_frenzy_on_a_high_roll_chooses_the_blocks() {
    let s = frenzy();
    let (giant, bears) = (bf(&s, P0, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let s = cast(&s, P0, &BERSERKERS_FRENZY, vec![], Payment::from_pool());
    let s = resolve_top(&rigged(&s, 20, &[3, 15]));
    assert!(s.pending.is_none());
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[giant], P1));
    let s = block(&s, P0, bears, giant);
    assert!(s.object(giant).unwrap().blocked);
}

/// Before combat, or during it before blockers.
#[test]
fn berserkers_frenzy_only_before_blockers() {
    let castable = |s: &GameState| {
        let s = match s.priority {
            Some(P1) => act(s, GameAction::PassPriority { player: P1 }),
            _ => s.clone(),
        };
        try_cast(&s, P0, &BERSERKERS_FRENZY, vec![], Payment::from_pool()).is_ok()
    };
    let at = |step: Step| {
        plenty(Scenario::new().step(step), P0)
            .hand(P0, &[BERSERKERS_FRENZY])
            .battlefield(P0, &[HILL_GIANT])
            .build()
    };
    for step in [Step::Upkeep, Step::PrecombatMain, Step::BeginningOfCombat] {
        assert!(castable(&at(step)), "{step:?}");
    }
    let s = at(Step::DeclareAttackers);
    let s = attack(&s, P0, &[bf(&s, P0, &HILL_GIANT)], P1);
    assert!(castable(&s), "after attackers");
    for step in [Step::EndOfCombat, Step::PostcombatMain, Step::End] {
        assert!(!castable(&at(step)), "{step:?}");
    }
}
