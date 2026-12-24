//! Behaviour tests for the nonbasic lands of The Lord of the Rings: Tales of
//! Middle-earth (LTR), each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// The indices of `id`'s mana abilities.
fn mana_indices(s: &GameState, id: ObjectId) -> Vec<usize> {
    s.abilities_of(id)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .map(|(i, _)| i)
        .collect()
}

/// The payment for a mana ability that adds this combination of mana.
fn combination(source: ObjectId, ability: usize, mana: &[ManaType]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::ManaCombination {
            source,
            ability,
            mana: mana.to_vec(),
        }],
        ..Payment::from_pool()
    }
}

/// Barad-dûr, Minas Tirith, Mines of Moria, Rivendell and The Shire: "[This]
/// enters tapped unless you control a legendary creature. {T}: Add [mana]."
#[test]
fn ltr_legendary_lands_enter_tapped_without_a_legendary_creature() {
    for (land, mana) in [
        (BARAD_DUR, ManaType::Black),
        (MINAS_TIRITH, ManaType::White),
        (MINES_OF_MORIA, ManaType::Red),
        (RIVENDELL, ManaType::Blue),
        (THE_SHIRE, ManaType::Green),
    ] {
        for (mine, tapped) in [
            // A legendary permanent that isn't a creature doesn't do.
            (vec![BEAR_CUB, GLAMDRING], true),
            (vec![ISAMARU_HOUND_OF_KONDA], false),
        ] {
            let s = Scenario::new()
                .hand(P0, std::slice::from_ref(&land))
                .battlefield(P0, &mine)
                .battlefield(P1, &[ISAMARU_HOUND_OF_KONDA])
                .build();
            let s = play_land(&s, P0, &land);
            let id = bf(&s, P0, &land);
            assert_eq!(s.object(id).unwrap().tapped, tapped, "{land}");
            if !tapped {
                let i = mana_indices(&s, id)[0];
                let s = activate(&s, P0, id, i, vec![], Payment::default()).unwrap();
                assert_eq!(s.player(P0).mana_pool.get(mana), 1, "{land}");
            }
        }
    }
}

/// Barad-dûr: "{X}{X}{B}, {T}: Amass Orcs X. Activate only if a creature died
/// this turn."
#[test]
fn barad_dur_amasses_after_a_death() {
    let with = |died| {
        Scenario::new()
            .battlefield(P0, &[BARAD_DUR])
            .creature_died_this_turn(died)
            .mana(P0, ManaType::Black, 5)
            .build()
    };
    let go = |s: &GameState, x| {
        let land = bf(s, P0, &BARAD_DUR);
        let i = ability_index(s, land, "Amass");
        activate_x(s, P0, land, i, vec![], Payment::from_pool(), x)
    };
    assert!(go(&with(false), 2).is_err());
    assert!(go(&with(true), 3).is_err(), "{{X}} twice");
    let s = resolve_top(&go(&with(true), 2).unwrap());
    let army = named(&s, P0, "Orc Army Token");
    assert_eq!(army.len(), 1);
    assert_eq!(pt(&s, army[0]), (2, 2));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Great Hall of the Citadel: "{1}, {T}: Add two mana in any combination of
/// colors. Spend this mana only to cast legendary spells."
#[test]
fn great_hall_of_the_citadel_pays_for_legendary_spells_only() {
    let s = Scenario::new()
        .battlefield(P0, &[GREAT_HALL_OF_THE_CITADEL])
        .hand(P0, &[ISAMARU_HOUND_OF_KONDA, SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let hall = bf(&s, P0, &GREAT_HALL_OF_THE_CITADEL);
    let i = mana_indices(&s, hall)[1];
    let mana = combination(hall, i, &[ManaType::White, ManaType::Red]);
    let s = activate(&s, P0, hall, i, vec![], mana).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert!(try_cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()).is_err());
    assert!(
        try_cast(
            &s,
            P0,
            &ISAMARU_HOUND_OF_KONDA,
            vec![],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// The Grey Havens: scry 1 as it enters; {C}; "{T}: Add one mana of any color
/// among legendary creature cards in your graveyard."
#[test]
fn the_grey_havens_makes_the_colors_of_dead_legends() {
    let s = Scenario::new()
        .hand(P0, &[THE_GREY_HAVENS])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let s = resolve_top(&play_land(&s, P0, &THE_GREY_HAVENS));
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice { choice: EffectChoice::Scry { looked }, .. })
            if looked.len() == 1
    ));

    let s = Scenario::new()
        .battlefield(P0, &[THE_GREY_HAVENS, BEAR_CUB])
        .graveyard(
            P0,
            &[ISAMARU_HOUND_OF_KONDA, KRENKO_MOB_BOSS, LLANOWAR_ELVES],
        )
        .graveyard(P1, &[SHEOLDRED_WHISPERING_ONE])
        .build();
    let havens = bf(&s, P0, &THE_GREY_HAVENS);
    let i = mana_indices(&s, havens)[1];
    let go = |mana| {
        activate(&s, P0, havens, i, vec![], combination(havens, i, &[mana]))
            .map(|s| s.player(P0).mana_pool.get(mana))
            .unwrap_or(0)
    };
    assert_eq!(go(ManaType::White), 1);
    assert_eq!(go(ManaType::Red), 1);
    assert_eq!(go(ManaType::Green), 0, "an Elf that isn't legendary");
    assert_eq!(go(ManaType::Black), 0, "an opponent's graveyard");
    let colorless = mana_indices(&s, havens)[0];
    let s = activate(&s, P0, havens, colorless, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

/// Minas Tirith: "{1}{W}, {T}: Draw a card. Activate only if you attacked
/// with two or more creatures this turn."
#[test]
fn minas_tirith_draws_after_an_attack_with_two_creatures() {
    let after = |attackers: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[MINAS_TIRITH, BEAR_CUB, HILL_GIANT, PLAINS, PLAINS])
            .library(P0, &[FOREST])
            .step(Step::DeclareAttackers)
            .build();
        let mine = [bf(&s, P0, &BEAR_CUB), bf(&s, P0, &HILL_GIANT)];
        attack(&s, P0, &mine[..attackers], P1)
    };
    let go = |s: &GameState| {
        let land = bf(s, P0, &MINAS_TIRITH);
        let i = ability_index(s, land, "Draw a card");
        let plains = named(s, P0, "Plains");
        activate(s, P0, land, i, vec![], Payment::tap(&plains))
    };
    assert!(go(&after(1)).is_err());
    let s = resolve_top(&go(&after(2)).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Minas Tirith: one creature that attacked twice is still one creature.
#[test]
fn minas_tirith_counts_a_creature_that_attacked_twice_once() {
    let extra = CardDefinition::instant(OracleId::new("test-again"), "Again", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Untap(Objects::Matching(ObjectFilter::creature())),
            Effect::additional_combat_phase(),
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[MINAS_TIRITH, BEAR_CUB, PLAINS, PLAINS])
        .card_in_hand(P0, extra)
        .step(Step::DeclareAttackers)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[bear], P1);
    let again = s.player(P0).hand[0];
    let s = resolve_top(&cast_from(&s, P0, again, vec![], Payment::default()).unwrap());
    let s = attack(&to_declare_attackers(&s), P0, &[bear], P1);
    let land = bf(&s, P0, &MINAS_TIRITH);
    let i = ability_index(&s, land, "Draw a card");
    let plains = named(&s, P0, "Plains");
    assert!(activate(&s, P0, land, i, vec![], Payment::tap(&plains)).is_err());
}

/// Mines of Moria: "{3}{R}, {T}, Exile three cards from your graveyard:
/// Create two Treasure tokens."
#[test]
fn mines_of_moria_turns_the_graveyard_into_treasure() {
    let with = |mine: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[MINES_OF_MORIA])
            .graveyard(P0, mine)
            .graveyard(P1, &[SHOCK, SHOCK, SHOCK])
            .mana(P0, ManaType::Red, 4)
            .build()
    };
    let go = |s: &GameState, cards: &[ObjectId]| {
        let land = bf(s, P0, &MINES_OF_MORIA);
        let i = ability_index(s, land, "Treasure");
        let payment = Payment {
            additional: cards.iter().map(|c| AdditionalCost::Exile(*c)).collect(),
            ..Payment::from_pool()
        };
        activate(s, P0, land, i, vec![], payment)
    };
    let s = with(&[BEAR_CUB, FOREST]);
    assert!(go(&s, &s.player(P0).graveyard).is_err());
    assert!(go(&s, &s.player(P1).graveyard).is_err());
    let s = with(&[BEAR_CUB, FOREST, OPT]);
    let s = resolve_top(&go(&s, &s.player(P0).graveyard).unwrap());
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(named(&s, P0, "Treasure Token").len(), 2);
}

/// Mount Doom: "{T}, Pay 1 life: Add {B} or {R}. {1}{B}{R}, {T}: Mount Doom
/// deals 1 damage to each opponent."
#[test]
fn mount_doom_taps_for_life_and_pings() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNT_DOOM])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let doom = bf(&s, P0, &MOUNT_DOOM);
    let i = mana_indices(&s, doom)[0];
    let red = activate_for_mana(&s, P0, doom, i, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(red.player(P0).life, 19);
    assert_eq!(red.player(P0).mana_pool.get(ManaType::Red), 3);
    let s = resolve_top(&use_ability(&s, P0, &MOUNT_DOOM, "deals 1 damage", vec![]).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 19));
}

/// Mount Doom: "{5}{B}{R}, {T}, Sacrifice Mount Doom and a legendary
/// artifact: Choose up to two creatures, then destroy the rest. Activate only
/// as a sorcery."
#[test]
fn mount_doom_destroys_all_but_two_creatures() {
    let at = |step| {
        Scenario::new()
            .step(step)
            .battlefield(P0, &[MOUNT_DOOM, THE_ONE_RING, SOL_RING, BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT, SLIPPERY_BOGLE, SAVANNAH_LIONS])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 6)
            .build()
    };
    let go = |s: &GameState, artifact: &OracleId| {
        let doom = bf(s, P0, &MOUNT_DOOM);
        let i = ability_index(s, doom, "destroy the rest");
        activate(s, P0, doom, i, vec![], sacrificing(bf(s, P0, artifact)))
    };
    assert!(go(&at(Step::Upkeep), &THE_ONE_RING).is_err());
    let s = at(Step::PrecombatMain);
    assert!(go(&s, &SOL_RING).is_err(), "not legendary");
    let s = go(&s, &THE_ONE_RING).unwrap();
    assert!(s.find_in_graveyard(P0, &MOUNT_DOOM).is_some());
    assert!(s.find_in_graveyard(P0, &THE_ONE_RING).is_some());
    let s = resolve_top(&s);
    // Ruling: the chosen creatures aren't targets, so a hexproof one may be
    // chosen.
    let bear = bf(&s, P0, &BEAR_CUB);
    let bogle = bf(&s, P1, &SLIPPERY_BOGLE);
    let kept = choose(&s, P0, vec![bear, bogle]);
    let creatures = |s: &GameState| s.objects_matching(&ObjectFilter::creature(), P0, None);
    assert_eq!(creatures(&kept), vec![bear, bogle]);
    let none = choose(&s, P0, vec![]);
    assert!(creatures(&none).is_empty());
}

/// Rivendell: "{1}{U}, {T}: Scry 2. Activate only if you control a legendary
/// creature."
#[test]
fn rivendell_scries_with_a_legendary_creature() {
    let with = |creature: OracleId| {
        Scenario::new()
            .battlefield(P0, &[RIVENDELL, creature])
            .unknown_library(P0, 4)
            .mana(P0, ManaType::Blue, 2)
            .build()
    };
    let go = |s: &GameState| use_ability(s, P0, &RIVENDELL, "Scry 2", vec![]);
    assert!(go(&with(BEAR_CUB)).is_err());
    let s = resolve_top(&go(&with(ISAMARU_HOUND_OF_KONDA)).unwrap());
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice { choice: EffectChoice::Scry { looked }, .. })
            if looked.len() == 2
    ));
}

/// The Shire: "{1}{G}, {T}, Tap an untapped creature you control: Create a
/// Food token."
#[test]
fn the_shire_makes_food() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_SHIRE, BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let shire = bf(&s, P0, &THE_SHIRE);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, shire, "Food");
    assert!(activate(&s, P0, shire, i, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&activate(&s, P0, shire, i, vec![], tapping(&[bear])).unwrap());
    assert!(s.object(bear).unwrap().tapped);
    assert_eq!(named(&s, P0, "Food Token").len(), 1);
}

/// Shire Terrace: {C}; "{1}, {T}, Sacrifice this land: Search your library
/// for a basic land card, put it onto the battlefield tapped, then shuffle."
#[test]
fn shire_terrace_fetches_a_tapped_basic() {
    let s = Scenario::new()
        .battlefield(P0, &[SHIRE_TERRACE])
        .library(P0, &[RIVENDELL, ISLAND, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &SHIRE_TERRACE, "Search", vec![]).unwrap());
    assert!(s.find_in_graveyard(P0, &SHIRE_TERRACE).is_some());
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![island]),
        other => panic!("{other:?}"),
    }
    let s = choose(&s, P0, vec![island]);
    assert!(s.object(bf(&s, P0, &ISLAND)).unwrap().tapped);
}
