//! Behaviour tests for the red cards of Conspiracy (CNS): each test plays the card and
//! checks the result against its Oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The permanents `player` controls with this name, a token's without its
/// "Token" (rule 111.4).
fn all_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|&id| {
            let its = s.characteristics(id).unwrap().name.clone();
            its.strip_suffix(" Token").unwrap_or(&its) == name
        })
        .collect()
}

/// Grenzo's Rebuttal: you choose among the opponent's artifacts, creatures
/// and lands, then they choose among yours, the new Ogre included; all are
/// destroyed.
#[test]
fn grenzos_rebuttal_destroys_what_each_player_chooses() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GRENZOS_REBUTTAL])
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING, FOREST, MOUNTAIN])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS, IRON_MYR, PLAINS])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let forest = bf(&s, P0, &FOREST);
    let mut s = play(&s, P0, &GRENZOS_REBUTTAL, vec![]);
    let ogre = all_named(&s, P0, "Ogre")[0];
    assert_eq!(pt(&s, ogre), (4, 4));
    let pick = |s: &GameState, player, id| {
        apply(
            s,
            GameAction::ChooseObjects {
                player,
                objects: vec![id],
            },
            &ApplyFlags::NONE,
        )
    };
    // The one artifact and the one land are chosen without asking.
    assert!(pick(&s, P0, bears).is_err(), "not one of the opponent's");
    s = pick(&s, P0, giant).unwrap();
    assert!(s.object(giant).is_some(), "destroyed together");
    s = pick(&s, P1, ogre).unwrap();
    s = pick(&s, P1, forest).unwrap();
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(all_named(&s, P0, "Ogre").is_empty());
    for (player, gone) in [
        (P0, vec![SOL_RING, FOREST]),
        (P1, vec![HILL_GIANT, IRON_MYR, PLAINS]),
    ] {
        for card in gone {
            assert!(s.find_in_graveyard(player, &card).is_some(), "{card}");
        }
    }
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

/// Ruling: an artifact creature may be chosen as the artifact, the
/// creature, or both; a type a player lacks is skipped.
#[test]
fn grenzos_rebuttal_may_choose_one_permanent_twice() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GRENZOS_REBUTTAL])
        .battlefield(P1, &[IRON_MYR, HILL_GIANT])
        .build();
    let myr = bf(&s, P1, &IRON_MYR);
    let s = play(&s, P0, &GRENZOS_REBUTTAL, vec![]);
    let s = choose(&s, P0, vec![myr]);
    assert!(s.find_in_graveyard(P1, &IRON_MYR).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(all_named(&s, P0, "Ogre").is_empty(), "their only choice");
}

/// Ignition Team: a counter for each tapped land on the battlefield; a
/// target land becomes a 4/4 red Elemental creature, still a land.
#[test]
fn ignition_team_counts_tapped_lands_and_animates_one() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[IGNITION_TEAM])
        .battlefield_tapped(P0, &[MOUNTAIN, SOL_RING])
        .battlefield(P0, &[FOREST])
        .battlefield_tapped(P1, &[PLAINS, PLAINS])
        .build();
    let s = play(&s, P0, &IGNITION_TEAM, vec![]);
    let team = bf(&s, P0, &IGNITION_TEAM);
    assert_eq!(plus(&s, team), 3);
    let forest = bf(&s, P0, &FOREST);
    assert!(
        use_ability(&s, P0, &IGNITION_TEAM, "Target land", vec![obj(team)]).is_err(),
        "not a land"
    );
    let s = use_ability(&s, P0, &IGNITION_TEAM, "Target land", vec![obj(forest)]).unwrap();
    assert_eq!(plus(&s, team), 2);
    let s = resolve_top(&s);
    let land = s.characteristics(forest).unwrap();
    assert!(land.is_creature() && land.is_land());
    assert!(land.has_subtype("Elemental") && land.has_subtype("Forest"));
    assert_eq!(land.colors, vec![Color::Red]);
    assert_eq!(pt(&s, forest), (4, 4));
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep);
    assert!(!s.characteristics(forest).unwrap().is_creature());
}

/// Enraged Revolutionary and Grenzo's Cutthroat: dethrone, and the
/// Cutthroat strikes first.
#[test]
fn enraged_revolutionary_and_grenzos_cutthroat_dethrone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ENRAGED_REVOLUTIONARY, GRENZOS_CUTTHROAT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let revolutionary = bf(&s, P0, &ENRAGED_REVOLUTIONARY);
    let cutthroat = bf(&s, P0, &GRENZOS_CUTTHROAT);
    let s = attack(&s, P0, &[revolutionary, cutthroat], P1);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!((pt(&s, revolutionary), pt(&s, cutthroat)), ((3, 2), (2, 2)));
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, bf(&s, P1, &GRIZZLY_BEARS), cutthroat);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(bf(&s, P0, &GRENZOS_CUTTHROAT), cutthroat);
}

fn scourge_attacks(s: &GameState, scourge: ObjectId, others: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, &[&[scourge], others].concat(), P1)
}

/// Scourge of the Throne: attacking the player with the most life for the
/// first time each turn, it untaps the attackers and adds a combat; its
/// second attack this turn only dethrones.
#[test]
fn scourge_of_the_throne_attacks_twice() {
    let s = Scenario::new()
        .life(P1, 60)
        .battlefield(P0, &[SCOURGE_OF_THE_THRONE, HILL_GIANT])
        .build();
    let scourge = bf(&s, P0, &SCOURGE_OF_THE_THRONE);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = scourge_attacks(&s, scourge, &[giant]);
    assert_eq!(s.stack.len(), 2);
    assert!(s.object(giant).unwrap().tapped);
    let s = resolve_top(&resolve_top(&s));
    assert!(!s.object(giant).unwrap().tapped && !s.object(scourge).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let s = scourge_attacks(&s, scourge, &[]);
    assert_eq!(s.stack.len(), 1, "only dethrone");
    let s = resolve_top(&s);
    assert_eq!(plus(&s, scourge), 2);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 60 - 6 - 3 - 7);
    let s = advance_until(&s, |s| s.turn.step != Step::EndOfCombat);
    assert_eq!(s.turn.step, Step::PostcombatMain);
}

/// Scourge of the Throne: ruling: the player must have the most life both as
/// it attacks and as the ability resolves; dethrone checks only once.
#[test]
fn scourge_of_the_throne_checks_the_most_life_twice() {
    let s = Scenario::new()
        .life(P1, 18)
        .battlefield(P0, &[SCOURGE_OF_THE_THRONE])
        .build();
    let scourge = bf(&s, P0, &SCOURGE_OF_THE_THRONE);
    assert!(scourge_attacks(&s, scourge, &[]).stack.is_empty());

    let s = plenty(Scenario::new(), P1)
        .battlefield(P0, &[SCOURGE_OF_THE_THRONE])
        .battlefield(P1, &[TREASONOUS_OGRE])
        .build();
    let scourge = bf(&s, P0, &SCOURGE_OF_THE_THRONE);
    let ogre = bf(&s, P1, &TREASONOUS_OGRE);
    let s = act(&scourge_attacks(&s, scourge, &[]), GameAction::pass(P0));
    // Paying life for the Ogre's mana leaves P1 with less life than P0.
    let s = activate(
        &s,
        P1,
        ogre,
        mana_ability_of(&s, ogre),
        vec![],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(s.player(P1).life, 17);
    let mut s = act(&s, GameAction::pass(P1));
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(plus(&s, scourge), 1);
    assert!(s.object(scourge).unwrap().tapped, "no longer the most life");
}

fn mana_ability_of(s: &GameState, id: ObjectId) -> usize {
    s.characteristics(id)
        .unwrap()
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap()
}

/// Treasonous Ogre: 3 life for {R}, as often as its controller likes, tapped
/// or not.
#[test]
fn treasonous_ogre_pays_life_for_mana() {
    let s = Scenario::new().battlefield(P0, &[TREASONOUS_OGRE]).build();
    let ogre = bf(&s, P0, &TREASONOUS_OGRE);
    let index = mana_ability_of(&s, ogre);
    let mut s = s;
    for _ in 0..2 {
        s = activate(&s, P0, ogre, index, vec![], Payment::default()).unwrap();
    }
    assert_eq!(s.player(P0).life, 14);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    assert!(!s.object(ogre).unwrap().tapped);
}
