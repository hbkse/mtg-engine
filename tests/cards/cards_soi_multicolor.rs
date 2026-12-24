//! Behaviour tests for the multicolored Shadows over Innistrad (SOI) cards:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn ego_cast(x: u32) -> GameState {
    let s = Scenario::new()
        .battlefield(P1, &[SIEGE_WURM])
        .hand(P0, &[ALTERED_EGO])
        .mana(P0, ManaType::Green, 1 + 2 + x)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s.find_in_hand(P0, &ALTERED_EGO).unwrap();
    let cast = apply(
        &s,
        GameAction::cast(P0, card)
            .x(x)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    resolve_top(&cast)
}

/// Altered Ego: enters as a copy of Siege Wurm with X +1/+1 counters.
#[test]
fn altered_ego_copies_with_x_counters() {
    let s = ego_cast(2);
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let s = choose(&s, P0, vec![wurm]);
    let copy = s.find_on_battlefield(P0, &SIEGE_WURM).unwrap();
    assert_eq!(
        s.object(copy)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(s.power(copy), Some(7), "a 5/5 with two counters");
}

/// Altered Ego: copying nothing, it's a 0/0 with no counters and dies.
#[test]
fn altered_ego_copying_nothing_dies() {
    let s = ego_cast(2);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &ALTERED_EGO).is_none());
    assert!(s.find_in_graveyard(P0, &ALTERED_EGO).is_some());
}

/// Altered Ego: it can't be countered.
#[test]
fn altered_ego_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[ALTERED_EGO])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Blue, 2)
        .battlefield(P1, &[SIEGE_WURM])
        .build();
    let card = s.find_in_hand(P0, &ALTERED_EGO).unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let ego = s.stack.last().unwrap().source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(ego)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "Altered Ego is still on the stack");
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn loyalty(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

/// Anguished Unmaking: exile a nonland permanent and lose 3 life; a land
/// isn't a legal target.
#[test]
fn anguished_unmaking_exiles_and_costs_three_life() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[ANGUISHED_UNMAKING])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let forest = bf(&s, P1, &FOREST);
    assert!(
        try_cast(
            &s,
            P0,
            &ANGUISHED_UNMAKING,
            vec![obj(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGUISHED_UNMAKING,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    assert_eq!(life(&s, P0), 17);
}

/// Invocation of Saint Traft: the enchanted creature, when it attacks, brings
/// a 4/4 flying Angel tapped and attacking that's exiled at end of combat.
#[test]
fn invocation_of_saint_traft_brings_an_angel_for_one_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &INVOCATION_OF_SAINT_TRAFT, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_all(&s);
    let angels = tokens_named(&s, P0, "Angel Token");
    assert_eq!(angels.len(), 1);
    assert!(s.object(angels[0]).unwrap().tapped);
    assert!(s.has_keyword(angels[0], Keyword::Flying));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    assert_eq!(life(&s, P1), 14, "the Bear's 2 and the Angel's 4");
    let s = resolve_all(&s);
    assert!(tokens_named(&s, P0, "Angel Token").is_empty());
}

/// Nahiri, the Harbinger +2: you may discard a card; if you do, draw a card.
#[test]
fn nahiri_plus_two_loots_only_if_you_discard() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[NAHIRI_THE_HARBINGER])
            .hand(P0, &[GRIZZLY_BEARS])
            .library(P0, &[LIGHTNING_BOLT, FOREST])
            .build()
    };
    let s = position();
    let nahiri = bf(&s, P0, &NAHIRI_THE_HARBINGER);
    let i = ability_index(&s, nahiri, "You may discard a card");
    let s = resolve_top(&activate(&s, P0, nahiri, i, vec![], Payment::default()).unwrap());
    assert_eq!(loyalty(&s, nahiri), 6);
    let yes = option(&s, P0, 1);
    assert!(yes.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(yes.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    let no = option(&s, P0, 0);
    assert!(no.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(no.find_in_hand(P0, &LIGHTNING_BOLT).is_none());
}

/// Nahiri, the Harbinger −2: exile an enchantment, a tapped artifact or a
/// tapped creature; not an untapped creature or artifact.
#[test]
fn nahiri_minus_two_exiles_enchantments_and_tapped_things() {
    let s = Scenario::new()
        .battlefield(P0, &[NAHIRI_THE_HARBINGER])
        .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING, ALWAYS_WATCHING])
        .battlefield_tapped(P1, &[SAVANNAH_LIONS])
        .build();
    let nahiri = bf(&s, P0, &NAHIRI_THE_HARBINGER);
    let i = ability_index(&s, nahiri, "Exile target enchantment");
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let ring = bf(&s, P1, &SOL_RING);
    let watching = bf(&s, P1, &ALWAYS_WATCHING);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    for illegal in [bears, ring] {
        assert!(activate(&s, P0, nahiri, i, vec![obj(illegal)], Payment::default()).is_err());
    }
    for (legal, card) in [(watching, ALWAYS_WATCHING), (lions, SAVANNAH_LIONS)] {
        let after = resolve_top(
            &activate(&s, P0, nahiri, i, vec![obj(legal)], Payment::default()).unwrap(),
        );
        assert!(after.find_on_battlefield(P1, &card).is_none());
        assert_eq!(loyalty(&after, nahiri), 2);
    }
    let tapped_ring = Scenario::new()
        .battlefield(P0, &[NAHIRI_THE_HARBINGER])
        .battlefield_tapped(P1, &[SOL_RING])
        .build();
    let nahiri = bf(&tapped_ring, P0, &NAHIRI_THE_HARBINGER);
    let ring = bf(&tapped_ring, P1, &SOL_RING);
    let after = resolve_top(
        &activate(
            &tapped_ring,
            P0,
            nahiri,
            i,
            vec![obj(ring)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(after.find_on_battlefield(P1, &SOL_RING).is_none());
}

/// Nahiri, the Harbinger −8: put an artifact or creature from the library
/// onto the battlefield with haste; it returns to your hand at the next end
/// step.
#[test]
fn nahiri_minus_eight_cheats_a_permanent_in_for_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[NAHIRI_THE_HARBINGER])
        .counters(P0, &NAHIRI_THE_HARBINGER, CounterKind::Loyalty, 4)
        .library(P0, &[FOREST, SERRA_ANGEL])
        .build();
    let nahiri = bf(&s, P0, &NAHIRI_THE_HARBINGER);
    assert_eq!(loyalty(&s, nahiri), 8);
    let i = ability_index(&s, nahiri, "Search your library");
    let s = resolve_top(&activate(&s, P0, nahiri, i, vec![], Payment::default()).unwrap());
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land isn't an artifact or creature"
    );
    let s = choose(&s, P0, vec![angel]);
    let on_bf = bf(&s, P0, &SERRA_ANGEL);
    assert!(s.has_keyword(on_bf, Keyword::Haste));
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

/// Sigarda, Heron's Grace: you and your Humans have hexproof, other creatures
/// don't; {2} and a graveyard card make a Human Soldier.
#[test]
fn sigarda_gives_you_and_humans_hexproof() {
    let human = CardDefinition::creature(
        OracleId::new("test-human"),
        "Test Human",
        "{1}",
        &["Human"],
        1,
        1,
    );
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SIGARDA_HERONS_GRACE, GRIZZLY_BEARS])
        .permanent(P0, human)
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let human = s.find_on_battlefield_named(P0, "Test Human").unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![obj(human)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![obj(bears)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

#[test]
fn sigarda_exiles_a_graveyard_card_for_a_human_soldier() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGARDA_HERONS_GRACE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let sigarda = bf(&s, P0, &SIGARDA_HERONS_GRACE);
    let card = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, sigarda, "Exile a card from your graveyard");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sigarda,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Exile(card)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(tokens_named(&s, P0, "Human Soldier Token").len(), 1);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Sorin, Grim Nemesis +1: reveal the top card, put it in your hand, each
/// opponent loses life equal to its mana value.
#[test]
fn sorin_plus_one_drains_for_the_top_cards_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[SORIN_GRIM_NEMESIS])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .build();
    let sorin = bf(&s, P0, &SORIN_GRIM_NEMESIS);
    let i = ability_index(&s, sorin, "Reveal the top card");
    let s = resolve_top(&activate(&s, P0, sorin, i, vec![], Payment::default()).unwrap());
    assert_eq!(life(&s, P1), 15, "Serra Angel's mana value is 5");
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(loyalty(&s, sorin), 7);
}

/// Sorin, Grim Nemesis −X: X damage to a creature or planeswalker and you
/// gain X life.
#[test]
fn sorin_minus_x_deals_damage_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P0, &[SORIN_GRIM_NEMESIS])
        .battlefield(P1, &[SERRA_ANGEL, FOREST])
        .build();
    let sorin = bf(&s, P0, &SORIN_GRIM_NEMESIS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let forest = bf(&s, P1, &FOREST);
    let i = ability_index(&s, sorin, "deals X damage");
    assert!(activate_x(&s, P0, sorin, i, vec![obj(forest)], Payment::default(), 4).is_err());
    let after = resolve_top(
        &activate_x(&s, P0, sorin, i, vec![obj(angel)], Payment::default(), 4).unwrap(),
    );
    assert!(after.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(life(&after, P0), 24);
    assert_eq!(loyalty(&after, sorin), 2);
}

/// Sorin, Grim Nemesis −9: as many 1/1 lifelink Vampire Knights as the
/// highest life total among all players.
#[test]
fn sorin_minus_nine_makes_tokens_equal_to_the_highest_life_total() {
    let s = Scenario::new()
        .battlefield(P0, &[SORIN_GRIM_NEMESIS])
        .counters(P0, &SORIN_GRIM_NEMESIS, CounterKind::Loyalty, 3)
        .life(P1, 25)
        .build();
    let sorin = bf(&s, P0, &SORIN_GRIM_NEMESIS);
    let i = ability_index(&s, sorin, "Vampire Knight");
    let s = resolve_top(&activate(&s, P0, sorin, i, vec![], Payment::default()).unwrap());
    let knights = tokens_named(&s, P0, "Vampire Knight Token");
    assert_eq!(knights.len(), 25);
    assert!(s.has_keyword(knights[0], Keyword::Lifelink));
}

/// Whether Prized Amalgam came back from P0's graveyard, tapped, after the
/// end step's triggers resolved.
fn amalgam_returned(s: &GameState) -> bool {
    let s = through_end_step(s);
    s.find_on_battlefield(P0, &PRIZED_AMALGAM)
        .is_some_and(|a| s.object(a).unwrap().tapped)
}

/// Prized Amalgam: a creature returned from your graveyard to the
/// battlefield (Reassembling Skeleton) brings it back tapped at the next
/// end step (rule 603.6a).
#[test]
fn prized_amalgam_returns_when_a_creature_enters_from_your_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[PRIZED_AMALGAM, REASSEMBLING_SKELETON])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = activate_from_graveyard(
        &s,
        P0,
        &REASSEMBLING_SKELETON,
        "Return this card",
        Payment::from_pool(),
    );
    // The delayed trigger waits for the end step.
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &PRIZED_AMALGAM).is_some());
    assert!(amalgam_returned(&s));
}

/// Prized Amalgam: a creature you cast from your graveyard (Squee, the
/// Immortal) brings it back too (rules 601.2a, 400.7d: the permanent
/// entered from the stack, as the spell you cast from there).
#[test]
fn prized_amalgam_returns_when_you_cast_a_creature_from_your_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[PRIZED_AMALGAM, SQUEE_THE_IMMORTAL])
        .mana(P0, ManaType::Red, 3)
        .build();
    let squee = s.find_in_graveyard(P0, &SQUEE_THE_IMMORTAL).unwrap();
    let s = resolve_stack(&cast_from(&s, P0, squee, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &SQUEE_THE_IMMORTAL).is_some());
    assert!(amalgam_returned(&s));
}

/// Prized Amalgam: a creature cast from your hand, or one entering from an
/// opponent's graveyard, doesn't trigger it.
#[test]
fn prized_amalgam_ignores_creatures_from_hand_or_an_opponents_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[PRIZED_AMALGAM])
        .hand(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[REASSEMBLING_SKELETON])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Black, 2)
        .build();
    let s = resolve_stack(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    assert!(!amalgam_returned(&s));
}

/// Prized Amalgam ruling: if it leaves your graveyard before the delayed
/// ability resolves (returned to your hand), it stays where it went: "this
/// card" in your graveyard is gone (rule 400.7).
#[test]
fn prized_amalgam_that_left_the_graveyard_doesnt_return() {
    let s = Scenario::new()
        .graveyard(P0, &[PRIZED_AMALGAM, REASSEMBLING_SKELETON])
        .hand(P0, &[RAISE_DEAD])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = activate_from_graveyard(
        &s,
        P0,
        &REASSEMBLING_SKELETON,
        "Return this card",
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    let amalgam = s.find_in_graveyard(P0, &PRIZED_AMALGAM).unwrap();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &RAISE_DEAD,
        vec![Target::Object(amalgam)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &PRIZED_AMALGAM).is_some());
    assert!(!amalgam_returned(&s));
}
