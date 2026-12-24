//! Ice Age (ICE): colorless cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Baton of Morale gives banding, as often as it's paid for.
#[test]
fn baton_of_morale_gives_banding() {
    let s = Scenario::new()
        .battlefield(P0, &[BATON_OF_MORALE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let mut s = s;
    for id in [bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT)] {
        let on = vec![Target::Object(id)];
        s = resolve_top(&use_ability(&s, P0, &BATON_OF_MORALE, "banding", on).unwrap());
        assert!(s.has_keyword(id, Keyword::Banding));
    }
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

/// Aegis of the Meek: only a 1/1.
#[test]
fn aegis_of_the_meek_shields_a_one_one() {
    let s = Scenario::new()
        .battlefield(P0, &[AEGIS_OF_THE_MEEK, RAGING_GOBLIN, SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let aegis = on(&s, P0, &AEGIS_OF_THE_MEEK);
    let at = |card: &OracleId| activated(&s, P0, aegis, "+1/+2", &[on(&s, P0, card)], vec![]);
    assert!(at(&SAVANNAH_LIONS).is_err());
    let s = resolve_top(&at(&RAGING_GOBLIN).unwrap());
    assert_eq!(size(&s, on(&s, P0, &RAGING_GOBLIN)), (2, 3));
}

/// Arcum's Sleigh: during combat, when the defending player controls a snow
/// land.
#[test]
fn arcums_sleigh_needs_snow_under_the_defender() {
    for (land, works) in [(SNOW_COVERED_FOREST, true), (FOREST, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[ARCUMS_SLEIGH, HILL_GIANT, MOUNTAIN, MOUNTAIN])
            .battlefield(P0, &[SNOW_COVERED_ISLAND])
            .battlefield(P1, &[land])
            .build();
        let (sleigh, giant) = (on(&s, P0, &ARCUMS_SLEIGH), on(&s, P0, &HILL_GIANT));
        let mountains = Payment::tap(&s.find_all_on_battlefield(P0, &MOUNTAIN));
        let ride = |s: &GameState| {
            let i = ability_index(s, sleigh, "vigilance");
            activate(
                s,
                P0,
                sleigh,
                i,
                vec![Target::Object(giant)],
                mountains.clone(),
            )
        };
        assert!(ride(&s).is_err());
        let s = attack(&to_declare_attackers(&s), P0, &[giant], P1);
        assert_eq!(ride(&s).is_ok(), works);
    }
}

/// Arcum's Weathervane: a snow land isn't one any more, a basic becomes
/// one, for good; a nonbasic can't.
#[test]
fn arcums_weathervane_turns_the_weather() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCUMS_WEATHERVANE, ARCUMS_WEATHERVANE])
        .battlefield(P1, &[SNOW_COVERED_FOREST, ISLAND, SOLDEVI_EXCAVATIONS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let vanes = s.find_all_on_battlefield(P0, &ARCUMS_WEATHERVANE);
    let two = Payment::from_pool().with_pool(vec![0, 1]);
    let turn = |s: &GameState, vane, text, card: &OracleId| {
        let at = vec![Target::Object(on(s, P1, card))];
        activate(s, P0, vane, ability_index(s, vane, text), at, two.clone())
    };
    let snow = |s: &GameState, card: &OracleId| {
        let land = on(s, P1, card);
        s.characteristics(land)
            .unwrap()
            .supertypes
            .contains(&Supertype::Snow)
    };
    assert!(turn(&s, vanes[0], "becomes snow", &SOLDEVI_EXCAVATIONS).is_err());
    assert!(turn(&s, vanes[0], "becomes snow", &SNOW_COVERED_FOREST).is_err());
    let s = resolve_top(&turn(&s, vanes[0], "becomes snow", &ISLAND).unwrap());
    let s = resolve_top(&turn(&s, vanes[1], "no longer", &SNOW_COVERED_FOREST).unwrap());
    let s = through_end_step(&s);
    assert!(snow(&s, &ISLAND) && !snow(&s, &SNOW_COVERED_FOREST));
}

/// Arcum's Whistle: its mana value in mana, or the creature must attack.
#[test]
fn arcums_whistle_calls_a_creature_out() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ARCUMS_WHISTLE])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let (whistle, bears) = (on(&s, P0, &ARCUMS_WHISTLE), on(&s, P1, &GRIZZLY_BEARS));
    let s = act(&s, GameAction::pass(P1));
    let s =
        resolve_top(&activated(&s, P0, whistle, "attacks this turn", &[bears], vec![]).unwrap());
    let forests = Payment::tap(&s.find_all_on_battlefield(P1, &FOREST));
    let paid = to_declare_attackers(&pay(&s, P1, Some(forests)));
    assert!(try_declare_attack(&paid, P1, &[], P0).is_ok());
    let s = to_declare_attackers(&pay(&s, P1, None));
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    let s = through_end_step(&attack(&s, P1, &[bears], P0));
    assert!(s.object(bears).is_some());
}

/// Celestial Sword: its controller sacrifices the creature at the end step.
#[test]
fn celestial_sword_costs_the_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[CELESTIAL_SWORD, HILL_GIANT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let (sword, giant) = (on(&s, P0, &CELESTIAL_SWORD), on(&s, P0, &HILL_GIANT));
    let s = resolve_top(&activated(&s, P0, sword, "+3/+3", &[giant], vec![]).unwrap());
    assert_eq!(size(&s, giant), (6, 6));
    assert!(through_end_step(&s).object(giant).is_none());
}

/// Goblin Lyre: your creatures' number to the opponent, or theirs to you.
#[test]
fn goblin_lyre_strikes_one_side_or_the_other() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..8 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[GOBLIN_LYRE, HILL_GIANT, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, GRIZZLY_BEARS])
            .build();
        let lyre = on(&s, P0, &GOBLIN_LYRE);
        let at = |p| vec![Target::Player(p)];
        assert!(activate(&s, P0, lyre, 0, at(P0), Payment::default()).is_err());
        let s = resolve_top(&activate(&s, P0, lyre, 0, at(P1), Payment::default()).unwrap());
        seen.insert((s.player(P0).life, s.player(P1).life));
    }
    assert_eq!(seen, [(17, 20), (20, 18)].into());
}

/// The Talismans: {3} untaps a permanent whenever anyone casts a spell of
/// their color.
#[test]
fn a_talisman_untaps_for_three() {
    let s = Scenario::new()
        .battlefield(P0, &[HEMATITE_TALISMAN, FOREST, FOREST, FOREST])
        .battlefield_tapped(P0, &[HILL_GIANT])
        .active_player(P1)
        .hand(P1, &[SHOCK, OPT])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Blue, 1)
        .unknown_library(P1, 3)
        .build();
    let giant = on(&s, P0, &HILL_GIANT);
    let one = |n| Payment::from_pool().with_pool(vec![n]);
    assert_eq!(cast(&s, P1, &OPT, vec![], one(1)).stack.len(), 1);
    let s = cast(&s, P1, &SHOCK, vec![Target::Player(P0)], one(0));
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_top(&s);
    let forests = Payment::tap(&s.find_all_on_battlefield(P0, &FOREST));
    let s = pay(&s, P0, Some(forests));
    assert!(!s.object(giant).unwrap().tapped);
}

/// Jester's Mask: the opponent's hand goes away and as many cards of your
/// choice take its place.
#[test]
fn jesters_mask_picks_a_new_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[JESTERS_MASK])
        .hand(P1, &[SHOCK, OPT])
        .library(P1, &[ISLAND, SWAMP, FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mask = on(&s, P0, &JESTERS_MASK);
    let i = ability_index(&s, mask, "Search that player");
    let at = vec![Target::Player(P1)];
    let s = resolve_top(&activate(&s, P0, mask, i, at, Payment::from_pool()).unwrap());
    let ids = [&ISLAND, &SWAMP, &SHOCK].map(|c| find_in_library(&s, P1, c).unwrap());
    let pick = |ids: &[ObjectId]| {
        let objects = ids.to_vec();
        let action = GameAction::ChooseObjects {
            player: P0,
            objects,
        };
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(pick(&ids).is_err() && pick(&ids[..1]).is_err());
    let s = pick(&ids[1..]).unwrap();
    assert!(s.find_in_hand(P1, &SWAMP).is_some() && s.find_in_hand(P1, &SHOCK).is_some());
    assert_eq!(
        (s.player(P1).hand.len(), s.player(P1).library.len()),
        (2, 3)
    );
}

/// Naked Singularity: each basic land type gives another color.
#[test]
fn naked_singularity_scrambles_the_basics() {
    let s = Scenario::new()
        .battlefield(P1, &[NAKED_SINGULARITY])
        .battlefield(P0, &[PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST])
        .build();
    for (land, mana) in [
        (PLAINS, ManaType::Red),
        (ISLAND, ManaType::Green),
        (SWAMP, ManaType::White),
        (MOUNTAIN, ManaType::Blue),
        (FOREST, ManaType::Black),
    ] {
        let s = activate(&s, P0, on(&s, P0, &land), 0, vec![], Payment::default()).unwrap();
        assert_eq!(s.player(P0).mana_pool.get(mana), 1);
        assert_eq!(s.player(P0).mana_pool.total(), 1);
    }
}

/// Runed Arch: X creatures with power 2 or less.
#[test]
fn runed_arch_lets_small_creatures_through() {
    let s = Scenario::new()
        .battlefield(P0, &[RUNED_ARCH, GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let arch = on(&s, P0, &RUNED_ARCH);
    let i = ability_index(&s, arch, "can't be blocked");
    let [bears, lions, giant] =
        [&GRIZZLY_BEARS, &SAVANNAH_LIONS, &HILL_GIANT].map(|c| Target::Object(on(&s, P0, c)));
    let at = |ids: Vec<Target>| activate_x(&s, P0, arch, i, ids, Payment::from_pool(), 2);
    assert!(at(vec![bears, giant]).is_err() && at(vec![bears]).is_err());
    assert!(at(vec![bears, lions]).is_ok());
}

/// Snow Fortress shoots only a grounded creature attacking you.
#[test]
fn snow_fortress_shoots_attackers() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SNOW_FORTRESS, FOREST, FOREST, FOREST])
        .battlefield(P1, &[SAVANNAH_LIONS, AIR_ELEMENTAL, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let ids = [&SAVANNAH_LIONS, &AIR_ELEMENTAL, &GRIZZLY_BEARS].map(|c| on(&s, P1, c));
    let fortress = on(&s, P0, &SNOW_FORTRESS);
    let s = act(&attack(&s, P1, &ids[..2], P0), GameAction::pass(P1));
    let i = ability_index(&s, fortress, "1 damage");
    let forests = Payment::tap(&s.find_all_on_battlefield(P0, &FOREST));
    let at = |id| {
        activate(
            &s,
            P0,
            fortress,
            i,
            vec![Target::Object(id)],
            forests.clone(),
        )
    };
    assert!(at(ids[1]).is_err() && at(ids[2]).is_err());
    assert!(resolve_top(&at(ids[0]).unwrap()).object(ids[0]).is_none());
}

/// Soldevi Golem: untapping an opponent's creature untaps it, only then.
#[test]
fn soldevi_golem_wakes_with_an_opponents_creature() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[SOLDEVI_GOLEM])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .active_player(P1)
        .step(Step::PostcombatMain)
        .unknown_library(P0, 3)
        .build();
    let (golem, giant) = (on(&s, P0, &SOLDEVI_GOLEM), on(&s, P1, &HILL_GIANT));
    let s = next_upkeep(&s);
    let s = match s.pending {
        Some(_) => choose_targets(&s, P0, vec![Target::Object(giant)]),
        None => s,
    };
    let s = resolve_top(&s);
    let tapped = |s: &GameState| [golem, giant].map(|id| s.object(id).unwrap().tapped);
    assert_eq!(tapped(&option(&s, P0, 0)), [true, true]);
    assert_eq!(tapped(&option(&s, P0, 1)), [false, false]);
}

/// Staff of the Ages: landwalkers can be blocked, and keep landwalk.
#[test]
fn staff_of_the_ages_blocks_the_way() {
    for staff in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[PALE_BEARS])
            .battlefield(P1, &[HILL_GIANT, ISLAND])
            .step(Step::DeclareAttackers);
        let s = if staff {
            s.battlefield(P1, &[STAFF_OF_THE_AGES])
        } else {
            s
        }
        .build();
        let (bears, giant) = (on(&s, P0, &PALE_BEARS), on(&s, P1, &HILL_GIANT));
        let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
        assert_eq!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_ok(), staff);
    }
}

/// Vibrating Sphere: +2/+0 on your turn, -0/-2 on others'.
#[test]
fn vibrating_sphere_swings_with_the_turn() {
    for (active, is) in [(P0, (5, 3)), (P1, (3, 1))] {
        let s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &[VIBRATING_SPHERE, HILL_GIANT])
            .build();
        assert_eq!(size(&s, on(&s, P0, &HILL_GIANT)), is);
    }
}

/// Walking Wall: +3/-1 and an attack, once each turn.
#[test]
fn walking_wall_walks_once() {
    let s = Scenario::new()
        .battlefield(P0, &[WALKING_WALL])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let wall = on(&s, P0, &WALKING_WALL);
    assert!(try_declare_attack(&to_declare_attackers(&s), P0, &[wall], P1).is_err());
    let i = ability_index(&s, wall, "+3/-1");
    let three = Payment::from_pool().with_pool(vec![0, 1, 2]);
    let s = resolve_top(&activate(&s, P0, wall, i, vec![], three.clone()).unwrap());
    assert_eq!(size(&s, wall), (3, 5));
    assert!(activate(&s, P0, wall, i, vec![], three).is_err());
    assert!(try_declare_attack(&to_declare_attackers(&s), P0, &[wall], P1).is_ok());
}

/// Ice Cauldron: notes the mana spent on X, exiles a card you may cast from
/// exile, and gives that mana back for that card alone.
#[test]
fn ice_cauldron_saves_mana_for_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[ICE_CAULDRON, FOREST])
        .hand(P0, &[HILL_GIANT, RAGING_GOBLIN, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cauldron = on(&s, P0, &ICE_CAULDRON);
    let save = |s: &GameState, x| {
        let i = ability_index(s, cauldron, "You may exile");
        activate_x(s, P0, cauldron, i, vec![], Payment::from_pool(), x)
    };
    let s = resolve_top(&save(&s, 3).unwrap());
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let land = GameAction::ChooseObjects {
        player: P0,
        objects: vec![island],
    };
    assert!(apply(&s, land, &ApplyFlags::NONE).is_err());
    let declined = choose(&s, P0, vec![]);
    let charge = CounterKind::Named("charge".into());
    let charges = |s: &GameState| s.object(cauldron).unwrap().counters.get(&charge).copied();
    assert_eq!(charges(&declined), Some(1));
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &HILL_GIANT).unwrap()]);
    assert_eq!(charges(&s), Some(1));
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(save(&s, 0).is_err(), "it has a charge counter");
    let i = s.abilities_of(cauldron).len() - 1;
    let s = activate(&s, P0, cauldron, i, vec![], Payment::default()).unwrap();
    let pool = &s.player(P0).mana_pool;
    assert_eq!((pool.get(ManaType::Red), pool.get(ManaType::Green)), (2, 1));
    let red = Payment::from_pool().with_pool(vec![0]);
    assert!(try_cast(&s, P0, &RAGING_GOBLIN, vec![], red).is_err());
    let card = exiled(&s, &HILL_GIANT);
    let payment = Payment::tap(&[on(&s, P0, &FOREST)]);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], payment).unwrap());
    on(&s, P0, &HILL_GIANT);
}
