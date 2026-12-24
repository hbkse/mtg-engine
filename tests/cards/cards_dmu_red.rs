//! Dominaria United, red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Balduvian Berserker: "Enlist. When this creature dies, it deals damage
/// equal to its power to any target": its power as it last existed, the
/// enlist bonus included.
#[test]
fn balduvian_berserker_dies_dealing_its_enlisted_power() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BALDUVIAN_BERSERKER, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let berserker = s.find_on_battlefield(P0, &BALDUVIAN_BERSERKER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&attack_enlisting(
        &s,
        P0,
        &[berserker],
        &[(berserker, bears)],
        P1,
    ));
    assert_eq!(s.power(berserker), Some(3));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(berserker)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BALDUVIAN_BERSERKER).is_none());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
}

/// Coalition Warbrute: "Enlist. Trample": enlisted, its extra power
/// tramples over a small blocker.
#[test]
fn coalition_warbrute_tramples_with_its_enlisted_power() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COALITION_WARBRUTE, HILL_GIANT])
        .battlefield(P1, &[ORNITHOPTER])
        .build();
    let brute = s.find_on_battlefield(P0, &COALITION_WARBRUTE).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let s = resolve_top(&attack_enlisting(&s, P0, &[brute], &[(brute, giant)], P1));
    assert_eq!(s.power(brute), Some(6));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, thopter, brute);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20 - 4);
}

fn library_choice(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        _ => vec![],
    }
}

/// Keldon Flamesage: "Whenever this creature attacks, look at the top X
/// cards of your library, where X is this creature's power. You may exile
/// an instant or sorcery card with mana value X or less from among them.
/// ... You may cast the exiled card without paying its mana cost." Its
/// enlist bonus resolves first, so X counts it.
#[test]
fn keldon_flamesage_looks_at_as_many_cards_as_its_power() {
    let build = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[KELDON_FLAMESAGE, GRIZZLY_BEARS])
            .library(P0, &[DIVINATION, FOREST, LIGHTNING_BOLT, FOREST, MOUNTAIN])
            .build()
    };
    let s = build();
    let sage = s.find_on_battlefield(P0, &KELDON_FLAMESAGE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // Without enlisting: X = 2; Divination (mana value 3) is too big.
    let alone = resolve_top(&attack_enlisting(&s, P0, &[sage], &[], P1));
    assert!(library_choice(&alone).is_empty());
    // Enlisting the Bears: X = 4.
    let s = attack_enlisting(&s, P0, &[sage], &[(sage, bears)], P1);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    let divination = find_in_library(&s, P0, &DIVINATION).unwrap();
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let mut candidates = library_choice(&s);
    candidates.sort();
    let mut expected = vec![divination, bolt];
    expected.sort();
    assert_eq!(candidates, expected);
    let s = choose(&s, P0, vec![bolt]);
    let card = exiled(&s, &LIGHTNING_BOLT);
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Player(P1)])
            .payment(free())
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    // The Mountain wasn't looked at: still on top.
    let top = s.player(P0).library[0];
    assert_eq!(
        s.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&MOUNTAIN)
    );
}

/// Yavimaya Steelcrusher: "Enlist. {1}, Sacrifice this creature: Destroy
/// target artifact."
#[test]
fn yavimaya_steelcrusher_sacrifices_to_destroy_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[YAVIMAYA_STEELCRUSHER])
        .battlefield(P1, &[ORNITHOPTER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let crusher = s.find_on_battlefield(P0, &YAVIMAYA_STEELCRUSHER).unwrap();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let index = ability_index(&s, crusher, "Destroy target artifact");
    let s = activate(
        &s,
        P0,
        crusher,
        index,
        vec![Target::Object(thopter)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &YAVIMAYA_STEELCRUSHER).is_none());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());

    // And it enlists.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[YAVIMAYA_STEELCRUSHER, HILL_GIANT])
        .build();
    let crusher = s.find_on_battlefield(P0, &YAVIMAYA_STEELCRUSHER).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&attack_enlisting(
        &s,
        P0,
        &[crusher],
        &[(crusher, giant)],
        P1,
    ));
    assert_eq!(s.power(crusher), Some(5));
}

/// Casts the read-ahead Saga `saga` from P0's hand (paying from the pool),
/// lets it resolve and chooses `chapter` as it enters (rule 702.155b).
fn red_read_ahead(s: &GameState, saga: &OracleId, chapter: usize) -> GameState {
    let s = resolve_top(&cast(s, P0, saga, vec![], Payment::from_pool()));
    assert!(
        matches!(
            s.pending,
            Some(Decision::EnterChoice {
                kind: EnterChoiceKind::Number {
                    min: 1,
                    max: Some(3),
                },
                ..
            })
        ),
        "read ahead asks for the chapter: {:?}",
        s.pending
    );
    option(&s, P0, chapter)
}

/// The Elder Dragon War I: "This Saga deals 2 damage to each creature and
/// each opponent."
#[test]
fn the_elder_dragon_war_chapter_one_damages_creatures_and_opponents() {
    let s = Scenario::new()
        .hand(P0, &[THE_ELDER_DRAGON_WAR])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&red_read_ahead(&s, &THE_ELDER_DRAGON_WAR, 1));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.object(angel).unwrap().damage, 2);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20, "not you");
}

/// The Elder Dragon War II: "Discard any number of cards, then draw that
/// many cards."
#[test]
fn the_elder_dragon_war_chapter_two_rummages_any_number() {
    let s = Scenario::new()
        .hand(P0, &[THE_ELDER_DRAGON_WAR, SHOCK, GIANT_GROWTH, FOREST])
        .library(P0, &[ISLAND, PLAINS, SWAMP])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&red_read_ahead(&s, &THE_ELDER_DRAGON_WAR, 2));
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let growth = s.find_in_hand(P0, &GIANT_GROWTH).unwrap();
    let s = choose(&s, P0, vec![shock, growth]);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert!(s.find_in_hand(P0, &SWAMP).is_none(), "drew two");
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// The Elder Dragon War III: "Create a 4/4 red Dragon creature token with
/// flying."
#[test]
fn the_elder_dragon_war_chapter_three_makes_a_dragon() {
    let s = Scenario::new()
        .hand(P0, &[THE_ELDER_DRAGON_WAR])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&red_read_ahead(&s, &THE_ELDER_DRAGON_WAR, 3));
    let dragon = s
        .permanents()
        .find(|o| o.card.name == "Dragon Token")
        .expect("a Dragon token")
        .id;
    assert_eq!((s.power(dragon), s.toughness(dragon)), (Some(4), Some(4)));
    assert!(s.has_keyword(dragon, Keyword::Flying));
}

/// Yotia Declares War I: "Create a 0/2 colorless Thopter artifact creature
/// token with flying named Ornithopter."
#[test]
fn yotia_declares_war_chapter_one_makes_an_ornithopter() {
    let s = Scenario::new()
        .hand(P0, &[YOTIA_DECLARES_WAR])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&red_read_ahead(&s, &YOTIA_DECLARES_WAR, 1));
    let thopter = s
        .permanents()
        .find(|o| o.card.name == "Ornithopter")
        .expect("an Ornithopter token");
    assert!(thopter.card.subtypes.iter().any(|t| t == "Thopter"));
    let id = thopter.id;
    assert_eq!((s.power(id), s.toughness(id)), (Some(0), Some(2)));
    assert!(s.has_keyword(id, Keyword::Flying));
}

/// Yotia Declares War II: "Tap any number of untapped artifacts you
/// control. When you do, this Saga deals that much damage to target
/// creature or planeswalker."
#[test]
fn yotia_declares_war_chapter_two_taps_artifacts_for_damage() {
    let s = Scenario::new()
        .hand(P0, &[YOTIA_DECLARES_WAR])
        .battlefield(P0, &[SOL_RING, MIND_STONE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 2)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&red_read_ahead(&s, &YOTIA_DECLARES_WAR, 2));
    let s = choose(&s, P0, vec![ring, stone]);
    assert!(s.object(ring).unwrap().tapped && s.object(stone).unwrap().tapped);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

/// Yotia Declares War III: "Up to one target artifact you control becomes
/// an artifact creature with base power and toughness 4/4 until end of
/// turn."
#[test]
fn yotia_declares_war_chapter_three_animates_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[YOTIA_DECLARES_WAR])
        .battlefield(P0, &[SOL_RING])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let s = red_read_ahead(&s, &YOTIA_DECLARES_WAR, 3);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    let chars = s.characteristics(ring).unwrap();
    assert!(chars.types.contains(&CardType::Creature));
    assert!(chars.types.contains(&CardType::Artifact));
    assert_eq!((s.power(ring), s.toughness(ring)), (Some(4), Some(4)));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(
        !s.characteristics(ring)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
}

/// Defiler of Instinct: "As an additional cost to cast red permanent
/// spells, you may pay 2 life. Those spells cost {R} less ... Whenever you
/// cast a red permanent spell, this creature deals 1 damage to any target."
#[test]
fn defiler_of_instinct_pays_life_for_red_and_pings() {
    let s = Scenario::new()
        .battlefield(P0, &[DEFILER_OF_INSTINCT])
        .hand(P0, &[SQUEE_DUBIOUS_MONARCH])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let defiler = s.find_on_battlefield(P0, &DEFILER_OF_INSTINCT).unwrap();
    let s = cast(
        &s,
        P0,
        &SQUEE_DUBIOUS_MONARCH,
        vec![],
        Payment {
            additional: vec![AdditionalCost::LifeForReduction(defiler)],
            ..Payment::from_pool()
        },
    );
    assert_eq!(s.player(P0).life, 18);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);
}

/// Squee, Dubious Monarch: "Haste. Whenever Squee attacks, create a 1/1 red
/// Goblin creature token that's tapped and attacking. You may cast this card
/// from your graveyard by paying {3}{R} and exiling four other cards from
/// your graveyard rather than paying its mana cost."
#[test]
fn squee_makes_goblins_and_returns_from_the_graveyard() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SQUEE_DUBIOUS_MONARCH])
        .build();
    let squee = s.find_on_battlefield(P0, &SQUEE_DUBIOUS_MONARCH).unwrap();
    let s = resolve_top(&attack(&s, P0, &[squee], P1));
    let goblin = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Goblin Token")
        .unwrap();
    assert!(goblin.tapped);
    assert!(goblin.attacking.is_some());

    let s = Scenario::new()
        .graveyard(P0, &[SQUEE_DUBIOUS_MONARCH, FOREST, ISLAND, SWAMP, PLAINS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let squee = s.find_in_graveyard(P0, &SQUEE_DUBIOUS_MONARCH).unwrap();
    let others: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| *id != squee)
        .collect();
    let pay = |exiled: &[ObjectId]| Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: exiled.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::from_pool()
    };
    assert!(
        cast_from(&s, P0, squee, vec![], pay(&others[..3])).is_err(),
        "four cards"
    );
    let s = resolve_top(&cast_from(&s, P0, squee, vec![], pay(&others)).unwrap());
    assert!(s.find_on_battlefield(P0, &SQUEE_DUBIOUS_MONARCH).is_some());
    assert_eq!(s.exile.len(), 4);
}

/// Temporal Firestorm: "Kicker {1}{W} and/or {1}{U}. Choose up to X
/// creatures and/or planeswalkers you control, where X is the number of
/// times this spell was kicked. Those permanents phase out. Temporal
/// Firestorm deals 5 damage to each creature and each planeswalker."
#[test]
fn temporal_firestorm_phases_out_one_per_kick() {
    let s = Scenario::new()
        .hand(P0, &[TEMPORAL_FIRESTORM])
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[CRAW_WURM])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &TEMPORAL_FIRESTORM,
        vec![],
        Payment {
            additional: vec![AdditionalCost::KickerAt(0)],
            ..Payment::from_pool()
        },
    );
    let s = resolve_top(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![giant, bears],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "kicked once: one"
    );
    let s = choose(&s, P0, vec![giant]);
    assert!(s.object(giant).unwrap().phased_out.is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &CRAW_WURM).is_some());
}

/// Pays from the pool and kicks once.
fn kicked_pool() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    }
}

/// Flowstone Infusion: "Target creature gets +2/-2 until end of turn."
#[test]
fn flowstone_infusion_gives_plus_two_minus_two() {
    let s = Scenario::new()
        .hand(P0, &[FLOWSTONE_INFUSION, FLOWSTONE_INFUSION])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLOWSTONE_INFUSION,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(5), Some(1)));
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLOWSTONE_INFUSION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Furious Bellow: "Target creature gets +3/+0 and gains first strike until
/// end of turn. Scry 1."
#[test]
fn furious_bellow_pumps_grants_first_strike_and_scries() {
    let s = Scenario::new()
        .hand(P0, &[FURIOUS_BELLOW])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FURIOUS_BELLOW,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(2)));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    assert!(is_scrying(&s));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.oracle_id,
        Some(ISLAND)
    );
}

/// Jaya's Firenado: "deals 5 damage to target creature or planeswalker.
/// Scry 1."
#[test]
fn jayas_firenado_deals_five_to_a_creature_but_not_a_player() {
    let s = Scenario::new()
        .hand(P0, &[JAYAS_FIRENADO])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &JAYAS_FIRENADO,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &JAYAS_FIRENADO,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(is_scrying(&s));
    let s = keep_all(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Hurloon Battle Hymn: "deals 4 damage to target creature or planeswalker.
/// If this spell was kicked, you gain 4 life."
#[test]
fn hurloon_battle_hymn_gains_life_only_when_kicked() {
    let build = || {
        Scenario::new()
            .hand(P0, &[HURLOON_BATTLE_HYMN])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Red, 3)
            .mana(P0, ManaType::White, 1)
            .build()
    };
    let s = build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &HURLOON_BATTLE_HYMN,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(plain.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(plain.player(P0).life, 20);
    let kicked = resolve_top(&cast(
        &s,
        P0,
        &HURLOON_BATTLE_HYMN,
        vec![Target::Object(angel)],
        kicked_pool(),
    ));
    assert!(kicked.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(kicked.player(P0).life, 24);
}

/// Fires of Victory: "If this spell was kicked, draw a card. Fires of
/// Victory deals damage to target creature or planeswalker equal to the
/// number of cards in your hand."
#[test]
fn fires_of_victory_counts_cards_in_hand_after_the_kicked_draw() {
    let build = || {
        Scenario::new()
            .hand(P0, &[FIRES_OF_VICTORY, FOREST, ISLAND])
            .battlefield(P1, &[HILL_GIANT])
            .library(P0, &[SWAMP])
            .mana(P0, ManaType::Red, 4)
            .mana(P0, ManaType::Blue, 1)
            .build()
    };
    let s = build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &FIRES_OF_VICTORY,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(plain.object(giant).unwrap().damage, 2);
    let kicked = resolve_top(&cast(
        &s,
        P0,
        &FIRES_OF_VICTORY,
        vec![Target::Object(giant)],
        kicked_pool(),
    ));
    assert!(kicked.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(kicked.find_in_hand(P0, &SWAMP).is_some());
}

/// Flowstone Kavu: "Menace. {R}: This creature gets +1/-1 until end of turn."
#[test]
fn flowstone_kavu_firebreathes_at_a_cost_in_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[FLOWSTONE_KAVU])
        .mana(P0, ManaType::Red, 1)
        .build();
    let kavu = s.find_on_battlefield(P0, &FLOWSTONE_KAVU).unwrap();
    assert!(s.has_keyword(kavu, Keyword::Menace));
    let i = ability_index(&s, kavu, "gets +1/-1");
    let s = resolve_top(&activate(&s, P0, kavu, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(kavu), s.toughness(kavu)), (Some(3), Some(2)));
}

/// Goblin Picker: "{R}, {T}, Discard a card: Draw a card."
#[test]
fn goblin_picker_rummages() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_PICKER])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let picker = s.find_on_battlefield(P0, &GOBLIN_PICKER).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, picker, "Draw a card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            picker,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.object(picker).unwrap().tapped);
}

/// Hurler Cyclops: "{1}, Sacrifice another creature: This creature deals 1
/// damage to any target."
#[test]
fn hurler_cyclops_sacrifices_another_creature_to_ping() {
    let s = Scenario::new()
        .battlefield(P0, &[HURLER_CYCLOPS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let cyclops = s.find_on_battlefield(P0, &HURLER_CYCLOPS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, cyclops, "deals 1 damage");
    let sac = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    // "Another" creature: not itself.
    assert!(activate(&s, P0, cyclops, i, vec![Target::Player(P1)], sac(cyclops)).is_err());
    let s =
        resolve_top(&activate(&s, P0, cyclops, i, vec![Target::Player(P1)], sac(bears)).unwrap());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).life, 19);
}

/// Smash to Dust: "Choose one — Destroy target artifact. Destroy target
/// creature with defender. 1 damage to each creature your opponents control."
#[test]
fn smash_to_dust_modes() {
    let s = Scenario::new()
        .hand(P0, &[SMASH_TO_DUST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SOL_RING, CINDER_WALL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let wall = s.find_on_battlefield(P1, &CINDER_WALL).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mode = |m: usize, targets: Vec<Target>| {
        let card = s.find_in_hand(P0, &SMASH_TO_DUST).unwrap();
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets)
                .payment(Payment::from_pool())
                .mode(Some(m))
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let s0 = resolve_top(&mode(0, vec![Target::Object(ring)]).unwrap());
    assert!(s0.find_on_battlefield(P1, &SOL_RING).is_none());
    // Refused: a creature isn't an artifact.
    assert!(mode(0, vec![Target::Object(wall)]).is_err());
    let s1 = resolve_top(&mode(1, vec![Target::Object(wall)]).unwrap());
    assert!(s1.find_on_battlefield(P1, &CINDER_WALL).is_none());
    // Refused: no defender.
    assert!(mode(1, vec![Target::Object(theirs)]).is_err());
    let s2 = resolve_top(&mode(2, vec![]).unwrap());
    assert_eq!(s2.object(theirs).unwrap().damage, 1);
    assert_eq!(s2.object(wall).unwrap().damage, 1);
    assert_eq!(s2.object(mine).unwrap().damage, 0);
}

fn is_scrying(s: &GameState) -> bool {
    matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    )
}

/// Warhost's Frenzy: "Creatures you control get +2/+0 until end of turn. If
/// this spell was kicked, whenever a creature you control dies this turn,
/// draw a card."
#[test]
fn warhosts_frenzy_pumps_and_draws_only_when_kicked() {
    let build = || {
        Scenario::new()
            .hand(P0, &[WARHOSTS_FRENZY, LIGHTNING_BOLT])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST, ISLAND])
            .mana(P0, ManaType::Red, 5)
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    for kicked in [false, true] {
        let s = build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let payment = if kicked {
            kicked_pool()
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&cast(&s, P0, &WARHOSTS_FRENZY, vec![], payment));
        assert_eq!(s.power(bears), Some(4));
        let hand = s.player(P0).hand.len();
        let s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
        // The Bolt left the hand; a kicked Frenzy drew a card for the death.
        assert_eq!(
            s.player(P0).hand.len(),
            if kicked { hand } else { hand - 1 }
        );
    }
}

/// Twinferno: "Choose one — When you cast your next instant or sorcery
/// spell this turn, copy that spell. You may choose new targets for the
/// copy. • Target creature you control gains double strike until end of turn."
#[test]
fn twinferno_copies_the_next_instant_or_gives_double_strike() {
    let s = Scenario::new()
        .hand(P0, &[TWINFERNO, LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mode = |s: &GameState, m: usize, targets: Vec<Target>| {
        cast_mode(s, P0, &TWINFERNO, targets, Payment::from_pool(), Some(m))
    };
    let s1 = resolve_top(&mode(&s, 1, vec![Target::Object(bears)]));
    assert!(s1.has_keyword(bears, Keyword::DoubleStrike));
    let s0 = resolve_top(&mode(&s, 0, vec![]));
    let s0 = cast(
        &s0,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // The delayed trigger copies the Bolt above it.
    assert_eq!(s0.stack.len(), 2);
    let mut s0 = resolve_top(&s0);
    while !s0.stack.is_empty() || s0.pending.is_some() {
        s0 = match s0.pending.clone() {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                player,
                ..
            }) => choose_targets(&s0, player, vec![Target::Player(P1)]),
            Some(other) => panic!("unexpected decision {other:?}"),
            None => resolve_top(&s0),
        };
    }
    assert_eq!(s0.player(P1).life, 14);
}

/// Meria's Outrider: "Reach. Domain — When this creature enters, it deals
/// damage to each opponent equal to the number of basic land types among
/// lands you control."
#[test]
fn merias_outrider_deals_domain_damage() {
    let build = |lands: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[MERIAS_OUTRIDER])
            .battlefield(P0, lands)
            .mana(P0, ManaType::Red, 5)
            .build()
    };
    let s = build(&[MOUNTAIN]);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &MERIAS_OUTRIDER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P1).life, 19);
    let s = build(&[MOUNTAIN, FOREST, ISLAND, MOUNTAIN]);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &MERIAS_OUTRIDER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P1).life, 17);
    let outrider = s.find_on_battlefield(P0, &MERIAS_OUTRIDER).unwrap();
    assert!(s.has_keyword(outrider, Keyword::Reach));
}

/// Shivan Devastator: "Flying, haste. This creature enters with X +1/+1
/// counters on it."
#[test]
fn shivan_devastator_enters_with_x_counters() {
    let s = Scenario::new()
        .hand(P0, &[SHIVAN_DEVASTATOR])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &SHIVAN_DEVASTATOR,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let dragon = s.find_on_battlefield(P0, &SHIVAN_DEVASTATOR).unwrap();
    assert_eq!((s.power(dragon), s.toughness(dragon)), (Some(3), Some(3)));
    assert!(s.has_keyword(dragon, Keyword::Flying));
    assert!(s.has_keyword(dragon, Keyword::Haste));
}

/// Viashino Branchrider: "Kicker {2}{G}. Haste. If this creature was kicked,
/// it enters with two +1/+1 counters on it. {2}{R}: +2/+0 until end of turn."
#[test]
fn viashino_branchrider_enters_bigger_when_kicked_and_pumps() {
    let build = || {
        Scenario::new()
            .hand(P0, &[VIASHINO_BRANCHRIDER])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    let plain = resolve_top(&cast(
        &build(),
        P0,
        &VIASHINO_BRANCHRIDER,
        vec![],
        Payment::from_pool(),
    ));
    let rider = plain
        .find_on_battlefield(P0, &VIASHINO_BRANCHRIDER)
        .unwrap();
    assert_eq!(plain.power(rider), Some(1));
    let s = resolve_top(&cast(
        &build(),
        P0,
        &VIASHINO_BRANCHRIDER,
        vec![],
        kicked_pool(),
    ));
    let rider = s.find_on_battlefield(P0, &VIASHINO_BRANCHRIDER).unwrap();
    assert_eq!((s.power(rider), s.toughness(rider)), (Some(3), Some(3)));
    assert!(s.has_keyword(rider, Keyword::Haste));
    let s = Scenario::new()
        .battlefield(P0, &[VIASHINO_BRANCHRIDER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let rider = s.find_on_battlefield(P0, &VIASHINO_BRANCHRIDER).unwrap();
    let i = ability_index(&s, rider, "+2/+0");
    let s = resolve_top(&activate(&s, P0, rider, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(rider), Some(3));
}

/// Electrostatic Infantry: "Whenever you cast an instant or sorcery spell,
/// put a +1/+1 counter on this creature."
#[test]
fn electrostatic_infantry_grows_on_instants_and_sorceries_only() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .battlefield(P0, &[ELECTROSTATIC_INFANTRY])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let infantry = s.find_on_battlefield(P0, &ELECTROSTATIC_INFANTRY).unwrap();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.power(infantry), Some(1), "a creature spell doesn't count");
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(
        (s.power(infantry), s.toughness(infantry)),
        (Some(2), Some(3))
    );
}

/// Ghitu Amplifier: "Kicker {2}{U}. When this creature enters, if it was
/// kicked, return target creature an opponent controls to its owner's hand.
/// Whenever you cast an instant or sorcery spell, +2/+0 until end of turn."
#[test]
fn ghitu_amplifier_bounces_when_kicked_and_pumps_on_spells() {
    let build = || {
        Scenario::new()
            .hand(P0, &[GHITU_AMPLIFIER, LIGHTNING_BOLT])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Red, 3)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &GHITU_AMPLIFIER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(plain.pending.is_none() && plain.stack.is_empty());
    assert!(plain.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let s = resolve_top(&cast(&s, P0, &GHITU_AMPLIFIER, vec![], kicked_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    // The pump on an instant.
    let amp = s.find_on_battlefield(P0, &GHITU_AMPLIFIER).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(amp), Some(3));
}

/// Keldon Strike Team: "Kicker {1}{W}. When this creature enters, if it was
/// kicked, create two 1/1 white Soldier creature tokens. As long as this
/// creature entered this turn, creatures you control have haste."
#[test]
fn keldon_strike_team_gives_haste_the_turn_it_enters() {
    let build = || {
        Scenario::new()
            .hand(P0, &[KELDON_STRIKE_TEAM])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 3)
            .mana(P0, ManaType::White, 2)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.has_keyword(bears, Keyword::Haste));
    let plain = resolve_top(&cast(
        &s,
        P0,
        &KELDON_STRIKE_TEAM,
        vec![],
        Payment::from_pool(),
    ));
    assert!(plain.stack.is_empty());
    let team = plain.find_on_battlefield(P0, &KELDON_STRIKE_TEAM).unwrap();
    assert!(plain.has_keyword(bears, Keyword::Haste));
    assert!(plain.has_keyword(team, Keyword::Haste));
    let soldiers = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.name == "Soldier Token")
            .count()
    };
    assert_eq!(soldiers(&plain), 0);
    let kicked = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &KELDON_STRIKE_TEAM,
        vec![],
        kicked_pool(),
    )));
    assert_eq!(soldiers(&kicked), 2);
    let token = kicked
        .permanents()
        .find(|o| o.card.name == "Soldier Token")
        .unwrap()
        .id;
    assert!(kicked.has_keyword(token, Keyword::Haste));
    // Past the turn it entered, it grants nothing.
    let later = Scenario::new()
        .battlefield(P0, &[KELDON_STRIKE_TEAM, GRIZZLY_BEARS])
        .build();
    let bears = later.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!later.has_keyword(bears, Keyword::Haste));
}

/// Molten Monstrosity: "This spell costs {X} less to cast, where X is the
/// greatest power among creatures you control."
#[test]
fn molten_monstrosity_costs_less_by_greatest_power() {
    let build = |mana: u32| {
        Scenario::new()
            .hand(P0, &[MOLTEN_MONSTROSITY])
            .battlefield(P0, &[HILL_GIANT])
            .mana(P0, ManaType::Red, mana)
            .build()
    };
    // Hill Giant has power 3: {7}{R} costs {4}{R}.
    assert!(
        try_cast(
            &build(4),
            P0,
            &MOLTEN_MONSTROSITY,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &build(5),
        P0,
        &MOLTEN_MONSTROSITY,
        vec![],
        Payment::from_pool(),
    ));
    let m = s.find_on_battlefield(P0, &MOLTEN_MONSTROSITY).unwrap();
    assert!(s.has_keyword(m, Keyword::Trample));
}

/// Phoenix Chick: "Flying, haste. This creature can't block. Whenever you
/// attack with three or more creatures, you may pay {R}{R}. If you do,
/// return this card from your graveyard to the battlefield tapped and
/// attacking with a +1/+1 counter on it."
#[test]
fn phoenix_chick_returns_when_attacking_with_three_and_paying() {
    let build = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
            .graveyard(P0, &[PHOENIX_CHICK])
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let s = build();
    let attackers: Vec<ObjectId> = [GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL]
        .iter()
        .map(|c| s.find_on_battlefield(P0, c).unwrap())
        .collect();
    // Two attackers: no trigger.
    let two = attack(&s, P0, &attackers[..2], P1);
    assert!(two.stack.is_empty());
    // Three, declining the payment.
    let three = attack(&s, P0, &attackers, P1);
    assert_eq!(three.stack.len(), 1);
    let declined = pay(&resolve_top(&three), P0, None);
    assert!(declined.find_in_graveyard(P0, &PHOENIX_CHICK).is_some());
    // Paying.
    let paid = pay(&resolve_top(&three), P0, Some(Payment::from_pool()));
    let chick = paid.find_on_battlefield(P0, &PHOENIX_CHICK).unwrap();
    let o = paid.object(chick).unwrap();
    assert!(o.tapped);
    assert!(o.attacking.is_some(), "returned attacking");
    assert_eq!(
        (paid.power(chick), paid.toughness(chick)),
        (Some(2), Some(2))
    );
}

/// Phoenix Chick can't block.
#[test]
fn phoenix_chick_cant_block() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[PHOENIX_CHICK])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let chick = s.find_on_battlefield(P1, &PHOENIX_CHICK).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: chick,
                attacker: bears,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err());
}

/// Radha's Firebrand: "Whenever this creature attacks, target creature
/// defending player controls with power less than this creature's power
/// can't block this turn. Domain — {5}{R}: +2/+2 until end of turn. This
/// ability costs {1} less for each basic land type among lands you
/// control. Activate only once each turn."
#[test]
fn radhas_firebrand_stops_a_smaller_creature_from_blocking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RADHAS_FIREBRAND])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let firebrand = s.find_on_battlefield(P0, &RADHAS_FIREBRAND).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[firebrand], P1);
    // Power 3: the Giant isn't less, so it isn't a legal target.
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
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let refused = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: firebrand,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(refused(bears).is_err());
    assert!(refused(giant).is_ok());
}

#[test]
fn radhas_firebrand_pump_costs_less_per_basic_land_type_once_a_turn() {
    // Mountain and Forest: {5}{R} costs {3}{R}.
    let s = Scenario::new()
        .battlefield(P0, &[RADHAS_FIREBRAND, MOUNTAIN, FOREST])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Red, 4)
        .build();
    let firebrand = s.find_on_battlefield(P0, &RADHAS_FIREBRAND).unwrap();
    let i = ability_index(&s, firebrand, "+2/+2");
    let s = resolve_top(&activate(&s, P0, firebrand, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        (s.power(firebrand), s.toughness(firebrand)),
        (Some(5), Some(3))
    );
    assert!(activate(&s, P0, firebrand, i, vec![], Payment::from_pool()).is_err());
}

/// Rundvelt Hordemaster: "Other Goblins you control get +1/+1. Whenever
/// this creature or another Goblin you control dies, exile the top card of
/// your library. If it's a Goblin creature card, you may cast that card
/// until the end of your next turn."
#[test]
fn rundvelt_hordemaster_pumps_other_goblins_and_casts_exiled_goblins() {
    let build = |top: OracleId| {
        Scenario::new()
            .battlefield(
                P0,
                &[RUNDVELT_HORDEMASTER, COURAGEOUS_GOBLIN, GRIZZLY_BEARS],
            )
            .hand(P0, &[LIGHTNING_BOLT])
            .library(P0, &[top, FOREST])
            .mana(P0, ManaType::Red, 3)
            .build()
    };
    let s = build(COURAGEOUS_GOBLIN);
    let master = s.find_on_battlefield(P0, &RUNDVELT_HORDEMASTER).unwrap();
    let goblin = s.find_on_battlefield(P0, &COURAGEOUS_GOBLIN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(goblin), Some(3));
    assert_eq!(s.power(master), Some(1), "not itself");
    assert_eq!(s.power(bears), Some(2), "not a Goblin");
    // Another Goblin dies: the top card is a Goblin creature card.
    let killed = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(goblin)],
        Payment::from_pool(),
    );
    let killed = resolve_top(&resolve_top(&killed));
    let killed = if killed.pending.is_some() {
        option(&killed, P0, 1)
    } else {
        killed
    };
    let exiled_goblin = exiled(&killed, &COURAGEOUS_GOBLIN);
    assert!(
        cast_from(&killed, P0, exiled_goblin, vec![], Payment::from_pool()).is_ok(),
        "may cast the exiled Goblin"
    );
    // Not a Goblin on top: exiled, but no permission.
    let s = build(GRIZZLY_BEARS);
    let master = s.find_on_battlefield(P0, &RUNDVELT_HORDEMASTER).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(master)],
        Payment::from_pool(),
    )));
    let bears = exiled(&s, &GRIZZLY_BEARS);
    assert!(cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err());
}

/// Sprouting Goblin: "Kicker {G}. When this creature enters, if it was
/// kicked, search your library for a land card with a basic land type,
/// reveal it, put it into your hand, then shuffle. {R}, {T}, Sacrifice a
/// land: Draw a card."
#[test]
fn sprouting_goblin_searches_when_kicked() {
    let build = || {
        Scenario::new()
            .hand(P0, &[SPROUTING_GOBLIN])
            .library(P0, &[LIGHTNING_BOLT, MOUNTAIN, ISLAND])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let plain = resolve_top(&cast(
        &build(),
        P0,
        &SPROUTING_GOBLIN,
        vec![],
        Payment::from_pool(),
    ));
    assert!(plain.stack.is_empty() && plain.pending.is_none());
    let s = resolve_top(&cast(
        &build(),
        P0,
        &SPROUTING_GOBLIN,
        vec![],
        kicked_pool(),
    ));
    let s = resolve_top(&s);
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn sprouting_goblin_sacrifices_a_land_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[SPROUTING_GOBLIN, FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let goblin = s.find_on_battlefield(P0, &SPROUTING_GOBLIN).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, goblin, "Sacrifice a land");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            goblin,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// In Thrall to the Pit: "Kicker {2}{B}. Gain control of target creature
/// until end of turn. Untap that creature. It gains haste until end of
/// turn. If this spell was kicked, sacrifice that creature at the
/// beginning of the next end step."
#[test]
fn in_thrall_to_the_pit_steals_and_sacrifices_when_kicked() {
    let build = || {
        Scenario::new()
            .hand(P0, &[IN_THRALL_TO_THE_PIT])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 4)
            .mana(P0, ManaType::Black, 3)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &IN_THRALL_TO_THE_PIT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(plain.object(bears).unwrap().controller, P0);
    assert!(plain.has_keyword(bears, Keyword::Haste));
    assert!(!plain.object(bears).unwrap().tapped);
    let plain = through_end_step(&plain);
    assert!(plain.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let kicked = resolve_top(&cast(
        &s,
        P0,
        &IN_THRALL_TO_THE_PIT,
        vec![Target::Object(bears)],
        kicked_pool(),
    ));
    let kicked = through_end_step(&kicked);
    assert!(kicked.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(kicked.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// In Thrall to the Pit (ruling; rule 701.21a): if you no longer control
/// the creature when the delayed trigger resolves, it isn't sacrificed.
#[test]
fn in_thrall_to_the_pit_cant_sacrifice_a_creature_given_back() {
    let s = Scenario::new()
        .hand(P0, &[IN_THRALL_TO_THE_PIT])
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &IN_THRALL_TO_THE_PIT,
        vec![Target::Object(bears)],
        kicked_pool(),
    ));
    let s = give_away(&s, P0, bears);
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Ragefire Hellkite: "Flying. Whenever this creature attacks, you may
/// sacrifice another creature. If you do, this creature gains double
/// strike until end of turn."
#[test]
fn ragefire_hellkite_sacrifices_for_double_strike() {
    let build = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[RAGEFIRE_HELLKITE, GRIZZLY_BEARS])
            .build()
    };
    let s = build();
    let kite = s.find_on_battlefield(P0, &RAGEFIRE_HELLKITE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let declined = resolve_top(&attack(&s, P0, &[kite], P1));
    let declined = choose(&declined, P0, vec![]);
    assert!(!declined.has_keyword(kite, Keyword::DoubleStrike));
    assert!(declined.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let paid = resolve_top(&attack(&s, P0, &[kite], P1));
    let paid = choose(&paid, P0, vec![bears]);
    assert!(paid.has_keyword(kite, Keyword::DoubleStrike));
    assert!(paid.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Chaotic Transformation: exile up to one target of each of five types;
/// for each, its controller reveals until a card sharing a card type, puts
/// it onto the battlefield, then shuffles.
#[test]
fn chaotic_transformation_replaces_permanents_with_cards_of_the_same_type() {
    let s = Scenario::new()
        .hand(P0, &[CHAOTIC_TRANSFORMATION])
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .library(P1, &[ISLAND, MIND_STONE, HILL_GIANT, SWAMP])
        .library(P0, &[SERRA_ANGEL, MOUNTAIN])
        .mana(P0, ManaType::Red, 6)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHAOTIC_TRANSFORMATION,
        vec![
            Target::Object(ring),
            Target::Object(bears),
            Target::Unchosen,
            Target::Unchosen,
            Target::Object(forest),
        ],
        Payment::from_pool(),
    ));
    // Of their two, they choose the one to reveal for first.
    let exiled = exiled_owned_by(&s, P1);
    assert_eq!(exiled.len(), 2);
    let s = choose(&s, P1, vec![exiled[0]]);
    // Their artifact became the first artifact in their library, their
    // creature the first creature.
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &MIND_STONE).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    // Mine: the land became the first land card of my library (Mountain
    // after the Angel).
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
    assert!(find_in_library(&s, P0, &SERRA_ANGEL).is_some());
}

/// Chaotic Transformation: an artifact creature chosen as both the artifact
/// and the creature target is one permanent exiled, so its controller
/// reveals for it once.
#[test]
fn chaotic_transformation_reveals_once_for_a_permanent_targeted_twice() {
    let s = Scenario::new()
        .hand(P0, &[CHAOTIC_TRANSFORMATION])
        .battlefield(P1, &[ORNITHOPTER])
        .library(P1, &[MIND_STONE, HILL_GIANT])
        .mana(P0, ManaType::Red, 6)
        .build();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHAOTIC_TRANSFORMATION,
        vec![
            Target::Object(thopter),
            Target::Object(thopter),
            Target::Unchosen,
            Target::Unchosen,
            Target::Unchosen,
        ],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert!(s.find_on_battlefield(P1, &MIND_STONE).is_some());
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_none(),
        "only one card for the one permanent exiled"
    );
}

/// Chaotic Transformation: a player who lost several permanents chooses, each
/// time, which one they reveal for next (ruling of 2022-09-09).
#[test]
fn chaotic_transformation_lets_the_player_choose_the_order() {
    for (first, second_card) in [(SOL_RING, HILL_GIANT), (GRIZZLY_BEARS, MIND_STONE)] {
        let s = Scenario::new()
            .hand(P0, &[CHAOTIC_TRANSFORMATION])
            .battlefield(P0, &[FOREST])
            .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
            .library(P0, &[MOUNTAIN])
            .library(P1, &[ORNITHOPTER, HILL_GIANT, MIND_STONE])
            .mana(P0, ManaType::Red, 6)
            .build();
        let at = |p, c: &OracleId| Target::Object(s.find_on_battlefield(p, c).unwrap());
        let targets = vec![
            at(P1, &SOL_RING),
            at(P1, &GRIZZLY_BEARS),
            Target::Unchosen,
            Target::Unchosen,
            at(P0, &FOREST),
        ];
        let payment = Payment::from_pool();
        let s = resolve_top(&cast(&s, P0, &CHAOTIC_TRANSFORMATION, targets, payment));
        // P0 lost one permanent: nothing to choose.
        assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
        let exiled = exiled_owned_by(&s, P1)
            .into_iter()
            .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&first))
            .unwrap();
        let s = choose(&s, P1, vec![exiled]);
        assert!(s.pending.is_none(), "one left");
        assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_some());
        assert!(s.find_on_battlefield(P1, &second_card).is_some());
        assert_eq!(s.player(P1).library.len(), 1);
    }
}

/// Chaotic Transformation: the card types are those the permanent had as it
/// last existed on the battlefield, not the exiled card's.
#[test]
fn chaotic_transformation_looks_at_the_permanent_as_it_was() {
    let s = Scenario::new()
        .hand(P0, &[CHAOTIC_TRANSFORMATION])
        .battlefield(P0, &[MISHRAS_GROUNDBREAKER, FOREST])
        .library(P0, &[SERRA_ANGEL, MOUNTAIN])
        .mana(P0, ManaType::Red, 6)
        .build();
    let forest = Target::Object(s.find_on_battlefield(P0, &FOREST).unwrap());
    let breaker = s.find_on_battlefield(P0, &MISHRAS_GROUNDBREAKER).unwrap();
    let animated = activate(&s, P0, breaker, 0, vec![forest], Payment::default()).unwrap();
    let s = resolve_top(&animated);
    let mut targets = vec![Target::Unchosen; 4];
    targets.push(forest);
    let payment = Payment::from_pool();
    let s = resolve_top(&cast(&s, P0, &CHAOTIC_TRANSFORMATION, targets, payment));
    assert!(
        s.find_on_battlefield(P0, &SERRA_ANGEL).is_some(),
        "the Forest was a creature too"
    );
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
}

/// Jaya, Fiery Negotiator +1: a 1/1 red Monk with prowess.
#[test]
fn jaya_fiery_negotiator_makes_a_monk() {
    let s = Scenario::new()
        .battlefield(P0, &[JAYA_FIERY_NEGOTIATOR])
        .build();
    let jaya = s.find_on_battlefield(P0, &JAYA_FIERY_NEGOTIATOR).unwrap();
    let i = ability_index(&s, jaya, "+1");
    let s = resolve_top(&activate(&s, P0, jaya, i, vec![], Payment::from_pool()).unwrap());
    let monk = s
        .find_on_battlefield(P0, &mtg_engine::cards::token_ids::MONK_1_1_RED)
        .expect("a Monk");
    assert!(s.abilities_of(monk).contains(&Ability::prowess()));
    assert_eq!(s.object(jaya).unwrap().counter(&CounterKind::Loyalty), 5);
}

/// Jaya −1: exile the top two cards, choose one; only that one may be
/// played, this turn.
#[test]
fn jaya_fiery_negotiator_exiles_two_and_plays_one() {
    let s = Scenario::new()
        .battlefield(P0, &[JAYA_FIERY_NEGOTIATOR])
        .library(P0, &[MOUNTAIN, GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Green, 2)
        .build();
    let jaya = s.find_on_battlefield(P0, &JAYA_FIERY_NEGOTIATOR).unwrap();
    let i = ability_index(&s, jaya, "−1");
    let s = resolve_top(&activate(&s, P0, jaya, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.exile.len(), 2);
    let mountain = exiled(&s, &MOUNTAIN);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = choose(&s, P0, vec![mountain]);
    // The other one wasn't chosen.
    assert!(cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err());
    let s = act(&s, GameAction::play_land(P0, mountain).build());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// Jaya −2: "that creature" (the target) is remembered by the delayed
/// trigger (rule 603.7c); each attack this turn deals damage equal to the
/// number of attacking creatures to it.
#[test]
fn jaya_fiery_negotiator_burns_that_creature_when_you_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[JAYA_FIERY_NEGOTIATOR, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .build();
    let jaya = s.find_on_battlefield(P0, &JAYA_FIERY_NEGOTIATOR).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, jaya, "−2");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            jaya,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.stack.is_empty());
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &bears, P1);
    assert_eq!(s.stack.len(), 1, "the delayed trigger");
    let s = resolve_top(&s);
    assert_eq!(s.object(angel).unwrap().damage, 2);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(s.object(giant).unwrap().damage, 0);
}

/// Jaya −8: the emblem copies each red instant or sorcery spell twice.
#[test]
fn jaya_fiery_negotiator_emblem_copies_red_spells_twice() {
    let s = Scenario::new()
        .battlefield(P0, &[JAYA_FIERY_NEGOTIATOR])
        .counters(P0, &JAYA_FIERY_NEGOTIATOR, CounterKind::Loyalty, 4)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let jaya = s.find_on_battlefield(P0, &JAYA_FIERY_NEGOTIATOR).unwrap();
    let i = ability_index(&s, jaya, "−8");
    let s = resolve_top(&activate(&s, P0, jaya, i, vec![], Payment::from_pool()).unwrap());
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "spell + emblem trigger");
    let mut s = resolve_top(&s);
    while matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::NewTargets { .. },
            ..
        })
    ) {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    assert_eq!(s.stack.len(), 3, "two copies and the original");
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    assert_eq!(s.player(P1).life, 11);
}
