//! Kamigawa: Neon Dynasty, black cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Blade of the Oni: the equipped creature has base power and toughness
/// 5/5, menace, and is a black Demon in addition.
#[test]
fn blade_of_the_oni_makes_a_5_5_black_demon_with_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &BLADE_OF_THE_ONI, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let blade = s.find_on_battlefield(P0, &BLADE_OF_THE_ONI).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(5)));
    assert!(s.has_keyword(bear, Keyword::Menace));
    let c = s.characteristics(bear).unwrap();
    assert!(c.has_subtype("Demon") && c.has_subtype("Bear"));
    assert!(c.colors.contains(&Color::Black) && c.colors.contains(&Color::Green));
    // Attached, the Blade itself isn't a creature (nor a Demon).
    assert!(!s.is_creature(blade));
    assert!(!s.characteristics(blade).unwrap().has_subtype("Demon"));
}

/// Chainflail Centipede: "Whenever this creature or equipped creature
/// attacks, it gets +2/+0 until end of turn."
#[test]
fn chainflail_centipede_pumps_the_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[CHAINFLAIL_CENTIPEDE])
        .build();
    let centipede = s.find_on_battlefield(P0, &CHAINFLAIL_CENTIPEDE).unwrap();
    let s = hit_unblocked(&s, centipede);
    assert_eq!(s.player(P1).life, 16, "2 + 2 damage");

    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CHAINFLAIL_CENTIPEDE, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let power = s.power(bear).unwrap();
    let s = hit_unblocked(&s, bear);
    assert_eq!(s.power(bear), Some(power + 2));
}

/// Leech Gauntlet: lifelink on its own; the equipped creature has
/// lifelink.
#[test]
fn leech_gauntlet_gives_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, LEECH_GAUNTLET])
        .build();
    let gauntlet = s.find_on_battlefield(P0, &LEECH_GAUNTLET).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(gauntlet, Keyword::Lifelink));
    assert!(!s.has_keyword(bear, Keyword::Lifelink));
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &LEECH_GAUNTLET, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(bear, Keyword::Lifelink));
}

// ----- Assassin's Ink ---------------------------------------------------------

/// Whether Assassin's Ink can be cast from a pool of `black` black mana
/// with `mine` on P0's battlefield.
fn assassins_ink_castable(mine: &[OracleId], black: u32) -> bool {
    let s = Scenario::new()
        .battlefield(P0, mine)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ASSASSINS_INK])
        .mana(P0, ManaType::Black, black)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    try_cast(
        &s,
        P0,
        &ASSASSINS_INK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    )
    .is_ok()
}

/// Assassin's Ink: {1} less with an artifact and {1} less with an
/// enchantment, each counted separately.
#[test]
fn assassins_ink_costs_one_less_for_each_of_an_artifact_and_an_enchantment() {
    // Nothing: {2}{B}{B}.
    assert!(!assassins_ink_castable(&[], 3));
    assert!(assassins_ink_castable(&[], 4));
    // One of them: {1}{B}{B}.
    assert!(!assassins_ink_castable(&[ORNITHOPTER], 2));
    assert!(assassins_ink_castable(&[ORNITHOPTER], 3));
    assert!(!assassins_ink_castable(&[GLORIOUS_ANTHEM], 2));
    assert!(assassins_ink_castable(&[GLORIOUS_ANTHEM], 3));
    // An artifact twice is still one reduction.
    assert!(!assassins_ink_castable(&[ORNITHOPTER, ORNITHOPTER], 2));
    // Both: {B}{B}.
    assert!(!assassins_ink_castable(&[ORNITHOPTER, GLORIOUS_ANTHEM], 1));
    assert!(assassins_ink_castable(&[ORNITHOPTER, GLORIOUS_ANTHEM], 2));
    // Dockside Chef is an enchantment creature: one reduction.
    assert!(!assassins_ink_castable(&[DOCKSIDE_CHEF], 2));
    assert!(assassins_ink_castable(&[DOCKSIDE_CHEF], 3));
}

/// Assassin's Ink destroys a creature or a planeswalker, nothing else.
#[test]
fn assassins_ink_destroys_a_creature_or_planeswalker() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, CHANDRA_NALAAR, MOUNTAIN])
        .hand(P0, &[ASSASSINS_INK, ASSASSINS_INK])
        .mana(P0, ManaType::Black, 8)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let chandra = s.find_on_battlefield(P1, &CHANDRA_NALAAR).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ASSASSINS_INK,
            vec![Target::Object(mountain)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ASSASSINS_INK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let s = resolve_top(&cast(
        &s,
        P0,
        &ASSASSINS_INK,
        vec![Target::Object(chandra)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &CHANDRA_NALAAR).is_some());
}

// ----- Clawing Torment --------------------------------------------------------

/// Clawing Torment on a creature: -1/-1.
#[test]
fn clawing_torment_shrinks_a_creature() {
    let plain = Scenario::new().battlefield(P1, &[HILL_GIANT]).build();
    let giant = plain.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let (p, t) = (plain.power(giant).unwrap(), plain.toughness(giant).unwrap());
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &CLAWING_TORMENT, P1, &HILL_GIANT)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(
        (s.power(giant), s.toughness(giant)),
        (Some(p - 1), Some(t - 1))
    );
}

/// Clawing Torment: the enchanted creature can't block.
#[test]
fn clawing_torment_stops_the_creature_blocking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &CLAWING_TORMENT, P1, &HILL_GIANT)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: giant,
                    attacker: cub,
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Clawing Torment on an artifact that isn't a creature: no -1/-1, but the
/// enchanted permanent's controller still loses 1 life each upkeep.
#[test]
fn clawing_torment_on_an_artifact_only_drains_its_controller() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::Untap)
        .battlefield(P1, &[SOL_RING])
        .attached(P0, &CLAWING_TORMENT, P1, &SOL_RING)
        .unknown_library(P1, 5)
        .unknown_library(P0, 5)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    assert!(!s.is_creature(ring));
    let s = advance_until(&s, |s| !s.stack.is_empty() || s.pending.is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Debt to the Kami -------------------------------------------------------

/// Debt to the Kami, first mode: the opponent exiles a creature of their
/// own choice.
#[test]
fn debt_to_the_kami_makes_the_opponent_exile_a_creature_of_their_choice() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, GLORIOUS_ANTHEM])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[DEBT_TO_THE_KAMI])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let anthem = s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &DEBT_TO_THE_KAMI,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let s = choose(&s, P1, vec![bears]);
    assert!(s.object(giant).is_some_and(|o| o.is_on_battlefield()));
    assert!(s.object(anthem).is_some_and(|o| o.is_on_battlefield()));
    assert!(s.object(bears).is_none_or(|o| !o.is_on_battlefield()));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Debt to the Kami, second mode: an enchantment of their choice.
#[test]
fn debt_to_the_kami_second_mode_exiles_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, GLORIOUS_ANTHEM, GLORIOUS_ANTHEM])
        .hand(P0, &[DEBT_TO_THE_KAMI])
        .mana(P0, ManaType::Black, 3)
        .build();
    let anthems = s.find_all_on_battlefield(P1, &GLORIOUS_ANTHEM);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &DEBT_TO_THE_KAMI,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(1),
    ));
    let s = choose(&s, P1, vec![anthems[1]]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert_eq!(s.find_all_on_battlefield(P1, &GLORIOUS_ANTHEM).len(), 1);
    assert!(s.object(anthems[0]).is_some_and(|o| o.is_on_battlefield()));
}

/// Debt to the Kami targets an opponent, not yourself.
#[test]
fn debt_to_the_kami_cannot_target_you() {
    let s = Scenario::new()
        .hand(P0, &[DEBT_TO_THE_KAMI])
        .mana(P0, ManaType::Black, 3)
        .build();
    assert!(
        cast_from(
            &s,
            P0,
            s.find_in_hand(P0, &DEBT_TO_THE_KAMI).unwrap(),
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Dockside Chef ----------------------------------------------------------

/// Dockside Chef: sacrifice an artifact or creature to draw; a plain
/// enchantment can't be sacrificed for it.
#[test]
fn dockside_chef_sacrifices_an_artifact_or_creature_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[DOCKSIDE_CHEF, ORNITHOPTER, GLORIOUS_ANTHEM])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .mana(P0, ManaType::Black, 2)
        .build();
    let chef = s.find_on_battlefield(P0, &DOCKSIDE_CHEF).unwrap();
    let orni = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let anthem = s.find_on_battlefield(P0, &GLORIOUS_ANTHEM).unwrap();
    let index = ability_index(&s, chef, "Sacrifice an artifact or creature");
    let hand = s.player(P0).hand.len();
    let pay = |sac: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(sac)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, chef, index, vec![], pay(anthem)).is_err());
    let s = resolve_top(&activate(&s, P0, chef, index, vec![], pay(orni)).unwrap());
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert!(s.find_in_graveyard(P0, &ORNITHOPTER).is_some());
    assert!(s.find_on_battlefield(P0, &DOCKSIDE_CHEF).is_some());
}

// ----- Dokuchi Shadow-Walker --------------------------------------------------

/// Dokuchi Shadow-Walker: ninjutsu {3}{B} puts the 5/5 in tapped and
/// attacking in place of an unblocked attacker.
#[test]
fn dokuchi_shadow_walker_ninjutsus_in() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[DOKUCHI_SHADOW_WALKER])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let walker = s.find_in_hand(P0, &DOKUCHI_SHADOW_WALKER).unwrap();
    let index = ability_index(&s, walker, "Ninjutsu");
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = activate(
        &s,
        P0,
        walker,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Return(cub)],
            ..Payment::tap(&swamps)
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    let walker = s.find_on_battlefield(P0, &DOKUCHI_SHADOW_WALKER).unwrap();
    assert_eq!(
        s.object(walker).unwrap().attacking,
        Some(AttackTarget::Player(P1))
    );
    assert_eq!((s.power(walker), s.toughness(walker)), (Some(5), Some(5)));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 15);
}

// ----- Enormous Energy Blade --------------------------------------------------

/// Enormous Energy Blade: equipped creature gets +4/+0 and is tapped as
/// the Equipment becomes attached to it.
#[test]
fn enormous_energy_blade_pumps_and_taps_the_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, ENORMOUS_ENERGY_BLADE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let blade = s.find_on_battlefield(P0, &ENORMOUS_ENERGY_BLADE).unwrap();
    let power = s.power(cub).unwrap();
    let index = ability_index(&s, blade, "Equip");
    let s = activate(
        &s,
        P0,
        blade,
        index,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.power(cub), Some(power + 4));
    assert!(
        !s.object(cub).unwrap().tapped,
        "the trigger hasn't resolved"
    );
    let s = resolve_top(&s);
    assert!(s.object(cub).unwrap().tapped);
}

// ----- Gravelighter -----------------------------------------------------------

/// Gravelighter: a creature died this turn, so draw a card; no sacrifice.
#[test]
fn gravelighter_draws_if_a_creature_died_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GRAVELIGHTER])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .mana(P0, ManaType::Black, 3)
        .creature_died_this_turn(true)
        .build();
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&cast(&s, P0, &GRAVELIGHTER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    // Cast Gravelighter (-1), then draw (+1).
    assert_eq!(s.player(P0).hand.len(), hand);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Gravelighter: with no creature dead this turn, each player sacrifices a
/// creature of their choice (Gravelighter itself may be the one).
#[test]
fn gravelighter_makes_each_player_sacrifice_otherwise() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GRAVELIGHTER])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .mana(P0, ManaType::Black, 3)
        .build();
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&cast(&s, P0, &GRAVELIGHTER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    // Gravelighter is P0's only creature, so it's sacrificed; P1 loses theirs.
    assert!(s.find_in_graveyard(P0, &GRAVELIGHTER).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).hand.len(), hand - 1, "no card drawn");
}

// ----- Inkrise Infiltrator ----------------------------------------------------

/// Inkrise Infiltrator: flying, and {3}{B}: +2/+2 until end of turn.
#[test]
fn inkrise_infiltrator_pumps_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[INKRISE_INFILTRATOR])
        .mana(P0, ManaType::Black, 4)
        .build();
    let ninja = s.find_on_battlefield(P0, &INKRISE_INFILTRATOR).unwrap();
    assert!(s.has_keyword(ninja, Keyword::Flying));
    let index = ability_index(&s, ninja, "+2/+2");
    let s = resolve_top(&activate(&s, P0, ninja, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(ninja), s.toughness(ninja)), (Some(3), Some(4)));
}

// ----- Kaito's Pursuit --------------------------------------------------------

/// Kaito's Pursuit: the player discards two cards, and your Ninjas and
/// Rogues (not other creatures) gain menace until end of turn.
#[test]
fn kaitos_pursuit_discards_two_and_gives_ninjas_and_rogues_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[INKRISE_INFILTRATOR, BEAR_CUB])
        .battlefield(P1, &[DOKUCHI_SILENCER])
        .hand(P0, &[KAITOS_PURSUIT])
        .hand(P1, &[MOUNTAIN, MOUNTAIN, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let ninja = s.find_on_battlefield(P0, &INKRISE_INFILTRATOR).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &DOKUCHI_SILENCER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KAITOS_PURSUIT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        let hand = s.player(P1).hand.clone();
        choose(&s, P1, hand[..2].to_vec())
    } else {
        s
    };
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.has_keyword(ninja, Keyword::Menace));
    assert!(!s.has_keyword(cub, Keyword::Menace));
    assert!(!s.has_keyword(theirs, Keyword::Menace));
}

// ----- Kami of Terrible Secrets -----------------------------------------------

/// Kami of Terrible Secrets with `mine` on the battlefield: the change in
/// P0's hand size (the Kami itself leaves the hand) and life.
fn kami_of_terrible_secrets_gain(mine: &[OracleId]) -> (i32, i32) {
    let s = Scenario::new()
        .battlefield(P0, mine)
        .hand(P0, &[KAMI_OF_TERRIBLE_SECRETS])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .mana(P0, ManaType::Black, 4)
        .build();
    let (hand, life) = (s.player(P0).hand.len() as i32, s.player(P0).life);
    let s = resolve_top(&cast(
        &s,
        P0,
        &KAMI_OF_TERRIBLE_SECRETS,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    (
        s.player(P0).hand.len() as i32 - hand,
        s.player(P0).life - life,
    )
}

/// Kami of Terrible Secrets: draws and gains 1 life only with both an
/// artifact and an enchantment.
#[test]
fn kami_of_terrible_secrets_needs_an_artifact_and_an_enchantment() {
    // -1 for casting it, +1 for the draw.
    assert_eq!(
        kami_of_terrible_secrets_gain(&[ORNITHOPTER, GLORIOUS_ANTHEM]),
        (0, 1)
    );
    assert_eq!(kami_of_terrible_secrets_gain(&[ORNITHOPTER]), (-1, 0));
    assert_eq!(kami_of_terrible_secrets_gain(&[GLORIOUS_ANTHEM]), (-1, 0));
    assert_eq!(kami_of_terrible_secrets_gain(&[]), (-1, 0));
    // An enchantment creature is an enchantment, not an artifact.
    assert_eq!(kami_of_terrible_secrets_gain(&[DOCKSIDE_CHEF]), (-1, 0));
    assert_eq!(
        kami_of_terrible_secrets_gain(&[DOCKSIDE_CHEF, ORNITHOPTER]),
        (0, 1)
    );
}

// ----- Biting-Palm Ninja ------------------------------------------------------

/// Biting-Palm Ninja enters with a menace counter, which gives it menace.
#[test]
fn biting_palm_ninja_enters_with_a_menace_counter() {
    let s = Scenario::new()
        .hand(P0, &[BITING_PALM_NINJA])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BITING_PALM_NINJA,
        vec![],
        Payment::from_pool(),
    ));
    let ninja = s.find_on_battlefield(P0, &BITING_PALM_NINJA).unwrap();
    assert_eq!(
        s.object(ninja)
            .unwrap()
            .counters
            .get(&CounterKind::Named("menace".into())),
        Some(&1)
    );
    assert!(s.has_keyword(ninja, Keyword::Menace));
}

fn biting_palm_ninja_position() -> GameState {
    Scenario::new()
        .battlefield(P0, &[BITING_PALM_NINJA])
        .counters(
            P0,
            &BITING_PALM_NINJA,
            CounterKind::Named("menace".into()),
            1,
        )
        .hand(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS, MOUNTAIN])
        .build()
}

/// Biting-Palm Ninja: remove the menace counter, and the damaged player
/// reveals their hand; you exile a nonland card from it.
#[test]
fn biting_palm_ninja_exiles_a_nonland_card_for_its_menace_counter() {
    let s = biting_palm_ninja_position();
    let ninja = s.find_on_battlefield(P0, &BITING_PALM_NINJA).unwrap();
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&hit_unblocked(&s, ninja));
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let s = option(&s, P0, 1);
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.player(P1).hand.len() == 2);
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Lightning Bolt")
    );
    assert_eq!(
        s.object(ninja)
            .unwrap()
            .counters
            .get(&CounterKind::Named("menace".into()))
            .copied()
            .unwrap_or(0),
        0
    );
    assert_eq!(s.player(P1).life, 17);
}

/// Biting-Palm Ninja: declining keeps the counter and exiles nothing.
#[test]
fn biting_palm_ninja_may_decline() {
    let s = biting_palm_ninja_position();
    let ninja = s.find_on_battlefield(P0, &BITING_PALM_NINJA).unwrap();
    let s = resolve_top(&hit_unblocked(&s, ninja));
    let s = option(&s, P0, 0);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).hand.len(), 3);
    assert_eq!(
        s.object(ninja)
            .unwrap()
            .counters
            .get(&CounterKind::Named("menace".into())),
        Some(&1)
    );
}

// ----- Dokuchi Silencer -------------------------------------------------------

fn dokuchi_silencer_position(hand: &[OracleId]) -> GameState {
    Scenario::new()
        .battlefield(P0, &[DOKUCHI_SILENCER])
        .battlefield(P1, &[HILL_GIANT, CHANDRA_NALAAR])
        .hand(P0, hand)
        .build()
}

/// Dokuchi Silencer: discard a creature card, and destroy a creature or
/// planeswalker the damaged player controls.
#[test]
fn dokuchi_silencer_discards_a_creature_to_destroy_a_creature_or_planeswalker() {
    let s = dokuchi_silencer_position(&[GRIZZLY_BEARS, MOUNTAIN]);
    let silencer = s.find_on_battlefield(P0, &DOKUCHI_SILENCER).unwrap();
    let chandra = s.find_on_battlefield(P1, &CHANDRA_NALAAR).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&hit_unblocked(&s, silencer));
    // Only the creature card can be discarded for it.
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // Your own creature isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(silencer)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(chandra)]));
    assert!(s.find_in_graveyard(P1, &CHANDRA_NALAAR).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.object(giant).unwrap().is_on_battlefield());
}

/// Dokuchi Silencer: declining the discard destroys nothing, and a hand
/// with no creature card can't pay.
#[test]
fn dokuchi_silencer_needs_a_creature_card_to_discard() {
    let s = dokuchi_silencer_position(&[GRIZZLY_BEARS, MOUNTAIN]);
    let silencer = s.find_on_battlefield(P0, &DOKUCHI_SILENCER).unwrap();
    let s = resolve_top(&hit_unblocked(&s, silencer));
    let s = choose(&s, P0, vec![]);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);

    let s = dokuchi_silencer_position(&[MOUNTAIN]);
    let silencer = s.find_on_battlefield(P0, &DOKUCHI_SILENCER).unwrap();
    let s = resolve_top(&hit_unblocked(&s, silencer));
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

// ----- Go-Shintai of Hidden Cruelty -------------------------------------------

fn hidden_cruelty_position(mine: &[OracleId]) -> GameState {
    Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, mine)
        .battlefield(P0, &[SWAMP])
        .battlefield(P1, &[GRIZZLY_BEARS, DOKUCHI_SILENCER])
        .build()
}

/// Go-Shintai of Hidden Cruelty: deathtouch, and at the end step you may
/// pay {1}; when you do, destroy a creature with toughness X or less, X being
/// the Shrines you control (just itself: 1).
#[test]
fn go_shintai_of_hidden_cruelty_destroys_a_creature_with_toughness_up_to_shrines() {
    let s = hidden_cruelty_position(&[GO_SHINTAI_OF_HIDDEN_CRUELTY]);
    let shintai = s
        .find_on_battlefield(P0, &GO_SHINTAI_OF_HIDDEN_CRUELTY)
        .unwrap();
    assert!(s.has_keyword(shintai, Keyword::Deathtouch));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let silencer = s.find_on_battlefield(P1, &DOKUCHI_SILENCER).unwrap();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::tap(&[swamp])));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // The 2/2 is too big for X = 1.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(silencer)]));
    assert!(s.find_in_graveyard(P1, &DOKUCHI_SILENCER).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// With a second Shrine, X is 2 and the 2/2 is a legal target; declining
/// the payment does nothing.
#[test]
fn go_shintai_of_hidden_cruelty_counts_every_shrine_and_may_decline() {
    let s = hidden_cruelty_position(&[GO_SHINTAI_OF_HIDDEN_CRUELTY, SANCTUM_OF_STONE_FANGS]);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let after = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let paid = pay(&resolve_top(&after), P0, Some(Payment::tap(&[swamp])));
    let paid = resolve_top(&choose_targets(&paid, P0, vec![Target::Object(bears)]));
    assert!(paid.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());

    let declined = pay(&resolve_top(&after), P0, None);
    assert!(declined.pending.is_none());
    assert!(declined.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

// ----- Hidetsugu, Devouring Chaos ---------------------------------------------

/// Hidetsugu: {B}, sacrifice a creature: scry 2.
#[test]
fn hidetsugu_sacrifices_a_creature_to_scry() {
    let s = Scenario::new()
        .battlefield(P0, &[HIDETSUGU_DEVOURING_CHAOS, BEAR_CUB])
        .library(P0, &[MOUNTAIN, FOREST, SWAMP])
        .mana(P0, ManaType::Black, 1)
        .build();
    let hidetsugu = s
        .find_on_battlefield(P0, &HIDETSUGU_DEVOURING_CHAOS)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, hidetsugu, "Scry 2");
    let s = activate(
        &s,
        P0,
        hidetsugu,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(cub)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let s = keep_all(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

fn hidetsugu_exile_position(top: OracleId) -> GameState {
    Scenario::new()
        .battlefield(P0, &[HIDETSUGU_DEVOURING_CHAOS])
        .library(P0, &[top, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build()
}

/// Hidetsugu: exiling a nonland card deals damage equal to its mana value
/// to any target (Grizzly Bears: 2), and the card may be played this turn.
#[test]
fn hidetsugu_deals_damage_equal_to_the_exiled_nonland_cards_mana_value() {
    let s = hidetsugu_exile_position(GRIZZLY_BEARS);
    let hidetsugu = s
        .find_on_battlefield(P0, &HIDETSUGU_DEVOURING_CHAOS)
        .unwrap();
    let index = ability_index(&s, hidetsugu, "Exile the top card");
    let s = activate(&s, P0, hidetsugu, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
    );
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18);
}

/// Hidetsugu: a land exiled this way is no nonland card, so no damage.
#[test]
fn hidetsugu_deals_no_damage_for_an_exiled_land() {
    let s = hidetsugu_exile_position(MOUNTAIN);
    let hidetsugu = s
        .find_on_battlefield(P0, &HIDETSUGU_DEVOURING_CHAOS)
        .unwrap();
    let index = ability_index(&s, hidetsugu, "Exile the top card");
    let s = resolve_top(&activate(&s, P0, hidetsugu, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Mountain")
    );
}

// ----- Invoke Despair ---------------------------------------------------------

fn invoke_despair(opponent: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P1, opponent)
        .hand(P0, &[INVOKE_DESPAIR])
        .library(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .mana(P0, ManaType::Black, 5)
        .build();
    resolve_top(&cast(
        &s,
        P0,
        &INVOKE_DESPAIR,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ))
}

/// Invoke Despair: an opponent with a creature, an enchantment and a
/// planeswalker sacrifices all three and loses nothing.
#[test]
fn invoke_despair_makes_the_opponent_sacrifice_each_type() {
    let s = invoke_despair(&[HILL_GIANT, GLORIOUS_ANTHEM, CHANDRA_NALAAR]);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P1, &GLORIOUS_ANTHEM).is_some());
    assert!(s.find_in_graveyard(P1, &CHANDRA_NALAAR).is_some());
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Invoke Despair: each type they can't sacrifice costs 2 life and draws
/// you a card.
#[test]
fn invoke_despair_drains_and_draws_for_each_missing_type() {
    let s = invoke_despair(&[]);
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(s.player(P0).hand.len(), 3);
    let s = invoke_despair(&[HILL_GIANT]);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = invoke_despair(&[GLORIOUS_ANTHEM, CHANDRA_NALAAR]);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P1, &GLORIOUS_ANTHEM).is_some());
}

// ----- Junji, the Midnight Sky ------------------------------------------------

/// Kills P0's Junji with Assassin's Ink and leaves the death trigger's mode
/// to choose.
fn junji_dies(graveyard: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[JUNJI_THE_MIDNIGHT_SKY])
        .graveyard(P1, graveyard)
        .hand(P0, &[ASSASSINS_INK])
        .hand(P1, &[MOUNTAIN, MOUNTAIN, FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let junji = s.find_on_battlefield(P0, &JUNJI_THE_MIDNIGHT_SKY).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ASSASSINS_INK,
        vec![Target::Object(junji)],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    s
}

/// Junji, first mode: each opponent discards two cards and loses 2 life.
#[test]
fn junji_first_mode_makes_each_opponent_discard_two_and_lose_two() {
    let s = junji_dies(&[]);
    let s = resolve_top(&option(&s, P0, 0));
    let s = if s.pending.is_some() {
        let hand = s.player(P1).hand.clone();
        choose(&s, P1, hand[..2].to_vec())
    } else {
        s
    };
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).life, 18);
}

/// Junji, second mode: reanimates a non-Dragon creature card from any
/// graveyard under your control and costs you 2 life; a Dragon (Junji
/// itself) isn't a legal target.
#[test]
fn junji_second_mode_reanimates_a_non_dragon_and_costs_two_life() {
    let s = junji_dies(&[HILL_GIANT, GLORIOUS_ANTHEM]);
    let s = option(&s, P0, 1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let junji_card = s.find_in_graveyard(P0, &JUNJI_THE_MIDNIGHT_SKY).unwrap();
    let anthem = s.find_in_graveyard(P1, &GLORIOUS_ANTHEM).unwrap();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    for bad in [junji_card, anthem] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).life, 18);
}

// ----- Kami of Restless Shadows -----------------------------------------------

fn kami_of_restless_shadows_enters() -> GameState {
    let s = Scenario::new()
        .graveyard(P0, &[INKRISE_INFILTRATOR, GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[KAMI_OF_RESTLESS_SHADOWS])
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KAMI_OF_RESTLESS_SHADOWS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    s
}

/// Kami of Restless Shadows, first mode: return up to one Ninja or Rogue
/// creature card (not another kind of creature) to your hand.
#[test]
fn kami_of_restless_shadows_returns_a_ninja_or_rogue_card() {
    let s = kami_of_restless_shadows_enters();
    let s = option(&s, P0, 0);
    let ninja = s.find_in_graveyard(P0, &INKRISE_INFILTRATOR).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ninja)]));
    assert!(s.find_in_hand(P0, &INKRISE_INFILTRATOR).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Kami of Restless Shadows, second mode: put a creature card from your
/// graveyard on top of your library.
#[test]
fn kami_of_restless_shadows_puts_a_creature_card_on_top_of_your_library() {
    let s = kami_of_restless_shadows_enters();
    let s = option(&s, P0, 1);
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let top = *s.player(P0).library.first().unwrap();
    assert_eq!(s.object(top).unwrap().card.name, "Hill Giant");
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_none());
}

// ----- Life of Toshiro Umezawa // Memory of Toshiro ---------------------------

/// Casts Life of Toshiro Umezawa with a Bear Cub on the table; chapter I
/// asks for its mode.
fn life_of_toshiro_chapter_one() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[LIFE_OF_TOSHIRO_UMEZAWA_MEMORY_OF_TOSHIRO])
        .mana(P0, ManaType::Black, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIFE_OF_TOSHIRO_UMEZAWA_MEMORY_OF_TOSHIRO,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    (s, cub)
}

/// Chapter I, first mode: target creature gets +2/+2.
#[test]
fn life_of_toshiro_umezawa_chapter_one_pumps() {
    let (s, cub) = life_of_toshiro_chapter_one();
    let (p, t) = (s.power(cub).unwrap(), s.toughness(cub).unwrap());
    let s = option(&s, P0, 0);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(p + 2), Some(t + 2)));
}

/// Chapter I, second mode: target creature gets -1/-1.
#[test]
fn life_of_toshiro_umezawa_chapter_one_shrinks() {
    let (s, cub) = life_of_toshiro_chapter_one();
    let (p, t) = (s.power(cub).unwrap(), s.toughness(cub).unwrap());
    let s = option(&s, P0, 1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(p - 1), Some(t - 1)));
}

/// Chapter I, third mode: you gain 2 life.
#[test]
fn life_of_toshiro_umezawa_chapter_one_gains_life() {
    let (s, _) = life_of_toshiro_chapter_one();
    let s = resolve_top(&option(&s, P0, 2));
    assert_eq!(s.player(P0).life, 22);
}

/// Chapter II is the same modal ability on the next lore counter.
#[test]
fn life_of_toshiro_umezawa_chapter_two_is_modal_too() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[LIFE_OF_TOSHIRO_UMEZAWA_MEMORY_OF_TOSHIRO])
        .library(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .build();
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let s = resolve_top(&option(&s, P0, 2));
    assert_eq!(s.player(P0).life, 22);
}

/// Chapter III: exiled and returned transformed as Memory of Toshiro, a 2/3
/// enchantment creature.
#[test]
fn life_of_toshiro_umezawa_becomes_memory_of_toshiro() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[LIFE_OF_TOSHIRO_UMEZAWA_MEMORY_OF_TOSHIRO])
        .counters(
            P0,
            &LIFE_OF_TOSHIRO_UMEZAWA_MEMORY_OF_TOSHIRO,
            CounterKind::lore(),
            1,
        )
        .library(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let memory = s
        .find_on_battlefield(P0, &LIFE_OF_TOSHIRO_UMEZAWA_MEMORY_OF_TOSHIRO)
        .unwrap();
    assert_eq!(face_name(&s, memory), "Memory of Toshiro");
    assert!(s.is_creature(memory));
    assert_eq!((s.power(memory), s.toughness(memory)), (Some(2), Some(3)));
    assert_eq!(
        s.characteristics(memory).unwrap().colors,
        vec![Color::Black]
    );
}

/// Memory of Toshiro: {T}, pay 1 life: add {B}, spendable only on an
/// instant or sorcery spell.
#[test]
fn memory_of_toshiro_adds_black_only_for_instants_and_sorceries() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[LIFE_OF_TOSHIRO_UMEZAWA_MEMORY_OF_TOSHIRO])
        .hand(P0, &[KAITOS_PURSUIT, BEAR_CUB])
        .build();
    let memory = s
        .find_on_battlefield(P0, &LIFE_OF_TOSHIRO_UMEZAWA_MEMORY_OF_TOSHIRO)
        .unwrap();
    let s = activate_for_mana(&s, P0, memory, 0, Payment::default(), ManaType::Black).unwrap();
    assert_eq!(s.player(P0).life, 19);
    assert!(s.object(memory).unwrap().tapped);
    let units = &s.player(P0).mana_pool.units;
    assert_eq!(units[0].kind, ManaType::Black);
    assert!(units[0].restriction.is_some());
    let s = Scenario::new().mana(P0, ManaType::Colorless, 2).add_to(&s);
    assert!(
        try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err(),
        "not for a creature spell"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &KAITOS_PURSUIT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

// ----- The Long Reach of Night // Animus of Night's Reach ---------------------

/// Casts The Long Reach of Night against P1, who has `hand` and a Hill
/// Giant; chapter I has the opponent decide.
fn long_reach_chapter_one(hand: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[THE_LONG_REACH_OF_NIGHT_ANIMUS_OF_NIGHTS_REACH])
        .hand(P1, hand)
        .mana(P0, ManaType::Black, 4)
        .build();
    resolve_top(&cast(
        &s,
        P0,
        &THE_LONG_REACH_OF_NIGHT_ANIMUS_OF_NIGHTS_REACH,
        vec![],
        Payment::from_pool(),
    ))
}

/// Chapter I: the opponent may discard a card to keep their creature.
#[test]
fn the_long_reach_of_night_lets_the_opponent_discard_instead_of_sacrificing() {
    let s = long_reach_chapter_one(&[MOUNTAIN, FOREST]);
    let s = resolve_top(&s);
    let mountain = s.find_in_hand(P1, &MOUNTAIN).unwrap();
    let s = choose(&s, P1, vec![mountain]);
    assert!(s.find_in_graveyard(P1, &MOUNTAIN).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Chapter I: declining the discard sacrifices a creature.
#[test]
fn the_long_reach_of_night_sacrifices_a_creature_if_they_decline() {
    let s = long_reach_chapter_one(&[MOUNTAIN, FOREST]);
    let s = resolve_top(&s);
    let s = choose(&s, P1, vec![]);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Chapter I: with no card to discard, they must sacrifice.
#[test]
fn the_long_reach_of_night_sacrifices_when_there_is_nothing_to_discard() {
    let s = long_reach_chapter_one(&[]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Chapter III: becomes Animus of Night's Reach, a 0/4 menace Spirit.
#[test]
fn the_long_reach_of_night_becomes_animus_of_nights_reach() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_LONG_REACH_OF_NIGHT_ANIMUS_OF_NIGHTS_REACH])
        .counters(
            P0,
            &THE_LONG_REACH_OF_NIGHT_ANIMUS_OF_NIGHTS_REACH,
            CounterKind::lore(),
            1,
        )
        .library(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let animus = s
        .find_on_battlefield(P0, &THE_LONG_REACH_OF_NIGHT_ANIMUS_OF_NIGHTS_REACH)
        .unwrap();
    assert_eq!(face_name(&s, animus), "Animus of Night's Reach");
    assert!(s.has_keyword(animus, Keyword::Menace));
    assert_eq!((s.power(animus), s.toughness(animus)), (Some(0), Some(4)));
}

/// Animus of Night's Reach: attacking, it gets +X/+0 for the creature cards
/// in the defending player's graveyard (not yours, not other cards).
#[test]
fn animus_of_nights_reach_counts_the_defenders_creature_cards() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[THE_LONG_REACH_OF_NIGHT_ANIMUS_OF_NIGHTS_REACH])
        .graveyard(P0, &[HILL_GIANT])
        .graveyard(P1, &[GRIZZLY_BEARS, BEAR_CUB, GLORIOUS_ANTHEM])
        .build();
    let animus = s
        .find_on_battlefield(P0, &THE_LONG_REACH_OF_NIGHT_ANIMUS_OF_NIGHTS_REACH)
        .unwrap();
    assert_eq!(s.power(animus), Some(0));
    let s = hit_unblocked(&s, animus);
    assert_eq!(s.power(animus), Some(2));
    assert_eq!(s.player(P1).life, 18);
}

/// March of Wretched Sorrow: "deals X damage to target creature or
/// planeswalker and you gain X life", {2} less for each black card exiled
/// from hand.
#[test]
fn march_of_wretched_sorrow_deals_x_and_gains_x() {
    let s = Scenario::new()
        .hand(P0, &[MARCH_OF_WRETCHED_SORROW, VIRUS_BEETLE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let march = s.find_in_hand(P0, &MARCH_OF_WRETCHED_SORROW).unwrap();
    let beetle = s.find_in_hand(P0, &VIRUS_BEETLE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // {3}{B} less {2}.
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, march)
            .targets(vec![Target::Object(bears)])
            .x(3)
            .payment(Payment {
                additional: vec![AdditionalCost::Exile(beetle)],
                ..Payment::from_pool()
            })
            .build(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).life, 23);
    exiled(&s, &VIRUS_BEETLE);
}

// ----- Malicious Malfunction to You Are Already Dead --------

/// The attackers' step, blockers declared (none), with `hand` in P0's hand
/// and `swamps` untapped Swamps: ninjutsu can be activated now. `mine` are
/// P0's other permanents; the first of each id in `attackers` attacks.
fn ninjutsu_position(
    hand: OracleId,
    mine: &[OracleId],
    attackers: &[OracleId],
    swamps: usize,
) -> GameState {
    let mut battlefield = mine.to_vec();
    battlefield.extend(vec![SWAMP; swamps]);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &battlefield)
        .hand(P0, &[hand])
        .build();
    let attackers: Vec<ObjectId> = attackers
        .iter()
        .map(|a| s.find_on_battlefield(P0, a).unwrap())
        .collect();
    let s = attack(&s, P0, &attackers, P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    act(&s, GameAction::declare_blockers(P1, vec![]).build())
}

/// Activates ninjutsu for `ninja` from hand, returning `returned`.
fn ninjutsu(s: &GameState, ninja: &OracleId, returned: ObjectId) -> GameState {
    let card = s.find_in_hand(P0, ninja).unwrap();
    let index = ability_index(s, card, "Ninjutsu");
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = activate(
        s,
        P0,
        card,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Return(returned)],
            ..Payment::tap(&swamps)
        },
    )
    .unwrap();
    resolve_top(&s)
}

/// Malicious Malfunction: all creatures get -2/-2, and a creature that
/// would die this turn is exiled instead (also one that arrives later).
#[test]
fn malicious_malfunction_shrinks_and_exiles_dying_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MALICIOUS_MALFUNCTION, DOOM_BLADE])
        .mana(P0, ManaType::Black, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MALICIOUS_MALFUNCTION,
        vec![],
        Payment::from_pool(),
    ));
    // The 2/2 dies and is exiled; the 3/3 is a 1/1.
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
    exiled(&s, &BEAR_CUB);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(1)));
    // Still this turn: Doom Blade's victim is exiled too.
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_none());
    exiled(&s, &HILL_GIANT);
}

/// Malicious Malfunction: the exile replacement ends with the turn.
#[test]
fn malicious_malfunction_replacement_ends_at_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MALICIOUS_MALFUNCTION])
        .mana(P0, ManaType::Black, 3)
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .library(P1, &[MOUNTAIN, MOUNTAIN])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MALICIOUS_MALFUNCTION,
        vec![],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(3), Some(3)));
}

/// Mukotai Ambusher: ninjutsu {1}{B} puts it in tapped and attacking; it
/// has lifelink.
#[test]
fn mukotai_ambusher_ninjutsus_in_with_lifelink() {
    let s = ninjutsu_position(MUKOTAI_AMBUSHER, &[BEAR_CUB], &[BEAR_CUB], 2);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = ninjutsu(&s, &MUKOTAI_AMBUSHER, cub);
    let ambusher = s.find_on_battlefield(P0, &MUKOTAI_AMBUSHER).unwrap();
    assert_eq!(
        s.object(ambusher).unwrap().attacking,
        Some(AttackTarget::Player(P1))
    );
    assert!(s.has_keyword(ambusher, Keyword::Lifelink));
    let c = s.characteristics(ambusher).unwrap();
    assert!(c.types.contains(&CardType::Artifact) && c.has_subtype("Ninja"));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

/// Mukotai Soulripper's position: crewed by Grizzly Bears, attacking, its
/// trigger resolving (asking for the sacrifice).
fn soulripper_attacks() -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[MUKOTAI_SOULRIPPER, GRIZZLY_BEARS, SOL_RING])
        .build();
    let ripper = s.find_on_battlefield(P0, &MUKOTAI_SOULRIPPER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, ripper, "Crew");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ripper,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bears])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[ripper], P1);
    let s = resolve_top(&s);
    (s, ripper, ring)
}

/// Mukotai Soulripper: sacrificing another artifact gives it a +1/+1
/// counter and menace until end of turn.
#[test]
fn mukotai_soulripper_sacrifices_an_artifact_for_a_counter_and_menace() {
    let (s, ripper, ring) = soulripper_attacks();
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    // It can't sacrifice itself ("another").
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![ripper]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![ring]);
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert_eq!((s.power(ripper), s.toughness(ripper)), (Some(5), Some(4)));
    assert!(s.has_keyword(ripper, Keyword::Menace));
}

/// Mukotai Soulripper: it may sacrifice a creature too, or decline.
#[test]
fn mukotai_soulripper_may_sacrifice_a_creature_or_decline() {
    let (s, ripper, _) = soulripper_attacks();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let sacrificed = choose(&s, P0, vec![bears]);
    assert!(sacrificed.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(sacrificed.power(ripper), Some(5));
    let declined = choose(&s, P0, vec![]);
    assert_eq!(
        (declined.power(ripper), declined.toughness(ripper)),
        (Some(4), Some(3))
    );
    assert!(!declined.has_keyword(ripper, Keyword::Menace));
    assert!(declined.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Nashi, Moon Sage's Scion: combat damage exiles the top card of each
/// library; one of them may be played, a spell for life equal to its mana
/// value.
#[test]
fn nashi_exiles_both_top_cards_and_lets_you_play_one_for_life() {
    let s = Scenario::new()
        .battlefield(P0, &[NASHI_MOON_SAGES_SCION])
        .library(P0, &[SHOCK, FOREST])
        .library(P1, &[MOUNTAIN, FOREST])
        .build();
    let nashi = s.find_on_battlefield(P0, &NASHI_MOON_SAGES_SCION).unwrap();
    let s = resolve_top(&hit_unblocked(&s, nashi));
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P1).library.len(), 1);
    let shock = exiled(&s, &SHOCK);
    let mountain = exiled(&s, &MOUNTAIN);
    // 3 combat damage was dealt; Shock (mana value 1) costs 1 life.
    let life = Payment {
        alternative: Some(AlternativeCost::LifeEqualToManaValue),
        ..Payment::default()
    };
    assert!(cast_from(&s, P0, shock, vec![Target::Player(P1)], Payment::default()).is_err());
    let cast = cast_from(&s, P0, shock, vec![Target::Player(P1)], life).unwrap();
    assert_eq!(cast.player(P0).life, 19);
    // "One of those cards": the land is then no longer playable.
    let cast = resolve_top(&cast);
    let cast = advance_until(&cast, |s| s.turn.step == Step::PostcombatMain);
    assert!(
        apply(
            &cast,
            GameAction::play_land(P0, mountain).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // Instead playing the land (an opponent's card) uses the permission up.
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let played = act(&s, GameAction::play_land(P0, mountain).build());
    assert!(played.find_on_battlefield(P0, &MOUNTAIN).is_some());
    let shock = exiled(&played, &SHOCK);
    assert!(
        cast_from(
            &played,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment {
                alternative: Some(AlternativeCost::LifeEqualToManaValue),
                ..Payment::default()
            }
        )
        .is_err()
    );
}

/// Nashi, Moon Sage's Scion: ninjutsu {3}{B}.
#[test]
fn nashi_ninjutsus_in() {
    let s = ninjutsu_position(NASHI_MOON_SAGES_SCION, &[BEAR_CUB], &[BEAR_CUB], 4);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = ninjutsu(&s, &NASHI_MOON_SAGES_SCION, cub);
    let nashi = s.find_on_battlefield(P0, &NASHI_MOON_SAGES_SCION).unwrap();
    assert!(s.object(nashi).unwrap().attacking.is_some());
    assert!(s.object(nashi).unwrap().tapped);
}

/// Nezumi Bladeblesser: deathtouch with an artifact, menace with an
/// enchantment, each independently.
#[test]
fn nezumi_bladeblesser_gets_deathtouch_and_menace_from_artifacts_and_enchantments() {
    let check = |mine: &[OracleId]| {
        let mut all = vec![NEZUMI_BLADEBLESSER];
        all.extend_from_slice(mine);
        let s = Scenario::new().battlefield(P0, &all).build();
        let id = s.find_on_battlefield(P0, &NEZUMI_BLADEBLESSER).unwrap();
        (
            s.has_keyword(id, Keyword::Deathtouch),
            s.has_keyword(id, Keyword::Menace),
        )
    };
    assert_eq!(check(&[]), (false, false));
    assert_eq!(check(&[SOL_RING]), (true, false));
    assert_eq!(check(&[PROPAGANDA]), (false, true));
    assert_eq!(check(&[SOL_RING, PROPAGANDA]), (true, true));
    // Only the ones you control count.
    let s = Scenario::new()
        .battlefield(P0, &[NEZUMI_BLADEBLESSER])
        .battlefield(P1, &[SOL_RING])
        .build();
    let id = s.find_on_battlefield(P0, &NEZUMI_BLADEBLESSER).unwrap();
    assert!(!s.has_keyword(id, Keyword::Deathtouch));
}

/// Nezumi Prowler: ninjutsu {1}{B}; when it enters, a creature you control
/// gains deathtouch and lifelink until end of turn.
#[test]
fn nezumi_prowler_gives_a_creature_deathtouch_and_lifelink() {
    let s = ninjutsu_position(
        NEZUMI_PROWLER,
        &[BEAR_CUB, GRIZZLY_BEARS],
        &[BEAR_CUB, GRIZZLY_BEARS],
        2,
    );
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = ninjutsu(&s, &NEZUMI_PROWLER, cub);
    let prowler = s.find_on_battlefield(P0, &NEZUMI_PROWLER).unwrap();
    assert!(s.object(prowler).unwrap().attacking.is_some());
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    assert!(!s.has_keyword(prowler, Keyword::Deathtouch));
}

/// Nezumi Prowler: only a creature you control is a legal target.
#[test]
fn nezumi_prowler_cannot_target_an_opponents_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, SWAMP, SWAMP])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[NEZUMI_PROWLER])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = ninjutsu(&s, &NEZUMI_PROWLER, cub);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Okiba Reckoner Raid // Nezumi Road Captain -----------------------------

/// Okiba Reckoner Raid, chapter I: each opponent loses 1 life and you gain
/// 1 life.
#[test]
fn okiba_reckoner_raid_chapter_one_drains() {
    let s = Scenario::new()
        .hand(P0, &[OKIBA_RECKONER_RAID_NEZUMI_ROAD_CAPTAIN])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OKIBA_RECKONER_RAID_NEZUMI_ROAD_CAPTAIN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
}

/// Okiba Reckoner Raid, chapter II drains too; chapter III transforms it
/// into Nezumi Road Captain, a 2/2 with menace that gives your Vehicles
/// menace.
#[test]
fn okiba_reckoner_raid_becomes_nezumi_road_captain() {
    let position = |lore: u32| {
        Scenario::new()
            .step(Step::Draw)
            .battlefield(
                P0,
                &[OKIBA_RECKONER_RAID_NEZUMI_ROAD_CAPTAIN, MUKOTAI_SOULRIPPER],
            )
            .battlefield(P1, &[MUKOTAI_SOULRIPPER])
            .counters(
                P0,
                &OKIBA_RECKONER_RAID_NEZUMI_ROAD_CAPTAIN,
                CounterKind::lore(),
                lore,
            )
            .library(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .build()
    };
    let s = resolve_top(&advance_until(&position(0), |s| !s.stack.is_empty()));
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));

    let s = resolve_top(&advance_until(&position(1), |s| !s.stack.is_empty()));
    let captain = s
        .find_on_battlefield(P0, &OKIBA_RECKONER_RAID_NEZUMI_ROAD_CAPTAIN)
        .unwrap();
    assert_eq!(face_name(&s, captain), "Nezumi Road Captain");
    assert!(s.is_creature(captain));
    assert_eq!((s.power(captain), s.toughness(captain)), (Some(2), Some(2)));
    assert!(s.has_keyword(captain, Keyword::Menace));
    let mine = s.find_on_battlefield(P0, &MUKOTAI_SOULRIPPER).unwrap();
    let theirs = s.find_on_battlefield(P1, &MUKOTAI_SOULRIPPER).unwrap();
    assert!(s.has_keyword(mine, Keyword::Menace));
    assert!(!s.has_keyword(theirs, Keyword::Menace));
}

// ----- Tribute to Horobi // Echo of Death's Wail ------------------------------

fn rat_tokens(s: &GameState, player: PlayerId) -> usize {
    s.find_all_on_battlefield(player, &mtg_engine::cards::token_ids::RAT_ROGUE)
        .len()
}

/// Tribute to Horobi, chapters I and II: each opponent creates a 1/1 Rat
/// Rogue (you don't).
#[test]
fn tribute_to_horobi_gives_each_opponent_a_rat_rogue() {
    let s = Scenario::new()
        .hand(P0, &[TRIBUTE_TO_HOROBI_ECHO_OF_DEATHS_WAIL])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRIBUTE_TO_HOROBI_ECHO_OF_DEATHS_WAIL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!((rat_tokens(&s, P1), rat_tokens(&s, P0)), (1, 0));

    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[TRIBUTE_TO_HOROBI_ECHO_OF_DEATHS_WAIL])
        .library(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!((rat_tokens(&s, P1), rat_tokens(&s, P0)), (1, 0));
}

/// Echo of Death's Wail's position: chapter III has just resolved, with
/// Rat tokens on both sides, a Rat card and a non-Rat token around.
fn echo_of_deaths_wail_enters() -> GameState {
    let rat =
        || mtg_engine::cards::tokens::token(&mtg_engine::cards::token_ids::RAT_ROGUE).unwrap();
    let treasure =
        mtg_engine::cards::tokens::token(&mtg_engine::cards::token_ids::TREASURE).unwrap();
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[TRIBUTE_TO_HOROBI_ECHO_OF_DEATHS_WAIL])
        .battlefield(P1, &[NEZUMI_BLADEBLESSER])
        .permanent(P1, rat())
        .permanent(P1, rat())
        .permanent(P0, rat())
        .permanent(P1, treasure)
        .counters(
            P0,
            &TRIBUTE_TO_HOROBI_ECHO_OF_DEATHS_WAIL,
            CounterKind::lore(),
            1,
        )
        .library(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .build();
    // Chapter III, then the enter trigger.
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    resolve_top(&s)
}

/// Echo of Death's Wail: a 3/3 flying, haste enchantment creature that
/// gains control of all Rat tokens (and only tokens) as it enters.
#[test]
fn echo_of_deaths_wail_steals_all_rat_tokens() {
    let s = echo_of_deaths_wail_enters();
    let echo = s
        .find_on_battlefield(P0, &TRIBUTE_TO_HOROBI_ECHO_OF_DEATHS_WAIL)
        .unwrap();
    assert_eq!(face_name(&s, echo), "Echo of Death's Wail");
    assert_eq!((s.power(echo), s.toughness(echo)), (Some(3), Some(3)));
    assert!(s.has_keyword(echo, Keyword::Flying) && s.has_keyword(echo, Keyword::Haste));
    assert_eq!((rat_tokens(&s, P0), rat_tokens(&s, P1)), (3, 0));
    // A Rat card isn't a token; a Treasure isn't a Rat.
    assert!(s.find_on_battlefield(P1, &NEZUMI_BLADEBLESSER).is_some());
    assert!(
        s.find_on_battlefield(P1, &mtg_engine::cards::token_ids::TREASURE)
            .is_some()
    );
}

/// Echo of Death's Wail: when it attacks, you may sacrifice another
/// creature; if you do, draw a card.
#[test]
fn echo_of_deaths_wail_sacrifices_a_creature_to_draw() {
    let s = echo_of_deaths_wail_enters();
    let echo = s
        .find_on_battlefield(P0, &TRIBUTE_TO_HOROBI_ECHO_OF_DEATHS_WAIL)
        .unwrap();
    let rat = s.find_all_on_battlefield(P0, &mtg_engine::cards::token_ids::RAT_ROGUE)[0];
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[echo], P1));
    let hand = s.player(P0).hand.len();
    // Not itself.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![echo]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let paid = choose(&s, P0, vec![rat]);
    assert_eq!(paid.player(P0).hand.len(), hand + 1);
    assert_eq!(rat_tokens(&paid, P0), 2);
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P0).hand.len(), hand);
    assert_eq!(rat_tokens(&declined, P0), 3);
}

// ----- Okiba Salvage ----------------------------------------------------------

fn okiba_salvage(mine: &[OracleId], graveyard: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, mine)
        .graveyard(P0, graveyard)
        .hand(P0, &[OKIBA_SALVAGE])
        .mana(P0, ManaType::Black, 5)
        .build();
    let target = s.player(P0).graveyard[0];
    resolve_top(&cast(
        &s,
        P0,
        &OKIBA_SALVAGE,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ))
}

/// Okiba Salvage: reanimates the creature, and puts two +1/+1 counters on
/// it only if you control an artifact and an enchantment.
#[test]
fn okiba_salvage_adds_counters_with_an_artifact_and_an_enchantment() {
    let s = okiba_salvage(&[SOL_RING, PROPAGANDA], &[GRIZZLY_BEARS]);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    for mine in [&[SOL_RING][..], &[PROPAGANDA][..], &[][..]] {
        let s = okiba_salvage(mine, &[GRIZZLY_BEARS]);
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
    }
}

/// Okiba Salvage: a Vehicle card returns too; it is itself the artifact,
/// judged after it returns ("then").
#[test]
fn okiba_salvage_returns_a_vehicle_that_counts_as_the_artifact() {
    let s = okiba_salvage(&[PROPAGANDA], &[MUKOTAI_SOULRIPPER]);
    let ripper = s.find_on_battlefield(P0, &MUKOTAI_SOULRIPPER).unwrap();
    assert_eq!(s.characteristics(ripper).unwrap().power, Some(6));
    assert_eq!(s.characteristics(ripper).unwrap().toughness, Some(5));
}

/// Okiba Salvage: only a creature or Vehicle card from your own graveyard.
#[test]
fn okiba_salvage_targets_only_your_creature_or_vehicle_cards() {
    let s = Scenario::new()
        .graveyard(P0, &[SOL_RING])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[OKIBA_SALVAGE])
        .mana(P0, ManaType::Black, 5)
        .build();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let theirs = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    for target in [ring, theirs] {
        assert!(
            try_cast(
                &s,
                P0,
                &OKIBA_SALVAGE,
                vec![Target::Object(target)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
}

// ----- Reckoner Shakedown -----------------------------------------------------

fn reckoner_shakedown(mine: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, mine)
        .hand(P1, &[MOUNTAIN, BEAR_CUB])
        .hand(P0, &[RECKONER_SHAKEDOWN])
        .mana(P0, ManaType::Black, 3)
        .build();
    resolve_top(&cast(
        &s,
        P0,
        &RECKONER_SHAKEDOWN,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ))
}

/// Reckoner Shakedown: you may choose a nonland card from their hand; that
/// player discards it, and no counters are put.
#[test]
fn reckoner_shakedown_discards_the_chosen_nonland_card() {
    let s = reckoner_shakedown(&[GRIZZLY_BEARS]);
    let cub = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let mountain = s.find_in_hand(P1, &MOUNTAIN).unwrap();
    // A land can't be chosen.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![mountain]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &MOUNTAIN).is_some());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.pending.is_none());
    assert_eq!(s.power(bears), Some(2));
}

/// Reckoner Shakedown: if you don't choose a card, put two +1/+1 counters
/// on a creature or Vehicle you control (a noncreature Vehicle too).
#[test]
fn reckoner_shakedown_puts_counters_if_you_choose_nothing() {
    let s = reckoner_shakedown(&[GRIZZLY_BEARS, MUKOTAI_SOULRIPPER]);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let ripper = s.find_on_battlefield(P0, &MUKOTAI_SOULRIPPER).unwrap();
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    let on_bears = choose(&s, P0, vec![bears]);
    assert_eq!(on_bears.power(bears), Some(4));
    let on_ripper = choose(&s, P0, vec![ripper]);
    assert_eq!(on_ripper.characteristics(ripper).unwrap().power, Some(6));
    assert_eq!(on_ripper.power(bears), Some(2));
}

/// Reckoner Shakedown: with only lands in their hand there is nothing to
/// choose, so the counters go on.
#[test]
fn reckoner_shakedown_with_only_lands_puts_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[MOUNTAIN])
        .hand(P0, &[RECKONER_SHAKEDOWN])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &RECKONER_SHAKEDOWN,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    if s.pending.is_some() {
        s = choose(&s, P0, vec![]);
    }
    if s.pending.is_some() {
        s = choose(&s, P0, vec![bears]);
    }
    assert_eq!(s.power(bears), Some(4));
    assert!(s.find_in_hand(P1, &MOUNTAIN).is_some());
}

// ----- Reckoner's Bargain -----------------------------------------------------

fn reckoners_bargain(sacrifice: &OracleId) -> Result<GameState, InvalidAction> {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, SOL_RING, SWAMP])
        .hand(P0, &[RECKONERS_BARGAIN])
        .mana(P0, ManaType::Black, 2)
        .library(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .build();
    let victim = s.find_on_battlefield(P0, sacrifice).unwrap();
    try_cast(
        &s,
        P0,
        &RECKONERS_BARGAIN,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(victim)],
            ..Payment::from_pool()
        },
    )
    .map(|s| resolve_top(&s))
}

/// Reckoner's Bargain: sacrifice a creature or artifact; gain life equal to
/// its mana value and draw two cards.
#[test]
fn reckoners_bargain_gains_life_equal_to_the_sacrificed_mana_value() {
    let s = reckoners_bargain(&HILL_GIANT).unwrap();
    assert_eq!(s.player(P0).life, 24);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    let s = reckoners_bargain(&SOL_RING).unwrap();
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Reckoner's Bargain: a land can't be sacrificed for it.
#[test]
fn reckoners_bargain_cannot_sacrifice_a_land() {
    assert!(reckoners_bargain(&SWAMP).is_err());
}

// ----- Return to Action -------------------------------------------------------

/// Return to Action: +1/+0, lifelink, and when the creature dies it comes
/// back tapped under its owner's control, until end of turn.
#[test]
fn return_to_action_pumps_and_returns_the_creature_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[RETURN_TO_ACTION, SHOCK])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RETURN_TO_ACTION,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(2)));
    assert!(s.has_keyword(cub, Keyword::Lifelink));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    // The return trigger.
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
    let back = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.object(back).unwrap().tapped);
    // A new object: the effects ended with the old one.
    assert_eq!(s.power(back), Some(2));
    assert!(!s.has_keyword(back, Keyword::Lifelink));
}

/// Return to Action on an opponent's creature: it returns under its owner's
/// control (and the owner is the opponent).
#[test]
fn return_to_action_returns_an_opponents_creature_to_its_owner() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[RETURN_TO_ACTION, DOOM_BLADE])
        .mana(P0, ManaType::Black, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RETURN_TO_ACTION,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(giant), Some(4));
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let back = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.object(back).unwrap().tapped);
}

// ----- Soul Transfer ----------------------------------------------------------

fn soul_transfer_position(mine: &[OracleId]) -> GameState {
    Scenario::new()
        .battlefield(P0, mine)
        .battlefield(P1, &[HILL_GIANT, CHANDRA_NALAAR])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SOUL_TRANSFER])
        .mana(P0, ManaType::Black, 3)
        .build()
}

/// Soul Transfer: the first mode exiles a creature or planeswalker.
#[test]
fn soul_transfer_exiles_a_creature_or_planeswalker() {
    for victim in [HILL_GIANT, CHANDRA_NALAAR] {
        let s = soul_transfer_position(&[]);
        let target = s.find_on_battlefield(P1, &victim).unwrap();
        let s = resolve_top(&cast_mode(
            &s,
            P0,
            &SOUL_TRANSFER,
            vec![Target::Object(target)],
            Payment::from_pool(),
            Some(0),
        ));
        assert!(s.find_on_battlefield(P1, &victim).is_none());
        exiled(&s, &victim);
        assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    }
}

/// Soul Transfer: the second mode returns a creature card from your
/// graveyard to your hand.
#[test]
fn soul_transfer_returns_a_creature_card_to_hand() {
    let s = soul_transfer_position(&[]);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &SOUL_TRANSFER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Soul Transfer: with an artifact and an enchantment as you cast it, you
/// may choose both modes; with only one of them, you may not.
#[test]
fn soul_transfer_chooses_both_only_with_an_artifact_and_an_enchantment() {
    let both = |mine: &[OracleId]| {
        let s = soul_transfer_position(mine);
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
        let card = s.find_in_hand(P0, &SOUL_TRANSFER).unwrap();
        apply(
            &s,
            GameAction::cast(P0, card)
                .modes(vec![0, 1])
                .targets(vec![Target::Object(giant), Target::Object(bears)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(both(&[]).is_err());
    assert!(both(&[SOL_RING]).is_err());
    assert!(both(&[PROPAGANDA]).is_err());
    let s = resolve_top(&both(&[SOL_RING, PROPAGANDA]).unwrap());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Soul Transfer: the second mode takes only creature or planeswalker cards
/// of yours.
#[test]
fn soul_transfer_second_mode_needs_your_creature_or_planeswalker_card() {
    let s = Scenario::new()
        .graveyard(P0, &[SOL_RING])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SOUL_TRANSFER])
        .mana(P0, ManaType::Black, 3)
        .build();
    for target in [
        s.find_in_graveyard(P0, &SOL_RING).unwrap(),
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap(),
    ] {
        assert!(
            try_cast(
                &s,
                P0,
                &SOUL_TRANSFER,
                vec![Target::Object(target)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
}

// ----- Tatsunari, Toad Rider --------------------------------------------------

fn tatsunari_position(opponent: &[OracleId]) -> GameState {
    Scenario::new()
        .battlefield(P0, &[TATSUNARI_TOAD_RIDER])
        .battlefield(P1, &[HILL_GIANT])
        .battlefield(P1, opponent)
        .hand(P0, &[PACIFISM, PACIFISM, SHOCK])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .build()
}

fn keimis(s: &GameState, player: PlayerId) -> usize {
    s.find_all_on_battlefield(player, &mtg_engine::cards::token_ids::KEIMI)
        .len()
}

/// Tatsunari: an enchantment spell makes Keimi if you don't control one; a
/// second enchantment spell then drains instead (Keimi's own trigger).
#[test]
fn tatsunari_makes_keimi_once_and_keimi_drains() {
    let s = tatsunari_position(&[]);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &PACIFISM,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the spell and Tatsunari's trigger");
    let s = resolve_top(&s);
    assert_eq!(keimis(&s, P0), 1);
    let keimi = s
        .find_on_battlefield(P0, &mtg_engine::cards::token_ids::KEIMI)
        .unwrap();
    assert_eq!((s.power(keimi), s.toughness(keimi)), (Some(3), Some(3)));
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));

    // Keimi is there: only Keimi's trigger goes on the stack.
    let s = cast(
        &s,
        P0,
        &PACIFISM,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(keimis(&s, P0), 1);
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
}

/// Tatsunari: a noncreature, nonenchantment spell doesn't trigger it, and an
/// opponent's Keimi doesn't stop you making yours.
#[test]
fn tatsunari_needs_an_enchantment_spell_and_no_keimi_of_yours() {
    let s = tatsunari_position(&[]);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);

    let keimi = mtg_engine::cards::tokens::token(&mtg_engine::cards::token_ids::KEIMI).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[TATSUNARI_TOAD_RIDER])
        .battlefield(P1, &[HILL_GIANT])
        .permanent(P1, keimi)
        .hand(P0, &[PACIFISM])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PACIFISM,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!((keimis(&s, P0), keimis(&s, P1)), (1, 1));
}

/// Tatsunari: {1}{G/U} makes it and a target Frog you control unblockable
/// except by creatures with flying or reach.
#[test]
fn tatsunari_and_a_frog_cant_be_blocked_except_by_flying_or_reach() {
    let keimi = mtg_engine::cards::tokens::token(&mtg_engine::cards::token_ids::KEIMI).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[TATSUNARI_TOAD_RIDER])
        .permanent(P0, keimi)
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let tatsunari = s.find_on_battlefield(P0, &TATSUNARI_TOAD_RIDER).unwrap();
    let keimi = s
        .find_on_battlefield(P0, &mtg_engine::cards::token_ids::KEIMI)
        .unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // Only a Frog is a legal target (Tatsunari isn't one).
    let i = ability_index(&s, tatsunari, "can't be blocked");
    assert!(
        activate(
            &s,
            P0,
            tatsunari,
            i,
            vec![Target::Object(tatsunari)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tatsunari,
            i,
            vec![Target::Object(keimi)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[tatsunari, keimi], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    for attacker in [tatsunari, keimi] {
        assert!(
            apply(
                &s,
                GameAction::declare_blockers(
                    P1,
                    vec![BlockDeclaration {
                        blocker: giant,
                        attacker
                    }]
                )
                .build(),
                &ApplyFlags::NONE
            )
            .is_err()
        );
        assert!(
            apply(
                &s,
                GameAction::declare_blockers(
                    P1,
                    vec![BlockDeclaration {
                        blocker: angel,
                        attacker
                    }]
                )
                .build(),
                &ApplyFlags::NONE
            )
            .is_ok()
        );
    }
}

// ----- Twisted Embrace --------------------------------------------------------

fn twisted_embrace_position() -> GameState {
    Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SOL_RING])
        .battlefield(P1, &[HILL_GIANT, CHANDRA_NALAAR, GRIZZLY_BEARS])
        .hand(P0, &[TWISTED_EMBRACE])
        .mana(P0, ManaType::Black, 4)
        .build()
}

/// Twisted Embrace on a creature: it destroys a creature or planeswalker an
/// opponent controls, and the enchanted creature gets +1/+1.
#[test]
fn twisted_embrace_destroys_and_pumps_a_creature() {
    let s = twisted_embrace_position();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TWISTED_EMBRACE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // Neither your own creature nor an opponent's land-less nothing.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
}

/// Twisted Embrace on an artifact: the trigger can take a planeswalker, and
/// the artifact (not a creature) gets no bonus.
#[test]
fn twisted_embrace_on_an_artifact_destroys_a_planeswalker_without_a_bonus() {
    let s = twisted_embrace_position();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let chandra = s.find_on_battlefield(P1, &CHANDRA_NALAAR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TWISTED_EMBRACE,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(chandra)]));
    assert!(s.find_in_graveyard(P1, &CHANDRA_NALAAR).is_some());
    assert_eq!(s.power(ring), None);
}

/// Twisted Embrace enchants only an artifact or creature you control.
#[test]
fn twisted_embrace_enchants_only_your_artifacts_and_creatures() {
    let s = twisted_embrace_position();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TWISTED_EMBRACE,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Undercity Scrounger ----------------------------------------------------

/// Undercity Scrounger: {T}: create a Treasure, only if a creature died this
/// turn.
#[test]
fn undercity_scrounger_makes_a_treasure_only_after_a_creature_died() {
    let position = |died: bool| {
        Scenario::new()
            .battlefield(P0, &[UNDERCITY_SCROUNGER])
            .creature_died_this_turn(died)
            .build()
    };
    let s = position(false);
    let scrounger = s.find_on_battlefield(P0, &UNDERCITY_SCROUNGER).unwrap();
    let i = ability_index(&s, scrounger, "Treasure");
    assert!(activate(&s, P0, scrounger, i, vec![], Payment::default()).is_err());

    let s = position(true);
    let scrounger = s.find_on_battlefield(P0, &UNDERCITY_SCROUNGER).unwrap();
    let s = resolve_top(&activate(&s, P0, scrounger, i, vec![], Payment::default()).unwrap());
    assert!(s.object(scrounger).unwrap().tapped);
    assert!(
        s.find_on_battlefield(P0, &mtg_engine::cards::token_ids::TREASURE)
            .is_some()
    );
}

// ----- Unforgiving One --------------------------------------------------------

fn unforgiving_one_attacks(counters_on: &[OracleId]) -> GameState {
    let mut s = Scenario::new()
        .battlefield(P0, &[UNFORGIVING_ONE, BEAR_CUB])
        .graveyard(P0, &[GRIZZLY_BEARS, ORNITHOPTER, SOL_RING])
        .graveyard(P1, &[HILL_GIANT]);
    for card in counters_on {
        s = s.counters(P0, card, CounterKind::PlusOnePlusOne, 1);
    }
    let s = s.build();
    let one = s.find_on_battlefield(P0, &UNFORGIVING_ONE).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, &[one], P1)
}

fn try_target(s: &GameState, target: ObjectId) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(target)],
        },
        &ApplyFlags::NONE,
    )
}

/// Unforgiving One: the mana value limit is the number of modified
/// creatures you control: none modified, only a mana value 0 card.
#[test]
fn unforgiving_one_with_no_modified_creatures_returns_only_mana_value_zero() {
    let s = unforgiving_one_attacks(&[]);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let theirs = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let ornithopter = s.find_in_graveyard(P0, &ORNITHOPTER).unwrap();
    for illegal in [bears, ring, theirs] {
        assert!(try_target(&s, illegal).is_err());
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ornithopter)]));
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_some());
}

/// Unforgiving One: counters are modifications; two modified creatures
/// (itself included) allow a mana value 2 card.
#[test]
fn unforgiving_one_counts_modified_creatures_including_itself() {
    let s = unforgiving_one_attacks(&[BEAR_CUB]);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_target(&s, bears).is_err(),
        "one modified creature: mana value 1"
    );

    let s = unforgiving_one_attacks(&[BEAR_CUB, UNFORGIVING_ONE]);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
}

// ----- You Are Already Dead ---------------------------------------------------

/// You Are Already Dead: destroys a creature that was dealt damage this
/// turn and draws a card; an undamaged creature is no target.
#[test]
fn you_are_already_dead_destroys_a_damaged_creature_and_draws() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[YOU_ARE_ALREADY_DEAD, SHOCK])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &YOU_ARE_ALREADY_DEAD,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "not damaged yet"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(
        try_cast(
            &s,
            P0,
            &YOU_ARE_ALREADY_DEAD,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &YOU_ARE_ALREADY_DEAD,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).hand.len(), hand, "cast one, drew one");
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Lethal Exploit -----------------------------------------------------------

/// Lethal Exploit: -2/-2, and an additional -1/-1 for each modified creature
/// you controlled as you cast it — counted then, so the modified creature
/// dying in response still counts.
#[test]
fn lethal_exploit_counts_modified_creatures_as_it_was_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[COLOSSAL_DREADMAW])
        .hand(P0, &[LETHAL_EXPLOIT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let dreadmaw = s.find_on_battlefield(P1, &COLOSSAL_DREADMAW).unwrap();
    let s = cast(
        &s,
        P0,
        &LETHAL_EXPLOIT,
        vec![Target::Object(dreadmaw)],
        Payment::from_pool(),
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let s = resolve_top(&s);
    assert_eq!(
        (s.power(dreadmaw), s.toughness(dreadmaw)),
        (Some(6 - 3), Some(6 - 3))
    );
}

/// Lethal Exploit: with no modified creature, just -2/-2.
#[test]
fn lethal_exploit_without_modified_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LETHAL_EXPLOIT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LETHAL_EXPLOIT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(1)));
}

// ----- Each player sacrifices at once (rule 101.4) ------------------------------

/// P0's "Whenever one or more creatures die, you gain 1 life.": a group of
/// creatures dying at the same time is one event, so one life.
fn sweep_mourner() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-mourner"), "Mourner", "{0}").with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::dies(ObjectFilter::creature())),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever one or more creatures die, you gain 1 life."),
    )
}

/// Resolves the stack, answering each sacrifice with creatures first and
/// declining each payment.
fn sweep_drive(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..60 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice:
                    EffectChoice::Sacrifice {
                        count, candidates, ..
                    },
                ..
            }) => {
                let mut picks = candidates.clone();
                picks.sort_by_key(|id| !s.object(*id).is_some_and(|o| o.card.is_creature()));
                picks.truncate(count);
                choose(&s, player, picks)
            }
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::PayCost { .. },
                ..
            }) => pay(&s, player, None),
            Some(_) => break,
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Gravelighter (rule 101.4): each player's creature is sacrificed at the
/// same time: one event.
#[test]
fn gravelighter_sacrifices_are_one_event() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .permanent(P0, sweep_mourner())
        .hand(P0, &[GRAVELIGHTER])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRAVELIGHTER, vec![], Payment::from_pool()));
    let s = sweep_drive(&s);
    assert!(s.find_in_graveyard(P0, &GRAVELIGHTER).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).life, 21, "one event");
}
