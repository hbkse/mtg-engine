//! Behaviour tests for the blue Alliances (ALL) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Spiny Starfish: a Starfish for each time it regenerated this turn, by
/// whatever shield; an unused shield doesn't count, and with none used
/// the ability doesn't trigger.
#[test]
fn spiny_starfish_counts_its_regenerations() {
    let s = Scenario::new()
        .battlefield(P0, &[SPINY_STARFISH])
        .hand(P0, &[SHOCK, SHOCK, REGENERATE])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let fish = s.find_on_battlefield(P0, &SPINY_STARFISH).unwrap();
    let target = || vec![Target::Object(fish)];
    let i = ability_index(&s, fish, "Regenerate");
    let shield = |s: &GameState| {
        resolve_top(&activate(s, P0, fish, i, vec![], Payment::from_pool()).unwrap())
    };
    let tokens = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.name == "Starfish Token" && o.card.is_token)
            .count()
    };
    let unused = advance_until(&shield(&s), |s| s.turn.step == Step::End);
    assert!(unused.stack.is_empty());
    let s = resolve_top(&cast(
        &shield(&s),
        P0,
        &SHOCK,
        target(),
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(&s, P0, &REGENERATE, target(), Payment::from_pool()));
    let s = resolve_top(&cast(&s, P0, &SHOCK, target(), Payment::from_pool()));
    let s = shield(&s);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(tokens(&s), 2);
}

#[test]
fn storm_elemental_grows_for_a_snow_land() {
    let run = |top: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[STORM_ELEMENTAL])
            .library(P0, &[top])
            .mana(P0, ManaType::Blue, 1)
            .build();
        let elemental = s.find_on_battlefield(P0, &STORM_ELEMENTAL).unwrap();
        let i = ability_index(&s, elemental, "snow land");
        let s = activate(&s, P0, elemental, i, vec![], Payment::from_pool()).unwrap();
        resolve_top(&s).power(elemental)
    };
    assert_eq!(run(SNOW_COVERED_ISLAND), Some(4));
    assert_eq!(run(ISLAND), Some(3));
}

#[test]
fn storm_elemental_taps_a_flier() {
    let s = Scenario::new()
        .battlefield(P0, &[STORM_ELEMENTAL])
        .battlefield(P1, &[STORM_CROW, GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let on = |p, c: &OracleId| s.find_on_battlefield(p, c).unwrap();
    let elemental = on(P0, &STORM_ELEMENTAL);
    let crow = on(P1, &STORM_CROW);
    let i = ability_index(&s, elemental, "Tap target");
    let tap = |t| {
        activate(
            &s,
            P0,
            elemental,
            i,
            vec![Target::Object(t)],
            Payment::from_pool(),
        )
    };
    assert!(tap(on(P1, &GRIZZLY_BEARS)).is_err());
    assert!(
        resolve_top(&tap(crow).unwrap())
            .object(crow)
            .unwrap()
            .tapped
    );
}

/// Spiny Starfish: the number is counted as the ability resolves (its
/// ruling), even if the Starfish has left the battlefield (608.2h).
#[test]
fn spiny_starfish_counts_after_it_left() {
    let s = Scenario::new()
        .battlefield(P0, &[SPINY_STARFISH, ISLAND])
        .hand(P0, &[SHOCK, UNSUMMON])
        .battlefield(P0, &[MOUNTAIN, ISLAND])
        .build();
    let fish = s.find_on_battlefield(P0, &SPINY_STARFISH).unwrap();
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Island")
        .map(|o| o.id)
        .collect();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let to = || vec![Target::Object(fish)];
    let i = ability_index(&s, fish, "Regenerate");
    let shield = activate(&s, P0, fish, i, vec![], Payment::tap(&lands[..1])).unwrap();
    let s = resolve_top(&shield);
    let s = resolve_top(&cast(&s, P0, &SHOCK, to(), Payment::tap(&[mountain])));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&cast(&s, P0, &UNSUMMON, to(), Payment::tap(&lands[1..])));
    assert!(s.find_on_battlefield(P0, &SPINY_STARFISH).is_none());
    let s = resolve_top(&s);
    let tokens = s
        .permanents()
        .filter(|o| o.card.name == "Starfish Token")
        .count();
    assert_eq!(tokens, 1);
}

/// The game with `card` on P0's battlefield and `counters` age counters on
/// it, its cumulative upkeep about to resolve in turn 3's upkeep.
fn all_blue_at_upkeep(scenario: Scenario, card: &OracleId, counters: u32) -> (GameState, ObjectId) {
    let s = scenario
        .battlefield(P0, std::slice::from_ref(card))
        .counters(P0, card, CounterKind::age(), counters)
        .step(Step::PrecombatMain)
        .unknown_library(P1, 10)
        .build();
    let id = s.find_on_battlefield(P0, card).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    (s, id)
}

/// Thought Lash: "Cumulative upkeep—Exile the top card of your library.";
/// "When a player doesn't pay this enchantment's cumulative upkeep, that
/// player exiles all cards from their library." Paid with two counters:
/// two cards; declined, it's sacrificed and the trigger exiles the rest.
#[test]
fn thought_lash_exiles_a_card_for_each_counter_or_the_whole_library() {
    let lib = |n| Scenario::new().unknown_library(P0, n);
    let (s, id) = all_blue_at_upkeep(lib(10), &THOUGHT_LASH, 1);
    let s = resolve_top(&s);
    let paid = option(&s, P0, 0);
    assert!(paid.object(id).is_some_and(|o| o.is_on_battlefield()));
    assert_eq!(paid.player(P0).library.len(), 8);
    assert!(paid.stack.is_empty());
    let not = option(&s, P0, 1);
    assert!(not.find_in_graveyard(P0, &THOUGHT_LASH).is_some());
    assert_eq!(not.player(P0).library.len(), 10);
    let not = resolve_top(&not);
    assert!(not.player(P0).library.is_empty());
    assert_eq!(not.player(P1).library.len(), s.player(P1).library.len());
    // Rule 118.3: one card can't pay for two counters.
    let (s, id) = all_blue_at_upkeep(lib(1), &THOUGHT_LASH, 1);
    let s = resolve_top(&s);
    assert!(s.pending.is_none() && s.object(id).is_none());
    assert!(resolve_top(&s).player(P0).library.is_empty());
}

/// Thought Lash: "Exile the top card of your library: Prevent the next 1
/// damage that would be dealt to you this turn." Ruling: not with an empty
/// library.
#[test]
fn thought_lash_prevents_one_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[THOUGHT_LASH])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 1)
        .build();
    let id = s.find_on_battlefield(P0, &THOUGHT_LASH).unwrap();
    let index = ability_index(&s, id, "Prevent the next 1 damage");
    let s = activate(&s, P0, id, index, vec![], Payment::default()).unwrap();
    assert!(s.player(P0).library.is_empty());
    assert!(activate(&s, P0, id, index, vec![], Payment::default()).is_err());
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(resolve_top(&s).player(P0).life, 18);
}

/// Benthic Explorers: "{T}, Untap a tapped land an opponent controls: Add
/// one mana of any type that land could produce." Rulings: not without
/// such a land; the costs and riders of the land's abilities don't matter;
/// what replaces its mana does.
#[test]
fn benthic_explorers_untaps_an_opponents_land() {
    let at = |theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[BENTHIC_EXPLORERS])
            .battlefield_tapped(P0, &[FOREST])
            .battlefield_tapped(P1, theirs)
            .battlefield(P1, &[MOUNTAIN])
            .build();
        let id = s.find_on_battlefield(P0, &BENTHIC_EXPLORERS).unwrap();
        (s, id)
    };
    let untapping = |s: &GameState, id, land, kind| {
        let payment = Payment {
            additional: vec![AdditionalCost::Untap(vec![land])],
            ..Payment::default()
        };
        activate_for_mana(s, P0, id, 0, payment, kind)
    };
    let (s, id) = at(&[VIVID_CRAG]);
    let crag = s.find_on_battlefield(P1, &VIVID_CRAG).unwrap();
    let done = untapping(&s, id, crag, ManaType::Green).unwrap();
    assert_eq!(done.player(P0).mana_pool.get(ManaType::Green), 1);
    assert!(!done.object(crag).unwrap().tapped);
    assert!(done.object(id).unwrap().tapped);
    let (s, id) = at(&[SWAMP]);
    let swamp = s.find_on_battlefield(P1, &SWAMP).unwrap();
    assert!(untapping(&s, id, swamp, ManaType::Blue).is_err());
    assert!(untapping(&s, id, swamp, ManaType::Black).is_ok());
    let (s, id) = at(&[]);
    assert!(!mtg_engine::queries::can_activate(&s, P0, id, 0));
}

/// `player`'s permanent of this card.
fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} isn't {player}'s"))
}

/// Activates the ability with this text, paying from the pool.
fn activated(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    text: &str,
    targets: &[ObjectId],
    additional: Vec<AdditionalCost>,
) -> Result<GameState, InvalidAction> {
    let payment = Payment {
        additional,
        ..Payment::from_pool()
    };
    let targets = targets.iter().map(|t| Target::Object(*t)).collect();
    activate(
        s,
        player,
        source,
        ability_index(s, source, text),
        targets,
        payment,
    )
}

/// The next upkeep, with something on the stack or a target to choose.
fn next_upkeep(s: &GameState) -> GameState {
    let turn = s.turn.number;
    advance_until(s, |s| {
        s.turn.number > turn
            && s.turn.step == Step::Upkeep
            && (s.pending.is_some() || !s.stack.is_empty())
    })
}

fn size(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

/// Casting it for this card, exiled from your hand.
fn pitch(s: &GameState, card: &OracleId) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: vec![AdditionalCost::Exile(s.find_in_hand(P0, card).unwrap())],
        ..Payment::default()
    }
}

/// Arcane Denial: a card for you and up to two for the spell's controller,
/// at the next upkeep.
#[test]
fn arcane_denial_pays_everyone() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[ARCANE_DENIAL])
        .hand(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Red, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = cast(&s, P1, &HILL_GIANT, vec![], Payment::from_pool());
    let at = vec![Target::Object(spell_at(&s, 0))];
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &ARCANE_DENIAL, at, Payment::from_pool()));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let mut s = next_upkeep(&s);
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match s.pending {
            Some(_) => option(&s, P1, 1),
            None => resolve_top(&s),
        };
    }
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (1, 1));
}

/// Awesome Presence: {3} for each blocker.
#[test]
fn awesome_presence_costs_three_to_block() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, FOREST, FOREST])
        .attached(P0, &AWESOME_PRESENCE, P0, &HILL_GIANT)
        .step(Step::DeclareAttackers)
        .build();
    let (giant, bears) = (on(&s, P0, &HILL_GIANT), on(&s, P1, &GRIZZLY_BEARS));
    let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    assert!(try_declare_blocks(&s, P1, &[(bears, giant)]).is_err());
    let paying = GameAction::DeclareBlockers {
        player: P1,
        blockers: vec![BlockDeclaration {
            blocker: bears,
            attacker: giant,
        }],
        payment: Payment::tap(&s.find_all_on_battlefield(P1, &FOREST)),
    };
    assert!(apply(&s, paying, &ApplyFlags::NONE).is_ok());
}

/// Force of Will: a blue card and 1 life in place of its mana.
#[test]
fn force_of_will_for_a_blue_card() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[FORCE_OF_WILL, OPT, SHOCK])
        .hand(P1, &[HILL_GIANT])
        .mana(P1, ManaType::Red, 4)
        .build();
    let s = cast(&s, P1, &HILL_GIANT, vec![], Payment::from_pool());
    let at = vec![Target::Object(spell_at(&s, 0))];
    let s = act(&s, GameAction::pass(P1));
    let with = |c: &OracleId| try_cast(&s, P0, &FORCE_OF_WILL, at.clone(), pitch(&s, c));
    assert!(with(&SHOCK).is_err());
    let s = with(&OPT).unwrap();
    assert_eq!(s.player(P0).life, 19);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    exiled(&s, &OPT);
}

/// Foresight exiles three cards of your choice and draws one later.
#[test]
fn foresight_thins_the_library() {
    let s = Scenario::new()
        .hand(P0, &[FORESIGHT])
        .library(P0, &[ISLAND, SWAMP, FOREST, PLAINS, MOUNTAIN])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let ids = [&ISLAND, &SWAMP, &FOREST].map(|c| find_in_library(&s, P0, c).unwrap());
    let s = resolve_top(&cast(&s, P0, &FORESIGHT, vec![], Payment::from_pool()));
    let s = choose(&s, P0, ids.to_vec());
    assert_eq!(
        (exiled_owned_by(&s, P0).len(), s.player(P0).library.len()),
        (3, 2)
    );
}

/// Lat-Nam's Legacy: two cards for the one shuffled away; with an empty
/// hand, none.
#[test]
fn lat_nams_legacy_trades_one_for_two() {
    for (hand, drawn) in [(vec![SHOCK], 2), (vec![], 0)] {
        let s = Scenario::new()
            .hand(P0, &[LAT_NAMS_LEGACY])
            .hand(P0, &hand)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .mana(P0, ManaType::Blue, 2)
            .build();
        let mut s = resolve_top(&cast(
            &s,
            P0,
            &LAT_NAMS_LEGACY,
            vec![],
            Payment::from_pool(),
        ));
        if s.pending.is_some() {
            s = choose(&s, P0, vec![s.find_in_hand(P0, &SHOCK).unwrap()]);
        }
        assert!(s.player(P0).hand.is_empty());
        let s = advance_until(&s, |s| {
            s.turn.number == 2 && s.turn.step == Step::PrecombatMain
        });
        assert_eq!(s.player(P0).hand.len(), drawn);
    }
}

/// Phantasmal Sphere: grows and costs more each upkeep; leaving, it gives
/// the opponent an Orb its size.
#[test]
fn phantasmal_sphere_becomes_an_orb() {
    let s = Scenario::new()
        .battlefield(P0, &[PHANTASMAL_SPHERE, FOREST])
        .active_player(P1)
        .step(Step::PostcombatMain)
        .unknown_library(P0, 5)
        .build();
    let sphere = on(&s, P0, &PHANTASMAL_SPHERE);
    let s = resolve_top(&next_upkeep(&s));
    let forest = Payment::tap(&[on(&s, P0, &FOREST)]);
    let kept = pay(&s, P0, Some(forest));
    assert_eq!(size(&kept, sphere), (1, 2));
    let mut s = pay(&s, P0, None);
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    let s = resolve_top(&s);
    let orb = s.find_on_battlefield_named(P1, "Orb Token").unwrap();
    assert_eq!(size(&s, orb), (1, 1));
    assert!(s.has_keyword(orb, Keyword::Flying));
}

/// Suffocation: only after a red instant or sorcery spell hurt you, and
/// back at its controller.
#[test]
fn suffocation_answers_a_burn_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SUFFOCATION])
        .hand(P1, &[SHOCK])
        .battlefield(P1, &[PRODIGAL_SORCERER])
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let suffocate = |s: &GameState| {
        let s = act(s, GameAction::pass(P1));
        try_cast(&s, P0, &SUFFOCATION, vec![], Payment::from_pool())
    };
    assert!(suffocate(&s).is_err());
    let ping = on(&s, P1, &PRODIGAL_SORCERER);
    let i = ability_index(&s, ping, "1 damage");
    let at = vec![Target::Player(P0)];
    let s = resolve_top(&activate(&s, P1, ping, i, at.clone(), Payment::default()).unwrap());
    assert!(suffocate(&s).is_err(), "a creature's damage");
    let s = resolve_top(&cast(&s, P1, &SHOCK, at, Payment::from_pool()));
    let s = resolve_top(&suffocate(&s).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 16));
}

/// Tidal Control: anyone may counter a red or green spell for 2 life or
/// {2}.
#[test]
fn tidal_control_is_open_to_all() {
    let s = Scenario::new()
        .battlefield(P1, &[TIDAL_CONTROL])
        .hand(P1, &[SHOCK, OPT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let tide = on(&s, P1, &TIDAL_CONTROL);
    let i = ability_index(&s, tide, "Counter target");
    let counter = |s: &GameState, payment| {
        let s = act(s, GameAction::pass(P1));
        let at = vec![Target::Object(spell_at(&s, 0))];
        activate(&s, P0, tide, i, at, payment)
    };
    let blue = Payment::from_pool().with_pool(vec![1]);
    let opt = cast(&s, P1, &OPT, vec![], blue);
    assert!(counter(&opt, Payment::from_pool()).is_err());
    let red = Payment::from_pool().with_pool(vec![0]);
    let shock = cast(&s, P1, &SHOCK, vec![Target::Player(P0)], red);
    let mana = resolve_top(&counter(&shock, Payment::from_pool()).unwrap());
    assert!(mana.stack.is_empty() && mana.player(P0).life == 20);
    assert_eq!(mana.player(P0).mana_pool.total(), 0);
    let life = Payment {
        additional: vec![AdditionalCost::PayLife],
        ..Payment::default()
    };
    let life = resolve_top(&counter(&shock, life).unwrap());
    assert!(life.stack.is_empty() && life.player(P0).life == 18);
}

/// Viscerid Drone: a creature and a Swamp, two permanents; the snow Swamp
/// one takes artifact creatures too.
#[test]
fn viscerid_drone_drags_creatures_under() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[VISCERID_DRONE, GRIZZLY_BEARS, SWAMP, SNOW_COVERED_SWAMP],
        )
        .battlefield(P1, &[HILL_GIANT, ORNITHOPTER])
        .build();
    let drone = on(&s, P0, &VISCERID_DRONE);
    let use_it = |text: &str, swamp: &OracleId, target: &OracleId| {
        let cost = [&GRIZZLY_BEARS, swamp].map(|c| AdditionalCost::Sacrifice(on(&s, P0, c)));
        activated(&s, P0, drone, text, &[on(&s, P1, target)], cost.to_vec())
    };
    let plain = "nonartifact";
    let snow = "snow Swamp";
    assert!(use_it(plain, &SWAMP, &ORNITHOPTER).is_err());
    assert!(use_it(snow, &SWAMP, &ORNITHOPTER).is_err());
    assert!(use_it(plain, &SWAMP, &HILL_GIANT).is_ok());
    let s = resolve_top(&use_it(snow, &SNOW_COVERED_SWAMP, &ORNITHOPTER).unwrap());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
}
