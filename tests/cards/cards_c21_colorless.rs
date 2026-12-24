//! Commander 2021 (C21): colorless cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn charge() -> CounterKind {
    CounterKind::Named("charge".into())
}

fn charges(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&charge())
}

fn pool(s: &GameState, player: PlayerId) -> usize {
    s.player(player).mana_pool.units.len()
}

// ----- Elementalist's Palette --------------------------------------------------------------

/// Elementalist's Palette: two charge counters for a spell with {X} in its
/// cost (once, however many {X} it has), none for another spell or an
/// opponent's.
#[test]
fn elementalists_palette_charges_for_x_spells() {
    let x_card = |name: &str, cost: &str| {
        CardDefinition::sorcery(OracleId::new(name), name, cost).spell(vec![], Effect::draw(0))
    };
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[ELEMENTALISTS_PALETTE])
            .card_in_hand(P0, x_card("Test Two X", "{X}{X}{R}"))
            .card_in_hand(P0, x_card("Test No X", "{1}{R}")),
        P0,
    )
    .build();
    let palette = bf(&s, P0, &ELEMENTALISTS_PALETTE);
    let cast_named = |s: &GameState, name: &str| {
        let id = s.find_in_hand_named(P0, name).unwrap();
        resolve_stack(&cast_from(s, P0, id, vec![], Payment::from_pool()).unwrap())
    };
    let s = cast_named(&s, "Test No X");
    assert_eq!(charges(&s, palette), 0);
    let s = cast_named(&s, "Test Two X");
    assert_eq!(charges(&s, palette), 2);
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[ELEMENTALISTS_PALETTE])
            .hand(P1, &[BLAZE]),
        P1,
    )
    .build();
    let s = cast_x(
        &s,
        P1,
        &BLAZE,
        vec![Target::Player(P0)],
        1,
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

/// "{T}: Add {C} for each charge counter": only for costs with {X}, any part
/// of them, and what's left over stays for another; or one mana of any color
/// for anything.
#[test]
fn elementalists_palette_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[ELEMENTALISTS_PALETTE, MOUNTAIN, FOREST])
        .counters(P0, &ELEMENTALISTS_PALETTE, charge(), 3)
        .hand(P0, &[BLAZE, GRIZZLY_BEARS])
        .build();
    let palette = bf(&s, P0, &ELEMENTALISTS_PALETTE);
    let red = activate_for_mana(&s, P0, palette, 1, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(red.player(P0).mana_pool.units[0].kind, ManaType::Red);
    let c = activate(&s, P0, palette, 2, vec![], Payment::default()).unwrap();
    assert_eq!(pool(&c, P0), 3);
    let with = |land: &OracleId| Payment {
        ..Payment::tap(&[bf(&c, P0, land)])
    };
    assert!(try_cast(&c, P0, &GRIZZLY_BEARS, vec![], with(&FOREST)).is_err());
    let c = cast_x(&c, P0, &BLAZE, vec![Target::Player(P1)], 2, with(&MOUNTAIN));
    assert_eq!(pool(&c, P0), 1, "one left");
    assert_eq!(resolve_stack(&c).player(P1).life, 18);
}

// ----- Geometric Nexus ---------------------------------------------------------------------

/// Geometric Nexus: any player's instant or sorcery adds its mana value in
/// charge counters, X included (rule 202.3e); a creature spell adds none.
#[test]
fn geometric_nexus_charges_by_mana_value() {
    let s = plenty(
        plenty(
            Scenario::new()
                .battlefield(P0, &[GEOMETRIC_NEXUS])
                .hand(P0, &[BLAZE, GRIZZLY_BEARS])
                .hand(P1, &[SHOCK]),
            P0,
        ),
        P1,
    )
    .build();
    let nexus = bf(&s, P0, &GEOMETRIC_NEXUS);
    let s = resolve_stack(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    assert_eq!(charges(&s, nexus), 0);
    let s = cast_x(
        &s,
        P0,
        &BLAZE,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(charges(&s, nexus), 4, "before Blaze resolves");
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(charges(&resolve_top(&s), nexus), 5);
}

/// "{6}, {T}, Remove all charge counters": a Fractal with that many +1/+1
/// counters; with none, a 0/0 that dies.
#[test]
fn geometric_nexus_makes_a_fractal() {
    let fractal = |n: u32| {
        let s = plenty(
            Scenario::new()
                .battlefield(P0, &[GEOMETRIC_NEXUS])
                .counters(P0, &GEOMETRIC_NEXUS, charge(), n),
            P0,
        )
        .build();
        let s = use_ability(&s, P0, &GEOMETRIC_NEXUS, "Remove all", vec![]).unwrap();
        let nexus = bf(&s, P0, &GEOMETRIC_NEXUS);
        assert_eq!(charges(&s, nexus), 0, "a cost");
        assert!(s.object(nexus).unwrap().tapped);
        resolve_top(&s)
    };
    let s = fractal(5);
    let token = s.find_on_battlefield_named(P0, "Fractal Token").unwrap();
    assert_eq!(pt(&s, token), (5, 5));
    assert_eq!(s.base_power(token), Some(0));
    assert_eq!(
        fractal(0).find_on_battlefield_named(P0, "Fractal Token"),
        None
    );
}

// ----- Study Hall --------------------------------------------------------------------------

/// Study Hall: {C}, or {1} for one mana of any color, which casts any spell;
/// no spell is your commander (rule 903.3), so there's no scry.
#[test]
fn study_hall_filters_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[STUDY_HALL])
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[ISAMARU_HOUND_OF_KONDA])
        .unknown_library(P0, 3)
        .build();
    let hall = bf(&s, P0, &STUDY_HALL);
    let c = activate(&s, P0, hall, 0, vec![], Payment::default()).unwrap();
    assert_eq!(pool(&c, P0), 2);
    let w = activate_for_mana(&s, P0, hall, 1, Payment::from_pool(), ManaType::White).unwrap();
    assert_eq!(pool(&w, P0), 1);
    let w = cast(
        &w,
        P0,
        &ISAMARU_HOUND_OF_KONDA,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(w.stack.len(), 1);
    assert!(w.pending.is_none());
    let empty = Scenario::new().battlefield(P0, &[STUDY_HALL]).build();
    let hall = bf(&empty, P0, &STUDY_HALL);
    let unpaid = activate_for_mana(&empty, P0, hall, 1, Payment::from_pool(), ManaType::White);
    assert!(unpaid.is_err(), "{{1}} is part of the cost");
}

// ----- Tempting Contract -------------------------------------------------------------------

/// Tempting Contract: the opponent decides; if they make a Treasure, so do
/// you, and otherwise nobody does.
#[test]
fn tempting_contract_pays_both_or_neither() {
    let s = at_upkeep_of(Scenario::new().battlefield(P0, &[TEMPTING_CONTRACT]), P0);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice { player: P1, .. }) = &s.pending else {
        panic!("the opponent's choice: {:?}", s.pending)
    };
    let treasures = |s: &GameState| {
        [P0, P1].map(|p| {
            s.permanents_controlled_by(p)
                .into_iter()
                .filter(|id| s.object(*id).unwrap().card.name == "Treasure Token")
                .count()
        })
    };
    assert_eq!(treasures(&option(&s, P1, 1)), [1, 1]);
    assert_eq!(treasures(&option(&s, P1, 0)), [0, 0]);
    let theirs = at_upkeep_of(Scenario::new().battlefield(P0, &[TEMPTING_CONTRACT]), P1);
    assert!(theirs.stack.is_empty(), "your upkeep only");
}

// ----- Witch's Clinic ----------------------------------------------------------------------

/// Witch's Clinic: {C}; there's no commander to target (rule 903.3), even a
/// legendary creature.
#[test]
fn witchs_clinic_has_no_commander_to_target() {
    let s = Scenario::new()
        .battlefield(P0, &[WITCHS_CLINIC, ISAMARU_HOUND_OF_KONDA])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let clinic = bf(&s, P0, &WITCHS_CLINIC);
    let c = activate(&s, P0, clinic, 0, vec![], Payment::default()).unwrap();
    assert_eq!(pool(&c, P0), 3);
    let dog = Target::Object(bf(&s, P0, &ISAMARU_HOUND_OF_KONDA));
    assert!(use_ability(&s, P0, &WITCHS_CLINIC, "lifelink", vec![dog]).is_err());
}

/// Study Hall: were every spell a commander, scry 1 the first time one is
/// cast from the command zone with its mana, and 2 the next.
#[test]
fn study_hall_scries_for_the_times_a_commander_was_cast() {
    // Two objects that are one card, as one cast again is.
    let general = || {
        CardDefinition::creature(OracleId::new("test-general"), "General", "{G}", &[], 1, 1)
            .with_ability(Ability::may_cast_this_from(FilterZone::Command))
    };
    let s = Scenario::new()
        .permanent(P0, with_commanders(&STUDY_HALL))
        .permanent(P0, with_commanders(&STUDY_HALL))
        .card_in_command_zone(P0, test_commander())
        .card_in_command_zone(P0, general())
        .card_in_command_zone(P0, general())
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 5)
        .build();
    let mut s = cast_test_commanders(&s, P0, 1);
    for (hall, looks) in s
        .find_all_on_battlefield(P0, &STUDY_HALL)
        .into_iter()
        .zip([1, 2])
    {
        let with = activate_for_mana(&s, P0, hall, 1, Payment::from_pool(), ManaType::Green);
        let with = with.unwrap();
        let is_general = |id: &ObjectId| with.object(*id).unwrap().card.name == "General";
        let card = with.command.iter().copied().find(is_general).unwrap();
        let green = with.player(P0).mana_pool.units.iter();
        let green = green
            .clone()
            .position(|u| u.kind == ManaType::Green)
            .unwrap();
        let payment = Payment {
            pool: Some(vec![green]),
            ..Payment::from_pool()
        };
        let cast = cast_from(&with, P0, card, vec![], payment).unwrap();
        assert_eq!(cast.stack.len(), 2);
        let scrying = resolve_top(&cast);
        let looked = match &scrying.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { looked },
                ..
            }) => looked.len(),
            other => panic!("a scry: {other:?}"),
        };
        assert_eq!(looked, looks);
        s = resolve_stack(&choose(&scrying, P0, vec![]));
    }
}
