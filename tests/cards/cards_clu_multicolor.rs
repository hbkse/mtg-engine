//! Behaviour tests for the multicolour cards whose first printing in scope is in
//! Ravnica: Clue Edition (CLU): each test puts the card in a position and checks it
//! does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// How many permanents of this subtype the player controls.
fn of_type(s: &GameState, p: PlayerId, subtype: &str) -> usize {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().has_subtype(subtype))
        .count()
}

fn first_of_type(s: &GameState, p: PlayerId, subtype: &str) -> ObjectId {
    s.permanents_controlled_by(p)
        .into_iter()
        .find(|id| s.characteristics(*id).unwrap().has_subtype(subtype))
        .unwrap_or_else(|| panic!("no {subtype}"))
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

/// Casts the card from hand with the pool and resolves the stack (its enters
/// triggers with it) until a decision is asked for.
fn cast_all(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// Whether the opponent may declare this block.
fn can_block(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    try_declare_blocks(&to_declare_blockers(s), P1, &[(blocker, attacker)]).is_ok()
}

/// Goes on to this turn's end step, its triggers on the stack.
fn to_end_step(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::End)
}

/// Amzu, Swarm's Hunger: "Whenever one or more cards leave your graveyard,
/// you may create a 1/1 black and green Insect creature token, then put a
/// number of +1/+1 counters on it equal to the greatest mana value among
/// those cards. Do this only once each turn."
#[test]
fn amzu_makes_an_insect_as_big_as_the_greatest_mana_value() {
    let empty_graveyard = CardDefinition::instant(OracleId::new("test-emptier"), "Emptier", "{0}")
        .spell(
            vec![],
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard().you_own(),
            )),
        );
    let s = Scenario::new()
        .battlefield(P0, &[AMZU_SWARMS_HUNGER])
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, FOREST])
        .card_in_hand(P0, empty_graveyard.clone())
        .card_in_hand(P0, empty_graveyard)
        .build();
    let cast_emptier = |s: &GameState| {
        let card = s.find_in_hand_named(P0, "Emptier").unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap())
    };
    let s = cast_emptier(&s);
    assert_eq!(s.stack.len(), 1, "once for the three cards");
    let asked = resolve_top(&s);
    let declined = option(&asked, P0, 0);
    assert_eq!(of_type(&declined, P0, "Insect"), 1);
    let s = option(&asked, P0, 1);
    let insects = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.is_token)
            .map(|o| o.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(insects(&s).len(), 1);
    let token = insects(&s)[0];
    assert_eq!(pt(&s, token), (6, 6), "Serra Angel's mana value is 5");
    assert!(s.has_keyword(token, Keyword::Menace), "another Insect");
    // Done this turn; one declined may still be done.
    let again = resolve_stack(&cast_emptier(&s));
    assert!(again.pending.is_none());
    assert_eq!(insects(&again).len(), 1);
    let again = resolve_stack(&cast_emptier(&declined));
    assert!(again.pending.is_some(), "it wasn't done yet this turn");
}

/// Boros Strike-Captain: "exile the top card of your library. During any
/// turn you attacked with three or more creatures, you may play that card."
#[test]
fn boros_strike_captain_plays_the_card_on_big_attack_turns() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BOROS_STRIKE_CAPTAIN, GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[SOL_RING, FOREST, FOREST, FOREST, FOREST, FOREST])
        .unknown_library(P1, 9)
        .build();
    let captain = bf(&s, P0, &BOROS_STRIKE_CAPTAIN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let two = attack(&s, P0, &[captain, bears], P1);
    assert!(two.stack.is_empty(), "battalion needs three");
    let s = resolve_stack(&attack(&s, P0, &[captain, bears, giant], P1));
    let ring = exiled(&s, &SOL_RING);
    let castable = |s: &GameState| {
        let s = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(s);
        cast_from(&s, P0, ring, vec![], Payment::from_pool()).is_ok()
    };
    assert!(!castable(&s), "an artifact, in combat");
    let main = |s: &GameState, step: Step, after: u32| {
        advance_until(s, |s| {
            s.turn.active_player == P0 && s.turn.step == step && s.turn.number >= after
        })
    };
    assert!(castable(&main(&s, Step::PostcombatMain, 0)));
    // The next turn: only once three creatures have attacked.
    let next = main(&s, Step::PrecombatMain, s.turn.number + 1);
    assert!(!castable(&next));
    let attacking = to_declare_attackers(&next);
    let two = attack(&attacking, P0, &[bears, giant], P1);
    assert!(!castable(&main(&two, Step::PostcombatMain, 0)));
    let three = attack(&attacking, P0, &[captain, bears, giant], P1);
    assert!(castable(&main(&three, Step::PostcombatMain, 0)));
}

/// Carnage Interpreter: discards the hand, investigates four times, and is
/// a 5/5 with menace while you have one or fewer cards in hand.
#[test]
fn carnage_interpreter_trades_the_hand_for_clues() {
    let s = Scenario::new()
        .hand(P0, &[CARNAGE_INTERPRETER, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CARNAGE_INTERPRETER,
        vec![],
        Payment::from_pool(),
    ));
    let interpreter = bf(&s, P0, &CARNAGE_INTERPRETER);
    assert_eq!(pt(&s, interpreter), (3, 3));
    assert!(!s.has_keyword(interpreter, Keyword::Menace));
    let s = resolve_top(&s);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(of_type(&s, P0, "Clue"), 4);
    assert_eq!(pt(&s, interpreter), (5, 5));
    assert!(s.has_keyword(interpreter, Keyword::Menace));
    let one = Scenario::new().hand(P0, &[FOREST]).add_to(&s);
    assert_eq!(pt(&one, interpreter), (5, 5));
}

/// Commander Mustard: other Soldiers get the three keywords, and each
/// activation gives your Soldiers another attack trigger.
#[test]
fn commander_mustard_leads_soldiers() {
    let s = Scenario::new()
        .battlefield(P0, &[COMMANDER_MUSTARD, ELITE_VANGUARD, GRIZZLY_BEARS])
        .battlefield(P1, &[ELITE_VANGUARD])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::White, 4)
        .build();
    let mustard = bf(&s, P0, &COMMANDER_MUSTARD);
    let vanguard = bf(&s, P0, &ELITE_VANGUARD);
    for k in [Keyword::Vigilance, Keyword::Trample, Keyword::Haste] {
        assert!(s.has_keyword(vanguard, k));
        assert_eq!(s.has_keyword(mustard, k), k == Keyword::Vigilance);
        assert!(!s.has_keyword(bf(&s, P1, &ELITE_VANGUARD), k));
        assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), k));
    }
    let twice = |s: &GameState| {
        resolve_stack(&use_ability(s, P0, &COMMANDER_MUSTARD, "Until end of turn", vec![]).unwrap())
    };
    let s = to_declare_attackers(&twice(&twice(&s)));
    let s = attack(&s, P0, &[mustard, vanguard], P1);
    assert_eq!(s.stack.len(), 4, "two instances each");
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 16);
}

/// Covetous Elegy: each player keeps up to two creatures; a tapped Treasure
/// for each creature opponents still control.
#[test]
fn covetous_elegy_leaves_two_creatures_each() {
    let s = Scenario::new()
        .hand(P0, &[COVETOUS_ELEGY])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL, AIR_ELEMENTAL, ORNITHOPTER])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast_all(&s, &COVETOUS_ELEGY, vec![]);
    // Up to two: one is kept.
    let s = choose(&s, P0, vec![bf(&s, P0, &HILL_GIANT)]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let kept = vec![bf(&s, P1, &SERRA_ANGEL), bf(&s, P1, &ORNITHOPTER)];
    let s = choose(&s, P1, kept);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert_eq!(of_type(&s, P0, "Treasure"), 2);
    let treasure = first_of_type(&s, P0, "Treasure");
    assert!(s.object(treasure).unwrap().tapped);
}

/// Dimir Strandcatcher: "surveil X, where X is the number of opponents
/// being attacked": none if only a planeswalker is.
#[test]
fn dimir_strandcatcher_surveils_when_attacking_a_player() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DIMIR_STRANDCATCHER, GRIZZLY_BEARS])
        .battlefield(P1, &[JACE_BELEREN])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let jace = bf(&s, P1, &JACE_BELEREN);
    let player = resolve_top(&attack(&s, P0, &[bears], P1));
    assert!(player.pending.is_some(), "surveil 1");
    let top = player.player(P0).library[0];
    let player = choose(&player, P0, vec![top]);
    assert_eq!(player.player(P0).graveyard.len(), 1);
    let walker = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: bears,
                target: AttackTarget::Planeswalker(jace),
            }],
        )
        .build(),
    );
    let walker = resolve_top(&walker);
    assert!(walker.pending.is_none());
    assert_eq!(walker.player(P0).library.len(), 2);
}

/// "At the beginning of each end step, if three or more cards were put into
/// your graveyard from anywhere other than the battlefield this turn, draw a
/// card."
#[test]
fn dimir_strandcatcher_draws_after_three_cards_hit_the_graveyard() {
    let mill = |n: i32| {
        CardDefinition::instant(OracleId::new("test-miller"), "Miller", "{0}").spell(
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(n),
            },
        )
    };
    // The spell itself is one of the cards.
    for (n, draws) in [(2, 1), (1, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[DIMIR_STRANDCATCHER, GRIZZLY_BEARS])
            .hand(P0, &[MURDER])
            .card_in_hand(P0, mill(n))
            .library(P0, &[FOREST; 6])
            .mana(P0, ManaType::Black, 3)
            .build();
        let miller = s.find_in_hand_named(P0, "Miller").unwrap();
        let s = resolve_top(&cast_from(&s, P0, miller, vec![], Payment::default()).unwrap());
        let s = if n == 1 {
            // A creature that died came from the battlefield; Murder didn't,
            // so it isn't cast: two cards only.
            s
        } else {
            let bears = bf(&s, P0, &GRIZZLY_BEARS);
            cast_all(&s, &MURDER, vec![obj(bears)])
        };
        let hand = s.player(P0).hand.len();
        let s = resolve_stack(&to_end_step(&s));
        assert_eq!(s.player(P0).hand.len(), hand + draws);
    }
}

/// A creature that died isn't one of the three cards.
#[test]
fn dimir_strandcatcher_doesnt_count_what_died() {
    let s = Scenario::new()
        .battlefield(P0, &[DIMIR_STRANDCATCHER, GRIZZLY_BEARS])
        .hand(P0, &[MURDER, SHOCK])
        .library(P0, &[FOREST; 6])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast_all(&s, &MURDER, vec![obj(bears)]);
    let s = cast_all(&s, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    let s = resolve_stack(&to_end_step(&s));
    assert!(s.player(P0).hand.is_empty());
}

/// Ecstatic Electromancer: prowess, and a rummage as it enters or attacks.
#[test]
fn ecstatic_electromancer_rummages() {
    let s = Scenario::new()
        .hand(P0, &[ECSTATIC_ELECTROMANCER, FOREST])
        .library(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast_all(&s, &ECSTATIC_ELECTROMANCER, vec![]);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let declined = resolve_stack(&choose(&s, P0, vec![]));
    assert!(declined.find_in_hand(P0, &SHOCK).is_none());
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let s = cast_all(&s, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(pt(&s, bf(&s, P0, &ECSTATIC_ELECTROMANCER)), (3, 4));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ECSTATIC_ELECTROMANCER])
        .hand(P0, &[FOREST])
        .library(P0, &[SHOCK])
        .build();
    let s = attack(&s, P0, &[bf(&s, P0, &ECSTATIC_ELECTROMANCER)], P1);
    assert!(resolve_stack(&s).pending.is_some());
}

/// Furious Spinesplitter: one counter for an opponent dealt damage this
/// turn, however often, and none for damage to you.
#[test]
fn furious_spinesplitter_grows_when_an_opponent_was_hurt() {
    for (targets, counters) in [(vec![P1, P1], 1), (vec![P0], 0), (vec![], 0)] {
        let mut s = Scenario::new()
            .battlefield(P0, &[FURIOUS_SPINESPLITTER])
            .hand(P0, &[SHOCK, SHOCK])
            .mana(P0, ManaType::Red, 2)
            .build();
        for p in targets {
            s = cast_all(&s, &SHOCK, vec![Target::Player(p)]);
        }
        let s = resolve_stack(&to_end_step(&s));
        assert_eq!(plus_ones(&s, bf(&s, P0, &FURIOUS_SPINESPLITTER)), counters);
    }
}

/// Herald of Ilharg: two +1/+1 counters for a creature spell, then damage
/// equal to its counters if the spell's mana value is 5 or greater.
#[test]
fn herald_of_ilharg_counts_its_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[HERALD_OF_ILHARG])
        .hand(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, SHOCK])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let herald = bf(&s, P0, &HERALD_OF_ILHARG);
    let paid = |units: std::ops::Range<usize>| Payment {
        pool: Some(units.collect()),
        ..Payment::default()
    };
    let s = resolve_stack(&cast(&s, P0, &GRIZZLY_BEARS, vec![], paid(0..2)));
    assert_eq!(plus_ones(&s, herald), 2);
    assert_eq!(s.player(P1).life, 20);
    let s = resolve_stack(&cast(&s, P0, &SERRA_ANGEL, vec![], paid(0..5)));
    assert_eq!(plus_ones(&s, herald), 4);
    assert_eq!(s.player(P1).life, 16);
    let s = cast_all(&s, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(plus_ones(&s, herald), 4, "not a creature spell");
}

/// It left before the ability resolved: its counters as it last existed.
#[test]
fn herald_of_ilharg_uses_its_last_counters_when_gone() {
    let s = Scenario::new()
        .battlefield(P0, &[HERALD_OF_ILHARG])
        .counters(P0, &HERALD_OF_ILHARG, CounterKind::PlusOnePlusOne, 3)
        .hand(P0, &[SERRA_ANGEL, MURDER])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let herald = bf(&s, P0, &HERALD_OF_ILHARG);
    let s = cast(
        &s,
        P0,
        &SERRA_ANGEL,
        vec![],
        Payment {
            pool: Some((0..5).collect()),
            ..Payment::default()
        },
    );
    let s = cast_all(&s, &MURDER, vec![obj(herald)]);
    assert!(s.find_in_graveyard(P0, &HERALD_OF_ILHARG).is_some());
    assert_eq!(s.player(P1).life, 17);
}

/// Lavinia, Foil to Conspiracy: investigates for the second spell only, and
/// makes {C}{C} only during an opponent's turn.
#[test]
fn lavinia_investigates_and_taps_on_an_opponents_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[LAVINIA_FOIL_TO_CONSPIRACY])
        .hand(P0, &[SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 3)
        .build();
    let lavinia = bf(&s, P0, &LAVINIA_FOIL_TO_CONSPIRACY);
    let mana = 2;
    assert!(activate(&s, P0, lavinia, mana, vec![], Payment::default()).is_err());
    let mut s = s;
    for clues in [0, 1, 1] {
        s = cast_all(&s, &SHOCK, vec![Target::Player(P1)]);
        assert_eq!(of_type(&s, P0, "Clue"), clues);
    }
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LAVINIA_FOIL_TO_CONSPIRACY])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let lavinia = bf(&s, P0, &LAVINIA_FOIL_TO_CONSPIRACY);
    let s = activate(&s, P0, lavinia, mana, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
}

/// Lonis, Genetics Expert: evolve's counter is one Clue; a Clue sacrificed
/// puts a counter on another creature, which is no Clue.
#[test]
fn lonis_investigates_as_many_times_as_counters_are_put() {
    let s = Scenario::new()
        .battlefield(P0, &[LONIS_GENETICS_EXPERT])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let lonis = bf(&s, P0, &LONIS_GENETICS_EXPERT);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment {
            pool: Some(vec![0, 1]),
            ..Payment::default()
        },
    ));
    assert_eq!(plus_ones(&s, lonis), 1);
    assert_eq!(of_type(&s, P0, "Clue"), 1);
    let clue = first_of_type(&s, P0, "Clue");
    let i = ability_index(&s, clue, "Draw a card");
    let s = activate(&s, P0, clue, i, vec![], Payment::from_pool()).unwrap();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let choose_target = |t: ObjectId| GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(t)],
    };
    assert!(apply(&s, choose_target(lonis), &ApplyFlags::NONE).is_err());
    let s = resolve_stack(&act(&s, choose_target(bears)));
    assert_eq!(plus_ones(&s, bears), 1);
    assert_eq!(of_type(&s, P0, "Clue"), 0);
    // Two counters at once: two Clues, from one trigger.
    let two = CardDefinition::instant(OracleId::new("test-grower"), "Grower", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
        },
    );
    let s = Scenario::new().card_in_hand(P0, two).add_to(&s);
    let grower = s.find_in_hand_named(P0, "Grower").unwrap();
    let s = cast_from(&s, P0, grower, vec![obj(lonis)], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(of_type(&resolve_top(&s), P0, "Clue"), 2);
}

/// Memory Vampire hits the opponent, with these players as its targets.
fn vampire_hits(targets: Vec<Target>, evidence: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MEMORY_VAMPIRE])
        .graveyard(P0, evidence)
        .library(P1, &[FOREST, GRIZZLY_BEARS, FOREST, SHOCK, FOREST])
        .library(P0, &[FOREST; 5])
        .build();
    let vampire = bf(&s, P0, &MEMORY_VAMPIRE);
    let s = attack(&s, P0, &[vampire], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    resolve_top(&choose_targets(&s, P0, targets))
}

/// Memory Vampire: "any number of target players each mill that many cards.
/// Then you may collect evidence 9. When you do, you may cast target nonland
/// card from defending player's graveyard without paying its mana cost."
#[test]
fn memory_vampire_mills_then_casts_from_the_defending_players_graveyard() {
    // Two Serra Angels: mana value 10.
    let s = vampire_hits(vec![Target::Player(P1)], &[SERRA_ANGEL, SERRA_ANGEL]);
    assert_eq!(s.player(P1).graveyard.len(), 4);
    let evidence = s.player(P0).graveyard.clone();
    let declined = pay(&s, P0, None);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
    let s = pay(
        &s,
        P0,
        Some(Payment {
            additional: vec![AdditionalCost::CollectEvidence(evidence)],
            ..Payment::default()
        }),
    );
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let target = |t: ObjectId| GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(t)],
    };
    assert!(apply(&s, target(forest), &ApplyFlags::NONE).is_err());
    let s = resolve_top(&act(&s, target(bears)));
    let s = resolve_stack(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Both players may be targets, or none; without enough evidence there's no
/// choice to make.
#[test]
fn memory_vampire_targets_any_number_of_players() {
    let both = vec![Target::Player(P0), Target::Player(P1)];
    let s = vampire_hits(both, &[]);
    assert_eq!(s.player(P0).graveyard.len(), 4);
    assert_eq!(s.player(P1).graveyard.len(), 4);
    assert!(s.pending.is_none(), "four lands have mana value 0");
    let s = vampire_hits(vec![], &[SERRA_ANGEL, SERRA_ANGEL]);
    assert_eq!(s.player(P1).graveyard.len(), 0);
    assert!(s.pending.is_some(), "evidence can still be collected");
}

/// Ordruun Mentor: mentor, and "Whenever you attack a player, target
/// creature that's attacking that player gains first strike".
#[test]
fn ordruun_mentor_gives_an_attacker_first_strike() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ORDRUUN_MENTOR, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[JACE_BELEREN])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let jace = bf(&s, P1, &JACE_BELEREN);
    // It triggers without attacking itself; the giant attacks Jace.
    let mixed = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![
                AttackDeclaration {
                    attacker: bears,
                    target: AttackTarget::Player(P1),
                },
                AttackDeclaration {
                    attacker: giant,
                    target: AttackTarget::Planeswalker(jace),
                },
            ],
        )
        .build(),
    );
    let target = |t: ObjectId| GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(t)],
    };
    assert!(apply(&mixed, target(giant), &ApplyFlags::NONE).is_err());
    let mixed = resolve_stack(&act(&mixed, target(bears)));
    assert!(mixed.has_keyword(bears, Keyword::FirstStrike));
    // Attacking only a planeswalker doesn't trigger it.
    let walker = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: giant,
                target: AttackTarget::Planeswalker(jace),
            }],
        )
        .build(),
    );
    assert!(walker.pending.is_none() && walker.stack.is_empty());
}

/// Resonance Technician: "you may discard a card. If you do, investigate
/// twice."
#[test]
fn resonance_technician_discards_for_two_clues() {
    let s = Scenario::new()
        .hand(P0, &[RESONANCE_TECHNICIAN, FOREST])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = cast_all(&s, &RESONANCE_TECHNICIAN, vec![]);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert_eq!(of_type(&choose(&s, P0, vec![]), P0, "Clue"), 0);
    assert_eq!(of_type(&choose(&s, P0, vec![forest]), P0, "Clue"), 2);
}

/// "{T}, Tap X untapped artifacts you control: Copy target instant or
/// sorcery spell you control with mana value X."
#[test]
fn resonance_technician_copies_a_spell_of_mana_value_x() {
    let s = Scenario::new()
        .battlefield(P0, &[RESONANCE_TECHNICIAN, SOL_RING, ORNITHOPTER])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let technician = bf(&s, P0, &RESONANCE_TECHNICIAN);
    let ring = bf(&s, P0, &SOL_RING);
    let ornithopter = bf(&s, P0, &ORNITHOPTER);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let i = ability_index(&s, technician, "Copy target");
    let copy = |artifacts: &[ObjectId], x: u32| {
        activate_x(
            &s,
            P0,
            technician,
            i,
            vec![obj(shock)],
            tapping(artifacts),
            x,
        )
    };
    assert!(copy(&[ring, ornithopter], 2).is_err(), "mana value 1");
    assert!(copy(&[], 1).is_err());
    let mut s = resolve_top(&copy(&[ring], 1).unwrap());
    if s.pending.is_some() {
        s = act(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Player(P1)],
            },
        );
    }
    assert_eq!(resolve_stack(&s).player(P1).life, 16);
}

/// Scuttling Sentinel: the other creature gets a counter, is only blue, a
/// Crab besides its types, and has hexproof, until end of turn.
#[test]
fn scuttling_sentinel_makes_a_blue_crab() {
    let s = Scenario::new()
        .hand(P0, &[SCUTTLING_SENTINEL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast_all(&s, &SCUTTLING_SENTINEL, vec![]);
    let s = resolve_stack(&choose_targets(&s, P0, vec![obj(bears)]));
    let c = s.characteristics(bears).unwrap();
    assert!(c.has_subtype("Crab") && c.has_subtype("Bear"));
    assert_eq!(c.colors, vec![Color::Blue]);
    assert!(s.has_keyword(bears, Keyword::Hexproof));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let c = s.characteristics(bears).unwrap();
    assert!(!c.has_subtype("Crab"));
    assert_eq!(c.colors, vec![Color::Green]);
    assert!(!s.has_keyword(bears, Keyword::Hexproof));
    assert_eq!(pt(&s, bears), (3, 3));
}

/// Sludge Titan: "mill five cards. You may put a creature card and/or a land
/// card from among them into your hand."
#[test]
fn sludge_titan_takes_a_creature_and_a_land() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SLUDGE_TITAN])
        .graveyard(P0, &[HILL_GIANT])
        .library(
            P0,
            &[GRIZZLY_BEARS, FOREST, SHOCK, SERRA_ANGEL, ISLAND, SWAMP],
        )
        .build();
    let s = resolve_top(&attack(&s, P0, &[bf(&s, P0, &SLUDGE_TITAN)], P1));
    assert_eq!(s.player(P0).graveyard.len(), 6);
    let at = |card: OracleId| s.find_in_graveyard(P0, &card).unwrap();
    let pick = |cards: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: cards,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(vec![at(GRIZZLY_BEARS), at(SERRA_ANGEL)]).is_err());
    assert!(pick(vec![at(FOREST), at(ISLAND)]).is_err());
    assert!(pick(vec![at(SHOCK)]).is_err());
    assert!(pick(vec![at(HILL_GIANT)]).is_err(), "it wasn't milled");
    assert!(pick(vec![]).is_ok());
    assert!(pick(vec![at(FOREST)]).is_ok());
    let both = pick(vec![at(SERRA_ANGEL), at(ISLAND)]).unwrap();
    assert_eq!(both.player(P0).hand.len(), 2);
    assert_eq!(both.player(P0).graveyard.len(), 4);
}

/// Stampede Surfer: a 2/2 Boar tapped and attacking the opponent, though the
/// Surfer attacks a planeswalker.
#[test]
fn stampede_surfer_brings_a_boar() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STAMPEDE_SURFER])
        .battlefield(P1, &[JACE_BELEREN])
        .build();
    let surfer = bf(&s, P0, &STAMPEDE_SURFER);
    let jace = bf(&s, P1, &JACE_BELEREN);
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: surfer,
                target: AttackTarget::Planeswalker(jace),
            }],
        )
        .build(),
    );
    let s = resolve_stack(&s);
    assert!(s.pending.is_none());
    let boar = s.object(first_of_type(&s, P0, "Boar")).unwrap();
    assert!(boar.tapped);
    assert_eq!(boar.attacking, Some(AttackTarget::Player(P1)));
    let s = to_end_step(&s);
    assert_eq!(s.player(P1).life, 18);
}

/// Suppressor Skyguard: with two players, the attacking player has no other
/// opponent, so it never triggers.
#[test]
fn suppressor_skyguard_needs_another_opponent() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SUPPRESSOR_SKYGUARD])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = attack(&s, P1, &[bf(&s, P1, &HILL_GIANT)], P0);
    assert!(s.stack.is_empty());
    assert_eq!(to_end_step(&s).player(P0).life, 17);
}

/// With a third player it does: unless that player is attacked too.
#[test]
fn suppressor_skyguard_prevents_damage_when_another_opponent_is_spared() {
    let p2 = PlayerId(2);
    for (spared, life) in [(true, 20), (false, 17)] {
        let s = Scenario::new()
            .players(3)
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[SUPPRESSOR_SKYGUARD])
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
            .build();
        let to = |attacker: ObjectId, p: PlayerId| AttackDeclaration {
            attacker,
            target: AttackTarget::Player(p),
        };
        let mut attackers = vec![to(bf(&s, P1, &HILL_GIANT), P0)];
        if !spared {
            attackers.push(to(bf(&s, P1, &GRIZZLY_BEARS), p2));
        }
        let s = act(&s, GameAction::declare_attackers(P1, attackers).build());
        assert_eq!(s.stack.len(), usize::from(spared));
        assert_eq!(to_end_step(&s).player(P0).life, life);
    }
}

/// Syndicate Heavy: extort, and "if you gained 4 or more life this turn,
/// investigate" once at each end step.
#[test]
fn syndicate_heavy_investigates_after_four_life() {
    let gain = |n: i32| {
        CardDefinition::instant(OracleId::new("test-healer"), "Healer", "{0}")
            .spell(vec![], Effect::gain_life(n))
    };
    for (n, clues) in [(3, 0), (4, 1), (9, 1)] {
        let s = Scenario::new()
            .battlefield(P0, &[SYNDICATE_HEAVY])
            .card_in_hand(P0, gain(n))
            .build();
        let healer = s.find_in_hand_named(P0, "Healer").unwrap();
        let s = cast_from(&s, P0, healer, vec![], Payment::default()).unwrap();
        let mut s = resolve_top(&s);
        if s.pending.is_some() {
            s = pay(&s, P0, None);
        }
        let s = resolve_stack(&to_end_step(&resolve_stack(&s)));
        assert_eq!(of_type(&s, P0, "Clue"), clues, "gained {n}");
    }
    let s = Scenario::new()
        .battlefield(P0, &[SYNDICATE_HEAVY])
        .hand(P0, &[ORNITHOPTER])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &ORNITHOPTER, vec![], Payment::default()));
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
}

/// Tribune of Rot: a Saproling for each creature card milled.
#[test]
fn tribune_of_rot_makes_saprolings() {
    for (library, saprolings) in [
        ([GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL], 2),
        ([FOREST, HILL_GIANT, SERRA_ANGEL], 1),
        ([FOREST, SHOCK, SERRA_ANGEL], 0),
    ] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[TRIBUNE_OF_ROT])
            .library(P0, &library)
            .build();
        let s = resolve_stack(&attack(&s, P0, &[bf(&s, P0, &TRIBUNE_OF_ROT)], P1));
        assert_eq!(s.player(P0).graveyard.len(), 2);
        assert_eq!(of_type(&s, P0, "Saproling"), saprolings);
    }
}

/// Undercover Butler: unblockable when it attacks the player with the most
/// life or tied for it; not for a planeswalker.
#[test]
fn undercover_butler_slips_past_the_leader() {
    for (theirs, unblockable) in [(20, true), (21, true), (19, false)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .life(P1, theirs)
            .battlefield(P0, &[UNDERCOVER_BUTLER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build();
        let butler = bf(&s, P0, &UNDERCOVER_BUTLER);
        let s = attack(&s, P0, &[butler], P1);
        assert_eq!(s.stack.len(), usize::from(unblockable));
        let s = resolve_stack(&s);
        assert_eq!(
            can_block(&s, bf(&s, P1, &GRIZZLY_BEARS), butler),
            !unblockable
        );
    }
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[UNDERCOVER_BUTLER])
        .battlefield(P1, &[JACE_BELEREN])
        .build();
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: bf(&s, P0, &UNDERCOVER_BUTLER),
                target: AttackTarget::Planeswalker(bf(&s, P1, &JACE_BELEREN)),
            }],
        )
        .build(),
    );
    assert!(s.stack.is_empty());
}

/// Unruly Krasis: another creature's base power and toughness become its
/// power, under counters; and adapt 3.
#[test]
fn unruly_krasis_sets_another_creatures_size() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[UNRULY_KRASIS, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &UNRULY_KRASIS, CounterKind::PlusOnePlusOne, 2)
        .build();
    let krasis = bf(&s, P0, &UNRULY_KRASIS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[krasis], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(pt(&option(&s, P0, 0), bears), (3, 3));
    assert_eq!(pt(&option(&s, P0, 1), bears), (7, 7));
    let s = Scenario::new()
        .battlefield(P0, &[UNRULY_KRASIS])
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let adapt = |s: &GameState| {
        resolve_top(&use_ability(s, P0, &UNRULY_KRASIS, "Adapt 3", vec![]).unwrap())
    };
    let s = adapt(&s);
    let krasis = bf(&s, P0, &UNRULY_KRASIS);
    assert_eq!(pt(&s, krasis), (7, 7));
    assert_eq!(pt(&adapt(&s), krasis), (7, 7), "it has counters already");
}

/// Vernal Sovereign: an Elemental as big as your team, entering and
/// attacking.
#[test]
fn vernal_sovereign_makes_elementals() {
    let s = Scenario::new()
        .hand(P0, &[VERNAL_SOVEREIGN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast_all(&s, &VERNAL_SOVEREIGN, vec![]);
    let token = s.permanents().find(|o| o.card.is_token).unwrap().id;
    assert_eq!(pt(&s, token), (3, 3));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VERNAL_SOVEREIGN])
        .build();
    let s = resolve_stack(&attack(&s, P0, &[bf(&s, P0, &VERNAL_SOVEREIGN)], P1));
    assert_eq!(s.permanents().filter(|o| o.card.is_token).count(), 1);
}

/// Aegis of the Legion: +1/+1 and mentor; "whenever equipped creature
/// mentors a creature, put a shield counter on that creature".
#[test]
fn aegis_of_the_legion_shields_the_student() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[AEGIS_OF_THE_LEGION, HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = use_ability(&s, P0, &AEGIS_OF_THE_LEGION, "Equip", vec![obj(giant)]).unwrap();
    let s = resolve_top(&s);
    assert_eq!(pt(&s, giant), (4, 4));
    let s = attack(&to_declare_attackers(&s), P0, &[giant, bears], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(plus_ones(&s, bears), 1);
    let shields = |s: &GameState, id| s.object(id).unwrap().counter(&CounterKind::shield());
    assert_eq!(shields(&s, bears), 0);
    let s = resolve_top(&s);
    assert_eq!(shields(&s, bears), 1);
    assert_eq!(shields(&s, giant), 0);
}

/// Frenzied Gorespawn: the opponent's creature is goaded (it must attack);
/// creatures attacking an opponent gain menace.
#[test]
fn frenzied_gorespawn_goads_and_frightens() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FRENZIED_GORESPAWN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let s = play(&s, P0, &FRENZIED_GORESPAWN, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    assert_eq!(s.goaders(giant), vec![P0]);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[bears], P1));
    assert!(s.has_keyword(bears, Keyword::Menace));
    let gorespawn = bf(&s, P0, &FRENZIED_GORESPAWN);
    assert!(
        !s.has_keyword(gorespawn, Keyword::Menace),
        "it isn't attacking"
    );
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::DeclareAttackers
    });
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    let s = attack(&s, P1, &[giant], P0);
    assert!(s.stack.is_empty(), "you aren't one of your opponents");
    let s = advance_until(&s, |s| s.turn.active_player == P0);
    assert!(s.goaders(giant).is_empty());
}

/// Incriminating Impetus: the creature is suspected as it enters (menace,
/// can't block), gets +2/+2 and is goaded while enchanted.
#[test]
fn incriminating_impetus_frames_a_creature() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[INCRIMINATING_IMPETUS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &INCRIMINATING_IMPETUS, vec![obj(giant)]);
    assert_eq!(pt(&s, giant), (5, 5));
    assert_eq!(s.goaders(giant), vec![P0]);
    assert!(!s.has_keyword(giant, Keyword::Menace));
    let s = resolve_top(&s);
    assert!(s.object(giant).unwrap().suspected);
    assert!(s.has_keyword(giant, Keyword::Menace));
}

/// Corporeal Projection: the target gains myriad; overloaded, each creature
/// you control does.
#[test]
fn corporeal_projection_gives_myriad_to_one_or_to_each() {
    for overloaded in [false, true] {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .hand(P0, &[CORPOREAL_PROJECTION])
            .mana(P0, ManaType::Blue, 4)
            .mana(P0, ManaType::Red, 3)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        let (targets, payment) = if overloaded {
            let overload = Payment {
                alternative: Some(AlternativeCost::Overload),
                ..Payment::from_pool()
            };
            (vec![], overload)
        } else {
            (vec![obj(bears)], Payment::from_pool())
        };
        let s = resolve_top(&cast(&s, P0, &CORPOREAL_PROJECTION, targets, payment));
        let s = attack(&to_declare_attackers(&s), P0, &[bears, giant], P1);
        assert_eq!(s.stack.len(), if overloaded { 2 } else { 1 });
    }
}

/// Frenzied Gorespawn: rule 603.2c: "those creatures" are the ones that
/// attacked, one that's no longer attacking among them.
#[test]
fn frenzied_gorespawn_frightens_with_a_creature_removed_from_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[FRENZIED_GORESPAWN, GRIZZLY_BEARS, RECONNAISSANCE])
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let back = bf(&s, P0, &RECONNAISSANCE);
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let home = vec![obj(bears)];
    let s = resolve_top(&activate(&s, P0, back, 0, home, Payment::default()).unwrap());
    let s = resolve_top(&s);
    assert!(s.has_keyword(bears, Keyword::Menace));
}
