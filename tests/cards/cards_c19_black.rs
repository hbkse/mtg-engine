//! Behaviour tests for the black Commander 2019 (C19) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The creature tokens `p` controls with that name.
fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .count()
}

/// Casting the card in exile for its madness cost (rule 702.35a).
fn madness() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Madness),
        ..Payment::from_pool()
    }
}

/// P1's Shock hits P0's Archfiend of Spite with P1 controlling `theirs`; its
/// trigger resolves.
fn spited(theirs: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ARCHFIEND_OF_SPITE])
        .battlefield(P1, theirs)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let fiend = bf(&s, P0, &ARCHFIEND_OF_SPITE);
    let s = play(&s, P1, &SHOCK, vec![Target::Object(fiend)]);
    assert_eq!(s.stack.len(), 1);
    resolve_top(&s)
}

/// Archfiend of Spite: the source's controller sacrifices as many
/// permanents as the damage, or loses that much life; all or nothing, and
/// only life with too few permanents.
#[test]
fn archfiend_of_spite_costs_permanents_or_life() {
    let s = spited(&[FOREST, FOREST, GRIZZLY_BEARS]);
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![forests[0]],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let paid = choose(&s, P1, forests);
    assert_eq!(paid.player(P1).life, 20);
    assert_eq!(paid.permanents_controlled_by(P1).len(), 1);
    let refused = choose(&s, P1, vec![]);
    assert_eq!(refused.player(P1).life, 18);
    assert_eq!(refused.permanents_controlled_by(P1).len(), 3);

    let s = spited(&[FOREST]);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.permanents_controlled_by(P1).len(), 1);
}

/// Archfiend of Spite: a source you control doesn't trigger it, and it can
/// be cast for its madness cost.
#[test]
fn archfiend_of_spite_ignores_your_sources_and_has_madness() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHFIEND_OF_SPITE])
        .hand(P0, &[SHOCK, ARCHFIEND_OF_SPITE])
        .permanent(P0, discarder())
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 5)
        .build();
    let fiend = bf(&s, P0, &ARCHFIEND_OF_SPITE);
    let red = Payment {
        pool: Some(vec![0]),
        ..Payment::from_pool()
    };
    let hit = resolve_top(&cast(&s, P0, &SHOCK, vec![Target::Object(fiend)], red));
    assert!(hit.stack.is_empty());
    let card = s.find_in_hand(P0, &ARCHFIEND_OF_SPITE).unwrap();
    let discarder = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    let discard = Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, discarder, 0, vec![], discard).unwrap());
    let card = exiled(&s, &ARCHFIEND_OF_SPITE);
    let s = settle(&cast_from(&s, P0, card, vec![], madness()).unwrap());
    assert_eq!(s.find_all_on_battlefield(P0, &ARCHFIEND_OF_SPITE).len(), 2);
}

/// Bone Miser: a Zombie for a creature card, {B}{B} for a land card, a card
/// for anything else. An artifact creature card is only a creature card, and
/// the land's mana comes from the stack.
#[test]
fn bone_miser_pays_for_each_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[BONE_MISER])
        .permanent(P0, discarder())
        .hand(P0, &[ORNITHOPTER, FOREST, SHOCK])
        .unknown_library(P0, 5)
        .build();
    let discard = |s: &GameState, card: &OracleId| {
        let discarder = s.find_on_battlefield_named(P0, "Discarder").unwrap();
        let payment = Payment {
            additional: vec![AdditionalCost::Discard(s.find_in_hand(P0, card).unwrap())],
            ..Payment::default()
        };
        let s = activate(s, P0, discarder, 0, vec![], payment).unwrap();
        assert_eq!(s.stack.len(), 2, "one ability triggered");
        assert_eq!(s.player(P0).mana_pool.total(), 0);
        settle(&s)
    };
    let s1 = discard(&s, &ORNITHOPTER);
    assert_eq!(tokens_named(&s1, P0, "Zombie Token"), 1);
    assert_eq!(s1.player(P0).hand.len(), 2);
    let s2 = discard(&s, &FOREST);
    assert_eq!(s2.player(P0).mana_pool.total(), 2);
    let s3 = discard(&s, &SHOCK);
    assert_eq!(s3.player(P0).hand.len(), 3);
    assert_eq!(tokens_named(&s3, P0, "Zombie Token"), 0);
}

/// Curse of Fool's Wisdom: each card the enchanted player draws costs them
/// 2 life and gains you 2; your own draws nothing.
#[test]
fn curse_of_fools_wisdom_taxes_draws() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_FOOLS_WISDOM, DIVINATION])
        .hand(P1, &[THINK_TWICE])
        .mana(P0, ManaType::Black, 6)
        .mana(P1, ManaType::Blue, 2)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = play(&s, P0, &CURSE_OF_FOOLS_WISDOM, vec![Target::Player(P1)]);
    let s = Scenario::new().mana(P0, ManaType::Blue, 3).add_to(&s);
    let s = play(&s, P0, &DIVINATION, vec![]);
    assert!(s.stack.is_empty());
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&play(&s, P1, &THINK_TWICE, vec![]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
    // Two cards are two triggers.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!((s.player(P0).life, s.player(P1).life), (24, 16));
}

/// Gift of Doom face down beside a creature of P0's and three of P1's:
/// Hill Giant, White Knight (protection from black) and Slippery Bogle.
fn gift_face_down() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT, WHITE_KNIGHT, GLADECOVER_SCOUT])
        .hand(P0, &[GIFT_OF_DOOM])
        .mana(P0, ManaType::Black, 3)
        .build();
    play_face_down(&s, P0, &GIFT_OF_DOOM)
}

/// Turns the permanent face up, sacrificing `victim`.
fn turn_up(s: &GameState, gift: ObjectId, victim: ObjectId) -> Result<GameState, InvalidAction> {
    let action = GameAction::TurnFaceUp {
        player: P0,
        permanent: gift,
        payment: Payment {
            alternative: Some(AlternativeCost::Morph),
            ..sacrificing(victim)
        },
        x: 0,
    };
    apply(s, action, &ApplyFlags::NONE)
}

/// Gift of Doom: turned face up by sacrificing another creature, it may be
/// attached to a creature it can enchant, without targeting it: a hexproof
/// one, not one with protection from black. Nothing can be done in between.
#[test]
fn gift_of_doom_attaches_as_it_turns_face_up() {
    let (s, gift) = gift_face_down();
    assert_eq!(pt(&s, gift), (2, 2));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(turn_up(&s, gift, gift).is_err(), "another creature");
    let s = turn_up(&s, gift, bears).unwrap();
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::ChooseObjects { candidates, .. },
        }) => candidates.clone(),
        other => panic!("{other:?}"),
    };
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let scout = bf(&s, P1, &GLADECOVER_SCOUT);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!(candidates.len(), 3, "not the White Knight, nor itself");
    assert!([angel, scout, giant].iter().all(|c| candidates.contains(c)));
    let ours = choose(&s, P0, vec![angel]);
    assert!(ours.has_keyword(angel, Keyword::Deathtouch));
    assert!(ours.has_keyword(angel, Keyword::Indestructible));
    assert_eq!(ours.priority, Some(P0));
    let theirs = choose(&s, P0, vec![scout]);
    assert!(theirs.has_keyword(scout, Keyword::Deathtouch));
    // Attached to nothing, it's put into its owner's graveyard (704.5m).
    let none = choose(&s, P0, vec![]);
    assert!(none.find_in_graveyard(P0, &GIFT_OF_DOOM).is_some());
}

/// Gift of Doom cast as the Aura it is.
#[test]
fn gift_of_doom_cast_face_up() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GIFT_OF_DOOM])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &GIFT_OF_DOOM, vec![Target::Object(bears)]);
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
}

/// Mire in Misery: the opponent chooses a creature or an enchantment of
/// theirs, not another permanent; yours are safe.
#[test]
fn mire_in_misery_takes_a_creature_or_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, GLORIOUS_ANTHEM, FOREST])
        .hand(P0, &[MIRE_IN_MISERY])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = play(&s, P0, &MIRE_IN_MISERY, vec![]);
    let (forest, anthem) = (bf(&s, P1, &FOREST), bf(&s, P1, &GLORIOUS_ANTHEM));
    let pick = |objects| GameAction::ChooseObjects {
        player: P1,
        objects,
    };
    assert!(apply(&s, pick(vec![forest]), &ApplyFlags::NONE).is_err());
    assert!(apply(&s, pick(vec![]), &ApplyFlags::NONE).is_err());
    let s = act(&s, pick(vec![anthem]));
    assert!(s.find_in_graveyard(P1, &GLORIOUS_ANTHEM).is_some());
    assert_eq!(s.permanents_controlled_by(P1).len(), 2);
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
}

/// Nightmare Unmaking: with two cards left in hand, one mode exiles the
/// creatures with power 3 or more, the other those with power 1 or less;
/// power 2 is neither.
#[test]
fn nightmare_unmaking_measures_your_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, ORNITHOPTER, LLANOWAR_ELVES])
        .hand(P0, &[NIGHTMARE_UNMAKING, FOREST, FOREST])
        .mana(P0, ManaType::Black, 5)
        .build();
    let card = s.find_in_hand(P0, &NIGHTMARE_UNMAKING).unwrap();
    let left = |mode: usize| {
        let action = GameAction::cast(P0, card)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build();
        let s = resolve_top(&act(&s, action));
        let mut names: Vec<String> = s.permanents().map(|o| o.card.name.to_string()).collect();
        names.sort();
        assert_eq!(s.exile.len(), 5 - names.len(), "exiled, not destroyed");
        names
    };
    assert_eq!(left(0), ["Grizzly Bears", "Llanowar Elves", "Ornithopter"]);
    assert_eq!(left(1), ["Grizzly Bears", "Hill Giant", "Serra Angel"]);
}

/// Thieving Amalgam: at the opponent's upkeep you manifest the top card of
/// their library, which they can't look at; as it dies, they lose 2 life and
/// you gain 2. A creature you own doesn't count.
#[test]
fn thieving_amalgam_steals_and_drains() {
    let s = Scenario::new()
        .battlefield(P0, &[THIEVING_AMALGAM, GRIZZLY_BEARS])
        .hand(P1, &[SHOCK, SHOCK])
        .library(P1, &[HILL_GIANT, FOREST, FOREST])
        .unknown_library(P0, 5)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!((s.turn.number, s.turn.step), (2, Step::Upkeep));
    let s = settle(&s);
    let manifest = s
        .permanents()
        .find(|o| o.face_down)
        .map(|o| (o.id, o.controller, o.owner))
        .unwrap();
    assert_eq!((manifest.1, manifest.2), (P0, P1));
    assert_eq!(pt(&s, manifest.0), (2, 2));
    assert_eq!(s.player(P1).library.len(), 2);
    let s = Scenario::new().mana(P1, ManaType::Red, 2).add_to(&s);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P1, &SHOCK, vec![Target::Object(bears)]);
    assert!(s.stack.is_empty());
    let s = settle(&play(&s, P1, &SHOCK, vec![Target::Object(manifest.0)]));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}
