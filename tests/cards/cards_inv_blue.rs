//! Behaviour tests for the blue Invasion (INV) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::mana::Color;

use mtg_engine::*;

/// Color decisions answer in WUBRG order.
const CARDS_03_WHITE: usize = 0;

const CARDS_03_BLACK: usize = 2;

const CARDS_03_RED: usize = 3;

const CARDS_03_GREEN: usize = 4;

fn cards_03_colors(s: &GameState, id: ObjectId) -> Vec<Color> {
    s.characteristics(id).unwrap().colors
}

#[test]
fn sway_of_illusion_recolors_any_number_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SWAY_OF_ILLUSION])
        .library(P0, &[ISLAND])
        .unknown_library(P1, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let a = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let b = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWAY_OF_ILLUSION,
        vec![Target::Object(a), Target::Object(b)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, CARDS_03_BLACK);
    assert_eq!(cards_03_colors(&s, a), vec![Color::Black]);
    assert_eq!(cards_03_colors(&s, b), vec![Color::Black]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(cards_03_colors(&s, a), vec![Color::Green]);
}

#[test]
fn sway_of_illusion_with_no_targets_just_draws() {
    let s = Scenario::new()
        .hand(P0, &[SWAY_OF_ILLUSION])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWAY_OF_ILLUSION,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        option(&s, P0, CARDS_03_RED)
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn tidal_visionary_recolors_a_creature_only() {
    let s = Scenario::new()
        .battlefield(P0, &[TIDAL_VISIONARY, ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let v = s.find_on_battlefield(P0, &TIDAL_VISIONARY).unwrap();
    let land = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, v, "becomes the color");
    let free = Payment::default;
    assert!(activate(&s, P0, v, i, vec![Target::Object(land)], free()).is_err());
    let s = activate(&s, P0, v, i, vec![Target::Object(bears)], free()).unwrap();
    let s = option(&resolve_top(&s), P0, CARDS_03_WHITE);
    assert_eq!(cards_03_colors(&s, bears), vec![Color::White]);
}

#[test]
fn tolarian_emissary_destroys_an_enchantment_only_if_kicked() {
    for kick in [false, true] {
        let s = Scenario::new()
            .battlefield(P1, &[CRUSADE])
            .hand(P0, &[TOLARIAN_EMISSARY])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let crusade = s.find_on_battlefield(P1, &CRUSADE).unwrap();
        let payment = Payment {
            additional: if kick {
                vec![AdditionalCost::Kicker { times: 1 }]
            } else {
                vec![]
            },
            ..Payment::from_pool()
        };
        let mut s = resolve_top(&cast(&s, P0, &TOLARIAN_EMISSARY, vec![], payment));
        if kick {
            if s.pending.is_some() {
                s = choose_targets(&s, P0, vec![Target::Object(crusade)]);
            }
            s = resolve_top(&s);
        }
        assert!(s.stack.is_empty());
        assert_eq!(s.object(crusade).is_none(), kick);
    }
}

#[test]
fn vodalian_hypnotist_discards_at_sorcery_speed() {
    let build = |turn_of: PlayerId| {
        Scenario::new()
            .active_player(turn_of)
            .battlefield(P0, &[VODALIAN_HYPNOTIST])
            .hand(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let s = build(P0);
    let h = s.find_on_battlefield(P0, &VODALIAN_HYPNOTIST).unwrap();
    let i = ability_index(&s, h, "discards a card");
    let s = activate(&s, P0, h, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());

    // Not on the opponent's turn: pass priority to P0 first.
    let s = build(P1);
    let s = act(&s, GameAction::pass(P1));
    let h = s.find_on_battlefield(P0, &VODALIAN_HYPNOTIST).unwrap();
    assert!(activate(&s, P0, h, i, vec![Target::Player(P1)], Payment::from_pool()).is_err());
}

#[test]
fn vodalian_merchant_loots() {
    let s = Scenario::new()
        .hand(P0, &[VODALIAN_MERCHANT, GRIZZLY_BEARS])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VODALIAN_MERCHANT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn vodalian_serpent_kicked_enters_with_four_counters() {
    for (kick, power) in [(false, 2), (true, 6)] {
        let s = Scenario::new()
            .hand(P0, &[VODALIAN_SERPENT])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 5)
            .build();
        let payment = Payment {
            additional: if kick {
                vec![AdditionalCost::Kicker { times: 1 }]
            } else {
                vec![]
            },
            ..Payment::from_pool()
        };
        let s = resolve_top(&cast(&s, P0, &VODALIAN_SERPENT, vec![], payment));
        let id = s.find_on_battlefield(P0, &VODALIAN_SERPENT).unwrap();
        assert_eq!(s.power(id), Some(power));
    }
}

#[test]
fn vodalian_serpent_attacks_only_an_island_controller() {
    for (lands, ok) in [(vec![FOREST], false), (vec![ISLAND], true)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[VODALIAN_SERPENT])
            .battlefield(P1, &lands)
            .build();
        let id = s.find_on_battlefield(P0, &VODALIAN_SERPENT).unwrap();
        assert_eq!(try_declare_attack(&s, P0, &[id], P1).is_ok(), ok);
    }
}

#[test]
fn wash_out_returns_every_permanent_of_the_color() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[WASH_OUT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &WASH_OUT, vec![], Payment::from_pool()));
    let s = option(&s, P0, CARDS_03_GREEN);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    // A red creature and a colorless land stay.
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

/// Color::ALL: white, blue, black, red, green.
const RED: usize = 3;

fn cards_02_colors(s: &GameState, id: ObjectId) -> Vec<Color> {
    s.characteristics(id).unwrap().colors
}

fn cards_02_use(
    s: &GameState,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> GameState {
    let i = ability_index(s, source, fragment);
    activate(s, P0, source, i, targets, Payment::from_pool()).unwrap()
}

#[test]
fn blind_seer_colors_a_permanent_or_a_spell_until_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BLIND_SEER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let seer = s.find_on_battlefield(P0, &BLIND_SEER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cards_02_use(
        &s,
        seer,
        "becomes the color",
        vec![Target::Object(bear)],
    ));
    let s = option(&s, P0, RED);
    assert_eq!(cards_02_colors(&s, bear), vec![Color::Red]);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(cards_02_colors(&s, bear), vec![Color::Red]);
    let s = Scenario::new().unknown_library(P1, 2).add_to(&s);
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert_eq!(cards_02_colors(&s, bear), vec![Color::Green]);
}

/// Ruling: a permanent spell's color change stays with the permanent.
#[test]
fn blind_seer_color_change_of_a_spell_stays_on_the_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[BLIND_SEER])
        .hand(P0, &[BEAR_CUB])
        .battlefield(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let forests: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id == Some(FOREST))
        .collect();
    let seer = s.find_on_battlefield(P0, &BLIND_SEER).unwrap();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::tap(&forests));
    let spell = spell_at(&s, 0);
    let s = resolve_top(&cards_02_use(
        &s,
        seer,
        "becomes the color",
        vec![Target::Object(spell)],
    ));
    let s = option(&s, P0, RED);
    let s = resolve_top(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(cards_02_colors(&s, bear), vec![Color::Red]);
}

#[test]
fn rainbow_crow_changes_its_own_color() {
    let s = Scenario::new()
        .battlefield(P0, &[RAINBOW_CROW])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let crow = s.find_on_battlefield(P0, &RAINBOW_CROW).unwrap();
    assert!(s.has_keyword(crow, Keyword::Flying));
    let s = resolve_top(&cards_02_use(&s, crow, "becomes the color", vec![]));
    let s = option(&s, P0, RED);
    assert_eq!(cards_02_colors(&s, crow), vec![Color::Red]);
}

#[test]
fn breaking_wave_swaps_tapped_and_untapped_creatures() {
    let s = Scenario::new()
        .hand(P0, &[BREAKING_WAVE])
        .battlefield(P0, &[BEAR_CUB, ISLAND])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let land = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(&s, P0, &BREAKING_WAVE, vec![], Payment::from_pool()));
    assert!(s.object(mine).unwrap().tapped);
    assert!(!s.object(theirs).unwrap().tapped);
    assert!(!s.object(land).unwrap().tapped);
    assert!(s.object(forest).unwrap().tapped);
}

#[test]
fn breaking_wave_has_flash_only_for_two_more() {
    let build = |mana| {
        Scenario::new()
            .active_player(P1)
            .hand(P0, &[BREAKING_WAVE])
            .mana(P0, ManaType::Blue, mana)
            .build()
    };
    let surcharge = Payment {
        additional: vec![AdditionalCost::FlashSurcharge],
        ..Payment::from_pool()
    };
    let s = act(&build(6), GameAction::pass(P1));
    assert!(try_cast(&s, P0, &BREAKING_WAVE, vec![], Payment::from_pool()).is_err());
    assert!(try_cast(&s, P0, &BREAKING_WAVE, vec![], surcharge.clone()).is_ok());
    let s = act(&build(4), GameAction::pass(P1));
    assert!(try_cast(&s, P0, &BREAKING_WAVE, vec![], surcharge).is_err());
}

#[test]
fn collective_restraint_taxes_each_attacker_by_domain() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COLLECTIVE_RESTRAINT, ISLAND, ISLAND, PLAINS])
        .battlefield(P1, &[BEAR_CUB, FOREST, FOREST, FOREST, FOREST])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forests: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id == Some(FOREST))
        .collect();
    assert!(try_declare_attack(&s, P1, &[bear], P0).is_err(), "unpaid");
    let attack_with = |n: usize| {
        apply(
            &s,
            GameAction::declare_attackers(
                P1,
                vec![AttackDeclaration {
                    attacker: bear,
                    target: AttackTarget::Player(P0),
                }],
            )
            .payment(Payment::tap(&forests[..n]))
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(attack_with(1).is_err(), "two basic land types: {{2}}");
    assert!(attack_with(2).is_ok());
}

#[test]
fn collective_restraint_is_free_to_attack_past_without_lands() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COLLECTIVE_RESTRAINT])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(try_declare_attack(&s, P1, &[bear], P0).is_ok());
}

#[test]
fn crystal_spray_changes_a_land_type_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[CRYSTAL_SPRAY])
        .battlefield(P1, &[SWAMP])
        .library(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let swamp = s.find_on_battlefield(P1, &SWAMP).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRYSTAL_SPRAY,
        vec![Target::Object(swamp)],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChangeText { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a text change choice, got {:?}", s.pending);
    };
    let i = options
        .iter()
        .position(|o| {
            *o == (
                mtg_engine::effect::TextWord::BasicLandType("Swamp".into()),
                mtg_engine::effect::TextWord::BasicLandType("Island".into()),
            )
        })
        .unwrap();
    let s = option(&s, P0, i);
    assert_eq!(
        s.characteristics(swamp).unwrap().subtypes,
        vec!["Island".to_string()]
    );
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

#[test]
fn distorting_wake_returns_exactly_x_nonland_permanents() {
    let s = Scenario::new()
        .hand(P0, &[DISTORTING_WAKE])
        .battlefield(P1, &[BEAR_CUB, GLORIOUS_ANTHEM, FOREST])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let anthem = s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let card = s.find_in_hand(P0, &DISTORTING_WAKE).unwrap();
    let cast_two = |targets: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets.into_iter().map(Target::Object).collect())
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_two(vec![bear]).is_err(), "exactly X");
    assert!(cast_two(vec![bear, forest]).is_err(), "nonland");
    let s = resolve_top(&cast_two(vec![bear, anthem]).unwrap());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &GLORIOUS_ANTHEM).is_some());
}

#[test]
fn dream_thrush_changes_a_lands_type_until_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAM_THRUSH])
        .battlefield(P1, &[FOREST, BEAR_CUB])
        .build();
    let thrush = s.find_on_battlefield(P0, &DREAM_THRUSH).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(thrush, Keyword::Flying));
    let i = ability_index(&s, thrush, "basic land type");
    assert!(
        activate(
            &s,
            P0,
            thrush,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cards_02_use(
        &s,
        thrush,
        "basic land type",
        vec![Target::Object(forest)],
    ));
    let s = name(&s, P0, "Island");
    assert_eq!(
        s.characteristics(forest).unwrap().subtypes,
        vec!["Island".to_string()]
    );
}

#[test]
fn empress_galina_takes_a_legendary_permanent_for_good() {
    let s = Scenario::new()
        .battlefield(P0, &[EMPRESS_GALINA])
        .battlefield(P1, &[BLIND_SEER, BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let galina = s.find_on_battlefield(P0, &EMPRESS_GALINA).unwrap();
    let seer = s.find_on_battlefield(P1, &BLIND_SEER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, galina, "Gain control");
    assert!(
        activate(
            &s,
            P0,
            galina,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cards_02_use(
        &s,
        galina,
        "Gain control",
        vec![Target::Object(seer)],
    ));
    assert_eq!(s.object(seer).unwrap().controller, P0);
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert_eq!(s.object(seer).unwrap().controller, P0);
}

#[test]
fn exclude_counters_a_creature_spell_and_draws() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[EXCLUDE])
        .hand(P1, &[BEAR_CUB, SHOCK])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXCLUDE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn fact_or_fiction_lets_the_opponent_split_the_piles() {
    let s = Scenario::new()
        .hand(P0, &[FACT_OR_FICTION])
        .library(P0, &[FOREST, ISLAND, BEAR_CUB, PLAINS, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FACT_OR_FICTION,
        vec![],
        Payment::from_pool(),
    ));
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::SeparatePiles { cards, .. },
            ..
        }) => cards.clone(),
        other => panic!("expected P1 to separate, got {other:?}"),
    };
    assert_eq!(cards.len(), 5);
    // A pile may be empty.
    let s = choose(&s, P1, vec![]);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 5);
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn faerie_squadron_is_bigger_and_flies_only_when_kicked() {
    let s = Scenario::new()
        .hand(P0, &[FAERIE_SQUADRON])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FAERIE_SQUADRON,
        vec![],
        Payment::from_pool(),
    ));
    let faerie = s.find_on_battlefield(P0, &FAERIE_SQUADRON).unwrap();
    assert_eq!(s.power(faerie), Some(1));
    assert!(!s.has_keyword(faerie, Keyword::Flying));

    let s = Scenario::new()
        .hand(P0, &[FAERIE_SQUADRON])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .build();
    let lands: Vec<ObjectId> = s.battlefield.to_vec();
    let s = resolve_top(&cast(&s, P0, &FAERIE_SQUADRON, vec![], kicked(&lands)));
    let faerie = s.find_on_battlefield(P0, &FAERIE_SQUADRON).unwrap();
    assert_eq!((s.power(faerie), s.toughness(faerie)), (Some(3), Some(3)));
    assert!(s.has_keyword(faerie, Keyword::Flying));
}

#[test]
fn manipulate_fate_exiles_three_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[MANIPULATE_FATE])
        .library(P0, &[BEAR_CUB, FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MANIPULATE_FATE,
        vec![],
        Payment::from_pool(),
    ));
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards {
                candidates, min, ..
            },
            ..
        }) => {
            assert_eq!(*min, 3, "701.23d: a number of cards must be found");
            candidates.clone()
        }
        other => panic!("expected a search, got {other:?}"),
    };
    let s = choose(&s, P0, cards[..3].to_vec());
    assert_eq!(s.exile.len(), 3);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.player(P0).library.is_empty());
}

#[test]
fn metathran_aerostat_puts_a_creature_of_mana_value_x_and_returns() {
    let s = Scenario::new()
        .battlefield(P0, &[METATHRAN_AEROSTAT])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let ship = s.find_on_battlefield(P0, &METATHRAN_AEROSTAT).unwrap();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, ship, "mana value X");
    let go =
        |x| resolve_top(&activate_x(&s, P0, ship, i, vec![], Payment::from_pool(), x).unwrap());
    // Wrong mana value: nothing to put, and it stays.
    let none = go(1);
    assert!(none.pending.is_none());
    assert!(none.find_on_battlefield(P0, &METATHRAN_AEROSTAT).is_some());
    let asked = go(2);
    let done = choose(&asked, P0, vec![bear]);
    assert!(done.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(done.find_in_hand(P0, &METATHRAN_AEROSTAT).is_some());
    // "You may": declining keeps it on the battlefield.
    let declined = choose(&asked, P0, vec![]);
    assert!(
        declined
            .find_on_battlefield(P0, &METATHRAN_AEROSTAT)
            .is_some()
    );
}

#[test]
fn metathran_transport_evades_blue_creatures_and_paints_them() {
    let s = Scenario::new()
        .battlefield(P0, &[METATHRAN_TRANSPORT])
        .battlefield(P1, &[SERRA_ANGEL, BIRDS_OF_PARADISE])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let transport = s.find_on_battlefield(P0, &METATHRAN_TRANSPORT).unwrap();
    let birds = s.find_on_battlefield(P1, &BIRDS_OF_PARADISE).unwrap();
    let s = resolve_top(&cards_02_use(
        &s,
        transport,
        "becomes blue",
        vec![Target::Object(birds)],
    ));
    assert_eq!(cards_02_colors(&s, birds), vec![Color::Blue]);
    let s = attack(&to_declare_attackers(&s), P0, &[transport], P1);
    let s = to_declare_blockers(&s);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(try_declare_blocks(&s, P1, &[(birds, transport)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(angel, transport)]).is_ok());
}

#[test]
fn metathran_zombie_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[METATHRAN_ZOMBIE])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let zombie = s.find_on_battlefield(P0, &METATHRAN_ZOMBIE).unwrap();
    let s = resolve_top(&cards_02_use(&s, zombie, "Regenerate", vec![]));
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(zombie)],
        Payment::from_pool(),
    ));
    assert!(s.object(zombie).unwrap().tapped);
    assert!(s.battlefield.contains(&zombie));
}

#[test]
fn probe_draws_three_and_discards_two() {
    let s = Scenario::new()
        .hand(P0, &[PROBE])
        .hand(P1, &[BEAR_CUB, FOREST, ISLAND])
        .library(P0, &[BEAR_CUB, FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &PROBE, vec![], Payment::from_pool()));
    let hand = s.player(P0).hand.to_vec();
    let s = choose(&s, P0, hand[..2].to_vec());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 3);
    assert!(s.pending.is_none());
}

#[test]
fn probe_kicked_makes_target_player_discard_two() {
    let s = Scenario::new()
        .hand(P0, &[PROBE])
        .hand(P1, &[BEAR_CUB, FOREST, ISLAND])
        .library(P0, &[BEAR_CUB, FOREST, ISLAND])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, SWAMP])
        .build();
    let lands: Vec<ObjectId> = s.battlefield.to_vec();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PROBE,
        vec![Target::Player(P1)],
        kicked(&lands),
    ));
    let hand = s.player(P0).hand.to_vec();
    let s = choose(&s, P0, hand[..2].to_vec());
    let theirs = s.player(P1).hand.to_vec();
    let s = choose(&s, P1, theirs[..2].to_vec());
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// P1 casts `spell` paying from the pool, P0 answers with Prohibit.
fn cards_02_prohibit(spell: &OracleId, mana: u32, kick: bool) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[PROHIBIT])
        .hand(P1, std::slice::from_ref(spell))
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .mana(P1, ManaType::Green, mana)
        .build();
    let lands: Vec<ObjectId> = s.battlefield.to_vec();
    let s = cast(&s, P1, spell, vec![], Payment::from_pool());
    let target = vec![Target::Object(spell_at(&s, 0))];
    let s = act(&s, GameAction::pass(P1));
    let payment = if kick {
        kicked(&lands)
    } else {
        Payment::tap(&lands[..2])
    };
    resolve_top(&cast(&s, P0, &PROHIBIT, target, payment))
}

#[test]
fn prohibit_counters_by_mana_value_and_kicker() {
    // Mana value 2, unkicked: countered.
    let s = cards_02_prohibit(&BEAR_CUB, 2, false);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    // Mana value 4: unkicked can target it but doesn't counter it.
    let s = cards_02_prohibit(&ELVISH_PIPER, 4, false);
    assert_eq!(s.stack.len(), 1);
    let s = cards_02_prohibit(&ELVISH_PIPER, 4, true);
    assert!(s.find_in_graveyard(P1, &ELVISH_PIPER).is_some());
    // Mana value 6: not even kicked.
    let s = cards_02_prohibit(&CRAW_WURM, 6, true);
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn repulse_bounces_and_draws_unless_the_target_is_gone() {
    let s = Scenario::new()
        .hand(P0, &[REPULSE, SHOCK])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let islands: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id == Some(ISLAND))
        .collect();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &REPULSE,
        vec![Target::Object(bear)],
        Payment::tap(&islands),
    );
    let done = resolve_top(&s);
    assert!(done.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(done.find_in_hand(P0, &FOREST).is_some());
    let fizzled = resolve_stack(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(fizzled.find_in_hand(P0, &FOREST).is_none());
}

#[test]
fn sapphire_leech_taxes_only_your_blue_spells() {
    let cast_it = |spell: &OracleId, mana: ManaType, n: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[SAPPHIRE_LEECH])
            .hand(P0, std::slice::from_ref(spell))
            .mana(P0, mana, n)
            .build();
        try_cast(&s, P0, spell, vec![], Payment::from_pool()).is_ok()
    };
    assert!(!cast_it(&FAERIE_SQUADRON, ManaType::Blue, 1));
    assert!(cast_it(&FAERIE_SQUADRON, ManaType::Blue, 2));
    assert!(cast_it(&BEAR_CUB, ManaType::Green, 2));
}

#[test]
fn shoreline_raider_has_protection_from_kavu() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SHORELINE_RAIDER])
        .battlefield(P1, &[ROGUE_KAVU, BEAR_CUB])
        .build();
    let raider = s.find_on_battlefield(P0, &SHORELINE_RAIDER).unwrap();
    let kavu = s.find_on_battlefield(P1, &ROGUE_KAVU).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = to_declare_blockers(&attack(&s, P0, &[raider], P1));
    assert!(try_declare_blocks(&s, P1, &[(kavu, raider)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bear, raider)]).is_ok());
}

#[test]
fn stormscape_apprentice_taps_or_drains() {
    let s = Scenario::new()
        .battlefield(P0, &[STORMSCAPE_APPRENTICE])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let mage = s.find_on_battlefield(P0, &STORMSCAPE_APPRENTICE).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let tapped = resolve_top(&cards_02_use(
        &s,
        mage,
        "Tap target",
        vec![Target::Object(bear)],
    ));
    assert!(tapped.object(bear).unwrap().tapped);
    let drained = resolve_top(&cards_02_use(
        &s,
        mage,
        "loses 1 life",
        vec![Target::Player(P1)],
    ));
    assert_eq!(drained.player(P1).life, 19);
}

#[test]
fn stormscape_master_grants_protection_or_drains_two() {
    let s = Scenario::new()
        .battlefield(P0, &[STORMSCAPE_MASTER, BEAR_CUB])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let master = s.find_on_battlefield(P0, &STORMSCAPE_MASTER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let drained = resolve_top(&cards_02_use(
        &s,
        master,
        "loses 2 life",
        vec![Target::Player(P1)],
    ));
    assert_eq!((drained.player(P0).life, drained.player(P1).life), (22, 18));
    let s = resolve_top(&cards_02_use(
        &s,
        master,
        "gains protection",
        vec![Target::Object(bear)],
    ));
    let s = option(&s, P0, RED);
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

fn colours_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn colours_cast(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

#[test]
fn zanam_djinn_shrinks_while_its_color_is_most_common_or_tied() {
    let size = |own: usize, other: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[ZANAM_DJINN, FOREST])
            .battlefield(P1, &vec![MERFOLK_OF_THE_PEARL_TRIDENT; own])
            .battlefield(P1, &vec![HILL_GIANT; other])
            .build();
        let djinn = colours_on(&s, P0, &ZANAM_DJINN);
        (s.power(djinn).unwrap(), s.toughness(djinn).unwrap())
    };
    assert_eq!(size(0, 0), (3, 4), "itself counts");
    assert_eq!(size(0, 1), (3, 4), "tied");
    assert_eq!(size(0, 2), (5, 6));
    assert_eq!(size(1, 2), (3, 4));
}

#[test]
fn barrins_unmaking_returns_only_a_permanent_of_a_most_common_color() {
    // Green 2 (Watchwolf counts for both), white 2, red 1.
    let s = Scenario::new()
        .battlefield(
            P1,
            &[GRIZZLY_BEARS, WATCHWOLF, WHITE_KNIGHT, HILL_GIANT, SOL_RING],
        )
        .hand(P0, &[BARRINS_UNMAKING])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let returned = |card: &OracleId| {
        let target = colours_on(&s, P1, card);
        let s = resolve_stack(&colours_cast(
            &s,
            P0,
            &BARRINS_UNMAKING,
            vec![Target::Object(target)],
        ));
        s.object(target).is_none()
    };
    assert!(returned(&GRIZZLY_BEARS));
    assert!(returned(&WHITE_KNIGHT));
    assert!(returned(&WATCHWOLF));
    assert!(!returned(&HILL_GIANT));
    assert!(!returned(&SOL_RING));
}

#[test]
fn mana_maze_stops_spells_sharing_a_color_with_the_last_one_cast() {
    let s = Scenario::new()
        .battlefield(P1, &[MANA_MAZE])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK, GIANT_GROWTH, SOL_RING])
        .hand(P1, &[TERMINATE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Black, 1)
        .build();
    let bears = Target::Object(colours_on(&s, P0, &GRIZZLY_BEARS));
    let face = || vec![Target::Player(P1)];
    // The first spell each turn is unaffected.
    let s = colours_cast(&s, P0, &LIGHTNING_BOLT, face());
    assert!(try_cast(&s, P0, &SHOCK, face(), Payment::from_pool()).is_err());
    // Either player's spells.
    let passed = act(&s, GameAction::pass(P0));
    assert!(try_cast(&passed, P1, &TERMINATE, vec![bears], Payment::from_pool()).is_err());
    // It still counts once it has resolved.
    let s = resolve_stack(&s);
    assert!(try_cast(&s, P0, &SHOCK, face(), Payment::from_pool()).is_err());
    let green = colours_cast(&s, P0, &GIANT_GROWTH, vec![bears]);
    assert!(try_cast(&green, P0, &SHOCK, face(), Payment::from_pool()).is_ok());
    let colorless = resolve_stack(&colours_cast(&s, P0, &SOL_RING, vec![]));
    assert!(try_cast(&colorless, P0, &SHOCK, face(), Payment::from_pool()).is_ok());
}

#[test]
fn well_laid_plans_prevents_damage_between_creatures_sharing_a_color() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WELL_LAID_PLANS, WATCHWOLF, HILL_GIANT, GRAY_OGRE])
        .battlefield(P1, &[GRIZZLY_BEARS, WALL_OF_STONE, SCATHE_ZOMBIES])
        .build();
    let [wolf, giant, ogre] = [WATCHWOLF, HILL_GIANT, GRAY_OGRE].map(|c| colours_on(&s, P0, &c));
    let [bears, wall, zombies] =
        [GRIZZLY_BEARS, WALL_OF_STONE, SCATHE_ZOMBIES].map(|c| colours_on(&s, P1, &c));
    let s = attack(&s, P0, &[wolf, giant, ogre], P1);
    let s = to_declare_blockers(&s);
    let blocks = [(bears, wolf), (wall, giant), (zombies, ogre)]
        .map(|(blocker, attacker)| BlockDeclaration { blocker, attacker });
    let s = act(
        &s,
        GameAction::declare_blockers(P1, blocks.to_vec()).build(),
    );
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    for unhurt in [wolf, giant, bears, wall] {
        assert_eq!(s.object(unhurt).unwrap().damage, 0);
    }
    // Red and black share nothing: both 2/2s died.
    assert!(s.object(ogre).is_none() && s.object(zombies).is_none());
}

#[test]
fn well_laid_plans_doesnt_stop_noncreature_sources() {
    let s = Scenario::new()
        .battlefield(P0, &[WELL_LAID_PLANS, HILL_GIANT])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = colours_on(&s, P0, &HILL_GIANT);
    let s = resolve_stack(&colours_cast(&s, P0, &SHOCK, vec![Target::Object(giant)]));
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

/// P1's permanent under P0's Essence Leak, in P1's upkeep with the trigger
/// (if any) resolving.
fn colours_leaked(card: OracleId, mana: u32) -> GameState {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P1, std::slice::from_ref(&card))
        .unknown_library(P1, 3)
        .battlefield(P1, &vec![FOREST; mana as usize])
        .attached(P0, &ESSENCE_LEAK, P1, &card)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    }
}

#[test]
fn essence_leak_makes_a_green_permanents_controller_pay_its_mana_cost() {
    let s = colours_leaked(GRIZZLY_BEARS, 2);
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::PayCost { .. },
            ..
        })
    ));
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Forest")
        .map(|o| o.id)
        .collect();
    let paid = pay(&s, P1, Some(Payment::tap(&lands)));
    assert!(paid.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let declined = pay(&s, P1, None);
    assert!(declined.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

#[test]
fn essence_leak_does_nothing_to_other_colors() {
    let s = colours_leaked(WHITE_KNIGHT, 0);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &WHITE_KNIGHT).is_some());
}

/// The permanent of `player` with this oracle id.
fn choices_on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card).unwrap()
}

/// P0 has Psychic Battle and a Lightning Bolt to cast at P1; each library's
/// top card is given.
fn choices_battle(tops: [&[OracleId]; 2]) -> GameState {
    Scenario::new()
        .battlefield(P0, &[PSYCHIC_BATTLE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .library(P0, tops[0])
        .library(P1, tops[1])
        .build()
}

fn choices_bolt(s: &GameState) -> GameState {
    let target = vec![Target::Player(P1)];
    let s = cast(s, P0, &LIGHTNING_BOLT, target, Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "Psychic Battle triggers above it");
    resolve_top(&s)
}

// ----- Psychic Battle -----

/// The player who revealed the greatest mana value may change the target;
/// changing it doesn't trigger Psychic Battle again.
#[test]
fn psychic_battle_lets_the_greatest_reveal_change_the_target() {
    let s = choices_bolt(&choices_battle([&[GRIZZLY_BEARS], &[HILL_GIANT]]));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P1, .. })
    ));
    let changed = choose_targets(&s, P1, vec![Target::Player(P0)]);
    assert_eq!(changed.stack.len(), 1, "no second trigger");
    assert_eq!(resolve_top(&changed).player(P0).life, 17);
    // Ruling: none of them may be changed.
    let kept = choose_targets(&s, P1, vec![Target::Player(P1)]);
    assert_eq!(resolve_top(&kept).player(P1).life, 17);
}

/// Tied for the greatest, nothing changes; a player with an empty library
/// reveals nothing (ruling), so even a land is then the greatest.
#[test]
fn psychic_battle_ties_and_empty_libraries() {
    let tied = choices_bolt(&choices_battle([&[GRIZZLY_BEARS], &[BEAR_CUB]]));
    assert!(tied.pending.is_none());
    let alone = choices_bolt(&choices_battle([&[FOREST], &[]]));
    assert!(matches!(
        alone.pending,
        Some(Decision::EffectChoice { player: P0, .. })
    ));
    let nobody = choices_bolt(&choices_battle([&[], &[]]));
    assert!(nobody.pending.is_none());
}

/// It triggers for an ability's targets, whoever chose them, and those can
/// be changed, too; two of them don't set each other off.
#[test]
fn psychic_battle_sees_abilities_and_not_other_psychic_battles() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PSYCHIC_BATTLE])
        .battlefield(P1, &[PSYCHIC_BATTLE, PRODIGAL_SORCERER])
        .library(P0, &[HILL_GIANT])
        .library(P1, &[FOREST])
        .build();
    let tim = choices_on(&s, P1, &PRODIGAL_SORCERER);
    let ping = vec![Target::Player(P0)];
    let s = activate(&s, P1, tim, 0, ping, Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 3);
    let s = choose_targets(&resolve_top(&s), P0, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 2);
    let s = choose_targets(&resolve_top(&s), P0, vec![Target::Object(tim)]);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P1, &PRODIGAL_SORCERER).is_some());
}

fn on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

#[test]
fn teferis_response_counters_a_spell_targeting_your_land() {
    let s = Scenario::new()
        .hand(P0, &[STONE_RAIN, LIGHTNING_BOLT])
        .hand(P1, &[TEFERIS_RESPONSE])
        .battlefield(P1, &[ISLAND])
        .battlefield(P0, &[MOUNTAIN])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 7)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let island = on_battlefield(&s, P1, &ISLAND);
    let respond = |s: &GameState| {
        let spell = s.stack.last().unwrap().source_object();
        let s = act(s, GameAction::pass(P0));
        let t = vec![Target::Object(spell)];
        try_cast(&s, P1, &TEFERIS_RESPONSE, t, Payment::from_pool())
    };
    let rain = |land| {
        let t = vec![Target::Object(land)];
        cast(&s, P0, &STONE_RAIN, t, Payment::from_pool())
    };
    let after = resolve_stack(&respond(&rain(island)).unwrap());
    assert_eq!(after.object(island).unwrap().zone, Zone::Battlefield);
    assert_eq!(after.player(P1).hand.len(), 2);
    // Their own land, or no land.
    assert!(respond(&rain(on_battlefield(&s, P0, &MOUNTAIN))).is_err());
    let t = vec![Target::Player(P1)];
    assert!(respond(&cast(&s, P0, &LIGHTNING_BOLT, t, Payment::from_pool())).is_err());
}

#[test]
fn teferis_response_destroys_the_permanent_whose_ability_it_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[ICY_MANIPULATOR])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[TEFERIS_RESPONSE])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let icy = on_battlefield(&s, P0, &ICY_MANIPULATOR);
    let island = on_battlefield(&s, P1, &ISLAND);
    let i = ability_index(&s, icy, "Tap target");
    let t = vec![Target::Object(island)];
    let s = activate(&s, P0, icy, i, t, Payment::from_pool()).unwrap();
    let ability = s.stack.last().unwrap().ability_id.unwrap();
    let s = act(&s, GameAction::pass(P0));
    let t = vec![Target::Object(ability)];
    let s = resolve_stack(&cast(&s, P1, &TEFERIS_RESPONSE, t, Payment::from_pool()));
    assert!(!s.object(island).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &ICY_MANIPULATOR).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
}

#[test]
fn temporal_distortion_keeps_what_was_tapped_tapped() {
    let s = Scenario::new()
        .turn(2)
        .battlefield(P1, &[TEMPORAL_DISTORTION])
        .battlefield(P0, &[FOREST, SOL_RING])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let forest = on_battlefield(&s, P0, &FOREST);
    let ring = on_battlefield(&s, P0, &SOL_RING);
    let s = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    let s = activate(&s, P0, ring, 0, vec![], Payment::default()).unwrap();
    // Only the land's tapping triggers.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_stack(&s);
    let hourglass = CounterKind::Named("hourglass".into());
    let glasses = |s: &GameState| s.object(forest).unwrap().counter(&hourglass);
    assert_eq!(glasses(&s), 1);
    // The opponent's upkeep removes only their permanents' counters.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(glasses(&s), 1);
    // It doesn't untap in the next untap step, then loses the counters.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(forest).unwrap().tapped);
    assert!(!s.object(ring).unwrap().tapped);
    assert_eq!(glasses(&s), 0);
}

/// Ruling: the text change of a permanent spell stays with the permanent.
#[test]
fn crystal_spray_change_of_a_spell_stays_on_the_permanent() {
    use mtg_engine::effect::TextWord;
    let s = Scenario::new()
        .hand(P0, &[WHITE_KNIGHT, CRYSTAL_SPRAY])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = colours_cast(&s, P0, &WHITE_KNIGHT, vec![]);
    let knight = Target::Object(spell_at(&s, 0));
    let s = resolve_top(&colours_cast(&s, P0, &CRYSTAL_SPRAY, vec![knight]));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChangeText { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a text change choice, got {:?}", s.pending);
    };
    let to_red = (TextWord::Color(Color::Black), TextWord::Color(Color::Red));
    let i = options.iter().position(|o| *o == to_red).unwrap();
    let s = resolve_top(&option(&s, P0, i));
    let s = Scenario::new()
        .hand(P0, &[SHOCK, DISFIGURE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .add_to(&s);
    let knight = || vec![Target::Object(colours_on(&s, P0, &WHITE_KNIGHT))];
    assert!(try_cast(&s, P0, &SHOCK, knight(), Payment::from_pool()).is_err());
    assert!(try_cast(&s, P0, &DISFIGURE, knight(), Payment::from_pool()).is_ok());
}

/// Ruling: the last spell counts with the color it had as it was cast, not
/// one it was given on the stack.
#[test]
fn mana_maze_uses_the_color_a_spell_was_cast_with() {
    let s = Scenario::new()
        .battlefield(P0, &[MANA_MAZE, BLIND_SEER])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK, DISRUPT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let seer = colours_on(&s, P0, &BLIND_SEER);
    let face = || vec![Target::Player(P1)];
    let s = colours_cast(&s, P0, &LIGHTNING_BOLT, face());
    let bolt = || vec![Target::Object(spell_at(&s, 0))];
    let s = resolve_top(&cards_02_use(&s, seer, "becomes the color", bolt()));
    let s = option(&s, P0, 1);
    assert_eq!(cards_02_colors(&s, spell_at(&s, 0)), vec![Color::Blue]);
    assert!(try_cast(&s, P0, &SHOCK, face(), Payment::from_pool()).is_err());
    assert!(try_cast(&s, P0, &DISRUPT, bolt(), Payment::from_pool()).is_ok());
}

/// Rule 608.2h: a creature that has left is still "another creature", with
/// the color it had.
#[test]
fn well_laid_plans_prevents_damage_from_a_creature_that_died() {
    let run = |target: &OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[WELL_LAID_PLANS, PRODIGAL_SORCERER])
            .battlefield(P1, &[AIR_ELEMENTAL, HILL_GIANT])
            .hand(P0, &[SHOCK])
            .mana(P0, ManaType::Red, 1)
            .build();
        let tim = colours_on(&s, P0, &PRODIGAL_SORCERER);
        let hit = colours_on(&s, P1, target);
        let s = activate(
            &s,
            P0,
            tim,
            0,
            vec![Target::Object(hit)],
            Payment::default(),
        )
        .unwrap();
        let s = colours_cast(&s, P0, &SHOCK, vec![Target::Object(tim)]);
        let s = resolve_stack(&s);
        assert!(s.find_in_graveyard(P0, &PRODIGAL_SORCERER).is_some());
        s.object(hit).unwrap().damage
    };
    assert_eq!(run(&AIR_ELEMENTAL), 0);
    assert_eq!(run(&HILL_GIANT), 1);
}

/// Rulings: a creature entering as a copy of a kicked one isn't kicked, and
/// the flying it entered with isn't copied (rule 707.2).
#[test]
fn faerie_squadron_copied_isnt_kicked() {
    let s = Scenario::new()
        .hand(P0, &[FAERIE_SQUADRON, CLONE])
        .mana(P0, ManaType::Blue, 9)
        .build();
    let mut payment = Payment::from_pool();
    payment.additional.push(AdditionalCost::Kicker { times: 1 });
    let s = resolve_top(&cast(&s, P0, &FAERIE_SQUADRON, vec![], payment));
    let faerie = colours_on(&s, P0, &FAERIE_SQUADRON);
    assert!(s.has_keyword(faerie, Keyword::Flying));
    let s = resolve_top(&colours_cast(&s, P0, &CLONE, vec![]));
    let s = choose(&s, P0, vec![faerie]);
    let copy = s
        .permanents()
        .find(|o| o.id != faerie && s.characteristics(o.id).unwrap().name == "Faerie Squadron")
        .unwrap()
        .id;
    assert_eq!(s.power(copy), Some(1));
    assert!(!s.has_keyword(copy, Keyword::Flying));
}

/// The type is the Aura's, not the creature's; and it draws a card.
#[test]
fn travelers_cloak_gives_landwalk_of_any_land_type() {
    let s = Scenario::new()
        .hand(P0, &[TRAVELERS_CLOAK])
        .mana(P0, ManaType::Blue, 3)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, DESERT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let blocker = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let blocks = |chosen: &str| {
        let s = resolve_top(&cast(
            &s,
            P0,
            &TRAVELERS_CLOAK,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        ));
        let s = resolve_stack(&name(&s, P0, chosen));
        assert_eq!(s.player(P0).hand.len(), 1);
        let s = attack(&to_declare_attackers(&s), P0, &[bear], P1);
        try_declare_blocks(&to_declare_blockers(&s), P1, &[(blocker, bear)]).is_ok()
    };
    assert!(!blocks("Desert"));
    assert!(blocks("Gate"));
}
