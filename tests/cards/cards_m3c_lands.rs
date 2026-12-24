//! Behaviour tests for the Modern Horizons 3 Commander (M3C) lands: each
//! test plays or activates the land and checks the result against its
//! oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn pool(s: &GameState, kind: ManaType) -> u32 {
    s.player(P0).mana_pool.get(kind)
}

/// Activates the mana ability at `index` for one mana of `kind`.
fn tap_for(
    s: &GameState,
    land: &OracleId,
    index: usize,
    kind: ManaType,
) -> Result<GameState, InvalidAction> {
    activate_for_mana(s, P0, bf(s, P0, land), index, Payment::from_pool(), kind)
}

// ----- Horizon of Progress --------------------------------------------------------

#[test]
fn horizon_of_progress_copies_your_lands_mana_for_a_life() {
    let s = Scenario::new()
        .battlefield(P0, &[HORIZON_OF_PROGRESS, MOUNTAIN, WASTES])
        .battlefield(P1, &[ISLAND])
        .build();
    for kind in [ManaType::Red, ManaType::Colorless] {
        let s = tap_for(&s, &HORIZON_OF_PROGRESS, 0, kind).unwrap();
        assert_eq!(pool(&s, kind), 1);
        assert_eq!(s.player(P0).life, 19);
    }
    assert!(tap_for(&s, &HORIZON_OF_PROGRESS, 0, ManaType::Blue).is_err());
}

#[test]
fn horizon_of_progress_puts_a_land_in_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[HORIZON_OF_PROGRESS])
        .hand(P0, &[FOREST, GRIZZLY_BEARS])
        .library(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let put = resolve_top(
        &use_ability(&s, P0, &HORIZON_OF_PROGRESS, "You may put a land", vec![]).unwrap(),
    );
    let forest = put.find_in_hand(P0, &FOREST).unwrap();
    let declined = choose(&put, P0, vec![]);
    assert!(declined.find_in_hand(P0, &FOREST).is_some());
    let put = choose(&put, P0, vec![forest]);
    assert!(put.object(bf(&put, P0, &FOREST)).unwrap().tapped);
    let drew =
        resolve_top(&use_ability(&s, P0, &HORIZON_OF_PROGRESS, "Draw a card", vec![]).unwrap());
    assert!(drew.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(drew.find_in_graveyard(P0, &HORIZON_OF_PROGRESS).is_some());
}

// ----- Lazotep Quarry -------------------------------------------------------------

#[test]
fn lazotep_quarry_sacrifices_a_creature_for_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[LAZOTEP_QUARRY, GRIZZLY_BEARS])
        .build();
    let quarry = bf(&s, P0, &LAZOTEP_QUARRY);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let c = activate(&s, P0, quarry, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(pool(&c, ManaType::Colorless), 1);
    let blue = activate_for_mana(&s, P0, quarry, 1, sacrificing(bears), ManaType::Blue).unwrap();
    assert_eq!(pool(&blue, ManaType::Blue), 1);
    assert!(blue.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn lazotep_quarry_raises_a_zombie_copy() {
    // Bears (mana value 2) and the Titan with an enters trigger (6).
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LAZOTEP_QUARRY, FOREST])
        .graveyard(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let quarry = bf(&s, P0, &LAZOTEP_QUARRY);
    let forest = bf(&s, P0, &FOREST);
    let angel = Target::Object(s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap());
    let i = ability_index(&s, quarry, "Exile target creature card");
    let raise = |s: &GameState, x: u32, paid: ObjectId| {
        activate_x(s, P0, quarry, i, vec![angel], sacrificing(paid), x)
    };
    assert!(raise(&s, 4, quarry).is_err(), "its mana value is 5");
    assert!(raise(&s, 5, forest).is_err(), "a Forest isn't a Desert");
    let s = resolve_top(&raise(&s, 5, quarry).unwrap());
    assert!(s.find_in_graveyard(P0, &LAZOTEP_QUARRY).is_some());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_none());
    assert_eq!(s.exile.len(), 1);
    let token = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.characteristics(*id).unwrap().name == "Serra Angel")
        .unwrap();
    let c = s.characteristics(token).unwrap();
    assert_eq!(pt(&s, token), (4, 4));
    assert!(c.has_subtype("Zombie") && !c.has_subtype("Angel"));
    assert_eq!(c.colors, vec![Color::Black]);
    assert!(s.has_keyword(token, Keyword::Flying));
}

/// It's activated only as a sorcery.
#[test]
fn lazotep_quarry_raises_only_at_sorcery_speed() {
    let s = plenty(Scenario::new().active_player(P1), P0)
        .battlefield(P0, &[LAZOTEP_QUARRY])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let quarry = bf(&s, P0, &LAZOTEP_QUARRY);
    let bears = Target::Object(s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap());
    let i = ability_index(&s, quarry, "Exile target creature card");
    assert!(activate_x(&s, P0, quarry, i, vec![bears], sacrificing(quarry), 2).is_err());
}

// ----- Planar Nexus ---------------------------------------------------------------

#[test]
fn planar_nexus_is_every_nonbasic_land_type() {
    let s = Scenario::new()
        .battlefield(P0, &[PLANAR_NEXUS, URZAS_TOWER])
        .hand(P0, &[PLANAR_NEXUS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let nexus = bf(&s, P0, &PLANAR_NEXUS);
    for id in [nexus, s.find_in_hand(P0, &PLANAR_NEXUS).unwrap()] {
        let c = s.characteristics(id).unwrap();
        for t in [
            "Cave",
            "Desert",
            "Gate",
            "Lair",
            "Locus",
            "Mine",
            "Power-Plant",
            "Sphere",
            "Tower",
            "Urza's",
        ] {
            assert!(c.has_subtype(t), "{t}");
        }
        for t in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
            assert!(!c.has_subtype(t), "{t}");
        }
    }
    // The ruling: with Planar Nexus, Urza's Tower adds {C}{C}{C}.
    let tower = bf(&s, P0, &URZAS_TOWER);
    let c = activate(&s, P0, tower, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(pool(&c, ManaType::Colorless), 3);
    let s = tap_for(&s, &PLANAR_NEXUS, 2, ManaType::Black).unwrap();
    assert_eq!(pool(&s, ManaType::Black), 1);
    assert_eq!(pool(&s, ManaType::Green), 0);
}

// ----- Talon Gates of Madara ------------------------------------------------------

#[test]
fn talon_gates_of_madara_phases_out_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[TALON_GATES_OF_MADARA])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = play_land(&s, P0, &TALON_GATES_OF_MADARA);
    let gone = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(gone.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(gone.find_in_graveyard(P1, &SERRA_ANGEL).is_none());
    let kept = resolve_stack(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(kept.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn talon_gates_of_madara_comes_in_from_the_hand_at_any_time() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .hand(P0, &[TALON_GATES_OF_MADARA])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = attack(&s, P1, &[angel], P0);
    let s = act(&s, GameAction::pass(P1));
    let gates = s.find_in_hand(P0, &TALON_GATES_OF_MADARA).unwrap();
    let i = ability_index(&s, gates, "from your hand onto the battlefield");
    let s = activate(&s, P0, gates, i, vec![], Payment::from_pool()).unwrap();
    assert!(
        s.find_in_hand(P0, &TALON_GATES_OF_MADARA).is_some(),
        "not a cost"
    );
    let s = resolve_top(&s);
    let there = bf(&s, P0, &TALON_GATES_OF_MADARA);
    assert!(!s.object(there).unwrap().tapped);
    // It entered, so its trigger can phase out the attacker.
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 20);
}

/// The ability works only from the hand.
#[test]
fn talon_gates_of_madara_makes_mana_on_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[TALON_GATES_OF_MADARA])
        .mana(P0, ManaType::Red, 4)
        .build();
    let gates = bf(&s, P0, &TALON_GATES_OF_MADARA);
    let i = ability_index(&s, gates, "from your hand onto the battlefield");
    assert!(activate(&s, P0, gates, i, vec![], Payment::from_pool()).is_err());
    let c = activate(&s, P0, gates, 1, vec![], Payment::from_pool()).unwrap();
    assert_eq!(pool(&c, ManaType::Colorless), 1);
    let w = tap_for(&s, &TALON_GATES_OF_MADARA, 2, ManaType::White).unwrap();
    assert_eq!((pool(&w, ManaType::White), pool(&w, ManaType::Red)), (1, 3));
}

// ----- Trenchpost -----------------------------------------------------------------

#[test]
fn trenchpost_mills_for_each_locus() {
    let s = Scenario::new()
        .battlefield(P0, &[TRENCHPOST, PLANAR_NEXUS, FOREST])
        .battlefield(P1, &[TRENCHPOST])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let c = activate(
        &s,
        P0,
        bf(&s, P0, &TRENCHPOST),
        0,
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(pool(&c, ManaType::Colorless), 4);
    let target = vec![Target::Player(P1)];
    let s = resolve_top(&use_ability(&s, P0, &TRENCHPOST, "Target player mills", target).unwrap());
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P1).library.len(), 3);
}

// ----- Sunken Palace --------------------------------------------------------------

/// P0's Sunken Palace, a Rod of Ruin, and `cards` cards in the graveyard.
fn palace(cards: usize) -> GameState {
    Scenario::new()
        .battlefield(P0, &[SUNKEN_PALACE, ROD_OF_RUIN])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[UNSUMMON, MERFOLK_OF_THE_PEARL_TRIDENT])
        .graveyard(P0, &vec![SHOCK; cards])
        .mana(P0, ManaType::Blue, 2)
        .build()
}

/// Activates the third ability, exiling every card in P0's graveyard.
fn exile_for_blue(s: &GameState) -> Result<GameState, InvalidAction> {
    let payment = Payment {
        additional: s
            .player(P0)
            .graveyard
            .iter()
            .map(|id| AdditionalCost::Exile(*id))
            .collect(),
        ..Payment::from_pool()
    };
    activate(s, P0, bf(s, P0, &SUNKEN_PALACE), 2, vec![], payment)
}

#[test]
fn sunken_palace_enters_tapped_and_adds_blue() {
    let s = Scenario::new().hand(P0, &[SUNKEN_PALACE]).build();
    let s = play_land(&s, P0, &SUNKEN_PALACE);
    let land = bf(&s, P0, &SUNKEN_PALACE);
    assert!(s.object(land).unwrap().tapped);
    assert!(s.characteristics(land).unwrap().has_subtype("Cave"));
    // Its plain mana copies nothing.
    let s = palace(0);
    let land = bf(&s, P0, &SUNKEN_PALACE);
    let s = activate(&s, P0, land, 1, vec![], Payment::default()).unwrap();
    assert_eq!(pool(&s, ManaType::Blue), 3);
    let giant = vec![Target::Object(bf(&s, P1, &HILL_GIANT))];
    let s = cast(&s, P0, &UNSUMMON, giant, Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// "{1}{U}, {T}, Exile seven cards from your graveyard: Add {U}": a mana
/// ability that takes seven cards.
#[test]
fn sunken_palace_exiles_seven_cards() {
    assert!(exile_for_blue(&palace(6)).is_err());
    let s = exile_for_blue(&palace(7)).unwrap();
    assert!(s.stack.is_empty() && s.player(P0).graveyard.is_empty());
    assert_eq!(s.exile.len(), 7);
    assert_eq!(pool(&s, ManaType::Blue), 1);
}

/// "When you spend this mana to cast a spell ..., copy that spell. You may
/// choose new targets for the copy." The copy resolves first.
#[test]
fn sunken_palace_copies_a_spell() {
    let s = exile_for_blue(&palace(7)).unwrap();
    let [giant, bears] = [HILL_GIANT, GRIZZLY_BEARS].map(|c| Target::Object(bf(&s, P1, &c)));
    let s = cast(&s, P0, &UNSUMMON, vec![giant], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let s = resolve_top(&choose_targets(&s, P0, vec![bears]));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

/// The ruling: a copied permanent spell becomes a token.
#[test]
fn sunken_palace_copies_a_creature_spell_into_a_token() {
    let s = exile_for_blue(&palace(7)).unwrap();
    let merfolk = &MERFOLK_OF_THE_PEARL_TRIDENT;
    let s = resolve_stack(&cast(&s, P0, merfolk, vec![], Payment::from_pool()));
    let made: Vec<bool> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Merfolk of the Pearl Trident")
        .map(|o| o.card.is_token)
        .collect();
    assert_eq!(made.len(), 2);
    assert!(made.contains(&true) && made.contains(&false));
}

/// "... or activate an ability, copy that ... ability."
#[test]
fn sunken_palace_copies_an_activated_ability() {
    let s = exile_for_blue(&palace(7)).unwrap();
    let s = Scenario::new().mana(P0, ManaType::Red, 2).add_to(&s);
    let rod = bf(&s, P0, &ROD_OF_RUIN);
    let i = ability_index(&s, rod, "damage");
    let at_them = vec![Target::Player(P1)];
    let s = activate(&s, P0, rod, i, at_them, Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let s = resolve_top(&choose_targets(&s, P0, vec![bears]));
    assert_eq!(s.object(bf(&s, P1, &GRIZZLY_BEARS)).unwrap().damage, 1);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(resolve_top(&s).player(P1).life, 19);
}

/// "Except it's a 4/4 black Zombie": not in addition, so a changeling's copy
/// is a Zombie alone (rule 707.9d: changeling isn't copied).
#[test]
fn lazotep_quarrys_copy_of_a_changeling_is_only_a_zombie() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LAZOTEP_QUARRY])
        .graveyard(P0, &[WOODLAND_CHANGELING])
        .build();
    let quarry = bf(&s, P0, &LAZOTEP_QUARRY);
    let card = Target::Object(s.find_in_graveyard(P0, &WOODLAND_CHANGELING).unwrap());
    let i = ability_index(&s, quarry, "Exile target creature card");
    let s = activate_x(&s, P0, quarry, i, vec![card], sacrificing(quarry), 2).unwrap();
    let s = resolve_top(&s);
    let c = s
        .characteristics(s.permanents_controlled_by(P0)[0])
        .unwrap();
    assert_eq!(c.name, "Woodland Changeling");
    assert!(c.has_subtype("Zombie") && !c.has_subtype("Goblin"));
}
