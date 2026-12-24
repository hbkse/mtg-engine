//! Innistrad: Crimson Vow (VOW): black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn counters(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne) as i32
}

/// Resolves everything on the stack (stopping at a decision).
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// P0 casts Lightning Bolt at `target` (it resolves, with what it triggers).
fn bolt(s: &GameState, target: Target) -> GameState {
    settle(&cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![target],
        Payment::from_pool(),
    ))
}

// ----- Aim for the Head ------------------------------------------------------------------

/// Aim for the Head: exile a Zombie, or make an opponent exile two cards from their hand.
#[test]
fn aim_for_the_head_exiles_a_zombie_or_two_cards_from_hand() {
    let s = Scenario::new()
        .hand(P0, &[AIM_FOR_THE_HEAD])
        .battlefield(P1, &[BOG_RAIDERS, BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .build();
    let raiders = s.find_on_battlefield(P1, &BOG_RAIDERS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &AIM_FOR_THE_HEAD,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "a Zombie only"
    );
    let first = resolve_top(&cast_mode(
        &s,
        P0,
        &AIM_FOR_THE_HEAD,
        vec![Target::Object(raiders)],
        Payment::from_pool(),
        Some(0),
    ));
    exiled(&first, &BOG_RAIDERS);
    let s = Scenario::new()
        .hand(P0, &[AIM_FOR_THE_HEAD])
        .hand(P1, &[ISLAND, FOREST, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &AIM_FOR_THE_HEAD,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(1),
    ));
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = choose(&s, P1, vec![island, forest]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.exile.len(), 2);
}

// ----- Archghoul of Thraben --------------------------------------------------------------

/// Archghoul of Thraben: a Zombie of yours dies, look at the top card; a Zombie may go to your
/// hand; if you don't take it, you may put it into your graveyard.
#[test]
fn archghoul_of_thraben_digs_for_zombies() {
    // A Zombie on top: into your hand.
    let build = |top: OracleId| {
        Scenario::new()
            .battlefield(P0, &[ARCHGHOUL_OF_THRABEN])
            .hand(P0, &[LIGHTNING_BOLT])
            .library(P0, &[top, ISLAND])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = build(BOG_RAIDERS);
    let ghoul = s.find_on_battlefield(P0, &ARCHGHOUL_OF_THRABEN).unwrap();
    let s = bolt(&s, Target::Object(ghoul));
    let raiders = find_in_library(&s, P0, &BOG_RAIDERS).unwrap();
    let s = choose(&s, P0, vec![raiders]);
    assert!(s.find_in_hand(P0, &BOG_RAIDERS).is_some());
    assert!(s.pending.is_none());
    // Declining it: you may put it into your graveyard.
    let s = build(BOG_RAIDERS);
    let ghoul = s.find_on_battlefield(P0, &ARCHGHOUL_OF_THRABEN).unwrap();
    let s = bolt(&s, Target::Object(ghoul));
    let s = choose(&s, P0, vec![]);
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P0, &BOG_RAIDERS).is_some());
    // Not a Zombie: you may put it into your graveyard.
    let s = build(BEAR_CUB);
    let ghoul = s.find_on_battlefield(P0, &ARCHGHOUL_OF_THRABEN).unwrap();
    let s = bolt(&s, Target::Object(ghoul));
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
}

/// Archghoul of Thraben: another Zombie you control dying triggers it; another creature doesn't.
#[test]
fn archghoul_of_thraben_watches_other_zombies() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHGHOUL_OF_THRABEN, BOG_RAIDERS, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let raiders = s.find_on_battlefield(P0, &BOG_RAIDERS).unwrap();
    let s = bolt(&s, Target::Object(cub));
    assert!(s.pending.is_none(), "a Bear isn't a Zombie");
    let s = bolt(&s, Target::Object(raiders));
    assert!(s.pending.is_some(), "a Zombie died");
}

// ----- Bleed Dry -------------------------------------------------------------------------

/// Bleed Dry: -13/-13, and the creature is exiled instead of dying.
#[test]
fn bleed_dry_exiles_the_creature() {
    let s = Scenario::new()
        .hand(P0, &[BLEED_DRY])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLEED_DRY,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_none());
    exiled(&s, &SERRA_ANGEL);
}

// ----- Blood Fountain --------------------------------------------------------------------

/// Blood Fountain: makes a Blood token; {3}{B}, {T}, sacrifice it: return up to two creature cards.
#[test]
fn blood_fountain_makes_blood_and_returns_creatures() {
    let s = Scenario::new()
        .hand(P0, &[BLOOD_FOUNTAIN])
        .graveyard(P0, &[BEAR_CUB, GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &BLOOD_FOUNTAIN, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Blood Token").len(), 1);
    let fountain = s.find_on_battlefield(P0, &BLOOD_FOUNTAIN).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let index = ability_index(&s, fountain, "Return up to two");
    assert!(
        activate(
            &s,
            P0,
            fountain,
            index,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err(),
        "creature cards only"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            fountain,
            index,
            vec![Target::Object(cub), Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &BLOOD_FOUNTAIN).is_some());
}

// ----- Bloodcrazed Socialite -------------------------------------------------------------

/// Bloodcrazed Socialite: a Blood token on entering; attacking, you may sacrifice a Blood token for +2/+2.
#[test]
fn bloodcrazed_socialite_makes_blood_and_pumps_when_it_attacks() {
    let s = Scenario::new()
        .hand(P0, &[BLOODCRAZED_SOCIALITE])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLOODCRAZED_SOCIALITE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Blood Token").len(), 1);
    for sacrifice in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[BLOODCRAZED_SOCIALITE])
            .permanent(P0, cards::token(&cards::token_ids::BLOOD).unwrap())
            .step(Step::DeclareAttackers)
            .build();
        let socialite = s.find_on_battlefield(P0, &BLOODCRAZED_SOCIALITE).unwrap();
        let blood = named(&s, P0, "Blood Token")[0];
        let s = resolve_top(&attack(&s, P0, &[socialite], P1));
        let s = choose(&s, P0, if sacrifice { vec![blood] } else { vec![] });
        assert_eq!(s.power(socialite), Some(if sacrifice { 5 } else { 3 }));
        assert_eq!(named(&s, P0, "Blood Token").len(), usize::from(!sacrifice));
    }
}

// ----- Bloodsworn Squire // Bloodsworn Knight --------------------------------------------

fn squire_position(in_graveyard: usize) -> GameState {
    let creatures = [BEAR_CUB, GRIZZLY_BEARS, SERRA_ANGEL, LLANOWAR_ELVES];
    let s = Scenario::new()
        .battlefield(P0, &[BLOODSWORN_SQUIRE_BLOODSWORN_KNIGHT])
        .hand(P0, &[BOG_RAIDERS])
        .graveyard(P0, &creatures[..in_graveyard])
        .mana(P0, ManaType::Black, 2)
        .build();
    let squire = s
        .find_on_battlefield(P0, &BLOODSWORN_SQUIRE_BLOODSWORN_KNIGHT)
        .unwrap();
    let discard = s.find_in_hand(P0, &BOG_RAIDERS).unwrap();
    let index = ability_index(&s, squire, "gains indestructible");
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(discard)],
        ..Payment::from_pool()
    };
    resolve_top(&activate(&s, P0, squire, index, vec![], pay).unwrap())
}

/// Bloodsworn Squire: indestructible and tapped; with four creature cards in your graveyard it
/// transforms into Bloodsworn Knight, as big as that count.
#[test]
fn bloodsworn_squire_transforms_with_four_creature_cards() {
    let s = squire_position(2);
    let squire = s
        .find_on_battlefield(P0, &BLOODSWORN_SQUIRE_BLOODSWORN_KNIGHT)
        .unwrap();
    assert!(s.has_keyword(squire, Keyword::Indestructible));
    assert!(s.object(squire).unwrap().tapped);
    assert_eq!(
        face_name(&s, squire),
        "Bloodsworn Squire",
        "three creature cards only"
    );
    let s = squire_position(3);
    let knight = s
        .find_on_battlefield(P0, &BLOODSWORN_SQUIRE_BLOODSWORN_KNIGHT)
        .unwrap();
    assert_eq!(face_name(&s, knight), "Bloodsworn Knight");
    assert_eq!((s.power(knight), s.toughness(knight)), (Some(4), Some(4)));
    assert!(s.has_keyword(knight, Keyword::Indestructible));
}

// ----- Bloodvial Purveyor ----------------------------------------------------------------

/// Bloodvial Purveyor: an opponent casting a spell creates a Blood token; attacking it gets +1/+0
/// for each Blood token the defender controls.
#[test]
fn bloodvial_purveyor_feeds_the_opponent_blood_and_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODVIAL_PURVEYOR])
        .hand(P1, &[OPT])
        .mana(P1, ManaType::Blue, 1)
        .active_player(P1)
        .unknown_library(P1, 3)
        .build();
    let s = cast(&s, P1, &OPT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(named(&s, P1, "Blood Token").len(), 1);
    let s = Scenario::new()
        .battlefield(P0, &[BLOODVIAL_PURVEYOR])
        .permanent(P1, cards::token(&cards::token_ids::BLOOD).unwrap())
        .permanent(P1, cards::token(&cards::token_ids::BLOOD).unwrap())
        .permanent(P0, cards::token(&cards::token_ids::BLOOD).unwrap())
        .step(Step::DeclareAttackers)
        .build();
    let purveyor = s.find_on_battlefield(P0, &BLOODVIAL_PURVEYOR).unwrap();
    let s = resolve_top(&attack(&s, P0, &[purveyor], P1));
    assert_eq!(
        s.power(purveyor),
        Some(7),
        "two of the defender's Blood tokens"
    );
}

// ----- Catapult Fodder // Catapult Captain -----------------------------------------------

/// Catapult Fodder: transforms at the beginning of combat if you control three or more creatures
/// with toughness greater than power.
#[test]
fn catapult_fodder_transforms_with_three_defensive_creatures() {
    for (others, transforms) in [
        (vec![EXCAVATED_WALL, UNHALLOWED_PHALANX], true),
        (vec![EXCAVATED_WALL, BEAR_CUB], false),
    ] {
        let mut mine = vec![CATAPULT_FODDER_CATAPULT_CAPTAIN];
        mine.extend(others);
        let s = Scenario::new().battlefield(P0, &mine).build();
        let id = s
            .find_on_battlefield(P0, &CATAPULT_FODDER_CATAPULT_CAPTAIN)
            .unwrap();
        let s = advance_until(&s, |n| {
            n.turn.step == Step::BeginningOfCombat && n.priority.is_some()
        });
        let s = settle(&s);
        assert_eq!(
            face_name(&s, id),
            if transforms {
                "Catapult Captain"
            } else {
                "Catapult Fodder"
            }
        );
    }
}

/// Catapult Captain: {2}{B}, {T}, sacrifice another creature: an opponent loses life equal to its toughness.
#[test]
fn catapult_captain_drains_for_the_sacrificed_toughness() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[CATAPULT_FODDER_CATAPULT_CAPTAIN])
        .battlefield(P0, &[EXCAVATED_WALL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let captain = s
        .find_on_battlefield(P0, &CATAPULT_FODDER_CATAPULT_CAPTAIN)
        .unwrap();
    let wall = s.find_on_battlefield(P0, &EXCAVATED_WALL).unwrap();
    let index = ability_index(&s, captain, "loses life equal");
    let pay = |sacrifice| Payment {
        additional: vec![AdditionalCost::Sacrifice(sacrifice)],
        ..Payment::from_pool()
    };
    assert!(
        activate(
            &s,
            P0,
            captain,
            index,
            vec![Target::Player(P1)],
            pay(captain)
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(
        &activate(&s, P0, captain, index, vec![Target::Player(P1)], pay(wall)).unwrap(),
    );
    assert_eq!(s.player(P1).life, 16);
}

// ----- Cemetery Desecrator ---------------------------------------------------------------

/// Cemetery Desecrator: exiles another card from a graveyard, then X is its mana value.
#[test]
fn cemetery_desecrator_exiles_a_card_and_shrinks_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[CEMETERY_DESECRATOR])
        .graveyard(P1, &[DIVINATION])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CEMETERY_DESECRATOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    exiled(&s, &DIVINATION);
    // Choose the second mode: -X/-X on a creature an opponent controls.
    let s = option(&s, P0, 1);
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = settle(&s);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(1), Some(1)));
}

// ----- Concealing Curtains // Revealing Eye ----------------------------------------------

/// Concealing Curtains: {2}{B}: transform it (sorcery speed); Revealing Eye makes an opponent
/// discard a nonland card of your choice, then draw.
#[test]
fn concealing_curtains_becomes_a_revealing_eye() {
    let s = Scenario::new()
        .battlefield(P0, &[CONCEALING_CURTAINS_REVEALING_EYE])
        .hand(P1, &[ISLAND, BEAR_CUB])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let curtains = s
        .find_on_battlefield(P0, &CONCEALING_CURTAINS_REVEALING_EYE)
        .unwrap();
    assert!(s.has_keyword(curtains, Keyword::Defender));
    let index = ability_index(&s, curtains, "Transform this creature");
    let s = resolve_top(&activate(&s, P0, curtains, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, curtains), "Revealing Eye");
    assert_eq!(
        (s.power(curtains), s.toughness(curtains)),
        (Some(3), Some(4))
    );
    assert!(s.has_keyword(curtains, Keyword::Menace));
    let s = if s.pending.is_some() {
        s
    } else {
        resolve_top(&s)
    };
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]))
    } else {
        s
    };
    let cub = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &FOREST).is_some(), "drew a card");
    assert!(s.find_in_hand(P1, &ISLAND).is_some());
}

// ----- Courier Bat -----------------------------------------------------------------------

/// Courier Bat: a flyer; if you gained life this turn, return a creature card from your graveyard.
#[test]
fn courier_bat_returns_a_creature_if_you_gained_life() {
    for gained in [true, false] {
        let mut hand = vec![COURIER_BAT];
        if gained {
            hand.push(ANGELS_MERCY);
        }
        let s = Scenario::new()
            .hand(P0, &hand)
            .graveyard(P0, &[BEAR_CUB])
            .mana(P0, ManaType::Black, 3)
            .mana(P0, ManaType::White, 4)
            .build();
        let s = if gained {
            resolve_top(&cast(&s, P0, &ANGELS_MERCY, vec![], Payment::from_pool()))
        } else {
            s
        };
        let s = resolve_top(&cast(&s, P0, &COURIER_BAT, vec![], Payment::from_pool()));
        let bat = s.find_on_battlefield(P0, &COURIER_BAT).unwrap();
        assert!(s.has_keyword(bat, Keyword::Flying));
        let s = if gained {
            let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
            let s = if s.pending.is_some() {
                choose_targets(&s, P0, vec![Target::Object(cub)])
            } else {
                s
            };
            resolve_top(&s)
        } else {
            s
        };
        assert_eq!(s.find_in_hand(P0, &BEAR_CUB).is_some(), gained);
    }
}

// ----- Demonic Bargain -------------------------------------------------------------------

/// Demonic Bargain: exile the top thirteen cards, then tutor any card.
#[test]
fn demonic_bargain_exiles_thirteen_then_searches() {
    let mut library = vec![SERRA_ANGEL];
    library.extend(std::iter::repeat_n(ISLAND, 13));
    library.push(LIGHTNING_BOLT);
    let s = Scenario::new()
        .hand(P0, &[DEMONIC_BARGAIN])
        .library(P0, &library)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEMONIC_BARGAIN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.exile.len(), 13);
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Desperate Farmer // Depraved Harvester --------------------------------------------

/// Desperate Farmer: lifelink; when another creature you control dies, it transforms (once, even if
/// several die at the same time).
#[test]
fn desperate_farmer_transforms_when_another_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[DESPERATE_FARMER_DEPRAVED_HARVESTER, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let farmer = s
        .find_on_battlefield(P0, &DESPERATE_FARMER_DEPRAVED_HARVESTER)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(farmer, Keyword::Lifelink));
    assert_eq!(face_name(&s, farmer), "Desperate Farmer");
    let s = bolt(&s, Target::Object(cub));
    assert_eq!(face_name(&s, farmer), "Depraved Harvester");
    assert_eq!((s.power(farmer), s.toughness(farmer)), (Some(4), Some(3)));
    assert!(s.has_keyword(farmer, Keyword::Lifelink));
}

// ----- Diregraf Scavenger ----------------------------------------------------------------

/// Diregraf Scavenger: deathtouch; exiles a card from a graveyard, draining 2 if it was a creature card.
#[test]
fn diregraf_scavenger_exiles_a_card_and_drains_for_creatures() {
    for (card, drains) in [(BEAR_CUB, true), (LIGHTNING_BOLT, false)] {
        let s = Scenario::new()
            .hand(P0, &[DIREGRAF_SCAVENGER])
            .graveyard(P1, std::slice::from_ref(&card))
            .mana(P0, ManaType::Black, 4)
            .build();
        let target = s.find_in_graveyard(P1, &card).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &DIREGRAF_SCAVENGER,
            vec![],
            Payment::from_pool(),
        ));
        let scavenger = s.find_on_battlefield(P0, &DIREGRAF_SCAVENGER).unwrap();
        assert!(s.has_keyword(scavenger, Keyword::Deathtouch));
        let s = if s.pending.is_some() {
            choose_targets(&s, P0, vec![Target::Object(target)])
        } else {
            s
        };
        let s = settle(&s);
        exiled(&s, &card);
        assert_eq!(s.player(P1).life, if drains { 18 } else { 20 });
        assert_eq!(s.player(P0).life, if drains { 22 } else { 20 });
    }
}

// ----- Dreadfeast Demon ------------------------------------------------------------------

/// Dreadfeast Demon: at your end step, sacrifice a non-Demon creature; if you do, a token copy.
#[test]
fn dreadfeast_demon_copies_itself_by_eating_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[DREADFEAST_DEMON, BEAR_CUB])
        .step(Step::PostcombatMain)
        .build();
    let s = settle(&advance_until(&s, |n| {
        n.turn.step == Step::End && n.priority.is_some() && !n.stack.is_empty()
    }));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(named(&s, P0, "Dreadfeast Demon").len(), 2);
    // With no other creature, nothing is sacrificed and nothing is copied.
    let s = Scenario::new()
        .battlefield(P0, &[DREADFEAST_DEMON])
        .step(Step::PostcombatMain)
        .build();
    let s = settle(&advance_until(&s, |n| {
        n.turn.step == Step::End && n.priority.is_some()
    }));
    assert_eq!(named(&s, P0, "Dreadfeast Demon").len(), 1);
}

// ----- Dying to Serve --------------------------------------------------------------------

/// Dying to Serve: discarding one or more cards makes a tapped Zombie, once each turn.
#[test]
fn dying_to_serve_makes_a_zombie_when_you_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[DYING_TO_SERVE])
        .hand(P0, &[CATHARTIC_PYRE, BEAR_CUB, GRIZZLY_BEARS, ISLAND])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &CATHARTIC_PYRE,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![cub, bears]);
    let s = settle(&s);
    let zombies = named(&s, P0, "Zombie Token");
    assert_eq!(zombies.len(), 1, "once, for two discards");
    assert!(s.object(zombies[0]).unwrap().tapped);
}

// ----- Edgar's Awakening -----------------------------------------------------------------

/// Edgar's Awakening: return a creature card to the battlefield.
#[test]
fn edgars_awakening_returns_a_creature_to_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[EDGARS_AWAKENING])
        .graveyard(P0, &[SERRA_ANGEL, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &EDGARS_AWAKENING,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &EDGARS_AWAKENING,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Edgar's Awakening: discarding it, you may pay {B} to return a creature card to your hand.
#[test]
fn edgars_awakening_discarded_returns_a_creature_to_hand() {
    for paid in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[CATHARTIC_PYRE, EDGARS_AWAKENING])
            .graveyard(P0, &[SERRA_ANGEL])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Black, 1)
            .build();
        let s = resolve_top(&cast_mode(
            &s,
            P0,
            &CATHARTIC_PYRE,
            vec![],
            Payment::from_pool(),
            Some(1),
        ));
        let edgar = s.find_in_hand(P0, &EDGARS_AWAKENING).unwrap();
        let s = choose(&s, P0, vec![edgar]);
        let s = resolve_top(&s);
        let s = pay(
            &s,
            P0,
            if paid {
                Some(Payment::from_pool())
            } else {
                None
            },
        );
        let s = settle(&s);
        let s = if s.pending.is_some() {
            let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
            settle(&choose_targets(&s, P0, vec![Target::Object(angel)]))
        } else {
            s
        };
        assert_eq!(s.find_in_hand(P0, &SERRA_ANGEL).is_some(), paid);
    }
}

// ----- Falkenrath Forebear ---------------------------------------------------------------

/// Falkenrath Forebear: can't block; Blood on combat damage; comes back from the graveyard for
/// {B} and two Blood tokens.
#[test]
fn falkenrath_forebear_makes_blood_and_returns() {
    let s = Scenario::new()
        .battlefield(P0, &[FALKENRATH_FOREBEAR])
        .step(Step::PrecombatMain)
        .build();
    let forebear = s.find_on_battlefield(P0, &FALKENRATH_FOREBEAR).unwrap();
    assert!(s.has_keyword(forebear, Keyword::Flying));
    let s = settle(&hit_unblocked(&s, forebear));
    assert_eq!(named(&s, P0, "Blood Token").len(), 1);
    let s = Scenario::new()
        .graveyard(P0, &[FALKENRATH_FOREBEAR])
        .permanent(P0, cards::token(&cards::token_ids::BLOOD).unwrap())
        .permanent(P0, cards::token(&cards::token_ids::BLOOD).unwrap())
        .mana(P0, ManaType::Black, 1)
        .build();
    let card = s.find_in_graveyard(P0, &FALKENRATH_FOREBEAR).unwrap();
    let index = s
        .abilities_of(card)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.from_graveyard))
        .unwrap();
    let bloods = named(&s, P0, "Blood Token");
    let pay = Payment {
        additional: vec![
            AdditionalCost::Sacrifice(bloods[0]),
            AdditionalCost::Sacrifice(bloods[1]),
        ],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, card, index, vec![], pay).unwrap());
    assert!(s.find_on_battlefield(P0, &FALKENRATH_FOREBEAR).is_some());
    assert!(named(&s, P0, "Blood Token").is_empty());
}

/// Falkenrath Forebear: it can't block.
#[test]
fn falkenrath_forebear_cant_block() {
    let s = Scenario::new()
        .battlefield(P0, &[FALKENRATH_FOREBEAR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .build();
    let forebear = s.find_on_battlefield(P0, &FALKENRATH_FOREBEAR).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: forebear,
                    attacker: bears
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Gift of Fangs ---------------------------------------------------------------------

/// Gift of Fangs: +2/+2 on a Vampire, -2/-2 otherwise.
#[test]
fn gift_of_fangs_pumps_vampires_and_shrinks_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[GIFT_OF_FANGS, GIFT_OF_FANGS])
        .battlefield(P0, &[GLUTTONOUS_GUEST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let vampire = s.find_on_battlefield(P0, &GLUTTONOUS_GUEST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIFT_OF_FANGS,
        vec![Target::Object(vampire)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(vampire), s.toughness(vampire)), (Some(3), Some(6)));
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIFT_OF_FANGS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "a 0/0 dies"
    );
}

// ----- Gluttonous Guest ------------------------------------------------------------------

/// Gluttonous Guest: a Blood token on entering; gain 1 life whenever you sacrifice a Blood token.
#[test]
fn gluttonous_guest_gains_life_when_you_sacrifice_blood() {
    let s = Scenario::new()
        .hand(P0, &[GLUTTONOUS_GUEST])
        .hand(P0, &[BEAR_CUB])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLUTTONOUS_GUEST,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let blood = named(&s, P0, "Blood Token")[0];
    let index = ability_index(&s, blood, "Draw a card");
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(cub)],
        ..Payment::from_pool()
    };
    let s = settle(&activate(&s, P0, blood, index, vec![], pay).unwrap());
    assert_eq!(s.player(P0).life, 21);
}

// ----- Grisly Ritual ---------------------------------------------------------------------

/// Grisly Ritual: destroy a creature or planeswalker and create two Blood tokens.
#[test]
fn grisly_ritual_destroys_and_makes_two_blood() {
    let s = Scenario::new()
        .hand(P0, &[GRISLY_RITUAL])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRISLY_RITUAL,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(named(&s, P0, "Blood Token").len(), 2);
}

// ----- Groom's Finery --------------------------------------------------------------------

/// Groom's Finery: +2/+0; with an Equipment named Bride's Gown attached to a creature you control,
/// an additional +0/+2 and deathtouch.
#[test]
fn grooms_finery_gets_better_with_brides_gown() {
    let gown = CardDefinition::equipment(
        OracleId::new("test-brides-gown"),
        "Bride's Gown",
        "{1}",
        "{1}",
    );
    let s = Scenario::new()
        .battlefield(P0, &[GROOMS_FINERY, GRIZZLY_BEARS, BEAR_CUB])
        .permanent(P0, gown)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let finery = s.find_on_battlefield(P0, &GROOMS_FINERY).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, finery, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            finery,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(2)));
    assert!(!s.has_keyword(bears, Keyword::Deathtouch));
    // Attach the Gown to the other creature.
    let gown_id = s.find_on_battlefield_named(P0, "Bride's Gown").unwrap();
    let gindex = ability_index(&s, gown_id, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            gown_id,
            gindex,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
}

// ----- Headless Rider --------------------------------------------------------------------

/// Headless Rider: it or another nontoken Zombie you control dying makes a 2/2 Zombie token; a
/// token Zombie dying doesn't.
#[test]
fn headless_rider_makes_zombies_when_zombies_die() {
    let s = Scenario::new()
        .battlefield(P0, &[HEADLESS_RIDER, BOG_RAIDERS])
        .permanent(
            P0,
            cards::token(&cards::token_ids::ZOMBIE_2_2_BLACK).unwrap(),
        )
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let raiders = s.find_on_battlefield(P0, &BOG_RAIDERS).unwrap();
    let token = s.find_on_battlefield_named(P0, "Zombie Token").unwrap();
    let rider = s.find_on_battlefield(P0, &HEADLESS_RIDER).unwrap();
    let s = bolt(&s, Target::Object(token));
    assert!(s.stack.is_empty());
    assert_eq!(
        named(&s, P0, "Zombie Token").len(),
        0,
        "no new token for a token"
    );
    let s = bolt(&s, Target::Object(raiders));
    assert_eq!(named(&s, P0, "Zombie Token").len(), 1);
    let s = bolt(&s, Target::Object(rider));
    assert_eq!(named(&s, P0, "Zombie Token").len(), 2);
}

// ----- Henrika Domnathi // Henrika, Infernal Seer ----------------------------------------

/// Henrika Domnathi: each combat, a mode that hasn't been chosen yet; transform is the third.
#[test]
fn henrika_domnathi_chooses_a_new_mode_each_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[HENRIKA_DOMNATHI_HENRIKA_INFERNAL_SEER, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let henrika = s
        .find_on_battlefield(P0, &HENRIKA_DOMNATHI_HENRIKA_INFERNAL_SEER)
        .unwrap();
    assert!(s.has_keyword(henrika, Keyword::Flying));
    // First combat: each player sacrifices a creature of their choice.
    let s = advance_until(&s, |n| {
        n.turn.step == Step::BeginningOfCombat && n.pending.is_some()
    });
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let s = option(&s, P0, 0);
    let s = settle(&s);
    let s = if s.pending.is_some() {
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        settle(&choose(&s, P0, vec![cub]))
    } else {
        s
    };
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    // Her next combat (turn 3): the sacrifice mode isn't offered again.
    let s = advance_until(&s, |n| {
        n.turn.number == 3 && n.turn.step == Step::BeginningOfCombat && n.pending.is_some()
    });
    match &s.pending {
        Some(Decision::TriggerMode { available, .. }) => assert_eq!(available, &vec![1, 2]),
        other => panic!("{other:?}"),
    }
    let hand = s.player(P0).hand.len();
    let life = s.player(P0).life;
    let s = settle(&option(&s, P0, 1));
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!(s.player(P0).life, life - 1);
}

/// Henrika Domnathi: the third mode transforms it into Henrika, Infernal Seer.
#[test]
fn henrika_transforms_and_pumps_flyers_deathtouchers_and_lifelinkers() {
    let s = Scenario::new()
        .battlefield(P0, &[HENRIKA_DOMNATHI_HENRIKA_INFERNAL_SEER])
        .build();
    let henrika = s
        .find_on_battlefield(P0, &HENRIKA_DOMNATHI_HENRIKA_INFERNAL_SEER)
        .unwrap();
    let s = advance_until(&s, |n| {
        n.turn.step == Step::BeginningOfCombat && n.pending.is_some()
    });
    let s = settle(&option(&s, P0, 2));
    assert_eq!(face_name(&s, henrika), "Henrika, Infernal Seer");
    assert_eq!((s.power(henrika), s.toughness(henrika)), (Some(3), Some(4)));
    for k in [Keyword::Flying, Keyword::Deathtouch, Keyword::Lifelink] {
        assert!(s.has_keyword(henrika, k));
    }
    let s = Scenario::new()
        .battlefield_transformed(P0, &[HENRIKA_DOMNATHI_HENRIKA_INFERNAL_SEER])
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .build();
    let henrika = s
        .find_on_battlefield(P0, &HENRIKA_DOMNATHI_HENRIKA_INFERNAL_SEER)
        .unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, henrika, "Each creature you control with flying");
    let s = resolve_top(&activate(&s, P0, henrika, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(henrika), Some(4));
    assert_eq!(s.power(angel), Some(5));
    assert_eq!(s.power(cub), Some(2));
}

// ----- Innocent Traveler // Malicious Invader --------------------------------------------

fn traveler_position(opponent_creatures: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[INNOCENT_TRAVELER_MALICIOUS_INVADER])
        .battlefield(P1, opponent_creatures)
        .active_player(P1)
        .step(Step::End)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    advance_until(&s, |n| {
        n.turn.number == 2 && n.turn.step == Step::Upkeep && !n.stack.is_empty()
    })
}

/// Innocent Traveler: at your upkeep any opponent may sacrifice a creature; if none does, it transforms.
#[test]
fn innocent_traveler_transforms_unless_an_opponent_sacrifices() {
    let id_of = |s: &GameState| {
        s.find_on_battlefield(P0, &INNOCENT_TRAVELER_MALICIOUS_INVADER)
            .unwrap()
    };
    // The opponent sacrifices their only creature.
    let s = traveler_position(&[BEAR_CUB]);
    let traveler = id_of(&s);
    let s = resolve_top(&s);
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P1, vec![cub]);
    assert_eq!(face_name(&s, traveler), "Innocent Traveler");
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    // The opponent declines.
    let s = traveler_position(&[BEAR_CUB]);
    let s = resolve_top(&s);
    let s = choose(&s, P1, vec![]);
    assert_eq!(face_name(&s, id_of(&s)), "Malicious Invader");
    // No creature to sacrifice.
    let s = traveler_position(&[]);
    let s = settle(&s);
    assert_eq!(face_name(&s, id_of(&s)), "Malicious Invader");
}

/// Malicious Invader: a 3/3 flyer, +2/+0 as long as an opponent controls a Human.
#[test]
fn malicious_invader_grows_against_humans() {
    for (opponent, power) in [
        (vec![LUNARCH_VETERAN_LUMINOUS_PHANTOM], 5),
        (vec![BEAR_CUB], 3),
    ] {
        let s = Scenario::new()
            .battlefield_transformed(P0, &[INNOCENT_TRAVELER_MALICIOUS_INVADER])
            .battlefield(P1, &opponent)
            .build();
        let invader = s
            .find_on_battlefield(P0, &INNOCENT_TRAVELER_MALICIOUS_INVADER)
            .unwrap();
        assert!(s.has_keyword(invader, Keyword::Flying));
        assert_eq!(s.power(invader), Some(power));
    }
}

// ----- Persistent Specimen ---------------------------------------------------------------

/// Persistent Specimen: {2}{B}: return it from your graveyard to the battlefield tapped.
#[test]
fn persistent_specimen_returns_tapped() {
    let s = Scenario::new()
        .graveyard(P0, &[PERSISTENT_SPECIMEN])
        .mana(P0, ManaType::Black, 3)
        .build();
    let card = s.find_in_graveyard(P0, &PERSISTENT_SPECIMEN).unwrap();
    let index = s
        .abilities_of(card)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.from_graveyard))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
    let id = s.find_on_battlefield(P0, &PERSISTENT_SPECIMEN).unwrap();
    assert!(s.object(id).unwrap().tapped);
}

// ----- Pointed Discussion ----------------------------------------------------------------

/// Pointed Discussion: draw two, lose 2 life, create a Blood token.
#[test]
fn pointed_discussion_draws_costs_life_and_makes_blood() {
    let s = Scenario::new()
        .hand(P0, &[POINTED_DISCUSSION])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &POINTED_DISCUSSION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(named(&s, P0, "Blood Token").len(), 1);
}

// ----- Ragged Recluse // Odious Witch ----------------------------------------------------

/// Ragged Recluse: transforms at your end step if you discarded a card this turn.
#[test]
fn ragged_recluse_transforms_after_a_discard() {
    for discard in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[RAGGED_RECLUSE_ODIOUS_WITCH])
            .hand(P0, &[CATHARTIC_PYRE, BEAR_CUB])
            .unknown_library(P0, 4)
            .mana(P0, ManaType::Red, 2)
            .step(Step::PostcombatMain)
            .build();
        let recluse = s
            .find_on_battlefield(P0, &RAGGED_RECLUSE_ODIOUS_WITCH)
            .unwrap();
        let s = if discard {
            let s = resolve_top(&cast_mode(
                &s,
                P0,
                &CATHARTIC_PYRE,
                vec![],
                Payment::from_pool(),
                Some(1),
            ));
            let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
            choose(&s, P0, vec![cub])
        } else {
            s
        };
        let s = advance_until(&s, |n| n.turn.step == Step::End && n.priority.is_some());
        let s = settle(&s);
        assert_eq!(
            face_name(&s, recluse),
            if discard {
                "Odious Witch"
            } else {
                "Ragged Recluse"
            }
        );
    }
}

/// Odious Witch: attacking, defending player loses 1 life and you gain 1.
#[test]
fn odious_witch_drains_when_it_attacks() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[RAGGED_RECLUSE_ODIOUS_WITCH])
        .step(Step::DeclareAttackers)
        .build();
    let witch = s
        .find_on_battlefield(P0, &RAGGED_RECLUSE_ODIOUS_WITCH)
        .unwrap();
    assert_eq!((s.power(witch), s.toughness(witch)), (Some(3), Some(3)));
    let s = settle(&attack(&s, P0, &[witch], P1));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

// ----- Restless Bloodseeker // Bloodsoaked Reveler ---------------------------------------

/// Restless Bloodseeker: a Blood token at your end step if you gained life; two Blood tokens
/// transform it (sorcery speed).
#[test]
fn restless_bloodseeker_makes_blood_and_transforms() {
    let s = Scenario::new()
        .battlefield(P0, &[RESTLESS_BLOODSEEKER_BLOODSOAKED_REVELER])
        .hand(P0, &[ANGELS_MERCY])
        .mana(P0, ManaType::White, 4)
        .step(Step::PostcombatMain)
        .build();
    let s = resolve_top(&cast(&s, P0, &ANGELS_MERCY, vec![], Payment::from_pool()));
    let s = advance_until(&s, |n| n.turn.step == Step::End && n.priority.is_some());
    let s = settle(&s);
    assert_eq!(named(&s, P0, "Blood Token").len(), 1);
    let s = Scenario::new()
        .battlefield(P0, &[RESTLESS_BLOODSEEKER_BLOODSOAKED_REVELER])
        .permanent(P0, cards::token(&cards::token_ids::BLOOD).unwrap())
        .permanent(P0, cards::token(&cards::token_ids::BLOOD).unwrap())
        .build();
    let seeker = s
        .find_on_battlefield(P0, &RESTLESS_BLOODSEEKER_BLOODSOAKED_REVELER)
        .unwrap();
    let bloods = named(&s, P0, "Blood Token");
    let index = ability_index(&s, seeker, "Transform this creature");
    let pay = Payment {
        additional: vec![
            AdditionalCost::Sacrifice(bloods[0]),
            AdditionalCost::Sacrifice(bloods[1]),
        ],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, seeker, index, vec![], pay).unwrap());
    assert_eq!(face_name(&s, seeker), "Bloodsoaked Reveler");
}

/// Bloodsoaked Reveler: {4}{B}: each opponent loses 2 life and you gain 2 life.
#[test]
fn bloodsoaked_reveler_drains() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[RESTLESS_BLOODSEEKER_BLOODSOAKED_REVELER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let reveler = s
        .find_on_battlefield(P0, &RESTLESS_BLOODSEEKER_BLOODSOAKED_REVELER)
        .unwrap();
    let index = ability_index(&s, reveler, "loses 2 life");
    let s = resolve_top(&activate(&s, P0, reveler, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

// ----- Skulking Killer -------------------------------------------------------------------

/// Skulking Killer: -2/-2 only if that opponent controls no other creatures.
#[test]
fn skulking_killer_shrinks_a_lone_creature() {
    for (opponent, dies) in [
        (vec![BEAR_CUB], true),
        (vec![BEAR_CUB, GRIZZLY_BEARS], false),
    ] {
        let s = Scenario::new()
            .hand(P0, &[SKULKING_KILLER])
            .battlefield(P1, &opponent)
            .mana(P0, ManaType::Black, 4)
            .build();
        let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SKULKING_KILLER,
            vec![],
            Payment::from_pool(),
        ));
        let s = if s.pending.is_some() {
            choose_targets(&s, P0, vec![Target::Object(cub)])
        } else {
            s
        };
        let s = settle(&s);
        assert_eq!(s.find_in_graveyard(P1, &BEAR_CUB).is_some(), dies);
    }
}

// ----- Undead Butler ---------------------------------------------------------------------

/// Undead Butler: mills three; when it dies you may exile it to return a creature card.
#[test]
fn undead_butler_mills_and_returns_a_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[UNDEAD_BUTLER, LIGHTNING_BOLT])
        .graveyard(P0, &[SERRA_ANGEL])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &UNDEAD_BUTLER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 3);
    let butler = s.find_on_battlefield(P0, &UNDEAD_BUTLER).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(butler)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(angel)])
    } else {
        s
    };
    let s = settle(&s);
    exiled(&s, &UNDEAD_BUTLER);
}

// ----- Unhallowed Phalanx ----------------------------------------------------------------

/// Unhallowed Phalanx: a 1/13 that enters tapped.
#[test]
fn unhallowed_phalanx_enters_tapped() {
    let s = Scenario::new()
        .hand(P0, &[UNHALLOWED_PHALANX])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNHALLOWED_PHALANX,
        vec![],
        Payment::from_pool(),
    ));
    let id = s.find_on_battlefield(P0, &UNHALLOWED_PHALANX).unwrap();
    assert!(s.object(id).unwrap().tapped);
    assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(13)));
}

// ----- Vampire's Kiss --------------------------------------------------------------------

/// Vampire's Kiss: target player loses 2, you gain 2, two Blood tokens.
#[test]
fn vampires_kiss_drains_and_makes_two_blood() {
    let s = Scenario::new()
        .hand(P0, &[VAMPIRES_KISS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VAMPIRES_KISS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(named(&s, P0, "Blood Token").len(), 2);
}

// ----- Voldaren Bloodcaster // Bloodbat Summoner -----------------------------------------

/// Voldaren Bloodcaster: Blood when it or another nontoken creature of yours dies, not a token;
/// five Blood tokens transform it.
#[test]
fn voldaren_bloodcaster_makes_blood_and_transforms_at_five() {
    let s = Scenario::new()
        .battlefield(P0, &[VOLDAREN_BLOODCASTER_BLOODBAT_SUMMONER, BEAR_CUB])
        .permanent(
            P0,
            cards::token(&cards::token_ids::ZOMBIE_2_2_BLACK).unwrap(),
        )
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, VAMPIRES_KISS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let caster = s
        .find_on_battlefield(P0, &VOLDAREN_BLOODCASTER_BLOODBAT_SUMMONER)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let zombie = s.find_on_battlefield_named(P0, "Zombie Token").unwrap();
    assert!(s.has_keyword(caster, Keyword::Flying));
    let s = bolt(&s, Target::Object(zombie));
    assert_eq!(named(&s, P0, "Blood Token").len(), 0, "a token");
    let s = bolt(&s, Target::Object(cub));
    assert_eq!(named(&s, P0, "Blood Token").len(), 1);
    assert_eq!(face_name(&s, caster), "Voldaren Bloodcaster");
    // Two more Blood tokens, then another Blood from the Kiss reaches five.
    let s2 = Scenario::new()
        .battlefield(P0, &[VOLDAREN_BLOODCASTER_BLOODBAT_SUMMONER])
        .permanent(P0, cards::token(&cards::token_ids::BLOOD).unwrap())
        .permanent(P0, cards::token(&cards::token_ids::BLOOD).unwrap())
        .permanent(P0, cards::token(&cards::token_ids::BLOOD).unwrap())
        .hand(P0, &[VAMPIRES_KISS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let caster = s2
        .find_on_battlefield(P0, &VOLDAREN_BLOODCASTER_BLOODBAT_SUMMONER)
        .unwrap();
    let s2 = settle(&cast(
        &s2,
        P0,
        &VAMPIRES_KISS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(named(&s2, P0, "Blood Token").len(), 5);
    assert_eq!(face_name(&s2, caster), "Bloodbat Summoner");
}

/// Bloodbat Summoner: at the beginning of combat, a Blood token becomes a 2/2 black Bat with flying and haste.
#[test]
fn bloodbat_summoner_turns_blood_into_a_bat() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[VOLDAREN_BLOODCASTER_BLOODBAT_SUMMONER])
        .permanent(P0, cards::token(&cards::token_ids::BLOOD).unwrap())
        .build();
    let blood = named(&s, P0, "Blood Token")[0];
    let s = advance_until(&s, |n| {
        n.turn.step == Step::BeginningOfCombat && n.pending.is_some()
    });
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(blood)]));
    assert_eq!((s.power(blood), s.toughness(blood)), (Some(2), Some(2)));
    assert!(s.has_keyword(blood, Keyword::Flying));
    assert!(s.has_keyword(blood, Keyword::Haste));
    assert!(s.characteristics(blood).unwrap().has_subtype("Bat"));
    assert!(s.characteristics(blood).unwrap().has_subtype("Blood"));
}

// ----- Wedding Security ------------------------------------------------------------------

/// Wedding Security: attacking, you may sacrifice a Blood token for a +1/+1 counter and a card.
#[test]
fn wedding_security_sacrifices_blood_for_a_counter_and_a_card() {
    for sacrifice in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[WEDDING_SECURITY])
            .permanent(P0, cards::token(&cards::token_ids::BLOOD).unwrap())
            .unknown_library(P0, 3)
            .step(Step::DeclareAttackers)
            .build();
        let security = s.find_on_battlefield(P0, &WEDDING_SECURITY).unwrap();
        let blood = named(&s, P0, "Blood Token")[0];
        let s = resolve_top(&attack(&s, P0, &[security], P1));
        let s = choose(&s, P0, if sacrifice { vec![blood] } else { vec![] });
        assert_eq!(counters(&s, security), i32::from(sacrifice));
        assert_eq!(s.player(P0).hand.len(), usize::from(sacrifice));
    }
}

// ----- Sorin the Mirthless ---------------------------------------------------------------

/// Sorin the Mirthless +1: look at the top card; you may put it into your hand, losing life equal
/// to its mana value.
#[test]
fn sorin_the_mirthless_plus_one_takes_the_top_card_for_life() {
    for take in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[SORIN_THE_MIRTHLESS])
            .library(P0, &[SERRA_ANGEL, ISLAND])
            .build();
        let sorin = s.find_on_battlefield(P0, &SORIN_THE_MIRTHLESS).unwrap();
        let index = ability_index(&s, sorin, "Look at the top card");
        let s = resolve_top(&activate(&s, P0, sorin, index, vec![], Payment::default()).unwrap());
        let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
        let s = choose(&s, P0, if take { vec![angel] } else { vec![] });
        assert_eq!(s.find_in_hand(P0, &SERRA_ANGEL).is_some(), take);
        assert_eq!(s.player(P0).life, if take { 15 } else { 20 });
        assert_eq!(
            s.object(sorin).unwrap().counter(&CounterKind::Loyalty),
            5,
            "+1 loyalty"
        );
    }
}

/// Sorin the Mirthless -2: a 2/3 Vampire with flying and lifelink.
#[test]
fn sorin_the_mirthless_minus_two_makes_a_vampire() {
    let s = Scenario::new()
        .battlefield(P0, &[SORIN_THE_MIRTHLESS])
        .build();
    let sorin = s.find_on_battlefield(P0, &SORIN_THE_MIRTHLESS).unwrap();
    let index = ability_index(&s, sorin, "Create a 2/3 black Vampire");
    let s = resolve_top(&activate(&s, P0, sorin, index, vec![], Payment::default()).unwrap());
    let vampire = named(&s, P0, "Vampire Token")[0];
    assert_eq!((s.power(vampire), s.toughness(vampire)), (Some(2), Some(3)));
    assert!(s.has_keyword(vampire, Keyword::Flying));
    assert!(s.has_keyword(vampire, Keyword::Lifelink));
}

/// Sorin the Mirthless -7: 13 damage to any target and 13 life.
#[test]
fn sorin_the_mirthless_ultimate_deals_thirteen() {
    let s = Scenario::new()
        .battlefield(P0, &[SORIN_THE_MIRTHLESS])
        .counters(P0, &SORIN_THE_MIRTHLESS, CounterKind::Loyalty, 3)
        .build();
    let sorin = s.find_on_battlefield(P0, &SORIN_THE_MIRTHLESS).unwrap();
    let index = ability_index(&s, sorin, "13 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sorin,
            index,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 7);
    assert_eq!(s.player(P0).life, 33);
}

// ----- Toxrill, the Corrosive ------------------------------------------------------------

/// Toxrill, the Corrosive: each end step, a slime counter on each creature you don't control;
/// they get -1/-1 for each; one dying with a counter makes a Slug; sacrifice a Slug to draw.
#[test]
fn toxrill_slimes_the_opposition_and_makes_slugs() {
    let s = Scenario::new()
        .battlefield(P0, &[TOXRILL_THE_CORROSIVE])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .step(Step::PostcombatMain)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let toxrill = s.find_on_battlefield(P0, &TOXRILL_THE_CORROSIVE).unwrap();
    let slime = |s: &GameState, id| {
        s.object(id)
            .unwrap()
            .counter(&CounterKind::Named("slime".into())) as i32
    };
    // Your end step, then the opponent's: two counters.
    let s = advance_until(&s, |n| n.turn.step == Step::End && n.priority.is_some());
    let s = settle(&s);
    assert_eq!(slime(&s, angel), 1);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(3), Some(3)));
    // The 2/2 Cub is now 1/1 and dies in the opponent's end step to the second counter: a Slug.
    let s = advance_until(&s, |n| {
        n.turn.number == 2 && n.turn.step == Step::End && n.priority.is_some()
    });
    let s = settle(&s);
    assert_eq!(slime(&s, angel), 2);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(2)));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    let _ = cub;
    let slugs = named(&s, P0, "Slug Token");
    assert_eq!(slugs.len(), 1);
    let hand = s.player(P0).hand.len();
    let index = ability_index(&s, toxrill, "Sacrifice a Slug");
    // The opponent's end step: they pass priority to you.
    let mut s = act(&s, GameAction::pass(P1));
    s.player_mut(P0).mana_pool.add(ManaType::Blue, 1);
    s.player_mut(P0).mana_pool.add(ManaType::Black, 1);
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(slugs[0])],
        ..Payment::from_pool()
    };
    let s = settle(&activate(&s, P0, toxrill, index, vec![], pay).unwrap());
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Fell Stinger: exploit, and "When this creature exploits a creature,
/// target player draws two cards and loses 2 life." (rule 702.110b)
#[test]
fn fell_stinger_exploits_to_draw_two() {
    let s = Scenario::new()
        .hand(P0, &[FELL_STINGER])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &FELL_STINGER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    let s = choose_targets(&s, P0, vec![Target::Player(P0)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
    let stinger = s.find_on_battlefield(P0, &FELL_STINGER).unwrap();
    assert!(s.has_keyword(stinger, Keyword::Deathtouch));
}

// ----- Cleave and exploit black cards ---------------------------------------------------

fn cleaved() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Cleave),
        ..Payment::from_pool()
    }
}

fn exploit_first(s: &GameState, card: &OracleId, victim: ObjectId) -> GameState {
    let s = resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    choose(&s, P0, vec![victim])
}

#[test]
fn dread_fugue_takes_a_cheap_nonland_card_or_any_when_cleaved() {
    let s = Scenario::new()
        .hand(P0, &[DREAD_FUGUE])
        .hand(P1, &[ISLAND, LIGHTNING_BOLT, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let angel = s.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &DREAD_FUGUE).unwrap();
    let plain = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    // Only Lightning Bolt (mana value 1) qualifies, so it's the only choice.
    let plain = settle(&if plain.pending.is_some() {
        choose(&plain, P0, vec![bolt])
    } else {
        plain
    });
    assert!(plain.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    let cleaved =
        resolve_top(&cast_from(&s, P0, card, vec![Target::Player(P1)], cleaved()).unwrap());
    let cleaved = settle(&choose(&cleaved, P0, vec![angel]));
    assert!(cleaved.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn graf_reaver_exploits_a_planeswalker_and_pings_its_controller() {
    let s = Scenario::new()
        .hand(P0, &[GRAF_REAVER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P1, test_jace())
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let jace = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
    let s = exploit_first(&s, &GRAF_REAVER, bears);
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(jace)]));
    assert!(s.find_on_battlefield_named(P1, "Test Jace").is_none());
    let s = advance_until(&s, |n| n.turn.number == 3 && n.turn.step == Step::Upkeep);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 19, "1 damage at your upkeep");
}

#[test]
fn mindleech_ghoul_makes_each_opponent_exile_a_card() {
    let s = Scenario::new()
        .hand(P0, &[MINDLEECH_GHOUL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[ISLAND, FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let s = exploit_first(&s, &MINDLEECH_GHOUL, bears);
    let s = settle(&s);
    let s = settle(&choose(&s, P1, vec![island]));
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Island")
    );
}

#[test]
fn parasitic_grasp_hits_a_human_or_any_creature_when_cleaved() {
    let human = CardDefinition::creature(
        OracleId::new("test-human"),
        "Test Human",
        "{1}",
        &["Human"],
        2,
        3,
    );
    let s = Scenario::new()
        .hand(P0, &[PARASITIC_GRASP])
        .battlefield(P1, &[HILL_GIANT])
        .permanent(P1, human)
        .mana(P0, ManaType::Black, 3)
        .build();
    let h = s.find_on_battlefield_named(P1, "Test Human").unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s.find_in_hand(P0, &PARASITIC_GRASP).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let plain =
        settle(&cast_from(&s, P0, card, vec![Target::Object(h)], Payment::from_pool()).unwrap());
    assert!(
        plain
            .find_in_graveyard(P1, &OracleId::new("test-human"))
            .is_some()
    );
    assert_eq!(plain.player(P0).life, 23);
    let cleaved = settle(&cast_from(&s, P0, card, vec![Target::Object(giant)], cleaved()).unwrap());
    assert!(cleaved.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

#[test]
fn path_of_peril_destroys_small_creatures_or_all_when_cleaved() {
    let build = || {
        Scenario::new()
            .hand(P0, &[PATH_OF_PERIL])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Black, 3)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = build();
    let card = s.find_in_hand(P0, &PATH_OF_PERIL).unwrap();
    let plain = settle(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(plain.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        plain.find_on_battlefield(P1, &HILL_GIANT).is_some(),
        "mana value 4"
    );
    let cleaved = settle(&cast_from(&s, P0, card, vec![], cleaved()).unwrap());
    assert!(cleaved.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

#[test]
fn rot_tide_gargantua_makes_each_opponent_sacrifice_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[ROT_TIDE_GARGANTUA])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = exploit_first(&s, &ROT_TIDE_GARGANTUA, bears);
    let s = settle(&s);
    let s = settle(&choose(&s, P1, vec![giant]));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

// ----- Each player sacrifices at once (rule 101.4) ------------------------------

/// P0's "Whenever one or more creatures die, you gain 1 life.": a group of
/// creatures dying at the same time is one event, so one life.
fn sweep_mourner() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-mourner"), "Mourner", "{0}").with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::dies(ObjectFilter::creature())),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever one or more creatures die, you gain 1 life."),
    )
}

/// Resolves the stack, answering each sacrifice with creatures first and
/// declining each payment.
fn sweep_drive(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..60 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice:
                    EffectChoice::Sacrifice {
                        count, candidates, ..
                    },
                ..
            }) => {
                let mut picks = candidates.clone();
                picks.sort_by_key(|id| !s.object(*id).is_some_and(|o| o.card.is_creature()));
                picks.truncate(count);
                choose(&s, player, picks)
            }
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::PayCost { .. },
                ..
            }) => pay(&s, player, None),
            Some(_) => break,
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Henrika Domnathi (rule 101.4): "each player sacrifices a creature":
/// all at the same time, one event.
#[test]
fn henrika_domnathi_sacrifices_are_one_event() {
    let s = Scenario::new()
        .battlefield(P0, &[HENRIKA_DOMNATHI_HENRIKA_INFERNAL_SEER, BEAR_CUB])
        .permanent(P0, sweep_mourner())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let s = advance_until(&s, |n| {
        n.turn.step == Step::BeginningOfCombat && n.pending.is_some()
    });
    let s = sweep_drive(&option(&s, P0, 0));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).life, 21, "one event");
}

/// Headless Rider and Voldaren Bloodcaster: "this creature or another
/// nontoken ..." counts the creature itself even when it's a token copy.
#[test]
fn a_token_copy_counts_its_own_death() {
    for (card, made) in [
        (HEADLESS_RIDER, "Zombie Token"),
        (VOLDAREN_BLOODCASTER_BLOODBAT_SUMMONER, "Blood Token"),
    ] {
        let mut copy = cards::card(&card).unwrap();
        copy.is_token = true;
        let s = Scenario::new()
            .permanent(P0, copy)
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let id = bf(&s, P0, &card);
        let s = bolt(&s, Target::Object(id));
        assert_eq!(named(&s, P0, made).len(), 1, "{made}");
    }
}
