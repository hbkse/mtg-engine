//! Behaviour tests for the green cards whose home set is Commander Legends
//! (CMR).

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn refuses_targets(s: &GameState, player: PlayerId, targets: Vec<Target>) -> bool {
    let action = GameAction::ChooseTargets { player, targets };
    apply(s, action, &ApplyFlags::NONE).is_err()
}

fn hand_size(s: &GameState, player: PlayerId) -> usize {
    s.player(player).hand.len()
}

/// Four cascades, one after the other, each finding its own spell.
#[test]
fn apex_devastator_cascades_four_times() {
    let mut s = Scenario::new()
        .hand(P0, &[APEX_DEVASTATOR])
        .library(P0, &[SHOCK, SHOCK, SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::Green, 10)
        .build();
    s = cast(&s, P0, &APEX_DEVASTATOR, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 5);
    for n in 1..=4 {
        s = resolve_top(&s);
        let shock = exiled(&s, &SHOCK);
        s = resolve_top(&cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).unwrap());
        assert_eq!(s.player(P1).life, 20 - 2 * n);
    }
    s = resolve_top(&s);
    let hydra = bf(&s, P0, &APEX_DEVASTATOR);
    assert_eq!(pt(&s, hydra), (10, 10));
}

/// It pumps itself and your other Oozes, not theirs; with no commander the
/// upkeep ability doesn't trigger.
#[test]
fn biowaste_blob_pumps_oozes() {
    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .battlefield(P0, &[BIOWASTE_BLOB, BIOWASTE_BLOB])
        .battlefield(P1, &[BIOWASTE_BLOB])
        .unknown_library(P0, 3)
        .build();
    let mine = s.find_all_on_battlefield(P0, &BIOWASTE_BLOB);
    assert!(mine.iter().all(|b| pt(&s, *b) == (2, 2)));
    assert_eq!(pt(&s, bf(&s, P1, &BIOWASTE_BLOB)), (1, 1));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert!(s.stack.is_empty());
}

/// The target is chosen after paying; the creature that entered deals the
/// damage, as big as it is as that ability resolves.
#[test]
fn halana_has_the_creature_deal_damage() {
    let s = Scenario::new()
        .hand(P0, &[HILL_GIANT, GIANT_GROWTH])
        .battlefield(P0, &[HALANA_KESSIG_RANGER])
        .battlefield(P1, &[COLOSSAL_DREADMAW])
        .mana(P0, ManaType::Red, 6)
        .mana(P0, ManaType::Green, 1)
        .build();
    let dreadmaw = bf(&s, P1, &COLOSSAL_DREADMAW);
    let mountains = Payment::from_pool();
    let s = resolve_top(&cast(&s, P0, &HILL_GIANT, vec![], mountains));
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 1)
        .add_to(&s);
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert!(declined.stack.is_empty() && declined.pending.is_none());

    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(dreadmaw)]);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = Scenario::new().mana(P0, ManaType::Green, 1).add_to(&s);
    let s = play(&s, P0, &GIANT_GROWTH, vec![Target::Object(giant)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &COLOSSAL_DREADMAW).is_some());
}

/// If the creature is gone by then, it still deals damage equal to the power
/// it had.
#[test]
fn halanas_creature_deals_damage_after_it_left() {
    let s = Scenario::new()
        .hand(P0, &[HILL_GIANT, UNSUMMON])
        .battlefield(P0, &[HALANA_KESSIG_RANGER])
        .battlefield(P1, &[COLOSSAL_DREADMAW])
        .mana(P0, ManaType::Red, 4)
        .build();
    let dreadmaw = bf(&s, P1, &COLOSSAL_DREADMAW);
    let s = play(&s, P0, &HILL_GIANT, vec![]);
    let s = resolve_top(&Scenario::new().mana(P0, ManaType::Red, 2).add_to(&s));
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(dreadmaw)]);
    let giant = Target::Object(bf(&s, P0, &HILL_GIANT));
    let s = Scenario::new().mana(P0, ManaType::Blue, 1).add_to(&s);
    let s = resolve_top(&play(&s, P0, &UNSUMMON, vec![giant]));
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(s.object(dreadmaw).unwrap().damage, 3);
}

/// Any player's artifact, tokens included; each Golem you control and
/// Ich-Tekik get a counter.
#[test]
fn ich_tekik_grows_with_its_golems() {
    let s = Scenario::new()
        .hand(P0, &[ICH_TEKIK_SALVAGE_SPLICER, SHATTER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &ICH_TEKIK_SALVAGE_SPLICER,
        vec![],
        Payment::from_pool(),
    ));
    let golem = s.permanents().find(|o| o.card.is_token).unwrap().id;
    assert_eq!(pt(&s, golem), (3, 3));
    let ring = Target::Object(bf(&s, P1, &SOL_RING));
    let s = Scenario::new().mana(P0, ManaType::Red, 2).add_to(&s);
    let s = resolve_stack(&cast(&s, P0, &SHATTER, vec![ring], Payment::from_pool()));
    let tekik = bf(&s, P0, &ICH_TEKIK_SALVAGE_SPLICER);
    assert_eq!((pt(&s, tekik), pt(&s, golem)), ((2, 2), (4, 4)));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));

    let s = Scenario::new()
        .hand(P0, &[SHATTER])
        .mana(P0, ManaType::Red, 2)
        .add_to(&s);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SHATTER,
        vec![Target::Object(golem)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, tekik), (3, 3));
}

/// Any number of target lands, 1/1 creatures until end of turn, still lands.
#[test]
fn kamahls_will_animates_lands() {
    let s = Scenario::new()
        .hand(P0, &[KAMAHLS_WILL])
        .battlefield(P0, &[FOREST, ISLAND, SWAMP])
        .battlefield(P1, &[PLAINS])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Green, 4)
        .build();
    let [forest, island, swamp] = [&FOREST, &ISLAND, &SWAMP].map(|l| bf(&s, P0, l));
    let will = s.find_in_hand(P0, &KAMAHLS_WILL).unwrap();
    let theirs = vec![Target::Object(bf(&s, P1, &PLAINS))];
    let lands = vec![Target::Object(forest), Target::Object(island)];
    let animate = |targets: Vec<Target>| {
        let action = GameAction::cast(P0, will)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(0))
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(animate(theirs).is_err());
    let s = resolve_top(&animate(lands).unwrap());
    for land in [forest, island] {
        assert_eq!(pt(&s, land), (1, 1));
        let card = s.characteristics(land).unwrap();
        assert!(card.is_land() && card.has_subtype("Elemental"));
        for k in [Keyword::Vigilance, Keyword::Indestructible, Keyword::Haste] {
            assert!(s.has_keyword(land, k));
        }
    }
    assert_eq!(s.power(swamp), None);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.power(forest), None);
}

/// Each creature you control deals its own power; with no commander, not
/// both modes.
#[test]
fn kamahls_will_damages_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[KAMAHLS_WILL])
        .battlefield(P0, &[FOREST, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[COLOSSAL_DREADMAW, HILL_GIANT])
        .mana(P0, ManaType::Green, 4)
        .build();
    let will = s.find_in_hand(P0, &KAMAHLS_WILL).unwrap();
    let dreadmaw = bf(&s, P1, &COLOSSAL_DREADMAW);
    let forest = bf(&s, P0, &FOREST);
    let both = GameAction::cast(P0, will)
        .targets(vec![Target::Object(forest), Target::Object(dreadmaw)])
        .payment(Payment::from_pool())
        .modes(vec![0, 1])
        .build();
    assert!(apply(&s, both, &ApplyFlags::NONE).is_err());
    let target = vec![Target::Object(dreadmaw)];
    let pool = Payment::from_pool();
    let s = resolve_top(&cast_mode(&s, P0, &KAMAHLS_WILL, target, pool, Some(1)));
    assert_eq!(s.object(dreadmaw).unwrap().damage, 5);
}

/// A land lets you put a card with mana value 0 onto the battlefield; what
/// it put there doesn't trigger it again, though its own abilities work.
#[test]
fn kodama_puts_a_permanent_card_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(
            P0,
            &[FOREST, ISLAND, SHOCK, GRIZZLY_BEARS, ELVISH_VISIONARY],
        )
        .hand(P0, &[HILL_GIANT])
        .battlefield(P0, &[KODAMA_OF_THE_EAST_TREE])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let refused = |s: &GameState, card: &OracleId| {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: vec![s.find_in_hand(P0, card).unwrap()],
        };
        apply(s, action, &ApplyFlags::NONE).is_err()
    };
    let t = resolve_top(&play_land(&s, P0, &FOREST));
    assert!(refused(&t, &GRIZZLY_BEARS));
    let island = t.find_in_hand(P0, &ISLAND).unwrap();
    let t = choose(&t, P0, vec![island]);
    assert!(t.find_on_battlefield(P0, &ISLAND).is_some());
    assert!(t.stack.is_empty(), "the Island doesn't trigger it");

    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let s = resolve_top(&s);
    assert!(refused(&s, &SHOCK) && refused(&s, &HILL_GIANT));
    let declined = choose(&s, P0, vec![]);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
    let visionary = s.find_in_hand(P0, &ELVISH_VISIONARY).unwrap();
    let s = choose(&s, P0, vec![visionary]);
    assert_eq!(s.stack.len(), 1, "only the Visionary's own trigger");
    let before = hand_size(&s, P0);
    assert_eq!(hand_size(&resolve_top(&s), P0), before + 1);
}

/// A card that asks for a choice as it enters was put there with the ability
/// too.
#[test]
fn kodama_knows_the_clone_it_put_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, PHANTASMAL_IMAGE, FOREST])
        .battlefield(P0, &[KODAMA_OF_THE_EAST_TREE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    let image = s.find_in_hand(P0, &PHANTASMAL_IMAGE).unwrap();
    let s = choose(&s, P0, vec![image]);
    assert!(s.pending.is_some(), "what to copy");
    let s = choose(&s, P0, vec![bf(&s, P0, &GRIZZLY_BEARS)]);
    let bears = s
        .permanents()
        .filter(|o| face_name(&s, o.id) == "Grizzly Bears")
        .count();
    assert_eq!(bears, 2);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// "This ability" is that Kodama's: what one puts onto the battlefield
/// triggers another.
#[test]
fn kodamas_trigger_on_each_others_permanents() {
    let s = Scenario::new()
        .hand(P0, &[FOREST, ISLAND, SWAMP])
        .battlefield(
            P0,
            &[KODAMA_OF_THE_EAST_TREE, KODAMA_OF_THE_EAST_TREE, MIRROR_BOX],
        )
        .build();
    let s = play_land(&s, P0, &FOREST);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert_eq!(s.stack.len(), 2, "one more, of the other Kodama");
}

/// It and another green creature: not itself twice, nor one of another
/// color; a green creature card is found.
#[test]
fn magus_of_the_order_fetches_a_green_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGUS_OF_THE_ORDER, GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[SHIVAN_DRAGON, COLOSSAL_DREADMAW, FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let magus = bf(&s, P0, &MAGUS_OF_THE_ORDER);
    let i = ability_index(&s, magus, "Search your library");
    let use_with = |other| {
        let paid = Payment {
            additional: vec![AdditionalCost::Sacrifice(other)],
            ..Payment::from_pool()
        };
        activate(&s, P0, magus, i, vec![], paid)
    };
    assert!(use_with(magus).is_err());
    assert!(use_with(bf(&s, P0, &HILL_GIANT)).is_err());
    let s = use_with(bf(&s, P0, &GRIZZLY_BEARS)).unwrap();
    assert!(s.find_in_graveyard(P0, &MAGUS_OF_THE_ORDER).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&s);
    let refused = GameAction::ChooseObjects {
        player: P0,
        objects: vec![find_in_library(&s, P0, &SHIVAN_DRAGON).unwrap()],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let dreadmaw = find_in_library(&s, P0, &COLOSSAL_DREADMAW).unwrap();
    let s = choose(&s, P0, vec![dreadmaw]);
    assert!(s.find_on_battlefield(P0, &COLOSSAL_DREADMAW).is_some());
}

#[test]
fn natural_reclamation_cascades_and_destroys() {
    let s = Scenario::new()
        .hand(P0, &[NATURAL_RECLAMATION])
        .battlefield(P1, &[SOL_RING])
        .library(P0, &[SHOCK, FOREST])
        .mana(P0, ManaType::Green, 5)
        .build();
    let ring = Target::Object(bf(&s, P1, &SOL_RING));
    let s = play(&s, P0, &NATURAL_RECLAMATION, vec![ring]);
    let s = resolve_stack(&option(&s, P0, 0));
    assert_eq!(s.player(P1).life, 20, "the Shock wasn't cast");
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
}

/// {X}{X} for X counters, divided among target Elves (any player's) once
/// it's paid; an illegal target's counters are lost.
#[test]
fn numa_distributes_counters_among_elves() {
    let s = Scenario::new()
        .battlefield(P0, &[NUMA_JORAGA_CHIEFTAIN, ELVISH_WARRIOR, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .build();
    let numa = bf(&s, P0, &NUMA_JORAGA_CHIEFTAIN);
    let warrior = bf(&s, P0, &ELVISH_WARRIOR);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let s = resolve_top(&Scenario::new().mana(P0, ManaType::Green, 6).add_to(&s));
    assert!(pay(&s, P0, None).stack.is_empty());
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let at = |ids: &[ObjectId]| ids.iter().map(|i| Target::Object(*i)).collect::<Vec<_>>();
    assert!(refuses_targets(&s, P0, at(&[numa, warrior])), "all three");
    assert!(refuses_targets(&s, P0, at(&[numa, warrior, bears])));
    let s = choose_targets(&s, P0, at(&[numa, numa, warrior]));
    let t = resolve_top(&s);
    assert_eq!((plus(&t, numa), plus(&t, warrior)), (2, 1));

    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let s = play(&s, P0, &SHOCK, at(&[numa]));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &NUMA_JORAGA_CHIEFTAIN).is_some());
    assert_eq!(plus(&s, warrior), 1);
}

/// Up to ten, tapped, any land cards.
#[test]
fn reshape_the_earth_finds_ten_lands() {
    let s = Scenario::new()
        .hand(P0, &[RESHAPE_THE_EARTH])
        .library(P0, &[FOREST; 11])
        .library(P0, &[SHOCK])
        .mana(P0, ManaType::Green, 9)
        .build();
    let s = play(&s, P0, &RESHAPE_THE_EARTH, vec![]);
    let lands: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.is_land())
        .collect();
    let eleven = GameAction::ChooseObjects {
        player: P0,
        objects: lands.clone(),
    };
    assert!(apply(&s, eleven, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, lands[..10].to_vec());
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert_eq!(forests.len(), 10);
    assert!(forests.iter().all(|f| s.object(*f).unwrap().tapped));
}

/// The opponent chooses whether to search, what they find and which land
/// they give you; finding one, it's yours; not searching, nobody gets any.
#[test]
fn rootweaver_druid_shares_the_opponents_lands() {
    let s = Scenario::new()
        .hand(P0, &[ROOTWEAVER_DRUID])
        .library(P1, &[ISLAND, SWAMP, PLAINS, SHOCK])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = play(&s, P0, &ROOTWEAVER_DRUID, vec![]);
    let s = resolve_top(&s);
    let declined = option(&s, P1, 0);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
    assert_eq!(declined.player(P1).library.len(), 4);

    let s = option(&s, P1, 1);
    let [island, swamp, plains] =
        [&ISLAND, &SWAMP, &PLAINS].map(|l| find_in_library(&s, P1, l).unwrap());
    let three = choose(&s, P1, vec![island, swamp, plains]);
    let three = choose(&three, P1, vec![swamp]);
    let given = bf(&three, P0, &SWAMP);
    assert_eq!(three.object(given).unwrap().owner, P1);
    let kept = [bf(&three, P1, &ISLAND), bf(&three, P1, &PLAINS)];
    for land in [given, kept[0], kept[1]] {
        assert!(three.object(land).unwrap().tapped);
    }
    assert!(three.pending.is_none());

    let one = choose(&s, P1, vec![plains]);
    assert!(one.pending.is_none());
    assert!(one.find_on_battlefield(P0, &PLAINS).is_some());

    let none = choose(&s, P1, vec![]);
    assert!(none.pending.is_none());
    assert_eq!(none.player(P1).library.len(), 4);
}

/// With no commander, all X counters go on it.
#[test]
fn stumpsquall_hydra_gets_x_counters() {
    let s = Scenario::new()
        .hand(P0, &[STUMPSQUALL_HYDRA])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = cast_x(&s, P0, &STUMPSQUALL_HYDRA, vec![], 3, Payment::from_pool());
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, bf(&s, P0, &STUMPSQUALL_HYDRA)), (4, 4));
}

/// If it's gone by then, with no commander the counters go nowhere.
#[test]
fn stumpsquall_hydra_gone_first_distributes_nothing() {
    let s = Scenario::new()
        .hand(P0, &[STUMPSQUALL_HYDRA, UNSUMMON])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast_x(&s, P0, &STUMPSQUALL_HYDRA, vec![], 3, Payment::from_pool());
    let s = resolve_top(&s);
    let hydra = Target::Object(bf(&s, P0, &STUMPSQUALL_HYDRA));
    let s = resolve_top(&play(&s, P0, &UNSUMMON, vec![hydra]));
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(plus(&s, bf(&s, P0, &GRIZZLY_BEARS)), 0);
}

/// Itself and the creature it cascaded into, not one from an earlier turn;
/// each gets three counters.
#[test]
fn sweet_gum_recluse_grows_what_entered_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[SWEET_GUM_RECLUSE])
        .battlefield(P0, &[HILL_GIANT])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Green, 6)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = play(&s, P0, &SWEET_GUM_RECLUSE, vec![]);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    let s = resolve_top(&s);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let spider = bf(&s, P0, &SWEET_GUM_RECLUSE);
    assert!(refuses_targets(&s, P0, vec![Target::Object(giant)]));
    let both = vec![Target::Object(bears), Target::Object(spider)];
    let s = resolve_top(&choose_targets(&s, P0, both));
    assert_eq!((pt(&s, bears), pt(&s, spider)), ((5, 5), (3, 6)));
}

/// A land always; a creature too for the monarch; nothing is fine.
#[test]
fn court_of_bounty_puts_a_land_or_the_monarchs_creature_onto_the_battlefield() {
    let court = |monarch: PlayerId| {
        let scenario = Scenario::new()
            .battlefield(P0, &[COURT_OF_BOUNTY])
            .hand(P0, &[FOREST, SERRA_ANGEL, SHOCK])
            .monarch(monarch);
        resolve_top(&at_upkeep_of(scenario, P0))
    };
    let picks = |s: &GameState, card: &OracleId| {
        let pick = GameAction::ChooseObjects {
            player: P0,
            objects: vec![s.find_in_hand(P0, card).unwrap()],
        };
        apply(s, pick, &ApplyFlags::NONE).ok()
    };
    for (monarch, creature) in [(P0, true), (P1, false)] {
        let s = court(monarch);
        let forest = picks(&s, &FOREST).unwrap();
        assert!(forest.find_on_battlefield(P0, &FOREST).is_some());
        assert_eq!(picks(&s, &SERRA_ANGEL).is_some(), creature);
        assert!(picks(&s, &SHOCK).is_none());
        assert_eq!(hand_size(&choose(&s, P0, vec![]), P0), 3);
    }
}

/// Hexproof on everything of yours, itself included, while you're the
/// monarch.
#[test]
fn dawnglade_regent_protects_the_monarchs_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[DAWNGLADE_REGENT, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .monarch(P0)
        .build();
    let hexproof = |s: &GameState, p: PlayerId, card: &OracleId| {
        s.has_keyword(bf(s, p, card), Keyword::Hexproof)
    };
    assert!(hexproof(&s, P0, &DAWNGLADE_REGENT) && hexproof(&s, P0, &FOREST));
    assert!(!hexproof(&s, P1, &GRIZZLY_BEARS));
    let s = Scenario::new()
        .battlefield(P0, &[DAWNGLADE_REGENT])
        .hand(P0, &[DAWNGLADE_REGENT])
        .mana(P0, ManaType::Green, 7)
        .monarch(P1)
        .build();
    let regent = bf(&s, P0, &DAWNGLADE_REGENT);
    assert!(!s.has_keyword(regent, Keyword::Hexproof));
    let s = resolve_top(&play(&s, P0, &DAWNGLADE_REGENT, vec![]));
    assert_eq!(s.monarch, Some(P0));
    assert!(s.has_keyword(regent, Keyword::Hexproof));
}
