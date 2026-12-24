//! Cards from sets other than Foundations and the rules
//! they brought in: paying life as a cost (119.4), Phyrexian mana (107.4f),
//! "you may pay 2 life; if you don't, it enters tapped" (614.12), delirium
//! (card types among cards in a graveyard, 205.2a) and plot (702.170).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn cast_action(card: ObjectId, targets: Vec<Target>, payment: Payment) -> GameAction {
    GameAction::cast(P0, card)
        .targets(targets)
        .payment(payment)
        .build()
}

/// `{T}: Add {mana}` of the given source, choosing red where there's a choice.
fn red_from(sources: &[ObjectId]) -> Payment {
    Payment {
        mana_sources: sources
            .iter()
            .map(|s| ManaSource::new(*s, 0, Some(ManaType::Red)))
            .collect(),
        ..Payment::default()
    }
}

#[test]
fn mutagenic_growth_can_be_paid_with_two_life() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[MUTAGENIC_GROWTH])
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let growth = s.find_in_hand(P0, &MUTAGENIC_GROWTH).unwrap();
    let with_life = Payment {
        phyrexian_life: 1,
        pool: None,
        ..Payment::default()
    };
    let next = apply(
        &s,
        cast_action(growth, vec![Target::Object(lions)], with_life),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(next.stack.len(), 1);
    assert_eq!(next.player(P0).life, 18, "rule 107.4f: 2 life for {{G/P}}");

    // Without life or green mana it can't be paid.
    let err = apply(
        &s,
        cast_action(growth, vec![Target::Object(lions)], Payment::default()),
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert!(
        matches!(err, InvalidAction::CannotPayCost { .. }),
        "{err:?}"
    );
}

#[test]
fn mutagenic_growth_can_be_paid_with_green_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, SAVANNAH_LIONS])
        .hand(P0, &[MUTAGENIC_GROWTH])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let growth = s.find_in_hand(P0, &MUTAGENIC_GROWTH).unwrap();
    let next = apply(
        &s,
        cast_action(growth, vec![Target::Object(lions)], Payment::tap(&[forest])),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(next.stack.len(), 1);
    assert_eq!(next.player(P0).life, 20);
}

#[test]
fn phyrexian_life_needs_the_life_and_the_symbols() {
    let s = Scenario::new()
        .life(P0, 1)
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[MUTAGENIC_GROWTH])
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let growth = s.find_in_hand(P0, &MUTAGENIC_GROWTH).unwrap();
    let pay = |n| Payment {
        phyrexian_life: n,
        pool: None,
        ..Payment::default()
    };
    // Rule 119.4: 1 life can't pay 2.
    let err = apply(
        &s,
        cast_action(growth, vec![Target::Object(lions)], pay(1)),
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert!(
        matches!(err, InvalidAction::CannotPayCost { .. }),
        "{err:?}"
    );
    // The cost has one Phyrexian symbol, not two.
    let err = apply(
        &s,
        cast_action(growth, vec![Target::Object(lions)], pay(2)),
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert!(
        matches!(err, InvalidAction::NotPayableWithLife { .. }),
        "{err:?}"
    );
}

#[test]
fn fiery_islet_pays_one_life_for_its_mana() {
    let s = Scenario::new().battlefield(P0, &[FIERY_ISLET]).build();
    let islet = s.find_on_battlefield(P0, &FIERY_ISLET).unwrap();
    let next = apply(
        &s,
        GameAction::activate(P0, islet, 0)
            .mana_choice(ManaType::Blue)
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(next.player(P0).life, 19, "rule 119.4");
    assert_eq!(next.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(next.object(islet).unwrap().tapped);
}

#[test]
fn steam_vents_asks_to_pay_two_life_as_it_enters() {
    let s = Scenario::new().hand(P0, &[STEAM_VENTS]).build();
    let vents = s.find_in_hand(P0, &STEAM_VENTS).unwrap();
    let played = apply(
        &s,
        GameAction::play_land(P0, vents).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(matches!(
        played.pending,
        Some(Decision::EnterChoice {
            kind: EnterChoiceKind::PayLifeOrEnterTapped(2),
            ..
        })
    ));

    let answer = |option| {
        apply(
            &played,
            GameAction::ChooseOption { player: P0, option },
            &ApplyFlags::NONE,
        )
        .unwrap()
    };
    let paid = answer(1);
    let land = paid.find_on_battlefield(P0, &STEAM_VENTS).unwrap();
    assert!(!paid.object(land).unwrap().tapped);
    assert_eq!(paid.player(P0).life, 18);
    assert_eq!(paid.priority, Some(P0));

    let declined = answer(0);
    let land = declined.find_on_battlefield(P0, &STEAM_VENTS).unwrap();
    assert!(declined.object(land).unwrap().tapped, "rule 614.12");
    assert_eq!(declined.player(P0).life, 20);
}

/// Violent Urge on Savannah Lions with the given graveyard, resolved.
fn urge_with_graveyard(graveyard: &[OracleId]) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, SAVANNAH_LIONS])
        .hand(P0, &[VIOLENT_URGE])
        .graveyard(P0, graveyard)
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let urge = s.find_in_hand(P0, &VIOLENT_URGE).unwrap();
    let mut g = Game {
        s: apply(
            &s,
            cast_action(urge, vec![Target::Object(lions)], Payment::tap(&[mountain])),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    };
    g.resolve_top();
    (g.s, lions)
}

#[test]
fn violent_urge_grants_double_strike_only_with_delirium() {
    // Land, sorcery, instant: three card types.
    let (s, lions) = urge_with_graveyard(&[ARID_MESA, PREORDAIN, LIGHTNING_BOLT]);
    assert_eq!(s.power(lions), Some(3));
    assert!(s.has_keyword(lions, Keyword::FirstStrike));
    assert!(!s.has_keyword(lions, Keyword::DoubleStrike));

    // A creature card makes four (rule 205.2a).
    let (s, lions) = urge_with_graveyard(&[ARID_MESA, PREORDAIN, LIGHTNING_BOLT, BEAR_CUB]);
    assert!(s.has_keyword(lions, Keyword::DoubleStrike));
}

#[test]
fn arid_mesa_fetches_a_mountain_untapped() {
    let s = Scenario::new()
        .battlefield(P0, &[ARID_MESA])
        .library(P0, &[ISLAND, MOUNTAIN, FOREST])
        .build();
    let mesa = s.find_on_battlefield(P0, &ARID_MESA).unwrap();
    let mut g = Game {
        s: apply(
            &s,
            GameAction::activate(P0, mesa, 0).build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    };
    assert_eq!(g.life(P0), 19, "rule 119.4");
    assert!(g.s.find_in_graveyard(P0, &ARID_MESA).is_some());
    g.resolve_top();
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = g.s.pending.clone()
    else {
        panic!("expected a library search, got {:?}", g.s.pending);
    };
    assert_eq!(
        candidates.len(),
        1,
        "only the Mountain is a Mountain or Plains card"
    );
    g.act(GameAction::ChooseObjects {
        player: P0,
        objects: candidates,
    });
    let mountain = g.s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    assert!(!g.s.object(mountain).unwrap().tapped);
    assert_eq!(g.s.player(P0).library.len(), 2);
}

#[test]
fn a_plotted_card_is_cast_for_free_on_a_later_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SLICKSHOT_SHOW_OFF])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let card = s.find_in_hand(P0, &SLICKSHOT_SHOW_OFF).unwrap();
    let plotted = apply(
        &s,
        GameAction::plot(P0, card)
            .payment(Payment::tap(&mountains))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let exiled = *plotted.exile.last().unwrap();
    assert_eq!(plotted.object(exiled).unwrap().plotted_turn, Some(1));
    assert!(plotted.stack.is_empty(), "rule 702.170b: a special action");
    assert_eq!(plotted.priority, Some(P0));

    let free = || Payment {
        alternative: Some(AlternativeCost::WithoutPayingManaCost),
        ..Payment::default()
    };
    // Rule 702.170d: not the turn it was plotted.
    assert!(
        apply(
            &plotted,
            cast_action(exiled, vec![], free()),
            &ApplyFlags::NONE
        )
        .is_err()
    );

    let mut g = Game { s: plotted };
    g.advance_to(3, Step::PrecombatMain);
    g.act(cast_action(exiled, vec![], free()));
    g.resolve_top();
    assert!(g.s.find_on_battlefield(P0, &SLICKSHOT_SHOW_OFF).is_some());
}

#[test]
fn plot_is_a_sorcery_speed_special_action_from_hand() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SLICKSHOT_SHOW_OFF, LIGHTNING_BOLT])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let plot = |card| {
        GameAction::plot(P0, card)
            .payment(Payment::tap(&mountains))
            .build()
    };
    let slickshot = s.find_in_hand(P0, &SLICKSHOT_SHOW_OFF).unwrap();
    let err = apply(&s, plot(slickshot), &ApplyFlags::NONE).unwrap_err();
    assert_eq!(err, InvalidAction::SorceryTiming, "rule 702.170a");
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let err = apply(&s, plot(bolt), &ApplyFlags::NONE).unwrap_err();
    assert!(
        matches!(err, InvalidAction::InvalidChoice { .. }),
        "no plot ability"
    );
}

/// The prowess lethal line: Swiftspear,
/// Bolt your own Swiftspear for delirium, Violent Urge and Mutagenic Growth
/// on Slickshot Show-Off, then a 10-power double striker in the air.
#[test]
fn the_prowess_lethal_line_wins() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SLICKSHOT_SHOW_OFF, STEAM_VENTS, MOUNTAIN, FIERY_ISLET],
        )
        .hand(
            P0,
            &[
                MONASTERY_SWIFTSPEAR,
                LIGHTNING_BOLT,
                VIOLENT_URGE,
                MUTAGENIC_GROWTH,
            ],
        )
        .graveyard(P0, &[ARID_MESA, PREORDAIN])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
        .build();
    let mut g = Game { s };
    let slickshot = g.bf(P0, &SLICKSHOT_SHOW_OFF);
    let land = |g: &Game, card: &OracleId| g.bf(P0, card);

    let swiftspear = g.hand(P0, &MONASTERY_SWIFTSPEAR);
    let vents = land(&g, &STEAM_VENTS);
    g.act(cast_action(swiftspear, vec![], red_from(&[vents])));
    g.resolve_top();
    let swiftspear = g.bf(P0, &MONASTERY_SWIFTSPEAR);

    let bolt = g.hand(P0, &LIGHTNING_BOLT);
    let mountain = land(&g, &MOUNTAIN);
    g.act(cast_action(
        bolt,
        vec![Target::Object(swiftspear)],
        red_from(&[mountain]),
    ));
    while !g.s.stack.is_empty() {
        g.resolve_top();
    }
    assert!(g.s.find_in_graveyard(P0, &MONASTERY_SWIFTSPEAR).is_some());

    let urge = g.hand(P0, &VIOLENT_URGE);
    let islet = land(&g, &FIERY_ISLET);
    g.act(cast_action(
        urge,
        vec![Target::Object(slickshot)],
        red_from(&[islet]),
    ));
    while !g.s.stack.is_empty() {
        g.resolve_top();
    }
    let growth = g.hand(P0, &MUTAGENIC_GROWTH);
    let life = Payment {
        phyrexian_life: 1,
        pool: None,
        ..Payment::default()
    };
    g.act(cast_action(growth, vec![Target::Object(slickshot)], life));
    while !g.s.stack.is_empty() {
        g.resolve_top();
    }
    assert_eq!(g.s.power(slickshot), Some(10));
    assert!(g.s.has_keyword(slickshot, Keyword::DoubleStrike));
    assert_eq!(
        g.life(P0),
        17,
        "1 for Fiery Islet, 2 for the Phyrexian mana"
    );

    while !matches!(g.s.pending, Some(Decision::DeclareAttackers { .. })) {
        g.pass();
    }
    g.attack(P0, &[slickshot], P1);
    while !g.s.is_finished() {
        g.step_forward();
    }
    assert_eq!(g.s.player(P1).status, PlayerStatus::Lost);
}

/// Abilities on the stack carry their oracle text in the game state, for
/// clients to display; spells don't (their card is on the stack).
#[test]
fn stack_entries_carry_their_ability_text() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                MOUNTAIN,
                SLICKSHOT_SHOW_OFF,
                MONASTERY_SWIFTSPEAR,
                FIERY_ISLET,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let cast = apply(
        &s,
        cast_action(bolt, vec![Target::Player(P1)], Payment::tap(&[mountain])),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let texts: Vec<Option<&str>> = cast.stack.iter().map(|e| e.text.as_deref()).collect();
    assert_eq!(texts[0], None, "the spell itself");
    assert!(texts.contains(&Some(
        "Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)"
    )));
    assert!(texts.contains(&Some(
        "Whenever you cast a noncreature spell, this creature gets +2/+0 until end of turn."
    )));

    // An activated ability: Fiery Islet's "{1}, {T}, Sacrifice this land: Draw a card."
    let islet = s.find_on_battlefield(P0, &FIERY_ISLET).unwrap();
    let other = s.find_all_on_battlefield(P0, &MOUNTAIN)[1];
    let activated = apply(
        &s,
        GameAction::activate(P0, islet, 1)
            .payment(Payment::tap(&[other]))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(
        activated.stack[0].text.as_deref(),
        Some("{1}, {T}, Sacrifice this land: Draw a card.")
    );
}
