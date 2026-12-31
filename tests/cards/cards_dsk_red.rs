//! Behaviour tests for the red Duskmourn: House of Horror (DSK) cards:
//! each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Enduring Courage: "Whenever another creature you control enters, it gets
/// +2/+0 and gains haste until end of turn." Another creature you control
/// does; an opponent's creature does not.
#[test]
fn enduring_courage_pumps_other_creatures_you_control_as_they_enter() {
    let s = Scenario::new()
        .battlefield(P0, &[ENDURING_COURAGE])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(4));
    assert!(s.has_keyword(bear, Keyword::Haste));
}

#[test]
fn enduring_courage_ignores_an_opponents_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ENDURING_COURAGE])
        .hand(P1, &[BEAR_CUB])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(2));
}

/// Enduring Courage: "When Enduring Courage dies, if it was a creature,
/// return it to the battlefield under its owner's control. It's an
/// enchantment." It returns as a noncreature enchantment.
#[test]
fn enduring_courage_returns_as_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[ENDURING_COURAGE])
        .hand(P1, &[MURDER])
        .active_player(P1)
        .mana(P1, ManaType::Black, 3)
        .build();
    let courage = s.find_on_battlefield(P0, &ENDURING_COURAGE).unwrap();
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(courage)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let back = s.find_on_battlefield(P0, &ENDURING_COURAGE).unwrap();
    assert!(!s.is_creature(back));
    let c = s.characteristics(back).unwrap();
    assert!(c.types.contains(&CardType::Enchantment));
    assert!(s.stack.is_empty());
}

/// Bolts Screaming Nemesis and answers its trigger's target with `target`.
fn bolt_screaming_nemesis(target: impl Fn(&GameState) -> Target) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[SCREAMING_NEMESIS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let nemesis = s.find_on_battlefield(P0, &SCREAMING_NEMESIS).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(nemesis)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let t = target(&s);
    let s = choose_targets(&s, P0, vec![t]);
    resolve_top(&s)
}

/// Screaming Nemesis: "Whenever this creature is dealt damage, it deals
/// that much damage to any other target. If a player is dealt damage this
/// way, they can't gain life for the rest of the game."
#[test]
fn screaming_nemesis_redirects_the_damage_and_stops_life_gain() {
    let s = bolt_screaming_nemesis(|_| Target::Player(P1));
    assert_eq!(s.player(P1).life, 17);
    assert!(s.cant_gain_life(P1));
    assert!(!s.cant_gain_life(P0));
}

/// Screaming Nemesis dealing damage to a creature: nobody's life gain stops.
#[test]
fn screaming_nemesis_damaging_a_creature_stops_no_life_gain() {
    let s =
        bolt_screaming_nemesis(|s| Target::Object(s.find_on_battlefield(P1, &BEAR_CUB).unwrap()));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(!s.cant_gain_life(P1) && !s.cant_gain_life(P0));
}

/// Rampaging Soulrager: "This creature gets +3/+0 as long as there are two
/// or more unlocked doors among Rooms you control." One unlocked door: 1/4;
/// two (on two Rooms or one, rule 709.5c): 4/4.
#[test]
fn rampaging_soulrager_counts_unlocked_doors() {
    let one = Scenario::new()
        .battlefield(P0, &[RAMPAGING_SOULRAGER, SURGICAL_SUITE_HOSPITAL_ROOM])
        .unlocked(P0, &SURGICAL_SUITE_HOSPITAL_ROOM, &[SplitHalf::Left])
        .build();
    let soulrager = one.find_on_battlefield(P0, &RAMPAGING_SOULRAGER).unwrap();
    assert_eq!(one.power(soulrager), Some(1));
    let two = Scenario::new()
        .battlefield(P0, &[RAMPAGING_SOULRAGER, SURGICAL_SUITE_HOSPITAL_ROOM])
        .unlocked(P0, &SURGICAL_SUITE_HOSPITAL_ROOM, &SplitHalf::BOTH)
        .build();
    let soulrager = two.find_on_battlefield(P0, &RAMPAGING_SOULRAGER).unwrap();
    assert_eq!(
        (two.power(soulrager), two.toughness(soulrager)),
        (Some(4), Some(4))
    );
    // An opponent's Room doesn't count.
    let theirs = Scenario::new()
        .battlefield(P0, &[RAMPAGING_SOULRAGER])
        .battlefield(P1, &[SURGICAL_SUITE_HOSPITAL_ROOM])
        .unlocked(P1, &SURGICAL_SUITE_HOSPITAL_ROOM, &SplitHalf::BOTH)
        .build();
    let soulrager = theirs
        .find_on_battlefield(P0, &RAMPAGING_SOULRAGER)
        .unwrap();
    assert_eq!(theirs.power(soulrager), Some(1));
}

// ----- Helpers --------------------------------------------------------------

/// A graveyard with four card types (land, instant, sorcery, artifact
/// creature: five types with the creature): delirium.
const DELIRIUM_YARD: [OracleId; 4] = [
    ISLAND,
    LIGHTNING_BOLT,
    CLOCKWORK_PERCUSSIONIST,
    GRAB_THE_PRIZE,
];
/// Three card types only: no delirium.
const THREE_TYPES_YARD: [OracleId; 3] = [ISLAND, LIGHTNING_BOLT, GRAB_THE_PRIZE];

/// Moves to P0's declare-attackers decision and attacks P1 with `attackers`.
fn attack_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, attackers, P1)
}

/// Answers P0's pending trigger-target decision, refusing the targets in
/// `illegal` first.
fn choose_trigger_target(s: &GameState, legal: Target, illegal: &[Target]) -> GameState {
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    for bad in illegal {
        assert!(
            apply(
                s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![*bad]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "{bad:?} isn't a legal target"
        );
    }
    choose_targets(s, P0, vec![legal])
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// The manifest dread choice pending: the first of the two cards looked at.
fn dread_first(s: &GameState) -> ObjectId {
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the manifest dread choice, got {:?}", s.pending);
    };
    candidates[0]
}

/// Bedhead Beastie: "Menace. Mountaincycling {2}".
#[test]
fn bedhead_beastie_has_menace_and_mountaincycles() {
    let s = Scenario::new().battlefield(P0, &[BEDHEAD_BEASTIE]).build();
    let beast = s.find_on_battlefield(P0, &BEDHEAD_BEASTIE).unwrap();
    assert!(s.has_keyword(beast, Keyword::Menace));

    let s = Scenario::new()
        .hand(P0, &[BEDHEAD_BEASTIE])
        .library(P0, &[FOREST, MOUNTAIN, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let beast = s.find_in_hand(P0, &BEDHEAD_BEASTIE).unwrap();
    let index = s
        .abilities_of(beast)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, beast, index, vec![], Payment::from_pool()).unwrap());
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_graveyard(P0, &BEDHEAD_BEASTIE).is_some());
}

/// Betrayer's Bargain: "As an additional cost, sacrifice a creature or
/// enchantment or pay {2}. 5 damage to target creature. If that creature
/// would die this turn, exile it instead." Paying {2}: the creature is
/// exiled, nothing is sacrificed.
#[test]
fn betrayers_bargain_paying_two_exiles_the_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BETRAYERS_BARGAIN])
        .mana(P0, ManaType::Red, 4)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BETRAYERS_BARGAIN,
        vec![obj(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    exiled(&s, &GRIZZLY_BEARS);
}

/// Betrayer's Bargain: sacrificing a creature instead of paying {2}; with
/// only {1}{R} it can't be cast without the sacrifice.
#[test]
fn betrayers_bargain_sacrificing_instead() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BETRAYERS_BARGAIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BETRAYERS_BARGAIN,
            vec![obj(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast(
        &s,
        P0,
        &BETRAYERS_BARGAIN,
        vec![obj(theirs)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(mine)],
            ..Payment::from_pool()
        },
    );
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = resolve_top(&s);
    exiled(&s, &GRIZZLY_BEARS);
}

/// Boilerbilges Ripper: "When this creature enters, you may sacrifice
/// another creature or enchantment. When you do, this creature deals 2
/// damage to any target." Sacrificing: 2 damage; declining: nothing.
#[test]
fn boilerbilges_ripper_sacrifices_to_deal_two_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BOILERBILGES_RIPPER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOILERBILGES_RIPPER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // The "may sacrifice" is asked: only the Bear Cub is a candidate (the
    // Ripper itself isn't "another").
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Sacrifice { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the sacrifice choice, got {:?}", s.pending);
    };
    assert_eq!(candidates, &vec![bear]);
    let s = choose(&s, P0, vec![bear]);
    let s = choose_trigger_target(&s, Target::Player(P1), &[]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn boilerbilges_ripper_may_decline_to_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BOILERBILGES_RIPPER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOILERBILGES_RIPPER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).life, 20);
}

/// Plays the land exiled by an effect that let you play it.
fn play_exiled_land(s: &GameState, land: &OracleId) -> GameState {
    let card = exiled(s, land);
    act(s, GameAction::play_land(P0, card).build())
}

/// Chainsaw: "When this Equipment enters, it deals 3 damage to up to one
/// target creature. Whenever one or more creatures die, put a rev counter
/// on this Equipment."
#[test]
fn chainsaw_deals_three_damage_and_counts_the_death() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[CHAINSAW])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &CHAINSAW, vec![], Payment::from_pool()));
    let s = choose_trigger_target(&s, obj(bear), &[Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&s);
    let chainsaw = s.find_on_battlefield(P0, &CHAINSAW).unwrap();
    assert_eq!(
        s.object(chainsaw)
            .unwrap()
            .counter(&CounterKind::Named("rev".into())),
        1
    );
}

/// Chainsaw: "up to one" target, so no creature need be hit; and no death
/// puts no rev counter.
#[test]
fn chainsaw_may_choose_no_target() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[CHAINSAW])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &CHAINSAW, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Unchosen]);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let chainsaw = s.find_on_battlefield(P0, &CHAINSAW).unwrap();
    assert_eq!(
        s.object(chainsaw)
            .unwrap()
            .counter(&CounterKind::Named("rev".into())),
        0
    );
}

/// Chainsaw: "Equipped creature gets +X/+0, where X is the number of rev
/// counters on this Equipment."
#[test]
fn chainsaw_gives_plus_x_power_for_its_rev_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CHAINSAW, P0, &BEAR_CUB)
        .counters(P0, &CHAINSAW, CounterKind::Named("rev".into()), 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(
        (s.power(bear), s.toughness(bear)),
        (Some(5), Some(2)),
        "+3/+0"
    );
}

/// Chainsaw: "Whenever one or more creatures die" counts any creature, one
/// counter for simultaneous deaths.
#[test]
fn chainsaw_gets_one_counter_for_creatures_dying_together() {
    let s = Scenario::new()
        .battlefield(P0, &[CHAINSAW, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[PYROCLASM])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &PYROCLASM, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let chainsaw = s.find_on_battlefield(P0, &CHAINSAW).unwrap();
    assert_eq!(
        s.object(chainsaw)
            .unwrap()
            .counter(&CounterKind::Named("rev".into())),
        1
    );
}

/// Clockwork Percussionist: "Haste. When this creature dies, exile the top
/// card of your library. You may play it until the end of your next turn."
#[test]
fn clockwork_percussionist_exiles_the_top_card_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[CLOCKWORK_PERCUSSIONIST])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let monkey = s.find_on_battlefield(P0, &CLOCKWORK_PERCUSSIONIST).unwrap();
    assert!(s.has_keyword(monkey, Keyword::Haste));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(monkey)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 1);
    let s = play_exiled_land(&s, &MOUNTAIN);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// Cursed Recording: "Whenever you cast an instant or sorcery spell, put a
/// time counter on this artifact. Then if there are seven or more time
/// counters on it, remove those counters and it deals 20 damage to you."
#[test]
fn cursed_recording_counts_spells_and_blows_up_at_seven() {
    let time = || CounterKind::Named("time".into());
    let s = Scenario::new()
        .battlefield(P0, &[CURSED_RECORDING])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .life(P0, 30)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let recording = s.find_on_battlefield(P0, &CURSED_RECORDING).unwrap();
    assert_eq!(s.object(recording).unwrap().counter(&time()), 1);
    assert_eq!(s.player(P0).life, 30);

    let s = Scenario::new()
        .battlefield(P0, &[CURSED_RECORDING])
        .counters(P0, &CURSED_RECORDING, time(), 6)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .life(P0, 30)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let recording = s.find_on_battlefield(P0, &CURSED_RECORDING).unwrap();
    assert_eq!(s.object(recording).unwrap().counter(&time()), 0);
    assert_eq!(s.player(P0).life, 10);
}

/// Cursed Recording: "{T}: When you next cast an instant or sorcery spell
/// this turn, copy that spell." The next one only.
#[test]
fn cursed_recording_copies_the_next_instant_or_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[CURSED_RECORDING])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let recording = s.find_on_battlefield(P0, &CURSED_RECORDING).unwrap();
    let i = ability_index(&s, recording, "When you next cast");
    let s = resolve_top(&activate(&s, P0, recording, i, vec![], Payment::default()).unwrap());
    let mut s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // The bolt, the counter trigger and the copy trigger.
    while !s.stack.is_empty() || s.pending.is_some() {
        s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!(s.player(P1).life, 14, "the bolt and its copy");
    // The second spell isn't copied.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 11);
}

/// Diversion Specialist: "Menace. {1}, Sacrifice another creature or
/// enchantment: Exile the top card of your library. You may play it this
/// turn." It can't sacrifice itself.
#[test]
fn diversion_specialist_sacrifices_for_a_card_to_play() {
    let s = Scenario::new()
        .battlefield(P0, &[DIVERSION_SPECIALIST, BEAR_CUB])
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let specialist = s.find_on_battlefield(P0, &DIVERSION_SPECIALIST).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(specialist, Keyword::Menace));
    let i = ability_index(&s, specialist, "Sacrifice another");
    // The Specialist itself isn't "another".
    assert!(
        activate(
            &s,
            P0,
            specialist,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(specialist)],
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            specialist,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bear)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = play_exiled_land(&s, &MOUNTAIN);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// Fear of Being Hunted: "Haste. This creature must be blocked if able."
#[test]
fn fear_of_being_hunted_must_be_blocked_if_able() {
    let s = Scenario::new()
        .battlefield(P0, &[FEAR_OF_BEING_HUNTED])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let fear = s.find_on_battlefield(P0, &FEAR_OF_BEING_HUNTED).unwrap();
    assert!(s.has_keyword(fear, Keyword::Haste));
    let s = attack_with(&s, &[fear]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    // Declaring no blocks is refused: a creature must block it.
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(P1, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = block(&s, P1, bear, fear);
    assert!(s.pending.is_none() || !matches!(s.pending, Some(Decision::DeclareBlockers { .. })));
}

/// Fear of Burning Alive: "When this creature enters, it deals 4 damage to
/// each opponent."
#[test]
fn fear_of_burning_alive_deals_four_damage_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[FEAR_OF_BURNING_ALIVE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &THREE_TYPES_YARD)
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FEAR_OF_BURNING_ALIVE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
    // Three card types: no delirium, so no second trigger.
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Fear of Burning Alive: "Delirium — Whenever a source you control deals
/// noncombat damage to an opponent, if there are four or more card types
/// among cards in your graveyard, this creature deals that amount of
/// damage to target creature that player controls." Its own entering
/// damage counts; only that opponent's creatures are legal targets.
#[test]
fn fear_of_burning_alive_with_delirium_hits_a_creature_for_that_damage() {
    let s = Scenario::new()
        .hand(P0, &[FEAR_OF_BURNING_ALIVE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &DELIRIUM_YARD)
        .mana(P0, ManaType::Red, 6)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FEAR_OF_BURNING_ALIVE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose_trigger_target(&s, obj(theirs), &[obj(mine)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Fear of Burning Alive: a noncombat damage spell from another source of
/// yours also triggers it (3 damage is dealt to the creature).
#[test]
fn fear_of_burning_alive_triggers_for_other_sources_noncombat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[FEAR_OF_BURNING_ALIVE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .graveyard(P0, &DELIRIUM_YARD)
        .mana(P0, ManaType::Red, 1)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = choose_trigger_target(&s, obj(theirs), &[]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Fear of Missing Out: "When this creature enters, discard a card, then
/// draw a card."
#[test]
fn fear_of_missing_out_discards_then_draws_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[FEAR_OF_MISSING_OUT, FOREST])
        .library(P0, &[MOUNTAIN, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FEAR_OF_MISSING_OUT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
}

/// Fear of Missing Out: "Delirium — Whenever this creature attacks for the
/// first time each turn, if there are four or more card types among cards
/// in your graveyard, untap target creature. After this phase, there is an
/// additional combat phase." Not the second time it attacks.
#[test]
fn fear_of_missing_out_with_delirium_untaps_and_adds_one_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[FEAR_OF_MISSING_OUT])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .graveyard(P0, &DELIRIUM_YARD)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let fear = s.find_on_battlefield(P0, &FEAR_OF_MISSING_OUT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack_with(&s, &[fear]);
    // Untap the tapped Bear Cub...
    let s = choose_trigger_target(&s, obj(bear), &[]);
    let s = resolve_top(&s);
    assert!(!s.object(bear).unwrap().tapped, "untapped");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    // ...and in the additional combat phase the Bear Cub can attack. A
    // second attack of the Fear itself (untapped) doesn't trigger it again.
    let s = attack(&s, P0, &[bear], P1);
    assert!(s.stack.is_empty());

    // Untapping the Fear itself: it attacks again in the additional combat
    // phase, and this isn't the first time that turn.
    let s = Scenario::new()
        .battlefield(P0, &[FEAR_OF_MISSING_OUT])
        .graveyard(P0, &DELIRIUM_YARD)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let fear = s.find_on_battlefield(P0, &FEAR_OF_MISSING_OUT).unwrap();
    let s = attack_with(&s, &[fear]);
    let s = choose_trigger_target(&s, obj(fear), &[]);
    let s = resolve_top(&s);
    assert!(!s.object(fear).unwrap().tapped, "untapped");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[fear], P1);
    assert!(s.stack.is_empty(), "not the first time it attacked");
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 16, "two attacks of 2 damage");
}

#[test]
fn fear_of_missing_out_without_delirium_does_not_trigger() {
    let s = Scenario::new()
        .battlefield(P0, &[FEAR_OF_MISSING_OUT])
        .graveyard(P0, &THREE_TYPES_YARD)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let fear = s.find_on_battlefield(P0, &FEAR_OF_MISSING_OUT).unwrap();
    let s = attack_with(&s, &[fear]);
    assert!(s.stack.is_empty());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.turn.step, Step::PostcombatMain, "no additional combat");
}

/// Grab the Prize: "As an additional cost to cast this spell, discard a
/// card. Draw two cards. If the discarded card wasn't a land card, Grab the
/// Prize deals 2 damage to each opponent." A nonland discard.
#[test]
fn grab_the_prize_discarding_a_nonland_deals_two_damage() {
    let s = Scenario::new()
        .hand(P0, &[GRAB_THE_PRIZE, BEAR_CUB])
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRAB_THE_PRIZE,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(bear)],
            ..Payment::from_pool()
        },
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn grab_the_prize_discarding_a_land_deals_no_damage() {
    let s = Scenario::new()
        .hand(P0, &[GRAB_THE_PRIZE, FOREST])
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRAB_THE_PRIZE,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(forest)],
            ..Payment::from_pool()
        },
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P1).life, 20);
}

/// Hand That Feeds: "Delirium — Whenever this creature attacks while there
/// are four or more card types among cards in your graveyard, it gets +2/+0
/// and gains menace until end of turn."
#[test]
fn hand_that_feeds_with_delirium_gets_power_and_menace_when_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[HAND_THAT_FEEDS])
        .graveyard(P0, &DELIRIUM_YARD)
        .build();
    let hand = s.find_on_battlefield(P0, &HAND_THAT_FEEDS).unwrap();
    let s = attack_with(&s, &[hand]);
    let s = resolve_top(&s);
    assert_eq!(s.power(hand), Some(4));
    assert!(s.has_keyword(hand, Keyword::Menace));
}

#[test]
fn hand_that_feeds_without_delirium_does_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[HAND_THAT_FEEDS])
        .graveyard(P0, &THREE_TYPES_YARD)
        .build();
    let hand = s.find_on_battlefield(P0, &HAND_THAT_FEEDS).unwrap();
    let s = attack_with(&s, &[hand]);
    assert!(s.stack.is_empty());
    assert_eq!(s.power(hand), Some(2));
    assert!(!s.has_keyword(hand, Keyword::Menace));
}

/// Impossible Inferno: "6 damage to target creature. Delirium — If there
/// are four or more card types among cards in your graveyard, exile the top
/// card of your library. You may play it until the end of your next turn."
#[test]
fn impossible_inferno_with_delirium_also_exiles_a_card_to_play() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[IMPOSSIBLE_INFERNO])
        .graveyard(P0, &DELIRIUM_YARD)
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &IMPOSSIBLE_INFERNO,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let s = play_exiled_land(&s, &MOUNTAIN);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

#[test]
fn impossible_inferno_without_delirium_only_deals_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[IMPOSSIBLE_INFERNO])
        .graveyard(P0, &THREE_TYPES_YARD)
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &IMPOSSIBLE_INFERNO,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
    assert!(s.exile.is_empty());
}

/// Whether P1's `blocker` may be declared as a blocker of `attacker`, from
/// the declare-blockers decision.
fn can_block_attacker(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    apply(
        &s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

/// Irreverent Gremlin: "Whenever another creature you control with power 2
/// or less enters, you may discard a card. If you do, draw a card. Do this
/// only once each turn." Yes, then a second creature the same turn does
/// nothing.
#[test]
fn irreverent_gremlin_loots_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[IRREVERENT_GREMLIN])
        .hand(P0, &[BEAR_CUB, BEAR_CUB, FOREST])
        .library(P0, &[MOUNTAIN, ISLAND])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    // The second creature: the trigger does nothing more this turn.
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), hand - 1, "only the cast Bear left");
}

/// Rule 603.2h: declining the discard isn't doing the action, so the next
/// small creature that turn triggers it again.
#[test]
fn irreverent_gremlin_declined_discard_does_not_use_up_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[IRREVERENT_GREMLIN])
        .hand(P0, &[BEAR_CUB, BEAR_CUB, FOREST])
        .library(P0, &[MOUNTAIN, ISLAND])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    // The discard is the "you may": an empty choice declines it.
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_none());
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(
        s.pending.is_some(),
        "the second Bear's trigger offers the loot"
    );
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
}

#[test]
fn irreverent_gremlin_may_decline_and_ignores_big_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[IRREVERENT_GREMLIN])
        .hand(P0, &[BEAR_CUB, FOREST])
        .library(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_none());

    // Power 4: no trigger at all.
    let s = Scenario::new()
        .battlefield(P0, &[IRREVERENT_GREMLIN])
        .hand(P0, &[FEAR_OF_BEING_HUNTED])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FEAR_OF_BEING_HUNTED,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none());
}

/// Most Valuable Slayer: "Whenever you attack, target attacking creature
/// gets +1/+0 and gains first strike until end of turn."
#[test]
fn most_valuable_slayer_pumps_an_attacking_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MOST_VALUABLE_SLAYER, BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let slayer = s.find_on_battlefield(P0, &MOST_VALUABLE_SLAYER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let idle = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack_with(&s, &[slayer, bear]);
    // Only attacking creatures are legal.
    let s = choose_trigger_target(&s, obj(bear), &[obj(idle)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
    assert_eq!(s.power(slayer), Some(2));
}

/// Norin, Swift Survivalist: "Norin can't block."
#[test]
fn norin_cant_block() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[NORIN_SWIFT_SURVIVALIST, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let norin = s.find_on_battlefield(P0, &NORIN_SWIFT_SURVIVALIST).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let attacker = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[attacker], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let try_block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(P0, vec![BlockDeclaration { blocker, attacker }]).build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!try_block(norin));
    assert!(try_block(bear));
}

/// Norin: "Whenever a creature you control becomes blocked, you may exile
/// it. You may play that card from exile this turn." Exiling the blocked
/// Bear Cub; it can be cast from exile in the second main phase.
#[test]
fn norin_exiles_a_blocked_creature_and_lets_you_play_it() {
    let s = Scenario::new()
        .battlefield(P0, &[NORIN_SWIFT_SURVIVALIST, BEAR_CUB, FOREST, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let blocker = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack_with(&s, &[bear]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, blocker, bear);
    let s = advance_until(&s, |s| {
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            })
        )
    });
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let card = exiled(&s, &BEAR_CUB);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::tap(&forests)).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn norin_may_decline_to_exile_the_blocked_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[NORIN_SWIFT_SURVIVALIST, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let blocker = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack_with(&s, &[bear]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, blocker, bear);
    let s = advance_until(&s, |s| {
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            })
        )
    });
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.exile.is_empty());
}

/// Piggy Bank: "When this creature dies, create a Treasure token."
#[test]
fn piggy_bank_makes_a_treasure_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[PIGGY_BANK])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bank = s.find_on_battlefield(P0, &PIGGY_BANK).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(bank)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &PIGGY_BANK).is_some());
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

/// Ragged Playmate: "{1}, {T}: Target creature with power 2 or less can't be
/// blocked this turn." Power 3 or more is refused.
#[test]
fn ragged_playmate_makes_a_small_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGGED_PLAYMATE, BEAR_CUB, FEAR_OF_BEING_HUNTED])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let playmate = s.find_on_battlefield(P0, &RAGGED_PLAYMATE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let big = s.find_on_battlefield(P0, &FEAR_OF_BEING_HUNTED).unwrap();
    let blocker = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, playmate, "can't be blocked");
    assert!(
        activate(&s, P0, playmate, i, vec![obj(big)], Payment::from_pool()).is_err(),
        "power 4 is too big"
    );
    let s =
        resolve_top(&activate(&s, P0, playmate, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    let s = attack_with(&s, &[bear]);
    assert!(!can_block_attacker(&s, blocker, bear));
}

/// Razorkin Hordecaller: "Haste. Whenever you attack, create a 1/1 red
/// Gremlin creature token." Once, however many creatures attack.
#[test]
fn razorkin_hordecaller_makes_one_gremlin_when_you_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[RAZORKIN_HORDECALLER, BEAR_CUB])
        .build();
    let caller = s.find_on_battlefield(P0, &RAZORKIN_HORDECALLER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(caller, Keyword::Haste));
    let s = attack_with(&s, &[caller, bear]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let gremlin = s.find_on_battlefield_named(P0, "Gremlin Token").unwrap();
    assert_eq!((s.power(gremlin), s.toughness(gremlin)), (Some(1), Some(1)));
    let gremlins = s
        .battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == "Gremlin Token")
        .count();
    assert_eq!(gremlins, 1);
}

/// Razorkin Needlehead: "This creature has first strike during your turn.
/// Whenever an opponent draws a card, this creature deals 1 damage to
/// them." Each card drawn; only an opponent's draw; first strike only on
/// your turn.
#[test]
fn razorkin_needlehead_pings_an_opponent_for_each_card_drawn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RAZORKIN_NEEDLEHEAD])
        .hand(P1, &[DIVINATION])
        .library(P1, &[MOUNTAIN, FOREST, ISLAND])
        .mana(P1, ManaType::Blue, 3)
        .build();
    let needlehead = s.find_on_battlefield(P0, &RAZORKIN_NEEDLEHEAD).unwrap();
    assert!(
        !s.has_keyword(needlehead, Keyword::FirstStrike),
        "not my turn"
    );
    let mut s = cast(&s, P1, &DIVINATION, vec![], Payment::from_pool());
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P1).life, 18, "one ping for each card");
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn razorkin_needlehead_ignores_its_controllers_draws_and_has_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[RAZORKIN_NEEDLEHEAD])
        .hand(P0, &[DIVINATION])
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let needlehead = s.find_on_battlefield(P0, &RAZORKIN_NEEDLEHEAD).unwrap();
    assert!(s.has_keyword(needlehead, Keyword::FirstStrike), "my turn");
    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, 20);
}

/// Ripchain Razorkin: "Reach. {2}{R}, Sacrifice a land: Draw a card."
#[test]
fn ripchain_razorkin_sacrifices_a_land_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[RIPCHAIN_RAZORKIN, FOREST, BEAR_CUB])
        .library(P0, &[MOUNTAIN, ISLAND])
        .mana(P0, ManaType::Red, 3)
        .build();
    let razorkin = s.find_on_battlefield(P0, &RIPCHAIN_RAZORKIN).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(razorkin, Keyword::Reach));
    let i = ability_index(&s, razorkin, "Sacrifice a land");
    // A creature isn't a land.
    assert!(
        activate(
            &s,
            P0,
            razorkin,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bear)],
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            razorkin,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
}

/// The Rollercrusher Ride: "When The Rollercrusher Ride enters, it deals X
/// damage to each of up to X target creatures." X = 2 hits two creatures.
#[test]
fn the_rollercrusher_ride_deals_x_damage_to_each_of_up_to_x_creatures() {
    let s = Scenario::new()
        .hand(P0, &[THE_ROLLERCRUSHER_RIDE])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let a = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let b = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let c = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &THE_ROLLERCRUSHER_RIDE,
        vec![],
        2,
        Payment::from_pool(),
    ));
    // Three targets exceed X = 2.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(a), obj(b), obj(c)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![obj(a), obj(b)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

/// The Rollercrusher Ride: "Delirium — If a source you control would deal
/// noncombat damage to a permanent or player while there are four or more
/// card types among cards in your graveyard, it deals double that damage
/// instead." Its own X = 1 damage is doubled to 2; without delirium it's 1.
#[test]
fn the_rollercrusher_ride_doubles_noncombat_damage_with_delirium() {
    let run = |yard: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[THE_ROLLERCRUSHER_RIDE])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .graveyard(P0, yard)
            .mana(P0, ManaType::Red, 4)
            .build();
        let bear = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast_x(
            &s,
            P0,
            &THE_ROLLERCRUSHER_RIDE,
            vec![],
            1,
            Payment::from_pool(),
        ));
        let s = choose_targets(&s, P0, vec![obj(bear)]);
        resolve_top(&s)
    };
    let with = run(&DELIRIUM_YARD);
    assert!(with.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let without = run(&THREE_TYPES_YARD);
    assert!(without.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// The Rollercrusher Ride doubles a Lightning Bolt to the face, but not
/// combat damage.
#[test]
fn the_rollercrusher_ride_doubles_bolts_but_not_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_ROLLERCRUSHER_RIDE, BEAR_CUB])
        .graveyard(P0, &DELIRIUM_YARD)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 14);
    let s = hit_unblocked(&s, bear);
    assert_eq!(s.player(P1).life, 12, "combat damage isn't doubled");
}

/// Turn Inside Out: "Target creature gets +3/+0 until end of turn. When it
/// dies this turn, manifest dread."
#[test]
fn turn_inside_out_manifests_dread_when_the_creature_dies() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[TURN_INSIDE_OUT, LIGHTNING_BOLT])
        .library(P0, &[MOUNTAIN, FOREST, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TURN_INSIDE_OUT,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(5));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let first = dread_first(&s);
    let s = choose(&s, P0, vec![first]);
    let manifested = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().face_down)
        .expect("a manifested creature");
    assert_eq!(s.object(manifested).unwrap().controller, P0);
    // The spell, the Bolt and the card not manifested.
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Turn Inside Out: a creature that survives doesn't manifest dread.
#[test]
fn turn_inside_out_does_nothing_more_if_the_creature_survives() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[TURN_INSIDE_OUT])
        .library(P0, &[MOUNTAIN, FOREST, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TURN_INSIDE_OUT,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(5));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Untimely Malfunction, mode 1: "Destroy target artifact."
#[test]
fn untimely_malfunction_destroys_an_artifact() {
    let s = Scenario::new()
        .battlefield(P1, &[CHAINSAW, GRIZZLY_BEARS])
        .hand(P0, &[UNTIMELY_MALFUNCTION])
        .mana(P0, ManaType::Red, 2)
        .build();
    let chainsaw = s.find_on_battlefield(P1, &CHAINSAW).unwrap();
    let bear = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast_mode_red(&s, vec![obj(bear)], 0).is_err(),
        "not an artifact"
    );
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &UNTIMELY_MALFUNCTION,
        vec![obj(chainsaw)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_in_graveyard(P1, &CHAINSAW).is_some());
}

fn try_cast_mode_red(
    s: &GameState,
    targets: Vec<Target>,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &UNTIMELY_MALFUNCTION).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Untimely Malfunction, mode 2: "Change the target of target spell or
/// ability with a single target."
#[test]
fn untimely_malfunction_changes_the_target_of_a_spell() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[UNTIMELY_MALFUNCTION, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let mut s = cast_mode(
        &s,
        P0,
        &UNTIMELY_MALFUNCTION,
        vec![obj(bolt)],
        Payment::from_pool(),
        Some(1),
    );
    s = resolve_top(&s);
    // The new target is chosen: the Grizzly Bears instead of the player.
    s = choose_targets(&s, P0, vec![obj(bear)]);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Untimely Malfunction, mode 3: "One or two target creatures can't block
/// this turn." Two targets; and one alone is enough.
#[test]
fn untimely_malfunction_stops_one_or_two_creatures_from_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS, AIR_ELEMENTAL])
        .hand(P0, &[UNTIMELY_MALFUNCTION])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let grizzly = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let flier = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let cast_it = |targets: Vec<Target>| {
        resolve_top(&cast_mode(
            &s,
            P0,
            &UNTIMELY_MALFUNCTION,
            targets,
            Payment::from_pool(),
            Some(2),
        ))
    };
    let two = cast_it(vec![obj(grizzly), obj(lions)]);
    let blocks =
        |s: &GameState, blocker| can_block_attacker(&attack_with(s, &[bear]), blocker, bear);
    assert!(!blocks(&two, grizzly));
    assert!(!blocks(&two, lions));
    assert!(blocks(&two, flier));
    let one = cast_it(vec![obj(grizzly), Target::Unchosen]);
    assert!(!blocks(&one, grizzly));
    assert!(blocks(&one, lions));
}

/// Vengeful Possession: "Gain control of target creature until end of turn.
/// Untap it. It gains haste until end of turn. You may discard a card. If
/// you do, draw a card."
#[test]
fn vengeful_possession_steals_untaps_and_may_loot() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[VENGEFUL_POSSESSION, FOREST])
        .library(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VENGEFUL_POSSESSION,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bear).unwrap().controller, P0);
    assert!(!s.object(bear).unwrap().tapped);
    assert!(s.has_keyword(bear, Keyword::Haste));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let looted = choose(&s, P0, vec![forest]);
    assert!(looted.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(looted.find_in_graveyard(P0, &FOREST).is_some());
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_hand(P0, &FOREST).is_some());
    assert!(declined.find_in_hand(P0, &MOUNTAIN).is_none());
}

/// Vicious Clown: "Whenever another creature you control with power 2 or
/// less enters, this creature gets +2/+0 until end of turn."
#[test]
fn vicious_clown_grows_when_a_small_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[VICIOUS_CLOWN])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let clown = s.find_on_battlefield(P0, &VICIOUS_CLOWN).unwrap();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.power(clown), Some(4));
}

#[test]
fn vicious_clown_ignores_big_and_opposing_creatures() {
    // Power 4: no trigger.
    let s = Scenario::new()
        .battlefield(P0, &[VICIOUS_CLOWN])
        .hand(P0, &[FEAR_OF_BEING_HUNTED])
        .mana(P0, ManaType::Red, 3)
        .build();
    let clown = s.find_on_battlefield(P0, &VICIOUS_CLOWN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FEAR_OF_BEING_HUNTED,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert_eq!(s.power(clown), Some(2));
    // An opponent's small creature: no trigger.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VICIOUS_CLOWN])
        .hand(P1, &[BEAR_CUB])
        .mana(P1, ManaType::Green, 2)
        .build();
    let clown = s.find_on_battlefield(P0, &VICIOUS_CLOWN).unwrap();
    let s = resolve_top(&cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    assert_eq!(s.power(clown), Some(2));
}

/// Waltz of Rage: "Target creature you control deals damage equal to its
/// power to each other creature. Until end of turn, whenever a creature you
/// control dies, exile the top card of your library. You may play it until
/// the end of your next turn."
#[test]
fn waltz_of_rage_damages_every_other_creature_and_exiles_for_each_of_yours() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[WALTZ_OF_RAGE])
        .library(P0, &[MOUNTAIN, FOREST, ISLAND])
        .mana(P0, ManaType::Red, 5)
        .build();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let their_bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // Only a creature I control can be the source.
    assert!(
        try_cast(
            &s,
            P0,
            &WALTZ_OF_RAGE,
            vec![obj(their_bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &WALTZ_OF_RAGE,
        vec![obj(grizzly)],
        Payment::from_pool(),
    ));
    // The Lions and the opposing Bear Cub died (2 damage each); the
    // source took none of it.
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // The Lions was mine: its death triggers the delayed ability (not the
    // opposing Bear Cub's).
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 1);
    assert_eq!(s.player(P0).library.len(), 2);
    let s = play_exiled_land(&s, &MOUNTAIN);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// Waltz of Rage's delayed trigger lasts this turn: a creature of mine that
/// dies later this turn exiles a card too.
#[test]
fn waltz_of_rage_triggers_for_later_deaths_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[WALTZ_OF_RAGE, LIGHTNING_BOLT])
        .library(P0, &[MOUNTAIN, FOREST, ISLAND])
        .mana(P0, ManaType::Red, 6)
        .build();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // The Lions dies to the Waltz (2 damage on a 2/1), then the Bear to
    // a Bolt: two creatures of mine, two exiled cards.
    let s = resolve_top(&cast(
        &s,
        P0,
        &WALTZ_OF_RAGE,
        vec![obj(grizzly)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(grizzly)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 2);
}

/// Infernal Phantom: "Eerie — Whenever an enchantment you control enters
/// and whenever you fully unlock a Room, this creature gets +2/+0 until end
/// of turn." An enchantment entering (a Room cast).
#[test]
fn infernal_phantom_grows_when_an_enchantment_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[INFERNAL_PHANTOM])
        .hand(P0, &[TICKET_BOOTH_TUNNEL_OF_HATE, BEAR_CUB])
        .library(P0, &[MOUNTAIN, FOREST, ISLAND])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let phantom = s.find_on_battlefield(P0, &INFERNAL_PHANTOM).unwrap();
    // A creature that isn't an enchantment doesn't.
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    assert_eq!(s.power(phantom), Some(2));
    // A Room is.
    let s = cast_room_half(
        &s,
        P0,
        &TICKET_BOOTH_TUNNEL_OF_HATE,
        SplitHalf::Left,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // The eerie trigger and the Room's own unlock trigger are on the stack.
    let mut s = s;
    while !s.stack.is_empty() {
        s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            let first = dread_first(&s);
            choose(&s, P0, vec![first])
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!(s.power(phantom), Some(4));
}

/// Infernal Phantom: fully unlocking a Room triggers it; unlocking only
/// one of its doors doesn't.
#[test]
fn infernal_phantom_grows_when_a_room_is_fully_unlocked() {
    let s = Scenario::new()
        .battlefield(P0, &[INFERNAL_PHANTOM, GLASSWORKS_SHATTERED_YARD])
        .unlocked(P0, &GLASSWORKS_SHATTERED_YARD, &[SplitHalf::Left])
        .mana(P0, ManaType::Red, 5)
        .build();
    let phantom = s.find_on_battlefield(P0, &INFERNAL_PHANTOM).unwrap();
    let room = s
        .find_on_battlefield(P0, &GLASSWORKS_SHATTERED_YARD)
        .unwrap();
    let s = unlock_door(&s, P0, room, SplitHalf::Right);
    let s = resolve_top(&s);
    assert_eq!(s.power(phantom), Some(4));

    let s = Scenario::new()
        .battlefield(P0, &[INFERNAL_PHANTOM, GLASSWORKS_SHATTERED_YARD])
        .mana(P0, ManaType::Red, 3)
        .build();
    let phantom = s.find_on_battlefield(P0, &INFERNAL_PHANTOM).unwrap();
    let room = s
        .find_on_battlefield(P0, &GLASSWORKS_SHATTERED_YARD)
        .unwrap();
    let s = unlock_door(&s, P0, room, SplitHalf::Left);
    assert_eq!(s.power(phantom), Some(2), "only one door");
}

/// Infernal Phantom: "When this creature dies, it deals damage equal to
/// its power to any target." A 2/3 deals 2.
#[test]
fn infernal_phantom_deals_damage_equal_to_its_power_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[INFERNAL_PHANTOM])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let phantom = s.find_on_battlefield(P0, &INFERNAL_PHANTOM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(phantom)],
        Payment::from_pool(),
    ));
    let s = choose_trigger_target(&s, Target::Player(P1), &[]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

// ----- Rooms ----------------------------------------------------------------

/// Glassworks: "When you unlock this door, this Room deals 4 damage to
/// target creature an opponent controls." Cast as the left half it enters
/// unlocked; only an opponent's creature is legal.
#[test]
fn glassworks_deals_four_damage_to_an_opponents_creature_when_cast() {
    let s = Scenario::new()
        .hand(P0, &[GLASSWORKS_SHATTERED_YARD])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_room_half(
        &s,
        P0,
        &GLASSWORKS_SHATTERED_YARD,
        SplitHalf::Left,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_trigger_target(&s, obj(theirs), &[obj(mine)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Glassworks: unlocking the door later triggers it too.
#[test]
fn glassworks_triggers_when_unlocked_later() {
    let s = Scenario::new()
        .battlefield(P0, &[GLASSWORKS_SHATTERED_YARD])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let room = s
        .find_on_battlefield(P0, &GLASSWORKS_SHATTERED_YARD)
        .unwrap();
    let s = unlock_door(&s, P0, room, SplitHalf::Left);
    let s = choose_trigger_target(&s, obj(theirs), &[]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Shattered Yard: "At the beginning of your end step, this Room deals 1
/// damage to each opponent." Only while that door is unlocked.
#[test]
fn shattered_yard_pings_each_opponent_at_your_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[GLASSWORKS_SHATTERED_YARD])
        .unlocked(P0, &GLASSWORKS_SHATTERED_YARD, &[SplitHalf::Right])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);

    let locked = Scenario::new()
        .battlefield(P0, &[GLASSWORKS_SHATTERED_YARD])
        .unlocked(P0, &GLASSWORKS_SHATTERED_YARD, &[SplitHalf::Left])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let locked = advance_until(&locked, |s| {
        s.turn.step == Step::End && s.priority.is_some()
    });
    assert!(locked.stack.is_empty());
    assert_eq!(locked.player(P1).life, 20);
}

/// Painter's Studio: "When you unlock this door, exile the top two cards of
/// your library. You may play them until the end of your next turn."
#[test]
fn painters_studio_exiles_two_cards_you_may_play() {
    let s = Scenario::new()
        .hand(P0, &[PAINTERS_STUDIO_DEFACED_GALLERY])
        .library(P0, &[MOUNTAIN, FOREST, ISLAND])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast_room_half(
        &s,
        P0,
        &PAINTERS_STUDIO_DEFACED_GALLERY,
        SplitHalf::Left,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 1);
    exiled(&s, &FOREST);
    let s = play_exiled_land(&s, &MOUNTAIN);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// Defaced Gallery: "Whenever you attack, attacking creatures you control
/// get +1/+0 until end of turn." Cast as the other half, the Room has only
/// Painter's Studio's door locked-out: no attack trigger.
#[test]
fn defaced_gallery_pumps_every_attacking_creature() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                PAINTERS_STUDIO_DEFACED_GALLERY,
                BEAR_CUB,
                GRIZZLY_BEARS,
                SAVANNAH_LIONS,
            ],
        )
        .unlocked(P0, &PAINTERS_STUDIO_DEFACED_GALLERY, &[SplitHalf::Right])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let idle = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let idle_power = s.power(idle);
    let s = attack_with(&s, &[bear, grizzly]);
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(grizzly), Some(3));
    assert_eq!(s.power(idle), idle_power, "not attacking");

    let locked = Scenario::new()
        .battlefield(P0, &[PAINTERS_STUDIO_DEFACED_GALLERY, BEAR_CUB])
        .unlocked(P0, &PAINTERS_STUDIO_DEFACED_GALLERY, &[SplitHalf::Left])
        .build();
    let bear = locked.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let locked = attack_with(&locked, &[bear]);
    assert!(locked.stack.is_empty());
}

/// Casting Defaced Gallery enters with only that door unlocked: Painter's
/// Studio's unlock trigger doesn't fire.
#[test]
fn casting_defaced_gallery_does_not_trigger_painters_studio() {
    let s = Scenario::new()
        .hand(P0, &[PAINTERS_STUDIO_DEFACED_GALLERY])
        .library(P0, &[MOUNTAIN, FOREST, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast_room_half(
        &s,
        P0,
        &PAINTERS_STUDIO_DEFACED_GALLERY,
        SplitHalf::Right,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Ticket Booth: "When you unlock this door, manifest dread."
#[test]
fn ticket_booth_manifests_dread_when_unlocked() {
    let s = Scenario::new()
        .hand(P0, &[TICKET_BOOTH_TUNNEL_OF_HATE])
        .library(P0, &[MOUNTAIN, FOREST, ISLAND])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast_room_half(
        &s,
        P0,
        &TICKET_BOOTH_TUNNEL_OF_HATE,
        SplitHalf::Left,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let first = dread_first(&s);
    let s = choose(&s, P0, vec![first]);
    let manifested = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().face_down)
        .expect("a manifested creature");
    assert_eq!(s.object(manifested).unwrap().controller, P0);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Tunnel of Hate: "Whenever you attack, target attacking creature gains
/// double strike until end of turn."
#[test]
fn tunnel_of_hate_gives_an_attacker_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[TICKET_BOOTH_TUNNEL_OF_HATE, BEAR_CUB, GRIZZLY_BEARS])
        .unlocked(P0, &TICKET_BOOTH_TUNNEL_OF_HATE, &[SplitHalf::Right])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let idle = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack_with(&s, &[bear]);
    let s = choose_trigger_target(&s, obj(bear), &[obj(idle)]);
    let s = resolve_top(&s);
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
    assert!(!s.has_keyword(idle, Keyword::DoubleStrike));
}

/// Infernal Phantom: its dies trigger uses its power as it last existed,
/// including the eerie bonus (+2/+0 until end of turn).
#[test]
fn infernal_phantom_deals_its_pumped_power_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[INFERNAL_PHANTOM, GLASSWORKS_SHATTERED_YARD])
        .unlocked(P0, &GLASSWORKS_SHATTERED_YARD, &[SplitHalf::Left])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 6)
        .build();
    let phantom = s.find_on_battlefield(P0, &INFERNAL_PHANTOM).unwrap();
    let room = s
        .find_on_battlefield(P0, &GLASSWORKS_SHATTERED_YARD)
        .unwrap();
    let s = resolve_top(&unlock_door(&s, P0, room, SplitHalf::Right));
    assert_eq!(s.power(phantom), Some(4));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(phantom)],
        Payment::from_pool(),
    ));
    let s = choose_trigger_target(&s, Target::Player(P1), &[]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
}

/// Trial of Agony: "Choose two target creatures controlled by the same
/// opponent. That player chooses one of those creatures. Trial of Agony
/// deals 5 damage to that creature, and the other can't block this turn."
/// The opponent chooses; the other can't block this turn; a creature of
/// the caster's can't be a target.
#[test]
fn trial_of_agony_lets_the_opponent_choose_the_victim() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .hand(P0, &[TRIAL_OF_AGONY])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let refused = try_cast(
        &s,
        P0,
        &TRIAL_OF_AGONY,
        vec![Target::Object(cub), Target::Object(lions)],
        Payment::from_pool(),
    );
    assert!(refused.is_err(), "not the caster's creature");
    let s = cast(
        &s,
        P0,
        &TRIAL_OF_AGONY,
        vec![Target::Object(cub), Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { player: P1, .. })),
        "the opponent chooses"
    );
    let s = choose(&s, P1, vec![bears]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[lions], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: cub,
                attacker: lions,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err(), "the other can't block this turn");
}

/// Charred Foyer // Warped Space: "At the beginning of your upkeep, exile
/// the top card of your library. You may play it this turn." and "Once each
/// turn, you may pay {0} rather than pay the mana cost for a spell you cast
/// from exile." The Craw Wurm exiled in the upkeep is cast for {0}; a card
/// in hand isn't cast from exile; with Warped Space locked, no {0}.
#[test]
fn charred_foyer_warped_space_casts_from_exile_for_free() {
    let start = |doors: &[SplitHalf]| {
        Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[CHARRED_FOYER_WARPED_SPACE])
            .unlocked(P0, &CHARRED_FOYER_WARPED_SPACE, doors)
            .library(P0, &[CRAW_WURM, FOREST])
            .hand(P0, &[GRIZZLY_BEARS])
            .unknown_library(P1, 5)
            .build()
    };
    let to_main = |s: &GameState| {
        let s = advance_until(s, |s| s.turn.active_player == P0 && !s.stack.is_empty());
        assert_eq!(s.turn.step, Step::Upkeep);
        let s = resolve_top(&s);
        advance_until(&s, |s| s.turn.step == Step::PrecombatMain)
    };
    let allowed = Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::default()
    };
    let s = to_main(&start(&[SplitHalf::Left, SplitHalf::Right]));
    let wurm = exiled(&s, &CRAW_WURM);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        cast_from(&s, P0, bears, vec![], allowed.clone()).is_err(),
        "not cast from exile"
    );
    let t = cast_from(&s, P0, wurm, vec![], allowed.clone()).unwrap();
    let t = resolve_top(&t);
    assert!(t.find_on_battlefield(P0, &CRAW_WURM).is_some());

    // Warped Space locked: Charred Foyer still exiles, but no {0}.
    let s = to_main(&start(&[SplitHalf::Left]));
    let wurm = exiled(&s, &CRAW_WURM);
    assert!(cast_from(&s, P0, wurm, vec![], allowed).is_err());
}

/// Overlord of the Boilerbilges: "Impending 4—{2}{R}{R}. Whenever this
/// permanent enters or attacks, it deals 4 damage to any target." Cast for
/// its impending cost it isn't a creature; the enters trigger hits a
/// creature.
#[test]
fn overlord_of_the_boilerbilges_impending_deals_four() {
    let s = Scenario::new()
        .hand(P0, &[OVERLORD_OF_THE_BOILERBILGES])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 4)
        .build();
    let paid = Payment {
        alternative: Some(AlternativeCost::Impending),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &OVERLORD_OF_THE_BOILERBILGES, vec![], paid));
    let overlord = s
        .find_on_battlefield(P0, &OVERLORD_OF_THE_BOILERBILGES)
        .unwrap();
    assert!(!s.characteristics(overlord).unwrap().is_creature());
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Cast for its mana cost: a 5/5 that deals 4 to a player on entering and
/// again on attacking.
#[test]
fn overlord_of_the_boilerbilges_hits_players_on_entering_and_attacking() {
    let s = Scenario::new()
        .hand(P0, &[OVERLORD_OF_THE_BOILERBILGES])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OVERLORD_OF_THE_BOILERBILGES,
        vec![],
        Payment::from_pool(),
    ));
    let overlord = s
        .find_on_battlefield(P0, &OVERLORD_OF_THE_BOILERBILGES)
        .unwrap();
    assert_eq!(s.power(overlord), Some(5));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OVERLORD_OF_THE_BOILERBILGES])
        .build();
    let overlord = s
        .find_on_battlefield(P0, &OVERLORD_OF_THE_BOILERBILGES)
        .unwrap();
    let s = attack(&s, P0, &[overlord], P1);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
}

/// Rules 120.3 / 614.9: the player dealt the damage is the one that can't gain
/// life, when a creature was the target (Jade Monolith).
#[test]
fn screaming_nemesis_looks_at_who_the_damage_was_dealt_to() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[SCREAMING_NEMESIS])
        .hand(P0, &[SHOCK])
        .battlefield(P1, &[JADE_MONOLITH, HILL_GIANT])
        .hand(P1, &[HEALING_SALVE])
        .build();
    let nemesis = bf(&s, P0, &SCREAMING_NEMESIS);
    let (monolith, giant) = (bf(&s, P1, &JADE_MONOLITH), bf(&s, P1, &HILL_GIANT));
    let at = |id| vec![Target::Object(id)];
    let s = resolve_top(&cast(&s, P0, &SHOCK, at(nemesis), Payment::from_pool()));
    let s = act(&choose_targets(&s, P0, at(giant)), GameAction::pass(P0));
    let s = activate(&s, P1, monolith, 0, at(giant), Payment::from_pool()).unwrap();
    let s = resolve_stack(&choose(&resolve_top(&s), P1, vec![nemesis]));
    assert_eq!(
        (s.player(P1).life, s.object(giant).unwrap().damage),
        (18, 0)
    );
    let s = act(&s, GameAction::pass(P0));
    let me = vec![Target::Player(P1)];
    let salve = GameAction::cast(P1, s.player(P1).hand[0])
        .mode(Some(0))
        .targets(me);
    let s = resolve_stack(&act(&s, salve.payment(Payment::from_pool()).build()));
    assert_eq!(s.player(P1).life, 18);
}
