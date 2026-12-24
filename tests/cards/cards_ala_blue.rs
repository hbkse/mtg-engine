//! Behaviour tests for the blue Shards of Alara (ALA) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Mindlock Orb: "Players can't search libraries." Its controller's
/// searches too; ruling: "search ... then shuffle" still shuffles.
#[test]
fn mindlock_orb_stops_every_players_searches() {
    let s = Scenario::new()
        .battlefield(P0, &[MINDLOCK_ORB])
        .hand(P0, &[RAMPANT_GROWTH])
        .mana(P0, ManaType::Green, 2)
        .library(P0, &[FOREST, ISLAND])
        .build();
    let s = resolve_top(&cast(&s, P0, &RAMPANT_GROWTH, vec![], Payment::from_pool()));
    assert!(s.pending.is_none(), "no search");
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert!(
        s.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::Shuffled { player, .. } if *player == P0)),
        "then shuffle"
    );
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Call to Heel: the creature returns to its owner's hand and the player who
/// controls it as the spell resolves draws, which may not be the owner.
#[test]
fn call_to_heel_draws_for_the_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MIND_CONTROL, CALL_TO_HEEL])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &MIND_CONTROL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CALL_TO_HEEL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    // P0 spent Call to Heel and drew one card.
    assert_eq!(s.player(P0).hand.len(), hand);
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Call to Heel on your own creature: you draw.
#[test]
fn call_to_heel_on_your_own_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[CALL_TO_HEEL])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CALL_TO_HEEL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Cathartic Adept: {T}: target player mills a card.
#[test]
fn cathartic_adept_mills_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[CATHARTIC_ADEPT])
        .library(P1, &[FOREST, ISLAND])
        .build();
    let adept = s.find_on_battlefield(P0, &CATHARTIC_ADEPT).unwrap();
    let s = settle(
        &activate(
            &s,
            P0,
            adept,
            0,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).library.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

/// Cloudheath Drake: an artifact creature with flying; {1}{W}: vigilance.
#[test]
fn cloudheath_drake_gains_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[CLOUDHEATH_DRAKE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let drake = s.find_on_battlefield(P0, &CLOUDHEATH_DRAKE).unwrap();
    assert!(s.has_keyword(drake, Keyword::Flying));
    assert!(!s.has_keyword(drake, Keyword::Vigilance));
    let i = ability_index(&s, drake, "vigilance");
    let s = settle(&activate(&s, P0, drake, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(drake, Keyword::Vigilance));
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn named(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Answers pending trigger-target / yes-no / payment / card-choice decisions
/// of P0 (targets as given; "yes" pays and accepts) and resolves the stack.
fn run(s: &GameState, targets: Vec<Target>, yes: bool) -> GameState {
    let mut s = s.clone();
    for _ in 0..16 {
        s = match &s.pending {
            Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, targets.clone()),
            Some(Decision::EffectChoice {
                choice: EffectChoice::PayCost { .. },
                ..
            }) => pay(&s, P0, yes.then(Payment::from_pool)),
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(&s, P0, candidates.clone()),
            Some(_) => option(&s, P0, usize::from(yes)),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Passes priority (answering "yes" to optional choices) to the end of combat.
fn to_end_of_combat(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        if s.turn.step == Step::EndOfCombat {
            break;
        }
        s = match &s.pending {
            Some(Decision::DeclareBlockers { player, .. }) => {
                act(&s, GameAction::declare_blockers(*player, vec![]).build())
            }
            Some(_) => option(&s, P0, 1),
            None => act(&s, GameAction::pass(s.priority.unwrap())),
        };
    }
    s
}

/// Coma Veil: enchants an artifact or creature, not a land; the enchanted
/// permanent stays tapped through its controller's untap step.
#[test]
fn coma_veil_keeps_a_permanent_tapped() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[COMA_VEIL])
        .mana(P0, ManaType::Blue, 5)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let forest = bf(&s, P1, &FOREST);
    let card = s.find_in_hand(P0, &COMA_VEIL).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &COMA_VEIL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(bears).unwrap().tapped);
}

/// Courier's Capsule: {1}{U}, {T}, sacrifice: draw two.
#[test]
fn couriers_capsule_draws_two() {
    let s = Scenario::new()
        .battlefield(P0, &[COURIERS_CAPSULE])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let c = bf(&s, P0, &COURIERS_CAPSULE);
    let s = settle(&activate(&s, P0, c, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_graveyard(P0, &COURIERS_CAPSULE).is_some());
}

/// Covenant of Minds: the opponent chooses between giving you the three
/// revealed cards (put into your hand) and giving you five new cards after
/// the three go to the graveyard.
#[test]
fn covenant_of_minds_opponent_chooses() {
    for give_three in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[COVENANT_OF_MINDS])
            .library(
                P0,
                &[
                    FOREST, ISLAND, MOUNTAIN, PLAINS, SWAMP, FOREST, ISLAND, MOUNTAIN,
                ],
            )
            .mana(P0, ManaType::Blue, 5)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &COVENANT_OF_MINDS,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        assert!(
            matches!(s.pending, Some(Decision::EffectChoice { player, .. }) if player == P1),
            "the opponent chooses: {:?}",
            s.pending
        );
        let s = option(&s, P1, if give_three { 0 } else { 1 });
        if give_three {
            assert_eq!(s.player(P0).hand.len(), 3);
            assert_eq!(s.player(P0).graveyard.len(), 1, "only the spell itself");
            assert_eq!(s.player(P0).library.len(), 5);
        } else {
            assert_eq!(s.player(P0).graveyard.len(), 4, "three cards and the spell");
            assert_eq!(s.player(P0).hand.len(), 5);
            assert_eq!(s.player(P0).library.len(), 0);
        }
    }
}

/// Dawnray Archer: {W},{T}: 1 damage to target attacking or blocking
/// creature (not an idle one).
#[test]
fn dawnray_archer_pings_combatants() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P0, &[DAWNRAY_ARCHER])
        .mana(P0, ManaType::White, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let archer = bf(&s, P0, &DAWNRAY_ARCHER);
    let s = attack(&s, P1, &[bears], P0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, archer, "1 damage");
    assert!(
        activate(
            &s,
            P0,
            archer,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            archer,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(bears).unwrap().damage, 1);
}

/// Esper Battlemage: {W},{T} prevents the next 2 damage to you; {B},{T}
/// gives a creature -1/-1.
#[test]
fn esper_battlemage_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[ESPER_BATTLEMAGE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let mage = bf(&s, P0, &ESPER_BATTLEMAGE);
    let prevent = ability_index(&s, mage, "Prevent");
    let s = settle(&activate(&s, P0, mage, prevent, vec![], Payment::from_pool()).unwrap());
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 19, "3 damage, 2 prevented");
    let s = Scenario::new()
        .battlefield(P0, &[ESPER_BATTLEMAGE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let mage = bf(&s, P0, &ESPER_BATTLEMAGE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let shrink = ability_index(&s, mage, "-1/-1");
    let s = settle(
        &activate(
            &s,
            P0,
            mage,
            shrink,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(1), Some(1)));
}

/// Etherium Astrolabe: flash; {B},{T}, sacrifice an artifact: draw a card.
#[test]
fn etherium_astrolabe_flashes_in_and_draws() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::PrecombatMain)
        .hand(P0, &[ETHERIUM_ASTROLABE])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .library(P0, &[FOREST])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &ETHERIUM_ASTROLABE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &ETHERIUM_ASTROLABE).is_some());
    let s = Scenario::new()
        .battlefield(P0, &[ETHERIUM_ASTROLABE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let a = bf(&s, P0, &ETHERIUM_ASTROLABE);
    let i = ability_index(&s, a, "Sacrifice an artifact");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(a)],
        ..Payment::from_pool()
    };
    let s = settle(&activate(&s, P0, a, i, vec![], pay).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Etherium Sculptor: artifact spells cost {1} less (generic only).
#[test]
fn etherium_sculptor_discounts_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[ETHERIUM_SCULPTOR])
        .hand(P0, &[MARBLE_CHALICE, GRIZZLY_BEARS, SOL_RING])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let chalice = s.find_in_hand(P0, &MARBLE_CHALICE).unwrap();
    assert!(cast_from(&s, P0, chalice, vec![], Payment::from_pool()).is_ok());
    // A nonartifact creature isn't discounted.
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err());
    // {1} reduced to {0}.
    let ring = s.find_in_hand(P0, &SOL_RING).unwrap();
    assert!(cast_from(&s, P0, ring, vec![], Payment::default()).is_ok());
}

/// Fatestitcher: {T}: you may tap or untap another target permanent (not
/// itself); unearth {U}.
#[test]
fn fatestitcher_taps_or_untaps_another_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[FATESTITCHER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let f = bf(&s, P0, &FATESTITCHER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(activate(&s, P0, f, 0, vec![Target::Object(f)], Payment::default()).is_err());
    let t = activate(
        &s,
        P0,
        f,
        0,
        vec![Target::Object(bears)],
        Payment::default(),
    )
    .unwrap();
    let t = resolve_top(&t);
    // "You may": yes, then tap (the first of tap / untap).
    let t = option(&t, P0, 1);
    let t = option(&t, P0, 0);
    assert!(t.object(bears).unwrap().tapped);
}

#[test]
fn fatestitcher_unearths() {
    let s = Scenario::new()
        .graveyard(P0, &[FATESTITCHER])
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let card = s.find_in_graveyard(P0, &FATESTITCHER).unwrap();
    let i = ability_index(&s, card, "Unearth");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let f = bf(&s, P0, &FATESTITCHER);
    assert!(s.has_keyword(f, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &FATESTITCHER).is_none());
    assert!(s.find_in_graveyard(P0, &FATESTITCHER).is_none(), "exiled");
}

/// Filigree Sages: {2}{U}: untap target artifact.
#[test]
fn filigree_sages_untaps_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[FILIGREE_SAGES])
        .battlefield_tapped(P0, &[SOL_RING])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let sages = bf(&s, P0, &FILIGREE_SAGES);
    let ring = bf(&s, P0, &SOL_RING);
    let s = settle(
        &activate(
            &s,
            P0,
            sages,
            0,
            vec![Target::Object(ring)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!s.object(ring).unwrap().tapped);
}

/// Jhessian Lookout and Outrider of Jhess: a vanilla 2/1 and an exalted 2/2.
#[test]
fn lookout_is_vanilla_and_outrider_is_exalted() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[JHESSIAN_LOOKOUT, OUTRIDER_OF_JHESS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let look = bf(&s, P0, &JHESSIAN_LOOKOUT);
    let out = bf(&s, P0, &OUTRIDER_OF_JHESS);
    assert_eq!((s.power(look), s.toughness(look)), (Some(2), Some(1)));
    let s = settle(&attack(&s, P0, &[out], P1));
    assert_eq!((s.power(out), s.toughness(out)), (Some(3), Some(3)));
}

/// Kathari Screecher: flying; unearth {2}{U}: comes back with haste and is
/// exiled at the end step; if it would die meanwhile it is exiled instead.
#[test]
fn kathari_screecher_unearths_and_is_exiled() {
    let s = Scenario::new()
        .graveyard(P0, &[KATHARI_SCREECHER])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let card = s.find_in_graveyard(P0, &KATHARI_SCREECHER).unwrap();
    let i = ability_index(&s, card, "Unearth");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let k = bf(&s, P0, &KATHARI_SCREECHER);
    assert!(s.has_keyword(k, Keyword::Flying));
    assert!(s.has_keyword(k, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &KATHARI_SCREECHER).is_none());
    assert!(s.find_in_graveyard(P0, &KATHARI_SCREECHER).is_none());
}

/// Kederekt Leviathan: when it enters, every other nonland permanent
/// (anyone's) returns to its owner's hand; lands stay and tokens vanish.
#[test]
fn kederekt_leviathan_bounces_everything_else() {
    let s = Scenario::new()
        .hand(P0, &[KEDEREKT_LEVIATHAN, SPECTRAL_PROCESSION])
        .battlefield(P0, &[GRIZZLY_BEARS, CRUSADE, ISLAND])
        .battlefield(P1, &[HILL_GIANT, MARBLE_CHALICE, FOREST])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &KEDEREKT_LEVIATHAN,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &CRUSADE).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &MARBLE_CHALICE).is_some());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &KEDEREKT_LEVIATHAN).is_some());
}

/// Master of Etherium: P/T equal to your artifacts (itself included); other
/// artifact creatures you control get +1/+1, nonartifact ones don't.
#[test]
fn master_of_etherium_counts_artifacts() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                MASTER_OF_ETHERIUM,
                SOL_RING,
                CLOUDHEATH_DRAKE,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let m = bf(&s, P0, &MASTER_OF_ETHERIUM);
    assert_eq!((s.power(m), s.toughness(m)), (Some(3), Some(3)));
    let drake = bf(&s, P0, &CLOUDHEATH_DRAKE);
    assert_eq!((s.power(drake), s.toughness(drake)), (Some(4), Some(4)));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
}

/// Master of Etherium (ruling; rule 604.3): its power and toughness are
/// defined in every zone, counting the artifacts its owner controls.
#[test]
fn master_of_etherium_counts_artifacts_from_other_zones() {
    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING, ORNITHOPTER])
        .battlefield(P1, &[SOL_RING])
        .graveyard(P0, &[MASTER_OF_ETHERIUM])
        .hand(P0, &[MASTER_OF_ETHERIUM])
        .build();
    let in_graveyard = s.find_in_graveyard(P0, &MASTER_OF_ETHERIUM).unwrap();
    let in_hand = s.find_in_hand(P0, &MASTER_OF_ETHERIUM).unwrap();
    for m in [in_graveyard, in_hand] {
        assert_eq!((s.power(m), s.toughness(m)), (Some(2), Some(2)));
    }
}

/// Memory Erosion: an opponent's spell makes that player mill two; yours
/// doesn't.
#[test]
fn memory_erosion_mills_the_caster() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::PrecombatMain)
        .battlefield(P0, &[MEMORY_EROSION])
        .hand(P1, &[SHOCK])
        .library(P1, &[FOREST, ISLAND, MOUNTAIN, PLAINS])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.player(P0).library.len(), 0);
    let s = Scenario::new()
        .battlefield(P0, &[MEMORY_EROSION])
        .hand(P0, &[SHOCK])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Protomatter Powder: returns an artifact card from your graveyard (not
/// itself, which is a cost).
#[test]
fn protomatter_powder_returns_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[PROTOMATTER_POWDER])
        .graveyard(P0, &[MARBLE_CHALICE, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let p = bf(&s, P0, &PROTOMATTER_POWDER);
    let chalice = s.find_in_graveyard(P0, &MARBLE_CHALICE).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        activate(
            &s,
            P0,
            p,
            0,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            p,
            0,
            vec![Target::Object(chalice)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &MARBLE_CHALICE).is_some());
    assert!(s.find_in_graveyard(P0, &PROTOMATTER_POWDER).is_some());
}

/// Resounding Wave: bounce a permanent; cycling bounces exactly two and the
/// cycling still draws.
#[test]
fn resounding_wave_bounces_and_cycles() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[RESOUNDING_WAVE])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(
        &s,
        P0,
        &RESOUNDING_WAVE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(t.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[RESOUNDING_WAVE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let card = s.find_in_hand(P0, &RESOUNDING_WAVE).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    let s = run(&s, vec![Target::Object(bears), Target::Object(giant)], true);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Sharding Sphinx: each artifact creature you control that deals combat
/// damage to a player gives a Thopter (a nonartifact creature doesn't).
#[test]
fn sharding_sphinx_makes_a_thopter_per_artifact_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SHARDING_SPHINX, CLOUDHEATH_DRAKE, GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let ids = [
        bf(&s, P0, &SHARDING_SPHINX),
        bf(&s, P0, &CLOUDHEATH_DRAKE),
        bf(&s, P0, &GRIZZLY_BEARS),
    ];
    let s = attack(&s, P0, &ids, P1);
    let s = to_end_of_combat(&s);
    assert_eq!(s.player(P1).life, 20 - 4 - 3 - 2);
    let thopters = named(&s, "Thopter Token");
    assert_eq!(thopters.len(), 2);
    assert!(s.has_keyword(thopters[0], Keyword::Flying));
}

/// Skill Borrower: with an artifact or creature card on top it has that
/// card's activated abilities (Cathartic Adept's mill); not with a land.
#[test]
fn skill_borrower_borrows_from_the_top_card() {
    let s = Scenario::new()
        .battlefield(P0, &[SKILL_BORROWER])
        .library(P0, &[CATHARTIC_ADEPT, FOREST])
        .library(P1, &[FOREST, ISLAND])
        .build();
    let b = bf(&s, P0, &SKILL_BORROWER);
    let i = ability_index(&s, b, "mills a card");
    let t = settle(&activate(&s, P0, b, i, vec![Target::Player(P1)], Payment::default()).unwrap());
    assert_eq!(t.player(P1).library.len(), 1);
    let s = Scenario::new()
        .battlefield(P0, &[SKILL_BORROWER])
        .library(P0, &[FOREST, CATHARTIC_ADEPT])
        .build();
    let b = bf(&s, P0, &SKILL_BORROWER);
    assert!(
        s.abilities_of(b)
            .iter()
            .all(|a| !matches!(a, Ability::Activated(_)))
    );
}

/// Spell Snip: counters the spell unless its controller pays {1}; cycling
/// {2}.
#[test]
fn spell_snip_counters_unless_paid() {
    for pays in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[LIGHTNING_BOLT])
            .hand(P1, &[SPELL_SNIP])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 1)
            .mana(P1, ManaType::Blue, 1)
            .mana(P1, ManaType::Colorless, 2)
            .build();
        let s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let bolt = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P0));
        let s = cast(
            &s,
            P1,
            &SPELL_SNIP,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        );
        let s = run(&resolve_top(&s), vec![], pays);
        let s = settle(&s);
        assert_eq!(
            s.player(P1).life,
            if pays { 17 } else { 20 },
            "pays: {pays}"
        );
    }
    let s = Scenario::new()
        .hand(P0, &[SPELL_SNIP])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &SPELL_SNIP).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Sphinx's Herald: sacrifice a white, a blue and a black creature to fetch
/// Sphinx Sovereign onto the battlefield.
#[test]
fn sphinxs_herald_fetches_the_sovereign() {
    let sovereign = CardDefinition::creature(
        OracleId::new("test-sphinx-sovereign"),
        "Sphinx Sovereign",
        "{4}{W}{U}{B}",
        &["Sphinx"],
        6,
        6,
    );
    let s = Scenario::new()
        .battlefield(P0, &[SPHINXS_HERALD, AKRASAN_SQUIRE, BLISTER_BEETLE])
        .card_in_library(P0, sovereign)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let herald = bf(&s, P0, &SPHINXS_HERALD);
    let white = bf(&s, P0, &AKRASAN_SQUIRE);
    let black = bf(&s, P0, &BLISTER_BEETLE);
    let pay = |c: [ObjectId; 3]| Payment {
        additional: c.iter().map(|id| AdditionalCost::Sacrifice(*id)).collect(),
        ..Payment::from_pool()
    };
    // The Herald is itself blue (a blue creature).
    let t = run(
        &activate(&s, P0, herald, 0, vec![], pay([white, herald, black])).unwrap(),
        vec![],
        true,
    );
    assert_eq!(named(&t, "Sphinx Sovereign").len(), 1);
    // Two creatures for three costs: refused.
    assert!(activate(&s, P0, herald, 0, vec![], pay([white, white, black])).is_err());
}

/// Steelclad Serpent: can't attack unless you control another artifact; two
/// Serpents enable each other.
#[test]
fn steelclad_serpent_needs_another_artifact() {
    for (cards, attacks) in [
        (vec![STEELCLAD_SERPENT], false),
        (vec![STEELCLAD_SERPENT, SOL_RING], true),
        (vec![STEELCLAD_SERPENT, STEELCLAD_SERPENT], true),
    ] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &cards)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let serpent = bf(&s, P0, &STEELCLAD_SERPENT);
        assert_eq!(
            try_declare_attack(&s, P0, &[serpent], P1).is_ok(),
            attacks,
            "{cards:?}"
        );
    }
}

/// Tezzeret the Seeker: +1 untaps up to two artifacts (even none); -X finds
/// an artifact with mana value X or less (X at most his loyalty); -5 makes
/// your artifacts 5/5 artifact creatures.
#[test]
fn tezzeret_the_seeker_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERET_THE_SEEKER])
        .battlefield_tapped(P0, &[SOL_RING, MARBLE_CHALICE])
        .build();
    let tez = bf(&s, P0, &TEZZERET_THE_SEEKER);
    let ring = bf(&s, P0, &SOL_RING);
    let chalice = bf(&s, P0, &MARBLE_CHALICE);
    let t = settle(
        &activate(
            &s,
            P0,
            tez,
            0,
            vec![Target::Object(ring), Target::Object(chalice)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!t.object(ring).unwrap().tapped && !t.object(chalice).unwrap().tapped);
    let t = settle(&activate(&s, P0, tez, 0, vec![], Payment::default()).unwrap());
    assert_eq!(t.object(tez).unwrap().counter(&CounterKind::Loyalty), 5);
    // -X.
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERET_THE_SEEKER])
        .library(P0, &[DARKSTEEL_COLOSSUS, SOL_RING])
        .build();
    let tez = bf(&s, P0, &TEZZERET_THE_SEEKER);
    let go = |x: u32| {
        apply(
            &s,
            GameAction::activate(P0, tez, 1).x(x).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(go(5).is_err(), "more than his loyalty");
    let t = resolve_top(&go(2).unwrap());
    let colossus = find_in_library(&t, P0, &DARKSTEEL_COLOSSUS).unwrap();
    assert!(
        apply(
            &t,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![colossus]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let ring = find_in_library(&t, P0, &SOL_RING).unwrap();
    let t = choose(&t, P0, vec![ring]);
    assert!(t.find_on_battlefield(P0, &SOL_RING).is_some());
    // -5.
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERET_THE_SEEKER, SOL_RING, CLOUDHEATH_DRAKE])
        .counters(P0, &TEZZERET_THE_SEEKER, CounterKind::Loyalty, 1)
        .build();
    let tez = bf(&s, P0, &TEZZERET_THE_SEEKER);
    let t = settle(&activate(&s, P0, tez, 2, vec![], Payment::default()).unwrap());
    let ring = bf(&t, P0, &SOL_RING);
    let drake = bf(&t, P0, &CLOUDHEATH_DRAKE);
    assert_eq!((t.power(ring), t.toughness(ring)), (Some(5), Some(5)));
    assert_eq!((t.power(drake), t.toughness(drake)), (Some(5), Some(5)));
}

/// Tortoise Formation: your creatures gain shroud until end of turn.
#[test]
fn tortoise_formation_gives_shroud() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[TORTOISE_FORMATION])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TORTOISE_FORMATION,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Shroud));
    assert!(!s.has_keyword(bf(&s, P1, &HILL_GIANT), Keyword::Shroud));
}

/// Vectis Silencers: {2}{B}: deathtouch until end of turn.
#[test]
fn vectis_silencers_gains_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[VECTIS_SILENCERS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let v = bf(&s, P0, &VECTIS_SILENCERS);
    let s = settle(&activate(&s, P0, v, 0, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(v, Keyword::Deathtouch));
}
