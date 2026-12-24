//! Behaviour tests for the green Wilds of Eldraine Commander (WOC) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The player's permanents with this name (tokens too).
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().name == name)
        .collect()
}

/// The cards offered by a "choose cards" decision.
fn offered(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a choice of cards, got {other:?}"),
    }
}

/// Giant Inheritance: "Enchanted creature gets +5/+5 and has 'Whenever this
/// creature attacks, create a Monster Role token attached to up to one target
/// attacking creature.'"
#[test]
fn giant_inheritance_makes_monsters() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .attached(P0, &GIANT_INHERITANCE, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!(pt(&s, bears), (7, 7));
    let s = attack(&s, P0, &[bears, angel], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an attacking creature"
    );
    // "Up to one": none, and no Role.
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(named(&none, P0, "Monster").is_empty());

    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    let roles = named(&s, P0, "Monster");
    assert_eq!(roles.len(), 1);
    assert_eq!(s.object(roles[0]).unwrap().attached_to, Some(angel));
    assert_eq!(pt(&s, angel), (5, 5));
    assert!(s.has_keyword(angel, Keyword::Trample));
}

/// Giant Inheritance: "When this Aura is put into a graveyard from the
/// battlefield, return it to its owner's hand."
#[test]
fn giant_inheritance_returns_to_hand() {
    let s = Scenario::new()
        .attached(P0, &GIANT_INHERITANCE, P1, &GRIZZLY_BEARS)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![Target::Object(bears)]));
    assert!(s.find_in_hand(P0, &GIANT_INHERITANCE).is_some());
}

/// Ruling: countered by its illegal target, it goes to the graveyard from the
/// stack and doesn't return.
#[test]
fn giant_inheritance_from_the_stack_stays_in_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GIANT_INHERITANCE])
        .mana(P0, ManaType::Green, 5)
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .build();
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let s = cast(
        &s,
        P0,
        &GIANT_INHERITANCE,
        vec![bears],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&play(&s, P1, &MURDER, vec![bears]));
    assert!(s.find_in_graveyard(P0, &GIANT_INHERITANCE).is_some());
}

/// Knickknack Ouphe: "This creature enters with X +1/+1 counters on it. When
/// this creature enters, reveal the top X cards of your library. You may put
/// any number of Aura cards with mana value X or less from among them onto
/// the battlefield. Then put all cards revealed this way that weren't put
/// onto the battlefield on the bottom of your library in a random order."
#[test]
fn knickknack_ouphe_puts_cheap_auras_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[KNICKKNACK_OUPHE])
        .mana(P0, ManaType::Green, 4)
        .battlefield(P1, &[HILL_GIANT])
        .library(
            P0,
            &[HOLY_STRENGTH, CONTROL_MAGIC, GRIZZLY_BEARS, PACIFISM, SHOCK],
        )
        .build();
    let strength = find_in_library(&s, P0, &HOLY_STRENGTH).unwrap();
    let s = cast_x(&s, P0, &KNICKKNACK_OUPHE, vec![], 3, Payment::from_pool());
    let s = resolve_top(&s);
    let ouphe = bf(&s, P0, &KNICKKNACK_OUPHE);
    assert_eq!(pt(&s, ouphe), (4, 4));
    let s = resolve_top(&s);
    // Control Magic's mana value is 4, Pacifism is the fourth card.
    assert_eq!(offered(&s), vec![strength]);

    let none = choose(&s, P0, vec![]);
    assert_eq!(none.player(P0).library.len(), 5);
    assert!(none.find_on_battlefield(P0, &HOLY_STRENGTH).is_none());

    let s = choose(&s, P0, vec![strength]);
    // You choose what it enchants as it enters.
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = choose(&s, P0, vec![giant]);
    let aura = bf(&s, P0, &HOLY_STRENGTH);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(giant));
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 4);
    assert_eq!(
        s.object(library[0]).unwrap().card.name,
        "Pacifism",
        "the revealed cards are on the bottom"
    );
}

/// X is 0: nothing is revealed.
#[test]
fn knickknack_ouphe_for_zero() {
    let s = Scenario::new()
        .hand(P0, &[KNICKKNACK_OUPHE])
        .mana(P0, ManaType::Green, 1)
        .library(P0, &[HOLY_STRENGTH])
        .build();
    let s = cast_x(&s, P0, &KNICKKNACK_OUPHE, vec![], 0, Payment::from_pool());
    let s = resolve_stack(&s);
    assert!(s.pending.is_none());
    assert_eq!(pt(&s, bf(&s, P0, &KNICKKNACK_OUPHE)), (1, 1));
}

/// P0 has cast a Loamcrafter Faun with two Forests and a Shock in hand; its
/// first ability is asking what to discard.
fn faun_asks() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[LOAMCRAFTER_FAUN, FOREST, FOREST, SHOCK])
        .mana(P0, ManaType::Green, 3)
        .graveyard(
            P0,
            &[GRIZZLY_BEARS, SERRA_ANGEL, HOLY_STRENGTH, OPT, PLAINS],
        )
        .build();
    resolve_top(&play(&s, P0, &LOAMCRAFTER_FAUN, vec![]))
}

/// Loamcrafter Faun: "When this creature enters, you may discard one or more
/// land cards. When you do, return up to that many target nonland permanent
/// cards from your graveyard to your hand."
#[test]
fn loamcrafter_faun_trades_lands_for_permanents() {
    let s = faun_asks();
    let lands = offered(&s);
    assert_eq!(lands.len(), 2, "land cards only");
    let s = choose(&s, P0, lands);
    let card = |c: &OracleId| Target::Object(s.find_in_graveyard(P0, c).unwrap());
    let (bears, angel, aura) = (
        card(&GRIZZLY_BEARS),
        card(&SERRA_ANGEL),
        card(&HOLY_STRENGTH),
    );
    let refused = |targets: Vec<Target>| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets,
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(refused(vec![bears, angel, aura]), "two lands: up to two");
    assert!(refused(vec![card(&OPT)]), "a permanent card");
    assert!(refused(vec![card(&PLAINS)]), "a nonland card");
    let s = resolve_top(&choose_targets(&s, P0, vec![bears, aura]));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &HOLY_STRENGTH).is_some());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Discarding nothing, there's no second ability.
#[test]
fn loamcrafter_faun_may_discard_nothing() {
    let s = choose(&faun_asks(), P0, vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Timber Paladin: 3/3 enchanted by exactly one Aura; 5/5 and vigilance by
/// exactly two; 10/10, vigilance and trample by three or more.
#[test]
fn timber_paladin_grows_with_its_auras() {
    use Keyword::{Trample, Vigilance};
    for (auras, size, vigilance, trample) in [
        (0, 1, false, false),
        (1, 3, false, false),
        (2, 5, true, false),
        (3, 10, true, true),
        (4, 10, true, true),
    ] {
        // An Equipment isn't an Aura, and an opponent's Aura counts.
        let mut s = Scenario::new().battlefield(P0, &[TIMBER_PALADIN]).attached(
            P0,
            &LIGHTNING_GREAVES,
            P0,
            &TIMBER_PALADIN,
        );
        for i in 0..auras {
            s = s.attached(if i == 0 { P1 } else { P0 }, &FLIGHT, P0, &TIMBER_PALADIN);
        }
        let s = s.build();
        let paladin = bf(&s, P0, &TIMBER_PALADIN);
        assert_eq!(pt(&s, paladin), (size, size), "{auras} Auras");
        assert_eq!(s.has_keyword(paladin, Vigilance), vigilance);
        assert_eq!(s.has_keyword(paladin, Trample), trample);
    }
}

/// Rule 701.9c: land cards a replacement effect exiles instead were still
/// discarded.
#[test]
fn loamcrafter_faun_counts_lands_discarded_into_exile() {
    let mut s = Scenario::new()
        .battlefield(P1, &[LEYLINE_OF_THE_VOID])
        .add_to(&faun_asks());
    let lands = offered(&s);
    s = choose(&s, P0, lands);
    assert_eq!(exiled_owned_by(&s, P0).len(), 2);
    let targets = [&GRIZZLY_BEARS, &SERRA_ANGEL]
        .map(|c| Target::Object(s.find_in_graveyard(P0, c).unwrap()))
        .to_vec();
    let s = resolve_top(&choose_targets(&s, P0, targets));
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Ruling: an Aura that can't be attached to anything can't be chosen.
#[test]
fn knickknack_ouphe_doesnt_offer_an_aura_with_nothing_to_enchant() {
    let s = Scenario::new()
        .hand(P0, &[KNICKKNACK_OUPHE])
        .mana(P0, ManaType::Green, 3)
        // Wild Growth enchants a land.
        .library(P0, &[WILD_GROWTH, HOLY_STRENGTH])
        .build();
    let strength = find_in_library(&s, P0, &HOLY_STRENGTH).unwrap();
    let s = cast_x(&s, P0, &KNICKKNACK_OUPHE, vec![], 2, Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(offered(&s), vec![strength]);
}
