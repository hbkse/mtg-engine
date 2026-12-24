//! Behaviour tests for the multicolored Avatar: The Last Airbender (TLA)
//! cards, on both faces of a double-faced card.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

const AANG: OracleId = AANG_AT_THE_CROSSROADS_AANG_DESTINED_SAVIOR;

#[test]
fn aang_puts_a_small_creature_from_the_top_five_onto_the_battlefield() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .hand(P0, &[AANG])
        .library(P0, &[SIEGE_WURM, BEAR_CUB, FOREST, FOREST, FOREST, ISLAND])
        .build();
    let s = resolve_top(&cast(&s, P0, &AANG, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    // Siege Wurm's mana value is too high.
    let bear = s.player(P0).library[1];
    assert_eq!(candidates, &vec![bear]);
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // The rest go to the bottom; the sixth card is now on top.
    assert_eq!(s.player(P0).library.len(), 5);
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Island"
    );
}

#[test]
fn aang_transforms_at_the_next_upkeep_after_another_creature_leaves() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[AANG, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST; 3])
        .library(P1, &[FOREST; 3])
        .build();
    let aang = s.find_on_battlefield(P0, &AANG).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    // The leaves-the-battlefield trigger creates the delayed trigger.
    let s = resolve_top(&s);
    assert_eq!(face_name(&s, aang), "Aang, at the Crossroads");
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(face_name(&s, aang), "Aang, Destined Savior");
    assert_eq!(s.power(aang), Some(4));
    assert!(s.has_keyword(aang, Keyword::Flying));
}

#[test]
fn aang_destined_savior_earthbends_at_the_beginning_of_combat() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[AANG])
        .battlefield(P0, &[FOREST])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    let s = resolve_top(&s);
    assert!(s.is_creature(forest));
    assert_eq!(s.power(forest), Some(2));
    assert!(s.has_keyword(forest, Keyword::Haste));
    // Land creatures you control have vigilance.
    assert!(s.has_keyword(forest, Keyword::Vigilance));
    let aang = s.find_on_battlefield(P0, &AANG).unwrap();
    assert!(!s.has_keyword(aang, Keyword::Vigilance));
}

const SWIFT_AANG: OracleId = AANG_SWIFT_SAVIOR_AANG_AND_LA_OCEANS_FURY;

/// Aang, Swift Savior has flash: cast in response to a Lightning Bolt, he
/// airbends the spell (exiled; its owner may cast it for {2}).
#[test]
fn aang_swift_savior_airbends_a_spell_at_instant_speed() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .hand(P0, &[SWIFT_AANG])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(&s, P0, &SWIFT_AANG, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &SWIFT_AANG).is_some());
    let bolt = spell_at(&s, 0);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bolt)]));
    assert!(s.stack.is_empty());
    exiled(&s, &LIGHTNING_BOLT);
    assert_eq!(s.player(P0).life, 20);
}

/// Aang, Swift Savior airbends another creature, or nothing ("up to one").
#[test]
fn aang_swift_savior_airbends_up_to_one_other_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SWIFT_AANG])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &SWIFT_AANG, vec![], Payment::from_pool()));
    let aang = s.find_on_battlefield(P0, &SWIFT_AANG).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(aang)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another creature"
    );
    let none = resolve_top(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(none.find_on_battlefield(P1, &BEAR_CUB).is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    exiled(&s, &BEAR_CUB);
}

/// Waterbend {8} transforms Aang into Aang and La, a 5/5 with reach and
/// trample.
#[test]
fn aang_swift_savior_waterbends_to_transform() {
    let s = Scenario::new()
        .battlefield(P0, &[SWIFT_AANG, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let aang = s.find_on_battlefield(P0, &SWIFT_AANG).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, aang, "Waterbend {8}");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            aang,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Waterbend(vec![bear])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(face_name(&s, aang), "Aang and La, Ocean's Fury");
    assert_eq!((s.power(aang), s.toughness(aang)), (Some(5), Some(5)));
    assert!(s.has_keyword(aang, Keyword::Reach));
    assert!(s.has_keyword(aang, Keyword::Trample));
}

/// Aang and La attacking: a +1/+1 counter on each tapped creature you
/// control (the attackers without vigilance, and one tapped before), none
/// on untapped ones.
#[test]
fn aang_and_la_grow_each_tapped_creature_on_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[SWIFT_AANG])
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield_tapped(P0, &[SAVANNAH_LIONS])
        .battlefield_tapped(P1, &[TAJURU_PATHWARDEN])
        .build();
    let aang = s.find_on_battlefield(P0, &SWIFT_AANG).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let theirs = s.find_on_battlefield(P1, &TAJURU_PATHWARDEN).unwrap();
    let s = resolve_top(&attack(&s, P0, &[aang, bear, angel], P1));
    let plus = |id: ObjectId| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    assert_eq!(
        (
            plus(aang),
            plus(bear),
            plus(lions),
            plus(angel),
            plus(theirs)
        ),
        (1, 1, 1, 0, 0)
    );
}

/// Abandon Attachments: discard a card to draw two, or decline.
#[test]
fn abandon_attachments_discards_to_draw_two() {
    let s = Scenario::new()
        .hand(P0, &[ABANDON_ATTACHMENTS, FOREST])
        .library(P0, &[ISLAND, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ABANDON_ATTACHMENTS,
        vec![],
        Payment::from_pool(),
    ));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P0).hand.len(), 1);
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

/// Ozai, the Phoenix King: unspent mana its controller would lose becomes
/// red instead (rules 106.4, 614.1a); with six or more unspent mana it has
/// flying and indestructible.
#[test]
fn ozai_keeps_unspent_mana_as_red() {
    let s = Scenario::new()
        .battlefield(P0, &[OZAI_THE_PHOENIX_KING])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let ozai = s.find_on_battlefield(P0, &OZAI_THE_PHOENIX_KING).unwrap();
    assert!(s.has_keyword(ozai, Keyword::Flying));
    assert!(s.has_keyword(ozai, Keyword::Indestructible));
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let pool = &s.player(P0).mana_pool;
    assert_eq!(pool.total(), 6);
    assert_eq!(pool.get(ManaType::Red), 6, "it became red");
    assert!(s.has_keyword(ozai, Keyword::Flying));

    let s = Scenario::new()
        .battlefield(P0, &[OZAI_THE_PHOENIX_KING])
        .mana(P0, ManaType::Green, 5)
        .build();
    let ozai = s.find_on_battlefield(P0, &OZAI_THE_PHOENIX_KING).unwrap();
    assert!(!s.has_keyword(ozai, Keyword::Flying), "only five");
}

/// Iroh, Grand Lotus: "During your turn, each non-Lesson instant and
/// sorcery card in your graveyard has flashback. The flashback cost is
/// equal to that card's mana cost. During your turn, each Lesson card in
/// your graveyard has flashback {1}."
#[test]
fn iroh_gives_graveyard_spells_flashback_during_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[IROH_GRAND_LOTUS, MOUNTAIN, PLAINS])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[LIGHTNING_BOLT, AIRBENDING_LESSON])
        .library(P0, &[PLAINS])
        .build();
    let mountain = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let flashback = |sources: &[ObjectId]| Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::tap(sources)
    };
    // Lightning Bolt for its mana cost, {R}; exiled afterwards.
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s1 = cast_from(&s, P0, bolt, vec![Target::Player(P1)], flashback(&mountain)).unwrap();
    let s1 = resolve_top(&s1);
    assert_eq!(s1.player(P1).life, 17);
    assert!(s1.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    // The Lesson for {1} (not its {2}{W}).
    let lesson = s.find_in_graveyard(P0, &AIRBENDING_LESSON).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s2 = cast_from(
        &s,
        P0,
        lesson,
        vec![Target::Object(bear)],
        flashback(&plains),
    )
    .unwrap();
    let s2 = resolve_top(&s2);
    assert!(s2.find_on_battlefield(P1, &BEAR_CUB).is_none());
    // Not during another player's turn.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[IROH_GRAND_LOTUS, MOUNTAIN])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let mountain = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(cast_from(&s, P0, bolt, vec![Target::Player(P1)], flashback(&mountain)).is_err());
}

/// P0 casts Hama, targets P1 (whose library is Lightning Bolt, Bear Cub,
/// Forest) and exiles the milled Lightning Bolt.
fn hama_exiles_a_bolt() -> GameState {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 5)
        .hand(P0, &[HAMA_THE_BLOODBENDER])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .library(P1, &[LIGHTNING_BOLT, BEAR_CUB, FOREST, FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HAMA_THE_BLOODBENDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 3, "three cards milled");
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    // Only the noncreature, nonland card.
    assert_eq!(candidates.len(), 1);
    let bolt = candidates[0];
    choose(&s, P0, vec![bolt])
}

/// Rules 611.2b / 118.9 / 701.67a: while P0 controls Hama, the exiled card
/// may be cast during P0's turn by waterbending {X}, X its mana value, and
/// not by paying its mana cost.
#[test]
fn hama_casts_the_exiled_card_by_waterbending() {
    let s = hama_exiles_a_bolt();
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let target = vec![Target::Player(P1)];
    assert!(cast_from(&s, P0, bolt, target.clone(), Payment::from_pool()).is_err());
    let payment = Payment {
        alternative: Some(AlternativeCost::WaterbendManaValue),
        additional: vec![AdditionalCost::Waterbend(vec![elves])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, bolt, target, payment).unwrap());
    assert!(s.object(elves).unwrap().tapped);
    assert_eq!(s.player(P1).life, 17);
}

/// Katara, Water Tribe's Hope: "Waterbend {X}: Creatures you control have
/// base power and toughness X/X until end of turn. X can't be 0. Activate
/// only during your turn." X = 4: two Islands and two creatures tapped.
#[test]
fn katara_waterbends_creatures_to_x_x() {
    let base = Scenario::new().battlefield(
        P0,
        &[
            KATARA_WATER_TRIBES_HOPE,
            BEAR_CUB,
            SAVANNAH_LIONS,
            ISLAND,
            ISLAND,
        ],
    );
    let s = base.clone().build();
    let katara = s
        .find_on_battlefield(P0, &KATARA_WATER_TRIBES_HOPE)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let index = ability_index(&s, katara, "Waterbend {X}");
    let payment = Payment {
        additional: vec![AdditionalCost::Waterbend(vec![bear, lions])],
        ..Payment::tap(&islands)
    };
    assert!(
        activate_x(&s, P0, katara, index, vec![], Payment::from_pool(), 0).is_err(),
        "X can't be 0"
    );
    let s = resolve_top(&activate_x(&s, P0, katara, index, vec![], payment.clone(), 4).unwrap());
    for c in [katara, bear, lions] {
        assert_eq!((s.power(c), s.toughness(c)), (Some(4), Some(4)));
    }
    // Only during your turn.
    let s = base.active_player(P1).build();
    assert!(activate_x(&s, P0, katara, index, vec![], payment, 4).is_err());
    // "When Katara enters, create a 1/1 white Ally creature token."
    let s = Scenario::new()
        .hand(P0, &[KATARA_WATER_TRIBES_HOPE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &KATARA_WATER_TRIBES_HOPE,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield_named(P0, "Ally Token").is_some());
}

/// Once P0 no longer controls Hama, the permission is gone (rule 611.2b).
#[test]
fn hama_permission_ends_when_hama_leaves() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .add_to(&hama_exiles_a_bolt());
    let hama = s.find_on_battlefield(P0, &HAMA_THE_BLOODBENDER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(hama)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &HAMA_THE_BLOODBENDER).is_none());
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::WaterbendManaValue),
        additional: vec![AdditionalCost::Waterbend(vec![elves])],
        ..Payment::from_pool()
    };
    assert!(cast_from(&s, P0, bolt, vec![Target::Player(P1)], payment).is_err());
}

/// Bumi, Unleashed: "When Bumi enters, earthbend 4."
#[test]
fn bumi_earthbends_four_as_he_enters() {
    let s = Scenario::new()
        .hand(P0, &[BUMI_UNLEASHED])
        .battlefield(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(&s, P0, &BUMI_UNLEASHED, vec![], Payment::from_pool()));

    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));

    assert!(s.is_creature(forest));
    assert_eq!(s.power(forest), Some(4));
}

/// Bumi: "Whenever Bumi deals combat damage to a player, untap all lands
/// you control. After this phase, there is an additional combat phase.
/// Only land creatures can attack during that combat phase."
#[test]
fn bumi_untaps_lands_and_adds_a_combat_for_land_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BUMI_UNLEASHED, BEAR_CUB])
        .battlefield_tapped(P0, &[FOREST, MOUNTAIN])
        .build();
    let bumi = s.find_on_battlefield(P0, &BUMI_UNLEASHED).unwrap();
    let s = attack(&s, P0, &[bumi], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 15);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(!s.object(forest).unwrap().tapped, "lands untapped");
    assert_eq!(s.turn.extra_combat_ids.len(), 1);

    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });

    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: bear,
                    target: AttackTarget::Player(P1)
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "only land creatures can attack"
    );
}

/// Sokka, Bold Boomeranger: "When Sokka enters, discard up to two cards,
/// then draw that many cards"; "Whenever you cast an artifact or Lesson
/// spell, put a +1/+1 counter on Sokka."
#[test]
fn sokka_loots_up_to_two_and_grows_on_artifacts() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .hand(P0, &[SOKKA_BOLD_BOOMERANGER, FOREST, FOREST, FIRESHRIEKER])
        .library(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOKKA_BOLD_BOOMERANGER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let forests: Vec<ObjectId> = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Forest")
        .collect();
    let shrieker = s.find_in_hand(P0, &FIRESHRIEKER).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forests[0], forests[1], shrieker]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "up to two"
    );
    let s = choose(&s, P0, forests);
    assert_eq!(s.player(P0).library.len(), 1, "drew two");
    let sokka = s.find_on_battlefield(P0, &SOKKA_BOLD_BOOMERANGER).unwrap();
    let s = cast(&s, P0, &FIRESHRIEKER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.power(sokka), Some(2));
}

/// The permanents `player` controls named `name`.
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// P0 sacrifices their first Clue ({2} from the pool); the Clue's ability
/// stays on the stack under whatever it triggered.
fn crack_clue(s: &GameState) -> GameState {
    let clue = named(s, P0, "Clue Token")[0];
    let i = ability_index(s, clue, "Draw a card");
    activate(s, P0, clue, i, vec![], Payment::from_pool()).unwrap()
}

/// Declaring `attackers` is legal.
fn can_attack(s: &GameState, attackers: &[ObjectId]) -> bool {
    let attackers = attackers
        .iter()
        .map(|a| AttackDeclaration {
            attacker: *a,
            target: AttackTarget::Player(P1),
        })
        .collect();
    apply(
        s,
        GameAction::declare_attackers(P0, attackers).build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

/// Long Feng, Grand Secretariat: "Whenever another creature you control or
/// a land you control is put into a graveyard from the battlefield, put a
/// +1/+1 counter on target creature you control."
#[test]
fn long_feng_counts_your_creatures_and_lands_dying() {
    let s = Scenario::new()
        .battlefield(P0, &[LONG_FENG_GRAND_SECRETARIAT, BEAR_CUB, EVOLVING_WILDS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .library(P0, &[FOREST])
        .build();
    let feng = s
        .find_on_battlefield(P0, &LONG_FENG_GRAND_SECRETARIAT)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    // An opponent's creature: no trigger.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty() && s.pending.is_none());
    // Another creature you control.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(feng)]));
    assert_eq!(counters(&s, feng), 1);
    // A land you control, sacrificed as a cost.
    let wilds = s.find_on_battlefield(P0, &EVOLVING_WILDS).unwrap();
    let i = ability_index(&s, wilds, "Sacrifice");
    let s = activate(&s, P0, wilds, i, vec![], Payment::default()).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(feng)]));
    assert_eq!(counters(&s, feng), 2);
}

/// Messenger Hawk: flying, a Clue as it enters, +2/+0 once P0 has drawn two
/// cards this turn.
#[test]
fn messenger_hawk_makes_a_clue_and_hits_harder_after_two_draws() {
    let s = Scenario::new()
        .hand(P0, &[MESSENGER_HAWK, QUICK_STUDY])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 4)
        .library(P0, &[FOREST, FOREST])
        .build();
    let s = resolve_top(&cast(&s, P0, &MESSENGER_HAWK, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Clue Token").len(), 1);
    let hawk = s.find_on_battlefield(P0, &MESSENGER_HAWK).unwrap();
    assert!(s.has_keyword(hawk, Keyword::Flying));
    assert_eq!(s.power(hawk), Some(1));
    let s = resolve_top(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    assert_eq!(s.power(hawk), Some(3));
    assert_eq!(s.toughness(hawk), Some(2));
}

/// Platypus-Bear: mills two as it enters; a defender that can attack while
/// a Lesson card is in P0's graveyard.
#[test]
fn platypus_bear_mills_and_attacks_with_a_lesson_in_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[PLATYPUS_BEAR])
        .mana(P0, ManaType::Green, 2)
        .library(P0, &[FOREST, FOREST, ISLAND])
        .build();
    let s = resolve_top(&cast(&s, P0, &PLATYPUS_BEAR, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);

    let attacks = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[PLATYPUS_BEAR])
            .graveyard(P0, graveyard)
            .build();
        let bear = s.find_on_battlefield(P0, &PLATYPUS_BEAR).unwrap();
        can_attack(&s, &[bear])
    };
    assert!(!attacks(&[LIGHTNING_BOLT]), "defender");
    assert!(attacks(&[FIREBENDING_LESSON]));
}

/// Pretending Poxbearers: an Ally token as it dies.
#[test]
fn pretending_poxbearers_leave_an_ally() {
    let s = Scenario::new()
        .battlefield(P0, &[PRETENDING_POXBEARERS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let pox = s.find_on_battlefield(P0, &PRETENDING_POXBEARERS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(pox)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let allies = named(&s, P0, "Ally Token");
    assert_eq!(allies.len(), 1);
    assert_eq!(s.power(allies[0]), Some(1));
}

/// Professor Zei: "{T}, Discard a card: Draw a card."
#[test]
fn professor_zei_rummages() {
    let s = Scenario::new()
        .battlefield(P0, &[PROFESSOR_ZEI_ANTHROPOLOGIST])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .build();
    let zei = s
        .find_on_battlefield(P0, &PROFESSOR_ZEI_ANTHROPOLOGIST)
        .unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, zei, "Discard a card");
    let s = activate(
        &s,
        P0,
        zei,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(forest)],
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Professor Zei: "{1}, {T}, Sacrifice Professor Zei: Return target instant
/// or sorcery card from your graveyard to your hand. Activate only during
/// your turn."
#[test]
fn professor_zei_returns_a_spell_only_during_your_turn() {
    let position = |active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[PROFESSOR_ZEI_ANTHROPOLOGIST])
            .graveyard(P0, &[LIGHTNING_BOLT, BEAR_CUB])
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let try_return = |s: &GameState| {
        let zei = s
            .find_on_battlefield(P0, &PROFESSOR_ZEI_ANTHROPOLOGIST)
            .unwrap();
        let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
        let i = ability_index(s, zei, "Sacrifice Professor Zei");
        activate(
            s,
            P0,
            zei,
            i,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        )
    };
    let theirs = apply(&position(P1), GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert_eq!(theirs.priority, Some(P0));
    assert!(try_return(&theirs).is_err(), "only during your turn");
    let s = resolve_top(&try_return(&position(P0)).unwrap());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(
        s.find_in_graveyard(P0, &PROFESSOR_ZEI_ANTHROPOLOGIST)
            .is_some()
    );
}

/// Sandbender Scavengers: a +1/+1 counter whenever P0 sacrifices another
/// permanent.
#[test]
fn sandbender_scavengers_grow_on_sacrifices() {
    let s = Scenario::new()
        .battlefield(P0, &[SANDBENDER_SCAVENGERS])
        .permanent(P0, cards::token(&cards::token_ids::CLUE).unwrap())
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 2)
        .build();
    let scavengers = s.find_on_battlefield(P0, &SANDBENDER_SCAVENGERS).unwrap();
    let s = resolve_top(&crack_clue(&s));
    assert_eq!(counters(&s, scavengers), 1);
}

/// Sandbender Scavengers: dying, P0 may exile it; when they do, a creature
/// card with mana value up to its (last known) power returns.
#[test]
fn sandbender_scavengers_exile_themselves_to_return_a_creature() {
    let dies = || {
        let s = Scenario::new()
            .battlefield(P0, &[SANDBENDER_SCAVENGERS])
            .counters(P0, &SANDBENDER_SCAVENGERS, CounterKind::PlusOnePlusOne, 1)
            .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let scavengers = s.find_on_battlefield(P0, &SANDBENDER_SCAVENGERS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(scavengers)],
            Payment::from_pool(),
        ));
        resolve_top(&s)
    };
    // Declined: it stays in the graveyard.
    let s = option(&dies(), P0, 0);
    assert!(s.find_in_graveyard(P0, &SANDBENDER_SCAVENGERS).is_some());
    assert!(s.stack.is_empty() && s.pending.is_none());

    let s = option(&dies(), P0, 1);
    exiled(&s, &SANDBENDER_SCAVENGERS);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "Serra Angel's mana value is above its power 2"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Sokka, Lateral Strategist: vigilance; a card when he attacks with
/// another creature, none when he attacks alone.
#[test]
fn sokka_lateral_strategist_draws_when_attacking_with_company() {
    let attack_with = |others: bool| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[SOKKA_LATERAL_STRATEGIST, BEAR_CUB])
            .library(P0, &[FOREST])
            .build();
        let sokka = s
            .find_on_battlefield(P0, &SOKKA_LATERAL_STRATEGIST)
            .unwrap();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let attackers = if others {
            vec![sokka, bear]
        } else {
            vec![sokka]
        };
        let s = attack(&s, P0, &attackers, P1);
        assert!(!s.object(sokka).unwrap().tapped, "vigilance");
        advance_until(&s, |s| s.stack.is_empty())
    };
    assert_eq!(attack_with(false).player(P0).hand.len(), 0);
    assert_eq!(attack_with(true).player(P0).hand.len(), 1);
}

/// Sokka, Tenacious Tactician: menace and prowess, shared with other
/// Allies; an Ally token for each noncreature spell.
#[test]
fn sokka_tenacious_tactician_leads_the_allies() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SOKKA_TENACIOUS_TACTICIAN, PRETENDING_POXBEARERS, BEAR_CUB],
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let sokka = s
        .find_on_battlefield(P0, &SOKKA_TENACIOUS_TACTICIAN)
        .unwrap();
    let pox = s.find_on_battlefield(P0, &PRETENDING_POXBEARERS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(sokka, Keyword::Menace));
    assert!(s.has_keyword(pox, Keyword::Menace));
    assert!(!s.has_keyword(bear, Keyword::Menace));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 4, "the bolt, two prowess, the Ally trigger");
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.power(sokka), Some(4));
    assert_eq!(s.power(pox), Some(3));
    assert_eq!(s.power(bear), Some(2));
    let allies = named(&s, P0, "Ally Token");
    assert_eq!(allies.len(), 1);
    assert!(s.has_keyword(allies[0], Keyword::Menace), "another Ally");
}

/// Suki, Kyoshi Warrior: power equal to the creatures P0 controls; an Ally
/// token tapped and attacking whenever she attacks.
#[test]
fn suki_attacks_with_a_new_ally() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SUKI_KYOSHI_WARRIOR, BEAR_CUB])
        .build();
    let suki = s.find_on_battlefield(P0, &SUKI_KYOSHI_WARRIOR).unwrap();
    assert_eq!(s.power(suki), Some(2));
    assert_eq!(s.toughness(suki), Some(4));
    let s = resolve_top(&attack(&s, P0, &[suki], P1));
    let ally = named(&s, P0, "Ally Token")[0];
    assert!(s.object(ally).unwrap().tapped);
    assert_eq!(s.power(suki), Some(3));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 16, "Suki and the attacking Ally");
}

/// Sun Warriors: firebending X for the creatures P0 controls; "{5}: Create
/// a 1/1 white Ally creature token."
#[test]
fn sun_warriors_firebend_per_creature_and_make_allies() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SUN_WARRIORS, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let warriors = s.find_on_battlefield(P0, &SUN_WARRIORS).unwrap();
    let s = resolve_top(&attack(&s, P0, &[warriors], P1));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 3);

    let s = Scenario::new()
        .battlefield(P0, &[SUN_WARRIORS])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let warriors = s.find_on_battlefield(P0, &SUN_WARRIORS).unwrap();
    let i = ability_index(&s, warriors, "{5}");
    let s = resolve_top(&activate(&s, P0, warriors, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(named(&s, P0, "Ally Token").len(), 1);
}

/// Tolls of War: a Clue as it enters; an Ally token the first time P0
/// sacrifices a permanent during their turn, not on an opponent's turn.
#[test]
fn tolls_of_war_makes_an_ally_once_on_your_turn() {
    let s = Scenario::new()
        .hand(P0, &[TOLLS_OF_WAR])
        .permanent(P0, cards::token(&cards::token_ids::CLUE).unwrap())
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .unknown_library(P0, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &TOLLS_OF_WAR, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Clue Token").len(), 2);
    let s = crack_clue(&s);
    assert_eq!(s.stack.len(), 2, "the Clue's ability and the trigger");
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(named(&s, P0, "Ally Token").len(), 1);
    let s = crack_clue(&s);
    assert_eq!(s.stack.len(), 1, "only once each turn");

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TOLLS_OF_WAR])
        .permanent(P0, cards::token(&cards::token_ids::CLUE).unwrap())
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 1)
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = crack_clue(&s);
    assert_eq!(s.stack.len(), 1, "not during an opponent's turn");
}

/// Toph, Hardheaded Teacher: entering, P0 may discard a card to return the
/// targeted instant or sorcery card.
#[test]
fn toph_hardheaded_teacher_trades_a_card_for_a_spell() {
    let enters = || {
        let s = Scenario::new()
            .hand(P0, &[TOPH_HARDHEADED_TEACHER, FOREST])
            .graveyard(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &TOPH_HARDHEADED_TEACHER,
            vec![],
            Payment::from_pool(),
        ));
        resolve_top(&choose_targets(&s, P0, vec![Target::Object(bolt)]))
    };
    let s = choose(&enters(), P0, vec![]);
    assert!(
        s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some(),
        "declined"
    );
    assert!(s.find_in_hand(P0, &FOREST).is_some());

    let s = enters();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Toph, Hardheaded Teacher: each spell P0 casts earthbends 1, a Lesson
/// with an additional +1/+1 counter.
#[test]
fn toph_hardheaded_teacher_earthbends_more_for_lessons() {
    let s = Scenario::new()
        .battlefield(P0, &[TOPH_HARDHEADED_TEACHER, FOREST, MOUNTAIN])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT, FIREBENDING_LESSON])
        .mana(P0, ManaType::Red, 2)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    assert!(s.is_creature(forest));
    assert_eq!(s.power(forest), Some(1));
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &FIREBENDING_LESSON,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(mountain)]));
    assert!(s.is_creature(mountain));
    assert_eq!(s.power(mountain), Some(2), "Lesson: an additional counter");
}

/// Toph, the First Metalbender: nontoken artifacts P0 controls are lands
/// too (without a mana ability); at P0's end step, earthbend 2.
#[test]
fn toph_the_first_metalbender_makes_artifacts_lands_and_earthbends() {
    let s = Scenario::new()
        .battlefield(P0, &[TOPH_THE_FIRST_METALBENDER, FIRESHRIEKER])
        .battlefield(P1, &[FIRESHRIEKER])
        .permanent(P0, cards::token(&cards::token_ids::CLUE).unwrap())
        .build();
    let shrieker = s.find_on_battlefield(P0, &FIRESHRIEKER).unwrap();
    let theirs = s.find_on_battlefield(P1, &FIRESHRIEKER).unwrap();
    let clue = named(&s, P0, "Clue Token")[0];
    let is_land = |s: &GameState, id| s.characteristics(id).unwrap().is_land();
    assert!(is_land(&s, shrieker));
    assert!(!is_land(&s, clue), "a token");
    assert!(!is_land(&s, theirs), "an opponent's");
    assert!(
        s.abilities_of(shrieker)
            .iter()
            .all(|a| !matches!(a, Ability::Activated(a) if a.mana_ability))
    );

    let s = advance_until(&s, |s| s.turn.step == Step::End && s.pending.is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(shrieker)]));
    assert!(s.is_creature(shrieker));
    assert_eq!(s.power(shrieker), Some(2));
}

/// Uncle Iroh: firebending 1; Lesson spells cost {1} less.
#[test]
fn uncle_iroh_firebends_and_discounts_lessons() {
    let s = Scenario::new()
        .battlefield(P0, &[UNCLE_IROH])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[AIRBENDING_LESSON])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .library(P0, &[FOREST])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &AIRBENDING_LESSON,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert!(s.player(P0).mana_pool.is_empty(), "{{2}}{{W}} for two mana");

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[UNCLE_IROH])
        .build();
    let iroh = s.find_on_battlefield(P0, &UNCLE_IROH).unwrap();
    let s = resolve_top(&attack(&s, P0, &[iroh], P1));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Vindictive Warden: menace, firebending 1, "{3}: This creature deals 1
/// damage to each opponent."
#[test]
fn vindictive_warden_pings_each_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[VINDICTIVE_WARDEN])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let warden = s.find_on_battlefield(P0, &VINDICTIVE_WARDEN).unwrap();
    assert!(s.has_keyword(warden, Keyword::Menace));
    let i = ability_index(&s, warden, "{3}");
    let s = resolve_top(&activate(&s, P0, warden, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VINDICTIVE_WARDEN])
        .build();
    let warden = s.find_on_battlefield(P0, &VINDICTIVE_WARDEN).unwrap();
    let s = resolve_top(&attack(&s, P0, &[warden], P1));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Wandering Musicians: attacking, every creature P0 controls gets +1/+0,
/// attacking or not.
#[test]
fn wandering_musicians_pump_the_team() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WANDERING_MUSICIANS, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let musicians = s.find_on_battlefield(P0, &WANDERING_MUSICIANS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&attack(&s, P0, &[musicians], P1));
    assert_eq!(s.power(musicians), Some(3));
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.toughness(bear), Some(2));
    assert_eq!(s.power(lions), Some(2));
}

/// White Lotus Reinforcements: vigilance; other Allies P0 controls get
/// +1/+1.
#[test]
fn white_lotus_reinforcements_pump_other_allies() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[WHITE_LOTUS_REINFORCEMENTS, PRETENDING_POXBEARERS, BEAR_CUB],
        )
        .battlefield(P1, &[PRETENDING_POXBEARERS])
        .build();
    let lotus = s
        .find_on_battlefield(P0, &WHITE_LOTUS_REINFORCEMENTS)
        .unwrap();
    let pox = s.find_on_battlefield(P0, &PRETENDING_POXBEARERS).unwrap();
    let theirs = s.find_on_battlefield(P1, &PRETENDING_POXBEARERS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(lotus, Keyword::Vigilance));
    assert_eq!(s.power(lotus), Some(2));
    assert_eq!((s.power(pox), s.toughness(pox)), (Some(3), Some(2)));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.power(theirs), Some(2));
}

/// Zhao, Ruthless Admiral: firebending 2; creatures P0 controls get +1/+0
/// whenever P0 sacrifices another permanent.
#[test]
fn zhao_pumps_the_team_on_sacrifices() {
    let s = Scenario::new()
        .battlefield(P0, &[ZHAO_RUTHLESS_ADMIRAL, BEAR_CUB])
        .permanent(P0, cards::token(&cards::token_ids::CLUE).unwrap())
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 1)
        .build();
    let zhao = s.find_on_battlefield(P0, &ZHAO_RUTHLESS_ADMIRAL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&crack_clue(&s));
    assert_eq!(s.power(zhao), Some(4));
    assert_eq!(s.power(bear), Some(3));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ZHAO_RUTHLESS_ADMIRAL])
        .build();
    let zhao = s.find_on_battlefield(P0, &ZHAO_RUTHLESS_ADMIRAL).unwrap();
    let s = resolve_top(&attack(&s, P0, &[zhao], P1));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
}

/// Zuko, Conflicted: at each of P0's first main phases, a mode not chosen
/// before and 2 life; the last one sends him to the opponent.
#[test]
fn zuko_conflicted_chooses_each_mode_once() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[ZUKO_CONFLICTED])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let modes_offered = |s: &GameState| match &s.pending {
        Some(Decision::TriggerMode { available, .. }) => available.clone(),
        other => panic!("expected a mode choice, got {other:?}"),
    };
    let next = |s: &GameState| {
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::TriggerMode { .. }))
        })
    };
    let s = next(&s);
    assert_eq!(s.turn.step, Step::PrecombatMain);
    assert_eq!(modes_offered(&s), vec![0, 1, 2, 3]);
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&option(&s, P0, 0));
    assert_eq!(s.player(P0).hand.len(), hand + 1, "drew");
    assert_eq!(s.player(P0).life, 18);

    let s = next(&s);
    assert_eq!(s.turn.active_player, P0);
    assert_eq!(modes_offered(&s), vec![1, 2, 3]);
    let s = resolve_top(&option(&s, P0, 1));
    let zuko = s.find_on_battlefield(P0, &ZUKO_CONFLICTED).unwrap();
    assert_eq!(s.power(zuko), Some(3));
    assert_eq!(s.player(P0).life, 16);

    let s = next(&s);
    assert_eq!(modes_offered(&s), vec![2, 3]);
    let s = resolve_top(&option(&s, P0, 2));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).life, 14);

    let s = next(&s);
    assert_eq!(modes_offered(&s), vec![3]);
    let s = resolve_top(&option(&s, P0, 3));
    assert!(s.find_on_battlefield(P0, &ZUKO_CONFLICTED).is_none());
    assert!(s.find_on_battlefield(P1, &ZUKO_CONFLICTED).is_some());
    assert_eq!(s.player(P0).life, 12);
}

/// The +1/+1 counters on `id`.
fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Air Nomad Legacy: a Clue as it enters; creatures you control with
/// flying get +1/+1, others don't.
#[test]
fn air_nomad_legacy_makes_a_clue_and_pumps_fliers() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[AIR_NOMAD_LEGACY])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AIR_NOMAD_LEGACY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Clue Token").len(), 1);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(5), Some(5)));
    assert_eq!(s.power(theirs), Some(4));
    assert_eq!(s.power(bear), Some(2));
}

/// Cat-Owl attacking untaps target artifact or creature (not a land).
#[test]
fn cat_owl_untaps_an_artifact_or_creature_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CAT_OWL])
        .battlefield_tapped(P0, &[BEAR_CUB, FOREST])
        .build();
    let owl = s.find_on_battlefield(P0, &CAT_OWL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = attack(&s, P0, &[owl], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(forest)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not a land"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(!s.object(bear).unwrap().tapped);
    assert!(s.object(forest).unwrap().tapped);
}

/// Cruel Administrator: raid gives it a +1/+1 counter as it enters only
/// if you attacked this turn.
#[test]
fn cruel_administrator_enters_with_a_counter_after_an_attack() {
    for (attacked, counters) in [(false, 0), (true, 1)] {
        let s = Scenario::new()
            .attacked_this_turn(attacked)
            .hand(P0, &[CRUEL_ADMINISTRATOR])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &CRUEL_ADMINISTRATOR,
            vec![],
            Payment::from_pool(),
        ));
        let admin = s.find_on_battlefield(P0, &CRUEL_ADMINISTRATOR).unwrap();
        assert_eq!(plus(&s, admin), counters, "attacked: {attacked}");
    }
}

/// Cruel Administrator attacking creates a 2/2 red Soldier with
/// firebending 1.
#[test]
fn cruel_administrator_makes_a_soldier_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CRUEL_ADMINISTRATOR])
        .build();
    let admin = s.find_on_battlefield(P0, &CRUEL_ADMINISTRATOR).unwrap();
    let s = resolve_top(&attack(&s, P0, &[admin], P1));
    let soldiers = named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 1);
    assert_eq!(s.power(soldiers[0]), Some(2));
}

/// Dragonfly Swarm's power counts the noncreature, nonland cards in your
/// graveyard; dying, it draws a card only with a Lesson in your graveyard.
#[test]
fn dragonfly_swarm_counts_spells_and_draws_on_death_with_a_lesson() {
    for (graveyard, draws) in [
        (vec![FOREST, BEAR_CUB, THINK_TWICE], false),
        (vec![FOREST, BEAR_CUB, AIRBENDING_LESSON], true),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[DRAGONFLY_SWARM])
            .graveyard(P0, &graveyard)
            .hand(P0, &[LIGHTNING_BOLT])
            .library(P0, &[ISLAND])
            .mana(P0, ManaType::Red, 1)
            .build();
        let swarm = s.find_on_battlefield(P0, &DRAGONFLY_SWARM).unwrap();
        assert_eq!((s.power(swarm), s.toughness(swarm)), (Some(1), Some(3)));
        assert!(s.has_keyword(swarm, Keyword::Flying));
        let s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(swarm)],
            Payment::from_pool(),
        ));
        assert!(s.find_in_graveyard(P0, &DRAGONFLY_SWARM).is_some());
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(
            s.find_in_hand(P0, &ISLAND).is_some(),
            draws,
            "{graveyard:?}"
        );
    }
}

/// Earth Kingdom Soldier: a +1/+1 counter on each of up to two target
/// creatures you control.
#[test]
fn earth_kingdom_soldier_puts_counters_on_up_to_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, SERRA_ANGEL])
        .hand(P0, &[EARTH_KINGDOM_SOLDIER])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EARTH_KINGDOM_SOLDIER,
        vec![],
        Payment::from_pool(),
    ));
    let soldier = s.find_on_battlefield(P0, &EARTH_KINGDOM_SOLDIER).unwrap();
    assert!(s.has_keyword(soldier, Keyword::Vigilance));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![
                    Target::Object(bear),
                    Target::Object(lions),
                    Target::Object(angel)
                ],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "up to two"
    );
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bear), Target::Object(lions)],
    ));
    assert_eq!(
        (plus(&s, bear), plus(&s, lions), plus(&s, angel)),
        (1, 1, 0)
    );
}

/// Earth King's Lieutenant: entering, a counter on each other Ally
/// creature you control; then a counter on itself whenever another Ally
/// you control enters.
#[test]
fn earth_kings_lieutenant_grows_allies_and_itself() {
    let s = Scenario::new()
        .permanent(P0, cards::token(&cards::token_ids::ALLY).unwrap())
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[EARTH_KINGS_LIEUTENANT, HERMITIC_HERBALIST])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let ally = s.find_on_battlefield_named(P0, "Ally Token").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EARTH_KINGS_LIEUTENANT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let lieutenant = s.find_on_battlefield(P0, &EARTH_KINGS_LIEUTENANT).unwrap();
    assert!(s.has_keyword(lieutenant, Keyword::Trample));
    assert_eq!(
        (plus(&s, ally), plus(&s, bear), plus(&s, lieutenant)),
        (1, 0, 0)
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &HERMITIC_HERBALIST,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(plus(&s, lieutenant), 1);
    assert_eq!(plus(&s, ally), 1);
}

/// Earth Rumble Wrestlers get +1/+0 and trample once a land entered under
/// your control this turn, or while you control a land creature.
#[test]
fn earth_rumble_wrestlers_grow_with_a_land_drop_or_land_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[EARTH_RUMBLE_WRESTLERS, FOREST])
        .battlefield(P1, &[DRYAD_ARBOR])
        .hand(P0, &[MOUNTAIN])
        .build();
    let wrestlers = s.find_on_battlefield(P0, &EARTH_RUMBLE_WRESTLERS).unwrap();
    assert!(s.has_keyword(wrestlers, Keyword::Reach));
    assert_eq!(s.power(wrestlers), Some(3), "their land creature");
    assert!(!s.has_keyword(wrestlers, Keyword::Trample));
    let played = play_land(&s, P0, &MOUNTAIN);
    assert_eq!(played.power(wrestlers), Some(4));
    assert!(played.has_keyword(wrestlers, Keyword::Trample));

    let s = Scenario::new()
        .battlefield(P0, &[EARTH_RUMBLE_WRESTLERS, DRYAD_ARBOR])
        .build();
    let wrestlers = s.find_on_battlefield(P0, &EARTH_RUMBLE_WRESTLERS).unwrap();
    assert_eq!(s.power(wrestlers), Some(4));
    assert!(s.has_keyword(wrestlers, Keyword::Trample));
}

/// Earth Rumble Wrestlers: a land "entered the battlefield under your
/// control" by who controlled it as it entered (rule 110.2): one given away
/// afterwards still counts.
#[test]
fn earth_rumble_wrestlers_count_a_land_that_entered_under_your_control() {
    let s = Scenario::new()
        .battlefield(P0, &[EARTH_RUMBLE_WRESTLERS])
        .hand(P0, &[MOUNTAIN, HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .build();
    let wrestlers = s.find_on_battlefield(P0, &EARTH_RUMBLE_WRESTLERS).unwrap();
    let s = play_land(&s, P0, &MOUNTAIN);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = give_away(&s, P0, mountain);
    assert_eq!(s.power(wrestlers), Some(4));
    assert!(s.has_keyword(wrestlers, Keyword::Trample));
}

/// Earth Village Ruffians dying earthbends 2.
#[test]
fn earth_village_ruffians_earthbend_when_they_die() {
    let s = Scenario::new()
        .battlefield(P0, &[EARTH_VILLAGE_RUFFIANS, FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ruffians = s.find_on_battlefield(P0, &EARTH_VILLAGE_RUFFIANS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(ruffians)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    assert!(s.is_creature(forest));
    assert_eq!(s.power(forest), Some(2));
    assert!(s.has_keyword(forest, Keyword::Haste));
}

/// Foggy Swamp Spirit Keeper: a Spirit token when you draw your second
/// card each turn, not on the first.
#[test]
fn foggy_swamp_spirit_keeper_makes_a_spirit_on_the_second_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[FOGGY_SWAMP_SPIRIT_KEEPER])
        .hand(P0, &[THINK_TWICE, THINK_TWICE])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let keeper = s
        .find_on_battlefield(P0, &FOGGY_SWAMP_SPIRIT_KEEPER)
        .unwrap();
    assert!(s.has_keyword(keeper, Keyword::Lifelink));
    let s = resolve_top(&cast(&s, P0, &THINK_TWICE, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "the first draw");
    assert!(named(&s, P0, "Spirit Token").is_empty());
    let s = resolve_top(&cast(&s, P0, &THINK_TWICE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Spirit Token").len(), 1);
}

/// Hermitic Herbalist: one mana of any color, or two in any combination
/// that only Lesson spells can spend.
#[test]
fn hermitic_herbalist_makes_lesson_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[HERMITIC_HERBALIST])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[AIRBENDING_LESSON, THINK_TWICE])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let herbalist = s.find_on_battlefield(P0, &HERMITIC_HERBALIST).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let any = activate_for_mana(&s, P0, herbalist, 0, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(any.player(P0).mana_pool.get(ManaType::Red), 1);

    let s = activate(
        &s,
        P0,
        herbalist,
        1,
        vec![],
        Payment {
            additional: vec![AdditionalCost::ManaCombination {
                source: herbalist,
                ability: 1,
                mana: vec![ManaType::White, ManaType::Blue],
            }],
            ..Payment::default()
        },
    )
    .unwrap();
    assert!(
        try_cast(&s, P0, &THINK_TWICE, vec![], Payment::from_pool()).is_err(),
        "only Lesson spells"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &AIRBENDING_LESSON,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    exiled(&s, &BEAR_CUB);
}

/// The Lion-Turtle: 3 life as it enters; it can't attack until there are
/// three Lesson cards in your graveyard.
#[test]
fn the_lion_turtle_gains_life_and_attacks_only_with_three_lessons() {
    let s = Scenario::new()
        .hand(P0, &[THE_LION_TURTLE])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &THE_LION_TURTLE,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 23);

    for (graveyard, can_attack) in [
        (
            vec![AIRBENDING_LESSON, EARTHBENDING_LESSON, THINK_TWICE],
            false,
        ),
        (
            vec![AIRBENDING_LESSON, EARTHBENDING_LESSON, FIREBENDING_LESSON],
            true,
        ),
    ] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[THE_LION_TURTLE])
            .graveyard(P0, &graveyard)
            .build();
        let turtle = s.find_on_battlefield(P0, &THE_LION_TURTLE).unwrap();
        assert!(s.has_keyword(turtle, Keyword::Vigilance));
        let attacked = apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: turtle,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(attacked.is_ok(), can_attack, "{graveyard:?}");
    }
}

/// Beifong's Bounty Hunters: a nonland creature you control dying
/// earthbends X, its power; a land creature dying doesn't.
#[test]
fn beifongs_bounty_hunters_earthbend_by_the_dead_creatures_power() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BEIFONGS_BOUNTY_HUNTERS, BEAR_CUB, DRYAD_ARBOR, FOREST],
        )
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let arbor = s.find_on_battlefield(P0, &DRYAD_ARBOR).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(arbor)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &DRYAD_ARBOR).is_some());
    assert!(s.stack.is_empty() && s.pending.is_none(), "a land creature");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    assert!(s.is_creature(forest));
    assert_eq!(plus(&s, forest), 2);
}

/// Rule 608.2h: "that creature's power" is its power as it last existed on
/// the battlefield, counters included.
#[test]
fn beifongs_bounty_hunters_use_the_last_known_power() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BEIFONGS_BOUNTY_HUNTERS, BEAR_CUB, DRYAD_ARBOR, FOREST],
        )
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let arbor = s.find_on_battlefield(P0, &DRYAD_ARBOR).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(arbor)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &DRYAD_ARBOR).is_some());
    assert!(s.stack.is_empty() && s.pending.is_none(), "a land creature");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    assert!(s.is_creature(forest));
    assert_eq!(plus(&s, forest), 3, "the bear was a 3/3");
}

/// Bitter Work draws when you attack with a creature with power 4 or
/// greater, not with smaller ones only.
#[test]
fn bitter_work_draws_on_a_big_attack() {
    for (big, draws) in [(false, 0), (true, 1)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BITTER_WORK, SERRA_ANGEL, BEAR_CUB])
            .library(P0, &[ISLAND, ISLAND])
            .build();
        let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let attackers = if big { vec![angel, bear] } else { vec![bear] };
        let s = attack(&s, P0, &attackers, P1);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(s.player(P0).hand.len(), draws, "big: {big}");
    }
}

/// Bitter Work's exhaust earthbends 4, once, and only during your turn.
#[test]
fn bitter_work_exhausts_to_earthbend_four_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BITTER_WORK, FOREST])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let work = s.find_on_battlefield(P0, &BITTER_WORK).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, work, "Exhaust");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            work,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.is_creature(forest));
    assert_eq!(s.power(forest), Some(4));
    assert!(
        activate(
            &s,
            P0,
            work,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "only once"
    );

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BITTER_WORK, FOREST])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let work = s.find_on_battlefield(P0, &BITTER_WORK).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, work, "Exhaust");
    assert!(
        activate(
            &s,
            P0,
            work,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "only during your turn"
    );
}

/// Fire Lord Azula copies a spell you cast while she's attacking (paid
/// with her firebending mana), not otherwise.
#[test]
fn fire_lord_azula_copies_spells_while_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FIRE_LORD_AZULA])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let azula = s.find_on_battlefield(P0, &FIRE_LORD_AZULA).unwrap();
    let s = resolve_top(&attack(&s, P0, &[azula], P1));
    assert_eq!(
        s.player(P0).mana_pool.get(ManaType::Red),
        2,
        "firebending 2"
    );
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // Rule 707.10c: the copy may get new targets; keep P1.
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&resolve_top(&s));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 14, "the bolt and its copy");

    let s = Scenario::new()
        .battlefield(P0, &[FIRE_LORD_AZULA])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "not attacking");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// Fire Lord Zuko: firebending X for his power; a +1/+1 counter on each
/// creature you control when you cast a spell from exile and again when a
/// permanent you control enters from exile.
#[test]
fn fire_lord_zuko_grows_the_team_on_cards_from_exile() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FIRE_LORD_ZUKO])
        .build();
    let zuko = s.find_on_battlefield(P0, &FIRE_LORD_ZUKO).unwrap();
    let s = resolve_top(&attack(&s, P0, &[zuko], P1));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);

    let s = Scenario::new()
        .battlefield(P0, &[FIRE_LORD_ZUKO, BEAR_CUB, PLAINS])
        .hand(P0, &[AIRBENDING_LESSON, CLOUDSHIFT])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let zuko = s.find_on_battlefield(P0, &FIRE_LORD_ZUKO).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AIRBENDING_LESSON,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(plus(&s, zuko), 0);
    let exiled_bear = exiled(&s, &BEAR_CUB);
    let s = cast_from(
        &s,
        P0,
        exiled_bear,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Airbend),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    // The cast-from-exile trigger resolves first.
    let s = resolve_top(&s);
    assert_eq!(plus(&s, zuko), 1);
    // The bear enters from the stack, not from exile.
    let s = resolve_top(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.stack.is_empty());
    assert_eq!((plus(&s, zuko), plus(&s, bear)), (1, 0));
    // Cloudshift returns it from exile.
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = cast(
        &s,
        P0,
        &CLOUDSHIFT,
        vec![Target::Object(bear)],
        Payment::tap(&[plains]),
    );
    let s = resolve_top(&resolve_top(&s));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((plus(&s, zuko), plus(&s, bear)), (2, 1));
}

/// Guru Pathik finds a Lesson in the top five; casting a Lesson puts a
/// +1/+1 counter on another creature you control; other spells don't.
#[test]
fn guru_pathik_finds_lessons_and_grows_on_them() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, FOREST, MOUNTAIN])
        .battlefield(P0, &[FOREST; 4])
        .hand(P0, &[GURU_PATHIK, EARTHBENDING_LESSON, LIGHTNING_BOLT])
        .library(
            P0,
            &[
                FOREST,
                WATERBENDING_LESSON,
                BEAR_CUB,
                ISLAND,
                ISLAND,
                PLAINS,
            ],
        )
        .mana(P0, ManaType::Green, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let forest = forests[0];
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GURU_PATHIK,
        vec![],
        Payment::from_pool(),
    )));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    let lesson = s.player(P0).library[1];
    assert_eq!(candidates, &vec![lesson]);
    let s = choose(&s, P0, vec![lesson]);
    assert!(s.find_in_hand(P0, &WATERBENDING_LESSON).is_some());
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Plains"
    );

    let pathik = s.find_on_battlefield(P0, &GURU_PATHIK).unwrap();
    let s = cast(
        &s,
        P0,
        &EARTHBENDING_LESSON,
        vec![Target::Object(forest)],
        Payment::tap(&forests[1..]),
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(pathik)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(plus(&s, bear), 1);
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    );
    assert!(s.pending.is_none() && s.stack.len() == 1, "not a Lesson");
}

/// Hei Bai entering may sacrifice another creature or artifact for two
/// +1/+1 counters; declining leaves it a 3/3.
#[test]
fn hei_bai_sacrifices_for_counters_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[HEI_BAI_SPIRIT_OF_BALANCE])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &HEI_BAI_SPIRIT_OF_BALANCE,
        vec![],
        Payment::from_pool(),
    )));
    let hei_bai = s
        .find_on_battlefield(P0, &HEI_BAI_SPIRIT_OF_BALANCE)
        .unwrap();
    let declined = choose(&s, P0, vec![]);
    assert_eq!(plus(&declined, hei_bai), 0);
    assert!(declined.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(plus(&s, hei_bai), 2);
}

/// Hei Bai attacking may sacrifice an artifact (a Clue) for the counters.
#[test]
fn hei_bai_sacrifices_an_artifact_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HEI_BAI_SPIRIT_OF_BALANCE])
        .permanent(P0, cards::token(&cards::token_ids::CLUE).unwrap())
        .build();
    let hei_bai = s
        .find_on_battlefield(P0, &HEI_BAI_SPIRIT_OF_BALANCE)
        .unwrap();
    let clue = s.find_on_battlefield_named(P0, "Clue Token").unwrap();
    let s = resolve_top(&attack(&s, P0, &[hei_bai], P1));
    let s = choose(&s, P0, vec![clue]);
    assert!(s.object(clue).is_none());
    assert_eq!(plus(&s, hei_bai), 2);
}

/// Hei Bai leaving the battlefield puts its counters on target creature
/// you control.
#[test]
fn hei_bai_passes_its_counters_on_when_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[HEI_BAI_SPIRIT_OF_BALANCE, BEAR_CUB])
        .counters(
            P0,
            &HEI_BAI_SPIRIT_OF_BALANCE,
            CounterKind::PlusOnePlusOne,
            2,
        )
        .hand(P0, &[AIRBENDING_LESSON])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let hei_bai = s
        .find_on_battlefield(P0, &HEI_BAI_SPIRIT_OF_BALANCE)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AIRBENDING_LESSON,
        vec![Target::Object(hei_bai)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(plus(&s, bear), 2);
}

/// Jet entering deals damage equal to the number of creatures you control
/// to a creature an opponent controls; dying, a +1/+1 counter on each of
/// up to two target creatures (any controller).
#[test]
fn jet_deals_damage_as_he_enters_and_leaves_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, LLANOWAR_ELVES])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[JET_FREEDOM_FIGHTER, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let their_bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JET_FREEDOM_FIGHTER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(), "4 damage");

    let jet = s.find_on_battlefield(P0, &JET_FREEDOM_FIGHTER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(jet)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bear), Target::Object(their_bear)],
    ));
    assert_eq!((plus(&s, bear), plus(&s, their_bear)), (1, 1));
}

/// Katara, the Fearless: an Ally's triggered ability triggers twice; a
/// non-Ally's once.
#[test]
fn katara_the_fearless_doubles_ally_triggers() {
    let s = Scenario::new()
        .battlefield(P0, &[KATARA_THE_FEARLESS, EARTH_KINGS_LIEUTENANT])
        .hand(P0, &[HERMITIC_HERBALIST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let lieutenant = s.find_on_battlefield(P0, &EARTH_KINGS_LIEUTENANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HERMITIC_HERBALIST,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(plus(&s, lieutenant), 2);

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KATARA_THE_FEARLESS, CRUEL_ADMINISTRATOR])
        .build();
    let admin = s.find_on_battlefield(P0, &CRUEL_ADMINISTRATOR).unwrap();
    let s = attack(&s, P0, &[admin], P1);
    assert_eq!(s.stack.len(), 1, "not an Ally");
}

/// Avatar Aang: a card for each bending; after all four in a turn he
/// transforms into Aang, Master of Elements.
#[test]
fn avatar_aang_draws_for_each_bending_and_transforms_after_all_four() {
    let s = Scenario::new()
        .battlefield(P0, &[AVATAR_AANG_AANG_MASTER_OF_ELEMENTS, FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .hand(
            P0,
            &[AIRBENDING_LESSON, EARTHBENDING_LESSON, WATERBENDING_LESSON],
        )
        .library(P0, &[ISLAND; 12])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 10)
        .build();
    let aang = s
        .find_on_battlefield(P0, &AVATAR_AANG_AANG_MASTER_OF_ELEMENTS)
        .unwrap();
    assert!(s.has_keyword(aang, Keyword::Flying));
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let library = |s: &GameState| s.player(P0).library.len();
    // Airbend: the Lesson draws one, Aang one.
    let s = resolve_top(&cast(
        &s,
        P0,
        &AIRBENDING_LESSON,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(library(&s), 10);
    // Earthbend.
    let s = resolve_top(&cast(
        &s,
        P0,
        &EARTHBENDING_LESSON,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(library(&s), 9);
    // Waterbend {2}, paid with mana.
    let s = resolve_top(&cast(
        &s,
        P0,
        &WATERBENDING_LESSON,
        vec![],
        Payment::from_pool(),
    ));
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(library(&s), 5);
    assert_eq!(face_name(&s, aang), "Avatar Aang", "three of four");
    // Firebend: attacking.
    let s = advance_until(&s, |s| s.pending.is_some());
    let s = attack(&s, P0, &[aang], P1);
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(library(&s), 4);
    assert_eq!(face_name(&s, aang), "Aang, Master of Elements");
    assert_eq!(s.power(aang), Some(6));
}

/// Aang, Master of Elements: spells cost {W}{U}{B}{R}{G} less (Lightning
/// Bolt is free).
#[test]
fn aang_master_of_elements_makes_spells_cheaper() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[AVATAR_AANG_AANG_MASTER_OF_ELEMENTS])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::default(),
    ));
    assert_eq!(s.player(P1).life, 17);
}

/// At the beginning of each upkeep (the opponent's too), Aang, Master of
/// Elements may transform back: 4 life, four cards, four +1/+1 counters
/// and 4 damage to each opponent; declining keeps him as he is.
#[test]
fn aang_master_of_elements_may_transform_back_at_each_upkeep() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[AVATAR_AANG_AANG_MASTER_OF_ELEMENTS])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
        .build();
    let aang = s
        .find_on_battlefield(P0, &AVATAR_AANG_AANG_MASTER_OF_ELEMENTS)
        .unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    assert_eq!(s.turn.active_player, P1);
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert_eq!(face_name(&declined, aang), "Aang, Master of Elements");
    assert_eq!(declined.player(P0).life, 20);
    let s = option(&s, P0, 1);
    assert_eq!(face_name(&s, aang), "Avatar Aang");
    assert_eq!(s.player(P0).life, 24);
    assert_eq!(s.player(P0).hand.len(), 4);
    assert_eq!(plus(&s, aang), 4);
    assert_eq!(s.power(aang), Some(8));
    assert_eq!(s.player(P1).life, 16);
}

/// Azula, Cunning Usurper entering: the target opponent exiles a nontoken
/// creature they control (their choice) and then a nonland card from their
/// graveyard (the only one, so not asked).
fn azula_exiles() -> (GameState, Vec<ObjectId>) {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .permanent(P1, cards::token(&cards::token_ids::ALLY).unwrap())
        .graveyard(P1, &[FOREST, LIGHTNING_BOLT])
        .hand(P0, &[AZULA_CUNNING_USURPER])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 1)
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let ally = s.find_on_battlefield_named(P1, "Ally Token").unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &AZULA_CUNNING_USURPER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![ally],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a nontoken creature"
    );
    let s = choose(&s, P1, vec![angel]);
    exiled(&s, &SERRA_ANGEL);
    exiled(&s, &LIGHTNING_BOLT);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    (s, forests)
}

/// During your turn you may cast the cards exiled with Azula, with mana of
/// any type; not during an opponent's turn.
#[test]
fn azula_cunning_usurper_casts_exiled_cards_on_your_turn() {
    let (s, forests) = azula_exiles();
    let angel = exiled(&s, &SERRA_ANGEL);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let theirs = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && s.priority == Some(P0)
    });
    let theirs_bolt = exiled(&theirs, &LIGHTNING_BOLT);
    let their_turn_forests = theirs.find_all_on_battlefield(P0, &FOREST);
    assert!(
        cast_from(
            &theirs,
            P0,
            theirs_bolt,
            vec![Target::Player(P1)],
            Payment::tap(&their_turn_forests[..1])
        )
        .is_err(),
        "only during your turn"
    );
    // Green mana casts the red instant and the white creature.
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    let s = resolve_top(&cast_from(&s, P0, angel, vec![], Payment::tap(&forests)).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// "You may cast them as though they had flash": a creature exiled with
/// Azula at the beginning of combat.
#[test]
fn azula_cunning_usurper_casts_exiled_cards_as_though_they_had_flash() {
    let (s, forests) = azula_exiles();
    let angel = exiled(&s, &SERRA_ANGEL);
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let s = resolve_top(&cast_from(&s, P0, angel, vec![], Payment::tap(&forests)).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Iroh, Tea Master: a Food as he enters.
#[test]
fn iroh_tea_master_makes_food() {
    let s = Scenario::new()
        .hand(P0, &[IROH_TEA_MASTER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &IROH_TEA_MASTER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(named(&s, P0, "Food Token").len(), 1);
}

/// Iroh at the beginning of combat: giving an opponent a permanent makes
/// an Ally with a counter for each permanent you own they control;
/// declining does nothing.
#[test]
fn iroh_tea_master_gifts_a_permanent_for_an_ally() {
    let s = Scenario::new()
        .battlefield(P0, &[IROH_TEA_MASTER, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Player(P1), Target::Object(bear)],
    ));
    let declined = option(&s, P0, 0);
    assert_eq!(declined.object(bear).unwrap().controller, P0);
    assert!(named(&declined, P0, "Ally Token").is_empty());
    let s = resolve_top(&option(&s, P0, 1));
    assert_eq!(s.object(bear).unwrap().controller, P1);
    let allies = named(&s, P0, "Ally Token");
    assert_eq!(allies.len(), 1);
    assert_eq!(plus(&s, allies[0]), 1);
}

/// Iroh: if the permanent is an illegal target when the ability resolves,
/// it does nothing and you can't choose to give anything away.
#[test]
fn iroh_tea_master_does_nothing_if_the_permanent_is_gone() {
    let s = Scenario::new()
        .battlefield(P0, &[IROH_TEA_MASTER, BEAR_CUB, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = choose_targets(&s, P0, vec![Target::Player(P1), Target::Object(bear)]);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::tap(&[mountain]),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let s = resolve_top(&s);
    assert!(s.pending.is_none(), "no choice to give anything away");
    assert!(named(&s, P0, "Ally Token").is_empty());
}
