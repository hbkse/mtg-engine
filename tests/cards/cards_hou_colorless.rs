//! Behaviour tests for the colourless Hour of Devastation (HOU) cards, each
//! checked against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves everything on the stack, stopping at a pending decision.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn desert() -> CardDefinition {
    CardDefinition::land(OracleId::new("hou-c-desert"), "Test Desert").with_subtypes(&["Desert"])
}

// ----- Crook of Condemnation ---------------------------------------------------------------

#[test]
fn crook_of_condemnation_exiles_one_card_or_every_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[CROOK_OF_CONDEMNATION])
        .graveyard(P0, &[FOREST])
        .graveyard(P1, &[MOUNTAIN, PLAINS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let crook = s.find_on_battlefield(P0, &CROOK_OF_CONDEMNATION).unwrap();
    let mountain = s.find_in_graveyard(P1, &MOUNTAIN).unwrap();
    let one = ability_index(&s, crook, "Exile target card");
    let all = ability_index(&s, crook, "Exile all graveyards");
    let a = settle(
        &activate(
            &s,
            P0,
            crook,
            one,
            vec![Target::Object(mountain)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(a.find_in_graveyard(P1, &MOUNTAIN).is_none());
    assert!(a.find_in_graveyard(P1, &PLAINS).is_some());
    let b = settle(&activate(&s, P0, crook, all, vec![], Payment::from_pool()).unwrap());
    assert!(b.player(P0).graveyard.is_empty() && b.player(P1).graveyard.is_empty());
    assert!(b.find_on_battlefield(P0, &CROOK_OF_CONDEMNATION).is_none());
}

// ----- God-Pharaoh's Gift ------------------------------------------------------------------

/// God-Pharaoh's Gift: at the beginning of combat on your turn, you may exile
/// a creature card from your graveyard; the token is a 4/4 black Zombie
/// copy with haste.
#[test]
fn god_pharaohs_gift_makes_hasty_four_four_zombie_copies() {
    let s = Scenario::new()
        .battlefield(P0, &[GOD_PHARAOHS_GIFT])
        .graveyard(P0, &[SERRA_ANGEL, FOREST])
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![angel])
    } else {
        s
    };
    let token = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Serra Angel" && o.card.is_token)
        .map(|o| o.id)
        .expect("a Serra Angel token");
    let c = s.characteristics(token).unwrap();
    assert_eq!(stats(&s, token), (Some(4), Some(4)));
    assert_eq!(c.colors, vec![Color::Black]);
    assert_eq!(c.subtypes, vec!["Zombie".to_string()]);
    assert!(s.has_keyword(token, Keyword::Haste));
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_none(), "exiled");
}

#[test]
fn god_pharaohs_gift_may_be_declined() {
    let s = Scenario::new()
        .battlefield(P0, &[GOD_PHARAOHS_GIFT])
        .graveyard(P0, &[SERRA_ANGEL])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

// ----- Graven Abomination ------------------------------------------------------------------

#[test]
fn graven_abomination_exiles_a_card_from_the_defenders_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAVEN_ABOMINATION])
        .graveyard(P0, &[FOREST])
        .graveyard(P1, &[MOUNTAIN])
        .build();
    let abomination = s.find_on_battlefield(P0, &GRAVEN_ABOMINATION).unwrap();
    let own = s.find_in_graveyard(P0, &FOREST).unwrap();
    let theirs = s.find_in_graveyard(P1, &MOUNTAIN).unwrap();
    assert_eq!(stats(&s, abomination), (Some(3), Some(1)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[abomination], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(own)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "defending player's graveyard"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(theirs)]));
    assert!(s.find_in_graveyard(P1, &MOUNTAIN).is_none());
}

// ----- Hollow One --------------------------------------------------------------------------

/// Hollow One: costs {2} less for each card you've cycled or discarded this
/// turn (never below {0}).
#[test]
fn hollow_one_costs_less_for_each_card_cycled_this_turn() {
    let build = |cycled: usize| {
        let mut sc = Scenario::new()
            .hand(P0, &[HOLLOW_ONE])
            .library(P0, &[FOREST, FOREST, FOREST])
            .mana(P0, ManaType::Colorless, 2 * cycled as u32);
        for _ in 0..cycled {
            sc = sc.hand(P0, &[WINGED_SHEPHERD]);
        }
        sc.mana(P0, ManaType::White, cycled as u32).build()
    };
    let s = build(0);
    assert!(try_cast(&s, P0, &HOLLOW_ONE, vec![], Payment::from_pool()).is_err());
    // Cycle one Winged Shepherd ({W}); Hollow One then costs {3}.
    let s = Scenario::new()
        .hand(P0, &[HOLLOW_ONE, WINGED_SHEPHERD])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let shepherd = s.find_in_hand(P0, &WINGED_SHEPHERD).unwrap();
    let i = ability_index(&s, shepherd, "Cycling");
    let s = settle(&activate(&s, P0, shepherd, i, vec![], Payment::from_pool()).unwrap());
    let s = settle(&cast(&s, P0, &HOLLOW_ONE, vec![], Payment::from_pool()));
    let one = s.find_on_battlefield(P0, &HOLLOW_ONE).unwrap();
    assert_eq!(stats(&s, one), (Some(4), Some(4)));
}

#[test]
fn hollow_one_cycles() {
    let s = Scenario::new()
        .hand(P0, &[HOLLOW_ONE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &HOLLOW_ONE).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Mirage Mirror -----------------------------------------------------------------------

#[test]
fn mirage_mirror_becomes_a_copy_until_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRAGE_MIRROR])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let mirror = s.find_on_battlefield(P0, &MIRAGE_MIRROR).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, mirror, "becomes a copy");
    let s = settle(
        &activate(
            &s,
            P0,
            mirror,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.is_creature(mirror));
    assert_eq!(stats(&s, mirror), (Some(4), Some(4)));
    assert!(s.has_keyword(mirror, Keyword::Flying));
    assert_eq!(s.characteristics(mirror).unwrap().name, "Serra Angel");
}

// ----- Sunset Pyramid ----------------------------------------------------------------------

// ----- Wall of Forgotten Pharaohs ----------------------------------------------------------

#[test]
fn wall_of_forgotten_pharaohs_pings_only_with_a_desert() {
    let build = |with_desert: bool| {
        let mut sc = Scenario::new().battlefield(P0, &[WALL_OF_FORGOTTEN_PHARAOHS]);
        if with_desert {
            sc = sc.card_in_graveyard(P0, desert());
        }
        sc.build()
    };
    let s = build(false);
    let wall = s
        .find_on_battlefield(P0, &WALL_OF_FORGOTTEN_PHARAOHS)
        .unwrap();
    assert!(s.has_keyword(wall, Keyword::Defender));
    assert_eq!(stats(&s, wall), (Some(0), Some(4)));
    let i = ability_index(&s, wall, "1 damage");
    assert!(
        activate(
            &s,
            P0,
            wall,
            i,
            vec![Target::Player(P1)],
            Payment::default()
        )
        .is_err()
    );
    let s = build(true);
    let s = settle(
        &activate(
            &s,
            P0,
            wall,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
}

// ----- Visage of Bolas ---------------------------------------------------------------------

#[test]
fn visage_of_bolas_fetches_the_deceiver_and_makes_mana() {
    let s = Scenario::new()
        .hand(P0, &[VISAGE_OF_BOLAS])
        .library(P0, &[FOREST, NICOL_BOLAS_THE_DECEIVER])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VISAGE_OF_BOLAS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let mut s = option(&s, P0, 1);
    for _ in 0..3 {
        let is_cards = matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { .. },
                ..
            })
        );
        if is_cards || s.pending.is_none() {
            break;
        }
        s = option(&s, P0, 0);
    }
    let bolas = find_in_library(&s, P0, &NICOL_BOLAS_THE_DECEIVER).unwrap();
    let s = choose(&s, P0, vec![bolas]);
    assert!(s.find_in_hand(P0, &NICOL_BOLAS_THE_DECEIVER).is_some());
    let visage = s.find_on_battlefield(P0, &VISAGE_OF_BOLAS).unwrap();
    let i = (0..4)
        .find(|i| {
            activate_for_mana(&s, P0, visage, *i, Payment::default(), ManaType::Black).is_ok()
        })
        .expect("a mana ability");
    let tapped = activate_for_mana(&s, P0, visage, i, Payment::default(), ManaType::Black).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Black), 1);
}
// ----- Eternalize (rule 702.129) and afflict (rule 702.130) -----

/// Dagger of the Worthy: equipped creature gets +2/+0 and has afflict 1.
#[test]
fn dagger_of_the_worthy_grants_afflict() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &DAGGER_OF_THE_WORTHY, P0, &GRIZZLY_BEARS)
            .battlefield(P1, &[BEAR_CUB])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(id), Some(4));
    let blocker = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[id], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = resolve_top(&block(&s, P1, blocker, id));
    assert_eq!(s.player(P1).life, 19);
}

/// Abandoned Sarcophagus: a spell with cycling is cast from the graveyard
/// and, resolving (not cycled), is exiled; a card cycled from hand goes to
/// the graveyard as usual.
#[test]
fn abandoned_sarcophagus_casts_cyclers_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[ABANDONED_SARCOPHAGUS])
        .graveyard(P0, &[HIEROGLYPHIC_ILLUMINATION])
        .hand(P0, &[HIEROGLYPHIC_ILLUMINATION])
        .mana(P0, ManaType::Blue, 6)
        .unknown_library(P0, 10)
        .build();
    let card = s.find_in_graveyard(P0, &HIEROGLYPHIC_ILLUMINATION).unwrap();
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), hand + 2);
    exiled(&s, &HIEROGLYPHIC_ILLUMINATION);
    let held = s.find_in_hand(P0, &HIEROGLYPHIC_ILLUMINATION).unwrap();
    let i = ability_index(&s, held, "Cycling");
    let s = resolve_top(&activate(&s, P0, held, i, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_in_graveyard(P0, &HIEROGLYPHIC_ILLUMINATION)
            .is_some()
    );
}

#[test]
fn sunset_pyramid_enters_with_bricks_to_draw_and_scries() {
    let s = Scenario::new()
        .hand(P0, &[SUNSET_PYRAMID])
        .mana(P0, ManaType::Colorless, 2)
        .library(P0, &[FOREST, MOUNTAIN, PLAINS])
        .build();
    let s = settle(&cast(&s, P0, &SUNSET_PYRAMID, vec![], Payment::from_pool()));
    let pyramid = s.find_on_battlefield(P0, &SUNSET_PYRAMID).unwrap();
    let brick = CounterKind::Named("brick".into());
    assert_eq!(s.object(pyramid).unwrap().counter(&brick), 3);
    let s = Scenario::new()
        .battlefield(P0, &[SUNSET_PYRAMID])
        .counters(P0, &SUNSET_PYRAMID, brick.clone(), 3)
        .library(P0, &[FOREST, MOUNTAIN, PLAINS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let pyramid = s.find_on_battlefield(P0, &SUNSET_PYRAMID).unwrap();
    let draw = ability_index(&s, pyramid, "Draw a card");
    let scry = ability_index(&s, pyramid, "Scry 1");
    let drawn = settle(&activate(&s, P0, pyramid, draw, vec![], Payment::from_pool()).unwrap());
    assert_eq!(drawn.object(pyramid).unwrap().counter(&brick), 2);
    assert!(drawn.find_in_hand(P0, &FOREST).is_some());
    let scried = settle(&activate(&s, P0, pyramid, scry, vec![], Payment::from_pool()).unwrap());
    assert!(matches!(
        scried.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    // With no bricks the draw ability can't be activated.
    let bare = Scenario::new()
        .battlefield(P0, &[SUNSET_PYRAMID])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let pyramid = bare.find_on_battlefield(P0, &SUNSET_PYRAMID).unwrap();
    assert!(activate(&bare, P0, pyramid, draw, vec![], Payment::from_pool()).is_err());
}
