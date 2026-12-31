//! Behaviour tests for the multicolored Dragon's Maze (DGM) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn dragonshift_makes_a_4_4_flying_dragon() {
    let s = Scenario::new()
        .hand(P0, &[DRAGONSHIFT])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRAGONSHIFT,
        vec![Target::Object(elves)],
        Payment::from_pool(),
    ));
    let c = s.characteristics(elves).unwrap();
    assert_eq!((c.power, c.toughness), (Some(4), Some(4)));
    assert_eq!(c.subtypes, vec!["Dragon".to_string()]);
    assert!(s.has_keyword(elves, Keyword::Flying));
    assert!(
        !c.abilities
            .iter()
            .any(|a| matches!(a, Ability::Activated(_))),
        "lost its mana ability"
    );
}

// ----- Fuse split cards (rule 702.102) -----

/// Ample mana of every color, so any half or both can be paid from the pool.
fn rich(sc: Scenario) -> Scenario {
    [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ]
    .into_iter()
    .fold(sc, |sc, m| sc.mana(P0, m, 6))
}

/// Casts a split card from hand: one `half`, or fused (both) when `None`.
fn cast_split(
    s: &GameState,
    id: &OracleId,
    half: Option<SplitHalf>,
    targets: Vec<Target>,
) -> GameState {
    let card = s.find_in_hand(P0, id).unwrap();
    let b = GameAction::cast(P0, card)
        .targets(targets)
        .payment(Payment::from_pool());
    let b = match half {
        Some(h) => b.half(h),
        None => b.fused(),
    };
    act(s, b.build())
}

fn tgt(id: ObjectId) -> Target {
    Target::Object(id)
}

fn count_creatures(s: &GameState, p: PlayerId) -> usize {
    s.creatures_controlled_by(p).len()
}

// ----- Catch // Release -----

/// Catch: gain control of target permanent until end of turn, untap it, it
/// gains haste (ruling: any permanent, even an untapped one).
#[test]
fn catch_steals_untaps_and_hastes_a_permanent() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[CATCH_RELEASE])
            .battlefield_tapped(P1, &[HILL_GIANT]),
    )
    .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast_split(
        &s,
        &CATCH_RELEASE,
        Some(SplitHalf::Left),
        vec![tgt(giant)],
    ));
    assert_eq!(s.object(giant).unwrap().controller, P0);
    assert!(!s.object(giant).unwrap().tapped);
    assert!(s.has_keyword(giant, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.object(giant).unwrap().controller, P1, "until end of turn");
}

/// The pending choice of permanents to sacrifice: who, and how many.
fn release_choice(s: &GameState) -> (PlayerId, usize) {
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::ChooseObjects { count, .. },
            ..
        }) => (*player, *count),
        other => panic!("expected a choice of permanents, got {other:?}"),
    }
}

/// Release: each player, the active player first, chooses a permanent of
/// theirs for each of the five types, then all are sacrificed at once
/// (rulings); a player with an artifact creature and a nonartifact
/// creature and nothing else sacrifices both (ruling: as close to five as
/// possible).
#[test]
fn release_sacrifices_one_permanent_of_each_type() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[CATCH_RELEASE])
            .battlefield(
                P0,
                &[ORNITHOPTER, GRIZZLY_BEARS, GLORIOUS_ANTHEM, FOREST, FOREST],
            )
            .battlefield(P0, &[VRASKA_THE_UNSEEN])
            .battlefield(P1, &[ORNITHOPTER, HILL_GIANT]),
    )
    .build();
    let s = cast_split(&s, &CATCH_RELEASE, Some(SplitHalf::Right), vec![]);
    let s = resolve_top(&s);
    assert_eq!(release_choice(&s), (P0, 5));
    let mine = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    let s = choose(
        &s,
        P0,
        vec![
            mine(&ORNITHOPTER),
            mine(&GRIZZLY_BEARS),
            mine(&GLORIOUS_ANTHEM),
            mine(&FOREST),
            mine(&VRASKA_THE_UNSEEN),
        ],
    );
    // P1's artifact creature fills the artifact and the Giant the
    // creature: both are theirs to sacrifice, with nothing to choose.
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(
        s.permanents().filter(|o| o.controller == P0).count(),
        1,
        "one Forest left"
    );
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Release: two lands fill only the land: a land and a creature, not both
/// lands (ruling: as close to five as possible, each of a different type).
#[test]
fn release_each_permanent_fills_a_different_type() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[CATCH_RELEASE])
            .battlefield(P0, &[FOREST])
            .battlefield(P1, &[FOREST, ISLAND, HILL_GIANT]),
    )
    .build();
    let s = resolve_top(&cast_split(
        &s,
        &CATCH_RELEASE,
        Some(SplitHalf::Right),
        vec![],
    ));
    // P0's only permanent is chosen for them.
    assert_eq!(release_choice(&s), (P1, 2));
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![forest, island]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P1, vec![island, giant]);
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
    assert!(s.find_in_graveyard(P1, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Catch // Release fused (ruling): Catch resolves first, so you may
/// sacrifice the permanent you just gained control of.
#[test]
fn catch_release_fused_can_sacrifice_the_stolen_permanent() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[CATCH_RELEASE])
            .battlefield(P0, &[FOREST])
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS]),
    )
    .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast_split(&s, &CATCH_RELEASE, None, vec![tgt(giant)]));
    // P0 controls the Giant and the Forest: both are chosen for them.
    assert!(
        s.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        "{:?}",
        s.pending
    );
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    // P1's Bears are chosen for them as the only permanent left.
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn alive_well_makes_a_centaur_then_gains_life_for_each_creature() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[ALIVE_WELL])
            .battlefield(P0, &[GRIZZLY_BEARS]),
    )
    .build();
    let one = resolve_top(&cast_split(&s, &ALIVE_WELL, Some(SplitHalf::Left), vec![]));
    assert_eq!(count_creatures(&one, P0), 2);
    assert_eq!(one.player(P0).life, 20);
    let well = resolve_top(&cast_split(&s, &ALIVE_WELL, Some(SplitHalf::Right), vec![]));
    assert_eq!(well.player(P0).life, 22);
    // Fused: the Centaur Alive makes is counted by Well.
    let both = resolve_top(&cast_split(&s, &ALIVE_WELL, None, vec![]));
    assert_eq!(count_creatures(&both, P0), 2);
    assert_eq!(both.player(P0).life, 24);
}

#[test]
fn armed_dangerous_pumps_and_forces_blocks() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[ARMED_DANGEROUS])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[LLANOWAR_ELVES, SERRA_ANGEL]),
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let armed = resolve_top(&cast_split(
        &s,
        &ARMED_DANGEROUS,
        Some(SplitHalf::Left),
        vec![tgt(bears)],
    ));
    assert_eq!(armed.power(bears), Some(3));
    assert!(armed.has_keyword(bears, Keyword::DoubleStrike));
    // Fused, with the same creature as each half's target.
    let both = resolve_top(&cast_split(
        &s,
        &ARMED_DANGEROUS,
        None,
        vec![tgt(bears), tgt(bears)],
    ));
    assert_eq!(both.power(bears), Some(3));
    let s = at_declare_attackers(&both);
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    // Every creature able to block it must.
    let none = apply(
        &s,
        GameAction::declare_blockers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    );
    assert!(none.is_err());
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let one = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: elves,
                attacker: bears,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(one.is_err());
    let all = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![
                BlockDeclaration {
                    blocker: elves,
                    attacker: bears,
                },
                BlockDeclaration {
                    blocker: angel,
                    attacker: bears,
                },
            ],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(all.is_ok());
}

#[test]
fn beck_call_draws_for_each_creature_entering_this_turn() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[BECK_CALL])
            .library(P0, &[FOREST; 6]),
    )
    .build();
    let call = resolve_top(&cast_split(&s, &BECK_CALL, Some(SplitHalf::Right), vec![]));
    assert_eq!(count_creatures(&call, P0), 4);
    assert_eq!(call.player(P0).hand.len(), 0);
    // Fused: Beck's delayed trigger is in place before the Birds enter.
    let mut f = resolve_top(&cast_split(&s, &BECK_CALL, None, vec![]));
    assert_eq!(count_creatures(&f, P0), 4);
    for _ in 0..4 {
        f = resolve_top(&f);
        f = option(&f, P0, 1);
    }
    assert_eq!(f.player(P0).hand.len(), 4);
    assert!(f.stack.is_empty());
}

#[test]
fn breaking_mills_eight_and_entering_reanimates_with_haste() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[BREAKING_ENTERING])
            .library(P1, &[GRIZZLY_BEARS; 10]),
    )
    .build();
    let mill = resolve_top(&cast_split(
        &s,
        &BREAKING_ENTERING,
        Some(SplitHalf::Left),
        vec![Target::Player(P1)],
    ));
    assert_eq!(mill.player(P1).graveyard.len(), 8);
    // Fused: the milled creature cards are there for Entering to take.
    let mut f = resolve_top(&cast_split(
        &s,
        &BREAKING_ENTERING,
        None,
        vec![Target::Player(P1)],
    ));
    if let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &f.pending
    {
        f = choose(&f, P0, vec![candidates[0]]);
    }
    let bears = f.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(f.has_keyword(bears, Keyword::Haste));
    assert_eq!(f.player(P1).graveyard.len(), 7);
}

#[test]
fn down_dirty_discards_two_and_returns_a_card_from_your_graveyard() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[DOWN_DIRTY])
            .hand(P1, &[FOREST, FOREST, FOREST])
            .graveyard(P0, &[GRIZZLY_BEARS]),
    )
    .build();
    let down = resolve_top(&cast_split(
        &s,
        &DOWN_DIRTY,
        Some(SplitHalf::Left),
        vec![Target::Player(P1)],
    ));
    // Two cards are discarded (the player chooses which).
    let hand = down.player(P1).hand.clone();
    let down = choose(&down, P1, hand[..2].to_vec());
    assert_eq!(down.player(P1).hand.len(), 1);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let both = resolve_top(&cast_split(
        &s,
        &DOWN_DIRTY,
        None,
        vec![Target::Player(P1), tgt(bears)],
    ));
    // Down's discard is chosen, then Dirty returns the card.
    let hand = both.player(P1).hand.clone();
    let both = choose(&both, P1, hand[..2].to_vec());
    assert!(both.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(both.player(P1).hand.len(), 1);
}

#[test]
fn far_away_bounces_a_creature_and_makes_a_player_sacrifice() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[FAR_AWAY])
            .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL]),
    )
    .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let far = resolve_top(&cast_split(
        &s,
        &FAR_AWAY,
        Some(SplitHalf::Left),
        vec![tgt(bears)],
    ));
    assert!(far.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    // Away: the target player chooses which creature goes.
    let away = resolve_top(&cast_split(
        &s,
        &FAR_AWAY,
        Some(SplitHalf::Right),
        vec![Target::Player(P1)],
    ));
    let angel = away.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let away = choose(&away, P1, vec![angel]);
    assert!(away.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(away.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn flesh_blood_exiles_for_counters_then_the_creature_bites() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[FLESH_BLOOD])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[LLANOWAR_ELVES])
            .graveyard(P1, &[SERRA_ANGEL]),
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let flesh = resolve_top(&cast_split(
        &s,
        &FLESH_BLOOD,
        Some(SplitHalf::Left),
        vec![tgt(angel), tgt(bears)],
    ));
    assert!(flesh.find_in_graveyard(P1, &SERRA_ANGEL).is_none());
    assert_eq!(
        flesh
            .object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        4
    );
    // Fused: the counters are there before Blood's damage is worked out.
    let both = resolve_top(&cast_split(
        &s,
        &FLESH_BLOOD,
        None,
        vec![tgt(angel), tgt(bears), tgt(bears), tgt(elves)],
    ));
    assert_eq!(both.power(bears), Some(6));
    assert!(both.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    // Blood needs a creature you control.
    let theirs = cast_split_try(
        &s,
        &FLESH_BLOOD,
        Some(SplitHalf::Right),
        vec![tgt(elves), tgt(elves)],
    );
    assert!(theirs.is_err());
}

fn cast_split_try(
    s: &GameState,
    id: &OracleId,
    half: Option<SplitHalf>,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, id).unwrap();
    let b = GameAction::cast(P0, card)
        .targets(targets)
        .payment(Payment::from_pool());
    let b = match half {
        Some(h) => b.half(h),
        None => b.fused(),
    };
    apply(s, b.build(), &ApplyFlags::NONE)
}

#[test]
fn give_take_adds_three_counters_then_trades_counters_for_cards() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[GIVE_TAKE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST; 6]),
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let give = resolve_top(&cast_split(
        &s,
        &GIVE_TAKE,
        Some(SplitHalf::Left),
        vec![tgt(bears)],
    ));
    assert_eq!(
        give.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        3
    );
    // Take needs no counters on its target: it draws nothing.
    let take = resolve_top(&cast_split(
        &s,
        &GIVE_TAKE,
        Some(SplitHalf::Right),
        vec![tgt(bears)],
    ));
    assert_eq!(take.player(P0).hand.len(), 0);
    // Fused: Give's counters are removed by Take for three cards.
    let both = resolve_top(&cast_split(
        &s,
        &GIVE_TAKE,
        None,
        vec![tgt(bears), tgt(bears)],
    ));
    assert_eq!(
        both.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    assert_eq!(both.player(P0).hand.len(), 3);
}

#[test]
fn profit_loss_pumps_yours_and_shrinks_theirs() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[PROFIT_LOSS])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS]),
    )
    .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let profit = resolve_top(&cast_split(&s, &PROFIT_LOSS, Some(SplitHalf::Left), vec![]));
    assert_eq!(profit.power(mine), Some(3));
    assert_eq!(profit.power(theirs), Some(2));
    let loss = resolve_top(&cast_split(
        &s,
        &PROFIT_LOSS,
        Some(SplitHalf::Right),
        vec![],
    ));
    assert_eq!(loss.power(mine), Some(2));
    assert_eq!(loss.power(theirs), Some(1));
    let both = resolve_top(&cast_split(&s, &PROFIT_LOSS, None, vec![]));
    assert_eq!(both.toughness(mine), Some(3));
    assert_eq!(both.toughness(theirs), Some(1));
}

#[test]
fn protect_serve_pumps_and_shrinks() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[PROTECT_SERVE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS]),
    )
    .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let both = resolve_top(&cast_split(
        &s,
        &PROTECT_SERVE,
        None,
        vec![tgt(mine), tgt(theirs)],
    ));
    assert_eq!((both.power(mine), both.toughness(mine)), (Some(4), Some(6)));
    assert_eq!(both.power(theirs), Some(-4));
    // Fused with one creature as both targets.
    let same = resolve_top(&cast_split(
        &s,
        &PROTECT_SERVE,
        None,
        vec![tgt(mine), tgt(mine)],
    ));
    assert_eq!(
        (same.power(mine), same.toughness(mine)),
        (Some(-2), Some(6))
    );
}

#[test]
fn ready_willing_grants_to_creatures_you_control_and_untaps() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[READY_WILLING])
            .battlefield_tapped(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS]),
    )
    .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ready = resolve_top(&cast_split(
        &s,
        &READY_WILLING,
        Some(SplitHalf::Left),
        vec![],
    ));
    assert!(ready.has_keyword(mine, Keyword::Indestructible));
    assert!(!ready.object(mine).unwrap().tapped);
    assert!(!ready.has_keyword(theirs, Keyword::Indestructible));
    assert!(!ready.has_keyword(mine, Keyword::Deathtouch));
    let willing = resolve_top(&cast_split(
        &s,
        &READY_WILLING,
        Some(SplitHalf::Right),
        vec![],
    ));
    assert!(willing.has_keyword(mine, Keyword::Deathtouch));
    assert!(willing.has_keyword(mine, Keyword::Lifelink));
    assert!(!willing.has_keyword(theirs, Keyword::Lifelink));
    assert!(willing.object(mine).unwrap().tapped);
}

#[test]
fn toil_trouble_draws_and_loses_then_burns_for_cards_in_hand() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[TOIL_TROUBLE])
            .hand(P1, &[FOREST, FOREST, FOREST])
            .library(P1, &[FOREST; 4]),
    )
    .build();
    let toil = resolve_top(&cast_split(
        &s,
        &TOIL_TROUBLE,
        Some(SplitHalf::Left),
        vec![Target::Player(P1)],
    ));
    assert_eq!(toil.player(P1).hand.len(), 5);
    assert_eq!(toil.player(P1).life, 18);
    let trouble = resolve_top(&cast_split(
        &s,
        &TOIL_TROUBLE,
        Some(SplitHalf::Right),
        vec![Target::Player(P1)],
    ));
    assert_eq!(trouble.player(P1).life, 17);
    // Fused: Toil's two cards are in hand when Trouble counts them.
    let both = resolve_top(&cast_split(
        &s,
        &TOIL_TROUBLE,
        None,
        vec![Target::Player(P1), Target::Player(P1)],
    ));
    assert_eq!(both.player(P1).life, 20 - 2 - 5);
}

#[test]
fn turn_burn_makes_a_red_weird_and_deals_two() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[TURN_BURN])
            .battlefield(P1, &[SERRA_ANGEL]),
    )
    .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let turn = resolve_top(&cast_split(
        &s,
        &TURN_BURN,
        Some(SplitHalf::Left),
        vec![tgt(angel)],
    ));
    let c = turn.characteristics(angel).unwrap();
    assert_eq!((c.power, c.toughness), (Some(0), Some(1)));
    assert_eq!(c.colors, vec![Color::Red]);
    assert_eq!(c.subtypes, vec!["Weird".to_string()]);
    assert!(!turn.has_keyword(angel, Keyword::Flying));
    // Fused: Burn then kills the 0/1.
    let both = resolve_top(&cast_split(
        &s,
        &TURN_BURN,
        None,
        vec![tgt(angel), tgt(angel)],
    ));
    assert!(both.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let burn = resolve_top(&cast_split(
        &s,
        &TURN_BURN,
        Some(SplitHalf::Right),
        vec![Target::Player(P1)],
    ));
    assert_eq!(burn.player(P1).life, 18);
}

#[test]
fn wear_tear_destroys_an_artifact_and_an_enchantment() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[WEAR_TEAR])
            .battlefield(P1, &[SOL_RING, GLORIOUS_ANTHEM, GRIZZLY_BEARS]),
    )
    .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let pacifism = s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // Each half takes only its type.
    assert!(cast_split_try(&s, &WEAR_TEAR, Some(SplitHalf::Left), vec![tgt(pacifism)]).is_err());
    assert!(cast_split_try(&s, &WEAR_TEAR, Some(SplitHalf::Right), vec![tgt(ring)]).is_err());
    assert!(cast_split_try(&s, &WEAR_TEAR, Some(SplitHalf::Right), vec![tgt(bears)]).is_err());
    let both = resolve_top(&cast_split(
        &s,
        &WEAR_TEAR,
        None,
        vec![tgt(ring), tgt(pacifism)],
    ));
    assert!(both.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(both.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_none());
    assert!(both.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

// ----- Unleash (rule 702.98) -----

/// Casts `card` from P0's hand (ample black and red mana) and answers its
/// unleash choice: `true` has it enter with a +1/+1 counter. P1 has a
/// Grizzly Bears, and both libraries are full for the turn change.
fn unleash_card(card: &OracleId, counter: bool) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 6)
        .mana(P0, ManaType::Red, 6)
        .library(P0, &[MOUNTAIN; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let s = resolve_top(&cast(&s, P0, card, vec![], Payment::from_pool()));
    assert!(
        matches!(
            s.pending,
            Some(Decision::EnterChoice {
                kind: EnterChoiceKind::Unleash,
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    let s = option(&s, P0, counter as usize);
    let me = s.permanents().find(|o| o.controller == P0).unwrap().id;
    (s, me)
}

#[test]
fn exava_gives_haste_to_other_creatures_with_a_counter() {
    let (s, me) = unleash_card(&EXAVA_RAKDOS_BLOOD_WITCH, true);
    assert!(s.has_keyword(me, Keyword::FirstStrike));
    assert!(s.has_keyword(me, Keyword::Haste));
    assert_eq!((s.power(me), s.toughness(me)), (Some(4), Some(4)));
    let s = Scenario::new()
        .battlefield(
            P0,
            &[EXAVA_RAKDOS_BLOOD_WITCH, GRIZZLY_BEARS, LLANOWAR_ELVES],
        )
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert!(!s.has_keyword(elves, Keyword::Haste));
    assert!(!s.has_keyword(angel, Keyword::Haste), "only your creatures");
}

// ----- Scavenge (rule 702.97) -----

#[test]
fn varolz_gives_creature_cards_in_your_graveyard_scavenge_at_their_mana_cost() {
    // Grizzly Bears costs {1}{G}; its power 2 comes as counters.
    let base = |extra: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[VAROLZ_THE_SCAR_STRIPED, LLANOWAR_ELVES])
            .graveyard(P0, &[GRIZZLY_BEARS, FOREST])
            .graveyard(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Green, 2);
        if !extra {
            sc = sc.mana(P0, ManaType::Black, 0);
        }
        sc.build()
    };
    let s = base(true);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    // A land card, and a creature card in an opponent's graveyard, have none.
    let has_scavenge = |id: ObjectId| {
        s.abilities_of(id)
            .iter()
            .any(|a| matches!(a, Ability::Scavenge(_)))
    };
    assert!(has_scavenge(bears));
    assert!(!has_scavenge(forest));
    assert!(!has_scavenge(angel));
    let i = ability_index(&s, bears, "Scavenge");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bears,
            i,
            vec![Target::Object(elves)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        s.object(elves)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

#[test]
fn varolz_sacrifices_another_creature_to_regenerate() {
    let s = Scenario::new()
        .battlefield(P0, &[VAROLZ_THE_SCAR_STRIPED, LLANOWAR_ELVES])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = s.find_on_battlefield(P0, &VAROLZ_THE_SCAR_STRIPED).unwrap();
    let i = ability_index(&s, me, "Regenerate");
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let pay_with = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    // The sacrifice is of another creature, never itself.
    assert!(activate(&s, P0, me, i, vec![], pay_with(me)).is_err());
    let s = resolve_top(&activate(&s, P0, me, i, vec![], pay_with(elves)).unwrap());
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_none());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(me)],
        Payment::from_pool(),
    ));
    let o = s.object(me).expect("regenerated");
    assert!(o.is_on_battlefield() && o.tapped);
}

// ----- Detain (rule 701.35) -----

/// Whether `who` (one of P1's creatures) is refused as an attacker on P1's
/// next turn.
fn cant_attack(s: &GameState, who: ObjectId) -> bool {
    let s = advance_until(s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    apply(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![AttackDeclaration {
                attacker: who,
                target: AttackTarget::Player(P0),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

#[test]
fn lavinia_has_protection_from_red_and_detains_cheap_nonland_permanents() {
    let s = Scenario::new()
        .hand(P0, &[LAVINIA_OF_THE_TENTH, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 3)
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LAVINIA_OF_THE_TENTH,
        vec![],
        Payment::from_pool(),
    ));
    let me = s.find_on_battlefield(P0, &LAVINIA_OF_THE_TENTH).unwrap();
    // Protection from red: a Lightning Bolt can't target it.
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(me)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(cant_attack(&s, bears));
    // Mana value 5: not detained.
    assert!(!cant_attack(&s, angel));
    let upkeep = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(activate(&upkeep, P1, ring, 0, vec![], Payment::from_pool()).is_err());
}

#[test]
fn goblin_test_pilot_deals_two_damage_to_a_random_target() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_TEST_PILOT])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let me = s.find_on_battlefield(P0, &GOBLIN_TEST_PILOT).unwrap();
    assert!(s.has_keyword(me, Keyword::Flying));
    // The target is chosen by the game, not named.
    let i = ability_index(&s, me, "chosen at random");
    assert!(
        activate(
            &s,
            P0,
            me,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // The Pilot itself is a legal target and dies to 2 damage.
    let pilot_damage = match s.object(me) {
        Some(o) if o.is_on_battlefield() => o.damage,
        _ => 2,
    };
    let dealt = (20 - s.player(P0).life)
        + (20 - s.player(P1).life)
        + s.object(angel).unwrap().damage as i32
        + pilot_damage;
    assert_eq!(dealt, 2, "2 damage to one of the legal targets");
}

#[test]
fn scab_clan_giant_fights_a_random_creature_an_opponent_controls() {
    let s = Scenario::new()
        .hand(P0, &[SCAB_CLAN_GIANT])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[SERRA_ANGEL, LLANOWAR_ELVES])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCAB_CLAN_GIANT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none(), "no target to choose: {:?}", s.pending);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    let giant = s.find_on_battlefield(P0, &SCAB_CLAN_GIANT).unwrap();
    // Exactly one of the opponent's creatures fought it and died; the
    // Giant took its damage; your own Bears was never a candidate.
    let theirs = s.permanents().filter(|o| o.controller == P1).count();
    assert_eq!(theirs, 1);
    assert!(s.object(giant).unwrap().damage >= 1);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

// ----- Gold creatures, spells and enchantments (Dragon's Maze) -----

/// The first permanent `p` controls.
fn only_permanent(s: &GameState, p: PlayerId) -> ObjectId {
    s.permanents().find(|o| o.controller == p).unwrap().id
}

/// Passes priority until a decision is pending (a trigger's targets).
fn pass_until_pending(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        if s.pending.is_some() {
            return s;
        }
        s = act(&s, GameAction::pass(s.priority.expect("priority")));
    }
    panic!("no decision came");
}

#[test]
fn advent_of_the_wurm_makes_a_5_5_trampling_wurm() {
    let s = rich(Scenario::new().hand(P0, &[ADVENT_OF_THE_WURM])).build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ADVENT_OF_THE_WURM,
        vec![],
        Payment::from_pool(),
    ));
    let wurm = only_permanent(&s, P0);
    assert_eq!((s.power(wurm), s.toughness(wurm)), (Some(5), Some(5)));
    assert!(s.has_keyword(wurm, Keyword::Trample));
    assert!(s.characteristics(wurm).unwrap().has_subtype("Wurm"));
}

#[test]
fn armored_wolf_rider_is_a_four_six() {
    let s = Scenario::new()
        .battlefield(P0, &[ARMORED_WOLF_RIDER])
        .build();
    let me = only_permanent(&s, P0);
    assert_eq!((s.power(me), s.toughness(me)), (Some(4), Some(6)));
}

#[test]
fn ascended_lawmage_flies_and_opponents_cant_target_it() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ASCENDED_LAWMAGE, GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let mage = s.find_on_battlefield(P0, &ASCENDED_LAWMAGE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(mage, Keyword::Flying));
    assert_eq!((s.power(mage), s.toughness(mage)), (Some(3), Some(2)));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![tgt(mage)],
            Payment::from_pool()
        )
        .is_err()
    );
    // The same spell at a creature without hexproof is fine.
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![tgt(bears)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

#[test]
fn beetleform_mage_grows_and_flies_once_each_turn() {
    let s = rich(Scenario::new().battlefield(P0, &[BEETLEFORM_MAGE])).build();
    let me = only_permanent(&s, P0);
    let i = ability_index(&s, me, "{G}{U}");
    assert!(!s.has_keyword(me, Keyword::Flying));
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(me), s.toughness(me)), (Some(4), Some(4)));
    assert!(s.has_keyword(me, Keyword::Flying));
    assert!(activate(&s, P0, me, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn blast_of_genius_deals_damage_equal_to_the_discarded_cards_mana_value() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[BLAST_OF_GENIUS])
            .library(P0, &[GRIZZLY_BEARS, FOREST, FOREST, FOREST]),
    )
    .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLAST_OF_GENIUS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    // Discard the Grizzly Bears (mana value 2).
    let b = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.player(P0).hand.len(), 3);
    let after = choose(&s, P0, vec![b]);
    assert_eq!(after.player(P1).life, 18);
    // Discarding a land deals no damage.
    let land = s.find_in_hand(P0, &FOREST).unwrap();
    let after = choose(&s, P0, vec![land]);
    assert_eq!(after.player(P1).life, 20);
}

#[test]
fn blast_of_genius_does_nothing_when_its_target_is_gone() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[BLAST_OF_GENIUS, LIGHTNING_BOLT])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST; 4]),
    )
    .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &BLAST_OF_GENIUS,
        vec![tgt(bears)],
        Payment::from_pool(),
    );
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![tgt(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let s = resolve_top(&s);
    // Fizzled: nothing drawn, nothing discarded.
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P0).library.len(), 4);
}

#[test]
fn blaze_commando_triggers_once_per_damaging_spell() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[BLAZE_COMMANDO])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[PUNISH_THE_ENEMY, LIGHTNING_BOLT, RABID_BITE]),
    )
    .build();
    let tokens = |s: &GameState| count_creatures(s, P0) - 1;
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // One spell, two recipients: one trigger, two tokens.
    let t = cast(
        &s,
        P0,
        &PUNISH_THE_ENEMY,
        vec![Target::Player(P1), tgt(bears)],
        Payment::from_pool(),
    );
    let t = resolve_top(&resolve_top(&t));
    assert_eq!(tokens(&t), 2);
    let token = t
        .permanents()
        .find(|o| o.controller == P0 && o.id != t.find_on_battlefield(P0, &BLAZE_COMMANDO).unwrap())
        .unwrap()
        .id;
    assert!(t.has_keyword(token, Keyword::Haste));
    assert_eq!((t.power(token), t.toughness(token)), (Some(1), Some(1)));
    // A plain burn spell at a creature triggers it as well.
    let b = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![tgt(bears)],
        Payment::from_pool(),
    );
    let b = resolve_top(&resolve_top(&b));
    assert_eq!(tokens(&b), 2);
}

#[test]
fn blaze_commando_ignores_damage_another_object_deals() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[BLAZE_COMMANDO, GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[RABID_BITE]),
    )
    .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RABID_BITE,
        vec![tgt(mine), tgt(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    // Only the Commando and the Bears: no Soldier tokens.
    assert_eq!(count_creatures(&s, P0), 2);
    assert!(s.stack.is_empty());
}

#[test]
fn blood_baron_of_vizkopa_grows_only_at_30_life_against_10_or_less() {
    let build = |mine: i32, theirs: i32| {
        Scenario::new()
            .life(P0, mine)
            .life(P1, theirs)
            .battlefield(P0, &[BLOOD_BARON_OF_VIZKOPA])
            .build()
    };
    let s = build(30, 10);
    let me = only_permanent(&s, P0);
    assert_eq!((s.power(me), s.toughness(me)), (Some(10), Some(10)));
    assert!(s.has_keyword(me, Keyword::Flying));
    assert!(s.has_keyword(me, Keyword::Lifelink));
    for (mine, theirs) in [(29, 10), (30, 11), (20, 5)] {
        let s = build(mine, theirs);
        let me = only_permanent(&s, P0);
        assert_eq!(
            (s.power(me), s.toughness(me)),
            (Some(4), Some(4)),
            "{mine}/{theirs}"
        );
        assert!(!s.has_keyword(me, Keyword::Flying));
    }
}

#[test]
fn blood_baron_of_vizkopa_has_protection_from_white_and_black() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BLOOD_BARON_OF_VIZKOPA])
        .hand(P1, &[DOOM_BLADE, SWORDS_TO_PLOWSHARES, SHOCK])
        .mana(P1, ManaType::Black, 2)
        .mana(P1, ManaType::White, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let me = only_permanent(&s, P0);
    for card in [DOOM_BLADE, SWORDS_TO_PLOWSHARES] {
        assert!(try_cast(&s, P1, &card, vec![tgt(me)], Payment::from_pool()).is_err());
    }
    assert!(try_cast(&s, P1, &SHOCK, vec![tgt(me)], Payment::from_pool()).is_ok());
}

#[test]
fn boros_battleshaper_forces_a_block_and_stops_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BOROS_BATTLESHAPER, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let their_bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // Their Hill Giant must block; their Grizzly Bears can't attack or block.
    let t = pass_until_pending(&s);
    assert!(matches!(t.pending, Some(Decision::TriggerTargets { .. })));
    let t = choose_targets(&t, P0, vec![tgt(giant), tgt(their_bears)]);
    let t = resolve_top(&t);
    let t = advance_until(&t, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let t = attack(&t, P0, &[bears], P1);
    let t = advance_until(&t, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    // No block at all is refused: the Giant must block.
    assert!(
        apply(
            &t,
            GameAction::declare_blockers(P1, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // The Bears can't block.
    assert!(
        apply(
            &t,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: their_bears,
                    attacker: bears
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let t = block(&t, P1, giant, bears);
    assert!(t.pending.is_none() || !matches!(t.pending, Some(Decision::DeclareBlockers { .. })));
}

#[test]
fn boros_battleshaper_forces_an_attack_and_stops_another_creature_attacking() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BOROS_BATTLESHAPER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // Their Hill Giant must attack; their Grizzly Bears can't attack.
    let t = pass_until_pending(&s);
    let t = choose_targets(&t, P0, vec![tgt(giant), tgt(bears)]);
    let t = resolve_top(&t);
    let t = advance_until(&t, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&t, P1, &[], P0).is_err());
    assert!(try_declare_attack(&t, P1, &[bears], P0).is_err());
    assert!(try_declare_attack(&t, P1, &[giant], P0).is_ok());
}

#[test]
fn boros_battleshaper_may_choose_no_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[BOROS_BATTLESHAPER, GRIZZLY_BEARS])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = pass_until_pending(&s);
    let t = choose_targets(&t, P0, vec![Target::Unchosen, Target::Unchosen]);
    let t = resolve_top(&t);
    let t = advance_until(&t, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&t, P0, &[], P1).is_ok());
    assert!(try_declare_attack(&t, P0, &[bears], P1).is_ok());
}

#[test]
fn bred_for_the_hunt_draws_for_combat_damage_by_a_creature_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[BRED_FOR_THE_HUNT, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .library(P0, &[FOREST; 4])
        .unknown_library(P1, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    // A creature without a counter doesn't trigger it.
    let t = hit_unblocked(&s, elves);
    assert!(t.stack.is_empty());
    let t = hit_unblocked(&s, bears);
    assert_eq!(t.stack.len(), 1);
    // "May": decline once, accept once.
    let declined = option(&resolve_top(&t), P0, 0);
    assert_eq!(declined.player(P0).hand.len(), 0);
    let drew = option(&resolve_top(&t), P0, 1);
    assert_eq!(drew.player(P0).hand.len(), 1);
}

#[test]
fn bronzebeak_moa_grows_when_another_creature_you_control_enters() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[BRONZEBEAK_MOA])
            .hand(P0, &[GRIZZLY_BEARS, BRONZEBEAK_MOA]),
    )
    .build();
    let moa = s.find_on_battlefield(P0, &BRONZEBEAK_MOA).unwrap();
    assert_eq!((s.power(moa), s.toughness(moa)), (Some(2), Some(2)));
    let t = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let t = resolve_top(&t);
    assert_eq!((t.power(moa), t.toughness(moa)), (Some(5), Some(5)));
    // A second Moa entering pumps the first one only, not itself.
    let t = resolve_top(&cast(&t, P0, &BRONZEBEAK_MOA, vec![], Payment::from_pool()));
    let t = resolve_top(&t);
    assert_eq!((t.power(moa), t.toughness(moa)), (Some(8), Some(8)));
    let other = t
        .permanents()
        .find(|o| o.card.oracle_id == Some(BRONZEBEAK_MOA) && o.id != moa)
        .unwrap()
        .id;
    assert_eq!((t.power(other), t.toughness(other)), (Some(2), Some(2)));
}

#[test]
fn bronzebeak_moa_ignores_creatures_opponents_control() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BRONZEBEAK_MOA])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let moa = s.find_on_battlefield(P0, &BRONZEBEAK_MOA).unwrap();
    let t = resolve_top(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(t.stack.is_empty());
    assert_eq!((t.power(moa), t.toughness(moa)), (Some(2), Some(2)));
}

#[test]
fn carnage_gladiator_drains_the_controller_of_each_blocker() {
    // P1 blocks P0's attacker: P1 loses 1 life.
    let s = Scenario::new()
        .battlefield(P0, &[CARNAGE_GLADIATOR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P1, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let t = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let t = attack(&t, P0, &[bears], P1);
    let t = advance_until(&t, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let t = block(&t, P1, giant, bears);
    let t = resolve_top(&t);
    assert_eq!(t.player(P1).life, 19);
    assert_eq!(t.player(P0).life, 20);
    // The reverse: P0's creature blocks, so P0 loses 1 life.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CARNAGE_GLADIATOR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let t = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let t = attack(&t, P1, &[giant], P0);
    let t = advance_until(&t, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let t = block(&t, P0, bears, giant);
    let t = resolve_top(&t);
    assert_eq!(t.player(P0).life, 19);
    assert_eq!(t.player(P1).life, 20);
}

#[test]
fn carnage_gladiator_regenerates() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[CARNAGE_GLADIATOR])
            .hand(P0, &[SHOCK]),
    )
    .build();
    let me = only_permanent(&s, P0);
    let i = ability_index(&s, me, "Regenerate");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(&s, P0, &SHOCK, vec![tgt(me)], Payment::from_pool()));
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield(P0, &CARNAGE_GLADIATOR).is_some());
}

#[test]
fn debt_to_the_deathless_drains_twice_x() {
    let s = rich(Scenario::new().hand(P0, &[DEBT_TO_THE_DEATHLESS])).build();
    let t = resolve_top(&cast_x(
        &s,
        P0,
        &DEBT_TO_THE_DEATHLESS,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P1).life, 16);
    assert_eq!(t.player(P0).life, 24);
    let t = resolve_top(&cast_x(
        &s,
        P0,
        &DEBT_TO_THE_DEATHLESS,
        vec![],
        0,
        Payment::from_pool(),
    ));
    assert_eq!((t.player(P0).life, t.player(P1).life), (20, 20));
}

#[test]
fn deputy_of_acquittals_has_flash_and_may_bounce_another_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[DEPUTY_OF_ACQUITTALS, DEPUTY_OF_ACQUITTALS])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // On the opponent's turn: flash.
    let s = act(&s, GameAction::pass(P1));
    let t = cast(&s, P0, &DEPUTY_OF_ACQUITTALS, vec![], Payment::from_pool());
    let t = resolve_top(&t);
    let t = if matches!(t.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&t, P0, vec![tgt(bears)])
    } else {
        t
    };
    let declined = option(&resolve_top(&t), P0, 0);
    assert!(declined.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let bounced = option(&resolve_top(&t), P0, 1);
    assert!(bounced.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(bounced.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        bounced
            .find_on_battlefield(P0, &DEPUTY_OF_ACQUITTALS)
            .is_some()
    );
}

#[test]
fn deputy_of_acquittals_alone_has_no_target() {
    let s = rich(Scenario::new().hand(P0, &[DEPUTY_OF_ACQUITTALS])).build();
    let t = resolve_top(&cast(
        &s,
        P0,
        &DEPUTY_OF_ACQUITTALS,
        vec![],
        Payment::from_pool(),
    ));
    // It can't return itself: the trigger has no target and is removed.
    assert!(t.stack.is_empty());
    assert!(t.find_on_battlefield(P0, &DEPUTY_OF_ACQUITTALS).is_some());
}

#[test]
fn drown_in_filth_mills_four_then_shrinks_by_lands_in_your_graveyard() {
    let build = || {
        rich(
            Scenario::new()
                .hand(P0, &[DROWN_IN_FILTH])
                .battlefield(P1, &[SHIVAN_DRAGON])
                .graveyard(P0, &[FOREST])
                .library(P0, &[FOREST, FOREST, GRIZZLY_BEARS, GRIZZLY_BEARS, FOREST]),
        )
        .build()
    };
    let s = build();
    let dragon = s.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &DROWN_IN_FILTH,
        vec![tgt(dragon)],
        Payment::from_pool(),
    ));
    // The graveyard had one Forest, and the mill adds two: -3/-3.
    assert_eq!(t.player(P0).library.len(), 1);
    assert_eq!((t.power(dragon), t.toughness(dragon)), (Some(2), Some(2)));
    // Enough lands kill a smaller creature.
    let s = Scenario::new()
        .hand(P0, &[DROWN_IN_FILTH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .graveyard(P0, &[FOREST])
        .library(P0, &[FOREST, GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &DROWN_IN_FILTH,
        vec![tgt(bears)],
        Payment::from_pool(),
    ));
    let t = act(&t, GameAction::pass(P0));
    assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

#[test]
fn emmara_tandris_prevents_all_damage_to_your_creature_tokens() {
    let token = || cards::token(&cards::token_ids::SAPROLING).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[EMMARA_TANDRIS])
        .permanent(P0, token())
        .permanent(P1, token())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let mine = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Saproling Token")
        .unwrap()
        .id;
    let theirs = s
        .permanents()
        .find(|o| o.controller == P1 && o.card.name == "Saproling Token")
        .unwrap()
        .id;
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![tgt(mine)],
        Payment::from_pool(),
    ));
    assert!(t.object(mine).is_some(), "my token took no damage");
    let t = resolve_top(&cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![tgt(theirs)],
        Payment::from_pool(),
    ));
    assert!(t.object(theirs).is_none(), "their token died");
    let t = resolve_top(&cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![tgt(bears)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

#[test]
fn feral_animist_adds_its_power_again() {
    let s = rich(Scenario::new().battlefield(P0, &[FERAL_ANIMIST])).build();
    let me = only_permanent(&s, P0);
    let i = ability_index(&s, me, "{3}:");
    let t = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((t.power(me), t.toughness(me)), (Some(4), Some(1)));
    // X is its power as the ability resolves: the second one adds 4.
    let t = resolve_top(&activate(&t, P0, me, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((t.power(me), t.toughness(me)), (Some(8), Some(1)));
}

#[test]
fn feral_animist_with_negative_power_gets_nothing() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[FERAL_ANIMIST])
            .battlefield(
                P1,
                &[
                    HAUNTER_OF_NIGHTVEIL,
                    HAUNTER_OF_NIGHTVEIL,
                    HAUNTER_OF_NIGHTVEIL,
                ],
            ),
    )
    .build();
    let me = s.find_on_battlefield(P0, &FERAL_ANIMIST).unwrap();
    assert_eq!(s.power(me), Some(-1));
    let i = ability_index(&s, me, "{3}:");
    let t = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(t.power(me), Some(-1));
}

#[test]
fn fluxcharger_may_switch_power_and_toughness_when_you_cast_an_instant() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[FLUXCHARGER])
            .hand(P0, &[LIGHTNING_BOLT]),
    )
    .build();
    let me = only_permanent(&s, P0);
    assert!(s.has_keyword(me, Keyword::Flying));
    assert_eq!((s.power(me), s.toughness(me)), (Some(1), Some(5)));
    let c = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let yes = option(&resolve_top(&c), P0, 1);
    assert_eq!((yes.power(me), yes.toughness(me)), (Some(5), Some(1)));
    let no = option(&resolve_top(&c), P0, 0);
    assert_eq!((no.power(me), no.toughness(me)), (Some(1), Some(5)));
}

#[test]
fn gaze_of_granite_destroys_nonland_permanents_up_to_x() {
    let build = || {
        rich(
            Scenario::new()
                .hand(P0, &[GAZE_OF_GRANITE])
                .battlefield(P0, &[LLANOWAR_ELVES, FOREST])
                .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
                .permanent(P1, cards::token(&cards::token_ids::SAPROLING).unwrap()),
        )
        .build()
    };
    let s = build();
    let t = resolve_top(&cast_x(
        &s,
        P0,
        &GAZE_OF_GRANITE,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P0, &LLANOWAR_ELVES).is_none());
    assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(t.find_on_battlefield(P0, &FOREST).is_some());
    // X = 0 kills only the mana value 0 token.
    let t = resolve_top(&cast_x(
        &s,
        P0,
        &GAZE_OF_GRANITE,
        vec![],
        0,
        Payment::from_pool(),
    ));
    assert_eq!(count_creatures(&t, P1), 2);
    assert!(t.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
}

#[test]
fn gleam_of_battle_puts_a_counter_on_each_attacking_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GLEAM_OF_BATTLE, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .unknown_library(P1, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let t = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let t = attack(&t, P0, &[bears], P1);
    assert_eq!(t.stack.len(), 1);
    let t = resolve_top(&t);
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(3), Some(3)));
    assert_eq!((t.power(elves), t.toughness(elves)), (Some(1), Some(1)));
}

#[test]
fn gruul_war_chant_pumps_and_gives_menace_to_your_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[GRUUL_WAR_CHANT, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P1, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(2));
    assert!(!s.has_keyword(bears, Keyword::Menace));
    let t = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let t = attack(&t, P0, &[bears], P1);
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(3), Some(2)));
    assert!(t.has_keyword(bears, Keyword::Menace));
    assert_eq!(t.power(elves), Some(1));
    assert!(!t.has_keyword(elves, Keyword::Menace));
    assert_eq!(t.power(theirs), Some(2));
}

#[test]
fn haunter_of_nightveil_shrinks_opposing_creatures_only() {
    let s = Scenario::new()
        .battlefield(P0, &[HAUNTER_OF_NIGHTVEIL, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(1), Some(2)));
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(2), Some(2)));
    let me = s.find_on_battlefield(P0, &HAUNTER_OF_NIGHTVEIL).unwrap();
    assert_eq!((s.power(me), s.toughness(me)), (Some(3), Some(4)));
}

#[test]
fn jelenn_sphinx_pumps_the_other_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[JELENN_SPHINX, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .unknown_library(P1, 4)
        .build();
    let sphinx = s.find_on_battlefield(P0, &JELENN_SPHINX).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert!(s.has_keyword(sphinx, Keyword::Flying));
    assert!(s.has_keyword(sphinx, Keyword::Vigilance));
    let t = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let t = attack(&t, P0, &[sphinx, bears], P1);
    let t = resolve_top(&t);
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(3), Some(3)));
    assert_eq!((t.power(sphinx), t.toughness(sphinx)), (Some(1), Some(5)));
    assert_eq!((t.power(elves), t.toughness(elves)), (Some(1), Some(1)));
}

#[test]
fn korozda_gorgon_removes_a_counter_from_a_creature_to_shrink_another() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[KOROZDA_GORGON, GRIZZLY_BEARS])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
            .battlefield(P1, &[HILL_GIANT]),
    )
    .build();
    let gorgon = s.find_on_battlefield(P0, &KOROZDA_GORGON).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(gorgon, Keyword::Deathtouch));
    assert_eq!(s.power(bears), Some(3));
    let i = ability_index(&s, gorgon, "Remove a +1/+1");
    let remove = |from: ObjectId| Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            from,
            CounterKind::PlusOnePlusOne,
            1,
        )])],
        ..Payment::from_pool()
    };
    // The cost can only come from a creature with a counter.
    assert!(activate(&s, P0, gorgon, i, vec![tgt(giant)], remove(gorgon)).is_err());
    let t = resolve_top(&activate(&s, P0, gorgon, i, vec![tgt(giant)], remove(bears)).unwrap());
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(2), Some(2)));
    assert_eq!((t.power(giant), t.toughness(giant)), (Some(2), Some(2)));
    // With no counter left, the ability can't be paid.
    assert!(activate(&t, P0, gorgon, i, vec![tgt(giant)], remove(bears)).is_err());
}

/// P0's upkeep trigger from P1's end step, on the stack.
fn to_p0_upkeep(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    })
}

#[test]
fn deadbridge_chant_mills_ten_when_it_enters() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[DEADBRIDGE_CHANT])
            .library(P0, &[FOREST; 12]),
    )
    .build();
    let t = resolve_top(&cast(
        &s,
        P0,
        &DEADBRIDGE_CHANT,
        vec![],
        Payment::from_pool(),
    ));
    let t = resolve_top(&t);
    assert_eq!(t.player(P0).graveyard.len(), 10);
    assert_eq!(t.player(P0).library.len(), 2);
}

#[test]
fn deadbridge_chant_returns_a_random_card_from_your_graveyard() {
    let build = |card: OracleId| {
        Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[DEADBRIDGE_CHANT])
            .graveyard(P0, &[card])
            .unknown_library(P0, 6)
            .unknown_library(P1, 6)
            .build()
    };
    // A creature card enters the battlefield.
    let t = to_p0_upkeep(&build(GRIZZLY_BEARS));
    let t = resolve_top(&t);
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(t.player(P0).graveyard.is_empty());
    // Any other card goes to hand.
    let t = to_p0_upkeep(&build(LIGHTNING_BOLT));
    let t = resolve_top(&t);
    assert!(t.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(t.player(P0).graveyard.is_empty());
    // With an empty graveyard nothing happens.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[DEADBRIDGE_CHANT])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let t = resolve_top(&to_p0_upkeep(&s));
    assert!(
        t.permanents()
            .all(|o| o.card.oracle_id == Some(DEADBRIDGE_CHANT))
    );
}

#[test]
fn krasis_incubation_locks_the_creature_until_it_is_returned_for_counters() {
    let s = rich(
        Scenario::new()
            .attached(P0, &KRASIS_INCUBATION, P1, &LLANOWAR_ELVES)
            .battlefield(P1, &[LLANOWAR_ELVES]),
    )
    .build();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let aura = s.find_on_battlefield(P0, &KRASIS_INCUBATION).unwrap();
    // Enchanted creature can't attack or block.
    let t = to_declare_attackers(
        &Scenario::new()
            .active_player(P1)
            .battlefield(P1, &[LLANOWAR_ELVES])
            .attached(P0, &KRASIS_INCUBATION, P1, &LLANOWAR_ELVES)
            .unknown_library(P0, 4)
            .unknown_library(P1, 4)
            .build(),
    );
    let elves2 = t.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    assert!(try_declare_attack(&t, P1, &[elves2], P0).is_err());
    assert!(try_declare_attack(&t, P1, &[], P0).is_ok());
    // Its activated abilities (mana abilities too) can't be activated.
    assert!(activate_for_mana(&s, P1, elves, 0, Payment::default(), ManaType::Green).is_err());
    // {1}{G}{U}, return the Aura: two +1/+1 counters on the creature.
    let i = ability_index(&s, aura, "Return this Aura");
    let t = resolve_top(&activate(&s, P0, aura, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((t.power(elves), t.toughness(elves)), (Some(3), Some(3)));
    assert!(t.find_in_hand(P0, &KRASIS_INCUBATION).is_some());
    assert!(t.find_on_battlefield(P0, &KRASIS_INCUBATION).is_none());
}

#[test]
fn legions_initiative_buffs_red_and_white_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[LEGIONS_INITIATIVE, HILL_GIANT, SERRA_ANGEL, BLAZE_COMMANDO],
        )
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let pt = |s: &GameState, p: PlayerId, c: &OracleId| {
        let id = s.find_on_battlefield(p, c).unwrap();
        (s.power(id).unwrap(), s.toughness(id).unwrap())
    };
    assert_eq!(pt(&s, P0, &HILL_GIANT), (4, 3));
    assert_eq!(pt(&s, P0, &SERRA_ANGEL), (4, 5));
    assert_eq!(pt(&s, P0, &BLAZE_COMMANDO), (6, 4));
    assert_eq!(pt(&s, P1, &HILL_GIANT), (3, 3));
}

#[test]
fn legions_initiative_exiles_your_creatures_and_returns_them_at_the_next_combat() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[LEGIONS_INITIATIVE, HILL_GIANT, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .unknown_library(P1, 4),
    )
    .build();
    let aura = s.find_on_battlefield(P0, &LEGIONS_INITIATIVE).unwrap();
    let i = ability_index(&s, aura, "Exile this enchantment");
    let t = resolve_top(&activate(&s, P0, aura, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count_creatures(&t, P0), 0);
    assert_eq!(count_creatures(&t, P1), 1);
    assert_eq!(exiled_owned_by(&t, P0).len(), 3);
    // At the beginning of the next combat they return, with haste.
    let t = advance_until(&t, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let t = resolve_top(&t);
    assert_eq!(count_creatures(&t, P0), 2);
    for c in [HILL_GIANT, GRIZZLY_BEARS] {
        let id = t.find_on_battlefield(P0, &c).unwrap();
        assert!(t.has_keyword(id, Keyword::Haste));
    }
    // Only the Initiative itself (exiled as a cost) is left in exile.
    assert_eq!(exiled_owned_by(&t, P0).len(), 1);
}

#[test]
fn master_of_cruelties_attacks_alone_and_sets_the_life_total_to_one() {
    let s = Scenario::new()
        .battlefield(P0, &[MASTER_OF_CRUELTIES, GRIZZLY_BEARS])
        .unknown_library(P1, 4)
        .build();
    let me = s.find_on_battlefield(P0, &MASTER_OF_CRUELTIES).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(me, Keyword::FirstStrike));
    assert!(s.has_keyword(me, Keyword::Deathtouch));
    let t = to_declare_attackers(&s);
    assert!(try_declare_attack(&t, P0, &[me, bears], P1).is_err());
    assert!(try_declare_attack(&t, P0, &[bears], P1).is_ok());
    // Alone and unblocked: life becomes 1, and no combat damage is dealt.
    let t = attack(&t, P0, &[me], P1);
    let t = advance_until(&t, |s| !s.stack.is_empty());
    let t = resolve_top(&t);
    assert_eq!(t.player(P1).life, 1);
    let t = advance_until(&t, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(t.player(P1).life, 1);
}

#[test]
fn master_of_cruelties_does_nothing_when_blocked_or_attacking_a_planeswalker() {
    let blocked = Scenario::new()
        .battlefield(P0, &[MASTER_OF_CRUELTIES])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P1, 4)
        .build();
    let me = blocked
        .find_on_battlefield(P0, &MASTER_OF_CRUELTIES)
        .unwrap();
    let giant = blocked.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let t = attack(&to_declare_attackers(&blocked), P0, &[me], P1);
    let t = to_declare_blockers(&t);
    let t = block(&t, P1, giant, me);
    assert!(t.stack.is_empty());
    assert_eq!(t.player(P1).life, 20);
    // Attacking a planeswalker: no trigger.
    let pw = Scenario::new()
        .battlefield(P0, &[MASTER_OF_CRUELTIES])
        .battlefield(P1, &[GIDEON_CHAMPION_OF_JUSTICE])
        .unknown_library(P1, 4)
        .build();
    let me = pw.find_on_battlefield(P0, &MASTER_OF_CRUELTIES).unwrap();
    let gideon = pw
        .find_on_battlefield(P1, &GIDEON_CHAMPION_OF_JUSTICE)
        .unwrap();
    let t = to_declare_attackers(&pw);
    let t = act(
        &t,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: me,
                target: AttackTarget::Planeswalker(gideon),
            }],
        )
        .build(),
    );
    let t = advance_until(&t, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(t.player(P1).life, 20);
    assert!(
        t.find_on_battlefield(P1, &GIDEON_CHAMPION_OF_JUSTICE)
            .is_some()
    );
}

#[test]
fn maw_of_the_obzedat_sacrifices_a_creature_for_a_team_pump() {
    let s = Scenario::new()
        .battlefield(P0, &[MAW_OF_THE_OBZEDAT, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .build();
    let maw = s.find_on_battlefield(P0, &MAW_OF_THE_OBZEDAT).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = activate(
        &s,
        P0,
        maw,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(elves)],
            ..Payment::default()
        },
    )
    .unwrap();
    let t = resolve_top(&t);
    assert!(t.find_on_battlefield(P0, &LLANOWAR_ELVES).is_none());
    assert_eq!((t.power(maw), t.toughness(maw)), (Some(4), Some(4)));
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(3), Some(3)));
}

#[test]
fn mirko_vosk_mills_until_four_lands_from_the_damaged_player() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRKO_VOSK_MIND_DRINKER])
        .library(
            P1,
            &[
                GRIZZLY_BEARS,
                FOREST,
                GRIZZLY_BEARS,
                FOREST,
                FOREST,
                MOUNTAIN,
                LIGHTNING_BOLT,
                FOREST,
            ],
        )
        .build();
    let me = only_permanent(&s, P0);
    let t = hit_unblocked(&s, me);
    assert_eq!(t.player(P1).life, 18);
    let t = resolve_top(&t);
    // Through the fourth land: six cards; the rest stay.
    assert_eq!(t.player(P1).graveyard.len(), 6);
    assert_eq!(t.player(P1).library.len(), 2);
}

#[test]
fn mirko_vosk_with_fewer_than_four_lands_mills_the_whole_library() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRKO_VOSK_MIND_DRINKER])
        .library(P1, &[GRIZZLY_BEARS, FOREST, LIGHTNING_BOLT, FOREST, FOREST])
        .build();
    let me = only_permanent(&s, P0);
    let t = resolve_top(&hit_unblocked(&s, me));
    assert_eq!(t.player(P1).graveyard.len(), 5);
    assert!(t.player(P1).library.is_empty());
}

#[test]
fn morgue_burst_returns_the_creature_and_deals_damage_equal_to_its_power() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[MORGUE_BURST])
            .graveyard(P0, &[HILL_GIANT]),
    )
    .build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &MORGUE_BURST,
        vec![tgt(giant), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(t.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(t.player(P1).life, 17);
}

#[test]
fn morgue_burst_still_returns_the_card_when_the_damage_target_is_gone() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[MORGUE_BURST, LIGHTNING_BOLT])
            .graveyard(P0, &[HILL_GIANT])
            .battlefield(P1, &[GRIZZLY_BEARS]),
    )
    .build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let t = cast(
        &s,
        P0,
        &MORGUE_BURST,
        vec![tgt(giant), tgt(bears)],
        Payment::from_pool(),
    );
    let t = cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![tgt(bears)],
        Payment::from_pool(),
    );
    let t = resolve_top(&resolve_top(&t));
    assert!(t.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(t.player(P1).life, 20);
    // With the creature card gone instead, nothing is returned or dealt.
    let t = cast(
        &s,
        P0,
        &MORGUE_BURST,
        vec![tgt(giant), Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(t.stack.len(), 1);
}

#[test]
fn nivix_cyclops_pumps_and_may_attack_after_an_instant_or_sorcery() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[NIVIX_CYCLOPS])
            .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
            .unknown_library(P1, 4),
    )
    .build();
    let me = only_permanent(&s, P0);
    assert!(s.has_keyword(me, Keyword::Defender));
    // A creature spell doesn't trigger it.
    let c = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(c.stack.len(), 1);
    let before = to_declare_attackers(&s);
    assert!(try_declare_attack(&before, P0, &[me], P1).is_err());
    let t = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )));
    assert_eq!((t.power(me), t.toughness(me)), (Some(4), Some(4)));
    assert!(t.has_keyword(me, Keyword::Defender));
    let t = to_declare_attackers(&t);
    assert!(try_declare_attack(&t, P0, &[me], P1).is_ok());
}

#[test]
fn obzedats_aid_returns_a_permanent_card_from_your_graveyard() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[OBZEDATS_AID])
            .graveyard(P0, &[HILL_GIANT, FOREST, LIGHTNING_BOLT])
            .graveyard(P1, &[GRIZZLY_BEARS]),
    )
    .build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let theirs = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    for bad in [bolt, theirs] {
        assert!(try_cast(&s, P0, &OBZEDATS_AID, vec![tgt(bad)], Payment::from_pool()).is_err());
    }
    let t = resolve_top(&cast(
        &s,
        P0,
        &OBZEDATS_AID,
        vec![tgt(giant)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let t = resolve_top(&cast(
        &s,
        P0,
        &OBZEDATS_AID,
        vec![tgt(forest)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P0, &FOREST).is_some());
}

#[test]
fn pilfered_plans_mills_the_target_then_you_draw_two() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[PILFERED_PLANS])
            .library(P0, &[FOREST; 4])
            .library(P1, &[MOUNTAIN; 4]),
    )
    .build();
    let t = resolve_top(&cast(
        &s,
        P0,
        &PILFERED_PLANS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P1).graveyard.len(), 2);
    assert_eq!(t.player(P0).hand.len(), 2);
    // Targeting yourself: the milled cards are gone before you draw.
    let t = resolve_top(&cast(
        &s,
        P0,
        &PILFERED_PLANS,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P0).graveyard.len(), 3);
    assert_eq!(t.player(P0).hand.len(), 2);
    assert!(t.player(P0).library.is_empty());
}

#[test]
fn putrefy_destroys_an_artifact_or_creature_that_cant_regenerate() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[PUTREFY, PUTREFY, PUTREFY])
            .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS, CARNAGE_GLADIATOR, FOREST]),
    )
    .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &PUTREFY,
        vec![tgt(ring)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(try_cast(&s, P0, &PUTREFY, vec![tgt(forest)], Payment::from_pool()).is_err());
}

#[test]
fn putrefy_ignores_a_regeneration_shield() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[CARNAGE_GLADIATOR])
        .hand(P0, &[PUTREFY])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P1, ManaType::Black, 1)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::White, 1)
        .build();
    let gladiator = only_permanent(&s, P1);
    let i = ability_index(&s, gladiator, "Regenerate");
    let t = resolve_top(&activate(&s, P1, gladiator, i, vec![], Payment::from_pool()).unwrap());
    let t = act(&t, GameAction::pass(P1));
    let t = resolve_top(&cast(
        &t,
        P0,
        &PUTREFY,
        vec![tgt(gladiator)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &CARNAGE_GLADIATOR).is_none());
}

#[test]
fn ral_zarek_taps_one_permanent_and_untaps_another() {
    let s = Scenario::new()
        .battlefield(P0, &[RAL_ZAREK, GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .build();
    let ral = s.find_on_battlefield(P0, &RAL_ZAREK).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // The two targets must be different permanents.
    assert!(
        activate(
            &s,
            P0,
            ral,
            0,
            vec![tgt(bears), tgt(bears)],
            Payment::default()
        )
        .is_err()
    );
    let t = resolve_top(
        &activate(
            &s,
            P0,
            ral,
            0,
            vec![tgt(bears), tgt(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(t.object(bears).unwrap().tapped);
    assert!(!t.object(giant).unwrap().tapped);
    let loyalty = |s: &GameState| s.object(ral).unwrap().counter(&CounterKind::Loyalty);
    assert_eq!(loyalty(&t), 5);
}

#[test]
fn ral_zarek_deals_three_damage_with_the_minus_two() {
    let s = Scenario::new().battlefield(P0, &[RAL_ZAREK]).build();
    let ral = only_permanent(&s, P0);
    let t = resolve_top(
        &activate(&s, P0, ral, 1, vec![Target::Player(P1)], Payment::default()).unwrap(),
    );
    assert_eq!(t.player(P1).life, 17);
    assert_eq!(t.object(ral).unwrap().counter(&CounterKind::Loyalty), 2);
}

#[test]
fn ral_zarek_ultimate_takes_an_extra_turn_for_each_heads() {
    for seed in [1, 2, 3, 7] {
        let s = Scenario::new()
            .battlefield(P0, &[RAL_ZAREK])
            .counters(P0, &RAL_ZAREK, CounterKind::Loyalty, 3)
            .seed(seed)
            .build();
        let ral = only_permanent(&s, P0);
        let t = resolve_top(&activate(&s, P0, ral, 2, vec![], Payment::default()).unwrap());
        let heads = t
            .log
            .iter()
            .map(|l| l.render())
            .find_map(|l| {
                l.strip_prefix("5 coins flipped: ")
                    .and_then(|r| r.strip_suffix(" heads"))
                    .and_then(|n| n.parse::<usize>().ok())
            })
            .expect("the flips are logged");
        assert!(heads <= 5);
        assert_eq!(t.turn.extra_turns.len(), heads, "seed {seed}");
    }
}

#[test]
fn render_silent_counters_a_spell_and_stops_its_controller_casting_more() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .hand(P0, &[RENDER_SILENT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let t = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    // Control: before Render Silent, P1 could cast a second spell.
    assert!(
        try_cast(
            &t,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_ok()
    );
    let t = act(&t, GameAction::pass(P1));
    let spell = spell_at(&t, 0);
    let t = cast(
        &t,
        P0,
        &RENDER_SILENT,
        vec![tgt(spell)],
        Payment::from_pool(),
    );
    let t = resolve_top(&t);
    assert_eq!(t.player(P0).life, 20);
    // P1 can't cast spells this turn; P0 still can.
    assert!(
        try_cast(
            &t,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = act(&t, GameAction::pass(P1));
    assert!(
        try_cast(
            &t,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

#[test]
fn restore_the_peace_returns_each_creature_that_dealt_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS, PLAINS, ISLAND, ISLAND])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[RESTORE_THE_PEACE])
        .unknown_library(P1, 4)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let lands = [
        s.find_on_battlefield(P0, &PLAINS).unwrap(),
        s.permanents()
            .find(|o| o.controller == P0 && o.card.oracle_id == Some(ISLAND))
            .unwrap()
            .id,
    ];
    let t = hit_unblocked(&s, giant);
    let island2 = t
        .permanents()
        .filter(|o| o.controller == P0 && o.card.oracle_id == Some(ISLAND))
        .map(|o| o.id)
        .nth(1)
        .unwrap();
    let t = resolve_top(&cast(
        &t,
        P0,
        &RESTORE_THE_PEACE,
        vec![],
        Payment::tap(&[lands[0], lands[1], island2]),
    ));
    assert!(t.find_in_hand(P0, &HILL_GIANT).is_some());
    // Creatures that dealt no damage stay, on either side.
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(t.find_on_battlefield(P1, &LLANOWAR_ELVES).is_some());
    // The damage already dealt stays dealt.
    assert_eq!(t.player(P1).life, 17);
}

#[test]
fn rot_farm_skeleton_cant_block() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ROT_FARM_SKELETON])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let skeleton = s.find_on_battlefield(P0, &ROT_FARM_SKELETON).unwrap();
    let t = attack(&to_declare_attackers(&s), P1, &[bears], P0);
    let t = to_declare_blockers(&t);
    assert!(try_declare_blocks(&t, P0, &[(skeleton, bears)]).is_err());
    assert!(try_declare_blocks(&t, P0, &[]).is_ok());
}

#[test]
fn rot_farm_skeleton_returns_from_the_graveyard_by_milling_four() {
    let s = rich(
        Scenario::new()
            .graveyard(P0, &[ROT_FARM_SKELETON])
            .library(P0, &[FOREST; 6]),
    )
    .build();
    let t = activate_from_graveyard(
        &s,
        P0,
        &ROT_FARM_SKELETON,
        "Mill four",
        Payment::from_pool(),
    );
    assert!(t.find_on_battlefield(P0, &ROT_FARM_SKELETON).is_some());
    assert_eq!(t.player(P0).library.len(), 2);
    assert_eq!(t.player(P0).graveyard.len(), 4);
    // Four cards must be there to mill.
    let short = rich(
        Scenario::new()
            .graveyard(P0, &[ROT_FARM_SKELETON])
            .library(P0, &[FOREST; 3]),
    )
    .build();
    let gy = short.find_in_graveyard(P0, &ROT_FARM_SKELETON).unwrap();
    let i = ability_index(&short, gy, "Mill four");
    assert!(activate(&short, P0, gy, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn rot_farm_skeleton_only_returns_at_sorcery_speed() {
    let s = Scenario::new()
        .active_player(P1)
        .graveyard(P0, &[ROT_FARM_SKELETON])
        .library(P0, &[FOREST; 6])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    // The opponent's turn: P0 has priority only after P1 passes.
    let s = act(&s, GameAction::pass(P1));
    let gy = s.find_in_graveyard(P0, &ROT_FARM_SKELETON).unwrap();
    let i = ability_index(&s, gy, "Mill four");
    assert!(activate(&s, P0, gy, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn ruric_thar_attacks_each_combat_and_burns_noncreature_casters() {
    let s = Scenario::new()
        .battlefield(P0, &[RURIC_THAR_THE_UNBOWED])
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P1, 4)
        .build();
    let me = only_permanent(&s, P0);
    assert!(s.has_keyword(me, Keyword::Reach));
    assert!(s.has_keyword(me, Keyword::Vigilance));
    assert_eq!((s.power(me), s.toughness(me)), (Some(6), Some(6)));
    // A creature spell doesn't trigger it; a noncreature one hits the caster.
    let c = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(c.stack.len(), 1);
    let b = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let b = resolve_top(&b);
    assert_eq!(b.player(P0).life, 14);
    let b = resolve_top(&b);
    assert_eq!(b.player(P1).life, 17);
    // It must attack.
    let t = to_declare_attackers(&s);
    assert!(try_declare_attack(&t, P0, &[], P1).is_err());
    assert!(try_declare_attack(&t, P0, &[me], P1).is_ok());
}

#[test]
fn ruric_thar_burns_an_opponent_casting_a_noncreature_spell_too() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RURIC_THAR_THE_UNBOWED])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let me = only_permanent(&s, P0);
    let t = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![tgt(me)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P1).life, 14);
    assert_eq!(t.player(P0).life, 20);
}

#[test]
fn savageborn_hydra_enters_with_x_counters_and_grows_at_sorcery_speed() {
    let s = rich(Scenario::new().hand(P0, &[SAVAGEBORN_HYDRA])).build();
    let t = resolve_top(&cast_x(
        &s,
        P0,
        &SAVAGEBORN_HYDRA,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let me = only_permanent(&t, P0);
    assert!(t.has_keyword(me, Keyword::DoubleStrike));
    assert_eq!((t.power(me), t.toughness(me)), (Some(3), Some(3)));
    let i = ability_index(&t, me, "{1}{R/G}");
    // Hybrid mana: red or green pays it.
    let green = Scenario::new()
        .battlefield(P0, &[SAVAGEBORN_HYDRA])
        .counters(P0, &SAVAGEBORN_HYDRA, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let me2 = only_permanent(&green, P0);
    let g = resolve_top(&activate(&green, P0, me2, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((g.power(me2), g.toughness(me2)), (Some(2), Some(2)));
    let t = resolve_top(&activate(&t, P0, me, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((t.power(me), t.toughness(me)), (Some(4), Some(4)));
}

#[test]
fn savageborn_hydra_with_x_zero_dies() {
    let s = rich(Scenario::new().hand(P0, &[SAVAGEBORN_HYDRA])).build();
    let t = resolve_top(&cast_x(
        &s,
        P0,
        &SAVAGEBORN_HYDRA,
        vec![],
        0,
        Payment::from_pool(),
    ));
    let t = act(&t, GameAction::pass(P0));
    assert!(t.find_on_battlefield(P0, &SAVAGEBORN_HYDRA).is_none());
}

#[test]
fn showstopper_gives_creatures_you_control_a_dies_trigger() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[SHOWSTOPPER, LIGHTNING_BOLT, LLANOWAR_ELVES]),
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let t = resolve_top(&cast(&s, P0, &SHOWSTOPPER, vec![], Payment::from_pool()));
    // Kill my own Bears: it deals 2 damage to a creature an opponent controls.
    let t = cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![tgt(bears)],
        Payment::from_pool(),
    );
    let t = resolve_top(&t);
    let t = if matches!(t.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&t, P0, vec![tgt(giant)])
    } else {
        t
    };
    assert_eq!(t.stack.len(), 1);
    let t = resolve_top(&t);
    assert_eq!(t.object(giant).unwrap().damage, 2);
    // A creature that enters after it resolved doesn't have the ability.
    let t = resolve_top(&cast(&t, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool()));
    let elves = t.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert!(
        t.abilities_of(elves)
            .iter()
            .all(|a| !matches!(a, Ability::Triggered(_)))
    );
}

#[test]
fn sin_collector_exiles_an_instant_or_sorcery_from_the_opponents_hand() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[SIN_COLLECTOR])
            .hand(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS, FOREST]),
    )
    .build();
    let t = resolve_top(&cast(&s, P0, &SIN_COLLECTOR, vec![], Payment::from_pool()));
    let t = if matches!(t.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&t, P0, vec![Target::Player(P1)])
    } else {
        t
    };
    let t = resolve_top(&t);
    let bolt = t
        .player(P1)
        .hand
        .iter()
        .copied()
        .find(|&c| t.object(c).unwrap().card.oracle_id == Some(LIGHTNING_BOLT));
    // Only the instant was a legal choice, so it's exiled.
    let t = if let Some(Decision::EffectChoice { .. }) = &t.pending {
        choose(&t, P0, vec![bolt.unwrap()])
    } else {
        t
    };
    assert!(t.find_in_hand(P1, &LIGHTNING_BOLT).is_none());
    assert_eq!(t.player(P1).hand.len(), 2);
    assert_eq!(exiled_owned_by(&t, P1).len(), 1);
}

#[test]
fn sin_collector_with_no_instant_or_sorcery_exiles_nothing() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[SIN_COLLECTOR])
            .hand(P1, &[GRIZZLY_BEARS, FOREST]),
    )
    .build();
    let t = resolve_top(&cast(&s, P0, &SIN_COLLECTOR, vec![], Payment::from_pool()));
    let t = if matches!(t.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&t, P0, vec![Target::Player(P1)])
    } else {
        t
    };
    let t = resolve_top(&t);
    assert_eq!(t.player(P1).hand.len(), 2);
    assert!(exiled_owned_by(&t, P1).is_empty());
}

#[test]
fn sire_of_insanity_makes_each_player_discard_their_hand_at_each_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[SIRE_OF_INSANITY])
        .hand(P0, &[FOREST, FOREST])
        .hand(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .build();
    let t = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let t = resolve_top(&t);
    assert!(t.player(P0).hand.is_empty());
    assert!(t.player(P1).hand.is_empty());
    assert_eq!(t.player(P0).graveyard.len(), 2);
}

#[test]
fn species_gorger_returns_a_creature_you_control_each_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[SPECIES_GORGER])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let t = to_p0_upkeep(&s);
    let t = resolve_top(&t);
    // Its only creature is itself.
    assert!(t.find_on_battlefield(P0, &SPECIES_GORGER).is_none());
    assert!(t.find_in_hand(P0, &SPECIES_GORGER).is_some());
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[SPECIES_GORGER, GRIZZLY_BEARS])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let t = resolve_top(&to_p0_upkeep(&s));
    let gorger = t.find_on_battlefield(P0, &SPECIES_GORGER);
    // Either one may be chosen: the choice is the controller's.
    if let Some(Decision::EffectChoice { .. }) = &t.pending {
        let t = choose(&t, P0, vec![gorger.unwrap()]);
        assert!(t.find_in_hand(P0, &SPECIES_GORGER).is_some());
        assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    } else {
        panic!("a choice was expected, got {:?}", t.pending);
    }
}

#[test]
fn spike_jester_has_haste() {
    let s = Scenario::new().battlefield(P0, &[SPIKE_JESTER]).build();
    let me = only_permanent(&s, P0);
    assert!(s.has_keyword(me, Keyword::Haste));
    assert_eq!((s.power(me), s.toughness(me)), (Some(3), Some(1)));
}

#[test]
fn tajic_is_indestructible_and_battalion_gives_plus_five() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                TAJIC_BLADE_OF_THE_LEGION,
                GRIZZLY_BEARS,
                LLANOWAR_ELVES,
                HILL_GIANT,
            ],
        )
        .unknown_library(P1, 4)
        .build();
    let tajic = s
        .find_on_battlefield(P0, &TAJIC_BLADE_OF_THE_LEGION)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(tajic, Keyword::Indestructible));
    let t = to_declare_attackers(&s);
    // With two other attackers: +5/+5.
    let two = attack(&t, P0, &[tajic, bears, elves], P1);
    assert_eq!(two.stack.len(), 1);
    let two = resolve_top(&two);
    assert_eq!((two.power(tajic), two.toughness(tajic)), (Some(7), Some(7)));
    // With only one other attacker: nothing.
    let one = attack(&t, P0, &[tajic, giant], P1);
    assert!(one.stack.is_empty());
    assert_eq!(one.power(tajic), Some(2));
}

#[test]
fn tajic_survives_lethal_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[TAJIC_BLADE_OF_THE_LEGION])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let tajic = only_permanent(&s, P0);
    let t = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![tgt(tajic)],
        Payment::from_pool(),
    ));
    assert!(
        t.find_on_battlefield(P0, &TAJIC_BLADE_OF_THE_LEGION)
            .is_some()
    );
}

#[test]
fn teysa_destroys_creatures_that_damage_you_and_makes_a_spirit() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TEYSA_ENVOY_OF_GHOSTS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let teysa = s.find_on_battlefield(P0, &TEYSA_ENVOY_OF_GHOSTS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(teysa, Keyword::Vigilance));
    let t = attack(&to_declare_attackers(&s), P1, &[giant], P0);
    let t = to_declare_blockers(&t);
    // Teysa's protection from creatures doesn't stop her blocking, but she
    // doesn't here; the unblocked Giant deals damage to P0.
    let t = act(&t, GameAction::declare_blockers(P0, vec![]).build());
    let t = advance_until(&t, |s| !s.stack.is_empty());
    let t = resolve_top(&t);
    assert_eq!(t.player(P0).life, 17);
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let spirit = t
        .permanents()
        .find(|o| o.controller == P0 && o.card.name.contains("Spirit"))
        .unwrap()
        .id;
    assert!(t.has_keyword(spirit, Keyword::Flying));
    assert_eq!((t.power(spirit), t.toughness(spirit)), (Some(1), Some(1)));
}

#[test]
fn teysa_has_protection_from_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[TEYSA_ENVOY_OF_GHOSTS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P1, 4)
        .build();
    let teysa = s.find_on_battlefield(P0, &TEYSA_ENVOY_OF_GHOSTS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // She can't be blocked by creatures.
    let t = attack(&to_declare_attackers(&s), P0, &[teysa], P1);
    let t = to_declare_blockers(&t);
    assert!(try_declare_blocks(&t, P1, &[(giant, teysa)]).is_err());
}

#[test]
fn teysa_makes_a_spirit_even_when_the_creature_isnt_destroyed() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TEYSA_ENVOY_OF_GHOSTS])
        .battlefield(P1, &[TAJIC_BLADE_OF_THE_LEGION])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let tajic = s
        .find_on_battlefield(P1, &TAJIC_BLADE_OF_THE_LEGION)
        .unwrap();
    let t = attack(&to_declare_attackers(&s), P1, &[tajic], P0);
    let t = to_declare_blockers(&t);
    let t = act(&t, GameAction::declare_blockers(P0, vec![]).build());
    let t = advance_until(&t, |s| !s.stack.is_empty());
    let t = resolve_top(&t);
    assert!(
        t.find_on_battlefield(P1, &TAJIC_BLADE_OF_THE_LEGION)
            .is_some()
    );
    assert_eq!(count_creatures(&t, P0), 2);
}

#[test]
fn tithe_drinker_has_lifelink_and_extort() {
    let s = Scenario::new()
        .battlefield(P0, &[TITHE_DRINKER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let me = only_permanent(&s, P0);
    assert!(s.has_keyword(me, Keyword::Lifelink));
    let t = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // Pay the {W/B}: each opponent loses 1 and you gain that much.
    let paid = pay(&resolve_top(&t), P0, Some(Payment::from_pool()));
    assert_eq!((paid.player(P0).life, paid.player(P1).life), (21, 19));
    let declined = pay(&resolve_top(&t), P0, None);
    assert_eq!(
        (declined.player(P0).life, declined.player(P1).life),
        (20, 20)
    );
}

#[test]
fn trostanis_summoner_makes_three_tokens() {
    let s = rich(Scenario::new().hand(P0, &[TROSTANIS_SUMMONER])).build();
    let t = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &TROSTANIS_SUMMONER,
        vec![],
        Payment::from_pool(),
    )));
    let mut sizes: Vec<_> = t
        .creatures_controlled_by(P0)
        .into_iter()
        .map(|c| (t.power(c).unwrap(), t.toughness(c).unwrap()))
        .collect();
    sizes.sort();
    assert_eq!(sizes, vec![(1, 1), (2, 2), (3, 3), (4, 4)]);
    let rhino = t
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Rhino Token")
        .unwrap()
        .id;
    assert!(t.has_keyword(rhino, Keyword::Trample));
    let knight = t
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Knight Token")
        .unwrap()
        .id;
    assert!(t.has_keyword(knight, Keyword::Vigilance));
}

#[test]
fn viashino_firstblade_enters_as_a_four_four_until_end_of_turn() {
    let s = rich(Scenario::new().hand(P0, &[VIASHINO_FIRSTBLADE])).build();
    let t = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &VIASHINO_FIRSTBLADE,
        vec![],
        Payment::from_pool(),
    )));
    let me = only_permanent(&t, P0);
    assert!(t.has_keyword(me, Keyword::Haste));
    assert_eq!((t.power(me), t.toughness(me)), (Some(4), Some(4)));
}

#[test]
fn voice_of_resurgence_makes_elementals_on_opponents_spells_in_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[VOICE_OF_RESURGENCE])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    // My own spell on my turn: nothing.
    let mine = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(mine.stack.len(), 1);
    // The opponent's spell during my turn: a token, with its characteristic
    // power and toughness equal to my creature count.
    let s = act(&s, GameAction::pass(P0));
    let t = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(t.stack.len(), 2);
    let t = resolve_top(&t);
    let elemental = t
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Elemental Token")
        .unwrap()
        .id;
    assert_eq!(
        (t.power(elemental), t.toughness(elemental)),
        (Some(2), Some(2))
    );
    // The trigger resolved before the spell that caused it.
    assert_eq!(t.stack.len(), 1);
    assert_eq!(t.player(P0).life, 20);
}

#[test]
fn voice_of_resurgence_ignores_opponents_spells_in_their_own_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VOICE_OF_RESURGENCE])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let t = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(t.stack.len(), 1);
}

#[test]
fn voice_of_resurgence_leaves_an_elemental_when_it_dies() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[VOICE_OF_RESURGENCE])
            .hand(P0, &[LIGHTNING_BOLT]),
    )
    .build();
    let me = only_permanent(&s, P0);
    let t = cast(&s, P0, &LIGHTNING_BOLT, vec![tgt(me)], Payment::from_pool());
    let t = resolve_top(&t);
    assert!(t.find_on_battlefield(P0, &VOICE_OF_RESURGENCE).is_none());
    let t = resolve_top(&t);
    let elemental = only_permanent(&t, P0);
    assert_eq!(
        (t.power(elemental), t.toughness(elemental)),
        (Some(1), Some(1))
    );
}

#[test]
fn vorel_doubles_every_kind_of_counter_on_an_artifact_creature_or_land() {
    let charge = CounterKind::Named("charge".into());
    let s = rich(
        Scenario::new()
            .battlefield(
                P0,
                &[VOREL_OF_THE_HULL_CLADE, GRIZZLY_BEARS, FOREST, SOL_RING],
            )
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 3)
            .counters(P0, &GRIZZLY_BEARS, charge.clone(), 1)
            .counters(P0, &FOREST, charge.clone(), 2),
    )
    .build();
    let vorel = s.find_on_battlefield(P0, &VOREL_OF_THE_HULL_CLADE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let t =
        resolve_top(&activate(&s, P0, vorel, 0, vec![tgt(bears)], Payment::from_pool()).unwrap());
    assert_eq!(
        t.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        6
    );
    assert_eq!(t.object(bears).unwrap().counter(&charge), 2);
    assert!(t.object(vorel).unwrap().tapped);
    let t =
        resolve_top(&activate(&s, P0, vorel, 0, vec![tgt(forest)], Payment::from_pool()).unwrap());
    assert_eq!(t.object(forest).unwrap().counter(&charge), 4);
    assert!(activate(&s, P0, vorel, 0, vec![tgt(ring)], Payment::from_pool()).is_ok());
    // Only artifacts, creatures and lands: not Vorel's controller.
    assert!(
        activate(
            &s,
            P0,
            vorel,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn warleaders_helix_deals_four_and_gains_four() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[WARLEADERS_HELIX])
            .battlefield(P1, &[HILL_GIANT]),
    )
    .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &WARLEADERS_HELIX,
        vec![tgt(giant)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(t.player(P0).life, 24);
    let t = resolve_top(&cast(
        &s,
        P0,
        &WARLEADERS_HELIX,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!((t.player(P0).life, t.player(P1).life), (24, 16));
}

#[test]
fn warleaders_helix_does_nothing_when_its_target_is_illegal() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[WARLEADERS_HELIX, LIGHTNING_BOLT])
            .battlefield(P1, &[GRIZZLY_BEARS]),
    )
    .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let t = cast(
        &s,
        P0,
        &WARLEADERS_HELIX,
        vec![tgt(bears)],
        Payment::from_pool(),
    );
    let t = cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![tgt(bears)],
        Payment::from_pool(),
    );
    let t = resolve_top(&resolve_top(&t));
    assert_eq!(t.player(P0).life, 20);
}

#[test]
fn warped_physique_uses_the_hand_size_as_it_resolves() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[WARPED_PHYSIQUE, FOREST, FOREST, FOREST])
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS]),
    )
    .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // Three cards remain in hand once it's on the stack: +3/-3.
    let t = resolve_top(&cast(
        &s,
        P0,
        &WARPED_PHYSIQUE,
        vec![tgt(bears)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let s2 = rich(
        Scenario::new()
            .hand(P0, &[WARPED_PHYSIQUE, FOREST])
            .battlefield(P1, &[HILL_GIANT]),
    )
    .build();
    let t = resolve_top(&cast(
        &s2,
        P0,
        &WARPED_PHYSIQUE,
        vec![tgt(giant)],
        Payment::from_pool(),
    ));
    assert_eq!((t.power(giant), t.toughness(giant)), (Some(4), Some(2)));
    // The effect doesn't change when the hand does.
    let t = resolve_top(&t);
    assert_eq!((t.power(giant), t.toughness(giant)), (Some(4), Some(2)));
}

#[test]
fn woodlot_crawler_has_forestwalk_and_protection_from_green() {
    let s = Scenario::new()
        .battlefield(P0, &[WOODLOT_CRAWLER])
        .battlefield(P1, &[FOREST, GRIZZLY_BEARS])
        .unknown_library(P1, 4)
        .build();
    let crawler = s.find_on_battlefield(P0, &WOODLOT_CRAWLER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // Forestwalk: can't be blocked while the defender controls a Forest.
    let t = attack(&to_declare_attackers(&s), P0, &[crawler], P1);
    let t = to_declare_blockers(&t);
    assert!(try_declare_blocks(&t, P1, &[(bears, crawler)]).is_err());
    // Without a Forest it can be blocked, but not by a green creature.
    let s = Scenario::new()
        .battlefield(P0, &[WOODLOT_CRAWLER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P1, 4)
        .build();
    let crawler = s.find_on_battlefield(P0, &WOODLOT_CRAWLER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let t = attack(&to_declare_attackers(&s), P0, &[crawler], P1);
    let t = to_declare_blockers(&t);
    assert!(try_declare_blocks(&t, P1, &[(bears, crawler)]).is_err());
    assert!(try_declare_blocks(&t, P1, &[(giant, crawler)]).is_ok());
}

#[test]
fn woodlot_crawler_cant_be_targeted_by_green_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[WOODLOT_CRAWLER])
        .hand(P0, &[GIANT_GROWTH, SHOCK])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let crawler = only_permanent(&s, P0);
    assert!(
        try_cast(
            &s,
            P0,
            &GIANT_GROWTH,
            vec![tgt(crawler)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(try_cast(&s, P0, &SHOCK, vec![tgt(crawler)], Payment::from_pool()).is_ok());
}

#[test]
fn zhur_taa_ancient_doubles_mana_from_every_players_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[ZHUR_TAA_ANCIENT, FOREST, MOUNTAIN])
        .battlefield(P1, &[FOREST])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let t = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    let t = if t.stack.is_empty() {
        t
    } else {
        resolve_top(&t)
    };
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Green), 2);
    let t = activate(&t, P0, mountain, 0, vec![], Payment::default()).unwrap();
    let t = if t.stack.is_empty() {
        t
    } else {
        resolve_top(&t)
    };
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Red), 2);
    // The opponent's lands: that player adds the extra mana.
    let u = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ZHUR_TAA_ANCIENT])
        .battlefield(P1, &[FOREST])
        .build();
    let theirs = u.find_on_battlefield(P1, &FOREST).unwrap();
    let u = activate(&u, P1, theirs, 0, vec![], Payment::default()).unwrap();
    let u = if u.stack.is_empty() {
        u
    } else {
        resolve_top(&u)
    };
    assert_eq!(u.player(P1).mana_pool.get(ManaType::Green), 2);
    assert_eq!(u.player(P0).mana_pool.get(ManaType::Green), 0);
}

#[test]
fn zhur_taa_druid_taps_for_green_and_pings_each_opponent() {
    let s = Scenario::new().battlefield(P0, &[ZHUR_TAA_DRUID]).build();
    let me = only_permanent(&s, P0);
    let i = s
        .abilities_of(me)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let t = activate(&s, P0, me, i, vec![], Payment::default()).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Green), 1);
    // The trigger isn't a mana ability: it uses the stack.
    assert_eq!(t.stack.len(), 1);
    assert_eq!(t.player(P1).life, 20);
    let t = resolve_top(&t);
    assert_eq!(t.player(P1).life, 19);
    assert_eq!(t.player(P0).life, 20);
}

/// P1's turn, in its draw step with the turn's draw done and P1 holding
/// priority; P1 has an Island and `hand`.
fn p1_draw_step(hand: &[OracleId], notion_thief: bool) -> GameState {
    let sc = Scenario::new()
        .active_player(P1)
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P1, &[ISLAND])
        .hand(P1, hand)
        .unknown_library(P0, 12)
        .unknown_library(P1, 12);
    let sc = if notion_thief {
        sc.battlefield(P0, &[NOTION_THIEF])
    } else {
        sc
    };
    let s = sc.build();
    advance_until(&s, |s| s.turn.step == Step::Draw && s.priority == Some(P1))
}

#[test]
fn notion_thief_has_flash_and_lets_each_opponent_draw_the_first_card_in_their_draw_step() {
    let s = p1_draw_step(&[], true);
    let thief = s.find_on_battlefield(P0, &NOTION_THIEF).unwrap();
    assert!(s.has_keyword(thief, Keyword::Flash));
    assert_eq!((s.power(thief), s.toughness(thief)), (Some(3), Some(1)));
    // The draw-step draw happened as usual.
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P0).hand.len(), 0);
}

#[test]
fn notion_thief_steals_the_other_draws_of_an_opponent_even_in_their_draw_step() {
    let s = p1_draw_step(&[ANCESTRAL_RECALL], true);
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let (h1, h0) = (s.player(P1).hand.len(), s.player(P0).hand.len());
    let t = resolve_top(&cast(
        &s,
        P1,
        &ANCESTRAL_RECALL,
        vec![Target::Player(P1)],
        Payment::tap(&[island]),
    ));
    // Three draws replaced: P0 draws three, P1 none (Recall left the hand).
    assert_eq!(t.player(P1).hand.len(), h1 - 1);
    assert_eq!(t.player(P0).hand.len(), h0 + 3);
}

#[test]
fn notion_thief_without_it_the_same_spell_draws_for_the_caster() {
    let s = p1_draw_step(&[ANCESTRAL_RECALL], false);
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let h1 = s.player(P1).hand.len();
    let t = resolve_top(&cast(
        &s,
        P1,
        &ANCESTRAL_RECALL,
        vec![Target::Player(P1)],
        Payment::tap(&[island]),
    ));
    assert_eq!(t.player(P1).hand.len(), h1 + 2);
}

#[test]
fn notion_thief_replaces_every_draw_an_opponent_makes_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[NOTION_THIEF])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[ANCESTRAL_RECALL])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let t = resolve_top(&cast(
        &s,
        P1,
        &ANCESTRAL_RECALL,
        vec![Target::Player(P1)],
        Payment::tap(&[island]),
    ));
    assert_eq!(t.player(P1).hand.len(), 0);
    assert_eq!(t.player(P0).hand.len(), 3);
}

#[test]
fn notion_thief_doesnt_replace_your_own_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[NOTION_THIEF, ISLAND])
        .hand(P0, &[ANCESTRAL_RECALL])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &ANCESTRAL_RECALL,
        vec![Target::Player(P0)],
        Payment::tap(&[island]),
    ));
    assert_eq!(t.player(P0).hand.len(), 3);
}

#[test]
fn notion_thief_leaves_the_rest_of_the_opponents_spell_alone() {
    // Brainstorm: P1's three draws go to P0, but P1 still puts two cards
    // from their hand back.
    let s = Scenario::new()
        .battlefield(P0, &[NOTION_THIEF])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[BRAINSTORM, FOREST, MOUNTAIN, GRIZZLY_BEARS])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let t = resolve_top(&cast(&s, P1, &BRAINSTORM, vec![], Payment::tap(&[island])));
    assert_eq!(t.player(P0).hand.len(), 3);
    let two = t.player(P1).hand[..2].to_vec();
    let t = choose(&t, P1, two.clone());
    // Then the order they go back in.
    let t = choose(&t, P1, two);
    assert_eq!(t.player(P1).hand.len(), 1);
    assert_eq!(t.player(P1).library.len(), 10);
}

#[test]
fn melek_reveals_the_top_card_and_casts_instants_and_sorceries_from_it() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[MELEK_IZZET_PARAGON])
            .library(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS, FOREST]),
    )
    .build();
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let t = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    // Cast from the library: its copy goes on the stack above it.
    assert_eq!(t.stack.len(), 2);
    let t = resolve_stack_choosing(&t, Target::Player(P1));
    assert_eq!(t.player(P1).life, 14);
    // A creature card on top can't be cast from there.
    let bears = find_in_library(&t, P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&t, P0, bears, vec![], Payment::from_pool()).is_err());
}

/// Resolves everything on the stack; a choice of new targets for a copy
/// keeps `target`.
fn resolve_stack_choosing(s: &GameState, target: Target) -> GameState {
    let mut s = s.clone();
    for _ in 0..20 {
        if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            s = choose_targets(&s, P0, vec![target]);
        } else if s.stack.is_empty() {
            return s;
        } else {
            s = resolve_top(&s);
        }
    }
    panic!("the stack never emptied: {:?}", s.pending);
}

#[test]
fn melek_copies_only_spells_cast_from_the_library() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[MELEK_IZZET_PARAGON])
            .hand(P0, &[LIGHTNING_BOLT])
            .library(P0, &[FOREST; 3]),
    )
    .build();
    let t = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(t.stack.len(), 1);
}

#[test]
fn melek_may_give_the_copy_new_targets() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[MELEK_IZZET_PARAGON])
            .battlefield(P1, &[HILL_GIANT])
            .library(P0, &[LIGHTNING_BOLT, FOREST]),
    )
    .build();
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let t = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let t = resolve_stack_choosing(&t, tgt(giant));
    // The copy hit the Giant (3 damage kills it); the original hit P1.
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(t.player(P1).life, 17);
}

#[test]
fn plasm_capture_counters_and_adds_mana_at_your_next_first_main_phase() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[HILL_GIANT])
        .hand(P0, &[PLASM_CAPTURE])
        .mana(P1, ManaType::Red, 4)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let t = cast(&s, P1, &HILL_GIANT, vec![], Payment::from_pool());
    let t = act(&t, GameAction::pass(P1));
    let spell = spell_at(&t, 0);
    let t = resolve_top(&cast(
        &t,
        P0,
        &PLASM_CAPTURE,
        vec![tgt(spell)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    // At the beginning of P0's next precombat main phase: four mana.
    let mut t = advance_until(&t, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    t = resolve_top(&t);
    // The mana may be any combination of colors: answer each choice.
    let mut guard = 0;
    while t.pending.is_some() && guard < 10 {
        t = option(&t, P0, 0);
        guard += 1;
    }
    assert_eq!(t.player(P0).mana_pool.total(), 4);
}

#[test]
fn progenitor_mimic_enters_as_a_copy_with_the_upkeep_ability() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[PROGENITOR_MIMIC])
            .battlefield(P1, &[SERRA_ANGEL]),
    )
    .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &PROGENITOR_MIMIC,
        vec![],
        Payment::from_pool(),
    ));
    let t = choose(&t, P0, vec![angel]);
    let copy = t.find_on_battlefield(P0, &SERRA_ANGEL).expect("a copy");
    assert!(t.has_keyword(copy, Keyword::Flying));
    assert_eq!((t.power(copy), t.toughness(copy)), (Some(4), Some(4)));
    assert!(
        t.abilities_of(copy)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(_)))
    );
}

#[test]
fn progenitor_mimic_makes_a_token_copy_each_upkeep_but_the_token_doesnt() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[PROGENITOR_MIMIC])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .unknown_library(P0, 8)
            .unknown_library(P1, 8),
    )
    .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &PROGENITOR_MIMIC,
        vec![],
        Payment::from_pool(),
    ));
    let t = choose(&t, P0, vec![bears]);
    // Run to P0's next upkeep.
    let t = advance_until(&t, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End
    });
    let t = advance_until(&t, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    assert_eq!(t.stack.len(), 1);
    let t = resolve_top(&t);
    let copies: Vec<_> = t
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Grizzly Bears")
        .collect();
    assert_eq!(copies.len(), 2);
    assert_eq!(copies.iter().filter(|o| o.card.is_token).count(), 1);
    // The token (it has the ability too) doesn't make another one.
    let t = advance_until(&t, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End
    });
    let t = advance_until(&t, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    assert_eq!(t.stack.len(), 1);
}

#[test]
fn reap_intellect_exiles_up_to_x_nonland_cards_and_every_card_with_those_names() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[REAP_INTELLECT])
            .hand(P1, &[GRIZZLY_BEARS, FOREST, LIGHTNING_BOLT, GRIZZLY_BEARS])
            .graveyard(P1, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
            .library(P1, &[GRIZZLY_BEARS, FOREST, LIGHTNING_BOLT, MOUNTAIN]),
    )
    .build();
    let t = cast_x(
        &s,
        P0,
        &REAP_INTELLECT,
        vec![Target::Player(P1)],
        1,
        Payment::from_pool(),
    );
    let t = resolve_top(&t);
    // Choose one Grizzly Bears from the hand.
    let pick = t
        .player(P1)
        .hand
        .iter()
        .copied()
        .find(|&c| t.object(c).unwrap().card.oracle_id == Some(GRIZZLY_BEARS))
        .unwrap();
    let t = choose(&t, P0, vec![pick]);
    // Then every card named Grizzly Bears in the graveyard, hand and
    // library may be found (any number).
    let found: Vec<ObjectId> = {
        let mut v = t.player(P1).graveyard.clone();
        v.extend(t.player(P1).hand.iter().copied());
        v.extend(t.player(P1).library.iter().copied());
        v.into_iter()
            .filter(|&c| t.object(c).unwrap().card.oracle_id == Some(GRIZZLY_BEARS))
            .collect()
    };
    assert_eq!(found.len(), 3);
    let t = choose(&t, P0, found);
    assert_eq!(exiled_owned_by(&t, P1).len(), 4);
    // The Bolts stayed put.
    assert!(t.find_in_hand(P1, &LIGHTNING_BOLT).is_some());
    assert!(t.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert!(find_in_library(&t, P1, &LIGHTNING_BOLT).is_some());
}

#[test]
fn reap_intellect_with_x_zero_does_no_search() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[REAP_INTELLECT])
            .hand(P1, &[GRIZZLY_BEARS])
            .library(P1, &[GRIZZLY_BEARS, FOREST]),
    )
    .build();
    let t = cast_x(
        &s,
        P0,
        &REAP_INTELLECT,
        vec![Target::Player(P1)],
        0,
        Payment::from_pool(),
    );
    let t = resolve_top(&t);
    let t = if t.pending.is_some() {
        choose(&t, P0, vec![])
    } else {
        t
    };
    assert!(t.pending.is_none());
    assert!(exiled_owned_by(&t, P1).is_empty());
    assert_eq!(t.player(P1).library.len(), 2);
}

#[test]
fn reap_intellect_exiles_only_nonland_cards_from_the_hand() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[REAP_INTELLECT])
            .hand(P1, &[FOREST, FOREST]),
    )
    .build();
    let t = cast_x(
        &s,
        P0,
        &REAP_INTELLECT,
        vec![Target::Player(P1)],
        2,
        Payment::from_pool(),
    );
    let t = resolve_top(&t);
    // Nothing legal to choose: nothing exiled, no search.
    let t = if t.pending.is_some() {
        choose(&t, P0, vec![])
    } else {
        t
    };
    assert_eq!(t.player(P1).hand.len(), 2);
    assert!(exiled_owned_by(&t, P1).is_empty());
}

/// Council of the Absolute: the name must be a noncreature, nonland card's
/// (rule 201.4a); your spells with it cost {2} less.
#[test]
fn council_of_the_absolute_names_a_noncreature_nonland_card() {
    let s = Scenario::new()
        .hand(P0, &[COUNCIL_OF_THE_ABSOLUTE, DIVINATION])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COUNCIL_OF_THE_ABSOLUTE,
        vec![],
        Payment::from_pool(),
    ));
    let refused = |n: &str| {
        apply(
            &s,
            GameAction::ChooseName {
                player: P0,
                name: n.to_string(),
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(refused("Grizzly Bears"), "a creature card's name");
    assert!(refused("Forest"), "a land card's name");
    let s = name(&s, P0, "Divination");
    // Your Divination costs only {U}: the last Blue pays for it.
    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Council of the Absolute: an opponent can't cast a spell with the chosen
/// name, and theirs costs no less.
#[test]
fn council_of_the_absolute_stops_opponents_casting_the_name() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[COUNCIL_OF_THE_ABSOLUTE])
        .hand(P1, &[DIVINATION, LIGHTNING_BOLT])
        .unknown_library(P1, 3)
        .mana(P1, ManaType::Blue, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let council = s.find_on_battlefield(P0, &COUNCIL_OF_THE_ABSOLUTE).unwrap();
    let mut s = s;
    s.object_mut(council).unwrap().chosen_name = Some("Divination".into());
    assert!(try_cast(&s, P1, &DIVINATION, vec![], Payment::from_pool()).is_err());
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Rule 603.2: "attacks a player and isn't blocked" is only the trigger; the
/// life total becomes 1 even if Master of Cruelties has left combat by then.
#[test]
fn master_of_cruelties_works_from_outside_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[MASTER_OF_CRUELTIES, RECONNAISSANCE])
        .unknown_library(P1, 4)
        .build();
    let find = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    let (master, back) = (find(&MASTER_OF_CRUELTIES), find(&RECONNAISSANCE));
    let s = attack(&to_declare_attackers(&s), P0, &[master], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty() && s.priority == Some(P0));
    let home = vec![Target::Object(master)];
    let s = resolve_top(&activate(&s, P0, back, 0, home, Payment::default()).unwrap());
    assert!(!s.object(master).unwrap().is_attacking());
    assert_eq!(resolve_top(&s).player(P1).life, 1);
}
