//! Neon Dynasty Commander (NEC): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// How many permanents with that name `player` controls (a token's name is
/// its subtypes plus "Token", rule 111.4).
fn named_count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.name.trim_end_matches(" Token") == name)
        })
        .count()
}

/// Access Denied: a Thopter for each mana value of the countered spell.
#[test]
fn access_denied_makes_thopters_for_the_mana_value() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .active_player(P1)
        .hand(P1, &[SERRA_ANGEL])
        .hand(P0, &[ACCESS_DENIED])
        .build();
    let s = cast(&s, P1, &SERRA_ANGEL, vec![], Payment::from_pool());
    let angel = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &ACCESS_DENIED, vec![Target::Object(angel)]);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(named_count(&s, P0, "Thopter"), 5);
    let thopter = *s.battlefield.last().unwrap();
    assert!(s.has_keyword(thopter, Keyword::Flying));
    assert_eq!(pt(&s, thopter), (1, 1));
}

/// Cyberdrive Awakener: your other artifact creatures fly; as it enters
/// your noncreature artifacts are 4/4 artifact creatures (so flying) for
/// the turn. A 0/2 artifact creature keeps its size.
#[test]
fn cyberdrive_awakener_animates_your_artifacts() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CYBERDRIVE_AWAKENER])
        .battlefield(P0, &[SOL_RING, MEMNITE, GRIZZLY_BEARS])
        .battlefield(P1, &[BONESPLITTER])
        .unknown_library(P1, 3)
        .build();
    let ring = bf(&s, P0, &SOL_RING);
    let memnite = bf(&s, P0, &MEMNITE);
    let s = play(&s, P0, &CYBERDRIVE_AWAKENER, vec![]);
    assert!(s.has_keyword(memnite, Keyword::Flying));
    assert!(!s.is_creature(ring) && !s.has_keyword(ring, Keyword::Flying));
    let s = resolve_top(&s);
    assert!(s.is_creature(ring) && s.has_keyword(ring, Keyword::Flying));
    assert_eq!(pt(&s, ring), (4, 4));
    assert!(
        s.characteristics(ring)
            .unwrap()
            .has_type(CardType::Artifact)
    );
    assert_eq!(pt(&s, memnite), (1, 1));
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Flying));
    assert!(!s.is_creature(bf(&s, P1, &BONESPLITTER)));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.is_creature(ring));
}

/// Katsumasa, the Animator: an artifact becomes a 1/1 flying creature, a
/// Vehicle keeps its power and toughness.
#[test]
fn katsumasa_animates_an_artifact() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(
            P0,
            &[KATSUMASA_THE_ANIMATOR, SOL_RING, SMUGGLERS_COPTER, MEMNITE],
        )
        .battlefield(P1, &[BONESPLITTER])
        .unknown_library(P1, 3)
        .build();
    let go = |s: &GameState, id| {
        use_ability(
            s,
            P0,
            &KATSUMASA_THE_ANIMATOR,
            "{2}{U}",
            vec![Target::Object(id)],
        )
    };
    assert!(go(&s, bf(&s, P0, &MEMNITE)).is_err());
    assert!(go(&s, bf(&s, P1, &BONESPLITTER)).is_err());
    let ring = bf(&s, P0, &SOL_RING);
    let copter = bf(&s, P0, &SMUGGLERS_COPTER);
    let s = resolve_top(&go(&s, ring).unwrap());
    let s = resolve_top(&go(&s, copter).unwrap());
    assert!(s.is_creature(ring) && s.has_keyword(ring, Keyword::Flying));
    assert_eq!(pt(&s, ring), (1, 1));
    assert!(s.is_creature(copter));
    assert_eq!(pt(&s, copter), (3, 3));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.is_creature(ring) && !s.has_keyword(ring, Keyword::Flying));
}

/// Katsumasa's upkeep trigger: up to three noncreature artifacts, anyone's.
#[test]
fn katsumasa_puts_counters_on_noncreature_artifacts() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[KATSUMASA_THE_ANIMATOR, SOL_RING, MEMNITE])
            .battlefield(P1, &[BONESPLITTER]),
        P0,
    );
    let (ring, splitter, memnite) = (
        bf(&s, P0, &SOL_RING),
        bf(&s, P1, &BONESPLITTER),
        bf(&s, P0, &MEMNITE),
    );
    let wrong = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(memnite)],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    let t = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(ring), Target::Object(splitter)],
    ));
    let plus = |s: &GameState, id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    assert_eq!((plus(&t, ring), plus(&t, splitter)), (1, 1));
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(plus(&none, ring), 0);
}

/// Myojin of Cryptic Dreams: three copies of your permanent spell, which
/// become tokens; an Aura's copies keep its target.
#[test]
fn myojin_of_cryptic_dreams_copies_a_permanent_spell() {
    let s = plenty(plenty(Scenario::new(), P0), P0)
        .hand(
            P0,
            &[MYOJIN_OF_CRYPTIC_DREAMS, HOLY_STRENGTH, LIGHTNING_BOLT],
        )
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let s = play(&s, P0, &MYOJIN_OF_CRYPTIC_DREAMS, vec![]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let copy = |s: &GameState| {
        let spell = Target::Object(spell_at(s, 0));
        use_ability(s, P0, &MYOJIN_OF_CRYPTIC_DREAMS, "Copy target", vec![spell])
    };
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(copy(&bolt).is_err(), "not a permanent spell");
    let s = cast(
        &s,
        P0,
        &HOLY_STRENGTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&copy(&s).unwrap());
    assert!(s.pending.is_none(), "the target stays the same");
    assert_eq!(s.stack.len(), 4);
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, bears), (6, 10));
    assert_eq!(named_count(&s, P0, "Holy Strength"), 4);
    let token = |id: &ObjectId| s.object(*id).unwrap().card.is_token;
    assert_eq!(s.battlefield.iter().filter(|id| token(id)).count(), 3);
}

/// Research Thief: flash and flying; a card for each artifact creature that
/// connects, itself included, not for others.
#[test]
fn research_thief_draws_for_artifact_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RESEARCH_THIEF, MEMNITE, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let thief = bf(&s, P0, &RESEARCH_THIEF);
    assert!(s.has_keyword(thief, Keyword::Flash) && s.has_keyword(thief, Keyword::Flying));
    let all = [thief, bf(&s, P0, &MEMNITE), bf(&s, P0, &GRIZZLY_BEARS)];
    let s = attack(&s, P0, &all, P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P1).life, 14);
}

/// Universal Surveillance: artifacts pay for X through improvise; X cards.
#[test]
fn universal_surveillance_draws_x() {
    let s = Scenario::new()
        .hand(P0, &[UNIVERSAL_SURVEILLANCE])
        .battlefield(P0, &[SOL_RING, MEMNITE])
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 5)
        .build();
    let payment = Payment {
        additional: vec![AdditionalCost::Improvise(vec![
            bf(&s, P0, &SOL_RING),
            bf(&s, P0, &MEMNITE),
        ])],
        ..Payment::from_pool()
    };
    let three = cast_x(&s, P0, &UNIVERSAL_SURVEILLANCE, vec![], 3, payment);
    assert_eq!(resolve_top(&three).player(P0).hand.len(), 3);
    let zero = cast_x(
        &s,
        P0,
        &UNIVERSAL_SURVEILLANCE,
        vec![],
        0,
        Payment::from_pool(),
    );
    assert_eq!(resolve_top(&zero).player(P0).hand.len(), 0);
}

/// Access Denied: X on the stack counts, though the spell is gone.
#[test]
fn access_denied_counts_x() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .active_player(P1)
        .hand(P1, &[BLAZE])
        .hand(P0, &[ACCESS_DENIED])
        .build();
    let s = cast_x(
        &s,
        P1,
        &BLAZE,
        vec![Target::Player(P0)],
        3,
        Payment::from_pool(),
    );
    let blaze = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &ACCESS_DENIED, vec![Target::Object(blaze)]);
    assert_eq!(named_count(&s, P0, "Thopter"), 4);
}

/// Imposter Mech: a copy of an opponent's creature, but only an artifact
/// with the subtype Vehicle, and with crew 3.
#[test]
fn imposter_mech_copies_a_creature_as_a_vehicle() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[IMPOSTER_MECH])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL, DRYAD_ARBOR])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let arbor = bf(&s, P1, &DRYAD_ARBOR);
    let giant = bf(&s, P0, &HILL_GIANT);
    let asked = play(&s, P0, &IMPOSTER_MECH, vec![]);
    let own = GameAction::ChooseObjects {
        player: P0,
        objects: vec![giant],
    };
    assert!(apply(&asked, own, &ApplyFlags::NONE).is_err());
    let s = choose(&asked, P0, vec![angel]);
    let mech = bf(&s, P0, &SERRA_ANGEL);
    let c = s.characteristics(mech).unwrap();
    assert_eq!(c.types, vec![CardType::Artifact]);
    assert_eq!(c.subtypes, vec!["Vehicle".to_string()]);
    assert!(s.has_keyword(mech, Keyword::Flying));
    let i = ability_index(&s, mech, "Crew 3");
    let s = resolve_top(&activate(&s, P0, mech, i, vec![], tapping(&[giant])).unwrap());
    assert!(s.is_creature(mech));
    assert_eq!(pt(&s, mech), (4, 4));
    let c = s.characteristics(mech).unwrap();
    assert_eq!(c.subtypes, vec!["Vehicle".to_string()], "no Angel");

    // Dryad Arbor's land type and Forest go too.
    let s = choose(&asked, P0, vec![arbor]);
    let mech = bf(&s, P0, &DRYAD_ARBOR);
    let c = s.characteristics(mech).unwrap();
    assert_eq!(c.types, vec![CardType::Artifact]);
    assert_eq!(c.subtypes, vec!["Vehicle".to_string()]);

    // Declined: a 3/1 Vehicle with one crew ability.
    let s = choose(&asked, P0, vec![]);
    let mech = bf(&s, P0, &IMPOSTER_MECH);
    let c = s.characteristics(mech).unwrap();
    assert_eq!((c.power, c.toughness), (Some(3), Some(1)));
    assert!(!s.is_creature(mech));
    ability_index(&s, mech, "Crew 3");
}
