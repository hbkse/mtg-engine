//! Behaviour tests for the red Gatecrash (GTC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Helpers ---------------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn attack_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, attackers, P1)
}

fn to_declare_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn cant_block(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    apply(
        s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Bloodrush (rule 207.2c): from hand, tap `lands` Mountains: the attacking
/// Bear Cub gets the bonus until end of turn; the card is discarded. Also
/// checks that a creature that isn't attacking can't be the target.
fn check_bloodrush(card: OracleId, lands: usize, bonus: (i32, i32), keyword: Option<Keyword>) {
    let mountains = vec![MOUNTAIN; lands];
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P0, &mountains)
        .hand(P0, std::slice::from_ref(&card))
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let idle = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lands: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == "Mountain"))
        .collect();
    let in_hand = s.find_in_hand(P0, &card).unwrap();
    let i = ability_index(&s, in_hand, "Bloodrush");
    // Not attacking yet: no legal target.
    assert!(
        activate(
            &s,
            P0,
            in_hand,
            i,
            vec![Target::Object(bear)],
            Payment::tap(&lands)
        )
        .is_err()
    );
    let s = attack_with(&s, &[bear]);
    assert!(
        activate(
            &s,
            P0,
            in_hand,
            i,
            vec![Target::Object(idle)],
            Payment::tap(&lands)
        )
        .is_err(),
        "only an attacking creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            in_hand,
            i,
            vec![Target::Object(bear)],
            Payment::tap(&lands),
        )
        .unwrap(),
    );
    assert_eq!(
        pt(&s, bear),
        (Some(2 + bonus.0), Some(2 + bonus.1)),
        "{card:?}"
    );
    if let Some(k) = keyword {
        assert!(s.has_keyword(bear, k));
    }
    assert!(s.find_in_hand(P0, &card).is_none());
    assert!(s.find_in_graveyard(P0, &card).is_some(), "discarded");
}

// ----- Bloodrush ---------------------------------------------------------------------

/// Scorchwalker: bloodrush +5/+1.
#[test]
fn scorchwalker_bloodrushes() {
    check_bloodrush(SCORCHWALKER, 3, (5, 1), None);
}

/// Skinbrand Goblin: bloodrush +2/+1.
#[test]
fn skinbrand_goblin_bloodrushes() {
    check_bloodrush(SKINBRAND_GOBLIN, 1, (2, 1), None);
}

/// Viashino Shanktail: first strike; bloodrush +3/+1 and first strike.
#[test]
fn viashino_shanktail_bloodrushes() {
    check_bloodrush(VIASHINO_SHANKTAIL, 3, (3, 1), Some(Keyword::FirstStrike));
    let s = Scenario::new()
        .battlefield(P0, &[VIASHINO_SHANKTAIL])
        .build();
    let id = s.find_on_battlefield(P0, &VIASHINO_SHANKTAIL).unwrap();
    assert!(s.has_keyword(id, Keyword::FirstStrike));
}

/// Wrecking Ogre: double strike; bloodrush +3/+3 and double strike.
#[test]
fn wrecking_ogre_bloodrushes() {
    check_bloodrush(WRECKING_OGRE, 5, (3, 3), Some(Keyword::DoubleStrike));
}

// ----- Battalion ---------------------------------------------------------------------

/// Bomber Corps: battalion, 1 damage to any target.
#[test]
fn bomber_corps_pings_with_two_other_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[BOMBER_CORPS, SAVANNAH_LIONS, BEAR_CUB])
        .build();
    let corps = s.find_on_battlefield(P0, &BOMBER_CORPS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let two = attack_with(&s, &[corps, lions]);
    assert!(two.stack.is_empty());
    let s = attack_with(&s, &[corps, lions, bear]);
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);
}

/// Firefist Striker: battalion, target creature can't block this turn.
#[test]
fn firefist_striker_stops_a_creature_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[FIREFIST_STRIKER, SAVANNAH_LIONS, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let striker = s.find_on_battlefield(P0, &FIREFIST_STRIKER).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let grizzly = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack_with(&s, &[striker, lions, bear]);
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let s = to_declare_blockers(&s);
    assert!(cant_block(&s, giant, striker));
    assert!(!cant_block(&s, grizzly, striker));
}

/// Legion Loyalist: haste; battalion gives your creatures first strike and
/// trample, and they can't be blocked by creature tokens.
#[test]
fn legion_loyalist_grants_first_strike_trample_and_evasion_from_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[LEGION_LOYALIST, SAVANNAH_LIONS, BEAR_CUB])
        .permanent(P1, cards::token(&cards::token_ids::RAT_1_1_BLACK).unwrap())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let loyalist = s.find_on_battlefield(P0, &LEGION_LOYALIST).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let grizzly = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let rat = s
        .permanents_controlled_by(P1)
        .into_iter()
        .find(|id| s.object(*id).is_some_and(|o| o.card.name == "Rat Token"))
        .unwrap();
    assert!(s.has_keyword(loyalist, Keyword::Haste));
    let s = settle(&attack_with(&s, &[loyalist, lions, bear]));
    for id in [loyalist, lions, bear] {
        assert!(s.has_keyword(id, Keyword::FirstStrike));
        assert!(s.has_keyword(id, Keyword::Trample));
    }
    let s = to_declare_blockers(&s);
    assert!(cant_block(&s, rat, bear), "creature tokens can't block");
    assert!(!cant_block(&s, grizzly, bear), "a nontoken creature can");
}

/// Warmind Infantry: battalion, +2/+0.
#[test]
fn warmind_infantry_gets_plus_two_power() {
    let s = Scenario::new()
        .battlefield(P0, &[WARMIND_INFANTRY, SAVANNAH_LIONS, BEAR_CUB])
        .build();
    let inf = s.find_on_battlefield(P0, &WARMIND_INFANTRY).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&attack_with(&s, &[inf, lions, bear]));
    assert_eq!(pt(&s, inf), (Some(4), Some(3)));
}

// ----- Spells ----------------------------------------------------------------------

/// Furious Resistance: target blocking creature gets +3/+0 and first strike.
#[test]
fn furious_resistance_pumps_a_blocking_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[HILL_GIANT])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS, MOUNTAIN])
        .hand(P0, &[FURIOUS_RESISTANCE])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let idle = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = attack(&s, P1, &[giant], P0);
    let s = to_declare_blockers(&s);
    let s = block(&s, P0, bear, giant);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &FURIOUS_RESISTANCE,
            vec![Target::Object(idle)],
            Payment::tap(&[mountain])
        )
        .is_err(),
        "a creature that isn't blocking"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &FURIOUS_RESISTANCE,
        vec![Target::Object(bear)],
        Payment::tap(&[mountain]),
    ));
    assert_eq!(pt(&s, bear), (Some(5), Some(2)));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
}

/// Homing Lightning: 4 damage to the target creature and each other creature
/// with the same name (whoever controls it).
#[test]
fn homing_lightning_hits_every_creature_with_the_name() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, HILL_GIANT])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .hand(P0, &[HOMING_LIGHTNING])
        .mana(P0, ManaType::Red, 4)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOMING_LIGHTNING,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Massive Raid: damage to any target equal to the number of creatures you control.
#[test]
fn massive_raid_counts_creatures_on_resolution() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MASSIVE_RAID])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MASSIVE_RAID,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
}

/// Mugging: 2 damage to target creature; it can't block this turn.
#[test]
fn mugging_damages_and_stops_the_creature_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MUGGING])
        .mana(P0, ManaType::Red, 1)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MUGGING,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(giant).unwrap().damage, 2);
    let s = attack_with(&s, &[lions]);
    let s = to_declare_blockers(&s);
    assert!(cant_block(&s, giant, lions));
}

/// Structural Collapse: the target player sacrifices an artifact and a land
/// of their choice, then takes 2 damage.
#[test]
fn structural_collapse_sacrifices_an_artifact_and_a_land() {
    let s = Scenario::new()
        .battlefield(P1, &[SOL_RING, ORNITHOPTER, FOREST, MOUNTAIN, BEAR_CUB])
        .hand(P0, &[STRUCTURAL_COLLAPSE])
        .mana(P0, ManaType::Red, 6)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STRUCTURAL_COLLAPSE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P1, vec![ring, forest]);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_some());
    assert!(s.find_on_battlefield(P1, &MOUNTAIN).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).life, 18);
}

/// Structural Collapse needs no artifact or no land: the player sacrifices
/// what they have, and still takes the damage.
#[test]
fn structural_collapse_with_nothing_to_sacrifice_still_deals_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[STRUCTURAL_COLLAPSE])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STRUCTURAL_COLLAPSE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).life, 18);
}

/// Structural Collapse: one permanent can't be both the artifact and the
/// land (an artifact land is sacrificed for one of them only).
#[test]
fn structural_collapse_needs_two_different_permanents_with_an_artifact_land() {
    let setup = |bf: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P1, bf)
            .hand(P0, &[STRUCTURAL_COLLAPSE])
            .mana(P0, ManaType::Red, 6)
            .build();
        resolve_top(&cast(
            &s,
            P0,
            &STRUCTURAL_COLLAPSE,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ))
    };
    // The only artifact is the artifact land: they sacrifice another land
    // too (both are needed, so there's nothing to choose).
    let s = setup(&[DARKSTEEL_CITADEL, FOREST]);
    assert!(s.pending.is_none());
    assert!(s.permanents_controlled_by(P1).is_empty());
    // The only land is the artifact land: they sacrifice another artifact too.
    let s = setup(&[DARKSTEEL_CITADEL, ORNITHOPTER]);
    assert!(s.permanents_controlled_by(P1).is_empty());
    // Two lands besides the artifact land: the citadel must be the
    // artifact, one of the others the land.
    let s = setup(&[DARKSTEEL_CITADEL, FOREST, ISLAND]);
    let citadel = s.find_on_battlefield(P1, &DARKSTEEL_CITADEL).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let both_lands = apply(
        &s,
        GameAction::ChooseObjects {
            player: P1,
            objects: vec![forest, island],
        },
        &ApplyFlags::NONE,
    );
    assert!(both_lands.is_err(), "neither is an artifact");
    let s = choose(&s, P1, vec![citadel, forest]);
    assert_eq!(s.permanents_controlled_by(P1).len(), 1);
}

// ----- Auras and enchantments -----------------------------------------------------------

/// Madcap Skills: +3/+0 and menace.
#[test]
fn madcap_skills_pumps_and_grants_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[MADCAP_SKILLS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MADCAP_SKILLS,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bear), (Some(5), Some(2)));
    assert!(s.has_keyword(bear, Keyword::Menace));
}

/// Tin Street Market: enchanted land has "{T}, Discard a card: Draw a card."
#[test]
fn tin_street_market_lets_the_land_loot() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[TIN_STREET_MARKET, BEAR_CUB])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 5)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TIN_STREET_MARKET,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    let i = ability_index(&s, forest, "Discard a card: Draw a card");
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            forest,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(bear)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.object(forest).unwrap().tapped);
}

/// Crackling Perimeter: tap an untapped Gate you control: 1 damage to each opponent.
#[test]
fn crackling_perimeter_pings_by_tapping_a_gate() {
    let s = Scenario::new()
        .battlefield(P0, &[CRACKLING_PERIMETER, RAKDOS_GUILDGATE])
        .build();
    let perimeter = s.find_on_battlefield(P0, &CRACKLING_PERIMETER).unwrap();
    let gate = s.find_on_battlefield(P0, &RAKDOS_GUILDGATE).unwrap();
    let i = ability_index(&s, perimeter, "Tap an untapped Gate");
    let tapped = Payment {
        additional: vec![AdditionalCost::Tap(vec![gate])],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, perimeter, i, vec![], tapped.clone()).unwrap());
    assert_eq!(s.player(P1).life, 19);
    assert!(s.object(gate).unwrap().tapped);
    assert!(
        activate(&s, P0, perimeter, i, vec![], tapped).is_err(),
        "the Gate is tapped now"
    );
}

// ----- Creatures ------------------------------------------------------------------------------

/// Cinder Elemental: {X}{R}, {T}, sacrifice: X damage to any target.
#[test]
fn cinder_elemental_sacrifices_to_deal_x_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[CINDER_ELEMENTAL])
        .mana(P0, ManaType::Red, 3)
        .build();
    let elemental = s.find_on_battlefield(P0, &CINDER_ELEMENTAL).unwrap();
    let i = ability_index(&s, elemental, "It deals X damage");
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            elemental,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
            2,
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_on_battlefield(P0, &CINDER_ELEMENTAL).is_none());
}

/// Ember Beast: can't attack or block alone.
#[test]
fn ember_beast_cant_attack_or_block_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[EMBER_BEAST, BEAR_CUB])
        .build();
    let beast = s.find_on_battlefield(P0, &EMBER_BEAST).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let declared = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let try_attack = |attackers: &[ObjectId]| {
        apply(
            &declared,
            GameAction::declare_attackers(
                P0,
                attackers
                    .iter()
                    .map(|a| AttackDeclaration {
                        attacker: *a,
                        target: AttackTarget::Player(P1),
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_attack(&[beast]).is_err(), "alone");
    assert!(try_attack(&[beast, bear]).is_ok(), "with another creature");

    // Blocking: alone is refused, with another blocker allowed.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[EMBER_BEAST, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let beast = s.find_on_battlefield(P0, &EMBER_BEAST).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P1, &[giant], P0);
    let s = to_declare_blockers(&s);
    let block_with = |blockers: &[ObjectId]| {
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                blockers
                    .iter()
                    .map(|b| BlockDeclaration {
                        blocker: *b,
                        attacker: giant,
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block_with(&[beast]).is_err(), "alone");
    assert!(block_with(&[beast, bear]).is_ok());
}

/// Hellkite Tyrant: when it deals combat damage to a player, gain control of
/// all artifacts that player controls.
#[test]
fn hellkite_tyrant_steals_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[HELLKITE_TYRANT, SOL_RING])
        .battlefield(P1, &[ORNITHOPTER, JUGGERNAUT, HILL_GIANT])
        .build();
    let tyrant = s.find_on_battlefield(P0, &HELLKITE_TYRANT).unwrap();
    assert!(s.has_keyword(tyrant, Keyword::Flying));
    assert!(s.has_keyword(tyrant, Keyword::Trample));
    let s = settle(&hit_unblocked(&s, tyrant));
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_some());
    assert!(s.find_on_battlefield(P0, &JUGGERNAUT).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert_eq!(s.player(P1).life, 14);
}

/// Hellkite Tyrant: at the beginning of your upkeep, if you control twenty or
/// more artifacts, you win the game (and not with nineteen).
#[test]
fn hellkite_tyrant_wins_with_twenty_artifacts() {
    let run = |n: usize| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[HELLKITE_TYRANT])
            .battlefield(P0, &vec![ORNITHOPTER; n])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && s.priority.is_some()
        });
        let s = settle(&s);
        s.player(P0).status
    };
    assert_eq!(run(20), PlayerStatus::Won);
    assert_eq!(run(19), PlayerStatus::InGame);
}

/// Hellraiser Goblin: creatures you control have haste and attack each
/// combat if able.
#[test]
fn hellraiser_goblin_forces_attacks_and_grants_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[HELLRAISER_GOBLIN, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let goblin = s.find_on_battlefield(P0, &HELLRAISER_GOBLIN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert!(s.has_keyword(goblin, Keyword::Haste));
    assert!(!s.has_keyword(theirs, Keyword::Haste));
    let declared = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &declared,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "they must attack"
    );
    let s = attack(&declared, P0, &[goblin, bear], P1);
    assert!(s.object(bear).unwrap().tapped);
}

/// Molten Primordial: haste; when it enters, gain control of up to one target
/// creature an opponent controls until end of turn, untap it, and it gains haste.
#[test]
fn molten_primordial_steals_a_creature_for_the_turn() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[HILL_GIANT])
        .hand(P0, &[MOLTEN_PRIMORDIAL])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Red, 7)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOLTEN_PRIMORDIAL,
        vec![],
        Payment::from_pool(),
    ));
    let primordial = s.find_on_battlefield(P0, &MOLTEN_PRIMORDIAL).unwrap();
    assert!(s.has_keyword(primordial, Keyword::Haste));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(!s.object(giant).unwrap().tapped);
    assert!(s.has_keyword(giant, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_some(),
        "it returns"
    );
}

/// Molten Primordial's target is "up to one".
#[test]
fn molten_primordial_may_choose_no_target() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MOLTEN_PRIMORDIAL])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOLTEN_PRIMORDIAL,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Towering Thunderfist: {W}: gains vigilance until end of turn.
#[test]
fn towering_thunderfist_gains_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[TOWERING_THUNDERFIST])
        .mana(P0, ManaType::White, 1)
        .build();
    let fist = s.find_on_battlefield(P0, &TOWERING_THUNDERFIST).unwrap();
    let i = ability_index(&s, fist, "gains vigilance");
    let s = resolve_top(&activate(&s, P0, fist, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(fist, Keyword::Vigilance));
    assert_eq!(pt(&s, fist), (Some(4), Some(4)));
}

// ----- Battalion and bloodrush (ability words, rule 207.2c) -----

/// P0 attacks P1 with `card` and `others` (0 to 3) of its other creatures
/// (Grizzly Bears, Llanowar Elves, Serra Angel). P1 has a Grizzly Bears and
/// a Bear token. Returns the state right after attackers are declared
/// (a trigger's targets may be pending) and the attacker.
fn battalion_attack(card: &OracleId, others: usize) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[card.clone(), GRIZZLY_BEARS, LLANOWAR_ELVES, SERRA_ANGEL],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(
            P1,
            CardDefinition::creature_token("Bear", &[Color::Green], &["Bear"], 2, 2),
        )
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let me = s.find_on_battlefield(P0, card).unwrap();
    let mut attackers = vec![me];
    for c in [GRIZZLY_BEARS, LLANOWAR_ELVES, SERRA_ANGEL]
        .iter()
        .take(others)
    {
        attackers.push(s.find_on_battlefield(P0, c).unwrap());
    }
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    (attack(&s, P0, &attackers, P1), me)
}

/// Answers a pending trigger-target prompt (when the engine asks one) and
/// resolves the stack.
fn settle_trigger(s: &GameState, targets: Vec<Target>) -> GameState {
    let mut s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    };
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// P0 attacks with a Grizzly Bears and, from the declare attackers step,
/// bloodrushes `card` (in hand, its cost paid by tapping `lands`) onto it.
fn bloodrush_onto_attacker(card: &OracleId, lands: &[OracleId]) -> (GameState, ObjectId) {
    let mut sc = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, lands)
        .battlefield(P1, &[GRIZZLY_BEARS]);
    sc = sc.library(P0, &[FOREST; 8]).library(P1, &[FOREST; 8]);
    let s = sc.build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let hand_card = s.find_in_hand(P0, card).unwrap();
    let i = ability_index(&s, hand_card, "Bloodrush");
    // Not before it attacks: "target attacking creature".
    assert!(
        activate(
            &s,
            P0,
            hand_card,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let mut s = attack(&s, P0, &[bears], P1);
    let hand_card = s.find_in_hand(P0, card).unwrap();
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.types.contains(&CardType::Land))
        .map(|o| o.id)
        .collect();
    for land in lands {
        s = act(&s, GameAction::activate(P0, land, 0).build());
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hand_card,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        s.find_in_graveyard(P0, card).is_some(),
        "discarded as a cost"
    );
    (s, bears)
}

#[test]
fn bomber_corps_pings_with_battalion() {
    let (s, _) = battalion_attack(&BOMBER_CORPS, 2);
    let s = settle_trigger(&s, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 19);
    let (s, _) = battalion_attack(&BOMBER_CORPS, 1);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

#[test]
fn legion_loyalist_gives_first_strike_trample_and_evades_tokens() {
    let (s, me) = battalion_attack(&LEGION_LOYALIST, 2);
    assert!(s.has_keyword(me, Keyword::Haste));
    let s = settle_trigger(&s, vec![]);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    for id in [me, bears] {
        assert!(s.has_keyword(id, Keyword::FirstStrike));
        assert!(s.has_keyword(id, Keyword::Trample));
    }
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let token = s
        .permanents()
        .find(|o| o.controller == P1 && o.card.is_token)
        .unwrap()
        .id;
    let real = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: me,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block(token).is_err(), "can't be blocked by creature tokens");
    assert!(block(real).is_ok());
}

#[test]
fn warmind_infantry_gets_plus_two_power_with_battalion() {
    let (s, me) = battalion_attack(&WARMIND_INFANTRY, 2);
    let s = settle_trigger(&s, vec![]);
    assert_eq!((s.power(me), s.toughness(me)), (Some(4), Some(3)));
}

#[test]
fn scorchwalker_bloodrushes_plus_five_plus_one() {
    let (s, bears) = bloodrush_onto_attacker(&SCORCHWALKER, &[MOUNTAIN, MOUNTAIN, MOUNTAIN]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(7), Some(3)));
}

#[test]
fn skinbrand_goblin_bloodrushes_plus_two_plus_one() {
    let (s, bears) = bloodrush_onto_attacker(&SKINBRAND_GOBLIN, &[MOUNTAIN]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(3)));
}

#[test]
fn viashino_shanktail_has_first_strike_and_bloodrushes_it() {
    let (s, bears) = bloodrush_onto_attacker(&VIASHINO_SHANKTAIL, &[MOUNTAIN, MOUNTAIN, MOUNTAIN]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(3)));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    let me = Scenario::new()
        .battlefield(P0, &[VIASHINO_SHANKTAIL])
        .build();
    let id = me.find_on_battlefield(P0, &VIASHINO_SHANKTAIL).unwrap();
    assert!(me.has_keyword(id, Keyword::FirstStrike));
}

#[test]
fn wrecking_ogre_has_double_strike_and_bloodrushes_it() {
    let (s, bears) = bloodrush_onto_attacker(
        &WRECKING_OGRE,
        &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
    let me = Scenario::new().battlefield(P0, &[WRECKING_OGRE]).build();
    let id = me.find_on_battlefield(P0, &WRECKING_OGRE).unwrap();
    assert!(me.has_keyword(id, Keyword::DoubleStrike));
}

/// Mark for Death: the target (tapped) creature is untapped and must block
/// if able; the other creatures its controller controls can't block.
#[test]
fn mark_for_death_untaps_the_target_which_must_block_and_others_cant() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MARK_FOR_DEATH])
        .mana(P0, ManaType::Red, 4)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MARK_FOR_DEATH,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(!s.object(cub).unwrap().tapped, "untapped");
    let s = to_declare_blockers(&attack_with(&s, &[bears]));
    assert!(cant_block(&s, giant, bears), "other creatures can't block");
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(P1, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "the target blocks if able"
    );
    assert!(!cant_block(&s, cub, bears));
}

/// Five-Alarm Fire: each creature you control that deals combat damage adds
/// a blaze counter (rulings: it triggers once for each creature); removing
/// five deals 5 damage to any target.
#[test]
fn five_alarm_fire_counts_combat_damage_and_spends_five_counters() {
    let blaze = || CounterKind::Named("blaze".into());
    let s = Scenario::new()
        .battlefield(P0, &[FIVE_ALARM_FIRE, GRIZZLY_BEARS, BEAR_CUB])
        .build();
    let fire = s.find_on_battlefield(P0, &FIVE_ALARM_FIRE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack_with(&s, &[bears, cub]);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    assert_eq!(s.stack.len(), 2, "one trigger for each creature");
    let s = settle(&s);
    assert_eq!(s.object(fire).unwrap().counter(&blaze()), 2);

    let s = Scenario::new()
        .battlefield(P0, &[FIVE_ALARM_FIRE])
        .counters(P0, &FIVE_ALARM_FIRE, blaze(), 6)
        .build();
    let fire = s.find_on_battlefield(P0, &FIVE_ALARM_FIRE).unwrap();
    let i = ability_index(&s, fire, "Remove five");
    let s = settle(
        &activate(
            &s,
            P0,
            fire,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 15);
    assert_eq!(s.object(fire).unwrap().counter(&blaze()), 1);
    // With one counter left it can't be activated again.
    assert!(
        activate(
            &s,
            P0,
            fire,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}
