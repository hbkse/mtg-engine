//! Behaviour tests for the multicolour cards of Murders at Karlov Manor
//! Commander (MKC): each test puts the card in a position and checks it does
//! what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn with_subtype(s: &GameState, player: PlayerId, subtype: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.has_subtype(subtype))
        .map(|o| o.id)
        .collect()
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The cards a pending "you may cast a spell from among them" offers.
fn offered(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf {
                cards, free: true, ..
            },
            ..
        }) => cards.clone(),
        other => panic!("expected CastAnyOf, got {other:?}"),
    }
}

// ----- Counterpoint ---------------------------------------------------------------------------

/// "Counter target spell. You may cast a creature, instant, sorcery, or
/// planeswalker spell from your graveyard with mana value less than or equal
/// to that spell's mana value without paying its mana cost."
#[test]
fn counterpoint_counters_and_casts_from_the_graveyard() {
    let s = plenty(
        plenty(
            Scenario::new()
                .active_player(P1)
                .hand(P1, &[HILL_GIANT])
                .hand(P0, &[COUNTERPOINT])
                .graveyard(
                    P0,
                    &[
                        SERRA_ANGEL,
                        GRIZZLY_BEARS,
                        DIVINATION,
                        GLORIOUS_ANTHEM,
                        FOREST,
                    ],
                )
                .graveyard(P1, &[SAVANNAH_LIONS])
                .unknown_library(P0, 5),
            P0,
        ),
        P1,
    )
    .build();
    let s = cast(&s, P1, &HILL_GIANT, vec![], Payment::from_pool());
    let giant = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &COUNTERPOINT, vec![Target::Object(giant)]);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let divination = s.find_in_graveyard(P0, &DIVINATION).unwrap();
    let mut cards = offered(&s);
    cards.sort();
    let mut expected = vec![bears, divination];
    expected.sort();
    assert_eq!(cards, expected, "not the 5, the enchantment or the land");
    let declined = option(&s, P0, 0);
    assert!(declined.pending.is_none() && declined.stack.is_empty());
    // Timing restrictions are ignored; only one spell.
    let s = cast_from(&s, P0, divination, vec![], free()).unwrap();
    assert!(s.pending.is_none());
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Ruling: a spell that can't be countered still sets the mana value.
#[test]
fn counterpoint_on_a_spell_that_cant_be_countered() {
    let s = plenty(
        plenty(
            Scenario::new()
                .active_player(P1)
                .hand(P1, &[ABRUPT_DECAY])
                .battlefield(P1, &[GLORIOUS_ANTHEM])
                .hand(P0, &[COUNTERPOINT])
                .graveyard(P0, &[HILL_GIANT, GRIZZLY_BEARS]),
            P0,
        ),
        P1,
    )
    .build();
    let anthem = bf(&s, P1, &GLORIOUS_ANTHEM);
    let s = cast(
        &s,
        P1,
        &ABRUPT_DECAY,
        vec![Target::Object(anthem)],
        Payment::from_pool(),
    );
    let decay = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &COUNTERPOINT, vec![Target::Object(decay)]);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(offered(&s), vec![bears]);
    let s = resolve_stack(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_none());
}

/// Ruling: "If the target spell has {X} in its mana cost, use the value
/// chosen for X."
#[test]
fn counterpoint_counts_the_x_chosen() {
    let s = plenty(
        plenty(
            Scenario::new()
                .active_player(P1)
                .hand(P1, &[BLAZE])
                .hand(P0, &[COUNTERPOINT])
                .graveyard(P0, &[SERRA_ANGEL, HILL_GIANT]),
            P0,
        ),
        P1,
    )
    .build();
    let blaze = s.find_in_hand(P1, &BLAZE).unwrap();
    let s = act(
        &s,
        GameAction::cast(P1, blaze)
            .targets(vec![Target::Player(P0)])
            .payment(Payment::from_pool())
            .x(3)
            .build(),
    );
    let blaze = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &COUNTERPOINT, vec![Target::Object(blaze)]);
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    assert_eq!(offered(&s), vec![giant], "mana value 4");
    assert_eq!(s.player(P0).life, 20);
}

// ----- Feather, Radiant Arbiter ---------------------------------------------------------------

/// Feather, the Bears and an opponent's Lions, and `spell` cast at Feather
/// with her trigger resolving.
fn feather(spell: &OracleId) -> GameState {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[FEATHER_RADIANT_ARBITER, GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P0, std::slice::from_ref(spell)),
        P0,
    )
    .build();
    let me = bf(&s, P0, &FEATHER_RADIANT_ARBITER);
    let s = cast(
        &s,
        P0,
        spell,
        vec![Target::Object(me)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "her trigger");
    resolve_top(&s)
}

/// "Choose any number of other creatures that spell could target and pay {2}
/// for each of those creatures": one copy for each, whoever controls it.
#[test]
fn feather_copies_a_spell_for_each_creature_paid_for() {
    let s = feather(&GIANT_GROWTH);
    let me = bf(&s, P0, &FEATHER_RADIANT_ARBITER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![me],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "other creatures"
    );
    let s = choose(&s, P0, vec![bears, lions]);
    let before = s.player(P0).mana_pool.total();
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(before - s.player(P0).mana_pool.total(), 4);
    assert_eq!(s.stack.len(), 3, "two copies above the original");
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, bears), (5, 5));
    assert_eq!(pt(&s, lions), (5, 4));
    assert_eq!(pt(&s, me), (7, 6));
    assert_eq!(pt(&s, giant), (3, 3));
}

/// Choosing none, or not paying, copies nothing.
#[test]
fn feather_may_copy_nothing() {
    let s = feather(&GIANT_GROWTH);
    let none = choose(&s, P0, vec![]);
    assert!(none.pending.is_none());
    assert_eq!(none.stack.len(), 1);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let unpaid = pay(&choose(&s, P0, vec![bears]), P0, None);
    assert_eq!(unpaid.stack.len(), 1);
}

/// Only creatures the spell could target may be chosen.
#[test]
fn feather_offers_only_what_the_spell_could_target() {
    let s = feather(&DIVE_DOWN);
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(candidates.len(), 2, "creatures you control");
    assert!(!candidates.contains(&bf(&s, P1, &SAVANNAH_LIONS)));
}

/// Rule 608.2h: a spell countered in response is copied all the same, as it
/// last existed on the stack.
#[test]
fn feather_copies_a_spell_countered_in_response() {
    let s = plenty(
        plenty(
            Scenario::new()
                .battlefield(P0, &[FEATHER_RADIANT_ARBITER, GRIZZLY_BEARS])
                .hand(P0, &[GIANT_GROWTH])
                .hand(P1, &[COUNTERSPELL]),
            P0,
        ),
        P1,
    )
    .build();
    let me = bf(&s, P0, &FEATHER_RADIANT_ARBITER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(me)],
        Payment::from_pool(),
    );
    let growth = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &COUNTERSPELL, vec![Target::Object(growth)]);
    assert!(s.find_in_graveyard(P0, &GIANT_GROWTH).is_some());
    let s = resolve_top(&s);
    let s = pay(&choose(&s, P0, vec![bears]), P0, Some(Payment::from_pool()));
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, bears), (5, 5));
    assert_eq!(pt(&s, me), (4, 3));
}

/// "Copies of permanent spells become tokens": an Aura for each.
#[test]
fn feather_copies_an_aura() {
    let s = feather(&HOLY_STRENGTH);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = pay(&choose(&s, P0, vec![bears]), P0, Some(Payment::from_pool()));
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, bears), (3, 4));
    assert_eq!(pt(&s, bf(&s, P0, &FEATHER_RADIANT_ARBITER)), (5, 5));
    let auras = with_subtype(&s, P0, "Aura");
    assert_eq!(auras.len(), 2);
    assert_eq!(
        auras
            .iter()
            .filter(|id| s.object(**id).unwrap().card.is_token)
            .count(),
        1
    );
}

/// A spell that targets another creature doesn't trigger her.
#[test]
fn feather_ignores_spells_that_target_something_else() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[FEATHER_RADIANT_ARBITER, GRIZZLY_BEARS])
            .hand(P0, &[GIANT_GROWTH]),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

// ----- Kaust, Eyes of the Glade ---------------------------------------------------------------

/// "{T}: Turn target face-down attacking creature you control face up", and
/// its combat damage to a player draws a card.
#[test]
fn kaust_turns_an_attacker_face_up_and_draws() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[KAUST_EYES_OF_THE_GLADE, FERVOR, GRIZZLY_BEARS])
            .hand(P0, &[GLACIAL_STALKER])
            .library(P0, &[FOREST, ISLAND]),
        P0,
    )
    .build();
    let (s, stalker) = play_face_down(&s, P0, &GLACIAL_STALKER);
    let kaust = bf(&s, P0, &KAUST_EYES_OF_THE_GLADE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, kaust, "face-down attacking");
    let turn_up = |s: &GameState, id| {
        activate(
            s,
            P0,
            kaust,
            i,
            vec![Target::Object(id)],
            Payment::default(),
        )
    };
    assert!(turn_up(&s, stalker).is_err(), "it isn't attacking");
    let s = attack(&to_declare_attackers(&s), P0, &[stalker, bears], P1);
    assert!(turn_up(&s, bears).is_err(), "it isn't face down");
    // Still face down: no card.
    let face_down = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(face_down.player(P0).hand.len(), 0);
    assert_eq!(face_down.player(P1).life, 16);
    let s = resolve_top(&turn_up(&s, stalker).unwrap());
    assert_eq!(pt(&s, stalker), (4, 5));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(s.player(P0).hand.len(), 1, "the Stalker, not the Bears");
}

/// "This turn": a creature turned face up on an earlier turn draws nothing.
#[test]
fn kaust_looks_only_at_this_turn() {
    let s = plenty(
        Scenario::new()
            .turn(2)
            .battlefield(P0, &[KAUST_EYES_OF_THE_GLADE])
            .hand(P0, &[GLACIAL_STALKER])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
    )
    .build();
    let (s, stalker) = play_face_down(&s, P0, &GLACIAL_STALKER);
    let s = turn_face_up(&s, P0, stalker, 0);
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 2 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let s = hit_unblocked(&s, stalker);
    assert_eq!(s.player(P1).life, 16);
    assert!(s.stack.is_empty());
}

// ----- Knowledge Is Power ---------------------------------------------------------------------

/// "Creatures you control get +X/+X, where X is the number of cards you've
/// drawn this turn."
#[test]
fn knowledge_is_power_counts_cards_drawn_this_turn() {
    let s = plenty(
        Scenario::new()
            .turn(2)
            .battlefield(P0, &[KNOWLEDGE_IS_POWER, GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[DIVINATION])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
    )
    .build();
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, mine), (2, 2));
    let s = play(&s, P0, &DIVINATION, vec![]);
    assert_eq!(pt(&s, mine), (4, 4));
    assert_eq!(pt(&s, theirs), (2, 2));
    // On the opponent's turn it starts over, and their draw doesn't count.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(pt(&s, mine), (2, 2));
}

// ----- Marvo, Deep Operative ------------------------------------------------------------------

/// Marvo attacks and the clash is over, both cards kept on top.
fn marvo(mine: OracleId, theirs: OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[MARVO_DEEP_OPERATIVE])
        .hand(P0, &[EMRAKUL_THE_AEONS_TORN, HILL_GIANT])
        .library(P0, &[mine, ISLAND])
        .library(P1, &[theirs, ISLAND])
        .build();
    let marvo = bf(&s, P0, &MARVO_DEEP_OPERATIVE);
    let s = attack(&to_declare_attackers(&s), P0, &[marvo], P1);
    let s = resolve_top(&s);
    option(&option(&s, P0, 0), P1, 0)
}

/// "Whenever you win a clash, draw a card. Then you may cast a spell from
/// your hand with mana value 8 or less without paying its mana cost."
#[test]
fn marvo_wins_a_clash_draws_and_casts() {
    let s = resolve_top(&marvo(SERRA_ANGEL, FOREST));
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).expect("drew a card");
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let mut cards = offered(&s);
    cards.sort();
    let mut expected = vec![angel, giant];
    expected.sort();
    assert_eq!(cards, expected, "not the 15-drop");
    let declined = option(&s, P0, 0);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
    let s = cast_from(&s, P0, angel, vec![], free()).unwrap();
    assert!(s.pending.is_none(), "one spell");
    bf(&resolve_top(&s), P0, &SERRA_ANGEL);
}

/// A tie or a lost clash gives nothing.
#[test]
fn marvo_needs_to_win_the_clash() {
    for (mine, theirs) in [(FOREST, SERRA_ANGEL), (FOREST, FOREST)] {
        let s = marvo(mine, theirs);
        assert!(s.stack.is_empty() && s.pending.is_none());
        assert_eq!(s.player(P0).hand.len(), 2);
    }
}

// ----- Mirko, Obsessive Theorist --------------------------------------------------------------

/// "Whenever you surveil, put a +1/+1 counter on Mirko": once for the whole
/// surveil.
#[test]
fn mirko_grows_when_you_surveil() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[MIRKO_OBSESSIVE_THEORIST])
            .hand(P0, &[OTHERWORLDLY_GAZE])
            .library(P0, &[FOREST]),
        P0,
    )
    .build();
    let mirko = bf(&s, P0, &MIRKO_OBSESSIVE_THEORIST);
    let s = resolve_stack(&keep_all(&play(&s, P0, &OTHERWORLDLY_GAZE, vec![])));
    assert_eq!(pt(&s, mirko), (2, 4));
}

/// "You may return target creature card with power less than Mirko's from
/// your graveyard to the battlefield with a finality counter on it."
#[test]
fn mirko_returns_a_creature_card_with_less_power() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRKO_OBSESSIVE_THEORIST])
        .counters(
            P0,
            &MIRKO_OBSESSIVE_THEORIST,
            CounterKind::PlusOnePlusOne,
            1,
        )
        .graveyard(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES, BIRDS_OF_PARADISE])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.turn.step, Step::End);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_in_graveyard(P0, &LLANOWAR_ELVES).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "power 2 isn't less than 2"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(elves)]));
    let no = option(&s, P0, 0);
    assert!(no.find_in_graveyard(P0, &LLANOWAR_ELVES).is_some());
    let yes = option(&s, P0, 1);
    let elves = bf(&yes, P0, &LLANOWAR_ELVES);
    assert_eq!(
        yes.object(elves).unwrap().counter(&CounterKind::finality()),
        1
    );
}

// ----- Morska, Undersea Sleuth ----------------------------------------------------------------

/// "At the beginning of your upkeep, investigate."
#[test]
fn morska_investigates_each_upkeep() {
    let base = || Scenario::new().battlefield(P0, &[MORSKA_UNDERSEA_SLEUTH]);
    let s = resolve_top(&at_upkeep_of(base(), P0));
    assert_eq!(with_subtype(&s, P0, "Clue").len(), 1);
    assert!(at_upkeep_of(base(), P1).stack.is_empty());
}

/// "Whenever you draw your second card each turn, put two +1/+1 counters on
/// Morska."
#[test]
fn morska_grows_on_the_second_draw() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[MORSKA_UNDERSEA_SLEUTH])
            .hand(P0, &[DIVINATION, DIVINATION, OPT])
            .unknown_library(P0, 8),
        P0,
    )
    .build();
    let morska = bf(&s, P0, &MORSKA_UNDERSEA_SLEUTH);
    let one = resolve_stack(&keep_all(&play(&s, P0, &OPT, vec![])));
    assert_eq!(plus_ones(&one, morska), 0);
    let s = resolve_stack(&play(&s, P0, &DIVINATION, vec![]));
    assert_eq!(plus_ones(&s, morska), 2);
    let s = resolve_stack(&play(&s, P0, &DIVINATION, vec![]));
    assert_eq!(plus_ones(&s, morska), 2, "only the second");
}

/// "You have no maximum hand size."
#[test]
fn morska_keeps_every_card() {
    let s = Scenario::new()
        .battlefield(P0, &[MORSKA_UNDERSEA_SLEUTH])
        .unknown_hand(P0, 9)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert_eq!(s.player(P0).hand.len(), 9);
}

// ----- Sophia, Dogged Detective ---------------------------------------------------------------

/// "When Sophia enters, create Tiny, a legendary 2/2 green Dog Detective
/// creature token with trample."
#[test]
fn sophia_brings_tiny() {
    let s = plenty(Scenario::new().hand(P0, &[SOPHIA_DOGGED_DETECTIVE]), P0).build();
    let s = resolve_stack(&play(&s, P0, &SOPHIA_DOGGED_DETECTIVE, vec![]));
    let [tiny] = with_subtype(&s, P0, "Dog")[..] else {
        panic!("one Dog");
    };
    assert_eq!(pt(&s, tiny), (2, 2));
    assert!(s.has_keyword(tiny, Keyword::Trample));
    let c = s.characteristics(tiny).unwrap();
    assert!(c.supertypes.contains(&Supertype::Legendary));
    assert!(c.has_subtype("Detective"));
    assert_eq!(c.colors, vec![Color::Green]);
    assert!(s.object(tiny).unwrap().card.is_token);
}

/// A Dog's combat damage to a player creates a Food token and investigates;
/// "{1}, Sacrifice an artifact token: Put a +1/+1 counter on each Dog you
/// control."
#[test]
fn sophia_feeds_her_dogs() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SOPHIA_DOGGED_DETECTIVE,
                ALPINE_WATCHDOG,
                MONGREL_PACK,
                ORNITHOPTER,
                FOREST,
            ],
        )
        .battlefield(P1, &[ALPINE_WATCHDOG])
        .build();
    let sophia = bf(&s, P0, &SOPHIA_DOGGED_DETECTIVE);
    let dog = bf(&s, P0, &ALPINE_WATCHDOG);
    let hers = hit_unblocked(&s, sophia);
    assert!(hers.stack.is_empty(), "Sophia isn't a Dog");
    let s = resolve_stack(&hit_unblocked(&s, dog));
    let [food] = with_subtype(&s, P0, "Food")[..] else {
        panic!("one Food");
    };
    let [clue] = with_subtype(&s, P0, "Clue")[..] else {
        panic!("one Clue");
    };
    let i = ability_index(&s, sophia, "Sacrifice an artifact token");
    let forest = bf(&s, P0, &FOREST);
    let feed = |id| {
        activate(
            &s,
            P0,
            sophia,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(id)],
                ..Payment::tap(&[forest])
            },
        )
    };
    assert!(feed(bf(&s, P0, &ORNITHOPTER)).is_err(), "not a token");
    assert!(feed(clue).is_ok());
    let s = resolve_stack(&feed(food).unwrap());
    assert_eq!(plus_ones(&s, dog), 1);
    assert_eq!(plus_ones(&s, bf(&s, P0, &MONGREL_PACK)), 1);
    assert_eq!(plus_ones(&s, sophia), 0);
    assert_eq!(plus_ones(&s, bf(&s, P1, &ALPINE_WATCHDOG)), 0);
}

// ----- Duskana, the Rage Mother ---------------------------------------------------------------

/// "When Duskana enters, draw a card for each creature you control with base
/// power and toughness 2/2": counters don't change the base values.
#[test]
fn duskana_draws_for_each_base_two_two() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[DUSKANA_THE_RAGE_MOTHER])
            .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, HILL_GIANT, SAVANNAH_LIONS])
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
            .counters(P0, &SAVANNAH_LIONS, CounterKind::PlusOnePlusOne, 1)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .unknown_library(P0, 5),
        P0,
    )
    .build();
    let s = resolve_stack(&play(&s, P0, &DUSKANA_THE_RAGE_MOTHER, vec![]));
    assert_eq!(s.player(P0).hand.len(), 2, "the Bears and the Cub");
}

/// "Whenever a creature you control with base power and toughness 2/2
/// attacks, it gets +3/+3 until end of turn."
#[test]
fn duskana_pumps_attacking_base_two_twos() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[DUSKANA_THE_RAGE_MOTHER, GRIZZLY_BEARS, BEAR_CUB, HILL_GIANT],
        )
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = attack(&to_declare_attackers(&s), P0, &[bears, cub, giant], P1);
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, bears), (5, 5));
    assert_eq!(pt(&s, cub), (6, 6));
    assert_eq!(pt(&s, giant), (3, 3));
}

// ----- Nelly Borca, Impulsive Accuser ---------------------------------------------------------

/// "Whenever Nelly Borca attacks, suspect target creature. Then goad all
/// suspected creatures", those suspected before included, whoever controls
/// them.
#[test]
fn nelly_borca_suspects_one_and_goads_every_suspected_creature() {
    let accuse = CardDefinition::instant(OracleId::new("test-accuse"), "Accuse", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::suspect(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[NELLY_BORCA_IMPULSIVE_ACCUSER, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .card_in_hand(P0, accuse)
        .build();
    let nelly = bf(&s, P0, &NELLY_BORCA_IMPULSIVE_ACCUSER);
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let accuse = s.find_in_hand_named(P0, "Accuse").unwrap();
    let targets = vec![Target::Object(giant)];
    let s = resolve_top(&cast_from(&s, P0, accuse, targets, Payment::default()).unwrap());
    let s = attack(&to_declare_attackers(&s), P0, &[nelly], P1);
    assert!(!s.object(nelly).unwrap().tapped, "vigilance");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.has_keyword(bears, Keyword::Menace));
    assert_eq!(s.goaders(bears), vec![P0]);
    assert_eq!(s.goaders(giant), vec![P0]);
    assert!(s.goaders(lions).is_empty() && s.goaders(nelly).is_empty());
    let s = to_declare_blockers(&s);
    assert!(
        try_declare_blocks(&s, P1, &[(bears, nelly)]).is_err(),
        "a suspected creature can't block"
    );
    assert!(try_declare_blocks(&s, P1, &[(lions, nelly)]).is_ok());
}

/// "Whenever one or more creatures an opponent controls deal combat damage
/// to one or more of your opponents, you and the controller of those
/// creatures each draw a card": here by redirecting it to its controller.
#[test]
fn nelly_borca_draws_for_both_when_an_opponent_hurts_themself() {
    let s = plenty(
        Scenario::new()
            .turn(2)
            .active_player(P1)
            .battlefield(P0, &[NELLY_BORCA_IMPULSIVE_ACCUSER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, MOUNTAIN])
            .hand(P0, &[REFLECT_DAMAGE])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
    )
    .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P1, &[bears], P0);
    let hands = |s: &GameState| (s.player(P0).hand.len(), s.player(P1).hand.len());
    // Damage to you is nobody's card.
    let hit = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!((hit.player(P0).life, hands(&hit)), (18, (1, 0)));
    let s = act(&s, GameAction::pass(P1));
    let mut lands = s.find_all_on_battlefield(P0, &PLAINS);
    lands.push(bf(&s, P0, &MOUNTAIN));
    let s = cast(&s, P0, &REFLECT_DAMAGE, vec![], Payment::tap(&lands));
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = choose(&s, P0, vec![bears]);
    }
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
    assert_eq!(hands(&s), (1, 1), "each drew one");
}

// ----- Take the Bait --------------------------------------------------------------------------

/// P1 attacks P0 and P0's Jace with two creatures, P0 holding Take the Bait
/// and the mana for it.
fn baited() -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P0, &[PLAINS, PLAINS, MOUNTAIN, MOUNTAIN])
        .permanent(P0, test_jace())
        .hand(P0, &[TAKE_THE_BAIT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let main = act(&s, GameAction::pass(P1));
    assert!(bait(&main).is_err(), "only during combat");
    let jace = s
        .permanents()
        .find(|o| o.card.has_type(CardType::Planeswalker))
        .map(|o| o.id)
        .unwrap();
    let attackers = vec![
        AttackDeclaration {
            attacker: bears,
            target: AttackTarget::Player(P0),
        },
        AttackDeclaration {
            attacker: giant,
            target: AttackTarget::Planeswalker(jace),
        },
    ];
    let s = act(
        &to_declare_attackers(&s),
        GameAction::declare_attackers(P1, attackers).build(),
    );
    (act(&s, GameAction::pass(P1)), bears, giant)
}

fn bait(s: &GameState) -> Result<GameState, InvalidAction> {
    let mut lands = s.find_all_on_battlefield(P0, &PLAINS);
    lands.extend(s.find_all_on_battlefield(P0, &MOUNTAIN));
    try_cast(s, P0, &TAKE_THE_BAIT, vec![], Payment::tap(&lands))
}

fn loyalty(s: &GameState) -> u32 {
    s.permanents()
        .find(|o| o.card.has_type(CardType::Planeswalker))
        .unwrap()
        .counter(&CounterKind::Loyalty)
}

/// "Prevent all combat damage that would be dealt to you and planeswalkers
/// you control this turn. Untap all attacking creatures and goad them. After
/// this phase, there is an additional combat phase."
#[test]
fn take_the_bait_makes_them_attack_again_for_nothing() {
    let (s, bears, giant) = baited();
    let before = loyalty(&s);
    let s = resolve_top(&bait(&s).unwrap());
    for attacker in [bears, giant] {
        assert!(!s.object(attacker).unwrap().tapped);
        assert_eq!(s.goaders(attacker), vec![P0]);
        assert!(s.object(attacker).unwrap().attacking.is_some());
    }
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!((s.player(P0).life, loyalty(&s)), (20, before));
    // Straight to another combat phase, where they must attack.
    let s = advance_until(&s, |s| s.turn.step != Step::EndOfCombat);
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_err());
    let s = attack(&s, P1, &[bears, giant], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P0).life, 20, "this turn");
}

/// "Only ... on an opponent's turn."
#[test]
fn take_the_bait_is_refused_on_your_own_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, MOUNTAIN, MOUNTAIN, GRIZZLY_BEARS])
        .hand(P0, &[TAKE_THE_BAIT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    assert!(bait(&s).is_err());
}

/// Mirko killed in response to its end step trigger: "less than Mirko's"
/// power is judged by the power it last had on the battlefield (608.2h).
#[test]
fn mirko_gone_in_response_still_returns_the_card() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRKO_OBSESSIVE_THEORIST])
        .counters(
            P0,
            &MIRKO_OBSESSIVE_THEORIST,
            CounterKind::PlusOnePlusOne,
            2,
        )
        .graveyard(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[PLAINS])
        .hand(P1, &[SWORDS_TO_PLOWSHARES])
        .build();
    let mirko = bf(&s, P0, &MIRKO_OBSESSIVE_THEORIST);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = if s.pending.is_some() {
        let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    assert_eq!(s.stack.len(), 1);
    let s = act(&s, GameAction::pass(P0));
    let plains = bf(&s, P1, &PLAINS);
    let s = cast(
        &s,
        P1,
        &SWORDS_TO_PLOWSHARES,
        vec![Target::Object(mirko)],
        Payment::tap(&[plains]),
    );
    let s = resolve_top(&resolve_top(&s));
    let s = option(&s, P0, 1);
    bf(&s, P0, &GRIZZLY_BEARS);
}
