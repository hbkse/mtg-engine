//! Behaviour tests for the colorless Theros Beyond Death (THB) cards, each
//! checked against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Nyx Lotus: "{T}: Choose a color. Add an amount of mana of that color
/// equal to your devotion to that color"; Altar of the Pantheon: "Your
/// devotion to each color and each combination of colors is increased by
/// one."
#[test]
fn nyx_lotus_adds_devotion_mana_and_the_altar_adds_one() {
    let s = Scenario::new()
        .battlefield(P0, &[PHOENIX_OF_ASH, NYX_LOTUS])
        .build();
    let lotus = s.find_on_battlefield(P0, &NYX_LOTUS).unwrap();
    let red = activate_for_mana(&s, P0, lotus, 1, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(red.player(P0).mana_pool.total(), 2);
    let s = Scenario::new()
        .battlefield(P0, &[PHOENIX_OF_ASH, NYX_LOTUS, ALTAR_OF_THE_PANTHEON])
        .build();
    let lotus = s.find_on_battlefield(P0, &NYX_LOTUS).unwrap();
    let red = activate_for_mana(&s, P0, lotus, 1, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(red.player(P0).mana_pool.total(), 3);
    let blue = activate_for_mana(&s, P0, lotus, 1, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(blue.player(P0).mana_pool.total(), 1);
}

/// Altar of the Pantheon: "{T}: Add one mana of any color. If you control a
/// God, a Demigod, or a legendary enchantment, you gain 1 life."
#[test]
fn altar_of_the_pantheon_gains_life_only_with_a_god_demigod_or_legendary_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[ALTAR_OF_THE_PANTHEON])
        .build();
    let altar = s.find_on_battlefield(P0, &ALTAR_OF_THE_PANTHEON).unwrap();
    let life = s.player(P0).life;
    let s = activate_for_mana(&s, P0, altar, 1, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    assert_eq!(s.player(P0).life, life);
}

fn tc_settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn tc_pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

/// Bronze Sword: +2/+0.
#[test]
fn bronze_sword_gives_plus_two_power() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &BRONZE_SWORD, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(tc_pt(&s, bears), (Some(4), Some(2)));
}

/// Entrancing Lyre: taps a creature with power X or less and keeps it tapped.
#[test]
fn entrancing_lyre_taps_a_small_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ENTRANCING_LYRE])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let lyre = s.find_on_battlefield(P0, &ENTRANCING_LYRE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, lyre, "Tap target creature");
    let too_big = activate_x(
        &s,
        P0,
        lyre,
        i,
        vec![Target::Object(giant)],
        Payment::from_pool(),
        2,
    );
    assert!(too_big.is_err(), "power 3 needs X of 3");
    let s = tc_settle(
        &activate_x(
            &s,
            P0,
            lyre,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
            2,
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
    assert!(s.object(lyre).unwrap().tapped);
}

/// Mirror Shield: +0/+2, hexproof, destroys deathtouch creatures in combat with it.
#[test]
fn mirror_shield_protects_and_destroys_deathtouch_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &MIRROR_SHIELD, P0, &HILL_GIANT)
        .battlefield(P1, &[MOSS_VIPER])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let viper = s.find_on_battlefield(P1, &MOSS_VIPER).unwrap();
    assert_eq!(tc_pt(&s, giant), (Some(3), Some(5)));
    assert!(s.has_keyword(giant, Keyword::Hexproof));
    let s = attack(&s, P0, &[giant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, viper, giant);
    let s = tc_settle(&s);
    assert!(
        s.find_on_battlefield(P1, &MOSS_VIPER).is_none(),
        "destroyed on blocking"
    );
    let giant = s.find_on_battlefield(P0, &HILL_GIANT);
    assert!(
        giant.is_some(),
        "the deathtouch creature never dealt damage"
    );
}

/// Shadowspear: +1/+1, trample, lifelink; strips hexproof and indestructible.
#[test]
fn shadowspear_boosts_and_strips_protection() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SHADOWSPEAR, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[GLADECOVER_SCOUT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let viper = s.find_on_battlefield(P1, &GLADECOVER_SCOUT).unwrap();
    let spear = s.find_on_battlefield(P0, &SHADOWSPEAR).unwrap();
    assert_eq!(tc_pt(&s, bears), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    assert!(s.has_keyword(viper, Keyword::Hexproof));
    let i = ability_index(&s, spear, "lose hexproof");
    let s = tc_settle(&activate(&s, P0, spear, i, vec![], Payment::from_pool()).unwrap());
    assert!(!s.has_keyword(viper, Keyword::Hexproof));
}

/// Shadowspear's effect has a later timestamp than an Equipment's grant
/// (rules 613.1f, 613.7): the equipped creature loses the hexproof too,
/// and can then be targeted.
#[test]
fn shadowspear_strips_hexproof_granted_by_an_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[SHADOWSPEAR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P1, &SWIFTFOOT_BOOTS, P1, &GRIZZLY_BEARS)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let spear = s.find_on_battlefield(P0, &SHADOWSPEAR).unwrap();
    assert!(s.has_keyword(bears, Keyword::Hexproof));
    let i = ability_index(&s, spear, "lose hexproof");
    let s = tc_settle(&activate(&s, P0, spear, i, vec![], Payment::from_pool()).unwrap());
    assert!(!s.has_keyword(bears, Keyword::Hexproof));
    let s = tc_settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Thaumaturge's Familiar: a flying artifact Bird that scries.
#[test]
fn thaumaturges_familiar_scries() {
    let s = Scenario::new()
        .hand(P0, &[THAUMATURGES_FAMILIAR])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = tc_settle(&cast(
        &s,
        P0,
        &THAUMATURGES_FAMILIAR,
        vec![],
        Payment::from_pool(),
    ));
    let bird = s.find_on_battlefield(P0, &THAUMATURGES_FAMILIAR).unwrap();
    assert!(s.has_keyword(bird, Keyword::Flying));
    assert!(
        s.characteristics(bird)
            .unwrap()
            .has_type(CardType::Artifact)
    );
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Thundering Chariot: a 3/3 Vehicle with crew 1.
#[test]
fn thundering_chariot_crews_into_a_first_strike_trampler() {
    let s = Scenario::new()
        .battlefield(P0, &[THUNDERING_CHARIOT, GRIZZLY_BEARS])
        .build();
    let chariot = s.find_on_battlefield(P0, &THUNDERING_CHARIOT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        !s.characteristics(chariot)
            .unwrap()
            .has_type(CardType::Creature)
    );
    let i = ability_index(&s, chariot, "Crew");
    let s = tc_settle(
        &activate(
            &s,
            P0,
            chariot,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bears])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(
        s.characteristics(chariot)
            .unwrap()
            .has_type(CardType::Creature)
    );
    for k in [Keyword::FirstStrike, Keyword::Trample, Keyword::Haste] {
        assert!(s.has_keyword(chariot, k));
    }
    assert_eq!(s.characteristics(chariot).unwrap().power, Some(3));
}

/// Traveler's Amulet: {1}, sacrifice: a basic land card to hand.
#[test]
fn travelers_amulet_fetches_a_basic_land() {
    let s = Scenario::new()
        .battlefield(P0, &[TRAVELERS_AMULET])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let amulet = s.find_on_battlefield(P0, &TRAVELERS_AMULET).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = tc_settle(&activate(&s, P0, amulet, 0, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &TRAVELERS_AMULET).is_none());
}

/// Wings of Hubris: flying; sacrifice for unblockable, then the creature is sacrificed.
#[test]
fn wings_of_hubris_grants_flying_and_a_costly_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &WINGS_OF_HUBRIS, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let wings = s.find_on_battlefield(P0, &WINGS_OF_HUBRIS).unwrap();
    assert!(s.has_keyword(bears, Keyword::Flying));
    let i = ability_index(&s, wings, "Sacrifice this Equipment");
    let s = activate(&s, P0, wings, i, vec![], Payment::default()).unwrap();
    let s = tc_settle(&s);
    assert!(s.find_on_battlefield(P0, &WINGS_OF_HUBRIS).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = through_end_step(&s);
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none(),
        "sacrificed at the end step"
    );
}

/// Unknown Shores: {C}, or any color for {1}.
#[test]
fn unknown_shores_makes_colorless_or_any_color() {
    let s = Scenario::new().battlefield(P0, &[UNKNOWN_SHORES]).build();
    let shores = s.find_on_battlefield(P0, &UNKNOWN_SHORES).unwrap();
    let one = activate(&s, P0, shores, 0, vec![], Payment::default()).unwrap();
    assert_eq!(one.player(P0).mana_pool.get(ManaType::Colorless), 1);
    let s = Scenario::new()
        .battlefield(P0, &[UNKNOWN_SHORES])
        .mana(P0, ManaType::Red, 1)
        .build();
    let shores = s.find_on_battlefield(P0, &UNKNOWN_SHORES).unwrap();
    let s = activate_for_mana(&s, P0, shores, 1, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Labyrinth of Skophos: removes an attacking or blocking creature from combat.
#[test]
fn labyrinth_of_skophos_removes_a_creature_from_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[LABYRINTH_OF_SKOPHOS, SAVANNAH_LIONS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let labyrinth = s.find_on_battlefield(P1, &LABYRINTH_OF_SKOPHOS).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let mut s = s;
    s.player_mut(P1).mana_pool.add(ManaType::Red, 4);
    s.priority = Some(P1);
    let i = ability_index(&s, labyrinth, "Remove target");
    let refused = activate(
        &s,
        P1,
        labyrinth,
        i,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    );
    assert!(refused.is_err(), "not attacking or blocking");
    let s = tc_settle(
        &activate(
            &s,
            P1,
            labyrinth,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20, "removed from combat");
}
