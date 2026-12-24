//! Behaviour tests for the red Guildpact (GPT) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves the stack; each copy targets `retarget` in turn (rule
/// 707.10c: new targets for the copies).
fn settle(s: &GameState, retarget: &[Target]) -> GameState {
    let mut s = s.clone();
    let mut next = retarget.iter();
    for _ in 0..30 {
        if s.stack.is_empty() && s.pending.is_none() {
            break;
        }
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(
                &s,
                P0,
                vec![next.next().cloned().unwrap_or(Target::Player(P1))],
            ),
            _ => resolve_top(&s),
        };
    }
    s
}

/// Pyromatics: replicate {1}{R} paid twice: three pings, the copies at new
/// targets (the opponent's two creatures).
#[test]
fn pyromatics_replicated_twice_pings_three_times() {
    let s = Scenario::new()
        .hand(P0, &[PYROMATICS])
        .battlefield(P1, &[LLANOWAR_ELVES, LLANOWAR_ELVES])
        .mana(P0, ManaType::Red, 6)
        .build();
    let elves = s.find_all_on_battlefield(P1, &LLANOWAR_ELVES);
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Replicate {
        instance: 0,
        times: 2,
    }];
    let s = cast(&s, P0, &PYROMATICS, vec![Target::Player(P1)], p);
    let s = settle(&s, &[Target::Object(elves[0]), Target::Object(elves[1])]);
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Bloodscale Prowler: "Bloodthirst 1": a +1/+1 counter only if an opponent
/// was dealt damage this turn.
#[test]
fn bloodscale_prowler_has_bloodthirst() {
    let s = Scenario::new()
        .hand(P0, &[BLOODSCALE_PROWLER, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLOODSCALE_PROWLER,
        vec![],
        Payment::from_pool(),
    ));
    let prowler = bf(&s, P0, &BLOODSCALE_PROWLER);
    assert_eq!((s.power(prowler), s.toughness(prowler)), (Some(4), Some(2)));

    let s = Scenario::new()
        .hand(P0, &[BLOODSCALE_PROWLER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLOODSCALE_PROWLER,
        vec![],
        Payment::from_pool(),
    ));
    let prowler = bf(&s, P0, &BLOODSCALE_PROWLER);
    assert_eq!((s.power(prowler), s.toughness(prowler)), (Some(3), Some(1)));
}

/// Fencer's Magemark: "Creatures you control that are enchanted get +1/+1
/// and have first strike." Only if you control the enchanted creature.
#[test]
fn fencers_magemark_buffs_your_enchanted_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &FENCERS_MAGEMARK, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[HILL_GIANT])
        .attached(P1, &PACIFISM, P1, &HILL_GIANT)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(!s.has_keyword(giant, Keyword::FirstStrike));
}

/// Ghor-Clan Bloodscale: "First strike. {3}{G}: This creature gets +2/+2
/// until end of turn. Activate only once each turn."
#[test]
fn ghor_clan_bloodscale_pumps_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GHOR_CLAN_BLOODSCALE])
        .mana(P0, ManaType::Green, 8)
        .build();
    let b = bf(&s, P0, &GHOR_CLAN_BLOODSCALE);
    assert!(s.has_keyword(b, Keyword::FirstStrike));
    let i = ability_index(&s, b, "+2/+2");
    let s = resolve_top(&activate(&s, P0, b, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(b), s.toughness(b)), (Some(4), Some(3)));
    assert!(activate(&s, P0, b, i, vec![], Payment::from_pool()).is_err());
}

/// Hypervolt Grasp: "Enchanted creature has '{T}: This creature deals 1
/// damage to any target.' {1}{U}: Return this Aura to its owner's hand."
#[test]
fn hypervolt_grasp_pings_and_returns_to_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &HYPERVOLT_GRASP, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, bears, "1 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bears,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    let grasp = bf(&s, P0, &HYPERVOLT_GRASP);
    let i = ability_index(&s, grasp, "Return this Aura");
    let s = resolve_top(&activate(&s, P0, grasp, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &HYPERVOLT_GRASP).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

fn settle_stack(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..30 {
        if s.stack.is_empty() || s.pending.is_some() {
            break;
        }
        s = resolve_top(&s);
    }
    s
}

/// Leyline of Lightning: "Whenever you cast a spell, you may pay {1}. If you
/// do, this enchantment deals 1 damage to target player or planeswalker."
/// Paying, and declining.
#[test]
fn leyline_of_lightning_pings_when_you_pay() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[LEYLINE_OF_LIGHTNING])
            .hand(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    let s = cast(&build(), P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle_stack(&s);
    assert_eq!(s.player(P1).life, 19);

    let s = cast(&build(), P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    let s = settle_stack(&s);
    assert_eq!(s.player(P1).life, 20);
}

/// Living Inferno: "{T}: This creature deals damage equal to its power
/// divided as you choose among any number of target creatures. Each of those
/// creatures deals damage equal to its power to this creature." All 8 on the
/// Bears: they die and deal 2 back.
#[test]
fn living_inferno_divides_its_damage_and_takes_the_return_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[LIVING_INFERNO])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .build();
    let inferno = bf(&s, P0, &LIVING_INFERNO);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let i = ability_index(&s, inferno, "divided as you choose");
    // 2 on the Bears, 6 on the Lions: a repeated target gets that many.
    let mut targets = vec![Target::Object(bears); 2];
    targets.extend(vec![Target::Object(lions); 6]);
    let s = resolve_top(&activate(&s, P0, inferno, i, targets, Payment::default()).unwrap());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.object(inferno).unwrap().damage, 4, "2 + 2 back");
}

/// Ogre Savant: "When this creature enters, if {U} was spent to cast it,
/// return target creature to its owner's hand."
#[test]
fn ogre_savant_bounces_only_with_blue_mana() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[OGRE_SAVANT])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &OGRE_SAVANT, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle_stack(&s);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());

    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[OGRE_SAVANT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = settle_stack(&resolve_top(&cast(
        &s,
        P0,
        &OGRE_SAVANT,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Parallectric Feedback: "deals damage to target spell's controller equal to
/// that spell's mana value."
#[test]
fn parallectric_feedback_hits_the_spells_controller() {
    let s = Scenario::new()
        .hand(P0, &[SERRA_ANGEL])
        .hand(P1, &[PARALLECTRIC_FEEDBACK])
        .mana(P0, ManaType::White, 5)
        .mana(P1, ManaType::Red, 4)
        .build();
    let s = cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool());
    let angel = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &PARALLECTRIC_FEEDBACK,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 15, "mana value 5");
    assert_eq!(s.player(P1).life, 20);
}

/// Rabble-Rouser: "Bloodthirst 1. {R}, {T}: Attacking creatures get +X/+0
/// until end of turn, where X is this creature's power."
#[test]
fn rabble_rouser_pumps_the_attackers_by_its_power() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RABBLE_ROUSER, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let rouser = bf(&s, P0, &RABBLE_ROUSER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = attack(&s, P0, &[bears], P1);
    let i = ability_index(&s, rouser, "Attacking creatures get");
    let s = resolve_top(&activate(&s, P0, rouser, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(giant), Some(3), "not attacking");
}

/// Rabble-Rouser: bloodthirst puts a counter on it after damage.
#[test]
fn rabble_rouser_has_bloodthirst() {
    let s = Scenario::new()
        .hand(P0, &[RABBLE_ROUSER, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(&s, P0, &RABBLE_ROUSER, vec![], Payment::from_pool()));
    assert_eq!(s.power(bf(&s, P0, &RABBLE_ROUSER)), Some(2));
}

/// Scorched Rusalka: "{R}, Sacrifice a creature: This creature deals 1
/// damage to target player or planeswalker."
#[test]
fn scorched_rusalka_pings_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[SCORCHED_RUSALKA, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let rusalka = bf(&s, P0, &SCORCHED_RUSALKA);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, rusalka, "1 damage");
    assert!(
        activate(
            &s,
            P0,
            rusalka,
            i,
            vec![Target::Object(theirs)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            }
        )
        .is_err(),
        "not a creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rusalka,
            i,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
}

/// Shattering Spree: "Replicate {R}. Destroy target artifact." One replicate
/// destroys two artifacts (the copy picks a new target).
#[test]
fn shattering_spree_replicated_destroys_two_artifacts() {
    let s = Scenario::new()
        .battlefield(P1, &[ORNITHOPTER, SOL_RING])
        .hand(P0, &[SHATTERING_SPREE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let a = bf(&s, P1, &ORNITHOPTER);
    let b = bf(&s, P1, &SOL_RING);
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Replicate {
        instance: 0,
        times: 1,
    }];
    let mut s = cast(&s, P0, &SHATTERING_SPREE, vec![Target::Object(a)], p);
    for _ in 0..10 {
        if s.stack.is_empty() && s.pending.is_none() {
            break;
        }
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Object(b)]),
            _ => resolve_top(&s),
        };
    }
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
}

/// Siege of Towers: "Target Mountain becomes a 3/1 creature. It's still a
/// land." It stays a creature (no duration), even into the next turn.
#[test]
fn siege_of_towers_animates_a_mountain_for_good() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, PLAINS])
        .hand(P0, &[SIEGE_OF_TOWERS])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let mountain = bf(&s, P0, &MOUNTAIN);
    let plains = bf(&s, P0, &PLAINS);
    assert!(
        try_cast(
            &s,
            P0,
            &SIEGE_OF_TOWERS,
            vec![Target::Object(plains)],
            Payment::from_pool()
        )
        .is_err(),
        "only a Mountain"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SIEGE_OF_TOWERS,
        vec![Target::Object(mountain)],
        Payment::from_pool(),
    ));
    let c = s.characteristics(mountain).unwrap();
    assert!(c.is_creature() && c.is_land());
    assert_eq!(
        (s.power(mountain), s.toughness(mountain)),
        (Some(3), Some(1))
    );
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.characteristics(mountain).unwrap().is_creature());
}

/// Skarrgan Firebird: "Bloodthirst 3. Flying. {R}{R}{R}: Return this card
/// from your graveyard to your hand. Activate only if an opponent was dealt
/// damage this turn." (by any source)
#[test]
fn skarrgan_firebird_returns_only_after_an_opponent_was_dealt_damage() {
    let s = Scenario::new()
        .graveyard(P0, &[SKARRGAN_FIREBIRD])
        .mana(P0, ManaType::Red, 3)
        .build();
    let id = s.find_in_graveyard(P0, &SKARRGAN_FIREBIRD).unwrap();
    let i = ability_index(&s, id, "Return this card");
    assert!(activate(&s, P0, id, i, vec![], Payment::from_pool()).is_err());

    let s = Scenario::new()
        .graveyard(P0, &[SKARRGAN_FIREBIRD])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = activate_from_graveyard(
        &s,
        P0,
        &SKARRGAN_FIREBIRD,
        "Return this card",
        Payment::from_pool(),
    );
    assert!(s.find_in_hand(P0, &SKARRGAN_FIREBIRD).is_some());
}

/// Skarrgan Firebird: bloodthirst 3 and flying.
#[test]
fn skarrgan_firebird_enters_with_counters_after_damage() {
    let s = Scenario::new()
        .hand(P0, &[SKARRGAN_FIREBIRD, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKARRGAN_FIREBIRD,
        vec![],
        Payment::from_pool(),
    ));
    let bird = bf(&s, P0, &SKARRGAN_FIREBIRD);
    assert_eq!((s.power(bird), s.toughness(bird)), (Some(6), Some(6)));
    assert!(s.has_keyword(bird, Keyword::Flying));
}

/// Tin Street Hooligan: "When this creature enters, if {G} was spent to cast
/// it, destroy target artifact."
#[test]
fn tin_street_hooligan_destroys_an_artifact_only_with_green_mana() {
    let s = Scenario::new()
        .battlefield(P1, &[ORNITHOPTER])
        .hand(P0, &[TIN_STREET_HOOLIGAN])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let art = bf(&s, P1, &ORNITHOPTER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TIN_STREET_HOOLIGAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(art)]);
    let s = settle_stack(&s);
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());

    let s = Scenario::new()
        .battlefield(P1, &[ORNITHOPTER])
        .hand(P0, &[TIN_STREET_HOOLIGAN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = settle_stack(&resolve_top(&cast(
        &s,
        P0,
        &TIN_STREET_HOOLIGAN,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_some());
}

/// Living Inferno: the creatures' damage to it is simultaneous (rules 120.4a,
/// 603.2c): with Spiteful Shadows on it ("whenever enchanted creature is dealt
/// damage"), one trigger goes on the stack, not one per creature.
#[test]
fn living_inferno_is_dealt_the_damage_at_once() {
    let s = Scenario::new()
        .battlefield(P0, &[LIVING_INFERNO])
        .attached(P0, &SPITEFUL_SHADOWS, P0, &LIVING_INFERNO)
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .build();
    let inferno = bf(&s, P0, &LIVING_INFERNO);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let i = ability_index(&s, inferno, "divided as you choose");
    let mut targets = vec![Target::Object(bears); 2];
    targets.extend(vec![Target::Object(lions); 6]);
    let s = act(
        &activate(&s, P0, inferno, i, targets, Payment::default()).unwrap(),
        GameAction::pass(P0),
    );
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.object(inferno).unwrap().damage, 4);
    assert_eq!(s.stack.len(), 1, "one damage event, one trigger");
}
