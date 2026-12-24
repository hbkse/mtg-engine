//! Behaviour tests for the green Modern Horizons 2 (MH2) cards, each checked
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::cards::{token, token_ids};
use mtg_engine::*;

const PLUS: CounterKind = CounterKind::PlusOnePlusOne;

fn pool() -> Payment {
    Payment::from_pool()
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn count_of(s: &GameState, id: ObjectId, kind: &CounterKind) -> u32 {
    s.object(id).unwrap().counter(kind)
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn squirrels(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    tokens_named(s, p, "Squirrel Token")
}

fn evoked() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Evoke),
        ..pool()
    }
}

/// The names of these cards, in order.
fn names(s: &GameState, ids: &[ObjectId]) -> Vec<String> {
    ids.iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect()
}

fn shuffled(s: &GameState, p: PlayerId) -> bool {
    s.history
        .this_turn
        .iter()
        .any(|e| matches!(e, GameEvent::Shuffled { player, .. } if *player == p))
}

/// The attacker is blocked by `blocker`, and combat damage is dealt.
fn fight_in_combat(s: &GameState, attacker: ObjectId, blocker: ObjectId) -> GameState {
    let s = to_declare_attackers(s);
    let s = to_declare_blockers(&attack(&s, P0, &[attacker], P1));
    let s = block(&s, P1, blocker, attacker);
    advance_until(&s, |s| s.turn.step == Step::EndOfCombat)
}

// ----- Abundant Harvest -----

fn harvesting() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[ABUNDANT_HARVEST])
        .library(P0, &[SHOCK, GRIZZLY_BEARS, FOREST, ISLAND])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &ABUNDANT_HARVEST, vec![], pool()));
    // The choice comes before anything is revealed.
    assert!(s.pending.is_some());
    assert_eq!(s.player(P0).library.len(), 4);
    s
}

#[test]
fn abundant_harvest_finds_a_land() {
    let s = option(&harvesting(), P0, 0);
    assert_eq!(s.pending, None, "the rest go in a random order");
    assert_eq!(names(&s, &s.player(P0).hand), ["Forest"]);
    let library = names(&s, &s.player(P0).library);
    assert_eq!(library[0], "Island", "never revealed");
    assert_eq!(library.len(), 3);
}

#[test]
fn abundant_harvest_finds_a_nonland() {
    let s = option(&harvesting(), P0, 1);
    assert_eq!(names(&s, &s.player(P0).hand), ["Shock"]);
    assert_eq!(
        names(&s, &s.player(P0).library),
        ["Grizzly Bears", "Forest", "Island"]
    );
}

#[test]
fn abundant_harvest_with_no_card_of_the_kind_reveals_the_library() {
    let s = Scenario::new()
        .hand(P0, &[ABUNDANT_HARVEST])
        .library(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &ABUNDANT_HARVEST, vec![], pool()));
    let s = option(&s, P0, 0);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 2);
}

// ----- Aeve, Progenitor Ooze -----

/// Two spells before it: two copies, which become tokens one by one, each
/// counting the Oozes already there, then the original (its rulings).
#[test]
fn aeve_storms_into_growing_nonlegendary_tokens() {
    let s = Scenario::new()
        .hand(P0, &[AEVE_PROGENITOR_OOZE, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 5)
        .build();
    let face = vec![Target::Player(P1)];
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, face.clone(), pool()));
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, face, pool()));
    let s = cast(&s, P0, &AEVE_PROGENITOR_OOZE, vec![], pool());
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 3, "two copies over the spell");
    let s = resolve_top(&s);
    let first = tokens_named(&s, P0, "Aeve, Progenitor Ooze");
    assert_eq!(first.len(), 1);
    assert_eq!(count_of(&s, first[0], &PLUS), 0);
    let s = resolve_stack(&s);
    assert_eq!(s.pending, None, "the legend rule has nothing to say");
    let mut aeves: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Aeve, Progenitor Ooze")
        .map(|o| (o.counter(&PLUS), o.card.is_token, o.id))
        .collect();
    aeves.sort();
    let shape: Vec<_> = aeves.iter().map(|(n, t, _)| (*n, *t)).collect();
    assert_eq!(shape, [(0, true), (1, true), (2, false)]);
    for (_, is_token, id) in aeves {
        let legendary = s
            .characteristics(id)
            .unwrap()
            .supertypes
            .contains(&Supertype::Legendary);
        assert_eq!(legendary, !is_token);
    }
}

/// Two nontoken Aeves are still legendary; an opponent's Oozes don't count.
#[test]
fn aeve_the_card_is_legendary() {
    let s = Scenario::new()
        .battlefield(P0, &[AEVE_PROGENITOR_OOZE, EXPERIMENT_ONE])
        .battlefield(P1, &[EXPERIMENT_ONE])
        .counters(P0, &AEVE_PROGENITOR_OOZE, PLUS, 1)
        .hand(P0, &[AEVE_PROGENITOR_OOZE])
        .mana(P0, ManaType::Green, 5)
        .build();
    let old = bf(&s, P0, &AEVE_PROGENITOR_OOZE);
    let s = resolve_stack(&cast(&s, P0, &AEVE_PROGENITOR_OOZE, vec![], pool()));
    assert!(matches!(s.pending, Some(Decision::LegendRule { .. })));
    let new = s
        .permanents()
        .find(|o| o.id != old && o.card.name == "Aeve, Progenitor Ooze")
        .unwrap();
    assert_eq!(new.counter(&PLUS), 2);
}

// ----- Bannerhide Krushok -----

#[test]
fn bannerhide_krushok_reinforces_and_scavenges() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BANNERHIDE_KRUSHOK])
        .mana(P0, ManaType::Green, 9)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &BANNERHIDE_KRUSHOK).unwrap();
    let i = ability_index(&s, card, "Reinforce");
    let s = activate(&s, P0, card, i, vec![obj(bears)], pool()).unwrap();
    // Scavenge only as a sorcery: not with reinforce on the stack.
    let card = s.find_in_graveyard(P0, &BANNERHIDE_KRUSHOK).unwrap();
    let i = ability_index(&s, card, "Scavenge");
    assert!(activate(&s, P0, card, i, vec![obj(bears)], pool()).is_err());
    let s = resolve_top(&s);
    assert_eq!(count_of(&s, bears, &PLUS), 2);
    let s = activate(&s, P0, card, i, vec![obj(bears)], pool()).unwrap();
    assert!(s.find_in_graveyard(P0, &BANNERHIDE_KRUSHOK).is_none());
    let s = resolve_top(&s);
    assert_eq!(count_of(&s, bears, &PLUS), 6);
}

// ----- Blessed Respite -----

#[test]
fn blessed_respite_shuffles_a_graveyard_and_prevents_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[SHOCK, FOREST])
        .unknown_library(P1, 2)
        .hand(P0, &[BLESSED_RESPITE, SHOCK])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let them = vec![Target::Player(P1)];
    let s = resolve_top(&cast(&s, P0, &BLESSED_RESPITE, them.clone(), pool()));
    assert!(shuffled(&s, P1));
    assert_eq!(s.player(P1).library.len(), 4);
    // Only combat damage is prevented.
    let s = resolve_top(&cast(&s, P0, &SHOCK, them, pool()));
    assert_eq!(s.player(P1).life, 18);
    let s = hit_unblocked(&s, bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(s.player(P1).life, 18);
}

/// Its rulings: an empty graveyard still shuffles, and it doesn't shuffle
/// itself in.
#[test]
fn blessed_respite_on_yourself_stays_in_the_graveyard() {
    let s = Scenario::new()
        .unknown_library(P0, 3)
        .hand(P0, &[BLESSED_RESPITE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let me = vec![Target::Player(P0)];
    let s = resolve_top(&cast(&s, P0, &BLESSED_RESPITE, me, pool()));
    assert!(shuffled(&s, P0));
    assert!(s.find_in_graveyard(P0, &BLESSED_RESPITE).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

// ----- Chatterstorm -----

#[test]
fn chatterstorm_copies_itself_for_each_spell_before_it() {
    let s = Scenario::new()
        .hand(P0, &[CHATTERSTORM, CHATTERSTORM])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_stack(&cast(&s, P0, &CHATTERSTORM, vec![], pool()));
    assert_eq!(squirrels(&s, P0).len(), 1);
    let s = resolve_stack(&cast(&s, P0, &CHATTERSTORM, vec![], pool()));
    assert_eq!(squirrels(&s, P0).len(), 3, "one copy: a copy isn't cast");
}

// ----- Chitterspitter -----

#[test]
fn chitterspitter_makes_and_eats_squirrels() {
    let acorn = CounterKind::Named("acorn".to_string());
    let s = Scenario::new()
        .battlefield(P0, &[CHITTERSPITTER, SQUIRREL_SOVEREIGN, GRIZZLY_BEARS])
        .battlefield(P1, &[SQUIRREL_SOVEREIGN])
        .counters(P0, &CHITTERSPITTER, acorn, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let sovereign = bf(&s, P0, &SQUIRREL_SOVEREIGN);
    assert_eq!(pt(&s, sovereign), (4, 4));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &SQUIRREL_SOVEREIGN)), (2, 2));
    let s = use_ability(&s, P0, &CHITTERSPITTER, "Create a 1/1", vec![]).unwrap();
    let s = resolve_top(&s);
    let squirrel = squirrels(&s, P0)[0];
    assert_eq!(pt(&s, squirrel), (4, 4), "the Sovereign's too");
}

#[test]
fn chitterspitter_sacrifices_only_a_token_and_only_if_you_like() {
    let acorn = CounterKind::Named("acorn".to_string());
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[CHITTERSPITTER, GRIZZLY_BEARS])
            .permanent(P0, token(&token_ids::SQUIRREL).unwrap())
            .permanent(P0, token(&token_ids::FOOD).unwrap()),
        P0,
    );
    let spitter = bf(&s, P0, &CHITTERSPITTER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let food = tokens_named(&s, P0, "Food Token")[0];
    let s = resolve_top(&s);
    let not_a_token = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bears],
    };
    assert!(apply(&s, not_a_token, &ApplyFlags::NONE).is_err());
    let declined = choose(&s, P0, vec![]);
    assert_eq!(count_of(&declined, spitter, &acorn), 0);
    let paid = choose(&s, P0, vec![food]);
    assert_eq!(count_of(&paid, spitter, &acorn), 1);
    assert!(tokens_named(&paid, P0, "Food Token").is_empty());
    assert_eq!(pt(&paid, squirrels(&paid, P0)[0]), (2, 2));
}

// ----- Crack Open -----

#[test]
fn crack_open_destroys_and_leaves_a_treasure() {
    let s = Scenario::new()
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .hand(P0, &[CRACK_OPEN])
        .mana(P0, ManaType::Green, 3)
        .build();
    let (ring, bears) = (bf(&s, P1, &SOL_RING), bf(&s, P1, &GRIZZLY_BEARS));
    assert!(try_cast(&s, P0, &CRACK_OPEN, vec![obj(bears)], pool()).is_err());
    let s = resolve_top(&cast(&s, P0, &CRACK_OPEN, vec![obj(ring)], pool()));
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    assert_eq!(tokens_named(&s, P0, "Treasure Token").len(), 1);
}

// ----- Deepwood Denizen -----

/// Three +1/+1 counters among your creatures: {2}{G}. The {G} is never
/// reduced, and an opponent's counters or other kinds don't count.
#[test]
fn deepwood_denizen_costs_less_for_each_counter() {
    let at = |mine: u32, green: u32, colorless: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[DEEPWOOD_DENIZEN, GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .counters(P0, &DEEPWOOD_DENIZEN, PLUS, 1)
            .counters(P0, &GRIZZLY_BEARS, PLUS, mine - 1)
            .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("oil".into()), 1)
            .counters(P1, &GRIZZLY_BEARS, PLUS, 5)
            .unknown_library(P0, 2)
            .mana(P0, ManaType::Green, green)
            .mana(P0, ManaType::Colorless, colorless)
            .build();
        use_ability(&s, P0, &DEEPWOOD_DENIZEN, "Draw a card", vec![])
    };
    assert!(at(3, 1, 1).is_err());
    let s = resolve_top(&at(3, 1, 2).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let den = bf(&s, P0, &DEEPWOOD_DENIZEN);
    assert!(s.object(den).unwrap().tapped);
    assert!(s.has_keyword(den, Keyword::Vigilance));
    assert!(at(9, 0, 6).is_err());
    assert!(at(9, 1, 0).is_ok());
}

// ----- Duskshell Crawler -----

#[test]
fn duskshell_crawler_gives_counters_and_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, PLUS, 1)
        .hand(P0, &[DUSKSHELL_CRAWLER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &DUSKSHELL_CRAWLER, vec![], pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(count_of(&s, bears, &PLUS), 1);
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(!s.has_keyword(bf(&s, P0, &HILL_GIANT), Keyword::Trample));
    assert!(!s.has_keyword(bf(&s, P1, &GRIZZLY_BEARS), Keyword::Trample));
}

// ----- Endurance -----

fn endurance_entered(evoke: bool) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[ENDURANCE, GRIZZLY_BEARS, LIGHTNING_BOLT])
        .graveyard(P1, &[SHOCK, FOREST])
        .graveyard(P0, &[SHOCK])
        .library(P1, &[ISLAND])
        .mana(P0, ManaType::Green, if evoke { 0 } else { 3 })
        .build();
    let payment = if evoke {
        let exiling = |card: &OracleId| Payment {
            alternative: Some(AlternativeCost::Evoke),
            additional: vec![AdditionalCost::Exile(s.find_in_hand(P0, card).unwrap())],
            ..pool()
        };
        // Neither a red card nor itself.
        for card in [&LIGHTNING_BOLT, &ENDURANCE] {
            assert!(try_cast(&s, P0, &ENDURANCE, vec![], exiling(card)).is_err());
        }
        exiling(&GRIZZLY_BEARS)
    } else {
        pool()
    };
    resolve_top(&cast(&s, P0, &ENDURANCE, vec![], payment))
}

#[test]
fn endurance_puts_a_graveyard_on_the_bottom() {
    let s = endurance_entered(false);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 1);
    let library = names(&s, &s.player(P1).library);
    assert_eq!(library.len(), 3);
    assert_eq!(library[0], "Island", "under what was there");
    assert!(!shuffled(&s, P1));
    let endurance = bf(&s, P0, &ENDURANCE);
    assert!(s.has_keyword(endurance, Keyword::Reach));
}

/// "Up to one": with no player chosen nothing moves.
#[test]
fn endurance_may_target_nobody() {
    let s = resolve_stack(&choose_targets(&endurance_entered(false), P0, vec![]));
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

#[test]
fn endurance_evoked_is_sacrificed_after_its_trigger() {
    let s = choose_targets(&endurance_entered(true), P0, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert!(s.player(P1).graveyard.is_empty());
    assert!(s.find_in_graveyard(P0, &ENDURANCE).is_some());
    assert_eq!(names(&s, &s.exile.clone()), ["Grizzly Bears"]);
}

/// It has flash: cast on the opponent's turn.
#[test]
fn endurance_has_flash() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[ENDURANCE])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = act(&s, GameAction::pass(P1));
    assert!(try_cast(&s, P0, &ENDURANCE, vec![], pool()).is_ok());
}

// ----- Fae Offering -----

fn fae_offering_turn(caster: PlayerId, hand: &[OracleId]) -> GameState {
    let mut s = Scenario::new()
        .active_player(caster)
        .battlefield(P0, &[FAE_OFFERING])
        .hand(caster, hand)
        .mana(caster, ManaType::Green, 4)
        .mana(caster, ManaType::Red, 4)
        .build();
    for card in hand {
        let targets = if *card == GRIZZLY_BEARS {
            vec![]
        } else {
            vec![Target::Player(P1)]
        };
        s = resolve_top(&cast(&s, caster, card, targets, pool()));
    }
    advance_until(&s, |s| s.turn.step == Step::End)
}

#[test]
fn fae_offering_wants_both_kinds_of_spell_from_you() {
    let s = fae_offering_turn(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    for name in ["Clue Token", "Food Token", "Treasure Token"] {
        assert_eq!(tokens_named(&s, P0, name).len(), 1, "{name}");
    }
    assert!(fae_offering_turn(P0, &[GRIZZLY_BEARS]).stack.is_empty());
    assert!(fae_offering_turn(P0, &[LIGHTNING_BOLT]).stack.is_empty());
    let theirs = fae_offering_turn(P1, &[GRIZZLY_BEARS, LIGHTNING_BOLT]);
    assert!(theirs.stack.is_empty());
}

/// "Each end step": an opponent's too, whatever happened to the spells.
#[test]
fn fae_offering_triggers_on_an_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FAE_OFFERING])
        .hand(P0, &[ENDURANCE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &ENDURANCE, vec![], pool());
    let s = cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)], pool());
    let s = resolve_stack(&s);
    let s = resolve_stack(&choose_targets(&s, P0, vec![]));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.stack.len(), 1);
}

// ----- Flourishing Strike -----

#[test]
fn flourishing_strike_is_either_or_both() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[FLOURISHING_STRIKE])
        .mana(P0, ManaType::Green, 5)
        .build();
    let (bears, angel) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &SERRA_ANGEL));
    let card = s.find_in_hand(P0, &FLOURISHING_STRIKE).unwrap();
    let strike = |mode: usize, target: ObjectId| {
        let targets = vec![obj(target)];
        cast_mode(&s, P0, &FLOURISHING_STRIKE, targets, pool(), Some(mode))
    };
    let on_the_bears = GameAction::cast(P0, card)
        .mode(Some(0))
        .targets(vec![obj(bears)])
        .payment(pool())
        .build();
    assert!(
        apply(&s, on_the_bears, &ApplyFlags::NONE).is_err(),
        "no flying"
    );
    let hit = strike(0, angel);
    assert_eq!(hit.player(P0).mana_pool.total(), 3);
    assert!(
        resolve_top(&hit)
            .find_in_graveyard(P1, &SERRA_ANGEL)
            .is_some()
    );
    let pumped = resolve_top(&strike(1, bears));
    assert_eq!(pt(&pumped, bears), (5, 5));
    let both = act(
        &s,
        GameAction::cast(P0, card)
            .modes(vec![0, 1])
            .targets(vec![obj(angel), obj(bears)])
            .payment(pool())
            .build(),
    );
    assert_eq!(both.player(P0).mana_pool.total(), 0);
    let both = resolve_top(&both);
    assert!(both.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(pt(&both, bears), (5, 5));
}

// ----- Foundation Breaker -----

#[test]
fn foundation_breaker_may_destroy_and_evokes() {
    let start = |evoke: bool| {
        let s = Scenario::new()
            .battlefield(P1, &[SOL_RING])
            .hand(P0, &[FOUNDATION_BREAKER])
            .mana(P0, ManaType::Green, if evoke { 2 } else { 4 })
            .build();
        let ring = bf(&s, P1, &SOL_RING);
        let payment = if evoke { evoked() } else { pool() };
        let s = resolve_top(&cast(&s, P0, &FOUNDATION_BREAKER, vec![], payment));
        choose_targets(&s, P0, vec![obj(ring)])
    };
    let s = resolve_top(&start(false));
    let yes = option(&s, P0, 1);
    assert!(yes.find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(yes.find_on_battlefield(P0, &FOUNDATION_BREAKER).is_some());
    let no = option(&s, P0, 0);
    assert!(no.find_on_battlefield(P1, &SOL_RING).is_some());
    // Evoked: both triggers resolve, and it's sacrificed.
    let mut s = resolve_stack(&start(true));
    while s.pending.is_some() {
        s = resolve_stack(&option(&s, P0, 1));
    }
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P0, &FOUNDATION_BREAKER).is_some());
}

// ----- Funnel-Web Recluse -----

#[test]
fn funnel_web_recluse_investigates_after_a_death() {
    for died in [true, false] {
        let s = Scenario::new()
            .creature_died_this_turn(died)
            .hand(P0, &[FUNNEL_WEB_RECLUSE])
            .mana(P0, ManaType::Green, 5)
            .build();
        let s = resolve_top(&cast(&s, P0, &FUNNEL_WEB_RECLUSE, vec![], pool()));
        assert_eq!(s.stack.len(), usize::from(died));
        let s = resolve_stack(&s);
        assert_eq!(tokens_named(&s, P0, "Clue Token").len(), usize::from(died));
        assert!(s.has_keyword(bf(&s, P0, &FUNNEL_WEB_RECLUSE), Keyword::Reach));
    }
}

// ----- Gaea's Will -----

/// Suspended for {G}, then cast at the last counter: that turn your
/// graveyard is yours to play from, and nothing of yours reaches it.
#[test]
fn gaeas_will_opens_your_graveyard_for_a_turn() {
    let s = Scenario::new()
        .hand(P0, &[GAEAS_WILL])
        .battlefield(P0, &[MOUNTAIN, GRIZZLY_BEARS])
        .permanent(P0, token(&token_ids::SQUIRREL).unwrap())
        .graveyard(P0, &[LIGHTNING_BOLT, FOREST, SHOCK])
        .graveyard(P1, &[ISLAND])
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .mana(P0, ManaType::Green, 1)
        .build();
    let will = s.find_in_hand(P0, &GAEAS_WILL).unwrap();
    // No mana cost: it can't be cast.
    assert!(cast_from(&s, P0, will, vec![], pool()).is_err());
    assert_eq!(s.characteristics(will).unwrap().colors, vec![Color::Green]);
    let suspend = GameAction::suspend(P0, will).payment(pool()).build();
    let mut s = act(&s, suspend);
    let time = CounterKind::time();
    assert_eq!(count_of(&s, exiled(&s, &GAEAS_WILL), &time), 4);
    for _ in 0..4 {
        let turn = s.turn.number;
        s = advance_until(&s, |s| {
            s.turn.number > turn && s.turn.active_player == P0 && !s.stack.is_empty()
        });
        s = resolve_stack(&s);
    }
    let will = exiled(&s, &GAEAS_WILL);
    let s = resolve_top(&cast_from(&s, P0, will, vec![], free()).unwrap());
    // Itself too is exiled as it finishes resolving.
    assert!(s.find_in_graveyard(P0, &GAEAS_WILL).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = act(&s, GameAction::play_land(P0, forest).build());
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let red = Payment::tap(&[bf(&s, P0, &MOUNTAIN)]);
    let s = cast_from(&s, P0, bolt, vec![obj(bears)], red).unwrap();
    let s = resolve_top(&s);
    exiled(&s, &LIGHTNING_BOLT);
    exiled(&s, &GRIZZLY_BEARS);
    // Your graveyard only, and this turn only.
    let theirs = s.find_in_graveyard(P1, &ISLAND).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, theirs).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 2 && s.turn.step == Step::PrecombatMain
    });
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let red = Payment::tap(&[bf(&s, P0, &MOUNTAIN)]);
    assert!(cast_from(&s, P0, shock, vec![Target::Player(P1)], red).is_err());
}

// ----- Glimmer Bairn -----

#[test]
fn glimmer_bairn_eats_only_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[GLIMMER_BAIRN, GRIZZLY_BEARS])
        .permanent(P0, token(&token_ids::FOOD).unwrap())
        .permanent(P1, token(&token_ids::FOOD).unwrap())
        .build();
    let bairn = bf(&s, P0, &GLIMMER_BAIRN);
    let i = ability_index(&s, bairn, "+2/+2");
    let mine = tokens_named(&s, P0, "Food Token")[0];
    let theirs = tokens_named(&s, P1, "Food Token")[0];
    for refused in [bf(&s, P0, &GRIZZLY_BEARS), theirs] {
        assert!(activate(&s, P0, bairn, i, vec![], sacrificing(refused)).is_err());
    }
    let s = resolve_top(&activate(&s, P0, bairn, i, vec![], sacrificing(mine)).unwrap());
    assert_eq!(pt(&s, bairn), (3, 4));
}

// ----- Glinting Creeper -----

#[test]
fn glinting_creeper_gets_two_counters_per_color() {
    let s = Scenario::new()
        .hand(P0, &[GLINTING_CREEPER])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &GLINTING_CREEPER, vec![], pool()));
    assert_eq!(count_of(&s, bf(&s, P0, &GLINTING_CREEPER), &PLUS), 6);
}

#[test]
fn glinting_creeper_slips_past_small_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GLINTING_CREEPER])
        .counters(P0, &GLINTING_CREEPER, PLUS, 2)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let creeper = bf(&s, P0, &GLINTING_CREEPER);
    let s = to_declare_attackers(&s);
    let s = to_declare_blockers(&attack(&s, P0, &[creeper], P1));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(try_declare_blocks(&s, P1, &[(bears, creeper)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, creeper)]).is_ok());
}

// ----- Herd Baloth and Scurry Oak -----

/// Two counters at once are one trigger, and the token is optional.
#[test]
fn herd_baloth_may_make_a_beast() {
    let s = Scenario::new()
        .battlefield(P0, &[HERD_BALOTH, GRIZZLY_BEARS])
        .hand(P0, &[BANNERHIDE_KRUSHOK])
        .mana(P0, ManaType::Green, 2)
        .build();
    let card = s.find_in_hand(P0, &BANNERHIDE_KRUSHOK).unwrap();
    let i = ability_index(&s, card, "Reinforce");
    let reinforce =
        |on: ObjectId| resolve_top(&activate(&s, P0, card, i, vec![obj(on)], pool()).unwrap());
    assert!(reinforce(bf(&s, P0, &GRIZZLY_BEARS)).stack.is_empty());
    let t = reinforce(bf(&s, P0, &HERD_BALOTH));
    assert_eq!(t.stack.len(), 1);
    let t = resolve_top(&t);
    let yes = option(&t, P0, 1);
    let beasts = tokens_named(&yes, P0, "Beast Token");
    assert_eq!(beasts.len(), 1);
    assert_eq!(pt(&yes, beasts[0]), (4, 4));
    let no = option(&t, P0, 0);
    assert!(tokens_named(&no, P0, "Beast Token").is_empty());
}

/// Evolve compares again on resolution, so the second of two creatures does
/// nothing (its ruling); each counter may make a Squirrel, which is too
/// small to evolve it.
#[test]
fn scurry_oak_evolves_into_squirrels() {
    let s = Scenario::new()
        .battlefield(P0, &[SCURRY_OAK])
        .hand(P0, &[GRIZZLY_BEARS, SQUIRREL_SOVEREIGN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let oak = bf(&s, P0, &SCURRY_OAK);
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], pool()));
    let s = resolve_top(&s);
    assert_eq!(pt(&s, oak), (2, 3));
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(squirrels(&s, P0).len(), 1);
    assert!(s.stack.is_empty());
    // A 2/2 isn't greater than a 2/3.
    let s = resolve_top(&cast(&s, P0, &SQUIRREL_SOVEREIGN, vec![], pool()));
    assert!(s.stack.is_empty());
    assert_eq!(count_of(&s, oak, &PLUS), 1);
}

// ----- Ignoble Hierarch -----

#[test]
fn ignoble_hierarch_taps_for_jund_and_exalts() {
    let s = Scenario::new()
        .battlefield(P0, &[IGNOBLE_HIERARCH, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let hierarch = bf(&s, P0, &IGNOBLE_HIERARCH);
    let i = s
        .abilities_of(hierarch)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let tap = |mana| activate_for_mana(&s, P0, hierarch, i, Payment::default(), mana);
    for mana in [ManaType::Black, ManaType::Red, ManaType::Green] {
        assert_eq!(tap(mana).unwrap().player(P0).mana_pool.get(mana), 1);
    }
    assert!(tap(ManaType::White).is_err());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let alone = resolve_stack(&attack(&s, P0, &[bears], P1));
    assert_eq!(pt(&alone, bears), (3, 3));
    let together = attack(&s, P0, &[bears, bf(&s, P0, &HILL_GIANT)], P1);
    assert!(together.stack.is_empty());
}

// ----- Jade Avenger -----

#[test]
fn jade_avenger_has_bushido_two() {
    let s = Scenario::new()
        .battlefield(P0, &[JADE_AVENGER])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let avenger = bf(&s, P0, &JADE_AVENGER);
    let s = fight_in_combat(&s, avenger, bf(&s, P1, &HILL_GIANT));
    assert_eq!(pt(&s, avenger), (4, 4));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

// ----- Jewel-Eyed Cobra -----

#[test]
fn jewel_eyed_cobra_kills_and_leaves_a_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[JEWEL_EYED_COBRA])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let s = fight_in_combat(&s, bf(&s, P0, &JEWEL_EYED_COBRA), bf(&s, P1, &SERRA_ANGEL));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &JEWEL_EYED_COBRA).is_some());
    assert_eq!(tokens_named(&s, P0, "Treasure Token").len(), 1);
}

// ----- Orchard Strider -----

#[test]
fn orchard_strider_brings_food_or_a_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[ORCHARD_STRIDER])
        .library(P0, &[GRIZZLY_BEARS, STOMPING_GROUND, ISLAND])
        .mana(P0, ManaType::Green, 6)
        .build();
    let cast_it = resolve_stack(&cast(&s, P0, &ORCHARD_STRIDER, vec![], pool()));
    assert_eq!(tokens_named(&cast_it, P0, "Food Token").len(), 2);
    let s = resolve_top(&cycle(&s, P0, &ORCHARD_STRIDER));
    let nonbasic = GameAction::ChooseObjects {
        player: P0,
        objects: vec![find_in_library(&s, P0, &STOMPING_GROUND).unwrap()],
    };
    assert!(apply(&s, nonbasic, &ApplyFlags::NONE).is_err());
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert_eq!(names(&s, &s.player(P0).hand), ["Island"]);
}

// ----- Rift Sower -----

#[test]
fn rift_sower_comes_in_from_suspend_with_haste() {
    let s = Scenario::new()
        .hand(P0, &[RIFT_SOWER])
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_hand(P0, &RIFT_SOWER).unwrap();
    let suspend = GameAction::suspend(P0, card).payment(pool()).build();
    let mut s = act(&s, suspend);
    assert_eq!(
        count_of(&s, exiled(&s, &RIFT_SOWER), &CounterKind::time()),
        2
    );
    for _ in 0..2 {
        let turn = s.turn.number;
        s = advance_until(&s, |s| {
            s.turn.number > turn && s.turn.active_player == P0 && !s.stack.is_empty()
        });
        s = resolve_stack(&s);
    }
    let card = exiled(&s, &RIFT_SOWER);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    let sower = bf(&s, P0, &RIFT_SOWER);
    let i = s
        .abilities_of(sower)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    // Haste lets it tap at once.
    let s = activate_for_mana(&s, P0, sower, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

// ----- Sanctum Weaver -----

/// It's an enchantment itself, and all the mana is one color.
#[test]
fn sanctum_weaver_counts_your_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[SANCTUM_WEAVER, SYLVAN_ANTHEM, FOREST])
        .battlefield(P1, &[FAE_OFFERING])
        .build();
    let weaver = bf(&s, P0, &SANCTUM_WEAVER);
    let s = activate_for_mana(&s, P0, weaver, 0, Payment::default(), ManaType::White).unwrap();
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 2);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

// ----- Smell Fear -----

fn smelling_fear() -> GameState {
    Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, PLUS, 1)
        .hand(P0, &[SMELL_FEAR])
        .hand(P1, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Red, 2)
        .build()
}

/// It proliferates first: the 3/3 Bears fight as a 4/4.
#[test]
fn smell_fear_proliferates_then_fights() {
    let s = smelling_fear();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    assert!(try_cast(&s, P0, &SMELL_FEAR, vec![], pool()).is_err());
    assert!(try_cast(&s, P0, &SMELL_FEAR, vec![obj(giant)], pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &SMELL_FEAR,
        vec![obj(bears), obj(giant)],
        pool(),
    ));
    let s = choose_targets(&s, P0, vec![obj(bears)]);
    assert_eq!(pt(&s, bears), (4, 4));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.object(bears).unwrap().damage, 3);
}

/// Its rulings: without a second target, or with one target gone, it still
/// proliferates; with every target gone it does nothing.
#[test]
fn smell_fear_without_a_fight() {
    let s = smelling_fear();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let mine = bf(&s, P0, &HILL_GIANT);
    let alone = resolve_top(&cast(&s, P0, &SMELL_FEAR, vec![obj(bears)], pool()));
    let alone = choose_targets(&alone, P0, vec![obj(bears)]);
    assert_eq!(pt(&alone, bears), (4, 4));
    assert_eq!(alone.object(bears).unwrap().damage, 0);
    // The creature you don't control is killed in response.
    let shock_twice = |s: &GameState, at: ObjectId| {
        let s = act(s, GameAction::pass(P0));
        let s = cast(&s, P1, &SHOCK, vec![obj(at)], pool());
        let s = cast(&s, P1, &SHOCK, vec![obj(at)], pool());
        resolve_top(&resolve_top(&s))
    };
    let t = cast(&s, P0, &SMELL_FEAR, vec![obj(bears), obj(giant)], pool());
    let t = resolve_top(&shock_twice(&t, giant));
    let t = choose_targets(&t, P0, vec![obj(bears)]);
    assert_eq!(pt(&t, bears), (4, 4));
    assert_eq!(t.object(bears).unwrap().damage, 0);
    // Its only target gone, it doesn't resolve.
    let t = cast(&s, P0, &SMELL_FEAR, vec![obj(mine)], pool());
    let t = resolve_top(&shock_twice(&t, mine));
    assert_eq!(t.pending, None);
    assert_eq!(pt(&t, bears), (3, 3));
}

// ----- Squirrel Sanctuary -----

#[test]
fn squirrel_sanctuary_makes_a_squirrel() {
    let s = Scenario::new()
        .hand(P0, &[SQUIRREL_SANCTUARY])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_stack(&cast(&s, P0, &SQUIRREL_SANCTUARY, vec![], pool()));
    assert_eq!(squirrels(&s, P0).len(), 1);
}

#[test]
fn squirrel_sanctuary_returns_for_one_when_a_nontoken_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SQUIRREL_SANCTUARY, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, MOUNTAIN])
        .permanent(P0, token(&token_ids::SQUIRREL).unwrap())
        .hand(P0, &[SHOCK, CRACK_OPEN])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 4)
        .build();
    let shock = |at: ObjectId| resolve_top(&cast(&s, P0, &SHOCK, vec![obj(at)], pool()));
    // Neither a token nor an opponent's creature.
    assert!(shock(squirrels(&s, P0)[0]).stack.is_empty());
    assert!(shock(bf(&s, P1, &GRIZZLY_BEARS)).stack.is_empty());
    let t = resolve_top(&shock(bf(&s, P0, &GRIZZLY_BEARS)));
    assert!(t.pending.is_some());
    let paid = pay(&t, P0, Some(pool()));
    assert!(paid.find_in_hand(P0, &SQUIRREL_SANCTUARY).is_some());
    let declined = pay(&t, P0, None);
    assert!(
        declined
            .find_on_battlefield(P0, &SQUIRREL_SANCTUARY)
            .is_some()
    );
}

/// Its ruling: it doesn't come back from the graveyard.
#[test]
fn squirrel_sanctuary_destroyed_in_response_stays_in_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[SQUIRREL_SANCTUARY, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, DISENCHANT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let sanctuary = bf(&s, P0, &SQUIRREL_SANCTUARY);
    let s = resolve_top(&cast(&s, P0, &SHOCK, vec![obj(bears)], pool()));
    let s = resolve_top(&cast(&s, P0, &DISENCHANT, vec![obj(sanctuary)], pool()));
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = pay(&s, P0, Some(pool()));
    }
    assert!(s.find_in_hand(P0, &SQUIRREL_SANCTUARY).is_none());
    assert!(s.find_in_graveyard(P0, &SQUIRREL_SANCTUARY).is_some());
}

// ----- Squirrel Sovereign and Sylvan Anthem -----

#[test]
fn squirrel_sovereign_leads_the_others() {
    let s = Scenario::new()
        .battlefield(P0, &[SQUIRREL_SOVEREIGN, GRIZZLY_BEARS])
        .permanent(P0, token(&token_ids::SQUIRREL).unwrap())
        .permanent(P1, token(&token_ids::SQUIRREL).unwrap())
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &SQUIRREL_SOVEREIGN)), (2, 2));
    assert_eq!(pt(&s, squirrels(&s, P0)[0]), (2, 2));
    assert_eq!(pt(&s, squirrels(&s, P1)[0]), (1, 1));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
}

#[test]
fn sylvan_anthem_is_for_green_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SYLVAN_ANTHEM, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 4)
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &HILL_GIANT)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
    let red = resolve_top(&cast(&s, P0, &HILL_GIANT, vec![], pool()));
    assert!(red.stack.is_empty());
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], pool()));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (3, 3));
    let s = resolve_top(&s);
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert_eq!(names(&s, &s.player(P0).library), ["Forest", "Island"]);
}

// ----- Terramorph -----

#[test]
fn terramorph_rebounds_for_a_second_land() {
    let s = Scenario::new()
        .hand(P0, &[TERRAMORPH])
        .library(P0, &[FOREST, STOMPING_GROUND, ISLAND, SHOCK, SHOCK])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &TERRAMORPH, vec![], pool()));
    let nonbasic = GameAction::ChooseObjects {
        player: P0,
        objects: vec![find_in_library(&s, P0, &STOMPING_GROUND).unwrap()],
    };
    assert!(apply(&s, nonbasic, &ApplyFlags::NONE).is_err());
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let forest = bf(&s, P0, &FOREST);
    assert!(!s.object(forest).unwrap().tapped);
    assert!(shuffled(&s, P0));
    exiled(&s, &TERRAMORPH);
    let s = resolve_top(&to_upkeep_trigger(&s));
    let card = exiled(&s, &TERRAMORPH);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
    // Cast from exile, it goes to the graveyard.
    assert!(s.find_in_graveyard(P0, &TERRAMORPH).is_some());
}

// ----- Timeless Witness -----

#[test]
fn timeless_witness_returns_any_card_and_eternalizes() {
    let s = Scenario::new()
        .hand(P0, &[TIMELESS_WITNESS])
        .graveyard(P0, &[FOREST])
        .graveyard(P1, &[SHOCK])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &TIMELESS_WITNESS, vec![], pool()));
    let theirs = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(s.find_in_graveyard(P1, &SHOCK).unwrap())],
    };
    assert!(apply(&s, theirs, &ApplyFlags::NONE).is_err());
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(forest)]));
    assert!(s.find_in_hand(P0, &FOREST).is_some());

    let s = Scenario::new()
        .graveyard(P0, &[TIMELESS_WITNESS, FOREST])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = activate_from_graveyard(&s, P0, &TIMELESS_WITNESS, "Eternalize", pool());
    exiled(&s, &TIMELESS_WITNESS);
    let t = tokens_named(&s, P0, "Timeless Witness")[0];
    assert_eq!(pt(&s, t), (4, 4));
    let c = s.characteristics(t).unwrap();
    assert_eq!(c.colors, vec![Color::Black]);
    for kind in ["Zombie", "Human", "Shaman"] {
        assert!(c.has_subtype(kind), "{kind}");
    }
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(forest)]));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Tireless Provisioner -----

#[test]
fn tireless_provisioner_makes_food_or_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[TIRELESS_PROVISIONER])
        .hand(P0, &[FOREST])
        .build();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    for (choice, name) in ["Food Token", "Treasure Token"].into_iter().enumerate() {
        let s = option(&s, P0, choice);
        assert_eq!(tokens_named(&s, P0, name).len(), 1);
        assert_eq!(s.permanents().filter(|o| o.card.is_token).count(), 1);
    }
}

// ----- Urban Daggertooth -----

#[test]
fn urban_daggertooth_proliferates_when_hurt() {
    let s = Scenario::new()
        .battlefield(P0, &[URBAN_DAGGERTOOTH, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, PLUS, 1)
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let dino = bf(&s, P0, &URBAN_DAGGERTOOTH);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(dino, Keyword::Vigilance));
    let s = resolve_top(&cast(&s, P0, &SHOCK, vec![obj(dino)], pool()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    // Any number: none, too.
    assert_eq!(count_of(&choose_targets(&s, P0, vec![]), bears, &PLUS), 1);
    let s = choose_targets(&s, P0, vec![obj(bears)]);
    assert_eq!(count_of(&s, bears, &PLUS), 2);
}

/// Its ruling: lethal damage kills it before the counter could save it.
#[test]
fn urban_daggertooth_with_a_counter_still_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[URBAN_DAGGERTOOTH])
        .counters(P0, &URBAN_DAGGERTOOTH, PLUS, 1)
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let dino = vec![obj(bf(&s, P0, &URBAN_DAGGERTOOTH))];
    let s = cast(&s, P0, &LIGHTNING_BOLT, dino.clone(), pool());
    let s = cast(&s, P0, &SHOCK, dino, pool());
    let s = resolve_top(&s);
    // The Shock's trigger waits above the Bolt; let it do nothing.
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![]);
    }
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &URBAN_DAGGERTOOTH).is_some());
    assert_eq!(s.stack.len(), 1, "it still triggers");
}

// ----- Wren's Run Hydra -----

#[test]
fn wrens_run_hydra_is_x_either_way() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[WRENS_RUN_HYDRA])
        .mana(P0, ManaType::Green, 5)
        .build();
    let entered = resolve_top(&cast_x(&s, P0, &WRENS_RUN_HYDRA, vec![], 4, pool()));
    let hydra = bf(&entered, P0, &WRENS_RUN_HYDRA);
    assert_eq!(pt(&entered, hydra), (4, 4));
    assert!(entered.has_keyword(hydra, Keyword::Reach));
    let zero = resolve_top(&cast_x(&s, P0, &WRENS_RUN_HYDRA, vec![], 0, pool()));
    assert!(zero.find_in_graveyard(P0, &WRENS_RUN_HYDRA).is_some());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &WRENS_RUN_HYDRA).unwrap();
    let i = ability_index(&s, card, "Reinforce");
    let reinforce = |x: u32| activate_x(&s, P0, card, i, vec![obj(bears)], pool(), x);
    assert!(reinforce(4).is_err());
    let s = resolve_top(&reinforce(3).unwrap());
    assert_eq!(count_of(&s, bears, &PLUS), 3);
    assert!(s.find_in_graveyard(P0, &WRENS_RUN_HYDRA).is_some());
}

// ----- Verdant Command -----

/// Casts it from P0's hand for the two `modes`, whose targets these are.
fn verdant(
    s: &GameState,
    modes: [usize; 2],
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &VERDANT_COMMAND).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .modes(modes.to_vec())
            .targets(targets)
            .payment(pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Two tapped Squirrels for one player, 3 life for the other.
#[test]
fn verdant_command_makes_tapped_squirrels_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[VERDANT_COMMAND])
        .mana(P0, ManaType::Green, 2)
        .build();
    let targets = vec![Target::Player(P1), Target::Player(P0)];
    let s = resolve_top(&verdant(&s, [0, 3], targets).unwrap());
    let made = squirrels(&s, P1);
    assert_eq!(made.len(), 2);
    assert!(made.iter().all(|id| s.object(*id).unwrap().tapped));
    assert!(squirrels(&s, P0).is_empty());
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 20));
}

/// It counters a planeswalker's loyalty ability (the loyalty stays paid)
/// and exiles a card from either graveyard.
#[test]
fn verdant_command_counters_a_loyalty_ability_and_exiles_a_card() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[JACE_BELEREN])
        .graveyard(P1, &[SHOCK])
        .library(P0, &[FOREST; 3])
        .library(P1, &[FOREST; 3])
        .hand(P0, &[VERDANT_COMMAND])
        .mana(P0, ManaType::Green, 2)
        .build();
    let jace = s.find_on_battlefield(P1, &JACE_BELEREN).unwrap();
    let before = count_of(&s, jace, &CounterKind::Loyalty);
    let s = activate(&s, P1, jace, 0, vec![], Payment::default()).unwrap();
    let ability = s.stack[0].ability_id.unwrap();
    let s = act(&s, GameAction::pass(P1));
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let s = resolve_top(&verdant(&s, [1, 2], vec![obj(ability), obj(shock)]).unwrap());
    assert!(s.stack.is_empty(), "countered");
    assert!(s.player(P0).hand.is_empty() && s.player(P1).hand.is_empty());
    assert_eq!(count_of(&s, jace, &CounterKind::Loyalty), before + 2);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_none());
    assert_eq!(s.exile.len(), 1);
}

/// Another permanent's activated ability isn't a loyalty ability.
#[test]
fn verdant_command_doesnt_counter_other_abilities() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[PRODIGAL_PYROMANCER])
        .hand(P0, &[VERDANT_COMMAND])
        .mana(P0, ManaType::Green, 2)
        .build();
    let pinger = s.find_on_battlefield(P1, &PRODIGAL_PYROMANCER).unwrap();
    let s = activate(
        &s,
        P1,
        pinger,
        0,
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    let ability = s.stack[0].ability_id.unwrap();
    let s = act(&s, GameAction::pass(P1));
    let targets = vec![obj(ability), Target::Player(P0)];
    assert!(verdant(&s, [1, 3], targets).is_err());
}

// ----- Chatterfang, Squirrel General -----

/// Chatterfang: "those tokens plus that many Squirrels", any kind of token,
/// created by any player's effect, but only under your control.
#[test]
fn chatterfang_adds_a_squirrel_for_each_token() {
    let s = Scenario::new()
        .hand(P0, &[DRAGON_FODDER, CRACK_OPEN])
        .hand(P1, &[RAISE_THE_ALARM])
        .battlefield(P0, &[CHATTERFANG_SQUIRREL_GENERAL])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &DRAGON_FODDER, vec![], pool()));
    assert_eq!(tokens_named(&s, P0, "Goblin Token").len(), 2);
    assert_eq!(squirrels(&s, P0).len(), 2);
    assert_eq!(pt(&s, squirrels(&s, P0)[0]), (1, 1));

    // A Treasure too.
    let more = Scenario::new()
        .hand(P0, &[CRACK_OPEN])
        .battlefield(P0, &[CHATTERFANG_SQUIRREL_GENERAL])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Green, 3)
        .build();
    let ring = obj(bf(&more, P1, &SOL_RING));
    let more = resolve_top(&cast(&more, P0, &CRACK_OPEN, vec![ring], pool()));
    assert_eq!(tokens_named(&more, P0, "Treasure Token").len(), 1);
    assert_eq!(squirrels(&more, P0).len(), 1);

    // Not the opponent's Soldiers.
    let s = act(&s, GameAction::PassPriority { player: P0 });
    let s = resolve_top(&cast(&s, P1, &RAISE_THE_ALARM, vec![], pool()));
    assert_eq!(tokens_named(&s, P1, "Soldier Token").len(), 2);
    assert_eq!(squirrels(&s, P0).len() + squirrels(&s, P1).len(), 2);
}

/// "{B}, Sacrifice X Squirrels: Target creature gets +X/-X until end of
/// turn": Chatterfang is a Squirrel, and X may be 0.
#[test]
fn chatterfang_sacrifices_squirrels() {
    let s = Scenario::new()
        .hand(P0, &[DRAGON_FODDER])
        .battlefield(P0, &[CHATTERFANG_SQUIRREL_GENERAL])
        .battlefield(P1, &[CRAW_WURM])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let red = Payment::from_pool();
    let s = resolve_top(&cast(&s, P0, &DRAGON_FODDER, vec![], red));
    let general = bf(&s, P0, &CHATTERFANG_SQUIRREL_GENERAL);
    let wurm = bf(&s, P1, &CRAW_WURM);
    let i = ability_index(&s, general, "Sacrifice X Squirrels");
    let eat = |what: Vec<ObjectId>| {
        let payment = Payment {
            additional: what.iter().map(|o| AdditionalCost::Sacrifice(*o)).collect(),
            ..pool()
        };
        activate_x(
            &s,
            P0,
            general,
            i,
            vec![obj(wurm)],
            payment,
            what.len() as u32,
        )
    };
    let goblin = tokens_named(&s, P0, "Goblin Token")[0];
    assert!(eat(vec![goblin]).is_err(), "Squirrels only");
    assert_eq!(pt(&resolve_top(&eat(vec![]).unwrap()), wurm), (6, 4));
    let mut all = squirrels(&s, P0);
    all.push(general);
    let done = resolve_top(&eat(all).unwrap());
    assert_eq!(pt(&done, wurm), (9, 1));
    assert!(squirrels(&done, P0).is_empty());
    assert!(
        done.find_in_graveyard(P0, &CHATTERFANG_SQUIRREL_GENERAL)
            .is_some()
    );
}

/// Forestwalk: unblockable while the defending player controls a Forest.
#[test]
fn chatterfang_has_forestwalk() {
    for (land, blocks) in [(FOREST, false), (ISLAND, true)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[CHATTERFANG_SQUIRREL_GENERAL])
            .battlefield(P1, &[land, GRIZZLY_BEARS])
            .build();
        let general = bf(&s, P0, &CHATTERFANG_SQUIRREL_GENERAL);
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = to_declare_blockers(&attack(&s, P0, &[general], P1));
        assert_eq!(
            try_declare_blocks(&s, P1, &[(bears, general)]).is_ok(),
            blocks
        );
    }
}

// ----- Thrasta, Tempest's Roar -----

/// {3} less for each other spell cast this turn, whoever cast it; hexproof
/// the turn it enters.
#[test]
fn thrasta_costs_less_for_each_other_spell_and_has_hexproof_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, THRASTA_TEMPESTS_ROAR])
        .hand(P1, &[SHOCK, SHOCK])
        .battlefield(P1, &[MOUNTAIN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 5)
        .mana(P1, ManaType::Red, 1)
        .build();
    let face = |p: PlayerId| vec![Target::Player(p)];
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, face(P1), pool()));
    let s = act(
        &cast(&s, P0, &LIGHTNING_BOLT, face(P1), pool()),
        GameAction::pass(P0),
    );
    // Theirs counts too: three spells, {9} less, {1}{G}{G}.
    assert!(try_cast(&s, P0, &THRASTA_TEMPESTS_ROAR, vec![], pool()).is_err());
    let s = resolve_stack(&cast(&s, P1, &SHOCK, face(P0), pool()));
    let left = s.player(P0).mana_pool.total();
    let s = resolve_top(&cast(&s, P0, &THRASTA_TEMPESTS_ROAR, vec![], pool()));
    assert_eq!(left - s.player(P0).mana_pool.total(), 3);
    let thrasta = bf(&s, P0, &THRASTA_TEMPESTS_ROAR);
    for k in [
        Keyword::Trample,
        Keyword::Haste,
        Keyword::TrampleOverPlaneswalkers,
        Keyword::Hexproof,
    ] {
        assert!(s.has_keyword(thrasta, k), "{k:?}");
    }
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.has_keyword(thrasta, Keyword::Hexproof));
}

/// Ruling: attacking a planeswalker with three loyalty counters and blocked by
/// a 3/3, it may assign 3 to the creature, 3 to the planeswalker and 1 to
/// the player.
#[test]
fn thrasta_tramples_over_a_blocker_and_a_planeswalker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THRASTA_TEMPESTS_ROAR])
        .battlefield(P1, &[HILL_GIANT, LILIANA_OF_THE_VEIL])
        .build();
    let thrasta = bf(&s, P0, &THRASTA_TEMPESTS_ROAR);
    let giant = bf(&s, P1, &HILL_GIANT);
    let walker = bf(&s, P1, &LILIANA_OF_THE_VEIL);
    let loyalty = s.object(walker).unwrap().counter(&CounterKind::Loyalty);
    let declaration = vec![AttackDeclaration {
        attacker: thrasta,
        target: AttackTarget::Planeswalker(walker),
    }];
    let s = act(&s, GameAction::declare_attackers(P0, declaration).build());
    let s = block(&to_declare_blockers_of(&s), P1, giant, thrasta);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::AssignCombatDamage { .. }))
    });
    let assign = |giant_gets: u32, walker_gets: u32, player_gets: u32| {
        let assignment = [
            (Target::Object(giant), giant_gets),
            (Target::Object(walker), walker_gets),
            (Target::Player(P1), player_gets),
        ]
        .map(|(target, amount)| DamageAssignment { target, amount })
        .to_vec();
        apply(
            &s,
            GameAction::AssignCombatDamage {
                player: P0,
                assignment,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(assign(3, loyalty - 1, 5 - loyalty).is_err());
    assert!(assign(2, loyalty, 5 - loyalty).is_err());
    let s = assign(3, loyalty, 4 - loyalty).unwrap();
    assert_eq!(s.player(P1).life, 20 - (4 - loyalty) as i32);
    assert!(s.object(walker).is_none() && s.object(giant).is_none());
}

fn to_declare_blockers_of(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

/// Rule 122.6: a permanent that enters with counters has them put on it.
#[test]
fn herd_baloth_triggers_for_counters_it_enters_with() {
    let blessing = CardDefinition::enchantment(OracleId::new("test-blessing"), "Blessing", "{0}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::creature().you_control(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
            condition: None,
        }));
    let cast_with = |sc: Scenario| {
        let s = plenty(sc, P0).hand(P0, &[HERD_BALOTH]).build();
        play(&s, P0, &HERD_BALOTH, vec![])
    };
    assert!(cast_with(Scenario::new()).stack.is_empty());
    let s = cast_with(Scenario::new().permanent(P0, blessing));
    assert_eq!(pt(&s, bf(&s, P0, &HERD_BALOTH)), (6, 6));
    assert_eq!(s.stack.len(), 1, "once for both counters");
}

/// Blessed Respite: a player with an empty graveyard still shuffles their
/// library (ruling), and the caster doesn't.
#[test]
fn blessed_respite_on_an_empty_graveyard_shuffles_that_players_library() {
    let s = Scenario::new()
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .hand(P0, &[BLESSED_RESPITE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let them = vec![Target::Player(P1)];
    let s = resolve_top(&cast(&s, P0, &BLESSED_RESPITE, them, pool()));
    assert!(shuffled(&s, P1));
    assert!(!shuffled(&s, P0));
}

/// Chatterfang: tokens an opponent's spell creates under your control count,
/// and what the effect says of the tokens (tapped, attacking) is true of the
/// Squirrels too (rulings).
#[test]
fn chatterfang_adds_to_tokens_others_create_for_you_and_to_attacking_ones() {
    let s = Scenario::new()
        .battlefield(P0, &[CHATTERFANG_SQUIRREL_GENERAL])
        .hand(P0, &[DRAGON_FODDER])
        .hand(P1, &[SWAN_SONG])
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Blue, 1)
        .build();
    let s = cast(&s, P0, &DRAGON_FODDER, vec![], pool());
    let fodder = vec![obj(s.stack[0].source_object())];
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(&s, P1, &SWAN_SONG, fodder, pool()));
    assert_eq!(tokens_named(&s, P0, "Bird Token").len(), 1);
    assert_eq!(squirrels(&s, P0).len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[CHATTERFANG_SQUIRREL_GENERAL, HERO_OF_BLADEHOLD])
        .build();
    let hero = bf(&s, P0, &HERO_OF_BLADEHOLD);
    let s = resolve_stack(&attack(&to_declare_attackers(&s), P0, &[hero], P1));
    assert_eq!(tokens_named(&s, P0, "Soldier Token").len(), 2);
    assert_eq!(squirrels(&s, P0).len(), 2);
    for squirrel in squirrels(&s, P0) {
        let squirrel = s.object(squirrel).unwrap();
        assert!(squirrel.tapped && squirrel.is_attacking());
    }
}

/// Flourishing Strike entwined: each mode's target is its own, so both may be
/// the same creature.
#[test]
fn flourishing_strike_entwined_on_one_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[FLOURISHING_STRIKE])
        .mana(P0, ManaType::Green, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let card = s.find_in_hand(P0, &FLOURISHING_STRIKE).unwrap();
    let both = GameAction::cast(P0, card)
        .modes(vec![0, 1])
        .targets(vec![obj(angel), obj(angel)])
        .payment(pool())
        .build();
    let s = resolve_top(&act(&s, both));
    assert_eq!(pt(&s, angel), (7, 7));
    assert_eq!(s.object(angel).unwrap().damage, 5);
}

/// Rule 113.7a: the loyalty ability of a planeswalker that left with its last
/// loyalty is still one.
#[test]
fn verdant_command_counters_the_last_ability_of_a_dead_planeswalker() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[GRIST_THE_HUNGER_TIDE])
        .counters(P1, &GRIST_THE_HUNGER_TIDE, CounterKind::Loyalty, 2)
        .hand(P0, &[VERDANT_COMMAND])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = use_ability(&s, P1, &GRIST_THE_HUNGER_TIDE, "−5", vec![]).unwrap();
    assert!(s.find_in_graveyard(P1, &GRIST_THE_HUNGER_TIDE).is_some());
    let ability = s.stack[0].ability_id.unwrap();
    let s = act(&s, GameAction::pass(P1));
    let targets = vec![obj(ability), Target::Player(P0)];
    let s = resolve_top(&verdant(&s, [1, 3], targets).unwrap());
    assert!(s.stack.is_empty(), "countered");
    assert_eq!(s.player(P0).life, 23);
}

/// Rule 122.6a: a counter it enters with is put on it.
#[test]
fn scurry_oak_entering_with_a_counter_makes_a_squirrel() {
    let gift = CardDefinition::enchantment(OracleId::new("test-gift"), "Gift", "{0}").with_ability(
        Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::creature().you_control(),
            counter: PLUS,
            count: Amount::Fixed(1),
            condition: None,
        }),
    );
    let s = Scenario::new()
        .permanent(P0, gift)
        .hand(P0, &[SCURRY_OAK])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &SCURRY_OAK, vec![], pool()));
    let oak = s.find_on_battlefield(P0, &SCURRY_OAK).unwrap();
    assert_eq!(count_of(&s, oak, &PLUS), 1);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(squirrels(&s, P0).len(), 1);
}
