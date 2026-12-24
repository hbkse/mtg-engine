//! Split cards with a shared type line, Rooms (rules 709.1-709.5j, 116.2m):
//! a Room's characteristics in hand, on the stack and on the battlefield,
//! casting a half, the unlock special action, "when you unlock this door",
//! "fully unlock", lock and unlock instructions, names, the unlocked-door
//! count and unlock costs. A test Room is the vehicle: "Test Foyer {1}{W}:
//! When you unlock this door, you gain 3 life." // "Test Vault {3}{U}:
//! Creatures you control get +1/+1."

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn room_id() -> OracleId {
    OracleId::new("test-room")
}

fn test_room() -> CardDefinition {
    let id = room_id();
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Test Foyer", "{1}{W}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(Trigger::unlocks_this_door(), vec![], Effect::gain_life(3))
                    .with_text("When you unlock this door, you gain 3 life."),
            ),
        CardDefinition::enchantment(id, "Test Vault", "{3}{U}")
            .with_subtypes(&["Room"])
            .with_ability(Ability::anthem(
                ObjectFilter::creature().you_control(),
                1,
                1,
            )),
    )
}

/// "Whenever you fully unlock a Room, draw a card."
fn test_watcher() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-watcher"),
        "Test Watcher",
        "{1}",
        &["Spirit"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::fully_unlocks(ObjectFilter::permanent().subtype("Room").you_control()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you fully unlock a Room, draw a card."),
    )
}

/// "{T}: Lock or unlock a door of target Room you control."
fn test_key() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-key"), "Test Key", "{1}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Room").you_control(),
            )],
            Effect::lock_or_unlock_door(Objects::Target(0)),
        )
        .with_text("{T}: Lock or unlock a door of target Room you control."),
    )
}

fn room_on_battlefield(s: &GameState) -> ObjectId {
    s.find_on_battlefield(P0, &room_id()).expect("the Room")
}

fn unlocked(s: &GameState, room: ObjectId) -> Vec<SplitHalf> {
    s.object(room).unwrap().unlocked.clone()
}

fn cast_half(s: &GameState, card: ObjectId, half: SplitHalf) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::cast(P0, card).half(half).build(),
        &ApplyFlags::NONE,
    )
}

fn unlock(s: &GameState, room: ObjectId, door: SplitHalf) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::unlock(P0, room, door, Payment::from_pool()),
        &ApplyFlags::NONE,
    )
}

/// Rules 709.4 / 709.4a-c: off the stack a split card has both halves'
/// characteristics combined: both names, the combined mana cost (its
/// symbols kept apart, 709.4b), so both colors and the total mana value,
/// and both halves' abilities; 709.5a: one shared type line.
#[test]
fn a_room_card_has_both_halves_combined() {
    let s = Scenario::new().card_in_hand(P0, test_room()).build();
    let card = s.find_in_hand(P0, &room_id()).unwrap();
    let c = s.characteristics(card).unwrap();
    assert_eq!(c.name, "Test Foyer // Test Vault");
    assert!(c.has_name("Test Foyer") && c.has_name("Test Vault"));
    assert!(!c.has_name("Test"));
    assert_eq!(c.names().collect::<Vec<_>>(), ["Test Foyer", "Test Vault"]);
    assert_eq!(c.mana_value(), 6);
    assert_eq!(c.mana_cost.as_ref().unwrap().to_string(), "{1}{W}{3}{U}");
    assert_eq!(c.colors, vec![Color::White, Color::Blue]);
    assert_eq!(c.types, vec![CardType::Enchantment]);
    assert_eq!(c.subtypes, vec!["Room".to_string()]);
    assert_eq!(c.abilities.len(), 2);
    assert!(c.is_room());
}

/// Rule 709.3: a split card is cast as one of its halves, which the caster
/// chooses; a card that isn't split has no halves to choose.
#[test]
fn casting_a_room_takes_a_half() {
    let s = Scenario::new()
        .card_in_hand(P0, test_room())
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 6)
        .build();
    let card = s.find_in_hand(P0, &room_id()).unwrap();
    assert!(matches!(
        cast_from(&s, P0, card, vec![], Payment::from_pool()),
        Err(InvalidAction::InvalidChoice { .. })
    ));
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(matches!(
        cast_half(&s, bear, SplitHalf::Left),
        Err(InvalidAction::InvalidChoice { .. })
    ));
}

/// Rules 709.3a-b: only the half cast is evaluated (its mana cost is the
/// one paid) and exists on the stack: its name, mana value and color; the
/// card still has both halves (709.5b).
#[test]
fn a_room_spell_is_only_the_half_cast() {
    let s = Scenario::new()
        .card_in_hand(P0, test_room())
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.find_in_hand(P0, &room_id()).unwrap();
    // Test Vault costs {3}{U}: not with {W}{W}.
    assert!(matches!(
        cast_half(&s, card, SplitHalf::Right),
        Err(InvalidAction::CannotPayCost { .. })
    ));
    let s = cast_half(&s, card, SplitHalf::Left).unwrap();
    assert!(s.player(P0).mana_pool.is_empty(), "{{1}}{{W}} paid");
    let spell = spell_at(&s, 0);
    let c = s.characteristics(spell).unwrap();
    assert_eq!(c.name, "Test Foyer");
    assert!(!c.has_name("Test Vault"));
    assert_eq!(c.mana_value(), 2);
    assert_eq!(c.colors, vec![Color::White]);
    assert_eq!(c.abilities.len(), 1);
    assert!(c.split.is_some(), "both halves are still part of the card");
}

/// Rules 709.5d / 709.5h: the half cast enters with its unlocked
/// designation, and that is unlocking it: its "when you unlock this door"
/// triggers. The other half stays locked.
#[test]
fn the_half_cast_enters_unlocked_and_its_unlock_ability_triggers() {
    let s = Scenario::new()
        .card_in_hand(P0, test_room())
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.find_in_hand(P0, &room_id()).unwrap();
    let s = cast_half(&s, card, SplitHalf::Left).unwrap();
    let s = resolve_top(&s);
    let room = room_on_battlefield(&s);
    assert_eq!(unlocked(&s, room), vec![SplitHalf::Left]);
    assert_eq!(s.stack.len(), 1, "the unlock trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rules 709.5 / 709.5c: on the battlefield a locked half has no name,
/// mana cost or rules text: a fully locked Room is nameless, colorless,
/// with mana value 0 and no abilities; with one door unlocked it has that
/// half's (its static ability works, the locked half's doesn't).
#[test]
fn a_locked_half_has_no_name_mana_cost_or_text() {
    let s = Scenario::new()
        .permanent(P0, test_room())
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let room = room_on_battlefield(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let c = s.characteristics(room).unwrap();
    assert!(!c.is_named());
    assert_eq!(c.mana_value(), 0);
    assert!(c.colors.is_empty());
    assert!(c.abilities.is_empty());
    assert_eq!(c.types, vec![CardType::Enchantment], "the type line stays");
    assert_eq!(s.power(bear), Some(2), "Test Vault is locked");

    let s = Scenario::new()
        .permanent(P0, test_room())
        .unlocked(P0, &room_id(), &[SplitHalf::Right])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let room = room_on_battlefield(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let c = s.characteristics(room).unwrap();
    assert_eq!(c.name, "Test Vault");
    assert_eq!(c.mana_value(), 4);
    assert_eq!(c.colors, vec![Color::Blue]);
    assert_eq!(s.power(bear), Some(3), "Test Vault is unlocked");
}

/// Rules 709.5e / 116.2m: unlocking pays the locked half's mana cost as a
/// special action: no stack, and the player keeps priority; the door's
/// unlock ability triggers (709.5h).
#[test]
fn unlocking_a_door_pays_its_mana_cost() {
    let s = Scenario::new()
        .permanent(P0, test_room())
        .unlocked(P0, &room_id(), &[SplitHalf::Right])
        .mana(P0, ManaType::White, 2)
        .build();
    let room = room_on_battlefield(&s);
    let s = unlock(&s, room, SplitHalf::Left).unwrap();
    assert!(s.player(P0).mana_pool.is_empty());
    assert_eq!(unlocked(&s, room), vec![SplitHalf::Left, SplitHalf::Right]);
    assert_eq!(s.priority, Some(P0));
    assert_eq!(s.stack.len(), 1, "only the unlock trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rule 116.2m: only the Room's controller, any time they have priority
/// with an empty stack in a main phase of their turn, and only a locked
/// door whose cost they pay.
#[test]
fn unlocking_is_sorcery_timed_and_takes_a_locked_door() {
    let base = Scenario::new()
        .permanent(P0, test_room())
        .unlocked(P0, &room_id(), &[SplitHalf::Left])
        .mana(P0, ManaType::Blue, 4)
        .mana(P1, ManaType::Blue, 4);
    let s = base.clone().build();
    let room = room_on_battlefield(&s);
    // Already unlocked.
    assert!(unlock(&s, room, SplitHalf::Left).is_err());
    // Not their Room.
    let theirs = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(
        apply(
            &theirs,
            GameAction::unlock(P1, room, SplitHalf::Right, Payment::from_pool()),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // Not in combat.
    let s = base.clone().step(Step::BeginningOfCombat).build();
    assert!(unlock(&s, room, SplitHalf::Right).is_err());
    // Not while something is on the stack.
    let s = base.hand(P0, &[OPT]).build();
    let opt = s.find_in_hand(P0, &OPT).unwrap();
    let s = cast_from(&s, P0, opt, vec![], Payment::from_pool()).unwrap();
    assert!(unlock(&s, room, SplitHalf::Right).is_err());
    // Without the mana.
    let s = Scenario::new()
        .permanent(P0, test_room())
        .unlocked(P0, &room_id(), &[SplitHalf::Left])
        .mana(P0, ManaType::Blue, 3)
        .build();
    assert!(matches!(
        unlock(&s, room_on_battlefield(&s), SplitHalf::Right),
        Err(InvalidAction::CannotPayCost { .. })
    ));
}

/// Rule 709.5i: a Room is fully unlocked when it gets its second unlocked
/// designation: "whenever you fully unlock a Room" triggers then, once,
/// and not for the first door.
#[test]
fn fully_unlocking_is_getting_the_second_door() {
    let s = Scenario::new()
        .card_in_hand(P0, test_room())
        .permanent(P0, test_watcher())
        .library(P0, &[BEAR_CUB, BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let card = s.find_in_hand(P0, &room_id()).unwrap();
    let s = cast_half(&s, card, SplitHalf::Left).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "only the door's own trigger");
    let s = resolve_top(&s);
    let room = room_on_battlefield(&s);
    let hand = s.player(P0).hand.len();
    let s = unlock(&s, room, SplitHalf::Right).unwrap();
    assert_eq!(s.stack.len(), 1, "fully unlocked: the watcher triggers");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Rules 709.5f-g: "lock or unlock a door": with one door unlocked the
/// player chooses between locking it and unlocking the other; locking
/// removes the designation (and the half's abilities), and unlocking it
/// again triggers its unlock ability again (709.5h).
#[test]
fn locking_and_unlocking_doors_by_an_effect() {
    let s = Scenario::new()
        .permanent(P0, test_room())
        .unlocked(P0, &room_id(), &[SplitHalf::Left])
        .permanent(P0, test_key())
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let room = room_on_battlefield(&s);
    let key = s
        .find_on_battlefield(P0, &OracleId::new("test-key"))
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = act(
        &s,
        GameAction::activate(P0, key, 0)
            .targets(vec![Target::Object(room)])
            .build(),
    );
    let s = resolve_top(&s);
    // Options in door order: lock the left door, unlock the right one.
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChoiceOf { options },
            ..
        }) => assert_eq!(options.len(), 2),
        other => panic!("expected a choice of doors, got {other:?}"),
    }
    let locked = option(&s, P0, 0);
    assert!(unlocked(&locked, room).is_empty());
    assert!(locked.stack.is_empty(), "locking triggers nothing");
    let s = option(&s, P0, 1);
    assert_eq!(unlocked(&s, room), vec![SplitHalf::Left, SplitHalf::Right]);
    assert_eq!(s.power(bear), Some(3));

    // Fully locked, the only change is unlocking a door: still a choice
    // between the two doors; the left one's ability triggers.
    let s = Scenario::new()
        .permanent(P0, test_room())
        .permanent(P0, test_key())
        .build();
    let room = room_on_battlefield(&s);
    let key = s
        .find_on_battlefield(P0, &OracleId::new("test-key"))
        .unwrap();
    let s = act(
        &s,
        GameAction::activate(P0, key, 0)
            .targets(vec![Target::Object(room)])
            .build(),
    );
    let s = option(&resolve_top(&s), P0, 0);
    assert_eq!(unlocked(&s, room), vec![SplitHalf::Left]);
    assert_eq!(s.stack.len(), 1, "Test Foyer's unlock trigger");
}

/// Rule 709.5f: "unlock a locked door of [a Room]": with one locked door
/// there's nothing to choose.
#[test]
fn unlocking_the_only_locked_door_needs_no_choice() {
    let s = Scenario::new()
        .permanent(P0, test_room())
        .unlocked(P0, &room_id(), &[SplitHalf::Right])
        .build();
    let room = room_on_battlefield(&s);
    // "When this creature enters, unlock a locked door of target Room you
    // control."
    let unlocker = CardDefinition::creature(
        OracleId::new("test-unlocker"),
        "Test Unlocker",
        "{1}",
        &["Spirit"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Room").you_control(),
            )],
            Effect::unlock_door(Objects::Target(0)),
        )
        .with_text("When this creature enters, unlock a locked door of target Room you control."),
    );
    let s = Scenario::new()
        .card_in_hand(P0, unlocker)
        .mana(P0, ManaType::Blue, 1)
        .add_to(&s);
    let card = s.find_in_hand(P0, &OracleId::new("test-unlocker")).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = choose_targets(&s, P0, vec![Target::Object(room)]);
    let s = resolve_top(&s);
    assert_eq!(unlocked(&s, room), vec![SplitHalf::Left, SplitHalf::Right]);
    assert_eq!(s.stack.len(), 1, "Test Foyer's unlock trigger");
}

/// Rules 709.4a / 201.2a: a split card has each of its names; on the
/// battlefield, its unlocked doors' (709.5): "different names among
/// unlocked doors of Rooms you control" counts each, and the number of
/// unlocked doors among Rooms is the count of designations.
#[test]
fn a_rooms_names_and_unlocked_doors_are_counted() {
    let s = Scenario::new()
        .permanent(P0, test_room())
        .permanent(P0, test_room())
        .permanent(P0, test_room())
        .unlocked(P0, &room_id(), &[SplitHalf::Left, SplitHalf::Right])
        .unlocked(P0, &room_id(), &[SplitHalf::Left])
        .build();
    let rooms = ObjectFilter::permanent().subtype("Room").you_control();
    let amount = |what: Aggregate| {
        s.evaluate_amount(
            &Amount::Aggregate {
                over: Objects::Matching(rooms.clone()),
                what,
            },
            P0,
            None,
        )
    };
    assert_eq!(amount(Aggregate::DistinctNames), 2);
    assert_eq!(amount(Aggregate::UnlockedDoors), 3);
    assert_eq!(amount(Aggregate::Count), 3);
}

/// Rule 709.5d: a Room put onto the battlefield without being cast enters
/// with neither door unlocked (nothing triggers for a door); rule 400.7: a
/// Room that leaves and comes back is a new object, locked again.
#[test]
fn a_room_not_cast_enters_locked() {
    let id = OracleId::new("test-reanimate");
    // "Return target enchantment card from your graveyard to the
    // battlefield."
    let reanimate = CardDefinition::sorcery(id.clone(), "Test Return", "{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Enchantment)
                .you_control(),
        )],
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, reanimate)
        .card_in_graveyard(P0, test_room())
        .mana(P0, ManaType::Black, 1)
        .build();
    let room_card = s.player(P0).graveyard[0];
    // Rule 709.4: in the graveyard it has both names.
    assert!(s.characteristics(room_card).unwrap().has_name("Test Vault"));
    let spell = s.find_in_hand(P0, &id).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            spell,
            vec![Target::Object(room_card)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let room = room_on_battlefield(&s);
    assert!(unlocked(&s, room).is_empty());
    assert!(s.stack.is_empty(), "no door was unlocked");
    assert!(!s.characteristics(room).unwrap().is_named());
}

/// Rules 116.2m / 118.7a: "unlock costs you pay cost {1} less" takes {1}
/// off the generic part of the unlock cost (Test Vault's {3}{U} becomes
/// {2}{U}); two such abilities, {2}.
#[test]
fn unlock_cost_reductions_apply_to_the_generic_mana() {
    let reducer = || {
        CardDefinition::enchantment(OracleId::new("test-reducer"), "Test Reducer", "{1}")
            .with_ability(Ability::Static(StaticAbility::UnlockCostReduction {
                amount: 1,
            }))
    };
    let s = Scenario::new()
        .permanent(P0, test_room())
        .unlocked(P0, &room_id(), &[SplitHalf::Left])
        .permanent(P0, reducer())
        .build();
    let room = room_on_battlefield(&s);
    let cost = |s: &GameState| {
        mtg_engine::mechanics::room::unlock_cost(s, P0, room, SplitHalf::Right)
            .unwrap()
            .to_string()
    };
    assert_eq!(cost(&s), "{2}{U}");
    let s = Scenario::new().permanent(P0, reducer()).add_to(&s);
    assert_eq!(cost(&s), "{1}{U}");
    let s = Scenario::new().mana(P0, ManaType::Blue, 2).add_to(&s);
    let s = unlock(&s, room, SplitHalf::Right).unwrap();
    assert!(s.player(P0).mana_pool.is_empty());
}

/// Rules 106.6 / 116.2m: mana spendable only to unlock doors (and cast
/// Room spells: Smoky Lounge's) pays an unlock cost, but not another cost.
#[test]
fn mana_restricted_to_unlocking_pays_unlock_costs() {
    let s = Scenario::new()
        .permanent(P0, test_room())
        .unlocked(P0, &room_id(), &[SplitHalf::Right])
        .battlefield(P0, &[CREEPING_PEEPER])
        .mana(P0, ManaType::White, 1)
        .build();
    let peeper = s.find_on_battlefield(P0, &CREEPING_PEEPER).unwrap();
    let room = room_on_battlefield(&s);
    let s = act(&s, GameAction::activate(P0, peeper, 0).build());
    // Test Foyer's {1}{W}: {W} and the Peeper's {U}.
    let s = unlock(&s, room, SplitHalf::Left).unwrap();
    assert!(s.player(P0).mana_pool.is_empty());
}

/// Rules 709.5g-h: a door locked and unlocked again is unlocked again: its
/// "when you unlock this door" triggers once more.
#[test]
fn a_door_locked_and_unlocked_again_triggers_again() {
    let s = Scenario::new()
        .permanent(P0, test_room())
        .unlocked(P0, &room_id(), &[SplitHalf::Left, SplitHalf::Right])
        .permanent(P0, test_key())
        .permanent(P0, test_key())
        .build();
    let room = room_on_battlefield(&s);
    let keys: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Test Key")
        .collect();
    let use_key = |s: &GameState, key: ObjectId| {
        resolve_top(&act(
            s,
            GameAction::activate(P0, key, 0)
                .targets(vec![Target::Object(room)])
                .build(),
        ))
    };
    // Both unlocked: lock the left door (option 0) or the right (1).
    let s = option(&use_key(&s, keys[0]), P0, 0);
    assert_eq!(unlocked(&s, room), vec![SplitHalf::Right]);
    // Unlock the left door again (option 0) or lock the right (1).
    let s = option(&use_key(&s, keys[1]), P0, 0);
    assert_eq!(unlocked(&s, room), vec![SplitHalf::Left, SplitHalf::Right]);
    assert_eq!(s.stack.len(), 1, "Test Foyer's unlock trigger again");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rules 702.94a / 709.3a: a miracle cost that's the mana cost reduced by
/// {2} is each half's own: asked for as "{W} or {1}{U}", and the half cast
/// says which is paid.
#[test]
fn a_room_is_cast_for_the_miracle_cost_of_its_half() {
    let giver = CardDefinition::enchantment(OracleId::new("test-giver"), "Test Giver", "{1}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::card_in_hand()
                .you_own()
                .with_type(CardType::Enchantment),
            ability: Box::new(Ability::Miracle(
                mtg_engine::ability::KeywordCost::ItsManaCostLess(2),
            )),
        }));
    let room = test_room();
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .permanent(P0, giver)
        .battlefield(P0, &[ISLAND, ISLAND, PLAINS])
        .card_in_library(P0, room)
        .build();
    let s = advance_until(&s, |s| s.pending.is_some());
    let card = s.find_in_hand(P0, &room_id()).unwrap();
    let words = queries::request_for(&s, Some(P0)).unwrap().words.unwrap();
    let detail = words.detail.unwrap();
    assert!(detail.contains("{W} or {1}{U}"), "{detail}");
    let s = resolve_top(&option(&s, P0, 1));
    let offer = queries::pending_cast(&s).unwrap();
    assert_eq!(offer.mana.as_deref(), Some("{W} or {1}{U}"));
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let cast = |half, lands: &[ObjectId]| {
        let payment = Payment {
            alternative: Some(AlternativeCost::Miracle),
            ..Payment::tap(lands)
        };
        apply(
            &s,
            GameAction::cast(P0, card)
                .half(half)
                .payment(payment)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast(SplitHalf::Right, &plains).is_err());
    for (half, lands) in [(SplitHalf::Left, &plains), (SplitHalf::Right, &islands)] {
        let s = resolve_top(&cast(half, lands).unwrap());
        assert_eq!(unlocked(&s, room_on_battlefield(&s)), [half]);
    }
}
