//! Commander Legends: Battle for Baldur's Gate (CLB): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// How many cascade abilities wait on the stack.
fn cascades(s: &GameState) -> usize {
    s.stack
        .iter()
        .filter(|e| !matches!(e.source, mtg_engine::stack::StackSource::Spell { .. }))
        .count()
}

/// A free sorcery that lets you cast every card you own in exile this turn.
fn unlock_exile() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-unlock"), "Test Unlock", "{0}").spell(
        vec![],
        Effect::MayPlay {
            what: Objects::Matching(ObjectFilter::card_in_exile().you_own()),
            choose: None,
            until: PlayUntil::EndOfTurn,
            free: true,
            cast_only: true,
            terms: PlayTerms::default(),
        },
    )
}

fn unlocked(s: &GameState) -> GameState {
    let card = s.find_in_hand_named(P0, "Test Unlock").unwrap();
    resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap())
}

/// Wild-Magic Sorcerer: the first spell you cast from exile each turn has
/// cascade, whatever you cast from elsewhere before it; the second doesn't.
#[test]
fn wild_magic_sorcerer_gives_the_first_spell_from_exile_cascade() {
    let s = Scenario::new()
        .battlefield(P0, &[WILD_MAGIC_SORCERER])
        .card_in_hand(P0, unlock_exile())
        .hand(P0, &[SOL_RING])
        .exile(P0, &[HILL_GIANT, CRAW_WURM])
        .library(P0, &[FOREST, GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = unlocked(&s);
    let t = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    assert_eq!(cascades(&t), 0, "not cast from exile");
    let t = resolve_top(&t);
    let giant = exiled(&t, &HILL_GIANT);
    let t = cast_from(&t, P0, giant, vec![], free()).unwrap();
    assert_eq!(cascades(&t), 1);
    let t = resolve_top(&t);
    let bears = exiled(&t, &GRIZZLY_BEARS);
    // Cascading into a spell cast from exile: it's the second one.
    let t = cast_from(&t, P0, bears, vec![], free()).unwrap();
    assert_eq!(cascades(&t), 0);
    let t = resolve_stack(&t);
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(t.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let wurm = exiled(&t, &CRAW_WURM);
    let t = cast_from(&t, P0, wurm, vec![], free()).unwrap();
    assert_eq!(cascades(&t), 0);
}

/// Wild-Magic Sorcerer: two give the spell cascade twice; one that arrives
/// after your first spell from exile gives nothing that turn.
#[test]
fn wild_magic_sorcerer_stacks_and_counts_earlier_spells() {
    let two = Scenario::new()
        .battlefield(P0, &[WILD_MAGIC_SORCERER, WILD_MAGIC_SORCERER])
        .card_in_hand(P0, unlock_exile())
        .exile(P0, &[HILL_GIANT])
        .library(P0, &[FOREST])
        .build();
    let two = unlocked(&two);
    let giant = exiled(&two, &HILL_GIANT);
    let t = cast_from(&two, P0, giant, vec![], free()).unwrap();
    assert_eq!(cascades(&t), 2);

    let late = Scenario::new()
        .card_in_hand(P0, unlock_exile())
        .hand(P0, &[WILD_MAGIC_SORCERER])
        .exile(P0, &[HILL_GIANT, CRAW_WURM])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let late = unlocked(&late);
    let giant = exiled(&late, &HILL_GIANT);
    let t = resolve_top(&cast_from(&late, P0, giant, vec![], free()).unwrap());
    let t = play(&t, P0, &WILD_MAGIC_SORCERER, vec![]);
    let wurm = exiled(&t, &CRAW_WURM);
    let t = cast_from(&t, P0, wurm, vec![], free()).unwrap();
    assert_eq!(cascades(&t), 0);
}

/// Vengeful Ancestor: goads as it enters, and a goaded creature attacking
/// deals 1 damage to its own controller; another doesn't.
#[test]
fn vengeful_ancestor_goads_as_it_enters() {
    let s = pool_for(Scenario::new(), P0, "{2}{R}{R}")
        .hand(P0, &[VENGEFUL_ANCESTOR])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .unknown_library(P1, 5)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &VENGEFUL_ANCESTOR, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(s.goaders(giant), vec![P0]);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_err());
    let s = attack(&s, P1, &[giant, bears], P0);
    assert_eq!(s.stack.len(), 1, "only the goaded one");
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 19));
}

/// Vengeful Ancestor: goads as it attacks; goading itself, it damages you
/// only from the next attack on.
#[test]
fn vengeful_ancestor_goads_as_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VENGEFUL_ANCESTOR, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let me = bf(&s, P0, &VENGEFUL_ANCESTOR);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[me], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.goaders(bears), vec![P0], "your own creature too");
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.player(P0).life, 20);
}

// ----- Chaos Dragon

/// The game at Chaos Dragon's controller's declare attackers step, its
/// controller's d20 and then the opponent's having come up like this.
fn chaos_dragon_rolled(yours: u64, theirs: u64) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[CHAOS_DRAGON])
        .battlefield(P1, &[JACE_BELEREN])
        .build();
    let mut s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let seed = (0..200_000u64)
        .find(|seed| {
            let mut r = mtg_engine::rng::Rng::new(*seed);
            [yours, theirs].iter().all(|n| r.below(20) + 1 == *n)
        })
        .expect("a seed");
    s.rng = mtg_engine::rng::Rng::new(seed);
    to_declare_attackers(&resolve_top(&s))
}

fn attacks_with(s: &GameState, attacks: Vec<AttackDeclaration>) -> bool {
    let action = GameAction::declare_attackers(P0, attacks).build();
    apply(s, action, &ApplyFlags::NONE).is_ok()
}

/// With the higher result it attacks as usual, and has to; with the
/// opponent's higher or tied it can't attack them or their planeswalkers.
#[test]
fn chaos_dragon_cant_attack_whoever_rolled_highest() {
    for (yours, theirs, may) in [(12, 5, true), (5, 12, false), (9, 9, false)] {
        let s = chaos_dragon_rolled(yours, theirs);
        let dragon = bf(&s, P0, &CHAOS_DRAGON);
        let jace = bf(&s, P1, &JACE_BELEREN);
        for target in [AttackTarget::Player(P1), AttackTarget::Planeswalker(jace)] {
            let attack = AttackDeclaration {
                attacker: dragon,
                target,
            };
            assert_eq!(attacks_with(&s, vec![attack]), may, "{yours} to {theirs}");
        }
        assert_eq!(attacks_with(&s, vec![]), !may, "it attacks if able");
    }
}

/// Each player rolls their own die.
#[test]
fn chaos_dragon_has_each_player_roll() {
    let s = chaos_dragon_rolled(7, 16);
    let rolled: Vec<_> = s
        .history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::DieRolled { player, result, .. } => Some((*player, *result)),
            _ => None,
        })
        .collect();
    assert_eq!(rolled, vec![(P0, 7), (P1, 16)]);
}

/// Geode Rager: the creatures the target player controls as it resolves
/// are goaded until your next turn; those that come later aren't.
#[test]
fn geode_rager_goads_a_players_creatures() {
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .battlefield(P0, &[GEODE_RAGER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let s = Scenario::new().battlefield(P1, &[AIR_ELEMENTAL]).add_to(&s);
    let giant = bf(&s, P1, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert_eq!(s.goaders(giant), vec![P0]);
    assert_eq!(s.goaders(angel), vec![P0]);
    assert!(s.goaders(bf(&s, P1, &AIR_ELEMENTAL)).is_empty());
    assert!(s.goaders(bf(&s, P0, &GRIZZLY_BEARS)).is_empty());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P1, &[giant], P0).is_err());
    let s = attack(&s, P1, &[giant, angel], P0);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert!(s.goaders(angel).is_empty(), "until your next turn");
}

/// Geode Rager: only for your lands, and the target may be you.
#[test]
fn geode_rager_may_goad_yours() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[FOREST])
        .battlefield(P0, &[GEODE_RAGER])
        .build();
    assert!(play_land(&s, P1, &FOREST).stack.is_empty());
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .battlefield(P0, &[GEODE_RAGER])
        .build();
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    let rager = bf(&s, P0, &GEODE_RAGER);
    assert_eq!(s.goaders(rager), vec![P0]);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
}

use mtg_engine::mechanics::dungeon::{LOST_MINE_OF_PHANDELVER, UNDERCITY};

use mtg_engine::rng::Rng;

// ----- Helpers ---------------------------------------------------------------------------

/// How many permanents of the subtype the player controls.
fn count_sub(s: &GameState, p: PlayerId, subtype: &str) -> usize {
    all_sub(s, p, subtype).len()
}

fn all_sub(s: &GameState, p: PlayerId, subtype: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().has_subtype(subtype))
        .collect()
}

fn treasures(s: &GameState, p: PlayerId) -> usize {
    count_sub(s, p, "Treasure")
}

fn goaded(s: &GameState, id: ObjectId) -> bool {
    !s.goaders(id).is_empty()
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// A vanilla creature (or whatever it's made into).
fn body(name: &str, subtype: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{2}",
        &[subtype],
        power,
        toughness,
    )
}

/// A free instant.
fn trick(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(format!("test-{name}")), name, "{0}")
        .spell(targets, effect)
}

fn cast_named(s: &GameState, p: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand_named(p, name).unwrap();
    cast_from(s, p, card, targets, Payment::default()).unwrap_or_else(|e| panic!("{e}"))
}

fn named(s: &GameState, p: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(p, name)
        .unwrap_or_else(|| panic!("no {name}"))
}

/// The game's next d20 rolls come up `naturals`.
fn rigged(s: &GameState, naturals: &[u64]) -> GameState {
    let seed = (0..400_000u64)
        .find(|seed| {
            let mut r = Rng::new(*seed);
            naturals.iter().all(|n| r.below(20) + 1 == *n)
        })
        .expect("a seed");
    let mut s = s.clone();
    s.rng = Rng::new(seed);
    s
}

/// P0 attacks P1 with these from their main phase; the attack triggers are
/// on the stack or ask for their targets.
fn swing(s: &GameState, attackers: &[ObjectId]) -> GameState {
    attack(&to_declare_attackers(s), P0, attackers, P1)
}

/// P0 attacks P1's planeswalker with it.
fn attack_planeswalker(s: &GameState, attacker: ObjectId, walker: ObjectId) -> GameState {
    let target = AttackTarget::Planeswalker(walker);
    let declared = vec![AttackDeclaration { attacker, target }];
    let s = to_declare_attackers(s);
    act(&s, GameAction::declare_attackers(P0, declared).build())
}

fn libraries(s: Scenario) -> Scenario {
    s.unknown_library(P0, 10).unknown_library(P1, 10)
}

fn overload() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Overload),
        ..Payment::from_pool()
    }
}

fn complete_a_dungeon(s: &GameState) -> GameState {
    let mut s = s.clone();
    s.player_mut(P0).completed_dungeons.push(UNDERCITY);
    s
}

fn refuse_target(s: &GameState, targets: Vec<Target>) {
    let choice = GameAction::ChooseTargets {
        player: P0,
        targets,
    };
    assert!(apply(s, choice, &ApplyFlags::NONE).is_err());
}

// ----- Amber Gristle O'Maul --------------------------------------------------------------

#[test]
fn amber_gristle_discards_the_hand_to_draw_for_each_player_attacked() {
    let start = |hand: &[OracleId]| {
        let s = libraries(Scenario::new())
            .battlefield(P0, &[AMBER_GRISTLE_OMAUL])
            .permanent(P1, test_jace())
            .hand(P0, hand)
            .build();
        let amber = bf(&s, P0, &AMBER_GRISTLE_OMAUL);
        (s, amber)
    };
    let (s, amber) = start(&[FOREST, FOREST]);
    let asked = resolve_top(&swing(&s, &[amber]));
    let yes = option(&asked, P0, 1);
    assert_eq!(yes.player(P0).hand.len(), 1);
    assert_eq!(yes.player(P0).graveyard.len(), 2);
    let no = option(&asked, P0, 0);
    assert_eq!(no.player(P0).hand.len(), 2);
    // An empty hand may be discarded too (ruling).
    let (s, amber) = start(&[]);
    let s = option(&resolve_top(&swing(&s, &[amber])), P0, 1);
    assert_eq!(s.player(P0).hand.len(), 1);
    // A planeswalker being attacked isn't a player.
    let (s, amber) = start(&[FOREST]);
    let s = attack_planeswalker(&s, amber, named(&s, P1, "Test Jace"));
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.player(P0).hand.len(), 0);
}

// ----- Amethyst Dragon, Fang Dragon, Young Red Dragon: Adventures -------------------------

#[test]
fn explosive_crystal_divides_four_damage_then_waits_in_exile() {
    let s = Scenario::new()
        .hand(P0, &[AMETHYST_DRAGON_EXPLOSIVE_CRYSTAL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 11)
        .build();
    let card = s
        .find_in_hand(P0, &AMETHYST_DRAGON_EXPLOSIVE_CRYSTAL)
        .unwrap();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let targets = vec![
        obj(bears),
        obj(bears),
        Target::Player(P1),
        Target::Player(P1),
    ];
    let s = resolve_top(&cast_adventure(&s, P0, card, targets, Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let card = exiled(&s, &AMETHYST_DRAGON_EXPLOSIVE_CRYSTAL);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let dragon = bf(&s, P0, &AMETHYST_DRAGON_EXPLOSIVE_CRYSTAL);
    assert_eq!(pt(&s, dragon), (4, 4));
}

#[test]
fn forktail_sweep_spares_your_creatures() {
    let s = Scenario::new()
        .hand(P0, &[FANG_DRAGON_FORKTAIL_SWEEP])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .permanent(P0, body("Mine", "Ox", 1, 1))
        .permanent(P1, body("Theirs", "Ox", 1, 1))
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &FANG_DRAGON_FORKTAIL_SWEEP).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Mine").is_some());
    assert!(s.find_on_battlefield_named(P1, "Theirs").is_none());
}

#[test]
fn young_red_dragon_cant_block_and_bathe_in_gold_makes_a_treasure() {
    let s = Scenario::new()
        .hand(P0, &[YOUNG_RED_DRAGON_BATHE_IN_GOLD])
        .battlefield(P0, &[YOUNG_RED_DRAGON_BATHE_IN_GOLD])
        .mana(P0, ManaType::Red, 2)
        .build();
    assert!(s.cant_block(bf(&s, P0, &YOUNG_RED_DRAGON_BATHE_IN_GOLD)));
    let card = s.find_in_hand(P0, &YOUNG_RED_DRAGON_BATHE_IN_GOLD).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(treasures(&s, P0), 1);
}

// ----- Ancient Copper Dragon -------------------------------------------------------------

#[test]
fn ancient_copper_dragon_makes_as_many_treasures_as_it_rolls() {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[ANCIENT_COPPER_DRAGON])
        .build();
    let hit = hit_unblocked(&s, bf(&s, P0, &ANCIENT_COPPER_DRAGON));
    for n in [1, 13] {
        let s = resolve_top(&rigged(&hit, &[n]));
        assert_eq!(treasures(&s, P0), n as usize);
        assert_eq!(treasures(&s, P1), 0);
    }
}

/// With Wyll, the ignored roll was never rolled (rule 706.6): only the
/// result kept counts, and Wyll sees one roll.
#[test]
fn ancient_copper_dragon_counts_only_the_roll_kept_with_wyll() {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[ANCIENT_COPPER_DRAGON, WYLL_BLADE_OF_FRONTIERS])
        .build();
    let hit = hit_unblocked(&s, bf(&s, P0, &ANCIENT_COPPER_DRAGON));
    for rolls in [[4, 9], [9, 4]] {
        let s = resolve_stack(&rigged(&hit, &rolls));
        assert_eq!(treasures(&s, P0), 9);
        assert_eq!(pt(&s, bf(&s, P0, &WYLL_BLADE_OF_FRONTIERS)), (2, 2));
    }
}

#[test]
fn wyll_watches_only_your_dice() {
    let roll = || trick("Roll", vec![], Effect::roll_die(20, vec![]));
    let s = Scenario::new()
        .battlefield(P0, &[WYLL_BLADE_OF_FRONTIERS])
        .card_in_hand(P0, roll())
        .card_in_hand(P1, roll())
        .build();
    let wyll = bf(&s, P0, &WYLL_BLADE_OF_FRONTIERS);
    let theirs = act(&s, GameAction::pass(P0));
    let theirs = resolve_stack(&cast_named(&theirs, P1, "Roll", vec![]));
    assert_eq!(pt(&theirs, wyll), (1, 1));
    let mine = resolve_stack(&cast_named(&s, P0, "Roll", vec![]));
    assert_eq!(pt(&mine, wyll), (2, 2));
}

// ----- Baeloth Barrityl ------------------------------------------------------------------

#[test]
fn baeloth_goads_the_weaker_creatures_while_they_are_weaker() {
    let pump = trick("Pump", vec![TargetSpec::creature()], Effect::pump(0, 2, 0));
    let s = Scenario::new()
        .battlefield(P0, &[BAELOTH_BARRITYL_ENTERTAINER, SAVANNAH_LIONS])
        .permanent(P0, body("Mine", "Ox", 1, 1))
        .permanent(P1, body("One", "Ox", 1, 1))
        .permanent(P1, body("Two", "Ox", 2, 2))
        .card_in_hand(P0, pump.clone())
        .card_in_hand(P0, pump)
        .build();
    let (one, two) = (named(&s, P1, "One"), named(&s, P1, "Two"));
    assert_eq!(s.goaders(one), vec![P0]);
    assert!(!goaded(&s, two), "not less than Baeloth's");
    assert!(!goaded(&s, named(&s, P0, "Mine")));
    let baeloth = bf(&s, P0, &BAELOTH_BARRITYL_ENTERTAINER);
    let more = resolve_top(&cast_named(&s, P0, "Pump", vec![obj(baeloth)]));
    assert!(goaded(&more, two));
    let s = resolve_top(&cast_named(&s, P0, "Pump", vec![obj(one)]));
    assert!(!goaded(&s, one));
}

#[test]
fn baeloth_pays_for_goaded_creatures_that_die_in_combat() {
    let kill = trick(
        "Kill",
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = libraries(Scenario::new())
        .turn(2)
        .active_player(P1)
        .battlefield(P0, &[BAELOTH_BARRITYL_ENTERTAINER])
        .permanent(P1, body("One", "Ox", 1, 1))
        .permanent(P1, body("Three", "Ox", 3, 3))
        .card_in_hand(P0, kill)
        .build();
    let (one, three) = (named(&s, P1, "One"), named(&s, P1, "Three"));
    let kill = |s: &GameState, id| {
        let s = act(s, GameAction::pass(P1));
        resolve_stack(&cast_named(&s, P0, "Kill", vec![obj(id)]))
    };
    // Not attacking.
    assert_eq!(treasures(&kill(&s, one), P0), 0);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P1, &[three], P0).is_err());
    let s = attack(&s, P1, &[one, three], P0);
    let after = kill(&s, one);
    assert_eq!(treasures(&after, P0), 1);
    assert_eq!(treasures(&after, P1), 0);
    assert_eq!(treasures(&kill(&s, three), P0), 0, "not goaded");
}

/// Rule 603.10a: it looks back, so it sees creatures that die with it, as
/// goaded as they were.
#[test]
fn baeloth_pays_for_a_goaded_creature_that_dies_with_it() {
    let quake = trick(
        "Quake",
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
    );
    let s = libraries(Scenario::new())
        .turn(2)
        .active_player(P1)
        .battlefield(P0, &[BAELOTH_BARRITYL_ENTERTAINER])
        .permanent(P1, body("One", "Ox", 1, 1))
        .permanent(P1, body("Three", "Ox", 3, 3))
        .card_in_hand(P0, quake)
        .build();
    let (one, three) = (named(&s, P1, "One"), named(&s, P1, "Three"));
    let s = attack(&to_declare_attackers(&s), P1, &[one, three], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_stack(&cast_named(&s, P0, "Quake", vec![]));
    assert!(
        s.find_on_battlefield(P0, &BAELOTH_BARRITYL_ENTERTAINER)
            .is_none()
    );
    assert_eq!(treasures(&s, P0), 1);
}

// ----- Balor -----------------------------------------------------------------------------

/// With one opponent, only one mode can have its target.
#[test]
fn balor_chooses_one_mode_against_one_opponent() {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[BALOR])
        .battlefield(P1, &[ORNITHOPTER, SOL_RING])
        .hand(P1, &[FOREST, FOREST])
        .build();
    let s = swing(&s, &[bf(&s, P0, &BALOR)]);
    let modes = |s: &GameState| {
        let Some(Decision::TriggerMode { available, .. }) = &s.pending else {
            panic!("{:?}", s.pending)
        };
        available.clone()
    };
    assert_eq!(modes(&s).len(), 3);
    let chosen = |mode: usize| {
        let mut s = option(&s, P0, mode);
        if let Some(Decision::TriggerMode { choose_none, .. }) = &s.pending {
            s = option(&s, P0, choose_none.expect("one is enough"));
        }
        if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        }
        resolve_top(&s)
    };
    let s = chosen(0);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert_eq!(s.player(P1).library.len(), 7);
    let s = chosen(1);
    let ring = bf(&s, P1, &SOL_RING);
    let s = choose(&s, P1, vec![ring]);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_some());
    let s = chosen(2);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn balor_triggers_as_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BALOR])
        .hand(P1, &[FOREST; 4])
        .card_in_hand(
            P0,
            trick(
                "Kill",
                vec![TargetSpec::creature()],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .build();
    let balor = bf(&s, P0, &BALOR);
    let mut s = resolve_top(&cast_named(&s, P0, "Kill", vec![obj(balor)]));
    s = option(&s, P0, 2);
    if let Some(Decision::TriggerMode { choose_none, .. }) = &s.pending {
        s = option(&s, P0, choose_none.unwrap());
    }
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    assert_eq!(resolve_top(&s).player(P1).life, 16);
}

// ----- Bhaal's Invoker, Breath Weapon, Earth Tremor --------------------------------------

#[test]
fn bhaals_invoker_scorches_the_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[BHAALS_INVOKER])
        .mana(P0, ManaType::Red, 8)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &BHAALS_INVOKER, "{8}", vec![]).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 16));
}

#[test]
fn breath_weapon_spares_dragons() {
    let s = Scenario::new()
        .hand(P0, &[BREATH_WEAPON])
        .battlefield(P0, &[GRIZZLY_BEARS, YOUNG_RED_DRAGON_BATHE_IN_GOLD])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = play(&s, P0, &BREATH_WEAPON, vec![]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    bf(&s, P0, &YOUNG_RED_DRAGON_BATHE_IN_GOLD);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn earth_tremor_counts_your_lands() {
    let s = Scenario::new()
        .hand(P0, &[EARTH_TREMOR])
        .battlefield(P0, &[MOUNTAIN, FOREST])
        .battlefield(P1, &[MOUNTAIN])
        .permanent(P1, test_jace())
        .permanent(P1, body("Ox", "Ox", 4, 4))
        .mana(P0, ManaType::Red, 4)
        .build();
    let jace = named(&s, P1, "Test Jace");
    let hit = play(&s, P0, &EARTH_TREMOR, vec![obj(jace)]);
    assert_eq!(hit.object(jace).unwrap().counter(&CounterKind::Loyalty), 1);
    let ox = named(&s, P1, "Ox");
    let hit = play(&s, P0, &EARTH_TREMOR, vec![obj(ox)]);
    assert_eq!(hit.object(ox).unwrap().damage, 2);
    let player = vec![Target::Player(P1)];
    assert!(try_cast(&s, P0, &EARTH_TREMOR, player, Payment::from_pool()).is_err());
}

// ----- The initiative: Bloodboil Sorcerer, Stirring Bard ---------------------------------

/// Resolves the spell and its enters triggers, answering nothing: whether
/// its controller then has the initiative.
fn takes_the_initiative(card: &OracleId) {
    let s = plenty(libraries(Scenario::new()), P0)
        .library(P0, &[MOUNTAIN, FOREST])
        .hand(P0, std::slice::from_ref(card))
        .build();
    let s = resolve_stack(&cast(&s, P0, card, vec![], Payment::from_pool()));
    assert_eq!(s.initiative, Some(P0));
    assert!(
        s.pending.is_some() || !s.command.is_empty(),
        "into Undercity"
    );
}

#[test]
fn these_take_the_initiative_as_they_enter() {
    for card in [
        BLOODBOIL_SORCERER,
        STIRRING_BARD,
        CAVES_OF_CHAOS_ADVENTURER,
        LOOT_DISPUTE,
    ] {
        takes_the_initiative(&card);
    }
}

#[test]
fn bloodboil_sorcerer_goads_any_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODBOIL_SORCERER, ORNITHOPTER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let (sorcerer, thopter) = (bf(&s, P0, &BLOODBOIL_SORCERER), bf(&s, P0, &ORNITHOPTER));
    let i = ability_index(&s, sorcerer, "Goad");
    for goad in [bf(&s, P1, &GRIZZLY_BEARS), sorcerer] {
        let s = activate(&s, P0, sorcerer, i, vec![obj(goad)], sacrificing(thopter)).unwrap();
        assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_none());
        let s = resolve_top(&s);
        assert_eq!(s.goaders(goad), vec![P0]);
    }
}

#[test]
fn stirring_bard_gives_menace_and_haste_to_any_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[STIRRING_BARD])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = use_ability(&s, P0, &STIRRING_BARD, "{T}", vec![obj(bears)]).unwrap();
    let s = resolve_top(&s);
    assert!(s.has_keyword(bears, Keyword::Menace) && s.has_keyword(bears, Keyword::Haste));
}

// ----- Bothersome Quasit -----------------------------------------------------------------

#[test]
fn bothersome_quasit_goads_and_the_goaded_cant_block() {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[BOTHERSOME_QUASIT])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, trick("Nothing", vec![], Effect::gain_life(1)))
        .mana(P0, ManaType::Green, 2)
        .build();
    let creature = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert!(creature.pending.is_none(), "a creature spell");
    let quasit = bf(&s, P0, &BOTHERSOME_QUASIT);
    let (bears, lions) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &SAVANNAH_LIONS));
    let s = cast_named(&s, P0, "Nothing", vec![]);
    refuse_target(&s, vec![obj(quasit)]);
    let s = resolve_stack(&choose_targets(&s, P0, vec![obj(bears)]));
    assert!(goaded(&s, bears) && s.cant_block(bears));
    assert!(!s.cant_block(lions));
}

// ----- Caves of Chaos Adventurer ---------------------------------------------------------

#[test]
fn caves_of_chaos_adventurer_plays_the_top_card_free_after_a_dungeon() {
    let start = libraries(Scenario::new())
        .library(P0, &[SHOCK])
        .battlefield(P0, &[CAVES_OF_CHAOS_ADVENTURER, MOUNTAIN])
        .build();
    let mut start = start;
    // Shock on top.
    let shock = find_in_library(&start, P0, &SHOCK).unwrap();
    let library = &mut start.player_mut(P0).library;
    library.retain(|id| *id != shock);
    library.insert(0, shock);
    let mountain = bf(&start, P0, &MOUNTAIN);
    let adventurer = bf(&start, P0, &CAVES_OF_CHAOS_ADVENTURER);
    let at = || vec![Target::Player(P1)];
    let try_both = |s: &GameState| {
        let card = exiled(s, &SHOCK);
        (
            cast_from(s, P0, card, at(), free()),
            cast_from(s, P0, card, at(), Payment::tap(&[mountain])),
        )
    };

    let s = resolve_top(&swing(&start, &[adventurer]));
    let (without, paid) = try_both(&s);
    assert!(without.is_err() && paid.is_ok());
    // A dungeon completed afterwards changes nothing (ruling).
    assert!(try_both(&complete_a_dungeon(&s)).0.is_err());

    let s = resolve_top(&swing(&complete_a_dungeon(&start), &[adventurer]));
    let (without, paid) = try_both(&s);
    assert_eq!(resolve_top(&without.unwrap()).player(P1).life, 18);
    assert!(paid.is_err(), "only without paying its mana cost (ruling)");
    // Only this turn.
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority == Some(P0));
    assert!(try_both(&s).0.is_err());
}

// ----- Coronation of Chaos, Insufferable Balladeer, Taunting Kobold ----------------------

#[test]
fn coronation_of_chaos_goads_up_to_three_that_cant_block() {
    let s = libraries(Scenario::new())
        .turn(2)
        .hand(P0, &[CORONATION_OF_CHAOS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let (bears, lions) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &SAVANNAH_LIONS));
    let giant = bf(&s, P1, &HILL_GIANT);
    resolve_top(&cast(
        &s,
        P0,
        &CORONATION_OF_CHAOS,
        vec![],
        Payment::from_pool(),
    ));
    let s = play(&s, P0, &CORONATION_OF_CHAOS, vec![obj(bears), obj(lions)]);
    for id in [bears, lions] {
        assert!(goaded(&s, id) && s.cant_block(id));
    }
    assert!(!goaded(&s, giant) && !s.cant_block(giant));
    // They must attack next turn; by P0's next turn it's over.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(!s.cant_block(bears), "only that turn");
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_err());
    let s = attack(&s, P1, &[bears, lions], P0);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert!(!goaded(&s, bears));
}

#[test]
fn insufferable_balladeer_mocks_an_opponents_creature() {
    let s = Scenario::new()
        .hand(P0, &[INSUFFERABLE_BALLADEER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let (mine, theirs) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &GRIZZLY_BEARS));
    let s = play(&s, P0, &INSUFFERABLE_BALLADEER, vec![]);
    refuse_target(&s, vec![obj(mine)]);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(theirs)]));
    assert!(goaded(&s, theirs) && s.cant_block(theirs));
}

#[test]
fn taunting_kobold_goads_as_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[TAUNTING_KOBOLD])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let (kobold, bears) = (bf(&s, P0, &TAUNTING_KOBOLD), bf(&s, P1, &GRIZZLY_BEARS));
    let s = swing(&s, &[kobold]);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert!(goaded(&s, bears));
}

// ----- Death Kiss ------------------------------------------------------------------------

#[test]
fn death_kiss_goads_up_to_x_as_it_becomes_monstrous() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATH_KISS])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let kiss = bf(&s, P0, &DEATH_KISS);
    let i = ability_index(&s, kiss, "Monstrosity");
    let s = activate_x(&s, P0, kiss, i, vec![], Payment::from_pool(), 2).unwrap();
    let s = resolve_top(&s);
    assert_eq!(pt(&s, kiss), (7, 7));
    let [a, b, c] = [&GRIZZLY_BEARS, &SAVANNAH_LIONS, &HILL_GIANT].map(|c| bf(&s, P1, c));
    refuse_target(&s, vec![obj(a), obj(b), obj(c)]);
    refuse_target(&s, vec![obj(kiss)]);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(a), obj(b)]));
    assert!(goaded(&s, a) && goaded(&s, b) && !goaded(&s, c));
}

/// In a two-player game your opponent's creatures attack only you, not one
/// of your opponents.
#[test]
fn death_kiss_doesnt_help_creatures_attacking_you() {
    let s = libraries(Scenario::new())
        .turn(2)
        .active_player(P1)
        .battlefield(P0, &[DEATH_KISS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P1, &[bears], P0);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

// ----- Delayed Blast Fireball ------------------------------------------------------------

#[test]
fn delayed_blast_fireball_deals_five_from_exile() {
    let copy = trick(
        "Copy",
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::copy_spell(0),
    );
    let s = plenty(libraries(Scenario::new()), P0)
        .turn(2)
        .hand(P0, &[DELAYED_BLAST_FIREBALL])
        .card_in_hand(P0, copy)
        .battlefield(
            P0,
            &[
                GRIZZLY_BEARS,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .permanent(P1, body("Three", "Ox", 3, 3))
        .permanent(P1, body("Six", "Ox", 6, 6))
        .build();
    let six = named(&s, P1, "Six");
    let now = play(&s, P0, &DELAYED_BLAST_FIREBALL, vec![]);
    assert_eq!(now.player(P1).life, 18);
    assert_eq!(now.object(six).unwrap().damage, 2);
    bf(&now, P0, &GRIZZLY_BEARS);

    let card = s.find_in_hand(P0, &DELAYED_BLAST_FIREBALL).unwrap();
    let s = act(
        &s,
        GameAction::Foretell {
            player: P0,
            card,
            payment: Payment::from_pool(),
        },
    );
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && s.priority == Some(P0)
    });
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let card = *s.exile.first().unwrap();
    let foretold = Payment {
        alternative: Some(AlternativeCost::Foretell),
        ..Payment::tap(&lands)
    };
    let s = cast_from(&s, P0, card, vec![], foretold).unwrap();
    let after = resolve_top(&s);
    assert_eq!(after.player(P1).life, 15);
    assert!(after.find_on_battlefield_named(P1, "Three").is_none());
    assert_eq!(after.object(six).unwrap().damage, 5);
    bf(&after, P0, &GRIZZLY_BEARS);
    // A copy of it wasn't cast from anywhere.
    let spell = spell_at(&s, 0);
    let s = resolve_top(&cast_named(&s, P0, "Copy", vec![obj(spell)]));
    assert_eq!(resolve_top(&s).player(P1).life, 18);
}

// ----- Descent into Avernus --------------------------------------------------------------

#[test]
fn descent_into_avernus_gives_and_burns_each_player_more_each_turn() {
    let s = at_upkeep_of(Scenario::new().battlefield(P0, &[DESCENT_INTO_AVERNUS]), P0);
    let s = resolve_top(&s);
    for p in [P0, P1] {
        assert_eq!((treasures(&s, p), s.player(p).life), (2, 18));
    }
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0
            && s.turn.step == Step::Upkeep
            && !s.stack.is_empty()
            && s.turn.number > 3
    });
    let s = resolve_top(&s);
    for p in [P0, P1] {
        assert_eq!((treasures(&s, p), s.player(p).life), (6, 14));
    }
}

// ----- Ganax -----------------------------------------------------------------------------

#[test]
fn ganax_makes_a_treasure_for_itself_and_each_of_your_dragons() {
    let s = plenty(Scenario::new(), P0)
        .hand(
            P0,
            &[
                GANAX_ASTRAL_HUNTER,
                YOUNG_RED_DRAGON_BATHE_IN_GOLD,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let s = resolve_stack(&play(&s, P0, &GANAX_ASTRAL_HUNTER, vec![]));
    assert_eq!(treasures(&s, P0), 1);
    let s = resolve_stack(&play(&s, P0, &YOUNG_RED_DRAGON_BATHE_IN_GOLD, vec![]));
    assert_eq!(treasures(&s, P0), 2);
    let s = resolve_stack(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    assert_eq!(treasures(&s, P0), 2);
}

// ----- Gut, True Soul Zealot -------------------------------------------------------------

#[test]
fn gut_trades_a_creature_or_artifact_for_an_attacking_skeleton() {
    let s = libraries(Scenario::new())
        .battlefield(
            P0,
            &[GUT_TRUE_SOUL_ZEALOT, GRIZZLY_BEARS, SOL_RING, MOUNTAIN],
        )
        .build();
    let [gut, bears, ring, land] =
        [&GUT_TRUE_SOUL_ZEALOT, &GRIZZLY_BEARS, &SOL_RING, &MOUNTAIN].map(|c| bf(&s, P0, c));
    // Gut needn't attack.
    let asked = resolve_top(&swing(&s, &[bears]));
    for no in [gut, land] {
        let choice = GameAction::ChooseObjects {
            player: P0,
            objects: vec![no],
        };
        assert!(apply(&asked, choice, &ApplyFlags::NONE).is_err());
    }
    let declined = choose(&asked, P0, vec![]);
    assert_eq!(count_sub(&declined, P0, "Skeleton"), 0);
    let s = choose(&asked, P0, vec![ring]);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    let skeleton = all_sub(&s, P0, "Skeleton")[0];
    assert_eq!(pt(&s, skeleton), (4, 1));
    assert!(s.has_keyword(skeleton, Keyword::Menace));
    assert!(s.object(skeleton).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(
        s.player(P1).life,
        14,
        "2 from the Bears, 4 from the Skeleton"
    );
}

// ----- Ingenious Artillerist -------------------------------------------------------------

#[test]
fn ingenious_artillerist_counts_the_artifacts_that_entered_together() {
    let s = plenty(libraries(Scenario::new()), P0)
        .battlefield(P0, &[INGENIOUS_ARTILLERIST])
        .hand(P0, &[INSPIRED_TINKERING, ORNITHOPTER, GRIZZLY_BEARS])
        .build();
    let after = play(&s, P0, &INSPIRED_TINKERING, vec![]);
    assert_eq!(after.stack.len(), 1, "one trigger for three Treasures");
    assert_eq!(resolve_top(&after).player(P1).life, 17);
    let after = resolve_stack(&play(&s, P0, &ORNITHOPTER, vec![]));
    assert_eq!(after.player(P1).life, 19);
    let after = resolve_stack(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    assert_eq!(after.player(P1).life, 20);
}

// ----- Inspired Tinkering, Warehouse Thief -----------------------------------------------

#[test]
fn inspired_tinkering_lets_you_play_three_cards_until_your_next_turn_ends() {
    let s = Scenario::new()
        .hand(P0, &[INSPIRED_TINKERING])
        .library(
            P0,
            &[MOUNTAIN, SHOCK, GRIZZLY_BEARS, FOREST, FOREST, FOREST],
        )
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = play(&s, P0, &INSPIRED_TINKERING, vec![]);
    assert_eq!(treasures(&s, P0), 3);
    assert_eq!(s.exile.len(), 3);
    let s = play_land_from(&s, exiled(&s, &MOUNTAIN)).unwrap();
    let next = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    let shock = |s: &GameState| {
        let card = exiled(s, &SHOCK);
        let pay = Payment::tap(&[bf(s, P0, &MOUNTAIN)]);
        cast_from(s, P0, card, vec![Target::Player(P1)], pay)
    };
    assert!(shock(&next).is_ok());
    let later = advance_until(&next, |s| s.turn.number == 4 && s.priority == Some(P0));
    assert!(shock(&later).is_err());
}

fn play_land_from(s: &GameState, card: ObjectId) -> Result<GameState, InvalidAction> {
    let action = GameAction::play_land(P0, card).build();
    apply(s, action, &ApplyFlags::NONE)
}

#[test]
fn warehouse_thief_steals_a_card_for_two_turns() {
    let s = Scenario::new()
        .battlefield(P0, &[WAREHOUSE_THIEF, ORNITHOPTER])
        .library(P0, &[SHOCK, FOREST, FOREST])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 3)
        .build();
    let (thief, thopter) = (bf(&s, P0, &WAREHOUSE_THIEF), bf(&s, P0, &ORNITHOPTER));
    let i = ability_index(&s, thief, "Exile the top");
    let s = resolve_top(&activate(&s, P0, thief, i, vec![], sacrificing(thopter)).unwrap());
    assert!(s.object(thief).unwrap().tapped);
    let shock = exiled(&s, &SHOCK);
    let at = vec![Target::Player(P1)];
    assert!(cast_from(&s, P0, shock, at.clone(), free()).is_err());
    assert!(cast_from(&s, P0, shock, at, Payment::from_pool()).is_ok());
}

// ----- Javelin of Lightning, Two-Handed Axe ----------------------------------------------

#[test]
fn javelin_of_lightning_attaches_and_strikes_only_on_your_turn() {
    let s = libraries(Scenario::new())
        .hand(P0, &[JAVELIN_OF_LIGHTNING])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &JAVELIN_OF_LIGHTNING, vec![]);
    refuse_target(&s, vec![obj(bf(&s, P1, &SAVANNAH_LIONS))]);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(pt(&s, bears), (4, 2));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(pt(&s, bears), (2, 2));
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
}

#[test]
fn two_handed_axe_doubles_and_sweeping_cleave_strikes_twice() {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[TWO_HANDED_AXE_SWEEPING_CLEAVE])
        .mana(P0, ManaType::Red, 7)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &TWO_HANDED_AXE_SWEEPING_CLEAVE).unwrap();
    let theirs = vec![obj(bf(&s, P1, &SAVANNAH_LIONS))];
    assert!(cast_adventure(&s, P0, card, theirs, Payment::from_pool()).is_err());
    let s = cast_adventure(&s, P0, card, vec![obj(bears)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
    let axe = exiled(&s, &TWO_HANDED_AXE_SWEEPING_CLEAVE);
    let s = resolve_top(&cast_from(&s, P0, axe, vec![], Payment::from_pool()).unwrap());
    let s = use_ability(
        &s,
        P0,
        &TWO_HANDED_AXE_SWEEPING_CLEAVE,
        "Equip",
        vec![obj(bears)],
    )
    .unwrap();
    let s = swing(&resolve_top(&s), &[bears]);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bears), (4, 2));
}

// ----- Karlach ---------------------------------------------------------------------------

#[test]
fn karlach_untaps_the_attackers_for_a_second_combat_only_once() {
    let s = libraries(Scenario::new())
        .battlefield(
            P0,
            &[KARLACH_FURY_OF_AVERNUS, GRIZZLY_BEARS, SAVANNAH_LIONS],
        )
        .build();
    let (bears, lions) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &SAVANNAH_LIONS));
    // Karlach needn't attack (ruling).
    let s = resolve_top(&swing(&s, &[bears]));
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    assert!(!s.has_keyword(lions, Keyword::FirstStrike));
    // The second combat phase comes at once, with no main phase between.
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let s = act(&s, GameAction::pass(P0));
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    assert!(s.stack.is_empty(), "not the first combat phase");
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 16);
}

// ----- Livaan ----------------------------------------------------------------------------

#[test]
fn livaan_pumps_by_the_spells_mana_value() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LIVAAN_CULTIST_OF_TIAMAT])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[EARTH_TREMOR, GRIZZLY_BEARS])
        .build();
    let creature = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(creature.stack.len(), 1);
    let (livaan, lions) = (
        bf(&s, P0, &LIVAAN_CULTIST_OF_TIAMAT),
        bf(&s, P1, &SAVANNAH_LIONS),
    );
    let s = cast(
        &s,
        P0,
        &EARTH_TREMOR,
        vec![obj(lions)],
        Payment::from_pool(),
    );
    for id in [livaan, lions] {
        let (p, t) = pt(&s, id);
        let s = resolve_top(&choose_targets(&s, P0, vec![obj(id)]));
        assert_eq!(pt(&s, id), (p + 4, t));
    }
}

// ----- Loot Dispute ----------------------------------------------------------------------

#[test]
fn loot_dispute_pays_for_attacking_the_player_with_the_initiative() {
    let start = |initiative: Option<PlayerId>| {
        let s = libraries(Scenario::new())
            .battlefield(P0, &[LOOT_DISPUTE, GRIZZLY_BEARS, SAVANNAH_LIONS])
            .permanent(P1, test_jace());
        match initiative {
            Some(p) => s.initiative(p),
            None => s,
        }
        .build()
    };
    for (who, made) in [(None, 0), (Some(P0), 0), (Some(P1), 1)] {
        let s = start(who);
        let both = [bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &SAVANNAH_LIONS)];
        assert_eq!(treasures(&resolve_stack(&swing(&s, &both)), P0), made);
    }
    let s = start(Some(P1));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack_planeswalker(&s, bears, named(&s, P1, "Test Jace"));
    assert!(s.stack.is_empty(), "their planeswalker isn't them");
}

#[test]
fn loot_dispute_makes_a_dragon_for_a_completed_dungeon() {
    let venture = trick("Venture", vec![], Effect::venture());
    let mut s = Scenario::new()
        .library(P0, &[MOUNTAIN; 5])
        .battlefield(P0, &[LOOT_DISPUTE]);
    for _ in 0..4 {
        s = s.card_in_hand(P0, venture.clone());
    }
    let mut s = s.build();
    // Lost Mine of Phandelver: Cave Entrance, Mine Tunnels, Dark Pool,
    // Temple of Dumathoin.
    for room in [None, Some(1), Some(0), None] {
        assert_eq!(count_sub(&s, P0, "Dragon"), 0);
        s = resolve_top(&cast_named(&s, P0, "Venture", vec![]));
        if let Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseDungeon { options, .. },
            ..
        }) = &s.pending
        {
            let mine = options.iter().position(|d| *d == LOST_MINE_OF_PHANDELVER);
            s = option(&s, P0, mine.unwrap());
        }
        if let Some(room) = room {
            s = option(&s, P0, room);
        }
        s = resolve_top(&s);
        if s.pending.is_some() {
            s = keep_all(&s);
        }
    }
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).completed_dungeons.len(), 1);
    let dragons = all_sub(&s, P0, "Dragon");
    assert_eq!(dragons.len(), 1);
    assert_eq!(pt(&s, dragons[0]), (5, 5));
    assert!(s.has_keyword(dragons[0], Keyword::Flying));
}

// ----- Nalfeshnee ------------------------------------------------------------------------

#[test]
fn nalfeshnee_copies_a_creature_spell_cast_from_exile() {
    let s = plenty(libraries(Scenario::new()), P0)
        .battlefield(P0, &[NALFESHNEE])
        .on_adventure(P0, &[FANG_DRAGON_FORKTAIL_SWEEP])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let hand = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(hand.stack.len(), 1, "cast from the hand");
    let card = exiled(&s, &FANG_DRAGON_FORKTAIL_SWEEP);
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let s = resolve_stack(&s);
    let dragons = s.find_all_on_battlefield(P0, &FANG_DRAGON_FORKTAIL_SWEEP);
    assert_eq!(dragons.len(), 2);
    let (tokens, cards): (Vec<_>, Vec<_>) = dragons
        .into_iter()
        .partition(|id| s.object(*id).unwrap().card.is_token);
    assert!(s.has_keyword(tokens[0], Keyword::Haste));
    assert!(!s.has_keyword(cards[0], Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_stack(&s);
    assert_eq!(
        s.find_all_on_battlefield(P0, &FANG_DRAGON_FORKTAIL_SWEEP),
        cards
    );
}

#[test]
fn nalfeshnee_copies_an_instant_with_new_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[NALFESHNEE, WAREHOUSE_THIEF, ORNITHOPTER])
        .library(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 3)
        .build();
    let (thief, thopter) = (bf(&s, P0, &WAREHOUSE_THIEF), bf(&s, P0, &ORNITHOPTER));
    let i = ability_index(&s, thief, "Exile the top");
    let s = resolve_top(&activate(&s, P0, thief, i, vec![], sacrificing(thopter)).unwrap());
    let shock = exiled(&s, &SHOCK);
    let s = cast_from(
        &s,
        P0,
        shock,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P0)]);
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 18));
}

/// Rule 608.2h: countered in response, the spell is still copied.
#[test]
fn nalfeshnee_copies_a_spell_that_was_countered() {
    let counter = trick(
        "Counter",
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::counter(0),
    );
    let s = Scenario::new()
        .battlefield(P0, &[NALFESHNEE])
        .on_adventure(P0, &[YOUNG_RED_DRAGON_BATHE_IN_GOLD])
        .card_in_hand(P0, counter)
        .mana(P0, ManaType::Red, 4)
        .build();
    let card = exiled(&s, &YOUNG_RED_DRAGON_BATHE_IN_GOLD);
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let spell = spell_at(&s, 0);
    let s = resolve_top(&cast_named(&s, P0, "Counter", vec![obj(spell)]));
    let s = resolve_stack(&s);
    let dragon = bf(&s, P0, &YOUNG_RED_DRAGON_BATHE_IN_GOLD);
    assert!(s.object(dragon).unwrap().card.is_token);
    assert!(s.has_keyword(dragon, Keyword::Haste));
}

// ----- Nemesis Phoenix -------------------------------------------------------------------

/// Two opponents are never attacked in a two-player game.
#[test]
fn nemesis_phoenix_stays_dead_against_one_opponent() {
    let s = plenty(libraries(Scenario::new()), P0)
        .battlefield(P0, &[GRIZZLY_BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[NEMESIS_PHOENIX])
        .build();
    let phoenix = s.find_in_graveyard(P0, &NEMESIS_PHOENIX).unwrap();
    let i = ability_index(&s, phoenix, "Return this card");
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = swing(&s, &[bf(&s, P0, &GRIZZLY_BEARS)]);
    assert!(activate(&s, P0, phoenix, i, vec![], Payment::tap(&lands)).is_err());
}

// ----- Pack Attack -----------------------------------------------------------------------

#[test]
fn pack_attack_counts_the_players_attacked() {
    let s = libraries(Scenario::new())
        .battlefield(
            P0,
            &[GRIZZLY_BEARS, SAVANNAH_LIONS, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .permanent(P1, test_jace())
        .hand(P0, &[PACK_ATTACK])
        .build();
    let (bears, lions) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &SAVANNAH_LIONS));
    let pay = || Payment::tap(&s.find_all_on_battlefield(P0, &MOUNTAIN));
    let after = resolve_top(&cast(&swing(&s, &[bears]), P0, &PACK_ATTACK, vec![], pay()));
    assert_eq!(pt(&after, bears), (3, 2));
    assert_eq!(pt(&after, lions), (2, 1), "not attacking");
    assert_eq!(after.player(P0).hand.len(), 1);
    let walked = attack_planeswalker(&s, bears, named(&s, P1, "Test Jace"));
    let after = resolve_top(&cast(&walked, P0, &PACK_ATTACK, vec![], pay()));
    assert_eq!(pt(&after, bears), (2, 2));
    assert_eq!(after.player(P0).hand.len(), 1);
}

// ----- Patron of the Arts, Reckless Barbarian --------------------------------------------

#[test]
fn patron_of_the_arts_pays_twice() {
    let s = Scenario::new()
        .hand(P0, &[PATRON_OF_THE_ARTS, SHOCK])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_stack(&play(&s, P0, &PATRON_OF_THE_ARTS, vec![]));
    assert_eq!(treasures(&s, P0), 1);
    let patron = bf(&s, P0, &PATRON_OF_THE_ARTS);
    let s = resolve_stack(&play(&s, P0, &SHOCK, vec![obj(patron)]));
    assert_eq!(treasures(&s, P0), 2);
}

#[test]
fn reckless_barbarian_becomes_two_red_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[RECKLESS_BARBARIAN])
        .build();
    let barbarian = bf(&s, P0, &RECKLESS_BARBARIAN);
    let s = activate(&s, P0, barbarian, 0, vec![], Payment::default()).unwrap();
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    assert!(s.find_in_graveyard(P0, &RECKLESS_BARBARIAN).is_some());
}

// ----- Spectacular Showdown --------------------------------------------------------------

#[test]
fn spectacular_showdown_goads_what_got_a_counter() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SPECTACULAR_SHOWDOWN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .permanent(
            P1,
            body("Wisp", "Ox", 1, 1).with_keywords(&[Keyword::Hexproof]),
        )
        .build();
    let (bears, lions) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &SAVANNAH_LIONS));
    let wisp = named(&s, P1, "Wisp");
    let one = play(&s, P0, &SPECTACULAR_SHOWDOWN, vec![obj(lions)]);
    assert!(one.has_keyword(lions, Keyword::DoubleStrike) && goaded(&one, lions));
    assert!(!one.has_keyword(bears, Keyword::DoubleStrike) && !goaded(&one, bears));
    let all = resolve_top(&cast(&s, P0, &SPECTACULAR_SHOWDOWN, vec![], overload()));
    for id in [bears, lions, wisp] {
        assert!(all.has_keyword(id, Keyword::DoubleStrike) && goaded(&all, id));
    }
}

/// A creature that can't have counters gets none this way, so it isn't
/// goaded.
#[test]
fn spectacular_showdown_doesnt_goad_what_got_no_counter() {
    let solemn = CardDefinition::enchantment(OracleId::new("test-solemn"), "Solemn", "{0}")
        .with_ability(Ability::Static(StaticAbility::cant_have_counters(
            ObjectFilter::creature(),
            None,
        )));
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SPECTACULAR_SHOWDOWN])
        .permanent(P1, solemn)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = play(&s, P0, &SPECTACULAR_SHOWDOWN, vec![obj(lions)]);
    assert!(!s.has_keyword(lions, Keyword::DoubleStrike) && !goaded(&s, lions));
}

// ----- Swashbuckler Extraordinaire -------------------------------------------------------

#[test]
fn swashbuckler_extraordinaire_sacrifices_treasures_for_double_strike() {
    let s = plenty(libraries(Scenario::new()), P0)
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT, SOL_RING])
        .hand(P0, &[SWASHBUCKLER_EXTRAORDINAIRE, INSPIRED_TINKERING])
        .build();
    let s = resolve_stack(&play(&s, P0, &SWASHBUCKLER_EXTRAORDINAIRE, vec![]));
    assert_eq!(treasures(&s, P0), 1);
    let s = play(&s, P0, &INSPIRED_TINKERING, vec![]);
    let [bears, lions, giant] =
        [&GRIZZLY_BEARS, &SAVANNAH_LIONS, &HILL_GIANT].map(|c| bf(&s, P0, c));
    let asked = resolve_top(&swing(&s, &[bears]));
    let none = choose(&asked, P0, vec![]);
    assert!(none.stack.is_empty() && none.pending.is_none());
    let two = all_sub(&s, P0, "Treasure")[..2].to_vec();
    let s = choose(&asked, P0, two);
    assert_eq!(treasures(&s, P0), 2);
    refuse_target(&s, vec![obj(bears), obj(lions), obj(giant)]);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears), obj(lions)]));
    let double = |id| s.has_keyword(id, Keyword::DoubleStrike);
    assert!(double(bears) && double(lions) && !double(giant));
}

// ----- Thunderwave -----------------------------------------------------------------------

#[test]
fn thunderwave_rolls_its_damage() {
    let s = Scenario::new()
        .hand(P0, &[THUNDERWAVE])
        .permanent(P0, body("Mine", "Ox", 3, 3))
        .permanent(P1, body("Three", "Ox", 3, 3))
        .permanent(P1, body("Seven", "Ox", 7, 7))
        .mana(P0, ManaType::Red, 4)
        .build();
    let (mine, three, seven) = (
        named(&s, P0, "Mine"),
        named(&s, P1, "Three"),
        named(&s, P1, "Seven"),
    );
    let roll = |n| {
        let s = cast(&s, P0, &THUNDERWAVE, vec![], Payment::from_pool());
        resolve_top(&rigged(&s, &[n]))
    };
    let alive = |s: &GameState| [mine, three].map(|id| s.object(id).is_some());
    let low = roll(9);
    assert_eq!(alive(&low), [false, false]);
    assert_eq!(low.object(seven).unwrap().damage, 3);
    let asked = roll(10);
    let spared = choose(&asked, P0, vec![mine]);
    assert_eq!(alive(&spared), [true, false]);
    assert_eq!(spared.object(mine).unwrap().damage, 0);
    let none = choose(&asked, P0, vec![]);
    assert_eq!(alive(&none), [false, false]);
    let best = roll(20);
    assert_eq!(alive(&best), [true, false]);
    assert_eq!(best.object(seven).unwrap().damage, 6);
}

// ----- Wand of Wonder --------------------------------------------------------------------

#[test]
fn wand_of_wonder_casts_the_opponents_first_instant() {
    let s = Scenario::new()
        .battlefield(P0, &[WAND_OF_WONDER])
        .library(P1, &[GRIZZLY_BEARS, FOREST, SHOCK, SHOCK, MOUNTAIN])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = use_ability(&s, P0, &WAND_OF_WONDER, "{4}", vec![]).unwrap();
    for roll in [3, 20] {
        let s = resolve_top(&rigged(&s, &[roll]));
        let exile: Vec<_> = s
            .exile
            .iter()
            .map(|id| &s.object(*id).unwrap().card.name)
            .collect();
        assert_eq!(exile, ["Shock"], "the rest went back");
        assert_eq!(s.player(P1).library.len(), 4);
        let shock = exiled(&s, &SHOCK);
        let cast = cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).unwrap();
        assert!(cast.pending.is_none(), "one card, however high the roll");
        let s = resolve_stack(&cast);
        assert_eq!(s.player(P1).life, 18);
        assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
    }
}

/// An adventurer creature card isn't an instant or sorcery card; a library
/// without one is exiled and shuffled back whole.
#[test]
fn wand_of_wonder_finds_nothing_in_a_library_without_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[WAND_OF_WONDER])
        .library(P1, &[FANG_DRAGON_FORKTAIL_SWEEP, FOREST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = use_ability(&s, P0, &WAND_OF_WONDER, "{4}", vec![]).unwrap();
    let s = resolve_top(&s);
    assert!(s.pending.is_none() && s.exile.is_empty());
    assert_eq!(s.player(P1).library.len(), 2);
}

// ----- Wild Magic Surge ------------------------------------------------------------------

#[test]
fn wild_magic_surge_finds_a_permanent_card_sharing_a_type() {
    let start = |on: OracleId| {
        let s = Scenario::new()
            .hand(P0, &[WILD_MAGIC_SURGE])
            .battlefield(P0, &[FOREST])
            .battlefield(P1, std::slice::from_ref(&on))
            .library(P1, &[SHOCK, MOUNTAIN, SOL_RING, GRIZZLY_BEARS, FOREST])
            .mana(P0, ManaType::Red, 2)
            .build();
        let target = bf(&s, P1, &on);
        let mine = vec![obj(bf(&s, P0, &FOREST))];
        assert!(try_cast(&s, P0, &WILD_MAGIC_SURGE, mine, Payment::from_pool()).is_err());
        play(&s, P0, &WILD_MAGIC_SURGE, vec![obj(target)])
    };
    // An artifact creature: the artifact comes first.
    let s = start(ORNITHOPTER);
    assert!(s.find_in_graveyard(P1, &ORNITHOPTER).is_some());
    bf(&s, P1, &SOL_RING);
    assert_eq!(s.player(P1).library.len(), 4);
    assert!(find_in_library(&s, P1, &SHOCK).is_some());
    bf(&start(SAVANNAH_LIONS), P1, &GRIZZLY_BEARS);
    bf(&start(ISLAND), P1, &MOUNTAIN);
    // Not destroyed, it still names its types.
    let s = start(DARKSTEEL_MYR);
    bf(&s, P1, &DARKSTEEL_MYR);
    bf(&s, P1, &SOL_RING);
}

// ----- Wrathful Red Dragon ---------------------------------------------------------------

#[test]
fn wrathful_red_dragons_dragons_pass_on_their_damage() {
    let bolt = trick("Bolt", vec![TargetSpec::any_target()], Effect::damage(3, 0));
    let s = Scenario::new()
        .battlefield(P0, &[WRATHFUL_RED_DRAGON, YOUNG_RED_DRAGON_BATHE_IN_GOLD])
        .permanent(P0, body("Mine", "Ox", 4, 4))
        .permanent(P1, body("Ox", "Ox", 4, 4))
        .permanent(P1, body("Whelp", "Dragon", 4, 4))
        .permanent(P1, test_jace())
        .card_in_hand(P0, bolt)
        .build();
    let hit = |id| resolve_top(&cast_named(&s, P0, "Bolt", vec![obj(id)]));
    for other in [named(&s, P0, "Mine"), named(&s, P1, "Whelp")] {
        assert!(hit(other).pending.is_none(), "not a Dragon of yours");
    }
    // The Dragon that died of it deals the damage.
    let s2 = hit(bf(&s, P0, &YOUNG_RED_DRAGON_BATHE_IN_GOLD));
    refuse_target(&s2, vec![obj(named(&s, P1, "Whelp"))]);
    refuse_target(&s2, vec![obj(bf(&s, P0, &WRATHFUL_RED_DRAGON))]);
    let ox = named(&s, P1, "Ox");
    let burnt = resolve_top(&choose_targets(&s2, P0, vec![obj(ox)]));
    assert_eq!(burnt.object(ox).unwrap().damage, 3);
    let faced = resolve_top(&choose_targets(&s2, P0, vec![Target::Player(P1)]));
    assert_eq!(faced.player(P1).life, 17);
    choose_targets(&s2, P0, vec![obj(named(&s, P1, "Test Jace"))]);
}

/// Damage dealt at once by several sources is one trigger, for the total.
#[test]
fn wrathful_red_dragon_triggers_once_for_all_its_blockers() {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[WRATHFUL_RED_DRAGON])
        .permanent(
            P1,
            body("One", "Bird", 1, 1).with_keywords(&[Keyword::Flying]),
        )
        .permanent(
            P1,
            body("Two", "Bird", 2, 2).with_keywords(&[Keyword::Flying]),
        )
        .build();
    let dragon = bf(&s, P0, &WRATHFUL_RED_DRAGON);
    let blockers = [named(&s, P1, "One"), named(&s, P1, "Two")].map(|b| (b, dragon));
    let s = to_declare_blockers(&swing(&s, &[dragon]));
    let s = try_declare_blocks(&s, P1, &blockers).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(s.pending.is_none() && s.stack.is_empty(), "just one");
    assert_eq!(s.player(P1).life, 17);
}

// ----- Wyll's Reversal -------------------------------------------------------------------

#[test]
fn wylls_reversal_redirects_and_on_fifteen_copies() {
    let bolt = trick("Bolt", vec![TargetSpec::any_target()], Effect::damage(3, 0));
    let gain = trick("Gain", vec![], Effect::gain_life(3));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[WYLLS_REVERSAL])
        .card_in_hand(P1, bolt)
        .card_in_hand(P1, gain)
        .mana(P0, ManaType::Red, 3)
        .build();
    let untargeted = cast_named(&s, P1, "Gain", vec![]);
    let untargeted = act(&untargeted, GameAction::pass(P1));
    let spell = vec![obj(spell_at(&untargeted, 0))];
    assert!(
        try_cast(
            &untargeted,
            P0,
            &WYLLS_REVERSAL,
            spell,
            Payment::from_pool()
        )
        .is_err()
    );

    let s = act(
        &cast_named(&s, P1, "Bolt", vec![Target::Player(P0)]),
        GameAction::pass(P1),
    );
    let spell = spell_at(&s, 0);
    let s = cast(
        &s,
        P0,
        &WYLLS_REVERSAL,
        vec![obj(spell)],
        Payment::from_pool(),
    );
    let at = |p| vec![Target::Player(p)];
    // 11 + 3 is 14: only new targets.
    let low = resolve_top(&rigged(&s, &[11]));
    let low = choose_targets(&low, P0, at(P1));
    assert_eq!(low.stack.len(), 1);
    assert_eq!(resolve_stack(&low).player(P1).life, 17);
    // 12 + 3 is 15: and a copy, with its own new targets.
    let high = resolve_top(&rigged(&s, &[12]));
    let high = choose_targets(&high, P0, at(P1));
    let high = choose_targets(&high, P0, at(P0));
    assert_eq!(high.stack.len(), 2);
    let high = resolve_stack(&high);
    assert_eq!((high.player(P0).life, high.player(P1).life), (17, 17));
}

#[test]
fn wylls_reversal_copies_an_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[PRODIGAL_SORCERER])
        .hand(P0, &[WYLLS_REVERSAL])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = use_ability(&s, P0, &PRODIGAL_SORCERER, "{T}", vec![Target::Player(P1)]).unwrap();
    let ability = s.stack[0].ability_id.unwrap();
    let s = cast(
        &s,
        P0,
        &WYLLS_REVERSAL,
        vec![obj(ability)],
        Payment::from_pool(),
    );
    let mut s = resolve_top(&rigged(&s, &[20]));
    while s.pending.is_some() {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    assert_eq!(s.stack.len(), 2);
    assert_eq!(resolve_stack(&s).player(P1).life, 18);
}

// ----- You've Been Caught Stealing -------------------------------------------------------

#[test]
fn threaten_the_merchant_makes_each_creature_block() {
    let s = libraries(Scenario::new())
        .hand(P0, &[YOUVE_BEEN_CAUGHT_STEALING])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let (bears, lions) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &SAVANNAH_LIONS));
    let s = cast_mode(
        &s,
        P0,
        &YOUVE_BEEN_CAUGHT_STEALING,
        vec![],
        Payment::from_pool(),
        Some(0),
    );
    let s = to_declare_blockers(&swing(&resolve_top(&s), &[bears]));
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(lions, bears)]).is_ok());
}

#[test]
fn bribe_the_guards_pays_for_an_opponent_dealt_damage() {
    for (at, made) in [(Some(P1), 1), (Some(P0), 0), (None, 0)] {
        let s = Scenario::new()
            .hand(P0, &[YOUVE_BEEN_CAUGHT_STEALING, SHOCK])
            .mana(P0, ManaType::Red, 3)
            .build();
        let s = match at {
            Some(p) => play(&s, P0, &SHOCK, vec![Target::Player(p)]),
            None => s,
        };
        let s = cast_mode(
            &s,
            P0,
            &YOUVE_BEEN_CAUGHT_STEALING,
            vec![],
            Payment::from_pool(),
            Some(1),
        );
        assert_eq!(treasures(&resolve_top(&s), P0), made);
    }
}

// ----- Backgrounds -----------------------------------------------------------------------

/// None of our games has a commander, so the real cards give nothing.
#[test]
fn backgrounds_do_nothing_without_a_commander() {
    for card in [
        DRAGON_CULTIST,
        GUILD_ARTISAN,
        PASSIONATE_ARCHAEOLOGIST,
        POPULAR_ENTERTAINER,
        STREET_URCHIN,
        TAVERN_BRAWLER,
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[card, GRIZZLY_BEARS])
            .build();
        assert!(s.abilities_of(bf(&s, P0, &GRIZZLY_BEARS)).is_empty());
    }
}

#[test]
fn dragon_cultist_wants_five_damage_from_one_source() {
    let ping = |n| {
        trick(
            &format!("Ping {n}"),
            vec![TargetSpec::any_target()],
            Effect::damage(n, 0),
        )
    };
    let dragons = |spells: &[i32]| {
        let mut s = libraries(Scenario::new())
            .battlefield(P0, &[GRIZZLY_BEARS])
            .permanent(P0, with_commanders(&DRAGON_CULTIST));
        for n in spells {
            s = s.card_in_hand(P0, ping(*n));
        }
        let mut s = s.build();
        for n in spells {
            s = resolve_top(&cast_named(
                &s,
                P0,
                &format!("Ping {n}"),
                vec![Target::Player(P1)],
            ));
        }
        let s = through_end_step(&s);
        count_sub(&s, P0, "Dragon")
    };
    assert_eq!(dragons(&[3, 4]), 0, "two sources");
    assert_eq!(dragons(&[5]), 1);
    // A 3/3 double striker's two hits are one source's (ruling).
    let striker = body("Striker", "Ox", 3, 3).with_keywords(&[Keyword::DoubleStrike]);
    let s = libraries(Scenario::new())
        .permanent(P0, with_commanders(&DRAGON_CULTIST))
        .permanent(P0, striker)
        .build();
    let s = swing(&s, &[named(&s, P0, "Striker")]);
    let s = through_end_step(&s);
    assert_eq!(s.player(P1).life, 14);
    let dragon = all_sub(&s, P0, "Dragon")[0];
    assert_eq!(pt(&s, dragon), (4, 4));
    assert!(s.has_keyword(dragon, Keyword::Flying));
}

#[test]
fn guild_artisan_pays_for_attacking_the_opponent() {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P0, with_commanders(&GUILD_ARTISAN))
        .permanent(P1, test_jace())
        .life(P0, 30)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    // Your own life total isn't compared (ruling).
    assert_eq!(treasures(&resolve_stack(&swing(&s, &[bears])), P0), 2);
    let s = attack_planeswalker(&s, bears, named(&s, P1, "Test Jace"));
    assert!(s.stack.is_empty());
}

#[test]
fn passionate_archaeologist_burns_for_spells_from_exile() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SAVANNAH_LIONS])
        .permanent(P0, with_commanders(&PASSIONATE_ARCHAEOLOGIST))
        .on_adventure(P0, &[FANG_DRAGON_FORKTAIL_SWEEP])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let hand = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(hand.stack.len(), 1);
    let card = exiled(&s, &FANG_DRAGON_FORKTAIL_SWEEP);
    let mut s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    assert_eq!(resolve_top(&s).player(P1).life, 13);
}

#[test]
fn popular_entertainer_goads_a_creature_of_the_player_hit() {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P0, with_commanders(&POPULAR_ENTERTAINER))
        .battlefield(P1, &[SAVANNAH_LIONS, HILL_GIANT])
        .build();
    let (bears, lions) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &SAVANNAH_LIONS));
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    refuse_target(&s, vec![obj(bears)]);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(lions)]));
    assert!(goaded(&s, lions));
}

#[test]
fn street_urchin_throws_things() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING])
        .permanent(P0, with_commanders(&STREET_URCHIN))
        .mana(P0, ManaType::Red, 1)
        .build();
    let (bears, ring) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &SOL_RING));
    let i = ability_index(&s, bears, "deals 1 damage");
    let at = || vec![Target::Player(P1)];
    assert!(activate(&s, P0, bears, i, at(), sacrificing(bears)).is_err());
    let s = resolve_top(&activate(&s, P0, bears, i, at(), sacrificing(ring)).unwrap());
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn tavern_brawler_exiles_a_card_to_grow_and_to_play() {
    let mut s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .permanent(P0, with_commanders(&TAVERN_BRAWLER))
            .battlefield(P1, &[SAVANNAH_LIONS])
            .library(P0, &[EARTH_TREMOR]),
        P0,
    );
    // Earth Tremor on top.
    let tremor = find_in_library(&s, P0, &EARTH_TREMOR).unwrap();
    let library = &mut s.player_mut(P0).library;
    library.retain(|id| *id != tremor);
    library.insert(0, tremor);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, bears), (6, 2));
    let tremor = exiled(&s, &EARTH_TREMOR);
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let lions = vec![obj(bf(&s, P1, &SAVANNAH_LIONS))];
    let cast_it = |s: &GameState| cast_from(s, P0, tremor, lions.clone(), Payment::tap(&lands));
    assert!(cast_it(&s).is_ok());
    let later = advance_until(&s, |s| s.turn.active_player == P1 && s.priority == Some(P0));
    assert!(cast_it(&later).is_err());
}

#[test]
fn elturel_survivors_count_the_defending_players_lands_while_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[ELTUREL_SURVIVORS, MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let it = bf(&s, P0, &ELTUREL_SURVIVORS);
    assert_eq!(pt(&s, it), (0, 4));
    let s = swing(&s, &[it]);
    assert_eq!(pt(&s, it), (2, 4));
}

#[test]
fn firbolg_flutist_borrows_a_creature_with_haste_and_myriad() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FIRBOLG_FLUTIST])
        .mana(P0, ManaType::Red, 6)
        .unknown_library(P1, 3)
        .build();
    let mut s = s;
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    s.object_mut(bears).unwrap().tapped = true;
    let s = resolve_top(&cast(
        &s,
        P0,
        &FIRBOLG_FLUTIST,
        vec![],
        Payment::from_pool(),
    ));
    let flutist = bf(&s, P0, &FIRBOLG_FLUTIST);
    // Not one you control.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(flutist)]
            },
            &ApplyFlags::default()
        )
        .is_err()
    );
    let s = resolve_stack(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(s.object(bears).unwrap().controller, P0);
    assert!(!s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[bears], P1);
    assert_eq!(s.stack.len(), 1, "myriad");
    let later = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(later.object(bears).unwrap().controller, P1);
    assert!(later.abilities_of(bears).is_empty());
}

#[test]
fn genasi_enforcers_pump_only_their_namesakes() {
    let s = Scenario::new()
        .battlefield(P0, &[GENASI_ENFORCERS, GENASI_ENFORCERS, GRIZZLY_BEARS])
        .battlefield(P1, &[GENASI_ENFORCERS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mine = s.find_all_on_battlefield(P0, &GENASI_ENFORCERS);
    let i = ability_index(&s, mine[0], "named Genasi Enforcers");
    let s = resolve_top(&activate(&s, P0, mine[0], i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((pt(&s, mine[0]), pt(&s, mine[1])), ((2, 3), (2, 3)));
    assert_eq!(pt(&s, bf(&s, P1, &GENASI_ENFORCERS)), (1, 3));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
}

#[test]
fn gnoll_war_band_costs_less_once_the_opponent_was_dealt_damage() {
    let castable = |victim: PlayerId| {
        let s = Scenario::new()
            .hand(P0, &[GNOLL_WAR_BAND, SHOCK])
            .mana(P0, ManaType::Red, 6)
            .build();
        let at = vec![Target::Player(victim)];
        let s = resolve_top(&cast(&s, P0, &SHOCK, at, Payment::from_pool()));
        // Five red mana left.
        let band = s.find_in_hand(P0, &GNOLL_WAR_BAND).unwrap();
        cast_from(&s, P0, band, vec![], Payment::from_pool()).is_ok()
    };
    assert!(castable(P1), "{{4}}{{R}}");
    assert!(!castable(P0), "you aren't an opponent");
}

/// Laelia, the Blade Reforged: cards exiled one after another ("exile cards
/// from the top of your library until ...") are put into exile one by one,
/// so she gets a counter for each.
#[test]
fn laelia_gets_a_counter_for_each_card_cascade_exiles() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LAELIA_THE_BLADE_REFORGED])
        .hand(P0, &[BLOODBRAID_ELF])
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let mut s = cast(&s, P0, &BLOODBRAID_ELF, vec![], Payment::from_pool());
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(pt(&s, bf(&s, P0, &LAELIA_THE_BLADE_REFORGED)), (5, 5));
}
