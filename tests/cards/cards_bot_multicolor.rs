//! Behaviour tests for the multicolor Transformers (BOT) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// P0's permanent named `name` (tokens have no oracle id of a card).
fn named(s: &GameState, name: &str) -> Option<ObjectId> {
    s.find_on_battlefield_named(P0, name)
}

/// Arcee: pays one or more of its counters as damage and converts; as a
/// Vehicle, it gets one for each creature or Vehicle of yours a spell targets.
#[test]
fn arcee_trades_counters_for_damage() {
    let arcee = ARCEE_SHARPSHOOTER_ARCEE_ACROBATIC_COUPE;
    let s = Scenario::new()
        .battlefield(P0, &[arcee.clone(), FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &arcee, CounterKind::PlusOnePlusOne, 4)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[GIANT_GROWTH])
        .build();
    let (id, giant) = (bf(&s, P0, &arcee), bf(&s, P1, &HILL_GIANT));
    let i = ability_index(&s, id, "Remove one or more");
    let shoot = |x| {
        activate_x(
            &s,
            P0,
            id,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
            x,
        )
    };
    assert!(shoot(0).is_err());
    assert!(shoot(5).is_err());
    let s = resolve_top(&shoot(3).unwrap());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(plus(&s, id), 1);
    assert_eq!(face_name(&s, id), "Arcee, Acrobatic Coupe");
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(id)],
        Payment::tap(&[bf(&s, P0, &FOREST)]),
    );
    let s = resolve_top(&s);
    assert_eq!(plus(&s, id), 2);
    assert_eq!(face_name(&s, id), "Arcee, Sharpshooter");
}

/// Blaster, Combat DJ: other nontoken artifact creatures and Vehicles enter
/// with a +1/+1 counter and hand it on as they die; its own first counter
/// from you converts it.
#[test]
fn blaster_gives_modular() {
    let blaster = BLASTER_COMBAT_DJ_BLASTER_MORALE_BOOSTER;
    let s = Scenario::new()
        .battlefield(P0, &[blaster.clone(), MOUNTAIN])
        .hand(P0, &[MEMNITE, SMUGGLERS_COPTER, GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Green, 4)
        .build();
    let id = bf(&s, P0, &blaster);
    let s = play(&s, P0, &MEMNITE, vec![]);
    let memnite = bf(&s, P0, &MEMNITE);
    assert_eq!(pt(&s, memnite), (2, 2));
    let s = play(&s, P0, &SMUGGLERS_COPTER, vec![]);
    let bears = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert_eq!(plus(&bears, bf(&bears, P0, &GRIZZLY_BEARS)), 0);
    assert_eq!(plus(&s, bf(&s, P0, &SMUGGLERS_COPTER)), 1);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(memnite)],
        Payment::tap(&[bf(&s, P0, &MOUNTAIN)]),
    );
    let s = choose_targets(&resolve_top(&s), P0, vec![Target::Object(id)]);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(plus(&s, id), 1);
    let s = resolve_top(&s);
    assert_eq!(face_name(&s, id), "Blaster, Morale Booster");
    assert_eq!(plus(&s, id), 1, "modular counts only as it enters");
}

/// Blaster, Morale Booster: cast converted it enters with three counters;
/// moving the last one away converts it.
#[test]
fn blaster_hands_out_its_counters() {
    let blaster = BLASTER_COMBAT_DJ_BLASTER_MORALE_BOOSTER;
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[MEMNITE])
            .hand(P0, std::slice::from_ref(&blaster)),
        P0,
    )
    .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &blaster,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::MoreThanMeetsTheEye),
            ..Payment::from_pool()
        },
    ));
    let (id, memnite) = (bf(&s, P0, &blaster), bf(&s, P0, &MEMNITE));
    assert_eq!((plus(&s, id), s.is_creature(id)), (3, false));
    let i = ability_index(&s, id, "Move X");
    let moved = |x| {
        let targets = vec![Target::Object(memnite)];
        let s = activate_x(&s, P0, id, i, targets, Payment::from_pool(), x).unwrap();
        resolve_top(&s)
    };
    let some = moved(2);
    assert_eq!((plus(&some, id), plus(&some, memnite)), (1, 2));
    assert!(some.has_keyword(memnite, Keyword::Haste));
    assert_eq!(face_name(&some, id), "Blaster, Morale Booster");
    let all = moved(4);
    assert_eq!((plus(&all, id), plus(&all, memnite)), (0, 3));
    assert_eq!(face_name(&all, id), "Blaster, Combat DJ");
}

/// Cyclonus, the Saboteur: connives on a hit, and converts at power 5.
#[test]
fn cyclonus_connives_until_it_is_big() {
    let cyclonus = CYCLONUS_THE_SABOTEUR_CYCLONUS_CYBERTRONIAN_FIGHTER;
    for (counters, name) in [
        (1, "Cyclonus, the Saboteur"),
        (2, "Cyclonus, Cybertronian Fighter"),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&cyclonus))
            .counters(P0, &cyclonus, CounterKind::PlusOnePlusOne, counters)
            .hand(P0, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST, FOREST])
            .build();
        let id = bf(&s, P0, &cyclonus);
        let s = resolve_top(&hit_unblocked(&s, id));
        let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
        let s = choose(&s, P0, vec![bears]);
        assert_eq!(plus(&s, id), counters + 1);
        assert_eq!(face_name(&s, id), name);
    }
}

/// Cyclonus, Cybertronian Fighter: a hit converts it, and another untap,
/// upkeep and draw step follow the combat phase.
#[test]
fn cyclonus_begins_again() {
    let cyclonus = CYCLONUS_THE_SABOTEUR_CYCLONUS_CYBERTRONIAN_FIGHTER;
    let s = Scenario::new()
        .battlefield_transformed(P0, std::slice::from_ref(&cyclonus))
        .unknown_library(P0, 5)
        .turn(3)
        .build();
    let (id, turn) = (bf(&s, P0, &cyclonus), s.turn.number);
    let s = resolve_top(&hit_unblocked(&s, id));
    assert_eq!(face_name(&s, id), "Cyclonus, the Saboteur");
    assert!(s.object(id).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep);
    assert_eq!((s.turn.active_player, s.turn.number), (P0, turn));
    assert!(!s.object(id).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!((s.player(P0).hand.len(), s.turn.number), (1, turn));
}

/// Flamewar: exiles cards face down with intel counters, as many as the
/// damage; the front face discards your hand to fetch them.
#[test]
fn flamewar_gathers_intel() {
    let flamewar = FLAMEWAR_BRASH_VETERAN_FLAMEWAR_STREETWISE_OPERATIVE;
    let s = Scenario::new()
        .battlefield(P0, &[flamewar.clone(), SOL_RING, SWAMP])
        .library(P0, &[SHOCK, HILL_GIANT, FOREST, FOREST])
        .hand(P0, &[OPT])
        .build();
    let (id, ring) = (bf(&s, P0, &flamewar), bf(&s, P0, &SOL_RING));
    let i = ability_index(&s, id, "Sacrifice another artifact");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], sacrificing(ring)).unwrap());
    assert_eq!(pt(&s, id), (3, 2));
    let s = resolve_top(&hit_unblocked(&s, id));
    assert_eq!(face_name(&s, id), "Flamewar, Brash Veteran");
    assert_eq!(s.exile.len(), 3);
    for card in &s.exile {
        let o = s.object(*card).unwrap();
        assert!(o.face_down);
        assert_eq!(o.counter(&CounterKind::Named("intel".into())), 1);
    }
    let i = ability_index(&s, id, "Discard your hand");
    let swamp = bf(&s, P0, &SWAMP);
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::tap(&[swamp])).unwrap());
    assert!(s.exile.is_empty());
    assert!(s.find_in_graveyard(P0, &OPT).is_some());
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Goldbug, Humanity's Ally: attacking Humans of yours take no combat damage,
/// others do; the second spell each turn converts it.
#[test]
fn goldbug_shields_attacking_humans() {
    let goldbug = GOLDBUG_HUMANITYS_ALLY_GOLDBUG_SCRAPPY_SCOUT;
    let s = Scenario::new()
        .battlefield(P0, &[goldbug.clone(), ELITE_VANGUARD, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .hand(P0, &[MEMNITE, ORNITHOPTER])
        .step(Step::DeclareAttackers)
        .build();
    let (human, bears) = (bf(&s, P0, &ELITE_VANGUARD), bf(&s, P0, &GRIZZLY_BEARS));
    let fight = to_declare_blockers(&attack(&s, P0, &[human, bears], P1));
    let blocks = [(HILL_GIANT, human), (SERRA_ANGEL, bears)]
        .map(|(c, attacker)| BlockDeclaration {
            blocker: bf(&s, P1, &c),
            attacker,
        })
        .to_vec();
    let fight = act(&fight, GameAction::declare_blockers(P1, blocks).build());
    let fight = advance_until(&fight, |s| s.turn.step == Step::EndOfCombat);
    assert!(fight.object(human).is_some_and(|o| o.damage == 0));
    assert!(fight.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());

    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&goldbug))
        .hand(P0, &[MEMNITE, ORNITHOPTER])
        .build();
    let s = resolve_stack(&play(&s, P0, &MEMNITE, vec![]));
    assert_eq!(
        face_name(&s, bf(&s, P0, &goldbug)),
        "Goldbug, Humanity's Ally"
    );
    let s = resolve_stack(&play(&s, P0, &ORNITHOPTER, vec![]));
    assert_eq!(
        face_name(&s, bf(&s, P0, &goldbug)),
        "Goldbug, Scrappy Scout"
    );
}

/// Goldbug, Scrappy Scout: Human spells of yours can't be countered; it and
/// at least one Human attacking draw a card and convert it.
#[test]
fn goldbug_scouts_with_a_human() {
    let goldbug = GOLDBUG_HUMANITYS_ALLY_GOLDBUG_SCRAPPY_SCOUT;
    let s = Scenario::new()
        .battlefield_transformed(P0, std::slice::from_ref(&goldbug))
        .battlefield(P0, &[ELITE_VANGUARD, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .step(Step::DeclareAttackers)
        .build();
    let [id, human, bears] =
        [goldbug.clone(), ELITE_VANGUARD, GRIZZLY_BEARS].map(|c| bf(&s, P0, &c));
    assert!(attack(&s, P0, &[id, bears], P1).stack.is_empty());
    assert!(attack(&s, P0, &[human, bears], P1).stack.is_empty());
    let s = resolve_top(&attack(&s, P0, &[id, human], P1));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(face_name(&s, id), "Goldbug, Humanity's Ally");

    let s = Scenario::new()
        .battlefield_transformed(P0, std::slice::from_ref(&goldbug))
        .hand(P0, &[ELITE_VANGUARD])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::White, 1)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &ELITE_VANGUARD, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let spell = Target::Object(spell_at(&s, 0));
    let s = resolve_stack(&cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![spell],
        Payment::from_pool(),
    ));
    bf(&s, P0, &ELITE_VANGUARD);
}

/// Megatron, Tyrant: no spells from opponents in combat; converting it after
/// combat makes {C} for the life they lost.
#[test]
fn megatron_silences_combat_and_drains_power() {
    let megatron = MEGATRON_TYRANT_MEGATRON_DESTRUCTIVE_FORCE;
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&megatron))
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[SHOCK])
        .build();
    let id = bf(&s, P0, &megatron);
    let shock = |s: &GameState| {
        let s = act(s, GameAction::pass(P0));
        let land = bf(&s, P1, &MOUNTAIN);
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::tap(&[land]),
        )
        .is_ok()
    };
    assert!(shock(&s), "before combat they may");
    let s = hit_unblocked(&s, id);
    assert!(!shock(&s));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let asked = resolve_top(&s);
    assert_eq!(face_name(&option(&asked, P0, 0), id), "Megatron, Tyrant");
    let s = option(&asked, P0, 1);
    assert_eq!(face_name(&s, id), "Megatron, Destructive Force");
    assert_eq!(s.player(P0).mana_pool.total(), 7);
}

/// Megatron, Destructive Force: another artifact sacrificed as it attacks
/// deals its mana value; what's beyond lethal goes to the controller instead
/// and converts Megatron.
#[test]
fn megatron_overkills() {
    let megatron = MEGATRON_TYRANT_MEGATRON_DESTRUCTIVE_FORCE;
    let s = Scenario::new()
        .battlefield_transformed(P0, std::slice::from_ref(&megatron))
        .battlefield(P0, &[MYR_ENFORCER])
        .battlefield(P1, &[HILL_GIANT])
        .permanent(
            P1,
            CardDefinition::creature(
                OracleId::new("test-wall"),
                "Test Wall",
                "{1}",
                &["Wall"],
                0,
                7,
            ),
        )
        .step(Step::DeclareAttackers)
        .build();
    let (id, enforcer) = (bf(&s, P0, &megatron), bf(&s, P0, &MYR_ENFORCER));
    let asked = resolve_top(&attack(&s, P0, &[id], P1));
    let none = choose(&asked, P0, vec![]);
    assert!(none.stack.is_empty() && none.pending.is_none());
    let s = choose(&asked, P0, vec![enforcer]);
    let at = |victim| resolve_top(&choose_targets(&s, P0, vec![Target::Object(victim)]));
    let over = at(bf(&s, P1, &HILL_GIANT));
    assert!(over.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(over.player(P1).life, 16, "7 to a 3/3");
    assert_eq!(face_name(&over, id), "Megatron, Tyrant");
    let wall = s.find_on_battlefield_named(P1, "Test Wall").unwrap();
    let exact = at(wall);
    assert_eq!(exact.player(P1).life, 20);
    assert_eq!(face_name(&exact, id), "Megatron, Destructive Force");
}

/// Optimus Prime, Hero: bolsters in each end step, and comes back converted
/// as it dies.
#[test]
fn optimus_prime_rises_again() {
    let optimus = OPTIMUS_PRIME_HERO_OPTIMUS_PRIME_AUTOBOT_LEADER;
    let s = Scenario::new()
        .battlefield(P0, &[optimus.clone(), GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .step(Step::PostcombatMain)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(plus(&through_end_step(&s), bears), 1);
    let id = bf(&s, P0, &optimus);
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![Target::Object(id)]));
    let back = bf(&s, P0, &optimus);
    assert_eq!(face_name(&s, back), "Optimus Prime, Autobot Leader");
}

/// Optimus Prime, Autobot Leader: the creature it bolsters as you attack
/// tramples, and its hit on a player converts Optimus.
#[test]
fn optimus_prime_leads_the_attack() {
    let optimus = OPTIMUS_PRIME_HERO_OPTIMUS_PRIME_AUTOBOT_LEADER;
    let s = Scenario::new()
        .battlefield_transformed(P0, std::slice::from_ref(&optimus))
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let [id, bears, giant] = [optimus.clone(), GRIZZLY_BEARS, HILL_GIANT].map(|c| bf(&s, P0, &c));
    let after = |attackers: &[ObjectId]| {
        let s = resolve_top(&attack(&s, P0, attackers, P1));
        assert_eq!(plus(&s, bears), 2);
        assert!(s.has_keyword(bears, Keyword::Trample));
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        face_name(&s, id)
    };
    assert_eq!(after(&[bears]), "Optimus Prime, Hero");
    assert_eq!(after(&[giant]), "Optimus Prime, Autobot Leader");
}

/// Soundwave, Sonic Spy: tokens' combat damage picks a card of that mana value
/// from that player's graveyard; casting the copy converts Soundwave.
#[test]
fn soundwave_replays_what_it_hears() {
    let soundwave = SOUNDWAVE_SONIC_SPY_SOUNDWAVE_SUPERIOR_CAPTAIN;
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&soundwave))
        .hand(P0, &[RAISE_THE_ALARM])
        .mana(P0, ManaType::White, 2)
        .graveyard(P1, &[COUNTERSPELL, DIVINATION, LAVA_SPIKE, DOOM_BLADE])
        .graveyard(P0, &[DOOM_BLADE])
        .battlefield(P1, &[HILL_GIANT])
        .step(Step::PostcombatMain)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let id = bf(&s, P0, &soundwave);
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    let soldiers: Vec<ObjectId> =
        s.objects_matching(&ObjectFilter::creature().token(true), P0, None);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &soldiers, P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let theirs = |c: &OracleId| Target::Object(s.find_in_graveyard(P1, c).unwrap());
    let mine = Target::Object(s.find_in_graveyard(P0, &DOOM_BLADE).unwrap());
    for refused in [theirs(&DIVINATION), theirs(&LAVA_SPIKE), mine] {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![refused],
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![theirs(&DOOM_BLADE)]));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy: card, .. },
        ..
    }) = s.pending
    else {
        panic!("{:?}", s.pending);
    };
    let no = option(&s, P0, 0);
    assert_eq!(face_name(&no, id), "Soundwave, Sonic Spy");
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let s = resolve_stack(&cast_from(&s, P0, card, vec![giant], free()).unwrap());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(face_name(&s, id), "Soundwave, Superior Captain");
    exiled(&s, &DOOM_BLADE);
}

/// Soundwave, Superior Captain: an odd spell ejects Ravage, an even one
/// Laserbeak; zero is even, and the X chosen counts.
#[test]
fn soundwave_ejects_its_cassettes() {
    let soundwave = SOUNDWAVE_SONIC_SPY_SOUNDWAVE_SUPERIOR_CAPTAIN;
    let ejected = |card: OracleId, x| {
        let s = plenty(
            Scenario::new()
                .battlefield_transformed(P0, std::slice::from_ref(&soundwave))
                .hand(P0, std::slice::from_ref(&card)),
            P0,
        )
        .build();
        let id = bf(&s, P0, &soundwave);
        assert!(!s.is_creature(id));
        let s = cast_x(&s, P0, &card, vec![], x, Payment::from_pool());
        assert_eq!(s.stack.len(), 2);
        let s = resolve_top(&s);
        assert_eq!(face_name(&s, id), "Soundwave, Sonic Spy");
        (named(&s, "Ravage"), named(&s, "Laserbeak"), s)
    };
    let (ravage, laserbeak, s) = ejected(SOL_RING, 0);
    let ravage = ravage.unwrap();
    assert_eq!((pt(&s, ravage), laserbeak), ((3, 3), None));
    assert!(s.has_keyword(ravage, Keyword::Menace) && s.has_keyword(ravage, Keyword::Deathtouch));
    let (ravage, laserbeak, s) = ejected(MEMNITE, 0);
    let laserbeak = laserbeak.unwrap();
    assert_eq!((pt(&s, laserbeak), ravage), ((2, 2), None));
    assert!(
        s.has_keyword(laserbeak, Keyword::Flying) && s.has_keyword(laserbeak, Keyword::Hexproof)
    );
    // {X}{X}: always even.
    assert!(ejected(WALKING_BALLISTA, 1).1.is_some());
}

/// Ultra Magnus, Tactician: an artifact creature card from your hand joins
/// the attack, tapped, and Ultra Magnus converts at end of combat.
#[test]
fn ultra_magnus_calls_reinforcements() {
    let magnus = ULTRA_MAGNUS_TACTICIAN_ULTRA_MAGNUS_ARMORED_CARRIER;
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&magnus))
        .hand(P0, &[MYR_ENFORCER, SOL_RING, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let id = bf(&s, P0, &magnus);
    let hand = |c: &OracleId| s.find_in_hand(P0, c).unwrap();
    let asked = resolve_top(&attack(&s, P0, &[id], P1));
    for refused in [&SOL_RING, &GRIZZLY_BEARS] {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: vec![hand(refused)],
        };
        assert!(apply(&asked, action, &ApplyFlags::NONE).is_err());
    }
    let end = |s: &GameState| {
        let s = advance_until(s, |s| s.turn.step == Step::PostcombatMain);
        (s.player(P1).life, face_name(&s, id))
    };
    assert_eq!(
        end(&choose(&asked, P0, vec![])),
        (13, "Ultra Magnus, Tactician".to_string())
    );
    let s = choose(&asked, P0, vec![hand(&MYR_ENFORCER)]);
    assert!(s.object(bf(&s, P0, &MYR_ENFORCER)).unwrap().tapped);
    assert_eq!(face_name(&s, id), "Ultra Magnus, Tactician");
    assert_eq!(end(&s), (9, "Ultra Magnus, Armored Carrier".to_string()));
}

/// Ultra Magnus, Armored Carrier: attackers are indestructible, and it
/// converts when they have total power 8.
#[test]
fn ultra_magnus_is_formidable() {
    let magnus = ULTRA_MAGNUS_TACTICIAN_ULTRA_MAGNUS_ARMORED_CARRIER;
    let s = Scenario::new()
        .battlefield_transformed(P0, std::slice::from_ref(&magnus))
        .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let [id, angel, bears] = [magnus.clone(), SERRA_ANGEL, GRIZZLY_BEARS].map(|c| bf(&s, P0, &c));
    let few = resolve_top(&attack(&s, P0, &[id, bears], P1));
    assert_eq!(face_name(&few, id), "Ultra Magnus, Armored Carrier");
    assert!(few.has_keyword(bears, Keyword::Indestructible));
    assert!(!few.has_keyword(angel, Keyword::Indestructible));
    let many = resolve_top(&attack(&s, P0, &[id, angel], P1));
    assert_eq!(face_name(&many, id), "Ultra Magnus, Tactician");
}
