//! Behaviour tests for the red Bloomburrow (BLB) cards, each checked
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn costing(name: &str, cost: &str) -> CardDefinition {
    CardDefinition::instant(OracleId::new(name), name, cost).spell(vec![], Effect::Sequence(vec![]))
}

fn cast_named(s: &GameState, player: PlayerId, name: &str) -> GameState {
    let card = s.find_in_hand_named(player, name).unwrap();
    cast_from(s, player, card, vec![], Payment::from_pool()).unwrap()
}

/// Hoarder's Overflow: "When this enchantment enters and whenever you
/// expend 4, put a stash counter on it. {1}{R}, Sacrifice this enchantment:
/// Discard your hand, then draw cards equal to the number of stash counters
/// on this enchantment."
#[test]
fn hoarders_overflow_stashes_on_entering_and_expending_4() {
    let s = Scenario::new()
        .hand(P0, &[HOARDERS_OVERFLOW, FOREST])
        .card_in_hand(P0, costing("Two", "{2}"))
        .mana(P0, ManaType::Red, 6)
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let overflow = s.find_in_hand(P0, &HOARDERS_OVERFLOW).unwrap();
    let s = resolve_top(&cast_from(&s, P0, overflow, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.stack.len(), 1, "its enters trigger");
    let s = resolve_top(&s);
    let overflow = s.find_on_battlefield(P0, &HOARDERS_OVERFLOW).unwrap();
    let stash = CounterKind::Named("stash".into());
    assert_eq!(s.object(overflow).unwrap().counter(&stash), 1);
    // {1}{R} then {2}: the fourth mana spent on spells this turn.
    let s = cast_named(&s, P0, "Two");
    assert_eq!(s.stack.len(), 2, "expend 4");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.object(overflow).unwrap().counter(&stash), 2);
    let index = ability_index(&s, overflow, "Sacrifice");
    let s = activate(&s, P0, overflow, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(
        s.player(P0).hand.len(),
        2,
        "the Forest discarded, two drawn"
    );
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Teapot Slinger: "Whenever you expend 4, this creature deals 2 damage to
/// each opponent."
#[test]
fn teapot_slinger_deals_2_damage_once_as_you_expend_4() {
    let s = Scenario::new()
        .battlefield(P0, &[TEAPOT_SLINGER])
        .card_in_hand(P0, costing("Four", "{4}"))
        .card_in_hand(P0, costing("One", "{1}"))
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = cast_named(&s, P0, "Four");
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 18);
    let s = cast_named(&s, P0, "One");
    assert_eq!(s.stack.len(), 1, "already expended 4 this turn");
}

/// Season of the Bold: "{P} — Create a tapped Treasure token. {P}{P}{P} —
/// Until the end of your next turn, whenever you cast a spell, Season of
/// the Bold deals 2 damage to up to one target creature."
#[test]
fn season_of_the_bold_treasures_and_a_delayed_damage_trigger() {
    let s = Scenario::new()
        .hand(P0, &[SEASON_OF_THE_BOLD])
        .card_in_hand(P0, costing("Spark", "{0}"))
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 5)
        .build();
    let season = s.find_in_hand(P0, &SEASON_OF_THE_BOLD).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, season)
            .payment(Payment::from_pool())
            .modes(vec![0, 0, 2])
            .build(),
    ));
    let treasures: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Treasure Token")
        .collect();
    assert_eq!(treasures.len(), 2, "{{P}} twice");
    assert!(treasures.iter().all(|t| s.object(*t).unwrap().tapped));
    assert_eq!(s.delayed_triggers.len(), 1);
    let s = cast_named(&s, P0, "Spark");
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some(), "2 damage");
}

/// Season of the Bold: "{P}{P} — Exile the top two cards of your library.
/// Until the end of your next turn, you may play them." Chosen twice, four
/// cards.
#[test]
fn season_of_the_bold_exiles_two_cards_per_choice() {
    let s = Scenario::new()
        .hand(P0, &[SEASON_OF_THE_BOLD])
        .library(P0, &[ISLAND, ISLAND, FOREST, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Red, 5)
        .build();
    let season = s.find_in_hand(P0, &SEASON_OF_THE_BOLD).unwrap();
    let err = apply(
        &s,
        GameAction::cast(P0, season)
            .payment(Payment::from_pool())
            .modes(vec![1, 1, 1])
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(err.is_err(), "six {{P}}");
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, season)
            .payment(Payment::from_pool())
            .modes(vec![1, 1])
            .build(),
    ));
    assert_eq!(s.exile.len(), 4);
    assert_eq!(s.player(P0).library.len(), 1);
    let forest = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Forest")
        .unwrap();
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(
        s.find_on_battlefield(P0, &FOREST).is_some(),
        "may play them"
    );
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn gift_to(p: PlayerId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Gift(p)],
        ..Payment::from_pool()
    }
}

fn counters_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .count()
}

/// Resolves everything on the stack.
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

/// Casts Giant Growth at one of P0's creatures (a spell P0 controls).
fn giant_growth(s: &GameState, target: ObjectId) -> GameState {
    cast(
        s,
        P0,
        &GIANT_GROWTH,
        vec![obj(target)],
        Payment::from_pool(),
    )
}

/// Agate Assault: "Choose one — • Agate Assault deals 4 damage to target
/// creature. If that creature would die this turn, exile it instead.
/// • Exile target artifact."
#[test]
fn agate_assault_damages_and_exiles_what_would_die() {
    let s = Scenario::new()
        .hand(P0, &[AGATE_ASSAULT])
        .battlefield(P1, &[SERRA_ANGEL, FOUNTAINPORT_BELL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bell = s.find_on_battlefield(P1, &FOUNTAINPORT_BELL).unwrap();
    let after = resolve_top(&cast_mode(
        &s,
        P0,
        &AGATE_ASSAULT,
        vec![obj(angel)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(after.find_in_graveyard(P1, &SERRA_ANGEL).is_none());
    exiled(&after, &SERRA_ANGEL);
    assert!(after.find_on_battlefield(P1, &FOUNTAINPORT_BELL).is_some());
    // The artifact mode exiles the artifact and can't target a creature.
    assert!(
        apply(
            &s,
            GameAction::cast(P0, s.find_in_hand(P0, &AGATE_ASSAULT).unwrap())
                .targets(vec![obj(angel)])
                .payment(Payment::from_pool())
                .mode(Some(1))
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err(),
        "mode two targets an artifact"
    );
    let after = resolve_top(&cast_mode(
        &s,
        P0,
        &AGATE_ASSAULT,
        vec![obj(bell)],
        Payment::from_pool(),
        Some(1),
    ));
    exiled(&after, &FOUNTAINPORT_BELL);
    assert!(after.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Alania's Pathmaker: "When this creature enters, exile the top card of
/// your library. Until the end of your next turn, you may play that card."
#[test]
fn alanias_pathmaker_exiles_the_top_card_to_play() {
    let s = Scenario::new()
        .hand(P0, &[ALANIAS_PATHMAKER])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ALANIAS_PATHMAKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let forest = exiled(&s, &FOREST);
    assert_eq!(s.exile.len(), 1);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Artist's Talent level 1: "Whenever you cast a noncreature spell, you may
/// discard a card. If you do, draw a card." A creature spell doesn't trigger.
#[test]
fn artists_talent_loots_on_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[ARTISTS_TALENT])
        .hand(P0, &[SHOCK, FOREST, BEAR_CUB])
        .library(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let looted = choose(&resolve_top(&s), P0, vec![forest]);
    assert!(looted.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(looted.find_in_graveyard(P0, &FOREST).is_some());
    let kept = choose(&resolve_top(&s), P0, vec![]);
    assert!(kept.find_in_hand(P0, &FOREST).is_some());
    assert!(kept.find_in_hand(P0, &MOUNTAIN).is_none());
    // A creature spell doesn't.
    let s = Scenario::new()
        .battlefield(P0, &[ARTISTS_TALENT])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "only the creature spell");
}

/// Artist's Talent level 2: "Noncreature spells you cast cost {1} less to
/// cast." (not at level 1; not creature spells)
#[test]
fn artists_talent_level_two_reduces_noncreature_spells() {
    for (level, ok) in [(1, false), (2, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[ARTISTS_TALENT])
            .class_level(P0, &ARTISTS_TALENT, level)
            .hand(P0, &[FLAME_LASH, GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        // Flame Lash costs {3}{R}: {2}{R} at level 2.
        let lash = try_cast(
            &s,
            P0,
            &FLAME_LASH,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        assert_eq!(lash.is_ok(), ok, "level {level}");
        // A creature spell keeps its cost: Grizzly Bears needs {1}{G}.
        let bears = try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        assert!(bears.is_err(), "level {level}: no green mana");
    }
}

/// Artist's Talent level 3: "If a source you control would deal noncombat
/// damage to an opponent or a permanent an opponent controls, it deals that
/// much damage plus 2 instead." Not to yourself, not combat damage.
#[test]
fn artists_talent_level_three_adds_two_to_noncombat_damage_to_opponents() {
    let s = Scenario::new()
        .battlefield(P0, &[ARTISTS_TALENT, SERRA_ANGEL])
        .class_level(P0, &ARTISTS_TALENT, 3)
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mine = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    // Shock's own cast trigger (level 1) asks about discarding: decline.
    let shock = |target: Target| {
        let cast = cast(&s, P0, &SHOCK, vec![target], Payment::from_pool());
        let declined = choose(&resolve_top(&cast), P0, vec![]);
        resolve_top(&declined)
    };
    assert_eq!(shock(Target::Player(P1)).player(P1).life, 20 - 4);
    let hit = shock(obj(theirs));
    assert!(
        hit.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "2 damage plus 2 kills a 4/4"
    );
    let own = shock(obj(mine));
    assert_eq!(own.object(mine).unwrap().damage, 2, "no bonus to my own");
    let own_player = shock(Target::Player(P0));
    assert_eq!(own_player.player(P0).life, 20 - 2, "nor to me");
}

/// Blacksmith's Talent: "When this Class enters, create a colorless
/// Equipment artifact token named Sword with 'Equipped creature gets +1/+1'
/// and equip {2}."
#[test]
fn blacksmiths_talent_makes_a_sword() {
    let s = Scenario::new()
        .hand(P0, &[BLACKSMITHS_TALENT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLACKSMITHS_TALENT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Sword"), 1);
}

/// Blacksmith's Talent level 2: "At the beginning of combat on your turn,
/// attach target Equipment you control to up to one target creature you
/// control."
#[test]
fn blacksmiths_talent_level_two_attaches_at_the_beginning_of_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[BLACKSMITHS_TALENT, BEAR_CUB])
        .class_level(P0, &BLACKSMITHS_TALENT, 2)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P0, cards::token(&cards::token_ids::SWORD).unwrap())
        .build();
    let sword = s.find_on_battlefield_named(P0, "Sword").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // Only a creature you control can be the second target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(sword), obj(theirs)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let attached = resolve_top(&choose_targets(&s, P0, vec![obj(sword), obj(bear)]));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(attached.object(sword).unwrap().attached_to, Some(bear));
    assert_eq!(attached.power(bear), Some(3));
    // "Up to one" creature: with none, nothing is attached.
    let none = resolve_top(&choose_targets(&s, P0, vec![obj(sword)]));
    assert_eq!(none.object(sword).unwrap().attached_to, None);
}

/// Blacksmith's Talent level 3: "During your turn, equipped creatures you
/// control have double strike and haste."
#[test]
fn blacksmiths_talent_level_three_gives_equipped_creatures_double_strike_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BLACKSMITHS_TALENT, BEAR_CUB, GRIZZLY_BEARS])
        .class_level(P0, &BLACKSMITHS_TALENT, 3)
        .permanent(P0, cards::token(&cards::token_ids::SWORD).unwrap())
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let sword = s.find_on_battlefield_named(P0, "Sword").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let other = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, sword, "Equip");
    assert!(!s.has_keyword(bear, Keyword::DoubleStrike), "not equipped");
    let s =
        resolve_top(&activate(&s, P0, sword, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert!(!s.has_keyword(other, Keyword::DoubleStrike), "not equipped");
    // On the opponent's turn it's an equipped creature without the keywords
    // (the level 2 trigger at the beginning of combat leaves it attached).
    let combat = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let s = resolve_top(&choose_targets(&combat, P0, vec![obj(sword)]));
    let theirs = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert_eq!(theirs.object(sword).unwrap().attached_to, Some(bear));
    assert!(!theirs.has_keyword(bear, Keyword::DoubleStrike));
    assert!(!theirs.has_keyword(bear, Keyword::Haste));
}

/// Blooming Blast: "Gift a Treasure. Blooming Blast deals 2 damage to target
/// creature. If the gift was promised, Blooming Blast also deals 3 damage
/// to that creature's controller."
#[test]
fn blooming_blast_hits_the_controller_when_gifted() {
    let s = Scenario::new()
        .hand(P0, &[BLOOMING_BLAST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &BLOOMING_BLAST,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(plain.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(plain.player(P1).life, 20);
    assert_eq!(named(&plain, P1, "Treasure Token"), 0);
    let gifted = resolve_top(&cast(
        &s,
        P0,
        &BLOOMING_BLAST,
        vec![obj(bears)],
        gift_to(P1),
    ));
    assert!(gifted.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(gifted.player(P1).life, 17);
    assert_eq!(gifted.player(P0).life, 20);
    assert_eq!(named(&gifted, P1, "Treasure Token"), 1);
}

/// Brambleguard Captain: "At the beginning of combat on your turn, target
/// creature you control gets +X/+0 until end of turn, where X is this
/// creature's power."
#[test]
fn brambleguard_captain_pumps_a_creature_by_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAMBLEGUARD_CAPTAIN, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(theirs)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature you control"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(2));
}

/// Brambleguard Captain with negative power gives +0/+0, not -N/+0 (rule
/// 107.1b; the card's ruling).
#[test]
fn brambleguard_captain_with_negative_power_gives_nothing() {
    let shrink =
        CardDefinition::enchantment(OracleId::new("Shrink"), "Shrink", "{0}").with_ability(
            Ability::anthem(ObjectFilter::creature().subtype("Soldier"), -4, 0),
        );
    let s = Scenario::new()
        .battlefield(P0, &[BRAMBLEGUARD_CAPTAIN, BEAR_CUB])
        .permanent(P0, shrink)
        .build();
    let captain = s.find_on_battlefield(P0, &BRAMBLEGUARD_CAPTAIN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(captain), Some(-2));
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert_eq!(s.power(bear), Some(2));
}

#[test]
fn brambleguard_captain_does_nothing_on_the_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BRAMBLEGUARD_CAPTAIN, BEAR_CUB])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Brazen Collector: "First strike. Whenever this creature attacks, add {R}.
/// Until end of turn, you don't lose this mana as steps and phases end."
#[test]
fn brazen_collector_adds_red_that_lasts_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAZEN_COLLECTOR])
        .step(Step::DeclareAttackers)
        .build();
    let collector = s.find_on_battlefield(P0, &BRAZEN_COLLECTOR).unwrap();
    assert!(s.has_keyword(collector, Keyword::FirstStrike));
    let s = resolve_top(&attack(&s, P0, &[collector], P1));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(
        s.player(P0).mana_pool.get(ManaType::Red),
        1,
        "not lost as steps end"
    );
}

/// Conduct Electricity: "Conduct Electricity deals 6 damage to target
/// creature and 2 damage to up to one target creature token."
#[test]
fn conduct_electricity_hits_a_creature_and_optionally_a_token() {
    let s = Scenario::new()
        .hand(P0, &[CONDUCT_ELECTRICITY])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .permanent(
            P1,
            CardDefinition::creature_token("Rabbit", &[Color::White], &["Rabbit"], 1, 3),
        )
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let rabbit = s.find_on_battlefield_named(P1, "Rabbit Token").unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CONDUCT_ELECTRICITY,
            vec![obj(angel), obj(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "the second target is a creature token"
    );
    let both = resolve_top(&cast(
        &s,
        P0,
        &CONDUCT_ELECTRICITY,
        vec![obj(angel), obj(rabbit)],
        Payment::from_pool(),
    ));
    assert!(both.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(both.object(rabbit).unwrap().damage, 2);
    let one = resolve_top(&cast(
        &s,
        P0,
        &CONDUCT_ELECTRICITY,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(one.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(one.object(rabbit).unwrap().damage, 0);
}

/// Conduct Electricity: "target creature" and "up to one target creature
/// token" are two uses of the word "target" (115.3), so one creature token
/// may be both and take 6 and 2 damage.
#[test]
fn conduct_electricity_may_target_one_token_twice() {
    let s = Scenario::new()
        .hand(P0, &[CONDUCT_ELECTRICITY])
        .permanent(
            P1,
            CardDefinition::creature_token("Giant", &[Color::Red], &["Giant"], 10, 10),
        )
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let giant = s.find_on_battlefield_named(P1, "Giant Token").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONDUCT_ELECTRICITY,
        vec![obj(giant), obj(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(giant).unwrap().damage, 8);
}

/// Dragonhawk, Fate's Tempest: "Whenever Dragonhawk enters or attacks, exile
/// the top X cards of your library, where X is the number of creatures you
/// control with power 4 or greater. You may play those cards until your next
/// end step. At the beginning of your next end step, Dragonhawk deals 2
/// damage to each opponent for each of those cards that are still exiled."
#[test]
fn dragonhawk_exiles_on_attack_and_burns_for_the_unplayed_cards() {
    for play in [false, true] {
        let s = Scenario::new()
            .battlefield(P0, &[DRAGONHAWK_FATES_TEMPEST, SERRA_ANGEL, BEAR_CUB])
            .battlefield(P1, &[SERRA_ANGEL])
            .library(P0, &[SHOCK, FOREST, ISLAND, PLAINS])
            .mana(P0, ManaType::Red, 1)
            .step(Step::DeclareAttackers)
            .build();
        let hawk = s
            .find_on_battlefield(P0, &DRAGONHAWK_FATES_TEMPEST)
            .unwrap();
        let s = resolve_top(&attack(&s, P0, &[hawk], P1));
        assert_eq!(s.exile.len(), 2, "Dragonhawk and Serra Angel have power 4+");
        let shock = exiled(&s, &SHOCK);
        exiled(&s, &FOREST);
        let s = if play {
            let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
            resolve_top(&cast_from(&s, P0, shock, vec![obj(angel)], Payment::from_pool()).unwrap())
        } else {
            s
        };
        let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
        let s = resolve_top(&s);
        assert_eq!(
            s.player(P1).life,
            if play { 13 } else { 11 },
            "20, minus 5 combat damage, minus 2 for each card still exiled"
        );
    }
}

#[test]
fn dragonhawk_exiles_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[DRAGONHAWK_FATES_TEMPEST])
        .library(P0, &[FOREST, MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRAGONHAWK_FATES_TEMPEST,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 1, "only Dragonhawk has power 4 or greater");
    exiled(&s, &FOREST);
}

/// Emberheart Challenger: "Haste. Prowess. Valiant — Whenever this creature
/// becomes the target of a spell or ability you control for the first time
/// each turn, exile the top card of your library. Until end of turn, you may
/// play that card."
#[test]
fn emberheart_challenger_exiles_a_card_to_play_when_first_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[EMBERHEART_CHALLENGER])
        .hand(P0, &[GIANT_GROWTH, GIANT_GROWTH])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Green, 2)
        .build();
    let challenger = s.find_on_battlefield(P0, &EMBERHEART_CHALLENGER).unwrap();
    assert!(s.has_keyword(challenger, Keyword::Haste));
    let s = resolve_all(&giant_growth(&s, challenger));
    let forest = exiled(&s, &FOREST);
    assert_eq!(
        s.power(challenger),
        Some(2 + 3 + 1),
        "Giant Growth, prowess"
    );
    let again = giant_growth(&s, challenger);
    assert_eq!(
        again.stack.len(),
        2,
        "the spell and prowess; no second valiant trigger"
    );
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Festival of Embers: "During your turn, you may cast instant and sorcery
/// spells from your graveyard by paying 1 life in addition to their other
/// costs. If a card or token would be put into your graveyard from
/// anywhere, exile it instead."
#[test]
fn festival_of_embers_casts_from_the_graveyard_and_exiles_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[FESTIVAL_OF_EMBERS])
        .graveyard(P0, &[SHOCK, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        cast_from(&s, P0, cub, vec![], Payment::from_pool()).is_err(),
        "instants and sorceries only"
    );
    let s = cast_from(&s, P0, shock, vec![obj(bears)], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).life, 19, "1 life paid");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "an opponent's card goes to their graveyard"
    );
    exiled(&s, &SHOCK);
    assert!(s.find_in_graveyard(P0, &SHOCK).is_none());
}

#[test]
fn festival_of_embers_only_casts_on_your_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FESTIVAL_OF_EMBERS])
        .graveyard(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn festival_of_embers_exiles_my_dying_cards_and_can_be_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[FESTIVAL_OF_EMBERS, BEAR_CUB])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &SHOCK, vec![obj(cub)], Payment::from_pool()));
    exiled(&s, &BEAR_CUB);
    exiled(&s, &SHOCK);
    assert!(s.player(P0).graveyard.is_empty());
    let festival = s.find_on_battlefield(P0, &FESTIVAL_OF_EMBERS).unwrap();
    let i = ability_index(&s, festival, "Sacrifice this enchantment");
    let s = activate(&s, P0, festival, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &FESTIVAL_OF_EMBERS).is_none());
}

/// Flamecache Gecko: "When this creature enters, if an opponent lost life
/// this turn, add {B}{R}."
#[test]
fn flamecache_gecko_adds_mana_only_if_an_opponent_lost_life() {
    for lost in [false, true] {
        let s = Scenario::new()
            .hand(P0, &[SHOCK, FLAMECACHE_GECKO])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let s = if lost {
            resolve_top(&cast(
                &s,
                P0,
                &SHOCK,
                vec![Target::Player(P1)],
                Payment::from_pool(),
            ))
        } else {
            s
        };
        let s = resolve_all(&cast(
            &s,
            P0,
            &FLAMECACHE_GECKO,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), u32::from(lost));
    }
    // Losing life yourself doesn't count.
    let s = Scenario::new()
        .hand(P0, &[SHOCK, FLAMECACHE_GECKO])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = resolve_all(&cast(
        &s,
        P0,
        &FLAMECACHE_GECKO,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 0);
}

/// Flamecache Gecko: "{1}{R}, Discard a card: Draw a card."
#[test]
fn flamecache_gecko_loots_for_mana_and_a_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAMECACHE_GECKO])
        .hand(P0, &[FOREST])
        .library(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let gecko = s.find_on_battlefield(P0, &FLAMECACHE_GECKO).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, gecko, "Discard a card");
    assert!(
        activate(&s, P0, gecko, i, vec![], Payment::from_pool()).is_err(),
        "needs a card to discard"
    );
    let s = activate(
        &s,
        P0,
        gecko,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(forest)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
}

/// Frilled Sparkshooter: "Reach, menace. This creature enters with a +1/+1
/// counter on it if an opponent lost life this turn."
#[test]
fn frilled_sparkshooter_enters_with_a_counter_if_an_opponent_lost_life() {
    for (target, counters) in [(None, 0), (Some(P1), 1), (Some(P0), 0)] {
        let s = Scenario::new()
            .hand(P0, &[SHOCK, FRILLED_SPARKSHOOTER])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let s = match target {
            Some(p) => resolve_top(&cast(
                &s,
                P0,
                &SHOCK,
                vec![Target::Player(p)],
                Payment::from_pool(),
            )),
            None => s,
        };
        let s = resolve_all(&cast(
            &s,
            P0,
            &FRILLED_SPARKSHOOTER,
            vec![],
            Payment::from_pool(),
        ));
        let lizard = s.find_on_battlefield(P0, &FRILLED_SPARKSHOOTER).unwrap();
        assert_eq!(counters_on(&s, lizard), counters);
        assert_eq!(s.power(lizard), Some(3 + counters as i32));
        assert!(s.has_keyword(lizard, Keyword::Reach));
        assert!(s.has_keyword(lizard, Keyword::Menace));
    }
}

/// Harnesser of Storms: "Whenever you cast a noncreature or Otter spell, you
/// may exile the top card of your library. Until end of turn, you may play
/// that card. This ability triggers only once each turn."
#[test]
fn harnesser_of_storms_exiles_on_noncreature_and_otter_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[HARNESSER_OF_STORMS])
        .hand(P0, &[SHOCK, SHOCK, ALANIAS_PATHMAKER, BEAR_CUB])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::Red, 8)
        .mana(P0, ManaType::Green, 2)
        .build();
    // A non-Otter creature spell doesn't trigger it.
    let bear = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(bear.stack.len(), 1);
    // A noncreature spell does: yes exiles, and the card is playable.
    let shock = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(shock.stack.len(), 2);
    let yes = option(&resolve_top(&shock), P0, 1);
    let forest = exiled(&yes, &FOREST);
    let played = act(
        &resolve_top(&yes),
        GameAction::play_land(P0, forest).build(),
    );
    assert!(played.find_on_battlefield(P0, &FOREST).is_some());
    // Declining leaves the card on the library.
    let no = option(&resolve_top(&shock), P0, 0);
    assert!(no.exile.is_empty());
    assert_eq!(no.player(P0).library.len(), 3);
    // Only once each turn: the second noncreature spell doesn't trigger,
    // nor does an Otter spell after it.
    let second = cast(
        &yes,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(
        second.stack.len(),
        2,
        "Shock and its predecessor, no trigger"
    );
    // An Otter creature spell triggers it by itself.
    let otter = cast(&s, P0, &ALANIAS_PATHMAKER, vec![], Payment::from_pool());
    assert_eq!(otter.stack.len(), 2);
}

/// Heartfire Hero: "Valiant — Whenever this creature becomes the target of
/// a spell or ability you control for the first time each turn, put a +1/+1
/// counter on it."
#[test]
fn heartfire_hero_gets_a_counter_when_first_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[HEARTFIRE_HERO])
        .hand(P0, &[GIANT_GROWTH, GIANT_GROWTH])
        .mana(P0, ManaType::Green, 2)
        .build();
    let hero = s.find_on_battlefield(P0, &HEARTFIRE_HERO).unwrap();
    let s = resolve_all(&giant_growth(&s, hero));
    assert_eq!(counters_on(&s, hero), 1);
    let s = resolve_all(&giant_growth(&s, hero));
    assert_eq!(counters_on(&s, hero), 1, "only the first time each turn");
}

/// Heartfire Hero: "When this creature dies, it deals damage equal to its
/// power to each opponent." Its power includes the counters it had.
#[test]
fn heartfire_hero_deals_its_power_when_it_dies() {
    for counters in [0, 2] {
        let s = Scenario::new()
            .battlefield(P0, &[HEARTFIRE_HERO])
            .counters(P0, &HEARTFIRE_HERO, CounterKind::PlusOnePlusOne, counters)
            .hand(P1, &[MURDER])
            .mana(P1, ManaType::Black, 3)
            .active_player(P1)
            .build();
        let hero = s.find_on_battlefield(P0, &HEARTFIRE_HERO).unwrap();
        let s = resolve_all(&cast(
            &s,
            P1,
            &MURDER,
            vec![obj(hero)],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P1).life, 20 - 1 - counters as i32);
        assert_eq!(s.player(P0).life, 20);
    }
}

/// Hearthborn Battler: "Haste. Whenever a player casts their second spell
/// each turn, this creature deals 2 damage to target opponent."
#[test]
fn hearthborn_battler_punishes_each_players_second_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[HEARTHBORN_BATTLER, BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH, GIANT_GROWTH])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let first = giant_growth(&s, bear);
    assert_eq!(first.stack.len(), 1, "the first spell doesn't trigger it");
    let second = giant_growth(&first, bear);
    let second = choose_targets(&second, P0, vec![Target::Player(P1)]);
    assert_eq!(resolve_all(&second).player(P1).life, 18);
    // The opponent's second spell triggers it as well (target: their own
    // controller's opponent, that player).
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HEARTHBORN_BATTLER])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[GIANT_GROWTH, GIANT_GROWTH])
        .mana(P1, ManaType::Green, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let cast_gg = |s: &GameState| cast(s, P1, &GIANT_GROWTH, vec![obj(bear)], Payment::from_pool());
    let first = cast_gg(&s);
    assert_eq!(first.stack.len(), 1);
    let second = choose_targets(&cast_gg(&first), P0, vec![Target::Player(P1)]);
    assert_eq!(resolve_all(&second).player(P1).life, 18);
}

/// Hired Claw: "Whenever you attack with one or more Lizards, this creature
/// deals 1 damage to target opponent."
#[test]
fn hired_claw_pings_when_a_lizard_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[HIRED_CLAW, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let claw = s.find_on_battlefield(P0, &HIRED_CLAW).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let alone = attack(&s, P0, &[bear], P1);
    assert!(alone.stack.is_empty(), "no Lizard attacks");
    let s = attack(&s, P0, &[claw, bear], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.stack.len(), 0, "one trigger for the attack");
}

/// Hired Claw: "{1}{R}: Put a +1/+1 counter on this creature. Activate only
/// if an opponent lost life this turn and only once each turn."
#[test]
fn hired_claw_grows_once_each_turn_after_an_opponent_lost_life() {
    let s = Scenario::new()
        .battlefield(P0, &[HIRED_CLAW])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let claw = s.find_on_battlefield(P0, &HIRED_CLAW).unwrap();
    let i = ability_index(&s, claw, "Put a +1/+1 counter");
    assert!(
        activate(&s, P0, claw, i, vec![], Payment::from_pool()).is_err(),
        "no opponent has lost life"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&activate(&s, P0, claw, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters_on(&s, claw), 1);
    assert!(
        activate(&s, P0, claw, i, vec![], Payment::from_pool()).is_err(),
        "only once each turn"
    );
}

/// Kindlespark Duo: "{T}: This creature deals 1 damage to target opponent.
/// Whenever you cast a noncreature spell, untap this creature."
#[test]
fn kindlespark_duo_pings_and_untaps_on_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[KINDLESPARK_DUO])
        .hand(P0, &[SHOCK, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let duo = s.find_on_battlefield(P0, &KINDLESPARK_DUO).unwrap();
    let i = ability_index(&s, duo, "deals 1 damage to target opponent");
    let s = resolve_top(
        &activate(&s, P0, duo, i, vec![Target::Player(P1)], Payment::default()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert!(s.object(duo).unwrap().tapped);
    let creature = resolve_all(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(
        creature.object(duo).unwrap().tapped,
        "creature spells don't"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(!s.object(duo).unwrap().tapped);
}

/// Mabel, Heir to Cragflame: "Other Mice you control get +1/+1. When Mabel
/// enters, create Cragflame, a legendary colorless Equipment artifact token
/// ..."
#[test]
fn mabel_pumps_other_mice_and_makes_cragflame() {
    let s = Scenario::new()
        .hand(P0, &[MABEL_HEIR_TO_CRAGFLAME])
        .battlefield(P0, &[HEARTFIRE_HERO, BEAR_CUB])
        .battlefield(P1, &[SEEDGLAIVE_MENTOR])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let hero = s.find_on_battlefield(P0, &HEARTFIRE_HERO).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &SEEDGLAIVE_MENTOR).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &MABEL_HEIR_TO_CRAGFLAME,
        vec![],
        Payment::from_pool(),
    ));
    let mabel = s.find_on_battlefield(P0, &MABEL_HEIR_TO_CRAGFLAME).unwrap();
    assert_eq!(s.power(hero), Some(2));
    assert_eq!(s.power(bear), Some(2), "not a Mouse");
    assert_eq!(s.power(theirs), Some(3), "not mine");
    assert_eq!(s.power(mabel), Some(3), "other Mice only");
    assert_eq!(named(&s, P0, "Cragflame"), 1);
}

/// Seedglaive Mentor: "Vigilance, haste. Valiant — ... put a +1/+1 counter
/// on it."
#[test]
fn seedglaive_mentor_gets_a_counter_when_first_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[SEEDGLAIVE_MENTOR])
        .hand(P0, &[GIANT_GROWTH, GIANT_GROWTH])
        .mana(P0, ManaType::Green, 2)
        .build();
    let mentor = s.find_on_battlefield(P0, &SEEDGLAIVE_MENTOR).unwrap();
    assert!(s.has_keyword(mentor, Keyword::Vigilance));
    assert!(s.has_keyword(mentor, Keyword::Haste));
    let s = resolve_all(&giant_growth(&s, mentor));
    assert_eq!(counters_on(&s, mentor), 1);
    let s = resolve_all(&giant_growth(&s, mentor));
    assert_eq!(counters_on(&s, mentor), 1);
}

/// Veteran Guardmouse: "Valiant — Whenever this creature becomes the target
/// of a spell or ability you control for the first time each turn, it gets
/// +1/+0 and gains first strike until end of turn. Scry 1."
#[test]
fn veteran_guardmouse_pumps_gains_first_strike_and_scries() {
    let s = Scenario::new()
        .battlefield(P0, &[VETERAN_GUARDMOUSE])
        .hand(P0, &[GIANT_GROWTH])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Green, 1)
        .build();
    let mouse = s.find_on_battlefield(P0, &VETERAN_GUARDMOUSE).unwrap();
    let s = resolve_top(&giant_growth(&s, mouse));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).library.last().copied(), Some(top), "bottomed");
    let s = resolve_top(&s);
    assert_eq!(s.power(mouse), Some(3 + 1 + 3));
    assert!(s.has_keyword(mouse, Keyword::FirstStrike));
}

/// Flame Lash: "Flame Lash deals 4 damage to any target."
#[test]
fn flame_lash_hits_any_target() {
    let s = Scenario::new()
        .hand(P0, &[FLAME_LASH])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let face = resolve_top(&cast(
        &s,
        P0,
        &FLAME_LASH,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(face.player(P1).life, 16);
    let creature = resolve_top(&cast(
        &s,
        P0,
        &FLAME_LASH,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(creature.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Hugs, Grisly Guardian: "Trample. When Hugs enters, exile the top X cards
/// of your library. Until the end of your next turn, you may play those
/// cards. You may play an additional land on each of your turns."
#[test]
fn hugs_exiles_x_cards_to_play() {
    for x in [0, 2] {
        let s = Scenario::new()
            .hand(P0, &[HUGS_GRISLY_GUARDIAN])
            .library(P0, &[FOREST, ISLAND, PLAINS])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::Colorless, x)
            .build();
        let s = resolve_all(&cast_x(
            &s,
            P0,
            &HUGS_GRISLY_GUARDIAN,
            vec![],
            x,
            Payment::from_pool(),
        ));
        assert_eq!(s.exile.len(), x as usize);
        assert_eq!(s.player(P0).library.len(), 3 - x as usize);
        if x == 2 {
            let forest = exiled(&s, &FOREST);
            let s = act(&s, GameAction::play_land(P0, forest).build());
            assert!(s.find_on_battlefield(P0, &FOREST).is_some());
        }
    }
}

#[test]
fn hugs_allows_an_additional_land_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[HUGS_GRISLY_GUARDIAN])
        .hand(P0, &[FOREST, ISLAND, PLAINS])
        .build();
    let s = play_land(&s, P0, &FOREST);
    let s = play_land(&s, P0, &ISLAND);
    let third = s.find_in_hand(P0, &PLAINS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, third).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "two lands, not three"
    );
}

/// Might of the Meek: "Target creature gains trample until end of turn. It
/// also gets +1/+0 until end of turn if you control a Mouse. Draw a card."
#[test]
fn might_of_the_meek_pumps_only_with_a_mouse() {
    for mouse in [false, true] {
        let mut sc = Scenario::new()
            .hand(P0, &[MIGHT_OF_THE_MEEK])
            .battlefield(P0, &[BEAR_CUB])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Red, 1);
        if mouse {
            sc = sc.battlefield(P0, &[HEARTFIRE_HERO]);
        }
        let s = sc.build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &MIGHT_OF_THE_MEEK,
            vec![obj(bear)],
            Payment::from_pool(),
        ));
        assert!(s.has_keyword(bear, Keyword::Trample));
        assert_eq!(s.power(bear), Some(if mouse { 3 } else { 2 }));
        assert!(s.find_in_hand(P0, &FOREST).is_some(), "drew a card");
    }
}

/// Playful Shove: "Playful Shove deals 1 damage to any target. Draw a card."
#[test]
fn playful_shove_pings_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[PLAYFUL_SHOVE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let face = resolve_top(&cast(
        &s,
        P0,
        &PLAYFUL_SHOVE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(face.player(P1).life, 19);
    assert!(face.find_in_hand(P0, &FOREST).is_some());
    let creature = resolve_top(&cast(
        &s,
        P0,
        &PLAYFUL_SHOVE,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(creature.object(bears).unwrap().damage, 1);
}

/// Quaketusk Boar: "Reach, trample, haste".
#[test]
fn quaketusk_boar_has_reach_trample_and_haste() {
    let s = Scenario::new().battlefield(P0, &[QUAKETUSK_BOAR]).build();
    let boar = s.find_on_battlefield(P0, &QUAKETUSK_BOAR).unwrap();
    for keyword in [Keyword::Reach, Keyword::Trample, Keyword::Haste] {
        assert!(s.has_keyword(boar, keyword));
    }
    assert_eq!((s.power(boar), s.toughness(boar)), (Some(5), Some(5)));
}

/// Rabid Gnaw: "Target creature you control gets +1/+0 until end of turn.
/// Then it deals damage equal to its power to target creature you don't
/// control."
#[test]
fn rabid_gnaw_pumps_then_bites() {
    let s = Scenario::new()
        .hand(P0, &[RABID_GNAW])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    for refused in [vec![obj(bears), obj(angel)], vec![obj(bear), obj(bear)]] {
        assert!(
            try_cast(&s, P0, &RABID_GNAW, refused, Payment::from_pool()).is_err(),
            "my creature, then one I don't control"
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &RABID_GNAW,
        vec![obj(bear), obj(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.object(angel).unwrap().damage, 3, "its pumped power");
    assert_eq!(s.object(bear).unwrap().damage, 0, "one-sided");
}

/// Raccoon Rallier: "{T}: Target creature you control gains haste until end
/// of turn. Activate only as a sorcery."
#[test]
fn raccoon_rallier_grants_haste_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[RACCOON_RALLIER, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let rallier = s.find_on_battlefield(P0, &RACCOON_RALLIER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, rallier, "gains haste");
    assert!(
        activate(&s, P0, rallier, i, vec![obj(bears)], Payment::default()).is_err(),
        "a creature you control"
    );
    let after =
        resolve_top(&activate(&s, P0, rallier, i, vec![obj(bear)], Payment::default()).unwrap());
    assert!(after.has_keyword(bear, Keyword::Haste));
    assert!(after.object(rallier).unwrap().tapped);
    // Not during combat.
    let combat = Scenario::new()
        .battlefield(P0, &[RACCOON_RALLIER, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let rallier = combat.find_on_battlefield(P0, &RACCOON_RALLIER).unwrap();
    let bear = combat.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        activate(&combat, P0, rallier, i, vec![obj(bear)], Payment::default()).is_err(),
        "only as a sorcery"
    );
}

/// Reptilian Recruiter: "Trample. When this creature enters, choose target
/// creature. If that creature's power is 2 or less or if you control another
/// Lizard, gain control of that creature until end of turn, untap it, and it
/// gains haste until end of turn."
#[test]
fn reptilian_recruiter_steals_a_small_creature() {
    let s = Scenario::new()
        .hand(P0, &[REPTILIAN_RECRUITER])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REPTILIAN_RECRUITER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(s.object(bears).unwrap().controller, P0);
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.has_keyword(bears, Keyword::Haste));
}

#[test]
fn reptilian_recruiter_needs_a_small_target_or_another_lizard() {
    for other_lizard in [false, true] {
        let mut sc = Scenario::new()
            .hand(P0, &[REPTILIAN_RECRUITER])
            .battlefield_tapped(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Colorless, 3);
        if other_lizard {
            sc = sc.battlefield(P0, &[HIRED_CLAW]);
        }
        let s = sc.build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &REPTILIAN_RECRUITER,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
        let stolen = s.object(angel).unwrap().controller == P0;
        assert_eq!(stolen, other_lizard, "Recruiter isn't another Lizard");
        if other_lizard {
            assert!(!s.object(angel).unwrap().tapped);
            assert!(s.has_keyword(angel, Keyword::Haste));
        }
    }
}

/// Sazacap's Brew: "Gift a tapped Fish. As an additional cost to cast this
/// spell, discard a card. Target player draws two cards. If the gift was
/// promised, target creature you control gets +2/+0 until end of turn."
#[test]
fn sazacaps_brew_draws_two_and_pumps_with_the_gift() {
    let s = Scenario::new()
        .hand(P0, &[SAZACAPS_BREW, FOREST])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[MOUNTAIN, ISLAND, PLAINS])
        .library(P1, &[MOUNTAIN, ISLAND, PLAINS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SAZACAPS_BREW,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "a card must be discarded"
    );
    let discard = |gift: bool| Payment {
        additional: if gift {
            vec![AdditionalCost::Discard(forest), AdditionalCost::Gift(P1)]
        } else {
            vec![AdditionalCost::Discard(forest)]
        },
        ..Payment::from_pool()
    };
    let plain = resolve_top(&cast(
        &s,
        P0,
        &SAZACAPS_BREW,
        vec![Target::Player(P0)],
        discard(false),
    ));
    assert_eq!(plain.player(P0).hand.len(), 2, "drew two, discarded one");
    assert!(plain.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(plain.power(bear), Some(2));
    assert_eq!(named(&plain, P1, "Fish Token"), 0);
    let gifted = resolve_top(&cast(
        &s,
        P0,
        &SAZACAPS_BREW,
        vec![Target::Player(P0), obj(bear)],
        discard(true),
    ));
    assert_eq!(gifted.power(bear), Some(4));
    assert_eq!(named(&gifted, P1, "Fish Token"), 1);
    // The opponent may be the one who draws.
    let other = resolve_top(&cast(
        &s,
        P0,
        &SAZACAPS_BREW,
        vec![Target::Player(P1)],
        discard(false),
    ));
    assert_eq!(other.player(P1).hand.len(), 2);
}

/// Stormsplitter: "Haste. Whenever you cast an instant or sorcery spell,
/// create a token that's a copy of this creature. Exile that token at the
/// beginning of the next end step."
#[test]
fn stormsplitter_copies_itself_until_the_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[STORMSPLITTER])
        .hand(P0, &[SHOCK, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let creature = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(
        creature.stack.len(),
        1,
        "a creature spell doesn't trigger it"
    );
    let s = resolve_all(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(named(&s, P0, "Stormsplitter"), 2);
    let token = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| {
            let o = s.object(*id).unwrap();
            o.card.name == "Stormsplitter" && o.card.is_token
        })
        .expect("a token copy");
    assert!(s.has_keyword(token, Keyword::Haste));
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(4)));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Stormsplitter"), 1, "the token was exiled");
}

/// Sunspine Lynx: "Players can't gain life."
#[test]
fn sunspine_lynx_stops_life_gain() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNSPINE_LYNX])
        .permanent(P0, cards::token(&cards::token_ids::FOOD).unwrap())
        .mana(P0, ManaType::Colorless, 2)
        .life(P0, 10)
        .build();
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let i = ability_index(&s, food, "gain 3 life");
    let s = resolve_top(&activate(&s, P0, food, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 10);
}

/// Sunspine Lynx: "Damage can't be prevented."
#[test]
fn sunspine_lynx_stops_damage_prevention() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNSPINE_LYNX])
        .hand(P0, &[FOG])
        .mana(P0, ManaType::Green, 1)
        .step(Step::DeclareAttackers)
        .build();
    let lynx = s.find_on_battlefield(P0, &SUNSPINE_LYNX).unwrap();
    let s = attack(&s, P0, &[lynx], P1);
    let s = resolve_top(&cast(&s, P0, &FOG, vec![], Payment::from_pool()));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 15, "Fog prevents nothing");
}

/// Sunspine Lynx: "When this creature enters, it deals damage to each player
/// equal to the number of nonbasic lands that player controls."
#[test]
fn sunspine_lynx_damages_each_player_for_their_nonbasic_lands() {
    let s = Scenario::new()
        .hand(P0, &[SUNSPINE_LYNX])
        .battlefield(P0, &[BLOSSOMING_SANDS, FOREST])
        .battlefield(P1, &[FABLED_PASSAGE, UNCHARTED_HAVEN, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_all(&cast(&s, P0, &SUNSPINE_LYNX, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P1).life, 18);
}

/// Take Out the Trash: "Take Out the Trash deals 3 damage to target
/// creature or planeswalker. If you control a Raccoon, you may discard a
/// card. If you do, draw a card."
#[test]
fn take_out_the_trash_loots_only_with_a_raccoon() {
    for raccoon in [false, true] {
        let mut sc = Scenario::new()
            .hand(P0, &[TAKE_OUT_THE_TRASH, FOREST])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .library(P0, &[MOUNTAIN])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 1);
        if raccoon {
            sc = sc.battlefield(P0, &[BRAZEN_COLLECTOR]);
        }
        let s = sc.build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        assert!(
            try_cast(
                &s,
                P0,
                &TAKE_OUT_THE_TRASH,
                vec![Target::Player(P1)],
                Payment::from_pool()
            )
            .is_err(),
            "a creature or planeswalker"
        );
        let s = resolve_top(&cast(
            &s,
            P0,
            &TAKE_OUT_THE_TRASH,
            vec![obj(bears)],
            Payment::from_pool(),
        ));
        if raccoon {
            let forest = s.find_in_hand(P0, &FOREST).unwrap();
            let looted = choose(&s, P0, vec![forest]);
            assert!(looted.find_in_hand(P0, &MOUNTAIN).is_some());
            assert!(looted.find_in_graveyard(P0, &FOREST).is_some());
            assert!(looted.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
            let kept = choose(&s, P0, vec![]);
            assert!(kept.find_in_hand(P0, &FOREST).is_some());
            assert!(kept.find_in_hand(P0, &MOUNTAIN).is_none());
        } else {
            assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
            assert!(s.pending.is_none(), "no Raccoon, no looting");
            assert!(s.find_in_hand(P0, &FOREST).is_some());
        }
    }
}

/// Valley Flamecaller: "If a Lizard, Mouse, Otter, or Raccoon you control
/// would deal damage to a permanent or player, it deals that much damage
/// plus 1 instead."
#[test]
fn valley_flamecaller_adds_one_to_its_tribes_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[VALLEY_FLAMECALLER, KINDLESPARK_DUO])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let duo = s.find_on_battlefield(P0, &KINDLESPARK_DUO).unwrap();
    let i = ability_index(&s, duo, "deals 1 damage to target opponent");
    let pinged = resolve_top(
        &activate(&s, P0, duo, i, vec![Target::Player(P1)], Payment::default()).unwrap(),
    );
    assert_eq!(pinged.player(P1).life, 18, "a Lizard Otter: 1 plus 1");
    // A spell isn't one of its types.
    let shock = resolve_all(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(shock.player(P1).life, 18, "Shock deals its 2, no bonus");
    // An opponent's Lizard isn't boosted.
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VALLEY_FLAMECALLER])
        .battlefield(P1, &[KINDLESPARK_DUO])
        .build();
    let duo = theirs.find_on_battlefield(P1, &KINDLESPARK_DUO).unwrap();
    let i = ability_index(&theirs, duo, "deals 1 damage to target opponent");
    let pinged = resolve_top(
        &activate(
            &theirs,
            P1,
            duo,
            i,
            vec![Target::Player(P0)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(pinged.player(P0).life, 19);
}

#[test]
fn valley_flamecaller_adds_one_to_damage_dealt_to_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[VALLEY_FLAMECALLER, BRAZEN_COLLECTOR])
        .battlefield(P1, &[DRAGONHAWK_FATES_TEMPEST])
        .hand(P0, &[RABID_GNAW])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let raccoon = s.find_on_battlefield(P0, &BRAZEN_COLLECTOR).unwrap();
    let hawk = s
        .find_on_battlefield(P1, &DRAGONHAWK_FATES_TEMPEST)
        .unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &RABID_GNAW,
        vec![obj(raccoon), obj(hawk)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.object(hawk).map(|o| o.damage),
        Some(4),
        "a Raccoon with power 3, plus 1"
    );
}

/// Valley Rally: "Gift a Food. Creatures you control get +2/+0 until end of
/// turn. If the gift was promised, target creature you control gains first
/// strike until end of turn."
#[test]
fn valley_rally_pumps_the_team_and_gives_first_strike_with_the_gift() {
    let s = Scenario::new()
        .hand(P0, &[VALLEY_RALLY])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let plain = resolve_top(&cast(&s, P0, &VALLEY_RALLY, vec![], Payment::from_pool()));
    assert_eq!(plain.power(bear), Some(4));
    assert_eq!(plain.power(bears), Some(4));
    assert_eq!(plain.power(angel), Some(4), "not mine");
    assert!(!plain.has_keyword(bear, Keyword::FirstStrike));
    assert_eq!(named(&plain, P1, "Food Token"), 0);
    assert!(
        try_cast(&s, P0, &VALLEY_RALLY, vec![obj(angel)], gift_to(P1)).is_err(),
        "a creature you control"
    );
    let gifted = resolve_top(&cast(&s, P0, &VALLEY_RALLY, vec![obj(bear)], gift_to(P1)));
    assert_eq!(gifted.power(bears), Some(4));
    assert!(gifted.has_keyword(bear, Keyword::FirstStrike));
    assert!(!gifted.has_keyword(bears, Keyword::FirstStrike));
    assert_eq!(named(&gifted, P1, "Food Token"), 1);
}

/// War Squeak: "Enchant creature. When this Aura enters, target creature an
/// opponent controls can't block this turn. Enchanted creature gets +1/+1
/// and has haste."
#[test]
fn war_squeak_stops_a_blocker_and_pumps_the_enchanted_creature() {
    let s = Scenario::new()
        .hand(P0, &[WAR_SQUEAK])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WAR_SQUEAK,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature an opponent controls"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.toughness(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Haste));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: bear
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "War Squeak's target can't block"
    );
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: angel,
                    attacker: bear
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_ok(),
        "another creature still can"
    );
}

/// Whiskerquill Scribe: "Valiant — Whenever this creature becomes the target
/// of a spell or ability you control for the first time each turn, you may
/// discard a card. If you do, draw a card."
#[test]
fn whiskerquill_scribe_loots_when_first_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[WHISKERQUILL_SCRIBE])
        .hand(P0, &[GIANT_GROWTH, FOREST])
        .library(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Green, 1)
        .build();
    let scribe = s.find_on_battlefield(P0, &WHISKERQUILL_SCRIBE).unwrap();
    let s = resolve_top(&giant_growth(&s, scribe));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let looted = choose(&s, P0, vec![forest]);
    assert!(looted.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(looted.find_in_graveyard(P0, &FOREST).is_some());
    let kept = choose(&s, P0, vec![]);
    assert!(kept.find_in_hand(P0, &FOREST).is_some());
    assert!(kept.find_in_hand(P0, &MOUNTAIN).is_none());
}

/// Wildfire Howl: "Gift a card. Wildfire Howl deals 2 damage to each
/// creature. If the gift was promised, instead Wildfire Howl deals 1 damage
/// to any target and 2 damage to each creature."
#[test]
fn wildfire_howl_sweeps_and_pings_with_the_gift() {
    let s = Scenario::new()
        .hand(P0, &[WILDFIRE_HOWL])
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let plain = resolve_top(&cast(&s, P0, &WILDFIRE_HOWL, vec![], Payment::from_pool()));
    assert!(plain.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(plain.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(plain.object(angel).unwrap().damage, 2);
    assert_eq!(plain.player(P1).life, 20);
    assert!(plain.player(P1).hand.is_empty());
    let gifted = resolve_top(&cast(
        &s,
        P0,
        &WILDFIRE_HOWL,
        vec![Target::Player(P1)],
        gift_to(P1),
    ));
    assert!(gifted.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert_eq!(gifted.object(angel).unwrap().damage, 2);
    assert_eq!(gifted.player(P1).life, 19);
    assert_eq!(gifted.player(P1).hand.len(), 1, "the gifted card");
    // The target is only for the gift.
    assert!(
        try_cast(
            &s,
            P0,
            &WILDFIRE_HOWL,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Expend and offspring cards -----------------------------------------

fn red_offspring_paid() -> Payment {
    let mut paid = Payment::from_pool();
    paid.additional.push(AdditionalCost::Offspring(0));
    paid
}

/// Answers a pending trigger-target choice with the given targets.
fn answer_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected a target choice, got {:?}",
        s.pending
    );
    choose_targets(s, P0, targets)
}

/// Byway Barterer: "Whenever you expend 4, you may discard your hand. If you
/// do, draw two cards."
#[test]
fn byway_barterer_discards_the_hand_and_draws_two() {
    let s = Scenario::new()
        .battlefield(P0, &[BYWAY_BARTERER])
        .hand(P0, &[MOUNTAIN, ISLAND])
        .card_in_hand(P0, costing("Four", "{4}"))
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast_named(&s, P0, "Four");
    assert_eq!(s.stack.len(), 2, "expend 4");
    let s = resolve_top(&s);
    let yes = option(&s, P0, 1);
    assert_eq!(yes.player(P0).hand.len(), 2, "the old hand is gone");
    assert!(yes.find_in_hand(P0, &FOREST).is_some());
    assert!(yes.find_in_hand(P0, &MOUNTAIN).is_none());
    let no = option(&s, P0, 0);
    assert_eq!(no.player(P0).hand.len(), 2);
    assert!(no.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(no.find_in_hand(P0, &FOREST).is_none());
}

/// Byway Barterer: nothing happens below four mana spent on spells.
#[test]
fn byway_barterer_does_not_trigger_below_four_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[BYWAY_BARTERER])
        .card_in_hand(P0, costing("Three", "{3}"))
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast_named(&s, P0, "Three");
    assert_eq!(s.stack.len(), 1);
}

/// Coruscation Mage: "Whenever you cast a noncreature spell, this creature
/// deals 1 damage to each opponent."
#[test]
fn coruscation_mage_pings_on_noncreature_spells_only() {
    let s = Scenario::new()
        .battlefield(P0, &[CORUSCATION_MAGE])
        .card_in_hand(P0, costing("Spark", "{0}"))
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    // A creature spell doesn't trigger it.
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let after_bear = cast_from(&s, P0, bear, vec![], Payment::from_pool()).unwrap();
    assert_eq!(after_bear.stack.len(), 1);
    let s = cast_named(&s, P0, "Spark");
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

/// Coruscation Mage, offspring {2}: the 1/1 token copy pings too.
#[test]
fn coruscation_mage_offspring_copy_pings_too() {
    let s = Scenario::new()
        .hand(P0, &[CORUSCATION_MAGE])
        .card_in_hand(P0, costing("Spark", "{0}"))
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CORUSCATION_MAGE,
        vec![],
        red_offspring_paid(),
    ));
    let s = resolve_top(&s);
    let all = s.find_all_on_battlefield(P0, &CORUSCATION_MAGE);
    assert_eq!(all.len(), 2);
    let token = all
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .expect("the offspring token");
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(1)));
    let s = cast_named(&s, P0, "Spark");
    assert_eq!(s.stack.len(), 3, "the spell and one trigger per copy");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn coruscation_mage_unpaid_makes_no_token() {
    let s = Scenario::new()
        .hand(P0, &[CORUSCATION_MAGE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CORUSCATION_MAGE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.find_all_on_battlefield(P0, &CORUSCATION_MAGE).len(), 1);
    assert!(s.stack.is_empty());
}

/// Manifold Mouse: "At the beginning of combat on your turn, target Mouse
/// you control gains your choice of double strike or trample until end of
/// turn."
#[test]
fn manifold_mouse_grants_double_strike_or_trample_to_a_mouse() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .battlefield(P0, &[MANIFOLD_MOUSE, BEAR_CUB])
        .build();
    let mouse = s.find_on_battlefield(P0, &MANIFOLD_MOUSE).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(mouse)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let ds = option(&s, P0, 0);
    assert!(ds.has_keyword(mouse, Keyword::DoubleStrike));
    assert!(!ds.has_keyword(mouse, Keyword::Trample));
    let tr = option(&s, P0, 1);
    assert!(tr.has_keyword(mouse, Keyword::Trample));
    assert!(!tr.has_keyword(mouse, Keyword::DoubleStrike));
}

/// Manifold Mouse: the target must be a Mouse you control, on your turn.
#[test]
fn manifold_mouse_needs_a_mouse_you_control_on_your_turn() {
    // The opponent's Mouse isn't a legal target for your Mouse's trigger,
    // and a Bear isn't a Mouse.
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[MANIFOLD_MOUSE])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    assert!(s.stack.is_empty());
    // Not at the beginning of the opponent's combat either.
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::PrecombatMain)
        .battlefield(P0, &[MANIFOLD_MOUSE])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    assert!(s.stack.is_empty());
}

/// Roughshod Duo: "Whenever you expend 4, target creature you control gets
/// +1/+1 and gains trample until end of turn."
#[test]
fn roughshod_duo_pumps_a_creature_on_expend_4() {
    let s = Scenario::new()
        .battlefield(P0, &[ROUGHSHOD_DUO, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .card_in_hand(P0, costing("Four", "{4}"))
        .mana(P0, ManaType::Red, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let before = s.power(bear).unwrap();
    let s = cast_named(&s, P0, "Four");
    let s = answer_targets(&s, vec![Target::Object(bear)]);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(bear), Some(before + 1));
    assert!(s.has_keyword(bear, Keyword::Trample));
}

#[test]
fn roughshod_duo_does_not_trigger_below_four() {
    let s = Scenario::new()
        .battlefield(P0, &[ROUGHSHOD_DUO])
        .card_in_hand(P0, costing("Three", "{3}"))
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast_named(&s, P0, "Three");
    assert_eq!(s.stack.len(), 1);
}

/// Steampath Charger: "When this creature dies, it deals 1 damage to target
/// player."
#[test]
fn steampath_charger_pings_a_player_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[STEAMPATH_CHARGER])
        .hand(P0, &[DOOM_BLADE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let charger = s.find_on_battlefield(P0, &STEAMPATH_CHARGER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(charger)],
        Payment::from_pool(),
    ));
    let s = answer_targets(&s, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

/// Steampath Charger, offspring {2}: a 1/1 token copy.
#[test]
fn steampath_charger_offspring_makes_a_one_one_copy() {
    let s = Scenario::new()
        .hand(P0, &[STEAMPATH_CHARGER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STEAMPATH_CHARGER,
        vec![],
        red_offspring_paid(),
    ));
    let s = resolve_top(&s);
    let all = s.find_all_on_battlefield(P0, &STEAMPATH_CHARGER);
    assert_eq!(all.len(), 2);
    let token = all
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .expect("the offspring token");
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(1)));
}

/// Might of the Meek: "if you control a Mouse" counts a noncreature Mouse
/// permanent (a changeling artifact).
#[test]
fn might_of_the_meek_counts_a_noncreature_mouse() {
    let s = Scenario::new()
        .hand(P0, &[MIGHT_OF_THE_MEEK])
        .battlefield(P0, &[BEAR_CUB, FIRDOCH_CORE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let power = s.power(bear).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIGHT_OF_THE_MEEK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(power + 1));
}

/// Reptilian Recruiter: "if you control another Lizard" counts a
/// noncreature Lizard permanent (a changeling artifact).
#[test]
fn reptilian_recruiter_counts_a_noncreature_lizard() {
    let s = Scenario::new()
        .hand(P0, &[REPTILIAN_RECRUITER])
        .battlefield(P0, &[FIRDOCH_CORE])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REPTILIAN_RECRUITER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(s.object(giant).unwrap().controller, P0);
}

/// Take Out the Trash: "If you control a Raccoon" counts a noncreature
/// Raccoon permanent (a changeling artifact).
#[test]
fn take_out_the_trash_loots_with_a_noncreature_raccoon() {
    let s = Scenario::new()
        .hand(P0, &[TAKE_OUT_THE_TRASH, FOREST])
        .battlefield(P0, &[FIRDOCH_CORE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAKE_OUT_THE_TRASH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
}
