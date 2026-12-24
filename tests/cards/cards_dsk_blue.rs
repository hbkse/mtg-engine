//! Behaviour tests for the blue Duskmourn: House of Horror (DSK) cards:
//! each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The manifest dread choice pending: the card to manifest among the two
/// looked at, by oracle id.
fn dread_pick(s: &GameState, keep: &OracleId) -> ObjectId {
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { looked, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the manifest dread choice, got {:?}", s.pending);
    };
    *looked
        .iter()
        .find(|id| s.object(**id).unwrap().card.oracle_id.as_ref() == Some(keep))
        .unwrap()
}

/// Paranormal Analyst: "Whenever you manifest dread, put a card you put
/// into your graveyard this way into your hand."
#[test]
fn paranormal_analyst_returns_the_card_manifest_dread_milled() {
    let s = Scenario::new()
        .battlefield(P0, &[PARANORMAL_ANALYST])
        .hand(P0, &[MANIFEST_DREAD])
        .library(P0, &[LIGHTNING_BOLT, BEAR_CUB, ISLAND])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &MANIFEST_DREAD, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let bear = dread_pick(&s, &BEAR_CUB);
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
}

/// Unable to Scream: "Enchanted creature loses all abilities and is a Toy
/// artifact creature with base power and toughness 0/2 in addition to its
/// other types."
#[test]
fn unable_to_scream_makes_a_toy_with_no_abilities() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .attached(P0, &UNABLE_TO_SCREAM, P1, &SERRA_ANGEL)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let c = s.characteristics(angel).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert!(c.has_subtype("Toy") && c.has_subtype("Angel"));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(0), Some(2)));
    assert!(s.abilities_of(angel).is_empty());
}

/// Unable to Scream: "As long as enchanted creature is face down, it can't
/// be turned face up."
#[test]
fn unable_to_scream_keeps_a_face_down_creature_face_down() {
    let manifest = CardDefinition::sorcery(OracleId::new("test-manifest"), "Test Manifest", "{0}")
        .spell(vec![], Effect::manifest_top(1));
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, ISLAND])
        .card_in_hand(P0, manifest)
        .hand(P0, &[UNABLE_TO_SCREAM])
        .library(P0, &[BEAR_CUB, ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Test Manifest").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let bear = *s.battlefield.last().unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = cast(
        &s,
        P0,
        &UNABLE_TO_SCREAM,
        vec![Target::Object(bear)],
        Payment::tap(&islands),
    );
    let s = resolve_top(&s);
    assert!(s.object(bear).unwrap().face_down);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let turned = apply(
        &s,
        GameAction::turn_face_up(P0, bear)
            .payment(Payment::tap(&forests))
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(turned.is_err(), "it can't be turned face up");
}

/// The Tale of Tamiyo: "I, II, III — Mill two cards. If two cards that
/// share a card type were milled this way, draw a card and repeat this
/// process." Two lands share a type (draw, repeat); a creature and an
/// artifact don't (stop).
#[test]
fn the_tale_of_tamiyo_mills_and_draws_while_the_milled_cards_share_a_type() {
    let s = Scenario::new()
        .hand(P0, &[THE_TALE_OF_TAMIYO])
        .mana(P0, ManaType::Blue, 3)
        .library(
            P0,
            &[FOREST, ISLAND, LIGHTNING_BOLT, BEAR_CUB, SOL_RING, PLAINS],
        )
        .build();
    let s = cast(&s, P0, &THE_TALE_OF_TAMIYO, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "chapter I");
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some(), "drew once");
    assert_eq!(s.player(P0).hand.len(), 1);
    for card in [FOREST, ISLAND, BEAR_CUB, SOL_RING] {
        assert!(s.find_in_graveyard(P0, &card).is_some());
    }
    assert_eq!(s.player(P0).library.len(), 1, "Plains");
}

/// The Tale of Tamiyo: "IV — Exile any number of target instant, sorcery,
/// and/or Tamiyo planeswalker cards from your graveyard. Copy them. You may
/// cast any number of the copies." The copies are cast paying their costs.
#[test]
fn the_tale_of_tamiyo_casts_copies_of_exiled_spells_paying_their_costs() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Draw)
        .battlefield(P0, &[THE_TALE_OF_TAMIYO, MOUNTAIN, MOUNTAIN])
        .counters(P0, &THE_TALE_OF_TAMIYO, CounterKind::lore(), 2)
        .graveyard(P0, &[LIGHTNING_BOLT, LAVA_SPIKE, BEAR_CUB])
        .library(P0, &[ISLAND])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.pending.is_some()
    });
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let spike = s.find_in_graveyard(P0, &LAVA_SPIKE).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "not a creature card"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bolt), Target::Object(spike)]);
    let s = resolve_top(&s);
    let copies = match &s.pending {
        Some(Decision::EffectChoice {
            choice:
                EffectChoice::CastOneOfCopies {
                    copies,
                    paying_costs: true,
                    ..
                },
            ..
        }) => copies.clone(),
        other => panic!("expected the copies to cast, got {other:?}"),
    };
    assert_eq!(copies.len(), 2);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = cast_from(
        &s,
        P0,
        copies[0],
        vec![Target::Player(P1)],
        Payment::tap(&mountains[..1]),
    )
    .unwrap();
    // Stop after one: the other copy ceases to exist.
    let s = option(&s, P0, 0);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(
        s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none(),
        "the cards were exiled"
    );
    assert!(s.find_in_graveyard(P0, &LAVA_SPIKE).is_none());
}

/// Central Elevator: "When you unlock this door, search your library for a
/// Room card that doesn't have the same name as a Room you control, reveal
/// it, put it into your hand, then shuffle." A Room you control with
/// Surgical Suite unlocked has that name (rules 709.4a, 709.5), so another
/// Surgical Suite // Hospital Room can't be found; a different Room can.
#[test]
fn central_elevator_finds_a_room_with_a_different_name() {
    let s = Scenario::new()
        .hand(P0, &[CENTRAL_ELEVATOR_PROMISING_STAIRS])
        .battlefield(P0, &[SURGICAL_SUITE_HOSPITAL_ROOM])
        .unlocked(P0, &SURGICAL_SUITE_HOSPITAL_ROOM, &[SplitHalf::Left])
        .library(
            P0,
            &[
                SURGICAL_SUITE_HOSPITAL_ROOM,
                SMOKY_LOUNGE_MISTY_SALON,
                ISLAND,
            ],
        )
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = cast_room_half(
        &s,
        P0,
        &CENTRAL_ELEVATOR_PROMISING_STAIRS,
        SplitHalf::Left,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let suite = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(SURGICAL_SUITE_HOSPITAL_ROOM))
        .unwrap();
    let lounge = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(SMOKY_LOUNGE_MISTY_SALON))
        .unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![suite]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "Surgical Suite shares a name with the Room P0 controls"
    );
    let s = choose(&s, P0, vec![lounge]);
    assert!(s.find_in_hand(P0, &SMOKY_LOUNGE_MISTY_SALON).is_some());
}

/// Promising Stairs: "At the beginning of your upkeep, surveil 1. You win
/// the game if there are eight or more different names among unlocked doors
/// of Rooms you control." With fewer than eight names, only the surveil.
#[test]
fn promising_stairs_surveils_without_eight_names() {
    let s = Scenario::new()
        .step(Step::Untap)
        .battlefield(P0, &[CENTRAL_ELEVATOR_PROMISING_STAIRS])
        .unlocked(P0, &CENTRAL_ELEVATOR_PROMISING_STAIRS, &[SplitHalf::Right])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    // Surveil 1: keep it on top.
    let s = choose(&s, P0, vec![]);
    assert!(!s.is_finished());
}

/// Promising Stairs with eight different names among unlocked doors (four
/// Rooms fully unlocked, each door a name, rule 709.4a): you win. With six
/// (three Rooms), you don't.
#[test]
fn promising_stairs_wins_with_eight_names() {
    let three = Scenario::new()
        .step(Step::Untap)
        .battlefield(
            P0,
            &[
                CENTRAL_ELEVATOR_PROMISING_STAIRS,
                SURGICAL_SUITE_HOSPITAL_ROOM,
                SMOKY_LOUNGE_MISTY_SALON,
            ],
        )
        .unlocked(P0, &CENTRAL_ELEVATOR_PROMISING_STAIRS, &SplitHalf::BOTH)
        .unlocked(P0, &SURGICAL_SUITE_HOSPITAL_ROOM, &SplitHalf::BOTH)
        .unlocked(P0, &SMOKY_LOUNGE_MISTY_SALON, &SplitHalf::BOTH)
        .library(P0, &[ISLAND, ISLAND]);
    let six = advance_until(&three.clone().build(), |s| !s.stack.is_empty());
    let six = choose(&resolve_top(&six), P0, vec![]);
    assert!(!six.is_finished(), "six names aren't eight");

    // A fourth Room with two names of its own.
    let id = OracleId::new("test-room");
    let fourth = CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Test Foyer", "{W}").with_subtypes(&["Room"]),
        CardDefinition::enchantment(id.clone(), "Test Vault", "{U}").with_subtypes(&["Room"]),
    );
    let s = three
        .permanent(P0, fourth)
        .unlocked(P0, &id, &SplitHalf::BOTH)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = choose(&resolve_top(&s), P0, vec![]);
    assert!(s.is_finished());
    assert!(!s.player(P1).in_game(), "P1 lost the game");
}

/// Ghostly Keybearer: "Whenever this creature deals combat damage to a
/// player, unlock a locked door of up to one target Room you control."
#[test]
fn ghostly_keybearer_unlocks_a_door_when_it_connects() {
    let s = Scenario::new()
        .battlefield(P0, &[GHOSTLY_KEYBEARER, SMOKY_LOUNGE_MISTY_SALON])
        .unlocked(P0, &SMOKY_LOUNGE_MISTY_SALON, &[SplitHalf::Left])
        .build();
    let keybearer = s.find_on_battlefield(P0, &GHOSTLY_KEYBEARER).unwrap();
    let room = s
        .find_on_battlefield(P0, &SMOKY_LOUNGE_MISTY_SALON)
        .unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[keybearer], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. })) || !s.stack.is_empty()
    });
    let s = match &s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![Target::Object(room)]),
        _ => s,
    };
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.object(room).unwrap().unlocked, SplitHalf::BOTH.to_vec());
    // Misty Salon's unlock trigger: a 2/2 Spirit (two unlocked doors).
    let s = resolve_top(&s);
    let spirit = *s.battlefield.last().unwrap();
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(2), Some(2)));
}

/// Creeping Peeper: "{T}: Add {U}. Spend this mana only to cast an
/// enchantment spell, unlock a door, or turn a permanent face up." The mana
/// pays an unlock cost (rules 106.6, 116.2m) but not a creature spell.
#[test]
fn creeping_peepers_mana_unlocks_doors_but_doesnt_cast_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[CREEPING_PEEPER, SMOKY_LOUNGE_MISTY_SALON])
        .unlocked(P0, &SMOKY_LOUNGE_MISTY_SALON, &[SplitHalf::Left])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let peeper = s.find_on_battlefield(P0, &CREEPING_PEEPER).unwrap();
    let room = s
        .find_on_battlefield(P0, &SMOKY_LOUNGE_MISTY_SALON)
        .unwrap();
    let s = act(&s, GameAction::activate(P0, peeper, 0).build());
    assert_eq!(s.player(P0).mana_pool.total(), 4);
    // Bear Cub costs {1}{G}: nothing here pays it, and the Peeper's mana
    // can't pay its generic part either.
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(cast_from(&s, P0, bear, vec![], Payment::from_pool()).is_err());
    // Misty Salon's {3}{U}: three unrestricted blue and the Peeper's.
    let s = unlock_door(&s, P0, room, SplitHalf::Right);
    assert!(s.player(P0).mana_pool.is_empty());
}

/// Creeping Peeper's mana can't pay for something else, such as an
/// activated ability's cost.
#[test]
fn creeping_peepers_mana_doesnt_pay_for_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[CREEPING_PEEPER, KEYS_TO_THE_HOUSE])
        .library(P0, &[ISLAND])
        .build();
    let peeper = s.find_on_battlefield(P0, &CREEPING_PEEPER).unwrap();
    let keys = s.find_on_battlefield(P0, &KEYS_TO_THE_HOUSE).unwrap();
    let s = act(&s, GameAction::activate(P0, peeper, 0).build());
    assert!(
        apply(
            &s,
            GameAction::activate(P0, keys, 0).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Entity Tracker: "Eerie — Whenever an enchantment you control enters and
/// whenever you fully unlock a Room, draw a card." A Room entering is an
/// enchantment entering; unlocking its second door fully unlocks it (rule
/// 709.5i): two cards. Unlocking a single door of a fully locked Room
/// isn't a full unlock.
#[test]
fn entity_tracker_draws_for_enchantments_and_full_unlocks() {
    let s = Scenario::new()
        .battlefield(P0, &[ENTITY_TRACKER])
        .hand(P0, &[SMOKY_LOUNGE_MISTY_SALON])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let hand = s.player(P0).hand.len();
    let s = cast_room_half(
        &s,
        P0,
        &SMOKY_LOUNGE_MISTY_SALON,
        SplitHalf::Left,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "eerie: an enchantment entered");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand);
    let room = s
        .find_on_battlefield(P0, &SMOKY_LOUNGE_MISTY_SALON)
        .unwrap();
    let s = unlock_door(&s, P0, room, SplitHalf::Right);
    // Misty Salon's unlock trigger and eerie's full unlock.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

// ----- Helpers --------------------------------------------------------------

/// Whether P1's `blocker` may be declared as a blocker of `attacker`, from
/// the declare-blockers decision.
fn can_block_attacker(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    apply(
        &s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

/// Moves to P0's declare-attackers decision and attacks P1 with `attackers`.
fn attack_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, attackers, P1)
}

/// Answers P0's pending trigger-target decision, refusing the targets in
/// `illegal` first.
fn choose_trigger_target(s: &GameState, legal: ObjectId, illegal: &[ObjectId]) -> GameState {
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    for bad in illegal {
        assert!(
            apply(
                s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(*bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "{bad:?} isn't a legal target"
        );
    }
    choose_targets(s, P0, vec![Target::Object(legal)])
}

/// Clammy Prowler: "Whenever this creature attacks, another target
/// attacking creature can't be blocked this turn." Not itself, not a
/// creature that isn't attacking.
#[test]
fn clammy_prowler_makes_another_attacker_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[CLAMMY_PROWLER, BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let prowler = s.find_on_battlefield(P0, &CLAMMY_PROWLER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let idle = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let flier = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = attack_with(&s, &[prowler, bear]);
    let s = choose_trigger_target(&s, bear, &[prowler, idle, flier]);
    let s = resolve_top(&s);
    assert!(!can_block_attacker(&s, flier, bear), "can't be blocked");
    assert!(can_block_attacker(&s, flier, prowler), "the Prowler can be");
}

/// Daggermaw Megalodon: "Vigilance. Islandcycling {2}".
#[test]
fn daggermaw_megalodon_has_vigilance_and_islandcycles() {
    let s = Scenario::new()
        .battlefield(P0, &[DAGGERMAW_MEGALODON])
        .build();
    let shark = s.find_on_battlefield(P0, &DAGGERMAW_MEGALODON).unwrap();
    let s = attack_with(&s, &[shark]);
    assert!(!s.object(shark).unwrap().tapped, "vigilance");

    let s = Scenario::new()
        .hand(P0, &[DAGGERMAW_MEGALODON])
        .library(P0, &[FOREST, ISLAND, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let shark = s.find_in_hand(P0, &DAGGERMAW_MEGALODON).unwrap();
    let index = s
        .abilities_of(shark)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, shark, index, vec![], Payment::from_pool()).unwrap());
    let island = find_in_library(&s, P0, &ISLAND);
    let s = match island {
        Some(i) if s.pending.is_some() => choose(&s, P0, vec![i]),
        _ => s,
    };
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &DAGGERMAW_MEGALODON).is_some());
}

/// P1 casts Lightning Bolt at P0 (paid from `red` red mana), and P0 answers
/// with `counter` from `blue` blue mana, targeting the Bolt; the answer
/// resolves.
fn bolt_answered_by(counter: &OracleId, blue: u32, red: u32) -> GameState {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(counter))
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P0, &[ISLAND, FOREST, SWAMP])
        .mana(P0, ManaType::Blue, blue)
        .mana(P1, ManaType::Red, red)
        .active_player(P1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        counter,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    resolve_top(&s)
}

/// Don't Make a Sound: "Counter target spell unless its controller pays
/// {2}. If they do, surveil 2." Not paying counters it with no surveil;
/// paying lets it resolve and its caster surveils.
#[test]
fn dont_make_a_sound_counters_unless_two_is_paid_then_surveils() {
    let s = bolt_answered_by(&DONT_MAKE_A_SOUND, 2, 3);
    let countered = pay(&s, P1, None);
    assert!(countered.stack.is_empty());
    assert!(countered.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert!(
        countered.pending.is_none(),
        "no surveil when they don't pay"
    );

    let s = pay(&s, P1, Some(Payment::from_pool()));
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                player: P0,
                choice: EffectChoice::Surveil { .. },
                ..
            })
        ),
        "the caster surveils: {:?}",
        s.pending
    );
    let s = keep_all(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 17, "the Bolt wasn't countered");
}

/// Duskmourn's Domination: "Enchant creature. You control enchanted
/// creature. Enchanted creature gets -3/-0 and loses all abilities."
#[test]
fn duskmourns_domination_steals_and_weakens_the_creature() {
    let s = Scenario::new()
        .hand(P0, &[DUSKMOURNS_DOMINATION])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DUSKMOURNS_DOMINATION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angel).unwrap().controller, P0);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(1), Some(4)));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(!s.has_keyword(angel, Keyword::Vigilance));
}

/// Enduring Curiosity: "Flash. Whenever a creature you control deals combat
/// damage to a player, draw a card. When it dies, if it was a creature,
/// return it to the battlefield under its owner's control. It's an
/// enchantment."
#[test]
fn enduring_curiosity_draws_for_each_creature_that_connects() {
    let s = Scenario::new()
        .battlefield(P0, &[ENDURING_CURIOSITY, BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .build();
    let curiosity = s.find_on_battlefield(P0, &ENDURING_CURIOSITY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let hand = s.player(P0).hand.len();
    let s = attack_with(&s, &[curiosity, bear]);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 2, "one trigger per creature that connected");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).hand.len(), hand + 2);
}

/// Enduring Curiosity dying: it returns as a noncreature enchantment.
#[test]
fn enduring_curiosity_returns_as_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[ENDURING_CURIOSITY])
        .mana(P1, ManaType::Black, 3)
        .hand(P1, &[MURDER])
        .active_player(P1)
        .build();
    let curiosity = s.find_on_battlefield(P0, &ENDURING_CURIOSITY).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(curiosity)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let back = s.find_on_battlefield(P0, &ENDURING_CURIOSITY).unwrap();
    assert!(!s.is_creature(back), "it's an enchantment now");
    assert!(
        s.characteristics(back)
            .unwrap()
            .types
            .contains(&CardType::Enchantment)
    );
}

/// Enter the Enigma: "Target creature can't be blocked this turn. Draw a
/// card."
#[test]
fn enter_the_enigma_makes_a_creature_unblockable_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .hand(P0, &[ENTER_THE_ENIGMA])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let flier = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENTER_THE_ENIGMA,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), hand, "cast one, drew one");
    let s = attack_with(&s, &[bear]);
    assert!(!can_block_attacker(&s, flier, bear));
}

/// Erratic Apparition: "Flying, vigilance. Eerie — Whenever an enchantment
/// you control enters and whenever you fully unlock a Room, this creature
/// gets +1/+1 until end of turn." A Room entering is an enchantment
/// entering; unlocking its second door fully unlocks it (rule 709.5i).
#[test]
fn erratic_apparition_grows_when_an_enchantment_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[ERRATIC_APPARITION])
        .hand(P0, &[BOTTOMLESS_POOL_LOCKER_ROOM])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let apparition = s.find_on_battlefield(P0, &ERRATIC_APPARITION).unwrap();
    assert_eq!(
        (s.power(apparition), s.toughness(apparition)),
        (Some(1), Some(3))
    );
    let s = resolve_top(&cast_room_half(
        &s,
        P0,
        &BOTTOMLESS_POOL_LOCKER_ROOM,
        SplitHalf::Right,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(
        (s.power(apparition), s.toughness(apparition)),
        (Some(2), Some(4))
    );
    // Unlocking the Pool: its own trigger (up to one target) and the full
    // unlock.
    let room = s
        .find_on_battlefield(P0, &BOTTOMLESS_POOL_LOCKER_ROOM)
        .unwrap();
    let s = unlock_door(&s, P0, room, SplitHalf::Left);
    let s = choose_targets(&s, P0, vec![Target::Unchosen]);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(
        (s.power(apparition), s.toughness(apparition)),
        (Some(3), Some(5))
    );
}

/// Erratic Apparition: unlocking only one door of a Room isn't a full
/// unlock.
#[test]
fn erratic_apparition_ignores_a_single_door() {
    let s = Scenario::new()
        .battlefield(P0, &[ERRATIC_APPARITION, BOTTOMLESS_POOL_LOCKER_ROOM])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let apparition = s.find_on_battlefield(P0, &ERRATIC_APPARITION).unwrap();
    let room = s
        .find_on_battlefield(P0, &BOTTOMLESS_POOL_LOCKER_ROOM)
        .unwrap();
    let s = unlock_door(&s, P0, room, SplitHalf::Left);
    let s = choose_targets(&s, P0, vec![Target::Unchosen]);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.power(apparition), Some(1));
}

/// Erratic Apparition: a spell that isn't an enchantment doesn't trigger
/// it, and the bonus ends with the turn.
#[test]
fn erratic_apparition_ignores_other_permanents_and_the_bonus_expires() {
    let s = Scenario::new()
        .battlefield(P0, &[ERRATIC_APPARITION])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let apparition = s.find_on_battlefield(P0, &ERRATIC_APPARITION).unwrap();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "a creature that isn't an enchantment");
    assert_eq!(s.power(apparition), Some(1));
}

/// Fear of Failed Tests: "Whenever this creature deals combat damage to a
/// player, draw that many cards."
#[test]
fn fear_of_failed_tests_draws_for_the_damage_dealt() {
    let s = Scenario::new()
        .battlefield(P0, &[FEAR_OF_FAILED_TESTS])
        .unknown_library(P0, 6)
        .build();
    let fear = s.find_on_battlefield(P0, &FEAR_OF_FAILED_TESTS).unwrap();
    let hand = s.player(P0).hand.len();
    let s = hit_unblocked(&s, fear);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).hand.len(), hand + 2);
}

/// Fear of Falling: "Flying. Whenever this creature attacks, target
/// creature defending player controls gets -2/-0 and loses flying until
/// your next turn." Only defending player's creatures.
#[test]
fn fear_of_falling_shrinks_and_grounds_a_defender_until_your_next_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[FEAR_OF_FALLING, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P1, 5)
        .unknown_library(P0, 5)
        .build();
    let fear = s.find_on_battlefield(P0, &FEAR_OF_FALLING).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack_with(&s, &[fear]);
    let s = choose_trigger_target(&s, angel, &[bear]);
    let s = resolve_top(&s);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(4)));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(s.has_keyword(angel, Keyword::Vigilance));
    // Still in effect on P1's turn, gone at the start of P0's next turn.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(s.power(angel), Some(2));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    assert_eq!(s.power(angel), Some(4));
    assert!(s.has_keyword(angel, Keyword::Flying));
}

/// Fear of Isolation: "As an additional cost to cast this spell, return a
/// permanent you control to its owner's hand. Flying."
#[test]
fn fear_of_isolation_returns_a_permanent_as_a_cost() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[FEAR_OF_ISOLATION])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Without a permanent to return it can't be cast.
    let empty = Scenario::new()
        .hand(P0, &[FEAR_OF_ISOLATION])
        .mana(P0, ManaType::Blue, 2)
        .build();
    assert!(try_cast(&empty, P0, &FEAR_OF_ISOLATION, vec![], Payment::from_pool()).is_err());
    let s = cast(
        &s,
        P0,
        &FEAR_OF_ISOLATION,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Return(bear)],
            ..Payment::from_pool()
        },
    );
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    let fear = s.find_on_battlefield(P0, &FEAR_OF_ISOLATION).unwrap();
    assert!(s.has_keyword(fear, Keyword::Flying));
}

/// Floodpits Drowner: "Flash. Vigilance. When this creature enters, tap
/// target creature an opponent controls and put a stun counter on it."
#[test]
fn floodpits_drowner_taps_and_stuns_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[FLOODPITS_DROWNER])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLOODPITS_DROWNER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_trigger_target(&s, theirs, &[mine]);
    let s = resolve_top(&s);
    let o = s.object(theirs).unwrap();
    assert!(o.tapped);
    assert_eq!(o.counter(&CounterKind::Named("stun".into())), 1);
}

/// Floodpits Drowner: "{1}{U}, {T}: Shuffle this creature and target
/// creature with a stun counter on it into their owners' libraries." A
/// creature without a stun counter isn't a legal target.
#[test]
fn floodpits_drowner_shuffles_itself_and_a_stunned_creature_away() {
    let s = Scenario::new()
        .battlefield(P0, &[FLOODPITS_DROWNER])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::Named("stun".into()), 1)
        .library(P0, &[ISLAND])
        .library(P1, &[ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let drowner = s.find_on_battlefield(P0, &FLOODPITS_DROWNER).unwrap();
    let stunned = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let plain = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, drowner, "Shuffle this creature");
    assert!(
        activate(
            &s,
            P0,
            drowner,
            index,
            vec![Target::Object(plain)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            drowner,
            index,
            vec![Target::Object(stunned)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &FLOODPITS_DROWNER).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(find_in_library(&s, P0, &FLOODPITS_DROWNER).is_some());
    assert!(find_in_library(&s, P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Casts `card` from P0's hand with `mode` and `targets`, returning the
/// result without panicking.
fn try_cast_mode(
    s: &GameState,
    card: &OracleId,
    targets: Vec<Target>,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Get Out, first mode: "Counter target creature or enchantment spell."
/// A creature spell is countered; an instant isn't a legal target.
#[test]
fn get_out_counters_a_creature_spell_but_not_an_instant() {
    let s = Scenario::new()
        .hand(P0, &[GET_OUT])
        .hand(P1, &[BEAR_CUB, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Green, 2)
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let bear = spell_at(&s, 0);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 1);
    let s = act(&s, GameAction::pass(P1));
    assert!(try_cast_mode(&s, &GET_OUT, vec![Target::Object(bolt)], 0).is_err());
    let s = resolve_top(&try_cast_mode(&s, &GET_OUT, vec![Target::Object(bear)], 0).unwrap());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// Get Out, second mode: "Return one or two target creatures and/or
/// enchantments you own to your hand." One or two of your own; not an
/// opponent's, and not a noncreature, nonenchantment permanent.
#[test]
fn get_out_returns_one_or_two_of_your_own_creatures_and_enchantments() {
    let s = Scenario::new()
        .hand(P0, &[GET_OUT])
        .battlefield(
            P0,
            &[BEAR_CUB, GRIZZLY_BEARS, ISLAND, DUSKMOURNS_DOMINATION],
        )
        .battlefield(P1, &[AIR_ELEMENTAL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let theirs = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    assert!(try_cast_mode(&s, &GET_OUT, vec![Target::Object(theirs)], 1).is_err());
    assert!(try_cast_mode(&s, &GET_OUT, vec![Target::Object(island)], 1).is_err());
    let one = resolve_top(&try_cast_mode(&s, &GET_OUT, vec![Target::Object(bear)], 1).unwrap());
    assert!(one.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(one.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let two = resolve_top(
        &try_cast_mode(
            &s,
            &GET_OUT,
            vec![Target::Object(bear), Target::Object(grizzly)],
            1,
        )
        .unwrap(),
    );
    assert!(two.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(two.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(two.find_on_battlefield(P1, &AIR_ELEMENTAL).is_some());
}

/// Get Out can return an enchantment: Duskmourn's Domination (an Aura on
/// one's own creature) goes back to hand.
#[test]
fn get_out_returns_an_enchantment_you_own() {
    let s = Scenario::new()
        .hand(P0, &[GET_OUT])
        .battlefield(P0, &[FEAR_OF_ISOLATION])
        .mana(P0, ManaType::Blue, 2)
        .build();
    // An enchantment creature is both.
    let fear = s.find_on_battlefield(P0, &FEAR_OF_ISOLATION).unwrap();
    let s = resolve_top(&try_cast_mode(&s, &GET_OUT, vec![Target::Object(fear)], 1).unwrap());
    assert!(s.find_in_hand(P0, &FEAR_OF_ISOLATION).is_some());
}

/// Glimmerburst: "Draw two cards. Create a 1/1 white Glimmer enchantment
/// creature token."
#[test]
fn glimmerburst_draws_two_and_makes_a_glimmer() {
    let s = Scenario::new()
        .hand(P0, &[GLIMMERBURST])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &GLIMMERBURST, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
    let glimmer = *s.battlefield.last().unwrap();
    assert!(s.is_creature(glimmer));
    assert!(s.characteristics(glimmer).unwrap().has_subtype("Glimmer"));
    assert!(
        s.characteristics(glimmer)
            .unwrap()
            .types
            .contains(&CardType::Enchantment)
    );
    assert_eq!((s.power(glimmer), s.toughness(glimmer)), (Some(1), Some(1)));
}

/// Bottomless Pool: "When you unlock this door, return up to one target
/// creature to its owner's hand." Cast as the left half it enters unlocked;
/// the Locker Room half's ability isn't active (it's locked).
#[test]
fn bottomless_pool_bounces_a_creature_when_unlocked() {
    let s = Scenario::new()
        .hand(P0, &[BOTTOMLESS_POOL_LOCKER_ROOM])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_room_half(
        &s,
        P0,
        &BOTTOMLESS_POOL_LOCKER_ROOM,
        SplitHalf::Left,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_trigger_target(&s, theirs, &[]);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

/// Bottomless Pool: "up to one": it may be unlocked with no target.
#[test]
fn bottomless_pool_may_choose_no_target() {
    let s = Scenario::new()
        .hand(P0, &[BOTTOMLESS_POOL_LOCKER_ROOM])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast_room_half(
        &s,
        P0,
        &BOTTOMLESS_POOL_LOCKER_ROOM,
        SplitHalf::Left,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Unchosen]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Locker Room: "Whenever one or more creatures you control deal combat
/// damage to a player, draw a card." Two creatures connecting draw one
/// card; Bottomless Pool's door is still locked when only Locker Room is
/// cast.
#[test]
fn locker_room_draws_once_for_several_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS, BOTTOMLESS_POOL_LOCKER_ROOM])
        .unlocked(P0, &BOTTOMLESS_POOL_LOCKER_ROOM, &[SplitHalf::Right])
        .unknown_library(P0, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let hand = s.player(P0).hand.len();
    let s = attack_with(&s, &[bear, grizzly]);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 1, "one trigger for the simultaneous damage");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!(s.player(P1).life, 16);
}

/// Locker Room cast from hand (right half) enters with only that door
/// unlocked; a locked Locker Room draws nothing.
#[test]
fn locker_room_is_inactive_while_locked() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BOTTOMLESS_POOL_LOCKER_ROOM])
        .unlocked(P0, &BOTTOMLESS_POOL_LOCKER_ROOM, &[SplitHalf::Left])
        .unknown_library(P0, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let hand = s.player(P0).hand.len();
    let s = hit_unblocked(&s, bear);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).hand.len(), hand);
}

/// Attack-in-the-Box: "Whenever this creature attacks, you may have it get
/// +4/+0 until end of turn. If you do, sacrifice it at the beginning of
/// the next end step." Both branches.
#[test]
fn attack_in_the_box_may_pump_and_then_is_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[ATTACK_IN_THE_BOX])
        .build();
    let toy = s.find_on_battlefield(P0, &ATTACK_IN_THE_BOX).unwrap();
    let declined = resolve_top(&attack_with(&s, &[toy]));
    let declined = option(&declined, P0, 0);
    let declined = advance_until(&declined, |s| s.turn.step == Step::End);
    assert_eq!(declined.power(toy), Some(2));
    assert!(
        declined
            .find_on_battlefield(P0, &ATTACK_IN_THE_BOX)
            .is_some()
    );

    let s = option(&resolve_top(&attack_with(&s, &[toy])), P0, 1);
    assert_eq!((s.power(toy), s.toughness(toy)), (Some(6), Some(4)));
    let s = advance_until(&s, |s| !s.stack.is_empty() && s.turn.step == Step::End);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &ATTACK_IN_THE_BOX).is_some());
}

/// Bear Trap: "Flash. {3}, {T}, Sacrifice this artifact: It deals 3 damage
/// to target creature."
#[test]
fn bear_trap_deals_three_damage_to_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_TRAP])
        .battlefield(P1, &[AIR_ELEMENTAL, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let trap = s.find_on_battlefield(P0, &BEAR_TRAP).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, trap, "3 damage");
    assert!(
        activate(
            &s,
            P0,
            trap,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "creatures only"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            trap,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_TRAP).is_some());
}

/// Bear Trap has flash: cast it on the opponent's turn.
#[test]
fn bear_trap_can_be_cast_at_instant_speed() {
    let s = Scenario::new()
        .hand(P0, &[BEAR_TRAP])
        .mana(P0, ManaType::Colorless, 1)
        .active_player(P1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &BEAR_TRAP, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_TRAP).is_some());
}

/// Conductive Machete: "When this Equipment enters, manifest dread, then
/// attach this Equipment to that creature. Equipped creature gets +2/+1.
/// Equip {4}"
#[test]
fn conductive_machete_manifests_dread_and_attaches() {
    let s = Scenario::new()
        .hand(P0, &[CONDUCTIVE_MACHETE])
        .library(P0, &[ISLAND, FOREST, SWAMP])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONDUCTIVE_MACHETE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // Choose which of the top two cards to manifest.
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the manifest dread choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2);
    let pick = candidates[0];
    let s = choose(&s, P0, vec![pick]);
    let machete = s.find_on_battlefield(P0, &CONDUCTIVE_MACHETE).unwrap();
    let manifested = s.object(machete).unwrap().attached_to.unwrap();
    assert!(s.object(manifested).unwrap().face_down);
    assert_eq!(
        (s.power(manifested), s.toughness(manifested)),
        (Some(4), Some(3))
    );
    assert_eq!(s.player(P0).graveyard.len(), 1, "the other card");
}

/// Dissection Tools: "When this Equipment enters, manifest dread, then
/// attach. Equipped creature gets +2/+2 and has deathtouch and lifelink.
/// Equip—Sacrifice a creature."
#[test]
fn dissection_tools_grants_its_bonuses_and_equips_for_a_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[DISSECTION_TOOLS, BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let tools = s.find_on_battlefield(P0, &DISSECTION_TOOLS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = s
        .abilities_of(tools)
        .iter()
        .position(mtg_engine::mechanics::equip::is_equip)
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tools,
            index,
            vec![Target::Object(bear)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(grizzly)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
    assert!(s.has_keyword(bear, Keyword::Lifelink));
    assert_eq!(s.object(tools).unwrap().attached_to, Some(bear));
}

/// Dissection Tools entering: manifest dread, then attach to that creature.
#[test]
fn dissection_tools_attaches_to_the_manifested_creature() {
    let s = Scenario::new()
        .hand(P0, &[DISSECTION_TOOLS])
        .library(P0, &[ISLAND, FOREST, SWAMP])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISSECTION_TOOLS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the manifest dread choice, got {:?}", s.pending);
    };
    let pick = candidates[1];
    let s = choose(&s, P0, vec![pick]);
    let tools = s.find_on_battlefield(P0, &DISSECTION_TOOLS).unwrap();
    let manifested = s.object(tools).unwrap().attached_to.unwrap();
    assert_eq!(
        (s.power(manifested), s.toughness(manifested)),
        (Some(4), Some(4))
    );
}

/// Friendly Teddy: "When this creature dies, each player draws a card."
#[test]
fn friendly_teddy_draws_for_each_player_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[FRIENDLY_TEDDY])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .active_player(P1)
        .build();
    let teddy = s.find_on_battlefield(P0, &FRIENDLY_TEDDY).unwrap();
    let (h0, h1) = (s.player(P0).hand.len(), s.player(P1).hand.len());
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(teddy)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), h0 + 1);
    assert_eq!(s.player(P1).hand.len(), h1, "Murder left, one card drawn");
}

/// Ghost Vacuum: "{T}: Exile target card from a graveyard." Any graveyard.
#[test]
fn ghost_vacuum_exiles_a_card_from_any_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[GHOST_VACUUM])
        .graveyard(P1, &[BEAR_CUB])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let vacuum = s.find_on_battlefield(P0, &GHOST_VACUUM).unwrap();
    let cub = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, vacuum, "Exile target card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            vacuum,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id == Some(BEAR_CUB))
    );
}

/// Ghost Vacuum: "{6}, {T}, Sacrifice this artifact: Put each creature
/// card exiled with this artifact onto the battlefield under your control
/// with a flying counter on it. Each of them is a 1/1 Spirit in addition to
/// its other types. Activate only as a sorcery." Noncreature cards stay
/// exiled.
#[test]
fn ghost_vacuum_returns_exiled_creatures_as_flying_spirits() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[GHOST_VACUUM, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .graveyard(P1, &[SERRA_ANGEL, DUSKMOURNS_DOMINATION])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let vacuum = s.find_on_battlefield(P0, &GHOST_VACUUM).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let aura = s.find_in_graveyard(P1, &DUSKMOURNS_DOMINATION).unwrap();
    let tap_index = ability_index(&s, vacuum, "Exile target card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            vacuum,
            tap_index,
            vec![Target::Object(aura)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let main = |s: &GameState, turn: u32| {
        advance_until(s, |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
        })
    };
    let s = main(&s, 3);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            vacuum,
            tap_index,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = main(&s, 5);
    let index = ability_index(&s, vacuum, "Put each creature card");
    let s = resolve_top(&activate(&s, P0, vacuum, index, vec![], Payment::tap(&islands)).unwrap());
    let back = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!((s.power(back), s.toughness(back)), (Some(1), Some(1)));
    assert!(s.characteristics(back).unwrap().has_subtype("Spirit"));
    assert!(s.has_keyword(back, Keyword::Flying), "the flying counter");
    assert!(s.is_creature(back));
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id == Some(DUSKMOURNS_DOMINATION)),
        "the Aura stays exiled"
    );
}

/// Glimmerlight: "When this Equipment enters, create a 1/1 white Glimmer
/// enchantment creature token. Equipped creature gets +1/+1. Equip {1}"
#[test]
fn glimmerlight_makes_a_glimmer_and_equips() {
    let s = Scenario::new()
        .hand(P0, &[GLIMMERLIGHT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &GLIMMERLIGHT, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let glimmer = *s.battlefield.last().unwrap();
    assert!(s.characteristics(glimmer).unwrap().has_subtype("Glimmer"));
    let light = s.find_on_battlefield(P0, &GLIMMERLIGHT).unwrap();
    let index = ability_index(&s, light, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            light,
            index,
            vec![Target::Object(glimmer)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(glimmer), s.toughness(glimmer)), (Some(2), Some(2)));
}

/// Leyline of Transformation: "If this card is in your opening hand, you may
/// begin the game with it on the battlefield. As this enchantment enters,
/// choose a creature type. Creatures you control are the chosen type in
/// addition to their other types. The same is true for creature spells you
/// control and creature cards you own that aren't on the battlefield."
#[test]
fn leyline_of_transformation_adds_the_type_everywhere_you_own_creatures() {
    let s = Scenario::new()
        .hand(P0, &[LEYLINE_OF_TRANSFORMATION, BEAR_CUB, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .library(P0, &[SERRA_ANGEL, ISLAND])
        .graveyard(P0, &[WIND_DRAKE])
        .exile(P0, &[STORM_CROW])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = cast(
        &s,
        P0,
        &LEYLINE_OF_TRANSFORMATION,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = name(&s, P0, "Goblin");
    let is_goblin =
        |s: &GameState, id: ObjectId| s.characteristics(id).unwrap().has_subtype("Goblin");
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(is_goblin(&s, grizzly), "on the battlefield");
    let theirs = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    assert!(!is_goblin(&s, theirs), "an opponent's creature isn't");
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(is_goblin(&s, cub), "in hand");
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    assert!(!is_goblin(&s, shock), "not a creature card");
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    assert!(is_goblin(&s, angel), "in the library");
    let drake = s.find_in_graveyard(P0, &WIND_DRAKE).unwrap();
    assert!(is_goblin(&s, drake), "in the graveyard");
    let crow = exiled(&s, &STORM_CROW);
    assert!(is_goblin(&s, crow), "in exile");
}

/// Leyline of Transformation: creature spells you control, on the stack.
#[test]
fn leyline_of_transformation_applies_to_creature_spells() {
    let s = Scenario::new()
        .hand(P0, &[LEYLINE_OF_TRANSFORMATION, BEAR_CUB])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEYLINE_OF_TRANSFORMATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Goblin");
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    assert!(s.characteristics(spell).unwrap().has_subtype("Goblin"));
}

/// Leyline of Transformation: a creature spell you control that you don't
/// own is the chosen type ("creature spells you control"), and so is a
/// creature card you own that an opponent cast ("creature cards you own that
/// aren't on the battlefield": a spell on the stack represented by a card is
/// a card, rule 108.2). P0's Tinybones, the Pickpocket casts P1's Bear Cub
/// from P1's graveyard.
#[test]
fn leyline_of_transformation_counts_spells_you_control_and_cards_you_own() {
    let stolen_bear_cub_is_goblin = |leyline_owner: PlayerId| {
        let mut s = Scenario::new()
            .battlefield(P0, &[TINYBONES_THE_PICKPOCKET, MOUNTAIN, MOUNTAIN])
            .battlefield(leyline_owner, &[LEYLINE_OF_TRANSFORMATION])
            .graveyard(P1, &[BEAR_CUB])
            .build();
        let leyline = s
            .find_on_battlefield(leyline_owner, &LEYLINE_OF_TRANSFORMATION)
            .unwrap();
        s.object_mut(leyline).unwrap().chosen_creature_type = Some("Goblin".to_string());
        let mountains: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.card.name == "Mountain")
            .map(|o| o.id)
            .collect();
        let tinybones = s
            .find_on_battlefield(P0, &TINYBONES_THE_PICKPOCKET)
            .unwrap();
        let cub = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[tinybones], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        });
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
        let s = cast_from(&s, P0, cub, vec![], Payment::tap(&mountains)).unwrap();
        let spell = spell_at(&s, 0);
        assert_eq!(s.object(spell).unwrap().owner, P1);
        assert_eq!(s.object(spell).unwrap().controller, P0);
        s.characteristics(spell).unwrap().has_subtype("Goblin")
    };
    assert!(
        stolen_bear_cub_is_goblin(P0),
        "a creature spell you control"
    );
    assert!(stolen_bear_cub_is_goblin(P1), "a creature card you own");
}

/// Marina Vendrell's Grimoire: "When Marina Vendrell's Grimoire enters, if
/// you cast it, draw five cards." Put onto the battlefield some other way,
/// it doesn't draw.
#[test]
fn marina_vendrells_grimoire_draws_five_only_if_cast() {
    let s = Scenario::new()
        .hand(P0, &[MARINA_VENDRELLS_GRIMOIRE])
        .unknown_library(P0, 8)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MARINA_VENDRELLS_GRIMOIRE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 5);
}

/// Marina Vendrell's Grimoire: "Whenever you gain life, draw that many
/// cards."
#[test]
fn marina_vendrells_grimoire_draws_for_life_gained() {
    let heal = CardDefinition::sorcery(OracleId::new("test-heal"), "Test Heal", "{0}")
        .spell(vec![], Effect::gain_life(3));
    let s = Scenario::new()
        .battlefield(P0, &[MARINA_VENDRELLS_GRIMOIRE])
        .card_in_hand(P0, heal)
        .unknown_library(P0, 8)
        .build();
    let heal = s.find_in_hand(P0, &OracleId::new("test-heal")).unwrap();
    let s = resolve_top(&cast_from(&s, P0, heal, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Marina Vendrell's Grimoire: "Whenever you lose life, discard that many
/// cards. Then if you have no cards in hand, you lose the game." Both
/// branches: three damage with four cards in hand leaves one card; with
/// exactly three, you lose.
#[test]
fn marina_vendrells_grimoire_discards_for_life_lost_and_can_lose_the_game() {
    let bolt_p0 = |hand: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[MARINA_VENDRELLS_GRIMOIRE])
            .hand(P0, hand)
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .unknown_library(P0, 3)
            .active_player(P1)
            .build()
    };
    let s = bolt_p0(&[BEAR_CUB, BEAR_CUB, GRIZZLY_BEARS, ISLAND]);
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 17);
    let s = resolve_top(&s);
    let cards = s.player(P0).hand.clone();
    let s = choose(&s, P0, cards[..3].to_vec());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.player(P0).in_game());

    let s = bolt_p0(&[BEAR_CUB, GRIZZLY_BEARS, ISLAND]);
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(!s.player(P0).in_game(), "no cards left in hand");
}

/// Marina Vendrell's Grimoire: "You have no maximum hand size and don't
/// lose the game for having 0 or less life."
#[test]
fn marina_vendrells_grimoire_removes_hand_size_and_zero_life_loss() {
    let s = Scenario::new()
        .battlefield(P0, &[MARINA_VENDRELLS_GRIMOIRE])
        .life(P0, 0)
        .unknown_hand(P0, 9)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.player(P0).in_game(), "0 life isn't a loss");
    assert_eq!(s.player(P0).hand.len(), 9, "no discard to hand size");

    let without = Scenario::new()
        .life(P0, 0)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let without = act(&without, GameAction::pass(P0));
    assert!(!without.player(P0).in_game());
}

/// Meat Locker: "When you unlock this door, tap up to one target creature
/// and put two stun counters on it." Drowned Diner is locked.
#[test]
fn meat_locker_taps_and_stuns_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[MEAT_LOCKER_DROWNED_DINER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_room_half(
        &s,
        P0,
        &MEAT_LOCKER_DROWNED_DINER,
        SplitHalf::Left,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_trigger_target(&s, theirs, &[]);
    let s = resolve_top(&s);
    let o = s.object(theirs).unwrap();
    assert!(o.tapped);
    assert_eq!(o.counter(&CounterKind::Named("stun".into())), 2);
}

/// Meat Locker: "up to one": no target is fine.
#[test]
fn meat_locker_may_choose_no_target() {
    let s = Scenario::new()
        .hand(P0, &[MEAT_LOCKER_DROWNED_DINER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_room_half(
        &s,
        P0,
        &MEAT_LOCKER_DROWNED_DINER,
        SplitHalf::Left,
        vec![],
        Payment::from_pool(),
    );
    let s = choose_targets(&resolve_top(&s), P0, vec![Target::Unchosen]);
    let s = resolve_top(&s);
    assert!(!s.object(theirs).unwrap().tapped);
}

/// Drowned Diner: "When you unlock this door, draw three cards, then discard
/// a card."
#[test]
fn drowned_diner_draws_three_then_discards_one() {
    let s = Scenario::new()
        .hand(P0, &[MEAT_LOCKER_DROWNED_DINER])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = cast_room_half(
        &s,
        P0,
        &MEAT_LOCKER_DROWNED_DINER,
        SplitHalf::Right,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).hand.len(), 3);
    let card = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![card]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// The Mindskinner: "can't be blocked. If a source you control would deal
/// damage to an opponent, prevent that damage and each opponent mills that
/// many cards."
#[test]
fn the_mindskinner_mills_instead_of_damaging_opponents() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_MINDSKINNER])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .unknown_library(P1, 14)
        .build();
    let skinner = s.find_on_battlefield(P0, &THE_MINDSKINNER).unwrap();
    let flier = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    assert!(!can_block_attacker(
        &attack_with(&s, &[skinner]),
        flier,
        skinner
    ));
    let s = hit_unblocked(&s, skinner);
    assert_eq!(s.player(P1).life, 20, "the damage is prevented");
    assert_eq!(s.player(P1).graveyard.len(), 10, "mills 10");
}

/// The Mindskinner: noncombat damage from a source you control is prevented
/// too; damage to your own creatures, or from the opponent, isn't.
#[test]
fn the_mindskinner_prevents_noncombat_damage_to_opponents_only() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_MINDSKINNER, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P1, 6)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P1).graveyard.len(), 3);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P0, &BEAR_CUB).is_some(),
        "own creature still dies"
    );
}

/// Mirror Room: "When you unlock this door, create a token that's a copy of
/// target creature you control, except it's a Reflection in addition to its
/// other creature types." Only your creatures.
#[test]
fn mirror_room_copies_a_creature_as_a_reflection() {
    let s = Scenario::new()
        .hand(P0, &[MIRROR_ROOM_FRACTURED_REALM])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = cast_room_half(
        &s,
        P0,
        &MIRROR_ROOM_FRACTURED_REALM,
        SplitHalf::Left,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_trigger_target(&s, angel, &[theirs]);
    let s = resolve_top(&s);
    let copy = *s.battlefield.last().unwrap();
    assert!(s.object(copy).unwrap().card.is_token);
    assert_eq!(s.object(copy).unwrap().card.name, "Serra Angel");
    let c = s.characteristics(copy).unwrap();
    assert!(c.has_subtype("Reflection"));
    assert!(c.has_subtype("Angel"));
    assert!(s.has_keyword(copy, Keyword::Flying));
}

/// Fractured Realm: "If a triggered ability of a permanent you control
/// triggers, that ability triggers an additional time." Tunnel Surveyor's
/// enters trigger makes two Glimmers with it; the left door alone does
/// nothing of the kind.
#[test]
fn fractured_realm_doubles_triggered_abilities() {
    let with = |door: SplitHalf| {
        let s = Scenario::new()
            .battlefield(P0, &[MIRROR_ROOM_FRACTURED_REALM])
            .unlocked(P0, &MIRROR_ROOM_FRACTURED_REALM, &[door])
            .hand(P0, &[TUNNEL_SURVEYOR])
            .mana(P0, ManaType::Blue, 3)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &TUNNEL_SURVEYOR,
            vec![],
            Payment::from_pool(),
        ));
        let mut s = s;
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        s.battlefield
            .iter()
            .filter(|id| s.characteristics(**id).unwrap().has_subtype("Glimmer"))
            .count()
    };
    assert_eq!(with(SplitHalf::Right), 2);
    assert_eq!(with(SplitHalf::Left), 1);
}

/// Piranha Fly: "Flying. This creature enters tapped."
#[test]
fn piranha_fly_enters_tapped() {
    let s = Scenario::new()
        .hand(P0, &[PIRANHA_FLY])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &PIRANHA_FLY, vec![], Payment::from_pool()));
    let fly = s.find_on_battlefield(P0, &PIRANHA_FLY).unwrap();
    assert!(s.object(fly).unwrap().tapped);
    assert!(s.has_keyword(fly, Keyword::Flying));
}

/// Scrabbling Skullcrab: "Eerie — Whenever an enchantment you control enters
/// and whenever you fully unlock a Room, target player mills two cards."
#[test]
fn scrabbling_skullcrab_mills_a_target_player() {
    let s = Scenario::new()
        .battlefield(P0, &[SCRABBLING_SKULLCRAB])
        .hand(P0, &[BOTTOMLESS_POOL_LOCKER_ROOM])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = cast_room_half(
        &s,
        P0,
        &BOTTOMLESS_POOL_LOCKER_ROOM,
        SplitHalf::Right,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 0);
}

/// Scrabbling Skullcrab can target itself: you may mill yourself.
#[test]
fn scrabbling_skullcrab_may_mill_its_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[SCRABBLING_SKULLCRAB])
        .hand(P0, &[BOTTOMLESS_POOL_LOCKER_ROOM])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = cast_room_half(
        &s,
        P0,
        &BOTTOMLESS_POOL_LOCKER_ROOM,
        SplitHalf::Right,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P0)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

/// P0 attacks P1 with `attacker`, unblocked, and the game runs to the mode
/// choice of the damage trigger of a modal ability.
fn hit_unblocked_to_mode_choice(s: &GameState, attacker: ObjectId) -> GameState {
    let s = attack_with(s, &[attacker]);
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerMode { .. }))
    })
}

/// Silent Hallcreeper: "This creature can't be blocked. Whenever this
/// creature deals combat damage to a player, choose one that hasn't been
/// chosen — • Put two +1/+1 counters on this creature. • Draw a card. •
/// This creature becomes a copy of another target creature you control."
/// The first hit takes the counters, the second can't take them again.
#[test]
fn silent_hallcreeper_chooses_a_different_mode_each_hit() {
    let s = Scenario::new()
        .battlefield(P0, &[SILENT_HALLCREEPER, BEAR_CUB])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let creeper = s.find_on_battlefield(P0, &SILENT_HALLCREEPER).unwrap();
    let flier = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    assert!(!can_block_attacker(
        &attack_with(&s, &[creeper]),
        flier,
        creeper
    ));
    let s = hit_unblocked_to_mode_choice(&s, creeper);
    let Some(Decision::TriggerMode { available, .. }) = &s.pending else {
        panic!("expected the mode choice, got {:?}", s.pending);
    };
    assert_eq!(available.len(), 3);
    let s = option(&s, P0, 0);
    let s = resolve_top(&s);
    assert_eq!((s.power(creeper), s.toughness(creeper)), (Some(3), Some(3)));

    // The next turn's hit: counters are no longer an option.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let s = hit_unblocked_to_mode_choice(&s, creeper);
    let Some(Decision::TriggerMode { available, .. }) = &s.pending else {
        panic!("expected the mode choice, got {:?}", s.pending);
    };
    assert_eq!(available.len(), 2);
    assert!(!available.contains(&0));
    let hand = s.player(P0).hand.len();
    let s = option(&s, P0, 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Silent Hallcreeper's third mode: it becomes a copy of another target
/// creature you control, permanently; not itself, not an opponent's.
#[test]
fn silent_hallcreeper_can_become_a_copy_of_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SILENT_HALLCREEPER, SERRA_ANGEL])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let creeper = s.find_on_battlefield(P0, &SILENT_HALLCREEPER).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let flier = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = hit_unblocked_to_mode_choice(&s, creeper);
    let s = option(&s, P0, 2);
    let s = choose_trigger_target(&s, angel, &[creeper, flier]);
    let s = resolve_top(&s);
    assert_eq!(s.object(creeper).unwrap().card.name, "Serra Angel");
    assert_eq!((s.power(creeper), s.toughness(creeper)), (Some(4), Some(4)));
    assert!(s.has_keyword(creeper, Keyword::Flying));
}

/// Stalked Researcher: "Defender. Eerie — Whenever an enchantment you control
/// enters and whenever you fully unlock a Room, this creature can attack
/// this turn as though it didn't have defender."
#[test]
fn stalked_researcher_attacks_after_an_enchantment_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[STALKED_RESEARCHER])
        .hand(P0, &[BOTTOMLESS_POOL_LOCKER_ROOM])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let researcher = s.find_on_battlefield(P0, &STALKED_RESEARCHER).unwrap();
    let declare = |s: &GameState| {
        let s = advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: researcher,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(&s).is_err(), "defender can't attack");
    let s = resolve_top(&cast_room_half(
        &s,
        P0,
        &BOTTOMLESS_POOL_LOCKER_ROOM,
        SplitHalf::Right,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(declare(&s).is_ok(), "eerie lets it attack this turn");
}

/// Stay Hidden, Stay Silent: "Enchant creature. When this Aura enters, tap
/// enchanted creature. Enchanted creature doesn't untap during its
/// controller's untap step. {4}{U}{U}: Shuffle enchanted creature into its
/// owner's library, then manifest dread. Activate only as a sorcery."
#[test]
fn stay_hidden_stay_silent_taps_and_holds_the_creature() {
    let s = Scenario::new()
        .hand(P0, &[STAY_HIDDEN_STAY_SILENT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STAY_HIDDEN_STAY_SILENT,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.object(theirs).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(s.object(theirs).unwrap().tapped, "doesn't untap");
}

/// Stay Hidden, Stay Silent's last ability: shuffle the enchanted creature
/// into its owner's library, then you manifest dread.
#[test]
fn stay_hidden_stay_silent_shuffles_the_creature_and_manifests_dread() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &STAY_HIDDEN_STAY_SILENT, P0, &GRIZZLY_BEARS)
        .library(P0, &[ISLAND, FOREST, SWAMP])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let aura = s.find_on_battlefield(P0, &STAY_HIDDEN_STAY_SILENT).unwrap();
    let index = ability_index(&s, aura, "Shuffle enchanted creature");
    let s = resolve_top(&activate(&s, P0, aura, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(find_in_library(&s, P0, &GRIZZLY_BEARS).is_some());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the manifest dread choice, got {:?}", s.pending);
    };
    let pick = candidates[0];
    let s = choose(&s, P0, vec![pick]);
    assert!(
        s.battlefield
            .iter()
            .any(|id| s.object(*id).unwrap().face_down)
    );
}

/// Tunnel Surveyor: "When this creature enters, create a 1/1 white Glimmer
/// enchantment creature token."
#[test]
fn tunnel_surveyor_makes_a_glimmer() {
    let s = Scenario::new()
        .hand(P0, &[TUNNEL_SURVEYOR])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TUNNEL_SURVEYOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let glimmer = *s.battlefield.last().unwrap();
    assert!(s.characteristics(glimmer).unwrap().has_subtype("Glimmer"));
    assert_eq!((s.power(glimmer), s.toughness(glimmer)), (Some(1), Some(1)));
}

/// Twist Reality, first mode: "Counter target spell."
#[test]
fn twist_reality_counters_a_spell() {
    let s = Scenario::new()
        .hand(P0, &[TWIST_REALITY])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 3)
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &TWIST_REALITY,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).life, 20);
}

/// Twist Reality, second mode: "Manifest dread."
#[test]
fn twist_reality_manifests_dread() {
    let s = Scenario::new()
        .hand(P0, &[TWIST_REALITY])
        .library(P0, &[ISLAND, FOREST, SWAMP])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &TWIST_REALITY,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the manifest dread choice, got {:?}", s.pending);
    };
    let pick = candidates[0];
    let s = choose(&s, P0, vec![pick]);
    let manifested = *s.battlefield.last().unwrap();
    assert!(s.object(manifested).unwrap().face_down);
    assert_eq!(
        (s.power(manifested), s.toughness(manifested)),
        (Some(2), Some(2))
    );
    assert_eq!(
        s.player(P0).graveyard.len(),
        2,
        "Twist Reality and the other card"
    );
}

/// Underwater Tunnel: "When you unlock this door, surveil 2."
#[test]
fn underwater_tunnel_surveils_two() {
    let s = Scenario::new()
        .hand(P0, &[UNDERWATER_TUNNEL_SLIMY_AQUARIUM])
        .library(P0, &[ISLAND, FOREST, SWAMP])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast_room_half(
        &s,
        P0,
        &UNDERWATER_TUNNEL_SLIMY_AQUARIUM,
        SplitHalf::Left,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Surveil { .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a surveil, got {:?}", s.pending);
    };
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Slimy Aquarium: "When you unlock this door, manifest dread, then put a
/// +1/+1 counter on that creature."
#[test]
fn slimy_aquarium_manifests_dread_and_adds_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[UNDERWATER_TUNNEL_SLIMY_AQUARIUM])
        .library(P0, &[ISLAND, FOREST, SWAMP])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = cast_room_half(
        &s,
        P0,
        &UNDERWATER_TUNNEL_SLIMY_AQUARIUM,
        SplitHalf::Right,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the manifest dread choice, got {:?}", s.pending);
    };
    let pick = candidates[0];
    let s = choose(&s, P0, vec![pick]);
    let manifested = *s
        .battlefield
        .iter()
        .find(|id| s.object(**id).unwrap().face_down)
        .unwrap();
    assert_eq!(
        (s.power(manifested), s.toughness(manifested)),
        (Some(3), Some(3))
    );
}

/// Unnerving Grasp: "Return up to one target nonland permanent to its
/// owner's hand. Manifest dread." A land isn't a legal target.
#[test]
fn unnerving_grasp_bounces_a_permanent_and_manifests_dread() {
    let s = Scenario::new()
        .hand(P0, &[UNNERVING_GRASP])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .library(P0, &[ISLAND, FOREST, SWAMP])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &UNNERVING_GRASP,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNNERVING_GRASP,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the manifest dread choice, got {:?}", s.pending);
    };
    let pick = candidates[0];
    let s = choose(&s, P0, vec![pick]);
    assert!(
        s.battlefield
            .iter()
            .any(|id| s.object(*id).unwrap().face_down)
    );
}

/// Unnerving Grasp with no target still manifests dread.
#[test]
fn unnerving_grasp_with_no_target_still_manifests_dread() {
    let s = Scenario::new()
        .hand(P0, &[UNNERVING_GRASP])
        .library(P0, &[ISLAND, FOREST, SWAMP])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNNERVING_GRASP,
        vec![Target::Unchosen],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { .. },
            ..
        })
    ));
}

/// Unwilling Vessel: "Vigilance. Eerie — ... put a possession counter on this
/// creature."
#[test]
fn unwilling_vessel_collects_possession_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[UNWILLING_VESSEL])
        .hand(P0, &[BOTTOMLESS_POOL_LOCKER_ROOM])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let vessel = s.find_on_battlefield(P0, &UNWILLING_VESSEL).unwrap();
    let s = cast_room_half(
        &s,
        P0,
        &BOTTOMLESS_POOL_LOCKER_ROOM,
        SplitHalf::Right,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(
        s.object(vessel)
            .unwrap()
            .counter(&CounterKind::Named("possession".into())),
        1
    );
}

/// Unwilling Vessel: "When this creature dies, create an X/X blue Spirit
/// creature token with flying, where X is the number of counters on this
/// creature."
#[test]
fn unwilling_vessel_leaves_a_spirit_as_big_as_its_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[UNWILLING_VESSEL])
        .counters(
            P0,
            &UNWILLING_VESSEL,
            CounterKind::Named("possession".into()),
            3,
        )
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .active_player(P1)
        .build();
    let vessel = s.find_on_battlefield(P0, &UNWILLING_VESSEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(vessel)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let spirit = *s.battlefield.last().unwrap();
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(3), Some(3)));
    assert!(s.has_keyword(spirit, Keyword::Flying));
    assert_eq!(s.object(spirit).unwrap().controller, P0);
}

/// Vanish from Sight: "Target nonland permanent's owner puts it on their
/// choice of the top or bottom of their library. Surveil 1."
#[test]
fn vanish_from_sight_lets_the_owner_choose_then_you_surveil() {
    let s = Scenario::new()
        .hand(P0, &[VANISH_FROM_SIGHT])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .library(P1, &[ISLAND, SWAMP])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &VANISH_FROM_SIGHT,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &VANISH_FROM_SIGHT,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    let s = option(&s, P1, 1);
    let last = *s.player(P1).library.last().unwrap();
    assert_eq!(s.object(last).unwrap().card.name, "Grizzly Bears");
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                player: P0,
                choice: EffectChoice::Surveil { .. },
                ..
            })
        ),
        "you surveil, not the owner"
    );
}

/// Haunted Screen: "{T}: Add {W} or {B}. {T}, Pay 1 life: Add {G}, {U}, or
/// {R}."
#[test]
fn haunted_screen_taps_for_five_colors() {
    let s = Scenario::new().battlefield(P0, &[HAUNTED_SCREEN]).build();
    let screen = s.find_on_battlefield(P0, &HAUNTED_SCREEN).unwrap();
    let first = activate_for_mana(&s, P0, screen, 0, Payment::default(), ManaType::Black).unwrap();
    assert_eq!(first.player(P0).mana_pool.total(), 1);
    assert_eq!(first.player(P0).life, 20);
    assert!(
        activate_for_mana(&s, P0, screen, 0, Payment::default(), ManaType::Green).is_err(),
        "the free ability makes only white or black"
    );
    let second = activate_for_mana(&s, P0, screen, 1, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(second.player(P0).mana_pool.total(), 1);
    assert_eq!(second.player(P0).life, 19);
    assert!(activate_for_mana(&s, P0, screen, 1, Payment::default(), ManaType::White).is_err());
}

/// Haunted Screen: "{7}: Put seven +1/+1 counters on this artifact. It
/// becomes a 0/0 Spirit creature in addition to its other types. Activate
/// only once."
#[test]
fn haunted_screen_becomes_a_seven_seven_once() {
    let s = Scenario::new()
        .battlefield(P0, &[HAUNTED_SCREEN])
        .mana(P0, ManaType::Colorless, 14)
        .build();
    let screen = s.find_on_battlefield(P0, &HAUNTED_SCREEN).unwrap();
    let index = ability_index(&s, screen, "Put seven +1/+1 counters");
    let s = resolve_top(&activate(&s, P0, screen, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.is_creature(screen));
    assert_eq!((s.power(screen), s.toughness(screen)), (Some(7), Some(7)));
    assert!(s.characteristics(screen).unwrap().has_subtype("Spirit"));
    assert!(
        activate(&s, P0, screen, index, vec![], Payment::from_pool()).is_err(),
        "only once"
    );
}

/// Malevolent Chandelier: "Flying. {2}: Put target card from a graveyard on
/// the bottom of its owner's library. Activate only as a sorcery."
#[test]
fn malevolent_chandelier_puts_a_graveyard_card_on_the_bottom() {
    let s = Scenario::new()
        .battlefield(P0, &[MALEVOLENT_CHANDELIER])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .library(P1, &[ISLAND, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let chandelier = s.find_on_battlefield(P0, &MALEVOLENT_CHANDELIER).unwrap();
    assert!(s.has_keyword(chandelier, Keyword::Flying));
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, chandelier, "Put target card from a graveyard");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            chandelier,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let last = *s.player(P1).library.last().unwrap();
    assert_eq!(s.object(last).unwrap().card.name, "Grizzly Bears");
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
}

/// Malevolent Chandelier can't be activated at instant speed.
#[test]
fn malevolent_chandelier_is_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[MALEVOLENT_CHANDELIER])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .active_player(P1)
        .build();
    let chandelier = s.find_on_battlefield(P0, &MALEVOLENT_CHANDELIER).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, chandelier, "Put target card from a graveyard");
    let s = act(&s, GameAction::pass(P1));
    assert!(
        activate(
            &s,
            P0,
            chandelier,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Marvin, Murderous Mimic: "Marvin has all activated abilities of creatures
/// you control that don't have the same name as this creature." Not an
/// opponent's creatures'.
#[test]
fn marvin_murderous_mimic_copies_activated_abilities_of_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[MARVIN_MURDEROUS_MIMIC, FLOODPITS_DROWNER])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::Named("stun".into()), 1)
        .library(P0, &[ISLAND])
        .library(P1, &[ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let marvin = s.find_on_battlefield(P0, &MARVIN_MURDEROUS_MIMIC).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let index = ability_index(&s, marvin, "Shuffle this creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            marvin,
            index,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &MARVIN_MURDEROUS_MIMIC).is_none());
    assert!(find_in_library(&s, P0, &MARVIN_MURDEROUS_MIMIC).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Marvin doesn't take abilities from an opponent's creatures.
#[test]
fn marvin_murderous_mimic_ignores_opponents_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[MARVIN_MURDEROUS_MIMIC])
        .battlefield(P1, &[FLOODPITS_DROWNER])
        .build();
    let marvin = s.find_on_battlefield(P0, &MARVIN_MURDEROUS_MIMIC).unwrap();
    assert!(
        !s.abilities_of(marvin)
            .iter()
            .any(|a| matches!(a, Ability::Activated(_)))
    );
}

/// Saw: "Equipped creature gets +2/+0. Whenever equipped creature attacks,
/// you may sacrifice a permanent other than that creature or this
/// Equipment. If you do, draw a card. Equip {2}"
#[test]
fn saw_sacrifices_another_permanent_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .attached(P0, &SAW, P0, &BEAR_CUB)
        .unknown_library(P0, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let saw = s.find_on_battlefield(P0, &SAW).unwrap();
    assert_eq!(s.power(bear), Some(4));
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&attack_with(&s, &[bear]));
    let Some(Decision::EffectChoice {
        choice:
            EffectChoice::Sacrifice {
                candidates,
                optional,
                ..
            },
        ..
    }) = &s.pending
    else {
        panic!("expected the sacrifice choice, got {:?}", s.pending);
    };
    assert!(*optional);
    assert!(candidates.contains(&grizzly));
    assert!(!candidates.contains(&bear), "not the equipped creature");
    assert!(!candidates.contains(&saw), "not the Equipment");
    let s = choose(&s, P0, vec![grizzly]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Saw: declining the sacrifice draws nothing.
#[test]
fn saw_may_decline_to_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .attached(P0, &SAW, P0, &BEAR_CUB)
        .unknown_library(P0, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&attack_with(&s, &[bear]));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), hand);
}

/// Saw's equip ability: {2}.
#[test]
fn saw_equips_for_two() {
    let s = Scenario::new()
        .battlefield(P0, &[SAW, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let saw = s.find_on_battlefield(P0, &SAW).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = s
        .abilities_of(saw)
        .iter()
        .position(mtg_engine::mechanics::equip::is_equip)
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            saw,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bear), Some(4));
}

/// Abhorrent Oculus: "As an additional cost to cast this spell, exile six
/// cards from your graveyard. Flying. At the beginning of each opponent's
/// upkeep, manifest dread." Five cards don't pay; six do; the opponent's
/// upkeep manifests dread.
#[test]
fn abhorrent_oculus_exiles_six_cards_and_manifests_dread() {
    let s = Scenario::new()
        .hand(P0, &[ABHORRENT_OCULUS])
        .graveyard(
            P0,
            &[
                FOREST,
                FOREST,
                ISLAND,
                ISLAND,
                BEAR_CUB,
                GRIZZLY_BEARS,
                LIGHTNING_BOLT,
            ],
        )
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let graveyard = s.player(P0).graveyard.clone();
    let exiling = |ids: &[ObjectId]| Payment {
        additional: ids.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::from_pool()
    };
    let five = try_cast(&s, P0, &ABHORRENT_OCULUS, vec![], exiling(&graveyard[..5]));
    assert!(five.is_err(), "six cards");
    let s = cast(&s, P0, &ABHORRENT_OCULUS, vec![], exiling(&graveyard[..6]));
    assert_eq!(s.player(P0).graveyard.len(), 1);
    let s = resolve_top(&s);
    let oculus = s.find_on_battlefield(P0, &ABHORRENT_OCULUS).unwrap();
    assert!(s.has_keyword(oculus, Keyword::Flying));
    // The opponent's upkeep: manifest dread (look at two, one face down).
    let s = advance_until(&s, |s| s.turn.active_player == P1 && !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::Upkeep);
    let s = resolve_top(&s);
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { player: P0, .. })),
        "which of the top two to manifest"
    );
}

/// Fear of Impostors: "Flash. When this creature enters, counter target
/// spell. Its controller manifests dread." P1's Lightning Bolt is
/// countered and P1 (the spell's controller, not the Fear's) manifests.
#[test]
fn fear_of_impostors_counters_a_spell_and_its_controller_manifests_dread() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[FEAR_OF_IMPOSTORS])
        .battlefield(P0, &[BEAR_CUB])
        .library(P1, &[GRIZZLY_BEARS, ISLAND, FOREST])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &FEAR_OF_IMPOSTORS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let bolt = spell_at(&s, 0);
    let s = choose_targets(&s, P0, vec![Target::Object(bolt)]);
    let s = resolve_top(&s);
    assert!(
        s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some(),
        "countered"
    );
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseCards { looked, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the manifest dread choice, got {:?}", s.pending);
    };
    assert_eq!(*player, P1, "the countered spell's controller");
    let s = choose(&s, P1, vec![looked[0]]);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    assert_eq!(s.object(id).unwrap().controller, P1);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

fn floodpits_loot(s: &GameState) -> GameState {
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Discard { .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a discard choice, got {:?}", s.pending);
    };
    let card = s.player(P0).hand[0];
    choose(s, P0, vec![card])
}

/// Overlord of the Floodpits: "Impending 4—{1}{U}{U}. Flying. Whenever this
/// permanent enters or attacks, draw two cards, then discard a card." Cast
/// for its impending cost it isn't a creature but still loots.
#[test]
fn overlord_of_the_floodpits_impending_loots() {
    let s = Scenario::new()
        .hand(P0, &[OVERLORD_OF_THE_FLOODPITS])
        .library(P0, &[ISLAND, FOREST, BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let paid = Payment {
        alternative: Some(AlternativeCost::Impending),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &OVERLORD_OF_THE_FLOODPITS, vec![], paid));
    let overlord = s
        .find_on_battlefield(P0, &OVERLORD_OF_THE_FLOODPITS)
        .unwrap();
    assert!(!s.characteristics(overlord).unwrap().is_creature());
    assert_eq!(
        s.object(overlord)
            .unwrap()
            .counter(&CounterKind::Named("time".into())),
        4
    );
    let s = resolve_top(&s);
    let s = floodpits_loot(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Cast for its mana cost it's a 5/3 flier; attacking loots again.
#[test]
fn overlord_of_the_floodpits_loots_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OVERLORD_OF_THE_FLOODPITS])
        .library(P0, &[ISLAND, FOREST, BEAR_CUB])
        .build();
    let overlord = s
        .find_on_battlefield(P0, &OVERLORD_OF_THE_FLOODPITS)
        .unwrap();
    assert_eq!(
        (s.power(overlord), s.toughness(overlord)),
        (Some(5), Some(3))
    );
    assert!(s.has_keyword(overlord, Keyword::Flying));
    let s = attack(&s, P0, &[overlord], P1);
    let s = resolve_top(&s);
    let s = floodpits_loot(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}
