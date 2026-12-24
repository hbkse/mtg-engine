//! Behaviour tests for the black Fallout Commander (PIP) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .map_or(0, |o| o.counter(&CounterKind::PlusOnePlusOne))
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

/// Both players' rad counters.
fn rads(s: &GameState) -> (u32, u32) {
    let of = |p| s.player(p).counter(&CounterKind::rad());
    (of(P0), of(P1))
}

fn attack_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    attack(&to_declare_attackers(s), P0, attackers, P1)
}

/// A creature of these types for the test.
fn dude(name: &str, types: &[&str], power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{1}", types, power, toughness)
}

/// "[Player] mills N cards", free.
fn mill(player: PlayerRef, n: i32) -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-mill"), "Mill", "{0}").spell(
        vec![],
        Effect::Mill {
            player,
            count: Amount::Fixed(n),
        },
    )
}

fn cast_mill(s: &GameState) -> GameState {
    let id = OracleId::new("test-mill");
    resolve_top(&cast(s, P0, &id, vec![], Payment::default()))
}

fn squad(times: u32) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Repeatable { instance: 0, times }],
        ..Payment::from_pool()
    }
}

/// Bloatfly Swarm enters with five +1/+1 counters; damage to it is prevented
/// and removes that many, and each player gets a rad counter for each one
/// removed (not for each damage).
#[test]
fn bloatfly_swarm_turns_damage_into_rad_counters() {
    let (s, swarm) = cast_creature(&BLOATFLY_SWARM, "{3}{B}");
    assert_eq!(pt(&s, swarm), (5, 5));
    let burn = |n| {
        CardDefinition::instant(OracleId::new("test-burn"), "Burn", "{0}")
            .spell(vec![TargetSpec::creature()], Effect::damage(n, 0usize))
    };
    let hit = |s: &GameState, n| {
        let s = Scenario::new().card_in_hand(P0, burn(n)).add_to(s);
        let target = vec![Target::Object(swarm)];
        let id = OracleId::new("test-burn");
        resolve_top(&cast(&s, P0, &id, target, Payment::default()))
    };
    let s = hit(&s, 2);
    assert_eq!(plus_ones(&s, swarm), 3);
    assert_eq!(s.object(swarm).unwrap().damage, 0);
    assert_eq!(rads(&s), (2, 2));
    let s = hit(&s, 7);
    assert!(s.find_on_battlefield(P0, &BLOATFLY_SWARM).is_none());
    assert_eq!(rads(&s), (5, 5), "three counters were removed");
}

/// Ruling: damage that can't be prevented is dealt, and the counters are
/// removed and the rad counters given all the same.
#[test]
fn bloatfly_swarm_with_unpreventable_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOATFLY_SWARM])
        .counters(P0, &BLOATFLY_SWARM, CounterKind::PlusOnePlusOne, 5)
        .permanent(
            P1,
            dude("Unleashed", &[], 1, 1)
                .with_ability(Ability::Static(StaticAbility::damage_cant_be_prevented())),
        )
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let swarm = bf(&s, P0, &BLOATFLY_SWARM);
    let target = vec![Target::Object(swarm)];
    let s = resolve_top(&cast(&s, P0, &SHOCK, target, Payment::from_pool()));
    assert_eq!(plus_ones(&s, swarm), 3);
    assert_eq!(s.object(swarm).unwrap().damage, 2);
    assert_eq!(rads(&s), (2, 2));
}

/// Butch DeLoria counts each other Rogue and Snake you control once; the
/// ability makes another creature a Rogue with a menace counter.
#[test]
fn butch_deloria_recruits_and_counts_tunnel_snakes() {
    let s = Scenario::new()
        .battlefield(P0, &[BUTCH_DELORIA_TUNNEL_SNAKE, GRIZZLY_BEARS])
        .permanent(P0, dude("Both", &["Rogue", "Snake"], 1, 1))
        .permanent(P0, dude("Snake", &["Snake"], 1, 1))
        .permanent(P1, dude("Theirs", &["Rogue"], 1, 1))
        .mana(P0, ManaType::Black, 4)
        .build();
    let butch = bf(&s, P0, &BUTCH_DELORIA_TUNNEL_SNAKE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, butch, "Put a menace counter");
    let recruit = |id| {
        activate(
            &s,
            P0,
            butch,
            i,
            vec![Target::Object(id)],
            Payment::from_pool(),
        )
    };
    assert!(recruit(butch).is_err(), "another target creature");
    let attacked = resolve_top(&attack_with(&s, &[butch]));
    assert_eq!(pt(&attacked, butch), (4, 4), "Both and Snake");
    let s = resolve_top(&recruit(bears).unwrap());
    assert!(s.has_keyword(bears, Keyword::Menace));
    let types = s.characteristics(bears).unwrap();
    assert!(types.has_subtype("Rogue") && types.has_subtype("Bear"));
    let s = resolve_top(&attack_with(&s, &[butch]));
    assert_eq!(pt(&s, butch), (5, 5));
}

/// Feral Ghoul grows as your other creatures die, and leaves its power in
/// rad counters, as it last was on the battlefield.
#[test]
fn feral_ghoul_grows_and_irradiates_opponents() {
    let s = Scenario::new()
        .battlefield(P0, &[FERAL_GHOUL, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER, MURDER, SHOCK])
        .mana(P0, ManaType::Black, 6)
        .mana(P0, ManaType::Red, 1)
        .build();
    let ghoul = bf(&s, P0, &FERAL_GHOUL);
    assert!(s.has_keyword(ghoul, Keyword::Menace));
    let murder = |s: &GameState, id| {
        let paid = Payment::from_pool();
        resolve_stack(&cast(s, P0, &MURDER, vec![Target::Object(id)], paid))
    };
    let theirs = murder(&s, bf(&s, P1, &GRIZZLY_BEARS));
    assert_eq!(plus_ones(&theirs, ghoul), 0, "a creature you control");
    let s = murder(&s, bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(pt(&s, ghoul), (3, 3));
    let s = murder(&s, ghoul);
    assert_eq!(rads(&s), (0, 3));
}

/// Hancock counts counters of every kind on him for each other Zombie or
/// Mutant (once for both), and comes back with undying.
#[test]
fn hancock_pumps_zombies_and_mutants_by_his_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[HANCOCK_GHOULISH_MAYOR, GRIZZLY_BEARS])
        .permanent(P0, dude("Both", &["Zombie", "Mutant"], 1, 1))
        .permanent(P0, dude("Mutant", &["Mutant"], 1, 1))
        .permanent(P1, dude("Theirs", &["Zombie"], 1, 1))
        .counters(
            P0,
            &HANCOCK_GHOULISH_MAYOR,
            CounterKind::Named("charge".into()),
            1,
        )
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let named = |s: &GameState, p, name| {
        let id = s.find_on_battlefield_named(p, name).unwrap();
        pt(s, id)
    };
    assert_eq!(named(&s, P0, "Both"), (2, 2));
    assert_eq!(named(&s, P0, "Mutant"), (2, 2));
    assert_eq!(named(&s, P1, "Theirs"), (1, 1));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    let hancock = bf(&s, P0, &HANCOCK_GHOULISH_MAYOR);
    assert_eq!(pt(&s, hancock), (2, 1), "each other");
    let target = vec![Target::Object(hancock)];
    let s = resolve_stack(&cast(&s, P0, &MURDER, target, Payment::from_pool()));
    let hancock = bf(&s, P0, &HANCOCK_GHOULISH_MAYOR);
    assert_eq!(pt(&s, hancock), (3, 2));
    assert_eq!(named(&s, P0, "Both"), (2, 2), "one +1/+1 counter");
}

/// Infesting Radroach can't block, gives rad counters for combat damage, and
/// comes back from the graveyard when an opponent mills a nonland card.
#[test]
fn infesting_radroach_infects_and_returns() {
    let s = Scenario::new()
        .battlefield(P0, &[INFESTING_RADROACH])
        .build();
    let roach = bf(&s, P0, &INFESTING_RADROACH);
    let s = advance_until(&attack_with(&s, &[roach]), |s| !s.stack.is_empty());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(rads(&resolve_top(&s)), (0, 2));

    let blocking = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[INFESTING_RADROACH, HILL_GIANT])
        .build();
    let bears = bf(&blocking, P0, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack_with(&blocking, &[bears]));
    let block = |card: &OracleId| try_declare_blocks(&s, P1, &[(bf(&s, P1, card), bears)]);
    assert!(block(&INFESTING_RADROACH).is_err());
    assert!(block(&HILL_GIANT).is_ok());

    let buried = |who, cards: &[OracleId]| {
        Scenario::new()
            .graveyard(P0, &[INFESTING_RADROACH])
            .card_in_hand(P0, mill(who, 2))
            .library(P0, cards)
            .library(P1, cards)
            .build()
    };
    let s = cast_mill(&buried(PlayerRef::EachOpponent, &[SHOCK, FOREST]));
    assert_eq!(s.stack.len(), 1, "one nonland card");
    let s = resolve_top(&s);
    let back = option(&s, P0, 1);
    assert!(back.find_in_hand(P0, &INFESTING_RADROACH).is_some());
    let stays = option(&s, P0, 0);
    assert!(stays.find_in_graveyard(P0, &INFESTING_RADROACH).is_some());
    let s = cast_mill(&buried(PlayerRef::EachOpponent, &[SHOCK, GRIZZLY_BEARS]));
    assert_eq!(s.stack.len(), 2, "each nonland card");
    for (who, cards) in [
        (PlayerRef::EachOpponent, [FOREST, ISLAND]),
        (PlayerRef::Controller, [SHOCK, SHOCK]),
    ] {
        assert!(cast_mill(&buried(who, &cards)).stack.is_empty());
    }
}

/// Ruling: Infesting Radroach milled at the same time as an opponent's
/// nonland card sees it.
#[test]
fn infesting_radroach_milled_with_an_opponents_card() {
    let s = Scenario::new()
        .card_in_hand(P0, mill(PlayerRef::EachPlayer, 1))
        .library(P0, &[INFESTING_RADROACH])
        .library(P1, &[SHOCK])
        .build();
    let s = cast_mill(&s);
    assert!(s.find_in_graveyard(P0, &INFESTING_RADROACH).is_some());
    assert_eq!(s.stack.len(), 1);
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.find_in_hand(P0, &INFESTING_RADROACH).is_some());
}

/// Nuclear Fallout: -2X/-2X for every creature and X rad counters for each
/// player.
#[test]
fn nuclear_fallout_shrinks_twice_and_irradiates_once() {
    let s = Scenario::new()
        .hand(P0, &[NUCLEAR_FALLOUT])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &NUCLEAR_FALLOUT,
        vec![],
        1,
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bf(&s, P0, &HILL_GIANT)), (1, 1));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(rads(&s), (1, 1));
}

/// Ruthless Radrat's squad cost exiles four other cards from your graveyard
/// each time.
#[test]
fn ruthless_radrat_exiles_four_cards_for_each_copy() {
    let s = Scenario::new()
        .hand(P0, &[RUTHLESS_RADRAT])
        .graveyard(P0, &[FOREST; 8])
        .graveyard(P1, &[ISLAND; 4])
        .mana(P0, ManaType::Black, 3)
        .build();
    let yard = s.player(P0).graveyard.to_vec();
    let theirs = s.player(P1).graveyard.to_vec();
    let pay = |times, cards: &[ObjectId]| {
        let mut p = squad(times);
        p.additional
            .extend(cards.iter().map(|id| AdditionalCost::Exile(*id)));
        try_cast(&s, P0, &RUTHLESS_RADRAT, vec![], p)
    };
    assert!(pay(1, &yard[..3]).is_err());
    assert!(pay(2, &yard[..4]).is_err());
    assert!(pay(1, &theirs).is_err());
    for (times, exiled) in [(0, 0), (1, 4), (2, 8)] {
        let s = pay(times, &yard[..exiled]).unwrap();
        assert_eq!(s.player(P0).graveyard.len(), 8 - exiled);
        let s = resolve_stack(&s);
        let rats = s
            .permanents()
            .filter(|o| o.card.name == "Ruthless Radrat")
            .count();
        assert_eq!(rats, 1 + times as usize);
    }
}

/// Wasteland Raider: each copy the squad cost paid for enters too, each
/// making each player sacrifice a creature.
#[test]
fn wasteland_raider_brings_a_squad_and_costs_creatures() {
    let s = Scenario::new()
        .hand(P0, &[WASTELAND_RAIDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 6)
        .build();
    let raiders = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.name == "Wasteland Raider")
            .count()
    };
    let sacrifice = |s: &GameState| {
        // P1's only creature goes without a choice.
        let bears = bf(s, P0, &GRIZZLY_BEARS);
        choose(s, P0, vec![bears])
    };
    let alone = resolve_top(&cast(
        &s,
        P0,
        &WASTELAND_RAIDER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(alone.stack.len(), 1, "not paid");
    let alone = sacrifice(&resolve_top(&alone));
    assert_eq!(raiders(&alone), 1);
    assert!(alone.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let two = resolve_top(&cast(&s, P0, &WASTELAND_RAIDER, vec![], squad(1)));
    assert_eq!(two.stack.len(), 2);
    let mut two = two;
    while !two.stack.is_empty() || two.pending.is_some() {
        two = match &two.pending {
            // Any of P0's creatures.
            Some(_) => {
                let mine = two.permanents_controlled_by(P0);
                choose(&two, P0, vec![mine[0]])
            }
            None => resolve_top(&two),
        };
    }
    assert_eq!(raiders(&two), 1, "Bears and a Raider were sacrificed");
}

/// V.A.T.S. destroys any number of creatures with equal toughness; with
/// split second nothing answers it. (Toughness that changes before it
/// resolves is the engine suite's.)
#[test]
fn v_a_t_s_destroys_creatures_of_equal_toughness() {
    let s = Scenario::new()
        .hand(P0, &[V_A_T_S, SHOCK])
        .battlefield(P0, &[ORNITHOPTER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, ORNITHOPTER])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let theirs = |card| Target::Object(bf(&s, P1, card));
    let (bears, giant, thopter) = (
        theirs(&GRIZZLY_BEARS),
        theirs(&HILL_GIANT),
        theirs(&ORNITHOPTER),
    );
    let mine = Target::Object(bf(&s, P0, &ORNITHOPTER));
    let mut payment = Payment::from_pool();
    payment.additional.clear();
    let vats = |targets| try_cast(&s, P0, &V_A_T_S, targets, payment.clone());
    assert!(vats(vec![bears, giant]).is_err());
    let g = vats(vec![bears, thopter, mine]).unwrap();
    assert!(
        try_cast(
            &g,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let g = resolve_top(&g);
    let left: Vec<String> = g.permanents().map(|o| o.card.name.clone()).collect();
    assert_eq!(left, ["Hill Giant"]);
    assert!(vats(vec![]).is_ok(), "any number: none");
}

/// Damage from several creatures at once is all prevented, removes that many
/// counters in total, and gives a rad counter for each one removed.
#[test]
fn bloatfly_swarm_blocked_by_two_creatures() {
    let fight = |power: i32| {
        let flier = |name| dude(name, &["Bird"], power, 9).with_keywords(&[Keyword::Flying]);
        let s = Scenario::new()
            .battlefield(P0, &[BLOATFLY_SWARM])
            .counters(P0, &BLOATFLY_SWARM, CounterKind::PlusOnePlusOne, 5)
            .permanent(P1, flier("One"))
            .permanent(P1, flier("Two"))
            .build();
        let swarm = bf(&s, P0, &BLOATFLY_SWARM);
        let s = to_declare_blockers(&attack_with(&s, &[swarm]));
        let [one, two] = ["One", "Two"].map(|n| s.find_on_battlefield_named(P1, n).unwrap());
        let s = try_declare_blocks(&s, P1, &[(one, swarm), (two, swarm)]).unwrap();
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        (plus_ones(&s, swarm), rads(&s))
    };
    assert_eq!(fight(2), (1, (4, 4)));
    // Six damage, five counters.
    assert_eq!(fight(3), (0, (5, 5)));
}

/// Infesting Radroach's ability works only from the graveyard, and the
/// second of two finds a Radroach that has left it gone.
#[test]
fn infesting_radroach_returns_once_from_the_graveyard_only() {
    let s = Scenario::new()
        .battlefield(P0, &[INFESTING_RADROACH])
        .card_in_hand(P0, mill(PlayerRef::EachOpponent, 2))
        .library(P1, &[SHOCK, SHOCK])
        .build();
    assert!(cast_mill(&s).stack.is_empty());
    let s = Scenario::new()
        .graveyard(P0, &[INFESTING_RADROACH])
        .card_in_hand(P0, mill(PlayerRef::EachOpponent, 2))
        .library(P1, &[SHOCK, SHOCK])
        .build();
    let s = option(&resolve_top(&cast_mill(&s)), P0, 1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.pending.is_none(), "it isn't in your graveyard");
    assert!(s.find_in_hand(P0, &INFESTING_RADROACH).is_some());
}

fn mutants(s: &GameState, p: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == "Zombie Mutant Token")
        .count()
}

/// Screeching Scorchbeast: two rad counters for each player as it attacks;
/// a Zombie Mutant for each nonland card milled at once, whoever milled
/// (one trigger, the ruling), if you want.
#[test]
fn screeching_scorchbeast_breeds_from_milled_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[SCREECHING_SCORCHBEAST])
        .build();
    let beast = bf(&s, P0, &SCREECHING_SCORCHBEAST);
    assert!(s.has_keyword(beast, Keyword::Flying) && s.has_keyword(beast, Keyword::Menace));
    assert_eq!(rads(&resolve_top(&attack_with(&s, &[beast]))), (2, 2));

    let milling = |mine: &[OracleId], theirs: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[SCREECHING_SCORCHBEAST])
            .card_in_hand(P0, mill(PlayerRef::EachPlayer, 2))
            .card_in_hand(P0, mill(PlayerRef::EachPlayer, 2))
            .library(P0, mine)
            .library(P1, theirs)
            .build()
    };
    let s = milling(
        &[SHOCK, FOREST, SHOCK, FOREST],
        &[SHOCK, GRIZZLY_BEARS, FOREST, FOREST],
    );
    let first = cast_mill(&s);
    assert_eq!(first.stack.len(), 1, "both players' cards at once");
    let asked = resolve_top(&first);
    let yes = option(&asked, P0, 1);
    assert_eq!(mutants(&yes, P0), 3);
    let token = yes
        .find_on_battlefield_named(P0, "Zombie Mutant Token")
        .unwrap();
    assert_eq!(pt(&yes, token), (2, 2));
    let looks = yes.characteristics(token).unwrap();
    assert_eq!(looks.colors, [Color::Black]);
    assert!(looks.has_subtype("Zombie") && looks.has_subtype("Mutant"));
    // Done this turn: it doesn't trigger again.
    assert!(cast_mill(&yes).stack.is_empty());
    // Declined: it does.
    let no = option(&asked, P0, 0);
    assert_eq!(mutants(&no, P0), 0);
    let again = option(&resolve_top(&cast_mill(&no)), P0, 1);
    assert_eq!(mutants(&again, P0), 1);
    // Two triggers waiting: once one has been done, the other does nothing.
    let two = cast_mill(&first);
    assert_eq!(two.stack.len(), 2);
    let two = resolve_top(&option(&resolve_top(&two), P0, 1));
    assert!(two.pending.is_none() && two.stack.is_empty());
    assert_eq!(mutants(&two, P0), 1);

    let lands = milling(&[FOREST; 2], &[FOREST; 2]);
    assert!(cast_mill(&lands).stack.is_empty(), "nonland cards");
}

/// Vault 12: The Necropolis: three rad counters each; a Zombie Mutant for
/// each rad counter among both players as II resolves; then two +1/+1
/// counters on each of your Zombies and Mutants, once for both types.
#[test]
fn vault_12_the_necropolis_chapters() {
    let s = Scenario::new()
        .hand(P0, &[VAULT_12_THE_NECROPOLIS])
        .mana(P0, ManaType::Black, 6)
        .build();
    let vault = OracleId::clone(&VAULT_12_THE_NECROPOLIS);
    let s = resolve_stack(&cast(&s, P0, &vault, vec![], Payment::from_pool()));
    assert_eq!(rads(&s), (3, 3));

    // On P0's turn: II (over or under P0's own rad counters' ability, which
    // mills lands only).
    let second = |mine: u32, theirs: u32| {
        let mut s = Scenario::new()
            .turn(3)
            .step(Step::Upkeep)
            .battlefield(P0, &[VAULT_12_THE_NECROPOLIS, GRIZZLY_BEARS])
            .permanent(P0, dude("Zombie", &["Zombie"], 1, 1))
            .permanent(P1, dude("Theirs", &["Mutant"], 1, 1))
            .library(P0, &[FOREST; 20])
            .library(P1, &[FOREST; 20])
            .build();
        s.player_mut(P0).set_counter(CounterKind::rad(), mine);
        s.player_mut(P1).set_counter(CounterKind::rad(), theirs);
        let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
        resolve_stack(&s)
    };
    for (mine, theirs) in [(0, 0), (2, 0), (0, 3), (2, 3)] {
        let s = second(mine, theirs);
        assert_eq!(rads(&s), (mine, theirs));
        assert_eq!(mutants(&s, P0), (mine + theirs) as usize);
        assert_eq!(mutants(&s, P1), 0);
    }

    let s = second(1, 0);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0
            && s.turn.number > 3
            && s.turn.step == Step::PrecombatMain
            && !s.stack.is_empty()
    });
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &vault).is_none(), "sacrificed");
    let named = |p, name| pt(&s, s.find_on_battlefield_named(p, name).unwrap());
    assert_eq!(named(P0, "Zombie Mutant Token"), (4, 4), "once");
    assert_eq!(named(P0, "Zombie"), (3, 3));
    assert_eq!(named(P0, "Grizzly Bears"), (2, 2));
    assert_eq!(named(P1, "Theirs"), (1, 1));
}
