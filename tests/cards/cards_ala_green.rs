//! Behaviour tests for the green Shards of Alara (ALA) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Skullmulcher: devour 1; "draw a card for each creature it devoured".
/// The Forest isn't a candidate (creatures only).
#[test]
fn skullmulcher_draws_for_each_creature_it_devoured() {
    let s = Scenario::new()
        .hand(P0, &[SKULLMULCHER])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, FOREST])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 5)
        .build();
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&cast(&s, P0, &SKULLMULCHER, vec![], Payment::from_pool()));
    let Some(Decision::EnterSacrificing {
        object, candidates, ..
    }) = s.pending.clone()
    else {
        panic!("expected devour's choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2);
    let s = resolve_stack(&choose(&s, P0, candidates));
    assert_eq!(s.power(object), Some(5));
    assert_eq!(s.player(P0).hand.len(), hand - 1 + 2);
}

/// Sacellum Godspeaker: "{T}: Reveal any number of creature cards with
/// power 5 or greater from your hand. Add {G} for each card revealed this
/// way." Two big creature cards named with the activation add {G}{G}
/// (rule 605.3b); Grizzly Bears can't be revealed.
#[test]
fn sacellum_godspeaker_adds_green_for_each_big_creature_revealed() {
    let s = Scenario::new()
        .battlefield(P0, &[SACELLUM_GODSPEAKER])
        .hand(P0, &[CRAW_WURM, CRAW_WURM, GRIZZLY_BEARS])
        .turn(3)
        .build();
    let speaker = s.find_on_battlefield(P0, &SACELLUM_GODSPEAKER).unwrap();
    let option = queries::mana_sources(&s, P0)
        .into_iter()
        .find(|m| m.object == speaker)
        .unwrap();
    assert_eq!(option.choices.len(), 2);
    let naming = |objects: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::ManaAbilityChoice {
            source: speaker,
            ability: 0,
            objects,
        }],
        ..Payment::default()
    };
    let s2 = activate(&s, P0, speaker, 0, vec![], naming(option.choices.clone())).unwrap();
    assert_eq!(s2.player(P0).mana_pool.total(), 2);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(activate(&s, P0, speaker, 0, vec![], naming(vec![bears])).is_err());
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Answers P0's pending trigger targets / yes-no / card choices and
/// resolves the stack.
fn run(s: &GameState, yes: bool) -> GameState {
    let mut s = s.clone();
    for _ in 0..16 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(&s, P0, candidates.clone()),
            Some(_) => option(&s, P0, usize::from(yes)),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Algae Gharial: shroud, and a +1/+1 counter (may) whenever another
/// creature dies.
#[test]
fn algae_gharial_grows_and_has_shroud() {
    let s = Scenario::new()
        .battlefield(P0, &[ALGAE_GHARIAL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let g = bf(&s, P0, &ALGAE_GHARIAL);
    assert!(s.has_keyword(g, Keyword::Shroud));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = run(
        &cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ),
        true,
    );
    assert_eq!((s.power(g), s.toughness(g)), (Some(2), Some(2)));
}

/// Behemoth's Herald: sacrifice a red, a green and a white creature to fetch
/// Godsire.
#[test]
fn behemoths_herald_fetches_godsire() {
    let s = Scenario::new()
        .battlefield(P0, &[BEHEMOTHS_HERALD, BLOODTHORN_TAUNTER, AKRASAN_SQUIRE])
        .library(P0, &[GODSIRE])
        .mana(P0, ManaType::Green, 3)
        .build();
    let herald = bf(&s, P0, &BEHEMOTHS_HERALD);
    let red = bf(&s, P0, &BLOODTHORN_TAUNTER);
    let white = bf(&s, P0, &AKRASAN_SQUIRE);
    let pay = |a: ObjectId, b: ObjectId, c: ObjectId| Payment {
        additional: [a, b, c]
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    };
    // The Herald itself is the green creature.
    let t = run(
        &activate(&s, P0, herald, 0, vec![], pay(red, herald, white)).unwrap(),
        true,
    );
    assert_eq!(
        t.permanents().filter(|o| o.card.name == "Godsire").count(),
        1
    );
    assert!(activate(&s, P0, herald, 0, vec![], pay(red, red, white)).is_err());
}

/// Cavern Thoctar: {1}{R}: +1/+0. Court Archers: reach. Cylian Elf: a
/// vanilla 2/2. Jungle Weaver: reach and cycling {2}.
#[test]
fn simple_greens() {
    let s = Scenario::new()
        .battlefield(P0, &[CAVERN_THOCTAR, COURT_ARCHERS, CYLIAN_ELF])
        .hand(P0, &[JUNGLE_WEAVER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let thoctar = bf(&s, P0, &CAVERN_THOCTAR);
    let archers = bf(&s, P0, &COURT_ARCHERS);
    let elf = bf(&s, P0, &CYLIAN_ELF);
    assert!(s.has_keyword(archers, Keyword::Reach));
    assert_eq!((s.power(elf), s.toughness(elf)), (Some(2), Some(2)));
    let t = settle(&activate(&s, P0, thoctar, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(t.power(thoctar), Some(6));
    let weaver = s.find_in_hand(P0, &JUNGLE_WEAVER).unwrap();
    assert!(s.has_keyword(weaver, Keyword::Reach));
    let i = ability_index(&s, weaver, "Cycling");
    let t = resolve_top(&activate(&s, P0, weaver, i, vec![], Payment::from_pool()).unwrap());
    assert!(t.find_in_hand(P0, &FOREST).is_some());
}

/// Druid of the Anima: {T}: {R}, {G} or {W}.
#[test]
fn druid_of_the_anima_taps_for_three_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[DRUID_OF_THE_ANIMA])
        .build();
    let d = bf(&s, P0, &DRUID_OF_THE_ANIMA);
    for color in [ManaType::Red, ManaType::Green, ManaType::White] {
        let t = activate_for_mana(&s, P0, d, 0, Payment::default(), color).unwrap();
        assert_eq!(t.player(P0).mana_pool.get(color), 1);
    }
    assert!(activate_for_mana(&s, P0, d, 0, Payment::default(), ManaType::Blue).is_err());
}

/// Drumhunter: {T}: {C}; at your end step with a creature of power 5 or
/// greater you may draw a card (nothing without one).
#[test]
fn drumhunter_draws_with_a_big_creature() {
    for (big, accept, hand) in [(true, true, 1usize), (true, false, 0), (false, true, 0)] {
        let s = Scenario::new()
            .step(Step::PrecombatMain)
            .battlefield(
                P0,
                &[
                    DRUMHUNTER,
                    if big { YOKED_PLOWBEAST } else { GRIZZLY_BEARS },
                ],
            )
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        let s = run(&s, accept);
        assert_eq!(s.player(P0).hand.len(), hand, "big {big}, accept {accept}");
    }
}

/// Feral Hydra: enters with X counters; {3}: another counter, and any player
/// may activate it.
#[test]
fn feral_hydra_grows_for_any_player() {
    let s = Scenario::new()
        .hand(P0, &[FERAL_HYDRA])
        .mana(P0, ManaType::Green, 3)
        .build();
    let card = s.find_in_hand(P0, &FERAL_HYDRA).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment::from_pool())
            .x(2)
            .build(),
    ));
    let h = bf(&s, P0, &FERAL_HYDRA);
    assert_eq!((s.power(h), s.toughness(h)), (Some(2), Some(2)));
    let s = Scenario::new().mana(P1, ManaType::Colorless, 3).add_to(&s);
    let i = ability_index(&s, h, "Put a +1/+1 counter");
    let s = act(&s, GameAction::pass(P0));
    let t = settle(&activate(&s, P1, h, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((t.power(h), t.toughness(h)), (Some(3), Some(3)));
}

/// Gift of the Gargantuan: from the top four, a creature card and/or a land
/// card (at most one of each); the rest go to the bottom.
#[test]
fn gift_of_the_gargantuan_takes_a_creature_and_a_land() {
    let s = Scenario::new()
        .hand(P0, &[GIFT_OF_THE_GARGANTUAN])
        .library(
            P0,
            &[GRIZZLY_BEARS, HILL_GIANT, FOREST, LIGHTNING_BOLT, ISLAND],
        )
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIFT_OF_THE_GARGANTUAN,
        vec![],
        Payment::from_pool(),
    ));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears, giant]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "two creatures"
    );
    let s = choose(&s, P0, vec![bears, forest]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_none());
}

/// Godtoucher: {1}{W},{T}: prevent all damage to a creature with power 5 or
/// greater this turn.
#[test]
fn godtoucher_protects_big_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GODTOUCHER, YOKED_PLOWBEAST, GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P1, ManaType::Red, 2)
        .active_player(P1)
        .step(Step::PrecombatMain)
        .build();
    let god = bf(&s, P0, &GODTOUCHER);
    let big = bf(&s, P0, &YOKED_PLOWBEAST);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        activate(
            &s,
            P0,
            god,
            0,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            god,
            0,
            vec![Target::Object(big)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(big)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(big).unwrap().damage, 0);
}

/// Keeper of Progenitus: whenever a player taps a Mountain, Forest or Plains
/// for mana, that player adds one more mana of any type it produced.
#[test]
fn keeper_of_progenitus_doubles_basic_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[KEEPER_OF_PROGENITUS, FOREST, ISLAND])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let forest = bf(&s, P0, &FOREST);
    let island = bf(&s, P0, &ISLAND);
    let t = settle(&activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap());
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Green), 2);
    let t = settle(&activate(&s, P0, island, 0, vec![], Payment::default()).unwrap());
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Keeper of Progenitus works for the opponent's lands too (for them).
#[test]
fn keeper_of_progenitus_doubles_the_opponents_mana() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::PrecombatMain)
        .battlefield(P0, &[KEEPER_OF_PROGENITUS])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let mountain = bf(&s, P1, &MOUNTAIN);
    let t = settle(&activate(&s, P1, mountain, 0, vec![], Payment::default()).unwrap());
    assert_eq!(t.player(P1).mana_pool.get(ManaType::Red), 2);
    assert_eq!(t.player(P0).mana_pool.total(), 0);
}

/// Lush Growth: the enchanted land is a Mountain, Forest and Plains (it
/// taps for {R}, {G} or {W}, and loses its other types).
#[test]
fn lush_growth_makes_a_tri_land() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[LUSH_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let island = bf(&s, P0, &ISLAND);
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &LUSH_GROWTH,
        vec![Target::Object(island)],
        Payment::from_pool(),
    )));
    // Its mana abilities (one per basic type it now has) make exactly {R},
    // {G} and {W}: its Island ability is gone.
    let mut colors = vec![];
    for i in 0..s.abilities_of(island).len() {
        if let Ok(t) = activate(&s, P0, island, i, vec![], Payment::default()) {
            for c in [
                ManaType::Red,
                ManaType::Green,
                ManaType::White,
                ManaType::Blue,
            ] {
                if t.player(P0).mana_pool.get(c) == 1 {
                    colors.push(c);
                }
            }
        }
    }
    colors.sort_by_key(|c| format!("{c:?}"));
    let mut want = vec![ManaType::Red, ManaType::Green, ManaType::White];
    want.sort_by_key(|c| format!("{c:?}"));
    assert_eq!(colors, want);
}

/// Mighty Emergence: whenever a creature you control with power 5 or
/// greater enters you may put two +1/+1 counters on it (not a smaller one).
#[test]
fn mighty_emergence_counters_big_creatures() {
    for (card, accept, size) in [
        (YOKED_PLOWBEAST, true, 7),
        (YOKED_PLOWBEAST, false, 5),
        (GRIZZLY_BEARS, true, 2),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[MIGHTY_EMERGENCE])
            .hand(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::White, 7)
            .mana(P0, ManaType::Green, 2)
            .build();
        let s = resolve_top(&cast(&s, P0, &card, vec![], Payment::from_pool()));
        let s = run(&s, accept);
        let id = s
            .permanents()
            .find(|o| o.controller == P0 && o.card.name != "Mighty Emergence")
            .unwrap()
            .id;
        assert_eq!(s.power(id), Some(size), "{card}, accept {accept}");
    }
}

/// Answers P0's pending trigger targets (as given), yes-no, payments and
/// card choices, and resolves the stack.
fn run_choices(s: &GameState, targets: Vec<Target>, yes: bool) -> GameState {
    let mut s = s.clone();
    for _ in 0..16 {
        s = match &s.pending {
            Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, targets.clone()),
            Some(Decision::EffectChoice {
                choice: EffectChoice::PayCost { .. },
                ..
            }) => pay(&s, P0, yes.then(Payment::from_pool)),
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(&s, P0, candidates.clone()),
            Some(_) => option(&s, P0, usize::from(yes)),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

fn attackers(attackers: &[OracleId], extra: &[OracleId]) -> (GameState, Vec<ObjectId>) {
    let mut all = attackers.to_vec();
    all.extend_from_slice(extra);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &all)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let ids = attackers.iter().map(|c| bf(&s, P0, c)).collect();
    (s, ids)
}

/// Manaplasm: whenever you cast a spell it gets +X/+X, X that spell's mana
/// value; an {X} spell on the stack counts its X (Blaze with X=5 is 6).
#[test]
fn manaplasm_grows_by_the_spells_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[MANAPLASM])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, BLAZE])
        .mana(P0, ManaType::Red, 7)
        .build();
    let m = bf(&s, P0, &MANAPLASM);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s1 = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s1 = resolve_top(&s1);
    assert_eq!((s1.power(m), s1.toughness(m)), (Some(2), Some(2)));
    let s2 = cast_x(
        &s,
        P0,
        &BLAZE,
        vec![Target::Object(giant)],
        5,
        Payment::from_pool(),
    );
    let s2 = resolve_top(&s2);
    assert_eq!((s2.power(m), s2.toughness(m)), (Some(7), Some(7)));
}

/// Mosstodon: {1}: a creature with power 5 or greater gains trample; a
/// smaller creature isn't a target. The power is checked again on
/// resolution: shrunk in response, the ability does nothing.
#[test]
fn mosstodon_grants_trample_to_big_creatures_only() {
    let s = Scenario::new()
        .battlefield(P0, &[MOSSTODON, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let m = bf(&s, P0, &MOSSTODON);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, m, "trample");
    assert!(
        activate(
            &s,
            P0,
            m,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = resolve_top(
        &activate(&s, P0, m, i, vec![Target::Object(m)], Payment::from_pool()).unwrap(),
    );
    assert!(t.has_keyword(m, Keyword::Trample));
    // In response the opponent shrinks it with Agony Warp (-3/-0).
    let s = Scenario::new()
        .battlefield(P0, &[MOSSTODON])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[AGONY_WARP])
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Blue, 1)
        .mana(P1, ManaType::Black, 1)
        .build();
    let m = bf(&s, P0, &MOSSTODON);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, m, "trample");
    let t = activate(&s, P0, m, i, vec![Target::Object(m)], Payment::from_pool()).unwrap();
    let t = act(&t, GameAction::pass(P0));
    let t = cast(
        &t,
        P1,
        &AGONY_WARP,
        vec![Target::Object(m), Target::Object(bears)],
        Payment::from_pool(),
    );
    let t = resolve_stack(&t);
    assert_eq!(t.power(m), Some(2));
    assert!(!t.has_keyword(m, Keyword::Trample));
}

/// Mycoloth: devour 2 (two sacrificed creatures: four counters), and at
/// your upkeep a Saproling for each +1/+1 counter on it.
#[test]
fn mycoloth_devours_and_makes_saprolings() {
    let s = Scenario::new()
        .hand(P0, &[MYCOLOTH])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 5)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = resolve_top(&cast(&s, P0, &MYCOLOTH, vec![], Payment::from_pool()));
    let Some(Decision::EnterSacrificing { candidates, .. }) = s.pending.clone() else {
        panic!("expected devour's choice, got {:?}", s.pending);
    };
    let s = resolve_stack(&choose(&s, P0, candidates));
    let m = bf(&s, P0, &MYCOLOTH);
    assert_eq!(
        s.object(m).unwrap().counter(&CounterKind::PlusOnePlusOne),
        4
    );
    assert_eq!(s.power(m), Some(8));
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
    });
    let s = settle(&s);
    let saprolings = s
        .permanents()
        .filter(|o| o.card.name == "Saproling Token" && o.controller == P0)
        .count();
    assert_eq!(saprolings, 4);
    // Declining devour leaves no counters, so no Saprolings.
    let s = Scenario::new()
        .hand(P0, &[MYCOLOTH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &MYCOLOTH, vec![], Payment::from_pool()));
    let s = resolve_stack(&choose(&s, P0, vec![]));
    let m = bf(&s, P0, &MYCOLOTH);
    assert_eq!(
        s.object(m).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Naya Battlemage: {R},{T}: +2/+0 to a creature; {W},{T}: tap a creature.
#[test]
fn naya_battlemage_pumps_and_taps() {
    let s = Scenario::new()
        .battlefield(P0, &[NAYA_BATTLEMAGE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let b = bf(&s, P0, &NAYA_BATTLEMAGE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let pump = ability_index(&s, b, "+2/+0");
    let tap = ability_index(&s, b, "Tap target");
    let t = resolve_top(
        &activate(
            &s,
            P0,
            b,
            pump,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(4), Some(2)));
    assert!(t.object(b).unwrap().tapped);
    let t = resolve_top(
        &activate(
            &s,
            P0,
            b,
            tap,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(t.object(bears).unwrap().tapped);
}

/// Ooze Garden: sacrifice a non-Ooze creature, make an Ooze with X equal to
/// its power as it last existed (counters included); sorcery speed; an Ooze
/// can't be sacrificed to it.
#[test]
fn ooze_garden_makes_an_ooze_as_big_as_the_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[OOZE_GARDEN, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let g = bf(&s, P0, &OOZE_GARDEN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    let t = resolve_top(&activate(&s, P0, g, 0, vec![], pay.clone()).unwrap());
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let ooze = t
        .permanents()
        .find(|o| o.card.name == "Ooze Token" && o.controller == P0)
        .expect("an Ooze")
        .id;
    assert_eq!((t.power(ooze), t.toughness(ooze)), (Some(3), Some(3)));
    // An Ooze (Manaplasm) can't be the sacrifice.
    let s2 = Scenario::new()
        .battlefield(P0, &[OOZE_GARDEN, MANAPLASM])
        .mana(P0, ManaType::Green, 2)
        .build();
    let g2 = bf(&s2, P0, &OOZE_GARDEN);
    let plasm = bf(&s2, P0, &MANAPLASM);
    let pay_ooze = Payment {
        additional: vec![AdditionalCost::Sacrifice(plasm)],
        ..Payment::from_pool()
    };
    assert!(activate(&s2, P0, g2, 0, vec![], pay_ooze).is_err());
    // Not at instant speed.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OOZE_GARDEN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let g = bf(&s, P0, &OOZE_GARDEN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, g, 0, vec![], pay).is_err());
}

/// Resounding Roar: +3/+3 for {1}{G}; cycling {5}{R}{G}{W}; the cycling
/// trigger gives +6/+6 and resolves before the draw, and you can cycle it
/// with no creature to target.
#[test]
fn resounding_roar_pumps_and_cycles() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[RESOUNDING_ROAR])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(
        &s,
        P0,
        &RESOUNDING_ROAR,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(5), Some(5)));
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[RESOUNDING_ROAR])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &RESOUNDING_ROAR).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let t = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    let t = choose_targets(&t, P0, vec![Target::Object(bears)]);
    // The trigger is on top: it resolves first, before the draw.
    let t = resolve_top(&t);
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(8), Some(8)));
    assert!(t.find_in_hand(P0, &FOREST).is_none());
    let t = resolve_top(&t);
    assert!(t.find_in_hand(P0, &FOREST).is_some());
    // No creature anywhere: cycling still works and draws.
    let s = Scenario::new()
        .hand(P0, &[RESOUNDING_ROAR])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let card = s.find_in_hand(P0, &RESOUNDING_ROAR).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let t = run_choices(
        &activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap(),
        vec![],
        true,
    );
    assert!(t.find_in_hand(P0, &FOREST).is_some());
}

/// Rhox Charger: trample, and exalted (+1/+1 for a lone attacker, its own
/// ability included).
#[test]
fn rhox_charger_has_trample_and_exalted() {
    let (s, ids) = attackers(&[RHOX_CHARGER], &[GRIZZLY_BEARS]);
    let c = ids[0];
    assert!(s.has_keyword(c, Keyword::Trample));
    let t = settle(&attack(&s, P0, &[c], P1));
    assert_eq!((t.power(c), t.toughness(c)), (Some(4), Some(4)));
    let (s, ids) = attackers(&[RHOX_CHARGER, GRIZZLY_BEARS], &[]);
    let t = settle(&attack(&s, P0, &ids, P1));
    assert_eq!((t.power(ids[0]), t.toughness(ids[0])), (Some(3), Some(3)));
    assert!(t.stack.is_empty());
}

/// Savage Hunger: enchanted creature gets +1/+0 and trample; cycling {2}.
#[test]
fn savage_hunger_enchants_and_cycles() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SAVAGE_HUNGER])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(
        &s,
        P0,
        &SAVAGE_HUNGER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(3), Some(2)));
    assert!(t.has_keyword(bears, Keyword::Trample));
    let s = Scenario::new()
        .hand(P0, &[SAVAGE_HUNGER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &SAVAGE_HUNGER).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let t = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(t.find_in_hand(P0, &FOREST).is_some());
}

/// Soul's Might: X +1/+1 counters on a creature, X its power (doubling it).
#[test]
fn souls_might_doubles_a_creatures_power() {
    let s = Scenario::new()
        .battlefield(P0, &[CRAW_WURM])
        .hand(P0, &[SOULS_MIGHT])
        .mana(P0, ManaType::Green, 5)
        .build();
    let wurm = bf(&s, P0, &CRAW_WURM);
    let t = resolve_top(&cast(
        &s,
        P0,
        &SOULS_MIGHT,
        vec![Target::Object(wurm)],
        Payment::from_pool(),
    ));
    assert_eq!(
        t.object(wurm)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        6
    );
    assert_eq!((t.power(wurm), t.toughness(wurm)), (Some(12), Some(10)));
}

/// Spearbreaker Behemoth: indestructible, and {1} gives a creature with
/// power 5 or greater indestructible until end of turn (not a smaller one).
#[test]
fn spearbreaker_behemoth_protects_big_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SPEARBREAKER_BEHEMOTH, CRAW_WURM, GRIZZLY_BEARS])
        .hand(P0, &[BLAZE])
        .mana(P0, ManaType::Red, 6)
        .build();
    let b = bf(&s, P0, &SPEARBREAKER_BEHEMOTH);
    let wurm = bf(&s, P0, &CRAW_WURM);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(b, Keyword::Indestructible));
    let i = ability_index(&s, b, "indestructible until");
    assert!(
        activate(
            &s,
            P0,
            b,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = resolve_top(
        &activate(
            &s,
            P0,
            b,
            i,
            vec![Target::Object(wurm)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(t.has_keyword(wurm, Keyword::Indestructible));
    let t = resolve_stack(&cast_x(
        &t,
        P0,
        &BLAZE,
        vec![Target::Object(wurm)],
        4,
        Payment::from_pool(),
    ));
    let t = act(&t, GameAction::pass(P0));
    assert!(t.find_on_battlefield(P0, &CRAW_WURM).is_some());
}

/// Topan Ascetic: tap an untapped creature you control for +1/+1; no {T}
/// symbol, so a summoning-sick Ascetic may tap itself; a tapped creature
/// can't pay.
#[test]
fn topan_ascetic_taps_creatures_for_a_bonus() {
    let s = Scenario::new()
        .battlefield(P0, &[TOPAN_ASCETIC, GRIZZLY_BEARS])
        .battlefield_tapped(P0, &[SAVANNAH_LIONS])
        .build();
    let a = bf(&s, P0, &TOPAN_ASCETIC);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let tap = |id| Payment {
        additional: vec![AdditionalCost::Tap(vec![id])],
        ..Payment::default()
    };
    let t = resolve_top(&activate(&s, P0, a, 0, vec![], tap(bears)).unwrap());
    assert_eq!((t.power(a), t.toughness(a)), (Some(3), Some(3)));
    assert!(t.object(bears).unwrap().tapped);
    assert!(activate(&s, P0, a, 0, vec![], tap(lions)).is_err());
    // Freshly cast, it taps itself despite summoning sickness.
    let s = Scenario::new()
        .hand(P0, &[TOPAN_ASCETIC])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &TOPAN_ASCETIC, vec![], Payment::from_pool()));
    let a = bf(&s, P0, &TOPAN_ASCETIC);
    let t = resolve_top(&activate(&s, P0, a, 0, vec![], tap(a)).unwrap());
    assert_eq!((t.power(a), t.toughness(a)), (Some(3), Some(3)));
    assert!(t.object(a).unwrap().tapped);
}

/// Wild Nacatl: +1/+1 for a Mountain, +1/+1 for a Plains, independently;
/// one land with both subtypes (Plateau) gives both; an opponent's land
/// doesn't count.
#[test]
fn wild_nacatl_checks_mountain_and_plains() {
    let size = |mine: &[OracleId], theirs: &[OracleId]| {
        let mut all = vec![WILD_NACATL];
        all.extend_from_slice(mine);
        let s = Scenario::new()
            .battlefield(P0, &all)
            .battlefield(P1, theirs)
            .build();
        let n = bf(&s, P0, &WILD_NACATL);
        (s.power(n), s.toughness(n))
    };
    assert_eq!(size(&[FOREST], &[]), (Some(1), Some(1)));
    assert_eq!(size(&[MOUNTAIN], &[]), (Some(2), Some(2)));
    assert_eq!(size(&[PLAINS], &[]), (Some(2), Some(2)));
    assert_eq!(size(&[MOUNTAIN, PLAINS], &[]), (Some(3), Some(3)));
    assert_eq!(size(&[PLATEAU], &[]), (Some(3), Some(3)));
    assert_eq!(size(&[FOREST], &[MOUNTAIN, PLAINS]), (Some(1), Some(1)));
}
