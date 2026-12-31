//! Behaviour tests for the multicolor Coldsnap (CSP) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Resolves the stack: a "may" is accepted, a discard takes the first cards,
/// a choose-cards decision takes `pick`.
fn resolve(s: &GameState, pick: &[ObjectId]) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Optional { .. },
                ..
            }) => option(&s, player, 1),
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Discard { count, .. },
                ..
            }) => {
                let hand: Vec<ObjectId> =
                    s.player(player).hand.iter().take(count).copied().collect();
                choose(&s, player, hand)
            }
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(
                &s,
                player,
                candidates
                    .into_iter()
                    .filter(|c| pick.contains(c))
                    .collect(),
            ),
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::ChooseObjects { candidates, .. },
                ..
            }) => choose(
                &s,
                player,
                candidates
                    .into_iter()
                    .filter(|c| pick.contains(c))
                    .collect(),
            ),
            Some(Decision::TriggerTargets { player, .. }) => choose_targets(&s, player, vec![]),
            Some(other) => panic!("unexpected {other:?}"),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Blizzard Specter: "Whenever this creature deals combat damage to a player,
/// choose one — That player returns a permanent they control to its owner's
/// hand; or that player discards a card."
#[test]
fn blizzard_specter_bounces_or_discards() {
    for mode in [0usize, 1] {
        let s = Scenario::new()
            .battlefield(P0, &[BLIZZARD_SPECTER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P1, &[FOREST])
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
            .build();
        let specter = bf(&s, P0, &BLIZZARD_SPECTER);
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = to_declare_attackers(&s);
        let s = attack(&s, P0, &[specter], P1);
        let s = to_declare_blockers(&s);
        let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerMode { .. }))
        });
        let s = option(&s, P0, mode);
        let s = resolve(&s, &[bears]);
        if mode == 0 {
            assert!(
                s.find_in_hand(P1, &GRIZZLY_BEARS).is_some(),
                "chosen by the player"
            );
        } else {
            assert!(s.find_in_graveyard(P1, &FOREST).is_some());
            assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
        }
    }
}

/// Deepfire Elemental: "{X}{X}{1}: Destroy target artifact or creature with
/// mana value X."
#[test]
fn deepfire_elemental_destroys_by_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[DEEPFIRE_ELEMENTAL])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let deepfire = bf(&s, P0, &DEEPFIRE_ELEMENTAL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let forest = bf(&s, P1, &FOREST);
    for wrong in [giant, forest] {
        assert!(
            activate_x(
                &s,
                P0,
                deepfire,
                0,
                vec![Target::Object(wrong)],
                Payment::from_pool(),
                2
            )
            .is_err(),
            "mana value 4, or not an artifact or creature"
        );
    }
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            deepfire,
            0,
            vec![Target::Object(bears)],
            Payment::from_pool(),
            2,
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Diamond Faerie: "{1}{S}: Snow creatures you control get +1/+1 until end of
/// turn."
#[test]
fn diamond_faerie_pumps_snow_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                DIAMOND_FAERIE,
                CHILLING_SHADE,
                GRIZZLY_BEARS,
                SNOW_COVERED_ISLAND,
                ISLAND,
            ],
        )
        .build();
    let faerie = bf(&s, P0, &DIAMOND_FAERIE);
    let shade = bf(&s, P0, &CHILLING_SHADE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let snow = bf(&s, P0, &SNOW_COVERED_ISLAND);
    let island = bf(&s, P0, &ISLAND);
    let i = ability_index(&s, faerie, "Snow creatures you control");
    let s =
        resolve_top(&activate(&s, P0, faerie, i, vec![], Payment::tap(&[snow, island])).unwrap());
    assert_eq!(s.power(faerie), Some(4));
    assert_eq!(s.power(shade), Some(2));
    assert_eq!(s.power(bears), Some(2), "not a snow creature");
}

/// Garza Zol, Plague Queen: a creature she damaged that dies gives her a
/// +1/+1 counter; combat damage to a player lets you draw.
#[test]
fn garza_zol_grows_when_damaged_creatures_die_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[GARZA_ZOL_PLAGUE_QUEEN])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let garza = bf(&s, P0, &GARZA_ZOL_PLAGUE_QUEEN);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[garza], P1);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: angel,
                attacker: garza,
            }],
        )
        .build(),
    );
    let s = advance_until(&s, |s| s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let s = resolve(&s, &[]);
    let counters = s
        .object(garza)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0);
    assert_eq!(counters, 1);

    let s = Scenario::new()
        .battlefield(P0, &[GARZA_ZOL_PLAGUE_QUEEN])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let garza = bf(&s, P0, &GARZA_ZOL_PLAGUE_QUEEN);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[garza], P1);
    let s = to_declare_blockers(&s);
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = resolve(&s, &[]);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Juniper Order Ranger: "Whenever another creature you control enters, put a
/// +1/+1 counter on that creature and a +1/+1 counter on this creature."
#[test]
fn juniper_order_ranger_grows_itself_and_arrivals() {
    let s = Scenario::new()
        .battlefield(P0, &[JUNIPER_ORDER_RANGER])
        .hand(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let ranger = bf(&s, P0, &JUNIPER_ORDER_RANGER);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = resolve(&s, &[]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let counters = |s: &GameState, id: ObjectId| {
        s.object(id)
            .unwrap()
            .counters
            .get(&CounterKind::PlusOnePlusOne)
            .copied()
            .unwrap_or(0)
    };
    assert_eq!(counters(&s, bears), 1);
    assert_eq!(counters(&s, ranger), 1);
}

/// Sek'Kuar, Deathkeeper: another nontoken creature you control dying makes a
/// 3/1 black and red Graveborn token with haste.
#[test]
fn sekkuar_makes_graveborn_for_nontoken_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SEKKUAR_DEATHKEEPER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let graveborn = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Graveborn Token")
            .count()
    };
    assert_eq!(graveborn(&s), 0, "an opponent's creature");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[]);
    assert_eq!(graveborn(&s), 1);
    let token = s
        .permanents()
        .find(|o| o.card.name == "Graveborn Token")
        .unwrap()
        .id;
    assert!(s.has_keyword(token, Keyword::Haste));
    assert_eq!((s.power(token), s.toughness(token)), (Some(3), Some(1)));
    // The token dying does nothing.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(token)],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[]);
    assert_eq!(graveborn(&s), 0);
}

/// Tamanoa: "Whenever a noncreature source you control deals damage, you gain
/// that much life." A spell counts; a creature doesn't.
#[test]
fn tamanoa_gains_life_for_noncreature_sources() {
    let s = Scenario::new()
        .battlefield(P0, &[TAMANOA])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[]);
    assert_eq!(s.player(P0).life, 23);

    let s = Scenario::new()
        .battlefield(P0, &[TAMANOA, GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = resolve(&s, &[]);
    assert_eq!(s.player(P0).life, 20, "a creature's damage doesn't count");
}

/// Vanish into Memory: exile target creature, draw cards equal to its power; at
/// your next upkeep it returns under its owner's control and you discard cards
/// equal to its toughness.
#[test]
fn vanish_into_memory_draws_now_and_discards_when_it_returns() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[VANISH_INTO_MEMORY])
        .library(P0, &[FOREST; 10])
        .library(P1, &[FOREST; 10])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &VANISH_INTO_MEMORY,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3, "power 3: three cards");
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    // Turn 2 is the opponent's: nothing returns at their upkeep.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let hand_before = s.player(P0).hand.len();
    let s = resolve(&s, &[]);
    assert!(
        s.find_on_battlefield(P0, &HILL_GIANT).is_some(),
        "returned at your upkeep"
    );
    assert_eq!(
        s.player(P0).hand.len(),
        hand_before - 3,
        "discarded 3 for toughness 3"
    );
}

/// Wilderness Elemental: "Trample. Its power is equal to the number of
/// nonbasic lands your opponents control."
#[test]
fn wilderness_elemental_counts_opposing_nonbasic_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[WILDERNESS_ELEMENTAL, ARCTIC_FLATS])
        .battlefield(P1, &[ARCTIC_FLATS, BOREAL_SHELF, FOREST])
        .build();
    let elemental = bf(&s, P0, &WILDERNESS_ELEMENTAL);
    assert_eq!(
        (s.power(elemental), s.toughness(elemental)),
        (Some(2), Some(3))
    );
    assert!(s.has_keyword(elemental, Keyword::Trample));
}

/// Zur the Enchanter: "Whenever Zur attacks, you may search your library for
/// an enchantment card with mana value 3 or less, put it onto the battlefield,
/// then shuffle."
#[test]
fn zur_fetches_a_cheap_enchantment_when_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[ZUR_THE_ENCHANTER])
        .library(P0, &[DOVESCAPE, SEAL_OF_FIRE, FOREST])
        .library(P1, &[FOREST; 4])
        .build();
    let zur = bf(&s, P0, &ZUR_THE_ENCHANTER);
    let seal = find_in_library(&s, P0, &SEAL_OF_FIRE).unwrap();
    let dovescape = find_in_library(&s, P0, &DOVESCAPE).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[zur], P1);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    assert!(
        candidates.contains(&seal) && !candidates.contains(&dovescape),
        "mana value 6 is too much"
    );
    let s = choose(&s, P0, vec![seal]);
    assert!(s.find_on_battlefield(P0, &SEAL_OF_FIRE).is_some());
}

/// Vanish into Memory on a melded creature: it returns as two cards
/// (731.3c), and the discard is for the toughness of the creature among them.
#[test]
fn vanish_into_memory_on_a_melded_creature() {
    let (s, melded) = with_hanweir_melded(
        Scenario::new()
            .hand(P0, &[VANISH_INTO_MEMORY])
            .unknown_library(P0, 20)
            .unknown_library(P1, 20),
    );
    let s = play(&s, P0, &VANISH_INTO_MEMORY, vec![Target::Object(melded)]);
    assert_eq!(s.player(P0).hand.len(), 7);
    let s = advance_until(&to_next_turn(&s), |s| {
        s.turn.active_player == P0 && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &HANWEIR_BATTLEMENTS).is_some());
    assert!(s.find_on_battlefield(P0, &HANWEIR_GARRISON).is_some());
    let hand = s.player(P0).hand.clone();
    let s = choose(&s, P0, hand[..3].to_vec());
    assert_eq!(s.player(P0).hand.len(), hand.len() - 3);
}
