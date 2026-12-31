//! Behaviour tests for the black Ice Age (ICE) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Soul Burn: X is black and/or red mana; the life is the damage dealt, up
/// to the {B} spent on X, the target's life or the creature's toughness.
#[test]
fn costs_soul_burn_gains_by_black_spent_on_x() {
    let run = |black: u32, red: u32, x: u32, bear: bool, life: i32| {
        let s = Scenario::new()
            .life(P1, life)
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[SOUL_BURN])
            .mana(P0, ManaType::Black, black)
            .mana(P0, ManaType::Red, red)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let target = if bear {
            Target::Object(s.find_on_battlefield(P1, &BEAR_CUB).unwrap())
        } else {
            Target::Player(P1)
        };
        let card = s.find_in_hand(P0, &SOUL_BURN).unwrap();
        let action = GameAction::cast(P0, card)
            .targets(vec![target])
            .x(x)
            .payment(Payment::from_pool())
            .build();
        apply(&s, action, &ApplyFlags::NONE).map(|s| {
            let s = resolve_top(&s);
            (s.player(P0).life, s.player(P1).life)
        })
    };
    // {B}, and X = 4 from {B}{B}{R}{R}.
    assert_eq!(run(3, 2, 4, false, 20), Ok((22, 16)));
    assert_eq!(run(1, 3, 3, false, 20), Ok((20, 17)));
    // X = 5 can't take colorless mana.
    assert!(run(3, 2, 5, false, 20).is_err());
    // A creature's toughness, a player's life.
    assert_eq!(run(6, 0, 5, true, 20), Ok((22, 20)));
    assert_eq!(run(6, 0, 5, false, 3), Ok((23, -2)));
}

/// Soul Burn at a planeswalker: no more life than its loyalty before the
/// damage.
#[test]
fn soul_burn_is_capped_by_a_planeswalkers_loyalty() {
    let s = Scenario::new()
        .battlefield(P1, &[JACE_BELEREN])
        .hand(P0, &[SOUL_BURN])
        .mana(P0, ManaType::Black, 8)
        .build();
    let jace = s.find_on_battlefield(P1, &JACE_BELEREN).unwrap();
    let card = s.find_in_hand(P0, &SOUL_BURN).unwrap();
    let burn = GameAction::cast(P0, card)
        .targets(vec![Target::Object(jace)])
        .x(5)
        .payment(Payment::from_pool())
        .build();
    let s = resolve_top(&act(&s, burn));
    assert!(s.object(jace).is_none());
    assert_eq!(s.player(P0).life, 23);
}

fn reanimate(s: &GameState, aura: &OracleId, card: ObjectId) -> GameState {
    let s = resolve_top(&cast(
        s,
        P0,
        aura,
        vec![Target::Object(card)],
        Payment::from_pool(),
    ));
    let id = s.find_on_battlefield(P0, aura).unwrap();
    assert_eq!(
        s.object(id).unwrap().attached_to,
        Some(card),
        "it enchants the card"
    );
    resolve_stack(&s)
}

#[test]
fn dance_of_the_dead_returns_it_tapped_and_untaps_for_mana() {
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB])
        .hand(P0, &[DANCE_OF_THE_DEAD])
        .mana(P0, ManaType::Black, 2)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let card = s.player(P0).graveyard[0];
    let s = reanimate(&s, &DANCE_OF_THE_DEAD, card);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.object(bear).unwrap().tapped);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(s.object(bear).unwrap().tapped, "it doesn't untap");
    let s = Scenario::new().mana(P0, ManaType::Black, 2).add_to(&s);
    let s = pay(&resolve_top(&s), P0, Some(Payment::from_pool()));
    assert!(!s.object(bear).unwrap().tapped);
}

#[test]
fn soul_burn_x_is_paid_with_the_colors_chosen() {
    // Rule 601.2h: {B}{B}{B}{R}{R} for {X}{2}{B}, X = 2.
    let run = |colors: &[Color]| {
        let s = Scenario::new()
            .hand(P0, &[SOUL_BURN])
            .mana(P0, ManaType::Black, 3)
            .mana(P0, ManaType::Red, 2)
            .build();
        let card = s.find_in_hand(P0, &SOUL_BURN).unwrap();
        let action = GameAction::cast(P0, card)
            .targets(vec![Target::Player(P1)])
            .x(2)
            .payment(Payment {
                x_colors: colors.to_vec(),
                ..Payment::from_pool()
            })
            .build();
        apply(&s, action, &ApplyFlags::NONE).map(|s| resolve_top(&s).player(P0).life)
    };
    assert_eq!(run(&[]), Ok(22));
    assert_eq!(run(&[Color::Black, Color::Black]), Ok(22));
    assert_eq!(run(&[Color::Black, Color::Red]), Ok(21));
    assert_eq!(run(&[Color::Red, Color::Red]), Ok(20));
    assert!(run(&[Color::Red]).is_err());
    assert!(run(&[Color::Red, Color::Green]).is_err());
    let s = Scenario::new().hand(P0, &[SOUL_BURN]).build();
    let card = s.find_in_hand(P0, &SOUL_BURN).unwrap();
    let info = queries::cast_info(&s, card, false).unwrap();
    assert_eq!(info.x_colors, vec![Color::Black, Color::Red]);
}

/// `player`'s permanent of this card.
fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} isn't {player}'s"))
}

/// Activates the ability with this text, paying from the pool.
fn activated(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    text: &str,
    targets: &[ObjectId],
    additional: Vec<AdditionalCost>,
) -> Result<GameState, InvalidAction> {
    let payment = Payment {
        additional,
        ..Payment::from_pool()
    };
    let targets = targets.iter().map(|t| Target::Object(*t)).collect();
    activate(
        s,
        player,
        source,
        ability_index(s, source, text),
        targets,
        payment,
    )
}

/// The next upkeep, with something on the stack or a target to choose.
fn next_upkeep(s: &GameState) -> GameState {
    let turn = s.turn.number;
    advance_until(s, |s| {
        s.turn.number > turn
            && s.turn.step == Step::Upkeep
            && (s.pending.is_some() || !s.stack.is_empty())
    })
}

fn size(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

/// Brine Shaman: a creature each time; the blue half counters only
/// creature spells.
#[test]
fn brine_shaman_spends_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BRINE_SHAMAN, GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, RAGING_GOBLIN])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let shaman = on(&s, P0, &BRINE_SHAMAN);
    let (bears, giant) = (on(&s, P0, &GRIZZLY_BEARS), on(&s, P0, &HILL_GIANT));
    let food = || vec![AdditionalCost::Sacrifice(bears)];
    let s2 = activated(&s, P0, shaman, "+2/+2", &[giant], food()).unwrap();
    assert_eq!(size(&resolve_top(&s2), giant), (5, 5));
    let red = || Payment::from_pool().with_pool(vec![0]);
    let at = vec![Target::Player(P1)];
    let bolt = cast(&s, P0, &LIGHTNING_BOLT, at, red());
    let spell = spell_at(&bolt, 0);
    assert!(activated(&bolt, P0, shaman, "Counter", &[spell], food()).is_err());
    let goblin = cast(&s, P0, &RAGING_GOBLIN, vec![], red());
    let spell = spell_at(&goblin, 0);
    let s = resolve_top(&activated(&goblin, P0, shaman, "Counter", &[spell], food()).unwrap());
    assert!(s.stack.is_empty() && s.find_in_graveyard(P0, &RAGING_GOBLIN).is_some());
}

/// Burnt Offering: the sacrificed creature's mana value, {B} and {R} as you
/// like.
#[test]
fn burnt_offering_burns_a_creature_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[BURNT_OFFERING])
        .mana(P0, ManaType::Black, 1)
        .build();
    let pay = |additional| Payment {
        additional,
        ..Payment::from_pool()
    };
    assert!(try_cast(&s, P0, &BURNT_OFFERING, vec![], pay(vec![])).is_err());
    let giant = vec![AdditionalCost::Sacrifice(on(&s, P0, &HILL_GIANT))];
    let mut s = resolve_top(&cast(&s, P0, &BURNT_OFFERING, vec![], pay(giant)));
    while s.pending.is_some() {
        s = option(&s, P0, 1);
    }
    let pool = &s.player(P0).mana_pool;
    assert_eq!(pool.total(), 4);
    assert_eq!(pool.get(ManaType::Black) + pool.get(ManaType::Red), 4);
}

/// Demonic Consultation: six cards exiled unseen, then up to the named card.
#[test]
fn demonic_consultation_digs_for_the_named_card() {
    let six = [ISLAND, ISLAND, SWAMP, ISLAND, ISLAND, ISLAND];
    let rest = [FOREST, PLAINS, SWAMP, MOUNTAIN];
    let s = Scenario::new()
        .library(P0, &six)
        .library(P0, &rest)
        .hand(P0, &[DEMONIC_CONSULTATION])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEMONIC_CONSULTATION,
        vec![],
        Payment::from_pool(),
    ));
    let found = name(&s, P0, "Swamp");
    assert!(found.find_in_hand(P0, &SWAMP).is_some());
    assert_eq!(found.player(P0).library.len(), 1);
    assert_eq!(exiled_owned_by(&found, P0).len(), 8);
    let missed = name(&s, P0, "Opt");
    assert!(missed.player(P0).hand.is_empty() && missed.player(P0).library.is_empty());
}

/// Gangrenous Zombies: 2 damage instead of 1 with a snow Swamp, judged as
/// it resolves.
#[test]
fn gangrenous_zombies_rot_harder_over_a_snow_swamp() {
    for (land, dealt) in [(SWAMP, 1), (SNOW_COVERED_SWAMP, 2)] {
        let s = Scenario::new()
            .battlefield(P0, &[GANGRENOUS_ZOMBIES, land])
            .battlefield(P1, &[HILL_GIANT])
            .build();
        let zombies = on(&s, P0, &GANGRENOUS_ZOMBIES);
        let s = resolve_top(&activated(&s, P0, zombies, "each creature", &[], vec![]).unwrap());
        assert_eq!(
            (s.player(P0).life, s.player(P1).life),
            (20 - dealt, 20 - dealt)
        );
        let giant = s.object(on(&s, P1, &HILL_GIANT)).unwrap();
        assert_eq!(giant.damage as i32, dealt);
    }
}

/// Gaze of Pain: each unblocked attacker of yours may hit a creature in
/// place of its combat damage.
#[test]
fn gaze_of_pain_turns_unblocked_attackers_on_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .hand(P0, &[GAZE_OF_PAIN])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GAZE_OF_PAIN, vec![], Payment::from_pool()));
    let (giant, air) = (on(&s, P0, &HILL_GIANT), on(&s, P1, &AIR_ELEMENTAL));
    let s = attack(&to_declare_attackers(&s), P0, &[giant], P1);
    let s = advance_until(&to_declare_blockers(&s), |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(air)]));
    for (yes, life, damage) in [(1, 20, 3), (0, 17, 0)] {
        let s = option(&s, P0, yes);
        assert_eq!(s.object(air).unwrap().damage, damage);
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        assert_eq!(s.player(P1).life, life);
    }
}

/// Icequake: 1 damage to the controller of a snow land, though it's gone.
#[test]
fn icequake_hurts_the_controller_of_a_snow_land() {
    for (land, life) in [(SNOW_COVERED_FOREST, 19), (FOREST, 20)] {
        let s = Scenario::new()
            .battlefield(P1, std::slice::from_ref(&land))
            .hand(P0, &[ICEQUAKE])
            .mana(P0, ManaType::Black, 3)
            .build();
        let at = vec![Target::Object(on(&s, P1, &land))];
        let s = resolve_top(&cast(&s, P0, &ICEQUAKE, at, Payment::from_pool()));
        assert!(s.find_in_graveyard(P1, &land).is_some());
        assert_eq!(s.player(P1).life, life);
    }
}

/// Infernal Darkness: every land makes {B} instead, as much as it would.
#[test]
fn infernal_darkness_blackens_every_land() {
    let s = Scenario::new()
        .battlefield(P1, &[INFERNAL_DARKNESS])
        .battlefield(P0, &[FOREST, SOLDEVI_EXCAVATIONS])
        .build();
    for (land, i, n) in [(FOREST, 0, 1), (SOLDEVI_EXCAVATIONS, 1, 2)] {
        let id = on(&s, P0, &land);
        let s = activate(&s, P0, id, i, vec![], Payment::default()).unwrap();
        assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), n);
        assert_eq!(s.player(P0).mana_pool.total(), n);
    }
}

/// Krovikan Elementalist: your creature flies, and is sacrificed at the
/// next end step.
#[test]
fn krovikan_elementalist_burns_out_its_flyer() {
    let s = Scenario::new()
        .battlefield(P0, &[KROVIKAN_ELEMENTALIST, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let elementalist = on(&s, P0, &KROVIKAN_ELEMENTALIST);
    let fly = |target| activated(&s, P0, elementalist, "gains flying", &[target], vec![]);
    assert!(fly(on(&s, P1, &GRIZZLY_BEARS)).is_err());
    let s = resolve_top(&fly(on(&s, P0, &HILL_GIANT)).unwrap());
    assert!(s.has_keyword(on(&s, P0, &HILL_GIANT), Keyword::Flying));
    let s = through_end_step(&s);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

/// Legions of Lim-Dûl: unblockable over a snow Swamp, not over a plain one.
#[test]
fn legions_of_lim_dul_walk_over_snow_swamps() {
    for (land, blocked) in [
        (SNOW_COVERED_SWAMP, false),
        (SWAMP, true),
        (SNOW_COVERED_FOREST, true),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[LEGIONS_OF_LIM_DUL])
            .battlefield(P1, &[GRIZZLY_BEARS, land])
            .step(Step::DeclareAttackers)
            .build();
        let legions = on(&s, P0, &LEGIONS_OF_LIM_DUL);
        let s = to_declare_blockers(&attack(&s, P0, &[legions], P1));
        let bears = on(&s, P1, &GRIZZLY_BEARS);
        assert_eq!(
            try_declare_blocks(&s, P1, &[(bears, legions)]).is_ok(),
            blocked
        );
    }
}

/// Leshrac's Sigil: an opponent's green spell; {B}{B} for a card you choose
/// from their hand.
#[test]
fn leshracs_sigil_discards_the_card_you_choose() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LESHRACS_SIGIL, SWAMP, SWAMP])
        .hand(P1, &[GRIZZLY_BEARS, FOREST, ISLAND, LIGHTNING_BOLT])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let swamps = Payment::tap(&s.find_all_on_battlefield(P0, &SWAMP));
    let declined = pay(&s, P0, None);
    assert!(declined.pending.is_none());
    let s = pay(&s, P0, Some(swamps));
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Lim-Dûl's Cohort: the creature in combat with it can't be regenerated,
/// not the Cohort.
#[test]
fn lim_duls_cohort_stops_regeneration_of_its_opponent() {
    for cohort_attacks in [true, false] {
        let (mine, theirs) = match cohort_attacks {
            true => (LIM_DULS_COHORT, DRUDGE_SKELETONS),
            false => (DRUDGE_SKELETONS, LIM_DULS_COHORT),
        };
        let s = Scenario::new()
            .battlefield(P0, &[mine.clone(), SWAMP])
            .battlefield(P1, &[theirs.clone(), SWAMP])
            .step(Step::DeclareAttackers)
            .build();
        let (a, b) = (on(&s, P0, &mine), on(&s, P1, &theirs));
        let s = block(&to_declare_blockers(&attack(&s, P0, &[a], P1)), P1, b, a);
        assert_eq!(s.stack.len(), 1);
        let mut s = resolve_top(&s);
        let (owner, skeletons) = if cohort_attacks { (P1, b) } else { (P0, a) };
        if owner == P1 {
            s = act(&s, GameAction::pass(P0));
        }
        let i = ability_index(&s, skeletons, "Regenerate");
        let swamp = Payment::tap(&[on(&s, owner, &SWAMP)]);
        let s = resolve_top(&activate(&s, owner, skeletons, i, vec![], swamp).unwrap());
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        assert!(s.object(skeletons).is_none(), "{cohort_attacks}");
    }
}

/// Lim-Dûl's Hex: each player for themselves, {B} or {3}, or 1 damage.
#[test]
fn lim_duls_hex_asks_each_player() {
    let s = Scenario::new()
        .battlefield(P0, &[LIM_DULS_HEX, SWAMP])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .unknown_library(P0, 3)
        .active_player(P1)
        .step(Step::PostcombatMain)
        .build();
    let s = resolve_top(&next_upkeep(&s));
    let accept = |s: &GameState, player, which, lands: &[ObjectId]| {
        let mut s = s.clone();
        for _ in 0..3 {
            match &s.pending {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::PayCost { .. },
                    ..
                }) => return pay(&s, player, Some(Payment::tap(lands))),
                _ => s = option(&s, player, which),
            }
        }
        panic!("never asked to pay: {:?}", s.pending)
    };
    let s = accept(&s, P0, 0, &[on(&s, P0, &SWAMP)]);
    let s = accept(&s, P1, 1, &s.find_all_on_battlefield(P1, &ISLAND));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
}

/// Mind Whip: {3} from the creature's controller, or 2 damage and the
/// creature is tapped.
#[test]
fn mind_whip_punishes_an_unpaid_upkeep() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, FOREST, FOREST, FOREST])
        .attached(P0, &MIND_WHIP, P1, &HILL_GIANT)
        .unknown_library(P1, 3)
        .step(Step::PostcombatMain)
        .build();
    let giant = on(&s, P1, &HILL_GIANT);
    let s = resolve_top(&next_upkeep(&s));
    let forests = Payment::tap(&s.find_all_on_battlefield(P1, &FOREST));
    let paid = pay(&s, P1, Some(forests));
    assert!(paid.player(P1).life == 20 && !paid.object(giant).unwrap().tapped);
    let s = pay(&s, P1, None);
    assert!(s.player(P1).life == 18 && s.object(giant).unwrap().tapped);
}

/// Minion of Leshrac: another creature or 5 damage, and it's tapped only if
/// it dealt damage; it can't aim at itself.
#[test]
fn minion_of_leshrac_demands_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MINION_OF_LESHRAC, GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST])
        .unknown_library(P0, 3)
        .active_player(P1)
        .step(Step::PostcombatMain)
        .build();
    let minion = on(&s, P0, &MINION_OF_LESHRAC);
    let s = resolve_top(&next_upkeep(&s));
    let fed = choose(&s, P0, vec![on(&s, P0, &GRIZZLY_BEARS)]);
    assert!(fed.player(P0).life == 20 && !fed.object(minion).unwrap().tapped);
    assert!(activated(&fed, P0, minion, "Destroy", &[minion], vec![]).is_err());
    let forest = on(&fed, P1, &FOREST);
    let destroyed =
        resolve_top(&activated(&fed, P0, minion, "Destroy", &[forest], vec![]).unwrap());
    assert!(destroyed.object(forest).is_none());
    let hungry = choose(&s, P0, vec![]);
    assert!(hungry.player(P0).life == 15 && hungry.object(minion).unwrap().tapped);
}

/// Norritt: a non-Wall creature the active player has had all turn must
/// attack, or is destroyed at the end step; only before attackers.
#[test]
fn norritt_goads_a_creature_or_destroys_it() {
    for (tapped, survives) in [(false, true), (true, false)] {
        let scenario = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[NORRITT, SWAMP])
            .battlefield(P1, &[WALL_OF_STONE])
            .step(Step::Upkeep)
            .unknown_library(P1, 3);
        let s = match tapped {
            false => scenario.battlefield(P1, &[HILL_GIANT]),
            true => scenario.battlefield_tapped(P1, &[HILL_GIANT]),
        }
        .build();
        let (norritt, giant) = (on(&s, P0, &NORRITT), on(&s, P1, &HILL_GIANT));
        let s = act(&s, GameAction::pass(P1));
        let goad = |target| activated(&s, P0, norritt, "attacks this turn", &[target], vec![]);
        assert!(goad(on(&s, P1, &WALL_OF_STONE)).is_err());
        assert!(goad(norritt).is_err(), "its controller isn't active");
        let s = resolve_top(&goad(giant).unwrap());
        let s = to_declare_attackers(&s);
        let attackers: &[ObjectId] = if tapped { &[] } else { &[giant] };
        assert_eq!(try_declare_attack(&s, P1, &[], P0).is_ok(), tapped);
        let s = try_declare_attack(&s, P1, attackers, P0).unwrap();
        let s = through_end_step(&s);
        assert_eq!(s.object(giant).is_some(), survives);
    }
}

/// Oath of Lim-Dûl: for each 1 life lost, a permanent other than the Oath
/// unless you discard a card.
#[test]
fn oath_of_lim_dul_costs_a_permanent_or_a_card_per_life() {
    let s = Scenario::new()
        .battlefield(P0, &[OATH_OF_LIM_DUL, SWAMP, ISLAND])
        .hand(P0, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let at = vec![Target::Player(P0)];
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, at, Payment::from_pool()));
    let mut s = resolve_top(&s);
    // The first of three: a card; then nothing is left to discard.
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    for _ in 0..8 {
        s = match &s.pending {
            None => break,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Discard { .. },
                ..
            }) => choose(&s, P0, vec![forest]),
            Some(Decision::EffectChoice {
                choice: EffectChoice::Sacrifice { .. },
                ..
            }) => choose(&s, P0, vec![on(&s, P0, &ISLAND)]),
            _ => option(&s, P0, 0),
        };
    }
    assert!(s.pending.is_none());
    assert_eq!(s.battlefield.len(), 1);
    on(&s, P0, &OATH_OF_LIM_DUL);
    assert!(s.player(P0).hand.is_empty());
}

/// Pestilence Rats counts the other Rats, whoever's they are.
#[test]
fn pestilence_rats_count_other_rats() {
    let s = Scenario::new()
        .battlefield(P0, &[PESTILENCE_RATS])
        .battlefield(P1, &[DISEASED_VERMIN, GRIZZLY_BEARS])
        .build();
    assert_eq!(size(&s, on(&s, P0, &PESTILENCE_RATS)), (1, 3));
}

/// Seizures: 3 damage to the controller of a creature that becomes tapped
/// unless they pay {3}.
#[test]
fn seizures_strike_when_the_creature_is_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .attached(P1, &SEIZURES, P0, &HILL_GIANT)
        .step(Step::DeclareAttackers)
        .build();
    let s = resolve_top(&attack(&s, P0, &[on(&s, P0, &HILL_GIANT)], P1));
    let s = if s.pending.is_some() {
        pay(&s, P0, None)
    } else {
        s
    };
    assert_eq!(s.player(P0).life, 17);
}

/// Songs of the Damned counts your creature cards; Spoils of Evil target
/// opponent's artifact and creature cards, each once.
#[test]
fn graveyards_make_mana() {
    let s = Scenario::new()
        .graveyard(P0, &[HILL_GIANT, GRIZZLY_BEARS, ISLAND])
        .graveyard(P1, &[ORNITHOPTER, SOL_RING, HILL_GIANT, ISLAND])
        .hand(P0, &[SONGS_OF_THE_DAMNED, SPOILS_OF_EVIL])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SONGS_OF_THE_DAMNED,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 2);
    let s = Scenario::new().mana(P0, ManaType::Black, 1).add_to(&s);
    let at = vec![Target::Player(P1)];
    let s = resolve_top(&cast(&s, P0, &SPOILS_OF_EVIL, at, Payment::from_pool()));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 3);
    assert_eq!(s.player(P0).life, 23);
}

/// Soul Kiss: at most three times a turn.
#[test]
fn soul_kiss_works_three_times_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SOUL_KISS, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Black, 4)
        .build();
    let kiss = on(&s, P0, &SOUL_KISS);
    let mut s = s;
    for _ in 0..3 {
        let one = Payment::from_pool().with_pool(vec![0]);
        let i = ability_index(&s, kiss, "+2/+2");
        s = resolve_top(&activate(&s, P0, kiss, i, vec![], one).unwrap());
    }
    assert_eq!(size(&s, on(&s, P0, &GRIZZLY_BEARS)), (8, 8));
    assert_eq!(s.player(P0).life, 17);
    assert!(activated(&s, P0, kiss, "+2/+2", &[], vec![]).is_err());
}

/// Stench of Evil: every Plains, then {2} or 1 damage for each land,
/// asked of the player who controlled it.
#[test]
fn stench_of_evil_bills_each_plains() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS])
        .battlefield(P1, &[PLAINS, PLAINS, FOREST, FOREST])
        .hand(P0, &[STENCH_OF_EVIL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let mut s = resolve_top(&cast(&s, P0, &STENCH_OF_EVIL, vec![], Payment::from_pool()));
    let mut paid = false;
    while let Some(Decision::EffectChoice { player, .. }) = s.pending.clone() {
        let forests = s.find_all_on_battlefield(P1, &FOREST);
        let with = (player == P1 && !paid).then(|| Payment::tap(&forests));
        paid |= with.is_some();
        s = pay(&s, player, with);
    }
    assert!(paid);
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
    assert_eq!(s.battlefield.len(), 2);
}

/// Withering Wisps: as many times a turn as you control snow Swamps; gone at
/// an end step without creatures.
#[test]
fn withering_wisps_are_fed_by_snow_swamps() {
    let s = Scenario::new()
        .battlefield(P0, &[WITHERING_WISPS, SNOW_COVERED_SWAMP, SWAMP])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let wisps = on(&s, P0, &WITHERING_WISPS);
    let burned = resolve_top(&activated(&s, P0, wisps, "1 damage", &[], vec![]).unwrap());
    assert_eq!((burned.player(P0).life, burned.player(P1).life), (19, 19));
    let more = Scenario::new().mana(P0, ManaType::Black, 1).add_to(&burned);
    assert!(activated(&more, P0, wisps, "1 damage", &[], vec![]).is_err());
    assert!(through_end_step(&burned).object(wisps).is_some());
    let empty = Scenario::new().battlefield(P0, &[WITHERING_WISPS]).build();
    let empty = through_end_step(&empty);
    assert!(empty.find_in_graveyard(P0, &WITHERING_WISPS).is_some());
}

/// Dread Wight: each creature in combat with it is tapped and held by its
/// paralyzation counter until {4} takes it off.
#[test]
fn dread_wight_paralyzes_what_it_fights() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAD_WIGHT])
        .battlefield(P1, &[WALL_OF_STONE, HILL_GIANT])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .step(Step::DeclareAttackers)
        .build();
    let (wight, wall) = (on(&s, P0, &DREAD_WIGHT), on(&s, P1, &WALL_OF_STONE));
    let s = to_declare_blockers(&attack(&s, P0, &[wight], P1));
    let s = block(&s, P1, wall, wight);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(s.object(wall).unwrap().tapped && !s.object(on(&s, P1, &HILL_GIANT)).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(wall).unwrap().tapped, "it didn't untap");
    let s = Scenario::new().mana(P1, ManaType::Red, 4).add_to(&s);
    let s = resolve_top(&activated(&s, P1, wall, "Remove", &[], vec![]).unwrap());
    let s = advance_until(&s, |s| s.turn.number == 4 && s.turn.step == Step::Upkeep);
    assert!(!s.object(wall).unwrap().tapped);
}

/// Infernal Denizen: two Swamps, or it's tapped and the opponent may take
/// one of your creatures while it remains.
#[test]
fn infernal_denizen_goes_hungry() {
    for swamps in [2, 1] {
        let s = Scenario::new()
            .battlefield(P0, &[INFERNAL_DENIZEN, GRIZZLY_BEARS])
            .battlefield(P0, &vec![SWAMP; swamps])
            .unknown_library(P0, 3)
            .active_player(P1)
            .step(Step::PostcombatMain)
            .build();
        let (denizen, bears) = (on(&s, P0, &INFERNAL_DENIZEN), on(&s, P0, &GRIZZLY_BEARS));
        let s = resolve_top(&next_upkeep(&s));
        assert!(s.find_all_on_battlefield(P0, &SWAMP).is_empty());
        assert_eq!(s.object(denizen).unwrap().tapped, swamps == 1);
        assert_eq!(s.pending.is_some(), swamps == 1);
        if swamps == 1 {
            let declined = choose(&s, P1, vec![]);
            assert_eq!(declined.object(bears).unwrap().controller, P0);
            let s = choose(&s, P1, vec![bears]);
            assert_eq!(s.object(bears).unwrap().controller, P1);
            let s = Scenario::new()
                .hand(P0, &[SWORDS_TO_PLOWSHARES])
                .mana(P0, ManaType::White, 1)
                .add_to(&s);
            let at = vec![Target::Object(denizen)];
            let s = cast(&s, P0, &SWORDS_TO_PLOWSHARES, at, Payment::from_pool());
            let s = resolve_top(&s);
            assert_eq!(s.object(bears).unwrap().controller, P0, "the Denizen left");
        }
    }
}

/// Krovikan Vampire: a creature it damaged that died this turn is yours at
/// the end step, until you lose the Vampire.
#[test]
fn krovikan_vampire_raises_what_it_killed() {
    let s = Scenario::new()
        .battlefield(P0, &[KROVIKAN_VAMPIRE, RAGING_GOBLIN])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .step(Step::DeclareAttackers)
        .build();
    let (vampire, goblin) = (on(&s, P0, &KROVIKAN_VAMPIRE), on(&s, P0, &RAGING_GOBLIN));
    let (bears, lions) = (on(&s, P1, &GRIZZLY_BEARS), on(&s, P1, &SAVANNAH_LIONS));
    let s = to_declare_blockers(&attack(&s, P0, &[vampire, goblin], P1));
    let s = try_declare_blocks(&s, P1, &[(bears, vampire), (lions, goblin)]).unwrap();
    let s = through_end_step(&s);
    let raised = on(&s, P0, &GRIZZLY_BEARS);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    let s = Scenario::new()
        .hand(P0, &[SWORDS_TO_PLOWSHARES])
        .mana(P0, ManaType::White, 1)
        .add_to(&s);
    let at = vec![Target::Object(vampire)];
    let s = cast(&s, P0, &SWORDS_TO_PLOWSHARES, at, Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    assert!(s.object(raised).is_none());
}

/// Spoils of War: X is the artifact and creature cards in the opponent's
/// graveyard, no more and no less.
#[test]
fn spoils_of_war_counts_the_opponents_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .graveyard(P1, &[ORNITHOPTER, HILL_GIANT, SOL_RING, FOREST])
        .graveyard(P0, &[HILL_GIANT])
        .hand(P0, &[SPOILS_OF_WAR])
        .mana(P0, ManaType::Black, 5)
        .build();
    let (bears, giant) = (on(&s, P0, &GRIZZLY_BEARS), on(&s, P0, &HILL_GIANT));
    let card = s.find_in_hand(P0, &SPOILS_OF_WAR).unwrap();
    let with = |x: u32, targets: &[ObjectId]| {
        let targets = targets.iter().map(|t| Target::Object(*t)).collect();
        let action = GameAction::cast(P0, card)
            .targets(targets)
            .x(x)
            .payment(Payment::from_pool())
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(with(2, &[bears, bears]).is_err());
    assert!(with(4, &[bears, bears, giant, giant]).is_err());
    let s = resolve_top(&with(3, &[bears, bears, giant]).unwrap());
    assert_eq!((size(&s, bears), size(&s, giant)), ((4, 4), (4, 4)));
}

/// A reduction may cut the generic mana for X or the other generic mana, as
/// its caster likes (601.2f, 118.7a): what's left of the other may be paid
/// with anything.
#[test]
fn a_reduction_leaves_other_mana_to_pay_beside_x() {
    use ManaType::*;
    let life = |card: &OracleId, medallions: usize, mana: &[(ManaType, u32)], x: u32| {
        let mut sc = Scenario::new().hand(P0, std::slice::from_ref(card));
        for _ in 0..medallions {
            sc = sc.battlefield(P0, &[JET_MEDALLION]);
        }
        for (kind, n) in mana {
            sc = sc.mana(P0, *kind, *n);
        }
        let s = sc.build();
        let id = s.find_in_hand(P0, card).unwrap();
        let action = GameAction::cast(P0, id)
            .targets(vec![Target::Player(P1)])
            .x(x)
            .payment(Payment::from_pool())
            .build();
        let s = apply(&s, action, &ApplyFlags::NONE).ok()?;
        assert!(s.player(P0).mana_pool.is_empty());
        let s = resolve_top(&s);
        Some((s.player(P0).life, s.player(P1).life))
    };
    // {X}{1}{B}, X = 2, {1} less: {B}, {B} on X, and {R}.
    let drain = [(Black, 2), (Red, 1)];
    assert_eq!(life(&DRAIN_LIFE, 1, &drain, 2), Some((22, 18)));
    assert_eq!(life(&DRAIN_LIFE, 0, &drain, 1), Some((21, 19)));
    // Only one mana was cut: X = 3 needs two black mana beside the {B}.
    assert_eq!(life(&DRAIN_LIFE, 1, &[(Black, 2), (Red, 2)], 3), None);
    // {X}{2}{B}, X = 3, {1} less: {B}, {B}{B} on X, and {U}{U}.
    assert_eq!(
        life(&SOUL_BURN, 1, &[(Black, 3), (Blue, 2)], 3),
        Some((22, 17))
    );
    // All black: the other generic mana is what was cut, and X all black.
    assert_eq!(life(&SOUL_BURN, 1, &[(Black, 5)], 3), Some((23, 17)));
    // {4} less than {X}{2}{B} with X = 3: {B} and one more, of any color.
    assert_eq!(
        life(&SOUL_BURN, 4, &[(Black, 1), (Blue, 1)], 3),
        Some((20, 17))
    );
}
