//! Casting for free (Omniscience, rule 118.9) and for less (cost
//! reductions, rule 601.2f), and how they combine with X, kicker,
//! flashback and timing.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn loyalty(s: &GameState, pw: ObjectId) -> u32 {
    s.object(pw).unwrap().counter(&CounterKind::Loyalty)
}

// ----- Omniscience ----------------------------------------------------------

#[test]
fn omniscience_casts_every_kind_of_spell_for_free() {
    let s = Scenario::new()
        .battlefield(P0, &[OMNISCIENCE, BEAR_CUB])
        .hand(
            P0,
            &[
                RUNE_SCARRED_DEMON,
                AJANI_CALLER_OF_THE_PRIDE,
                FIRESHRIEKER,
                ANGELIC_DESTINY,
                BURST_LIGHTNING,
            ],
        )
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();

    // A planeswalker enters with its loyalty.
    let s = resolve_top(&cast(&s, P0, &AJANI_CALLER_OF_THE_PRIDE, vec![], free()));
    let ajani = s
        .find_on_battlefield(P0, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    assert_eq!(loyalty(&s, ajani), 4);

    // Equipment and an Aura (targeting as usual).
    let s = resolve_top(&cast(&s, P0, &FIRESHRIEKER, vec![], free()));
    assert!(s.find_on_battlefield(P0, &FIRESHRIEKER).is_some());
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGELIC_DESTINY,
        vec![Target::Object(bear)],
        free(),
    ));
    assert_eq!(s.power(bear), Some(6));

    // An instant.
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Player(P1)],
        free(),
    ));
    assert_eq!(s.player(P1).life, 18);

    // A creature with an enters trigger (Rune-Scarred Demon's tutor).
    let s = cast(&s, P0, &RUNE_SCARRED_DEMON, vec![], free());
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 0, "nothing was paid");
}

#[test]
fn omniscience_x_is_zero_and_kicker_is_still_paid() {
    let s = Scenario::new()
        .battlefield(P0, &[OMNISCIENCE, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BURST_LIGHTNING, GOBLIN_NEGOTIATION])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();

    // Rule 107.3b: cast without paying its mana cost, X can only be 0.
    let negotiation = s.find_in_hand(P0, &GOBLIN_NEGOTIATION).unwrap();
    let with_x = apply(
        &s,
        GameAction::cast(P0, negotiation)
            .targets(vec![Target::Object(angel)])
            .x(3)
            .payment(free())
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(with_x.is_err(), "X must be 0: {with_x:?}");
    let with_zero = apply(
        &s,
        GameAction::cast(P0, negotiation)
            .targets(vec![Target::Object(angel)])
            .payment(free())
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(with_zero.is_ok(), "X = 0 is fine: {with_zero:?}");

    // Rule 118.9d: additional costs such as kicker are paid on top.
    let kicked_free = Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment {
            mana_sources: Payment::tap(&mountains).mana_sources,
            ..free()
        }
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Object(angel)],
        kicked_free,
    ));
    assert!(s.object(angel).is_none(), "kicked: 4 damage");
    // Kicking needs the {4}: without the lands it's refused.
    let s2 = Scenario::new()
        .battlefield(P0, &[OMNISCIENCE])
        .hand(P0, &[BURST_LIGHTNING])
        .build();
    assert!(
        try_cast(
            &s2,
            P0,
            &BURST_LIGHTNING,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Kicker { times: 1 }],
                ..free()
            }
        )
        .is_err()
    );
}

#[test]
fn omniscience_keeps_timing_and_only_works_from_your_hand() {
    // Timing still applies (sorceries in a main phase, 307.1).
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[OMNISCIENCE])
        .hand(P0, &[GOBLIN_NEGOTIATION])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(
        try_cast(
            &s,
            P0,
            &GOBLIN_NEGOTIATION,
            vec![Target::Object(bear)],
            free()
        )
        .unwrap_err(),
        InvalidAction::SorceryTiming
    );

    // Not from the graveyard.
    let s = Scenario::new()
        .battlefield(P0, &[OMNISCIENCE])
        .graveyard(P0, &[THINK_TWICE])
        .build();
    let think = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    assert!(cast_from(&s, P0, think, vec![], free()).is_err());

    // Only its controller benefits.
    let s = Scenario::new()
        .battlefield(P1, &[OMNISCIENCE])
        .hand(P0, &[BEAR_CUB])
        .build();
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], free()).is_err());

    // And without Omniscience there is nothing to cast it for free.
    let s = Scenario::new().hand(P0, &[BEAR_CUB]).build();
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], free()).is_err());
}

// ----- Cost reductions ------------------------------------------------------

#[test]
fn archmage_reduces_generic_mana_only() {
    // Think Twice {1}{U} costs {U}; Burst Lightning {R} still costs {R}.
    let s = Scenario::new()
        .battlefield(P0, &[ARCHMAGE_OF_RUNES, ISLAND, MOUNTAIN])
        .hand(P0, &[THINK_TWICE, BURST_LIGHTNING])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = cast(&s, P0, &THINK_TWICE, vec![], Payment::tap(&[island]));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&resolve_top(&s)); // Archmage's draw trigger, then Think Twice
    let s = cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

#[test]
fn reductions_stack_but_never_touch_colored_mana() {
    // Archmage and Mocking Sprite: Think Twice {1}{U} costs {U}, not less.
    let s = Scenario::new()
        .battlefield(P0, &[ARCHMAGE_OF_RUNES, MOCKING_SPRITE])
        .hand(P0, &[THINK_TWICE])
        .build();
    assert!(
        try_cast(&s, P0, &THINK_TWICE, vec![], Payment::from_pool()).is_err(),
        "the {{U}} still has to be paid"
    );

    // Two reductions on a bigger spell: Arcane Epiphany {3}{U}{U} with a
    // Wizard (Archmage itself), Archmage and Sprite costs {U}{U}.
    let s = Scenario::new()
        .battlefield(P0, &[ARCHMAGE_OF_RUNES, MOCKING_SPRITE, ISLAND, ISLAND])
        .hand(P0, &[ARCANE_EPIPHANY])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = cast(&s, P0, &ARCANE_EPIPHANY, vec![], Payment::tap(&islands));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

#[test]
fn reductions_apply_to_flashback_and_kicker() {
    // Rule 118.9d: reductions apply to an alternative cost too. Think
    // Twice's flashback {2}{U} with Archmage costs {1}{U}.
    let s = Scenario::new()
        .battlefield(P0, &[ARCHMAGE_OF_RUNES, ISLAND, ISLAND])
        .graveyard(P0, &[THINK_TWICE])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let think = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let s = cast_from(
        &s,
        P0,
        think,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::tap(&islands)
        },
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);

    // Kicked Burst Lightning {R} + {4} with Archmage costs {3}{R}.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[ARCHMAGE_OF_RUNES, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[BURST_LIGHTNING])
        .library(P0, &[ISLAND])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Player(P1)],
        kicked(&mountains),
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 16);
}

#[test]
fn conditional_and_variable_reductions() {
    // Luminous Rebuke {4}{W} costs {1}{W} if it targets a tapped creature.
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS])
        .hand(P0, &[LUMINOUS_REBUKE])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let tapped = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let untapped = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LUMINOUS_REBUKE,
            vec![Target::Object(untapped)],
            Payment::tap(&plains)
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LUMINOUS_REBUKE,
        vec![Target::Object(tapped)],
        Payment::tap(&plains),
    ));
    assert!(s.object(tapped).is_none());

    // Ghalta {10}{G}{G} costs {X} less, X = total power: with 10+ power
    // on the board it costs {G}{G}.
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, SERRA_ANGEL, SERRA_ANGEL, FOREST, FOREST])
        .hand(P0, &[GHALTA_PRIMAL_HUNGER])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GHALTA_PRIMAL_HUNGER,
        vec![],
        Payment::tap(&forests),
    ));
    assert!(s.find_on_battlefield(P0, &GHALTA_PRIMAL_HUNGER).is_some());

    // Tolarian Terror {6}{U}: {1} less per instant and sorcery card in your
    // graveyard; three of them make it {3}{U}.
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .graveyard(P0, &[THINK_TWICE, THINK_TWICE, BURST_LIGHTNING, BEAR_CUB])
        .hand(P0, &[TOLARIAN_TERROR])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOLARIAN_TERROR,
        vec![],
        Payment::tap(&islands),
    ));
    assert!(s.find_on_battlefield(P0, &TOLARIAN_TERROR).is_some());
}

#[test]
fn free_cast_ignores_reductions() {
    // With Omniscience and Archmage, a kicked Burst Lightning costs only
    // the reduced kicker: {4} − {1} = {3}.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[OMNISCIENCE, ARCHMAGE_OF_RUNES, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[BURST_LIGHTNING])
        .library(P0, &[ISLAND])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Player(P1)],
        Payment {
            additional: vec![AdditionalCost::Kicker { times: 1 }],
            ..Payment {
                mana_sources: Payment::tap(&mountains).mana_sources,
                ..free()
            }
        },
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 16);
}

/// Rule 305.9: a land can't be cast, so "you may cast that card" doesn't ask
/// about one every player sees; about one hidden from the opponent it asks
/// anyway, or they'd learn that the card is a land.
#[test]
fn rule_305_9_a_land_is_not_offered_to_be_cast() {
    let offering = |zone: ObjectFilter| {
        CardDefinition::sorcery(OracleId::new("test-offer"), "Test Offer", "{0}").spell(
            vec![],
            Effect::seq(vec![
                Effect::may_cast(Objects::Matching(zone), true).named("cast"),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::named("cast"),
                        n: 0,
                    },
                    Effect::gain_life(1),
                ),
            ]),
        )
    };
    let resolved = |s: Scenario, offer: CardDefinition| {
        let s = s.card_in_hand(P0, offer).build();
        let offer = s.find_in_hand_named(P0, "Test Offer").unwrap();
        resolve_top(&cast_from(&s, P0, offer, vec![], Payment::default()).unwrap())
    };
    let s = resolved(
        Scenario::new().exile(P0, &[FOREST]),
        offering(ObjectFilter::card_in_exile()),
    );
    assert_eq!(s.pending, None, "not asked");
    assert_eq!(s.player(P0).life, 21, "it wasn't cast");
    let s = resolved(
        Scenario::new().exile(P0, &[FOREST, BEAR_CUB]),
        offering(ObjectFilter::card_in_exile()),
    );
    assert!(
        matches!(
            &s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastIfAble { .. },
                ..
            })
        ),
        "the creature alone: {:?}",
        s.pending
    );
    let s = resolved(
        Scenario::new().hand(P0, &[FOREST]),
        offering(ObjectFilter::card_in_hand().you_control()),
    );
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).life, 21, "asked, and declined");
}
