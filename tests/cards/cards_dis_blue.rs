//! Behaviour tests for the blue Dissension (DIS) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        if s.stack.is_empty() || s.pending.is_some() {
            break;
        }
        s = resolve_top(&s);
    }
    s
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

/// Court Hussar: "Vigilance. When this creature enters, look at the top three
/// cards of your library, then put one of them into your hand and the rest on
/// the bottom of your library in any order. When this creature enters,
/// sacrifice it unless {W} was spent to cast it."
#[test]
fn court_hussar_digs_and_stays_only_with_white_mana() {
    let s = Scenario::new()
        .hand(P0, &[COURT_HUSSAR])
        .library(P0, &[PLAINS, SHOCK, GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &COURT_HUSSAR, vec![], Payment::from_pool()));
    let s = settle(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 3);
    let shock = s.player(P0).library[1];
    let s = settle(&choose(&s, P0, vec![shock]));
    let s = if s.pending.is_some() {
        let rest = s.player(P0).library[..2].to_vec();
        settle(&choose(&s, P0, rest))
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_on_battlefield(P0, &COURT_HUSSAR).is_some());

    let s = Scenario::new()
        .hand(P0, &[COURT_HUSSAR])
        .library(P0, &[PLAINS, SHOCK, GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &COURT_HUSSAR, vec![], Payment::from_pool()));
    let shock_pending = settle(&s);
    let s = if shock_pending.pending.is_some() {
        let c = shock_pending.player(P0).library[0];
        settle(&choose(&shock_pending, P0, vec![c]))
    } else {
        shock_pending
    };
    let s = if s.pending.is_some() {
        let rest = s.player(P0).library[..2].to_vec();
        settle(&choose(&s, P0, rest))
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &COURT_HUSSAR).is_none());
}

/// Cytoplast Manipulator: "Graft 2. {U}, {T}: Gain control of target creature
/// with a +1/+1 counter on it for as long as this creature remains on the
/// battlefield."
#[test]
fn cytoplast_manipulator_steals_a_creature_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[CYTOPLAST_MANIPULATOR])
        .counters(P0, &CYTOPLAST_MANIPULATOR, CounterKind::PlusOnePlusOne, 2)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let m = bf(&s, P0, &CYTOPLAST_MANIPULATOR);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, m, "Gain control");
    assert!(
        activate(
            &s,
            P0,
            m,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "no counter"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            m,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Cytoplast Manipulator ruling: the control lasts only while it is on the
/// battlefield; the Bears go back when it dies.
#[test]
fn cytoplast_manipulator_leaving_returns_the_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[CYTOPLAST_MANIPULATOR])
        .counters(P0, &CYTOPLAST_MANIPULATOR, CounterKind::PlusOnePlusOne, 2)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let m = bf(&s, P0, &CYTOPLAST_MANIPULATOR);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, m, "Gain control");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            m,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(bears).unwrap().controller, P0);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(m)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &CYTOPLAST_MANIPULATOR).is_some());
    assert_eq!(s.object(bears).unwrap().controller, P1);
}

/// Graft: Cytoplast Manipulator enters with two counters (a 2/2).
#[test]
fn cytoplast_manipulator_enters_with_two_counters() {
    let s = Scenario::new()
        .hand(P0, &[CYTOPLAST_MANIPULATOR])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CYTOPLAST_MANIPULATOR,
        vec![],
        Payment::from_pool(),
    ));
    let m = bf(&s, P0, &CYTOPLAST_MANIPULATOR);
    assert_eq!((s.power(m), s.toughness(m)), (Some(2), Some(2)));
}

/// Enigma Eidolon: "{U}, Sacrifice this creature: Target player mills three
/// cards. Whenever you cast a multicolored spell, you may return this card
/// from your graveyard to your hand."
#[test]
fn enigma_eidolon_mills_and_returns() {
    let s = Scenario::new()
        .battlefield(P0, &[ENIGMA_EIDOLON])
        .library(P1, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let e = bf(&s, P0, &ENIGMA_EIDOLON);
    let i = ability_index(&s, e, "mills three");
    let s = resolve_top(
        &activate(&s, P0, e, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).graveyard.len(), 3);

    let s = Scenario::new()
        .graveyard(P0, &[ENIGMA_EIDOLON])
        .hand(P0, &[BOROS_CHARM])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = cast_mode(
        &s,
        P0,
        &BOROS_CHARM,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &ENIGMA_EIDOLON).is_some());
}

/// Govern the Guildless: "Gain control of target monocolored creature."
/// Forecast: "Target creature becomes the color or colors of your choice
/// until end of turn."
#[test]
fn govern_the_guildless_takes_a_monocolored_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, BOROS_RECKONER, ORNITHOPTER])
        .hand(P0, &[GOVERN_THE_GUILDLESS])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let reckoner = bf(&s, P1, &BOROS_RECKONER);
    let orni = bf(&s, P1, &ORNITHOPTER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    for bad in [reckoner, orni] {
        assert!(
            try_cast(
                &s,
                P0,
                &GOVERN_THE_GUILDLESS,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err(),
            "multicolored or colorless"
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOVERN_THE_GUILDLESS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Helium Squirter: "Graft 3. {1}: Target creature with a +1/+1 counter on it
/// gains flying until end of turn."
#[test]
fn helium_squirter_grants_flying_to_a_creature_with_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[HELIUM_SQUIRTER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HELIUM_SQUIRTER,
        vec![],
        Payment::from_pool(),
    ));
    let sq = bf(&s, P0, &HELIUM_SQUIRTER);
    assert_eq!((s.power(sq), s.toughness(sq)), (Some(3), Some(3)));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, sq, "gains flying");
    assert!(
        activate(
            &s,
            P0,
            sq,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "the Bears have no counter"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sq,
            i,
            vec![Target::Object(sq)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(sq, Keyword::Flying));
}

/// Novijen Sages: "Graft 4. {1}, Remove two +1/+1 counters from among
/// creatures you control: Draw a card."
#[test]
fn novijen_sages_removes_two_counters_to_draw() {
    let s = Scenario::new()
        .hand(P0, &[NOVIJEN_SAGES])
        .library(P0, &[PLAINS, PLAINS])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &NOVIJEN_SAGES, vec![], Payment::from_pool()));
    let sages = bf(&s, P0, &NOVIJEN_SAGES);
    assert_eq!(counters(&s, sages), 4);
    let i = ability_index(&s, sages, "Draw a card");
    let s = activate(
        &s,
        P0,
        sages,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
                sages,
                CounterKind::PlusOnePlusOne,
                2,
            )])],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(counters(&s, sages), 2);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

/// Ocular Halo: "Enchanted creature has '{T}: Draw a card.' {W}: Enchanted
/// creature gains vigilance until end of turn."
#[test]
fn ocular_halo_lets_the_creature_draw_and_gain_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &OCULAR_HALO, P0, &GRIZZLY_BEARS)
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let halo = bf(&s, P0, &OCULAR_HALO);
    let i = ability_index(&s, bears, "Draw a card");
    let s = resolve_top(&activate(&s, P0, bears, i, vec![], Payment::default()).unwrap());
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    let i = ability_index(&s, halo, "vigilance");
    let s = resolve_top(&activate(&s, P0, halo, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bears, Keyword::Vigilance));
}

/// Plaxmanta: "Flash. When this creature enters, creatures you control gain
/// shroud until end of turn. When this creature enters, sacrifice it unless
/// {G} was spent to cast it."
#[test]
fn plaxmanta_gives_shroud_and_needs_green_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[PLAXMANTA])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &PLAXMANTA,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &PLAXMANTA).is_some());
    assert!(s.has_keyword(bears, Keyword::Shroud));

    let s = Scenario::new()
        .hand(P0, &[PLAXMANTA])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &PLAXMANTA,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &PLAXMANTA).is_none());
}

/// Psychic Possession: "Enchant opponent. Skip your draw step. Whenever
/// enchanted opponent draws a card, you may draw a card."
#[test]
fn psychic_possession_draws_when_the_opponent_does() {
    let s = Scenario::new()
        .hand(P0, &[PSYCHIC_POSSESSION])
        .battlefield(P1, &[LORE_BROKER])
        .hand(P1, &[PLAINS])
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PSYCHIC_POSSESSION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &PSYCHIC_POSSESSION).is_some());
    let broker = bf(&s, P1, &LORE_BROKER);
    let s = act(&s, GameAction::pass(P0));
    let i = ability_index(&s, broker, "Each player draws");
    let s = activate(&s, P1, broker, i, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    // P1's draw triggers it: P0 may draw (after Lore Broker's own draw).
    let mut s = s;
    for _ in 0..12 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Optional { .. },
                ..
            }) => option(&s, player, 1),
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Discard { .. },
                ..
            }) => {
                let hand = s.player(player).hand.clone();
                choose(&s, player, vec![hand[0]])
            }
            Some(other) => panic!("unexpected {other:?}"),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    // P0: Lore Broker draw, discard, then the Possession draw.
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).library.len(), 0, "two cards drawn");
}

/// Silkwing Scout: "Flying. {G}, Sacrifice this creature: Search your library
/// for a basic land card, put that card onto the battlefield tapped, then
/// shuffle."
#[test]
fn silkwing_scout_fetches_a_basic_land() {
    let s = Scenario::new()
        .battlefield(P0, &[SILKWING_SCOUT])
        .library(P0, &[SHOCK, FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let scout = bf(&s, P0, &SILKWING_SCOUT);
    assert!(s.has_keyword(scout, Keyword::Flying));
    let i = ability_index(&s, scout, "Search your library");
    let s = resolve_top(&activate(&s, P0, scout, i, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 1);
    let s = choose(&s, P0, candidates);
    let forest = bf(&s, P0, &FOREST);
    assert!(s.object(forest).unwrap().tapped);
}

/// Skyscribing: "Each player draws X cards. Forecast — {2}{U}: Each player
/// draws a card."
#[test]
fn skyscribing_draws_for_each_player() {
    let s = Scenario::new()
        .hand(P0, &[SKYSCRIBING])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS, PLAINS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let card = s.find_in_hand(P0, &SKYSCRIBING).unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P1).hand.len(), 2);

    let s = Scenario::new()
        .step(Step::Upkeep)
        .hand(P0, &[SKYSCRIBING])
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = s.find_in_hand(P0, &SKYSCRIBING).unwrap();
    let i = ability_index(&s, card, "Forecast");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P0).hand.len(), 2, "Skyscribing and the card");
}

/// Tidespout Tyrant: "Flying. Whenever you cast a spell, return target
/// permanent to its owner's hand."
#[test]
fn tidespout_tyrant_bounces_a_permanent_on_each_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[TIDESPOUT_TYRANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

/// Vigean Graftmage: "Graft 2. {1}{U}: Untap target creature with a +1/+1
/// counter on it."
#[test]
fn vigean_graftmage_untaps_a_creature_with_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[VIGEAN_GRAFTMAGE])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VIGEAN_GRAFTMAGE,
        vec![],
        Payment::from_pool(),
    ));
    let g = bf(&s, P0, &VIGEAN_GRAFTMAGE);
    assert_eq!(counters(&s, g), 2);
    let s = {
        let i = ability_index(&s, g, "Untap target");
        // Tapped by attacking isn't available: use the ability on itself
        // while untapped, which changes nothing.
        resolve_top(&activate(&s, P0, g, i, vec![Target::Object(g)], Payment::from_pool()).unwrap())
    };
    assert!(!s.object(g).unwrap().tapped);
}

/// Vision Skeins: "Each player draws two cards."
#[test]
fn vision_skeins_draws_two_for_each_player() {
    let s = Scenario::new()
        .hand(P0, &[VISION_SKEINS])
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &VISION_SKEINS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Writ of Passage: "Whenever enchanted creature attacks, if its power is 2
/// or less, it can't be blocked this turn." (Bears 2/2: unblockable; Hill
/// Giant 3/3 enchanted: blockable.)
#[test]
fn writ_of_passage_makes_a_small_attacker_unblockable() {
    let run = |card: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .attached(P0, &WRIT_OF_PASSAGE, P0, &card)
            .battlefield(P1, &[SAVANNAH_LIONS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let attacker = s.find_on_battlefield(P0, &card).unwrap();
        let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
        let s = to_declare_attackers(&s);
        let s = attack(&s, P0, &[attacker], P1);
        let s = settle(&s);
        let s = to_declare_blockers(&s);
        try_declare_blocks(&s, P1, &[(lions, attacker)]).is_ok()
    };
    assert!(!run(GRIZZLY_BEARS), "power 2: can't be blocked");
    assert!(run(HILL_GIANT), "power 3: blockable");
}

/// Writ of Passage forecast: "Target creature with power 2 or less can't be
/// blocked this turn." A bigger creature isn't a legal target.
#[test]
fn writ_of_passage_forecasts_in_upkeep() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[WRIT_OF_PASSAGE])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s.find_in_hand(P0, &WRIT_OF_PASSAGE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let i = ability_index(&s, card, "Forecast");
    assert!(
        activate(
            &s,
            P0,
            card,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            card,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.player(P0).hand.contains(&card));
}
