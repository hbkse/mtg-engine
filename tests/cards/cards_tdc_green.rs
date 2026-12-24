//! Behaviour tests for the green Tarkir: Dragonstorm Commander (TDC) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// The permanents `player` controls with this name ("Goblin Token").
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn mana_abilities(s: &GameState, id: ObjectId) -> Vec<usize> {
    s.abilities_of(id)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .map(|(i, _)| i)
        .collect()
}

// ----- Arbor Adherent ---------------------------------------------------------

/// Arbor Adherent: one mana of any color, or as much of one color as the
/// greatest toughness among your other creatures.
#[test]
fn arbor_adherent_adds_the_greatest_toughness_among_the_others() {
    let s = Scenario::new()
        .battlefield(P0, &[ARBOR_ADHERENT, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[CRAW_WURM, WALL_OF_STONE])
        .build();
    let adherent = bf(&s, P0, &ARBOR_ADHERENT);
    let abilities = mana_abilities(&s, adherent);
    assert_eq!(abilities.len(), 2);
    for (ability, amount) in [(abilities[0], 1), (abilities[1], 3)] {
        let s = activate_for_mana(
            &s,
            P0,
            adherent,
            ability,
            Payment::default(),
            ManaType::Blue,
        )
        .unwrap();
        assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), amount);
        assert!(s.object(adherent).unwrap().tapped);
    }
    let alone = Scenario::new().battlefield(P0, &[ARBOR_ADHERENT]).build();
    let adherent = bf(&alone, P0, &ARBOR_ADHERENT);
    if let Ok(s) = activate_for_mana(
        &alone,
        P0,
        adherent,
        abilities[1],
        Payment::default(),
        ManaType::Blue,
    ) {
        assert!(s.player(P0).mana_pool.is_empty(), "not its own toughness");
    }
}

// ----- Become the Avalanche ---------------------------------------------------

/// Become the Avalanche: X is the cards in hand after drawing.
#[test]
fn become_the_avalanche_draws_then_pumps() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BECOME_THE_AVALANCHE, FOREST])
        .battlefield(P0, &[CRAW_WURM, SHIVAN_DRAGON, GRIZZLY_BEARS])
        .battlefield(P1, &[SHIVAN_DRAGON])
        .unknown_library(P0, 5)
        .build();
    let s = play(&s, P0, &BECOME_THE_AVALANCHE, vec![]);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (5, 5));
    assert_eq!(pt(&s, bf(&s, P0, &CRAW_WURM)), (9, 7));
    assert_eq!(pt(&s, bf(&s, P1, &SHIVAN_DRAGON)), (5, 5));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
}

// ----- Broodcaller Scourge ----------------------------------------------------

/// Broodcaller Scourge: once for the Dragons' damage together, "that damage"
/// being all of it; other creatures' damage isn't in it.
#[test]
fn broodcaller_scourge_adds_up_the_dragons_damage() {
    let position = |attackers: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BROODCALLER_SCOURGE, SHIVAN_DRAGON, HILL_GIANT])
            .hand(P0, &[COLOSSAL_GRAVE_REAVER, CRAW_WURM, SHOCK, FOREST])
            .unknown_library(P0, 5)
            .build();
        let ids: Vec<ObjectId> = attackers.iter().map(|c| bf(&s, P0, c)).collect();
        let s = advance_until(&attack(&s, P0, &ids, P1), |s| {
            !s.stack.is_empty() || s.turn.step == Step::PostcombatMain
        });
        if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        }
    };
    let picks = |s: &GameState, card: &OracleId| {
        let id = s.find_in_hand(P0, card).unwrap();
        apply(
            s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![id],
            },
            &ApplyFlags::NONE,
        )
    };
    // 5 + 5 = 10: enough for mana value 8.
    let both = position(&[BROODCALLER_SCOURGE, SHIVAN_DRAGON]);
    assert!(both.pending.is_some());
    assert!(picks(&both, &SHOCK).is_err(), "not a permanent card");
    let reaver = picks(&both, &COLOSSAL_GRAVE_REAVER).unwrap();
    assert!(
        reaver
            .find_on_battlefield(P0, &COLOSSAL_GRAVE_REAVER)
            .is_some()
    );
    assert!(picks(&both, &FOREST).is_ok());
    let declined = choose(&both, P0, vec![]);
    assert_eq!(declined.player(P0).hand.len(), 4);
    assert!(declined.stack.is_empty(), "one trigger");
    // 5, though the Giant dealt 3 too.
    let one = position(&[SHIVAN_DRAGON, HILL_GIANT]);
    assert!(picks(&one, &CRAW_WURM).is_err());
    assert!(picks(&one, &FOREST).is_ok());
    let none = position(&[HILL_GIANT]);
    assert_eq!(none.turn.step, Step::PostcombatMain);
}

/// A Dragon that's gone as it resolves still dealt its damage.
#[test]
fn broodcaller_scourge_counts_a_dragon_that_left() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BROODCALLER_SCOURGE, SHIVAN_DRAGON])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .hand(P0, &[COLOSSAL_GRAVE_REAVER, MURDER])
        .build();
    let shivan = bf(&s, P0, &SHIVAN_DRAGON);
    let attackers = [bf(&s, P0, &BROODCALLER_SCOURGE), shivan];
    let s = advance_until(&attack(&s, P0, &attackers, P1), |s| !s.stack.is_empty());
    let swamps = Payment::tap(&s.find_all_on_battlefield(P0, &SWAMP));
    let s = cast(&s, P0, &MURDER, vec![obj(shivan)], swamps);
    let s = resolve_top(&resolve_top(&s));
    let reaver = s.find_in_hand(P0, &COLOSSAL_GRAVE_REAVER).unwrap();
    let s = choose(&s, P0, vec![reaver]);
    assert!(s.find_on_battlefield(P0, &COLOSSAL_GRAVE_REAVER).is_some());
}

// ----- Canopy Gargantuan ------------------------------------------------------

/// Canopy Gargantuan: each other creature by its own toughness.
#[test]
fn canopy_gargantuan_grows_the_others_by_their_toughness() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[CANOPY_GARGANTUAN, GRIZZLY_BEARS, CRAW_WURM])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (4, 4));
    assert_eq!(pt(&s, bf(&s, P0, &CRAW_WURM)), (10, 8));
    assert_eq!(pt(&s, bf(&s, P0, &CANOPY_GARGANTUAN)), (7, 7));
    assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
}

/// Its ward {2} counters a spell that isn't paid for.
#[test]
fn canopy_gargantuan_has_ward() {
    let s = Scenario::new()
        .battlefield(P0, &[CANOPY_GARGANTUAN])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .active_player(P1)
        .build();
    let dragon = bf(&s, P0, &CANOPY_GARGANTUAN);
    let s = cast(&s, P1, &MURDER, vec![obj(dragon)], Payment::from_pool());
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        pay(&s, P1, None)
    } else {
        s
    };
    assert!(s.stack.is_empty());
    assert!(s.object(dragon).is_some());
}

// ----- Floral Evoker ----------------------------------------------------------

/// Floral Evoker: discarding a creature card returns a land tapped, which is
/// landfall.
#[test]
fn floral_evoker_trades_a_creature_card_for_a_land() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FLORAL_EVOKER])
        .hand(P0, &[GRIZZLY_BEARS, SHOCK])
        .graveyard(P0, &[FOREST, HILL_GIANT])
        .graveyard(P1, &[ISLAND])
        .build();
    let evoker = bf(&s, P0, &FLORAL_EVOKER);
    let i = ability_index(&s, evoker, "Discard a creature card");
    let try_with = |discard: &OracleId, target: ObjectId| {
        let payment = Payment {
            additional: vec![AdditionalCost::Discard(
                s.find_in_hand(P0, discard).unwrap(),
            )],
            ..Payment::from_pool()
        };
        activate(&s, P0, evoker, i, vec![obj(target)], payment)
    };
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    assert!(try_with(&SHOCK, forest).is_err());
    assert!(
        try_with(
            &GRIZZLY_BEARS,
            s.find_in_graveyard(P0, &HILL_GIANT).unwrap()
        )
        .is_err()
    );
    assert!(try_with(&GRIZZLY_BEARS, s.find_in_graveyard(P1, &ISLAND).unwrap()).is_err());
    let s = resolve_top(&try_with(&GRIZZLY_BEARS, forest).unwrap());
    assert!(s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, evoker), 1);
}

// ----- Rampart Architect ------------------------------------------------------

/// Rampart Architect: a Wall as it enters and as it attacks.
#[test]
fn rampart_architect_builds_walls() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[RAMPART_ARCHITECT])
        .build();
    let s = resolve_top(&play(&s, P0, &RAMPART_ARCHITECT, vec![]));
    let wall = named(&s, P0, "Wall Token")[0];
    assert_eq!(pt(&s, wall), (1, 3));
    assert!(s.has_keyword(wall, Keyword::Defender));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAMPART_ARCHITECT])
        .build();
    let architect = bf(&s, P0, &RAMPART_ARCHITECT);
    let s = resolve_top(&attack(&s, P0, &[architect], P1));
    assert_eq!(named(&s, P0, "Wall Token").len(), 1);
}

/// A defender of yours dying may find a basic land; another creature, or an
/// opponent's defender, doesn't.
#[test]
fn rampart_architect_replaces_a_dead_defender_with_a_land() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[RAMPART_ARCHITECT, WALL_OF_STONE, GRIZZLY_BEARS])
        .battlefield(P1, &[WALL_OF_STONE])
        .hand(P0, &[MURDER, MURDER])
        .library(P0, &[FOREST, MISHRAS_FACTORY])
        .build();
    let theirs = play(&s, P0, &MURDER, vec![obj(bf(&s, P1, &WALL_OF_STONE))]);
    assert!(theirs.stack.is_empty() && theirs.pending.is_none());
    let bears = play(&s, P0, &MURDER, vec![obj(bf(&s, P0, &GRIZZLY_BEARS))]);
    assert!(bears.stack.is_empty() && bears.pending.is_none());
    let s = play(&s, P0, &MURDER, vec![obj(bf(&s, P0, &WALL_OF_STONE))]);
    let s = resolve_top(&s);
    let no = option(&s, P0, 0);
    assert_eq!(no.player(P0).library.len(), 2);
    let s = option(&s, P0, 1);
    let factory = find_in_library(&s, P0, &MISHRAS_FACTORY).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![factory]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
}

// ----- Steward of the Harvest -------------------------------------------------

/// Steward of the Harvest: your creatures have the exiled lands' activated
/// abilities, a basic land's mana ability too, while the Steward is there.
#[test]
fn steward_of_the_harvest_lends_the_lands_abilities() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[STEWARD_OF_THE_HARVEST, MURDER])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[FOREST, MISHRAS_FACTORY, ISLAND, SHOCK])
        .build();
    let land = |card: &OracleId| obj(s.find_in_graveyard(P0, card).unwrap());
    let targets = vec![land(&FOREST), land(&MISHRAS_FACTORY)];
    let s = play(&s, P0, &STEWARD_OF_THE_HARVEST, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, targets));
    exiled(&s, &FOREST);
    exiled(&s, &MISHRAS_FACTORY);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    let giant = bf(&s, P0, &HILL_GIANT);
    let steward = bf(&s, P0, &STEWARD_OF_THE_HARVEST);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(
        mana_abilities(&s, giant).len(),
        2,
        "{{T}}: {{G}}, {{T}}: {{C}}"
    );
    assert_eq!(mana_abilities(&s, steward).len(), 2);
    assert!(mana_abilities(&s, theirs).is_empty());
    let before = s.player(P0).mana_pool.get(ManaType::Green);
    let tapped = mana_abilities(&s, giant)
        .into_iter()
        .map(|i| activate(&s, P0, giant, i, vec![], Payment::default()).unwrap())
        .find(|s| s.player(P0).mana_pool.get(ManaType::Green) == before + 1)
        .expect("the Forest's ability");
    assert!(tapped.object(giant).unwrap().tapped);
    // {1}: This land becomes a 2/2 Assembly-Worker: the Giant itself.
    let i = ability_index(&s, giant, "becomes a 2/2");
    let worker = resolve_top(&activate(&s, P0, giant, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&worker, giant), (2, 2));
    let s = play(&s, P0, &MURDER, vec![obj(steward)]);
    assert!(mana_abilities(&s, giant).is_empty());
}

// ----- Will of the Sultai -----------------------------------------------------

/// Will of the Sultai: whoever mills, all your land cards come back tapped,
/// those just milled too; or counters for your lands and trample.
#[test]
fn will_of_the_sultai_returns_lands_or_grows_a_creature() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WILL_OF_THE_SULTAI])
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST, FOREST])
        .graveyard(P0, &[ISLAND])
        .graveyard(P1, &[SWAMP])
        .library(P0, &[MOUNTAIN, SHOCK, MOUNTAIN, FOREST])
        .library(P1, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .build();
    let with_mode = |mode, targets| {
        resolve_top(&cast_mode(
            &s,
            P0,
            &WILL_OF_THE_SULTAI,
            targets,
            Payment::from_pool(),
            Some(mode),
        ))
    };
    let mine = with_mode(0, vec![Target::Player(P0)]);
    for (card, n) in [(ISLAND, 1), (MOUNTAIN, 2), (SWAMP, 0)] {
        let lands = mine.find_all_on_battlefield(P0, &card);
        assert_eq!(lands.len(), n);
        assert!(lands.iter().all(|l| mine.object(*l).unwrap().tapped));
    }
    let theirs = with_mode(0, vec![Target::Player(P1)]);
    assert_eq!(theirs.player(P1).graveyard.len(), 4);
    assert!(theirs.find_on_battlefield(P0, &ISLAND).is_some());
    assert!(theirs.find_on_battlefield(P0, &PLAINS).is_none());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let grown = with_mode(1, vec![obj(bears)]);
    assert_eq!(plus_counters(&grown, bears), 2);
    assert!(grown.has_keyword(bears, Keyword::Trample));
    let card = s.find_in_hand(P0, &WILL_OF_THE_SULTAI).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .modes(vec![0, 1])
                .targets(vec![Target::Player(P0), obj(bears)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err(),
        "no commander"
    );
}
