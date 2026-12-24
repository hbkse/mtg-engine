//! Behaviour tests for the green Warhammer 40,000 (40K) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

const P1P1: CounterKind = CounterKind::PlusOnePlusOne;

fn refused(s: &GameState, action: GameAction) -> bool {
    apply(s, action, &ApplyFlags::NONE).is_err()
}

fn refused_targets(s: &GameState, targets: Vec<Target>) -> bool {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "{:?}",
        s.pending
    );
    refused(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
    )
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == name && o.controller == p)
        .map(|o| o.id)
        .collect()
}

fn go_x(s: &GameState, card: &OracleId, x: u32) -> GameState {
    resolve_top(&cast_x(s, P0, card, vec![], x, Payment::from_pool()))
}

fn tapped(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().tapped
}

#[test]
fn aberrant_destroys_an_artifact_or_enchantment_of_the_damaged_player() {
    let s = Scenario::new()
        .battlefield(P0, &[ABERRANT, SOL_RING])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .counters(P0, &ABERRANT, P1P1, 2)
        .build();
    let s = attack(&to_declare_attackers(&s), P0, &[bf(&s, P0, &ABERRANT)], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.player(P1).life, 18);
    assert!(refused_targets(&s, vec![obj(bf(&s, P0, &SOL_RING))]));
    assert!(refused_targets(&s, vec![obj(bf(&s, P1, &GRIZZLY_BEARS))]));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bf(&s, P1, &SOL_RING))]));
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

#[test]
fn aberrant_enters_with_x_counters() {
    let s = Scenario::new()
        .hand(P0, &[ABERRANT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = resolve_stack(&go_x(&s, &ABERRANT, 5));
    assert_eq!(pt(&s, bf(&s, P0, &ABERRANT)), (5, 5));
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn biophagus_mana_gives_a_creature_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[BIOPHAGUS])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let plain = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert_eq!(pt(&plain, bf(&plain, P0, &GRIZZLY_BEARS)), (2, 2));
    let s = Scenario::new()
        .battlefield(P0, &[BIOPHAGUS])
        .hand(P0, &[GRIZZLY_BEARS, ORNITHOPTER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let b = bf(&s, P0, &BIOPHAGUS);
    let s = activate_for_mana(&s, P0, b, 0, Payment::default(), ManaType::Green).unwrap();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (3, 3));
    // Nothing was spent on this one.
    let s = play(&s, P0, &ORNITHOPTER, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &ORNITHOPTER)), (0, 2));
}

#[test]
fn bone_sabres_puts_four_counters_on_the_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &BONE_SABRES, P0, &GRIZZLY_BEARS)
        .build();
    let (bear, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let s = resolve_stack(&attack(&s, P0, &[bear, giant], P1));
    assert_eq!(pt(&s, bear), (6, 6));
    assert_eq!(pt(&s, giant), (3, 3));
}

#[test]
fn bone_sabres_equips_for_three() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BONE_SABRES])
        .mana(P0, ManaType::Green, 3)
        .build();
    let (bear, sabres) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &BONE_SABRES));
    let i = ability_index(&s, sabres, "Equip");
    let s = activate(&s, P0, sabres, i, vec![obj(bear)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.object(sabres).unwrap().attached_to, Some(bear));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

#[test]
fn broodlord_distributes_x_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[BROODLORD])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Green, 7)
        .mana(P1, ManaType::Red, 1)
        .build();
    let (bear, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let s = go_x(&s, &BROODLORD, 3);
    let lord = bf(&s, P0, &BROODLORD);
    assert_eq!(pt(&s, lord), (6, 6));
    assert!(refused_targets(&s, vec![obj(lord); 3]), "other creatures");
    assert!(refused_targets(&s, vec![obj(bf(&s, P1, &SERRA_ANGEL)); 3]));
    assert!(refused_targets(&s, vec![obj(bear)]), "all three counters");
    let s = choose_targets(&s, P0, vec![obj(bear), obj(bear), obj(giant)]);
    let done = resolve_top(&s);
    assert_eq!(pt(&done, bear), (4, 4));
    assert_eq!(pt(&done, giant), (4, 4));
    // The ruling: an illegal target's counters are lost.
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(&s, P1, &SHOCK, vec![obj(bear)], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(pt(&s, giant), (4, 4));
}

#[test]
fn broodlord_with_x_zero_distributes_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BROODLORD])
        .mana(P0, ManaType::Green, 4)
        .build();
    let mut s = go_x(&s, &BROODLORD, 0);
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![]);
    }
    let s = resolve_stack(&s);
    assert!(s.pending.is_none());
    assert_eq!(pt(&s, bf(&s, P0, &BROODLORD)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
}

#[test]
fn clamavus_counts_each_creatures_own_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[CLAMAVUS, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &CLAMAVUS, P1P1, 1)
        .counters(P0, &GRIZZLY_BEARS, P1P1, 2)
        .counters(P1, &GRIZZLY_BEARS, P1P1, 2)
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &CLAMAVUS)), (5, 5));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (6, 6));
    assert_eq!(pt(&s, bf(&s, P0, &HILL_GIANT)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (4, 4));
}

#[test]
fn haruspex_grows_and_turns_counters_into_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[HARUSPEX])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .counters(P0, &HARUSPEX, P1P1, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let h = bf(&s, P0, &HARUSPEX);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SHOCK,
        vec![obj(bf(&s, P1, &GRIZZLY_BEARS))],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, h), (5, 5));
    let mana = |x: u32| {
        GameAction::activate(P0, h, 1)
            .x(x)
            .mana_choice(ManaType::Blue)
            .build()
    };
    assert!(refused(&s, mana(4)), "only three counters");
    let s = act(&s, mana(2));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 2);
    assert_eq!(pt(&s, h), (3, 3));
    assert!(tapped(&s, h));
}

#[test]
fn hierophant_bio_titan_costs_less_for_counters_removed() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P0, &GRIZZLY_BEARS, P1P1, 5)
        .counters(P0, &HILL_GIANT, P1P1, 1)
        .counters(P1, &SERRA_ANGEL, P1P1, 1)
        .hand(P0, &[HIEROPHANT_BIO_TITAN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let (bear, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let titan = s.find_in_hand(P0, &HIEROPHANT_BIO_TITAN).unwrap();
    let casting = |removed: Vec<(ObjectId, u32)>| {
        GameAction::cast(P0, titan)
            .x(removed.iter().map(|r| r.1).sum())
            .payment(Payment {
                additional: vec![AdditionalCost::RemoveCountersOfKind(
                    removed.into_iter().map(|(id, n)| (id, P1P1, n)).collect(),
                )],
                ..Payment::from_pool()
            })
            .build()
    };
    let info = queries::cast_info(&s, titan, false).unwrap();
    assert!(info.has_x, "how many to remove is announced");
    assert!(refused(
        &s,
        GameAction::cast(P0, titan)
            .payment(Payment::from_pool())
            .build()
    ));
    assert!(refused(&s, casting(vec![(bear, 3)])), "six mana");
    assert!(
        refused(&s, casting(vec![(bear, 3), (angel, 1)])),
        "yours only"
    );
    let g = resolve_top(&act(&s, casting(vec![(bear, 3), (giant, 1)])));
    assert!(g.find_on_battlefield(P0, &HIEROPHANT_BIO_TITAN).is_some());
    assert_eq!(g.player(P0).mana_pool.total(), 0);
    assert_eq!((pt(&g, bear), pt(&g, giant)), ((4, 4), (3, 3)));
    // The ruling: any number can be removed, but {G}{G} is still paid.
    let g = act(&s, casting(vec![(bear, 5), (giant, 1)]));
    assert_eq!(g.player(P0).mana_pool.total(), 2);
}

#[test]
fn hierophant_bio_titan_removing_no_counters_costs_twelve() {
    let s = Scenario::new()
        .hand(P0, &[HIEROPHANT_BIO_TITAN])
        .mana(P0, ManaType::Green, 12)
        .build();
    let s = play(&s, P0, &HIEROPHANT_BIO_TITAN, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &HIEROPHANT_BIO_TITAN)), (12, 12));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

#[test]
fn hierophant_bio_titan_cant_be_blocked_by_power_two_or_less() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HIEROPHANT_BIO_TITAN])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let titan = bf(&s, P0, &HIEROPHANT_BIO_TITAN);
    let s = to_declare_blockers(&attack(&s, P0, &[titan], P1));
    assert!(try_declare_blocks(&s, P1, &[(bf(&s, P1, &GRIZZLY_BEARS), titan)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bf(&s, P1, &HILL_GIANT), titan)]).is_ok());
}

#[test]
fn hormagaunt_horde_returns_from_the_graveyard_for_a_land() {
    let s = Scenario::new()
        .graveyard(P0, &[HORMAGAUNT_HORDE])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    let no = pay(&s, P0, None);
    assert!(no.find_in_graveyard(P0, &HORMAGAUNT_HORDE).is_some());
    let yes = pay(&s, P0, Some(Payment::from_pool()));
    assert!(yes.find_in_hand(P0, &HORMAGAUNT_HORDE).is_some());
    assert_eq!(yes.player(P0).mana_pool.total(), 0);
    // On the battlefield it doesn't trigger.
    let s = Scenario::new()
        .battlefield(P0, &[HORMAGAUNT_HORDE])
        .hand(P0, &[FOREST])
        .build();
    assert!(play_land(&s, P0, &FOREST).stack.is_empty());
}

#[test]
fn lictor_needs_a_creature_entered_under_an_opponents_control() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[LICTOR])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .mana(P1, ManaType::Green, 2)
        .build();
    let without = act(&s, GameAction::pass(P1));
    let without = play(&without, P0, &LICTOR, vec![]);
    assert!(without.stack.is_empty(), "its own entering doesn't count");
    let s = play(&s, P1, &GRIZZLY_BEARS, vec![]);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_stack(&play(&s, P0, &LICTOR, vec![]));
    let warriors = named(&s, P0, "Tyranid Warrior Token");
    assert_eq!(warriors.len(), 1);
    assert_eq!(pt(&s, warriors[0]), (3, 3));
    assert!(s.has_keyword(warriors[0], Keyword::Trample));
}

#[test]
fn nexos_mana_pays_only_costs_with_x() {
    let s = Scenario::new()
        .battlefield(P0, &[NEXOS, FOREST, FOREST, STRIP_MINE])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[HORMAGAUNT_HORDE, ORNITHOPTER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let forest = bf(&s, P0, &FOREST);
    assert_eq!(
        s.abilities_of(forest).len(),
        2,
        "its own and the granted one"
    );
    assert_eq!(s.abilities_of(bf(&s, P1, &FOREST)).len(), 1);
    assert_eq!(s.abilities_of(bf(&s, P0, &STRIP_MINE)).len(), 2);
    let s = (0..2)
        .map(|i| activate(&s, P0, forest, i, vec![], Payment::default()).unwrap())
        .find(|g| g.player(P0).mana_pool.get(ManaType::Colorless) == 2)
        .unwrap();
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    let s = go_x(&s, &HORMAGAUNT_HORDE, 2);
    assert_eq!(pt(&s, bf(&s, P0, &HORMAGAUNT_HORDE)), (3, 3));
}

#[test]
fn old_one_eye_brings_a_tyranid_and_gives_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[OLD_ONE_EYE])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_stack(&play(&s, P0, &OLD_ONE_EYE, vec![]));
    let token = named(&s, P0, "Tyranid Token");
    assert_eq!(token.len(), 1);
    assert_eq!(pt(&s, token[0]), (5, 5));
    for id in [
        token[0],
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P0, &OLD_ONE_EYE),
    ] {
        assert!(s.has_keyword(id, Keyword::Trample));
    }
}

/// P0's precombat main phase begins with Old One Eye in the graveyard.
fn fast_healing(hand: &[OracleId]) -> GameState {
    let exile = CardDefinition::instant(OracleId::new("test-exile"), "Exile", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::exile(Objects::Target(0)),
    );
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .graveyard(P0, &[OLD_ONE_EYE])
        .hand(P0, hand)
        .library(P0, &[FOREST, FOREST])
        .card_in_hand(P1, exile)
        .build();
    advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.stack.len() == 1
    })
}

#[test]
fn old_one_eye_returns_for_two_discarded_cards() {
    let s = resolve_top(&fast_healing(&[SHOCK, GRIZZLY_BEARS]));
    let no = choose(&s, P0, vec![]);
    assert!(no.find_in_graveyard(P0, &OLD_ONE_EYE).is_some());
    assert_eq!(no.player(P0).hand.len(), 3);
    let discards = [&SHOCK, &GRIZZLY_BEARS].map(|c| s.find_in_hand(P0, c).unwrap());
    let s = choose(&s, P0, discards.to_vec());
    assert!(s.find_in_hand(P0, &OLD_ONE_EYE).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
    // One card isn't two.
    let s = resolve_top(&fast_healing(&[]));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn old_one_eye_exiled_in_response_stays_exiled() {
    let s = act(&fast_healing(&[SHOCK, GRIZZLY_BEARS]), GameAction::pass(P0));
    let card = s.find_in_graveyard(P0, &OLD_ONE_EYE).unwrap();
    let s = play(&s, P1, &OracleId::new("test-exile"), vec![obj(card)]);
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        let discards = [&SHOCK, &GRIZZLY_BEARS].map(|c| s.find_in_hand(P0, c).unwrap());
        s = choose(&s, P0, discards.to_vec());
    }
    assert!(s.find_in_hand(P0, &OLD_ONE_EYE).is_none());
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

#[test]
fn purestrain_genestealer_trades_a_counter_for_a_land() {
    let s = Scenario::new()
        .hand(P0, &[PURESTRAIN_GENESTEALER])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = play(&s, P0, &PURESTRAIN_GENESTEALER, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &PURESTRAIN_GENESTEALER)), (3, 3));

    let at = |counters: u32| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[PURESTRAIN_GENESTEALER])
            .counters(P0, &PURESTRAIN_GENESTEALER, P1P1, counters)
            .library(P0, &[SHOCK, FOREST, STRIP_MINE])
            .build();
        let g = bf(&s, P0, &PURESTRAIN_GENESTEALER);
        (resolve_top(&attack(&s, P0, &[g], P1)), g)
    };
    let (s, g) = at(2);
    let no = option(&s, P0, 0);
    assert_eq!(pt(&no, g), (3, 3));
    assert!(no.pending.is_none());
    let s = option(&s, P0, 1);
    assert_eq!(pt(&s, g), (2, 2));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let mine = find_in_library(&s, P0, &STRIP_MINE).unwrap();
    assert!(refused(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![mine]
        }
    ));
    let s = choose(&s, P0, vec![forest]);
    assert!(tapped(&s, bf(&s, P0, &FOREST)));
    let (s, _) = at(0);
    assert!(s.pending.is_none(), "no counter to remove");
}

#[test]
fn sporocyst_searches_for_x_basic_lands() {
    let s = Scenario::new()
        .hand(P0, &[SPOROCYST])
        .library(P0, &[FOREST, ISLAND, SWAMP, STRIP_MINE])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = go_x(&s, &SPOROCYST, 2);
    assert_eq!(pt(&s, bf(&s, P0, &SPOROCYST)), (2, 2));
    let s = resolve_top(&s);
    let land = |c: &OracleId| find_in_library(&s, P0, c).unwrap();
    let choice = |objects| GameAction::ChooseObjects {
        player: P0,
        objects,
    };
    assert!(refused(
        &s,
        choice(vec![land(&FOREST), land(&ISLAND), land(&SWAMP)])
    ));
    let s = choose(&s, P0, vec![land(&FOREST), land(&ISLAND)]);
    assert!(tapped(&s, bf(&s, P0, &FOREST)) && tapped(&s, bf(&s, P0, &ISLAND)));
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Termagant Swarm: its power as it last existed, counters and effects
/// included.
#[test]
fn termagant_swarm_leaves_as_many_tyranids_as_its_power() {
    let s = Scenario::new()
        .hand(P0, &[TERMAGANT_SWARM, GIANT_GROWTH, MURDER])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = go_x(&s, &TERMAGANT_SWARM, 2);
    let swarm = obj(bf(&s, P0, &TERMAGANT_SWARM));
    let s = play(&s, P0, &GIANT_GROWTH, vec![swarm]);
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![swarm]));
    let tokens = named(&s, P0, "Tyranid Token");
    assert_eq!(tokens.len(), 5);
    assert_eq!(pt(&s, tokens[0]), (1, 1));
}

#[test]
fn tervigon_makes_that_many_tyranids() {
    let s = Scenario::new()
        .battlefield(P0, &[TERVIGON])
        .counters(P0, &TERVIGON, P1P1, 3)
        .build();
    let s = resolve_stack(&hit_unblocked(&s, bf(&s, P0, &TERVIGON)));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(named(&s, P0, "Tyranid Token").len(), 3);
}

#[test]
fn toxicrene_replaces_all_lands_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[TOXICRENE, FOREST])
        .battlefield(P1, &[STRIP_MINE])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let (forest, mine) = (bf(&s, P0, &FOREST), bf(&s, P1, &STRIP_MINE));
    assert_eq!(s.abilities_of(forest).len(), 1);
    assert_eq!(s.abilities_of(mine).len(), 1);
    let g = activate_for_mana(&s, P0, forest, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(g.player(P0).mana_pool.get(ManaType::Blue), 1);
    let toxicrene = obj(bf(&s, P0, &TOXICRENE));
    let s = play(&s, P0, &MURDER, vec![toxicrene]);
    assert_eq!(s.abilities_of(mine).len(), 2);
}

#[test]
fn tyranid_invasion_makes_a_warrior_for_the_opponent() {
    let s = Scenario::new()
        .hand(P0, &[TYRANID_INVASION])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = play(&s, P0, &TYRANID_INVASION, vec![]);
    let warriors = named(&s, P0, "Tyranid Warrior Token");
    assert_eq!(warriors.len(), 1);
    assert_eq!(pt(&s, warriors[0]), (3, 3));
}

#[test]
fn tyrant_guard_protects_creatures_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[TYRANT_GUARD, GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("charge".into()), 1)
        .build();
    let guard = bf(&s, P0, &TYRANT_GUARD);
    let i = ability_index(&s, guard, "Sacrifice");
    let s = resolve_top(&activate(&s, P0, guard, i, vec![], Payment::default()).unwrap());
    assert!(s.find_in_graveyard(P0, &TYRANT_GUARD).is_some());
    for (card, gained) in [(&GRIZZLY_BEARS, true), (&HILL_GIANT, false)] {
        for k in [Keyword::Hexproof, Keyword::Indestructible] {
            assert_eq!(s.has_keyword(bf(&s, P0, card), k), gained);
        }
    }
}

/// Biophagus: each mana spent adds its own counter, and mana spent on
/// something other than a creature spell adds none.
#[test]
fn biophagus_counters_add_up_and_only_on_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[BIOPHAGUS, BIOPHAGUS])
        .hand(P0, &[GRIZZLY_BEARS, SOL_RING])
        .build();
    let all = s.find_all_on_battlefield(P0, &BIOPHAGUS);
    let one = activate_for_mana(&s, P0, all[0], 0, Payment::default(), ManaType::Green).unwrap();
    let ring = play(&one, P0, &SOL_RING, vec![]);
    let ring = ring.object(bf(&ring, P0, &SOL_RING)).unwrap();
    assert_eq!(ring.counter(&P1P1), 0);
    let two = activate_for_mana(&one, P0, all[1], 0, Payment::default(), ManaType::Green).unwrap();
    let s = play(&two, P0, &GRIZZLY_BEARS, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (4, 4));
}

/// Broodlord: "any number" of targets may be none, whatever X is.
#[test]
fn broodlord_may_choose_no_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BROODLORD])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_stack(&choose_targets(&go_x(&s, &BROODLORD, 2), P0, vec![]));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &BROODLORD)), (5, 5));
}

/// Hormagaunt Horde: only a land you control, and only a card still in the
/// graveyard as the ability resolves.
#[test]
fn hormagaunt_horde_needs_your_land_and_to_be_in_the_graveyard() {
    let exile = CardDefinition::instant(OracleId::new("test-exile"), "Exile", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::exile(Objects::Target(0)),
    );
    let s = Scenario::new()
        .graveyard(P0, &[HORMAGAUNT_HORDE])
        .graveyard(P1, &[HORMAGAUNT_HORDE])
        .hand(P0, &[FOREST])
        .card_in_hand(P0, exile)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = play_land(&s, P0, &FOREST);
    assert_eq!(s.stack.len(), 1, "not the opponent's");
    let card = s.find_in_graveyard(P0, &HORMAGAUNT_HORDE).unwrap();
    let s = play(&s, P0, &OracleId::new("test-exile"), vec![obj(card)]);
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = pay(&s, P0, Some(Payment::from_pool()));
    }
    assert!(s.find_in_hand(P0, &HORMAGAUNT_HORDE).is_none());
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Lictor: a creature that entered under an opponent's control counts though
/// it has died since; one that entered under yours doesn't.
#[test]
fn lictor_counts_a_creature_that_has_left() {
    let at = |caster: PlayerId| {
        let s = Scenario::new()
            .active_player(caster)
            .hand(caster, &[GRIZZLY_BEARS])
            .hand(P0, &[LICTOR, SHOCK])
            .mana(caster, ManaType::Green, 2)
            .mana(P0, ManaType::Green, 4)
            .mana(P0, ManaType::Red, 1)
            .build();
        let mut s = play(&s, caster, &GRIZZLY_BEARS, vec![]);
        if caster == P1 {
            s = act(&s, GameAction::pass(P1));
        }
        let bear = obj(bf(&s, caster, &GRIZZLY_BEARS));
        let mut s = play(&s, P0, &SHOCK, vec![bear]);
        if caster == P1 {
            s = act(&s, GameAction::pass(P1));
        }
        let lictor = s.find_in_hand(P0, &LICTOR).unwrap();
        let green = Payment::from_pool();
        let s = resolve_top(&cast_from(&s, P0, lictor, vec![], green).unwrap());
        named(&resolve_stack(&s), P0, "Tyranid Warrior Token").len()
    };
    assert_eq!(at(P1), 1);
    assert_eq!(at(P0), 0);
}

/// Nexos's rulings: an ability's cost with {X} counts, though X is 0, and
/// the mana pays any part of it; "remove any number of counters" is no {X}.
#[test]
fn nexos_mana_pays_a_cost_with_x_of_zero() {
    let s = Scenario::new()
        .battlefield(P0, &[NEXOS, FOREST, DEFENDERS_OF_HUMANITY])
        .hand(P0, &[MURDER, HIEROPHANT_BIO_TITAN])
        .counters(P0, &NEXOS, P1P1, 5)
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let (nexos, forest) = (bf(&s, P0, &NEXOS), bf(&s, P0, &FOREST));
    let s = (0..2)
        .map(|i| activate(&s, P0, forest, i, vec![], Payment::default()).unwrap())
        .find(|g| g.player(P0).mana_pool.get(ManaType::Colorless) == 2)
        .unwrap();
    // {2}{G}{G} is left of the Titan's cost, but the other mana is six.
    let titan = |s: &GameState, n: u32| {
        let card = s.find_in_hand(P0, &HIEROPHANT_BIO_TITAN).unwrap();
        let action = GameAction::cast(P0, card)
            .x(n)
            .payment(Payment {
                additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(nexos, P1P1, n)])],
                ..Payment::from_pool()
            })
            .build();
        !refused(s, action)
    };
    assert!(titan(&s, 3) && !titan(&s, 2), "the {{C}}{{C}} doesn't help");
    let murder = s.find_in_hand(P0, &MURDER).unwrap();
    let s = cast_from(&s, P0, murder, vec![obj(nexos)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
    let source = bf(&s, P0, &DEFENDERS_OF_HUMANITY);
    let i = ability_index(&s, source, "Exile this enchantment");
    let g = activate_x(&s, P0, source, i, vec![], Payment::from_pool(), 0).unwrap();
    assert_eq!(g.player(P0).mana_pool.get(ManaType::White), 0);
    assert_eq!(g.player(P0).mana_pool.total(), 2);
}

/// Purestrain Genestealer killed in response has no counter to remove.
#[test]
fn purestrain_genestealer_killed_in_response_finds_nothing() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PURESTRAIN_GENESTEALER])
        .counters(P0, &PURESTRAIN_GENESTEALER, P1P1, 2)
        .library(P0, &[FOREST])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let g = bf(&s, P0, &PURESTRAIN_GENESTEALER);
    let s = play(&attack(&s, P0, &[g], P1), P0, &MURDER, vec![obj(g)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Sporocyst: X is the one chosen for the spell, though Sporocyst has left;
/// with X 5 both of its abilities trigger; "up to" allows none.
#[test]
fn sporocyst_searches_though_it_has_died() {
    let s = Scenario::new()
        .hand(P0, &[SPOROCYST, MURDER])
        .library(P0, &[FOREST; 6])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Green, 11)
        .build();
    let s = cast_x(&s, P0, &SPOROCYST, vec![], 5, Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 2, "the draw and the search");
    let s = Scenario::new()
        .hand(P0, &[SPOROCYST, MURDER])
        .library(P0, &[FOREST; 6])
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = go_x(&s, &SPOROCYST, 1);
    let s = play(&s, P0, &MURDER, vec![obj(bf(&s, P0, &SPOROCYST))]);
    let s = resolve_top(&s);
    let none = choose(&s, P0, vec![]);
    assert_eq!(none.player(P0).library.len(), 6);
    let two = s.player(P0).library.iter().copied().take(2).collect();
    assert!(refused(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: two
        }
    ));
    let s = choose(&s, P0, vec![find_in_library(&s, P0, &FOREST).unwrap()]);
    assert!(tapped(&s, bf(&s, P0, &FOREST)));
}

/// Termagant Swarm exiled from the graveyard in response: still its power
/// on the battlefield.
#[test]
fn termagant_swarm_counts_its_last_power_wherever_its_card_went() {
    let exile = CardDefinition::instant(OracleId::new("test-exile"), "Exile", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::exile(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[TERMAGANT_SWARM])
        .counters(P0, &TERMAGANT_SWARM, P1P1, 3)
        .hand(P0, &[MURDER])
        .card_in_hand(P0, exile)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = play(&s, P0, &MURDER, vec![obj(bf(&s, P0, &TERMAGANT_SWARM))]);
    let card = s.find_in_graveyard(P0, &TERMAGANT_SWARM).unwrap();
    let s = play(&s, P0, &OracleId::new("test-exile"), vec![obj(card)]);
    let s = resolve_stack(&s);
    assert_eq!(named(&s, P0, "Tyranid Token").len(), 3);
}

/// Toxicrene, rule 614.12: a land that would enter tapped has already lost
/// that ability, and the one that triggers as it enters.
#[test]
fn toxicrene_lands_enter_without_their_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[TOXICRENE])
        .hand(P0, &[TRANQUIL_COVE])
        .build();
    let s = play_land(&s, P0, &TRANQUIL_COVE);
    let cove = bf(&s, P0, &TRANQUIL_COVE);
    assert!(!tapped(&s, cove));
    assert!(s.stack.is_empty());
    assert_eq!(s.abilities_of(cove).len(), 1);
}

/// Toxicrene's ruling: Ashaya's type-changing effect applies though Ashaya
/// loses that ability; what it makes a land loses its abilities, too.
#[test]
fn toxicrene_takes_the_abilities_of_ashayas_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[TOXICRENE, ASHAYA_SOUL_OF_THE_WILD, LLANOWAR_ELVES])
        .build();
    for card in [&TOXICRENE, &ASHAYA_SOUL_OF_THE_WILD, &LLANOWAR_ELVES] {
        let id = bf(&s, P0, card);
        let is = s.characteristics(id).unwrap();
        assert!(is.has_type(CardType::Land) && is.has_subtype("Forest"));
        assert_eq!(s.abilities_of(id).len(), 1, "{}", is.name);
        activate_for_mana(&s, P0, id, 0, Payment::default(), ManaType::Blue).unwrap();
    }
}

/// Tyrant Guard: any player's turn, yours only, and not creatures that get
/// counters later.
#[test]
fn tyrant_guard_leaves_out_opponents_and_later_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[TYRANT_GUARD, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, P1P1, 1)
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-counter"), "Counter", "{0}").spell(
                vec![TargetSpec::creature()],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: P1P1,
                    count: Amount::Fixed(1),
                },
            ),
        )
        .build();
    let guard = bf(&s, P0, &TYRANT_GUARD);
    let i = ability_index(&s, guard, "Sacrifice");
    let s = resolve_top(&activate(&s, P0, guard, i, vec![], Payment::default()).unwrap());
    let (giant, bear) = (bf(&s, P0, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let s = play(&s, P0, &OracleId::new("test-counter"), vec![obj(giant)]);
    for id in [giant, bear] {
        assert!(!s.has_keyword(id, Keyword::Indestructible));
    }
}

/// Hierophant Bio-Titan: the client is told it can be cast when counters
/// from several creatures make up the difference.
#[test]
fn hierophant_bio_titan_can_be_cast_for_counters_on_several_creatures() {
    let at = |mana: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .counters(P0, &GRIZZLY_BEARS, P1P1, 2)
            .counters(P0, &HILL_GIANT, P1P1, 2)
            .hand(P0, &[HIEROPHANT_BIO_TITAN])
            .mana(P0, ManaType::Green, mana)
            .build();
        let titan = s.find_in_hand(P0, &HIEROPHANT_BIO_TITAN).unwrap();
        queries::cast_action(&s, titan, false, None).map(|a| act(&s, a))
    };
    assert!(at(3).is_none(), "six mana with four counters");
    let s = at(4).expect("castable");
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &HILL_GIANT)), (3, 3));
    assert!(at(12).is_some());
}
