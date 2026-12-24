//! Behaviour tests for the black Ravnica: City of Guilds (RAV) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Darkblast: "Target creature gets -1/-1 until end of turn."
#[test]
fn darkblast_shrinks_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[DARKBLAST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DARKBLAST,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(1));
    assert_eq!(s.toughness(bears), Some(1));
}

/// Darkblast: "Dredge 3". Rulings: dredge replaces any draw, here the draw
/// step's; it can't be used with fewer than three cards in the library.
#[test]
fn darkblast_dredges_instead_of_the_draw() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .graveyard(P0, &[DARKBLAST])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .build();
    let s = act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1));
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &DARKBLAST).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// Darkblast: "You can't attempt to use a dredge ability if you don't have
/// enough cards in your library."
#[test]
fn darkblast_needs_three_cards_in_the_library() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .graveyard(P0, &[DARKBLAST])
        .library(P0, &[FOREST, FOREST])
        .build();
    let s = act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1));
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &DARKBLAST).is_none());
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn sacrificing(id: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    }
}

/// Blood Funnel: "Noncreature spells you cast cost {2} less to cast. Whenever
/// you cast a noncreature spell, counter that spell unless you sacrifice a
/// creature."
#[test]
fn blood_funnel_discounts_noncreature_spells_and_taxes_a_creature() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[BLOOD_FUNNEL, GRIZZLY_BEARS])
            .hand(P0, &[SHATTER, GRIZZLY_BEARS])
            .battlefield(P1, &[SOL_RING])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    // Shatter ({1}{R}) costs just {R}.
    let c = cast(
        &s,
        P0,
        &SHATTER,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    );
    // Declining the sacrifice counters it.
    let declined = settle(&choose(&resolve_top(&c), P0, vec![]));
    assert!(
        declined.find_on_battlefield(P1, &SOL_RING).is_some(),
        "countered"
    );
    assert!(declined.find_in_graveyard(P0, &SHATTER).is_some());
    // Sacrificing a creature lets it resolve.
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let paid = settle(&choose(&resolve_top(&c), P0, vec![bears]));
    assert!(paid.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(paid.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Blood Funnel doesn't touch creature spells.
#[test]
fn blood_funnel_ignores_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOOD_FUNNEL])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let c = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(c.stack.len(), 1, "no trigger");
}

/// Brainspoil: "Destroy target creature that isn't enchanted. It can't be
/// regenerated. Transmute {1}{B}{B}."
#[test]
fn brainspoil_destroys_an_unenchanted_creature_without_regeneration() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS])
        .attached(P1, &CLINGING_DARKNESS, P1, &SAVANNAH_LIONS)
        .hand(P0, &[BRAINSPOIL])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BRAINSPOIL,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "enchanted"
    );
    let c = resolve_top(&cast(
        &s,
        P0,
        &BRAINSPOIL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Brainspoil's transmute: discard it to find a card with mana value 5.
#[test]
fn brainspoil_transmutes_for_a_five_drop() {
    let s = Scenario::new()
        .hand(P0, &[BRAINSPOIL])
        .library(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let card = s.find_in_hand(P0, &BRAINSPOIL).unwrap();
    let i = ability_index(&s, card, "Transmute");
    let c = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let angel = find_in_library(&c, P0, &SERRA_ANGEL).unwrap();
    let c = choose(&c, P0, vec![angel]);
    assert!(c.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(c.find_in_graveyard(P0, &BRAINSPOIL).is_some());
}

/// Carrion Howler: "Pay 1 life: This creature gets +2/-1 until end of turn."
#[test]
fn carrion_howler_trades_life_for_power() {
    let s = Scenario::new().battlefield(P0, &[CARRION_HOWLER]).build();
    let howler = s.find_on_battlefield(P0, &CARRION_HOWLER).unwrap();
    let i = ability_index(&s, howler, "Pay 1 life");
    let c = resolve_top(&activate(&s, P0, howler, i, vec![], Payment::default()).unwrap());
    assert_eq!((c.power(howler), c.toughness(howler)), (Some(4), Some(1)));
    assert_eq!(c.player(P0).life, 19);
    // Twice makes it 6/0: it dies.
    let c = resolve_top(&activate(&c, P0, howler, i, vec![], Payment::default()).unwrap());
    let c = act(&c, GameAction::pass(P0));
    assert!(c.find_on_battlefield(P0, &CARRION_HOWLER).is_none());
}

/// Clinging Darkness: "Enchanted creature gets -4/-1."
#[test]
fn clinging_darkness_shrinks_the_enchanted_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &CLINGING_DARKNESS, P1, &HILL_GIANT)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(-1), Some(2)));
}

/// Dimir House Guard: "Fear. Sacrifice a creature: Regenerate this creature.
/// Transmute."
#[test]
fn dimir_house_guard_regenerates_by_sacrificing_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[DIMIR_HOUSE_GUARD, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let guard = s.find_on_battlefield(P0, &DIMIR_HOUSE_GUARD).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(guard, Keyword::Fear));
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(guard)],
        Payment::from_pool(),
    );
    let i = ability_index(&bolt, guard, "Regenerate");
    let c = resolve_top(&activate(&bolt, P0, guard, i, vec![], sacrificing(bears)).unwrap());
    let c = settle(&resolve_top(&c));
    assert!(c.find_on_battlefield(P0, &DIMIR_HOUSE_GUARD).is_some());
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Dimir House Guard has fear: only artifact and black creatures block it.
#[test]
fn dimir_house_guard_is_blocked_only_by_artifact_or_black_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[DIMIR_HOUSE_GUARD])
        .battlefield(P1, &[GRIZZLY_BEARS, MYR_SIRE])
        .build();
    let guard = s.find_on_battlefield(P0, &DIMIR_HOUSE_GUARD).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let sire = s.find_on_battlefield(P1, &MYR_SIRE).unwrap();
    let a = attack(&to_declare_attackers(&s), P0, &[guard], P1);
    let b = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&b, P1, &[(bears, guard)]).is_err());
    assert!(try_declare_blocks(&b, P1, &[(sire, guard)]).is_ok());
}

/// Dimir Machinations: "Look at the top three cards of target player's library.
/// Exile any number of those cards, then put the rest back in any order."
#[test]
fn dimir_machinations_exiles_some_and_reorders_the_rest() {
    let build = || {
        Scenario::new()
            .hand(P0, &[DIMIR_MACHINATIONS])
            .library(P1, &[ISLAND, FOREST, SOL_RING, MOUNTAIN, SWAMP])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &DIMIR_MACHINATIONS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let top: Vec<ObjectId> = c.player(P1).library.iter().take(3).copied().collect();
    let c = choose(&c, P0, vec![top[0], top[1]]);
    let c = settle(&c);
    assert_eq!(c.exile.len(), 2);
    assert_eq!(c.player(P1).library.len(), 3);
    // Exiling none: all three go back in an order P0 chooses.
    let s = build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &DIMIR_MACHINATIONS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let c = choose(&c, P0, vec![]);
    let cards = match c.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => cards,
        other => panic!("expected an order prompt, got {other:?}"),
    };
    assert_eq!(cards.len(), 3);
    let mut reversed = cards.clone();
    reversed.reverse();
    let c = settle(&choose(&c, P0, reversed));
    assert_eq!(c.player(P1).library.len(), 5);
    assert!(c.exile.is_empty());
}

/// Disembowel: "Destroy target creature with mana value X."
#[test]
fn disembowel_needs_the_right_mana_value() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[DISEMBOWEL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &DISEMBOWEL).unwrap();
    let with_x = |x: u32| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(bears)])
                .payment(Payment::from_pool())
                .x(x)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(with_x(3).is_err(), "Grizzly Bears has mana value 2");
    let c = resolve_top(&with_x(2).unwrap());
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Empty the Catacombs: "Each player returns all creature cards from their
/// graveyard to their hand."
#[test]
fn empty_the_catacombs_returns_both_graveyards_creatures() {
    let s = Scenario::new()
        .hand(P0, &[EMPTY_THE_CATACOMBS])
        .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
        .graveyard(P1, &[HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &EMPTY_THE_CATACOMBS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(c.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(c.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(c.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert!(c.find_in_graveyard(P0, &SHOCK).is_some(), "not a creature");
}

/// Golgari Thug: "When this creature dies, put target creature card from your
/// graveyard on top of your library."
#[test]
fn golgari_thug_puts_a_creature_card_on_top_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLGARI_THUG])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND, FOREST])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let thug = s.find_on_battlefield(P0, &GOLGARI_THUG).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(thug)],
        Payment::from_pool(),
    ));
    let c = settle(&choose_targets(&c, P0, vec![Target::Object(bears)]));
    let top = c.player(P0).library[0];
    assert_eq!(
        c.object(top).unwrap().card.oracle_id,
        Some(GRIZZLY_BEARS.clone())
    );
}

/// Golgari Thug: "Dredge 4."
#[test]
fn golgari_thug_dredges() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .graveyard(P0, &[GOLGARI_THUG])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .build();
    let s = act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1));
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &GOLGARI_THUG).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Helldozer: "{B}{B}{B}, {T}: Destroy target land. If that land was nonbasic,
/// untap this creature."
#[test]
fn helldozer_untaps_after_destroying_a_nonbasic_land() {
    let build = |land: OracleId| {
        Scenario::new()
            .battlefield(P0, &[HELLDOZER])
            .battlefield(P1, &[land])
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let s = build(FOREST);
    let dozer = s.find_on_battlefield(P0, &HELLDOZER).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let i = ability_index(&s, dozer, "Destroy target land");
    let c = settle(
        &activate(
            &s,
            P0,
            dozer,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(c.find_on_battlefield(P1, &FOREST).is_none());
    assert!(
        c.object(dozer).unwrap().tapped,
        "a basic land: stays tapped"
    );
    let s = build(GOLGARI_GUILDGATE);
    let dozer = s.find_on_battlefield(P0, &HELLDOZER).unwrap();
    let gate = s.find_on_battlefield(P1, &GOLGARI_GUILDGATE).unwrap();
    let c = settle(
        &activate(
            &s,
            P0,
            dozer,
            i,
            vec![Target::Object(gate)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(c.find_on_battlefield(P1, &GOLGARI_GUILDGATE).is_none());
    assert!(!c.object(dozer).unwrap().tapped, "nonbasic: untapped");
}

/// Hex: "Destroy six target creatures." You must target six different
/// creatures; it can't be cast without six.
#[test]
fn hex_destroys_exactly_six_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS; 6])
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[HEX])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    assert_eq!(bears.len(), 6);
    let five: Vec<Target> = bears[..5].iter().map(|b| Target::Object(*b)).collect();
    assert!(try_cast(&s, P0, &HEX, five, Payment::from_pool()).is_err());
    let six: Vec<Target> = bears.iter().map(|b| Target::Object(*b)).collect();
    let c = settle(&resolve_top(&cast(&s, P0, &HEX, six, Payment::from_pool())));
    assert!(c.find_all_on_battlefield(P1, &GRIZZLY_BEARS).is_empty());
    assert!(c.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Hunted Horror: "Trample. When this creature enters, target opponent creates
/// two 3/3 green Centaur creature tokens with protection from black."
#[test]
fn hunted_horror_gives_the_opponent_two_centaurs() {
    let s = Scenario::new()
        .hand(P0, &[HUNTED_HORROR])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 5)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let c = resolve_top(&cast(&s, P0, &HUNTED_HORROR, vec![], Payment::from_pool()));
    let horror = c.find_on_battlefield(P0, &HUNTED_HORROR).unwrap();
    assert!(c.has_keyword(horror, Keyword::Trample));
    assert_eq!((c.power(horror), c.toughness(horror)), (Some(7), Some(7)));
    let c = settle(&choose_targets(&c, P0, vec![Target::Player(P1)]));
    let centaurs: Vec<ObjectId> = c
        .battlefield
        .iter()
        .copied()
        .filter(|id| {
            c.object(*id).unwrap().controller == P1 && c.object(*id).unwrap().card.is_token
        })
        .collect();
    assert_eq!(centaurs.len(), 2);
    assert_eq!(
        (c.power(centaurs[0]), c.toughness(centaurs[0])),
        (Some(3), Some(3))
    );
    // Protection from black: Murder can't target it.
    assert!(
        try_cast(
            &c,
            P0,
            &MURDER,
            vec![Target::Object(centaurs[0])],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Infectious Host: "When this creature dies, target player loses 2 life."
#[test]
fn infectious_host_drains_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[INFECTIOUS_HOST])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let host = s.find_on_battlefield(P0, &INFECTIOUS_HOST).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(host)],
        Payment::from_pool(),
    ));
    let c = settle(&choose_targets(&c, P0, vec![Target::Player(P1)]));
    assert_eq!(c.player(P1).life, 18);
}

/// Keening Banshee: "Flying. When this creature enters, target creature gets
/// -2/-2 until end of turn."
#[test]
fn keening_banshee_shrinks_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[KEENING_BANSHEE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &KEENING_BANSHEE,
        vec![],
        Payment::from_pool(),
    ));
    let banshee = c.find_on_battlefield(P0, &KEENING_BANSHEE).unwrap();
    assert!(c.has_keyword(banshee, Keyword::Flying));
    let c = settle(&choose_targets(&c, P0, vec![Target::Object(bears)]));
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Moonlight Bargain: "Look at the top five cards of your library. For each
/// card, put that card into your graveyard unless you pay 2 life. Then put the
/// rest into your hand."
#[test]
fn moonlight_bargain_pays_life_per_card_kept() {
    let s = Scenario::new()
        .hand(P0, &[MOONLIGHT_BARGAIN])
        .library(P0, &[ISLAND, FOREST, SOL_RING, MOUNTAIN, SWAMP, SHOCK])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let mut c = resolve_top(&cast(
        &s,
        P0,
        &MOONLIGHT_BARGAIN,
        vec![],
        Payment::from_pool(),
    ));
    // Pay for the first two cards, decline the other three.
    for i in 0..5 {
        c = pay(
            &c,
            P0,
            if i < 2 {
                Some(Payment::default())
            } else {
                None
            },
        );
    }
    let c = settle(&c);
    assert_eq!(c.player(P0).life, 16);
    assert_eq!(c.player(P0).hand.len(), 2);
    assert_eq!(
        c.player(P0).graveyard.len(),
        4,
        "three milled and Moonlight Bargain"
    );
    assert_eq!(c.player(P0).library.len(), 1);
}

/// Mortipede: "{2}{G}: All creatures able to block this creature this turn do
/// so."
#[test]
fn mortipede_forces_every_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[MORTIPEDE, FOREST, FOREST, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let pede = s.find_on_battlefield(P0, &MORTIPEDE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let i = ability_index(&s, pede, "All creatures able to block");
    let c = resolve_top(&activate(&s, P0, pede, i, vec![], Payment::tap(&forests)).unwrap());
    let a = attack(&to_declare_attackers(&c), P0, &[pede], P1);
    let b = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&b, P1, &[(bears, pede)]).is_err());
    assert!(try_declare_blocks(&b, P1, &[]).is_err());
    assert!(try_declare_blocks(&b, P1, &[(bears, pede), (giant, pede)]).is_ok());
}

/// Necromantic Thirst: "Enchant creature. Whenever enchanted creature deals
/// combat damage to a player, you may return target creature card from your
/// graveyard to your hand."
#[test]
fn necromantic_thirst_returns_a_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &NECROMANTIC_THIRST, P0, &GRIZZLY_BEARS)
        .graveyard(P0, &[HILL_GIANT])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let a = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let t = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let t = resolve_top(&choose_targets(&t, P0, vec![Target::Object(giant)]));
    let yes = option(&t, P0, 1);
    assert!(yes.find_in_hand(P0, &HILL_GIANT).is_some());
    let no = option(&t, P0, 0);
    assert!(no.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

/// Necroplasm: "At the beginning of your upkeep, put a +1/+1 counter on this
/// creature. At the beginning of your end step, destroy each creature with mana
/// value equal to the number of +1/+1 counters on this creature."
#[test]
fn necroplasm_grows_and_then_destroys_matching_mana_values() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[NECROPLASM, SAVANNAH_LIONS, GRIZZLY_BEARS])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let necro = s.find_on_battlefield(P0, &NECROPLASM).unwrap();
    let c = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0 && !s.stack.is_empty()
    });
    let c = settle(&c);
    assert_eq!(
        c.object(necro)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    // End step: one counter, so each mana value 1 creature dies.
    let c = advance_until(&c, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let c = settle(&c);
    assert!(c.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(c.find_on_battlefield(P0, &NECROPLASM).is_some());
}

/// Netherborn Phalanx: "When this creature enters, each opponent loses 1 life
/// for each creature they control."
#[test]
fn netherborn_phalanx_drains_per_opposing_creature() {
    let s = Scenario::new()
        .hand(P0, &[NETHERBORN_PHALANX])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &NETHERBORN_PHALANX,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(c.player(P1).life, 17);
    assert_eq!(c.player(P0).life, 20);
}

/// Nightmare Void: "Target player reveals their hand. You choose a card from it.
/// That player discards that card."
#[test]
fn nightmare_void_discards_a_chosen_card() {
    let s = Scenario::new()
        .hand(P0, &[NIGHTMARE_VOID])
        .hand(P1, &[SHOCK, SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &NIGHTMARE_VOID,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let angel = c.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    let c = settle(&choose(&c, P0, vec![angel]));
    assert!(c.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(c.player(P1).hand.len(), 2);
}

/// Ribbons of Night: "deals 4 damage to target creature and you gain 4 life. If
/// {U} was spent to cast this spell, draw a card."
#[test]
fn ribbons_of_night_draws_only_if_blue_was_spent() {
    let build = |blue: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[RIBBONS_OF_NIGHT])
            .battlefield(P1, &[HILL_GIANT])
            .library(P0, &[ISLAND, FOREST])
            .mana(P0, ManaType::Black, 1);
        sc = if blue {
            sc.mana(P0, ManaType::Blue, 1)
                .mana(P0, ManaType::Colorless, 3)
        } else {
            sc.mana(P0, ManaType::Colorless, 4)
        };
        sc.build()
    };
    let s = build(true);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &RIBBONS_OF_NIGHT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(c.player(P0).life, 24);
    assert_eq!(c.player(P0).hand.len(), 1, "{{U}} was spent");
    let s = build(false);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &RIBBONS_OF_NIGHT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(c.player(P0).hand.len(), 0);
}

/// Roofstalker Wight: "{1}{U}: This creature gains flying until end of turn."
#[test]
fn roofstalker_wight_gains_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[ROOFSTALKER_WIGHT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let wight = s.find_on_battlefield(P0, &ROOFSTALKER_WIGHT).unwrap();
    assert!(!s.has_keyword(wight, Keyword::Flying));
    let i = ability_index(&s, wight, "gains flying");
    let c = resolve_top(&activate(&s, P0, wight, i, vec![], Payment::from_pool()).unwrap());
    assert!(c.has_keyword(wight, Keyword::Flying));
}

/// Sadistic Augermage: "When this creature dies, each player puts a card from
/// their hand on top of their library."
#[test]
fn sadistic_augermage_makes_each_player_stash_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[SADISTIC_AUGERMAGE])
        .hand(P0, &[SHOCK, ISLAND])
        .hand(P1, &[FOREST, SERRA_ANGEL])
        .library(P0, &[MOUNTAIN])
        .library(P1, &[SWAMP])
        .mana(P0, ManaType::Red, 1)
        .build();
    let aug = s.find_on_battlefield(P0, &SADISTIC_AUGERMAGE).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(aug)],
        Payment::from_pool(),
    ));
    let c = resolve_top(&c);
    let mine = c.find_in_hand(P0, &ISLAND).unwrap();
    let c = choose(&c, P0, vec![mine]);
    assert!(c.find_in_hand(P0, &ISLAND).is_some(), "101.4, 608.2e");
    let theirs = c.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    let c = settle(&choose(&c, P1, vec![theirs]));
    let top0 = c.player(P0).library[0];
    assert_eq!(c.object(top0).unwrap().card.oracle_id, Some(ISLAND.clone()));
    let top1 = c.player(P1).library[0];
    assert_eq!(
        c.object(top1).unwrap().card.oracle_id,
        Some(SERRA_ANGEL.clone())
    );
}

/// Sewerdreg: "Swampwalk. Sacrifice this creature: Exile target card from a
/// graveyard."
#[test]
fn sewerdreg_sacrifices_to_exile_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[SEWERDREG])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let dreg = s.find_on_battlefield(P0, &SEWERDREG).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(dreg, Keyword::Swampwalk));
    let i = ability_index(&s, dreg, "Exile target card");
    let c = settle(
        &activate(
            &s,
            P0,
            dreg,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(c.find_on_battlefield(P0, &SEWERDREG).is_none());
    assert!(c.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(c.exile.len(), 1);
}

/// Shred Memory: "Exile up to four target cards from a single graveyard."
#[test]
fn shred_memory_exiles_up_to_four_from_one_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[SHRED_MEMORY])
        .graveyard(P1, &[GRIZZLY_BEARS, HILL_GIANT, SHOCK, ISLAND, SERRA_ANGEL])
        .graveyard(P0, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let theirs: Vec<ObjectId> = s.player(P1).graveyard.to_vec();
    let mine = s.find_in_graveyard(P0, &FOREST).unwrap();
    // Two different graveyards are refused.
    assert!(
        try_cast(
            &s,
            P0,
            &SHRED_MEMORY,
            vec![
                Target::Object(theirs[0]),
                Target::Object(mine),
                Target::Unchosen,
                Target::Unchosen
            ],
            Payment::from_pool()
        )
        .is_err()
    );
    let targets = vec![
        Target::Object(theirs[0]),
        Target::Object(theirs[1]),
        Target::Object(theirs[2]),
        Target::Object(theirs[3]),
    ];
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &SHRED_MEMORY,
        targets,
        Payment::from_pool(),
    )));
    assert_eq!(c.exile.len(), 4);
    assert_eq!(c.player(P1).graveyard.len(), 1);
}

/// Sins of the Past: "Until end of turn, you may cast target instant or sorcery
/// card from your graveyard without paying its mana cost. If that spell would be
/// put into your graveyard, exile it instead. Exile Sins of the Past."
#[test]
fn sins_of_the_past_recasts_a_spell_for_free_and_exiles_it() {
    let s = Scenario::new()
        .hand(P0, &[SINS_OF_THE_PAST])
        .graveyard(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SINS_OF_THE_PAST,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "an instant or sorcery card only"
    );
    let c = resolve_top(&cast(
        &s,
        P0,
        &SINS_OF_THE_PAST,
        vec![Target::Object(shock)],
        Payment::from_pool(),
    ));
    // Sins itself is exiled, not in the graveyard.
    assert!(c.find_in_graveyard(P0, &SINS_OF_THE_PAST).is_none());
    let d = cast_from(&c, P0, shock, vec![Target::Player(P1)], free()).unwrap();
    let d = settle(&resolve_top(&d));
    assert_eq!(d.player(P1).life, 18);
    assert!(d.find_in_graveyard(P0, &SHOCK).is_none(), "exiled instead");
    assert_eq!(d.exile.len(), 2);
}

// ----- Mausoleum Turnkey -----

/// Mausoleum Turnkey: the opponent chooses which creature card in P0's
/// graveyard returns; their own graveyard isn't offered.
#[test]
fn mausoleum_turnkey_returns_a_creature_card_of_an_opponents_choice() {
    let s = Scenario::new()
        .hand(P0, &[MAUSOLEUM_TURNKEY])
        .mana(P0, ManaType::Black, 4)
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, FOREST])
        .graveyard(P1, &[BEAR_CUB])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAUSOLEUM_TURNKEY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { player: P1, .. })),
        "{:?}",
        s.pending
    );
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let options = queries::target_options(&s, P1, &queries::TargetQuery::pending()).unwrap();
    assert_eq!(options[0].legal.len(), 2);
    assert!(!options[0].legal.contains(&Target::Object(cub)));
    let s = resolve_top(&choose_targets(&s, P1, vec![Target::Object(bears)]));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

/// Ruling-style check: with no creature card in P0's graveyard, the
/// ability is removed (603.3d).
#[test]
fn mausoleum_turnkey_with_no_creature_card_does_nothing() {
    let s = Scenario::new()
        .hand(P0, &[MAUSOLEUM_TURNKEY])
        .mana(P0, ManaType::Black, 4)
        .graveyard(P1, &[BEAR_CUB])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAUSOLEUM_TURNKEY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &MAUSOLEUM_TURNKEY).is_some());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Moonlight Bargain: "Look at the top five cards of your library": a private
/// look (rule 701.20e): you see them while the choices are pending, the
/// opponent doesn't.
#[test]
fn moonlight_bargain_shows_the_top_five_only_to_you() {
    let s = Scenario::new()
        .hand(P0, &[MOONLIGHT_BARGAIN])
        .library(P0, &[ISLAND, FOREST, SOL_RING, MOUNTAIN, SWAMP, SHOCK])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let top: Vec<ObjectId> = s.player(P0).library.iter().take(5).copied().collect();
    let c = resolve_top(&cast(
        &s,
        P0,
        &MOONLIGHT_BARGAIN,
        vec![],
        Payment::from_pool(),
    ));
    assert!(c.pending.is_some(), "a pay prompt is pending");
    for card in &top {
        assert!(c.visible_to(*card, P0), "P0 looked at it");
        assert!(!c.visible_to(*card, P1), "P1 may not see it");
    }
    let sixth = c.player(P0).library.iter().find(|id| !top.contains(id));
    if let Some(id) = sixth {
        assert!(!c.visible_to(*id, P0), "the sixth card wasn't looked at");
    }
}

/// Dimir Machinations: "Look at the top three cards of target player's
/// library": only the caster sees them while the exile choice is pending.
#[test]
fn dimir_machinations_shows_the_top_three_only_to_you() {
    let s = Scenario::new()
        .hand(P0, &[DIMIR_MACHINATIONS])
        .library(P1, &[ISLAND, FOREST, SOL_RING, MOUNTAIN, SWAMP])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let top: Vec<ObjectId> = s.player(P1).library.iter().take(3).copied().collect();
    let c = resolve_top(&cast(
        &s,
        P0,
        &DIMIR_MACHINATIONS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(matches!(c.pending, Some(Decision::EffectChoice { .. })));
    for card in &top {
        assert!(c.visible_to(*card, P0), "P0 looked at it");
        assert!(!c.visible_to(*card, P1), "its owner may not see it");
    }
}

/// Stinkweed Imp: "Flying. Whenever this creature deals combat damage to a
/// creature, destroy that creature." Ruling: not deathtouch; combat damage to
/// a player doesn't trigger it.
#[test]
fn stinkweed_imp_destroys_a_creature_it_damages() {
    let s = Scenario::new()
        .battlefield(P0, &[STINKWEED_IMP])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let imp = s.find_on_battlefield(P0, &STINKWEED_IMP).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(imp, Keyword::Flying));
    let a = attack(&to_declare_attackers(&s), P0, &[imp], P1);
    let b = block(&to_declare_blockers(&a), P1, angel, imp);
    let c = advance_until(&b, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let c = settle(&c);
    assert!(
        c.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "destroyed"
    );
    // Unblocked: just damage to the player.
    let s = Scenario::new()
        .battlefield(P0, &[STINKWEED_IMP])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let imp = s.find_on_battlefield(P0, &STINKWEED_IMP).unwrap();
    let hit = hit_unblocked(&s, imp);
    assert!(hit.stack.is_empty());
    assert!(hit.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Stinkweed Imp: "Dredge 5."
#[test]
fn stinkweed_imp_dredges() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .graveyard(P0, &[STINKWEED_IMP])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST])
        .build();
    let s = act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1));
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &STINKWEED_IMP).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Strands of Undeath: "Enchant creature. When this Aura enters, target player
/// discards two cards. {B}: Regenerate enchanted creature."
#[test]
fn strands_of_undeath_discards_two_and_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[STRANDS_OF_UNDEATH, SHOCK])
        .hand(P1, &[ISLAND, FOREST, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &STRANDS_OF_UNDEATH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let c = resolve_top(&choose_targets(&c, P0, vec![Target::Player(P1)]));
    let a = c.find_in_hand(P1, &ISLAND).unwrap();
    let b = c.find_in_hand(P1, &FOREST).unwrap();
    let c = settle(&choose(&c, P1, vec![a, b]));
    assert_eq!(c.player(P1).hand.len(), 1);
    // {B}: regenerate the enchanted creature against a Shock.
    let shock = cast(
        &c,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let strands = shock.find_on_battlefield(P0, &STRANDS_OF_UNDEATH).unwrap();
    let i = ability_index(&shock, strands, "Regenerate enchanted creature");
    let d = resolve_top(&activate(&shock, P0, strands, i, vec![], Payment::from_pool()).unwrap());
    let d = settle(&resolve_top(&d));
    assert!(d.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Thoughtpicker Witch: "{1}, Sacrifice a creature: Look at the top two cards of
/// target opponent's library, then exile one of them."
#[test]
fn thoughtpicker_witch_exiles_one_of_the_top_two() {
    let s = Scenario::new()
        .battlefield(P0, &[THOUGHTPICKER_WITCH, GRIZZLY_BEARS])
        .library(P1, &[SERRA_ANGEL, ISLAND, FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let witch = s.find_on_battlefield(P0, &THOUGHTPICKER_WITCH).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let top: Vec<ObjectId> = s.player(P1).library.iter().take(2).copied().collect();
    let i = ability_index(&s, witch, "Look at the top two");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            witch,
            i,
            vec![Target::Player(P1)],
            sacrificing(bears),
        )
        .unwrap(),
    );
    for card in &top {
        assert!(c.visible_to(*card, P0));
        assert!(!c.visible_to(*card, P1));
    }
    let c = settle(&choose(&c, P0, vec![top[0]]));
    assert_eq!(c.exile.len(), 1);
    assert_eq!(c.player(P1).library.len(), 2);
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Undercity Shade: "Fear. {B}: +1/+1 until end of turn."
#[test]
fn undercity_shade_pumps_and_has_fear() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDERCITY_SHADE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let shade = s.find_on_battlefield(P0, &UNDERCITY_SHADE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(shade, Keyword::Fear));
    let i = ability_index(&s, shade, "+1/+1");
    let c = resolve_top(&activate(&s, P0, shade, i, vec![], Payment::from_pool()).unwrap());
    let c = resolve_top(&activate(&c, P0, shade, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((c.power(shade), c.toughness(shade)), (Some(3), Some(3)));
    let a = attack(&to_declare_attackers(&c), P0, &[shade], P1);
    let b = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&b, P1, &[(bears, shade)]).is_err());
}

/// Vigor Mortis: "Return target creature card from your graveyard to the
/// battlefield. If {G} was spent to cast this spell, that creature enters with an
/// additional +1/+1 counter on it."
#[test]
fn vigor_mortis_adds_a_counter_only_if_green_was_spent() {
    let build = |green: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[VIGOR_MORTIS])
            .graveyard(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, 2);
        sc = if green {
            sc.mana(P0, ManaType::Green, 1)
                .mana(P0, ManaType::Colorless, 1)
        } else {
            sc.mana(P0, ManaType::Colorless, 2)
        };
        sc.build()
    };
    for green in [true, false] {
        let s = build(green);
        let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
        let c = resolve_top(&cast(
            &s,
            P0,
            &VIGOR_MORTIS,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        let back = c.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        assert_eq!(
            c.power(back),
            Some(if green { 3 } else { 2 }),
            "green: {green}"
        );
    }
}

/// Vindictive Mob: "When this creature enters, sacrifice a creature. This
/// creature can't be blocked by Saprolings."
#[test]
fn vindictive_mob_sacrifices_a_creature_and_dodges_saprolings() {
    let s = Scenario::new()
        .hand(P0, &[VINDICTIVE_MOB])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(&s, P0, &VINDICTIVE_MOB, vec![], Payment::from_pool()));
    let c = settle(&resolve_top(&c));
    let c = if c.pending.is_some() {
        settle(&choose(&c, P0, vec![bears]))
    } else {
        c
    };
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(c.find_on_battlefield(P0, &VINDICTIVE_MOB).is_some());
    // A Saproling can't block it, another creature can.
    let saproling =
        CardDefinition::creature_token("Saproling", &[Color::Green], &["Saproling"], 1, 1);
    let s = Scenario::new()
        .battlefield(P0, &[VINDICTIVE_MOB])
        .permanent(P1, saproling)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let mob = s.find_on_battlefield(P0, &VINDICTIVE_MOB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let sap = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .unwrap();
    let a = attack(&to_declare_attackers(&s), P0, &[mob], P1);
    let b = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&b, P1, &[(sap, mob)]).is_err());
    assert!(try_declare_blocks(&b, P1, &[(bears, mob)]).is_ok());
}

/// Woebringer Demon: "At the beginning of each player's upkeep, that player
/// sacrifices a creature of their choice. If the player can't, sacrifice this
/// creature."
#[test]
fn woebringer_demon_makes_each_player_sacrifice_or_loses_itself() {
    let build = |opponent_has_creature: bool| {
        let mut sc = Scenario::new()
            .active_player(P0)
            .step(Step::End)
            .battlefield(P0, &[WOEBRINGER_DEMON])
            .unknown_library(P0, 8)
            .unknown_library(P1, 8);
        if opponent_has_creature {
            sc = sc.battlefield(P1, &[GRIZZLY_BEARS]);
        }
        sc.build()
    };
    let to_p1_upkeep = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.step == Step::Upkeep && s.turn.active_player == P1 && !s.stack.is_empty()
        })
    };
    let c = settle(&to_p1_upkeep(&build(true)));
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(c.find_on_battlefield(P0, &WOEBRINGER_DEMON).is_some());
    let c = settle(&to_p1_upkeep(&build(false)));
    assert!(
        c.find_on_battlefield(P0, &WOEBRINGER_DEMON).is_none(),
        "can't: sacrificed"
    );
}
