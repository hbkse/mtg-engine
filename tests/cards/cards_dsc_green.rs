//! Duskmourn: House of Horror Commander (DSC) green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Answers a pending manifest dread by manifesting `card`.
fn manifest(s: &GameState, card: &OracleId) -> GameState {
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseCards { looked, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the manifest dread choice, got {:?}", s.pending);
    };
    let pick = looked
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
        .unwrap();
    choose(s, *player, vec![pick])
}

fn face_down(s: &GameState) -> ObjectId {
    s.permanents().find(|o| o.face_down).unwrap().id
}

/// Four card types: creature, land, instant, artifact.
const DELIRIUM: [OracleId; 4] = [GRIZZLY_BEARS, FOREST, LIGHTNING_BOLT, SOL_RING];

/// Curator Beastie: "Whenever this creature enters or attacks, manifest
/// dread", and the manifested card, a colorless creature, enters with two
/// +1/+1 counters.
#[test]
fn curator_beastie_manifests_a_four_four() {
    let s = Scenario::new()
        .hand(P0, &[CURATOR_BEASTIE])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = play(&s, P0, &CURATOR_BEASTIE, vec![]);
    let beastie = bf(&s, P0, &CURATOR_BEASTIE);
    assert_eq!(pt(&s, beastie), (6, 6), "it's green");
    let s = manifest(&resolve_top(&s), &GRIZZLY_BEARS);
    assert_eq!(pt(&s, face_down(&s)), (4, 4));

    let s = Scenario::new()
        .battlefield(P0, &[CURATOR_BEASTIE])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let s = attack(&s, P0, &[bf(&s, P0, &CURATOR_BEASTIE)], P1);
    let s = manifest(&resolve_top(&s), &FOREST);
    assert_eq!(pt(&s, face_down(&s)), (4, 4));
}

/// Curator Beastie: only colorless creatures, only yours; its ruling: not
/// one that enters at the same time as it.
#[test]
fn curator_beastie_counts_only_your_colorless_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[CURATOR_BEASTIE])
        .hand(P0, &[ORNITHOPTER, GRIZZLY_BEARS, SOL_RING])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = play(&s, P0, &ORNITHOPTER, vec![]);
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let s = play(&s, P0, &SOL_RING, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &ORNITHOPTER)), (2, 4));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    let ring = s.object(bf(&s, P0, &SOL_RING)).unwrap();
    assert_eq!(ring.counter(&CounterKind::PlusOnePlusOne), 0);

    let together = CardDefinition::sorcery(OracleId::new("test-all"), "Test All", "{0}").spell(
        vec![],
        Effect::put_onto_battlefield(Objects::Matching(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Creature),
        )),
    );
    let s = Scenario::new()
        .card_in_hand(P0, together)
        .graveyard(P0, &[CURATOR_BEASTIE, ORNITHOPTER])
        .build();
    let card = s.find_in_hand_named(P0, "Test All").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &ORNITHOPTER)), (0, 2));
}

/// Demolisher Spawn: "Delirium — Whenever this creature attacks, if there
/// are four or more card types among cards in your graveyard, other
/// attacking creatures get +4/+4 until end of turn."
#[test]
fn demolisher_spawn_pumps_the_other_attackers_with_delirium() {
    let attacks = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[DEMOLISHER_SPAWN, GRIZZLY_BEARS, SERRA_ANGEL])
            .graveyard(P0, graveyard)
            .step(Step::DeclareAttackers)
            .build();
        let team = [bf(&s, P0, &DEMOLISHER_SPAWN), bf(&s, P0, &GRIZZLY_BEARS)];
        attack(&s, P0, &team, P1)
    };
    let s = attacks(&DELIRIUM[..3]);
    assert!(s.stack.is_empty(), "three card types");
    let s = resolve_top(&attacks(&DELIRIUM));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (6, 6));
    assert_eq!(pt(&s, bf(&s, P0, &DEMOLISHER_SPAWN)), (7, 7));
    assert_eq!(pt(&s, bf(&s, P0, &SERRA_ANGEL)), (4, 4), "not attacking");
}

fn disorienting_choice() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, &[DISORIENTING_CHOICE])
        .battlefield(P0, &[SOL_RING])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .library(P0, &[LIGHTNING_BOLT, FOREST, DARKSTEEL_CITADEL])
        .mana(P0, ManaType::Green, 4)
        .build();
    let ring = bf(&s, P1, &SOL_RING);
    (s, ring)
}

/// Disorienting Choice: the chosen permanent's controller may exile it; if
/// it's still on the battlefield, you search for up to that many land cards
/// (any, not only basic) and put them onto the battlefield tapped.
#[test]
fn disorienting_choice_exiles_or_ramps() {
    let (s, ring) = disorienting_choice();
    let bears = obj(bf(&s, P1, &GRIZZLY_BEARS));
    let mine = obj(bf(&s, P0, &SOL_RING));
    for bad in [bears, mine] {
        assert!(
            try_cast(
                &s,
                P0,
                &DISORIENTING_CHOICE,
                vec![bad],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = play(&s, P0, &DISORIENTING_CHOICE, vec![obj(ring)]);
    let exiles = option(&s, P1, 1);
    assert!(exiles.pending.is_none());
    exiled(&exiles, &SOL_RING);
    assert_eq!(exiles.player(P0).library.len(), 3);

    let keeps = option(&s, P1, 0);
    let citadel = find_in_library(&keeps, P0, &DARKSTEEL_CITADEL).unwrap();
    let bolt = find_in_library(&keeps, P0, &LIGHTNING_BOLT).unwrap();
    let pick = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bolt],
    };
    assert!(apply(&keeps, pick, &ApplyFlags::NONE).is_err());
    let found = choose(&keeps, P0, vec![citadel]);
    let land = bf(&found, P0, &DARKSTEEL_CITADEL);
    assert!(found.object(land).unwrap().tapped);
    assert!(found.find_on_battlefield(P1, &SOL_RING).is_some());
}

/// Disorienting Choice with nothing chosen: nobody is asked, no search.
#[test]
fn disorienting_choice_with_no_target_does_nothing() {
    let (s, _) = disorienting_choice();
    let s = play(&s, P0, &DISORIENTING_CHOICE, vec![]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Experimental Lab: "manifest dread, then put two +1/+1 counters and a
/// trample counter on that creature."
#[test]
fn experimental_lab_manifests_a_trampling_four_four() {
    let s = Scenario::new()
        .hand(P0, &[EXPERIMENTAL_LAB_STAFF_ROOM])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_stack(&cast_room_half(
        &s,
        P0,
        &EXPERIMENTAL_LAB_STAFF_ROOM,
        SplitHalf::Left,
        vec![],
        Payment::from_pool(),
    ));
    let s = manifest(&s, &GRIZZLY_BEARS);
    let id = face_down(&s);
    assert_eq!(pt(&s, id), (4, 4));
    assert!(s.has_keyword(id, Keyword::Trample));
}

/// Staff Room: "Whenever a creature you control deals combat damage to a
/// player, turn that creature face up or put a +1/+1 counter on it."
#[test]
fn staff_room_turns_face_up_or_puts_a_counter() {
    let manifest = CardDefinition::sorcery(OracleId::new("test-manifest"), "Test Manifest", "{0}")
        .spell(vec![], Effect::manifest_top(1));
    let s = Scenario::new()
        .battlefield(P0, &[EXPERIMENTAL_LAB_STAFF_ROOM, GRIZZLY_BEARS])
        .unlocked(P0, &EXPERIMENTAL_LAB_STAFF_ROOM, &[SplitHalf::Right])
        .card_in_hand(P0, manifest)
        .library(P0, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    // A face-up creature can't be turned face up: the counter.
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let hit = resolve_top(&hit_unblocked(&s, bears));
    assert!(hit.pending.is_none());
    assert_eq!(pt(&hit, bears), (3, 3));

    let card = s.find_in_hand_named(P0, "Test Manifest").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let angel = face_down(&s);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_top(&hit_unblocked(&s, angel));
    let up = option(&s, P0, 0);
    assert!(!up.object(angel).unwrap().face_down);
    assert_eq!(pt(&up, angel), (4, 4));
    let counter = option(&s, P0, 1);
    assert!(counter.object(angel).unwrap().face_down);
    assert_eq!(pt(&counter, angel), (3, 3));
}

/// Formless Genesis: "Create an X/X colorless Shapeshifter creature token
/// with changeling and deathtouch, where X is the number of land cards in
/// your graveyard", once; retrace.
#[test]
fn formless_genesis_makes_a_shapeshifter_and_retraces() {
    let s = Scenario::new()
        .hand(P0, &[FORMLESS_GENESIS, FOREST, GRIZZLY_BEARS])
        .graveyard(P0, &[FOREST, ISLAND, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let card = s.find_in_hand(P0, &FORMLESS_GENESIS).unwrap();
    assert!(s.characteristics(card).unwrap().has_subtype("Goblin"));
    let s = play(&s, P0, &FORMLESS_GENESIS, vec![]);
    let token = s
        .find_on_battlefield_named(P0, "Shapeshifter Token")
        .unwrap();
    assert_eq!(pt(&s, token), (2, 2));
    assert!(s.has_keyword(token, Keyword::Deathtouch));
    let c = s.characteristics(token).unwrap();
    assert!(c.has_subtype("Elf") && c.colors.is_empty());

    let spell = s.find_in_graveyard(P0, &FORMLESS_GENESIS).unwrap();
    let discarding = |card| Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    };
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&s, P0, spell, vec![], discarding(bears)).is_err());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = resolve_top(&cast_from(&s, P0, spell, vec![], discarding(forest)).unwrap());
    assert!(s.find_in_graveyard(P0, &FORMLESS_GENESIS).is_some());
    assert_eq!(pt(&s, token), (2, 2), "X is fixed");
    let sizes: Vec<(i32, i32)> = s
        .permanents()
        .filter(|o| o.card.is_token)
        .map(|o| pt(&s, o.id))
        .collect();
    assert!(sizes.contains(&(3, 3)));
}

/// Formless Genesis with no land card: a 0/0 that dies at once.
#[test]
fn formless_genesis_with_no_lands_makes_nothing_lasting() {
    let s = Scenario::new()
        .hand(P0, &[FORMLESS_GENESIS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = play(&s, P0, &FORMLESS_GENESIS, vec![]);
    assert!(s.permanents().next().is_none());
}

/// Shriekwood Devourer: "Whenever you attack with one or more creatures,
/// untap up to X lands, where X is the greatest power among those
/// creatures." It needn't attack itself, and any lands will do.
#[test]
fn shriekwood_devourer_untaps_lands_for_the_greatest_attacking_power() {
    let s = Scenario::new()
        .battlefield(P0, &[SHRIEKWOOD_DEVOURER, GRIZZLY_BEARS, MEMNITE])
        .battlefield_tapped(P0, &[FOREST, FOREST])
        .battlefield_tapped(P1, &[ISLAND])
        .step(Step::DeclareAttackers)
        .build();
    let team = [bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &MEMNITE)];
    let s = attack(&s, P0, &team, P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let island = bf(&s, P1, &ISLAND);
    let three = GameAction::ChooseObjects {
        player: P0,
        objects: vec![forests[0], forests[1], island],
    };
    assert!(apply(&s, three, &ApplyFlags::NONE).is_err(), "up to two");
    let none = choose(&s, P0, vec![]);
    assert!(none.object(forests[0]).unwrap().tapped);
    let s = choose(&s, P0, vec![forests[0], island]);
    assert!(!s.object(forests[0]).unwrap().tapped);
    assert!(!s.object(island).unwrap().tapped);
    assert!(s.object(forests[1]).unwrap().tapped);
}

/// Its ruling: X is counted as the ability resolves; an attacker that has
/// left no longer counts.
#[test]
fn shriekwood_devourer_counts_power_as_it_resolves() {
    let s = Scenario::new()
        .battlefield(P0, &[SHRIEKWOOD_DEVOURER, SERRA_ANGEL, MEMNITE])
        .battlefield_tapped(P0, &[FOREST, FOREST])
        .hand(P0, &[MURDER])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .step(Step::DeclareAttackers)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = attack(&s, P0, &[angel, bf(&s, P0, &MEMNITE)], P1);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = cast(&s, P0, &MURDER, vec![obj(angel)], Payment::tap(&swamps));
    let s = resolve_top(&resolve_top(&s));
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let two = GameAction::ChooseObjects {
        player: P0,
        objects: forests.clone(),
    };
    assert!(
        apply(&s, two, &ApplyFlags::NONE).is_err(),
        "only Memnite's 1"
    );
    choose(&s, P0, vec![forests[0]]);
}

/// Ursine Monstrosity: at the beginning of combat it mills, must attack the
/// opponent, gains indestructible and gets +1/+1 for each card type among
/// cards in your graveyard, the milled one included.
#[test]
fn ursine_monstrosity_mills_grows_and_must_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[URSINE_MONSTROSITY, GRIZZLY_BEARS])
        .graveyard(P0, &[FOREST])
        .library(P0, &[ORNITHOPTER, ISLAND])
        .unknown_library(P1, 3)
        .build();
    let bear = bf(&s, P0, &URSINE_MONSTROSITY);
    let s = to_declare_attackers(&s);
    assert_eq!(pt(&s, bear), (6, 6), "land, artifact, creature");
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(pt(&s, bear), (3, 3));
    assert!(!s.has_keyword(bear, Keyword::Indestructible));
}

/// Its rulings: it needn't attack if it can't (tapped), and with an empty
/// library the rest still happens.
#[test]
fn ursine_monstrosity_tapped_need_not_attack() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[URSINE_MONSTROSITY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[FOREST])
        .unknown_library(P1, 3)
        .build();
    let bear = bf(&s, P0, &URSINE_MONSTROSITY);
    let s = to_declare_attackers(&s);
    assert_eq!(pt(&s, bear), (4, 4));
    assert!(try_declare_attack(&s, P0, &[], P1).is_ok());
}
