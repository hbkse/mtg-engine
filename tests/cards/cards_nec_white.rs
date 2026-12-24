//! Neon Dynasty Commander (NEC): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// How many permanents with that name `player` controls (a token's name is
/// its subtypes plus "Token", rule 111.4).
fn named_count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.name.trim_end_matches(" Token") == name)
        })
        .count()
}

/// Aerial Surveyor: crew 2, flying; attacking a player with more lands
/// fetches a basic Plains, tapped; with as many lands it doesn't trigger.
#[test]
fn aerial_surveyor_catches_up_on_lands() {
    let attacked = |theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[AERIAL_SURVEYOR, GRIZZLY_BEARS, FOREST])
            .battlefield(P1, theirs)
            .library(P0, &[FOREST, PLAINS, ISLAND])
            .build();
        let surveyor = bf(&s, P0, &AERIAL_SURVEYOR);
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        assert!(!s.is_creature(surveyor));
        let i = ability_index(&s, surveyor, "Crew");
        let s = activate(&s, P0, surveyor, i, vec![], tapping(&[bears])).unwrap();
        let s = to_declare_attackers(&resolve_top(&s));
        assert!(s.has_keyword(surveyor, Keyword::Flying));
        assert_eq!(pt(&s, surveyor), (3, 4));
        attack(&s, P0, &[surveyor], P1)
    };
    let even = attacked(&[MOUNTAIN]);
    assert!(even.stack.is_empty(), "no more lands than you");
    let behind = resolve_top(&attacked(&[MOUNTAIN, MOUNTAIN]));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &behind.pending
    else {
        panic!("{:?}", behind.pending)
    };
    let plains = find_in_library(&behind, P0, &PLAINS).unwrap();
    assert_eq!(candidates, &vec![plains], "only the basic Plains");
    let s = choose(&behind, P0, vec![plains]);
    assert!(s.object(bf(&s, P0, &PLAINS)).unwrap().tapped);
}

/// Drumbellower: all your creatures (not your other permanents) untap
/// during the opponent's untap step.
#[test]
fn drumbellower_untaps_your_creatures_on_their_turn() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[DRUMBELLOWER])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS, SOL_RING])
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(!s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().tapped);
    assert!(s.object(bf(&s, P0, &SOL_RING)).unwrap().tapped);
}

/// Ironsoul Enforcer: attacking alone returns an artifact card of yours;
/// with company, or another creature alone, it doesn't trigger.
#[test]
fn ironsoul_enforcer_returns_an_artifact_attacking_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[IRONSOUL_ENFORCER, GRIZZLY_BEARS])
        .graveyard(P0, &[SOL_RING, HILL_GIANT])
        .graveyard(P1, &[BONESPLITTER])
        .build();
    let enforcer = bf(&s, P0, &IRONSOUL_ENFORCER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    for others in [vec![enforcer, bears], vec![bears]] {
        let t = attack(&s, P0, &others, P1);
        assert!(t.pending.is_none() && t.stack.is_empty());
    }
    let s = attack(&s, P0, &[enforcer], P1);
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    for wrong in [
        s.find_in_graveyard(P0, &HILL_GIANT).unwrap(),
        s.find_in_graveyard(P1, &BONESPLITTER).unwrap(),
    ] {
        let a = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(wrong)],
        };
        assert!(apply(&s, a, &ApplyFlags::NONE).is_err());
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Myojin of Blooming Dawn: cast from hand it has an indestructible counter;
/// removing it makes a Spirit for each permanent you control, itself and
/// lands included. Without a counter the ability can't be activated.
#[test]
fn myojin_of_blooming_dawn_makes_a_spirit_for_each_permanent() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MYOJIN_OF_BLOOMING_DAWN])
        .battlefield(P0, &[PLAINS, SOL_RING, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = play(&s, P0, &MYOJIN_OF_BLOOMING_DAWN, vec![]);
    let myojin = bf(&s, P0, &MYOJIN_OF_BLOOMING_DAWN);
    let counter = CounterKind::Named("indestructible".into());
    assert_eq!(s.object(myojin).unwrap().counter(&counter), 1);
    assert!(s.has_keyword(myojin, Keyword::Indestructible));
    let i = ability_index(&s, myojin, "Remove an indestructible counter");
    let s = resolve_top(&activate(&s, P0, myojin, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(named_count(&s, P0, "Spirit"), 4);
    assert!(!s.has_keyword(myojin, Keyword::Indestructible));
    assert!(activate(&s, P0, myojin, i, vec![], Payment::from_pool()).is_err());
}

/// Organic Extinction: improvise pays generic mana with artifacts; every
/// nonartifact creature is destroyed.
#[test]
fn organic_extinction_spares_artifact_creatures() {
    let s = Scenario::new()
        .hand(P0, &[ORGANIC_EXTINCTION])
        .battlefield(P0, &[SOL_RING, ORNITHOPTER, GRIZZLY_BEARS])
        .battlefield(P1, &[MEMNITE, HILL_GIANT])
        .mana(P0, ManaType::White, 8)
        .build();
    assert!(try_cast(&s, P0, &ORGANIC_EXTINCTION, vec![], Payment::from_pool()).is_err());
    let payment = Payment {
        additional: vec![AdditionalCost::Improvise(vec![
            bf(&s, P0, &SOL_RING),
            bf(&s, P0, &ORNITHOPTER),
        ])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &ORGANIC_EXTINCTION, vec![], payment));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_some());
    assert!(s.find_on_battlefield(P1, &MEMNITE).is_some());
}

/// Release to Memory: exiles an opponent's whole graveyard and makes a
/// Spirit for each creature card in it.
#[test]
fn release_to_memory_counts_the_creature_cards() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[RELEASE_TO_MEMORY])
        .graveyard(P0, &[HILL_GIANT])
        .graveyard(P1, &[GRIZZLY_BEARS, DRYAD_ARBOR, FOREST])
        .build();
    let you = vec![Target::Player(P0)];
    assert!(try_cast(&s, P0, &RELEASE_TO_MEMORY, you, Payment::from_pool()).is_err());
    let s = play(&s, P0, &RELEASE_TO_MEMORY, vec![Target::Player(P1)]);
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(exiled_owned_by(&s, P1).len(), 3);
    assert_eq!(named_count(&s, P0, "Spirit"), 2);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

/// Yoshimaru, Ever Faithful: a counter for each other legendary permanent
/// entering under your control, creature or not; not for others.
#[test]
fn yoshimaru_grows_with_legendary_permanents() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[HONDEN_OF_LIFES_WEB, GRIZZLY_BEARS])
        .battlefield(P0, &[YOSHIMARU_EVER_FAITHFUL])
        .build();
    let dog = bf(&s, P0, &YOSHIMARU_EVER_FAITHFUL);
    assert!(s.has_keyword(dog, Keyword::Partner));
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(s.stack.is_empty());
    let s = resolve_top(&play(&s, P0, &HONDEN_OF_LIFES_WEB, vec![]));
    assert_eq!(pt(&s, dog), (2, 2));
    // Itself entering doesn't count.
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[YOSHIMARU_EVER_FAITHFUL])
        .build();
    let s = play(&s, P0, &YOSHIMARU_EVER_FAITHFUL, vec![]);
    assert!(s.stack.is_empty());
}
