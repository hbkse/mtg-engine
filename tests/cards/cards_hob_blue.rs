//! Behaviour tests for the blue The Hobbit (HOB) cards: each test casts or
//! triggers the card and checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn bilbo_baggins_burglar_draws_a_card_as_he_enters() {
    // "When Bilbo Baggins enters, draw a card."
    let s = Scenario::new()
        .hand(P0, &[BILBO_BAGGINS_BURGLAR_TAKE_A_GLANCE])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BILBO_BAGGINS_BURGLAR_TAKE_A_GLANCE,
        vec![],
        Payment::from_pool(),
    ));
    let bilbo = s
        .find_on_battlefield(P0, &BILBO_BAGGINS_BURGLAR_TAKE_A_GLANCE)
        .expect("Bilbo entered");
    assert!(s.object(bilbo).unwrap().card.is_legendary());
    assert_eq!((s.power(bilbo), s.toughness(bilbo)), (Some(2), Some(1)));
    assert_eq!(s.stack.len(), 1, "the enters trigger");
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn take_a_glance_scries_two_then_bilbo_is_cast_from_exile() {
    // "Take a Glance {U}: Scry 2. (Then exile this card. You may cast the
    // creature later from exile.)"
    let s = Scenario::new()
        .hand(P0, &[BILBO_BAGGINS_BURGLAR_TAKE_A_GLANCE])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let card = s
        .find_in_hand(P0, &BILBO_BAGGINS_BURGLAR_TAKE_A_GLANCE)
        .unwrap();
    let forest = s.player(P0).library[0];
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { looked },
            ..
        }) => assert_eq!(looked.len(), 2),
        other => panic!("expected scry 2, got {other:?}"),
    }
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).library.last(), Some(&forest));
    let exiled = exiled(&s, &BILBO_BAGGINS_BURGLAR_TAKE_A_GLANCE);
    assert_eq!(s.object(exiled).unwrap().on_adventure, Some(P0));

    // Bilbo from exile: he enters and draws the Island left on top.
    let s = resolve_top(&cast_from(&s, P0, exiled, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &BILBO_BAGGINS_BURGLAR_TAKE_A_GLANCE)
            .is_some()
    );
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

// ----- Helpers --------------------------------------------------------------

/// Index (into `abilities_of`) of the source's `n`th activated ability.
fn activated_index(s: &GameState, source: ObjectId, n: usize) -> usize {
    s.abilities_of(source)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(_)))
        .nth(n)
        .map(|(i, _)| i)
        .expect("no such activated ability")
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

/// Declares `attackers` against player 1 and passes to the declare
/// blockers decision.
fn attack_to_blocks(s: &GameState, attackers: &[ObjectId]) -> GameState {
    advance_until(&attack(s, P0, attackers, P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn no_blocks(s: &GameState) -> GameState {
    apply(
        s,
        GameAction::declare_blockers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    )
    .unwrap()
}

fn block_rejected(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    apply(
        s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn tokens_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

// ----- Cards ----------------------------------------------------------------

#[test]
fn bilbo_luckwearer_cant_be_blocked_and_loots_on_combat_damage() {
    // "Bilbo can't be blocked. Whenever Bilbo deals combat damage to a
    // player, draw a card, then discard a card."
    let s = Scenario::new()
        .battlefield(P0, &[BILBO_LUCKWEARER_BURGLARS_PLOT])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FOREST])
        .library(P0, &[OPT])
        .step(Step::DeclareAttackers)
        .build();
    let bilbo = s
        .find_on_battlefield(P0, &BILBO_LUCKWEARER_BURGLARS_PLOT)
        .unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack_to_blocks(&s, &[bilbo]);
    assert!(block_rejected(&s, bear, bilbo));
    let s = resolve_top(&no_blocks(&s));
    assert_eq!(s.player(P1).life, 19);
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &OPT).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

#[test]
fn burglars_plot_exchanges_two_permanents_that_share_a_card_type() {
    // "Burglar's Plot {4}{U}: Exchange control of two target nonland
    // permanents that share a card type."
    let s = Scenario::new()
        .hand(P0, &[BILBO_LUCKWEARER_BURGLARS_PLOT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, WELL_WORN_SPATULA])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let card = s.find_in_hand(P0, &BILBO_LUCKWEARER_BURGLARS_PLOT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let spatula = s.find_on_battlefield(P1, &WELL_WORN_SPATULA).unwrap();
    // A creature and an artifact share no card type.
    assert!(
        cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bear), Target::Object(spatula)],
            Payment::from_pool(),
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bear), Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(angel).unwrap().controller, P0);
    assert_eq!(s.object(bear).unwrap().controller, P1);
    exiled(&s, &BILBO_LUCKWEARER_BURGLARS_PLOT);
}

#[test]
fn confusticate_and_bebother_counters_unless_its_controller_pays() {
    // "Choose one — • Counter target spell unless its controller pays {4}.
    // • Draw two cards, then discard a card."
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB, CONFUSTICATE_AND_BEBOTHER])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let bear = spell_at(&s, 0);
    let s = cast_mode(
        &s,
        P0,
        &CONFUSTICATE_AND_BEBOTHER,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());

    let s = Scenario::new()
        .hand(P0, &[CONFUSTICATE_AND_BEBOTHER, FOREST])
        .library(P0, &[OPT, THINK_TWICE])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &CONFUSTICATE_AND_BEBOTHER,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

#[test]
fn elrond_draws_once_each_turn_when_you_activate_a_creatures_ability() {
    // "Whenever you activate an ability of a creature, draw a card. This
    // ability triggers only once each turn."
    let s = Scenario::new()
        .battlefield(P0, &[ELROND_MOON_READER, SPECTRAL_SAILOR, GIANTS_BOULDER])
        .library(P0, &[OPT, FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 9)
        .build();
    let sailor = s.find_on_battlefield(P0, &SPECTRAL_SAILOR).unwrap();
    let boulder = s.find_on_battlefield(P0, &GIANTS_BOULDER).unwrap();
    // An artifact's ability doesn't count.
    let i = activated_index(&s, boulder, 0);
    let s = activate_for_mana(&s, P0, boulder, i, Payment::from_pool(), ManaType::Blue).unwrap();
    assert!(s.stack.is_empty());
    let i = activated_index(&s, sailor, 0);
    let s = activate(&s, P0, sailor, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "Elrond's trigger above the ability");
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    // Only once each turn.
    let s = activate(&s, P0, sailor, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn elrond_triggers_on_a_creatures_mana_ability() {
    // Mana abilities are activated too (rule 605.3a).
    let s = Scenario::new()
        .battlefield(P0, &[ELROND_MOON_READER, LLANOWAR_ELVES])
        .library(P0, &[OPT])
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = activate(&s, P0, elves, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &OPT).is_some());
}

#[test]
fn elrond_flickers_two_permanents_until_the_next_end_step() {
    // "{5}{U}{U}: Exile up to two other target nonland permanents you
    // control. Return those cards to the battlefield under their owner's
    // control at the beginning of the next end step."
    let s = Scenario::new()
        .battlefield(P0, &[ELROND_MOON_READER, BEAR_CUB, WELL_WORN_SPATULA])
        .library(P0, &[OPT])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .mana(P0, ManaType::Blue, 7)
        .step(Step::PostcombatMain)
        .build();
    let elrond = s.find_on_battlefield(P0, &ELROND_MOON_READER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let spatula = s.find_on_battlefield(P0, &WELL_WORN_SPATULA).unwrap();
    let i = activated_index(&s, elrond, 0);
    assert!(
        activate(
            &s,
            P0,
            elrond,
            i,
            vec![Target::Object(elrond)],
            Payment::from_pool()
        )
        .is_err(),
        "other permanents only"
    );
    // Elrond's own ability is a creature's: his first ability draws too.
    let s = resolve_all(
        &activate(
            &s,
            P0,
            elrond,
            i,
            vec![Target::Object(bear), Target::Object(spatula)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &OPT).is_some());
    assert_eq!(s.exile.len(), 2);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    // The Spatula's enters trigger.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let bear = s
        .find_on_battlefield(P0, &BEAR_CUB)
        .expect("the Bear is back");
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    assert!(s.find_on_battlefield(P0, &WELL_WORN_SPATULA).is_some());
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn elven_raft_steerer_taps_or_untaps_on_landfall() {
    // "Landfall — Whenever a land you control enters, choose one — • Tap
    // target creature an opponent controls. • Untap target creature you
    // control."
    let s = Scenario::new()
        .battlefield(P0, &[ELVEN_RAFT_STEERER])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[FOREST, ISLAND])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = play_land(&s, P0, &FOREST);
    let s = option(&s, P0, 0);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.object(angel).unwrap().tapped);

    let s = Scenario::new()
        .battlefield(P0, &[ELVEN_RAFT_STEERER])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[ISLAND])
        .build();
    let bear2 = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let _ = bear;
    let s = play_land(&s, P0, &ISLAND);
    let s = option(&s, P0, 1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear2)]));
    assert!(!s.object(bear2).unwrap().tapped);
}

#[test]
fn elvenkings_harper_makes_a_creature_unblockable() {
    // "{4}{U}: Target creature can't be blocked this turn."
    let s = Scenario::new()
        .battlefield(P0, &[ELVENKINGS_HARPER, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let harper = s.find_on_battlefield(P0, &ELVENKINGS_HARPER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            harper,
            0,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack_to_blocks(&s, &[bear]);
    assert!(block_rejected(&s, angel, bear));
}

#[test]
fn enchanted_rivers_grasp_taps_strips_counters_and_abilities() {
    // "When this Aura enters, tap enchanted creature and remove all counters
    // from it. Enchanted creature loses all abilities and doesn't untap
    // during its controller's untap step."
    let s = Scenario::new()
        .hand(P0, &[ENCHANTED_RIVERS_GRASP])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 2)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENCHANTED_RIVERS_GRASP,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    let s = resolve_top(&s);
    let o = s.object(angel).unwrap();
    assert!(o.tapped);
    assert_eq!(o.counter(&CounterKind::PlusOnePlusOne), 0);
    // Player 1's untap step leaves it tapped.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(angel).unwrap().tapped);
}

#[test]
fn fateful_discovery_draws_when_an_artifact_enters() {
    // "Whenever an artifact you control enters, draw a card."
    let s = Scenario::new()
        .battlefield(P0, &[FATEFUL_DISCOVERY])
        .hand(P0, &[WELL_WORN_SPATULA, BEAR_CUB])
        .library(P0, &[OPT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "not for a creature");
    let s = resolve_top(&cast(
        &s,
        P0,
        &WELL_WORN_SPATULA,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 2);
    let s = resolve_all(&s);
    assert!(s.find_in_hand(P0, &OPT).is_some());
}

/// Where `card` is among `player`'s hand and library, if it is.
fn in_hand_or_library(s: &GameState, player: PlayerId, card: &OracleId) -> bool {
    let p = s.player(player);
    p.hand
        .iter()
        .chain(p.library.iter())
        .any(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
}

#[test]
fn gandalf_wandering_wizard_goes_home_to_his_owner_who_draws_three() {
    // "Ward {3}. {6}: Gandalf's owner shuffles him into their library and
    // draws three cards." Player 0 controls player 1's Gandalf: player 1
    // shuffles him in and draws.
    let steal = CardDefinition::sorcery(OracleId::new("test-steal"), "Steal", "{0}").spell(
        vec![],
        Effect::GainControl {
            what: Objects::Matching(ObjectFilter::creature().opponent_controls()),
            player: PlayerRef::Controller,
            until_end_of_turn: false,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, steal)
        .battlefield(P1, &[GANDALF_WANDERING_WIZARD])
        .mana(P0, ManaType::Colorless, 6)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let gandalf = s
        .find_on_battlefield(P1, &GANDALF_WANDERING_WIZARD)
        .unwrap();
    let card = s.find_in_hand_named(P0, "Steal").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(s.object(gandalf).unwrap().controller, P0);
    assert_eq!(s.object(gandalf).unwrap().owner, P1);
    let i = activated_index(&s, gandalf, 0);
    let s = resolve_top(&activate(&s, P0, gandalf, i, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &GANDALF_WANDERING_WIZARD)
            .is_none()
    );
    assert!(in_hand_or_library(&s, P1, &GANDALF_WANDERING_WIZARD));
    assert!(!in_hand_or_library(&s, P0, &GANDALF_WANDERING_WIZARD));
    assert_eq!(s.player(P1).hand.len(), 3, "his owner draws three");
    assert_eq!(s.player(P1).library.len(), 3);
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P0).library.len(), 5);
}

#[test]
fn gandalf_wandering_wizard_has_ward_three() {
    // "Ward {3}": an opponent's Lightning Bolt at him is countered unless
    // they pay {3}.
    let s = Scenario::new()
        .battlefield(P0, &[GANDALF_WANDERING_WIZARD])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let gandalf = s
        .find_on_battlefield(P0, &GANDALF_WANDERING_WIZARD)
        .unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(gandalf)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "ward triggers");
}

#[test]
fn great_gilded_boat_recruits_whenever_you_attack() {
    // "Whenever you attack, recruit. Crew 2"
    let s = Scenario::new()
        .battlefield(P0, &[GREAT_GILDED_BOAT, BEAR_CUB])
        .hand(P0, &[OPT])
        .library(P0, &[FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    let opt = s.find_in_hand(P0, &OPT).unwrap();
    let s = choose(&s, P0, vec![opt]);
    assert_eq!(
        tokens_named(&s, P0, "Human Soldier Token"),
        1,
        "a nonland card was discarded"
    );
    assert!(s.find_in_hand(P0, &FOREST).is_some());

    // Crewed, it attacks as a 4/4.
    let s = Scenario::new()
        .battlefield(P0, &[GREAT_GILDED_BOAT, BEAR_CUB])
        .build();
    let boat = s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = activated_index(&s, boat, 0);
    let crew = Payment {
        additional: vec![AdditionalCost::Tap(vec![bear])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, boat, i, vec![], crew).unwrap());
    assert!(s.characteristics(boat).unwrap().is_creature());
    assert_eq!((s.power(boat), s.toughness(boat)), (Some(4), Some(4)));
}

#[test]
fn lakeshore_apothecary_grows_on_your_second_draw_each_turn() {
    // "Vigilance. Whenever you draw your second card each turn, put a +1/+1
    // counter on this creature."
    let s = Scenario::new()
        .battlefield(P0, &[LAKESHORE_APOTHECARY])
        .hand(P0, &[CHART_A_COURSE])
        .library(P0, &[OPT, FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let apothecary = s.find_on_battlefield(P0, &LAKESHORE_APOTHECARY).unwrap();
    let s = resolve_top(&cast(&s, P0, &CHART_A_COURSE, vec![], Payment::from_pool()));
    let opt = s.find_in_hand(P0, &OPT).unwrap();
    let s = choose(&s, P0, vec![opt]);
    let s = resolve_all(&s);
    assert_eq!(
        s.object(apothecary)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

#[test]
fn gone_fishing_blinks_two_of_your_creatures_and_lands() {
    // "Gone Fishing {3}{U}: Exile two target creatures and/or lands you
    // control, then return them to the battlefield under their owner's
    // control."
    let s = Scenario::new()
        .hand(P0, &[LAKE_TOWN_MARINERS_GONE_FISHING])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield_tapped(P0, &[FOREST])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let card = s
        .find_in_hand(P0, &LAKE_TOWN_MARINERS_GONE_FISHING)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bear), Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let bear = s
        .find_on_battlefield(P0, &BEAR_CUB)
        .expect("the Bear returned");
    let forest = s
        .find_on_battlefield(P0, &FOREST)
        .expect("the Forest returned");
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    assert!(!s.object(forest).unwrap().tapped);
    exiled(&s, &LAKE_TOWN_MARINERS_GONE_FISHING);
}

#[test]
fn long_lake_nuisance_recruits_as_it_enters() {
    // "Flying. When this creature enters, recruit." A land discarded makes
    // no token.
    let s = Scenario::new()
        .hand(P0, &[LONG_LAKE_NUISANCE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &LONG_LAKE_NUISANCE,
        vec![],
        Payment::from_pool(),
    )));
    // The Forest drawn is the only card in hand, so it's the one discarded.
    assert_eq!(tokens_named(&s, P0, "Human Soldier Token"), 0);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

#[test]
fn the_lord_of_the_eagles_costs_less_for_your_fliers_power() {
    // "This spell costs {X} less to cast, where X is the total power of
    // creatures you control with flying."
    let s = Scenario::new()
        .hand(P0, &[THE_LORD_OF_THE_EAGLES])
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_LORD_OF_THE_EAGLES,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &THE_LORD_OF_THE_EAGLES).is_some());

    let s = Scenario::new()
        .hand(P0, &[THE_LORD_OF_THE_EAGLES])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 5)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &THE_LORD_OF_THE_EAGLES,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn masters_councillors_grows_with_full_graveyards_and_mills_on_second_draw() {
    // "This creature gets +2/+0 for each graveyard with seven or more cards
    // in it. Whenever you draw your second card each turn, target player
    // mills three cards."
    let seven = [FOREST; 7];
    let s = Scenario::new()
        .battlefield(P0, &[MASTERS_COUNCILLORS])
        .graveyard(P0, &seven)
        .graveyard(P1, &seven)
        .build();
    let councillors = s.find_on_battlefield(P0, &MASTERS_COUNCILLORS).unwrap();
    assert_eq!(
        (s.power(councillors), s.toughness(councillors)),
        (Some(5), Some(3))
    );

    let s = Scenario::new()
        .battlefield(P0, &[MASTERS_COUNCILLORS])
        .graveyard(P1, &[FOREST; 6])
        .hand(P0, &[CHART_A_COURSE])
        .library(P0, &[OPT, ISLAND])
        .library(P1, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let councillors = s.find_on_battlefield(P0, &MASTERS_COUNCILLORS).unwrap();
    assert_eq!(s.power(councillors), Some(1));
    let s = resolve_top(&cast(&s, P0, &CHART_A_COURSE, vec![], Payment::from_pool()));
    let opt = s.find_in_hand(P0, &OPT).unwrap();
    let s = choose(&s, P0, vec![opt]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).graveyard.len(), 9);
    assert_eq!(s.power(councillors), Some(3));
}

#[test]
fn mirkwood_meditator_may_become_4_2_on_landfall() {
    // "Landfall — Whenever a land you control enters, you may have this
    // creature's base power and toughness become 4/2 until end of turn."
    let s = Scenario::new()
        .battlefield(P0, &[MIRKWOOD_MEDITATOR])
        .hand(P0, &[FOREST])
        .build();
    let meditator = s.find_on_battlefield(P0, &MIRKWOOD_MEDITATOR).unwrap();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    let s = option(&s, P0, 1);
    assert_eq!(
        (s.power(meditator), s.toughness(meditator)),
        (Some(4), Some(2))
    );
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(
        (s.power(meditator), s.toughness(meditator)),
        (Some(2), Some(4))
    );
}

#[test]
fn most_decrepit_old_bird_has_threshold() {
    // "Threshold — This creature gets +1/+1 as long as there are seven or
    // more cards in your graveyard."
    let s = Scenario::new()
        .battlefield(P0, &[MOST_DECREPIT_OLD_BIRD_SPEAK_SECRETS])
        .graveyard(P0, &[FOREST; 6])
        .build();
    let bird = s
        .find_on_battlefield(P0, &MOST_DECREPIT_OLD_BIRD_SPEAK_SECRETS)
        .unwrap();
    assert_eq!(s.power(bird), Some(1));
    let s = Scenario::new()
        .battlefield(P0, &[MOST_DECREPIT_OLD_BIRD_SPEAK_SECRETS])
        .graveyard(P0, &[FOREST; 7])
        .build();
    let bird = s
        .find_on_battlefield(P0, &MOST_DECREPIT_OLD_BIRD_SPEAK_SECRETS)
        .unwrap();
    assert_eq!((s.power(bird), s.toughness(bird)), (Some(2), Some(2)));
}

#[test]
fn speak_secrets_puts_a_milled_instant_or_sorcery_into_hand() {
    // "Speak Secrets {1}{U}: Mill four cards, then put an instant or sorcery
    // card from among them into your hand."
    let s = Scenario::new()
        .hand(P0, &[MOST_DECREPIT_OLD_BIRD_SPEAK_SECRETS])
        .library(P0, &[OPT, BEAR_CUB, THINK_TWICE, FOREST, ISLAND])
        .graveyard(P0, &[CANCEL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s
        .find_in_hand(P0, &MOST_DECREPIT_OLD_BIRD_SPEAK_SECRETS)
        .unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates.len(), 2, "Opt and Think Twice, not Cancel"),
        other => panic!("expected a choice, got {other:?}"),
    }
    let think = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let s = choose(&s, P0, vec![think]);
    assert!(s.find_in_hand(P0, &THINK_TWICE).is_some());
    assert!(s.find_in_graveyard(P0, &OPT).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn speak_secrets_with_no_instant_or_sorcery_milled_puts_nothing_in_hand() {
    let s = Scenario::new()
        .hand(P0, &[MOST_DECREPIT_OLD_BIRD_SPEAK_SECRETS])
        .library(P0, &[BEAR_CUB, FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s
        .find_in_hand(P0, &MOST_DECREPIT_OLD_BIRD_SPEAK_SECRETS)
        .unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.pending.is_none());
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 4);
}

#[test]
fn old_fat_spider_cant_see_me_protects_while_it_remains() {
    // "I — Target creature you control gains hexproof for as long as this
    // Saga remains on the battlefield. II — Prevent all damage that would
    // be dealt by up to one target creature for as long as this Saga
    // remains on the battlefield. III, IV — Draw a card."
    let s = Scenario::new()
        .hand(P0, &[OLD_FAT_SPIDER_CANT_SEE_ME])
        .library(P1, &[FOREST, FOREST])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OLD_FAT_SPIDER_CANT_SEE_ME,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.has_keyword(bear, Keyword::Hexproof));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(s.has_keyword(bear, Keyword::Hexproof), "not only this turn");

    // Chapter II on an attacker: it deals no damage while the Saga remains.
    let s = Scenario::new()
        .battlefield(P0, &[OLD_FAT_SPIDER_CANT_SEE_ME])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[OPT])
        .library(P1, &[FOREST, FOREST])
        .step(Step::Draw)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = apply(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![AttackDeclaration {
                attacker: angel,
                target: AttackTarget::Player(P0),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn old_fat_spider_cant_see_me_draws_on_chapters_three_and_four() {
    let s = Scenario::new()
        .battlefield(P0, &[OLD_FAT_SPIDER_CANT_SEE_ME])
        .counters(P0, &OLD_FAT_SPIDER_CANT_SEE_ME, CounterKind::lore(), 1)
        .library(P0, &[OPT, FOREST])
        .step(Step::Draw)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &OPT).is_some());
}

#[test]
fn plunder_the_trollshaws_draws_two_with_flashback() {
    // "Draw a card. If this spell was cast from a graveyard, draw two cards
    // instead. Flashback {3}{U}"
    let s = Scenario::new()
        .hand(P0, &[PLUNDER_THE_TROLLSHAWS])
        .library(P0, &[OPT, FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PLUNDER_THE_TROLLSHAWS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
    let card = s.find_in_graveyard(P0, &PLUNDER_THE_TROLLSHAWS).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    exiled(&s, &PLUNDER_THE_TROLLSHAWS);
}

#[test]
fn ravenhill_flock_grows_whenever_you_draw() {
    // "Whenever you draw a card, put a +1/+1 counter on this creature."
    let s = Scenario::new()
        .battlefield(P0, &[RAVENHILL_FLOCK])
        .hand(P0, &[THINK_TWICE])
        .library(P0, &[OPT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let flock = s.find_on_battlefield(P0, &RAVENHILL_FLOCK).unwrap();
    let s = resolve_all(&resolve_top(&cast(
        &s,
        P0,
        &THINK_TWICE,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!((s.power(flock), s.toughness(flock)), (Some(2), Some(3)));
}

#[test]
fn riddles_in_the_dark_lets_an_opponent_pick_the_pile_for_your_hand() {
    // "Look at the top four cards of your library and separate them into a
    // face-down pile and a face-up pile. An opponent chooses one of the
    // piles. Put that pile into your hand and the other into your
    // graveyard."
    let s = Scenario::new()
        .hand(P0, &[RIDDLES_IN_THE_DARK])
        .library(P0, &[OPT, FOREST, ISLAND, PLAINS, BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RIDDLES_IN_THE_DARK,
        vec![],
        Payment::from_pool(),
    ));
    let looked = match &s.pending {
        Some(Decision::EffectChoice {
            player: P0,
            choice:
                EffectChoice::SeparatePiles {
                    cards, chooser: P1, ..
                },
            ..
        }) => cards.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(looked.len(), 4);
    let s = choose(&s, P0, looked[..1].to_vec());
    // The ruling: the face-down pile need not be revealed; the face-up one is.
    assert!(
        !s.visible_to(looked[0], P1),
        "the face-down pile stays hidden"
    );
    assert!(s.visible_to(looked[1], P1), "the face-up pile is seen");
    let s = option(&s, P1, 0);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 4, "three cards and Riddles");
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn roll_roll_roll_roll_blinks_a_creature_until_the_end_step() {
    // "I, II, III, IV — Exile up to one target creature or land you control.
    // If you do, return it to the battlefield under its owner's control at
    // the beginning of the next end step."
    let s = Scenario::new()
        .hand(P0, &[ROLL_ROLL_ROLL_ROLL])
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROLL_ROLL_ROLL_ROLL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    exiled(&s, &BEAR_CUB);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let bear = s
        .find_on_battlefield(P0, &BEAR_CUB)
        .expect("the Bear returned");
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );

    // With no target, nothing is exiled and nothing returns.
    let s = Scenario::new()
        .hand(P0, &[ROLL_ROLL_ROLL_ROLL])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROLL_ROLL_ROLL_ROLL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_all(&s);
    assert!(s.delayed_triggers.is_empty());
}

#[test]
fn sound_the_trumpets_recruits_only_after_countering_a_cheap_spell() {
    // "Counter target spell. If that spell's mana value was 2 or less,
    // recruit."
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB, SOUND_THE_TRUMPETS])
        .library(P0, &[OPT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let bear = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOUND_THE_TRUMPETS,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    // Recruit: Opt is drawn and, the only card in hand, discarded.
    assert!(s.find_in_graveyard(P0, &OPT).is_some());
    assert_eq!(tokens_named(&s, P0, "Human Soldier Token"), 1);

    let s = Scenario::new()
        .hand(P0, &[SERRA_ANGEL, SOUND_THE_TRUMPETS])
        .library(P0, &[OPT])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool());
    let angel = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOUND_THE_TRUMPETS,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert!(s.pending.is_none());
    assert!(s.player(P0).hand.is_empty(), "no recruit");
}

#[test]
fn uncover_the_moon_letters_draws_the_mana_spent_then_discards_two() {
    // "Whenever you cast a noncreature spell, you may draw X cards, where X
    // is the amount of mana spent to cast that spell. If you do, discard two
    // cards."
    let s = Scenario::new()
        .battlefield(P0, &[UNCOVER_THE_MOON_LETTERS])
        .hand(P0, &[THINK_TWICE, FOREST])
        .library(P0, &[OPT, ISLAND, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &THINK_TWICE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 3, "the Forest and two cards");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let opt = s.find_in_hand(P0, &OPT).unwrap();
    let s = choose(&s, P0, vec![forest, opt]);
    assert_eq!(s.player(P0).hand.len(), 1);

    // Declined: nothing is drawn or discarded.
    let s = Scenario::new()
        .battlefield(P0, &[UNCOVER_THE_MOON_LETTERS])
        .hand(P0, &[THINK_TWICE, FOREST])
        .library(P0, &[OPT, ISLAND, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &THINK_TWICE, vec![], Payment::from_pool());
    let s = option(&resolve_top(&s), P0, 0);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn uneasy_partings_costs_less_against_an_attacker_and_owner_chooses_the_end() {
    // "This spell costs {1} less to cast if it targets an attacking nontoken
    // creature. Target creature's owner puts it on their choice of the top
    // or bottom of their library."
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .hand(P0, &[UNEASY_PARTINGS])
        .library(P0, &[OPT])
        .mana(P0, ManaType::Blue, 3)
        .step(Step::DeclareAttackers)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    assert!(
        try_cast(
            &s,
            P0,
            &UNEASY_PARTINGS,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "full price for a creature that isn't attacking"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNEASY_PARTINGS,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Bear Cub");
}

#[test]
fn wizards_staff_grants_prowess_that_triggers_twice() {
    // "Equipped creature has prowess. If a triggered ability of equipped
    // creature triggers, that ability triggers an additional time."
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &WIZARDS_STAFF, P0, &BEAR_CUB)
        .hand(P0, &[THINK_TWICE])
        .library(P0, &[OPT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(&s, P0, &THINK_TWICE, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 3, "the spell and two prowess triggers");
    let s = resolve_all(&s);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
}

#[test]
fn wizards_staff_equips_a_wizard_for_less() {
    // "Equip Wizard {1}. Equip {3}"
    let wizard = CardDefinition::creature(
        OracleId::new("test-wizard"),
        "Test Wizard",
        "{U}",
        &["Human", "Wizard"],
        1,
        1,
    );
    let s = Scenario::new()
        .battlefield(P0, &[WIZARDS_STAFF, BEAR_CUB])
        .permanent(P0, wizard)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let staff = s.find_on_battlefield(P0, &WIZARDS_STAFF).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wizard = s.find_on_battlefield_named(P0, "Test Wizard").unwrap();
    let quality = s
        .abilities_of(staff)
        .iter()
        .position(|a| matches!(a, Ability::EquipQuality { .. }))
        .unwrap();
    assert!(
        activate(
            &s,
            P0,
            staff,
            quality,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            staff,
            quality,
            vec![Target::Object(wizard)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(staff).unwrap().attached_to, Some(wizard));
}

// ----- Bilbo, Thief in the Night ---------------------------------------------

/// "Spells you cast from anywhere other than your hand cost {1} less to
/// cast": not from the hand, but a flashback from the graveyard.
#[test]
fn bilbo_thief_in_the_night_discounts_spells_not_cast_from_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[BILBO_THIEF_IN_THE_NIGHT, ISLAND, ISLAND])
        .hand(P0, &[THINK_TWICE])
        .graveyard(P0, &[THINK_TWICE])
        .library(P0, &[ISLAND; 3])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    // Think Twice ({1}{U}) from hand still costs two.
    assert!(try_cast(&s, P0, &THINK_TWICE, vec![], Payment::tap(&islands[..1])).is_err());
    // Its flashback {2}{U} costs {1}{U}.
    let think = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let s = cast_from(
        &s,
        P0,
        think,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::tap(&islands)
        },
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1);
}

/// "Whenever Bilbo attacks, you may cast an artifact, instant, or sorcery
/// spell from your graveyard. If an instant or sorcery spell cast this way
/// would be put into your graveyard, exile it instead." Cast this way, it
/// costs {1} less (not from the hand).
#[test]
fn bilbo_thief_in_the_night_casts_an_instant_from_the_graveyard_and_exiles_it() {
    let s = Scenario::new()
        .battlefield(P0, &[BILBO_THIEF_IN_THE_NIGHT, ISLAND])
        .graveyard(P0, &[THINK_TWICE])
        .library(P0, &[FOREST; 3])
        .step(Step::DeclareAttackers)
        .build();
    let bilbo = s
        .find_on_battlefield(P0, &BILBO_THIEF_IN_THE_NIGHT)
        .unwrap();
    let island = s.find_all_on_battlefield(P0, &ISLAND);
    let think = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let s = resolve_top(&attack(&s, P0, &[bilbo], P1));
    // {1}{U} less {1}: one Island.
    let s = resolve_top(&cast_from(&s, P0, think, vec![], Payment::tap(&island)).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
    assert!(s.find_in_graveyard(P0, &THINK_TWICE).is_none());
    exiled(&s, &THINK_TWICE);
}

/// An artifact cast this way enters the battlefield ({1} less: free).
#[test]
fn bilbo_thief_in_the_night_casts_an_artifact_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[BILBO_THIEF_IN_THE_NIGHT])
        .graveyard(P0, &[GOBLIN_FIREBOMB])
        .step(Step::DeclareAttackers)
        .build();
    let bilbo = s
        .find_on_battlefield(P0, &BILBO_THIEF_IN_THE_NIGHT)
        .unwrap();
    let bomb = s.find_in_graveyard(P0, &GOBLIN_FIREBOMB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[bilbo], P1));
    let s = resolve_top(&cast_from(&s, P0, bomb, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield(P0, &GOBLIN_FIREBOMB).is_some());
}

/// Choosing nothing casts nothing.
#[test]
fn bilbo_thief_in_the_night_may_cast_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[BILBO_THIEF_IN_THE_NIGHT])
        .graveyard(P0, &[GOBLIN_FIREBOMB])
        .step(Step::DeclareAttackers)
        .build();
    let bilbo = s
        .find_on_battlefield(P0, &BILBO_THIEF_IN_THE_NIGHT)
        .unwrap();
    let s = resolve_top(&attack(&s, P0, &[bilbo], P1));
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &GOBLIN_FIREBOMB).is_some());
}

/// Rules 608.2g / 601.3: which spell, or none, is one choice, and it's the
/// spell that has to be an artifact, instant or sorcery: a creature card's
/// instant Adventure may be cast, and the creature may not.
#[test]
fn bilbo_thief_in_the_night_offers_every_spell_at_once() {
    let s = Scenario::new()
        .battlefield(P0, &[BILBO_THIEF_IN_THE_NIGHT])
        .graveyard(
            P0,
            &[
                SHOCK,
                BONECRUSHER_GIANT_STOMP,
                GRIZZLY_BEARS,
                ISLAND,
                GOBLIN_FIREBOMB,
            ],
        )
        .mana(P0, ManaType::Red, 3)
        .step(Step::DeclareAttackers)
        .build();
    let bilbo = s
        .find_on_battlefield(P0, &BILBO_THIEF_IN_THE_NIGHT)
        .unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let giant = s.find_in_graveyard(P0, &BONECRUSHER_GIANT_STOMP).unwrap();
    let bomb = s.find_in_graveyard(P0, &GOBLIN_FIREBOMB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[bilbo], P1));
    assert_eq!(castable_now(&s), [shock, giant, bomb]);
    assert!(cast_from(&s, P0, giant, vec![], Payment::from_pool()).is_err());
    let at = vec![Target::Player(P1)];
    let s = cast_adventure(&s, P0, giant, at, Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

/// "If an instant or sorcery spell cast this way ...": an artifact spell
/// cast this way and countered goes to the graveyard.
#[test]
fn bilbo_thief_in_the_night_doesnt_exile_a_countered_artifact() {
    for (card, in_exile) in [(GOBLIN_FIREBOMB, 0), (THINK_TWICE, 1)] {
        let s = Scenario::new()
            .battlefield(P0, &[BILBO_THIEF_IN_THE_NIGHT])
            .graveyard(P0, std::slice::from_ref(&card))
            .hand(P1, &[COUNTERSPELL])
            .mana(P0, ManaType::Blue, 1)
            .mana(P1, ManaType::Blue, 2)
            .step(Step::DeclareAttackers)
            .build();
        let bilbo = s
            .find_on_battlefield(P0, &BILBO_THIEF_IN_THE_NIGHT)
            .unwrap();
        let id = s.find_in_graveyard(P0, &card).unwrap();
        let s = resolve_top(&attack(&s, P0, &[bilbo], P1));
        let s = cast_from(&s, P0, id, vec![], Payment::from_pool()).unwrap();
        let spell = Target::Object(spell_at(&s, 0));
        let s = act(&s, GameAction::pass(P0));
        let s = cast(&s, P1, &COUNTERSPELL, vec![spell], Payment::from_pool());
        let s = resolve_top(&s);
        assert_eq!(s.exile.len(), in_exile);
        assert_eq!(s.player(P0).graveyard.len(), 1 - in_exile);
    }
}

// ----- Thranduil's Decree ----------------------------------------------------

/// "Counter target spell. If a permanent spell is countered this way,
/// exile it instead of putting it into its owner's graveyard. You may cast
/// that card without paying its mana cost for as long as it remains
/// exiled."
#[test]
fn thranduils_decree_exiles_a_countered_permanent_spell_for_you_to_cast() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[BEAR_CUB])
        .mana(P1, ManaType::Green, 2)
        .hand(P0, &[THRANDUILS_DECREE])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let bear_spell = spell_at(&s, 0);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THRANDUILS_DECREE,
        vec![Target::Object(bear_spell)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
    let bear = exiled(&s, &BEAR_CUB);
    let permission = s
        .play_permissions
        .iter()
        .find(|p| p.card == bear)
        .expect("may cast it");
    assert_eq!(permission.player, P0);
    assert!(permission.free);
}

/// A countered permanent card cast this way, for free, on your turn.
#[test]
fn thranduils_decree_lets_you_cast_the_exiled_card_for_free() {
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB, THRANDUILS_DECREE])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let bear_spell = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &THRANDUILS_DECREE,
        vec![Target::Object(bear_spell)],
        Payment::from_pool(),
    ));
    let bear = exiled(&s, &BEAR_CUB);
    let s = resolve_top(&cast_from(&s, P0, bear, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// A nonpermanent spell countered this way goes to the graveyard, and
/// can't be cast from there.
#[test]
fn thranduils_decree_puts_a_countered_instant_into_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, THRANDUILS_DECREE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt_spell = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &THRANDUILS_DECREE,
        vec![Target::Object(bolt_spell)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 20);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(s.play_permissions.iter().all(|p| p.card != bolt));
}
