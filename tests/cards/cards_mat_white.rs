//! Behaviour tests for the white March of the Machine: The Aftermath (MAT)
//! cards, each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The index of the mana ability Tazri gives `creature`.
fn granted_mana_ability(s: &GameState, creature: ObjectId) -> usize {
    s.abilities_of(creature)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .expect("Tazri's mana ability")
}

fn tap_for(s: &GameState, creature: ObjectId, mana: ManaType) -> Result<GameState, InvalidAction> {
    let ability = granted_mana_ability(s, creature);
    activate(
        s,
        P0,
        creature,
        ability,
        vec![],
        Payment {
            additional: vec![AdditionalCost::ManaCombination {
                source: creature,
                ability,
                mana: vec![mana],
            }],
            ..Payment::default()
        },
    )
}

/// Tazri, Stalwart Survivor: each creature you control has "{T}: Add one
/// mana of any of this creature's colors. Spend this mana only to activate
/// an ability of a creature. Activate only if this creature has another
/// activated ability."
#[test]
fn tazri_gives_creatures_with_activated_abilities_a_mana_ability() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                TAZRI_STALWART_SURVIVOR,
                CARRION_ANTS,
                GRIZZLY_BEARS,
                CLAY_STATUE,
            ],
        )
        .hand(P0, &[SHOCK])
        .build();
    let ants = s.find_on_battlefield(P0, &CARRION_ANTS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let statue = s.find_on_battlefield(P0, &CLAY_STATUE).unwrap();
    // No other activated ability: it can't be activated.
    assert!(tap_for(&s, bears, ManaType::Green).is_err());
    // Only the creature's own colors (Carrion Ants is black).
    assert!(tap_for(&s, ants, ManaType::Red).is_err());
    let tapped = tap_for(&s, ants, ManaType::Black).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Black), 1);
    // Spent only on a creature's ability: not on Shock, but on Clay
    // Statue's "{2}: Regenerate" with another mana.
    assert!(
        try_cast(
            &tapped,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let paid = Scenario::new()
        .mana(P0, ManaType::Colorless, 1)
        .add_to(&tapped);
    let regenerate = ability_index(&paid, statue, "Regenerate");
    let paid = activate(&paid, P0, statue, regenerate, vec![], Payment::from_pool()).unwrap();
    assert!(paid.player(P0).mana_pool.is_empty());
    // Rule 106.5: a colorless creature adds nothing.
    let statue_mana = tap_for(&s, statue, ManaType::White);
    assert!(statue_mana.is_err() || statue_mana.unwrap().player(P0).mana_pool.is_empty());
}

/// Tazri, Stalwart Survivor: "{W}{U}{B}{R}{G}, {T}: Mill five cards. Put
/// all creature cards with activated abilities that aren't mana abilities
/// from among the milled cards into your hand."
#[test]
fn tazri_mills_and_keeps_creatures_with_nonmana_activated_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[TAZRI_STALWART_SURVIVOR])
        .library(
            P0,
            &[
                CARRION_ANTS,
                LLANOWAR_ELVES,
                GRIZZLY_BEARS,
                SHIVAN_DRAGON,
                FOREST,
            ],
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let tazri = s.find_on_battlefield(P0, &TAZRI_STALWART_SURVIVOR).unwrap();
    let mill = ability_index(&s, tazri, "Mill five");
    let s = resolve_top(&activate(&s, P0, tazri, mill, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &CARRION_ANTS).is_some());
    assert!(s.find_in_hand(P0, &SHIVAN_DRAGON).is_some());
    assert!(
        s.find_in_graveyard(P0, &LLANOWAR_ELVES).is_some(),
        "only a mana ability"
    );
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some(), "not a creature");
}

/// Deification: "As this enchantment enters, choose a planeswalker type.",
/// "Planeswalkers you control of the chosen type have hexproof." and, while
/// you control a creature, damage that would remove all of such a
/// planeswalker's loyalty counters leaves one.
#[test]
fn deification_protects_planeswalkers_of_the_chosen_type() {
    let s = Scenario::new()
        .permanent(P0, test_jace())
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[DEIFICATION, LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &DEIFICATION, vec![], Payment::from_pool()));
    let s = name(&s, P0, "Jace");
    let jace = s.find_on_battlefield_named(P0, "Test Jace").unwrap();
    assert!(s.has_keyword(jace, Keyword::Hexproof));
    // An opponent's spell can't target it.
    let theirs = act(
        &Scenario::new().mana(P1, ManaType::Red, 1).add_to(&s),
        GameAction::pass(P0),
    );
    assert!(
        try_cast(
            &theirs,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(jace)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &theirs,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_ok(),
        "the opponent could cast it otherwise"
    );
    // Its controller's own Lightning Bolt may target it; 3 damage to a
    // 3-loyalty Jace leaves one counter while P0 controls a creature.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(jace)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(jace).unwrap().counter(&CounterKind::Loyalty), 1);
}

/// A plain 1/1 Human, for the cards that care about Humans.
fn test_human() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-human"),
        "Test Human",
        "{W}",
        &["Human"],
        1,
        1,
    )
}

/// Coppercoat Vanguard: "Each other Human you control gets +1/+0 and has
/// ward {1}."
#[test]
fn coppercoat_vanguard_gives_other_humans_plus_one_power_and_ward() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[COPPERCOAT_VANGUARD, GRIZZLY_BEARS])
        .permanent(P0, test_human())
        .permanent(P1, test_human())
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let vanguard = s.find_on_battlefield(P0, &COPPERCOAT_VANGUARD).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let human = s.find_on_battlefield_named(P0, "Test Human").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Test Human").unwrap();
    assert_eq!(s.power(human), Some(2), "another Human gets +1/+0");
    assert_eq!(s.power(vanguard), Some(2), "not itself");
    assert_eq!(s.power(bears), Some(2), "not a Human");
    assert_eq!(s.power(theirs), Some(1), "not one you control");
    // The Human has ward {1}: the opponent's Lightning Bolt is countered
    // unless they pay.
    let cast_bolt = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(human)],
        Payment::from_pool(),
    );
    let warded = resolve_top(&cast_bolt);
    let warded = pay(&warded, P1, None);
    assert!(
        warded.stack.is_empty(),
        "the bolt is countered: {:?}",
        warded.stack
    );
    assert!(warded.find_on_battlefield_named(P0, "Test Human").is_some());
    // The Vanguard itself has no ward: its Bolt just resolves.
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(vanguard)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &COPPERCOAT_VANGUARD).is_none());
}

/// Harnessed Snubhorn: "Whenever this creature deals combat damage to a
/// player, return target artifact or enchantment card from your graveyard
/// to the battlefield."
#[test]
fn harnessed_snubhorn_returns_an_artifact_or_enchantment_card() {
    let s = Scenario::new()
        .battlefield(P0, &[HARNESSED_SNUBHORN])
        .graveyard(P0, &[CLAY_STATUE, DEIFICATION, GRIZZLY_BEARS])
        .graveyard(P1, &[SPARK_RUPTURE])
        .build();
    let snubhorn = s.find_on_battlefield(P0, &HARNESSED_SNUBHORN).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[snubhorn], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let statue = s.find_in_graveyard(P0, &CLAY_STATUE).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_in_graveyard(P1, &SPARK_RUPTURE).unwrap();
    // Not a creature card, nor the opponent's graveyard.
    for bad in [bears, theirs] {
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
    let s = choose_targets(&s, P0, vec![Target::Object(statue)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &CLAY_STATUE).is_some());
    assert!(s.find_in_graveyard(P0, &DEIFICATION).is_some());
}

/// Metropolis Reformer: "You have hexproof." and "Whenever this creature
/// is dealt damage, you gain that much life."
#[test]
fn metropolis_reformer_gives_hexproof_and_gains_life_when_dealt_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[METROPOLIS_REFORMER])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let reformer = s.find_on_battlefield(P0, &METROPOLIS_REFORMER).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "you have hexproof"
    );
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
    let life = s.player(P0).life;
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(reformer)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, life + 3, "gain that much life");
}

/// Spark Rupture: "Each planeswalker with one or more loyalty counters on it
/// loses all abilities and is a creature with power and toughness each equal
/// to the number of loyalty counters on it.": it's no longer a planeswalker
/// (rule 205.1a), so damage removes none of its loyalty counters.
#[test]
fn spark_rupture_makes_planeswalkers_only_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SPARK_RUPTURE])
        .battlefield(P1, &[KAITO_CUNNING_INFILTRATOR])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let kaito = s
        .find_on_battlefield(P1, &KAITO_CUNNING_INFILTRATOR)
        .unwrap();
    let c = s.characteristics(kaito).unwrap();
    assert_eq!(c.types, vec![CardType::Creature]);
    assert!(c.subtypes.is_empty());
    assert_eq!((s.power(kaito), s.toughness(kaito)), (Some(3), Some(3)));
    assert!(s.abilities_of(kaito).is_empty());
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(kaito)],
        Payment::from_pool(),
    ));
    let o = s.object(kaito).unwrap();
    assert_eq!((o.counter(&CounterKind::Loyalty), o.damage), (3, 2));
}
