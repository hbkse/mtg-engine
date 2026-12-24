//! Jumpstart 2022 (J22) green cards, and Runadi, Behemoth Caller, whose file
//! is in The List's.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Wolverine Riders: a 1/1 Elf Warrior each upkeep, the opponent's too, and 1
/// life as it enters.
#[test]
fn wolverine_riders_makes_an_elf_each_upkeep() {
    for player in [P0, P1] {
        let s = at_upkeep_of(Scenario::new().battlefield(P0, &[WOLVERINE_RIDERS]), player);
        let s = resolve_top(&s);
        let token = s.permanents().find(|o| o.card.is_token).unwrap();
        assert_eq!(token.controller, P0);
        assert_eq!(pt(&s, token.id), (1, 1));
        let c = s.characteristics(token.id).unwrap();
        assert!(c.has_subtype("Elf") && c.has_subtype("Warrior"));
        assert_eq!(s.stack.len(), 1);
        assert_eq!(resolve_top(&s).player(P0).life, 21);
    }
}

/// The toughness is the Elf's as the ability resolves, or as it last was on
/// the battlefield (ruling). Itself, non-Elves and the opponent's Elves don't
/// count.
#[test]
fn wolverine_riders_gains_life_for_another_elf() {
    let s = plenty(
        Scenario::new().battlefield(P0, &[GLORIOUS_ANTHEM]).hand(
            P0,
            &[
                WOLVERINE_RIDERS,
                LLANOWAR_ELVES,
                GRIZZLY_BEARS,
                LIGHTNING_BOLT,
            ],
        ),
        P0,
    )
    .build();
    let s = play(&s, P0, &WOLVERINE_RIDERS, vec![]);
    assert!(s.stack.is_empty(), "another Elf");
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(s.stack.is_empty());
    let s = play(&s, P0, &LLANOWAR_ELVES, vec![]);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    assert_eq!(resolve_top(&s).player(P0).life, 22);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(elves)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &LLANOWAR_ELVES).is_some());
    assert_eq!(s.player(P0).life, 22, "2/2 as it last existed");
}

#[test]
fn wolverine_riders_ignores_the_opponents_elves() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[WOLVERINE_RIDERS])
            .hand(P1, &[LLANOWAR_ELVES]),
        P1,
    )
    .build();
    assert!(play(&s, P1, &LLANOWAR_ELVES, vec![]).stack.is_empty());
}

/// +1/+1 counters on a permanent.
fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Benevolent Hydra: X counters of its own, one more on each other creature
/// you control that gets any, entering ones too, and its ability moves one
/// as two.
#[test]
fn benevolent_hydra_adds_to_other_creatures() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BENEVOLENT_HYDRA, WALKING_BALLISTA])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &BENEVOLENT_HYDRA,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let hydra = bf(&s, P0, &BENEVOLENT_HYDRA);
    assert_eq!(plus(&s, hydra), 3, "not for itself");
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &WALKING_BALLISTA,
        vec![],
        1,
        Payment::from_pool(),
    ));
    assert_eq!(plus(&s, bf(&s, P0, &WALKING_BALLISTA)), 2);
}

/// Benevolent Hydra's ability: another creature you control only.
#[test]
fn benevolent_hydra_gives_a_counter_away() {
    let s = Scenario::new()
        .battlefield(P0, &[BENEVOLENT_HYDRA, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P0, &BENEVOLENT_HYDRA, CounterKind::PlusOnePlusOne, 1)
        .build();
    let hydra = bf(&s, P0, &BENEVOLENT_HYDRA);
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let give = |s: &GameState, to: ObjectId| {
        use_ability(
            s,
            P0,
            &BENEVOLENT_HYDRA,
            "Remove a",
            vec![Target::Object(to)],
        )
    };
    assert!(give(&s, hydra).is_err());
    assert!(give(&s, theirs).is_err());
    let s = resolve_top(&give(&s, mine).unwrap());
    assert_eq!((plus(&s, hydra), plus(&s, mine)), (0, 2));
}

/// Giant Ladybug puts a basic land card on top, after shuffling; you may
/// decline.
#[test]
fn giant_ladybug_puts_a_land_on_top() {
    let s = pool_for(Scenario::new(), P0, "{2}{G}")
        .hand(P0, &[GIANT_LADYBUG])
        .library(P0, &[BEAR_CUB, HILL_GIANT, FOREST, MUTAVAULT])
        .build();
    let asked = resolve_top(&play(&s, P0, &GIANT_LADYBUG, vec![]));
    let declined = option(&asked, P0, 0);
    assert_eq!(declined.player(P0).library, s.player(P0).library);
    let s = option(&asked, P0, 1);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let top = s.player(P0).library[0];
    assert_eq!(top, find_in_library(&s, P0, &FOREST).unwrap());
    assert_eq!(s.player(P0).library.len(), 4);
}

/// Primeval Herald fetches a tapped basic land as it enters and as it
/// attacks.
#[test]
fn primeval_herald_ramps_twice() {
    let fetch = |s: &GameState| {
        let s = option(&resolve_top(s), P0, 1);
        let forest = find_in_library(&s, P0, &FOREST).unwrap();
        choose(&s, P0, vec![forest])
    };
    let s = pool_for(Scenario::new(), P0, "{3}{G}")
        .hand(P0, &[PRIMEVAL_HERALD])
        .library(P0, &[BEAR_CUB, FOREST])
        .build();
    let s = fetch(&play(&s, P0, &PRIMEVAL_HERALD, vec![]));
    assert!(s.object(bf(&s, P0, &FOREST)).unwrap().tapped);

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PRIMEVAL_HERALD])
        .library(P0, &[BEAR_CUB, FOREST])
        .build();
    let herald = bf(&s, P0, &PRIMEVAL_HERALD);
    let s = fetch(&attack(&s, P0, &[herald], P1));
    assert!(s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
}

/// Rampaging Growth: the land enters untapped, a 4/3 Insect with reach and
/// haste that's still a Forest, and only a land again next turn.
#[test]
fn rampaging_growth_animates_the_land() {
    let s = pool_for(Scenario::new(), P0, "{3}{G}")
        .hand(P0, &[RAMPAGING_GROWTH])
        .library(P0, &[BEAR_CUB, FOREST])
        .unknown_library(P1, 5)
        .build();
    let asked = play(&s, P0, &RAMPAGING_GROWTH, vec![]);
    let none = choose(&asked, P0, vec![]);
    assert!(none.permanents_controlled_by(P0).is_empty());
    let forest = find_in_library(&asked, P0, &FOREST).unwrap();
    let s = choose(&asked, P0, vec![forest]);
    let land = bf(&s, P0, &FOREST);
    assert!(!s.object(land).unwrap().tapped);
    assert_eq!(pt(&s, land), (4, 3));
    let c = s.characteristics(land).unwrap();
    assert!(c.has_subtype("Insect") && c.has_subtype("Forest"));
    assert!(c.types.contains(&CardType::Land) && c.types.contains(&CardType::Creature));
    assert!(s.has_keyword(land, Keyword::Reach) && s.has_keyword(land, Keyword::Haste));
    let mana = activate(&s, P0, land, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(mana.player(P0).mana_pool.total(), 1, "haste");
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(
        !s.characteristics(land)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
}

/// Runadi, Behemoth Caller: a six-mana creature enters with two counters; X
/// in a spell's cost counts; a four-mana creature gets nothing.
#[test]
fn runadi_grows_expensive_creatures() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[RUNADI_BEHEMOTH_CALLER])
        .hand(P0, &[COLOSSAL_DREADMAW, HILL_GIANT, VORACIOUS_HYDRA])
        .build();
    let dreadmaw = resolve_stack(&cast(
        &s,
        P0,
        &COLOSSAL_DREADMAW,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(plus(&dreadmaw, bf(&dreadmaw, P0, &COLOSSAL_DREADMAW)), 2);
    let giant = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    assert_eq!(giant.stack.len(), 1);
    let giant = resolve_top(&giant);
    assert_eq!(plus(&giant, bf(&giant, P0, &HILL_GIANT)), 0);
    // {X}{G}{G} with X 5: mana value 7, so three more than its own five.
    let hydra = cast_x(&s, P0, &VORACIOUS_HYDRA, vec![], 5, Payment::from_pool());
    assert_eq!(hydra.stack.len(), 2);
    let hydra = resolve_top(&resolve_top(&hydra));
    let id = bf(&hydra, P0, &VORACIOUS_HYDRA);
    assert_eq!(plus(&hydra, id), 8);
}

/// Runadi gives haste to your creatures with three or more +1/+1 counters,
/// and taps for {G}.
#[test]
fn runadi_hastens_creatures_with_three_counters() {
    let with = |n: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[RUNADI_BEHEMOTH_CALLER, BEAR_CUB])
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, n)
            .build();
        let bear = bf(&s, P0, &BEAR_CUB);
        s.has_keyword(bear, Keyword::Haste)
    };
    assert!(!with(2) && with(3) && with(4));
    let s = Scenario::new()
        .battlefield(P0, &[RUNADI_BEHEMOTH_CALLER])
        .build();
    let runadi = bf(&s, P0, &RUNADI_BEHEMOTH_CALLER);
    let mana = |a: &Ability| matches!(a, Ability::Activated(a) if a.mana_ability);
    let i = s.abilities_of(runadi).iter().position(mana).unwrap();
    let s = activate(&s, P0, runadi, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

/// Spectral Hunt-Caller: +1/+1 and trample for your creatures, itself among
/// them.
#[test]
fn spectral_hunt_caller_leads_the_pack() {
    let s = pool_for(Scenario::new(), P0, "{5}{G}")
        .battlefield(P0, &[SPECTRAL_HUNT_CALLER, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let s = use_ability(
        &s,
        P0,
        &SPECTRAL_HUNT_CALLER,
        "Creatures you control",
        vec![],
    )
    .unwrap();
    let s = resolve_top(&s);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(pt(&s, bf(&s, P0, &SPECTRAL_HUNT_CALLER)), (5, 5));
    assert_eq!(pt(&s, bear), (3, 3));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert_eq!(pt(&s, bf(&s, P1, &BEAR_CUB)), (2, 2));
}

/// Towering Gibbon's power is the greatest mana value among your creatures,
/// its own 4 at least.
#[test]
fn towering_gibbon_measures_the_biggest() {
    let s = Scenario::new()
        .battlefield(P0, &[TOWERING_GIBBON, BEAR_CUB, SOL_RING])
        .battlefield(P1, &[COLOSSAL_DREADMAW])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &TOWERING_GIBBON)), (4, 4));
    let s = Scenario::new()
        .battlefield(P0, &[TOWERING_GIBBON, COLOSSAL_DREADMAW])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &TOWERING_GIBBON)), (6, 4));
}

/// Zask, Skittering Swarmlord: lands and Insect spells from your graveyard,
/// nothing else.
#[test]
fn zask_plays_lands_and_insects_from_the_graveyard() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ZASK_SKITTERING_SWARMLORD])
        .graveyard(P0, &[FOREST, GIANT_LADYBUG, BEAR_CUB])
        .graveyard(P1, &[GIANT_LADYBUG])
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let bug = s.find_in_graveyard(P0, &GIANT_LADYBUG).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_in_graveyard(P1, &GIANT_LADYBUG).unwrap();
    let played = act(&s, GameAction::play_land(P0, forest).build());
    assert!(played.find_on_battlefield(P0, &FOREST).is_some());
    let cast = |card| cast_from(&s, P0, card, vec![], Payment::from_pool());
    assert!(cast(bear).is_err());
    assert!(cast(theirs).is_err());
    let s = resolve_top(&cast(bug).unwrap());
    assert!(s.find_on_battlefield(P0, &GIANT_LADYBUG).is_some());
}

/// Zask: another Insect of yours that dies goes to the bottom of the
/// library, then two cards are milled; Zask itself doesn't.
#[test]
fn zask_buries_dead_insects() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ZASK_SKITTERING_SWARMLORD, GIANT_LADYBUG, BEAR_CUB])
        .hand(P0, &[MURDER, MURDER, MURDER])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .build();
    let kill = |s: &GameState, card: &OracleId| {
        play(s, P0, &MURDER, vec![Target::Object(bf(s, P0, card))])
    };
    assert!(kill(&s, &BEAR_CUB).stack.is_empty());
    assert!(kill(&s, &ZASK_SKITTERING_SWARMLORD).stack.is_empty());
    let s = resolve_top(&kill(&s, &GIANT_LADYBUG));
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 2);
    assert_eq!(library[1], find_in_library(&s, P0, &GIANT_LADYBUG).unwrap());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
}

/// Zask's activated ability: any player's Insect, not another creature.
#[test]
fn zask_sharpens_an_insect() {
    let s = pool_for(Scenario::new(), P0, "{1}{B}")
        .battlefield(P0, &[ZASK_SKITTERING_SWARMLORD, BEAR_CUB])
        .battlefield(P1, &[GIANT_LADYBUG])
        .build();
    let aim = |at: ObjectId| {
        use_ability(
            &s,
            P0,
            &ZASK_SKITTERING_SWARMLORD,
            "Target Insect",
            vec![Target::Object(at)],
        )
    };
    assert!(aim(bf(&s, P0, &BEAR_CUB)).is_err());
    let bug = bf(&s, P1, &GIANT_LADYBUG);
    let s = resolve_top(&aim(bug).unwrap());
    assert_eq!(pt(&s, bug), (5, 1));
    assert!(s.has_keyword(bug, Keyword::Deathtouch));
}

/// Kibo, Uktabi Prince: a Banana for each player ("{T}, Sacrifice this
/// token: Add {R} or {G}. You gain 2 life"); an opponent's artifact put into
/// a graveyard grows your Apes and Monkeys; the defending player sacrifices
/// an artifact of their choice.
#[test]
fn kibo_hands_out_bananas_and_wants_them_back() {
    let s = Scenario::new()
        .battlefield(P0, &[KIBO_UKTABI_PRINCE, TOWERING_GIBBON, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &KIBO_UKTABI_PRINCE, "Banana", vec![]).unwrap());
    let banana = |s: &GameState, p| s.find_on_battlefield_named(p, "Banana");
    let mine = banana(&s, P0).unwrap();
    let eaten = activate_for_mana(&s, P0, mine, 0, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(eaten.player(P0).life, 22);
    assert_eq!(eaten.player(P0).mana_pool.units.len(), 1);
    assert!(
        eaten.stack.is_empty(),
        "your own artifact, and a mana ability"
    );
    // On its next turn Kibo attacks; P1 has only the Banana to sacrifice.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.turn.step == Step::PrecombatMain
    });
    let kibo = bf(&s, P0, &KIBO_UKTABI_PRINCE);
    let s = attack(&to_declare_attackers(&s), P0, &[kibo], P1);
    let s = resolve_stack(&s);
    assert!(banana(&s, P1).is_none());
    let grown = |c: &OracleId| plus(&s, bf(&s, P0, c));
    assert_eq!(grown(&KIBO_UKTABI_PRINCE), 1);
    assert_eq!(grown(&TOWERING_GIBBON), 1);
    assert_eq!(grown(&GRIZZLY_BEARS), 0);
}
