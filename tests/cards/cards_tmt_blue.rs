//! Behaviour tests for the blue Teenage Mutant Ninja Turtles (TMT) cards:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// April O'Neil, Hacktivist: at the beginning of your end step, a card for
/// each card type among spells you've cast this turn (a creature and an
/// instant: two), none on a turn you cast nothing.
#[test]
fn april_oneil_draws_for_each_card_type_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[APRIL_ONEIL_HACKTIVIST])
        .hand(P0, &[BEAR_CUB, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .build();
    let quiet = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    assert!(quiet.turn.step == Step::End);
    let hand = quiet.player(P0).hand.len();
    assert_eq!(
        resolve_top(&quiet).player(P0).hand.len(),
        hand,
        "nothing cast"
    );

    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_from(&s, P0, bear, vec![], Payment::from_pool()).unwrap());
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let hand = s.player(P0).hand.len();
    assert_eq!(resolve_top(&s).player(P0).hand.len(), hand + 2);
}

fn blue_plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// P0's tokens with this name on the battlefield.
fn blue_tokens(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn blue_token(id: &OracleId) -> CardDefinition {
    cards::token(id).unwrap()
}

/// From a position before P0's attack: attacks P1 with `attackers`, no
/// blocks, up to the combat damage step's first trigger (on the stack or
/// asking for targets).
fn blue_attack_to_damage(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, attackers, P1);
    advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && (!s.stack.is_empty() || s.pending.is_some())
    })
}

/// Answers a pending "you may" with yes or no.
fn blue_may(s: &GameState, player: PlayerId, yes: bool) -> GameState {
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            })
        ),
        "expected a \"you may\", got {:?}",
        s.pending
    );
    option(s, player, yes as usize)
}

/// April, Reporter of the Weird: dealing 2 combat damage to a player, two
/// cards, then a discard (a real choice among three).
#[test]
fn april_reporter_draws_that_many_then_discards() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[APRIL_REPORTER_OF_THE_WEIRD])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let april = s
        .find_on_battlefield(P0, &APRIL_REPORTER_OF_THE_WEIRD)
        .unwrap();
    let s = resolve_top(&blue_attack_to_damage(&s, &[april]));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).hand.len(), 3, "drew two");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Bespoke Bō: entering, it returns up to one other target nonland
/// permanent to its owner's hand; equipped (Equip {3}), +2/+1 and
/// vigilance.
#[test]
fn bespoke_bo_bounces_and_equips() {
    let s = Scenario::new()
        .hand(P0, &[BESPOKE_BO])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GOBLIN_BOARDERS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &BESPOKE_BO, vec![], Payment::from_pool()));
    let goblin = s.find_on_battlefield(P1, &GOBLIN_BOARDERS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(goblin)]));
    assert!(s.find_in_hand(P1, &GOBLIN_BOARDERS).is_some());

    let bo = s.find_on_battlefield(P0, &BESPOKE_BO).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let equip = s
        .abilities_of(bo)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bo,
            equip,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
}

/// Bespoke Bō: "up to one": entering with no target, nothing returns.
#[test]
fn bespoke_bo_may_bounce_nothing() {
    let s = Scenario::new()
        .hand(P0, &[BESPOKE_BO])
        .battlefield(P1, &[GOBLIN_BOARDERS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &BESPOKE_BO, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(s.find_on_battlefield(P1, &GOBLIN_BOARDERS).is_some());
    assert!(s.stack.is_empty());
}

/// Buzz Bots: a flying, vigilant artifact creature; dying, a card.
#[test]
fn buzz_bots_draws_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BUZZ_BOTS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .library(P0, &[ISLAND])
        .build();
    let bots = s.find_on_battlefield(P0, &BUZZ_BOTS).unwrap();
    assert!(s.has_keyword(bots, Keyword::Flying));
    assert!(s.has_keyword(bots, Keyword::Vigilance));
    assert!(
        s.characteristics(bots)
            .unwrap()
            .has_type(CardType::Artifact)
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bots)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BUZZ_BOTS).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Crustacean Commando: entering, a Mutagen token.
#[test]
fn crustacean_commando_makes_a_mutagen() {
    let s = Scenario::new()
        .hand(P0, &[CRUSTACEAN_COMMANDO])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRUSTACEAN_COMMANDO,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(blue_tokens(&s, "Mutagen Token").len(), 1);
}

/// Does Machines: entering, mill two, draw two, then discard two (the
/// whole hand: no choice).
#[test]
fn does_machines_mills_draws_and_discards() {
    let s = Scenario::new()
        .hand(P0, &[DOES_MACHINES])
        .library(P0, &[ISLAND, ISLAND, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &DOES_MACHINES, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.player(P0).hand.is_empty());
    assert!(s.player(P0).library.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 4);
}

/// Does Machines level 2: becoming level 2, up to two target artifact
/// cards from your graveyard return to your hand (not a creature card).
#[test]
fn does_machines_level_two_returns_artifact_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[DOES_MACHINES])
        .graveyard(P0, &[HEDRON_ARCHIVE, BUZZ_BOTS, BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let class = s.find_on_battlefield(P0, &DOES_MACHINES).unwrap();
    let index = ability_index(&s, class, "Level 2");
    let s = resolve_top(&activate(&s, P0, class, index, vec![], Payment::from_pool()).unwrap());
    let archive = s.find_in_graveyard(P0, &HEDRON_ARCHIVE).unwrap();
    let bots = s.find_in_graveyard(P0, &BUZZ_BOTS).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        !s.legal_targets(
            &TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(CardType::Artifact)
            ),
            P0,
            Some(class)
        )
        .contains(&Target::Object(bear))
    );
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(archive), Target::Object(bots)],
    ));
    assert!(s.find_in_hand(P0, &HEDRON_ARCHIVE).is_some());
    assert!(s.find_in_hand(P0, &BUZZ_BOTS).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Does Machines level 3: at the beginning of combat on your turn, three
/// +1/+1 counters on target artifact you control; a noncreature one
/// becomes a 0/0 Robot creature (3/3), an artifact creature just grows.
#[test]
fn does_machines_level_three_animates_an_artifact() {
    for (animated, food) in [(true, true), (false, false)] {
        let mut scenario = Scenario::new()
            .battlefield(P0, &[DOES_MACHINES])
            .class_level(P0, &DOES_MACHINES, 3);
        scenario = if food {
            scenario.permanent(P0, blue_token(&cards::token_ids::FOOD))
        } else {
            scenario.battlefield(P0, &[BUZZ_BOTS])
        };
        let s = scenario.build();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        });
        assert_eq!(s.turn.step, Step::BeginningOfCombat);
        let artifact = if food {
            blue_tokens(&s, "Food Token")[0]
        } else {
            s.find_on_battlefield(P0, &BUZZ_BOTS).unwrap()
        };
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(artifact)]));
        assert_eq!(blue_plus_counters(&s, artifact), 3);
        let c = s.characteristics(artifact).unwrap();
        assert!(c.has_type(CardType::Creature));
        assert!(c.has_type(CardType::Artifact));
        if animated {
            assert!(c.has_subtype("Robot"));
            assert!(c.has_subtype("Food"));
            assert_eq!(s.power(artifact), Some(3));
            assert_eq!(s.toughness(artifact), Some(3));
        } else {
            assert_eq!(s.power(artifact), Some(4));
            assert_eq!(s.toughness(artifact), Some(4));
        }
    }
}

/// Donatello, Gadget Master: dealing combat damage to a player, a token
/// copy of target artifact you control.
#[test]
fn donatello_gadget_master_copies_an_artifact() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[DONATELLO_GADGET_MASTER])
        .permanent(P0, blue_token(&cards::token_ids::FOOD))
        .build();
    let don = s.find_on_battlefield(P0, &DONATELLO_GADGET_MASTER).unwrap();
    let s = blue_attack_to_damage(&s, &[don]);
    let food = blue_tokens(&s, "Food Token")[0];
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(food)]));
    assert_eq!(blue_tokens(&s, "Food Token").len(), 2);
}

/// Donatello, Gadget Master: cast for its sneak cost {1}{U} during the
/// declare blockers step, he enters tapped and attacking.
#[test]
fn donatello_gadget_master_sneaks_in() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, ISLAND, ISLAND])
        .hand(P0, &[DONATELLO_GADGET_MASTER])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = blue_sneak(&s, &DONATELLO_GADGET_MASTER, bear);
    let s = resolve_top(&s);
    let don = s.find_on_battlefield(P0, &DONATELLO_GADGET_MASTER).unwrap();
    assert!(s.object(don).unwrap().tapped);
    assert_eq!(
        s.object(don).unwrap().attacking,
        Some(AttackTarget::Player(P1))
    );
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Attacks with P0's `attacker` (unblocked) and casts `card` for its sneak
/// cost in the declare blockers step, returning the attacker, paying with
/// P0's Islands.
fn blue_sneak(s: &GameState, card: &OracleId, attacker: ObjectId) -> GameState {
    let s = attack(s, P0, &[attacker], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers && s.pending.is_none()
    });
    let payment = Payment {
        additional: vec![AdditionalCost::Return(attacker)],
        alternative: Some(AlternativeCost::Sneak),
        ..Payment::tap(&s.find_all_on_battlefield(P0, &ISLAND))
    };
    cast(&s, P0, card, vec![], payment)
}

/// Donatello, Mutant Mechanic: {T}: three +1/+1 counters on target
/// artifact you control; a noncreature one becomes a 0/0 Robot creature.
#[test]
fn donatello_mutant_mechanic_animates_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[DONATELLO_MUTANT_MECHANIC])
        .permanent(P0, blue_token(&cards::token_ids::FOOD))
        .build();
    let don = s
        .find_on_battlefield(P0, &DONATELLO_MUTANT_MECHANIC)
        .unwrap();
    let food = blue_tokens(&s, "Food Token")[0];
    let index = ability_index(&s, don, "Put three");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            don,
            index,
            vec![Target::Object(food)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(don).unwrap().tapped);
    assert_eq!(blue_plus_counters(&s, food), 3);
    assert!(s.characteristics(food).unwrap().has_subtype("Robot"));
    assert_eq!(s.power(food), Some(3));
}

/// Donatello, Mutant Mechanic: an artifact you control with counters on it
/// going to the graveyard, its counters move to up to one target artifact
/// or creature you control; none chosen, nothing; an artifact without
/// counters doesn't trigger it.
#[test]
fn donatello_mutant_mechanic_salvages_counters() {
    for target in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[DONATELLO_MUTANT_MECHANIC, BEAR_CUB])
            .permanent(P0, blue_token(&cards::token_ids::FOOD))
            .counters(P0, &cards::token_ids::FOOD, CounterKind::PlusOnePlusOne, 2)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let food = blue_tokens(&s, "Food Token")[0];
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let index = ability_index(&s, food, "gain 3 life");
        let s = activate(&s, P0, food, index, vec![], Payment::from_pool()).unwrap();
        let targets = if target {
            vec![Target::Object(bear)]
        } else {
            vec![]
        };
        let s = resolve_top(&choose_targets(&s, P0, targets));
        assert_eq!(blue_plus_counters(&s, bear), if target { 2 } else { 0 });
    }

    let s = Scenario::new()
        .battlefield(P0, &[DONATELLO_MUTANT_MECHANIC, BEAR_CUB])
        .permanent(P0, blue_token(&cards::token_ids::FOOD))
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let food = blue_tokens(&s, "Food Token")[0];
    let index = ability_index(&s, food, "gain 3 life");
    let s = activate(&s, P0, food, index, vec![], Payment::from_pool()).unwrap();
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1, "only the Food's ability");
}

/// Donatello, Turtle Techie: entering, a card if you control an artifact;
/// none without one.
#[test]
fn donatello_turtle_techie_draws_with_an_artifact() {
    for artifact in [true, false] {
        let mut scenario = Scenario::new()
            .hand(P0, &[DONATELLO_TURTLE_TECHIE])
            .library(P0, &[ISLAND])
            .mana(P0, ManaType::Blue, 4);
        if artifact {
            scenario = scenario.permanent(P0, blue_token(&cards::token_ids::FOOD));
        }
        let s = resolve_top(&cast(
            &scenario.build(),
            P0,
            &DONATELLO_TURTLE_TECHIE,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(s.stack.len(), artifact as usize);
        let s = resolve_top(&s);
        assert_eq!(s.find_in_hand(P0, &ISLAND).is_some(), artifact);
    }
}

/// Donatello, Way with Machines: a +1/+1 counter whenever an artifact you
/// control enters; a nonartifact creature, nothing.
#[test]
fn donatello_way_with_machines_grows_with_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[DONATELLO_WAY_WITH_MACHINES])
        .hand(P0, &[BUZZ_BOTS, BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let don = s
        .find_on_battlefield(P0, &DONATELLO_WAY_WITH_MACHINES)
        .unwrap();
    assert!(s.has_keyword(don, Keyword::Flying));
    let s = resolve_top(&cast(&s, P0, &BUZZ_BOTS, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(blue_plus_counters(&s, don), 1);
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    assert_eq!(blue_plus_counters(&s, don), 1);
}

/// Donatello's Technique: two cards, for its sneak cost {U} in the declare
/// blockers step (a sorcery, cast then).
#[test]
fn donatellos_technique_sneaks_two_cards() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, ISLAND])
        .hand(P0, &[DONATELLOS_TECHNIQUE])
        .library(P0, &[ISLAND, FOREST])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&blue_sneak(&s, &DONATELLOS_TECHNIQUE, bear));
    assert_eq!(s.player(P0).hand.len(), 3, "the Bear and two cards");
    assert!(s.find_in_graveyard(P0, &DONATELLOS_TECHNIQUE).is_some());
}

/// Fugitive Droid: unblockable once an artifact entered under your
/// control this turn; blockable otherwise.
#[test]
fn fugitive_droid_is_unblockable_after_an_artifact_enters() {
    for artifact in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[FUGITIVE_DROID])
            .hand(P0, &[BUZZ_BOTS])
            .battlefield(P1, &[GOBLIN_BOARDERS])
            .mana(P0, ManaType::Blue, 2)
            .build();
        let s = if artifact {
            resolve_top(&cast(&s, P0, &BUZZ_BOTS, vec![], Payment::from_pool()))
        } else {
            s
        };
        let droid = s.find_on_battlefield(P0, &FUGITIVE_DROID).unwrap();
        let goblin = s.find_on_battlefield(P1, &GOBLIN_BOARDERS).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[droid], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let blocked = apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: goblin,
                    attacker: droid,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(blocked.is_ok(), !artifact);
    }
}

/// Fugitive Droid: an artifact "entered the battlefield under your
/// control" by who controlled it as it entered (rule 110.2): one given away
/// afterwards still counts.
#[test]
fn fugitive_droid_counts_an_artifact_that_entered_under_your_control() {
    let s = Scenario::new()
        .battlefield(P0, &[FUGITIVE_DROID])
        .hand(P0, &[BUZZ_BOTS, HARMLESS_OFFERING])
        .battlefield(P1, &[GOBLIN_BOARDERS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &BUZZ_BOTS, vec![], Payment::from_pool()));
    let bots = s.find_on_battlefield(P0, &BUZZ_BOTS).unwrap();
    let s = give_away(&s, P0, bots);
    let droid = s.find_on_battlefield(P0, &FUGITIVE_DROID).unwrap();
    let goblin = s.find_on_battlefield(P1, &GOBLIN_BOARDERS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[droid], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = GameAction::declare_blockers(
        P1,
        vec![BlockDeclaration {
            blocker: goblin,
            attacker: droid,
        }],
    )
    .build();
    assert!(apply(&s, blocks, &ApplyFlags::NONE).is_err());
}

/// Fugitive Droid: {U}, sacrifice it: counter target spell that targets an
/// artifact or creature you control; a spell targeting only an opponent's
/// creature can't be targeted.
#[test]
fn fugitive_droid_counters_a_spell_targeting_your_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[FUGITIVE_DROID, BEAR_CUB])
        .battlefield(P1, &[GOBLIN_BOARDERS])
        .hand(P0, &[GIANT_GROWTH, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let droid = s.find_on_battlefield(P0, &FUGITIVE_DROID).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let goblin = s.find_on_battlefield(P1, &GOBLIN_BOARDERS).unwrap();
    let index = ability_index(&s, droid, "Counter target spell");

    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(goblin)],
        Payment::from_pool(),
    );
    let spell = spell_at(&bolt, 0);
    assert!(
        activate(
            &bolt,
            P0,
            droid,
            index,
            vec![Target::Object(spell)],
            Payment::from_pool()
        )
        .is_err()
    );

    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let spell = spell_at(&s, 0);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            droid,
            index,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &FUGITIVE_DROID).is_some());
    assert!(s.find_in_graveyard(P0, &GIANT_GROWTH).is_some());
    assert!(s.stack.is_empty());
    assert_eq!(s.power(bear), Some(2));
}

/// Kitsune, Dragon's Daughter: entering, you may exchange control of two
/// other target creatures controlled by different players (yes).
#[test]
fn kitsune_exchanges_creatures_as_she_enters() {
    let s = Scenario::new()
        .hand(P0, &[KITSUNE_DRAGONS_DAUGHTER])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GOBLIN_BOARDERS])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KITSUNE_DRAGONS_DAUGHTER,
        vec![],
        Payment::from_pool(),
    ));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let goblin = s.find_on_battlefield(P1, &GOBLIN_BOARDERS).unwrap();
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bear), Target::Object(goblin)],
    ));
    let s = blue_may(&s, P0, true);
    assert_eq!(s.object(bear).unwrap().controller, P1);
    assert_eq!(s.object(goblin).unwrap().controller, P0);
}

/// Kitsune, Dragon's Daughter: dealing combat damage to a player, the same
/// "you may"; declined, nothing changes.
#[test]
fn kitsune_may_decline_after_combat_damage() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[KITSUNE_DRAGONS_DAUGHTER, BEAR_CUB])
        .battlefield(P1, &[GOBLIN_BOARDERS])
        .build();
    let kitsune = s
        .find_on_battlefield(P0, &KITSUNE_DRAGONS_DAUGHTER)
        .unwrap();
    assert!(s.has_keyword(kitsune, Keyword::Vigilance));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let goblin = s.find_on_battlefield(P1, &GOBLIN_BOARDERS).unwrap();
    let s = blue_attack_to_damage(&s, &[kitsune]);
    assert!(!s.object(kitsune).unwrap().tapped, "vigilance");
    assert_eq!(s.player(P1).life, 14);
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bear), Target::Object(goblin)],
    ));
    let s = blue_may(&s, P0, false);
    assert_eq!(s.object(bear).unwrap().controller, P0);
    assert_eq!(s.object(goblin).unwrap().controller, P1);
}

/// Kitsune's Technique: target opponent mills half their library, rounded
/// up (five cards: three).
#[test]
fn kitsunes_technique_mills_half_rounded_up() {
    let s = Scenario::new()
        .hand(P0, &[KITSUNES_TECHNIQUE])
        .library(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KITSUNES_TECHNIQUE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert_eq!(s.player(P1).library.len(), 2);
}

/// Krang, Master Mind: affinity for artifacts (three: {5}), draws up to
/// four cards in hand as he enters, and gets +1/+0 for each other artifact
/// you control; with four cards in hand, no trigger.
#[test]
fn krang_refills_the_hand_and_counts_artifacts() {
    let foods = || blue_token(&cards::token_ids::FOOD);
    let s = Scenario::new()
        .hand(P0, &[KRANG_MASTER_MIND, ISLAND])
        .permanent(P0, foods())
        .permanent(P0, foods())
        .permanent(P0, foods())
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KRANG_MASTER_MIND,
        vec![],
        Payment::from_pool(),
    ));
    let krang = s.find_on_battlefield(P0, &KRANG_MASTER_MIND).unwrap();
    assert_eq!(s.power(krang), Some(4), "three other artifacts");
    assert_eq!(s.toughness(krang), Some(4));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 4, "the Island and three more");

    let s = Scenario::new()
        .hand(P0, &[KRANG_MASTER_MIND, ISLAND, ISLAND, ISLAND, ISLAND])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Blue, 8)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KRANG_MASTER_MIND,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "four cards in hand");
    let krang = s.find_on_battlefield(P0, &KRANG_MASTER_MIND).unwrap();
    assert_eq!(s.power(krang), Some(1));
}

/// Metalhead: entering, up to one other target artifact or creature
/// returns to its owner's hand.
#[test]
fn metalhead_bounces_as_he_enters() {
    let s = Scenario::new()
        .hand(P0, &[METALHEAD])
        .battlefield(P1, &[GOBLIN_BOARDERS])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &METALHEAD, vec![], Payment::from_pool()));
    let goblin = s.find_on_battlefield(P1, &GOBLIN_BOARDERS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(goblin)]));
    assert!(s.find_in_hand(P1, &GOBLIN_BOARDERS).is_some());
    assert!(s.find_on_battlefield(P0, &METALHEAD).is_some());
}

/// Metalhead: {R}, sacrifice another artifact: a +1/+1 counter, menace and
/// haste until end of turn; he can't sacrifice himself.
#[test]
fn metalhead_feeds_on_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[METALHEAD])
        .permanent(P0, blue_token(&cards::token_ids::FOOD))
        .mana(P0, ManaType::Red, 1)
        .build();
    let metalhead = s.find_on_battlefield(P0, &METALHEAD).unwrap();
    let food = blue_tokens(&s, "Food Token")[0];
    let index = ability_index(&s, metalhead, "Sacrifice another artifact");
    let with = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, metalhead, index, vec![], with(metalhead)).is_err());
    let s = resolve_top(&activate(&s, P0, metalhead, index, vec![], with(food)).unwrap());
    assert!(blue_tokens(&s, "Food Token").is_empty());
    assert_eq!(blue_plus_counters(&s, metalhead), 1);
    assert!(s.has_keyword(metalhead, Keyword::Menace));
    assert!(s.has_keyword(metalhead, Keyword::Haste));
}

/// Mind Transfer Protocol: target artifact becomes a 4/5 artifact creature
/// until end of turn (keeping its other types), and a card.
#[test]
fn mind_transfer_protocol_animates_until_end_of_turn() {
    let s = Scenario::new()
        .hand(P0, &[MIND_TRANSFER_PROTOCOL])
        .permanent(P0, blue_token(&cards::token_ids::FOOD))
        .library(P0, &[ISLAND])
        .unknown_library(P1, 2)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let food = blue_tokens(&s, "Food Token")[0];
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIND_TRANSFER_PROTOCOL,
        vec![Target::Object(food)],
        Payment::from_pool(),
    ));
    let c = s.characteristics(food).unwrap();
    assert!(c.has_type(CardType::Creature) && c.has_type(CardType::Artifact));
    assert!(c.has_subtype("Food"));
    assert_eq!(s.power(food), Some(4));
    assert_eq!(s.toughness(food), Some(5));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(
        !s.characteristics(food)
            .unwrap()
            .has_type(CardType::Creature)
    );
}

/// Mondo Gecko: until end of turn it becomes the chosen color with
/// hexproof from it; dealing combat damage to a player, a card for each
/// color among your permanents (blue Gecko and green Bear: two; red once
/// it became red: still two, red and green).
#[test]
fn mondo_gecko_changes_color_and_draws_for_colors() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[MONDO_GECKO, BEAR_CUB])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 5)
        .battlefield(P1, &[GOBLIN_BOARDERS])
        .build();
    let gecko = s.find_on_battlefield(P0, &MONDO_GECKO).unwrap();
    let index = ability_index(&s, gecko, "Discard a card");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::Discard(forest)];
    let s = resolve_top(&activate(&s, P0, gecko, index, vec![], payment).unwrap());
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = option(&s, P0, red);
    assert_eq!(s.characteristics(gecko).unwrap().colors, vec![Color::Red]);
    let goblin = s.find_on_battlefield(P1, &GOBLIN_BOARDERS).unwrap();
    assert!(
        !s.legal_targets(&TargetSpec::creature(), P1, Some(goblin))
            .contains(&Target::Object(gecko)),
        "hexproof from red"
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[gecko], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let hand = s.player(P0).hand.len();
    assert_eq!(resolve_top(&s).player(P0).hand.len(), hand + 2);
}

/// Ooze Spill: counter target spell, and a Mutagen token.
#[test]
fn ooze_spill_counters_and_makes_a_mutagen() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH, OOZE_SPILL])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let spell = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &OOZE_SPILL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GIANT_GROWTH).is_some());
    assert!(s.stack.is_empty());
    assert_eq!(blue_tokens(&s, "Mutagen Token").len(), 1);
    assert_eq!(s.power(bear), Some(2));
}

/// Ray Fillet, Man Ray: a flier; entering, a Mutagen token.
#[test]
fn ray_fillet_makes_a_mutagen() {
    let s = Scenario::new()
        .hand(P0, &[RAY_FILLET_MAN_RAY])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAY_FILLET_MAN_RAY,
        vec![],
        Payment::from_pool(),
    ));
    let ray = s.find_on_battlefield(P0, &RAY_FILLET_MAN_RAY).unwrap();
    assert!(s.has_keyword(ray, Keyword::Flying));
    let s = resolve_top(&s);
    assert_eq!(blue_tokens(&s, "Mutagen Token").len(), 1);
}

/// Ray Fillet, Man Ray: {2}, remove a +1/+1 counter from a creature you
/// control: a card; without a counter to remove, it can't be activated.
#[test]
fn ray_fillet_trades_counters_for_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[RAY_FILLET_MAN_RAY, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let ray = s.find_on_battlefield(P0, &RAY_FILLET_MAN_RAY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, ray, "Draw a card");
    let remove = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            id,
            CounterKind::PlusOnePlusOne,
            1,
        )])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, ray, index, vec![], remove(bear)).unwrap());
    assert_eq!(blue_plus_counters(&s, bear), 0);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(activate(&s, P0, ray, index, vec![], remove(bear)).is_err());
}

/// Renet, Temporal Apprentice: flashed in, every other nonland permanent
/// that entered this turn returns to its owner's hand (the Buzz Bots cast
/// this turn); older ones and a land played this turn stay.
#[test]
fn renet_undoes_this_turns_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BUZZ_BOTS, ISLAND, RENET_TEMPORAL_APPRENTICE])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &BUZZ_BOTS, vec![], Payment::from_pool()));
    let s = play_land(&s, P0, &ISLAND);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RENET_TEMPORAL_APPRENTICE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &BUZZ_BOTS).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
    assert!(
        s.find_on_battlefield(P0, &RENET_TEMPORAL_APPRENTICE)
            .is_some()
    );
}

/// Renet, Temporal Apprentice: flash, cast in the opponent's turn.
#[test]
fn renet_has_flash() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[RENET_TEMPORAL_APPRENTICE])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = advance_until(&s, |s| s.priority == Some(P0));
    assert!(
        try_cast(
            &s,
            P0,
            &RENET_TEMPORAL_APPRENTICE,
            vec![],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Retro-Mutation: the enchanted creature is a Turtle 0/1 with no
/// abilities (a Serra Angel loses flying and vigilance), and it can't
/// attack.
#[test]
fn retro_mutation_turns_a_creature_into_a_turtle() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .attached(P0, &RETRO_MUTATION, P0, &SERRA_ANGEL)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let c = s.characteristics(angel).unwrap();
    assert_eq!(c.subtypes, vec!["Turtle".to_string()]);
    assert_eq!(s.power(angel), Some(0));
    assert_eq!(s.toughness(angel), Some(1));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(!s.has_keyword(angel, Keyword::Vigilance));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: angel,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

/// Retro-Mutation: flash, cast on an opponent's creature.
#[test]
fn retro_mutation_is_cast_with_flash() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[GOBLIN_BOARDERS])
        .hand(P0, &[RETRO_MUTATION])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = advance_until(&s, |s| s.priority == Some(P0));
    let goblin = s.find_on_battlefield(P1, &GOBLIN_BOARDERS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RETRO_MUTATION,
        vec![Target::Object(goblin)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(goblin), Some(0));
}

/// Return to the Sewers: the creature's owner puts it on the top or bottom
/// of their library (the bottom); you create a Mutagen token.
#[test]
fn return_to_the_sewers_tucks_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[RETURN_TO_THE_SEWERS])
        .battlefield(P1, &[GOBLIN_BOARDERS])
        .library(P1, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let goblin = s.find_on_battlefield(P1, &GOBLIN_BOARDERS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RETURN_TO_THE_SEWERS,
        vec![Target::Object(goblin)],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::TopOrBottom { .. },
            ..
        })
    ));
    let s = option(&s, P1, 1);
    let bottom = *s.player(P1).library.last().unwrap();
    assert_eq!(
        s.object(bottom).unwrap().card.oracle_id,
        Some(GOBLIN_BOARDERS)
    );
    assert_eq!(blue_tokens(&s, "Mutagen Token").len(), 1);
}

/// Sewer-veillance Cam: entering, you may tap or untap target creature
/// (tap); leaving (sacrificed for {3}{U}: two cards), again (untap).
#[test]
fn sewer_veillance_cam_taps_and_untaps() {
    let s = Scenario::new()
        .hand(P0, &[SEWER_VEILLANCE_CAM])
        .battlefield(P1, &[GOBLIN_BOARDERS])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let goblin = s.find_on_battlefield(P1, &GOBLIN_BOARDERS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEWER_VEILLANCE_CAM,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(goblin)]));
    let s = blue_may(&s, P0, true);
    let s = option(&s, P0, 0);
    assert!(s.object(goblin).unwrap().tapped);

    let cam = s.find_on_battlefield(P0, &SEWER_VEILLANCE_CAM).unwrap();
    let index = ability_index(&s, cam, "Draw two cards");
    let s = activate(&s, P0, cam, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(goblin)]));
    let s = blue_may(&s, P0, true);
    let s = option(&s, P0, 1);
    assert!(!s.object(goblin).unwrap().tapped);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Sewer-veillance Cam: declining the "you may" leaves the creature as it
/// was.
#[test]
fn sewer_veillance_cam_may_do_nothing() {
    let s = Scenario::new()
        .hand(P0, &[SEWER_VEILLANCE_CAM])
        .battlefield(P1, &[GOBLIN_BOARDERS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let goblin = s.find_on_battlefield(P1, &GOBLIN_BOARDERS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEWER_VEILLANCE_CAM,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(goblin)]));
    let s = blue_may(&s, P0, false);
    assert!(!s.object(goblin).unwrap().tapped);
    assert!(s.stack.is_empty());
}

/// Stockman, Mad Fly-entist: a flier; entering, draw a card, then discard
/// a card.
#[test]
fn stockman_loots_as_he_enters() {
    let s = Scenario::new()
        .hand(P0, &[STOCKMAN_MAD_FLY_ENTIST, FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STOCKMAN_MAD_FLY_ENTIST,
        vec![],
        Payment::from_pool(),
    ));
    let stockman = s.find_on_battlefield(P0, &STOCKMAN_MAD_FLY_ENTIST).unwrap();
    assert!(s.has_keyword(stockman, Keyword::Flying));
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Stockman, Mad Fly-entist: Islandcycling {2}.
#[test]
fn stockman_islandcycles() {
    let s = Scenario::new()
        .hand(P0, &[STOCKMAN_MAD_FLY_ENTIST])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let stockman = s.find_in_hand(P0, &STOCKMAN_MAD_FLY_ENTIST).unwrap();
    let index = s
        .abilities_of(stockman)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, stockman, index, vec![], Payment::from_pool()).unwrap());
    let s = if s.pending.is_some() {
        let island = s
            .player(P0)
            .library
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.name == "Island")
            .unwrap();
        choose(&s, P0, vec![island])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &STOCKMAN_MAD_FLY_ENTIST).is_some());
}

/// Turtles in Time: every creature returns to its owner's hand; each
/// player may shuffle hand and graveyard into their library and draw
/// seven (P0 does, P1 doesn't); then it exiles itself.
#[test]
fn turtles_in_time_rewinds_the_game() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GOBLIN_BOARDERS])
        .hand(P0, &[TURTLES_IN_TIME, FOREST])
        .graveyard(P0, &[ISLAND])
        .graveyard(P1, &[ISLAND])
        .library(P0, &[ISLAND; 6])
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TURTLES_IN_TIME,
        vec![],
        Payment::from_pool(),
    ));
    let s = blue_may(&s, P0, true);
    let s = blue_may(&s, P1, false);
    assert!(s.permanents().all(|o| !o.card.is_creature()));
    assert_eq!(s.player(P0).hand.len(), 7);
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(
        s.player(P0).library.len(),
        2,
        "six, plus the Bear, the Forest and the Island, less seven"
    );
    assert_eq!(s.player(P1).hand.len(), 1, "the Goblin");
    assert_eq!(s.player(P1).graveyard.len(), 1);
    exiled(&s, &TURTLES_IN_TIME);
}

/// Utrom Scientists: entering, tap up to one target creature and put a
/// stun counter on it; with no target, nothing.
#[test]
fn utrom_scientists_stun_a_creature() {
    for target in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[UTROM_SCIENTISTS])
            .battlefield(P1, &[GOBLIN_BOARDERS])
            .mana(P0, ManaType::Blue, 3)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &UTROM_SCIENTISTS,
            vec![],
            Payment::from_pool(),
        ));
        let goblin = s.find_on_battlefield(P1, &GOBLIN_BOARDERS).unwrap();
        let targets = if target {
            vec![Target::Object(goblin)]
        } else {
            vec![]
        };
        let s = resolve_top(&choose_targets(&s, P0, targets));
        let o = s.object(goblin).unwrap();
        assert_eq!(o.tapped, target);
        assert_eq!(o.counter(&CounterKind::Named("stun".into())), target as u32);
    }
}
