//! Behaviour tests for the red Commander 2014 (C14) cards, checked against
//! their Oracle texts and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn lives(s: &GameState) -> (i32, i32) {
    (s.player(P0).life, s.player(P1).life)
}

/// Tyrant's Familiar: with no commander, a 5/5 with flying and haste whose
/// attack triggers nothing.
#[test]
fn tyrants_familiar_without_a_commander() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TYRANTS_FAMILIAR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let dragon = bf(&s, P0, &TYRANTS_FAMILIAR);
    assert_eq!(pt(&s, dragon), (5, 5));
    assert!(s.has_keyword(dragon, Keyword::Flying) && s.has_keyword(dragon, Keyword::Haste));
    let s = attack(&s, P0, &[dragon], P1);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Warmonger Hellkite: every creature attacks if able, both players'; its
/// pump reaches only creatures attacking as it resolves (the ruling).
#[test]
fn warmonger_hellkite_sends_everyone_to_attack() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[WARMONGER_HELLKITE, GRIZZLY_BEARS])
            .battlefield_tapped(P0, &[HILL_GIANT])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN]),
        P0,
    )
    .build();
    let (dragon, bears) = (bf(&s, P0, &WARMONGER_HELLKITE), bf(&s, P0, &GRIZZLY_BEARS));
    let early = use_ability(&s, P0, &WARMONGER_HELLKITE, "Attacking creatures", vec![]);
    let s = to_declare_attackers(&resolve_top(&early.unwrap()));
    assert!(try_declare_attack(&s, P0, &[dragon], P1).is_err());
    let s = attack(&s, P0, &[dragon, bears], P1);
    assert_eq!(pt(&s, bears), (2, 2), "it wasn't attacking then");
    let i = ability_index(&s, dragon, "Attacking creatures");
    let pay = Payment::tap(&s.find_all_on_battlefield(P0, &MOUNTAIN));
    let s = resolve_top(&activate(&s, P0, dragon, i, vec![], pay).unwrap());
    assert_eq!((pt(&s, dragon), pt(&s, bears)), ((6, 5), (3, 2)));
    assert_eq!(pt(&s, bf(&s, P0, &HILL_GIANT)), (3, 3));

    let theirs = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WARMONGER_HELLKITE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    assert!(try_declare_attack(&theirs, P1, &[], P0).is_err());
}

/// Dualcaster Mage: copies another player's spell under its controller's
/// control; the copy may get a new target, or keep it.
#[test]
fn dualcaster_mage_copies_any_instant_or_sorcery() {
    let s = plenty(
        plenty(
            Scenario::new()
                .active_player(P1)
                .hand(P1, &[LIGHTNING_BOLT])
                .hand(P0, &[DUALCASTER_MAGE]),
            P0,
        ),
        P1,
    )
    .build();
    let bolt = vec![Target::Player(P0)];
    let s = cast(&s, P1, &LIGHTNING_BOLT, bolt, Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &DUALCASTER_MAGE, vec![]);
    let s = choose_targets(&s, P0, vec![Target::Object(spell)]);
    let asked = resolve_top(&s);
    let s = resolve_stack(&choose_targets(&asked, P0, vec![Target::Player(P1)]));
    assert_eq!(lives(&s), (17, 17));
    let kept = resolve_stack(&choose_targets(&asked, P0, vec![Target::Player(P0)]));
    assert_eq!(lives(&kept), (14, 20));
}

/// Bitter Feud: damage from one chosen player's sources to the other
/// player, or a permanent of theirs, is doubled, both ways; damage within
/// one side isn't. Two Feuds quadruple (the ruling).
#[test]
fn bitter_feud_doubles_damage_between_the_two() {
    let s = plenty(
        plenty(
            Scenario::new()
                .battlefield(P1, &[SERRA_ANGEL])
                .battlefield(P0, &[AIR_ELEMENTAL])
                .hand(P0, &[BITTER_FEUD, BITTER_FEUD, SHOCK])
                .hand(P1, &[SHOCK]),
            P0,
        ),
        P1,
    )
    .build();
    let (angel, air) = (bf(&s, P1, &SERRA_ANGEL), bf(&s, P0, &AIR_ELEMENTAL));
    let feud = |s: &GameState| {
        let s = play(s, P0, &BITTER_FEUD, vec![]);
        if s.pending.is_some() {
            option(&s, P0, 0)
        } else {
            s
        }
    };
    let s = feud(&s);
    let shock = |s: &GameState, by: PlayerId, at: Target| {
        let s = if by == P1 {
            act(s, GameAction::pass(P0))
        } else {
            s.clone()
        };
        play(&s, by, &SHOCK, vec![at])
    };
    assert_eq!(lives(&shock(&s, P0, Target::Player(P1))), (20, 16));
    assert_eq!(lives(&shock(&s, P1, Target::Player(P0))), (16, 20));
    assert_eq!(lives(&shock(&s, P0, Target::Player(P0))), (18, 20));
    assert_eq!(lives(&shock(&s, P1, Target::Player(P1))), (20, 18));
    let damage = |by, at: ObjectId| {
        let s = shock(&s, by, Target::Object(at));
        s.object(at).map(|o| o.damage)
    };
    assert_eq!(damage(P1, angel), Some(2));
    assert_eq!(damage(P0, air), Some(2));
    assert!(
        shock(&s, P0, Target::Object(angel))
            .find_in_graveyard(P1, &SERRA_ANGEL)
            .is_some()
    );
    let s = feud(&s);
    assert_eq!(lives(&shock(&s, P0, Target::Player(P1))), (20, 12));
}

/// Volcanic Offering: you choose a nonbasic land and a creature you don't
/// control, then the opponent chooses one of each you don't control.
#[test]
fn volcanic_offering_lets_the_opponent_choose_too() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[STRIP_MINE, GRIZZLY_BEARS])
            .battlefield(P1, &[STRIP_MINE, WASTELAND, FOREST])
            .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
            .hand(P0, &[VOLCANIC_OFFERING]),
        P0,
    )
    .build();
    let (strip, waste) = (bf(&s, P1, &STRIP_MINE), bf(&s, P1, &WASTELAND));
    let (angel, giant) = (bf(&s, P1, &SERRA_ANGEL), bf(&s, P1, &HILL_GIANT));
    let offer = |land, creature| {
        let targets = vec![Target::Object(land), Target::Object(creature)];
        try_cast(&s, P0, &VOLCANIC_OFFERING, targets, Payment::from_pool())
    };
    assert!(offer(bf(&s, P1, &FOREST), angel).is_err(), "a basic land");
    assert!(offer(bf(&s, P0, &STRIP_MINE), angel).is_err(), "your land");
    let asked = offer(strip, angel).unwrap();
    let Some(Decision::ChooseTargetOfOpponentsChoice {
        player, candidates, ..
    }) = &asked.pending
    else {
        panic!("{:?}", asked.pending);
    };
    assert_eq!(
        (*player, candidates.len()),
        (P1, 2),
        "P1's two nonbasic lands"
    );
    let theirs = |land, creature| {
        let s = opponent_targets(&asked, P1, land);
        resolve_top(&opponent_targets(&s, P1, creature))
    };
    let other = theirs(waste, giant);
    for id in [strip, waste, angel, giant] {
        assert!(other.object(id).is_none_or(|o| !o.is_on_battlefield()));
    }
    assert!(other.find_on_battlefield(P1, &FOREST).is_some());
    // The same ones again (the ruling).
    let same = theirs(strip, angel);
    assert!(same.find_on_battlefield(P1, &WASTELAND).is_some());
    assert!(same.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(same.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Impact Resonance: X is the greatest amount one source dealt one
/// recipient this turn, fixed and divided as it's cast; it isn't what one
/// source dealt all of them (the ruling's Earthquake).
#[test]
fn impact_resonance_divides_the_greatest_damage() {
    let s = plenty(
        Scenario::new()
            .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, GRIZZLY_BEARS])
            .hand(P0, &[EARTHQUAKE, LIGHTNING_BOLT, IMPACT_RESONANCE]),
        P0,
    )
    .build();
    let (giant, bears) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let at = |s: &GameState, targets: &[ObjectId]| {
        let targets = targets.iter().map(|t| Target::Object(*t)).collect();
        try_cast(s, P0, &IMPACT_RESONANCE, targets, Payment::from_pool())
    };
    assert!(at(&s, &[giant]).is_err(), "nothing dealt damage yet");
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &EARTHQUAKE,
        vec![],
        1,
        Payment::from_pool(),
    ));
    assert!(at(&s, &[giant, bears]).is_err(), "1 each, not 5");
    assert!(at(&s, &[giant]).is_ok());
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert!(at(&s, &[giant, giant]).is_err(), "all 3 must be divided");
    let s = resolve_top(&at(&s, &[giant, giant, bears]).unwrap());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Feldon: a token copy of a creature card in your graveyard, an artifact
/// too, with haste, its enters trigger working, until the next end step.
#[test]
fn feldon_of_the_third_path_borrows_a_dead_creature() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[FELDON_OF_THE_THIRD_PATH])
            .battlefield(P1, &[HILL_GIANT])
            .graveyard(P0, &[FLAMETONGUE_KAVU]),
        P0,
    )
    .build();
    let kavu = s.find_in_graveyard(P0, &FLAMETONGUE_KAVU).unwrap();
    let giant = bf(&s, P1, &HILL_GIANT);
    let targets = vec![Target::Object(kavu)];
    let s = use_ability(&s, P0, &FELDON_OF_THE_THIRD_PATH, "token", targets).unwrap();
    let s = resolve_top(&s);
    let token = bf(&s, P0, &FLAMETONGUE_KAVU);
    let now = s.characteristics(token).unwrap();
    assert!(now.is_token && now.is_creature());
    assert!(now.types.contains(&CardType::Artifact));
    assert!(s.has_keyword(token, Keyword::Haste));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &FLAMETONGUE_KAVU).is_none());
    assert!(
        s.find_in_graveyard(P0, &FLAMETONGUE_KAVU).is_some(),
        "the card stayed"
    );
}

/// Daretti's +2: discard up to two (or none), then draw that many.
#[test]
fn daretti_scrap_savant_rummages() {
    let s = Scenario::new()
        .battlefield(P0, &[DARETTI_SCRAP_SAVANT])
        .hand(P0, &[FOREST, ISLAND, SWAMP])
        .library(P0, &[SOL_RING, SOL_RING, SOL_RING])
        .build();
    let s = use_ability(&s, P0, &DARETTI_SCRAP_SAVANT, "+2", vec![]).unwrap();
    let asked = resolve_top(&s);
    let hand = asked.player(P0).hand.clone();
    for n in 0..=2 {
        let s = choose(&asked, P0, hand.iter().copied().take(n).collect());
        assert_eq!(
            (s.player(P0).hand.len(), s.player(P0).graveyard.len()),
            (3, n)
        );
    }
    let three = GameAction::ChooseObjects {
        player: P0,
        objects: hand.to_vec(),
    };
    assert!(apply(&asked, three, &ApplyFlags::NONE).is_err());
}

/// Daretti's −2: an artifact sacrificed (chosen on resolution) for the
/// target; with none to sacrifice it stays in the graveyard.
#[test]
fn daretti_scrap_savant_trades_an_artifact() {
    let trade = |artifacts: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[DARETTI_SCRAP_SAVANT])
            .battlefield(P0, artifacts)
            .graveyard(P0, &[ORNITHOPTER])
            .build();
        let thopter = s.find_in_graveyard(P0, &ORNITHOPTER).unwrap();
        let at = vec![Target::Object(thopter)];
        resolve_top(&use_ability(&s, P0, &DARETTI_SCRAP_SAVANT, "−2", at).unwrap())
    };
    let none = trade(&[]);
    assert!(none.find_in_graveyard(P0, &ORNITHOPTER).is_some());
    let one = trade(&[SOL_RING]);
    assert!(one.find_on_battlefield(P0, &ORNITHOPTER).is_some());
    assert!(one.find_in_graveyard(P0, &SOL_RING).is_some());
    let asked = trade(&[SOL_RING, BONESPLITTER]);
    let splitter = bf(&asked, P0, &BONESPLITTER);
    let two = choose(&asked, P0, vec![splitter]);
    assert!(two.find_on_battlefield(P0, &SOL_RING).is_some());
    assert!(two.find_on_battlefield(P0, &ORNITHOPTER).is_some());
}

/// Daretti's emblem returns an artifact that went to your graveyard at the
/// next end step, unless it has left the graveyard (the ruling).
#[test]
fn daretti_scrap_savants_emblem_returns_artifacts() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[DARETTI_SCRAP_SAVANT, SOL_RING])
            .battlefield(P1, &[BONESPLITTER])
            .counters(P0, &DARETTI_SCRAP_SAVANT, CounterKind::Loyalty, 7)
            .hand(P0, &[DISENCHANT, DISENCHANT, CREMATE])
            .unknown_library(P0, 2),
        P0,
    )
    .build();
    let s = resolve_top(&use_ability(&s, P0, &DARETTI_SCRAP_SAVANT, "−10", vec![]).unwrap());
    let (ring, splitter) = (bf(&s, P0, &SOL_RING), bf(&s, P1, &BONESPLITTER));
    let theirs = play(&s, P0, &DISENCHANT, vec![Target::Object(splitter)]);
    assert!(theirs.stack.is_empty(), "P1's graveyard");
    let s = resolve_top(&play(&s, P0, &DISENCHANT, vec![Target::Object(ring)]));
    let back = through_end_step(&s);
    assert!(back.find_on_battlefield(P0, &SOL_RING).is_some());
    let card = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let gone = play(&s, P0, &CREMATE, vec![Target::Object(card)]);
    let gone = through_end_step(&gone);
    assert!(gone.find_on_battlefield(P0, &SOL_RING).is_none());
}

/// Scrap Mastery swaps each player's artifacts for those in their
/// graveyard; the sacrificed ones stay there.
#[test]
fn scrap_mastery_swaps_artifacts_with_the_graveyards() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[SOL_RING, GRIZZLY_BEARS])
            .graveyard(P0, &[ORNITHOPTER, BONESPLITTER, HILL_GIANT])
            .battlefield(P1, &[DARKSTEEL_AXE])
            .graveyard(P1, &[ORNITHOPTER])
            .hand(P0, &[SCRAP_MASTERY]),
        P0,
    )
    .build();
    let s = play(&s, P0, &SCRAP_MASTERY, vec![]);
    for (p, card) in [(P0, &ORNITHOPTER), (P0, &BONESPLITTER), (P1, &ORNITHOPTER)] {
        assert!(s.find_on_battlefield(p, card).is_some());
    }
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P1, &DARKSTEEL_AXE).is_some());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert_eq!(s.permanents().count(), 4);
}

/// Incite Rebellion: each player and each of their creatures is dealt as
/// much as that player has creatures; at the same time (the ruling).
#[test]
fn incite_rebellion_hits_each_player_by_their_own_creatures() {
    let at_life = |life| {
        let s = plenty(
            Scenario::new()
                .life(P0, life)
                .life(P1, life)
                .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
                .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT, GRIZZLY_BEARS])
                .hand(P0, &[INCITE_REBELLION]),
            P0,
        )
        .build();
        play(&s, P0, &INCITE_REBELLION, vec![])
    };
    let s = at_life(20);
    assert_eq!(lives(&s), (18, 17));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.object(bf(&s, P0, &HILL_GIANT)).unwrap().damage, 2);
    assert_eq!(s.object(bf(&s, P1, &SERRA_ANGEL)).unwrap().damage, 3);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let draw = at_life(2);
    assert!(draw.is_finished());
    assert!(lives(&draw).0 <= 0 && lives(&draw).1 <= 0);
}
