//! New Capenna Commander, green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// How many permanents of this name `player` controls.
fn named_on(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name.trim_end_matches(" Token") == name)
        .collect()
}

fn to_end_step_trigger(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::End && (s.pending.is_some() || !s.stack.is_empty())
    })
}

/// Boxing Ring: a creature entering fights only a creature with its mana
/// value; then, and only while the creature that fought is there, the Ring
/// makes a Treasure.
#[test]
fn boxing_ring_matches_mana_values_and_pays_the_winner() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BOXING_RING])
        .hand(P0, &[HILL_GIANT, SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS, SIEGE_RHINO, SAVANNAH_LIONS])
        .build();
    let ring = bf(&s, P0, &BOXING_RING);
    let treasure = ability_index(&s, ring, "Create a Treasure");
    let try_treasure =
        |s: &GameState| activate(s, P0, ring, treasure, vec![], Payment::from_pool());
    assert!(try_treasure(&s).is_err(), "nothing fought");
    let (bears, rhino) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &SIEGE_RHINO));
    let s = play(&s, P0, &HILL_GIANT, vec![]);
    let pick = |t: ObjectId| {
        let a = GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(t)],
        };
        apply(&s, a, &ApplyFlags::NONE)
    };
    assert!(pick(bears).is_err(), "mana value 2, not 4");
    // The Giant (3/3) fights the Rhino (4/5) and dies.
    let lost = resolve_top(&pick(rhino).unwrap());
    assert!(lost.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(try_treasure(&lost).is_err(), "only winners get prizes");
    // A Giant that didn't lose: the Lions fight their like and both die, so
    // pump the Giant instead.
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BOXING_RING])
        .hand(P0, &[SIEGE_RHINO])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let ring = bf(&s, P0, &BOXING_RING);
    let s = play(&s, P0, &SIEGE_RHINO, vec![]);
    let giant = bf(&s, P1, &HILL_GIANT);
    let mut s = s;
    for _ in 0..3 {
        if s.pending.is_some() {
            s = choose_targets(&s, P0, vec![obj(giant)]);
        }
        if !s.stack.is_empty() {
            s = resolve_top(&s);
        }
    }
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let s = activate(&s, P0, ring, treasure, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(named_on(&s, P0, "Treasure").len(), 1);
}

/// Caldaia Guardian: itself, and others with mana value 4 or more (not
/// less), dying each make two Citizens. Blitzed, it also draws a card.
#[test]
fn caldaia_guardian_makes_citizens() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CALDAIA_GUARDIAN, HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[MURDER, MURDER, MURDER])
        .build();
    let mut s = s;
    for (card, citizens) in [(GRIZZLY_BEARS, 0), (HILL_GIANT, 2), (CALDAIA_GUARDIAN, 4)] {
        let id = bf(&s, P0, &card);
        s = play(&s, P0, &MURDER, vec![obj(id)]);
        s = resolve_stack(&s);
        assert_eq!(named_on(&s, P0, "Citizen").len(), citizens, "{card}");
    }
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CALDAIA_GUARDIAN])
        .unknown_library(P0, 3)
        .build();
    let blitz = Payment {
        alternative: Some(AlternativeCost::Blitz),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &CALDAIA_GUARDIAN, vec![], blitz));
    let s = through_end_step(&s);
    assert!(s.find_in_graveyard(P0, &CALDAIA_GUARDIAN).is_some());
    assert_eq!(named_on(&s, P0, "Citizen").len(), 2);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Crash the Party: a tapped Rhino Warrior for each tapped creature you
/// control (not untapped ones, noncreatures or theirs).
#[test]
fn crash_the_party_counts_tapped_creatures() {
    let s = plenty(Scenario::new(), P0)
        .battlefield_tapped(P0, &[GRIZZLY_BEARS, HILL_GIANT, SOL_RING])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[CRASH_THE_PARTY])
        .build();
    let s = play(&s, P0, &CRASH_THE_PARTY, vec![]);
    let rhinos = named_on(&s, P0, "Rhino Warrior");
    assert_eq!(rhinos.len(), 2);
    assert!(rhinos.iter().all(|id| s.object(*id).unwrap().tapped));
    assert_eq!(pt(&s, rhinos[0]), (4, 4));
}

/// Dodgy Jalopy: its power is the greatest mana value among creatures you
/// control, in the graveyard too, and scavenge counts it as it was there
/// whatever dies in response.
#[test]
fn dodgy_jalopy_scavenges_with_its_graveyard_power() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[DODGY_JALOPY, HILL_GIANT, GRIZZLY_BEARS])
        .graveyard(P0, &[DODGY_JALOPY])
        .hand(P0, &[MURDER])
        .build();
    let jalopy = bf(&s, P0, &DODGY_JALOPY);
    let chars = s.characteristics(jalopy).unwrap();
    assert_eq!((chars.power, chars.toughness), (Some(4), Some(5)));
    let card = s.find_in_graveyard(P0, &DODGY_JALOPY).unwrap();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let scavenge = ability_index(&s, card, "Scavenge");
    let s = activate(
        &s,
        P0,
        card,
        scavenge,
        vec![obj(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &DODGY_JALOPY).is_none(), "a cost");
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![obj(giant)]));
    assert_eq!(pt(&s, bears), (6, 6));
    // The Bears are now the greatest mana value.
    assert_eq!(s.characteristics(jalopy).unwrap().power, Some(2));
}

fn shields(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::shield())
}

/// Family's Favor: the attacker gets a shield counter and, connecting,
/// trades it for a card; with the counter gone first, no card.
#[test]
fn familys_favor_trades_the_shield_for_a_card() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FAMILYS_FAVOR, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bears], P1);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![obj(bears)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(shields(&s, bears), 1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let hit = resolve_top(&s);
    assert_eq!(shields(&hit, bears), 0);
    assert_eq!(hit.player(P0).hand.len(), 1);
    // Destroyed in response, it loses the shield instead, and draws nothing.
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .add_to(&s);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![obj(bears)]);
    assert_eq!(shields(&s, bears), 0);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// First Responder: returning another creature gives it that many +1/+1
/// counters as the creature had power (a pump included); declined, nothing.
#[test]
fn first_responder_counts_the_returned_power() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRST_RESPONDER, GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .build();
    let responder = bf(&s, P0, &FIRST_RESPONDER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&to_end_step_trigger(&s));
    let no = option(&s, P0, 0);
    assert_eq!(pt(&no, responder), (3, 3));
    assert!(no.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = option(&s, P0, 1);
    let choosing = GameAction::ChooseObjects {
        player: P0,
        objects: vec![responder],
    };
    assert!(apply(&s, choosing, &ApplyFlags::NONE).is_err(), "another");
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(pt(&s, responder), (7, 7));
    // Alone, there's nothing to offer.
    let s = Scenario::new().battlefield(P0, &[FIRST_RESPONDER]).build();
    assert!(resolve_top(&to_end_step_trigger(&s)).pending.is_none());
}

/// Killer Service: one Food in a two-player game; at the end step {2} and
/// any token buy a Rhino Warrior, or neither is paid.
#[test]
fn killer_service_trades_a_token_for_a_rhino() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FOREST, FOREST, GRIZZLY_BEARS])
        .hand(P0, &[KILLER_SERVICE])
        .build();
    let s = resolve_top(&play(&s, P0, &KILLER_SERVICE, vec![]));
    let food = named_on(&s, P0, "Food");
    assert_eq!(food.len(), 1);
    let s = resolve_top(&to_end_step_trigger(&s));
    let no = pay(&s, P0, None);
    assert_eq!(named_on(&no, P0, "Food").len(), 1);
    assert!(named_on(&no, P0, "Rhino Warrior").is_empty());
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let paying = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::tap(&forests)
    };
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let refused = GameAction::PayCost {
        player: P0,
        payment: Some(paying(bears)),
    };
    assert!(
        apply(&s, refused, &ApplyFlags::NONE).is_err(),
        "not a token"
    );
    let yes = pay(&s, P0, Some(paying(food[0])));
    assert!(named_on(&yes, P0, "Food").is_empty());
    assert_eq!(named_on(&yes, P0, "Rhino Warrior").len(), 1);
}

/// Next of Kin: only a creature card with lesser mana value may come; the
/// Aura follows it at the next end step. Declined, it stays put.
#[test]
fn next_of_kin_follows_the_smaller_creature() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &NEXT_OF_KIN, P0, &HILL_GIANT)
        .hand(P0, &[MURDER, GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&play(&s, P0, &MURDER, vec![obj(giant)]));
    let same = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let choosing = GameAction::ChooseObjects {
        player: P0,
        objects: vec![same],
    };
    assert!(
        apply(&s, choosing, &ApplyFlags::NONE).is_err(),
        "same value"
    );
    let none = through_end_step(&choose(&s, P0, vec![]));
    assert!(none.find_in_graveyard(P0, &NEXT_OF_KIN).is_some());
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.find_in_graveyard(P0, &NEXT_OF_KIN).is_some());
    let s = through_end_step(&s);
    let aura = bf(&s, P0, &NEXT_OF_KIN);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bears));
}

/// Next of Kin: "from your hand or from the command zone": a creature card
/// you own there.
#[test]
fn next_of_kin_follows_a_creature_from_the_command_zone() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &NEXT_OF_KIN, P0, &HILL_GIANT)
        .hand(P0, &[MURDER])
        .command_zone(P0, &[GRIZZLY_BEARS])
        .command_zone(P1, &[LLANOWAR_ELVES])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&play(&s, P0, &MURDER, vec![obj(giant)]));
    let there = |card: &OracleId| {
        let mut all = s.objects.values();
        all.find(|o| o.card.oracle_id.as_ref() == Some(card))
            .unwrap()
            .id
    };
    let theirs = GameAction::ChooseObjects {
        player: P0,
        objects: vec![there(&LLANOWAR_ELVES)],
    };
    assert!(apply(&s, theirs, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![there(&GRIZZLY_BEARS)]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = through_end_step(&s);
    let aura = bf(&s, P0, &NEXT_OF_KIN);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bears));
}

/// Next of Kin: nothing has lesser mana value than a creature with mana
/// value 0.
#[test]
fn next_of_kin_finds_nothing_under_mana_value_zero() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MEMNITE])
        .attached(P0, &NEXT_OF_KIN, P0, &MEMNITE)
        .hand(P0, &[MURDER, ORNITHOPTER])
        .build();
    let memnite = bf(&s, P0, &MEMNITE);
    let s = resolve_top(&play(&s, P0, &MURDER, vec![obj(memnite)]));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_in_hand(P0, &ORNITHOPTER).is_some());
}

/// Scepter of Celebration: +2/+0 and trample; the equipped creature's
/// combat damage to a player makes that many Citizens.
#[test]
fn scepter_of_celebration_makes_citizens_for_the_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SCEPTER_OF_CELEBRATION, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (4, 2));
    let s = resolve_stack(&hit_unblocked(&s, bears));
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(named_on(&s, P0, "Citizen").len(), 4);
}

/// Bribe Taker: for each kind of counter among your permanents, one of that
/// kind, a +1/+1 counter, or nothing.
#[test]
fn bribe_taker_takes_a_counter_for_each_kind() {
    let charge = CounterKind::Named("charge".into());
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SOL_RING, GRIZZLY_BEARS])
        .counters(P0, &SOL_RING, charge.clone(), 2)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::shield(), 1)
        .hand(P0, &[BRIBE_TAKER])
        .build();
    let s = resolve_top(&play(&s, P0, &BRIBE_TAKER, vec![]));
    let taker = bf(&s, P0, &BRIBE_TAKER);
    let mut open = vec![s];
    let mut ends: Vec<(u32, u32, u32)> = vec![];
    while let Some(s) = open.pop() {
        if s.pending.is_some() {
            open.extend((0..2).map(|i| option(&s, P0, i)));
            continue;
        }
        let n = |k: &CounterKind| s.object(taker).unwrap().counter(k);
        ends.push((
            n(&CounterKind::PlusOnePlusOne),
            n(&charge),
            n(&CounterKind::shield()),
        ));
    }
    ends.sort();
    ends.dedup();
    let every = [
        (0, 0, 0),
        (0, 0, 1),
        (0, 1, 0),
        (0, 1, 1),
        (1, 0, 0),
        (1, 0, 1),
        (1, 1, 0),
        (2, 0, 0),
    ];
    assert_eq!(ends, every);
}

/// Park Heights Maverick: no small blockers; hitting a player or dying, it
/// proliferates.
#[test]
fn park_heights_maverick_proliferates() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PARK_HEIGHTS_MAVERICK, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .life(P1, 10)
        .step(Step::DeclareAttackers)
        .build();
    let maverick = bf(&s, P0, &PARK_HEIGHTS_MAVERICK);
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let attacking = attack(&s, P0, &[maverick], P1);
    assert!(attacking.stack.is_empty(), "P1 hasn't the most life");
    let blocks = to_declare_blockers(&attacking);
    assert!(try_declare_blocks(&blocks, P1, &[(bears, maverick)]).is_err());
    assert!(try_declare_blocks(&blocks, P1, &[(giant, maverick)]).is_ok());
    let hit = advance_until(&attacking, |s| {
        s.player(P1).life < 10 && !s.stack.is_empty()
    });
    let s2 = choose_targets(&resolve_top(&hit), P0, vec![obj(mine)]);
    assert_eq!(pt(&s2, mine), (4, 4));
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PARK_HEIGHTS_MAVERICK, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[MURDER])
        .build();
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let maverick = bf(&s, P0, &PARK_HEIGHTS_MAVERICK);
    let died = resolve_top(&play(&s, P0, &MURDER, vec![obj(maverick)]));
    assert_eq!(
        pt(&choose_targets(&died, P0, vec![obj(mine)]), mine),
        (4, 4)
    );
}

/// Vivien's Stampede: melee, and a card at the next main phase for each
/// player dealt combat damage.
#[test]
fn viviens_stampede_draws_after_combat() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[VIVIENS_STAMPEDE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &VIVIENS_STAMPEDE, vec![]);
    assert!(s.has_keyword(bears, Keyword::Vigilance) && s.has_keyword(bears, Keyword::Trample));
    let to_draw = |attackers: &[ObjectId]| {
        let s = attack(&to_declare_attackers(&s), P0, attackers, P1);
        let s = advance_until(&s, |s| {
            s.turn.step == Step::PostcombatMain && s.stack.is_empty()
        });
        (s.player(P1).life, s.player(P0).hand.len())
    };
    assert_eq!(to_draw(&[bears]), (17, 1), "melee's +1/+1");
    assert_eq!(to_draw(&[]), (20, 0));
}
