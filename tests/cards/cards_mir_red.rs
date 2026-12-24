//! Behaviour tests for the red Mirage (MIR) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// P0 casts `card` from the pool and it resolves up to its first
/// decision.
fn choices_cast(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// The permanent of `player` with this oracle id.
fn choices_on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card).unwrap()
}

// ----- Illicit Auction -----

/// You open with a bid of 0; the high bidder, whoever they are, loses that
/// much life and gains control of the creature for good. Ruling: a bid may
/// be more life than the bidder has.
#[test]
fn illicit_auction_gives_the_creature_to_the_high_bidder() {
    let s = pool_for(Scenario::new(), P0, "{3}{R}{R}")
        .hand(P0, &[ILLICIT_AUCTION])
        .battlefield(P0, &[PLATINUM_ANGEL])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P1, 3)
        .build();
    let angel = choices_on(&s, P1, &SERRA_ANGEL);
    let s = choices_cast(&s, &ILLICIT_AUCTION, vec![Target::Object(angel)]);
    let free = option(&s, P1, 0);
    assert_eq!(free.player(P0).life, 20);
    assert_eq!(free.object(angel).unwrap().controller, P0);
    let s = option(&s, P1, 2);
    let kept = option(&s, P0, 0);
    assert_eq!(kept.player(P1).life, 18);
    assert_eq!(kept.object(angel).unwrap().controller, P1);
    let s = option(&option(&s, P0, 30), P1, 0);
    assert_eq!(s.player(P0).life, -10);
    let next = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(next.object(angel).unwrap().controller, P0);
}

/// Sirocco: each blue instant card in the revealed hand is discarded unless
/// its owner pays 4 life, asked for each; other cards are kept.
#[test]
fn sirocco_strips_blue_instants_unless_life_is_paid() {
    let s = pool_for(Scenario::new(), P0, "{1}{R}")
        .hand(P0, &[SIROCCO])
        .hand(P1, &[COUNTERSPELL, UNSUMMON, SHOCK, AIR_ELEMENTAL])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SIROCCO,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = pay(&s, P1, Some(Payment::default()));
    let s = pay(&s, P1, None);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P1).hand.len(), 3);
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert!(s.find_in_hand(P1, &SHOCK).is_some());
    assert!(s.find_in_hand(P1, &AIR_ELEMENTAL).is_some());
}

/// Builder's Bane: each player is dealt damage for the artifacts they
/// controlled that it put into a graveyard; an indestructible one isn't.
#[test]
fn builders_bane_hurts_each_artifacts_controller() {
    let s = pool_for(Scenario::new(), P0, "{4}{4}{R}")
        .hand(P0, &[BUILDERS_BANE])
        .battlefield(P0, &[SOL_RING])
        .battlefield(P1, &[SOL_RING, ORNITHOPTER, DARKSTEEL_MYR])
        .build();
    let targets = [P0, P1]
        .iter()
        .flat_map(|p| s.permanents_controlled_by(*p))
        .map(Target::Object)
        .collect();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &BUILDERS_BANE,
        targets,
        4,
        Payment::from_pool(),
    ));
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 18));
    assert!(s.find_on_battlefield(P1, &DARKSTEEL_MYR).is_some());
}

/// Barreling Attack: trample, and as it becomes blocked +1/+1 for each
/// creature blocking it.
#[test]
fn barreling_attack_grows_with_the_blockers() {
    let s = pool_for(Scenario::new(), P0, "{2}{R}{R}")
        .hand(P0, &[BARRELING_ATTACK])
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[LLANOWAR_ELVES, GRIZZLY_BEARS])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let blocks: Vec<_> = s
        .permanents_controlled_by(P1)
        .into_iter()
        .map(|b| (b, giant))
        .collect();
    let s = attack(&s, P0, &[giant], P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BARRELING_ATTACK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(giant), Some(3));
    let s = try_declare_blocks(&to_declare_blockers(&s), P1, &blocks).unwrap();
    let s = resolve_stack(&s);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(5), Some(5)));
    assert!(s.has_keyword(giant, Keyword::Trample));
}

/// Blind Fury: combat damage between creatures is doubled, not that to
/// players, and nothing tramples.
#[test]
fn blind_fury_doubles_damage_between_creatures() {
    let s = pool_for(Scenario::new(), P0, "{2}{R}{R}")
        .hand(P0, &[BLIND_FURY])
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = attack(&s, P0, &[giant, bears], P1);
    let s = resolve_top(&cast(&s, P0, &BLIND_FURY, vec![], Payment::from_pool()));
    let s = block(&to_declare_blockers(&s), P1, air, giant);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.object(air).is_none(), "3 doubled is 6");
    assert_eq!(s.player(P1).life, 18);
}

/// Chaosphere: fliers block only fliers, and the others can block them.
#[test]
fn chaosphere_turns_blocking_around() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CHAOSPHERE, AIR_ELEMENTAL, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let find = |p, c: &OracleId| s.find_on_battlefield(p, c).unwrap();
    let (air, giant) = (find(P0, &AIR_ELEMENTAL), find(P0, &HILL_GIANT));
    let (angel, bears) = (find(P1, &SERRA_ANGEL), find(P1, &GRIZZLY_BEARS));
    let s = to_declare_blockers(&attack(&s, P0, &[air, giant], P1));
    assert!(try_declare_blocks(&s, P1, &[(angel, giant)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(angel, air)]).is_ok());
    assert!(try_declare_blocks(&s, P1, &[(bears, air)]).is_ok());
}

/// Kaervek's Torch: a spell that targets it costs {2} more.
#[test]
fn kaerveks_torch_taxes_counterspells() {
    let s = pool_for(Scenario::new(), P0, "{3}{R}")
        .hand(P0, &[KAERVEKS_TORCH, SHOCK])
        .hand(P1, &[COUNTERSPELL])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .build();
    let islands = s.permanents_controlled_by(P1);
    let counter = |s: &GameState, n: usize| {
        let s = act(s, GameAction::pass(P0));
        let target = Target::Object(spell_at(&s, 0));
        let payment = Payment::tap(&islands[..n]);
        try_cast(&s, P1, &COUNTERSPELL, vec![target], payment).is_ok()
    };
    let to = || vec![Target::Player(P1)];
    let torch = cast_x(&s, P0, &KAERVEKS_TORCH, to(), 3, Payment::from_pool());
    assert!(!counter(&torch, 2) && counter(&torch, 4));
    assert_eq!(resolve_top(&torch).player(P1).life, 17);
    let shock = cast(&s, P0, &SHOCK, to(), Payment::from_pool());
    assert!(counter(&shock, 2));
}

/// Torrent of Lava: while it's on the stack each creature can tap to
/// prevent 1 of its damage to itself, and no other's.
#[test]
fn torrent_of_lava_lets_creatures_brace() {
    let s = pool_for(Scenario::new(), P0, "{3}{R}{R}")
        .hand(P0, &[TORRENT_OF_LAVA])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.characteristics(giant).unwrap().abilities.is_empty());
    let s = cast_x(&s, P0, &TORRENT_OF_LAVA, vec![], 3, Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let i = ability_index(&s, giant, "Prevent the next 1 damage");
    let s = activate(&s, P1, giant, i, vec![], Payment::default()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.object(giant).unwrap().damage, 2);
    assert!(s.object(bears).is_none());
    assert!(s.characteristics(giant).unwrap().abilities.is_empty());
}

// ----- Reign of Chaos -----

/// Rule 115.3: "target Plains and target white creature" are two words, so
/// a Plains that's a white creature may be both.
#[test]
fn reign_of_chaos_may_take_one_land_creature_for_both_targets() {
    let dryad = CardDefinition::creature(
        OracleId::new("test-plains-dryad"),
        "Plains Dryad",
        "{W}",
        &["Plains", "Dryad"],
        1,
        1,
    )
    .also_type(CardType::Land);
    let s = pool_for(Scenario::new(), P0, "{2}{R}{R}")
        .hand(P0, &[REIGN_OF_CHAOS])
        .permanent(P1, dryad)
        .build();
    let dryad = Target::Object(s.permanents_controlled_by(P1)[0]);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &REIGN_OF_CHAOS,
        vec![dryad, dryad],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.permanents_controlled_by(P1).is_empty());
}
