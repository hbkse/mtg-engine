//! The Brothers' War (BRO): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The tokens with this name `player` controls.
fn tokens_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == name && o.card.is_token && o.controller == player)
        .map(|o| o.id)
        .collect()
}

fn powerstones(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    tokens_named(s, player, "Powerstone Token")
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn damage_on(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).unwrap().damage
}

// ----- Roc Hunter ---------------------------------------------------------------

/// A 3/1 Human Soldier with reach.
#[test]
fn roc_hunter_has_reach() {
    let s = Scenario::new().battlefield(P0, &[ROC_HUNTER]).build();
    let hunter = s.find_on_battlefield(P0, &ROC_HUNTER).unwrap();
    assert!(s.has_keyword(hunter, Keyword::Reach));
    assert_eq!((s.power(hunter), s.toughness(hunter)), (Some(3), Some(1)));
}

// ----- Conscripted Infantry -----------------------------------------------------

/// "When this creature dies, create a 1/1 colorless Soldier artifact
/// creature token."
#[test]
fn conscripted_infantry_leaves_a_soldier_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[CONSCRIPTED_INFANTRY])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let infantry = s.find_on_battlefield(P0, &CONSCRIPTED_INFANTRY).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![obj(infantry)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &CONSCRIPTED_INFANTRY).is_some());
    let soldiers = tokens_named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 1);
    let soldier = soldiers[0];
    assert_eq!((s.power(soldier), s.toughness(soldier)), (Some(1), Some(1)));
    assert!(s.object(soldier).unwrap().card.has_type(CardType::Artifact));
}

// ----- Dwarven Forge-Chanter ----------------------------------------------------

/// "Ward—Pay 2 life": an opponent's Shock is countered unless they pay.
#[test]
fn dwarven_forge_chanter_ward_costs_two_life() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DWARVEN_FORGE_CHANTER])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let chanter = s.find_on_battlefield(P0, &DWARVEN_FORGE_CHANTER).unwrap();
    // Paid: the Shock resolves (3 toughness, 2 damage) and P1 is at 18.
    let s1 = cast(&s, P1, &SHOCK, vec![obj(chanter)], Payment::from_pool());
    let s1 = settle(&pay(&settle(&s1), P1, Some(Payment::default())));
    assert_eq!(s1.player(P1).life, 18);
    assert_eq!(damage_on(&s1, chanter), 2);
    // Declined: the Shock is countered.
    let s2 = cast(&s, P1, &SHOCK, vec![obj(chanter)], Payment::from_pool());
    let s2 = settle(&pay(&settle(&s2), P1, None));
    assert_eq!(s2.player(P1).life, 20);
    assert_eq!(damage_on(&s2, chanter), 0);
    assert!(s2.find_in_graveyard(P1, &SHOCK).is_some());
}

/// Prowess: a noncreature spell gives +1/+1; a creature spell doesn't.
#[test]
fn dwarven_forge_chanter_has_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[DWARVEN_FORGE_CHANTER])
        .hand(P0, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let chanter = s.find_on_battlefield(P0, &DWARVEN_FORGE_CHANTER).unwrap();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!((s.power(chanter), s.toughness(chanter)), (Some(1), Some(3)));
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(chanter), s.toughness(chanter)), (Some(2), Some(4)));
}

// ----- Fallaji Chaindancer ------------------------------------------------------

/// "{2}: This creature gains double strike until end of turn."
#[test]
fn fallaji_chaindancer_gains_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[FALLAJI_CHAINDANCER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let dancer = s.find_on_battlefield(P0, &FALLAJI_CHAINDANCER).unwrap();
    assert!(!s.has_keyword(dancer, Keyword::DoubleStrike));
    let i = ability_index(&s, dancer, "double strike");
    let s = resolve_top(&activate(&s, P0, dancer, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(dancer, Keyword::DoubleStrike));
}

// ----- Horned Stoneseeker -------------------------------------------------------

/// Menace; enters with a tapped Powerstone; when it leaves, sacrifice a
/// Powerstone (only a Powerstone: another artifact stays).
#[test]
fn horned_stoneseeker_makes_and_sacrifices_a_powerstone() {
    let s = Scenario::new()
        .hand(P0, &[HORNED_STONESEEKER, SHOCK])
        .battlefield(P0, &[SOL_RING])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &HORNED_STONESEEKER,
        vec![],
        Payment::from_pool(),
    ));
    let seeker = s.find_on_battlefield(P0, &HORNED_STONESEEKER).unwrap();
    assert!(s.has_keyword(seeker, Keyword::Menace));
    let stones = powerstones(&s, P0);
    assert_eq!(stones.len(), 1);
    assert!(s.object(stones[0]).unwrap().tapped);
    // Shock it (2/2): the Powerstone is sacrificed, Sol Ring stays.
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![obj(seeker)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &HORNED_STONESEEKER).is_some());
    assert!(powerstones(&s, P0).is_empty());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

// ----- Goblin Blast-Runner ------------------------------------------------------

/// 1/2; +2/+0 and menace once you've sacrificed a permanent this turn.
#[test]
fn goblin_blast_runner_needs_a_sacrifice_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_BLAST_RUNNER, BITTER_REUNION])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let runner = s.find_on_battlefield(P0, &GOBLIN_BLAST_RUNNER).unwrap();
    assert_eq!((s.power(runner), s.toughness(runner)), (Some(1), Some(2)));
    assert!(!s.has_keyword(runner, Keyword::Menace));
    let reunion = s.find_on_battlefield(P0, &BITTER_REUNION).unwrap();
    let i = ability_index(&s, reunion, "Sacrifice this enchantment");
    let s = resolve_top(&activate(&s, P0, reunion, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(runner), s.toughness(runner)), (Some(3), Some(2)));
    assert!(s.has_keyword(runner, Keyword::Menace));
}

/// An opponent's sacrifice doesn't count: "you sacrificed".
#[test]
fn goblin_blast_runner_ignores_an_opponents_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_BLAST_RUNNER])
        .battlefield(P1, &[BITTER_REUNION])
        .active_player(P1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let runner = s.find_on_battlefield(P0, &GOBLIN_BLAST_RUNNER).unwrap();
    let reunion = s.find_on_battlefield(P1, &BITTER_REUNION).unwrap();
    let i = ability_index(&s, reunion, "Sacrifice this enchantment");
    let s = resolve_top(&activate(&s, P1, reunion, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(runner), s.toughness(runner)), (Some(1), Some(2)));
}

// ----- Arms Race ----------------------------------------------------------------

fn arms_race_scenario() -> GameState {
    Scenario::new()
        .battlefield(P0, &[ARMS_RACE])
        .hand(P0, &[SOL_RING, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build()
}

/// An artifact card from hand enters with haste (no end-of-turn duration)
/// and is sacrificed at the beginning of the next end step.
#[test]
fn arms_race_puts_an_artifact_in_and_sacrifices_it() {
    let s = arms_race_scenario();
    let race = s.find_on_battlefield(P0, &ARMS_RACE).unwrap();
    let ring = s.find_in_hand(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, race, "artifact card from your hand");
    let s = resolve_top(&activate(&s, P0, race, i, vec![], Payment::from_pool()).unwrap());
    // Only the artifact card is a choice; the creature isn't.
    let s = choose(&s, P0, vec![ring]);
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    assert!(s.has_keyword(ring, Keyword::Haste));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
}

/// "You may": declining leaves the card in hand and sacrifices nothing.
#[test]
fn arms_race_may_decline() {
    let s = arms_race_scenario();
    let race = s.find_on_battlefield(P0, &ARMS_RACE).unwrap();
    let i = ability_index(&s, race, "artifact card from your hand");
    let s = resolve_top(&activate(&s, P0, race, i, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    let s = through_end_step(&s);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
}

/// With no artifact card in hand nothing happens (a creature card isn't put in).
#[test]
fn arms_race_needs_an_artifact_card() {
    let s = Scenario::new()
        .battlefield(P0, &[ARMS_RACE])
        .hand(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let race = s.find_on_battlefield(P0, &ARMS_RACE).unwrap();
    let i = ability_index(&s, race, "artifact card from your hand");
    let s = resolve_top(&activate(&s, P0, race, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Bitter Reunion -----------------------------------------------------------

fn bitter_reunion_cast() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[BITTER_REUNION, GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Red, 2)
        .build();
    settle(&cast(&s, P0, &BITTER_REUNION, vec![], Payment::from_pool()))
}

/// "You may discard a card. If you do, draw two cards."
#[test]
fn bitter_reunion_discards_to_draw_two() {
    let s = bitter_reunion_cast();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn bitter_reunion_declined_discard_draws_nothing() {
    let s = bitter_reunion_cast();
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).library.len(), 3);
}

/// With an empty hand there is nothing to discard, so nothing is drawn.
#[test]
fn bitter_reunion_with_no_card_to_discard_draws_nothing() {
    let s = Scenario::new()
        .hand(P0, &[BITTER_REUNION])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = settle(&cast(&s, P0, &BITTER_REUNION, vec![], Payment::from_pool()));
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// "{1}, Sacrifice this enchantment: Creatures you control gain haste until
/// end of turn": only creatures you control as it resolves.
#[test]
fn bitter_reunion_gives_your_creatures_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[BITTER_REUNION, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GRAY_OGRE])
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let reunion = s.find_on_battlefield(P0, &BITTER_REUNION).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, reunion, "Sacrifice this enchantment");
    let s = resolve_top(&activate(&s, P0, reunion, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &BITTER_REUNION).is_some());
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert!(!s.has_keyword(giant, Keyword::Haste));
    // A creature that arrives later doesn't get it (611.2c).
    let s = settle(&cast(&s, P0, &GRAY_OGRE, vec![], Payment::from_pool()));
    let ogre = s.find_on_battlefield(P0, &GRAY_OGRE).unwrap();
    assert!(!s.has_keyword(ogre, Keyword::Haste));
}

// ----- Brotherhood's End --------------------------------------------------------

fn brotherhoods_end_scenario() -> GameState {
    Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING, JUGGERNAUT])
        .battlefield(P1, &[HILL_GIANT, ORNITHOPTER])
        .permanent(P1, test_jace())
        .hand(P0, &[BROTHERHOODS_END])
        .mana(P0, ManaType::Red, 3)
        .build()
}

/// Mode 1: 3 damage to each creature and each planeswalker (both sides).
#[test]
fn brotherhoods_end_damages_creatures_and_planeswalkers() {
    let s = brotherhoods_end_scenario();
    let s = settle(&cast_mode(
        &s,
        P0,
        &BROTHERHOODS_END,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    // Ornithopter 0/2 dies; Juggernaut 5/3 dies; the planeswalker (3) dies.
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert!(s.find_on_battlefield(P0, &JUGGERNAUT).is_none());
    assert!(
        s.permanents()
            .all(|o| !o.card.has_type(CardType::Planeswalker))
    );
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Mode 2: destroy all artifacts with mana value 3 or less; nothing else.
#[test]
fn brotherhoods_end_destroys_cheap_artifacts() {
    let s = brotherhoods_end_scenario();
    let s = settle(&cast_mode(
        &s,
        P0,
        &BROTHERHOODS_END,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert!(
        s.find_on_battlefield(P0, &JUGGERNAUT).is_some(),
        "mana value 4"
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

// ----- Draconic Destiny ---------------------------------------------------------

fn draconic_destiny_on_bears() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[DRACONIC_DESTINY, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DRACONIC_DESTINY,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    (s, bears)
}

/// +1/+1, flying, haste, "{1}: +1/+0", and a Dragon in addition.
#[test]
fn draconic_destiny_makes_a_hasty_flying_dragon() {
    let (s, bears) = draconic_destiny_on_bears();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.has_keyword(bears, Keyword::Haste));
    let characteristics = s.characteristics(bears).unwrap();
    assert!(characteristics.has_subtype("Dragon"));
    assert!(characteristics.has_subtype("Bear"));
    let i = ability_index(&s, bears, "+1/+0");
    let s = resolve_top(&activate(&s, P0, bears, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(3)));
}

/// "When enchanted creature dies, return this card to its owner's hand."
#[test]
fn draconic_destiny_returns_to_hand_when_the_creature_dies() {
    let (s, bears) = draconic_destiny_on_bears();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &DRACONIC_DESTINY).is_some());
    assert!(s.find_in_graveyard(P0, &DRACONIC_DESTINY).is_none());
}

// ----- Excavation Explosion -----------------------------------------------------

/// 3 damage to any target and a tapped Powerstone.
#[test]
fn excavation_explosion_hits_a_player_and_makes_a_powerstone() {
    let s = Scenario::new()
        .hand(P0, &[EXCAVATION_EXPLOSION])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &EXCAVATION_EXPLOSION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    let stones = powerstones(&s, P0);
    assert_eq!(stones.len(), 1);
    assert!(s.object(stones[0]).unwrap().tapped);
}

#[test]
fn excavation_explosion_can_kill_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[EXCAVATION_EXPLOSION])
        .mana(P0, ManaType::Red, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &EXCAVATION_EXPLOSION,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(powerstones(&s, P0).len(), 1);
}

// ----- The Fall of Kroog --------------------------------------------------------

fn fall_of_kroog_scenario() -> GameState {
    Scenario::new()
        .battlefield(P0, &[MOUNTAIN, GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST, ISLAND, GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[THE_FALL_OF_KROOG])
        .mana(P0, ManaType::Red, 6)
        .build()
}

/// Destroys the chosen land of the chosen opponent, 3 damage to them and 1
/// to each creature they control (not yours).
#[test]
fn the_fall_of_kroog_hits_the_opponent() {
    let s = fall_of_kroog_scenario();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &THE_FALL_OF_KROOG,
        vec![Target::Player(P1), obj(forest)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_some());
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(damage_on(&s, theirs), 1);
    assert_eq!(damage_on(&s, giant), 1);
    assert_eq!(damage_on(&s, mine), 0);
}

/// "Target opponent" and "land that player controls": you and your lands
/// are refused.
#[test]
fn the_fall_of_kroog_refuses_you_and_your_lands() {
    let s = fall_of_kroog_scenario();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &THE_FALL_OF_KROOG,
            vec![Target::Player(P0), obj(mountain)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &THE_FALL_OF_KROOG,
            vec![Target::Player(P1), obj(mountain)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &THE_FALL_OF_KROOG,
            vec![Target::Player(P1), obj(forest)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

// ----- Feldon, Ronom Excavator --------------------------------------------------

/// Haste, can't block; dealt 2 damage (it dies): exile that many cards from
/// the top, choose one, and it may be played until the end of your next
/// turn.
#[test]
fn feldon_exiles_cards_equal_to_the_damage_and_lets_you_play_one() {
    let s = Scenario::new()
        .battlefield(P0, &[FELDON_RONOM_EXCAVATOR])
        .hand(P0, &[SHOCK])
        .library(P0, &[MOUNTAIN, FOREST, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let feldon = s.find_on_battlefield(P0, &FELDON_RONOM_EXCAVATOR).unwrap();
    assert!(s.has_keyword(feldon, Keyword::Haste));
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![obj(feldon)],
        Payment::from_pool(),
    ));
    assert_eq!(s.exile.len(), 2, "exiled that many cards");
    assert_eq!(s.player(P0).library.len(), 1);
    let mountain = exiled(&s, &MOUNTAIN);
    let forest = exiled(&s, &FOREST);
    let s = choose(&s, P0, vec![mountain]);
    // The chosen card can be played; the other can't.
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = act(&s, GameAction::play_land(P0, mountain).build());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// "Feldon can't block."
#[test]
fn feldon_cant_block() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[FELDON_RONOM_EXCAVATOR])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let feldon = s.find_on_battlefield(P1, &FELDON_RONOM_EXCAVATOR).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: feldon,
                    attacker: bears
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Mechanized Warfare -------------------------------------------------------

/// A red source you control deals one more damage to an opponent or their
/// permanents; your own player and permanents get no bonus.
#[test]
fn mechanized_warfare_adds_one_to_red_damage_against_opponents() {
    let s = Scenario::new()
        .battlefield(P0, &[MECHANIZED_WARFARE, HILL_GIANT])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let to_player = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(to_player.player(P1).life, 17, "2 plus 1");
    let to_creature = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    assert!(
        to_creature.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        "3 damage kills a 3/3: 2 plus 1"
    );
    // Your own player and creature: no bonus.
    let own_player = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(own_player.player(P0).life, 18);
    let own_creature = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(damage_on(&own_creature, bears), 2);
}

/// An opponent's red source isn't "a source you control".
#[test]
fn mechanized_warfare_ignores_the_opponents_sources() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MECHANIZED_WARFARE])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18);
}

/// Combat damage too: an artifact source (colorless Juggernaut) deals one
/// more, a green nonartifact creature doesn't.
#[test]
fn mechanized_warfare_applies_to_artifact_sources_and_combat_damage() {
    let build = |card: OracleId| {
        Scenario::new()
            .battlefield(P0, &[MECHANIZED_WARFARE, card])
            .build()
    };
    let s = build(JUGGERNAUT);
    let juggernaut = s.find_on_battlefield(P0, &JUGGERNAUT).unwrap();
    let s = hit_unblocked(&s, juggernaut);
    assert_eq!(s.player(P1).life, 14, "5 plus 1");
    let s = build(GRIZZLY_BEARS);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = hit_unblocked(&s, bears);
    assert_eq!(s.player(P1).life, 18, "a green creature: no bonus");
}

// ----- Mishra, Excavation Prodigy -----------------------------------------------

fn discarding(card: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    }
}

/// "{1}, {T}, Discard a card: Draw a card." Discarding an artifact card
/// adds {R}{R}; discarding anything else doesn't.
#[test]
fn mishra_excavation_prodigy_loots_and_adds_mana_for_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[MISHRA_EXCAVATION_PRODIGY])
        .hand(P0, &[SOL_RING, GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mishra = s
        .find_on_battlefield(P0, &MISHRA_EXCAVATION_PRODIGY)
        .unwrap();
    assert!(s.has_keyword(mishra, Keyword::Haste));
    let i = ability_index(&s, mishra, "Discard a card");
    let ring = s.find_in_hand(P0, &SOL_RING).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    // A nonartifact discard: a card drawn, no mana.
    let plain = settle(&activate(&s, P0, mishra, i, vec![], discarding(bears)).unwrap());
    assert_eq!(plain.player(P0).mana_pool.total(), 0);
    assert!(plain.find_in_hand(P0, &FOREST).is_some());
    // An artifact discard: {R}{R}.
    let artifact = settle(&activate(&s, P0, mishra, i, vec![], discarding(ring)).unwrap());
    assert_eq!(artifact.player(P0).mana_pool.get(ManaType::Red), 2);
    assert!(artifact.find_in_hand(P0, &FOREST).is_some());
}

/// "This ability triggers only once each turn": a second artifact discard
/// (here to Bitter Reunion) adds no more mana.
#[test]
fn mishra_excavation_prodigy_triggers_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[MISHRA_EXCAVATION_PRODIGY])
        .hand(P0, &[SOL_RING, ORNITHOPTER, BITTER_REUNION])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let mishra = s
        .find_on_battlefield(P0, &MISHRA_EXCAVATION_PRODIGY)
        .unwrap();
    let i = ability_index(&s, mishra, "Discard a card");
    let ring = s.find_in_hand(P0, &SOL_RING).unwrap();
    let s = settle(&activate(&s, P0, mishra, i, vec![], discarding(ring)).unwrap());
    // 2 red from before, plus {R}{R}.
    assert_eq!(s.player(P0).mana_pool.total(), 4);
    let s = settle(&cast(&s, P0, &BITTER_REUNION, vec![], Payment::from_pool()));
    let ornithopter = s.find_in_hand(P0, &ORNITHOPTER).unwrap();
    let s = settle(&choose(&s, P0, vec![ornithopter]));
    assert!(s.find_in_graveyard(P0, &ORNITHOPTER).is_some());
    // Reunion cost 2 of the 4; no second {R}{R}.
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

// ----- Mishra's Command ---------------------------------------------------------

fn mishras_command(s: &GameState, x: u32, modes: Vec<usize>, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand(P0, &MISHRAS_COMMAND).unwrap();
    act(
        s,
        GameAction::cast(P0, card)
            .modes(modes)
            .targets(targets)
            .x(x)
            .payment(Payment::from_pool())
            .build(),
    )
}

fn command_position() -> Scenario {
    Scenario::new()
        .hand(P0, &[MISHRAS_COMMAND, SOL_RING, ORNITHOPTER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Red, 3)
}

/// Modes one and two with X = 2: the player discards up to two cards and
/// draws that many; X damage to a creature.
#[test]
fn mishras_command_loots_and_deals_x_damage() {
    let s = command_position().build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let ring = s.find_in_hand(P0, &SOL_RING).unwrap();
    let ornithopter = s.find_in_hand(P0, &ORNITHOPTER).unwrap();
    let s = mishras_command(&s, 2, vec![0, 1], vec![Target::Player(P0), obj(giant)]);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![ring, ornithopter]);
    assert_eq!(s.player(P0).hand.len(), 2, "drew two");
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(damage_on(&s, giant), 2);
}

/// "They may discard up to X cards": declining draws nothing.
#[test]
fn mishras_command_discard_is_optional() {
    let s = command_position().build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = mishras_command(&s, 1, vec![0, 1], vec![Target::Player(P0), obj(giant)]);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_hand(P0, &FOREST).is_none());
    assert_eq!(damage_on(&s, giant), 1);
}

/// Modes three and four with X = 2: X damage to a planeswalker; a creature
/// gets +X/+0 and haste.
#[test]
fn mishras_command_hits_a_planeswalker_and_pumps() {
    let s = command_position().permanent(P1, test_jace()).build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let jace = s
        .permanents()
        .find(|o| o.card.has_type(CardType::Planeswalker))
        .unwrap()
        .id;
    let s = settle(&mishras_command(
        &s,
        2,
        vec![2, 3],
        vec![obj(jace), obj(bears)],
    ));
    assert_eq!(s.object(jace).unwrap().counter(&CounterKind::Loyalty), 1);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(2)));
    assert!(s.has_keyword(bears, Keyword::Haste));
}

/// Mode two refuses a planeswalker and mode three a creature.
#[test]
fn mishras_command_targets_are_per_mode() {
    let s = command_position().permanent(P1, test_jace()).build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let jace = s
        .permanents()
        .find(|o| o.card.has_type(CardType::Planeswalker))
        .unwrap()
        .id;
    let card = s.find_in_hand(P0, &MISHRAS_COMMAND).unwrap();
    let try_modes = |modes: Vec<usize>, targets: Vec<Target>| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .modes(modes)
                .targets(targets)
                .x(1)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_modes(vec![1, 3], vec![obj(jace), obj(giant)]).is_err());
    assert!(try_modes(vec![2, 3], vec![obj(giant), obj(giant)]).is_err());
    assert!(try_modes(vec![2, 3], vec![obj(jace), obj(giant)]).is_ok());
}

// ----- Mishra's Domination ------------------------------------------------------

/// "As long as you control enchanted creature, it gets +2/+2."
#[test]
fn mishras_domination_pumps_your_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MISHRAS_DOMINATION])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MISHRAS_DOMINATION,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
}

/// Otherwise it can't block: an opponent's creature gets no bonus and
/// can't block.
#[test]
fn mishras_domination_stops_an_opponents_creature_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MISHRAS_DOMINATION])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MISHRAS_DOMINATION,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(3), Some(3)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: giant,
                    attacker: bears
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// The condition is checked continuously: when the enchanted creature is
/// given away, it loses +2/+2 and can't block.
#[test]
fn mishras_domination_changes_when_control_changes() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, ROC_HUNTER])
        .hand(P0, &[MISHRAS_DOMINATION, HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let hunter = s.find_on_battlefield(P0, &ROC_HUNTER).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MISHRAS_DOMINATION,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(4));
    let s = give_away(&s, P0, bears);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[hunter], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: hunter
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Mishra's Onslaught -------------------------------------------------------

/// Mode one: two 1/1 colorless Soldier artifact creature tokens.
#[test]
fn mishras_onslaught_makes_two_soldiers() {
    let s = Scenario::new()
        .hand(P0, &[MISHRAS_ONSLAUGHT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = settle(&cast_mode(
        &s,
        P0,
        &MISHRAS_ONSLAUGHT,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(tokens_named(&s, P0, "Soldier Token").len(), 2);
}

/// Mode two: creatures you control get +2/+0 until end of turn, only the
/// ones there as it resolves.
#[test]
fn mishras_onslaught_pumps_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MISHRAS_ONSLAUGHT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&cast_mode(
        &s,
        P0,
        &MISHRAS_ONSLAUGHT,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(2)));
    assert_eq!(s.power(giant), Some(3));
    assert!(tokens_named(&s, P0, "Soldier Token").is_empty());
}

// ----- Over the Top -------------------------------------------------------------

/// Each player reveals as many cards as nonland permanents they control,
/// puts the permanent cards (lands too) onto the battlefield and the rest
/// into their graveyard.
#[test]
fn over_the_top_counts_each_players_nonland_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING, MOUNTAIN])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .hand(P0, &[OVER_THE_TOP])
        .library(P0, &[LLANOWAR_ELVES, SHOCK, ISLAND])
        .library(P1, &[SWAMP, SHOCK])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = cast(&s, P0, &OVER_THE_TOP, vec![], Payment::from_pool());
    // "All permanent cards revealed this way": nothing to choose.
    let s = resolve_top(&s);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    // P0 revealed two (nonland permanents: Bears, Sol Ring).
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
    // P1 revealed one (Hill Giant): a land is a permanent card.
    assert!(s.find_on_battlefield(P1, &SWAMP).is_some());
    assert_eq!(s.player(P1).library.len(), 1);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_none());
}

/// Rule 101.4: both players' cards enter at the same time, so each side's
/// see the other's enter.
#[test]
fn over_the_top_puts_everyones_cards_onto_the_battlefield_at_once() {
    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING])
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[OVER_THE_TOP])
        .library(P0, &[GRIZZLY_BEARS])
        .library(P1, &[SOUL_WARDEN])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_stack(&cast(&s, P0, &OVER_THE_TOP, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).life, 21);
}

// ----- Penregon Strongbull ------------------------------------------------------

/// "{1}, Sacrifice an artifact: +1/+1 until end of turn and 1 damage to
/// each opponent": any artifact you control, not a nonartifact.
#[test]
fn penregon_strongbull_sacrifices_an_artifact_for_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[PENREGON_STRONGBULL, SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bull = s.find_on_battlefield(P0, &PENREGON_STRONGBULL).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, bull, "Sacrifice an artifact");
    let sacrificing = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, bull, i, vec![], sacrificing(bears)).is_err());
    let s = resolve_top(&activate(&s, P0, bull, i, vec![], sacrificing(ring)).unwrap());
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert_eq!((s.power(bull), s.toughness(bull)), (Some(3), Some(4)));
    assert_eq!(s.player(P1).life, 19);
}

// ----- Pyrrhic Blast ------------------------------------------------------------

/// Sacrifice a creature as an additional cost; damage equal to its power
/// to any target, then draw a card.
#[test]
fn pyrrhic_blast_deals_damage_equal_to_the_sacrificed_creatures_power() {
    let s = Scenario::new()
        .battlefield(P0, &[ROC_HUNTER, GRIZZLY_BEARS])
        .hand(P0, &[PYRRHIC_BLAST])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 4)
        .build();
    let hunter = s.find_on_battlefield(P0, &ROC_HUNTER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let with = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    // Without the sacrifice it can't be cast.
    assert!(
        try_cast(
            &s,
            P0,
            &PYRRHIC_BLAST,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let hunter_blast = settle(&cast(
        &s,
        P0,
        &PYRRHIC_BLAST,
        vec![Target::Player(P1)],
        with(hunter),
    ));
    assert_eq!(hunter_blast.player(P1).life, 17, "Roc Hunter's power 3");
    assert!(hunter_blast.find_in_hand(P0, &FOREST).is_some());
    let bears_blast = settle(&cast(
        &s,
        P0,
        &PYRRHIC_BLAST,
        vec![Target::Player(P1)],
        with(bears),
    ));
    assert_eq!(bears_blast.player(P1).life, 18, "Grizzly Bears' power 2");
}

// ----- Raze to the Ground -------------------------------------------------------

fn raze_position() -> Scenario {
    Scenario::new()
        .battlefield(P1, &[SOL_RING, MIND_STONE, GRIZZLY_BEARS])
        .hand(P0, &[RAZE_TO_THE_GROUND])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 3)
}

/// An artifact with mana value 1 or less: destroyed, and you draw.
#[test]
fn raze_to_the_ground_draws_for_a_cheap_artifact() {
    let s = raze_position().build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &RAZE_TO_THE_GROUND,
        vec![obj(ring)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Mana value 2 (Mind Stone): destroyed, no card.
#[test]
fn raze_to_the_ground_draws_nothing_for_a_pricier_artifact() {
    let s = raze_position().build();
    let mind_stone = s.find_on_battlefield(P1, &MIND_STONE).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &RAZE_TO_THE_GROUND,
        vec![obj(mind_stone)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &MIND_STONE).is_some());
    assert!(s.player(P0).hand.is_empty());
}

#[test]
fn raze_to_the_ground_targets_only_artifacts() {
    let s = raze_position().build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RAZE_TO_THE_GROUND,
            vec![obj(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// "This spell can't be countered": a Counterspell does nothing to it.
#[test]
fn raze_to_the_ground_cant_be_countered() {
    let s = raze_position()
        .hand(P1, &[COUNTERSPELL])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = cast(
        &s,
        P0,
        &RAZE_TO_THE_GROUND,
        vec![obj(ring)],
        Payment::from_pool(),
    );
    let raze = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &COUNTERSPELL, vec![obj(raze)], Payment::from_pool());
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Sardian Cliffstomper -----------------------------------------------------

fn cliffstomper_with_mountains(n: usize) -> Scenario {
    let mut cards = vec![SARDIAN_CLIFFSTOMPER];
    cards.extend(std::iter::repeat_n(MOUNTAIN, n));
    Scenario::new().battlefield(P0, &cards)
}

/// On your turn with four or more Mountains: +X/+0, X the Mountains.
#[test]
fn sardian_cliffstomper_gets_power_from_mountains_on_your_turn() {
    for (mountains, power) in [(3, 0), (4, 4), (5, 5)] {
        let s = cliffstomper_with_mountains(mountains).build();
        let stomper = s.find_on_battlefield(P0, &SARDIAN_CLIFFSTOMPER).unwrap();
        assert_eq!(
            (s.power(stomper), s.toughness(stomper)),
            (Some(power), Some(4)),
            "{mountains} Mountains"
        );
    }
}

#[test]
fn sardian_cliffstomper_is_zero_power_on_the_opponents_turn() {
    let s = cliffstomper_with_mountains(5).active_player(P1).build();
    let stomper = s.find_on_battlefield(P0, &SARDIAN_CLIFFSTOMPER).unwrap();
    assert_eq!(s.power(stomper), Some(0));
}

// ----- Sibling Rivalry ----------------------------------------------------------

/// Gain control of a creature until end of turn, untap it, haste, and a
/// tapped Powerstone; it goes back at end of turn.
#[test]
fn sibling_rivalry_steals_a_creature_for_the_turn() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[HILL_GIANT])
        .hand(P0, &[SIBLING_RIVALRY])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SIBLING_RIVALRY,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    let object = s.object(giant).unwrap();
    assert_eq!(object.controller, P0);
    assert!(!object.tapped);
    assert!(s.has_keyword(giant, Keyword::Haste));
    let stones = powerstones(&s, P0);
    assert_eq!(stones.len(), 1);
    assert!(s.object(stones[0]).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(s.object(giant).unwrap().controller, P1);
}

/// An artifact is a legal target too.
#[test]
fn sibling_rivalry_steals_an_artifact() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[SOL_RING])
        .hand(P0, &[SIBLING_RIVALRY])
        .mana(P0, ManaType::Red, 4)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SIBLING_RIVALRY,
        vec![obj(ring)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(ring).unwrap().controller, P0);
    assert!(!s.object(ring).unwrap().tapped);
}

#[test]
fn sibling_rivalry_refuses_other_targets() {
    let s = Scenario::new()
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[SIBLING_RIVALRY])
        .mana(P0, ManaType::Red, 4)
        .build();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SIBLING_RIVALRY,
            vec![obj(mountain)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Tomakul Scrapsmith -------------------------------------------------------

fn scrapsmith_cast(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[TOMAKUL_SCRAPSMITH])
        .library(P0, library)
        .mana(P0, ManaType::Red, 3)
        .build();
    settle(&cast(
        &s,
        P0,
        &TOMAKUL_SCRAPSMITH,
        vec![],
        Payment::from_pool(),
    ))
}

/// Mill three; an artifact card among them may go to hand (no counter).
#[test]
fn tomakul_scrapsmith_takes_a_milled_artifact() {
    let s = scrapsmith_cast(&[FOREST, SOL_RING, ISLAND, SWAMP]);
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let s = choose(&s, P0, vec![ring]);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    let smith = s.find_on_battlefield(P0, &TOMAKUL_SCRAPSMITH).unwrap();
    assert_eq!(plus_counters(&s, smith), 0);
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

/// Declining the artifact (or milling none) gives it a +1/+1 counter.
#[test]
fn tomakul_scrapsmith_gets_a_counter_when_you_dont_take_one() {
    let s = scrapsmith_cast(&[FOREST, SOL_RING, ISLAND, SWAMP]);
    let s = choose(&s, P0, vec![]);
    let smith = s.find_on_battlefield(P0, &TOMAKUL_SCRAPSMITH).unwrap();
    assert_eq!(plus_counters(&s, smith), 1);
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    let s = scrapsmith_cast(&[FOREST, ISLAND, SWAMP, SOL_RING]);
    let smith = s.find_on_battlefield(P0, &TOMAKUL_SCRAPSMITH).unwrap();
    assert_eq!(plus_counters(&s, smith), 1, "no artifact among the milled");
    assert!(find_in_library(&s, P0, &SOL_RING).is_some());
}

// ----- Tyrant of Kher Ridges ----------------------------------------------------

/// Flying; "When this creature enters, it deals 4 damage to any target";
/// "{R}: +1/+0 until end of turn".
#[test]
fn tyrant_of_kher_ridges_deals_four_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[TYRANT_OF_KHER_RIDGES])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TYRANT_OF_KHER_RIDGES,
        vec![],
        Payment::from_pool(),
    ));
    let tyrant = s.find_on_battlefield(P0, &TYRANT_OF_KHER_RIDGES).unwrap();
    assert!(s.has_keyword(tyrant, Keyword::Flying));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
    let i = ability_index(&s, tyrant, "+1/+0");
    let s = resolve_top(&activate(&s, P0, tyrant, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(tyrant), s.toughness(tyrant)), (Some(5), Some(5)));
}

// ----- Unleash Shell ------------------------------------------------------------

/// 5 damage to a creature and 2 to its controller.
#[test]
fn unleash_shell_hits_a_creature_and_its_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[UNLEASH_SHELL])
        .mana(P0, ManaType::Red, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &UNLEASH_SHELL,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

/// A planeswalker's controller takes the 2 as well; so would you for your
/// own permanent.
#[test]
fn unleash_shell_hits_a_planeswalker_and_its_controller() {
    let s = Scenario::new()
        .permanent(P1, test_jace())
        .hand(P0, &[UNLEASH_SHELL])
        .mana(P0, ManaType::Red, 5)
        .build();
    let jace = s
        .permanents()
        .find(|o| o.card.has_type(CardType::Planeswalker))
        .unwrap()
        .id;
    let s = settle(&cast(
        &s,
        P0,
        &UNLEASH_SHELL,
        vec![obj(jace)],
        Payment::from_pool(),
    ));
    assert!(
        s.permanents()
            .all(|o| !o.card.has_type(CardType::Planeswalker))
    );
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn unleash_shell_on_your_own_creature_hurts_you() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[UNLEASH_SHELL])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &UNLEASH_SHELL,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).life, 20);
}

// ----- Visions of Phyrexia ------------------------------------------------------

/// A Scenario at the opponent's end step, advanced to the upkeep with the
/// trigger on the stack.
fn visions_upkeep() -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[VISIONS_OF_PHYREXIA])
        .library(P0, &[MOUNTAIN, FOREST, ISLAND, SWAMP])
        .unknown_library(P1, 5)
        .build();
    advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0 && !s.stack.is_empty()
    })
}

/// Upkeep: exile the top card; you may play it this turn. Playing it means
/// no Powerstone at the end step.
#[test]
fn visions_of_phyrexia_playing_the_exiled_card_prevents_the_powerstone() {
    let s = resolve_top(&visions_upkeep());
    let mountain = exiled(&s, &MOUNTAIN);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let s = act(&s, GameAction::play_land(P0, mountain).build());
    let s = through_end_step(&s);
    assert!(powerstones(&s, P0).is_empty());
}

/// Not playing a card from exile: a tapped Powerstone at the end step.
#[test]
fn visions_of_phyrexia_makes_a_powerstone_if_you_didnt_play_from_exile() {
    let s = resolve_top(&visions_upkeep());
    let s = through_end_step(&s);
    let stones = powerstones(&s, P0);
    assert_eq!(stones.len(), 1);
    assert!(s.object(stones[0]).unwrap().tapped);
}

/// A land played from your hand isn't "a card from exile".
#[test]
fn visions_of_phyrexia_ignores_lands_played_from_hand() {
    let s = resolve_top(&visions_upkeep());
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = act(&s, GameAction::play_land(P0, forest).build());
    let s = through_end_step(&s);
    assert_eq!(powerstones(&s, P0).len(), 1);
}

// ----- Whirling Strike ----------------------------------------------------------

/// +2/+0, first strike and trample until end of turn.
#[test]
fn whirling_strike_pumps_one_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, ROC_HUNTER])
        .hand(P0, &[WHIRLING_STRIKE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let hunter = s.find_on_battlefield(P0, &ROC_HUNTER).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &WHIRLING_STRIKE,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(2)));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert_eq!(s.power(hunter), Some(3));
    assert!(!s.has_keyword(hunter, Keyword::FirstStrike));
}

/// Isochron Scepter, cast with Shock imprinted, casts its copy of the card in
/// exile: the state with that copy on the stack.
fn shock_copy_cast_from_exile(s: &GameState) -> GameState {
    let s = resolve_top(&play(s, P0, &ISOCHRON_SCEPTER, vec![]));
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    let s = use_ability(&s, P0, &ISOCHRON_SCEPTER, "copy the exiled card", vec![]).unwrap();
    let s = option(&resolve_top(&s), P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = &s.pending
    else {
        panic!("a copy to cast: {:?}", s.pending)
    };
    cast_from(&s, P0, *copy, vec![Target::Player(P1)], free()).unwrap()
}

/// Visions of Phyrexia: a copy of a card isn't a card (108.2), so casting
/// one from exile isn't playing a card from exile.
#[test]
fn visions_of_phyrexia_ignores_a_cast_copy() {
    let s = resolve_top(&visions_upkeep());
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let s = Scenario::new()
        .hand(P0, &[ISOCHRON_SCEPTER, SHOCK])
        .mana(P0, ManaType::Red, 4)
        .add_to(&s);
    let s = through_end_step(&resolve_stack(&shock_copy_cast_from_exile(&s)));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(powerstones(&s, P0).len(), 1);
}
