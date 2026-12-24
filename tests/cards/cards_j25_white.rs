//! Foundations Jumpstart, white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .map_or(0, |o| o.counter(&CounterKind::PlusOnePlusOne))
}

/// Casts the card from the pool; it's left on the stack.
fn cast_pool(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, P0, card, targets, Payment::from_pool())
}

/// Player 0 declaring attackers with these creatures, with mana of every
/// kind.
fn attacking(cards: &[OracleId]) -> Scenario {
    plenty(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, cards)
            .unknown_library(P0, 9)
            .unknown_library(P1, 9),
        P0,
    )
}

// ----- Brigone, Soldier of Meletis -----------------------------------------------

/// "Heroic — Whenever you cast a spell that targets Brigone, put a +1/+1
/// counter on Brigone. {T}, Remove a +1/+1 counter from Brigone: Draw a card."
#[test]
fn brigone_soldier_of_meletis_trades_heroics_for_cards() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[BRIGONE_SOLDIER_OF_MELETIS])
            .hand(P0, &[GIANT_GROWTH])
            .unknown_library(P0, 2),
        P0,
    )
    .build();
    let brigone = bf(&s, P0, &BRIGONE_SOLDIER_OF_MELETIS);
    let draw =
        |s: &GameState| use_ability(s, P0, &BRIGONE_SOLDIER_OF_MELETIS, "Draw a card", vec![]);
    assert!(draw(&s).is_err(), "no counter");
    let s = cast_pool(&s, &GIANT_GROWTH, vec![Target::Object(brigone)]);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, brigone), 1);
    let s = resolve_top(&draw(&s).unwrap());
    assert_eq!(plus_counters(&s, brigone), 0);
    assert!(s.object(brigone).unwrap().tapped);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Eidolon of Astral Winds ---------------------------------------------------

/// "Constellation — Whenever this creature or another enchantment you control
/// enters, choose target creature you control. Until end of turn, that
/// creature has base power and toughness 4/4 and gains flying." Counters
/// still count (its ruling).
#[test]
fn eidolon_of_astral_winds_makes_a_flying_4_4() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[LLANOWAR_ELVES])
            .counters(P0, &LLANOWAR_ELVES, CounterKind::PlusOnePlusOne, 1)
            .hand(P0, &[EIDOLON_OF_ASTRAL_WINDS, GLORIOUS_ANTHEM])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3),
        P0,
    )
    .build();
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let s = play(&s, P0, &EIDOLON_OF_ASTRAL_WINDS, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(elves)]));
    assert_eq!(pt(&s, elves), (5, 5));
    assert!(s.has_keyword(elves, Keyword::Flying));
    let eidolon = bf(&s, P0, &EIDOLON_OF_ASTRAL_WINDS);
    let s = play(&s, P0, &GLORIOUS_ANTHEM, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(eidolon)]));
    assert_eq!(pt(&s, eidolon), (5, 5));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(pt(&s, elves), (3, 3));
    assert!(!s.has_keyword(elves, Keyword::Flying));
}

// ----- Faithful Pikemaster -------------------------------------------------------

/// "When this creature enters, scry 2. As long as it's your turn, this
/// creature has first strike."
#[test]
fn faithful_pikemaster_scries_and_strikes_first_on_your_turn() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[FAITHFUL_PIKEMASTER])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3),
        P0,
    )
    .build();
    let s = resolve_top(&play(&s, P0, &FAITHFUL_PIKEMASTER, vec![]));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    let rhino = bf(&s, P0, &FAITHFUL_PIKEMASTER);
    assert!(s.has_keyword(rhino, Keyword::FirstStrike));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(!s.has_keyword(rhino, Keyword::FirstStrike));
}

// ----- Generous Pup --------------------------------------------------------------

/// "Whenever one or more +1/+1 counters are put on this creature, put a +1/+1
/// counter on each other creature you control. This ability triggers only
/// once each turn."
#[test]
fn generous_pup_shares_one_counter_once_a_turn() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GENEROUS_PUP, GRIZZLY_BEARS, GLORY_SEEKER])
            .battlefield(P1, &[GOBLIN_PIKER])
            .hand(P0, &[BATTLEGROWTH, BATTLEGROWTH]),
        P0,
    )
    .build();
    let pup = bf(&s, P0, &GENEROUS_PUP);
    let grow = |s: &GameState| resolve_top(&cast_pool(s, &BATTLEGROWTH, vec![Target::Object(pup)]));
    let s = resolve_top(&grow(&s));
    let counters = |s: &GameState| {
        [
            plus_counters(s, pup),
            plus_counters(s, bf(s, P0, &GRIZZLY_BEARS)),
            plus_counters(s, bf(s, P0, &GLORY_SEEKER)),
            plus_counters(s, bf(s, P1, &GOBLIN_PIKER)),
        ]
    };
    assert_eq!(counters(&s), [1, 1, 1, 0]);
    let s = grow(&s);
    assert!(s.stack.is_empty());
    assert_eq!(counters(&s), [2, 1, 1, 0]);
}

// ----- Psemilla, Meletian Poet ---------------------------------------------------

/// "Whenever you cast your first enchantment spell each turn, create a 2/2
/// white Nymph enchantment creature token.": one cast before Psemilla was
/// there counts as the first (its ruling).
#[test]
fn psemilla_meletian_poet_sings_for_the_first_enchantment() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[PSEMILLA_MELETIAN_POET])
            .hand(P0, &[GIANT_GROWTH, GLORIOUS_ANTHEM, GLORIOUS_ANTHEM]),
        P0,
    )
    .build();
    let poet = bf(&s, P0, &PSEMILLA_MELETIAN_POET);
    let s = resolve_top(&cast_pool(&s, &GIANT_GROWTH, vec![Target::Object(poet)]));
    let s = cast_pool(&s, &GLORIOUS_ANTHEM, vec![]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    let nymphs = tokens_named(&s, P0, "Nymph Token");
    assert_eq!(nymphs.len(), 1);
    let nymph = s.object(nymphs[0]).unwrap();
    assert!(nymph.card.has_type(CardType::Enchantment) && nymph.card.has_type(CardType::Creature));
    assert_eq!(pt(&s, nymphs[0]), (3, 3));
    assert_eq!(cast_pool(&s, &GLORIOUS_ANTHEM, vec![]).stack.len(), 1);

    let s = plenty(
        Scenario::new().hand(
            P0,
            &[GLORIOUS_ANTHEM, PSEMILLA_MELETIAN_POET, GLORIOUS_ANTHEM],
        ),
        P0,
    )
    .build();
    let s = play(&s, P0, &GLORIOUS_ANTHEM, vec![]);
    let s = play(&s, P0, &PSEMILLA_MELETIAN_POET, vec![]);
    assert_eq!(cast_pool(&s, &GLORIOUS_ANTHEM, vec![]).stack.len(), 1);
}

/// "At the beginning of each combat, if you control five or more
/// enchantments, Psemilla gets +4/+4 and gains lifelink until end of turn.":
/// an opponent's combat too, and not with four.
#[test]
fn psemilla_meletian_poet_swells_with_five_enchantments() {
    let combat = |n: usize, active: PlayerId| {
        let s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &[PSEMILLA_MELETIAN_POET])
            .battlefield(P0, &vec![HOPEFUL_EIDOLON; n])
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
        let poet = bf(&s, P0, &PSEMILLA_MELETIAN_POET);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        (pt(&s, poet), s.has_keyword(poet, Keyword::Lifelink))
    };
    assert_eq!(combat(4, P0), ((1, 1), false));
    assert_eq!(combat(5, P0), ((5, 5), true));
    assert_eq!(combat(5, P1), ((5, 5), true));
}

// ----- Qala, Ajani's Pridemate ---------------------------------------------------

/// "Whenever Qala attacks, other attacking creatures you control get +X/+0
/// until end of turn, where X is the number of counters on Qala.": counters
/// of every kind.
#[test]
fn qala_ajanis_pridemate_leads_with_every_counter() {
    let s = attacking(&[QALA_AJANIS_PRIDEMATE, GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &QALA_AJANIS_PRIDEMATE, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &QALA_AJANIS_PRIDEMATE, CounterKind::shield(), 1)
        .build();
    let qala = bf(&s, P0, &QALA_AJANIS_PRIDEMATE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&attack(&s, P0, &[qala, bears], P1));
    assert_eq!(pt(&s, bears), (5, 2));
    assert_eq!(pt(&s, qala), (5, 5));
    assert_eq!(pt(&s, bf(&s, P0, &HILL_GIANT)), (3, 3));
}

/// "Whenever you gain life, put a +1/+1 counter on Qala. {3}{W}: You gain 1
/// life."
#[test]
fn qala_ajanis_pridemate_grows_with_life() {
    let s = plenty(
        Scenario::new().battlefield(P0, &[QALA_AJANIS_PRIDEMATE]),
        P0,
    )
    .build();
    let qala = bf(&s, P0, &QALA_AJANIS_PRIDEMATE);
    let s = use_ability(&s, P0, &QALA_AJANIS_PRIDEMATE, "gain 1 life", vec![]).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(plus_counters(&s, qala), 1);
}

// ----- Thurid, Mare of Destiny ---------------------------------------------------

/// "Whenever you cast a Pegasus, Unicorn, or Horse creature spell, copy it.
/// Other Pegasi, Unicorns, and Horses you control get +1/+1."
#[test]
fn thurid_mare_of_destiny_copies_her_kin() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[THURID_MARE_OF_DESTINY])
            .battlefield(P1, &[MESA_UNICORN])
            .hand(P0, &[MESA_UNICORN, STORMFRONT_PEGASUS, GRIZZLY_BEARS]),
        P0,
    )
    .build();
    assert_eq!(cast_pool(&s, &GRIZZLY_BEARS, vec![]).stack.len(), 1);
    let s = cast_pool(&s, &MESA_UNICORN, vec![]);
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 2, "the spell and its copy");
    let s = resolve_top(&resolve_top(&s));
    assert!(s.stack.is_empty());
    assert_eq!(tokens_named(&s, P0, "Mesa Unicorn").len(), 1);
    let unicorns: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Mesa Unicorn")
        .map(|o| o.id)
        .collect();
    assert_eq!(unicorns.len(), 2);
    for unicorn in unicorns {
        assert_eq!(pt(&s, unicorn), (3, 3));
    }
    assert_eq!(pt(&s, bf(&s, P1, &MESA_UNICORN)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &THURID_MARE_OF_DESTINY)), (2, 4));
    assert_eq!(cast_pool(&s, &STORMFRONT_PEGASUS, vec![]).stack.len(), 2);
}

// ----- Urdnan, Dromoka Warrior ---------------------------------------------------

/// "When Urdnan enters, put a +1/+1 counter on target creature."
#[test]
fn urdnan_dromoka_warrior_grows_a_creature() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[URDNAN_DROMOKA_WARRIOR]),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &URDNAN_DROMOKA_WARRIOR, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 1);
}

/// "Whenever you attack, target attacking creature with a +1/+1 counter on it
/// gains first strike until end of turn. If that creature has two or more
/// +1/+1 counters on it, it gains double strike until end of turn instead."
#[test]
fn urdnan_dromoka_warrior_quickens_an_attacker() {
    let strikes = |counters: u32| {
        let s = attacking(&[URDNAN_DROMOKA_WARRIOR, GRIZZLY_BEARS, GLORY_SEEKER])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, counters)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let seeker = bf(&s, P0, &GLORY_SEEKER);
        let s = attack(&s, P0, &[bears, seeker], P1);
        let plain = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(seeker)],
        };
        assert!(apply(&s, plain, &ApplyFlags::NONE).is_err());
        let s = match s.pending {
            Some(_) => choose_targets(&s, P0, vec![Target::Object(bears)]),
            None => s,
        };
        let s = resolve_top(&s);
        (
            s.has_keyword(bears, Keyword::FirstStrike),
            s.has_keyword(bears, Keyword::DoubleStrike),
        )
    };
    assert_eq!(strikes(1), (true, false));
    assert_eq!(strikes(2), (false, true));
    assert_eq!(strikes(3), (false, true));
}
