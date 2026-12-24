//! Behaviour tests for the green Apocalypse (APC) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Gaea's Balance -----

/// Five lands are the cost; rulings: a nonbasic land with a basic type may be
/// found, for one of its types, and any type may be left unfound.
#[test]
fn gaeas_balance_finds_a_land_of_each_basic_type() {
    let s = pool_for(Scenario::new(), P0, "{3}{G}")
        .hand(P0, &[GAEAS_BALANCE])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .library(
            P0,
            &[STOMPING_GROUND, FOREST, FOREST, PLAINS, ISLAND, SOL_RING],
        )
        .build();
    let lands = s.find_all_on_battlefield(P0, &FOREST);
    let payment = |lands: &[ObjectId]| Payment {
        additional: lands
            .iter()
            .map(|l| AdditionalCost::Sacrifice(*l))
            .collect(),
        ..Payment::from_pool()
    };
    assert!(try_cast(&s, P0, &GAEAS_BALANCE, vec![], payment(&lands[..4])).is_err());
    let s = resolve_top(&cast(&s, P0, &GAEAS_BALANCE, vec![], payment(&lands)));
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    let find = |c: &OracleId| find_in_library(&s, P0, c).unwrap();
    let (ground, forest, plains) = (find(&STOMPING_GROUND), find(&FOREST), find(&PLAINS));
    let island = find(&ISLAND);
    let forests: Vec<ObjectId> = (s.player(P0).library.iter().copied())
        .filter(|id| s.object(*id).unwrap().card.name == "Forest")
        .collect();
    let two_forests = GameAction::ChooseObjects {
        player: P0,
        objects: forests,
    };
    assert!(apply(&s, two_forests, &ApplyFlags::NONE).is_err());
    // Stomping Ground is the Mountain, beside a Forest.
    let all = choose(&s, P0, vec![ground, forest, plains, island]);
    let entered = if all.pending.is_some() {
        // Stomping Ground asks for its 2 life.
        option(&all, P0, 0)
    } else {
        all
    };
    for c in [&STOMPING_GROUND, &FOREST, &PLAINS, &ISLAND] {
        assert!(entered.find_on_battlefield(P0, c).is_some());
    }
    let none = choose(&s, P0, vec![]);
    assert!(none.pending.is_none());
}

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

/// Anavolver: {1}{U} two counters and flying, {B} one and "Pay 3 life:
/// Regenerate this creature."
#[test]
fn costs_anavolver_kickers() {
    let run = |kickers: &[usize]| {
        let s = Scenario::new()
            .hand(P0, &[ANAVOLVER])
            .mana(P0, ManaType::Green, 5)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 1)
            .build();
        let s = resolve_top(&cast(&s, P0, &ANAVOLVER, vec![], costs_kick(kickers)));
        let id = s.find_on_battlefield(P0, &ANAVOLVER).unwrap();
        let regenerates = s
            .characteristics(id)
            .unwrap()
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::Activated(_)));
        (
            costs_pt(&s, id).0,
            s.has_keyword(id, Keyword::Flying),
            regenerates,
        )
    };
    assert_eq!(run(&[]), (3, false, false));
    assert_eq!(run(&[0]), (5, true, false));
    assert_eq!(run(&[1]), (4, false, true));
    assert_eq!(run(&[0, 1]), (6, true, true));
}

fn cards_16_green_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

#[test]
fn ana_disciple_grants_flying_or_shrinks_power() {
    let s = Scenario::new()
        .battlefield(P0, &[ANA_DISCIPLE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let disciple = cards_16_green_on(&s, P0, &ANA_DISCIPLE);
    let bears = cards_16_green_on(&s, P0, &GRIZZLY_BEARS);
    let use_it = |text| {
        let index = ability_index(&s, disciple, text);
        let targets = vec![Target::Object(bears)];
        resolve_stack(&activate(&s, P0, disciple, index, targets, Payment::from_pool()).unwrap())
    };
    assert!(use_it("flying").has_keyword(bears, Keyword::Flying));
    let shrunk = use_it("-2/-0");
    assert_eq!(
        (shrunk.power(bears), shrunk.toughness(bears)),
        (Some(0), Some(2))
    );
}

#[test]
fn ana_sanctuary_pumps_by_one_or_five() {
    let size = |permanents: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[ANA_SANCTUARY])
            .battlefield(P0, permanents)
            .battlefield(P1, &[COLOSSAL_DREADMAW])
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .unknown_library(P0, 2)
            .build();
        let target = cards_16_green_on(&s, P1, &COLOSSAL_DREADMAW);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
                || (s.turn.number == 3 && s.turn.step == Step::PrecombatMain)
        });
        if s.pending.is_none() {
            return s.power(target);
        }
        let s = choose_targets(&s, P0, vec![Target::Object(target)]);
        resolve_stack(&s).power(target)
    };
    assert_eq!(size(&[GRIZZLY_BEARS]), Some(6));
    assert_eq!(size(&[AIR_ELEMENTAL]), Some(7));
    assert_eq!(size(&[SCATHE_ZOMBIES]), Some(7));
    assert_eq!(size(&[AIR_ELEMENTAL, SCATHE_ZOMBIES]), Some(11));
}

// ----- Gnarrs, Kavu, Penumbra and other green cards -----

fn cards_17_pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn cards_17_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

#[test]
fn bog_and_glade_gnarr_grow_for_their_colour_from_either_player() {
    for (gnarr, colour_spell, mana, other_spell, other_mana) in [
        (
            &BOG_GNARR,
            &DARK_RITUAL,
            ManaType::Black,
            &GIANT_GROWTH,
            ManaType::Green,
        ),
        (
            &GLADE_GNARR,
            &OPT,
            ManaType::Blue,
            &DARK_RITUAL,
            ManaType::Black,
        ),
    ] {
        for caster in [P0, P1] {
            let s = Scenario::new()
                .active_player(caster)
                .battlefield(P0, std::slice::from_ref(gnarr))
                .battlefield(P1, &[GRIZZLY_BEARS])
                .hand(caster, &[colour_spell.clone(), other_spell.clone()])
                .mana(caster, mana, 1)
                .mana(caster, other_mana, 1)
                .unknown_library(caster, 3)
                .build();
            let id = s.find_on_battlefield(P0, gnarr).unwrap();
            let base = cards_17_pt(&s, id);
            let after = resolve_top(&cast(
                &s,
                caster,
                colour_spell,
                vec![],
                Payment::from_pool(),
            ));
            assert_eq!(cards_17_pt(&after, id), (base.0 + 2, base.1 + 2));
            // Another colour does nothing.
            let bear = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
            let targets = if *other_spell == GIANT_GROWTH {
                vec![Target::Object(bear)]
            } else {
                vec![]
            };
            let other = cast(&s, caster, other_spell, targets, Payment::from_pool());
            assert_eq!(other.stack.len(), 1);
        }
    }
}

#[test]
fn kavu_howler_takes_every_kavu_among_the_top_four() {
    let s = pool_for(Scenario::new(), P0, "{4}{G}{G}")
        .hand(P0, &[KAVU_HOWLER])
        .library(
            P0,
            &[PENUMBRA_KAVU, FOREST, KAVU_MAULER, ISLAND, KAVU_HOWLER],
        )
        .build();
    let s = resolve_top(&cast(&s, P0, &KAVU_HOWLER, vec![], Payment::from_pool()));
    let library = |s: &GameState, names: &[&str]| -> Vec<ObjectId> {
        (s.player(P0).library.iter().copied())
            .filter(|id| names.contains(&s.object(*id).unwrap().card.name.as_str()))
            .collect()
    };
    // "Put all": both revealed Kavu, with nothing to choose.
    let s = resolve_top(&s);
    // The rest go to the bottom in an order the player picks.
    let rest = library(&s, &["Forest", "Island"]);
    let s = if s.pending.is_some() {
        choose(&s, P0, rest)
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &PENUMBRA_KAVU).is_some());
    assert!(s.find_in_hand(P0, &KAVU_MAULER).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 3);
    // The fifth card wasn't revealed; it's now on top.
    assert!(find_in_library(&s, P0, &KAVU_HOWLER).is_some());
}

#[test]
fn kavu_mauler_counts_other_attacking_kavu() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[KAVU_MAULER, PENUMBRA_KAVU, KAVU_HOWLER, GRIZZLY_BEARS],
        )
        .build();
    let id = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    let (mauler, kavu, howler, bear) = (
        id(&KAVU_MAULER),
        id(&PENUMBRA_KAVU),
        id(&KAVU_HOWLER),
        id(&GRIZZLY_BEARS),
    );
    let combat = to_declare_attackers(&s);
    // Howler stays home; the bear isn't a Kavu.
    let s2 = resolve_top(&attack(&combat, P0, &[mauler, kavu, bear], P1));
    assert_eq!(cards_17_pt(&s2, mauler), (5, 5));
    let s3 = resolve_top(&attack(&combat, P0, &[mauler, kavu, howler], P1));
    assert_eq!(cards_17_pt(&s3, mauler), (6, 6));
    let alone = resolve_top(&attack(&combat, P0, &[mauler], P1));
    assert_eq!(cards_17_pt(&alone, mauler), (4, 4));
    assert!(s.has_keyword(mauler, Keyword::Trample));
}

#[test]
fn penumbra_creatures_leave_black_tokens_when_they_die() {
    for (card, name, pt, trample) in [
        (&PENUMBRA_BOBCAT, "Cat Token", (2, 1), false),
        (&PENUMBRA_KAVU, "Kavu Token", (3, 3), false),
        (&PENUMBRA_WURM, "Wurm Token", (6, 6), true),
    ] {
        let s = pool_for(Scenario::new(), P0, "{2}{B}")
            .hand(P0, &[DARK_BANISHING])
            .battlefield(P0, std::slice::from_ref(card))
            .build();
        let id = s.find_on_battlefield(P0, card).unwrap();
        let cast = cast(
            &s,
            P0,
            &DARK_BANISHING,
            vec![Target::Object(id)],
            Payment::from_pool(),
        );
        let s = resolve_top(&resolve_top(&cast));
        let tokens = cards_17_named(&s, P0, name);
        assert_eq!(tokens.len(), 1);
        assert_eq!(cards_17_pt(&s, tokens[0]), pt);
        let chars = s.characteristics(tokens[0]).unwrap();
        assert_eq!(chars.colors.len(), 1);
        assert!(chars.colors.contains(&mtg_engine::mana::Color::Black));
        assert_eq!(s.has_keyword(tokens[0], Keyword::Trample), trample);
    }
}

#[test]
fn savage_gorilla_shrinks_and_draws_or_neither() {
    let s = pool_for(Scenario::new(), P0, "{U}{B}{2}{B}")
        .battlefield(P0, &[SAVAGE_GORILLA])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[DARK_BANISHING])
        .library(P0, &[FOREST])
        .build();
    let gorilla = s.find_on_battlefield(P0, &SAVAGE_GORILLA).unwrap();
    let bear = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, gorilla, "Sacrifice this creature");
    let on_stack = activate(
        &s,
        P0,
        gorilla,
        i,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(on_stack.find_in_graveyard(P0, &SAVAGE_GORILLA).is_some());
    let done = resolve_top(&on_stack);
    assert!(done.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(done.find_in_hand(P0, &FOREST).is_some());
    // Ruling: an illegal target on resolution means no card.
    let fizzled = cast(
        &on_stack,
        P0,
        &DARK_BANISHING,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let fizzled = resolve_top(&resolve_top(&fizzled));
    assert!(fizzled.find_in_hand(P0, &FOREST).is_none());
}

#[test]
fn strength_of_night_gives_zombies_more_when_kicked() {
    for kicked in [false, true] {
        let s = pool_for(Scenario::new(), P0, "{2}{G}{B}")
            .hand(P0, &[STRENGTH_OF_NIGHT])
            .battlefield(P0, &[GRIZZLY_BEARS, DIREGRAF_GHOUL])
            .battlefield(P1, &[DIREGRAF_GHOUL])
            .build();
        let kickers: &[usize] = if kicked { &[0] } else { &[] };
        let s = resolve_top(&cast(
            &s,
            P0,
            &STRENGTH_OF_NIGHT,
            vec![],
            costs_kick(kickers),
        ));
        let bear = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let mine = s.find_on_battlefield(P0, &DIREGRAF_GHOUL).unwrap();
        let theirs = s.find_on_battlefield(P1, &DIREGRAF_GHOUL).unwrap();
        assert_eq!(cards_17_pt(&s, bear), (3, 3));
        let zombie = if kicked { (5, 5) } else { (3, 3) };
        assert_eq!(cards_17_pt(&s, mine), zombie);
        assert_eq!(cards_17_pt(&s, theirs), (2, 2));
    }
}

#[test]
fn symbiotic_deployment_taps_two_untapped_creatures_and_skips_draws() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P0)
        .step(Step::Upkeep)
        .battlefield(P0, &[SYMBIOTIC_DEPLOYMENT, GRIZZLY_BEARS, URBORG_ELF])
        .mana(P0, ManaType::Green, 1)
        .library(P0, &[FOREST, ISLAND])
        .build();
    let dep = s.find_on_battlefield(P0, &SYMBIOTIC_DEPLOYMENT).unwrap();
    let bear = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elf = s.find_on_battlefield(P0, &URBORG_ELF).unwrap();
    let i = ability_index(&s, dep, "Tap two");
    let pay = |tapped: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(tapped)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, dep, i, vec![], pay(vec![bear])).is_err());
    let done = resolve_top(&activate(&s, P0, dep, i, vec![], pay(vec![bear, elf])).unwrap());
    assert_eq!(done.player(P0).hand.len(), 1);
    assert!(done.object(bear).unwrap().tapped);
    // Their draw step is skipped.
    let later = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert_eq!(later.player(P0).hand.len(), 0);
}

#[test]
fn tranquil_path_destroys_all_enchantments_and_draws() {
    let s = pool_for(Scenario::new(), P0, "{4}{G}")
        .hand(P0, &[TRANQUIL_PATH])
        .battlefield(P0, &[SYMBIOTIC_DEPLOYMENT, GRIZZLY_BEARS])
        .battlefield(P1, &[FERVENT_CHARGE])
        .library(P0, &[FOREST])
        .build();
    let s = resolve_top(&cast(&s, P0, &TRANQUIL_PATH, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &SYMBIOTIC_DEPLOYMENT).is_some());
    assert!(s.find_in_graveyard(P1, &FERVENT_CHARGE).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn urborg_elf_makes_black_green_or_blue() {
    let s = Scenario::new().battlefield(P0, &[URBORG_ELF]).build();
    let elf = s.find_on_battlefield(P0, &URBORG_ELF).unwrap();
    for color in [ManaType::Black, ManaType::Green, ManaType::Blue] {
        let t = activate_for_mana(&s, P0, elf, 0, Payment::default(), color).unwrap();
        assert_eq!(t.player(P0).mana_pool.get(color), 1);
    }
    assert!(activate_for_mana(&s, P0, elf, 0, Payment::default(), ManaType::Red).is_err());
}
