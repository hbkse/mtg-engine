//! Behaviour tests for Ixalan (XLN) black cards.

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

fn sacrificing(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    }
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

/// Queen's Bay Soldier, Skittering Heartstopper and Blight Keeper: numbers
/// and keywords.
#[test]
fn xln_black_simple_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                QUEENS_BAY_SOLDIER,
                SKITTERING_HEARTSTOPPER,
                BLIGHT_KEEPER,
                BLOODCRAZED_PALADIN,
                DIRE_FLEET_RAVAGER,
                DEATHLESS_ANCIENT,
                QUEENS_AGENT,
            ],
        )
        .build();
    let id = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    let soldier = id(&QUEENS_BAY_SOLDIER);
    assert_eq!((s.power(soldier), s.toughness(soldier)), (Some(2), Some(2)));
    let heart = id(&SKITTERING_HEARTSTOPPER);
    assert_eq!((s.power(heart), s.toughness(heart)), (Some(1), Some(2)));
    assert!(s.has_keyword(id(&BLIGHT_KEEPER), Keyword::Flying));
    assert!(s.has_keyword(id(&BLOODCRAZED_PALADIN), Keyword::Flash));
    let ravager = id(&DIRE_FLEET_RAVAGER);
    assert!(s.has_keyword(ravager, Keyword::Menace));
    assert!(s.has_keyword(ravager, Keyword::Deathtouch));
    assert!(s.has_keyword(id(&DEATHLESS_ANCIENT), Keyword::Flying));
    assert!(s.has_keyword(id(&QUEENS_AGENT), Keyword::Lifelink));
}

/// Skittering Heartstopper: {B} gives deathtouch.
#[test]
fn skittering_heartstopper_gains_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[SKITTERING_HEARTSTOPPER])
        .mana(P0, ManaType::Black, 1)
        .build();
    let heart = s.find_on_battlefield(P0, &SKITTERING_HEARTSTOPPER).unwrap();
    assert!(!s.has_keyword(heart, Keyword::Deathtouch));
    let i = ability_index(&s, heart, "deathtouch");
    let s = resolve_top(&activate(&s, P0, heart, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(heart, Keyword::Deathtouch));
}

/// Anointed Deacon: at the beginning of combat you may give a Vampire
/// +2/+0.
#[test]
fn anointed_deacon_pumps_a_vampire() {
    let s = Scenario::new()
        .battlefield(P0, &[ANOINTED_DEACON, BISHOPS_SOLDIER, GRIZZLY_BEARS])
        .build();
    let soldier = s.find_on_battlefield(P0, &BISHOPS_SOLDIER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(choose_targets_refused(&s, vec![Target::Object(bears)]));
    let t = choose_targets(&s, P0, vec![Target::Object(soldier)]);
    let yes = option(&resolve_top(&t), P0, 1);
    assert_eq!(yes.power(soldier), Some(4));
    let no = option(&resolve_top(&t), P0, 0);
    assert_eq!(no.power(soldier), Some(2));
}

/// Arguel's Blood Fast: pay 2 life to draw; at 5 or less life you may
/// transform it at upkeep, not at 6.
#[test]
fn arguels_blood_fast_draws_and_transforms_at_low_life() {
    let s = Scenario::new()
        .battlefield(P0, &[ARGUELS_BLOOD_FAST_TEMPLE_OF_ACLAZOTZ])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let fast = s
        .find_on_battlefield(P0, &ARGUELS_BLOOD_FAST_TEMPLE_OF_ACLAZOTZ)
        .unwrap();
    let i = ability_index(&s, fast, "Draw a card");
    let drawn = resolve_top(&activate(&s, P0, fast, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(drawn.player(P0).life, 18);
    assert!(drawn.find_in_hand(P0, &FOREST).is_some());

    let upkeep = |life: i32| {
        let s = Scenario::new()
            .battlefield(P0, &[ARGUELS_BLOOD_FAST_TEMPLE_OF_ACLAZOTZ])
            .life(P0, life)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && s.priority.is_some()
        })
    };
    let low = upkeep(5);
    assert_eq!(low.stack.len(), 1);
    let fast = low
        .find_on_battlefield(P0, &ARGUELS_BLOOD_FAST_TEMPLE_OF_ACLAZOTZ)
        .unwrap();
    let flipped = option(&resolve_top(&low), P0, 1);
    assert_eq!(face_name(&flipped, fast), "Temple of Aclazotz");
    let kept = option(&resolve_top(&low), P0, 0);
    assert_eq!(face_name(&kept, fast), "Arguel's Blood Fast");
    assert!(upkeep(6).stack.is_empty(), "6 life: no trigger");
}

/// Temple of Aclazotz: taps for {B}; sacrificing a creature gains life
/// equal to its toughness.
#[test]
fn temple_of_aclazotz_gains_life_from_a_sacrifice() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[ARGUELS_BLOOD_FAST_TEMPLE_OF_ACLAZOTZ])
        .battlefield(P0, &[LOOMING_ALTISAUR])
        .build();
    let temple = s
        .find_on_battlefield(P0, &ARGUELS_BLOOD_FAST_TEMPLE_OF_ACLAZOTZ)
        .unwrap();
    let altisaur = s.find_on_battlefield(P0, &LOOMING_ALTISAUR).unwrap();
    let mana = activate(&s, P0, temple, 0, vec![], Payment::default()).unwrap();
    assert_eq!(mana.player(P0).mana_pool.get(ManaType::Black), 1);
    let i = ability_index(&s, temple, "gain life equal");
    let s = resolve_top(&activate(&s, P0, temple, i, vec![], sacrificing(&[altisaur])).unwrap());
    assert_eq!(s.player(P0).life, 27, "its toughness, 7");
    assert!(s.find_in_graveyard(P0, &LOOMING_ALTISAUR).is_some());
}

/// Bishop of the Bloodstained: the opponent loses 1 life per Vampire you
/// control, itself included.
#[test]
fn bishop_of_the_bloodstained_drains_per_vampire() {
    let s = Scenario::new()
        .battlefield(P0, &[BISHOPS_SOLDIER, GRIZZLY_BEARS])
        .hand(P0, &[BISHOP_OF_THE_BLOODSTAINED])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BISHOP_OF_THE_BLOODSTAINED,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

/// Blight Keeper: the big activation drains 4.
#[test]
fn blight_keeper_drains_four() {
    let s = Scenario::new()
        .battlefield(P0, &[BLIGHT_KEEPER])
        .mana(P0, ManaType::Black, 8)
        .build();
    let keeper = s.find_on_battlefield(P0, &BLIGHT_KEEPER).unwrap();
    let i = ability_index(&s, keeper, "loses 4 life");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            keeper,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.player(P0).life, s.player(P1).life), (24, 16));
    assert!(s.find_in_graveyard(P0, &BLIGHT_KEEPER).is_some());
}

/// Bloodcrazed Paladin: a +1/+1 counter for each creature that died this
/// turn.
#[test]
fn bloodcrazed_paladin_counts_creatures_that_died() {
    let play = |died: u32| {
        let s = Scenario::new()
            .hand(P0, &[BLOODCRAZED_PALADIN])
            .creatures_died_this_turn(died)
            .mana(P0, ManaType::Black, 2)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &BLOODCRAZED_PALADIN,
            vec![],
            Payment::from_pool(),
        ));
        let id = s.find_on_battlefield(P0, &BLOODCRAZED_PALADIN).unwrap();
        (s.power(id), s.toughness(id))
    };
    assert_eq!(play(0), (Some(1), Some(1)));
    assert_eq!(play(3), (Some(4), Some(4)));
}

/// Contract Killing: destroys a creature and makes two Treasures.
#[test]
fn contract_killing_destroys_and_makes_treasures() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CONTRACT_KILLING])
        .mana(P0, ManaType::Black, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONTRACT_KILLING,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(count_named(&s, P0, "Treasure Token"), 2);
}

/// Costly Plunder: sacrifice an artifact or creature as you cast it; draw
/// two.
#[test]
fn costly_plunder_sacrifices_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[COSTLY_PLUNDER])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(
        try_cast(&s, P0, &COSTLY_PLUNDER, vec![], Payment::from_pool()).is_err(),
        "needs the sacrifice"
    );
    assert!(
        try_cast(&s, P0, &COSTLY_PLUNDER, vec![], sacrificing(&[forest])).is_err(),
        "a land isn't an artifact or creature"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &COSTLY_PLUNDER,
        vec![],
        sacrificing(&[bears]),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Dark Nourishment: 3 damage to any target and 3 life.
#[test]
fn dark_nourishment_damages_and_gains() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[DARK_NOURISHMENT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let hit = resolve_top(&cast(
        &s,
        P0,
        &DARK_NOURISHMENT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(hit.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(hit.player(P0).life, 23);
    let face = resolve_top(&cast(
        &s,
        P0,
        &DARK_NOURISHMENT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!((face.player(P1).life, face.player(P0).life), (17, 23));
}

/// Deadeye Tormentor: with raid, the opponent discards.
#[test]
fn deadeye_tormentor_discards_with_raid() {
    let play = |raid: bool| {
        let s = Scenario::new()
            .hand(P0, &[DEADEYE_TORMENTOR])
            .hand(P1, &[FOREST])
            .attacked_this_turn(raid)
            .mana(P0, ManaType::Black, 3)
            .build();
        resolve_top(&cast(
            &s,
            P0,
            &DEADEYE_TORMENTOR,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = play(true);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    let none = play(false);
    assert!(none.stack.is_empty() && none.pending.is_none());
}

/// Deadeye Tracker: exiles two cards from an opponent's graveyard, then
/// explores.
#[test]
fn deadeye_tracker_exiles_and_explores() {
    let s = Scenario::new()
        .battlefield(P0, &[DEADEYE_TRACKER])
        .graveyard(P1, &[FOREST, ISLAND, SWAMP])
        .graveyard(P0, &[PLAINS])
        .library(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Black, 2)
        .build();
    let tracker = s.find_on_battlefield(P0, &DEADEYE_TRACKER).unwrap();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let island = s.find_in_graveyard(P1, &ISLAND).unwrap();
    let mine = s.find_in_graveyard(P0, &PLAINS).unwrap();
    let i = ability_index(&s, tracker, "Exile two target");
    assert!(
        activate(
            &s,
            P0,
            tracker,
            i,
            vec![Target::Object(forest), Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err(),
        "an opponent's graveyard, a single one"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tracker,
            i,
            vec![Target::Object(forest), Target::Object(island)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.exile.len(), 2);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some(), "explored a land");
}

/// Deadeye Tracker: if one of the two targets is illegal on resolution it
/// still exiles the other and explores; with both illegal it does nothing
/// (no explore). A second Tracker's ability resolves first and exiles cards.
#[test]
fn deadeye_tracker_with_illegal_targets() {
    let play = |second: [OracleId; 2]| {
        let s = Scenario::new()
            .battlefield(P0, &[DEADEYE_TRACKER, DEADEYE_TRACKER])
            .graveyard(P1, &[FOREST, ISLAND, SWAMP])
            .library(P0, &[MOUNTAIN, PLAINS])
            .mana(P0, ManaType::Black, 4)
            .build();
        let trackers = s.find_all_on_battlefield(P0, &DEADEYE_TRACKER);
        let card = |c: &OracleId| s.find_in_graveyard(P1, c).unwrap();
        let i = ability_index(&s, trackers[0], "Exile two target");
        let first = activate(
            &s,
            P0,
            trackers[0],
            i,
            vec![Target::Object(card(&FOREST)), Target::Object(card(&ISLAND))],
            Payment::from_pool(),
        )
        .unwrap();
        // The second Tracker's ability goes on top and resolves first.
        let both = activate(
            &first,
            P0,
            trackers[1],
            i,
            vec![
                Target::Object(card(&second[0])),
                Target::Object(card(&second[1])),
            ],
            Payment::from_pool(),
        )
        .unwrap();
        let after_second = resolve_top(&both);
        resolve_top(&after_second)
    };
    // Forest is gone by the time the first resolves; Island still exiled.
    let one = play([FOREST, SWAMP]);
    assert_eq!(one.exile.len(), 3, "Forest, Swamp, then the legal Island");
    assert_eq!(one.player(P0).hand.len(), 2, "both Trackers explored");
    // Both targets are gone: no exile and no explore from the first.
    let none = play([FOREST, ISLAND]);
    assert_eq!(none.exile.len(), 2);
    assert_eq!(none.player(P0).hand.len(), 1, "only the second explored");
    assert_eq!(none.player(P0).library.len(), 1);
}

/// Deathless Ancient: tap three Vampires to return it from the graveyard.
#[test]
fn deathless_ancient_returns_by_tapping_three_vampires() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BISHOPS_SOLDIER, QUEENS_BAY_SOLDIER, SKYBLADE_OF_THE_LEGION],
        )
        .battlefield_tapped(P0, &[ADANTO_VANGUARD])
        .graveyard(P0, &[DEATHLESS_ANCIENT])
        .build();
    let ancient = s.find_in_graveyard(P0, &DEATHLESS_ANCIENT).unwrap();
    let i = ability_index(&s, ancient, "Tap three untapped Vampires");
    let all = s
        .permanents()
        .filter(|o| o.controller == P0)
        .map(|o| o.id)
        .collect::<Vec<_>>();
    let pay = |tap: &[ObjectId]| Payment {
        additional: vec![AdditionalCost::Tap(tap.to_vec())],
        ..Payment::default()
    };
    let vampires: Vec<ObjectId> = all
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name != "Adanto Vanguard")
        .collect();
    let tapped_one = s.find_on_battlefield(P0, &ADANTO_VANGUARD).unwrap();
    assert!(
        activate(
            &s,
            P0,
            ancient,
            i,
            vec![],
            pay(&[vampires[0], vampires[1], tapped_one])
        )
        .is_err(),
        "an untapped Vampire each"
    );
    let s = resolve_top(&activate(&s, P0, ancient, i, vec![], pay(&vampires)).unwrap());
    assert!(s.find_in_hand(P0, &DEATHLESS_ANCIENT).is_some());
}

/// Desperate Castaways: can't attack unless you control an artifact.
#[test]
fn desperate_castaways_needs_an_artifact_to_attack() {
    let play = |with_artifact: bool| {
        let mut s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[DESPERATE_CASTAWAYS]);
        if with_artifact {
            s = s.permanent(P0, treasure());
        }
        let s = s.build();
        let c = s.find_on_battlefield(P0, &DESPERATE_CASTAWAYS).unwrap();
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: c,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!play(false));
    assert!(play(true));
}

/// Dire Fleet Hoarder: dying leaves a Treasure.
#[test]
fn dire_fleet_hoarder_leaves_a_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[DIRE_FLEET_HOARDER])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .active_player(P1)
        .build();
    let hoarder = s.find_on_battlefield(P0, &DIRE_FLEET_HOARDER).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(hoarder)],
        Payment::from_pool(),
    )));
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
}

/// Dire Fleet Interloper, Queen's Agent and Seekers' Squire explore as they
/// enter.
#[test]
fn black_explorers_explore() {
    let explore = |card: &OracleId, top: OracleId, black: u32| {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(card))
            .library(P0, &[top])
            .mana(P0, ManaType::Black, black)
            .build();
        let s = resolve_top(&resolve_top(&cast(
            &s,
            P0,
            card,
            vec![],
            Payment::from_pool(),
        )));
        let id = s.find_on_battlefield(P0, card).unwrap();
        (s, id)
    };
    let (s, interloper) = explore(&DIRE_FLEET_INTERLOPER, GRIZZLY_BEARS, 4);
    assert!(s.has_keyword(interloper, Keyword::Menace));
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.power(interloper), Some(3));
    let (s, agent) = explore(&QUEENS_AGENT, FOREST, 6);
    assert_eq!(s.power(agent), Some(3));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let (s, squire) = explore(&SEEKERS_SQUIRE, GRIZZLY_BEARS, 2);
    let s = choose(&s, P0, vec![]);
    assert_eq!((s.power(squire), s.toughness(squire)), (Some(2), Some(3)));
}

/// Dire Fleet Ravager: each player loses a third of their life, rounded up.
#[test]
fn dire_fleet_ravager_takes_a_third_of_everyones_life() {
    let s = Scenario::new()
        .hand(P0, &[DIRE_FLEET_RAVAGER])
        .life(P0, 13)
        .life(P1, 20)
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &DIRE_FLEET_RAVAGER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!((s.player(P0).life, s.player(P1).life), (8, 13));
}

/// Fathom Fleet Captain: pay {2} when attacking with another nontoken
/// Pirate for a menace Pirate token; no trigger without one.
#[test]
fn fathom_fleet_captain_pays_for_a_pirate() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FATHOM_FLEET_CAPTAIN, DIRE_FLEET_HOARDER])
        .mana(P0, ManaType::Black, 2)
        .build();
    let captain = s.find_on_battlefield(P0, &FATHOM_FLEET_CAPTAIN).unwrap();
    let attacked = attack(&s, P0, &[captain], P1);
    assert_eq!(attacked.stack.len(), 1);
    let resolved = resolve_top(&attacked);
    let paid = pay(&resolved, P0, Some(Payment::from_pool()));
    let pirate = paid.find_on_battlefield_named(P0, "Pirate Token").unwrap();
    assert!(paid.object(pirate).unwrap().card.is_token);
    assert_eq!(
        (paid.power(pirate), paid.toughness(pirate)),
        (Some(2), Some(2))
    );
    assert!(paid.has_keyword(pirate, Keyword::Menace));
    let declined = pay(&resolved, P0, None);
    assert!(
        declined
            .find_on_battlefield_named(P0, "Pirate Token")
            .is_none()
    );

    let alone = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FATHOM_FLEET_CAPTAIN])
        .mana(P0, ManaType::Black, 2)
        .build();
    let captain = alone
        .find_on_battlefield(P0, &FATHOM_FLEET_CAPTAIN)
        .unwrap();
    assert!(attack(&alone, P0, &[captain], P1).stack.is_empty());
}

/// Fathom Fleet Captain: the "if you control another nontoken Pirate" is
/// rechecked as it resolves; with none then, you can't pay and get no token.
#[test]
fn fathom_fleet_captain_needs_the_pirate_on_resolution() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FATHOM_FLEET_CAPTAIN, DIRE_FLEET_HOARDER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let captain = s.find_on_battlefield(P0, &FATHOM_FLEET_CAPTAIN).unwrap();
    let hoarder = s.find_on_battlefield(P0, &DIRE_FLEET_HOARDER).unwrap();
    let attacked = attack(&s, P0, &[captain], P1);
    assert_eq!(attacked.stack.len(), 1);
    // In response, the other Pirate dies.
    let c = resolve_top(&cast(
        &attacked,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(hoarder)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P0, &DIRE_FLEET_HOARDER).is_none());
    let c = resolve_top(&c);
    assert!(c.pending.is_none(), "nothing to pay for");
    assert!(c.find_on_battlefield_named(P0, "Pirate Token").is_none());
}

/// Grim Captain's Call: a Pirate, Vampire, Dinosaur and Merfolk card from
/// your graveyard return; types with no card are skipped.
#[test]
fn grim_captains_call_returns_one_of_each_type() {
    let s = Scenario::new()
        .graveyard(
            P0,
            &[
                SAILOR_OF_MEANS,
                DEADEYE_QUARTERMASTER,
                BISHOPS_SOLDIER,
                RAPTOR_COMPANION,
                GRIZZLY_BEARS,
            ],
        )
        .graveyard(P1, &[HEADWATER_SENTRIES])
        .hand(P0, &[GRIM_CAPTAINS_CALL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &GRIM_CAPTAINS_CALL,
        vec![],
        Payment::from_pool(),
    ));
    // Two Pirates are there to choose from; the others are chosen at once
    // (a single candidate) or skipped (no Merfolk of yours).
    let mut guard = 0;
    while s.pending.is_some() && guard < 6 {
        let Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) = s.pending.clone()
        else {
            panic!("unexpected decision {:?}", s.pending)
        };
        s = choose(&s, P0, vec![candidates[0]]);
        guard += 1;
    }
    let in_hand = |c: &OracleId| s.find_in_hand(P0, c).is_some();
    assert!(in_hand(&BISHOPS_SOLDIER));
    assert!(in_hand(&RAPTOR_COMPANION));
    assert!(
        in_hand(&SAILOR_OF_MEANS) ^ in_hand(&DEADEYE_QUARTERMASTER),
        "one Pirate"
    );
    assert!(!in_hand(&GRIZZLY_BEARS));
    assert!(s.find_in_graveyard(P1, &HEADWATER_SENTRIES).is_some());
}

/// Heartless Pillage: the opponent discards two; with raid you also get a
/// Treasure.
#[test]
fn heartless_pillage_discards_two_and_raids_a_treasure() {
    let play = |raid: bool| {
        let s = Scenario::new()
            .hand(P0, &[HEARTLESS_PILLAGE])
            .hand(P1, &[FOREST, ISLAND])
            .attacked_this_turn(raid)
            .mana(P0, ManaType::Black, 3)
            .build();
        resolve_top(&cast(
            &s,
            P0,
            &HEARTLESS_PILLAGE,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ))
    };
    let s = play(true);
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
    let s = play(false);
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(count_named(&s, P0, "Treasure Token"), 0);
}

/// Lurking Chupacabra: whenever your creature explores, an opposing
/// creature gets -2/-2.
#[test]
fn lurking_chupacabra_shrinks_when_a_creature_explores() {
    let s = Scenario::new()
        .battlefield(P0, &[LURKING_CHUPACABRA, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SEEKERS_SQUIRE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mut s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SEEKERS_SQUIRE,
        vec![],
        Payment::from_pool(),
    )));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(choose_targets_refused(&s, vec![Target::Object(bears)]));
    s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(1)));
}

/// March of the Drowned: either one creature card, or two Pirate cards.
#[test]
fn march_of_the_drowned_has_two_modes() {
    let base = || {
        Scenario::new()
            .graveyard(
                P0,
                &[
                    GRIZZLY_BEARS,
                    SAILOR_OF_MEANS,
                    DEADEYE_QUARTERMASTER,
                    BISHOPS_SOLDIER,
                ],
            )
            .hand(P0, &[MARCH_OF_THE_DROWNED])
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    let s = base();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let sailor = s.find_in_graveyard(P0, &SAILOR_OF_MEANS).unwrap();
    let quartermaster = s.find_in_graveyard(P0, &DEADEYE_QUARTERMASTER).unwrap();
    let soldier = s.find_in_graveyard(P0, &BISHOPS_SOLDIER).unwrap();
    let one = resolve_top(&cast_mode(
        &s,
        P0,
        &MARCH_OF_THE_DROWNED,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(one.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let two = resolve_top(&cast_mode(
        &s,
        P0,
        &MARCH_OF_THE_DROWNED,
        vec![Target::Object(sailor), Target::Object(quartermaster)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(two.find_in_hand(P0, &SAILOR_OF_MEANS).is_some());
    assert!(two.find_in_hand(P0, &DEADEYE_QUARTERMASTER).is_some());
    let s2 = base();
    let bad = try_cast_mode_pirates(&s2, vec![Target::Object(sailor), Target::Object(soldier)]);
    assert!(bad.is_err(), "both must be Pirates");
    let one_only = try_cast_mode_pirates(&s2, vec![Target::Object(sailor)]);
    assert!(one_only.is_err(), "exactly two");
}

fn try_cast_mode_pirates(s: &GameState, targets: Vec<Target>) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &MARCH_OF_THE_DROWNED).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(1))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Raiders' Wake: each opposing discard costs 2 life; with raid the end
/// step makes them discard.
#[test]
fn raiders_wake_punishes_discards() {
    let s = Scenario::new()
        .battlefield(P0, &[RAIDERS_WAKE])
        .hand(P1, &[FOREST])
        .hand(P0, &[HEARTLESS_PILLAGE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEARTLESS_PILLAGE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAIDERS_WAKE, GRIZZLY_BEARS])
        .hand(P1, &[FOREST])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&attack(&s, P0, &[bears], P1), |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
}

/// Revel in Riches: a Treasure whenever an opposing creature dies, not for
/// your own; ten Treasures win at upkeep, nine don't.
#[test]
fn revel_in_riches_makes_treasures_and_wins() {
    let s = Scenario::new()
        .battlefield(P0, &[REVEL_IN_RICHES, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MURDER, MURDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    )));
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(
        count_named(&s, P0, "Treasure Token"),
        1,
        "your own creature"
    );

    let win = |n: usize| {
        let mut s = Scenario::new()
            .battlefield(P0, &[REVEL_IN_RICHES])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10);
        for _ in 0..n {
            s = s.permanent(P0, treasure());
        }
        let s = s.build();
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && s.priority.is_some()
        });
        resolve_top(&s)
    };
    assert_eq!(win(10).status, GameStatus::Finished { winner: Some(P0) });
    assert_ne!(win(9).status, GameStatus::Finished { winner: Some(P0) });
}

/// Revel in Riches: the ten-Treasure check is made again on resolution;
/// with nine then, you don't win.
#[test]
fn revel_in_riches_rechecks_the_treasure_count() {
    let mut s = Scenario::new()
        .battlefield(P0, &[REVEL_IN_RICHES])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10);
    for _ in 0..10 {
        s = s.permanent(P0, treasure());
    }
    let s = s.build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    // In response, sacrifice a Treasure for mana.
    let treasure_id = s
        .permanents()
        .find(|o| o.card.name == "Treasure Token")
        .map(|o| o.id)
        .unwrap();
    let s = activate_for_mana(&s, P0, treasure_id, 0, Payment::default(), ManaType::Black).unwrap();
    assert_eq!(count_named(&s, P0, "Treasure Token"), 9);
    let s = resolve_top(&s);
    assert_ne!(s.status, GameStatus::Finished { winner: Some(P0) });
}

/// Ruin Raider: with raid, reveals the top card at end step and loses life
/// equal to its mana value.
#[test]
fn ruin_raider_draws_at_a_price() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RUIN_RAIDER, GRIZZLY_BEARS])
        .library(P0, &[HILL_GIANT])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let attacked = attack(&s, P0, &[bears], P1);
    let s = advance_until(&attacked, |s| {
        s.turn.step == Step::End && s.priority.is_some() && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).life, 16);

    let quiet = Scenario::new()
        .battlefield(P0, &[RUIN_RAIDER])
        .library(P0, &[HILL_GIANT])
        .build();
    let quiet = advance_until(&quiet, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(quiet.stack.is_empty());
}

/// Ruthless Knave: sacrifice a creature for two Treasures; three Treasures
/// for a card.
#[test]
fn ruthless_knave_trades_creatures_and_treasures() {
    let s = Scenario::new()
        .battlefield(P0, &[RUTHLESS_KNAVE, GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let knave = s.find_on_battlefield(P0, &RUTHLESS_KNAVE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, knave, "Create two Treasure");
    let s = resolve_top(&activate(&s, P0, knave, i, vec![], sacrificing(&[bears])).unwrap());
    assert_eq!(count_named(&s, P0, "Treasure Token"), 2);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());

    let mut s = Scenario::new()
        .battlefield(P0, &[RUTHLESS_KNAVE])
        .library(P0, &[FOREST]);
    for _ in 0..3 {
        s = s.permanent(P0, treasure());
    }
    let s = s.build();
    let knave = s.find_on_battlefield(P0, &RUTHLESS_KNAVE).unwrap();
    let treasures: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Treasure Token")
        .map(|o| o.id)
        .collect();
    let i = ability_index(&s, knave, "Draw a card");
    assert!(activate(&s, P0, knave, i, vec![], sacrificing(&treasures[..2])).is_err());
    let s = resolve_top(&activate(&s, P0, knave, i, vec![], sacrificing(&treasures)).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(count_named(&s, P0, "Treasure Token"), 0);
}

/// Ruthless Knave: each sacrificed Treasure must be a different one.
#[test]
fn ruthless_knave_refuses_the_same_treasure_three_times() {
    let mut s = Scenario::new()
        .battlefield(P0, &[RUTHLESS_KNAVE])
        .library(P0, &[FOREST]);
    for _ in 0..3 {
        s = s.permanent(P0, treasure());
    }
    let s = s.build();
    let knave = s.find_on_battlefield(P0, &RUTHLESS_KNAVE).unwrap();
    let t = s
        .permanents()
        .find(|o| o.card.name == "Treasure Token")
        .map(|o| o.id)
        .unwrap();
    let i = ability_index(&s, knave, "Draw a card");
    assert!(activate(&s, P0, knave, i, vec![], sacrificing(&[t, t, t])).is_err());
    assert_eq!(count_named(&s, P0, "Treasure Token"), 3);
}

/// Sanctum Seeker: each Vampire of yours that attacks drains 1; other
/// attackers don't.
#[test]
fn sanctum_seeker_drains_per_attacking_vampire() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                SANCTUM_SEEKER,
                BISHOPS_SOLDIER,
                QUEENS_BAY_SOLDIER,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let soldier = s.find_on_battlefield(P0, &BISHOPS_SOLDIER).unwrap();
    let other = s.find_on_battlefield(P0, &QUEENS_BAY_SOLDIER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let a = attack(&s, P0, &[soldier, other], P1);
    assert_eq!(a.stack.len(), 2);
    let a = resolve_top(&resolve_top(&a));
    assert_eq!((a.player(P0).life, a.player(P1).life), (22, 18));
    // "Each opponent loses 1 life": life loss, not damage.
    assert!(
        !a.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::DamageDealt { .. })),
        "no damage is dealt"
    );
    assert!(attack(&s, P0, &[bears], P1).stack.is_empty());
}

/// Spreading Rot: destroys a land and its controller loses 2.
#[test]
fn spreading_rot_destroys_a_land() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST, GRIZZLY_BEARS])
        .hand(P0, &[SPREADING_ROT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SPREADING_ROT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPREADING_ROT,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert_eq!(s.player(P1).life, 18);
}

/// Sword-Point Diplomacy: each revealed card goes to your hand unless the
/// opponent pays 3 life for it; the rest are exiled.
#[test]
fn sword_point_diplomacy_lets_the_opponent_buy_cards_away() {
    let s = Scenario::new()
        .hand(P0, &[SWORD_POINT_DIPLOMACY])
        .library(P0, &[FOREST, ISLAND, SWAMP, PLAINS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &SWORD_POINT_DIPLOMACY,
        vec![],
        Payment::from_pool(),
    ));
    // The opponent is asked once per card; pay for the first only.
    let mut asked = 0;
    while let Some(Decision::EffectChoice {
        choice: EffectChoice::PayCost { .. },
        player,
        ..
    }) = s.pending.clone()
    {
        assert_eq!(player, P1);
        s = if asked == 0 {
            pay(&s, P1, Some(Payment::from_pool()))
        } else {
            pay(&s, P1, None)
        };
        asked += 1;
    }
    assert_eq!(asked, 3);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).hand.len(), 2, "two cards not bought away");
    assert_eq!(s.exile.len(), 1, "the bought-away card is exiled");
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Vicious Conquistador: attacking costs each opponent 1 life.
#[test]
fn vicious_conquistador_drains_on_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VICIOUS_CONQUISTADOR])
        .build();
    let c = s.find_on_battlefield(P0, &VICIOUS_CONQUISTADOR).unwrap();
    let s = resolve_top(&attack(&s, P0, &[c], P1));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 19));
}

/// Vraska's Contempt: exiles a creature or planeswalker and gains 2.
#[test]
fn vraskas_contempt_exiles_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .hand(P0, &[VRASKAS_CONTEMPT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &VRASKAS_CONTEMPT,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &VRASKAS_CONTEMPT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.exile.len(), 1);
    assert_eq!(s.player(P0).life, 22);
}

/// Walk the Plank: destroys a non-Merfolk creature only.
#[test]
fn walk_the_plank_spares_merfolk() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, HEADWATER_SENTRIES])
        .hand(P0, &[WALK_THE_PLANK])
        .mana(P0, ManaType::Black, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let merfolk = s.find_on_battlefield(P1, &HEADWATER_SENTRIES).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &WALK_THE_PLANK,
            vec![Target::Object(merfolk)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &WALK_THE_PLANK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Wanted Scoundrels: when it dies, the opponent gets two Treasures.
#[test]
fn wanted_scoundrels_gift_the_opponent_treasures() {
    let s = Scenario::new()
        .battlefield(P0, &[WANTED_SCOUNDRELS])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .active_player(P1)
        .build();
    let scoundrels = s.find_on_battlefield(P0, &WANTED_SCOUNDRELS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(scoundrels)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(count_named(&s, P1, "Treasure Token"), 2);
    assert_eq!(count_named(&s, P0, "Treasure Token"), 0);
}

/// Boneyard Parley: exiles up to five creature cards from graveyards; an
/// opponent splits them and you choose the pile that enters under your
/// control, the other going to owners' graveyards.
#[test]
fn boneyard_parley_separates_and_reanimates() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[SAVANNAH_LIONS, HILL_GIANT])
        .hand(P0, &[BONEYARD_PARLEY])
        .mana(P0, ManaType::Black, 7)
        .build();
    let targets: Vec<Target> = [
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap(),
        s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap(),
        s.find_in_graveyard(P1, &HILL_GIANT).unwrap(),
    ]
    .into_iter()
    .map(Target::Object)
    .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BONEYARD_PARLEY,
        targets,
        Payment::from_pool(),
    ));
    // Rule 700.3: the opponent separates; the first pile is the two cards
    // chosen here.
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::SeparatePiles { cards, chooser, .. },
            ..
        }) => {
            assert_eq!(*chooser, P0);
            cards.clone()
        }
        other => panic!("expected P1 to separate, got {other:?}"),
    };
    assert_eq!(cards.len(), 3);
    let two_cards: Vec<ObjectId> = cards
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name != "Grizzly Bears")
        .collect();
    assert_eq!(two_cards.len(), 2);
    let s = choose(&s, P1, two_cards);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChoosePile { piles, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a pile choice, got {:?}", s.pending)
    };
    let two = if piles[0].len() == 2 { 0 } else { 1 };
    // The pile of two enters under your control, even those you don't own.
    let took = option(&s, P0, two);
    assert!(took.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(took.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(took.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    // The other pile: the one card enters, the two go to their owners.
    let other = option(&s, P0, 1 - two);
    assert!(other.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(other.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert!(other.find_in_graveyard(P1, &HILL_GIANT).is_some());
}
