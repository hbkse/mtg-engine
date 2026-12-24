//! Behaviour tests for Ixalan (XLN) green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn choose_targets_refused(s: &GameState, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn block_with(s: &GameState, blocks: &[(ObjectId, ObjectId)]) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::declare_blockers(
            P1,
            blocks
                .iter()
                .map(|&(blocker, attacker)| BlockDeclaration { blocker, attacker })
                .collect(),
        )
        .build(),
        &ApplyFlags::NONE,
    )
}

fn to_blockers(s: &GameState, attackers: &[ObjectId]) -> GameState {
    advance_until(&attack(s, P0, attackers, P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

/// Ancient Brontodon, Grazing Whiptail, Carnage Tyrant: numbers and
/// keywords.
#[test]
fn xln_green_big_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ANCIENT_BRONTODON,
                GRAZING_WHIPTAIL,
                CARNAGE_TYRANT,
                SNAPPING_SAILBACK,
            ],
        )
        .build();
    let id = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    let b = id(&ANCIENT_BRONTODON);
    assert_eq!((s.power(b), s.toughness(b)), (Some(9), Some(9)));
    let w = id(&GRAZING_WHIPTAIL);
    assert_eq!((s.power(w), s.toughness(w)), (Some(3), Some(4)));
    assert!(s.has_keyword(w, Keyword::Reach));
    let t = id(&CARNAGE_TYRANT);
    assert_eq!((s.power(t), s.toughness(t)), (Some(7), Some(6)));
    assert!(s.has_keyword(t, Keyword::Trample));
    assert!(s.has_keyword(t, Keyword::Hexproof));
    assert!(s.has_keyword(id(&SNAPPING_SAILBACK), Keyword::Flash));
}

/// Carnage Tyrant can't be countered.
#[test]
fn carnage_tyrant_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[CARNAGE_TYRANT])
        .hand(P1, &[CANCEL])
        .mana(P0, ManaType::Green, 6)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P0, &CARNAGE_TYRANT, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let spell = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(s.find_on_battlefield(P0, &CARNAGE_TYRANT).is_some());
}

/// Atzocan Archer: may fight another creature as it enters.
#[test]
fn atzocan_archer_fights_another_creature() {
    let play = |yes: bool| {
        let s = Scenario::new()
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[ATZOCAN_ARCHER])
            .mana(P0, ManaType::Green, 3)
            .build();
        let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
        let s = resolve_top(&cast(&s, P0, &ATZOCAN_ARCHER, vec![], Payment::from_pool()));
        let archer = s.find_on_battlefield(P0, &ATZOCAN_ARCHER).unwrap();
        assert!(
            choose_targets_refused(&s, vec![Target::Object(archer)]),
            "another"
        );
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
        let s = option(&s, P0, usize::from(yes));
        (
            s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some(),
            s.object(archer).unwrap().damage,
        )
    };
    assert_eq!(play(true), (true, 2));
    assert_eq!(play(false), (false, 0));
}

/// Blinding Fog: damage to creatures is prevented this turn and your
/// creatures gain hexproof; players still take damage.
#[test]
fn blinding_fog_protects_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BLINDING_FOG])
        .hand(P1, &[LIGHTNING_STRIKE, LIGHTNING_STRIKE])
        .mana(P0, ManaType::Green, 3)
        .mana(P1, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &BLINDING_FOG, vec![], Payment::from_pool()));
    assert!(s.has_keyword(bears, Keyword::Hexproof));
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_STRIKE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "hexproof"
    );
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_STRIKE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 17, "players aren't protected");
}

/// Blinding Fog: damage to a creature without hexproof (the opponent's) is
/// prevented too.
#[test]
fn blinding_fog_prevents_all_damage_to_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[BLINDING_FOG, LIGHTNING_STRIKE])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &BLINDING_FOG, vec![], Payment::from_pool()));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_STRIKE,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

/// Blossom Dryad: untaps a land.
#[test]
fn blossom_dryad_untaps_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOSSOM_DRYAD])
        .battlefield_tapped(P0, &[FOREST])
        .build();
    let dryad = s.find_on_battlefield(P0, &BLOSSOM_DRYAD).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, dryad, "Untap target land");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            dryad,
            i,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!s.object(forest).unwrap().tapped);
}

/// Commune with Dinosaurs: may take a Dinosaur or land from the top five.
#[test]
fn commune_with_dinosaurs_finds_a_dinosaur_or_land() {
    let s = Scenario::new()
        .hand(P0, &[COMMUNE_WITH_DINOSAURS])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                SAVANNAH_LIONS,
                RAPTOR_COMPANION,
                FOREST,
                HILL_GIANT,
                ISLAND,
            ],
        )
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COMMUNE_WITH_DINOSAURS,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a choice, got {:?}", s.pending)
    };
    assert_eq!(
        candidates.len(),
        2,
        "the Dinosaur and the Forest, not the Island"
    );
    let raptor = find_in_library(&s, P0, &RAPTOR_COMPANION).unwrap();
    let s = choose(&s, P0, vec![raptor]);
    assert!(s.find_in_hand(P0, &RAPTOR_COMPANION).is_some());
}

/// Crash the Ramparts: +3/+3 and trample.
#[test]
fn crash_the_ramparts_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[CRASH_THE_RAMPARTS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRASH_THE_RAMPARTS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

/// Deathgorge Scavenger: exiling a creature card gains 2 life, any other
/// card grows it; you may decline.
#[test]
fn deathgorge_scavenger_eats_graveyards() {
    let play = |card: OracleId, yes: bool| {
        let s = Scenario::new()
            .graveyard(P1, std::slice::from_ref(&card))
            .hand(P0, &[DEATHGORGE_SCAVENGER])
            .mana(P0, ManaType::Green, 3)
            .build();
        let target = s.find_in_graveyard(P1, &card).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &DEATHGORGE_SCAVENGER,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(target)]));
        let s = option(&s, P0, usize::from(yes));
        let id = s.find_on_battlefield(P0, &DEATHGORGE_SCAVENGER).unwrap();
        (s.player(P0).life, s.power(id), s.exile.len())
    };
    assert_eq!(play(GRIZZLY_BEARS, true), (22, Some(3), 1));
    assert_eq!(play(FOREST, true), (20, Some(4), 1));
    assert_eq!(play(FOREST, false), (20, Some(3), 0));
}

/// Deathgorge Scavenger: also when it attacks.
#[test]
fn deathgorge_scavenger_triggers_on_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DEATHGORGE_SCAVENGER])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let id = s.find_on_battlefield(P0, &DEATHGORGE_SCAVENGER).unwrap();
    let target = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[id], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(target)]));
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).life, 22);
}

/// Deeproot Champion: a counter for each noncreature spell you cast.
#[test]
fn deeproot_champion_grows_on_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[DEEPROOT_CHAMPION])
        .hand(P0, &[CRASH_THE_RAMPARTS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let champion = s.find_on_battlefield(P0, &DEEPROOT_CHAMPION).unwrap();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.power(champion), Some(1));
    let s = cast(
        &s,
        P0,
        &CRASH_THE_RAMPARTS,
        vec![Target::Object(champion)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(champion), Some(2), "the trigger resolved first");
}

/// Deeproot Warrior: +1/+1 when blocked.
#[test]
fn deeproot_warrior_grows_when_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DEEPROOT_WARRIOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let w = s.find_on_battlefield(P0, &DEEPROOT_WARRIOR).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let b = to_blockers(&s, &[w]);
    let b = block_with(&b, &[(bears, w)]).unwrap();
    let b = advance_until(&b, |s| {
        !s.stack.is_empty() || s.turn.step == Step::CombatDamage
    });
    let b = resolve_top(&b);
    assert_eq!((b.power(w), b.toughness(w)), (Some(3), Some(3)));
}

/// Drover of the Mighty: +2/+2 with a Dinosaur; taps for any color.
#[test]
fn drover_of_the_mighty_grows_and_makes_mana() {
    let alone = Scenario::new()
        .battlefield(P0, &[DROVER_OF_THE_MIGHTY])
        .build();
    let d = alone
        .find_on_battlefield(P0, &DROVER_OF_THE_MIGHTY)
        .unwrap();
    assert_eq!(alone.power(d), Some(1));
    let mana = activate_for_mana(&alone, P0, d, 1, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(mana.player(P0).mana_pool.get(ManaType::Blue), 1);
    let with = Scenario::new()
        .battlefield(P0, &[DROVER_OF_THE_MIGHTY, NEST_ROBBER])
        .build();
    let d = with.find_on_battlefield(P0, &DROVER_OF_THE_MIGHTY).unwrap();
    assert_eq!((with.power(d), with.toughness(d)), (Some(3), Some(3)));
}

/// Emergent Growth: +5/+5, and it must be blocked if able.
#[test]
fn emergent_growth_forces_a_block() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[EMERGENT_GROWTH])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMERGENT_GROWTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(7), Some(7)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let b = to_blockers(&s, &[bears]);
    assert!(block_with(&b, &[]).is_err(), "must block if able");
    assert!(block_with(&b, &[(lions, bears)]).is_ok());
}

/// Emperor's Vanguard: explores on combat damage to a player.
#[test]
fn emperors_vanguard_explores() {
    let s = Scenario::new()
        .battlefield(P0, &[EMPERORS_VANGUARD])
        .library(P0, &[FOREST])
        .build();
    let v = s.find_on_battlefield(P0, &EMPERORS_VANGUARD).unwrap();
    let s = resolve_top(&hit_unblocked(&s, v));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P1).life, 16);
}

/// Ixalli's Diviner and Tishana's Wayfinder explore as they enter.
#[test]
fn green_explorers_explore() {
    let explore = |card: &OracleId, top: OracleId, green: u32| {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(card))
            .library(P0, &[top])
            .mana(P0, ManaType::Green, green)
            .build();
        let s = resolve_top(&resolve_top(&cast(
            &s,
            P0,
            card,
            vec![],
            Payment::from_pool(),
        )));
        let id = s.find_on_battlefield(P0, card).unwrap();
        (s, id)
    };
    let (s, diviner) = explore(&IXALLIS_DIVINER, GRIZZLY_BEARS, 2);
    let s = choose(&s, P0, vec![]);
    assert_eq!((s.power(diviner), s.toughness(diviner)), (Some(1), Some(4)));
    let (s, way) = explore(&TISHANAS_WAYFINDER, FOREST, 3);
    assert_eq!(s.power(way), Some(2));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Ixalli's Keeper: the big activation pumps and tramples.
#[test]
fn ixallis_keeper_sacrifices_for_a_big_pump() {
    let s = Scenario::new()
        .battlefield(P0, &[IXALLIS_KEEPER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 8)
        .build();
    let keeper = s.find_on_battlefield(P0, &IXALLIS_KEEPER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, keeper, "+5/+5");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            keeper,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(7), Some(7)));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(s.find_in_graveyard(P0, &IXALLIS_KEEPER).is_some());
}

/// Jade Guardian: hexproof; a counter on a Merfolk you control.
#[test]
fn jade_guardian_counters_a_merfolk() {
    let s = Scenario::new()
        .battlefield(P0, &[HEADWATER_SENTRIES, GRIZZLY_BEARS])
        .hand(P0, &[JADE_GUARDIAN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let sentries = s.find_on_battlefield(P0, &HEADWATER_SENTRIES).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &JADE_GUARDIAN, vec![], Payment::from_pool()));
    let guardian = s.find_on_battlefield(P0, &JADE_GUARDIAN).unwrap();
    assert!(s.has_keyword(guardian, Keyword::Hexproof));
    assert!(
        choose_targets_refused(&s, vec![Target::Object(bears)]),
        "a Merfolk"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(sentries)]));
    assert_eq!(
        (s.power(sentries), s.toughness(sentries)),
        (Some(3), Some(6))
    );
}

/// Jungle Delver: {3}{G} for a counter.
#[test]
fn jungle_delver_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[JUNGLE_DELVER])
        .mana(P0, ManaType::Green, 4)
        .build();
    let d = s.find_on_battlefield(P0, &JUNGLE_DELVER).unwrap();
    let i = ability_index(&s, d, "+1/+1 counter");
    let s = resolve_top(&activate(&s, P0, d, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(d), Some(2));
}

/// Kumena's Speaker: +1/+1 with another Merfolk or an Island of yours.
#[test]
fn kumenas_speaker_checks_merfolk_and_islands() {
    let power = |others: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[KUMENAS_SPEAKER])
            .battlefield(P0, others)
            .battlefield(P1, theirs)
            .build();
        let k = s.find_on_battlefield(P0, &KUMENAS_SPEAKER).unwrap();
        s.power(k)
    };
    assert_eq!(power(&[], &[]), Some(1));
    assert_eq!(power(&[HEADWATER_SENTRIES], &[]), Some(2));
    assert_eq!(power(&[ISLAND], &[]), Some(2));
    assert_eq!(power(&[FOREST], &[ISLAND, HEADWATER_SENTRIES]), Some(1));
}

/// Old-Growth Dryads: each opponent may fetch a basic land, tapped.
#[test]
fn old_growth_dryads_ramp_the_opponent() {
    let s = Scenario::new()
        .hand(P0, &[OLD_GROWTH_DRYADS])
        .library(P1, &[GRIZZLY_BEARS, FOREST])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &OLD_GROWTH_DRYADS,
        vec![],
        Payment::from_pool(),
    )));
    let declined = option(&s, P1, 0);
    assert!(declined.find_on_battlefield(P1, &FOREST).is_none());
    let yes = option(&s, P1, 1);
    let forest = find_in_library(&yes, P1, &FOREST).unwrap();
    let yes = choose(&yes, P1, vec![forest]);
    let land = yes.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(yes.object(land).unwrap().tapped);
}

/// Pounce: your creature fights one you don't control.
#[test]
fn pounce_fights() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[POUNCE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &POUNCE,
            vec![Target::Object(giant), Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &POUNCE,
        vec![Target::Object(giant), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

/// Ranging Raptors, Ravenous Daggertooth, Ripjaw Raptor and Snapping
/// Sailback: their enrage payoffs when hit by Lightning Strike.
#[test]
fn enrage_payoffs() {
    let hit = |card: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .hand(P1, &[LIGHTNING_STRIKE])
            .library(P0, &[ISLAND])
            .library(P0, &[FOREST])
            .mana(P1, ManaType::Red, 2)
            .active_player(P1)
            .build();
        let c = s.find_on_battlefield(P0, &card).unwrap();
        let s = resolve_top(&cast(
            &s,
            P1,
            &LIGHTNING_STRIKE,
            vec![Target::Object(c)],
            Payment::from_pool(),
        ));
        (resolve_top(&s), c)
    };
    // Ravenous Daggertooth (3/2) dies but its trigger still gains life.
    let (s, _) = hit(RAVENOUS_DAGGERTOOTH);
    assert_eq!(s.player(P0).life, 22);
    // Ripjaw Raptor (4/5) survives and draws.
    let (s, raptor) = hit(RIPJAW_RAPTOR);
    assert!(s.object(raptor).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
    // Snapping Sailback (4/4) survives and grows.
    let (s, sailback) = hit(SNAPPING_SAILBACK);
    assert_eq!(
        (s.power(sailback), s.toughness(sailback)),
        (Some(5), Some(5))
    );
    // Ranging Raptors (2/3) dies; the trigger may fetch a tapped basic.
    let (s, _) = hit(RANGING_RAPTORS);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let declined = option(&s, P0, 0);
    assert!(declined.find_on_battlefield(P0, &FOREST).is_none());
    let yes = choose(&option(&s, P0, 1), P0, vec![forest]);
    let land = yes.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(yes.object(land).unwrap().tapped);
}

/// River Heralds' Boon: a counter on a creature and on up to one Merfolk.
#[test]
fn river_heralds_boon_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HEADWATER_SENTRIES])
        .hand(P0, &[RIVER_HERALDS_BOON])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let sentries = s.find_on_battlefield(P0, &HEADWATER_SENTRIES).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RIVER_HERALDS_BOON,
            vec![Target::Object(sentries), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "the second target is a Merfolk"
    );
    let both = resolve_top(&cast(
        &s,
        P0,
        &RIVER_HERALDS_BOON,
        vec![Target::Object(bears), Target::Object(sentries)],
        Payment::from_pool(),
    ));
    assert_eq!(both.power(bears), Some(3));
    assert_eq!(both.power(sentries), Some(3));
    let one = resolve_top(&cast(
        &s,
        P0,
        &RIVER_HERALDS_BOON,
        vec![Target::Object(bears), Target::Unchosen],
        Payment::from_pool(),
    ));
    assert_eq!(one.power(bears), Some(3));
    assert_eq!(one.power(sentries), Some(2));
}

/// Savage Stomp: counter, then fight; {2} cheaper targeting your Dinosaur.
#[test]
fn savage_stomp_fights_and_discounts_for_dinosaurs() {
    let s = Scenario::new()
        .battlefield(P0, &[LOOMING_ALTISAUR, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[SAVAGE_STOMP])
        .mana(P0, ManaType::Green, 1)
        .build();
    let robber = s.find_on_battlefield(P0, &LOOMING_ALTISAUR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SAVAGE_STOMP,
            vec![Target::Object(bears), Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "full price for a non-Dinosaur"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SAVAGE_STOMP,
        vec![Target::Object(robber), Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(robber), s.toughness(robber)), (Some(2), Some(8)));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

/// Shapers' Sanctuary: draw when an opponent targets your creature.
#[test]
fn shapers_sanctuary_draws_when_your_creature_is_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[SHAPERS_SANCTUARY, HILL_GIANT])
        .hand(P1, &[LIGHTNING_STRIKE])
        .library(P0, &[FOREST])
        .mana(P1, ManaType::Red, 2)
        .active_player(P1)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_STRIKE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let yes = option(&s, P0, 1);
    assert!(yes.find_in_hand(P0, &FOREST).is_some());
    let no = option(&s, P0, 0);
    assert!(no.find_in_hand(P0, &FOREST).is_none());
}

/// Slice in Twain: destroys an artifact or enchantment and draws.
#[test]
fn slice_in_twain_destroys_and_draws() {
    let s = Scenario::new()
        .battlefield(P1, &[PIRATES_CUTLASS, GRIZZLY_BEARS])
        .hand(P0, &[SLICE_IN_TWAIN])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let cutlass = s.find_on_battlefield(P1, &PIRATES_CUTLASS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SLICE_IN_TWAIN,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SLICE_IN_TWAIN,
        vec![Target::Object(cutlass)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &PIRATES_CUTLASS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Spike-Tailed Ceratops: blocks two attackers.
#[test]
fn spike_tailed_ceratops_blocks_two_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[SPIKE_TAILED_CERATOPS, HILL_GIANT])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let ceratops = s.find_on_battlefield(P1, &SPIKE_TAILED_CERATOPS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let b = to_blockers(&s, &[bears, lions]);
    assert!(block_with(&b, &[(ceratops, bears), (ceratops, lions)]).is_ok());
    assert!(block_with(&b, &[(giant, bears), (giant, lions)]).is_err());
}

/// Thundering Spineback: other Dinosaurs get +1/+1; {5}{G} makes a
/// trampling 3/3.
#[test]
fn thundering_spineback_pumps_and_makes_dinosaurs() {
    let s = Scenario::new()
        .battlefield(P0, &[THUNDERING_SPINEBACK, NEST_ROBBER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let spine = s.find_on_battlefield(P0, &THUNDERING_SPINEBACK).unwrap();
    let robber = s.find_on_battlefield(P0, &NEST_ROBBER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(robber), Some(3));
    assert_eq!(s.power(bears), Some(2));
    assert_eq!(s.power(spine), Some(5), "other Dinosaurs only");
    let i = ability_index(&s, spine, "Create a 3/3");
    let s = resolve_top(&activate(&s, P0, spine, i, vec![], Payment::from_pool()).unwrap());
    let token = s.find_on_battlefield_named(P0, "Dinosaur Token").unwrap();
    assert_eq!((s.power(token), s.toughness(token)), (Some(4), Some(4)));
    assert!(s.has_keyword(token, Keyword::Trample));
}

/// Verdant Rebirth: a creature that dies this turn returns to hand; draw.
#[test]
fn verdant_rebirth_returns_a_dying_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[VERDANT_REBIRTH])
        .hand(P1, &[LIGHTNING_STRIKE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VERDANT_REBIRTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_STRIKE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
}

/// Verdant Sun's Avatar: gain life equal to the toughness of each creature
/// of yours that enters, itself included.
#[test]
fn verdant_suns_avatar_gains_toughness() {
    let s = Scenario::new()
        .hand(P0, &[VERDANT_SUNS_AVATAR, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 9)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &VERDANT_SUNS_AVATAR,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 25, "its own toughness");
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 27);
}

/// Verdant Sun's Avatar: the life gained uses the entering creature's
/// last-known toughness if it has left by resolution.
#[test]
fn verdant_suns_avatar_uses_last_known_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[VERDANT_SUNS_AVATAR])
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = c.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(c.stack.len(), 1, "the trigger");
    let c = cast(
        &c,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let c = resolve_top(&c);
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let c = resolve_top(&c);
    assert_eq!(
        c.player(P0).life,
        22,
        "its toughness of 2 as it last existed"
    );
}

/// Vineshaper Mystic: counters on up to two Merfolk you control.
#[test]
fn vineshaper_mystic_counters_two_merfolk() {
    let s = Scenario::new()
        .battlefield(P0, &[HEADWATER_SENTRIES, JUNGLE_DELVER, GRIZZLY_BEARS])
        .hand(P0, &[VINESHAPER_MYSTIC])
        .mana(P0, ManaType::Green, 3)
        .build();
    let sentries = s.find_on_battlefield(P0, &HEADWATER_SENTRIES).unwrap();
    let delver = s.find_on_battlefield(P0, &JUNGLE_DELVER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VINESHAPER_MYSTIC,
        vec![],
        Payment::from_pool(),
    ));
    assert!(choose_targets_refused(&s, vec![Target::Object(bears)]));
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(sentries), Target::Object(delver)],
    ));
    assert_eq!(s.power(sentries), Some(3));
    assert_eq!(s.power(delver), Some(2));
}

/// Waker of the Wilds: X counters on a land, which becomes a 0/0 Elemental
/// creature with haste, permanently.
#[test]
fn waker_of_the_wilds_animates_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[WAKER_OF_THE_WILDS, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let waker = s.find_on_battlefield(P0, &WAKER_OF_THE_WILDS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, waker, "Put X +1/+1 counters");
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            waker,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool(),
            2,
        )
        .unwrap(),
    );
    assert!(s.is_creature(forest));
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(2), Some(2)));
    assert!(s.has_keyword(forest, Keyword::Haste));
    let c = s.characteristics(forest).unwrap();
    assert!(c.has_subtype("Elemental"));
}

/// Wildgrowth Walker: a counter and 3 life whenever a creature of yours
/// explores.
#[test]
fn wildgrowth_walker_rewards_exploring() {
    let s = Scenario::new()
        .battlefield(P0, &[WILDGROWTH_WALKER])
        .hand(P0, &[TISHANAS_WAYFINDER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let walker = s.find_on_battlefield(P0, &WILDGROWTH_WALKER).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &TISHANAS_WAYFINDER,
        vec![],
        Payment::from_pool(),
    )));
    let s = resolve_top(&s);
    assert_eq!((s.power(walker), s.toughness(walker)), (Some(2), Some(4)));
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(count_named(&s, P0, "Wildgrowth Walker"), 1);
}
