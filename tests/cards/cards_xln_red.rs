//! Behaviour tests for Ixalan (XLN) red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn sacrificing(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    }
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

fn declare_attackers(s: &GameState, attackers: &[ObjectId]) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::declare_attackers(
            P0,
            attackers
                .iter()
                .map(|a| AttackDeclaration {
                    attacker: *a,
                    target: AttackTarget::Player(P1),
                })
                .collect(),
        )
        .build(),
        &ApplyFlags::NONE,
    )
}

/// Gets to P1's declare-blockers decision after P0 attacks with `attackers`.
fn to_blockers(s: &GameState, attackers: &[ObjectId]) -> GameState {
    advance_until(&attack(s, P0, attackers, P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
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

/// Nest Robber, Charging Monstrosaur and Rigging Runner: numbers and
/// keywords.
#[test]
fn xln_red_keyword_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                NEST_ROBBER,
                CHARGING_MONSTROSAUR,
                RIGGING_RUNNER,
                FIRE_SHRINE_KEEPER,
            ],
        )
        .build();
    let id = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    let robber = id(&NEST_ROBBER);
    assert_eq!((s.power(robber), s.toughness(robber)), (Some(2), Some(1)));
    assert!(s.has_keyword(robber, Keyword::Haste));
    let mono = id(&CHARGING_MONSTROSAUR);
    assert_eq!((s.power(mono), s.toughness(mono)), (Some(5), Some(5)));
    assert!(s.has_keyword(mono, Keyword::Trample));
    assert!(s.has_keyword(mono, Keyword::Haste));
    assert!(s.has_keyword(id(&RIGGING_RUNNER), Keyword::FirstStrike));
    assert!(s.has_keyword(id(&FIRE_SHRINE_KEEPER), Keyword::Menace));
}

/// Rigging Runner: a +1/+1 counter only after you attacked.
#[test]
fn rigging_runner_has_raid() {
    let play = |raid: bool| {
        let s = Scenario::new()
            .hand(P0, &[RIGGING_RUNNER])
            .attacked_this_turn(raid)
            .mana(P0, ManaType::Red, 1)
            .build();
        let s = resolve_top(&cast(&s, P0, &RIGGING_RUNNER, vec![], Payment::from_pool()));
        let id = s.find_on_battlefield(P0, &RIGGING_RUNNER).unwrap();
        (s.power(id), s.toughness(id))
    };
    assert_eq!(play(true), (Some(2), Some(2)));
    assert_eq!(play(false), (Some(1), Some(1)));
}

/// Angrath's Marauders: damage from your sources is doubled, the
/// opponent's isn't.
#[test]
fn angraths_marauders_doubles_your_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGRATHS_MARAUDERS])
        .hand(P0, &[UNFRIENDLY_FIRE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNFRIENDLY_FIRE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 12);

    let theirs = Scenario::new()
        .battlefield(P0, &[ANGRATHS_MARAUDERS])
        .hand(P1, &[UNFRIENDLY_FIRE])
        .mana(P1, ManaType::Red, 5)
        .active_player(P1)
        .build();
    let theirs = resolve_top(&cast(
        &theirs,
        P1,
        &UNFRIENDLY_FIRE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(theirs.player(P0).life, 16);
}

/// Angrath's Marauders: two of them double twice (multiply by 4).
#[test]
fn two_angraths_marauders_multiply_damage_by_four() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGRATHS_MARAUDERS, ANGRATHS_MARAUDERS])
        .hand(P0, &[UNFRIENDLY_FIRE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNFRIENDLY_FIRE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 20 - 16);
}

/// Bonded Horncrest: can't attack or block alone.
#[test]
fn bonded_horncrest_needs_company() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BONDED_HORNCREST, GRIZZLY_BEARS])
        .build();
    let horncrest = s.find_on_battlefield(P0, &BONDED_HORNCREST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(declare_attackers(&s, &[horncrest]).is_err());
    assert!(declare_attackers(&s, &[horncrest, bears]).is_ok());
    assert!(declare_attackers(&s, &[bears]).is_ok());

    let b = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[BONDED_HORNCREST, HILL_GIANT])
        .build();
    let bears = b.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = b.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let horncrest = b.find_on_battlefield(P1, &BONDED_HORNCREST).unwrap();
    let giant = b.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let b = to_blockers(&b, &[bears, lions]);
    assert!(block_with(&b, &[(horncrest, bears)]).is_err(), "alone");
    assert!(block_with(&b, &[(horncrest, bears), (giant, lions)]).is_ok());
}

/// Brazen Buccaneers: haste and explore.
#[test]
fn brazen_buccaneers_explores() {
    let s = Scenario::new()
        .hand(P0, &[BRAZEN_BUCCANEERS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BRAZEN_BUCCANEERS,
        vec![],
        Payment::from_pool(),
    )));
    let id = s.find_on_battlefield(P0, &BRAZEN_BUCCANEERS).unwrap();
    assert!(s.has_keyword(id, Keyword::Haste));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Burning Sun's Avatar: 3 damage to the opponent and 3 to up to one
/// creature.
#[test]
fn burning_suns_avatar_burns_the_opponent_and_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BURNING_SUNS_AVATAR])
        .mana(P0, ManaType::Red, 6)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let entered = resolve_top(&cast(
        &s,
        P0,
        &BURNING_SUNS_AVATAR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(choose_targets_refused(
        &entered,
        vec![Target::Player(P0), Target::Object(giant)]
    ));
    let both = resolve_top(&choose_targets(
        &entered,
        P0,
        vec![Target::Player(P1), Target::Object(giant)],
    ));
    assert_eq!(both.player(P1).life, 17);
    assert!(both.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let one = resolve_top(&choose_targets(
        &entered,
        P0,
        vec![Target::Player(P1), Target::Unchosen],
    ));
    assert_eq!(one.player(P1).life, 17);
    assert!(one.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Captain Lannery Storm: a Treasure when it attacks; +1/+0 when you
/// sacrifice a Treasure.
#[test]
fn captain_lannery_storm_makes_and_eats_treasures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CAPTAIN_LANNERY_STORM])
        .build();
    let captain = s.find_on_battlefield(P0, &CAPTAIN_LANNERY_STORM).unwrap();
    let s = resolve_top(&attack(&s, P0, &[captain], P1));
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
    assert_eq!(s.power(captain), Some(2));
    let t = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let s =
        resolve_top(&activate_for_mana(&s, P0, t, 0, Payment::default(), ManaType::Red).unwrap());
    assert_eq!(count_named(&s, P0, "Treasure Token"), 0);
    assert_eq!(s.power(captain), Some(3));
}

/// Captivating Crew: steals a creature until end of turn at sorcery speed.
#[test]
fn captivating_crew_steals_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPTIVATING_CREW, GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let crew = s.find_on_battlefield(P0, &CAPTIVATING_CREW).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, crew, "Gain control");
    assert!(
        activate(
            &s,
            P0,
            crew,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "an opponent's creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            crew,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(!s.object(giant).unwrap().tapped);
    assert!(s.has_keyword(giant, Keyword::Haste));
}

/// Dinosaur Stampede: attackers get +2/+0, your Dinosaurs gain trample.
#[test]
fn dinosaur_stampede_pumps_attackers_and_tramples_dinosaurs() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, NEST_ROBBER])
        .hand(P0, &[DINOSAUR_STAMPEDE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let robber = s.find_on_battlefield(P0, &NEST_ROBBER).unwrap();
    let s = attack(&s, P0, &[bears, robber], P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DINOSAUR_STAMPEDE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.power(robber), Some(4));
    assert_eq!(s.power(lions), Some(2), "not attacking");
    assert!(s.has_keyword(robber, Keyword::Trample));
    assert!(!s.has_keyword(bears, Keyword::Trample));
}

/// Dual Shot: 1 damage to each of up to two different creatures.
#[test]
fn dual_shot_hits_two_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS, HILL_GIANT])
        .hand(P0, &[DUAL_SHOT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DUAL_SHOT,
            vec![Target::Object(lions), Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "two different creatures"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DUAL_SHOT,
        vec![Target::Object(lions), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.object(giant).unwrap().damage, 1);
}

/// Fathom Fleet Firebrand: {1}{R} for +1/+0.
#[test]
fn fathom_fleet_firebrand_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[FATHOM_FLEET_FIREBRAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let f = s.find_on_battlefield(P0, &FATHOM_FLEET_FIREBRAND).unwrap();
    let i = ability_index(&s, f, "+1/+0");
    let s = resolve_top(&activate(&s, P0, f, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(f), Some(3));
}

/// Fiery Cannonade: 2 damage to each non-Pirate creature, yours included.
#[test]
fn fiery_cannonade_spares_pirates() {
    let s = Scenario::new()
        .battlefield(P0, &[SAILOR_OF_MEANS, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS, WILY_GOBLIN])
        .hand(P0, &[FIERY_CANNONADE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FIERY_CANNONADE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SAILOR_OF_MEANS).is_some());
    assert!(s.find_on_battlefield(P1, &WILY_GOBLIN).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

/// Fire Shrine Keeper: 3 damage to each of up to two creatures.
#[test]
fn fire_shrine_keeper_blasts_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRE_SHRINE_KEEPER])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 8)
        .build();
    let keeper = s.find_on_battlefield(P0, &FIRE_SHRINE_KEEPER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, keeper, "3 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            keeper,
            i,
            vec![Target::Object(giant), Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P0, &FIRE_SHRINE_KEEPER).is_some());
}

/// Firecannon Blast: 3 damage, or 6 with raid.
#[test]
fn firecannon_blast_doubles_with_raid() {
    let play = |raid: bool| {
        let s = Scenario::new()
            .battlefield(P1, &[HEADWATER_SENTRIES])
            .hand(P0, &[FIRECANNON_BLAST])
            .attacked_this_turn(raid)
            .mana(P0, ManaType::Red, 3)
            .build();
        let t = s.find_on_battlefield(P1, &HEADWATER_SENTRIES).unwrap();
        resolve_top(&cast(
            &s,
            P0,
            &FIRECANNON_BLAST,
            vec![Target::Object(t)],
            Payment::from_pool(),
        ))
    };
    assert!(
        play(false)
            .find_on_battlefield(P1, &HEADWATER_SENTRIES)
            .is_some()
    );
    assert!(
        play(true)
            .find_in_graveyard(P1, &HEADWATER_SENTRIES)
            .is_some()
    );
}

/// Headstrong Brute: can't block; menace only with another Pirate.
#[test]
fn headstrong_brute_cant_block_and_menaces_with_a_pirate() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HEADSTRONG_BRUTE])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let brute = s.find_on_battlefield(P1, &HEADSTRONG_BRUTE).unwrap();
    assert!(!s.has_keyword(brute, Keyword::Menace));
    let b = to_blockers(&s, &[bears]);
    assert!(block_with(&b, &[(brute, bears)]).is_err());
    let with = Scenario::new()
        .battlefield(P0, &[HEADSTRONG_BRUTE, SAILOR_OF_MEANS])
        .build();
    let brute = with.find_on_battlefield(P0, &HEADSTRONG_BRUTE).unwrap();
    assert!(with.has_keyword(brute, Keyword::Menace));
}

/// Hijack: steals an artifact or creature until end of turn, untapped and
/// hasty.
#[test]
fn hijack_steals_a_creature() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[HILL_GIANT])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[HIJACK])
        .mana(P0, ManaType::Red, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &HIJACK,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &HIJACK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(!s.object(giant).unwrap().tapped);
    assert!(s.has_keyword(giant, Keyword::Haste));
}

/// Lightning-Rig Crew: pings the opponent; casting a Pirate untaps it.
#[test]
fn lightning_rig_crew_pings_and_untaps() {
    let s = Scenario::new()
        .battlefield(P0, &[LIGHTNING_RIG_CREW])
        .hand(P0, &[SAILOR_OF_MEANS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let crew = s.find_on_battlefield(P0, &LIGHTNING_RIG_CREW).unwrap();
    let i = ability_index(&s, crew, "1 damage to each opponent");
    let s = resolve_top(&activate(&s, P0, crew, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 19);
    assert!(s.object(crew).unwrap().tapped);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no trigger for a non-Pirate");
    let s = resolve_top(&s);
    assert!(s.object(crew).unwrap().tapped);
    let s = cast(&s, P0, &SAILOR_OF_MEANS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(!s.object(crew).unwrap().tapped);
}

/// Makeshift Munitions: sacrifice an artifact or creature for 1 damage.
#[test]
fn makeshift_munitions_sacrifices_for_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[MAKESHIFT_MUNITIONS, GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let m = s.find_on_battlefield(P0, &MAKESHIFT_MUNITIONS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, m, "1 damage to any target");
    assert!(
        activate(
            &s,
            P0,
            m,
            i,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(forest)],
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            m,
            i,
            vec![Target::Player(P1)],
            sacrificing(&[bears]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Otepec Huntmaster: cheaper Dinosaurs; gives a Dinosaur haste.
#[test]
fn otepec_huntmaster_discounts_and_hastes_dinosaurs() {
    let s = Scenario::new()
        .battlefield(P0, &[OTEPEC_HUNTMASTER, RAPTOR_COMPANION])
        .hand(P0, &[NEST_ROBBER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let hunt = s.find_on_battlefield(P0, &OTEPEC_HUNTMASTER).unwrap();
    let raptor = s.find_on_battlefield(P0, &RAPTOR_COMPANION).unwrap();
    assert!(
        try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err(),
        "not a Dinosaur"
    );
    let cast_robber = resolve_top(&cast(&s, P0, &NEST_ROBBER, vec![], Payment::from_pool()));
    assert!(cast_robber.find_on_battlefield(P0, &NEST_ROBBER).is_some());
    let i = ability_index(&s, hunt, "gains haste");
    assert!(
        activate(
            &s,
            P0,
            hunt,
            i,
            vec![Target::Object(hunt)],
            Payment::default()
        )
        .is_err(),
        "not a Dinosaur"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hunt,
            i,
            vec![Target::Object(raptor)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(raptor, Keyword::Haste));
}

/// Rampaging Ferocidon: nobody gains life; each creature entering costs
/// its controller 1 life.
#[test]
fn rampaging_ferocidon_stops_life_gain_and_pings_entering_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[RAMPAGING_FEROCIDON])
        .hand(P0, &[RITUAL_OF_REJUVENATION, GRIZZLY_BEARS])
        .hand(P1, &[HILL_GIANT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RITUAL_OF_REJUVENATION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20, "no life gained");
    assert!(
        s.find_in_hand(P0, &FOREST).is_some(),
        "the rest still happens"
    );
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 19);

    let theirs = Scenario::new()
        .battlefield(P0, &[RAMPAGING_FEROCIDON])
        .hand(P1, &[HILL_GIANT])
        .mana(P1, ManaType::Red, 4)
        .active_player(P1)
        .build();
    let theirs = resolve_top(&resolve_top(&cast(
        &theirs,
        P1,
        &HILL_GIANT,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(theirs.player(P1).life, 19);
}

/// Raptor Hatchling: enrage makes a 3/3 trampling Dinosaur.
#[test]
fn raptor_hatchling_makes_a_dinosaur_when_dealt_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[RAPTOR_HATCHLING])
        .hand(P1, &[LIGHTNING_STRIKE])
        .mana(P1, ManaType::Red, 2)
        .active_player(P1)
        .build();
    let h = s.find_on_battlefield(P0, &RAPTOR_HATCHLING).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_STRIKE,
        vec![Target::Object(h)],
        Payment::from_pool(),
    )));
    let dino = s.find_on_battlefield_named(P0, "Dinosaur Token").unwrap();
    assert_eq!((s.power(dino), s.toughness(dino)), (Some(3), Some(3)));
    assert!(s.has_keyword(dino, Keyword::Trample));
}

/// Repeating Barrage: 3 damage; returns from the graveyard only after
/// you've attacked.
#[test]
fn repeating_barrage_comes_back_after_an_attack() {
    let s = Scenario::new()
        .hand(P0, &[REPEATING_BARRAGE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REPEATING_BARRAGE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    let play = |raid: bool| {
        let s = Scenario::new()
            .graveyard(P0, &[REPEATING_BARRAGE])
            .attacked_this_turn(raid)
            .mana(P0, ManaType::Red, 5)
            .build();
        let card = s.find_in_graveyard(P0, &REPEATING_BARRAGE).unwrap();
        let i = ability_index(&s, card, "Return this card");
        activate(&s, P0, card, i, vec![], Payment::from_pool()).map(|s| resolve_top(&s))
    };
    assert!(play(false).is_err());
    let back = play(true).unwrap();
    assert!(back.find_in_hand(P0, &REPEATING_BARRAGE).is_some());
}

/// Rile: 1 damage to your creature, trample, and a card.
#[test]
fn rile_damages_your_creature_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[RILE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RILE,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RILE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bears).unwrap().damage, 1);
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Rowdy Crew: draws three, discards two at random, and grows if the two
/// share a card type.
#[test]
fn rowdy_crew_grows_when_the_discards_share_a_type() {
    let play = |library: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[ROWDY_CREW])
            .library(P0, library)
            .mana(P0, ManaType::Red, 4)
            .build();
        let s = resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &ROWDY_CREW,
            vec![],
            Payment::from_pool(),
        )));
        let id = s.find_on_battlefield(P0, &ROWDY_CREW).unwrap();
        assert_eq!(s.player(P0).hand.len(), 1);
        assert_eq!(s.player(P0).graveyard.len(), 2);
        (s.power(id), s.toughness(id))
    };
    assert_eq!(play(&[FOREST, ISLAND, SWAMP]), (Some(5), Some(5)));
    assert_eq!(
        play(&[FOREST, GRIZZLY_BEARS, LIGHTNING_STRIKE]),
        (Some(3), Some(3))
    );
}

/// Star of Extinction: destroys a land and deals 20 to every creature and
/// planeswalker.
#[test]
fn star_of_extinction_wipes_the_board() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .hand(P0, &[STAR_OF_EXTINCTION])
        .mana(P0, ManaType::Red, 7)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STAR_OF_EXTINCTION,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(
        s.find_on_battlefield(P0, &FOREST).is_some(),
        "other lands stay"
    );
}

/// Storm Fleet Arsonist: with raid, the opponent sacrifices a permanent of
/// their choice.
#[test]
fn storm_fleet_arsonist_makes_the_opponent_sacrifice() {
    let play = |raid: bool| {
        let s = Scenario::new()
            .battlefield(P1, &[HILL_GIANT, FOREST])
            .hand(P0, &[STORM_FLEET_ARSONIST])
            .attacked_this_turn(raid)
            .mana(P0, ManaType::Red, 5)
            .build();
        resolve_top(&cast(
            &s,
            P0,
            &STORM_FLEET_ARSONIST,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = play(true);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = choose(&s, P1, vec![forest]);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let none = play(false);
    assert!(none.stack.is_empty() && none.pending.is_none());
}

/// Storm Fleet Pyromancer: with raid, 2 damage to any target.
#[test]
fn storm_fleet_pyromancer_burns_with_raid() {
    let play = |raid: bool| {
        let s = Scenario::new()
            .hand(P0, &[STORM_FLEET_PYROMANCER])
            .attacked_this_turn(raid)
            .mana(P0, ManaType::Red, 5)
            .build();
        resolve_top(&cast(
            &s,
            P0,
            &STORM_FLEET_PYROMANCER,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = resolve_top(&choose_targets(&play(true), P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18);
    assert!(play(false).stack.is_empty());
}

/// Sun-Crowned Hunters: enrage deals 3 damage to the opponent.
#[test]
fn sun_crowned_hunters_burn_the_opponent_when_hurt() {
    let s = Scenario::new()
        .battlefield(P0, &[SUN_CROWNED_HUNTERS])
        .hand(P1, &[LIGHTNING_STRIKE])
        .mana(P1, ManaType::Red, 2)
        .active_player(P1)
        .build();
    let h = s.find_on_battlefield(P0, &SUN_CROWNED_HUNTERS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_STRIKE,
        vec![Target::Object(h)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
}

/// Swashbuckling: +2/+2 and haste.
#[test]
fn swashbuckling_gives_haste_and_size() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SWASHBUCKLING])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWASHBUCKLING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Haste));
}

/// Thrash of Raptors: +2/+0 and trample only with another Dinosaur.
#[test]
fn thrash_of_raptors_needs_another_dinosaur() {
    let alone = Scenario::new()
        .battlefield(P0, &[THRASH_OF_RAPTORS])
        .build();
    let t = alone.find_on_battlefield(P0, &THRASH_OF_RAPTORS).unwrap();
    assert_eq!(alone.power(t), Some(3));
    assert!(!alone.has_keyword(t, Keyword::Trample));
    let with = Scenario::new()
        .battlefield(P0, &[THRASH_OF_RAPTORS, NEST_ROBBER])
        .build();
    let t = with.find_on_battlefield(P0, &THRASH_OF_RAPTORS).unwrap();
    assert_eq!(with.power(t), Some(5));
    assert!(with.has_keyword(t, Keyword::Trample));
}

/// Tilonalli's Knight: +1/+1 on attack only with a Dinosaur.
#[test]
fn tilonallis_knight_grows_with_a_dinosaur() {
    let play = |dinosaur: bool| {
        let mut s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[TILONALLIS_KNIGHT]);
        if dinosaur {
            s = s.battlefield(P0, &[RAPTOR_COMPANION]);
        }
        let s = s.build();
        let k = s.find_on_battlefield(P0, &TILONALLIS_KNIGHT).unwrap();
        let s = resolve_top(&attack(&s, P0, &[k], P1));
        s.power(k)
    };
    assert_eq!(play(true), Some(3));
    assert_eq!(play(false), Some(2));
}

/// Tilonalli's Knight: the "if you control a Dinosaur" is rechecked on
/// resolution (rule 603.4).
#[test]
fn tilonallis_knight_rechecks_the_dinosaur() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TILONALLIS_KNIGHT, RAPTOR_COMPANION])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let knight = s.find_on_battlefield(P0, &TILONALLIS_KNIGHT).unwrap();
    let raptor = s.find_on_battlefield(P0, &RAPTOR_COMPANION).unwrap();
    let a = attack(&s, P0, &[knight], P1);
    assert_eq!(a.stack.len(), 1);
    let a = resolve_top(&cast(
        &a,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(raptor)],
        Payment::from_pool(),
    ));
    assert!(a.find_on_battlefield(P0, &RAPTOR_COMPANION).is_none());
    let a = resolve_top(&a);
    assert_eq!(a.power(knight), Some(2), "no Dinosaur on resolution");
}

/// Tilonalli's Skinshifter: becomes a copy of another nonlegendary
/// attacker.
#[test]
fn tilonallis_skinshifter_copies_an_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[TILONALLIS_SKINSHIFTER, HILL_GIANT, CAPTAIN_LANNERY_STORM],
        )
        .build();
    let shifter = s.find_on_battlefield(P0, &TILONALLIS_SKINSHIFTER).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let captain = s.find_on_battlefield(P0, &CAPTAIN_LANNERY_STORM).unwrap();
    let attacked = attack(&s, P0, &[shifter, giant, captain], P1);
    assert!(
        choose_targets_refused(&attacked, vec![Target::Object(captain)]),
        "legendary"
    );
    assert!(
        choose_targets_refused(&attacked, vec![Target::Object(shifter)]),
        "another creature"
    );
    let s = choose_targets(&attacked, P0, vec![Target::Object(giant)]);
    // Captain Lannery's own attack trigger is on the stack too.
    let s = resolve_top(&resolve_top(&s));
    assert_eq!((s.power(shifter), s.toughness(shifter)), (Some(3), Some(3)));
}

/// Unfriendly Fire: 4 damage to any target.
#[test]
fn unfriendly_fire_deals_four() {
    let s = Scenario::new()
        .hand(P0, &[UNFRIENDLY_FIRE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNFRIENDLY_FIRE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 16);
}

/// Wily Goblin: a Treasure as it enters.
#[test]
fn wily_goblin_makes_a_treasure() {
    let s = Scenario::new()
        .hand(P0, &[WILY_GOBLIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &WILY_GOBLIN,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
}

/// Huatli's Spurring: +2/+0, or +4/+0 with a Huatli planeswalker.
#[test]
fn huatlis_spurring_checks_for_huatli() {
    let huatli = CardDefinition::planeswalker(
        OracleId::new("test-huatli"),
        "Test Huatli",
        "{1}",
        "Huatli",
        3,
    );
    let play = |with: bool| {
        let mut s = Scenario::new().battlefield(P0, &[GRIZZLY_BEARS]);
        if with {
            s = s.permanent(P0, huatli.clone());
        }
        let s = s
            .hand(P0, &[HUATLIS_SPURRING])
            .mana(P0, ManaType::Red, 1)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &HUATLIS_SPURRING,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        s.power(bears)
    };
    assert_eq!(play(false), Some(4));
    assert_eq!(play(true), Some(6));
}

/// Vance's Blasting Cannons: at upkeep the top card is exiled and a
/// nonland card may be cast this turn; a land just stays exiled.
#[test]
fn vances_blasting_cannons_exiles_and_casts() {
    let upkeep = |top: OracleId| {
        let s = Scenario::new()
            .battlefield(
                P0,
                &[VANCES_BLASTING_CANNONS_SPITFIRE_BASTION, MOUNTAIN, MOUNTAIN],
            )
            .library(P0, &[top])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        resolve_top(&s)
    };
    let s = upkeep(LIGHTNING_STRIKE);
    let strike = exiled(&s, &LIGHTNING_STRIKE);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            strike,
            vec![Target::Player(P1)],
            Payment::tap(&mountains),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);

    let land = upkeep(FOREST);
    let forest = exiled(&land, &FOREST);
    assert!(
        cast_from(&land, P0, forest, vec![], Payment::from_pool()).is_err(),
        "a land can't be cast"
    );
}

/// Vance's Blasting Cannons: transforms when you cast your third spell in
/// a turn, not the second.
#[test]
fn vances_blasting_cannons_transforms_on_the_third_spell() {
    let play = |spells: usize| {
        let s = Scenario::new()
            .battlefield(
                P0,
                &[VANCES_BLASTING_CANNONS_SPITFIRE_BASTION, GRIZZLY_BEARS],
            )
            .hand(P0, &[SHELTERING_LIGHT, SHELTERING_LIGHT, SHELTERING_LIGHT])
            .library(P0, &[FOREST; 6])
            .mana(P0, ManaType::White, 3)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let mut s = s;
        for _ in 0..spells {
            s = cast(
                &s,
                P0,
                &SHELTERING_LIGHT,
                vec![Target::Object(bears)],
                Payment::from_pool(),
            );
            // Resolve everything, answering the scry.
            while !s.stack.is_empty() || s.pending.is_some() {
                s = match s.pending.clone() {
                    Some(Decision::EffectChoice {
                        choice: EffectChoice::Scry { .. },
                        ..
                    }) => keep_all(&s),
                    Some(Decision::EffectChoice {
                        choice: EffectChoice::Optional { .. },
                        ..
                    }) => option(&s, P0, 1),
                    None => resolve_top(&s),
                    other => panic!("unexpected {other:?}"),
                };
            }
        }
        let cannons = s
            .find_on_battlefield(P0, &VANCES_BLASTING_CANNONS_SPITFIRE_BASTION)
            .unwrap();
        face_name(&s, cannons)
    };
    assert_eq!(play(2), "Vance's Blasting Cannons");
    assert_eq!(play(3), "Spitfire Bastion");
}

/// Spitfire Bastion: taps for {R}; {2}{R}, {T} deals 3 damage to any target.
#[test]
fn spitfire_bastion_shoots() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[VANCES_BLASTING_CANNONS_SPITFIRE_BASTION])
        .mana(P0, ManaType::Red, 3)
        .build();
    let b = s
        .find_on_battlefield(P0, &VANCES_BLASTING_CANNONS_SPITFIRE_BASTION)
        .unwrap();
    let mana = activate(&s, P0, b, 0, vec![], Payment::default()).unwrap();
    assert_eq!(mana.player(P0).mana_pool.get(ManaType::Red), 4);
    let i = ability_index(&s, b, "3 damage");
    let s = resolve_top(
        &activate(&s, P0, b, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

/// Conqueror's Galleon: crewed and attacking, it's exiled at end of combat
/// and returns transformed as Conqueror's Foothold.
#[test]
fn conquerors_galleon_becomes_the_foothold() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                CONQUERORS_GALLEON_CONQUERORS_FOOTHOLD,
                HILL_GIANT,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let galleon = s
        .find_on_battlefield(P0, &CONQUERORS_GALLEON_CONQUERORS_FOOTHOLD)
        .unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(galleon), s.toughness(galleon)), (None, None));
    let i = ability_index(&s, galleon, "Crew");
    let crew = |tapped: &[ObjectId]| {
        activate(
            &s,
            P0,
            galleon,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(tapped.to_vec())],
                ..Payment::from_pool()
            },
        )
    };
    assert!(crew(&[giant]).is_err(), "crew 4 needs power 4");
    let s = resolve_top(&crew(&[giant, bears]).unwrap());
    assert!(s.is_creature(galleon));
    assert_eq!(
        (s.power(galleon), s.toughness(galleon)),
        (Some(2), Some(10))
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[galleon], P1);
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(
        s.find_on_battlefield_named(P0, "Conqueror's Galleon")
            .is_none()
    );
    let foothold = s
        .find_on_battlefield_named(P0, "Conqueror's Foothold")
        .unwrap();
    assert!(!s.object(foothold).unwrap().tapped);
}

/// Conqueror's Foothold: taps for {C}, loots, draws, and recurs.
#[test]
fn conquerors_foothold_abilities() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[CONQUERORS_GALLEON_CONQUERORS_FOOTHOLD])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let f = s
        .find_on_battlefield(P0, &CONQUERORS_GALLEON_CONQUERORS_FOOTHOLD)
        .unwrap();
    let mana = activate(&s, P0, f, 0, vec![], Payment::default()).unwrap();
    assert_eq!(mana.player(P0).mana_pool.get(ManaType::Colorless), 7);
    let draw = ability_index(&s, f, "{4}, {T}: Draw a card.");
    let drawn = resolve_top(&activate(&s, P0, f, draw, vec![], Payment::from_pool()).unwrap());
    assert!(drawn.find_in_hand(P0, &FOREST).is_some());
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let back = ability_index(&s, f, "Return target card");
    let returned = resolve_top(
        &activate(
            &s,
            P0,
            f,
            back,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(returned.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Sunbird's Invocation: casting a spell from hand reveals that many cards;
/// you may cast one of them with mana value up to that for free, and the
/// rest go to the bottom.
#[test]
fn sunbirds_invocation_casts_a_revealed_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNBIRDS_INVOCATION])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[SAVANNAH_LIONS, HILL_GIANT, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the trigger above the spell");
    let s = resolve_top(&s);
    // Hill Giant (4) is too big: the Lions are offered at once.
    let lions = find_in_library(&s, P0, &SAVANNAH_LIONS).unwrap();
    // Cast it free, as part of the resolution: it resolves before Bears.
    let cast_it = cast_from(&s, P0, lions, vec![], free()).unwrap();
    let cast_it = resolve_top(&cast_it);
    assert!(cast_it.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(cast_it.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let last = *cast_it.player(P0).library.last().unwrap();
    assert_eq!(cast_it.object(last).unwrap().card.name, "Hill Giant");
    assert_eq!(cast_it.player(P0).library.len(), 2);
    // Declining ("you may cast"): `ChooseOption` 0; both revealed cards go
    // to the bottom, Forest stays on top.
    let declined = option(&s, P0, 0);
    assert!(declined.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    assert_eq!(declined.player(P0).library.len(), 3);
    let top = *declined.player(P0).library.first().unwrap();
    assert_eq!(declined.object(top).unwrap().card.name, "Forest");
}

/// Sunbird's Invocation: a mana value 0 spell reveals nothing; an X spell
/// uses its X (mana value on the stack).
#[test]
fn sunbirds_invocation_uses_the_spells_mana_value() {
    let zero = Scenario::new()
        .battlefield(P0, &[SUNBIRDS_INVOCATION])
        .hand(P0, &[ORNITHOPTER])
        .library(P0, &[SAVANNAH_LIONS, HILL_GIANT])
        .build();
    let c = resolve_top(&cast(&zero, P0, &ORNITHOPTER, vec![], Payment::from_pool()));
    assert!(c.pending.is_none(), "nothing revealed, nothing to cast");
    let top = *c.player(P0).library.first().unwrap();
    assert_eq!(c.object(top).unwrap().card.name, "Savannah Lions");
    assert_eq!(c.player(P0).library.len(), 2);

    let s = Scenario::new()
        .battlefield(P0, &[SUNBIRDS_INVOCATION])
        .hand(P0, &[FIREBALL])
        .library(
            P0,
            &[DANITHA_CAPASHEN_PARAGON, FOREST, ISLAND, MOUNTAIN, PLAINS],
        )
        .mana(P0, ManaType::Red, 3)
        .build();
    // Fireball with X = 2 has mana value 3: three cards are revealed.
    let s = cast_x(
        &s,
        P0,
        &FIREBALL,
        vec![Target::Player(P1)],
        2,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let danitha = find_in_library(&s, P0, &DANITHA_CAPASHEN_PARAGON).unwrap();
    let s = resolve_top(&cast_from(&s, P0, danitha, vec![], free()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &DANITHA_CAPASHEN_PARAGON)
            .is_some()
    );
    assert_eq!(s.player(P0).library.len(), 4);
}

use mtg_engine::cards::token_ids;

fn xln_r_declare(s: &GameState, attackers: &[ObjectId]) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::declare_attackers(
            P1,
            attackers
                .iter()
                .map(|a| AttackDeclaration {
                    attacker: *a,
                    target: AttackTarget::Player(P0),
                })
                .collect(),
        )
        .build(),
        &ApplyFlags::NONE,
    )
}

/// Trove of Temptation: its controller's opponent must attack with at
/// least one creature if able; its controller makes a Treasure at the
/// beginning of their end step.
#[test]
fn trove_of_temptation_forces_an_attack_and_makes_treasure() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TROVE_OF_TEMPTATION])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let bears = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    assert!(xln_r_declare(&s, &[]).is_err());
    assert!(xln_r_declare(&s, &bears[..1]).is_ok());

    let s = Scenario::new()
        .battlefield(P0, &[TROVE_OF_TEMPTATION])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let treasures = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.oracle_id == Some(token_ids::TREASURE))
        .count();
    assert_eq!(treasures, 1);
}
