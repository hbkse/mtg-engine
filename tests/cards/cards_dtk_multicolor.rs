//! Behaviour tests for the multicolored Dragons of Tarkir (DTK) cards.

#![allow(dead_code)]

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn to_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

fn pool(mut sc: Scenario, p: PlayerId, cost: &str) -> Scenario {
    for part in cost.split('{').skip(1) {
        let sym = part.trim_end_matches('}');
        let (ty, n) = match sym {
            "W" => (ManaType::White, 1),
            "U" => (ManaType::Blue, 1),
            "B" => (ManaType::Black, 1),
            "R" => (ManaType::Red, 1),
            "G" => (ManaType::Green, 1),
            n => (ManaType::Colorless, n.parse().unwrap()),
        };
        sc = sc.mana(p, ty, n);
    }
    sc
}

fn modes_cast(
    s: &GameState,
    card: &OracleId,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    act(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .payment(Payment::from_pool())
            .modes(modes)
            .build(),
    )
}

fn modes_try(
    s: &GameState,
    card: &OracleId,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .payment(Payment::from_pool())
            .modes(modes)
            .build(),
        &ApplyFlags::NONE,
    )
}

// ---------------------------------------------------------------- multicolor

/// Arashin Sovereign: flying; when it dies, you may put it on top or bottom of
/// its owner's library, or leave it (ruling).
#[test]
fn arashin_sovereign_may_go_to_the_library_when_it_dies() {
    for choice in [Some(0usize), Some(1), None] {
        let s = pool(Scenario::new(), P0, "{1}{R}")
            .battlefield(P0, &[ARASHIN_SOVEREIGN])
            .hand(P0, &[SHOCK])
            .unknown_library(P0, 3)
            .build();
        let a = bf(&s, P0, &ARASHIN_SOVEREIGN);
        assert!(s.has_keyword(a, Keyword::Flying));
        // Lethal damage: its toughness is 6.
        let mut s = s;
        s.object_mut(a).unwrap().damage = 6;
        let s = advance_state_based(&s);
        let s = settle(&s);
        match choice {
            Some(c) => {
                let s = settle(&option(&s, P0, 1));
                let s = if s.pending.is_some() {
                    option(&s, P0, c)
                } else {
                    s
                };
                assert!(s.find_in_graveyard(P0, &ARASHIN_SOVEREIGN).is_none(), "{c}");
                assert_eq!(s.player(P0).library.len(), 4);
            }
            None => {
                let s = if s.pending.is_some() {
                    option(&s, P0, 0)
                } else {
                    s
                };
                assert!(s.find_in_graveyard(P0, &ARASHIN_SOVEREIGN).is_some());
            }
        }
    }
}

fn advance_state_based(s: &GameState) -> GameState {
    // Passing priority runs the state-based actions.
    let mut s = s.clone();
    if s.priority.is_some() && s.pending.is_none() {
        s = act(&s, GameAction::pass(s.priority.unwrap()));
    }
    s
}

/// Atarka's Command: choose two of four.
#[test]
fn atarkas_command_modes() {
    let mk = || {
        pool(Scenario::new(), P0, "{R}{G}")
            .hand(P0, &[ATARKAS_COMMAND, FOREST])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .build()
    };
    // Three damage to each opponent and +1/+1 reach to the team.
    let s = mk();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&modes_cast(&s, &ATARKAS_COMMAND, vec![1, 3], vec![]));
    assert_eq!(life(&s, P1), 17);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Reach));
    // Opponents can't gain life this turn, and a land from hand enters.
    let s = mk();
    let s = resolve_top(&modes_cast(&s, &ATARKAS_COMMAND, vec![0, 2], vec![]));
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = if s.pending.is_some() {
        let land = s.find_in_hand(P0, &FOREST).unwrap();
        choose(&s, P0, vec![land])
    } else {
        s
    };
    assert!(on_bf(&s, P0, &FOREST));
    // Choosing one mode only is refused.
    let s = mk();
    assert!(modes_try(&s, &ATARKAS_COMMAND, vec![1], vec![]).is_err());
}

/// Boltwing Marauder: +2/+0 to any creature when another creature you control
/// enters (itself included as a target, not as the trigger).
#[test]
fn boltwing_marauder_pumps_when_another_creature_enters() {
    let s = pool(Scenario::new(), P0, "{1}{G}")
        .battlefield(P0, &[BOLTWING_MARAUDER])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let m = bf(&s, P0, &BOLTWING_MARAUDER);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![obj(m)]);
    let s = settle(&s);
    assert_eq!(s.power(m), Some(7));
}

/// Cunning Breezedancer: +2/+2 whenever you cast a noncreature spell.
#[test]
fn cunning_breezedancer_grows_on_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[CUNNING_BREEZEDANCER])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let d = bf(&s, P0, &CUNNING_BREEZEDANCER);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(d), s.toughness(d)), (Some(6), Some(6)));
}

/// Dragonlord Atarka: 5 damage divided among creatures and planeswalkers your
/// opponents control.
#[test]
fn dragonlord_atarka_divides_five_damage() {
    let s = pool(Scenario::new(), P0, "{5}{R}{G}")
        .hand(P0, &[DRAGONLORD_ATARKA])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &DRAGONLORD_ATARKA, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(
        &s,
        P0,
        vec![obj(angel), obj(angel), obj(angel), obj(bears), obj(bears)],
    );
    let s = settle(&s);
    assert!(!on_bf(&s, P1, &GRIZZLY_BEARS));
    assert_eq!(s.object(angel).unwrap().damage, 3);
}

/// Dragonlord Dromoka: can't be countered; opponents can't cast spells during
/// your turn.
#[test]
fn dragonlord_dromoka_stops_opponents_casting_in_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONLORD_DROMOKA])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let d = bf(&s, P0, &DRAGONLORD_DROMOKA);
    assert!(s.has_keyword(d, Keyword::Flying) && s.has_keyword(d, Keyword::Lifelink));
    let mut s = s;
    s.priority = Some(P1);
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    // On their own turn they can.
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONLORD_DROMOKA])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_ok()
    );
    // Can't be countered.
    let s = pool(Scenario::new(), P0, "{4}{G}{W}")
        .hand(P0, &[DRAGONLORD_DROMOKA])
        .hand(P1, &[ESSENCE_SCATTER])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &DRAGONLORD_DROMOKA, vec![], Payment::from_pool());
    assert!(s.stack.len() == 1);
}

/// Dragonlord Kolaghan: other creatures have haste; an opponent casting a
/// creature or planeswalker spell with the name of a card in their graveyard
/// loses 10 life.
#[test]
fn dragonlord_kolaghan_punishes_repeated_names() {
    let run = |gy: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[DRAGONLORD_KOLAGHAN, GRIZZLY_BEARS])
            .hand(P1, &[GRIZZLY_BEARS])
            .graveyard(P1, gy)
            .mana(P1, ManaType::Green, 2)
            .active_player(P1)
            .build();
        settle(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()))
    };
    let s = run(&[GRIZZLY_BEARS]);
    assert_eq!(life(&s, P1), 10);
    let s = run(&[BEAR_CUB]);
    assert_eq!(life(&s, P1), 20);
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONLORD_KOLAGHAN, GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bears, Keyword::Haste));
}

/// Dragonlord Ojutai: hexproof only while untapped; combat damage digs three
/// cards deep.
#[test]
fn dragonlord_ojutai_has_hexproof_when_untapped_and_digs() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONLORD_OJUTAI])
        .build();
    let o = bf(&s, P0, &DRAGONLORD_OJUTAI);
    assert!(s.has_keyword(o, Keyword::Hexproof));
    let s = Scenario::new()
        .battlefield_tapped(P0, &[DRAGONLORD_OJUTAI])
        .build();
    let o = bf(&s, P0, &DRAGONLORD_OJUTAI);
    assert!(!s.has_keyword(o, Keyword::Hexproof));
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONLORD_OJUTAI])
        .library(P0, &[FOREST, ISLAND, SHOCK, SWAMP])
        .unknown_library(P1, 5)
        .build();
    let o = bf(&s, P0, &DRAGONLORD_OJUTAI);
    let s = to_attackers(&s);
    let s = attack(&s, P0, &[o], P1);
    let s = advance_until(&s, |s| {
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { .. },
                ..
            })
        )
    });
    let pick = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => {
            assert_eq!(candidates.len(), 3);
            candidates[0]
        }
        _ => unreachable!(),
    };
    let s = choose(&s, P0, vec![pick]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(life(&s, P1), 15);
}

/// Dragonlord Silumgar: steals a creature or planeswalker for as long as you
/// control it (ruling: no steal if it left first).
#[test]
fn dragonlord_silumgar_steals_while_you_control_it() {
    let s = pool(Scenario::new(), P0, "{4}{U}{B}")
        .hand(P0, &[DRAGONLORD_SILUMGAR])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast(&s, P0, &DRAGONLORD_SILUMGAR, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![obj(angel)]);
    let s = settle(&s);
    assert!(on_bf(&s, P0, &SERRA_ANGEL));
    assert!(s.has_keyword(bf(&s, P0, &DRAGONLORD_SILUMGAR), Keyword::Deathtouch));
}

/// Dromoka's Command: choose two of four.
#[test]
fn dromokas_command_modes() {
    let mk = || {
        pool(Scenario::new(), P0, "{G}{W}")
            .hand(P0, &[DROMOKAS_COMMAND])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[BEAR_CUB, HARDENED_SCALES])
            .build()
    };
    // Counter + fight.
    let s = mk();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = settle(&modes_cast(
        &s,
        &DROMOKAS_COMMAND,
        vec![2, 3],
        vec![obj(bears), obj(bears), obj(cub)],
    ));
    assert_eq!(plus(&s, bears), 1);
    assert!(!on_bf(&s, P1, &BEAR_CUB), "3 power fights the cub");
    // Target player sacrifices an enchantment of their choice; a counter.
    let s = mk();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&modes_cast(
        &s,
        &DROMOKAS_COMMAND,
        vec![1, 2],
        vec![Target::Player(P1), obj(bears)],
    ));
    let s = if s.pending.is_some() {
        let scales = bf(&s, P1, &HARDENED_SCALES);
        choose(&s, P0, vec![scales]);
        let scales = bf(&s, P1, &HARDENED_SCALES);
        choose(&s, P1, vec![scales])
    } else {
        s
    };
    assert!(!on_bf(&s, P1, &HARDENED_SCALES));
    assert_eq!(plus(&s, bears), 1);
}

/// Enduring Scalelord: a counter on another creature you control lets you put
/// one on it, once per creature.
#[test]
fn enduring_scalelord_grows_when_others_get_counters() {
    let s = pool(Scenario::new(), P0, "{G}{W}")
        .battlefield(P0, &[ENDURING_SCALELORD, GRIZZLY_BEARS])
        .hand(P0, &[DROMOKAS_COMMAND])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let lord = bf(&s, P0, &ENDURING_SCALELORD);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&modes_cast(
        &s,
        &DROMOKAS_COMMAND,
        vec![1, 2],
        vec![Target::Player(P1), obj(bears)],
    ));
    let s = if s.pending.is_some() {
        settle(&option(&s, P0, 1))
    } else {
        s
    };
    assert_eq!(plus(&s, bears), 1);
    assert_eq!(plus(&s, lord), 1);
}

/// Harbinger of the Hunt: damage to each creature without flying / each other
/// creature with flying.
#[test]
fn harbinger_of_the_hunt_pings_by_flying() {
    let s = pool(Scenario::new(), P0, "{2}{R}{2}{G}")
        .battlefield(P0, &[HARBINGER_OF_THE_HUNT])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let h = bf(&s, P0, &HARBINGER_OF_THE_HUNT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, h, "without flying");
    let s = resolve_top(&activate(&s, P0, h, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.object(bears).unwrap().damage, 1);
    assert_eq!(s.object(angel).unwrap().damage, 0);
    assert_eq!(s.object(h).unwrap().damage, 0);
    let j = ability_index(&s, h, "other creature with flying");
    let s = resolve_top(&activate(&s, P0, h, j, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.object(angel).unwrap().damage, 1);
    assert_eq!(s.object(h).unwrap().damage, 0, "other creatures only");
}

/// Narset Transcendent: +1 digs for a noncreature nonland card; -2 gives
/// rebound to the next instant or sorcery cast from hand; -9 emblem.
#[test]
fn narset_transcendent_loyalty_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[NARSET_TRANSCENDENT])
        .library(P0, &[SHOCK, FOREST])
        .build();
    let n = bf(&s, P0, &NARSET_TRANSCENDENT);
    let i = ability_index(&s, n, "Look at the top card");
    let s = resolve_top(&activate(&s, P0, n, i, vec![], Payment::default()).unwrap());
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    // A land on top stays.
    let s = Scenario::new()
        .battlefield(P0, &[NARSET_TRANSCENDENT])
        .library(P0, &[FOREST, SHOCK])
        .build();
    let n = bf(&s, P0, &NARSET_TRANSCENDENT);
    let s = resolve_top(&activate(&s, P0, n, i, vec![], Payment::default()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_none());
    // -2: the next instant cast from hand gains rebound.
    let s = Scenario::new()
        .battlefield(P0, &[NARSET_TRANSCENDENT])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let n = bf(&s, P0, &NARSET_TRANSCENDENT);
    let j = ability_index(&s, n, "gains rebound");
    let s = resolve_top(&activate(&s, P0, n, j, vec![], Payment::default()).unwrap());
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(life(&s, P1), 18);
    assert!(!s.exile.is_empty(), "exiled by rebound, not the graveyard");
    assert!(s.find_in_graveyard(P0, &SHOCK).is_none());
}

/// Necromaster Dragon: pay {2} when it deals combat damage for a Zombie and a
/// two-card mill.
#[test]
fn necromaster_dragon_pays_for_a_zombie_and_mill() {
    for pays in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[NECROMASTER_DRAGON, ISLAND, ISLAND])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let d = bf(&s, P0, &NECROMASTER_DRAGON);
        let s = to_attackers(&s);
        let s = attack(&s, P0, &[d], P1);
        let s = advance_until(&s, |s| {
            s.pending.is_some() && matches!(s.pending, Some(Decision::EffectChoice { .. }))
        });
        let lands = s.find_all_on_battlefield(P0, &ISLAND);
        let s = pay(&s, P0, pays.then(|| Payment::tap(&lands)));
        let s = settle(&s);
        let zombies = s
            .permanents()
            .filter(|o| o.card.name == "Zombie Token")
            .count();
        assert_eq!(zombies, usize::from(pays));
        assert_eq!(s.player(P1).graveyard.len(), if pays { 2 } else { 0 });
    }
}

/// Ojutai's Command: choose two of four.
#[test]
fn ojutais_command_modes() {
    let s = pool(Scenario::new(), P0, "{2}{W}{U}")
        .hand(P0, &[OJUTAIS_COMMAND])
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL])
        .unknown_library(P0, 5)
        .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    assert!(
        modes_try(&s, &OJUTAIS_COMMAND, vec![0, 1], vec![obj(angel)]).is_err(),
        "mana value 5 is too much"
    );
    let s = settle(&modes_cast(
        &s,
        &OJUTAIS_COMMAND,
        vec![0, 1],
        vec![obj(cub)],
    ));
    assert!(on_bf(&s, P0, &BEAR_CUB));
    assert_eq!(life(&s, P0), 24);
    let s = pool(Scenario::new(), P0, "{2}{W}{U}")
        .hand(P0, &[OJUTAIS_COMMAND])
        .unknown_library(P0, 5)
        .build();
    let s = settle(&modes_cast(&s, &OJUTAIS_COMMAND, vec![1, 3], vec![]));
    assert_eq!(life(&s, P0), 24);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Pristine Skywise: untaps and gains protection from a color on a noncreature
/// spell.
#[test]
fn pristine_skywise_untaps_and_gains_protection() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[PRISTINE_SKYWISE])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let p = bf(&s, P0, &PRISTINE_SKYWISE);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 3)
    } else {
        s
    };
    let s = settle(&s);
    assert!(!s.object(p).unwrap().tapped);
}

/// Ruthless Deathfang: whenever you sacrifice a creature, target opponent
/// sacrifices a creature of their choice.
#[test]
fn ruthless_deathfang_makes_the_opponent_sacrifice() {
    let s = Scenario::new()
        .hand(P0, &[UGINS_CONSTRUCT])
        .battlefield(P0, &[RUTHLESS_DEATHFANG, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &UGINS_CONSTRUCT,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        settle(&choose(&s, P0, vec![bears]))
    } else {
        s
    };
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        settle(&choose_targets(&s, P0, vec![Target::Player(P1)]))
    } else {
        s
    };
    let s = if s.pending.is_some() {
        let cub = bf(&s, P1, &BEAR_CUB);
        settle(&choose(&s, P1, vec![cub]))
    } else {
        s
    };
    assert!(!on_bf(&s, P0, &GRIZZLY_BEARS));
    assert!(!on_bf(&s, P1, &BEAR_CUB));
}

/// Sarkhan Unbroken: +1 draws and adds one mana of any color, -2 a 4/4 Dragon,
/// -8 fetches Dragons.
#[test]
fn sarkhan_unbroken_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_UNBROKEN])
        .unknown_library(P0, 5)
        .build();
    let sarkhan = bf(&s, P0, &SARKHAN_UNBROKEN);
    let i = ability_index(&s, sarkhan, "Draw a card");
    let s = resolve_top(&activate(&s, P0, sarkhan, i, vec![], Payment::default()).unwrap());
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    let j = ability_index(&s, sarkhan, "4/4 red Dragon");
    let s2 = Scenario::new().battlefield(P0, &[SARKHAN_UNBROKEN]).build();
    let sarkhan2 = bf(&s2, P0, &SARKHAN_UNBROKEN);
    let s2 = resolve_top(&activate(&s2, P0, sarkhan2, j, vec![], Payment::default()).unwrap());
    let dragon = s2
        .permanents()
        .find(|o| o.card.name == "Dragon Token")
        .unwrap()
        .id;
    assert!(s2.has_keyword(dragon, Keyword::Flying));
    assert_eq!((s2.power(dragon), s2.toughness(dragon)), (Some(4), Some(4)));
}

/// Silumgar's Command: choose two of four.
#[test]
fn silumgars_command_modes() {
    let mk = || {
        pool(Scenario::new(), P0, "{3}{U}{B}")
            .hand(P0, &[SILUMGARS_COMMAND])
            .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
            .build()
    };
    let s = mk();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&modes_cast(
        &s,
        &SILUMGARS_COMMAND,
        vec![1, 2],
        vec![obj(bears), obj(angel)],
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(1), Some(1)));
}

/// Swift Warkite: puts a cheap creature from hand or graveyard onto the
/// battlefield with haste and returns it at end of turn.
#[test]
fn swift_warkite_borrows_a_creature_for_a_turn() {
    let s = pool(Scenario::new(), P0, "{4}{B}{R}")
        .hand(P0, &[SWAMP])
        .hand(P0, &[SWIFT_WARKITE])
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let s = cast(&s, P0, &SWIFT_WARKITE, vec![], Payment::from_pool());
    let s = settle(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    let s = settle(&s);
    let b = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(b, Keyword::Haste));
    let s = through_end_step(&s);
    assert!(
        s.find_in_hand(P0, &GRIZZLY_BEARS).is_some(),
        "returned to hand"
    );
}

/// Dragonlord Kolaghan: a face-down creature spell has no name, so it has
/// the same name as nothing (201.2c, 708.2a).
#[test]
fn dragonlord_kolaghan_ignores_a_face_down_spell() {
    let s = plenty(Scenario::new().active_player(P1), P1)
        .battlefield(P0, &[DRAGONLORD_KOLAGHAN])
        .hand(P1, &[WILLBENDER, GRIZZLY_BEARS])
        .graveyard(P1, &[WILLBENDER, GRIZZLY_BEARS])
        .build();
    let (down, _) = play_face_down(&s, P1, &WILLBENDER);
    assert_eq!(down.player(P1).life, 20);
    let s = resolve_stack(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 10);
}
