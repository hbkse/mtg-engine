//! Crimson Vow Commander (VOC): multicolor cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Resolves the stack until a decision is pending or it's empty.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// `player`'s tokens of that name.
fn tokens(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

// ----- Disorder in the Court ---------------------------------------------

/// Disorder in the Court: X creatures exiled, X Clues; the cards come back
/// tapped under their owners' control at the next end step.
#[test]
fn disorder_in_the_court_exiles_and_returns() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[DISORDER_IN_THE_COURT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let targets = vec![
        Target::Object(bf(&s, P0, &GRIZZLY_BEARS)),
        Target::Object(bf(&s, P1, &HILL_GIANT)),
    ];
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &DISORDER_IN_THE_COURT,
        targets,
        2,
        Payment::from_pool(),
    ));
    exiled(&s, &GRIZZLY_BEARS);
    exiled(&s, &HILL_GIANT);
    assert_eq!(tokens(&s, P0, "Clue Token").len(), 2);
    let s = through_end_step(&s);
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    assert!(s.object(bears).unwrap().tapped && s.object(giant).unwrap().tapped);
}

// ----- Millicent, Restless Revenant --------------------------------------

/// Millicent: affinity for Spirits (your tokens too).
#[test]
fn millicent_costs_less_for_spirits() {
    let spirit = || cards::token(&cards::token_ids::SPIRIT_1_1_WHITE_FLYING).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[TIMIN_YOUTHFUL_GEIST])
        .permanent(P0, spirit())
        .permanent(P1, spirit())
        .hand(P0, &[MILLICENT_RESTLESS_REVENANT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = play(&s, P0, &MILLICENT_RESTLESS_REVENANT, vec![]);
    bf(&s, P0, &MILLICENT_RESTLESS_REVENANT);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Millicent: it or another nontoken Spirit you control dying or dealing
/// combat damage to a player makes a Spirit; a token doesn't.
#[test]
fn millicent_makes_spirits() {
    let spirit = cards::token(&cards::token_ids::SPIRIT_1_1_WHITE_FLYING).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[MILLICENT_RESTLESS_REVENANT, TIMIN_YOUTHFUL_GEIST])
        .permanent(P0, spirit)
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let me = bf(&s, P0, &MILLICENT_RESTLESS_REVENANT);
    let timin = bf(&s, P0, &TIMIN_YOUTHFUL_GEIST);
    let token = tokens(&s, P0, "Spirit Token")[0];
    for id in [me, timin] {
        let s = settle(&play(&s, P0, &MURDER, vec![Target::Object(id)]));
        assert_eq!(tokens(&s, P0, "Spirit Token").len(), 2);
    }
    assert!(
        play(&s, P0, &MURDER, vec![Target::Object(token)])
            .stack
            .is_empty()
    );

    let s = Scenario::new()
        .battlefield(P0, &[MILLICENT_RESTLESS_REVENANT, SPECTRAL_ARCANIST])
        .permanent(
            P0,
            cards::token(&cards::token_ids::SPIRIT_1_1_WHITE_FLYING).unwrap(),
        )
        .step(Step::DeclareAttackers)
        .build();
    let attackers = [
        bf(&s, P0, &MILLICENT_RESTLESS_REVENANT),
        bf(&s, P0, &SPECTRAL_ARCANIST),
        tokens(&s, P0, "Spirit Token")[0],
    ];
    let s = attack(&s, P0, &attackers, P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 2);
    assert_eq!(tokens(&settle(&s), P0, "Spirit Token").len(), 3);
}

// ----- Sinister Waltz ----------------------------------------------------

/// Sinister Waltz: two of the three at random come back and the other goes
/// to the bottom of the library; which ones depends on the seed.
#[test]
fn sinister_waltz_returns_two_at_random() {
    let creatures = [GRIZZLY_BEARS, HILL_GIANT, CHILD_OF_NIGHT];
    let mut bottoms = std::collections::BTreeSet::new();
    for seed in 0..20 {
        let s = pool_for(Scenario::new().seed(seed), P0, "{3}{B}{R}")
            .hand(P0, &[SINISTER_WALTZ])
            .graveyard(P0, &creatures)
            .library(P0, &[FOREST])
            .build();
        let targets: Vec<Target> = creatures
            .iter()
            .map(|c| Target::Object(s.find_in_graveyard(P0, c).unwrap()))
            .collect();
        assert!(
            try_cast(
                &s,
                P0,
                &SINISTER_WALTZ,
                targets[..2].to_vec(),
                Payment::from_pool()
            )
            .is_err(),
            "three targets"
        );
        let s = play(&s, P0, &SINISTER_WALTZ, targets);
        assert_eq!(s.permanents_controlled_by(P0).len(), 2);
        assert_eq!(s.player(P0).library.len(), 2);
        let bottom = *s.player(P0).library.last().unwrap();
        bottoms.insert(s.object(bottom).unwrap().card.name.clone());
    }
    assert_eq!(bottoms.len(), 3);
}

/// Sinister Waltz's ruling: with a target gone, the two left both return and
/// nothing goes to the library.
#[test]
fn sinister_waltz_with_two_legal_targets() {
    let creatures = [GRIZZLY_BEARS, HILL_GIANT, CHILD_OF_NIGHT];
    let s = pool_for(Scenario::new(), P0, "{3}{B}{R}")
        .hand(P0, &[SINISTER_WALTZ])
        .graveyard(P0, &creatures)
        .library(P0, &[FOREST])
        .battlefield(P1, &[WITHERED_WRETCH])
        .mana(P1, ManaType::Black, 1)
        .build();
    let targets: Vec<Target> = creatures
        .iter()
        .map(|c| Target::Object(s.find_in_graveyard(P0, c).unwrap()))
        .collect();
    let s = cast(
        &s,
        P0,
        &SINISTER_WALTZ,
        targets.clone(),
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = use_ability(
        &s,
        P1,
        &WITHERED_WRETCH,
        "Exile target card",
        vec![targets[0]],
    )
    .unwrap();
    let s = settle(&s);
    exiled(&s, &GRIZZLY_BEARS);
    bf(&s, P0, &HILL_GIANT);
    bf(&s, P0, &CHILD_OF_NIGHT);
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Strefan, Maurer Progenitor ----------------------------------------

/// Strefan: at your end step a Blood token for each player who lost life
/// this turn, even one who gained more.
#[test]
fn strefan_makes_blood_for_players_who_lost_life() {
    let base = || {
        Scenario::new()
            .battlefield(P0, &[STREFAN_MAURER_PROGENITOR])
            .hand(P0, &[SHOCK, SHOCK, HEALING_SALVE])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::White, 1)
    };
    let s = through_end_step(&base().build());
    assert!(tokens(&s, P0, "Blood Token").is_empty());
    let s = play(&base().build(), P0, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(tokens(&through_end_step(&s), P0, "Blood Token").len(), 1);
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P0)]);
    let salve = s.find_in_hand(P0, &HEALING_SALVE).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, salve)
            .mode(Some(0))
            .targets(vec![Target::Player(P0)])
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(tokens(&through_end_step(&s), P0, "Blood Token").len(), 2);
}

/// Strefan attacking: two Blood tokens sacrificed put a Vampire card from
/// your hand onto the battlefield tapped and attacking, indestructible this
/// turn; you may decline each part, and one Blood token doesn't pay.
#[test]
fn strefan_puts_a_vampire_into_the_attack() {
    let blood = || cards::token(&cards::token_ids::BLOOD).unwrap();
    let base = |n: usize| {
        let mut b = Scenario::new()
            .battlefield(P0, &[STREFAN_MAURER_PROGENITOR])
            .hand(P0, &[CHILD_OF_NIGHT, GRIZZLY_BEARS])
            .step(Step::DeclareAttackers);
        for _ in 0..n {
            b = b.permanent(P0, blood());
        }
        let s = b.build();
        let me = bf(&s, P0, &STREFAN_MAURER_PROGENITOR);
        resolve_top(&attack(&s, P0, &[me], P1))
    };
    let one = base(1);
    assert!(one.pending.is_none() && one.stack.is_empty());

    let s = base(2);
    let bloods = tokens(&s, P0, "Blood Token");
    let declined = choose(&s, P0, vec![]);
    assert!(declined.pending.is_none());
    assert_eq!(tokens(&declined, P0, "Blood Token").len(), 2);

    let s = choose(&s, P0, bloods);
    assert!(tokens(&s, P0, "Blood Token").is_empty());
    let none = choose(&s, P0, vec![]);
    assert!(none.find_in_hand(P0, &CHILD_OF_NIGHT).is_some());
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "only a Vampire"
    );
    let child = s.find_in_hand(P0, &CHILD_OF_NIGHT).unwrap();
    let s = choose(&s, P0, vec![child]);
    let child = bf(&s, P0, &CHILD_OF_NIGHT);
    let o = s.object(child).unwrap();
    assert!(o.tapped && o.is_attacking());
    assert!(s.has_keyword(child, Keyword::Indestructible));
    assert!(!s.has_keyword(
        bf(&s, P0, &STREFAN_MAURER_PROGENITOR),
        Keyword::Indestructible
    ));
}

// ----- Umbris, Fear Manifest ---------------------------------------------

/// Umbris: +1/+1 for each card opponents own in exile (yours don't count);
/// it or another Nightmare or Horror entering exiles the opponent's library
/// down to a land.
#[test]
fn umbris_grows_as_it_exiles() {
    let s = pool_for(Scenario::new(), P0, "{3}{U}{B}")
        .hand(P0, &[UMBRIS_FEAR_MANIFEST])
        .exile(P0, &[FOREST])
        .exile(P1, &[FOREST])
        .library(P1, &[GRIZZLY_BEARS, SHOCK, SWAMP, HILL_GIANT])
        .build();
    let s = play(&s, P0, &UMBRIS_FEAR_MANIFEST, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &UMBRIS_FEAR_MANIFEST)), (2, 2));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(s.player(P1).library.len(), 1);
    assert_eq!(pt(&s, bf(&s, P0, &UMBRIS_FEAR_MANIFEST)), (5, 5));
}

/// Umbris: another Horror you control triggers it, a Bear doesn't.
#[test]
fn umbris_sees_other_horrors() {
    for (card, n, triggers) in [(DOOM_WEAVER, 6, true), (GRIZZLY_BEARS, 2, false)] {
        let color = if triggers {
            ManaType::Black
        } else {
            ManaType::Green
        };
        let s = Scenario::new()
            .battlefield(P0, &[UMBRIS_FEAR_MANIFEST])
            .hand(P0, std::slice::from_ref(&card))
            .library(P1, &[SWAMP, HILL_GIANT])
            .mana(P0, color, n)
            .build();
        let s = play(&s, P0, &card, vec![]);
        assert_eq!(!s.stack.is_empty() || s.pending.is_some(), triggers);
    }
}
