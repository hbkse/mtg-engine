//! Behaviour tests for the multicolored Commander 2020 (C20) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .map_or(0, |o| o.counter(&CounterKind::PlusOnePlusOne))
}

fn named(s: &GameState, id: ObjectId, counter: &str) -> u32 {
    s.object(id)
        .map_or(0, |o| o.counter(&CounterKind::Named(counter.to_string())))
}

fn on(s: &GameState, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(P0, card).unwrap()
}

/// The tokens `player` controls, by name ("Bird" is a Bird Token, 111.4).
fn tokens(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| {
            o.controller == player
                && o.card.is_token
                && o.card.name.trim_end_matches(" Token") == name
        })
        .map(|o| o.id)
        .collect()
}

fn all_colors(p: PlayerId, n: u32) -> Scenario {
    [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ]
    .into_iter()
    .fold(Scenario::new(), |s, m| s.mana(p, m, n))
}

/// Everything on the stack resolves.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Attacks with P0's `attackers`; unblocked, to the end of combat.
fn unblocked(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = attack(s, P0, attackers, P1);
    advance_until(&s, |s| {
        s.pending.is_some() && !matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step == turn::Step::EndOfCombat && s.stack.is_empty()
    })
}

/// Akim, the Soaring Wind: a Bird for the first creation of tokens each
/// turn, however many it makes; the Bird itself and later ones make none.
#[test]
fn akim_answers_the_first_tokens_each_turn() {
    let s = all_colors(P0, 9)
        .hand(P0, &[RAISE_THE_ALARM, RAISE_THE_ALARM])
        .battlefield(P0, &[AKIM_THE_SOARING_WIND])
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &RAISE_THE_ALARM,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(tokens(&s, P0, "Soldier").len(), 2);
    let birds = tokens(&s, P0, "Bird");
    assert_eq!(birds.len(), 1);
    assert!(s.has_keyword(birds[0], Keyword::Flying));
    let s = settle(&cast(
        &s,
        P0,
        &RAISE_THE_ALARM,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(tokens(&s, P0, "Soldier").len(), 4);
    assert_eq!(tokens(&s, P0, "Bird").len(), 1);

    // {3}{U}{R}{W}: creature tokens you control, not Akim.
    let akim = on(&s, &AKIM_THE_SOARING_WIND);
    let i = ability_index(&s, akim, "gain double strike");
    let s = settle(&activate(&s, P0, akim, i, vec![], Payment::from_pool()).unwrap());
    for t in tokens(&s, P0, "Soldier")
        .into_iter()
        .chain(tokens(&s, P0, "Bird"))
    {
        assert!(s.has_keyword(t, Keyword::DoubleStrike));
    }
    assert!(!s.has_keyword(akim, Keyword::DoubleStrike));
}

/// Akim: tokens created before Akim came count as the first of the turn, and
/// an opponent's tokens don't.
#[test]
fn akim_counts_tokens_created_before_it() {
    let s = all_colors(P0, 9)
        .mana(P1, ManaType::White, 2)
        .hand(
            P0,
            &[RAISE_THE_ALARM, RAISE_THE_ALARM, AKIM_THE_SOARING_WIND],
        )
        .hand(P1, &[RAISE_THE_ALARM])
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &RAISE_THE_ALARM,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&cast(
        &s,
        P0,
        &AKIM_THE_SOARING_WIND,
        vec![],
        Payment::from_pool(),
    ));
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &RAISE_THE_ALARM,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&cast(
        &s,
        P0,
        &RAISE_THE_ALARM,
        vec![],
        Payment::from_pool(),
    ));
    assert!(tokens(&s, P0, "Bird").is_empty());
}

/// Kalamax, the Stormsire: tapped, it copies your first instant each turn,
/// and gets a counter for the copy; untapped, or for the second, nothing.
#[test]
fn kalamax_copies_the_first_instant_while_tapped() {
    let position = |tapped: bool| {
        let s = all_colors(P0, 5).hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT]);
        if tapped {
            s.battlefield_tapped(P0, &[KALAMAX_THE_STORMSIRE])
        } else {
            s.battlefield(P0, &[KALAMAX_THE_STORMSIRE])
        }
        .build()
    };
    let bolt = |s: &GameState| {
        cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    let s = bolt(&position(false));
    assert_eq!(s.stack.len(), 1, "not tapped");

    let s = position(true);
    let kalamax = on(&s, &KALAMAX_THE_STORMSIRE);
    let s = resolve_top(&bolt(&s));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    // The counter comes before the copy resolves (ruling).
    let s = resolve_top(&s);
    assert_eq!(counters(&s, kalamax), 1);
    assert_eq!(s.player(P1).life, 20);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 14);
    let s = settle(&bolt(&s));
    assert_eq!(s.player(P1).life, 11, "the second isn't copied");
    assert_eq!(counters(&s, kalamax), 1);
}

/// Kathril, Aspect Warper: a counter for each keyword creature cards in the
/// graveyard have, once each, on creatures of your choice, then as many
/// +1/+1 counters on Kathril.
#[test]
fn kathril_hands_out_the_graveyards_keywords() {
    let s = all_colors(P0, 2)
        .hand(P0, &[KATHRIL_ASPECT_WARPER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        // Flying (twice) and vigilance; an artifact creature counts too.
        .graveyard(P0, &[SERRA_ANGEL, ORNITHOPTER, FOREST])
        // Not yours.
        .graveyard(P1, &[GIANT_SPIDER])
        .build();
    let bears = on(&s, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &KATHRIL_ASPECT_WARPER,
        vec![],
        Payment::from_pool(),
    ));
    let kathril = on(&s, &KATHRIL_ASPECT_WARPER);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bears]);
    let s = choose(&s, P0, vec![kathril]);
    assert!(s.pending.is_none(), "two keywords");
    assert_eq!(
        (named(&s, bears, "flying"), named(&s, bears, "vigilance")),
        (1, 0)
    );
    assert_eq!(
        (
            named(&s, kathril, "flying"),
            named(&s, kathril, "vigilance")
        ),
        (0, 1)
    );
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert_eq!(counters(&s, kathril), 2);
}

/// Kelsien, the Plague: +1/+1 for each experience counter; when the creature
/// it pinged dies this turn, you get one.
#[test]
fn kelsien_learns_from_its_kills() {
    let s = all_colors(P0, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[KELSIEN_THE_PLAGUE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let kelsien = on(&s, &KELSIEN_THE_PLAGUE);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let mine = on(&s, &GRIZZLY_BEARS);
    let i = ability_index(&s, kelsien, "deals 1 damage");
    assert!(
        activate(
            &s,
            P0,
            kelsien,
            i,
            vec![Target::Object(mine)],
            Payment::default()
        )
        .is_err(),
        "a creature you don't control"
    );
    let s = activate(
        &s,
        P0,
        kelsien,
        i,
        vec![Target::Object(giant)],
        Payment::default(),
    )
    .unwrap();
    let s = settle(&s);
    assert_eq!(s.power(kelsien), Some(2), "it hasn't died");
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!((s.power(kelsien), s.toughness(kelsien)), (Some(3), Some(3)));
}

/// Pako, Arcane Retriever: each player's top card is exiled with a fetch
/// counter; a +1/+1 counter for each that isn't a creature card.
#[test]
fn pako_fetches_the_top_cards() {
    for (theirs, grown) in [(LIGHTNING_BOLT, 2), (GRIZZLY_BEARS, 1)] {
        let s = Scenario::new()
            .step(turn::Step::DeclareAttackers)
            .battlefield(P0, &[PAKO_ARCANE_RETRIEVER])
            .library(P0, &[FOREST, GRIZZLY_BEARS])
            .library(P1, &[theirs, FOREST])
            .build();
        let pako = on(&s, &PAKO_ARCANE_RETRIEVER);
        let s = settle(&attack(&s, P0, &[pako], P1));
        assert_eq!(s.exile.len(), 2);
        for id in &s.exile {
            assert_eq!(named(&s, *id, "fetch"), 1);
        }
        assert_eq!(counters(&s, pako), grown);
    }
}

/// Shabraz, the Skyshark: a counter and 1 life for each card drawn; {W/U}
/// gives a Human flying.
#[test]
fn shabraz_grows_with_each_card() {
    let s = all_colors(P0, 1)
        .hand(P0, &[DIVINATION])
        .mana(P0, ManaType::Blue, 2)
        .battlefield(P0, &[SHABRAZ_THE_SKYSHARK, GRIZZLY_BEARS])
        .battlefield(P1, &[ELITE_VANGUARD])
        .library(P0, &[FOREST, FOREST])
        .build();
    let shabraz = on(&s, &SHABRAZ_THE_SKYSHARK);
    let human = s.find_on_battlefield(P1, &ELITE_VANGUARD).unwrap();
    let bears = on(&s, &GRIZZLY_BEARS);
    let i = ability_index(&s, shabraz, "Target Human");
    let flies = |id| {
        activate(
            &s,
            P0,
            shabraz,
            i,
            vec![Target::Object(id)],
            Payment::from_pool(),
        )
    };
    assert!(flies(bears).is_err());
    let flying = settle(&flies(human).unwrap());
    assert!(flying.has_keyword(human, Keyword::Flying));
    let s = settle(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert_eq!(counters(&s, shabraz), 2);
    assert_eq!(s.player(P0).life, 22);
}

/// Silvar, Devourer of the Free: sacrificing a Human grows it and makes it
/// indestructible this turn.
#[test]
fn silvar_eats_humans() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SILVAR_DEVOURER_OF_THE_FREE, ELITE_VANGUARD, GRIZZLY_BEARS],
        )
        .build();
    let silvar = on(&s, &SILVAR_DEVOURER_OF_THE_FREE);
    let i = ability_index(&s, silvar, "Sacrifice a Human");
    let eat = |card: &OracleId| {
        activate(
            &s,
            P0,
            silvar,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(on(&s, card))],
                ..Payment::default()
            },
        )
    };
    assert!(eat(&GRIZZLY_BEARS).is_err());
    let s = settle(&eat(&ELITE_VANGUARD).unwrap());
    assert_eq!(counters(&s, silvar), 1);
    assert!(s.has_keyword(silvar, Keyword::Indestructible));
    assert!(s.find_in_graveyard(P0, &ELITE_VANGUARD).is_some());
}

/// Tayam, Luminous Enigma: your other creatures enter with a vigilance
/// counter; three counters of any kinds from among your creatures (Tayam
/// included) return a cheap permanent card, one just milled if you like.
#[test]
fn tayam_trades_counters_for_a_permanent() {
    let s = all_colors(P0, 3)
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[TAYAM_LUMINOUS_ENIGMA])
        .counters(P0, &TAYAM_LUMINOUS_ENIGMA, CounterKind::PlusOnePlusOne, 2)
        .library(P0, &[HILL_GIANT, SOL_RING, LIGHTNING_BOLT, FOREST])
        .graveyard(P0, &[SAVANNAH_LIONS])
        .build();
    let tayam = on(&s, &TAYAM_LUMINOUS_ENIGMA);
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = on(&s, &GRIZZLY_BEARS);
    assert_eq!(named(&s, bears, "vigilance"), 1);
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    let i = ability_index(&s, tayam, "Mill three cards");
    let paying = |plus: u32| Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![
            (tayam, CounterKind::PlusOnePlusOne, plus),
            (bears, CounterKind::Named("vigilance".into()), 1),
        ])],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, tayam, i, vec![], paying(1)).is_err(),
        "three counters"
    );
    let s = activate(&s, P0, tayam, i, vec![], paying(2)).unwrap();
    assert_eq!((counters(&s, tayam), named(&s, bears, "vigilance")), (0, 0));
    let s = resolve_top(&s);
    let ring = s.find_in_graveyard(P0, &SOL_RING).expect("milled");
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards {
            candidates, min, ..
        },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending);
    };
    // Not the Hill Giant (mana value 4) or the Lightning Bolt.
    assert_eq!((candidates.len(), *min), (2, 1), "a must, not a may");
    let s = choose(&s, P0, vec![ring]);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Ukkima, Stalking Shadow: can't be blocked; leaving, it deals its power as
/// it last was to target player, and you gain that much.
#[test]
fn ukkima_drains_as_it_leaves() {
    let s = all_colors(P0, 2)
        .hand(P0, &[UNSUMMON])
        .battlefield(P0, &[UKKIMA_STALKING_SHADOW])
        .counters(P0, &UKKIMA_STALKING_SHADOW, CounterKind::PlusOnePlusOne, 3)
        .build();
    let ukkima = on(&s, &UKKIMA_STALKING_SHADOW);
    let s = cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(ukkima)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (25, 15));

    let s = Scenario::new()
        .step(turn::Step::DeclareAttackers)
        .battlefield(P0, &[UKKIMA_STALKING_SHADOW])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let ukkima = on(&s, &UKKIMA_STALKING_SHADOW);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[ukkima], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step == turn::Step::EndOfCombat
    });
    if s.pending.is_some() {
        let blocks = vec![BlockDeclaration {
            blocker: bears,
            attacker: ukkima,
        }];
        let action = GameAction::declare_blockers(P1, blocks).build();
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
}

/// Xyris, the Writhing Storm: no Snake for the first card an opponent draws
/// in their draw step, one for each other card, on any turn.
#[test]
fn xyris_punishes_extra_cards() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(turn::Step::Upkeep)
        .hand(P1, &[ANCESTRAL_RECALL])
        .battlefield(P1, &[ISLAND])
        .battlefield(P0, &[XYRIS_THE_WRITHING_STORM])
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| s.turn.step == turn::Step::Draw);
    assert!(s.stack.is_empty(), "the first card of their draw step");
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let s = cast(
        &s,
        P1,
        &ANCESTRAL_RECALL,
        vec![Target::Player(P1)],
        Payment::tap(&[island]),
    );
    let s = settle(&s);
    assert_eq!(tokens(&s, P0, "Snake").len(), 3);
}

/// Xyris: outside their draw step the first card counts too, and your own
/// cards don't; its combat damage draws that many for both.
#[test]
fn xyris_draws_for_both_players() {
    let s = Scenario::new()
        .step(turn::Step::DeclareAttackers)
        .battlefield(P0, &[XYRIS_THE_WRITHING_STORM])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = unblocked(&s, &[on(&s, &XYRIS_THE_WRITHING_STORM)]);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (3, 3));
    assert_eq!(tokens(&s, P0, "Snake").len(), 3);
}

/// Yannik, Scavenging Sentinel: exiles another creature of yours until it
/// leaves, and distributes the exiled creature's power in counters.
#[test]
fn yannik_scavenges_a_creature() {
    let s = all_colors(P0, 2)
        .hand(P0, &[YANNIK_SCAVENGING_SENTINEL, UNSUMMON])
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let (giant, bears) = (on(&s, &HILL_GIANT), on(&s, &GRIZZLY_BEARS));
    let cast_yannik = cast(
        &s,
        P0,
        &YANNIK_SCAVENGING_SENTINEL,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&cast_yannik);
    let yannik = on(&s, &YANNIK_SCAVENGING_SENTINEL);
    let s = settle(&s);
    // The partner trigger and this one: whichever asks first.
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        settle(&choose_targets(&s, P0, vec![Target::Player(P1)]))
    } else {
        s
    };
    let mut s = s;
    while !matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { .. },
            ..
        })
    ) {
        // Declines the search.
        s = settle(&option(&s, P1, 0));
    }
    let s = choose(&s, P0, vec![giant]);
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Hill Giant")
    );
    let mut s = s;
    while matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        s = settle(&option(&s, P1, 0));
    }
    // X is 3: one on Yannik itself, two on the Bears.
    let split = vec![
        Target::Object(yannik),
        Target::Object(bears),
        Target::Object(bears),
    ];
    let mut s = settle(&choose_targets(&s, P0, split));
    while matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        s = settle(&option(&s, P1, 0));
    }
    assert_eq!((counters(&s, yannik), counters(&s, bears)), (1, 2));
    let s = cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(yannik)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P0, &HILL_GIANT).is_some(),
        "it returns"
    );
}

/// Zaxara, the Exemplary: a spell with {X} makes a Hydra with X counters,
/// once however many {X} it has; without {X}, none; with X 0 it dies.
#[test]
fn zaxara_hatches_hydras_for_x_spells() {
    let s = all_colors(P0, 9)
        .hand(P0, &[BLAZE, BLAZE, LIGHTNING_BOLT, CRYPTIC_TRILOBITE])
        .battlefield(P0, &[ZAXARA_THE_EXEMPLARY])
        .build();
    let x_spell = |s: &GameState, card: &OracleId, x: u32, targets: Vec<Target>| {
        let id = s.find_in_hand(P0, card).unwrap();
        let payment = Payment::from_pool();
        settle(&act(
            s,
            GameAction::cast(P0, id)
                .x(x)
                .targets(targets)
                .payment(payment)
                .build(),
        ))
    };
    let hydras = |s: &GameState| -> Vec<u32> {
        tokens(s, P0, "Hydra")
            .iter()
            .map(|h| counters(s, *h))
            .collect()
    };
    let s = x_spell(&s, &BLAZE, 3, vec![Target::Player(P1)]);
    assert_eq!(hydras(&s), vec![3]);
    let s = x_spell(&s, &CRYPTIC_TRILOBITE, 2, vec![]);
    assert_eq!(hydras(&s), vec![3, 2]);
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(hydras(&s).len(), 2);
    let s = x_spell(&s, &BLAZE, 0, vec![Target::Player(P1)]);
    assert_eq!(hydras(&s).len(), 2, "a 0/0 dies");

    // {T}: two mana of one color.
    let zaxara = on(&s, &ZAXARA_THE_EXEMPLARY);
    let i = s
        .ability_list(zaxara)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let before = s.player(P0).mana_pool.total();
    let action = GameAction::activate(P0, zaxara, i)
        .mana_choice(ManaType::Black)
        .build();
    let s = act(&s, action);
    assert_eq!(s.player(P0).mana_pool.total(), before + 2);
}

/// Kathril: a creature card with hexproof from white and one with hexproof
/// from black give a counter of each variant (702.11d-e), and none of
/// hexproof itself.
#[test]
fn kathril_tells_hexproof_variants_apart() {
    let s = all_colors(P0, 2)
        .hand(P0, &[KATHRIL_ASPECT_WARPER])
        .graveyard(P0, &[KNIGHT_OF_MALICE, GARRUKS_HARBINGER])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KATHRIL_ASPECT_WARPER,
        vec![],
        Payment::from_pool(),
    ));
    let kathril = on(&s, &KATHRIL_ASPECT_WARPER);
    let s = settle(&s);
    // Knight of Malice has first strike too.
    assert!(s.pending.is_none(), "Kathril is the only creature");
    for (counter, n) in [
        ("first strike", 1),
        ("hexproof", 0),
        ("hexproof from white", 1),
        ("hexproof from black", 1),
        ("hexproof from red", 0),
    ] {
        assert_eq!(named(&s, kathril, counter), n, "{counter}");
    }
    assert_eq!(counters(&s, kathril), 3);
}

/// Gavi, Nest Warden: the first card cycled each turn may be cycled for {0},
/// not the second; the second card drawn each turn makes a Dinosaur Cat.
#[test]
fn gavi_cycles_the_first_card_for_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[GAVI_NEST_WARDEN])
        .hand(P0, &[LONELY_SANDBAR, LONELY_SANDBAR])
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .build();
    let cards = [s.player(P0).hand[0], s.player(P0).hand[1]];
    let i = ability_index(&s, cards[0], "cycling");
    let free = || Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::default()
    };
    let s = settle(&activate(&s, P0, cards[0], i, vec![], free()).unwrap());
    assert!(tokens(&s, P0, "Dinosaur Cat").is_empty(), "the first card");
    assert!(activate(&s, P0, cards[1], i, vec![], free()).is_err());
    let s = settle(&activate(&s, P0, cards[1], i, vec![], Payment::from_pool()).unwrap());
    let cats = tokens(&s, P0, "Dinosaur Cat");
    assert_eq!(cats.len(), 1);
    assert_eq!((s.power(cats[0]), s.toughness(cats[0])), (Some(2), Some(2)));
    for (color, held) in [
        (Color::Red, true),
        (Color::White, true),
        (Color::Green, false),
    ] {
        let of_it = s.objects_matching(&ObjectFilter::permanent().color(color), P0, None);
        assert_eq!(of_it.contains(&cats[0]), held, "{color:?}");
    }
}

/// Akim: the token a copy of a permanent spell becomes isn't created
/// (111.13).
#[test]
fn akim_ignores_a_copied_permanent_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[AKIM_THE_SOARING_WIND, LITHOFORM_ENGINE])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let engine = on(&s, &LITHOFORM_ENGINE);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = s.stack[0].source_object();
    let i = ability_index(&s, engine, "permanent spell");
    let s = activate(
        &s,
        P0,
        engine,
        i,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = settle(&s);
    assert_eq!(tokens(&s, P0, "Grizzly Bears").len(), 1);
    assert!(tokens(&s, P0, "Bird").is_empty());
}

/// The card, as its owner may cast a commander from the command zone
/// (903.8).
fn castable_from_command(card: CardDefinition) -> CardDefinition {
    card.with_ability(Ability::may_cast_this_from(FilterZone::Command))
}

fn in_command_zone(s: &GameState, name: &str) -> ObjectId {
    s.objects
        .values()
        .find(|o| o.card.name == name && s.card_in_command_zone(o.id))
        .unwrap()
        .id
}

/// Jirina: a Human Soldier for each commander cast from the command zone
/// this game, this casting of Jirina among them, and Humans other than it
/// get +2/+0 (`with_commanders`: as if every card were a commander).
#[test]
fn jirina_counts_the_commanders_cast_from_the_command_zone() {
    let jirina = castable_from_command(with_commanders(&JIRINA_KUDRO));
    let bears = castable_from_command(registry::card(&GRIZZLY_BEARS).unwrap());
    let s = all_colors(P0, 3)
        .card_in_command_zone(P0, jirina)
        .mana(P0, ManaType::Green, 5)
        .card_in_command_zone(P0, bears)
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    // One from the hand doesn't count; one from the command zone does.
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = in_command_zone(&s, "Grizzly Bears");
    let s = settle(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    let card = in_command_zone(&s, "Jirina Kudro");
    let s = settle(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let soldiers = tokens(&s, P0, "Human Soldier");
    assert_eq!(soldiers.len(), 2);
    for one in soldiers {
        assert_eq!((s.power(one), s.toughness(one)), (Some(3), Some(1)));
    }
    let jirina = s.find_on_battlefield_named(P0, "Jirina Kudro").unwrap();
    assert_eq!((s.power(jirina), s.toughness(jirina)), (Some(3), Some(3)));
}

/// Jirina's ruling: put onto the battlefield or cast from elsewhere, it
/// counts only what was cast from the command zone; and with no commanders
/// (903.3) that's nothing.
#[test]
fn jirina_makes_nothing_without_commanders() {
    for card in [
        with_commanders(&JIRINA_KUDRO),
        registry::card(&JIRINA_KUDRO).unwrap(),
    ] {
        let s = all_colors(P0, 1)
            .mana(P0, ManaType::White, 1)
            .card_in_hand(P0, card)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .build();
        let card = s.find_in_hand_named(P0, "Jirina Kudro").unwrap();
        let s = settle(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        assert!(s.find_on_battlefield_named(P0, "Jirina Kudro").is_some());
        assert!(tokens(&s, P0, "Human Soldier").is_empty());
    }
    let real = castable_from_command(registry::card(&JIRINA_KUDRO).unwrap());
    let s = all_colors(P0, 1).card_in_command_zone(P0, real).build();
    let s = settle(
        &cast_from(
            &s,
            P0,
            in_command_zone(&s, "Jirina Kudro"),
            vec![],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &JIRINA_KUDRO).is_some());
    assert!(tokens(&s, P0, "Human Soldier").is_empty());
}

/// Otrimi, connecting, returns a creature card with mutate.
#[test]
fn otrimi_returns_a_card_with_mutate() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OTRIMI_THE_EVER_PLAYFUL])
        .graveyard(P0, &[CUBWARDEN, SERRA_ANGEL])
        .build();
    let otrimi = bf(&s, P0, &OTRIMI_THE_EVER_PLAYFUL);
    let s = advance_until(&attack(&s, P0, &[otrimi], P1), |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.player(P1).life, 14);
    let action = |card: &OracleId| GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(s.find_in_graveyard(P0, card).unwrap())],
    };
    assert!(apply(&s, action(&SERRA_ANGEL), &ApplyFlags::NONE).is_err());
    let s = resolve_stack(&act(&s, action(&CUBWARDEN)));
    assert!(s.find_in_hand(P0, &CUBWARDEN).is_some());
}

/// Its ruling: dealt lethal damage as it connects, Otrimi, or a card with
/// mutate merged with it, can be the target.
#[test]
fn otrimi_can_return_a_card_it_was_merged_with() {
    let mut s = plenty(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[OTRIMI_THE_EVER_PLAYFUL])
            .hand(P0, &[SEA_DASHER_OCTOPUS])
            .battlefield(P1, &[LLANOWAR_ELVES]),
        P0,
    )
    .build();
    let otrimi = bf(&s, P0, &OTRIMI_THE_EVER_PLAYFUL);
    s.object_mut(otrimi).unwrap().damage = 5;
    let s = attack(&s, P0, &[otrimi], P1);
    let s = mutate(&s, P0, &SEA_DASHER_OCTOPUS, otrimi, false);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, bf(&s, P1, &LLANOWAR_ELVES), otrimi);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.player(P1).life, 15, "5 of 6 trample over");
    for card in [&OTRIMI_THE_EVER_PLAYFUL, &SEA_DASHER_OCTOPUS] {
        let id = s.find_in_graveyard(P0, card).unwrap();
        choose_targets(&s, P0, vec![Target::Object(id)]);
    }
}
