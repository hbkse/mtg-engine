//! Behaviour tests for the green Phyrexia: All Will Be One (ONE) cards:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn total_toxic(s: &GameState, id: ObjectId) -> i32 {
    s.evaluate_amount(
        &Amount::Quantity {
            of: Objects::This,
            what: Quantity::TotalToxicValue,
        },
        P0,
        Some(id),
    )
}

/// Plague Nurse: toxic 2; its ability gives each other creature you
/// control with toxic another toxic 1 (total toxic value adds up, rule
/// 702.164b), not creatures without toxic, not itself; once each turn.
#[test]
fn plague_nurse_gives_other_toxic_creatures_another_toxic_1() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAGUE_NURSE, JAWBONE_DUELIST, BEAR_CUB])
        .mana(P0, ManaType::Green, 6)
        .build();
    let nurse = s.find_on_battlefield(P0, &PLAGUE_NURSE).unwrap();
    let duelist = s.find_on_battlefield(P0, &JAWBONE_DUELIST).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&activate(&s, P0, nurse, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(total_toxic(&s, duelist), 2);
    assert_eq!(total_toxic(&s, nurse), 2);
    assert_eq!(total_toxic(&s, cub), 0);
    assert!(
        activate(&s, P0, nurse, 1, vec![], Payment::from_pool()).is_err(),
        "only once each turn"
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[duelist], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).poison(), 4, "toxic 2 in each damage step");
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(total_toxic(&s, duelist), 1, "until end of turn");
}

/// Goliath Hatchery: two 3/3 Phyrexian Beasts with toxic 1 as it enters.
#[test]
fn goliath_hatchery_makes_two_toxic_beasts() {
    let s = Scenario::new()
        .hand(P0, &[GOLIATH_HATCHERY])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOLIATH_HATCHERY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let beasts = s.objects_matching(
        &ObjectFilter::creature().subtype("Beast").with_toxic(),
        P0,
        None,
    );
    assert_eq!(beasts.len(), 2);
    assert_eq!(
        (s.power(beasts[0]), s.toughness(beasts[0])),
        (Some(3), Some(3))
    );
    assert_eq!(total_toxic(&s, beasts[0]), 1);
}

/// To P0's next upkeep, with P1 at `poison` poison counters.
fn hatchery_upkeep(poison: u32) -> GameState {
    let mut s = Scenario::new()
        .battlefield(P0, &[GOLIATH_HATCHERY, PLAGUE_NURSE, JAWBONE_DUELIST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    s.player_mut(P1).set_poison(poison);
    advance_until(&s, |s| {
        s.turn.number == 3 && (s.turn.step == Step::Upkeep || s.pending.is_some())
    })
}

/// Goliath Hatchery: corrupted: at your upkeep, choose a creature you
/// control, then draw cards equal to its total toxic value.
#[test]
fn goliath_hatchery_draws_the_chosen_creatures_total_toxic_value() {
    let s = hatchery_upkeep(3);
    let nurse = s.find_on_battlefield(P0, &PLAGUE_NURSE).unwrap();
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![nurse]);
    assert_eq!(s.player(P0).hand.len(), hand + 2, "Plague Nurse's toxic 2");
}

/// Goliath Hatchery: no opponent with three poison counters, no trigger.
#[test]
fn goliath_hatchery_needs_a_corrupted_opponent() {
    let s = hatchery_upkeep(2);
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty());
}

/// Nissa, Ascended Animist: "Compleated ({G/P} can be paid with {G} or 2
/// life. For each {G/P} paid with life, this planeswalker enters with two
/// fewer loyalty counters.)" and "+1: Create an X/X green Phyrexian Horror
/// creature token, where X is Nissa's loyalty."
#[test]
fn nissa_ascended_animist_enters_with_fewer_loyalty_for_each_symbol_paid_with_life() {
    let cast_nissa = |life: u32| {
        let s = Scenario::new()
            .mana(P0, ManaType::Green, 7 - life)
            .hand(P0, &[NISSA_ASCENDED_ANIMIST])
            .build();
        let paid = Payment {
            phyrexian_life: life,
            ..Payment::from_pool()
        };
        resolve_top(&try_cast(&s, P0, &NISSA_ASCENDED_ANIMIST, vec![], paid).unwrap())
    };
    let loyalty = |s: &GameState| {
        let nissa = s.find_on_battlefield(P0, &NISSA_ASCENDED_ANIMIST).unwrap();
        s.object(nissa).unwrap().counter(&CounterKind::Loyalty)
    };
    assert_eq!(loyalty(&cast_nissa(0)), 7);
    assert_eq!(loyalty(&cast_nissa(1)), 5);
    let both = cast_nissa(2);
    assert_eq!(both.player(P0).life, 16);
    assert_eq!(loyalty(&both), 3, "7 - 2 × 2");
    // +1: an X/X Horror, X her loyalty after the +1.
    let nissa = both
        .find_on_battlefield(P0, &NISSA_ASCENDED_ANIMIST)
        .unwrap();
    let plus = ability_index(&both, nissa, "+1:");
    let s = resolve_top(&activate(&both, P0, nissa, plus, vec![], Payment::default()).unwrap());
    let horror = s
        .find_on_battlefield_named(P0, "Phyrexian Horror Token")
        .expect("a Horror");
    assert_eq!((s.power(horror), s.toughness(horror)), (Some(4), Some(4)));
}

/// Nissa, Ascended Animist: "−7: Until end of turn, creatures you control
/// get +1/+1 for each Forest you control and gain trample."
#[test]
fn nissa_ascended_animist_pumps_your_creatures_for_each_forest() {
    let s = Scenario::new()
        .battlefield(P0, &[NISSA_ASCENDED_ANIMIST, FOREST, FOREST, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let nissa = s.find_on_battlefield(P0, &NISSA_ASCENDED_ANIMIST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ultimate = ability_index(&s, nissa, "−7:");
    let s = resolve_top(&activate(&s, P0, nissa, ultimate, vec![], Payment::default()).unwrap());
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert_eq!(s.power(theirs), Some(2));
}

/// Viral Spawning: "Create a 3/3 green Phyrexian Beast creature token with
/// toxic 1." and "Corrupted — As long as an opponent has three or more
/// poison counters and this card is in your graveyard, it has flashback
/// {2}{G}."
#[test]
fn viral_spawning_has_flashback_only_while_an_opponent_is_corrupted() {
    let board = |poison: u32| {
        let mut s = Scenario::new()
            .battlefield(P0, &[FOREST, FOREST, FOREST])
            .graveyard(P0, &[VIRAL_SPAWNING])
            .build();
        s.player_mut(P1).set_poison(poison);
        s
    };
    let flashback = |s: &GameState| {
        let card = s.find_in_graveyard(P0, &VIRAL_SPAWNING).unwrap();
        let forests = s.find_all_on_battlefield(P0, &FOREST);
        cast_from(
            s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::tap(&forests)
            },
        )
    };
    let two = board(2);
    let card = two.find_in_graveyard(P0, &VIRAL_SPAWNING).unwrap();
    assert!(!queries::can_cast(&two, card, false, None));
    assert!(flashback(&two).is_err());
    let three = board(3);
    let card = three.find_in_graveyard(P0, &VIRAL_SPAWNING).unwrap();
    assert!(queries::can_cast(&three, card, false, None));
    let s = resolve_top(&flashback(&three).unwrap());
    let beast = s
        .find_on_battlefield_named(P0, "Phyrexian Beast Token")
        .expect("a Beast");
    assert_eq!((s.power(beast), s.toughness(beast)), (Some(3), Some(3)));
    assert!(s.find_in_graveyard(P0, &VIRAL_SPAWNING).is_none(), "exiled");
}

fn oil_counter() -> CounterKind {
    CounterKind::Named("oil".into())
}

fn oil_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&oil_counter())
}

/// Answers a pending proliferate choosing `targets`; with none to choose
/// the engine may not ask at all.
fn proliferate_choosing(s: &GameState, targets: Vec<Target>) -> GameState {
    match s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Proliferate { .. },
            ..
        }) => choose_targets(s, P0, targets),
        _ => s.clone(),
    }
}

/// The first card with this oracle id in P0's library.
fn in_library(s: &GameState, card: &OracleId) -> Option<ObjectId> {
    s.player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.objects[id].card.oracle_id.as_ref() == Some(card))
}

/// Casts a creature or sorcery from hand with the pool and resolves it.
fn cast_and_resolve(s: &GameState, card: &OracleId) -> GameState {
    resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()))
}

/// Casts an Equipment with For Mirrodin! from hand and resolves the spell
/// and the trigger: the Equipment and its Rebel.
fn equipment_with_rebel(s: &GameState, card: &OracleId) -> (GameState, ObjectId, ObjectId) {
    let s = resolve_top(&cast_and_resolve(s, card));
    let equipment = s.find_on_battlefield(P0, card).unwrap();
    let rebel = s.object(equipment).unwrap().attached_to.expect("attached");
    assert_eq!(s.characteristics(rebel).unwrap().name, "Rebel Token");
    (s, equipment, rebel)
}

/// Adaptive Sporesinger: "When this creature enters, choose one — Target
/// creature gets +2/+2 and gains vigilance until end of turn; or
/// proliferate."
#[test]
fn adaptive_sporesinger_pumps_a_creature_or_proliferates() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[ADAPTIVE_SPORESINGER])
        .mana(P0, ManaType::Green, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_and_resolve(&s, &ADAPTIVE_SPORESINGER);
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let pumped = option(&s, P0, 0);
    let pumped = resolve_top(&choose_targets(&pumped, P0, vec![Target::Object(cub)]));
    assert_eq!(
        (pumped.power(cub), pumped.toughness(cub)),
        (Some(5), Some(5))
    );
    assert!(pumped.has_keyword(cub, Keyword::Vigilance));
    let s = resolve_top(&option(&s, P0, 1));
    let s = proliferate_choosing(&s, vec![Target::Object(cub)]);
    assert_eq!(s.power(cub), Some(4), "another +1/+1 counter");
    assert!(!s.has_keyword(cub, Keyword::Vigilance));
}

/// Armored Scrapgorger: "{T}: Add one mana of any color." and "Whenever
/// this creature becomes tapped, exile target card from a graveyard and put
/// an oil counter on this creature." and +3/+0 with three or more oil.
#[test]
fn armored_scrapgorger_exiles_a_card_and_grows_with_oil() {
    let s = Scenario::new()
        .battlefield(P0, &[ARMORED_SCRAPGORGER])
        .graveyard(P1, &[BEAR_CUB])
        .counters(P0, &ARMORED_SCRAPGORGER, oil_counter(), 2)
        .build();
    let scrap = s.find_on_battlefield(P0, &ARMORED_SCRAPGORGER).unwrap();
    let card = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    assert_eq!(s.power(scrap), Some(0));
    let mana = s
        .abilities_of(scrap)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate_for_mana(&s, P0, scrap, mana, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    let s = choose_targets(&s, P0, vec![Target::Object(card)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none(), "exiled");
    assert_eq!(oil_on(&s, scrap), 3);
    assert_eq!((s.power(scrap), s.toughness(scrap)), (Some(3), Some(3)));
}

/// Bloated Contaminator: trample, toxic 1, and proliferate when it deals
/// combat damage to a player.
#[test]
fn bloated_contaminator_proliferates_on_combat_damage_to_a_player() {
    let mut s = Scenario::new()
        .battlefield(P0, &[BLOATED_CONTAMINATOR, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    s.player_mut(P1).set_poison(2);
    let contaminator = s.find_on_battlefield(P0, &BLOATED_CONTAMINATOR).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[contaminator], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P1).poison(), 3, "toxic 1");
    let s = resolve_top(&s);
    let s = proliferate_choosing(&s, vec![Target::Object(cub), Target::Player(P1)]);
    assert_eq!(s.player(P1).poison(), 4, "proliferated");
    assert_eq!(s.power(cub), Some(4));
}

/// Branchblight Stalker: toxic 2.
#[test]
fn branchblight_stalker_has_toxic_2() {
    let s = Scenario::new()
        .battlefield(P0, &[BRANCHBLIGHT_STALKER])
        .build();
    let stalker = s.find_on_battlefield(P0, &BRANCHBLIGHT_STALKER).unwrap();
    assert_eq!(total_toxic(&s, stalker), 2);
    assert_eq!((s.power(stalker), s.toughness(stalker)), (Some(3), Some(1)));
}

/// Cankerbloom: "{1}, Sacrifice this creature: Choose one — Destroy target
/// artifact; destroy target enchantment; or proliferate."
#[test]
fn cankerbloom_destroys_an_artifact_an_enchantment_or_proliferates() {
    let s = Scenario::new()
        .battlefield(P0, &[CANKERBLOOM, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[GOLDWARDENS_HELM, GOLIATH_HATCHERY])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bloom = s.find_on_battlefield(P0, &CANKERBLOOM).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let helm = s.find_on_battlefield(P1, &GOLDWARDENS_HELM).unwrap();
    let enchantment = s.find_on_battlefield(P1, &GOLIATH_HATCHERY).unwrap();
    let go = |mode: usize, targets: Vec<Target>| {
        resolve_top(
            &apply(
                &s,
                GameAction::activate(P0, bloom, 0)
                    .mode(mode)
                    .targets(targets)
                    .payment(Payment::from_pool())
                    .build(),
                &ApplyFlags::NONE,
            )
            .unwrap(),
        )
    };
    let artifact = go(0, vec![Target::Object(helm)]);
    assert!(
        artifact
            .find_on_battlefield(P1, &GOLDWARDENS_HELM)
            .is_none()
    );
    assert!(
        artifact.find_on_battlefield(P0, &CANKERBLOOM).is_none(),
        "sacrificed"
    );
    let aura = go(1, vec![Target::Object(enchantment)]);
    assert!(aura.find_on_battlefield(P1, &GOLIATH_HATCHERY).is_none());
    assert!(
        apply(
            &s,
            GameAction::activate(P0, bloom, 0)
                .mode(0)
                .targets(vec![Target::Object(enchantment)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "an enchantment isn't an artifact"
    );
    let proliferated = proliferate_choosing(&go(2, vec![]), vec![Target::Object(cub)]);
    assert_eq!(proliferated.power(cub), Some(4));
}

/// Carnivorous Canopy: "Destroy target artifact, enchantment, or creature
/// with flying. If that permanent's mana value was 3 or less, proliferate."
#[test]
fn carnivorous_canopy_destroys_and_proliferates_for_cheap_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[GOLDWARDENS_HELM, GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[CARNIVOROUS_CANOPY])
        .mana(P0, ManaType::Green, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let helm = s.find_on_battlefield(P1, &GOLDWARDENS_HELM).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let target = |t: ObjectId| {
        try_cast(
            &s,
            P0,
            &CARNIVOROUS_CANOPY,
            vec![Target::Object(t)],
            Payment::from_pool(),
        )
    };
    assert!(target(bears).is_err(), "a creature without flying");
    // Mana value 3: proliferate.
    let cheap = resolve_top(&target(helm).unwrap());
    assert!(cheap.find_on_battlefield(P1, &GOLDWARDENS_HELM).is_none());
    let cheap = proliferate_choosing(&cheap, vec![Target::Object(cub)]);
    assert_eq!(cheap.power(cub), Some(4));
    // Mana value 5: just destroyed.
    let dear = resolve_top(&target(angel).unwrap());
    assert!(dear.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(!matches!(
        dear.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Proliferate { .. },
            ..
        })
    ));
    assert_eq!(dear.power(cub), Some(3));
}

/// Conduit of Worlds: "You may play lands from your graveyard."
#[test]
fn conduit_of_worlds_plays_lands_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[CONDUIT_OF_WORLDS])
        .graveyard(P0, &[FOREST, GRIZZLY_BEARS])
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let played = act(&s, GameAction::play_land(P0, forest).build());
    assert!(played.find_on_battlefield(P0, &FOREST).is_some());
}

/// Conduit of Worlds: "{T}: Choose target nonland permanent card in your
/// graveyard. If you haven't cast a spell this turn, you may cast that
/// card. If you do, you can't cast additional spells this turn. Activate
/// only as a sorcery."
#[test]
fn conduit_of_worlds_casts_a_permanent_card_and_then_no_more_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[CONDUIT_OF_WORLDS])
        .graveyard(P0, &[FOREST, GRIZZLY_BEARS])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let conduit = s.find_on_battlefield(P0, &CONDUIT_OF_WORLDS).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, conduit, "{T}: Choose target nonland");
    // A land card isn't a legal target.
    assert!(
        activate(
            &s,
            P0,
            conduit,
            i,
            vec![Target::Object(forest)],
            Payment::default()
        )
        .is_err()
    );
    let s = activate(
        &s,
        P0,
        conduit,
        i,
        vec![Target::Object(bears)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { .. },
            ..
        })
    ));
    let s = cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1);
    assert!(
        try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err(),
        "can't cast additional spells this turn"
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Conduit of Worlds: declining the cast casts nothing and leaves later
/// spells castable; after a spell was cast this turn the ability does
/// nothing.
#[test]
fn conduit_of_worlds_needs_a_turn_without_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[CONDUIT_OF_WORLDS])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let conduit = s.find_on_battlefield(P0, &CONDUIT_OF_WORLDS).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, conduit, "{T}: Choose target nonland");
    // Declined: nothing cast, later spells allowed.
    let declined = resolve_top(
        &activate(
            &s,
            P0,
            conduit,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let declined = option(&declined, P0, 0);
    assert!(declined.stack.is_empty());
    assert!(try_cast(&declined, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_ok());
    // A spell was cast first: no offer.
    let cast_first = cast_and_resolve(&s, &BEAR_CUB);
    let after = resolve_top(
        &activate(
            &cast_first,
            P0,
            conduit,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!matches!(
        after.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { .. },
            ..
        })
    ));
    assert!(after.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Contagious Vorrac: "look at the top four cards of your library. You may
/// reveal a land card from among them and put it into your hand. Put the
/// rest on the bottom ... If you didn't put a card into your hand this
/// way, proliferate."
#[test]
fn contagious_vorrac_takes_a_land_or_proliferates() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[CONTAGIOUS_VORRAC])
        .library(P0, &[BEAR_CUB, FOREST, BEAR_CUB, BEAR_CUB, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_and_resolve(&s, &CONTAGIOUS_VORRAC));
    let forest = in_library(&s, &FOREST).unwrap();
    // Take the land: no proliferate.
    let took = choose(&s, P0, vec![forest]);
    assert!(took.find_in_hand(P0, &FOREST).is_some());
    assert!(!matches!(
        took.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Proliferate { .. },
            ..
        })
    ));
    assert_eq!(took.power(cub), Some(3));
    // Decline it: proliferate.
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_hand(P0, &FOREST).is_none());
    let declined = proliferate_choosing(&declined, vec![Target::Object(cub)]);
    assert_eq!(declined.power(cub), Some(4));
}

/// Contagious Vorrac: no land among the top four, so it proliferates.
#[test]
fn contagious_vorrac_proliferates_with_no_land_to_take() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[CONTAGIOUS_VORRAC])
        .library(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Nothing to choose, so nothing is asked.
    let s = resolve_top(&cast_and_resolve(&s, &CONTAGIOUS_VORRAC));
    let s = proliferate_choosing(&s, vec![Target::Object(cub)]);
    assert_eq!(s.power(cub), Some(4));
}

/// Copper Longlegs: reach; "{1}{G}, Sacrifice this creature: Proliferate."
#[test]
fn copper_longlegs_sacrifices_to_proliferate() {
    let s = Scenario::new()
        .battlefield(P0, &[COPPER_LONGLEGS, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let legs = s.find_on_battlefield(P0, &COPPER_LONGLEGS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(legs, Keyword::Reach));
    let i = ability_index(&s, legs, "Sacrifice this creature");
    let s = resolve_top(&activate(&s, P0, legs, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &COPPER_LONGLEGS).is_none());
    let s = proliferate_choosing(&s, vec![Target::Object(cub)]);
    assert_eq!(s.power(cub), Some(4));
}

/// Evolved Spinoderm: "This creature enters with four oil counters on it."
/// Trample with two or fewer oil counters, otherwise hexproof.
#[test]
fn evolved_spinoderm_has_hexproof_until_it_has_two_or_fewer_oil_counters() {
    let s = Scenario::new()
        .hand(P0, &[EVOLVED_SPINODERM])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = cast_and_resolve(&s, &EVOLVED_SPINODERM);
    let spinoderm = s.find_on_battlefield(P0, &EVOLVED_SPINODERM).unwrap();
    assert_eq!(oil_on(&s, spinoderm), 4);
    assert!(s.has_keyword(spinoderm, Keyword::Hexproof));
    assert!(!s.has_keyword(spinoderm, Keyword::Trample));
    let three = Scenario::new()
        .battlefield(P0, &[EVOLVED_SPINODERM])
        .counters(P0, &EVOLVED_SPINODERM, oil_counter(), 3)
        .build();
    let id = three.find_on_battlefield(P0, &EVOLVED_SPINODERM).unwrap();
    assert!(three.has_keyword(id, Keyword::Hexproof));
    let two = Scenario::new()
        .battlefield(P0, &[EVOLVED_SPINODERM])
        .counters(P0, &EVOLVED_SPINODERM, oil_counter(), 2)
        .build();
    let id = two.find_on_battlefield(P0, &EVOLVED_SPINODERM).unwrap();
    assert!(two.has_keyword(id, Keyword::Trample));
    assert!(!two.has_keyword(id, Keyword::Hexproof));
}

/// Evolved Spinoderm: "At the beginning of your upkeep, remove an oil
/// counter from this creature. Then if it has no oil counters on it,
/// sacrifice it."
#[test]
fn evolved_spinoderm_is_sacrificed_when_its_last_oil_counter_goes() {
    let upkeep = |oil: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[EVOLVED_SPINODERM])
            .counters(P0, &EVOLVED_SPINODERM, oil_counter(), oil)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.number == 3 && (s.turn.step == Step::Upkeep || s.pending.is_some())
        });
        resolve_top(&s)
    };
    let two = upkeep(2);
    let id = two.find_on_battlefield(P0, &EVOLVED_SPINODERM).unwrap();
    assert_eq!(oil_on(&two, id), 1);
    assert!(
        upkeep(1)
            .find_on_battlefield(P0, &EVOLVED_SPINODERM)
            .is_none()
    );
}

/// Evolving Adaptive: enters with an oil counter, +1/+1 for each oil
/// counter, and gets another when a creature with greater power or
/// toughness enters under your control.
#[test]
fn evolving_adaptive_grows_when_a_bigger_creature_enters() {
    let s = Scenario::new()
        .hand(P0, &[EVOLVING_ADAPTIVE, BEAR_CUB, BEAR_CUB])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = cast_and_resolve(&s, &EVOLVING_ADAPTIVE);
    let adaptive = s.find_on_battlefield(P0, &EVOLVING_ADAPTIVE).unwrap();
    assert_eq!(oil_on(&s, adaptive), 1);
    assert_eq!(
        (s.power(adaptive), s.toughness(adaptive)),
        (Some(1), Some(1))
    );
    // A 2/2 enters: greater than 1/1.
    let s = cast_and_resolve(&s, &BEAR_CUB);
    let s = resolve_top(&s);
    assert_eq!(oil_on(&s, adaptive), 2);
    assert_eq!(
        (s.power(adaptive), s.toughness(adaptive)),
        (Some(2), Some(2))
    );
    // Another 2/2: not greater than a 2/2.
    let s = cast_and_resolve(&s, &BEAR_CUB);
    assert!(s.stack.is_empty(), "no trigger: {:?}", s.stack);
    assert_eq!(oil_on(&s, adaptive), 2);
}

/// Expand the Sphere: "Put up to two land cards from among them onto the
/// battlefield tapped ... If you put fewer than two lands onto the
/// battlefield this way, proliferate a number of times equal to the
/// difference."
#[test]
fn expand_the_sphere_proliferates_for_each_land_short_of_two() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
            .hand(P0, &[EXPAND_THE_SPHERE])
            .library(
                P0,
                &[
                    FOREST, BEAR_CUB, FOREST, BEAR_CUB, BEAR_CUB, BEAR_CUB, ISLAND,
                ],
            )
            .mana(P0, ManaType::Green, 4)
            .build()
    };
    let cub = |s: &GameState| s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lands = |s: &GameState| s.find_all_on_battlefield(P0, &FOREST).len();
    let proliferate = |s: GameState| {
        let c = cub(&s);
        proliferate_choosing(&s, vec![Target::Object(c)])
    };
    let s = cast_and_resolve(&setup(), &EXPAND_THE_SPHERE);
    let forests: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Forest")
        .collect();
    // Two lands: no proliferate.
    let two = choose(&s, P0, forests.clone());
    assert_eq!(lands(&two), 2);
    assert_eq!(two.power(cub(&two)), Some(3));
    // One land: proliferate once.
    let one = proliferate(choose(&s, P0, vec![forests[0]]));
    assert_eq!(lands(&one), 1);
    assert_eq!(one.power(cub(&one)), Some(4));
    // None: proliferate twice.
    let none = proliferate(proliferate(choose(&s, P0, vec![])));
    assert_eq!(lands(&none), 0);
    assert_eq!(none.power(cub(&none)), Some(5));
    let tapped = s.find_all_on_battlefield(P0, &FOREST);
    assert!(tapped.is_empty());
    assert!(
        two.find_all_on_battlefield(P0, &FOREST)
            .iter()
            .all(|id| two.object(*id).unwrap().tapped)
    );
}

/// Green Sun's Twilight: X = 1 reveals two cards; a creature card and a
/// land card go to your hand and the rest on the bottom.
#[test]
fn green_suns_twilight_takes_a_creature_and_a_land() {
    let s = Scenario::new()
        .hand(P0, &[GREEN_SUNS_TWILIGHT])
        .library(P0, &[BEAR_CUB, FOREST, GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &GREEN_SUNS_TWILIGHT,
        vec![],
        1,
        Payment::from_pool(),
    ));
    let cub = in_library(&s, &BEAR_CUB).unwrap();
    let forest = in_library(&s, &FOREST).unwrap();
    // Two cards revealed: Bear Cub and Forest. "Choose a creature card
    // and/or a land card": one or both, not neither.
    let none = GameAction::ChooseObjects {
        player: P0,
        objects: vec![],
    };
    assert!(apply(&s, none, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![cub, forest]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none(), "not revealed");
}

/// Green Sun's Twilight: with X 5 or more both chosen cards go onto the
/// battlefield or both into your hand, your choice.
#[test]
fn green_suns_twilight_with_x_of_five_may_put_them_onto_the_battlefield() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[GREEN_SUNS_TWILIGHT])
            .library(
                P0,
                &[
                    BEAR_CUB,
                    FOREST,
                    ISLAND,
                    ISLAND,
                    ISLAND,
                    ISLAND,
                    GRIZZLY_BEARS,
                ],
            )
            .mana(P0, ManaType::Green, 6)
            .build()
    };
    let chosen = |hand: bool| {
        let s = resolve_top(&cast_x(
            &setup(),
            P0,
            &GREEN_SUNS_TWILIGHT,
            vec![],
            5,
            Payment::from_pool(),
        ));
        let cub = in_library(&s, &BEAR_CUB).unwrap();
        let forest = in_library(&s, &FOREST).unwrap();
        let s = choose(&s, P0, vec![cub, forest]);
        option(&s, P0, if hand { 1 } else { 0 })
    };
    let battlefield = chosen(false);
    assert!(battlefield.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(battlefield.find_on_battlefield(P0, &FOREST).is_some());
    let hand = chosen(true);
    assert!(hand.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(hand.find_in_hand(P0, &FOREST).is_some());
}

/// Ichorspit Basilisk: deathtouch and toxic 1.
#[test]
fn ichorspit_basilisk_has_deathtouch_and_toxic_1() {
    let s = Scenario::new()
        .battlefield(P0, &[ICHORSPIT_BASILISK])
        .build();
    let id = s.find_on_battlefield(P0, &ICHORSPIT_BASILISK).unwrap();
    assert!(s.has_keyword(id, Keyword::Deathtouch));
    assert_eq!(total_toxic(&s, id), 1);
}

/// Incubation Sac: "This artifact enters with three oil counters on it."
/// and "{4}, {T}, Remove an oil counter from this artifact: Create a 3/3
/// colorless Phyrexian Golem artifact creature token. Activate only as a
/// sorcery."
#[test]
fn incubation_sac_makes_golems_for_oil_counters() {
    let s = Scenario::new()
        .hand(P0, &[INCUBATION_SAC])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = cast_and_resolve(&s, &INCUBATION_SAC);
    let sac = s.find_on_battlefield(P0, &INCUBATION_SAC).unwrap();
    assert_eq!(oil_on(&s, sac), 3);
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Green, 4);
    let i = ability_index(&s, sac, "Create a 3/3");
    let s = resolve_top(&activate(&s, P0, sac, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(oil_on(&s, sac), 2);
    let golem = s
        .find_on_battlefield_named(P0, "Phyrexian Golem Token")
        .unwrap();
    assert_eq!((s.power(golem), s.toughness(golem)), (Some(3), Some(3)));
    // Tapped now, and with no oil left it can't be activated at all.
    let empty = Scenario::new()
        .battlefield(P0, &[INCUBATION_SAC])
        .mana(P0, ManaType::Green, 4)
        .build();
    let id = empty.find_on_battlefield(P0, &INCUBATION_SAC).unwrap();
    assert!(activate(&empty, P0, id, i, vec![], Payment::from_pool()).is_err());
}

/// Infectious Bite: "Target creature you control deals damage equal to its
/// power to target creature you don't control. Each opponent gets a poison
/// counter."
#[test]
fn infectious_bite_deals_damage_and_poisons_each_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[INFECTIOUS_BITE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &INFECTIOUS_BITE,
            vec![Target::Object(giant), Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "the second target must be a creature you don't control"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &INFECTIOUS_BITE,
        vec![Target::Object(giant), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.object(giant).unwrap().damage, 0, "a bite, not a fight");
    assert_eq!(s.player(P1).poison(), 1);
}

/// Lattice-Blade Mantis: "Whenever this creature attacks, you may remove an
/// oil counter from it. If you do, untap it and it gets +1/+1 until end of
/// turn."
#[test]
fn lattice_blade_mantis_removes_oil_to_untap_and_grow() {
    let attack_with = |yes: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[LATTICE_BLADE_MANTIS])
            .counters(P0, &LATTICE_BLADE_MANTIS, oil_counter(), 2)
            .build();
        let mantis = s.find_on_battlefield(P0, &LATTICE_BLADE_MANTIS).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[mantis], P1);
        let s = resolve_top(&s);
        (option(&s, P0, usize::from(yes)), mantis)
    };
    let (yes, mantis) = attack_with(true);
    assert_eq!(oil_on(&yes, mantis), 1);
    assert!(!yes.object(mantis).unwrap().tapped);
    assert_eq!(
        (yes.power(mantis), yes.toughness(mantis)),
        (Some(5), Some(4))
    );
    let (no, mantis) = attack_with(false);
    assert_eq!(oil_on(&no, mantis), 2);
    assert!(no.object(mantis).unwrap().tapped);
    assert_eq!(no.power(mantis), Some(4));
}

/// Maze's Mantle: "Flash", "Enchanted creature gets +2/+2" and "When this
/// Aura enters, if enchanted creature has toxic, that creature gains
/// hexproof until end of turn."
#[test]
fn mazes_mantle_gives_hexproof_only_to_a_toxic_creature() {
    let cast_on = |card: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .hand(P0, &[MAZES_MANTLE])
            .mana(P0, ManaType::Green, 3)
            .step(Step::BeginningOfCombat)
            .build();
        let target = s.find_on_battlefield(P0, &card).unwrap();
        let s = cast(
            &s,
            P0,
            &MAZES_MANTLE,
            vec![Target::Object(target)],
            Payment::from_pool(),
        );
        (resolve_top(&resolve_top(&s)), target)
    };
    let (toxic, duelist) = cast_on(JAWBONE_DUELIST);
    assert_eq!(
        (toxic.power(duelist), toxic.toughness(duelist)),
        (Some(3), Some(3))
    );
    assert!(toxic.has_keyword(duelist, Keyword::Hexproof));
    let (plain, bears) = cast_on(GRIZZLY_BEARS);
    assert_eq!(
        (plain.power(bears), plain.toughness(bears)),
        (Some(4), Some(4))
    );
    assert!(!plain.has_keyword(bears, Keyword::Hexproof));
}

/// Noxious Assault: "Creatures you control get +2/+2 until end of turn.
/// Whenever a creature blocks this turn, its controller gets a poison
/// counter."
#[test]
fn noxious_assault_pumps_and_poisons_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[NOXIOUS_ASSAULT])
        .mana(P0, ManaType::Green, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_resolve(&s, &NOXIOUS_ASSAULT);
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    assert_eq!(s.power(bears), Some(2), "only your creatures");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bears, cub);
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).poison(), 1, "the blocker's controller");
    assert_eq!(s.player(P0).poison(), 0);
}

/// Oil-Gorger Troll: "When this creature enters, you gain 3 life. Then if
/// you control a permanent with an oil counter on it, draw a card."
#[test]
fn oil_gorger_troll_draws_only_with_an_oil_counter_permanent() {
    let cast_with = |oil: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[ARMORED_SCRAPGORGER])
            .counters(P0, &ARMORED_SCRAPGORGER, oil_counter(), oil)
            .hand(P0, &[OIL_GORGER_TROLL])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Green, 5)
            .build();
        let s = resolve_top(&cast_and_resolve(&s, &OIL_GORGER_TROLL));
        (s.player(P0).life, s.player(P0).hand.len())
    };
    assert_eq!(cast_with(1), (23, 1), "gained 3, drew a card");
    assert_eq!(cast_with(0), (23, 0), "gained 3, no card");
}

/// Whether `blocker` may block `attacker` (P0 attacks P1 with it).
fn can_block(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[attacker], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    apply(
        &s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

/// Paladin of Predation: toxic 6; "This creature can't be blocked by
/// creatures with power 2 or less."
#[test]
fn paladin_of_predation_cant_be_blocked_by_small_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[PALADIN_OF_PREDATION])
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
        .build();
    let paladin = s.find_on_battlefield(P0, &PALADIN_OF_PREDATION).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(total_toxic(&s, paladin), 6);
    assert!(!can_block(&s, cub, paladin), "power 2");
    assert!(can_block(&s, giant, paladin), "power 3");
}

/// Skyscythe Engulfer: reach, trample; "can't be blocked by creatures with
/// flying."
#[test]
fn skyscythe_engulfer_cant_be_blocked_by_flyers() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYSCYTHE_ENGULFER])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .build();
    let engulfer = s.find_on_battlefield(P0, &SKYSCYTHE_ENGULFER).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(engulfer, Keyword::Reach));
    assert!(s.has_keyword(engulfer, Keyword::Trample));
    assert!(!can_block(&s, angel, engulfer));
    assert!(can_block(&s, cub, engulfer));
}

/// Predation Steward: "This creature enters with two oil counters on it."
/// "{2}{G}, {T}, Remove an oil counter from this creature: Target creature
/// gets +2/+2 until end of turn. Activate only as a sorcery."
#[test]
fn predation_steward_pumps_a_creature_by_removing_oil() {
    let s = Scenario::new()
        .hand(P0, &[PREDATION_STEWARD])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mut s = cast_and_resolve(&s, &PREDATION_STEWARD);
    let steward = s.find_on_battlefield(P0, &PREDATION_STEWARD).unwrap();
    assert_eq!(oil_on(&s, steward), 2);
    // Summoning sick: {T} can't be paid.
    let i = ability_index(&s, steward, "Remove an oil counter");
    assert!(
        activate(
            &s,
            P0,
            steward,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    s.objects.get_mut(&steward).unwrap().summoning_sick = false;
    let s = resolve_top(
        &activate(
            &s,
            P0,
            steward,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(oil_on(&s, steward), 1);
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
}

/// Rustvine Cultivator: "{T}: Put an oil counter on this creature." "{T},
/// Remove an oil counter from this creature: Untap target land."
#[test]
fn rustvine_cultivator_stores_oil_and_untaps_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[RUSTVINE_CULTIVATOR])
        .battlefield_tapped(P0, &[FOREST])
        .build();
    let cultivator = s.find_on_battlefield(P0, &RUSTVINE_CULTIVATOR).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let put = ability_index(&s, cultivator, "Put an oil counter");
    let untap = ability_index(&s, cultivator, "Untap target land");
    // No oil yet: the second can't be paid.
    assert!(
        activate(
            &s,
            P0,
            cultivator,
            untap,
            vec![Target::Object(forest)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(&activate(&s, P0, cultivator, put, vec![], Payment::default()).unwrap());
    assert_eq!(oil_on(&s, cultivator), 1);
    let mut s = s;
    s.objects.get_mut(&cultivator).unwrap().tapped = false;
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cultivator,
            untap,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(oil_on(&s, cultivator), 0);
    assert!(!s.object(forest).unwrap().tapped);
}

/// Ruthless Predation: "Target creature you control gets +1/+2 until end of
/// turn. It fights target creature you don't control."
#[test]
fn ruthless_predation_pumps_then_fights() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[RUTHLESS_PREDATION])
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RUTHLESS_PREDATION,
            vec![Target::Object(cub), Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUTHLESS_PREDATION,
        vec![Target::Object(cub), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(4)));
    assert_eq!(s.object(cub).unwrap().damage, 2);
}

/// Thirsting Roots: "Choose one — Search your library for a basic land
/// card, reveal it, put it into your hand, then shuffle; or proliferate."
#[test]
fn thirsting_roots_searches_or_proliferates() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[THIRSTING_ROOTS])
        .library(P0, &[BEAR_CUB, FOREST, ISLAND])
        .mana(P0, ManaType::Green, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let go = |mode: usize| {
        let cast = cast_mode(
            &s,
            P0,
            &THIRSTING_ROOTS,
            vec![],
            Payment::from_pool(),
            Some(mode),
        );
        resolve_top(&cast)
    };
    let searched = go(0);
    let forest = in_library(&searched, &FOREST).unwrap();
    let searched = choose(&searched, P0, vec![forest]);
    assert!(searched.find_in_hand(P0, &FOREST).is_some());
    let proliferated = proliferate_choosing(&go(1), vec![Target::Object(cub)]);
    assert_eq!(proliferated.power(cub), Some(4));
}

/// Thrun, Breaker of Silence: "can't be the target of nongreen spells your
/// opponents control or abilities from nongreen sources your opponents
/// control." and "During your turn, Thrun has indestructible."
#[test]
fn thrun_resists_nongreen_opposing_spells_and_is_indestructible_on_your_turn() {
    let on_turn_of = |player: PlayerId| {
        Scenario::new()
            .battlefield(P0, &[THRUN_BREAKER_OF_SILENCE])
            .hand(P1, &[LIGHTNING_BOLT, GIANT_GROWTH])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .mana(P1, ManaType::Green, 1)
            .mana(P0, ManaType::Red, 1)
            .active_player(player)
            .build()
    };
    let s = on_turn_of(P1);
    let thrun = s
        .find_on_battlefield(P0, &THRUN_BREAKER_OF_SILENCE)
        .unwrap();
    assert!(
        !s.has_keyword(thrun, Keyword::Indestructible),
        "not your turn"
    );
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(thrun)],
            Payment::from_pool()
        )
        .is_err(),
        "a nongreen opposing spell"
    );
    assert!(
        try_cast(
            &s,
            P1,
            &GIANT_GROWTH,
            vec![Target::Object(thrun)],
            Payment::from_pool()
        )
        .is_ok(),
        "a green spell"
    );
    let mine = on_turn_of(P0);
    let thrun = mine
        .find_on_battlefield(P0, &THRUN_BREAKER_OF_SILENCE)
        .unwrap();
    assert!(
        mine.has_keyword(thrun, Keyword::Indestructible),
        "your turn"
    );
    assert!(
        try_cast(
            &mine,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(thrun)],
            Payment::from_pool()
        )
        .is_ok(),
        "your own spells may target it"
    );
}

/// Thrun, Breaker of Silence: "This spell can't be countered." Trample.
#[test]
fn thrun_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[THRUN_BREAKER_OF_SILENCE])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Green, 5)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &THRUN_BREAKER_OF_SILENCE,
        vec![],
        Payment::from_pool(),
    );
    let thrun_spell = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    // Countering it does nothing (rule 101.2).
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(thrun_spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let thrun = s
        .find_on_battlefield(P0, &THRUN_BREAKER_OF_SILENCE)
        .unwrap();
    assert!(s.has_keyword(thrun, Keyword::Trample));
}

/// Tyrranax Atrocity: haste, toxic 3.
#[test]
fn tyrranax_atrocity_has_haste_and_toxic_3() {
    let s = Scenario::new()
        .hand(P0, &[TYRRANAX_ATROCITY])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = cast_and_resolve(&s, &TYRRANAX_ATROCITY);
    let id = s.find_on_battlefield(P0, &TYRRANAX_ATROCITY).unwrap();
    assert!(s.has_keyword(id, Keyword::Haste));
    assert_eq!(total_toxic(&s, id), 3);
}

/// Tyrranax Rex: "This spell can't be countered." Trample, ward {4}, haste,
/// toxic 4.
#[test]
fn tyrranax_rex_cant_be_countered_and_has_ward_4() {
    let s = Scenario::new()
        .hand(P0, &[TYRRANAX_REX])
        .hand(P1, &[COUNTERSPELL, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 7)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &TYRRANAX_REX, vec![], Payment::from_pool());
    let spell = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    // Countering it does nothing (rule 101.2).
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let rex = s.find_on_battlefield(P0, &TYRRANAX_REX).unwrap();
    for keyword in [Keyword::Trample, Keyword::Haste] {
        assert!(s.has_keyword(rex, keyword));
    }
    assert_eq!(total_toxic(&s, rex), 4);
    assert!(
        s.abilities_of(rex)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref().is_some_and(|x| x.contains("Ward")))),
        "ward {{4}}"
    );
}

/// Tyvar's Stand: "Target creature you control gets +X/+X and gains
/// hexproof and indestructible until end of turn."
#[test]
fn tyvars_stand_pumps_and_protects_your_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[TYVARS_STAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TYVARS_STAND,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &TYVARS_STAND,
        vec![Target::Object(cub)],
        2,
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    assert!(s.has_keyword(cub, Keyword::Hexproof));
    assert!(s.has_keyword(cub, Keyword::Indestructible));
}

/// Unnatural Restoration: "Return target permanent card from your
/// graveyard to your hand. Proliferate."
#[test]
fn unnatural_restoration_returns_a_permanent_card_and_proliferates() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .graveyard(P1, &[HILL_GIANT])
        .hand(P0, &[UNNATURAL_RESTORATION])
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    for bad in [bolt, giant] {
        assert!(
            try_cast(
                &s,
                P0,
                &UNNATURAL_RESTORATION,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err(),
            "an instant, or another player's card"
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNNATURAL_RESTORATION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let s = proliferate_choosing(&s, vec![Target::Object(cub)]);
    assert_eq!(s.power(cub), Some(4));
}

/// Venerated Rotpriest: toxic 1; "Whenever a creature you control becomes
/// the target of a spell, target opponent gets a poison counter."
#[test]
fn venerated_rotpriest_poisons_when_a_spell_targets_your_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[VENERATED_ROTPRIEST, BEAR_CUB, GOLDWARDENS_HELM])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .active_player(P1)
        .build();
    let priest = s.find_on_battlefield(P0, &VENERATED_ROTPRIEST).unwrap();
    assert_eq!(total_toxic(&s, priest), 1);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).poison(), 1);
    assert_eq!(s.player(P0).poison(), 0);
}

/// Venerated Rotpriest: an ability targeting your creature (Equip) isn't a
/// spell.
#[test]
fn venerated_rotpriest_ignores_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[VENERATED_ROTPRIEST, BEAR_CUB, GOLDWARDENS_HELM])
        .mana(P0, ManaType::White, 2)
        .build();
    let helm = s.find_on_battlefield(P0, &GOLDWARDENS_HELM).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, helm, "Equip");
    let s = activate(
        &s,
        P0,
        helm,
        i,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1, "no trigger");
    assert!(s.pending.is_none());
}

/// Venomous Brutalizer: toxic 3; "When this creature enters, you may pay
/// {1}{G}. If you do, proliferate."
#[test]
fn venomous_brutalizer_may_pay_to_proliferate() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
            .hand(P0, &[VENOMOUS_BRUTALIZER])
            .mana(P0, ManaType::Green, 6)
            .build()
    };
    let cub = |s: &GameState| s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_and_resolve(&setup(), &VENOMOUS_BRUTALIZER));
    let brutalizer = s.find_on_battlefield(P0, &VENOMOUS_BRUTALIZER).unwrap();
    assert_eq!(total_toxic(&s, brutalizer), 3);
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    let paid = proliferate_choosing(&paid, vec![Target::Object(cub(&paid))]);
    assert_eq!(paid.power(cub(&paid)), Some(4));
    let declined = pay(&s, P0, None);
    assert_eq!(declined.power(cub(&declined)), Some(3));
}

/// Zopandrel, Hunger Dominus: "At the beginning of each combat, double the
/// power and toughness of each creature you control until end of turn."
#[test]
fn zopandrel_doubles_your_creatures_at_the_start_of_each_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[ZOPANDREL_HUNGER_DOMINUS, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let zop = s
        .find_on_battlefield(P0, &ZOPANDREL_HUNGER_DOMINUS)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(zop, Keyword::Reach));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!((s.power(zop), s.toughness(zop)), (Some(8), Some(12)));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    assert_eq!(s.power(bears), Some(2), "only yours");
}

/// Zopandrel, Hunger Dominus: "{G/P}{G/P}, Sacrifice two other creatures:
/// Put an indestructible counter on Zopandrel."
#[test]
fn zopandrel_sacrifices_two_other_creatures_for_an_indestructible_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[ZOPANDREL_HUNGER_DOMINUS, BEAR_CUB, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let zop = s
        .find_on_battlefield(P0, &ZOPANDREL_HUNGER_DOMINUS)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, zop, "Sacrifice two other creatures");
    let pay_with = |sacrifices: Vec<ObjectId>| {
        activate(
            &s,
            P0,
            zop,
            i,
            vec![],
            Payment {
                additional: sacrifices
                    .into_iter()
                    .map(AdditionalCost::Sacrifice)
                    .collect(),
                ..Payment::from_pool()
            },
        )
    };
    assert!(pay_with(vec![cub]).is_err(), "one isn't two");
    assert!(pay_with(vec![zop, cub]).is_err(), "other creatures");
    assert!(
        pay_with(vec![cub, cub]).is_err(),
        "two different creatures, not one named twice"
    );
    let s = resolve_top(&pay_with(vec![cub, bears]).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(
        s.object(zop)
            .unwrap()
            .counter(&CounterKind::Named("indestructible".into())),
        1
    );
    assert!(s.has_keyword(zop, Keyword::Indestructible));
}

/// Sylvok Battle-Chair: For Mirrodin! and "Equipped creature gets +4/+4 and
/// has trample."
#[test]
fn sylvok_battle_chair_comes_with_a_rebel_and_gives_plus_four_and_trample() {
    let s = Scenario::new()
        .hand(P0, &[SYLVOK_BATTLE_CHAIR])
        .mana(P0, ManaType::Green, 6)
        .build();
    let (s, chair, rebel) = equipment_with_rebel(&s, &SYLVOK_BATTLE_CHAIR);
    assert_eq!((s.power(rebel), s.toughness(rebel)), (Some(6), Some(6)));
    assert!(s.has_keyword(rebel, Keyword::Trample));
    assert_eq!(s.object(chair).unwrap().attached_to, Some(rebel));
}

/// "You may cast that card": an adventurer card as its Adventure too
/// (715.3).
#[test]
fn conduit_of_worlds_casts_an_adventure() {
    let s = Scenario::new()
        .battlefield(P0, &[CONDUIT_OF_WORLDS])
        .graveyard(P0, &[ORDER_OF_MIDNIGHT_ALTER_FATE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let conduit = bf(&s, P0, &CONDUIT_OF_WORLDS);
    let order = s
        .find_in_graveyard(P0, &ORDER_OF_MIDNIGHT_ALTER_FATE)
        .unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, conduit, "{T}: Choose target nonland");
    let on = vec![Target::Object(order)];
    let s = resolve_top(&activate(&s, P0, conduit, i, on, Payment::default()).unwrap());
    let fate = cast_adventure(
        &s,
        P0,
        order,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&fate.unwrap());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.exile.len(), 1);
}
