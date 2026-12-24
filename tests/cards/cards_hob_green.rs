//! Behaviour tests for the green The Hobbit (HOB) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// A triggered ability waiting for its target: the target is chosen (when
/// there was a choice to make) and the ability resolves.
fn target_and_resolve(s: &GameState, targets: Vec<Target>) -> GameState {
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    };
    resolve_top(&s)
}

/// The first card with this oracle id in P0's library.
fn in_library(s: &GameState, card: &OracleId) -> Option<ObjectId> {
    s.player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Plays a Forest from P0's hand (for landfall).
fn play_forest(s: &GameState) -> GameState {
    play_land(s, P0, &FOREST)
}

// ----- Attercop -------------------------------------------------------------

/// "Reach, deathtouch. Landfall — Whenever a land you control enters, this
/// creature gets +1/+1 until end of turn."
#[test]
fn attercop_grows_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[ATTERCOP])
        .hand(P0, &[FOREST])
        .build();
    let spider = s.find_on_battlefield(P0, &ATTERCOP).unwrap();
    assert!(s.has_keyword(spider, Keyword::Reach));
    assert!(s.has_keyword(spider, Keyword::Deathtouch));
    let s = resolve_top(&play_forest(&s));
    assert_eq!(pt(&s, spider), (Some(3), Some(2)));
}

// ----- Bejeweled Warg -------------------------------------------------------

/// "Whenever this creature deals combat damage to a player, choose one —
/// put a +1/+1 counter on target Wolf you control; or create a Treasure."
#[test]
fn bejeweled_warg_counter_or_treasure_on_combat_damage() {
    for mode in [0, 1] {
        let mut g = Game::from(
            Scenario::new()
                .step(Step::DeclareAttackers)
                .battlefield(P0, &[BEJEWELED_WARG]),
        );
        let warg = g.bf(P0, &BEJEWELED_WARG);
        assert!(g.s.has_keyword(warg, Keyword::Trample));
        g.attack(P0, &[warg], P1);
        g.advance_to(1, Step::CombatDamage);
        assert_eq!(g.life(P1), 17);
        assert!(matches!(g.s.pending, Some(Decision::TriggerMode { .. })));
        g.act(GameAction::ChooseOption {
            player: P0,
            option: mode,
        });
        g.s = target_and_resolve(&g.s, vec![obj(warg)]);
        let treasure = g.s.find_on_battlefield_named(P0, "Treasure Token");
        if mode == 0 {
            assert_eq!(plus_counters(&g.s, warg), 1);
            assert!(treasure.is_none());
        } else {
            assert_eq!(plus_counters(&g.s, warg), 0);
            assert!(treasure.is_some());
        }
    }
}

// ----- Beorn, Reluctant Host // Till and Tend --------------------------------

/// Till and Tend: "You may play an additional land this turn." Then Beorn,
/// a 5/5 trampler, may be cast from exile (rule 716.3d).
#[test]
fn till_and_tend_gives_an_extra_land_then_beorn_is_cast_from_exile() {
    let s = Scenario::new()
        .hand(P0, &[BEORN_RELUCTANT_HOST_TILL_AND_TEND, FOREST, FOREST])
        .mana(P0, ManaType::Green, 7)
        .build();
    let card = s
        .find_in_hand(P0, &BEORN_RELUCTANT_HOST_TILL_AND_TEND)
        .unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = play_forest(&play_forest(&s));
    assert_eq!(s.find_all_on_battlefield(P0, &FOREST).len(), 2);
    let exiled = exiled(&s, &BEORN_RELUCTANT_HOST_TILL_AND_TEND);
    let s = resolve_top(&cast_from(&s, P0, exiled, vec![], Payment::from_pool()).unwrap());
    let beorn = s
        .find_on_battlefield(P0, &BEORN_RELUCTANT_HOST_TILL_AND_TEND)
        .unwrap();
    assert_eq!(pt(&s, beorn), (Some(5), Some(5)));
    assert!(s.has_keyword(beorn, Keyword::Trample));
}

#[test]
fn without_till_and_tend_only_one_land() {
    let s = Scenario::new().hand(P0, &[FOREST, FOREST]).build();
    let s = play_forest(&s);
    let second = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, second).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Beorn the Fierce -----------------------------------------------------

/// "Other Bears you control get +2/+2. At the beginning of combat on your
/// turn, put a trample counter on up to one target creature you control.
/// It becomes a Bear in addition to its other types. Then if you control
/// three or more Bears, draw two cards."
#[test]
fn beorn_the_fierce_makes_a_bear_and_draws_with_three_bears() {
    let mut g = Game::from(
        Scenario::new()
            .battlefield(P0, &[BEORN_THE_FIERCE, BEAR_CUB, LLANOWAR_ELVES])
            .library(P0, &[FOREST; 3]),
    );
    let cub = g.bf(P0, &BEAR_CUB);
    let elves = g.bf(P0, &LLANOWAR_ELVES);
    assert_eq!(pt(&g.s, cub), (Some(4), Some(4)));
    assert_eq!(pt(&g.s, elves), (Some(1), Some(1)));
    g.pass();
    g.pass();
    assert_eq!(g.s.turn.step, Step::BeginningOfCombat);
    g.s = target_and_resolve(&g.s, vec![obj(elves)]);
    assert!(g.s.has_keyword(elves, Keyword::Trample));
    assert!(
        g.s.characteristics(elves)
            .unwrap()
            .subtypes
            .contains(&"Bear".to_string())
    );
    assert_eq!(pt(&g.s, elves), (Some(3), Some(3)), "another Bear now");
    assert_eq!(g.s.player(P0).hand.len(), 2, "three Bears: draw two");
}

#[test]
fn beorn_the_fierce_with_no_target_and_too_few_bears_draws_nothing() {
    let mut g = Game::from(
        Scenario::new()
            .battlefield(P0, &[BEORN_THE_FIERCE])
            .library(P0, &[FOREST; 3]),
    );
    g.pass();
    g.pass();
    g.s = target_and_resolve(&g.s, vec![]);
    assert!(g.s.stack.is_empty());
    assert_eq!(g.s.player(P0).hand.len(), 0);
}

// ----- Beorn's Hospitality --------------------------------------------------

#[test]
fn beorns_hospitality_landfall_puts_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[BEORNS_HOSPITALITY, BEAR_CUB])
        .hand(P0, &[FOREST])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = target_and_resolve(&play_forest(&s), vec![obj(cub)]);
    assert_eq!(plus_counters(&s, cub), 1);
}

/// "{5}{G}{G}: This enchantment becomes a Bear creature ... and gains
/// 'This creature's power and toughness are each equal to the number of
/// lands you control.' (This effect doesn't end.)"
#[test]
fn beorns_hospitality_becomes_a_bear_sized_by_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[BEORNS_HOSPITALITY, FOREST, FOREST, FOREST])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Green, 7)
        .build();
    let hosp = s.find_on_battlefield(P0, &BEORNS_HOSPITALITY).unwrap();
    let s = resolve_top(&activate(&s, P0, hosp, 1, vec![], Payment::from_pool()).unwrap());
    let c = s.characteristics(hosp).unwrap();
    assert!(c.types.contains(&CardType::Creature));
    assert!(c.types.contains(&CardType::Enchantment));
    assert!(c.subtypes.contains(&"Bear".to_string()));
    assert_eq!(pt(&s, hosp), (Some(3), Some(3)));
    // Its own landfall targets it; it grows with the land and the counter.
    let s = target_and_resolve(&play_forest(&s), vec![obj(hosp)]);
    assert_eq!(pt(&s, hosp), (Some(5), Some(5)));
    // The effect doesn't end.
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(
        s.characteristics(hosp)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
}

// ----- Boughside Wanderers --------------------------------------------------

#[test]
fn boughside_wanderers_finds_a_permanent_card() {
    let s = Scenario::new()
        .hand(P0, &[BOUGHSIDE_WANDERERS])
        .library(P0, &[LIGHTNING_BOLT, BEAR_CUB, CANCEL, FOREST, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BOUGHSIDE_WANDERERS,
        vec![],
        Payment::from_pool(),
    )));
    let cub = s.player(P0).library[1];
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 4);
    assert_eq!(
        s.object(library[0]).unwrap().card.oracle_id,
        Some(SERRA_ANGEL),
        "the rest went to the bottom"
    );
}

#[test]
fn boughside_wanderers_landfall_gives_plus_two() {
    let s = Scenario::new()
        .battlefield(P0, &[BOUGHSIDE_WANDERERS])
        .hand(P0, &[FOREST])
        .build();
    let w = s.find_on_battlefield(P0, &BOUGHSIDE_WANDERERS).unwrap();
    let s = resolve_top(&play_forest(&s));
    assert_eq!(pt(&s, w), (Some(6), Some(6)));
}

// ----- Cantankerous Keepers -------------------------------------------------

/// Affinity for Elves; "When this creature enters, mill four cards, then
/// put all Elf cards from among them into your hand."
#[test]
fn cantankerous_keepers_costs_less_and_keeps_milled_elves() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES])
        .hand(P0, &[CANTANKEROUS_KEEPERS])
        .library(
            P0,
            &[LLANOWAR_ELVES, FOREST, BEAR_CUB, LLANOWAR_ELVES, CANCEL],
        )
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CANTANKEROUS_KEEPERS,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &CANTANKEROUS_KEEPERS).is_some());
    let hand = &s.player(P0).hand;
    assert_eq!(hand.len(), 2);
    assert!(
        hand.iter()
            .all(|id| s.object(*id).unwrap().card.oracle_id == Some(LLANOWAR_ELVES))
    );
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Dancing from Dark to Dawn --------------------------------------------

#[test]
fn dancing_from_dark_to_dawn_puts_mana_value_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[DANCING_FROM_DARK_TO_DAWN, BEAR_CUB])
        .hand(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool());
    let s = target_and_resolve(&s, vec![obj(cub)]);
    assert_eq!(plus_counters(&s, cub), 5);
}

#[test]
fn dancing_from_dark_to_dawn_landfall_makes_a_bear() {
    let s = Scenario::new()
        .battlefield(P0, &[DANCING_FROM_DARK_TO_DAWN])
        .hand(P0, &[FOREST])
        .build();
    let s = resolve_top(&play_forest(&s));
    let bear = s
        .find_on_battlefield_named(P0, "Bear Token")
        .expect("a Bear");
    assert_eq!(pt(&s, bear), (Some(2), Some(2)));
    assert_eq!(s.characteristics(bear).unwrap().colors, vec![Color::Green]);
}

// ----- Down in the Valley ---------------------------------------------------

#[test]
fn down_in_the_valley_chapter_one_finds_a_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[DOWN_IN_THE_VALLEY])
        .library(P0, &[BEAR_CUB, FOREST, BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &DOWN_IN_THE_VALLEY,
        vec![],
        Payment::from_pool(),
    )));
    let forest = in_library(&s, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Chapter II: the Saga gains a landfall ability making 1/1 Elves.
#[test]
fn down_in_the_valley_chapter_two_gains_landfall() {
    let mut g = Game::from(
        Scenario::new()
            // It's placed with its first lore counter (rule 715.3a).
            .battlefield(P0, &[DOWN_IN_THE_VALLEY])
            .hand(P0, &[FOREST])
            .step(Step::Draw),
    );
    g.pass();
    g.pass();
    g.resolve_top();
    assert!(g.s.find_on_battlefield_named(P0, "Elf Token").is_none());
    g.s = resolve_top(&play_forest(&g.s));
    let elf =
        g.s.find_on_battlefield_named(P0, "Elf Token")
            .expect("an Elf");
    assert_eq!(pt(&g.s, elf), (Some(1), Some(1)));
}

/// Chapters III and IV: Elves get +1/+0 and vigilance until end of turn.
#[test]
fn down_in_the_valley_chapter_three_pumps_elves() {
    let mut g = Game::from(
        Scenario::new()
            .battlefield(P0, &[DOWN_IN_THE_VALLEY, LLANOWAR_ELVES, BEAR_CUB])
            .counters(P0, &DOWN_IN_THE_VALLEY, CounterKind::lore(), 1)
            .step(Step::Draw),
    );
    g.pass();
    g.pass();
    g.resolve_top();
    let elves = g.bf(P0, &LLANOWAR_ELVES);
    let cub = g.bf(P0, &BEAR_CUB);
    assert_eq!(pt(&g.s, elves), (Some(2), Some(1)));
    assert!(g.s.has_keyword(elves, Keyword::Vigilance));
    assert_eq!(pt(&g.s, cub), (Some(2), Some(2)));
    assert!(!g.s.has_keyword(cub, Keyword::Vigilance));
}

// ----- Galion, Elvenking's Butler -------------------------------------------

#[test]
fn galion_sets_another_creatures_base_power_and_toughness() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GALION_ELVENKINGS_BUTLER, LLANOWAR_ELVES]),
    );
    let galion = g.bf(P0, &GALION_ELVENKINGS_BUTLER);
    let elves = g.bf(P0, &LLANOWAR_ELVES);
    g.attack(P0, &[galion], P1);
    g.s = target_and_resolve(&g.s, vec![obj(elves)]);
    assert_eq!(pt(&g.s, elves), (Some(4), Some(4)));
}

// ----- Gigantic Big Bear ----------------------------------------------------

#[test]
fn gigantic_big_bear_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[GIGANTIC_BIG_BEAR])
        .hand(P1, &[CANCEL])
        .mana(P0, ManaType::Green, 7)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P0, &GIGANTIC_BIG_BEAR, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = cast(&s, P1, &CANCEL, vec![obj(spell)], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let bear = s.find_on_battlefield(P0, &GIGANTIC_BIG_BEAR).unwrap();
    assert!(s.has_keyword(bear, Keyword::Hexproof));
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert_eq!(pt(&s, bear), (Some(10), Some(7)));
}

// ----- Guardian of the Halls ------------------------------------------------

#[test]
fn guardian_of_the_halls_gets_three_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[GUARDIAN_OF_THE_HALLS])
        .mana(P0, ManaType::Green, 7)
        .build();
    let g = s.find_on_battlefield(P0, &GUARDIAN_OF_THE_HALLS).unwrap();
    assert!(s.has_keyword(g, Keyword::Trample));
    let s = resolve_top(&activate(&s, P0, g, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, g), (Some(5), Some(5)));
}

// ----- Little Bear ----------------------------------------------------------

/// "Untap another target creature you control. If that creature is a
/// Bear, put a +1/+1 counter on it."
#[test]
fn little_bear_untaps_and_rewards_a_bear() {
    for (target, bear) in [(BEAR_CUB, true), (LLANOWAR_ELVES, false)] {
        let s = Scenario::new()
            .battlefield_tapped(P0, &[BEAR_CUB, LLANOWAR_ELVES])
            .hand(P0, &[LITTLE_BEAR])
            .mana(P0, ManaType::Green, 3)
            .build();
        let t = s.find_on_battlefield(P0, &target).unwrap();
        let s = resolve_top(&cast(&s, P0, &LITTLE_BEAR, vec![], Payment::from_pool()));
        let s = target_and_resolve(&s, vec![obj(t)]);
        assert!(!s.object(t).unwrap().tapped);
        assert_eq!(plus_counters(&s, t), u32::from(bear));
    }
}

#[test]
fn little_bear_has_flash() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[LITTLE_BEAR])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(&s, P0, &LITTLE_BEAR, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &LITTLE_BEAR).is_some());
}

// ----- Mirkwood Pathmaker ---------------------------------------------------

#[test]
fn mirkwood_pathmaker_is_as_big_as_your_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRKWOOD_PATHMAKER, FOREST, FOREST, FOREST])
        .battlefield(P1, &[FOREST])
        .build();
    let m = s.find_on_battlefield(P0, &MIRKWOOD_PATHMAKER).unwrap();
    assert_eq!(pt(&s, m), (Some(3), Some(3)));
}

// ----- Nasty Little Rabbit --------------------------------------------------

#[test]
fn nasty_little_rabbit_grows_while_ferocious() {
    for (others, counters) in [(vec![ORDINARY_BEAR], 1), (vec![BEAR_CUB], 0)] {
        let mut g = Game::from(
            Scenario::new()
                .battlefield(P0, &[NASTY_LITTLE_RABBIT])
                .battlefield(P0, &others),
        );
        let rabbit = g.bf(P0, &NASTY_LITTLE_RABBIT);
        g.pass();
        g.pass();
        assert_eq!(g.s.turn.step, Step::BeginningOfCombat);
        if counters == 1 {
            g.resolve_top();
        } else {
            assert!(g.s.stack.is_empty());
        }
        assert_eq!(plus_counters(&g.s, rabbit), counters);
    }
}

// ----- The Notary Hobbits ---------------------------------------------------

#[test]
fn the_notary_hobbits_copy_themselves() {
    let s = Scenario::new()
        .hand(P0, &[THE_NOTARY_HOBBITS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &THE_NOTARY_HOBBITS,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.stack.is_empty(), "the tokens' own trigger doesn't happen");
    let hobbits = s.find_all_on_battlefield(P0, &THE_NOTARY_HOBBITS);
    assert_eq!(hobbits.len(), 3);
    let tokens: Vec<_> = hobbits
        .iter()
        .filter(|id| s.object(**id).unwrap().card.is_token)
        .collect();
    assert_eq!(tokens.len(), 2);
    for t in &tokens {
        assert!(!s.characteristics(**t).unwrap().is_legendary());
    }
}

/// "{T}: Add {C} for each Halfling you control."
#[test]
fn the_notary_hobbits_tap_for_each_halfling() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[THE_NOTARY_HOBBITS, BILBO_BAGGINS_BURGLAR_TAKE_A_GLANCE],
        )
        .build();
    let hobbits = s.find_on_battlefield(P0, &THE_NOTARY_HOBBITS).unwrap();
    let s = activate(&s, P0, hobbits, 1, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
}

// ----- Old Fat Spider -------------------------------------------------------

#[test]
fn old_fat_spider_draws_when_an_opponent_targets_it() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[OLD_FAT_SPIDER])
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST])
        .mana(P1, ManaType::Red, 1)
        .build();
    let spider = s.find_on_battlefield(P0, &OLD_FAT_SPIDER).unwrap();
    assert!(s.has_keyword(spider, Keyword::Reach));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(spider)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the draw trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn old_fat_spider_cant_be_blocked_by_small_creatures() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[OLD_FAT_SPIDER])
            .battlefield(P1, &[BEAR_CUB, ORDINARY_BEAR]),
    );
    let spider = g.bf(P0, &OLD_FAT_SPIDER);
    let cub = g.bf(P1, &BEAR_CUB);
    let big = g.bf(P1, &ORDINARY_BEAR);
    g.attack(P0, &[spider], P1);
    g.advance_to(1, Step::DeclareBlockers);
    g.rejected(
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: cub,
                attacker: spider,
            }],
        )
        .build(),
    );
    g.block(P1, &[(big, spider)]);
}

// ----- Ordinary Bear --------------------------------------------------------

#[test]
fn ordinary_bear_is_a_four_five() {
    let s = Scenario::new()
        .hand(P0, &[ORDINARY_BEAR])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &ORDINARY_BEAR, vec![], Payment::from_pool()));
    let bear = s.find_on_battlefield(P0, &ORDINARY_BEAR).unwrap();
    assert_eq!(pt(&s, bear), (Some(4), Some(5)));
}

// ----- Part in Friendship ---------------------------------------------------

/// A nontoken creature dies: reveal until a creature card; onto the
/// battlefield if its mana value is at most your land count, else into
/// your hand; the rest on the bottom.
#[test]
fn part_in_friendship_reveals_a_creature_to_battlefield_or_hand() {
    for (creature, to_battlefield) in [(LLANOWAR_ELVES, true), (SERRA_ANGEL, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[PART_IN_FRIENDSHIP, BEAR_CUB, FOREST, FOREST])
            .hand(P0, &[LIGHTNING_BOLT])
            .library(P0, &[CANCEL, creature.clone(), FOREST])
            .mana(P0, ManaType::Red, 1)
            .build();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![obj(cub)],
            Payment::from_pool(),
        ));
        assert_eq!(s.stack.len(), 1, "the dies trigger");
        let s = resolve_top(&s);
        assert_eq!(
            s.find_on_battlefield(P0, &creature).is_some(),
            to_battlefield
        );
        assert_eq!(s.find_in_hand(P0, &creature).is_some(), !to_battlefield);
        let library = &s.player(P0).library;
        assert_eq!(library.len(), 2);
        assert_eq!(
            s.object(library[0]).unwrap().card.oracle_id,
            Some(FOREST),
            "the unrevealed card is on top"
        );
        assert_eq!(s.object(library[1]).unwrap().card.oracle_id, Some(CANCEL));
    }
}

/// "This ability triggers only once each turn."
#[test]
fn part_in_friendship_triggers_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[PART_IN_FRIENDSHIP, BEAR_CUB, LLANOWAR_ELVES])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P0, &[SERRA_ANGEL, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(cub)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "a Bolt and an Angel");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(elves)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
}

// ----- Quarrel --------------------------------------------------------------

#[test]
fn quarrel_deals_damage_equal_to_power() {
    let s = Scenario::new()
        .battlefield(P0, &[ORDINARY_BEAR])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[QUARREL])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &ORDINARY_BEAR).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUARREL,
        vec![obj(bear), obj(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.object(bear).unwrap().damage, 0, "one-sided");
}

// ----- Radagast of Rhosgobel ------------------------------------------------

/// "The first creature spell you cast each turn costs {2} less to cast and
/// can be cast as though it had flash."
#[test]
fn radagast_discounts_and_flashes_the_first_creature_spell_only() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RADAGAST_OF_RHOSGOBEL])
        .hand(P0, &[BEAR_CUB, LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 2)
        .build();
    // P1 passes in their main phase; P0 casts at instant speed.
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let cub_card = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = cast_from(&s, P0, cub_card, vec![], Payment::from_pool()).unwrap();
    assert_eq!(
        s.player(P0).mana_pool.get(ManaType::Green),
        1,
        "{{1}}{{G}} cost only {{G}}"
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(
        try_cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool()).is_err(),
        "the second creature spell has no flash"
    );
}

// ----- Through the Forest Gate ----------------------------------------------

#[test]
fn through_the_forest_gate_puts_lands_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[THROUGH_THE_FOREST_GATE])
        .library(P0, &[FOREST, BEAR_CUB, FOREST, CANCEL])
        .mana(P0, ManaType::Green, 8)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THROUGH_THE_FOREST_GATE,
        vec![],
        Payment::from_pool(),
    ));
    let forests: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id == Some(FOREST))
        .collect();
    let s = choose(&s, P0, forests);
    let on_bf = s.find_all_on_battlefield(P0, &FOREST);
    assert_eq!(on_bf.len(), 2);
    assert!(on_bf.iter().all(|id| s.object(*id).unwrap().tapped));
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(s.player(P0).life, 28);
}

// ----- Troll Negotiations ---------------------------------------------------

#[test]
fn troll_negotiations_counters_then_fight() {
    let s = Scenario::new()
        .battlefield(P0, &[ORDINARY_BEAR])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[TROLL_NEGOTIATIONS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &ORDINARY_BEAR).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TROLL_NEGOTIATIONS,
        vec![obj(bear), obj(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&s, bear), 2);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.object(bear).unwrap().damage, 4);
}

// ----- Warg Tactics ---------------------------------------------------------

#[test]
fn warg_tactics_destroys_a_flyer() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[WARG_TACTICS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand(P0, &WARG_TACTICS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![obj(cub)])
                .payment(Payment::from_pool())
                .mode(Some(0))
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature without flying isn't a legal target"
    );
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &WARG_TACTICS,
        vec![obj(angel)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

#[test]
fn warg_tactics_counter_trample_and_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[WARG_TACTICS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &WARG_TACTICS,
        vec![obj(cub)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(plus_counters(&s, cub), 1);
    assert!(s.has_keyword(cub, Keyword::Trample));
    assert!(s.has_keyword(cub, Keyword::Hexproof));
}

// ----- Wargling -------------------------------------------------------------

#[test]
fn wargling_ferocious_attack_pumps_and_gives_trample() {
    for (other, ferocious) in [(ORDINARY_BEAR, true), (BEAR_CUB, false)] {
        let mut g = Game::from(
            Scenario::new()
                .step(Step::DeclareAttackers)
                .battlefield(P0, &[WARGLING, other.clone()]),
        );
        let wargling = g.bf(P0, &WARGLING);
        let o = g.bf(P0, &other);
        g.attack(P0, &[wargling], P1);
        if ferocious {
            g.resolve_top();
            assert_eq!(pt(&g.s, wargling), (Some(3), Some(2)));
            assert!(g.s.has_keyword(wargling, Keyword::Trample));
            assert!(g.s.has_keyword(o, Keyword::Trample));
        } else {
            assert!(g.s.stack.is_empty());
            assert_eq!(pt(&g.s, wargling), (Some(2), Some(2)));
        }
    }
}

// ----- Wilderland Scrounger -------------------------------------------------

#[test]
fn wilderland_scrounger_ferocious_attack_puts_counters_on_each() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[WILDERLAND_SCROUNGER, ORDINARY_BEAR])
            .battlefield(P1, &[BEAR_CUB]),
    );
    let scrounger = g.bf(P0, &WILDERLAND_SCROUNGER);
    let bear = g.bf(P0, &ORDINARY_BEAR);
    let theirs = g.bf(P1, &BEAR_CUB);
    g.attack(P0, &[scrounger], P1);
    g.resolve_top();
    assert_eq!(plus_counters(&g.s, scrounger), 1);
    assert_eq!(plus_counters(&g.s, bear), 1);
    assert_eq!(plus_counters(&g.s, theirs), 0);
}

#[test]
fn wilderland_scrounger_without_ferocious_does_nothing() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[WILDERLAND_SCROUNGER]),
    );
    let scrounger = g.bf(P0, &WILDERLAND_SCROUNGER);
    g.attack(P0, &[scrounger], P1);
    assert!(g.s.stack.is_empty());
}

// ----- Wood Elves -----------------------------------------------------------

#[test]
fn wood_elves_fetches_an_untapped_forest() {
    let s = Scenario::new()
        .hand(P0, &[WOOD_ELVES])
        .library(P0, &[CANCEL, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &WOOD_ELVES,
        vec![],
        Payment::from_pool(),
    )));
    let s = match s.pending {
        Some(Decision::EffectChoice { .. }) => {
            let forest = in_library(&s, &FOREST).unwrap();
            choose(&s, P0, vec![forest])
        }
        _ => s,
    };
    let forest = s.find_on_battlefield(P0, &FOREST).expect("a Forest");
    assert!(!s.object(forest).unwrap().tapped);
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Woodland Weavemaster -------------------------------------------------

#[test]
fn woodland_weavemaster_grows_when_an_elf_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[WOODLAND_WEAVEMASTER])
        .hand(P0, &[LLANOWAR_ELVES, BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let w = s.find_on_battlefield(P0, &WOODLAND_WEAVEMASTER).unwrap();
    assert!(s.has_keyword(w, Keyword::Vigilance));
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &LLANOWAR_ELVES,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(pt(&s, w), (Some(2), Some(3)));
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    assert_eq!(pt(&s, w), (Some(2), Some(3)), "a Bear isn't an Elf");
}

/// "{T}: Add X mana of any one color, where X is this creature's power.
/// Spend this mana only to cast Elf spells and activate abilities of Elf
/// sources."
#[test]
fn woodland_weavemaster_makes_mana_for_elves_only() {
    let s = Scenario::new()
        .battlefield(P0, &[WOODLAND_WEAVEMASTER])
        .counters(P0, &WOODLAND_WEAVEMASTER, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[BEAR_CUB, LLANOWAR_ELVES])
        .build();
    let w = s.find_on_battlefield(P0, &WOODLAND_WEAVEMASTER).unwrap();
    let s = activate_for_mana(&s, P0, w, 2, Payment::default(), ManaType::Green).unwrap();
    assert!(
        try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err(),
        "not an Elf spell"
    );
    let s = cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Rule 701.17c: Elf cards milled into exile are found there.
#[test]
fn cantankerous_keepers_find_elves_milled_into_exile() {
    let s = Scenario::new()
        .hand(P0, &[CANTANKEROUS_KEEPERS])
        .battlefield(P1, &[REST_IN_PEACE])
        .library(P0, &[LLANOWAR_ELVES, FOREST, BEAR_CUB, CANCEL])
        .mana(P0, ManaType::Green, 9)
        .build();
    let s = cast(&s, P0, &CANTANKEROUS_KEEPERS, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_in_hand(P0, &LLANOWAR_ELVES).is_some());
}
