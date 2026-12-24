//! Behaviour tests for the colorless Dragons of Tarkir (DTK) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Rules 301.5c, 701.3b: it can be attached only to a creature with
/// toughness 4 or greater; equipped, +3/+0 and trample.
#[test]
fn gate_smasher_equips_only_big_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GATE_SMASHER, GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P0, &[PLAINS; 6])
        .build();
    let smasher = s.find_on_battlefield(P0, &GATE_SMASHER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let index = ability_index(&s, smasher, "Equip");
    let s2 = resolve_top(
        &activate(
            &s,
            P0,
            smasher,
            index,
            vec![Target::Object(bears)],
            Payment::tap(&plains[..3]),
        )
        .unwrap(),
    );
    assert_eq!(s2.object(smasher).unwrap().attached_to, None);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            smasher,
            index,
            vec![Target::Object(angel)],
            Payment::tap(&plains[3..]),
        )
        .unwrap(),
    );
    assert_eq!(s.object(smasher).unwrap().attached_to, Some(angel));
    assert_eq!(s.power(angel), Some(7));
    assert!(s.has_keyword(angel, Keyword::Trample));
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn pool(mut sc: Scenario, p: PlayerId, cost: &str) -> Scenario {
    for part in cost.split('{').skip(1) {
        let sym = part.trim_end_matches('}');
        let (ty, n) = match sym {
            "W" => (ManaType::White, 1),
            "U" => (ManaType::Blue, 1),
            "B" => (ManaType::Black, 1),
            "R" => (ManaType::Red, 1),
            "G" => (ManaType::Green, 1),
            n => (ManaType::Colorless, n.parse().unwrap()),
        };
        sc = sc.mana(p, ty, n);
    }
    sc
}

// ------------------------------------------------------------------ colorless

/// Scion of Ugin: a colorless 4/4 flier.
#[test]
fn scion_of_ugin_is_a_colorless_flying_dragon() {
    let s = Scenario::new().battlefield(P0, &[SCION_OF_UGIN]).build();
    let id = bf(&s, P0, &SCION_OF_UGIN);
    assert!(s.has_keyword(id, Keyword::Flying));
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(4)));
}

/// Ancestral Statue: returns a nonland permanent you control (itself if it's
/// the only one, ruling).
#[test]
fn ancestral_statue_returns_a_nonland_permanent() {
    let s = Scenario::new()
        .hand(P0, &[ANCESTRAL_STATUE])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ANCESTRAL_STATUE,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        let c = bf(&s, P0, &ANCESTRAL_STATUE);
        settle(&choose(&s, P0, vec![c]))
    } else {
        s
    };
    assert!(
        s.find_in_hand(P0, &ANCESTRAL_STATUE).is_some(),
        "bounced itself"
    );
    let s = Scenario::new()
        .hand(P0, &[ANCESTRAL_STATUE])
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &ANCESTRAL_STATUE,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose(&s, P0, vec![bears]));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(on_bf(&s, P0, &FOREST) && on_bf(&s, P0, &ANCESTRAL_STATUE));
}

/// The monuments: tap for either of two colors; become a 4/4 flying Dragon
/// artifact creature of those colors until end of turn.
#[test]
fn monuments_make_mana_and_become_dragons() {
    use ManaType::*;
    for (card, cols, cost) in [
        (ATARKA_MONUMENT, [Red, Green], "{4}{R}{G}"),
        (DROMOKA_MONUMENT, [Green, White], "{4}{G}{W}"),
        (KOLAGHAN_MONUMENT, [Black, Red], "{4}{B}{R}"),
        (OJUTAI_MONUMENT, [White, Blue], "{4}{W}{U}"),
        (SILUMGAR_MONUMENT, [Blue, Black], "{4}{U}{B}"),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let m = bf(&s, P0, &card);
        for c in cols {
            let after = activate_for_mana(&s, P0, m, 0, Payment::default(), c).unwrap();
            assert_eq!(after.player(P0).mana_pool.get(c), 1, "{card}");
        }
        let s = pool(Scenario::new(), P0, cost)
            .battlefield(P0, std::slice::from_ref(&card))
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let m = bf(&s, P0, &card);
        let i = ability_index(&s, m, "becomes a 4/4");
        assert_eq!(s.power(m), None, "not a creature yet");
        let s = resolve_top(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
        assert_eq!((s.power(m), s.toughness(m)), (Some(4), Some(4)), "{card}");
        assert!(s.has_keyword(m, Keyword::Flying));
        let ch = s.characteristics(m).unwrap();
        assert!(ch.subtypes.iter().any(|t| t == "Dragon"));
        assert_eq!(ch.colors.len(), 2);
        let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
        assert_eq!(s.power(m), None, "back to an artifact");
    }
}

/// Custodian of the Trove: defender, enters tapped.
#[test]
fn custodian_of_the_trove_enters_tapped_with_defender() {
    let s = Scenario::new()
        .hand(P0, &[CUSTODIAN_OF_THE_TROVE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &CUSTODIAN_OF_THE_TROVE,
        vec![],
        Payment::from_pool(),
    ));
    let c = bf(&s, P0, &CUSTODIAN_OF_THE_TROVE);
    assert!(s.object(c).unwrap().tapped);
    assert!(s.has_keyword(c, Keyword::Defender));
    assert_eq!((s.power(c), s.toughness(c)), (Some(2), Some(5)));
}

/// Dragonloft Idol: +1/+1, flying and trample while you control a Dragon
/// (itself isn't one).
#[test]
fn dragonloft_idol_needs_a_dragon() {
    let s = Scenario::new().battlefield(P0, &[DRAGONLOFT_IDOL]).build();
    let idol = bf(&s, P0, &DRAGONLOFT_IDOL);
    assert_eq!((s.power(idol), s.toughness(idol)), (Some(3), Some(3)));
    assert!(!s.has_keyword(idol, Keyword::Flying));
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONLOFT_IDOL, SCION_OF_UGIN])
        .build();
    let idol = bf(&s, P0, &DRAGONLOFT_IDOL);
    assert_eq!((s.power(idol), s.toughness(idol)), (Some(4), Some(4)));
    assert!(s.has_keyword(idol, Keyword::Flying) && s.has_keyword(idol, Keyword::Trample));
    // An opponent's Dragon doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONLOFT_IDOL])
        .battlefield(P1, &[SCION_OF_UGIN])
        .build();
    let idol = bf(&s, P0, &DRAGONLOFT_IDOL);
    assert_eq!(s.power(idol), Some(3));
}

/// Keeper of the Lens: look at face-down creatures you don't control.
#[test]
fn keeper_of_the_lens_shows_face_down_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[KEEPER_OF_THE_LENS])
        .hand(P1, &[SAGU_MAULER])
        .mana(P1, ManaType::Colorless, 3)
        .active_player(P1)
        .build();
    let id = s.find_in_hand(P1, &SAGU_MAULER).unwrap();
    let morph = Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    };
    let s = resolve_top(&act(&s, GameAction::cast(P1, id).payment(morph).build()));
    let down = *s.battlefield.last().unwrap();
    assert!(s.visible_to(down, P0));
    let keeper = bf(&s, P0, &KEEPER_OF_THE_LENS);
    assert_eq!((s.power(keeper), s.toughness(keeper)), (Some(1), Some(2)));
}

/// Spidersilk Net: +0/+2 and reach.
#[test]
fn spidersilk_net_gives_toughness_and_reach() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[SPIDERSILK_NET])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let net = bf(&s, P0, &SPIDERSILK_NET);
    let i = ability_index(&s, net, "Equip");
    let s = resolve_top(&activate(&s, P0, net, i, vec![obj(bears)], Payment::from_pool()).unwrap());
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Reach));
}

/// Stormrider Rig: +1/+1; a creature you control entering may be equipped.
#[test]
fn stormrider_rig_attaches_to_entering_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[STORMRIDER_RIG])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let rig = bf(&s, P0, &STORMRIDER_RIG);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = settle(&s);
    let s = if s.pending.is_some() {
        settle(&option(&s, P0, 1))
    } else {
        s
    };
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(s.object(rig).unwrap().attached_to, Some(bears));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
}

/// Tapestry of the Ages: draw only after casting a noncreature spell this turn.
#[test]
fn tapestry_of_the_ages_needs_a_noncreature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[TAPESTRY_OF_THE_AGES])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 5)
        .build();
    let t = bf(&s, P0, &TAPESTRY_OF_THE_AGES);
    let i = ability_index(&s, t, "Draw a card");
    assert!(
        activate(&s, P0, t, i, vec![], Payment::from_pool()).is_err(),
        "nothing cast"
    );
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(
        activate(&s, P0, t, i, vec![], Payment::from_pool()).is_err(),
        "a creature spell doesn't count"
    );
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&activate(&s, P0, t, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
}
