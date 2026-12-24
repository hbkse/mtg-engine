//! Assassin's Creed (ACR) blue cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn libraries(s: Scenario) -> Scenario {
    s.unknown_library(P0, 10).unknown_library(P1, 10)
}

fn creature(name: &str, types: &[&str]) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{1}",
        types,
        2,
        2,
    )
}

fn named(s: &GameState, name: &str) -> ObjectId {
    s.find_on_battlefield_named(P0, name).unwrap()
}

/// The trigger that just went on the stack, its targets chosen if asked.
fn targeting(s: &GameState, targets: Vec<Target>) -> GameState {
    match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(s, P0, targets),
        _ => s.clone(),
    }
}

fn freerunning() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Freerunning),
        ..Payment::from_pool()
    }
}

/// P0's postcombat main phase, an Assassin of theirs having hit P1.
fn after_an_assassin_hit(scenario: Scenario) -> GameState {
    let s = libraries(scenario.permanent(P0, creature("Killer", &["Assassin"]))).build();
    let s = hit_unblocked(&s, named(&s, "Killer"));
    advance_until(&s, |s| s.turn.step == Step::PostcombatMain)
}

#[test]
fn assassin_den_makes_it_unblockable_at_sorcery_speed() {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[ASSASSIN_DEN, BEAR_CUB])
        .battlefield(P0, &[ISLAND; 4])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lands = Payment::tap(&s.find_all_on_battlefield(P0, &ISLAND));
    let den = bf(&s, P0, &ASSASSIN_DEN);
    let i = ability_index(&s, den, "can't be blocked");
    let use_it = |s: &GameState, on| activate(s, P0, den, i, vec![obj(on)], lands.clone());
    assert!(use_it(&s, bf(&s, P1, &AIR_ELEMENTAL)).is_err());
    let combat = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(use_it(&combat, bear).is_err(), "only as a sorcery");
    let s = resolve_top(&use_it(&s, bear).unwrap());
    assert_eq!(pt(&s, bear), (3, 3));
    let s = attack(&to_declare_attackers(&s), P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step == Step::EndOfCombat
    });
    let air = bf(&s, P1, &AIR_ELEMENTAL);
    assert!(try_declare_blocks(&s, P1, &[(air, bear)]).is_err());
}

/// Assassin Gauntlet: the creature is optional, the opponent isn't.
#[test]
fn assassin_gauntlet_taps_the_opponents_creatures() {
    let s = plenty(libraries(Scenario::new()), P0)
        .battlefield(P0, &[BEAR_CUB, ORNITHOPTER])
        .battlefield(P1, &[AIR_ELEMENTAL, BEAR_CUB, SOL_RING])
        .hand(P0, &[ASSASSIN_GAUNTLET])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = play(&s, P0, &ASSASSIN_GAUNTLET, vec![]);
    let tapped = |s: &GameState| {
        s.permanents()
            .filter(|o| o.tapped)
            .map(|o| (o.controller, o.card.name.clone()))
            .collect::<Vec<_>>()
    };
    let none = resolve_top(&targeting(&s, vec![Target::Unchosen, Target::Player(P1)]));
    assert_eq!(tapped(&none).len(), 2);
    let s = resolve_top(&targeting(&s, vec![obj(bear), Target::Player(P1)]));
    assert!(
        tapped(&s)
            .iter()
            .all(|(p, name)| *p == P1 && name != "Sol Ring")
    );
    assert_eq!(tapped(&s).len(), 2);
    assert_eq!(pt(&s, bear), (3, 3));
    // "Draw a card, then discard a card."
    let s = resolve_top(&hit_unblocked(&s, bear));
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Ballad of the Black Flag: a historic card from among the milled ones.
#[test]
fn ballad_of_the_black_flag_mills_and_keeps_a_historic_card() {
    let s = plenty(Scenario::new(), P0)
        .library(P0, &[SOL_RING, BEAR_CUB, FOREST, ISLAND])
        .graveyard(P0, &[BONESPLITTER])
        .hand(P0, &[BALLAD_OF_THE_BLACK_FLAG])
        .build();
    let s = resolve_top(&play(&s, P0, &BALLAD_OF_THE_BLACK_FLAG, vec![]));
    assert_eq!(s.player(P0).library.len(), 1);
    let pick = |id| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![id],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(s.find_in_graveyard(P0, &BEAR_CUB).unwrap()).is_err());
    assert!(
        pick(s.find_in_graveyard(P0, &BONESPLITTER).unwrap()).is_err(),
        "not milled this way"
    );
    assert!(choose(&s, P0, vec![]).player(P0).hand.is_empty(), "you may");
    let s = pick(s.find_in_graveyard(P0, &SOL_RING).unwrap()).unwrap();
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
}

#[test]
fn ballad_of_the_black_flag_makes_historic_spells_cheaper_this_turn() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[BALLAD_OF_THE_BLACK_FLAG])
            .hand(P0, &[SURTR_FIERY_JOTUN, AIR_ELEMENTAL])
            .counters(P0, &BALLAD_OF_THE_BLACK_FLAG, CounterKind::lore(), 2),
        P0,
    );
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let casts = |s: &GameState, card: &OracleId, kind, n| {
        let mut s = s.clone();
        s.players[0].mana_pool.add(kind, n);
        try_cast(&s, P0, card, vec![], Payment::from_pool()).is_ok()
    };
    assert!(casts(&s, &SURTR_FIERY_JOTUN, ManaType::Red, 3));
    assert!(
        !casts(&s, &AIR_ELEMENTAL, ManaType::Blue, 4),
        "not historic"
    );
    let next = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(
        !casts(&next, &SURTR_FIERY_JOTUN, ManaType::Red, 3),
        "that turn"
    );
}

#[test]
fn brotherhood_spy_needs_a_legendary_assassin() {
    let combat = |legend: CardDefinition| {
        let s = libraries(Scenario::new())
            .battlefield(P0, &[BROTHERHOOD_SPY])
            .battlefield(P1, &[BEAR_CUB])
            .permanent(P0, legend)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.step == Step::BeginningOfCombat && s.priority.is_some()
        });
        resolve_stack(&s)
    };
    let s = combat(creature("Ezio", &["Assassin"]).legendary());
    let spy = bf(&s, P0, &BROTHERHOOD_SPY);
    assert_eq!(pt(&s, spy), (2, 3));
    let s = attack(&to_declare_attackers(&s), P0, &[spy], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step == Step::EndOfCombat
    });
    assert!(try_declare_blocks(&s, P1, &[(bf(&s, P1, &BEAR_CUB), spy)]).is_err());
    for other in [
        creature("Ezio", &["Assassin"]),
        creature("Leo", &["Human"]).legendary(),
    ] {
        let s = combat(other);
        assert_eq!(pt(&s, bf(&s, P0, &BROTHERHOOD_SPY)), (1, 3));
    }
}

/// Crystal Skull, Isu Spyglass: historic cards only, on top only.
#[test]
fn crystal_skull_plays_historic_cards_from_the_top() {
    let top = |card: CardDefinition| {
        plenty(Scenario::new(), P0)
            .battlefield(P0, &[CRYSTAL_SKULL_ISU_SPYGLASS])
            .card_in_library(P0, card)
            .library(P0, &[SOL_RING])
            .build()
    };
    let cast_top =
        |s: &GameState, payment| cast_from(s, P0, s.player(P0).library[0], vec![], payment);
    let s = top(creature("Bear", &["Bear"]));
    assert!(cast_top(&s, Payment::from_pool()).is_err(), "not historic");
    let second = s.player(P0).library[1];
    assert!(cast_from(&s, P0, second, vec![], Payment::from_pool()).is_err());
    let s = top(creature("Hero", &["Human"]).legendary());
    assert!(cast_top(&s, Payment::from_pool()).is_ok());
    // Lands: legendary ones.
    let land = |card: &OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[CRYSTAL_SKULL_ISU_SPYGLASS])
            .library(P0, std::slice::from_ref(card))
            .build();
        let id = s.player(P0).library[0];
        apply(&s, GameAction::play_land(P0, id).build(), &ApplyFlags::NONE).is_ok()
    };
    assert!(!land(&FOREST));
    assert!(land(&ABSTERGO_ENTERTAINMENT));
}

/// Ruling: a historic card with morph can't be cast face down this way: the
/// spell wouldn't be historic (rule 708.4).
#[test]
fn crystal_skull_doesnt_cast_face_down() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CRYSTAL_SKULL_ISU_SPYGLASS])
        .library(P0, &[AKROMA_ANGEL_OF_FURY])
        .build();
    let akroma = s.player(P0).library[0];
    let morph = Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    };
    assert!(cast_from(&s, P0, akroma, vec![], morph).is_err());
    assert!(cast_from(&s, P0, akroma, vec![], Payment::from_pool()).is_ok());
}

#[test]
fn desynchronization_returns_what_isnt_historic() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FOREST, BEAR_CUB, SOL_RING])
        .battlefield(
            P1,
            &[
                AIR_ELEMENTAL,
                ISAMARU_HOUND_OF_KONDA,
                BALLAD_OF_THE_BLACK_FLAG,
            ],
        )
        .hand(P0, &[DESYNCHRONIZATION])
        .build();
    let s = play(&s, P0, &DESYNCHRONIZATION, vec![]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &AIR_ELEMENTAL).is_some());
    bf(&s, P0, &FOREST);
    bf(&s, P0, &SOL_RING);
    bf(&s, P1, &ISAMARU_HOUND_OF_KONDA);
    bf(&s, P1, &BALLAD_OF_THE_BLACK_FLAG);
}

#[test]
fn eagle_vision_for_its_freerunning_cost() {
    let mut s = after_an_assassin_hit(Scenario::new().hand(P0, &[EAGLE_VISION]));
    s.players[0].mana_pool.add(ManaType::Blue, 2);
    assert!(try_cast(&s, P0, &EAGLE_VISION, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(&s, P0, &EAGLE_VISION, vec![], freerunning()));
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Escape Detection's freerunning cost is a blue creature, no mana.
#[test]
fn escape_detection_returning_a_blue_creature() {
    let s = after_an_assassin_hit(
        Scenario::new()
            .battlefield(P0, &[MERFOLK_LOOTER, BEAR_CUB])
            .battlefield(P1, &[AIR_ELEMENTAL])
            .hand(P0, &[ESCAPE_DETECTION]),
    );
    let air = obj(bf(&s, P1, &AIR_ELEMENTAL));
    let paying = |id| {
        let payment = Payment {
            additional: vec![AdditionalCost::Return(id)],
            ..freerunning()
        };
        try_cast(&s, P0, &ESCAPE_DETECTION, vec![air], payment)
    };
    assert!(try_cast(&s, P0, &ESCAPE_DETECTION, vec![air], freerunning()).is_err());
    assert!(paying(bf(&s, P0, &BEAR_CUB)).is_err(), "not blue");
    let s = paying(bf(&s, P0, &MERFOLK_LOOTER)).unwrap();
    assert!(s.find_in_hand(P0, &MERFOLK_LOOTER).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &AIR_ELEMENTAL).is_some());
    assert_eq!(s.player(P0).hand.len(), 2, "the Looter and a card drawn");
}

/// Leonardo da Vinci: X is fixed as the ability resolves.
#[test]
fn leonardo_da_vinci_sizes_thopters() {
    let s = plenty(libraries(Scenario::new()), P0)
        .battlefield(P0, &[LEONARDO_DA_VINCI, ORNITHOPTER, BEAR_CUB])
        .hand(P0, &[FOREST, ISLAND, OPT])
        .build();
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let s = resolve_top(&use_ability(&s, P0, &LEONARDO_DA_VINCI, "X/X", vec![]).unwrap());
    assert_eq!(pt(&s, thopter), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2));
    let s = play_land(&s, P0, &FOREST);
    assert_eq!(pt(&s, thopter), (3, 3), "the number of cards then");
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(pt(&s, thopter), (0, 2));
}

/// Leonardo da Vinci: a discarded artifact comes back as a Thopter.
#[test]
fn leonardo_da_vinci_builds_the_discarded_artifact() {
    let s = plenty(libraries(Scenario::new()), P0)
        .battlefield(P0, &[LEONARDO_DA_VINCI])
        .hand(P0, &[SOL_RING, FOREST])
        .build();
    let s = resolve_top(&use_ability(&s, P0, &LEONARDO_DA_VINCI, "Draw a card", vec![]).unwrap());
    let land = choose(&s, P0, vec![s.find_in_hand(P0, &FOREST).unwrap()]);
    assert!(land.find_in_graveyard(P0, &FOREST).is_some(), "stays there");
    assert_eq!(land.permanents().count(), 1);
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &SOL_RING).unwrap()]);
    exiled(&s, &SOL_RING);
    let ring = s.find_on_battlefield_named(P0, "Sol Ring").unwrap();
    assert_eq!(pt(&s, ring), (0, 2));
    assert!(s.has_keyword(ring, Keyword::Flying));
    let is = s.characteristics(ring).unwrap();
    assert!(is.has_subtype("Thopter"));
    assert!(is.types.contains(&CardType::Creature));
    assert!(is.types.contains(&CardType::Artifact));
    assert_eq!(s.abilities_of(ring).len(), 2, "its mana ability and flying");
}

/// Loyal Inventor: to the hand with an Assassin, on top without.
#[test]
fn loyal_inventor_finds_an_artifact() {
    let enter = |board: Vec<CardDefinition>| {
        let scenario = plenty(Scenario::new(), P0)
            .library(P0, &[FOREST, SOL_RING, ISLAND])
            .hand(P0, &[LOYAL_INVENTOR]);
        let s = board.into_iter().fold(scenario, |s, c| s.permanent(P0, c));
        resolve_top(&play(&s.build(), P0, &LOYAL_INVENTOR, vec![]))
    };
    let find = |s: &GameState| {
        let s = option(s, P0, 1);
        choose(&s, P0, vec![find_in_library(&s, P0, &SOL_RING).unwrap()])
    };
    let s = find(&enter(vec![creature("Killer", &["Assassin"])]));
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    let alone = enter(vec![]);
    let s = find(&alone);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(
        find_in_library(&s, P0, &SOL_RING),
        Some(s.player(P0).library[0])
    );
    assert_eq!(option(&alone, P0, 0).player(P0).library.len(), 3, "you may");
}

#[test]
fn hookblade_veteran_flies_on_your_turn() {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[HOOKBLADE_VETERAN])
        .build();
    let id = bf(&s, P0, &HOOKBLADE_VETERAN);
    assert!(s.has_keyword(id, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.has_keyword(id, Keyword::Flying));
}

/// Tranquilize, on a creature already tapped (ruling).
#[test]
fn tranquilize_stuns_a_tapped_creature() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield_tapped(P1, &[AIR_ELEMENTAL])
        .hand(P0, &[TRANQUILIZE])
        .build();
    let yours = obj(bf(&s, P0, &BEAR_CUB));
    assert!(try_cast(&s, P0, &TRANQUILIZE, vec![yours], Payment::from_pool()).is_err());
    let air = bf(&s, P1, &AIR_ELEMENTAL);
    let s = play(&s, P0, &TRANQUILIZE, vec![obj(air)]);
    assert!(s.object(air).unwrap().tapped);
    assert_eq!(
        s.object(air)
            .unwrap()
            .counter(&CounterKind::Named("stun".into())),
        3
    );
}

/// Become Anonymous: "exile target nontoken creature you own and the top two
/// cards of your library in a face-down pile, shuffle that pile, then cloak
/// those cards. They enter tapped": three face-down creatures with ward {2}.
#[test]
fn become_anonymous_hides_a_creature_among_three() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BECOME_ANONYMOUS])
        .library(P0, &[ISLAND, GRIZZLY_BEARS, FOREST])
        .build();
    let card = s.find_in_hand(P0, &BECOME_ANONYMOUS).unwrap();
    let theirs = vec![obj(bf(&s, P1, &BEAR_CUB))];
    assert!(cast_from(&s, P0, card, theirs, Payment::from_pool()).is_err());
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = play(&s, P0, &BECOME_ANONYMOUS, vec![obj(giant)]);
    let hidden = s.permanents_controlled_by(P0);
    let mut names: Vec<String> = hidden
        .iter()
        .map(|id| {
            let o = s.object(*id).unwrap();
            assert!(o.face_down && o.tapped);
            assert_eq!(pt(&s, *id), (2, 2));
            assert_eq!(s.abilities_of(*id).len(), 1, "ward");
            o.card.name.to_string()
        })
        .collect();
    names.sort();
    assert_eq!(names, ["Grizzly Bears", "Hill Giant", "Island"]);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Evie Frye: "{1}, {T}: Draw a card, then discard a card. When you discard
/// a creature card this way, target creature you control can't be blocked
/// this turn."
#[test]
fn evie_frye_loots_past_blockers() {
    let s = plenty(libraries(Scenario::new()), P0)
        .battlefield(P0, &[EVIE_FRYE, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GRIZZLY_BEARS, FOREST])
        .build();
    let s = resolve_top(&use_ability(&s, P0, &EVIE_FRYE, "Draw a card", vec![]).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    let discarded = |card: &OracleId| {
        let card = s.find_in_hand(P0, card).unwrap();
        choose(&s, P0, vec![card])
    };
    let land = discarded(&FOREST);
    assert!(land.pending.is_none() && land.stack.is_empty());
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&targeting(&discarded(&GRIZZLY_BEARS), vec![obj(giant)]));
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[giant], P1));
    let block = [(bf(&s, P1, &BEAR_CUB), giant)];
    assert!(try_declare_blocks(&s, P1, &block).is_err());
}

/// Evie Frye, partner with Jacob Frye (702.124j): "target player may search
/// their library for a card named [Jacob Frye], reveal it, put it into their
/// hand, then shuffle."
#[test]
fn evie_frye_calls_jacob() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[EVIE_FRYE])
        .library(P0, &[ISLAND, JACOB_FRYE, ISLAND])
        .build();
    let s = play(&s, P0, &EVIE_FRYE, vec![]);
    let asked = resolve_top(&targeting(&s, vec![Target::Player(P0)]));
    let declined = option(&asked, P0, 0);
    assert!(declined.find_in_hand(P0, &JACOB_FRYE).is_none());
    let s = option(&asked, P0, 1);
    let jacob = find_in_library(&s, P0, &JACOB_FRYE).unwrap();
    let s = choose(&s, P0, vec![jacob]);
    assert!(s.find_in_hand(P0, &JACOB_FRYE).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}
