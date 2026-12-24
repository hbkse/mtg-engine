//! Behaviour tests for the red Commander Masters (CMM) cards, each checked
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn loyalty(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counters[&CounterKind::Loyalty]
}

fn postcombat(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::PostcombatMain)
}

/// Capricious Sliver: Sliver creatures you control have "Whenever this
/// creature deals combat damage to a player, exile the top card of your
/// library. You may play that card this turn."
#[test]
fn capricious_sliver_lets_slivers_that_connect_play_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPRICIOUS_SLIVER, METALLIC_SLIVER, GRIZZLY_BEARS])
        .battlefield(P1, &[METALLIC_SLIVER])
        .library(P0, &[FOREST, SHOCK])
        .unknown_library(P1, 2)
        .build();
    let has = |id| {
        s.abilities_of(id)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(_)))
    };
    assert!(has(bf(&s, P0, &CAPRICIOUS_SLIVER)));
    assert!(!has(bf(&s, P1, &METALLIC_SLIVER)));
    assert!(!has(bf(&s, P0, &GRIZZLY_BEARS)));
    let s = resolve_top(&hit_unblocked(&s, bf(&s, P0, &METALLIC_SLIVER)));
    let forest = exiled(&s, &FOREST);
    let s = postcombat(&s);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    bf(&s, P0, &FOREST);
}

/// Chandra, Legacy of Fire: at your end step, X damage to each opponent,
/// where X is the number of planeswalkers you control; +1: {R} for each.
#[test]
fn chandra_legacy_of_fire_counts_your_planeswalkers() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_LEGACY_OF_FIRE, JACE_BELEREN])
        .battlefield(P1, &[JACE_BELEREN])
        .build();
    let s = resolve_stack(&use_ability(&s, P0, &CHANDRA_LEGACY_OF_FIRE, "+1", vec![]).unwrap());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    assert_eq!(loyalty(&s, bf(&s, P0, &CHANDRA_LEGACY_OF_FIRE)), 4);
    let s = through_end_step(&s);
    assert_eq!(s.player(P1).life, 18);
}

/// Chandra, 0: "Remove a loyalty counter from each of any number of
/// permanents you control. Exile that many cards from the top of your
/// library. You may play them this turn."
#[test]
fn chandra_legacy_of_fire_trades_loyalty_for_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_LEGACY_OF_FIRE, JACE_BELEREN, GRIZZLY_BEARS])
        .battlefield(P1, &[JACE_BELEREN])
        .library(P0, &[FOREST, SHOCK, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let (chandra, jace) = (
        bf(&s, P0, &CHANDRA_LEGACY_OF_FIRE),
        bf(&s, P0, &JACE_BELEREN),
    );
    let s = resolve_top(&use_ability(&s, P0, &CHANDRA_LEGACY_OF_FIRE, "0:", vec![]).unwrap());
    // None: no card.
    let none = choose(&s, P0, vec![]);
    assert!(none.exile.is_empty());
    assert_eq!(loyalty(&none, chandra), 3);
    let s = choose(&s, P0, vec![chandra, jace]);
    assert_eq!((loyalty(&s, chandra), loyalty(&s, jace)), (2, 2));
    assert_eq!(s.exile.len(), 2);
    let (forest, shock) = (exiled(&s, &FOREST), exiled(&s, &SHOCK));
    let s = act(&s, GameAction::play_land(P0, forest).build());
    // For its cost, not free.
    assert!(cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).is_err());
    let s = cast_from(
        &s,
        P0,
        shock,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert_eq!(resolve_top(&s).player(P1).life, 18);
}

/// A runtime enchantment: "Creatures you control are Elves in addition to
/// their other creature types."
fn all_elves() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-all-elves"), "All Elves", "{0}").with_ability(
        Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::creature().you_control(),
            changes: CharacteristicChanges {
                add_subtypes: vec!["Elf".to_string()],
                ..Default::default()
            },
        }),
    )
}

/// Attacks with everything in `with` and returns the state with Descendants'
/// Fury's one trigger resolved.
fn fury(s: Scenario, with: &[&OracleId]) -> GameState {
    let s = s.unknown_library(P1, 2).build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let ids: Vec<_> = with.iter().map(|c| bf(&s, P0, c)).collect();
    let s = attack(&s, P0, &ids, P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 1, "once for them all");
    resolve_top(&s)
}

/// Descendants' Fury: "you may sacrifice one of them. If you do, reveal
/// cards from the top of your library until you reveal a creature card that
/// shares a creature type with the sacrificed creature. Put that card onto
/// the battlefield and the rest on the bottom of your library in a random
/// order."
#[test]
fn descendants_fury_finds_a_creature_sharing_a_type() {
    let s = fury(
        Scenario::new()
            .battlefield(P0, &[DESCENDANTS_FURY, LLANOWAR_ELVES, BEAR_CUB, MEMNITE])
            .library(P0, &[FOREST, GRIZZLY_BEARS, ELVISH_MYSTIC, SHOCK]),
        &[&LLANOWAR_ELVES, &BEAR_CUB],
    );
    // Memnite dealt no damage.
    let memnite = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bf(&s, P0, &MEMNITE)],
    };
    assert!(apply(&s, memnite, &ApplyFlags::NONE).is_err());
    let declined = choose(&s, P0, vec![]);
    assert!(declined.pending.is_none());
    assert_eq!(declined.player(P0).library.len(), 4);
    let s = choose(&s, P0, vec![bf(&s, P0, &LLANOWAR_ELVES)]);
    assert!(s.find_in_graveyard(P0, &LLANOWAR_ELVES).is_some());
    bf(&s, P0, &ELVISH_MYSTIC);
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 3);
    assert_eq!(
        s.object(library[0]).unwrap().card.oracle_id.as_ref(),
        Some(&SHOCK)
    );
}

/// Ruling: the sacrificed creature is compared as it last existed on the
/// battlefield.
#[test]
fn descendants_fury_uses_the_types_it_last_had() {
    let s = fury(
        Scenario::new()
            .battlefield(P0, &[DESCENDANTS_FURY, BEAR_CUB])
            .permanent(P0, all_elves())
            .library(P0, &[ELVISH_MYSTIC, GRIZZLY_BEARS]),
        &[&BEAR_CUB],
    );
    let s = choose(&s, P0, vec![bf(&s, P0, &BEAR_CUB)]);
    bf(&s, P0, &ELVISH_MYSTIC);
}

/// Ruling: with no such card, the whole library is revealed and put back.
#[test]
fn descendants_fury_may_find_nothing() {
    let s = fury(
        Scenario::new()
            .battlefield(P0, &[DESCENDANTS_FURY, BEAR_CUB])
            .library(P0, &[ELVISH_MYSTIC, FOREST, SHOCK]),
        &[&BEAR_CUB],
    );
    let s = choose(&s, P0, vec![bf(&s, P0, &BEAR_CUB)]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 3);
    assert!(s.find_on_battlefield(P0, &ELVISH_MYSTIC).is_none());
}

fn guff() -> Scenario {
    plenty(Scenario::new(), P0)
        .hand(P0, &[GUFF_REWRITES_HISTORY])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[ISLAND, ISLAND])
}

/// Guff Rewrites History: each player's permanent is shuffled in, each
/// exiles down to a nonland card, and each, in turn order, may cast theirs
/// free.
#[test]
fn guff_rewrites_history_trades_a_permanent_from_each_player() {
    let s = guff()
        .battlefield(P0, &[GRIZZLY_BEARS, GLORIOUS_ANTHEM])
        .battlefield(P1, &[CRAW_WURM])
        .build();
    let (bears, wurm) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &CRAW_WURM));
    let aimed = |targets| {
        try_cast(
            &s,
            P0,
            &GUFF_REWRITES_HISTORY,
            targets,
            Payment::from_pool(),
        )
    };
    // Not an enchantment; one for each player who has one.
    assert!(aimed(vec![obj(bf(&s, P0, &GLORIOUS_ANTHEM)), obj(wurm)]).is_err());
    assert!(aimed(vec![obj(bears)]).is_err());
    assert!(aimed(vec![Target::Unchosen, obj(wurm)]).is_err());
    let s = resolve_top(&aimed(vec![obj(bears), obj(wurm)]).unwrap());
    // The only nonland card in each library is the one shuffled in.
    let (bears, wurm) = (exiled(&s, &GRIZZLY_BEARS), exiled(&s, &CRAW_WURM));
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(s.player(P1).library.len(), 2);
    let s = cast_from(&s, P0, bears, vec![], free()).unwrap();
    // The opponent may decline: it stays exiled.
    let no = resolve_stack(&option(&s, P1, 0));
    bf(&no, P0, &GRIZZLY_BEARS);
    exiled(&no, &CRAW_WURM);
    let yes = resolve_stack(&cast_from(&s, P1, wurm, vec![], free()).unwrap());
    bf(&yes, P0, &GRIZZLY_BEARS);
    bf(&yes, P1, &CRAW_WURM);
}

/// Guff Rewrites History: the owner shuffles it in, the player who
/// controlled it exiles cards.
#[test]
fn guff_rewrites_history_follows_owner_and_controller() {
    let s = guff()
        .battlefield(P0, &[CRAW_WURM, MEMNITE])
        .hand(P0, &[HARMLESS_OFFERING])
        .library(P1, &[SHOCK])
        .build();
    let wurm = bf(&s, P0, &CRAW_WURM);
    let s = give_away(&s, P0, wurm);
    let memnite = bf(&s, P0, &MEMNITE);
    let s = play(
        &s,
        P0,
        &GUFF_REWRITES_HISTORY,
        vec![obj(memnite), obj(wurm)],
    );
    // Player 1 exiled their Shock; the Wurm went into player 0's library,
    // whose player exiled it or Memnite.
    let shock = exiled(&s, &SHOCK);
    assert_eq!(s.object(shock).unwrap().owner, P1);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(s.player(P1).library.len(), 2);
}

/// Guff Rewrites History: a player with no such permanent has none chosen,
/// and exiles nothing.
#[test]
fn guff_rewrites_history_with_one_permanent() {
    let s = guff().battlefield(P1, &[CRAW_WURM]).build();
    let wurm = bf(&s, P1, &CRAW_WURM);
    let s = play(
        &s,
        P0,
        &GUFF_REWRITES_HISTORY,
        vec![Target::Unchosen, obj(wurm)],
    );
    assert_eq!(s.exile.len(), 1);
    assert_eq!(s.player(P0).library.len(), 2);
    let s = option(&s, P1, 0);
    assert!(s.pending.is_none());
}

/// Jaya's Phoenix: "Whenever this creature deals combat damage to a player
/// or planeswalker, copy the next loyalty ability you activate this turn
/// when you activate it."
#[test]
fn jayas_phoenix_copies_the_next_loyalty_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[JAYAS_PHOENIX, JACE_BELEREN, CHANDRA_LEGACY_OF_FIRE])
        .battlefield(P1, &[JACE_BELEREN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let phoenix = bf(&s, P0, &JAYAS_PHOENIX);
    let theirs = bf(&s, P1, &JACE_BELEREN);
    let after = |s: GameState| {
        assert_eq!(s.stack.len(), 1);
        let s = postcombat(&resolve_top(&s));
        // "+2: Each player draws a card", twice; no loyalty from the copy.
        let s = resolve_stack(&use_ability(&s, P0, &JACE_BELEREN, "+2", vec![]).unwrap());
        assert_eq!(s.player(P0).hand.len(), 2);
        assert_eq!(loyalty(&s, bf(&s, P0, &JACE_BELEREN)), 5);
        // Only the next one.
        let s = use_ability(&s, P0, &CHANDRA_LEGACY_OF_FIRE, "0:", vec![]).unwrap();
        assert_eq!(s.stack.len(), 1);
    };
    after(hit_unblocked(&s, phoenix));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let at_jace = vec![AttackDeclaration {
        attacker: phoenix,
        target: AttackTarget::Planeswalker(theirs),
    }];
    let s = act(&s, GameAction::declare_attackers(P0, at_jace).build());
    after(advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    }));
}

/// Jaya's Phoenix: "Whenever you cast a planeswalker spell, you may return
/// this card from your graveyard to the battlefield."
#[test]
fn jayas_phoenix_returns_as_you_cast_a_planeswalker() {
    let s = plenty(Scenario::new(), P0)
        .graveyard(P0, &[JAYAS_PHOENIX])
        .hand(P0, &[JACE_BELEREN, MEMNITE])
        .build();
    let creature = cast(&s, P0, &MEMNITE, vec![], Payment::from_pool());
    assert_eq!(creature.stack.len(), 1);
    let s = resolve_top(&cast(&s, P0, &JACE_BELEREN, vec![], Payment::from_pool()));
    let no = option(&s, P0, 0);
    assert!(no.find_in_graveyard(P0, &JAYAS_PHOENIX).is_some());
    let yes = option(&s, P0, 1);
    bf(&yes, P0, &JAYAS_PHOENIX);
    assert_eq!(yes.stack.len(), 1, "Jace is still on the stack");
}

// ----- Fiendlash ---------------------------------------------------------------------------

/// The creature, with the Equipment's bonus, deals the damage, once for all
/// the damage dealt to it together.
#[test]
fn fiendlash_lashes_back() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &FIENDLASH, P0, &HILL_GIANT)
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    assert_eq!(pt(&s, giant), (5, 3));
    assert!(s.has_keyword(giant, Keyword::Reach));
    let s = play(&s, P0, &SHOCK, vec![obj(giant)]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 15);
}

/// Its power as it last existed if it died, with the Equipment's bonus and
/// lifelink; and it's equipped for {2}{R}.
#[test]
fn fiendlash_uses_last_known_information() {
    let s = Scenario::new()
        .battlefield(P0, &[FIENDLASH, CHILD_OF_NIGHT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let child = bf(&s, P0, &CHILD_OF_NIGHT);
    let s = resolve_top(&use_ability(&s, P0, &FIENDLASH, "Equip", vec![obj(child)]).unwrap());
    assert_eq!(pt(&s, child), (4, 1));
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![obj(child)]);
    assert!(s.find_on_battlefield(P0, &CHILD_OF_NIGHT).is_none());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (24, 16));
}
