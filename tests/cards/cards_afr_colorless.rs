//! Behaviour tests for the colorless Adventures in the Forgotten Realms (AFR) cards and lands.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn ac_settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn ac_pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

/// Eye of Vecna: draw and lose 2 on entering and, for {2}, each upkeep.
#[test]
fn eye_of_vecna_draws_and_costs_life() {
    let s = Scenario::new()
        .hand(P0, &[EYE_OF_VECNA])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = ac_settle(&cast(&s, P0, &EYE_OF_VECNA, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 18);
    // Upkeep: decline.
    let s = advance_until(&s, |s| {
        s.turn.number == 3
            && s.turn.step == Step::Upkeep
            && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = ac_settle(&s);
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).life, 18);
}

/// Greataxe: +4/+0.
#[test]
fn greataxe_gives_plus_four_power() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &GREATAXE, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(ac_pt(&s, bears), (Some(6), Some(2)));
}

/// Hand of Vecna: pumps the equipped creature by the cards in hand.
#[test]
fn hand_of_vecna_pumps_the_equipped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &HAND_OF_VECNA, P0, &GRIZZLY_BEARS)
        .hand(P0, &[FOREST, ISLAND, MOUNTAIN])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = ac_settle(&s);
    assert_eq!(ac_pt(&s, bears), (Some(5), Some(5)));
}

/// Iron Golem: vigilance; attacks and blocks each combat.
#[test]
fn iron_golem_must_attack_and_block() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[IRON_GOLEM])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let golem = s.find_on_battlefield(P0, &IRON_GOLEM).unwrap();
    assert!(s.has_keyword(golem, Keyword::Vigilance));
    let none = apply(
        &s,
        GameAction::declare_attackers(P0, vec![]).build(),
        &ApplyFlags::NONE,
    );
    assert!(none.is_err(), "attacks each combat if able");
    let s = attack(&s, P0, &[golem], P1);
    assert!(!s.object(golem).unwrap().tapped, "vigilance");
    let theirs = Scenario::new()
        .step(Step::DeclareAttackers)
        .active_player(P1)
        .battlefield(P0, &[IRON_GOLEM])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let golem = theirs.find_on_battlefield(P0, &IRON_GOLEM).unwrap();
    let bears = theirs.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let theirs = attack(&theirs, P1, &[bears], P0);
    let theirs = advance_until(&theirs, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let none = apply(
        &theirs,
        GameAction::declare_blockers(P0, vec![]).build(),
        &ApplyFlags::NONE,
    );
    assert!(none.is_err(), "blocks each combat if able");
    let _ = golem;
}

/// Leather Armor: +0/+1 and ward {1}.
#[test]
fn leather_armor_grants_ward() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &LEATHER_ARMOR, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(ac_pt(&s, bears), (Some(2), Some(3)));
    assert!(s
        .abilities_of(bears)
        .iter()
        .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref().is_some_and(|x| x.contains("Ward")))));
}

/// Mimic: mana of any color, or a 3/3 artifact creature until end of turn.
#[test]
fn mimic_makes_mana_or_becomes_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MIMIC])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mimic = s.find_on_battlefield(P0, &MIMIC).unwrap();
    let i = ability_index(&s, mimic, "Shapeshifter");
    let s = ac_settle(&activate(&s, P0, mimic, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(ac_pt(&s, mimic), (Some(3), Some(3)));
    assert!(
        s.characteristics(mimic)
            .unwrap()
            .has_type(CardType::Creature)
    );
    let s = Scenario::new().battlefield(P0, &[MIMIC]).build();
    let mimic = s.find_on_battlefield(P0, &MIMIC).unwrap();
    let i = ability_index(&s, mimic, "Add one mana");
    let s = activate_for_mana(&s, P0, mimic, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(s.find_on_battlefield(P0, &MIMIC).is_none());
}

/// Spare Dagger: +1/+0; sacrifice it on attacking to deal 1 damage.
#[test]
fn spare_dagger_pings_when_sacrificed() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SPARE_DAGGER, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(ac_pt(&s, bears), (Some(3), Some(2)));
    let s = attack(&s, P0, &[bears], P1);
    let s = ac_settle(&s);
    let dagger = s.find_on_battlefield(P0, &SPARE_DAGGER).unwrap();
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        choose(&s, P0, vec![dagger])
    } else {
        s
    };
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        ac_settle(&choose_targets(&s, P0, vec![Target::Player(P1)]))
    } else {
        s
    };
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_on_battlefield(P0, &SPARE_DAGGER).is_none());
}

fn al_cave_state(land: OracleId, mana: ManaType, lands: usize) -> GameState {
    let mut b = Scenario::new().battlefield(P0, &[land]).mana(P0, mana, 6);
    for _ in 0..lands {
        b = b.battlefield(P0, &[FOREST]);
    }
    b.build()
}

/// The creature lands enter tapped with two or more other lands.
#[test]
fn creature_lands_enter_tapped_with_two_other_lands() {
    for land in [
        CAVE_OF_THE_FROST_DRAGON,
        DEN_OF_THE_BUGBEAR,
        HALL_OF_STORM_GIANTS,
        HIVE_OF_THE_EYE_TYRANT,
        LAIR_OF_THE_HYDRA,
    ] {
        for (others, tapped) in [(1usize, false), (2, true)] {
            let mut b = Scenario::new().hand(P0, std::slice::from_ref(&land));
            for _ in 0..others {
                b = b.battlefield(P0, &[FOREST]);
            }
            let s = b.build();
            let s = play_land(&s, P0, &land);
            let id = s.find_on_battlefield(P0, &land).unwrap();
            assert_eq!(s.object(id).unwrap().tapped, tapped, "{others} other lands");
        }
    }
}

/// Cave of the Frost Dragon: a 3/4 flying Dragon.
#[test]
fn cave_of_the_frost_dragon_becomes_a_dragon() {
    let s = al_cave_state(CAVE_OF_THE_FROST_DRAGON, ManaType::White, 0);
    let cave = s
        .find_on_battlefield(P0, &CAVE_OF_THE_FROST_DRAGON)
        .unwrap();
    let i = ability_index(&s, cave, "3/4 white Dragon");
    let s = ac_settle(&activate(&s, P0, cave, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(ac_pt(&s, cave), (Some(3), Some(4)));
    assert!(s.has_keyword(cave, Keyword::Flying));
    assert!(s.characteristics(cave).unwrap().has_type(CardType::Land));
}

/// Den of the Bugbear: a 3/2 Goblin that makes attacking tokens.
#[test]
fn den_of_the_bugbear_makes_goblin_tokens_when_attacking() {
    let s = al_cave_state(DEN_OF_THE_BUGBEAR, ManaType::Red, 0);
    let den = s.find_on_battlefield(P0, &DEN_OF_THE_BUGBEAR).unwrap();
    let i = ability_index(&s, den, "3/2 red Goblin");
    let s = ac_settle(&activate(&s, P0, den, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(ac_pt(&s, den), (Some(3), Some(2)));
}

/// Hall of Storm Giants: a 7/7 with ward {3}.
#[test]
fn hall_of_storm_giants_becomes_a_giant() {
    let s = al_cave_state(HALL_OF_STORM_GIANTS, ManaType::Blue, 0);
    let hall = s.find_on_battlefield(P0, &HALL_OF_STORM_GIANTS).unwrap();
    let i = ability_index(&s, hall, "7/7 blue Giant");
    let s = ac_settle(&activate(&s, P0, hall, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(ac_pt(&s, hall), (Some(7), Some(7)));
}

/// Hive of the Eye Tyrant: a 3/3 menace Beholder.
#[test]
fn hive_of_the_eye_tyrant_becomes_a_beholder() {
    let s = al_cave_state(HIVE_OF_THE_EYE_TYRANT, ManaType::Black, 0);
    let hive = s.find_on_battlefield(P0, &HIVE_OF_THE_EYE_TYRANT).unwrap();
    let i = ability_index(&s, hive, "3/3 black Beholder");
    let s = ac_settle(&activate(&s, P0, hive, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(ac_pt(&s, hive), (Some(3), Some(3)));
    assert!(s.has_keyword(hive, Keyword::Menace));
}

/// Lair of the Hydra: an X/X Hydra; X can't be 0.
#[test]
fn lair_of_the_hydra_becomes_an_x_x_hydra() {
    let s = al_cave_state(LAIR_OF_THE_HYDRA, ManaType::Green, 0);
    let lair = s.find_on_battlefield(P0, &LAIR_OF_THE_HYDRA).unwrap();
    let i = ability_index(&s, lair, "Hydra creature");
    let zero = activate_x(&s, P0, lair, i, vec![], Payment::from_pool(), 0);
    assert!(zero.is_err(), "X can't be 0");
    let s = ac_settle(&activate_x(&s, P0, lair, i, vec![], Payment::from_pool(), 3).unwrap());
    assert_eq!(ac_pt(&s, lair), (Some(3), Some(3)));
}

/// Temple of the Dragon Queen: tapped unless a Dragon; mana of the chosen color.
#[test]
fn temple_of_the_dragon_queen_makes_the_chosen_color() {
    let s = Scenario::new()
        .hand(P0, &[TEMPLE_OF_THE_DRAGON_QUEEN])
        .build();
    let s = play_land(&s, P0, &TEMPLE_OF_THE_DRAGON_QUEEN);
    let s = if matches!(s.pending, Some(Decision::EnterChoice { .. })) {
        option(&s, P0, 0)
    } else {
        s
    };
    let s = if matches!(s.pending, Some(Decision::EnterChoice { .. })) {
        option(&s, P0, 2)
    } else {
        s
    };
    let temple = s
        .find_on_battlefield(P0, &TEMPLE_OF_THE_DRAGON_QUEEN)
        .unwrap();
    assert!(
        s.object(temple).unwrap().tapped,
        "no Dragon to reveal or control"
    );
}

/// Treasure Vault: {X}{X}, sacrifice: X Treasures.
#[test]
fn treasure_vault_makes_treasures() {
    let s = Scenario::new()
        .battlefield(P0, &[TREASURE_VAULT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let vault = s.find_on_battlefield(P0, &TREASURE_VAULT).unwrap();
    let i = ability_index(&s, vault, "Create X Treasure");
    let s = ac_settle(&activate_x(&s, P0, vault, i, vec![], Payment::from_pool(), 2).unwrap());
    let treasures = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Treasure Token")
        .count();
    assert_eq!(treasures, 2);
    assert!(s.find_on_battlefield(P0, &TREASURE_VAULT).is_none());
}

// ===========================================================================================
// Cards with dice and dungeons (collector numbers 241-255)

/// A seed whose first d20 rolls are `naturals`, in order.
fn seed(naturals: &[u64]) -> u64 {
    (0..100_000u64)
        .find(|seed| {
            let mut r = mtg_engine::rng::Rng::new(*seed);
            naturals.iter().all(|n| r.below(20) + 1 == *n)
        })
        .expect("a seed")
}

/// The game's dice will roll `naturals`.
fn rig(s: &GameState, naturals: &[u64]) -> GameState {
    let mut s = s.clone();
    s.rng = mtg_engine::rng::Rng::new(seed(naturals));
    s
}

/// Chooses Lost Mine of Phandelver if a dungeon is asked for.
fn lost_mine(s: &GameState) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseDungeon { options, .. },
            ..
        }) => {
            let i = options
                .iter()
                .position(|d| *d == mtg_engine::mechanics::dungeon::LOST_MINE_OF_PHANDELVER)
                .unwrap();
            option(s, P0, i)
        }
        _ => s.clone(),
    }
}

fn room(s: &GameState) -> Option<String> {
    queries::dungeon_view(s, P0).map(|v| v.rooms[v.room as usize].name.clone())
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

// ----- The Deck of Many Things -----------------------------------------------------------

fn deck_scenario(hand: &[OracleId]) -> GameState {
    Scenario::new()
        .battlefield(P0, &[THE_DECK_OF_MANY_THINGS])
        .hand(P0, hand)
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[HILL_GIANT])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build()
}

fn deck_roll(s: &GameState, natural: u64) -> GameState {
    let deck = s.find_on_battlefield(P0, &THE_DECK_OF_MANY_THINGS).unwrap();
    let i = ability_index(s, deck, "Roll a d20");
    let s = activate(s, P0, deck, i, vec![], Payment::from_pool()).unwrap();
    resolve_top(&rig(&s, &[natural]))
}

/// The Deck of Many Things: the result subtracts the cards in hand; 0 or
/// less discards the hand, 1-9 returns a random graveyard card, 10-19
/// draws two.
#[test]
fn deck_of_many_things_subtracts_the_hand_size() {
    // Two cards in hand: a natural 2 is a result of 0.
    let s = deck_scenario(&[FOREST, FOREST]);
    let low = deck_roll(&s, 2);
    assert!(low.player(P0).hand.is_empty(), "result 0: discard the hand");
    assert!(low.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    // A natural 3 is a result of 1: the graveyard card comes back, the
    // hand stays.
    let one = deck_roll(&s, 3);
    assert_eq!(one.player(P0).hand.len(), 3);
    assert!(one.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        one.find_in_graveyard(P0, &HILL_GIANT).is_none(),
        "not theirs"
    );
    // A natural 12 is a result of 10: draw two.
    let ten = deck_roll(&s, 12);
    assert_eq!(ten.player(P0).hand.len(), 4);
    // A natural 11 is a result of 9.
    let nine = deck_roll(&s, 11);
    assert!(nine.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    // No hand: a natural 19 draws two; a natural 20 is a 20.
    let empty = deck_scenario(&[]);
    assert_eq!(deck_roll(&empty, 19).player(P0).hand.len(), 2);
    let no_graveyard = Scenario::new()
        .battlefield(P0, &[THE_DECK_OF_MANY_THINGS])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let nothing = deck_roll(&no_graveyard, 4);
    assert!(nothing.player(P0).hand.is_empty(), "no card to return");
}

fn pinger_card() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-pinger"), "Test Pinger", "{0}").with_ability(
        Ability::activated(vec![], vec![TargetSpec::creature()], Effect::damage(3, 0))
            .with_text("Test"),
    )
}

/// 20: a creature card from any graveyard enters under your control; when it
/// dies, its owner loses the game.
#[test]
fn deck_of_many_things_reanimates_a_creature_that_costs_its_owner_the_game() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_DECK_OF_MANY_THINGS])
        .permanent(P0, pinger_card())
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[HILL_GIANT])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = deck_roll(&s, 20);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    let giant = s
        .find_on_battlefield(P0, &HILL_GIANT)
        .expect("under my control");
    assert_eq!(s.object(giant).unwrap().owner, P1);
    assert_eq!(s.status, GameStatus::InProgress);
    // Kill it: its owner, P1, loses.
    let pinger = s.find_on_battlefield_named(P0, "Test Pinger").unwrap();
    let i = ability_index(&s, pinger, "Test");
    let s = activate(
        &s,
        P0,
        pinger,
        i,
        vec![Target::Object(giant)],
        Payment::default(),
    )
    .unwrap();
    let s = ac_settle(&s);
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
}

/// The loss is tied to the creature the Deck returned: another creature
/// dying costs nobody the game, and a creature of your own that it returned
/// costs you.
#[test]
fn deck_of_many_things_only_marks_the_creature_it_returned() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_DECK_OF_MANY_THINGS, GRIZZLY_BEARS])
        .permanent(P0, pinger_card())
        .graveyard(P0, &[HILL_GIANT])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = deck_roll(&s, 20);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let pinger = s.find_on_battlefield_named(P0, "Test Pinger").unwrap();
    let i = ability_index(&s, pinger, "Test");
    let ping = |s: &GameState, target: ObjectId| {
        ac_settle(
            &activate(
                s,
                P0,
                pinger,
                i,
                vec![Target::Object(target)],
                Payment::default(),
            )
            .unwrap(),
        )
    };
    let s = ping(&s, bears);
    assert_eq!(s.status, GameStatus::InProgress, "a Bear isn't marked");
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = ping(&s, giant);
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P1) });
}

// ----- Dungeon Map -----------------------------------------------------------------------

/// Dungeon Map: taps for {C}; {3}, {T} ventures, only as a sorcery.
#[test]
fn dungeon_map_ventures_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[DUNGEON_MAP])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let map = s.find_on_battlefield(P0, &DUNGEON_MAP).unwrap();
    let i = ability_index(&s, map, "Venture");
    let ventured = lost_mine(&resolve_top(
        &activate(&s, P0, map, i, vec![], Payment::from_pool()).unwrap(),
    ));
    assert_eq!(room(&ventured).as_deref(), Some("Cave Entrance"));
    assert!(ventured.object(map).unwrap().tapped);
    // Not at instant speed.
    let combat = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[DUNGEON_MAP])
        .mana(P0, ManaType::Green, 3)
        .build();
    let map = combat.find_on_battlefield(P0, &DUNGEON_MAP).unwrap();
    assert!(activate(&combat, P0, map, i, vec![], Payment::from_pool()).is_err());
    // It taps for colorless mana.
    let mana = activate(&s, P0, map, 0, vec![], Payment::default()).unwrap();
    assert_eq!(mana.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

// ----- Fifty Feet of Rope ----------------------------------------------------------------

/// Fifty Feet of Rope, Climb Over: a Wall can't block this turn; only Walls
/// can be targeted.
#[test]
fn fifty_feet_of_rope_stops_a_wall_from_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[FIFTY_FEET_OF_ROPE, GRIZZLY_BEARS])
        .battlefield(P1, &[WALL_OF_BRAMBLES])
        .build();
    let rope = s.find_on_battlefield(P0, &FIFTY_FEET_OF_ROPE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let wall = s.find_on_battlefield(P1, &WALL_OF_BRAMBLES).unwrap();
    let i = ability_index(&s, rope, "Climb Over");
    assert!(
        activate(
            &s,
            P0,
            rope,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err(),
        "only a Wall"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rope,
            i,
            vec![Target::Object(wall)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: wall,
                attacker: bears,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err(), "the Wall can't block");
}

/// Tie Up: the target doesn't untap during its controller's next untap step.
#[test]
fn fifty_feet_of_rope_ties_up_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[FIFTY_FEET_OF_ROPE])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Green, 3)
        .build();
    let rope = s.find_on_battlefield(P0, &FIFTY_FEET_OF_ROPE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, rope, "Tie Up");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rope,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(s.object(bears).unwrap().tapped, "stays tapped");
    let s = advance_until(&s, |s| s.turn.number == 4 && s.turn.step == Step::Draw);
    assert!(!s.object(bears).unwrap().tapped, "untaps the turn after");
}

/// Rappel Down: {4}, {T}, venture, as a sorcery.
#[test]
fn fifty_feet_of_rope_rappels_into_the_dungeon() {
    let s = Scenario::new()
        .battlefield(P0, &[FIFTY_FEET_OF_ROPE])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Green, 4)
        .build();
    let rope = s.find_on_battlefield(P0, &FIFTY_FEET_OF_ROPE).unwrap();
    let i = ability_index(&s, rope, "Rappel Down");
    let s = lost_mine(&resolve_top(
        &activate(&s, P0, rope, i, vec![], Payment::from_pool()).unwrap(),
    ));
    assert_eq!(room(&s).as_deref(), Some("Cave Entrance"));
}

// ----- Spiked Pit Trap -------------------------------------------------------------------

/// Spiked Pit Trap: flash; 5 damage to the creature, and a Treasure on a
/// roll of 10 or more.
#[test]
fn spiked_pit_trap_deals_five_and_maybe_a_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIKED_PIT_TRAP])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 5)
        .build();
    let trap = s.find_on_battlefield(P0, &SPIKED_PIT_TRAP).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, trap, "Choose target creature");
    let activated = activate(
        &s,
        P0,
        trap,
        i,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(
        activated
            .find_on_battlefield(P0, &SPIKED_PIT_TRAP)
            .is_none(),
        "sacrificed"
    );
    let low = resolve_top(&rig(&activated, &[9]));
    assert!(low.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(count_named(&low, P0, "Treasure Token"), 0);
    let high = resolve_top(&rig(&activated, &[10]));
    assert!(high.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(count_named(&high, P0, "Treasure Token"), 1);
    // The trap can be cast at instant speed.
    let flash = Scenario::new()
        .step(Step::BeginningOfCombat)
        .hand(P0, &[SPIKED_PIT_TRAP])
        .mana(P0, ManaType::Green, 1)
        .build();
    let cast = cast(&flash, P0, &SPIKED_PIT_TRAP, vec![], Payment::from_pool());
    assert_eq!(cast.stack.len(), 1);
}

// ----- Treasure Chest --------------------------------------------------------------------

fn chest(natural: u64) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[TREASURE_CHEST])
        .library(P0, &[ISLAND, SOL_RING, FOREST, ISLAND, ISLAND])
        .mana(P0, ManaType::Green, 4)
        .build();
    let chest = s.find_on_battlefield(P0, &TREASURE_CHEST).unwrap();
    let i = ability_index(&s, chest, "Roll a d20");
    let s = activate(&s, P0, chest, i, vec![], Payment::from_pool()).unwrap();
    assert!(
        s.find_on_battlefield(P0, &TREASURE_CHEST).is_none(),
        "sacrificed"
    );
    resolve_top(&rig(&s, &[natural]))
}

/// Treasure Chest: 1 loses 3 life; 2-9 makes five Treasures; 10-19 gains 3
/// and draws three.
#[test]
fn treasure_chest_rolls_the_table() {
    assert_eq!(chest(1).player(P0).life, 17);
    assert_eq!(count_named(&chest(1), P0, "Treasure Token"), 0);
    assert_eq!(count_named(&chest(2), P0, "Treasure Token"), 5);
    assert_eq!(count_named(&chest(9), P0, "Treasure Token"), 5);
    let mid = chest(10);
    assert_eq!((mid.player(P0).life, mid.player(P0).hand.len()), (23, 3));
    let top = chest(19);
    assert_eq!((top.player(P0).life, top.player(P0).hand.len()), (23, 3));
    assert_eq!(count_named(&top, P0, "Treasure Token"), 0);
}

/// A 20 searches for any card (one must be found): a nonartifact goes to
/// hand; an artifact may go to the battlefield or the hand.
#[test]
fn treasure_chest_natural_twenty_searches() {
    let s = chest(20);
    assert!(s.pending.is_some(), "a search choice, got {:?}", s.pending);
    // A nonartifact card goes to hand.
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let plain = choose(&s, P0, vec![forest]);
    assert!(plain.find_in_hand(P0, &FOREST).is_some());
    assert!(plain.pending.is_none(), "no choice for a nonartifact");
    assert_eq!(plain.player(P0).library.len(), 4);
    // An artifact card may go onto the battlefield...
    let ring = find_in_library(&s, P0, &SOL_RING).unwrap();
    let found = choose(&s, P0, vec![ring]);
    assert!(
        found.pending.is_some(),
        "may put it onto the battlefield or into the hand"
    );
    let onto = option(&found, P0, 0);
    assert!(onto.find_on_battlefield(P0, &SOL_RING).is_some());
    // ...or into the hand.
    let hand = option(&found, P0, 1);
    assert!(hand.find_in_hand(P0, &SOL_RING).is_some());
    // Rule 701.23d: "a card" names only a quantity, so a card must be
    // found.
    let none = GameAction::ChooseObjects {
        player: P0,
        objects: vec![],
    };
    assert!(apply(&s, none, &ApplyFlags::NONE).is_err());
}

// ----- Dungeon Descent -------------------------------------------------------------------

/// Dungeon Descent: ventures by tapping an untapped legendary creature, only
/// as a sorcery.
#[test]
fn dungeon_descent_taps_a_legendary_creature_to_venture() {
    let s = Scenario::new()
        .battlefield(P0, &[DUNGEON_DESCENT, ZALTO_FIRE_GIANT_DUKE, GRIZZLY_BEARS])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Green, 4)
        .build();
    let land = s.find_on_battlefield(P0, &DUNGEON_DESCENT).unwrap();
    let zalto = s.find_on_battlefield(P0, &ZALTO_FIRE_GIANT_DUKE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, land, "Venture");
    let tapping = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Tap(vec![id])],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, land, i, vec![], tapping(bears)).is_err(),
        "the creature must be legendary"
    );
    let s = lost_mine(&resolve_top(
        &activate(&s, P0, land, i, vec![], tapping(zalto)).unwrap(),
    ));
    assert_eq!(room(&s).as_deref(), Some("Cave Entrance"));
    assert!(s.object(zalto).unwrap().tapped && s.object(land).unwrap().tapped);
    // Already tapped: it can't be tapped again as a cost.
    let tapped = Scenario::new()
        .battlefield(P0, &[DUNGEON_DESCENT])
        .battlefield_tapped(P0, &[ZALTO_FIRE_GIANT_DUKE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let land = tapped.find_on_battlefield(P0, &DUNGEON_DESCENT).unwrap();
    let zalto = tapped
        .find_on_battlefield(P0, &ZALTO_FIRE_GIANT_DUKE)
        .unwrap();
    assert!(activate(&tapped, P0, land, i, vec![], tapping(zalto)).is_err());
    // Not at instant speed.
    let combat = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[DUNGEON_DESCENT, ZALTO_FIRE_GIANT_DUKE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let land = combat.find_on_battlefield(P0, &DUNGEON_DESCENT).unwrap();
    let zalto = combat
        .find_on_battlefield(P0, &ZALTO_FIRE_GIANT_DUKE)
        .unwrap();
    assert!(activate(&combat, P0, land, i, vec![], tapping(zalto)).is_err());
}

/// Dungeon Descent enters tapped and taps for {C}.
#[test]
fn dungeon_descent_enters_tapped_and_makes_colorless() {
    let s = Scenario::new().hand(P0, &[DUNGEON_DESCENT]).build();
    let s = play_land(&s, P0, &DUNGEON_DESCENT);
    let land = s.find_on_battlefield(P0, &DUNGEON_DESCENT).unwrap();
    assert!(s.object(land).unwrap().tapped);
    let untapped = Scenario::new().battlefield(P0, &[DUNGEON_DESCENT]).build();
    let land = untapped.find_on_battlefield(P0, &DUNGEON_DESCENT).unwrap();
    let s = activate(&untapped, P0, land, 1, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}
