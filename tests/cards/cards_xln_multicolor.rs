//! Behaviour tests for Ixalan (XLN) multicolored cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn treasure() -> CardDefinition {
    mtg_engine::cards::tokens::token(&mtg_engine::cards::token_ids::TREASURE).unwrap()
}

fn choose_targets_refused(s: &GameState, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn to_blockers(s: &GameState, attackers: &[ObjectId]) -> GameState {
    advance_until(&attack(s, P0, attackers, P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn block_with(s: &GameState, blocks: &[(ObjectId, ObjectId)]) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::declare_blockers(
            P1,
            blocks
                .iter()
                .map(|&(blocker, attacker)| BlockDeclaration { blocker, attacker })
                .collect(),
        )
        .build(),
        &ApplyFlags::NONE,
    )
}

/// Sky Terror and Belligerent Brontodon's numbers.
#[test]
fn xln_multicolor_simple_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SKY_TERROR, BELLIGERENT_BRONTODON, RAGING_SWORDTOOTH])
        .build();
    let terror = s.find_on_battlefield(P0, &SKY_TERROR).unwrap();
    assert!(s.has_keyword(terror, Keyword::Flying));
    assert!(s.has_keyword(terror, Keyword::Menace));
    let b = s.find_on_battlefield(P0, &BELLIGERENT_BRONTODON).unwrap();
    assert_eq!((s.power(b), s.toughness(b)), (Some(4), Some(6)));
    let sword = s.find_on_battlefield(P0, &RAGING_SWORDTOOTH).unwrap();
    assert!(s.has_keyword(sword, Keyword::Trample));
}

/// Belligerent Brontodon: your creatures deal combat damage equal to their
/// toughness.
#[test]
fn belligerent_brontodon_assigns_toughness() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BELLIGERENT_BRONTODON, LOOMING_ALTISAUR])
        .build();
    let altisaur = s.find_on_battlefield(P0, &LOOMING_ALTISAUR).unwrap();
    let s = advance_until(&attack(&s, P0, &[altisaur], P1), |s| {
        s.turn.step == Step::EndOfCombat
    });
    assert_eq!(s.player(P1).life, 13, "7 toughness, not 1 power");
}

/// Call to the Feast: three lifelink Vampires.
#[test]
fn call_to_the_feast_makes_three_vampires() {
    let s = Scenario::new()
        .hand(P0, &[CALL_TO_THE_FEAST])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CALL_TO_THE_FEAST,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Vampire Token"), 3);
}

/// Deadeye Plunderers: +1/+1 per artifact you control; makes Treasures.
#[test]
fn deadeye_plunderers_count_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[DEADEYE_PLUNDERERS])
        .permanent(P0, treasure())
        .permanent(P0, treasure())
        .permanent(P1, treasure())
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let p = s.find_on_battlefield(P0, &DEADEYE_PLUNDERERS).unwrap();
    assert_eq!((s.power(p), s.toughness(p)), (Some(5), Some(5)));
    let i = ability_index(&s, p, "Create a Treasure");
    let s = resolve_top(&activate(&s, P0, p, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(p), Some(6));
}

/// Dire Fleet Captain: +1/+1 for each other attacking Pirate.
#[test]
fn dire_fleet_captain_grows_with_pirates() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                DIRE_FLEET_CAPTAIN,
                SAILOR_OF_MEANS,
                DIRE_FLEET_HOARDER,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let captain = s.find_on_battlefield(P0, &DIRE_FLEET_CAPTAIN).unwrap();
    let sailor = s.find_on_battlefield(P0, &SAILOR_OF_MEANS).unwrap();
    let hoarder = s.find_on_battlefield(P0, &DIRE_FLEET_HOARDER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&attack(&s, P0, &[captain, sailor, hoarder, bears], P1));
    assert_eq!((s.power(captain), s.toughness(captain)), (Some(4), Some(4)));
    let alone = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DIRE_FLEET_CAPTAIN, GRIZZLY_BEARS])
        .build();
    let captain = alone.find_on_battlefield(P0, &DIRE_FLEET_CAPTAIN).unwrap();
    let bears = alone.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let alone = resolve_top(&attack(&alone, P0, &[captain, bears], P1));
    assert_eq!(alone.power(captain), Some(2));
}

/// Hostage Taker: exiles another creature or artifact and lets you cast it
/// with any mana; if Taker leaves first, the card returns.
#[test]
fn hostage_taker_steals_a_spell() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .hand(P0, &[HOSTAGE_TAKER])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Black, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(&s, P0, &HOSTAGE_TAKER, vec![], Payment::from_pool()));
    let taker = s.find_on_battlefield(P0, &HOSTAGE_TAKER).unwrap();
    assert!(
        choose_targets_refused(&s, vec![Target::Object(taker)]),
        "another"
    );
    assert!(choose_targets_refused(&s, vec![Target::Object(forest)]));
    let bound = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(bound.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let card = exiled(&bound, &HILL_GIANT);
    // Cast with mana of any type: blue pays for the red creature.
    let cast_state =
        resolve_top(&cast_from(&bound, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(cast_state.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Hostage Taker leaving returns the card if it's still exiled.
#[test]
fn hostage_taker_leaving_returns_the_card() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[HOSTAGE_TAKER])
        .hand(P1, &[MURDER])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 2)
        .mana(P1, ManaType::Black, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(&s, P0, &HOSTAGE_TAKER, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let taker = s.find_on_battlefield(P0, &HOSTAGE_TAKER).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(taker)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Huatli, Warrior Poet: life from the greatest power; a trampling
/// Dinosaur; -X divides damage and stops the damaged creatures blocking.
#[test]
fn huatli_warrior_poet_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[HUATLI_WARRIOR_POET, HILL_GIANT])
        .build();
    let h = s.find_on_battlefield(P0, &HUATLI_WARRIOR_POET).unwrap();
    let plus = ability_index(&s, h, "greatest power");
    let gained = resolve_top(&activate(&s, P0, h, plus, vec![], Payment::default()).unwrap());
    assert_eq!(gained.player(P0).life, 23);
    let zero = ability_index(&s, h, "Dinosaur creature token");
    let made = resolve_top(&activate(&s, P0, h, zero, vec![], Payment::default()).unwrap());
    let dino = made
        .find_on_battlefield_named(P0, "Dinosaur Token")
        .unwrap();
    assert!(made.has_keyword(dino, Keyword::Trample));
}

/// Huatli, Warrior Poet's -X: damage divided among creatures; the ones
/// dealt damage can't block this turn.
#[test]
fn huatli_warrior_poet_minus_x_stops_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[HUATLI_WARRIOR_POET, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
        .build();
    let h = s.find_on_battlefield(P0, &HUATLI_WARRIOR_POET).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, h, "divided as you choose");
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            h,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
            1,
        )
        .unwrap(),
    );
    assert_eq!(s.object(giant).unwrap().damage, 1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let b = to_blockers(&s, &[bears]);
    assert!(
        block_with(&b, &[(giant, bears)]).is_err(),
        "damaged: can't block"
    );
    assert!(block_with(&b, &[(lions, bears)]).is_ok(), "undamaged can");
}

/// Marauding Looter: with raid, loot at end step.
#[test]
fn marauding_looter_loots_after_an_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MARAUDING_LOOTER, GRIZZLY_BEARS])
        .hand(P0, &[ISLAND])
        .library(P0, &[FOREST])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&attack(&s, P0, &[bears], P1), |s| {
        s.turn.step == Step::End && s.priority.is_some() && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Raging Swordtooth: 1 damage to each other creature as it enters.
#[test]
fn raging_swordtooth_pings_everything_else() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[RAGING_SWORDTOOTH])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &RAGING_SWORDTOOTH,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.object(bears).unwrap().damage, 1);
    assert_eq!(s.object(giant).unwrap().damage, 1);
    let sword = s.find_on_battlefield(P0, &RAGING_SWORDTOOTH).unwrap();
    assert_eq!(s.object(sword).unwrap().damage, 0, "other creatures only");
}

/// Regisaur Alpha: a trampling Dinosaur token and haste for other
/// Dinosaurs.
#[test]
fn regisaur_alpha_gives_haste_and_makes_a_dinosaur() {
    let s = Scenario::new()
        .battlefield(P0, &[RAPTOR_COMPANION])
        .battlefield(P1, &[SHINING_AEROSAUR])
        .hand(P0, &[REGISAUR_ALPHA])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let raptor = s.find_on_battlefield(P0, &RAPTOR_COMPANION).unwrap();
    let theirs = s.find_on_battlefield(P1, &SHINING_AEROSAUR).unwrap();
    assert!(!s.has_keyword(raptor, Keyword::Haste));
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &REGISAUR_ALPHA,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.has_keyword(raptor, Keyword::Haste));
    assert!(!s.has_keyword(theirs, Keyword::Haste));
    let alpha = s.find_on_battlefield(P0, &REGISAUR_ALPHA).unwrap();
    assert!(
        !s.has_keyword(alpha, Keyword::Haste),
        "other Dinosaurs only"
    );
    let token = s.find_on_battlefield_named(P0, "Dinosaur Token").unwrap();
    assert!(s.has_keyword(token, Keyword::Haste));
    assert!(s.has_keyword(token, Keyword::Trample));
}

/// Shapers of Nature: pump with counters, and cash a counter in for a card.
#[test]
fn shapers_of_nature_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[SHAPERS_OF_NATURE, GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let shapers = s.find_on_battlefield(P0, &SHAPERS_OF_NATURE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let grow = ability_index(&s, shapers, "Put a +1/+1 counter");
    let draw = ability_index(&s, shapers, "Draw a card");
    assert!(
        activate(&s, P0, shapers, draw, vec![], Payment::from_pool()).is_err(),
        "no counter to remove yet"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            shapers,
            grow,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(3));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            shapers,
            draw,
            vec![],
            Payment {
                additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
                    bears,
                    CounterKind::PlusOnePlusOne,
                    1,
                )])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.power(bears), Some(2));
}

/// Tishana, Voice of Thunder: P/T equal to your hand; draws for each
/// creature as it enters.
#[test]
fn tishana_voice_of_thunder_counts_cards_in_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[TISHANA_VOICE_OF_THUNDER, FOREST])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &TISHANA_VOICE_OF_THUNDER,
        vec![],
        Payment::from_pool(),
    )));
    let t = s
        .find_on_battlefield(P0, &TISHANA_VOICE_OF_THUNDER)
        .unwrap();
    // Two creatures (Bears and itself): Forest plus two drawn cards.
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!((s.power(t), s.toughness(t)), (Some(3), Some(3)));
}

/// Vona: vigilance, lifelink; pays 7 life to destroy a nonland permanent,
/// only on your turn.
#[test]
fn vona_destroys_for_seven_life_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[VONA_BUTCHER_OF_MAGAN])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .build();
    let vona = s.find_on_battlefield(P0, &VONA_BUTCHER_OF_MAGAN).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(s.has_keyword(vona, Keyword::Vigilance));
    assert!(s.has_keyword(vona, Keyword::Lifelink));
    let i = ability_index(&s, vona, "Destroy target nonland");
    assert!(
        activate(
            &s,
            P0,
            vona,
            i,
            vec![Target::Object(forest)],
            Payment::default()
        )
        .is_err(),
        "nonland only"
    );
    let done = resolve_top(
        &activate(
            &s,
            P0,
            vona,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(done.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(done.player(P0).life, 13);

    let theirs = Scenario::new()
        .battlefield(P0, &[VONA_BUTCHER_OF_MAGAN])
        .battlefield(P1, &[HILL_GIANT])
        .active_player(P1)
        .build();
    let vona = theirs
        .find_on_battlefield(P0, &VONA_BUTCHER_OF_MAGAN)
        .unwrap();
    let giant = theirs.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let theirs = act(&theirs, GameAction::pass(P1));
    assert!(
        activate(
            &theirs,
            P0,
            vona,
            i,
            vec![Target::Object(giant)],
            Payment::default()
        )
        .is_err(),
        "only during your turn"
    );
}

/// Vraska, Relic Seeker: Pirate token, destroy + Treasure, and a life total
/// of 1.
#[test]
fn vraska_relic_seeker_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[VRASKA_RELIC_SEEKER])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let v = s.find_on_battlefield(P0, &VRASKA_RELIC_SEEKER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let plus = ability_index(&s, v, "Pirate creature token");
    let made = resolve_top(&activate(&s, P0, v, plus, vec![], Payment::default()).unwrap());
    let pirate = made.find_on_battlefield_named(P0, "Pirate Token").unwrap();
    assert!(made.has_keyword(pirate, Keyword::Menace));
    let minus = ability_index(&s, v, "Destroy target artifact");
    let killed = resolve_top(
        &activate(
            &s,
            P0,
            v,
            minus,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(killed.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(count_named(&killed, P0, "Treasure Token"), 1);

    let big = Scenario::new()
        .battlefield(P0, &[VRASKA_RELIC_SEEKER])
        .counters(P0, &VRASKA_RELIC_SEEKER, CounterKind::Loyalty, 4)
        .build();
    let v = big.find_on_battlefield(P0, &VRASKA_RELIC_SEEKER).unwrap();
    let ult = ability_index(&big, v, "life total becomes 1");
    let done = resolve_top(
        &activate(
            &big,
            P0,
            v,
            ult,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(done.player(P1).life, 1);
}

/// Huatli, Dinosaur Knight: counters, a one-sided fight, and a team pump.
#[test]
fn huatli_dinosaur_knight_abilities() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[HUATLI_DINOSAUR_KNIGHT, RAPTOR_COMPANION, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &HUATLI_DINOSAUR_KNIGHT, CounterKind::Loyalty, 2)
        .build();
    let h = s.find_on_battlefield(P0, &HUATLI_DINOSAUR_KNIGHT).unwrap();
    let raptor = s.find_on_battlefield(P0, &RAPTOR_COMPANION).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let plus = ability_index(&s, h, "two +1/+1 counters");
    assert!(
        activate(
            &s,
            P0,
            h,
            plus,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err(),
        "a Dinosaur"
    );
    let grown = resolve_top(
        &activate(
            &s,
            P0,
            h,
            plus,
            vec![Target::Object(raptor)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(grown.power(raptor), Some(5));
    let minus = ability_index(&s, h, "deals damage equal to its power");
    let shot = resolve_top(
        &activate(
            &s,
            P0,
            h,
            minus,
            vec![Target::Object(raptor), Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(shot.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(shot.object(raptor).unwrap().damage, 0, "one-sided");

    let ult_state = Scenario::new()
        .battlefield(
            P0,
            &[HUATLI_DINOSAUR_KNIGHT, RAPTOR_COMPANION, GRIZZLY_BEARS],
        )
        .counters(P0, &HUATLI_DINOSAUR_KNIGHT, CounterKind::Loyalty, 2)
        .build();
    let h = ult_state
        .find_on_battlefield(P0, &HUATLI_DINOSAUR_KNIGHT)
        .unwrap();
    let raptor = ult_state
        .find_on_battlefield(P0, &RAPTOR_COMPANION)
        .unwrap();
    let bears = ult_state.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let ult = ability_index(&ult_state, h, "get +4/+4");
    let done = resolve_top(&activate(&ult_state, P0, h, ult, vec![], Payment::default()).unwrap());
    assert_eq!(done.power(raptor), Some(7));
    assert_eq!(done.power(bears), Some(2));
}

/// Sun-Blessed Mount: may find Huatli, Dinosaur Knight in your library or
/// graveyard.
#[test]
fn sun_blessed_mount_finds_huatli() {
    let s = Scenario::new()
        .hand(P0, &[SUN_BLESSED_MOUNT])
        .library(P0, &[FOREST, HUATLI_DINOSAUR_KNIGHT])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SUN_BLESSED_MOUNT,
        vec![],
        Payment::from_pool(),
    )));
    let yes = option(&s, P0, 1);
    let yes = option(&yes, P0, 0);
    let huatli = find_in_library(&yes, P0, &HUATLI_DINOSAUR_KNIGHT).unwrap();
    let yes = choose(&yes, P0, vec![huatli]);
    assert!(yes.find_in_hand(P0, &HUATLI_DINOSAUR_KNIGHT).is_some());
    let no = option(&s, P0, 0);
    assert!(no.find_in_hand(P0, &HUATLI_DINOSAUR_KNIGHT).is_none());
}

/// Admiral Beckett Brass: other Pirates get +1/+1; at its controller's end
/// step it takes a nonland permanent of a player three Pirates dealt combat
/// damage to this turn.
#[test]
fn admiral_beckett_brass_takes_a_permanent_after_three_pirates_connect() {
    let pirate = |n: &str| CardDefinition::creature(OracleId::new(n), n, "{0}", &["Pirate"], 1, 1);
    let s = Scenario::new()
        .battlefield(P0, &[ADMIRAL_BECKETT_BRASS])
        .permanent(P0, pirate("Test Pirate A"))
        .permanent(P0, pirate("Test Pirate B"))
        .battlefield(P1, &[LLANOWAR_ELVES])
        .build();
    let a = s.find_on_battlefield_named(P0, "Test Pirate A").unwrap();
    assert_eq!(s.power(a), Some(2), "+1/+1 for another Pirate");
    let attackers: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().controller == P0)
        .collect();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &attackers, P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End
            && (!s.stack.is_empty() || matches!(s.pending, Some(Decision::TriggerTargets { .. })))
    });
    assert_eq!(s.player(P1).life, 20 - 3 - 2 - 2);
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(elves)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.object(elves).unwrap().controller, P0);
}

/// Admiral Beckett Brass: a Pirate with double strike deals combat damage
/// twice but is still one Pirate, so two Pirates don't reach three.
#[test]
fn admiral_beckett_brass_counts_a_double_striker_once() {
    let pirate = |n: &str| CardDefinition::creature(OracleId::new(n), n, "{0}", &["Pirate"], 1, 1);
    let s = Scenario::new()
        .battlefield(P0, &[ADMIRAL_BECKETT_BRASS])
        .permanent(
            P0,
            pirate("Test Pirate A").with_keywords(&[Keyword::DoubleStrike]),
        )
        .battlefield(P1, &[LLANOWAR_ELVES])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let attackers: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().controller == P0)
        .collect();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &attackers, P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    // Beckett 3 + Pirate A 2 (1 + the +1/+1) twice.
    assert_eq!(s.player(P1).life, 20 - 3 - 2 - 2);
    assert!(
        s.stack.is_empty() && s.pending.is_none(),
        "only two Pirates"
    );
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    assert_eq!(s.object(elves).unwrap().controller, P1);
}
