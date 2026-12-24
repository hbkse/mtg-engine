//! Behaviour tests for the green Nemesis (NEM) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn paying(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        additional,
        ..Payment::default()
    }
}

fn power_toughness(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn cast_at(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::default()))
}

/// Animate Land: a land becomes a 3/3 creature that's still a land, can
/// attack having been controlled long enough, and reverts at cleanup.
#[test]
fn animate_land_makes_a_land_a_creature_for_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ANIMATE_LAND])
        .mana(P0, ManaType::Green, 1)
        .unknown_library(P1, 2)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ANIMATE_LAND,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err()
    );
    let s = cast_at(&s, &ANIMATE_LAND, vec![Target::Object(forest)]);
    let c = s.characteristics(forest).unwrap();
    assert!(c.types.contains(&CardType::Creature));
    assert!(c.types.contains(&CardType::Land));
    assert_eq!(power_toughness(&s, forest), (3, 3));
    let attacking = attack(&to_declare_attackers(&s), P0, &[forest], P1);
    assert!(attacking.object(forest).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(
        !s.characteristics(forest)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
}

/// A land that came under your control this turn can't attack or tap for
/// mana once it's a creature (ruling; rule 302.6).
#[test]
fn animate_land_on_a_new_land_leaves_it_summoning_sick() {
    let s = Scenario::new()
        .hand(P0, &[FOREST, ANIMATE_LAND])
        .mana(P0, ManaType::Green, 1)
        .unknown_library(P1, 2)
        .build();
    let s = play_land(&s, P0, &FOREST);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    // A land that isn't a creature taps for mana right away.
    assert!(activate(&s, P0, forest, 0, vec![], Payment::default()).is_ok());
    let s = cast_at(&s, &ANIMATE_LAND, vec![Target::Object(forest)]);
    assert!(activate(&s, P0, forest, 0, vec![], Payment::default()).is_err());
    assert!(try_declare_attack(&to_declare_attackers(&s), P0, &[forest], P1).is_err());
}

/// Coiling Woodworm: power is every Forest on the battlefield, either
/// player's; toughness stays 1.
#[test]
fn coiling_woodworm_counts_all_forests() {
    let s = Scenario::new()
        .battlefield(P0, &[COILING_WOODWORM, FOREST, FOREST, SWAMP])
        .battlefield(P1, &[FOREST])
        .graveyard(P0, &[FOREST])
        .build();
    let worm = s.find_on_battlefield(P0, &COILING_WOODWORM).unwrap();
    assert_eq!(power_toughness(&s, worm), (3, 1));
}

/// Mossdog: grows when an opponent targets it, not when its controller does.
#[test]
fn mossdog_grows_only_when_an_opponent_targets_it() {
    let s = Scenario::new()
        .battlefield(P0, &[MOSSDOG])
        .hand(P0, &[GIANT_GROWTH])
        .hand(P1, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Green, 1)
        .build();
    let dog = s.find_on_battlefield(P0, &MOSSDOG).unwrap();
    let mine = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(dog)],
        Payment::default(),
    );
    assert_eq!(mine.stack.len(), 1);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(dog)],
        Payment::default(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(power_toughness(&s, dog), (2, 2));
    let s = resolve_top(&s);
    assert_eq!(power_toughness(&s, dog), (5, 5));
}

/// Nesting Wurm and Skyshroud Sentinel: an optional search for up to three
/// cards with their own name.
fn fetches_its_namesakes(card: &OracleId, green: u32) {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .library(
            P0,
            &[
                card.clone(),
                card.clone(),
                card.clone(),
                card.clone(),
                GRIZZLY_BEARS,
            ],
        )
        .mana(P0, ManaType::Green, green)
        .build();
    let s = resolve_top(&cast(&s, P0, card, vec![], Payment::default()));
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(declined.player(P0).hand.is_empty());
    let s = option(&s, P0, 1);
    let found: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|&id| s.object(id).unwrap().card.oracle_id.as_ref() == Some(card))
        .collect();
    assert_eq!(found.len(), 4);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: found.clone()
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, found[..3].to_vec());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn nesting_wurm_fetches_more_wurms() {
    fetches_its_namesakes(&NESTING_WURM, 6);
    let s = Scenario::new().battlefield(P0, &[NESTING_WURM]).build();
    let wurm = s.find_on_battlefield(P0, &NESTING_WURM).unwrap();
    assert!(s.has_keyword(wurm, Keyword::Trample));
}

#[test]
fn skyshroud_sentinel_fetches_more_sentinels() {
    fetches_its_namesakes(&SKYSHROUD_SENTINEL, 3);
}

/// Pack Hunt: finds cards sharing the target creature's name (either
/// player's creature), and nothing else.
#[test]
fn pack_hunt_searches_for_the_targets_name() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[PACK_HUNT])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_at(&s, &PACK_HUNT, vec![Target::Object(bears)]);
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![giant]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let picks = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|&id| id != giant)
        .collect();
    let s = choose(&s, P0, picks);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Refreshing Rain: free only while an opponent has a Swamp and you a Forest.
#[test]
fn refreshing_rain_is_free_with_the_right_lands() {
    let build = |mine: OracleId, theirs: OracleId| {
        Scenario::new()
            .battlefield(P0, &[mine])
            .battlefield(P1, &[theirs])
            .hand(P0, &[REFRESHING_RAIN])
            .build()
    };
    let free_cast = || Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    };
    for (mine, theirs) in [(FOREST, FOREST), (SWAMP, SWAMP), (SWAMP, FOREST)] {
        let s = build(mine, theirs);
        let target = vec![Target::Player(P0)];
        assert!(try_cast(&s, P0, &REFRESHING_RAIN, target, free_cast()).is_err());
    }
    let s = build(FOREST, SWAMP);
    let s = cast(
        &s,
        P0,
        &REFRESHING_RAIN,
        vec![Target::Player(P1)],
        free_cast(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 26);
}

/// Saproling Cluster: either player pays {1} and discards to get the token
/// themselves; without a card to discard it can't be activated.
#[test]
fn saproling_cluster_serves_any_player() {
    let s = Scenario::new()
        .battlefield(P0, &[SAPROLING_CLUSTER])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Green, 1)
        .build();
    let cluster = s.find_on_battlefield(P0, &SAPROLING_CLUSTER).unwrap();
    assert!(activate(&s, P0, cluster, 0, vec![], Payment::default()).is_err());
    let s = act(&s, GameAction::pass(P0));
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let payment = paying(vec![AdditionalCost::Discard(bears)]);
    let s = activate(&s, P1, cluster, 0, vec![], payment).unwrap();
    let s = resolve_top(&s);
    let token = s.permanents().find(|o| o.id != cluster).unwrap();
    assert_eq!(token.controller, P1);
    assert_eq!(power_toughness(&s, token.id), (1, 1));
    assert!(s.player(P1).hand.is_empty());
}

/// Seal of Strength: sacrificing it pumps a creature until end of turn.
#[test]
fn seal_of_strength_pumps_when_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[SEAL_OF_STRENGTH, GRIZZLY_BEARS])
        .build();
    let seal = s.find_on_battlefield(P0, &SEAL_OF_STRENGTH).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = activate(
        &s,
        P0,
        seal,
        0,
        vec![Target::Object(bears)],
        Payment::default(),
    )
    .unwrap();
    assert!(
        s.find_on_battlefield(P0, &SEAL_OF_STRENGTH).is_none(),
        "a cost"
    );
    let s = resolve_top(&s);
    assert_eq!(power_toughness(&s, bears), (5, 5));
}

/// Casts `card` from a pool of green mana and resolves it.
fn cast_fader(card: &OracleId) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, card, vec![], Payment::from_pool()));
    let id = s.find_on_battlefield(P0, card).unwrap();
    (s, id)
}

fn fade(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::fade())
}

#[test]
fn skyshroud_ridgeback_enters_with_two_fade_counters() {
    let (s, id) = cast_fader(&SKYSHROUD_RIDGEBACK);
    assert_eq!(fade(&s, id), 2);
    assert_eq!(power_toughness(&s, id), (2, 3));
}

#[test]
fn skyshroud_behemoth_enters_tapped_with_two_fade_counters() {
    let (s, id) = cast_fader(&SKYSHROUD_BEHEMOTH);
    assert!(s.object(id).unwrap().tapped);
    assert_eq!(fade(&s, id), 2);
}

/// Blastoderm: neither player can target it.
#[test]
fn blastoderm_has_shroud() {
    let (s, id) = cast_fader(&BLASTODERM);
    assert_eq!(fade(&s, id), 3);
    for player in [P0, P1] {
        let s = Scenario::new()
            .active_player(player)
            .battlefield(P0, &[BLASTODERM])
            .hand(player, &[GIANT_GROWTH])
            .mana(player, ManaType::Green, 1)
            .build();
        let target = s.find_on_battlefield(P0, &BLASTODERM).unwrap();
        assert!(
            try_cast(
                &s,
                player,
                &GIANT_GROWTH,
                vec![Target::Object(target)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
}

/// Woodripper: {1} and a fade counter destroy an artifact, nothing else.
#[test]
fn woodripper_destroys_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[WOODRIPPER])
        .counters(P0, &WOODRIPPER, CounterKind::fade(), 1)
        .battlefield(P1, &[SOL_RING, SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ripper = s.find_on_battlefield(P0, &WOODRIPPER).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, ripper, "Destroy target artifact");
    let destroy = |s: &GameState, t: ObjectId| {
        activate(
            s,
            P0,
            ripper,
            i,
            vec![Target::Object(t)],
            Payment::from_pool(),
        )
    };
    assert!(destroy(&s, bears).is_err());
    let s = resolve_top(&destroy(&s, ring).unwrap());
    assert!(s.object(ring).is_none());
    assert_eq!(fade(&s, ripper), 0);
    let other = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    assert!(destroy(&s, other).is_err(), "no counter left");
}

/// Skyshroud Claim: up to two Forest cards, untapped.
#[test]
fn skyshroud_claim_puts_two_forests_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[SKYSHROUD_CLAIM])
        .library(P0, &[FOREST, FOREST, FOREST, SWAMP])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = cast_at(&s, &SKYSHROUD_CLAIM, vec![]);
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![swamp]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let picks = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|&id| id != swamp)
        .take(2)
        .collect();
    let s = choose(&s, P0, picks);
    let forests: Vec<_> = s.permanents().filter(|o| o.controller == P0).collect();
    assert_eq!(forests.len(), 2);
    assert!(forests.iter().all(|o| !o.tapped));
}

/// Skyshroud Poacher: an Elf permanent card, or nothing (ruling: you do not
/// have to find one).
#[test]
fn skyshroud_poacher_puts_an_elf_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYSHROUD_POACHER])
        .library(P0, &[LLANOWAR_ELVES, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let poacher = s.find_on_battlefield(P0, &SKYSHROUD_POACHER).unwrap();
    let s = activate(&s, P0, poacher, 0, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let nothing = choose(&s, P0, vec![]);
    assert!(nothing.find_on_battlefield(P0, &LLANOWAR_ELVES).is_none());
    let elf = find_in_library(&s, P0, &LLANOWAR_ELVES).unwrap();
    let s = choose(&s, P0, vec![elf]);
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
}

/// Stampede Driver: your creatures at resolution get +1/+1 and trample
/// (ruling: not ones you get later); the cost needs a card to discard.
#[test]
fn stampede_driver_pumps_the_team_that_is_there() {
    let s = Scenario::new()
        .battlefield(P0, &[STAMPEDE_DRIVER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SWAMP, LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 3)
        .build();
    let driver = s.find_on_battlefield(P0, &STAMPEDE_DRIVER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(activate(&s, P0, driver, 0, vec![], Payment::default()).is_err());
    let swamp = s.find_in_hand(P0, &SWAMP).unwrap();
    let payment = paying(vec![AdditionalCost::Discard(swamp)]);
    let s = activate(&s, P0, driver, 0, vec![], payment).unwrap();
    let s = resolve_top(&s);
    assert_eq!(power_toughness(&s, bears), (3, 3));
    assert_eq!(power_toughness(&s, driver), (2, 2));
    assert_eq!(power_toughness(&s, giant), (3, 3));
    assert!(s.has_keyword(bears, Keyword::Trample));
    let s = resolve_top(&cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::default()));
    let elf = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert_eq!(power_toughness(&s, elf), (1, 1));
    assert!(!s.has_keyword(elf, Keyword::Trample));
}

fn saprolings(s: &GameState) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Saproling Token")
        .collect()
}

/// Two tokens made by a Saproling Burst with seven fade counters.
fn burst(battlefield: &[OracleId]) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, battlefield)
        .counters(P0, &SAPROLING_BURST, CounterKind::fade(), 7)
        .hand(P0, &[NATURALIZE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let burst = s.find_on_battlefield(P0, &SAPROLING_BURST).unwrap();
    let mut s = s;
    for _ in 0..2 {
        s = resolve_top(
            &activate(
                &s,
                P0,
                burst,
                ability_index(&s, burst, "Create a green Saproling"),
                vec![],
                Payment::default(),
            )
            .unwrap(),
        );
    }
    (s, burst)
}

/// Saproling Burst: every token's size is the counters left on the
/// enchantment that made it, not another one's.
#[test]
fn saproling_burst_tokens_shrink_as_counters_go() {
    let (s, burst) = burst(&[SAPROLING_BURST]);
    let tokens = saprolings(&s);
    assert_eq!(tokens.len(), 2);
    for t in &tokens {
        assert_eq!((s.power(*t), s.toughness(*t)), (Some(5), Some(5)));
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &NATURALIZE,
        vec![Target::Object(burst)],
        Payment::from_pool(),
    ));
    assert!(saprolings(&s).is_empty(), "0/0 without it (704.5f)");
}

/// Saproling Burst leaving destroys the tokens it created even when another
/// effect keeps them from dying as 0/0s, and no other Saproling.
#[test]
fn saproling_burst_leaving_destroys_its_tokens() {
    let (s, burst) = burst(&[SAPROLING_BURST, GLORIOUS_ANTHEM, GRIZZLY_BEARS]);
    let s = cast(
        &s,
        P0,
        &NATURALIZE,
        vec![Target::Object(burst)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    for t in saprolings(&s) {
        assert_eq!(s.toughness(t), Some(1), "0/0 with the Anthem");
    }
    assert_eq!(saprolings(&s).len(), 2);
    let s = resolve_top(&s);
    assert!(saprolings(&s).is_empty());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Fog Patch: only in the declare blockers step; unblocked attackers become
/// blocked and deal no damage to the player, even unblockable ones (ruling
/// in its text).
#[test]
fn fog_patch_blocks_every_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P1, &[FOG_PATCH])
        .mana(P1, ManaType::Green, 2)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[bears, giant], P1);
    let early = act(&s, GameAction::pass(P0));
    assert!(try_cast(&early, P1, &FOG_PATCH, vec![], Payment::from_pool()).is_err());
    let s = to_declare_blockers(&s);
    let s = try_declare_blocks(&s, P1, &[]).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let mut s = s;
    s.player_mut(P1).mana_pool.add(ManaType::Green, 2);
    let s = resolve_top(&cast(&s, P1, &FOG_PATCH, vec![], Payment::from_pool()));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 20);
}

/// Overlaid Terrain: your lands are sacrificed as it enters (ruling), and
/// lands you get afterwards make two mana of one color.
#[test]
fn overlaid_terrain_sacrifices_then_doubles_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, MOUNTAIN])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[OVERLAID_TERRAIN, PLAINS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OVERLAID_TERRAIN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
    let s = play_land(&s, P0, &PLAINS);
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let i = s
        .abilities_of(plains)
        .iter()
        .rposition(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate_for_mana(&s, P0, plains, i, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    let theirs = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert_eq!(s.could_produce(theirs), vec![ManaType::Green]);
}

/// Skyshroud Cutter: with a Forest it's cast for the opponent gaining 5.
#[test]
fn skyshroud_cutter_cast_for_an_opponents_life() {
    let free = || Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    };
    let board = |land: &OracleId| {
        Scenario::new()
            .battlefield(P0, std::slice::from_ref(land))
            .hand(P0, &[SKYSHROUD_CUTTER])
            .build()
    };
    let s = board(&MOUNTAIN);
    assert!(try_cast(&s, P0, &SKYSHROUD_CUTTER, vec![], free()).is_err());
    let s = cast(&board(&FOREST), P0, &SKYSHROUD_CUTTER, vec![], free());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 25));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SKYSHROUD_CUTTER).is_some());
}

/// Wild Mammoth goes to whoever controls more creatures at its controller's
/// upkeep, and stays on a tie.
#[test]
fn wild_mammoth_follows_the_bigger_army() {
    for (theirs, moves) in [(0, false), (1, false), (2, true)] {
        let s = Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[WILD_MAMMOTH])
            .battlefield(P1, &vec![GRIZZLY_BEARS; theirs])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let mammoth = s.find_on_battlefield(P0, &WILD_MAMMOTH).unwrap();
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Draw
        });
        assert_eq!(
            s.object(mammoth).unwrap().controller == P1,
            moves,
            "{theirs} creatures"
        );
    }
}

/// Wild Mammoth: the most creatures are counted as the trigger resolves, so a
/// player who lost it in response but still has the most gains it back.
#[test]
fn wild_mammoth_returns_from_a_theft_in_response() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[WILD_MAMMOTH])
        .battlefield(P0, &vec![GRIZZLY_BEARS; 4])
        .battlefield(P1, &[HILL_GIANT])
        .battlefield(P1, &vec![ISLAND; 6])
        .hand(P1, &[DOMINATE])
        .unknown_library(P0, 3)
        .build();
    let mammoth = s.find_on_battlefield(P0, &WILD_MAMMOTH).unwrap();
    let dominate = s.find_in_hand(P1, &DOMINATE).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = act(&s, GameAction::pass(P0));
    let steal = GameAction::cast(P1, dominate)
        .targets(vec![Target::Object(mammoth)])
        .x(3)
        .build();
    let s = act(&s, queries::auto_payment(&s, &steal).unwrap());
    let s = resolve_top(&s);
    assert_eq!(s.object(mammoth).unwrap().controller, P1);
    let s = resolve_top(&s);
    assert_eq!(s.object(mammoth).unwrap().controller, P0, "four to two");
}

/// Harvest Mage: until end of turn each of your lands makes one mana of the
/// color you name as you tap it, instead of what it would produce.
#[test]
fn harvest_mage_changes_what_your_lands_produce() {
    let s = Scenario::new()
        .battlefield(P0, &[HARVEST_MAGE, FOREST, GRUUL_TURF])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let mage = s.find_on_battlefield(P0, &HARVEST_MAGE).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mage,
            0,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    assert_eq!(s.could_produce(forest).len(), 5);
    assert_eq!(s.could_produce(mountain), vec![ManaType::Red]);
    let s = activate_for_mana(&s, P0, forest, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    // One mana, though Gruul Turf adds {R}{G}.
    let turf = s.find_on_battlefield(P0, &GRUUL_TURF).unwrap();
    let mana = s
        .abilities_of(turf)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate_for_mana(&s, P0, turf, mana, Payment::default(), ManaType::White).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

/// Reverent Silence: with a Forest it's cast for each other player gaining
/// 6 life; it destroys every enchantment.
#[test]
fn reverent_silence_cast_for_an_opponents_life() {
    let free = || Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    };
    let board = |land: &OracleId| {
        Scenario::new()
            .battlefield(P0, &[land.clone(), GLORIOUS_ANTHEM])
            .battlefield(P1, &[GLORIOUS_ANTHEM, GRIZZLY_BEARS])
            .hand(P0, &[REVERENT_SILENCE])
            .build()
    };
    let s = board(&MOUNTAIN);
    assert!(try_cast(&s, P0, &REVERENT_SILENCE, vec![], free()).is_err());
    let s = cast(&board(&FOREST), P0, &REVERENT_SILENCE, vec![], free());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 26));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GLORIOUS_ANTHEM).is_none());
    assert!(s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Harvest Mage and Nykthos: Nykthos's color (the one with the most
/// devotion unless named) and the color of the one mana made instead are
/// two choices.
#[test]
fn harvest_mage_with_nykthos_makes_two_color_choices() {
    let s = Scenario::new()
        .battlefield(P0, &[HARVEST_MAGE, NYKTHOS_SHRINE_TO_NYX, FOREST, FOREST])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let mage = s.find_on_battlefield(P0, &HARVEST_MAGE).unwrap();
    let nykthos = s.find_on_battlefield(P0, &NYKTHOS_SHRINE_TO_NYX).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(bears)],
        ..Payment::from_pool()
    };
    let mut s = resolve_top(&activate(&s, P0, mage, 0, vec![], payment).unwrap());
    for forest in &forests {
        s = activate_for_mana(&s, P0, *forest, 0, Payment::default(), ManaType::Green).unwrap();
    }
    let s = activate_for_mana(&s, P0, nykthos, 1, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}
