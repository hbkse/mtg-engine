//! Behaviour tests for the red Weatherlight (WTH) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Desperate Gambit: the next time the chosen source would deal damage it's
/// doubled, or prevented; the time after that is untouched.
#[test]
fn desperate_gambit_doubles_or_prevents() {
    let mut seen = [false; 2];
    for seed in 0..12 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[PRODIGAL_PYROMANCER, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[DESPERATE_GAMBIT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let pinger = s.find_on_battlefield(P0, &PRODIGAL_PYROMANCER).unwrap();
        let theirs = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &DESPERATE_GAMBIT,
            vec![],
            Payment::from_pool(),
        ));
        let bad = GameAction::ChooseObjects {
            player: P0,
            objects: vec![theirs],
        };
        assert!(
            apply(&s, bad, &ApplyFlags::NONE).is_err(),
            "a source you control"
        );
        let s = choose(&s, P0, vec![pinger]);
        let i = ability_index(&s, pinger, "damage");
        let to = vec![Target::Player(P1)];
        let s = resolve_top(&activate(&s, P0, pinger, i, to, Payment::default()).unwrap());
        match s.player(P1).life {
            18 => seen[0] = true,
            20 => seen[1] = true,
            n => panic!("{n}"),
        }
        assert!(s.continuous_effects.is_empty(), "used up");
    }
    assert_eq!(seen, [true, true]);
}

/// Desperate Gambit's ruling (609.7a): the chosen source may be a creature
/// sacrificed for an ability still on the stack, whoever owns it: its
/// controller is who controlled it.
#[test]
fn desperate_gambit_on_a_sacrificed_creature() {
    for owner in [P0, P1] {
        let mut seen = vec![];
        for seed in 0..12 {
            let take = CardDefinition::instant(OracleId::new("test-take"), "Take", "{0}").spell(
                vec![TargetSpec::creature()],
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
            );
            let s = Scenario::new()
                .seed(seed)
                .card_in_hand(P0, take)
                .battlefield(owner, &[MOGG_FANATIC])
                .hand(P0, &[DESPERATE_GAMBIT])
                .mana(P0, ManaType::Red, 1)
                .build();
            let fanatic = s.find_on_battlefield(owner, &MOGG_FANATIC).unwrap();
            let s = if owner == P0 {
                s
            } else {
                let take = s.find_in_hand_named(P0, "Take").unwrap();
                let to = vec![Target::Object(fanatic)];
                resolve_top(&cast_from(&s, P0, take, to, Payment::from_pool()).unwrap())
            };
            let i = ability_index(&s, fanatic, "damage");
            let to = vec![Target::Player(P1)];
            let s = activate(&s, P0, fanatic, i, to, Payment::default()).unwrap();
            let card = s.player(owner).graveyard[0];
            let s = resolve_top(&cast(
                &s,
                P0,
                &DESPERATE_GAMBIT,
                vec![],
                Payment::from_pool(),
            ));
            let s = resolve_top(&choose(&s, P0, vec![card]));
            seen.push(s.player(P1).life);
        }
        seen.sort();
        seen.dedup();
        assert_eq!(seen, [18, 20], "owned by {owner:?}");
    }
}

/// Desperate Gambit (615.8): the next time the source deals damage is all
/// the damage it deals then, to each recipient.
#[test]
fn desperate_gambit_on_damage_to_several() {
    let mut seen = vec![];
    for seed in 0..12 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[PESTILENCE])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[DESPERATE_GAMBIT])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Black, 2)
            .build();
        let pestilence = s.find_on_battlefield(P0, &PESTILENCE).unwrap();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let gambit = s.find_in_hand(P0, &DESPERATE_GAMBIT).unwrap();
        let s = resolve_top(&cast_from(&s, P0, gambit, vec![], Payment::from_pool()).unwrap());
        let s = choose(&s, P0, vec![pestilence]);
        let i = ability_index(&s, pestilence, "damage");
        let once = |s: &GameState| {
            resolve_top(&activate(s, P0, pestilence, i, vec![], Payment::from_pool()).unwrap())
        };
        let s = once(&s);
        let first = s.object(giant).unwrap().damage;
        assert_eq!(20 - s.player(P0).life, first as i32);
        assert_eq!(20 - s.player(P1).life, first as i32);
        seen.push(first);
        assert_eq!(20 - once(&s).player(P0).life, first as i32 + 1);
    }
    seen.sort();
    seen.dedup();
    assert_eq!(seen, [0, 2]);
}

/// Heart of Bogardan: "When a player doesn't pay this enchantment's
/// cumulative upkeep, this enchantment deals X damage to target player or
/// planeswalker and each creature that player or that planeswalker's
/// controller controls, where X is twice the number of age counters on this
/// enchantment minus 2." With three counters, 4; with the first, 0.
#[test]
fn heart_of_bogardan_deals_damage_when_its_upkeep_isnt_paid() {
    let at = |counters: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[HEART_OF_BOGARDAN, GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .counters(P0, &HEART_OF_BOGARDAN, CounterKind::age(), counters)
            .step(Step::PrecombatMain)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
        let s = pay(&resolve_top(&s), P0, None);
        assert!(s.find_in_graveyard(P0, &HEART_OF_BOGARDAN).is_some());
        resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]))
    };
    let s = at(2);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 16));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = at(0);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Sawtooth Ogre: 1 damage at end of combat to what blocked it.
#[test]
fn sawtooth_ogre_finishes_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SAWTOOTH_OGRE])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let ogre = s.find_on_battlefield(P0, &SAWTOOTH_OGRE).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = to_declare_blockers(&attack(&s, P0, &[ogre], P1));
    let s = block(&s, P1, air, ogre);
    let hit = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    assert_eq!(hit.object(air).unwrap().damage, 3);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.object(air).is_none());
}

/// Firestorm: X cards for X damage to each of X different targets.
#[test]
fn firestorm_scales_with_the_cards_discarded() {
    let s = pool_for(Scenario::new(), P0, "{R}")
        .hand(P0, &[FIRESTORM, SHOCK, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cards = s.player(P0).hand[1..].to_vec();
    let go = |x: u32, targets: Vec<Target>| {
        let card = s.find_in_hand(P0, &FIRESTORM).unwrap();
        let payment = Payment {
            additional: cards
                .iter()
                .take(x as usize)
                .copied()
                .map(AdditionalCost::Discard)
                .collect(),
            ..Payment::from_pool()
        };
        let action = GameAction::cast(P0, card)
            .x(x)
            .targets(targets)
            .payment(payment)
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    let both = vec![Target::Player(P1), Target::Object(bears)];
    assert!(go(1, both.clone()).is_err());
    assert!(go(2, vec![Target::Player(P1)]).is_err());
    let s = resolve_top(&go(2, both).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert!(s.object(bears).is_none());
}

/// Heat Stroke: at end of combat what blocked or was blocked is destroyed,
/// the unblocked attacker isn't.
#[test]
fn heat_stroke_destroys_both_sides_of_a_block() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HEAT_STROKE, WALL_OF_STONE, HILL_GIANT])
        .battlefield(P0, &[AIR_ELEMENTAL])
        .battlefield(P1, &[WALL_OF_STONE])
        .build();
    let find = |p, c: &OracleId| s.find_on_battlefield(p, c).unwrap();
    let (giant, air) = (find(P0, &HILL_GIANT), find(P0, &AIR_ELEMENTAL));
    let wall = find(P1, &WALL_OF_STONE);
    let s = to_declare_blockers(&attack(&s, P0, &[giant, air], P1));
    let s = block(&s, P1, wall, giant);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.object(giant).is_none() && s.object(wall).is_none());
    assert!(s.object(air).is_some());
    assert!(s.find_on_battlefield(P0, &WALL_OF_STONE).is_some());
}

/// Betrothed of Fire: an untapped creature for +2/+0, or the enchanted one
/// for +2/+0 to the rest.
#[test]
fn betrothed_of_fire_burns_creatures_for_power() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield_tapped(P0, &[LLANOWAR_ELVES])
        .attached(P0, &BETROTHED_OF_FIRE, P0, &HILL_GIANT)
        .build();
    let find = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    let (giant, bears) = (find(&HILL_GIANT), find(&GRIZZLY_BEARS));
    let (elves, aura) = (find(&LLANOWAR_ELVES), find(&BETROTHED_OF_FIRE));
    let go = |text: &str, victim| {
        let i = ability_index(&s, aura, text);
        let payment = Payment {
            additional: vec![AdditionalCost::Sacrifice(victim)],
            ..Payment::default()
        };
        activate(&s, P0, aura, i, vec![], payment).map(|s| resolve_top(&s))
    };
    assert!(go("Sacrifice an untapped", elves).is_err());
    let up = go("Sacrifice an untapped", bears).unwrap();
    assert_eq!(up.power(giant), Some(5));
    assert!(go("Sacrifice enchanted", bears).is_err());
    let all = go("Sacrifice enchanted", giant).unwrap();
    assert_eq!((all.power(bears), all.power(elves)), (Some(4), Some(3)));
}
