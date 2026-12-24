//! Portal (POR) and Starter 1999 (S99) cards, also those whose code is in a
//! later set's crate, and what every Portal set shares: "before attackers
//! are declared" abilities and "if you've been attacked this step" spells.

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

/// Casts a creature whose enters trigger targets `target`, and resolves
/// both, up to a "you may".
fn enters_at(s: &GameState, card: &OracleId, target: Target) -> GameState {
    let s = play(s, P0, card, vec![]);
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![target]),
        _ => s,
    };
    resolve_top(&s)
}

/// Every spell that says "cast this spell only during the declare attackers
/// step and only if you've been attacked this step", whether it targets an
/// attacker, a creature or nothing.
const IF_ATTACKED: &[(OracleId, bool)] = &[
    (ASSASSINS_BLADE, true),
    (CHAMPIONS_VICTORY, true),
    (COMMAND_OF_UNSUMMONING, true),
    (DEEP_WOOD, false),
    (DEFIANT_STAND, true),
    (EIGHTFOLD_MAZE, true),
    (HARSH_JUSTICE, false),
    (HEAVY_FOG, false),
    (JUST_FATE, true),
    (RALLY_THE_TROOPS, false),
    (REMOVE, true),
    (SCORCHING_WINDS, false),
    (TREETOP_DEFENSE, false),
    (WARRIORS_STAND, false),
];

/// Rule 601.3, and Eightfold Maze's rulings: the attacked player alone, in
/// that step alone, and only if a creature attacked them, not merely their
/// planeswalker.
#[test]
fn spells_for_whoever_was_attacked_this_step() {
    for (card, targeted) in IF_ATTACKED {
        let s = combat()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[JACE_BELEREN])
            .hand(P0, std::slice::from_ref(card))
            .hand(P1, std::slice::from_ref(card))
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let jace = bf(&s, P1, &JACE_BELEREN);
        let targets = || match targeted {
            true => vec![Target::Object(bears)],
            false => vec![],
        };
        let by = |s: &GameState, player| {
            try_cast(s, player, card, targets(), Payment::from_pool()).is_ok()
        };
        let attacked = attack(&s, P0, &[bears], P1);
        assert!(!by(&attacked, P0), "{card}: P0 wasn't attacked");
        let attacked = act(&attacked, GameAction::pass(P0));
        assert!(by(&attacked, P1), "{card}: P1 was attacked");
        let at_jace = act(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: bears,
                    target: AttackTarget::Planeswalker(jace),
                }],
            )
            .build(),
        );
        let at_jace = act(&at_jace, GameAction::pass(P0));
        assert!(!by(&at_jace, P1), "{card}: only the planeswalker was");
        // Attacked this turn, but the step is over.
        let blocks = act(&attacked, GameAction::pass(P1));
        let blocks = act(&blocks, GameAction::declare_blockers(P1, vec![]).build());
        let later = act(&blocks, GameAction::pass(P0));
        let later = plenty(Scenario::new(), P1).add_to(&later);
        assert!(!by(&later, P1), "{card}: the declare blockers step");
    }
}

/// Every ability with "activate only during your turn, before attackers are
/// declared".
const BEFORE_ATTACKERS: &[OracleId] = &[
    ALABORN_VETERAN,
    APPRENTICE_SORCERER,
    CAO_CAO_LORD_OF_WEI,
    CAPRICIOUS_SORCERER,
    COASTAL_WIZARD,
    CUNNING_ADVISOR,
    DIAOCHAN_ARTFUL_BEAUTY,
    FIRE_BOWMAN,
    GOBLIN_FIRESTARTER,
    HUA_TUO_HONORED_PHYSICIAN,
    KINGS_ASSASSIN,
    LADY_SUN,
    LOYAL_RETAINERS,
    LU_SU_WU_ADVISOR,
    PANG_TONG_YOUNG_PHOENIX,
    SHU_FARMER,
    STEAM_CATAPULT,
    STERN_MARSHAL,
    STONE_CATAPULT,
    TALAS_RESEARCHER,
    TEMPLE_ELDER,
    WU_LONGBOWMAN,
    XIAHOU_DUN_THE_ONE_EYED,
    XUN_YU_WEI_ADVISOR,
    ZHUGE_JIN_WU_STRATEGIST,
];

#[test]
fn abilities_before_attackers_are_declared_on_your_turn() {
    for card in BEFORE_ATTACKERS {
        // Something for each of them to target.
        let s = Scenario::new()
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .battlefield(P0, &[card.clone(), GRIZZLY_BEARS])
            .battlefield_tapped(P1, &[HILL_GIANT])
            .graveyard(P0, &[CAO_REN_WEI_COMMANDER])
            .build();
        let id = bf(&s, P0, card);
        let ability = s
            .abilities_of(id)
            .iter()
            .position(|a| matches!(a, Ability::Activated(_)))
            .unwrap();
        let can = |s: &GameState| queries::can_activate(s, P0, id, ability);
        assert!(can(&s), "{card}: the main phase");
        let beginning = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
        assert!(can(&beginning), "{card}: the beginning of combat");
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
        assert!(!can(&s), "{card}: attackers were declared");
        let after = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        assert!(!can(&after), "{card}: after combat");
        let theirs = advance_until(&after, |s| {
            s.turn.active_player == P1 && s.priority == Some(P0)
        });
        assert!(!can(&theirs), "{card}: the opponent's turn");
    }
}

/// Assassin's Blade: a nonblack attacker only.
#[test]
fn assassins_blade_kills_a_nonblack_attacker() {
    let s = combat()
        .battlefield(P0, &[GRIZZLY_BEARS, BLACK_KNIGHT, HILL_GIANT])
        .hand(P1, &[ASSASSINS_BLADE])
        .build();
    let (bears, knight) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &BLACK_KNIGHT));
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = act(&attack(&s, P0, &[bears, knight], P1), GameAction::pass(P0));
    let at = |id| {
        let to = vec![Target::Object(id)];
        try_cast(&s, P1, &ASSASSINS_BLADE, to, Payment::from_pool())
    };
    assert!(at(knight).is_err(), "black");
    assert!(at(giant).is_err(), "not attacking");
    assert!(resolve_top(&at(bears).unwrap()).object(bears).is_none());
}

/// Command of Unsummoning: one or two attackers.
#[test]
fn command_of_unsummoning_returns_one_or_two() {
    let s = combat()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P1, &[COMMAND_OF_UNSUMMONING])
        .build();
    let ids = [bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT)];
    let s = act(&attack(&s, P0, &ids, P1), GameAction::pass(P0));
    let at = |ids: &[ObjectId]| {
        let to = ids.iter().map(|id| Target::Object(*id)).collect();
        try_cast(&s, P1, &COMMAND_OF_UNSUMMONING, to, Payment::from_pool())
    };
    assert!(at(&[]).is_err());
    assert!(at(&[ids[0], ids[0]]).is_err(), "two different ones");
    assert_eq!(resolve_top(&at(&ids).unwrap()).player(P0).hand.len(), 2);
    assert_eq!(
        resolve_top(&at(&ids[..1]).unwrap()).player(P0).hand.len(),
        1
    );
}

/// Deep Wood and Heavy Fog: the attackers' damage to you, not to your
/// blockers, nor anything else's to you.
#[test]
fn deep_wood_prevents_the_attackers_damage_to_you() {
    for fog in [DEEP_WOOD, HEAVY_FOG] {
        let s = combat()
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P1, std::slice::from_ref(&fog))
            .hand(P0, &[LIGHTNING_BOLT])
            .build();
        let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
        let lions = bf(&s, P1, &SAVANNAH_LIONS);
        let s = act(&attack(&s, P0, &[bears, giant], P1), GameAction::pass(P0));
        let s = play(&s, P1, &fog, vec![]);
        let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
        assert_eq!(s.player(P1).life, 17, "the Bolt isn't an attacker");
        let s = block(&to_declare_blockers(&s), P1, lions, bears);
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        assert_eq!(s.player(P1).life, 17);
        assert!(s.object(lions).is_none(), "the blocker is still hit");
    }
}

/// Harsh Justice: each attacker's combat damage to you comes back at its
/// controller, from that creature.
#[test]
fn harsh_justice_turns_the_damage_back() {
    let s = combat()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, CRAW_WURM])
        .battlefield(P1, &[WALL_OF_STONE])
        .hand(P1, &[HARSH_JUSTICE])
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let (wurm, wall) = (bf(&s, P0, &CRAW_WURM), bf(&s, P1, &WALL_OF_STONE));
    let s = attack(&s, P0, &[bears, giant, wurm], P1);
    let s = play(&act(&s, GameAction::pass(P0)), P1, &HARSH_JUSTICE, vec![]);
    let s = block(&to_declare_blockers(&s), P1, wall, wurm);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 15);
    assert_eq!(s.player(P0).life, 15, "not for the blocked Wurm");
}

/// Defiant Stand, Rally the Troops, Treetop Defense, Warrior's Stand: a
/// tapped creature may block after all, a flyer can be blocked.
#[test]
fn a_defender_is_readied() {
    let s = combat()
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .hand(
            P1,
            &[
                DEFIANT_STAND,
                RALLY_THE_TROOPS,
                TREETOP_DEFENSE,
                WARRIORS_STAND,
            ],
        )
        .build();
    let (angel, bears) = (bf(&s, P0, &SERRA_ANGEL), bf(&s, P1, &GRIZZLY_BEARS));
    let s = act(&attack(&s, P0, &[angel], P1), GameAction::pass(P0));
    let stand = play(&s, P1, &DEFIANT_STAND, vec![Target::Object(bears)]);
    assert_eq!(pt(&stand, bears), (3, 5));
    assert!(!stand.object(bears).unwrap().tapped);
    let rallied = play(&s, P1, &RALLY_THE_TROOPS, vec![]);
    assert!(!rallied.object(bears).unwrap().tapped);
    let grounded = to_declare_blockers(&rallied);
    assert!(try_declare_blocks(&grounded, P1, &[(bears, angel)]).is_err());
    let reach = act(&rallied, GameAction::pass(P0));
    let reach = to_declare_blockers(&play(&reach, P1, &TREETOP_DEFENSE, vec![]));
    assert!(try_declare_blocks(&reach, P1, &[(bears, angel)]).is_ok());
    let strong = play(&s, P1, &WARRIORS_STAND, vec![]);
    assert_eq!(pt(&strong, bears), (4, 4));
}

/// Scorching Winds: every attacker, and no other creature.
#[test]
fn scorching_winds_burns_the_attackers() {
    let s = combat()
        .battlefield(P0, &[SAVANNAH_LIONS, WILLOW_DRYAD])
        .battlefield(P1, &[WILLOW_DRYAD])
        .hand(P1, &[SCORCHING_WINDS])
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = act(&attack(&s, P0, &[lions], P1), GameAction::pass(P0));
    let s = play(&s, P1, &SCORCHING_WINDS, vec![]);
    assert!(s.object(lions).is_none());
    for p in [P0, P1] {
        assert!(s.find_on_battlefield(p, &WILLOW_DRYAD).is_some());
    }
}

/// Alluring Scent, Taunting Challenge: every creature able to block it does.
#[test]
fn alluring_scent_draws_every_blocker() {
    for lure in [ALLURING_SCENT, TAUNTING_CHALLENGE] {
        let s = main_phase()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
            .battlefield_tapped(P1, &[GRAY_OGRE])
            .hand(P0, std::slice::from_ref(&lure))
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let (giant, lions) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &SAVANNAH_LIONS));
        let s = play(&s, P0, &lure, vec![Target::Object(bears)]);
        let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
        let s = to_declare_blockers(&s);
        assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
        assert!(try_declare_blocks(&s, P1, &[(giant, bears), (lions, bears)]).is_ok());
    }
}

/// Burning Cloak: +2/+0, then 2 damage to it.
#[test]
fn burning_cloak_strengthens_and_burns() {
    let s = main_phase()
        .battlefield(P0, &[GRIZZLY_BEARS, CRAW_WURM])
        .hand(P0, &[BURNING_CLOAK])
        .build();
    let (bears, wurm) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &CRAW_WURM));
    let on = |id| play(&s, P0, &BURNING_CLOAK, vec![Target::Object(id)]);
    assert!(on(bears).object(bears).is_none());
    let s = on(wurm);
    assert_eq!(pt(&s, wurm), (8, 4));
    assert_eq!(s.object(wurm).unwrap().damage, 2);
}

/// Cloud Dragon and Cloud Pirates block flyers only.
#[test]
fn clouds_block_only_flyers() {
    for card in [CLOUD_DRAGON, CLOUD_PIRATES] {
        let s = combat()
            .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
            .battlefield(P1, std::slice::from_ref(&card))
            .build();
        let (bears, angel) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &SERRA_ANGEL));
        let cloud = bf(&s, P1, &card);
        let s = to_declare_blockers(&attack(&s, P0, &[bears, angel], P1));
        assert!(try_declare_blocks(&s, P1, &[(cloud, bears)]).is_err());
        assert!(try_declare_blocks(&s, P1, &[(cloud, angel)]).is_ok());
    }
}

/// Craven Knight, Hulking Goblin and Jungle Lion can't block.
#[test]
fn cowards_cant_block() {
    for card in [CRAVEN_KNIGHT, HULKING_GOBLIN, JUNGLE_LION] {
        let s = combat()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[card.clone(), HILL_GIANT])
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
        assert!(try_declare_blocks(&s, P1, &[(bf(&s, P1, &card), bears)]).is_err());
        assert!(try_declare_blocks(&s, P1, &[(bf(&s, P1, &HILL_GIANT), bears)]).is_ok());
    }
}

/// Fleet-Footed Monk: power 2 or greater can't; Sacred Knight: black or red
/// can't, each alone.
#[test]
fn blockers_these_portal_creatures_evade() {
    for (attacker, cant, can) in [
        (
            FLEET_FOOTED_MONK,
            vec![GRIZZLY_BEARS, HILL_GIANT],
            WILLOW_DRYAD,
        ),
        (SACRED_KNIGHT, vec![BLACK_KNIGHT, HILL_GIANT], GRIZZLY_BEARS),
    ] {
        let s = combat()
            .battlefield(P0, std::slice::from_ref(&attacker))
            .battlefield(P1, &cant)
            .battlefield(P1, std::slice::from_ref(&can))
            .build();
        let id = bf(&s, P0, &attacker);
        let s = to_declare_blockers(&attack(&s, P0, &[id], P1));
        for card in &cant {
            assert!(try_declare_blocks(&s, P1, &[(bf(&s, P1, card), id)]).is_err());
        }
        assert!(try_declare_blocks(&s, P1, &[(bf(&s, P1, &can), id)]).is_ok());
    }
}

/// Dread Charge: your black creatures, one that arrives later too, against
/// all but black blockers.
#[test]
fn dread_charge_scares_all_but_black_creatures() {
    let s = main_phase()
        .battlefield(P0, &[MUCK_RATS, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SKELETAL_SNAKE])
        .hand(P0, &[DREAD_CHARGE])
        .build();
    let s = play(&s, P0, &DREAD_CHARGE, vec![]);
    let (rats, bears) = (bf(&s, P0, &MUCK_RATS), bf(&s, P0, &GRIZZLY_BEARS));
    let (giant, snake) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &SKELETAL_SNAKE));
    let s = attack(&to_declare_attackers(&s), P0, &[rats, bears], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giant, rats)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(snake, rats)]).is_ok());
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_ok());
}

/// Cruel Bargain: half of what's left, rounded up.
#[test]
fn cruel_bargain_costs_half_your_life() {
    let s = main_phase().life(P0, 19).hand(P0, &[CRUEL_BARGAIN]).build();
    let s = play(&s, P0, &CRUEL_BARGAIN, vec![]);
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (9, 4));
}

/// Cruel Fate: one of their top five into their graveyard, the other four
/// back in the order chosen, the sixth untouched.
#[test]
fn cruel_fate_picks_one_and_orders_the_rest() {
    let five = [ISLAND, FOREST, SWAMP, MOUNTAIN, PLAINS];
    let s = plenty(Scenario::new(), P0)
        .library(P1, &five)
        .library(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[CRUEL_FATE])
        .build();
    let s = play(&s, P0, &CRUEL_FATE, vec![Target::Player(P1)]);
    let swamp = find_in_library(&s, P1, &SWAMP).unwrap();
    let bears = find_in_library(&s, P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_graveyard(P1, &SWAMP).is_some());
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::OrderCards { cards, .. },
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending);
    };
    let order = [PLAINS, MOUNTAIN, FOREST, ISLAND].map(|c| find_in_library(&s, P1, &c).unwrap());
    assert_eq!(cards.len(), 4);
    let s = choose(&s, P0, order.to_vec());
    let mut wanted = order.to_vec();
    wanted.push(bears);
    let library = s.player(P1).library.to_vec();
    let mut back = library.clone();
    back[..4].reverse();
    assert!(library == wanted || back == wanted, "{library:?}");
}

/// Cruel Tutor and Imperial Seal: any card on top, and 2 life.
#[test]
fn tutors_put_any_card_on_top() {
    for tutor in [CRUEL_TUTOR, IMPERIAL_SEAL] {
        let s = plenty(Scenario::new(), P0)
            .library(P0, &[ISLAND, FOREST, GRIZZLY_BEARS, ISLAND])
            .hand(P0, std::slice::from_ref(&tutor))
            .build();
        let s = play(&s, P0, &tutor, vec![]);
        let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
        let none = GameAction::ChooseObjects {
            player: P0,
            objects: vec![],
        };
        assert!(apply(&s, none, &ApplyFlags::NONE).is_err(), "701.23d");
        let s = choose(&s, P0, vec![bears]);
        assert_eq!(*s.player(P0).library.first().unwrap(), bears);
        assert_eq!((s.player(P0).library.len(), s.player(P0).life), (4, 18));
    }
}

/// Personal Tutor and Sylvan Tutor: a sorcery, a creature; or nothing.
#[test]
fn tutors_for_a_kind_of_card() {
    for (tutor, found, not) in [
        (PERSONAL_TUTOR, STONE_RAIN, LIGHTNING_BOLT),
        (SYLVAN_TUTOR, GRIZZLY_BEARS, STONE_RAIN),
    ] {
        let s = plenty(Scenario::new(), P0)
            .library(P0, &[ISLAND, not.clone(), found.clone(), ISLAND])
            .hand(P0, std::slice::from_ref(&tutor))
            .build();
        let s = play(&s, P0, &tutor, vec![]);
        let pick = |card: &OracleId| {
            let objects = vec![find_in_library(&s, P0, card).unwrap()];
            let pick = GameAction::ChooseObjects {
                player: P0,
                objects,
            };
            apply(&s, pick, &ApplyFlags::NONE)
        };
        assert!(pick(&not).is_err());
        let done = pick(&found).unwrap();
        let top = *done.player(P0).library.first().unwrap();
        assert_eq!(done.object(top).unwrap().card.oracle_id, Some(found));
        assert!(choose(&s, P0, vec![]).pending.is_none(), "may fail to find");
    }
}

/// Spoils of Victory, Three Visits: a land with the type, basic or not,
/// untapped.
#[test]
fn lands_from_the_library() {
    for (card, finds, not) in [
        (SPOILS_OF_VICTORY, TAIGA, DARKSTEEL_CITADEL),
        (THREE_VISITS, TAIGA, MOUNTAIN),
    ] {
        let s = plenty(Scenario::new(), P0)
            .library(P0, &[not.clone(), finds.clone()])
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let s = play(&s, P0, &card, vec![]);
        let pick = |card: &OracleId| {
            let objects = vec![find_in_library(&s, P0, card).unwrap()];
            let pick = GameAction::ChooseObjects {
                player: P0,
                objects,
            };
            apply(&s, pick, &ApplyFlags::NONE)
        };
        assert!(pick(&not).is_err());
        let s = pick(&finds).unwrap();
        assert!(!s.object(bf(&s, P0, &finds)).unwrap().tapped);
    }
}

/// Hunting Cheetah: any damage to an opponent, a Forest card or not.
#[test]
fn hunting_cheetah_fetches_a_forest() {
    let s = combat()
        .battlefield(P0, &[HUNTING_CHEETAH])
        .library(P0, &[TAIGA])
        .build();
    let cheetah = bf(&s, P0, &HUNTING_CHEETAH);
    let s = attack(&s, P0, &[cheetah], P1);
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert!(option(&s, P0, 0).find_in_hand(P0, &TAIGA).is_none());
    let s = option(&s, P0, 1);
    let taiga = find_in_library(&s, P0, &TAIGA).unwrap();
    assert!(
        choose(&s, P0, vec![taiga])
            .find_in_hand(P0, &TAIGA)
            .is_some()
    );
}

/// Devastation: creatures and lands, nothing else.
#[test]
fn devastation_leaves_the_rest() {
    let s = main_phase()
        .battlefield(P0, &[ISLAND, GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST, JACE_BELEREN, PROPAGANDA, DARKSTEEL_CITADEL])
        .hand(P0, &[DEVASTATION])
        .build();
    let s = play(&s, P0, &DEVASTATION, vec![]);
    assert_eq!(s.permanents_controlled_by(P0).len(), 0);
    assert_eq!(s.permanents_controlled_by(P1).len(), 3);
}

/// Nature's Ruin and Virtue's Ruin destroy a color; Valorous Charge helps
/// white creatures, an opponent's too.
#[test]
fn portal_sweeps_by_color() {
    let s = main_phase()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT])
        .hand(P0, &[NATURES_RUIN, VIRTUES_RUIN, VALOROUS_CHARGE])
        .build();
    let left = |s: &GameState| {
        [P0, P1].map(|p| {
            [&GRIZZLY_BEARS, &SAVANNAH_LIONS, &HILL_GIANT]
                .map(|c| s.find_on_battlefield(p, c).is_some())
        })
    };
    let green = play(&s, P0, &NATURES_RUIN, vec![]);
    assert_eq!(left(&green), [[false, true, false], [false, true, true]]);
    let white = play(&s, P0, &VIRTUES_RUIN, vec![]);
    assert_eq!(left(&white), [[true, false, false], [true, false, true]]);
    let s = play(&s, P0, &VALOROUS_CHARGE, vec![]);
    assert_eq!(pt(&s, bf(&s, P1, &SAVANNAH_LIONS)), (4, 1));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
}

/// Dread Reaper, Foul Spirit: what they cost as they enter.
#[test]
fn flyers_with_a_drawback() {
    let s = main_phase()
        .battlefield(P0, &[ISLAND, SWAMP])
        .hand(P0, &[DREAD_REAPER, FOUL_SPIRIT])
        .build();
    let reaper = resolve_top(&play(&s, P0, &DREAD_REAPER, vec![]));
    assert_eq!(reaper.player(P0).life, 15);
    let spirit = resolve_top(&play(&s, P0, &FOUL_SPIRIT, vec![]));
    let island = bf(&s, P0, &ISLAND);
    let spirit = choose(&spirit, P0, vec![island]);
    assert!(spirit.object(island).is_none());
    assert!(spirit.find_on_battlefield(P0, &SWAMP).is_some());
}

/// "When this creature enters, you may ...", taken and declined: Ebon
/// Dragon, Brutal Nightstalker, Predatory Nightstalker, Serpent Assassin.
#[test]
fn enters_and_you_may_hurt_the_opponent() {
    let s = main_phase()
        .battlefield(P1, &[GRIZZLY_BEARS, BLACK_KNIGHT])
        .hand(P1, &[ISLAND, FOREST])
        .hand(
            P0,
            &[
                EBON_DRAGON,
                BRUTAL_NIGHTSTALKER,
                PREDATORY_NIGHTSTALKER,
                SERPENT_ASSASSIN,
            ],
        )
        .build();
    for card in [EBON_DRAGON, BRUTAL_NIGHTSTALKER] {
        let s = enters_at(&s, &card, Target::Player(P1));
        assert_eq!(option(&s, P0, 0).player(P1).hand.len(), 2);
        let s = option(&s, P0, 1);
        let island = s.find_in_hand(P1, &ISLAND).unwrap();
        assert_eq!(choose(&s, P1, vec![island]).player(P1).hand.len(), 1);
    }
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let edict = enters_at(&s, &PREDATORY_NIGHTSTALKER, Target::Player(P1));
    assert!(option(&edict, P0, 0).object(bears).is_some());
    let edict = choose(&option(&edict, P0, 1), P1, vec![bears]);
    assert!(edict.object(bears).is_none());
    // Not a black creature.
    let assassin = play(&s, P0, &SERPENT_ASSASSIN, vec![]);
    let knight = obj(&s, P1, &BLACK_KNIGHT);
    let at_knight = GameAction::ChooseTargets {
        player: P0,
        targets: vec![knight],
    };
    assert!(apply(&assassin, at_knight, &ApplyFlags::NONE).is_err());
    let assassin = enters_at(&s, &SERPENT_ASSASSIN, Target::Object(bears));
    assert!(option(&assassin, P0, 0).object(bears).is_some());
    assert!(option(&assassin, P0, 1).object(bears).is_none());
}

/// Dies triggers: Endless Cockroaches back to hand, Undying Beast on top of
/// the library, Fire Snake at a land, Noxious Toad at each opponent's hand.
#[test]
fn portal_creatures_that_do_something_as_they_die() {
    let killed = |card: &OracleId| {
        let s = main_phase()
            .battlefield(P0, std::slice::from_ref(card))
            .battlefield(P1, &[FOREST])
            .hand(P0, &[HAND_OF_DEATH, LIGHTNING_BOLT])
            .hand(P1, &[ISLAND])
            .build();
        let target = vec![obj(&s, P0, card)];
        play(&s, P0, &LIGHTNING_BOLT, target)
    };
    let s = resolve_top(&killed(&ENDLESS_COCKROACHES));
    assert!(s.find_in_hand(P0, &ENDLESS_COCKROACHES).is_some());
    let s = resolve_top(&killed(&UNDYING_BEAST));
    let top = *s.player(P0).library.first().unwrap();
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(UNDYING_BEAST));
    let s = killed(&FIRE_SNAKE);
    let forest = obj(&s, P1, &FOREST);
    let s = resolve_top(&choose_targets(&s, P0, vec![forest]));
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    let s = resolve_top(&killed(&NOXIOUS_TOAD));
    let s = match s.pending {
        Some(_) => choose(&s, P1, s.player(P1).hand.to_vec()),
        None => s,
    };
    assert_eq!(s.player(P1).hand.len(), 0);
}

/// False Peace and Empty City Ruse: no combat at all on that player's next
/// turn, whoever's it is, and combat again on the one after.
#[test]
fn false_peace_skips_the_next_turns_combat() {
    for (card, player) in [(FALSE_PEACE, P1), (FALSE_PEACE, P0), (EMPTY_CITY_RUSE, P1)] {
        let s = plenty(Scenario::new(), P0)
            .turn(2)
            .unknown_library(P0, 9)
            .unknown_library(P1, 9)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let s = play(&s, P0, &card, vec![Target::Player(player)]);
        // The turns with a declare attackers step.
        let turns = std::cell::RefCell::new(vec![]);
        advance_until(&s, |s| {
            if s.turn.step == Step::DeclareAttackers {
                let mut turns = turns.borrow_mut();
                if !turns.contains(&s.turn.number) {
                    turns.push(s.turn.number);
                }
            }
            s.turn.number == 7
        });
        let skipped = if player == P1 { 3 } else { 4 };
        let mut wanted = vec![2, 3, 4, 5, 6];
        wanted.retain(|t| *t != skipped);
        assert_eq!(*turns.borrow(), wanted, "{card} at {player}");
    }
}

/// Final Strike: the sacrificed creature's power, as it was, to a player or
/// planeswalker.
#[test]
fn final_strike_throws_a_creature() {
    let s = main_phase()
        .battlefield(P0, &[GOBLIN_BULLY, CRAW_WURM])
        .battlefield(P1, &[JACE_BELEREN])
        .hand(P0, &[FINAL_STRIKE, HOWLING_FURY])
        .build();
    let wurm = bf(&s, P0, &CRAW_WURM);
    let s = play(&s, P0, &HOWLING_FURY, vec![Target::Object(wurm)]);
    let at = |to, payment| try_cast(&s, P0, &FINAL_STRIKE, vec![to], payment);
    assert!(at(Target::Player(P1), Payment::from_pool()).is_err());
    assert!(at(Target::Player(P0), sacrificing(wurm)).is_err());
    let hit = resolve_top(&at(Target::Player(P1), sacrificing(wurm)).unwrap());
    assert_eq!(hit.player(P1).life, 10);
    let jace = obj(&s, P1, &JACE_BELEREN);
    assert!(at(jace, sacrificing(wurm)).is_ok());
}

/// Fire Dragon counts your Mountains, and must hit something.
#[test]
fn fire_dragon_breathes_your_mountains() {
    let s = main_phase()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, TAIGA])
        .battlefield(P1, &[MOUNTAIN, HILL_GIANT])
        .hand(P0, &[FIRE_DRAGON])
        .build();
    let giant = obj(&s, P1, &HILL_GIANT);
    let s = enters_at(&s, &FIRE_DRAGON, giant);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Forked Lightning: 4 damage divided among up to three creatures.
#[test]
fn forked_lightning_divides_four() {
    let s = main_phase()
        .battlefield(
            P1,
            &[HILL_GIANT, WILLOW_DRYAD, GRIZZLY_BEARS, SAVANNAH_LIONS],
        )
        .hand(P0, &[FORKED_LIGHTNING])
        .build();
    let [giant, dryad, bears, lions] =
        [HILL_GIANT, WILLOW_DRYAD, GRIZZLY_BEARS, SAVANNAH_LIONS].map(|c| obj(&s, P1, &c));
    let at = |to: Vec<Target>| try_cast(&s, P0, &FORKED_LIGHTNING, to, Payment::from_pool());
    assert!(
        at(vec![giant, dryad, bears, lions]).is_err(),
        "four of them"
    );
    assert!(at(vec![giant, dryad, bears]).is_err(), "only 3 damage");
    assert!(at(vec![giant; 4]).is_ok());
    let s = resolve_top(&at(vec![giant, dryad, bears, bears]).unwrap());
    assert_eq!(
        s.permanents_controlled_by(P1).len(),
        2,
        "Hill Giant, Savannah Lions"
    );
}

/// Fruition, Renewing Dawn, Festival of Trokin: life for what they count.
#[test]
fn life_for_lands_and_creatures() {
    let s = main_phase()
        .battlefield(P0, &[FOREST, TAIGA, MOUNTAIN, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[FOREST, TAIGA, MOUNTAIN, GRIZZLY_BEARS])
        .hand(P0, &[FRUITION, RENEWING_DAWN, FESTIVAL_OF_TROKIN])
        .build();
    let gains = |card: &OracleId, to| play(&s, P0, card, to).player(P0).life - 20;
    assert_eq!(gains(&FRUITION, vec![]), 4, "every Forest");
    assert_eq!(gains(&RENEWING_DAWN, vec![Target::Player(P1)]), 4);
    assert_eq!(gains(&FESTIVAL_OF_TROKIN, vec![]), 4);
}

/// Last Chance and Warrior's Oath: an extra turn, and the loss at its end
/// step, not this turn's.
#[test]
fn last_chance_is_the_last() {
    for card in [LAST_CHANCE, WARRIORS_OATH] {
        let s = main_phase().hand(P0, std::slice::from_ref(&card)).build();
        let s = play(&s, P0, &card, vec![]);
        let s = advance_until(&s, |s| s.turn.number == 3);
        assert!(!s.is_finished());
        assert_eq!(s.turn.active_player, P0);
        let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
        assert!(resolve_top(&s).is_finished());
    }
}

/// Capture of Jingzhou, Temporal Manipulation: one more turn, no strings.
#[test]
fn an_extra_turn() {
    for card in [CAPTURE_OF_JINGZHOU, TEMPORAL_MANIPULATION] {
        let s = main_phase().hand(P0, std::slice::from_ref(&card)).build();
        let s = play(&s, P0, &card, vec![]);
        let s = advance_until(&s, |s| s.turn.number == 3);
        assert_eq!(s.turn.active_player, P0);
        let s = advance_until(&s, |s| s.turn.number == 4);
        assert_eq!(s.turn.active_player, P1);
    }
}

/// "When this creature enters, sacrifice it unless you ...": what each asks
/// for, paid and declined.
#[test]
fn portal_creatures_that_must_be_paid_for() {
    for (card, pay_with) in [
        (MERCENARY_KNIGHT, GRIZZLY_BEARS),
        (THUNDERING_WURM, ISLAND),
        (PLANT_ELEMENTAL, FOREST),
    ] {
        let s = main_phase()
            .battlefield(P0, &[FOREST, SWAMP])
            .hand(P0, &[card.clone(), GRIZZLY_BEARS, ISLAND, STONE_RAIN])
            .build();
        let s = resolve_top(&play(&s, P0, &card, vec![]));
        assert!(s.pending.is_some(), "{card}");
        let declined = choose(&s, P0, vec![]);
        assert!(declined.find_on_battlefield(P0, &card).is_none(), "{card}");
        let what = s
            .find_in_hand(P0, &pay_with)
            .or(s.find_on_battlefield(P0, &pay_with))
            .unwrap();
        let wrong = GameAction::ChooseObjects {
            player: P0,
            objects: vec![s.find_in_hand(P0, &STONE_RAIN).unwrap()],
        };
        assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err(), "{card}");
        let paid = choose(&s, P0, vec![what]);
        assert!(paid.find_on_battlefield(P0, &card).is_some(), "{card}");
        assert!(paid.find_in_graveyard(P0, &pay_with).is_some(), "{card}");
        // With nothing to pay with.
        let s = main_phase().hand(P0, std::slice::from_ref(&card)).build();
        let s = resolve_top(&play(&s, P0, &card, vec![]));
        let s = if s.pending.is_some() {
            choose(&s, P0, vec![])
        } else {
            s
        };
        assert!(s.find_on_battlefield(P0, &card).is_none(), "{card}");
    }
}

/// Pillaging Horde: a random card, or itself.
#[test]
fn pillaging_horde_discards_at_random() {
    let s = main_phase()
        .hand(P0, &[PILLAGING_HORDE, ISLAND, FOREST])
        .build();
    let s = resolve_top(&play(&s, P0, &PILLAGING_HORDE, vec![]));
    // An option, or a payment to make.
    let answer = |yes: bool| match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        }) => pay(&s, P0, yes.then(Payment::default)),
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCost { .. },
            ..
        }) => option(&s, P0, usize::from(!yes)),
        _ => option(&s, P0, usize::from(yes)),
    };
    let paid = answer(true);
    assert_eq!(paid.player(P0).hand.len(), 1);
    assert!(paid.find_on_battlefield(P0, &PILLAGING_HORDE).is_some());
    let declined = answer(false);
    assert_eq!(declined.player(P0).hand.len(), 2);
    assert!(declined.find_on_battlefield(P0, &PILLAGING_HORDE).is_none());
}

/// Thing from the Deep: an Island each time it attacks.
#[test]
fn thing_from_the_deep_eats_islands() {
    let s = combat()
        .battlefield(P0, &[THING_FROM_THE_DEEP, ISLAND, FOREST])
        .build();
    let thing = bf(&s, P0, &THING_FROM_THE_DEEP);
    let s = resolve_top(&attack(&s, P0, &[thing], P1));
    assert!(choose(&s, P0, vec![]).object(thing).is_none());
    let s = choose(&s, P0, vec![bf(&s, P0, &ISLAND)]);
    assert!(s.object(thing).is_some());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_none());
}

/// Mystic Denial: creature and sorcery spells, not an instant.
#[test]
fn mystic_denial_counters_creatures_and_sorceries() {
    let s = main_phase()
        .battlefield(P1, &[FOREST])
        .hand(P0, &[GRIZZLY_BEARS, STONE_RAIN, LIGHTNING_BOLT])
        .hand(P1, &[MYSTIC_DENIAL])
        .build();
    let forest = obj(&s, P1, &FOREST);
    for (card, targets, ok) in [
        (GRIZZLY_BEARS, vec![], true),
        (STONE_RAIN, vec![forest], true),
        (LIGHTNING_BOLT, vec![Target::Player(P1)], false),
    ] {
        let s = cast(&s, P0, &card, targets, Payment::from_pool());
        let spell = Target::Object(spell_at(&s, 0));
        let s = act(&s, GameAction::pass(P0));
        let denial = try_cast(&s, P1, &MYSTIC_DENIAL, vec![spell], Payment::from_pool());
        assert_eq!(denial.is_ok(), ok, "{card}");
        if let Ok(s) = denial {
            assert!(resolve_top(&s).find_in_graveyard(P0, &card).is_some());
        }
    }
}

/// Nature's Cloak: forestwalk for your green creatures.
#[test]
fn natures_cloak_hides_green_creatures() {
    let s = main_phase()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[NATURES_CLOAK])
        .build();
    let s = play(&s, P0, &NATURES_CLOAK, vec![]);
    let walks = |p, c: &OracleId| s.has_keyword(bf(&s, p, c), Keyword::Forestwalk);
    assert!(walks(P0, &GRIZZLY_BEARS));
    assert!(!walks(P0, &SAVANNAH_LIONS));
    assert!(!walks(P1, &GRIZZLY_BEARS));
}

/// Omen: the top three in any order, perhaps shuffled away, and a card.
#[test]
fn omen_orders_and_draws() {
    let s = plenty(Scenario::new(), P0)
        .library(P0, &[ISLAND, FOREST, GRIZZLY_BEARS, SWAMP])
        .hand(P0, &[OMEN])
        .build();
    let s = play(&s, P0, &OMEN, vec![]);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::OrderCards { cards, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending);
    };
    assert_eq!(cards.len(), 3);
    let [i, f, b] = [ISLAND, FOREST, GRIZZLY_BEARS].map(|c| find_in_library(&s, P0, &c).unwrap());
    // The bears at one end of the order or the other: one of them is the top.
    let drawn = [vec![b, i, f], vec![f, i, b]].map(|order| {
        let kept = option(&choose(&s, P0, order), P0, 0);
        assert_eq!(kept.player(P0).hand.len(), 1);
        kept.find_in_hand(P0, &GRIZZLY_BEARS).is_some()
    });
    assert_ne!(drawn[0], drawn[1]);
    let shuffled = option(&choose(&s, P0, vec![b, i, f]), P0, 1);
    assert_eq!(shuffled.player(P0).hand.len(), 1);
}

/// Owl Familiar, Screeching Drake: draw, then discard.
#[test]
fn looters_as_they_enter() {
    for card in [OWL_FAMILIAR, SCREECHING_DRAKE] {
        let s = main_phase().hand(P0, &[card.clone(), ISLAND]).build();
        let s = resolve_top(&play(&s, P0, &card, vec![]));
        assert_eq!(s.player(P0).hand.len(), 2);
        let island = s.find_in_hand(P0, &ISLAND).unwrap();
        let s = choose(&s, P0, vec![island]);
        assert_eq!(s.player(P0).hand.len(), 1);
        assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    }
}

/// Champion Lancer: no damage from creatures, but from spells.
#[test]
fn champion_lancer_shrugs_off_creatures() {
    let s = combat()
        .battlefield(P0, &[CRAW_WURM])
        .battlefield(P1, &[CHAMPION_LANCER])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let (wurm, lancer) = (bf(&s, P0, &CRAW_WURM), bf(&s, P1, &CHAMPION_LANCER));
    let bolted = attack(&s, P0, &[], P1);
    let bolted = play(&bolted, P0, &LIGHTNING_BOLT, vec![Target::Object(lancer)]);
    assert!(bolted.object(lancer).is_none());
    let s = to_declare_blockers(&attack(&s, P0, &[wurm], P1));
    let s = block(&s, P1, lancer, wurm);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.object(lancer).unwrap().damage, 0);
    assert_eq!(s.object(wurm).unwrap().damage, 3);
}

/// Sea Drake: two lands of yours, or no ability at all.
#[test]
fn sea_drake_returns_two_lands() {
    let s = main_phase()
        .battlefield(P0, &[ISLAND, SWAMP, FOREST])
        .hand(P0, &[SEA_DRAKE])
        .build();
    let s = play(&s, P0, &SEA_DRAKE, vec![]);
    let (island, swamp) = (obj(&s, P0, &ISLAND), obj(&s, P0, &SWAMP));
    let one = GameAction::ChooseTargets {
        player: P0,
        targets: vec![island],
    };
    assert!(apply(&s, one, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![island, swamp]));
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = main_phase()
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[SEA_DRAKE])
        .build();
    let s = play(&s, P0, &SEA_DRAKE, vec![]);
    assert!(
        s.stack.is_empty() && s.pending.is_none(),
        "603.3d: {:?} {:?}",
        s.stack,
        s.pending
    );
}

/// Shrieking Specter, Charging Bandits: attack triggers.
#[test]
fn starter_attack_triggers() {
    let s = combat()
        .battlefield(P0, &[SHRIEKING_SPECTER, CHARGING_BANDITS])
        .hand(P1, &[ISLAND])
        .build();
    let (specter, bandits) = (
        bf(&s, P0, &SHRIEKING_SPECTER),
        bf(&s, P0, &CHARGING_BANDITS),
    );
    let s = attack(&s, P0, &[specter, bandits], P1);
    let s = resolve_stack(&s);
    let s = match s.pending {
        Some(_) => resolve_stack(&choose(&s, P1, s.player(P1).hand.to_vec())),
        None => s,
    };
    assert_eq!(s.player(P1).hand.len(), 0);
    assert_eq!(pt(&s, bandits), (5, 3));
}

/// Stream of Acid: a land, even a black creature's owner's, or a nonblack
/// creature.
#[test]
fn stream_of_acid_targets() {
    let s = main_phase()
        .battlefield(P1, &[SWAMP, GRIZZLY_BEARS, BLACK_KNIGHT, JACE_BELEREN])
        .hand(P0, &[STREAM_OF_ACID])
        .build();
    let ok = |card: &OracleId| {
        let to = vec![obj(&s, P1, card)];
        try_cast(&s, P0, &STREAM_OF_ACID, to, Payment::from_pool()).is_ok()
    };
    assert_eq!(
        [&SWAMP, &GRIZZLY_BEARS, &BLACK_KNIGHT, &JACE_BELEREN].map(ok),
        [true, true, false, false]
    );
}

/// Sylvan Yeti, Dakmor Sorceress, Nightstalker Engine, Sima Yi: their power
/// is counted wherever they are.
#[test]
fn powers_that_count() {
    let four = [
        SYLVAN_YETI,
        DAKMOR_SORCERESS,
        NIGHTSTALKER_ENGINE,
        SIMA_YI_WEI_FIELD_MARSHAL,
    ];
    let s = Scenario::new()
        .battlefield(P0, &four)
        .battlefield(P0, &[SWAMP, SWAMP, FOREST])
        .battlefield(P1, &[SWAMP])
        .hand(P0, &[ISLAND, FOREST, SWAMP])
        .hand(P1, &[SYLVAN_YETI])
        .graveyard(P0, &[GRIZZLY_BEARS, ISLAND])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let sizes = four.map(|c| pt(&s, bf(&s, P0, &c)));
    assert_eq!(sizes, [(3, 4), (2, 4), (1, 3), (2, 4)]);
    let yeti = s.find_in_hand(P1, &SYLVAN_YETI).unwrap();
    assert_eq!(s.power(yeti), Some(1), "itself in hand (604.3)");
}

/// Taunt: every creature of that player able to attack you does so, on
/// their next turn only.
#[test]
fn taunt_forces_the_next_attack() {
    let s = main_phase()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[TAUNT])
        .build();
    let ids = [bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT)];
    let s = play(&s, P0, &TAUNT, vec![Target::Player(P1)]);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    assert!(try_declare_attack(&s, P1, &ids[..1], P0).is_err());
    let s = attack(&s, P1, &ids, P0);
    let s = advance_until(&s, |s| {
        s.turn.number == 5 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P1, &[], P0).is_ok());
}

/// Temporary Truce and Truce: both players choose before either draws (rule
/// 101.4), then life for each card not drawn.
#[test]
fn truces_pay_for_the_cards_not_drawn() {
    for (truce, narset) in [
        (TEMPORARY_TRUCE, false),
        (TRUCE, false),
        (TEMPORARY_TRUCE, true),
        (TRUCE, true),
    ] {
        let mut s = main_phase().hand(P0, std::slice::from_ref(&truce));
        if narset {
            // "Each opponent can't draw more than one card each turn."
            s = s.battlefield(P0, &[NARSET_PARTER_OF_VEILS]);
        }
        let s = play(&s.build(), P0, &truce, vec![]);
        let chosen = option(&s, P0, 0);
        assert_eq!(chosen.player(P0).hand.len(), 0);
        // Rule 121.2b: a player who can't draw two can't choose to.
        let offered: &[usize] = if narset { &[1, 0] } else { &[2, 1, 0] };
        for (choice, &cards) in offered.iter().enumerate() {
            let s = option(&chosen, P1, choice);
            assert_eq!(s.player(P0).hand.len(), 2);
            assert_eq!(s.player(P0).life, 20);
            assert_eq!(s.player(P1).hand.len(), cards);
            assert_eq!(s.player(P1).life, 24 - 2 * cards as i32);
            assert!(s.pending.is_none());
        }
    }
}

/// Thunder Dragon: 3 damage to each creature without flying.
#[test]
fn thunder_dragon_clears_the_ground() {
    let s = main_phase()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .hand(P0, &[THUNDER_DRAGON])
        .build();
    let s = resolve_top(&play(&s, P0, &THUNDER_DRAGON, vec![]));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.object(bf(&s, P1, &SERRA_ANGEL)).unwrap().damage, 0);
}

/// Wicked Pact: exactly two nonblack creatures.
#[test]
fn wicked_pact_takes_two() {
    let s = main_phase()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, BLACK_KNIGHT])
        .hand(P0, &[WICKED_PACT])
        .build();
    let [bears, giant, knight] = [GRIZZLY_BEARS, HILL_GIANT, BLACK_KNIGHT].map(|c| obj(&s, P1, &c));
    let at = |to| try_cast(&s, P0, &WICKED_PACT, to, Payment::from_pool());
    assert!(at(vec![bears]).is_err());
    assert!(at(vec![bears, knight]).is_err());
    assert!(at(vec![bears, bears]).is_err());
    let s = resolve_top(&at(vec![bears, giant]).unwrap());
    assert_eq!(s.permanents_controlled_by(P1).len(), 1);
    assert_eq!(s.player(P0).life, 15);
}

/// Dakmor Plague, Famine, Fire Tempest hit each creature and each player.
#[test]
fn damage_to_each_creature_and_each_player() {
    for (card, n) in [(DAKMOR_PLAGUE, 3), (FAMINE, 3), (FIRE_TEMPEST, 6)] {
        let s = main_phase()
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &[WALL_OF_GRANITE])
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let s = play(&s, P0, &card, vec![]);
        assert_eq!([P0, P1].map(|p| s.player(p).life), [20 - n; 2]);
        assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
        let wall = bf(&s, P1, &WALL_OF_GRANITE);
        assert_eq!(s.object(wall).unwrap().damage, n);
    }
}

/// Steadfastness, Warrior's Charge, Desperate Charge, Chorus of Woe,
/// Virtuous Charge: your creatures there now, until end of turn.
#[test]
fn portal_team_pumps() {
    for (card, power, toughness) in [
        (STEADFASTNESS, 0, 3),
        (WARRIORS_CHARGE, 1, 1),
        (VIRTUOUS_CHARGE, 1, 1),
        (DESPERATE_CHARGE, 2, 0),
        (CHORUS_OF_WOE, 1, 0),
    ] {
        let s = main_phase()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[card.clone(), SAVANNAH_LIONS])
            .build();
        let s = play(&s, P0, &card, vec![]);
        let s = play(&s, P0, &SAVANNAH_LIONS, vec![]);
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        assert_eq!(pt(&s, bears), (2 + power, 2 + toughness), "{card}");
        assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
        assert_eq!(pt(&s, bf(&s, P0, &SAVANNAH_LIONS)), (2, 1), "{card}");
        let s = advance_until(&s, |s| s.turn.number == 3);
        assert_eq!(pt(&s, bears), (2, 2));
    }
}
