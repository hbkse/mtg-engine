//! Behaviour tests for the white Scars of Mirrodin (SOM) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// P1's Leonin Arbiter; P0 holds Rampant Growth with {G}{G} and two
/// Islands.
fn under_arbiter() -> GameState {
    Scenario::new()
        .battlefield(P1, &[LEONIN_ARBITER])
        .hand(P0, &[RAMPANT_GROWTH])
        .mana(P0, ManaType::Green, 2)
        .battlefield(P0, &[ISLAND, ISLAND])
        .library(P0, &[FOREST, ISLAND])
        .build()
}

/// Leonin Arbiter: "Players can't search libraries." Ruling: "Search your
/// library ... then shuffle" finds nothing.
#[test]
fn leonin_arbiter_stops_searches() {
    let s = resolve_top(&cast(
        &under_arbiter(),
        P0,
        &RAMPANT_GROWTH,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none(), "no search");
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Leonin Arbiter: "Any player may pay {2} for that player to ignore this
/// effect until end of turn." Ruling: a special action; only that player
/// may search.
#[test]
fn leonin_arbiter_paying_two_lets_that_player_search() {
    let s = under_arbiter();
    let islands: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).is_some_and(|o| o.controller == P0))
        .collect();
    let offered = queries::special_actions(&s, P0);
    assert_eq!(offered.len(), 1);
    let s = apply(
        &s,
        GameAction::TakeSpecialAction {
            player: P0,
            index: offered[0].index,
            payment: Payment::tap(&islands),
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.stack.is_empty(), "no stack");
    assert_eq!(queries::special_actions(&s, P1).len(), 1, "P1 still bound");
    let s = resolve_top(&cast(&s, P0, &RAMPANT_GROWTH, vec![], Payment::from_pool()));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Metalcraft (207.2c): P0's `card` with `artifacts` Sol Rings beside it,
/// the state settled by one pass.
fn with_artifacts(card: OracleId, artifacts: usize) -> (GameState, ObjectId) {
    let mut cards = vec![card.clone()];
    cards.extend(std::iter::repeat_n(SOL_RING, artifacts));
    let s = Scenario::new().battlefield(P0, &cards).build();
    let s = act(&s, GameAction::pass(P0));
    let id = s.find_on_battlefield(P0, &card).unwrap();
    (s, id)
}

/// Auriok Edgewright: "Metalcraft - This creature has double strike as
/// long as you control three or more artifacts." Two artifacts: no.
#[test]
fn auriok_edgewright_has_double_strike_with_metalcraft() {
    let (s, id) = with_artifacts(AURIOK_EDGEWRIGHT, 3);
    assert!(s.has_keyword(id, Keyword::DoubleStrike));
    let (s, id) = with_artifacts(AURIOK_EDGEWRIGHT, 2);
    assert!(!s.has_keyword(id, Keyword::DoubleStrike));
}

/// Auriok Sunchaser: "As long as you control three or more artifacts, this
/// creature gets +2/+2 and has flying."
#[test]
fn auriok_sunchaser_grows_and_flies_with_metalcraft() {
    let (s, id) = with_artifacts(AURIOK_SUNCHASER, 3);
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
    assert!(s.has_keyword(id, Keyword::Flying));
    let (s, id) = with_artifacts(AURIOK_SUNCHASER, 2);
    assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(1)));
    assert!(!s.has_keyword(id, Keyword::Flying));
}

/// Ghalma's Warden: "This creature gets +2/+2 as long as you control three
/// or more artifacts."
#[test]
fn ghalmas_warden_gets_bigger_with_metalcraft() {
    let (s, id) = with_artifacts(GHALMAS_WARDEN, 3);
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(6)));
    let (s, id) = with_artifacts(GHALMAS_WARDEN, 2);
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(4)));
}

/// Metalcraft counts artifacts you control only: an opponent's artifacts
/// don't help.
#[test]
fn metalcraft_counts_only_your_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[GHALMAS_WARDEN, SOL_RING])
        .battlefield(P1, &[SOL_RING, SOL_RING])
        .build();
    let s = act(&s, GameAction::pass(P0));
    let id = s.find_on_battlefield(P0, &GHALMAS_WARDEN).unwrap();
    assert_eq!(s.power(id), Some(2));
}

/// Indomitable Archangel: "Artifacts you control have shroud as long as
/// you control three or more artifacts." Including the opponent's targeting.
#[test]
fn indomitable_archangel_gives_artifacts_shroud_with_metalcraft() {
    let (s, _) = with_artifacts(INDOMITABLE_ARCHANGEL, 3);
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    assert!(s.has_keyword(ring, Keyword::Shroud));
    let (s, _) = with_artifacts(INDOMITABLE_ARCHANGEL, 2);
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    assert!(!s.has_keyword(ring, Keyword::Shroud));
}

/// True Conviction: "Creatures you control have double strike and
/// lifelink." Only yours.
#[test]
fn true_conviction_gives_double_strike_and_lifelink_to_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[TRUE_CONVICTION, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    assert!(!s.has_keyword(giant, Keyword::DoubleStrike));
    assert!(!s.has_keyword(giant, Keyword::Lifelink));
}

/// Tempered Steel: "Artifact creatures you control get +2/+2." Not plain
/// creatures, not the opponent's artifact creatures.
#[test]
fn tempered_steel_pumps_only_your_artifact_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[TEMPERED_STEEL, ORNITHOPTER, GRIZZLY_BEARS])
        .battlefield(P1, &[ORNITHOPTER])
        .build();
    let mine = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    assert_eq!(s.power(mine), Some(2));
    assert_eq!(s.power(bears), Some(2));
    assert_eq!(s.power(theirs), Some(0));
}

/// Kemba's Skyguard: "When this creature enters, you gain 2 life."
#[test]
fn kembas_skyguard_gains_two_life() {
    let s = Scenario::new()
        .hand(P0, &[KEMBAS_SKYGUARD])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KEMBAS_SKYGUARD,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    let id = s.find_on_battlefield(P0, &KEMBAS_SKYGUARD).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
}

/// Whitesun's Passage: "You gain 5 life."
#[test]
fn whitesuns_passage_gains_five_life() {
    let s = Scenario::new()
        .hand(P0, &[WHITESUNS_PASSAGE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WHITESUNS_PASSAGE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 25);
}

/// Seize the Initiative: "Target creature gets +1/+1 and gains first
/// strike until end of turn."
#[test]
fn seize_the_initiative_pumps_and_grants_first_strike() {
    let s = Scenario::new()
        .hand(P0, &[SEIZE_THE_INITIATIVE])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEIZE_THE_INITIATIVE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(giant), Some(4));
    assert!(s.has_keyword(giant, Keyword::FirstStrike));
}

/// Sunblast Angel: "When this creature enters, destroy all tapped
/// creatures." Ruling: including yours, and untapped ones survive.
#[test]
fn sunblast_angel_destroys_all_tapped_creatures() {
    let s = Scenario::new()
        .hand(P0, &[SUNBLAST_ANGEL])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &SUNBLAST_ANGEL, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &SUNBLAST_ANGEL).is_some());
}

/// Loxodon Wayfarer: a 1/5 with no abilities.
#[test]
fn loxodon_wayfarer_is_a_vanilla_one_five() {
    let s = Scenario::new().battlefield(P0, &[LOXODON_WAYFARER]).build();
    let id = s.find_on_battlefield(P0, &LOXODON_WAYFARER).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(5)));
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Advances to the end step and resolves what its beginning triggers.
fn to_end_step(s: &GameState) -> GameState {
    settle(&advance_until(s, |s| s.turn.step == Step::End))
}

/// Razor Hippogriff: "When this creature enters, return target artifact
/// card from your graveyard to your hand. You gain life equal to that
/// card's mana value." Ruling: an X in its cost counts as 0.
#[test]
fn razor_hippogriff_returns_an_artifact_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[RAZOR_HIPPOGRIFF])
        .graveyard(P0, &[LOXODON_WARHAMMER, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAZOR_HIPPOGRIFF,
        vec![],
        Payment::from_pool(),
    ));
    let hammer = s.find_in_graveyard(P0, &LOXODON_WARHAMMER).unwrap();
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(hammer)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &LOXODON_WARHAMMER).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).life, 20 + 3, "mana value 3");
}

/// Razor Hippogriff targets artifact cards in your graveyard only: with
/// none, there's no target and no life.
#[test]
fn razor_hippogriff_needs_an_artifact_card_in_your_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[RAZOR_HIPPOGRIFF])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[LOXODON_WARHAMMER])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &RAZOR_HIPPOGRIFF,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_graveyard(P1, &LOXODON_WARHAMMER).is_some());
}

/// Salvage Scout: "{W}, Sacrifice this creature: Return target artifact
/// card from your graveyard to your hand."
#[test]
fn salvage_scout_returns_an_artifact_card() {
    let s = Scenario::new()
        .battlefield(P0, &[SALVAGE_SCOUT])
        .graveyard(P0, &[SOL_RING])
        .mana(P0, ManaType::White, 1)
        .build();
    let scout = s.find_on_battlefield(P0, &SALVAGE_SCOUT).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let ability = ability_index(&s, scout, "Return target artifact");
    let s = activate(
        &s,
        P0,
        scout,
        ability,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &SALVAGE_SCOUT).is_none(), "cost");
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
}

/// Salvage Scout can't return a creature card or the opponent's artifact.
#[test]
fn salvage_scout_refuses_other_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[SALVAGE_SCOUT])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[SOL_RING])
        .mana(P0, ManaType::White, 1)
        .build();
    let scout = s.find_on_battlefield(P0, &SALVAGE_SCOUT).unwrap();
    let ability = ability_index(&s, scout, "Return target artifact");
    for target in [
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap(),
        s.find_in_graveyard(P1, &SOL_RING).unwrap(),
    ] {
        assert!(
            activate(
                &s,
                P0,
                scout,
                ability,
                vec![Target::Object(target)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
}

/// Glint Hawk: "When this creature enters, sacrifice it unless you return
/// an artifact you control to its owner's hand." Returning one keeps it.
#[test]
fn glint_hawk_stays_when_you_return_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[GLINT_HAWK])
        .battlefield(P0, &[SOL_RING])
        .mana(P0, ManaType::White, 1)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let s = resolve_top(&cast(&s, P0, &GLINT_HAWK, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![ring]);
    assert!(s.find_on_battlefield(P0, &GLINT_HAWK).is_some());
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
}

/// Glint Hawk: ruling, you may choose to sacrifice it even if you control
/// an artifact (choosing none).
#[test]
fn glint_hawk_is_sacrificed_when_you_decline() {
    let s = Scenario::new()
        .hand(P0, &[GLINT_HAWK])
        .battlefield(P0, &[SOL_RING])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &GLINT_HAWK, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &GLINT_HAWK).is_none());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Glint Hawk: ruling, with no artifact to return you must sacrifice it;
/// an opponent's artifact doesn't count.
#[test]
fn glint_hawk_is_sacrificed_without_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[GLINT_HAWK])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &GLINT_HAWK,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &GLINT_HAWK).is_none());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
}

/// Glimmerpoint Stag: "exile another target permanent. Return that card to
/// the battlefield under its owner's control at the beginning of the next
/// end step." Rulings: it returns even if the Stag has left, and the
/// Stag itself can't be the target.
#[test]
fn glimmerpoint_stag_flickers_another_permanent() {
    let s = Scenario::new()
        .hand(P0, &[GLIMMERPOINT_STAG])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLIMMERPOINT_STAG,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none(), "exiled");
    let s = to_end_step(&s);
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_some(),
        "back under its owner's control"
    );
}

/// Glimmerpoint Stag's card returns even when the Stag is gone by then.
#[test]
fn glimmerpoint_stag_card_returns_without_the_stag() {
    let s = Scenario::new()
        .hand(P0, &[GLIMMERPOINT_STAG, MURDER])
        .battlefield(P0, &[SOL_RING])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Black, 3)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLIMMERPOINT_STAG,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = resolve_top(&s);
    let stag = s.find_on_battlefield(P0, &GLIMMERPOINT_STAG).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(stag)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GLIMMERPOINT_STAG).is_none());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    let s = to_end_step(&s);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Fulgent Distraction: "Choose two target creatures. Tap those creatures,
/// then unattach all Equipment from them." The Equipment stays on the
/// battlefield; one on an untargeted creature stays attached.
#[test]
fn fulgent_distraction_taps_and_unattaches_equipment() {
    let s = Scenario::new()
        .hand(P0, &[FULGENT_DISTRACTION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .attached(P0, &LEONIN_SCIMITAR, P0, &GRIZZLY_BEARS)
        .attached(P1, &BONE_SAW, P1, &HILL_GIANT)
        .attached(P1, &LOXODON_WARHAMMER, P1, &SERRA_ANGEL)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FULGENT_DISTRACTION,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).unwrap().tapped);
    assert!(s.object(giant).unwrap().tapped);
    assert!(!s.object(angel).unwrap().tapped);
    let scimitar = s.find_on_battlefield(P0, &LEONIN_SCIMITAR).unwrap();
    let saw = s.find_on_battlefield(P1, &BONE_SAW).unwrap();
    let hammer = s.find_on_battlefield(P1, &LOXODON_WARHAMMER).unwrap();
    assert_eq!(s.object(scimitar).unwrap().attached_to, None);
    assert_eq!(s.object(saw).unwrap().attached_to, None);
    assert_eq!(s.object(hammer).unwrap().attached_to, Some(angel));
}

/// Fulgent Distraction needs two different creatures as targets.
#[test]
fn fulgent_distraction_needs_two_different_targets() {
    let s = Scenario::new()
        .hand(P0, &[FULGENT_DISTRACTION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FULGENT_DISTRACTION,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &FULGENT_DISTRACTION,
            vec![Target::Object(bears), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Soul Parry: "Prevent all damage one or two target creatures would deal
/// this turn." Ruling: not just combat damage. Two targets: both prevented.
#[test]
fn soul_parry_prevents_damage_from_both_targets() {
    let s = Scenario::new()
        .hand(P0, &[SOUL_PARRY])
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOUL_PARRY,
        vec![Target::Object(giant), Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[giant, bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 20);
}

/// Soul Parry with one target: only that creature's damage is prevented.
#[test]
fn soul_parry_with_one_target_leaves_the_other_creature_alone() {
    let s = Scenario::new()
        .hand(P0, &[SOUL_PARRY])
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOUL_PARRY,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[giant, bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 18, "only the Bears' 2 damage");
}

/// Soul Parry needs at least one target.
#[test]
fn soul_parry_needs_a_target() {
    let s = Scenario::new()
        .hand(P0, &[SOUL_PARRY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    assert!(try_cast(&s, P0, &SOUL_PARRY, vec![], Payment::from_pool()).is_err());
}

/// Abuna Acolyte: "{T}: Prevent the next 1 damage that would be dealt to
/// any target this turn."
#[test]
fn abuna_acolyte_prevents_one_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[ABUNA_ACOLYTE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let acolyte = s.find_on_battlefield(P0, &ABUNA_ACOLYTE).unwrap();
    let i = ability_index(&s, acolyte, "Prevent the next 1 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            acolyte,
            i,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18, "3 damage minus 1 prevented");
}

/// Abuna Acolyte: "{T}: Prevent the next 2 damage that would be dealt to
/// target artifact creature this turn."
#[test]
fn abuna_acolyte_protects_an_artifact_creature_from_two() {
    let s = Scenario::new()
        .battlefield(P0, &[ABUNA_ACOLYTE, ORNITHOPTER, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let acolyte = s.find_on_battlefield(P0, &ABUNA_ACOLYTE).unwrap();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, acolyte, "Prevent the next 2 damage");
    assert!(
        activate(
            &s,
            P0,
            acolyte,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "not an artifact creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            acolyte,
            i,
            vec![Target::Object(thopter)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(thopter)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &ORNITHOPTER).is_some(),
        "3 - 2 = 1 damage on a 0/2"
    );
}

/// P1 attacks P0 with the Hill Giant and Grizzly Bears (and Serra Angel
/// when `three`); P0 holds Dispense Justice with three Plains and `rings`
/// Sol Rings. The state is P0's priority in the declare attackers step.
fn dispense_justice_position(attackers: &[OracleId], rings: usize) -> (GameState, Vec<ObjectId>) {
    let mut mine = vec![PLAINS, PLAINS, PLAINS];
    mine.extend(std::iter::repeat_n(SOL_RING, rings));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, attackers)
        .battlefield(P0, &mine)
        .hand(P0, &[DISPENSE_JUSTICE])
        .build();
    let s = to_declare_attackers(&s);
    let ids: Vec<ObjectId> = attackers
        .iter()
        .map(|a| s.find_on_battlefield(P1, a).unwrap())
        .collect();
    let s = attack(&s, P1, &ids, P0);
    let s = act(&s, GameAction::pass(P1));
    (s, ids)
}

fn cast_dispense_justice(s: &GameState) -> GameState {
    let plains: Vec<ObjectId> = s.find_all_on_battlefield(P0, &PLAINS);
    cast(
        s,
        P0,
        &DISPENSE_JUSTICE,
        vec![Target::Player(P1)],
        Payment::tap(&plains),
    )
}

/// Dispense Justice: "Target player sacrifices an attacking creature of
/// their choice." Ruling: that player chooses as it resolves. Without
/// metalcraft, only one.
#[test]
fn dispense_justice_makes_the_player_sacrifice_one_attacker() {
    let (s, ids) = dispense_justice_position(&[HILL_GIANT, GRIZZLY_BEARS], 0);
    let s = resolve_top(&cast_dispense_justice(&s));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P1, .. })
    ));
    let s = choose(&s, P1, vec![ids[1]]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Dispense Justice: "Metalcraft - That player sacrifices two attacking
/// creatures of their choice instead if you control three or more
/// artifacts."
#[test]
fn dispense_justice_with_metalcraft_takes_two_attackers() {
    let (s, ids) = dispense_justice_position(&[HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL], 3);
    let s = resolve_top(&cast_dispense_justice(&s));
    let s = choose(&s, P1, vec![ids[0], ids[2]]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Dispense Justice with metalcraft but only one attacking creature: it's
/// sacrificed, and a non-attacking creature is safe.
#[test]
fn dispense_justice_with_one_attacker_takes_just_that_one() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, SOL_RING, SOL_RING, SOL_RING])
        .hand(P0, &[DISPENSE_JUSTICE])
        .build();
    let s = to_declare_attackers(&s);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P1, &[giant], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&resolve_top(&cast_dispense_justice(&s)));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Myrsmith: "Whenever you cast an artifact spell, you may pay {1}. If you
/// do, create a 1/1 colorless Myr artifact creature token."
#[test]
fn myrsmith_makes_a_myr_when_you_pay() {
    let s = Scenario::new()
        .battlefield(P0, &[MYRSMITH])
        .hand(P0, &[SOL_RING])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle(&s);
    let myrs = s
        .battlefield
        .iter()
        .filter(|id| s.object(**id).is_some_and(|o| o.card.name == "Myr Token"))
        .count();
    assert_eq!(myrs, 1);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Myrsmith: declining the payment makes nothing; a nonartifact spell
/// doesn't trigger it.
#[test]
fn myrsmith_does_nothing_unpaid_or_for_other_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[MYRSMITH])
        .hand(P0, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    let s = settle(&s);
    let myrs = |s: &GameState| {
        s.battlefield
            .iter()
            .filter(|id| s.object(**id).is_some_and(|o| o.card.name == "Myr Token"))
            .count()
    };
    assert_eq!(myrs(&s), 0);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1, "just the Bears");
}

/// Vigil for the Lost: "Whenever a creature you control dies, you may pay
/// {X}. If you do, you gain X life." Ruling: X is chosen as it resolves.
#[test]
fn vigil_for_the_lost_gains_x_life_when_you_pay() {
    let s = Scenario::new()
        .battlefield(P0, &[VIGIL_FOR_THE_LOST, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool().times(3)));
    assert_eq!(s.player(P0).life, 23);
}

/// Vigil for the Lost: you may decline, and an opponent's creature dying
/// doesn't trigger it.
#[test]
fn vigil_for_the_lost_declined_or_opposing_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[VIGIL_FOR_THE_LOST, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty() && s.pending.is_none(), "no trigger");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert_eq!(s.player(P0).life, 20);
}

fn loyalty_of(s: &GameState, id: ObjectId) -> Option<u32> {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::Loyalty)
        .copied()
}

/// Elspeth Tirel: "+2: You gain 1 life for each creature you control."
#[test]
fn elspeth_tirel_plus_two_gains_life_per_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ELSPETH_TIREL, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let elspeth = s.find_on_battlefield(P0, &ELSPETH_TIREL).unwrap();
    let i = ability_index(&s, elspeth, "1 life for each creature");
    let s = resolve_top(&activate(&s, P0, elspeth, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 22, "two creatures of yours");
    assert_eq!(loyalty_of(&s, elspeth), Some(6));
}

/// Elspeth Tirel: "-2: Create three 1/1 white Soldier creature tokens."
#[test]
fn elspeth_tirel_minus_two_creates_three_soldiers() {
    let s = Scenario::new().battlefield(P0, &[ELSPETH_TIREL]).build();
    let elspeth = s.find_on_battlefield(P0, &ELSPETH_TIREL).unwrap();
    let i = ability_index(&s, elspeth, "Create three");
    let s = resolve_top(&activate(&s, P0, elspeth, i, vec![], Payment::default()).unwrap());
    let soldiers = s
        .battlefield
        .iter()
        .filter(|id| {
            s.object(**id)
                .is_some_and(|o| o.card.name == "Soldier Token")
        })
        .count();
    assert_eq!(soldiers, 3);
    assert_eq!(loyalty_of(&s, elspeth), Some(2));
}

/// Elspeth Tirel: "-5: Destroy all other permanents except for lands and
/// tokens." Ruling: each permanent that isn't a token, a land or Elspeth
/// herself is destroyed (the opponent's too).
#[test]
fn elspeth_tirel_minus_five_destroys_nonland_nontoken_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[ELSPETH_TIREL, MYRSMITH, PLAINS])
        .hand(P0, &[SOL_RING])
        .battlefield(P1, &[HILL_GIANT, ISLAND, SOL_RING])
        .mana(P0, ManaType::Colorless, 3)
        .counters(P0, &ELSPETH_TIREL, CounterKind::Loyalty, 3)
        .build();
    // A Myr token to survive.
    let s = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle(&s);
    let elspeth = s.find_on_battlefield(P0, &ELSPETH_TIREL).unwrap();
    let i = ability_index(&s, elspeth, "Destroy all other");
    let s = resolve_top(&activate(&s, P0, elspeth, i, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield(P0, &ELSPETH_TIREL).is_some());
    assert!(s.find_on_battlefield(P0, &MYRSMITH).is_none());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P0, &PLAINS).is_some());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_some());
    let myrs = s
        .battlefield
        .iter()
        .filter(|id| s.object(**id).is_some_and(|o| o.card.name == "Myr Token"))
        .count();
    assert_eq!(myrs, 1, "the token stays");
}

/// Kemba, Kha Regent: "At the beginning of your upkeep, create a 2/2
/// white Cat creature token for each Equipment attached to Kemba."
#[test]
fn kemba_kha_regent_makes_a_cat_per_attached_equipment() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[KEMBA_KHA_REGENT, GRIZZLY_BEARS])
        .attached(P0, &LEONIN_SCIMITAR, P0, &KEMBA_KHA_REGENT)
        .attached(P1, &BONE_SAW, P0, &KEMBA_KHA_REGENT)
        .attached(P0, &LOXODON_WARHAMMER, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .unknown_library(P1, 3)
        .build();
    let s = settle(&advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0 && !s.stack.is_empty()
    }));
    let cats = s
        .battlefield
        .iter()
        .filter(|id| s.object(**id).is_some_and(|o| o.card.name == "Cat Token"))
        .count();
    assert_eq!(
        cats, 2,
        "two Equipment on Kemba (any controller), not the Bears'"
    );
}

/// Kemba with no Equipment attached makes nothing.
#[test]
fn kemba_kha_regent_without_equipment_makes_nothing() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[KEMBA_KHA_REGENT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 3)
        .build();
    let s = settle(&advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0
    }));
    let s = settle(&s);
    let cats = s
        .battlefield
        .iter()
        .filter(|id| s.object(**id).is_some_and(|o| o.card.name == "Cat Token"))
        .count();
    assert_eq!(cats, 0);
}

/// Sunspear Shikari: "As long as this creature is equipped, it has first
/// strike and lifelink."
#[test]
fn sunspear_shikari_has_first_strike_and_lifelink_only_when_equipped() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNSPEAR_SHIKARI, GRIZZLY_BEARS])
        .attached(P0, &LEONIN_SCIMITAR, P0, &SUNSPEAR_SHIKARI)
        .build();
    let shikari = s.find_on_battlefield(P0, &SUNSPEAR_SHIKARI).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(shikari, Keyword::FirstStrike));
    assert!(s.has_keyword(shikari, Keyword::Lifelink));
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
    let bare = Scenario::new().battlefield(P0, &[SUNSPEAR_SHIKARI]).build();
    let shikari = bare.find_on_battlefield(P0, &SUNSPEAR_SHIKARI).unwrap();
    assert!(!bare.has_keyword(shikari, Keyword::FirstStrike));
    assert!(!bare.has_keyword(shikari, Keyword::Lifelink));
}

/// Indomitable Archangel: with metalcraft, an opponent can't target your
/// artifacts (shroud); without it, they can.
#[test]
fn indomitable_archangel_shroud_stops_targeting_only_with_metalcraft() {
    let build = |rings: usize| {
        let mut mine = vec![INDOMITABLE_ARCHANGEL];
        mine.extend(std::iter::repeat_n(SOL_RING, rings));
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &mine)
            .hand(P1, &[SHATTER])
            .mana(P1, ManaType::Red, 1)
            .mana(P1, ManaType::Colorless, 1)
            .build()
    };
    let s = build(3);
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &SHATTER,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = build(2);
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &SHATTER,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// P0 attacks P1 with `attacker` and stops at the first-strike combat
/// damage step's first priority (damage already dealt).
fn attack_to_first_strike_damage(s: &GameState, attacker: &OracleId) -> GameState {
    let s = to_declare_attackers(s);
    let id = s.find_on_battlefield(P0, attacker).unwrap();
    let s = attack(&s, P0, &[id], P1);
    advance_until(&s, |s| {
        s.turn.step == Step::FirstStrikeCombatDamage && s.priority.is_some()
    })
}

/// Auriok Edgewright ruling: with double strike as the combat damage step
/// begins there is a second combat damage step; if metalcraft is lost
/// before it, the Edgewright doesn't assign damage a second time.
#[test]
fn auriok_edgewright_second_strike_needs_metalcraft_still() {
    let build = || {
        Scenario::new()
            .battlefield(
                P0,
                &[
                    AURIOK_EDGEWRIGHT,
                    SOL_RING,
                    SOL_RING,
                    SOL_RING,
                    MOUNTAIN,
                    MOUNTAIN,
                ],
            )
            .hand(P0, &[SHATTER])
            .build()
    };
    let s = attack_to_first_strike_damage(&build(), &AURIOK_EDGEWRIGHT);
    assert_eq!(s.player(P1).life, 18, "first strike damage");
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 16, "both strikes");

    let s = attack_to_first_strike_damage(&build(), &AURIOK_EDGEWRIGHT);
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHATTER,
        vec![Target::Object(ring)],
        Payment::tap(&mountains),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 18, "no second strike");
}

/// Sunspear Shikari: equipped, it has first strike and lifelink; its
/// damage in the first step gains life, and once the Equipment is gone it
/// deals no second round of damage.
#[test]
fn sunspear_shikari_first_strike_lifelink_while_equipped() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNSPEAR_SHIKARI])
        .attached(P0, &LEONIN_SCIMITAR, P0, &SUNSPEAR_SHIKARI)
        .life(P0, 10)
        .build();
    // The Scimitar gives +1/+1: a 3/3.
    let s = attack_to_first_strike_damage(&s, &SUNSPEAR_SHIKARI);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 13, "lifelink");
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 17, "no damage in the regular step");
}

/// Tempered Steel ruling: damage stays marked, so nonlethal damage on an
/// artifact creature becomes lethal if Tempered Steel leaves.
#[test]
fn tempered_steel_leaving_makes_marked_damage_lethal() {
    let s = Scenario::new()
        .battlefield(P0, &[TEMPERED_STEEL, ORNITHOPTER, PLAINS, PLAINS])
        .hand(P0, &[LIGHTNING_BOLT, DISENCHANT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let steel = s.find_on_battlefield(P0, &TEMPERED_STEEL).unwrap();
    assert_eq!(s.toughness(thopter), Some(4));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(thopter)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_some(), "3 < 4");
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(steel)],
        Payment::tap(&plains),
    ));
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_none(), "3 >= 2");
}

/// Kemba, gone before her ability resolves: the Equipment attached to her
/// as she last existed (608.2h).
#[test]
fn kemba_kha_regent_counts_the_equipment_she_had() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[KEMBA_KHA_REGENT, CARRION_FEEDER])
            .attached(P0, &BONE_SAW, P0, &KEMBA_KHA_REGENT)
            .attached(P0, &LEONIN_SCIMITAR, P0, &KEMBA_KHA_REGENT),
        P0,
    );
    assert_eq!(s.stack.len(), 1);
    let (kemba, feeder) = (bf(&s, P0, &KEMBA_KHA_REGENT), bf(&s, P0, &CARRION_FEEDER));
    let i = ability_index(&s, feeder, "Sacrifice a creature");
    let s = activate(&s, P0, feeder, i, vec![], sacrificing(kemba)).unwrap();
    let s = resolve_stack(&s);
    let cats = s.permanents().filter(|o| o.card.name == "Cat Token");
    assert_eq!(cats.count(), 2);
}
