//! Behaviour tests for the green Eldritch Moon (EMN) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn targets_if_asked(s: &GameState, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    }
}

fn emerge(s: &GameState, card: &OracleId, sacrificed: ObjectId) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    cast_from(
        s,
        P0,
        id,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Emerge),
            additional: vec![AdditionalCost::Emerge(sacrificed)],
            ..Payment::from_pool()
        },
    )
    .unwrap()
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .collect()
}

/// Decimator of the Provinces: emerge {6}{G}{G}{G} less Hill Giant's 4;
/// casting it gives creatures you control +2/+2 and trample.
#[test]
fn decimator_of_the_provinces_pumps_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[DECIMATOR_OF_THE_PROVINCES])
        .mana(P0, ManaType::Green, 5)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = emerge(&s, &DECIMATOR_OF_THE_PROVINCES, giant);
    assert!(s.player(P0).mana_pool.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::Trample));
    let s = resolve_top(&s);
    let d = bf(&s, P0, &DECIMATOR_OF_THE_PROVINCES);
    assert!(s.has_keyword(d, Keyword::Haste));
}

/// It of the Horrid Swarm: casting it creates two 1/1 green Insects.
#[test]
fn it_of_the_horrid_swarm_makes_two_insects() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[IT_OF_THE_HORRID_SWARM])
        .mana(P0, ManaType::Green, 3)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&emerge(&s, &IT_OF_THE_HORRID_SWARM, giant));
    let insects = tokens_named(&s, P0, "Insect Token");
    assert_eq!(insects.len(), 2);
    assert_eq!(s.power(insects[0]), Some(1));
}

/// Mockery of Nature: you may destroy target artifact or enchantment.
#[test]
fn mockery_of_nature_may_destroy_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[SLAYERS_CLEAVER])
        .hand(P0, &[MOCKERY_OF_NATURE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let cleaver = bf(&s, P1, &SLAYERS_CLEAVER);
    let s = emerge(&s, &MOCKERY_OF_NATURE, giant);
    let s = resolve_top(&targets_if_asked(&s, vec![Target::Object(cleaver)]));
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(s.find_in_graveyard(P1, &SLAYERS_CLEAVER).is_some());
}

/// Foul Emissary: sacrificed to emerge, it makes a 3/2 Eldrazi Horror; as it
/// enters, a creature card from the top four may go to hand.
#[test]
fn foul_emissary_makes_a_horror_when_sacrificed_to_emerge() {
    let s = Scenario::new()
        .battlefield(P0, &[FOUL_EMISSARY])
        .hand(P0, &[WRETCHED_GRYFF])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let emissary = bf(&s, P0, &FOUL_EMISSARY);
    let s = emerge(&s, &WRETCHED_GRYFF, emissary);
    let mut s = s;
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    let horrors = tokens_named(&s, P0, "Eldrazi Horror Token");
    assert_eq!(horrors.len(), 1);
    assert_eq!(
        (s.power(horrors[0]), s.toughness(horrors[0])),
        (Some(3), Some(2))
    );
}

#[test]
fn foul_emissary_finds_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[FOUL_EMISSARY])
        .library(P0, &[FOREST, GRIZZLY_BEARS, FOREST, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &FOUL_EMISSARY,
        vec![],
        Payment::from_pool(),
    )));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    let s = if s.pending.is_some() {
        let order: Vec<ObjectId> = s.player(P0).library.iter().copied().take(3).collect();
        choose(&s, P0, order)
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn in_gy(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

fn clue() -> CardDefinition {
    mtg_engine::cards::token(&mtg_engine::cards::token_ids::CLUE).unwrap()
}

fn bolt(s: &GameState, p: PlayerId, target: Target) -> GameState {
    resolve_top(&cast(
        s,
        p,
        &LIGHTNING_BOLT,
        vec![target],
        Payment::from_pool(),
    ))
}

fn may_block(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    apply(
        s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

fn choose_cards(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice: {other:?}"),
    }
}

const FOUR_TYPES: [OracleId; 4] = [LIGHTNING_BOLT, BEAR_CUB, MOUNTAIN, BURN_FROM_WITHIN];

/// Activates `ability` of `source`, naming the colour of the mana it makes.
fn activate_choosing(
    s: &GameState,
    source: ObjectId,
    ability: usize,
    color: ManaType,
    payment: Payment,
) -> GameState {
    act(
        s,
        GameAction::activate(P0, source, ability)
            .mana_choice(color)
            .payment(payment)
            .build(),
    )
}

#[test]
fn backwoods_survivalists_grows_and_tramples_with_delirium() {
    let with = |yard: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[BACKWOODS_SURVIVALISTS])
            .graveyard(P0, yard)
            .build()
    };
    let s = with(&FOUR_TYPES);
    let b = bf(&s, P0, &BACKWOODS_SURVIVALISTS);
    assert_eq!((s.power(b), s.toughness(b)), (Some(5), Some(4)));
    assert!(s.has_keyword(b, Keyword::Trample));
    let s = with(&FOUR_TYPES[..3]);
    let b = bf(&s, P0, &BACKWOODS_SURVIVALISTS);
    assert_eq!((s.power(b), s.toughness(b)), (Some(4), Some(3)));
    assert!(!s.has_keyword(b, Keyword::Trample));
}

#[test]
fn bloodbriar_grows_when_you_sacrifice_another_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODBRIAR])
        .permanent(P0, clue())
        .mana(P0, ManaType::Green, 2)
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let b = bf(&s, P0, &BLOODBRIAR);
    let c = s
        .permanents()
        .find(|o| o.card.name == "Clue Token")
        .map(|o| o.id)
        .unwrap();
    let i = ability_index(&s, c, "Sacrifice");
    let s = resolve_all(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters(&s, b), 1);
}

#[test]
fn crop_sigil_mills_and_returns_a_creature_and_a_land_with_delirium() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[CROP_SIGIL])
        .library(P0, &[ISLAND, ISLAND])
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    // The activation needs delirium and returns up to one of each.
    let sc = |yard: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[CROP_SIGIL])
            .graveyard(P0, yard)
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    let s = sc(&FOUR_TYPES[..3]);
    let c = bf(&s, P0, &CROP_SIGIL);
    let i = ability_index(&s, c, "Return up to one");
    assert!(
        activate(
            &s,
            P0,
            c,
            i,
            vec![Target::Unchosen, Target::Unchosen],
            Payment::from_pool()
        )
        .is_err(),
        "no delirium"
    );
    let s = sc(&FOUR_TYPES);
    let c = bf(&s, P0, &CROP_SIGIL);
    let creature = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let land = s.find_in_graveyard(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            c,
            i,
            vec![obj(creature), obj(land)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(in_gy(&s, P0, &CROP_SIGIL));
}

#[test]
fn crossroads_consecrator_pumps_an_attacking_human() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CROSSROADS_CONSECRATOR, BYWAY_COURIER, BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = bf(&s, P0, &CROSSROADS_CONSECRATOR);
    let human = bf(&s, P0, &BYWAY_COURIER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, c, "attacking Human");
    assert!(
        activate(&s, P0, c, i, vec![obj(human)], Payment::from_pool()).is_err(),
        "not attacking"
    );
    let s = attack(&s, P0, &[human, bear], P1);
    assert!(
        activate(&s, P0, c, i, vec![obj(bear)], Payment::from_pool()).is_err(),
        "not a Human"
    );
    let s = resolve_top(&activate(&s, P0, c, i, vec![obj(human)], Payment::from_pool()).unwrap());
    assert_eq!((s.power(human), s.toughness(human)), (Some(4), Some(3)));
}

#[test]
fn eldritch_evolution_sacrifices_a_creature_and_fetches_a_bigger_one() {
    let s = Scenario::new()
        .hand(P0, &[ELDRITCH_EVOLUTION])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[HULKING_DEVIL, BYWAY_COURIER, WICKER_WITCH, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let evo = s.find_in_hand(P0, &ELDRITCH_EVOLUTION).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, evo)
            .payment(Payment {
                additional: vec![AdditionalCost::Sacrifice(bear)],
                ..Payment::from_pool()
            })
            .build(),
    );
    let s = resolve_top(&s);
    // Mana value 2 + 2 = 4 or less: the Devil (4), the Courier (3), the Witch (3).
    let cands = choose_cards(&s);
    assert_eq!(cands.len(), 3, "creature cards with mana value 4 or less");
    let devil = cands
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Hulking Devil")
        .unwrap();
    let s = choose(&s, P0, vec![devil]);
    assert!(s.find_on_battlefield(P0, &HULKING_DEVIL).is_some());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Eldritch Evolution")
    );
}

#[test]
fn emrakuls_evangel_sacrifices_creatures_for_eldrazi_horrors() {
    let s = Scenario::new()
        .battlefield(P0, &[EMRAKULS_EVANGEL, BEAR_CUB, BEAR_CUB, HULKING_DEVIL])
        .build();
    let e = bf(&s, P0, &EMRAKULS_EVANGEL);
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let i = ability_index(&s, e, "Sacrifice this creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            e,
            i,
            vec![],
            Payment {
                additional: bears
                    .iter()
                    .map(|b| AdditionalCost::Sacrifice(*b))
                    .collect(),
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(
        tokens_named(&s, P0, "Eldrazi Horror Token").len(),
        3,
        "itself and two Bears"
    );
    assert!(s.find_on_battlefield(P0, &HULKING_DEVIL).is_some());
    // Alone: one token.
    let s = Scenario::new().battlefield(P0, &[EMRAKULS_EVANGEL]).build();
    let e = bf(&s, P0, &EMRAKULS_EVANGEL);
    let s = resolve_top(&activate(&s, P0, e, i, vec![], Payment::default()).unwrap());
    assert_eq!(tokens_named(&s, P0, "Eldrazi Horror Token").len(), 1);
}

#[test]
fn emrakuls_influence_draws_two_for_big_eldrazi_creatures() {
    let eldrazi = |name: &str, cost: &str| {
        CardDefinition::creature(OracleId::new(name), name, cost, &["Eldrazi"], 5, 5)
    };
    let s = Scenario::new()
        .battlefield(P0, &[EMRAKULS_INFLUENCE])
        .card_in_hand(P0, eldrazi("Big Eldrazi", "{7}"))
        .card_in_hand(P0, eldrazi("Small Eldrazi", "{6}"))
        .mana(P0, ManaType::Colorless, 14)
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .build();
    let small = s.find_in_hand_named(P0, "Small Eldrazi").unwrap();
    let s = cast_from(&s, P0, small, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1, "no trigger for mana value 6");
    let s = resolve_all(&s);
    let big = s.find_in_hand_named(P0, "Big Eldrazi").unwrap();
    let hand = s.player(P0).hand.len();
    let s = cast_from(&s, P0, big, vec![], Payment::from_pool()).unwrap();
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).hand.len(), hand - 1 + 2);
}

#[test]
fn gnarlwood_dryad_grows_with_delirium() {
    let s = Scenario::new()
        .battlefield(P0, &[GNARLWOOD_DRYAD])
        .graveyard(P0, &FOUR_TYPES)
        .build();
    let d = bf(&s, P0, &GNARLWOOD_DRYAD);
    assert_eq!((s.power(d), s.toughness(d)), (Some(3), Some(3)));
    assert!(s.has_keyword(d, Keyword::Deathtouch));
    let s = Scenario::new().battlefield(P0, &[GNARLWOOD_DRYAD]).build();
    assert_eq!(s.power(bf(&s, P0, &GNARLWOOD_DRYAD)), Some(1));
}

#[test]
fn grapple_with_the_past_mills_three_then_may_return_a_creature_or_land() {
    let s = Scenario::new()
        .hand(P0, &[GRAPPLE_WITH_THE_PAST])
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, FOREST, ISLAND])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRAPPLE_WITH_THE_PAST,
        vec![],
        Payment::from_pool(),
    ));
    let cands = choose_cards(&s);
    assert_eq!(cands.len(), 2, "the milled Bear and Forest, not the Bolt");
    let bear = cands
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Bear Cub")
        .unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn hamlet_captain_pumps_other_humans_when_attacking_or_blocking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HAMLET_CAPTAIN, BYWAY_COURIER, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = bf(&s, P0, &HAMLET_CAPTAIN);
    let human = bf(&s, P0, &BYWAY_COURIER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_all(&attack(&s, P0, &[c], P1));
    assert_eq!((s.power(human), s.toughness(human)), (Some(4), Some(3)));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.power(c), Some(2), "other Humans only");
    // Blocking.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HAMLET_CAPTAIN, BYWAY_COURIER])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = bf(&s, P0, &HAMLET_CAPTAIN);
    let human = bf(&s, P0, &BYWAY_COURIER);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = advance_until(&attack(&s, P1, &[bear], P0), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = resolve_all(&block(&s, P0, c, bear));
    assert_eq!(s.power(human), Some(4));
}

#[test]
fn ishkanah_grafwidow_makes_spiders_with_delirium_and_drains() {
    let sc = |yard: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[ISHKANAH_GRAFWIDOW])
            .graveyard(P0, yard)
            .mana(P0, ManaType::Green, 5)
            .build()
    };
    let s = resolve_all(&resolve_top(&cast(
        &sc(&FOUR_TYPES),
        P0,
        &ISHKANAH_GRAFWIDOW,
        vec![],
        Payment::from_pool(),
    )));
    let spiders = tokens_named(&s, P0, "Spider Token");
    assert_eq!(spiders.len(), 3);
    assert!(s.has_keyword(spiders[0], Keyword::Reach));
    assert_eq!(
        (s.power(spiders[0]), s.toughness(spiders[0])),
        (Some(1), Some(2))
    );
    let s = resolve_all(&resolve_top(&cast(
        &sc(&FOUR_TYPES[..3]),
        P0,
        &ISHKANAH_GRAFWIDOW,
        vec![],
        Payment::from_pool(),
    )));
    assert!(tokens_named(&s, P0, "Spider Token").is_empty());
    // The drain: 4 Spiders (Ishkanah and three tokens) lose 4 life.
    let s = Scenario::new()
        .battlefield(P0, &[ISHKANAH_GRAFWIDOW, SWIFT_SPINNER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 6)
        .build();
    let i_ = bf(&s, P0, &ISHKANAH_GRAFWIDOW);
    let i = ability_index(&s, i_, "loses 1 life");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            i_,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(life(&s, P1), 18, "two Spiders");
}

#[test]
fn kessig_prowler_transforms_into_sinuous_predator() {
    let s = Scenario::new()
        .battlefield(P0, &[KESSIG_PROWLER_SINUOUS_PREDATOR])
        .mana(P0, ManaType::Green, 5)
        .build();
    let p = bf(&s, P0, &KESSIG_PROWLER_SINUOUS_PREDATOR);
    let i = ability_index(&s, p, "Transform");
    let s = resolve_top(&activate(&s, P0, p, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(p), s.toughness(p)), (Some(4), Some(4)));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[KESSIG_PROWLER_SINUOUS_PREDATOR])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let p = bf(&s, P0, &KESSIG_PROWLER_SINUOUS_PREDATOR);
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = advance_until(&attack(&s, P0, &[p], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let two = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            bears
                .iter()
                .map(|b| BlockDeclaration {
                    blocker: *b,
                    attacker: p,
                })
                .collect(),
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(two.is_err(), "not by two creatures");
    assert!(may_block(&s, bears[0], p));
}

#[test]
fn noose_constrictor_discards_to_grow() {
    let s = Scenario::new()
        .battlefield(P0, &[NOOSE_CONSTRICTOR])
        .hand(P0, &[ISLAND])
        .build();
    let n = bf(&s, P0, &NOOSE_CONSTRICTOR);
    assert!(s.has_keyword(n, Keyword::Reach));
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let i = ability_index(&s, n, "Discard a card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            n,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(island)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!((s.power(n), s.toughness(n)), (Some(3), Some(3)));
}

#[test]
fn permeating_mass_copies_itself_onto_the_creatures_it_damages() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PERMEATING_MASS])
        .battlefield(P1, &[CANYON_MINOTAUR])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let mass = bf(&s, P0, &PERMEATING_MASS);
    let m = bf(&s, P1, &CANYON_MINOTAUR);
    let s = advance_until(&attack(&s, P0, &[mass], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, m, mass);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_all(&s);
    assert_eq!(s.object(m).unwrap().card.name, "Permeating Mass");
    assert_eq!((s.power(m), s.toughness(m)), (Some(1), Some(3)));
}

#[test]
fn primal_druid_fetches_a_tapped_basic_land_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[PRIMAL_DRUID])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let d = bf(&s, P0, &PRIMAL_DRUID);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(d)],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        s
    } else {
        resolve_top(&s)
    };
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { .. },
            ..
        })
    ) {
        s
    } else {
        option(&s, P0, 1)
    };
    let cands = choose_cards(&s);
    assert_eq!(cands.len(), 1, "basic land cards only");
    let s = choose(&s, P0, cands);
    let f = bf(&s, P0, &FOREST);
    assert!(s.object(f).unwrap().tapped);
}

#[test]
fn shrill_howler_cant_be_blocked_by_weaker_creatures_and_makes_horrors_when_transformed() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SHRILL_HOWLER_HOWLING_CHORUS])
        .battlefield(P1, &[BEAR_CUB, CANYON_MINOTAUR, HULKING_DEVIL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let h = bf(&s, P0, &SHRILL_HOWLER_HOWLING_CHORUS);
    let bear = bf(&s, P1, &BEAR_CUB);
    let m = bf(&s, P1, &CANYON_MINOTAUR);
    let devil = bf(&s, P1, &HULKING_DEVIL);
    let s = advance_until(&attack(&s, P0, &[h], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(!may_block(&s, bear, h), "power 2 < 3");
    assert!(may_block(&s, m, h), "power 3 is not less");
    assert!(may_block(&s, devil, h));
    // Transformed: combat damage to a player makes a Horror.
    let s = Scenario::new()
        .battlefield(P0, &[SHRILL_HOWLER_HOWLING_CHORUS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let h = bf(&s, P0, &SHRILL_HOWLER_HOWLING_CHORUS);
    let i = ability_index(&s, h, "Transform");
    let s = resolve_top(&activate(&s, P0, h, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(h), s.toughness(h)), (Some(3), Some(5)));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[SHRILL_HOWLER_HOWLING_CHORUS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let h = bf(&s, P0, &SHRILL_HOWLER_HOWLING_CHORUS);
    let s = attack(&s, P0, &[h], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_all(&s);
    assert_eq!(tokens_named(&s, P0, "Eldrazi Horror Token").len(), 1);
}

#[test]
fn somberwald_stag_may_fight_a_creature_you_dont_control() {
    let sc = || {
        Scenario::new()
            .hand(P0, &[SOMBERWALD_STAG])
            .battlefield(P1, &[BEAR_CUB])
            .battlefield(P0, &[WICKER_WITCH])
            .mana(P0, ManaType::Green, 5)
            .build()
    };
    let s = sc();
    let mine = bf(&s, P0, &WICKER_WITCH);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOMBERWALD_STAG,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(mine)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature you don't control"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(theirs)]));
    let s = option(&s, P0, 1);
    assert!(in_gy(&s, P1, &BEAR_CUB));
    // Declined.
    let s = sc();
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOMBERWALD_STAG,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(theirs)]));
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn spirit_of_the_hunt_flashes_in_and_protects_wolves_and_werewolves() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SPIRIT_OF_THE_HUNT])
        .battlefield(
            P0,
            &[HOWLPACK_WOLF, HINTERLAND_LOGGER_TIMBER_SHREDDER, BEAR_CUB],
        )
        .mana(P0, ManaType::Green, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let wolf = bf(&s, P0, &HOWLPACK_WOLF);
    let logger = bf(&s, P0, &HINTERLAND_LOGGER_TIMBER_SHREDDER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_all(&resolve_top(&cast(
        &s,
        P0,
        &SPIRIT_OF_THE_HUNT,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.toughness(wolf), Some(6));
    assert_eq!(s.toughness(logger), Some(4));
    assert_eq!(s.toughness(bear), Some(2));
    let spirit = bf(&s, P0, &SPIRIT_OF_THE_HUNT);
    assert_eq!(s.toughness(spirit), Some(3), "other creatures only");
}

#[test]
fn springsage_ritual_destroys_an_artifact_or_enchantment_and_gains_four() {
    let s = Scenario::new()
        .hand(P0, &[SPRINGSAGE_RITUAL])
        .battlefield(P1, &[CRYPTOLITH_RITE, BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let rite = bf(&s, P1, &CRYPTOLITH_RITE);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &SPRINGSAGE_RITUAL,
            vec![obj(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPRINGSAGE_RITUAL,
        vec![obj(rite)],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P1, &CRYPTOLITH_RITE));
    assert_eq!(life(&s, P0), 24);
}

#[test]
fn swift_spinner_and_woodland_patrol_have_their_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[SWIFT_SPINNER, WOODLAND_PATROL])
        .build();
    let sp = bf(&s, P0, &SWIFT_SPINNER);
    assert!(s.has_keyword(sp, Keyword::Flash) && s.has_keyword(sp, Keyword::Reach));
    let p = bf(&s, P0, &WOODLAND_PATROL);
    assert!(s.has_keyword(p, Keyword::Vigilance));
    assert_eq!((s.power(p), s.toughness(p)), (Some(3), Some(2)));
    // Flash: cast on the opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SWIFT_SPINNER])
        .mana(P0, ManaType::Green, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &SWIFT_SPINNER, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &SWIFT_SPINNER).is_some());
}

#[test]
fn tangleclaw_werewolf_blocks_two_creatures_and_transforms() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .battlefield(P1, &[TANGLECLAW_WEREWOLF_FIBROUS_ENTANGLER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let w = bf(&s, P1, &TANGLECLAW_WEREWOLF_FIBROUS_ENTANGLER);
    let s = advance_until(&attack(&s, P0, &bears, P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let both = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            bears
                .iter()
                .map(|a| BlockDeclaration {
                    blocker: w,
                    attacker: *a,
                })
                .collect(),
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(both.is_ok(), "blocks an additional creature");
    // The back face: vigilance, must be blocked if able, and still blocks two.
    let s = Scenario::new()
        .battlefield_transformed(P0, &[TANGLECLAW_WEREWOLF_FIBROUS_ENTANGLER])
        .build();
    let f = bf(&s, P0, &TANGLECLAW_WEREWOLF_FIBROUS_ENTANGLER);
    assert!(s.has_keyword(f, Keyword::Vigilance));
    assert_eq!((s.power(f), s.toughness(f)), (Some(4), Some(6)));
    let s = Scenario::new()
        .battlefield(P0, &[TANGLECLAW_WEREWOLF_FIBROUS_ENTANGLER])
        .mana(P0, ManaType::Green, 7)
        .build();
    let w = bf(&s, P0, &TANGLECLAW_WEREWOLF_FIBROUS_ENTANGLER);
    let i = ability_index(&s, w, "Transform");
    let s = resolve_top(&activate(&s, P0, w, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(w), Some(4));
}

#[test]
fn ulvenwald_captive_taps_for_g_and_transforms_to_tap_for_two_colorless() {
    let s = Scenario::new()
        .battlefield(P0, &[ULVENWALD_CAPTIVE_ULVENWALD_ABOMINATION])
        .mana(P0, ManaType::Green, 7)
        .build();
    let c = bf(&s, P0, &ULVENWALD_CAPTIVE_ULVENWALD_ABOMINATION);
    assert!(s.has_keyword(c, Keyword::Defender));
    let tapped = act(&s, GameAction::activate(P0, c, 1).build());
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Green), 8);
    let i = ability_index(&s, c, "Transform");
    let s = resolve_top(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(c), s.toughness(c)), (Some(4), Some(6)));
    let tapped = act(&s, GameAction::activate(P0, c, 0).build());
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Colorless), 2);
    let _ = activate_choosing;
}

#[test]
fn ulvenwald_observer_draws_when_a_big_creature_you_control_dies() {
    let tough = CardDefinition::creature(OracleId::new("test-tough"), "Tough", "{2}", &[], 1, 4);
    let sc = || {
        Scenario::new()
            .battlefield(P0, &[ULVENWALD_OBSERVER, BEAR_CUB])
            .permanent(P0, tough.clone())
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    // A 2/2 doesn't draw.
    let s = sc();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_all(&bolt(&s, P0, obj(bear)));
    assert!(in_gy(&s, P0, &BEAR_CUB));
    assert!(s.find_in_hand(P0, &ISLAND).is_none());
    // A creature with toughness 4 does (as it last existed).
    let s = sc();
    let t = s.find_on_battlefield_named(P0, "Tough").unwrap();
    let s = bolt(&s, P0, obj(t));
    let s = resolve_all(&bolt(&s, P0, obj(t)));
    assert!(s.find_on_battlefield_named(P0, "Tough").is_none());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    // An opponent's big creature doesn't.
    let s = Scenario::new()
        .battlefield(P0, &[ULVENWALD_OBSERVER])
        .permanent(P1, tough.clone())
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let t = s.find_on_battlefield_named(P1, "Tough").unwrap();
    let s = bolt(&s, P0, obj(t));
    let s = resolve_all(&bolt(&s, P0, obj(t)));
    assert!(s.find_in_hand(P0, &ISLAND).is_none());
}

#[test]
fn waxing_moon_transforms_a_werewolf_and_gives_trample() {
    let s = Scenario::new()
        .hand(P0, &[WAXING_MOON])
        .battlefield(P0, &[HINTERLAND_LOGGER_TIMBER_SHREDDER, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let logger = bf(&s, P0, &HINTERLAND_LOGGER_TIMBER_SHREDDER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(&s, P0, &WAXING_MOON, vec![obj(bear)], Payment::from_pool()).is_err(),
        "a Werewolf"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &WAXING_MOON,
        vec![obj(logger)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(logger), Some(4), "transformed");
    assert!(s.has_keyword(logger, Keyword::Trample));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert!(!s.has_keyword(theirs, Keyword::Trample));
    // Up to one target: with none, it still gives trample.
    let s = Scenario::new()
        .hand(P0, &[WAXING_MOON])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &WAXING_MOON,
        vec![Target::Unchosen],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bear, Keyword::Trample));
}

#[test]
fn woodcutters_grit_pumps_and_gives_hexproof() {
    let s = Scenario::new()
        .hand(P0, &[WOODCUTTERS_GRIT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &WOODCUTTERS_GRIT,
            vec![obj(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "creature you control"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &WOODCUTTERS_GRIT,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(5)));
    assert!(s.has_keyword(bear, Keyword::Hexproof));
}
