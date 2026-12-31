//! Behaviour tests for the colourless Shadows over Innistrad (SOI) cards:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn in_gy(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

fn clue() -> CardDefinition {
    mtg_engine::cards::token(&mtg_engine::cards::token_ids::CLUE).unwrap()
}

/// Equips `equipment` to `target` (an equip ability, paid from the pool).
fn equip(
    s: &GameState,
    equipment: ObjectId,
    target: ObjectId,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    let i = s
        .abilities_of(equipment)
        .iter()
        .position(mtg_engine::mechanics::equip::is_equip)
        .expect("an equip ability");
    activate(s, P0, equipment, i, vec![obj(target)], payment)
}

fn card_named(s: &GameState, p: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(p, name)
        .unwrap_or_else(|| panic!("{name} not on {p}'s battlefield"))
}

fn bolt(s: &GameState, p: PlayerId, target: Target) -> GameState {
    resolve_top(&cast(
        s,
        p,
        &LIGHTNING_BOLT,
        vec![target],
        Payment::from_pool(),
    ))
}

#[test]
fn brain_in_a_jar_casts_an_instant_with_mana_value_equal_to_its_counters_free() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAIN_IN_A_JAR])
        .hand(P0, &[LIGHTNING_BOLT, BURN_FROM_WITHIN])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let jar = bf(&s, P0, &BRAIN_IN_A_JAR);
    let i = ability_index(&s, jar, "charge counter on this artifact, then");
    let s = resolve_top(&activate(&s, P0, jar, i, vec![], Payment::from_pool()).unwrap());
    // One counter: Lightning Bolt (mana value 1) may be cast, not the {X}{R} sorcery (mana value 1 as well).
    assert!(s.pending.is_some(), "a free cast is offered");
    let bolt_card = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(&s, P0, bolt_card, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_all(&s);
    assert_eq!(life(&s, P1), 17);
    assert!(
        s.object(jar)
            .unwrap()
            .counter(&CounterKind::Named("charge".into()))
            == 1
    );
}

#[test]
fn brain_in_a_jar_scries_for_the_counters_it_removes() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAIN_IN_A_JAR])
        .counters(P0, &BRAIN_IN_A_JAR, CounterKind::Named("charge".into()), 2)
        .library(P0, &[ISLAND, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let jar = bf(&s, P0, &BRAIN_IN_A_JAR);
    let i = ability_index(&s, jar, "Scry X");
    let s = activate_x(
        &s,
        P0,
        jar,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
                jar,
                CounterKind::Named("charge".into()),
                2,
            )])],
            ..Payment::from_pool()
        },
        2,
    )
    .unwrap();
    assert_eq!(
        s.object(jar)
            .unwrap()
            .counter(&CounterKind::Named("charge".into())),
        0
    );
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

#[test]
fn corrupted_grafstone_enters_tapped_and_taps_for_a_color_in_your_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[CORRUPTED_GRAFSTONE])
        .mana(P0, ManaType::Colorless, 2)
        .graveyard(P0, &[LIGHTNING_BOLT])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CORRUPTED_GRAFSTONE,
        vec![],
        Payment::from_pool(),
    ));
    let g = bf(&s, P0, &CORRUPTED_GRAFSTONE);
    assert!(s.object(g).unwrap().tapped);
    let s = Scenario::new()
        .battlefield(P0, &[CORRUPTED_GRAFSTONE])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .build();
    let g = bf(&s, P0, &CORRUPTED_GRAFSTONE);
    let mana_for = |color: ManaType| {
        activate(
            &s,
            P0,
            g,
            1,
            vec![],
            Payment {
                additional: vec![AdditionalCost::ManaCombination {
                    source: g,
                    ability: 1,
                    mana: vec![color],
                }],
                ..Payment::default()
            },
        )
    };
    assert_eq!(
        mana_for(ManaType::Red)
            .unwrap()
            .player(P0)
            .mana_pool
            .get(ManaType::Red),
        1
    );
    assert!(
        mana_for(ManaType::Blue).is_err(),
        "no blue card in the graveyard"
    );
}

#[test]
fn harvest_hand_returns_as_scrounged_scythe() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[HARVEST_HAND_SCROUNGED_SCYTHE, BYWAY_COURIER, BEAR_CUB],
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let hand = bf(&s, P0, &HARVEST_HAND_SCROUNGED_SCYTHE);
    assert_eq!(s.power(hand), Some(2));
    let s = resolve_all(&bolt(&s, P0, obj(hand)));
    let scythe = card_named(&s, P0, "Scrounged Scythe");
    let human = bf(&s, P0, &BYWAY_COURIER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&equip(&s, scythe, human, Payment::from_pool()).unwrap());
    assert_eq!((s.power(human), s.toughness(human)), (Some(4), Some(3)));
    assert!(s.has_keyword(human, Keyword::Menace), "a Human");
    let s = resolve_top(&equip(&s, scythe, bear, Payment::from_pool()).unwrap());
    assert_eq!(s.power(bear), Some(3));
    assert!(!s.has_keyword(bear, Keyword::Menace), "not a Human");
}

#[test]
fn haunted_cloak_grants_three_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[HAUNTED_CLOAK, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let cloak = bf(&s, P0, &HAUNTED_CLOAK);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&equip(&s, cloak, bear, Payment::from_pool()).unwrap());
    for k in [Keyword::Vigilance, Keyword::Trample, Keyword::Haste] {
        assert!(s.has_keyword(bear, k), "{k:?}");
    }
}

#[test]
fn murderers_axe_is_equipped_by_discarding_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[MURDERERS_AXE, BEAR_CUB])
        .hand(P0, &[ISLAND])
        .build();
    let axe = bf(&s, P0, &MURDERERS_AXE);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(
        equip(&s, axe, bear, Payment::default()).is_err(),
        "no discard named"
    );
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = resolve_top(
        &equip(
            &s,
            axe,
            bear,
            Payment {
                additional: vec![AdditionalCost::Discard(island)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(in_gy(&s, P0, &ISLAND));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
}

#[test]
fn neglected_heirloom_transforms_with_its_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[HINTERLAND_LOGGER_TIMBER_SHREDDER])
        .attached(
            P0,
            &NEGLECTED_HEIRLOOM_ASHMOUTH_BLADE,
            P0,
            &HINTERLAND_LOGGER_TIMBER_SHREDDER,
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let logger = bf(&s, P0, &HINTERLAND_LOGGER_TIMBER_SHREDDER);
    assert_eq!((s.power(logger), s.toughness(logger)), (Some(3), Some(2)));
    // No spells last turn: the Logger transforms, and so does the Equipment.
    let s = advance_until(&s, |s| s.turn.number == 2 && !s.stack.is_empty());
    let s = resolve_all(&s);
    let logger = bf(&s, P0, &HINTERLAND_LOGGER_TIMBER_SHREDDER);
    assert_eq!((s.power(logger), s.toughness(logger)), (Some(7), Some(5)));
    assert!(s.has_keyword(logger, Keyword::FirstStrike));
    card_named(&s, P0, "Ashmouth Blade");
}

#[test]
fn runaway_carriage_is_sacrificed_after_attacking_or_blocking() {
    let attack_s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RUNAWAY_CARRIAGE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = bf(&attack_s, P0, &RUNAWAY_CARRIAGE);
    assert!(attack_s.has_keyword(c, Keyword::Trample));
    let s = attack(&attack_s, P0, &[c], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End || in_gy(s, P0, &RUNAWAY_CARRIAGE)
    });
    assert!(
        in_gy(&s, P0, &RUNAWAY_CARRIAGE),
        "sacrificed at end of combat"
    );
    assert_eq!(life(&s, P1), 15);
    let block_s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RUNAWAY_CARRIAGE])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = bf(&block_s, P0, &RUNAWAY_CARRIAGE);
    let bear = bf(&block_s, P1, &BEAR_CUB);
    let s = advance_until(&attack(&block_s, P1, &[bear], P0), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, c, bear);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End || in_gy(s, P0, &RUNAWAY_CARRIAGE)
    });
    assert!(in_gy(&s, P0, &RUNAWAY_CARRIAGE));
    assert!(in_gy(&s, P1, &BEAR_CUB));
}

#[test]
fn shard_of_broken_glass_pumps_and_may_mill_on_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &SHARD_OF_BROKEN_GLASS, P0, &BEAR_CUB)
        .library(P0, &[ISLAND, FOREST, MOUNTAIN])
        .unknown_library(P1, 5)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(s.power(bear), Some(3));
    let s = attack(&s, P0, &[bear], P1);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

#[test]
fn skeleton_key_gives_skulk_and_loots_on_combat_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &SKELETON_KEY, P0, &BEAR_CUB)
        .hand(P0, &[ISLAND])
        .library(P0, &[FOREST])
        .unknown_library(P1, 5)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.abilities_of(bear).contains(&Ability::skulk()));
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![island])
    } else {
        s
    };
    assert_eq!(life(&s, P1), 18);
    assert_eq!(s.player(P0).hand.len(), 1, "drew then discarded");
}

#[test]
fn slayers_plate_makes_a_spirit_when_a_human_dies() {
    let sc = |creature: OracleId| {
        Scenario::new()
            .battlefield(P0, std::slice::from_ref(&creature))
            .attached(P0, &SLAYERS_PLATE, P0, &creature)
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = sc(BYWAY_COURIER);
    let human = bf(&s, P0, &BYWAY_COURIER);
    assert_eq!((s.power(human), s.toughness(human)), (Some(7), Some(4)));
    // Killed with enough toughness removed: use damage beyond 4.
    let s = bolt(&s, P0, obj(human));
    let _ = s;
    // A Human dies: Spirit. (Byway Courier also investigates.)
    let s = sc(BYWAY_COURIER);
    let human = bf(&s, P0, &BYWAY_COURIER);
    let mut s = s;
    s.object_mut(human).unwrap().damage = 3;
    let s = resolve_all(&bolt(&s, P0, obj(human)));
    assert!(in_gy(&s, P0, &BYWAY_COURIER));
    assert_eq!(tokens_named(&s, P0, "Spirit Token").len(), 1);
    // A Bear dies: nothing.
    let s = sc(BEAR_CUB);
    let bear = bf(&s, P0, &BEAR_CUB);
    let mut s = s;
    s.object_mut(bear).unwrap().damage = 3;
    let s = resolve_all(&bolt(&s, P0, obj(bear)));
    assert!(in_gy(&s, P0, &BEAR_CUB));
    assert!(tokens_named(&s, P0, "Spirit Token").is_empty());
}

#[test]
fn tamiyos_journal_investigates_and_tutors_for_three_clues() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[TAMIYOS_JOURNAL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_all(&s);
    assert_eq!(tokens_named(&s, P0, "Clue Token").len(), 1);
    let s = Scenario::new()
        .battlefield(P0, &[TAMIYOS_JOURNAL])
        .permanent(P0, clue())
        .permanent(P0, clue())
        .permanent(P0, clue())
        .library(P0, &[ISLAND, BEAR_CUB])
        .build();
    let j = bf(&s, P0, &TAMIYOS_JOURNAL);
    let i = ability_index(&s, j, "Search your library");
    let s = activate(&s, P0, j, i, vec![], Payment::default());
    // The three Clues are named in the payment.
    assert!(s.is_err(), "the Clues must be named");
    let base = Scenario::new()
        .battlefield(P0, &[TAMIYOS_JOURNAL])
        .permanent(P0, clue())
        .permanent(P0, clue())
        .permanent(P0, clue())
        .library(P0, &[ISLAND, BEAR_CUB])
        .build();
    let clues = tokens_named(&base, P0, "Clue Token");
    let s = activate(
        &base,
        P0,
        j_of(&base),
        i,
        vec![],
        Payment {
            additional: clues
                .iter()
                .map(|c| AdditionalCost::Sacrifice(*c))
                .collect(),
            ..Payment::default()
        },
    )
    .unwrap();
    assert!(tokens_named(&s, P0, "Clue Token").is_empty());
    let s = resolve_top(&s);
    let bear = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Bear Cub")
        .unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

fn j_of(s: &GameState) -> ObjectId {
    bf(s, P0, &TAMIYOS_JOURNAL)
}

#[test]
fn thraben_gargoyle_transforms_for_six() {
    let s = Scenario::new()
        .battlefield(P0, &[THRABEN_GARGOYLE_STONEWING_ANTAGONIZER])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let g = bf(&s, P0, &THRABEN_GARGOYLE_STONEWING_ANTAGONIZER);
    assert!(s.has_keyword(g, Keyword::Defender));
    let i = ability_index(&s, g, "Transform");
    let s = resolve_top(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(g), s.toughness(g)), (Some(4), Some(2)));
    assert!(s.has_keyword(g, Keyword::Flying));
    assert!(!s.has_keyword(g, Keyword::Defender));
}

#[test]
fn true_faith_censer_gives_humans_an_extra_plus_one_power() {
    let s = Scenario::new()
        .battlefield(P0, &[TRUE_FAITH_CENSER, BYWAY_COURIER, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let censer = bf(&s, P0, &TRUE_FAITH_CENSER);
    let human = bf(&s, P0, &BYWAY_COURIER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&equip(&s, censer, human, Payment::from_pool()).unwrap());
    assert_eq!((s.power(human), s.toughness(human)), (Some(5), Some(3)));
    assert!(s.has_keyword(human, Keyword::Vigilance));
    let s = resolve_top(&equip(&s, censer, bear, Payment::from_pool()).unwrap());
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
}

#[test]
fn wicker_witch_is_an_artifact_creature() {
    let s = Scenario::new().battlefield(P0, &[WICKER_WITCH]).build();
    let w = bf(&s, P0, &WICKER_WITCH);
    assert_eq!((s.power(w), s.toughness(w)), (Some(3), Some(1)));
    let chars = s.characteristics(w).unwrap();
    assert!(chars.types.contains(&CardType::Artifact) && chars.types.contains(&CardType::Creature));
}

#[test]
fn wild_field_scarecrow_defends_and_fetches_two_basic_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[WILD_FIELD_SCARECROW])
        .library(P0, &[FOREST, BEAR_CUB, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let w = bf(&s, P0, &WILD_FIELD_SCARECROW);
    assert!(s.has_keyword(w, Keyword::Defender));
    let i = ability_index(&s, w, "Search your library");
    let s = resolve_top(&activate(&s, P0, w, i, vec![], Payment::from_pool()).unwrap());
    let cands = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected the search: {other:?}"),
    };
    assert_eq!(cands.len(), 3, "basic lands only");
    let s = choose(&s, P0, vec![cands[0], cands[1]]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(in_gy(&s, P0, &WILD_FIELD_SCARECROW));
}

/// Runaway Carriage: "attacks or blocks" is one trigger for blocking,
/// however many creatures it blocks (rule 509.3a).
#[test]
fn runaway_carriage_triggers_once_for_two_blocked_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[RUNAWAY_CARRIAGE, HIGH_GROUND])
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let blocker = bf(&s, P1, &RUNAWAY_CARRIAGE);
    let s = attack(&to_declare_attackers(&s), P0, &[bears, giant], P1);
    let blocks = [bears, giant].map(|attacker| BlockDeclaration { blocker, attacker });
    let blocks = GameAction::declare_blockers(P1, blocks.to_vec()).build();
    let s = act(&to_declare_blockers(&s), blocks);
    assert_eq!(s.stack.len(), 1);
}
