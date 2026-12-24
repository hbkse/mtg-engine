//! The Lord of the Rings Commander (LTC) black cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The player's tokens of that name (rule 111.4: "Food Token").
fn tokens(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == format!("{name} Token"))
        .collect()
}

/// A free instant: you gain N life.
fn gain(n: i32) -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-gain"), "Gain", "{0}")
        .spell(vec![], Effect::gain_life(n))
}

fn gain_life(s: &GameState, player: PlayerId) -> GameState {
    settle(&cast(
        s,
        player,
        &OracleId::new("test-gain"),
        vec![],
        Payment::default(),
    ))
}

/// Gollum, Obsessed Stalker: an opponent he has dealt combat damage this
/// game, turns ago too, loses the life you gained this turn, whatever you
/// lost.
#[test]
fn gollum_obsessed_stalker_drains_those_he_hit_this_game() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLLUM_OBSESSED_STALKER])
        .card_in_hand(P0, gain(2))
        .card_in_hand(P0, gain(2))
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let gollum = bf(&s, P0, &GOLLUM_OBSESSED_STALKER);
    // Not hit yet: no loss, though you gained life.
    let missed = through_end_step(&gain_life(&s, P0));
    assert_eq!((missed.player(P0).life, missed.player(P1).life), (22, 20));
    let s = settle(&hit_unblocked(&s, gollum));
    assert_eq!(s.player(P1).life, 19);
    let s = through_end_step(&s);
    assert_eq!(s.player(P1).life, 19, "no life gained this turn");
    // Two of your turns later.
    let s = advance_until(&s, |s| {
        s.turn.number == 5 && s.turn.step == Step::PrecombatMain
    });
    let s = through_end_step(&gain_life(&gain_life(&s, P0), P0));
    assert_eq!((s.player(P0).life, s.player(P1).life), (24, 15));
}

/// Gollum's ruling: any creature named Gollum counts, whoever controlled it,
/// and one that has left since; noncombat damage doesn't.
#[test]
fn gollum_obsessed_stalker_counts_another_gollum() {
    let ping = CardDefinition::instant(OracleId::new("test-ping"), "Ping", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::Target(0),
            to: DamageTo::Players(PlayerRef::EachOpponent),
            amount: Amount::Fixed(1),
        },
    );
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GOLLUM_OBSESSED_STALKER])
        .hand(P0, &[GOLLUM_OBSESSED_STALKER])
        .card_in_hand(P0, gain(3))
        .card_in_hand(P0, ping)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let gollum = bf(&s, P0, &GOLLUM_OBSESSED_STALKER);
    let pinged = settle(&cast(
        &s,
        P0,
        &OracleId::new("test-ping"),
        vec![obj(gollum)],
        Payment::default(),
    ));
    let pinged = through_end_step(&gain_life(&pinged, P0));
    assert_eq!(pinged.player(P1).life, 19, "noncombat damage");
    let s = settle(&hit_unblocked(&s, gollum));
    let mut s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority == Some(P0)
    });
    s.player_mut(P0).mana_pool.add(ManaType::Black, 2);
    // The legend rule leaves the new one.
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOLLUM_OBSESSED_STALKER,
        vec![],
        Payment::from_pool(),
    ));
    let new = *s
        .find_all_on_battlefield(P0, &GOLLUM_OBSESSED_STALKER)
        .iter()
        .find(|id| **id != gollum)
        .unwrap();
    let s = choose(&s, P0, vec![new]);
    let s = through_end_step(&gain_life(&s, P0));
    assert_eq!(s.player(P1).life, 16);
}

/// Gollum's skulk (rule 702.118).
#[test]
fn gollum_obsessed_stalker_skulks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GOLLUM_OBSESSED_STALKER])
        .battlefield(P1, &[GRIZZLY_BEARS, ELITE_VANGUARD, LLANOWAR_ELVES])
        .build();
    let gollum = bf(&s, P0, &GOLLUM_OBSESSED_STALKER);
    let s = to_declare_blockers(&attack(&s, P0, &[gollum], P1));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    assert!(try_declare_blocks(&s, P1, &[(bears, gollum)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(elves, gollum)]).is_ok());
}

/// Lobelia on the battlefield with the top cards of P1's library exiled, and
/// two artifacts to sacrifice; not summoning sick.
fn lobelia(library: &[OracleId], more: &[OracleId]) -> GameState {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[LOBELIA_DEFENDER_OF_BAG_END])
        .battlefield(P0, &[DARKSTEEL_INGOT, SOL_RING])
        .battlefield(P0, more)
        .library(P1, library)
        .unknown_library(P1, 9)
        .unknown_library(P0, 9)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &LOBELIA_DEFENDER_OF_BAG_END,
        vec![],
        Payment::from_pool(),
    ));
    advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    })
}

fn use_lobelia(s: &GameState, artifact: &OracleId, mode: usize) -> GameState {
    let lobelia = bf(s, P0, &LOBELIA_DEFENDER_OF_BAG_END);
    let i = ability_index(s, lobelia, "Sacrifice an artifact");
    settle(&act(
        s,
        GameAction::activate(P0, lobelia, i)
            .mode(mode)
            .payment(sacrificing(bf(s, P0, artifact)))
            .build(),
    ))
}

/// Lobelia, Defender of Bag End: exiles their top card face down, for her
/// controller's eyes; "until end of turn, you may play" it for free.
#[test]
fn lobelia_defender_of_bag_end_plays_the_exiled_card_free() {
    let s = lobelia(&[SERRA_ANGEL], &[]);
    let angel = exiled(&s, &SERRA_ANGEL);
    assert!(s.object(angel).unwrap().face_down);
    assert!(s.visible_to(angel, P0) && !s.visible_to(angel, P1));
    assert!(cast_from(&s, P0, angel, vec![], free()).is_err());
    let s = use_lobelia(&s, &SOL_RING, 0);
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    let s2 = settle(&cast_from(&s, P0, angel, vec![], free()).unwrap());
    let theirs = bf(&s2, P0, &SERRA_ANGEL);
    assert_eq!(s2.object(theirs).unwrap().owner, P1);
    // Only until end of turn.
    let later = advance_until(&s, |s| {
        s.turn.number == 5 && s.turn.step == Step::PrecombatMain
    });
    assert!(cast_from(&later, P0, angel, vec![], free()).is_err());
}

/// Lobelia, Defender of Bag End: a land is played as the turn's land.
#[test]
fn lobelia_defender_of_bag_end_plays_a_land() {
    let s = use_lobelia(&lobelia(&[MOUNTAIN], &[]), &SOL_RING, 0);
    let mountain = exiled(&s, &MOUNTAIN);
    let s = act(&s, GameAction::play_land(P0, mountain).build());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
    assert_eq!(s.lands_played_this_turn(P0), 1);
}

/// Lobelia, Defender of Bag End: "a card exiled with Lobelia" is one of
/// them, chosen as it's played (two exiled, with Panharmonicon).
#[test]
fn lobelia_defender_of_bag_end_plays_only_one_card() {
    let s = lobelia(&[SERRA_ANGEL, GRIZZLY_BEARS], &[PANHARMONICON]);
    let s = use_lobelia(&s, &SOL_RING, 0);
    let (angel, bears) = (exiled(&s, &SERRA_ANGEL), exiled(&s, &GRIZZLY_BEARS));
    let s = settle(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    assert!(cast_from(&s, P0, angel, vec![], free()).is_err());
}

/// Lobelia, Defender of Bag End's second mode; and the cost needs an
/// artifact.
#[test]
fn lobelia_defender_of_bag_end_drains_two() {
    let s = lobelia(&[SERRA_ANGEL], &[BEAR_CUB]);
    let i = ability_index(
        &s,
        bf(&s, P0, &LOBELIA_DEFENDER_OF_BAG_END),
        "Sacrifice an artifact",
    );
    let wrong = GameAction::activate(P0, bf(&s, P0, &LOBELIA_DEFENDER_OF_BAG_END), i)
        .mode(1)
        .payment(sacrificing(bf(&s, P0, &BEAR_CUB)))
        .build();
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    let s = use_lobelia(&s, &DARKSTEEL_INGOT, 1);
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

/// Lobelia, Defender of Bag End's ruling: a new Lobelia can't play the cards
/// exiled by the one before.
#[test]
fn lobelia_defender_of_bag_end_again_is_a_new_object() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[LOBELIA_DEFENDER_OF_BAG_END, UNSUMMON])
        .battlefield(P0, &[DARKSTEEL_INGOT, SOL_RING])
        .library(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .unknown_library(P1, 9)
        .unknown_library(P0, 9)
        .build();
    let enter = |s: &GameState| {
        settle(&cast(
            s,
            P0,
            &LOBELIA_DEFENDER_OF_BAG_END,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = enter(&s);
    let old = bf(&s, P0, &LOBELIA_DEFENDER_OF_BAG_END);
    let s = settle(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![obj(old)],
        Payment::from_pool(),
    ));
    let s = advance_until(&enter(&s), |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let s = use_lobelia(&s, &SOL_RING, 0);
    let (angel, bears) = (exiled(&s, &SERRA_ANGEL), exiled(&s, &GRIZZLY_BEARS));
    assert!(cast_from(&s, P0, angel, vec![], free()).is_err());
    assert!(cast_from(&s, P0, bears, vec![], free()).is_ok());
}

/// Lobelia killed in response: the cards are still the ones exiled with her
/// (607.2a, 608.2h).
#[test]
fn lobelia_defender_of_bag_end_killed_in_response() {
    let s = lobelia(&[SERRA_ANGEL], &[]);
    let lobelia = bf(&s, P0, &LOBELIA_DEFENDER_OF_BAG_END);
    let i = ability_index(&s, lobelia, "Sacrifice an artifact");
    let s = act(
        &s,
        GameAction::activate(P0, lobelia, i)
            .mode(0)
            .payment(sacrificing(bf(&s, P0, &SOL_RING)))
            .build(),
    );
    let kill = CardDefinition::instant(OracleId::new("test-kill"), "Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new().card_in_hand(P0, kill).add_to(&s);
    let s = settle(&cast(
        &s,
        P0,
        &OracleId::new("test-kill"),
        vec![obj(lobelia)],
        Payment::default(),
    ));
    assert!(
        s.find_in_graveyard(P0, &LOBELIA_DEFENDER_OF_BAG_END)
            .is_some()
    );
    assert!(cast_from(&s, P0, exiled(&s, &SERRA_ANGEL), vec![], free()).is_ok());
}

/// Rapacious Guest: one Food however many creatures connect, a counter for
/// each Food you sacrifice, and its last power as it leaves.
#[test]
fn rapacious_guest_feasts_and_leaves() {
    let s = plenty(Scenario::new(), P0)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAPACIOUS_GUEST, BEAR_CUB])
        .hand(P0, &[UNSUMMON])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let guest = bf(&s, P0, &RAPACIOUS_GUEST);
    let cub = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(guest, Keyword::Menace));
    let s = attack(&s, P0, &[guest, cub], P1);
    let s = settle(&advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    }));
    assert_eq!(s.player(P1).life, 16);
    let foods = tokens(&s, P0, "Food");
    assert_eq!(foods.len(), 1);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let i = ability_index(&s, foods[0], "You gain 3 life");
    let s = activate(&s, P0, foods[0], i, vec![], Payment::tap(&islands[..2])).unwrap();
    let s = settle(&s);
    assert_eq!((plus_ones(&s, guest), s.player(P0).life), (1, 23));
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![obj(guest)],
        Payment::tap(&islands[2..]),
    ));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    assert_eq!(settle(&s).player(P1).life, 13);
}

/// Shelob, Dread Weaver exiles an opponent's nontoken creatures as they die;
/// not a token, nor yours.
#[test]
fn shelob_dread_weaver_exiles_what_dies() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SHELOB_DREAD_WEAVER, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P1, cards::token(&cards::token_ids::HALFLING).unwrap())
        .hand(P0, &[WRATH_OF_GOD])
        .build();
    // Ruling: also as Shelob dies with them.
    let s = settle(&cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &SHELOB_DREAD_WEAVER).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

fn shelob_with_bears_exiled() -> GameState {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SHELOB_DREAD_WEAVER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .exile(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[MURDER])
        .unknown_library(P0, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![obj(bears)],
        Payment::from_pool(),
    ))
}

/// Shelob, Dread Weaver: a card exiled with her, put into its owner's
/// graveyard, is two +1/+1 counters and a card.
#[test]
fn shelob_dread_weaver_eats_an_exiled_card() {
    let s = shelob_with_bears_exiled();
    let shelob = bf(&s, P0, &SHELOB_DREAD_WEAVER);
    let i = ability_index(&s, shelob, "into its owner's graveyard");
    let go = |s: &GameState, card: ObjectId| {
        let payment = Payment {
            additional: vec![AdditionalCost::PutIntoGraveyard(card)],
            ..Payment::from_pool()
        };
        activate(s, P0, shelob, i, vec![], payment)
    };
    assert!(go(&s, exiled(&s, &SAVANNAH_LIONS)).is_err(), "not hers");
    let s = settle(&go(&s, exiled(&s, &GRIZZLY_BEARS)).unwrap());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!((plus_ones(&s, shelob), s.player(P0).hand.len()), (2, 1));
}

/// Shelob, Dread Weaver: "{X}{1}{B}: Put target creature card with mana
/// value X exiled with Shelob onto the battlefield tapped under your
/// control."
#[test]
fn shelob_dread_weaver_brings_back_an_exiled_card() {
    let s = shelob_with_bears_exiled();
    let shelob = bf(&s, P0, &SHELOB_DREAD_WEAVER);
    let i = ability_index(&s, shelob, "onto the battlefield tapped");
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let go = |card: ObjectId, x: u32| {
        activate_x(&s, P0, shelob, i, vec![obj(card)], Payment::from_pool(), x)
    };
    assert!(go(bears, 1).is_err(), "mana value 2");
    assert!(go(exiled(&s, &SAVANNAH_LIONS), 1).is_err(), "not hers");
    let s = settle(&go(bears, 2).unwrap());
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.object(mine).unwrap().tapped);
    assert_eq!(s.object(mine).unwrap().owner, P1);
}

/// Shelob killed in response: her last ability still finds its target, a
/// card exiled with her (608.2h).
#[test]
fn shelob_dread_weaver_killed_in_response() {
    let kill = CardDefinition::instant(OracleId::new("test-kill"), "Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .card_in_hand(P0, kill)
        .add_to(&shelob_with_bears_exiled());
    let shelob = bf(&s, P0, &SHELOB_DREAD_WEAVER);
    let i = ability_index(&s, shelob, "onto the battlefield tapped");
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = activate_x(&s, P0, shelob, i, vec![obj(bears)], Payment::from_pool(), 2).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &OracleId::new("test-kill"),
        vec![obj(shelob)],
        Payment::default(),
    ));
    assert!(s.find_in_graveyard(P0, &SHELOB_DREAD_WEAVER).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}
