//! Static abilities and the layer system (rules 604, 613): anthems,
//! "as long as" conditions, characteristic-defining P/T, type, color,
//! ability and P/T changes, Auras and Equipment (303.4, 301.5), Vehicles,
//! and control-changing effects.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

#[test]
fn static_anthems_and_mana_per_elf() {
    let s = Scenario::new()
        .battlefield(P0, &[ELVISH_ARCHDRUID, LLANOWAR_ELVES, BEAR_CUB])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .build();
    let archdruid = s.find_on_battlefield(P0, &ELVISH_ARCHDRUID).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let their_elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    assert_eq!(s.power(elves), Some(2), "other Elves you control get +1/+1");
    assert_eq!(s.power(archdruid), Some(2), "not itself");
    assert_eq!(s.power(bear), Some(2), "not a non-Elf");
    assert_eq!(s.power(their_elves), Some(1), "not the opponent's");

    let next = apply(
        &s,
        GameAction::activate(P0, archdruid, 1).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(
        next.player(P0).mana_pool.get(ManaType::Green),
        2,
        "{{G}} for each Elf you control"
    );

    let s = Scenario::new()
        .battlefield(P0, &[ANTHEM_OF_CHAMPIONS, SAVANNAH_LIONS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    assert_eq!(
        s.toughness(s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap()),
        Some(2)
    );
    assert_eq!(
        s.toughness(s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap()),
        Some(1)
    );
}

#[test]
fn as_long_as_static_abilities() {
    let s = Scenario::new()
        .life(P0, 25)
        .battlefield(P0, &[TWINBLADE_PALADIN])
        .build();
    let paladin = s.find_on_battlefield(P0, &TWINBLADE_PALADIN).unwrap();
    assert!(s.has_keyword(paladin, Keyword::DoubleStrike));
    let s = Scenario::new()
        .life(P0, 24)
        .battlefield(P0, &[TWINBLADE_PALADIN])
        .build();
    let paladin = s.find_on_battlefield(P0, &TWINBLADE_PALADIN).unwrap();
    assert!(!s.has_keyword(paladin, Keyword::DoubleStrike));

    // Threshold.
    let s = Scenario::new()
        .battlefield(P0, &[BILLOWING_SHRIEKMASS, CEPHALID_INKMAGE])
        .graveyard(P0, &[FOREST; 7])
        .build();
    let mass = s.find_on_battlefield(P0, &BILLOWING_SHRIEKMASS).unwrap();
    let inkmage = s.find_on_battlefield(P0, &CEPHALID_INKMAGE).unwrap();
    assert_eq!((s.power(mass), s.toughness(mass)), (Some(4), Some(4)));
    assert!(s.cant_be_blocked(inkmage));
    let s = Scenario::new()
        .battlefield(P0, &[BILLOWING_SHRIEKMASS, CEPHALID_INKMAGE])
        .graveyard(P0, &[FOREST; 6])
        .build();
    let mass = s.find_on_battlefield(P0, &BILLOWING_SHRIEKMASS).unwrap();
    let inkmage = s.find_on_battlefield(P0, &CEPHALID_INKMAGE).unwrap();
    assert_eq!(s.power(mass), Some(2));
    assert!(!s.cant_be_blocked(inkmage));
}

#[test]
fn changeling_hexproof_from_and_once_per_turn() {
    // Changeling counts as an Elf for Elvish Archdruid.
    let s = Scenario::new()
        .battlefield(P0, &[ELVISH_ARCHDRUID, THREE_TREE_MASCOT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let mascot = s.find_on_battlefield(P0, &THREE_TREE_MASCOT).unwrap();
    assert_eq!(s.power(mascot), Some(3), "other Elves get +1/+1");
    // {1}: any color, once each turn.
    let s = activate_for_mana(&s, P0, mascot, 1, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    let err =
        activate_for_mana(&s, P0, mascot, 1, Payment::from_pool(), ManaType::Blue).unwrap_err();
    assert!(matches!(err, InvalidAction::InvalidChoice { .. }), "{err}");

    // Hexproof from black: Hero's Downfall can't target Knight of Grace, Burst Lightning can.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KNIGHT_OF_GRACE])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP, MOUNTAIN, VAMPIRE_INTERLOPER])
        .hand(P1, &[HEROS_DOWNFALL, BURST_LIGHTNING])
        .build();
    let knight = s.find_on_battlefield(P0, &KNIGHT_OF_GRACE).unwrap();
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let downfall = s.find_in_hand(P1, &HEROS_DOWNFALL).unwrap();
    assert!(matches!(
        cast_from(
            &s,
            P1,
            downfall,
            vec![Target::Object(knight)],
            Payment::tap(&swamps)
        )
        .unwrap_err(),
        InvalidAction::IllegalTarget { .. }
    ));
    assert!(
        cast_from(
            &s,
            P1,
            s.find_in_hand(P1, &BURST_LIGHTNING).unwrap(),
            vec![Target::Object(knight)],
            Payment::tap(&[mountain])
        )
        .is_ok()
    );
    assert_eq!(
        s.power(knight),
        Some(3),
        "+1/+0 while any player controls a black permanent (the Interloper)"
    );
}

#[test]
fn characteristic_defining_power_and_toughness() {
    // Rule 604.3: Crusader of Odric is */* equal to your creatures.
    let s = Scenario::new()
        .battlefield(P0, &[CRUSADER_OF_ODRIC, BEAR_CUB, BEAR_CUB])
        .build();
    let crusader = s.find_on_battlefield(P0, &CRUSADER_OF_ODRIC).unwrap();
    assert_eq!(s.power(crusader), Some(3));
    assert_eq!(s.toughness(crusader), Some(3));
    // Rules 113.6a / 208.2a: it functions in every zone, the hand included.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .hand(P0, &[CRUSADER_OF_ODRIC])
        .build();
    let card = s.find_in_hand(P0, &CRUSADER_OF_ODRIC).unwrap();
    assert_eq!(s.characteristics(card).unwrap().power, Some(2));
}

#[test]
fn witness_protection_rewrites_the_creature() {
    // Layers 4, 5, 6 and 7b (rule 613.1) from an Aura's static ability.
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND])
        .battlefield(P1, &[RUNE_SCARRED_DEMON])
        .hand(P0, &[WITNESS_PROTECTION])
        .build();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let demon = s.find_on_battlefield(P1, &RUNE_SCARRED_DEMON).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WITNESS_PROTECTION,
        vec![Target::Object(demon)],
        Payment::tap(&[island]),
    ));
    let chars = s.characteristics(demon).unwrap();
    assert_eq!(chars.name, "Legitimate Businessperson");
    assert_eq!(chars.subtypes, vec!["Citizen".to_string()]);
    assert_eq!(chars.colors, vec![Color::Green, Color::White]);
    assert!(chars.abilities.is_empty(), "loses all abilities");
    assert!(!s.has_keyword(demon, Keyword::Flying));
    assert_eq!((s.power(demon), s.toughness(demon)), (Some(1), Some(1)));
    assert_eq!(
        s.object(demon).unwrap().card.name,
        "Rune-Scarred Demon",
        "printed values are untouched"
    );
}

#[test]
fn imprisoned_in_the_moon_makes_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 3])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[IMPRISONED_IN_THE_MOON])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &IMPRISONED_IN_THE_MOON,
        vec![Target::Object(bear)],
        Payment::tap(&islands),
    ));
    let chars = s.characteristics(bear).unwrap();
    assert_eq!(chars.types, vec![CardType::Land]);
    assert!(chars.colors.is_empty());
    assert_eq!(chars.abilities.len(), 1, "only the mana ability");
    assert_eq!(s.power(bear), None, "not a creature any more");
    // It survives state-based actions (no toughness to check) and taps for mana.
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    let s = activate(&s, P1, bear, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P1).mana_pool.total(), 1);
}

#[test]
fn permanent_changes_on_returned_creatures() {
    // Valkyrie's Call: back with a counter, flying, and the Angel type, so
    // it won't come back a second time. Infernal Vessel: back as a Demon.
    let s = Scenario::new()
        .battlefield(P0, &[VALKYRIES_CALL, BEAR_CUB, INFERNAL_VESSEL])
        .battlefield(P0, &[PLAINS; 10])
        .hand(P0, &[FUMIGATE, FUMIGATE])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(&s, P0, &FUMIGATE, vec![], Payment::tap(&plains[..5])));
    // Valkyrie's Call triggers for both creatures; Infernal Vessel's own
    // trigger too (it wasn't a Demon). Resolve everything.
    let s = advance_until(&s, |s| s.stack.is_empty());
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).expect("bear returned");
    let vessel = s
        .find_on_battlefield(P0, &INFERNAL_VESSEL)
        .expect("vessel returned");
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert!(
        s.characteristics(bear)
            .unwrap()
            .subtypes
            .contains(&"Angel".to_string())
    );
    assert!(
        s.characteristics(vessel)
            .unwrap()
            .subtypes
            .contains(&"Demon".to_string())
    );
    assert!(
        s.object(vessel)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne)
            >= 2
    );
    // Second wrath: the bear is an Angel now and the vessel a Demon; neither returns.
    let s = resolve_top(&cast(&s, P0, &FUMIGATE, vec![], Payment::tap(&plains[5..])));
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    // The vessel was a Demon (its own trigger stays quiet) but not an Angel,
    // so Valkyrie's Call brings it back once more, as an Angel this time.
    let vessel = s
        .find_on_battlefield(P0, &INFERNAL_VESSEL)
        .expect("returned by Valkyrie's Call");
    let subtypes = s.characteristics(vessel).unwrap().subtypes;
    assert!(subtypes.contains(&"Angel".to_string()));
    assert!(!subtypes.contains(&"Demon".to_string()));
}

#[test]
fn lands_that_become_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SOULSTONE_SANCTUARY, CRAWLING_BARRENS])
        .battlefield(P0, &[FOREST; 8])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let sanctuary = s.find_on_battlefield(P0, &SOULSTONE_SANCTUARY).unwrap();
    let barrens = s.find_on_battlefield(P0, &CRAWLING_BARRENS).unwrap();
    let s =
        resolve_top(&activate(&s, P0, sanctuary, 1, vec![], Payment::tap(&forests[..4])).unwrap());
    assert_eq!(
        (s.power(sanctuary), s.toughness(sanctuary)),
        (Some(3), Some(3))
    );
    assert!(s.has_keyword(sanctuary, Keyword::Vigilance));
    let chars = s.characteristics(sanctuary).unwrap();
    assert!(chars.is_creature() && chars.is_land());
    // Rule 205.3m: all creature types (not the changeling keyword, 604.3a:
    // an effect doesn't give it a characteristic-defining ability).
    assert!(chars.all_creature_types && chars.has_subtype("Elf"));
    assert!(!chars.has_printed_keyword(Keyword::Changeling));
    let s =
        resolve_top(&activate(&s, P0, barrens, 1, vec![], Payment::tap(&forests[4..])).unwrap());
    let s = apply(
        &s,
        GameAction::ChooseOption {
            player: P0,
            option: 1,
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.power(barrens), Some(2), "0/0 with two counters");
    // Until end of turn: after cleanup it's a land again, counters kept.
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert!(!s.characteristics(barrens).unwrap().is_creature());
    assert!(
        s.characteristics(sanctuary).unwrap().is_creature(),
        "no duration: stays a creature"
    );
    assert_eq!(
        s.object(barrens)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

#[test]
fn crew_taps_creatures_with_enough_power() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[CULTIVATORS_CARAVAN, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let caravan = s.find_on_battlefield(P0, &CULTIVATORS_CARAVAN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::Tap(vec![bear])];
    assert!(
        activate(&s, P0, caravan, 1, vec![], payment).is_err(),
        "power 2 < crew 3"
    );
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::Tap(vec![bear, lions])];
    let s = resolve_top(&activate(&s, P0, caravan, 1, vec![], payment).unwrap());
    assert!(s.characteristics(caravan).unwrap().is_creature());
    assert_eq!(s.power(caravan), Some(5));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: caravan,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 15);
}

/// Crews `van` (crew ability index from its text) with `crew`, then attacks
/// with it, and returns the state waiting on its attack trigger's target.
fn crew_and_attack(s: &GameState, van: ObjectId, crew: Vec<ObjectId>) -> GameState {
    let index = ability_index(s, van, "Crew");
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::Tap(crew)];
    let s = resolve_top(&activate(s, P0, van, index, vec![], payment).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, &[van], P1)
}

/// Rule 702.122c: "target creature that crewed it this turn" is a creature
/// tapped to pay its crew cost, not another creature (Turtle Van).
#[test]
fn a_creature_that_crewed_a_vehicle() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[TURTLE_VAN, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let van = s.find_on_battlefield(P0, &TURTLE_VAN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = crew_and_attack(&s, van, vec![bear]);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let wrong = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(lions)],
    };
    assert!(
        apply(&s, wrong, &ApplyFlags::NONE).is_err(),
        "didn't crew it"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

#[test]
fn pacifism_stops_attacks_and_falls_off_when_the_creature_dies() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[PLAINS, PLAINS])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P1, &[PACIFISM])
        .build();
    let plains = s.find_all_on_battlefield(P1, &PLAINS);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &PACIFISM,
        vec![Target::Object(bear)],
        Payment::tap(&plains),
    ));
    let pacifism = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    assert_eq!(
        s.object(pacifism).unwrap().attached_to,
        Some(bear),
        "rule 608.3c"
    );
    assert!(s.cant_attack(bear) && s.cant_block(bear));

    // On P0's turn the bear can't attack.
    let s2 = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P1, &PACIFISM, P0, &BEAR_CUB)
        .build();
    let bear2 = s2.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let err = apply(
        &s2,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: bear2,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::IllegalAttacker { .. }));

    // The bear dies: Pacifism goes to the graveyard (704.5m).
    let s3 = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[SWAMP; 3])
        .hand(P1, &[HEROS_DOWNFALL])
        .battlefield(P0, &[BEAR_CUB])
        .attached(P1, &PACIFISM, P0, &BEAR_CUB)
        .build();
    let bear3 = s3.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let pac3 = s3.find_on_battlefield(P1, &PACIFISM).unwrap();
    assert_eq!(s3.object(pac3).unwrap().attached_to, Some(bear3));
    let swamps = s3.find_all_on_battlefield(P1, &SWAMP);
    let s3 = resolve_top(&cast(
        &s3,
        P1,
        &HEROS_DOWNFALL,
        vec![Target::Object(bear3)],
        Payment::tap(&swamps),
    ));
    assert!(s3.object(pac3).is_none());
    assert!(s3.find_in_graveyard(P1, &PACIFISM).is_some());
}

#[test]
fn auras_modify_the_enchanted_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[UNTAMED_HUNGER])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNTAMED_HUNGER,
        vec![Target::Object(bear)],
        Payment::tap(&swamps),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Menace));
    assert_eq!(s.power(lions), Some(2), "only the enchanted creature");

    // Blanchwood Armor: +1/+1 per Forest you control.
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, BEAR_CUB])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[BLANCHWOOD_ARMOR])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLANCHWOOD_ARMOR,
        vec![Target::Object(bear)],
        Payment::tap(&forests),
    ));
    assert_eq!(s.power(bear), Some(5), "three Forests, not the opponent's");
}

#[test]
fn angelic_destiny_and_returning_to_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 9])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ANGELIC_DESTINY, FUMIGATE])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGELIC_DESTINY,
        vec![Target::Object(bear)],
        Payment::tap(&plains[..4]),
    ));
    assert_eq!(s.power(bear), Some(6));
    assert!(s.has_keyword(bear, Keyword::Flying) && s.has_keyword(bear, Keyword::FirstStrike));
    assert!(
        s.characteristics(bear)
            .unwrap()
            .subtypes
            .contains(&"Angel".to_string())
    );
    let s = resolve_top(&cast(&s, P0, &FUMIGATE, vec![], Payment::tap(&plains[4..])));
    assert_eq!(
        s.stack.len(),
        1,
        "the Aura's dies trigger saw the enchanted creature die"
    );
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ANGELIC_DESTINY).is_some());
}

#[test]
fn equipment_attaches_at_sorcery_speed_and_survives_the_creature() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[MOUNTAIN, MOUNTAIN, FIRESHRIEKER, BEAR_CUB, SAVANNAH_LIONS],
        )
        .battlefield(P1, &[SWAMP; 3])
        .hand(P1, &[HEROS_DOWNFALL])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let shrieker = s.find_on_battlefield(P0, &FIRESHRIEKER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    // Equip is ability 0 (the equip keyword), {2}.
    let s = activate(
        &s,
        P0,
        shrieker,
        0,
        vec![Target::Object(bear)],
        Payment::tap(&mountains),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1, "equip uses the stack (702.6a)");
    let s = resolve_top(&s);
    assert_eq!(s.object(shrieker).unwrap().attached_to, Some(bear));
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
    assert!(!s.has_keyword(lions, Keyword::DoubleStrike));

    // Not at instant speed.
    let s_upkeep = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, FIRESHRIEKER, BEAR_CUB])
        .build();
    let m = s_upkeep.find_all_on_battlefield(P0, &MOUNTAIN);
    let sh = s_upkeep.find_on_battlefield(P0, &FIRESHRIEKER).unwrap();
    let b = s_upkeep.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(
        activate(
            &s_upkeep,
            P0,
            sh,
            0,
            vec![Target::Object(b)],
            Payment::tap(&m)
        )
        .unwrap_err(),
        InvalidAction::SorceryTiming
    );

    // The creature dies: the Equipment stays, unattached (704.5n).
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &HEROS_DOWNFALL,
        vec![Target::Object(bear)],
        Payment::tap(&swamps),
    ));
    assert!(s.object(bear).is_none());
    assert_eq!(s.object(shrieker).unwrap().attached_to, None);
    assert!(s.object(shrieker).unwrap().is_on_battlefield());
}

#[test]
fn gain_control_until_end_of_turn() {
    // Involuntary Employment (rules 613.1b, 302.6: haste from the spell).
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 4])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[INVOLUNTARY_EMPLOYMENT])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVOLUNTARY_EMPLOYMENT,
        vec![Target::Object(bear)],
        Payment::tap(&mountains),
    ));
    let obj = s.object(bear).unwrap();
    assert_eq!(obj.controller, P0);
    assert!(!obj.tapped, "untapped");
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert!(
        s.permanents()
            .any(|o| o.card.name == "Treasure Token" && o.controller == P0)
    );
    // It comes back at cleanup (rule 514.2).
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.object(bear).unwrap().controller, P1);
}

#[test]
fn confiscate_takes_control_while_attached() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 6])
        .battlefield(P0, &[PLAINS, PLAINS])
        .hand(P0, &[CONFISCATE])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[DISENCHANT])
        .battlefield(P1, &[PLAINS, PLAINS])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONFISCATE,
        vec![Target::Object(bear)],
        Payment::tap(&islands),
    ));
    assert_eq!(s.object(bear).unwrap().controller, P0);
    assert!(s.object(bear).unwrap().summoning_sick, "rule 302.6");
    // P1 destroys the Aura: control goes back.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let confiscate = s.find_on_battlefield(P0, &CONFISCATE).unwrap();
    let plains = s.find_all_on_battlefield(P1, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P1,
        &DISENCHANT,
        vec![Target::Object(confiscate)],
        Payment::tap(&plains),
    ));
    assert_eq!(s.object(bear).unwrap().controller, P1);
}

/// Rules 107.3p / 107.1a: Aspect of Wolf gives +X/+Y, X half the Forests
/// rounded down and Y half rounded up.
#[test]
fn aspect_of_wolf_rounds_x_down_and_y_up() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, FOREST, FOREST, FOREST])
        .attached(P0, &ASPECT_OF_WOLF, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(2 + 1));
    assert_eq!(s.toughness(bear), Some(2 + 2));
}
