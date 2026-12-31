//! Duskmourn: House of Horror Commander (DSC) red cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn tap(s: &GameState, player: PlayerId, land: &OracleId) -> GameState {
    act(
        s,
        GameAction::activate(player, bf(s, player, land), 0).build(),
    )
}

/// Barbflare Gremlin: "Whenever a player taps a land for mana, if this
/// creature is tapped, that player adds one mana of any type that land
/// produced. Then that land deals 1 damage to that player." A mana ability:
/// no stack.
#[test]
fn barbflare_gremlin_doubles_and_burns_only_while_tapped() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BARBFLARE_GREMLIN])
        .battlefield(P0, &[MOUNTAIN, LLANOWAR_ELVES])
        .build();
    let after = tap(&s, P0, &MOUNTAIN);
    assert!(after.stack.is_empty());
    assert_eq!(after.player(P0).mana_pool.total(), 2);
    assert_eq!(after.player(P0).life, 19);
    // A creature isn't a land.
    let after = tap(&s, P0, &LLANOWAR_ELVES);
    assert_eq!(after.player(P0).mana_pool.total(), 1);
    assert_eq!(after.player(P0).life, 20);

    let untapped = Scenario::new()
        .battlefield(P0, &[BARBFLARE_GREMLIN, MOUNTAIN])
        .build();
    let after = tap(&untapped, P0, &MOUNTAIN);
    assert_eq!(after.player(P0).mana_pool.total(), 1);
    assert_eq!(after.player(P0).life, 20);
}

/// Barbflare Gremlin: "a player" is an opponent too, and the land deals the
/// damage.
#[test]
fn barbflare_gremlin_affects_an_opponents_land_too() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield_tapped(P0, &[BARBFLARE_GREMLIN])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = tap(&s, P1, &MOUNTAIN);
    assert_eq!(s.player(P1).mana_pool.total(), 2);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 19));
    let by_the_land = ObjectFilter::permanent().that_dealt_damage_this_turn();
    assert_eq!(s.objects_matching(&by_the_land, P0, None), vec![mountain]);
}

/// Barbflare Gremlin with no abilities does nothing, tapped or not.
#[test]
fn barbflare_gremlin_without_abilities_adds_nothing() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BARBFLARE_GREMLIN])
        .battlefield(P0, &[HUMILITY, MOUNTAIN])
        .build();
    let s = tap(&s, P0, &MOUNTAIN);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    assert_eq!(s.player(P0).life, 20);
}

/// Barbflare Gremlin: first strike and haste.
#[test]
fn barbflare_gremlin_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[BARBFLARE_GREMLIN])
        .build();
    let gremlin = bf(&s, P0, &BARBFLARE_GREMLIN);
    assert!(s.has_keyword(gremlin, Keyword::FirstStrike));
    assert!(s.has_keyword(gremlin, Keyword::Haste));
}

/// Gleeful Arsonist: "Whenever an opponent casts a noncreature spell, this
/// creature deals damage equal to its power to that player." It resolves
/// before that spell; a creature spell or your own does nothing.
#[test]
fn gleeful_arsonist_burns_opponents_noncreature_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GLEEFUL_ARSONIST])
        .counters(P0, &GLEEFUL_ARSONIST, CounterKind::PlusOnePlusOne, 2)
        .hand(P1, &[DIVINATION, GRIZZLY_BEARS])
        .unknown_library(P1, 5)
        .mana(P1, ManaType::Blue, 3)
        .mana(P1, ManaType::Green, 2)
        .build();
    let quiet = cast(&s, P1, &GRIZZLY_BEARS, vec![], pay_green());
    assert_eq!(quiet.stack.len(), 1);
    let s = cast(&s, P1, &DIVINATION, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

fn pay_green() -> Payment {
    Payment::from_pool()
}

/// Its ruling: gone as the ability resolves, its last power is used. And
/// undying returns it with a +1/+1 counter, once.
#[test]
fn gleeful_arsonist_killed_in_response_still_burns_and_undies() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GLEEFUL_ARSONIST])
        .hand(P1, &[MURDER, MURDER])
        .mana(P1, ManaType::Black, 6)
        .build();
    let arsonist = bf(&s, P0, &GLEEFUL_ARSONIST);
    let s = cast(&s, P1, &MURDER, vec![obj(arsonist)], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let s = act(&s, GameAction::pass(P0));
    assert_eq!(s.player(P1).life, 19);
    let s = resolve_stack(&s);
    let back = bf(&s, P0, &GLEEFUL_ARSONIST);
    assert_eq!(pt(&s, back), (2, 3));
    let s = resolve_stack(&cast(
        &s,
        P1,
        &MURDER,
        vec![obj(back)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17, "power 2 now");
    assert!(s.find_in_graveyard(P0, &GLEEFUL_ARSONIST).is_some());
}

/// Its ruling's first half: the creature dies with its trigger still on the
/// stack.
#[test]
fn gleeful_arsonist_uses_its_last_power() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GLEEFUL_ARSONIST])
        .counters(P0, &GLEEFUL_ARSONIST, CounterKind::PlusOnePlusOne, 1)
        .hand(P1, &[DIVINATION])
        .hand(P0, &[MURDER])
        .unknown_library(P1, 5)
        .mana(P1, ManaType::Blue, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let arsonist = bf(&s, P0, &GLEEFUL_ARSONIST);
    let s = cast(&s, P1, &DIVINATION, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &MURDER, vec![obj(arsonist)], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &GLEEFUL_ARSONIST).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

/// Spiked Corridor: "create three 1/1 red Devil creature tokens with 'When
/// this token dies, it deals 1 damage to any target.'"
#[test]
fn spiked_corridor_makes_three_devils() {
    let s = Scenario::new()
        .hand(P0, &[SPIKED_CORRIDOR_TORTURE_PIT, SHOCK])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_stack(&cast_room_half(
        &s,
        P0,
        &SPIKED_CORRIDOR_TORTURE_PIT,
        SplitHalf::Left,
        vec![],
        Payment::from_pool(),
    ));
    let devils: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Devil Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(devils.len(), 3);
    assert_eq!(pt(&s, devils[0]), (1, 1));
    let s = play(&s, P0, &SHOCK, vec![obj(devils[0])]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19, "the Pit is locked");
}

/// Torture Pit: "If a source you control would deal noncombat damage to an
/// opponent, it deals that much damage plus 2 instead." Not to a creature,
/// not to you, not an opponent's source, not combat damage.
#[test]
fn torture_pit_adds_two_to_noncombat_damage_to_opponents() {
    let build = |active| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[SPIKED_CORRIDOR_TORTURE_PIT, GRIZZLY_BEARS])
            .unlocked(P0, &SPIKED_CORRIDOR_TORTURE_PIT, &[SplitHalf::Right])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[SHOCK])
            .hand(P1, &[SHOCK])
            .mana(P0, ManaType::Red, 1)
            .mana(P1, ManaType::Red, 1)
            .build()
    };
    let s = build(P0);
    let face = play(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(face.player(P1).life, 16);
    let own = play(&s, P0, &SHOCK, vec![Target::Player(P0)]);
    assert_eq!(own.player(P0).life, 18);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let creature = play(&s, P0, &SHOCK, vec![obj(angel)]);
    assert!(creature.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let theirs = play(&build(P1), P1, &SHOCK, vec![Target::Player(P0)]);
    assert_eq!(theirs.player(P0).life, 18);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(hit_unblocked(&s, bears).player(P1).life, 18);
}

/// Star Athlete attacking with `target` chosen (P1's Bears, P0's Ornithopter
/// or nothing).
fn athlete_attacks(target: impl Fn(&GameState) -> Vec<Target>) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[STAR_ATHLETE, ORNITHOPTER])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let athlete = bf(&s, P0, &STAR_ATHLETE);
    let s = attack(&s, P0, &[athlete], P1);
    let forest = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bf(&s, P1, &FOREST))],
    };
    assert!(apply(&s, forest, &ApplyFlags::NONE).is_err(), "nonland");
    let t = target(&s);
    resolve_top(&choose_targets(&s, P0, t))
}

/// Star Athlete: "choose up to one target nonland permanent. Its controller
/// may sacrifice it. If they don't, this creature deals 5 damage to that
/// player."
#[test]
fn star_athlete_makes_the_controller_sacrifice_or_take_five() {
    let bears = |s: &GameState| vec![obj(bf(s, P1, &GRIZZLY_BEARS))];
    let s = athlete_attacks(bears);
    let id = bf(&s, P1, &GRIZZLY_BEARS);
    let sacrificed = choose(&s, P1, vec![id]);
    assert!(sacrificed.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(sacrificed.player(P1).life, 20);
    let kept = choose(&s, P1, vec![]);
    assert!(kept.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(kept.player(P1).life, 15);
    let nothing = athlete_attacks(|_| vec![]);
    assert!(nothing.pending.is_none());
    assert_eq!(nothing.player(P1).life, 20);
}

/// Star Athlete: "that player" is the permanent's controller, you for your
/// own.
#[test]
fn star_athlete_targeting_your_own_permanent_asks_you() {
    let s = athlete_attacks(|s| vec![obj(bf(s, P0, &ORNITHOPTER))]);
    let s = choose(&s, P0, vec![]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (15, 20));
}

/// Star Athlete: "Blitz {3}{R}".
#[test]
fn star_athlete_blitzes() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 4])
        .hand(P0, &[STAR_ATHLETE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let blitz = Payment {
        alternative: Some(AlternativeCost::Blitz),
        ..Payment::tap(&s.find_all_on_battlefield(P0, &MOUNTAIN))
    };
    let s = resolve_top(&cast(&s, P0, &STAR_ATHLETE, vec![], blitz));
    let athlete = bf(&s, P0, &STAR_ATHLETE);
    assert!(s.has_keyword(athlete, Keyword::Haste));
    assert!(s.has_keyword(athlete, Keyword::Menace));
    let s = through_end_step(&s);
    assert!(s.find_in_graveyard(P0, &STAR_ATHLETE).is_some());
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}
