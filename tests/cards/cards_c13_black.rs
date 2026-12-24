//! Behaviour tests for the black cards of Commander 2013 (c13).

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Baleful Force: "At the beginning of each upkeep, you draw a card and you
/// lose 1 life."
#[test]
fn baleful_force_trades_life_for_cards_each_upkeep() {
    for player in [P0, P1] {
        let s = at_upkeep_of(Scenario::new().battlefield(P0, &[BALEFUL_FORCE]), player);
        let s = resolve_top(&s);
        assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (19, 1));
        assert_eq!((s.player(P1).life, s.player(P1).hand.len()), (20, 0));
        assert!(s.stack.is_empty());
    }
}

/// Curse of Shallow Graves: "Whenever a player attacks enchanted player with
/// one or more creatures, that attacking player may create a tapped 2/2 black
/// Zombie creature token." Not for attacking a planeswalker (the ruling).
#[test]
fn curse_of_shallow_graves_raises_a_tapped_zombie() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_SHALLOW_GRAVES])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[CHANDRA_NALAAR])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CURSE_OF_SHALLOW_GRAVES,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let chandra = AttackTarget::Planeswalker(bf(&s, P1, &CHANDRA_NALAAR));
    let s = to_declare_attackers(&s);
    let at_chandra = vec![AttackDeclaration {
        attacker: bears,
        target: chandra,
    }];
    let quiet = act(&s, GameAction::declare_attackers(P0, at_chandra).build());
    assert!(quiet.stack.is_empty());
    let s = attack(&s, P0, &[bears, giant], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let no = option(&s, P0, 0);
    assert!(!no.permanents().any(|o| o.card.is_token));
    let yes = option(&s, P0, 1);
    let zombie = yes.permanents().find(|o| o.card.is_token).unwrap();
    assert!(zombie.tapped && zombie.controller == P0 && zombie.attacking.is_none());
    assert_eq!(pt(&yes, zombie.id), (2, 2));
}

/// Curse of Shallow Graves on its own caster: the opponent who attacks makes
/// the Zombie, and it's their choice.
#[test]
fn curse_of_shallow_graves_serves_whoever_attacks() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_SHALLOW_GRAVES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CURSE_OF_SHALLOW_GRAVES,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P1, &[bears], P0);
    let s = option(&resolve_top(&s), P1, 1);
    let zombie = s.permanents().find(|o| o.card.is_token).unwrap();
    assert_eq!(zombie.controller, P1);
}

/// Fell Shepherd: "Whenever this creature deals combat damage to a player,
/// you may return to your hand all creature cards that were put into your
/// graveyard from the battlefield this turn." Those that died in the same
/// damage too, not a discarded one (the rulings).
#[test]
fn fell_shepherd_brings_back_what_fell_this_turn() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FELL_SHEPHERD, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[SERRA_ANGEL])
        .graveyard_this_turn(P0, &[ELVISH_VISIONARY])
        .build();
    let (shepherd, bears) = (bf(&s, P0, &FELL_SHEPHERD), bf(&s, P0, &GRIZZLY_BEARS));
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = to_declare_blockers(&attack(&s, P0, &[shepherd, bears], P1));
    let s = block(&s, P1, giant, bears);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&s);
    let yes = option(&s, P0, 1);
    assert!(yes.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(yes.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert!(yes.find_in_graveyard(P0, &ELVISH_VISIONARY).is_some());
    let no = option(&s, P0, 0);
    assert!(no.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Fell Shepherd: "{B}, Sacrifice another creature: Target creature gets
/// -2/-2 until end of turn."
#[test]
fn fell_shepherd_feeds_on_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[FELL_SHEPHERD, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let (shepherd, bears) = (bf(&s, P0, &FELL_SHEPHERD), bf(&s, P0, &GRIZZLY_BEARS));
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, shepherd, "Sacrifice another");
    let feed = |target, fed| {
        activate(
            &s,
            P0,
            shepherd,
            i,
            vec![Target::Object(target)],
            sacrificing(fed),
        )
    };
    assert!(feed(giant, shepherd).is_err());
    let s2 = resolve_top(&feed(giant, bears).unwrap());
    assert_eq!(pt(&s2, giant), (1, 1));
    // The sacrificed creature may be the target (the first ruling).
    let s2 = resolve_top(&feed(bears, bears).unwrap());
    assert!(s2.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Hooded Horror: "This creature can't be blocked as long as defending player
/// controls the most creatures or is tied for the most."
#[test]
fn hooded_horror_slips_past_the_biggest_army() {
    for (yours, theirs, blocked) in [
        (&[][..], &[HILL_GIANT][..], false),
        (&[], &[HILL_GIANT, SERRA_ANGEL], false),
        (&[ORNITHOPTER], &[HILL_GIANT], true),
    ] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HOODED_HORROR])
            .battlefield(P0, yours)
            .battlefield(P1, theirs)
            .build();
        let (horror, giant) = (bf(&s, P0, &HOODED_HORROR), bf(&s, P1, &HILL_GIANT));
        let s = attack(&s, P0, &[horror], P1);
        let s = advance_until(&s, |s| s.turn.step == Step::DeclareBlockers);
        let result = match s.pending {
            Some(_) => try_declare_blocks(&s, P1, &[(giant, horror)]).is_ok(),
            None => false,
        };
        assert_eq!(result, blocked);
    }
}

/// Price of Knowledge: "Players have no maximum hand size. At the beginning
/// of each opponent's upkeep, this enchantment deals damage to that player
/// equal to the number of cards in that player's hand."
#[test]
fn price_of_knowledge_charges_opponents_for_their_hands() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[PRICE_OF_KNOWLEDGE])
            .unknown_hand(P0, 9)
            .unknown_hand(P1, 8)
    };
    let s = at_upkeep_of(position(), P1);
    // P0 ended their turn with nine cards.
    assert_eq!(s.player(P0).hand.len(), 9);
    let s = resolve_top(&s);
    assert_eq!((s.player(P1).life, s.player(P0).life), (12, 20));
    let s = at_upkeep_of(position(), P0);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).hand.len(), 8);
}

/// Tempt with Immortality: "Return a creature card from your graveyard to the
/// battlefield. Each opponent may return a creature card from their graveyard
/// to the battlefield. For each opponent who does, return a creature card
/// from your graveyard to the battlefield."
#[test]
fn tempt_with_immortality_raises_a_second_if_they_accept() {
    let start = |yours: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[TEMPT_WITH_IMMORTALITY])
            .graveyard(P0, yours)
            .graveyard(P1, theirs)
            .mana(P0, ManaType::Black, 5)
            .build();
        let s = cast(
            &s,
            P0,
            &TEMPT_WITH_IMMORTALITY,
            vec![],
            Payment::from_pool(),
        );
        resolve_top(&s)
    };
    let s = start(
        &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL, SHOCK],
        &[SAVANNAH_LIONS, SOL_RING],
    );
    let in_yard = |s: &GameState, p, card: &OracleId| s.find_in_graveyard(p, card).unwrap();
    let s = choose(&s, P0, vec![in_yard(&s, P0, &HILL_GIANT)]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let no = choose(&s, P1, vec![]);
    assert!(no.pending.is_none());
    assert!(no.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    let yes = choose(&s, P1, vec![in_yard(&s, P1, &SAVANNAH_LIONS)]);
    let yes = choose(&yes, P0, vec![in_yard(&yes, P0, &SERRA_ANGEL)]);
    assert!(yes.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
    assert!(yes.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(yes.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(yes.pending.is_none());
    // Nothing of theirs to return: they can't accept.
    let s = start(&[GRIZZLY_BEARS, HILL_GIANT], &[SOL_RING]);
    let s = choose(&s, P0, vec![in_yard(&s, P0, &HILL_GIANT)]);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}
