//! Behaviour tests for the colorless Dominaria United (DMU) cards and its
//! nonbasic lands: each test casts, activates, triggers or plays the card
//! and checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Karn's Sylex: "Karn's Sylex enters tapped. Players can't pay life to
/// cast spells or to activate abilities that aren't mana abilities. {X},
/// {T}, Exile Karn's Sylex: Destroy each nonland permanent with mana value
/// X or less. Activate only as a sorcery."
#[test]
fn karns_sylex_stops_life_payments_and_sweeps() {
    let s = Scenario::new()
        .hand(P0, &[KARNS_SYLEX])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &KARNS_SYLEX, vec![], Payment::from_pool()));
    let sylex = s.find_on_battlefield(P0, &KARNS_SYLEX).unwrap();
    assert!(s.object(sylex).unwrap().tapped, "enters tapped");

    // A Defiler's life can't be paid.
    let s = Scenario::new()
        .battlefield(P0, &[KARNS_SYLEX, DEFILER_OF_FAITH])
        .hand(P0, &[SAVANNAH_LIONS])
        .build();
    let defiler = s.find_on_battlefield(P0, &DEFILER_OF_FAITH).unwrap();
    let life = Payment {
        additional: vec![AdditionalCost::LifeForReduction(defiler)],
        ..Payment::from_pool()
    };
    assert!(try_cast(&s, P0, &SAVANNAH_LIONS, vec![], life).is_err());

    // X = 2: the Bears and Lions go, the Giant and the land stay.
    let s = Scenario::new()
        .battlefield(P0, &[KARNS_SYLEX, GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[SAVANNAH_LIONS, HILL_GIANT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let sylex = s.find_on_battlefield(P0, &KARNS_SYLEX).unwrap();
    let i = ability_index(&s, sylex, "Destroy each");
    let s = activate_x(&s, P0, sylex, i, vec![], Payment::from_pool(), 2).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Karn's Sylex")
    );
}

/// Karn, Living Legacy: "+1: Create a tapped Powerstone token. −1: Pay any
/// amount of mana. Look at that many cards from the top of your library,
/// then put one of those cards into your hand and the rest on the bottom of
/// your library in a random order. −7: You get an emblem with 'Tap an
/// untapped artifact you control: This emblem deals 1 damage to any
/// target.'"
#[test]
fn karn_living_legacy_powerstones_digs_and_emblem() {
    let s = Scenario::new()
        .battlefield(P0, &[KARN_LIVING_LEGACY])
        .library(P0, &[FOREST, HILL_GIANT, ISLAND, SWAMP])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let karn = s.find_on_battlefield(P0, &KARN_LIVING_LEGACY).unwrap();
    let plus = resolve_top(&activate(&s, P0, karn, 0, vec![], Payment::from_pool()).unwrap());
    let stone = plus
        .permanents()
        .find(|o| o.card.name == "Powerstone Token")
        .expect("a Powerstone");
    assert!(stone.tapped);

    // −1, paying three: look at three, take the Giant.
    let s = resolve_top(&activate(&s, P0, karn, 1, vec![], Payment::from_pool()).unwrap());
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Swamp",
        "the fourth card stays on top"
    );

    // −7: the emblem's ability taps an artifact.
    let s = Scenario::new()
        .battlefield(P0, &[KARN_LIVING_LEGACY, ORNITHOPTER])
        .counters(P0, &KARN_LIVING_LEGACY, CounterKind::Loyalty, 3)
        .build();
    let karn = s.find_on_battlefield(P0, &KARN_LIVING_LEGACY).unwrap();
    let s = resolve_top(&activate(&s, P0, karn, 2, vec![], Payment::from_pool()).unwrap());
    let emblem = *s.command.last().unwrap();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let pay_tap = Payment {
        additional: vec![AdditionalCost::Tap(vec![thopter])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, emblem, 0, vec![Target::Player(P1)], pay_tap).unwrap());
    assert_eq!(s.player(P1).life, 19);
    assert!(s.object(thopter).unwrap().tapped);
}

/// Thran Portal: "This land enters tapped unless you control two or fewer
/// other lands. As this land enters, choose a basic land type. This land is
/// the chosen type in addition to its other types. Mana abilities of this
/// land cost an additional 1 life to activate."
#[test]
fn thran_portal_is_a_gate_of_the_chosen_type_costing_life() {
    let s = Scenario::new()
        .hand(P0, &[THRAN_PORTAL])
        .battlefield(P0, &[FOREST, FOREST])
        .build();
    let s = name(&play_land(&s, P0, &THRAN_PORTAL), P0, "Island");
    let portal = s.find_on_battlefield(P0, &THRAN_PORTAL).unwrap();
    assert!(!s.object(portal).unwrap().tapped, "two other lands");
    let chars = s.characteristics(portal).unwrap();
    assert!(chars.has_subtype("Island") && chars.has_subtype("Gate"));
    let index = chars
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .expect("the Island's mana ability (rule 305.6)");
    let tapped = activate(&s, P0, portal, index, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(tapped.player(P0).life, 19, "1 life more");

    let s = Scenario::new()
        .hand(P0, &[THRAN_PORTAL])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .build();
    let s = name(&play_land(&s, P0, &THRAN_PORTAL), P0, "Swamp");
    let portal = s.find_on_battlefield(P0, &THRAN_PORTAL).unwrap();
    assert!(s.object(portal).unwrap().tapped, "three other lands");
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn tap_payment(creatures: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(creatures.to_vec())],
        ..Payment::from_pool()
    }
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Answers whatever effect choice is pending with no cards chosen.
fn choose_none(s: &GameState) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice { player, .. }) => choose(s, *player, vec![]),
        other => panic!("unexpected {other:?}"),
    }
}

/// The index of the first activated ability of `id`.
fn first_activated(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .expect("an activated ability")
}

/// Automatic Librarian: "When this creature enters, scry 2."
#[test]
fn automatic_librarian_scrys_two() {
    let s = Scenario::new()
        .hand(P0, &[AUTOMATIC_LIBRARIAN])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &AUTOMATIC_LIBRARIAN,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let lib = &s.player(P0).library;
    assert_eq!(lib.len(), 3);
    assert_eq!(s.object(lib[0]).unwrap().card.name, "Island");
    assert_eq!(
        s.object(lib[2]).unwrap().card.name,
        "Forest",
        "to the bottom"
    );
}

/// Golden Argosy: "Whenever Golden Argosy attacks, exile each creature that
/// crewed it this turn. Return them to the battlefield tapped under their
/// owner's control at the beginning of the next end step. Crew 1"
#[test]
fn golden_argosy_exiles_its_crew_and_returns_them_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLDEN_ARGOSY, GRIZZLY_BEARS, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let argosy = bf(&s, P0, &GOLDEN_ARGOSY);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, argosy, "Crew");
    let s = resolve_top(&activate(&s, P0, argosy, i, vec![], tap_payment(&[bears])).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[argosy], P1);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
    );
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "didn't crew: stays"
    );
    let s = through_end_step(&s);
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).expect("returned");
    assert!(s.object(back).unwrap().tapped);
}

/// Hero's Heirloom: "Equipped creature gets +2/+1. As long as equipped
/// creature is legendary, it has trample and haste. Equip {2}"
#[test]
fn heros_heirloom_pumps_and_gives_legendary_creatures_trample_and_haste() {
    let equip = |creature: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[HEROS_HEIRLOOM, creature.clone()])
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let heirloom = bf(&s, P0, &HEROS_HEIRLOOM);
        let c = bf(&s, P0, &creature);
        let i = ability_index(&s, heirloom, "Equip");
        let s = resolve_top(
            &activate(
                &s,
                P0,
                heirloom,
                i,
                vec![Target::Object(c)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        (s, c)
    };
    let (s, bears) = equip(GRIZZLY_BEARS);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(3)));
    assert!(!s.has_keyword(bears, Keyword::Trample));
    assert!(!s.has_keyword(bears, Keyword::Haste));
    let (s, talrand) = equip(TALRAND_SKY_SUMMONER);
    assert_eq!((s.power(talrand), s.toughness(talrand)), (Some(4), Some(3)));
    assert!(s.has_keyword(talrand, Keyword::Trample));
    assert!(s.has_keyword(talrand, Keyword::Haste));

    // Only creatures you control.
    let s = Scenario::new()
        .battlefield(P0, &[HEROS_HEIRLOOM])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let heirloom = bf(&s, P0, &HEROS_HEIRLOOM);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, heirloom, "Equip");
    assert!(
        activate(
            &s,
            P0,
            heirloom,
            i,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Vanquisher's Axe: "Equipped creature gets +2/+0. Equip {2}"
#[test]
fn vanquishers_axe_gives_plus_two_power() {
    let s = Scenario::new()
        .battlefield(P0, &[VANQUISHERS_AXE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let axe = bf(&s, P0, &VANQUISHERS_AXE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, axe, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            axe,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(2)));
}

/// Inscribed Tablet: "{1}, {T}, Sacrifice this artifact: Reveal the top five
/// cards of your library. Put a land card from among them into your hand and
/// the rest on the bottom of your library in a random order. If you didn't
/// put a card into your hand this way, draw a card."
#[test]
fn inscribed_tablet_takes_a_land_or_draws() {
    // A land among the five: it goes to hand, no draw.
    let s = Scenario::new()
        .battlefield(P0, &[INSCRIBED_TABLET])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                HILL_GIANT,
                FOREST,
                SAVANNAH_LIONS,
                BEAR_CUB,
                ISLAND,
            ],
        )
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let tablet = bf(&s, P0, &INSCRIBED_TABLET);
    let i = ability_index(&s, tablet, "Reveal the top five");
    let s = settle(&activate(&s, P0, tablet, i, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &INSCRIBED_TABLET).is_none(),
        "sacrificed"
    );
    let s = if s.pending.is_some() {
        let forest = find_in_library(&s, P0, &FOREST).unwrap();
        choose(&s, P0, vec![forest])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 1, "no draw");
    assert_eq!(s.player(P0).library.len(), 5);
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Island",
        "the sixth card wasn't looked at; the rest went under it"
    );

    // No land among the five: nothing to take, so draw a card.
    let s = Scenario::new()
        .battlefield(P0, &[INSCRIBED_TABLET])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                HILL_GIANT,
                SAVANNAH_LIONS,
                BEAR_CUB,
                SERRA_ANGEL,
                ISLAND,
            ],
        )
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let tablet = bf(&s, P0, &INSCRIBED_TABLET);
    let i = ability_index(&s, tablet, "Reveal the top five");
    let s = settle(&activate(&s, P0, tablet, i, vec![], Payment::from_pool()).unwrap());
    let s = if s.pending.is_some() {
        choose_none(&s)
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
    assert_eq!(s.player(P0).library.len(), 5);
}

/// Jodah's Codex: "Domain — {5}, {T}: Draw a card. This ability costs {1}
/// less to activate for each basic land type among lands you control."
#[test]
fn jodahs_codex_costs_less_per_basic_land_type() {
    let run = |lands: &[OracleId], mana: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[JODAHS_CODEX])
            .battlefield(P0, lands)
            .library(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Colorless, mana)
            .build();
        let codex = bf(&s, P0, &JODAHS_CODEX);
        let i = ability_index(&s, codex, "Domain");
        activate(&s, P0, codex, i, vec![], Payment::from_pool()).map(|s| resolve_top(&s))
    };
    // Two basic land types (Forest twice counts once): {3}.
    let s = run(&[FOREST, FOREST, ISLAND], 3).unwrap();
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(run(&[FOREST, FOREST, ISLAND], 2).is_err());
    // No lands: the full {5}.
    assert!(run(&[], 4).is_err());
    assert!(run(&[], 5).is_ok());
}

/// Relic of Legends: "{T}: Add one mana of any color. Tap an untapped
/// legendary creature you control: Add one mana of any color."
#[test]
fn relic_of_legends_taps_for_any_color_or_taps_a_legend() {
    let s = Scenario::new()
        .battlefield(P0, &[RELIC_OF_LEGENDS, TALRAND_SKY_SUMMONER, GRIZZLY_BEARS])
        .build();
    let relic = bf(&s, P0, &RELIC_OF_LEGENDS);
    let talrand = bf(&s, P0, &TALRAND_SKY_SUMMONER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let mana_abilities: Vec<usize> = s
        .abilities_of(relic)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(_)))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(mana_abilities.len(), 2);
    let tapped = activate_for_mana(
        &s,
        P0,
        relic,
        mana_abilities[0],
        Payment::default(),
        ManaType::Red,
    )
    .unwrap();
    assert!(tapped.object(relic).unwrap().tapped);
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Red), 1);

    let legend = activate_for_mana(
        &s,
        P0,
        relic,
        mana_abilities[1],
        tap_payment(&[talrand]),
        ManaType::Blue,
    )
    .unwrap();
    assert!(legend.object(talrand).unwrap().tapped);
    assert!(!legend.object(relic).unwrap().tapped);
    assert_eq!(legend.player(P0).mana_pool.get(ManaType::Blue), 1);

    // A nonlegendary creature can't pay.
    assert!(
        activate_for_mana(
            &s,
            P0,
            relic,
            mana_abilities[1],
            tap_payment(&[bears]),
            ManaType::Blue,
        )
        .is_err()
    );
    // Neither can a tapped legendary creature.
    assert!(
        activate_for_mana(
            &legend,
            P0,
            relic,
            mana_abilities[1],
            tap_payment(&[talrand]),
            ManaType::Blue,
        )
        .is_err()
    );
}

/// Salvaged Manaworker: "{1}: Add one mana of any color. Activate only once
/// each turn."
#[test]
fn salvaged_manaworker_filters_mana_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SALVAGED_MANAWORKER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let worker = bf(&s, P0, &SALVAGED_MANAWORKER);
    let i = first_activated(&s, worker);
    let s = activate_for_mana(&s, P0, worker, i, Payment::from_pool(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
    assert!(
        activate_for_mana(&s, P0, worker, i, Payment::from_pool(), ManaType::Green).is_err(),
        "only once each turn"
    );
}

/// Shield-Wall Sentinel: "Defender. When this creature enters, you may search
/// your library for a creature card with defender, reveal it, put it into
/// your hand, then shuffle."
#[test]
fn shield_wall_sentinel_may_fetch_a_defender() {
    let run = |yes: bool| {
        let s = Scenario::new()
            .hand(P0, &[SHIELD_WALL_SENTINEL])
            .library(P0, &[GRIZZLY_BEARS, WALL_OF_BRAMBLES])
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let s = settle(&cast(
            &s,
            P0,
            &SHIELD_WALL_SENTINEL,
            vec![],
            Payment::from_pool(),
        ));
        let s = option(&s, P0, usize::from(yes));
        if yes {
            let wall = find_in_library(&s, P0, &WALL_OF_BRAMBLES).unwrap();
            choose(&s, P0, vec![wall])
        } else {
            s
        }
    };
    let s = run(true);
    assert!(s.find_in_hand(P0, &WALL_OF_BRAMBLES).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none(), "no defender");
    let s = run(false);
    assert!(s.find_in_hand(P0, &WALL_OF_BRAMBLES).is_none());
}

/// Timeless Lotus: "Timeless Lotus enters tapped. {T}: Add {W}{U}{B}{R}{G}."
#[test]
fn timeless_lotus_enters_tapped_and_adds_five_colors() {
    let s = Scenario::new()
        .hand(P0, &[TIMELESS_LOTUS])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &TIMELESS_LOTUS, vec![], Payment::from_pool()));
    assert!(s.object(bf(&s, P0, &TIMELESS_LOTUS)).unwrap().tapped);

    let s = Scenario::new().battlefield(P0, &[TIMELESS_LOTUS]).build();
    let lotus = bf(&s, P0, &TIMELESS_LOTUS);
    let i = first_activated(&s, lotus);
    let s = activate(&s, P0, lotus, i, vec![], Payment::default()).unwrap();
    for c in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ] {
        assert_eq!(s.player(P0).mana_pool.get(c), 1);
    }
}

/// Walking Bulwark: "Defender. {2}: Until end of turn, target creature with
/// defender gains haste, can attack as though it didn't have defender, and
/// assigns combat damage equal to its toughness rather than its power.
/// Activate only as a sorcery."
#[test]
fn walking_bulwark_lets_a_defender_attack_for_its_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[WALKING_BULWARK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bulwark = bf(&s, P0, &WALKING_BULWARK);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, bulwark, "{2}: Until end of turn");
    // Only creatures with defender.
    assert!(
        activate(
            &s,
            P0,
            bulwark,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bulwark,
            i,
            vec![Target::Object(bulwark)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bulwark], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20 || s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 17, "its toughness, 3");
}

/// Weatherlight Compleated: "Flying. As long as Weatherlight Compleated has
/// four or more phyresis counters on it, it's a Phyrexian creature in
/// addition to its other types. Whenever a creature you control dies, put a
/// phyresis counter on Weatherlight Compleated. Then draw a card if it has
/// seven or more phyresis counters on it. If it doesn't, scry 1."
#[test]
fn weatherlight_compleated_counts_deaths_and_becomes_a_creature() {
    let kill = |counters: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[WEATHERLIGHT_COMPLEATED, GRIZZLY_BEARS])
            .hand(P0, &[MURDER])
            .library(P0, &[FOREST, ISLAND])
            .mana(P0, ManaType::Black, 3)
            .build();
        let s = if counters > 0 {
            Scenario::new()
                .battlefield(P0, &[WEATHERLIGHT_COMPLEATED, GRIZZLY_BEARS])
                .counters(
                    P0,
                    &WEATHERLIGHT_COMPLEATED,
                    CounterKind::Named("phyresis".into()),
                    counters,
                )
                .hand(P0, &[MURDER])
                .library(P0, &[FOREST, ISLAND])
                .mana(P0, ManaType::Black, 3)
                .build()
        } else {
            s
        };
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = settle(&cast(
            &s,
            P0,
            &MURDER,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        settle(&s)
    };
    let phyresis = |s: &GameState| {
        let w = bf(s, P0, &WEATHERLIGHT_COMPLEATED);
        s.object(w)
            .unwrap()
            .counters
            .get(&CounterKind::Named("phyresis".into()))
            .copied()
            .unwrap_or(0)
    };

    // First death: one counter, still a Vehicle; scry 1 since under seven.
    let s = kill(0);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    assert_eq!(phyresis(&s), 1);
    assert_eq!(s.player(P0).hand.len(), 0, "no draw");
    let w = bf(&s, P0, &WEATHERLIGHT_COMPLEATED);
    assert!(!s.characteristics(w).unwrap().has_type(CardType::Creature));

    // Fourth counter: a Phyrexian creature.
    let s = keep_all(&kill(3));
    assert_eq!(phyresis(&s), 4);
    let w = bf(&s, P0, &WEATHERLIGHT_COMPLEATED);
    let c = s.characteristics(w).unwrap();
    assert!(c.has_type(CardType::Creature) && c.has_subtype("Phyrexian"));

    // Seventh counter: draw a card instead of scrying.
    let s = kill(6);
    assert_eq!(phyresis(&s), 7);
    assert!(s.pending.is_none(), "no scry");
    assert_eq!(s.player(P0).hand.len(), 1);
}
