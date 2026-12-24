//! Behaviour tests for the black Hour of Devastation (HOU) cards, each
//! checked against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves everything on the stack, stopping at a pending decision.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn minus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::MinusOneMinusOne)
}

fn cycle(s: &GameState, player: PlayerId, card: ObjectId) -> GameState {
    let i = ability_index(s, card, "Cycling");
    settle(&activate(s, player, card, i, vec![], Payment::from_pool()).unwrap())
}

fn desert() -> CardDefinition {
    CardDefinition::land(OracleId::new("hou-b-desert"), "Test Desert").with_subtypes(&["Desert"])
}

fn refused(s: &GameState, player: PlayerId, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets { player, targets },
        &ApplyFlags::NONE,
    )
    .is_err()
}

// ----- Accursed Horde ----------------------------------------------------------------------

/// Accursed Horde: "{1}{B}: Target attacking Zombie gains indestructible
/// until end of turn." (It can target itself while attacking.)
#[test]
fn accursed_horde_protects_an_attacking_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[ACCURSED_HORDE, GRIZZLY_BEARS, SWAMP, SWAMP])
        .build();
    let horde = s.find_on_battlefield(P0, &ACCURSED_HORDE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let i = ability_index(&s, horde, "indestructible");
    // Not attacking yet.
    assert!(
        activate(
            &s,
            P0,
            horde,
            i,
            vec![Target::Object(horde)],
            Payment::tap(&swamps)
        )
        .is_err()
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[horde, bears], P1);
    // Only a Zombie.
    assert!(
        activate(
            &s,
            P0,
            horde,
            i,
            vec![Target::Object(bears)],
            Payment::tap(&swamps)
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            horde,
            i,
            vec![Target::Object(horde)],
            Payment::tap(&swamps),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(horde, Keyword::Indestructible));
}

// ----- Apocalypse Demon --------------------------------------------------------------------

#[test]
fn apocalypse_demon_is_as_big_as_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[APOCALYPSE_DEMON])
        .graveyard(P0, &[FOREST, MOUNTAIN, PLAINS])
        .graveyard(P1, &[SWAMP])
        .build();
    let demon = s.find_on_battlefield(P0, &APOCALYPSE_DEMON).unwrap();
    assert!(s.has_keyword(demon, Keyword::Flying));
    assert_eq!(stats(&s, demon), (Some(3), Some(3)));
}

/// "At the beginning of your upkeep, tap this creature unless you sacrifice
/// another creature."
#[test]
fn apocalypse_demon_taps_unless_you_sacrifice_another_creature() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[APOCALYPSE_DEMON, GRIZZLY_BEARS])
            .graveyard(P0, &[FOREST])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build()
    };
    let start = |s: &GameState| {
        let s = advance_until(s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
        resolve_top(&s)
    };
    let s = start(&build());
    let demon = s.find_on_battlefield(P0, &APOCALYPSE_DEMON).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let paid = choose(&s, P0, vec![bears]);
    assert!(paid.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(!paid.object(demon).unwrap().tapped);
    let declined = choose(&s, P0, vec![]);
    assert!(declined.object(demon).unwrap().tapped);
    assert!(declined.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Banewhip Punisher -------------------------------------------------------------------

#[test]
fn banewhip_punisher_marks_a_creature_and_destroys_a_marked_one() {
    let s = Scenario::new()
        .hand(P0, &[BANEWHIP_PUNISHER])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BANEWHIP_PUNISHER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    let s = option(&s, P0, 1);
    assert_eq!(minus(&s, angel), 1);
    let punisher = s.find_on_battlefield(P0, &BANEWHIP_PUNISHER).unwrap();
    let i = ability_index(&s, punisher, "Destroy target creature");
    assert!(
        activate(
            &s,
            P0,
            punisher,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            punisher,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &BANEWHIP_PUNISHER).is_some());
}

// ----- Bontu's Last Reckoning --------------------------------------------------------------

/// Bontu's Last Reckoning: destroy all creatures; lands you control don't
/// untap during your next untap step (even ones that enter later).
#[test]
fn bontus_last_reckoning_wipes_and_freezes_lands() {
    let s = Scenario::new()
        .hand(P0, &[BONTUS_LAST_RECKONING, FOREST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P0, &[MOUNTAIN])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &BONTUS_LAST_RECKONING,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    let s = play_land(&s, P0, &FOREST);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    assert!(s.object(mountain).unwrap().tapped);
    assert!(s.object(forest).unwrap().tapped, "a later land too");
}

// ----- Carrion Screecher -------------------------------------------------------------------

#[test]
fn carrion_screecher_is_a_three_one_flier() {
    let s = Scenario::new()
        .battlefield(P0, &[CARRION_SCREECHER])
        .build();
    let id = s.find_on_battlefield(P0, &CARRION_SCREECHER).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    assert_eq!(stats(&s, id), (Some(3), Some(1)));
}

// ----- Doomfall ----------------------------------------------------------------------------

#[test]
fn doomfall_makes_the_opponent_exile_a_creature_of_their_choice() {
    let s = Scenario::new()
        .hand(P0, &[DOOMFALL])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast_mode(
        &s,
        P0,
        &DOOMFALL,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_top(&s);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P1, vec![bears]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none(), "exiled");
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn doomfall_exiles_a_nonland_card_from_their_hand() {
    let s = Scenario::new()
        .hand(P0, &[DOOMFALL])
        .hand(P1, &[FOREST, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast_mode(
        &s,
        P0,
        &DOOMFALL,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(1),
    );
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let lions = s.find_in_hand(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a nonland card"
    );
    let s = choose(&s, P0, vec![lions]);
    assert!(s.find_in_hand(P1, &SAVANNAH_LIONS).is_none());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_none(), "exiled");
    assert_eq!(s.player(P1).hand.len(), 2);
}

// ----- Grisly Survivor ---------------------------------------------------------------------

#[test]
fn grisly_survivor_grows_when_you_cycle() {
    let s = Scenario::new()
        .battlefield(P0, &[GRISLY_SURVIVOR])
        .hand(P0, &[WINGED_SHEPHERD])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let survivor = s.find_on_battlefield(P0, &GRISLY_SURVIVOR).unwrap();
    let card = s.find_in_hand(P0, &WINGED_SHEPHERD).unwrap();
    let s = cycle(&s, P0, card);
    assert_eq!(stats(&s, survivor), (Some(4), Some(3)));
}

// ----- Hour of Glory -----------------------------------------------------------------------

/// Hour of Glory: exile target creature. If it was a God, its controller
/// reveals their hand and exiles all cards from it with the same name.
#[test]
fn hour_of_glory_exiles_a_god_and_its_namesakes_from_hand() {
    let s = Scenario::new()
        .hand(P0, &[HOUR_OF_GLORY])
        .battlefield(P1, &[OKETRA_THE_TRUE])
        .hand(P1, &[OKETRA_THE_TRUE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let god = s.find_on_battlefield(P1, &OKETRA_THE_TRUE).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &HOUR_OF_GLORY,
        vec![Target::Object(god)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &OKETRA_THE_TRUE).is_none());
    assert!(s.find_in_hand(P1, &OKETRA_THE_TRUE).is_none());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_in_graveyard(P1, &OKETRA_THE_TRUE).is_none(),
        "exiled"
    );
}

#[test]
fn hour_of_glory_leaves_the_hand_alone_for_a_non_god() {
    let s = Scenario::new()
        .hand(P0, &[HOUR_OF_GLORY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &HOUR_OF_GLORY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

// ----- Lethal Sting ------------------------------------------------------------------------

/// Lethal Sting: as an additional cost, put a -1/-1 counter on a creature
/// you control; destroy target creature.
#[test]
fn lethal_sting_needs_a_creature_to_blight() {
    let s = Scenario::new()
        .hand(P0, &[LETHAL_STING])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LETHAL_STING,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = Scenario::new()
        .hand(P0, &[LETHAL_STING])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LETHAL_STING,
        vec![Target::Object(angel)],
        Payment {
            additional: vec![AdditionalCost::Blight(bears)],
            ..Payment::from_pool()
        },
    ));
    assert_eq!(minus(&s, bears), 1);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

// ----- Liliana's Defeat --------------------------------------------------------------------

#[test]
fn lilianas_defeat_destroys_black_permanents_and_punishes_a_liliana() {
    let s = Scenario::new()
        .hand(P0, &[LILIANAS_DEFEAT])
        .battlefield(
            P1,
            &[GRIZZLY_BEARS, LILIANA_DEATHS_MAJESTY, CURSED_MINOTAUR],
        )
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lili = s.find_on_battlefield(P1, &LILIANA_DEATHS_MAJESTY).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LILIANAS_DEFEAT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &LILIANAS_DEFEAT,
        vec![Target::Object(lili)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &LILIANA_DEATHS_MAJESTY).is_some());
    assert_eq!(s.player(P1).life, 17);
    // A black creature that isn't a Liliana: no life loss.
    let s = Scenario::new()
        .hand(P0, &[LILIANAS_DEFEAT])
        .battlefield(P1, &[CURSED_MINOTAUR])
        .mana(P0, ManaType::Black, 1)
        .build();
    let minotaur = s.find_on_battlefield(P1, &CURSED_MINOTAUR).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LILIANAS_DEFEAT,
        vec![Target::Object(minotaur)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &CURSED_MINOTAUR).is_some());
    assert_eq!(s.player(P1).life, 20);
}

// ----- Lurching Rotbeast -------------------------------------------------------------------

#[test]
fn lurching_rotbeast_cycles() {
    let s = Scenario::new()
        .hand(P0, &[LURCHING_ROTBEAST])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let card = s.find_in_hand(P0, &LURCHING_ROTBEAST).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = Scenario::new()
        .battlefield(P0, &[LURCHING_ROTBEAST])
        .build();
    let id = s.find_on_battlefield(P0, &LURCHING_ROTBEAST).unwrap();
    assert_eq!(stats(&s, id), (Some(4), Some(2)));
}

// ----- Marauding Boneslasher ---------------------------------------------------------------

#[test]
fn marauding_boneslasher_blocks_only_with_another_zombie() {
    let blocks = |others: &[OracleId]| {
        let mut p1 = vec![MARAUDING_BONESLASHER];
        p1.extend_from_slice(others);
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &p1)
            .build();
        let attacker = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let blocker = s.find_on_battlefield(P1, &MARAUDING_BONESLASHER).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[attacker], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        apply(
            &s,
            GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!blocks(&[SAVANNAH_LIONS]));
    assert!(blocks(&[DUTIFUL_SERVANTS]));
}

// ----- Moaning Wall ------------------------------------------------------------------------

#[test]
fn moaning_wall_defends_and_cycles() {
    let s = Scenario::new().battlefield(P0, &[MOANING_WALL]).build();
    let wall = s.find_on_battlefield(P0, &MOANING_WALL).unwrap();
    assert!(s.has_keyword(wall, Keyword::Defender));
    assert_eq!(stats(&s, wall), (Some(0), Some(5)));
    let s = Scenario::new()
        .hand(P0, &[MOANING_WALL])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &MOANING_WALL).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Razaketh, the Foulblooded -----------------------------------------------------------

#[test]
fn razaketh_trades_a_creature_and_life_for_a_tutor() {
    let s = Scenario::new()
        .battlefield(P0, &[RAZAKETH_THE_FOULBLOODED, GRIZZLY_BEARS])
        .library(P0, &[FOREST, SERRA_ANGEL])
        .build();
    let razaketh = s
        .find_on_battlefield(P0, &RAZAKETH_THE_FOULBLOODED)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(razaketh, Keyword::Flying));
    assert!(s.has_keyword(razaketh, Keyword::Trample));
    let i = ability_index(&s, razaketh, "Search your library");
    assert!(
        activate(
            &s,
            P0,
            razaketh,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(razaketh)],
                ..Payment::default()
            }
        )
        .is_err(),
        "another creature"
    );
    let s = activate(
        &s,
        P0,
        razaketh,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bears)],
            ..Payment::default()
        },
    )
    .unwrap();
    let s = settle(&s);
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).life, 18);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Razaketh's Rite ---------------------------------------------------------------------

#[test]
fn razakeths_rite_tutors_and_cycles() {
    let s = Scenario::new()
        .hand(P0, &[RAZAKETHS_RITE])
        .library(P0, &[FOREST, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = settle(&cast(&s, P0, &RAZAKETHS_RITE, vec![], Payment::from_pool()));
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    let s = Scenario::new()
        .hand(P0, &[RAZAKETHS_RITE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let card = s.find_in_hand(P0, &RAZAKETHS_RITE).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Ruin Rat ----------------------------------------------------------------------------

#[test]
fn ruin_rat_exiles_a_card_from_an_opponents_graveyard_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[RUIN_RAT])
        .hand(P0, &[MURDER])
        .graveyard(P0, &[FOREST])
        .graveyard(P1, &[MOUNTAIN])
        .mana(P0, ManaType::Black, 3)
        .build();
    let rat = s.find_on_battlefield(P0, &RUIN_RAT).unwrap();
    assert!(s.has_keyword(rat, Keyword::Deathtouch));
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(rat)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let own = s.find_in_graveyard(P0, &FOREST).unwrap();
    assert!(
        refused(&s, P0, vec![Target::Object(own)]),
        "an opponent's graveyard"
    );
    let theirs = s.find_in_graveyard(P1, &MOUNTAIN).unwrap();
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(theirs)]));
    assert!(s.find_in_graveyard(P1, &MOUNTAIN).is_none());
}

// ----- Scrounger of Souls ------------------------------------------------------------------

#[test]
fn scrounger_of_souls_has_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[SCROUNGER_OF_SOULS])
        .build();
    let id = s.find_on_battlefield(P0, &SCROUNGER_OF_SOULS).unwrap();
    assert!(s.has_keyword(id, Keyword::Lifelink));
    assert_eq!(stats(&s, id), (Some(3), Some(4)));
}

// ----- Torment of Hailfire -----------------------------------------------------------------

/// Torment of Hailfire: repeat X times: each opponent loses 3 life unless
/// they sacrifice a nonland permanent or discard a card.
#[test]
fn torment_of_hailfire_repeats_the_choice_x_times() {
    let s = Scenario::new()
        .hand(P0, &[TORMENT_OF_HAILFIRE])
        .hand(P1, &[FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = cast_x(
        &s,
        P0,
        &TORMENT_OF_HAILFIRE,
        vec![],
        2,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    // First: discard the Forest.
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = choose(&s, P1, vec![forest]);
    assert_eq!(s.player(P1).life, 20);
    // Second: decline.
    let s = choose(&s, P1, vec![]);
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn torment_of_hailfire_with_x_zero_does_nothing() {
    let s = Scenario::new()
        .hand(P0, &[TORMENT_OF_HAILFIRE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = settle(&cast_x(
        &s,
        P0,
        &TORMENT_OF_HAILFIRE,
        vec![],
        0,
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).life, 20);
}

// ----- Torment of Scarabs ------------------------------------------------------------------

#[test]
fn torment_of_scarabs_torments_the_enchanted_player_each_upkeep() {
    let s = Scenario::new()
        .hand(P0, &[TORMENT_OF_SCARABS])
        .hand(P1, &[FOREST])
        .mana(P0, ManaType::Black, 4)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &TORMENT_OF_SCARABS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let s = choose(&s, P1, vec![]);
    assert_eq!(s.player(P1).life, 17);
}

// ----- Torment of Venom --------------------------------------------------------------------

#[test]
fn torment_of_venom_marks_a_creature_and_torments_its_controller() {
    let s = Scenario::new()
        .hand(P0, &[TORMENT_OF_VENOM])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TORMENT_OF_VENOM,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(minus(&s, angel), 3);
    // Another nonland permanent only: the target itself can't be sacrificed.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![angel]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P1, vec![bears]);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn torment_of_venom_costs_three_life_when_declined() {
    let s = Scenario::new()
        .hand(P0, &[TORMENT_OF_VENOM])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TORMENT_OF_VENOM,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose(&s, P1, vec![])
    } else {
        s
    };
    assert_eq!(s.player(P1).life, 17);
}

// ----- Vile Manifestation ------------------------------------------------------------------

#[test]
fn vile_manifestation_counts_cycling_cards_in_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[VILE_MANIFESTATION])
        .graveyard(P0, &[WINGED_SHEPHERD, CENSOR, GRIZZLY_BEARS])
        .graveyard(P1, &[SHIMMERSCALE_DRAKE])
        .build();
    let id = s.find_on_battlefield(P0, &VILE_MANIFESTATION).unwrap();
    assert_eq!(stats(&s, id), (Some(2), Some(4)));
    let s = Scenario::new()
        .hand(P0, &[VILE_MANIFESTATION])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &VILE_MANIFESTATION).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Without Weakness --------------------------------------------------------------------

#[test]
fn without_weakness_protects_your_creature_and_cycles() {
    let s = Scenario::new()
        .hand(P0, &[WITHOUT_WEAKNESS, MURDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &WITHOUT_WEAKNESS,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &WITHOUT_WEAKNESS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = Scenario::new()
        .hand(P0, &[WITHOUT_WEAKNESS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &WITHOUT_WEAKNESS).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Wretched Camel ----------------------------------------------------------------------

#[test]
fn wretched_camel_makes_a_player_discard_when_it_dies_with_a_desert() {
    let run = |with_desert: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[WRETCHED_CAMEL])
            .hand(P0, &[MURDER])
            .hand(P1, &[FOREST])
            .mana(P0, ManaType::Black, 3);
        if with_desert {
            sc = sc.card_in_graveyard(P0, desert());
        }
        let s = sc.build();
        let camel = s.find_on_battlefield(P0, &WRETCHED_CAMEL).unwrap();
        let s = cast(
            &s,
            P0,
            &MURDER,
            vec![Target::Object(camel)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        if s.pending.is_some() {
            settle(&resolve_top(&choose_targets(
                &s,
                P0,
                vec![Target::Player(P1)],
            )))
        } else {
            settle(&s)
        }
    };
    let s = run(true);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    let s = run(false);
    assert!(s.find_in_hand(P1, &FOREST).is_some());
}

// ----- Wasp of the Bitter End --------------------------------------------------------------

fn bolas() -> CardDefinition {
    CardDefinition::planeswalker(
        OracleId::new("hou-b-bolas"),
        "Test Bolas",
        "{0}",
        "Bolas",
        3,
    )
}

#[test]
fn wasp_of_the_bitter_end_trades_for_a_creature_when_you_cast_a_bolas() {
    for sacrifice in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[WASP_OF_THE_BITTER_END])
            .battlefield(P1, &[SERRA_ANGEL])
            .card_in_hand(P0, bolas())
            .build();
        let wasp = s.find_on_battlefield(P0, &WASP_OF_THE_BITTER_END).unwrap();
        assert!(s.has_keyword(wasp, Keyword::Flying));
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = cast(
            &s,
            P0,
            &OracleId::new("hou-b-bolas"),
            vec![],
            Payment::default(),
        );
        let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
        let s = resolve_top(&s);
        let s = if sacrifice {
            choose(&s, P0, vec![wasp])
        } else {
            choose(&s, P0, vec![])
        };
        assert_eq!(
            s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(),
            sacrifice,
            "destroyed only if sacrificed"
        );
        assert_eq!(
            s.find_on_battlefield(P0, &WASP_OF_THE_BITTER_END).is_some(),
            !sacrifice
        );
    }
}

/// Khenra Eternal: afflict 1: blocked, the defending player loses 1 life.
#[test]
fn khenra_eternal_afflicts_one() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[KHENRA_ETERNAL])
            .battlefield(P1, &[BEAR_CUB])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &KHENRA_ETERNAL).unwrap();
    let blocker = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[id], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = resolve_top(&block(&s, P1, blocker, id));
    assert_eq!(s.player(P1).life, 19);
}

/// Dreamstealer (menace): dealing combat damage to a player, that player
/// discards that many cards; eternalized, four.
#[test]
fn dreamstealer_makes_the_player_discard_that_many() {
    let s = Scenario::new()
        .graveyard(P0, &[DREAMSTEALER])
        .hand(P1, &[SHOCK, CANCEL, FOREST, GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = activate_from_graveyard(&s, P0, &DREAMSTEALER, "Eternalize", Payment::from_pool());
    let token = s.find_on_battlefield_named(P0, "Dreamstealer").unwrap();
    assert!(s.has_keyword(token, Keyword::Menace));
    // The token has no haste, so it attacks on P0's next turn.
    let s = advance_until(&s, |s| s.turn.active_player == P0 && s.turn.number > 1);
    let s = hit_unblocked(&s, token);
    let s = resolve_top(&s);
    let hand = s.player(P1).hand.clone();
    let s = if s.pending.is_some() {
        choose(&s, P1, hand[..4].to_vec())
    } else {
        s
    };
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P1).hand.len(), hand.len() - 4);
}

/// Ammit Eternal: afflict 3; an opponent casting a spell puts a -1/-1
/// counter on it; dealing combat damage to a player removes them all.
#[test]
fn ammit_eternal_shrinks_on_spells_and_heals_on_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[AMMIT_ETERNAL])
        .counters(P0, &AMMIT_ETERNAL, CounterKind::MinusOneMinusOne, 2)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let id = s.find_on_battlefield(P0, &AMMIT_ETERNAL).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(
        s.object(id)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        3
    );
    let s = resolve_top(&s);
    let s = hit_unblocked(&s, id);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(
        s.object(id)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        0
    );
}

/// Merciless Eternal: afflict 2; {2}{B}, discard a card: +2/+2.
#[test]
fn merciless_eternal_pumps_for_a_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[MERCILESS_ETERNAL])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let id = s.find_on_battlefield(P0, &MERCILESS_ETERNAL).unwrap();
    let i = ability_index(&s, id, "{2}{B}, Discard");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, id, i, vec![], pay).unwrap());
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(4)));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}
