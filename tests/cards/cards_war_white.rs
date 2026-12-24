//! War of the Spark (WAR): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Tomik, Distinguished Advokist -----------------------------------------------------

/// Tomik: the opponent can't target lands or land cards in graveyards, nor
/// play lands from graveyards; P0's own spells still can target them.
#[test]
fn tomik_protects_lands_and_graveyard_lands() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TOMIK_DISTINGUISHED_ADVOKIST, FOREST])
        .battlefield(P1, &[CRUCIBLE_OF_WORLDS])
        .graveyard(P1, &[ISLAND])
        .hand(P1, &[DEMOLISH])
        .mana(P1, ManaType::Red, 4)
        .build();
    let tomik = s
        .find_on_battlefield(P0, &TOMIK_DISTINGUISHED_ADVOKIST)
        .unwrap();
    assert!(s.has_keyword(tomik, Keyword::Flying));
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let demolish = s.find_in_hand(P1, &DEMOLISH).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P1, demolish)
                .targets(vec![Target::Object(forest)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "lands can't be targeted"
    );
    let island = s.find_in_graveyard(P1, &ISLAND).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P1, island).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "no lands from graveyards"
    );
}

// ----- Karn, the Great Creator -----------------------------------------------------------

/// Karn, the Great Creator: an opponent's artifact abilities can't be
/// activated; +1 animates a noncreature artifact; −2 brings an exiled
/// artifact back to hand.
#[test]
fn karn_the_great_creator_animates_and_wishes() {
    let s = Scenario::new()
        .battlefield(P0, &[KARN_THE_GREAT_CREATOR, MIND_STONE])
        .battlefield(P1, &[SOL_RING])
        .exile(P0, &[SOL_RING])
        .build();
    let karn = s.find_on_battlefield(P0, &KARN_THE_GREAT_CREATOR).unwrap();
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KARN_THE_GREAT_CREATOR])
        .battlefield(P1, &[SOL_RING])
        .build();
    let their_ring = theirs.find_on_battlefield(P1, &SOL_RING).unwrap();
    assert!(
        activate_for_mana(
            &theirs,
            P1,
            their_ring,
            0,
            Payment::default(),
            ManaType::Colorless
        )
        .is_err(),
        "Sol Ring can't be activated"
    );
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let ability = |prefix: &str| {
        queries::abilities(&s, karn, None)
            .iter()
            .find(|a| a.text.as_deref().is_some_and(|t| t.starts_with(prefix)))
            .unwrap()
            .index
    };
    let up = resolve_top(
        &activate(
            &s,
            P0,
            karn,
            ability("+1"),
            vec![Target::Object(stone)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(up.power(stone), Some(2));
    let s =
        resolve_top(&activate(&s, P0, karn, ability("−2"), vec![], Payment::from_pool()).unwrap());
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn loyalty_of(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

/// Resolves everything on the stack (stopping at a decision).
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The permanents `player` controls with this name.
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Activates the planeswalker ability whose text contains `fragment` and resolves it.
fn walker(s: &GameState, walker: ObjectId, fragment: &str, targets: Vec<Target>) -> GameState {
    let i = ability_index(s, walker, fragment);
    settle(&activate(s, P0, walker, i, targets, Payment::from_pool()).unwrap())
}

/// P0 casts Lightning Bolt (in hand, with {R}) at `target` and settles.
fn bolt(s: &GameState, target: Target) -> GameState {
    settle(&cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![target],
        Payment::from_pool(),
    ))
}

// ----- Battlefield Promotion -------------------------------------------------------------

/// Battlefield Promotion: a +1/+1 counter, first strike until end of turn, and 2 life.
#[test]
fn battlefield_promotion_counters_gives_first_strike_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[BATTLEFIELD_PROMOTION])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.has_keyword(bear, Keyword::FirstStrike));
    let s = settle(&cast(
        &s,
        P0,
        &BATTLEFIELD_PROMOTION,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, bear), 1);
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
    assert_eq!(s.player(P0).life, 22);
}

// ----- Bond of Discipline ----------------------------------------------------------------

/// Bond of Discipline: taps the opponents' creatures only; yours gain lifelink.
#[test]
fn bond_of_discipline_taps_opposing_creatures_and_gives_lifelink() {
    let s = Scenario::new()
        .hand(P0, &[BOND_OF_DISCIPLINE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &BOND_OF_DISCIPLINE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.object(angel).unwrap().tapped);
    assert!(!s.object(bear).unwrap().tapped);
    assert!(s.has_keyword(bear, Keyword::Lifelink));
    assert!(!s.has_keyword(angel, Keyword::Lifelink));
}

// ----- Bulwark Giant ---------------------------------------------------------------------

/// Bulwark Giant: gain 5 life when it enters.
#[test]
fn bulwark_giant_gains_five_life() {
    let s = Scenario::new()
        .hand(P0, &[BULWARK_GIANT])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = settle(&cast(&s, P0, &BULWARK_GIANT, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 25);
}

// ----- Charmed Stray ---------------------------------------------------------------------

/// Charmed Stray: a counter on each other creature you control named Charmed Stray, not on
/// other creatures, not on the new one, not on an opponent's.
#[test]
fn charmed_stray_counts_only_your_other_strays() {
    let s = Scenario::new()
        .hand(P0, &[CHARMED_STRAY])
        .battlefield(P0, &[CHARMED_STRAY, BEAR_CUB])
        .battlefield(P1, &[CHARMED_STRAY])
        .mana(P0, ManaType::White, 1)
        .build();
    let old = s.find_on_battlefield(P0, &CHARMED_STRAY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &CHARMED_STRAY).unwrap();
    let s = settle(&cast(&s, P0, &CHARMED_STRAY, vec![], Payment::from_pool()));
    let strays = named(&s, P0, "Charmed Stray");
    assert_eq!(strays.len(), 2);
    let new = strays.into_iter().find(|id| *id != old).unwrap();
    assert_eq!(counters(&s, old), 1);
    assert_eq!(counters(&s, new), 0);
    assert_eq!(counters(&s, bear), 0);
    assert_eq!(counters(&s, theirs), 0);
}

// ----- Enforcer Griffin ------------------------------------------------------------------

/// Enforcer Griffin: a 3/4 flier.
#[test]
fn enforcer_griffin_is_a_three_four_flier() {
    let s = Scenario::new().battlefield(P0, &[ENFORCER_GRIFFIN]).build();
    let griffin = s.find_on_battlefield(P0, &ENFORCER_GRIFFIN).unwrap();
    assert_eq!((s.power(griffin), s.toughness(griffin)), (Some(3), Some(4)));
    assert!(s.has_keyword(griffin, Keyword::Flying));
}

// ----- Finale of Glory -------------------------------------------------------------------

/// Finale of Glory: X Soldiers; with X 10 or more, also X Angels.
#[test]
fn finale_of_glory_makes_soldiers_and_with_ten_also_angels() {
    let s = Scenario::new()
        .hand(P0, &[FINALE_OF_GLORY])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = settle(&cast_x(
        &s,
        P0,
        &FINALE_OF_GLORY,
        vec![],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(named(&s, P0, "Soldier Token").len(), 3);
    assert_eq!(named(&s, P0, "Angel Token").len(), 0);

    let s = Scenario::new()
        .hand(P0, &[FINALE_OF_GLORY])
        .mana(P0, ManaType::White, 12)
        .build();
    let s = settle(&cast_x(
        &s,
        P0,
        &FINALE_OF_GLORY,
        vec![],
        10,
        Payment::from_pool(),
    ));
    assert_eq!(named(&s, P0, "Soldier Token").len(), 10);
    let angels = named(&s, P0, "Angel Token");
    assert_eq!(angels.len(), 10);
    assert!(s.has_keyword(angels[0], Keyword::Flying));
    assert_eq!(s.power(angels[0]), Some(4));
}

/// Finale of Glory with X 9 makes no Angels.
#[test]
fn finale_of_glory_with_nine_makes_no_angels() {
    let s = Scenario::new()
        .hand(P0, &[FINALE_OF_GLORY])
        .mana(P0, ManaType::White, 11)
        .build();
    let s = settle(&cast_x(
        &s,
        P0,
        &FINALE_OF_GLORY,
        vec![],
        9,
        Payment::from_pool(),
    ));
    assert_eq!(named(&s, P0, "Soldier Token").len(), 9);
    assert_eq!(named(&s, P0, "Angel Token").len(), 0);
}

// ----- Gideon Blackblade -----------------------------------------------------------------

/// Gideon Blackblade: a 4/4 indestructible creature on your turn only.
#[test]
fn gideon_blackblade_is_a_creature_only_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEON_BLACKBLADE])
        .build();
    let gideon = s.find_on_battlefield(P0, &GIDEON_BLACKBLADE).unwrap();
    assert!(s.is_creature(gideon));
    assert_eq!((s.power(gideon), s.toughness(gideon)), (Some(4), Some(4)));
    assert!(s.has_keyword(gideon, Keyword::Indestructible));

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GIDEON_BLACKBLADE])
        .build();
    let gideon = s.find_on_battlefield(P0, &GIDEON_BLACKBLADE).unwrap();
    assert!(!s.is_creature(gideon));
}

/// Gideon Blackblade: damage to him is prevented on your turn, not on the opponent's.
#[test]
fn gideon_blackblade_prevents_damage_to_him_on_your_turn_only() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[GIDEON_BLACKBLADE])
        .counters(P0, &GIDEON_BLACKBLADE, CounterKind::Loyalty, 0)
        .mana(P0, ManaType::Red, 1)
        .build();
    let gideon = s.find_on_battlefield(P0, &GIDEON_BLACKBLADE).unwrap();
    let before = loyalty_of(&s, gideon);
    let s = bolt(&s, Target::Object(gideon));
    assert_eq!(loyalty_of(&s, gideon), before);

    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[GIDEON_BLACKBLADE])
        .mana(P1, ManaType::Red, 1)
        .build();
    let gideon = s.find_on_battlefield(P0, &GIDEON_BLACKBLADE).unwrap();
    let before = loyalty_of(&s, gideon);
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(gideon)],
        Payment::from_pool(),
    ));
    assert_eq!(loyalty_of(&s, gideon), before - 3);
}

/// Gideon Blackblade +1: another target creature you control gains your choice of keyword.
#[test]
fn gideon_blackblade_plus_one_grants_the_chosen_keyword() {
    for (choice, keyword) in [
        (0, Keyword::Vigilance),
        (1, Keyword::Lifelink),
        (2, Keyword::Indestructible),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[GIDEON_BLACKBLADE, BEAR_CUB])
            .build();
        let gideon = s.find_on_battlefield(P0, &GIDEON_BLACKBLADE).unwrap();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let i = ability_index(&s, gideon, "+1:");
        let s = activate(
            &s,
            P0,
            gideon,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap();
        let s = resolve_top(&s);
        let s = option(&s, P0, choice);
        assert!(s.has_keyword(bear, keyword), "{keyword:?}");
    }
}

/// Gideon Blackblade +1: "other" creature, so he can't target himself.
#[test]
fn gideon_blackblade_plus_one_refuses_himself() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEON_BLACKBLADE])
        .build();
    let gideon = s.find_on_battlefield(P0, &GIDEON_BLACKBLADE).unwrap();
    let i = ability_index(&s, gideon, "+1:");
    assert!(
        activate(
            &s,
            P0,
            gideon,
            i,
            vec![Target::Object(gideon)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Gideon Blackblade −6: exile target nonland permanent.
#[test]
fn gideon_blackblade_minus_six_exiles_a_nonland_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEON_BLACKBLADE])
        .battlefield(P1, &[SERRA_ANGEL, PLAINS])
        .counters(P0, &GIDEON_BLACKBLADE, CounterKind::Loyalty, 3)
        .build();
    let gideon = s.find_on_battlefield(P0, &GIDEON_BLACKBLADE).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let i = ability_index(&s, gideon, "−6:");
    assert!(
        activate(
            &s,
            P0,
            gideon,
            i,
            vec![Target::Object(plains)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = walker(&s, gideon, "−6:", vec![Target::Object(angel)]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

// ----- Gideon's Sacrifice ----------------------------------------------------------------

/// Gideon's Sacrifice: damage to you is dealt to the chosen creature instead.
#[test]
fn gideons_sacrifice_redirects_damage_to_the_chosen_permanent() {
    let s = Scenario::new()
        .hand(P0, &[GIDEONS_SACRIFICE, LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mut s = settle(&cast(
        &s,
        P0,
        &GIDEONS_SACRIFICE,
        vec![],
        Payment::from_pool(),
    ));
    if s.pending.is_some() {
        s = choose(&s, P0, vec![bear]);
    }
    let s = bolt(&s, Target::Player(P0));
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

/// Gideon's Sacrifice: the opponent's creatures aren't a choice and damage to them isn't
/// redirected.
#[test]
fn gideons_sacrifice_leaves_damage_to_other_permanents_you_dont_control() {
    let s = Scenario::new()
        .hand(P0, &[GIDEONS_SACRIFICE, LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mut s = settle(&cast(
        &s,
        P0,
        &GIDEONS_SACRIFICE,
        vec![],
        Payment::from_pool(),
    ));
    if s.pending.is_some() {
        s = choose(&s, P0, vec![bear]);
    }
    let s = bolt(&s, Target::Object(angel));
    assert_eq!(s.object(angel).unwrap().damage, 3);
    assert_eq!(s.object(bear).unwrap().damage, 0);
}

// ----- Gideon's Triumph ------------------------------------------------------------------

/// The state after P1 attacked P0 with three creatures (a third stayed home) and P0 got priority;
/// P0 has Gideon's Triumph, {1}{W} from Plains and `extra` on the battlefield.
fn triumph_position(extra: &[OracleId]) -> GameState {
    let mut mine = vec![PLAINS, PLAINS];
    mine.extend_from_slice(extra);
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[GIDEONS_TRIUMPH])
        .battlefield(P0, &mine)
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, BEAR_CUB, SERRA_ANGEL])
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let bears: Vec<ObjectId> = named(&s, P1, "Bear Cub");
    let s = attack(&s, P1, &bears, P0);
    act(&s, GameAction::pass(P1))
}

fn cast_triumph(s: &GameState) -> GameState {
    let plains: Vec<ObjectId> = named(s, P0, "Plains");
    let s = cast(
        s,
        P0,
        &GIDEONS_TRIUMPH,
        vec![Target::Player(P1)],
        Payment::tap(&plains),
    );
    resolve_top(&s)
}

/// Gideon's Triumph: the opponent sacrifices a creature that attacked, of their choice; one that
/// stayed home isn't eligible.
#[test]
fn gideons_triumph_sacrifices_one_attacker() {
    let s = triumph_position(&[]);
    let s = cast_triumph(&s);
    assert!(s.pending.is_some());
    let bears = named(&s, P1, "Bear Cub");
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(try_choose(&s, angel).is_err());
    let s = choose(&s, P1, vec![bears[0]]);
    assert_eq!(named(&s, P1, "Bear Cub").len(), 2);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

fn try_choose(s: &GameState, object: ObjectId) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseObjects {
            player: P1,
            objects: vec![object],
        },
        &ApplyFlags::NONE,
    )
}

/// Gideon's Triumph with a Gideon planeswalker: two of those creatures.
#[test]
fn gideons_triumph_with_a_gideon_sacrifices_two() {
    let s = triumph_position(&[GIDEON_BLACKBLADE]);
    let s = cast_triumph(&s);
    let bears = named(&s, P1, "Bear Cub");
    let s = choose(&s, P1, vec![bears[0], bears[1]]);
    assert_eq!(named(&s, P1, "Bear Cub").len(), 1);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

// ----- God-Eternal Oketra ----------------------------------------------------------------

/// God-Eternal Oketra: a 4/4 Zombie Warrior with vigilance for each creature spell you cast, not
/// for a noncreature spell.
#[test]
fn god_eternal_oketra_makes_a_warrior_for_each_creature_spell() {
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB, LIGHTNING_BOLT])
        .battlefield(P0, &[GOD_ETERNAL_OKETRA])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = bolt(&s, Target::Player(P1));
    assert!(named(&s, P0, "Zombie Warrior Token").is_empty());
    let s = settle(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let warriors = named(&s, P0, "Zombie Warrior Token");
    assert_eq!(warriors.len(), 1);
    assert_eq!(
        (s.power(warriors[0]), s.toughness(warriors[0])),
        (Some(4), Some(4))
    );
    assert!(s.has_keyword(warriors[0], Keyword::Vigilance));
    assert!(s.has_keyword(
        s.find_on_battlefield(P0, &GOD_ETERNAL_OKETRA).unwrap(),
        Keyword::DoubleStrike
    ));
}

/// God-Eternal Oketra dying: you may put it third from the top of its owner's library.
#[test]
fn god_eternal_oketra_returns_to_the_library_third_from_the_top() {
    let s = Scenario::new()
        .hand(P0, &[DOOM_BLADE])
        .battlefield(P0, &[GOD_ETERNAL_OKETRA])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let oketra = s.find_on_battlefield(P0, &GOD_ETERNAL_OKETRA).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(oketra)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GOD_ETERNAL_OKETRA).is_some());
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P0, &GOD_ETERNAL_OKETRA).is_none());
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 5);
    assert_eq!(
        s.object(library[2]).unwrap().card.name,
        "God-Eternal Oketra"
    );
}

/// God-Eternal Oketra: the choice is a "may"; declining leaves it in the graveyard.
#[test]
fn god_eternal_oketra_may_stay_in_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[DOOM_BLADE])
        .battlefield(P0, &[GOD_ETERNAL_OKETRA])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let oketra = s.find_on_battlefield(P0, &GOD_ETERNAL_OKETRA).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(oketra)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    assert!(s.find_in_graveyard(P0, &GOD_ETERNAL_OKETRA).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
}

/// God-Eternal Oketra put into exile from the battlefield: the same ability.
#[test]
fn god_eternal_oketra_exiled_returns_to_the_library_too() {
    let s = Scenario::new()
        .hand(P0, &[SWORDS_TO_PLOWSHARES])
        .battlefield(P0, &[GOD_ETERNAL_OKETRA])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let oketra = s.find_on_battlefield(P0, &GOD_ETERNAL_OKETRA).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SWORDS_TO_PLOWSHARES,
        vec![Target::Object(oketra)],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_none() {
        resolve_top(&s)
    } else {
        s
    };
    let s = option(&s, P0, 1);
    let library = &s.player(P0).library;
    assert_eq!(
        s.object(library[2]).unwrap().card.name,
        "God-Eternal Oketra"
    );
}

// ----- Grateful Apparition ---------------------------------------------------------------

/// P0 attacks with `attacker` at `target` unblocked and runs to the first priority in the combat
/// damage step, with the triggers on the stack.
fn hit(s: &GameState, attacker: ObjectId, target: AttackTarget) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = act(
        &s,
        GameAction::declare_attackers(P0, vec![AttackDeclaration { attacker, target }]).build(),
    );
    advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    })
}

/// Grateful Apparition: proliferate when it deals combat damage to a player.
#[test]
fn grateful_apparition_proliferates_on_damaging_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[GRATEFUL_APPARITION, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let ghost = s.find_on_battlefield(P0, &GRATEFUL_APPARITION).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = hit(&s, ghost, AttackTarget::Player(P1));
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    assert_eq!(counters(&s, bear), 2);
}

/// Grateful Apparition: also when it deals combat damage to a planeswalker.
#[test]
fn grateful_apparition_proliferates_on_damaging_a_planeswalker() {
    let s = Scenario::new()
        .battlefield(P0, &[GRATEFUL_APPARITION, BEAR_CUB])
        .battlefield(P1, &[TEYO_THE_SHIELDMAGE])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let ghost = s.find_on_battlefield(P0, &GRATEFUL_APPARITION).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let teyo = s.find_on_battlefield(P1, &TEYO_THE_SHIELDMAGE).unwrap();
    let s = hit(&s, ghost, AttackTarget::Planeswalker(teyo));
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    assert_eq!(counters(&s, bear), 2);
}

/// Grateful Apparition: combat damage to a creature (blocked) doesn't proliferate.
#[test]
fn grateful_apparition_blocked_does_not_proliferate() {
    let s = Scenario::new()
        .battlefield(P0, &[GRATEFUL_APPARITION, BEAR_CUB])
        .battlefield(P1, &[ENFORCER_GRIFFIN])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let ghost = s.find_on_battlefield(P0, &GRATEFUL_APPARITION).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let griffin = s.find_on_battlefield(P1, &ENFORCER_GRIFFIN).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[ghost], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, griffin, ghost);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(counters(&s, bear), 1);
}

// ----- Ignite the Beacon -----------------------------------------------------------------

/// Ignite the Beacon: up to two planeswalker cards from the library to your hand.
#[test]
fn ignite_the_beacon_finds_up_to_two_planeswalkers() {
    let s = Scenario::new()
        .hand(P0, &[IGNITE_THE_BEACON])
        .library(
            P0,
            &[FOREST, GIDEON_BLACKBLADE, TEYO_THE_SHIELDMAGE, THE_WANDERER],
        )
        .mana(P0, ManaType::White, 5)
        .build();
    let gideon = find_in_library(&s, P0, &GIDEON_BLACKBLADE).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let teyo = find_in_library(&s, P0, &TEYO_THE_SHIELDMAGE).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &IGNITE_THE_BEACON,
        vec![],
        Payment::from_pool(),
    ));
    // Not a planeswalker, and not more than two.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![gideon, teyo]);
    assert!(s.find_in_hand(P0, &GIDEON_BLACKBLADE).is_some());
    assert!(s.find_in_hand(P0, &TEYO_THE_SHIELDMAGE).is_some());
    assert!(s.find_in_hand(P0, &THE_WANDERER).is_none());
}

// ----- Law-Rune Enforcer -----------------------------------------------------------------

/// Law-Rune Enforcer: taps a creature with mana value 2 or greater, not a cheaper one.
#[test]
fn law_rune_enforcer_taps_creatures_with_mana_value_two_or_more() {
    let s = Scenario::new()
        .battlefield(P0, &[LAW_RUNE_ENFORCER])
        .battlefield(P1, &[BEAR_CUB, CHARMED_STRAY])
        .mana(P0, ManaType::White, 1)
        .build();
    let enforcer = s.find_on_battlefield(P0, &LAW_RUNE_ENFORCER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let stray = s.find_on_battlefield(P1, &CHARMED_STRAY).unwrap();
    let i = ability_index(&s, enforcer, "Tap target creature");
    assert!(
        activate(
            &s,
            P0,
            enforcer,
            i,
            vec![Target::Object(stray)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            enforcer,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bear).unwrap().tapped);
}

// ----- Loxodon Sergeant ------------------------------------------------------------------

/// Loxodon Sergeant: other creatures you control gain vigilance until end of turn.
#[test]
fn loxodon_sergeant_gives_other_creatures_vigilance() {
    let s = Scenario::new()
        .hand(P0, &[LOXODON_SERGEANT])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LOXODON_SERGEANT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    let sergeant = s.find_on_battlefield(P0, &LOXODON_SERGEANT).unwrap();
    assert!(s.has_keyword(sergeant, Keyword::Vigilance));
}

/// Loxodon Sergeant doesn't give the opponent's creatures vigilance (a non-vigilant one).
#[test]
fn loxodon_sergeant_leaves_opposing_creatures_alone() {
    let s = Scenario::new()
        .hand(P0, &[LOXODON_SERGEANT])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LOXODON_SERGEANT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(!s.has_keyword(theirs, Keyword::Vigilance));
}

// ----- Martyr for the Cause --------------------------------------------------------------

/// Martyr for the Cause: proliferate when it dies.
#[test]
fn martyr_for_the_cause_proliferates_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[MARTYR_FOR_THE_CAUSE, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let martyr = s.find_on_battlefield(P0, &MARTYR_FOR_THE_CAUSE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = bolt(&s, Target::Object(martyr));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    assert_eq!(counters(&s, bear), 2);
}

// ----- Parhelion II ----------------------------------------------------------------------

/// Parhelion II: crewed, it attacks and brings two attacking 4/4 flying vigilance Angels.
#[test]
fn parhelion_ii_attacks_with_two_angels() {
    let s = Scenario::new()
        .battlefield(P0, &[PARHELION_II, SERRA_ANGEL])
        .build();
    let ship = s.find_on_battlefield(P0, &PARHELION_II).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, ship, "Crew");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ship,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![angel])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.is_creature(ship));
    assert_eq!((s.power(ship), s.toughness(ship)), (Some(5), Some(5)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[ship], P1));
    let angels = named(&s, P0, "Angel Token");
    // The crew member Serra Angel is also named "Serra Angel", not "Angel".
    assert_eq!(angels.len(), 2);
    for a in angels {
        assert!(s.object(a).unwrap().is_attacking());
        assert!(s.has_keyword(a, Keyword::Flying));
        assert_eq!(s.power(a), Some(4));
    }
}

// ----- Pouncing Lynx ---------------------------------------------------------------------

/// Pouncing Lynx: first strike during your turn only.
#[test]
fn pouncing_lynx_has_first_strike_only_on_your_turn() {
    let s = Scenario::new().battlefield(P0, &[POUNCING_LYNX]).build();
    let lynx = s.find_on_battlefield(P0, &POUNCING_LYNX).unwrap();
    assert!(s.has_keyword(lynx, Keyword::FirstStrike));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[POUNCING_LYNX])
        .build();
    let lynx = s.find_on_battlefield(P0, &POUNCING_LYNX).unwrap();
    assert!(!s.has_keyword(lynx, Keyword::FirstStrike));
}

// ----- Prison Realm ----------------------------------------------------------------------

/// Resolves the stack, answering a scry by keeping the cards where they are.
fn settle_scrying(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..10 {
        if s.pending.is_some() {
            s = keep_all(&s);
        } else if !s.stack.is_empty() {
            s = resolve_top(&s);
        } else {
            break;
        }
    }
    s
}

/// Prison Realm: exiles an opponent's creature or planeswalker until it leaves, and scries 1.
#[test]
fn prison_realm_exiles_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[PRISON_REALM, DISENCHANT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(&s, P0, &PRISON_REALM, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    // Both enter triggers want placing; the first needs its target.
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = settle_scrying(&s);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let realm = s.find_on_battlefield(P0, &PRISON_REALM).unwrap();
    let s = settle_scrying(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(realm)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Prison Realm can't exile your own creature.
#[test]
fn prison_realm_targets_only_opposing_permanents() {
    let s = Scenario::new()
        .hand(P0, &[PRISON_REALM])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &PRISON_REALM, vec![], Payment::from_pool()));
    let s = settle_scrying(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

// ----- Rally of Wings --------------------------------------------------------------------

/// Rally of Wings: untaps your creatures; those with flying get +2/+2.
#[test]
fn rally_of_wings_untaps_and_pumps_fliers() {
    let s = Scenario::new()
        .hand(P0, &[RALLY_OF_WINGS])
        .battlefield_tapped(P0, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield_tapped(P1, &[ENFORCER_GRIFFIN])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let griffin = s.find_on_battlefield(P1, &ENFORCER_GRIFFIN).unwrap();
    let s = settle(&cast(&s, P0, &RALLY_OF_WINGS, vec![], Payment::from_pool()));
    assert!(!s.object(bear).unwrap().tapped);
    assert!(!s.object(angel).unwrap().tapped);
    assert!(s.object(griffin).unwrap().tapped);
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.power(angel), Some(6));
    assert_eq!(s.power(griffin), Some(3));
}

// ----- Ravnica at War --------------------------------------------------------------------

/// Ravnica at War: exiles multicolored permanents of every player, nothing else.
#[test]
fn ravnica_at_war_exiles_only_multicolored_permanents() {
    let s = Scenario::new()
        .hand(P0, &[RAVNICA_AT_WAR])
        .battlefield(P0, &[BARD_THE_BOWMAN, BEAR_CUB])
        .battlefield(P1, &[BARD_THE_BOWMAN, SERRA_ANGEL])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = settle(&cast(&s, P0, &RAVNICA_AT_WAR, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &BARD_THE_BOWMAN).is_none());
    assert!(s.find_on_battlefield(P1, &BARD_THE_BOWMAN).is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

// ----- Rising Populace -------------------------------------------------------------------

/// Rising Populace: a counter when another creature or planeswalker you control dies, not for
/// an opponent's, and not for itself.
#[test]
fn rising_populace_grows_when_your_other_permanents_die() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[RISING_POPULACE, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let populace = s.find_on_battlefield(P0, &RISING_POPULACE).unwrap();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // An opponent's creature: nothing.
    let s = bolt(&s, Target::Object(theirs));
    assert_eq!(counters(&s, populace), 0);
    // Your creature.
    let s = bolt(&s, Target::Object(mine));
    assert_eq!(counters(&s, populace), 1);
}

/// Rising Populace: a planeswalker you control dying counts too.
#[test]
fn rising_populace_grows_when_your_planeswalker_dies() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[RISING_POPULACE, GIDEON_BLACKBLADE])
        .mana(P1, ManaType::Red, 2)
        .build();
    let populace = s.find_on_battlefield(P0, &RISING_POPULACE).unwrap();
    let gideon = s.find_on_battlefield(P0, &GIDEON_BLACKBLADE).unwrap();
    // Not a creature on the opponent's turn: the bolts remove loyalty (4, then 1).
    let bolt = |s: &GameState| {
        settle(&cast(
            s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(gideon)],
            Payment::from_pool(),
        ))
    };
    let s = bolt(&s);
    assert_eq!(loyalty_of(&s, gideon), 1);
    assert_eq!(counters(&s, populace), 0);
    let s = bolt(&s);
    assert!(s.find_on_battlefield(P0, &GIDEON_BLACKBLADE).is_none());
    assert_eq!(counters(&s, populace), 1);
}

/// Rising Populace itself dying doesn't count (it says "another").
#[test]
fn rising_populace_ignores_its_own_death() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[RISING_POPULACE, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let populace = s.find_on_battlefield(P0, &RISING_POPULACE).unwrap();
    let s = bolt(&s, Target::Object(populace));
    assert!(s.find_on_battlefield(P0, &RISING_POPULACE).is_none());
    assert_eq!(counters(&s, bear), 0);
}

// ----- Single Combat ---------------------------------------------------------------------

/// Single Combat: each player keeps one creature or planeswalker of their choice.
#[test]
fn single_combat_leaves_each_player_one() {
    let s = Scenario::new()
        .hand(P0, &[SINGLE_COMBAT, BEAR_CUB])
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB, TEYO_THE_SHIELDMAGE, PLAINS])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::White, 5)
        .build();
    let my_angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let their_bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(&s, P0, &SINGLE_COMBAT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![my_angel]);
    let s = choose(&s, P1, vec![their_bear]);
    // Lands aren't affected; each player has exactly one creature or planeswalker.
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &TEYO_THE_SHIELDMAGE).is_none());
    assert!(s.find_on_battlefield(P0, &PLAINS).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
    // Nobody can cast a creature spell for the rest of the turn.
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
}

/// Single Combat: a planeswalker may be the one kept, and noncreature spells stay castable.
#[test]
fn single_combat_forbids_planeswalker_spells_but_not_others() {
    let s = Scenario::new()
        .hand(P0, &[SINGLE_COMBAT, TEYO_THE_SHIELDMAGE, LIGHTNING_BOLT])
        .battlefield(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast(&s, P0, &SINGLE_COMBAT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        choose(
            &s,
            P0,
            vec![s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap()],
        )
    } else {
        s
    };
    assert!(try_cast(&s, P0, &TEYO_THE_SHIELDMAGE, vec![], Payment::from_pool()).is_err());
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

// ----- Sunblade Angel --------------------------------------------------------------------

/// Sunblade Angel: flying, first strike, vigilance, lifelink.
#[test]
fn sunblade_angel_has_four_keywords() {
    let s = Scenario::new().battlefield(P0, &[SUNBLADE_ANGEL]).build();
    let angel = s.find_on_battlefield(P0, &SUNBLADE_ANGEL).unwrap();
    for k in [
        Keyword::Flying,
        Keyword::FirstStrike,
        Keyword::Vigilance,
        Keyword::Lifelink,
    ] {
        assert!(s.has_keyword(angel, k), "{k:?}");
    }
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(3), Some(3)));
}

// ----- Teyo, the Shieldmage --------------------------------------------------------------

/// Teyo: you have hexproof, so the opponent's spells can't target you.
#[test]
fn teyo_gives_you_hexproof() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[TEYO_THE_SHIELDMAGE])
        .mana(P1, ManaType::Red, 1)
        .build();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Teyo −2: a 0/3 white Wall token with defender.
#[test]
fn teyo_minus_two_makes_a_wall() {
    let s = Scenario::new()
        .battlefield(P0, &[TEYO_THE_SHIELDMAGE])
        .build();
    let teyo = s.find_on_battlefield(P0, &TEYO_THE_SHIELDMAGE).unwrap();
    let s = walker(&s, teyo, "−2:", vec![]);
    assert_eq!(loyalty_of(&s, teyo), 3);
    let walls = named(&s, P0, "Wall Token");
    assert_eq!(walls.len(), 1);
    assert_eq!(
        (s.power(walls[0]), s.toughness(walls[0])),
        (Some(0), Some(3))
    );
    assert!(s.has_keyword(walls[0], Keyword::Defender));
}

// ----- Teyo's Lightshield ----------------------------------------------------------------

/// Teyo's Lightshield: a +1/+1 counter on target creature you control.
#[test]
fn teyos_lightshield_counters_a_creature_you_control() {
    let s = Scenario::new()
        .hand(P0, &[TEYOS_LIGHTSHIELD])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(&s, P0, &TEYOS_LIGHTSHIELD, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(bear)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(counters(&s, bear), 1);
}

// ----- Topple the Statue -----------------------------------------------------------------

/// Topple the Statue: taps a permanent, destroys it if it's an artifact, draws a card.
#[test]
fn topple_the_statue_taps_and_destroys_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[TOPPLE_THE_STATUE])
        .battlefield(P1, &[SOL_RING, BEAR_CUB])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &TOPPLE_THE_STATUE,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Topple the Statue on a nonartifact only taps it.
#[test]
fn topple_the_statue_only_taps_a_nonartifact() {
    let s = Scenario::new()
        .hand(P0, &[TOPPLE_THE_STATUE])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &TOPPLE_THE_STATUE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.object(bear).unwrap().tapped);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- The Wanderer ----------------------------------------------------------------------

/// The Wanderer: noncombat damage to you and your other permanents is prevented, not to The
/// Wanderer itself.
#[test]
fn the_wanderer_prevents_noncombat_damage_to_you_and_your_other_permanents() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[THE_WANDERER, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .build();
    let wanderer = s.find_on_battlefield(P0, &THE_WANDERER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = bolt(&s, Target::Player(P0));
    assert_eq!(s.player(P0).life, 20);
    let s = bolt(&s, Target::Object(bear));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // An opponent's creature takes the damage.
    let s = bolt(&s, Target::Object(theirs));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    let _ = wanderer;
}

/// The Wanderer itself takes noncombat damage (it says "other permanents").
#[test]
fn the_wanderer_does_not_protect_itself() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[THE_WANDERER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let wanderer = s.find_on_battlefield(P0, &THE_WANDERER).unwrap();
    let before = loyalty_of(&s, wanderer);
    let s = bolt(&s, Target::Object(wanderer));
    assert_eq!(loyalty_of(&s, wanderer), before - 3);
}

/// The Wanderer −2: exile a creature with power 4 or greater, not a smaller one.
#[test]
fn the_wanderer_minus_two_exiles_a_big_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_WANDERER])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .build();
    let wanderer = s.find_on_battlefield(P0, &THE_WANDERER).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, wanderer, "−2:");
    assert!(
        activate(
            &s,
            P0,
            wanderer,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = walker(&s, wanderer, "−2:", vec![Target::Object(angel)]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

// ----- Wanderer's Strike -----------------------------------------------------------------

/// Wanderer's Strike: exile target creature, then proliferate.
#[test]
fn wanderers_strike_exiles_and_proliferates() {
    let s = Scenario::new()
        .hand(P0, &[WANDERERS_STRIKE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(
        &s,
        P0,
        &WANDERERS_STRIKE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    assert_eq!(counters(&s, bear), 2);
}

// ----- War Screecher ---------------------------------------------------------------------

/// War Screecher: other creatures you control get +1/+1, not itself nor the opponent's.
#[test]
fn war_screecher_pumps_the_others() {
    let s = Scenario::new()
        .battlefield(P0, &[WAR_SCREECHER, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 6)
        .build();
    let screecher = s.find_on_battlefield(P0, &WAR_SCREECHER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, screecher, "+1/+1");
    let s = settle(&activate(&s, P0, screecher, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(screecher), Some(1));
    assert_eq!(s.power(theirs), Some(2));
    assert!(s.has_keyword(screecher, Keyword::Flying));
}

// ----- Gideon, the Oathsworn -------------------------------------------------------------

/// Gideon, the Oathsworn: attacking with two or more non-Gideon creatures puts a +1/+1 counter
/// on each of those attackers.
#[test]
fn gideon_the_oathsworn_counters_the_attackers() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                GIDEON_THE_OATHSWORN,
                BEAR_CUB,
                SERRA_ANGEL,
                ENFORCER_GRIFFIN,
            ],
        )
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let griffin = s.find_on_battlefield(P0, &ENFORCER_GRIFFIN).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = settle(&attack(&s, P0, &[bear, angel], P1));
    assert_eq!(counters(&s, bear), 1);
    assert_eq!(counters(&s, angel), 1);
    assert_eq!(counters(&s, griffin), 0);
}

/// Gideon, the Oathsworn: a single attacker doesn't trigger it.
#[test]
fn gideon_the_oathsworn_needs_two_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEON_THE_OATHSWORN, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    assert!(s.stack.is_empty());
    assert_eq!(counters(&s, bear), 0);
}

/// Gideon, the Oathsworn +2: until end of turn a 5/5 white Soldier creature; his own attack
/// doesn't count among the "non-Gideon" creatures, and damage to him is prevented.
#[test]
fn gideon_the_oathsworn_plus_two_makes_him_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[GIDEON_THE_OATHSWORN, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let gideon = s.find_on_battlefield(P0, &GIDEON_THE_OATHSWORN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.is_creature(gideon));
    let s = walker(&s, gideon, "+2:", vec![]);
    assert!(s.is_creature(gideon));
    assert_eq!((s.power(gideon), s.toughness(gideon)), (Some(5), Some(5)));
    let loyalty = loyalty_of(&s, gideon);
    let s = bolt(&s, Target::Object(gideon));
    assert_eq!(loyalty_of(&s, gideon), loyalty);
    assert_eq!(s.object(gideon).unwrap().damage, 0);
    let _ = bear;
}

/// Gideon, the Oathsworn −9: exile him and each creature your opponents control.
#[test]
fn gideon_the_oathsworn_minus_nine_exiles_their_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEON_THE_OATHSWORN, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB, PLAINS])
        .counters(P0, &GIDEON_THE_OATHSWORN, CounterKind::Loyalty, 5)
        .build();
    let gideon = s.find_on_battlefield(P0, &GIDEON_THE_OATHSWORN).unwrap();
    let s = walker(&s, gideon, "−9:", vec![]);
    assert!(s.find_on_battlefield(P0, &GIDEON_THE_OATHSWORN).is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &PLAINS).is_some());
}

// ----- Desperate Lunge -------------------------------------------------------------------

/// Desperate Lunge: +2/+2 and flying until end of turn, and you gain 2 life.
#[test]
fn desperate_lunge_pumps_gives_flying_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[DESPERATE_LUNGE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DESPERATE_LUNGE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert_eq!(s.player(P0).life, 22);
}

// ----- Gideon's Battle Cry ---------------------------------------------------------------

/// Gideon's Battle Cry: a counter on each creature you control, and a search of the library for
/// Gideon, the Oathsworn.
#[test]
fn gideons_battle_cry_counters_and_searches_the_library() {
    let s = Scenario::new()
        .hand(P0, &[GIDEONS_BATTLE_CRY])
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST, GIDEON_THE_OATHSWORN, FOREST])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let gideon = find_in_library(&s, P0, &GIDEON_THE_OATHSWORN).unwrap();
    let s = cast(&s, P0, &GIDEONS_BATTLE_CRY, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(counters(&s, bear), 1);
    assert_eq!(counters(&s, theirs), 0);
    // "You may": yes, then search the library only.
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 0);
    let s = choose(&s, P0, vec![gideon]);
    assert!(s.find_in_hand(P0, &GIDEON_THE_OATHSWORN).is_some());
}

/// Gideon's Battle Cry: the graveyard may be searched instead, and the search may be declined.
#[test]
fn gideons_battle_cry_searches_the_graveyard_or_declines() {
    let s = Scenario::new()
        .hand(P0, &[GIDEONS_BATTLE_CRY])
        .graveyard(P0, &[GIDEON_THE_OATHSWORN])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 4)
        .build();
    let card = s.find_in_graveyard(P0, &GIDEON_THE_OATHSWORN).unwrap();
    let declined = {
        let s = resolve_top(&cast(
            &s,
            P0,
            &GIDEONS_BATTLE_CRY,
            vec![],
            Payment::from_pool(),
        ));
        option(&s, P0, 0)
    };
    assert!(declined.find_in_hand(P0, &GIDEON_THE_OATHSWORN).is_none());
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIDEONS_BATTLE_CRY,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![card]);
    assert!(s.find_in_hand(P0, &GIDEON_THE_OATHSWORN).is_some());
}

// ----- Gideon's Company ------------------------------------------------------------------

/// Gideon's Company: two +1/+1 counters whenever you gain life.
#[test]
fn gideons_company_grows_when_you_gain_life() {
    let s = Scenario::new()
        .hand(P0, &[DESPERATE_LUNGE])
        .battlefield(P0, &[GIDEONS_COMPANY, BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let company = s.find_on_battlefield(P0, &GIDEONS_COMPANY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DESPERATE_LUNGE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, company), 2);
}

/// Gideon's Company: {3}{W} adds a loyalty counter to a Gideon planeswalker only.
#[test]
fn gideons_company_adds_loyalty_to_a_gideon() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[GIDEONS_COMPANY, GIDEON_BLACKBLADE, TEYO_THE_SHIELDMAGE],
        )
        .mana(P0, ManaType::White, 8)
        .build();
    let company = s.find_on_battlefield(P0, &GIDEONS_COMPANY).unwrap();
    let gideon = s.find_on_battlefield(P0, &GIDEON_BLACKBLADE).unwrap();
    let teyo = s.find_on_battlefield(P0, &TEYO_THE_SHIELDMAGE).unwrap();
    let i = ability_index(&s, company, "loyalty counter");
    assert!(
        activate(
            &s,
            P0,
            company,
            i,
            vec![Target::Object(teyo)],
            Payment::from_pool()
        )
        .is_err()
    );
    let before = loyalty_of(&s, gideon);
    let s = settle(
        &activate(
            &s,
            P0,
            company,
            i,
            vec![Target::Object(gideon)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(loyalty_of(&s, gideon), before + 1);
}
