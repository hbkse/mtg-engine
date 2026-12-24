//! Behaviour tests for the colorless Throne of Eldraine (ELD) cards, each
//! checked against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn sac_payment(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: ids.iter().map(|i| AdditionalCost::Sacrifice(*i)).collect(),
        ..Payment::from_pool()
    }
}

/// The index of `source`'s first mana ability.
fn mana_index(s: &GameState, source: ObjectId) -> usize {
    s.abilities_of(source)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .expect("a mana ability")
}

// ---------------------------------------------------------------------------
// Lucky Clover

/// "Whenever you cast an Adventure instant or sorcery spell, copy it."
/// Profane Insight is copied (two cards, two life); the creature half and a
/// plain instant aren't.
#[test]
fn lucky_clover_copies_an_adventure_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[LUCKY_CLOVER])
        .hand(P0, &[FOULMIRE_KNIGHT_PROFANE_INSIGHT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let card = s
        .find_in_hand(P0, &FOULMIRE_KNIGHT_PROFANE_INSIGHT)
        .unwrap();
    let s = cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "the spell and the trigger");
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
}

#[test]
fn lucky_clover_ignores_the_creature_half_and_plain_instants() {
    let s = Scenario::new()
        .battlefield(P0, &[LUCKY_CLOVER])
        .hand(P0, &[FOULMIRE_KNIGHT_PROFANE_INSIGHT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &FOULMIRE_KNIGHT_PROFANE_INSIGHT,
        vec![],
        Payment {
            additional: vec![],
            ..Payment::from_pool()
        },
    );
    assert_eq!(s.stack.len(), 1);
    let s = settle(&s);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

// ---------------------------------------------------------------------------
// Prophet of the Peak

#[test]
fn prophet_of_the_peak_scries_two() {
    let s = Scenario::new()
        .hand(P0, &[PROPHET_OF_THE_PEAK])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &PROPHET_OF_THE_PEAK,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    assert!(s.find_on_battlefield(P0, &PROPHET_OF_THE_PEAK).is_some());
}

// ---------------------------------------------------------------------------
// Roving Keep

/// "Defender. {7}: This creature gets +2/+0 and gains trample until end of
/// turn. It can attack this turn as though it didn't have defender."
#[test]
fn roving_keep_attacks_after_its_ability() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .battlefield(P0, &[ROVING_KEEP])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let keep = s.find_on_battlefield(P0, &ROVING_KEEP).unwrap();
    let to_attack = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &to_attack,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: keep,
                    target: AttackTarget::Player(P1)
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "defender"
    );
    let index = ability_index(&s, keep, "gets +2/+0");
    let s = settle(&activate(&s, P0, keep, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(keep), Some(7));
    assert!(s.has_keyword(keep, Keyword::Trample));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[keep], P1);
    assert!(s.object(keep).unwrap().attacking.is_some());
}

// ---------------------------------------------------------------------------
// Scalding Cauldron

#[test]
fn scalding_cauldron_sacrifices_itself_for_three_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SCALDING_CAULDRON])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let cauldron = s.find_on_battlefield(P0, &SCALDING_CAULDRON).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, cauldron, "3 damage");
    let s = settle(
        &activate(
            &s,
            P0,
            cauldron,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &SCALDING_CAULDRON).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let _ = angel;
}

// ---------------------------------------------------------------------------
// Shambling Suit

/// "Shambling Suit's power is equal to the number of artifacts and/or
/// enchantments you control." It counts itself; an opponent's don't count.
#[test]
fn shambling_suit_counts_your_artifacts_and_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[SHAMBLING_SUIT])
        .battlefield(P1, &[HERALDIC_BANNER, REVENGE_OF_RAVENS])
        .build();
    let suit = s.find_on_battlefield(P0, &SHAMBLING_SUIT).unwrap();
    assert_eq!(s.power(suit), Some(1));
    assert_eq!(s.toughness(suit), Some(3));
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SHAMBLING_SUIT,
                HERALDIC_BANNER,
                REVENGE_OF_RAVENS,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let suit = s.find_on_battlefield(P0, &SHAMBLING_SUIT).unwrap();
    assert_eq!(s.power(suit), Some(3));
}

// ---------------------------------------------------------------------------
// Signpost Scarecrow

/// "Vigilance. {2}: Add one mana of any color."
#[test]
fn signpost_scarecrow_turns_two_mana_into_one_of_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGNPOST_SCARECROW])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let scarecrow = s.find_on_battlefield(P0, &SIGNPOST_SCARECROW).unwrap();
    assert!(s.has_keyword(scarecrow, Keyword::Vigilance));
    let index = mana_index(&s, scarecrow);
    let s = activate_for_mana(
        &s,
        P0,
        scarecrow,
        index,
        Payment::from_pool(),
        ManaType::Red,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 0);
}

#[test]
fn signpost_scarecrow_needs_its_two_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGNPOST_SCARECROW])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let scarecrow = s.find_on_battlefield(P0, &SIGNPOST_SCARECROW).unwrap();
    let index = mana_index(&s, scarecrow);
    assert!(
        activate_for_mana(
            &s,
            P0,
            scarecrow,
            index,
            Payment::from_pool(),
            ManaType::Red
        )
        .is_err()
    );
}

// ---------------------------------------------------------------------------
// Sorcerer's Broom

/// "Whenever you sacrifice another permanent, you may pay {3}. If you do,
/// create a token that's a copy of this creature."
#[test]
fn sorcerers_broom_copies_itself_when_you_pay() {
    let s = Scenario::new()
        .battlefield(P0, &[SORCERERS_BROOM, SCALDING_CAULDRON])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let cauldron = s.find_on_battlefield(P0, &SCALDING_CAULDRON).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, cauldron, "3 damage");
    let s = activate(
        &s,
        P0,
        cauldron,
        index,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    // The sacrifice trigger sits above the ability.
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle(&s);
    assert_eq!(count_named(&s, P0, "Sorcerer's Broom"), 2);
    assert!(
        s.permanents()
            .any(|o| o.card.name == "Sorcerer's Broom" && o.card.is_token)
    );
}

#[test]
fn sorcerers_broom_does_nothing_when_you_decline() {
    let s = Scenario::new()
        .battlefield(P0, &[SORCERERS_BROOM, SCALDING_CAULDRON])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let cauldron = s.find_on_battlefield(P0, &SCALDING_CAULDRON).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, cauldron, "3 damage");
    let s = activate(
        &s,
        P0,
        cauldron,
        index,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    let s = settle(&s);
    assert_eq!(count_named(&s, P0, "Sorcerer's Broom"), 1);
}

/// Sacrificing the Broom itself isn't "another permanent".
#[test]
fn sorcerers_broom_ignores_its_own_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[SORCERERS_BROOM, MALEVOLENT_NOBLE])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let noble = s.find_on_battlefield(P0, &MALEVOLENT_NOBLE).unwrap();
    let broom = s.find_on_battlefield(P0, &SORCERERS_BROOM).unwrap();
    let index = ability_index(&s, noble, "Sacrifice an artifact");
    let s = activate(&s, P0, noble, index, vec![], {
        Payment {
            additional: vec![AdditionalCost::Sacrifice(broom)],
            ..Payment::from_pool()
        }
    })
    .unwrap();
    assert!(s.stack.iter().all(|e| e.source_object() != broom));
    let s = settle(&s);
    assert!(s.pending.is_none());
    assert_eq!(count_named(&s, P0, "Sorcerer's Broom"), 0);
}

// ---------------------------------------------------------------------------
// Spinning Wheel

#[test]
fn spinning_wheel_taps_for_any_color() {
    let s = Scenario::new().battlefield(P0, &[SPINNING_WHEEL]).build();
    let wheel = s.find_on_battlefield(P0, &SPINNING_WHEEL).unwrap();
    let index = mana_index(&s, wheel);
    let s = activate_for_mana(&s, P0, wheel, index, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

#[test]
fn spinning_wheel_taps_a_creature_for_five() {
    let s = Scenario::new()
        .battlefield(P0, &[SPINNING_WHEEL])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let wheel = s.find_on_battlefield(P0, &SPINNING_WHEEL).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, wheel, "Tap target creature");
    let s = settle(
        &activate(
            &s,
            P0,
            wheel,
            index,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(angel).unwrap().tapped);
}

// ---------------------------------------------------------------------------
// Stonecoil Serpent

/// "Reach, trample, protection from multicolored. Enters with X +1/+1
/// counters."
#[test]
fn stonecoil_serpent_enters_with_x_counters() {
    let s = Scenario::new()
        .hand(P0, &[STONECOIL_SERPENT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&cast_x(
        &s,
        P0,
        &STONECOIL_SERPENT,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let serpent = s.find_on_battlefield(P0, &STONECOIL_SERPENT).unwrap();
    assert_eq!(plus_counters(&s, serpent), 3);
    assert_eq!(s.power(serpent), Some(3));
    assert!(s.has_keyword(serpent, Keyword::Reach));
    assert!(s.has_keyword(serpent, Keyword::Trample));
}

/// Protection from multicolored: a multicolored spell can't target it, a
/// monocolored one can.
#[test]
fn stonecoil_serpent_has_protection_from_multicolored() {
    let s = Scenario::new()
        .battlefield(P0, &[STONECOIL_SERPENT])
        .counters(P0, &STONECOIL_SERPENT, CounterKind::PlusOnePlusOne, 4)
        .hand(P1, &[LIGHTNING_HELIX, LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 3)
        .mana(P1, ManaType::White, 1)
        .build();
    let serpent = s.find_on_battlefield(P0, &STONECOIL_SERPENT).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_HELIX,
            vec![Target::Object(serpent)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(serpent)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

// ---------------------------------------------------------------------------
// Weapon Rack

#[test]
fn weapon_rack_enters_with_three_counters_and_moves_them_at_sorcery_speed() {
    let s = Scenario::new()
        .hand(P0, &[WEAPON_RACK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(&s, P0, &WEAPON_RACK, vec![], Payment::from_pool()));
    let rack = s.find_on_battlefield(P0, &WEAPON_RACK).unwrap();
    assert_eq!(plus_counters(&s, rack), 3);
    let index = ability_index(&s, rack, "Move a +1/+1 counter");
    let s = settle(
        &activate(
            &s,
            P0,
            rack,
            index,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, rack), 2);
    assert_eq!(plus_counters(&s, bears), 1);
    assert_eq!(s.power(bears), Some(3));
}

// ---------------------------------------------------------------------------
// Witch's Oven

/// "{T}, Sacrifice a creature: Create a Food token. If the sacrificed
/// creature's toughness was 4 or greater, create two Food tokens instead."
#[test]
fn witchs_oven_makes_one_food_for_a_small_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[WITCHS_OVEN, GRIZZLY_BEARS])
        .build();
    let oven = s.find_on_battlefield(P0, &WITCHS_OVEN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, oven, "Create a Food");
    let s = settle(&activate(&s, P0, oven, index, vec![], sac_payment(&[bears])).unwrap());
    assert_eq!(count_named(&s, P0, "Food Token"), 1);
    assert!(s.object(bears).is_none());
}

#[test]
fn witchs_oven_makes_two_foods_for_toughness_four_or_more() {
    let s = Scenario::new()
        .battlefield(P0, &[WITCHS_OVEN, SERRA_ANGEL])
        .build();
    let oven = s.find_on_battlefield(P0, &WITCHS_OVEN).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, oven, "Create a Food");
    let s = settle(&activate(&s, P0, oven, index, vec![], sac_payment(&[angel])).unwrap());
    assert_eq!(count_named(&s, P0, "Food Token"), 2);
}

/// Judged as it last existed: counters that made the toughness 4 count.
#[test]
fn witchs_oven_uses_the_toughness_the_creature_had() {
    let s = Scenario::new()
        .battlefield(P0, &[WITCHS_OVEN, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .build();
    let oven = s.find_on_battlefield(P0, &WITCHS_OVEN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, oven, "Create a Food");
    let s = settle(&activate(&s, P0, oven, index, vec![], sac_payment(&[bears])).unwrap());
    assert_eq!(count_named(&s, P0, "Food Token"), 2);
}

/// Clockwork Servant: "Adamant: when this creature enters, if at least three
/// mana of the same color was spent to cast it, draw a card."
#[test]
fn clockwork_servant_draws_only_with_three_mana_of_one_color() {
    for (mana, draws) in [
        (
            [
                (ManaType::Red, 3),
                (ManaType::Blue, 0),
                (ManaType::Green, 0),
            ],
            true,
        ),
        (
            [
                (ManaType::Red, 1),
                (ManaType::Blue, 1),
                (ManaType::Green, 1),
            ],
            false,
        ),
        (
            [
                (ManaType::Red, 2),
                (ManaType::Blue, 1),
                (ManaType::Green, 0),
            ],
            false,
        ),
    ] {
        let mut sc = Scenario::new()
            .hand(P0, &[CLOCKWORK_SERVANT])
            .unknown_library(P0, 3);
        for (kind, n) in mana {
            if n > 0 {
                sc = sc.mana(P0, kind, n);
            }
        }
        let s = sc.build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &CLOCKWORK_SERVANT,
            vec![],
            Payment::from_pool(),
        ));
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(s.player(P0).hand.len(), usize::from(draws), "{mana:?}");
    }
}

/// Crashing Drawbridge: "Defender. {T}: Creatures you control gain haste
/// until end of turn."
#[test]
fn crashing_drawbridge_gives_haste_to_the_creatures_there_when_it_resolves() {
    let s = Scenario::new()
        .battlefield(P0, &[CRASHING_DRAWBRIDGE, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let bridge = s.find_on_battlefield(P0, &CRASHING_DRAWBRIDGE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(bridge, Keyword::Defender));
    assert!(!s.has_keyword(cub, Keyword::Haste));
    let index = ability_index(&s, bridge, "gain haste");
    let s = resolve_top(&activate(&s, P0, bridge, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(cub, Keyword::Haste));
    assert!(s.has_keyword(bridge, Keyword::Haste));
    assert!(!s.has_keyword(angel, Keyword::Haste), "only yours");
    // A creature that arrives afterwards doesn't have it (611.2c).
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(!s.has_keyword(lions, Keyword::Haste));
}

/// Enchanted Carriage: "When this Vehicle enters, create two 1/1 white Mouse
/// creature tokens. Crew 2"
#[test]
fn enchanted_carriage_makes_two_mice_who_can_crew_it() {
    let s = Scenario::new()
        .hand(P0, &[ENCHANTED_CARRIAGE])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENCHANTED_CARRIAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let mice: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Mouse Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(mice.len(), 2);
    let carriage = s.find_on_battlefield(P0, &ENCHANTED_CARRIAGE).unwrap();
    assert!(!s.characteristics(carriage).unwrap().is_creature());
    assert_eq!(s.characteristics(carriage).unwrap().power, Some(4));
    // Summoning-sick creatures can crew (702.122): both mice tap for power 2.
    let index = ability_index(&s, carriage, "Crew");
    let one = Payment {
        additional: vec![AdditionalCost::Tap(vec![mice[0]])],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, carriage, index, vec![], one).is_err(),
        "power 1"
    );
    let both = Payment {
        additional: vec![AdditionalCost::Tap(mice.clone())],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, carriage, index, vec![], both).unwrap());
    assert!(s.characteristics(carriage).unwrap().is_creature());
    assert_eq!(
        (s.power(carriage), s.toughness(carriage)),
        (Some(4), Some(4))
    );
}

/// Golden Egg: "When this artifact enters, draw a card. {1}, {T}, Sacrifice
/// this artifact: Add one mana of any color. {2}, {T}, Sacrifice this
/// artifact: You gain 3 life."
#[test]
fn golden_egg_draws_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[GOLDEN_EGG])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GOLDEN_EGG, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    let egg = s.find_on_battlefield(P0, &GOLDEN_EGG).unwrap();
    assert!(s.characteristics(egg).unwrap().has_subtype("Food"));
}

#[test]
fn golden_egg_sacrifices_for_three_life() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLDEN_EGG])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let egg = s.find_on_battlefield(P0, &GOLDEN_EGG).unwrap();
    let index = ability_index(&s, egg, "You gain 3 life");
    let s = resolve_top(&activate(&s, P0, egg, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_on_battlefield(P0, &GOLDEN_EGG).is_none());
}

#[test]
fn golden_egg_sacrifices_for_one_mana_of_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLDEN_EGG])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let egg = s.find_on_battlefield(P0, &GOLDEN_EGG).unwrap();
    let s = activate_for_mana(&s, P0, egg, 1, Payment::from_pool(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(s.find_on_battlefield(P0, &GOLDEN_EGG).is_none());
    assert_eq!(s.player(P0).life, 20);
}

/// Henge Walker: "Adamant: enters with a +1/+1 counter if three mana of the
/// same color was spent to cast it."
#[test]
fn henge_walker_gets_a_counter_with_three_mana_of_one_color() {
    for (mana, power) in [
        ([(ManaType::Red, 3), (ManaType::Blue, 0)], 3),
        ([(ManaType::Red, 2), (ManaType::Blue, 1)], 2),
    ] {
        let mut sc = Scenario::new().hand(P0, &[HENGE_WALKER]);
        for (kind, n) in mana {
            if n > 0 {
                sc = sc.mana(P0, kind, n);
            }
        }
        let s = sc.build();
        let s = resolve_top(&cast(&s, P0, &HENGE_WALKER, vec![], Payment::from_pool()));
        let walker = s.find_on_battlefield(P0, &HENGE_WALKER).unwrap();
        assert_eq!(s.power(walker), Some(power), "{mana:?}");
        assert_eq!(s.toughness(walker), Some(power));
    }
}

/// Inquisitive Puppet: "When this creature enters, scry 1. Exile this
/// creature: Create a 1/1 white Human creature token."
#[test]
fn inquisitive_puppet_scries_and_exiles_itself_for_a_human() {
    let s = Scenario::new()
        .hand(P0, &[INQUISITIVE_PUPPET])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INQUISITIVE_PUPPET,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    let puppet = s.find_on_battlefield(P0, &INQUISITIVE_PUPPET).unwrap();
    let index = ability_index(&s, puppet, "Create a 1/1");
    let s = resolve_top(&activate(&s, P0, puppet, index, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield(P0, &INQUISITIVE_PUPPET).is_none());
    let human = s.find_on_battlefield_named(P0, "Human Token").unwrap();
    assert_eq!(s.power(human), Some(1));
    assert_eq!(s.toughness(human), Some(1));
}

/// Jousting Dummy: "{3}: This creature gets +1/+0 until end of turn."
#[test]
fn jousting_dummy_pumps_for_three() {
    let s = Scenario::new()
        .battlefield(P0, &[JOUSTING_DUMMY])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let dummy = s.find_on_battlefield(P0, &JOUSTING_DUMMY).unwrap();
    let index = ability_index(&s, dummy, "+1/+0");
    let s = resolve_top(&activate(&s, P0, dummy, index, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, dummy, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(dummy), s.toughness(dummy)), (Some(4), Some(1)));
    assert!(s.characteristics(dummy).unwrap().has_subtype("Knight"));
}

/// Locthwain Gargoyle: "{4}: This creature gets +2/+0 and gains flying until
/// end of turn."
#[test]
fn locthwain_gargoyle_gets_power_and_flying_for_four() {
    let s = Scenario::new()
        .battlefield(P0, &[LOCTHWAIN_GARGOYLE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let gargoyle = s.find_on_battlefield(P0, &LOCTHWAIN_GARGOYLE).unwrap();
    let index = ability_index(&s, gargoyle, "gains flying");
    assert!(activate(&s, P0, gargoyle, index, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[LOCTHWAIN_GARGOYLE])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let gargoyle = s.find_on_battlefield(P0, &LOCTHWAIN_GARGOYLE).unwrap();
    assert!(!s.has_keyword(gargoyle, Keyword::Flying));
    let s = resolve_top(&activate(&s, P0, gargoyle, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(gargoyle, Keyword::Flying));
    assert_eq!(
        (s.power(gargoyle), s.toughness(gargoyle)),
        (Some(2), Some(3))
    );
}

/// Puts `land` into the hand of P0 with `others` on the battlefield, plays it
/// and returns the state and the land.
fn play(land: &OracleId, others: &[OracleId]) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(land))
        .battlefield(P0, others)
        .build();
    let s = play_land(&s, P0, land);
    let id = s.find_on_battlefield(P0, land).unwrap();
    (s, id)
}

/// The five Castles: "This land enters tapped unless you control a [basic
/// land type]."
#[test]
fn castles_enter_tapped_unless_you_control_their_basic_type() {
    for (castle, basic) in [
        (CASTLE_ARDENVALE, PLAINS),
        (CASTLE_EMBERETH, MOUNTAIN),
        (CASTLE_GARENBRIG, FOREST),
        (CASTLE_LOCTHWAIN, SWAMP),
        (CASTLE_VANTRESS, ISLAND),
    ] {
        let (s, id) = play(&castle, std::slice::from_ref(&basic));
        assert!(!s.object(id).unwrap().tapped, "{castle} with {basic}");
        let (s, id) = play(&castle, &[]);
        assert!(s.object(id).unwrap().tapped, "{castle} alone");
        // A different type doesn't do.
        let other = if basic == PLAINS { ISLAND } else { PLAINS };
        let (s, id) = play(&castle, &[other]);
        assert!(s.object(id).unwrap().tapped);
    }
}

#[test]
fn castle_ardenvale_makes_a_human() {
    let s = Scenario::new()
        .battlefield(P0, &[CASTLE_ARDENVALE])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let castle = s.find_on_battlefield(P0, &CASTLE_ARDENVALE).unwrap();
    let i = ability_index(&s, castle, "Human");
    let s = resolve_top(&activate(&s, P0, castle, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count_named(&s, P0, "Human Token"), 1);
}

#[test]
fn castle_embereth_pumps_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[CASTLE_EMBERETH, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let castle = s.find_on_battlefield(P0, &CASTLE_EMBERETH).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, castle, "+1/+0");
    let s = resolve_top(&activate(&s, P0, castle, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(mine), Some(3));
    assert_eq!(s.power(theirs), Some(2));
}

#[test]
fn castle_garenbrig_adds_six_green_for_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[CASTLE_GARENBRIG])
        .hand(P0, &[GRIZZLY_BEARS, GIANT_GROWTH, TOPIARY_PANTHER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let castle = s.find_on_battlefield(P0, &CASTLE_GARENBRIG).unwrap();
    let i = s
        .abilities_of(castle)
        .iter()
        .rposition(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    // Mana abilities have no stack: the six mana go to the pool.
    let s = activate(&s, P0, castle, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 6);
    // Ruling: not the abilities of creature cards off the battlefield
    // (Topiary Panther's basic landcycling from hand; rule 109.2).
    let panther = s.find_in_hand(P0, &TOPIARY_PANTHER).unwrap();
    let cycling = s
        .abilities_of(panther)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    assert!(activate(&s, P0, panther, cycling, vec![], Payment::from_pool()).is_err());
    // Creature spells only: a creature spell can use it, an instant can't.
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok());
    assert!(
        try_cast(
            &s,
            P0,
            &GIANT_GROWTH,
            vec![Target::Object(castle)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn castle_locthwain_draws_then_loses_life_for_hand_size() {
    let s = Scenario::new()
        .battlefield(P0, &[CASTLE_LOCTHWAIN])
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let castle = s.find_on_battlefield(P0, &CASTLE_LOCTHWAIN).unwrap();
    let i = ability_index(&s, castle, "Draw a card");
    let s = resolve_top(&activate(&s, P0, castle, i, vec![], Payment::from_pool()).unwrap());
    // Three cards in hand after the draw.
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).life, 17);
}

#[test]
fn castle_vantress_scrys_two() {
    let s = Scenario::new()
        .battlefield(P0, &[CASTLE_VANTRESS])
        .library(P0, &[ISLAND, FOREST, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let castle = s.find_on_battlefield(P0, &CASTLE_VANTRESS).unwrap();
    let i = ability_index(&s, castle, "Scry");
    let s = resolve_top(&activate(&s, P0, castle, i, vec![], Payment::from_pool()).unwrap());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// The five "three or more other [basic type]" lands.
#[test]
fn type_lands_enter_tapped_unless_you_control_three_other_of_the_type() {
    for (land, basic) in [
        (DWARVEN_MINE, MOUNTAIN),
        (GINGERBREAD_CABIN, FOREST),
        (IDYLLIC_GRANGE, PLAINS),
        (MYSTIC_SANCTUARY, ISLAND),
        (WITCHS_COTTAGE, SWAMP),
    ] {
        let three = vec![basic.clone(); 3];
        let (s, id) = play(&land, &three);
        assert!(!s.object(id).unwrap().tapped, "{land} with three");
        let two = vec![basic.clone(); 2];
        let (s, id) = play(&land, &two);
        assert!(s.object(id).unwrap().tapped, "{land} with two");
        assert!(s.stack.is_empty(), "no untapped trigger when tapped");
    }
}

#[test]
fn dwarven_mine_untapped_makes_a_dwarf() {
    let (s, _) = play(&DWARVEN_MINE, &[MOUNTAIN, MOUNTAIN, MOUNTAIN]);
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Dwarf Token"), 1);
}

#[test]
fn gingerbread_cabin_untapped_makes_food() {
    let (s, _) = play(&GINGERBREAD_CABIN, &[FOREST, FOREST, FOREST]);
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Food Token"), 1);
}

#[test]
fn idyllic_grange_untapped_puts_a_counter_on_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[IDYLLIC_GRANGE])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = play_land(&s, P0, &IDYLLIC_GRANGE);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(3));
}

#[test]
fn mystic_sanctuary_puts_a_spell_back_on_top() {
    let s = Scenario::new()
        .hand(P0, &[MYSTIC_SANCTUARY])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .graveyard(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = play_land(&s, P0, &MYSTIC_SANCTUARY);
    // A creature card isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bolt)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Lightning Bolt");
}

#[test]
fn witchs_cottage_puts_a_creature_back_on_top() {
    let s = Scenario::new()
        .hand(P0, &[WITCHS_COTTAGE])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = play_land(&s, P0, &WITCHS_COTTAGE);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    // Declining ("you may") leaves it in the graveyard.
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Grizzly Bears");
}

/// Tournament Grounds: {R}, {W} or {B} only for Knight or Equipment spells.
#[test]
fn tournament_grounds_mana_is_for_knights_and_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[TOURNAMENT_GROUNDS, TOURNAMENT_GROUNDS])
        .hand(P0, &[YOUTHFUL_KNIGHT, SHINING_ARMOR, DEAFENING_SILENCE])
        .build();
    let grounds = s.find_all_on_battlefield(P0, &TOURNAMENT_GROUNDS);
    // {C} from the first ability, {W} (restricted) from the second.
    let pay = |both: bool| Payment {
        mana_sources: if both {
            vec![
                ManaSource::new(grounds[0], 0, None),
                ManaSource::new(grounds[1], 1, Some(ManaType::White)),
            ]
        } else {
            vec![ManaSource::new(grounds[1], 1, Some(ManaType::White))]
        },
        ..Payment::default()
    };
    for card in [YOUTHFUL_KNIGHT, SHINING_ARMOR] {
        assert!(
            try_cast(&s, P0, &card, vec![], pay(true)).is_ok(),
            "{card} (a Knight or Equipment spell)"
        );
    }
    // An enchantment spell can't use the restricted mana.
    assert!(try_cast(&s, P0, &DEAFENING_SILENCE, vec![], pay(false)).is_err());
}

/// Arcane Signet and Command Tower: without a commander (no Commander
/// game), tapping them adds no mana.
#[test]
fn arcane_signet_and_command_tower_add_no_mana_without_a_commander() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCANE_SIGNET, COMMAND_TOWER])
        .build();
    let mut s = s;
    for card in [ARCANE_SIGNET, COMMAND_TOWER] {
        let id = s.find_on_battlefield(P0, &card).unwrap();
        s = act(&s, GameAction::activate(P0, id, 0).build());
        assert!(s.object(id).unwrap().tapped);
    }
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Tome of Legends: enters with a page counter; {1}, {T}, remove one: draw
/// a card. "Whenever your commander enters or attacks" never triggers
/// without a commander.
#[test]
fn tome_of_legends_draws_with_its_page_counter() {
    let s = Scenario::new()
        .hand(P0, &[TOME_OF_LEGENDS, GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOME_OF_LEGENDS,
        vec![],
        Payment::from_pool(),
    ));
    let tome = s.find_on_battlefield(P0, &TOME_OF_LEGENDS).unwrap();
    let page = CounterKind::Named("page".into());
    assert_eq!(s.object(tome).unwrap().counter(&page), 1);
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "the Bears isn't a commander");
    assert_eq!(s.object(tome).unwrap().counter(&page), 1);
    let hand = s.player(P0).hand.len();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tome,
            ability_index(&s, tome, "Draw a card"),
            vec![],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!(s.object(tome).unwrap().counter(&page), 0);
}

// ----- The "enters untapped" lands: the state is part of the trigger event ------------------

/// Rule 603.4 applies only to an "if" that follows a trigger condition:
/// "enters untapped" is the event, so tapping the land for mana in response
/// doesn't stop the ability from resolving.
#[test]
fn fx_untapped_lands_still_resolve_after_being_tapped_in_response() {
    for (land, basic, name) in [
        (DWARVEN_MINE, MOUNTAIN, "Dwarf Token"),
        (GINGERBREAD_CABIN, FOREST, "Food Token"),
    ] {
        let (s, id) = play(&land, &vec![basic.clone(); 3]);
        assert_eq!(s.stack.len(), 1);
        let last = 1; // the mana ability follows the enters-tapped static
        let s = activate(&s, P0, id, last, vec![], Payment::from_pool()).unwrap();
        assert!(s.object(id).unwrap().tapped);
        let s = resolve_top(&resolve_top(&s));
        assert_eq!(count_named(&s, P0, name), 1, "{land}");
    }
}

#[test]
fn fx_targeted_untapped_lands_still_resolve_after_being_tapped_in_response() {
    // Idyllic Grange: the counter.
    let s = Scenario::new()
        .hand(P0, &[IDYLLIC_GRANGE])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = play_land(&s, P0, &IDYLLIC_GRANGE);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let grange = s.find_on_battlefield(P0, &IDYLLIC_GRANGE).unwrap();
    let last = 1;
    let s = activate(&s, P0, grange, last, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(3));

    // Mystic Sanctuary and Witch's Cottage: put the card on top.
    for (land, basic, card, name) in [
        (MYSTIC_SANCTUARY, ISLAND, LIGHTNING_BOLT, "Lightning Bolt"),
        (WITCHS_COTTAGE, SWAMP, GRIZZLY_BEARS, "Grizzly Bears"),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .battlefield(P0, &vec![basic.clone(); 3])
            .graveyard(P0, std::slice::from_ref(&card))
            .unknown_library(P0, 3)
            .build();
        let target = s.find_in_graveyard(P0, &card).unwrap();
        let s = play_land(&s, P0, &land);
        let s = choose_targets(&s, P0, vec![Target::Object(target)]);
        let id = s.find_on_battlefield(P0, &land).unwrap();
        let last = 1; // the mana ability follows the enters-tapped static
        let s = activate(&s, P0, id, last, vec![], Payment::from_pool()).unwrap();
        let s = resolve_top(&s);
        let s = option(&s, P0, 1);
        let top = s.player(P0).library[0];
        assert_eq!(s.object(top).unwrap().card.name, name, "{land}");
    }
}
