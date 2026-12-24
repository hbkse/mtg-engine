//! Behaviour tests for the colorless Coldsnap (CSP) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Thrumming Stone: a spell without ripple gets ripple 4.
#[test]
fn thrumming_stone_grants_ripple() {
    let s = Scenario::new()
        .battlefield(P0, &[THRUMMING_STONE])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[LIGHTNING_BOLT, MOUNTAIN])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the ripple trigger");
    let s = option(&resolve_top(&s), P0, 1);
    let offered = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { cards, .. },
            ..
        }) => cards.clone(),
        other => panic!("expected CastAnyOf, got {other:?}"),
    };
    assert_eq!(offered.len(), 1);
}

/// Phyrexian Soulgorger: "Cumulative upkeep—Sacrifice a creature."
/// Ruling: it may be sacrificed as part of its own upkeep payment; a
/// different creature for each age counter.
#[test]
fn phyrexian_soulgorger_eats_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_SOULGORGER, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let gorger = s.find_on_battlefield(P0, &PHYREXIAN_SOULGORGER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.object(bears).is_none());
    assert!(s.object(gorger).is_some_and(|o| o.is_on_battlefield()));
    // Two counters: the Elves and itself.
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 5 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![elves, gorger]);
    assert!(s.object(elves).is_none() && s.object(gorger).is_none());
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Resolves the stack, accepting a "may" prompt.
fn resolve(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Optional { .. },
                ..
            }) => option(&s, player, 1),
            Some(Decision::TriggerTargets { player, .. }) => {
                choose_targets(&s, player, vec![Target::Player(P1)])
            }
            Some(other) => panic!("unexpected {other:?}"),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Coldsteel Heart: enters tapped, you choose a color, it taps for that color.
#[test]
fn coldsteel_heart_taps_for_the_chosen_color() {
    let s = Scenario::new()
        .hand(P0, &[COLDSTEEL_HEART])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast(&s, P0, &COLDSTEEL_HEART, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = option(&s, P0, 3); // Red, in `Color::ALL` order
    let heart = bf(&s, P0, &COLDSTEEL_HEART);
    assert!(s.object(heart).unwrap().tapped, "enters tapped");
    // Untapped later it makes the chosen color.
    let s = through_end_step(&s);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let heart = bf(&s, P0, &COLDSTEEL_HEART);
    let i = s
        .abilities_of(heart)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate_for_mana(&s, P0, heart, i, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Jester's Scepter: exile the top five of a library face down; counter a spell
/// with the same name as a card you put into the graveyard.
#[test]
fn jesters_scepter_counters_a_spell_named_like_an_exiled_card() {
    for (cast_card, countered) in [(GRIZZLY_BEARS, true), (GIANT_SPIDER, false)] {
        let s = Scenario::new()
            .hand(P0, &[JESTERS_SCEPTER])
            .battlefield(P0, &[FOREST, FOREST])
            .battlefield(P1, &[FOREST, FOREST, FOREST, FOREST])
            .hand(P1, std::slice::from_ref(&cast_card))
            .library(P0, &[FOREST; 6])
            .library(
                P1,
                &[
                    GRIZZLY_BEARS,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                ],
            )
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &JESTERS_SCEPTER,
            vec![],
            Payment::from_pool(),
        ));
        let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        let s = resolve(&s);
        let exiled = exiled_owned_by(&s, P1);
        assert_eq!(exiled.len(), 5);
        let bears_exiled = exiled
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
            .unwrap();
        // Rules 406.3 / 406.3a: face down, seen by the Scepter's controller
        // ("you may look at those cards") and not by their owner.
        assert!(s.visible_to(bears_exiled, P0));
        assert!(!s.visible_to(bears_exiled, P1));
        // P1's turn: they cast a spell; P0 responds with the Scepter.
        let s = advance_until(&s, |s| {
            s.turn.number == 2 && s.turn.step == Step::PrecombatMain && s.priority == Some(P1)
        });
        let lands: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.controller == P1 && o.card.is_land())
            .map(|o| o.id)
            .collect();
        let s = cast(&s, P1, &cast_card, vec![], Payment::tap(&lands));
        let spell = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let scepter = bf(&s, P0, &JESTERS_SCEPTER);
        let mine: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.controller == P0 && o.card.is_land())
            .map(|o| o.id)
            .collect();
        let i = ability_index(&s, scepter, "Counter target spell");
        let payment = Payment {
            additional: vec![AdditionalCost::PutIntoGraveyard(bears_exiled)],
            ..Payment::tap(&mine)
        };
        let s = activate(&s, P0, scepter, i, vec![Target::Object(spell)], payment).unwrap();
        let s = resolve(&s);
        assert!(
            s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
            "the exiled card went to its owner's graveyard"
        );
        if countered {
            assert!(
                s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
                "countered: same name"
            );
        } else {
            assert!(
                s.find_on_battlefield(P1, &GIANT_SPIDER).is_some(),
                "different name: not countered"
            );
        }
    }
}

/// Mishra's Bauble: "{T}, Sacrifice this artifact: Look at the top card of
/// target player's library. Draw a card at the beginning of the next turn's
/// upkeep."
#[test]
fn mishras_bauble_looks_and_draws_next_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[MISHRAS_BAUBLE])
        .library(P0, &[FOREST; 6])
        .library(P1, &[HILL_GIANT, FOREST, FOREST, FOREST])
        .build();
    let bauble = bf(&s, P0, &MISHRAS_BAUBLE);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bauble,
            0,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &MISHRAS_BAUBLE).is_some());
    let before = s.player(P0).hand.len();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert_eq!(s.player(P0).hand.len(), before + 1);
}

/// Phyrexian Ironfoot: "This creature doesn't untap during your untap step.
/// {1}{S}: Untap this creature."
#[test]
fn phyrexian_ironfoot_untaps_only_for_snow_mana() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[PHYREXIAN_IRONFOOT])
        .battlefield(P0, &[SNOW_COVERED_FOREST, FOREST])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .step(Step::Untap)
        .build();
    let foot = bf(&s, P0, &PHYREXIAN_IRONFOOT);
    let snow = bf(&s, P0, &SNOW_COVERED_FOREST);
    let forest = bf(&s, P0, &FOREST);
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert!(s.object(foot).unwrap().tapped, "doesn't untap normally");
    let i = ability_index(&s, foot, "Untap this creature");
    assert!(
        activate(&s, P0, foot, i, vec![], Payment::tap(&[forest, snow])).is_ok(),
        "{{1}}{{S}} with a snow source"
    );
    let s = Scenario::new()
        .battlefield_tapped(P0, &[PHYREXIAN_IRONFOOT])
        .battlefield(P0, &[FOREST, FOREST])
        .build();
    let foot = bf(&s, P0, &PHYREXIAN_IRONFOOT);
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_land())
        .map(|o| o.id)
        .collect();
    assert!(
        activate(&s, P0, foot, 1, vec![], Payment::tap(&lands)).is_err(),
        "no snow mana"
    );
}

/// Phyrexian Snowcrusher: "This creature attacks each combat if able. {1}{S}:
/// +1/+0 until end of turn."
#[test]
fn phyrexian_snowcrusher_must_attack_and_pumps() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PHYREXIAN_SNOWCRUSHER])
        .build();
    let crusher = bf(&s, P0, &PHYREXIAN_SNOWCRUSHER);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err(), "must attack");
    assert!(try_declare_attack(&s, P0, &[crusher], P1).is_ok());
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_SNOWCRUSHER, SNOW_COVERED_FOREST, FOREST])
        .build();
    let crusher = bf(&s, P0, &PHYREXIAN_SNOWCRUSHER);
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_land())
        .map(|o| o.id)
        .collect();
    let i = ability_index(&s, crusher, "+1/+0");
    let s = resolve_top(&activate(&s, P0, crusher, i, vec![], Payment::tap(&lands)).unwrap());
    assert_eq!(s.power(crusher), Some(7));
}

/// The snow dual lands enter tapped and tap for either of their two colors.
#[test]
fn snow_dual_lands_enter_tapped_and_make_either_color() {
    for (land, a, b) in [
        (ARCTIC_FLATS, ManaType::Green, ManaType::White),
        (BOREAL_SHELF, ManaType::White, ManaType::Blue),
        (FROST_MARSH, ManaType::Blue, ManaType::Black),
        (HIGHLAND_WEALD, ManaType::Red, ManaType::Green),
        (TRESSERHORN_SINKS, ManaType::Black, ManaType::Red),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let s = play_land(&s, P0, &land);
        let id = bf(&s, P0, &land);
        assert!(s.object(id).unwrap().tapped, "enters tapped");
        assert!(
            s.characteristics(id)
                .unwrap()
                .supertypes
                .contains(&Supertype::Snow)
        );
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land))
            .build();
        let id = bf(&s, P0, &land);
        for colour in [a, b] {
            let t = activate_for_mana(&s, P0, id, 1, Payment::default(), colour).unwrap();
            assert_eq!(t.player(P0).mana_pool.get(colour), 1);
        }
    }
}

/// Mouth of Ronom: "{4}{S}, {T}, Sacrifice this land: It deals 4 damage to
/// target creature."
#[test]
fn mouth_of_ronom_sacrifices_for_four_damage() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                MOUTH_OF_RONOM,
                SNOW_COVERED_FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let mouth = bf(&s, P0, &MOUTH_OF_RONOM);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_land() && o.id != mouth)
        .map(|o| o.id)
        .collect();
    let i = ability_index(&s, mouth, "4 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mouth,
            i,
            vec![Target::Object(angel)],
            Payment::tap(&lands),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &MOUTH_OF_RONOM).is_some());
}

/// Scrying Sheets: "{1}{S}, {T}: Look at the top card of your library. If that
/// card is snow, you may reveal it and put it into your hand."
#[test]
fn scrying_sheets_takes_snow_cards_only() {
    for (top, taken) in [(SNOW_COVERED_ISLAND, true), (ISLAND, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[SCRYING_SHEETS, SNOW_COVERED_FOREST, FOREST])
            .library(P0, &[top, FOREST])
            .build();
        let sheets = bf(&s, P0, &SCRYING_SHEETS);
        let others: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.card.is_land() && o.id != sheets)
            .map(|o| o.id)
            .collect();
        let i = ability_index(&s, sheets, "Look at the top card");
        let s = resolve_top(&activate(&s, P0, sheets, i, vec![], Payment::tap(&others)).unwrap());
        let s = resolve(&s);
        assert_eq!(s.player(P0).hand.len(), usize::from(taken));
    }
}

/// Dark Depths: ten ice counters; "{3}: Remove an ice counter"; with none,
/// sacrifice it and create Marit Lage, a legendary 20/20 flying, indestructible
/// Avatar.
#[test]
fn dark_depths_makes_marit_lage_when_the_ice_is_gone() {
    let s = Scenario::new()
        .battlefield(P0, &[DARK_DEPTHS])
        .counters(P0, &DARK_DEPTHS, CounterKind::Named("ice".into()), 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let depths = bf(&s, P0, &DARK_DEPTHS);
    let i = ability_index(&s, depths, "Remove an ice counter");
    let s = resolve_top(&activate(&s, P0, depths, i, vec![], Payment::from_pool()).unwrap());
    // State triggers fire once a player passes priority.
    let s = act(&s, GameAction::pass(P0));
    let s = resolve(&s);
    assert!(s.find_on_battlefield(P0, &DARK_DEPTHS).is_none());
    let marit = s
        .permanents()
        .find(|o| o.card.name == "Marit Lage")
        .expect("Marit Lage")
        .id;
    assert_eq!((s.power(marit), s.toughness(marit)), (Some(20), Some(20)));
    assert!(s.has_keyword(marit, Keyword::Flying) && s.has_keyword(marit, Keyword::Indestructible));

    // It enters with ten counters.
    let s = Scenario::new().hand(P0, &[DARK_DEPTHS]).build();
    let s = play_land(&s, P0, &DARK_DEPTHS);
    let depths = bf(&s, P0, &DARK_DEPTHS);
    let ice = s
        .object(depths)
        .unwrap()
        .counters
        .get(&CounterKind::Named("ice".into()))
        .copied()
        .unwrap_or(0);
    assert_eq!(ice, 10);
}
