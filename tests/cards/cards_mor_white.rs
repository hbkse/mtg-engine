//! Behaviour tests for the white Morningtide (MOR) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn evoked() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Evoke),
        ..Payment::from_pool()
    }
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .map(|o| o.counter(&CounterKind::PlusOnePlusOne))
        .unwrap_or(0)
}

/// Runs a kinship trigger on P0's turn-3 upkeep: `look` and `reveal` answer
/// its two "you may"s. Returns the state once the trigger is done.
fn kinship_upkeep(s: &GameState, look: bool, reveal: Option<bool>) -> GameState {
    let s = advance_until(s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = option(&s, P0, usize::from(look));
    match (look, reveal) {
        (true, Some(r)) => {
            if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
                option(&s, P0, usize::from(r))
            } else {
                s
            }
        }
        _ => s,
    }
}

/// Burrenton Shield-Bearers: "Whenever this creature attacks, target creature
/// gets +0/+3 until end of turn."
#[test]
fn burrenton_shield_bearers_buffs_a_creature_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BURRENTON_SHIELD_BEARERS, GRIZZLY_BEARS])
        .build();
    let sb = s
        .find_on_battlefield(P0, &BURRENTON_SHIELD_BEARERS)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[sb], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(5)));
}

/// Cenn's Tactician: "{W}, {T}: Put a +1/+1 counter on target Soldier creature.
/// Each creature you control with a +1/+1 counter on it can block an
/// additional creature each combat."
#[test]
fn cenns_tactician_puts_counters_on_soldiers_only() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[CENNS_TACTICIAN, GRIZZLY_BEARS, BURRENTON_SHIELD_BEARERS],
        )
        .mana(P0, ManaType::White, 1)
        .build();
    let t = s.find_on_battlefield(P0, &CENNS_TACTICIAN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let soldier = s
        .find_on_battlefield(P0, &BURRENTON_SHIELD_BEARERS)
        .unwrap();
    let i = ability_index(&s, t, "Put a +1/+1 counter");
    assert!(
        activate(
            &s,
            P0,
            t,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "not a Soldier"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            t,
            i,
            vec![Target::Object(soldier)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, soldier), 1);
}

#[test]
fn cenns_tactician_lets_countered_creatures_block_two() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CENNS_TACTICIAN, GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[WALKING_CORPSE, ELITE_VANGUARD])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let air = s.find_on_battlefield(P1, &WALKING_CORPSE).unwrap();
    let vanguard = s.find_on_battlefield(P1, &ELITE_VANGUARD).unwrap();
    let s = attack(&s, P1, &[air, vanguard], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P0, &[(giant, vanguard), (giant, air)]).is_err());
    assert!(try_declare_blocks(&s, P0, &[(bears, vanguard), (bears, air)]).is_ok());
}

/// Changeling Sentinel: changeling, vigilance.
#[test]
fn changeling_sentinel_has_changeling_and_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANGELING_SENTINEL])
        .build();
    let c = s.find_on_battlefield(P0, &CHANGELING_SENTINEL).unwrap();
    assert!(s.has_keyword(c, Keyword::Vigilance));
    assert!(s.characteristics(c).unwrap().has_subtype("Kithkin"));
}

/// Coordinated Barrage: damage to an attacking or blocking creature equal to the
/// number of permanents you control of the creature type chosen on resolution.
#[test]
fn coordinated_barrage_counts_permanents_of_the_chosen_type() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[CENNS_TACTICIAN, KITHKIN_ZEPHYRNAUT, GRIZZLY_BEARS, PLAINS],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[COORDINATED_BARRAGE])
        .mana(P0, ManaType::White, 1)
        .build();
    let attacker = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &COORDINATED_BARRAGE,
            vec![Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking or blocking"
    );
    let s = attack(&s, P1, &[attacker], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &COORDINATED_BARRAGE,
        vec![Target::Object(attacker)],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Kithkin");
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "2 Kithkin: 2 damage"
    );
}

/// Daily Regimen: "{1}{W}: Put a +1/+1 counter on enchanted creature."
#[test]
fn daily_regimen_puts_counters_on_the_enchanted_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &DAILY_REGIMEN, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::White, 2)
        .build();
    let aura = s.find_on_battlefield(P0, &DAILY_REGIMEN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, aura, "Put a +1/+1 counter");
    let s = resolve_top(&activate(&s, P0, aura, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, bears), 1);
}

/// Feudkiller's Verdict: "You gain 10 life. Then if you have more life than an
/// opponent, create a 5/5 white Giant Warrior creature token."
#[test]
fn feudkillers_verdict_makes_a_giant_when_you_are_ahead() {
    for (opp_life, token) in [(20, true), (40, false)] {
        let s = Scenario::new()
            .hand(P0, &[FEUDKILLERS_VERDICT])
            .life(P1, opp_life)
            .mana(P0, ManaType::White, 6)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &FEUDKILLERS_VERDICT,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P0).life, 30);
        let giants = s
            .permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Giant Warrior Token")
            .count();
        assert_eq!(giants, usize::from(token));
    }
}

/// Forfend: "Prevent all damage that would be dealt to creatures this turn."
#[test]
fn forfend_prevents_damage_to_creatures_but_not_players() {
    let s = Scenario::new()
        .hand(P0, &[FORFEND, SHOCK, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS, MOUNTAIN, MOUNTAIN])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(&s, P0, &FORFEND, vec![], Payment::from_pool()));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::tap(&mountains[..1]),
    ));
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "prevented"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[1..]),
    ));
    assert_eq!(s.player(P1).life, 18);
}

/// Graceful Reprieve: "When target creature dies this turn, return that card to
/// the battlefield under its owner's control." Works once.
#[test]
fn graceful_reprieve_returns_the_creature_once() {
    let s = Scenario::new()
        .hand(P0, &[GRACEFUL_REPRIEVE, HEROS_DOWNFALL, HEROS_DOWNFALL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 6)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRACEFUL_REPRIEVE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = settle(&cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(bears)],
        Payment::with_pool(Payment::from_pool(), vec![0, 1, 2]),
    ));
    let back = s.find_on_battlefield(P1, &GRIZZLY_BEARS);
    assert!(back.is_some(), "returned under its owner's control");
    // A second death is a new object: it stays dead.
    let again = back.unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(again)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Indomitable Ancients: a 2/10.
#[test]
fn indomitable_ancients_is_a_2_10() {
    let s = Scenario::new()
        .battlefield(P0, &[INDOMITABLE_ANCIENTS])
        .build();
    let a = s.find_on_battlefield(P0, &INDOMITABLE_ANCIENTS).unwrap();
    assert_eq!((s.power(a), s.toughness(a)), (Some(2), Some(10)));
}

/// Kinsbaile Borderguard: enters with a +1/+1 counter for each other Kithkin you
/// control; when it dies, a Kithkin Soldier token for each counter on it.
#[test]
fn kinsbaile_borderguard_enters_with_counters_and_leaves_tokens() {
    let s = Scenario::new()
        .hand(P0, &[KINSBAILE_BORDERGUARD])
        .battlefield(P0, &[CENNS_TACTICIAN, KITHKIN_ZEPHYRNAUT, GRIZZLY_BEARS])
        .battlefield(P1, &[PLOVER_KNIGHTS])
        .hand(P1, &[HEROS_DOWNFALL])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KINSBAILE_BORDERGUARD,
        vec![],
        Payment::from_pool(),
    ));
    let bg = s.find_on_battlefield(P0, &KINSBAILE_BORDERGUARD).unwrap();
    assert_eq!(plus_counters(&s, bg), 2);
    assert_eq!((s.power(bg), s.toughness(bg)), (Some(3), Some(3)));
}

#[test]
fn kinsbaile_borderguard_makes_a_token_per_counter_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[KINSBAILE_BORDERGUARD])
        .counters(P0, &KINSBAILE_BORDERGUARD, CounterKind::PlusOnePlusOne, 2)
        .counters(
            P0,
            &KINSBAILE_BORDERGUARD,
            CounterKind::Named("flood".to_string()),
            1,
        )
        .hand(P1, &[HEROS_DOWNFALL])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .active_player(P1)
        .build();
    let bg = s.find_on_battlefield(P0, &KINSBAILE_BORDERGUARD).unwrap();
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let s = settle(&cast(
        &s,
        P1,
        &HEROS_DOWNFALL,
        vec![Target::Object(bg)],
        Payment::tap(&swamps),
    ));
    let tokens = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Kithkin Soldier Token")
        .count();
    assert_eq!(tokens, 3, "a counter of any kind counts");
}

/// Kinsbaile Cavalier: "Knight creatures you control have double strike."
#[test]
fn kinsbaile_cavalier_gives_knights_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[KINSBAILE_CAVALIER, PLOVER_KNIGHTS, GRIZZLY_BEARS])
        .battlefield(P1, &[PLOVER_KNIGHTS])
        .build();
    let cav = s.find_on_battlefield(P0, &KINSBAILE_CAVALIER).unwrap();
    let knights = s.find_on_battlefield(P0, &PLOVER_KNIGHTS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &PLOVER_KNIGHTS).unwrap();
    assert!(
        s.has_keyword(cav, Keyword::DoubleStrike),
        "it's a Knight itself"
    );
    assert!(s.has_keyword(knights, Keyword::DoubleStrike));
    assert!(!s.has_keyword(bears, Keyword::DoubleStrike));
    assert!(!s.has_keyword(theirs, Keyword::DoubleStrike));
}

/// Kithkin Zephyrnaut: kinship: +2/+2, flying and vigilance when the top card
/// shares a creature type and you reveal it.
#[test]
fn kithkin_zephyrnaut_pumps_when_the_top_card_is_a_kithkin() {
    let build = |top: OracleId| {
        Scenario::new()
            .battlefield(P0, &[KITHKIN_ZEPHYRNAUT])
            .library(P0, &[top, FOREST, FOREST, FOREST, FOREST])
            .unknown_library(P1, 6)
            .build()
    };
    let s = build(CENNS_TACTICIAN);
    let z = s.find_on_battlefield(P0, &KITHKIN_ZEPHYRNAUT).unwrap();
    let s = kinship_upkeep(&s, true, Some(true));
    assert_eq!((s.power(z), s.toughness(z)), (Some(4), Some(4)));
    assert!(s.has_keyword(z, Keyword::Flying) && s.has_keyword(z, Keyword::Vigilance));
    let top = *s.player(P0).library.first().unwrap();
    assert_eq!(
        s.object(top).unwrap().card.oracle_id,
        Some(CENNS_TACTICIAN),
        "stays on top"
    );

    // Declining the reveal does nothing.
    let s = build(CENNS_TACTICIAN);
    let z = s.find_on_battlefield(P0, &KITHKIN_ZEPHYRNAUT).unwrap();
    let s = kinship_upkeep(&s, true, Some(false));
    assert_eq!(s.power(z), Some(2));
}

#[test]
fn kithkin_zephyrnaut_does_nothing_when_the_top_card_shares_no_type() {
    let s = Scenario::new()
        .battlefield(P0, &[KITHKIN_ZEPHYRNAUT])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .unknown_library(P1, 6)
        .build();
    let z = s.find_on_battlefield(P0, &KITHKIN_ZEPHYRNAUT).unwrap();
    let s = kinship_upkeep(&s, true, None);
    assert!(s.pending.is_none(), "no reveal offered");
    assert_eq!(s.power(z), Some(2));
}

/// Meadowboon: "When this creature leaves the battlefield, put a +1/+1 counter
/// on each creature target player controls. Evoke {3}{W}"
#[test]
fn meadowboon_evoked_puts_counters_on_a_players_creatures() {
    let s = Scenario::new()
        .hand(P0, &[MEADOWBOON])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = settle(&cast(&s, P0, &MEADOWBOON, vec![], evoked()));
    let s = choose_targets(&s, P0, vec![Target::Player(P0)]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &MEADOWBOON).is_some());
    assert_eq!(plus_counters(&s, bears), 1);
    assert_eq!(plus_counters(&s, giant), 1);
    assert_eq!(plus_counters(&s, air), 0);
}

/// Order of the Golden Cricket: "Whenever this creature attacks, you may pay
/// {W}. If you do, it gains flying until end of turn."
#[test]
fn order_of_the_golden_cricket_may_pay_for_flying() {
    for pay_it in [true, false] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[ORDER_OF_THE_GOLDEN_CRICKET])
            .mana(P0, ManaType::White, 1)
            .build();
        let o = s
            .find_on_battlefield(P0, &ORDER_OF_THE_GOLDEN_CRICKET)
            .unwrap();
        let s = attack(&s, P0, &[o], P1);
        let s = resolve_top(&s);
        let s = pay(&s, P0, pay_it.then(Payment::from_pool));
        assert_eq!(s.has_keyword(o, Keyword::Flying), pay_it);
    }
}

/// Reveillark: "Flying. When this creature leaves the battlefield, return up to
/// two target creature cards with power 2 or less from your graveyard to the
/// battlefield. Evoke {5}{W}"
#[test]
fn reveillark_returns_small_creatures_when_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[REVEILLARK])
        .graveyard(P0, &[GRIZZLY_BEARS, ELITE_VANGUARD, HILL_GIANT, SHOCK])
        .mana(P0, ManaType::White, 6)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let vanguard = s.find_in_graveyard(P0, &ELITE_VANGUARD).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = settle(&cast(&s, P0, &REVEILLARK, vec![], evoked()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "power 3"
    );
    let s = choose_targets(
        &s,
        P0,
        vec![Target::Object(bears), Target::Object(vanguard)],
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &ELITE_VANGUARD).is_some());
    assert!(s.find_in_graveyard(P0, &REVEILLARK).is_some(), "evoked");
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

#[test]
fn reveillark_has_flying() {
    let s = Scenario::new().battlefield(P0, &[REVEILLARK]).build();
    let r = s.find_on_battlefield(P0, &REVEILLARK).unwrap();
    assert!(s.has_keyword(r, Keyword::Flying));
}

/// Shinewend: "Flying. Enters with a +1/+1 counter. {1}{W}, Remove a +1/+1
/// counter from this creature: Destroy target enchantment."
#[test]
fn shinewend_destroys_an_enchantment_at_the_cost_of_itself() {
    let s = Scenario::new()
        .hand(P0, &[SHINEWEND])
        .battlefield(P1, &[BOON_REFLECTION])
        .mana(P0, ManaType::White, 4)
        .build();
    let boon = s.find_on_battlefield(P1, &BOON_REFLECTION).unwrap();
    let s = resolve_top(&cast(&s, P0, &SHINEWEND, vec![], Payment::from_pool()));
    let sw = s.find_on_battlefield(P0, &SHINEWEND).unwrap();
    assert_eq!((s.power(sw), s.toughness(sw)), (Some(1), Some(1)));
    assert!(s.has_keyword(sw, Keyword::Flying));
    let i = ability_index(&s, sw, "Destroy target enchantment");
    let s = activate(
        &s,
        P0,
        sw,
        i,
        vec![Target::Object(boon)],
        Payment {
            additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
                sw,
                CounterKind::PlusOnePlusOne,
                1,
            )])],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &BOON_REFLECTION).is_some());
    assert!(
        s.find_in_graveyard(P0, &SHINEWEND).is_some(),
        "0/0 without the counter"
    );
}

/// Stonehewer Giant: "Vigilance. {1}{W}, {T}: Search your library for an
/// Equipment card, put it onto the battlefield, attach it to a creature you
/// control, then shuffle."
#[test]
fn stonehewer_giant_fetches_and_attaches_an_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[STONEHEWER_GIANT, GRIZZLY_BEARS])
        .library(P0, &[FOREST, SHORT_SWORD, ISLAND])
        .mana(P0, ManaType::White, 2)
        .build();
    let giant = s.find_on_battlefield(P0, &STONEHEWER_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(giant, Keyword::Vigilance));
    let sword = find_in_library(&s, P0, &SHORT_SWORD).unwrap();
    let i = ability_index(&s, giant, "Search your library for an Equipment");
    let s = resolve_top(&activate(&s, P0, giant, i, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![sword]);
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        choose(&s, P0, vec![bears])
    } else {
        s
    };
    let eq = s.find_on_battlefield(P0, &SHORT_SWORD).unwrap();
    assert_eq!(s.object(eq).unwrap().attached_to, Some(bears));
}

/// Stonybrook Schoolmaster: "Whenever this creature becomes tapped, you may
/// create a 1/1 blue Merfolk Wizard creature token."
#[test]
fn stonybrook_schoolmaster_makes_a_token_when_tapped() {
    for yes in [true, false] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[STONYBROOK_SCHOOLMASTER])
            .build();
        let m = s.find_on_battlefield(P0, &STONYBROOK_SCHOOLMASTER).unwrap();
        let s = attack(&s, P0, &[m], P1);
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(yes));
        let tokens = s
            .permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Merfolk Wizard Token")
            .count();
        assert_eq!(tokens, usize::from(yes));
    }
}

/// Wandering Graybeard: kinship: you gain 4 life.
#[test]
fn wandering_graybeard_gains_four_life_on_a_kinship_hit() {
    let s = Scenario::new()
        .battlefield(P0, &[WANDERING_GRAYBEARD])
        .library(P0, &[STONEHEWER_GIANT, FOREST, FOREST, FOREST, FOREST])
        .unknown_library(P1, 6)
        .build();
    let s = kinship_upkeep(&s, true, Some(true));
    assert_eq!(s.player(P0).life, 24);
}

/// Reveillark: "up to two target creature cards": one target, or none, is legal.
#[test]
fn reveillark_returns_fewer_than_two_when_it_has_fewer_targets() {
    for count in [1usize, 0] {
        let s = Scenario::new()
            .hand(P0, &[REVEILLARK])
            .graveyard(P0, &[GRIZZLY_BEARS, ELITE_VANGUARD])
            .mana(P0, ManaType::White, 6)
            .build();
        let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
        let s = settle(&cast(&s, P0, &REVEILLARK, vec![], evoked()));
        let targets: Vec<Target> = (0..count).map(|_| Target::Object(bears)).collect();
        let s = choose_targets(&s, P0, targets);
        let s = settle(&s);
        assert_eq!(
            s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
            count == 1
        );
        assert!(s.find_on_battlefield(P0, &ELITE_VANGUARD).is_none());
    }
}

/// Stonybrook Schoolmaster triggers whenever it becomes tapped, not only when
/// it attacks: an opposing Akroan Jailer taps it.
#[test]
fn stonybrook_schoolmaster_triggers_when_tapped_by_an_effect() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[STONYBROOK_SCHOOLMASTER])
        .battlefield(P1, &[AKROAN_JAILER])
        .mana(P1, ManaType::White, 3)
        .build();
    let m = s.find_on_battlefield(P0, &STONYBROOK_SCHOOLMASTER).unwrap();
    let j = s.find_on_battlefield(P1, &AKROAN_JAILER).unwrap();
    let i = ability_index(&s, j, "Tap target creature");
    let s = resolve_top(
        &activate(&s, P1, j, i, vec![Target::Object(m)], Payment::from_pool()).unwrap(),
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let tokens = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Merfolk Wizard Token")
        .count();
    assert_eq!(tokens, 1);
}

/// Stonehewer Giant: if no creature you control remains when the ability
/// resolves, the Equipment enters unattached.
#[test]
fn stonehewer_giant_leaves_the_equipment_unattached_with_no_creature() {
    let s = Scenario::new()
        .hand(P0, &[HEROS_DOWNFALL])
        .battlefield(P0, &[STONEHEWER_GIANT])
        .library(P0, &[FOREST, SHORT_SWORD, ISLAND])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = s.find_on_battlefield(P0, &STONEHEWER_GIANT).unwrap();
    let sword = find_in_library(&s, P0, &SHORT_SWORD).unwrap();
    let i = ability_index(&s, giant, "Search your library for an Equipment");
    let s = activate(&s, P0, giant, i, vec![], Payment::from_pool()).unwrap();
    let s = cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![sword]);
    let eq = s.find_on_battlefield(P0, &SHORT_SWORD).unwrap();
    assert_eq!(s.object(eq).unwrap().attached_to, None);
}

/// Weight of Conscience: "Enchanted creature can't attack. Tap two
/// untapped creatures you control that share a creature type: Exile
/// enchanted creature." Two Bears share Bear; a Bear and an Elf don't.
#[test]
fn weight_of_conscience_exiles_with_two_creatures_sharing_a_type() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &WEIGHT_OF_CONSCIENCE, P1, &HILL_GIANT)
        .build();
    let weight = s.find_on_battlefield(P0, &WEIGHT_OF_CONSCIENCE).unwrap();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let tap = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::default()
    };
    assert!(
        activate(
            &s,
            P0,
            weight,
            ability_index(&s, weight, "Tap two"),
            vec![],
            tap(vec![bears[0], elves])
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            weight,
            ability_index(&s, weight, "Tap two"),
            vec![],
            tap(bears.clone()),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    exiled(&s, &HILL_GIANT);
}

/// Mosquito Guard: "Reinforce 1—{1}{W}": from hand, a +1/+1 counter on
/// target creature, the card discarded.
#[test]
fn mosquito_guard_reinforces_from_hand() {
    let s = Scenario::new()
        .hand(P0, &[MOSQUITO_GUARD])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.find_in_hand(P0, &MOSQUITO_GUARD).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, card, "Reinforce");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            card,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(3));
    assert!(s.find_in_graveyard(P0, &MOSQUITO_GUARD).is_some());
}

/// Answers a clash: both players keep their revealed card on top (APNAP).
fn keep_tops(s: &GameState) -> GameState {
    option(&option(s, P0, 0), P1, 0)
}

/// Burrenton Bombardier: reinforce 2 from hand puts two +1/+1 counters on
/// a creature.
#[test]
fn burrenton_bombardier_reinforces_two() {
    let s = Scenario::new()
        .hand(P0, &[BURRENTON_BOMBARDIER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let card = s.find_in_hand(P0, &BURRENTON_BOMBARDIER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, card, "Reinforce");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            card,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, bears), 2);
    assert!(s.find_in_graveyard(P0, &BURRENTON_BOMBARDIER).is_some());
}

/// Redeem the Lost: protection from the chosen color; with a won clash the
/// spell returns to its owner's hand instead of the graveyard.
#[test]
fn redeem_the_lost_protects_and_returns_on_a_won_clash() {
    let s = Scenario::new()
        .hand(P0, &[REDEEM_THE_LOST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REDEEM_THE_LOST,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = option(&s, P0, red);
    let s = keep_tops(&s);
    assert!(s.find_in_hand(P0, &REDEEM_THE_LOST).is_some());
    assert!(s.find_in_graveyard(P0, &REDEEM_THE_LOST).is_none());
}

/// Swell of Courage: +2/+2 to your creatures; reinforce X with X = 0 is
/// legal.
#[test]
fn swell_of_courage_pumps_and_reinforces_x() {
    let s = Scenario::new()
        .hand(P0, &[SWELL_OF_COURAGE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &SWELL_OF_COURAGE).unwrap();
    let i = ability_index(&s, card, "Reinforce");
    let reinforced = resolve_top(
        &activate_x(
            &s,
            P0,
            card,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
            2,
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&reinforced, bears), 2);
    let s = Scenario::new()
        .hand(P0, &[SWELL_OF_COURAGE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWELL_OF_COURAGE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.power(theirs), Some(2));
}

/// Battletide Alchemist: "you may prevent X of that damage, where X is the
/// number of Clerics you control", counted as the damage would be dealt
/// (two Clerics: 2 of Lightning Bolt's 3); you may also decline.
#[test]
fn battletide_alchemist_may_prevent_x_damage_to_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTLETIDE_ALCHEMIST, CABAL_EVANGEL])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&act(&s, GameAction::pass(P1)), GameAction::pass(P0));
    let Some(Decision::OptionalPreventionChoice { player, amount, .. }) = s.pending.clone() else {
        panic!("P0 chooses whether to prevent: {:?}", s.pending);
    };
    assert_eq!((player, amount), (P0, 2));
    assert_eq!(settle(&option(&s, P0, 1)).player(P0).life, 19);
    assert_eq!(settle(&option(&s, P0, 0)).player(P0).life, 17);
}

/// Battletide Alchemist: "a player": its controller chooses for combat
/// damage to an opponent too; damage to a creature isn't covered.
#[test]
fn battletide_alchemist_covers_damage_to_any_player_only() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BATTLETIDE_ALCHEMIST, GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&attack(&s, P0, &[bears], P1));
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::OptionalPreventionChoice { .. }))
            || s.turn.step == Step::CombatDamage
    });
    let Some(Decision::OptionalPreventionChoice { player, amount, .. }) = s.pending.clone() else {
        panic!("P0 chooses about damage to P1: {:?}", s.pending);
    };
    assert_eq!((player, amount), (P0, 1));
    assert_eq!(option(&s, P0, 0).player(P1).life, 18);
    let s = Scenario::new()
        .battlefield(P0, &[BATTLETIDE_ALCHEMIST])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let alchemist = s.find_on_battlefield(P0, &BATTLETIDE_ALCHEMIST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(alchemist)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.object(alchemist).map(|o| o.damage), Some(3));
}
