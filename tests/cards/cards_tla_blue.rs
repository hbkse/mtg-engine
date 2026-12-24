//! Behaviour tests for the blue Avatar: The Last Airbender (TLA) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn waterbend(ids: Vec<ObjectId>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Waterbend(ids)],
        ..Payment::from_pool()
    }
}

/// Benevolent River Spirit: its additional cost waterbend {5} is paid by
/// tapping creatures and mana; it enters and scries 2.
#[test]
fn benevolent_river_spirit_waterbends_as_it_is_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, LLANOWAR_ELVES, SAVANNAH_LIONS])
        .hand(P0, &[BENEVOLENT_RIVER_SPIRIT])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let creatures: Vec<ObjectId> = s.permanents().map(|o| o.id).collect();
    let s = cast(
        &s,
        P0,
        &BENEVOLENT_RIVER_SPIRIT,
        vec![],
        waterbend(creatures.clone()),
    );
    assert!(creatures.iter().all(|id| s.object(*id).unwrap().tapped));
    assert_eq!(
        s.player(P0).mana_pool.total(),
        0,
        "{{U}}{{U}}{{2}} with mana"
    );
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &BENEVOLENT_RIVER_SPIRIT)
            .is_some()
    );
    assert_eq!(s.stack.len(), 1, "the scry trigger");
}

/// Without enough to pay the waterbend cost, it can't be cast.
#[test]
fn benevolent_river_spirit_needs_its_waterbend_cost() {
    let s = Scenario::new()
        .hand(P0, &[BENEVOLENT_RIVER_SPIRIT])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let err = try_cast(
        &s,
        P0,
        &BENEVOLENT_RIVER_SPIRIT,
        vec![],
        Payment::from_pool(),
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");
}

/// Geyser Leaper: waterbend {4}: draw a card, then discard a card; it can
/// tap itself to help.
#[test]
fn geyser_leaper_loots_with_waterbend() {
    let s = Scenario::new()
        .battlefield(P0, &[GEYSER_LEAPER, BEAR_CUB])
        .library(P0, &[ISLAND])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let leaper = s.find_on_battlefield(P0, &GEYSER_LEAPER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = activate(&s, P0, leaper, 1, vec![], waterbend(vec![leaper, bear])).unwrap();
    assert!(s.object(leaper).unwrap().tapped);
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Casts and resolves Quick Study ("Draw two cards."), so player 0 draws
/// their second card this turn.
fn draw_two_with_quick_study(s: &GameState) -> GameState {
    resolve_top(&cast(s, P0, &QUICK_STUDY, vec![], Payment::from_pool()))
}

/// The permanents `player` controls named `name`.
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Giant Koi: waterbend {3} (a creature tapped for {1}): it can't be
/// blocked this turn.
#[test]
fn giant_koi_waterbends_to_be_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[GIANT_KOI, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let koi = s.find_on_battlefield(P0, &GIANT_KOI).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, koi, "Waterbend {3}");
    let s = activate(&s, P0, koi, i, vec![], waterbend(vec![bear])).unwrap();
    assert!(s.object(bear).unwrap().tapped);
    assert!(!s.cant_be_blocked(koi));
    let s = resolve_top(&s);
    assert!(s.cant_be_blocked(koi));
    assert!(!s.object(koi).unwrap().tapped);
}

/// Giant Koi's islandcycling {2} finds an Island.
#[test]
fn giant_koi_islandcycles() {
    let s = Scenario::new()
        .hand(P0, &[GIANT_KOI])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let koi = s.find_in_hand(P0, &GIANT_KOI).unwrap();
    let i = s
        .abilities_of(koi)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, koi, i, vec![], Payment::from_pool()).unwrap());
    let island = s.player(P0).library[1];
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &GIANT_KOI).is_some());
}

/// Gran-Gran: attacking taps her, and she loots.
#[test]
fn gran_gran_loots_when_she_becomes_tapped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRAN_GRAN])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .build();
    let gran = s.find_on_battlefield(P0, &GRAN_GRAN).unwrap();
    let s = attack(&s, P0, &[gran], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

fn gran_gran(lessons: usize, spell: OracleId) -> GameState {
    Scenario::new()
        .battlefield(P0, &[GRAN_GRAN])
        .graveyard(P0, &vec![ITLL_QUENCH_YA; lessons])
        .hand(P0, &[spell])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build()
}

/// With three Lesson cards in your graveyard, noncreature spells cost {1}
/// less: Quick Study for {1}{U}.
#[test]
fn gran_gran_reduces_noncreature_spells_with_three_lessons() {
    let s = gran_gran(3, QUICK_STUDY);
    let s = resolve_top(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// With two Lessons there's no reduction, and a creature spell never gets one.
#[test]
fn gran_gran_needs_three_lessons_and_a_noncreature_spell() {
    let s = gran_gran(2, QUICK_STUDY);
    assert!(try_cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()).is_err());
    let s = gran_gran(3, IGUANA_PARROT);
    assert!(try_cast(&s, P0, &IGUANA_PARROT, vec![], Payment::from_pool()).is_err());
}

/// Honest Work: the enchanted creature is tapped, loses its counters and
/// abilities, and is a 1/1 Citizen named Humble Merchant with "{T}: Add {C}".
#[test]
fn honest_work_makes_a_humble_merchant() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[HONEST_WORK])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HONEST_WORK,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the enters trigger");
    let s = resolve_top(&s);
    assert!(s.object(angel).unwrap().tapped);
    assert_eq!(plus_counters(&s, angel), 0);
    assert_eq!(face_name(&s, angel), "Humble Merchant");
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(1), Some(1)));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    let subtypes = s.characteristics(angel).unwrap().subtypes;
    assert_eq!(subtypes, vec!["Citizen".to_string()]);
    let abilities = s.abilities_of(angel);
    assert_eq!(abilities.len(), 1);
    assert!(matches!(&abilities[0], Ability::Activated(a) if a.mana_ability));
}

/// It enchants only a creature an opponent controls.
#[test]
fn honest_work_needs_an_opponents_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[HONEST_WORK])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &HONEST_WORK,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Iguana Parrot: flying, vigilance and prowess.
#[test]
fn iguana_parrot_has_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[IGUANA_PARROT])
        .hand(P0, &[OCTOPUS_FORM])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let parrot = s.find_on_battlefield(P0, &IGUANA_PARROT).unwrap();
    assert!(s.has_keyword(parrot, Keyword::Flying));
    assert!(s.has_keyword(parrot, Keyword::Vigilance));
    let s = cast(
        &s,
        P0,
        &OCTOPUS_FORM,
        vec![Target::Object(parrot)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(parrot), Some(4), "prowess and Octopus Form");
}

/// Invasion Submersible: as it enters, it returns up to one other target
/// nonland permanent to its owner's hand; it isn't a creature.
#[test]
fn invasion_submersible_bounces_a_permanent() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[INVASION_SUBMERSIBLE])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_SUBMERSIBLE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    let sub = s.find_on_battlefield(P0, &INVASION_SUBMERSIBLE).unwrap();
    assert_eq!(s.power(sub), None);
}

/// Its exhaust ability (waterbend {3}) makes it a 3/3 artifact creature for
/// good, once.
#[test]
fn invasion_submersible_exhausts_into_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[INVASION_SUBMERSIBLE])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let sub = s.find_on_battlefield(P0, &INVASION_SUBMERSIBLE).unwrap();
    let i = ability_index(&s, sub, "Exhaust");
    let s = resolve_top(&activate(&s, P0, sub, i, vec![], waterbend(vec![])).unwrap());
    assert_eq!((s.power(sub), s.toughness(sub)), (Some(3), Some(3)));
    assert!(s.characteristics(sub).unwrap().has_type(CardType::Artifact));
    assert!(activate(&s, P0, sub, i, vec![], waterbend(vec![])).is_err());
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.power(sub), Some(3), "no duration");
}

fn quench_study() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[QUICK_STUDY, ITLL_QUENCH_YA])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool());
    let study = spell_at(&s, 0);
    resolve_top(&cast(
        &s,
        P0,
        &ITLL_QUENCH_YA,
        vec![Target::Object(study)],
        Payment::from_pool(),
    ))
}

/// It'll Quench Ya!: the spell is countered unless its controller pays {2}.
#[test]
fn itll_quench_ya_counters_unless_paid() {
    let s = pay(&quench_study(), P0, None);
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &QUICK_STUDY).is_some());
}

/// Paying {2}, the spell resolves.
#[test]
fn itll_quench_ya_paid_for() {
    let s = pay(&quench_study(), P0, Some(Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
}

fn katara_at_end_step(tapped: bool) -> GameState {
    let s = Scenario::new().step(Step::PostcombatMain);
    let s = if tapped {
        s.battlefield_tapped(P0, &[KATARA_BENDING_PRODIGY])
    } else {
        s.battlefield(P0, &[KATARA_BENDING_PRODIGY])
    };
    advance_until(&s.build(), |s| s.turn.step == Step::End)
}

/// Katara: at your end step, if she's tapped, a +1/+1 counter.
#[test]
fn katara_grows_at_end_step_if_tapped() {
    let s = katara_at_end_step(true);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let katara = s.find_on_battlefield(P0, &KATARA_BENDING_PRODIGY).unwrap();
    assert_eq!(plus_counters(&s, katara), 1);
}

/// Untapped, nothing triggers.
#[test]
fn katara_untapped_doesnt_grow() {
    assert!(katara_at_end_step(false).stack.is_empty());
}

/// Waterbend {6}: draw a card.
#[test]
fn katara_waterbends_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[KATARA_BENDING_PRODIGY, BEAR_CUB])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let katara = s.find_on_battlefield(P0, &KATARA_BENDING_PRODIGY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, katara, "Waterbend {6}");
    let s = resolve_top(&activate(&s, P0, katara, i, vec![], waterbend(vec![bear])).unwrap());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Knowledge Seeker: a +1/+1 counter on your second draw; dying, a Clue.
#[test]
fn knowledge_seeker_grows_and_leaves_a_clue() {
    let s = Scenario::new()
        .battlefield(P0, &[KNOWLEDGE_SEEKER])
        .hand(P0, &[QUICK_STUDY, LIGHTNING_BOLT])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let seeker = s.find_on_battlefield(P0, &KNOWLEDGE_SEEKER).unwrap();
    assert!(s.has_keyword(seeker, Keyword::Vigilance));
    let s = resolve_top(&draw_two_with_quick_study(&s));
    assert_eq!(plus_counters(&s, seeker), 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(seeker)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &KNOWLEDGE_SEEKER).is_some());
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Clue Token").len(), 1);
}

/// The Legend of Kuruk: chapter I scries 2, then draws a card.
#[test]
fn the_legend_of_kuruk_scries_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[THE_LEGEND_OF_KURUK_AVATAR_KURUK])
        .library(P0, &[ISLAND, FOREST, PLAINS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_LEGEND_OF_KURUK_AVATAR_KURUK,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "chapter I");
    let s = keep_all(&resolve_top(&s));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Chapter III exiles the Saga and returns it transformed: Avatar Kuruk,
/// a new 4/3 object, not sacrificed as a finished Saga.
#[test]
fn the_legend_of_kuruk_becomes_avatar_kuruk() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[THE_LEGEND_OF_KURUK_AVATAR_KURUK])
        .counters(
            P0,
            &THE_LEGEND_OF_KURUK_AVATAR_KURUK,
            CounterKind::lore(),
            1,
        )
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let saga = s
        .find_on_battlefield(P0, &THE_LEGEND_OF_KURUK_AVATAR_KURUK)
        .unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::PrecombatMain);
    let s = resolve_top(&s);
    let kuruk = s
        .find_on_battlefield(P0, &THE_LEGEND_OF_KURUK_AVATAR_KURUK)
        .unwrap();
    assert_ne!(kuruk, saga);
    assert_eq!(face_name(&s, kuruk), "Avatar Kuruk");
    assert_eq!((s.power(kuruk), s.toughness(kuruk)), (Some(4), Some(3)));
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(
        s.find_on_battlefield(P0, &THE_LEGEND_OF_KURUK_AVATAR_KURUK)
            .is_some()
    );
}

/// Avatar Kuruk: whenever you cast a spell, a 1/1 Spirit token.
#[test]
fn avatar_kuruk_makes_a_spirit_for_each_spell() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[THE_LEGEND_OF_KURUK_AVATAR_KURUK])
        .hand(P0, &[OPT])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let spirits = named(&s, P0, "Spirit Token");
    assert_eq!(spirits.len(), 1);
    assert_eq!(s.power(spirits[0]), Some(1));
}

/// Exhaust — waterbend {20}: an extra turn after this one, once.
#[test]
fn avatar_kuruk_waterbends_for_an_extra_turn() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[THE_LEGEND_OF_KURUK_AVATAR_KURUK])
        .mana(P0, ManaType::Colorless, 40)
        .build();
    let kuruk = s
        .find_on_battlefield(P0, &THE_LEGEND_OF_KURUK_AVATAR_KURUK)
        .unwrap();
    let i = ability_index(&s, kuruk, "Waterbend {20}");
    let s = resolve_top(&activate(&s, P0, kuruk, i, vec![], waterbend(vec![])).unwrap());
    assert_eq!(
        s.turn
            .extra_turns
            .iter()
            .map(|t| t.player)
            .collect::<Vec<_>>(),
        vec![P0]
    );
    assert!(activate(&s, P0, kuruk, i, vec![], waterbend(vec![])).is_err());
}

fn lost_days() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .library(P1, &[FOREST, FOREST])
        .hand(P0, &[LOST_DAYS])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LOST_DAYS,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    (s, bear)
}

fn library_names(s: &GameState, p: PlayerId) -> Vec<String> {
    s.player(p)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect()
}

/// Lost Days: the owner puts the creature second from the top (option 0);
/// you create a Clue.
#[test]
fn lost_days_second_from_the_top() {
    let (s, _) = lost_days();
    let s = option(&s, P1, 0);
    assert_eq!(library_names(&s, P1), ["Forest", "Bear Cub", "Forest"]);
    assert_eq!(named(&s, P0, "Clue Token").len(), 1);
}

/// Or on the bottom (option 1).
#[test]
fn lost_days_on_the_bottom() {
    let (s, _) = lost_days();
    let s = option(&s, P1, 1);
    assert_eq!(library_names(&s, P1), ["Forest", "Forest", "Bear Cub"]);
    assert_eq!(named(&s, P0, "Clue Token").len(), 1);
}

/// Master Pakku: becoming tapped (attacking), target player mills one card
/// per Lesson card in your graveyard.
#[test]
fn master_pakku_mills_by_lessons() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MASTER_PAKKU])
        .graveyard(P0, &[ITLL_QUENCH_YA, OCTOPUS_FORM, ISLAND])
        .library(P1, &[FOREST; 5])
        .build();
    let pakku = s.find_on_battlefield(P0, &MASTER_PAKKU).unwrap();
    let s = attack(&s, P0, &[pakku], P1);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P1).library.len(), 3);
}

/// The Mechanist: a noncreature spell makes a Clue; {T} makes an artifact
/// token a 3/1 flying Construct artifact creature until end of turn (the
/// Clue stays a Clue).
#[test]
fn the_mechanist_makes_clues_and_constructs() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_MECHANIST_AERIAL_ARTISAN, BEAR_CUB])
        .hand(P0, &[OCTOPUS_FORM])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let mechanist = s
        .find_on_battlefield(P0, &THE_MECHANIST_AERIAL_ARTISAN)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &OCTOPUS_FORM,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let clue = named(&s, P0, "Clue Token")[0];
    assert_eq!(s.power(clue), None);
    let i = ability_index(&s, mechanist, "Construct");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mechanist,
            i,
            vec![Target::Object(clue)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(clue), s.toughness(clue)), (Some(3), Some(1)));
    assert!(s.has_keyword(clue, Keyword::Flying));
    let c = s.characteristics(clue).unwrap();
    assert!(c.has_subtype("Clue") && c.has_subtype("Construct"));
    assert!(c.has_type(CardType::Artifact));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.power(clue), None);
}

/// A creature spell doesn't make a Clue.
#[test]
fn the_mechanist_ignores_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_MECHANIST_AERIAL_ARTISAN])
        .hand(P0, &[TIGER_SEAL])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast(&s, P0, &TIGER_SEAL, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// North Pole Patrol: {T}: untap another target permanent you control.
#[test]
fn north_pole_patrol_untaps_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[NORTH_POLE_PATROL])
        .battlefield_tapped(P0, &[ISLAND])
        .build();
    let patrol = s.find_on_battlefield(P0, &NORTH_POLE_PATROL).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let i = ability_index(&s, patrol, "Untap another");
    assert!(
        activate(
            &s,
            P0,
            patrol,
            i,
            vec![Target::Object(patrol)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            patrol,
            i,
            vec![Target::Object(island)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!s.object(island).unwrap().tapped);
    assert!(s.object(patrol).unwrap().tapped);
}

/// Waterbend {3}, {T}: tap target creature an opponent controls.
#[test]
fn north_pole_patrol_taps_an_opponents_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[NORTH_POLE_PATROL])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let patrol = s.find_on_battlefield(P0, &NORTH_POLE_PATROL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, patrol, "Waterbend {3}");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            patrol,
            i,
            vec![Target::Object(bear)],
            waterbend(vec![]),
        )
        .unwrap(),
    );
    assert!(s.object(bear).unwrap().tapped);
}

/// Octopus Form: +1/+1 and hexproof until end of turn, and untap it.
#[test]
fn octopus_form_pumps_protects_and_untaps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[OCTOPUS_FORM])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OCTOPUS_FORM,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(!s.object(bear).unwrap().tapped);
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Hexproof));
}

/// Otter-Penguin: on your second draw, +1/+2 and unblockable this turn.
#[test]
fn otter_penguin_on_the_second_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[OTTER_PENGUIN])
        .hand(P0, &[QUICK_STUDY])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let otter = s.find_on_battlefield(P0, &OTTER_PENGUIN).unwrap();
    let s = draw_two_with_quick_study(&s);
    assert_eq!(s.stack.len(), 1, "only the second draw");
    let s = resolve_top(&s);
    assert_eq!((s.power(otter), s.toughness(otter)), (Some(3), Some(3)));
    assert!(s.cant_be_blocked(otter));
}

/// Rowdy Snowballers: entering, it taps an opponent's creature and puts a
/// stun counter on it.
#[test]
fn rowdy_snowballers_stuns() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ROWDY_SNOWBALLERS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROWDY_SNOWBALLERS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.object(bear).unwrap().tapped);
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::Named("stun".into())),
        1
    );
}

fn serpent(step: Step, graveyard: &[OracleId], mana: u32) -> GameState {
    Scenario::new()
        .step(step)
        .graveyard(P0, graveyard)
        .hand(P0, &[SERPENT_OF_THE_PASS])
        .mana(P0, ManaType::Blue, mana)
        .build()
}

/// Serpent of the Pass costs {1} less per noncreature, nonland card in your
/// graveyard (creatures and lands don't count).
#[test]
fn serpent_of_the_pass_costs_less() {
    let graveyard = [OPT, OPT, OPT, BEAR_CUB, ISLAND];
    let cast_it =
        |s: &GameState| try_cast(s, P0, &SERPENT_OF_THE_PASS, vec![], Payment::from_pool());
    assert!(cast_it(&serpent(Step::PrecombatMain, &graveyard, 3)).is_err());
    let s = resolve_top(&cast_it(&serpent(Step::PrecombatMain, &graveyard, 4)).unwrap());
    assert!(s.find_on_battlefield(P0, &SERPENT_OF_THE_PASS).is_some());
}

/// With three Lesson cards in your graveyard it can be cast as though it
/// had flash (in your upkeep); without, it can't.
#[test]
fn serpent_of_the_pass_has_flash_with_three_lessons() {
    let lessons = [ITLL_QUENCH_YA, OCTOPUS_FORM, LOST_DAYS];
    let s = serpent(Step::Upkeep, &lessons, 4);
    assert!(try_cast(&s, P0, &SERPENT_OF_THE_PASS, vec![], Payment::from_pool()).is_ok());
    let s = serpent(Step::Upkeep, &[OPT, OPT, OPT], 4);
    assert!(try_cast(&s, P0, &SERPENT_OF_THE_PASS, vec![], Payment::from_pool()).is_err());
}

/// Sokka's Haiku: counter target spell, draw, mill three, untap target land.
#[test]
fn sokkas_haiku_counters_draws_mills_and_untaps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[ISLAND])
        .hand(P0, &[QUICK_STUDY, SOKKAS_HAIKU])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool());
    let study = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOKKAS_HAIKU,
        vec![Target::Object(study), Target::Object(island)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &QUICK_STUDY).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(
        s.player(P0).graveyard.len(),
        5,
        "the two spells and three milled"
    );
    assert!(!s.object(island).unwrap().tapped);
}

/// Another Shrine, for The Spirit Oasis.
fn test_shrine() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-shrine"), "Test Shrine", "{1}")
        .with_subtypes(&["Shrine"])
}

/// The Spirit Oasis: entering, a card for each Shrine you control (itself
/// included).
#[test]
fn the_spirit_oasis_draws_for_each_shrine() {
    let s = Scenario::new()
        .permanent(P0, test_shrine())
        .hand(P0, &[THE_SPIRIT_OASIS])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_SPIRIT_OASIS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Whenever another Shrine you control enters, draw a card.
#[test]
fn the_spirit_oasis_draws_when_another_shrine_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_SPIRIT_OASIS])
        .card_in_hand(P0, test_shrine())
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let shrine = s.player(P0).hand[0];
    let s = resolve_top(&cast_from(&s, P0, shrine, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

fn teo_attacks(discard: &OracleId) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TEO_SPIRITED_GLIDER, BEAR_CUB])
        .hand(P0, &[OPT])
        .library(P0, &[ISLAND])
        .build();
    let teo = s.find_on_battlefield(P0, &TEO_SPIRITED_GLIDER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[teo, bear], P1);
    assert_eq!(s.stack.len(), 1, "once, however many flyers attack");
    let s = resolve_top(&s);
    let card = s.find_in_hand(P0, discard).unwrap();
    choose(&s, P0, vec![card])
}

/// Teo: a flyer attacking loots; discarding a nonland card, a +1/+1 counter
/// on target creature you control.
#[test]
fn teo_loots_and_rewards_a_nonland_discard() {
    let s = teo_attacks(&OPT);
    let teo = s.find_on_battlefield(P0, &TEO_SPIRITED_GLIDER).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(teo)]));
    assert_eq!(plus_counters(&s, teo), 1);
}

/// Discarding a land, nothing more.
#[test]
fn teo_land_discard_gives_no_counter() {
    let s = teo_attacks(&ISLAND);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Only creatures with flying attacking trigger it.
#[test]
fn teo_needs_a_flyer_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TEO_SPIRITED_GLIDER, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    assert!(s.stack.is_empty());
}

/// Tiger-Seal taps itself at the beginning of your upkeep.
#[test]
fn tiger_seal_taps_in_upkeep() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[TIGER_SEAL])
        .library(P0, &[ISLAND])
        .library(P1, &[ISLAND])
        .build();
    let seal = s.find_on_battlefield(P0, &TIGER_SEAL).unwrap();
    assert!(s.has_keyword(seal, Keyword::Vigilance));
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::Upkeep);
    let s = resolve_top(&s);
    assert!(s.object(seal).unwrap().tapped);
}

/// It untaps on your second draw of the turn.
#[test]
fn tiger_seal_untaps_on_the_second_draw() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[TIGER_SEAL])
        .hand(P0, &[QUICK_STUDY])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let seal = s.find_on_battlefield(P0, &TIGER_SEAL).unwrap();
    let s = resolve_top(&draw_two_with_quick_study(&s));
    assert!(!s.object(seal).unwrap().tapped);
}

/// Ty Lee (flash, cast in your upkeep): she taps up to one target creature,
/// which doesn't untap for as long as you control her.
#[test]
fn ty_lee_locks_a_creature_while_you_control_her() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[TY_LEE_CHI_BLOCKER, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TY_LEE_CHI_BLOCKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.object(bear).unwrap().tapped);
    assert!(s.doesnt_untap(bear));
    let ty_lee = s.find_on_battlefield(P0, &TY_LEE_CHI_BLOCKER).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(ty_lee)],
        Payment::from_pool(),
    );
    // Prowess first: a 3/2 still dies to 3 damage.
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_in_graveyard(P0, &TY_LEE_CHI_BLOCKER).is_some());
    assert!(!s.doesnt_untap(bear));
}

/// The Unagi of Kyoshi Island: an opponent's second draw of the turn draws
/// you two cards.
#[test]
fn the_unagi_draws_two_on_an_opponents_second_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_UNAGI_OF_KYOSHI_ISLAND])
        .hand(P0, &[REVERENT_HOWL])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &REVERENT_HOWL,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Ward—Waterbend {4}: an opponent's spell targeting it is countered
/// unless they pay.
#[test]
fn the_unagi_has_ward_waterbend() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THE_UNAGI_OF_KYOSHI_ISLAND])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let unagi = s
        .find_on_battlefield(P0, &THE_UNAGI_OF_KYOSHI_ISLAND)
        .unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(unagi)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the ward trigger");
    let s = pay(&resolve_top(&s), P1, None);
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

fn wan_shi_tong(x: u32) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[WAN_SHI_TONG_LIBRARIAN])
        .library(P0, &[ISLAND; 3])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, x)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &WAN_SHI_TONG_LIBRARIAN,
        vec![],
        x,
        Payment::from_pool(),
    ));
    resolve_top(&s)
}

/// Wan Shi Tong: X +1/+1 counters, then half X cards, rounded down.
#[test]
fn wan_shi_tong_enters_with_x_counters_and_draws_half() {
    let s = wan_shi_tong(4);
    let wan = s.find_on_battlefield(P0, &WAN_SHI_TONG_LIBRARIAN).unwrap();
    assert_eq!(plus_counters(&s, wan), 4);
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = wan_shi_tong(3);
    let wan = s.find_on_battlefield(P0, &WAN_SHI_TONG_LIBRARIAN).unwrap();
    assert_eq!(plus_counters(&s, wan), 3);
    assert_eq!(s.player(P0).hand.len(), 1, "rounded down");
}

/// Whenever an opponent searches their library: a +1/+1 counter and a card.
#[test]
fn wan_shi_tong_grows_when_an_opponent_searches() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[WAN_SHI_TONG_LIBRARIAN])
        .battlefield(P1, &[EVOLVING_WILDS])
        .library(P0, &[ISLAND])
        .library(P1, &[FOREST])
        .build();
    let wan = s.find_on_battlefield(P0, &WAN_SHI_TONG_LIBRARIAN).unwrap();
    let wilds = s.find_on_battlefield(P1, &EVOLVING_WILDS).unwrap();
    let s = resolve_top(&activate(&s, P1, wilds, 0, vec![], Payment::from_pool()).unwrap());
    let forest = s.player(P1).library[0];
    let s = choose(&s, P1, vec![forest]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, wan), 1);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Waterbender Ascension ------------------------------------------------

/// A Bear Cub attacks P1 unblocked with Waterbender Ascension holding
/// `quest` quest counters; the combat-damage trigger resolves.
fn ascension_hit(quest: u32) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WATERBENDER_ASCENSION, BEAR_CUB])
        .counters(
            P0,
            &WATERBENDER_ASCENSION,
            CounterKind::Named("quest".into()),
            quest,
        )
        .library(P0, &[ISLAND])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.player(P1).life, 18);
    resolve_top(&s)
}

fn quest_counters(s: &GameState) -> u32 {
    let ascension = s.find_on_battlefield(P0, &WATERBENDER_ASCENSION).unwrap();
    s.object(ascension)
        .unwrap()
        .counter(&CounterKind::Named("quest".into()))
}

/// Combat damage to a player adds a quest counter; below four, no card.
#[test]
fn waterbender_ascension_counts_hits() {
    let s = ascension_hit(0);
    assert_eq!(quest_counters(&s), 1);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// The fourth quest counter draws a card.
#[test]
fn waterbender_ascension_draws_at_four_counters() {
    let s = ascension_hit(3);
    assert_eq!(quest_counters(&s), 4);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Waterbend {4}: target creature can't be blocked this turn.
#[test]
fn waterbender_ascension_makes_a_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[WATERBENDER_ASCENSION, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let ascension = s.find_on_battlefield(P0, &WATERBENDER_ASCENSION).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let index = ability_index(&s, ascension, "Waterbend {4}");
    let s = activate(
        &s,
        P0,
        ascension,
        index,
        vec![Target::Object(bear)],
        waterbend(vec![]),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: lions,
                attacker: bear,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err(), "the Bear Cub can't be blocked");
}

// ----- Waterbending Scroll -----------------------------------------------------

fn scroll(islands: usize) -> Result<GameState, InvalidAction> {
    let s = Scenario::new()
        .battlefield(P0, &[WATERBENDING_SCROLL])
        .battlefield(P0, &vec![ISLAND; islands])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let scroll = s.find_on_battlefield(P0, &WATERBENDING_SCROLL).unwrap();
    activate(&s, P0, scroll, 0, vec![], Payment::from_pool())
}

/// {6}, {T}: draw a card, {1} less for each Island: with two, {4} pays.
#[test]
fn waterbending_scroll_costs_less_per_island() {
    let s = resolve_top(&scroll(2).unwrap());
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

#[test]
fn waterbending_scroll_without_islands_costs_six() {
    let err = scroll(0).unwrap_err();
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");
}

// ----- Watery Grasp ------------------------------------------------------------

fn grasp() -> GameState {
    Scenario::new()
        .battlefield_tapped(P1, &[BEAR_CUB])
        .attached(P0, &WATERY_GRASP, P1, &BEAR_CUB)
        .library(P1, &[FOREST])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 5)
        .build()
}

/// Enchanted creature doesn't untap during its controller's untap step.
#[test]
fn watery_grasp_keeps_the_creature_tapped() {
    let s = grasp();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.object(bear).unwrap().tapped);
}

/// Waterbend {5}: the enchanted creature's owner shuffles it into their
/// library; the Aura then goes to the graveyard (704.5m).
#[test]
fn watery_grasp_shuffles_the_creature_away() {
    let s = grasp();
    let aura = s.find_on_battlefield(P0, &WATERY_GRASP).unwrap();
    let index = ability_index(&s, aura, "Waterbend {5}");
    let s = activate(&s, P0, aura, index, vec![], waterbend(vec![])).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.player(P1).library.len(), 2);
    assert!(s.find_in_graveyard(P0, &WATERY_GRASP).is_some());
}

// ----- Yue, the Moon Spirit ----------------------------------------------------

fn yue() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[YUE_THE_MOON_SPIRIT])
        .hand(P0, &[OPT, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let yue = s.find_on_battlefield(P0, &YUE_THE_MOON_SPIRIT).unwrap();
    let index = ability_index(&s, yue, "Waterbend {5}");
    let s = activate(&s, P0, yue, index, vec![], waterbend(vec![])).unwrap();
    assert!(s.object(yue).unwrap().tapped);
    resolve_top(&s)
}

/// Waterbend {5}, {T}: cast a noncreature spell from hand for free (the
/// Bear Cub isn't a choice).
#[test]
fn yue_casts_a_noncreature_spell_for_free() {
    let s = yue();
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    let opt = s.find_in_hand(P0, &OPT).unwrap();
    assert_eq!(candidates, vec![opt]);
    let s = choose(&s, P0, vec![opt]);
    let s = cast_from(&s, P0, opt, vec![], free()).unwrap();
    assert_eq!(s.stack.len(), 1);
    assert!(s.find_in_hand(P0, &OPT).is_none());
}

/// "You may": choosing nothing casts nothing.
#[test]
fn yue_may_cast_nothing() {
    let s = choose(&yue(), P0, vec![]);
    assert!(s.stack.is_empty());
    assert!(s.find_in_hand(P0, &OPT).is_some());
}

fn lesson() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, LLANOWAR_ELVES])
        .hand(P0, &[WATERBENDING_LESSON])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    resolve_top(&cast(
        &s,
        P0,
        &WATERBENDING_LESSON,
        vec![],
        Payment::from_pool(),
    ))
}

/// Waterbending Lesson: draw three, then discard a card unless you
/// waterbend {2}: tapping two creatures pays it.
#[test]
fn waterbending_lesson_waterbend_to_keep_every_card() {
    let s = lesson();
    assert_eq!(s.player(P0).hand.len(), 3);
    let creatures: Vec<ObjectId> = s.permanents().map(|o| o.id).collect();
    let s = pay(&s, P0, Some(waterbend(creatures.clone())));
    assert!(creatures.iter().all(|id| s.object(*id).unwrap().tapped));
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Declining to waterbend, a card is discarded.
#[test]
fn waterbending_lesson_discards_without_waterbending() {
    let s = pay(&lesson(), P0, None);
    let island = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![island]);
    assert_eq!(s.player(P0).hand.len(), 2);
}

fn revival(tapped: bool) -> (GameState, Vec<ObjectId>) {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, LLANOWAR_ELVES, SAVANNAH_LIONS])
        .hand(P0, &[SPIRIT_WATER_REVIVAL])
        .graveyard(P0, &[FOREST, FOREST])
        .library(P0, &[ISLAND; 8])
        .mana(P0, ManaType::Blue, if tapped { 6 } else { 3 })
        .build();
    let creatures = s.permanents().map(|o| o.id).collect();
    (s, creatures)
}

/// Spirit Water Revival without its optional waterbend cost: draw two,
/// then it's exiled.
#[test]
fn spirit_water_revival_draws_two() {
    let (s, _) = revival(false);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPIRIT_WATER_REVIVAL,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.exile.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

/// With "you may waterbend {6}" paid (three creatures and {3}): the
/// graveyard is shuffled in, seven cards drawn, no maximum hand size.
#[test]
fn spirit_water_revival_waterbent() {
    let (s, creatures) = revival(true);
    let payment = Payment {
        additional: vec![
            AdditionalCost::OptionalCost,
            AdditionalCost::Waterbend(creatures.clone()),
        ],
        ..Payment::from_pool()
    };
    let s = cast(&s, P0, &SPIRIT_WATER_REVIVAL, vec![], payment);
    assert!(creatures.iter().all(|id| s.object(*id).unwrap().tapped));
    assert_eq!(
        s.player(P0).mana_pool.total(),
        0,
        "{{1}}{{U}}{{U}} and {{3}}"
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 7);
    assert_eq!(s.player(P0).graveyard.len(), 0);
    assert_eq!(s.player(P0).library.len(), 3);
}

/// The optional waterbend's permanents can't be named without paying it.
#[test]
fn spirit_water_revival_waterbend_needs_the_cost_chosen() {
    let (s, creatures) = revival(true);
    let err = try_cast(&s, P0, &SPIRIT_WATER_REVIVAL, vec![], waterbend(creatures)).unwrap_err();
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");
}

// ----- Accumulate Wisdom ------------------------------------------------------

fn wisdom(graveyard: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[ACCUMULATE_WISDOM])
        .graveyard(P0, graveyard)
        .library(P0, &[FOREST, ISLAND, PLAINS, SWAMP])
        .mana(P0, ManaType::Blue, 2)
        .build();
    resolve_top(&cast(
        &s,
        P0,
        &ACCUMULATE_WISDOM,
        vec![],
        Payment::from_pool(),
    ))
}

/// "Look at the top three cards of your library. Put one of those cards
/// into your hand and the rest on the bottom of your library in any order."
#[test]
fn accumulate_wisdom_takes_one_of_three() {
    let s = wisdom(&[]);
    let island = s.player(P0).library[1];
    let s = choose(&s, P0, vec![island]);
    // The other two go to the bottom in the order chosen.
    let s = if s.pending.is_some() {
        let rest = s.player(P0).library[..2].to_vec();
        choose(&s, P0, rest)
    } else {
        s
    };
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Swamp"
    );
    assert_eq!(s.player(P0).library.len(), 3);
}

/// "Put each of those cards into your hand instead if there are three or
/// more Lesson cards in your graveyard."
#[test]
fn accumulate_wisdom_takes_all_three_with_three_lessons() {
    let s = wisdom(&[AIRBENDING_LESSON, ROCKALANCHE, WATERBENDING_LESSON]);
    let top = s.player(P0).library[..3].to_vec();
    let s = choose(&s, P0, top);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Boomerang Basics -------------------------------------------------------

/// "Return target nonland permanent to its owner's hand. If you controlled
/// that permanent, draw a card."
#[test]
fn boomerang_basics_draws_for_your_own_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BOOMERANG_BASICS])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOOMERANG_BASICS,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// An opponent's permanent: bounced, no card drawn.
#[test]
fn boomerang_basics_bounces_an_opponents_permanent() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[BOOMERANG_BASICS])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOOMERANG_BASICS,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert!(s.player(P0).hand.is_empty());
}

// ----- Crashing Wave ----------------------------------------------------------

/// "As an additional cost to cast this spell, waterbend {X}. Tap up to X
/// target creatures, then distribute three stun counters among any number
/// of tapped creatures your opponents control."
#[test]
fn crashing_wave_taps_and_stuns() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, LLANOWAR_ELVES])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .battlefield_tapped(P1, &[GEYSER_LEAPER])
        .hand(P0, &[CRASHING_WAVE])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let mine: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0)
        .map(|o| o.id)
        .collect();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let leaper = s.find_on_battlefield(P1, &GEYSER_LEAPER).unwrap();
    let three = cast_from(
        &s,
        P0,
        s.find_in_hand(P0, &CRASHING_WAVE).unwrap(),
        vec![
            Target::Object(angel),
            Target::Object(lions),
            Target::Object(leaper),
        ],
        waterbend(mine.clone()),
    );
    assert!(three.is_err(), "at most X targets");
    let s = cast_x(
        &s,
        P0,
        &CRASHING_WAVE,
        vec![Target::Object(angel)],
        2,
        waterbend(mine.clone()),
    );
    assert!(mine.iter().all(|id| s.object(*id).unwrap().tapped));
    let s = resolve_top(&s);
    assert!(s.object(angel).unwrap().tapped);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::DistributeCounters { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a distribution, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2, "the tapped Angel and Leaper");
    let s = choose(&s, P0, vec![angel, angel, leaper]);
    let stun = CounterKind::Named("stun".into());
    assert_eq!(s.object(angel).unwrap().counter(&stun), 2);
    assert_eq!(s.object(leaper).unwrap().counter(&stun), 1);
    assert!(!s.object(lions).unwrap().tapped);
}

// ----- Ember Island Production ------------------------------------------------

/// "• Create a token that's a copy of target creature you control, except
/// it's not legendary and it's a 4/4 Hero in addition to its other types."
#[test]
fn ember_island_production_copies_your_creature_as_a_hero() {
    let s = Scenario::new()
        .battlefield(P0, &[MASTER_PIANDAO])
        .hand(P0, &[EMBER_ISLAND_PRODUCTION])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let piandao = s.find_on_battlefield(P0, &MASTER_PIANDAO).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &EMBER_ISLAND_PRODUCTION,
        vec![Target::Object(piandao)],
        Payment::from_pool(),
        Some(0),
    ));
    let copies = s.find_all_on_battlefield(P0, &MASTER_PIANDAO);
    assert_eq!(copies.len(), 2, "not legendary: no legend rule");
    let token = *copies.iter().find(|id| **id != piandao).unwrap();
    let c = s.characteristics(token).unwrap();
    assert!(!c.is_legendary());
    assert!(c.has_subtype("Hero") && c.has_subtype("Warrior"));
    assert_eq!(s.power(token), Some(4));
    assert!(s.has_keyword(token, Keyword::FirstStrike));
}

/// "• Create a token that's a copy of target creature an opponent controls,
/// except it's not legendary and it's a 2/2 Coward in addition to its other
/// types."
#[test]
fn ember_island_production_copies_an_opponents_creature_as_a_coward() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[EMBER_ISLAND_PRODUCTION])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &EMBER_ISLAND_PRODUCTION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(1),
    ));
    let token = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let c = s.characteristics(token).unwrap();
    assert!(c.has_subtype("Coward") && c.has_subtype("Angel"));
    assert_eq!(s.power(token), Some(2));
    assert_eq!(s.toughness(token), Some(2));
    assert!(s.has_keyword(token, Keyword::Flying));
}

// ----- First-Time Flyer -------------------------------------------------------

/// "This creature gets +1/+1 as long as there's a Lesson card in your
/// graveyard."
#[test]
fn first_time_flyer_grows_with_a_lesson_in_the_graveyard() {
    let s = Scenario::new().battlefield(P0, &[FIRST_TIME_FLYER]).build();
    let flyer = s.find_on_battlefield(P0, &FIRST_TIME_FLYER).unwrap();
    assert_eq!((s.power(flyer), s.toughness(flyer)), (Some(1), Some(2)));
    assert!(s.has_keyword(flyer, Keyword::Flying));
    let s = Scenario::new()
        .battlefield(P0, &[FIRST_TIME_FLYER])
        .graveyard(P0, &[AIRBENDING_LESSON])
        .graveyard(P1, &[ROCKALANCHE])
        .build();
    let flyer = s.find_on_battlefield(P0, &FIRST_TIME_FLYER).unwrap();
    assert_eq!((s.power(flyer), s.toughness(flyer)), (Some(2), Some(3)));
}

/// An opponent's Lesson doesn't count.
#[test]
fn first_time_flyer_ignores_an_opponents_lesson() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRST_TIME_FLYER])
        .graveyard(P1, &[ROCKALANCHE])
        .build();
    let flyer = s.find_on_battlefield(P0, &FIRST_TIME_FLYER).unwrap();
    assert_eq!(s.power(flyer), Some(1));
}

// ----- Flexible Waterbender ---------------------------------------------------

/// "Waterbend {3}: This creature has base power and toughness 5/2 until end
/// of turn."
#[test]
fn flexible_waterbender_becomes_five_two() {
    let s = Scenario::new()
        .battlefield(P0, &[FLEXIBLE_WATERBENDER, BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bender = s.find_on_battlefield(P0, &FLEXIBLE_WATERBENDER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, bender, "Waterbend {3}");
    let s = activate(&s, P0, bender, index, vec![], waterbend(vec![bender, bear])).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.power(bender), Some(5));
    assert_eq!(s.toughness(bender), Some(2));
    assert!(s.has_keyword(bender, Keyword::Vigilance));
}

// ----- Forecasting Fortune Teller ---------------------------------------------

/// "When this creature enters, create a Clue token."
#[test]
fn forecasting_fortune_teller_creates_a_clue() {
    let s = Scenario::new()
        .hand(P0, &[FORECASTING_FORTUNE_TELLER])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORECASTING_FORTUNE_TELLER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Clue Token").is_some());
}

// ----- Secret of Bloodbending -------------------------------------------------

fn bloodbending(mana: u32, payment: Payment) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[SECRET_OF_BLOODBENDING])
        .mana(P0, ManaType::Blue, mana)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let on = vec![Target::Player(P1)];
    let s = resolve_top(&cast(&s, P0, &SECRET_OF_BLOODBENDING, on, payment));
    assert_eq!(s.exile.len(), 1, "it exiles itself");
    s
}

/// Who decides for P1 in each of these steps of their next turn.
fn deciders(s: &GameState) -> Vec<PlayerId> {
    use mtg_engine::turn::Step;
    let mut now = s.clone();
    [
        Step::PrecombatMain,
        Step::BeginningOfCombat,
        Step::PostcombatMain,
    ]
    .into_iter()
    .map(|step| {
        now = advance_until(&now, |s| s.turn.number == 2 && s.turn.step == step);
        now.decides_for(P1)
    })
    .collect()
}

/// Only their next combat phase, without the additional cost.
#[test]
fn secret_of_bloodbending_controls_a_combat_phase() {
    let s = bloodbending(4, Payment::from_pool());
    assert_eq!(deciders(&s), [P1, P0, P1]);
}

/// The whole of their next turn, with it.
#[test]
fn secret_of_bloodbending_waterbent_controls_a_turn() {
    let payment = Payment {
        additional: vec![AdditionalCost::OptionalCost],
        ..Payment::from_pool()
    };
    let s = bloodbending(14, payment);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert_eq!(deciders(&s), [P0, P0, P0]);
}
