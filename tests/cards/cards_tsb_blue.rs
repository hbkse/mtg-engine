//! Behaviour tests for the blue Time Spiral "Timeshifted" (TSB) cards:
//! each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Giant Oyster: "{T}: For as long as this creature remains tapped, target
/// tapped creature doesn't untap during its controller's untap step, and
/// at the beginning of each of your draw steps, put a -1/-1 counter on
/// that creature. When this creature leaves the battlefield or becomes
/// untapped, remove all -1/-1 counters from the creature." Kept tapped, it
/// shrinks the creature each of your draw steps; untapped, the counters
/// come off and the creature untaps normally again.
#[test]
fn giant_oyster_shrinks_a_tapped_creature_while_it_stays_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[GIANT_OYSTER])
        .battlefield_tapped(P1, &[CRAW_WURM])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let oyster = s.find_on_battlefield(P0, &GIANT_OYSTER).unwrap();
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            oyster,
            1,
            vec![Target::Object(wurm)],
            Payment::default(),
        )
        .unwrap(),
    );
    // P1's untap step: the Wurm stays tapped.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(wurm).unwrap().tapped);
    // P0's untap step: keep the Oyster tapped (untap nothing optional).
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::UntapStep { .. }))
    });
    let s = choose(&s, P0, vec![]);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::Draw);
    let s = resolve_top(&s);
    assert_eq!(
        s.object(wurm)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    // Next P0 untap step: let it untap; the counters come off.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::UntapStep { .. }))
    });
    assert_eq!(s.turn.number, 5);
    let s = choose(&s, P0, vec![oyster]);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(
        s.object(wurm)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        0
    );
    assert!(s.delayed_triggers.is_empty());
    // P1's next untap step untaps the Wurm.
    let s = advance_until(&s, |s| s.turn.number == 6 && s.turn.step == Step::Upkeep);
    assert!(!s.object(wurm).unwrap().tapped);
}

/// Whispers of the Muse: with buyback {5} paid it draws and returns to
/// hand; without, it goes to the graveyard.
#[test]
fn whispers_of_the_muse_buyback() {
    let s = Scenario::new()
        .hand(P0, &[WHISPERS_OF_THE_MUSE])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Buyback];
    let s = resolve_top(&cast(&s, P0, &WHISPERS_OF_THE_MUSE, vec![], p));
    assert!(s.find_in_hand(P0, &WHISPERS_OF_THE_MUSE).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

// ----- Time Spiral Timeshifted blue: Flying Men to Willbender -----

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn morph() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    }
}

/// Flying Men has flying; Mistform Ultimus is every creature type (even in
/// hand).
#[test]
fn flying_men_flies_and_mistform_ultimus_is_every_type() {
    let s = Scenario::new()
        .battlefield(P0, &[FLYING_MEN, MISTFORM_ULTIMUS])
        .hand(P0, &[MISTFORM_ULTIMUS])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &FLYING_MEN), Keyword::Flying));
    let ultimus = bf(&s, P0, &MISTFORM_ULTIMUS);
    let chars = s.characteristics(ultimus).unwrap();
    assert!(chars.has_subtype("Goblin"));
    assert!(chars.has_subtype("Wizard"));
    let in_hand = s.find_in_hand(P0, &MISTFORM_ULTIMUS).unwrap();
    assert!(s.characteristics(in_hand).unwrap().has_subtype("Elf"));
}

/// Merfolk Assassin: "{T}: Destroy target creature with islandwalk."
#[test]
fn merfolk_assassin_destroys_islandwalkers_only() {
    let s = Scenario::new()
        .battlefield(P0, &[MERFOLK_ASSASSIN])
        .battlefield(P1, &[BULL_HIPPO, GRIZZLY_BEARS])
        .build();
    let assassin = bf(&s, P0, &MERFOLK_ASSASSIN);
    let hippo = bf(&s, P1, &BULL_HIPPO);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, assassin, "islandwalk");
    assert!(
        activate(
            &s,
            P0,
            assassin,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            assassin,
            i,
            vec![Target::Object(hippo)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(hippo).is_none());
}

/// Ovinomancer: when it enters, sacrifice it unless you return three basic
/// lands you control to their owner's hand.
#[test]
fn ovinomancer_needs_three_basic_lands() {
    let enter = |lands: &[OracleId], pay_it: bool| {
        let s = Scenario::new()
            .hand(P0, &[OVINOMANCER])
            .battlefield(P0, lands)
            .mana(P0, ManaType::Blue, 3)
            .build();
        let s = resolve_top(&cast(&s, P0, &OVINOMANCER, vec![], Payment::from_pool()));
        let s = resolve_top(&s);
        match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCost { options, .. },
                ..
            }) => {
                let s = option(&s, P0, if pay_it { 0 } else { options.len() });
                let s = if matches!(
                    &s.pending,
                    Some(Decision::EffectChoice {
                        choice: EffectChoice::ChooseObjects { .. },
                        ..
                    })
                ) {
                    let Some(Decision::EffectChoice {
                        choice: EffectChoice::ChooseObjects { candidates, .. },
                        ..
                    }) = &s.pending
                    else {
                        unreachable!()
                    };
                    choose(&s, P0, candidates.iter().copied().take(3).collect())
                } else {
                    s
                };
                settle(&s)
            }
            _ => settle(&s),
        }
    };
    // Three basic lands: returning them keeps it.
    let kept = enter(&[FOREST, ISLAND, MOUNTAIN, PLAINS], true);
    assert!(kept.find_on_battlefield(P0, &OVINOMANCER).is_some());
    assert_eq!(kept.player(P0).hand.len(), 3, "three lands returned");
    // Declining sacrifices it.
    let lost = enter(&[FOREST, ISLAND, MOUNTAIN], false);
    assert!(lost.find_on_battlefield(P0, &OVINOMANCER).is_none());
    // With only two basic lands it can't be paid.
    let short = enter(&[FOREST, ISLAND], true);
    assert!(short.find_on_battlefield(P0, &OVINOMANCER).is_none());
}

/// Ovinomancer: "{T}, Return this creature to its owner's hand: Destroy
/// target creature. It can't be regenerated. That creature's controller
/// creates a 0/1 green Sheep creature token."
#[test]
fn ovinomancer_swaps_a_creature_for_a_sheep() {
    let s = Scenario::new()
        .battlefield(P0, &[OVINOMANCER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let ovi = bf(&s, P0, &OVINOMANCER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, ovi, "Destroy target creature");
    let s = settle(
        &activate(
            &s,
            P0,
            ovi,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).is_none());
    assert!(s.find_in_hand(P0, &OVINOMANCER).is_some());
    let sheep = s
        .battlefield
        .iter()
        .copied()
        .find(|b| s.object(*b).is_some_and(|o| o.card.name == "Sheep Token"))
        .expect("a Sheep");
    assert_eq!(s.object(sheep).unwrap().controller, P1);
    assert_eq!((s.power(sheep), s.toughness(sheep)), (Some(0), Some(1)));
}

/// Stormscape Familiar: flying; white spells and black spells you cast cost
/// {1} less (the generic part only; blue spells aren't reduced).
#[test]
fn stormscape_familiar_reduces_white_and_black_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[STORMSCAPE_FAMILIAR])
        .hand(P0, &[SQUIRE, FACELESS_BUTCHER, WILLBENDER])
        .mana(P0, ManaType::White, 1)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &STORMSCAPE_FAMILIAR), Keyword::Flying));
    // Squire {1}{W} costs {W}.
    let s = settle(&cast(&s, P0, &SQUIRE, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &SQUIRE).is_some());
    // Faceless Butcher {2}{B}{B} costs {1}{B}{B}; no creature to exile.
    let s = Scenario::new()
        .battlefield(P0, &[STORMSCAPE_FAMILIAR])
        .hand(P0, &[FACELESS_BUTCHER, WILLBENDER])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &FACELESS_BUTCHER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &FACELESS_BUTCHER).is_some());
    // Blue Willbender {1}{U} isn't reduced.
    let s = Scenario::new()
        .battlefield(P0, &[STORMSCAPE_FAMILIAR])
        .hand(P0, &[WILLBENDER])
        .mana(P0, ManaType::Blue, 1)
        .build();
    assert!(try_cast(&s, P0, &WILLBENDER, vec![], Payment::from_pool()).is_err());
}

/// Voidmage Prodigy: "{U}{U}, Sacrifice a Wizard: Counter target spell";
/// morph {U}.
#[test]
fn voidmage_prodigy_counters_a_spell_by_sacrificing_a_wizard() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VOIDMAGE_PRODIGY])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let prodigy = bf(&s, P0, &VOIDMAGE_PRODIGY);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, prodigy, "Counter target spell");
    let s = activate(
        &s,
        P0,
        prodigy,
        i,
        vec![Target::Object(shock)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(prodigy)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20, "Shock was countered");
    assert!(s.find_in_graveyard(P0, &VOIDMAGE_PRODIGY).is_some());
}

/// Voidmage Prodigy: morph {U} (face down for {3}).
#[test]
fn voidmage_prodigy_morphs() {
    let s = Scenario::new()
        .hand(P0, &[VOIDMAGE_PRODIGY])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let card = s.find_in_hand(P0, &VOIDMAGE_PRODIGY).unwrap();
    let s = act(&s, GameAction::cast(P0, card).payment(morph()).build());
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(morph()).build(),
    );
    assert!(!s.object(id).unwrap().face_down);
    assert_eq!(s.object(id).unwrap().card.name, "Voidmage Prodigy");
}

/// Willbender: morph {1}{U}; when it's turned face up, change the target of
/// target spell or ability with a single target (the new target is chosen
/// as the trigger resolves and must differ).
#[test]
fn willbender_redirects_a_spell_when_turned_face_up() {
    let s = Scenario::new()
        .hand(P0, &[WILLBENDER, SHOCK])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let card = s.find_in_hand(P0, &WILLBENDER).unwrap();
    let s = act(&s, GameAction::cast(P0, card).payment(morph()).build());
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .add_to(&s);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(morph()).build(),
    );
    let s = choose_targets(&s, P0, vec![Target::Object(shock)]);
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P0)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P0).life, 18, "Shock now hits its caster");
}
