//! Behaviour tests for the multicolored Legends (LEG) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// A creature with these keywords and no mana cost.
fn plain(name: &str, power: i32, toughness: i32, keywords: &[Keyword]) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        &["Test"],
        power,
        toughness,
    )
    .with_keywords(keywords)
}

fn named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name).unwrap()
}

/// Whether a creature with these landwalks attacking P1, who controls these
/// lands, can be blocked while P0 controls `card`.
fn blocked_despite(card: &OracleId, keywords: &[Keyword], lands: &[OracleId]) -> bool {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(card))
        .permanent(P0, plain("Walker", 2, 2, keywords))
        .battlefield(P1, lands)
        .permanent(P1, plain("Ox", 2, 2, &[]))
        .build();
    let (walker, ox) = (named(&s, P0, "Walker"), named(&s, P1, "Ox"));
    let s = attack(&to_declare_attackers(&s), P0, &[walker], P1);
    try_declare_blocks(&to_declare_blockers(&s), P1, &[(ox, walker)]).is_ok()
}

/// Lord Magnus: plainswalk and forestwalk are both ignored, for every
/// creature that could block, not only Lord Magnus.
#[test]
fn lord_magnus_ignores_plainswalk_and_forestwalk() {
    use Keyword::{Forestwalk, Islandwalk, Plainswalk};
    assert!(blocked_despite(
        &LORD_MAGNUS,
        &[Plainswalk, Forestwalk],
        &[PLAINS, FOREST]
    ));
    assert!(!blocked_despite(&LORD_MAGNUS, &[Islandwalk], &[ISLAND]));
}

#[test]
fn stangg_and_the_twin_go_together() {
    let s = Scenario::new()
        .hand(P0, &[STANGG, MURDER])
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_stack(&cast(&s, P0, &STANGG, vec![], Payment::from_pool()));
    let s = Scenario::new().mana(P0, ManaType::Black, 3).add_to(&s);
    let twin = s.find_on_battlefield_named(P0, "Stangg Twin").unwrap();
    let stangg = bf(&s, P0, &STANGG);
    for victim in [stangg, twin] {
        let victim = vec![Target::Object(victim)];
        let s = resolve_stack(&cast(&s, P0, &MURDER, victim, Payment::from_pool()));
        assert_eq!(s.permanents().count(), 0);
    }
}

#[test]
fn rohgahh_defects_with_the_kobolds() {
    let s = at_upkeep_of(
        Scenario::new().battlefield(
            P0,
            &[ROHGAHH_OF_KHER_KEEP, KOBOLDS_OF_KHER_KEEP, GRIZZLY_BEARS],
        ),
        P0,
    );
    let rohgahh = bf(&s, P0, &ROHGAHH_OF_KHER_KEEP);
    let kobolds = bf(&s, P0, &KOBOLDS_OF_KHER_KEEP);
    assert_eq!(s.power(kobolds), Some(2));
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = pay(&s, P0, None);
    }
    for id in [rohgahh, kobolds] {
        let o = s.object(id).unwrap();
        assert_eq!((o.controller, o.tapped), (P1, true));
    }
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn halfdane_copies_a_creatures_size_until_the_next_upkeep_ends() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[HALFDANE])
            .battlefield(P1, &[CRAW_WURM]),
        P0,
    );
    let halfdane = bf(&s, P0, &HALFDANE);
    let wurm = Target::Object(bf(&s, P1, &CRAW_WURM));
    let mut s = resolve_top(&choose_targets(&s, P0, vec![wurm]));
    let size = |s: &GameState| (s.power(halfdane), s.toughness(halfdane));
    assert_eq!(size(&s), (Some(6), Some(4)));
    s = advance_until(&s, |s| s.turn.number == 4 && s.turn.step == Step::End);
    assert_eq!(size(&s), (Some(6), Some(4)));
}

#[test]
fn nebuchadnezzar_discards_the_named_cards_among_those_revealed() {
    let s = Scenario::new()
        .battlefield(P0, &[NEBUCHADNEZZAR])
        .hand(P1, &[SHOCK, SHOCK, TERROR])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let neb = bf(&s, P0, &NEBUCHADNEZZAR);
    let i = ability_index(&s, neb, "Choose a card name");
    let target = vec![Target::Player(P1)];
    let all = activate_x(&s, P0, neb, i, target.clone(), Payment::from_pool(), 3).unwrap();
    let all = name(&resolve_top(&all), P0, "Shock");
    assert_eq!(all.player(P1).hand.len(), 1);
    assert!(all.find_in_hand(P1, &TERROR).is_some());
    // Two of three revealed: one or both Shocks go.
    let two = activate_x(&s, P0, neb, i, target, Payment::from_pool(), 2).unwrap();
    let two = name(&resolve_top(&two), P0, "Shock");
    assert!([1, 2].contains(&two.player(P1).graveyard.len()));
}

#[test]
fn johan_stays_home_and_the_others_attack_untapped() {
    let s = Scenario::new()
        .battlefield(P0, &[JOHAN, GRIZZLY_BEARS])
        .build();
    let (johan, bears) = (bf(&s, P0, &JOHAN), bf(&s, P0, &GRIZZLY_BEARS));
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    for accept in [true, false] {
        let s = option(&s, P0, usize::from(accept));
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        assert_eq!(try_declare_attack(&s, P0, &[johan], P1).is_ok(), !accept);
        let s = attack(&s, P0, &[bears], P1);
        assert_eq!(s.object(bears).unwrap().tapped, !accept);
    }
}

#[test]
fn axelrod_gunnarson_drains_for_what_it_wounded() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AXELROD_GUNNARSON])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let (axelrod, bears) = (bf(&s, P0, &AXELROD_GUNNARSON), bf(&s, P1, &GRIZZLY_BEARS));
    let s = to_declare_blockers(&attack(&s, P0, &[axelrod], P1));
    let s = block(&s, P1, bears, axelrod);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let before = s.player(P1).life;
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, before - 1));
}

#[test]
fn hazezon_tamar_brings_warriors_and_takes_them_along() {
    let s = Scenario::new()
        .hand(P0, &[HAZEZON_TAMAR])
        .battlefield(P0, &[FOREST, PLAINS, MOUNTAIN])
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_stack(&cast(&s, P0, &HAZEZON_TAMAR, vec![], Payment::from_pool()));
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let warriors = |s: &GameState| s.permanents().filter(|o| o.card.is_token).count();
    assert_eq!(warriors(&s), 3);
    let s = Scenario::new()
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .add_to(&s);
    let hazezon = vec![Target::Object(bf(&s, P0, &HAZEZON_TAMAR))];
    let s = resolve_stack(&cast(&s, P0, &MURDER, hazezon, Payment::from_pool()));
    assert_eq!(warriors(&s), 0);
}

/// Ayesha Tanaka: an artifact's activated ability, unless its controller
/// pays {W}; no creature's.
#[test]
fn ayesha_tanaka_taxes_artifact_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[ROD_OF_RUIN, PRODIGAL_SORCERER])
        .battlefield(P1, &[AYESHA_TANAKA])
        .mana(P0, ManaType::White, 4)
        .build();
    let at = |s: &GameState| Target::Object(s.stack.last().unwrap().ability_id.unwrap());
    let face = vec![Target::Player(P1)];
    let ping = use_ability(&s, P0, &PRODIGAL_SORCERER, "1 damage", face.clone()).unwrap();
    let ping = act(&ping, GameAction::pass(P0));
    assert!(use_ability(&ping, P1, &AYESHA_TANAKA, "Counter", vec![at(&ping)]).is_err());
    let rod = use_ability(&s, P0, &ROD_OF_RUIN, "1 damage", face).unwrap();
    let rod = act(&rod, GameAction::pass(P0));
    let asked = use_ability(&rod, P1, &AYESHA_TANAKA, "Counter", vec![at(&rod)]).unwrap();
    let asked = resolve_top(&asked);
    let paid = resolve_stack(&pay(&asked, P0, Some(Payment::from_pool())));
    assert_eq!(paid.player(P1).life, 19);
    let declined = resolve_stack(&pay(&asked, P0, None));
    assert_eq!(declined.player(P1).life, 20);
}
