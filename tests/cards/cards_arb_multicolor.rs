//! Behaviour tests for the multicolor Alara Reborn (ARB) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Arsenal Thresher: "As this creature enters, you may reveal any number
/// of other artifact cards from your hand. This creature enters with a
/// +1/+1 counter on it for each card revealed this way."
#[test]
fn arsenal_thresher_enters_with_a_counter_per_artifact_revealed() {
    let s = Scenario::new()
        .hand(
            P0,
            &[ARSENAL_THRESHER, ORNITHOPTER, SOL_RING, GRIZZLY_BEARS],
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARSENAL_THRESHER,
        vec![],
        Payment::from_pool(),
    ));
    let thopter = s.find_in_hand(P0, &ORNITHOPTER).unwrap();
    let ring = s.find_in_hand(P0, &SOL_RING).unwrap();
    let s = choose(&s, P0, vec![thopter, ring]);
    let me = s.find_on_battlefield(P0, &ARSENAL_THRESHER).unwrap();
    assert_eq!(s.power(me), Some(4));
    assert_eq!(s.player(P0).hand.len(), 3);
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Resolves the stack: a "may" is accepted, a discard takes the first cards,
/// a choose-cards/objects decision takes `pick`, a cascade offer is cast free
/// at `targets`, an ordering is kept.
fn resolve(s: &GameState, pick: &[ObjectId], targets: &[Target]) -> GameState {
    let mut s = s.clone();
    for _ in 0..60 {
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
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::OrderCards { cards, .. },
                ..
            }) => choose(&s, player, cards),
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::CastIfAble { card, .. },
                ..
            }) => {
                let t = targets.to_vec();
                act(
                    &s,
                    GameAction::cast(player, card)
                        .targets(t)
                        .payment(free())
                        .build(),
                )
            }
            Some(Decision::TriggerTargets { player, .. }) => {
                choose_targets(&s, player, targets.to_vec())
            }
            Some(other) => panic!("unexpected {other:?}"),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

fn counters_on(s: &GameState, id: ObjectId, kind: CounterKind) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&kind)
        .copied()
        .unwrap_or(0)
}

/// Ardent Plea: exalted gives a lone attacker +1/+1; cascade casts the first
/// cheaper nonland card free (a more expensive one is skipped).
#[test]
fn ardent_plea_has_exalted_and_cascade() {
    let s = Scenario::new()
        .battlefield(P0, &[ARDENT_PLEA, GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve(&s, &[], &[]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));

    let s = Scenario::new()
        .hand(P0, &[ARDENT_PLEA])
        .library(P0, &[SERRA_ANGEL, LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P0, &ARDENT_PLEA, vec![], Payment::from_pool());
    let s = resolve(&s, &[], &[Target::Player(P1)]);
    assert_eq!(
        s.player(P1).life,
        17,
        "Lightning Bolt (mana value 1) was cast free"
    );
    assert!(s.find_on_battlefield(P0, &ARDENT_PLEA).is_some());
}

/// Aven Mimeomancer: at your upkeep a feather counter on a creature makes it a
/// 3/1 flier for as long as it has one, even if Mimeomancer leaves.
#[test]
fn aven_mimeomancer_makes_a_creature_a_3_1_flier() {
    let s = Scenario::new()
        .step(Step::Untap)
        .battlefield(P0, &[AVEN_MIMEOMANCER])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let mimeo = bf(&s, P0, &AVEN_MIMEOMANCER);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve(&s, &[], &[Target::Object(angel)]);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(3), Some(1)));
    assert!(s.has_keyword(angel, Keyword::Flying));
    assert_eq!(
        counters_on(&s, angel, CounterKind::Named("feather".into())),
        1
    );
    let _ = mimeo;
}

/// Ethercaste Knight: exalted.
#[test]
fn ethercaste_knight_has_exalted() {
    let s = Scenario::new()
        .battlefield(P0, &[ETHERCASTE_KNIGHT])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let knight = bf(&s, P0, &ETHERCASTE_KNIGHT);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[knight], P1);
    let s = resolve(&s, &[], &[]);
    assert_eq!((s.power(knight), s.toughness(knight)), (Some(2), Some(4)));
}

/// Ethersworn Shieldmage: "When this creature enters, prevent all damage that
/// would be dealt to artifact creatures this turn." Creatures that become
/// artifact creatures or arrive later this turn are covered; others aren't.
#[test]
fn ethersworn_shieldmage_protects_artifact_creatures_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ORNITHOPTER, GRIZZLY_BEARS])
        .hand(
            P0,
            &[
                ETHERSWORN_SHIELDMAGE,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
            ],
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Red, 3)
        .build();
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ETHERSWORN_SHIELDMAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[], &[]);
    let shieldmage = bf(&s, P0, &ETHERSWORN_SHIELDMAGE);
    for target in [thopter, shieldmage] {
        let s2 = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        assert_eq!(s2.object(target).unwrap().damage, 0, "prevented");
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "not an artifact creature"
    );
}

/// The Borderposts: "You may pay {1} and return a basic land you control to its
/// owner's hand rather than pay this spell's mana cost. This artifact enters
/// tapped. {T}: Add {W} or {U}."
#[test]
fn borderposts_cast_for_one_and_a_basic_land() {
    for (post, a, b) in [
        (FIELDMIST_BORDERPOST, ManaType::White, ManaType::Blue),
        (MISTVEIN_BORDERPOST, ManaType::Blue, ManaType::Black),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[FOREST, SOL_RING])
            .hand(P0, std::slice::from_ref(&post))
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let card = s.find_in_hand(P0, &post).unwrap();
        let forest = bf(&s, P0, &FOREST);
        let ring = bf(&s, P0, &SOL_RING);
        let pay = |land: ObjectId| Payment {
            alternative: Some(AlternativeCost::Printed),
            additional: vec![AdditionalCost::Return(land)],
            ..Payment::from_pool()
        };
        assert!(
            cast_from(&s, P0, card, vec![], pay(ring)).is_err(),
            "must return a basic land"
        );
        let s = resolve_top(&cast_from(&s, P0, card, vec![], pay(forest)).unwrap());
        assert!(s.find_in_hand(P0, &FOREST).is_some(), "the Forest returned");
        let post_id = bf(&s, P0, &post);
        assert!(s.object(post_id).unwrap().tapped, "enters tapped");
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&post))
            .build();
        let id = bf(&s, P0, &post);
        for colour in [a, b] {
            let t = activate_for_mana(&s, P0, id, 2, Payment::default(), colour).unwrap();
            assert_eq!(t.player(P0).mana_pool.get(colour), 1);
        }
    }
}

/// Filigree Angel: "When this creature enters, you gain 3 life for each
/// artifact you control." It counts itself.
#[test]
fn filigree_angel_gains_three_life_per_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[ORNITHOPTER, SOL_RING])
        .battlefield(P1, &[GOLDEN_EGG])
        .hand(P0, &[FILIGREE_ANGEL])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &FILIGREE_ANGEL, vec![], Payment::from_pool()));
    let s = resolve(&s, &[], &[]);
    assert_eq!(
        s.player(P0).life,
        29,
        "three artifacts, itself included, 3 each"
    );
}

/// Glassdust Hulk: another artifact you control entering gives +1/+1 and
/// unblockability; Cycling {W/U}.
#[test]
fn glassdust_hulk_grows_and_evades_when_an_artifact_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[GLASSDUST_HULK])
        .hand(P0, &[ORNITHOPTER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let hulk = bf(&s, P0, &GLASSDUST_HULK);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = resolve(&s, &[], &[]);
    assert_eq!(s.power(hulk), Some(3), "a nonartifact doesn't trigger it");
    let s = cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool());
    let s = resolve(&s, &[], &[]);
    assert_eq!((s.power(hulk), s.toughness(hulk)), (Some(4), Some(5)));

    // Cycling {W/U}: discard to draw.
    let s = Scenario::new()
        .hand(P0, &[GLASSDUST_HULK])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::White, 1)
        .build();
    let hulk = s.find_in_hand(P0, &GLASSDUST_HULK).unwrap();
    let i = ability_index(&s, hulk, "ycling");
    let s = resolve_top(&activate(&s, P0, hulk, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &GLASSDUST_HULK).is_some());
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}

/// Offering to Asha: counter unless its controller pays {4}; you gain 4 life
/// either way.
#[test]
fn offering_to_asha_counters_unless_four_is_paid() {
    for (pay_it, countered) in [(false, true), (true, false)] {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[OFFERING_TO_ASHA])
            .mana(P1, ManaType::Green, 2)
            .mana(P1, ManaType::Colorless, 4)
            .mana(P0, ManaType::White, 2)
            .mana(P0, ManaType::Blue, 2)
            .build();
        let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let bears = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let s = cast(
            &s,
            P0,
            &OFFERING_TO_ASHA,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::PayCost { .. },
                ..
            }) => pay(&s, player, pay_it.then(Payment::from_pool)),
            other => panic!("expected the payment, got {other:?}"),
        };
        let s = resolve(&s, &[], &[]);
        assert_eq!(s.player(P0).life, 24, "gains 4 either way");
        assert_eq!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(), countered);
    }
}

/// Sanctum Plowbeast: Defender, plainscycling {2} and islandcycling {2}.
#[test]
fn sanctum_plowbeast_has_two_landcycling_abilities() {
    for (n, land) in [(0, PLAINS), (1, ISLAND)] {
        let s = Scenario::new()
            .hand(P0, &[SANCTUM_PLOWBEAST])
            .library(P0, &[FOREST, PLAINS, ISLAND, FOREST])
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let card = s.find_in_hand(P0, &SANCTUM_PLOWBEAST).unwrap();
        let target = find_in_library(&s, P0, &land).unwrap();
        let i = ability_index(&s, card, "cycling") + n;
        let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
        let s = resolve(&s, &[target], &[]);
        assert!(s.find_in_hand(P0, &land).is_some());
        assert!(s.find_in_graveyard(P0, &SANCTUM_PLOWBEAST).is_some());
    }
}

/// Shield of the Righteous: equipped creature gets +0/+2 and vigilance; a
/// creature it blocks doesn't untap during its controller's next untap step.
#[test]
fn shield_of_the_righteous_freezes_what_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SHIELD_OF_THE_RIGHTEOUS, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[giant], P0);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: giant,
            }],
        )
        .build(),
    );
    let s = resolve(&s, &[], &[]);
    // The Giant stays tapped through its controller's next untap step.
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    assert!(s.object(giant).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 5 && s.turn.step == Step::Draw);
    assert!(
        !s.object(giant).unwrap().tapped,
        "only the next untap step is skipped"
    );
}

/// Sovereigns of Lost Alara: exalted; when a creature you control attacks
/// alone, you may search for an Aura that could enchant it.
#[test]
fn sovereigns_of_lost_alara_fetches_an_aura_for_a_lone_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[SOVEREIGNS_OF_LOST_ALARA, GRIZZLY_BEARS])
        .library(P0, &[FOREST, RIOT_SPIKES, FOREST])
        .library(P1, &[FOREST; 4])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let spikes = find_in_library(&s, P0, &RIOT_SPIKES).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve(&s, &[spikes], &[]);
    assert!(s.find_on_battlefield(P0, &RIOT_SPIKES).is_some());
    // Exalted (+1/+1) and Riot Spikes (+2/-1): 5/2... Bears is 2/2.
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(2)));
}

/// Stormcaller's Boon: "Sacrifice this enchantment: Creatures you control gain
/// flying until end of turn."
#[test]
fn stormcallers_boon_gives_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[STORMCALLERS_BOON, GRIZZLY_BEARS])
        .build();
    let boon = bf(&s, P0, &STORMCALLERS_BOON);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, boon, "gain flying");
    let s = resolve_top(&activate(&s, P0, boon, i, vec![], Payment::default()).unwrap());
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.find_in_graveyard(P0, &STORMCALLERS_BOON).is_some());
}

/// Unbender Tine: "{T}: Untap another target permanent."
#[test]
fn unbender_tine_untaps_another_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[UNBENDER_TINE])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .build();
    let tine = bf(&s, P0, &UNBENDER_TINE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(
        activate(
            &s,
            P0,
            tine,
            0,
            vec![Target::Object(tine)],
            Payment::default()
        )
        .is_err(),
        "another permanent"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tine,
            0,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!s.object(bears).unwrap().tapped);
}

/// Architects of Will: when it enters, look at the top three cards of target
/// player's library and put them back in any order; Cycling {U/B}.
#[test]
fn architects_of_will_reorders_three_cards_and_cycles() {
    let s = Scenario::new()
        .hand(P0, &[ARCHITECTS_OF_WILL])
        .library(P1, &[GRIZZLY_BEARS, HILL_GIANT, LLANOWAR_ELVES, FOREST])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARCHITECTS_OF_WILL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[], &[Target::Player(P1)]);
    assert_eq!(s.player(P1).library.len(), 4, "nothing lost");

    let s = Scenario::new()
        .hand(P0, &[ARCHITECTS_OF_WILL])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Black, 1)
        .build();
    let card = s.find_in_hand(P0, &ARCHITECTS_OF_WILL).unwrap();
    let i = ability_index(&s, card, "ycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &ARCHITECTS_OF_WILL).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Brainbite: "Target opponent reveals their hand. You choose a card from it.
/// That player discards that card. Draw a card." You draw even if they have
/// no cards.
#[test]
fn brainbite_discards_a_chosen_card_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[BRAINBITE])
        .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &BRAINBITE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve(&s, &[giant], &[]);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");

    let s = Scenario::new()
        .hand(P0, &[BRAINBITE])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &BRAINBITE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve(&s, &[], &[]);
    assert_eq!(
        s.player(P0).hand.len(),
        1,
        "drew even with nothing to discard"
    );
}

/// Deny Reality: cascade and "Return target permanent to its owner's hand."
#[test]
fn deny_reality_bounces_a_permanent_and_cascades() {
    let s = Scenario::new()
        .hand(P0, &[DENY_REALITY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &DENY_REALITY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve(&s, &[], &[Target::Player(P1)]);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).life, 17, "the cascaded Bolt");
}

/// Etherium Abomination: Unearth {1}{U}{B}.
#[test]
fn etherium_abomination_unearths() {
    let s = Scenario::new()
        .graveyard(P0, &[ETHERIUM_ABOMINATION])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let card = s.find_in_graveyard(P0, &ETHERIUM_ABOMINATION).unwrap();
    let i = ability_index(&s, card, "nearth");
    let s = resolve_top(&activate_from_graveyard_index(&s, card, i));
    let abom = bf(&s, P0, &ETHERIUM_ABOMINATION);
    assert!(s.has_keyword(abom, Keyword::Haste));
    let s = through_end_step(&s);
    assert!(
        s.find_on_battlefield(P0, &ETHERIUM_ABOMINATION).is_none(),
        "exiled at the end step"
    );
    assert!(s.find_in_graveyard(P0, &ETHERIUM_ABOMINATION).is_none());
}

fn activate_from_graveyard_index(s: &GameState, card: ObjectId, i: usize) -> GameState {
    act(
        s,
        GameAction::activate(P0, card, i)
            .payment(Payment::from_pool())
            .build(),
    )
}

/// Illusory Demon: "Flying. When you cast a spell, sacrifice this creature."
#[test]
fn illusory_demon_is_sacrificed_when_you_cast_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[ILLUSORY_DEMON])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let demon = bf(&s, P0, &ILLUSORY_DEMON);
    assert!(s.has_keyword(demon, Keyword::Flying));
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &ILLUSORY_DEMON).is_some());
    assert_eq!(
        s.player(P1).life,
        20,
        "the trigger resolved before the spell"
    );
}

/// Jhessian Zombies: fear and islandcycling {2}, swampcycling {2}.
#[test]
fn jhessian_zombies_has_fear_and_two_landcycling_abilities() {
    for (n, land) in [(0, ISLAND), (1, SWAMP)] {
        let s = Scenario::new()
            .hand(P0, &[JHESSIAN_ZOMBIES])
            .library(P0, &[FOREST, ISLAND, SWAMP])
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let card = s.find_in_hand(P0, &JHESSIAN_ZOMBIES).unwrap();
        let target = find_in_library(&s, P0, &land).unwrap();
        let i = ability_index(&s, card, "cycling") + n;
        let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
        let s = resolve(&s, &[target], &[]);
        assert!(s.find_in_hand(P0, &land).is_some());
    }
    let s = Scenario::new().battlefield(P0, &[JHESSIAN_ZOMBIES]).build();
    let z = bf(&s, P0, &JHESSIAN_ZOMBIES);
    assert!(s.has_keyword(z, Keyword::Fear));
}

/// Kathari Remnant: flying, "{B}: Regenerate this creature.", cascade.
#[test]
fn kathari_remnant_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[KATHARI_REMNANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let remnant = bf(&s, P0, &KATHARI_REMNANT);
    let i = ability_index(&s, remnant, "Regenerate");
    let s = resolve_top(&activate(&s, P0, remnant, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(remnant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &KATHARI_REMNANT).is_some());
}

/// Lich Lord of Unx: makes Zombie Wizard tokens; "{U}{U}{B}{B}: Target player
/// loses X life and mills X cards, where X is the number of Zombies you control."
#[test]
fn lich_lord_of_unx_makes_zombies_and_drains() {
    let s = Scenario::new()
        .battlefield(P0, &[LICH_LORD_OF_UNX])
        .library(P1, &[FOREST; 8])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let lich = bf(&s, P0, &LICH_LORD_OF_UNX);
    let make = ability_index(&s, lich, "Create a 1/1");
    let s = resolve_top(&activate(&s, P0, lich, make, vec![], Payment::from_pool()).unwrap());
    let tokens = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Zombie Wizard Token")
        .count();
    assert_eq!(tokens, 1);
    let drain = ability_index(&s, lich, "loses X life");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            lich,
            drain,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        s.player(P1).life,
        18,
        "two Zombies: the Lich Lord and the token"
    );
    assert_eq!(s.player(P1).library.len(), 6);
}

/// Mask of Riddles: fear, and "you may draw a card" on combat damage to a
/// player.
#[test]
fn mask_of_riddles_gives_fear_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &MASK_OF_RIDDLES, P0, &GRIZZLY_BEARS)
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bears, Keyword::Fear));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = resolve(&s, &[], &[]);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Mind Funeral: reveal from the top until four lands; all revealed cards go
/// to the graveyard (the whole library if there are fewer than four).
#[test]
fn mind_funeral_mills_until_four_lands() {
    let s = Scenario::new()
        .hand(P0, &[MIND_FUNERAL])
        .library(
            P1,
            &[
                GRIZZLY_BEARS,
                FOREST,
                SHOCK,
                FOREST,
                FOREST,
                HILL_GIANT,
                FOREST,
                SERRA_ANGEL,
            ],
        )
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIND_FUNERAL,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[], &[]);
    assert_eq!(
        s.player(P1).graveyard.len(),
        7,
        "everything down to the fourth land"
    );
    assert_eq!(s.player(P1).library.len(), 1);

    let s = Scenario::new()
        .hand(P0, &[MIND_FUNERAL])
        .library(P1, &[GRIZZLY_BEARS, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIND_FUNERAL,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[], &[]);
    assert!(
        s.player(P1).library.is_empty(),
        "fewer than four lands: the whole library"
    );
}

/// Nemesis of Reason: "Whenever this creature attacks, defending player mills
/// ten cards."
#[test]
fn nemesis_of_reason_mills_ten() {
    let s = Scenario::new()
        .battlefield(P0, &[NEMESIS_OF_REASON])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 12])
        .build();
    let nemesis = bf(&s, P0, &NEMESIS_OF_REASON);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[nemesis], P1);
    let s = resolve(&s, &[], &[]);
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 10);
}

/// Soul Manipulation: choose one or both: counter target creature spell;
/// return target creature card from your graveyard to your hand.
#[test]
fn soul_manipulation_counters_a_creature_spell_and_returns_a_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SOUL_MANIPULATION])
        .graveyard(P0, &[HILL_GIANT])
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let id = s.find_in_hand(P0, &SOUL_MANIPULATION).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, id)
            .modes(vec![0, 1])
            .targets(vec![Target::Object(bears), Target::Object(giant)])
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve(&s, &[], &[]);
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "countered"
    );
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some(), "returned");
}

/// Taps `land` for `mana` into `player`'s pool.
fn tap(s: &GameState, player: PlayerId, land: &OracleId, mana: ManaType) -> GameState {
    let id = bf(s, player, land);
    activate_for_mana(s, player, id, 0, Payment::default(), mana).unwrap()
}

/// Talon Trooper: a 2/3 flier.
#[test]
fn talon_trooper_is_a_two_three_flier() {
    let s = Scenario::new().battlefield(P0, &[TALON_TROOPER]).build();
    let t = bf(&s, P0, &TALON_TROOPER);
    assert!(s.has_keyword(t, Keyword::Flying));
    assert_eq!((s.power(t), s.toughness(t)), (Some(2), Some(3)));
}

/// Aven Mimeomancer: the effect lasts while the creature has a feather counter,
/// even after Mimeomancer leaves, and ends when the counter is removed.
#[test]
fn aven_mimeomancer_effect_lasts_as_long_as_the_counter() {
    let s = Scenario::new()
        .step(Step::Untap)
        .battlefield(P0, &[AVEN_MIMEOMANCER, GRIZZLY_BEARS, HEX_PARASITE])
        .battlefield(P0, &[MOUNTAIN, SWAMP, ISLAND])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let mimeo = bf(&s, P0, &AVEN_MIMEOMANCER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let parasite = bf(&s, P0, &HEX_PARASITE);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve(&s, &[], &[Target::Object(bears)]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(1)));
    assert!(s.has_keyword(bears, Keyword::Flying));

    // Mimeomancer dies: the effect stays.
    let s = tap(&s, P0, &MOUNTAIN, ManaType::Red);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(mimeo)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &AVEN_MIMEOMANCER).is_none());
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(1)));
    assert!(s.has_keyword(bears, Keyword::Flying));

    // Removing the counter ends it.
    let s = tap(&s, P0, &SWAMP, ManaType::Black);
    let s = tap(&s, P0, &ISLAND, ManaType::Blue);
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            parasite,
            0,
            vec![Target::Object(bears)],
            Payment::from_pool(),
            1,
        )
        .unwrap(),
    );
    let s = option(&s, P0, 1);
    assert_eq!(
        counters_on(&s, bears, CounterKind::Named("feather".into())),
        0
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
    assert!(!s.has_keyword(bears, Keyword::Flying));
}

/// Aven Mimeomancer: "you may put" a counter; declining changes nothing.
#[test]
fn aven_mimeomancer_may_decline() {
    let s = Scenario::new()
        .step(Step::Untap)
        .battlefield(P0, &[AVEN_MIMEOMANCER, GRIZZLY_BEARS])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(
        counters_on(&s, bears, CounterKind::Named("feather".into())),
        0
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
}

/// Borderposts: the returned basic land may be tapped.
#[test]
fn borderpost_returns_a_tapped_basic_land() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[FOREST])
        .hand(P0, &[FIELDMIST_BORDERPOST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let card = s.find_in_hand(P0, &FIELDMIST_BORDERPOST).unwrap();
    let forest = bf(&s, P0, &FOREST);
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Printed),
                additional: vec![AdditionalCost::Return(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &FIELDMIST_BORDERPOST).is_some());
}

/// Borderposts: tap a basic land for mana, then spend that mana and return
/// that same land to pay the alternative cost.
#[test]
fn borderpost_returns_the_land_it_tapped_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[MISTVEIN_BORDERPOST])
        .build();
    let s = tap(&s, P0, &FOREST, ManaType::Green);
    let card = s.find_in_hand(P0, &MISTVEIN_BORDERPOST).unwrap();
    let forest = bf(&s, P0, &FOREST);
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Printed),
                additional: vec![AdditionalCost::Return(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &MISTVEIN_BORDERPOST).is_some());
}

/// Ethersworn Shieldmage: it doesn't lock in the affected permanents; an
/// artifact creature that arrives later this turn is covered too.
#[test]
fn ethersworn_shieldmage_covers_artifact_creatures_that_arrive_later() {
    let s = Scenario::new()
        .hand(P0, &[ETHERSWORN_SHIELDMAGE, ORNITHOPTER, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ETHERSWORN_SHIELDMAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[], &[]);
    let s = resolve_top(&cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool()));
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(thopter)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(thopter).unwrap().damage, 0, "prevented");
}

/// Ethersworn Shieldmage: the prevention lasts only this turn.
#[test]
fn ethersworn_shieldmage_prevention_ends_with_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ORNITHOPTER])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[ETHERSWORN_SHIELDMAGE])
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ETHERSWORN_SHIELDMAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[], &[]);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let s = tap(&s, P1, &MOUNTAIN, ManaType::Red);
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(thopter)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &ORNITHOPTER).is_some());
}

/// Architects of Will: the top three cards go back in the order chosen.
#[test]
fn architects_of_will_puts_the_cards_back_in_the_chosen_order() {
    let s = Scenario::new()
        .hand(P0, &[ARCHITECTS_OF_WILL])
        .library(P1, &[GRIZZLY_BEARS, HILL_GIANT, LLANOWAR_ELVES, FOREST])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let elves = find_in_library(&s, P1, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARCHITECTS_OF_WILL,
        vec![],
        Payment::from_pool(),
    ));
    let s = match s.pending.clone() {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        _ => s,
    };
    let s = resolve_top(&s);
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => cards.clone(),
        other => panic!("expected an ordering, got {other:?}"),
    };
    assert_eq!(cards.len(), 3, "only the top three");
    let mut reversed = cards.clone();
    reversed.reverse();
    let s = choose(&s, P0, reversed);
    assert_eq!(s.player(P1).library.len(), 4);
    assert_eq!(
        s.player(P1).library[0],
        elves,
        "the third card is now on top"
    );
}

/// Sanctum Plowbeast: defender, and the search may find nothing.
#[test]
fn sanctum_plowbeast_defends_and_may_decline_to_find() {
    let s = Scenario::new()
        .battlefield(P0, &[SANCTUM_PLOWBEAST])
        .build();
    let id = bf(&s, P0, &SANCTUM_PLOWBEAST);
    assert!(s.has_keyword(id, Keyword::Defender));

    let s = Scenario::new()
        .hand(P0, &[SANCTUM_PLOWBEAST])
        .library(P0, &[FOREST, PLAINS, ISLAND, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &SANCTUM_PLOWBEAST).unwrap();
    let i = ability_index(&s, card, "cycling");
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve(&s, &[], &[]);
    assert!(s.find_in_hand(P0, &PLAINS).is_none());
    assert!(s.find_in_hand(P0, &ISLAND).is_none());
    assert!(s.find_in_graveyard(P0, &SANCTUM_PLOWBEAST).is_some());
    assert_eq!(s.player(P0).library.len(), 4, "shuffled, nothing taken");
}

/// Glassdust Hulk: "can't be blocked this turn" holds when the artifact
/// enters before blockers.
#[test]
fn glassdust_hulk_cant_be_blocked_after_an_artifact_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[GLASSDUST_HULK])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ETHERSWORN_SHIELDMAGE])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .battlefield(P0, &[PLAINS, ISLAND, FOREST])
        .build();
    let hulk = bf(&s, P0, &GLASSDUST_HULK);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[hulk], P1);
    let s = tap(&s, P0, &PLAINS, ManaType::White);
    let s = tap(&s, P0, &ISLAND, ManaType::Blue);
    let s = tap(&s, P0, &FOREST, ManaType::Green);
    let s = cast(&s, P0, &ETHERSWORN_SHIELDMAGE, vec![], Payment::from_pool());
    let s = resolve(&s, &[], &[]);
    assert_eq!(s.power(hulk), Some(4));
    let s = to_declare_blockers(&s);
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: hulk,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err(), "can't be blocked this turn");
}

/// Glassdust Hulk: once blocked, the trigger doesn't unblock it.
#[test]
fn glassdust_hulk_stays_blocked_when_an_artifact_enters_later() {
    let s = Scenario::new()
        .battlefield(P0, &[GLASSDUST_HULK])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ETHERSWORN_SHIELDMAGE])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .battlefield(P0, &[PLAINS, ISLAND, FOREST])
        .build();
    let hulk = bf(&s, P0, &GLASSDUST_HULK);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[hulk], P1);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: hulk,
            }],
        )
        .build(),
    );
    let s = tap(&s, P0, &PLAINS, ManaType::White);
    let s = tap(&s, P0, &ISLAND, ManaType::Blue);
    let s = tap(&s, P0, &FOREST, ManaType::Green);
    let s = cast(&s, P0, &ETHERSWORN_SHIELDMAGE, vec![], Payment::from_pool());
    let s = resolve(&s, &[], &[]);
    let s = advance_until(&s, |s| s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(
        s.player(P1).life,
        20,
        "still blocked: no damage to the player"
    );
}

/// Mask of Riddles: on a creature you don't control, its controller deals the
/// damage but you control the trigger and may draw; the draw is optional.
#[test]
fn mask_of_riddles_on_an_opponents_creature() {
    for (answer, drawn) in [(1, 1), (0, 0)] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .attached(P0, &MASK_OF_RIDDLES, P1, &GRIZZLY_BEARS)
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
            .build();
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = to_declare_attackers(&s);
        let s = attack(&s, P1, &[bears], P0);
        let s = to_declare_blockers(&s);
        let s = act(&s, GameAction::declare_blockers(P0, vec![]).build());
        let s = advance_until(&s, |s| s.player(P0).life < 20);
        let s = resolve_top(&s);
        let s = option(&s, P0, answer);
        assert_eq!(s.player(P0).hand.len(), drawn);
        assert_eq!(s.player(P1).hand.len(), 0);
    }
}

/// Lich Lord of Unx: counts every Zombie you control, not only its tokens,
/// and not an opponent's.
#[test]
fn lich_lord_of_unx_counts_all_your_zombies() {
    let s = Scenario::new()
        .battlefield(P0, &[LICH_LORD_OF_UNX, JHESSIAN_ZOMBIES])
        .battlefield(P1, &[JHESSIAN_ZOMBIES])
        .library(P1, &[FOREST; 8])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let lich = bf(&s, P0, &LICH_LORD_OF_UNX);
    let drain = ability_index(&s, lich, "loses X life");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            lich,
            drain,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P1).library.len(), 6);
}

/// Nemesis of Reason: with fewer than ten cards, the whole library is milled.
#[test]
fn nemesis_of_reason_mills_a_short_library() {
    let s = Scenario::new()
        .battlefield(P0, &[NEMESIS_OF_REASON])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let nemesis = bf(&s, P0, &NEMESIS_OF_REASON);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[nemesis], P1);
    let s = resolve(&s, &[], &[]);
    assert!(s.player(P1).library.is_empty());
    assert_eq!(s.player(P1).graveyard.len(), 4);
    assert_eq!(s.player(P0).library.len(), 4, "only the defending player");
}

/// Stormcaller's Boon: only creatures on the battlefield as it resolves gain
/// flying (611.2c); an opponent's don't, and neither does a later arrival.
#[test]
fn stormcallers_boon_affects_only_your_creatures_on_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[STORMCALLERS_BOON, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ETHERSWORN_SHIELDMAGE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let boon = bf(&s, P0, &STORMCALLERS_BOON);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, boon, "gain flying");
    let s = resolve_top(&activate(&s, P0, boon, i, vec![], Payment::default()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &ETHERSWORN_SHIELDMAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[], &[]);
    let shieldmage = bf(&s, P0, &ETHERSWORN_SHIELDMAGE);
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(!s.has_keyword(giant, Keyword::Flying));
    assert!(!s.has_keyword(shieldmage, Keyword::Flying));
}

/// Cascade: if the spell with cascade is countered, the cascade ability still
/// resolves.
#[test]
fn cascade_resolves_even_if_the_spell_is_countered() {
    let s = Scenario::new()
        .hand(P0, &[ARDENT_PLEA])
        .hand(P1, &[COUNTERSPELL])
        .library(P0, &[SERRA_ANGEL, LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &ARDENT_PLEA, vec![], Payment::from_pool());
    let plea = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(plea)],
        Payment::from_pool(),
    );
    let s = resolve(&s, &[], &[Target::Player(P1)]);
    assert!(s.find_in_graveyard(P0, &ARDENT_PLEA).is_some(), "countered");
    assert_eq!(s.player(P1).life, 17, "the cascaded Bolt was still cast");
}

/// Cascade: casting the exiled card is optional; the exiled cards go to the
/// bottom of the library.
#[test]
fn cascade_may_decline_to_cast() {
    let s = Scenario::new()
        .hand(P0, &[ARDENT_PLEA])
        .library(P0, &[SERRA_ANGEL, LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P0, &ARDENT_PLEA, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P0).library.len(), 3, "exiled cards on the bottom");
    assert!(find_in_library(&s, P0, &LIGHTNING_BOLT).is_some());
}

/// Soul Manipulation: either mode alone, and a mode with no legal target
/// can't be chosen.
#[test]
fn soul_manipulation_modes_can_be_chosen_alone() {
    let soul = |s: &GameState, modes: Vec<usize>, targets: Vec<Target>| {
        let id = s.find_in_hand(P0, &SOUL_MANIPULATION).unwrap();
        apply(
            s,
            GameAction::cast(P0, id)
                .modes(modes)
                .targets(targets)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    // Only the counter mode: the graveyard creature stays.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SOUL_MANIPULATION])
        .graveyard(P0, &[HILL_GIANT])
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = soul(&s, vec![0], vec![Target::Object(bears)]).unwrap();
    let s = resolve(&s, &[], &[]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());

    // A noncreature spell isn't a legal target for the first mode.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[SHOCK])
        .hand(P0, &[SOUL_MANIPULATION])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    assert!(soul(&s, vec![0], vec![Target::Object(shock)]).is_err());

    // Only the return mode, on your own turn with an empty stack.
    let s = Scenario::new()
        .hand(P0, &[SOUL_MANIPULATION])
        .graveyard(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    assert!(soul(&s, vec![1], vec![]).is_err(), "needs its target");
    let s = soul(&s, vec![1], vec![Target::Object(giant)]).unwrap();
    let s = resolve(&s, &[], &[]);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());

    // No creature card in the graveyard: that mode can't be chosen.
    let s = Scenario::new()
        .hand(P0, &[SOUL_MANIPULATION])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    assert!(soul(&s, vec![1], vec![]).is_err());
}

/// Sovereigns of Lost Alara: two attackers is not "alone": no search.
#[test]
fn sovereigns_of_lost_alara_needs_a_lone_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[SOVEREIGNS_OF_LOST_ALARA, GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[FOREST, RIOT_SPIKES, FOREST])
        .library(P1, &[FOREST; 4])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears, giant], P1);
    let s = resolve(&s, &[], &[]);
    assert!(s.find_on_battlefield(P0, &RIOT_SPIKES).is_none());
    assert!(find_in_library(&s, P0, &RIOT_SPIKES).is_some());
}

/// Sovereigns of Lost Alara: the search is optional; an Aura that couldn't
/// enchant the attacker isn't found.
#[test]
fn sovereigns_of_lost_alara_may_decline_and_skips_illegal_auras() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[SOVEREIGNS_OF_LOST_ALARA, GRIZZLY_BEARS])
            .library(P0, &[WILD_GROWTH, RIOT_SPIKES, FOREST])
            .library(P1, &[FOREST; 4])
            .build()
    };
    // Declined.
    let s = setup();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &RIOT_SPIKES).is_none());
    assert!(find_in_library(&s, P0, &RIOT_SPIKES).is_some());
    // Wild Growth enchants a land: it can't be picked for a creature.
    let s = setup();
    let wild_growth = find_in_library(&s, P0, &WILD_GROWTH).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => {
            assert!(candidates.contains(&find_in_library(&s, P0, &RIOT_SPIKES).unwrap()));
            assert!(!candidates.contains(&wild_growth));
        }
        other => panic!("expected a search, got {other:?}"),
    }
}

/// Sovereigns of Lost Alara: an Aura other than "enchant creature" that could
/// enchant the attacker (an artifact creature) can be found.
#[test]
fn sovereigns_of_lost_alara_finds_an_aura_for_an_artifact_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SOVEREIGNS_OF_LOST_ALARA, ORNITHOPTER])
        .library(P0, &[ANIMATE_ARTIFACT, FOREST])
        .library(P1, &[FOREST; 4])
        .build();
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let aura = find_in_library(&s, P0, &ANIMATE_ARTIFACT).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[thopter], P1);
    let s = resolve(&s, &[aura], &[]);
    let aura = bf(&s, P0, &ANIMATE_ARTIFACT);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(thopter));
}

/// Sovereigns of Lost Alara: if the attacker is gone as the ability resolves,
/// you may still search (and shuffle) but no Aura is put onto the battlefield.
#[test]
fn sovereigns_of_lost_alara_attacker_gone_puts_no_aura() {
    let s = Scenario::new()
        .battlefield(P0, &[SOVEREIGNS_OF_LOST_ALARA, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST, RIOT_SPIKES, FOREST])
        .library(P1, &[FOREST; 4])
        .battlefield(P0, &[MOUNTAIN])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let spikes = find_in_library(&s, P0, &RIOT_SPIKES).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = tap(&s, P0, &MOUNTAIN, ManaType::Red);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve(&s, &[spikes], &[]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &RIOT_SPIKES).is_none());
    assert!(s.find_in_graveyard(P0, &RIOT_SPIKES).is_none());
    assert!(find_in_library(&s, P0, &RIOT_SPIKES).is_some());
}

// ----- Black-red, red-green and blue-black -----

/// Soulquake: every creature on the battlefield and every creature card in
/// every graveyard returns to its owner's hand; nothing else does.
#[test]
fn soulquake_returns_all_creatures_and_creature_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[SERRA_ANGEL, SHOCK])
        .graveyard(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[SOULQUAKE])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &SOULQUAKE, vec![], Payment::from_pool()));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &LLANOWAR_ELVES).is_some());
    assert!(
        s.find_on_battlefield(P0, &SOL_RING).is_some(),
        "not a creature"
    );
    assert!(
        s.find_in_graveyard(P0, &SHOCK).is_some(),
        "not a creature card"
    );
}

/// Time Sieve: tap and sacrifice five artifacts (it may sacrifice itself) for an
/// extra turn after this one.
#[test]
fn time_sieve_sacrifices_five_artifacts_for_an_extra_turn() {
    let build = |others: &[OracleId]| {
        let mut cards = vec![TIME_SIEVE];
        cards.extend_from_slice(others);
        Scenario::new()
            .battlefield(P0, &cards)
            .library(P0, &[FOREST; 8])
            .library(P1, &[FOREST; 8])
            .build()
    };
    let pay = |ids: Vec<ObjectId>| Payment {
        additional: ids.into_iter().map(AdditionalCost::Sacrifice).collect(),
        ..Payment::default()
    };
    // Itself and four others.
    let s = build(&[ORNITHOPTER, SOL_RING, GOLDEN_EGG, DARKSTEEL_RELIC]);
    let sieve = bf(&s, P0, &TIME_SIEVE);
    let ids: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0)
        .map(|o| o.id)
        .collect();
    assert_eq!(ids.len(), 5);
    let i = ability_index(&s, sieve, "extra turn");
    let after = resolve_top(&activate(&s, P0, sieve, i, vec![], pay(ids.clone())).unwrap());
    assert!(after.permanents().all(|o| o.controller != P0));
    let next = advance_until(&after, |s| s.turn.number >= 2);
    assert_eq!(next.turn.active_player, P0, "an extra turn after this one");
    let later = advance_until(&after, |s| s.turn.number >= 3);
    assert_eq!(later.turn.active_player, P1, "then the normal turn order");
    // Four artifacts aren't enough.
    assert!(activate(&s, P0, sieve, i, vec![], pay(ids[..4].to_vec())).is_err());
    // Five others: Time Sieve may stay.
    let s = build(&[
        ORNITHOPTER,
        SOL_RING,
        GOLDEN_EGG,
        DARKSTEEL_RELIC,
        MOX_PEARL,
    ]);
    let sieve = bf(&s, P0, &TIME_SIEVE);
    let others: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.id != sieve)
        .map(|o| o.id)
        .collect();
    let s = resolve_top(&activate(&s, P0, sieve, i, vec![], pay(others)).unwrap());
    assert!(s.find_on_battlefield(P0, &TIME_SIEVE).is_some());
    assert!(s.object(sieve).unwrap().tapped);
}

/// Vedalken Ghoul: defending player loses 4 life once when it becomes blocked,
/// however many creatures block it, and not when it's unblocked.
#[test]
fn vedalken_ghoul_drains_when_blocked() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[VEDALKEN_GHOUL])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
            .build()
    };
    let s = setup();
    let ghoul = bf(&s, P0, &VEDALKEN_GHOUL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[ghoul], P1);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![
                BlockDeclaration {
                    blocker: bears,
                    attacker: ghoul,
                },
                BlockDeclaration {
                    blocker: giant,
                    attacker: ghoul,
                },
            ],
        )
        .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16, "once, not per blocker");

    let s = setup();
    let ghoul = bf(&s, P0, &VEDALKEN_GHOUL);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[ghoul], P1);
    let s = to_declare_blockers(&s);
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
}

/// Anathemancer: damage equal to the nonbasic lands the target player controls,
/// on entering and again when unearthed.
#[test]
fn anathemancer_counts_nonbasic_lands_and_unearths() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST, COMMAND_TOWER, LLANOWAR_WASTES])
        .hand(P0, &[ANATHEMANCER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &ANATHEMANCER, vec![], Payment::from_pool()));
    let s = resolve(&s, &[], &[Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 18, "two nonbasic lands");

    let s = Scenario::new()
        .battlefield(P1, &[COMMAND_TOWER, FOREST])
        .graveyard(P0, &[ANATHEMANCER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let card = s.find_in_graveyard(P0, &ANATHEMANCER).unwrap();
    let i = ability_index(&s, card, "nearth");
    let s = activate_from_graveyard_index(&s, card, i);
    let s = resolve(&s, &[], &[Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_on_battlefield(P0, &ANATHEMANCER).is_some());
}

/// Bituminous Blast: 4 damage to a creature, and cascade.
#[test]
fn bituminous_blast_deals_four_and_cascades() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BITUMINOUS_BLAST])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast(
        &s,
        P0,
        &BITUMINOUS_BLAST,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = resolve(&s, &[], &[Target::Player(P1)]);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P1).life, 17, "the cascaded Bolt");
}

/// Breath of Malfegor: 5 damage to each opponent.
#[test]
fn breath_of_malfegor_hits_each_opponent() {
    let s = Scenario::new()
        .hand(P0, &[BREATH_OF_MALFEGOR])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BREATH_OF_MALFEGOR,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 15);
    assert_eq!(s.player(P0).life, 20);
}

/// Deathbringer Thoctar: a +1/+1 counter (optional) when another creature dies;
/// removing any +1/+1 counter deals 1 damage to any target.
#[test]
fn deathbringer_thoctar_grows_and_shoots() {
    for (answer, counters) in [(1, 1), (0, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[DEATHBRINGER_THOCTAR])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[SHOCK])
            .mana(P0, ManaType::Red, 1)
            .build();
        let thoctar = bf(&s, P0, &DEATHBRINGER_THOCTAR);
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = resolve_top(&s);
        let s = option(&s, P0, answer);
        assert_eq!(
            counters_on(&s, thoctar, CounterKind::PlusOnePlusOne),
            counters
        );
    }
    // A counter that came from elsewhere pays the cost too.
    let s = Scenario::new()
        .battlefield(P0, &[DEATHBRINGER_THOCTAR])
        .counters(P0, &DEATHBRINGER_THOCTAR, CounterKind::PlusOnePlusOne, 2)
        .build();
    let thoctar = bf(&s, P0, &DEATHBRINGER_THOCTAR);
    let i = ability_index(&s, thoctar, "Remove a +1/+1");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            thoctar,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(counters_on(&s, thoctar, CounterKind::PlusOnePlusOne), 1);
    assert_eq!((s.power(thoctar), s.toughness(thoctar)), (Some(4), Some(4)));
}

/// Defiler of Souls: each player sacrifices a monocolored creature of their
/// choice at their own upkeep; multicolored and colorless ones are safe.
#[test]
fn defiler_of_souls_makes_each_player_sacrifice_a_monocolored_creature() {
    let s = Scenario::new()
        .step(Step::Untap)
        .battlefield(P0, &[DEFILER_OF_SOULS, GRIZZLY_BEARS, TALON_TROOPER])
        .battlefield(P1, &[HILL_GIANT, ORNITHOPTER, TALON_TROOPER])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = advance_until(&s, |s| !s.stack.is_empty() || s.pending.is_some());
    let s = resolve(&s, &[bears], &[]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &DEFILER_OF_SOULS).is_some());
    assert!(s.find_on_battlefield(P0, &TALON_TROOPER).is_some());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1
            && s.turn.step == Step::Upkeep
            && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = resolve(&s, &[giant], &[]);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_some());
    assert!(s.find_on_battlefield(P1, &TALON_TROOPER).is_some());
}

/// Demonic Dread: the target creature can't block this turn; others can.
#[test]
fn demonic_dread_stops_one_creature_from_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .hand(P0, &[DEMONIC_DREAD])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = cast(
        &s,
        P0,
        &DEMONIC_DREAD,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve(&s, &[], &[]);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[giant], P1);
    let s = to_declare_blockers(&s);
    let block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: giant,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block(bears).is_err(), "can't block");
    assert!(block(elves).is_ok());
}

/// Demonspine Whip: {X}: the equipped creature gets +X/+0.
#[test]
fn demonspine_whip_pumps_the_equipped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &DEMONSPINE_WHIP, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let whip = bf(&s, P0, &DEMONSPINE_WHIP);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            whip,
            ability_index(&s, whip, "gets +X"),
            vec![],
            Payment::from_pool(),
            3,
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(2)));
}

/// Demonspine Whip: if it's unattached the bonus goes nowhere; if it leaves the
/// battlefield first, the creature it was attached to still gets the bonus.
#[test]
fn demonspine_whip_uses_the_creature_it_was_last_attached_to() {
    let s = Scenario::new()
        .battlefield(P0, &[DEMONSPINE_WHIP, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let whip = bf(&s, P0, &DEMONSPINE_WHIP);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            whip,
            ability_index(&s, whip, "gets +X"),
            vec![],
            Payment::from_pool(),
            2,
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(2), "nothing was equipped");

    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &DEMONSPINE_WHIP, P0, &GRIZZLY_BEARS)
        .hand(P0, &[DISENCHANT])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::White, 1)
        .build();
    let whip = bf(&s, P0, &DEMONSPINE_WHIP);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = activate_x(
        &s,
        P0,
        whip,
        ability_index(&s, whip, "gets +X"),
        vec![],
        Payment::from_pool(),
        2,
    )
    .unwrap();
    let s = cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(whip)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &DEMONSPINE_WHIP).is_none());
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(4), "it was attached when it left");
    assert!(s.find_in_graveyard(P0, &DEMONSPINE_WHIP).is_some());
}

/// Igneous Pouncer: haste, swampcycling {2} and mountaincycling {2}.
#[test]
fn igneous_pouncer_has_haste_and_two_landcycling_abilities() {
    for (n, land) in [(0, SWAMP), (1, MOUNTAIN)] {
        let s = Scenario::new()
            .hand(P0, &[IGNEOUS_POUNCER])
            .library(P0, &[FOREST, SWAMP, MOUNTAIN])
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let card = s.find_in_hand(P0, &IGNEOUS_POUNCER).unwrap();
        let target = find_in_library(&s, P0, &land).unwrap();
        let i = ability_index(&s, card, "cycling") + n;
        let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
        let s = resolve(&s, &[target], &[]);
        assert!(s.find_in_hand(P0, &land).is_some());
        assert!(s.find_in_graveyard(P0, &IGNEOUS_POUNCER).is_some());
    }
    let s = Scenario::new().battlefield(P0, &[IGNEOUS_POUNCER]).build();
    let id = bf(&s, P0, &IGNEOUS_POUNCER);
    assert!(s.has_keyword(id, Keyword::Haste));
}

/// Kathari Bomber: combat damage to a player makes two Goblins and sacrifices
/// it; unearthed, the Goblins still come and the Bomber is exiled.
#[test]
fn kathari_bomber_trades_itself_for_two_goblins() {
    let s = Scenario::new()
        .battlefield(P0, &[KATHARI_BOMBER])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let bomber = bf(&s, P0, &KATHARI_BOMBER);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bomber], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = resolve(&s, &[], &[]);
    assert_eq!(s.player(P1).life, 18);
    let goblins = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Goblin Token")
        .count();
    assert_eq!(goblins, 2);
    assert!(s.find_in_graveyard(P0, &KATHARI_BOMBER).is_some());

    let s = Scenario::new()
        .graveyard(P0, &[KATHARI_BOMBER])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let card = s.find_in_graveyard(P0, &KATHARI_BOMBER).unwrap();
    let i = ability_index(&s, card, "nearth");
    let s = resolve_top(&activate_from_graveyard_index(&s, card, i));
    let bomber = bf(&s, P0, &KATHARI_BOMBER);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bomber], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = resolve(&s, &[], &[]);
    let goblins = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Goblin Token")
        .count();
    assert_eq!(goblins, 2);
    assert!(s.find_on_battlefield(P0, &KATHARI_BOMBER).is_none());
    assert!(s.find_in_graveyard(P0, &KATHARI_BOMBER).is_none(), "exiled");
}

/// Lightning Reaver: a charge counter for combat damage to a player, and at
/// your end step it deals damage equal to its charge counters to each opponent.
#[test]
fn lightning_reaver_charges_and_burns_at_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[LIGHTNING_REAVER])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let reaver = bf(&s, P0, &LIGHTNING_REAVER);
    assert!(s.has_keyword(reaver, Keyword::Haste));
    assert!(s.has_keyword(reaver, Keyword::Fear));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[reaver], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = resolve(&s, &[], &[]);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(counters_on(&s, reaver, named_counter("charge")), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve(&s, &[], &[]);
    assert_eq!(s.player(P1).life, 16, "one charge counter, one damage");
}

fn named_counter(name: &str) -> CounterKind {
    CounterKind::Named(name.into())
}

/// Monstrous Carabid: attacks each combat if able; Cycling {B/R}.
#[test]
fn monstrous_carabid_must_attack_and_cycles() {
    let s = Scenario::new()
        .battlefield(P0, &[MONSTROUS_CARABID])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let s = to_declare_attackers(&s);
    let none = apply(
        &s,
        GameAction::declare_attackers(P0, vec![]).build(),
        &ApplyFlags::NONE,
    );
    assert!(none.is_err(), "it must attack");

    let s = Scenario::new()
        .hand(P0, &[MONSTROUS_CARABID])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand(P0, &MONSTROUS_CARABID).unwrap();
    let i = ability_index(&s, card, "ycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &MONSTROUS_CARABID).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Sanity Gnawers: the target player discards a card at random.
#[test]
fn sanity_gnawers_discards_at_random() {
    let s = Scenario::new()
        .hand(P0, &[SANITY_GNAWERS])
        .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &SANITY_GNAWERS, vec![], Payment::from_pool()));
    let s = resolve(&s, &[], &[Target::Player(P1)]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 1);

    // An empty hand: nothing happens.
    let s = Scenario::new()
        .hand(P0, &[SANITY_GNAWERS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &SANITY_GNAWERS, vec![], Payment::from_pool()));
    let s = resolve(&s, &[], &[Target::Player(P1)]);
    assert_eq!(s.player(P1).graveyard.len(), 0);
}

/// Singe-Mind Ogre: the target player reveals a random card and loses life equal
/// to its mana value.
#[test]
fn singe_mind_ogre_costs_life_equal_to_the_revealed_card() {
    for (hand, life) in [(&[SERRA_ANGEL][..], 15), (&[FOREST][..], 20), (&[][..], 20)] {
        let s = Scenario::new()
            .hand(P0, &[SINGE_MIND_OGRE])
            .hand(P1, hand)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SINGE_MIND_OGRE,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve(&s, &[], &[Target::Player(P1)]);
        assert_eq!(s.player(P1).life, life);
        assert_eq!(
            s.player(P1).hand.len(),
            hand.len(),
            "revealed, not discarded"
        );
    }
}

/// Terminate: destroys a creature even through a regeneration shield.
#[test]
fn terminate_cant_be_regenerated() {
    let s = Scenario::new()
        .battlefield(P1, &[KATHARI_REMNANT])
        .hand(P0, &[TERMINATE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Black, 1)
        .build();
    let remnant = bf(&s, P1, &KATHARI_REMNANT);
    let s = cast(
        &s,
        P0,
        &TERMINATE,
        vec![Target::Object(remnant)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let i = ability_index(&s, remnant, "Regenerate");
    let s = resolve_top(&activate(&s, P1, remnant, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &KATHARI_REMNANT).is_some());
}

/// Thought Hemorrhage: 3 damage per copy in the revealed hand; every copy in
/// their graveyard and hand is exiled, and the library ones optionally.
#[test]
fn thought_hemorrhage_exiles_every_copy() {
    for take_library in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[THOUGHT_HEMORRHAGE])
            .hand(P1, &[SHOCK, SHOCK, GRIZZLY_BEARS])
            .graveyard(P1, &[SHOCK])
            .library(P1, &[SHOCK, FOREST])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let lib_shock = find_in_library(&s, P1, &SHOCK).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &THOUGHT_HEMORRHAGE,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        let s = name(&s, P0, "Shock");
        let mut pick: Vec<ObjectId> = s
            .player(P1)
            .hand
            .iter()
            .copied()
            .filter(|c| s.object(*c).unwrap().card.name == "Shock")
            .collect();
        if take_library {
            pick.push(lib_shock);
        }
        let s = resolve(&s, &pick, &[]);
        assert_eq!(s.player(P1).life, 14, "two copies in hand, 3 each");
        let shocks = |s: &GameState| {
            s.exile
                .iter()
                .filter(|id| s.object(**id).unwrap().card.name == "Shock")
                .count()
        };
        assert_eq!(shocks(&s), if take_library { 4 } else { 3 });
        assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
        assert_eq!(s.player(P1).hand.len(), 1);
        assert!(s.player(P1).graveyard.is_empty());
    }
}

/// Thought Hemorrhage (ruling): finding the named cards in the hand is
/// optional too (only the graveyard is mandatory); the damage counts every
/// copy revealed.
#[test]
fn thought_hemorrhage_may_leave_copies_in_the_hand() {
    let s = Scenario::new()
        .hand(P0, &[THOUGHT_HEMORRHAGE])
        .hand(P1, &[SHOCK, SHOCK, GRIZZLY_BEARS])
        .graveyard(P1, &[SHOCK])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let shocks: Vec<ObjectId> = s
        .player(P1)
        .hand
        .iter()
        .copied()
        .filter(|c| s.object(*c).unwrap().card.name == "Shock")
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THOUGHT_HEMORRHAGE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Shock");
    let s = resolve(&s, &shocks[..1], &[]);
    assert_eq!(s.player(P1).life, 14);
    // One copy exiled from the hand, the other kept; the graveyard one gone.
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(s.player(P1).graveyard.is_empty());
    let exiled_shocks = s
        .exile
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == "Shock")
        .count();
    assert_eq!(exiled_shocks, 2);
}

/// Aven Mimeomancer: "for as long as it has a feather counter on it" doesn't
/// require it to stay a creature (the duration's filter is any permanent).
#[test]
fn aven_mimeomancer_duration_is_not_limited_to_creatures() {
    let json = serde_json::to_string(&cards::card(&AVEN_MIMEOMANCER).unwrap()).unwrap();
    let at = json.find("ForAsLongAs").expect("a for-as-long-as duration");
    let end = json[at..].find("\"effect\"").map_or(json.len(), |i| at + i);
    assert!(
        !json[at..end].contains("Creature"),
        "duration filter: {}",
        &json[at..end]
    );
}

/// Veinfire and Firewild Borderposts: cast for {1} and a basic land; enter
/// tapped; tap for either of two colours.
#[test]
fn veinfire_and_firewild_borderposts() {
    for (post, a, b) in [
        (VEINFIRE_BORDERPOST, ManaType::Black, ManaType::Red),
        (FIREWILD_BORDERPOST, ManaType::Red, ManaType::Green),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[FOREST, SOL_RING])
            .hand(P0, std::slice::from_ref(&post))
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let card = s.find_in_hand(P0, &post).unwrap();
        let forest = bf(&s, P0, &FOREST);
        let ring = bf(&s, P0, &SOL_RING);
        let pay = |land: ObjectId| Payment {
            alternative: Some(AlternativeCost::Printed),
            additional: vec![AdditionalCost::Return(land)],
            ..Payment::from_pool()
        };
        assert!(
            cast_from(&s, P0, card, vec![], pay(ring)).is_err(),
            "must return a basic land"
        );
        let s = resolve_top(&cast_from(&s, P0, card, vec![], pay(forest)).unwrap());
        assert!(s.find_in_hand(P0, &FOREST).is_some());
        let id = bf(&s, P0, &post);
        assert!(s.object(id).unwrap().tapped, "enters tapped");
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&post))
            .build();
        let id = bf(&s, P0, &post);
        for colour in [a, b] {
            let t = activate_for_mana(&s, P0, id, 2, Payment::default(), colour).unwrap();
            assert_eq!(t.player(P0).mana_pool.get(colour), 1);
        }
    }
}

/// Blitz Hellion: trample and haste; at the beginning of the end step (each
/// turn) its owner shuffles it into their library.
#[test]
fn blitz_hellion_shuffles_itself_away_at_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BLITZ_HELLION])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let hellion = bf(&s, P0, &BLITZ_HELLION);
    assert!(s.has_keyword(hellion, Keyword::Trample));
    assert!(s.has_keyword(hellion, Keyword::Haste));
    assert_eq!((s.power(hellion), s.toughness(hellion)), (Some(7), Some(7)));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve(&s, &[], &[]);
    assert!(s.find_on_battlefield(P0, &BLITZ_HELLION).is_none());
    assert_eq!(s.player(P0).library.len(), 5);
    assert!(find_in_library(&s, P0, &BLITZ_HELLION).is_some());
}

/// Bloodbraid Elf: haste and cascade.
#[test]
fn bloodbraid_elf_has_haste_and_cascade() {
    let s = Scenario::new()
        .hand(P0, &[BLOODBRAID_ELF])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast(&s, P0, &BLOODBRAID_ELF, vec![], Payment::from_pool());
    let s = resolve(&s, &[], &[Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 17);
    let elf = bf(&s, P0, &BLOODBRAID_ELF);
    assert!(s.has_keyword(elf, Keyword::Haste));
}

/// Colossal Might: +4/+2 and trample until end of turn.
#[test]
fn colossal_might_pumps_and_gives_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[COLOSSAL_MIGHT])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &COLOSSAL_MIGHT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(6), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Trample));
    let s = through_end_step(&s);
    let s = advance_until(&s, |s| s.turn.number >= 2);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
    assert!(!s.has_keyword(bears, Keyword::Trample));
}

/// Deadshot Minotaur: 3 damage to a creature with flying when it enters
/// (only fliers are legal targets); Cycling {R/G}.
#[test]
fn deadshot_minotaur_shoots_a_flier_and_cycles() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .hand(P0, &[DEADSHOT_MINOTAUR])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEADSHOT_MINOTAUR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "only creatures with flying"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    assert_eq!(s.object(angel).unwrap().damage, 3);

    // No creature with flying: the trigger has no target and is removed.
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[DEADSHOT_MINOTAUR])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEADSHOT_MINOTAUR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty());

    let s = Scenario::new()
        .hand(P0, &[DEADSHOT_MINOTAUR])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_hand(P0, &DEADSHOT_MINOTAUR).unwrap();
    let i = ability_index(&s, card, "ycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Dragon Broodmother: a Dragon token at the beginning of each upkeep (yours
/// and the opponent's), which may devour creatures (two counters each).
#[test]
fn dragon_broodmother_makes_a_dragon_each_upkeep() {
    let s = Scenario::new()
        .step(Step::Untap)
        .battlefield(P0, &[DRAGON_BROODMOTHER, GRIZZLY_BEARS])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let dragons = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Dragon Token" && o.card.is_token)
            .map(|o| o.id)
            .collect::<Vec<_>>()
    };
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let Some(Decision::EnterSacrificing { candidates, .. }) = s.pending.clone() else {
        panic!("expected devour's choice, got {:?}", s.pending);
    };
    assert!(candidates.contains(&bears));
    let s = choose(&s, P0, vec![bears]);
    let first = dragons(&s);
    assert_eq!(first.len(), 1);
    assert_eq!(
        (s.power(first[0]), s.toughness(first[0])),
        (Some(3), Some(3)),
        "devoured one creature: two counters"
    );
    assert!(s.has_keyword(first[0], Keyword::Flying));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());

    // The opponent's upkeep makes one for the Broodmother's controller too.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = match s.pending.clone() {
        Some(Decision::EnterSacrificing { .. }) => choose(&s, P0, vec![]),
        _ => s,
    };
    assert_eq!(dragons(&s).len(), 2);
}

/// Godtracker of Jund: a +1/+1 counter (optional) when a creature you control
/// with power 5 or greater enters; smaller or opposing creatures don't count.
#[test]
fn godtracker_of_jund_grows_for_big_creatures() {
    for (answer, counters) in [(1, 1), (0, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[GODTRACKER_OF_JUND])
            .hand(P0, &[GORGER_WURM])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let god = bf(&s, P0, &GODTRACKER_OF_JUND);
        let s = resolve_top(&cast(&s, P0, &GORGER_WURM, vec![], Payment::from_pool()));
        let s = match s.pending.clone() {
            Some(Decision::EnterSacrificing { .. }) => choose(&s, P0, vec![]),
            _ => s,
        };
        let s = resolve_top(&s);
        let s = option(&s, P0, answer);
        assert_eq!(counters_on(&s, god, CounterKind::PlusOnePlusOne), counters);
    }
    let s = Scenario::new()
        .battlefield(P0, &[GODTRACKER_OF_JUND])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let god = bf(&s, P0, &GODTRACKER_OF_JUND);
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.pending.is_none());
    assert_eq!(counters_on(&s, god, CounterKind::PlusOnePlusOne), 0);
}

/// Gorger Wurm: devour 1, a +1/+1 counter per creature sacrificed as it enters.
#[test]
fn gorger_wurm_devours_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .hand(P0, &[GORGER_WURM])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &GORGER_WURM, vec![], Payment::from_pool()));
    let Some(Decision::EnterSacrificing { candidates, .. }) = s.pending.clone() else {
        panic!("expected devour's choice, got {:?}", s.pending);
    };
    let s = choose(&s, P0, candidates);
    let wurm = bf(&s, P0, &GORGER_WURM);
    assert_eq!((s.power(wurm), s.toughness(wurm)), (Some(7), Some(7)));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GORGER_WURM])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &GORGER_WURM, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![]);
    let wurm = bf(&s, P0, &GORGER_WURM);
    assert_eq!(s.power(wurm), Some(5), "devouring is optional");
}

/// Mage Slayer: when the equipped creature attacks, it deals damage equal to its
/// power to the player it's attacking (then combat damage as usual); the
/// creature deals it even if the Equipment is gone by then.
#[test]
fn mage_slayer_hits_the_defender_when_the_creature_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &MAGE_SLAYER, P0, &HILL_GIANT)
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[giant], P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17, "3 from the trigger");
    let s = advance_until(&s, |s| s.player(P1).life < 17);
    assert_eq!(s.player(P1).life, 14, "then combat damage");

    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, PLAINS, ISLAND])
        .attached(P0, &MAGE_SLAYER, P0, &HILL_GIANT)
        .hand(P0, &[DISENCHANT])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let slayer = bf(&s, P0, &MAGE_SLAYER);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[giant], P1);
    let s = tap(&s, P0, &PLAINS, ManaType::White);
    let s = tap(&s, P0, &ISLAND, ManaType::Blue);
    let s = cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(slayer)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &MAGE_SLAYER).is_none());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17, "the creature still deals the damage");
}

// ----- Red-green, green-white and white-black -----

/// Predatory Advantage: a Lizard at each opponent's end step, unless that
/// player cast a creature spell this turn (the condition is rechecked on
/// resolution).
#[test]
fn predatory_advantage_makes_a_lizard_unless_a_creature_was_cast() {
    let lizards = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Lizard Token")
            .count()
    };
    let base = || {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[PREDATORY_ADVANTAGE])
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
    };
    let s = base().build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(lizards(&s), 1);

    let s = base()
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = through_end_step(&s);
    assert_eq!(lizards(&s), 0, "a creature spell was cast");

    // Casting a creature spell after it triggers (flash) stops it doing anything.
    let s = base()
        .battlefield(P1, &[PLAINS, ISLAND, FOREST])
        .hand(P1, &[ETHERSWORN_SHIELDMAGE])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = tap(&s, P1, &PLAINS, ManaType::White);
    let s = tap(&s, P1, &ISLAND, ManaType::Blue);
    let s = tap(&s, P1, &FOREST, ManaType::Green);
    let s = cast(&s, P1, &ETHERSWORN_SHIELDMAGE, vec![], Payment::from_pool());
    let s = resolve(&s, &[], &[]);
    assert_eq!(lizards(&s), 0, "no longer true as it resolves");
}

/// Rhox Brute and Grizzled Leotau are vanilla creatures.
#[test]
fn rhox_brute_and_grizzled_leotau_are_vanilla() {
    let s = Scenario::new()
        .battlefield(P0, &[RHOX_BRUTE, GRIZZLED_LEOTAU])
        .build();
    let brute = bf(&s, P0, &RHOX_BRUTE);
    let leotau = bf(&s, P0, &GRIZZLED_LEOTAU);
    assert_eq!((s.power(brute), s.toughness(brute)), (Some(4), Some(4)));
    assert_eq!((s.power(leotau), s.toughness(leotau)), (Some(1), Some(5)));
}

/// Spellbreaker Behemoth: it and your creature spells with power 5 or greater
/// can't be countered; the counterspell still resolves, other spells are.
#[test]
fn spellbreaker_behemoth_protects_big_creature_spells() {
    let counter_it = |hand: OracleId, mana: &[(ManaType, u32)], with_behemoth: bool| {
        let mut sc = Scenario::new()
            .hand(P0, std::slice::from_ref(&hand))
            .hand(P1, &[COUNTERSPELL]);
        if with_behemoth {
            sc = sc.battlefield(P0, &[SPELLBREAKER_BEHEMOTH]);
        }
        for (m, n) in mana {
            sc = sc.mana(P0, *m, *n);
        }
        let s = sc.mana(P1, ManaType::Blue, 2).build();
        let s = cast(&s, P0, &hand, vec![], Payment::from_pool());
        let spell = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P0));
        let s = cast(
            &s,
            P1,
            &COUNTERSPELL,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        );
        let s = resolve(&s, &[], &[]);
        assert!(
            s.find_in_graveyard(P1, &COUNTERSPELL).is_some(),
            "it resolved"
        );
        s
    };
    // Itself can't be countered.
    let s = counter_it(
        SPELLBREAKER_BEHEMOTH,
        &[
            (ManaType::Red, 1),
            (ManaType::Green, 2),
            (ManaType::Colorless, 1),
        ],
        false,
    );
    assert!(s.find_on_battlefield(P0, &SPELLBREAKER_BEHEMOTH).is_some());
    // A power-5 creature spell is safe while it's out; a smaller one isn't.
    let s = counter_it(
        SIGILED_BEHEMOTH,
        &[
            (ManaType::Green, 1),
            (ManaType::White, 1),
            (ManaType::Colorless, 4),
        ],
        true,
    );
    assert!(s.find_on_battlefield(P0, &SIGILED_BEHEMOTH).is_some());
    let s = counter_it(
        HILL_GIANT,
        &[(ManaType::Red, 1), (ManaType::Colorless, 3)],
        true,
    );
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    // Without it, the big spell is countered.
    let s = counter_it(
        SIGILED_BEHEMOTH,
        &[
            (ManaType::Green, 1),
            (ManaType::White, 1),
            (ManaType::Colorless, 4),
        ],
        false,
    );
    assert!(s.find_on_battlefield(P0, &SIGILED_BEHEMOTH).is_none());
}

/// Valley Rannet and Pale Recluse: two landcycling abilities each; Pale
/// Recluse has reach.
#[test]
fn valley_rannet_and_pale_recluse_landcycle() {
    for (card, first, second) in [
        (VALLEY_RANNET, MOUNTAIN, FOREST),
        (PALE_RECLUSE, FOREST, PLAINS),
    ] {
        for (n, land) in [(0, first.clone()), (1, second.clone())] {
            let s = Scenario::new()
                .hand(P0, std::slice::from_ref(&card))
                .library(P0, &[SWAMP, MOUNTAIN, FOREST, PLAINS])
                .mana(P0, ManaType::Colorless, 2)
                .build();
            let id = s.find_in_hand(P0, &card).unwrap();
            let target = find_in_library(&s, P0, &land).unwrap();
            let i = ability_index(&s, id, "cycling") + n;
            let s = activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap();
            let s = resolve(&s, &[target], &[]);
            assert!(s.find_in_hand(P0, &land).is_some());
            assert!(s.find_in_graveyard(P0, &card).is_some());
        }
    }
    let s = Scenario::new()
        .battlefield(P0, &[PALE_RECLUSE, VALLEY_RANNET])
        .build();
    let recluse = bf(&s, P0, &PALE_RECLUSE);
    assert!(s.has_keyword(recluse, Keyword::Reach));
    let rannet = bf(&s, P0, &VALLEY_RANNET);
    assert_eq!((s.power(rannet), s.toughness(rannet)), (Some(6), Some(3)));
}

/// Vengeful Rebirth: returns a card, damage equal to its mana value if nonland,
/// and is exiled however it resolves.
#[test]
fn vengeful_rebirth_returns_a_card_and_burns() {
    let setup = |card: OracleId| {
        Scenario::new()
            .hand(P0, &[VENGEFUL_REBIRTH])
            .graveyard(P0, &[card])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build()
    };
    let s = setup(SERRA_ANGEL);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VENGEFUL_REBIRTH,
        vec![Target::Object(angel), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P1).life, 15);
    assert!(s.find_in_graveyard(P0, &VENGEFUL_REBIRTH).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Vengeful Rebirth")
    );

    // A land returns without damage.
    let s = setup(FOREST);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VENGEFUL_REBIRTH,
        vec![Target::Object(forest), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_in_graveyard(P0, &VENGEFUL_REBIRTH).is_none());

    // The second target gone: the card still returns, no damage.
    let s = Scenario::new()
        .hand(P0, &[VENGEFUL_REBIRTH, SHOCK])
        .graveyard(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &VENGEFUL_REBIRTH,
        vec![Target::Object(angel), Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve(&s, &[], &[]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P1).life, 20);
    assert!(
        s.find_in_graveyard(P0, &VENGEFUL_REBIRTH).is_none(),
        "exiled"
    );
}

/// Violent Outburst, Captured Sunlight and Enlisted Wurm: cascade plus their
/// own effects.
#[test]
fn violent_outburst_captured_sunlight_and_enlisted_wurm() {
    // Violent Outburst: +1/+0 for creatures you control, after the cascaded Bolt.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[VIOLENT_OUTBURST])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &VIOLENT_OUTBURST, vec![], Payment::from_pool());
    let s = resolve(&s, &[], &[Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(2)));

    // Captured Sunlight.
    let s = Scenario::new()
        .hand(P0, &[CAPTURED_SUNLIGHT])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast(&s, P0, &CAPTURED_SUNLIGHT, vec![], Payment::from_pool());
    let s = resolve(&s, &[], &[Target::Player(P1)]);
    assert_eq!(s.player(P0).life, 24);
    assert_eq!(s.player(P1).life, 17);

    // Enlisted Wurm.
    let s = Scenario::new()
        .hand(P0, &[ENLISTED_WURM])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast(&s, P0, &ENLISTED_WURM, vec![], Payment::from_pool());
    let s = resolve(&s, &[], &[Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_on_battlefield(P0, &ENLISTED_WURM).is_some());
}

/// Vithian Renegades: destroys target artifact (mandatory target).
#[test]
fn vithian_renegades_destroys_an_artifact() {
    let s = Scenario::new()
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .hand(P0, &[VITHIAN_RENEGADES])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ring = bf(&s, P1, &SOL_RING);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &VITHIAN_RENEGADES,
        vec![],
        Payment::from_pool(),
    ));
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(bears)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "only artifacts");
    let s = resolve(&s, &[], &[Target::Object(ring)]);
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
}

/// Behemoth Sledge: +2/+2, trample and lifelink.
#[test]
fn behemoth_sledge_gives_trample_and_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &BEHEMOTH_SLEDGE, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
}

/// Dauntless Escort: sacrifice it and the creatures you control then gain
/// indestructible; creatures arriving later don't.
#[test]
fn dauntless_escort_protects_the_team_it_finds() {
    let s = Scenario::new()
        .battlefield(P0, &[DAUNTLESS_ESCORT, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ETHERSWORN_SHIELDMAGE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let escort = bf(&s, P0, &DAUNTLESS_ESCORT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, escort, "indestructible");
    let s = resolve_top(&activate(&s, P0, escort, i, vec![], Payment::default()).unwrap());
    assert!(s.find_in_graveyard(P0, &DAUNTLESS_ESCORT).is_some());
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert!(!s.has_keyword(giant, Keyword::Indestructible));
    let s = resolve_top(&cast(
        &s,
        P0,
        &ETHERSWORN_SHIELDMAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[], &[]);
    let late = bf(&s, P0, &ETHERSWORN_SHIELDMAGE);
    assert!(!s.has_keyword(late, Keyword::Indestructible));
}

/// Knight of New Alara: +1/+1 per colour for each other multicolored creature
/// you control (not itself, not monocolored, not an opponent's).
#[test]
fn knight_of_new_alara_boosts_other_multicolored_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                KNIGHT_OF_NEW_ALARA,
                TALON_TROOPER,
                GRIZZLY_BEARS,
                LICH_LORD_OF_UNX,
            ],
        )
        .battlefield(P1, &[ILLUSORY_DEMON])
        .build();
    let knight = bf(&s, P0, &KNIGHT_OF_NEW_ALARA);
    let talon = bf(&s, P0, &TALON_TROOPER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let demon = bf(&s, P1, &ILLUSORY_DEMON);
    assert_eq!((s.power(knight), s.toughness(knight)), (Some(2), Some(2)));
    assert_eq!((s.power(talon), s.toughness(talon)), (Some(4), Some(5)));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
    assert_eq!((s.power(demon), s.toughness(demon)), (Some(4), Some(3)));
}

/// Knotvine Paladin: +1/+1 for each untapped creature you control as the
/// trigger resolves (attackers are tapped).
#[test]
fn knotvine_paladin_counts_untapped_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[KNOTVINE_PALADIN, GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let paladin = bf(&s, P0, &KNOTVINE_PALADIN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[paladin, bears], P1);
    let s = resolve(&s, &[], &[]);
    assert_eq!(
        (s.power(paladin), s.toughness(paladin)),
        (Some(3), Some(3)),
        "only the Hill Giant is untapped"
    );
}

/// Leonin Armorguard: creatures you control, itself included, get +1/+1 until
/// end of turn.
#[test]
fn leonin_armorguard_pumps_the_team_including_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LEONIN_ARMORGUARD])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEONIN_ARMORGUARD,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[], &[]);
    let guard = bf(&s, P0, &LEONIN_ARMORGUARD);
    assert_eq!((s.power(guard), s.toughness(guard)), (Some(4), Some(4)));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(3), Some(3)));
}

/// Mycoid Shepherd: gain 5 (optional) when it or another creature you control
/// with power 5 or greater dies.
#[test]
fn mycoid_shepherd_gains_life_for_big_creatures_dying() {
    let setup = |extra: OracleId| {
        Scenario::new()
            .battlefield(P0, &[MYCOID_SHEPHERD, extra])
            .hand(P1, &[TERMINATE])
            .mana(P1, ManaType::Black, 1)
            .mana(P1, ManaType::Red, 1)
            .build()
    };
    let kill = |s: &GameState, id: ObjectId| {
        let s = act(s, GameAction::pass(P0));
        let s = resolve_top(&cast(
            &s,
            P1,
            &TERMINATE,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ));
        if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        }
    };
    // A power-5 creature dies: accept.
    let s = setup(SIGILED_BEHEMOTH);
    let big = bf(&s, P0, &SIGILED_BEHEMOTH);
    let s = kill(&s, big);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).life, 25);
    // Decline.
    let s = setup(SIGILED_BEHEMOTH);
    let big = bf(&s, P0, &SIGILED_BEHEMOTH);
    let s = kill(&s, big);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).life, 20);
    // A small creature dying does nothing.
    let s = setup(GRIZZLY_BEARS);
    let small = bf(&s, P0, &GRIZZLY_BEARS);
    let s = kill(&s, small);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).life, 20);
    // The Shepherd itself dying triggers.
    let s = setup(GRIZZLY_BEARS);
    let shepherd = bf(&s, P0, &MYCOID_SHEPHERD);
    let s = kill(&s, shepherd);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).life, 25);
}

/// Qasali Pridemage: exalted, and {1}, sacrifice: destroy target artifact or
/// enchantment.
#[test]
fn qasali_pridemage_has_exalted_and_destroys_artifacts_and_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[QASALI_PRIDEMAGE])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let mage = bf(&s, P0, &QASALI_PRIDEMAGE);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[mage], P1);
    let s = resolve(&s, &[], &[]);
    assert_eq!((s.power(mage), s.toughness(mage)), (Some(3), Some(3)));

    for (target, owner) in [(SOL_RING, P1), (PREDATORY_ADVANTAGE, P1)] {
        let s = Scenario::new()
            .battlefield(P0, &[QASALI_PRIDEMAGE])
            .battlefield(P1, &[target.clone(), GRIZZLY_BEARS])
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let mage = bf(&s, P0, &QASALI_PRIDEMAGE);
        let victim = bf(&s, owner, &target);
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let i = ability_index(&s, mage, "Destroy target");
        assert!(
            activate(
                &s,
                P0,
                mage,
                i,
                vec![Target::Object(bears)],
                Payment::from_pool()
            )
            .is_err()
        );
        let s = resolve_top(
            &activate(
                &s,
                P0,
                mage,
                i,
                vec![Target::Object(victim)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        assert!(s.find_in_graveyard(P0, &QASALI_PRIDEMAGE).is_some());
        assert!(s.find_on_battlefield(P1, &target).is_none());
    }
}

/// Reborn Hope: returns a multicolored card, not a monocolored one.
#[test]
fn reborn_hope_returns_only_multicolored_cards() {
    let s = Scenario::new()
        .hand(P0, &[REBORN_HOPE])
        .graveyard(P0, &[TALON_TROOPER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let talon = s.find_in_graveyard(P0, &TALON_TROOPER).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &REBORN_HOPE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &REBORN_HOPE,
        vec![Target::Object(talon)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &TALON_TROOPER).is_some());
}

/// Sigil Captain: two +1/+1 counters on a creature that enters as a 1/1; only
/// once with two Captains (the condition is rechecked); not for other sizes.
#[test]
fn sigil_captain_counters_one_one_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGIL_CAPTAIN])
        .hand(P0, &[LLANOWAR_ELVES, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool()));
    let s = resolve(&s, &[], &[]);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    assert_eq!(counters_on(&s, elves, CounterKind::PlusOnePlusOne), 2);
    assert_eq!((s.power(elves), s.toughness(elves)), (Some(3), Some(3)));
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = resolve(&s, &[], &[]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(counters_on(&s, bears, CounterKind::PlusOnePlusOne), 0);

    // Two Captains: the second does nothing, the creature isn't 1/1 any more.
    let s = Scenario::new()
        .battlefield(P0, &[SIGIL_CAPTAIN, SIGIL_CAPTAIN])
        .hand(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool()));
    let s = resolve(&s, &[], &[]);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    assert_eq!(counters_on(&s, elves, CounterKind::PlusOnePlusOne), 2);

    // An opponent's 1/1 isn't yours.
    let s = Scenario::new()
        .battlefield(P0, &[SIGIL_CAPTAIN])
        .hand(P1, &[LLANOWAR_ELVES])
        .active_player(P1)
        .mana(P1, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P1, &LLANOWAR_ELVES, vec![], Payment::from_pool()));
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    assert_eq!(counters_on(&s, elves, CounterKind::PlusOnePlusOne), 0);
}

/// Sigil of the Nayan Gods: +1/+1 for each creature you control (the Aura's
/// controller, whoever controls the enchanted creature); Cycling {G/W}.
#[test]
fn sigil_of_the_nayan_gods_counts_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &SIGIL_OF_THE_NAYAN_GODS, P1, &HILL_GIANT)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(5), Some(5)));

    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SIGIL_OF_THE_NAYAN_GODS, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));

    let s = Scenario::new()
        .hand(P0, &[SIGIL_OF_THE_NAYAN_GODS])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::White, 1)
        .build();
    let card = s.find_in_hand(P0, &SIGIL_OF_THE_NAYAN_GODS).unwrap();
    let i = ability_index(&s, card, "ycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &SIGIL_OF_THE_NAYAN_GODS).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Sigiled Behemoth: exalted.
#[test]
fn sigiled_behemoth_has_exalted() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGILED_BEHEMOTH])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let behemoth = bf(&s, P0, &SIGILED_BEHEMOTH);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[behemoth], P1);
    let s = resolve(&s, &[], &[]);
    assert_eq!(
        (s.power(behemoth), s.toughness(behemoth)),
        (Some(6), Some(5))
    );
}

/// Wildfield Borderpost: cast for {1} and a basic land; enters tapped; {G} or {W}.
#[test]
fn wildfield_borderpost_works_like_the_other_borderposts() {
    let post = WILDFIELD_BORDERPOST;
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, SOL_RING])
        .hand(P0, std::slice::from_ref(&post))
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let card = s.find_in_hand(P0, &post).unwrap();
    let forest = bf(&s, P0, &FOREST);
    let ring = bf(&s, P0, &SOL_RING);
    let pay = |land: ObjectId| Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: vec![AdditionalCost::Return(land)],
        ..Payment::from_pool()
    };
    assert!(cast_from(&s, P0, card, vec![], pay(ring)).is_err());
    let s = resolve_top(&cast_from(&s, P0, card, vec![], pay(forest)).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.object(bf(&s, P0, &post)).unwrap().tapped);
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&post))
        .build();
    let id = bf(&s, P0, &post);
    for colour in [ManaType::Green, ManaType::White] {
        let t = activate_for_mana(&s, P0, id, 2, Payment::default(), colour).unwrap();
        assert_eq!(t.player(P0).mana_pool.get(colour), 1);
    }
}

/// Identity Crisis: exile everything in the target player's hand and graveyard,
/// but not their library or battlefield.
#[test]
fn identity_crisis_exiles_hand_and_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[IDENTITY_CRISIS, SHOCK])
        .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .graveyard(P1, &[SERRA_ANGEL])
        .library(P1, &[FOREST; 3])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &IDENTITY_CRISIS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.player(P1).hand.is_empty());
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P1).library.len(), 3);
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_some());
    assert!(
        s.find_in_hand(P0, &SHOCK).is_some(),
        "only the target player"
    );
    assert_eq!(s.exile.len(), 3);
}

/// Necromancer's Covenant: exile creature cards from the target player's
/// graveyard and make that many Zombies for you; all your Zombies have lifelink.
#[test]
fn necromancers_covenant_raises_zombies_and_gives_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[LICH_LORD_OF_UNX])
        .hand(P0, &[NECROMANCERS_COVENANT])
        .graveyard(P1, &[GRIZZLY_BEARS, HILL_GIANT, SHOCK, FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let lich = bf(&s, P0, &LICH_LORD_OF_UNX);
    let s = resolve_top(&cast(
        &s,
        P0,
        &NECROMANCERS_COVENANT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[], &[Target::Player(P1)]);
    let zombies: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Zombie Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(zombies.len(), 2, "two creature cards exiled");
    assert_eq!(s.player(P1).graveyard.len(), 2, "Shock and Forest stay");
    for z in zombies {
        assert!(s.has_keyword(z, Keyword::Lifelink));
        assert_eq!((s.power(z), s.toughness(z)), (Some(2), Some(2)));
    }
    assert!(
        s.has_keyword(lich, Keyword::Lifelink),
        "any Zombie you control"
    );
}

/// Tainted Sigil: gain life equal to the life all players lost this turn,
/// ignoring life gained.
#[test]
fn tainted_sigil_gains_the_total_life_lost() {
    let s = Scenario::new()
        .battlefield(P0, &[TAINTED_SIGIL])
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let sigil = bf(&s, P0, &TAINTED_SIGIL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 18));
    let i = ability_index(&s, sigil, "life lost");
    let s = resolve_top(&activate(&s, P0, sigil, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 22, "4 life lost by all players");
    assert!(s.find_in_graveyard(P0, &TAINTED_SIGIL).is_some());
}

/// Vectis Dominator: tap target creature unless its controller pays 2 life.
#[test]
fn vectis_dominator_taxes_life_or_taps() {
    for (pays, tapped, life) in [(false, true, 20), (true, false, 18)] {
        let s = Scenario::new()
            .battlefield(P0, &[VECTIS_DOMINATOR])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build();
        let dominator = bf(&s, P0, &VECTIS_DOMINATOR);
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = activate(
            &s,
            P0,
            dominator,
            0,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap();
        let s = resolve_top(&s);
        let s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::PayCost { .. },
                ..
            }) => pay(&s, player, pays.then(Payment::default)),
            other => panic!("expected the payment, got {other:?}"),
        };
        assert_eq!(s.object(bears).unwrap().tapped, tapped);
        assert_eq!(s.player(P1).life, life);
    }
}

/// Zealous Persecution: your creatures get +1/+1 and your opponents' get -1/-1
/// until end of turn.
#[test]
fn zealous_persecution_pumps_and_shrinks() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, ILLUSORY_DEMON])
        .hand(P0, &[ZEALOUS_PERSECUTION])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZEALOUS_PERSECUTION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(2), Some(2)));
    let s = advance_until(&s, |s| s.turn.number >= 2);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(3), Some(3)));
}

// ----- Blue-red, black-green, red-white, green-blue and the shards -----

/// Cloven Casting: pay {1} to copy a multicolored instant or sorcery you cast
/// (it can be declined, and mono-colored spells don't trigger it).
#[test]
fn cloven_casting_copies_multicolored_instants_and_sorceries() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[CLOVEN_CASTING])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .hand(P0, &[TERMINATE, SHOCK])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    // Pay {1}: the copy gets a new target.
    let s = setup();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast(
        &s,
        P0,
        &TERMINATE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        }) => pay(&s, P0, Some(Payment::from_pool())),
        other => panic!("expected the payment, got {other:?}"),
    };
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::NewTargets { .. },
            ..
        }) => choose_targets(&s, P0, vec![Target::Object(giant)]),
        other => panic!("expected the new targets, got {other:?}"),
    };
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        "the copy's target"
    );

    // Declined: only the original.
    let s = setup();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &TERMINATE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    let s = resolve(&s, &[], &[]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());

    // A mono-colored spell doesn't trigger it.
    let s = setup();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no Cloven Casting trigger");
}

/// Double Negative: counters up to two target spells.
#[test]
fn double_negative_counters_up_to_two_spells() {
    let setup = || {
        Scenario::new()
            .active_player(P1)
            .hand(P1, &[GRIZZLY_BEARS, SHOCK])
            .hand(P0, &[DOUBLE_NEGATIVE])
            .mana(P1, ManaType::Green, 2)
            .mana(P1, ManaType::Red, 1)
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    // Two spells on the stack (one cast in response to the other).
    let s = setup();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let first = spell_at(&s, 0);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let second = spell_at(&s, 1);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &DOUBLE_NEGATIVE,
        vec![Target::Object(first), Target::Object(second)],
        Payment::from_pool(),
    );
    let s = resolve(&s, &[], &[]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
    assert_eq!(s.player(P0).life, 20, "the Shock was countered");
    // Just one target.
    let s = setup();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let first = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &DOUBLE_NEGATIVE,
        vec![Target::Object(first)],
        Payment::from_pool(),
    );
    let s = resolve(&s, &[], &[]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    // No target at all.
    let s = setup();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &DOUBLE_NEGATIVE, vec![], Payment::from_pool());
    let s = resolve(&s, &[], &[]);
    assert!(s.find_in_graveyard(P0, &DOUBLE_NEGATIVE).is_some());
}

/// Magefire Wings: +2/+0 and flying.
#[test]
fn magefire_wings_gives_power_and_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &MAGEFIRE_WINGS, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(2)));
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Skyclaw Thrash: attacks; on a won flip +1/+1 and flying until end of turn.
#[test]
fn skyclaw_thrash_flips_a_coin_when_it_attacks() {
    let mut outcomes = std::collections::HashSet::new();
    for seed in 0..24 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[SKYCLAW_THRASH])
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
            .build();
        let thrash = bf(&s, P0, &SKYCLAW_THRASH);
        let s = to_declare_attackers(&s);
        let s = attack(&s, P0, &[thrash], P1);
        let s = resolve(&s, &[], &[]);
        let won = s.has_keyword(thrash, Keyword::Flying);
        let expected = if won { 5 } else { 4 };
        assert_eq!(s.power(thrash), Some(expected));
        assert_eq!(s.toughness(thrash), Some(expected));
        outcomes.insert(won);
    }
    assert_eq!(outcomes.len(), 2, "both outcomes occur");
}

/// Lord of Extinction: power and toughness equal the cards in all graveyards,
/// counted before state-based actions, so a spell landing in a graveyard counts.
#[test]
fn lord_of_extinction_counts_every_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[LORD_OF_EXTINCTION])
        .graveyard(P0, &[FOREST])
        .graveyard(P1, &[FOREST, SWAMP])
        .build();
    let lord = bf(&s, P0, &LORD_OF_EXTINCTION);
    assert_eq!((s.power(lord), s.toughness(lord)), (Some(3), Some(3)));

    let s = Scenario::new()
        .battlefield(P0, &[LORD_OF_EXTINCTION])
        .graveyard(P1, &[FOREST, SWAMP])
        .hand(P1, &[SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let lord = bf(&s, P0, &LORD_OF_EXTINCTION);
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(lord)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &LORD_OF_EXTINCTION).is_some(),
        "the Shock in the graveyard raised its toughness to 3"
    );
}

/// Marrow Chomper: devour 2 and 2 life for each creature devoured.
#[test]
fn marrow_chomper_devours_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .hand(P0, &[MARROW_CHOMPER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &MARROW_CHOMPER, vec![], Payment::from_pool()));
    let Some(Decision::EnterSacrificing { candidates, .. }) = s.pending.clone() else {
        panic!("expected devour's choice, got {:?}", s.pending);
    };
    let s = choose(&s, P0, candidates);
    let s = resolve(&s, &[], &[]);
    let chomper = bf(&s, P0, &MARROW_CHOMPER);
    assert_eq!((s.power(chomper), s.toughness(chomper)), (Some(7), Some(7)));
    assert_eq!(s.player(P0).life, 24);

    let s = Scenario::new()
        .hand(P0, &[MARROW_CHOMPER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &MARROW_CHOMPER, vec![], Payment::from_pool()));
    let s = match s.pending.clone() {
        Some(Decision::EnterSacrificing { .. }) => choose(&s, P0, vec![]),
        _ => s,
    };
    let s = resolve(&s, &[], &[]);
    assert_eq!(s.player(P0).life, 20);
}

/// Morbid Bloom: exile a creature card from any graveyard, then Saprolings
/// equal to its toughness.
#[test]
fn morbid_bloom_makes_saprolings_equal_to_toughness() {
    let s = Scenario::new()
        .hand(P0, &[MORBID_BLOOM])
        .graveyard(P1, &[SERRA_ANGEL, SHOCK])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MORBID_BLOOM,
            vec![Target::Object(shock)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature card"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &MORBID_BLOOM,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let saprolings = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Saproling Token")
        .count();
    assert_eq!(saprolings, 4);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_none());
}

/// Putrid Leech: pay 2 life for +2/+2, only once each turn.
#[test]
fn putrid_leech_pumps_once_each_turn() {
    let s = Scenario::new().battlefield(P0, &[PUTRID_LEECH]).build();
    let leech = bf(&s, P0, &PUTRID_LEECH);
    let i = ability_index(&s, leech, "Pay 2 life");
    let s = resolve_top(&activate(&s, P0, leech, i, vec![], Payment::default()).unwrap());
    assert_eq!((s.power(leech), s.toughness(leech)), (Some(4), Some(4)));
    assert_eq!(s.player(P0).life, 18);
    assert!(activate(&s, P0, leech, i, vec![], Payment::default()).is_err());
}

/// Cerodon Yearling: vigilance and haste.
#[test]
fn cerodon_yearling_has_vigilance_and_haste() {
    let s = Scenario::new().battlefield(P0, &[CERODON_YEARLING]).build();
    let id = bf(&s, P0, &CERODON_YEARLING);
    assert!(s.has_keyword(id, Keyword::Vigilance));
    assert!(s.has_keyword(id, Keyword::Haste));
}

/// Fight to the Death: destroys blockers and blocked creatures, not unblocked
/// attackers, and does nothing before blockers are declared.
#[test]
fn fight_to_the_death_destroys_blocking_and_blocked_creatures() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL, LLANOWAR_ELVES])
            .hand(P0, &[FIGHT_TO_THE_DEATH])
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
            .battlefield(P0, &[MOUNTAIN, PLAINS])
            .build()
    };
    let s = setup();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[giant, bears], P1);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: angel,
                attacker: giant,
            }],
        )
        .build(),
    );
    let s = tap(&s, P0, &MOUNTAIN, ManaType::Red);
    let s = tap(&s, P0, &PLAINS, ManaType::White);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FIGHT_TO_THE_DEATH,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some(), "blocked");
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(), "blocking");
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "unblocked"
    );
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_some());
    let _ = elves;

    // Before blockers: nothing.
    let s = setup();
    let s = tap(&s, P0, &MOUNTAIN, ManaType::Red);
    let s = tap(&s, P0, &PLAINS, ManaType::White);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FIGHT_TO_THE_DEATH,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Glory of Warfare: +2/+0 during your turn, +0/+2 during other turns.
#[test]
fn glory_of_warfare_changes_with_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GLORY_OF_WARFARE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(2)));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(3), Some(3)));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(4)));
}

/// Intimidation Bolt: 3 damage to a creature, then no other creature can attack
/// (the target can if it survives).
#[test]
fn intimidation_bolt_stops_other_creatures_attacking() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
            .hand(P0, &[INTIMIDATION_BOLT])
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let s = setup();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &INTIMIDATION_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angel).unwrap().damage, 3);
    let s = to_declare_attackers(&s);
    assert!(
        try_declare_attack(&s, P0, &[bears], P1).is_err(),
        "other creature"
    );
    assert!(
        try_declare_attack(&s, P0, &[angel], P1).is_ok(),
        "the target"
    );

    // Killing the target: nothing else attacks either.
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[INTIMIDATION_BOLT])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &INTIMIDATION_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[bears], P1).is_err());
}

/// Stun Sniper: 1 damage to a creature and tap it.
#[test]
fn stun_sniper_pings_and_taps() {
    let s = Scenario::new()
        .battlefield(P0, &[STUN_SNIPER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let sniper = bf(&s, P0, &STUN_SNIPER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, sniper, "1 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sniper,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(bears).unwrap().damage, 1);
    assert!(s.object(bears).unwrap().tapped);
}

/// Nulltread Gargantuan: put a creature you control on top of its owner's
/// library (itself if it's alone).
#[test]
fn nulltread_gargantuan_puts_a_creature_on_top() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[NULLTREAD_GARGANTUAN])
        .library(P0, &[FOREST; 3])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &NULLTREAD_GARGANTUAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[bears], &[]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &NULLTREAD_GARGANTUAN).is_some());
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Grizzly Bears");

    let s = Scenario::new()
        .hand(P0, &[NULLTREAD_GARGANTUAN])
        .library(P0, &[FOREST; 3])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NULLTREAD_GARGANTUAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[], &[]);
    assert!(s.find_on_battlefield(P0, &NULLTREAD_GARGANTUAN).is_none());
    assert_eq!(s.player(P0).library.len(), 4);
}

/// Sages of the Anima: a draw becomes revealing three cards, creatures to hand,
/// the rest to the bottom.
#[test]
fn sages_of_the_anima_replaces_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[SAGES_OF_THE_ANIMA])
        .hand(P0, &[BRAINBITE])
        .library(P0, &[GRIZZLY_BEARS, SHOCK, FOREST, HILL_GIANT, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &BRAINBITE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve(&s, &[bears], &[]);
    assert!(
        s.find_in_hand(P0, &GRIZZLY_BEARS).is_some(),
        "creature revealed"
    );
    assert!(
        s.find_in_hand(P0, &HILL_GIANT).is_none(),
        "not among the top three"
    );
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).library.len(), 4);
    let names: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.to_string())
        .collect();
    assert_eq!(names[0], "Hill Giant", "the fourth card is now on top");
    assert!(
        names[2..].contains(&"Shock".to_string()),
        "rest on the bottom"
    );
}

/// Vedalken Heretic: any damage to an opponent lets you draw (optionally).
#[test]
fn vedalken_heretic_draws_on_any_damage_to_an_opponent() {
    for (answer, drawn) in [(1, 1), (0, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[VEDALKEN_HERETIC])
            .library(P0, &[FOREST; 4])
            .build();
        let heretic = bf(&s, P0, &VEDALKEN_HERETIC);
        let s = to_declare_attackers(&s);
        let s = attack(&s, P0, &[heretic], P1);
        let s = advance_until(&s, |s| s.player(P1).life < 20);
        let s = resolve_top(&s);
        let s = option(&s, P0, answer);
        assert_eq!(s.player(P0).hand.len(), drawn);
    }
}

/// Winged Coatl: flash, flying, deathtouch.
#[test]
fn winged_coatl_has_flash_flying_and_deathtouch() {
    let s = Scenario::new().battlefield(P0, &[WINGED_COATL]).build();
    let id = bf(&s, P0, &WINGED_COATL);
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(s.has_keyword(id, Keyword::Deathtouch));
    let s = Scenario::new()
        .hand(P0, &[WINGED_COATL])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .active_player(P1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &WINGED_COATL, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &WINGED_COATL).is_some());
}

/// Enigma Sphinx: when it dies it goes third from the top of its owner's
/// library (not if another player owns it); cascade.
#[test]
fn enigma_sphinx_returns_third_from_the_top() {
    let s = Scenario::new()
        .battlefield(P0, &[ENIGMA_SPHINX])
        .hand(P1, &[TERMINATE])
        .library(P0, &[FOREST, SWAMP, ISLAND, PLAINS])
        .mana(P1, ManaType::Black, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let sphinx = bf(&s, P0, &ENIGMA_SPHINX);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &TERMINATE,
        vec![Target::Object(sphinx)],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[], &[]);
    assert!(s.find_in_graveyard(P0, &ENIGMA_SPHINX).is_none());
    let third = s.player(P0).library[2];
    assert_eq!(s.object(third).unwrap().card.name, "Enigma Sphinx");
    assert_eq!(s.player(P0).library.len(), 5);

    // Cascade and flying.
    let s = Scenario::new()
        .hand(P0, &[ENIGMA_SPHINX])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast(&s, P0, &ENIGMA_SPHINX, vec![], Payment::from_pool());
    let s = resolve(&s, &[], &[Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 17);
    let sphinx = bf(&s, P0, &ENIGMA_SPHINX);
    assert!(s.has_keyword(sphinx, Keyword::Flying));
}

/// Answers a pending "tap or untap" choice or "may" from a Sojourner's trigger:
/// `may` is whether to do it, `which` the option for tap (0) or untap (1).
fn sojourner_answer(s: &GameState, may: usize, which: usize) -> GameState {
    let mut s = s.clone();
    for _ in 0..12 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Optional { .. },
                ..
            }) => option(&s, player, may),
            Some(Decision::EffectChoice { player, .. }) => option(&s, player, which),
            Some(Decision::TriggerTargets { player, specs, .. }) => {
                let _ = specs;
                let t = target_hint(&s);
                choose_targets(&s, player, t)
            }
            Some(other) => panic!("unexpected {other:?}"),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

thread_local! {
    static GAINED_TARGET: std::cell::RefCell<Vec<Target>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn target_hint(_s: &GameState) -> Vec<Target> {
    GAINED_TARGET.with(|t| t.borrow().clone())
}

fn set_target(t: Vec<Target>) {
    GAINED_TARGET.with(|c| *c.borrow_mut() = t);
}

/// Esper Sojourners: when cycled and when it dies, tap or untap a permanent.
#[test]
fn esper_sojourners_taps_or_untaps_on_cycling_and_dying() {
    // Cycled: untap a tapped creature.
    let s = Scenario::new()
        .hand(P0, &[ESPER_SOJOURNERS])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &ESPER_SOJOURNERS).unwrap();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, card, "ycling");
    set_target(vec![Target::Object(bears)]);
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    let s = sojourner_answer(&s, 1, 1);
    assert!(!s.object(bears).unwrap().tapped, "untapped");
    assert_eq!(s.player(P0).hand.len(), 1, "the cycling still drew");

    // Dies: tap an untapped creature.
    let s = Scenario::new()
        .battlefield(P0, &[ESPER_SOJOURNERS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = bf(&s, P0, &ESPER_SOJOURNERS);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    set_target(vec![Target::Object(bears)]);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(me)],
        Payment::from_pool(),
    );
    let s = sojourner_answer(&s, 1, 0);
    assert!(s.object(bears).unwrap().tapped);
}

/// Grixis Sojourners: when cycled and when it dies, exile a card from a graveyard
/// (it may target itself once it has died).
#[test]
fn grixis_sojourners_exiles_a_graveyard_card() {
    let s = Scenario::new()
        .hand(P0, &[GRIXIS_SOJOURNERS])
        .graveyard(P1, &[SERRA_ANGEL])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &GRIXIS_SOJOURNERS).unwrap();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, card, "ycling");
    set_target(vec![Target::Object(angel)]);
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    let s = sojourner_answer(&s, 1, 0);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Serra Angel")
    );

    // Declined: it stays.
    let s = Scenario::new()
        .hand(P0, &[GRIXIS_SOJOURNERS])
        .graveyard(P1, &[SERRA_ANGEL])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &GRIXIS_SOJOURNERS).unwrap();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    set_target(vec![Target::Object(angel)]);
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    let s = sojourner_answer(&s, 0, 0);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());

    // Dies: it can exile itself.
    let s = Scenario::new()
        .battlefield(P0, &[GRIXIS_SOJOURNERS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = bf(&s, P0, &GRIXIS_SOJOURNERS);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(me)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let Some(Decision::TriggerTargets { .. }) = s.pending.clone() else {
        panic!("expected the trigger's target, got {:?}", s.pending);
    };
    let itself = s.find_in_graveyard(P0, &GRIXIS_SOJOURNERS).unwrap();
    set_target(vec![Target::Object(itself)]);
    let s = sojourner_answer(&s, 1, 0);
    assert!(s.find_in_graveyard(P0, &GRIXIS_SOJOURNERS).is_none());
}

/// Jund Sojourners: when cycled and when it dies, it may deal 1 damage to any
/// target.
#[test]
fn jund_sojourners_pings_on_cycling_and_dying() {
    let s = Scenario::new()
        .hand(P0, &[JUND_SOJOURNERS])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &JUND_SOJOURNERS).unwrap();
    let i = ability_index(&s, card, "ycling");
    set_target(vec![Target::Player(P1)]);
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    let s = sojourner_answer(&s, 1, 0);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[JUND_SOJOURNERS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = bf(&s, P0, &JUND_SOJOURNERS);
    set_target(vec![Target::Player(P1)]);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(me)],
        Payment::from_pool(),
    );
    let s = sojourner_answer(&s, 1, 0);
    assert_eq!(s.player(P1).life, 19);
    // Declined.
    let s = Scenario::new()
        .battlefield(P0, &[JUND_SOJOURNERS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = bf(&s, P0, &JUND_SOJOURNERS);
    set_target(vec![Target::Player(P1)]);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(me)],
        Payment::from_pool(),
    );
    let s = sojourner_answer(&s, 0, 0);
    assert_eq!(s.player(P1).life, 20);
}

/// Etherwrought Page: at your upkeep choose gain 2, surveil 1 or each opponent
/// loses 1.
#[test]
fn etherwrought_page_has_three_modes() {
    for (mode, life0, life1) in [(0, 22, 20), (2, 20, 19)] {
        let s = Scenario::new()
            .step(Step::Untap)
            .battlefield(P0, &[ETHERWROUGHT_PAGE])
            .library(P0, &[FOREST; 6])
            .library(P1, &[FOREST; 6])
            .build();
        let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
        let s = match s.pending.clone() {
            Some(Decision::TriggerMode { player, .. }) => option(&s, player, mode),
            other => panic!("expected the mode choice, got {other:?}"),
        };
        let s = resolve(&s, &[], &[]);
        assert_eq!((s.player(P0).life, s.player(P1).life), (life0, life1));
    }
    // Surveil 1: the top card may go to the graveyard.
    let s = Scenario::new()
        .step(Step::Untap)
        .battlefield(P0, &[ETHERWROUGHT_PAGE])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = match s.pending.clone() {
        Some(Decision::TriggerMode { player, .. }) => option(&s, player, 1),
        other => panic!("expected the mode choice, got {other:?}"),
    };
    let s = resolve_top(&s);
    assert!(s.pending.is_some(), "the surveil choice");
}

/// Sen Triplets: at your upkeep the opponent can't cast spells or activate
/// abilities for the turn, and you may play lands and cast spells from their hand.
#[test]
fn sen_triplets_takes_over_the_opponents_hand() {
    let s = Scenario::new()
        .step(Step::Untap)
        .battlefield(P0, &[SEN_TRIPLETS, FOREST, FOREST, MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[GRIZZLY_BEARS, FOREST, LIGHTNING_BOLT])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    // The opponent can't cast or activate.
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = act(&s, GameAction::pass(P0));
    let _ = (bolt, mountain);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.pending.is_none()
    });
    assert!(
        activate_for_mana(
            &s,
            P1,
            bf(&s, P1, &MOUNTAIN),
            0,
            Payment::default(),
            ManaType::Red
        )
        .is_err(),
        "can't activate abilities, even mana abilities"
    );
    // The controller plays a land and casts a spell from that hand.
    let forest_card = s.find_in_hand(P1, &FOREST).unwrap();
    let s = act(&s, GameAction::play_land(P0, forest_card).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let s = tap(&s, P0, &MOUNTAIN, ManaType::Red);
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

/// Sphinx of the Steel Wind: flying, first strike, vigilance, lifelink,
/// protection from red and from green.
#[test]
fn sphinx_of_the_steel_wind_has_protection_from_red_and_green() {
    let s = Scenario::new()
        .battlefield(P0, &[SPHINX_OF_THE_STEEL_WIND])
        .hand(P1, &[LIGHTNING_BOLT, GIANT_GROWTH])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Green, 1)
        .build();
    let sphinx = bf(&s, P0, &SPHINX_OF_THE_STEEL_WIND);
    for k in [
        Keyword::Flying,
        Keyword::FirstStrike,
        Keyword::Vigilance,
        Keyword::Lifelink,
    ] {
        assert!(s.has_keyword(sphinx, k));
    }
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(sphinx)],
            Payment::from_pool()
        )
        .is_err(),
        "red"
    );
    assert!(
        try_cast(
            &s,
            P1,
            &GIANT_GROWTH,
            vec![Target::Object(sphinx)],
            Payment::from_pool()
        )
        .is_err(),
        "green"
    );
}

/// Drastic Revelation: discard your hand, draw seven, discard three at random.
#[test]
fn drastic_revelation_refills_the_hand() {
    let s = Scenario::new()
        .hand(P0, &[DRASTIC_REVELATION, GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[FOREST; 10])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRASTIC_REVELATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[], &[]);
    assert_eq!(s.player(P0).hand.len(), 4);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert_eq!(
        s.player(P0).graveyard.len(),
        6,
        "spell, two discarded, three random"
    );
}

/// Thraximundar: haste; when it attacks the defender sacrifices a creature; a
/// +1/+1 counter (optional) whenever any player sacrifices a creature.
#[test]
fn thraximundar_makes_the_defender_sacrifice_and_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[THRAXIMUNDAR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let thrax = bf(&s, P0, &THRAXIMUNDAR);
    assert!(s.has_keyword(thrax, Keyword::Haste));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[thrax], P1);
    let s = resolve(&s, &[], &[]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(counters_on(&s, thrax, CounterKind::PlusOnePlusOne), 1);

    // Your own sacrifice counts too.
    let s = Scenario::new()
        .battlefield(P0, &[THRAXIMUNDAR, DAUNTLESS_ESCORT])
        .build();
    let thrax = bf(&s, P0, &THRAXIMUNDAR);
    let escort = bf(&s, P0, &DAUNTLESS_ESCORT);
    let i = ability_index(&s, escort, "indestructible");
    let s = activate(&s, P0, escort, i, vec![], Payment::default()).unwrap();
    let s = resolve(&s, &[], &[]);
    assert_eq!(counters_on(&s, thrax, CounterKind::PlusOnePlusOne), 1);
}

/// Unscythe: +3/+3 and first strike; a creature dealt damage by the equipped
/// creature this turn that dies can be exiled for a Zombie.
#[test]
fn unscythe_exiles_creatures_the_wielder_damaged() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &UNSCYTHE_KILLER_OF_KINGS, P0, &GRIZZLY_BEARS)
            .battlefield(P1, &[HILL_GIANT])
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
            .build()
    };
    let s = setup();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    let fight = |accept: usize| {
        let s = to_declare_attackers(&setup());
        let s = attack(&s, P0, &[bears], P1);
        let s = to_declare_blockers(&s);
        let s = act(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: giant,
                    attacker: bears,
                }],
            )
            .build(),
        );
        let s = advance_until(&s, |s| s.find_in_graveyard(P1, &HILL_GIANT).is_some());
        let s = resolve_top(&s);
        option(&s, P0, accept)
    };
    let s = fight(1);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_none(), "exiled");
    let zombies = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Zombie Token")
        .count();
    assert_eq!(zombies, 1);
    let s = fight(0);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let zombies = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Zombie Token")
        .count();
    assert_eq!(zombies, 0);
}

/// Unscythe: a creature that died without being dealt damage by the equipped
/// creature doesn't trigger it.
#[test]
fn unscythe_ignores_other_deaths() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &UNSCYTHE_KILLER_OF_KINGS, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[TERMINATE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TERMINATE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Dragon Appeasement: skip your draw step; draw (optionally) when you sacrifice
/// a creature.
#[test]
fn dragon_appeasement_skips_draws_and_draws_for_sacrifices() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGON_APPEASEMENT])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number >= 3 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.player(P0).hand.len(), 0, "no draw step");
    assert_eq!(s.player(P1).hand.len(), 1);

    for (answer, drawn) in [(1, 1), (0, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[DRAGON_APPEASEMENT, DAUNTLESS_ESCORT])
            .library(P0, &[FOREST; 4])
            .build();
        let escort = bf(&s, P0, &DAUNTLESS_ESCORT);
        let i = ability_index(&s, escort, "indestructible");
        let s = activate(&s, P0, escort, i, vec![], Payment::default()).unwrap();
        let s = resolve_top(&s);
        let s = option(&s, P0, answer);
        assert_eq!(s.player(P0).hand.len(), drawn);
    }
}

// ----- Jund, Naya, Bant, Esper, Grixis and the hybrid cards -----

/// Karrthus: flying, haste; gain control of all Dragons and untap them; other
/// Dragons you control have haste.
#[test]
fn karrthus_steals_and_untaps_every_dragon() {
    let s = Scenario::new()
        .hand(P0, &[KARRTHUS_TYRANT_OF_JUND])
        .battlefield_tapped(P1, &[ARTIFICERS_DRAGON])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let dragon = bf(&s, P1, &ARTIFICERS_DRAGON);
    let s = resolve_top(&cast(
        &s,
        P0,
        &KARRTHUS_TYRANT_OF_JUND,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[], &[]);
    let karrthus = bf(&s, P0, &KARRTHUS_TYRANT_OF_JUND);
    assert!(s.has_keyword(karrthus, Keyword::Flying));
    assert!(s.has_keyword(karrthus, Keyword::Haste));
    assert_eq!(s.object(dragon).unwrap().controller, P0);
    assert!(!s.object(dragon).unwrap().tapped, "untapped");
    assert!(
        s.has_keyword(dragon, Keyword::Haste),
        "other Dragons have haste"
    );
    // The control change is permanent.
    let s = advance_until(&s, |s| s.turn.number >= 3);
    assert_eq!(s.object(dragon).unwrap().controller, P0);
}

/// Lavalanche: X damage to the player and each creature they control (not
/// your own), or to a planeswalker and its controller's creatures.
#[test]
fn lavalanche_hits_a_player_and_their_creatures() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[LAVALANCHE])
            .battlefield(P0, &[LLANOWAR_ELVES])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, RAL_ZAREK])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let lava = |s: &GameState, target: Target| {
        let id = s.find_in_hand(P0, &LAVALANCHE).unwrap();
        resolve_top(
            &apply(
                s,
                GameAction::cast(P0, id)
                    .targets(vec![target])
                    .payment(Payment::from_pool())
                    .x(2)
                    .build(),
                &ApplyFlags::NONE,
            )
            .unwrap(),
        )
    };
    let s = setup();
    let giant = bf(&s, P1, &HILL_GIANT);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let s = lava(&s, Target::Player(P1));
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.object(giant).unwrap().damage, 2);
    assert_eq!(
        s.object(elves).unwrap().damage,
        0,
        "your creatures are safe"
    );

    let s = setup();
    let ral = bf(&s, P1, &RAL_ZAREK);
    let s = lava(&s, Target::Object(ral));
    assert_eq!(
        s.player(P1).life,
        20,
        "the planeswalker, not its controller"
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(counters_on(&s, ral, CounterKind::Loyalty), 2);
}

/// Madrush Cyclops: creatures you control, itself included, have haste.
#[test]
fn madrush_cyclops_gives_haste_to_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[MADRUSH_CYCLOPS, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &MADRUSH_CYCLOPS), Keyword::Haste));
    assert!(s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Haste));
    assert!(!s.has_keyword(bf(&s, P1, &HILL_GIANT), Keyword::Haste));
}

/// Gloryscale Viashino: +3/+3 for each multicolored spell you cast.
#[test]
fn gloryscale_viashino_grows_for_multicolored_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[GLORYSCALE_VIASHINO])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[TERMINATE, SHOCK])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let viashino = bf(&s, P0, &GLORYSCALE_VIASHINO);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.power(viashino), Some(3), "mono-colored");
    let s = cast(
        &s,
        P0,
        &TERMINATE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(
        (s.power(viashino), s.toughness(viashino)),
        (Some(6), Some(6))
    );
}

/// Mayael's Aria: three sequential steps at your upkeep.
#[test]
fn mayaels_aria_grows_heals_and_wins() {
    let run = |counters: u32| {
        let s = Scenario::new()
            .step(Step::Untap)
            .battlefield(P0, &[MAYAELS_ARIA, GORGER_WURM, GRIZZLY_BEARS])
            .counters(P0, &GORGER_WURM, CounterKind::PlusOnePlusOne, counters)
            .library(P0, &[FOREST; 6])
            .library(P1, &[FOREST; 6])
            .build();
        let wurm = bf(&s, P0, &GORGER_WURM);
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = advance_until(&s, |s| {
            !s.stack.is_empty() || s.status != GameStatus::InProgress
        });
        let s = resolve(&s, &[], &[]);
        (s, wurm, bears)
    };
    // Power 5: counters on every creature, no life.
    let (s, wurm, bears) = run(0);
    assert_eq!(counters_on(&s, wurm, CounterKind::PlusOnePlusOne), 1);
    assert_eq!(counters_on(&s, bears, CounterKind::PlusOnePlusOne), 1);
    assert_eq!(s.player(P0).life, 20);
    // Power 9: the counter makes it 10, so you gain 10 life.
    let (s, _, _) = run(4);
    assert_eq!(s.player(P0).life, 30);
    // Power 19 becomes 20: you win.
    let (s, _, _) = run(14);
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
    // No big creature: nothing.
    let s = Scenario::new()
        .step(Step::Untap)
        .battlefield(P0, &[MAYAELS_ARIA, GRIZZLY_BEARS])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert_eq!(counters_on(&s, bears, CounterKind::PlusOnePlusOne), 0);
}

/// Naya Sojourners: when cycled and when it dies, a +1/+1 counter on target
/// creature.
#[test]
fn naya_sojourners_put_counters_on_cycling_and_dying() {
    let s = Scenario::new()
        .hand(P0, &[NAYA_SOJOURNERS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &NAYA_SOJOURNERS).unwrap();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, card, "ycling");
    set_target(vec![Target::Object(bears)]);
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    let s = sojourner_answer(&s, 1, 0);
    assert_eq!(counters_on(&s, bears, CounterKind::PlusOnePlusOne), 1);
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[NAYA_SOJOURNERS, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = bf(&s, P0, &NAYA_SOJOURNERS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    set_target(vec![Target::Object(bears)]);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(me)],
        Payment::from_pool(),
    );
    let s = sojourner_answer(&s, 1, 0);
    assert_eq!(counters_on(&s, bears, CounterKind::PlusOnePlusOne), 1);
}

/// Bant Sojourners: when cycled and when it dies, a 1/1 white Soldier token.
#[test]
fn bant_sojourners_make_soldiers() {
    let soldiers = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Soldier Token")
            .count()
    };
    let s = Scenario::new()
        .hand(P0, &[BANT_SOJOURNERS])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &BANT_SOJOURNERS).unwrap();
    let i = ability_index(&s, card, "ycling");
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    let s = sojourner_answer(&s, 1, 0);
    assert_eq!(soldiers(&s), 1);
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[BANT_SOJOURNERS])
        .hand(P0, &[TERMINATE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let me = bf(&s, P0, &BANT_SOJOURNERS);
    let s = cast(
        &s,
        P0,
        &TERMINATE,
        vec![Target::Object(me)],
        Payment::from_pool(),
    );
    let s = sojourner_answer(&s, 1, 0);
    assert_eq!(soldiers(&s), 1);
    let s = Scenario::new()
        .battlefield(P0, &[BANT_SOJOURNERS])
        .hand(P0, &[TERMINATE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let me = bf(&s, P0, &BANT_SOJOURNERS);
    let s = cast(
        &s,
        P0,
        &TERMINATE,
        vec![Target::Object(me)],
        Payment::from_pool(),
    );
    let s = sojourner_answer(&s, 0, 0);
    assert_eq!(soldiers(&s), 0, "declined");
}

/// Retaliator Griffin: when a source an opponent controls deals damage to you,
/// you may put that many +1/+1 counters on it.
#[test]
fn retaliator_griffin_grows_when_you_are_dealt_damage() {
    for (answer, counters) in [(1, 2), (0, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[RETALIATOR_GRIFFIN])
            .hand(P1, &[SHOCK])
            .active_player(P1)
            .mana(P1, ManaType::Red, 1)
            .build();
        let griffin = bf(&s, P0, &RETALIATOR_GRIFFIN);
        let s = resolve_top(&cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        let s = option(&s, P0, answer);
        assert_eq!(
            counters_on(&s, griffin, CounterKind::PlusOnePlusOne),
            counters
        );
    }
    // Your own damage doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[RETALIATOR_GRIFFIN])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let griffin = bf(&s, P0, &RETALIATOR_GRIFFIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert_eq!(counters_on(&s, griffin, CounterKind::PlusOnePlusOne), 0);
}

/// Uril: hexproof, and +2/+2 for each Aura attached to it.
#[test]
fn uril_has_hexproof_and_grows_with_auras() {
    let s = Scenario::new()
        .battlefield(P0, &[URIL_THE_MISTSTALKER])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let uril = bf(&s, P0, &URIL_THE_MISTSTALKER);
    assert!(s.has_keyword(uril, Keyword::Hexproof));
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(uril)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = Scenario::new()
        .battlefield(P0, &[URIL_THE_MISTSTALKER])
        .attached(P1, &SANGRITE_BACKLASH, P0, &URIL_THE_MISTSTALKER)
        .build();
    let uril = bf(&s, P0, &URIL_THE_MISTSTALKER);
    assert_eq!((s.power(uril), s.toughness(uril)), (Some(10), Some(4)));
}

/// Finest Hour: when a creature attacks alone in the first combat, untap it and
/// get an extra combat phase right after (not after the extra one).
#[test]
fn finest_hour_adds_a_combat_phase() {
    let s = Scenario::new()
        .battlefield(P0, &[FINEST_HOUR, GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve(&s, &[], &[]);
    assert!(!s.object(bears).unwrap().tapped, "untapped by the trigger");
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let s = advance_until(&s, |s| s.turn.step != Step::EndOfCombat);
    assert_eq!(
        s.turn.step,
        Step::BeginningOfCombat,
        "a second combat right away"
    );
    // The second combat: attack again alone; no third phase follows.
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve(&s, &[], &[]);
    assert!(s.object(bears).unwrap().tapped, "not untapped this time");
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let s = advance_until(&s, |s| s.turn.step != Step::EndOfCombat);
    assert_eq!(s.turn.step, Step::PostcombatMain);
}

/// Flurry of Wings: X 1/1 flying Bird Soldiers for the attacking creatures as it
/// resolves, whoever controls them; none before attackers.
#[test]
fn flurry_of_wings_counts_attackers() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST, PLAINS, ISLAND])
            .hand(P0, &[FLURRY_OF_WINGS])
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
            .build()
    };
    let birds = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Bird Soldier Token")
            .count()
    };
    let flurry = |s: &GameState| {
        let s = tap(s, P0, &FOREST, ManaType::Green);
        let s = tap(&s, P0, &PLAINS, ManaType::White);
        let s = tap(&s, P0, &ISLAND, ManaType::Blue);
        resolve_top(&cast(
            &s,
            P0,
            &FLURRY_OF_WINGS,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = setup();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears, giant], P1);
    let s = flurry(&s);
    assert_eq!(birds(&s), 2);
    let bird = s
        .permanents()
        .find(|o| o.card.name == "Bird Soldier Token")
        .map(|o| o.id)
        .unwrap();
    assert!(s.has_keyword(bird, Keyword::Flying));
    assert_eq!((s.power(bird), s.toughness(bird)), (Some(1), Some(1)));
    let s = flurry(&setup());
    assert_eq!(birds(&s), 0, "no attackers");
}

/// Jenara, Asura of War: flying; {1}{W}: a +1/+1 counter on her.
#[test]
fn jenara_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[JENARA_ASURA_OF_WAR])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let jenara = bf(&s, P0, &JENARA_ASURA_OF_WAR);
    assert!(s.has_keyword(jenara, Keyword::Flying));
    let i = ability_index(&s, jenara, "+1/+1 counter");
    let s = resolve_top(&activate(&s, P0, jenara, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(jenara), s.toughness(jenara)), (Some(4), Some(4)));
}

/// Wargate: a permanent card with mana value X or less goes onto the battlefield.
#[test]
fn wargate_finds_a_permanent_with_mana_value_x_or_less() {
    let s = Scenario::new()
        .hand(P0, &[WARGATE])
        .library(P0, &[SHOCK, SERRA_ANGEL, GRIZZLY_BEARS, SOL_RING, FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    let id = s.find_in_hand(P0, &WARGATE).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, id)
            .payment(Payment::from_pool())
            .x(2)
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    assert!(candidates.contains(&bears));
    assert!(!candidates.contains(&angel), "mana value 5");
    assert!(!candidates.contains(&shock), "not a permanent card");
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Maelstrom Nexus: only the first spell you cast each turn has cascade.
#[test]
fn maelstrom_nexus_gives_cascade_to_the_first_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[MAELSTROM_NEXUS])
        .hand(P0, &[HILL_GIANT, SHOCK])
        .library(P0, &[LIGHTNING_BOLT, FOREST, FOREST])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    let s = resolve(&s, &[], &[Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 17, "cascaded into Lightning Bolt");
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no cascade for the second spell");

    // A spell cast before the Nexus arrived means no cascade that turn.
    let s = Scenario::new()
        .hand(P0, &[SHOCK, MAELSTROM_NEXUS, HILL_GIANT])
        .library(P0, &[LIGHTNING_BOLT, FOREST, FOREST])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAELSTROM_NEXUS,
        vec![],
        Payment::from_pool(),
    ));
    let s = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no cascade");
}

/// The Blades: as long as you control another multicolored permanent, +1/+1 and
/// a keyword; an opponent's multicolored permanent doesn't count.
#[test]
fn the_blades_need_another_multicolored_permanent() {
    for (card, keyword) in [
        (ESPER_STORMBLADE, Keyword::Flying),
        (GRIXIS_GRIMBLADE, Keyword::Deathtouch),
        (JUND_HACKBLADE, Keyword::Haste),
        (NAYA_HUSHBLADE, Keyword::Shroud),
        (BANT_SUREBLADE, Keyword::FirstStrike),
    ] {
        let alone = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .battlefield(P1, &[TALON_TROOPER])
            .build();
        let id = bf(&alone, P0, &card);
        assert_eq!((alone.power(id), alone.toughness(id)), (Some(2), Some(1)));
        assert!(!alone.has_keyword(id, keyword));
        let with = Scenario::new()
            .battlefield(P0, &[card.clone(), TALON_TROOPER])
            .build();
        let id = bf(&with, P0, &card);
        assert_eq!((with.power(id), with.toughness(id)), (Some(3), Some(2)));
        assert!(with.has_keyword(id, keyword));
    }
}

/// Thopter Foundry: {1}, sacrifice a nontoken artifact: a Thopter and 1 life
/// (it may sacrifice itself; tokens can't be sacrificed to it).
#[test]
fn thopter_foundry_turns_artifacts_into_thopters() {
    let s = Scenario::new()
        .battlefield(P0, &[THOPTER_FOUNDRY, SOL_RING])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let foundry = bf(&s, P0, &THOPTER_FOUNDRY);
    let ring = bf(&s, P0, &SOL_RING);
    let i = ability_index(&s, foundry, "Thopter");
    let pay = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, foundry, i, vec![], pay(ring)).unwrap());
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert_eq!(s.player(P0).life, 21);
    let thopter = s
        .permanents()
        .find(|o| o.card.name == "Thopter Token" && o.controller == P0)
        .map(|o| o.id)
        .unwrap();
    assert!(s.has_keyword(thopter, Keyword::Flying));
    assert!(
        activate(&s, P0, foundry, i, vec![], pay(thopter)).is_err(),
        "a token"
    );
    // Itself.
    let s = resolve_top(&activate(&s, P0, foundry, i, vec![], pay(foundry)).unwrap());
    assert!(s.find_in_graveyard(P0, &THOPTER_FOUNDRY).is_some());
    assert_eq!(s.player(P0).life, 22);
}

/// Sewn-Eye Drake, Marisi's Twinclaws, Messenger Falcons and Sangrite Backlash.
#[test]
fn the_simple_hybrid_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[SEWN_EYE_DRAKE, MARISIS_TWINCLAWS, MESSENGER_FALCONS])
        .build();
    let drake = bf(&s, P0, &SEWN_EYE_DRAKE);
    assert!(s.has_keyword(drake, Keyword::Flying));
    assert!(s.has_keyword(drake, Keyword::Haste));
    let claws = bf(&s, P0, &MARISIS_TWINCLAWS);
    assert!(s.has_keyword(claws, Keyword::DoubleStrike));
    assert_eq!((s.power(claws), s.toughness(claws)), (Some(2), Some(4)));
    assert!(s.has_keyword(bf(&s, P0, &MESSENGER_FALCONS), Keyword::Flying));

    // Messenger Falcons draws on entering.
    let s = Scenario::new()
        .hand(P0, &[MESSENGER_FALCONS])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MESSENGER_FALCONS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[], &[]);
    assert_eq!(s.player(P0).hand.len(), 1);

    // Sangrite Backlash: +3/-3.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .attached(P0, &SANGRITE_BACKLASH, P0, &SERRA_ANGEL)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(7), Some(1)));
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SANGRITE_BACKLASH, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(s.toughness(bears), Some(-1));
}

/// Slave of Bolas: gain control, untap, haste, sacrifice at the next end step.
#[test]
fn slave_of_bolas_steals_and_sacrifices() {
    let s = Scenario::new()
        .hand(P0, &[SLAVE_OF_BOLAS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SLAVE_OF_BOLAS,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(giant).unwrap().controller, P0);
    assert!(!s.object(giant).unwrap().tapped);
    assert!(s.has_keyword(giant, Keyword::Haste));
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(
        s.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        "its owner's"
    );
}

/// Giant Ambush Beetle: you may have target creature block it this turn if able.
#[test]
fn giant_ambush_beetle_forces_a_block() {
    for (accept, forced) in [(1, true), (0, false)] {
        let s = Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[GIANT_AMBUSH_BEETLE])
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = resolve_top(&cast(
            &s,
            P0,
            &GIANT_AMBUSH_BEETLE,
            vec![],
            Payment::from_pool(),
        ));
        let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
        let s = resolve_top(&s);
        let s = option(&s, P0, accept);
        let beetle = bf(&s, P0, &GIANT_AMBUSH_BEETLE);
        let s = to_declare_attackers(&s);
        let s = attack(&s, P0, &[beetle], P1);
        let s = to_declare_blockers(&s);
        let none = apply(
            &s,
            GameAction::declare_blockers(P1, vec![]).build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(none.is_err(), forced);
    }
}

/// Trace of Abundance: shroud for the enchanted land and an additional mana of
/// any color whenever it's tapped for mana.
#[test]
fn trace_of_abundance_gives_shroud_and_extra_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .attached(P0, &TRACE_OF_ABUNDANCE, P0, &FOREST)
        .build();
    let forest = bf(&s, P0, &FOREST);
    assert!(s.has_keyword(forest, Keyword::Shroud));
    let s = activate_for_mana(&s, P0, forest, 0, Payment::default(), ManaType::Green).unwrap();
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

/// Crystallization: the enchanted creature can't attack or block; targeting it
/// exiles it.
#[test]
fn crystallization_stops_combat_and_exiles_when_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &CRYSTALLIZATION, P0, &GRIZZLY_BEARS)
        .hand(P1, &[SHOCK])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let attack_s = to_declare_attackers(&s);
    assert!(try_declare_attack(&attack_s, P0, &[bears], P1).is_err());
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none(), "exiled");
    assert!(s.find_in_graveyard(P0, &CRYSTALLIZATION).is_some());
}

// ----- Rulings ------------------------------------------------------

/// Arsenal Thresher (ruling; rule 614.12): an artifact entering from your
/// hand at the same time is still in your hand as the Thresher's "as this
/// enters" choice is made, so it may be revealed.
#[test]
fn arsenal_thresher_may_reveal_an_artifact_entering_from_hand_with_it() {
    let drop_all = CardDefinition::sorcery(OracleId::new("test-drop-all"), "Drop All", "{0}")
        .spell(
            vec![],
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::card_in_hand()
                    .you_own()
                    .with_type(CardType::Artifact),
            )),
        );
    let s = Scenario::new()
        .hand(P0, &[ARSENAL_THRESHER, ORNITHOPTER])
        .card_in_hand(P0, drop_all)
        .build();
    let card = s.find_in_hand_named(P0, "Drop All").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let Some(Decision::EnterChooseObject { candidates, .. }) = s.pending.clone() else {
        panic!("expected the Thresher's choice, got {:?}", s.pending);
    };
    let thopter = bf(&s, P0, &ORNITHOPTER);
    assert_eq!(candidates, vec![thopter]);
    let s = choose(&s, P0, vec![thopter]);
    let me = bf(&s, P0, &ARSENAL_THRESHER);
    assert_eq!(s.power(me), Some(3));
}

/// Unscythe, Killer of Kings (603.10a): the equipped creature and a creature
/// it dealt damage to die at the same time (they fight); looking back,
/// Unscythe was attached to the creature that dealt the damage, so it
/// triggers.
#[test]
fn unscythe_triggers_when_the_wielder_dies_with_its_victim() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &UNSCYTHE_KILLER_OF_KINGS, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[CRAW_WURM])
        .hand(P0, &[PREY_UPON])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let wurm = bf(&s, P1, &CRAW_WURM);
    let s = cast(
        &s,
        P0,
        &PREY_UPON,
        vec![Target::Object(bears), Target::Object(wurm)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &CRAW_WURM).is_some());
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P1, &CRAW_WURM).is_none(), "exiled");
    let zombies = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Zombie Token")
        .count();
    assert_eq!(zombies, 1);
}

/// Retaliator Griffin (ruling): damage from a card in another zone (a
/// cycled Jund Sojourners in its owner's graveyard) is from a source its
/// owner controls: an opponent's.
#[test]
fn retaliator_griffin_counts_an_opponents_cycled_sojourners() {
    let s = Scenario::new()
        .battlefield(P0, &[RETALIATOR_GRIFFIN])
        .hand(P1, &[JUND_SOJOURNERS])
        .library(P1, &[FOREST; 4])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let griffin = bf(&s, P0, &RETALIATOR_GRIFFIN);
    let card = s.find_in_hand(P1, &JUND_SOJOURNERS).unwrap();
    let i = ability_index(&s, card, "ycling");
    set_target(vec![Target::Player(P0)]);
    let s = activate(&s, P1, card, i, vec![], Payment::from_pool()).unwrap();
    let s = sojourner_answer(&s, 1, 0);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(counters_on(&s, griffin, CounterKind::PlusOnePlusOne), 1);
}

/// Mage Slayer (608.2h): the equipped creature leaves the battlefield before
/// the trigger resolves; as it last existed, it deals damage equal to its
/// power to the player it was attacking.
#[test]
fn mage_slayer_damage_when_the_attacker_is_gone() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, ISLAND])
        .attached(P0, &MAGE_SLAYER, P0, &HILL_GIANT)
        .hand(P0, &[UNSUMMON])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[giant], P1);
    let s = tap(&s, P0, &ISLAND, ManaType::Blue);
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17, "3, as it last existed");
}
