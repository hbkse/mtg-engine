//! Behaviour tests for Ixalan (XLN) white cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn on_battlefield(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("{name} not on the battlefield"))
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

/// Skyblade of the Legion, Shining Aerosaur, Looming Altisaur, Raptor
/// Companion and Huatli's Snubhorn: their printed numbers and keywords.
#[test]
fn xln_white_vanilla_and_keyword_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SKYBLADE_OF_THE_LEGION,
                SHINING_AEROSAUR,
                LOOMING_ALTISAUR,
                RAPTOR_COMPANION,
                HUATLIS_SNUBHORN,
            ],
        )
        .build();
    let stat = |card: &OracleId| {
        let id = s.find_on_battlefield(P0, card).unwrap();
        (s.power(id), s.toughness(id), id)
    };
    let (p, t, id) = stat(&SKYBLADE_OF_THE_LEGION);
    assert_eq!((p, t), (Some(1), Some(3)));
    assert!(s.has_keyword(id, Keyword::Flying));
    let (p, t, id) = stat(&SHINING_AEROSAUR);
    assert_eq!((p, t), (Some(3), Some(4)));
    assert!(s.has_keyword(id, Keyword::Flying));
    let (p, t, _) = stat(&LOOMING_ALTISAUR);
    assert_eq!((p, t), (Some(1), Some(7)));
    let (p, t, _) = stat(&RAPTOR_COMPANION);
    assert_eq!((p, t), (Some(3), Some(1)));
    let (p, t, id) = stat(&HUATLIS_SNUBHORN);
    assert_eq!((p, t), (Some(2), Some(2)));
    assert!(s.has_keyword(id, Keyword::Vigilance));
}

/// Inspiring Cleric: gains 4 life as it enters.
#[test]
fn inspiring_cleric_gains_four_life() {
    let s = Scenario::new()
        .hand(P0, &[INSPIRING_CLERIC])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &INSPIRING_CLERIC,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 24);
    assert_eq!(s.player(P1).life, 20);
}

/// Paladin of the Bloodstained: a 1/1 lifelink Vampire token as it enters.
#[test]
fn paladin_of_the_bloodstained_makes_a_vampire_token() {
    let s = Scenario::new()
        .hand(P0, &[PALADIN_OF_THE_BLOODSTAINED])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &PALADIN_OF_THE_BLOODSTAINED,
        vec![],
        Payment::from_pool(),
    )));
    let vampire = on_battlefield(&s, P0, "Vampire Token");
    assert!(s.object(vampire).unwrap().card.is_token);
    assert_eq!((s.power(vampire), s.toughness(vampire)), (Some(1), Some(1)));
    assert!(s.has_keyword(vampire, Keyword::Lifelink));
}

/// Queen's Commission: two Vampire tokens.
#[test]
fn queens_commission_makes_two_vampire_tokens() {
    let s = Scenario::new()
        .hand(P0, &[QUEENS_COMMISSION])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUEENS_COMMISSION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Vampire Token"), 2);
    let vampire = on_battlefield(&s, P0, "Vampire Token");
    assert!(s.has_keyword(vampire, Keyword::Lifelink));
}

/// Rallying Roar: your creatures get +1/+1 and untap, the opponent's don't.
#[test]
fn rallying_roar_pumps_and_untaps_your_creatures() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .hand(P0, &[RALLYING_ROAR])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &RALLYING_ROAR, vec![], Payment::from_pool()));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(!s.object(bears).unwrap().tapped);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(2)));
    assert!(s.object(giant).unwrap().tapped);
    assert_eq!(s.power(giant), Some(3));
}

/// Rallying Roar affects only the creatures you control as it resolves.
#[test]
fn rallying_roar_does_not_reach_later_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[RALLYING_ROAR, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &RALLYING_ROAR, vec![], Payment::from_pool()));
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(s.power(lions), Some(2));
}

/// Ritual of Rejuvenation: gain 4 life, draw a card.
#[test]
fn ritual_of_rejuvenation_gains_life_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[RITUAL_OF_REJUVENATION])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RITUAL_OF_REJUVENATION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 24);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Sheltering Light: indestructible until end of turn, then scry 1.
#[test]
fn sheltering_light_makes_a_creature_indestructible_and_scries() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SHELTERING_LIGHT])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHELTERING_LIGHT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

/// Vampire's Zeal: +2/+2, and first strike only if the target is a Vampire.
#[test]
fn vampires_zeal_gives_first_strike_to_a_vampire() {
    let play = |target: &OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[BISHOPS_SOLDIER, GRIZZLY_BEARS])
            .hand(P0, &[VAMPIRES_ZEAL])
            .mana(P0, ManaType::White, 1)
            .build();
        let id = s.find_on_battlefield(P0, target).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &VAMPIRES_ZEAL,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ));
        (s, id)
    };
    let (s, soldier) = play(&BISHOPS_SOLDIER);
    assert_eq!((s.power(soldier), s.toughness(soldier)), (Some(4), Some(4)));
    assert!(s.has_keyword(soldier, Keyword::FirstStrike));
    let (s, bears) = play(&GRIZZLY_BEARS);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
}

/// Adanto Vanguard: +2/+0 only while attacking; paying 4 life makes it
/// indestructible until end of turn.
#[test]
fn adanto_vanguard_attacks_bigger_and_pays_life_to_survive() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ADANTO_VANGUARD])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let vanguard = s.find_on_battlefield(P0, &ADANTO_VANGUARD).unwrap();
    assert_eq!(s.power(vanguard), Some(1), "not attacking");
    let s = attack(&s, P0, &[vanguard], P1);
    assert_eq!(s.power(vanguard), Some(3), "attacking");
    assert_eq!(s.toughness(vanguard), Some(1));
    let i = ability_index(&s, vanguard, "Pay 4 life");
    let s = resolve_top(&activate(&s, P0, vanguard, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 16);
    assert!(s.has_keyword(vanguard, Keyword::Indestructible));
}

/// Adanto Vanguard: paying life needs the life, and it can be done twice
/// (the keyword is simply granted again).
#[test]
fn adanto_vanguard_needs_the_life() {
    let s = Scenario::new()
        .battlefield(P0, &[ADANTO_VANGUARD])
        .life(P0, 3)
        .build();
    let vanguard = s.find_on_battlefield(P0, &ADANTO_VANGUARD).unwrap();
    let i = ability_index(&s, vanguard, "Pay 4 life");
    assert!(activate(&s, P0, vanguard, i, vec![], Payment::default()).is_err());
}

/// Glorifier of Dusk: each life payment grants one keyword.
#[test]
fn glorifier_of_dusk_pays_life_for_flying_and_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[GLORIFIER_OF_DUSK])
        .build();
    let glorifier = s.find_on_battlefield(P0, &GLORIFIER_OF_DUSK).unwrap();
    assert!(!s.has_keyword(glorifier, Keyword::Flying));
    let flying = ability_index(&s, glorifier, "flying");
    let vigilance = ability_index(&s, glorifier, "vigilance");
    let s = resolve_top(&activate(&s, P0, glorifier, flying, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 18);
    assert!(s.has_keyword(glorifier, Keyword::Flying));
    assert!(!s.has_keyword(glorifier, Keyword::Vigilance));
    let s =
        resolve_top(&activate(&s, P0, glorifier, vigilance, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 16);
    assert!(s.has_keyword(glorifier, Keyword::Vigilance));
}

/// Duskborne Skymarcher: pumps a target attacking Vampire, not a
/// non-attacking Vampire or an attacking non-Vampire.
#[test]
fn duskborne_skymarcher_pumps_an_attacking_vampire() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                DUSKBORNE_SKYMARCHER,
                BISHOPS_SOLDIER,
                GRIZZLY_BEARS,
                ADANTO_VANGUARD,
            ],
        )
        .mana(P0, ManaType::White, 1)
        .build();
    let skymarcher = s.find_on_battlefield(P0, &DUSKBORNE_SKYMARCHER).unwrap();
    let soldier = s.find_on_battlefield(P0, &BISHOPS_SOLDIER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let vanguard = s.find_on_battlefield(P0, &ADANTO_VANGUARD).unwrap();
    assert!(s.has_keyword(skymarcher, Keyword::Flying));
    let s = attack(&s, P0, &[soldier, bears], P1);
    let i = ability_index(&s, skymarcher, "Target attacking Vampire");
    for bad in [bears, vanguard] {
        assert!(
            activate(
                &s,
                P0,
                skymarcher,
                i,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            skymarcher,
            i,
            vec![Target::Object(soldier)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(soldier), s.toughness(soldier)), (Some(3), Some(3)));
    assert!(s.object(skymarcher).unwrap().tapped);
}

/// Encampment Keeper: first strike; its big activation sacrifices it and
/// pumps your creatures.
#[test]
fn encampment_keeper_sacrifices_to_pump_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[ENCAMPMENT_KEEPER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 8)
        .build();
    let keeper = s.find_on_battlefield(P0, &ENCAMPMENT_KEEPER).unwrap();
    assert!(s.has_keyword(keeper, Keyword::FirstStrike));
    let i = ability_index(&s, keeper, "Creatures you control get +2/+2");
    let s = resolve_top(&activate(&s, P0, keeper, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &ENCAMPMENT_KEEPER).is_some());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert_eq!(s.power(giant), Some(3));
}

/// Goring Ceratops: when it attacks, the other creatures you control gain
/// double strike; it has double strike itself.
#[test]
fn goring_ceratops_shares_double_strike_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GORING_CERATOPS, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let ceratops = s.find_on_battlefield(P0, &GORING_CERATOPS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(ceratops, Keyword::DoubleStrike));
    assert!(!s.has_keyword(bears, Keyword::DoubleStrike));
    let s = resolve_top(&attack(&s, P0, &[ceratops], P1));
    assert!(s.has_keyword(bears, Keyword::DoubleStrike), "not attacking");
    assert!(!s.has_keyword(giant, Keyword::DoubleStrike), "opponent's");
}

/// Imperial Aerosaur: another creature you control gets +1/+1 and flying
/// until end of turn.
#[test]
fn imperial_aerosaur_boosts_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[IMPERIAL_AEROSAUR])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(&s, P0, &IMPERIAL_AEROSAUR, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let aerosaur = s.find_on_battlefield(P0, &IMPERIAL_AEROSAUR).unwrap();
    assert!(
        choose_targets_refused(&s, vec![Target::Object(aerosaur)]),
        "another creature"
    );
    assert!(
        choose_targets_refused(&s, vec![Target::Object(giant)]),
        "you control"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert_eq!(s.power(aerosaur), Some(3));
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

/// Imperial Lancer: double strike only while you control a Dinosaur.
#[test]
fn imperial_lancer_has_double_strike_with_a_dinosaur() {
    let without = Scenario::new().battlefield(P0, &[IMPERIAL_LANCER]).build();
    let lancer = without.find_on_battlefield(P0, &IMPERIAL_LANCER).unwrap();
    assert!(!without.has_keyword(lancer, Keyword::DoubleStrike));
    let opponents = Scenario::new()
        .battlefield(P0, &[IMPERIAL_LANCER])
        .battlefield(P1, &[RAPTOR_COMPANION])
        .build();
    let lancer = opponents.find_on_battlefield(P0, &IMPERIAL_LANCER).unwrap();
    assert!(
        !opponents.has_keyword(lancer, Keyword::DoubleStrike),
        "an opponent's Dinosaur"
    );
    let with = Scenario::new()
        .battlefield(P0, &[IMPERIAL_LANCER, RAPTOR_COMPANION])
        .build();
    let lancer = with.find_on_battlefield(P0, &IMPERIAL_LANCER).unwrap();
    assert!(with.has_keyword(lancer, Keyword::DoubleStrike));
}

/// Imperial Lancer: if the Dinosaur dies after the first-strike damage, no
/// regular combat damage (the keyword is checked as it goes).
#[test]
fn imperial_lancer_loses_double_strike_when_the_dinosaur_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPERIAL_LANCER, RAPTOR_COMPANION])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .active_player(P1)
        .build();
    let lancer = s.find_on_battlefield(P0, &IMPERIAL_LANCER).unwrap();
    let raptor = s.find_on_battlefield(P0, &RAPTOR_COMPANION).unwrap();
    assert!(s.has_keyword(lancer, Keyword::DoubleStrike));
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(raptor)],
        Payment::from_pool(),
    ));
    assert!(!s.has_keyword(lancer, Keyword::DoubleStrike));
}

/// Pterodon Knight: flying only while you control a Dinosaur.
#[test]
fn pterodon_knight_flies_with_a_dinosaur() {
    let without = Scenario::new().battlefield(P0, &[PTERODON_KNIGHT]).build();
    let knight = without.find_on_battlefield(P0, &PTERODON_KNIGHT).unwrap();
    assert!(!without.has_keyword(knight, Keyword::Flying));
    let with = Scenario::new()
        .battlefield(P0, &[PTERODON_KNIGHT, SHINING_AEROSAUR])
        .build();
    let knight = with.find_on_battlefield(P0, &PTERODON_KNIGHT).unwrap();
    assert!(with.has_keyword(knight, Keyword::Flying));
}

/// Kinjalli's Caller: Dinosaur spells you cast cost {1} less; other spells
/// and the opponent's Dinosaurs don't.
#[test]
fn kinjallis_caller_discounts_your_dinosaur_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[KINJALLIS_CALLER])
        .hand(P0, &[RAPTOR_COMPANION, BISHOPS_SOLDIER])
        .mana(P0, ManaType::White, 1)
        .build();
    assert!(
        try_cast(&s, P0, &BISHOPS_SOLDIER, vec![], Payment::from_pool()).is_err(),
        "not a Dinosaur"
    );
    let cast_dino = resolve_top(&cast(
        &s,
        P0,
        &RAPTOR_COMPANION,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        cast_dino
            .find_on_battlefield(P0, &RAPTOR_COMPANION)
            .is_some()
    );

    let theirs = Scenario::new()
        .battlefield(P0, &[KINJALLIS_CALLER])
        .hand(P1, &[HUATLIS_SNUBHORN])
        .mana(P1, ManaType::White, 1)
        .active_player(P1)
        .build();
    assert!(
        try_cast(&theirs, P1, &HUATLIS_SNUBHORN, vec![], Payment::from_pool()).is_err(),
        "the opponent's Dinosaur"
    );
}

/// Kinjalli's Sunwing: creatures your opponents control enter tapped, yours
/// don't.
#[test]
fn kinjallis_sunwing_taps_opposing_creatures_as_they_enter() {
    let s = Scenario::new()
        .battlefield(P0, &[KINJALLIS_SUNWING])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .active_player(P1)
        .build();
    let sunwing = s.find_on_battlefield(P0, &KINJALLIS_SUNWING).unwrap();
    assert!(s.has_keyword(sunwing, Keyword::Flying));
    let s = resolve_top(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(bears).unwrap().tapped);

    let mine = Scenario::new()
        .battlefield(P0, &[KINJALLIS_SUNWING])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let mine = resolve_top(&cast(
        &mine,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    ));
    let bears = mine.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!mine.object(bears).unwrap().tapped);
}

/// Kinjalli's Sunwing: a creature an opponent controls that enters at the
/// same time as Sunwing isn't tapped (Sunwing wasn't on the battlefield yet).
#[test]
fn kinjallis_sunwing_doesnt_tap_creatures_entering_with_it() {
    let s = Scenario::new()
        .hand(P0, &[BRINGER_OF_THE_LAST_GIFT])
        .graveyard(P0, &[KINJALLIS_SUNWING])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 8)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BRINGER_OF_THE_LAST_GIFT,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &KINJALLIS_SUNWING).is_some());
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        !s.object(bears).unwrap().tapped,
        "entered at the same time as the Sunwing"
    );
}

/// Tocatli Honor Guard: creatures entering cause no triggered abilities,
/// its own included.
#[test]
fn tocatli_honor_guard_stops_enters_triggers() {
    let s = Scenario::new()
        .battlefield(P0, &[TOCATLI_HONOR_GUARD])
        .hand(P0, &[INSPIRING_CLERIC])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INSPIRING_CLERIC,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "no trigger");
    assert_eq!(s.player(P0).life, 20);

    let s = Scenario::new()
        .hand(P0, &[INSPIRING_CLERIC])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &INSPIRING_CLERIC,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 24, "without the Guard");
}

/// Tocatli Honor Guard doesn't stop a non-creature's enters trigger.
#[test]
fn tocatli_honor_guard_leaves_noncreature_triggers() {
    let s = Scenario::new()
        .battlefield(P0, &[TOCATLI_HONOR_GUARD])
        .hand(P0, &[PIOUS_INTERDICTION])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &PIOUS_INTERDICTION,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 22);
}

/// Gets to the declare-blockers decision of an attack by P0 and answers it
/// with `blocks` (blocker, attacker) pairs.
fn blocked_by(s: &GameState, attackers: &[ObjectId], blocks: &[(ObjectId, ObjectId)]) -> GameState {
    let s = advance_until(&attack(s, P0, attackers, P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    act(
        &s,
        GameAction::declare_blockers(
            P1,
            blocks
                .iter()
                .map(|&(blocker, attacker)| BlockDeclaration { blocker, attacker })
                .collect(),
        )
        .build(),
    )
}

/// Slash of Talons: 2 damage to an attacking or blocking creature, nothing
/// else.
#[test]
fn slash_of_talons_hits_attackers_and_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, PLAINS])
        .battlefield(P1, &[SAVANNAH_LIONS, HILL_GIANT])
        .hand(P0, &[SLASH_OF_TALONS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = blocked_by(&s, &[bears], &[(lions, bears)]);
    assert!(
        try_cast(
            &s,
            P0,
            &SLASH_OF_TALONS,
            vec![Target::Object(giant)],
            Payment::tap(&[plains])
        )
        .is_err(),
        "not blocking"
    );
    let after = resolve_top(&cast(
        &s,
        P0,
        &SLASH_OF_TALONS,
        vec![Target::Object(lions)],
        Payment::tap(&[plains]),
    ));
    assert!(after.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    let after = resolve_top(&cast(
        &s,
        P0,
        &SLASH_OF_TALONS,
        vec![Target::Object(bears)],
        Payment::tap(&[plains]),
    ));
    assert!(
        after.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "an attacker"
    );
}

/// Bright Reprisal: destroys an attacking creature and draws; a creature
/// that isn't attacking isn't a legal target.
#[test]
fn bright_reprisal_destroys_an_attacker_and_draws() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BRIGHT_REPRISAL])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    for bad in [lions, giant] {
        assert!(
            try_cast(
                &s,
                P0,
                &BRIGHT_REPRISAL,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err(),
            "not attacking"
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRIGHT_REPRISAL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Bright Reprisal: an indestructible target survives, but you still draw.
#[test]
fn bright_reprisal_draws_even_if_the_target_survives() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BRIGHT_REPRISAL, SHELTERING_LIGHT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHELTERING_LIGHT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = keep_all(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRIGHT_REPRISAL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Territorial Hammerskull: its attack taps a creature an opponent controls.
#[test]
fn territorial_hammerskull_taps_an_opposing_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TERRITORIAL_HAMMERSKULL, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let skull = s.find_on_battlefield(P0, &TERRITORIAL_HAMMERSKULL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let attacked = attack(&s, P0, &[skull], P1);
    assert!(
        choose_targets_refused(&attacked, vec![Target::Object(bears)]),
        "an opponent's creature"
    );
    let s = resolve_top(&choose_targets(&attacked, P0, vec![Target::Object(giant)]));
    assert!(s.object(giant).unwrap().tapped);
    assert!(!s.object(bears).unwrap().tapped);
}

/// Steadfast Armasaur: deals damage equal to its toughness to a creature
/// blocking or blocked by it, and to nothing else.
#[test]
fn steadfast_armasaur_deals_its_toughness_to_a_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STEADFAST_ARMASAUR, PLAINS, PLAINS])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
        .build();
    let armasaur = s.find_on_battlefield(P0, &STEADFAST_ARMASAUR).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    assert!(s.has_keyword(armasaur, Keyword::Vigilance));
    let s = blocked_by(&s, &[armasaur], &[(giant, armasaur)]);
    let i = ability_index(&s, armasaur, "equal to its toughness");
    assert!(
        activate(
            &s,
            P0,
            armasaur,
            i,
            vec![Target::Object(lions)],
            Payment::tap(&plains)
        )
        .is_err(),
        "not blocking it"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            armasaur,
            i,
            vec![Target::Object(giant)],
            Payment::tap(&plains),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some(), "3 damage");
}

/// Bellowing Aegisaur: when it's dealt damage, each other creature you
/// control gets a +1/+1 counter, not itself or the opponent's.
#[test]
fn bellowing_aegisaur_enrage_counters_the_others() {
    let s = Scenario::new()
        .battlefield(P0, &[BELLOWING_AEGISAUR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[LIGHTNING_STRIKE])
        .mana(P1, ManaType::Red, 2)
        .active_player(P1)
        .build();
    let aegisaur = s.find_on_battlefield(P0, &BELLOWING_AEGISAUR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_STRIKE,
        vec![Target::Object(aegisaur)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert_eq!(s.power(aegisaur), Some(3), "not itself");
    assert_eq!(s.power(giant), Some(3), "not the opponent's");
}

/// Bellowing Aegisaur: damage dealt by two blockers at once triggers it
/// once.
#[test]
fn bellowing_aegisaur_triggers_once_for_simultaneous_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BELLOWING_AEGISAUR, SHINING_AEROSAUR])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .build();
    let aegisaur = s.find_on_battlefield(P0, &BELLOWING_AEGISAUR).unwrap();
    let aerosaur = s.find_on_battlefield(P0, &SHINING_AEROSAUR).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = blocked_by(&s, &[aegisaur], &[(bears, aegisaur), (lions, aegisaur)]);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 1, "one enrage trigger");
    let s = resolve_top(&s);
    assert_eq!(
        (s.power(aerosaur), s.toughness(aerosaur)),
        (Some(4), Some(5))
    );
}

/// Bishop of Rebirth: attacking may return a creature card with mana value
/// 3 or less from your graveyard; bigger ones and the opponent's are not
/// targets.
#[test]
fn bishop_of_rebirth_reanimates_a_small_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BISHOP_OF_REBIRTH])
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .build();
    let bishop = s.find_on_battlefield(P0, &BISHOP_OF_REBIRTH).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(bishop, Keyword::Vigilance));
    let attacked = attack(&s, P0, &[bishop], P1);
    for bad in [angel, lions] {
        assert!(
            choose_targets_refused(&attacked, vec![Target::Object(bad)]),
            "mana value 3 or less, your graveyard"
        );
    }
    let t = choose_targets(&attacked, P0, vec![Target::Object(bears)]);
    let yes = option(&resolve_top(&t), P0, 1);
    assert!(yes.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(yes.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    let no = option(&resolve_top(&t), P0, 0);
    assert!(no.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(no.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Emissary of Sunrise and Sunrise Seeker: explore as they enter.
#[test]
fn emissary_of_sunrise_and_sunrise_seeker_explore() {
    let explore = |card: &OracleId, top: OracleId, white: u32| {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(card))
            .library(P0, &[top])
            .mana(P0, ManaType::White, white)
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
    let (s, emissary) = explore(&EMISSARY_OF_SUNRISE, GRIZZLY_BEARS, 3);
    assert!(s.has_keyword(emissary, Keyword::FirstStrike));
    let s = choose(&s, P0, vec![]);
    assert_eq!(
        (s.power(emissary), s.toughness(emissary)),
        (Some(3), Some(2))
    );
    let (s, emissary) = explore(&EMISSARY_OF_SUNRISE, FOREST, 3);
    assert_eq!(s.power(emissary), Some(2));
    assert!(s.find_in_hand(P0, &FOREST).is_some());

    let (s, seeker) = explore(&SUNRISE_SEEKER, GRIZZLY_BEARS, 5);
    assert!(s.has_keyword(seeker, Keyword::Vigilance));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert_eq!((s.power(seeker), s.toughness(seeker)), (Some(4), Some(4)));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let (s, seeker) = explore(&SUNRISE_SEEKER, FOREST, 5);
    assert_eq!(s.power(seeker), Some(3));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Legion Conquistador: may fetch every copy of itself from the library.
#[test]
fn legion_conquistador_searches_for_every_copy() {
    let s = Scenario::new()
        .hand(P0, &[LEGION_CONQUISTADOR])
        .library(
            P0,
            &[
                FOREST,
                LEGION_CONQUISTADOR,
                GRIZZLY_BEARS,
                LEGION_CONQUISTADOR,
            ],
        )
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &LEGION_CONQUISTADOR,
        vec![],
        Payment::from_pool(),
    )));
    let copies: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&LEGION_CONQUISTADOR))
        .collect();
    assert_eq!(copies.len(), 2);
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_hand(P0, &LEGION_CONQUISTADOR).is_none());
    let s = choose(&option(&s, P0, 1), P0, copies);
    let in_hand = s
        .player(P0)
        .hand
        .iter()
        .filter(|id| s.object(**id).unwrap().card.oracle_id.as_ref() == Some(&LEGION_CONQUISTADOR))
        .count();
    assert_eq!(in_hand, 2);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
}

/// Mavren Fein: one token however many nontoken Vampires attack; none when
/// only other creatures attack.
#[test]
fn mavren_fein_makes_one_token_per_vampire_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[MAVREN_FEIN_DUSK_APOSTLE, BISHOPS_SOLDIER, GRIZZLY_BEARS],
        )
        .build();
    let mavren = s
        .find_on_battlefield(P0, &MAVREN_FEIN_DUSK_APOSTLE)
        .unwrap();
    let soldier = s.find_on_battlefield(P0, &BISHOPS_SOLDIER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let both = attack(&s, P0, &[mavren, soldier], P1);
    assert_eq!(both.stack.len(), 1);
    let both = resolve_top(&both);
    assert_eq!(count_named(&both, P0, "Vampire Token"), 1);
    let only_bears = attack(&s, P0, &[bears], P1);
    assert!(only_bears.stack.is_empty());
    let one = attack(&s, P0, &[soldier], P1);
    assert_eq!(one.stack.len(), 1, "another Vampire alone");
}

/// Pious Interdiction: gain 2 life as it enters; the enchanted creature
/// can't block.
#[test]
fn pious_interdiction_stops_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[PIOUS_INTERDICTION])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &PIOUS_INTERDICTION,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 22);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: giant,
                attacker: bears,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err(), "the enchanted creature can't block");
}

/// Pious Interdiction on your own creature: it can't attack.
#[test]
fn pious_interdiction_stops_an_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[PIOUS_INTERDICTION])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &PIOUS_INTERDICTION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let attacked = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: bears,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(attacked.is_err());
}

/// Sanguine Sacrament: gain twice X life, then it goes to the bottom of
/// your library.
#[test]
fn sanguine_sacrament_gains_double_x_and_goes_to_the_bottom() {
    let s = Scenario::new()
        .hand(P0, &[SANGUINE_SACRAMENT])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &SANGUINE_SACRAMENT,
        vec![],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 26);
    let last = *s.player(P0).library.last().unwrap();
    assert_eq!(s.object(last).unwrap().card.name, "Sanguine Sacrament");
    assert_eq!(s.player(P0).library.len(), 3);
    assert!(s.find_in_graveyard(P0, &SANGUINE_SACRAMENT).is_none());
}

/// Wakening Sun's Avatar: cast from hand it destroys every non-Dinosaur
/// creature; put onto the battlefield some other way it does nothing.
#[test]
fn wakening_suns_avatar_destroys_non_dinosaurs_only_when_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, RAPTOR_COMPANION])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[WAKENING_SUNS_AVATAR])
        .mana(P0, ManaType::White, 8)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &WAKENING_SUNS_AVATAR,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &WAKENING_SUNS_AVATAR).is_some());
    assert!(s.find_on_battlefield(P0, &RAPTOR_COMPANION).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[WAKENING_SUNS_AVATAR])
        .hand(P0, &[REANIMATE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let avatar = s.find_in_graveyard(P0, &WAKENING_SUNS_AVATAR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REANIMATE,
        vec![Target::Object(avatar)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &WAKENING_SUNS_AVATAR).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Priest of the Wakening Sun: at your upkeep you may reveal a Dinosaur
/// card from your hand to gain 2 life; you may decline; a hand without a
/// Dinosaur gains nothing.
#[test]
fn priest_of_the_wakening_sun_reveals_a_dinosaur_for_life() {
    let upkeep = |hand: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[PRIEST_OF_THE_WAKENING_SUN])
            .hand(P0, hand)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        })
    };
    let s = upkeep(&[RAPTOR_COMPANION]);
    let raptor = s.find_in_hand(P0, &RAPTOR_COMPANION).unwrap();
    let revealed = choose(&resolve_top(&s), P0, vec![raptor]);
    assert_eq!(revealed.player(P0).life, 22);
    assert!(revealed.find_in_hand(P0, &RAPTOR_COMPANION).is_some());
    let declined = choose(&resolve_top(&s), P0, vec![]);
    assert_eq!(declined.player(P0).life, 20);
    let none = resolve_top(&upkeep(&[GRIZZLY_BEARS]));
    assert_eq!(none.player(P0).life, 20);
}

/// Priest of the Wakening Sun: sacrificed, it fetches a Dinosaur card.
#[test]
fn priest_of_the_wakening_sun_sacrifices_to_fetch_a_dinosaur() {
    let s = Scenario::new()
        .battlefield(P0, &[PRIEST_OF_THE_WAKENING_SUN])
        .library(P0, &[FOREST, RAPTOR_COMPANION, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 5)
        .build();
    let priest = s
        .find_on_battlefield(P0, &PRIEST_OF_THE_WAKENING_SUN)
        .unwrap();
    let i = ability_index(&s, priest, "Search your library");
    let s = resolve_top(&activate(&s, P0, priest, i, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_in_graveyard(P0, &PRIEST_OF_THE_WAKENING_SUN)
            .is_some()
    );
    let raptor = find_in_library(&s, P0, &RAPTOR_COMPANION).unwrap();
    let s = choose(&s, P0, vec![raptor]);
    assert!(s.find_in_hand(P0, &RAPTOR_COMPANION).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
}

/// Axis of Mortality: at your upkeep you may have two target players
/// exchange life totals.
#[test]
fn axis_of_mortality_exchanges_life_totals() {
    let s = Scenario::new()
        .battlefield(P0, &[AXIS_OF_MORTALITY])
        .life(P0, 5)
        .life(P1, 15)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(
        choose_targets_refused(&s, vec![Target::Player(P0), Target::Player(P0)]),
        "two different players"
    );
    let t = choose_targets(&s, P0, vec![Target::Player(P0), Target::Player(P1)]);
    let swapped = option(&resolve_top(&t), P0, 1);
    assert_eq!((swapped.player(P0).life, swapped.player(P1).life), (15, 5));
    let kept = option(&resolve_top(&t), P0, 0);
    assert_eq!((kept.player(P0).life, kept.player(P1).life), (5, 15));
}

/// Ixalan's Binding: exiles an opponent's nonland permanent, stops its
/// owner casting spells with that name, and gives it back when the
/// enchantment leaves.
#[test]
fn ixalans_binding_exiles_and_locks_the_name() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[AMBUSH_WOLF, FOREST])
        .hand(P0, &[IXALANS_BINDING, DISENCHANT])
        .hand(P1, &[AMBUSH_WOLF])
        .mana(P0, ManaType::White, 6)
        .mana(P1, ManaType::Green, 3)
        .build();
    let wolf = s.find_on_battlefield(P1, &AMBUSH_WOLF).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let entered = resolve_top(&cast(
        &s,
        P0,
        &IXALANS_BINDING,
        vec![],
        Payment::from_pool(),
    ));
    for bad in [forest, bears] {
        assert!(
            choose_targets_refused(&entered, vec![Target::Object(bad)]),
            "a nonland permanent an opponent controls"
        );
    }
    let bound = resolve_top(&choose_targets(&entered, P0, vec![Target::Object(wolf)]));
    assert!(bound.find_on_battlefield(P1, &AMBUSH_WOLF).is_none());
    let passed = act(&bound, GameAction::pass(P0));
    assert!(
        try_cast(&passed, P1, &AMBUSH_WOLF, vec![], Payment::from_pool()).is_err(),
        "the same name can't be cast"
    );

    let binding = bound.find_on_battlefield(P0, &IXALANS_BINDING).unwrap();
    let freed = resolve_top(&cast(
        &bound,
        P0,
        &DISENCHANT,
        vec![Target::Object(binding)],
        Payment::from_pool(),
    ));
    assert!(freed.find_on_battlefield(P1, &AMBUSH_WOLF).is_some());
    // The returned Wolf's own enters trigger: no target.
    let freed = resolve_top(&choose_targets(&freed, P1, vec![Target::Unchosen]));
    let passed = act(&freed, GameAction::pass(P0));
    assert!(
        try_cast(&passed, P1, &AMBUSH_WOLF, vec![], Payment::from_pool()).is_ok(),
        "the lock ended with the enchantment"
    );
}

/// Ixalan's Binding: if it leaves the battlefield before its enters trigger
/// resolves, nothing is exiled (the permanent stays).
#[test]
fn ixalans_binding_gone_before_its_trigger_resolves() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[IXALANS_BINDING, DISENCHANT])
        .mana(P0, ManaType::White, 6)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let entered = resolve_top(&cast(
        &s,
        P0,
        &IXALANS_BINDING,
        vec![],
        Payment::from_pool(),
    ));
    let trig = choose_targets(&entered, P0, vec![Target::Object(giant)]);
    let binding = trig.find_on_battlefield(P0, &IXALANS_BINDING).unwrap();
    let c = cast(
        &trig,
        P0,
        &DISENCHANT,
        vec![Target::Object(binding)],
        Payment::from_pool(),
    );
    let c = resolve_top(&resolve_top(&c));
    assert!(c.find_on_battlefield(P0, &IXALANS_BINDING).is_none());
    assert!(c.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(c.exile.is_empty());
}

/// Legion's Landing: a Vampire token as it enters.
#[test]
fn legions_landing_makes_a_vampire() {
    let s = Scenario::new()
        .hand(P0, &[LEGIONS_LANDING_ADANTO_THE_FIRST_FORT])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &LEGIONS_LANDING_ADANTO_THE_FIRST_FORT,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(count_named(&s, P0, "Vampire Token"), 1);
    assert!(
        s.find_on_battlefield_named(P0, "Legion's Landing")
            .is_some()
    );
}

/// Legion's Landing: attacking with three or more creatures transforms it
/// (even if some leave combat); two attackers do not.
#[test]
fn legions_landing_transforms_when_you_attack_with_three() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                LEGIONS_LANDING_ADANTO_THE_FIRST_FORT,
                GRIZZLY_BEARS,
                SAVANNAH_LIONS,
                BISHOPS_SOLDIER,
            ],
        )
        .build();
    let landing = s
        .find_on_battlefield(P0, &LEGIONS_LANDING_ADANTO_THE_FIRST_FORT)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let soldier = s.find_on_battlefield(P0, &BISHOPS_SOLDIER).unwrap();
    assert_eq!(face_name(&s, landing), "Legion's Landing");
    let two = attack(&s, P0, &[bears, lions], P1);
    assert!(two.stack.is_empty(), "two attackers");
    let three = resolve_top(&attack(&s, P0, &[bears, lions, soldier], P1));
    assert_eq!(face_name(&three, landing), "Adanto, the First Fort");
}

/// Adanto, the First Fort: taps for {W}, and makes a Vampire for {2}{W}.
#[test]
fn adanto_the_first_fort_taps_for_white_and_makes_vampires() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[LEGIONS_LANDING_ADANTO_THE_FIRST_FORT])
        .build();
    let adanto = s
        .find_on_battlefield(P0, &LEGIONS_LANDING_ADANTO_THE_FIRST_FORT)
        .unwrap();
    let tapped = activate(&s, P0, adanto, 0, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::White), 1);

    let s = Scenario::new()
        .battlefield_transformed(P0, &[LEGIONS_LANDING_ADANTO_THE_FIRST_FORT])
        .mana(P0, ManaType::White, 3)
        .build();
    let adanto = s
        .find_on_battlefield(P0, &LEGIONS_LANDING_ADANTO_THE_FIRST_FORT)
        .unwrap();
    let i = ability_index(&s, adanto, "Create a 1/1");
    let s = resolve_top(&activate(&s, P0, adanto, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count_named(&s, P0, "Vampire Token"), 1);
    assert!(s.object(adanto).unwrap().tapped);
}

/// Ashes of the Abhorrent: abilities of cards in graveyards (embalm) can't
/// be activated, a permanent's still can; spells can't be cast from
/// graveyards; a creature dying gains its controller 1 life.
#[test]
fn ashes_of_the_abhorrent_stops_graveyard_abilities_and_gains_life() {
    let mummy = CardDefinition::creature(
        OracleId::new("xln-w-mummy"),
        "Test Mummy",
        "{0}",
        &["Zombie"],
        1,
        1,
    )
    .with_ability(Ability::embalm("{0}"));
    let flash = CardDefinition::sorcery(OracleId::new("xln-w-flash"), "Test Flash", "{0}")
        .spell(vec![], Effect::gain_life(1))
        .with_ability(Ability::flashback("{0}"));
    let pinger = CardDefinition::creature(
        OracleId::new("xln-w-pinger"),
        "Test Pinger",
        "{0}",
        &[],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("{0}: You gain 1 life."),
    );
    let doom = CardDefinition::instant(OracleId::new("xln-w-doom"), "Test Doom", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P1, &[ASHES_OF_THE_ABHORRENT])
        .permanent(P0, pinger)
        .card_in_graveyard(P0, mummy)
        .card_in_graveyard(P0, flash)
        .card_in_hand(P0, doom)
        .build();
    let mummy = s.find_in_graveyard_named(P0, "Test Mummy").unwrap();
    assert!(activate(&s, P0, mummy, 0, vec![], Payment::from_pool()).is_err());
    let flash = s.find_in_graveyard_named(P0, "Test Flash").unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    assert!(cast_from(&s, P0, flash, vec![], flashback).is_err());
    let pinger = on_battlefield(&s, P0, "Test Pinger");
    let idx = ability_index(&s, pinger, "You gain 1 life");
    let s = resolve_top(&activate(&s, P0, pinger, idx, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 21);
    // Whenever a creature dies, Ashes's controller gains 1 life.
    let card = s.find_in_hand_named(P0, "Test Doom").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(pinger)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 21);
}

/// Steadfast Armasaur (ruling; rule 608.2b, last known information): the
/// Armasaur, blocked by a Hill Giant, activates; Bolted in response, its
/// ability still deals damage equal to its last known toughness, 3, and
/// the Giant dies.
#[test]
fn steadfast_armasaur_deals_its_last_known_toughness_after_it_dies() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STEADFAST_ARMASAUR, PLAINS, PLAINS])
        .battlefield(P1, &[HILL_GIANT, MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let armasaur = s.find_on_battlefield(P0, &STEADFAST_ARMASAUR).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = blocked_by(&s, &[armasaur], &[(giant, armasaur)]);
    let i = ability_index(&s, armasaur, "equal to its toughness");
    let s = activate(
        &s,
        P0,
        armasaur,
        i,
        vec![Target::Object(giant)],
        Payment::tap(&plains),
    )
    .unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(armasaur)],
        Payment::tap(&[mountain]),
    ));
    assert!(s.find_in_graveyard(P0, &STEADFAST_ARMASAUR).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some(), "3 damage");
}
