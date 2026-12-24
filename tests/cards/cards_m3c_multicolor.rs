//! Behaviour tests for the multicolor Modern Horizons 3 Commander (M3C) cards,
//! each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// The player's permanents with this name (tokens too).
fn ids_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().name == name)
        .collect()
}

fn counters(s: &GameState, id: ObjectId, kind: CounterKind) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&kind)
        .copied()
        .unwrap_or(0)
}

fn everything() -> CounterKind {
    CounterKind::Named("everything".to_string())
}

/// Adds five mana of every kind to `player`'s pool.
fn flush(mut s: GameState, player: PlayerId) -> GameState {
    for m in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
        ManaType::Colorless,
    ] {
        s.players[player.0 as usize].mana_pool.add(m, 5);
    }
    s
}

fn grave(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_in_graveyard(player, card)
        .unwrap_or_else(|| panic!("{card} not in {player}'s graveyard"))
}

/// Resolves the stack until something is asked or it's empty.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Aggressive Biomancy: "Create X tokens that are copies of target creature
/// you control, except they have 'When this token enters, it fights up to one
/// target creature you don't control.'"
#[test]
fn aggressive_biomancy_makes_x_fighting_copies() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SQUIRE, HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[AGGRESSIVE_BIOMANCY])
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let squire = bf(&s, P1, &SQUIRE);
    assert!(
        try_cast(
            &s,
            P0,
            &AGGRESSIVE_BIOMANCY,
            vec![obj(squire)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
    // {X}{X}{G}{U} with X = 2 is all six mana.
    let s = cast_x(
        &s,
        P0,
        &AGGRESSIVE_BIOMANCY,
        vec![obj(bears)],
        2,
        Payment::from_pool(),
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    let tokens: Vec<ObjectId> = ids_named(&s, P0, "Grizzly Bears")
        .into_iter()
        .filter(|id| *id != bears)
        .collect();
    assert_eq!(tokens.len(), 2);
    for t in &tokens {
        assert_eq!(pt(&s, *t), (2, 2), "not the counter");
    }
    // One fights the Squire (1/2), the other nothing.
    let s = choose_targets(&s, P0, vec![obj(squire)]);
    let s = choose_targets(&s, P0, vec![]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &SQUIRE).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let damage: Vec<u32> = tokens
        .iter()
        .map(|t| s.object(*t).unwrap().damage as u32)
        .collect();
    assert_eq!(damage.iter().sum::<u32>(), 1, "one of them fought");
    assert_eq!(s.object(bears).unwrap().damage, 0);
}

/// Bloodbraid Challenger: "Cascade" "Haste" "Escape—{3}{R}{G}, Exile three
/// other cards from your graveyard."
#[test]
fn bloodbraid_challenger_cascades_from_the_hand_and_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[BLOODBRAID_CHALLENGER])
        .library(P0, &[FOREST, LIGHTNING_BOLT, FOREST])
        .graveyard(P0, &[BLOODBRAID_CHALLENGER, FOREST, FOREST, ISLAND])
        .build();
    let s = flush(s, P0);
    let from_hand = cast(&s, P0, &BLOODBRAID_CHALLENGER, vec![], Payment::from_pool());
    assert_eq!(from_hand.stack.len(), 2, "cascade");
    let from_hand = resolve_top(&from_hand);
    let bolt = exiled(&from_hand, &LIGHTNING_BOLT);
    let from_hand = cast_from(&from_hand, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let from_hand = settle(&from_hand);
    assert_eq!(from_hand.player(P1).life, 17);
    let elf = bf(&from_hand, P0, &BLOODBRAID_CHALLENGER);
    assert!(from_hand.has_keyword(elf, Keyword::Haste));

    let elf = grave(&s, P0, &BLOODBRAID_CHALLENGER);
    let others: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| *id != elf)
        .collect();
    let escape = |n: usize| Payment {
        alternative: Some(AlternativeCost::Escape),
        additional: others[..n]
            .iter()
            .map(|id| AdditionalCost::Exile(*id))
            .collect(),
        ..Payment::from_pool()
    };
    assert!(cast_from(&s, P0, elf, vec![], escape(2)).is_err());
    let s = cast_from(&s, P0, elf, vec![], escape(3)).unwrap();
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.stack.len(), 2, "it was cast, so cascade triggers");
    let s = settle(&option(&resolve_top(&s), P0, 0));
    assert!(s.find_on_battlefield(P0, &BLOODBRAID_CHALLENGER).is_some());
    assert_eq!(s.player(P1).life, 20);
}

/// Cayth, Famed Mechanist: "Fabricate 1" "Other nontoken creatures you control
/// have fabricate 1."
#[test]
fn cayth_gives_fabricate_to_your_other_nontoken_creatures() {
    let s = Scenario::new()
        .hand(P0, &[CAYTH_FAMED_MECHANIST, GRIZZLY_BEARS, RAISE_THE_ALARM])
        .build();
    let s = flush(s, P0);
    let s = play(&s, P0, &CAYTH_FAMED_MECHANIST, vec![]);
    let cayth = bf(&s, P0, &CAYTH_FAMED_MECHANIST);
    assert_eq!(pt(&s, cayth), (3, 3), "it enters without the counter");
    assert_eq!(s.stack.len(), 1, "its own fabricate, once");
    let s = option(&resolve_top(&s), P0, 0);
    assert_eq!(pt(&s, cayth), (4, 4));
    assert!(s.stack.is_empty());

    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(s.stack.len(), 1);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(pt(&s, bears), (2, 2));
    assert_eq!(ids_named(&s, P0, "Servo Token").len(), 1);
    assert!(s.stack.is_empty(), "the Servo is a token");

    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none(), "tokens");
}

/// An opponent's creature doesn't have fabricate, nor yours without Cayth;
/// one that left the battlefield still makes a Servo (the ruling).
#[test]
fn cayth_fabricate_makes_a_servo_when_the_creature_is_gone() {
    let s = Scenario::new()
        .battlefield(P0, &[CAYTH_FAMED_MECHANIST])
        .hand(P0, &[GRIZZLY_BEARS, SHOCK])
        .hand(P1, &[GRIZZLY_BEARS])
        .build();
    let s = flush(s, P0);
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(ids_named(&s, P0, "Servo Token").len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[CAYTH_FAMED_MECHANIST])
        .hand(P1, &[GRIZZLY_BEARS])
        .active_player(P1)
        .build();
    let s = play(&flush(s, P1), P1, &GRIZZLY_BEARS, vec![]);
    assert!(s.stack.is_empty());
}

/// "{2}, {T}: Choose one — • Populate. • Proliferate."
#[test]
fn cayth_populates_or_proliferates() {
    let s = Scenario::new()
        .battlefield(P0, &[CAYTH_FAMED_MECHANIST, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::MinusOneMinusOne, 1)
        .hand(P0, &[RAISE_THE_ALARM])
        .build();
    let s = play(&flush(s, P0), P0, &RAISE_THE_ALARM, vec![]);
    let cayth = bf(&s, P0, &CAYTH_FAMED_MECHANIST);
    let i = ability_index(&s, cayth, "Choose one");
    let mode = |m: usize| {
        resolve_top(&act(
            &s,
            GameAction::activate(P0, cayth, i)
                .payment(Payment::from_pool())
                .mode(m)
                .build(),
        ))
    };
    let populated = mode(0);
    let populated = match populated.pending {
        Some(_) => {
            let soldier = ids_named(&populated, P0, "Soldier Token")[0];
            choose(&populated, P0, vec![soldier])
        }
        None => populated,
    };
    assert_eq!(ids_named(&populated, P0, "Soldier Token").len(), 3);
    assert!(populated.object(cayth).unwrap().tapped);

    let s = mode(1);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = choose_targets(&s, P0, vec![obj(giant)]);
    assert_eq!(pt(&s, giant), (1, 1));
}

/// Coram, the Undertaker: "Coram gets +X/+0, where X is the greatest power
/// among creature cards in all graveyards." "Whenever Coram attacks, each
/// player mills a card."
#[test]
fn coram_counts_every_graveyard_and_mills_each_player() {
    let s = Scenario::new()
        .battlefield(P0, &[CORAM_THE_UNDERTAKER])
        .hand(P0, &[CORAM_THE_UNDERTAKER])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[HILL_GIANT, FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let coram = bf(&s, P0, &CORAM_THE_UNDERTAKER);
    assert_eq!(pt(&s, coram), (2, 5));
    let in_hand = s.find_in_hand(P0, &CORAM_THE_UNDERTAKER).unwrap();
    assert_eq!(s.power(in_hand), Some(0), "only on the battlefield");
    let s = resolve_top(&attack(&s, P0, &[coram], P1));
    grave(&s, P0, &FOREST);
    grave(&s, P1, &HILL_GIANT);
    assert_eq!(pt(&s, coram), (3, 5), "an opponent's graveyard counts");
}

/// "During each of your turns, you may play a land and cast a spell from among
/// cards in graveyards that were put there from libraries this turn."
#[test]
fn coram_plays_one_land_and_one_spell_milled_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[CORAM_THE_UNDERTAKER, EXPLORATION])
        .hand(P0, &[TOME_SCOUR, FOREST])
        .graveyard(P0, &[MOUNTAIN, LIGHTNING_BOLT])
        .graveyard(P1, &[ISLAND])
        .library(
            P1,
            &[
                DARKSTEEL_CITADEL,
                FOREST,
                GRIZZLY_BEARS,
                SHOCK,
                HILL_GIANT,
                FOREST,
            ],
        )
        .build();
    let s = play(&flush(s, P0), P0, &TOME_SCOUR, vec![Target::Player(P1)]);
    let citadel = grave(&s, P1, &DARKSTEEL_CITADEL);
    let forest = grave(&s, P1, &FOREST);
    let bears = grave(&s, P1, &GRIZZLY_BEARS);
    let shock = grave(&s, P1, &SHOCK);
    let to_play = |s: &GameState, id: ObjectId| {
        apply(s, GameAction::play_land(P0, id).build(), &ApplyFlags::NONE)
    };
    // Not from a library this turn.
    for id in [grave(&s, P0, &MOUNTAIN), grave(&s, P1, &ISLAND)] {
        assert!(to_play(&s, id).is_err());
    }
    let face = vec![Target::Player(P1)];
    let bolt = grave(&s, P0, &LIGHTNING_BOLT);
    assert!(cast_from(&s, P0, bolt, face.clone(), Payment::from_pool()).is_err());
    let scour = grave(&s, P0, &TOME_SCOUR);
    assert!(cast_from(&s, P0, scour, face.clone(), Payment::from_pool()).is_err());

    // A land, from the opponent's graveyard, and not a second (even an
    // artifact land first), though another may be played from the hand.
    let s = to_play(&s, citadel).unwrap();
    assert!(s.find_on_battlefield(P0, &DARKSTEEL_CITADEL).is_some());
    assert!(to_play(&s, forest).is_err());
    let s = play_land(&s, P0, &FOREST);

    // A spell, its costs paid, and not a second.
    let mana = s.player(P0).mana_pool.total();
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).mana_pool.total(), mana - 2);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(cast_from(&s, P0, shock, face, Payment::from_pool()).is_err());
}

/// The land after the spell; an instant only on your turn; a new Coram is a new
/// permission (the ruling).
#[test]
fn coram_permission_is_your_turns_and_each_corams() {
    let s = Scenario::new()
        .battlefield(P0, &[CORAM_THE_UNDERTAKER])
        .hand(P0, &[TOME_SCOUR, CORAM_THE_UNDERTAKER])
        .library(
            P0,
            &[
                SHOCK,
                LIGHTNING_BOLT,
                FOREST,
                FOREST,
                SONG_MAD_TREACHERY_SONG_MAD_RUINS,
            ],
        )
        .build();
    let s = play(&flush(s, P0), P0, &TOME_SCOUR, vec![Target::Player(P0)]);
    let face = || vec![Target::Player(P1)];
    let (shock, bolt) = (grave(&s, P0, &SHOCK), grave(&s, P0, &LIGHTNING_BOLT));
    let s = resolve_top(&cast_from(&s, P0, shock, face(), Payment::from_pool()).unwrap());
    assert!(cast_from(&s, P0, bolt, face(), Payment::from_pool()).is_err());
    // A modal double-faced card's land face.
    let ruins = grave(&s, P0, &SONG_MAD_TREACHERY_SONG_MAD_RUINS);
    let s = act(&s, GameAction::play_land(P0, ruins).back_face(true).build());
    assert_eq!(ids_named(&s, P0, "Song-Mad Ruins").len(), 1);
    // The legend rule keeps the new one.
    let s = play(&s, P0, &CORAM_THE_UNDERTAKER, vec![]);
    let newest = *ids_named(&s, P0, "Coram, the Undertaker")
        .iter()
        .max()
        .unwrap();
    let s = choose(&s, P0, vec![newest]);
    let s = resolve_top(&cast_from(&s, P0, bolt, face(), Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 15);

    let s = Scenario::new()
        .battlefield(P0, &[CORAM_THE_UNDERTAKER])
        .hand(P1, &[TOME_SCOUR])
        .library(P0, &[SHOCK, FOREST, FOREST, FOREST, FOREST, FOREST])
        .active_player(P1)
        .build();
    let s = play(
        &flush(flush(s, P0), P1),
        P1,
        &TOME_SCOUR,
        vec![Target::Player(P0)],
    );
    let s = act(&s, GameAction::pass(P1));
    let shock = grave(&s, P0, &SHOCK);
    assert!(cast_from(&s, P0, shock, face(), Payment::from_pool()).is_err());
}

/// Each turn has its own land and spell, and only cards milled that turn.
#[test]
fn coram_starts_over_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[CORAM_THE_UNDERTAKER])
        .hand(P0, &[TOME_SCOUR, TOME_SCOUR])
        .library(P0, &[FOREST, SHOCK, ISLAND, LIGHTNING_BOLT, ISLAND])
        .library(
            P1,
            &[MOUNTAIN, SHOCK, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .unknown_library(P0, 5)
        .build();
    let face = || vec![Target::Player(P1)];
    let s = play(&flush(s, P0), P0, &TOME_SCOUR, vec![Target::Player(P0)]);
    let (forest, shock) = (grave(&s, P0, &FOREST), grave(&s, P0, &SHOCK));
    let (island, bolt) = (grave(&s, P0, &ISLAND), grave(&s, P0, &LIGHTNING_BOLT));
    let s = act(&s, GameAction::play_land(P0, forest).build());
    let s = resolve_top(&cast_from(&s, P0, shock, face(), Payment::from_pool()).unwrap());

    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    let s = play(&flush(s, P0), P0, &TOME_SCOUR, face());
    let land = |id: ObjectId| apply(&s, GameAction::play_land(P0, id).build(), &ApplyFlags::NONE);
    assert!(land(island).is_err(), "milled on an earlier turn");
    assert!(cast_from(&s, P0, bolt, face(), Payment::from_pool()).is_err());
    let plains = grave(&s, P1, &PLAINS);
    let s = land(plains).unwrap();
    let shock = grave(&s, P1, &SHOCK);
    let s = resolve_top(&cast_from(&s, P0, shock, face(), Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 16);
    grave(&s, P1, &SHOCK);
}

/// Disa the Restless: "Whenever a Lhurgoyf permanent card is put into your
/// graveyard from anywhere other than the battlefield, put it onto the
/// battlefield."
#[test]
fn disa_puts_lhurgoyfs_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[DISA_THE_RESTLESS])
        .hand(P0, &[TOME_SCOUR, MURDER, TOME_SCOUR])
        .library(P0, &[TARMOGOYF, GRIZZLY_BEARS, FOREST, FOREST, FOREST])
        .library(P1, &[TARMOGOYF, FOREST, FOREST, FOREST, FOREST])
        .build();
    let s = flush(s, P0);
    let theirs = play(&s, P0, &TOME_SCOUR, vec![Target::Player(P1)]);
    assert!(theirs.stack.is_empty(), "your graveyard");

    let s = play(&s, P0, &TOME_SCOUR, vec![Target::Player(P0)]);
    assert_eq!(s.stack.len(), 1, "the Bears aren't a Lhurgoyf");
    let s = resolve_top(&s);
    let goyf = bf(&s, P0, &TARMOGOYF);
    let s = play(&s, P0, &MURDER, vec![obj(goyf)]);
    grave(&s, P0, &TARMOGOYF);
    assert!(s.stack.is_empty(), "from the battlefield");
}

/// A Lhurgoyf permanent card needn't be a creature: an Aura put onto the
/// battlefield enchants what its controller chooses (rule 303.4f). One that has
/// left the graveyard by then stays where it is (rule 400.7).
#[test]
fn disa_puts_a_lhurgoyf_aura_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[DISA_THE_RESTLESS, FOREST])
        .battlefield(P1, &[ISLAND])
        .hand(P0, &[TOME_SCOUR])
        .library(P0, &[TARMOGOYF_NEST, FOREST, FOREST, FOREST, FOREST])
        .build();
    let s = play(&flush(s, P0), P0, &TOME_SCOUR, vec![Target::Player(P0)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let island = bf(&s, P1, &ISLAND);
    let s = choose(&s, P0, vec![island]);
    let nest = bf(&s, P0, &TARMOGOYF_NEST);
    assert_eq!(s.object(nest).unwrap().attached_to, Some(island));

    let s = Scenario::new()
        .battlefield(P0, &[DISA_THE_RESTLESS])
        .hand(P0, &[TOME_SCOUR])
        .hand(P1, &[CREMATE])
        .library(P0, &[TARMOGOYF, FOREST, FOREST, FOREST, FOREST])
        .unknown_library(P1, 2)
        .build();
    let s = flush(flush(s, P0), P1);
    let s = play(&s, P0, &TOME_SCOUR, vec![Target::Player(P0)]);
    let goyf = grave(&s, P0, &TARMOGOYF);
    let s = play(
        &act(&s, GameAction::pass(P0)),
        P1,
        &CREMATE,
        vec![obj(goyf)],
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &TARMOGOYF).is_none());
    exiled(&s, &TARMOGOYF);
}

/// A countered Lhurgoyf spell comes from the stack; one that left the graveyard
/// before the trigger resolves stays where it is.
#[test]
fn disa_brings_back_a_countered_lhurgoyf() {
    let s = Scenario::new()
        .battlefield(P0, &[DISA_THE_RESTLESS])
        .hand(P0, &[TARMOGOYF])
        .hand(P1, &[COUNTERSPELL])
        .build();
    let s = flush(flush(s, P0), P1);
    let s = cast(&s, P0, &TARMOGOYF, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &COUNTERSPELL, vec![obj(spell)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &TARMOGOYF).is_some());
}

/// "Whenever one or more creatures you control deal combat damage to a player,
/// create a Tarmogoyf token."
#[test]
fn disa_makes_a_tarmogoyf_once_for_the_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[DISA_THE_RESTLESS, GRIZZLY_BEARS])
        .graveyard(P1, &[FOREST, SHOCK])
        .step(Step::DeclareAttackers)
        .build();
    let (disa, bears) = (bf(&s, P0, &DISA_THE_RESTLESS), bf(&s, P0, &GRIZZLY_BEARS));
    let s = attack(&s, P0, &[disa, bears], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let goyfs = ids_named(&s, P0, "Tarmogoyf");
    assert_eq!(goyfs.len(), 1);
    assert_eq!(pt(&s, goyfs[0]), (2, 3), "land and instant");
    let c = s.characteristics(goyfs[0]).unwrap();
    assert!(c.has_subtype("Lhurgoyf"));
    assert_eq!(c.mana_value(), 2);
}

/// Exterminator Magmarch: "if another opponent controls one or more nonland
/// permanents that spell could target": with one opponent there is no other, so
/// it never triggers (the ruling). "{1}{B}: Regenerate this creature."
#[test]
fn exterminator_magmarch_needs_another_opponent_and_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[EXTERMINATOR_MAGMARCH, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, LIGHTNING_BOLT])
        .build();
    let s = flush(s, P0);
    let magmarch = bf(&s, P0, &EXTERMINATOR_MAGMARCH);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &SHOCK, vec![obj(theirs)], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "their other creatures aren't another's");
    let s = resolve_top(&s);

    let i = ability_index(&s, magmarch, "Regenerate");
    let s = resolve_top(&activate(&s, P0, magmarch, i, vec![], Payment::from_pool()).unwrap());
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![obj(magmarch)]);
    let m = s.object(magmarch).expect("regenerated");
    assert!(m.tapped && m.damage == 0);
}

/// Gluttonous Hellkite: "When you cast this spell, each player sacrifices X
/// creatures. This creature enters with two +1/+1 counters on it for each
/// creature sacrificed this way."
#[test]
fn gluttonous_hellkite_grows_by_what_was_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SQUIRE])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GLUTTONOUS_HELLKITE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 5)
        .build();
    // X = 2: P0 sacrifices both, P1 the one they have.
    let two = cast_x(
        &s,
        P0,
        &GLUTTONOUS_HELLKITE,
        vec![],
        2,
        Payment::from_pool(),
    );
    assert_eq!(two.stack.len(), 2);
    let two = resolve_top(&two);
    assert!(two.pending.is_none());
    assert!(two.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let two = resolve_top(&two);
    let hellkite = bf(&two, P0, &GLUTTONOUS_HELLKITE);
    assert_eq!(counters(&two, hellkite, CounterKind::PlusOnePlusOne), 6);
    assert_eq!(pt(&two, hellkite), (9, 9));
    assert!(two.has_keyword(hellkite, Keyword::Flying));
    assert!(two.has_keyword(hellkite, Keyword::Trample));

    // X = 1: P0 chooses.
    let one = cast_x(
        &s,
        P0,
        &GLUTTONOUS_HELLKITE,
        vec![],
        1,
        Payment::from_pool(),
    );
    let squire = bf(&s, P0, &SQUIRE);
    let one = resolve_top(&choose(&resolve_top(&one), P0, vec![squire]));
    assert!(one.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let hellkite = bf(&one, P0, &GLUTTONOUS_HELLKITE);
    assert_eq!(pt(&one, hellkite), (7, 7));

    let zero = cast_x(
        &s,
        P0,
        &GLUTTONOUS_HELLKITE,
        vec![],
        0,
        Payment::from_pool(),
    );
    let zero = settle(&zero);
    let hellkite = bf(&zero, P0, &GLUTTONOUS_HELLKITE);
    assert_eq!(pt(&zero, hellkite), (3, 3));
}

/// Countered in response, the trigger still has each player sacrifice, and the
/// card isn't remembered when it comes back another way (rule 400.7).
#[test]
fn gluttonous_hellkite_countered_still_costs_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GLUTTONOUS_HELLKITE, REANIMATE])
        .hand(P1, &[COUNTERSPELL])
        .build();
    let s = flush(flush(s, P0), P1);
    let s = cast_x(
        &s,
        P0,
        &GLUTTONOUS_HELLKITE,
        vec![],
        1,
        Payment::from_pool(),
    );
    let spell = spell_at(&s, 0);
    let s = play(
        &act(&s, GameAction::pass(P0)),
        P1,
        &COUNTERSPELL,
        vec![obj(spell)],
    );
    let dead = grave(&s, P0, &GLUTTONOUS_HELLKITE);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let s = play(&s, P0, &REANIMATE, vec![obj(dead)]);
    let hellkite = bf(&s, P0, &GLUTTONOUS_HELLKITE);
    assert_eq!(pt(&s, hellkite), (3, 3));
}

/// Infested Thrinax: "When this creature enters, until end of turn, whenever a
/// nontoken creature you control dies, create a number of 1/1 green Saproling
/// creature tokens equal to that creature's power."
#[test]
fn infested_thrinax_turns_the_dead_into_saprolings() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SQUIRE])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[INFESTED_THRINAX, MURDER, MURDER, MURDER, SHOCK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let saprolings = |s: &GameState| ids_named(s, P0, "Saproling Token").len();
    let s = flush(s, P0);
    let before = settle(&play(
        &s,
        P0,
        &MURDER,
        vec![obj(bf(&s, P0, &GRIZZLY_BEARS))],
    ));
    assert_eq!(saprolings(&before), 0);

    let s = settle(&play(&s, P0, &INFESTED_THRINAX, vec![]));
    let s = flush(s, P0);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&play(&s, P0, &MURDER, vec![obj(giant)]));
    assert_eq!(saprolings(&s), 0, "one you control");
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&play(&s, P0, &MURDER, vec![obj(bears)]));
    assert_eq!(saprolings(&s), 3, "its power with the counter");
    let one = ids_named(&s, P0, "Saproling Token")[0];
    let c = s.characteristics(one).unwrap();
    assert_eq!(
        (pt(&s, one), c.colors.clone()),
        ((1, 1), vec![Color::Green])
    );
    let s = settle(&play(&s, P0, &SHOCK, vec![obj(one)]));
    assert_eq!(saprolings(&s), 2, "a token");
    let thrinax = bf(&s, P0, &INFESTED_THRINAX);
    let itself = settle(&play(&s, P0, &MURDER, vec![obj(thrinax)]));
    assert_eq!(saprolings(&itself), 6, "itself too");

    // Until end of turn.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority == Some(P0));
    let s = settle(&play(&flush(s, P0), P0, &MURDER, vec![obj(thrinax)]));
    assert_eq!(saprolings(&s), 2);
}

/// Jyoti, Moag Ancient: no commander, no Forest Dryads. "At the beginning of
/// each combat, land creatures you control get +X/+X until end of turn, where X
/// is Jyoti's power."
#[test]
fn jyoti_pumps_land_creatures_each_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[DRYAD_ARBOR, GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[DRYAD_ARBOR])
        .hand(P0, &[JYOTI_MOAG_ANCIENT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = settle(&play(&flush(s, P0), P0, &JYOTI_MOAG_ANCIENT, vec![]));
    assert_eq!(s.permanents_controlled_by(P0).len(), 4, "no tokens");
    let arbor = bf(&s, P0, &DRYAD_ARBOR);
    for turn in [1, 2] {
        let s = advance_until(&s, |s| {
            s.turn.number == turn && s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
        });
        assert_eq!(pt(&s, arbor), (1, 1));
        let s = resolve_top(&s);
        assert_eq!(pt(&s, arbor), (3, 3));
        assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
        assert_eq!(pt(&s, bf(&s, P0, &JYOTI_MOAG_ANCIENT)), (2, 4));
        assert_eq!(pt(&s, bf(&s, P1, &DRYAD_ARBOR)), (1, 1));
    }
}

/// Omo, Queen of Vesuva: "Whenever Omo enters or attacks, put an everything
/// counter on each of up to one target land and up to one target creature."
/// "Each land with an everything counter on it is every land type in addition to
/// its other types." "Each nonland creature with an everything counter on it is
/// every creature type."
#[test]
fn omo_makes_a_land_and_a_creature_everything() {
    let s = Scenario::new()
        .battlefield(P0, &[WASTES, DRYAD_ARBOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[OMO_QUEEN_OF_VESUVA])
        .build();
    let s = play(&flush(s, P0), P0, &OMO_QUEEN_OF_VESUVA, vec![]);
    let (wastes, arbor) = (bf(&s, P0, &WASTES), bf(&s, P0, &DRYAD_ARBOR));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let none = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Unchosen, Target::Unchosen],
    ));
    assert_eq!(counters(&none, wastes, everything()), 0);

    let both = resolve_top(&choose_targets(&s, P0, vec![obj(wastes), obj(bears)]));
    assert_eq!(counters(&both, wastes, everything()), 1);
    assert_eq!(counters(&both, bears, everything()), 1);
    let land = both.characteristics(wastes).unwrap();
    for t in [
        "Cave",
        "Desert",
        "Forest",
        "Gate",
        "Island",
        "Lair",
        "Locus",
        "Mine",
        "Mountain",
        "Plains",
        "Planet",
        "Power-Plant",
        "Sphere",
        "Swamp",
        "Tower",
        "Town",
        "Urza's",
    ] {
        assert!(land.has_subtype(t), "{t}");
    }
    assert!(!land.is_creature());
    let bear = both.characteristics(bears).unwrap();
    for t in ["Bear", "Goblin", "Lhurgoyf"] {
        assert!(bear.has_subtype(t), "{t}");
    }
    assert!(!both.characteristics(arbor).unwrap().has_subtype("Gate"));

    // A land creature may be both targets; it's a land, so it isn't every
    // creature type.
    let same = resolve_top(&choose_targets(&s, P0, vec![obj(arbor), obj(arbor)]));
    let c = same.characteristics(arbor).unwrap();
    assert!(c.has_subtype("Gate") && c.has_subtype("Dryad"));
    assert!(!c.has_subtype("Goblin"));

    // They're what they are because of Omo.
    let omo = bf(&both, P0, &OMO_QUEEN_OF_VESUVA);
    let mut gone = both.clone();
    gone.object_mut(omo).unwrap().damage = 5;
    let gone = act(&gone, GameAction::pass(P0));
    assert!(!gone.characteristics(wastes).unwrap().has_subtype("Gate"));
    assert!(!gone.characteristics(bears).unwrap().has_subtype("Goblin"));
}

#[test]
fn omo_triggers_as_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[OMO_QUEEN_OF_VESUVA, WASTES])
        .step(Step::DeclareAttackers)
        .build();
    let (omo, wastes) = (bf(&s, P0, &OMO_QUEEN_OF_VESUVA), bf(&s, P0, &WASTES));
    let s = attack(&s, P0, &[omo], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(wastes), obj(omo)]));
    assert!(s.characteristics(omo).unwrap().has_subtype("Goblin"));
    let tap = |m: ManaType| {
        let abilities = s.abilities_of(wastes);
        (0..abilities.len()).any(|i| {
            activate(&s, P0, wastes, i, vec![], Payment::default())
                .or_else(|_| activate_for_mana(&s, P0, wastes, i, Payment::default(), m))
                .is_ok_and(|s| s.player(P0).mana_pool.get(m) > 0)
        })
    };
    assert!(tap(ManaType::White) && tap(ManaType::Colorless));
}

/// Satya, Aetherflux Genius: "Whenever Satya attacks, create a tapped and
/// attacking token that's a copy of up to one other target nontoken creature you
/// control. You get {E}{E}. At the beginning of the next end step, sacrifice
/// that token unless you pay an amount of {E} equal to its mana value."
#[test]
fn satya_copies_an_attacker_for_energy() {
    let s = Scenario::new()
        .battlefield(P0, &[SATYA_AETHERFLUX_GENIUS, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SQUIRE])
        .step(Step::DeclareAttackers)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let satya = bf(&s, P0, &SATYA_AETHERFLUX_GENIUS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(s.has_keyword(satya, Keyword::Menace) && s.has_keyword(satya, Keyword::Haste));
    let s = attack(&s, P0, &[satya], P1);
    for wrong in [satya, bf(&s, P1, &SQUIRE)] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(wrong)],
                },
                &ApplyFlags::NONE,
            )
            .is_err()
        );
    }
    let to_end =
        |s: &GameState| advance_until(s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let copy = |of: ObjectId, name: &str| {
        let s = resolve_top(&choose_targets(&s, P0, vec![obj(of)]));
        let token = *ids_named(&s, P0, name)
            .iter()
            .find(|id| **id != of)
            .unwrap();
        assert!(s.object(token).unwrap().tapped);
        assert!(s.object(token).unwrap().attacking.is_some());
        assert_eq!(s.player(P0).energy(), 2);
        (s, token)
    };

    let (s2, token) = copy(bears, "Grizzly Bears");
    let end = resolve_top(&to_end(&s2));
    assert_eq!(end.player(P1).life, 15);
    let paid = option(&end, P0, 0);
    assert!(paid.object(token).is_some());
    assert_eq!(paid.player(P0).energy(), 0);
    let declined = option(&end, P0, 1);
    assert!(declined.object(token).is_none());
    assert_eq!(declined.player(P0).energy(), 2);

    // Four energy for a Hill Giant can't be paid with two.
    let (s2, token) = copy(giant, "Hill Giant");
    let end = resolve_top(&to_end(&s2));
    let end = match end.pending {
        Some(_) => option(&end, P0, 1),
        None => end,
    };
    assert!(end.object(token).is_none());

    // The original dying changes nothing: the token is what's paid for.
    let (mut s2, token) = copy(bears, "Grizzly Bears");
    s2.object_mut(bears).unwrap().damage = 2;
    let end = resolve_top(&to_end(&s2));
    assert!(end.object(bears).is_none() && end.object(token).is_some());
    assert!(option(&end, P0, 1).object(token).is_none());

    // Nothing copied: the energy all the same.
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(none.player(P0).energy(), 2);
    assert_eq!(none.permanents_controlled_by(P0).len(), 3);
}

// ----- Broodmate Tyrant ------------------------------------------------------------

/// Flying, and "When this creature enters, create a 5/5 red Dragon creature
/// token with flying."
#[test]
fn broodmate_tyrant_enters_with_a_dragon() {
    let s = pool_for(
        Scenario::new().hand(P0, &[BROODMATE_TYRANT]),
        P0,
        "{4}{B}{R}{G}",
    )
    .build();
    let s = resolve_stack(&play(&s, P0, &BROODMATE_TYRANT, vec![]));
    let tyrant = bf(&s, P0, &BROODMATE_TYRANT);
    assert_eq!(pt(&s, tyrant), (5, 5));
    assert!(s.has_keyword(tyrant, Keyword::Flying));
    let dragons = ids_named(&s, P0, "Dragon Token");
    assert_eq!(dragons.len(), 1);
    assert_eq!(pt(&s, dragons[0]), (5, 5));
    assert!(s.has_keyword(dragons[0], Keyword::Flying));
    let c = s.characteristics(dragons[0]).unwrap();
    assert!(c.colors == [Color::Red] && c.has_subtype("Dragon"));
}

/// Encore {5}{B}{R}{G}: a token copy that enters (another Dragon), has
/// haste, attacks and is sacrificed; the Dragon stays.
#[test]
fn broodmate_tyrant_has_encore() {
    let s = pool_for(
        Scenario::new().graveyard(P0, &[BROODMATE_TYRANT]),
        P0,
        "{5}{B}{R}{G}",
    )
    .build();
    let s = activate_from_graveyard(&s, P0, &BROODMATE_TYRANT, "Encore", Payment::from_pool());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    exiled(&s, &BROODMATE_TYRANT);
    let s = resolve_stack(&s);
    let tyrant = ids_named(&s, P0, "Broodmate Tyrant")[0];
    assert!(s.object(tyrant).unwrap().card.is_token);
    assert!(s.has_keyword(tyrant, Keyword::Haste));
    assert_eq!(ids_named(&s, P0, "Dragon Token").len(), 1);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    let s = through_end_step(&attack(&s, P0, &[tyrant], P1));
    assert_eq!(s.player(P1).life, 15);
    assert!(s.object(tyrant).is_none());
    assert_eq!(ids_named(&s, P0, "Dragon Token").len(), 1);
}

// ----- Sphinx of the Revelation ------------------------------------------------------

/// "Whenever you gain life, you get that many {E}", its own lifelink's
/// included.
#[test]
fn sphinx_of_the_revelation_turns_life_into_energy() {
    let s = Scenario::new()
        .battlefield(P0, &[SPHINX_OF_THE_REVELATION])
        .build();
    let sphinx = bf(&s, P0, &SPHINX_OF_THE_REVELATION);
    assert!(s.has_keyword(sphinx, Keyword::Flying));
    let s = resolve_stack(&hit_unblocked(&s, sphinx));
    assert_eq!((s.player(P0).life, s.player(P1).life), (24, 16));
    assert_eq!((s.player(P0).energy(), s.player(P1).energy()), (4, 0));
}

/// "{W}{U}{U}, {T}, Pay X {E}: Draw X cards": no more than the energy there
/// is, and X may be 0.
#[test]
fn sphinx_of_the_revelation_draws_for_energy() {
    let mut s = pool_for(
        Scenario::new()
            .battlefield(P0, &[SPHINX_OF_THE_REVELATION])
            .unknown_library(P0, 6),
        P0,
        "{W}{U}{U}",
    )
    .build();
    s.player_mut(P0).set_energy(4);
    let sphinx = bf(&s, P0, &SPHINX_OF_THE_REVELATION);
    let i = ability_index(&s, sphinx, "Draw X cards");
    let pay_x = |x| activate_x(&s, P0, sphinx, i, vec![], Payment::from_pool(), x);
    assert!(pay_x(5).is_err());
    let three = pay_x(3).unwrap();
    assert!(three.object(sphinx).unwrap().tapped);
    assert_eq!(three.player(P0).energy(), 1, "paid as a cost");
    assert_eq!(resolve_top(&three).player(P0).hand.len(), 3);
    let zero = resolve_top(&pay_x(0).unwrap());
    assert_eq!(
        (zero.player(P0).energy(), zero.player(P0).hand.len()),
        (4, 0)
    );
}

/// A modal double-faced card played as a land is the land of the turn, not a
/// creature: no second land after it.
#[test]
fn coram_counts_a_double_faced_cards_land_as_the_land() {
    let s = Scenario::new()
        .battlefield(P0, &[CORAM_THE_UNDERTAKER, EXPLORATION])
        .hand(P0, &[TOME_SCOUR])
        .library(
            P0,
            &[KAZANDU_MAMMOTH_KAZANDU_VALLEY, FOREST, SHOCK, SHOCK, SHOCK],
        )
        .build();
    let s = play(&flush(s, P0), P0, &TOME_SCOUR, vec![Target::Player(P0)]);
    let mammoth = grave(&s, P0, &KAZANDU_MAMMOTH_KAZANDU_VALLEY);
    let forest = grave(&s, P0, &FOREST);
    let valley = GameAction::play_land(P0, mammoth).back_face(true).build();
    let first = act(&s, valley.clone());
    let second = GameAction::play_land(P0, forest).build();
    assert!(apply(&first, second.clone(), &ApplyFlags::NONE).is_err());
    let first = act(&s, second);
    assert!(apply(&first, valley, &ApplyFlags::NONE).is_err());
    // The spell is still there to cast.
    let s = cast_from(&first, P0, mammoth, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1);
}

/// A token of mana value 0 is kept for no energy.
#[test]
fn satya_keeps_a_free_token_for_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[SATYA_AETHERFLUX_GENIUS, ORNITHOPTER])
        .step(Step::DeclareAttackers)
        .build();
    let satya = bf(&s, P0, &SATYA_AETHERFLUX_GENIUS);
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let s = attack(&s, P0, &[satya], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(thopter)]));
    let token = *ids_named(&s, P0, "Ornithopter")
        .iter()
        .find(|id| **id != thopter)
        .unwrap();
    let end = |s: &GameState| {
        resolve_top(&advance_until(s, |s| {
            s.turn.step == Step::End && !s.stack.is_empty()
        }))
    };
    let kept = end(&s);
    let kept = match kept.pending {
        Some(_) => option(&kept, P0, 0),
        None => kept,
    };
    assert!(kept.object(token).is_some());
    assert_eq!(kept.player(P0).energy(), 2);
}

// ----- Ulalek, Fused Atrocity ---------------------------------------------------------

/// P0's Ulalek and Rod of Ruin; `card` cast with the Rod's ability (at P1)
/// already on the stack.
fn ulalek_casts(card: &OracleId, targets: Vec<Target>) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[ULALEK_FUSED_ATROCITY, ROD_OF_RUIN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, std::slice::from_ref(card))
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let ulalek = bf(&s, P0, &ULALEK_FUSED_ATROCITY);
    assert!(s.characteristics(ulalek).unwrap().colors.is_empty());
    let at_them = vec![Target::Player(P1)];
    let s = use_ability(&s, P0, &ROD_OF_RUIN, "damage", at_them).unwrap();
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 9)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .add_to(&s);
    cast(&s, P0, card, targets, Payment::from_pool())
}

/// "Whenever you cast an Eldrazi spell, you may pay {C}{C}. If you do, copy
/// all spells you control, then copy all other activated and triggered
/// abilities you control." The copies aren't cast, and the copied creature
/// spell becomes a token.
#[test]
fn ulalek_copies_your_spells_and_abilities() {
    // Flash, so it's cast over the Rod's ability.
    let s = ulalek_casts(&DIMENSIONAL_INFILTRATOR, vec![]);
    assert_eq!(
        s.stack.len(),
        3,
        "the Rod's ability, the spell, the trigger"
    );
    let s = resolve_top(&s);
    assert!(s.pending.is_some());

    let declined = pay(&s, P0, None);
    assert_eq!(declined.stack.len(), 2);

    let paid = pay(&s, P0, Some(Payment::from_pool()));
    // The ability's copy may have new targets.
    let bears = Target::Object(bf(&paid, P1, &GRIZZLY_BEARS));
    let paid = choose_targets(&paid, P0, vec![bears]);
    assert!(paid.pending.is_none());
    assert_eq!(paid.stack.len(), 4);
    let done = resolve_stack(&paid);
    assert_eq!(done.player(P1).life, 19);
    let made: Vec<bool> = done
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Dimensional Infiltrator")
        .map(|o| o.card.is_token)
        .collect();
    assert_eq!(made.len(), 2);
    assert!(made.contains(&true) && made.contains(&false));
}

/// Only an Eldrazi spell triggers it.
#[test]
fn ulalek_ignores_other_spells() {
    let s = ulalek_casts(&SHOCK, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 2);
}

/// Jyoti: were every spell a commander, a Forest Dryad for each cast from the
/// command zone; without one, none.
#[test]
fn jyoti_makes_a_dryad_for_each_commander_cast() {
    let dryads = |card: CardDefinition| {
        let s = plenty(Scenario::new(), P0)
            .card_in_command_zone(P0, test_commander())
            .card_in_command_zone(P0, test_commander())
            .card_in_hand(P0, card)
            .build();
        let s = cast_test_commanders(&s, P0, 2);
        let s = resolve_stack(&play(&s, P0, &JYOTI_MOAG_ANCIENT, vec![]));
        s.permanents().filter(|o| o.card.is_token).count()
    };
    assert_eq!(dryads(registry::card(&JYOTI_MOAG_ANCIENT).unwrap()), 0);
    assert_eq!(dryads(with_commanders(&JYOTI_MOAG_ANCIENT)), 2);
}
