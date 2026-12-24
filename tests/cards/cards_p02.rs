//! Portal Second Age (P02) cards. What the Portal sets share is tested in
//! `cards_por`.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(s: &GameState, player: PlayerId, card: &OracleId) -> Target {
    Target::Object(bf(s, player, card))
}

/// P0's declare attackers step, P0 yet to declare, with mana for both.
fn combat() -> Scenario {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    plenty(plenty(s, P0), P1)
}

/// P0's main phase, with mana and libraries.
fn main_phase() -> Scenario {
    let s = Scenario::new()
        .turn(2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    plenty(plenty(s, P0), P1)
}

fn has(s: &GameState, player: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(player, card).is_some()
}

/// Abyssal Nightstalker: a card each time it isn't blocked, none when it is.
#[test]
fn abyssal_nightstalker_unblocked_makes_them_discard() {
    let s = combat()
        .battlefield(P0, &[ABYSSAL_NIGHTSTALKER])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[ISLAND, FOREST])
        .build();
    let stalker = bf(&s, P0, &ABYSSAL_NIGHTSTALKER);
    let s = to_declare_blockers(&attack(&s, P0, &[stalker], P1));
    let blocked = block(&s, P1, bf(&s, P1, &HILL_GIANT), stalker);
    assert!(blocked.stack.is_empty());
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    assert_eq!(choose(&s, P1, vec![forest]).player(P1).hand.len(), 1);
}

/// Alaborn Zealot destroys itself and what it blocks.
#[test]
fn alaborn_zealot_takes_the_attacker_along() {
    let s = combat()
        .battlefield(P0, &[CRAW_WURM, GRIZZLY_BEARS])
        .battlefield(P1, &[ALABORN_ZEALOT])
        .build();
    let (wurm, bears) = (bf(&s, P0, &CRAW_WURM), bf(&s, P0, &GRIZZLY_BEARS));
    let zealot = bf(&s, P1, &ALABORN_ZEALOT);
    let s = to_declare_blockers(&attack(&s, P0, &[wurm, bears], P1));
    let s = resolve_top(&block(&s, P1, zealot, wurm));
    assert!(s.object(wurm).is_none() && s.object(zealot).is_none());
    assert!(s.object(bears).is_some());
}

/// Alaborn Cavalier: may tap a creature as it attacks.
#[test]
fn alaborn_cavalier_may_tap_a_blocker() {
    let s = combat()
        .battlefield(P0, &[ALABORN_CAVALIER])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[bf(&s, P0, &ALABORN_CAVALIER)], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(option(&s, P0, 1).object(giant).unwrap().tapped);
    assert!(!option(&s, P0, 0).object(giant).unwrap().tapped);
}

/// Angel of Fury: into its owner's library, or not; and nothing if it left
/// the graveyard first (its ruling).
#[test]
fn angel_of_fury_may_be_shuffled_away() {
    let s = main_phase()
        .battlefield(P0, &[ANGEL_OF_FURY])
        .hand(P0, &[HAND_OF_DEATH])
        .build();
    let angel = obj(&s, P0, &ANGEL_OF_FURY);
    let s = resolve_top(&play(&s, P0, &HAND_OF_DEATH, vec![angel]));
    let kept = option(&s, P0, 0);
    assert!(kept.find_in_graveyard(P0, &ANGEL_OF_FURY).is_some());
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P0, &ANGEL_OF_FURY).is_none());
    assert!(find_in_library(&s, P0, &ANGEL_OF_FURY).is_some());
}

/// "Can't attack unless defending player controls an Island."
#[test]
fn ships_and_serpents_need_an_island() {
    for card in [
        ARMORED_GALLEON,
        DEEP_SEA_SERPENT,
        RED_CLIFFS_ARMADA,
        STEAM_FRIGATE,
        WU_WARSHIP,
        ZHOU_YU_CHIEF_COMMANDER,
    ] {
        let can = |theirs: &[OracleId]| {
            let s = combat()
                .battlefield(P0, &[card.clone(), ISLAND, GRIZZLY_BEARS])
                .battlefield(P1, theirs)
                .build();
            try_declare_attack(&s, P0, &[bf(&s, P0, &card)], P1).is_ok()
        };
        assert!(!can(&[FOREST]), "{card}");
        assert!(can(&[ISLAND]), "{card}");
    }
}

/// Bargain: the opponent draws, you gain 7.
#[test]
fn bargain_gives_a_card_for_life() {
    let s = main_phase().hand(P0, &[BARGAIN]).build();
    let me = vec![Target::Player(P0)];
    assert!(try_cast(&s, P0, &BARGAIN, me, Payment::from_pool()).is_err());
    let s = play(&s, P0, &BARGAIN, vec![Target::Player(P1)]);
    assert_eq!((s.player(P1).hand.len(), s.player(P0).life), (1, 27));
}

/// Bloodcurdling Scream: +X/+0.
#[test]
fn bloodcurdling_scream_gives_x() {
    let s = main_phase()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BLOODCURDLING_SCREAM])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let to = vec![Target::Object(bears)];
    let s = cast_x(&s, P0, &BLOODCURDLING_SCREAM, to, 5, Payment::from_pool());
    assert_eq!(pt(&resolve_top(&s), bears), (7, 2));
}

/// Coastal Wizard, Lady Sun: both creatures to their owners' hands; the
/// target alone if she's gone by then.
#[test]
fn coastal_wizard_returns_itself_and_another() {
    for card in [COASTAL_WIZARD, LADY_SUN] {
        let s = main_phase()
            .battlefield(P0, std::slice::from_ref(&card))
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[LIGHTNING_BOLT])
            .build();
        let own = vec![obj(&s, P0, &card)];
        assert!(use_ability(&s, P0, &card, "Return", own.clone()).is_err());
        let giant = vec![obj(&s, P1, &HILL_GIANT)];
        let s = use_ability(&s, P0, &card, "Return", giant).unwrap();
        let both = resolve_top(&s);
        assert!(both.find_in_hand(P0, &card).is_some());
        assert!(both.find_in_hand(P1, &HILL_GIANT).is_some());
        let shot = play(&s, P0, &LIGHTNING_BOLT, own);
        let s = resolve_top(&shot);
        assert!(s.find_in_graveyard(P0, &card).is_some());
        assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    }
}

/// Cunning Giant, unblocked: all of its damage to the player, or all of it
/// to one creature they control.
#[test]
fn cunning_giant_may_hit_a_creature_instead() {
    let s = combat()
        .battlefield(P0, &[CUNNING_GIANT])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let (giant, bears) = (obj(&s, P1, &HILL_GIANT), obj(&s, P1, &GRIZZLY_BEARS));
    let cunning = bf(&s, P0, &CUNNING_GIANT);
    let s = attack(&s, P0, &[cunning], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::AssignCombatDamage { .. }))
    });
    let assign = |to: &[(Target, u32)]| {
        let assignment = to
            .iter()
            .map(|(target, amount)| DamageAssignment {
                target: *target,
                amount: *amount,
            })
            .collect();
        let action = GameAction::AssignCombatDamage {
            player: P0,
            assignment,
        };
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(assign(&[(giant, 2), (bears, 2)]).is_err());
    assert_eq!(
        assign(&[(Target::Player(P1), 4)]).unwrap().player(P1).life,
        16
    );
    let s = assign(&[(giant, 4)]).unwrap();
    assert!(!has(&s, P1, &HILL_GIANT));
    assert_eq!(s.player(P1).life, 20);
}

/// Extinguish: sorcery spells only.
#[test]
fn extinguish_counters_a_sorcery() {
    let s = main_phase()
        .battlefield(P1, &[FOREST])
        .hand(P0, &[STONE_RAIN, GRIZZLY_BEARS])
        .hand(P1, &[EXTINGUISH])
        .build();
    let forest = obj(&s, P1, &FOREST);
    for (card, to, ok) in [
        (STONE_RAIN, vec![forest], true),
        (GRIZZLY_BEARS, vec![], false),
    ] {
        let s = cast(&s, P0, &card, to, Payment::from_pool());
        let spell = vec![Target::Object(spell_at(&s, 0))];
        let s = act(&s, GameAction::pass(P0));
        let countered = try_cast(&s, P1, &EXTINGUISH, spell, Payment::from_pool());
        assert_eq!(countered.is_ok(), ok);
        if let Ok(s) = countered {
            assert!(has(&resolve_stack(&s), P1, &FOREST));
        }
    }
}

/// Eye Spy: their top card into the graveyard, or left there.
#[test]
fn eye_spy_may_bin_the_top_card() {
    let s = plenty(Scenario::new(), P0)
        .library(P1, &[ISLAND, FOREST])
        .hand(P0, &[EYE_SPY])
        .build();
    let s = play(&s, P0, &EYE_SPY, vec![Target::Player(P1)]);
    let island = find_in_library(&s, P1, &ISLAND).unwrap();
    let left = choose(&s, P0, vec![]);
    assert_eq!(*left.player(P1).library.first().unwrap(), island);
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_graveyard(P1, &ISLAND).is_some());
    assert_eq!(s.player(P1).library.len(), 1);
}

/// Goblin General: each Goblin creature you control, itself too.
#[test]
fn goblin_general_leads_the_goblins() {
    let s = combat()
        .battlefield(P0, &[GOBLIN_GENERAL, GOBLIN_BULLY, GRIZZLY_BEARS])
        .battlefield(P1, &[GOBLIN_BULLY])
        .build();
    let general = bf(&s, P0, &GOBLIN_GENERAL);
    let s = resolve_top(&attack(&s, P0, &[general], P1));
    assert_eq!(pt(&s, general), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &GOBLIN_BULLY)), (3, 2));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &GOBLIN_BULLY)), (2, 1));
}

/// Goblin War Cry, Eunuchs' Intrigues: they keep one blocker, and can't add
/// another (611.2c). With no creature, nothing is chosen.
#[test]
fn goblin_war_cry_leaves_one_blocker() {
    for card in [GOBLIN_WAR_CRY, EUNUCHS_INTRIGUES] {
        let s = main_phase()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let (giant, lions) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &SAVANNAH_LIONS));
        let s = play(&s, P0, &card, vec![Target::Player(P1)]);
        let s = choose(&s, P1, vec![lions]);
        let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
        let s = Scenario::new().battlefield(P1, &[GRAY_OGRE]).add_to(&s);
        let ogre = bf(&s, P1, &GRAY_OGRE);
        let s = to_declare_blockers(&s);
        assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
        assert!(try_declare_blocks(&s, P1, &[(ogre, bears)]).is_err());
        assert!(try_declare_blocks(&s, P1, &[(lions, bears)]).is_ok());
        let s = main_phase().hand(P0, std::slice::from_ref(&card)).build();
        let s = play(&s, P0, &card, vec![Target::Player(P1)]);
        assert!(s.pending.is_none());
    }
}

/// "Can't be blocked by more than one creature."
#[test]
fn one_blocker_at_most() {
    for card in [NORWOOD_RIDERS, IRONHOOF_OX, HUANG_ZHONG_SHU_GENERAL] {
        let s = combat()
            .battlefield(P0, std::slice::from_ref(&card))
            .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
            .build();
        let id = bf(&s, P0, &card);
        let (giant, lions) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &SAVANNAH_LIONS));
        let s = to_declare_blockers(&attack(&s, P0, &[id], P1));
        assert!(try_declare_blocks(&s, P1, &[(giant, id), (lions, id)]).is_err());
        assert!(try_declare_blocks(&s, P1, &[(giant, id)]).is_ok());
    }
}

/// "Whenever this creature becomes blocked, it gets +N/+N", once however
/// many block (Slashing Tiger's ruling); "whenever this creature blocks".
#[test]
fn portal_creatures_grow_in_combat() {
    for (card, n) in [
        (NORWOOD_WARRIOR, 1),
        (TRAINED_CHEETAH, 1),
        (RAZORCLAW_BEAR, 2),
        (SLASHING_TIGER, 2),
    ] {
        let s = combat()
            .battlefield(P0, std::slice::from_ref(&card))
            .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
            .build();
        let id = bf(&s, P0, &card);
        let (power, toughness) = pt(&s, id);
        let (giant, lions) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &SAVANNAH_LIONS));
        let s = to_declare_blockers(&attack(&s, P0, &[id], P1));
        let s = try_declare_blocks(&s, P1, &[(giant, id), (lions, id)]).unwrap();
        assert_eq!(s.stack.len(), 1);
        assert_eq!(
            pt(&resolve_top(&s), id),
            (power + n, toughness + n),
            "{card}"
        );
    }
    for (card, power, toughness) in [
        (TOWN_SENTRY, 2, 4),
        (SHU_DEFENDER, 2, 4),
        (ROYAL_TROOPER, 4, 4),
        (ZHAO_ZILONG_TIGER_GENERAL, 4, 4),
    ] {
        let s = combat()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, std::slice::from_ref(&card))
            .build();
        let (bears, id) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &card));
        let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
        let s = resolve_top(&block(&s, P1, id, bears));
        assert_eq!(pt(&s, id), (power, toughness), "{card}");
    }
    for (card, power) in [(LURKING_NIGHTSTALKER, 3), (WEI_AMBUSH_FORCE, 3)] {
        let s = combat()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let id = bf(&s, P0, &card);
        let s = resolve_top(&attack(&s, P0, &[id], P1));
        assert_eq!(pt(&s, id), (power, 1), "{card}");
    }
}

/// Piracy: their lands' mana this turn, for spells alone; yours as always.
#[test]
fn piracy_taps_their_lands_for_spells() {
    let s = Scenario::new()
        .turn(2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 2)
        .battlefield(P0, &[PRODIGAL_SORCERER, MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN, FOREST])
        .hand(P0, &[PIRACY, LIGHTNING_BOLT])
        .build();
    let (theirs, forest) = (bf(&s, P1, &MOUNTAIN), bf(&s, P1, &FOREST));
    let tap = |s: &GameState, land| activate(s, P0, land, 0, vec![], Payment::default());
    assert!(tap(&s, theirs).is_err());
    let s = play(&s, P0, &PIRACY, vec![]);
    let tapped = tap(&s, theirs).unwrap();
    let bolt = vec![Target::Player(P1)];
    let hit = play(&tapped, P0, &LIGHTNING_BOLT, bolt);
    assert_eq!(hit.player(P1).life, 17);
    assert!(tap(&hit, forest).is_ok());
    // Next turn it's over.
    let s = advance_until(&s, |s| {
        s.turn.number == 4 && s.turn.step == Step::PrecombatMain
    });
    assert!(tap(&s, forest).is_err());
}

/// Prowling Nightstalker: black blockers only.
#[test]
fn prowling_nightstalker_fears_black_creatures() {
    let s = combat()
        .battlefield(P0, &[PROWLING_NIGHTSTALKER])
        .battlefield(P1, &[HILL_GIANT, BLACK_KNIGHT])
        .build();
    let id = bf(&s, P0, &PROWLING_NIGHTSTALKER);
    let s = to_declare_blockers(&attack(&s, P0, &[id], P1));
    let by = |c: &OracleId| try_declare_blocks(&s, P1, &[(bf(&s, P1, c), id)]).is_ok();
    assert_eq!([&HILL_GIANT, &BLACK_KNIGHT].map(by), [false, true]);
}

/// Rain of Daggers, Overwhelming Forces, Righteous Fury count what was
/// destroyed, not what was hit: an indestructible creature isn't.
#[test]
fn destroyed_this_way() {
    let s = main_phase()
        .battlefield_tapped(P0, &[SAVANNAH_LIONS])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS, DARKSTEEL_MYR])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[RAIN_OF_DAGGERS, OVERWHELMING_FORCES, RIGHTEOUS_FURY])
        .build();
    let cards = s.player(P0).hand.len();
    let rain = play(&s, P0, &RAIN_OF_DAGGERS, vec![Target::Player(P1)]);
    assert_eq!(rain.player(P0).life, 16);
    assert!(has(&rain, P0, &SAVANNAH_LIONS) && has(&rain, P1, &DARKSTEEL_MYR));
    let forces = play(&s, P0, &OVERWHELMING_FORCES, vec![Target::Player(P1)]);
    assert_eq!(forces.player(P0).hand.len(), cards - 1 + 2);
    let fury = play(&s, P0, &RIGHTEOUS_FURY, vec![]);
    assert_eq!(fury.player(P0).life, 24, "both tapped creatures");
    assert!(has(&fury, P1, &HILL_GIANT));
    assert!(!has(&fury, P0, &SAVANNAH_LIONS));
}

/// Renewing Touch: any number of your creature cards, none included.
#[test]
fn renewing_touch_shuffles_creatures_back() {
    let s = plenty(Scenario::new(), P0)
        .library(P0, &[ISLAND])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .hand(P0, &[RENEWING_TOUCH])
        .build();
    let [bears, giant, forest] = [GRIZZLY_BEARS, HILL_GIANT, FOREST]
        .map(|c| Target::Object(s.find_in_graveyard(P0, &c).unwrap()));
    let at = |to| try_cast(&s, P0, &RENEWING_TOUCH, to, Payment::from_pool());
    assert!(at(vec![forest]).is_err());
    let two = resolve_top(&at(vec![bears, giant]).unwrap());
    assert_eq!(two.player(P0).library.len(), 3);
    assert!(at(vec![]).is_ok());
}

/// Return of the Nightstalkers: all of yours at once, then your Swamps.
#[test]
fn return_of_the_nightstalkers_costs_the_swamps() {
    let s = main_phase()
        .graveyard(
            P0,
            &[PROWLING_NIGHTSTALKER, RAIDING_NIGHTSTALKER, HILL_GIANT],
        )
        .graveyard(P1, &[LURKING_NIGHTSTALKER])
        .battlefield(P0, &[SWAMP, FOREST])
        .battlefield(P1, &[SWAMP])
        .hand(P0, &[RETURN_OF_THE_NIGHTSTALKERS])
        .build();
    let s = play(&s, P0, &RETURN_OF_THE_NIGHTSTALKERS, vec![]);
    assert!(has(&s, P0, &PROWLING_NIGHTSTALKER) && has(&s, P0, &RAIDING_NIGHTSTALKER));
    assert!(!has(&s, P0, &HILL_GIANT) && !has(&s, P0, &LURKING_NIGHTSTALKER));
    assert!(!has(&s, P0, &SWAMP) && has(&s, P0, &FOREST) && has(&s, P1, &SWAMP));
}

/// Stern Marshal, Alaborn Veteran; Steam Catapult, King's Assassin and
/// Stone Catapult (not a black creature): a tapped creature.
#[test]
fn catapults_and_marshals() {
    for card in [STERN_MARSHAL, ALABORN_VETERAN] {
        let s = main_phase()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let own = obj(&s, P0, &card);
        let s = use_ability(&s, P0, &card, "Target creature", vec![own]).unwrap();
        assert_eq!(pt(&resolve_top(&s), bf(&s, P0, &card)), (4, 4));
    }
    for (card, black) in [
        (STEAM_CATAPULT, true),
        (KINGS_ASSASSIN, true),
        (STONE_CATAPULT, false),
    ] {
        let s = main_phase()
            .battlefield(P0, std::slice::from_ref(&card))
            .battlefield(P1, &[HILL_GIANT])
            .battlefield_tapped(P1, &[GRIZZLY_BEARS, MUCK_RATS])
            .build();
        let at = |to: &OracleId| use_ability(&s, P0, &card, "Destroy", vec![obj(&s, P1, to)]);
        assert!(at(&HILL_GIANT).is_err(), "{card}: untapped");
        assert_eq!(at(&MUCK_RATS).is_ok(), black, "{card}");
        let s = resolve_top(&at(&GRIZZLY_BEARS).unwrap());
        assert!(!has(&s, P1, &GRIZZLY_BEARS));
    }
}

/// Wind Sail, Counterintelligence, Broken Dam: one or two creatures.
#[test]
fn one_or_two_target_creatures() {
    let s = main_phase()
        .battlefield(P0, &[GRIZZLY_BEARS, SHU_CAVALRY])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[WIND_SAIL, COUNTERINTELLIGENCE, BROKEN_DAM])
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let cavalry = bf(&s, P0, &SHU_CAVALRY);
    let at = |card: &OracleId, ids: &[ObjectId]| {
        let to = ids.iter().map(|id| Target::Object(*id)).collect();
        try_cast(&s, P0, card, to, Payment::from_pool()).map(|s| resolve_top(&s))
    };
    for card in [WIND_SAIL, COUNTERINTELLIGENCE, BROKEN_DAM] {
        assert!(at(&card, &[]).is_err());
        assert!(at(&card, &[bears, bears]).is_err());
        assert!(at(&card, &[bears]).is_ok());
    }
    let sail = at(&WIND_SAIL, &[bears, giant]).unwrap();
    assert!(
        [bears, giant]
            .iter()
            .all(|id| sail.has_keyword(*id, Keyword::Flying))
    );
    let away = at(&COUNTERINTELLIGENCE, &[bears, giant]).unwrap();
    assert!(away.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(away.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(at(&BROKEN_DAM, &[cavalry]).is_err(), "horsemanship");
    let dam = at(&BROKEN_DAM, &[bears, giant]).unwrap();
    assert!(
        [bears, giant]
            .iter()
            .all(|id| dam.object(*id).unwrap().tapped)
    );
}
