//! Behaviour tests for the colorless Khans of Tarkir (KTK) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::queries;
use mtg_engine::*;

/// Rules 614.10, 500.7: extra turns are skipped; and if it would be put
/// into a graveyard from the battlefield, it's exiled and its controller
/// takes an extra turn instead (the replacement, not the skip, wins: it's
/// in exile as that turn would begin).
#[test]
fn ugins_nexus_skips_extra_turns_and_gives_one_when_it_would_die() {
    let s = Scenario::new()
        .battlefield(P0, &[UGINS_NEXUS])
        .hand(P0, &[TIME_WARP])
        .hand(P1, &[NATURALIZE])
        .mana(P0, ManaType::Blue, 5)
        .library(P0, &[ISLAND; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TIME_WARP,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!(s.turn.active_player, P1, "the extra turn was skipped");
    let nexus = s.find_on_battlefield(P0, &UGINS_NEXUS).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[UGINS_NEXUS])
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[NATURALIZE])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let _ = nexus;
    let nexus = s.find_on_battlefield(P0, &UGINS_NEXUS).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &NATURALIZE,
        vec![Target::Object(nexus)],
        Payment::tap(&forests),
    ));
    assert!(s.find_in_graveyard(P0, &UGINS_NEXUS).is_none());
    assert_eq!(s.exile.len(), 1);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!(s.turn.active_player, P0, "the extra turn");
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn morph() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    }
}

/// {T}: Add one of the banner's three colors; {three colors}, {T}, Sacrifice:
/// draw a card.
#[test]
fn banners_add_one_of_three_colors_and_cycle() {
    use ManaType::*;
    for (card, colors) in [
        (ABZAN_BANNER, [White, Black, Green]),
        (JESKAI_BANNER, [Blue, Red, White]),
        (MARDU_BANNER, [Red, White, Black]),
        (SULTAI_BANNER, [Black, Green, Blue]),
        (TEMUR_BANNER, [Green, Blue, Red]),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let banner = bf(&s, P0, &card);
        for color in colors {
            let after = activate_for_mana(&s, P0, banner, 0, Payment::default(), color).unwrap();
            assert_eq!(after.player(P0).mana_pool.get(color), 1, "{card}");
            assert!(after.object(banner).unwrap().tapped);
        }
        let outside = [White, Blue, Black, Red, Green]
            .into_iter()
            .find(|c| !colors.contains(c))
            .unwrap();
        assert!(
            activate_for_mana(&s, P0, banner, 0, Payment::default(), outside).is_err(),
            "{card} can't make {outside:?}"
        );
        // Cycle it.
        let mut sc = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .unknown_library(P0, 3);
        for c in colors {
            sc = sc.mana(P0, c, 1);
        }
        let s = sc.build();
        let banner = bf(&s, P0, &card);
        let i = ability_index(&s, banner, "Draw a card");
        let s = resolve_top(&activate(&s, P0, banner, i, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.player(P0).hand.len(), 1);
        assert!(s.find_on_battlefield(P0, &card).is_none(), "sacrificed");
    }
}

/// Altar of the Brood: another permanent entering mills each opponent once
/// (not for the Altar itself, ruling: once per permanent entering together).
#[test]
fn altar_of_the_brood_mills_for_other_permanents() {
    let s = Scenario::new()
        .hand(P0, &[ALTAR_OF_THE_BROOD, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P1, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ALTAR_OF_THE_BROOD,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).graveyard.len(), 0, "the Altar isn't another");
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).graveyard.len(), 1);
    // An opponent's permanent entering doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[ALTAR_OF_THE_BROOD])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .active_player(P1)
        .unknown_library(P1, 5)
        .build();
    let s = settle(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).graveyard.len(), 0);
}

fn add_mana_to_pool(s: &GameState, ty: ManaType, n: u32) -> GameState {
    let mut s = s.clone();
    s.player_mut(P0).mana_pool.add(ty, n);
    s
}

/// Cranial Archive: shuffle a graveyard into the library and draw; an empty
/// graveyard still draws (ruling).
#[test]
fn cranial_archive_shuffles_a_graveyard_away_and_draws() {
    for gy in [vec![SHOCK, FOREST, ISLAND], vec![]] {
        let s = Scenario::new()
            .battlefield(P0, &[CRANIAL_ARCHIVE])
            .graveyard(P0, &gy)
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let archive = bf(&s, P0, &CRANIAL_ARCHIVE);
        let i = ability_index(&s, archive, "shuffles their graveyard");
        let s = resolve_top(
            &activate(
                &s,
                P0,
                archive,
                i,
                vec![Target::Player(P0)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        assert_eq!(s.player(P0).graveyard.len(), 0);
        assert_eq!(s.player(P0).library.len(), 3 + gy.len() - 1);
        assert_eq!(s.player(P0).hand.len(), 1);
        assert!(
            s.find_on_battlefield(P0, &CRANIAL_ARCHIVE).is_none(),
            "exiled"
        );
    }
    // It can target an opponent's graveyard too: no draw for them.
    let s = Scenario::new()
        .battlefield(P0, &[CRANIAL_ARCHIVE])
        .graveyard(P1, &[SHOCK])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let archive = bf(&s, P0, &CRANIAL_ARCHIVE);
    let i = ability_index(&s, archive, "shuffles their graveyard");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            archive,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).graveyard.len(), 0);
    assert_eq!(s.player(P0).hand.len(), 1, "you draw");
}

/// Dragon Throne of Tarkir: defender, and a granted ability that gives the
/// other creatures trample and +X/+X, X the equipped creature's power.
#[test]
fn dragon_throne_of_tarkir_pumps_the_team_by_the_wearers_power() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .attached(P0, &DRAGON_THRONE_OF_TARKIR, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(bears, Keyword::Defender));
    let i = ability_index(&s, bears, "Other creatures you control gain trample");
    let s = resolve_top(&activate(&s, P0, bears, i, vec![], Payment::from_pool()).unwrap());
    let (p, t) = (2, 2);
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(p + 2), Some(t + 2)));
    assert!(s.has_keyword(cub, Keyword::Trample));
    assert_eq!(s.power(bears), Some(2), "not itself");
    assert!(!s.has_keyword(bears, Keyword::Trample));
}

/// Ghostfire Blade: +2/+2; equip {3}, {2} less for a colorless creature.
#[test]
fn ghostfire_blade_equips_cheaply_to_colorless_creatures() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[GHOSTFIRE_BLADE, GRIZZLY_BEARS, WITNESS_OF_THE_AGES])
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let s = build();
    let blade = bf(&s, P0, &GHOSTFIRE_BLADE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let witness = bf(&s, P0, &WITNESS_OF_THE_AGES);
    let i = s
        .abilities_of(blade)
        .iter()
        .position(|a| matches!(a, Ability::EquipCostsLess { .. }))
        .unwrap();
    assert!(
        activate(&s, P0, blade, i, vec![obj(bears)], Payment::from_pool()).is_err(),
        "{{3}} for a green creature"
    );
    assert_eq!(
        queries::describe::describe_ability(&s.abilities_of(blade)[i]),
        "Equip {3}"
    );
    assert!(
        queries::can_activate(&s, P0, blade, i),
        "with a target it can pay for"
    );
    let s =
        resolve_top(&activate(&s, P0, blade, i, vec![obj(witness)], Payment::from_pool()).unwrap());
    assert_eq!(s.power(witness), Some(6));
    assert_eq!(s.toughness(witness), Some(6));
    // The full cost for the green one.
    let s = add_mana_to_pool(&build(), ManaType::Colorless, 2);
    let blade = bf(&s, P0, &GHOSTFIRE_BLADE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s =
        resolve_top(&activate(&s, P0, blade, i, vec![obj(bears)], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bears), Some(4));
}

/// Lens of Clarity: you may look at your library's top card and at face-down
/// creatures you don't control; the opponent still can't (ruling).
#[test]
fn lens_of_clarity_shows_the_top_card_and_face_down_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[LENS_OF_CLARITY])
        .hand(P1, &[SAGU_MAULER])
        .mana(P1, ManaType::Colorless, 3)
        .library(P0, &[FOREST, ISLAND])
        .active_player(P1)
        .build();
    let top = s.player(P0).library[0];
    assert!(s.visible_to(top, P0));
    assert!(!s.visible_to(top, P1));
    let id = s.find_in_hand(P1, &SAGU_MAULER).unwrap();
    let s = resolve_top(&act(&s, GameAction::cast(P1, id).payment(morph()).build()));
    let down = *s.battlefield.last().unwrap();
    assert!(s.object(down).unwrap().face_down);
    assert!(
        s.visible_to(down, P0),
        "face-down creature you don't control"
    );
    // Without the Lens P0 can't look.
    let s = Scenario::new()
        .hand(P1, &[SAGU_MAULER])
        .mana(P1, ManaType::Colorless, 3)
        .active_player(P1)
        .build();
    let id = s.find_in_hand(P1, &SAGU_MAULER).unwrap();
    let s = resolve_top(&act(&s, GameAction::cast(P1, id).payment(morph()).build()));
    let down = *s.battlefield.last().unwrap();
    assert!(!s.visible_to(down, P0));
}

/// Witness of the Ages: a 4/4 artifact creature with morph {5}.
#[test]
fn witness_of_the_ages_unmorphs_for_five() {
    let s = Scenario::new()
        .hand(P0, &[WITNESS_OF_THE_AGES])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let id = s.find_in_hand(P0, &WITNESS_OF_THE_AGES).unwrap();
    let s = resolve_top(&act(&s, GameAction::cast(P0, id).payment(morph()).build()));
    let down = *s.battlefield.last().unwrap();
    assert_eq!((s.power(down), s.toughness(down)), (Some(2), Some(2)));
    let s = add_mana_to_pool(&s, ManaType::Colorless, 5);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, down).payment(morph()).build(),
    );
    assert_eq!((s.power(down), s.toughness(down)), (Some(4), Some(4)));
    assert!(
        s.characteristics(down)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
}

/// Briber's Purse: enters with X gem counters; each activation removes one
/// and stops a creature from attacking or blocking this turn.
#[test]
fn bribers_purse_spends_gems_to_stop_attackers() {
    let gem = || CounterKind::Named("gem".into());
    let s = Scenario::new()
        .hand(P0, &[BRIBERS_PURSE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &BRIBERS_PURSE,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let purse = s.find_on_battlefield(P0, &BRIBERS_PURSE).unwrap();
    assert_eq!(s.object(purse).unwrap().counter(&gem()), 2);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, purse, "gem counter");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            purse,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(purse).unwrap().counter(&gem()), 1);
    assert!(s.cant_attack(bears));
}

/// Briber's Purse (ruling): with X = 0 it enters with no gem counters, so
/// its ability can't be activated.
#[test]
fn bribers_purse_for_zero_has_no_gems() {
    let s = Scenario::new()
        .hand(P0, &[BRIBERS_PURSE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &BRIBERS_PURSE,
        vec![],
        0,
        Payment::from_pool(),
    ));
    let purse = s.find_on_battlefield(P0, &BRIBERS_PURSE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, purse, "gem counter");
    assert!(
        activate(
            &s,
            P0,
            purse,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}
