//! Behaviour tests for the blue Dominaria United (DMU) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Casts the read-ahead Saga `saga` from P0's hand (paying from the pool),
/// lets it resolve and chooses `chapter` as it enters (rule 702.155b).
fn blue_read_ahead(s: &GameState, saga: &OracleId, chapter: usize) -> GameState {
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

/// Founding the Third Path I: "You may cast an instant or sorcery spell
/// with mana value 1 or 2 from your hand without paying its mana cost."
#[test]
fn founding_the_third_path_chapter_one_casts_a_cheap_spell_free() {
    let s = Scenario::new()
        .hand(P0, &[FOUNDING_THE_THIRD_PATH, LIGHTNING_BOLT, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&blue_read_ahead(&s, &FOUNDING_THE_THIRD_PATH, 1));
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf {
                cards, free: true, ..
            },
            ..
        }) => cards.clone(),
        other => panic!("expected CastAnyOf, got {other:?}"),
    };
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert_eq!(cards, vec![bolt], "only the instant with mana value 1");
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// Founding the Third Path II: "Target player mills four cards."
#[test]
fn founding_the_third_path_chapter_two_mills_four() {
    let s = Scenario::new()
        .hand(P0, &[FOUNDING_THE_THIRD_PATH])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P1, 6)
        .build();
    let s = blue_read_ahead(&s, &FOUNDING_THE_THIRD_PATH, 2);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).graveyard.len(), 4);
    assert_eq!(s.player(P1).library.len(), 2);
}

/// Founding the Third Path III: "Exile target instant or sorcery card from
/// your graveyard. Copy it. You may cast the copy." The copy's costs are
/// paid (ruling).
#[test]
fn founding_the_third_path_chapter_three_casts_a_copy_of_a_graveyard_spell() {
    let s = Scenario::new()
        .hand(P0, &[FOUNDING_THE_THIRD_PATH])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = blue_read_ahead(&s, &FOUNDING_THE_THIRD_PATH, 3);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bolt)]));
    let copy = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { copy, free: false },
            ..
        }) => *copy,
        other => panic!("expected CastCopy, got {other:?}"),
    };
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none(), "exiled");
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let s = cast_from(&s, P0, copy, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(
        s.player(P0).mana_pool.total(),
        0,
        "the red mana paid for the copy"
    );
}

/// The Phasing of Zhalfir: "I, II — Another target nonland permanent phases
/// out. It can't phase in for as long as you control this Saga. III —
/// Destroy all creatures. For each creature destroyed this way, its
/// controller creates a 2/2 black Phyrexian creature token." The permanent
/// stays out through its controller's untap step while the Saga is there,
/// misses chapter III, and phases in once the Saga is gone (ruling).
#[test]
fn the_phasing_of_zhalfir_phases_out_then_wipes_creatures() {
    let s = Scenario::new()
        .hand(P0, &[THE_PHASING_OF_ZHALFIR])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let turn = s.turn.number;
    let s = blue_read_ahead(&s, &THE_PHASING_OF_ZHALFIR, 2);
    let saga = s.find_on_battlefield(P0, &THE_PHASING_OF_ZHALFIR).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(saga)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another permanent"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    let phased_out = |s: &GameState| s.object(cub).is_some_and(|o| o.zone == Zone::PhasedOut);
    assert!(phased_out(&s));
    // P1's untap step: it stays out.
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 1 && s.turn.step == Step::Upkeep
    });
    assert!(phased_out(&s));
    // P0's next precombat main phase: chapter III.
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 2 && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let phyrexians = |p: PlayerId| {
        s.permanents()
            .filter(|o| o.controller == p && o.card.name == "Phyrexian Token")
            .count()
    };
    assert_eq!(phyrexians(P0), 1, "for Grizzly Bears");
    assert_eq!(
        phyrexians(P1),
        1,
        "for Savannah Lions, not the phased-out Cub"
    );
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(
        s.find_on_battlefield(P0, &THE_PHASING_OF_ZHALFIR).is_none(),
        "sacrificed after III"
    );
    assert!(phased_out(&s));
    // P1's next untap step: the Saga is gone, so it phases in.
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 3 && s.turn.step == Step::Upkeep
    });
    assert!(!phased_out(&s));
}

/// The Phasing of Zhalfir III: a creature destroyed but exiled instead (Rest
/// in Peace) was still destroyed this way (rules 701.8a, 614.6), so its
/// controller gets a Phyrexian.
#[test]
fn the_phasing_of_zhalfir_counts_creatures_destroyed_into_exile() {
    let s = Scenario::new()
        .hand(P0, &[THE_PHASING_OF_ZHALFIR])
        .battlefield(P0, &[GRIZZLY_BEARS, REST_IN_PEACE])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&blue_read_ahead(&s, &THE_PHASING_OF_ZHALFIR, 3));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).is_some_and(|o| o.card.name == "Hill Giant"))
    );
    let phyrexians = |p: PlayerId| {
        s.permanents()
            .filter(|o| o.controller == p && o.card.name == "Phyrexian Token")
            .count()
    };
    assert_eq!(phyrexians(P0), 1, "for Grizzly Bears");
    assert_eq!(phyrexians(P1), 1, "for Hill Giant");
}

/// Defiler of Dreams: "As an additional cost to cast blue permanent spells,
/// you may pay 2 life. Those spells cost {U} less to cast if you paid life
/// this way. ... Whenever you cast a blue permanent spell, draw a card."
#[test]
fn defiler_of_dreams_pays_life_for_blue_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[DEFILER_OF_DREAMS])
        .hand(P0, &[VOLSHE_TIDETURNER])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let defiler = s.find_on_battlefield(P0, &DEFILER_OF_DREAMS).unwrap();
    let hand = s.player(P0).hand.len();
    assert!(try_cast(&s, P0, &VOLSHE_TIDETURNER, vec![], Payment::from_pool()).is_err());
    let s = cast(
        &s,
        P0,
        &VOLSHE_TIDETURNER,
        vec![],
        Payment {
            additional: vec![AdditionalCost::LifeForReduction(defiler)],
            ..Payment::from_pool()
        },
    );
    assert_eq!(s.player(P0).life, 18);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand, "cast one, drew one");
}

/// Academy Loremaster: "At the beginning of each player's draw step, that
/// player may draw an additional card. If they do, spells they cast this
/// turn cost {2} more to cast."
#[test]
fn academy_loremaster_offers_a_card_for_a_tax() {
    let at_draw = |yes: usize| {
        let s = Scenario::new()
            .turn(2)
            .step(Step::Upkeep)
            .battlefield(P1, &[ACADEMY_LOREMASTER])
            .hand(P0, &[OPT])
            .battlefield(P0, &[ISLAND])
            .unknown_library(P0, 5)
            .build();
        let s = advance_until(&s, |s| !s.stack.is_empty());
        let s = resolve_top(&s);
        // The drawing player decides.
        assert!(matches!(
            s.pending,
            Some(Decision::EffectChoice { player: P0, .. })
        ));
        option(&s, P0, yes)
    };
    let s = at_draw(1);
    assert_eq!(
        s.player(P0).hand.len(),
        3,
        "Opt, the draw and the extra card"
    );
    let island = |s: &GameState| Payment::tap(&[s.find_on_battlefield(P0, &ISLAND).unwrap()]);
    assert!(
        try_cast(&s, P0, &OPT, vec![], island(&s)).is_err(),
        "{{U}} and {{2}} more"
    );
    let s = at_draw(0);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(try_cast(&s, P0, &OPT, vec![], island(&s)).is_ok());
}

/// Vodalian Mindsinger: "Kicker {1}{R} and/or {1}{G}. This creature enters
/// with two +1/+1 counters on it for each time it was kicked. When this
/// creature enters, gain control of target creature with power less than
/// this creature's power for as long as you control this creature."
#[test]
fn vodalian_mindsinger_grows_per_kick_and_steals() {
    let s = Scenario::new()
        .hand(P0, &[VODALIAN_MINDSINGER])
        .battlefield(P1, &[HILL_GIANT, CRAW_WURM])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast(
        &s,
        P0,
        &VODALIAN_MINDSINGER,
        vec![],
        Payment {
            additional: vec![AdditionalCost::KickerAt(0), AdditionalCost::KickerAt(1)],
            ..Payment::from_pool()
        },
    );
    let s = resolve_top(&s);
    let singer = s.find_on_battlefield(P0, &VODALIAN_MINDSINGER).unwrap();
    assert_eq!(
        s.power(singer),
        Some(6),
        "two +1/+1 counters for each of two kicks"
    );
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(wurm)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "the 6/4 Wurm's power isn't less than 6"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(s.object(giant).unwrap().controller, P0);
}

/// Volshe Tideturner: "{T}: Add {U}. Spend this mana only to cast an
/// instant or sorcery spell or a kicked spell."
#[test]
fn volshe_tideturner_mana_for_instants_and_kicked_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[VOLSHE_TIDETURNER])
        .hand(P0, &[OPT, VODALIAN_MINDSINGER])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let volshe = s.find_on_battlefield(P0, &VOLSHE_TIDETURNER).unwrap();
    let opt = s.find_in_hand(P0, &OPT).unwrap();
    // Opt paid by the Tideturner alone.
    let only_volshe = Payment {
        pool: Some(vec![4]),
        ..Payment::tap(&[volshe])
    };
    assert!(cast_from(&s, P0, opt, vec![], only_volshe).is_ok());
    let singer = s.find_in_hand(P0, &VODALIAN_MINDSINGER).unwrap();
    assert!(
        cast_from(&s, P0, singer, vec![], Payment::tap(&[volshe])).is_err(),
        "an unkicked creature spell can't use it"
    );
    let kicked = Payment {
        additional: vec![AdditionalCost::KickerAt(0)],
        ..Payment::tap(&[volshe])
    };
    assert!(cast_from(&s, P0, singer, vec![], kicked).is_ok());
}

fn kicked_from_pool() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    }
}

fn on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn stun_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named("stun".into()))
}

/// Soaring Drake: "Flying"
#[test]
fn soaring_drake_is_a_2_3_flyer() {
    let s = Scenario::new()
        .hand(P0, &[SOARING_DRAKE])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &SOARING_DRAKE, vec![], Payment::from_pool()));
    let drake = on_bf(&s, P0, &SOARING_DRAKE);
    assert_eq!((s.power(drake), s.toughness(drake)), (Some(2), Some(3)));
    assert!(s.has_keyword(drake, Keyword::Flying));
}

/// Tidepool Turtle: "{2}{U}: Scry 1."
#[test]
fn tidepool_turtle_scries_one() {
    let s = Scenario::new()
        .battlefield(P0, &[TIDEPOOL_TURTLE])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let turtle = on_bf(&s, P0, &TIDEPOOL_TURTLE);
    let index = ability_index(&s, turtle, "Scry 1");
    let s = resolve_top(&activate(&s, P0, turtle, index, vec![], Payment::from_pool()).unwrap());
    let top = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).library.last(), Some(&top), "bottomed");
}

/// Impulse: "Look at the top four cards of your library. Put one of them
/// into your hand and the rest on the bottom of your library in any order."
#[test]
fn impulse_puts_one_of_the_top_four_into_hand() {
    let s = Scenario::new()
        .hand(P0, &[IMPULSE])
        .library(P0, &[BEAR_CUB, FOREST, ISLAND, OPT, SWAMP])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &IMPULSE, vec![], Payment::from_pool()));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(candidates.len(), 4, "only the top four");
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    assert!(!candidates.contains(&swamp));
    let opt = find_in_library(&s, P0, &OPT).unwrap();
    let s = choose(&s, P0, vec![opt]);
    assert!(s.find_in_hand(P0, &OPT).is_some());
    // The other three are ordered by the player, the first ending on top.
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island, bear, forest]);
    assert_eq!(s.player(P0).library, vec![swamp, island, bear, forest]);
}

/// Cosmic Epiphany: "Draw cards equal to the number of instant and sorcery
/// cards in your graveyard."
#[test]
fn cosmic_epiphany_draws_for_instants_and_sorceries_in_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[COSMIC_EPIPHANY])
        .graveyard(P0, &[OPT, LIGHTNING_BOLT, BEAR_CUB])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COSMIC_EPIPHANY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.player(P0).hand.len(),
        2,
        "two instants, the creature doesn't count"
    );
}

/// Impede Momentum: "Tap target creature and put three stun counters on it.
/// Scry 1."
#[test]
fn impede_momentum_taps_and_stuns_then_scries() {
    let s = Scenario::new()
        .hand(P0, &[IMPEDE_MOMENTUM])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let cub = on_bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &IMPEDE_MOMENTUM,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.object(cub).unwrap().tapped);
    assert_eq!(stun_counters(&s, cub), 3);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

/// Frostfist Strider: "When this creature enters, tap target creature an
/// opponent controls and put a stun counter on it."
#[test]
fn frostfist_strider_taps_and_stuns_an_opponents_creature() {
    let s = Scenario::new()
        .hand(P0, &[FROSTFIST_STRIDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let cub = on_bf(&s, P1, &BEAR_CUB);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FROSTFIST_STRIDER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only an opponent's creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.object(cub).unwrap().tapped);
    assert_eq!(stun_counters(&s, cub), 1);
    assert_eq!(stun_counters(&s, bears), 0);
}

/// Academy Wall: "Whenever you cast an instant or sorcery spell, you may draw
/// a card. If you do, discard a card. This ability triggers only once each
/// turn."
#[test]
fn academy_wall_loots_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ACADEMY_WALL])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the Bolt and the loot trigger");
    // Declined: nothing is drawn.
    let declined = option(&resolve_top(&s), P0, 0);
    assert_eq!(declined.player(P0).hand.len(), 1);
    // Accepted: draw, then discard.
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.player(P0).hand.len(), 2);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
    // The second instant this turn doesn't trigger it.
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "only the second Bolt");
}

/// Academy Wall doesn't trigger for a creature spell.
#[test]
fn academy_wall_ignores_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[ACADEMY_WALL])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Aether Channeler: "When this creature enters, choose one — • Create a 1/1
/// white Bird creature token with flying. • Return another target nonland
/// permanent to its owner's hand. • Draw a card."
#[test]
fn aether_channeler_chooses_bird_bounce_or_draw() {
    let base = Scenario::new()
        .hand(P0, &[AETHER_CHANNELER])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let entered = resolve_top(&cast(
        &base,
        P0,
        &AETHER_CHANNELER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(
        entered.pending,
        Some(Decision::TriggerMode { .. })
    ));

    let bird = resolve_top(&option(&entered, P0, 0));
    let birds: Vec<ObjectId> = bird
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Bird Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(birds.len(), 1);
    assert!(bird.has_keyword(birds[0], Keyword::Flying));

    let cub = on_bf(&entered, P1, &BEAR_CUB);
    let forest = on_bf(&entered, P1, &FOREST);
    let channeler = on_bf(&entered, P0, &AETHER_CHANNELER);
    let bounce = option(&entered, P0, 1);
    for illegal in [forest, channeler] {
        assert!(
            apply(
                &bounce,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(illegal)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "another nonland permanent only"
        );
    }
    let bounce = resolve_top(&choose_targets(&bounce, P0, vec![Target::Object(cub)]));
    assert!(bounce.find_in_hand(P1, &BEAR_CUB).is_some());

    let draw = resolve_top(&option(&entered, P0, 2));
    assert!(draw.find_in_hand(P0, &ISLAND).is_some());
}

/// Battlewing Mystic: "Kicker {R}. Flying. When this creature enters, if it
/// was kicked, discard your hand, then draw two cards."
#[test]
fn battlewing_mystic_wheels_your_hand_when_kicked() {
    let s = Scenario::new()
        .hand(P0, &[BATTLEWING_MYSTIC, BEAR_CUB, FOREST])
        .library(P0, &[ISLAND, SWAMP, OPT])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &BATTLEWING_MYSTIC,
        vec![],
        Payment::from_pool(),
    ));
    assert!(plain.stack.is_empty(), "no trigger unkicked");
    assert_eq!(plain.player(P0).hand.len(), 2);
    let mystic = on_bf(&plain, P0, &BATTLEWING_MYSTIC);
    assert!(plain.has_keyword(mystic, Keyword::Flying));

    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BATTLEWING_MYSTIC,
        vec![],
        kicked_from_pool(),
    )));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
}

/// Coral Colony: "{1}{U}, {T}: Target player mills X cards, where X is the
/// number of creatures you control with defender."
#[test]
fn coral_colony_mills_for_each_defender_you_control() {
    let alone = Scenario::new()
        .battlefield(P0, &[CORAL_COLONY, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P1, 6)
        .build();
    let colony = on_bf(&alone, P0, &CORAL_COLONY);
    let index = ability_index(&alone, colony, "mills X cards");
    let s = resolve_top(
        &activate(
            &alone,
            P0,
            colony,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).graveyard.len(), 1, "only the Colony itself");

    let walls = Scenario::new()
        .battlefield(P0, &[CORAL_COLONY, ACADEMY_WALL, GRIZZLY_BEARS])
        .battlefield(P1, &[ACADEMY_WALL])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P1, 6)
        .build();
    let colony = on_bf(&walls, P0, &CORAL_COLONY);
    let s = resolve_top(
        &activate(
            &walls,
            P0,
            colony,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        s.player(P1).graveyard.len(),
        2,
        "Colony and Wall, not the opponent's Wall"
    );
}

/// Djinn of the Fountain: "Whenever you cast an instant or sorcery spell,
/// choose one — • This creature gets +1/+1 until end of turn. • Exile this
/// creature. Return it to the battlefield under its owner's control at the
/// beginning of the next end step. • Scry 1."
#[test]
fn djinn_of_the_fountain_modes() {
    let base = Scenario::new()
        .battlefield(P0, &[DJINN_OF_THE_FOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST, ISLAND])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let djinn = on_bf(&base, P0, &DJINN_OF_THE_FOUNTAIN);
    let cast_bolt = cast(
        &base,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(matches!(
        cast_bolt.pending,
        Some(Decision::TriggerMode { .. })
    ));

    let pumped = resolve_top(&option(&cast_bolt, P0, 0));
    assert_eq!(pumped.power(djinn), Some(5));
    assert_eq!(pumped.toughness(djinn), Some(5));

    let flickered = resolve_top(&option(&cast_bolt, P0, 1));
    assert!(
        flickered
            .find_on_battlefield(P0, &DJINN_OF_THE_FOUNTAIN)
            .is_none()
    );
    exiled(&flickered, &DJINN_OF_THE_FOUNTAIN);
    let s = through_end_step(&flickered);
    assert!(
        s.find_on_battlefield(P0, &DJINN_OF_THE_FOUNTAIN).is_some(),
        "back at the beginning of the next end step"
    );

    let scry = resolve_top(&option(&cast_bolt, P0, 2));
    assert!(matches!(
        scry.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Ertai's Scorn: "This spell costs {U} less to cast if an opponent cast two
/// or more spells this turn. Counter target spell."
#[test]
fn ertais_scorn_costs_less_after_two_opposing_spells() {
    let base = Scenario::new()
        .active_player(P1)
        .hand(P0, &[ERTAIS_SCORN])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let one = cast(
        &base,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let one = act(&one, GameAction::pass(P1));
    let bolt = spell_at(&one, 0);
    assert!(
        try_cast(
            &one,
            P0,
            &ERTAIS_SCORN,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err(),
        "{{1}}{{U}} isn't enough after one spell"
    );

    let two = cast(
        &base,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let two = cast(
        &two,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let two = act(&two, GameAction::pass(P1));
    let top = spell_at(&two, 1);
    let s = cast(
        &two,
        P0,
        &ERTAIS_SCORN,
        vec![Target::Object(top)],
        Payment::from_pool(),
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0, "paid {{1}}{{U}}");
    let s = resolve_top(&s);
    assert!(
        s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some(),
        "countered"
    );
}

/// Combat Research: "Enchanted creature has 'Whenever this creature deals
/// combat damage to a player, draw a card.' As long as enchanted creature is
/// legendary, it gets +1/+1 and has ward {1}."
#[test]
fn combat_research_draws_and_boosts_a_legendary_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, TYROX_SAURID_TYRANT])
        .hand(P0, &[COMBAT_RESEARCH, COMBAT_RESEARCH])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let tyrox = on_bf(&s, P0, &TYROX_SAURID_TYRANT);
    let has_ward = |s: &GameState, id: ObjectId| {
        s.abilities_of(id).iter().any(|a| {
            matches!(a, Ability::Triggered(t)
                if t.text.as_deref().is_some_and(|t| t.starts_with("Ward")))
        })
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &COMBAT_RESEARCH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(2), "not legendary: no bonus");
    assert!(!has_ward(&s, bears));
    let s = resolve_top(&cast(
        &s,
        P0,
        &COMBAT_RESEARCH,
        vec![Target::Object(tyrox)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(tyrox), Some(5));
    assert_eq!(s.toughness(tyrox), Some(2));
    assert!(has_ward(&s, tyrox));

    // Bears connect: draw a card.
    let s = hit_unblocked(&s, bears);
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Haughty Djinn: "Haughty Djinn's power is equal to the number of instant
/// and sorcery cards in your graveyard. Instant and sorcery spells you cast
/// cost {1} less to cast."
#[test]
fn haughty_djinn_counts_spells_and_cheapens_them() {
    let s = Scenario::new()
        .battlefield(P0, &[HAUGHTY_DJINN])
        .graveyard(P0, &[OPT, LIGHTNING_BOLT, BEAR_CUB])
        .hand(P0, &[IMPULSE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let djinn = on_bf(&s, P0, &HAUGHTY_DJINN);
    assert_eq!(s.power(djinn), Some(2));
    assert_eq!(s.toughness(djinn), Some(4));
    assert!(s.has_keyword(djinn, Keyword::Flying));
    // Impulse ({1}{U}) costs {U}; a creature spell isn't cheaper.
    let s2 = cast(&s, P0, &IMPULSE, vec![], Payment::from_pool());
    assert_eq!(s2.player(P0).mana_pool.total(), 0);
    assert!(
        try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err(),
        "creature spells cost full price"
    );
}

/// Haunting Figment: "Vigilance. This creature can't be blocked as long as
/// you've cast an instant or sorcery spell this turn."
#[test]
fn haunting_figment_is_unblockable_after_a_spell() {
    let base = Scenario::new()
        .battlefield(P0, &[HAUNTING_FIGMENT])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let figment = on_bf(&base, P0, &HAUNTING_FIGMENT);
    let cub = on_bf(&base, P1, &BEAR_CUB);
    let to_blocks = |s: &GameState| {
        let s = advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[figment], P1);
        advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        })
    };
    let blocking = |s: &GameState| {
        apply(
            s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: cub,
                    attacker: figment,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocking(&to_blocks(&base)).is_ok(), "blockable at first");
    let after = resolve_top(&cast(
        &base,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(blocking(&to_blocks(&after)).is_err(), "can't be blocked");
}

/// Joint Exploration: "Kicker {G}. Scry 2, then draw a card. If this spell
/// was kicked, you may put a land card from your hand onto the battlefield."
#[test]
fn joint_exploration_puts_a_land_onto_the_battlefield_when_kicked() {
    let base = Scenario::new()
        .hand(P0, &[JOINT_EXPLORATION, FOREST])
        .library(P0, &[ISLAND, SWAMP])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let plain = resolve_top(&cast(
        &base,
        P0,
        &JOINT_EXPLORATION,
        vec![],
        Payment::from_pool(),
    ));
    let plain = keep_all(&plain);
    assert!(plain.pending.is_none(), "no land choice unkicked");
    assert!(plain.find_in_hand(P0, &ISLAND).is_some());
    assert!(plain.find_in_hand(P0, &FOREST).is_some());

    let s = resolve_top(&cast(
        &base,
        P0,
        &JOINT_EXPLORATION,
        vec![],
        kicked_from_pool(),
    ));
    let s = keep_all(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { .. },
            ..
        })
    ));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "drew the Island");
}

/// Phyrexian Espionage: "Kicker {1}{B}. Draw two cards. If this spell was
/// kicked, each opponent discards a card."
#[test]
fn phyrexian_espionage_draws_two_and_makes_opponents_discard_when_kicked() {
    let base = Scenario::new()
        .hand(P0, &[PHYREXIAN_ESPIONAGE])
        .hand(P1, &[BEAR_CUB])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Black, 1)
        .build();
    let plain = resolve_top(&cast(
        &base,
        P0,
        &PHYREXIAN_ESPIONAGE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(plain.player(P0).hand.len(), 2);
    assert_eq!(plain.player(P1).hand.len(), 1, "no discard unkicked");
    let s = resolve_top(&cast(
        &base,
        P0,
        &PHYREXIAN_ESPIONAGE,
        vec![],
        kicked_from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Pixie Illusionist: "Kicker {3}{G}. Flying. If this creature was kicked,
/// it enters with two +1/+1 counters on it. {T}: Target land you control
/// becomes the basic land type of your choice until end of turn."
#[test]
fn pixie_illusionist_enters_with_counters_when_kicked() {
    let base = Scenario::new()
        .hand(P0, &[PIXIE_ILLUSIONIST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 4)
        .build();
    let plain = resolve_top(&cast(
        &base,
        P0,
        &PIXIE_ILLUSIONIST,
        vec![],
        Payment::from_pool(),
    ));
    let pixie = on_bf(&plain, P0, &PIXIE_ILLUSIONIST);
    assert_eq!(plain.power(pixie), Some(1));
    assert!(plain.has_keyword(pixie, Keyword::Flying));
    let s = resolve_top(&cast(
        &base,
        P0,
        &PIXIE_ILLUSIONIST,
        vec![],
        kicked_from_pool(),
    ));
    let pixie = on_bf(&s, P0, &PIXIE_ILLUSIONIST);
    assert_eq!(s.power(pixie), Some(3));
    assert_eq!(s.toughness(pixie), Some(3));
}

#[test]
fn pixie_illusionist_changes_a_land_type_until_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[PIXIE_ILLUSIONIST, FOREST])
        .battlefield(P1, &[FOREST])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let pixie = on_bf(&s, P0, &PIXIE_ILLUSIONIST);
    let forest = on_bf(&s, P0, &FOREST);
    let theirs = on_bf(&s, P1, &FOREST);
    let index = ability_index(&s, pixie, "basic land type of your choice");
    assert!(
        activate(
            &s,
            P0,
            pixie,
            index,
            vec![Target::Object(theirs)],
            Payment::default()
        )
        .is_err(),
        "a land you control"
    );
    let s = activate(
        &s,
        P0,
        pixie,
        index,
        vec![Target::Object(forest)],
        Payment::default(),
    )
    .unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = if s.pending.is_some() {
        s
    } else {
        act(&s, GameAction::pass(P1))
    };
    let s = name(&s, P0, "Island");
    let types = s.characteristics(forest).unwrap();
    assert!(types.has_subtype("Island"));
    assert!(!types.has_subtype("Forest"), "it's an Island instead");
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 1 && s.turn.step == Step::Upkeep
    });
    assert!(s.characteristics(forest).unwrap().has_subtype("Forest"));
}

/// Protect the Negotiators: "Kicker {W}. If this spell was kicked, create a
/// 1/1 white Soldier creature token. Counter target spell unless its
/// controller pays {1} for each creature you control."
#[test]
fn protect_the_negotiators_counts_creatures_you_control() {
    let base = Scenario::new()
        .active_player(P1)
        .hand(P0, &[PROTECT_THE_NEGOTIATORS])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P1, ManaType::Red, 3)
        .build();
    let with_bolt = act(
        &cast(
            &base,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        ),
        GameAction::pass(P1),
    );
    let bolt = spell_at(&with_bolt, 0);
    // One creature: {1} lets the Bolt through.
    let s = resolve_top(&cast(
        &with_bolt,
        P0,
        &PROTECT_THE_NEGOTIATORS,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    let paid = resolve_top(&pay(&s, P1, Some(Payment::from_pool())));
    assert_eq!(paid.player(P0).life, 17, "paid, so the Bolt resolved");
    let declined = pay(&s, P1, None);
    assert!(
        declined.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some(),
        "declined: countered"
    );
    assert_eq!(declined.player(P0).life, 20);

    // Kicked: the Soldier makes two creatures, so {2}; one mana isn't enough.
    let s = resolve_top(&cast(
        &with_bolt,
        P0,
        &PROTECT_THE_NEGOTIATORS,
        vec![Target::Object(bolt)],
        kicked_from_pool(),
    ));
    let soldiers = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Soldier Token")
        .count();
    assert_eq!(soldiers, 1);
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        }) => pay(&s, P1, None),
        other => other.as_ref().map_or(s.clone(), |_| s.clone()),
    };
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

/// Rona's Vortex: "Kicker {2}{B}. Return target creature or planeswalker you
/// don't control to its owner's hand. If this spell was kicked, put that
/// permanent on the bottom of its owner's library instead."
#[test]
fn ronas_vortex_bounces_or_buries_a_permanent_you_dont_control() {
    let base = Scenario::new()
        .hand(P0, &[RONAS_VORTEX])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P1, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let cub = on_bf(&base, P1, &BEAR_CUB);
    let bears = on_bf(&base, P0, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &base,
            P0,
            &RONAS_VORTEX,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "not your own creature"
    );
    let plain = resolve_top(&cast(
        &base,
        P0,
        &RONAS_VORTEX,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(plain.find_in_hand(P1, &BEAR_CUB).is_some());
    let s = resolve_top(&cast(
        &base,
        P0,
        &RONAS_VORTEX,
        vec![Target::Object(cub)],
        kicked_from_pool(),
    ));
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_none());
    let buried = find_in_library(&s, P1, &BEAR_CUB).unwrap();
    assert_eq!(s.player(P1).library.last(), Some(&buried), "on the bottom");
}

/// Sphinx of Clear Skies: "Flying, ward {2}. Domain — Whenever this creature
/// deals combat damage to a player, reveal the top X cards of your library,
/// where X is the number of basic land types among lands you control. An
/// opponent separates those cards into two piles. Put one pile into your
/// hand and the other into your graveyard."
#[test]
fn sphinx_of_clear_skies_reveals_a_card_per_basic_land_type() {
    let s = Scenario::new()
        .battlefield(P0, &[SPHINX_OF_CLEAR_SKIES, ISLAND, FOREST, ISLAND])
        .library(P0, &[BEAR_CUB, OPT, LIGHTNING_BOLT])
        .unknown_library(P1, 3)
        .build();
    let sphinx = on_bf(&s, P0, &SPHINX_OF_CLEAR_SKIES);
    assert!(s.has_keyword(sphinx, Keyword::Flying));
    let s = hit_unblocked(&s, sphinx);
    assert_eq!(s.player(P1).life, 15);
    let s = resolve_top(&s);
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::SeparatePiles { cards, .. },
            ..
        }) => cards.clone(),
        other => panic!("expected P1 to separate, got {other:?}"),
    };
    assert_eq!(cards.len(), 2, "Island and Forest: two types");
    let s = choose(&s, P1, cards[..1].to_vec());
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len() + s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).library.len(), 1, "the third card stays");
}

/// Talas Lookout: "Flying. When this creature dies, look at the top two cards
/// of your library. Put one of them into your hand and the other into your
/// graveyard."
#[test]
fn talas_lookout_digs_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[TALAS_LOOKOUT])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Red, 1)
        .build();
    let lookout = on_bf(&s, P0, &TALAS_LOOKOUT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(lookout)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &TALAS_LOOKOUT).is_some());
    let s = resolve_top(&s);
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some(), "the other");
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Timely Interference: "Kicker {1}{R}. Target creature gets -1/-0 until end
/// of turn. If this spell was kicked, that creature blocks this turn if able.
/// Draw a card."
#[test]
fn timely_interference_forces_a_block_when_kicked() {
    let base = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[TIMELY_INTERFERENCE])
        .library(P0, &[FOREST])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let cub = on_bf(&base, P1, &BEAR_CUB);
    let bears = on_bf(&base, P0, &GRIZZLY_BEARS);
    let to_blockers = |s: &GameState| {
        let s = advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[bears], P1);
        advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        })
    };
    let no_block = |s: &GameState| {
        apply(
            s,
            GameAction::declare_blockers(P1, vec![]).build(),
            &ApplyFlags::NONE,
        )
    };
    let plain = resolve_top(&cast(
        &base,
        P0,
        &TIMELY_INTERFERENCE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(plain.power(cub), Some(1));
    assert!(plain.find_in_hand(P0, &FOREST).is_some(), "drew a card");
    assert!(no_block(&to_blockers(&plain)).is_ok(), "not forced");

    let s = resolve_top(&cast(
        &base,
        P0,
        &TIMELY_INTERFERENCE,
        vec![Target::Object(cub)],
        kicked_from_pool(),
    ));
    assert_eq!(s.power(cub), Some(1));
    assert!(no_block(&to_blockers(&s)).is_err(), "it must block");
}

/// Tolarian Geyser: "Kicker {W}. Return target creature to its owner's hand.
/// Draw a card. If this spell was kicked, you gain 3 life."
#[test]
fn tolarian_geyser_bounces_draws_and_gains_life_when_kicked() {
    let base = Scenario::new()
        .hand(P0, &[TOLARIAN_GEYSER])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::White, 1)
        .build();
    let cub = on_bf(&base, P1, &BEAR_CUB);
    let plain = resolve_top(&cast(
        &base,
        P0,
        &TOLARIAN_GEYSER,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(plain.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(plain.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(plain.player(P0).life, 20);
    let s = resolve_top(&cast(
        &base,
        P0,
        &TOLARIAN_GEYSER,
        vec![Target::Object(cub)],
        kicked_from_pool(),
    ));
    assert_eq!(s.player(P0).life, 23);
}

/// Vesuvan Duplimancy: "Whenever you cast a spell that targets only a single
/// artifact or creature you control, create a token that's a copy of that
/// artifact or creature, except it's not legendary."
#[test]
fn vesuvan_duplimancy_copies_the_creature_a_spell_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[VESUVAN_DUPLIMANCY, TYROX_SAURID_TYRANT])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[COMBAT_RESEARCH, COMBAT_RESEARCH])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let tyrox = on_bf(&s, P0, &TYROX_SAURID_TYRANT);
    let cub = on_bf(&s, P1, &BEAR_CUB);
    // An opponent's creature doesn't qualify.
    let theirs = cast(
        &s,
        P0,
        &COMBAT_RESEARCH,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    assert_eq!(theirs.stack.len(), 1, "no trigger");
    let s = cast(
        &s,
        P0,
        &COMBAT_RESEARCH,
        vec![Target::Object(tyrox)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the Aura and the copy trigger");
    let s = resolve_top(&s);
    let copies: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Tyrox, Saurid Tyrant")
        .map(|o| o.id)
        .collect();
    assert_eq!(copies.len(), 2);
    let token = *copies.iter().find(|id| **id != tyrox).unwrap();
    assert!(
        s.characteristics(token).unwrap().supertypes.is_empty(),
        "not legendary"
    );
    assert!(
        !s.characteristics(tyrox).unwrap().supertypes.is_empty(),
        "the original is"
    );
}

/// Vesuvan Duplimancy rulings (rules 603.10a, 115.7, 608.2h): the trigger
/// copies the creature the spell targeted as it was cast — even if the
/// spell is countered, using last known information if that creature has
/// left the battlefield, and the original target even if the spell's
/// target changed.
#[test]
fn vesuvan_duplimancy_copies_the_target_the_spell_was_cast_with() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[VESUVAN_DUPLIMANCY, TYROX_SAURID_TYRANT, GRIZZLY_BEARS],
        )
        .hand(P0, &[COMBAT_RESEARCH, COUNTERSPELL, UNSUMMON, DEFLECTION])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let tyrox = on_bf(&s, P0, &TYROX_SAURID_TYRANT);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &COMBAT_RESEARCH,
        vec![Target::Object(tyrox)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the Aura and the copy trigger");
    let aura = spell_at(&s, 0);
    let tokens = |s: &GameState, name: &str| {
        s.permanents()
            .filter(|o| o.card.is_token && o.card.name == name)
            .count()
    };

    // The spell is countered first: the token is still created.
    let countered = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &COUNTERSPELL,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    )));
    assert!(countered.find_in_graveyard(P0, &COMBAT_RESEARCH).is_some());
    assert_eq!(tokens(&countered, "Tyrox, Saurid Tyrant"), 1);

    // Tyrox leaves first: copied as it last existed.
    let bounced = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(tyrox)],
        Payment::from_pool(),
    )));
    assert!(bounced.find_in_hand(P0, &TYROX_SAURID_TYRANT).is_some());
    assert_eq!(tokens(&bounced, "Tyrox, Saurid Tyrant"), 1);

    // The Aura's target changes to the Bears first: Tyrox is still copied.
    let deflected = resolve_top(&cast(
        &s,
        P0,
        &DEFLECTION,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    ));
    let deflected = resolve_top(&choose_targets(&deflected, P0, vec![Target::Object(bears)]));
    assert_eq!(tokens(&deflected, "Tyrox, Saurid Tyrant"), 1);
    assert_eq!(tokens(&deflected, "Grizzly Bears"), 0);
}

/// Voda, Sea Scavenger: "Domain — When this creature enters, look at the top
/// X cards of your library, where X is the number of basic land types among
/// lands you control. You may put one of those cards on top of your library.
/// Put the rest on the bottom of your library in a random order."
#[test]
fn voda_sea_scavenger_looks_at_a_card_per_basic_land_type() {
    let base = Scenario::new()
        .hand(P0, &[VODA_SEA_SCAVENGER])
        .battlefield(P0, &[ISLAND, FOREST])
        .library(P0, &[BEAR_CUB, OPT, LIGHTNING_BOLT, SWAMP])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &base,
        P0,
        &VODA_SEA_SCAVENGER,
        vec![],
        Payment::from_pool(),
    )));
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(candidates.len(), 2, "Island and Forest: two types");
    let opt = find_in_library(&s, P0, &OPT).unwrap();
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let kept = choose(&s, P0, vec![opt]);
    let library = &kept.player(P0).library;
    assert_eq!(library.len(), 4);
    assert_eq!(library[0], opt, "on top");
    assert_eq!(library[3], bear, "the rest on the bottom");
    // Declining puts both on the bottom.
    let declined = choose(&s, P0, vec![]);
    let bolt = find_in_library(&declined, P0, &LIGHTNING_BOLT).unwrap();
    assert_eq!(declined.player(P0).library[0], bolt);
}

/// Vodalian Hexcatcher: "Flash. Other Merfolk you control get +1/+1.
/// Sacrifice a Merfolk: Counter target noncreature spell unless its
/// controller pays {1}."
#[test]
fn vodalian_hexcatcher_pumps_merfolk_and_taxes_a_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VODALIAN_HEXCATCHER, VODA_SEA_SCAVENGER])
        .battlefield(P1, &[VODA_SEA_SCAVENGER])
        .hand(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P1, ManaType::Red, 3)
        .mana(P1, ManaType::Green, 2)
        .build();
    let hexcatcher = on_bf(&s, P0, &VODALIAN_HEXCATCHER);
    let voda = s.find_all_on_battlefield(P0, &VODA_SEA_SCAVENGER)[0];
    let theirs = s.find_all_on_battlefield(P1, &VODA_SEA_SCAVENGER)[0];
    assert_eq!(s.power(hexcatcher), Some(1), "not itself");
    assert_eq!(s.power(voda), Some(4));
    assert_eq!(s.power(theirs), Some(3), "only yours");

    let index = ability_index(&s, hexcatcher, "Counter target noncreature spell");
    let with_bolt = act(
        &cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        ),
        GameAction::pass(P1),
    );
    let bolt = spell_at(&with_bolt, 0);
    let sacrificing = |sacrifice: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(sacrifice)],
        ..Payment::default()
    };
    let activated = activate(
        &with_bolt,
        P0,
        hexcatcher,
        index,
        vec![Target::Object(bolt)],
        sacrificing(voda),
    )
    .unwrap();
    assert!(
        activated
            .find_in_graveyard(P0, &VODA_SEA_SCAVENGER)
            .is_some()
    );
    let resolved = resolve_top(&activated);
    let paid = resolve_top(&pay(&resolved, P1, Some(Payment::from_pool())));
    assert_eq!(paid.player(P0).life, 17, "paid {{1}}: not countered");
    let declined = pay(&resolved, P1, None);
    assert!(declined.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(declined.player(P0).life, 20);

    // A creature spell can't be targeted.
    let bears = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = act(&bears, GameAction::pass(P1));
    let bears_spell = spell_at(&bears, 0);
    assert!(
        activate(
            &bears,
            P0,
            hexcatcher,
            index,
            vec![Target::Object(bears_spell)],
            sacrificing(voda)
        )
        .is_err(),
        "noncreature spells only"
    );
}

/// Rule 109.2: "Sacrifice a Merfolk" is any Merfolk permanent, a kindred
/// enchantment too.
#[test]
fn vodalian_hexcatcher_sacrifices_a_merfolk_that_is_not_a_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VODALIAN_HEXCATCHER, MERROW_COMMERCE, GLORIOUS_ANTHEM])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let hexcatcher = on_bf(&s, P0, &VODALIAN_HEXCATCHER);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let bolt = spell_at(&s, 0);
    let index = ability_index(&s, hexcatcher, "Counter target noncreature spell");
    let sacrificing = |what: &OracleId| {
        let payment = Payment {
            additional: vec![AdditionalCost::Sacrifice(on_bf(&s, P0, what))],
            ..Payment::default()
        };
        activate(
            &s,
            P0,
            hexcatcher,
            index,
            vec![Target::Object(bolt)],
            payment,
        )
    };
    assert!(
        sacrificing(&GLORIOUS_ANTHEM).is_err(),
        "an enchantment that isn't a Merfolk"
    );
    let s = pay(
        &resolve_top(&sacrificing(&MERROW_COMMERCE).unwrap()),
        P1,
        None,
    );
    assert!(s.find_in_graveyard(P0, &MERROW_COMMERCE).is_some());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).life, 20);
}
