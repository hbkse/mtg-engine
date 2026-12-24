//! Behaviour tests for the red The Hobbit (HOB) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// A triggered ability waiting for its target: the target is chosen (when
/// there was a choice to make) and the ability resolves.
fn target_and_resolve(s: &GameState, target: ObjectId) -> GameState {
    let s = if s.pending.is_some() {
        choose_targets(s, P0, vec![Target::Object(target)])
    } else {
        s.clone()
    };
    resolve_top(&s)
}

/// Burn, Burn, Tree and Fern, chapter I: "This Saga deals 6 damage to
/// target creature an opponent controls" as it enters.
#[test]
fn burn_burn_tree_and_fern_chapter_one_deals_six_damage() {
    let s = Scenario::new()
        .hand(P0, &[BURN_BURN_TREE_AND_FERN])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 4)
        .build();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURN_BURN_TREE_AND_FERN,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_and_resolve(&s, theirs);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(
        s.find_on_battlefield(P0, &BURN_BURN_TREE_AND_FERN)
            .is_some()
    );
}

/// Chapter II: "Destroy target artifact an opponent controls", as the
/// precombat main phase adds the second lore counter.
#[test]
fn burn_burn_tree_and_fern_chapter_two_destroys_an_artifact() {
    let mut g = Game::from(
        Scenario::new()
            .battlefield(P0, &[BURN_BURN_TREE_AND_FERN])
            .battlefield(P1, &[WISHCLAW_TALISMAN])
            .step(Step::Draw),
    );
    g.pass();
    g.pass();
    let talisman = g.bf(P1, &WISHCLAW_TALISMAN);
    g.s = target_and_resolve(&g.s, talisman);
    assert!(g.s.find_on_battlefield(P1, &WISHCLAW_TALISMAN).is_none());
}

/// Chapters III and IV: "Add {R}" each; after chapter IV the Saga is
/// sacrificed (rule 715.4).
#[test]
fn burn_burn_tree_and_fern_chapters_three_and_four_add_red_then_its_sacrificed() {
    for (extra_lore, sacrificed) in [(1, false), (2, true)] {
        let mut g = Game::from(
            Scenario::new()
                .battlefield(P0, &[BURN_BURN_TREE_AND_FERN])
                .counters(
                    P0,
                    &BURN_BURN_TREE_AND_FERN,
                    CounterKind::lore(),
                    extra_lore,
                )
                .step(Step::Draw),
        );
        g.pass();
        g.pass();
        assert_eq!(g.s.stack.len(), 1);
        g.resolve_top();
        assert_eq!(g.s.player(P0).mana_pool.get(ManaType::Red), 1);
        assert_eq!(
            g.s.find_on_battlefield(P0, &BURN_BURN_TREE_AND_FERN)
                .is_none(),
            sacrificed
        );
    }
}

#[test]
fn smaug_the_great_calamity_is_a_flying_five_five() {
    // "Flying"
    let s = Scenario::new()
        .hand(P0, &[SMAUG_THE_GREAT_CALAMITY_SPEW_FLAME])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SMAUG_THE_GREAT_CALAMITY_SPEW_FLAME,
        vec![],
        Payment::from_pool(),
    ));
    let smaug = s
        .find_on_battlefield(P0, &SMAUG_THE_GREAT_CALAMITY_SPEW_FLAME)
        .expect("Smaug entered");
    assert!(s.has_keyword(smaug, Keyword::Flying));
    assert!(s.object(smaug).unwrap().card.is_legendary());
    assert_eq!((s.power(smaug), s.toughness(smaug)), (Some(5), Some(5)));
}

#[test]
fn spew_flame_deals_five_damage_to_target_creature() {
    // "Spew Flame {4}{R}: Spew Flame deals 5 damage to target creature.
    // (Then exile this card. You may cast the creature later from exile.)"
    let s = Scenario::new()
        .hand(P0, &[SMAUG_THE_GREAT_CALAMITY_SPEW_FLAME])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 5)
        .build();
    let card = s
        .find_in_hand(P0, &SMAUG_THE_GREAT_CALAMITY_SPEW_FLAME)
        .unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // It targets a creature, not a player.
    assert!(matches!(
        cast_adventure(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()),
        Err(InvalidAction::IllegalTarget { .. })
    ));
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(angel).is_none(), "the 4/4 died");
    assert_eq!(s.player(P1).graveyard.len(), 1);
    let exiled = exiled(&s, &SMAUG_THE_GREAT_CALAMITY_SPEW_FLAME);
    assert_eq!(s.object(exiled).unwrap().on_adventure, Some(P0));
}

// ----- Helpers ---------------------------------------------------------------

fn quest() -> CounterKind {
    CounterKind::Named("quest".to_string())
}

fn treasure() -> CardDefinition {
    cards::token(&cards::token_ids::TREASURE).unwrap()
}

/// The Goblin Army `player` controls, and its +1/+1 counters.
fn army(s: &GameState, player: PlayerId) -> (ObjectId, u32) {
    let army = s
        .find_on_battlefield_named(player, "Goblin Army Token")
        .expect("a Goblin Army");
    (
        army,
        s.object(army)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
    )
}

fn armies(s: &GameState) -> usize {
    s.permanents()
        .filter(|o| o.card.name == "Goblin Army Token")
        .count()
}

/// Answers a pending "you may ..." with yes or no.
fn may(s: &GameState, yes: bool) -> GameState {
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            })
        ),
        "expected a may, got {:?}",
        s.pending
    );
    option(s, P0, usize::from(yes))
}

fn play_exiled_land(s: &GameState, card: ObjectId) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::play_land(P0, card).build(),
        &ApplyFlags::NONE,
    )
}

fn sacrificing(what: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Sacrifice(what)],
        ..Payment::from_pool()
    }
}

// ----- Balin, Loremaster ------------------------------------------------------

/// "Whenever Balin ... enters, you may discard your hand. Draw X cards,
/// where X is the number of cards discarded this way." Without an enduring
/// story (Balin is the only legendary), no damage.
#[test]
fn balin_loremaster_discards_the_hand_and_draws_that_many() {
    let s = Scenario::new()
        .hand(P0, &[BALIN_LOREMASTER, FOREST, ISLAND])
        .library(P0, &[SWAMP, SWAMP, SWAMP])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BALIN_LOREMASTER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "Balin's trigger");
    let s = may(&resolve_top(&s), true);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).hand.len(), 2, "drew two");
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P1).life, 20, "no enduring story");
}

/// Declining keeps the hand and draws nothing.
#[test]
fn balin_loremaster_may_keep_the_hand() {
    let s = Scenario::new()
        .hand(P0, &[BALIN_LOREMASTER, FOREST, ISLAND])
        .library(P0, &[SWAMP, SWAMP, SWAMP])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BALIN_LOREMASTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = may(&resolve_top(&s), false);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Another Dwarf entering triggers it too (a Goblin doesn't); with an
/// enduring story (Balin and two artifacts, rule 702.195a), Balin deals X
/// damage to each opponent.
#[test]
fn balin_loremaster_another_dwarf_and_an_enduring_story_deal_x_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BALIN_LOREMASTER, CHROMATIC_SPHERE, CHROMATIC_SPHERE])
        .hand(
            P0,
            &[GOBLIN_TOWN_FLUNKIES, OIN_THE_BRAVE, FOREST, ISLAND, SWAMP],
        )
        .library(P0, &[SWAMP, SWAMP, SWAMP, SWAMP])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOBLIN_TOWN_FLUNKIES,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "only the Flunkies' own trigger");
    let s = resolve_top(&s);
    let s = resolve_top(&cast(&s, P0, &OIN_THE_BRAVE, vec![], Payment::from_pool()));
    assert!(s.player(P0).enduring_story);
    assert_eq!(s.stack.len(), 1, "Balin's trigger for Óin");
    let s = may(&resolve_top(&s), true);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P1).life, 17);
}

// ----- Bombur, Gentle Dreamer -------------------------------------------------

/// "Bombur doesn't untap during your untap step unless you have an enduring
/// story."
#[test]
fn bombur_gentle_dreamer_untaps_only_with_an_enduring_story() {
    for story in [false, true] {
        let mut scenario = Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .battlefield_tapped(P0, &[BOMBUR_GENTLE_DREAMER]);
        if story {
            scenario = scenario.battlefield(P0, &[CHROMATIC_SPHERE, CHROMATIC_SPHERE]);
        }
        let mut g = Game::from(scenario);
        g.advance_to(3, Step::Upkeep);
        let bombur = g.bf(P0, &BOMBUR_GENTLE_DREAMER);
        assert_eq!(g.s.player(P0).enduring_story, story);
        assert_eq!(g.s.object(bombur).unwrap().tapped, !story, "story: {story}");
    }
}

// ----- Bothersome Noisemaker --------------------------------------------------

/// "Whenever you cast a noncreature spell, amass Goblins 1"; a creature
/// spell doesn't trigger it.
#[test]
fn bothersome_noisemaker_amasses_on_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[BOTHERSOME_NOISEMAKER])
        .hand(P0, &[SMAUGS_FURY, BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let noisemaker = s.find_on_battlefield(P0, &BOTHERSOME_NOISEMAKER).unwrap();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no trigger for a creature spell");
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &SMAUGS_FURY,
        vec![Target::Object(noisemaker)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let (army, counters) = army(&s, P0);
    assert_eq!(counters, 1);
    assert_eq!(s.power(army), Some(1));
}

// ----- Desert Were-Worm -------------------------------------------------------

/// "This creature gets +2/+0 for each Mountain you control."
#[test]
fn desert_were_worm_gets_two_power_per_mountain() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[DESERT_WERE_WORM, MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST],
        )
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let worm = s.find_on_battlefield(P0, &DESERT_WERE_WORM).unwrap();
    assert_eq!((s.power(worm), s.toughness(worm)), (Some(6), Some(5)));
}

/// Attacking with total power 12 or greater untaps the attackers and adds
/// a combat phase (rule 500.8); only the first such attack each turn.
#[test]
fn desert_were_worm_untaps_attackers_and_adds_a_combat() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[DESERT_WERE_WORM])
            .battlefield(P0, &[MOUNTAIN; 6]),
    );
    let worm = g.bf(P0, &DESERT_WERE_WORM);
    g.attack(P0, &[worm], P1);
    assert_eq!(g.s.stack.len(), 1);
    g.resolve_top();
    assert!(!g.s.object(worm).unwrap().tapped);
    assert_eq!(g.s.turn.extra_combat_ids.len(), 1);
    // The second combat's attack doesn't trigger it again.
    g.step_forward();
    while g.s.pending != Some(Decision::DeclareAttackers { player: P0 }) {
        g.step_forward();
    }
    assert_eq!(g.s.player(P1).life, 8);
    g.attack(P0, &[worm], P1);
    assert!(g.s.stack.is_empty());
}

/// Less than 12 total power: no trigger.
#[test]
fn desert_were_worm_needs_total_power_twelve() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[DESERT_WERE_WORM])
            .battlefield(P0, &[MOUNTAIN; 5]),
    );
    let worm = g.bf(P0, &DESERT_WERE_WORM);
    g.attack(P0, &[worm], P1);
    assert!(g.s.stack.is_empty());
}

// ----- Desolation of Smaug ----------------------------------------------------

/// 3 damage to each non-Dragon creature, then four mana in any combination
/// of colors that only Dragon spells may be cast with.
#[test]
fn desolation_of_smaug_spares_dragons_and_makes_dragon_mana() {
    let s = Scenario::new()
        .hand(P0, &[DESOLATION_OF_SMAUG, SMAUG_THE_MAGNIFICENT, BEAR_CUB])
        .battlefield(P0, &[SMAUG_THE_MAGNIFICENT])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &DESOLATION_OF_SMAUG,
        vec![],
        Payment::from_pool(),
    ));
    for m in [ManaType::Red, ManaType::Red, ManaType::Green, ManaType::Red] {
        let Some(Decision::EffectChoice {
            choice: EffectChoice::HybridMana { options, .. },
            ..
        }) = &s.pending
        else {
            panic!("expected a mana choice: {:?}", s.pending)
        };
        let i = options.iter().position(|o| *o == m).unwrap();
        s = option(&s, P0, i);
    }
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.object(angel).unwrap().damage, 3);
    assert!(s.find_on_battlefield(P0, &SMAUG_THE_MAGNIFICENT).is_some());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 3);
    // Not for a Bear Cub...
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
    // ...but for a Dragon.
    let s = cast(&s, P0, &SMAUG_THE_MAGNIFICENT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

// ----- Dori, Bearer of Friends ------------------------------------------------

#[test]
fn dori_bearer_of_friends_makes_a_treasure() {
    let s = Scenario::new()
        .hand(P0, &[DORI_BEARER_OF_FRIENDS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DORI_BEARER_OF_FRIENDS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let dori = s.find_on_battlefield(P0, &DORI_BEARER_OF_FRIENDS).unwrap();
    assert!(s.has_keyword(dori, Keyword::Trample));
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

// ----- Gandalf, Goblins' Bane // Flameshape -----------------------------------

/// "Whenever you cast a noncreature spell, Gandalf gets +1/+1 until end of
/// turn and deals 1 damage to each opponent."
#[test]
fn gandalf_goblins_bane_grows_and_pings_on_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[GANDALF_GOBLINS_BANE_FLAMESHAPE])
        .hand(P0, &[SMAUGS_FURY])
        .mana(P0, ManaType::Red, 2)
        .build();
    let gandalf = s
        .find_on_battlefield(P0, &GANDALF_GOBLINS_BANE_FLAMESHAPE)
        .unwrap();
    let s = cast(
        &s,
        P0,
        &SMAUGS_FURY,
        vec![Target::Object(gandalf)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!((s.power(gandalf), s.toughness(gandalf)), (Some(3), Some(4)));
    assert_eq!(s.player(P1).life, 19);
}

/// Flameshape: the top two cards are exiled face down; they may be played
/// for as long as they stay exiled, but only while their owner controls a
/// Wizard (rule 601.3).
#[test]
fn flameshape_plays_the_exiled_cards_only_with_a_wizard() {
    for wizard in [false, true] {
        let mut scenario = Scenario::new()
            .hand(P0, &[GANDALF_GOBLINS_BANE_FLAMESHAPE])
            .library(P0, &[BEAR_CUB, FOREST, SWAMP])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Green, 2);
        if wizard {
            scenario = scenario.battlefield(P0, &[GANDALF_SPARK_STARTER]);
        }
        let s = scenario.build();
        let card = s
            .find_in_hand(P0, &GANDALF_GOBLINS_BANE_FLAMESHAPE)
            .unwrap();
        let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.player(P0).library.len(), 1);
        let bear = exiled(&s, &BEAR_CUB);
        let forest = exiled(&s, &FOREST);
        assert!(s.object(bear).unwrap().face_down);
        let cast_bear = cast_from(&s, P0, bear, vec![], Payment::from_pool());
        let play_forest = play_exiled_land(&s, forest);
        assert_eq!(cast_bear.is_ok(), wizard, "wizard: {wizard}");
        assert_eq!(play_forest.is_ok(), wizard, "wizard: {wizard}");
        if wizard {
            let s = resolve_top(&cast_bear.unwrap());
            assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
        }
    }
}

// ----- Gandalf, Spark Starter -------------------------------------------------

/// "When Gandalf enters, he deals 3 damage divided as you choose among one,
/// two, or three targets."
#[test]
fn gandalf_spark_starter_divides_three_damage() {
    let s = Scenario::new()
        .hand(P0, &[GANDALF_SPARK_STARTER])
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 6)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GANDALF_SPARK_STARTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(
        &s,
        P0,
        vec![
            Target::Object(lions),
            Target::Player(P1),
            Target::Object(angel),
        ],
    );
    let s = resolve_top(&s);
    let gandalf = s.find_on_battlefield(P0, &GANDALF_SPARK_STARTER).unwrap();
    assert!(s.has_keyword(gandalf, Keyword::Reach));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.object(angel).unwrap().damage, 1);
    assert_eq!(s.player(P1).life, 19);
}

// ----- Getaway Barrel and Snowslope Hunter ------------------------------------

/// Snowslope Hunter: "Sacrifice another creature or artifact: Exile the top
/// card of your library. You may play it until the end of your next turn."
/// Sacrificing Getaway Barrel puts a random creature card from among the
/// top thirteen onto the battlefield, the rest on the bottom.
#[test]
fn getaway_barrel_finds_a_creature_when_sacrificed_to_snowslope_hunter() {
    let mut library = vec![FOREST; 13];
    library[4] = BEAR_CUB;
    library.push(SERRA_ANGEL);
    library.push(ISLAND);
    let s = Scenario::new()
        .battlefield(P0, &[SNOWSLOPE_HUNTER, GETAWAY_BARREL])
        .library(P0, &library)
        .build();
    let hunter = s.find_on_battlefield(P0, &SNOWSLOPE_HUNTER).unwrap();
    let barrel = s.find_on_battlefield(P0, &GETAWAY_BARREL).unwrap();
    let s = activate(&s, P0, hunter, 0, vec![], sacrificing(barrel)).unwrap();
    assert_eq!(
        s.stack.len(),
        2,
        "the Hunter's ability and the Barrel's trigger"
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 14);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(SERRA_ANGEL));
    // The Hunter exiles the Angel, which may be cast.
    let s = resolve_top(&s);
    let angel = exiled(&s, &SERRA_ANGEL);
    let s = Scenario::new().mana(P0, ManaType::White, 5).add_to(&s);
    assert!(cast_from(&s, P0, angel, vec![], Payment::from_pool()).is_ok());
}

/// With no creature card among the thirteen, all of them go to the bottom.
#[test]
fn getaway_barrel_without_a_creature_card() {
    let mut library = vec![FOREST; 13];
    library.push(SERRA_ANGEL);
    let s = Scenario::new()
        .battlefield(P0, &[SNOWSLOPE_HUNTER, GETAWAY_BARREL])
        .library(P0, &library)
        .build();
    let hunter = s.find_on_battlefield(P0, &SNOWSLOPE_HUNTER).unwrap();
    let barrel = s.find_on_battlefield(P0, &GETAWAY_BARREL).unwrap();
    let s = resolve_top(&activate(&s, P0, hunter, 0, vec![], sacrificing(barrel)).unwrap());
    assert_eq!(s.player(P0).library.len(), 14);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(SERRA_ANGEL));
}

/// Snowslope Hunter can't sacrifice itself, and works only once each turn
/// and only during its controller's turn.
#[test]
fn snowslope_hunter_once_each_turn_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SNOWSLOPE_HUNTER, CHROMATIC_SPHERE, BEAR_CUB])
        .library(P0, &[FOREST, FOREST])
        .build();
    let hunter = s.find_on_battlefield(P0, &SNOWSLOPE_HUNTER).unwrap();
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(activate(&s, P0, hunter, 0, vec![], sacrificing(hunter)).is_err());
    let s = resolve_top(&activate(&s, P0, hunter, 0, vec![], sacrificing(sphere)).unwrap());
    let forest = exiled(&s, &FOREST);
    assert!(
        activate(&s, P0, hunter, 0, vec![], sacrificing(bear)).is_err(),
        "only once each turn"
    );
    let s = play_exiled_land(&s, forest).unwrap();
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());

    let mut g = Game::from(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[SNOWSLOPE_HUNTER, CHROMATIC_SPHERE])
            .library(P0, &[FOREST]),
    );
    g.pass();
    assert_eq!(g.s.priority, Some(P0));
    let hunter = g.bf(P0, &SNOWSLOPE_HUNTER);
    let sphere = g.bf(P0, &CHROMATIC_SPHERE);
    assert!(
        activate(&g.s, P0, hunter, 0, vec![], sacrificing(sphere)).is_err(),
        "only during your turn"
    );
}

// ----- Glóin the Mighty // Easy Pickings --------------------------------------

/// "At the beginning of your first main phase, add {R}{R}."
#[test]
fn gloin_the_mighty_adds_red_mana_in_the_first_main_phase() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::Draw)
            .battlefield(P0, &[GLOIN_THE_MIGHTY_EASY_PICKINGS]),
    );
    g.pass();
    g.pass();
    assert_eq!(g.s.turn.step, Step::PrecombatMain);
    assert_eq!(g.s.stack.len(), 1);
    g.resolve_top();
    assert_eq!(g.s.player(P0).mana_pool.get(ManaType::Red), 2);
}

/// Easy Pickings: 1 damage to each creature the opponents control.
#[test]
fn easy_pickings_pings_each_opposing_creature() {
    let s = Scenario::new()
        .hand(P0, &[GLOIN_THE_MIGHTY_EASY_PICKINGS])
        .battlefield(P0, &[GOBLIN_TOWN_FLUNKIES])
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = s.find_in_hand(P0, &GLOIN_THE_MIGHTY_EASY_PICKINGS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.object(bear).unwrap().damage, 1);
    assert!(s.find_on_battlefield(P0, &GOBLIN_TOWN_FLUNKIES).is_some());
    let gloin = exiled(&s, &GLOIN_THE_MIGHTY_EASY_PICKINGS);
    assert_eq!(s.object(gloin).unwrap().on_adventure, Some(P0));
}

// ----- Goblin-town Flunkies ---------------------------------------------------

#[test]
fn goblin_town_flunkies_amass_goblins_one() {
    let s = Scenario::new()
        .hand(P0, &[GOBLIN_TOWN_FLUNKIES])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOBLIN_TOWN_FLUNKIES,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let flunkies = s.find_on_battlefield(P0, &GOBLIN_TOWN_FLUNKIES).unwrap();
    assert!(s.has_keyword(flunkies, Keyword::Haste));
    let (army, counters) = army(&s, P0);
    assert_eq!(counters, 1);
    assert_eq!(s.power(army), Some(1));
}

// ----- Gundabad Opportunist ---------------------------------------------------

#[test]
fn gundabad_opportunist_exiles_the_top_card_to_play() {
    let s = Scenario::new()
        .hand(P0, &[GUNDABAD_OPPORTUNIST])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GUNDABAD_OPPORTUNIST,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let forest = exiled(&s, &FOREST);
    let s = play_exiled_land(&s, forest).unwrap();
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

// ----- Iron Hills Stalwart ----------------------------------------------------

/// "When this creature enters, attach target Equipment you control to up to
/// one target creature you control."
#[test]
fn iron_hills_stalwart_attaches_an_equipment() {
    let s = Scenario::new()
        .hand(P0, &[IRON_HILLS_STALWART])
        .battlefield(P0, &[RAGGED_SHORT_SPEAR, BEAR_CUB])
        .mana(P0, ManaType::Red, 5)
        .build();
    let spear = s.find_on_battlefield(P0, &RAGGED_SHORT_SPEAR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &IRON_HILLS_STALWART,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(spear), Target::Object(bear)],
    ));
    assert_eq!(s.object(spear).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(4));
    let stalwart = s.find_on_battlefield(P0, &IRON_HILLS_STALWART).unwrap();
    assert!(s.has_keyword(stalwart, Keyword::Reach));
    assert!(s.has_keyword(stalwart, Keyword::Trample));
}

// ----- Last Light of Durin's Day ----------------------------------------------

/// The sixth quest counter sacrifices it; then a Dragon card from the hand
/// goes onto the battlefield (searching only the hand doesn't shuffle).
#[test]
fn last_light_of_durins_day_finds_a_dragon_at_six_quest_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[LAST_LIGHT_OF_DURINS_DAY])
        .counters(P0, &LAST_LIGHT_OF_DURINS_DAY, quest(), 5)
        .hand(P0, &[MOUNTAIN, SMAUG_THE_MAGNIFICENT])
        .library(P0, &[FOREST, SMAUG_THE_GREAT_CALAMITY_SPEW_FLAME])
        .build();
    let s = play_land(&s, P0, &MOUNTAIN);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &LAST_LIGHT_OF_DURINS_DAY).is_some());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChoiceOf { options },
        ..
    }) = &s.pending
    else {
        panic!("expected the choice of zones, got {:?}", s.pending);
    };
    assert_eq!(options.len(), 3, "hand, library, or both");
    let s = option(&s, P0, 0);
    let smaug = s.find_in_hand(P0, &SMAUG_THE_MAGNIFICENT).unwrap();
    let s = choose(&s, P0, vec![smaug]);
    assert!(s.find_on_battlefield(P0, &SMAUG_THE_MAGNIFICENT).is_some());
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(FOREST));
}

/// Fewer than six: just the counter.
#[test]
fn last_light_of_durins_day_counts_mountains() {
    let s = Scenario::new()
        .battlefield(P0, &[LAST_LIGHT_OF_DURINS_DAY])
        .counters(P0, &LAST_LIGHT_OF_DURINS_DAY, quest(), 3)
        .hand(P0, &[MOUNTAIN])
        .build();
    let s = resolve_top(&play_land(&s, P0, &MOUNTAIN));
    let light = s
        .find_on_battlefield(P0, &LAST_LIGHT_OF_DURINS_DAY)
        .unwrap();
    assert_eq!(s.object(light).unwrap().counter(&quest()), 4);
    assert!(s.pending.is_none());
}

// ----- The Misty Mountains Cold -----------------------------------------------

/// Each chapter makes a Treasure; with four or more, the Saga is sacrificed
/// for a 6/6 flying Dragon.
#[test]
fn the_misty_mountains_cold_trades_four_treasures_for_a_dragon() {
    for (treasures, dragon) in [(2, false), (3, true)] {
        let mut scenario =
            Scenario::new()
                .hand(P0, &[THE_MISTY_MOUNTAINS_COLD])
                .mana(P0, ManaType::Red, 3);
        for _ in 0..treasures {
            scenario = scenario.permanent(P0, treasure());
        }
        let s = scenario.build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &THE_MISTY_MOUNTAINS_COLD,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        let made = s
            .permanents()
            .filter(|o| o.card.name == "Treasure Token")
            .count();
        assert_eq!(made, treasures + 1);
        assert_eq!(
            s.find_on_battlefield(P0, &THE_MISTY_MOUNTAINS_COLD)
                .is_none(),
            dragon
        );
        let token = s.find_on_battlefield_named(P0, "Dragon Token");
        assert_eq!(token.is_some(), dragon);
        if let Some(token) = token {
            assert_eq!((s.power(token), s.toughness(token)), (Some(6), Some(6)));
            assert!(s.has_keyword(token, Keyword::Flying));
        }
    }
}

// ----- Misty Mountains Raider -------------------------------------------------

#[test]
fn misty_mountains_raider_amasses_goblins_two_on_attack() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[MISTY_MOUNTAINS_RAIDER]),
    );
    let raider = g.bf(P0, &MISTY_MOUNTAINS_RAIDER);
    g.attack(P0, &[raider], P1);
    assert_eq!(g.s.stack.len(), 1);
    g.resolve_top();
    assert_eq!(armies(&g.s), 1);
    assert_eq!(army(&g.s, P0).1, 2);
}

// ----- Óin the Brave ----------------------------------------------------------

/// "{1}, {T}, Discard a card: Draw a card"; with an enduring story, Óin
/// gets +1/+0 and has haste.
#[test]
fn oin_the_brave_loots_and_gets_an_enduring_story() {
    let s = Scenario::new()
        .battlefield(P0, &[OIN_THE_BRAVE, CHROMATIC_SPHERE])
        .hand(P0, &[CHROMATIC_SPHERE, FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let oin = s.find_on_battlefield(P0, &OIN_THE_BRAVE).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert_eq!(s.power(oin), Some(1));
    assert!(!s.has_keyword(oin, Keyword::Haste));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            oin,
            3,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHROMATIC_SPHERE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.player(P0).enduring_story);
    assert_eq!(s.power(oin), Some(2));
    assert!(s.has_keyword(oin, Keyword::Haste));
}

// ----- Pinecone Strike --------------------------------------------------------

/// Both modes: 3 damage to a creature, which is exiled if it would die this
/// turn, and destroy an artifact token.
#[test]
fn pinecone_strike_both_modes() {
    let s = Scenario::new()
        .hand(P0, &[PINECONE_STRIKE])
        .battlefield(P1, &[BEAR_CUB])
        .permanent(P1, treasure())
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &PINECONE_STRIKE).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let token = s.find_on_battlefield_named(P1, "Treasure Token").unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(bear), Target::Object(token)])
            .modes(vec![0, 1])
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id == Some(BEAR_CUB))
    );
    assert!(s.find_on_battlefield_named(P1, "Treasure Token").is_none());
}

/// The second mode needs an artifact token: a nontoken artifact can't be
/// targeted.
#[test]
fn pinecone_strike_destroys_only_artifact_tokens() {
    let s = Scenario::new()
        .hand(P0, &[PINECONE_STRIKE])
        .battlefield(P1, &[CHROMATIC_SPHERE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &PINECONE_STRIKE).unwrap();
    let sphere = s.find_on_battlefield(P1, &CHROMATIC_SPHERE).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(sphere)])
                .modes(vec![1])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

// ----- Ragged Short Spear -----------------------------------------------------

/// "When this Equipment enters, you may discard a card. If you do, draw two
/// cards." Equipped creature gets +2/+0; equip {3}.
#[test]
fn ragged_short_spear_rummages_and_equips() {
    let s = Scenario::new()
        .hand(P0, &[RAGGED_SHORT_SPEAR, FOREST])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[ISLAND, SWAMP])
        .mana(P0, ManaType::Red, 5)
        .build();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAGGED_SHORT_SPEAR,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&resolve_top(&s), P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
    let spear = s.find_on_battlefield(P0, &RAGGED_SHORT_SPEAR).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            spear,
            0,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(2)));
}

/// Declining the discard draws nothing.
#[test]
fn ragged_short_spear_may_keep_the_hand() {
    let s = Scenario::new()
        .hand(P0, &[RAGGED_SHORT_SPEAR, FOREST])
        .library(P0, &[ISLAND, SWAMP])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAGGED_SHORT_SPEAR,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&resolve_top(&s), P0, vec![]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).library.len(), 2);
}

// ----- Smaug the Magnificent --------------------------------------------------

/// "Whenever Smaug attacks, he deals damage equal to the number of
/// Treasures you control to any target."
#[test]
fn smaug_the_magnificent_burns_for_each_treasure_on_attack() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[SMAUG_THE_MAGNIFICENT])
            .permanent(P0, treasure())
            .permanent(P0, treasure()),
    );
    let smaug = g.bf(P0, &SMAUG_THE_MAGNIFICENT);
    assert!(g.s.has_keyword(smaug, Keyword::Flying));
    assert!(g.s.has_keyword(smaug, Keyword::Haste));
    g.attack(P0, &[smaug], P1);
    g.s = choose_targets(&g.s, P0, vec![Target::Player(P1)]);
    g.resolve_top();
    assert_eq!(g.life(P1), 18);
}

/// "At the beginning of your upkeep, create a Treasure token."
#[test]
fn smaug_the_magnificent_makes_a_treasure_each_upkeep() {
    let mut g = Game::from(
        Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[SMAUG_THE_MAGNIFICENT]),
    );
    g.advance_to(3, Step::Upkeep);
    assert_eq!(g.s.stack.len(), 1);
    g.resolve_top();
    assert!(
        g.s.find_on_battlefield_named(P0, "Treasure Token")
            .is_some()
    );
}

// ----- Smaug's Fury -----------------------------------------------------------

#[test]
fn smaugs_fury_pumps_with_reach_and_first_strike() {
    let s = Scenario::new()
        .hand(P0, &[SMAUGS_FURY])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SMAUGS_FURY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(2)));
    assert!(s.has_keyword(bear, Keyword::Reach));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
}

// ----- Stone-Giant of High Pass -----------------------------------------------

/// It makes a Stone Boulder as it enters; "{2}{R}, Sacrifice an artifact:
/// This creature deals 4 damage to any target."
#[test]
fn stone_giant_of_high_pass_makes_boulders_to_throw() {
    let s = Scenario::new()
        .hand(P0, &[STONE_GIANT_OF_HIGH_PASS])
        .mana(P0, ManaType::Red, 10)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STONE_GIANT_OF_HIGH_PASS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let boulder = s
        .find_on_battlefield_named(P0, "Stone Boulder")
        .expect("a Stone Boulder");
    assert_eq!((s.power(boulder), s.toughness(boulder)), (Some(3), Some(1)));
    assert!(s.has_keyword(boulder, Keyword::Defender));
    let chars = s.characteristics(boulder).unwrap();
    assert!(chars.has_type(CardType::Artifact) && chars.has_type(CardType::Creature));
    let giant = s
        .find_on_battlefield(P0, &STONE_GIANT_OF_HIGH_PASS)
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            giant,
            1,
            vec![Target::Player(P1)],
            sacrificing(boulder),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 16);
    assert!(s.find_on_battlefield_named(P0, "Stone Boulder").is_none());
}

/// It makes another as it attacks.
#[test]
fn stone_giant_of_high_pass_makes_a_boulder_on_attack() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[STONE_GIANT_OF_HIGH_PASS]),
    );
    let giant = g.bf(P0, &STONE_GIANT_OF_HIGH_PASS);
    g.attack(P0, &[giant], P1);
    g.resolve_top();
    assert!(g.s.find_on_battlefield_named(P0, "Stone Boulder").is_some());
}

// ----- Tidings of War ---------------------------------------------------------

/// "Amass Goblins 1. If this spell was cast from a graveyard, amass Goblins
/// 3 instead." Flashback {3}{R}.
#[test]
fn tidings_of_war_amasses_more_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[TIDINGS_OF_WAR])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &TIDINGS_OF_WAR, vec![], Payment::from_pool()));
    assert_eq!(army(&s, P0).1, 1);
    let card = s.find_in_graveyard(P0, &TIDINGS_OF_WAR).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(armies(&s), 1);
    assert_eq!(army(&s, P0).1, 4);
    exiled(&s, &TIDINGS_OF_WAR);
}

/// Dáin Ironfoot enters: an Axe token is created and, when it is, attached
/// to target creature you control (+1/+0).
#[test]
fn dain_ironfoot_creates_an_axe_and_attaches_it() {
    let s = Scenario::new()
        .hand(P0, &[DAIN_IRONFOOT])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &DAIN_IRONFOOT, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let axe = s.find_on_battlefield_named(P0, "Axe").unwrap();
    assert_eq!(s.object(axe).unwrap().attached_to, None, "not yet");
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = target_and_resolve(&s, bear);
    assert_eq!(s.object(axe).unwrap().attached_to, Some(bear));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
}

/// Whenever Dáin attacks, each equipped attacking creature gains double
/// strike: not an unequipped attacker, nor an equipped creature that
/// isn't attacking.
#[test]
fn dain_ironfoot_gives_equipped_attackers_double_strike() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[DAIN_IRONFOOT, BEAR_CUB, SAVANNAH_LIONS, DESERT_WERE_WORM],
        )
        .attached(P0, &BASILISK_COLLAR, P0, &BEAR_CUB)
        .attached(P0, &BASILISK_COLLAR, P0, &DESERT_WERE_WORM)
        .build();
    let dain = s.find_on_battlefield(P0, &DAIN_IRONFOOT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let worm = s.find_on_battlefield(P0, &DESERT_WERE_WORM).unwrap();
    let s = resolve_top(&attack(&s, P0, &[dain, bear, lions], P1));
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
    assert!(!s.has_keyword(lions, Keyword::DoubleStrike));
    assert!(!s.has_keyword(worm, Keyword::DoubleStrike), "not attacking");
    assert!(!s.has_keyword(dain, Keyword::DoubleStrike));
}

/// Thorin enters: the target Equipment are attached to the target
/// creature, and then that creature deals damage equal to its power to up
/// to one target creature.
#[test]
fn thorin_mountain_king_attaches_equipment_then_the_creature_deals_damage() {
    let s = Scenario::new()
        .hand(P0, &[THORIN_MOUNTAIN_KING])
        .battlefield(P0, &[BEAR_CUB, FIRESHRIEKER, FIRESHRIEKER])
        .battlefield(P1, &[DAIN_IRONFOOT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let shriekers: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Fireshrieker")
        .collect();
    let dain = s.find_on_battlefield(P1, &DAIN_IRONFOOT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THORIN_MOUNTAIN_KING,
        vec![],
        Payment::from_pool(),
    ));
    let targets = [bear, shriekers[0], shriekers[1]]
        .into_iter()
        .map(Target::Object)
        .collect();
    let s = resolve_top(&choose_targets(&s, P0, targets));
    for shrieker in &shriekers {
        assert_eq!(s.object(*shrieker).unwrap().attached_to, Some(bear));
    }
    let s = target_and_resolve(&s, dain);
    assert_eq!(s.object(dain).unwrap().damage, 2, "the bear's power");
    assert_eq!(s.object(bear).unwrap().damage, 0);
}

/// With no Equipment attached this way, the reflexive ability doesn't
/// trigger.
#[test]
fn thorin_mountain_king_without_equipment_deals_no_damage() {
    let s = Scenario::new()
        .hand(P0, &[THORIN_MOUNTAIN_KING])
        .battlefield(P0, &[BEAR_CUB, FIRESHRIEKER])
        .battlefield(P1, &[DAIN_IRONFOOT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THORIN_MOUNTAIN_KING,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.pending.is_none() && s.stack.is_empty() && s.pending_triggers.is_empty());
}

/// Dwarven Mauler: equip abilities targeting it cost {2} less; targeting
/// another creature they don't.
#[test]
fn dwarven_mauler_makes_equipping_it_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[DWARVEN_MAULER, SAVANNAH_LIONS, FIRESHRIEKER])
        .build();
    let mauler = s.find_on_battlefield(P0, &DWARVEN_MAULER).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let shrieker = s.find_on_battlefield(P0, &FIRESHRIEKER).unwrap();
    let index = s
        .abilities_of(shrieker)
        .iter()
        .position(mtg_engine::mechanics::equip::is_equip)
        .unwrap();
    let equip = |target| {
        activate(
            &s,
            P0,
            shrieker,
            index,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert!(equip(lions).is_err(), "equip {{2}} unpaid");
    let s = resolve_top(&equip(mauler).unwrap());
    assert_eq!(s.object(shrieker).unwrap().attached_to, Some(mauler));
}
