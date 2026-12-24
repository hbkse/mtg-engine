//! Behaviour tests for the multicolored cards of Conspiracy: Take the Crown
//! (CN2): each test plays the card and checks the result against its Oracle
//! text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// The permanents `player` controls with this name, a token's without its
/// "Token" (rule 111.4).
fn all_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|&id| {
            let its = s.characteristics(id).unwrap().name.clone();
            its.strip_suffix(" Token").unwrap_or(&its) == name
        })
        .collect()
}

fn loyalty(s: &GameState, card: &OracleId) -> u32 {
    s.object(bf(s, P0, card))
        .unwrap()
        .counter(&CounterKind::Loyalty)
}

/// Daretti +1: a 1/1 Construct artifact creature with defender.
#[test]
fn daretti_plus_one_makes_a_construct() {
    let s = Scenario::new()
        .battlefield(P0, &[DARETTI_INGENIOUS_ICONOCLAST])
        .build();
    let s = use_ability(&s, P0, &DARETTI_INGENIOUS_ICONOCLAST, "+1", vec![]).unwrap();
    let s = resolve_top(&s);
    assert_eq!(loyalty(&s, &DARETTI_INGENIOUS_ICONOCLAST), 4);
    let construct = all_named(&s, P0, "Construct")[0];
    assert_eq!(pt(&s, construct), (1, 1));
    assert!(s.has_keyword(construct, Keyword::Defender));
    assert!(
        s.characteristics(construct)
            .unwrap()
            .has_type(CardType::Artifact)
    );
}

/// Daretti −1: the target is chosen as it's activated; whether to sacrifice
/// an artifact, and which, as it resolves.
#[test]
fn daretti_minus_one_destroys_only_if_you_sacrifice() {
    let position = |mine: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[DARETTI_INGENIOUS_ICONOCLAST])
            .battlefield(P0, mine)
            .battlefield(P1, &[HILL_GIANT, FOREST])
            .build();
        let giant = bf(&s, P1, &HILL_GIANT);
        let forest = bf(&s, P1, &FOREST);
        let daretti = &DARETTI_INGENIOUS_ICONOCLAST;
        assert!(use_ability(&s, P0, daretti, "−1", vec![obj(forest)]).is_err());
        resolve_top(&use_ability(&s, P0, daretti, "−1", vec![obj(giant)]).unwrap())
    };
    let s = position(&[SOL_RING, IRON_MYR]);
    let ring = bf(&s, P0, &SOL_RING);
    let yes = choose(&s, P0, vec![ring]);
    assert!(yes.find_in_graveyard(P0, &SOL_RING).is_some());
    assert!(yes.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let no = choose(&s, P0, vec![]);
    assert!(no.find_on_battlefield(P0, &SOL_RING).is_some());
    assert!(no.find_on_battlefield(P1, &HILL_GIANT).is_some());
    // With no artifact of your own, nothing is destroyed.
    let none = position(&[]);
    assert!(none.pending.is_none());
    assert!(none.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Daretti −6: three copies of an artifact on the battlefield or of an
/// artifact card in any graveyard.
#[test]
fn daretti_minus_six_makes_three_copies() {
    let s = plenty(Scenario::new(), P1)
        .battlefield(P0, &[DARETTI_INGENIOUS_ICONOCLAST])
        .counters(P0, &DARETTI_INGENIOUS_ICONOCLAST, CounterKind::Loyalty, 4)
        .battlefield(P1, &[IRON_MYR, GRIZZLY_BEARS])
        .graveyard(P1, &[SOL_RING, SHOCK])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let six =
        |s: &GameState, id| use_ability(s, P0, &DARETTI_INGENIOUS_ICONOCLAST, "−6", vec![obj(id)]);
    let myr = bf(&s, P1, &IRON_MYR);
    let ring = s.find_in_graveyard(P1, &SOL_RING).unwrap();
    assert!(six(&s, bf(&s, P1, &GRIZZLY_BEARS)).is_err());
    assert!(six(&s, s.find_in_graveyard(P1, &SHOCK).unwrap()).is_err());
    let rings = resolve_top(&six(&s, ring).unwrap());
    assert_eq!(all_named(&rings, P0, "Sol Ring").len(), 3);
    assert!(rings.find_in_graveyard(P1, &SOL_RING).is_some());
    let on_stack = six(&s, myr).unwrap();
    let myrs = resolve_top(&on_stack);
    assert_eq!(all_named(&myrs, P0, "Iron Myr").len(), 3);
    // Ruling: gone from the battlefield, no tokens, though its card is in a
    // graveyard.
    let s = act(&on_stack, GameAction::pass(P0));
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(&s, P1, bolt, vec![obj(myr)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &IRON_MYR).is_some());
    let s = resolve_top(&s);
    assert!(all_named(&s, P0, "Iron Myr").is_empty());
}

fn kaya() -> GameState {
    plenty(plenty(Scenario::new().turn(2), P0), P1)
        .battlefield(P0, &[KAYA_GHOST_ASSASSIN])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[LIGHTNING_BOLT, UNSUMMON])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build()
}

fn kaya_zero(s: &GameState, targets: Vec<Target>) -> GameState {
    use_ability(s, P0, &KAYA_GHOST_ASSASSIN, "0:", targets).unwrap()
}

/// The position once your next upkeep's trigger has resolved, the exiled
/// card not having returned on the opponent's.
fn at_your_next_upkeep(s: &GameState) -> GameState {
    let theirs = advance_until(s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Draw && s.priority.is_some()
    });
    assert_eq!(theirs.exile.len(), s.exile.len(), "not on their upkeep");
    let s = advance_until(&theirs, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    resolve_top(&s)
}

/// Kaya 0, with a target: you choose as it resolves which of the two to
/// exile; it returns at your next upkeep under its owner's control, and you
/// lose 2 life.
#[test]
fn kaya_exiles_herself_or_the_target_until_your_next_upkeep() {
    let s = kaya();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&kaya_zero(&s, vec![obj(giant)]));
    let herself = option(&s, P0, 0);
    assert!(
        herself
            .find_on_battlefield(P0, &KAYA_GHOST_ASSASSIN)
            .is_none()
    );
    assert!(herself.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert_eq!(herself.player(P0).life, 18);
    let back = at_your_next_upkeep(&herself);
    assert_eq!(loyalty(&back, &KAYA_GHOST_ASSASSIN), 5);

    let creature = option(&s, P0, 1);
    assert!(
        creature
            .find_on_battlefield(P0, &KAYA_GHOST_ASSASSIN)
            .is_some()
    );
    assert!(creature.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(creature.player(P0).life, 18);
    let back = at_your_next_upkeep(&creature);
    assert!(back.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Kaya 0 with no target exiles Kaya.
#[test]
fn kaya_with_no_target_exiles_herself() {
    let s = kaya_zero(&kaya(), vec![]);
    let gone = resolve_top(&s);
    assert!(gone.pending.is_none());
    assert_eq!(gone.exile.len(), 1);
    assert_eq!(gone.player(P0).life, 18);
}

/// Ruling: with no target and Kaya gone, no card is exiled and you just
/// lose 2 life; with a target, only the creature is left to exile.
#[test]
fn kaya_gone_as_the_ability_resolves() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[KAYA_GHOST_ASSASSIN])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let kaya = bf(&s, P0, &KAYA_GHOST_ASSASSIN);
    let resolved = |targets| {
        let mut s = act(&kaya_zero(&s, targets), GameAction::pass(P0));
        for _ in 0..2 {
            let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
            s = cast_from(&s, P1, bolt, vec![obj(kaya)], Payment::from_pool()).unwrap();
        }
        let s = resolve_top(&resolve_top(&s));
        assert!(s.find_in_graveyard(P0, &KAYA_GHOST_ASSASSIN).is_some());
        let s = resolve_top(&s);
        assert!(s.pending.is_none() && s.stack.is_empty());
        assert!(s.find_in_graveyard(P0, &KAYA_GHOST_ASSASSIN).is_some());
        assert_eq!(s.player(P0).life, 18);
        s
    };
    assert!(resolved(vec![]).exile.is_empty());
    assert_eq!(resolved(vec![obj(giant)]).exile.len(), 1);
}

/// Ruling: with an illegal target as it resolves, none of it happens: Kaya
/// isn't exiled and no life is lost.
#[test]
fn kaya_with_an_illegal_target_does_nothing() {
    let s = kaya();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = act(&kaya_zero(&s, vec![obj(giant)]), GameAction::pass(P0));
    let unsummon = s.find_in_hand(P1, &UNSUMMON).unwrap();
    let s = cast_from(&s, P1, unsummon, vec![obj(giant)], Payment::from_pool()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &KAYA_GHOST_ASSASSIN).is_some());
    assert_eq!(s.player(P0).life, 20);
}

/// Kaya −1 drains 2; −2 makes the opponent discard and you draw.
#[test]
fn kaya_drains_and_strips_a_card() {
    let s = kaya();
    let drained = use_ability(&s, P0, &KAYA_GHOST_ASSASSIN, "−1", vec![]).unwrap();
    let drained = resolve_top(&drained);
    assert_eq!(drained.player(P0).life, 22);
    assert_eq!(drained.player(P1).life, 18);
    let s = resolve_top(&use_ability(&s, P0, &KAYA_GHOST_ASSASSIN, "−2", vec![]).unwrap());
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P1, vec![bolt]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(loyalty(&s, &KAYA_GHOST_ASSASSIN), 3);
}

/// Leovold: the opponent draws at most one card each turn, one drawn before
/// he entered counted; you aren't limited.
#[test]
fn leovold_limits_the_opponents_draws() {
    let s = plenty(plenty(Scenario::new().active_player(P1), P0), P1)
        .battlefield(P0, &[LEOVOLD_EMISSARY_OF_TREST])
        .hand(P1, &[ANCESTRAL_RECALL, ANCESTRAL_RECALL])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = play(&s, P1, &ANCESTRAL_RECALL, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).library.len(), 8);
    let s = play(&s, P1, &ANCESTRAL_RECALL, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).library.len(), 8);
}

/// Leovold: a card for you or a permanent of yours becoming the target of
/// an opponent's spell or ability; not of your own.
#[test]
fn leovold_draws_when_you_or_yours_are_targeted() {
    let s = plenty(plenty(Scenario::new().active_player(P1), P0), P1)
        .battlefield(P0, &[LEOVOLD_EMISSARY_OF_TREST, GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[GIANT_GROWTH])
        .unknown_library(P0, 9)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    for target in [obj(bears), Target::Player(P0)] {
        let s = cast(&s, P1, &LIGHTNING_BOLT, vec![target], Payment::from_pool());
        assert_eq!(s.stack.len(), 2);
        let s = resolve_top(&s);
        assert_eq!(option(&s, P0, 1).player(P0).library.len(), 8);
        assert_eq!(option(&s, P0, 0).player(P0).library.len(), 9);
    }
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "themselves");
    let s = act(&s, GameAction::pass(P1));
    let growth = s.find_in_hand(P0, &GIANT_GROWTH).unwrap();
    let s = cast_from(&s, P0, growth, vec![obj(bears)], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "your own spell");
}

/// Ruling: one spell with two of yours as targets triggers twice.
#[test]
fn leovold_triggers_for_each_of_yours_targeted() {
    let two = CardDefinition::instant(OracleId::new("test-two"), "Two", "{0}").spell(
        vec![TargetSpec::player(), TargetSpec::creature()],
        Effect::draw(0),
    );
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LEOVOLD_EMISSARY_OF_TREST])
        .card_in_hand(P1, two)
        .build();
    let leovold = bf(&s, P0, &LEOVOLD_EMISSARY_OF_TREST);
    let two = s.find_in_hand_named(P1, "Two").unwrap();
    let targets = vec![Target::Player(P0), obj(leovold)];
    let s = cast_from(&s, P1, two, targets, Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 3);
}

/// Adriana, Captain of the Guard: she and your other creatures have melee.
#[test]
fn adriana_gives_your_creatures_melee() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ADRIANA_CAPTAIN_OF_THE_GUARD, GRIZZLY_BEARS])
        .build();
    let adriana = bf(&s, P0, &ADRIANA_CAPTAIN_OF_THE_GUARD);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[adriana, bears], P1);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!((pt(&s, adriana), pt(&s, bears)), ((5, 5), (3, 3)));
}

/// Knights of the Black Rose: you become the monarch; an opponent taking the
/// crown pays 2 life if you had it as the turn began (ruling).
#[test]
fn knights_of_the_black_rose_avenge_the_lost_crown() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[KNIGHTS_OF_THE_BLACK_ROSE])
        .build();
    let s = resolve_top(&play(&s, P0, &KNIGHTS_OF_THE_BLACK_ROSE, vec![]));
    assert_eq!(s.monarch, Some(P0));

    let position = || {
        plenty(Scenario::new(), P1)
            .active_player(P1)
            .battlefield(P0, &[KNIGHTS_OF_THE_BLACK_ROSE])
            .hand(P1, &[QUEEN_MARCHESA])
    };
    let s = resolve_top(&play(
        &position().monarch(P0).build(),
        P1,
        &QUEEN_MARCHESA,
        vec![],
    ));
    assert_eq!((s.monarch, s.stack.len()), (Some(P1), 1));
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));

    let s = resolve_top(&play(&position().build(), P1, &QUEEN_MARCHESA, vec![]));
    assert!(s.stack.is_empty(), "nobody was the monarch");
}

/// Queen Marchesa: you become the monarch; at your upkeep, a 1/1 Assassin
/// with deathtouch and haste if an opponent is.
#[test]
fn queen_marchesa_sends_assassins_after_another_monarch() {
    let position = |monarch| {
        Scenario::new()
            .monarch(monarch)
            .battlefield(P0, &[QUEEN_MARCHESA])
    };
    assert!(at_upkeep_of(position(P0), P0).stack.is_empty());
    let s = resolve_top(&at_upkeep_of(position(P1), P0));
    let assassin = all_named(&s, P0, "Assassin")[0];
    assert_eq!(pt(&s, assassin), (1, 1));
    for keyword in [Keyword::Deathtouch, Keyword::Haste] {
        assert!(s.has_keyword(assassin, keyword));
    }
}
