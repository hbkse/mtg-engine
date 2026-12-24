//! Behaviour tests for the colorless Worldwake (WWK) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn kicked(times: u32) -> Payment {
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Kicker { times }];
    p
}

/// Everflowing Chalice: kicked twice it enters with two charge counters
/// and taps for {C}{C}. Ruling: unkicked, it has none and makes no mana.
#[test]
fn everflowing_chalice_charges_per_kick() {
    for (times, mana) in [(0u32, 0u32), (2, 2)] {
        let s = Scenario::new()
            .hand(P0, &[EVERFLOWING_CHALICE])
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let s = resolve_top(&cast(&s, P0, &EVERFLOWING_CHALICE, vec![], kicked(times)));
        let chalice = s.find_on_battlefield(P0, &EVERFLOWING_CHALICE).unwrap();
        assert_eq!(
            s.object(chalice)
                .unwrap()
                .counter(&CounterKind::Named("charge".into())),
            times
        );
        let before = s.player(P0).mana_pool.total();
        let mana_ability = s.abilities_of(chalice).len() - 1;
        let s = activate(&s, P0, chalice, mana_ability, vec![], Payment::default()).unwrap();
        assert_eq!(
            s.player(P0).mana_pool.total(),
            before + mana,
            "kicked {times}"
        );
    }
}

// ----- Artifacts: Amulet of Vigor to Walking Atlas -------------------------------

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Resolves the whole stack, answering "may" with yes.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..20 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Optional { .. },
                ..
            }) => option(&s, player, 1),
            Some(other) => panic!("unexpected {other:?}"),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Amulet of Vigor: a permanent you control that enters tapped is untapped.
#[test]
fn amulet_of_vigor_untaps_tapped_arrivals() {
    let s = Scenario::new()
        .battlefield(P0, &[AMULET_OF_VIGOR])
        .hand(P0, &[AKOUM_REFUGE, FOREST])
        .build();
    let s = play_land(&s, P0, &AKOUM_REFUGE);
    let s = settle(&s);
    assert!(!s.object(bf(&s, P0, &AKOUM_REFUGE)).unwrap().tapped);
    assert_eq!(
        s.player(P0).life,
        21,
        "the refuge's own trigger still happens"
    );

    // Without the Amulet it stays tapped; untapped arrivals don't trigger it.
    let s = Scenario::new().hand(P0, &[AKOUM_REFUGE]).build();
    let s = play_land(&s, P0, &AKOUM_REFUGE);
    let s = settle(&s);
    assert!(s.object(bf(&s, P0, &AKOUM_REFUGE)).unwrap().tapped);
    let s = Scenario::new()
        .battlefield(P0, &[AMULET_OF_VIGOR])
        .hand(P0, &[FOREST])
        .build();
    let s = play_land(&s, P0, &FOREST);
    assert!(s.stack.is_empty(), "entered untapped");
}

/// Hammer of Ruin: equip {2} in play for +2/+0; combat damage to a player lets you
/// destroy an Equipment that player controls.
#[test]
fn hammer_of_ruin_smashes_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[HAMMER_OF_RUIN, GRIZZLY_BEARS])
        .battlefield(P1, &[TRUSTY_MACHETE])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let hammer = bf(&s, P0, &HAMMER_OF_RUIN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let machete = bf(&s, P1, &TRUSTY_MACHETE);
    let i = ability_index(&s, hammer, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hammer,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(2)));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = choose_targets(&s, P0, vec![Target::Object(machete)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 16);
    assert!(s.find_in_graveyard(P1, &TRUSTY_MACHETE).is_some());
}

/// Hedron Rover: landfall, +2/+2 until end of turn.
#[test]
fn hedron_rover_grows_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[HEDRON_ROVER])
        .hand(P0, &[FOREST])
        .build();
    let id = bf(&s, P0, &HEDRON_ROVER);
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(4)));
}

/// Lodestone Golem: nonartifact spells cost {1} more (yours too); artifact
/// spells don't.
#[test]
fn lodestone_golem_taxes_nonartifact_spells() {
    let s = Scenario::new()
        .battlefield(P1, &[LODESTONE_GOLEM])
        .hand(P0, &[GRIZZLY_BEARS, ORNITHOPTER])
        .mana(P0, ManaType::Green, 2)
        .build();
    assert!(
        try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err(),
        "costs {{2}}{{G}} now"
    );
    let ok = try_cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool());
    assert!(ok.is_ok(), "an artifact spell");
    let s = Scenario::new()
        .battlefield(P1, &[LODESTONE_GOLEM])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok());
}

/// Razor Boomerang: equipped (equip {2}), the creature may tap and unattach it to
/// deal 1 damage to any target; the Boomerang returns to its owner's hand.
#[test]
fn razor_boomerang_pings_and_returns() {
    let s = Scenario::new()
        .battlefield(P0, &[RAZOR_BOOMERANG, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let boomerang = bf(&s, P0, &RAZOR_BOOMERANG);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, boomerang, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            boomerang,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let j = ability_index(&s, bears, "Unattach");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bears,
            j,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_in_hand(P0, &RAZOR_BOOMERANG).is_some(), "returned");
    assert!(s.object(bears).unwrap().tapped);
}

/// Seer's Sundial: landfall, you may pay {2} to draw a card.
#[test]
fn seers_sundial_draws_for_two() {
    for (pays, drawn) in [(true, 1), (false, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[SEERS_SUNDIAL])
            .hand(P0, &[FOREST])
            .library(P0, &[FOREST; 4])
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let s = play_land(&s, P0, &FOREST);
        let s = resolve_top(&s);
        let s = pay(&s, P0, pays.then(Payment::from_pool));
        assert_eq!(s.player(P0).hand.len(), drawn);
    }
}

/// Walking Atlas: {T}: put a land card from your hand onto the battlefield (not
/// the land drop).
#[test]
fn walking_atlas_puts_a_land_into_play() {
    let s = Scenario::new()
        .battlefield(P0, &[WALKING_ATLAS])
        .hand(P0, &[FOREST, ISLAND])
        .build();
    let atlas = bf(&s, P0, &WALKING_ATLAS);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, atlas, "land card");
    let s = resolve_top(&activate(&s, P0, atlas, i, vec![], Payment::default()).unwrap());
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    // The land drop is still available.
    let s = play_land(&s, P0, &ISLAND);
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
}

/// Razor Boomerang ruling: if the target is illegal as the ability resolves,
/// none of it does: the Boomerang isn't returned (unattaching was a cost),
/// so it stays on the battlefield unattached, and the creature stays tapped.
#[test]
fn razor_boomerang_with_an_illegal_target_stays_on_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[RAZOR_BOOMERANG, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[MURDER])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P1, ManaType::Black, 3)
        .build();
    let boomerang = bf(&s, P0, &RAZOR_BOOMERANG);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, boomerang, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            boomerang,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let j = ability_index(&s, bears, "Unattach");
    let s = activate(
        &s,
        P0,
        bears,
        j,
        vec![Target::Object(giant)],
        Payment::default(),
    )
    .unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(
        s.find_in_hand(P0, &RAZOR_BOOMERANG).is_none(),
        "not returned"
    );
    let boomerang = bf(&s, P0, &RAZOR_BOOMERANG);
    assert!(s.object(boomerang).unwrap().attached_to.is_none());
    assert!(s.object(bears).unwrap().tapped);
}
