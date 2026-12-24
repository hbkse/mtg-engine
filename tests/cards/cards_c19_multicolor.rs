//! Behaviour tests for the multicolour cards first reached with Commander
//! 2019 (C19): each test puts the card in a position and checks it does what
//! its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn token_card(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature_token(name, &[Color::Green], &["Beast"], power, toughness)
}

fn named(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn vanilla(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        &["Test"],
        power,
        toughness,
    )
}

/// A free instant.
fn instant(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(format!("test-{name}")), name, "{0}")
        .spell(targets, effect)
}

fn cast_named(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand_named(player, name).unwrap();
    resolve_top(&cast_from(s, player, card, targets, Payment::default()).unwrap())
}

fn from_black() -> Ability {
    Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(Color::Black))
}

/// Any creature destroyed for free.
fn murder() -> CardDefinition {
    instant(
        "Murder",
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

// ----- Anje Falkenrath -------------------------------------------------------

/// Discards the card named `name` to Anje's ability, with every trigger and
/// the draw resolved (a madness card isn't cast).
fn anje_discards(cards: Vec<CardDefinition>, name: &str) -> GameState {
    let mut s = Scenario::new()
        .battlefield(P0, &[ANJE_FALKENRATH])
        .unknown_library(P0, 3);
    for c in cards {
        s = s.card_in_hand(P0, c);
    }
    let s = s.build();
    let anje = bf(&s, P0, &ANJE_FALKENRATH);
    let card = s.find_in_hand_named(P0, name).unwrap();
    let i = ability_index(&s, anje, "Draw a card");
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::default()
    };
    let mut s = activate(&s, P0, anje, i, vec![], payment).unwrap();
    while !s.stack.is_empty() {
        s = match s.pending {
            None => resolve_top(&s),
            Some(_) => option(&s, P0, 0),
        };
    }
    if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    }
}

/// Discarding a card with madness untaps her; another card doesn't.
#[test]
fn anje_falkenrath_untaps_for_madness() {
    let mad = vanilla("Mad", 1, 1).with_ability(Ability::madness("{5}"));
    let tapped = |s: &GameState| s.object(bf(s, P0, &ANJE_FALKENRATH)).unwrap().tapped;
    let s = anje_discards(vec![mad.clone(), vanilla("Sane", 1, 1)], "Mad");
    assert!(!tapped(&s));
    assert_eq!(s.player(P0).hand.len(), 2, "Sane and the card drawn");
    let s = anje_discards(vec![mad, vanilla("Sane", 1, 1)], "Sane");
    assert!(tapped(&s));
}

/// Cast for its madness cost before her trigger resolves, or with madness
/// only while it isn't on the battlefield, it had madness as it was
/// discarded.
#[test]
fn anje_falkenrath_untaps_for_a_card_since_cast() {
    let mad = vanilla("Mad", 1, 1).with_ability(Ability::madness("{0}"));
    let s = Scenario::new()
        .battlefield(P0, &[ANJE_FALKENRATH])
        .card_in_hand(P0, mad)
        .unknown_library(P0, 3)
        .build();
    let anje = bf(&s, P0, &ANJE_FALKENRATH);
    let card = s.find_in_hand_named(P0, "Mad").unwrap();
    let i = ability_index(&s, anje, "Draw a card");
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::default()
    };
    let mut s = activate(&s, P0, anje, i, vec![], payment).unwrap();
    for _ in 0..12 {
        s = match &s.pending {
            None if s.stack.is_empty() => break,
            None => resolve_top(&s),
            Some(_) => {
                let card = s
                    .exile
                    .iter()
                    .find(|id| s.object(**id).unwrap().card.name == "Mad");
                let payment = Payment {
                    alternative: Some(AlternativeCost::Madness),
                    ..Payment::default()
                };
                cast_from(&s, P0, *card.unwrap(), vec![], payment).unwrap()
            }
        };
    }
    assert_eq!(named(&s, "Mad").len(), 1);
    assert!(!s.object(anje).unwrap().tapped);
    // Falkenrath Gorger gives the Vampire cards you own madness.
    let vampire = CardDefinition::creature(
        OracleId::new("test-count"),
        "Count",
        "{5}",
        &["Vampire"],
        1,
        1,
    );
    let s = Scenario::new()
        .battlefield(P0, &[ANJE_FALKENRATH, FALKENRATH_GORGER])
        .card_in_hand(P0, vampire)
        .unknown_library(P0, 3)
        .build();
    let anje = bf(&s, P0, &ANJE_FALKENRATH);
    let card = s.find_in_hand_named(P0, "Count").unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::default()
    };
    let mut s = activate(&s, P0, anje, i, vec![], payment).unwrap();
    for _ in 0..12 {
        s = match &s.pending {
            None if s.stack.is_empty() => break,
            None => resolve_top(&s),
            Some(_) => option(&s, P0, 0),
        };
    }
    assert!(!s.object(anje).unwrap().tapped);
}

// ----- Atla Palani, Nest Tender ----------------------------------------------

/// An Egg that dies becomes the first creature card down; the cards above it
/// go to the bottom. With none in the library, every card goes back.
#[test]
fn atla_palani_hatches_eggs() {
    let position = |library: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[ATLA_PALANI_NEST_TENDER])
            .library(P0, library)
            .card_in_hand(P0, murder())
            .mana(P0, ManaType::Colorless, 2)
            .build();
        resolve_top(&use_ability(&s, P0, &ATLA_PALANI_NEST_TENDER, "Egg", vec![]).unwrap())
    };
    let s = position(&[FOREST, ISLAND, SERRA_ANGEL, SWAMP]);
    let egg = s.permanents().find(|o| o.card.is_token).unwrap().id;
    assert_eq!(pt(&s, egg), (0, 1));
    assert!(s.has_keyword(egg, Keyword::Defender));
    let s = resolve_stack(&cast_named(&s, P0, "Murder", vec![Target::Object(egg)]));
    bf(&s, P0, &SERRA_ANGEL);
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 3);
    assert_eq!(find_in_library(&s, P0, &SWAMP), library.first().copied());
    let s = position(&[FOREST, ISLAND]);
    let egg = s.permanents().find(|o| o.card.is_token).unwrap().id;
    let s = resolve_stack(&cast_named(&s, P0, "Murder", vec![Target::Object(egg)]));
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Dying with two Eggs, she still sees both.
#[test]
fn atla_palani_dying_with_her_eggs_hatches_them() {
    let egg = || CardDefinition::creature_token("Egg", &[Color::Green], &["Egg"], 0, 1);
    let s = Scenario::new()
        .battlefield(P0, &[ATLA_PALANI_NEST_TENDER])
        .permanent(P0, egg())
        .permanent(P0, egg())
        .permanent(P1, egg())
        .library(P0, &[SERRA_ANGEL, HILL_GIANT, GRIZZLY_BEARS])
        .card_in_hand(
            P0,
            instant(
                "Wrath",
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            ),
        )
        .build();
    let s = resolve_stack(&cast_named(&s, P0, "Wrath", vec![]));
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
    assert!(find_in_library(&s, P0, &GRIZZLY_BEARS).is_some());
}

// ----- Chainer, Nightmare Adept ----------------------------------------------

/// One creature spell from the graveyard (it may be the card discarded), at
/// the usual times and for its cost; it gains haste until your next turn.
#[test]
fn chainer_casts_a_creature_from_the_graveyard() {
    let s = Scenario::new()
        .turn(3)
        .battlefield(P0, &[CHAINER_NIGHTMARE_ADEPT])
        .hand(P0, &[GRIZZLY_BEARS, FOREST])
        .graveyard(P0, &[HILL_GIANT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 9)
        .mana(P0, ManaType::Green, 9)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    assert!(cast_from(&s, P0, giant, vec![], Payment::from_pool()).is_err());
    let chainer = bf(&s, P0, &CHAINER_NIGHTMARE_ADEPT);
    let i = ability_index(&s, chainer, "Discard a card");
    let discarding = |s: &GameState, card: &OracleId| {
        let card = s.find_in_hand(P0, card).unwrap();
        let payment = Payment {
            additional: vec![AdditionalCost::Discard(card)],
            ..Payment::from_pool()
        };
        activate(s, P0, chainer, i, vec![], payment)
    };
    let s = resolve_top(&discarding(&s, &GRIZZLY_BEARS).unwrap());
    assert!(discarding(&s, &FOREST).is_err(), "only once each turn");
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).is_err());
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&s);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bears, Keyword::Haste));
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    assert!(
        cast_from(&s, P0, giant, vec![], Payment::from_pool()).is_err(),
        "one spell"
    );
    let theirs = advance_until(&s, |s| s.turn.number == 4 && s.turn.step == Step::End);
    assert!(theirs.has_keyword(bears, Keyword::Haste));
    let mine = advance_until(&theirs, |s| s.turn.number == 5);
    assert!(!mine.has_keyword(bears, Keyword::Haste));
}

/// A Chainer that left and came back gives a permission of its own.
#[test]
fn chainer_returning_allows_another_spell() {
    let blink = instant(
        "Blink",
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("blinked"),
            Effect::PutOntoBattlefield {
                what: Objects::named("blinked"),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[CHAINER_NIGHTMARE_ADEPT])
        .hand(P0, &[FOREST, FOREST])
        .card_in_hand(P0, blink)
        .graveyard(P0, &[HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 9)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 5)
        .build();
    let discarding = |s: &GameState| {
        let chainer = bf(s, P0, &CHAINER_NIGHTMARE_ADEPT);
        let i = ability_index(s, chainer, "Discard a card");
        let payment = Payment {
            additional: vec![AdditionalCost::Discard(
                s.find_in_hand(P0, &FOREST).unwrap(),
            )],
            ..Payment::from_pool()
        };
        resolve_top(&activate(s, P0, chainer, i, vec![], payment).unwrap())
    };
    let cast = |s: &GameState, card: &OracleId| {
        let card = s.find_in_graveyard(P0, card).unwrap();
        cast_from(s, P0, card, vec![], Payment::from_pool()).map(|s| resolve_stack(&s))
    };
    let s = discarding(&s);
    let chainer = bf(&s, P0, &CHAINER_NIGHTMARE_ADEPT);
    let s = resolve_stack(&cast_named(&s, P0, "Blink", vec![Target::Object(chainer)]));
    let s = discarding(&s);
    let s = cast(&s, &HILL_GIANT).unwrap();
    let s = cast(&s, &GRIZZLY_BEARS).unwrap();
    assert!(cast(&s, &SERRA_ANGEL).is_err());
}

/// Haste for what you didn't cast from your hand, Chainer included: not for
/// a creature cast from there, nor a token; one put onto the battlefield
/// from the hand does.
#[test]
fn chainer_hurries_what_wasnt_cast_from_hand() {
    let show = instant(
        "Show",
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(
                ObjectFilter::card_in_hand()
                    .you_own()
                    .with_type(CardType::Creature),
            ),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    );
    let make = instant(
        "Make",
        vec![],
        Effect::create_tokens(token_card("Beast", 3, 3), 1),
    );
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CHAINER_NIGHTMARE_ADEPT, GRIZZLY_BEARS, HILL_GIANT])
        .card_in_hand(P0, show)
        .card_in_hand(P0, make)
        .build();
    let s = play(&s, P0, &CHAINER_NIGHTMARE_ADEPT, vec![]);
    let chainer = bf(&s, P0, &CHAINER_NIGHTMARE_ADEPT);
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let s = cast_named(&s, P0, "Make", vec![]);
    assert!(s.stack.is_empty(), "cast from the hand, or a token");
    let s = cast_named(&s, P0, "Show", vec![]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.has_keyword(bf(&s, P0, &HILL_GIANT), Keyword::Haste));
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Haste));
    assert!(!s.has_keyword(chainer, Keyword::Haste));
    // Chainer itself, reanimated.
    let raise = instant(
        "Raise",
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    );
    let s = Scenario::new()
        .graveyard(P0, &[CHAINER_NIGHTMARE_ADEPT])
        .card_in_hand(P0, raise)
        .build();
    let s = resolve_stack(&cast_named(&s, P0, "Raise", vec![]));
    assert!(s.has_keyword(bf(&s, P0, &CHAINER_NIGHTMARE_ADEPT), Keyword::Haste));
}

// ----- Elsha of the Infinite -------------------------------------------------

/// Noncreature spells from the top of the library, at instant speed; not
/// creature spells, and not a sorcery from the hand.
#[test]
fn elsha_casts_from_the_top_of_the_library() {
    let position = |top: OracleId| {
        let s = Scenario::new()
            .active_player(P1)
            .turn(2)
            .battlefield(P0, &[ELSHA_OF_THE_INFINITE])
            .hand(P0, &[SOL_RING])
            .library(P0, &[top, FOREST])
            .mana(P0, ManaType::Green, 5)
            .build();
        act(&s, GameAction::pass(P1))
    };
    let s = position(SOL_RING);
    let top = s.player(P0).library[0];
    assert!(s.visible_to(top, P0) && !s.visible_to(top, P1));
    let s2 = cast_from(&s, P0, top, vec![], Payment::from_pool()).unwrap();
    let s2 = resolve_stack(&s2);
    bf(&s2, P0, &SOL_RING);
    // Prowess.
    assert_eq!(pt(&s2, bf(&s2, P0, &ELSHA_OF_THE_INFINITE)), (4, 4));
    assert!(try_cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()).is_err());
    let s = position(GRIZZLY_BEARS);
    let top = s.player(P0).library[0];
    assert!(cast_from(&s, P0, top, vec![], Payment::from_pool()).is_err());
    let s = position(FOREST);
    let top = s.player(P0).library[0];
    assert!(try_play_land(&s, top).is_err(), "cast, not play");
}

fn try_play_land(s: &GameState, land: ObjectId) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::play_land(P0, land).build(),
        &ApplyFlags::NONE,
    )
}

/// Rule 601.3e: what counts is the spell it would be: a creature card's
/// noncreature Adventure can be cast this way, the creature can't.
#[test]
fn elsha_casts_the_adventure_of_a_creature_card() {
    let hero = vanilla("Hero", 2, 2).with_adventure(
        CardDefinition::sorcery(OracleId::new("test-Hero"), "Quest", "{0}")
            .with_subtypes(&["Adventure"])
            .spell(vec![], Effect::gain_life(3)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[ELSHA_OF_THE_INFINITE])
        .card_in_library(P0, hero)
        .build();
    let top = s.player(P0).library[0];
    assert!(cast_from(&s, P0, top, vec![], Payment::default()).is_err());
    let quest = cast_adventure(&s, P0, top, vec![], Payment::default()).unwrap();
    assert_eq!(resolve_stack(&quest).player(P0).life, 23);
}

// ----- Gerrard, Weatherlight Hero --------------------------------------------

/// Everything of yours that went from the battlefield to your graveyard this
/// turn, before he died too; not what was there or came from elsewhere, not
/// an enchantment, and not himself (even if he can't be exiled any more).
#[test]
fn gerrard_brings_the_crew_back() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[GERRARD_WEATHERLIGHT_HERO, GRIZZLY_BEARS, SOL_RING, CRUSADE],
        )
        .battlefield(P1, &[SERRA_ANGEL])
        .graveyard(P0, &[HILL_GIANT])
        .graveyard_this_turn(P0, &[GIANT_SPIDER])
        .card_in_hand(P0, murder())
        .card_in_hand(
            P0,
            instant(
                "Obliterate",
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::permanent())),
            ),
        )
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast_named(&s, P0, "Murder", vec![Target::Object(bears)]);
    let s = resolve_stack(&cast_named(&s, P0, "Obliterate", vec![]));
    exiled(&s, &GERRARD_WEATHERLIGHT_HERO);
    bf(&s, P0, &GRIZZLY_BEARS);
    bf(&s, P0, &SOL_RING);
    assert_eq!(s.permanents().count(), 2);
    for left in [&HILL_GIANT, &GIANT_SPIDER, &CRUSADE] {
        assert!(s.find_in_graveyard(P0, left).is_some());
    }
}

// ----- Ghired, Conclave Exile ------------------------------------------------

/// His Rhino's copy enters tapped and attacking, what he chooses.
#[test]
fn ghired_populates_into_combat() {
    let s = pool_for(Scenario::new(), P0, "{2}{R}{G}{W}")
        .hand(P0, &[GHIRED_CONCLAVE_EXILE])
        .build();
    let s = resolve_top(&play(&s, P0, &GHIRED_CONCLAVE_EXILE, vec![]));
    let rhino = s.permanents().find(|o| o.card.is_token).unwrap();
    assert!(!rhino.tapped);
    assert_eq!(pt(&s, rhino.id), (4, 4));
    assert!(s.has_keyword(rhino.id, Keyword::Trample));

    let s = Scenario::new()
        .turn(3)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GHIRED_CONCLAVE_EXILE])
        .permanent(P0, token_card("Big", 4, 4))
        .permanent(P0, token_card("Small", 1, 1))
        .permanent(P1, test_jace())
        .build();
    let ghired = bf(&s, P0, &GHIRED_CONCLAVE_EXILE);
    let jace = named(&s, "Test Jace")[0];
    let s = resolve_top(&attack(&s, P0, &[ghired], P1));
    let s = choose(&s, P0, vec![named(&s, "Big")[0]]);
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::AttackTarget { options, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("what it attacks, got {:?}", s.pending);
    };
    let at = options
        .iter()
        .position(|t| *t == AttackTarget::Planeswalker(jace))
        .unwrap();
    let s = option(&s, P0, at);
    let copy = named(&s, "Big")
        .into_iter()
        .map(|id| s.object(id).unwrap())
        .find(|o| o.is_attacking())
        .unwrap();
    assert!(copy.tapped);
    assert_eq!(copy.attacking, Some(AttackTarget::Planeswalker(jace)));
}

// ----- Greven, Predator Captain ----------------------------------------------

/// +X/+0 for life lost this turn, whatever was gained; the sacrifice draws
/// for power, then costs life for toughness, which pumps him.
#[test]
fn greven_feeds_on_life_lost() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GREVEN_PREDATOR_CAPTAIN, HILL_GIANT, GIANT_SPIDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .card_in_hand(P0, instant("Balm", vec![], Effect::gain_life(6)))
        .unknown_library(P0, 6)
        .build();
    let greven = bf(&s, P0, &GREVEN_PREDATOR_CAPTAIN);
    let (giant, spider) = (bf(&s, P0, &HILL_GIANT), bf(&s, P0, &GIANT_SPIDER));
    let s = attack(&s, P0, &[greven], P1);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    let s = cast_named(&s, P0, "Balm", vec![]);
    assert_eq!(pt(&s, greven), (8, 5));
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    for not_another in [greven, bears] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![not_another]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let kept = choose(&s, P0, vec![]);
    assert_eq!(
        (kept.player(P0).hand.len(), kept.player(P0).life),
        (hand, 23)
    );
    // The 2/4: two cards, four life.
    let fed = choose(&s, P0, vec![spider]);
    assert!(fed.object(giant).unwrap().is_on_battlefield());
    assert_eq!(fed.player(P0).hand.len(), hand + 2);
    assert_eq!(fed.player(P0).life, 19);
    assert_eq!(pt(&fed, greven), (12, 5));
}

// ----- Grismold, the Dreadsower ----------------------------------------------

/// A Plant each, each its own player's; any creature token's death, not a
/// card's, grows him.
#[test]
fn grismold_sows_and_reaps() {
    let s = Scenario::new()
        .battlefield(P0, &[GRISMOLD_THE_DREADSOWER, GRIZZLY_BEARS])
        .card_in_hand(P0, murder())
        .card_in_hand(P0, murder())
        .card_in_hand(P0, murder())
        .build();
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.step == Step::End && !s.stack.is_empty()
    }));
    let plant = |s: &GameState, p: PlayerId| {
        s.permanents()
            .find(|o| o.card.is_token && o.controller == p && o.owner == p)
            .unwrap()
            .id
    };
    let grismold = bf(&s, P0, &GRISMOLD_THE_DREADSOWER);
    let (mine, theirs) = (plant(&s, P0), plant(&s, P1));
    assert_eq!(pt(&s, theirs), (1, 1));
    let s = resolve_stack(&cast_named(&s, P0, "Murder", vec![Target::Object(theirs)]));
    let s = resolve_stack(&cast_named(&s, P0, "Murder", vec![Target::Object(mine)]));
    assert_eq!(pt(&s, grismold), (5, 5));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast_named(&s, P0, "Murder", vec![Target::Object(bears)]));
    assert_eq!(pt(&s, grismold), (5, 5));
}

// ----- Kadena, Slinking Sorcerer ---------------------------------------------

/// The first face-down creature spell each turn is free ({3} less), whatever
/// face-up creature spells came before; the second costs {3}. Each face-down
/// creature draws a card as it enters.
#[test]
fn kadena_casts_the_first_morph_for_nothing() {
    let morph = |name: &str| vanilla(name, 5, 5).with_ability(Ability::morph("{G}"));
    let s = Scenario::new()
        .battlefield(P0, &[KADENA_SLINKING_SORCERER])
        .card_in_hand(P0, morph("Slinker"))
        .card_in_hand(P0, morph("Lurker"))
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .unknown_library(P0, 5)
        .build();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(s.stack.is_empty(), "not face down");
    let face_down = |s: &GameState, name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        let payment = Payment {
            alternative: Some(AlternativeCost::Morph),
            ..Payment::from_pool()
        };
        resolve_stack(&cast_from(s, P0, card, vec![], payment).unwrap())
    };
    let pool = |s: &GameState| s.player(P0).mana_pool.get(ManaType::Green);
    assert_eq!(pool(&s), 3);
    let hand = s.player(P0).hand.len();
    let s = face_down(&s, "Slinker");
    assert_eq!((pool(&s), s.player(P0).hand.len()), (3, hand));
    let s = face_down(&s, "Lurker");
    assert_eq!((pool(&s), s.player(P0).hand.len()), (0, hand));
}

// ----- Marisi, Breaker of the Coil -------------------------------------------

/// Any creature P0 controls dealing combat damage to P1 goads the creatures
/// P1 controls as it resolves, until P0's next turn, Marisi or no Marisi.
#[test]
fn marisi_goads_the_damaged_players_creatures() {
    let s = Scenario::new()
        .turn(3)
        .battlefield(P0, &[MARISI_BREAKER_OF_THE_COIL, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .card_in_hand(P0, murder())
        .card_in_hand(P1, vanilla("Latecomer", 1, 1))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty() || s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.goaders(angel).is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.goaders(angel), vec![P0]);
    assert!(s.goaders(bears).is_empty());
    let marisi = bf(&s, P0, &MARISI_BREAKER_OF_THE_COIL);
    let s = resolve_stack(&cast_named(&s, P0, "Murder", vec![Target::Object(marisi)]));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_stack(&cast_named(&s, P1, "Latecomer", vec![]));
    let late = named(&s, "Latecomer")[0];
    assert!(s.goaders(late).is_empty());
    assert_eq!(s.goaders(angel), vec![P0]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[angel], P0);
    let s = advance_until(&s, |s| s.turn.number == 5);
    assert!(s.goaders(angel).is_empty());
}

/// Only P0's opponents, only spells, and only during combat.
#[test]
fn marisi_silences_combat() {
    let s = Scenario::new()
        .turn(3)
        .battlefield(P0, &[MARISI_BREAKER_OF_THE_COIL])
        .battlefield(P1, &[SERRA_ANGEL])
        .card_in_hand(P0, murder())
        .card_in_hand(P1, murder())
        .build();
    let marisi = bf(&s, P0, &MARISI_BREAKER_OF_THE_COIL);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let may = |s: &GameState, player: PlayerId, at: ObjectId| {
        let mut s = s.clone();
        s.priority = Some(player);
        let card = s.find_in_hand_named(player, "Murder").unwrap();
        cast_from(
            &s,
            player,
            card,
            vec![Target::Object(at)],
            Payment::default(),
        )
        .is_ok()
    };
    assert!(may(&s, P1, marisi) && may(&s, P0, angel));
    let s = attack(&to_declare_attackers(&s), P0, &[marisi], P1);
    assert!(!may(&s, P1, marisi) && may(&s, P0, angel));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(may(&s, P1, marisi));
}

// ----- Pramikon, Sky Rampart -------------------------------------------------

/// Of two players, each may attack the other and their planeswalkers either
/// way; a battle may not be attacked.
#[test]
fn pramikon_leaves_only_the_opponent_to_attack() {
    let siege = CardDefinition::battle(OracleId::new("test-siege"), "Siege", "{0}", &["Siege"], 3);
    let position = |pramikon: bool| {
        let mut s = pool_for(Scenario::new(), P0, "{U}{R}{W}")
            .turn(3)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .permanent(P0, siege.clone())
            .permanent(P1, test_jace())
            .hand(P0, &[PRAMIKON_SKY_RAMPART])
            .build();
        if pramikon {
            s = play(&s, P0, &PRAMIKON_SKY_RAMPART, vec![]);
            s = option(&s, P0, 0);
        }
        let s = to_declare_attackers(&s);
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        queries::attack_options(&s, P0)
            .iter()
            .find(|o| o.attacker == bears)
            .unwrap()
            .targets
            .len()
    };
    assert_eq!(position(false), 3);
    assert_eq!(position(true), 2);
}

// ----- Rayami, First of the Fallen -------------------------------------------

/// Any nontoken creature that would die is exiled with a blood counter, and
/// Rayami has the listed keywords of the creature cards so exiled, their
/// variants included, and of any others with a blood counter.
#[test]
fn rayami_drinks_the_fallen() {
    let blood = || CounterKind::Named("blood".into());
    let warded = vanilla("Warded", 1, 1)
        .with_ability(from_black())
        .with_ability(Ability::HexproofFrom(
            ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
        ));
    let s = Scenario::new()
        .battlefield(P0, &[RAYAMI_FIRST_OF_THE_FALLEN])
        .battlefield(P1, &[SERRA_ANGEL])
        .permanent(
            P1,
            token_card("Beast", 3, 3).with_keywords(&[Keyword::Trample]),
        )
        .permanent(P1, warded)
        .card_in_hand(P0, murder())
        .card_in_hand(P0, murder())
        .card_in_hand(P0, murder())
        .build();
    let rayami = bf(&s, P0, &RAYAMI_FIRST_OF_THE_FALLEN);
    let has = |s: &GameState, k: Keyword| s.has_keyword(rayami, k);
    assert!(!has(&s, Keyword::Flying));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast_named(&s, P0, "Murder", vec![Target::Object(angel)]);
    let card = exiled(&s, &SERRA_ANGEL);
    assert_eq!(s.object(card).unwrap().counter(&blood()), 1);
    assert!(has(&s, Keyword::Flying) && has(&s, Keyword::Vigilance));
    let beast = named(&s, "Beast Token")[0];
    let s = cast_named(&s, P0, "Murder", vec![Target::Object(beast)]);
    assert!(!has(&s, Keyword::Trample), "a token just dies");
    let warded = named(&s, "Warded")[0];
    let s = cast_named(&s, P0, "Murder", vec![Target::Object(warded)]);
    assert!(!has(&s, Keyword::Hexproof), "only from white");
    let abilities = s.abilities_of(rayami);
    assert!(
        abilities
            .iter()
            .any(|a| matches!(a, Ability::HexproofFrom(_)))
    );
    assert!(abilities.contains(&from_black()));
}

/// Dying itself, it's exiled with a blood counter too, with whatever died at
/// the same time.
#[test]
fn rayami_leaves_with_the_others() {
    let s = Scenario::new()
        .battlefield(P0, &[RAYAMI_FIRST_OF_THE_FALLEN, GRIZZLY_BEARS])
        .card_in_hand(
            P0,
            instant(
                "Wrath",
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            ),
        )
        .build();
    let s = cast_named(&s, P0, "Wrath", vec![]);
    for card in [&RAYAMI_FIRST_OF_THE_FALLEN, &GRIZZLY_BEARS] {
        let o = s.object(exiled(&s, card)).unwrap();
        assert_eq!(o.counter(&CounterKind::Named("blood".into())), 1);
    }
}

// ----- Sevinne, the Chronoclasm ----------------------------------------------

/// The first instant or sorcery cast from the graveyard each turn is copied;
/// one from the hand before it doesn't count, and the second isn't.
#[test]
fn sevinne_echoes_the_first_flashback() {
    let s = Scenario::new()
        .battlefield(P0, &[SEVINNE_THE_CHRONOCLASM])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .graveyard(P0, &[GEISTFLAME, GEISTFLAME])
        .mana(P0, ManaType::Red, 9)
        .build();
    let me = vec![Target::Player(P1)];
    let s = play(&s, P0, &LIGHTNING_BOLT, me.clone());
    assert!(s.stack.is_empty());
    let flashback = |s: &GameState| {
        let card = s.find_in_graveyard(P0, &GEISTFLAME).unwrap();
        let payment = Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::from_pool()
        };
        cast_from(s, P0, card, me.clone(), payment).unwrap()
    };
    let s = flashback(&s);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    assert_eq!(s.stack.len(), 2, "the copy above the original");
    let s = resolve_stack(&s);
    assert_eq!(s.object(bears).unwrap().damage, 1, "the copy's new target");
    assert_eq!(s.player(P1).life, 20 - 3 - 1);
    let s = flashback(&s);
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn sevinne_is_never_dealt_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SEVINNE_THE_CHRONOCLASM])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let sevinne = bf(&s, P0, &SEVINNE_THE_CHRONOCLASM);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(sevinne)]);
    assert_eq!(s.object(sevinne).unwrap().damage, 0);
}

// ----- Tahngarth, First Mate -------------------------------------------------

/// P1 attacks P0 with the Bears while Tahngarth is tapped (or not).
fn tahngarth_attacked(tapped: bool) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WALL_OF_WOOD, WALL_OF_STONE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    let s = if tapped {
        s.battlefield_tapped(P0, &[TAHNGARTH_FIRST_MATE])
    } else {
        s.battlefield(P0, &[TAHNGARTH_FIRST_MATE])
    }
    .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    attack(&s, P1, &[bears], P0)
}

/// Tapped, he may join the opponent's attack on you until end of combat, and
/// goes back; no more than one creature can block him.
#[test]
fn tahngarth_joins_the_opponents_attack() {
    assert!(tahngarth_attacked(false).stack.is_empty());
    let s = resolve_top(&tahngarth_attacked(true));
    let declined = option(&s, P0, 0);
    bf(&declined, P0, &TAHNGARTH_FIRST_MATE);
    let s = option(&s, P0, 1);
    let tahngarth = bf(&s, P1, &TAHNGARTH_FIRST_MATE);
    let o = s.object(tahngarth).unwrap();
    assert!(o.tapped);
    assert_eq!(o.attacking, Some(AttackTarget::Player(P0)));
    let s = to_declare_blockers(&s);
    let (wood, stone) = (bf(&s, P0, &WALL_OF_WOOD), bf(&s, P0, &WALL_OF_STONE));
    assert!(try_declare_blocks(&s, P0, &[(wood, tahngarth), (stone, tahngarth)]).is_err());
    let s = try_declare_blocks(&s, P0, &[]).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P0).life, 20 - 7);
    bf(&s, P0, &TAHNGARTH_FIRST_MATE);
}

// ----- Volrath, the Shapestealer ---------------------------------------------

/// A copy of a creature with a counter on it, 7/5 and with the copying
/// ability, until your next turn; a creature without a counter can't be the
/// target, and he loses his other ability meanwhile.
#[test]
fn volrath_steals_a_shape_until_your_next_turn() {
    let s = Scenario::new()
        .turn(3)
        .battlefield(P0, &[VOLRATH_THE_SHAPESTEALER, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .battlefield(P0, &[FOREST, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.pending.is_some());
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let volrath = bf(&s, P0, &VOLRATH_THE_SHAPESTEALER);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(pt(&s, angel), (3, 3));
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let i = ability_index(&s, volrath, "becomes a copy");
    let steal = |s: &GameState, i, target, land| {
        activate(
            s,
            P0,
            volrath,
            i,
            vec![Target::Object(target)],
            Payment::tap(&[land]),
        )
    };
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(steal(&s, i, bears, forests[0]).is_err());
    let s = resolve_top(&steal(&s, i, angel, forests[0]).unwrap());
    let c = s.characteristics(volrath).unwrap();
    assert_eq!(c.name, "Serra Angel");
    assert_eq!(pt(&s, volrath), (7, 5));
    assert!(s.has_keyword(volrath, Keyword::Flying));
    // It still has this ability, and not the other.
    ability_index(&s, volrath, "becomes a copy");
    assert!(!s.abilities_of(volrath).iter().any(|a| {
        matches!(a, Ability::Triggered(t)
            if t.text.as_deref().is_some_and(|t| t.contains("beginning of combat")))
    }));
    let s = advance_until(&s, |s| s.turn.number == 4 && s.turn.step == Step::End);
    assert_eq!(s.characteristics(volrath).unwrap().name, "Serra Angel");
    let s = advance_until(&s, |s| s.turn.number == 5);
    assert_eq!(
        s.characteristics(volrath).unwrap().name,
        "Volrath, the Shapestealer"
    );
}
