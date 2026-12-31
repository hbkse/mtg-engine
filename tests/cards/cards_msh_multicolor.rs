//! Behaviour tests for the multicolored Marvel Super Heroes (MSH) cards:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::effect::{Effect, Objects};
use mtg_engine::*;

/// The Kingpin of Crime's extort (rule 702.101a): casting a spell, P0 may
/// pay {W/B}; each opponent loses 1 life and P0 gains that much.
#[test]
fn kingpin_of_crime_extorts() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_KINGPIN_OF_CRIME])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &BEAR_CUB,
        vec![],
        Payment {
            pool: Some(vec![0, 1]),
            ..Payment::default()
        },
    );
    assert_eq!(s.stack.len(), 2, "the extort trigger above the spell");
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(paid.player(P1).life, 19);
    assert_eq!(paid.player(P0).life, 21);
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P1).life, 20);
    assert_eq!(declined.player(P0).life, 20);
}

/// Wolverine, Fierce Fighter: he fights up to one other target creature
/// as he enters; damage dealt to him heals the damage already marked on
/// him, so only the latest damage counts.
#[test]
fn wolverine_fights_and_heals_as_he_is_dealt_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[WOLVERINE_FIERCE_FIGHTER, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WOLVERINE_FIERCE_FIGHTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    let wolverine = s
        .find_on_battlefield(P0, &WOLVERINE_FIERCE_FIGHTER)
        .unwrap();
    assert_eq!(s.object(angel).unwrap().damage, 3);
    assert_eq!(s.object(wolverine).unwrap().damage, 4);
    // Seven damage in total would destroy him; he has only the new three.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(wolverine)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(wolverine).unwrap().damage, 3);
}

/// The Kingpin of Crime's attack trigger: paying 2 life makes creatures
/// with toughness greater than power assign combat damage by toughness
/// (an exception to rule 510.1a) for the turn.
#[test]
fn kingpin_of_crime_assigns_damage_by_toughness_after_paying_life() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_KINGPIN_OF_CRIME])
        .build();
    let kingpin = s.find_on_battlefield(P0, &THE_KINGPIN_OF_CRIME).unwrap();
    let s = attack(&s, P0, &[kingpin], P1);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::default()));
    assert_eq!(s.player(P0).life, 18);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 15, "5 damage, its toughness");
}

/// The Serpent Society: "Ward—Get five poison counters." The opponent
/// targeting it chooses the poison (the spell survives) or not (countered).
#[test]
fn the_serpent_society_wards_with_poison() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THE_SERPENT_SOCIETY])
        .hand(P1, &[GIANT_GROWTH])
        .mana(P1, ManaType::Green, 1)
        .build();
    let society = s.find_on_battlefield(P0, &THE_SERPENT_SOCIETY).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(society)],
        Payment::from_pool(),
    ));
    let paid = option(&s, P1, 0);
    assert_eq!(paid.player(P1).poison(), 5);
    assert_eq!(paid.stack.len(), 1);
    let declined = option(&s, P1, 1);
    assert_eq!(declined.player(P1).poison(), 0);
    assert!(declined.stack.is_empty());
}

/// The Serpent Society: "Whenever another creature you control with
/// deathtouch dies, each opponent sacrifices a nontoken creature of their
/// choice."
#[test]
fn the_serpent_society_punishes_a_deathtouch_death() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_SERPENT_SOCIETY, VAMPIRE_NIGHTHAWK, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let hawk = s.find_on_battlefield(P0, &VAMPIRE_NIGHTHAWK).unwrap();
    let mountain = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(hawk)],
        Payment::tap(&mountain),
    ));
    assert_eq!(s.stack.len(), 1, "the Society's trigger");
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Titania, Rugged Rumbler: "As an additional cost to cast this spell,
/// discard a card or pay {2}." and "Ward—Discard a card or pay {2}.": the
/// opponent picks the discard (then the card) or the mana, or neither.
#[test]
fn titania_costs_a_discard_or_two_and_wards_the_same() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .hand(P0, &[TITANIA_RUGGED_RUMBLER, FOREST])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TITANIA_RUGGED_RUMBLER,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(forest)],
            ..Payment::tap(&swamps)
        },
    ));
    assert!(s.find_on_battlefield(P0, &TITANIA_RUGGED_RUMBLER).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TITANIA_RUGGED_RUMBLER])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[GIANT_GROWTH, SWAMP])
        .mana(P1, ManaType::Green, 1)
        .build();
    let titania = s.find_on_battlefield(P0, &TITANIA_RUGGED_RUMBLER).unwrap();
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(titania)],
        Payment::from_pool(),
    ));
    // Discarding: then the card is chosen.
    let discarding = option(&s, P1, 0);
    let swamp = discarding.find_in_hand(P1, &SWAMP).unwrap();
    let discarded = choose(&discarding, P1, vec![swamp]);
    assert!(discarded.find_in_graveyard(P1, &SWAMP).is_some());
    assert_eq!(discarded.stack.len(), 1);
    // Paying {2} with the Forests.
    let paying = option(&s, P1, 1);
    let paid = pay(&paying, P1, Some(Payment::tap(&forests)));
    assert_eq!(paid.stack.len(), 1);
    assert!(paid.find_in_hand(P1, &SWAMP).is_some());
    // Neither: countered.
    assert!(option(&s, P1, 2).stack.is_empty());
}

/// Hulk, Gamma Goliath: power-up abilities of other creatures its
/// controller controls cost {3} less (rule 118.7a: generic mana); his own
/// doesn't.
#[test]
fn hulk_makes_other_power_ups_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[HULK_GAMMA_GOLIATH, BRAVE_BRAWLER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let brawler = s.find_on_battlefield(P0, &BRAVE_BRAWLER).unwrap();
    let s = resolve_top(&activate(&s, P0, brawler, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(brawler), Some(4), "{{4}}{{W}} for {{1}}{{W}}");
    let s = Scenario::new()
        .battlefield(P0, &[HULK_GAMMA_GOLIATH])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let hulk = s.find_on_battlefield(P0, &HULK_GAMMA_GOLIATH).unwrap();
    assert!(
        activate(&s, P0, hulk, 3, vec![], Payment::from_pool()).is_err(),
        "not his own"
    );
}

/// The Coming of Galactus, chapter I: "Destroy up to one target nonland
/// permanent" (none chosen is fine).
#[test]
fn the_coming_of_galactus_chapter_one_destroys_up_to_one_nonland_permanent() {
    let s = Scenario::new()
        .hand(P0, &[THE_COMING_OF_GALACTUS])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_COMING_OF_GALACTUS,
        vec![],
        Payment::from_pool(),
    ));
    let err = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(forest)],
        },
        &ApplyFlags::NONE,
    );
    assert!(err.is_err(), "a land isn't a nonland permanent");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// Chapters II and III: "Each opponent loses 2 life", once each; chapter
/// IV creates Galactus, a legendary 16/16 black Elder Alien with flying and
/// trample, and the Saga is sacrificed.
#[test]
fn the_coming_of_galactus_drains_twice_then_creates_galactus() {
    let mut g = Game::from(
        Scenario::new()
            .battlefield(P0, &[THE_COMING_OF_GALACTUS])
            .library(P0, &[FOREST; 5])
            .library(P1, &[FOREST; 5])
            .step(Step::Draw),
    );
    g.pass();
    g.pass();
    g.resolve_top();
    assert_eq!(g.life(P1), 18, "chapter II");
    g.advance_to(3, Step::PrecombatMain);
    g.resolve_top();
    assert_eq!(g.life(P1), 16, "chapter III");
    g.advance_to(5, Step::PrecombatMain);
    assert!(
        g.s.find_on_battlefield(P0, &THE_COMING_OF_GALACTUS)
            .is_some()
    );
    g.resolve_top();
    assert!(
        g.s.find_on_battlefield(P0, &THE_COMING_OF_GALACTUS)
            .is_none(),
        "sacrificed after chapter IV"
    );
    let galactus =
        g.s.permanents()
            .find(|o| o.card.is_token && o.card.name == "Galactus")
            .expect("Galactus")
            .id;
    assert_eq!(g.s.power(galactus), Some(16));
    assert!(g.s.has_keyword(galactus, Keyword::Flying));
    assert!(g.s.has_keyword(galactus, Keyword::Trample));
}

/// Galactus: "Whenever Galactus attacks, destroy target land."
#[test]
fn galactus_destroys_a_land_when_it_attacks() {
    let galactus = mtg_engine::cards::tokens::token(&mtg_engine::cards::token_ids::GALACTUS)
        .expect("the Galactus token");
    let s = Scenario::new()
        .permanent(P0, galactus)
        .battlefield(P1, &[FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let attacker = s.permanents().find(|o| o.controller == P0).unwrap().id;
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = attack(&s, P0, &[attacker], P1);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(forest)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
}

/// Bullseye, Death Dealer: "When Bullseye enters, you may sacrifice an
/// artifact or discard a nonland card. When you do, Bullseye deals 2
/// damage to any target"; "{3}, {T}, Sacrifice an artifact or discard a
/// nonland card: Bullseye deals 2 damage to any target."
#[test]
fn bullseye_death_dealer_sacrifices_or_discards_to_deal_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, CHROMATIC_SPHERE])
        .hand(P0, &[BULLSEYE_DEATH_DEALER, BEAR_CUB, FOREST])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BULLSEYE_DEATH_DEALER,
        vec![],
        Payment::tap(&swamps),
    ));
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::SacrificeOrDiscard { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(candidates.contains(&cub) && candidates.contains(&sphere));
    assert!(!candidates.contains(&forest), "a land isn't a nonland card");
    let declined = choose(&s, P0, vec![]);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18, "when you do: 2 damage");

    // The activated ability, paid by sacrificing an artifact.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BULLSEYE_DEATH_DEALER, SWAMP, SWAMP, SWAMP, CHROMATIC_SPHERE],
        )
        .build();
    let bullseye = s.find_on_battlefield(P0, &BULLSEYE_DEATH_DEALER).unwrap();
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    assert!(
        activate(
            &s,
            P0,
            bullseye,
            1,
            vec![Target::Player(P1)],
            Payment::tap(&swamps)
        )
        .is_err(),
        "nothing sacrificed or discarded"
    );
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(sphere)],
        ..Payment::tap(&swamps)
    };
    let s = activate(&s, P0, bullseye, 1, vec![Target::Player(P1)], pay).unwrap();
    assert!(s.find_in_graveyard(P0, &CHROMATIC_SPHERE).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

/// A Saga of P0's with `lore` lore counters as P0's next main phase begins:
/// a lore counter is added and the next chapter triggers (returned before
/// it's put on the stack if it targets).
fn saga_chapter(saga: &OracleId, lore: u32, scenario: Scenario) -> GameState {
    let s = scenario
        .turn(2)
        .step(Step::Draw)
        .battlefield(P0, std::slice::from_ref(saga))
        .counters(P0, saga, CounterKind::lore(), lore - 1)
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    advance_until(&s, |s| !s.stack.is_empty() || s.pending.is_some())
}

/// Abomination's power-up: a +1/+1 counter, then he fights up to one target
/// creature an opponent controls.
#[test]
fn abomination_powers_up_and_fights() {
    let s = Scenario::new()
        .battlefield(P0, &[ABOMINATION_TERRIFYING_TITAN])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let abom = s
        .find_on_battlefield(P0, &ABOMINATION_TERRIFYING_TITAN)
        .unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(abom, Keyword::Trample));
    let i = ability_index(&s, abom, "Power-up");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            abom,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, abom), 1);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.object(abom).unwrap().damage, 4);
}

/// Absorbing Man: at the beginning of P0's first main phase he becomes a
/// copy of a target artifact, still named Absorbing Man and a legendary
/// 4/4 Human Villain creature with vigilance, until P0's next turn.
#[test]
fn absorbing_man_copies_an_artifact_until_your_next_turn() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Draw)
        .battlefield(P0, &[ABSORBING_MAN])
        .battlefield(P1, &[CHROMATIC_SPHERE])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let man = s.find_on_battlefield(P0, &ABSORBING_MAN).unwrap();
    let sphere = s.find_on_battlefield(P1, &CHROMATIC_SPHERE).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(sphere)]));
    let copy = s.characteristics(man).unwrap();
    assert_eq!(copy.name, "Absorbing Man");
    assert!(copy.has_type(CardType::Artifact));
    assert!(copy.has_type(CardType::Creature));
    assert!(copy.is_legendary());
    assert!(copy.has_subtype("Villain"));
    assert_eq!((s.power(man), s.toughness(man)), (Some(4), Some(4)));
    assert!(s.has_keyword(man, Keyword::Vigilance));
    assert!(
        s.abilities_of(man)
            .iter()
            .any(|a| matches!(a, Ability::Activated(_))),
        "the Sphere's ability"
    );
    // Still a copy during P1's turn; not once P0's next turn begins.
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::End);
    assert!(s.characteristics(man).unwrap().has_type(CardType::Artifact));
    let s = advance_until(&s, |s| s.turn.number == 4);
    assert!(!s.characteristics(man).unwrap().has_type(CardType::Artifact));
}

/// Alien Invasion: at the beginning of combat on P0's turn, an Alien with a
/// +1/+1 counter per invasion counter, then one more invasion counter.
#[test]
fn alien_invasion_grows_its_aliens() {
    let invasion = || CounterKind::Named("invasion".into());
    for (before, power) in [(0, 1), (2, 3)] {
        let s = Scenario::new()
            .battlefield(P0, &[ALIEN_INVASION])
            .counters(P0, &ALIEN_INVASION, invasion(), before)
            .build();
        let enchantment = s.find_on_battlefield(P0, &ALIEN_INVASION).unwrap();
        let s = advance_until(&s, |s| !s.stack.is_empty());
        let s = resolve_top(&s);
        let alien = s.find_on_battlefield_named(P0, "Alien Token").unwrap();
        assert_eq!(s.power(alien), Some(power));
        assert!(s.has_keyword(alien, Keyword::Haste));
        assert_eq!(
            s.object(enchantment).unwrap().counter(&invasion()),
            before + 1
        );
    }
}

/// Ant-Man, Colony Commander: attacking, P0 may pay {1} to put a +1/+1
/// counter on target creature; putting a +1/+1 counter on a creature makes
/// an Insect, once each turn.
#[test]
fn ant_man_colony_commander_pays_for_a_counter_and_makes_an_insect() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ANT_MAN_COLONY_COMMANDER, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ant = s
        .find_on_battlefield(P0, &ANT_MAN_COLONY_COMMANDER)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[ant], P1));
    let declined = pay(&s, P0, None);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(plus_counters(&s, bear), 1);
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Insect Token"), 1);
}

#[test]
fn ant_man_colony_commander_makes_one_insect_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ANT_MAN_COLONY_COMMANDER, BEAR_CUB])
        .hand(P0, &[SNAKESKIN_VEIL, SNAKESKIN_VEIL])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let veil = |s: &GameState| {
        resolve_all(&cast(
            s,
            P0,
            &SNAKESKIN_VEIL,
            vec![Target::Object(bear)],
            Payment {
                pool: Some(vec![0]),
                ..Payment::default()
            },
        ))
    };
    let s = veil(&veil(&s));
    assert_eq!(plus_counters(&s, bear), 2);
    assert_eq!(count_named(&s, P0, "Insect Token"), 1);
}

/// Ares, God of War attacks each combat if able; an attacking creature of
/// P0's that dies returns to its owner's hand.
#[test]
fn ares_returns_attackers_that_die() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ARES_GOD_OF_WAR, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let ares = s.find_on_battlefield(P0, &ARES_GOD_OF_WAR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "Ares must attack"
    );
    let s = attack(&s, P0, &[ares, bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, angel, bear);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).life, 16);
}

#[test]
fn armor_wars_chapter_one_may_draw_for_each_artifact() {
    let s = Scenario::new()
        .hand(P0, &[ARMOR_WARS])
        .battlefield(P0, &[CHROMATIC_SPHERE, CHROMATIC_SPHERE])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &ARMOR_WARS, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let drawn = option(&s, P0, 1);
    assert_eq!(drawn.player(P0).hand.len(), 2);
    assert_eq!(drawn.player(P1).hand.len(), 1);
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).hand.len(), 0);
    assert_eq!(declined.player(P1).hand.len(), 0);
}

#[test]
fn armor_wars_chapter_two_makes_artifact_spells_cheaper() {
    let s = saga_chapter(
        &ARMOR_WARS,
        1,
        Scenario::new().hand(P0, &[CHROMATIC_SPHERE, BEAR_CUB]),
    );
    let s = resolve_top(&s);
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::default()).is_err());
    let s = cast(&s, P0, &CHROMATIC_SPHERE, vec![], Payment::default());
    assert_eq!(s.stack.len(), 1, "cast for {{0}}");
}

#[test]
fn armor_wars_chapter_three_deals_the_greatest_artifact_mana_value() {
    let s = saga_chapter(
        &ARMOR_WARS,
        2,
        Scenario::new().battlefield(P0, &[CHROMATIC_SPHERE, SWIFTFOOT_BOOTS]),
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18, "Swiftfoot Boots' mana value");
}

/// The Astonishing Ant-Man: a +1/+1 counter for each card drawn; {2}{G},
/// {T}, remove any number of +1/+1 counters: that many Insects.
#[test]
fn the_astonishing_ant_man_grows_and_splits_into_insects() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[THE_ASTONISHING_ANT_MAN])
        .library(P0, &[FOREST; 2])
        .build();
    let ant = s.find_on_battlefield(P0, &THE_ASTONISHING_ANT_MAN).unwrap();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!(plus_counters(&s, ant), 1);

    let s = Scenario::new()
        .battlefield(P0, &[THE_ASTONISHING_ANT_MAN])
        .counters(P0, &THE_ASTONISHING_ANT_MAN, CounterKind::PlusOnePlusOne, 3)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ant = s.find_on_battlefield(P0, &THE_ASTONISHING_ANT_MAN).unwrap();
    let i = ability_index(&s, ant, "Remove any number");
    let s = activate_x(&s, P0, ant, i, vec![], Payment::from_pool(), 2).unwrap();
    assert_eq!(plus_counters(&s, ant), 1);
    assert!(s.object(ant).unwrap().tapped);
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Insect Token"), 2);
}

#[test]
fn avengers_under_siege_chapter_one_creates_two_villains() {
    let s = Scenario::new()
        .hand(P0, &[AVENGERS_UNDER_SIEGE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AVENGERS_UNDER_SIEGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Villain Token"), 2);
}

#[test]
fn avengers_under_siege_chapter_two_spares_villains() {
    let s = saga_chapter(
        &AVENGERS_UNDER_SIEGE,
        1,
        Scenario::new()
            .battlefield(P0, &[AGENTS_OF_HYDRA])
            .battlefield(P1, &[BEAR_CUB]),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &AGENTS_OF_HYDRA).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn avengers_under_siege_chapter_three_makes_a_treasure_per_villain() {
    let s = saga_chapter(
        &AVENGERS_UNDER_SIEGE,
        2,
        Scenario::new().battlefield(P0, &[AGENTS_OF_HYDRA, AGENTS_OF_HYDRA, BEAR_CUB]),
    );
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Treasure Token"), 2);
}

/// Beast has flying only once P0 has put a +1/+1 counter on him this turn;
/// combat damage to a player draws a card.
#[test]
fn beast_flies_after_a_counter_and_draws_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAST_ERUDITE_AERIALIST])
        .hand(P0, &[SNAKESKIN_VEIL])
        .mana(P0, ManaType::Green, 1)
        .library(P0, &[FOREST; 2])
        .build();
    let beast = s.find_on_battlefield(P0, &BEAST_ERUDITE_AERIALIST).unwrap();
    assert!(!s.has_keyword(beast, Keyword::Flying));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SNAKESKIN_VEIL,
        vec![Target::Object(beast)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(beast, Keyword::Flying));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[beast], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).hand.len(), 1);
    // The next turn, the counter is still there but wasn't put this turn.
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(!s.has_keyword(beast, Keyword::Flying));
}

/// Black Panther, Vanguard: another nontoken Hero entering makes a Soldier
/// or pumps the team.
#[test]
fn black_panther_vanguard_rewards_heroes_entering() {
    let s = Scenario::new()
        .battlefield(P0, &[BLACK_PANTHER_VANGUARD])
        .hand(P0, &[BRAVE_BRAWLER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let panther = s.find_on_battlefield(P0, &BLACK_PANTHER_VANGUARD).unwrap();
    let s = resolve_top(&cast(&s, P0, &BRAVE_BRAWLER, vec![], Payment::from_pool()));
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let soldier = resolve_top(&option(&s, P0, 0));
    assert_eq!(count_named(&soldier, P0, "Soldier Token"), 1);
    let pumped = resolve_top(&option(&s, P0, 1));
    assert_eq!(pumped.power(panther), Some(5));
    assert_eq!(count_named(&pumped, P0, "Soldier Token"), 0);
}

#[test]
fn black_panther_vanguard_ignores_non_heroes() {
    let s = Scenario::new()
        .battlefield(P0, &[BLACK_PANTHER_VANGUARD])
        .hand(P0, &[AGENTS_OF_HYDRA])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AGENTS_OF_HYDRA,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Black Widow, Double Agent: a creature attacking alone gains first strike
/// and menace.
#[test]
fn black_widow_double_agent_arms_a_lone_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BLACK_WIDOW_DOUBLE_AGENT, BEAR_CUB])
        .build();
    let widow = s
        .find_on_battlefield(P0, &BLACK_WIDOW_DOUBLE_AGENT)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(widow, Keyword::Deathtouch));
    let alone = resolve_top(&attack(&s, P0, &[bear], P1));
    assert!(alone.has_keyword(bear, Keyword::FirstStrike));
    assert!(alone.has_keyword(bear, Keyword::Menace));
    let both = attack(&s, P0, &[bear, widow], P1);
    assert!(both.stack.is_empty());
}

/// Captain America, Living Legend: a creature of P0's becoming tapped for
/// the first time this turn, during P0's turn, untaps.
#[test]
fn captain_america_living_legend_untaps_the_first_tap() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPTAIN_AMERICA_LIVING_LEGEND, LLANOWAR_ELVES])
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = activate_for_mana(&s, P0, elves, 0, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(!s.object(elves).unwrap().tapped);
    let s = activate_for_mana(&s, P0, elves, 0, Payment::default(), ManaType::Green).unwrap();
    assert!(s.stack.is_empty(), "the second time");
    assert!(s.object(elves).unwrap().tapped);
}

#[test]
fn captain_america_living_legend_does_nothing_on_other_turns() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CAPTAIN_AMERICA_LIVING_LEGEND, LLANOWAR_ELVES])
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = advance_until(&s, |s| s.priority == Some(P0));
    let s = activate_for_mana(&s, P0, elves, 0, Payment::default(), ManaType::Green).unwrap();
    assert!(s.stack.is_empty());
}

/// Cloak and Dagger, Entwined: as they enter, P0 targets an opponent and
/// up to one creature that opponent controls (not another opponent's).
/// Returns the position with the trigger's targets chosen.
fn cloak_and_dagger_enter() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .players(3)
        .battlefield(P0, &[PLAINS, SWAMP, SWAMP, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .battlefield(PlayerId(2), &[SERRA_ANGEL])
        .hand(P0, &[CLOAK_AND_DAGGER_ENTWINED, LIGHTNING_BOLT])
        .hand(P1, &[FOREST, GIANT_GROWTH])
        .build();
    let lands: Vec<ObjectId> = [PLAINS, SWAMP]
        .iter()
        .flat_map(|l| s.find_all_on_battlefield(P0, l))
        .collect();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(PlayerId(2), &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLOAK_AND_DAGGER_ENTWINED,
        vec![],
        Payment::tap(&lands),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let targeting = |targets: Vec<Target>| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(
        targeting(vec![Target::Player(P1), Target::Object(angel)]).is_err(),
        "a creature another opponent controls"
    );
    let s = targeting(vec![Target::Player(P1), Target::Object(bear)]).unwrap();
    (resolve_top(&s), bear)
}

/// Kills Cloak and Dagger with a Lightning Bolt.
fn bolt_cloak_and_dagger(s: &GameState) -> GameState {
    let them = s
        .find_on_battlefield(P0, &CLOAK_AND_DAGGER_ENTWINED)
        .unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    resolve_top(&cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(them)],
        Payment::tap(&[mountain]),
    ))
}

/// Cloak and Dagger, Entwined: "They reveal their hand. You may exile a
/// nonland card from their hand or the chosen creature until Cloak and
/// Dagger leave the battlefield": a card from the hand returns to it.
#[test]
fn cloak_and_dagger_exile_a_card_from_hand_until_they_leave() {
    let (s, bear) = cloak_and_dagger_enter();
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    let growth = s.find_in_hand(P1, &GIANT_GROWTH).unwrap();
    let mut sorted = candidates.clone();
    sorted.sort();
    let mut expected = vec![growth, bear];
    expected.sort();
    assert_eq!(sorted, expected, "a nonland card or the chosen creature");
    let s = choose(&s, P0, vec![growth]);
    assert!(s.find_in_hand(P1, &GIANT_GROWTH).is_none());
    assert_eq!(s.exile.len(), 1);
    let s = bolt_cloak_and_dagger(&s);
    assert!(s.find_in_hand(P1, &GIANT_GROWTH).is_some(), "back to hand");
    assert!(s.exile.is_empty());
}

/// Cloak and Dagger, Entwined: exiling the chosen creature instead, which
/// returns to the battlefield when they leave.
#[test]
fn cloak_and_dagger_exile_the_chosen_creature_until_they_leave() {
    let (s, _) = cloak_and_dagger_enter();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    let s = bolt_cloak_and_dagger(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Daredevil: whenever P0 attacks, P0 may exile the top card of their
/// library and may play it this turn; a Hero card gives him +2/+1.
#[test]
fn daredevil_exiles_the_top_card_and_grows_for_a_hero() {
    let run = |top: OracleId| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[DAREDEVIL_MAN_WITHOUT_FEAR])
            .library(P0, &[top, FOREST])
            .mana(P0, ManaType::Red, 1)
            .build();
        let dd = s
            .find_on_battlefield(P0, &DAREDEVIL_MAN_WITHOUT_FEAR)
            .unwrap();
        let s = resolve_top(&attack(&s, P0, &[dd], P1));
        (option(&s, P0, 1), option(&s, P0, 0), dd)
    };
    let (s, declined, dd) = run(BRAVE_BRAWLER);
    assert_eq!(s.power(dd), Some(5));
    assert_eq!(s.toughness(dd), Some(5));
    assert!(s.find_in_hand(P0, &BRAVE_BRAWLER).is_none() && s.player(P0).library.len() == 1);
    assert_eq!(declined.power(dd), Some(3));
    assert_eq!(declined.player(P0).library.len(), 2);

    let (s, _, dd) = run(LIGHTNING_BOLT);
    assert_eq!(s.power(dd), Some(3), "not a Hero");
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

/// Ghost can be cast at instant speed and can't be blocked.
#[test]
fn ghost_flashes_in_and_cant_be_blocked() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .hand(P0, &[GHOST_SPECTRAL_SABOTEUR])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GHOST_SPECTRAL_SABOTEUR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &GHOST_SPECTRAL_SABOTEUR)
            .is_some()
    );

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GHOST_SPECTRAL_SABOTEUR])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let ghost = s.find_on_battlefield(P0, &GHOST_SPECTRAL_SABOTEUR).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[ghost], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = GameAction::declare_blockers(
        P1,
        vec![BlockDeclaration {
            blocker: bear,
            attacker: ghost,
        }],
    )
    .build();
    assert!(apply(&s, blocks, &ApplyFlags::NONE).is_err());
}

/// Iron Man, Master of Machines: +1/+0 for each other artifact; attacking
/// draws a card only if an artifact entered under P0's control this turn.
#[test]
fn iron_man_master_of_machines_draws_after_an_artifact_entered() {
    let s = Scenario::new()
        .battlefield(P0, &[IRON_MAN_MASTER_OF_MACHINES, CHROMATIC_SPHERE])
        .hand(P0, &[CHROMATIC_SPHERE])
        .library(P0, &[FOREST; 2])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let iron = s
        .find_on_battlefield(P0, &IRON_MAN_MASTER_OF_MACHINES)
        .unwrap();
    assert_eq!(s.power(iron), Some(2));
    let to_attack = |s: &GameState| {
        let s = advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        attack(&s, P0, &[iron], P1)
    };
    let quiet = to_attack(&s);
    assert!(quiet.stack.is_empty(), "no artifact entered");
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHROMATIC_SPHERE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(iron), Some(3));
    let s = resolve_top(&to_attack(&s));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Iron Man, Master of Machines: an artifact "entered the battlefield under
/// your control" by who controlled it as it entered (rule 110.2): one given
/// away afterwards still counts.
#[test]
fn iron_man_master_of_machines_counts_an_artifact_that_entered_under_your_control() {
    let s = Scenario::new()
        .battlefield(P0, &[IRON_MAN_MASTER_OF_MACHINES])
        .hand(P0, &[CHROMATIC_SPHERE, HARMLESS_OFFERING])
        .library(P0, &[FOREST; 2])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Red, 3)
        .build();
    let iron = s
        .find_on_battlefield(P0, &IRON_MAN_MASTER_OF_MACHINES)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHROMATIC_SPHERE,
        vec![],
        Payment::from_pool(),
    ));
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let s = give_away(&s, P0, sphere);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[iron], P1));
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}

/// Kang, Temporal Tyrant connives as he attacks, and drains 1 on P0's
/// second draw each turn.
#[test]
fn kang_temporal_tyrant_connives_and_drains() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KANG_TEMPORAL_TYRANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST; 2])
        .build();
    let kang = s.find_on_battlefield(P0, &KANG_TEMPORAL_TYRANT).unwrap();
    let s = resolve_top(&attack(&s, P0, &[kang], P1));
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![bolt]);
    assert_eq!(plus_counters(&s, kang), 1, "a nonland card discarded");

    let s = Scenario::new()
        .battlefield(P0, &[KANG_TEMPORAL_TYRANT])
        .hand(P0, &[QUICK_STUDY])
        .library(P0, &[FOREST; 3])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_all(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// Killmonger: entering, P0 may sacrifice another creature to destroy a
/// nonland permanent an opponent controls; +2/+1 with two creature cards
/// in P0's graveyard.
#[test]
fn killmonger_sacrifices_to_destroy_and_grows_with_a_full_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .graveyard(P0, &[LLANOWAR_ELVES])
        .hand(P0, &[KILLMONGER_SCOURGE_OF_WAKANDA])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &KILLMONGER_SCOURGE_OF_WAKANDA,
        vec![],
        Payment::from_pool(),
    )));
    let km = s
        .find_on_battlefield(P0, &KILLMONGER_SCOURGE_OF_WAKANDA)
        .unwrap();
    assert_eq!(s.power(km), Some(3), "one creature card in the graveyard");
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let s = choose(&s, P0, vec![bear]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!((s.power(km), s.toughness(km)), (Some(5), Some(4)));
}

/// Madame Hydra: each Villain spell P0 casts makes a 2/1 Villain.
#[test]
fn madame_hydra_makes_a_villain_for_each_villain_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[MADAME_HYDRA])
        .hand(P0, &[AGENTS_OF_HYDRA, BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &AGENTS_OF_HYDRA,
        vec![],
        Payment {
            pool: Some(vec![0, 2]),
            ..Payment::default()
        },
    );
    assert_eq!(s.stack.len(), 2, "the trigger above the Villain spell");
    let s = resolve_all(&s);
    let villain = s.find_on_battlefield_named(P0, "Villain Token").unwrap();
    assert!(s.has_keyword(villain, Keyword::Menace));
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "not a Villain spell");
}

/// The Mighty Thor, Jane Foster: attacking, flickers up to one target
/// nontoken artifact or creature (returned tapped); an Equipment entering
/// draws a card.
#[test]
fn the_mighty_thor_flickers_and_draws_for_equipment() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_MIGHTY_THOR_JANE_FOSTER])
        .battlefield(P1, &[BEAR_CUB])
        .permanent(P1, cards::token(&cards::token_ids::VILLAIN).unwrap())
        .build();
    let thor = s
        .find_on_battlefield(P0, &THE_MIGHTY_THOR_JANE_FOSTER)
        .unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let token = s.find_on_battlefield_named(P1, "Villain Token").unwrap();
    let s = attack(&s, P0, &[thor], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(token)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "nontoken"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    let returned = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_ne!(returned, bear);
    assert!(s.object(returned).unwrap().tapped);

    let s = Scenario::new()
        .battlefield(P0, &[THE_MIGHTY_THOR_JANE_FOSTER])
        .hand(P0, &[SWIFTFOOT_BOOTS])
        .library(P0, &[FOREST; 2])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SWIFTFOOT_BOOTS,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Moon Girl and Devil Dinosaur: base 6/6 with trample after P0's second
/// draw of the turn; an artifact entering draws a card, once each turn.
#[test]
fn moon_girl_and_devil_dinosaur_grow_and_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[MOON_GIRL_AND_DEVIL_DINOSAUR])
        .hand(P0, &[QUICK_STUDY])
        .library(P0, &[FOREST; 3])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let mg = s
        .find_on_battlefield(P0, &MOON_GIRL_AND_DEVIL_DINOSAUR)
        .unwrap();
    let s = resolve_all(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    assert_eq!((s.power(mg), s.toughness(mg)), (Some(6), Some(6)));
    assert!(s.has_keyword(mg, Keyword::Trample));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.power(mg), Some(2), "until end of turn");

    let s = Scenario::new()
        .battlefield(P0, &[MOON_GIRL_AND_DEVIL_DINOSAUR])
        .hand(P0, &[CHROMATIC_SPHERE, CHROMATIC_SPHERE])
        .library(P0, &[FOREST; 3])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let one = Payment {
        pool: Some(vec![0]),
        ..Payment::default()
    };
    let s = resolve_all(&cast(&s, P0, &CHROMATIC_SPHERE, vec![], one.clone()));
    assert_eq!(s.player(P0).hand.len(), 2, "drew one");
    let s = resolve_all(&cast(&s, P0, &CHROMATIC_SPHERE, vec![], one));
    assert_eq!(s.player(P0).hand.len(), 1, "only once each turn");
}

/// The Ruinous Wrecking Crew enters with X +1/+1 counters and chooses up to
/// X modes.
#[test]
fn the_ruinous_wrecking_crew_chooses_up_to_x_modes() {
    let s = Scenario::new()
        .hand(P0, &[THE_RUINOUS_WRECKING_CREW])
        .permanent(P1, cards::token(&cards::token_ids::VILLAIN).unwrap())
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let token = s.find_on_battlefield_named(P1, "Villain Token").unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &THE_RUINOUS_WRECKING_CREW,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let crew = s
        .find_on_battlefield(P0, &THE_RUINOUS_WRECKING_CREW)
        .unwrap();
    assert_eq!(plus_counters(&s, crew), 2);
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 2);
    let s = choose_targets(&s, P0, vec![Target::Player(P1), Target::Object(token)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_on_battlefield_named(P1, "Villain Token").is_none());
}

#[test]
fn the_ruinous_wrecking_crew_makes_each_player_sacrifice() {
    let s = Scenario::new()
        .hand(P0, &[THE_RUINOUS_WRECKING_CREW])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &THE_RUINOUS_WRECKING_CREW,
        vec![],
        1,
        Payment::from_pool(),
    ));
    let s = resolve_top(&option(&s, P0, 3));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(
        s.find_on_battlefield(P0, &THE_RUINOUS_WRECKING_CREW)
            .is_none()
    );
}

/// Scientist Supreme of A.I.M.: pay 2 life to copy an ability P0 controls
/// from an artifact source, once each turn during P0's turn.
#[test]
fn scientist_supreme_copies_an_artifact_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[SCIENTIST_SUPREME_OF_A_I_M])
        .permanent(P0, cards::token(&cards::token_ids::CLUE).unwrap())
        .permanent(P0, cards::token(&cards::token_ids::CLUE).unwrap())
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let sci = s
        .find_on_battlefield(P0, &SCIENTIST_SUPREME_OF_A_I_M)
        .unwrap();
    let clue_then_copy = |s: &GameState| {
        let clue = s.find_on_battlefield_named(P0, "Clue Token").unwrap();
        let i = ability_index(s, clue, "Draw a card");
        let pay = Payment {
            pool: Some(vec![0, 1]),
            ..Payment::default()
        };
        let s = activate(s, P0, clue, i, vec![], pay).unwrap();
        let ability = s.stack.last().unwrap().ability_id.unwrap();
        let j = ability_index(&s, sci, "Pay 2 life");
        activate(
            &s,
            P0,
            sci,
            j,
            vec![Target::Object(ability)],
            Payment::default(),
        )
    };
    let s = clue_then_copy(&s).unwrap();
    assert_eq!(s.player(P0).life, 18);
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "the copy draws too");
    assert!(clue_then_copy(&s).is_err(), "only once each turn");
}

/// Resolves the whole stack (no decisions expected).
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

#[test]
fn king_tchalla_draws_when_a_player_draws_their_second_card() {
    let s = Scenario::new()
        .battlefield(P0, &[KING_TCHALLA_BLACK_PANTHER_HOPE_ENDURING])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Blue, 1)
        .hand(P0, &[QUICK_STUDY])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .build();
    let s = resolve_all(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 3, "two, then one more");
}

#[test]
fn king_tchalla_transforms_into_black_panther() {
    let s = Scenario::new()
        .battlefield(P0, &[KING_TCHALLA_BLACK_PANTHER_HOPE_ENDURING])
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let tchalla = s
        .find_on_battlefield(P0, &KING_TCHALLA_BLACK_PANTHER_HOPE_ENDURING)
        .unwrap();
    let i = s
        .abilities_of(tchalla)
        .iter()
        .position(
            |a| matches!(a, Ability::Activated(x) if x.effect == Effect::Transform(Objects::This)),
        )
        .unwrap();
    let s = resolve_top(&activate(&s, P0, tchalla, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, tchalla), "Black Panther, Hope Enduring");
    assert!(s.has_keyword(tchalla, Keyword::DoubleStrike));
    assert_eq!(s.toughness(tchalla), Some(3));
}

#[test]
fn black_panther_can_be_cast_with_flash() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .hand(P0, &[KING_TCHALLA_BLACK_PANTHER_HOPE_ENDURING])
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.priority, Some(P0));
    let s = try_cast_back_face(
        &s,
        P0,
        &KING_TCHALLA_BLACK_PANTHER_HOPE_ENDURING,
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let panther = s
        .find_on_battlefield(P0, &KING_TCHALLA_BLACK_PANTHER_HOPE_ENDURING)
        .unwrap();
    assert_eq!(face_name(&s, panther), "Black Panther, Hope Enduring");
}

#[test]
fn black_panther_prevents_all_damage_to_himself() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[KING_TCHALLA_BLACK_PANTHER_HOPE_ENDURING])
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let panther = s
        .find_on_battlefield(P0, &KING_TCHALLA_BLACK_PANTHER_HOPE_ENDURING)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(panther)],
        Payment::from_pool(),
    ));
    let obj = s.object(panther).unwrap();
    assert_eq!(obj.zone, Zone::Battlefield);
    assert_eq!(obj.damage, 0);
}

#[test]
fn black_panther_draws_on_each_combat_damage_to_a_player() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[KING_TCHALLA_BLACK_PANTHER_HOPE_ENDURING])
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let panther = s
        .find_on_battlefield(P0, &KING_TCHALLA_BLACK_PANTHER_HOPE_ENDURING)
        .unwrap();
    let s = attack(&s, P0, &[panther], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 14, "double strike");
    assert_eq!(s.player(P0).hand.len(), 2, "a card for each hit");
}

/// Storm, Windrider: "Creatures with flying can't attack you or block
/// creatures you control"; "Whenever you cast a spell that targets one or
/// more creatures, those creatures gain flying until end of turn."
#[test]
fn storm_windrider_grounds_fliers_and_gives_targets_flying() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STORM_WINDRIDER, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.cant_attack_player(angel, P0));
    assert!(!s.cant_attack_player(lions, P0));
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let angel_blocks = GameAction::declare_blockers(
        P1,
        vec![BlockDeclaration {
            blocker: angel,
            attacker: bear,
        }],
    )
    .build();
    assert!(apply(&s, angel_blocks, &ApplyFlags::NONE).is_err());
    let s = block(&s, P1, lions, bear);
    assert!(s.object(lions).unwrap().is_blocking());

    // A spell targeting a creature gives it flying.
    let s = Scenario::new()
        .battlefield(P0, &[STORM_WINDRIDER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// Storm, Windrider (rules 603.10a, 115.7): "those creatures" are the ones
/// the spell targeted as it was cast; they gain flying even if the spell
/// is countered before the trigger resolves.
#[test]
fn storm_windrider_gives_flying_even_if_the_spell_is_countered() {
    let s = Scenario::new()
        .battlefield(P0, &[STORM_WINDRIDER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .hand(P0, &[LIGHTNING_BOLT, COUNTERSPELL])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &COUNTERSPELL,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    )));
    assert!(s.stack.is_empty());
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// Speedball, New Warrior targeted by P0's own Lightning Bolt: the trigger
/// gives him +2/+2, then the Bolt may be redirected.
fn speedball_bolted() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[SPEEDBALL_NEW_WARRIOR])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let speedball = s.find_on_battlefield(P0, &SPEEDBALL_NEW_WARRIOR).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(speedball)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the trigger above the Bolt");
    (resolve_top(&s), speedball)
}

#[test]
fn speedball_grows_and_redirects_a_spell_targeting_him() {
    let (s, speedball) = speedball_bolted();
    assert_eq!(s.power(speedball), Some(4));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.object(speedball).unwrap().damage, 0);
}

#[test]
fn speedball_may_keep_the_spells_targets() {
    let (s, speedball) = speedball_bolted();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(speedball)]));
    assert_eq!(s.object(speedball).unwrap().damage, 3);
    assert_eq!(s.toughness(speedball), Some(4), "survives as a 4/4");
    assert_eq!(s.player(P1).life, 20);
}

/// Spider-Man, To the Rescue enters (flash) with Bear Cub and an attacking
/// creature around; the "you may tap him" is pending.
fn spider_man_enters() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[SPIDER_MAN_TO_THE_RESCUE])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPIDER_MAN_TO_THE_RESCUE,
        vec![],
        Payment::from_pool(),
    ));
    resolve_top(&s)
}

#[test]
fn spider_man_taps_to_make_another_creature_indestructible() {
    let s = spider_man_enters();
    let spidey = s
        .find_on_battlefield(P0, &SPIDER_MAN_TO_THE_RESCUE)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(spidey, Keyword::Flash));
    assert!(s.has_keyword(spidey, Keyword::Reach));
    assert!(s.has_keyword(spidey, Keyword::Vigilance));
    let tapped = option(&s, P0, 1);
    assert!(tapped.object(spidey).unwrap().tapped);
    let err = apply(
        &tapped,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(spidey)],
        },
        &ApplyFlags::NONE,
    );
    assert!(err.is_err(), "another creature");
    let done = resolve_top(&choose_targets(&tapped, P0, vec![Target::Object(bear)]));
    assert!(done.has_keyword(bear, Keyword::Indestructible));

    let declined = option(&s, P0, 0);
    assert!(!declined.object(spidey).unwrap().tapped);
    assert!(declined.stack.is_empty());
    assert!(!declined.has_keyword(bear, Keyword::Indestructible));
}

/// Spider-Woman taps a creature an opponent controls, which then stays
/// tapped through its controller's untap step.
#[test]
fn spider_woman_locks_down_an_opposing_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SPIDER_WOMAN_SECRET_AGENT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPIDER_WOMAN_SECRET_AGENT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.object(angel).unwrap().tapped);
    assert!(s.cant_become_untapped(angel));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(s.object(angel).unwrap().tapped, "didn't untap");
}

/// The Super Hero Civil War chapter I: gain control of up to two target
/// creatures with total mana value 6 or less.
#[test]
fn super_hero_civil_war_steals_creatures_with_small_total_mana_value() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB, LLANOWAR_ELVES])
        .hand(P0, &[THE_SUPER_HERO_CIVIL_WAR])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_SUPER_HERO_CIVIL_WAR,
        vec![],
        Payment::from_pool(),
    ));
    let too_much = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(angel), Target::Object(bear)],
        },
        &ApplyFlags::NONE,
    );
    assert!(too_much.is_err(), "5 + 2 is more than 6");
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(angel), Target::Object(elves)],
    ));
    assert_eq!(s.object(angel).unwrap().controller, P0);
    assert_eq!(s.object(elves).unwrap().controller, P0);
    assert_eq!(s.object(bear).unwrap().controller, P1);
}

/// The Super Hero Civil War with `lore` lore counters, as P0's next main
/// phase begins (a lore counter is added and the chapter triggers).
fn civil_war_chapter(lore: u32) -> GameState {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Draw)
        .battlefield(P0, &[THE_SUPER_HERO_CIVIL_WAR, SERRA_ANGEL, BEAR_CUB])
        .counters(P0, &THE_SUPER_HERO_CIVIL_WAR, CounterKind::lore(), lore - 1)
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 3)
        .build();
    advance_until(&s, |s| !s.stack.is_empty() || s.pending.is_some())
}

#[test]
fn super_hero_civil_war_chapter_two_pumps_the_team() {
    let s = resolve_top(&civil_war_chapter(1));
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(s.power(angel), Some(5));
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    assert_eq!(s.power(theirs), Some(2));
    assert!(!s.has_keyword(theirs, Keyword::Vigilance));
}

#[test]
fn super_hero_civil_war_chapter_three_fights() {
    let s = civil_war_chapter(2);
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let same = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(angel), Target::Object(angel)],
        },
        &ApplyFlags::NONE,
    );
    assert!(same.is_err(), "one other target creature");
    let s = resolve_all(&choose_targets(
        &s,
        P0,
        vec![Target::Object(angel), Target::Object(theirs)],
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.object(angel).unwrap().damage, 2);
    assert!(s.find_in_graveyard(P0, &THE_SUPER_HERO_CIVIL_WAR).is_some());
}

/// Taskmaster at the beginning of P0's first main phase of turn 2, the
/// trigger waiting for its target.
fn taskmaster_trigger() -> GameState {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Draw)
        .battlefield(P0, &[TASKMASTER_MERCENARY_MIMIC])
        .battlefield(P1, &[SERRA_ANGEL])
        .graveyard(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    advance_until(&s, |s| s.pending.is_some())
}

#[test]
fn taskmaster_copies_a_creature_until_your_next_turn() {
    let s = taskmaster_trigger();
    let task = s
        .find_on_battlefield(P0, &TASKMASTER_MERCENARY_MIMIC)
        .unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    let c = s.characteristics(task).unwrap();
    assert_eq!(c.name, "Taskmaster, Mercenary Mimic");
    assert!(c.is_legendary());
    assert_eq!(c.subtypes, vec!["Human", "Mercenary", "Villain"]);
    assert_eq!(s.power(task), Some(4));
    assert_eq!(s.toughness(task), Some(4));
    assert!(s.has_keyword(task, Keyword::Flying));
    assert!(s.has_keyword(task, Keyword::Vigilance));
    // Still a copy during P1's turn, back to himself on P0's next turn.
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    assert_eq!(s.power(task), Some(4));
    let s = advance_until(&s, |s| s.turn.number == 4 && s.turn.step == Step::Draw);
    assert_eq!(s.power(task), Some(3));
    assert!(!s.has_keyword(task, Keyword::Flying));
}

#[test]
fn taskmaster_copies_a_creature_card_in_a_graveyard_or_nothing() {
    let s = taskmaster_trigger();
    let task = s
        .find_on_battlefield(P0, &TASKMASTER_MERCENARY_MIMIC)
        .unwrap();
    let card = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let copied = resolve_top(&choose_targets(&s, P0, vec![Target::Object(card)]));
    assert_eq!(copied.power(task), Some(2));
    assert_eq!(copied.toughness(task), Some(2));
    let c = copied.characteristics(task).unwrap();
    assert_eq!(c.name, "Taskmaster, Mercenary Mimic");
    assert_eq!(c.subtypes, vec!["Human", "Mercenary", "Villain"]);
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(none.power(task), Some(3));
    assert_eq!(none.toughness(task), Some(5));
}

/// Thanos's power-up with all six mana; `choice` 0 picks odd, 1 even.
fn thanos_snaps(choice: usize) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[THANOS_THE_MAD_TITAN, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, LLANOWAR_ELVES])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let thanos = s.find_on_battlefield(P0, &THANOS_THE_MAD_TITAN).unwrap();
    let i = ability_index(&s, thanos, "Power-up");
    let s = resolve_top(&activate(&s, P0, thanos, i, vec![], Payment::from_pool()).unwrap());
    let s = option(&s, P0, choice);
    assert_eq!(s.power(thanos), Some(6));
    assert!(s.has_keyword(thanos, Keyword::Deathtouch));
    assert!(s.has_keyword(thanos, Keyword::Lifelink));
    s
}

#[test]
fn thanos_destroys_each_other_creature_with_odd_mana_value() {
    let s = thanos_snaps(0);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P1, &LLANOWAR_ELVES).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(
        s.find_on_battlefield(P0, &THANOS_THE_MAD_TITAN).is_some(),
        "other creatures (his mana value is odd)"
    );
}

#[test]
fn thanos_destroys_each_other_creature_with_even_mana_value() {
    let s = thanos_snaps(1);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_some());
}

/// Thor Odinson's two prowess instances each trigger.
#[test]
fn thor_odinson_has_prowess_twice() {
    let s = Scenario::new()
        .battlefield(P0, &[THOR_ODINSON])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let thor = s.find_on_battlefield(P0, &THOR_ODINSON).unwrap();
    assert!(s.has_keyword(thor, Keyword::Flying));
    assert!(s.has_keyword(thor, Keyword::Vigilance));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 3, "two prowess triggers above the Bolt");
    let s = resolve_all(&s);
    assert_eq!(s.power(thor), Some(6));
    assert_eq!(s.toughness(thor), Some(6));
}

/// U.S.Agent enters with a Sturdy Shield token attached to him.
#[test]
fn us_agent_enters_with_a_sturdy_shield() {
    let s = Scenario::new()
        .hand(P0, &[U_S_AGENT_JOHN_WALKER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &U_S_AGENT_JOHN_WALKER,
        vec![],
        Payment::from_pool(),
    ));
    let agent = s.find_on_battlefield(P0, &U_S_AGENT_JOHN_WALKER).unwrap();
    let shield = s
        .find_on_battlefield_named(P0, "Sturdy Shield")
        .expect("a Sturdy Shield token");
    assert_eq!(s.object(shield).unwrap().attached_to, Some(agent));
    assert_eq!(s.power(agent), Some(4));
    assert_eq!(s.toughness(agent), Some(4));
}

/// Vision Quest for X = `x`, P0 holding enough mana; the "library and/or
/// graveyard" choice is pending.
fn vision_quest(x: u32) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[VISION_QUEST])
        .library(P0, &[JUGGERNAUT, ISLAND])
        .graveyard(P0, &[A_I_M_SYNTHOIDS, BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, x)
        .build();
    resolve_top(&cast_x(
        &s,
        P0,
        &VISION_QUEST,
        vec![],
        x,
        Payment::from_pool(),
    ))
}

fn offered_cards(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a choice of cards, got {other:?}"),
    }
}

#[test]
fn vision_quest_finds_a_big_artifact_creature_with_haste() {
    let s = vision_quest(4);
    // Library only (the single zones come first).
    let s = option(&s, P0, 0);
    let juggernaut = s.player(P0).library[0];
    assert_eq!(offered_cards(&s), vec![juggernaut]);
    let s = choose(&s, P0, vec![juggernaut]);
    let jug = s.find_on_battlefield(P0, &JUGGERNAUT).unwrap();
    assert_eq!(
        s.object(jug).unwrap().counter(&CounterKind::PlusOnePlusOne),
        4
    );
    assert!(s.has_keyword(jug, Keyword::Haste), "X is 4 or greater");
}

#[test]
fn vision_quest_returns_a_small_artifact_creature_from_the_graveyard() {
    let s = vision_quest(2);
    // Library and graveyard both: only the Synthoids fit (not the
    // Juggernaut, mana value 4; not Bear Cub, no artifact).
    let s = option(&s, P0, 2);
    let synthoids = s.find_in_graveyard(P0, &A_I_M_SYNTHOIDS).unwrap();
    assert_eq!(offered_cards(&s), vec![synthoids]);
    let s = choose(&s, P0, vec![synthoids]);
    let bot = s.find_on_battlefield(P0, &A_I_M_SYNTHOIDS).unwrap();
    assert_eq!(
        s.object(bot).unwrap().counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert!(!s.has_keyword(bot, Keyword::Haste), "X is less than 4");
}

/// War Machine gives another creature you control +X/+0 at the beginning
/// of combat, X his power.
#[test]
fn war_machine_lends_his_power_at_the_beginning_of_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[WAR_MACHINE_LEGACY_OF_IRON, BEAR_CUB])
        .counters(
            P0,
            &WAR_MACHINE_LEGACY_OF_IRON,
            CounterKind::PlusOnePlusOne,
            1,
        )
        .build();
    let machine = s
        .find_on_battlefield(P0, &WAR_MACHINE_LEGACY_OF_IRON)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(machine, Keyword::Flying));
    let s = advance_until(&s, |s| s.pending.is_some());
    let himself = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(machine)],
        },
        &ApplyFlags::NONE,
    );
    assert!(himself.is_err(), "another target creature");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(2));
}

#[test]
fn winter_soldier_grows_with_each_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[WINTER_SOLDIER_ICY_ASSASSIN])
        .attached(
            P0,
            &CAPTAIN_AMERICAS_SHIELD,
            P0,
            &WINTER_SOLDIER_ICY_ASSASSIN,
        )
        .attached(P0, &IRON_MAN_ARMOR, P0, &WINTER_SOLDIER_ICY_ASSASSIN)
        .build();
    let soldier = s
        .find_on_battlefield(P0, &WINTER_SOLDIER_ICY_ASSASSIN)
        .unwrap();
    // 2 + 2 × 2 Equipment, + 2 from the Armor.
    assert_eq!(s.power(soldier), Some(8));
    assert!(s.has_keyword(soldier, Keyword::Menace));
    assert!(s.has_keyword(soldier, Keyword::Vigilance));
}

/// Winter Soldier returns from the graveyard with a finality counter; he
/// may take an Equipment you control (here from Bear Cub).
fn winter_soldier_returns() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CAPTAIN_AMERICAS_SHIELD, P0, &BEAR_CUB)
        .graveyard(P0, &[WINTER_SOLDIER_ICY_ASSASSIN])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let card = s
        .find_in_graveyard(P0, &WINTER_SOLDIER_ICY_ASSASSIN)
        .unwrap();
    let i = ability_index(&s, card, "{3}{W}{B}");
    resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap())
}

#[test]
fn winter_soldier_returns_with_finality_and_takes_an_equipment() {
    let s = winter_soldier_returns();
    let shield = s.find_on_battlefield(P0, &CAPTAIN_AMERICAS_SHIELD).unwrap();
    let s = choose(&s, P0, vec![shield]);
    let soldier = s
        .find_on_battlefield(P0, &WINTER_SOLDIER_ICY_ASSASSIN)
        .unwrap();
    assert_eq!(
        s.object(soldier).unwrap().counter(&CounterKind::finality()),
        1
    );
    assert_eq!(s.object(shield).unwrap().attached_to, Some(soldier));
    assert_eq!(s.power(soldier), Some(4));
}

#[test]
fn winter_soldier_may_return_without_an_equipment() {
    let s = winter_soldier_returns();
    let shield = s.find_on_battlefield(P0, &CAPTAIN_AMERICAS_SHIELD).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![]);
    let soldier = s
        .find_on_battlefield(P0, &WINTER_SOLDIER_ICY_ASSASSIN)
        .unwrap();
    assert_eq!(s.object(shield).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(soldier), Some(2));
}

/// Worlds Within Worlds: every creature is exiled, each player puts
/// creature cards from hand onto the battlefield (chosen in turn, put
/// there together, rule 101.4), the exiled cards go to their owners' hands
/// and the sorcery exiles itself.
#[test]
fn worlds_within_worlds_swaps_the_board_for_the_hands() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[WORLDS_WITHIN_WORLDS, LLANOWAR_ELVES])
        .hand(P1, &[VAMPIRE_NIGHTHAWK, ISLAND])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WORLDS_WITHIN_WORLDS,
        vec![],
        Payment::from_pool(),
    ));
    let elves = s.find_in_hand(P0, &LLANOWAR_ELVES).unwrap();
    let s = choose(&s, P0, vec![elves]);
    assert!(
        s.find_in_hand(P0, &LLANOWAR_ELVES).is_some(),
        "not before every player has chosen"
    );
    let hawk = s.find_in_hand(P1, &VAMPIRE_NIGHTHAWK).unwrap();
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a choice of cards, got {other:?}"),
    };
    assert_eq!(candidates, vec![hawk], "creature cards only");
    let s = choose(&s, P1, vec![hawk]);
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
    assert!(s.find_on_battlefield(P1, &VAMPIRE_NIGHTHAWK).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    exiled(&s, &WORLDS_WITHIN_WORLDS);
    assert!(s.exile.len() == 1, "only the sorcery stays in exile");
}

/// Chapter II is one instruction (rule 120.4d): the Saga deals its damage to
/// the creatures and the opponent at the same time, in one event.
#[test]
fn avengers_under_siege_chapter_two_deals_damage_at_once() {
    let s = saga_chapter(
        &AVENGERS_UNDER_SIEGE,
        1,
        Scenario::new().battlefield(P1, &[BEAR_CUB]),
    );
    let s = resolve_top(&s);
    let batches: Vec<i32> = s
        .history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::SourceDealtDamage {
                amount,
                combat: false,
                ..
            } => Some(*amount),
            _ => None,
        })
        .collect();
    assert_eq!(batches, vec![4]);
}

/// The Serpent Society's ward, paid with Vorinclex doubling the counters:
/// ten poison counters lose the game (704.5c).
#[test]
fn the_serpent_society_ward_with_doubled_counters() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[VORINCLEX_MONSTROUS_RAIDER])
        .battlefield(P1, &[THE_SERPENT_SOCIETY])
        .hand(P0, &[SHOCK])
        .build();
    let society = Target::Object(bf(&s, P1, &THE_SERPENT_SOCIETY));
    let s = resolve_top(&cast(&s, P0, &SHOCK, vec![society], Payment::from_pool()));
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).poison(), 10);
    assert!(s.is_finished());
}
