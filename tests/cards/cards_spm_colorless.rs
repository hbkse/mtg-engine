//! Behaviour tests for the colorless (artifact) Marvel's Spider-Man (SPM)
//! cards: each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Crews `vehicle` by tapping `crew`, and resolves the crew ability.
fn crew(s: &GameState, player: PlayerId, vehicle: ObjectId, crew: Vec<ObjectId>) -> GameState {
    let index = s
        .abilities_of(vehicle)
        .iter()
        .position(|a| {
            matches!(a, Ability::Activated(x) if x.text.as_deref().is_some_and(|t| t.starts_with("Crew")))
        })
        .expect("a crew ability");
    let payment = Payment {
        additional: vec![AdditionalCost::Tap(crew)],
        ..Payment::default()
    };
    resolve_top(&activate(s, player, vehicle, index, vec![], payment).unwrap())
}

/// The card in `player`'s library with this oracle id.
fn in_library(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    *s.player(player)
        .library
        .iter()
        .find(|&&id| s.object(id).unwrap().card.oracle_id.as_ref() == Some(card))
        .unwrap_or_else(|| panic!("{card} not in the library"))
}

fn top_ability(s: &GameState) -> ObjectId {
    s.stack.last().unwrap().ability_id.expect("an ability")
}

/// Bagel and Schmear: "Share — {W}, {T}, Sacrifice this artifact: Put a
/// +1/+1 counter on up to one target creature. Draw a card. Activate only
/// as a sorcery." and "Nosh — {2}, {T}, Sacrifice this artifact: You gain
/// 3 life and draw a card."
#[test]
fn bagel_and_schmear_shares_or_noshes() {
    let s = Scenario::new()
        .battlefield(P0, &[BAGEL_AND_SCHMEAR, SAVANNAH_LIONS])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bagel = s.find_on_battlefield(P0, &BAGEL_AND_SCHMEAR).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(s.characteristics(bagel).unwrap().has_subtype("Food"));
    let share = ability_index(&s, bagel, "Share");
    let shared = resolve_top(
        &activate(
            &s,
            P0,
            bagel,
            share,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus(&shared, lions), 1);
    assert_eq!(shared.player(P0).hand.len(), 1);
    assert!(shared.find_in_graveyard(P0, &BAGEL_AND_SCHMEAR).is_some());
    // Up to one: no creature, still a card.
    let alone = resolve_top(&activate(&s, P0, bagel, share, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus(&alone, lions), 0);
    assert_eq!(alone.player(P0).hand.len(), 1);

    let nosh = ability_index(&s, bagel, "Nosh");
    let s = resolve_top(&activate(&s, P0, bagel, nosh, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &BAGEL_AND_SCHMEAR).is_some());
}

/// Doc Ock's Tentacles: "Whenever a creature you control with mana value 5
/// or greater enters, you may attach this Equipment to it. Equipped
/// creature gets +4/+4."
#[test]
fn doc_ocks_tentacles_attach_to_a_big_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[DOC_OCKS_TENTACLES])
        .hand(P0, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let tentacles = s.find_on_battlefield(P0, &DOC_OCKS_TENTACLES).unwrap();
    let s = resolve_top(&cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()));
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(s.stack.len(), 1, "the attach trigger");
    let s = resolve_top(&s);
    let attached = option(&s, P0, 1);
    assert_eq!(attached.object(tentacles).unwrap().attached_to, Some(angel));
    assert_eq!(
        (attached.power(angel), attached.toughness(angel)),
        (Some(8), Some(8))
    );
    let declined = option(&s, P0, 0);
    assert_eq!(declined.object(tentacles).unwrap().attached_to, None);
    assert_eq!(declined.power(angel), Some(4));

    // A creature with mana value less than 5 doesn't trigger it.
    let s = Scenario::new()
        .battlefield(P0, &[DOC_OCKS_TENTACLES])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
}

/// Eerie Gravestone: "When this artifact enters, draw a card." and "{1}{B},
/// Sacrifice this artifact: Mill four cards. You may put a creature card
/// from among them into your hand."
#[test]
fn eerie_gravestone_draws_then_mills_for_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[EERIE_GRAVESTONE])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &EERIE_GRAVESTONE,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "drew a card");

    let s = Scenario::new()
        .battlefield(P0, &[EERIE_GRAVESTONE])
        .library(P0, &[FOREST, SAVANNAH_LIONS, ISLAND, PLAINS, BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let stone = s.find_on_battlefield(P0, &EERIE_GRAVESTONE).unwrap();
    let index = ability_index(&s, stone, "Mill four");
    let s = resolve_top(&activate(&s, P0, stone, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &EERIE_GRAVESTONE).is_some());
    assert_eq!(s.player(P0).library.len(), 1, "milled four");
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not a creature card"
    );
    let taken = choose(&s, P0, vec![lions]);
    assert!(taken.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert!(declined.player(P0).hand.is_empty());
}

/// Hot Dog Cart: "When this artifact enters, create a Food token." and
/// "{T}: Add one mana of any color."
#[test]
fn hot_dog_cart_makes_food_and_mana() {
    let s = Scenario::new()
        .hand(P0, &[HOT_DOG_CART])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &HOT_DOG_CART,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_some());
    let cart = s.find_on_battlefield(P0, &HOT_DOG_CART).unwrap();
    let index = s
        .abilities_of(cart)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .unwrap();
    assert_eq!(s.mana_choices(cart, index).len(), 5);
    let s = activate_for_mana(&s, P0, cart, index, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Interdimensional Web Watch: "When this artifact enters, exile the top
/// two cards of your library. Until the end of your next turn, you may play
/// those cards." and "{T}: Add two mana in any combination of colors.
/// Spend this mana only to cast spells from exile."
#[test]
fn interdimensional_web_watch_plays_from_exile() {
    let s = Scenario::new()
        .hand(P0, &[INTERDIMENSIONAL_WEB_WATCH, BEAR_CUB])
        .library(P0, &[BEAR_CUB, FOREST, ISLAND])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &INTERDIMENSIONAL_WEB_WATCH,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.exile.len(), 2);
    let watch = s
        .find_on_battlefield(P0, &INTERDIMENSIONAL_WEB_WATCH)
        .unwrap();
    let index = s
        .abilities_of(watch)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .unwrap();
    let s = activate(
        &s,
        P0,
        watch,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::ManaCombination {
                source: watch,
                ability: index,
                mana: vec![ManaType::Green, ManaType::Green],
            }],
            ..Payment::default()
        },
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
    // Not for a spell cast from the hand.
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
    // The exiled Bear Cub is cast with it, and the exiled Forest played.
    let cub = exiled(&s, &BEAR_CUB);
    let s = resolve_top(&cast_from(&s, P0, cub, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let forest = exiled(&s, &FOREST);
    let s = apply(
        &s,
        GameAction::play_land(P0, forest).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Iron Spider, Stark Upgrade: "Vigilance. {T}: Put a +1/+1 counter on
/// each artifact creature and/or Vehicle you control. {2}, Remove two
/// +1/+1 counters from among artifacts you control: Draw a card."
#[test]
fn iron_spider_grows_artifacts_and_cashes_counters_in() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                IRON_SPIDER_STARK_UPGRADE,
                LIVING_BRAIN_MECHANICAL_MARVEL,
                SPIDER_MOBILE,
                SAVANNAH_LIONS,
                HOT_DOG_CART,
            ],
        )
        .battlefield(P1, &[NEWS_HELICOPTER])
        .build();
    let iron = s
        .find_on_battlefield(P0, &IRON_SPIDER_STARK_UPGRADE)
        .unwrap();
    let brain = s
        .find_on_battlefield(P0, &LIVING_BRAIN_MECHANICAL_MARVEL)
        .unwrap();
    let mobile = s.find_on_battlefield(P0, &SPIDER_MOBILE).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cart = s.find_on_battlefield(P0, &HOT_DOG_CART).unwrap();
    let helicopter = s.find_on_battlefield(P1, &NEWS_HELICOPTER).unwrap();
    assert!(s.has_keyword(iron, Keyword::Vigilance));
    let index = ability_index(&s, iron, "Put a +1/+1 counter");
    let s = resolve_top(&activate(&s, P0, iron, index, vec![], Payment::default()).unwrap());
    assert_eq!(plus(&s, iron), 1);
    assert_eq!(plus(&s, brain), 1);
    assert_eq!(plus(&s, mobile), 1, "a Vehicle that isn't a creature");
    assert_eq!(plus(&s, lions), 0, "not an artifact");
    assert_eq!(plus(&s, cart), 0, "not a creature or Vehicle");
    assert_eq!(plus(&s, helicopter), 0, "not yours");

    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                IRON_SPIDER_STARK_UPGRADE,
                LIVING_BRAIN_MECHANICAL_MARVEL,
                SAVANNAH_LIONS,
            ],
        )
        .counters(
            P0,
            &LIVING_BRAIN_MECHANICAL_MARVEL,
            CounterKind::PlusOnePlusOne,
            1,
        )
        .counters(
            P0,
            &IRON_SPIDER_STARK_UPGRADE,
            CounterKind::PlusOnePlusOne,
            1,
        )
        .counters(P0, &SAVANNAH_LIONS, CounterKind::PlusOnePlusOne, 2)
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let iron = s
        .find_on_battlefield(P0, &IRON_SPIDER_STARK_UPGRADE)
        .unwrap();
    let brain = s
        .find_on_battlefield(P0, &LIVING_BRAIN_MECHANICAL_MARVEL)
        .unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let index = ability_index(&s, iron, "Draw a card");
    let paying = |from: Vec<(ObjectId, CounterKind, u32)>| Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(from)],
        ..Payment::from_pool()
    };
    assert!(
        activate(
            &s,
            P0,
            iron,
            index,
            vec![],
            paying(vec![(lions, CounterKind::PlusOnePlusOne, 2)])
        )
        .is_err(),
        "the Lions aren't an artifact"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            iron,
            index,
            vec![],
            paying(vec![
                (iron, CounterKind::PlusOnePlusOne, 1),
                (brain, CounterKind::PlusOnePlusOne, 1),
            ]),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(plus(&s, iron), 0);
    assert_eq!(plus(&s, brain), 0);
}

/// Living Brain, Mechanical Marvel: "At the beginning of combat on your
/// turn, target non-Equipment artifact you control becomes an artifact
/// creature with base power and toughness 3/3 until end of turn. Untap
/// it."
#[test]
fn living_brain_animates_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[LIVING_BRAIN_MECHANICAL_MARVEL, SPIDER_SUIT])
        .battlefield_tapped(P0, &[HOT_DOG_CART])
        .build();
    let cart = s.find_on_battlefield(P0, &HOT_DOG_CART).unwrap();
    let suit = s.find_on_battlefield(P0, &SPIDER_SUIT).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(suit)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not an Equipment"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cart)]));
    assert!(s.is_creature(cart));
    let c = s.characteristics(cart).unwrap();
    assert!(c.types.contains(&CardType::Artifact));
    assert_eq!((s.power(cart), s.toughness(cart)), (Some(3), Some(3)));
    assert!(!s.object(cart).unwrap().tapped, "untapped");
    // Until end of turn.
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(!s.is_creature(cart));
}

/// Mechanical Mobster: "When this creature enters, exile up to one target
/// card from a graveyard. Target creature you control connives."
#[test]
fn mechanical_mobster_exiles_and_connives() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[MECHANICAL_MOBSTER, FOREST])
        .library(P0, &[BEAR_CUB])
        .graveyard(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MECHANICAL_MOBSTER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // Exiles the Angel; the Lions connive, discarding the nonland Bear Cub.
    let with = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(angel), Target::Object(lions)],
    ));
    assert!(with.find_in_graveyard(P1, &SERRA_ANGEL).is_none());
    assert_eq!(with.exile.len(), 1);
    let cub = with.find_in_hand(P0, &BEAR_CUB).expect("drew the Bear Cub");
    let nonland = choose(&with, P0, vec![cub]);
    assert_eq!(plus(&nonland, lions), 1);
    // No card exiled; discarding a land puts no counter on.
    let without = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Unchosen, Target::Object(lions)],
    ));
    assert!(without.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let forest = without.find_in_hand(P0, &FOREST).unwrap();
    let land = choose(&without, P0, vec![forest]);
    assert_eq!(plus(&land, lions), 0);
    assert!(land.find_in_graveyard(P0, &FOREST).is_some());
}

/// News Helicopter: "Flying. When this creature enters, create a 1/1 green
/// and white Human Citizen creature token."
#[test]
fn news_helicopter_brings_a_citizen() {
    let s = Scenario::new()
        .hand(P0, &[NEWS_HELICOPTER])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &NEWS_HELICOPTER,
        vec![],
        Payment::from_pool(),
    )));
    let heli = s.find_on_battlefield(P0, &NEWS_HELICOPTER).unwrap();
    assert!(s.has_keyword(heli, Keyword::Flying));
    let citizen = s
        .find_on_battlefield_named(P0, "Human Citizen Token")
        .unwrap();
    assert_eq!((s.power(citizen), s.toughness(citizen)), (Some(1), Some(1)));
}

/// Passenger Ferry: "Whenever this Vehicle attacks, you may pay {U}. When
/// you do, another target attacking creature can't be blocked this turn.
/// Crew 2"
#[test]
fn passenger_ferry_makes_another_attacker_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[PASSENGER_FERRY, SERRA_ANGEL, SAVANNAH_LIONS, ISLAND])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let ferry = s.find_on_battlefield(P0, &PASSENGER_FERRY).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = crew(&s, P0, ferry, vec![angel]);
    assert!(s.is_creature(ferry));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[ferry, lions], P1));
    // Paid: the Lions can't be blocked.
    let paid = pay(&s, P0, Some(Payment::tap(&[island])));
    let paid = if matches!(paid.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&paid, P0, vec![Target::Object(lions)])
    } else {
        paid
    };
    let paid = resolve_top(&paid);
    let paid = advance_until(&paid, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |s: &GameState, attacker| {
        apply(
            s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: cub,
                    attacker,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(&paid, lions).is_err());
    assert!(blocks(&paid, ferry).is_ok());
    // Declined: the Lions can be blocked.
    let declined = pay(&s, P0, None);
    assert!(declined.stack.is_empty());
    let declined = advance_until(&declined, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(blocks(&declined, lions).is_ok());
}

/// Peter Parker's Camera: "This artifact enters with three film counters
/// on it. {2}, {T}, Remove a film counter from this artifact: Copy target
/// activated or triggered ability you control."
#[test]
fn peter_parkers_camera_copies_an_ability() {
    let film = || CounterKind::Named("film".into());
    let s = Scenario::new()
        .hand(P0, &[PETER_PARKERS_CAMERA])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PETER_PARKERS_CAMERA,
        vec![],
        Payment::from_pool(),
    ));
    let camera = s.find_on_battlefield(P0, &PETER_PARKERS_CAMERA).unwrap();
    assert_eq!(s.object(camera).unwrap().counter(&film()), 3);

    let s = Scenario::new()
        .battlefield(P0, &[PETER_PARKERS_CAMERA, BAGEL_AND_SCHMEAR])
        .counters(P0, &PETER_PARKERS_CAMERA, film(), 1)
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let camera = s.find_on_battlefield(P0, &PETER_PARKERS_CAMERA).unwrap();
    let bagel = s.find_on_battlefield(P0, &BAGEL_AND_SCHMEAR).unwrap();
    let nosh = ability_index(&s, bagel, "Nosh");
    let s = activate(&s, P0, bagel, nosh, vec![], Payment::from_pool()).unwrap();
    let ability = top_ability(&s);
    let index = ability_index(&s, camera, "Copy target");
    let mut s = activate(
        &s,
        P0,
        camera,
        index,
        vec![Target::Object(ability)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.object(camera).unwrap().counter(&film()), 0);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P0).life, 26, "gained 3 twice");
    assert_eq!(s.player(P0).hand.len(), 2, "drew twice");
}

/// Rocket-Powered Goblin Glider: "When this Equipment enters, if it was
/// cast from your graveyard, attach it to target creature you control.
/// Equipped creature gets +2/+0 and has flying and haste. Equip {2}.
/// Mayhem {2}"
#[test]
fn rocket_powered_goblin_glider_attaches_when_cast_with_mayhem() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[ROCKET_POWERED_GOBLIN_GLIDER])
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let card = s.find_in_hand(P0, &ROCKET_POWERED_GOBLIN_GLIDER).unwrap();
    let s = discard_for_life(&s, card);
    let s = Scenario::new().mana(P0, ManaType::Colorless, 2).add_to(&s);
    let card = s
        .find_in_graveyard(P0, &ROCKET_POWERED_GOBLIN_GLIDER)
        .unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Mayhem),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(lions)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let glider = s
        .find_on_battlefield(P0, &ROCKET_POWERED_GOBLIN_GLIDER)
        .unwrap();
    assert_eq!(s.object(glider).unwrap().attached_to, Some(lions));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(4), Some(1)));
    assert!(s.has_keyword(lions, Keyword::Flying));
    assert!(s.has_keyword(lions, Keyword::Haste));

    // Cast from the hand: no trigger.
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[ROCKET_POWERED_GOBLIN_GLIDER])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROCKET_POWERED_GOBLIN_GLIDER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty() && s.pending.is_none());
    let glider = s
        .find_on_battlefield(P0, &ROCKET_POWERED_GOBLIN_GLIDER)
        .unwrap();
    assert_eq!(s.object(glider).unwrap().attached_to, None);
}

/// Spider-Bot: "Reach. When this creature enters, you may search your
/// library for a basic land card, reveal it, then shuffle and put that
/// card on top."
#[test]
fn spider_bot_puts_a_basic_land_on_top() {
    let s = Scenario::new()
        .hand(P0, &[SPIDER_BOT])
        .library(P0, &[SAVANNAH_LIONS, BEAR_CUB, ISLAND])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SPIDER_BOT,
        vec![],
        Payment::from_pool(),
    )));
    let bot = s.find_on_battlefield(P0, &SPIDER_BOT).unwrap();
    assert!(s.has_keyword(bot, Keyword::Reach));
    let searched = option(&s, P0, 1);
    let island = in_library(&searched, P0, &ISLAND);
    let searched = choose(&searched, P0, vec![island]);
    let top = searched.player(P0).library[0];
    assert_eq!(
        searched.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&ISLAND)
    );
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).library.len(), 3);
    assert!(declined.pending.is_none());
}

/// Spider-Mobile: "Trample. Whenever this Vehicle attacks or blocks, it
/// gets +1/+1 until end of turn for each Spider you control. Crew 2"
#[test]
fn spider_mobile_grows_with_spiders_attacking_or_blocking() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SPIDER_MOBILE,
                SERRA_ANGEL,
                SPIDER_BOT,
                IRON_SPIDER_STARK_UPGRADE,
            ],
        )
        .battlefield(P1, &[SPIDER_BOT])
        .build();
    let mobile = s.find_on_battlefield(P0, &SPIDER_MOBILE).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(mobile, Keyword::Trample));
    let s = crew(&s, P0, mobile, vec![angel]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[mobile], P1));
    assert_eq!(
        (s.power(mobile), s.toughness(mobile)),
        (Some(5), Some(5)),
        "two Spiders you control (not the opponent's)"
    );

    // Blocking on the opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SPIDER_MOBILE, SERRA_ANGEL, SPIDER_BOT])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let mobile = s.find_on_battlefield(P0, &SPIDER_MOBILE).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[cub], P0);
    let s = advance_until(&s, |s| s.priority == Some(P0));
    let s = crew(&s, P0, mobile, vec![angel]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = resolve_top(&block(&s, P0, mobile, cub));
    assert_eq!((s.power(mobile), s.toughness(mobile)), (Some(4), Some(4)));
}

/// Spider-Slayer, Hatred Honed: "Whenever Spider-Slayer deals damage to a
/// Spider, destroy that creature." and "{6}, Exile this card from your
/// graveyard: Create two tapped 1/1 colorless Robot artifact creature
/// tokens with flying."
#[test]
fn spider_slayer_destroys_spiders_it_damages() {
    for (blocker, destroyed) in [
        (IRON_SPIDER_STARK_UPGRADE, true),
        (LIVING_BRAIN_MECHANICAL_MARVEL, false),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[SPIDER_SLAYER_HATRED_HONED])
            .battlefield(P1, std::slice::from_ref(&blocker))
            .build();
        let slayer = s
            .find_on_battlefield(P0, &SPIDER_SLAYER_HATRED_HONED)
            .unwrap();
        let b = s.find_on_battlefield(P1, &blocker).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[slayer], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let s = block(&s, P1, b, slayer);
        let s = advance_until(&s, |s| {
            !s.stack.is_empty() || s.turn.step == Step::EndOfCombat
        });
        let mut s = s;
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        assert_eq!(
            s.find_on_battlefield(P1, &blocker).is_none(),
            destroyed,
            "{blocker}"
        );
    }

    let s = Scenario::new()
        .graveyard(P0, &[SPIDER_SLAYER_HATRED_HONED])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let slayer = s
        .find_in_graveyard(P0, &SPIDER_SLAYER_HATRED_HONED)
        .unwrap();
    let index = ability_index(&s, slayer, "Exile this card");
    let s = resolve_top(&activate(&s, P0, slayer, index, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_in_graveyard(P0, &SPIDER_SLAYER_HATRED_HONED)
            .is_none()
    );
    let robots: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Robot Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(robots.len(), 2);
    for r in robots {
        assert!(s.object(r).unwrap().tapped);
        assert!(s.has_keyword(r, Keyword::Flying));
    }
}

/// Spider-Suit: "Equipped creature gets +2/+2 and is a Spider Hero in
/// addition to its other types. Equip {3}"
#[test]
fn spider_suit_makes_a_spider_hero() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .attached(P0, &SPIDER_SUIT, P0, &SAVANNAH_LIONS)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(4), Some(3)));
    let c = s.characteristics(lions).unwrap();
    for t in ["Cat", "Spider", "Hero"] {
        assert!(c.has_subtype(t), "{t}");
    }
}

/// Steel Wrecking Ball: "When this artifact enters, it deals 5 damage to
/// target creature." and "{1}{R}, Discard this card: Destroy target
/// artifact."
#[test]
fn steel_wrecking_ball_hits_a_creature_or_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[STEEL_WRECKING_BALL])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB, HOT_DOG_CART])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STEEL_WRECKING_BALL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());

    let s = Scenario::new()
        .hand(P0, &[STEEL_WRECKING_BALL])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[HOT_DOG_CART, BEAR_CUB])
        .build();
    let ball = s.find_in_hand(P0, &STEEL_WRECKING_BALL).unwrap();
    let cart = s.find_on_battlefield(P1, &HOT_DOG_CART).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let index = ability_index(&s, ball, "Destroy target artifact");
    assert!(
        activate(
            &s,
            P0,
            ball,
            index,
            vec![Target::Object(cub)],
            Payment::tap(&mountains)
        )
        .is_err(),
        "not an artifact"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ball,
            index,
            vec![Target::Object(cart)],
            Payment::tap(&mountains),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &STEEL_WRECKING_BALL).is_some());
    assert!(s.find_in_graveyard(P1, &HOT_DOG_CART).is_some());
}

/// Subway Train: "When this Vehicle enters, you may pay {G}. If you do,
/// search your library for a basic land card, reveal it, put it into your
/// hand, then shuffle. Crew 2"
#[test]
fn subway_train_pays_green_for_a_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[SUBWAY_TRAIN])
        .battlefield(P0, &[FOREST, PLAINS, PLAINS])
        .library(P0, &[SAVANNAH_LIONS, ISLAND])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(&s, P0, &SUBWAY_TRAIN, vec![], Payment::tap(&plains)));
    let train = s.find_on_battlefield(P0, &SUBWAY_TRAIN).unwrap();
    assert!(!s.is_creature(train), "a Vehicle until crewed");
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(Payment::tap(&[forest])));
    let island = in_library(&paid, P0, &ISLAND);
    let paid = choose(&paid, P0, vec![island]);
    assert!(paid.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(paid.player(P0).library.len(), 1);
    let declined = pay(&s, P0, None);
    assert!(declined.player(P0).hand.is_empty());
    assert!(declined.pending.is_none());
}
