//! Behaviour tests for the multicolored Outlaws of Thunder Junction (OTJ)
//! cards: each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves the stack, answering any new-targets choice with `targets`.
fn settle_choosing(s: &GameState, targets: Vec<Target>) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() || s.pending.is_some() {
        s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            choose_targets(&s, P0, targets.clone())
        } else {
            resolve_top(&s)
        };
    }
    s
}

/// Taii Wakeen: "Whenever a source you control deals noncombat damage to a
/// creature equal to that creature's toughness, draw a card." Shock on a
/// 2/2 draws; Lightning Bolt on a 2/2 doesn't.
#[test]
fn taii_wakeen_draws_for_damage_equal_to_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[TAII_WAKEEN_PERFECT_SHOT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, LIGHTNING_BOLT])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let hand = s.player(P0).hand.len();
    let shock = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let shock = advance_until(&shock, |s| s.stack.is_empty());
    assert_eq!(shock.player(P0).hand.len(), hand, "cast one, drew one");
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let bolt = advance_until(&bolt, |s| s.stack.is_empty());
    assert_eq!(bolt.player(P0).hand.len(), hand - 1, "3 isn't 2");
}

/// Taii Wakeen: "{X}, {T}: If a source you control would deal noncombat
/// damage to a permanent or player this turn, it deals that much damage
/// plus X instead." With X = 1, Shock deals 3 to a player, and 3 to a 3/3,
/// which is its toughness: the first ability draws.
#[test]
fn taii_wakeen_adds_x_to_noncombat_damage_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[TAII_WAKEEN_PERFECT_SHOT])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SHOCK, SHOCK])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 5)
        .build();
    let taii = s
        .find_on_battlefield(P0, &TAII_WAKEEN_PERFECT_SHOT)
        .unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = activate_x(&s, P0, taii, 1, vec![], Payment::from_pool(), 1).unwrap();
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17, "2 plus 1");
    let hand = s.player(P0).hand.len();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.player(P0).hand.len(), hand, "3 damage to a 3/3: drew");
}

/// Ertha Jo: "When Ertha Jo enters, create a 1/1 red Mercenary creature
/// token with '{T}: Target creature you control gets +1/+0 until end of
/// turn. Activate only as a sorcery.'"
#[test]
fn ertha_jo_makes_a_mercenary() {
    let s = Scenario::new()
        .hand(P0, &[ERTHA_JO_FRONTIER_MENTOR])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &ERTHA_JO_FRONTIER_MENTOR,
        vec![],
        Payment::from_pool(),
    );
    let s = advance_until(&s, |s| s.stack.is_empty());
    let mercenary = s.find_on_battlefield_named(P0, "Mercenary Token").unwrap();
    assert_eq!(s.power(mercenary), Some(1));
}

/// Ertha Jo: "Whenever you activate an ability that targets a creature or
/// player, copy that ability. You may choose new targets for the copy."
/// Prodigal Pyromancer's ping at a player is copied; a mana ability isn't.
#[test]
fn ertha_jo_copies_an_ability_that_targets_a_player() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ERTHA_JO_FRONTIER_MENTOR,
                PRODIGAL_PYROMANCER,
                LLANOWAR_ELVES,
            ],
        )
        .build();
    let pyro = s.find_on_battlefield(P0, &PRODIGAL_PYROMANCER).unwrap();
    let pinged = activate(
        &s,
        P0,
        pyro,
        0,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(pinged.stack.len(), 2, "the ping and Ertha Jo's trigger");
    let pinged = settle_choosing(&pinged, vec![Target::Player(P1)]);
    assert_eq!(pinged.player(P1).life, 18, "the ping and its copy");
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let tapped = activate(&s, P0, elves, 0, vec![], Payment::from_pool()).unwrap();
    assert!(tapped.stack.is_empty(), "a mana ability targets nothing");
}

/// Ertha Jo copies the Mercenary's pump (it targets a creature).
#[test]
fn ertha_jo_copies_the_mercenarys_pump() {
    let s = Scenario::new()
        .battlefield(P0, &[ERTHA_JO_FRONTIER_MENTOR])
        .permanent(P0, cards::token(&cards::token_ids::MERCENARY).unwrap())
        .build();
    let ertha = s
        .find_on_battlefield(P0, &ERTHA_JO_FRONTIER_MENTOR)
        .unwrap();
    let mercenary = s.find_on_battlefield_named(P0, "Mercenary Token").unwrap();
    let s = activate(
        &s,
        P0,
        mercenary,
        0,
        vec![Target::Object(ertha)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = settle_choosing(&s, vec![Target::Object(ertha)]);
    assert_eq!(s.power(ertha), Some(4), "+1/+0 twice");
}

/// Eriette: "Whenever an Aura you control becomes attached to a nonland
/// permanent an opponent controls with mana value less than or equal to
/// that Aura's mana value, gain control of that permanent for as long as
/// that Aura is attached to it." Pacifism (2) on a 2-drop steals it until
/// Pacifism is destroyed; on a 3-drop nothing happens.
#[test]
fn eriette_steals_while_the_aura_is_attached() {
    let s = Scenario::new()
        .battlefield(P0, &[ERIETTE_THE_BEGUILER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[PACIFISM, DISENCHANT])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let stolen = cast(
        &s,
        P0,
        &PACIFISM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let stolen = advance_until(&stolen, |s| s.stack.is_empty());
    assert_eq!(stolen.object(bears).unwrap().controller, P0);
    let pacifism = stolen.find_on_battlefield(P0, &PACIFISM).unwrap();
    let freed = cast(
        &stolen,
        P0,
        &DISENCHANT,
        vec![Target::Object(pacifism)],
        Payment::from_pool(),
    );
    let freed = advance_until(&freed, |s| s.stack.is_empty());
    assert_eq!(freed.object(bears).unwrap().controller, P1, "the Aura left");

    let kept = cast(
        &s,
        P0,
        &PACIFISM,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let kept = advance_until(&kept, |s| s.stack.is_empty());
    assert_eq!(kept.object(giant).unwrap().controller, P1, "3 > 2");
}

/// "Return all creature cards from your graveyard to the battlefield."
fn mass_return() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("Mass Return"), "Mass Return", "{0}").spell(
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(CardType::Creature),
            ),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    )
}

/// Satoru: "Whenever Satoru and/or one or more other nontoken creatures
/// you control enter, if none of them were cast or no mana was spent to
/// cast them, draw a card." Creatures returned together draw one card; a
/// creature cast with mana draws nothing.
#[test]
fn satoru_draws_for_creatures_that_werent_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[SATORU_THE_INFILTRATOR])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .card_in_hand(P0, mass_return())
        .hand(P0, &[LLANOWAR_ELVES])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Green, 1)
        .build();
    let hand = s.player(P0).hand.len();
    let card = s.find_in_hand_named(P0, "Mass Return").unwrap();
    let returned = resolve_top(&act(&s, GameAction::cast(P0, card).build()));
    assert_eq!(returned.stack.len(), 1, "once for both");
    let returned = resolve_top(&returned);
    assert_eq!(returned.player(P0).hand.len(), hand, "cast one, drew one");

    let elves = cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool());
    let elves = resolve_top(&elves);
    assert!(elves.stack.is_empty(), "mana was spent to cast it");
}

/// Satoru entering itself without being cast triggers it.
#[test]
fn satoru_draws_when_it_enters_uncast() {
    let s = Scenario::new()
        .graveyard(P0, &[SATORU_THE_INFILTRATOR])
        .card_in_hand(P0, mass_return())
        .library(P0, &[ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Mass Return").unwrap();
    let s = resolve_top(&act(&s, GameAction::cast(P0, card).build()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Lilah, Undefeated Slickshot: "Whenever you cast a multicolored instant
/// or sorcery spell from your hand, exile that spell instead of putting it
/// into your graveyard as it resolves. If you do, it becomes plotted."
/// Boros Charm resolves, then is a plotted card; a mono-red bolt isn't.
#[test]
fn lilah_plots_a_multicolored_spell_as_it_resolves() {
    let s = Scenario::new()
        .battlefield(P0, &[LILAH_UNDEFEATED_SLICKSHOT])
        .hand(P0, &[BOROS_CHARM, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let charm = s.find_in_hand(P0, &BOROS_CHARM).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, charm)
            .mode(0)
            .targets(vec![Target::Player(P1)])
            .payment(Payment::from_pool())
            .build(),
    );
    // Lilah's trigger and prowess, then the charm.
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    assert_eq!(s.player(P1).life, 16);
    let exiled = *s.exile.last().unwrap();
    assert_eq!(s.object(exiled).unwrap().card.name, "Boros Charm");
    assert_eq!(s.object(exiled).unwrap().plotted_turn, Some(1));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 13);
    assert_eq!(s.player(P0).graveyard.len(), 1, "the bolt isn't exiled");
}

/// Kellan Joins Up: "When Kellan Joins Up enters, you may exile a nonland
/// card with mana value 3 or less from your hand. If you do, it becomes
/// plotted." and "Whenever a legendary creature you control enters, put a
/// +1/+1 counter on each creature you control."
#[test]
fn kellan_joins_up_plots_a_card_from_hand_and_rewards_legends() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[KELLAN_JOINS_UP, LIGHTNING_BOLT, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let s = cast(&s, P0, &KELLAN_JOINS_UP, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    // Serra Angel (mana value 5) can't be chosen.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bolt]);
    let exiled = *s.exile.last().unwrap();
    assert_eq!(s.object(exiled).unwrap().card.name, "Lightning Bolt");
    assert_eq!(s.object(exiled).unwrap().plotted_turn, Some(1));
    // A legendary creature enters: a counter on each creature.
    let s = Scenario::new()
        .battlefield(P0, &[KELLAN_JOINS_UP, GRIZZLY_BEARS])
        .hand(P0, &[DOC_AURLOCK_GRIZZLED_GENIUS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &DOC_AURLOCK_GRIZZLED_GENIUS,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let doc = s
        .find_on_battlefield(P0, &DOC_AURLOCK_GRIZZLED_GENIUS)
        .unwrap();
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(doc), Some(3));
}

/// Kellan Joins Up with nothing chosen: nothing is exiled or plotted.
#[test]
fn kellan_joins_up_may_exile_nothing() {
    let s = Scenario::new()
        .hand(P0, &[KELLAN_JOINS_UP, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast(&s, P0, &KELLAN_JOINS_UP, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let s = choose(&s, P0, vec![]);
    assert!(s.exile.is_empty());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Doc Aurlock, Grizzled Genius: "Plotting cards from your hand costs {2}
/// less." and "Spells you cast from your graveyard or from exile cost {2}
/// less to cast." Plot {1}{R} costs {R}.
#[test]
fn doc_aurlock_makes_plotting_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[DOC_AURLOCK_GRIZZLED_GENIUS])
        .hand(P0, &[SLICKSHOT_SHOW_OFF])
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand(P0, &SLICKSHOT_SHOW_OFF).unwrap();
    let s = act(
        &s,
        GameAction::plot(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert_eq!(
        s.object(*s.exile.last().unwrap()).unwrap().plotted_turn,
        Some(1)
    );
}

fn riku_modes(s: &GameState) -> Vec<usize> {
    match &s.pending {
        Some(Decision::TriggerMode { available, .. }) => available.clone(),
        other => panic!("expected Riku's mode choice, got {other:?}"),
    }
}

/// Riku of Many Paths: "Whenever you cast a modal spell, choose up to X,
/// where X is the number of times you chose a mode for that spell". A
/// spree spell cast with two modes: two of Riku's modes (a +1/+1 counter
/// and trample, and a Bird).
#[test]
fn riku_chooses_as_many_modes_as_the_spell_did() {
    let s = Scenario::new()
        .battlefield(P0, &[RIKU_OF_MANY_PATHS])
        .hand(P0, &[GREAT_TRAIN_HEIST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let heist = s.find_in_hand(P0, &GREAT_TRAIN_HEIST).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, heist)
            .modes(vec![1, 2])
            .targets(vec![Target::Player(P1)])
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(riku_modes(&s), vec![0, 1, 2]);
    let s = option(&s, P0, 1);
    assert_eq!(riku_modes(&s), vec![0, 2]);
    let s = option(&s, P0, 2);
    assert!(s.pending.is_none(), "two modes, no third");
    let s = resolve_top(&s);
    let riku = s.find_on_battlefield(P0, &RIKU_OF_MANY_PATHS).unwrap();
    assert_eq!(s.power(riku), Some(4));
    assert!(s.has_keyword(riku, Keyword::Trample));
    assert!(s.find_on_battlefield_named(P0, "Bird Token").is_some());
}

/// Riku: a "choose one" spell gives one mode; a spell that isn't modal
/// doesn't trigger it.
#[test]
fn riku_chooses_one_mode_for_a_choose_one_spell_and_ignores_others() {
    let s = Scenario::new()
        .battlefield(P0, &[RIKU_OF_MANY_PATHS])
        .hand(P0, &[BOROS_CHARM, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let charm = s.find_in_hand(P0, &BOROS_CHARM).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, charm)
            .mode(0)
            .targets(vec![Target::Player(P1)])
            .payment(Payment::from_pool())
            .build(),
    );
    let s = option(&s, P0, 2);
    assert!(s.pending.is_none());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Bird Token").is_some());
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1);
}

/// Obeka, Splitter of Seconds: "Whenever Obeka deals combat damage to a
/// player, you get that many additional upkeep steps after this phase."
/// Two damage: after the combat phase, two upkeep steps (no untap or draw),
/// then the postcombat main phase.
#[test]
fn obeka_gives_an_upkeep_step_per_damage_after_combat() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::PrecombatMain)
        .battlefield(P0, &[OBEKA_SPLITTER_OF_SECONDS, PHYREXIAN_ARENA])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[PLAINS; 5])
        .build();
    let obeka = s
        .find_on_battlefield(P0, &OBEKA_SPLITTER_OF_SECONDS)
        .unwrap();
    let s = hit_unblocked(&s, obeka);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.stack.len(), 1, "Obeka's trigger");
    let s = resolve_top(&s);
    let seen = std::cell::RefCell::new(vec![]);
    let s = advance_until(&s, |s| {
        let mut seen = seen.borrow_mut();
        if s.priority.is_some() {
            seen.push(s.turn.step);
        }
        s.turn.step == Step::PostcombatMain
    });
    let mut seen = seen.into_inner();
    seen.dedup();
    assert_eq!(
        seen,
        vec![
            Step::CombatDamage,
            Step::EndOfCombat,
            Step::Upkeep,
            Step::PostcombatMain
        ]
    );
    // Phyrexian Arena's upkeep trigger, once in each added upkeep step;
    // nothing drawn by a draw step.
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.turn.number, 3);
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    let c = s.characteristics(id).unwrap();
    (c.power, c.toughness)
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Answers a pending choice of targets for a trigger, if there is one.
fn trigger_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    match &s.pending {
        Some(Decision::TriggerTargets { player, .. }) => choose_targets(s, *player, targets),
        _ => s.clone(),
    }
}

fn card_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    }
}

fn choose_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected an object choice, got {other:?}"),
    }
}

fn tap_payment(creatures: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(creatures.to_vec())],
        ..Payment::from_pool()
    }
}

fn sacrifice_payment(creatures: &[ObjectId]) -> Payment {
    Payment {
        additional: creatures
            .iter()
            .map(|c| AdditionalCost::Sacrifice(*c))
            .collect(),
        ..Payment::from_pool()
    }
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.battlefield
        .iter()
        .filter(|id| {
            s.object(**id)
                .is_some_and(|o| o.controller == p && o.card.name == name)
        })
        .count()
}

/// Saddles `mount` by tapping `saddlers`, resolves it, advances to the
/// declaration of attackers and attacks with the Mount alone.
fn attack_saddled(s: &GameState, mount: ObjectId, saddlers: &[ObjectId]) -> GameState {
    let i = ability_index(s, mount, "Saddle");
    let s = resolve_top(&activate(s, P0, mount, i, vec![], tap_payment(saddlers)).unwrap());
    assert!(s.object(mount).unwrap().saddled);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, &[mount], P1)
}

/// Saddles `mount` by tapping `saddlers` and resolves the ability.
fn saddle(s: &GameState, mount: ObjectId, saddlers: &[ObjectId]) -> GameState {
    let i = ability_index(s, mount, "Saddle");
    resolve_top(&activate(s, P0, mount, i, vec![], tap_payment(saddlers)).unwrap())
}

fn sacrifice_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Sacrifice { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a sacrifice choice, got {other:?}"),
    }
}

fn to_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// Akul the Unrepentant: "Flying, trample. Sacrifice three other creatures:
/// You may put a creature card from your hand onto the battlefield. Activate
/// only as a sorcery and only once each turn."
#[test]
fn akul_sacrifices_three_creatures_to_put_one_from_hand_onto_the_battlefield() {
    let position = || {
        Scenario::new()
            .battlefield(
                P0,
                &[
                    AKUL_THE_UNREPENTANT,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    BEAR_CUB,
                    BEAR_CUB,
                    BEAR_CUB,
                ],
            )
            .hand(P0, &[SERRA_ANGEL, LIGHTNING_BOLT])
            .build()
    };
    let s = position();
    let akul = bf(&s, P0, &AKUL_THE_UNREPENTANT);
    assert!(s.has_keyword(akul, Keyword::Flying));
    assert!(s.has_keyword(akul, Keyword::Trample));
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let cubs = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let i = ability_index(&s, akul, "Sacrifice three other creatures");
    // Three other creatures are required, not two or Akul himself.
    assert!(activate(&s, P0, akul, i, vec![], sacrifice_payment(&bears[..2])).is_err());
    assert!(
        activate(
            &s,
            P0,
            akul,
            i,
            vec![],
            sacrifice_payment(&[akul, bears[0], bears[1]])
        )
        .is_err()
    );
    let s2 = activate(&s, P0, akul, i, vec![], sacrifice_payment(&bears)).unwrap();
    assert_eq!(s2.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(), 0);
    let s2 = resolve_top(&s2);
    // Only creature cards from the hand.
    let angel = s2.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(card_candidates(&s2), vec![angel]);
    let s3 = choose(&s2, P0, vec![angel]);
    assert!(s3.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    // "You may": decline.
    let declined = choose(&s2, P0, vec![]);
    assert!(declined.find_in_hand(P0, &SERRA_ANGEL).is_some());
    // Only once each turn.
    assert!(activate(&s3, P0, akul, i, vec![], sacrifice_payment(&cubs)).is_err());
    // Only as a sorcery.
    let combat = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(
            P0,
            &[
                AKUL_THE_UNREPENTANT,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let akul = bf(&combat, P0, &AKUL_THE_UNREPENTANT);
    let bears = combat.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    assert!(activate(&combat, P0, akul, i, vec![], sacrifice_payment(&bears)).is_err());
}

/// Annie Flash, the Veteran: "Flash. When Annie Flash enters, if you cast
/// it, return target permanent card with mana value 3 or less from your
/// graveyard to the battlefield tapped. Whenever Annie Flash becomes tapped,
/// exile the top two cards of your library. You may play those cards this
/// turn."
#[test]
fn annie_flash_returns_a_cheap_permanent_when_cast() {
    let s = Scenario::new()
        .step(Step::End)
        .hand(P0, &[ANNIE_FLASH_THE_VETERAN])
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, LIGHTNING_BOLT])
        .graveyard(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let cub = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANNIE_FLASH_THE_VETERAN,
        vec![],
        Payment::from_pool(),
    ));
    // Flash: cast in the end step. Mana value 3 or less, a permanent card,
    // in my graveyard.
    for illegal in [angel, bolt, cub] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(illegal)],
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    let returned = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.object(returned).unwrap().tapped);
}

#[test]
fn annie_flash_exiles_two_cards_when_it_becomes_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[ANNIE_FLASH_THE_VETERAN])
        .library(P0, &[FOREST, GRIZZLY_BEARS, ISLAND])
        .build();
    let annie = bf(&s, P0, &ANNIE_FLASH_THE_VETERAN);
    let s = attack(&to_attackers(&s), P0, &[annie], P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 1);
    let exiled = |card: &OracleId| {
        s.exile.iter().any(|id| {
            s.object(*id)
                .is_some_and(|o| o.owner == P0 && o.card.oracle_id.as_ref() == Some(card))
        })
    };
    assert!(exiled(&FOREST) && exiled(&GRIZZLY_BEARS));
    // This turn, the land can be played from exile.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    let forest = *s
        .exile
        .iter()
        .find(|id| s.object(**id).is_some_and(|o| o.card.name == "Forest"))
        .unwrap();
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Annie Joins Up: "When Annie Joins Up enters, it deals 5 damage to target
/// creature or planeswalker an opponent controls. If a triggered ability of
/// a legendary creature you control triggers, that ability triggers an
/// additional time."
#[test]
fn annie_joins_up_shoots_an_opponents_creature() {
    let s = Scenario::new()
        .hand(P0, &[ANNIE_JOINS_UP])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(&s, P0, &ANNIE_JOINS_UP, vec![], Payment::from_pool()));
    for illegal in [obj(mine), Target::Player(P1)] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![illegal],
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

#[test]
fn annie_joins_up_doubles_triggers_of_legendary_creatures() {
    // Wylie Duke (legendary): "Whenever Wylie Duke becomes tapped, you gain
    // 1 life and draw a card", tapped to pay for a saddle.
    let legendary = |with_annie: bool| {
        let mut scenario = Scenario::new()
            .battlefield(P0, &[WYLIE_DUKE_ATIIN_HERO, DROVER_GRIZZLY])
            .library(P0, &[FOREST; 5]);
        if with_annie {
            scenario = scenario.battlefield(P0, &[ANNIE_JOINS_UP]);
        }
        let s = scenario.build();
        let drover = bf(&s, P0, &DROVER_GRIZZLY);
        let wylie = bf(&s, P0, &WYLIE_DUKE_ATIIN_HERO);
        let i = ability_index(&s, drover, "Saddle");
        let s = settle(&activate(&s, P0, drover, i, vec![], tap_payment(&[wylie])).unwrap());
        (s.player(P0).life, s.player(P0).hand.len())
    };
    assert_eq!(legendary(false), (21, 1));
    assert_eq!(legendary(true), (22, 2), "triggers an additional time");
    // A creature that isn't legendary triggers once.
    let plain = |with_annie: bool| {
        let mut scenario =
            Scenario::new()
                .hand(P0, &[SPINEWOODS_PALADIN])
                .mana(P0, ManaType::Green, 5);
        if with_annie {
            scenario = scenario.battlefield(P0, &[ANNIE_JOINS_UP]);
        }
        let s = scenario.build();
        let s = settle(&resolve_top(&cast(
            &s,
            P0,
            &SPINEWOODS_PALADIN,
            vec![],
            Payment::from_pool(),
        )));
        s.player(P0).life
    };
    assert_eq!(plain(false), 23);
    assert_eq!(plain(true), 23, "not a legendary creature's ability");
}

/// Assimilation Aegis: "When this Equipment enters, exile up to one target
/// creature until this Equipment leaves the battlefield. Whenever this
/// Equipment becomes attached to a creature, for as long as this Equipment
/// remains attached to it, that creature becomes a copy of a creature card
/// exiled with this Equipment. Equip {2}"
#[test]
fn assimilation_aegis_exiles_and_copies_the_exiled_creature() {
    let s = Scenario::new()
        .hand(P0, &[ASSIMILATION_AEGIS])
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES, VORACIOUS_VARMINT])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let varmint = bf(&s, P0, &VORACIOUS_VARMINT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ASSIMILATION_AEGIS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(), "exiled");
    let aegis = bf(&s, P0, &ASSIMILATION_AEGIS);
    // Equip {2}: the creature becomes a copy of the exiled Serra Angel.
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Green, 5);
    let i = ability_index(&s, aegis, "Equip");
    let s = settle(&resolve_top(
        &activate(&s, P0, aegis, i, vec![obj(bears)], Payment::from_pool()).unwrap(),
    ));
    let c = s.characteristics(bears).unwrap();
    assert_eq!(c.name, "Serra Angel");
    assert_eq!((c.power, c.toughness), (Some(4), Some(4)));
    assert!(c.has_printed_keyword(Keyword::Flying));
    // Moving the Equipment to another creature ends the copy.
    let s = settle(&resolve_top(
        &activate(&s, P0, aegis, i, vec![obj(elves)], Payment::from_pool()).unwrap(),
    ));
    assert_eq!(s.characteristics(bears).unwrap().name, "Grizzly Bears");
    assert_eq!(s.characteristics(elves).unwrap().name, "Serra Angel");
    // When the Equipment leaves, the exiled creature returns.
    let j = ability_index(&s, varmint, "Destroy target artifact");
    let s = settle(&resolve_top(
        &activate(&s, P0, varmint, j, vec![obj(aegis)], Payment::from_pool()).unwrap(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.characteristics(elves).unwrap().name, "Llanowar Elves");
}

/// Assimilation Aegis with two creature cards exiled with it (its enters
/// trigger copied by Lithoform Engine): "you choose one of the exiled
/// creature cards each time its second triggered ability resolves"
/// (ruling).
#[test]
fn assimilation_aegis_chooses_among_several_exiled_creatures() {
    let s = Scenario::new()
        .hand(P0, &[ASSIMILATION_AEGIS])
        .battlefield(P0, &[GRIZZLY_BEARS, LITHOFORM_ENGINE])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let engine = bf(&s, P0, &LITHOFORM_ENGINE);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ASSIMILATION_AEGIS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![obj(angel)]);
    let trigger = s.stack.last().unwrap().ability_id.unwrap();
    let s = activate(
        &s,
        P0,
        engine,
        0,
        vec![Target::Object(trigger)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![obj(giant)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let aegis = bf(&s, P0, &ASSIMILATION_AEGIS);
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Green, 2);
    let i = ability_index(&s, aegis, "Equip");
    let s =
        resolve_top(&activate(&s, P0, aegis, i, vec![obj(bears)], Payment::from_pool()).unwrap());
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a choice of exiled card, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2);
    let giant_card = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Hill Giant")
        .unwrap();
    let s = settle(&choose(&s, P0, vec![giant_card]));
    assert_eq!(s.characteristics(bears).unwrap().name, "Hill Giant");
}

#[test]
fn assimilation_aegis_exile_is_up_to_one_target() {
    let s = Scenario::new()
        .hand(P0, &[ASSIMILATION_AEGIS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ASSIMILATION_AEGIS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &ASSIMILATION_AEGIS).is_some());
    // Equipped with nothing exiled: it stays as it is (ruling).
    let aegis = bf(&s, P0, &ASSIMILATION_AEGIS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Green, 2);
    let i = ability_index(&s, aegis, "Equip");
    let s = settle(&resolve_top(
        &activate(&s, P0, aegis, i, vec![obj(bears)], Payment::from_pool()).unwrap(),
    ));
    assert!(s.pending.is_none());
    assert_eq!(s.characteristics(bears).unwrap().name, "Grizzly Bears");
}

/// Badlands Revival: "Return up to one target creature card from your
/// graveyard to the battlefield. Return up to one target permanent card from
/// your graveyard to your hand."
#[test]
fn badlands_revival_returns_a_creature_and_a_permanent() {
    let position = || {
        Scenario::new()
            .hand(P0, &[BADLANDS_REVIVAL])
            .graveyard(P0, &[SERRA_ANGEL, FOREST, LIGHTNING_BOLT])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Green, 4)
            .build()
    };
    let s = position();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let both = resolve_top(&cast(
        &s,
        P0,
        &BADLANDS_REVIVAL,
        vec![obj(angel), obj(forest)],
        Payment::from_pool(),
    ));
    assert!(both.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(both.find_in_hand(P0, &FOREST).is_some());
    // A noncreature, nonpermanent card is no target for either.
    assert!(
        try_cast(
            &s,
            P0,
            &BADLANDS_REVIVAL,
            vec![obj(bolt), Target::Unchosen],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &BADLANDS_REVIVAL,
            vec![Target::Unchosen, obj(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
    // Each target is "up to one".
    let none = resolve_top(&cast(
        &s,
        P0,
        &BADLANDS_REVIVAL,
        vec![Target::Unchosen, Target::Unchosen],
        Payment::from_pool(),
    ));
    assert!(none.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    // The same card as both targets: the first instruction puts it onto the
    // battlefield, a new object (400.7) the second instruction doesn't
    // follow, so it stays there.
    let same = resolve_top(&cast(
        &s,
        P0,
        &BADLANDS_REVIVAL,
        vec![obj(angel), obj(angel)],
        Payment::from_pool(),
    ));
    assert!(same.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(same.find_in_hand(P0, &SERRA_ANGEL).is_none());
}

/// Baron Bertram Graywater: "Whenever one or more tokens you control enter,
/// create a 1/1 black Vampire Rogue creature token with lifelink. This
/// ability triggers only once each turn. {1}{B}, Sacrifice another creature
/// or artifact: Draw a card."
#[test]
fn baron_bertram_makes_one_vampire_per_turn_for_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[BARON_BERTRAM_GRAYWATER])
        .hand(P0, &[FORM_A_POSSE, FORM_A_POSSE])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    // Two tokens entering together: one Vampire Rogue.
    let s = settle(&resolve_top(&cast_x(
        &s,
        P0,
        &FORM_A_POSSE,
        vec![],
        2,
        Payment::from_pool(),
    )));
    assert_eq!(count_named(&s, P0, "Mercenary Token"), 2);
    assert_eq!(count_named(&s, P0, "Vampire Rogue Token"), 1);
    let vampire = s
        .find_on_battlefield_named(P0, "Vampire Rogue Token")
        .unwrap();
    assert!(s.has_keyword(vampire, Keyword::Lifelink));
    assert_eq!(pt(&s, vampire), (Some(1), Some(1)));
    // Only once each turn, even though the Vampire token entered too.
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Red, 3);
    s.player_mut(P0).mana_pool.add(ManaType::White, 3);
    let s = settle(&resolve_top(&cast_x(
        &s,
        P0,
        &FORM_A_POSSE,
        vec![],
        1,
        Payment::from_pool(),
    )));
    assert_eq!(count_named(&s, P0, "Mercenary Token"), 3);
    assert_eq!(count_named(&s, P0, "Vampire Rogue Token"), 1);
}

#[test]
fn baron_bertram_ignores_the_opponents_tokens_and_sacrifices_for_cards() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BARON_BERTRAM_GRAYWATER, GRIZZLY_BEARS])
        .hand(P1, &[FORM_A_POSSE])
        .mana(P1, ManaType::Red, 2)
        .mana(P1, ManaType::White, 2)
        .build();
    let s = settle(&resolve_top(&cast_x(
        &s,
        P1,
        &FORM_A_POSSE,
        vec![],
        1,
        Payment::from_pool(),
    )));
    assert_eq!(count_named(&s, P0, "Vampire Rogue Token"), 0);
    // Sacrifice another creature: draw a card.
    let s = Scenario::new()
        .battlefield(P0, &[BARON_BERTRAM_GRAYWATER, GRIZZLY_BEARS, GOLD_PAN])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let baron = bf(&s, P0, &BARON_BERTRAM_GRAYWATER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let pan = bf(&s, P0, &GOLD_PAN);
    let i = ability_index(&s, baron, "Sacrifice another creature or artifact");
    // Not itself.
    assert!(activate(&s, P0, baron, i, vec![], sacrifice_payment(&[baron])).is_err());
    let a = resolve_top(&activate(&s, P0, baron, i, vec![], sacrifice_payment(&[bears])).unwrap());
    assert!(a.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(a.player(P0).hand.len(), 1);
    let b = resolve_top(&activate(&s, P0, baron, i, vec![], sacrifice_payment(&[pan])).unwrap());
    assert!(b.find_on_battlefield(P0, &GOLD_PAN).is_none());
    assert_eq!(b.player(P0).hand.len(), 1);
}

/// Bonny Pall, Clearcutter: "Reach. When Bonny Pall enters, create Beau, a
/// legendary blue Ox creature token with 'Beau's power and toughness are
/// each equal to the number of lands you control.' Whenever you attack, draw
/// a card, then you may put a land card from your hand or graveyard onto the
/// battlefield."
#[test]
fn bonny_pall_creates_beau() {
    let s = Scenario::new()
        .hand(P0, &[BONNY_PALL_CLEARCUTTER])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &BONNY_PALL_CLEARCUTTER,
        vec![],
        Payment::from_pool(),
    )));
    let beau = s.find_on_battlefield_named(P0, "Beau").unwrap();
    assert_eq!(pt(&s, beau), (Some(3), Some(3)), "one per land");
    assert!(s.characteristics(beau).unwrap().has_subtype("Ox"));
    assert!(s.has_keyword(bf(&s, P0, &BONNY_PALL_CLEARCUTTER), Keyword::Reach));
}

#[test]
fn bonny_pall_draws_and_puts_a_land_when_i_attack() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[BONNY_PALL_CLEARCUTTER])
            .hand(P0, &[ISLAND])
            .graveyard(P0, &[MOUNTAIN])
            .library(P0, &[FOREST, GRIZZLY_BEARS])
            .build()
    };
    let s = position();
    let bonny = bf(&s, P0, &BONNY_PALL_CLEARCUTTER);
    let s = resolve_top(&attack(&to_attackers(&s), P0, &[bonny], P1));
    assert_eq!(s.player(P0).library.len(), 1, "drew a card");
    let lands = card_candidates(&s);
    assert_eq!(
        lands.len(),
        3,
        "the drawn Forest, the Island and the Mountain"
    );
    let mountain = s.find_in_graveyard(P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
    // "You may": none.
    let s = position();
    let s = resolve_top(&attack(&to_attackers(&s), P0, &[bonny_of(&s)], P1));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
}

fn bonny_of(s: &GameState) -> ObjectId {
    bf(s, P0, &BONNY_PALL_CLEARCUTTER)
}

/// Bruse Tarl, Roving Rancher: "Oxen you control have double strike.
/// Whenever Bruse Tarl enters or attacks, exile the top card of your
/// library. If it's a land card, create a 2/2 white Ox creature token.
/// Otherwise, you may cast it until the end of your next turn."
#[test]
fn bruse_tarl_makes_an_ox_for_a_land_and_casts_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[BRUSE_TARL_ROVING_RANCHER])
        .library(P0, &[FOREST, GRIZZLY_BEARS])
        .build();
    let bruse = bf(&s, P0, &BRUSE_TARL_ROVING_RANCHER);
    let s = settle(&attack(&to_attackers(&s), P0, &[bruse], P1));
    let ox = s.find_on_battlefield_named(P0, "Ox Token").unwrap();
    assert_eq!(pt(&s, ox), (Some(2), Some(2)));
    assert!(
        s.characteristics(ox)
            .unwrap()
            .has_printed_keyword(Keyword::DoubleStrike)
    );
    assert!(
        !s.has_keyword(bruse, Keyword::DoubleStrike),
        "he isn't an Ox"
    );
    // A nonland card: it may be cast until the end of my next turn.
    let s = Scenario::new()
        .battlefield(P0, &[BRUSE_TARL_ROVING_RANCHER])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bruse = bf(&s, P0, &BRUSE_TARL_ROVING_RANCHER);
    let s = settle(&attack(&to_attackers(&s), P0, &[bruse], P1));
    assert!(s.find_on_battlefield_named(P0, "Ox Token").is_none());
    let bears = *s
        .exile
        .iter()
        .find(|id| {
            s.object(**id)
                .is_some_and(|o| o.card.name == "Grizzly Bears")
        })
        .unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Green, 2);
    let s = cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn bruse_tarl_triggers_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[BRUSE_TARL_ROVING_RANCHER])
        .library(P0, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &BRUSE_TARL_ROVING_RANCHER,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield_named(P0, "Ox Token").is_some());
}

/// Breeches, the Blastmaker: "Menace. Whenever you cast your second spell
/// each turn, you may sacrifice an artifact. If you do, flip a coin. When
/// you win the flip, copy that spell. You may choose new targets for the
/// copy. When you lose the flip, Breeches deals damage equal to that spell's
/// mana value to any target."
#[test]
fn breeches_flips_a_coin_after_sacrificing_an_artifact() {
    let mut won = false;
    let mut lost = false;
    for seed in 0..40 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[BREECHES_THE_BLASTMAKER, GOLD_PAN])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 2)
            .build();
        let pan = bf(&s, P0, &GOLD_PAN);
        let angel = bf(&s, P1, &SERRA_ANGEL);
        let s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![obj(angel)],
            Payment::from_pool(),
        );
        assert_eq!(s.stack.len(), 1, "the first spell doesn't trigger it");
        let s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![obj(angel)],
            Payment::from_pool(),
        );
        assert_eq!(s.stack.len(), 3, "the second does");
        let s = resolve_top(&s);
        let s = choose(&s, P0, vec![pan]);
        assert!(s.find_on_battlefield(P0, &GOLD_PAN).is_none(), "sacrificed");
        // Win: a reflexive trigger copies the spell; lose: damage to any
        // target equal to the spell's mana value (1).
        if s.pending.is_some() {
            // Lost the flip: damage equal to the spell's mana value (1) to
            // any target, chosen as the reflexive ability goes on the stack.
            let s = trigger_targets(&s, vec![Target::Player(P1)]);
            let after = resolve_top(&s);
            assert_eq!(after.player(P1).life, 19);
            lost = true;
        } else {
            // Won the flip: the reflexive ability copies the second spell.
            assert_eq!(s.stack.len(), 3);
            let after = resolve_top(&s);
            assert!(after.stack.len() == 3 || after.pending.is_some(), "a copy");
            won = true;
        }
    }
    assert!(won && lost, "both sides of the coin");
}

#[test]
fn breeches_may_decline_to_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[BREECHES_THE_BLASTMAKER, GOLD_PAN])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(angel)],
        Payment::from_pool(),
    );
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(angel)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &GOLD_PAN).is_some());
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 2);
}

/// Cactusfolk Sureshot: "Reach. Ward {2}. At the beginning of combat on your
/// turn, other creatures you control with power 4 or greater gain trample
/// and haste until end of turn."
#[test]
fn cactusfolk_sureshot_gives_big_creatures_trample_and_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[CACTUSFOLK_SURESHOT, SERRA_ANGEL, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let sureshot = bf(&s, P0, &CACTUSFOLK_SURESHOT);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &SERRA_ANGEL);
    assert!(s.has_keyword(sureshot, Keyword::Reach));
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = settle(&s);
    let has = |id, k| s.characteristics(id).unwrap().has_printed_keyword(k);
    assert!(has(angel, Keyword::Trample) && has(angel, Keyword::Haste));
    assert!(!has(bears, Keyword::Trample), "power 2");
    assert!(!has(sureshot, Keyword::Haste), "other creatures only");
    assert!(!has(theirs, Keyword::Trample), "mine only");
}

#[test]
fn cactusfolk_sureshot_has_ward_2() {
    let run = |pays: bool| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[CACTUSFOLK_SURESHOT])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 3)
            .build();
        let sureshot = bf(&s, P0, &CACTUSFOLK_SURESHOT);
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![obj(sureshot)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = pay(
            &s,
            P1,
            if pays {
                Some(Payment::from_pool())
            } else {
                None
            },
        );
        settle(&s).object(sureshot).unwrap().damage
    };
    assert_eq!(run(true), 3);
    assert_eq!(run(false), 0);
}

/// Congregation Gryff: "Flying, lifelink. Whenever this creature attacks
/// while saddled, it gets +X/+X until end of turn, where X is the number of
/// Mounts you control."
#[test]
fn congregation_gryff_grows_by_the_number_of_mounts() {
    let s = Scenario::new()
        .battlefield(P0, &[CONGREGATION_GRYFF, STUBBORN_BURROWFIEND, SERRA_ANGEL])
        .battlefield(P1, &[DROVER_GRIZZLY])
        .build();
    let gryff = bf(&s, P0, &CONGREGATION_GRYFF);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert!(s.has_keyword(gryff, Keyword::Flying));
    assert!(s.has_keyword(gryff, Keyword::Lifelink));
    let s = resolve_top(&attack_saddled(&s, gryff, &[angel]));
    assert_eq!(pt(&s, gryff), (Some(3), Some(6)), "two of my Mounts");
}

/// Form a Posse: "Create X 1/1 red Mercenary creature tokens with '{T}:
/// Target creature you control gets +1/+0 until end of turn. Activate only
/// as a sorcery.'"
#[test]
fn form_a_posse_creates_x_mercenaries() {
    let s = Scenario::new()
        .hand(P0, &[FORM_A_POSSE])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &FORM_A_POSSE,
        vec![],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Mercenary Token"), 3);
    let m = s.find_on_battlefield_named(P0, "Mercenary Token").unwrap();
    assert_eq!(pt(&s, m), (Some(1), Some(1)));
    assert!(s.object(m).unwrap().card.is_token);
}

/// Ghired, Mirror of the Wilds: "Haste. Nontoken creatures you control have
/// '{T}: Create a token that's a copy of target token you control that
/// entered this turn.'"
#[test]
fn ghired_copies_a_token_that_entered_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[GOLD_PAN])
        .battlefield(P0, &[GHIRED_MIRROR_OF_THE_WILDS, GRIZZLY_BEARS])
        .permanent(
            P0,
            mtg_engine::cards::tokens::token(&mtg_engine::cards::token_ids::MERCENARY).unwrap(),
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let ghired = bf(&s, P0, &GHIRED_MIRROR_OF_THE_WILDS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let old_token = s.find_on_battlefield_named(P0, "Mercenary Token").unwrap();
    assert!(s.has_keyword(ghired, Keyword::Haste));
    // Gold Pan makes a Treasure this turn.
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &GOLD_PAN,
        vec![],
        Payment::from_pool(),
    )));
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let i = ability_index(&s, bears, "Create a token that's a copy");
    // A token from an earlier turn isn't a legal target, nor is a card.
    assert!(activate(&s, P0, bears, i, vec![obj(old_token)], Payment::default()).is_err());
    assert!(activate(&s, P0, bears, i, vec![obj(ghired)], Payment::default()).is_err());
    let s = settle(&activate(&s, P0, bears, i, vec![obj(treasure)], Payment::default()).unwrap());
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(count_named(&s, P0, "Treasure Token"), 2);
    // Tokens don't get the ability.
    assert!(s.characteristics(treasure).unwrap().abilities.iter().all(
        |a| !matches!(a, Ability::Activated(a) if a.costs.contains(&Cost::Tap) && !a.mana_ability)
    ));
}

/// The Gitrog, Ravenous Ride: "Trample, haste. Whenever The Gitrog deals
/// combat damage to a player, you may sacrifice a creature that saddled it
/// this turn. If you do, draw X cards, then put up to X land cards from your
/// hand onto the battlefield tapped, where X is the sacrificed creature's
/// power. Saddle 1"
#[test]
fn the_gitrog_sacrifices_a_saddler_for_cards_and_lands() {
    let position = || {
        Scenario::new()
            .battlefield(
                P0,
                &[THE_GITROG_RAVENOUS_RIDE, GRIZZLY_BEARS, LLANOWAR_ELVES],
            )
            .library(P0, &[FOREST, ISLAND, GRIZZLY_BEARS])
            .build()
    };
    let s = position();
    let gitrog = bf(&s, P0, &THE_GITROG_RAVENOUS_RIDE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    assert!(s.has_keyword(gitrog, Keyword::Trample));
    assert!(s.has_keyword(gitrog, Keyword::Haste));
    let s = saddle(&s, gitrog, &[bears]);
    let s = settle(&hit_unblocked(&s, gitrog));
    // Only the creature that saddled it can be sacrificed.
    assert_eq!(sacrifice_candidates(&s), vec![bears]);
    let _ = elves;
    let s = choose(&s, P0, vec![bears]);
    // Drew two (its power), and may put up to two lands from the hand.
    assert_eq!(s.player(P0).hand.len(), 2);
    let lands = choose_candidates(&s);
    assert_eq!(lands.len(), 2);
    let s = choose(&s, P0, vec![lands[0]]);
    assert_eq!(
        s.battlefield
            .iter()
            .filter(|id| s.object(**id).is_some_and(|o| o.tapped
                && o.card.name != "The Gitrog, Ravenous Ride"
                && o.controller == P0
                && s.characteristics(**id)
                    .is_some_and(|c| c.types.contains(&CardType::Land))))
            .count(),
        1
    );
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn the_gitrog_may_decline_to_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_GITROG_RAVENOUS_RIDE, GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND, GRIZZLY_BEARS])
        .build();
    let gitrog = bf(&s, P0, &THE_GITROG_RAVENOUS_RIDE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&hit_unblocked(&saddle(&s, gitrog, &[bears]), gitrog));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Honest Rutstein: "When Honest Rutstein enters, return target creature card
/// from your graveyard to your hand. Creature spells you cast cost {1} less
/// to cast."
#[test]
fn honest_rutstein_returns_a_creature_and_discounts_creature_spells() {
    let s = Scenario::new()
        .hand(P0, &[HONEST_RUTSTEIN])
        .graveyard(P0, &[SERRA_ANGEL, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HONEST_RUTSTEIN,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bolt)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    // {1}{G} Bears for {G}; a noncreature spell isn't cheaper.
    let s2 = Scenario::new()
        .battlefield(P0, &[HONEST_RUTSTEIN])
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(try_cast(&s2, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok());
    let s3 = Scenario::new()
        .battlefield(P0, &[HONEST_RUTSTEIN])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    assert!(try_cast(&s3, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
}

/// Jem Lightfoote, Sky Explorer: "Flying, vigilance. At the beginning of your
/// end step, if you haven't cast a spell from your hand this turn, draw a
/// card."
#[test]
fn jem_draws_only_if_no_spell_was_cast_from_hand() {
    let run = |cast_spell: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[JEM_LIGHTFOOTE_SKY_EXPLORER])
            .hand(P0, &[LIGHTNING_BOLT])
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::Red, 1)
            .build();
        let s = if cast_spell {
            resolve_top(&cast(
                &s,
                P0,
                &LIGHTNING_BOLT,
                vec![Target::Player(P1)],
                Payment::from_pool(),
            ))
        } else {
            s
        };
        let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
        let s = settle(&s);
        s.player(P0).library.len()
    };
    assert_eq!(run(true), 2);
    assert_eq!(run(false), 1);
}

/// Jolene, Plundering Pugilist: "Whenever you attack with one or more
/// creatures with power 4 or greater, create a Treasure token. {1}{R},
/// Sacrifice a Treasure: Jolene deals 1 damage to any target."
#[test]
fn jolene_makes_a_treasure_when_a_big_creature_attacks() {
    let run = |attackers: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[JOLENE_PLUNDERING_PUGILIST, GRIZZLY_BEARS])
            .build();
        let ids: Vec<ObjectId> = attackers.iter().map(|c| bf(&s, P0, c)).collect();
        let s = settle(&attack(&to_attackers(&s), P0, &ids, P1));
        count_named(&s, P0, "Treasure Token")
    };
    assert_eq!(run(&[JOLENE_PLUNDERING_PUGILIST]), 1, "a 4/2");
    assert_eq!(run(&[GRIZZLY_BEARS]), 0, "a 2/2");
}

#[test]
fn jolene_sacrifices_a_treasure_to_ping() {
    let s = Scenario::new()
        .battlefield(P0, &[JOLENE_PLUNDERING_PUGILIST, GOLD_PAN])
        .hand(P0, &[GOLD_PAN])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let jolene = bf(&s, P0, &JOLENE_PLUNDERING_PUGILIST);
    // A Treasure from Gold Pan.
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &GOLD_PAN,
        vec![],
        Payment::from_pool(),
    )));
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let i = ability_index(&s, jolene, "Sacrifice a Treasure");
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Red, 2);
    // Not an artifact that isn't a Treasure.
    let pan = s.find_on_battlefield(P0, &GOLD_PAN).unwrap();
    assert!(
        activate(
            &s,
            P0,
            jolene,
            i,
            vec![Target::Player(P1)],
            sacrifice_payment(&[pan])
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            jolene,
            i,
            vec![Target::Player(P1)],
            sacrifice_payment(&[treasure]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(count_named(&s, P0, "Treasure Token"), 0);
}

/// Kambal, Profiteering Mayor: "Whenever one or more tokens your opponents
/// control enter, for each of them, create a tapped token that's a copy of
/// it. This ability triggers only once each turn. Whenever one or more
/// tokens you control enter, each opponent loses 1 life and you gain 1 life."
#[test]
fn kambal_copies_the_opponents_tokens_once_each_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KAMBAL_PROFITEERING_MAYOR])
        .hand(P1, &[FORM_A_POSSE, FORM_A_POSSE])
        .mana(P1, ManaType::Red, 4)
        .mana(P1, ManaType::White, 4)
        .build();
    let s = settle(&resolve_top(&cast_x(
        &s,
        P1,
        &FORM_A_POSSE,
        vec![],
        2,
        Payment::from_pool(),
    )));
    // One copy of each of the two tokens, created by Kambal's controller,
    // tapped; those tokens drain the opponent.
    assert_eq!(count_named(&s, P1, "Mercenary Token"), 2);
    assert_eq!(count_named(&s, P0, "Mercenary Token"), 2);
    let copy = s.find_on_battlefield_named(P0, "Mercenary Token").unwrap();
    assert!(s.object(copy).unwrap().tapped);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
    // Not a second time this turn.
    let s = settle(&resolve_top(&cast_x(
        &s,
        P1,
        &FORM_A_POSSE,
        vec![],
        1,
        Payment::from_pool(),
    )));
    assert_eq!(count_named(&s, P0, "Mercenary Token"), 2);
    assert_eq!(count_named(&s, P1, "Mercenary Token"), 3);
}

#[test]
fn kambal_drains_when_my_tokens_enter() {
    let s = Scenario::new()
        .battlefield(P0, &[KAMBAL_PROFITEERING_MAYOR])
        .hand(P0, &[FORM_A_POSSE])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = settle(&resolve_top(&cast_x(
        &s,
        P0,
        &FORM_A_POSSE,
        vec![],
        2,
        Payment::from_pool(),
    )));
    assert_eq!(
        count_named(&s, P0, "Mercenary Token"),
        2,
        "no copies of my own"
    );
    assert_eq!(s.player(P1).life, 19, "once for both tokens");
    assert_eq!(s.player(P0).life, 21);
}

/// Kellan, the Kid: "Flying, lifelink. Whenever you cast a spell from
/// anywhere other than your hand, you may cast a permanent spell with equal
/// or lesser mana value from your hand without paying its mana cost. If you
/// don't, you may put a land card from your hand onto the battlefield."
/// A position where Kellan sees a spell cast from exile: Pillage the Bog,
/// plotted on turn 1 and cast for free on turn 3 (mana value 2).
fn kellan_after_plot_cast() -> Game {
    let s = Scenario::new()
        .battlefield(P0, &[KELLAN_THE_KID])
        .hand(P0, &[PILLAGE_THE_BOG, GRIZZLY_BEARS, SERRA_ANGEL, FOREST])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let card = s.find_in_hand(P0, &PILLAGE_THE_BOG).unwrap();
    let s = act(
        &s,
        GameAction::plot(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let exiled = *s.exile.last().unwrap();
    let mut g = Game { s };
    g.advance_to(3, Step::PrecombatMain);
    g.act(
        GameAction::cast(P0, exiled)
            .payment(Payment {
                alternative: Some(AlternativeCost::WithoutPayingManaCost),
                ..Payment::default()
            })
            .build(),
    );
    g
}

#[test]
fn kellan_the_kid_casts_a_cheap_permanent_when_a_spell_is_cast_from_elsewhere() {
    let g = kellan_after_plot_cast();
    // The trigger is above Pillage the Bog on the stack.
    assert_eq!(g.s.stack.len(), 2);
    let s = resolve_top(&g.s);
    let bears = g.s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    // Mana value 2 or less, a permanent spell: not the Angel or the land, so
    // the Bears are the only card offered, at once.
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastIfAble { card, .. },
                ..
            }) if card == bears
        ),
        "{:?}",
        s.pending
    );
    // "You may cast": cast it.
    let s = act(
        &s,
        GameAction::cast(P0, bears)
            .payment(Payment {
                alternative: Some(AlternativeCost::WithoutPayingManaCost),
                ..Payment::default()
            })
            .build(),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_on_battlefield(P0, &FOREST).is_none(),
        "no land: it was cast"
    );
}

#[test]
fn kellan_the_kid_puts_a_land_if_no_spell_is_cast() {
    let g = kellan_after_plot_cast();
    let s = resolve_top(&g.s);
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { .. },
            ..
        })
    ) {
        option(&s, P0, 0)
    } else {
        s
    };
    let lands = card_candidates(&s);
    assert!(!lands.is_empty(), "the land cards in hand");
    let s = choose(&s, P0, vec![lands[0]]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Kraum, Violent Cacophony: "Flying. Whenever you cast your second spell
/// each turn, put a +1/+1 counter on Kraum and draw a card."
#[test]
fn kraum_triggers_on_the_second_spell_only() {
    let s = Scenario::new()
        .battlefield(P0, &[KRAUM_VIOLENT_CACOPHONY])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P0, &[FOREST; 5])
        .mana(P0, ManaType::Red, 3)
        .build();
    let kraum = bf(&s, P0, &KRAUM_VIOLENT_CACOPHONY);
    let mut s = s;
    let mut stack_sizes = vec![];
    for _ in 0..3 {
        s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        stack_sizes.push(s.stack.len());
    }
    // Spell 1: 1 on the stack; spell 2: the trigger joins; spell 3: just it.
    assert_eq!(stack_sizes, vec![1, 3, 4]);
    let s = settle(&s);
    assert_eq!(counters(&s, kraum), 1);
    assert_eq!(s.player(P0).library.len(), 4);
}

fn first_activated(s: &GameState, id: ObjectId) -> usize {
    s.characteristics(id)
        .unwrap()
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap()
}

/// Laughing Jasper Flint: "Creatures you control but don't own are
/// Mercenaries in addition to their other types. At the beginning of your
/// upkeep, exile the top X cards of target opponent's library, where X is the
/// number of outlaws you control. Until end of turn, you may cast spells from
/// among those cards, and mana of any type can be spent to cast those spells."
#[test]
fn laughing_jasper_flint_makes_stolen_creatures_mercenaries() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LAUGHING_JASPER_FLINT, LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P1, &[HARMLESS_OFFERING])
        .mana(P1, ManaType::Red, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let flint = bf(&s, P0, &LAUGHING_JASPER_FLINT);
    let is_merc = |s: &GameState, id| s.characteristics(id).unwrap().has_subtype("Mercenary");
    assert!(!is_merc(&s, elves));
    let s = give_away(&s, P1, bears);
    assert!(is_merc(&s, bears), "I control it but don't own it");
    assert!(!is_merc(&s, cub), "the opponent's own creature");
    assert!(!is_merc(&s, elves), "I own it");
    assert!(!is_merc(&s, flint));
}

#[test]
fn laughing_jasper_flint_exiles_cards_equal_to_my_outlaws_each_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[LAUGHING_JASPER_FLINT, MOUNTAIN, MOUNTAIN])
        .permanent(
            P0,
            mtg_engine::cards::tokens::token(&mtg_engine::cards::token_ids::MERCENARY).unwrap(),
        )
        .library(P0, &[FOREST; 5])
        .library(P1, &[GRIZZLY_BEARS, ISLAND, FOREST, FOREST, FOREST])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && s.pending.is_some()
            || (s.turn.active_player == P0 && !s.stack.is_empty())
    });
    let s = trigger_targets(&s, vec![Target::Player(P1)]);
    let s = settle(&s);
    // Two outlaws (Flint is a Rogue, plus the Mercenary): two cards.
    assert_eq!(s.player(P1).library.len(), 3);
    let bears = *s
        .exile
        .iter()
        .find(|id| {
            s.object(**id)
                .is_some_and(|o| o.card.name == "Grizzly Bears")
        })
        .unwrap();
    // Cast it with red mana from Mountains.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = cast_from(&s, P0, bears, vec![], Payment::tap(&mountains)).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Malcolm, the Eyes: "Flying, haste. Whenever you cast your second spell
/// each turn, investigate."
#[test]
fn malcolm_investigates_on_the_second_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[MALCOLM_THE_EYES])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let malcolm = bf(&s, P0, &MALCOLM_THE_EYES);
    assert!(s.has_keyword(malcolm, Keyword::Flying) && s.has_keyword(malcolm, Keyword::Haste));
    let mut s = s;
    for _ in 0..3 {
        s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
    }
    let s = settle(&s);
    assert_eq!(
        count_named(&s, P0, "Clue Token"),
        1,
        "only the second spell"
    );
}

/// Miriam, Herd Whisperer: "During your turn, Mounts and Vehicles you control
/// have hexproof. Whenever a Mount or Vehicle you control attacks, put a +1/+1
/// counter on it."
#[test]
fn miriam_gives_mounts_hexproof_on_my_turn_only() {
    let run = |my_turn: bool| {
        let s = Scenario::new()
            .active_player(if my_turn { P0 } else { P1 })
            .battlefield(
                P0,
                &[MIRIAM_HERD_WHISPERER, STUBBORN_BURROWFIEND, GRIZZLY_BEARS],
            )
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .build();
        let mount = bf(&s, P0, &STUBBORN_BURROWFIEND);
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let bolt_mount = try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![obj(mount)],
            Payment::from_pool(),
        );
        let bolt_bears = try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![obj(bears)],
            Payment::from_pool(),
        );
        (bolt_mount.is_ok(), bolt_bears.is_ok())
    };
    // On my turn only the opponent can't cast at all (the active player has
    // priority), so check the keyword.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[MIRIAM_HERD_WHISPERER, STUBBORN_BURROWFIEND, GRIZZLY_BEARS],
        )
        .build();
    let mount = bf(&s, P0, &STUBBORN_BURROWFIEND);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let hexproof = |s: &GameState, id| {
        s.characteristics(id)
            .unwrap()
            .has_printed_keyword(Keyword::Hexproof)
    };
    assert!(hexproof(&s, mount));
    assert!(!hexproof(&s, bears));
    assert_eq!(run(false), (true, true), "not during the opponent's turn");
}

#[test]
fn miriam_puts_a_counter_on_an_attacking_mount() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRIAM_HERD_WHISPERER, STUBBORN_BURROWFIEND])
        .build();
    let mount = bf(&s, P0, &STUBBORN_BURROWFIEND);
    let miriam = bf(&s, P0, &MIRIAM_HERD_WHISPERER);
    let s = settle(&attack(&to_attackers(&s), P0, &[mount, miriam], P1));
    assert_eq!(counters(&s, mount), 1);
    assert_eq!(counters(&s, miriam), 0, "not a Mount or Vehicle");
}

/// Pillage the Bog: "Look at the top X cards of your library, where X is
/// twice the number of lands you control. Put one of them into your hand and
/// the rest on the bottom of your library in a random order. Plot
/// {1}{B}{G}"
#[test]
fn pillage_the_bog_looks_at_twice_my_lands() {
    let s = Scenario::new()
        .hand(P0, &[PILLAGE_THE_BOG])
        .battlefield(P0, &[FOREST, SWAMP])
        .library(
            P0,
            &[
                ISLAND,
                MOUNTAIN,
                PLAINS,
                GRIZZLY_BEARS,
                LIGHTNING_BOLT,
                SERRA_ANGEL,
            ],
        )
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PILLAGE_THE_BOG,
        vec![],
        Payment::from_pool(),
    ));
    // Two lands: the top four cards.
    let candidates = card_candidates(&s);
    assert_eq!(candidates.len(), 4);
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    assert!(!candidates.contains(&angel));
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert_eq!(s.player(P0).library.len(), 5);
    // The three others went below the untouched two.
    let top = s.object(*s.player(P0).library.first().unwrap()).unwrap();
    assert_eq!(top.card.name, "Lightning Bolt");
}

/// Rakdos Joins Up: "When Rakdos Joins Up enters, return target creature card
/// from your graveyard to the battlefield with two additional +1/+1
/// counters on it. Whenever a legendary creature you control dies, Rakdos
/// Joins Up deals damage equal to that creature's power to target opponent."
#[test]
fn rakdos_joins_up_reanimates_with_counters() {
    let s = Scenario::new()
        .hand(P0, &[RAKDOS_JOINS_UP])
        .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAKDOS_JOINS_UP,
        vec![],
        Payment::from_pool(),
    ));
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    let returned = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(counters(&s, returned), 2);
    assert_eq!(pt(&s, returned), (Some(4), Some(4)));
}

#[test]
fn rakdos_joins_up_burns_for_a_dying_legendary_creature() {
    let run = |creature: &OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[RAKDOS_JOINS_UP, creature.clone()])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 3)
            .active_player(P1)
            .build();
        let target = bf(&s, P0, creature);
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![obj(target)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = trigger_targets(&s, vec![Target::Player(P1)]);
        let s = settle(&s);
        assert!(s.find_on_battlefield(P0, creature).is_none());
        s.player(P1).life
    };
    // Wylie Duke is a legendary 4/2: 4 damage to the opponent.
    assert_eq!(run(&WYLIE_DUKE_ATIIN_HERO), 16);
    assert_eq!(run(&GRIZZLY_BEARS), 20, "not legendary");
}

/// Rakdos, the Muscle: "Flying, trample. Whenever you sacrifice another
/// creature, exile cards equal to its mana value from the top of target
/// player's library. Until your next end step, you may play those cards, and
/// mana of any type can be spent to cast those spells. Sacrifice another
/// creature: Rakdos gains indestructible until end of turn. Tap it. Activate
/// only once each turn."
#[test]
fn rakdos_the_muscle_exiles_cards_for_a_sacrificed_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[RAKDOS_THE_MUSCLE, SERRA_ANGEL, GRIZZLY_BEARS])
        .library(P1, &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST])
        .build();
    let rakdos = bf(&s, P0, &RAKDOS_THE_MUSCLE);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(rakdos, Keyword::Flying) && s.has_keyword(rakdos, Keyword::Trample));
    let i = ability_index(&s, rakdos, "gains indestructible");
    // Not Rakdos himself.
    assert!(activate(&s, P0, rakdos, i, vec![], sacrifice_payment(&[rakdos])).is_err());
    let s = activate(&s, P0, rakdos, i, vec![], sacrifice_payment(&[angel])).unwrap();
    let s = trigger_targets(&s, vec![Target::Player(P1)]);
    let s = settle(&s);
    // Serra Angel's mana value is 5.
    assert_eq!(s.player(P1).library.len(), 1);
    assert_eq!(s.exile.len(), 5);
    assert!(
        s.has_keyword(rakdos, Keyword::Indestructible)
            || s.characteristics(rakdos)
                .unwrap()
                .has_printed_keyword(Keyword::Indestructible)
    );
    assert!(s.object(rakdos).unwrap().tapped);
    // Once each turn.
    assert!(activate(&s, P0, rakdos, i, vec![], sacrifice_payment(&[bears])).is_err());
}

/// Roxanne, Starfall Savant: "Whenever Roxanne enters or attacks, create a
/// tapped colorless artifact token named Meteorite ... Whenever you tap an
/// artifact token for mana, add one mana of any type that artifact token
/// produced."
#[test]
fn roxanne_makes_a_tapped_meteorite_when_she_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[ROXANNE_STARFALL_SAVANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let roxanne = bf(&s, P0, &ROXANNE_STARFALL_SAVANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&attack(&to_attackers(&s), P0, &[roxanne], P1));
    let meteorite = s.find_on_battlefield_named(P0, "Meteorite").unwrap();
    assert!(s.object(meteorite).unwrap().tapped);
    // Its enter trigger: 2 damage to any target.
    let s = resolve_top(&trigger_targets(&s, vec![obj(bears)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

#[test]
fn roxanne_adds_a_mana_when_an_artifact_token_is_tapped_for_mana() {
    let treasure =
        || mtg_engine::cards::tokens::token(&mtg_engine::cards::token_ids::METEORITE).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[ROXANNE_STARFALL_SAVANT, OASIS_GARDENER])
        .permanent(P0, treasure())
        .build();
    let token = s.find_on_battlefield_named(P0, "Meteorite").unwrap();
    let i = first_activated(&s, token);
    let s2 = activate_for_mana(&s, P0, token, i, Payment::default(), ManaType::Red).unwrap();
    let s2 = settle(&s2);
    assert_eq!(s2.player(P0).mana_pool.get(ManaType::Red), 2, "one extra");
    // A Treasure is tapped for mana too, though its cost sacrifices it.
    let s4 = Scenario::new()
        .battlefield(P0, &[ROXANNE_STARFALL_SAVANT])
        .permanent(
            P0,
            mtg_engine::cards::tokens::token(&mtg_engine::cards::token_ids::TREASURE).unwrap(),
        )
        .build();
    let t = s4.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let s4 = settle(&activate_for_mana(&s4, P0, t, 0, Payment::default(), ManaType::Blue).unwrap());
    assert!(s4.find_on_battlefield_named(P0, "Treasure Token").is_none());
    assert_eq!(s4.player(P0).mana_pool.get(ManaType::Blue), 2, "one extra");
    // A nontoken artifact (the Gardener) doesn't trigger it.
    let gardener = bf(&s, P0, &OASIS_GARDENER);
    let j = first_activated(&s, gardener);
    let j = s
        .characteristics(gardener)
        .unwrap()
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap_or(j);
    let s3 =
        settle(&activate_for_mana(&s, P0, gardener, j, Payment::default(), ManaType::Red).unwrap());
    assert_eq!(s3.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Ruthless Lawbringer: "When this creature enters, you may sacrifice another
/// creature. When you do, destroy target nonland permanent."
#[test]
fn ruthless_lawbringer_sacrifices_to_destroy() {
    let position = || {
        Scenario::new()
            .hand(P0, &[RUTHLESS_LAWBRINGER])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL, FOREST])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = position();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let forest = bf(&s, P1, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUTHLESS_LAWBRINGER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(sacrifice_candidates(&s), vec![bears], "another creature");
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    // Nonland permanents only.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(forest)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle(&choose_targets(&s, P0, vec![obj(angel)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    // Declined: nothing.
    let s = position();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUTHLESS_LAWBRINGER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Selvala, Eager Trailblazer: "Vigilance. Whenever you cast a creature
/// spell, create a 1/1 red Mercenary creature token ... {T}: Choose a color.
/// Add one mana of that color for each different power among creatures you
/// control."
#[test]
fn selvala_makes_a_mercenary_for_each_creature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[SELVALA_EAGER_TRAILBLAZER])
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "not a creature spell");
    let s = settle(&s);
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(count_named(&s, P0, "Mercenary Token"), 1);
}

#[test]
fn selvala_taps_for_mana_per_different_power() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SELVALA_EAGER_TRAILBLAZER,
                GRIZZLY_BEARS,
                BEAR_CUB,
                LLANOWAR_ELVES,
            ],
        )
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let selvala = bf(&s, P0, &SELVALA_EAGER_TRAILBLAZER);
    let i = s
        .characteristics(selvala)
        .unwrap()
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    // Powers 4, 2, 2, 1: three different (not the opponent's 4).
    let s = activate_for_mana(&s, P0, selvala, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 3);
}

/// Seraphic Steed: "First strike, lifelink. Whenever this creature attacks
/// while saddled, create a 3/3 white Angel creature token with flying.
/// Saddle 4"
#[test]
fn seraphic_steed_makes_an_angel_when_saddled() {
    let s = Scenario::new()
        .battlefield(P0, &[SERAPHIC_STEED, SERRA_ANGEL])
        .build();
    let steed = bf(&s, P0, &SERAPHIC_STEED);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert!(s.has_keyword(steed, Keyword::FirstStrike) && s.has_keyword(steed, Keyword::Lifelink));
    let after = resolve_top(&attack_saddled(&s, steed, &[angel]));
    let token = after.find_on_battlefield_named(P0, "Angel Token").unwrap();
    assert_eq!(pt(&after, token), (Some(3), Some(3)));
    assert!(after.has_keyword(token, Keyword::Flying));
    // Unsaddled: nothing.
    let plain = attack(&to_attackers(&s), P0, &[steed], P1);
    assert!(plain.stack.is_empty());
}

/// Slick Sequence: "Slick Sequence deals 2 damage to any target. If you've
/// cast another spell this turn, draw a card."
#[test]
fn slick_sequence_draws_only_after_another_spell() {
    let run = |first_spell: bool| {
        let s = Scenario::new()
            .hand(P0, &[SLICK_SEQUENCE, LIGHTNING_BOLT])
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Red, 2)
            .build();
        let s = if first_spell {
            resolve_top(&cast(
                &s,
                P0,
                &LIGHTNING_BOLT,
                vec![Target::Player(P1)],
                Payment::from_pool(),
            ))
        } else {
            s
        };
        let s = resolve_top(&cast(
            &s,
            P0,
            &SLICK_SEQUENCE,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        (s.player(P1).life, s.player(P0).library.len())
    };
    assert_eq!(run(false), (18, 2));
    assert_eq!(run(true), (15, 1), "Bolt, then 2 damage and a card");
}

/// Slick Sequence copied (Lithoform Engine): the copy wasn't cast (707.10),
/// so for the copy the original is "another spell" and it draws; the
/// original, the only spell cast, doesn't.
#[test]
fn a_copy_of_slick_sequence_draws_for_the_original() {
    let s = Scenario::new()
        .battlefield(P0, &[LITHOFORM_ENGINE])
        .hand(P0, &[SLICK_SEQUENCE])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let engine = s.find_on_battlefield(P0, &LITHOFORM_ENGINE).unwrap();
    let s = cast(
        &s,
        P0,
        &SLICK_SEQUENCE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let spell = spell_at(&s, 0);
    let s = activate(
        &s,
        P0,
        engine,
        1,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 2, "the copy and the original");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 1, "the copy draws");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).library.len(), 1, "the original doesn't");
}

/// Vial Smasher, Gleeful Grenadier: "Whenever another outlaw you control
/// enters, Vial Smasher deals 1 damage to target opponent."
#[test]
fn vial_smasher_pings_for_other_outlaws() {
    let run = |card: &OracleId, theirs: bool| {
        let s = Scenario::new()
            .active_player(if theirs { P1 } else { P0 })
            .battlefield(P0, &[VIAL_SMASHER_GLEEFUL_GRENADIER])
            .hand(P0, std::slice::from_ref(card))
            .hand(P1, std::slice::from_ref(card))
            .mana(P0, ManaType::Green, 3)
            .mana(P1, ManaType::Green, 3)
            .build();
        let who = if theirs { P1 } else { P0 };
        let s = resolve_top(&cast(&s, who, card, vec![], Payment::from_pool()));
        let s = trigger_targets(&s, vec![Target::Player(P1)]);
        let s = settle(&s);
        s.player(P1).life
    };
    // Freestrider Commando is a Mercenary; Grizzly Bears isn't an outlaw.
    assert_eq!(run(&FREESTRIDER_COMMANDO, false), 19);
    assert_eq!(run(&GRIZZLY_BEARS, false), 20);
    assert_eq!(
        run(&FREESTRIDER_COMMANDO, true),
        20,
        "the opponent's outlaw"
    );
}

/// Vraska Joins Up: "When Vraska Joins Up enters, put a deathtouch counter on
/// each creature you control. Whenever a legendary creature you control
/// deals combat damage to a player, draw a card."
#[test]
fn vraska_joins_up_gives_deathtouch_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[VRASKA_JOINS_UP])
        .battlefield(P0, &[WYLIE_DUKE_ATIIN_HERO, GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let wylie = bf(&s, P0, &WYLIE_DUKE_ATIIN_HERO);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &VRASKA_JOINS_UP,
        vec![],
        Payment::from_pool(),
    )));
    let deathtouch = |s: &GameState, id| {
        s.characteristics(id)
            .unwrap()
            .has_printed_keyword(Keyword::Deathtouch)
    };
    assert!(deathtouch(&s, wylie) && deathtouch(&s, bears));
    assert!(!deathtouch(&s, elves));
    // The legendary creature connects: a card. The other one doesn't draw.
    let before = s.player(P0).library.len();
    let s = settle(&hit_unblocked(&s, wylie));
    assert_eq!(s.player(P0).library.len(), before - 1);
    let s2 = Scenario::new()
        .battlefield(P0, &[VRASKA_JOINS_UP, GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST])
        .build();
    let bears = bf(&s2, P0, &GRIZZLY_BEARS);
    let s2 = settle(&hit_unblocked(&s2, bears));
    assert_eq!(s2.player(P0).library.len(), 2);
}

/// Vraska, the Silencer: "Deathtouch. Whenever a nontoken creature an
/// opponent controls dies, you may pay {1}. If you do, return that card to
/// the battlefield tapped under your control. It's a Treasure artifact with
/// '{T}, Sacrifice this artifact: Add one mana of any color,' and it loses
/// all other card types."
#[test]
fn vraska_the_silencer_turns_dead_creatures_into_treasures() {
    let position = |theirs: &[OracleId], mine: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[VRASKA_THE_SILENCER])
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let s = position(&[GRIZZLY_BEARS], &[]);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    let paid = settle(&paid);
    let treasure = bf(&paid, P0, &GRIZZLY_BEARS);
    let c = paid.characteristics(treasure).unwrap();
    assert_eq!(c.types, vec![CardType::Artifact], "loses creature");
    assert!(c.has_subtype("Treasure") && !c.has_subtype("Bear"));
    assert!(paid.object(treasure).unwrap().tapped);
    // It has the Treasure mana ability.
    assert!(
        c.abilities
            .iter()
            .any(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
    );
    // Declined.
    let declined = pay(&s, P0, None);
    assert!(declined.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(declined.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    // My own creature dying doesn't trigger it.
    let s = position(&[], &[BEAR_CUB]);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(cub)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none(), "no payment is asked for");
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Wrangler of the Damned: "Flash. At the beginning of your end step, if you
/// haven't cast a spell from your hand this turn, create a 2/2 white Spirit
/// creature token with flying."
#[test]
fn wrangler_of_the_damned_makes_a_spirit_if_no_spell_was_cast() {
    let run = |cast_spell: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[WRANGLER_OF_THE_DAMNED])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let s = if cast_spell {
            resolve_top(&cast(
                &s,
                P0,
                &LIGHTNING_BOLT,
                vec![Target::Player(P1)],
                Payment::from_pool(),
            ))
        } else {
            s
        };
        let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
        settle(&s)
    };
    let s = run(false);
    let spirit = s.find_on_battlefield_named(P0, "Spirit Token").unwrap();
    assert_eq!(pt(&s, spirit), (Some(2), Some(2)));
    assert!(s.has_keyword(spirit, Keyword::Flying));
    assert!(
        run(true)
            .find_on_battlefield_named(P0, "Spirit Token")
            .is_none()
    );
    // Flash.
    let s = Scenario::new()
        .step(Step::End)
        .hand(P0, &[WRANGLER_OF_THE_DAMNED])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 3)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &WRANGLER_OF_THE_DAMNED,
            vec![],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Wylie Duke, Atiin Hero: "Vigilance. Whenever Wylie Duke becomes tapped, you
/// gain 1 life and draw a card."
#[test]
fn wylie_duke_gains_and_draws_when_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[WYLIE_DUKE_ATIIN_HERO, DROVER_GRIZZLY])
        .library(P0, &[FOREST, FOREST])
        .build();
    let wylie = bf(&s, P0, &WYLIE_DUKE_ATIIN_HERO);
    assert!(s.has_keyword(wylie, Keyword::Vigilance));
    // Attacking doesn't tap it (vigilance): no trigger.
    let attacked = attack(&to_attackers(&s), P0, &[wylie], P1);
    assert!(attacked.stack.is_empty());
    // Tapped to saddle.
    let drover = bf(&s, P0, &DROVER_GRIZZLY);
    let s = settle(
        &activate(
            &s,
            P0,
            drover,
            ability_index(&s, drover, "Saddle"),
            vec![],
            tap_payment(&[wylie]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P0).hand.len(), 1);
}

fn bolt_the_opponent(s: &GameState) -> GameState {
    cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
}

fn mercenary_token() -> CardDefinition {
    mtg_engine::cards::tokens::token(&mtg_engine::cards::token_ids::MERCENARY).unwrap()
}

/// At Knifepoint: "During your turn, outlaws you control have first
/// strike." Only outlaws, only yours, only on your turn.
#[test]
fn at_knifepoint_gives_your_outlaws_first_strike_on_your_turn() {
    let build = |active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[AT_KNIFEPOINT, GRIZZLY_BEARS])
            .permanent(P0, mercenary_token())
            .permanent(P1, mercenary_token())
            .build()
    };
    let s = build(P0);
    let mine = s.find_on_battlefield_named(P0, "Mercenary Token").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Mercenary Token").unwrap();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(mine, Keyword::FirstStrike));
    assert!(!s.has_keyword(theirs, Keyword::FirstStrike), "not yours");
    assert!(!s.has_keyword(bears, Keyword::FirstStrike), "not an outlaw");
    let s = build(P1);
    let mine = s.find_on_battlefield_named(P0, "Mercenary Token").unwrap();
    assert!(!s.has_keyword(mine, Keyword::FirstStrike), "not your turn");
}

/// At Knifepoint: "Whenever you commit a crime, create a 1/1 red Mercenary
/// creature token… This ability triggers only once each turn."
#[test]
fn at_knifepoint_makes_a_mercenary_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[AT_KNIFEPOINT])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = settle(&bolt_the_opponent(&s));
    assert_eq!(count_named(&s, P0, "Mercenary Token"), 1);
    let s = settle(&bolt_the_opponent(&s));
    assert_eq!(count_named(&s, P0, "Mercenary Token"), 1, "once each turn");
}

/// Intimidation Campaign: "When this enchantment enters, each opponent
/// loses 1 life, you gain 1 life, and you draw a card. Whenever you commit
/// a crime, you may return this enchantment to its owner's hand."
#[test]
fn intimidation_campaign_drains_on_entering_and_may_bounce_on_a_crime() {
    let build = || {
        Scenario::new()
            .hand(P0, &[INTIMIDATION_CAMPAIGN, LIGHTNING_BOLT])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 2)
            .library(P0, &[FOREST, FOREST])
            .build()
    };
    let s = settle(&cast(
        &build(),
        P0,
        &INTIMIDATION_CAMPAIGN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P0).hand.len(), 2, "the bolt and a drawn card");
    // A crime: yes returns it to hand, no leaves it.
    let s2 = resolve_top(&bolt_the_opponent(&s));
    let bounced = option(&s2, P0, 1);
    assert!(
        bounced
            .find_on_battlefield(P0, &INTIMIDATION_CAMPAIGN)
            .is_none()
    );
    assert!(bounced.find_in_hand(P0, &INTIMIDATION_CAMPAIGN).is_some());
    let stays = option(&s2, P0, 0);
    assert!(
        stays
            .find_on_battlefield(P0, &INTIMIDATION_CAMPAIGN)
            .is_some()
    );
}

/// Lazav, Familiar Stranger: "Whenever you commit a crime, put a +1/+1
/// counter on Lazav. Then you may exile a card from a graveyard. If a
/// creature card was exiled this way, you may have Lazav become a copy of
/// that card until end of turn. This ability triggers only once each turn."
#[test]
fn lazav_copies_an_exiled_creature_card() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[LAZAV_FAMILIAR_STRANGER])
            .graveyard(P1, &[GRIZZLY_BEARS, SHOCK])
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let s = build();
    let lazav = bf(&s, P0, &LAZAV_FAMILIAR_STRANGER);
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&bolt_the_opponent(&s));
    assert_eq!(counters(&s, lazav), 1);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none(), "exiled");
    // Yes: it becomes a Grizzly Bears (with its counter) until end of turn.
    let yes = option(&s, P0, 1);
    assert_eq!(pt(&yes, lazav), (Some(3), Some(3)));
    assert_eq!(yes.object(lazav).unwrap().card.name, "Grizzly Bears");
    // No: it stays Lazav, now 2/5.
    let no = option(&s, P0, 0);
    assert_eq!(pt(&no, lazav), (Some(2), Some(5)));
    // At end of turn the copy ends.
    let later = advance_until(&yes, |s| s.turn.step == Step::End && s.priority.is_some());
    let later = advance_until(&later, |s| s.turn.number == 2);
    assert_eq!(pt(&later, lazav), (Some(2), Some(5)));
}

/// Lazav: a noncreature card exiled this way offers no copy, and the exile
/// is optional; the ability triggers only once each turn.
#[test]
fn lazav_exiling_a_noncreature_card_or_nothing_makes_no_copy() {
    let s = Scenario::new()
        .battlefield(P0, &[LAZAV_FAMILIAR_STRANGER])
        .graveyard(P1, &[SHOCK])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let lazav = bf(&s, P0, &LAZAV_FAMILIAR_STRANGER);
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let s = resolve_top(&bolt_the_opponent(&s));
    let exiled_it = choose(&s, P0, vec![shock]);
    assert!(exiled_it.pending.is_none(), "no copy is offered");
    assert_eq!(pt(&exiled_it, lazav), (Some(2), Some(5)));
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_graveyard(P1, &SHOCK).is_some());
    // Once each turn.
    let again = settle(&bolt_the_opponent(&exiled_it));
    assert_eq!(counters(&again, lazav), 1);
}

/// Make Your Own Luck: "Look at the top three cards of your library. You may
/// exile a nonland card from among them. If you do, it becomes plotted. Put
/// the rest into your hand."
#[test]
fn make_your_own_luck_plots_a_nonland_card_and_takes_the_rest() {
    let build = || {
        Scenario::new()
            .hand(P0, &[MAKE_YOUR_OWN_LUCK])
            .library(P0, &[ISLAND, GRIZZLY_BEARS, SHOCK, SERRA_ANGEL])
            .mana(P0, ManaType::Green, 3)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Blue, 1)
            .build()
    };
    let s = build();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAKE_YOUR_OWN_LUCK,
        vec![],
        Payment::from_pool(),
    ));
    let candidates = card_candidates(&s);
    assert_eq!(candidates.len(), 2, "only the nonland cards");
    assert!(candidates.contains(&bears));
    let s = choose(&s, P0, vec![bears]);
    let plotted = exiled(&s, &GRIZZLY_BEARS);
    assert_eq!(s.object(plotted).unwrap().plotted_turn, Some(1));
    assert_eq!(s.player(P0).hand.len(), 2, "the land and the Shock");
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert_eq!(s.player(P0).library.len(), 1, "the fourth card stays");
    // Declining to exile puts all three into your hand.
    let s = resolve_top(&cast(
        &build(),
        P0,
        &MAKE_YOUR_OWN_LUCK,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.exile.is_empty());
}

/// Marchesa, Dealer of Death: "Whenever you commit a crime, you may pay {1}.
/// If you do, look at the top two cards of your library. Put one of them
/// into your hand and the other into your graveyard."
#[test]
fn marchesa_pays_one_to_loot_two_cards_on_a_crime() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[MARCHESA_DEALER_OF_DEATH])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 2)
            .library(P0, &[GRIZZLY_BEARS, SHOCK, FOREST])
            .build()
    };
    let s = resolve_top(&bolt_the_opponent(&build()));
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let shock = s.player(P0).library[1];
    let s = choose(&s, P0, vec![shock]);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
    // Declining to pay does nothing.
    let s = resolve_top(&bolt_the_opponent(&build()));
    let s = pay(&s, P0, None);
    assert_eq!(s.player(P0).library.len(), 3);
    assert!(s.player(P0).hand.is_empty());
}

/// Oko, the Ringleader: "At the beginning of combat on your turn, Oko
/// becomes a copy of up to one target creature you control until end of
/// turn, except he has hexproof."
#[test]
fn oko_becomes_a_hexproof_copy_at_the_beginning_of_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[OKO_THE_RINGLEADER, SERRA_ANGEL])
        .build();
    let oko = bf(&s, P0, &OKO_THE_RINGLEADER);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![obj(angel)]);
    let s = resolve_top(&s);
    assert_eq!(s.object(oko).unwrap().card.name, "Serra Angel");
    assert_eq!(pt(&s, oko), (Some(4), Some(4)));
    assert!(s.has_keyword(oko, Keyword::Flying));
    assert!(s.has_keyword(oko, Keyword::Hexproof));
    // Only your own creatures can be chosen.
    let s = Scenario::new()
        .battlefield(P0, &[OKO_THE_RINGLEADER])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    // "Up to one": with no creature of yours it has no target, and the
    // opponent's Serra Angel can't be chosen.
    let s = if s.pending.is_some() {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(bf(&s, P1, &SERRA_ANGEL))]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
        choose_targets(&s, P0, vec![])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(
        s.object(bf(&s, P0, &OKO_THE_RINGLEADER)).unwrap().card.name,
        "Oko, the Ringleader"
    );
}

/// Oko, the Ringleader: "+1: Draw two cards. If you've committed a crime
/// this turn, discard a card. Otherwise, discard two cards."
#[test]
fn oko_plus_one_discards_one_card_after_a_crime_and_two_otherwise() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[OKO_THE_RINGLEADER])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .library(P0, &[FOREST, ISLAND, SWAMP, FOREST])
            .build()
    };
    let plus = |s: &GameState| {
        let oko = bf(s, P0, &OKO_THE_RINGLEADER);
        let i = ability_index(s, oko, "Draw two cards");
        resolve_top(&activate(s, P0, oko, i, vec![], Payment::default()).unwrap())
    };
    // No crime: draw two, discard two.
    let s = plus(&build());
    assert_eq!(s.player(P0).hand.len(), 3);
    let discards: Vec<ObjectId> = s.player(P0).hand.iter().take(2).copied().collect();
    let s = choose(&s, P0, discards);
    assert_eq!(s.player(P0).hand.len(), 1);
    // A crime first: draw two, discard one.
    let s = settle(&bolt_the_opponent(&build()));
    let s = plus(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    let discard = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![discard]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 2, "the bolt and the discard");
}

/// Oko, the Ringleader: "−1: Create a 3/3 green Elk creature token."
#[test]
fn oko_minus_one_makes_an_elk() {
    let s = Scenario::new()
        .battlefield(P0, &[OKO_THE_RINGLEADER])
        .build();
    let oko = bf(&s, P0, &OKO_THE_RINGLEADER);
    let i = ability_index(&s, oko, "Elk");
    let s = resolve_top(&activate(&s, P0, oko, i, vec![], Payment::default()).unwrap());
    let elk = s.find_on_battlefield_named(P0, "Elk Token").unwrap();
    assert_eq!(pt(&s, elk), (Some(3), Some(3)));
}

/// Oko, the Ringleader: "−5: For each other nonland permanent you control,
/// create a token that's a copy of that permanent." Not lands, not Oko, not
/// the opponent's permanents.
#[test]
fn oko_minus_five_copies_each_other_nonland_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[OKO_THE_RINGLEADER, GRIZZLY_BEARS, SOL_RING, FOREST])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .counters(P0, &OKO_THE_RINGLEADER, CounterKind::Loyalty, 2)
        .build();
    let oko = bf(&s, P0, &OKO_THE_RINGLEADER);
    let i = ability_index(&s, oko, "For each other nonland");
    let s = resolve_top(&activate(&s, P0, oko, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(), 2);
    assert_eq!(s.find_all_on_battlefield(P0, &SOL_RING).len(), 2);
    assert_eq!(
        s.find_all_on_battlefield(P0, &FOREST).len(),
        1,
        "no land copy"
    );
    assert_eq!(s.find_all_on_battlefield(P1, &SAVANNAH_LIONS).len(), 1);
}

/// Rule 111.1: tokens one instruction creates enter together, different ones
/// too, so Kambal's "one or more tokens you control enter" happens once.
#[test]
fn kambal_sees_different_tokens_enter_together() {
    let settle = |s: &GameState| {
        let mut s = s.clone();
        while s.pending.is_some() || !s.stack.is_empty() {
            s = match s.pending {
                // A Killer Among Us: "secretly choose".
                Some(_) => name(&s, P0, "Human"),
                None => resolve_top(&s),
            };
        }
        s
    };
    for (cards, tokens) in [
        (vec![BESTIAL_MENACE], 3),
        (vec![MASCOT_EXHIBITION], 3),
        (vec![FORBIDDEN_FRIENDSHIP], 2),
        (vec![TROSTANIS_SUMMONER], 3),
        (vec![A_KILLER_AMONG_US], 3),
        (vec![WURMCOIL_ENGINE, MURDER], 2),
        (vec![TRIPLICATE_TITAN, MURDER], 3),
    ] {
        let mut s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[KAMBAL_PROFITEERING_MAYOR])
            .hand(P0, &cards)
            .build();
        for card in &cards {
            let targets = match *card == MURDER {
                true => vec![Target::Object(bf(&s, P0, &cards[0]))],
                false => vec![],
            };
            s = settle(&cast(&s, P0, card, targets, Payment::from_pool()));
        }
        let made = s.permanents().filter(|o| o.card.is_token).count();
        assert_eq!(made, tokens, "{:?}", cards[0]);
        assert_eq!(s.player(P1).life, 19, "{:?}", cards[0]);
    }
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[KAMBAL_PROFITEERING_MAYOR])
        .battlefield_transformed(P0, &[POLUKRANOS_REBORN_POLUKRANOS_ENGINE_OF_RUIN])
        .hand(P0, &[MURDER])
        .build();
    let hydra = bf(&s, P0, &POLUKRANOS_REBORN_POLUKRANOS_ENGINE_OF_RUIN);
    let target = vec![Target::Object(hydra)];
    let s = settle(&cast(&s, P0, &MURDER, target, Payment::from_pool()));
    assert_eq!(s.permanents().filter(|o| o.card.is_token).count(), 2);
    assert_eq!(s.player(P1).life, 19);
}

/// Vraska, the Silencer returns both cards of a melded creature (731.3c).
#[test]
fn vraska_the_silencer_returns_both_cards_of_a_melded_creature() {
    let (s, melded) = with_hanweir_melded(
        plenty(Scenario::new(), P1)
            .battlefield(P1, &[VRASKA_THE_SILENCER])
            .hand(P0, &[MURDER]),
    );
    let s = resolve_top(&play(&s, P0, &MURDER, vec![Target::Object(melded)]));
    let s = pay(&s, P1, Some(Payment::from_pool()));
    for card in [HANWEIR_GARRISON, HANWEIR_BATTLEMENTS] {
        let id = bf(&s, P1, &card);
        assert!(s.object(id).unwrap().tapped);
        assert!(s.characteristics_arc(id).unwrap().has_subtype("Treasure"));
    }
}
