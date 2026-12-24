//! Portal Three Kingdoms (PTK) cards, also those whose code is in a later
//! set's crate. What the Portal sets share is tested in `cards_por`.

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

/// Rule 702.31b on printed cards: Barbarian General past a flyer, Taoist
/// Mystic and Zuo Ci the other way round.
#[test]
fn riders_block_riders() {
    let s = combat()
        .battlefield(P0, &[BARBARIAN_GENERAL, TAOIST_MYSTIC])
        .battlefield(P1, &[SHU_CAVALRY, SERRA_ANGEL, HILL_GIANT])
        .build();
    let (general, mystic) = (bf(&s, P0, &BARBARIAN_GENERAL), bf(&s, P0, &TAOIST_MYSTIC));
    let s = to_declare_blockers(&attack(&s, P0, &[general, mystic], P1));
    let by = |c: &OracleId, id| try_declare_blocks(&s, P1, &[(bf(&s, P1, c), id)]).is_ok();
    assert!(by(&SHU_CAVALRY, general));
    assert!(!by(&SERRA_ANGEL, general) && !by(&HILL_GIANT, general));
    assert!(!by(&SHU_CAVALRY, mystic));
    assert!(by(&HILL_GIANT, mystic));
}

/// Zuo Ci: hexproof, and no rider blocks him.
#[test]
fn zuo_ci_mocks_the_riders() {
    let s = combat()
        .battlefield(P0, &[ZUO_CI_THE_MOCKING_SAGE])
        .battlefield(P1, &[SHU_CAVALRY])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let zuo_ci = bf(&s, P0, &ZUO_CI_THE_MOCKING_SAGE);
    let s = attack(&s, P0, &[zuo_ci], P1);
    let s1 = act(&s, GameAction::pass(P0));
    let bolt = vec![Target::Object(zuo_ci)];
    assert!(try_cast(&s1, P1, &LIGHTNING_BOLT, bolt, Payment::from_pool()).is_err());
    let s = to_declare_blockers(&s);
    let cavalry = bf(&s, P1, &SHU_CAVALRY);
    assert!(try_declare_blocks(&s, P1, &[(cavalry, zuo_ci)]).is_err());
}

/// Sun Quan gives horsemanship to all of yours, himself included.
#[test]
fn sun_quan_mounts_his_army() {
    let s = Scenario::new()
        .battlefield(P0, &[SUN_QUAN_LORD_OF_WU, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let rides = |p, c: &OracleId| s.has_keyword(bf(&s, p, c), Keyword::Horsemanship);
    assert!(rides(P0, &SUN_QUAN_LORD_OF_WU) && rides(P0, &GRIZZLY_BEARS));
    assert!(!rides(P1, &HILL_GIANT));
}

/// Riding Red Hare lasts the turn; Riding the Dilu Horse for good (611.2a).
#[test]
fn riding_a_horse() {
    for (card, now, later) in [
        (RIDING_RED_HARE, (5, 5), (2, 2)),
        (RIDING_THE_DILU_HORSE, (4, 4), (4, 4)),
    ] {
        let s = main_phase()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = play(&s, P0, &card, vec![Target::Object(bears)]);
        assert_eq!(pt(&s, bears), now);
        assert!(s.has_keyword(bears, Keyword::Horsemanship));
        let s = advance_until(&s, |s| s.turn.number == 3);
        assert_eq!(pt(&s, bears), later);
        assert_eq!(s.has_keyword(bears, Keyword::Horsemanship), later == now);
    }
}

/// Rolling Earthquake spares the riders, Borrowing the East Wind hits only
/// them; each player either way.
#[test]
fn x_damage_by_horsemanship() {
    for (card, giant, cavalry) in [
        (ROLLING_EARTHQUAKE, false, true),
        (BORROWING_THE_EAST_WIND, true, false),
    ] {
        let s = main_phase()
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &[SHU_CAVALRY])
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let s = resolve_top(&cast_x(&s, P0, &card, vec![], 3, Payment::from_pool()));
        assert_eq!([P0, P1].map(|p| s.player(p).life), [17, 17]);
        assert_eq!(has(&s, P0, &HILL_GIANT), giant, "{card}");
        assert_eq!(has(&s, P1, &SHU_CAVALRY), cavalry, "{card}");
    }
}

/// Trip Wire: a rider only.
#[test]
fn trip_wire_unhorses() {
    let s = main_phase()
        .battlefield(P1, &[SHU_CAVALRY, HILL_GIANT])
        .hand(P0, &[TRIP_WIRE])
        .build();
    let giant = vec![obj(&s, P1, &HILL_GIANT)];
    assert!(try_cast(&s, P0, &TRIP_WIRE, giant, Payment::from_pool()).is_err());
    let s = play(&s, P0, &TRIP_WIRE, vec![obj(&s, P1, &SHU_CAVALRY)]);
    assert!(!has(&s, P1, &SHU_CAVALRY));
}

/// Borrowing 100,000 Arrows: their tapped creatures.
#[test]
fn borrowing_arrows_from_the_tapped() {
    let s = main_phase()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .battlefield(P1, &[GRAY_OGRE])
        .hand(P0, &[BORROWING_100_000_ARROWS])
        .build();
    let s = play(&s, P0, &BORROWING_100_000_ARROWS, vec![Target::Player(P1)]);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Burning of Xinye and its rulings: your four lands, then the opponent's
/// four of their choice, no indestructible one, then 4 damage to each
/// creature.
#[test]
fn burning_of_xinye_burns_four_lands_each() {
    let s = main_phase()
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, FOREST, HILL_GIANT])
        .battlefield(P1, &[SWAMP, SWAMP, DARKSTEEL_CITADEL, CRAW_WURM])
        .hand(P0, &[BURNING_OF_XINYE])
        .build();
    let s = play(&s, P0, &BURNING_OF_XINYE, vec![Target::Player(P1)]);
    let islands: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.oracle_id == Some(ISLAND))
        .collect();
    let few = GameAction::ChooseObjects {
        player: P0,
        objects: islands[..3].to_vec(),
    };
    assert!(apply(&s, few, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, islands);
    // P1 has only the two Swamps to destroy.
    let s = match &s.pending {
        Some(_) => {
            let citadel = GameAction::ChooseObjects {
                player: P1,
                objects: vec![bf(&s, P1, &SWAMP), bf(&s, P1, &DARKSTEEL_CITADEL)],
            };
            assert!(apply(&s, citadel, &ApplyFlags::NONE).is_err());
            let swamps = s
                .permanents_controlled_by(P1)
                .into_iter()
                .filter(|id| s.object(*id).unwrap().card.oracle_id == Some(SWAMP))
                .collect();
            choose(&s, P1, swamps)
        }
        None => s,
    };
    assert!(has(&s, P0, &FOREST) && !has(&s, P0, &ISLAND));
    assert!(has(&s, P1, &DARKSTEEL_CITADEL) && !has(&s, P1, &SWAMP));
    assert!(!has(&s, P0, &HILL_GIANT) && !has(&s, P1, &CRAW_WURM));
}

/// Cao Cao, Cunning Advisor: discards on your terms; Cao Ren's price.
#[test]
fn wei_commanders() {
    for (card, n) in [(CAO_CAO_LORD_OF_WEI, 2), (CUNNING_ADVISOR, 1)] {
        let s = main_phase()
            .battlefield(P0, std::slice::from_ref(&card))
            .hand(P1, &[ISLAND, FOREST, SWAMP])
            .build();
        let s = use_ability(&s, P0, &card, "discards", vec![Target::Player(P1)]);
        let s = resolve_top(&s.unwrap());
        let s = choose(&s, P1, s.player(P1).hand[..n].to_vec());
        assert_eq!(s.player(P1).hand.len(), 3 - n);
    }
    let s = main_phase().hand(P0, &[CAO_REN_WEI_COMMANDER]).build();
    let s = resolve_top(&play(&s, P0, &CAO_REN_WEI_COMMANDER, vec![]));
    assert_eq!(s.player(P0).life, 17);
}

/// Control of the Court: four cards, then three at random.
#[test]
fn control_of_the_court_keeps_one() {
    let s = main_phase().hand(P0, &[CONTROL_OF_THE_COURT]).build();
    let s = play(&s, P0, &CONTROL_OF_THE_COURT, vec![]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 4);
}

/// Diaochan: your target, then one the opponent chooses, which may be the
/// same or Diaochan herself.
#[test]
fn diaochan_destroys_two() {
    let s = main_phase()
        .battlefield(P0, &[DIAOCHAN_ARTFUL_BEAUTY, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = obj(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, bf(&s, P0, &DIAOCHAN_ARTFUL_BEAUTY), "Destroy");
    let diaochan = bf(&s, P0, &DIAOCHAN_ARTFUL_BEAUTY);
    let s = activate(&s, P0, diaochan, i, vec![giant], Payment::default()).unwrap();
    let theirs = |id| resolve_top(&opponent_targets(&s, P1, id));
    let bears = theirs(bf(&s, P0, &GRIZZLY_BEARS));
    assert!(!has(&bears, P1, &HILL_GIANT) && !has(&bears, P0, &GRIZZLY_BEARS));
    assert!(has(&bears, P0, &DIAOCHAN_ARTFUL_BEAUTY));
    let herself = theirs(diaochan);
    assert!(!has(&herself, P0, &DIAOCHAN_ARTFUL_BEAUTY));
    let same = theirs(bf(&s, P1, &HILL_GIANT));
    assert!(has(&same, P0, &GRIZZLY_BEARS) && !has(&same, P1, &HILL_GIANT));
}

/// Dong Zhou: their own creature hits them for its power.
#[test]
fn dong_zhou_turns_a_creature_on_its_controller() {
    let s = main_phase()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[CRAW_WURM])
        .hand(P0, &[DONG_ZHOU_THE_TYRANT])
        .build();
    let (own, wurm) = (obj(&s, P0, &GRIZZLY_BEARS), obj(&s, P1, &CRAW_WURM));
    let s = play(&s, P0, &DONG_ZHOU_THE_TYRANT, vec![]);
    let at_own = GameAction::ChooseTargets {
        player: P0,
        targets: vec![own],
    };
    assert!(apply(&s, at_own, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![wurm]));
    assert_eq!([P0, P1].map(|p| s.player(p).life), [20, 14]);
}

/// Guan Yu, Zodiac Dragon: back from your own graveyard; nothing for one
/// you controlled but don't own.
#[test]
fn guan_yu_and_the_zodiac_dragon_return() {
    for card in [GUAN_YU_SAINTED_WARRIOR, ZODIAC_DRAGON] {
        let s = main_phase()
            .battlefield(P0, &[card.clone(), HILL_GIANT])
            .hand(P0, &[HAND_OF_DEATH, HARMLESS_OFFERING])
            .build();
        let id = bf(&s, P0, &card);
        let at = vec![Target::Object(id)];
        let died = resolve_top(&play(&s, P0, &HAND_OF_DEATH, at.clone()));
        assert!(option(&died, P0, 0).find_in_graveyard(P0, &card).is_some());
        let back = option(&died, P0, 1);
        assert!(back.find_in_graveyard(P0, &card).is_none());
        let found = match card == ZODIAC_DRAGON {
            true => back.find_in_hand(P0, &card),
            false => find_in_library(&back, P0, &card),
        };
        assert!(found.is_some(), "{card}");
        let theirs = give_away(&s, P0, id);
        let died = play(&theirs, P0, &HAND_OF_DEATH, at);
        assert!(died.stack.is_empty(), "{card}: not P1's graveyard");
    }
}

/// Guan Yu's 1,000-Li March: every tapped creature.
#[test]
fn the_1000_li_march_destroys_the_tapped() {
    let s = main_phase()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT, FOREST])
        .battlefield(P1, &[GRAY_OGRE])
        .hand(P0, &[GUAN_YUS_1_000_LI_MARCH])
        .build();
    let s = play(&s, P0, &GUAN_YUS_1_000_LI_MARCH, vec![]);
    assert!(!has(&s, P0, &GRIZZLY_BEARS) && !has(&s, P1, &HILL_GIANT));
    assert!(has(&s, P1, &FOREST) && has(&s, P1, &GRAY_OGRE));
}

/// Imperial Edict, Wei Assassins: the opponent chooses which of theirs is
/// destroyed; an indestructible one may be it.
#[test]
fn imperial_edict_leaves_them_the_choice() {
    for card in [IMPERIAL_EDICT, WEI_ASSASSINS] {
        let s = main_phase()
            .battlefield(P1, &[HILL_GIANT, DARKSTEEL_MYR])
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let to = match card == IMPERIAL_EDICT {
            true => vec![Target::Player(P1)],
            false => vec![],
        };
        let mut s = play(&s, P0, &card, to);
        if let Some(Decision::TriggerTargets { .. }) = s.pending {
            s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        }
        let s = resolve_stack(&s);
        let picked = |c: &OracleId| choose(&s, P1, vec![bf(&s, P1, c)]);
        assert!(!has(&picked(&HILL_GIANT), P1, &HILL_GIANT));
        let myr = picked(&DARKSTEEL_MYR);
        assert!(has(&myr, P1, &DARKSTEEL_MYR) && has(&myr, P1, &HILL_GIANT));
    }
}

/// Imperial Recruiter: power 2 or less.
#[test]
fn imperial_recruiter_finds_the_weak() {
    let s = plenty(Scenario::new(), P0)
        .library(P0, &[HILL_GIANT, WALL_OF_STONE, ISLAND])
        .hand(P0, &[IMPERIAL_RECRUITER])
        .build();
    let s = resolve_top(&play(&s, P0, &IMPERIAL_RECRUITER, vec![]));
    let giant = GameAction::ChooseObjects {
        player: P0,
        objects: vec![find_in_library(&s, P0, &HILL_GIANT).unwrap()],
    };
    assert!(apply(&s, giant, &ApplyFlags::NONE).is_err());
    let wall = find_in_library(&s, P0, &WALL_OF_STONE).unwrap();
    let s = choose(&s, P0, vec![wall]);
    assert!(s.find_in_hand(P0, &WALL_OF_STONE).is_some());
}

/// Kongming, Meng Huo: the others.
#[test]
fn kongming_and_meng_huo_lead() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                KONGMING_SLEEPING_DRAGON,
                MENG_HUO_BARBARIAN_KING,
                GRIZZLY_BEARS,
                HILL_GIANT,
            ],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let size = |p, c: &OracleId| pt(&s, bf(&s, p, c));
    assert_eq!(size(P0, &KONGMING_SLEEPING_DRAGON), (2, 2));
    assert_eq!(size(P0, &MENG_HUO_BARBARIAN_KING), (5, 5));
    assert_eq!(size(P0, &GRIZZLY_BEARS), (4, 4));
    assert_eq!(size(P0, &HILL_GIANT), (4, 4));
    assert_eq!(size(P1, &GRIZZLY_BEARS), (2, 2));
}

/// Kongming's Contraptions: only once attacked, at an attacker.
#[test]
fn kongmings_contraptions_shoot_attackers() {
    let s = combat()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[KONGMINGS_CONTRAPTIONS])
        .build();
    let (bears, lions) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &SAVANNAH_LIONS));
    let shoot = |s: &GameState, id| {
        let to = vec![Target::Object(id)];
        use_ability(s, P1, &KONGMINGS_CONTRAPTIONS, "damage", to)
    };
    let quiet = act(&attack(&s, P0, &[], P1), GameAction::pass(P0));
    assert!(shoot(&quiet, bears).is_err(), "not attacked");
    let s = act(&attack(&s, P0, &[bears], P1), GameAction::pass(P0));
    assert!(shoot(&s, lions).is_err(), "not attacking");
    let s = resolve_top(&shoot(&s, bears).unwrap());
    assert!(s.object(bears).is_none());
}

/// Liu Bei: +2/+2 with either sworn brother, not +4/+4 with both.
#[test]
fn liu_bei_and_his_brothers() {
    let size = |with: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[LIU_BEI_LORD_OF_SHU])
            .battlefield(P0, with)
            .battlefield(P1, theirs)
            .build();
        pt(&s, bf(&s, P0, &LIU_BEI_LORD_OF_SHU))
    };
    let (guan, zhang) = (GUAN_YU_SAINTED_WARRIOR, ZHANG_FEI_FIERCE_WARRIOR);
    assert_eq!(size(&[], std::slice::from_ref(&guan)), (2, 4));
    assert_eq!(size(std::slice::from_ref(&guan), &[]), (4, 6));
    assert_eq!(size(std::slice::from_ref(&zhang), &[]), (4, 6));
    assert_eq!(size(&[guan, zhang], &[]), (4, 6));
}

/// Loyal Retainers: a legendary creature card, never itself.
#[test]
fn loyal_retainers_bring_back_a_legend() {
    let s = main_phase()
        .battlefield(P0, &[LOYAL_RETAINERS])
        .graveyard(P0, &[CAO_REN_WEI_COMMANDER, GRIZZLY_BEARS])
        .build();
    let at = |c: &OracleId| {
        let to = vec![Target::Object(s.find_in_graveyard(P0, c).unwrap())];
        use_ability(&s, P0, &LOYAL_RETAINERS, "Return", to)
    };
    assert!(at(&GRIZZLY_BEARS).is_err());
    let s = at(&CAO_REN_WEI_COMMANDER).unwrap();
    assert!(s.find_in_graveyard(P0, &LOYAL_RETAINERS).is_some());
    assert!(has(&resolve_top(&s), P0, &CAO_REN_WEI_COMMANDER));
}

/// Xiahou Dun: a black card, not himself, who is still on the battlefield
/// as the target is chosen (his ruling).
#[test]
fn xiahou_dun_returns_a_black_card() {
    let s = main_phase()
        .battlefield(P0, &[XIAHOU_DUN_THE_ONE_EYED])
        .graveyard(P0, &[HAND_OF_DEATH, GRIZZLY_BEARS])
        .build();
    let at = |to| use_ability(&s, P0, &XIAHOU_DUN_THE_ONE_EYED, "Return", vec![to]);
    assert!(at(obj(&s, P0, &XIAHOU_DUN_THE_ONE_EYED)).is_err());
    let card = |c: &OracleId| Target::Object(s.find_in_graveyard(P0, c).unwrap());
    assert!(at(card(&GRIZZLY_BEARS)).is_err());
    let s = resolve_top(&at(card(&HAND_OF_DEATH)).unwrap());
    assert!(s.find_in_hand(P0, &HAND_OF_DEATH).is_some());
    assert!(!has(&s, P0, &XIAHOU_DUN_THE_ONE_EYED));
}

/// Hua Tuo: a creature card on top of the library.
#[test]
fn hua_tuo_heals_the_dead() {
    let s = main_phase()
        .battlefield(P0, &[HUA_TUO_HONORED_PHYSICIAN])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = Target::Object(s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap());
    let s = use_ability(&s, P0, &HUA_TUO_HONORED_PHYSICIAN, "Put", vec![bears]);
    let s = resolve_top(&s.unwrap());
    let top = *s.player(P0).library.first().unwrap();
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(GRIZZLY_BEARS));
}

/// Lu Xun draws, Wei Night Raiders take a card, for any damage to an
/// opponent.
#[test]
fn riders_that_connect() {
    let s = combat()
        .battlefield(P0, &[LU_XUN_SCHOLAR_GENERAL, WEI_NIGHT_RAIDERS])
        .hand(P1, &[ISLAND])
        .build();
    let hit = |card: &OracleId| {
        let s = attack(&s, P0, &[bf(&s, P0, card)], P1);
        resolve_top(&advance_until(&s, |s| !s.stack.is_empty()))
    };
    let lu_xun = hit(&LU_XUN_SCHOLAR_GENERAL);
    assert_eq!(option(&lu_xun, P0, 1).player(P0).hand.len(), 1);
    assert_eq!(option(&lu_xun, P0, 0).player(P0).hand.len(), 0);
    let s = hit(&WEI_NIGHT_RAIDERS);
    let s = match s.pending {
        Some(_) => choose(&s, P1, s.player(P1).hand.to_vec()),
        None => s,
    };
    assert_eq!(s.player(P1).hand.len(), 0);
}

/// Ma Chao and Yuan Shao's Infantry can't be blocked when they attack alone.
#[test]
fn ma_chao_charges_alone() {
    unblockable_alone(MA_CHAO_WESTERN_WARRIOR);
    unblockable_alone(YUAN_SHAOS_INFANTRY);
}

fn unblockable_alone(card: OracleId) {
    let s = combat()
        .battlefield(P0, &[card.clone(), GRIZZLY_BEARS])
        .battlefield(P1, &[SHU_CAVALRY])
        .build();
    let ma_chao = bf(&s, P0, &card);
    let cavalry = bf(&s, P1, &SHU_CAVALRY);
    let alone = resolve_top(&attack(&s, P0, &[ma_chao], P1));
    let alone = advance_until(&alone, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step == Step::EndOfCombat
    });
    assert!(
        alone.pending.is_none() || try_declare_blocks(&alone, P1, &[(cavalry, ma_chao)]).is_err()
    );
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[ma_chao, bears], P1);
    assert!(s.stack.is_empty());
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(cavalry, ma_chao)]).is_ok());
}

/// Marshaling the Troops, Harmony of Nature: 4 life for each creature
/// tapped, any number of the untapped ones.
#[test]
fn marshaling_the_troops_taps_for_life() {
    for card in [MARSHALING_THE_TROOPS, HARMONY_OF_NATURE] {
        let s = main_phase()
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield_tapped(P0, &[GRAY_OGRE])
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let ids = [GRIZZLY_BEARS, HILL_GIANT, GRAY_OGRE].map(|c| bf(&s, P0, &c));
        let s = play(&s, P0, &card, vec![]);
        let tapped = GameAction::ChooseObjects {
            player: P0,
            objects: vec![ids[2]],
        };
        assert!(apply(&s, tapped, &ApplyFlags::NONE).is_err());
        assert_eq!(choose(&s, P0, vec![]).player(P0).life, 20);
        let s = choose(&s, P0, ids[..2].to_vec());
        assert_eq!(s.player(P0).life, 28);
        assert!(ids.iter().all(|id| s.object(*id).unwrap().tapped));
    }
}

/// Misfortune's Gain: the life is the owner's, whoever controls it.
#[test]
fn misfortunes_gain_pays_the_owner() {
    let s = main_phase()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MISFORTUNES_GAIN, HARMLESS_OFFERING])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = give_away(&s, P0, bears);
    let s = play(&s, P0, &MISFORTUNES_GAIN, vec![Target::Object(bears)]);
    assert!(s.object(bears).is_none());
    assert_eq!([P0, P1].map(|p| s.player(p).life), [24, 20]);
}

/// Rockslide Ambush counts your Mountains.
#[test]
fn rockslide_ambush_counts_mountains() {
    let s = main_phase()
        .battlefield(P0, &[MOUNTAIN, TAIGA])
        .battlefield(P1, &[MOUNTAIN, HILL_GIANT])
        .hand(P0, &[ROCKSLIDE_AMBUSH])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &ROCKSLIDE_AMBUSH, vec![Target::Object(giant)]);
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

/// Stolen Grain, Burning Fields, Kiss of Death, Vampiric Touch: an opponent
/// or a planeswalker, not a creature or yourself.
#[test]
fn damage_to_an_opponent_or_planeswalker() {
    for (card, n, life) in [
        (STOLEN_GRAIN, 5, 5),
        (BURNING_FIELDS, 5, 0),
        (KISS_OF_DEATH, 4, 4),
        (VAMPIRIC_TOUCH, 2, 2),
    ] {
        let s = main_phase()
            .battlefield(P1, &[JACE_BELEREN, GRIZZLY_BEARS])
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let at = |to| try_cast(&s, P0, &card, vec![to], Payment::from_pool());
        assert!(at(Target::Player(P0)).is_err());
        assert!(at(obj(&s, P1, &GRIZZLY_BEARS)).is_err());
        let jace = resolve_top(&at(obj(&s, P1, &JACE_BELEREN)).unwrap());
        assert_eq!(jace.player(P0).life, 20 + life);
        let s = resolve_top(&at(Target::Player(P1)).unwrap());
        assert_eq!([P0, P1].map(|p| s.player(p).life), [20 + life, 20 - n]);
    }
}

/// Sun Ce: may return a creature; Forced Retreat: on top of its library.
#[test]
fn wu_sends_creatures_back() {
    let s = main_phase()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SUN_CE_YOUNG_CONQUERER, FORCED_RETREAT])
        .build();
    let giant = obj(&s, P1, &HILL_GIANT);
    let sun_ce = play(&s, P0, &SUN_CE_YOUNG_CONQUERER, vec![]);
    let sun_ce = resolve_top(&choose_targets(&sun_ce, P0, vec![giant]));
    assert!(has(&option(&sun_ce, P0, 0), P1, &HILL_GIANT));
    assert!(
        option(&sun_ce, P0, 1)
            .find_in_hand(P1, &HILL_GIANT)
            .is_some()
    );
    let s = play(&s, P0, &FORCED_RETREAT, vec![giant]);
    let top = *s.player(P1).library.first().unwrap();
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(HILL_GIANT));
}

/// Wu Admiral: an opponent's Island.
#[test]
fn wu_admiral_sails_their_waters() {
    let size = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[WU_ADMIRAL])
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .build();
        pt(&s, bf(&s, P0, &WU_ADMIRAL))
    };
    assert_eq!(size(&[ISLAND], &[]), (3, 3));
    assert_eq!(size(&[], &[ISLAND, ISLAND]), (4, 4));
}

/// Wu Spy: one of the top two into the graveyard, the other stays.
#[test]
fn wu_spy_bins_one_of_two() {
    let s = plenty(Scenario::new(), P0)
        .library(P1, &[ISLAND, FOREST, SWAMP])
        .hand(P0, &[WU_SPY])
        .build();
    let s = play(&s, P0, &WU_SPY, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let card = |c: &OracleId| find_in_library(&s, P1, c).unwrap();
    let none = GameAction::ChooseObjects {
        player: P0,
        objects: vec![],
    };
    assert!(apply(&s, none, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![card(&FOREST)]);
    assert_eq!(
        s.player(P1).library.to_vec(),
        vec![card(&ISLAND), card(&SWAMP)]
    );
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
}

/// The advisors' and archers' small abilities: Pang Tong, Xun Yu, Zhuge
/// Jin, Wu Longbowman, Shu Farmer, Lu Su.
#[test]
fn advisors_advise() {
    let s = main_phase()
        .battlefield(
            P0,
            &[
                PANG_TONG_YOUNG_PHOENIX,
                XUN_YU_WEI_ADVISOR,
                ZHUGE_JIN_WU_STRATEGIST,
                WU_LONGBOWMAN,
                SHU_FARMER,
                LU_SU_WU_ADVISOR,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let does = |card: &OracleId, text: &str, to: Vec<Target>| {
        use_ability(&s, P0, card, text, to).map(|s| resolve_top(&s))
    };
    let on = |id| vec![Target::Object(id)];
    let pang = does(&PANG_TONG_YOUNG_PHOENIX, "+0/+2", on(giant)).unwrap();
    assert_eq!(pt(&pang, giant), (3, 5));
    assert!(does(&XUN_YU_WEI_ADVISOR, "+2/+0", on(giant)).is_err());
    let xun = does(&XUN_YU_WEI_ADVISOR, "+2/+0", on(bears)).unwrap();
    assert_eq!(pt(&xun, bears), (4, 2));
    let bow = does(&WU_LONGBOWMAN, "damage", vec![Target::Player(P1)]).unwrap();
    assert_eq!(bow.player(P1).life, 19);
    assert_eq!(
        does(&SHU_FARMER, "gain", vec![]).unwrap().player(P0).life,
        21
    );
    assert_eq!(
        does(&LU_SU_WU_ADVISOR, "Draw", vec![])
            .unwrap()
            .player(P0)
            .hand
            .len(),
        1
    );
    let s = does(&ZHUGE_JIN_WU_STRATEGIST, "blocked", on(bears)).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step == Step::EndOfCombat
    });
    assert!(s.pending.is_none() || try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
}

/// Enters triggers of the armies: Corrupt Eunuchs must target, themselves
/// if there's nothing else; Council of Advisors; Ravaging Horde.
#[test]
fn armies_arrive() {
    let s = main_phase()
        .hand(P0, &[CORRUPT_EUNUCHS, COUNCIL_OF_ADVISORS, RAVAGING_HORDE])
        .battlefield(P0, &[FOREST])
        .build();
    let eunuchs = play(&s, P0, &CORRUPT_EUNUCHS, vec![]);
    let eunuchs = match eunuchs.pending {
        Some(_) => {
            let own = obj(&eunuchs, P0, &CORRUPT_EUNUCHS);
            choose_targets(&eunuchs, P0, vec![own])
        }
        None => eunuchs,
    };
    assert!(!has(&resolve_top(&eunuchs), P0, &CORRUPT_EUNUCHS));
    let council = resolve_top(&play(&s, P0, &COUNCIL_OF_ADVISORS, vec![]));
    assert_eq!(council.player(P0).hand.len(), 3);
    let horde = play(&s, P0, &RAVAGING_HORDE, vec![]);
    let horde = match horde.pending {
        Some(_) => choose_targets(&horde, P0, vec![obj(&s, P0, &FOREST)]),
        None => horde,
    };
    assert!(!has(&resolve_top(&horde), P0, &FOREST));
}

/// Yuan Shao: one blocker at most for each creature you control, himself
/// included.
#[test]
fn yuan_shao_spreads_the_blockers() {
    let s = combat()
        .battlefield(P0, &[YUAN_SHAO_THE_INDECISIVE, GRIZZLY_BEARS])
        .battlefield(P1, &[SHU_CAVALRY, WU_SCOUT])
        .build();
    let (cavalry, scout) = (bf(&s, P1, &SHU_CAVALRY), bf(&s, P1, &WU_SCOUT));
    let (yuan, bears) = (
        bf(&s, P0, &YUAN_SHAO_THE_INDECISIVE),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    let s = to_declare_blockers(&attack(&s, P0, &[yuan, bears], P1));
    for id in [yuan, bears] {
        assert!(try_declare_blocks(&s, P1, &[(cavalry, id), (scout, id)]).is_err());
    }
    assert!(try_declare_blocks(&s, P1, &[(cavalry, yuan), (scout, bears)]).is_ok());
}

/// Zhang He: each other creature you control; Zhang Liao: a card from
/// whoever he hits.
#[test]
fn the_generals_zhang() {
    let s = combat()
        .battlefield(P0, &[ZHANG_HE_WEI_GENERAL, ZHANG_LIAO_HERO_OF_HEFEI])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[ISLAND])
        .build();
    let (he, liao) = (
        bf(&s, P0, &ZHANG_HE_WEI_GENERAL),
        bf(&s, P0, &ZHANG_LIAO_HERO_OF_HEFEI),
    );
    let before = [he, liao].map(|id| pt(&s, id));
    let led = resolve_top(&attack(&s, P0, &[he], P1));
    assert_eq!(pt(&led, he), before[0]);
    assert_eq!(pt(&led, liao), (before[1].0 + 1, before[1].1));
    assert_eq!(pt(&led, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
    let s = attack(&s, P0, &[liao], P1);
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let s = match s.pending {
        Some(_) => choose(&s, P1, s.player(P1).hand.to_vec()),
        None => s,
    };
    assert_eq!(s.player(P1).hand.len(), 0);
}

/// The Yellow Scarves and the Young Wei Recruits can't block.
#[test]
fn yellow_scarves_cant_block() {
    for card in [
        YELLOW_SCARVES_CAVALRY,
        YELLOW_SCARVES_GENERAL,
        YELLOW_SCARVES_TROOPS,
        YOUNG_WEI_RECRUITS,
    ] {
        let s = combat()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[card.clone(), HILL_GIANT])
            .build();
        let (bears, id) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &card));
        let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
        assert!(try_declare_blocks(&s, P1, &[(id, bears)]).is_err());
    }
}
