//! Behaviour tests for the green Duskmourn: House of Horror (DSK) cards:
//! each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Manifest Dread: "Look at the top two cards of your library. Put one onto
/// the battlefield face down as a 2/2 creature and the other into your
/// graveyard."
#[test]
fn manifest_dread_manifests_one_of_the_top_two_cards() {
    let s = Scenario::new()
        .hand(P0, &[MANIFEST_DREAD])
        .library(P0, &[LIGHTNING_BOLT, BEAR_CUB, ISLAND])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &MANIFEST_DREAD, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let top_two: Vec<ObjectId> = s.player(P0).library[..2].to_vec();
    assert!(top_two.iter().all(|id| s.visible_to(*id, P0)), "looked at");
    let bolt = top_two[0];
    let s = choose(&s, P0, vec![bolt]);
    let id = *s.battlefield.last().unwrap();
    let o = s.object(id).unwrap();
    assert!(o.face_down && o.card.oracle_id == Some(LIGHTNING_BOLT));
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    let graveyard: Vec<_> = s
        .player(P0)
        .graveyard
        .iter()
        .map(|id| s.object(*id).unwrap().card.oracle_id.clone())
        .collect();
    assert!(graveyard.contains(&Some(BEAR_CUB)));
    assert!(graveyard.contains(&Some(MANIFEST_DREAD)));
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Valgavoth's Onslaught: "Manifest dread X times, then put X +1/+1
/// counters on each of those creatures."
#[test]
fn valgavoths_onslaught_manifests_dread_x_times_and_grows_each() {
    let s = Scenario::new()
        .hand(P0, &[VALGAVOTHS_ONSLAUGHT])
        .library(P0, &[LIGHTNING_BOLT, BEAR_CUB, ISLAND, FOREST, PLAINS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = cast_x(
        &s,
        P0,
        &VALGAVOTHS_ONSLAUGHT,
        vec![],
        2,
        Payment::from_pool(),
    );
    let mut s = resolve_top(&s);
    for _ in 0..2 {
        let Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { looked, .. },
            ..
        }) = &s.pending
        else {
            panic!("expected the manifest dread choice, got {:?}", s.pending);
        };
        let pick = looked[0];
        s = choose(&s, P0, vec![pick]);
    }
    let face_down: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().face_down)
        .collect();
    assert_eq!(face_down.len(), 2);
    assert!(face_down.iter().all(|id| s.power(*id) == Some(4)));
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Hauntwoods Shrieker: "Whenever this creature attacks, manifest dread."
#[test]
fn hauntwoods_shrieker_manifests_dread_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[HAUNTWOODS_SHRIEKER])
        .library(P0, &[LIGHTNING_BOLT, BEAR_CUB, ISLAND])
        .step(Step::DeclareAttackers)
        .build();
    let shrieker = s.find_on_battlefield(P0, &HAUNTWOODS_SHRIEKER).unwrap();
    let s = attack(&s, P0, &[shrieker], P1);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { looked, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the manifest dread choice, got {:?}", s.pending);
    };
    let s = choose(&s, P0, vec![looked[0]]);
    assert_eq!(
        s.battlefield
            .iter()
            .filter(|id| s.object(**id).unwrap().face_down)
            .count(),
        1
    );
}

/// Manifests Bear Cub and Lightning Bolt face down for P0 (two Manifest
/// Dreads' worth, with a test spell manifesting the top two), with
/// Hauntwoods Shrieker and two Forests; returns the face-down Bear and Bolt.
fn shrieker_with_face_down_bear_and_bolt() -> (GameState, ObjectId, ObjectId) {
    let manifest_two = CardDefinition::sorcery(
        OracleId::new("test-manifest-two"),
        "Test Manifest Two",
        "{0}",
    )
    .spell(vec![], Effect::manifest_top(2));
    let s = Scenario::new()
        .battlefield(P0, &[HAUNTWOODS_SHRIEKER, FOREST, FOREST])
        .card_in_hand(P0, manifest_two)
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Test Manifest Two").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let find = |id: &OracleId| {
        *s.battlefield
            .iter()
            .find(|o| s.object(**o).unwrap().card.oracle_id.as_ref() == Some(id))
            .unwrap()
    };
    let (bear, bolt) = (find(&BEAR_CUB), find(&LIGHTNING_BOLT));
    (s, bear, bolt)
}

/// Hauntwoods Shrieker: "{1}{G}: Reveal target face-down permanent. If it's
/// a creature card, you may turn it face up."
#[test]
fn hauntwoods_shrieker_reveals_and_turns_a_creature_card_face_up() {
    let (s, bear, _) = shrieker_with_face_down_bear_and_bolt();
    let shrieker = s.find_on_battlefield(P0, &HAUNTWOODS_SHRIEKER).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let index = ability_index(&s, shrieker, "Reveal target face-down permanent");
    let s = activate(
        &s,
        P0,
        shrieker,
        index,
        vec![Target::Object(bear)],
        Payment::tap(&forests),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.visible_to(bear, P1), "revealed");
    let s = option(&s, P0, 1);
    assert!(!s.object(bear).unwrap().face_down);
    assert_eq!(s.characteristics(bear).unwrap().oracle_id, Some(BEAR_CUB));
}

/// Hauntwoods Shrieker: a face-down card that isn't a creature card is
/// revealed and stays face down.
#[test]
fn hauntwoods_shrieker_leaves_a_noncreature_card_face_down() {
    let (s, _, bolt) = shrieker_with_face_down_bear_and_bolt();
    let shrieker = s.find_on_battlefield(P0, &HAUNTWOODS_SHRIEKER).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let index = ability_index(&s, shrieker, "Reveal target face-down permanent");
    let s = activate(
        &s,
        P0,
        shrieker,
        index,
        vec![Target::Object(bolt)],
        Payment::tap(&forests),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.pending.is_none(), "no choice: not a creature card");
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l == "a face-down creature is revealed: Lightning Bolt")
    );
    assert!(s.object(bolt).unwrap().face_down);
}

/// The permanent with this oracle id on `player`'s battlefield.
fn on_bf(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} not on {player}'s battlefield"))
}

/// Runs P0's turn to the first postcombat main phase (survival's second
/// main phase) and stops when its trigger is waiting for targets or on the
/// stack.
fn to_survival_trigger(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::PostcombatMain && (s.pending.is_some() || !s.stack.is_empty())
    })
}

/// Answers a trigger's target decision, if one is asked.
fn targets_if_asked(s: &GameState, targets: Vec<Target>) -> GameState {
    match &s.pending {
        Some(Decision::TriggerTargets { player, .. }) => choose_targets(s, *player, targets),
        _ => s.clone(),
    }
}

/// The face-down permanents on the battlefield.
fn face_down_count(s: &GameState) -> usize {
    s.battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().face_down)
        .count()
}

/// Answers a pending manifest dread choice with the first card looked at.
fn manifest_first(s: &GameState) -> GameState {
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseCards { looked, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the manifest dread choice, got {:?}", s.pending);
    };
    choose(s, *player, vec![looked[0]])
}

/// Altanak, the Thrice-Called: "Whenever Altanak becomes the target of a
/// spell or ability an opponent controls, draw a card." The opponent's
/// Shock draws you a card.
#[test]
fn altanak_draws_when_an_opponent_targets_it() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ALTANAK_THE_THRICE_CALLED])
        .hand(P1, &[SHOCK])
        .library(P0, &[FOREST, FOREST])
        .mana(P1, ManaType::Red, 1)
        .build();
    let altanak = on_bf(&s, P0, &ALTANAK_THE_THRICE_CALLED);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(altanak)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the trigger is above Shock");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Altanak targeted by its own controller's spell doesn't draw.
#[test]
fn altanak_ignores_its_controllers_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[ALTANAK_THE_THRICE_CALLED])
        .hand(P0, &[HORRID_VIGOR])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let altanak = on_bf(&s, P0, &ALTANAK_THE_THRICE_CALLED);
    let s = cast(
        &s,
        P0,
        &HORRID_VIGOR,
        vec![Target::Object(altanak)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Altanak: "{1}{G}, Discard this card: Return target land card from your
/// graveyard to the battlefield tapped." Works from hand; a nonland card in
/// the graveyard isn't a legal target.
#[test]
fn altanak_discards_itself_to_return_a_land_tapped() {
    let s = Scenario::new()
        .hand(P0, &[ALTANAK_THE_THRICE_CALLED])
        .graveyard(P0, &[FOREST, BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let altanak = s.find_in_hand(P0, &ALTANAK_THE_THRICE_CALLED).unwrap();
    let index = ability_index(&s, altanak, "Discard this card");
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        activate(
            &s,
            P0,
            altanak,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = activate(
        &s,
        P0,
        altanak,
        index,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let land = on_bf(&s, P0, &FOREST);
    assert!(s.object(land).unwrap().tapped);
    assert!(
        s.find_in_graveyard(P0, &ALTANAK_THE_THRICE_CALLED)
            .is_some()
    );
}

/// Anthropede enters with a Room (Surgical Suite // Hospital Room, locked)
/// on the opponent's side and a Forest in hand, plus `extra` mana left in
/// the pool; its enter trigger is resolved and the discard-or-pay choice is
/// pending.
fn anthropede_enters(extra: u32) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, &[ANTHROPEDE, FOREST])
        .battlefield(P1, &[SURGICAL_SUITE_HOSPITAL_ROOM])
        .mana(P0, ManaType::Green, 4 + extra)
        .build();
    let room = on_bf(&s, P1, &SURGICAL_SUITE_HOSPITAL_ROOM);
    let s = resolve_top(&cast(&s, P0, &ANTHROPEDE, vec![], Payment::from_pool()));
    (resolve_top(&s), room)
}

/// Anthropede: "When this creature enters, you may discard a card or pay
/// {2}. When you do, destroy target Room." Discarding a card pays.
#[test]
fn anthropede_discards_a_card_to_destroy_a_room() {
    let (s, room) = anthropede_enters(0);
    // Options: discard (0), pay {2} (1), neither (2).
    let s = option(&s, P0, 0);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let s = targets_if_asked(&s, vec![Target::Object(room)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(
        s.find_in_graveyard(P1, &SURGICAL_SUITE_HOSPITAL_ROOM)
            .is_some()
    );
}

/// Anthropede: paying {2} also pays.
#[test]
fn anthropede_pays_two_to_destroy_a_room() {
    let (s, room) = anthropede_enters(2);
    let s = option(&s, P0, 1);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = targets_if_asked(&s, vec![Target::Object(room)]);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "nothing discarded");
    assert!(
        s.find_in_graveyard(P1, &SURGICAL_SUITE_HOSPITAL_ROOM)
            .is_some()
    );
}

/// Anthropede: paying neither does nothing, and the Room stays.
#[test]
fn anthropede_pays_nothing_and_destroys_nothing() {
    let (s, _) = anthropede_enters(2);
    let s = option(&s, P0, 2);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(
        s.find_on_battlefield(P1, &SURGICAL_SUITE_HOSPITAL_ROOM)
            .is_some()
    );
}

/// Anthropede's destroy needs a Room: its only target kind.
#[test]
fn anthropede_cannot_target_a_nonroom() {
    let s = Scenario::new()
        .hand(P0, &[ANTHROPEDE, FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &ANTHROPEDE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(
        s.pending.is_none() && s.stack.is_empty(),
        "no Room to target"
    );
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Balustrade Wurm: "Delirium — {2}{G}{G}: Return this card from your
/// graveyard to the battlefield with a finality counter on it. Activate
/// only if there are four or more card types among cards in your graveyard
/// and only as a sorcery." Creature, land, instant and sorcery: four types.
#[test]
fn balustrade_wurm_returns_from_the_graveyard_with_delirium() {
    let s = Scenario::new()
        .graveyard(P0, &[BALUSTRADE_WURM, FOREST, SHOCK, MANIFEST_DREAD])
        .mana(P0, ManaType::Green, 4)
        .build();
    let wurm = s.find_in_graveyard(P0, &BALUSTRADE_WURM).unwrap();
    let index = ability_index(&s, wurm, "Delirium");
    let s = activate(&s, P0, wurm, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let wurm = on_bf(&s, P0, &BALUSTRADE_WURM);
    assert_eq!(s.object(wurm).unwrap().counter(&CounterKind::finality()), 1);
}

/// Balustrade Wurm: three card types in the graveyard isn't delirium.
#[test]
fn balustrade_wurm_needs_four_card_types() {
    let s = Scenario::new()
        .graveyard(P0, &[BALUSTRADE_WURM, FOREST, SHOCK])
        .mana(P0, ManaType::Green, 4)
        .build();
    let wurm = s.find_in_graveyard(P0, &BALUSTRADE_WURM).unwrap();
    let index = ability_index(&s, wurm, "Delirium");
    assert!(activate(&s, P0, wurm, index, vec![], Payment::from_pool()).is_err());
}

/// Balustrade Wurm: only as a sorcery (the beginning of combat is refused).
#[test]
fn balustrade_wurm_returns_only_at_sorcery_speed() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .graveyard(P0, &[BALUSTRADE_WURM, FOREST, SHOCK, MANIFEST_DREAD])
        .mana(P0, ManaType::Green, 4)
        .build();
    let wurm = s.find_in_graveyard(P0, &BALUSTRADE_WURM).unwrap();
    let index = ability_index(&s, wurm, "Delirium");
    assert!(activate(&s, P0, wurm, index, vec![], Payment::from_pool()).is_err());
}

/// Balustrade Wurm: "This spell can't be countered." The opponent's
/// Counterspell resolves and does nothing.
#[test]
fn balustrade_wurm_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[BALUSTRADE_WURM])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Green, 5)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &BALUSTRADE_WURM, vec![], Payment::from_pool());
    let wurm_spell = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(wurm_spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BALUSTRADE_WURM).is_some());
}

/// Balustrade Wurm has trample and haste.
#[test]
fn balustrade_wurm_has_trample_and_haste() {
    let s = Scenario::new().battlefield(P0, &[BALUSTRADE_WURM]).build();
    let wurm = on_bf(&s, P0, &BALUSTRADE_WURM);
    assert!(s.has_keyword(wurm, Keyword::Trample) && s.has_keyword(wurm, Keyword::Haste));
}

/// Bashful Beastie: "When this creature dies, manifest dread."
#[test]
fn bashful_beastie_manifests_dread_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BASHFUL_BEASTIE])
        .hand(P1, &[MURDER])
        .active_player(P1)
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, ISLAND])
        .mana(P1, ManaType::Black, 3)
        .build();
    let beastie = on_bf(&s, P0, &BASHFUL_BEASTIE);
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(beastie)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = manifest_first(&s);
    assert_eq!(face_down_count(&s), 1);
    let face_down = *s.battlefield.last().unwrap();
    assert_eq!(s.object(face_down).unwrap().controller, P0);
    assert_eq!(
        (s.power(face_down), s.toughness(face_down)),
        (Some(2), Some(2))
    );
}

/// Break Down the Door: "Choose one — Exile target artifact. / Exile target
/// enchantment. / Manifest dread." Each mode, and a mode's wrong target.
#[test]
fn break_down_the_door_exiles_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[BREAK_DOWN_THE_DOOR])
        .battlefield(P1, &[SOL_RING, LEYLINE_OF_HOPE])
        .mana(P0, ManaType::Green, 3)
        .build();
    let ring = on_bf(&s, P1, &SOL_RING);
    let leyline = on_bf(&s, P1, &LEYLINE_OF_HOPE);
    assert!(
        try_cast_mode(&s, leyline, 0).is_err(),
        "the artifact mode needs an artifact"
    );
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &BREAK_DOWN_THE_DOOR,
        vec![Target::Object(ring)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &LEYLINE_OF_HOPE).is_some());
}

/// Casts Break Down the Door in `mode` at `target`, for the refused case.
fn try_cast_mode(s: &GameState, target: ObjectId, mode: usize) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &BREAK_DOWN_THE_DOOR).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(target)])
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Break Down the Door's enchantment mode.
#[test]
fn break_down_the_door_exiles_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[BREAK_DOWN_THE_DOOR])
        .battlefield(P1, &[SOL_RING, LEYLINE_OF_HOPE])
        .mana(P0, ManaType::Green, 3)
        .build();
    let ring = on_bf(&s, P1, &SOL_RING);
    let leyline = on_bf(&s, P1, &LEYLINE_OF_HOPE);
    assert!(
        try_cast_mode(&s, ring, 1).is_err(),
        "the enchantment mode needs an enchantment"
    );
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &BREAK_DOWN_THE_DOOR,
        vec![Target::Object(leyline)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_on_battlefield(P1, &LEYLINE_OF_HOPE).is_none());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
}

/// Break Down the Door's manifest dread mode, at instant speed.
#[test]
fn break_down_the_door_manifests_dread() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .hand(P0, &[BREAK_DOWN_THE_DOOR])
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &BREAK_DOWN_THE_DOOR,
        vec![],
        Payment::from_pool(),
        Some(2),
    ));
    let s = manifest_first(&s);
    assert_eq!(face_down_count(&s), 1);
}

/// Cathartic Parting: "The owner of target artifact or enchantment an
/// opponent controls shuffles it into their library. You may shuffle up to
/// four target cards from your graveyard into your library."
#[test]
fn cathartic_parting_shuffles_their_permanent_and_your_graveyard_cards() {
    let s = Scenario::new()
        .hand(P0, &[CATHARTIC_PARTING])
        .battlefield(P1, &[SOL_RING])
        .graveyard(P0, &[BEAR_CUB, FOREST, SHOCK])
        .library(P0, &[ISLAND])
        .library(P1, &[PLAINS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let ring = on_bf(&s, P1, &SOL_RING);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CATHARTIC_PARTING,
        vec![
            Target::Object(ring),
            Target::Object(bear),
            Target::Object(forest),
        ],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert_eq!(
        s.player(P1).library.len(),
        2,
        "Sol Ring went to its owner's library"
    );
    assert_eq!(
        s.player(P0).library.len(),
        3,
        "Bear Cub and Forest joined the library"
    );
    assert_eq!(
        s.player(P0).graveyard.len(),
        2,
        "Shock stays, with the spell itself"
    );
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
}

/// Cathartic Parting: the graveyard cards are optional ("up to four").
#[test]
fn cathartic_parting_may_decline_the_graveyard_shuffle() {
    let s = Scenario::new()
        .hand(P0, &[CATHARTIC_PARTING])
        .battlefield(P1, &[SOL_RING])
        .graveyard(P0, &[BEAR_CUB])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Green, 2)
        .build();
    let ring = on_bf(&s, P1, &SOL_RING);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CATHARTIC_PARTING,
        vec![Target::Object(ring), Target::Object(bear)],
        Payment::from_pool(),
    ));
    // "You may shuffle": asked as it resolves, after the first sentence.
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    let s = option(&s, P0, 0);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
    assert!(
        !s.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::Shuffled { player, .. } if *player == P0)),
        "declined: the caster's library isn't shuffled"
    );
}

/// Rule 701.24d (and the card's ruling): with no graveyard card targeted,
/// accepting still shuffles the caster's library.
#[test]
fn cathartic_parting_may_shuffle_with_no_card_targeted() {
    let s = Scenario::new()
        .hand(P0, &[CATHARTIC_PARTING])
        .battlefield(P1, &[SOL_RING])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Green, 2)
        .build();
    let ring = on_bf(&s, P1, &SOL_RING);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CATHARTIC_PARTING,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    assert!(
        s.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::Shuffled { player, .. } if *player == P0))
    );
}

#[test]
fn cathartic_parting_needs_only_the_opponents_permanent() {
    let s = Scenario::new()
        .hand(P0, &[CATHARTIC_PARTING])
        .battlefield(P1, &[LEYLINE_OF_HOPE])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let leyline = on_bf(&s, P1, &LEYLINE_OF_HOPE);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CATHARTIC_PARTING,
        vec![Target::Object(leyline)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P1, &LEYLINE_OF_HOPE).is_none());
    assert_eq!(s.player(P1).library.len(), 1);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Cathartic Parting can't take your own artifact or enchantment.
#[test]
fn cathartic_parting_cannot_target_your_own_permanent() {
    let s = Scenario::new()
        .hand(P0, &[CATHARTIC_PARTING])
        .battlefield(P0, &[SOL_RING])
        .mana(P0, ManaType::Green, 2)
        .build();
    let ring = on_bf(&s, P0, &SOL_RING);
    assert!(
        try_cast(
            &s,
            P0,
            &CATHARTIC_PARTING,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Cautious Survivor: "Survival — At the beginning of your second main
/// phase, if this creature is tapped, you gain 2 life."
#[test]
fn cautious_survivor_gains_2_life_when_tapped() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield_tapped(P0, &[CAUTIOUS_SURVIVOR])
        .build();
    let s = to_survival_trigger(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// Cautious Survivor untapped: nothing.
#[test]
fn cautious_survivor_does_nothing_untapped() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield(P0, &[CAUTIOUS_SURVIVOR])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

/// Defiant Survivor: "Survival — ..., manifest dread."
#[test]
fn defiant_survivor_manifests_dread_when_tapped() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield_tapped(P0, &[DEFIANT_SURVIVOR])
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, ISLAND])
        .build();
    let s = to_survival_trigger(&s);
    let s = resolve_top(&s);
    let s = manifest_first(&s);
    assert_eq!(face_down_count(&s), 1);
}

/// Defiant Survivor untapped: nothing.
#[test]
fn defiant_survivor_does_nothing_untapped() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield(P0, &[DEFIANT_SURVIVOR])
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, ISLAND])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(face_down_count(&s), 0);
}

/// Coordinated Clobbering: "Tap one or two target untapped creatures you
/// control. They each deal damage equal to their power to target creature an
/// opponent controls." Two creatures: each deals its own power (2 + 3 kills
/// a 5/5, neither alone does).
#[test]
fn coordinated_clobbering_taps_two_and_each_deals_its_power() {
    let s = Scenario::new()
        .hand(P0, &[COORDINATED_CLOBBERING])
        .battlefield(P0, &[BEAR_CUB, DEFIANT_SURVIVOR])
        .battlefield(P1, &[SIEGE_WURM])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let survivor = on_bf(&s, P0, &DEFIANT_SURVIVOR);
    let wurm = on_bf(&s, P1, &SIEGE_WURM);
    let s = resolve_top(&cast(
        &s,
        P0,
        &COORDINATED_CLOBBERING,
        vec![
            Target::Object(bear),
            Target::Object(survivor),
            Target::Object(wurm),
        ],
        Payment::from_pool(),
    ));
    assert!(s.object(bear).unwrap().tapped && s.object(survivor).unwrap().tapped);
    assert!(s.find_in_graveyard(P1, &SIEGE_WURM).is_some());
}

/// Coordinated Clobbering with one creature ("one or two"): only it taps
/// and deals damage.
#[test]
fn coordinated_clobbering_works_with_one_creature() {
    let s = Scenario::new()
        .hand(P0, &[COORDINATED_CLOBBERING])
        .battlefield(P0, &[BEAR_CUB, DEFIANT_SURVIVOR])
        .battlefield(P1, &[SIEGE_WURM])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let survivor = on_bf(&s, P0, &DEFIANT_SURVIVOR);
    let wurm = on_bf(&s, P1, &SIEGE_WURM);
    let s = resolve_top(&cast(
        &s,
        P0,
        &COORDINATED_CLOBBERING,
        vec![Target::Object(bear), Target::Unchosen, Target::Object(wurm)],
        Payment::from_pool(),
    ));
    assert!(s.object(bear).unwrap().tapped);
    assert!(!s.object(survivor).unwrap().tapped);
    assert_eq!(s.object(wurm).unwrap().damage, 2);
}

/// Coordinated Clobbering: the creatures must be untapped and yours, the
/// damaged one an opponent's.
#[test]
fn coordinated_clobbering_refuses_tapped_and_own_targets() {
    let s = Scenario::new()
        .hand(P0, &[COORDINATED_CLOBBERING])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .battlefield(P0, &[SIEGE_WURM])
        .battlefield(P1, &[SIEGE_WURM])
        .mana(P0, ManaType::Green, 1)
        .build();
    let tapped_bear = on_bf(&s, P0, &BEAR_CUB);
    let my_wurm = on_bf(&s, P0, &SIEGE_WURM);
    let their_wurm = on_bf(&s, P1, &SIEGE_WURM);
    let attempt = |targets: Vec<Target>| {
        try_cast(
            &s,
            P0,
            &COORDINATED_CLOBBERING,
            targets,
            Payment::from_pool(),
        )
    };
    assert!(
        attempt(vec![
            Target::Object(tapped_bear),
            Target::Unchosen,
            Target::Object(their_wurm)
        ])
        .is_err(),
        "tapped"
    );
    assert!(
        attempt(vec![
            Target::Object(my_wurm),
            Target::Unchosen,
            Target::Object(tapped_bear)
        ])
        .is_err(),
        "own creature as the victim"
    );
    assert!(
        attempt(vec![
            Target::Object(their_wurm),
            Target::Unchosen,
            Target::Object(their_wurm)
        ])
        .is_err(),
        "an opponent's creature as the source"
    );
    assert!(
        attempt(vec![
            Target::Object(my_wurm),
            Target::Unchosen,
            Target::Object(their_wurm)
        ])
        .is_ok()
    );
}

/// A test spell that manifests the top card of the library.
fn test_manifest() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-manifest"), "Test Manifest", "{0}")
        .spell(vec![], Effect::manifest_top(1))
}

/// Cryptid Inspector: "Whenever a face-down permanent you control enters
/// ..., put a +1/+1 counter on this creature." Manifesting does it.
#[test]
fn cryptid_inspector_grows_when_a_face_down_permanent_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[CRYPTID_INSPECTOR])
        .card_in_hand(P0, test_manifest())
        .library(P0, &[BEAR_CUB, ISLAND])
        .build();
    let inspector = on_bf(&s, P0, &CRYPTID_INSPECTOR);
    let card = s.find_in_hand_named(P0, "Test Manifest").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(
        s.object(inspector)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Cryptid Inspector: "... and whenever this creature or another permanent
/// you control is turned face up": turning the manifested Bear Cub up is a
/// second counter.
#[test]
fn cryptid_inspector_grows_when_a_permanent_is_turned_face_up() {
    let s = Scenario::new()
        .battlefield(P0, &[CRYPTID_INSPECTOR, FOREST, FOREST])
        .card_in_hand(P0, test_manifest())
        .library(P0, &[BEAR_CUB, ISLAND])
        .build();
    let inspector = on_bf(&s, P0, &CRYPTID_INSPECTOR);
    let card = s.find_in_hand_named(P0, "Test Manifest").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    let bear = *s.battlefield.last().unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, bear)
            .payment(Payment::tap(&forests))
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(
        s.object(inspector)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2,
        "once entering face down, once turned face up"
    );
}

/// Cryptid Inspector: an opponent's face-down permanent doesn't count.
#[test]
fn cryptid_inspector_ignores_the_opponents_face_down_permanents() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CRYPTID_INSPECTOR])
        .card_in_hand(P1, test_manifest())
        .library(P1, &[BEAR_CUB, ISLAND])
        .build();
    let inspector = on_bf(&s, P0, &CRYPTID_INSPECTOR);
    let card = s.find_in_hand_named(P1, "Test Manifest").unwrap();
    let s = cast_from(&s, P1, card, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(
        s.object(inspector)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Enduring Vitality: "Creatures you control have "{T}: Add one mana of any
/// color."" Yours do, the opponent's don't.
#[test]
fn enduring_vitality_lets_your_creatures_tap_for_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[ENDURING_VITALITY, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let their_bear = on_bf(&s, P1, &BEAR_CUB);
    let mana_index = |id: ObjectId| {
        s.characteristics(id)
            .unwrap()
            .abilities
            .iter()
            .position(|a| matches!(a, Ability::Activated(_)))
    };
    assert!(mana_index(their_bear).is_none());
    let index = mana_index(bear).expect("a mana ability");
    let s = activate_for_mana(&s, P0, bear, index, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(s.object(bear).unwrap().tapped);
}

/// Enduring Vitality: it returns as an enchantment (not a creature) when
/// it dies, and still gives your creatures the mana ability.
#[test]
fn enduring_vitality_returns_as_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[ENDURING_VITALITY, BEAR_CUB])
        .hand(P1, &[MURDER])
        .active_player(P1)
        .mana(P1, ManaType::Black, 3)
        .build();
    let vitality = on_bf(&s, P0, &ENDURING_VITALITY);
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(vitality)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.stack.is_empty() && s.pending.is_none());
    let back = on_bf(&s, P0, &ENDURING_VITALITY);
    let c = s.characteristics(back).unwrap();
    assert!(c.types.contains(&CardType::Enchantment));
    assert!(!c.types.contains(&CardType::Creature));
    let bear = on_bf(&s, P0, &BEAR_CUB);
    assert!(
        s.characteristics(bear)
            .unwrap()
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::Activated(_)))
    );
}

/// Fear of Exposure: "As an additional cost to cast this spell, tap two
/// untapped creatures and/or lands you control." Tapping a creature and a
/// land pays; one alone doesn't.
#[test]
fn fear_of_exposure_taps_a_creature_and_a_land_to_cast() {
    let s = Scenario::new()
        .hand(P0, &[FEAR_OF_EXPOSURE])
        .battlefield(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let forest = on_bf(&s, P0, &FOREST);
    let pay_with = |tapped: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(tapped)],
        ..Payment::from_pool()
    };
    assert!(
        try_cast(&s, P0, &FEAR_OF_EXPOSURE, vec![], pay_with(vec![bear])).is_err(),
        "one isn't enough"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &FEAR_OF_EXPOSURE,
        vec![],
        pay_with(vec![bear, forest]),
    ));
    let fear = on_bf(&s, P0, &FEAR_OF_EXPOSURE);
    assert!(s.object(bear).unwrap().tapped && s.object(forest).unwrap().tapped);
    assert_eq!((s.power(fear), s.toughness(fear)), (Some(5), Some(4)));
    assert!(s.has_keyword(fear, Keyword::Trample));
}

/// Fear of Exposure: tapped permanents can't be tapped again for the cost.
#[test]
fn fear_of_exposure_needs_untapped_permanents() {
    let s = Scenario::new()
        .hand(P0, &[FEAR_OF_EXPOSURE])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .battlefield(P0, &[FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let forest = on_bf(&s, P0, &FOREST);
    assert!(
        try_cast(
            &s,
            P0,
            &FEAR_OF_EXPOSURE,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bear, forest])],
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
}

/// Flesh Burrower: "Whenever this creature attacks, another target creature
/// you control gains deathtouch until end of turn." Itself isn't legal.
#[test]
fn flesh_burrower_gives_another_creature_deathtouch() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FLESH_BURROWER, BEAR_CUB])
        .build();
    let burrower = on_bf(&s, P0, &FLESH_BURROWER);
    let bear = on_bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(burrower, Keyword::Deathtouch));
    assert!(!s.has_keyword(bear, Keyword::Deathtouch));
    let s = attack(&s, P0, &[burrower], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(burrower)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not itself"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
}

/// Frantic Strength: "Flash. Enchant creature. Enchanted creature gets +2/+2
/// and has trample." Cast at the beginning of combat.
#[test]
fn frantic_strength_pumps_with_flash() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .hand(P0, &[FRANTIC_STRENGTH])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FRANTIC_STRENGTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Trample));
}

/// Grasping Longneck: "When this creature dies, you gain 2 life."
#[test]
fn grasping_longneck_gains_2_life_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GRASPING_LONGNECK])
        .hand(P1, &[MURDER])
        .active_player(P1)
        .mana(P1, ManaType::Black, 3)
        .build();
    let longneck = on_bf(&s, P0, &GRASPING_LONGNECK);
    assert!(s.has_keyword(longneck, Keyword::Reach));
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(longneck)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// Horrid Vigor: "Target creature gains deathtouch and indestructible until
/// end of turn."
#[test]
fn horrid_vigor_grants_deathtouch_and_indestructible() {
    let s = Scenario::new()
        .hand(P0, &[HORRID_VIGOR])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &HORRID_VIGOR,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
}

/// Insidious Fungus: "{2}, Sacrifice this creature: Choose one — Destroy
/// target artifact. / Destroy target enchantment. / Draw a card. Then you
/// may put a land card from your hand onto the battlefield tapped." Activates
/// the mode chosen as it's activated.
fn fungus_mode(
    s: &GameState,
    mode: usize,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let fungus = on_bf(s, P0, &INSIDIOUS_FUNGUS);
    let index = ability_index(s, fungus, "Sacrifice this creature");
    apply(
        s,
        GameAction::activate(P0, fungus, index)
            .mode(mode)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

#[test]
fn insidious_fungus_destroys_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[INSIDIOUS_FUNGUS])
        .battlefield(P1, &[SOL_RING, LEYLINE_OF_HOPE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let ring = on_bf(&s, P1, &SOL_RING);
    let leyline = on_bf(&s, P1, &LEYLINE_OF_HOPE);
    assert!(fungus_mode(&s, 0, vec![Target::Object(leyline)]).is_err());
    let s = resolve_top(&fungus_mode(&s, 0, vec![Target::Object(ring)]).unwrap());
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(
        s.find_in_graveyard(P0, &INSIDIOUS_FUNGUS).is_some(),
        "sacrificed"
    );
}

#[test]
fn insidious_fungus_destroys_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[INSIDIOUS_FUNGUS])
        .battlefield(P1, &[SOL_RING, LEYLINE_OF_HOPE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let ring = on_bf(&s, P1, &SOL_RING);
    let leyline = on_bf(&s, P1, &LEYLINE_OF_HOPE);
    assert!(fungus_mode(&s, 1, vec![Target::Object(ring)]).is_err());
    let s = resolve_top(&fungus_mode(&s, 1, vec![Target::Object(leyline)]).unwrap());
    assert!(s.find_in_graveyard(P1, &LEYLINE_OF_HOPE).is_some());
}

#[test]
fn insidious_fungus_draws_and_puts_a_land_onto_the_battlefield_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[INSIDIOUS_FUNGUS])
        .hand(P0, &[ISLAND])
        .library(P0, &[FOREST, BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&fungus_mode(&s, 2, vec![]).unwrap());
    // Both lands in hand now; put the Forest onto the battlefield.
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let land = on_bf(&s, P0, &FOREST);
    assert!(s.object(land).unwrap().tapped);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn insidious_fungus_may_decline_to_put_a_land_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[INSIDIOUS_FUNGUS])
        .hand(P0, &[ISLAND])
        .library(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&fungus_mode(&s, 2, vec![]).unwrap());
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Moves a Hedge Shredder into attack: crews it with the Bear Cub, goes to
/// declare attackers and attacks, leaving the "you may mill two cards"
/// trigger on the stack.
fn shredder_attacks(s: &GameState) -> GameState {
    let shredder = on_bf(s, P0, &HEDGE_SHREDDER);
    let bear = on_bf(s, P0, &BEAR_CUB);
    let i = ability_index(s, shredder, "Crew");
    let s = resolve_top(
        &activate(
            s,
            P0,
            shredder,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bear])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, &[shredder], P1)
}

/// Hedge Shredder: "Whenever this Vehicle attacks, you may mill two cards."
/// "Whenever one or more land cards are put into your graveyard from your
/// library, put them onto the battlefield tapped." Milling a land and a
/// creature: the land comes out tapped, the creature stays.
#[test]
fn hedge_shredder_mills_and_puts_milled_lands_onto_the_battlefield() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[HEDGE_SHREDDER, BEAR_CUB])
        .library(P0, &[FOREST, SOL_RING, ISLAND])
        .build();
    let s = shredder_attacks(&s);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = advance_until(&s, |s| s.stack.is_empty() && s.pending.is_none());
    let forest = on_bf(&s, P0, &FOREST);
    assert!(s.object(forest).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_none());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Hedge Shredder: declining the mill leaves the library alone.
#[test]
fn hedge_shredder_may_decline_to_mill() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[HEDGE_SHREDDER, BEAR_CUB])
        .library(P0, &[FOREST, SOL_RING, ISLAND])
        .build();
    let s = shredder_attacks(&s);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Hedge Shredder triggers on lands milled by anything: Wary Watchdog's
/// surveil isn't a mill, but an opponent's milled lands aren't "your
/// graveyard": nothing happens for them.
#[test]
fn hedge_shredder_ignores_lands_milled_from_the_opponents_library() {
    let mill = CardDefinition::sorcery(OracleId::new("test-mill"), "Test Mill", "{0}").spell(
        vec![],
        Effect::Mill {
            player: PlayerRef::EachOpponent,
            count: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[HEDGE_SHREDDER])
        .card_in_hand(P0, mill)
        .library(P1, &[FOREST, ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Test Mill").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
}

/// House Cartographer: "Survival — ... reveal cards from the top of your
/// library until you reveal a land card. Put that card into your hand and
/// the rest on the bottom of your library in a random order."
#[test]
fn house_cartographer_finds_a_land() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield_tapped(P0, &[HOUSE_CARTOGRAPHER])
        .library(P0, &[BEAR_CUB, SHOCK, FOREST, ISLAND])
        .build();
    let s = to_survival_trigger(&s);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(ISLAND));
    let bottom: Vec<_> = s.player(P0).library[1..]
        .iter()
        .map(|id| s.object(*id).unwrap().card.oracle_id.clone())
        .collect();
    assert!(bottom.contains(&Some(BEAR_CUB)) && bottom.contains(&Some(SHOCK)));
}

#[test]
fn house_cartographer_does_nothing_untapped() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield(P0, &[HOUSE_CARTOGRAPHER])
        .library(P0, &[FOREST])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    assert!(s.stack.is_empty());
    assert!(s.player(P0).hand.is_empty());
}

/// Kona, Rescue Beastie: "Survival — ..., you may put a permanent card from
/// your hand onto the battlefield." A permanent card can be put; a spell
/// card can't be chosen.
#[test]
fn kona_puts_a_permanent_card_from_hand_onto_the_battlefield() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield_tapped(P0, &[KONA_RESCUE_BEASTIE])
        .hand(P0, &[BEAR_CUB, SHOCK])
        .build();
    let s = to_survival_trigger(&s);
    let s = resolve_top(&s);
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![shock]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an instant isn't a permanent card"
    );
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
}

#[test]
fn kona_may_decline() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield_tapped(P0, &[KONA_RESCUE_BEASTIE])
        .hand(P0, &[BEAR_CUB])
        .build();
    let s = to_survival_trigger(&s);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

#[test]
fn kona_does_nothing_untapped() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield(P0, &[KONA_RESCUE_BEASTIE])
        .hand(P0, &[BEAR_CUB])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Index of the last activated ability of `id` (a granted mana ability).
fn last_activated(s: &GameState, id: ObjectId) -> Option<usize> {
    s.characteristics(id)
        .unwrap()
        .abilities
        .iter()
        .rposition(|a| matches!(a, Ability::Activated(_)))
}

/// Greenhouse: "Lands you control have "{T}: Add one mana of any color."" A
/// Forest taps for blue; only while the Greenhouse door is unlocked.
#[test]
fn greenhouse_lets_your_lands_tap_for_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[GREENHOUSE_RICKETY_GAZEBO, FOREST])
        .battlefield(P1, &[FOREST])
        .unlocked(P0, &GREENHOUSE_RICKETY_GAZEBO, &[SplitHalf::Left])
        .build();
    let forest = on_bf(&s, P0, &FOREST);
    assert_eq!(
        s.characteristics(on_bf(&s, P1, &FOREST))
            .unwrap()
            .abilities
            .iter()
            .filter(|a| matches!(a, Ability::Activated(_)))
            .count(),
        1,
        "the opponent's land is unchanged"
    );
    let index = last_activated(&s, forest).unwrap();
    let s = activate_for_mana(&s, P0, forest, index, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Greenhouse: with only Rickety Gazebo's door unlocked, nothing changes.
#[test]
fn greenhouse_does_nothing_while_locked() {
    let s = Scenario::new()
        .battlefield(P0, &[GREENHOUSE_RICKETY_GAZEBO, FOREST])
        .unlocked(P0, &GREENHOUSE_RICKETY_GAZEBO, &[SplitHalf::Right])
        .build();
    let forest = on_bf(&s, P0, &FOREST);
    assert_eq!(
        s.characteristics(forest)
            .unwrap()
            .abilities
            .iter()
            .filter(|a| matches!(a, Ability::Activated(_)))
            .count(),
        1
    );
}

/// Rickety Gazebo: "When you unlock this door, mill four cards, then return
/// up to two permanent cards from among them to your hand." Four milled, two
/// permanents returned; a nonpermanent isn't an option.
#[test]
fn rickety_gazebo_mills_four_and_returns_up_to_two_permanents() {
    let s = Scenario::new()
        .hand(P0, &[GREENHOUSE_RICKETY_GAZEBO])
        .library(P0, &[BEAR_CUB, FOREST, SHOCK, ISLAND, PLAINS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = cast_room_half(
        &s,
        P0,
        &GREENHOUSE_RICKETY_GAZEBO,
        SplitHalf::Right,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![shock]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bear, forest]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).library.len(), 1, "Plains wasn't milled");
}

/// Rickety Gazebo: "up to two": none is fine.
#[test]
fn rickety_gazebo_may_return_none() {
    let s = Scenario::new()
        .hand(P0, &[GREENHOUSE_RICKETY_GAZEBO])
        .library(P0, &[BEAR_CUB, FOREST, SHOCK, ISLAND, PLAINS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = cast_room_half(
        &s,
        P0,
        &GREENHOUSE_RICKETY_GAZEBO,
        SplitHalf::Right,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let s = choose(&s, P0, vec![]);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 4);
}

/// Moldering Gym: "When you unlock this door, search your library for a
/// basic land card, put it onto the battlefield tapped, then shuffle." The
/// door is unlocked later, from the battlefield, paying its cost (709.5e).
#[test]
fn moldering_gym_searches_for_a_basic_land_when_unlocked() {
    let s = Scenario::new()
        .battlefield(P0, &[MOLDERING_GYM_WEIGHT_ROOM])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let room = on_bf(&s, P0, &MOLDERING_GYM_WEIGHT_ROOM);
    let s = unlock_door(&s, P0, room, SplitHalf::Left);
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let land = on_bf(&s, P0, &FOREST);
    assert!(s.object(land).unwrap().tapped);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Weight Room: "When you unlock this door, manifest dread, then put three
/// +1/+1 counters on that creature."
#[test]
fn weight_room_manifests_dread_and_grows_the_creature() {
    let s = Scenario::new()
        .hand(P0, &[MOLDERING_GYM_WEIGHT_ROOM])
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, ISLAND])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = cast_room_half(
        &s,
        P0,
        &MOLDERING_GYM_WEIGHT_ROOM,
        SplitHalf::Right,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let s = manifest_first(&s);
    let manifested = *s.battlefield.last().unwrap();
    assert!(s.object(manifested).unwrap().face_down);
    assert_eq!(
        (s.power(manifested), s.toughness(manifested)),
        (Some(5), Some(5))
    );
}

/// Walk-In Closet: "You may play lands from your graveyard." Only while its
/// door is unlocked.
#[test]
fn walk_in_closet_plays_lands_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[WALK_IN_CLOSET_FORGOTTEN_CELLAR])
        .unlocked(P0, &WALK_IN_CLOSET_FORGOTTEN_CELLAR, &[SplitHalf::Left])
        .graveyard(P0, &[FOREST, BEAR_CUB])
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, bear).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "not a land"
    );
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

#[test]
fn walk_in_closet_does_nothing_while_locked() {
    let s = Scenario::new()
        .battlefield(P0, &[WALK_IN_CLOSET_FORGOTTEN_CELLAR])
        .unlocked(P0, &WALK_IN_CLOSET_FORGOTTEN_CELLAR, &[SplitHalf::Right])
        .graveyard(P0, &[FOREST])
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Forgotten Cellar: "When you unlock this door, you may cast spells from
/// your graveyard this turn, and if a card would be put into your graveyard
/// from anywhere this turn, exile it instead." The Shock cast from the
/// graveyard is exiled instead of going back, and the Bear it kills goes
/// to its owner's graveyard (the opponent's, not "your graveyard").
#[test]
fn forgotten_cellar_casts_from_the_graveyard_and_exiles_instead() {
    let s = Scenario::new()
        .battlefield(P0, &[WALK_IN_CLOSET_FORGOTTEN_CELLAR])
        .battlefield(P0, &[MOUNTAIN])
        .graveyard(P0, &[SHOCK])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .build();
    let room = on_bf(&s, P0, &WALK_IN_CLOSET_FORGOTTEN_CELLAR);
    let s = resolve_top(&unlock_door(&s, P0, room, SplitHalf::Right));
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let bear = on_bf(&s, P1, &BEAR_CUB);
    let s = cast_from(
        &s,
        P0,
        shock,
        vec![Target::Object(bear)],
        Payment::tap(&[on_bf(&s, P0, &MOUNTAIN)]),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(
        s.find_in_graveyard(P1, &BEAR_CUB).is_some(),
        "their graveyard"
    );
    assert!(s.find_in_graveyard(P0, &SHOCK).is_none());
    exiled(&s, &SHOCK);
}

/// Forgotten Cellar: your own dying creature is exiled instead of going to
/// your graveyard.
#[test]
fn forgotten_cellar_exiles_cards_that_would_go_to_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[WALK_IN_CLOSET_FORGOTTEN_CELLAR, BEAR_CUB, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Green, 5)
        .build();
    let room = on_bf(&s, P0, &WALK_IN_CLOSET_FORGOTTEN_CELLAR);
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&unlock_door(&s, P0, room, SplitHalf::Right));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::tap(&[on_bf(&s, P0, &MOUNTAIN)]),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_none());
    exiled(&s, &BEAR_CUB);
    exiled(&s, &SHOCK);
}

/// Four card types in the graveyard (delirium): land, creature, instant,
/// sorcery.
const DELIRIUM_FOUR: [OracleId; 4] = [FOREST, BEAR_CUB, SHOCK, MANIFEST_DREAD];

/// Six card types: also artifact and enchantment.
const DELIRIUM_SIX: [OracleId; 6] = [
    FOREST,
    BEAR_CUB,
    SHOCK,
    MANIFEST_DREAD,
    SOL_RING,
    LEYLINE_OF_HOPE,
];

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Omnivorous Flytrap: "Delirium — Whenever this creature enters or
/// attacks, if there are four or more card types among cards in your
/// graveyard, distribute two +1/+1 counters among one or two target
/// creatures." Split between two creatures.
#[test]
fn omnivorous_flytrap_distributes_two_counters_with_delirium() {
    let s = Scenario::new()
        .hand(P0, &[OMNIVOROUS_FLYTRAP])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SIEGE_WURM])
        .graveyard(P0, &DELIRIUM_FOUR)
        .mana(P0, ManaType::Green, 3)
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let wurm = on_bf(&s, P1, &SIEGE_WURM);
    let s = resolve_top(&cast(
        &s,
        P0,
        &OMNIVOROUS_FLYTRAP,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bear), Target::Object(wurm)]);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!(plus_counters(&s, wurm), 1);
}

/// Omnivorous Flytrap: both counters on one creature.
#[test]
fn omnivorous_flytrap_puts_both_counters_on_one_creature() {
    let s = Scenario::new()
        .hand(P0, &[OMNIVOROUS_FLYTRAP])
        .graveyard(P0, &DELIRIUM_FOUR)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OMNIVOROUS_FLYTRAP,
        vec![],
        Payment::from_pool(),
    ));
    let flytrap = on_bf(&s, P0, &OMNIVOROUS_FLYTRAP);
    let s = choose_targets(
        &s,
        P0,
        vec![Target::Object(flytrap), Target::Object(flytrap)],
    );
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, flytrap), 2);
}

/// Omnivorous Flytrap: "Then if there are six or more card types ... double
/// the number of +1/+1 counters on those creatures."
#[test]
fn omnivorous_flytrap_doubles_the_counters_with_six_card_types() {
    let s = Scenario::new()
        .hand(P0, &[OMNIVOROUS_FLYTRAP])
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .graveyard(P0, &DELIRIUM_SIX)
        .mana(P0, ManaType::Green, 3)
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &OMNIVOROUS_FLYTRAP,
        vec![],
        Payment::from_pool(),
    ));
    let flytrap = on_bf(&s, P0, &OMNIVOROUS_FLYTRAP);
    let s = choose_targets(&s, P0, vec![Target::Object(bear), Target::Object(flytrap)]);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, bear), 4, "1 + 1, doubled");
    assert_eq!(plus_counters(&s, flytrap), 2, "1, doubled");
}

/// Omnivorous Flytrap: without delirium it doesn't trigger.
#[test]
fn omnivorous_flytrap_needs_delirium() {
    let s = Scenario::new()
        .hand(P0, &[OMNIVOROUS_FLYTRAP])
        .graveyard(P0, &[FOREST, BEAR_CUB, SHOCK])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OMNIVOROUS_FLYTRAP,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Omnivorous Flytrap triggers when it attacks too.
#[test]
fn omnivorous_flytrap_triggers_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OMNIVOROUS_FLYTRAP])
        .graveyard(P0, &DELIRIUM_FOUR)
        .build();
    let flytrap = on_bf(&s, P0, &OMNIVOROUS_FLYTRAP);
    let s = attack(&s, P0, &[flytrap], P1);
    let s = choose_targets(
        &s,
        P0,
        vec![Target::Object(flytrap), Target::Object(flytrap)],
    );
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, flytrap), 2);
}

/// Overgrown Zealot: "{T}: Add one mana of any color." and "{T}: Add two
/// mana of any one color. Spend this mana only to turn permanents face up."
/// The first adds one, the second two.
#[test]
fn overgrown_zealot_taps_for_one_or_two_mana() {
    let s = Scenario::new().battlefield(P0, &[OVERGROWN_ZEALOT]).build();
    let zealot = on_bf(&s, P0, &OVERGROWN_ZEALOT);
    let abilities: Vec<usize> = s
        .characteristics(zealot)
        .unwrap()
        .abilities
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(_)))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(abilities.len(), 2);
    let one = activate_for_mana(
        &s,
        P0,
        zealot,
        abilities[0],
        Payment::default(),
        ManaType::Blue,
    )
    .unwrap();
    assert_eq!(one.player(P0).mana_pool.get(ManaType::Blue), 1);
    let two = activate_for_mana(
        &s,
        P0,
        zealot,
        abilities[1],
        Payment::default(),
        ManaType::Green,
    )
    .unwrap();
    assert_eq!(two.player(P0).mana_pool.get(ManaType::Green), 2);
}

/// Overgrown Zealot's two mana turn a manifested Bear Cub face up ({1}{G}),
/// but can't cast a spell.
#[test]
fn overgrown_zealot_mana_only_turns_permanents_face_up() {
    let s = Scenario::new()
        .battlefield(P0, &[OVERGROWN_ZEALOT])
        .card_in_hand(P0, test_manifest())
        .hand(P0, &[HORRID_VIGOR])
        .library(P0, &[BEAR_CUB, ISLAND])
        .build();
    let zealot = on_bf(&s, P0, &OVERGROWN_ZEALOT);
    let index = s
        .characteristics(zealot)
        .unwrap()
        .abilities
        .iter()
        .rposition(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let card = s.find_in_hand_named(P0, "Test Manifest").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let bear = *s.battlefield.last().unwrap();
    let s = activate_for_mana(&s, P0, zealot, index, Payment::default(), ManaType::Green).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &HORRID_VIGOR,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "restricted mana can't cast a spell"
    );
    let s = act(
        &s,
        GameAction::turn_face_up(P0, bear)
            .payment(Payment::from_pool())
            .build(),
    );
    assert!(!s.object(bear).unwrap().face_down);
}

/// Patchwork Beastie: "Delirium — This creature can't attack or block
/// unless there are four or more card types among cards in your graveyard."
#[test]
fn patchwork_beastie_cant_attack_without_delirium() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PATCHWORK_BEASTIE])
        .graveyard(P0, &[FOREST, BEAR_CUB, SHOCK])
        .build();
    let beastie = on_bf(&s, P0, &PATCHWORK_BEASTIE);
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: beastie,
                    target: AttackTarget::Player(P1)
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn patchwork_beastie_attacks_with_delirium() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PATCHWORK_BEASTIE])
        .graveyard(P0, &DELIRIUM_FOUR)
        .build();
    let beastie = on_bf(&s, P0, &PATCHWORK_BEASTIE);
    let s = attack(&s, P0, &[beastie], P1);
    assert!(s.object(beastie).unwrap().tapped);
}

/// Patchwork Beastie can't block without delirium, and blocks with it.
#[test]
fn patchwork_beastie_blocks_only_with_delirium() {
    let setup = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[PATCHWORK_BEASTIE])
            .battlefield(P1, &[BEAR_CUB])
            .graveyard(P0, graveyard)
            .build();
        let bear = on_bf(&s, P1, &BEAR_CUB);
        let s = attack(&s, P1, &[bear], P0);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        (s, bear)
    };
    let (s, bear) = setup(&[FOREST, BEAR_CUB, SHOCK]);
    let beastie = on_bf(&s, P0, &PATCHWORK_BEASTIE);
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: beastie,
                    attacker: bear
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let (s, bear) = setup(&DELIRIUM_FOUR);
    let beastie = on_bf(&s, P0, &PATCHWORK_BEASTIE);
    let s = block(&s, P0, beastie, bear);
    assert!(s.pending.is_none() || !matches!(s.pending, Some(Decision::DeclareBlockers { .. })));
}

/// Patchwork Beastie: "At the beginning of your upkeep, you may mill a
/// card." Yes mills, no doesn't.
#[test]
fn patchwork_beastie_may_mill_in_your_upkeep() {
    let setup = || {
        let s = Scenario::new()
            .step(Step::Untap)
            .battlefield(P0, &[PATCHWORK_BEASTIE])
            .library(P0, &[FOREST, ISLAND, PLAINS])
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
        resolve_top(&s)
    };
    let s = option(&setup(), P0, 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P0).library.len(), 2);
    let s = option(&setup(), P0, 0);
    assert_eq!(s.player(P0).graveyard.len(), 0);
}

/// Rootwise Survivor: "Haste. Survival — ..., put three +1/+1 counters on up
/// to one target land you control. That land becomes a 0/0 Elemental
/// creature in addition to its other types. It gains haste until your next
/// turn."
#[test]
fn rootwise_survivor_animates_a_land() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield_tapped(P0, &[ROOTWISE_SURVIVOR])
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[FOREST])
        .build();
    let forest = on_bf(&s, P0, &FOREST);
    let their_forest = on_bf(&s, P1, &FOREST);
    let s = to_survival_trigger(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(their_forest)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land you control"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    let s = resolve_top(&s);
    let c = s.characteristics(forest).unwrap();
    assert!(c.types.contains(&CardType::Land) && c.types.contains(&CardType::Creature));
    assert!(c.has_subtype("Elemental"));
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(3), Some(3)));
    assert!(s.has_keyword(forest, Keyword::Haste));
    assert!(!s.is_creature(their_forest));
}

/// Rootwise Survivor: "up to one": no land is fine.
#[test]
fn rootwise_survivor_may_choose_no_land() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield_tapped(P0, &[ROOTWISE_SURVIVOR])
        .battlefield(P0, &[FOREST])
        .build();
    let forest = on_bf(&s, P0, &FOREST);
    let s = to_survival_trigger(&s);
    let s = targets_if_asked(&s, vec![Target::Unchosen]);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(!s.is_creature(forest));
}

#[test]
fn rootwise_survivor_has_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[ROOTWISE_SURVIVOR])
        .build();
    let survivor = on_bf(&s, P0, &ROOTWISE_SURVIVOR);
    assert!(s.has_keyword(survivor, Keyword::Haste));
}

/// Slavering Branchsnapper: "Forestcycling {2}": discard it, search for a
/// Forest card, put it into your hand.
#[test]
fn slavering_branchsnapper_forestcycles() {
    let s = Scenario::new()
        .hand(P0, &[SLAVERING_BRANCHSNAPPER])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let snapper = s.find_in_hand(P0, &SLAVERING_BRANCHSNAPPER).unwrap();
    let index = ability_index(&s, snapper, "cycling");
    let s = resolve_top(&activate(&s, P0, snapper, index, vec![], Payment::from_pool()).unwrap());
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert!(
        find_in_library(&s, P0, &ISLAND).is_some_and(|island| apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![island]
            },
            &ApplyFlags::NONE
        )
        .is_err()),
        "only Forest cards"
    );
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &SLAVERING_BRANCHSNAPPER).is_some());
}

/// Slavering Branchsnapper has trample.
#[test]
fn slavering_branchsnapper_tramples() {
    let s = Scenario::new()
        .battlefield(P0, &[SLAVERING_BRANCHSNAPPER])
        .build();
    let snapper = on_bf(&s, P0, &SLAVERING_BRANCHSNAPPER);
    assert!(s.has_keyword(snapper, Keyword::Trample));
    assert_eq!((s.power(snapper), s.toughness(snapper)), (Some(7), Some(6)));
}

/// Spineseeker Centipede: "When this creature enters, search your library
/// for a basic land card, reveal it, put it into your hand, then shuffle."
#[test]
fn spineseeker_centipede_fetches_a_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[SPINESEEKER_CENTIPEDE])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPINESEEKER_CENTIPEDE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Spineseeker Centipede: "Delirium — This creature gets +1/+2 and has
/// vigilance as long as there are four or more card types among cards in
/// your graveyard."
#[test]
fn spineseeker_centipede_grows_and_gets_vigilance_with_delirium() {
    let s = Scenario::new()
        .battlefield(P0, &[SPINESEEKER_CENTIPEDE])
        .graveyard(P0, &[FOREST, BEAR_CUB, SHOCK])
        .build();
    let centipede = on_bf(&s, P0, &SPINESEEKER_CENTIPEDE);
    assert_eq!(
        (s.power(centipede), s.toughness(centipede)),
        (Some(2), Some(1))
    );
    assert!(!s.has_keyword(centipede, Keyword::Vigilance));
    let s = Scenario::new()
        .battlefield(P0, &[SPINESEEKER_CENTIPEDE])
        .graveyard(P0, &DELIRIUM_FOUR)
        .build();
    let centipede = on_bf(&s, P0, &SPINESEEKER_CENTIPEDE);
    assert_eq!(
        (s.power(centipede), s.toughness(centipede)),
        (Some(3), Some(3))
    );
    assert!(s.has_keyword(centipede, Keyword::Vigilance));
}

/// Threats Around Every Corner: "When this enchantment enters, manifest
/// dread. Whenever a face-down permanent you control enters, search your
/// library for a basic land card, put it onto the battlefield tapped, then
/// shuffle." Its own manifest dread triggers the search.
#[test]
fn threats_around_every_corner_fetches_a_land_when_a_face_down_permanent_enters() {
    let s = Scenario::new()
        .hand(P0, &[THREATS_AROUND_EVERY_CORNER])
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THREATS_AROUND_EVERY_CORNER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = manifest_first(&s);
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let land = on_bf(&s, P0, &FOREST);
    assert!(s.object(land).unwrap().tapped);
    assert_eq!(face_down_count(&s), 1);
}

/// Threats Around Every Corner ignores the opponent's face-down permanents.
#[test]
fn threats_around_every_corner_ignores_the_opponents_face_down_permanents() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THREATS_AROUND_EVERY_CORNER])
        .card_in_hand(P1, test_manifest())
        .library(P1, &[BEAR_CUB, ISLAND])
        .library(P0, &[FOREST])
        .build();
    let card = s.find_in_hand_named(P1, "Test Manifest").unwrap();
    let s = resolve_top(&cast_from(&s, P1, card, vec![], Payment::default()).unwrap());
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
}

/// Twitching Doll: "{T}: Add one mana of any color. Put a nest counter on
/// this creature."
#[test]
fn twitching_doll_taps_for_mana_and_gets_a_nest_counter() {
    let s = Scenario::new().battlefield(P0, &[TWITCHING_DOLL]).build();
    let doll = on_bf(&s, P0, &TWITCHING_DOLL);
    let index = s
        .characteristics(doll)
        .unwrap()
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate_for_mana(&s, P0, doll, index, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(
        s.object(doll)
            .unwrap()
            .counter(&CounterKind::Named("nest".into())),
        1
    );
}

/// Twitching Doll: "{T}, Sacrifice this creature: Create a 2/2 green Spider
/// creature token with reach for each counter on this creature. Activate
/// only as a sorcery."
#[test]
fn twitching_doll_makes_a_spider_for_each_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[TWITCHING_DOLL])
        .counters(P0, &TWITCHING_DOLL, CounterKind::Named("nest".into()), 3)
        .build();
    let doll = on_bf(&s, P0, &TWITCHING_DOLL);
    let index = ability_index(&s, doll, "Sacrifice this creature");
    let s = resolve_top(&activate(&s, P0, doll, index, vec![], Payment::default()).unwrap());
    let spiders: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Spider Token")
        .collect();
    assert_eq!(spiders.len(), 3);
    assert!(
        spiders
            .iter()
            .all(|id| s.power(*id) == Some(2) && s.has_keyword(*id, Keyword::Reach))
    );
    assert!(s.find_in_graveyard(P0, &TWITCHING_DOLL).is_some());
}

/// Twitching Doll's sacrifice ability is sorcery speed.
#[test]
fn twitching_doll_sacrifices_only_at_sorcery_speed() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[TWITCHING_DOLL])
        .counters(P0, &TWITCHING_DOLL, CounterKind::Named("nest".into()), 3)
        .build();
    let doll = on_bf(&s, P0, &TWITCHING_DOLL);
    let index = ability_index(&s, doll, "Sacrifice this creature");
    assert!(activate(&s, P0, doll, index, vec![], Payment::default()).is_err());
}

/// Tyvar, the Pummeler: "Tap another untapped creature you control: Tyvar
/// gains indestructible until end of turn. Tap it." Tapping the Bear pays;
/// Tyvar taps itself.
#[test]
fn tyvar_taps_another_creature_to_become_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[TYVAR_THE_PUMMELER, BEAR_CUB])
        .build();
    let tyvar = on_bf(&s, P0, &TYVAR_THE_PUMMELER);
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let index = ability_index(&s, tyvar, "Tap another untapped creature");
    assert!(
        activate(
            &s,
            P0,
            tyvar,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![tyvar])],
                ..Payment::default()
            }
        )
        .is_err(),
        "another creature"
    );
    let s = activate(
        &s,
        P0,
        tyvar,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Tap(vec![bear])],
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.has_keyword(tyvar, Keyword::Indestructible));
    assert!(s.object(tyvar).unwrap().tapped);
    assert!(s.object(bear).unwrap().tapped);
}

/// Tyvar: "{3}{G}{G}: Creatures you control get +X/+X until end of turn,
/// where X is the greatest power among creatures you control." Tyvar is 3,
/// the Bear 2: X is 3 for each of them (not for the opponent's).
#[test]
fn tyvar_pumps_your_creatures_by_the_greatest_power() {
    let s = Scenario::new()
        .battlefield(P0, &[TYVAR_THE_PUMMELER, BEAR_CUB])
        .battlefield(P1, &[SIEGE_WURM])
        .mana(P0, ManaType::Green, 5)
        .build();
    let tyvar = on_bf(&s, P0, &TYVAR_THE_PUMMELER);
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let wurm = on_bf(&s, P1, &SIEGE_WURM);
    let index = ability_index(&s, tyvar, "+X/+X");
    let s = resolve_top(&activate(&s, P0, tyvar, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(tyvar), s.toughness(tyvar)), (Some(6), Some(6)));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(5)));
    assert_eq!((s.power(wurm), s.toughness(wurm)), (Some(5), Some(5)));
}

/// Under the Skin: "Manifest dread. You may return a permanent card from
/// your graveyard to your hand." The card manifest dread milled can be
/// returned (the choice follows it); a nonpermanent can't.
#[test]
fn under_the_skin_returns_a_permanent_card_after_manifesting() {
    let s = Scenario::new()
        .hand(P0, &[UNDER_THE_SKIN])
        .graveyard(P0, &[SHOCK])
        .library(P0, &[LIGHTNING_BOLT, BEAR_CUB, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &UNDER_THE_SKIN, vec![], Payment::from_pool()));
    // Manifest the Bolt; the Bear Cub goes to the graveyard.
    let s = manifest_first(&s);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![shock]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an instant isn't a permanent card"
    );
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(face_down_count(&s), 1);
}

/// Under the Skin: the return is optional.
#[test]
fn under_the_skin_may_return_nothing() {
    let s = Scenario::new()
        .hand(P0, &[UNDER_THE_SKIN])
        .library(P0, &[LIGHTNING_BOLT, BEAR_CUB, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &UNDER_THE_SKIN, vec![], Payment::from_pool()));
    let s = manifest_first(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Wary Watchdog: "When this creature enters or dies, surveil 1." Entering.
#[test]
fn wary_watchdog_surveils_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[WARY_WATCHDOG])
        .library(P0, &[BEAR_CUB, ISLAND])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &WARY_WATCHDOG, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let bear = s.player(P0).library[0];
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Wary Watchdog dying surveils too; keeping the card leaves it on top.
#[test]
fn wary_watchdog_surveils_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[WARY_WATCHDOG])
        .hand(P1, &[MURDER])
        .active_player(P1)
        .library(P0, &[BEAR_CUB, ISLAND])
        .mana(P1, ManaType::Black, 3)
        .build();
    let watchdog = on_bf(&s, P0, &WARY_WATCHDOG);
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(watchdog)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = keep_all(&s);
    assert_eq!(s.player(P0).library.len(), 2);
    assert!(s.find_in_graveyard(P0, &WARY_WATCHDOG).is_some());
}

/// Wickerfolk Thresher: "Delirium — Whenever this creature attacks, if
/// there are four or more card types among cards in your graveyard, look at
/// the top card of your library. If it's a land card, you may put it onto
/// the battlefield. If you don't put the card onto the battlefield, put it
/// into your hand." A land put onto the battlefield.
#[test]
fn wickerfolk_thresher_puts_a_land_onto_the_battlefield() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WICKERFOLK_THRESHER])
        .graveyard(P0, &DELIRIUM_FOUR)
        .library(P0, &[FOREST, ISLAND])
        .build();
    let thresher = on_bf(&s, P0, &WICKERFOLK_THRESHER);
    let s = resolve_top(&attack(&s, P0, &[thresher], P1));
    let forest = s.player(P0).library[0];
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.player(P0).hand.is_empty(), "not also in hand");
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Wickerfolk Thresher: declining the land puts it into your hand.
#[test]
fn wickerfolk_thresher_puts_a_declined_land_into_your_hand() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WICKERFOLK_THRESHER])
        .graveyard(P0, &DELIRIUM_FOUR)
        .library(P0, &[FOREST, ISLAND])
        .build();
    let thresher = on_bf(&s, P0, &WICKERFOLK_THRESHER);
    let s = resolve_top(&attack(&s, P0, &[thresher], P1));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
}

/// Wickerfolk Thresher: a nonland top card goes into your hand.
#[test]
fn wickerfolk_thresher_puts_a_nonland_card_into_your_hand() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WICKERFOLK_THRESHER])
        .graveyard(P0, &DELIRIUM_FOUR)
        .library(P0, &[LIGHTNING_BOLT, ISLAND])
        .build();
    let thresher = on_bf(&s, P0, &WICKERFOLK_THRESHER);
    let s = resolve_top(&attack(&s, P0, &[thresher], P1));
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Wickerfolk Thresher: without delirium, nothing happens.
#[test]
fn wickerfolk_thresher_needs_delirium() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WICKERFOLK_THRESHER])
        .graveyard(P0, &[FOREST, BEAR_CUB, SHOCK])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let thresher = on_bf(&s, P0, &WICKERFOLK_THRESHER);
    let s = attack(&s, P0, &[thresher], P1);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// The Everywhere token (Overlord of the Hauntwoods): "This land is a
/// Plains, Island, Swamp, Mountain, and Forest." Rule 305.6: it has the
/// five basic land types' mana abilities, so it taps for any colour.
#[test]
fn everywhere_taps_for_each_of_the_five_colours() {
    let everywhere = cards::token(&cards::token_ids::EVERYWHERE).unwrap();
    let s = Scenario::new().permanent(P0, everywhere).build();
    let land = s.find_on_battlefield_named(P0, "Everywhere").unwrap();
    let c = s.characteristics(land).unwrap();
    assert!(c.is_land() && c.is_token);
    let abilities: Vec<usize> = c
        .abilities
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(_)))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(abilities.len(), 5);
    let mut produced = vec![];
    for i in abilities {
        let after = apply(
            &s,
            GameAction::activate(P0, land, i).build(),
            &ApplyFlags::NONE,
        )
        .unwrap();
        assert!(after.object(land).unwrap().tapped);
        let pool = &after.player(P0).mana_pool;
        for colour in [
            ManaType::White,
            ManaType::Blue,
            ManaType::Black,
            ManaType::Red,
            ManaType::Green,
        ] {
            if pool.get(colour) == 1 {
                produced.push(colour);
            }
        }
        assert_eq!(pool.total(), 1);
    }
    produced.sort();
    produced.dedup();
    assert_eq!(produced.len(), 5, "{produced:?}");
}

/// Monstrous Emergence: "As an additional cost to cast this spell, choose a
/// creature you control or reveal a creature card from your hand. Monstrous
/// Emergence deals damage equal to the power of the creature you chose or
/// the card you revealed to target creature." Revealing Craw Wurm (6 power)
/// kills a Hill Giant; choosing Llanowar Elves deals 1.
#[test]
fn monstrous_emergence_deals_the_beheld_creatures_power() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MONSTROUS_EMERGENCE, CRAW_WURM])
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let wurm = s.find_in_hand(P0, &CRAW_WURM).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let behold = |id| Payment {
        additional: vec![AdditionalCost::Behold(id)],
        ..Payment::from_pool()
    };
    let t = cast(
        &s,
        P0,
        &MONSTROUS_EMERGENCE,
        vec![Target::Object(giant)],
        behold(wurm),
    );
    let t = resolve_top(&t);
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(t.find_in_hand(P0, &CRAW_WURM).is_some(), "only revealed");
    let t = cast(
        &s,
        P0,
        &MONSTROUS_EMERGENCE,
        vec![Target::Object(giant)],
        behold(elves),
    );
    let t = resolve_top(&t);
    assert_eq!(t.object(giant).unwrap().damage, 1);
    let refused = try_cast(
        &s,
        P0,
        &MONSTROUS_EMERGENCE,
        vec![Target::Object(giant)],
        behold(giant),
    );
    assert!(refused.is_err(), "not an opponent's creature");
}

/// Say Its Name: "Mill three cards. Then you may return a creature or land
/// card from your graveyard to your hand." The milled Grizzly Bears comes
/// back.
#[test]
fn say_its_name_mills_and_returns_a_creature_or_land() {
    let s = Scenario::new()
        .hand(P0, &[SAY_ITS_NAME])
        .library(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT, LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SAY_ITS_NAME, vec![], Payment::from_pool()));
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let refused = apply(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![bolt],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "not a creature or land card");
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Say Its Name: "Exile this card and two other cards named Say Its Name
/// from your graveyard: Search your graveyard, hand, and/or library for a
/// card named Altanak, the Thrice-Called and put it onto the battlefield.
/// If you search your library this way, shuffle. Activate only as a
/// sorcery." It takes exactly two others named Say Its Name.
#[test]
fn say_its_name_exiles_three_copies_to_find_altanak() {
    let altanak = CardDefinition::creature(
        OracleId::new("test-altanak"),
        "Altanak, the Thrice-Called",
        "{5}{G}{G}",
        &["Insect", "Beast"],
        9,
        9,
    );
    let s = Scenario::new()
        .graveyard(P0, &[SAY_ITS_NAME, SAY_ITS_NAME, SAY_ITS_NAME, FOREST])
        .card_in_hand(P0, altanak)
        .build();
    let copies: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Say Its Name")
        .collect();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let source = copies[0];
    let index = ability_index(&s, source, "Exile this card and two other");
    let exiling = |ids: &[ObjectId]| Payment {
        additional: ids.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::default()
    };
    let try_with = |ids: &[ObjectId]| activate(&s, P0, source, index, vec![], exiling(ids));
    assert!(try_with(&copies[1..2]).is_err(), "two others");
    assert!(
        try_with(&[copies[1], forest]).is_err(),
        "named Say Its Name"
    );
    assert!(
        try_with(&[copies[0], copies[1]]).is_err(),
        "other than this card"
    );
    let s = resolve_top(&try_with(&copies[1..3]).unwrap());
    assert_eq!(s.player(P0).graveyard.len(), 1, "all three exiled");
    // The zones to search: the hand alone is the second option.
    let s = option(&s, P0, 1);
    let altanak = s
        .find_in_hand_named(P0, "Altanak, the Thrice-Called")
        .unwrap();
    let s = choose(&s, P0, vec![altanak]);
    assert!(
        s.find_on_battlefield_named(P0, "Altanak, the Thrice-Called")
            .is_some()
    );
}

/// Overlord of the Hauntwoods: "Impending 4—{1}{G}{G}. Whenever this
/// permanent enters or attacks, create a tapped colorless land token named
/// Everywhere that is every basic land type." Cast for its impending cost:
/// not a creature, and a tapped Everywhere.
#[test]
fn overlord_of_the_hauntwoods_impending_makes_everywhere() {
    let s = Scenario::new()
        .hand(P0, &[OVERLORD_OF_THE_HAUNTWOODS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let paid = Payment {
        alternative: Some(AlternativeCost::Impending),
        ..Payment::from_pool()
    };
    let refused = try_cast(
        &s,
        P0,
        &OVERLORD_OF_THE_HAUNTWOODS,
        vec![],
        Payment::from_pool(),
    );
    assert!(refused.is_err(), "its mana cost is {{3}}{{G}}{{G}}");
    let s = resolve_top(&cast(&s, P0, &OVERLORD_OF_THE_HAUNTWOODS, vec![], paid));
    let overlord = s
        .find_on_battlefield(P0, &OVERLORD_OF_THE_HAUNTWOODS)
        .unwrap();
    assert!(!s.characteristics(overlord).unwrap().is_creature());
    let s = resolve_top(&s);
    let everywhere = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Everywhere")
        .unwrap();
    assert!(s.object(everywhere).unwrap().tapped);
    let c = s.characteristics(everywhere).unwrap();
    assert!(c.is_land());
    assert!(c.has_subtype("Forest") && c.has_subtype("Island"));
}

/// Leyline of Mutation: "You may pay {W}{U}{B}{R}{G} rather than pay the
/// mana cost for spells you cast." Craw Wurm for {W}{U}{B}{R}{G}, any
/// number of times; not with the Leyline only in hand.
#[test]
fn leyline_of_mutation_allows_wubrg_for_spells() {
    let five = |s: Scenario| {
        [
            ManaType::White,
            ManaType::Blue,
            ManaType::Black,
            ManaType::Red,
            ManaType::Green,
        ]
        .into_iter()
        .fold(s, |s, m| s.mana(P0, m, 2))
    };
    let allowed = Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::from_pool()
    };
    let s = five(
        Scenario::new()
            .battlefield(P0, &[LEYLINE_OF_MUTATION])
            .hand(P0, &[CRAW_WURM, CRAW_WURM]),
    )
    .build();
    let s = resolve_top(&cast(&s, P0, &CRAW_WURM, vec![], allowed.clone()));
    let s = resolve_top(&cast(&s, P0, &CRAW_WURM, vec![], allowed.clone()));
    assert_eq!(s.find_all_on_battlefield(P0, &CRAW_WURM).len(), 2);
    assert!(s.player(P0).mana_pool.is_empty(), "ten mana for two");

    let s = five(Scenario::new().hand(P0, &[LEYLINE_OF_MUTATION, CRAW_WURM])).build();
    assert!(try_cast(&s, P0, &CRAW_WURM, vec![], allowed).is_err());
}
