//! Behaviour tests for the white Apocalypse (APC) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Pays from the pool, kicked with the kickers at these positions.
fn costs_kick(kickers: &[usize]) -> Payment {
    Payment {
        additional: kickers
            .iter()
            .map(|i| AdditionalCost::KickerAt(*i))
            .collect(),
        ..Payment::from_pool()
    }
}

fn costs_pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    let c = s.characteristics(id).unwrap();
    (c.power.unwrap(), c.toughness.unwrap())
}

/// Degavolver: {1}{B} two counters and "Pay 3 life: Regenerate this
/// creature.", {R} one and first strike. A copy of it isn't kicked.
#[test]
fn costs_degavolver_kickers() {
    let enter = |kickers: &[usize]| {
        let s = Scenario::new()
            .hand(P0, &[DEGAVOLVER, CLONE, LIGHTNING_BOLT])
            .mana(P0, ManaType::White, 3)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .build();
        let s = resolve_top(&cast(&s, P0, &DEGAVOLVER, vec![], costs_kick(kickers)));
        let id = s.find_on_battlefield(P0, &DEGAVOLVER).unwrap();
        (s, id)
    };
    let size = |(s, id): &(GameState, ObjectId)| {
        (costs_pt(s, *id).0, s.has_keyword(*id, Keyword::FirstStrike))
    };
    assert_eq!(size(&enter(&[])), (1, false));
    assert_eq!(size(&enter(&[1])), (2, true));
    assert_eq!(size(&enter(&[0, 1])), (4, true));
    let (s, id) = enter(&[0]);
    assert_eq!(size(&(s.clone(), id)), (3, false));
    let i = ability_index(&s, id, "Pay 3 life");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 17);
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(id)],
        Payment::from_pool(),
    );
    let bolted = resolve_top(&bolt);
    assert!(bolted.object(id).unwrap().tapped, "regenerated");
    // Clone enters as a 1/1 with neither.
    let s = Scenario::new().mana(P0, ManaType::Blue, 4).add_to(&s);
    let s = resolve_top(&cast(&s, P0, &CLONE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![id]);
    let clone = *s.battlefield.last().unwrap();
    assert_ne!(clone, id);
    assert_eq!(costs_pt(&s, clone), (1, 1));
}

/// False Dawn: until end of turn, colored mana is added white, and white
/// mana is spent as any color; you draw a card. Next turn it's over.
#[test]
fn costs_false_dawn_turns_mana_white() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[FALSE_DAWN, BEAR_CUB])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&cast(&s, P0, &FALSE_DAWN, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), hand);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let floating = act(&s, GameAction::activate(P0, forest, 0).build());
    assert_eq!(floating.player(P0).mana_pool.get(ManaType::White), 1);
    let forests: Vec<ObjectId> = s.battlefield.clone();
    let s2 = cast(&s, P0, &BEAR_CUB, vec![], Payment::tap(&forests));
    assert_eq!(s2.stack.len(), 1);
    let later = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let later = act(&later, GameAction::activate(P0, forest, 0).build());
    assert_eq!(later.player(P0).mana_pool.get(ManaType::Green), 1);
}

fn on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

#[test]
fn flagbearers_must_be_targeted_by_opponents() {
    let s = Scenario::new()
        .battlefield(P1, &[STANDARD_BEARER, COALITION_HONOR_GUARD, HILL_GIANT])
        .battlefield(P0, &[PRODIGAL_SORCERER])
        .hand(P0, &[SHOCK])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let [bearer, guard, giant] =
        [STANDARD_BEARER, COALITION_HONOR_GUARD, HILL_GIANT].map(|c| on_battlefield(&s, P1, &c));
    let shock = |s: &GameState, p, t| try_cast(s, p, &SHOCK, vec![t], Payment::from_pool());
    assert!(shock(&s, P0, Target::Object(giant)).is_err());
    assert!(shock(&s, P0, Target::Player(P1)).is_err());
    assert!(shock(&s, P0, Target::Object(bearer)).is_ok());
    assert!(shock(&s, P0, Target::Object(guard)).is_ok());
    let tim = on_battlefield(&s, P0, &PRODIGAL_SORCERER);
    let i = ability_index(&s, tim, "1 damage");
    let ping = |t| activate(&s, P0, tim, i, vec![t], Payment::default());
    assert!(ping(Target::Player(P1)).is_err());
    assert!(ping(Target::Object(guard)).is_ok());
    // Their controller chooses freely.
    let s = act(&s, GameAction::pass(P0));
    assert!(shock(&s, P1, Target::Object(giant)).is_ok());
}

#[test]
fn coalition_flag_makes_your_creature_a_flagbearer() {
    let s = Scenario::new()
        .hand(P0, &[COALITION_FLAG])
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::White, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let flag = |t| {
        let t = vec![Target::Object(t)];
        try_cast(&s, P0, &COALITION_FLAG, t, Payment::from_pool())
    };
    assert!(flag(on_battlefield(&s, P1, &AIR_ELEMENTAL)).is_err());
    let giant = on_battlefield(&s, P0, &HILL_GIANT);
    let after = resolve_top(&flag(giant).unwrap());
    let chars = after.characteristics(giant).unwrap();
    assert!(chars.has_subtype("Flagbearer") && !chars.has_subtype("Giant"));
    let after = act(&after, GameAction::pass(P0));
    let shock = |t| try_cast(&after, P1, &SHOCK, vec![t], Payment::from_pool());
    assert!(shock(Target::Object(on_battlefield(&after, P0, &GRIZZLY_BEARS))).is_err());
    assert!(shock(Target::Object(giant)).is_ok());
}

#[test]
fn haunted_angel_dies_into_an_opponents_angel() {
    let s = Scenario::new()
        .battlefield(P0, &[HAUNTED_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let t = vec![Target::Object(on_battlefield(&s, P0, &HAUNTED_ANGEL))];
    let s = resolve_stack(&cast(&s, P0, &LIGHTNING_BOLT, t, Payment::from_pool()));
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert!(s.find_on_battlefield_named(P0, "Angel Token").is_none());
    let angel = s.find_on_battlefield_named(P1, "Angel Token").unwrap();
    let chars = s.characteristics(angel).unwrap();
    assert_eq!(chars.colors, [Color::Black]);
    assert!(chars.has_printed_keyword(Keyword::Flying));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(3), Some(3)));
}

fn cards_15_white_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn cards_15_white_use(
    s: &GameState,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, source, fragment);
    activate(s, P0, source, i, targets, Payment::from_pool())
}

fn cards_15_white_upkeep(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    })
}

#[test]
fn angelfire_crusader_pumps_its_power_with_red_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGELFIRE_CRUSADER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let id = cards_15_white_on(&s, P0, &ANGELFIRE_CRUSADER);
    let s = resolve_top(&cards_15_white_use(&s, id, "+1/+0", vec![]).unwrap());
    let s = resolve_top(&cards_15_white_use(&s, id, "+1/+0", vec![]).unwrap());
    assert_eq!(s.power(id), Some(4));
    assert_eq!(s.toughness(id), Some(3));
    assert!(cards_15_white_use(&s, id, "+1/+0", vec![]).is_err());
}

#[test]
fn dega_disciple_shrinks_or_grows_power() {
    for (fragment, mana, power) in [("-2/-0", ManaType::Black, 1), ("+2/+0", ManaType::Red, 5)] {
        let s = Scenario::new()
            .battlefield(P0, &[DEGA_DISCIPLE, HILL_GIANT])
            .mana(P0, mana, 1)
            .build();
        let disciple = cards_15_white_on(&s, P0, &DEGA_DISCIPLE);
        let giant = cards_15_white_on(&s, P0, &HILL_GIANT);
        let s = cards_15_white_use(&s, disciple, fragment, vec![Target::Object(giant)]).unwrap();
        let s = resolve_top(&s);
        assert_eq!(s.power(giant), Some(power));
        assert_eq!(s.toughness(giant), Some(3));
        assert!(s.object(disciple).unwrap().tapped);
    }
}

#[test]
fn dega_sanctuary_gains_two_or_four_life() {
    let life = |mine: &[OracleId]| {
        let mut all = vec![DEGA_SANCTUARY];
        all.extend_from_slice(mine);
        let s = Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &all)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        resolve_stack(&cards_15_white_upkeep(&s)).player(P0).life
    };
    assert_eq!(life(&[]), 20);
    assert_eq!(life(&[GRIZZLY_BEARS]), 20);
    assert_eq!(life(&[SCATHE_ZOMBIES]), 22);
    assert_eq!(life(&[GOBLIN_PIKER]), 22);
    assert_eq!(life(&[SCATHE_ZOMBIES, GOBLIN_PIKER]), 24);
}

#[test]
fn diversionary_tactics_taps_two_creatures_to_tap_a_third() {
    let s = Scenario::new()
        .battlefield(P0, &[DIVERSIONARY_TACTICS, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GOBLIN_PIKER])
        .build();
    let tactics = cards_15_white_on(&s, P0, &DIVERSIONARY_TACTICS);
    let bears = cards_15_white_on(&s, P0, &GRIZZLY_BEARS);
    let giant = cards_15_white_on(&s, P0, &HILL_GIANT);
    let piker = cards_15_white_on(&s, P1, &GOBLIN_PIKER);
    let i = ability_index(&s, tactics, "Tap two");
    let pay = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::default()
    };
    let target = vec![Target::Object(piker)];
    assert!(activate(&s, P0, tactics, i, target.clone(), pay(vec![bears])).is_err());
    assert!(activate(&s, P0, tactics, i, target.clone(), pay(vec![bears, piker])).is_err());
    let done = activate(&s, P0, tactics, i, target.clone(), pay(vec![bears, giant])).unwrap();
    let done = resolve_top(&done);
    assert!(done.object(piker).unwrap().tapped);
    assert!(done.object(bears).unwrap().tapped && done.object(giant).unwrap().tapped);
    // Tapped creatures can't pay again.
    assert!(activate(&done, P0, tactics, i, target, pay(vec![bears, giant])).is_err());
}

#[test]
fn divine_light_protects_your_creatures_including_later_ones() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GOBLIN_PIKER])
        .hand(P0, &[DIVINE_LIGHT, SAVANNAH_LIONS, PYROCLASM])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &DIVINE_LIGHT, vec![], Payment::from_pool()));
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let s = resolve_top(&cast(&s, P0, &PYROCLASM, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P1, &GOBLIN_PIKER).is_none());
}

#[test]
fn enlistment_officer_takes_the_soldiers_and_bottoms_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[ENLISTMENT_OFFICER])
        .library(
            P0,
            &[
                GLORY_SEEKER,
                GRIZZLY_BEARS,
                GLORY_SEEKER,
                HILL_GIANT,
                FOREST,
            ],
        )
        .mana(P0, ManaType::White, 4)
        .build();
    let s = cast(&s, P0, &ENLISTMENT_OFFICER, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let rest: Vec<ObjectId> = [GRIZZLY_BEARS, HILL_GIANT]
        .iter()
        .map(|c| find_in_library(&s, P0, c).unwrap())
        .collect();
    let s = choose(&s, P0, rest);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.oracle_id,
        Some(FOREST)
    );
}

#[test]
fn gerrard_capashen_gains_life_for_the_opponents_hand() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[GERRARD_CAPASHEN])
        .hand(P1, &[FOREST, FOREST, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = cards_15_white_upkeep(&s);
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        _ => s,
    };
    assert_eq!(resolve_stack(&s).player(P0).life, 23);
}

#[test]
fn gerrard_capashen_taps_only_while_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GERRARD_CAPASHEN])
        .battlefield(P1, &[GOBLIN_PIKER])
        .mana(P0, ManaType::White, 4)
        .build();
    let gerrard = cards_15_white_on(&s, P0, &GERRARD_CAPASHEN);
    let piker = cards_15_white_on(&s, P1, &GOBLIN_PIKER);
    let target = vec![Target::Object(piker)];
    assert!(cards_15_white_use(&s, gerrard, "Activate only", target.clone()).is_err());
    let s = attack(&s, P0, &[gerrard], P1);
    let s = resolve_top(&cards_15_white_use(&s, gerrard, "Activate only", target).unwrap());
    assert!(s.object(piker).unwrap().tapped);
}

#[test]
fn helionaut_filters_mana_into_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[HELIONAUT])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let id = cards_15_white_on(&s, P0, &HELIONAUT);
    let i = s
        .abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate_for_mana(&s, P0, id, i, Payment::from_pool(), ManaType::Green).unwrap();
    assert!(s.object(id).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

#[test]
fn manacles_of_decay_stops_attacks_shrinks_and_stops_blocks() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MANACLES_OF_DECAY])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = cards_15_white_on(&s, P0, &GRIZZLY_BEARS);
    let giant = cards_15_white_on(&s, P1, &HILL_GIANT);
    let enchant = |host: ObjectId| {
        resolve_top(&cast(
            &s,
            P0,
            &MANACLES_OF_DECAY,
            vec![Target::Object(host)],
            Payment::from_pool(),
        ))
    };
    // Can't attack.
    let mine = enchant(bears);
    let mine = advance_until(&mine, |s| s.turn.step == Step::DeclareAttackers);
    let attacks = vec![AttackDeclaration {
        attacker: bears,
        target: AttackTarget::Player(P1),
    }];
    let declare = GameAction::declare_attackers(P0, attacks).build();
    assert!(apply(&mine, declare, &ApplyFlags::NONE).is_err());

    // -1/-1 and can't block.
    let theirs = enchant(giant);
    let aura = cards_15_white_on(&theirs, P0, &MANACLES_OF_DECAY);
    let shrunk = resolve_top(&cards_15_white_use(&theirs, aura, "-1/-1", vec![]).unwrap());
    assert_eq!(shrunk.power(giant), Some(2));
    assert_eq!(shrunk.toughness(giant), Some(2));
    let stuck = resolve_top(&cards_15_white_use(&shrunk, aura, "can't block", vec![]).unwrap());
    let stuck = advance_until(&stuck, |s| s.turn.step == Step::DeclareAttackers);
    let stuck = attack(&stuck, P0, &[bears], P1);
    let stuck = advance_until(&stuck, |s| s.turn.step == Step::DeclareBlockers);
    let blocks = vec![BlockDeclaration {
        blocker: giant,
        attacker: bears,
    }];
    let block = GameAction::declare_blockers(P1, blocks).build();
    assert!(apply(&stuck, block, &ApplyFlags::NONE).is_err());
}

#[test]
fn shield_of_duty_and_reason_gives_protection_from_green_and_blue() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(
            P0,
            &[
                SHIELD_OF_DUTY_AND_REASON,
                GIANT_GROWTH,
                UNSUMMON,
                LIGHTNING_BOLT,
            ],
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = cards_15_white_on(&s, P0, &GRIZZLY_BEARS);
    let on = vec![Target::Object(bears)];
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHIELD_OF_DUTY_AND_REASON,
        on.clone(),
        Payment::from_pool(),
    ));
    assert!(try_cast(&s, P0, &GIANT_GROWTH, on.clone(), Payment::from_pool()).is_err());
    assert!(try_cast(&s, P0, &UNSUMMON, on.clone(), Payment::from_pool()).is_err());
    assert!(try_cast(&s, P0, &LIGHTNING_BOLT, on, Payment::from_pool()).is_ok());
}

#[test]
fn spectral_lynx_has_protection_from_green_and_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[SPECTRAL_LYNX])
        .hand(P0, &[GIANT_GROWTH, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let lynx = cards_15_white_on(&s, P0, &SPECTRAL_LYNX);
    let on = vec![Target::Object(lynx)];
    assert!(try_cast(&s, P0, &GIANT_GROWTH, on.clone(), Payment::from_pool()).is_err());
    // Activated while nothing threatens it: the shield waits.
    let s = resolve_top(&cards_15_white_use(&s, lynx, "Regenerate", vec![]).unwrap());
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, on, Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &SPECTRAL_LYNX).is_some());
    assert!(s.object(lynx).unwrap().tapped);
}

fn white_cast_one(s: &GameState, p: PlayerId, card: &OracleId, t: Vec<Target>) -> GameState {
    resolve_top(&cast(s, p, card, t, Payment::from_pool()))
}

/// A spell's mana and a triggered ability's become white, colorless stays.
#[test]
fn false_dawn_changes_spells_and_triggers_but_not_colorless_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[CITY_OF_BRASS, SOL_RING, FOREST])
        .battlefield(P1, &[FOREST])
        .attached(P0, &WILD_GROWTH, P0, &FOREST)
        .hand(P0, &[FALSE_DAWN, DARK_RITUAL])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 3)
        .build();
    let s = white_cast_one(&s, P0, &FALSE_DAWN, vec![]);
    let pool = |s: &GameState, m| s.player(P0).mana_pool.get(m);
    let s = white_cast_one(&s, P0, &DARK_RITUAL, vec![]);
    assert_eq!(
        (pool(&s, ManaType::White), pool(&s, ManaType::Black)),
        (3, 0)
    );
    let ring = on_battlefield(&s, P0, &SOL_RING);
    let s = act(&s, GameAction::activate(P0, ring, 0).build());
    assert_eq!(pool(&s, ManaType::Colorless), 2);
    let forest = on_battlefield(&s, P0, &FOREST);
    let s = act(&s, GameAction::activate(P0, forest, 0).build());
    assert_eq!(
        (pool(&s, ManaType::White), pool(&s, ManaType::Green)),
        (5, 0)
    );
}
