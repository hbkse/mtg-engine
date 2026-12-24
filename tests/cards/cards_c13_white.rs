//! Behaviour tests for the white cards of Commander 2013 (c13).

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

const SIEGE: OracleId = INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER;

/// Act of Authority: "When this enchantment enters, you may exile target
/// artifact or enchantment." It may be itself, and exiling is a choice (the
/// first ruling).
#[test]
fn act_of_authority_may_exile_as_it_enters() {
    let start = |theirs: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[ACT_OF_AUTHORITY])
            .battlefield(P1, theirs)
            .mana(P0, ManaType::White, 3)
            .build();
        resolve_top(&cast(
            &s,
            P0,
            &ACT_OF_AUTHORITY,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = start(&[SOL_RING, GRIZZLY_BEARS]);
    let (ring, bears) = (bf(&s, P1, &SOL_RING), bf(&s, P1, &GRIZZLY_BEARS));
    let on_bears = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bears)],
    };
    assert!(apply(&s, on_bears, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    let yes = option(&s, P0, 1);
    assert_eq!(exiled_owned_by(&yes, P1).len(), 1);
    assert_eq!(
        bf(&yes, P0, &ACT_OF_AUTHORITY),
        bf(&s, P0, &ACT_OF_AUTHORITY)
    );
    let no = option(&s, P0, 0);
    assert_eq!(bf(&no, P1, &SOL_RING), ring);
}

/// Act of Authority: "At the beginning of your upkeep, you may exile target
/// artifact or enchantment. If you do, its controller gains control of this
/// enchantment."
#[test]
fn act_of_authority_goes_to_whoever_lost_something() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[ACT_OF_AUTHORITY, MIND_STONE])
            .battlefield(P1, &[SOL_RING]),
        P0,
    );
    let act = bf(&s, P0, &ACT_OF_AUTHORITY);
    let exile = |s: &GameState, player, what| {
        let s = resolve_top(&choose_targets(s, player, vec![Target::Object(what)]));
        option(&s, player, 1)
    };
    // Declined: nothing changes hands (the second ruling).
    let no = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bf(&s, P1, &SOL_RING))],
    ));
    let no = option(&no, P0, 0);
    assert_eq!(bf(&no, P0, &ACT_OF_AUTHORITY), act);
    // Your own: you gain control of what you control.
    let own = exile(&s, P0, bf(&s, P0, &MIND_STONE));
    assert_eq!(bf(&own, P0, &ACT_OF_AUTHORITY), act);
    // Itself: it's gone, and nobody gains control of anything.
    let itself = exile(&s, P0, act);
    assert_eq!(exiled_owned_by(&itself, P0).len(), 1);
    assert!(
        itself
            .permanents()
            .all(|o| o.card.name != "Act of Authority")
    );
    // Theirs: they have it, and at their upkeep choose for themselves.
    let s = exile(&s, P0, bf(&s, P1, &SOL_RING));
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    assert_eq!(bf(&s, P1, &ACT_OF_AUTHORITY), act);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    let s = exile(&s, P1, bf(&s, P0, &MIND_STONE));
    assert_eq!(bf(&s, P0, &ACT_OF_AUTHORITY), act);
}

/// Curse of the Forsaken: "Whenever a creature attacks enchanted player, its
/// controller gains 1 life."; not for one attacking a planeswalker (the
/// ruling), and on its own caster too.
#[test]
fn curse_of_the_forsaken_pays_each_attacker() {
    for cursed in [P0, P1] {
        let attacker = if cursed == P0 { P1 } else { P0 };
        let s = Scenario::new()
            .hand(P0, &[CURSE_OF_THE_FORSAKEN])
            .battlefield(attacker, &[GRIZZLY_BEARS, HILL_GIANT, ORNITHOPTER])
            .battlefield(cursed, &[CHANDRA_NALAAR])
            .mana(P0, ManaType::White, 3)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &CURSE_OF_THE_FORSAKEN,
            vec![Target::Player(cursed)],
            Payment::from_pool(),
        ));
        let s = advance_until(&s, |s| s.turn.active_player == attacker);
        let s = to_declare_attackers(&s);
        let at = |card: &OracleId, target| AttackDeclaration {
            attacker: bf(&s, attacker, card),
            target,
        };
        let chandra = AttackTarget::Planeswalker(bf(&s, cursed, &CHANDRA_NALAAR));
        let declared = vec![
            at(&GRIZZLY_BEARS, AttackTarget::Player(cursed)),
            at(&HILL_GIANT, AttackTarget::Player(cursed)),
            at(&ORNITHOPTER, chandra),
        ];
        let s = act(
            &s,
            GameAction::declare_attackers(attacker, declared).build(),
        );
        assert_eq!(s.stack.len(), 2);
        let s = resolve_stack(&s);
        assert_eq!(s.player(attacker).life, 22);
        assert_eq!(s.player(cursed).life, 20);
    }
}

/// Darksteel Mutation: "Enchanted creature is an Insect artifact creature
/// with base power and toughness 0/1 and has indestructible, and it loses
/// all other abilities, card types, and creature types."
#[test]
fn darksteel_mutation_makes_an_insect() {
    let s = Scenario::new()
        .hand(P0, &[DARKSTEEL_MUTATION])
        .battlefield(P0, &[GLORIOUS_ANTHEM])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::White, 2)
        .hand(P1, &[JUMP])
        .mana(P1, ManaType::Blue, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DARKSTEEL_MUTATION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let c = s.characteristics(angel).unwrap();
    assert_eq!(c.types, [CardType::Artifact, CardType::Creature]);
    assert_eq!(c.subtypes, ["Insect"]);
    assert_eq!(c.colors, [Color::White]);
    // Counters still apply (the ruling).
    assert_eq!(pt(&s, angel), (1, 2));
    assert!(s.has_keyword(angel, Keyword::Indestructible));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    // An ability gained later works.
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &JUMP,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(angel, Keyword::Flying));
}

/// Darksteel Mutation's rulings: supertypes and artifact types stay, a
/// subtype of a card type it no longer has doesn't, and neither does what a
/// characteristic-defining ability says of its power and toughness.
#[test]
fn darksteel_mutation_keeps_supertypes_and_artifact_types() {
    let mutated = |card: &OracleId| {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(card))
            .attached(P1, &DARKSTEEL_MUTATION, P0, card)
            .build();
        let id = bf(&s, P0, card);
        (s.characteristics(id).unwrap().clone(), pt(&s, id))
    };
    // A legendary enchantment creature — Shrine.
    let (shrine, size) = mutated(&GO_SHINTAI_OF_SHARED_PURPOSE);
    assert_eq!(shrine.supertypes, [Supertype::Legendary]);
    assert_eq!(shrine.types, [CardType::Artifact, CardType::Creature]);
    assert_eq!(shrine.subtypes, ["Insect"]);
    assert_eq!(size, (0, 1));
    let (_, size) = mutated(&NIGHTMARE);
    assert_eq!(size, (0, 1));
    // An Equipment that is a creature stays an Equipment.
    let (equipment, _) = mutated(&LION_SASH);
    assert!(equipment.has_subtype("Equipment") && equipment.has_subtype("Insect"));
    assert!(!equipment.has_subtype("Cat"));
}

/// Mystic Barrier: "When this enchantment enters and at the beginning of your
/// upkeep, choose left or right. Each player may attack only the nearest
/// opponent in the last chosen direction and planeswalkers controlled by
/// that opponent."
#[test]
fn mystic_barrier_leaves_the_opponent_and_their_planeswalkers_to_attack() {
    let s = Scenario::new()
        .hand(P0, &[MYSTIC_BARRIER])
        .battlefield(P0, &[SIEGE, GRIZZLY_BEARS])
        .battlefield(P1, &[CHANDRA_NALAAR])
        .mana(P0, ManaType::White, 5)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let chandra = AttackTarget::Planeswalker(bf(&s, P1, &CHANDRA_NALAAR));
    let siege = AttackTarget::Battle(bf(&s, P0, &SIEGE));
    let may_attack = |s: &GameState| {
        queries::attack_options(&to_declare_attackers(s), P0)
            .into_iter()
            .find(|o| o.attacker == bears)
            .unwrap()
            .targets
    };
    assert!(may_attack(&s).contains(&siege));
    let s = resolve_top(&cast(&s, P0, &MYSTIC_BARRIER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(queries::choice_labels(&s), ["Left", "Right"]);
    let left = option(&s, P0, 0);
    assert_eq!(may_attack(&left), [AttackTarget::Player(P1), chandra]);
    // Again at your upkeep, not at the opponent's.
    let mut s = left;
    for _ in 0..2 {
        s = advance_until(&s, |s| !s.stack.is_empty() || s.turn.number == 4);
        if s.stack.is_empty() {
            break;
        }
        assert_eq!((s.turn.active_player, s.turn.step), (P0, Step::Upkeep));
        s = option(&resolve_top(&s), P0, 1);
        let barrier = s.object(bf(&s, P0, &MYSTIC_BARRIER)).unwrap();
        assert_eq!(barrier.chosen_direction, Some(Direction::Right));
        assert_eq!(may_attack(&s), [AttackTarget::Player(P1), chandra]);
    }
    assert_eq!(s.turn.number, 4, "once a turn cycle");
}

/// Serene Master: "Whenever this creature blocks, exchange its power and the
/// power of target creature it's blocking until end of combat."
#[test]
fn serene_master_trades_power_with_what_it_blocks() {
    // The ruling's example: with Lightning Talons (+3/+0), blocking a 5/5
    // it's an 8/2 and the other a 3/5.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[EARTH_ELEMENTAL, GRIZZLY_BEARS])
        .counters(P1, &EARTH_ELEMENTAL, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P0, &[SERENE_MASTER])
        .attached(P0, &LIGHTNING_TALONS, P0, &SERENE_MASTER)
        .unknown_library(P0, 5)
        .build();
    let (master, giant) = (bf(&s, P0, &SERENE_MASTER), bf(&s, P1, &EARTH_ELEMENTAL));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P1, &[giant, bears], P0));
    let s = block(&s, P0, master, giant);
    let on_bears = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bears)],
    };
    assert!(apply(&s, on_bears, &ApplyFlags::NONE).is_err());
    let s = match s.pending {
        Some(_) => choose_targets(&s, P0, vec![Target::Object(giant)]),
        None => s,
    };
    assert_eq!((pt(&s, master), pt(&s, giant)), ((3, 2), (5, 6)));
    let s = resolve_top(&s);
    // Its base power became 5, the elemental's 3 (and its counter still
    // counts).
    assert_eq!((pt(&s, master), pt(&s, giant)), ((8, 2), (4, 6)));
    // Lightning Talons' first strike: the elemental never strikes back.
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.find_on_battlefield(P1, &EARTH_ELEMENTAL), None);
    assert_eq!(pt(&s, master), (3, 2), "it ended with the combat");
}

/// Serene Master: the exchange lasts until end of combat, and happens only
/// if both creatures are still there (the first ruling).
#[test]
fn serene_masters_exchange_ends_with_the_combat() {
    let start = || {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P1, &[LLANOWAR_ELVES])
            .battlefield(P0, &[SERENE_MASTER])
            .hand(P1, &[UNSUMMON])
            .battlefield(P1, &[ISLAND])
            .unknown_library(P0, 5)
            .build();
        let (master, elves) = (bf(&s, P0, &SERENE_MASTER), bf(&s, P1, &LLANOWAR_ELVES));
        let s = to_declare_blockers(&attack(&s, P1, &[elves], P0));
        let s = block(&s, P0, master, elves);
        let s = match s.pending {
            Some(_) => choose_targets(&s, P0, vec![Target::Object(elves)]),
            None => s,
        };
        (s, master, elves)
    };
    let (s, master, elves) = start();
    let s = resolve_top(&s);
    assert_eq!((pt(&s, master), pt(&s, elves)), ((1, 2), (0, 1)));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(pt(&s, master), (0, 2));
    assert!(s.find_in_graveyard(P1, &LLANOWAR_ELVES).is_some());

    // Serene Master leaves in response: the elves keep their power.
    let (s, master, elves) = start();
    let s = resolve_top(&cast(
        &s,
        P1,
        &UNSUMMON,
        vec![Target::Object(master)],
        Payment::tap(&[bf(&s, P1, &ISLAND)]),
    ));
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(pt(&s, elves), (1, 1));
}

/// Tempt with Glory: "Put a +1/+1 counter on each creature you control. Each
/// opponent may put a +1/+1 counter on each creature they control. For each
/// opponent who does, put a +1/+1 counter on each creature you control."
#[test]
fn tempt_with_glory_grows_yours_again_if_they_accept() {
    let start = |theirs: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[TEMPT_WITH_GLORY])
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, theirs)
            .mana(P0, ManaType::White, 6)
            .build();
        resolve_top(&cast(
            &s,
            P0,
            &TEMPT_WITH_GLORY,
            vec![],
            Payment::from_pool(),
        ))
    };
    let count = |s: &GameState, player, card: &OracleId| plus(s, bf(s, player, card));
    let s = start(&[SERRA_ANGEL, SAVANNAH_LIONS]);
    assert_eq!(count(&s, P0, &GRIZZLY_BEARS), 1);
    let yes = option(&s, P1, 1);
    assert_eq!(count(&yes, P1, &SERRA_ANGEL), 1);
    assert_eq!(count(&yes, P1, &SAVANNAH_LIONS), 1);
    assert_eq!(count(&yes, P0, &GRIZZLY_BEARS), 2);
    assert_eq!(count(&yes, P0, &HILL_GIANT), 2);
    let no = option(&s, P1, 0);
    assert_eq!(count(&no, P1, &SERRA_ANGEL), 0);
    assert_eq!(count(&no, P0, &GRIZZLY_BEARS), 1);
    // With no creature there's nothing to accept (rule 608.2d).
    let s = start(&[]);
    assert!(s.pending.is_none());
    assert_eq!(count(&s, P0, &GRIZZLY_BEARS), 1);
}

/// Unexpectedly Absent: "Put target nonland permanent into its owner's
/// library just beneath the top X cards of that library."
#[test]
fn unexpectedly_absent_buries_a_permanent_x_deep() {
    let s = Scenario::new()
        .hand(P0, &[UNEXPECTEDLY_ABSENT])
        .battlefield(P1, &[SOL_RING, FOREST])
        .library(P1, &[ISLAND, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::White, 7)
        .build();
    let (ring, forest) = (bf(&s, P1, &SOL_RING), bf(&s, P1, &FOREST));
    // From the top; with too few cards, on the bottom (the rulings).
    for (x, at) in [(0, 0), (1, 1), (3, 3), (5, 3)] {
        let s = cast_x(
            &s,
            P0,
            &UNEXPECTEDLY_ABSENT,
            vec![Target::Object(ring)],
            x,
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let library = &s.player(P1).library;
        let found = find_in_library(&s, P1, &SOL_RING).unwrap();
        assert_eq!(library.iter().position(|c| *c == found), Some(at), "X={x}");
    }
    assert!(
        try_cast(
            &s,
            P0,
            &UNEXPECTEDLY_ABSENT,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
}
