//! Midnight Hunt Commander (MIC): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// The state with plenty of mana in this player's pool.
fn full(s: &GameState, p: PlayerId) -> GameState {
    let mut s = s.clone();
    for m in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
        ManaType::Colorless,
    ] {
        s.player_mut(p).mana_pool.add(m, 12);
    }
    s
}

/// Casts a card from hand with plenty of mana and lets it resolve.
fn spell(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(&full(s, p), p, card, targets, Payment::from_pool()))
}

/// The permanents with this name a player controls (rule 111.4: a token's
/// name ends in "Token").
fn named_all(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| {
            s.characteristics(*id)
                .unwrap()
                .name
                .trim_end_matches(" Token")
                == name
        })
        .collect()
}

fn rejects(s: &GameState, p: PlayerId, objects: Vec<ObjectId>) -> bool {
    apply(
        s,
        GameAction::ChooseObjects { player: p, objects },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Casts it from the graveyard for its flashback cost with exactly `n` mana
/// of this color.
fn flashback(
    s: &GameState,
    card: &OracleId,
    mana: ManaType,
    n: u32,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let mut s = s.clone();
    s.player_mut(P0).mana_pool = Default::default();
    s.player_mut(P0).mana_pool.add(mana, n);
    let card = s.find_in_graveyard(P0, card).unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    cast_from(&s, P0, card, targets, payment)
}

// ----- Avacyn's Memorial ---------------------------------------------------------------------------------------------------

#[test]
fn avacyns_memorial_protects_your_legends() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[AVACYNS_MEMORIAL, ISAMARU_HOUND_OF_KONDA, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[ISAMARU_HOUND_OF_KONDA])
        .build();
    let safe = |p, c: OracleId| s.has_keyword(bf(&s, p, &c), Keyword::Indestructible);
    assert!(safe(P0, AVACYNS_MEMORIAL) && safe(P0, ISAMARU_HOUND_OF_KONDA));
    assert!(!safe(P0, GRIZZLY_BEARS) && !safe(P1, ISAMARU_HOUND_OF_KONDA));
}

// ----- Celestial Judgment ----------------------------------------------------------------------------------------------------

#[test]
fn celestial_judgment_spares_one_creature_of_each_power() {
    let s = Scenario::new()
        .hand(P0, &[CELESTIAL_JUDGMENT])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES, HILL_GIANT])
        .build();
    let s = spell(&s, P0, &CELESTIAL_JUDGMENT, vec![]);
    let my_bears = bf(&s, P0, &GRIZZLY_BEARS);
    let their_bears = bf(&s, P1, &GRIZZLY_BEARS);
    let my_giant = bf(&s, P0, &HILL_GIANT);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    assert!(
        rejects(&s, P0, vec![my_bears, my_giant]),
        "one of each power"
    );
    assert!(rejects(&s, P0, vec![my_bears, their_bears, my_giant]));
    assert!(rejects(&s, P0, vec![]));
    let s = choose(&s, P0, vec![my_giant, their_bears, elves]);
    assert_eq!(s.permanents_controlled_by(P0), vec![my_giant]);
    assert_eq!(s.permanents_controlled_by(P1).len(), 2);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

// ----- Curse of Conformity ------------------------------------------------------------------------------------------------------

#[test]
fn curse_of_conformity_makes_everyone_a_typeless_3_3() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_CONFORMITY, GIANT_GROWTH])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(
            P1,
            &[GRIZZLY_BEARS, WOODLAND_CHANGELING, ISAMARU_HOUND_OF_KONDA],
        )
        .counters(P1, &WOODLAND_CHANGELING, CounterKind::PlusOnePlusOne, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    // Ruling: an earlier Giant Growth still applies.
    let s = spell(&s, P0, &GIANT_GROWTH, vec![Target::Object(bears)]);
    let s = spell(&s, P0, &CURSE_OF_CONFORMITY, vec![Target::Player(P1)]);
    assert_eq!(pt(&s, bears), (6, 6));
    assert!(!s.characteristics(bears).unwrap().has_subtype("Bear"));
    // Ruling: a changeling keeps changeling and loses every type.
    let changeling = bf(&s, P1, &WOODLAND_CHANGELING);
    assert_eq!(pt(&s, changeling), (4, 4));
    assert!(!s.characteristics(changeling).unwrap().has_subtype("Goblin"));
    assert!(s.has_keyword(changeling, Keyword::Changeling));
    let isamaru = bf(&s, P1, &ISAMARU_HOUND_OF_KONDA);
    assert_eq!(pt(&s, isamaru), (2, 2));
    assert!(s.characteristics(isamaru).unwrap().has_subtype("Dog"));
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    assert_eq!(pt(&s, elves), (1, 1));
    assert!(s.characteristics(elves).unwrap().has_subtype("Elf"));
}

// ----- Moorland Rescuer ------------------------------------------------------------------------------------------------------------

fn rescuer(counters: u32) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[MOORLAND_RESCUER, ASHNODS_ALTAR])
        .counters(P0, &MOORLAND_RESCUER, CounterKind::PlusOnePlusOne, counters)
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, LLANOWAR_ELVES, FOREST])
        .graveyard(P1, &[ELITE_VANGUARD])
        .hand(P0, &[CREMATE])
        .unknown_library(P0, 3)
        .build();
    let altar = bf(&s, P0, &ASHNODS_ALTAR);
    let rescuer = bf(&s, P0, &MOORLAND_RESCUER);
    activate(&s, P0, altar, 0, vec![], sacrificing(rescuer)).unwrap()
}

#[test]
fn moorland_rescuer_returns_creatures_up_to_its_last_power() {
    // Ruling: its power on the battlefield, 5 with the counter.
    let s = resolve_top(&rescuer(1));
    let card = |c| s.find_in_graveyard(P0, &c).unwrap();
    let (bears, giant, elves) = (card(GRIZZLY_BEARS), card(HILL_GIANT), card(LLANOWAR_ELVES));
    assert!(rejects(&s, P0, vec![bears, giant, elves]), "total power 6");
    let after = choose(&s, P0, vec![bears, giant]);
    bf(&after, P0, &GRIZZLY_BEARS);
    bf(&after, P0, &HILL_GIANT);
    assert!(after.find_in_graveyard(P0, &LLANOWAR_ELVES).is_some());
    exiled(&after, &MOORLAND_RESCUER);
    // None is a choice; the card is exiled all the same.
    let none = choose(&s, P0, vec![]);
    exiled(&none, &MOORLAND_RESCUER);
}

#[test]
fn moorland_rescuer_cant_return_itself() {
    let s = resolve_top(&rescuer(6));
    let itself = s.find_in_graveyard(P0, &MOORLAND_RESCUER).unwrap();
    assert!(rejects(&s, P0, vec![itself]));
}

#[test]
fn moorland_rescuer_works_when_exiled_in_response() {
    // Ruling: the creature cards are still returned.
    let s = rescuer(1);
    let itself = s.find_in_graveyard(P0, &MOORLAND_RESCUER).unwrap();
    let s = spell(&s, P0, &CREMATE, vec![Target::Object(itself)]);
    exiled(&s, &MOORLAND_RESCUER);
    let s = resolve_top(&s);
    let picks = [GRIZZLY_BEARS, HILL_GIANT].map(|c| s.find_in_graveyard(P0, &c).unwrap());
    let s = choose(&s, P0, picks.to_vec());
    bf(&s, P0, &HILL_GIANT);
}

// ----- Sigarda's Vanguard ------------------------------------------------------------------------------------------------------------

#[test]
fn sigardas_vanguard_gives_double_strike_entering_and_attacking() {
    let s = Scenario::new()
        .hand(P0, &[SIGARDAS_VANGUARD])
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES, HILL_GIANT])
        .build();
    let s = resolve_top(&spell(&s, P0, &SIGARDAS_VANGUARD, vec![]));
    let vanguard = bf(&s, P0, &SIGARDAS_VANGUARD);
    assert!(s.has_keyword(vanguard, Keyword::Flash) && s.has_keyword(vanguard, Keyword::Flying));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(rejects(&s, P0, vec![giant, vanguard]), "both have power 3");
    let s = choose(&s, P0, vec![bears, elves, giant]);
    assert!(
        [bears, elves, giant]
            .iter()
            .all(|c| s.has_keyword(*c, Keyword::DoubleStrike))
    );
    assert!(!s.has_keyword(vanguard, Keyword::DoubleStrike));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SIGARDAS_VANGUARD])
        .build();
    let vanguard = bf(&s, P0, &SIGARDAS_VANGUARD);
    let s = resolve_top(&attack(&s, P0, &[vanguard], P1));
    let s = choose(&s, P0, vec![vanguard]);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 14);
}

// ----- Stalwart Pathlighter ------------------------------------------------------------------------------------------------------------

#[test]
fn stalwart_pathlighter_needs_coven_twice() {
    let build = |others: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[STALWART_PATHLIGHTER])
            .battlefield(P0, others)
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[LIGHTNING_BOLT])
            .build();
        advance_until(&s, |s| {
            s.turn.step == Step::BeginningOfCombat || !s.stack.is_empty()
        })
    };
    let s = build(&[GRIZZLY_BEARS, LLANOWAR_ELVES]);
    let hard = |s: &GameState, p, c: OracleId| s.has_keyword(bf(s, p, &c), Keyword::Indestructible);
    let after = resolve_top(&s);
    assert!(hard(&after, P0, STALWART_PATHLIGHTER) && hard(&after, P0, GRIZZLY_BEARS));
    assert!(!hard(&after, P1, HILL_GIANT));
    // Rule 603.4: coven is lost before it resolves.
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let after = resolve_stack(&spell(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(elves)]));
    assert!(!hard(&after, P0, GRIZZLY_BEARS));
    // Powers 3, 2 and 2: it doesn't trigger.
    let s = build(&[GRIZZLY_BEARS, GRIZZLY_BEARS]);
    assert!(s.stack.is_empty());
}

// ----- Visions of Glory ------------------------------------------------------------------------------------------------------------------

#[test]
fn visions_of_glory_doubles_your_creature_count() {
    let s = Scenario::new()
        .hand(P0, &[VISIONS_OF_GLORY])
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = spell(&s, P0, &VISIONS_OF_GLORY, vec![]);
    let humans = named_all(&s, P0, "Human");
    assert_eq!(humans.len(), 2);
    assert_eq!(pt(&s, humans[0]), (1, 1));
    assert_eq!(
        s.characteristics(humans[0]).unwrap().colors,
        vec![Color::White]
    );
    assert!(flashback(&s, &VISIONS_OF_GLORY, ManaType::White, 9, vec![]).is_err());
    let s = resolve_top(&flashback(&s, &VISIONS_OF_GLORY, ManaType::White, 10, vec![]).unwrap());
    assert_eq!(named_all(&s, P0, "Human").len(), 6);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

// ----- Wall of Mourning --------------------------------------------------------------------------------------------------------------------

#[test]
fn wall_of_mourning_hides_a_card_and_coven_returns_it() {
    let build = |others: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[WALL_OF_MOURNING])
            .battlefield(P0, others)
            .library(P0, &[LIGHTNING_BOLT, FOREST])
            .build();
        let s = resolve_stack(&spell(&s, P0, &WALL_OF_MOURNING, vec![]));
        assert_eq!(exiled_owned_by(&s, P0).len(), 1, "one opponent");
        let hidden = s.object(exiled_owned_by(&s, P0)[0]).unwrap();
        assert!(hidden.face_down);
        through_end_step(&s)
    };
    // Powers 0, 1 and 2.
    let s = build(&[LLANOWAR_ELVES, GRIZZLY_BEARS]);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.exile.is_empty());
    let s = build(&[LLANOWAR_ELVES]);
    assert_eq!(s.exile.len(), 1);
    assert!(s.player(P0).hand.is_empty());
}

/// The five Visions' flashback: were every card a commander, {X} less, X the
/// greatest mana value of yours on the battlefield or in the command zone.
#[test]
fn visions_flash_back_for_less_with_a_commander() {
    let visions = [
        (VISIONS_OF_GLORY, ManaType::White),
        (VISIONS_OF_DUPLICITY, ManaType::Blue),
        (VISIONS_OF_DREAD, ManaType::Black),
        (VISIONS_OF_RUIN, ManaType::Red),
        (VISIONS_OF_DOMINANCE, ManaType::Green),
    ];
    for (card, mana) in visions {
        let s = Scenario::new()
            .card_in_graveyard(P0, with_commanders(&card))
            .command_zone(P0, &[HILL_GIANT])
            .command_zone(P1, &[SERRA_ANGEL])
            .battlefield(P0, &[LLANOWAR_ELVES])
            .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
            .build();
        let theirs = [&GRIZZLY_BEARS, &BEAR_CUB].map(|c| Target::Object(bf(&s, P1, c)));
        let targets = match () {
            _ if card == VISIONS_OF_DUPLICITY => theirs.to_vec(),
            _ if card == VISIONS_OF_DOMINANCE => theirs[..1].to_vec(),
            _ if card == VISIONS_OF_DREAD => vec![Target::Player(P1)],
            _ => vec![],
        };
        let paid = |n| flashback(&s, &card, mana, n, targets.clone());
        assert!(paid(5).is_err(), "{card}");
        assert!(paid(6).is_ok(), "{card}: {:?}", paid(6).err());
    }
}
