//! Behaviour tests for the cards of Planechase 2012: each test puts the card in a
//! position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

/// How many permanents with this name `player` controls.
fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().controller == player)
        .filter(|id| face_name(s, **id) == name)
        .count()
}

fn on(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.is_on_battlefield())
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    let o = s.object(id).unwrap();
    o.counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

/// Casts `card` from a full pool and devours `n` of what it may.
fn devour(s: &GameState, card: &OracleId, n: usize) -> GameState {
    let s = play(s, P0, card, vec![]);
    let Some(Decision::EnterSacrificing { candidates, .. }) = s.pending.clone() else {
        panic!("expected devour's choice, got {:?}", s.pending);
    };
    choose(&s, P0, candidates[..n].to_vec())
}

/// An unblocked Grizzly Bears of P0's is returned to put `ninja` in from the
/// hand, attacking.
fn ninjutsu(scenario: Scenario, ninja: &OracleId) -> GameState {
    let s = scenario
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, std::slice::from_ref(ninja))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    let s = try_declare_blocks(&s, P1, &[]).unwrap();
    let s = plenty(Scenario::new(), P0).add_to(&s);
    let card = s.find_in_hand(P0, ninja).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Return(bears)],
        ..Payment::from_pool()
    };
    let i = ability_index(&s, card, "Ninjutsu");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], payment).unwrap());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    s
}

/// Its ability moves it to a creature you control only; umbra armor saves
/// the creature it's on.
#[test]
fn felidar_umbra_moves_and_saves() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &FELIDAR_UMBRA, P0, &GRIZZLY_BEARS)
        .hand(P0, &[MURDER])
        .build();
    let (bears, lions) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &SAVANNAH_LIONS));
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    assert!(use_ability(&s, P0, &FELIDAR_UMBRA, "Attach", obj(giant)).is_err());
    let s = resolve_top(&use_ability(&s, P0, &FELIDAR_UMBRA, "Attach", obj(lions)).unwrap());
    assert!(s.has_keyword(lions, Keyword::Lifelink));
    assert!(!s.has_keyword(bears, Keyword::Lifelink));
    let s = play(&s, P0, &MURDER, obj(lions));
    assert!(on(&s, lions));
    assert!(s.find_in_graveyard(P0, &FELIDAR_UMBRA).is_some());
}

/// Ninjutsu brings it in attacking, as a copy that's also a Ninja; copying
/// nothing it dies.
#[test]
fn sakashimas_student_copies_a_creature() {
    let s = ninjutsu(
        Scenario::new().battlefield(P1, &[SERRA_ANGEL]),
        &SAKASHIMAS_STUDENT,
    );
    let Some(Decision::EnterAsCopy { object, .. }) = s.pending.clone() else {
        panic!("expected an enter-as-copy decision, got {:?}", s.pending);
    };
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let copy = choose(&s, P0, vec![angel]);
    let c = copy.characteristics(object).unwrap();
    assert_eq!(c.name, "Serra Angel");
    assert_eq!(c.subtypes, ["Angel", "Ninja"]);
    let o = copy.object(object).unwrap();
    assert!(o.tapped && o.attacking.is_some());
    let nothing = choose(&s, P0, vec![]);
    assert!(nothing.find_in_graveyard(P0, &SAKASHIMAS_STUDENT).is_some());
}

/// The hand is looked at, and a spell from it is cast free, yours if it's a
/// permanent.
#[test]
fn silent_blade_oni_casts_from_the_damaged_players_hand() {
    let s = ninjutsu(
        Scenario::new().hand(P1, &[HILL_GIANT, FOREST]),
        &SILENT_BLADE_ONI,
    );
    let s = advance_until(&s, |s| s.pending.is_some());
    assert_eq!(s.player(P1).life, 14);
    let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    assert!(cast_from(&s, P0, forest, vec![], free()).is_err());
    let cast = resolve_stack(&cast_from(&s, P0, giant, vec![], free()).unwrap());
    assert!(cast.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

#[test]
fn beetleback_chief_brings_two_goblins() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BEETLEBACK_CHIEF])
        .build();
    let s = resolve_stack(&play(&s, P0, &BEETLEBACK_CHIEF, vec![]));
    assert_eq!(named(&s, P0, "Goblin Token"), 2);
}

#[test]
fn mass_mutiny_borrows_a_creature_or_none() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MASS_MUTINY])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .unknown_library(P1, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    play(&s, P0, &MASS_MUTINY, vec![]);
    let s = play(&s, P0, &MASS_MUTINY, obj(giant));
    let o = s.object(giant).unwrap();
    assert!(o.controller == P0 && !o.tapped);
    assert!(s.has_keyword(giant, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.object(giant).unwrap().controller, P1);
}

/// Ruling: any +1/+1 counters count, as the ability resolves.
#[test]
fn preyseizer_dragon_deals_damage_for_its_counters() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PREYSEIZER_DRAGON])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .build();
    let s = devour(&s, &PREYSEIZER_DRAGON, 2);
    assert_eq!(pt(&s, bf(&s, P0, &PREYSEIZER_DRAGON)), (8, 8));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PREYSEIZER_DRAGON])
        .counters(P0, &PREYSEIZER_DRAGON, CounterKind::PlusOnePlusOne, 3)
        .build();
    let dragon = bf(&s, P0, &PREYSEIZER_DRAGON);
    let s = attack(&s, P0, &[dragon], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
}

/// Ruling: one counter for one creature, four for two, nine for three.
#[test]
fn thromok_enters_with_the_square_of_what_he_devoured() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THROMOK_THE_INSATIABLE])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT])
        .build();
    for n in 1..=3 {
        let s = devour(&s, &THROMOK_THE_INSATIABLE, n);
        let thromok = bf(&s, P0, &THROMOK_THE_INSATIABLE);
        assert_eq!(counters(&s, thromok) as usize, n * n);
    }
    let none = devour(&s, &THROMOK_THE_INSATIABLE, 0);
    assert!(
        none.find_in_graveyard(P0, &THROMOK_THE_INSATIABLE)
            .is_some()
    );
}

#[test]
fn brindle_shoat_leaves_a_bigger_boar() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BRINDLE_SHOAT])
        .hand(P0, &[SHOCK])
        .build();
    let shoat = bf(&s, P0, &BRINDLE_SHOAT);
    let s = resolve_stack(&play(&s, P0, &SHOCK, obj(shoat)));
    let boar = *s
        .battlefield
        .iter()
        .find(|id| face_name(&s, **id) == "Boar Token")
        .unwrap();
    assert_eq!(pt(&s, boar), (3, 3));
    let c = s.characteristics(boar).unwrap();
    assert_eq!(c.colors, [Color::Green]);
}

/// Checked at each upkeep's beginning and on resolution, with the Druid's
/// last existence if it's gone (rulings).
#[test]
fn dreampod_druid_makes_saprolings_while_enchanted() {
    let at = |player, enchanted: bool| {
        let s = Scenario::new().hand(P0, &[SHOCK, DISENCHANT]);
        let s = if enchanted {
            s.battlefield(P0, &[DREAMPOD_DRUID])
                .attached(P0, &HOLY_STRENGTH, P0, &DREAMPOD_DRUID)
        } else {
            s.battlefield(P0, &[DREAMPOD_DRUID])
        };
        at_upkeep_of(s, player)
    };
    for player in [P0, P1] {
        assert!(at(player, false).stack.is_empty());
        let s = resolve_stack(&at(player, true));
        assert_eq!(named(&s, P0, "Saproling Token"), 1);
    }
    let s = plenty(Scenario::new(), P0).add_to(&at(P0, true));
    let druid = bf(&s, P0, &DREAMPOD_DRUID);
    let aura = bf(&s, P0, &HOLY_STRENGTH);
    let bare = resolve_stack(&play(&s, P0, &DISENCHANT, obj(aura)));
    assert_eq!(named(&bare, P0, "Saproling Token"), 0);
    let twice = Scenario::new().hand(P0, &[MURDER]).add_to(&s);
    let dead = resolve_stack(&play(&twice, P0, &MURDER, obj(druid)));
    assert_eq!(named(&dead, P0, "Saproling Token"), 1);
}

#[test]
fn baleful_strix_draws() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BALEFUL_STRIX])
        .unknown_library(P0, 3)
        .build();
    let s = resolve_stack(&play(&s, P0, &BALEFUL_STRIX, vec![]));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Rulings: the Insect comes before the spell resolves, and only for an
/// opponent's spell.
#[test]
fn dragonlair_spider_answers_each_opposing_spell() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[DRAGONLAIR_SPIDER])
        .hand(P0, &[SHOCK])
        .hand(P1, &[SHOCK])
        .build();
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(named(&s, P0, "Insect Token"), 0);
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &SHOCK, vec![Target::Player(P0)]);
    assert_eq!(named(&s, P0, "Insect Token"), 1);
    assert_eq!(s.player(P0).life, 20, "the spell is still on the stack");
}

/// Rulings: generic mana only, and only for spells.
#[test]
fn elderwood_scion_taxes_them_and_helps_you() {
    let s = Scenario::new()
        .battlefield(P0, &[ELDERWOOD_SCION, GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Black, 2)
        .mana(P1, ManaType::Red, 2)
        .build();
    let (scion, bears) = (bf(&s, P0, &ELDERWOOD_SCION), bf(&s, P0, &GRIZZLY_BEARS));
    assert!(try_cast(&s, P0, &MURDER, obj(bears), Payment::from_pool()).is_err());
    try_cast(&s, P0, &MURDER, obj(scion), Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P0));
    assert!(try_cast(&s, P1, &SHOCK, obj(scion), Payment::from_pool()).is_err());
    try_cast(&s, P1, &SHOCK, obj(bears), Payment::from_pool()).unwrap();
    let s = Scenario::new().mana(P1, ManaType::Red, 1).add_to(&s);
    try_cast(&s, P1, &SHOCK, obj(scion), Payment::from_pool()).unwrap();
}

#[test]
fn etherium_horn_sorcerer_returns_and_cascades_again() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ETHERIUM_HORN_SORCERER])
        .library(P0, &[FOREST, SHIVAN_DRAGON, GRIZZLY_BEARS, FOREST])
        .build();
    let s = resolve_top(&use_ability(&s, P0, &ETHERIUM_HORN_SORCERER, "Return", vec![]).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &ETHERIUM_HORN_SORCERER,
        vec![],
        Payment::from_pool(),
    ));
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &ETHERIUM_HORN_SORCERER).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

#[test]
fn indrik_umbra_draws_every_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &INDRIK_UMBRA, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[HILL_GIANT, WALKING_CORPSE])
        .battlefield_tapped(P1, &[SAVANNAH_LIONS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let (giant, corpse) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &WALKING_CORPSE));
    assert_eq!(pt(&s, bears), (6, 6));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, bears), (corpse, bears)]).is_ok());
}

#[test]
fn krond_exiles_only_while_enchanted() {
    let scenario = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[KROND_THE_DAWN_CLAD])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[DISENCHANT])
    };
    let s = scenario().build();
    let krond = bf(&s, P0, &KROND_THE_DAWN_CLAD);
    assert!(attack(&s, P0, &[krond], P1).stack.is_empty());

    let s = scenario()
        .attached(P0, &HOLY_STRENGTH, P0, &KROND_THE_DAWN_CLAD)
        .build();
    let (giant, aura) = (bf(&s, P1, &HILL_GIANT), bf(&s, P0, &HOLY_STRENGTH));
    let krond = bf(&s, P0, &KROND_THE_DAWN_CLAD);
    let s = choose_targets(&attack(&s, P0, &[krond], P1), P0, obj(giant));
    exiled(&resolve_top(&s), &HILL_GIANT);
    let s = plenty(Scenario::new(), P0).add_to(&s);
    let s = resolve_stack(&play(&s, P0, &DISENCHANT, obj(aura)));
    assert!(on(&s, giant), "not enchanted as it resolves");
}

/// Rulings: each cascade triggers and resolves by itself, both for a spell
/// cheaper than 8.
#[test]
fn maelstrom_wanderer_cascades_twice_and_gives_haste() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MAELSTROM_WANDERER])
        .library(P0, &[FOREST, GRIZZLY_BEARS, SHIVAN_DRAGON, FOREST])
        .build();
    let s = cast(&s, P0, &MAELSTROM_WANDERER, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 3);
    let s = resolve_top(&s);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&s);
    let dragon = exiled(&s, &SHIVAN_DRAGON);
    let s = resolve_stack(&cast_from(&s, P0, dragon, vec![], free()).unwrap());
    for card in [GRIZZLY_BEARS, SHIVAN_DRAGON, MAELSTROM_WANDERER] {
        assert!(s.has_keyword(bf(&s, P0, &card), Keyword::Haste));
    }
}

#[test]
fn shardless_agent_cascades_under_three() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SHARDLESS_AGENT])
        .library(P0, &[MURDER, GRIZZLY_BEARS, FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHARDLESS_AGENT,
        vec![],
        Payment::from_pool(),
    ));
    exiled(&s, &GRIZZLY_BEARS);
    let s = resolve_stack(&option(&s, P0, 0));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &SHARDLESS_AGENT).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Ruling: leaving with other creatures, Vela triggers for each of them.
#[test]
fn vela_drains_for_each_creature_leaving() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(
            P0,
            &[VELA_THE_NIGHT_CLAD, GRIZZLY_BEARS, HILL_GIANT, FOREST],
        )
        .battlefield(P1, &[WALKING_CORPSE])
        .hand(P0, &[DROWN_IN_SHAPELESSNESS, WRATH_OF_GOD])
        .build();
    let (vela, bears) = (bf(&s, P0, &VELA_THE_NIGHT_CLAD), bf(&s, P0, &GRIZZLY_BEARS));
    assert!(s.has_keyword(vela, Keyword::Intimidate));
    assert!(s.has_keyword(bears, Keyword::Intimidate));
    assert!(!s.has_keyword(bf(&s, P1, &WALKING_CORPSE), Keyword::Intimidate));
    let s = resolve_stack(&play(&s, P0, &DROWN_IN_SHAPELESSNESS, obj(bears)));
    assert_eq!(s.player(P1).life, 19);
    let s = resolve_stack(&play(&s, P0, &WRATH_OF_GOD, vec![]));
    assert_eq!(s.player(P1).life, 17, "Vela and the Giant, not the Corpse");
}

/// Ruling: outside Planechase the planar die ability has no effect.
#[test]
fn fractured_powerstone_rolls_at_sorcery_speed_for_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[FRACTURED_POWERSTONE])
        .hand(P1, &[SHOCK])
        .build();
    let rolled = use_ability(&s, P0, &FRACTURED_POWERSTONE, "planar die", vec![]).unwrap();
    assert_eq!(rolled.stack.len(), 1);
    let rolled = resolve_top(&rolled);
    assert!(
        rolled
            .object(bf(&rolled, P0, &FRACTURED_POWERSTONE))
            .unwrap()
            .tapped
    );
    assert_eq!(rolled.player(P0).mana_pool.total(), 0);
    let stone = bf(&s, P0, &FRACTURED_POWERSTONE);
    let mana = activate(&s, P0, stone, 0, vec![], Payment::default()).unwrap();
    assert_eq!(mana.player(P0).mana_pool.get(ManaType::Colorless), 1);
    let combat = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let late = use_ability(&combat, P0, &FRACTURED_POWERSTONE, "planar die", vec![]);
    assert!(late.is_err());
}

#[test]
fn sai_of_the_shinobi_jumps_to_an_entering_creature() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &SAI_OF_THE_SHINOBI, P0, &HILL_GIANT)
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let moved = option(&s, P0, 1);
    assert_eq!((pt(&moved, bears), pt(&moved, giant)), ((3, 3), (3, 3)));
    let stayed = option(&s, P0, 0);
    assert_eq!((pt(&stayed, bears), pt(&stayed, giant)), ((2, 2), (4, 4)));
}
