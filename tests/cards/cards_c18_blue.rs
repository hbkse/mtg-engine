//! Commander 2018 (C18): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Casts the exiled card without paying its mana cost, as a spell of this
/// type when it's named.
fn cast_as(
    s: &GameState,
    card: &OracleId,
    card_type: Option<CardType>,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let action = GameAction::cast(P0, exiled(s, card))
        .targets(targets)
        .permanent_type(card_type)
        .payment(free());
    apply(s, action.build(), &ApplyFlags::NONE)
}

/// Aminatou's Augury: a land onto the battlefield as it resolves, then one
/// free spell for each nonland card type this turn, an artifact creature as
/// either; the other land and what's left can't be played.
#[test]
fn aminatous_augury_gives_a_spell_of_each_type() {
    let s = Scenario::new()
        .hand(P0, &[AMINATOUS_AUGURY])
        .mana(P0, ManaType::Blue, 8)
        .library(
            P0,
            &[
                FOREST,
                ISLAND,
                SOL_RING,
                JUGGERNAUT,
                OBSIANUS_GOLEM,
                GRIZZLY_BEARS,
                LIGHTNING_BOLT,
                CASTLE,
                BLACK_LOTUS,
            ],
        )
        .unknown_library(P1, 3)
        .build();
    let s = play(&s, P0, &AMINATOUS_AUGURY, vec![]);
    assert_eq!(s.player(P0).library.len(), 1, "eight cards exiled");
    let refused = GameAction::ChooseObjects {
        player: P0,
        objects: vec![exiled(&s, &SOL_RING)],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let none = choose(&s, P0, vec![]);
    assert!(none.find_on_battlefield(P0, &FOREST).is_none());
    let forest = exiled(&s, &FOREST);
    let s = choose(&s, P0, vec![forest]);
    assert!(!s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
    let island = GameAction::play_land(P0, exiled(&s, &ISLAND)).build();
    assert!(apply(&s, island, &ApplyFlags::NONE).is_err());

    assert!(cast_as(&s, &JUGGERNAUT, None, vec![]).is_err(), "as which?");
    let s = cast_as(&s, &JUGGERNAUT, Some(CardType::Artifact), vec![]).unwrap();
    // The usual timing: no creature spell while one is on the stack.
    let creature = Some(CardType::Creature);
    assert!(cast_as(&s, &OBSIANUS_GOLEM, creature, vec![]).is_err());
    let s = resolve_top(&s);
    assert!(
        cast_as(&s, &SOL_RING, None, vec![]).is_err(),
        "the artifact is used"
    );
    let s = resolve_top(&cast_as(&s, &OBSIANUS_GOLEM, None, vec![]).unwrap());
    assert!(cast_as(&s, &GRIZZLY_BEARS, None, vec![]).is_err());
    let bolt = cast_as(&s, &LIGHTNING_BOLT, None, vec![Target::Player(P1)]).unwrap();
    let s = resolve_top(&bolt);
    assert_eq!(s.player(P1).life, 17);
    let castle = exiled(&s, &CASTLE);
    assert!(
        cast_from(&s, P0, castle, vec![], Payment::from_pool()).is_err(),
        "only without paying its mana cost"
    );
    assert!(cast_as(&s, &CASTLE, None, vec![]).is_ok());
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.play_permissions.is_empty(), "only this turn");
}

/// Ever-Watching Threshold draws one card for an attack on you or your
/// planeswalker, however many attack; not for your own attack.
#[test]
fn ever_watching_threshold_draws_when_attacked() {
    let base = |active| {
        Scenario::new()
            .active_player(active)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[EVER_WATCHING_THRESHOLD, GRIZZLY_BEARS])
            .permanent(P0, test_jace())
            .battlefield(P1, &[HILL_GIANT, GRAY_OGRE])
            .unknown_library(P0, 5)
            .build()
    };
    let s = base(P1);
    let (giant, ogre) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &GRAY_OGRE));
    let two = attack(&s, P1, &[giant, ogre], P0);
    assert_eq!(two.stack.len(), 1);
    assert_eq!(resolve_top(&two).player(P0).hand.len(), 1);
    let jace = s
        .permanents()
        .find(|o| o.card.types.contains(&CardType::Planeswalker))
        .unwrap()
        .id;
    let walker = act(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![AttackDeclaration {
                attacker: giant,
                target: AttackTarget::Planeswalker(jace),
            }],
        )
        .build(),
    );
    assert_eq!(resolve_top(&walker).player(P0).hand.len(), 1);
    assert!(attack(&s, P1, &[], P0).stack.is_empty());
    let s = base(P0);
    let s = attack(&s, P0, &[bf(&s, P0, &GRIZZLY_BEARS)], P1);
    assert!(s.stack.is_empty());
}

/// Loyal Drake draws with your commander, and doesn't trigger without.
#[test]
fn loyal_drake_draws_with_your_commander() {
    let base = || Scenario::new().unknown_library(P0, 5);
    let s = base().permanent(P0, with_commanders(&LOYAL_DRAKE)).build();
    let s = resolve_top(&advance_until(&s, |s| s.stack.len() == 1));
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = to_declare_attackers(&base().battlefield(P0, &[LOYAL_DRAKE]).build());
    assert!(s.player(P0).hand.is_empty());
    assert!(s.has_keyword(bf(&s, P0, &LOYAL_DRAKE), Keyword::Flying));
}

/// Octopus Umbra: a base 8/8 that may tap a creature with power 8 or less
/// as it attacks, and the Aura is destroyed in its place.
#[test]
fn octopus_umbra_makes_an_octopus() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &OCTOPUS_UMBRA, P0, &GRIZZLY_BEARS)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[FORCE_OF_NATURE, CRAW_WURM])
        .counters(P1, &FORCE_OF_NATURE, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[TERROR])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let (force, wurm) = (bf(&s, P1, &FORCE_OF_NATURE), bf(&s, P1, &CRAW_WURM));
    assert_eq!(pt(&s, bears), (9, 9));
    let destroyed = play(&s, P0, &TERROR, vec![Target::Object(bears)]);
    assert!(destroyed.find_on_battlefield(P0, &OCTOPUS_UMBRA).is_none());
    assert_eq!(pt(&destroyed, bears), (3, 3));
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let refused = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(force)],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(wurm)]));
    assert!(!option(&s, P0, 0).object(wurm).unwrap().tapped);
    assert!(option(&s, P0, 1).object(wurm).unwrap().tapped);
}

/// Primordial Mist: the manifested card, exiled face up, may be played that
/// turn for its costs (a land as the turn's land); not the turn after. A
/// face-up permanent can't be exiled for it.
#[test]
fn primordial_mist_manifests_and_lets_the_card_be_played() {
    for card in [GRIZZLY_BEARS, FOREST] {
        let s = Scenario::new()
            .battlefield(P0, &[PRIMORDIAL_MIST, SAVANNAH, SAVANNAH, HILL_GIANT])
            .library(P0, std::slice::from_ref(&card))
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = advance_until(&s, |s| s.stack.len() == 1);
        assert_eq!(s.turn.step, Step::End);
        let s = resolve_top(&s);
        let declined = option(&s, P0, 0);
        assert_eq!(declined.player(P0).library.len(), 6);
        let s = option(&s, P0, 1);
        let s = advance_until(&s, |s| {
            s.turn.number == 3 && s.turn.step == Step::PrecombatMain
        });
        let hidden = s
            .permanents()
            .find(|o| o.face_down)
            .expect("the manifested card")
            .id;
        assert_eq!(pt(&s, hidden), (2, 2));
        let mist = bf(&s, P0, &PRIMORDIAL_MIST);
        let i = ability_index(&s, mist, "face up");
        let exile = |id| Payment {
            additional: vec![AdditionalCost::Exile(id)],
            ..Payment::default()
        };
        let giant = bf(&s, P0, &HILL_GIANT);
        assert!(activate(&s, P0, mist, i, vec![], exile(giant)).is_err());
        let s = activate(&s, P0, mist, i, vec![], exile(hidden)).unwrap();
        let shown = exiled(&s, &card);
        assert!(!s.object(shown).unwrap().face_down);
        let s = resolve_top(&s);
        let next = advance_until(&s, |s| s.pending.is_some() && s.turn.step == Step::End);
        let next = advance_until(&option(&next, P0, 0), |s| {
            s.turn.number == 4 && s.turn.step == Step::Upkeep
        });
        assert!(next.play_permissions.is_empty());
        let s = if card == FOREST {
            act(&s, GameAction::play_land(P0, shown).build())
        } else {
            assert!(cast_from(&s, P0, shown, vec![], Payment::default()).is_err());
            let lands = s.find_all_on_battlefield(P0, &SAVANNAH);
            let green = Payment {
                mana_sources: lands
                    .iter()
                    .map(|l| ManaSource::new(*l, 0, Some(ManaType::Green)))
                    .collect(),
                ..Payment::default()
            };
            resolve_top(&cast_from(&s, P0, shown, vec![], green).unwrap())
        };
        assert!(s.find_on_battlefield(P0, &card).is_some());
    }
}

/// Vedalken Humiliator with three artifacts: the creatures opponents control
/// then lose their abilities and are 1/1 until end of turn; counters still
/// count, and one that arrives later isn't affected.
#[test]
fn vedalken_humiliator_humiliates() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VEDALKEN_HUMILIATOR, SOL_RING, SOL_RING, JUGGERNAUT])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[UNSUMMON])
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P1, 3)
        .build();
    let humiliator = bf(&s, P0, &VEDALKEN_HUMILIATOR);
    let juggernaut = bf(&s, P0, &JUGGERNAUT);
    let (angel, giant) = (bf(&s, P1, &SERRA_ANGEL), bf(&s, P1, &HILL_GIANT));
    let s = attack(&s, P0, &[humiliator, juggernaut], P1);
    // An artifact leaves in response: the condition no longer holds.
    let fewer = play(&s, P0, &UNSUMMON, vec![Target::Object(juggernaut)]);
    assert_eq!(fewer.stack.len(), 1);
    assert_eq!(pt(&resolve_top(&fewer), angel), (4, 4));
    let s = resolve_top(&s);
    assert_eq!((pt(&s, angel), pt(&s, giant)), ((1, 1), (2, 2)));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert_eq!(pt(&s, humiliator), (3, 4));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(pt(&s, angel), (4, 4));
    assert!(s.has_keyword(angel, Keyword::Flying));
    // Two artifacts: it doesn't trigger.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VEDALKEN_HUMILIATOR, SOL_RING, SOL_RING])
        .build();
    let humiliator = bf(&s, P0, &VEDALKEN_HUMILIATOR);
    assert!(attack(&s, P0, &[humiliator], P1).stack.is_empty());
}

/// Echo Storm: each copy may have a new target, and each artifact is copied
/// before the original resolves.
#[test]
fn echo_storm_copies_artifacts() {
    let s = Scenario::new()
        .card_in_command_zone(P0, test_commander())
        .card_in_hand(P0, with_commanders(&ECHO_STORM))
        .battlefield(P0, &[SOL_RING])
        .battlefield(P1, &[JUGGERNAUT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast_from(&s, P0, s.command[0], vec![], Payment::default()).unwrap());
    let (ring, juggernaut) = (bf(&s, P0, &SOL_RING), bf(&s, P1, &JUGGERNAUT));
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let storm = s.player(P0).hand[0];
    assert!(cast_from(&s, P0, storm, vec![bears], Payment::from_pool()).is_err());
    let target = vec![Target::Object(ring)];
    let s = resolve_top(&cast_from(&s, P0, storm, target, Payment::from_pool()).unwrap());
    let s = choose_targets(&s, P0, vec![Target::Object(juggernaut)]);
    assert_eq!(s.stack.len(), 2);
    let tokens = |s: &GameState, name: &str| {
        let tokens = s
            .permanents()
            .filter(|o| o.card.is_token && o.controller == P0);
        tokens.filter(|o| o.card.name == name).count()
    };
    let s = resolve_top(&s);
    assert_eq!((tokens(&s, "Juggernaut"), tokens(&s, "Sol Ring")), (1, 0));
    let s = resolve_top(&s);
    assert_eq!((tokens(&s, "Juggernaut"), tokens(&s, "Sol Ring")), (1, 1));
}
