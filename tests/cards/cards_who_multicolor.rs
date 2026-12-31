//! Behaviour tests for the multicolor Doctor Who (WHO) cards.

use crate::common::*;
use mtg_engine::cards::{ids::*, token_ids};
use mtg_engine::*;

/// Resolves the stack, scrying nothing away, until a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = resolve_stack(s);
    while matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ) {
        s = resolve_stack(&keep_all(&s));
    }
    s
}

/// The player's tokens with this name.
fn tokens(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.card.is_token && o.card.name.trim_end_matches(" Token") == name
        })
        .collect()
}

fn time_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::time())
}

fn lands(s: &GameState, p: PlayerId, card: &OracleId, n: usize) -> Payment {
    Payment::tap(&s.find_all_on_battlefield(p, card)[..n])
}

/// Pays with `n` Volcanic Islands, the first one's mana blue.
fn volcanic(s: &GameState, n: usize) -> Payment {
    let islands = s.find_all_on_battlefield(P0, &VOLCANIC_ISLAND);
    let color = |i| {
        if i == 0 {
            ManaType::Blue
        } else {
            ManaType::Red
        }
    };
    Payment {
        mana_sources: (0..n)
            .map(|i| ManaSource::new(islands[i], 0, Some(color(i))))
            .collect(),
        ..Payment::default()
    }
}

/// To the declare-blockers decision with `attackers` attacking P1.
fn attack_to_blocks(s: &GameState, attackers: &[ObjectId]) -> GameState {
    to_declare_blockers(&attack(&to_declare_attackers(s), P0, attackers, P1))
}

// ----- Alistair, the Brigadier -------------------------------------------------

#[test]
fn alistair_the_brigadier_makes_a_soldier_for_each_historic_spell() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[ALISTAIR_THE_BRIGADIER])
            .hand(P0, &[ORNITHOPTER, GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(tokens(&s, P0, "Soldier").len(), 0, "not historic");
    let s = cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "above the spell");
    let s = resolve_top(&s);
    let soldiers = tokens(&s, P0, "Soldier");
    assert_eq!(soldiers.len(), 1);
    assert_eq!(pt(&s, soldiers[0]), (1, 1));
}

#[test]
fn alistair_the_brigadier_pumps_by_the_historic_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[ALISTAIR_THE_BRIGADIER, ORNITHOPTER, GRIZZLY_BEARS])
        .battlefield(P0, &[FOREST; 8])
        .battlefield(P1, &[SOL_RING, HILL_GIANT])
        .build();
    let alistair = bf(&s, P0, &ALISTAIR_THE_BRIGADIER);
    let s = attack(&to_declare_attackers(&s), P0, &[alistair], P1);
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(lands(&s, P0, &FOREST, 8)));
    // Alistair and Ornithopter.
    assert_eq!(pt(&paid, alistair), (5, 5));
    assert_eq!(pt(&paid, bf(&paid, P0, &GRIZZLY_BEARS)), (4, 4));
    assert_eq!(pt(&paid, bf(&paid, P1, &HILL_GIANT)), (3, 3));
    let declined = pay(&s, P0, None);
    assert_eq!(pt(&declined, alistair), (3, 3));
}

// ----- Ashad, the Lone Cyberman ------------------------------------------------

fn trinket(name: &str) -> CardDefinition {
    CardDefinition::artifact(OracleId::new(format!("test-{name}")), name, "{1}")
}

#[test]
fn ashad_the_lone_cyberman_gives_the_first_nonlegendary_artifact_casualty() {
    let s = plenty(
        Scenario::new()
            .battlefield(
                P0,
                &[
                    ASHAD_THE_LONE_CYBERMAN,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    ORNITHOPTER,
                ],
            )
            .hand(P0, &[SHOCK])
            .card_in_hand(P0, trinket("Legend").legendary())
            .card_in_hand(P0, trinket("Trinket"))
            .card_in_hand(P0, trinket("Gadget")),
        P0,
    )
    .build();
    let ashad = bf(&s, P0, &ASHAD_THE_LONE_CYBERMAN);
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let casualty = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Casualty(id)],
        ..Payment::from_pool()
    };
    let card = |s: &GameState, name: &str| s.find_in_hand_named(P0, name).unwrap();
    // A legendary artifact spell and another card have none.
    assert!(cast_from(&s, P0, card(&s, "Legend"), vec![], casualty(bears[0])).is_err());
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    assert!(cast_from(&s, P0, shock, vec![Target::Player(P1)], casualty(bears[0])).is_err());
    // They don't count as the first.
    let s = settle(&cast_from(&s, P0, card(&s, "Legend"), vec![], Payment::from_pool()).unwrap());
    let small = bf(&s, P0, &ORNITHOPTER);
    assert!(
        cast_from(&s, P0, card(&s, "Trinket"), vec![], casualty(small)).is_err(),
        "power 0"
    );
    let s = cast_from(&s, P0, card(&s, "Trinket"), vec![], casualty(bears[0])).unwrap();
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(pt(&s, ashad), (4, 4), "another creature was sacrificed");
    let made = |s: &GameState| {
        s.permanents_controlled_by(P0)
            .into_iter()
            .filter(|id| s.object(*id).unwrap().card.name == "Trinket")
            .count()
    };
    assert_eq!(made(&s), 2);
    assert_eq!(tokens(&s, P0, "Trinket").len(), 1, "the copy is a token");
    // The second one of the turn hasn't it.
    assert!(cast_from(&s, P0, card(&s, "Gadget"), vec![], casualty(bears[1])).is_err());
    let plain =
        settle(&cast_from(&s, P0, card(&s, "Gadget"), vec![], Payment::from_pool()).unwrap());
    assert_eq!(tokens(&plain, P0, "Gadget").len(), 0);
}

// ----- Bigger on the Inside ----------------------------------------------------

/// Bigger on the Inside on P0's Mountain, cards to cast for both, and small
/// cards to cascade into.
fn bigger() -> Scenario {
    Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .attached(P0, &BIGGER_ON_THE_INSIDE, P0, &MOUNTAIN)
        .library(
            P0,
            &[FOREST, ORNITHOPTER, FOREST, ORNITHOPTER, FOREST, FOREST],
        )
        .library(P1, &[FOREST, ORNITHOPTER, FOREST, FOREST])
        .hand(P0, &[SHOCK, SHOCK, SHOCK])
        .hand(P1, &[SHOCK, SHOCK])
}

fn use_bigger(s: &GameState, on: PlayerId, color: Color) -> GameState {
    let land = bf(s, P0, &MOUNTAIN);
    let i = ability_index(s, land, "adds two mana");
    let s = activate(s, P0, land, i, vec![Target::Player(on)], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 1, "it targets: not a mana ability");
    let s = resolve_top(&s);
    let d = s.pending.clone().expect("a color");
    assert_eq!(d.player(), on, "that player chooses the color");
    let i = Color::ALL.iter().position(|c| *c == color).unwrap();
    option(&s, on, i)
}

fn is_cascading(s: &GameState) -> bool {
    matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { .. },
            ..
        })
    )
}

#[test]
fn bigger_on_the_inside_gives_your_next_spell_cascade() {
    let s = bigger().mana(P0, ManaType::Red, 1).build();
    // A spell cast before it isn't the next one.
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    let s = use_bigger(&s, P0, Color::Red);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "cascade");
    let s = resolve_top(&s);
    assert!(is_cascading(&s), "{:?}", s.pending);
    let hit = exiled(&s, &ORNITHOPTER);
    let s = settle(&cast_from(&s, P0, hit, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_some());
    assert_eq!(s.player(P1).life, 16);
    // Only the next one.
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn bigger_on_the_inside_can_target_an_opponent() {
    let s = bigger().mana(P0, ManaType::Red, 1).build();
    let s = use_bigger(&s, P1, Color::Red);
    assert_eq!(s.player(P1).mana_pool.total(), 2);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "not your next spell");
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 3, "theirs has cascade");
    let s = resolve_top(&s);
    assert_eq!(s.pending.as_ref().unwrap().player(), P1);
    let s = option(&s, P1, 0);
    assert_eq!(s.player(P1).library.len(), 4, "on the bottom");
}

#[test]
fn bigger_on_the_inside_ends_with_the_turn() {
    let s = bigger().battlefield(P0, &[MOUNTAIN]).build();
    let s = use_bigger(&s, P1, Color::Red);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let s = GameState::clone(&s);
    let s = Scenario::new().mana(P1, ManaType::Red, 1).add_to(&s);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

// ----- Blink -------------------------------------------------------------------

#[test]
fn blink_shuffles_a_creature_away_and_its_owner_investigates() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[BLINK])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .unknown_library(P1, 3),
        P0,
        "{2}{U}{B}",
    )
    .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &BLINK, vec![], Payment::from_pool()));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.player(P1).library.len(), 4);
    assert_eq!(tokens(&s, P1, "Clue").len(), 1);
    assert_eq!(tokens(&s, P0, "Clue").len(), 0);
}

/// From chapter II, all the way to the sacrifice.
#[test]
fn blink_makes_angels_that_stop_being_creatures() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Draw)
        .battlefield(P0, &[BLINK, GRIZZLY_BEARS])
        .hand(P1, &[GRIZZLY_BEARS, SHOCK])
        .battlefield(P1, &[FOREST, FOREST, MOUNTAIN])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let in_main = |s: &GameState, p: PlayerId| {
        advance_until(s, |s| {
            s.turn.active_player == p
                && s.turn.step == Step::PrecombatMain
                && (s.pending.is_some() || s.priority.is_some())
        })
    };
    let s = resolve_top(&in_main(&s, P0));
    let angel = tokens(&s, P0, "Alien Angel")[0];
    assert_eq!(pt(&s, angel), (2, 2));
    assert!(s.has_keyword(angel, Keyword::FirstStrike) && s.has_keyword(angel, Keyword::Vigilance));
    let s = in_main(&s, P1);
    let burn = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        lands(&s, P1, &MOUNTAIN, 1),
    );
    assert_eq!(burn.stack.len(), 1, "not a creature spell");
    let s = resolve_top(&cast(
        &s,
        P1,
        &GRIZZLY_BEARS,
        vec![],
        lands(&s, P1, &FOREST, 2),
    ));
    let c = s.characteristics(angel).unwrap();
    assert_eq!(c.types, [CardType::Artifact]);
    assert!(!c.has_subtype("Angel") && !c.has_subtype("Alien"));
    let s = settle(&s);
    // Chapter III on P0's next turn: a creature again.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(s.characteristics(angel).unwrap().has_subtype("Angel"));
    // P0's own token, shuffled into the library, ceases to exist; P0
    // investigates.
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(tokens(&s, P0, "Clue").len(), 1);
    // Chapter IV, then it's sacrificed.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    let s = settle(&in_main(&s, P0));
    assert_eq!(tokens(&s, P0, "Alien Angel").len(), 1);
    assert!(s.find_in_graveyard(P0, &BLINK).is_some());
}

// ----- Cult of Skaro -----------------------------------------------------------

#[test]
fn cult_of_skaro_does_one_of_four_things_at_random() {
    let mut seen = [0; 4];
    for seed in 0..40 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[CULT_OF_SKARO, ORNITHOPTER, GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .build();
        let cult = bf(&s, P0, &CULT_OF_SKARO);
        let s = attack(&to_declare_attackers(&s), P0, &[cult], P1);
        assert!(s.pending.is_none(), "nobody chooses");
        let s = settle(&s);
        let thopter = bf(&s, P0, &ORNITHOPTER);
        let did = [
            pt(&s, cult) == (5, 5) && pt(&s, thopter) == (1, 3),
            s.player(P0).hand.len() == 2,
            tokens(&s, P0, "Dalek").len() == 1,
            s.player(P1).life == 16,
        ];
        assert_eq!(did.iter().filter(|d| **d).count(), 1, "seed {seed}");
        assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
        seen[did.iter().position(|d| *d).unwrap()] += 1;
        if let [dalek] = tokens(&s, P0, "Dalek")[..] {
            assert_eq!(pt(&s, dalek), (3, 3));
            assert!(s.has_keyword(dalek, Keyword::Menace));
        }
    }
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
}

// ----- Davros, Dalek Creator ---------------------------------------------------

/// P0's end step with Davros, after `shocks` Shocks at P1, who has two cards.
fn davros(shocks: usize) -> GameState {
    let mut s = Scenario::new()
        .battlefield(P0, &[DAVROS_DALEK_CREATOR])
        .hand(P0, &[SHOCK, SHOCK])
        .unknown_library(P0, 5)
        .hand(P1, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    for _ in 0..shocks {
        s = settle(&cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
    }
    through_end_step(&s)
}

#[test]
fn davros_dalek_creator_needs_three_life_lost() {
    let s = davros(1);
    assert!(s.pending.is_none());
    assert_eq!(tokens(&s, P0, "Dalek").len(), 0);
}

#[test]
fn davros_dalek_creator_makes_a_dalek_and_a_villainous_choice() {
    let s = davros(2);
    assert_eq!(tokens(&s, P0, "Dalek").len(), 1);
    assert_eq!(
        s.pending.as_ref().unwrap().player(),
        P1,
        "the opponent chooses"
    );
    assert_eq!(
        queries::choice_labels(&s),
        ["You draw a card", "That player discards a card"]
    );
    let drew = option(&s, P1, 0);
    assert_eq!(
        (drew.player(P0).hand.len(), drew.player(P1).hand.len()),
        (1, 2)
    );
    let s = option(&s, P1, 1);
    let card = s.find_in_hand(P1, &FOREST).unwrap();
    let s = choose(&s, P1, vec![card]);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (0, 1));
}

// ----- Dinosaurs on a Spaceship ------------------------------------------------

#[test]
fn dinosaurs_on_a_spaceship_makes_a_dinosaur_for_each_time_counter() {
    let s = pool_for(
        Scenario::new()
            .turn(2)
            .hand(P0, &[DINOSAURS_ON_A_SPACESHIP])
            .unknown_library(P0, 20)
            .unknown_library(P1, 20),
        P0,
        "{3}{R}{W}",
    )
    .build();
    let card = s.find_in_hand(P0, &DINOSAURS_ON_A_SPACESHIP).unwrap();
    let mut s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(time_counters(&s, exiled(&s, &DINOSAURS_ON_A_SPACESHIP)), 4);
    for n in 1..=3 {
        s = advance_until(&s, |s| s.turn.active_player == P1);
        s = settle(&advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep
        }));
        let made = tokens(&s, P0, "Dinosaur");
        assert_eq!(made.len(), n);
        assert_eq!(pt(&s, made[0]), (2, 2));
        assert!(s.has_keyword(made[0], Keyword::Flying) && s.has_keyword(made[0], Keyword::Haste));
    }
    // The last one: both abilities trigger.
    s = advance_until(&s, |s| s.turn.active_player == P1);
    s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    s = resolve_top(&s);
    assert_eq!(s.stack.len(), 2);
    s = resolve_stack(&s);
    if s.pending.is_some() {
        let id = exiled(&s, &DINOSAURS_ON_A_SPACESHIP);
        s = settle(&cast_from(&s, P0, id, vec![], free()).unwrap());
    }
    let made = tokens(&s, P0, "Dinosaur");
    assert_eq!(made.len(), 4);
    let big = bf(&s, P0, &DINOSAURS_ON_A_SPACESHIP);
    assert_eq!(pt(&s, big), (7, 7), "not itself");
    assert!(s.has_keyword(big, Keyword::Haste), "from suspend");
    assert_eq!(pt(&s, made[0]), (3, 3));
    assert!(s.has_keyword(made[0], Keyword::Vigilance) && s.has_keyword(made[0], Keyword::Trample));
}

// ----- Duggan, Private Detective -----------------------------------------------

#[test]
fn duggan_private_detective_investigates_as_he_enters_and_attacks() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[DUGGAN_PRIVATE_DETECTIVE, FOREST, FOREST, FOREST])
            .unknown_library(P0, 5),
        P0,
        "{2}{G}{U}",
    )
    .build();
    let s = settle(&play(&s, P0, &DUGGAN_PRIVATE_DETECTIVE, vec![]));
    let duggan = bf(&s, P0, &DUGGAN_PRIVATE_DETECTIVE);
    assert_eq!(pt(&s, duggan), (3, 3));
    assert_eq!(tokens(&s, P0, "Clue").len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[DUGGAN_PRIVATE_DETECTIVE])
        .hand(P0, &[FOREST])
        .build();
    let duggan = bf(&s, P0, &DUGGAN_PRIVATE_DETECTIVE);
    let s = settle(&attack(&to_declare_attackers(&s), P0, &[duggan], P1));
    assert_eq!(tokens(&s, P0, "Clue").len(), 1);
}

#[test]
fn duggan_private_detective_punches_once() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[DUGGAN_PRIVATE_DETECTIVE])
            .hand(P0, &[FOREST, FOREST])
            .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
            .turn(2)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10),
        P0,
    )
    .build();
    let duggan = bf(&s, P0, &DUGGAN_PRIVATE_DETECTIVE);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let punch = |s: &GameState, at: ObjectId| {
        use_ability(
            s,
            P0,
            &DUGGAN_PRIVATE_DETECTIVE,
            "Important Punch",
            vec![Target::Object(at)],
        )
    };
    assert!(punch(&s, duggan).is_err(), "another target creature");
    let s = settle(&punch(&s, angel).unwrap());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(), "4 damage");
    // Not on a later turn either.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let s = plenty(Scenario::new(), P0).add_to(&s);
    assert!(!s.object(duggan).unwrap().tapped);
    assert!(punch(&s, bf(&s, P1, &HILL_GIANT)).is_err());
}

// ----- Frost Fair Lure Fish ----------------------------------------------------

#[test]
fn frost_fair_lure_fish_brings_fish_and_tapped_treasures() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[FROST_FAIR_LURE_FISH])
            .battlefield(P1, &[ELITE_VANGUARD, GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let s = settle(&play(&s, P0, &FROST_FAIR_LURE_FISH, vec![]));
    let fish = tokens(&s, P0, "Fish");
    assert_eq!(fish.len(), 2);
    let treasures = tokens(&s, P0, "Treasure");
    assert_eq!(treasures.len(), 2);
    assert!(treasures.iter().all(|t| s.object(*t).unwrap().tapped));
    // They have haste, and Humans can't block them.
    let big = bf(&s, P0, &FROST_FAIR_LURE_FISH);
    let s = attack_to_blocks(&s, &[big, fish[0], fish[1]]);
    let human = bf(&s, P1, &ELITE_VANGUARD);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(try_declare_blocks(&s, P1, &[(human, big)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(human, fish[0])]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears, big)]).is_ok());
}

#[test]
fn frost_fair_lure_fish_is_foretold() {
    let s = Scenario::new()
        .turn(2)
        .hand(P0, &[FROST_FAIR_LURE_FISH])
        .battlefield(P0, &[VOLCANIC_ISLAND; 5])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let card = s.find_in_hand(P0, &FROST_FAIR_LURE_FISH).unwrap();
    let s = act(
        &s,
        GameAction::Foretell {
            player: P0,
            card,
            payment: volcanic(&s, 2),
        },
    );
    let foretold = exiled_owned_by(&s, P0)[0];
    let paid = |s: &GameState| Payment {
        alternative: Some(AlternativeCost::Foretell),
        ..volcanic(s, 5)
    };
    // A creature spell: not during the opponent's turn.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End && s.priority == Some(P0)
    });
    assert!(cast_from(&s, P0, foretold, vec![], paid(&s)).is_err());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let s = settle(&cast_from(&s, P0, foretold, vec![], paid(&s)).unwrap());
    assert_eq!(tokens(&s, P0, "Fish").len(), 2);
}

// ----- Gallifrey Falls // No More ----------------------------------------------

fn cast_gallifrey(s: &GameState, half: Option<SplitHalf>, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand(P0, &GALLIFREY_FALLS_NO_MORE).unwrap();
    let b = GameAction::cast(P0, card)
        .targets(targets)
        .payment(Payment::from_pool());
    let b = match half {
        Some(h) => b.half(h),
        None => b.fused(),
    };
    settle(&act(s, b.build()))
}

#[test]
fn gallifrey_falls_no_more() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[GALLIFREY_FALLS_NO_MORE, SHOCK])
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[SERRA_ANGEL, COLOSSAL_DREADMAW]),
        P0,
    )
    .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let falls = cast_gallifrey(&s, Some(SplitHalf::Left), vec![]);
    assert_eq!(exiled_owned_by(&falls, P0).len(), 2);
    exiled(&falls, &SERRA_ANGEL);
    // One that survived is exiled if it dies later this turn.
    let beast = bf(&falls, P1, &COLOSSAL_DREADMAW);
    let dead = settle(&cast(
        &falls,
        P0,
        &SHOCK,
        vec![Target::Object(beast)],
        Payment::from_pool(),
    ));
    exiled(&dead, &COLOSSAL_DREADMAW);
    let phased = cast_gallifrey(
        &s,
        Some(SplitHalf::Right),
        vec![Target::Object(bears), Target::Object(giant)],
    );
    assert!(phased.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(exiled_owned_by(&phased, P0).is_empty());
    // Zero targets is any number; fused, the left half happens first.
    let none = cast_gallifrey(&s, Some(SplitHalf::Right), vec![]);
    assert!(none.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let fused = cast_gallifrey(&s, None, vec![Target::Object(giant)]);
    exiled(&fused, &SERRA_ANGEL);
}

// ----- Gallifrey Stands --------------------------------------------------------

#[test]
fn gallifrey_stands_returns_every_doctor_card() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[GALLIFREY_STANDS])
            .graveyard(P0, &[THE_NINTH_DOCTOR, GRIZZLY_BEARS, THE_EIGHTH_DOCTOR])
            .graveyard(P1, &[THE_NINTH_DOCTOR]),
        P0,
    )
    .build();
    let s = settle(&play(&s, P0, &GALLIFREY_STANDS, vec![]));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

fn doctor(n: usize) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-doctor-{n}")),
        &format!("Doctor {n}"),
        "{4}",
        &["Time Lord", "Doctor"],
        2,
        2,
    )
}

/// P0's upkeep with Gallifrey Stands and `n` Doctors, the trigger resolving.
fn stands_upkeep(n: usize) -> GameState {
    let sc = Scenario::new()
        .battlefield(P0, &[GALLIFREY_STANDS])
        .hand(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, doctor(99));
    let sc = (0..n).fold(sc, |sc, i| sc.permanent(P0, doctor(i)));
    resolve_top(&at_upkeep_of(sc, P0))
}

#[test]
fn gallifrey_stands_wins_with_thirteen_doctors() {
    let s = stands_upkeep(12);
    let new = s.find_in_hand_named(P0, "Doctor 99").unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert!(!choose(&s, P0, vec![]).is_finished(), "twelve");
    let won = choose(&s, P0, vec![new]);
    assert!(won.is_finished());
    // Thirteen already: putting nothing onto the battlefield wins too.
    assert!(choose(&stands_upkeep(13), P0, vec![]).is_finished());
}

// ----- Great Intelligence's Plan -----------------------------------------------

fn great_plan() -> GameState {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[GREAT_INTELLIGENCES_PLAN])
            .library(P0, &[SERRA_ANGEL, FOREST, SHOCK, FOREST, FOREST])
            .hand(P1, &[FOREST, FOREST, SHOCK, GRIZZLY_BEARS]),
        P0,
        "{4}{U}{B}",
    )
    .build();
    let target = |p| vec![Target::Player(p)];
    let card = s.find_in_hand(P0, &GREAT_INTELLIGENCES_PLAN).unwrap();
    assert!(cast_from(&s, P0, card, target(P0), Payment::from_pool()).is_err());
    let s = settle(&cast_from(&s, P0, card, target(P1), Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3, "drawn first");
    assert_eq!(s.pending.as_ref().unwrap().player(), P1);
    s
}

#[test]
fn great_intelligences_plan_discards_three() {
    let s = option(&great_plan(), P1, 0);
    let all = s.player(P1).hand.clone();
    let s = choose(&s, P1, all[..3].to_vec());
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P0).hand.len(), 3);
}

#[test]
fn great_intelligences_plan_casts_a_drawn_spell() {
    let s = option(&great_plan(), P1, 1);
    assert_eq!(s.pending.as_ref().unwrap().player(), P0);
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let cast = settle(&cast_from(&s, P0, angel, vec![], free()).unwrap());
    assert!(cast.pending.is_none(), "one spell");
    assert!(cast.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    let none = option(&s, P0, 0);
    assert!(none.pending.is_none());
    assert_eq!(none.player(P0).hand.len(), 3);
    assert_eq!(none.player(P1).hand.len(), 4);
}

// ----- Heaven Sent -------------------------------------------------------------

/// Chapter III resolving, with P1 at `life`.
fn heaven_sent_at(life: i32) -> GameState {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Draw)
        .life(P1, life)
        .battlefield(P0, &[HEAVEN_SENT, VOLCANIC_ISLAND, VOLCANIC_ISLAND])
        .counters(P0, &HEAVEN_SENT, CounterKind::lore(), 1)
        .unknown_library(P0, 20)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    settle(&s)
}

#[test]
fn heaven_sent_starts_again_while_the_opponent_lives() {
    let s = heaven_sent_at(2);
    assert_eq!(s.player(P1).life, 1);
    assert_eq!(s.player(P0).hand.len(), 0);
    let saga = exiled(&s, &HEAVEN_SENT);
    let again = settle(&cast_from(&s, P0, saga, vec![], volcanic(&s, 2)).unwrap());
    assert!(again.find_on_battlefield(P0, &HEAVEN_SENT).is_some());
    assert_eq!(tokens(&again, P0, "Clue").len(), 1, "chapter I");
    // It isn't free, and only this turn.
    assert!(cast_from(&s, P0, saga, vec![], Payment::default()).is_err());
    let later = advance_until(&s, |s| s.turn.active_player == P1);
    let later = advance_until(&later, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let paid = volcanic(&later, 2);
    assert!(cast_from(&later, P0, saga, vec![], paid).is_err());
}

#[test]
fn heaven_sent_draws_seven_when_it_kills() {
    let s = heaven_sent_at(1);
    assert_eq!(s.player(P1).life, 0);
    assert_eq!(s.player(P0).hand.len(), 7);
    assert!(s.exile.is_empty());
    assert!(s.is_finished());
}

#[test]
fn heaven_sent_investigates() {
    let s = pool_for(Scenario::new().hand(P0, &[HEAVEN_SENT]), P0, "{U}{R}").build();
    let s = settle(&play(&s, P0, &HEAVEN_SENT, vec![]));
    assert_eq!(tokens(&s, P0, "Clue").len(), 1);
}

// ----- Idris, Soul of the TARDIS -----------------------------------------------

#[test]
fn idris_soul_of_the_tardis_has_the_exiled_cards_abilities() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[IDRIS_SOUL_OF_THE_TARDIS, UNSUMMON])
            .battlefield(P0, &[ROD_OF_RUIN, SOL_RING])
            .battlefield(P1, &[ORNITHOPTER])
            .turn(2)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10),
        P0,
    )
    .build();
    let s = settle(&play(&s, P0, &IDRIS_SOUL_OF_THE_TARDIS, vec![]));
    let idris = bf(&s, P0, &IDRIS_SOUL_OF_THE_TARDIS);
    assert_eq!(time_counters(&s, idris), 3);
    let theirs = bf(&s, P1, &ORNITHOPTER);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![theirs]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let rod = bf(&s, P0, &ROD_OF_RUIN);
    let s = settle(&choose(&s, P0, vec![rod]));
    exiled(&s, &ROD_OF_RUIN);
    assert_eq!(pt(&s, idris), (7, 7), "mana value 4");
    // It leaves: the artifact returns.
    let gone = settle(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(idris)],
        Payment::from_pool(),
    ));
    assert!(gone.find_on_battlefield(P0, &ROD_OF_RUIN).is_some());
    // On its next turn it uses the ability.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let s = plenty(Scenario::new(), P0).add_to(&s);
    let i = ability_index(&s, idris, "1 damage");
    let s = activate(
        &s,
        P0,
        idris,
        i,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(settle(&s).player(P1).life, 19);
    assert!(s.object(idris).unwrap().tapped);
}

#[test]
fn idris_soul_of_the_tardis_alone_exiles_nothing() {
    let s = plenty(Scenario::new().hand(P0, &[IDRIS_SOUL_OF_THE_TARDIS]), P0).build();
    let s = settle(&play(&s, P0, &IDRIS_SOUL_OF_THE_TARDIS, vec![]));
    assert!(s.pending.is_none());
    assert_eq!(pt(&s, bf(&s, P0, &IDRIS_SOUL_OF_THE_TARDIS)), (3, 3));
}

// ----- Jenny, Generated Anomaly ------------------------------------------------

#[test]
fn jenny_generated_anomaly_explores_twice() {
    let s = Scenario::new()
        .battlefield(P0, &[JENNY_GENERATED_ANOMALY])
        .library(P0, &[FOREST, GRIZZLY_BEARS, FOREST])
        .build();
    let jenny = bf(&s, P0, &JENNY_GENERATED_ANOMALY);
    let s = attack(&to_declare_attackers(&s), P0, &[jenny], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.player(P1).life, 18);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "a land");
    assert_eq!(pt(&s, jenny), (2, 3));
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(pt(&s, jenny), (3, 4), "a nonland");
    assert!(s.pending.is_some(), "top or graveyard");
}

// ----- Judoon Enforcers --------------------------------------------------------

#[test]
fn judoon_enforcers_lets_one_creature_attack_you() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[JUDOON_ENFORCERS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let (a, b) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P1, &[a, b], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[a], P0).is_ok());

    // Its controller's attacks aren't limited.
    let s = Scenario::new()
        .battlefield(P0, &[JUDOON_ENFORCERS, GRIZZLY_BEARS])
        .build();
    let (a, b) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &JUDOON_ENFORCERS));
    assert!(try_declare_attack(&to_declare_attackers(&s), P0, &[a, b], P1).is_ok());
}

#[test]
fn judoon_enforcers_suspends() {
    let s = pool_for(
        Scenario::new().hand(P0, &[JUDOON_ENFORCERS]),
        P0,
        "{1}{R}{W}",
    )
    .build();
    let card = s.find_in_hand(P0, &JUDOON_ENFORCERS).unwrap();
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(time_counters(&s, exiled(&s, &JUDOON_ENFORCERS)), 6);
}

// ----- Kate Stewart ------------------------------------------------------------

#[test]
fn kate_stewart_makes_a_soldier_for_time_counters_put_on_your_permanents() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[KATE_STEWART])
            .hand(P0, &[REGENERATIONS_RESTORED, JUDOON_ENFORCERS])
            .unknown_library(P0, 5),
        P0,
    )
    .build();
    // A suspended card isn't a permanent.
    let card = s.find_in_hand(P0, &JUDOON_ENFORCERS).unwrap();
    let s = settle(&act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!(tokens(&s, P0, "Soldier").len(), 0);
    // Twelve at once (122.6: entering with them is putting them on it).
    let s = settle(&play(&s, P0, &REGENERATIONS_RESTORED, vec![]));
    assert_eq!(tokens(&s, P0, "Soldier").len(), 1);
}

#[test]
fn kate_stewart_pumps_the_attackers_by_your_time_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[KATE_STEWART, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P0, &[FOREST; 8])
        .battlefield(P0, &[REGENERATIONS_RESTORED])
        .counters(P0, &REGENERATIONS_RESTORED, CounterKind::time(), 3)
        .battlefield(P1, &[REGENERATIONS_RESTORED])
        .counters(P1, &REGENERATIONS_RESTORED, CounterKind::time(), 5)
        .build();
    let kate = bf(&s, P0, &KATE_STEWART);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P0, &[kate, bears], P1);
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(lands(&s, P0, &FOREST, 8)));
    assert_eq!(pt(&paid, kate), (6, 6));
    assert_eq!(pt(&paid, bears), (5, 5));
    assert_eq!(
        pt(&paid, bf(&paid, P0, &HILL_GIANT)),
        (3, 3),
        "not attacking"
    );
    let declined = pay(&s, P0, None);
    assert_eq!(pt(&declined, kate), (3, 3));
}

// ----- Last Night Together -----------------------------------------------------

#[test]
fn last_night_together_gives_two_creatures_a_combat() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[LAST_NIGHT_TOGETHER])
            .battlefield_tapped(P0, &[GRIZZLY_BEARS])
            .battlefield(P0, &[HILL_GIANT, RUNECLAW_BEAR]),
        P0,
        "{3}{R}{G}",
    )
    .build();
    let (bears, giant, third) = (
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P0, &HILL_GIANT),
        bf(&s, P0, &RUNECLAW_BEAR),
    );
    let two = |a, b| vec![Target::Object(a), Target::Object(b)];
    let card = s.find_in_hand(P0, &LAST_NIGHT_TOGETHER).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "two targets"
    );
    assert!(cast_from(&s, P0, card, two(bears, bears), Payment::from_pool()).is_err());
    let s = settle(&cast_from(&s, P0, card, two(bears, giant), Payment::from_pool()).unwrap());
    assert!(!s.object(bears).unwrap().tapped);
    assert_eq!((pt(&s, bears), pt(&s, giant)), ((4, 4), (5, 5)));
    for k in [Keyword::Vigilance, Keyword::Indestructible, Keyword::Haste] {
        assert!(s.has_keyword(bears, k) && s.has_keyword(giant, k));
    }
    // The additional combat, for them alone.
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[third], P1).is_err());
    let s = attack(&s, P0, &[bears, giant], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 11);
    // Then the turn's own combat, for everyone.
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears, giant, third], P1);
    let s = advance_until(&s, |s| s.is_finished());
    assert_eq!(s.player(P1).life, 0);
}

// ----- Lunar Hatchling ---------------------------------------------------------

#[test]
fn lunar_hatchling_landcycles_for_a_basic() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[LUNAR_HATCHLING])
            .library(P0, &[VOLCANIC_ISLAND, GRIZZLY_BEARS, ISLAND, FOREST]),
        P0,
        "{2}",
    )
    .build();
    let s = settle(&cycle(&s, P0, &LUNAR_HATCHLING));
    let dual = find_in_library(&s, P0, &VOLCANIC_ISLAND).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![dual]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &LUNAR_HATCHLING).is_some());
}

#[test]
fn lunar_hatchling_escapes_for_a_land_and_five_cards() {
    let s = pool_for(
        Scenario::new()
            .graveyard(
                P0,
                &[LUNAR_HATCHLING, SHOCK, SHOCK, SHOCK, SHOCK, SHOCK, SHOCK],
            )
            .battlefield(P0, &[FOREST, GRIZZLY_BEARS])
            .battlefield(P1, &[ISLAND]),
        P0,
        "{4}{G}{U}",
    )
    .build();
    let card = s.find_in_graveyard(P0, &LUNAR_HATCHLING).unwrap();
    let shocks: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| *id != card)
        .collect();
    let escape = |land: Option<ObjectId>, n: usize| {
        let exiled = land.into_iter().chain(shocks[..n].iter().copied());
        let payment = Payment {
            alternative: Some(AlternativeCost::Escape),
            additional: exiled.map(AdditionalCost::Exile).collect(),
            ..Payment::from_pool()
        };
        cast_from(&s, P0, card, vec![], payment)
    };
    let forest = bf(&s, P0, &FOREST);
    assert!(escape(None, 5).is_err(), "no land");
    assert!(escape(Some(forest), 4).is_err(), "four cards");
    assert!(escape(Some(bf(&s, P0, &GRIZZLY_BEARS)), 5).is_err());
    assert!(escape(Some(bf(&s, P1, &ISLAND)), 5).is_err(), "you control");
    let s = settle(&escape(Some(forest), 5).unwrap());
    let hatchling = bf(&s, P0, &LUNAR_HATCHLING);
    assert!(s.has_keyword(hatchling, Keyword::Flying));
    assert_eq!(exiled_owned_by(&s, P0).len(), 6);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

// ----- Rassilon, the War President ---------------------------------------------

#[test]
fn rassilon_the_war_president_exiles_a_card_to_play() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(
                P0,
                &[RASSILON_THE_WAR_PRESIDENT, RAGING_GOBLIN, RAGING_GOBLIN],
            )
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
            .hand(P0, &[SHOCK])
            .library(P0, &[SHOCK]),
        P0,
    );
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 18);
    let shock = exiled(&s, &SHOCK);
    let goblins = s.find_all_on_battlefield(P0, &RAGING_GOBLIN);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let conspire = || Payment {
        additional: vec![AdditionalCost::Conspire(goblins.clone())],
        ..Payment::tap(&mountains[..1])
    };
    let at = || vec![Target::Player(P1)];
    // From the hand it has no conspire.
    let held = s.find_in_hand(P0, &SHOCK).unwrap();
    assert!(cast_from(&s, P0, held, at(), conspire()).is_err());
    // It stays playable on a later turn.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Untap
            || s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    let mut s = cast_from(&s, P0, shock, at(), conspire()).unwrap();
    let life = s.player(P0).life;
    while !s.stack.is_empty() {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, at()),
            _ => resolve_top(&s),
        };
    }
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).life, life - 2);
}

#[test]
fn rassilon_the_war_president_lets_you_play_an_exiled_land() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[RASSILON_THE_WAR_PRESIDENT])
            .library(P0, &[ISLAND]),
        P0,
    );
    let s = settle(&s);
    let island = exiled(&s, &ISLAND);
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, island).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "only in a main phase"
    );
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = act(&s, GameAction::play_land(P0, island).build());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
}

// ----- Regenerations Restored --------------------------------------------------

#[test]
fn regenerations_restored_enters_with_twelve() {
    let s = plenty(Scenario::new().hand(P0, &[REGENERATIONS_RESTORED]), P0).build();
    let s = play(&s, P0, &REGENERATIONS_RESTORED, vec![]);
    assert_eq!(time_counters(&s, bf(&s, P0, &REGENERATIONS_RESTORED)), 12);
}

#[test]
fn regenerations_restored_scries_and_gains_life_each_time() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[REGENERATIONS_RESTORED])
            .counters(P0, &REGENERATIONS_RESTORED, CounterKind::time(), 5),
        P0,
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(time_counters(&s, bf(&s, P0, &REGENERATIONS_RESTORED)), 4);
}

#[test]
fn regenerations_restored_takes_an_extra_turn_for_the_last_counter() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[REGENERATIONS_RESTORED])
            .counters(P0, &REGENERATIONS_RESTORED, CounterKind::time(), 1),
        P0,
    );
    let turn = s.turn.number;
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 2, "sacrifice it, and this");
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 21);
    exiled(&s, &REGENERATIONS_RESTORED);
    let s = advance_until(&s, |s| s.turn.number > turn);
    assert_eq!(s.turn.active_player, P0, "an extra turn");
}

// ----- Run for Your Life -------------------------------------------------------

#[test]
fn run_for_your_life_hastens_one_or_two_creatures() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[RUN_FOR_YOUR_LIFE])
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, RUNECLAW_BEAR])
            .battlefield(P1, &[SERRA_ANGEL, RAGING_GOBLIN]),
        P0,
    )
    .build();
    let (bears, giant, third) = (
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P0, &HILL_GIANT),
        bf(&s, P0, &RUNECLAW_BEAR),
    );
    let card = s.find_in_hand(P0, &RUN_FOR_YOUR_LIFE).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let one = settle(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(one.has_keyword(bears, Keyword::Haste));
    let two = vec![Target::Object(bears), Target::Object(giant)];
    let s = settle(&cast_from(&s, P0, card, two, Payment::from_pool()).unwrap());
    let s = attack_to_blocks(&s, &[bears, giant, third]);
    let (angel, goblin) = (bf(&s, P1, &SERRA_ANGEL), bf(&s, P1, &RAGING_GOBLIN));
    assert!(try_declare_blocks(&s, P1, &[(angel, bears)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(angel, giant)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(angel, third)]).is_ok());
    assert!(try_declare_blocks(&s, P1, &[(goblin, bears)]).is_ok());
}

#[test]
fn run_for_your_life_escapes() {
    let s = pool_for(
        Scenario::new()
            .graveyard(P0, &[RUN_FOR_YOUR_LIFE, SHOCK, SHOCK, SHOCK, SHOCK])
            .battlefield(P0, &[GRIZZLY_BEARS]),
        P0,
        "{2}{U}{R}",
    )
    .build();
    let card = s.find_in_graveyard(P0, &RUN_FOR_YOUR_LIFE).unwrap();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let payment = Payment {
        alternative: Some(AlternativeCost::Escape),
        additional: s
            .player(P0)
            .graveyard
            .iter()
            .filter(|id| **id != card)
            .map(|id| AdditionalCost::Exile(*id))
            .collect(),
        ..Payment::from_pool()
    };
    let s = settle(&cast_from(&s, P0, card, vec![Target::Object(bears)], payment).unwrap());
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert!(s.find_in_graveyard(P0, &RUN_FOR_YOUR_LIFE).is_some());
}

// ----- Sally Sparrow -----------------------------------------------------------

#[test]
fn sally_sparrow_gives_creature_spells_flash() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[SALLY_SPARROW])
            .hand(P0, &[GRIZZLY_BEARS, SOL_RING]),
        P0,
    )
    .build();
    let s = act(&s, GameAction::pass(P1));
    let ring = s.find_in_hand(P0, &SOL_RING).unwrap();
    assert!(cast_from(&s, P0, ring, vec![], Payment::from_pool()).is_err());
    let s = settle(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn sally_sparrow_investigates_once_each_turn() {
    let s = plenty(
        Scenario::new()
            .battlefield(
                P0,
                &[SALLY_SPARROW, GRIZZLY_BEARS, RUNECLAW_BEAR, HILL_GIANT],
            )
            .battlefield(P1, &[ORNITHOPTER])
            .hand(P0, &[UNSUMMON, UNSUMMON, UNSUMMON, UNSUMMON]),
        P0,
    )
    .build();
    let bounce = |s: &GameState, p, card: &OracleId| {
        let id = bf(s, p, card);
        settle(&cast(
            s,
            P0,
            &UNSUMMON,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ))
    };
    let clues = |s: &GameState| tokens(s, P0, "Clue").len();
    assert_eq!(clues(&bounce(&s, P0, &SALLY_SPARROW)), 0, "other creatures");
    let s = bounce(&s, P1, &ORNITHOPTER);
    assert_eq!(clues(&s), 0, "you control");
    let s = bounce(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(clues(&s), 1);
    let s = bounce(&s, P0, &HILL_GIANT);
    assert_eq!(clues(&s), 1, "only once each turn");
}

/// Ruling: she leaves at the same time as the others.
#[test]
fn sally_sparrow_leaving_with_the_others() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[SALLY_SPARROW, GRIZZLY_BEARS, RUNECLAW_BEAR])
            .hand(P0, &[GALLIFREY_FALLS_NO_MORE]),
        P0,
    )
    .build();
    let s = cast_gallifrey(&s, Some(SplitHalf::Left), vec![]);
    assert!(s.find_on_battlefield(P0, &SALLY_SPARROW).is_none());
    assert_eq!(tokens(&s, P0, "Clue").len(), 1);
}

// ----- Sergeant John Benton ----------------------------------------------------

#[test]
fn sergeant_john_benton_shares_his_intelligence() {
    let s = Scenario::new()
        .battlefield(P0, &[SERGEANT_JOHN_BENTON])
        .counters(P0, &SERGEANT_JOHN_BENTON, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let benton = bf(&s, P0, &SERGEANT_JOHN_BENTON);
    let s = settle(&hit_unblocked(&s, benton));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (3, 3));
}

// ----- Strax, Sontaran Nurse ---------------------------------------------------

#[test]
fn strax_sontaran_nurse_fights_a_creature_of_a_random_player() {
    let (mut mine, mut theirs) = (0, 0);
    for seed in 0..12 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[STRAX_SONTARAN_NURSE, HILL_GIANT, SOL_RING])
            .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
            .mana(P0, ManaType::Red, 2)
            .build();
        let strax = bf(&s, P0, &STRAX_SONTARAN_NURSE);
        let ring = bf(&s, P0, &SOL_RING);
        let i = ability_index(&s, strax, "Grenades!");
        assert!(activate(&s, P0, strax, i, vec![], Payment::from_pool()).is_err());
        let s = activate(&s, P0, strax, i, vec![], sacrificing(ring)).unwrap();
        let s = resolve_top(&s);
        let own = bf(&s, P0, &HILL_GIANT);
        let s = if s.pending.is_some() {
            let refused = |t: ObjectId| {
                apply(
                    &s,
                    GameAction::ChooseTargets {
                        player: P0,
                        targets: vec![Target::Object(t)],
                    },
                    &ApplyFlags::NONE,
                )
                .is_err()
            };
            assert!(refused(strax), "another");
            if refused(own) {
                theirs += 1;
                choose_targets(&s, P0, vec![Target::Object(bf(&s, P1, &SERRA_ANGEL))])
            } else {
                mine += 1;
                assert!(refused(bf(&s, P1, &SERRA_ANGEL)));
                choose_targets(&s, P0, vec![Target::Object(own)])
            }
        } else {
            mine += 1;
            s
        };
        let s = settle(&s);
        assert!(s.object(strax).unwrap().tapped);
        assert_eq!(pt(&s, strax), (6, 6), "dealt damage to a creature");
        assert_eq!(
            s.player(P0).graveyard.len() + s.player(P1).graveyard.len(),
            2
        );
    }
    assert!(mine > 0 && theirs > 0, "{mine} {theirs}");
}

#[test]
fn strax_sontaran_nurse_grows_from_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[STRAX_SONTARAN_NURSE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let strax = bf(&s, P0, &STRAX_SONTARAN_NURSE);
    let s = attack_to_blocks(&s, &[strax]);
    let s = block(&s, P1, bf(&s, P1, &GRIZZLY_BEARS), strax);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.stack.len(), 1);
    let s = settle(&s);
    assert_eq!(pt(&s, strax), (6, 6));
    assert_eq!(s.player(P1).life, 17, "trample");
    // Damage to a player alone isn't enough.
    let s = Scenario::new()
        .battlefield(P0, &[STRAX_SONTARAN_NURSE])
        .build();
    let strax = bf(&s, P0, &STRAX_SONTARAN_NURSE);
    let s = settle(&hit_unblocked(&s, strax));
    assert_eq!(pt(&s, strax), (5, 5));
}

// ----- Partner with: Jenny Flint, Madame Vastra, Rory Williams -----------------

fn blank(name: &str) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{5}",
        &["Human"],
        1,
        1,
    )
}

/// `card` enters under P0 and its partner with ability targets `who`, whose
/// library has the partner.
fn partner_enters(card: &OracleId, partner: &str, who: PlayerId) -> GameState {
    let s = plenty(
        Scenario::new()
            .hand(P0, std::slice::from_ref(card))
            .library(who, &[FOREST])
            .card_in_library(who, blank(partner)),
        P0,
    )
    .build();
    let s = play(&s, P0, card, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(who)]));
    assert_eq!(s.pending.as_ref().unwrap().player(), who, "that player may");
    s
}

#[test]
fn jenny_flint_and_madame_vastra_find_each_other() {
    for (card, partner) in [
        (JENNY_FLINT, "Madame Vastra"),
        (MADAME_VASTRA, "Jenny Flint"),
    ] {
        for who in [P0, P1] {
            let s = partner_enters(&card, partner, who);
            let no = settle(&option(&s, who, 0));
            assert_eq!(no.player(who).library.len(), 2);
            let s = option(&s, who, 1);
            let forest = find_in_library(&s, who, &FOREST).unwrap();
            let pick = |id| GameAction::ChooseObjects {
                player: who,
                objects: vec![id],
            };
            assert!(apply(&s, pick(forest), &ApplyFlags::NONE).is_err());
            let found = *s
                .player(who)
                .library
                .iter()
                .find(|id| s.object(**id).unwrap().card.name == partner)
                .unwrap();
            let s = settle(&choose(&s, who, vec![found]));
            assert!(s.find_in_hand_named(who, partner).is_some());
        }
    }
}

#[test]
fn jenny_flint_trains() {
    let s = Scenario::new()
        .battlefield(P0, &[JENNY_FLINT, HILL_GIANT, RUNECLAW_BEAR])
        .build();
    let jenny = bf(&s, P0, &JENNY_FLINT);
    let (giant, bear) = (bf(&s, P0, &HILL_GIANT), bf(&s, P0, &RUNECLAW_BEAR));
    let s = to_declare_attackers(&s);
    assert!(
        attack(&s, P0, &[jenny, bear], P1).stack.is_empty(),
        "equal power"
    );
    let s = settle(&attack(&s, P0, &[jenny, giant], P1));
    assert_eq!(pt(&s, jenny), (3, 3));
    assert!(s.has_keyword(jenny, Keyword::FirstStrike));
}

#[test]
fn jenny_flint_rewards_sacrificing_clues_and_food() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[JENNY_FLINT, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[MADAME_VASTRA])
            .permanent(
                P0,
                CardDefinition::artifact(OracleId::new("test-clue"), "Hint", "{1}")
                    .with_subtypes(&["Clue"])
                    .with_ability(
                        Ability::activated(vec![Cost::SacrificeThis], vec![], Effect::gain_life(1))
                            .with_text("gain 1 life"),
                    ),
            )
            .permanent(
                P0,
                CardDefinition::artifact(OracleId::new("test-food"), "Lunch", "{1}")
                    .with_subtypes(&["Food"])
                    .with_ability(
                        Ability::activated(vec![Cost::SacrificeThis], vec![], Effect::gain_life(1))
                            .with_text("gain 1 life"),
                    ),
            )
            .permanent(
                P0,
                CardDefinition::artifact(OracleId::new("test-junk"), "Junk", "{1}").with_ability(
                    Ability::activated(vec![Cost::SacrificeThis], vec![], Effect::gain_life(1))
                        .with_text("gain 1 life"),
                ),
            ),
        P0,
    )
    .build();
    let use_up = |s: &GameState, name: &str| {
        let id = s.find_on_battlefield_named(P0, name).unwrap();
        let i = ability_index(s, id, "gain 1 life");
        activate(s, P0, id, i, vec![], Payment::default()).unwrap()
    };
    assert!(use_up(&s, "Junk").pending.is_none());
    let mut s = s;
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let others = [bf(&s, P0, &JENNY_FLINT), bf(&s, P1, &HILL_GIANT)];
    for (n, name) in ["Hint", "Lunch"].into_iter().enumerate() {
        s = use_up(&s, name);
        for bad in others {
            let action = GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bad)],
            };
            assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
        }
        s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
        assert_eq!(pt(&s, bears), (3 + n as i32, 3 + n as i32));
    }
}

#[test]
fn madame_vastra_must_be_blocked_and_eats_what_she_damaged() {
    let s = Scenario::new()
        .battlefield(P0, &[MADAME_VASTRA])
        .battlefield(P0, &[SWAMP; 6])
        .battlefield(P1, &[WALL_OF_STONE, SERRA_ANGEL])
        .hand(P0, &[MURDER, MURDER])
        .build();
    let vastra = bf(&s, P0, &MADAME_VASTRA);
    let wall = bf(&s, P1, &WALL_OF_STONE);
    let s = attack_to_blocks(&s, &[vastra]);
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    let s = advance_until(&block(&s, P1, wall, vastra), |s| {
        s.turn.step == Step::PostcombatMain
    });
    let murder = |s: &GameState, at: ObjectId| {
        let swamps: Vec<ObjectId> = s
            .find_all_on_battlefield(P0, &SWAMP)
            .into_iter()
            .filter(|id| !s.object(*id).unwrap().tapped)
            .collect();
        settle(&cast(
            s,
            P0,
            &MURDER,
            vec![Target::Object(at)],
            Payment::tap(&swamps[..3]),
        ))
    };
    let s = murder(&s, bf(&s, P1, &SERRA_ANGEL));
    assert_eq!(tokens(&s, P0, "Clue").len(), 0, "not damaged by her");
    let s = murder(&s, wall);
    assert_eq!(tokens(&s, P0, "Clue").len(), 1);
    assert_eq!(tokens(&s, P0, "Food").len(), 1);
}

#[test]
fn rory_williams_is_exiled_and_suspended_as_hes_cast() {
    let s = pool_for(
        Scenario::new()
            .turn(2)
            .hand(P0, &[RORY_WILLIAMS])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10),
        P0,
        "{W}{U}",
    )
    .build();
    let s = cast(&s, P0, &RORY_WILLIAMS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let mut s = resolve_top(&s);
    assert!(s.stack.is_empty(), "the spell is exiled");
    assert_eq!(time_counters(&s, exiled(&s, &RORY_WILLIAMS)), 3);
    assert_eq!(tokens(&s, P0, "Clue").len(), 1);
    for left in [2, 1] {
        s = advance_until(&s, |s| s.turn.active_player == P1);
        s = settle(&to_upkeep_trigger(&s));
        assert_eq!(time_counters(&s, exiled(&s, &RORY_WILLIAMS)), left);
    }
    s = advance_until(&s, |s| s.turn.active_player == P1);
    s = settle(&to_upkeep_trigger(&s));
    let rory = exiled(&s, &RORY_WILLIAMS);
    s = cast_from(&s, P0, rory, vec![], free()).unwrap();
    assert_eq!(s.stack.len(), 1, "cast from exile: nothing triggers");
    s = resolve_top(&s);
    let rory = bf(&s, P0, &RORY_WILLIAMS);
    assert!(s.has_keyword(rory, Keyword::Haste) && s.has_keyword(rory, Keyword::Lifelink));
    assert_eq!(tokens(&s, P0, "Clue").len(), 1);
}

/// Countered in response, he isn't exiled from the graveyard; the player
/// still investigates.
#[test]
fn rory_williams_countered_in_response() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[RORY_WILLIAMS])
            .hand(P1, &[CANCEL]),
        P0,
        "{W}{U}",
    )
    .mana(P1, ManaType::Blue, 3)
    .build();
    let s = cast(&s, P0, &RORY_WILLIAMS, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &RORY_WILLIAMS).is_some());
    assert!(s.exile.is_empty());
    assert_eq!(tokens(&s, P0, "Clue").len(), 1);
}

// ----- The Cyber-Controller, Missy ----------------------------------------------

/// The player's face-down permanents, each a Cyberman artifact creature.
fn cybermen(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    let ids: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == p && o.face_down)
        .map(|o| o.id)
        .collect();
    for id in &ids {
        let c = s.characteristics(*id).unwrap();
        assert_eq!(c.types, [CardType::Artifact, CardType::Creature]);
        assert_eq!(c.subtypes, ["Cyberman"]);
    }
    ids
}

#[test]
fn the_cyber_controller_converts_the_creatures_milled() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THE_CYBER_CONTROLLER])
        .library(
            P1,
            &[HILL_GIANT, LIGHTNING_BOLT, GRIZZLY_BEARS, SERRA_ANGEL],
        )
        .graveyard(P1, &[HILL_GIANT])
        .build();
    let s = cast_x(
        &s,
        P0,
        &THE_CYBER_CONTROLLER,
        vec![],
        3,
        Payment::from_pool(),
    );
    let s = settle(&s);
    let made = cybermen(&s, P0);
    assert_eq!(made.len(), 2, "the Giant and the Bears, not the Bolt");
    assert_eq!(s.player(P1).graveyard.len(), 2);
    // Other artifact creatures you control get +1/+1.
    assert!(made.iter().all(|id| pt(&s, *id) == (3, 3)));
    assert_eq!(pt(&s, bf(&s, P0, &THE_CYBER_CONTROLLER)), (3, 3));
}

#[test]
fn missy_returns_nonartifact_creatures_as_tapped_cybermen() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MISSY])
        .battlefield(P1, &[HILL_GIANT, ORNITHOPTER])
        .hand(P0, &[MURDER, MURDER, MURDER])
        .build();
    let kill = |s: &GameState, id: ObjectId| {
        let target = vec![Target::Object(id)];
        settle(&cast(s, P0, &MURDER, target, Payment::from_pool()))
    };
    let s = kill(&s, bf(&s, P1, &ORNITHOPTER));
    assert!(cybermen(&s, P0).is_empty(), "an artifact creature");
    let s = kill(&s, bf(&s, P1, &HILL_GIANT));
    let made = cybermen(&s, P0);
    assert_eq!(made.len(), 1);
    assert!(s.object(made[0]).unwrap().tapped);
    // A Cyberman is an artifact: it stays dead.
    let s = kill(&s, made[0]);
    assert!(cybermen(&s, P0).is_empty());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

#[test]
fn missy_makes_the_opponent_face_a_villainous_choice() {
    let s = Scenario::new()
        .battlefield(P0, &[MISSY, ORNITHOPTER, MYR_ENFORCER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let hurt = option(&s, P1, 0);
    assert_eq!(hurt.player(P1).life, 18, "1 from each artifact creature");
    assert!(hurt.player(P0).hand.is_empty());
    let drew = option(&s, P1, 1);
    assert_eq!(drew.player(P1).life, 20);
    assert_eq!(drew.player(P0).hand.len(), 1);
}

// ----- River Song ----------------------------------------------------------------

#[test]
fn river_song_draws_from_the_bottom() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[RIVER_SONG])
        .hand(P0, &[DIVINATION])
        .library(P0, &[ISLAND, SWAMP, FOREST, MOUNTAIN])
        .build();
    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Spoilers: an opponent's scry and search, not her controller's; the damage
/// counts the new counter.
#[test]
fn river_song_punishes_spoilers() {
    let look = CardDefinition::instant(OracleId::new("test-look"), "Look", "{0}")
        .spell(vec![], Effect::Scry(Amount::Fixed(1)));
    let s = plenty(Scenario::new().active_player(P1), P1)
        .battlefield(P0, &[RIVER_SONG])
        .card_in_hand(P0, look.clone())
        .card_in_hand(P1, look)
        .hand(P1, &[RAMPANT_GROWTH])
        .library(P1, &[FOREST, FOREST, FOREST])
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let river = bf(&s, P0, &RIVER_SONG);
    let card = s.find_in_hand_named(P1, "Look").unwrap();
    let s = settle(&cast_from(&s, P1, card, vec![], Payment::default()).unwrap());
    assert_eq!(pt(&s, river), (3, 3));
    assert_eq!(s.player(P1).life, 17);
    let s = resolve_top(&cast(&s, P1, &RAMPANT_GROWTH, vec![], Payment::from_pool()));
    let forest = s.player(P1).library[0];
    let s = settle(&choose(&s, P1, vec![forest]));
    assert_eq!(pt(&s, river), (4, 4));
    assert_eq!(s.player(P1).life, 13);
    let s = act(&s, GameAction::pass(P1));
    let card = s.find_in_hand_named(P0, "Look").unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(pt(&s, river), (4, 4), "her controller's own");
}

// ----- Me, the Immortal ------------------------------------------------------------

/// Me, the Immortal: each combat a counter of your choice; she keeps them
/// dying and being cast from the graveyard by discarding two cards too.
#[test]
fn me_the_immortal_keeps_her_counters() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ME_THE_IMMORTAL])
        .hand(P0, &[MURDER, FOREST, ISLAND, SWAMP])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = resolve_top(&s);
    let flying = option(&s, P0, 3);
    assert!(flying.has_keyword(bf(&flying, P0, &ME_THE_IMMORTAL), Keyword::Menace));
    let s = option(&s, P0, 0);
    let me = bf(&s, P0, &ME_THE_IMMORTAL);
    assert_eq!(pt(&s, me), (4, 4));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = plenty(Scenario::new(), P0).add_to(&s);
    let target = vec![Target::Object(me)];
    let s = settle(&cast(&s, P0, &MURDER, target, Payment::from_pool()));
    let me = s.find_in_graveyard(P0, &ME_THE_IMMORTAL).unwrap();
    assert_eq!(s.power(me), Some(4), "as a card in the graveyard too");
    let discard = |ids: Vec<ObjectId>| Payment {
        additional: ids.into_iter().map(AdditionalCost::Discard).collect(),
        ..Payment::from_pool()
    };
    let hand = s.player(P0).hand.clone();
    assert!(cast_from(&s, P0, me, vec![], discard(vec![hand[0]])).is_err());
    let s = cast_from(&s, P0, me, vec![], discard(hand[..2].to_vec())).unwrap();
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = settle(&s);
    assert_eq!(pt(&s, bf(&s, P0, &ME_THE_IMMORTAL)), (4, 4));
}

/// Ruling: she and the creature she damaged die at the same time.
#[test]
fn madame_vastra_trades_with_her_meal() {
    let s = Scenario::new()
        .battlefield(P0, &[MADAME_VASTRA])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let vastra = bf(&s, P0, &MADAME_VASTRA);
    let s = attack_to_blocks(&s, &[vastra]);
    let s = block(&s, P1, bf(&s, P1, &HILL_GIANT), vastra);
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    assert!(s.find_on_battlefield(P0, &MADAME_VASTRA).is_none());
    let s = settle(&s);
    assert_eq!(tokens(&s, P0, "Clue").len(), 1);
    assert_eq!(tokens(&s, P0, "Food").len(), 1);
}

fn libraries(s: Scenario) -> Scenario {
    s.unknown_library(P0, 20).unknown_library(P1, 20)
}

/// The token with this oracle id.
fn made(id: &OracleId) -> CardDefinition {
    cards::token(id).unwrap()
}

fn stun() -> CounterKind {
    CounterKind::Named("stun".to_string())
}

/// How many counters of this kind the object has.
fn has_counters(s: &GameState, id: ObjectId, kind: CounterKind) -> u32 {
    s.object(id).unwrap().counter(&kind)
}

/// The player's permanents with this name (a token named after its subtypes
/// has "Token" after them, rule 111.4).
fn permanents_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| {
            let own = &s.characteristics(*id).unwrap().name;
            own.strip_suffix(" Token").unwrap_or(own) == name
        })
        .collect()
}

/// The objects the pending decision offers.
fn candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice:
                EffectChoice::ChooseObjects { candidates, .. }
                | EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a choice of objects, got {other:?}"),
    }
}

/// The player the pending decision asks.
fn chooser(s: &GameState) -> PlayerId {
    s.pending.as_ref().expect("a decision").player()
}

/// P0 attacks P1 with this card, from the declare attackers step.
fn attacking(s: &GameState, card: &OracleId) -> GameState {
    attack(s, P0, &[bf(s, P0, card)], P1)
}

fn step_of(s: &GameState, turn: u32, step: Step) -> GameState {
    advance_until(s, |s| s.turn.number == turn && s.turn.step == step)
}

#[test]
fn sycorax_commander() {
    let enters = |hand: &[OracleId]| {
        let s = libraries(plenty(Scenario::new(), P0))
            .hand(P0, &[SYCORAX_COMMANDER])
            .hand(P1, hand)
            .build();
        resolve_stack(&cast(
            &s,
            P0,
            &SYCORAX_COMMANDER,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = enters(&[FOREST, BEAR_CUB, HILL_GIANT]);
    let sycorax = bf(&s, P0, &SYCORAX_COMMANDER);
    assert!(s.has_keyword(sycorax, Keyword::FirstStrike) && s.has_keyword(sycorax, Keyword::Haste));
    assert_eq!(chooser(&s), P1);
    let discarded = option(&s, P1, 0);
    assert_eq!(discarded.player(P1).graveyard.len(), 3);
    assert_eq!(discarded.player(P1).hand.len(), 2);
    assert_eq!(discarded.player(P1).life, 20);
    let hurt = option(&s, P1, 1);
    assert_eq!(hurt.player(P1).life, 17);
    assert_eq!(hurt.player(P1).hand.len(), 3);
    // With no cards in hand either option is still offered, and neither
    // does anything.
    let s = enters(&[]);
    let library = s.player(P1).library.len();
    let s = option(&s, P1, 0);
    assert_eq!(
        s.player(P1).library.len(),
        library,
        "minus one draws nothing"
    );
    assert!(s.pending.is_none());
}

#[test]
fn the_beast_deathless_prince() {
    let s = libraries(plenty(Scenario::new(), P0))
        .hand(P0, &[THE_BEAST_DEATHLESS_PRINCE])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast(
        &s,
        P0,
        &THE_BEAST_DEATHLESS_PRINCE,
        vec![],
        Payment::from_pool(),
    );
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_top(&s);
    // The cast trigger resolves first.
    assert_eq!(s.stack.len(), 1);
    let o = s.object(giant).unwrap();
    assert!(o.controller == P0 && !o.tapped);
    assert!(s.has_keyword(giant, Keyword::Menace) && s.has_keyword(giant, Keyword::Haste));
    let s = resolve_top(&s);
    let beast = bf(&s, P0, &THE_BEAST_DEATHLESS_PRINCE);
    assert!(s.object(beast).unwrap().tapped);
    assert_eq!(has_counters(&s, beast, stun()), 6);
    // The Giant hits its owner.
    let hand = s.player(P0).hand.len();
    let s = resolve_stack(&hit_unblocked(&s, giant));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!(
        has_counters(&s, beast, stun()),
        5,
        "untapped: a counter instead"
    );
    assert!(s.object(beast).unwrap().tapped);
    let s = step_of(&s, 2, Step::Upkeep);
    assert_eq!(s.object(giant).unwrap().controller, P1);
}

#[test]
fn the_beast_deathless_prince_ignores_damage_to_another_player() {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[THE_BEAST_DEATHLESS_PRINCE, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let s = attacking(&s, &BEAR_CUB);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.player(P0).hand.is_empty());
}

/// "Its owner" may be The Beast's controller: a creature they own, controlled
/// by the opponent.
#[test]
fn the_beast_deathless_prince_sees_damage_to_you_from_your_own_creature() {
    let s = libraries(plenty(Scenario::new(), P1))
        .active_player(P1)
        .battlefield_tapped(P0, &[THE_BEAST_DEATHLESS_PRINCE, BEAR_CUB])
        .hand(P1, &[ACT_OF_TREASON])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = play(&s, P1, &ACT_OF_TREASON, vec![Target::Object(cub)]);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[cub], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(
        !s.object(bf(&s, P0, &THE_BEAST_DEATHLESS_PRINCE))
            .unwrap()
            .tapped
    );
}

#[test]
fn the_curse_of_fenric() {
    let s = libraries(plenty(Scenario::new(), P0))
        .hand(P0, &[THE_CURSE_OF_FENRIC])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, DARKSTEEL_MYR])
        .build();
    let (cub, giant, angel, myr) = (
        bf(&s, P0, &BEAR_CUB),
        bf(&s, P1, &HILL_GIANT),
        bf(&s, P1, &SERRA_ANGEL),
        bf(&s, P1, &DARKSTEEL_MYR),
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_CURSE_OF_FENRIC,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let targets = |ids: &[ObjectId]| GameAction::ChooseTargets {
        player: P0,
        targets: ids.iter().map(|id| Target::Object(*id)).collect(),
    };
    // One for each player at most.
    assert!(apply(&s, targets(&[giant, angel]), &ApplyFlags::NONE).is_err());
    // None at all is fine, and an indestructible creature isn't destroyed.
    let none = resolve_top(&act(&s, targets(&[])));
    assert!(permanents_named(&none, P1, "Mutant").is_empty());
    let kept = resolve_top(&act(&s, targets(&[myr])));
    assert!(permanents_named(&kept, P1, "Mutant").is_empty());
    let s = resolve_top(&act(&s, targets(&[cub, giant])));
    let mine = permanents_named(&s, P0, "Mutant");
    let theirs = permanents_named(&s, P1, "Mutant");
    assert_eq!((mine.len(), theirs.len()), (1, 1));
    assert_eq!(pt(&s, mine[0]), (3, 3));
    assert!(s.has_keyword(mine[0], Keyword::Deathtouch));

    // Chapter II: not a token.
    let s = advance_until(&s, |s| s.turn.number == 3 && s.pending.is_some());
    assert!(apply(&s, targets(&[mine[0]]), &ApplyFlags::NONE).is_err());
    let on_myr = resolve_top(&act(&s, targets(&[myr])));
    let c = on_myr.characteristics(myr).unwrap();
    assert_eq!(c.types, vec![CardType::Creature], "no longer an artifact");
    let s = resolve_top(&act(&s, targets(&[angel])));
    let c = s.characteristics(angel).unwrap();
    assert_eq!(c.name, "Fenric");
    assert_eq!(c.subtypes, vec!["Horror".to_string()]);
    assert!(c.supertypes.contains(&Supertype::Legendary));
    assert_eq!(pt(&s, angel), (6, 6));
    assert!(!s.has_keyword(angel, Keyword::Flying));

    // Chapter III, two turns later: no duration, so it's still Fenric.
    let s = advance_until(&s, |s| s.turn.number == 5 && s.pending.is_some());
    assert_eq!(s.characteristics(angel).unwrap().name, "Fenric");
    assert!(apply(&s, targets(&[mine[0], theirs[0]]), &ApplyFlags::NONE).is_err());
    let s = resolve_stack(&act(&s, targets(&[mine[0], angel])));
    assert!(
        s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(),
        "deathtouch"
    );
    assert!(permanents_named(&s, P0, "Mutant").is_empty());
}

#[test]
fn the_dalek_emperor() {
    let s = libraries(plenty(Scenario::new(), P0))
        .hand(P0, &[THE_DALEK_EMPEROR])
        .battlefield(P0, &[SWAMP, SWAMP])
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
        .build();
    let s = play(&s, P0, &THE_DALEK_EMPEROR, vec![]);
    let emperor = bf(&s, P0, &THE_DALEK_EMPEROR);
    assert!(!s.has_keyword(emperor, Keyword::Haste), "other Daleks");
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(chooser(&s), P1);
    // That player picks the creature.
    let sacrifice = option(&s, P1, 0);
    assert_eq!(chooser(&sacrifice), P1);
    let cub = bf(&sacrifice, P1, &BEAR_CUB);
    let sacrifice = choose(&sacrifice, P1, vec![cub]);
    assert!(sacrifice.find_in_graveyard(P1, &BEAR_CUB).is_some());
    let s = option(&s, P1, 1);
    let dalek = permanents_named(&s, P0, "Dalek")[0];
    assert_eq!(pt(&s, dalek), (3, 3));
    let c = s.characteristics(dalek).unwrap();
    assert!(c.types.contains(&CardType::Artifact) && c.colors == vec![Color::Black]);
    assert!(s.has_keyword(dalek, Keyword::Menace) && s.has_keyword(dalek, Keyword::Haste));
    // The opponent's combat: nothing.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::BeginningOfCombat
    });
    assert!(s.stack.is_empty());
}

#[test]
fn the_dalek_emperor_costs_one_less_for_each_dalek() {
    let dalek = made(&token_ids::DALEK);
    let with = |daleks: usize| {
        let mut s = Scenario::new()
            .hand(P0, &[THE_DALEK_EMPEROR])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 4)
            .permanent(P1, dalek.clone());
        for _ in 0..daleks {
            s = s.permanent(P0, dalek.clone());
        }
        try_cast(
            &s.build(),
            P0,
            &THE_DALEK_EMPEROR,
            vec![],
            Payment::from_pool(),
        )
    };
    assert!(with(1).is_err());
    with(2).unwrap();
}

#[test]
fn the_day_of_the_doctor() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THE_DAY_OF_THE_DOCTOR])
        .library(P0, &[BEAR_CUB, FOREST, KARAKAS, HILL_GIANT])
        .unknown_library(P1, 20)
        .build();
    let s = play(&s, P0, &THE_DAY_OF_THE_DOCTOR, vec![]);
    let s = resolve_top(&s);
    // A legendary land counts, and may be played.
    let karakas = exiled(&s, &KARAKAS);
    assert_eq!(s.exile.len(), 1);
    assert_eq!(s.player(P0).library.len(), 3);
    let first = s.player(P0).library[0];
    assert_eq!(s.object(first).unwrap().card.name, "Hill Giant");
    let played = act(&s, GameAction::play_land(P0, karakas).build());
    assert!(played.find_on_battlefield(P0, &KARAKAS).is_some());
}

#[test]
fn the_day_of_the_doctor_permission_ends_with_the_saga() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THE_DAY_OF_THE_DOCTOR, NATURALIZE])
        .library(P0, &[ISAMARU_HOUND_OF_KONDA, HILL_GIANT])
        .build();
    let s = resolve_top(&play(&s, P0, &THE_DAY_OF_THE_DOCTOR, vec![]));
    let dog = exiled(&s, &ISAMARU_HOUND_OF_KONDA);
    // Not free.
    assert!(cast_from(&s, P0, dog, vec![], free()).is_err());
    assert!(cast_from(&s, P0, dog, vec![], Payment::from_pool()).is_ok());
    let saga = bf(&s, P0, &THE_DAY_OF_THE_DOCTOR);
    let s = play(&s, P0, &NATURALIZE, vec![Target::Object(saga)]);
    assert!(cast_from(&s, P0, dog, vec![], Payment::from_pool()).is_err());
}

/// Chapter IV: Doctors of any controller are chosen, up to three; exiling is
/// all or nothing, and may be done with none chosen.
#[test]
fn the_day_of_the_doctor_chapter_four() {
    let s = Scenario::new()
        .turn(2)
        .unknown_library(P0, 5)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[THE_DAY_OF_THE_DOCTOR, THE_NINTH_DOCTOR, BEAR_CUB])
        .counters(P0, &THE_DAY_OF_THE_DOCTOR, CounterKind::lore(), 2)
        .battlefield(P1, &[THE_EIGHTH_DOCTOR, HILL_GIANT])
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_stack(&s);
    let (ninth, eighth) = (
        bf(&s, P0, &THE_NINTH_DOCTOR),
        bf(&s, P1, &THE_EIGHTH_DOCTOR),
    );
    let mut offered = candidates(&s);
    offered.sort();
    let mut doctors = vec![ninth, eighth];
    doctors.sort();
    assert_eq!(offered, doctors);
    let chosen = choose(&s, P0, vec![eighth]);
    let kept = resolve_stack(&option(&chosen, P0, 0));
    assert_eq!(kept.player(P0).life, 20);
    assert!(kept.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let gone = resolve_stack(&option(&chosen, P0, 1));
    assert_eq!(gone.player(P0).life, 7);
    assert!(gone.object(eighth).unwrap().is_on_battlefield());
    assert_eq!(gone.exile.len(), 3);
    let none = option(&choose(&s, P0, vec![]), P0, 1);
    assert_eq!(none.exile.len(), 4);
    assert_eq!(none.player(P0).life, 7);
}

fn eleventh_hit(hand: &[OracleId]) -> GameState {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[THE_ELEVENTH_DOCTOR])
        .hand(P0, hand)
        .step(Step::DeclareAttackers)
        .build();
    let s = attacking(&s, &THE_ELEVENTH_DOCTOR);
    resolve_top(&advance_until(&s, |s| !s.stack.is_empty()))
}

#[test]
fn the_eleventh_doctor() {
    let s = eleventh_hit(&[HILL_GIANT, BEAR_CUB]);
    let declined = choose(&s, P0, vec![]);
    assert!(declined.exile.is_empty());
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    let cub = exiled(&s, &BEAR_CUB);
    assert_eq!(has_counters(&s, cub, CounterKind::time()), 2);
    // Two of its owner's upkeeps later, it's cast for free, with haste.
    let s = advance_until(&s, |s| s.turn.number == 5 && s.turn.step == Step::Upkeep);
    assert_eq!(has_counters(&s, cub, CounterKind::time()), 1);
    let s = resolve_stack(&s);
    let s = cast_from(&s, P0, cub, vec![], free()).unwrap();
    let s = resolve_top(&s);
    assert!(s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Haste));
}

/// A card with suspend keeps it; a card with mana value 0 gets no counters,
/// so it's never cast.
#[test]
fn the_eleventh_doctor_other_cards() {
    let s = eleventh_hit(&[ANCESTRAL_VISION]);
    let card = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![card]);
    let vision = exiled(&s, &ANCESTRAL_VISION);
    assert_eq!(has_counters(&s, vision, CounterKind::time()), 0);
    let s = step_of(&s, 3, Step::Draw);
    assert_eq!(exiled(&s, &ANCESTRAL_VISION), vision);
}

#[test]
fn the_eleventh_doctor_unblockable() {
    let s = libraries(plenty(Scenario::new(), P0))
        .battlefield(P0, &[THE_ELEVENTH_DOCTOR, HILL_GIANT, SERRA_ANGEL])
        .hand(P0, &[GIANT_GROWTH])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let (giant, angel) = (bf(&s, P0, &HILL_GIANT), bf(&s, P0, &SERRA_ANGEL));
    let on = |id| {
        use_ability(
            &s,
            P0,
            &THE_ELEVENTH_DOCTOR,
            "can't be blocked",
            vec![Target::Object(id)],
        )
    };
    assert!(on(angel).is_err());
    let s = resolve_top(&on(giant).unwrap());
    // Its power may grow afterwards.
    let s = play(&s, P0, &GIANT_GROWTH, vec![Target::Object(giant)]);
    let s = attack(&to_declare_attackers(&s), P0, &[giant], P1);
    let s = to_declare_blockers(&s);
    let cub = bf(&s, P1, &BEAR_CUB);
    assert!(try_declare_blocks(&s, P1, &[(cub, giant)]).is_err());
}

#[test]
fn the_fifth_doctor() {
    let s = libraries(plenty(Scenario::new(), P0))
        .battlefield(P0, &[HILL_GIANT])
        .battlefield_tapped(P0, &[THE_FIFTH_DOCTOR, SERRA_ANGEL])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BEAR_CUB])
        .build();
    let s = play(&s, P0, &BEAR_CUB, vec![]);
    let s = attack(
        &to_declare_attackers(&s),
        P0,
        &[bf(&s, P0, &HILL_GIANT)],
        P1,
    );
    let s = through_end_step(&s);
    let state = |card: &OracleId, p| {
        let id = bf(&s, p, card);
        (
            has_counters(&s, id, CounterKind::PlusOnePlusOne),
            s.object(id).unwrap().tapped,
        )
    };
    assert_eq!(state(&THE_FIFTH_DOCTOR, P0), (1, false));
    assert_eq!(state(&SERRA_ANGEL, P0), (1, false));
    assert_eq!(state(&HILL_GIANT, P0), (0, true), "attacked");
    assert_eq!(state(&BEAR_CUB, P0), (0, false), "entered");
    assert_eq!(state(&GRIZZLY_BEARS, P1), (0, true));
}

#[test]
fn the_fugitive_doctor() {
    let s = libraries(plenty(Scenario::new(), P0))
        .hand(P0, &[THE_FUGITIVE_DOCTOR])
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &THE_FUGITIVE_DOCTOR,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(permanents_named(&s, P0, "Clue").len(), 1);

    let attacks = |graveyard: &[OracleId]| {
        let s = libraries(Scenario::new())
            .battlefield(
                P0,
                &[THE_FUGITIVE_DOCTOR, MOUNTAIN, MOUNTAIN, FOREST, FOREST],
            )
            .permanent(P0, made(&token_ids::CLUE))
            .graveyard(P0, graveyard)
            .graveyard(P1, &[DIVINATION])
            .step(Step::DeclareAttackers)
            .build();
        resolve_top(&attacking(&s, &THE_FUGITIVE_DOCTOR))
    };
    let s = attacks(&[LIGHTNING_BOLT, BEAR_CUB]);
    let clue = permanents_named(&s, P0, "Clue")[0];
    let declined = choose(&s, P0, vec![]);
    assert!(declined.pending.is_none() && declined.stack.is_empty());
    let s = choose(&s, P0, vec![clue]);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let other = s.find_in_graveyard(P1, &DIVINATION).unwrap();
    for wrong in [cub, other] {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(wrong)],
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bolt)]));
    let lands: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().types == vec![CardType::Land])
        .collect();
    let flashback = |lands: &[ObjectId]| Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::tap(lands)
    };
    let at_p1 = || vec![Target::Player(P1)];
    assert!(cast_from(&s, P0, bolt, at_p1(), flashback(&lands[..3])).is_err());
    let cast = cast_from(&s, P0, bolt, at_p1(), flashback(&lands)).unwrap();
    let cast = resolve_top(&cast);
    assert_eq!(cast.player(P1).life, 17);
    exiled(&cast, &LIGHTNING_BOLT);
    // Until end of turn.
    let s = step_of(&s, 2, Step::Upkeep);
    let s = act(&s, GameAction::pass(P1));
    assert!(cast_from(&s, P0, bolt, at_p1(), flashback(&lands)).is_err());
}

#[test]
fn the_master_formed_anew() {
    let s = libraries(plenty(Scenario::new(), P0))
        .hand(P0, &[THE_MASTER_FORMED_ANEW])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_MASTER_FORMED_ANEW,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(candidates(&s), vec![angel]);
    // Declined: nothing to copy, so it's itself.
    let plain = resolve_top(&choose(&s, P0, vec![]));
    assert_eq!(pt(&plain, bf(&plain, P0, &THE_MASTER_FORMED_ANEW)), (0, 1));
    let s = choose(&s, P0, vec![angel]);
    let card = exiled(&s, &SERRA_ANGEL);
    let takeover = CounterKind::Named("takeover".to_string());
    assert_eq!(has_counters(&s, card, takeover), 1);
    let s = resolve_top(&s);
    assert!(matches!(&s.pending,
        Some(Decision::EnterAsCopy { candidates, .. }) if *candidates == vec![card]));
    let s = choose(&s, P0, vec![card]);
    let angel = permanents_named(&s, P0, "Serra Angel")[0];
    assert_eq!(pt(&s, angel), (4, 4));
    assert!(s.exile.contains(&card), "the card stays there");
}

/// Any card with a takeover counter will do, whoever owns it; one without
/// won't.
#[test]
fn the_master_formed_anew_copies_any_takeover_card() {
    let mut s = plenty(Scenario::new(), P0)
        .hand(P0, &[THE_MASTER_FORMED_ANEW])
        .exile(P1, &[HILL_GIANT])
        .exile(P0, &[SERRA_ANGEL])
        .build();
    let giant = exiled(&s, &HILL_GIANT);
    s.object_mut(giant)
        .unwrap()
        .counters
        .insert(CounterKind::Named("takeover".to_string()), 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_MASTER_FORMED_ANEW,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    let angel = exiled(&s, &SERRA_ANGEL);
    let pick = |id| GameAction::ChooseObjects {
        player: P0,
        objects: vec![id],
    };
    assert!(apply(&s, pick(angel), &ApplyFlags::NONE).is_err());
    let s = act(&s, pick(giant));
    assert_eq!(permanents_named(&s, P0, "Hill Giant").len(), 1);
}

#[test]
fn the_master_gallifreys_end() {
    let dies = |victim: &OracleId| {
        let s = libraries(plenty(Scenario::new(), P0))
            .battlefield(P0, &[THE_MASTER_GALLIFREYS_END, STEEL_OVERSEER, BEAR_CUB])
            .permanent(P0, made(&token_ids::DALEK))
            .hand(P0, &[LIGHTNING_BOLT])
            .build();
        let id = bf(&s, P0, victim);
        play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(id)])
    };
    assert!(dies(&BEAR_CUB).stack.is_empty(), "not an artifact");
    assert!(dies(&token_ids::DALEK).stack.is_empty(), "a token");
    let s = resolve_top(&dies(&STEEL_OVERSEER));
    let declined = option(&s, P0, 0);
    assert!(declined.pending.is_none());
    assert!(declined.find_in_graveyard(P0, &STEEL_OVERSEER).is_some());
    let s = option(&s, P0, 1);
    exiled(&s, &STEEL_OVERSEER);
    assert_eq!(chooser(&s), P1);
    assert_eq!(option(&s, P1, 0).player(P1).life, 16);
    let s = option(&s, P1, 1);
    let copy = permanents_named(&s, P0, "Steel Overseer")[0];
    assert!(s.object(copy).unwrap().card.is_token);
    assert_eq!(s.player(P1).life, 20);
}

/// "If you do": the card has left the graveyard by then.
#[test]
fn the_master_gallifreys_end_needs_the_card() {
    let s = libraries(plenty(Scenario::new(), P0))
        .battlefield(
            P0,
            &[
                THE_MASTER_GALLIFREYS_END,
                STEEL_OVERSEER,
                RELIC_OF_PROGENITUS,
            ],
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let overseer = bf(&s, P0, &STEEL_OVERSEER);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(overseer)]);
    let s = use_ability(&s, P0, &RELIC_OF_PROGENITUS, "Exile all graveyards", vec![]).unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(s.pending.is_none(), "no choice faced: {:?}", s.pending);
}

#[test]
fn the_master_mesmerist() {
    let s = libraries(plenty(Scenario::new(), P0))
        .battlefield(P0, &[THE_MASTER_MESMERIST])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, BEAR_CUB])
        .build();
    let (giant, angel) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &SERRA_ANGEL));
    let on = |id| {
        use_ability(
            &s,
            P0,
            &THE_MASTER_MESMERIST,
            "gains skulk",
            vec![Target::Object(id)],
        )
    };
    let master = bf(&s, P0, &THE_MASTER_MESMERIST);
    assert!(on(angel).is_err());
    assert!(on(master).is_err());
    let s = resolve_top(&on(giant).unwrap());
    assert_eq!(s.goaders(giant), vec![P0]);
    let skulk = ObjectFilter::creature().with_keyword_ability(KeywordAbility::Skulk, true);
    assert_eq!(s.objects_matching(&skulk, P0, None), vec![giant]);
    // Until end of turn; still goaded in its controller's combat (701.15b).
    let s = to_declare_attackers(&step_of(&s, 2, Step::Upkeep));
    assert!(s.objects_matching(&skulk, P0, None).is_empty());
    let none = GameAction::declare_attackers(P1, vec![]).build();
    assert!(apply(&s, none, &ApplyFlags::NONE).is_err());
    attack(&s, P1, &[giant], P0);
}

#[test]
fn the_master_mesmerist_skulk_damage() {
    let skulker = || {
        CardDefinition::creature(
            OracleId::new("test-skulker"),
            "Test Skulker",
            "{1}",
            &["Rogue"],
            1,
            1,
        )
        .with_ability(Ability::skulk())
    };
    let s = libraries(Scenario::new())
        .battlefield(P0, &[THE_MASTER_MESMERIST, BEAR_CUB])
        .permanent(P0, skulker())
        .step(Step::DeclareAttackers)
        .build();
    let (cub, rogue) = (
        bf(&s, P0, &BEAR_CUB),
        permanents_named(&s, P0, "Test Skulker")[0],
    );
    let s = attack(&s, P0, &[cub, rogue], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).hand.len(), 1);
    let master = bf(&s, P0, &THE_MASTER_MESMERIST);
    assert_eq!(pt(&s, master), (4, 4));
}

#[test]
fn the_rani() {
    let s = libraries(plenty(Scenario::new(), P0))
        .hand(P0, &[THE_RANI])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = play(&s, P0, &THE_RANI, vec![]);
    let rani = bf(&s, P0, &THE_RANI);
    let giant = bf(&s, P1, &HILL_GIANT);
    let itself = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(rani)],
    };
    assert!(apply(&s, itself, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let mark = permanents_named(&s, P0, "Mark of the Rani")[0];
    let c = s.characteristics(mark).unwrap();
    assert_eq!(c.colors, vec![Color::Red]);
    assert_eq!(c.types, vec![CardType::Enchantment]);
    assert_eq!(c.subtypes, vec!["Aura".to_string()]);
    assert_eq!(s.object(mark).unwrap().attached_to, Some(giant));
    assert_eq!(pt(&s, giant), (5, 5));
    assert_eq!(s.goaders(giant), vec![P0]);
}

#[test]
fn the_rani_goaded_damage() {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[THE_RANI, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let (rani, cub) = (bf(&s, P0, &THE_RANI), bf(&s, P0, &BEAR_CUB));
    let s = attack(&s, P0, &[rani, cub], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(s.goaders(cub), vec![P0]);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20 - 3 - 4);
    assert_eq!(permanents_named(&s, P0, "Clue").len(), 1);
}

#[test]
fn the_second_doctor() {
    let start = || {
        libraries(plenty(Scenario::new(), P0))
            .battlefield(P0, &[THE_SECOND_DOCTOR, NARSET_PARTER_OF_VEILS])
            .battlefield(P1, &[HILL_GIANT, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .hand(P1, &[BALL_LIGHTNING])
            .unknown_hand(P0, 9)
            .build()
    };
    let s = through_end_step(&start());
    assert_eq!(chooser(&s), P0);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 10);
    assert_eq!(chooser(&s), P1);
    let (drew, declined) = (option(&s, P1, 1), option(&s, P1, 0));
    assert_eq!(drew.player(P1).hand.len(), 2);
    assert_eq!(declined.player(P1).hand.len(), 1);
    let at_attack = |s: &GameState| {
        let s = step_of(s, 2, Step::PrecombatMain);
        // No maximum hand size.
        assert_eq!(s.player(P0).hand.len(), 10);
        // A creature that arrives later.
        let lands = s.find_all_on_battlefield(P1, &MOUNTAIN);
        let s = cast(&s, P1, &BALL_LIGHTNING, vec![], Payment::tap(&lands));
        to_declare_attackers(&resolve_top(&s))
    };
    let attacks = |s: &GameState, target| {
        let attacker = bf(s, P1, &HILL_GIANT);
        apply(
            s,
            GameAction::declare_attackers(P1, vec![AttackDeclaration { attacker, target }]).build(),
            &ApplyFlags::NONE,
        )
    };
    let s = at_attack(&declined);
    assert!(attacks(&s, AttackTarget::Player(P0)).is_ok());
    let s = at_attack(&drew);
    let narset = bf(&s, P0, &NARSET_PARTER_OF_VEILS);
    assert!(attacks(&s, AttackTarget::Player(P0)).is_err());
    assert!(attacks(&s, AttackTarget::Planeswalker(narset)).is_err());
    let ball = bf(&s, P1, &BALL_LIGHTNING);
    assert!(try_declare_attack(&s, P1, &[ball], P0).is_err());
    // Only during that turn.
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::End);
    let s = resolve_stack(&s);
    let s = option(&option(&s, P0, 0), P1, 0);
    let s = at_attack_turn(&s, 4);
    assert!(attacks(&s, AttackTarget::Player(P0)).is_ok());
}

fn at_attack_turn(s: &GameState, turn: u32) -> GameState {
    to_declare_attackers(&step_of(s, turn, Step::PrecombatMain))
}

/// P0's Seventh Doctor attacks with this hand and these artifacts; the
/// ability is resolving.
fn seventh(hand: &[OracleId], artifacts: &[OracleId]) -> GameState {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[THE_SEVENTH_DOCTOR])
        .battlefield(P0, artifacts)
        .hand(P0, hand)
        .step(Step::DeclareAttackers)
        .build();
    resolve_top(&attacking(&s, &THE_SEVENTH_DOCTOR))
}

#[test]
fn the_seventh_doctor() {
    let clues = |s: &GameState| permanents_named(s, P0, "Clue").len();
    // Mana value 2, two artifacts: not greater.
    let s = seventh(&[BEAR_CUB, HILL_GIANT], &[SOL_RING, MEMNITE]);
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    assert_eq!(chooser(&s), P1);
    let right = option(&s, P1, 1);
    assert!(right.pending.is_none());
    assert_eq!(clues(&right), 1);
    let wrong = option(&s, P1, 0);
    assert_eq!(chooser(&wrong), P0);
    assert_eq!(clues(&option(&wrong, P0, 0)), 1);
    let cast = cast_from(&wrong, P0, cub, vec![], free()).unwrap();
    assert_eq!(clues(&cast), 0);
    assert!(
        resolve_top(&cast)
            .find_on_battlefield(P0, &BEAR_CUB)
            .is_some()
    );
}

#[test]
fn the_seventh_doctor_other_cards() {
    let clues = |s: &GameState| permanents_named(s, P0, "Clue").len();
    // A single card is chosen at once. Mana value 2, one artifact: greater.
    let s = seventh(&[BEAR_CUB], &[SOL_RING]);
    let s = if chooser(&s) == P0 {
        let cub = s.player(P0).hand[0];
        choose(&s, P0, vec![cub])
    } else {
        s
    };
    assert_eq!(clues(&option(&s, P1, 0)), 1);
    assert_eq!(chooser(&option(&s, P1, 1)), P0);
    // A land can't be cast (rule 305.9): investigate. The question is asked
    // still, as not asking would show the opponent it's a land.
    let s = seventh(&[FOREST], &[]);
    let s = if chooser(&s) == P0 {
        let forest = s.player(P0).hand[0];
        choose(&s, P0, vec![forest])
    } else {
        s
    };
    let s = option(&s, P1, 0);
    let forest = s.player(P0).hand[0];
    assert!(cast_from(&s, P0, forest, vec![], free()).is_err());
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(clues(&s), 1);
    // No card in hand: investigate.
    let s = seventh(&[], &[]);
    assert!(s.pending.is_none());
    assert_eq!(clues(&s), 1);
}

#[test]
fn the_sixth_doctor() {
    let s = libraries(plenty(Scenario::new(), P0))
        .battlefield(P0, &[THE_SIXTH_DOCTOR])
        .hand(P0, &[BEAR_CUB, ISAMARU_HOUND_OF_KONDA, SOL_RING])
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "not historic");
    let s = resolve_top(&s);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &ISAMARU_HOUND_OF_KONDA,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none(), "the copy isn't legendary");
    let dogs = permanents_named(&s, P0, "Isamaru, Hound of Konda");
    assert_eq!(dogs.len(), 2);
    let legendary = |id: &ObjectId| {
        let c = s.characteristics(*id).unwrap();
        c.supertypes.contains(&Supertype::Legendary)
    };
    assert_eq!(dogs.iter().filter(|id| legendary(id)).count(), 1);
    // Once each turn.
    let s = resolve_stack(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    assert_eq!(permanents_named(&s, P0, "Sol Ring").len(), 1);
}

#[test]
fn the_tenth_doctor() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_TENTH_DOCTOR, BEAR_CUB])
        .library(P0, &[FOREST, HILL_GIANT, FOREST, FOREST, FOREST, FOREST])
        .unknown_library(P1, 9)
        .step(Step::DeclareAttackers)
        .build();
    // Any attack of yours.
    let s = resolve_top(&attacking(&s, &BEAR_CUB));
    let giant = exiled(&s, &HILL_GIANT);
    let forest = exiled(&s, &FOREST);
    assert_eq!(has_counters(&s, giant, CounterKind::time()), 3);
    assert_eq!(
        has_counters(&s, forest, CounterKind::time()),
        0,
        "the land stays exiled"
    );
    let suspended = ObjectFilter::suspended();
    assert_eq!(s.objects_matching(&suspended, P0, None), vec![giant]);
}

#[test]
fn the_tenth_doctor_time_travels_three_times() {
    let s = libraries(plenty(Scenario::new(), P0))
        .battlefield(P0, &[THE_TENTH_DOCTOR])
        .counters(P0, &THE_TENTH_DOCTOR, CounterKind::time(), 1)
        .build();
    let doctor = bf(&s, P0, &THE_TENTH_DOCTOR);
    let mut s =
        resolve_top(&use_ability(&s, P0, &THE_TENTH_DOCTOR, "Time travel", vec![]).unwrap());
    for n in 1..=3 {
        assert_eq!(has_counters(&s, doctor, CounterKind::time()), n);
        s = choose(&s, P0, vec![doctor]);
    }
    assert!(s.pending.is_none());
    assert_eq!(has_counters(&s, doctor, CounterKind::time()), 4);
    // Only as a sorcery.
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = plenty_now(s);
    assert!(use_ability(&s, P0, &THE_TENTH_DOCTOR, "Time travel", vec![]).is_err());
}

fn plenty_now(mut s: GameState) -> GameState {
    s.player_mut(P0).mana_pool.add(ManaType::Colorless, 9);
    s
}

#[test]
fn the_third_doctor() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THE_THIRD_DOCTOR])
        .battlefield(P0, &[SOL_RING])
        .permanent(P0, made(&token_ids::DALEK))
        .permanent(P1, made(&token_ids::CLUE))
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &THE_THIRD_DOCTOR,
        vec![],
        Payment::from_pool(),
    ));
    let doctor = bf(&s, P0, &THE_THIRD_DOCTOR);
    assert!(s.has_keyword(doctor, Keyword::Trample));
    assert_eq!(pt(&s, doctor), (2, 2));
    for (i, name) in ["Clue", "Food", "Treasure"].iter().enumerate() {
        let s = option(&s, P0, i);
        assert_eq!(permanents_named(&s, P0, name).len(), 1);
        assert_eq!(pt(&s, doctor), (3, 3));
    }
}

#[test]
fn the_thirteenth_doctor() {
    let s = libraries(plenty(Scenario::new(), P0))
        .battlefield_tapped(P0, &[THE_THIRTEENTH_DOCTOR, HILL_GIANT, SERRA_ANGEL])
        .counters(P0, &HILL_GIANT, stun(), 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .graveyard(P0, &[THINK_TWICE])
        .build();
    let from_hand = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(from_hand.stack.len(), 1);
    let think = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = cast_from(&s, P0, think, vec![], flashback).unwrap();
    let doctor = bf(&s, P0, &THE_THIRTEENTH_DOCTOR);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(doctor)]));
    assert_eq!(pt(&s, doctor), (3, 3));
    let s = through_end_step(&s);
    let tapped = |card: &OracleId| s.object(bf(&s, P0, card)).unwrap().tapped;
    assert!(!tapped(&THE_THIRTEENTH_DOCTOR));
    assert!(tapped(&SERRA_ANGEL), "no counter on it");
    // Any kind of counter counts: here the stun counter is removed instead.
    assert!(tapped(&HILL_GIANT));
    assert_eq!(has_counters(&s, bf(&s, P0, &HILL_GIANT), stun()), 0);
}

fn time_on(s: &GameState, card: &OracleId) -> u32 {
    has_counters(s, bf(s, P0, card), CounterKind::time())
}

#[test]
fn the_war_doctor() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THE_WAR_DOCTOR, RELIC_OF_PROGENITUS])
        .permanent(P0, made(&token_ids::DALEK))
        .hand(
            P0,
            &[SWORDS_TO_PLOWSHARES, SWORDS_TO_PLOWSHARES, REALITY_RIPPLE],
        )
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P1, &[BEAR_CUB, FOREST, FOREST])
        .unknown_library(P0, 5)
        .build();
    let on = |s: &GameState, spell: &OracleId, target| {
        resolve_stack(&cast(
            s,
            P0,
            spell,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ))
    };
    let giant = bf(&s, P1, &HILL_GIANT);
    let dalek = permanents_named(&s, P0, "Dalek")[0];
    let s = on(&s, &SWORDS_TO_PLOWSHARES, giant);
    assert_eq!(time_on(&s, &THE_WAR_DOCTOR), 1);
    // A token isn't a card.
    let s = on(&s, &SWORDS_TO_PLOWSHARES, dalek);
    assert_eq!(time_on(&s, &THE_WAR_DOCTOR), 1);
    // Several at once are one counter; the Relic was exiled first, as a cost.
    let s = use_ability(&s, P0, &RELIC_OF_PROGENITUS, "Exile all graveyards", vec![]).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(time_on(&s, &THE_WAR_DOCTOR), 3);
}

#[test]
fn the_war_doctor_phasing() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THE_WAR_DOCTOR])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[REALITY_RIPPLE])
        .build();
    let ripple = |id| {
        let s = cast(
            &s,
            P0,
            &REALITY_RIPPLE,
            vec![Target::Object(id)],
            Payment::from_pool(),
        );
        resolve_stack(&s)
    };
    let other = ripple(bf(&s, P1, &HILL_GIANT));
    assert_eq!(time_on(&other, &THE_WAR_DOCTOR), 1);
    let doctor = bf(&s, P0, &THE_WAR_DOCTOR);
    let itself = ripple(doctor);
    assert_eq!(has_counters(&itself, doctor, CounterKind::time()), 0);
}

/// Phased out with the others, it's treated as though it doesn't exist
/// (702.26b): no counter.
#[test]
fn the_war_doctor_phasing_out_with_others() {
    let out = CardDefinition::instant(OracleId::new("test-phase"), "Test Phase", "{U}").spell(
        vec![],
        Effect::phase_out(Objects::Matching(ObjectFilter::creature())),
    );
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THE_WAR_DOCTOR])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, out)
        .build();
    let doctor = bf(&s, P0, &THE_WAR_DOCTOR);
    let spell = s.player(P0).hand[0];
    let s = cast_from(&s, P0, spell, vec![], Payment::from_pool()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(has_counters(&s, doctor, CounterKind::time()), 0);
}

#[test]
fn the_war_doctor_attacks() {
    let s = libraries(plenty(Scenario::new(), P0))
        .battlefield(P0, &[THE_WAR_DOCTOR])
        .counters(P0, &THE_WAR_DOCTOR, CounterKind::time(), 2)
        .battlefield(P1, &[BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = attacking(&s, &THE_WAR_DOCTOR);
    let face = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(face.player(P1).life, 18);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    exiled(&s, &BEAR_CUB);
    assert_eq!(time_on(&s, &THE_WAR_DOCTOR), 3, "and it was put into exile");
}

/// "If The War Doctor has left the battlefield by that time, use the number of
/// time counters it had on it the last time it was on the battlefield."
#[test]
fn the_war_doctor_gone_as_its_ability_resolves() {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[THE_WAR_DOCTOR, PLAINS])
        .counters(P0, &THE_WAR_DOCTOR, CounterKind::time(), 4)
        .hand(P0, &[SWORDS_TO_PLOWSHARES])
        .step(Step::DeclareAttackers)
        .build();
    let (doctor, plains) = (bf(&s, P0, &THE_WAR_DOCTOR), bf(&s, P0, &PLAINS));
    let s = attacking(&s, &THE_WAR_DOCTOR);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let swords = vec![Target::Object(doctor)];
    let s = cast(
        &s,
        P0,
        &SWORDS_TO_PLOWSHARES,
        swords,
        Payment::tap(&[plains]),
    );
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 16);
}

#[test]
fn vrestin_menoptra_leader() {
    let s = libraries(plenty(Scenario::new(), P0))
        .hand(P0, &[VRESTIN_MENOPTRA_LEADER])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let card = s.player(P0).hand[0];
    let action = GameAction::cast(P0, card)
        .x(2)
        .payment(Payment::from_pool());
    let s = resolve_stack(&act(&s, action.build()));
    let vrestin = bf(&s, P0, &VRESTIN_MENOPTRA_LEADER);
    assert_eq!(pt(&s, vrestin), (2, 2));
    let insects = permanents_named(&s, P0, "Alien Insect");
    assert_eq!(insects.len(), 2);
    assert_eq!(pt(&s, insects[0]), (1, 1));
    assert!(s.has_keyword(insects[0], Keyword::Flying));
    let mut colors = s.characteristics(insects[0]).unwrap().colors.clone();
    colors.sort();
    let mut expected = vec![Color::Green, Color::White];
    expected.sort();
    assert_eq!(colors, expected);
    let s = step_of(&s, 3, Step::PrecombatMain);
    let s = to_declare_attackers(&s);
    let cub = bf(&s, P0, &BEAR_CUB);
    let alone = attack(&s, P0, &[cub], P1);
    assert!(alone.stack.is_empty());
    let s = attack(&s, P0, &[cub, vrestin, insects[0]], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, vrestin), (3, 3));
    assert_eq!(pt(&s, insects[0]), (2, 2));
    assert_eq!(pt(&s, insects[1]), (1, 1));
    assert_eq!(pt(&s, cub), (2, 2));
}

#[test]
fn weeping_angel() {
    let s = libraries(plenty(Scenario::new(), P1))
        .active_player(P1)
        .battlefield(P0, &[WEEPING_ANGEL])
        .hand(P1, &[BEAR_CUB, SOL_RING])
        .build();
    let angel = bf(&s, P0, &WEEPING_ANGEL);
    let ring = cast(&s, P1, &SOL_RING, vec![], Payment::from_pool());
    assert_eq!(ring.stack.len(), 1);
    let s = resolve_top(&cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool()));
    let c = s.characteristics(angel).unwrap();
    assert_eq!(c.types, vec![CardType::Artifact]);
    assert!(c.subtypes.is_empty(), "neither an Alien nor an Angel");
    let s = step_of(&s, 2, Step::Upkeep);
    assert_eq!(pt(&s, angel), (2, 2));
}

#[test]
fn weeping_angel_combat() {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[WEEPING_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let (angel, giant) = (bf(&s, P0, &WEEPING_ANGEL), bf(&s, P1, &HILL_GIANT));
    let s = attack(&s, P0, &[angel], P1);
    let blocked = block(&to_declare_blockers(&s), P1, giant, angel);
    let library = blocked.player(P1).library.len();
    let after = advance_until(&blocked, |s| s.turn.step == Step::EndOfCombat);
    // First strike: the Giant was gone before it dealt damage.
    assert!(after.object(angel).unwrap().is_on_battlefield());
    assert_eq!(after.player(P1).library.len(), library + 1);
    assert!(find_in_library(&after, P1, &HILL_GIANT).is_some());
    assert!(after.player(P1).graveyard.is_empty());
    // Damage to a player is dealt.
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18);
}

/// Each creature it would deal combat damage to.
#[test]
fn weeping_angel_blocked_by_two() {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[WEEPING_ANGEL])
        .counters(P0, &WEEPING_ANGEL, CounterKind::PlusOnePlusOne, 3)
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let angel = bf(&s, P0, &WEEPING_ANGEL);
    let (giant, cub) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &BEAR_CUB));
    let s = to_declare_blockers(&attack(&s, P0, &[angel], P1));
    let s = try_declare_blocks(&s, P1, &[(giant, angel), (cub, angel)]).unwrap();
    let library = s.player(P1).library.len();
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).library.len(), library + 2);
    assert!(s.object(angel).unwrap().is_on_battlefield());
}

/// Removed from combat, what it blocked stays blocked.
#[test]
fn weeping_angel_stops_blocking() {
    let flash = CardDefinition::creature(
        OracleId::new("test-flash"),
        "Test Flash",
        "{1}",
        &["Cat"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flash]);
    let s = libraries(Scenario::new())
        .active_player(P1)
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .card_in_hand(P1, flash)
        .battlefield(P0, &[WEEPING_ANGEL])
        .step(Step::DeclareAttackers)
        .build();
    let (angel, giant, forest) = (
        bf(&s, P0, &WEEPING_ANGEL),
        bf(&s, P1, &HILL_GIANT),
        bf(&s, P1, &FOREST),
    );
    let s = attack(&s, P1, &[giant], P0);
    let s = block(&to_declare_blockers(&s), P0, angel, giant);
    let card = s.player(P1).hand[0];
    let s = cast_from(&s, P1, card, vec![], Payment::tap(&[forest])).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.object(giant).unwrap().is_on_battlefield());
}

#[test]
fn wreck_and_rebuild() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WRECK_AND_REBUILD])
        .graveyard(P0, &[KARAKAS])
        .library(
            P0,
            &[FOREST, BEAR_CUB, BEAR_CUB, BEAR_CUB, BEAR_CUB, HILL_GIANT],
        )
        .battlefield(P1, &[SOL_RING, HILL_GIANT])
        .build();
    let card = s.player(P0).hand[0];
    let mode = |s: &GameState, card, m, targets, payment| {
        let action = GameAction::cast(P0, card).mode(Some(m)).targets(targets);
        apply(s, action.payment(payment).build(), &ApplyFlags::NONE)
    };
    let giant = vec![Target::Object(bf(&s, P1, &HILL_GIANT))];
    let ring = vec![Target::Object(bf(&s, P1, &SOL_RING))];
    assert!(mode(&s, card, 0, giant, Payment::from_pool()).is_err());
    let s = resolve_top(&mode(&s, card, 0, ring, Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    let card = s.find_in_graveyard(P0, &WRECK_AND_REBUILD).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = resolve_top(&mode(&s, card, 1, vec![], flashback).unwrap());
    assert_eq!(s.player(P0).library.len(), 1);
    // Any land card there, milled or not.
    let (forest, karakas) = (
        s.find_in_graveyard(P0, &FOREST).unwrap(),
        s.find_in_graveyard(P0, &KARAKAS).unwrap(),
    );
    let mut offered = candidates(&s);
    offered.sort();
    let mut lands = vec![forest, karakas];
    lands.sort();
    assert_eq!(offered, lands);
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &FOREST).is_none());
    let s = choose(&s, P0, vec![karakas]);
    assert!(s.object(bf(&s, P0, &KARAKAS)).unwrap().tapped);
    exiled(&s, &WRECK_AND_REBUILD);
}

#[test]
fn the_first_doctor_finds_the_tardis() {
    let position = libraries(plenty(Scenario::new(), P0))
        .hand(P0, &[THE_FIRST_DOCTOR])
        .graveyard(P0, &[TARDIS])
        .build();
    let s = resolve_top(&play(&position, P0, &THE_FIRST_DOCTOR, vec![]));
    let s = option(&s, P0, 1);
    let tardis = s.find_in_graveyard(P0, &TARDIS).unwrap();
    let s = resolve_stack(&choose(&s, P0, vec![tardis]));
    assert!(s.find_in_hand(P0, &TARDIS).is_some());
}

#[test]
fn the_first_doctor_rewards_cascade() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THE_FIRST_DOCTOR])
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[BLOODBRAID_ELF, BEAR_CUB])
        .library(P0, &[FOREST])
        .build();
    let plain = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(plain.stack.len(), 1, "no cascade");
    let s = cast(&s, P0, &BLOODBRAID_ELF, vec![], Payment::from_pool());
    let ring = bf(&s, P1, &SOL_RING);
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = resolve_stack(&s);
    assert_eq!(has_counters(&s, ring, CounterKind::PlusOnePlusOne), 1);
}

/// Rule 601.2i: the first spell from elsewhere, not the first spell; each
/// copy of yours adds a counter, the opponent's doesn't.
#[test]
fn the_twelfth_doctor() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THE_TWELFTH_DOCTOR])
        .hand(P0, &[SHOCK])
        .graveyard(P0, &[FIREBOLT, FIREBOLT])
        .build();
    let doctor = bf(&s, P0, &THE_TWELFTH_DOCTOR);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "from your hand");
    let s = resolve_stack(&s);
    let flash_back = |s: &GameState| {
        let bolt = s.find_in_graveyard(P0, &FIREBOLT).unwrap();
        let payment = Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::from_pool()
        };
        cast_from(s, P0, bolt, vec![Target::Player(P1)], payment).unwrap()
    };
    let s = flash_back(&s);
    assert_eq!(s.stack.len(), 2, "demonstrate");
    let declined = resolve_stack(&option(&resolve_top(&s), P0, 0));
    assert_eq!(
        has_counters(&declined, doctor, CounterKind::PlusOnePlusOne),
        0
    );
    let mut done = option(&resolve_top(&s), P0, 1);
    for _ in 0..20 {
        done = match &done.pending {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => {
                let player = *player;
                choose_targets(
                    &done,
                    player,
                    vec![Target::Player(if player == P0 { P1 } else { P0 })],
                )
            }
            Some(other) => panic!("{other:?}"),
            None if done.stack.is_empty() => break,
            None => resolve_top(&done),
        };
    }
    assert_eq!(has_counters(&done, doctor, CounterKind::PlusOnePlusOne), 1);
    assert_eq!((done.player(P0).life, done.player(P1).life), (18, 14));
    // The second from elsewhere this turn has none.
    assert_eq!(flash_back(&done).stack.len(), 1);
}

/// Cast for its suspend cost while the ability resolves: Rift Bolt for {R}.
#[test]
fn the_face_of_boe() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_FACE_OF_BOE])
        .hand(P0, &[RIFT_BOLT, SHOCK, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let boe = bf(&s, P0, &THE_FACE_OF_BOE);
    let bolt = s.find_in_hand(P0, &RIFT_BOLT).unwrap();
    let i = ability_index(&s, boe, "suspend cost");
    let s = resolve_top(&activate(&s, P0, boe, i, vec![], Payment::default()).unwrap());
    let offered = mtg_engine::queries::pending_cast(&s).unwrap();
    assert_eq!(offered.castable, [bolt], "only a card with suspend");
    assert_eq!(offered.mana.as_deref(), Some("{R}"));
    let payment = Payment {
        alternative: Some(AlternativeCost::Offered),
        ..Payment::from_pool()
    };
    let cast = cast_from(&s, P0, bolt, vec![Target::Player(P1)], payment).unwrap();
    assert_eq!(resolve_stack(&cast).player(P1).life, 17);
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_hand(P0, &RIFT_BOLT).is_some());
}

/// Rule 603.12: a Food when his own permission is used, once each turn.
#[test]
fn the_fourth_doctor() {
    let foods = |s: &GameState| permanents_named(s, P0, "Food").len();
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THE_FOURTH_DOCTOR])
        .hand(P0, &[MEMNITE])
        .library(P0, &[SOL_RING, MEMNITE])
        .build();
    let top = |s: &GameState| s.player(P0).library[0];
    assert!(s.visible_to(top(&s), P0) && !s.visible_to(top(&s), P1));
    let from_hand = resolve_stack(&cast(&s, P0, &MEMNITE, vec![], Payment::default()));
    assert_eq!(foods(&from_hand), 0, "from hand");
    let s = cast_from(&s, P0, top(&s), vec![], Payment::from_pool()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(foods(&s), 1);
    assert!(
        cast_from(&s, P0, top(&s), vec![], Payment::default()).is_err(),
        "once each turn"
    );
    // Not historic.
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THE_FOURTH_DOCTOR])
        .library(P0, &[BEAR_CUB])
        .build();
    assert!(cast_from(&s, P0, top(&s), vec![], Payment::from_pool()).is_err());
    // Rule 601.3: beside Future Sight, by whichever its player names.
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THE_FOURTH_DOCTOR, FUTURE_SIGHT])
        .library(P0, &[SOL_RING, MEMNITE])
        .build();
    let by = |s: &GameState, source: &OracleId| {
        let cast = GameAction::cast(P0, top(s))
            .payment(Payment::from_pool())
            .permission(bf(s, P0, source))
            .build();
        apply(s, cast, &ApplyFlags::NONE).map(|s| resolve_stack(&s))
    };
    let s = by(&s, &FUTURE_SIGHT).unwrap();
    assert_eq!(foods(&s), 0);
    let s = by(&s, &THE_FOURTH_DOCTOR).unwrap();
    assert_eq!(foods(&s), 1);
}

/// The Master, Multiplied: myriad; creature tokens you control are out of
/// the legend rule, and your triggered abilities can't have you sacrifice
/// them.
#[test]
fn the_master_multiplied() {
    let s = libraries(plenty(Scenario::new().turn(2), P0))
        .battlefield(P0, &[THE_MASTER_MULTIPLIED, KIKI_JIKI_MIRROR_BREAKER])
        .hand(P0, &[CACKLING_COUNTERPART])
        .build();
    let master = bf(&s, P0, &THE_MASTER_MULTIPLIED);
    // A legendary token stays beside the legendary creature it copies.
    let s = resolve_stack(&cast(
        &s,
        P0,
        &CACKLING_COUNTERPART,
        vec![Target::Object(master)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert_eq!(permanents_named(&s, P0, "The Master, Multiplied").len(), 2);
    let s = attack(&to_declare_attackers(&s), P0, &[master], P1);
    assert_eq!(s.stack.len(), 1, "myriad");
    // Kiki-Jiki's "sacrifice it at the beginning of the next end step" is
    // your triggered ability.
    let left = |with_master: bool| {
        let mut mine = vec![KIKI_JIKI_MIRROR_BREAKER, HILL_GIANT];
        mine.extend(with_master.then_some(THE_MASTER_MULTIPLIED));
        let s = libraries(Scenario::new().turn(2))
            .battlefield(P0, &mine)
            .build();
        let kiki = bf(&s, P0, &KIKI_JIKI_MIRROR_BREAKER);
        let i = ability_index(&s, kiki, "copy");
        let giant = Target::Object(bf(&s, P0, &HILL_GIANT));
        let s = activate(&s, P0, kiki, i, vec![giant], Payment::default()).unwrap();
        let s = resolve_stack(&s);
        assert_eq!(permanents_named(&s, P0, "Hill Giant").len(), 2);
        let s = resolve_stack(&step_of(&s, 2, Step::End));
        let s = advance_until(&s, |s| s.turn.number == 3);
        permanents_named(&s, P0, "Hill Giant").len()
    };
    assert_eq!((left(false), left(true)), (1, 2));
}

/// Truth or Consequences: secret votes; a card for each truth vote, 3 damage
/// to the opponent for each consequences vote.
#[test]
fn truth_or_consequences() {
    let s = libraries(plenty(Scenario::new(), P0))
        .hand(P0, &[TRUTH_OR_CONSEQUENCES])
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &TRUTH_OR_CONSEQUENCES,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(queries::choice_labels(&s), ["truth", "consequences"]);
    let result = |mine: usize, theirs: usize| {
        let s = option(&option(&s, P0, mine), P1, theirs);
        assert!(s.pending.is_none() && s.stack.is_empty());
        (s.player(P0).hand.len(), s.player(P1).life)
    };
    assert_eq!(result(0, 0), (2, 20));
    assert_eq!(result(0, 1), (1, 17));
    assert_eq!(result(1, 0), (1, 17));
    assert_eq!(result(1, 1), (0, 14));
}

/// The Valeyard: you may vote an additional time, and an opponent faces a
/// villainous choice twice, choosing each time.
#[test]
fn the_valeyard() {
    let game = |hand: &[OracleId]| {
        libraries(plenty(Scenario::new(), P0))
            .battlefield(P0, &[THE_VALEYARD])
            .hand(P0, hand)
            .hand(P1, &[FOREST, BEAR_CUB, HILL_GIANT])
            .build()
    };
    let play = |card: &OracleId| {
        let s = game(std::slice::from_ref(card));
        resolve_stack(&cast(&s, P0, card, vec![], Payment::from_pool()))
    };
    // Your vote, whether to vote again, your second vote, theirs.
    let s = option(&play(&TRUTH_OR_CONSEQUENCES), P0, 1);
    assert_eq!(chooser(&s), P0);
    assert!(
        queries::pending_description(&s)
            .unwrap()
            .text
            .contains("additional time")
    );
    let s = option(&option(&s, P0, 1), P0, 1);
    let s = option(&s, P1, 1);
    assert_eq!(s.player(P1).life, 11);

    let s = play(&SYCORAX_COMMANDER);
    let once = option(&s, P1, 1);
    assert_eq!(chooser(&once), P1, "an additional time");
    let twice = option(&once, P1, 1);
    assert!(twice.pending.is_none());
    let lost = |s: &GameState| 20 - s.player(P1).life;
    assert_eq!(lost(&twice), 2 * lost(&once));
    assert!(lost(&once) > 0);
}

/// Rules 120.3 / 615.6: a creature whose damage is all prevented (Cho-Manno)
/// isn't dealt damage this way, so it dies as usual.
#[test]
fn the_war_doctor_leaves_a_creature_it_dealt_no_damage_alone() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THE_WAR_DOCTOR])
        .counters(P0, &THE_WAR_DOCTOR, CounterKind::time(), 4)
        .hand(P0, &[MURDER])
        .battlefield(P1, &[CHO_MANNO_REVOLUTIONARY])
        .step(Step::DeclareAttackers)
        .build();
    let cho = Target::Object(bf(&s, P1, &CHO_MANNO_REVOLUTIONARY));
    let s = attacking(&s, &THE_WAR_DOCTOR);
    let s = resolve_stack(&choose_targets(&s, P0, vec![cho]));
    let s = resolve_stack(&cast(&s, P0, &MURDER, vec![cho], Payment::from_pool()));
    assert!(s.find_in_graveyard(P1, &CHO_MANNO_REVOLUTIONARY).is_some());
}

/// Rassilon's conspire on a foretold card: the spell was cast from exile,
/// the copy conspire makes wasn't cast at all (707.10).
#[test]
fn rassilon_gives_a_foretold_fireball_conspire() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 8])
        .battlefield(
            P0,
            &[
                RASSILON_THE_WAR_PRESIDENT,
                CRIMSON_KOBOLDS,
                CROOKSHANK_KOBOLDS,
            ],
        )
        .hand(P0, &[DELAYED_BLAST_FIREBALL])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let kobolds = vec![
        s.find_on_battlefield(P0, &CRIMSON_KOBOLDS).unwrap(),
        s.find_on_battlefield(P0, &CROOKSHANK_KOBOLDS).unwrap(),
    ];
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let foretell = GameAction::Foretell {
        player: P0,
        card: s.find_in_hand(P0, &DELAYED_BLAST_FIREBALL).unwrap(),
        payment: Payment::tap(&mountains[..2]),
    };
    let s = advance_until(&act(&s, foretell), |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    let card = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&DELAYED_BLAST_FIREBALL))
        .unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Foretell),
        additional: vec![AdditionalCost::Conspire(kobolds)],
        ..Payment::tap(&mountains[2..])
    };
    let s = resolve_stack(&cast_from(&s, P0, card, vec![], payment).unwrap());
    assert_eq!(s.player(P1).life, 20 - 5 - 2);
}
