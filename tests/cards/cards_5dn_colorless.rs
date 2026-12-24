//! Behaviour tests for the colorless Fifth Dawn (5DN) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn has(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// Activates the ability `fragment` names, paid from the pool.
fn using(
    s: &GameState,
    p: PlayerId,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> GameState {
    let i = ability_index(s, source, fragment);
    activate(s, p, source, i, targets, Payment::from_pool()).unwrap_or_else(|e| panic!("{e}"))
}

/// Silent Arbiter: one creature attacks and one blocks, whoever controls them; a block
/// of two attackers by one creature is still one creature.
#[test]
fn silent_arbiter_allows_one() {
    let s = Scenario::new()
        .battlefield(P0, &[SILENT_ARBITER])
        .battlefield(P0, &[GRIZZLY_BEARS; 2])
        .battlefield(P1, &[HILL_GIANT; 2])
        .build();
    let s = to_declare_attackers(&s);
    let of = |p, name: &str| -> Vec<ObjectId> {
        s.permanents()
            .filter(|o| o.controller == p && o.card.name == name)
            .map(|o| o.id)
            .collect()
    };
    let (bears, giants) = (of(P0, "Grizzly Bears"), of(P1, "Hill Giant"));
    assert!(try_declare_attack(&s, P0, &bears, P1).is_err());
    let s = to_declare_blockers(&attack(&s, P0, &bears[..1], P1));
    let blocks: Vec<_> = giants.iter().map(|g| (*g, bears[0])).collect();
    assert!(try_declare_blocks(&s, P1, &blocks).is_err());
    assert!(try_declare_blocks(&s, P1, &blocks[..1]).is_ok());
}

/// Arcbound Wanderer: modular—sunburst: a counter for each color of mana
/// spent to cast it; none for one that wasn't cast.
#[test]
fn arcbound_wanderer_counts_the_colors_spent() {
    let s = Scenario::new()
        .hand(P0, &[ARCBOUND_WANDERER])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P0, &ARCBOUND_WANDERER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let id = s.find_on_battlefield(P0, &ARCBOUND_WANDERER).unwrap();
    let plus = CounterKind::PlusOnePlusOne;
    assert_eq!(s.object(id).unwrap().counter(&plus), 3);
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
}

/// Engineered Explosives: X mana of several colors makes the counters; the
/// ability uses them as they last were (608.2h).
#[test]
fn engineered_explosives_destroys_its_number() {
    let s = Scenario::new()
        .battlefield(P0, &[ENGINEERED_EXPLOSIVES, FOREST])
        .counters(
            P0,
            &ENGINEERED_EXPLOSIVES,
            CounterKind::Named("charge".into()),
            2,
        )
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let it = on(&s, P0, &ENGINEERED_EXPLOSIVES);
    let s = resolve_top(&using(&s, P0, it, "Destroy each nonland", vec![]));
    assert!(!has(&s, P1, &GRIZZLY_BEARS));
    assert!(has(&s, P1, &HILL_GIANT) && has(&s, P0, &FOREST));
}

/// Summoner's Egg: the face-down card is turned up as the Egg dies; only a
/// creature card enters.
#[test]
fn summoners_egg_hatches_a_creature_card() {
    for (card, hatches) in [(HILL_GIANT, true), (LIGHTNING_BOLT, false)] {
        let s = Scenario::new()
            .hand(P0, &[SUMMONERS_EGG, card.clone(), MURDER])
            .mana(P0, ManaType::Black, 7)
            .build();
        let s = resolve_top(&cast(&s, P0, &SUMMONERS_EGG, vec![], Payment::from_pool()));
        let inside = s.find_in_hand(P0, &card).unwrap();
        let s = choose(&resolve_top(&s), P0, vec![inside]);
        let hidden = s.exile[0];
        assert_ne!(face_name(&s, hidden), s.object(hidden).unwrap().card.name);
        let egg = Target::Object(on(&s, P0, &SUMMONERS_EGG));
        let s = resolve_stack(&go(&s, P0, &MURDER, vec![egg]));
        assert_eq!(has(&s, P0, &card), hatches);
        assert_eq!(s.exile.len(), usize::from(!hatches));
    }
}

/// Helm of Kaldra: with all three, Kaldra comes wearing them.
#[test]
fn helm_of_kaldra_calls_kaldra() {
    let with = |all: bool| {
        let mut s = Scenario::new()
            .battlefield(P0, &[HELM_OF_KALDRA, SWORD_OF_KALDRA])
            .mana(P0, ManaType::Colorless, 1);
        if all {
            s = s.battlefield(P0, &[SHIELD_OF_KALDRA]);
        }
        let s = s.build();
        let helm = on(&s, P0, &HELM_OF_KALDRA);
        resolve_top(&using(&s, P0, helm, "create Kaldra", vec![]))
    };
    assert_eq!(with(false).battlefield.len(), 2);
    let s = with(true);
    let kaldra = *s
        .battlefield
        .iter()
        .find(|o| face_name(&s, **o) == "Kaldra")
        .unwrap();
    assert_eq!((s.power(kaldra), s.toughness(kaldra)), (Some(9), Some(9)));
    for word in [
        Keyword::FirstStrike,
        Keyword::Trample,
        Keyword::Haste,
        Keyword::Indestructible,
    ] {
        assert!(s.has_keyword(kaldra, word), "{word:?}");
    }
}

/// Fist of Suns: one mana of each color for any spell you cast.
#[test]
fn fist_of_suns_pays_for_anything() {
    let s = Scenario::new()
        .battlefield(P0, &[FIST_OF_SUNS])
        .hand(P0, &[DARKSTEEL_COLOSSUS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_hand(P0, &DARKSTEEL_COLOSSUS).unwrap();
    let paid = Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], paid).unwrap());
    assert!(has(&s, P0, &DARKSTEEL_COLOSSUS));
}

/// Possessed Portal: draws are skipped, and each player gives up a card or a
/// permanent at each end step.
#[test]
fn possessed_portal_starves_everyone() {
    let s = Scenario::new()
        .battlefield(P0, &[POSSESSED_PORTAL, FOREST])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[SWAMP, SERUM_VISIONS])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&go(&s, P0, &SERUM_VISIONS, vec![]));
    assert_eq!(s.player(P0).library.len(), 4);
    let s = keep_all(&s);
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let swamp = s.find_in_hand(P0, &SWAMP).unwrap();
    // P1, with no hand, has only the land to sacrifice.
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.player(P0).hand.is_empty() && has(&s, P0, &FOREST));
    assert!(!has(&s, P1, &FOREST));
}

/// Vedalken Shackles keeps the creature only while it stays tapped, and the
/// power is checked against your Islands.
#[test]
fn vedalken_shackles_holds_while_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[VEDALKEN_SHACKLES, ISLAND, ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let it = on(&s, P0, &VEDALKEN_SHACKLES);
    let i = ability_index(&s, it, "Gain control");
    let giant = vec![Target::Object(on(&s, P1, &HILL_GIANT))];
    assert!(activate(&s, P0, it, i, giant, Payment::from_pool()).is_err());
    let bears = vec![Target::Object(on(&s, P1, &GRIZZLY_BEARS))];
    let s = resolve_top(&using(&s, P0, it, "Gain control", bears));
    assert!(has(&s, P0, &GRIZZLY_BEARS));
    let asked = |s: &GameState| s.turn.number == 3 && s.pending.is_some();
    let s = advance_until(&s, asked);
    let kept = choose(&s, P0, vec![it]);
    let untapped = choose(&s, P0, vec![]);
    let holds = |s: &GameState| (s.object(it).unwrap().tapped, has(s, P0, &GRIZZLY_BEARS));
    let mut both = [holds(&kept), holds(&untapped)];
    both.sort();
    assert_eq!(both, [(false, false), (true, true)]);
}

/// Mycosynth Golem gives affinity to artifact creature spells, and to no
/// other artifact or creature.
#[test]
fn mycosynth_golem_helps_artifact_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[MYCOSYNTH_GOLEM, ORNITHOPTER, ORNITHOPTER])
        .hand(
            P0,
            &[MYR_ENFORCER, TEL_JILAD_WOLF, DARKSTEEL_INGOT, ANODET_LURKER],
        )
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let castable = |c: &OracleId| try_cast(&s, P0, c, vec![], Payment::from_pool()).is_ok();
    assert!(castable(&ANODET_LURKER));
    assert!(!castable(&DARKSTEEL_INGOT) && !castable(&TEL_JILAD_WOLF));
}

/// Doubling Cube doubles what's left after paying for it.
#[test]
fn doubling_cube_doubles_the_pool() {
    let s = Scenario::new()
        .battlefield(P0, &[DOUBLING_CUBE])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let cube = on(&s, P0, &DOUBLING_CUBE);
    let i = s
        .abilities_of(cube)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let paid = Payment::from_pool().with_pool(vec![0, 1, 2]);
    let s = activate(&s, P0, cube, i, vec![], paid).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 4);
}
