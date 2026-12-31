//! Behaviour tests for the red Coldsnap (CSP) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Balduvian Warlord: "{T}: Remove target blocking creature from combat.
/// Creatures it was blocking that hadn't become blocked by another
/// creature this combat become unblocked, then it blocks an attacking
/// creature of your choice. Activate only during the declare blockers
/// step." Rulings: it may block the same attacker again, which is then
/// blocked again; another attacker it blocks becomes blocked.
#[test]
fn balduvian_warlord_moves_a_blocker() {
    let build = || {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, BALDUVIAN_WARLORD])
            .battlefield(P1, &[GIANT_SPIDER])
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let warlord = s.find_on_battlefield(P0, &BALDUVIAN_WARLORD).unwrap();
        let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
        let t = attack(&s, P0, &[bears, cub], P1);
        // Only in the declare blockers step.
        let early = advance_until(&t, |s| s.priority == Some(P0));
        assert!(activate(&early, P0, warlord, 0, vec![], Payment::default()).is_err());
        let t = to_declare_blockers(&t);
        let t = block(&t, P1, spider, bears);
        let t = advance_until(&t, |s| s.priority == Some(P0));
        (t, bears, cub, warlord, spider)
    };
    let (s, bears, cub, warlord, spider) = build();
    let s = activate(
        &s,
        P0,
        warlord,
        0,
        vec![Target::Object(spider)],
        Payment::default(),
    )
    .unwrap();
    let s = choose(&resolve_top(&s), P0, vec![cub]);
    assert!(!s.object(bears).unwrap().blocked);
    assert!(s.object(cub).unwrap().blocked);
    assert_eq!(s.object(spider).unwrap().blocking, vec![cub]);

    // Blocking the same attacker again.
    let (s, bears, _, warlord, spider) = build();
    let s = activate(
        &s,
        P0,
        warlord,
        0,
        vec![Target::Object(spider)],
        Payment::default(),
    )
    .unwrap();
    let s = choose(&resolve_top(&s), P0, vec![bears]);
    assert!(s.object(bears).unwrap().blocked);
    assert_eq!(s.object(spider).unwrap().blocking, vec![bears]);
}

/// Surging Flame: ripple 4 finds a second Surging Flame among the top four
/// and casts it free; the others go to the bottom.
#[test]
fn surging_flame_ripples_into_a_second_copy() {
    let s = Scenario::new()
        .hand(P0, &[SURGING_FLAME])
        .library(
            P0,
            &[MOUNTAIN, SURGING_FLAME, MOUNTAIN, MOUNTAIN, SURGING_FLAME],
        )
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &SURGING_FLAME,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = option(&resolve_top(&s), P0, 1);
    let offered = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { cards, .. },
            ..
        }) => cards.clone(),
        other => panic!("expected CastAnyOf, got {other:?}"),
    };
    assert_eq!(
        offered.len(),
        1,
        "only the Surging Flame among the top four"
    );
    let mut s = cast_from(&s, P0, offered[0], vec![Target::Player(P1)], free()).unwrap();
    for _ in 0..30 {
        if s.stack.is_empty() && s.pending.is_none() {
            break;
        }
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::OrderCards { cards, .. },
                ..
            }) => {
                let cards = cards.clone();
                choose(&s, P0, cards)
            }
            Some(_) => option(&s, P0, 0),
            None => resolve_top(&s),
        };
    }
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).library.len(), 4);
    let top = s.player(P0).library[0];
    assert_eq!(
        s.object(top).unwrap().card.name,
        "Surging Flame",
        "the fifth card is now on top"
    );
}

/// Icefall: unpaid recover exiles it.
#[test]
fn icefall_unpaid_recover_exiles_it() {
    let s = Scenario::new()
        .graveyard(P0, &[ICEFALL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = pay(&resolve_top(&s), P0, None);
    assert!(
        s.player(P0)
            .graveyard
            .iter()
            .all(|c| s.object(*c).unwrap().card.name != "Icefall")
    );
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// P0's `card` on the battlefield in turn 1's main phase with `age` age
/// counters, played to turn 3's upkeep with its triggers on the stack.
fn at_upkeep(
    card: &OracleId,
    age: u32,
    setup: impl Fn(Scenario) -> Scenario,
) -> (GameState, ObjectId) {
    let s = setup(
        Scenario::new()
            .battlefield(P0, std::slice::from_ref(card))
            .step(Step::PrecombatMain)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10),
    );
    let s = if age > 0 {
        s.counters(P0, card, CounterKind::age(), age)
    } else {
        s
    }
    .build();
    let id = s.find_on_battlefield(P0, card).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    (s, id)
}

/// Braid of Fire: "Cumulative upkeep—Add {R}." Rulings: adding the mana
/// is the cost; with three age counters it adds {R}{R}{R}, which empties
/// at the end of the upkeep step.
#[test]
fn braid_of_fire_adds_red_mana_for_each_age_counter() {
    let (s, id) = at_upkeep(&BRAID_OF_FIRE, 2, |s| s);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.object(id).is_some_and(|o| o.is_on_battlefield()));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 3);
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 0);
}

/// Karplusan Minotaur: "Cumulative upkeep—Flip a coin."; "Whenever you
/// win a coin flip, this creature deals 1 damage to any target. Whenever
/// you lose a coin flip, this creature deals 1 damage to any target of an
/// opponent's choice." Rulings: paying flips a coin for each age counter,
/// each won or lost, and each flip triggers one of the two abilities.
#[test]
fn karplusan_minotaur_triggers_once_for_each_flip() {
    let (s, id) = at_upkeep(&KARPLUSAN_MINOTAUR, 1, |s| s);
    let s = resolve_top(&s);
    let mut s = option(&s, P0, 0);
    assert!(s.object(id).is_some_and(|o| o.is_on_battlefield()));
    let mut triggers = 0;
    for _ in 0..4 {
        match &s.pending {
            Some(Decision::TriggerTargets { player, .. }) => {
                let p = *player;
                s = choose_targets(&s, p, vec![Target::Player(P1)]);
            }
            _ => break,
        }
    }
    triggers += s.stack.len();
    assert_eq!(triggers, 2, "two flips, two triggers");
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P1).life, 18);
}

/// Earthen Goo: "Cumulative upkeep {R} or {G}" (each counter's color
/// chosen separately); "This creature gets +1/+1 for each age counter on
/// it."
#[test]
fn earthen_goo_grows_with_its_age_counters() {
    let (s, id) = at_upkeep(&EARTHEN_GOO, 1, |s| s);
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .add_to(&s);
    let s = pay(&resolve_top(&s), P0, Some(Payment::from_pool()));
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(4)));
}

/// Magmatic Core: "At the beginning of your end step, this enchantment
/// deals X damage divided as you choose among any number of target
/// creatures, where X is the number of age counters on it."
#[test]
fn magmatic_core_divides_its_age_counters_as_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGMATIC_CORE])
        .counters(P0, &MAGMATIC_CORE, CounterKind::age(), 2)
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    // X is 2: one damage to each.
    let s = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(elves)]);
    let s = resolve_top(&s);
    assert!(s.object(elves).is_none(), "1 damage kills the Elves");
    assert_eq!(s.object(bears).unwrap().damage, 1);
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn lands_of(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_land() && !o.tapped)
        .map(|o| o.id)
        .collect()
}

/// Resolves the stack: a "may" is accepted, a damage-target prompt takes
/// `targets`.
fn resolve(s: &GameState, targets: &[Target]) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        s = match s.pending.clone() {
            Some(Decision::TriggerTargets { player, .. }) => {
                choose_targets(&s, player, targets.to_vec())
            }
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Optional { .. },
                ..
            }) => option(&s, player, 1),
            Some(other) => panic!("unexpected {other:?}"),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Balduvian Rage: "Target attacking creature gets +X/+0 until end of turn.
/// Draw a card at the beginning of the next turn's upkeep."
#[test]
fn balduvian_rage_pumps_an_attacker_and_draws_next_upkeep() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[GRIZZLY_BEARS, HILL_GIANT, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[BALDUVIAN_RAGE])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let lands = lands_of(&s, P0);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let id = s.find_in_hand(P0, &BALDUVIAN_RAGE).unwrap();
    let cast_on = |s: &GameState, t: ObjectId| {
        apply(
            s,
            GameAction::cast(P0, id)
                .targets(vec![Target::Object(t)])
                .x(2)
                .payment(Payment::tap(&lands))
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_on(&s, giant).is_err(), "not attacking");
    let s = resolve_top(&cast_on(&s, bears).unwrap());
    assert_eq!(s.power(bears), Some(4));
    let before = s.player(P0).hand.len();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert_eq!(
        s.player(P0).hand.len(),
        before + 1,
        "drawn at the next upkeep"
    );
}

/// Fury of the Horde: "You may exile two red cards from your hand rather than
/// pay this spell's mana cost. Untap all creatures that attacked this turn.
/// After this main phase, there is an additional combat phase followed by an
/// additional main phase."
#[test]
fn fury_of_the_horde_untaps_attackers_and_adds_a_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[FURY_OF_THE_HORDE, SHOCK, SHOCK])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority == Some(P0)
    });
    assert!(s.object(bears).unwrap().tapped);
    let fury = s.find_in_hand(P0, &FURY_OF_THE_HORDE).unwrap();
    let shocks: Vec<ObjectId> = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Shock")
        .collect();
    let pay = Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: shocks.into_iter().map(AdditionalCost::Exile).collect(),
        ..Payment::default()
    };
    let s = resolve_top(&cast_from(&s, P0, fury, vec![], pay).unwrap());
    assert!(!s.object(bears).unwrap().tapped, "untapped");
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let s = to_declare_attackers(&s);
    assert!(
        try_declare_attack(&s, P0, &[bears], P1).is_ok(),
        "an additional combat"
    );
}

/// Goblin Furrier: "Prevent all damage that this creature would deal to snow
/// creatures."
#[test]
fn goblin_furrier_deals_no_damage_to_snow_creatures() {
    for (blocker, survives) in [(CHILLING_SHADE, true), (GRIZZLY_BEARS, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[GOBLIN_FURRIER])
            .battlefield(P1, std::slice::from_ref(&blocker))
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
            .build();
        let furrier = bf(&s, P0, &GOBLIN_FURRIER);
        let b = bf(&s, P1, &blocker);
        let s = to_declare_attackers(&s);
        let s = attack(&s, P0, &[furrier], P1);
        let s = to_declare_blockers(&s);
        let s = act(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: b,
                    attacker: furrier,
                }],
            )
            .build(),
        );
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        assert_eq!(s.find_on_battlefield(P1, &blocker).is_some(), survives);
    }
}

/// Goblin Rimerunner: "{T}: Target creature can't block this turn." and "{S}:
/// This creature gains haste until end of turn."
#[test]
fn goblin_rimerunner_stops_blocks_and_gains_haste_for_snow() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[GOBLIN_RIMERUNNER, SNOW_COVERED_MOUNTAIN, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let runner = bf(&s, P0, &GOBLIN_RIMERUNNER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let snow = bf(&s, P0, &SNOW_COVERED_MOUNTAIN);
    let i = ability_index(&s, runner, "can't block");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            runner,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    let h = ability_index(&s, runner, "haste");
    let s = resolve_top(&activate(&s, P0, runner, h, vec![], Payment::tap(&[snow])).unwrap());
    assert!(s.has_keyword(runner, Keyword::Haste));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
}

/// Greater Stone Spirit: can't be blocked by creatures with flying;
/// "{2}{R}: Until end of turn, target creature gets +0/+2 and gains '{R}: This
/// creature gets +1/+0 until end of turn.'"
#[test]
fn greater_stone_spirit_evades_fliers_and_grants_firebreathing() {
    let s = Scenario::new()
        .battlefield(P0, &[GREATER_STONE_SPIRIT])
        .battlefield(P1, &[SERRA_ANGEL, GIANT_SPIDER])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let spirit = bf(&s, P0, &GREATER_STONE_SPIRIT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let spider = bf(&s, P1, &GIANT_SPIDER);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[spirit], P1);
    let s = to_declare_blockers(&s);
    assert!(
        try_declare_blocks(&s, P1, &[(angel, spirit)]).is_err(),
        "flying"
    );
    assert!(
        try_declare_blocks(&s, P1, &[(spider, spirit)]).is_ok(),
        "reach isn't flying"
    );

    let s = Scenario::new()
        .battlefield(P0, &[GREATER_STONE_SPIRIT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let spirit = bf(&s, P0, &GREATER_STONE_SPIRIT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, spirit, "+0/+2");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            spirit,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.toughness(bears), Some(4));
    let j = ability_index(&s, bears, "+1/+0");
    let s = resolve_top(&activate(&s, P0, bears, j, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bears), Some(3));
}

/// Karplusan Wolverine: "Whenever this creature becomes blocked, you may have
/// it deal 1 damage to any target."
#[test]
fn karplusan_wolverine_pings_when_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[KARPLUSAN_WOLVERINE])
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let wolverine = bf(&s, P0, &KARPLUSAN_WOLVERINE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[wolverine], P1);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: wolverine,
            }],
        )
        .build(),
    );
    let s = resolve(&s, &[Target::Object(elves)]);
    assert!(s.find_in_graveyard(P1, &LLANOWAR_ELVES).is_some());
}

/// Lightning Serpent: "Trample, haste. This creature enters with X +1/+0
/// counters on it. At the beginning of the end step, sacrifice this creature."
#[test]
fn lightning_serpent_enters_with_x_counters_and_is_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_SERPENT])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &LIGHTNING_SERPENT,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let serpent = bf(&s, P0, &LIGHTNING_SERPENT);
    assert_eq!((s.power(serpent), s.toughness(serpent)), (Some(5), Some(1)));
    assert!(s.has_keyword(serpent, Keyword::Haste) && s.has_keyword(serpent, Keyword::Trample));
    let s = through_end_step(&s);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_SERPENT).is_some());
}

/// Lovisa Coldeyes: each Barbarian, Warrior or Berserker (any controller) gets
/// +2/+2 and haste, once however many of those it has.
#[test]
fn lovisa_coldeyes_boosts_warriors() {
    let s = Scenario::new()
        .battlefield(P0, &[LOVISA_COLDEYES, GOBLIN_FURRIER, GRIZZLY_BEARS])
        .battlefield(P1, &[GOBLIN_RIMERUNNER])
        .build();
    let lovisa = bf(&s, P0, &LOVISA_COLDEYES);
    let furrier = bf(&s, P0, &GOBLIN_FURRIER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let runner = bf(&s, P1, &GOBLIN_RIMERUNNER);
    assert_eq!((s.power(furrier), s.toughness(furrier)), (Some(4), Some(4)));
    assert!(s.has_keyword(furrier, Keyword::Haste));
    assert_eq!(s.power(runner), Some(4), "an opponent's Warrior too");
    assert_eq!(s.power(bears), Some(2));
    assert_eq!(s.power(lovisa), Some(3), "a Human, not a Warrior");
}

/// Martyr of Ashes: "{2}, Reveal X red cards from your hand, Sacrifice this
/// creature: This creature deals X damage to each creature without flying."
#[test]
fn martyr_of_ashes_damages_each_creature_without_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[MARTYR_OF_ASHES])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, HILL_GIANT])
        .hand(P0, &[SHOCK, LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let martyr = bf(&s, P0, &MARTYR_OF_ASHES);
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let green = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let reveal = |ids: Vec<ObjectId>| Payment {
        additional: ids.into_iter().map(AdditionalCost::Reveal).collect(),
        ..Payment::from_pool()
    };
    let i = ability_index(&s, martyr, "Reveal X red cards");
    assert!(
        activate_x(&s, P0, martyr, i, vec![], reveal(vec![shock, green]), 2).is_err(),
        "a green card isn't red"
    );
    let s =
        resolve_top(&activate_x(&s, P0, martyr, i, vec![], reveal(vec![shock, bolt]), 2).unwrap());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some(), "flying");
    // The Martyr deals it, once: the cards revealed deal none.
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!(s.object(giant).unwrap().damage, 2);
    assert!(s.find_in_graveyard(P0, &MARTYR_OF_ASHES).is_some());
}

/// Ohran Yeti: "{2}{S}: Target snow creature gains first strike until end of
/// turn."
#[test]
fn ohran_yeti_gives_first_strike_to_snow_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                OHRAN_YETI,
                GRIZZLY_BEARS,
                SNOW_COVERED_MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .build();
    let yeti = bf(&s, P0, &OHRAN_YETI);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lands = lands_of(&s, P0);
    let i = ability_index(&s, yeti, "first strike");
    assert!(
        activate(
            &s,
            P0,
            yeti,
            i,
            vec![Target::Object(bears)],
            Payment::tap(&lands)
        )
        .is_err(),
        "not a snow creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            yeti,
            i,
            vec![Target::Object(yeti)],
            Payment::tap(&lands),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(yeti, Keyword::FirstStrike));
}

/// Orcish Bloodpainter: "{T}, Sacrifice a creature: This creature deals 1
/// damage to any target."
#[test]
fn orcish_bloodpainter_sacrifices_a_creature_to_ping() {
    let s = Scenario::new()
        .battlefield(P0, &[ORCISH_BLOODPAINTER, GRIZZLY_BEARS])
        .build();
    let painter = bf(&s, P0, &ORCISH_BLOODPAINTER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, painter, 0, vec![Target::Player(P1)], payment).unwrap());
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Rimescale Dragon: "{2}{S}: Tap target creature and put an ice counter on
/// it. Creatures with ice counters on them don't untap during their
/// controllers' untap steps."
#[test]
fn rimescale_dragon_freezes_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[RIMESCALE_DRAGON, SNOW_COVERED_MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let dragon = bf(&s, P0, &RIMESCALE_DRAGON);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let lands = lands_of(&s, P0);
    let i = ability_index(&s, dragon, "ice counter");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            dragon,
            i,
            vec![Target::Object(bears)],
            Payment::tap(&lands),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(
        s.object(bears).unwrap().tapped,
        "doesn't untap in its controller's untap step"
    );
}

/// Rite of Flame: "Add {R}{R}, then add {R} for each card named Rite of Flame
/// in each graveyard."
#[test]
fn rite_of_flame_adds_more_mana_for_copies_in_graveyards() {
    for (mine, theirs, red) in [(0usize, 0usize, 2u32), (1, 2, 5)] {
        let s = Scenario::new()
            .hand(P0, &[RITE_OF_FLAME])
            .graveyard(P0, &vec![RITE_OF_FLAME; mine])
            .graveyard(P1, &vec![RITE_OF_FLAME; theirs])
            .mana(P0, ManaType::Red, 1)
            .build();
        let s = resolve_top(&cast(&s, P0, &RITE_OF_FLAME, vec![], Payment::from_pool()));
        assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), red);
    }
}

/// Skred: "Skred deals damage to target creature equal to the number of snow
/// permanents you control."
#[test]
fn skred_counts_your_snow_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[SNOW_COVERED_MOUNTAIN, SNOW_COVERED_ISLAND, MOUNTAIN])
        .battlefield(P1, &[HILL_GIANT, SNOW_COVERED_FOREST])
        .hand(P0, &[SKRED])
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKRED,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.object(giant).unwrap().damage,
        2,
        "only your two snow lands"
    );
}

/// Thermopod: "{S}: This creature gains haste until end of turn. Sacrifice a
/// creature: Add {R}."
#[test]
fn thermopod_gains_haste_and_sacrifices_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[THERMOPOD, GRIZZLY_BEARS, SNOW_COVERED_MOUNTAIN])
        .build();
    let pod = bf(&s, P0, &THERMOPOD);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let snow = bf(&s, P0, &SNOW_COVERED_MOUNTAIN);
    let h = ability_index(&s, pod, "haste");
    let a = resolve_top(&activate(&s, P0, pod, h, vec![], Payment::tap(&[snow])).unwrap());
    assert!(a.has_keyword(pod, Keyword::Haste));
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::default()
    };
    let b = activate_for_mana(&s, P0, pod, 1, payment, ManaType::Red).unwrap();
    assert_eq!(b.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(b.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Stalking Yeti -----

/// Stalking Yeti enters with its trigger on the stack targeting `victim`.
fn stalking_yeti_trigger(victim: &OracleId) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, &[STALKING_YETI])
        .mana(P0, ManaType::Red, 4)
        .battlefield(P1, std::slice::from_ref(victim))
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let target = s.find_on_battlefield(P1, victim).unwrap();
    let s = resolve_top(&cast(&s, P0, &STALKING_YETI, vec![], Payment::from_pool()));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(target)])
    } else {
        s
    };
    (s, target)
}

/// Stalking Yeti and a 3/3 deal 3 damage to each other at once: both die
/// (it isn't a fight).
#[test]
fn stalking_yeti_and_its_target_damage_each_other() {
    let (s, giant) = stalking_yeti_trigger(&HILL_GIANT);
    let s = resolve_top(&s);
    assert!(s.object(giant).is_none());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &STALKING_YETI).is_some());
}

/// Against Grizzly Bears: the Bears die, the Yeti survives with 2 damage.
#[test]
fn stalking_yeti_survives_a_smaller_creature() {
    let (s, _) = stalking_yeti_trigger(&GRIZZLY_BEARS);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let yeti = s.find_on_battlefield(P0, &STALKING_YETI).unwrap();
    assert_eq!(s.object(yeti).unwrap().damage, 2);
}

/// Ruling: if the target is gone when the ability resolves, nothing
/// happens: the Yeti isn't dealt damage.
#[test]
fn stalking_yeti_with_its_target_gone_does_nothing() {
    let (s, bears) = stalking_yeti_trigger(&GRIZZLY_BEARS);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let yeti = s.find_on_battlefield(P0, &STALKING_YETI).unwrap();
    assert_eq!(s.object(yeti).unwrap().damage, 0);
    assert!(s.stack.is_empty());
}

/// Ruling: if the Yeti is gone when the ability resolves, nothing happens:
/// its target isn't dealt damage.
#[test]
fn stalking_yeti_gone_does_nothing() {
    let (s, bears) = stalking_yeti_trigger(&GRIZZLY_BEARS);
    let yeti = s.find_on_battlefield(P0, &STALKING_YETI).unwrap();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(yeti)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_in_graveyard(P0, &STALKING_YETI).is_some());
    assert_eq!(s.object(bears).unwrap().damage, 0);
}

/// Either player may add to it while it's on the stack, and then chooses
/// whether it gets a new target.
#[test]
fn lightning_storm_is_answered_by_the_other_player() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_STORM, MOUNTAIN])
        .hand(P1, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let discarding = |s: &GameState, player, storm, land| {
        let i = ability_index(s, storm, "Discard a land card");
        let pay = Payment {
            additional: vec![AdditionalCost::Discard(land)],
            ..Payment::default()
        };
        activate(s, player, storm, i, vec![], pay)
    };
    let storm = s.find_in_hand(P0, &LIGHTNING_STORM).unwrap();
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    // Not from hand.
    assert!(discarding(&s, P0, storm, mountain).is_err());
    let s = cast(
        &s,
        P0,
        &LIGHTNING_STORM,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let storm = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let (forest, bears) = (s.player(P1).hand[0], s.player(P1).hand[1]);
    assert!(discarding(&s, P1, storm, bears).is_err());
    let s = resolve_top(&discarding(&s, P1, storm, forest).unwrap());
    let s = choose_targets(&s, P1, vec![Target::Player(P0)]);
    // P0 adds two more and leaves the target.
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&discarding(&s, P0, storm, mountain).unwrap());
    let s = choose_targets(&s, P0, vec![Target::Player(P0)]);
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (13, 20));
}
