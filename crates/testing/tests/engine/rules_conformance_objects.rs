//! Rules-conformance suite for objects, permanents, tokens, abilities and
//! card types, written from the Comprehensive Rules text rather than from
//! cards: objects and their controllers (109), permanents and their status
//! (110), tokens (111), spells (112), abilities (113), enchantments and Auras (303),
//! planeswalkers (306), zones and the stack (400, 405), linked abilities
//! (607) and double-faced cards (712). Behaviour already tested elsewhere
//! (`rules_tokens`, `rules_double_faced`, `rules_meld`, `rules_loyalty`,
//! `rules_auras`, `rules_linked_abilities`, `rules_zones`,
//! `rules_abilities`, `rules_conformance_lookback`) isn't repeated here.

use crate::cards;
use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn id(name: &str) -> OracleId {
    OracleId::new(format!("test-objects-{name}"))
}

fn mana(cost: &str) -> Cost {
    Cost::Mana(ManaCost::parse(cost).unwrap())
}

/// A vanilla creature costing {0}.
fn creature(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(id(name), name, "{0}", &["Beast"], power, toughness)
}

/// A free instant: `targets`, `effect`.
fn instant(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(id(name), name, "{0}").spell(targets, effect)
}

/// A free activated ability with this text.
fn ability(text: &str, targets: Vec<TargetSpec>, effect: Effect) -> Ability {
    Ability::activated(vec![mana("{0}")], targets, effect).with_text(text)
}

fn bf(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("{name} not on the battlefield"))
}

fn hand(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_in_hand_named(player, name)
        .unwrap_or_else(|| panic!("{name} not in hand"))
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn try_cast_named(
    s: &GameState,
    player: PlayerId,
    name: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    cast_from(
        s,
        player,
        hand(s, player, name),
        targets,
        Payment::from_pool(),
    )
}

fn cast_named(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    try_cast_named(s, player, name, targets).unwrap_or_else(|e| panic!("{e}"))
}

fn activate_named(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    text: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let index = ability_index(s, source, text);
    activate(s, player, source, index, targets, Payment::from_pool())
}

fn objects_named(s: &GameState, name: &str) -> usize {
    s.objects.values().filter(|o| o.card.name == name).count()
}

// ----- 109: objects --------------------------------------------------------

/// A creature with "{0}: You gain 1 life."
fn life_giver() -> CardDefinition {
    creature("Giver", 1, 1).with_ability(ability(
        "{0}: You gain 1 life.",
        vec![],
        Effect::gain_life(1),
    ))
}

/// Rules 109.1 / 113.1c / 113.9: an activated ability on the stack is an
/// object, but not a spell: "counter target spell" can't target it, while
/// "counter target activated or triggered ability" counters it.
#[test]
fn an_ability_on_the_stack_is_an_object_countered_only_as_an_ability() {
    let s = Scenario::new()
        .permanent(P0, life_giver())
        .card_in_hand(
            P0,
            instant("Spell Snare", vec![TargetSpec::spell()], Effect::counter(0)),
        )
        .card_in_hand(
            P0,
            instant(
                "Ability Snare",
                vec![TargetSpec::stack_ability()],
                Effect::counter(0),
            ),
        )
        .build();
    let giver = bf(&s, P0, "Giver");
    let s = activate_named(&s, P0, giver, "You gain", vec![]).unwrap();
    let on_stack = s.stack[0]
        .ability_id
        .expect("an ability on the stack is an object");
    assert!(
        try_cast_named(&s, P0, "Spell Snare", vec![Target::Object(on_stack)]).is_err(),
        "113.9: an ability isn't a spell"
    );
    let s = cast_named(&s, P0, "Ability Snare", vec![Target::Object(on_stack)]);
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 20, "the ability was countered");
}

/// Rule 109.2a: "creature card in your graveyard" means a card there: a
/// creature on the battlefield isn't one.
#[test]
fn a_card_in_a_zone_is_only_a_card_in_that_zone() {
    let raise = instant(
        "Raise",
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Creature)
                .you_own(),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, raise)
        .build();
    let on_battlefield = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let in_graveyard = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(try_cast_named(&s, P0, "Raise", vec![Target::Object(on_battlefield)]).is_err());
    let s = resolve_top(&cast_named(
        &s,
        P0,
        "Raise",
        vec![Target::Object(in_graveyard)],
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Rule 109.2b: "creature spell" means a spell on the stack: a creature
/// permanent isn't one, the creature spell is.
#[test]
fn a_spell_is_only_an_object_on_the_stack() {
    let snare = instant(
        "Creature Snare",
        vec![TargetSpec::creature_spell()],
        Effect::counter(0),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, FOREST, FOREST])
        .hand(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, snare)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(try_cast_named(&s, P0, "Creature Snare", vec![Target::Object(bear)]).is_err());
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::tap(&forests));
    let spell = spell_at(&s, 0);
    let s = cast_named(&s, P0, "Creature Snare", vec![Target::Object(spell)]);
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Rule 109.2c: "a red source of your choice" is a source in any zone it
/// can be in: a red spell on the stack can be chosen, as well as a red
/// permanent, and damage the spell would deal is prevented.
#[test]
fn a_source_may_be_a_spell_on_the_stack() {
    let ward_off = instant(
        "Ward Off",
        vec![],
        Effect::prevent_next_from_chosen_source(ObjectFilter::permanent().color(Color::Red), None),
    );
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .card_in_hand(P0, ward_off)
        .permanent(
            P1,
            CardDefinition::creature(id("Red Beast"), "Red Beast", "{R}", &["Beast"], 2, 2),
        )
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = resolve_top(&cast_named(&s, P0, "Ward Off", vec![]));
    // A choice between the red creature and the red spell.
    assert!(s.pending.is_some());
    let s = choose(&s, P0, vec![bolt]);
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 20);
}

/// Rules 109.3 / 110.5a: whether a permanent is tapped, and its counters,
/// aren't characteristics: a token copy of a tapped creature with a +1/+1
/// counter enters untapped, without the counter, with the creature's
/// printed power and toughness.
#[test]
fn status_and_counters_arent_characteristics_and_arent_copied() {
    let copier = instant(
        "Copier",
        vec![TargetSpec::creature()],
        Effect::CreateTokenCopies {
            attached_to: None,
            of: Objects::Target(0),
            count: Amount::Fixed(1),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            except: CopyExceptions::default(),
            tapped: false,
        },
    );
    let s = Scenario::new()
        .permanent_tapped(P0, creature("Model", 2, 2))
        .card_in_hand(P0, copier)
        .build();
    let model = bf(&s, P0, "Model");
    let mut s = s;
    s.object_mut(model)
        .unwrap()
        .counters
        .insert(CounterKind::PlusOnePlusOne, 1);
    assert_eq!(s.power(model), Some(3));
    let s = resolve_top(&cast_named(&s, P0, "Copier", vec![Target::Object(model)]));
    let copy = s
        .permanents()
        .find(|o| o.card.name == "Model" && o.id != model)
        .expect("a token copy");
    assert!(!copy.tapped);
    assert!(copy.counters.is_empty());
    assert_eq!(s.power(copy.id), Some(2));
}

/// A creature: "When this creature dies, you gain 3 life." and "Creatures
/// you control get +1/+1." (other creatures: "other creatures you control").
fn stealable() -> CardDefinition {
    creature("Prize", 1, 1)
        .with_ability(
            Ability::when_dies(Effect::gain_life(3))
                .with_text("When this creature dies, you gain 3 life."),
        )
        .with_ability(Ability::anthem(
            ObjectFilter::creature().you_control().other(),
            1,
            1,
        ))
}

/// P1's Prize given to P0 (Harmless Offering), P1 active with priority.
fn stolen_prize() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P1, stealable())
        .permanent(P0, creature("Pal", 2, 2))
        .permanent(P1, creature("Rival", 2, 2))
        .hand(P1, &[HARMLESS_OFFERING, DOOM_BLADE])
        .mana(P1, ManaType::Red, 3)
        .mana(P1, ManaType::Black, 2)
        .build();
    let prize = bf(&s, P1, "Prize");
    let s = give_away(&s, P1, prize);
    (s, prize)
}

/// Rule 109.5: "you" on a static ability is the current controller of the
/// object it's on: the stolen anthem pumps its new controller's creatures.
#[test]
fn you_on_a_static_ability_is_its_current_controller() {
    let (s, _) = stolen_prize();
    assert_eq!(s.power(bf(&s, P0, "Pal")), Some(3));
    assert_eq!(s.power(bf(&s, P1, "Rival")), Some(2));
}

/// Rules 109.4b / 109.5 / 405.4: a triggered ability is controlled by the
/// player who controlled its source when it triggered: the stolen creature
/// dies under P0's control (to P1's graveyard), and P0 gains the life.
#[test]
fn a_triggered_ability_is_controlled_by_its_sources_controller_when_it_triggered() {
    let (s, prize) = stolen_prize();
    let s = cast(
        &s,
        P1,
        &DOOM_BLADE,
        vec![Target::Object(prize)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "the dies trigger");
    assert_eq!(s.stack[0].controller, P0);
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P1).graveyard.len(), 3, "Offering, Blade, Prize");
}

/// Rules 109.4 / 109.4a / 109.5: a card in a graveyard has no controller,
/// and "you" on it is its owner; a mana ability is controlled by the
/// player activating it (as though it were on the stack), so a stolen
/// land's mana goes to its controller's pool.
#[test]
fn a_mana_ability_is_controlled_by_the_player_who_activates_it() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[FOREST])
        .hand(P1, &[HARMLESS_OFFERING])
        .mana(P1, ManaType::Red, 3)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = give_away(&s, P1, forest);
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.priority, Some(P0));
    let s = activate_for_mana(&s, P0, forest, 0, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    assert_eq!(s.player(P1).mana_pool.total(), 0);
    let offering = s.find_in_graveyard(P1, &HARMLESS_OFFERING).unwrap();
    assert_eq!(s.object(offering).unwrap().owner, P1);
}

// ----- 110: permanents -----------------------------------------------------

fn permanent_types() -> [CardType; 6] {
    [
        CardType::Artifact,
        CardType::Battle,
        CardType::Creature,
        CardType::Enchantment,
        CardType::Land,
        CardType::Planeswalker,
    ]
}

/// Rules 110.4a / 110.1 / 110.3: "permanent card" is a card of a permanent
/// type: an instant card isn't one, a creature card is, and it becomes a
/// permanent as it enters the battlefield, with its printed characteristics
/// as modified by continuous effects.
#[test]
fn a_permanent_card_is_one_of_a_permanent_type() {
    let reanimate = instant(
        "Reanimate",
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .any_type(&permanent_types())
                .you_own(),
        )],
        Effect::put_onto_battlefield(Objects::Target(0)),
    );
    let s = Scenario::new()
        .graveyard(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .permanent(
            P0,
            CardDefinition::enchantment(id("Anthem"), "Anthem", "{0}").with_ability(
                Ability::anthem(ObjectFilter::creature().you_control(), 1, 1),
            ),
        )
        .card_in_hand(P0, reanimate)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(try_cast_named(&s, P0, "Reanimate", vec![Target::Object(bolt)]).is_err());
    let s = resolve_top(&cast_named(
        &s,
        P0,
        "Reanimate",
        vec![Target::Object(bears)],
    ));
    let bears = s
        .find_on_battlefield(P0, &GRIZZLY_BEARS)
        .expect("a permanent now");
    assert_eq!(s.power(bears), Some(3), "2/2 printed, +1/+1");
}

/// Rule 110.4b: "permanent spell" is a spell of a permanent type: an
/// instant spell isn't one, a creature spell is.
#[test]
fn a_permanent_spell_is_one_of_a_permanent_type() {
    let snare = instant(
        "Permanent Snare",
        vec![TargetSpec::object(
            ObjectFilter::spell().any_type(&permanent_types()),
        )],
        Effect::counter(0),
    );
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .card_in_hand(P0, snare)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 1);
    assert!(try_cast_named(&s, P0, "Permanent Snare", vec![Target::Object(bolt)]).is_err());
    let s = cast_named(&s, P0, "Permanent Snare", vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// "Target artifact becomes a 3/3 artifact creature until end of turn."
fn animate() -> CardDefinition {
    instant(
        "Animate",
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_base_pt: Some((3, 3)),
                ..Default::default()
            }),
        ),
    )
}

/// Rules 110.5 / 110.5c: a tapped artifact that becomes a creature is a
/// tapped creature, and stays tapped when it stops being one: status
/// lasts until something changes it, relevant or not.
#[test]
fn a_permanent_keeps_its_status_when_its_types_change() {
    let s = Scenario::new()
        .permanent_tapped(P0, CardDefinition::artifact(id("Idol"), "Idol", "{0}"))
        .card_in_hand(P0, animate())
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let idol = bf(&s, P0, "Idol");
    let s = resolve_top(&cast_named(&s, P0, "Animate", vec![Target::Object(idol)]));
    assert!(s.is_creature(idol));
    assert!(s.object(idol).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(!s.is_creature(idol), "the effect ended");
    assert!(s.object(idol).unwrap().tapped, "nothing untapped it");
}

/// Rule 110.5d: only permanents have a status: a tapped creature returned
/// to its owner's hand is neither tapped nor untapped there, and cast
/// again it enters untapped.
#[test]
fn a_card_leaving_the_battlefield_leaves_its_status_behind() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[FOREST, FOREST])
        .card_in_hand(
            P0,
            instant(
                "Bounce",
                vec![TargetSpec::creature()],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
        )
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_named(&s, P0, "Bounce", vec![Target::Object(bears)]));
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::tap(&forests),
    ));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.object(bears).unwrap().tapped);
}

// ----- 111: tokens ---------------------------------------------------------

fn cat_token() -> CardDefinition {
    CardDefinition::creature_token("Cat", &[Color::White], &["Cat"], 1, 1)
}

fn copy_of(target: usize) -> Effect {
    Effect::CreateTokenCopies {
        attached_to: None,
        of: Objects::Target(target),
        count: Amount::Fixed(1),
        extra: vec![],
        extra_subtypes: vec![],
        player: None,
        except: CopyExceptions::default(),
        tapped: false,
    }
}

/// Rule 111.3: a token has only the characteristics the effect creating it
/// defines, and they're its copiable values: the Cat has no mana cost
/// (mana value 0), and a copy of it is the same white 1/1 Cat.
#[test]
fn a_tokens_characteristics_are_those_its_creator_defined() {
    let s = Scenario::new()
        .card_in_hand(
            P0,
            instant("Make Cat", vec![], Effect::create_tokens(cat_token(), 1)),
        )
        .card_in_hand(
            P0,
            instant("Copy", vec![TargetSpec::creature()], copy_of(0)),
        )
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Make Cat", vec![]));
    let cat = bf(&s, P0, "Cat Token");
    let chars = s.characteristics(cat).unwrap();
    assert_eq!(chars.mana_value(), 0);
    assert_eq!(chars.colors, vec![Color::White]);
    let s = resolve_top(&cast_named(&s, P0, "Copy", vec![Target::Object(cat)]));
    let copy = s
        .permanents()
        .find(|o| o.card.name == "Cat Token" && o.id != cat)
        .map(|o| o.id)
        .expect("a copy of the Cat");
    let copied = s.characteristics(copy).unwrap();
    assert_eq!(copied.colors, vec![Color::White]);
    assert_eq!(copied.mana_value(), 0);
    assert!(copied.has_subtype("Cat"));
    assert_eq!((s.power(copy), s.toughness(copy)), (Some(1), Some(1)));
}

/// Rule 111.5: a token a rule or effect says can't enter the battlefield
/// isn't created: with "Creatures can't enter the battlefield", creating a
/// Cat makes nothing.
#[test]
fn a_token_that_cant_enter_the_battlefield_isnt_created() {
    let barrier =
        CardDefinition::enchantment(id("Barrier"), "Barrier", "{0}").with_ability(Ability::Static(
            StaticAbility::cant_enter_battlefield(ObjectFilter::creature()),
        ));
    let s = Scenario::new()
        .permanent(P0, barrier)
        .card_in_hand(
            P0,
            instant("Make Cat", vec![], Effect::create_tokens(cat_token(), 1)),
        )
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Make Cat", vec![]));
    assert_eq!(objects_named(&s, "Cat Token"), 0);
}

/// Rule 111.5: a token that would be a copy of an instant or sorcery card
/// isn't created.
#[test]
fn a_token_copy_of_an_instant_card_isnt_created() {
    let copy = instant(
        "Copy Card",
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        copy_of(0),
    );
    let s = Scenario::new()
        .graveyard(P0, &[LIGHTNING_BOLT])
        .card_in_hand(P0, copy)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast_named(&s, P0, "Copy Card", vec![Target::Object(bolt)]));
    assert_eq!(s.permanents().count(), 0);
    assert_eq!(objects_named(&s, "Lightning Bolt"), 1, "the card only");
}

/// Rule 111.6: a token is subject to what affects permanents and its type
/// or subtype ("Cats you control get +1/+1", "destroy all creatures"), but
/// it isn't a card: it doesn't stay in the graveyard as one.
#[test]
fn a_token_is_affected_like_a_permanent_but_isnt_a_card() {
    let s = Scenario::new()
        .permanent(P0, cat_token())
        .permanent(
            P0,
            CardDefinition::enchantment(id("Cat Lord"), "Cat Lord", "{0}").with_ability(
                Ability::anthem(ObjectFilter::creature().subtype("Cat").you_control(), 1, 1),
            ),
        )
        .hand(P0, &[DAY_OF_JUDGMENT])
        .mana(P0, ManaType::White, 4)
        .build();
    let cat = bf(&s, P0, "Cat Token");
    assert_eq!(s.power(cat), Some(2));
    let s = resolve_top(&cast(
        &s,
        P0,
        &DAY_OF_JUDGMENT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(objects_named(&s, "Cat Token"), 0);
    assert_eq!(s.player(P0).graveyard.len(), 1, "Day of Judgment only");
}

/// Rules 111.7 / 111.8: a token put on top of its owner's library has left
/// the battlefield, and ceases to exist: the library has no token in it.
#[test]
fn a_token_put_into_a_library_ceases_to_exist() {
    let tuck = instant(
        "Tuck",
        vec![TargetSpec::creature()],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Top,
        },
    );
    let s = Scenario::new()
        .permanent(P0, cat_token())
        .card_in_hand(P0, tuck)
        .unknown_library(P0, 3)
        .build();
    let cat = bf(&s, P0, "Cat Token");
    let s = resolve_top(&cast_named(&s, P0, "Tuck", vec![Target::Object(cat)]));
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(objects_named(&s, "Cat Token"), 0);
}

/// Rule 111.8: a token that has left the battlefield can't move again: the
/// Cat returned to its owner's hand stays there when the same effect tries
/// to put it back onto the battlefield, and then ceases to exist.
#[test]
fn a_token_that_left_the_battlefield_cant_move_again() {
    let blink = instant(
        "Blink",
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)).named("returned"),
            Effect::put_onto_battlefield(Objects::named("returned")),
        ]),
    );
    let s = Scenario::new()
        .permanent(P0, cat_token())
        .card_in_hand(P0, blink)
        .build();
    let cat = bf(&s, P0, "Cat Token");
    let s = resolve_top(&cast_named(&s, P0, "Blink", vec![Target::Object(cat)]));
    assert!(s.find_on_battlefield_named(P0, "Cat Token").is_none());
    assert_eq!(objects_named(&s, "Cat Token"), 0);
    assert!(s.player(P0).hand.is_empty());
}

/// Rules 111.7 / 702.26d: a token that phases out doesn't leave the
/// battlefield, so it doesn't cease to exist: it phases back in during its
/// controller's next untap step, the same object.
#[test]
fn a_phased_out_token_doesnt_cease_to_exist() {
    let phase = instant(
        "Phase",
        vec![TargetSpec::creature()],
        Effect::PhaseOut {
            what: Objects::Target(0),
            cant_phase_in: None,
        },
    );
    let s = Scenario::new()
        .permanent(P0, cat_token())
        .card_in_hand(P0, phase)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cat = bf(&s, P0, "Cat Token");
    let s = resolve_top(&cast_named(&s, P0, "Phase", vec![Target::Object(cat)]));
    assert!(s.object(cat).unwrap().phased_out.is_some());
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(cat).unwrap().phased_out.is_none());
}

// ----- 111.10: predefined tokens -------------------------------------------

fn token(id: &OracleId) -> CardDefinition {
    cards::token(id).unwrap_or_else(|| panic!("token {id}"))
}

/// Rules 111.10 / 111.10a: a Treasure is a colorless Treasure artifact
/// token with "{T}, Sacrifice this token: Add one mana of any color"; the
/// effect creating it may add to it (here, tapped: rule 110.5b).
#[test]
fn a_treasure_token_sacrifices_for_one_mana_of_any_color() {
    let s = Scenario::new()
        .card_in_hand(
            P0,
            instant(
                "Make Treasure",
                vec![],
                Effect::create_tokens(token(&cards::token_ids::TREASURE), 2).tapped(),
            ),
        )
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Make Treasure", vec![]));
    let treasures: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Treasure Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(treasures.len(), 2);
    assert!(s.object(treasures[0]).unwrap().tapped, "created tapped");
    let chars = s.characteristics(treasures[0]).unwrap();
    assert!(chars.colors.is_empty());
    assert_eq!(chars.types, vec![CardType::Artifact]);
    assert!(chars.has_subtype("Treasure"));
    let mut s = s;
    s.object_mut(treasures[1]).unwrap().tapped = false;
    let s = activate_for_mana(&s, P0, treasures[1], 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    assert_eq!(objects_named(&s, "Treasure Token"), 1);
}

/// Rule 111.10b: a Food is a colorless Food artifact token with "{2}, {T},
/// Sacrifice this token: You gain 3 life."
#[test]
fn a_food_token_gains_three_life() {
    let s = Scenario::new()
        .permanent(P0, token(&cards::token_ids::FOOD))
        .mana(P0, ManaType::Green, 2)
        .build();
    let food = bf(&s, P0, "Food Token");
    assert!(s.characteristics(food).unwrap().colors.is_empty());
    let s = resolve_top(&activate(&s, P0, food, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(objects_named(&s, "Food Token"), 0);
}

/// Rule 111.10g: a Blood is a colorless Blood artifact token with "{1},
/// {T}, Discard a card, Sacrifice this token: Draw a card."
#[test]
fn a_blood_token_rummages() {
    let s = Scenario::new()
        .permanent(P0, token(&cards::token_ids::BLOOD))
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let blood = bf(&s, P0, "Blood Token");
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(bears)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, blood, 0, vec![], payment).unwrap());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(objects_named(&s, "Blood Token"), 0);
}

/// "Create a [Role] token attached to target creature."
fn role_maker(name: &str, role: CardDefinition) -> CardDefinition {
    instant(
        name,
        vec![TargetSpec::creature()],
        Effect::create_tokens(role, 1).attached_to(Objects::Target(0)),
    )
}

/// A 2/2 Hero with the `role` attached to it (and `others` on the
/// battlefield).
fn with_role(role: CardDefinition, others: Vec<CardDefinition>) -> (GameState, ObjectId) {
    let mut sc = Scenario::new()
        .permanent(P0, creature("Hero", 2, 2))
        .card_in_hand(P0, role_maker("Make Role", role))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    for card in others {
        sc = sc.permanent(P0, card);
    }
    let s = sc.build();
    let hero = bf(&s, P0, "Hero");
    let s = resolve_top(&cast_named(&s, P0, "Make Role", vec![Target::Object(hero)]));
    (s, hero)
}

/// Rules 111.10m / 303.7: a Royal Role is a colorless Aura Role enchantment
/// token with enchant creature and "Enchanted creature gets +1/+1 and has
/// ward {1}."
#[test]
fn a_royal_role_gives_plus_one_and_ward() {
    let (s, hero) = with_role(token(&cards::token_ids::ROYAL), vec![]);
    let role = bf(&s, P0, "Royal");
    let chars = s.characteristics(role).unwrap();
    assert!(chars.colors.is_empty());
    assert_eq!(chars.types, vec![CardType::Enchantment]);
    assert!(chars.has_subtype("Aura") && chars.has_subtype("Role"));
    assert_eq!(s.object(role).unwrap().attached_to, Some(hero));
    assert_eq!(s.power(hero), Some(3));
    assert!(
        s.abilities_of(hero)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref() == Some("Ward {1}")))
    );
}

/// Rule 111.10p: a Virtuous Role is a colorless Aura Role enchantment token
/// with enchant creature and "Enchanted creature gets +1/+1 for each
/// enchantment you control" (no card in the store makes one: built here
/// from the rule's definition).
#[test]
fn a_virtuous_role_counts_enchantments() {
    let enchantments = || Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .you_control(),
        ),
        what: Aggregate::Count,
    };
    let virtuous = CardDefinition::role_token("Virtuous").with_ability(Ability::Static(
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: enchantments(),
            toughness: enchantments(),
        },
    ));
    let (s, hero) = with_role(
        virtuous,
        vec![CardDefinition::enchantment(id("Shrine"), "Shrine", "{0}")],
    );
    assert_eq!(s.power(hero), Some(4), "the Role and the Shrine");
}

/// Attacks with the Hero, to the first priority in declare attackers with
/// its attack triggers on the stack.
fn hero_attacks(s: &GameState, hero: ObjectId) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, &[hero], P1)
}

/// Rule 111.10n: a Sorcerer Role gives +1/+1 and "Whenever this creature
/// attacks, scry 1."
#[test]
fn a_sorcerer_role_scries_when_the_creature_attacks() {
    let (s, hero) = with_role(token(&cards::token_ids::SORCERER), vec![]);
    assert_eq!(s.power(hero), Some(3));
    let s = hero_attacks(&s, hero);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Rule 111.10r: a Young Hero Role gives "Whenever this creature attacks,
/// if its toughness is 3 or less, put a +1/+1 counter on it."
#[test]
fn a_young_hero_role_grows_a_small_attacker() {
    let (s, hero) = with_role(token(&cards::token_ids::YOUNG_HERO), vec![]);
    let s = resolve_all(&hero_attacks(&s, hero));
    assert_eq!(s.power(hero), Some(3));
}

/// Rule 111.10s: a Map is a colorless Map artifact token with "{1}, {T},
/// Sacrifice this token: Target creature you control explores. Activate
/// only as a sorcery."
#[test]
fn a_map_token_explores_at_sorcery_speed() {
    let s = Scenario::new()
        .permanent(P0, token(&cards::token_ids::MAP))
        .permanent(P0, creature("Scout", 1, 1))
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let map = bf(&s, P0, "Map Token");
    let scout = bf(&s, P0, "Scout");
    let explore = activate(
        &s,
        P0,
        map,
        0,
        vec![Target::Object(scout)],
        Payment::from_pool(),
    );
    let stacked = explore.as_ref().unwrap();
    assert!(
        activate(
            &s,
            P1,
            map,
            0,
            vec![Target::Object(scout)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(stacked);
    assert!(
        s.find_in_hand(P0, &FOREST).is_some(),
        "a land revealed goes to the hand"
    );
    assert_eq!(objects_named(&s, "Map Token"), 0);
    let upkeep = Scenario::new()
        .step(Step::Upkeep)
        .permanent(P0, token(&cards::token_ids::MAP))
        .permanent(P0, creature("Scout", 1, 1))
        .mana(P0, ManaType::Blue, 1)
        .build();
    let map = bf(&upkeep, P0, "Map Token");
    let scout = bf(&upkeep, P0, "Scout");
    assert!(
        activate(
            &upkeep,
            P0,
            map,
            0,
            vec![Target::Object(scout)],
            Payment::from_pool()
        )
        .is_err(),
        "only as a sorcery"
    );
}

/// Rule 111.10x: a Heartwood is a red and green Heartwood artifact token
/// with "{T}: Add {R} or {G}."
#[test]
fn a_heartwood_token_taps_for_red_or_green() {
    let s = Scenario::new()
        .permanent(P0, token(&cards::token_ids::HEARTWOOD))
        .build();
    let wood = bf(&s, P0, "Heartwood Token");
    let mut colors = s.characteristics(wood).unwrap().colors.clone();
    colors.sort();
    let mut red_green = vec![Color::Red, Color::Green];
    red_green.sort();
    assert_eq!(colors, red_green);
    assert!(activate_for_mana(&s, P0, wood, 0, Payment::default(), ManaType::Blue).is_err());
    let s = activate_for_mana(&s, P0, wood, 0, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

/// Rule 111.13: a copy of a permanent spell becomes a token as it
/// resolves, but isn't "created": Doubling Season, which doubles tokens
/// created, doesn't double it.
#[test]
fn a_copy_of_a_permanent_spell_becomes_a_token_without_being_created() {
    let s = Scenario::new()
        .battlefield(P0, &[DOUBLING_SEASON])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .card_in_hand(
            P0,
            instant(
                "Twin",
                vec![TargetSpec::creature_spell()],
                Effect::copy_spell(0),
            ),
        )
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let s = resolve_all(&cast_named(&s, P0, "Twin", vec![Target::Object(bears)]));
    let all: Vec<&GameObject> = s
        .permanents()
        .filter(|o| o.card.name == "Grizzly Bears")
        .collect();
    assert_eq!(all.len(), 2, "the card and one token copy");
    assert_eq!(all.iter().filter(|o| o.card.is_token).count(), 1);
    assert!(
        all.iter().all(|o| o.entered_from == Some(Zone::Stack)),
        "each was a spell (608.3f)"
    );
}

/// Rules 111.13 / 608.3f: nor is it one of "the tokens you created this
/// turn": it's put onto the battlefield from the stack, which a token that
/// was created isn't.
#[test]
fn a_token_a_spell_copy_becomes_isnt_among_the_tokens_created() {
    let created = Amount::count_this_turn(
        EventFilter::enters(ObjectFilter::permanent().you_own().token(true))
            .without(EventPredicate::From(FilterZone::Stack)),
    );
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .card_in_hand(
            P0,
            instant(
                "Twin",
                vec![TargetSpec::creature_spell()],
                Effect::copy_spell(0),
            ),
        )
        .card_in_hand(
            P0,
            instant(
                "Tally",
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(
                        CardDefinition::creature_token("Imp", &[Color::Black], &["Imp"], 1, 1),
                        2,
                    ),
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: created,
                    },
                ]),
            ),
        )
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = Target::Object(spell_at(&s, 0));
    let s = resolve_all(&cast_named(&s, P0, "Twin", vec![bears]));
    let s = resolve_all(&cast_named(&s, P0, "Tally", vec![]));
    assert_eq!(s.player(P0).life, 22, "the two Imps");
}

// ----- 112: spells ---------------------------------------------------------

/// Rule 112.1: a spell is a card on the stack: casting moves the card from
/// its owner's hand to the top of the stack, where it stays as a spell until
/// it resolves.
#[test]
fn a_spell_is_a_card_moved_from_hand_to_the_top_of_the_stack() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
    let bears = spell_at(&s, 0);
    assert!(s.stack[0].is_spell());
    assert_eq!(s.object(bears).unwrap().card.name, "Grizzly Bears");
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let top = s.stack.last().unwrap();
    assert!(top.is_spell());
    assert_eq!(
        s.object(top.source_object()).unwrap().card.name,
        "Lightning Bolt",
        "the newest spell is on top"
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(spell_at(&s, 0), bears, "the other spell is still a spell");
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Rules 112.1a / 112.2: a copy of a spell is a spell with no card; its
/// owner and controller are the player who put it on the stack, while the
/// original spell stays owned and controlled by the player who cast it.
#[test]
fn a_copy_of_a_spell_is_a_spell_owned_by_the_player_who_copied_it() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .card_in_hand(
            P1,
            instant("Twin", vec![TargetSpec::spell()], Effect::copy_spell(0)),
        )
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast_named(&s, P1, "Twin", vec![Target::Object(bolt)]));
    assert_eq!(s.stack.len(), 2, "the bolt and its copy");
    let copy = spell_at(&s, 1);
    assert_ne!(copy, bolt);
    assert!(s.stack[1].is_spell(), "the copy is a spell");
    let copy_object = s.object(copy).unwrap();
    assert_eq!((copy_object.owner, copy_object.controller), (P1, P1));
    let original = s.object(bolt).unwrap();
    assert_eq!((original.owner, original.controller), (P0, P0));
    // Its controller, P1, may choose new targets for it (707.10c).
    let s = resolve_all(&choose_targets(&s, P1, vec![Target::Player(P0)]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 17));
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert!(
        s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_none(),
        "the copy had no card to put anywhere"
    );
}

/// Rule 112.2a: a copy of a card a player is told to create and may cast is
/// owned by that player, even when the card belongs to an opponent.
#[test]
fn a_cast_copy_of_an_opponents_card_is_owned_by_its_caster() {
    let thief = CardDefinition::sorcery(id("Thief"), "Thief", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .any_type(&[CardType::Instant])
                .owned_by(ControllerFilter::Opponent),
        )],
        Effect::CastCopyOf {
            what: Objects::Target(0),
            free: true,
            less: 0,
            cost: None,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, thief)
        .graveyard(P1, &[LIGHTNING_BOLT])
        .build();
    let theirs = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let mut s = resolve_top(&cast_named(&s, P0, "Thief", vec![Target::Object(theirs)]));
    let copy = loop {
        match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastCopy { copy, .. },
                ..
            }) => break *copy,
            Some(_) => s = option(&s, P0, 1),
            None => panic!("no cast-copy decision"),
        }
    };
    assert_eq!(s.object(copy).unwrap().owner, P0);
    let s = cast_from(
        &s,
        P0,
        copy,
        vec![Target::Player(P1)],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .unwrap();
    let spell = spell_at(&s, 0);
    let o = s.object(spell).unwrap();
    assert_eq!((o.owner, o.controller), (P0, P0));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

/// Rule 112.3: a spell's characteristics are its card's, as modified by
/// continuous effects: "creature spells you control are blue" makes the
/// green creature spell blue on the stack, and leaves the creature card in
/// hand and the instant spell as printed.
#[test]
fn a_spells_characteristics_are_modified_by_continuous_effects() {
    let paint = CardDefinition::enchantment(id("Paint"), "Paint", "{0}").with_ability(
        Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::spell()
                .with_type(CardType::Creature)
                .you_control(),
            changes: CharacteristicChanges {
                set_colors: Some(vec![Color::Blue]),
                ..Default::default()
            },
        }),
    );
    let s = Scenario::new()
        .permanent(P0, paint)
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let in_hand = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert_eq!(
        s.characteristics(in_hand).unwrap().colors,
        vec![Color::Green]
    );
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    assert_eq!(s.characteristics(bears).unwrap().colors, vec![Color::Blue]);
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 1);
    assert_eq!(s.characteristics(bolt).unwrap().colors, vec![Color::Red]);
}

// ----- 113: abilities ------------------------------------------------------

/// Rules 113.2 / 113.2d / 113.1a: abilities affect the object they're on,
/// other objects and players, with one-shot or continuous effects: "this
/// gets +1/+1 until end of turn" (continuous, on itself), "target creature
/// gets -1/-1 until end of turn" (another object) and "target player loses
/// 1 life" (one-shot, a player).
#[test]
fn abilities_affect_their_object_other_objects_and_players() {
    let card = creature("Shaper", 1, 1)
        .with_ability(ability(
            "{0}: This creature gets +1/+1 until end of turn.",
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ))
        .with_ability(ability(
            "{0}: Target creature gets -1/-1 until end of turn.",
            vec![TargetSpec::creature()],
            Effect::pump(0, -1, -1),
        ))
        .with_ability(ability(
            "{0}: Target player loses 1 life.",
            vec![TargetSpec::player()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(1),
            },
        ));
    let s = Scenario::new()
        .permanent(P0, card)
        .permanent(P1, creature("Foe", 3, 3))
        .build();
    let shaper = bf(&s, P0, "Shaper");
    let foe = bf(&s, P1, "Foe");
    let s = resolve_top(&activate_named(&s, P0, shaper, "This creature gets", vec![]).unwrap());
    let s = resolve_top(
        &activate_named(&s, P0, shaper, "Target creature", vec![Target::Object(foe)]).unwrap(),
    );
    let s = resolve_top(
        &activate_named(&s, P0, shaper, "Target player", vec![Target::Player(P1)]).unwrap(),
    );
    assert_eq!(s.power(shaper), Some(2));
    assert_eq!(s.power(foe), Some(2));
    assert_eq!(s.player(P1).life, 19);
    assert!(
        s.continuous_effects.len() >= 2,
        "the pumps last until end of turn"
    );
}

/// Rule 113.2c: an object with several instances of the same ability: each
/// works on its own, so two "whenever this attacks, you gain 1 life"
/// trigger twice.
#[test]
fn each_instance_of_an_ability_functions_independently() {
    let gain = || {
        Ability::triggered(Trigger::this_attacks(), vec![], Effect::gain_life(1))
            .with_text("Whenever this creature attacks, you gain 1 life.")
    };
    let s = Scenario::new()
        .permanent(
            P0,
            creature("Twice", 1, 1)
                .with_ability(gain())
                .with_ability(gain()),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let twice = bf(&s, P0, "Twice");
    let s = hero_attacks(&s, twice);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 113.3 / 113.3a: an instant's text is a spell ability, followed
/// only as the spell resolves: nothing happens as it's cast.
#[test]
fn a_spell_ability_is_followed_as_the_spell_resolves() {
    let s = Scenario::new()
        .card_in_hand(P0, instant("Balm", vec![], Effect::gain_life(3)))
        .build();
    let s = cast_named(&s, P0, "Balm", vec![]);
    assert_eq!(s.player(P0).life, 20);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rule 113.3c: a triggered ability is put on the stack the next time a
/// player would receive priority: a spell that gains life twice triggers
/// "whenever you gain life, draw a card" twice, but neither card is drawn
/// while the spell resolves; both triggers wait on the stack.
#[test]
fn a_triggered_ability_waits_for_the_next_priority() {
    let watcher = CardDefinition::enchantment(id("Scholar"), "Scholar", "{0}").with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you gain life, draw a card."),
    );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .card_in_hand(
            P0,
            instant(
                "Double Balm",
                vec![],
                Effect::seq(vec![Effect::gain_life(1), Effect::gain_life(1)]),
            ),
        )
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Double Balm", vec![]));
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.stack.len(), 2);
    assert_eq!(s.priority, Some(P0));
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
}

fn anthem_card() -> CardDefinition {
    CardDefinition::enchantment(id("Banner"), "Banner", "{0}").with_ability(Ability::anthem(
        ObjectFilter::creature().you_control(),
        1,
        1,
    ))
}

/// Rules 113.3d / 405.6b: a static ability works only while its permanent
/// is on the battlefield: the anthem in the hand does nothing; once it
/// resolves its effect applies at once, without anything going on the
/// stack.
#[test]
fn a_static_ability_works_on_the_battlefield_without_the_stack() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, anthem_card())
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(2));
    let s = resolve_top(&cast_named(&s, P0, "Banner", vec![]));
    assert!(s.stack.is_empty());
    assert_eq!(s.power(bears), Some(3));
}

/// Rules 113.4 / 405.6c: a mana ability doesn't use the stack: the mana is
/// in the pool at once, and the player who had priority still has it.
#[test]
fn a_mana_ability_resolves_at_once() {
    let s = Scenario::new().battlefield(P0, &[FOREST]).build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = activate_for_mana(&s, P0, forest, 0, Payment::default(), ManaType::Green).unwrap();
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    assert_eq!(s.priority, Some(P0));
}

/// A planeswalker "Test Walker" {0}, loyalty 3: "+1: You gain 1 life." and
/// "−1: You gain 2 life."
fn walker() -> CardDefinition {
    CardDefinition::planeswalker(id("Walker"), "Test Walker", "{0}", "Teferi", 3)
        .with_ability(Ability::loyalty(1, vec![], Effect::gain_life(1)))
        .with_ability(Ability::loyalty(-1, vec![], Effect::gain_life(2)))
}

/// Rules 113.5 / 306.5d / 306.5c: a loyalty ability may be activated only
/// at sorcery speed, and only once each turn for each permanent, whichever
/// of its loyalty abilities; the planeswalker's loyalty is the number of
/// loyalty counters on it.
#[test]
fn a_planeswalkers_loyalty_abilities_once_each_turn_at_sorcery_speed() {
    let s = Scenario::new()
        .permanent(P0, walker())
        .card_in_hand(P0, instant("Balm", vec![], Effect::gain_life(3)))
        .build();
    let pw = bf(&s, P0, "Test Walker");
    let loyalty = |s: &GameState| s.object(pw).unwrap().counter(&CounterKind::Loyalty);
    assert_eq!(loyalty(&s), 3);
    let with_spell = cast_named(&s, P0, "Balm", vec![]);
    assert!(
        activate(&with_spell, P0, pw, 0, vec![], Payment::from_pool()).is_err(),
        "the stack isn't empty"
    );
    let s = activate(&s, P0, pw, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(loyalty(&s), 4, "+1 is paid as the ability is activated");
    let s = resolve_top(&s);
    assert!(
        activate(&s, P0, pw, 1, vec![], Payment::from_pool()).is_err(),
        "one loyalty ability of this permanent each turn"
    );
    let upkeep = Scenario::new()
        .step(Step::Upkeep)
        .permanent(P0, walker())
        .build();
    let pw = bf(&upkeep, P0, "Test Walker");
    assert!(activate(&upkeep, P0, pw, 0, vec![], Payment::from_pool()).is_err());
}

/// Rules 113.2b / 113.6d: an alternative cost is an ability of the card,
/// and works on the stack, where the spell's cost is determined: "You may
/// pay {G} rather than pay this spell's mana cost" casts the {5}{G}
/// creature with one green mana.
#[test]
fn a_cards_alternative_cost_is_its_own_ability() {
    let giant = CardDefinition::creature(id("Giant"), "Giant", "{5}{G}", &["Giant"], 6, 6)
        .with_ability(Ability::alternative_cost(ManaCost::parse("{G}").unwrap()));
    let s = Scenario::new()
        .card_in_hand(P0, giant)
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = hand(&s, P0, "Giant");
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let payment = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], payment).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Giant").is_some());
}

/// Rule 113.6e: an object's ability modifying how it can be cast works from
/// the zone it's cast from: "You may cast this spell as though it had
/// flash" lets the creature be cast from the hand in the upkeep.
#[test]
fn an_ability_changing_how_its_card_is_cast_works_from_the_hand() {
    let ambusher = creature("Ambusher", 2, 2).with_ability(Ability::Static(
        StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::spell().this(),
        },
    ));
    let s = Scenario::new()
        .step(Step::Upkeep)
        .card_in_hand(P0, ambusher)
        .card_in_hand(P0, creature("Plain Bear", 2, 2))
        .build();
    assert!(try_cast_named(&s, P0, "Plain Bear", vec![]).is_err());
    let s = resolve_top(&cast_named(&s, P0, "Ambusher", vec![]));
    assert!(s.find_on_battlefield_named(P0, "Ambusher").is_some());
}

/// Rule 113.6f: an object's ability changing which zones it can be cast
/// from works from those zones: flashback casts the card from the
/// graveyard.
#[test]
fn an_ability_casting_its_card_from_another_zone_works_from_there() {
    let echo =
        instant("Echo", vec![], Effect::gain_life(2)).with_ability(Ability::flashback("{0}"));
    let s = Scenario::new().card_in_graveyard(P0, echo).build();
    let card = s.find_in_graveyard_named(P0, "Echo").unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], payment).unwrap());
    assert_eq!(s.player(P0).life, 22);
    assert!(s.exile.len() == 1, "exiled as it leaves the stack");
}

/// Rule 113.6h: an object's ability modifying how it enters works as it
/// enters, however it's put onto the battlefield: "This creature enters
/// tapped", returned from the graveyard by an effect.
#[test]
fn an_enters_ability_works_as_its_object_enters() {
    let sleeper = creature("Sleeper", 2, 2).with_ability(Ability::enters_tapped());
    let s = Scenario::new()
        .card_in_graveyard(P0, sleeper)
        .card_in_hand(
            P0,
            instant(
                "Return",
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::put_onto_battlefield(Objects::Target(0)),
            ),
        )
        .build();
    let card = s.find_in_graveyard_named(P0, "Sleeper").unwrap();
    let s = resolve_top(&cast_named(&s, P0, "Return", vec![Target::Object(card)]));
    let sleeper = bf(&s, P0, "Sleeper");
    assert!(s.object(sleeper).unwrap().tapped);
}

/// Rule 113.7: the source of an activated ability on the stack is the
/// object whose ability it is: damage the ability deals is dealt by that
/// creature, so its lifelink gains life.
#[test]
fn an_activated_abilitys_source_is_its_object() {
    let pinger = creature("Pinger", 1, 1)
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(ability(
            "{0}: This creature deals 1 damage to target player.",
            vec![TargetSpec::player()],
            Effect::damage(1, 0),
        ));
    let s = Scenario::new().permanent(P0, pinger).build();
    let pinger = bf(&s, P0, "Pinger");
    let s = resolve_top(
        &activate_named(&s, P0, pinger, "deals 1 damage", vec![Target::Player(P1)]).unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// "Target creature gains flying until end of turn" / "loses flying".
fn flight_spells() -> (CardDefinition, CardDefinition) {
    let gain = instant(
        "Gain Wings",
        vec![TargetSpec::creature()],
        Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
    );
    let lose = instant(
        "Clip Wings",
        vec![TargetSpec::creature()],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_keywords: vec![Keyword::Flying],
                ..Default::default()
            }),
        ),
    );
    (gain, lose)
}

/// Rules 113.10 / 113.10c / 113.1a: effects add ("gains") and remove
/// ("loses") abilities, and when both apply to the same ability the most
/// recent wins.
#[test]
fn the_latest_of_gaining_and_losing_an_ability_wins() {
    for (first, second, flies) in [
        ("Gain Wings", "Clip Wings", false),
        ("Clip Wings", "Gain Wings", true),
    ] {
        let (gain, lose) = flight_spells();
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .card_in_hand(P0, gain)
            .card_in_hand(P0, lose)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast_named(&s, P0, first, vec![Target::Object(bears)]));
        let s = resolve_top(&cast_named(&s, P0, second, vec![Target::Object(bears)]));
        assert_eq!(
            s.has_keyword(bears, Keyword::Flying),
            flies,
            "{first}, then {second}"
        );
    }
}

// ----- 303: enchantments ---------------------------------------------------

/// Rules 303.1 / 303.2: an enchantment is cast at sorcery speed (a main
/// phase of its controller's turn, with the stack empty), uses the stack,
/// and resolves onto the battlefield under its controller's control.
#[test]
fn an_enchantment_is_cast_at_sorcery_speed_and_resolves_onto_the_battlefield() {
    let upkeep = Scenario::new()
        .step(Step::Upkeep)
        .card_in_hand(P0, anthem_card())
        .build();
    assert!(try_cast_named(&upkeep, P0, "Banner", vec![]).is_err());
    let s = Scenario::new()
        .card_in_hand(P0, anthem_card())
        .card_in_hand(P0, instant("Balm", vec![], Effect::gain_life(3)))
        .build();
    let busy = cast_named(&s, P0, "Balm", vec![]);
    assert!(try_cast_named(&busy, P0, "Banner", vec![]).is_err());
    let s = cast_named(&s, P0, "Banner", vec![]);
    assert_eq!(s.stack.len(), 1, "it uses the stack");
    let s = resolve_top(&s);
    let banner = bf(&s, P0, "Banner");
    assert_eq!(s.object(banner).unwrap().controller, P0);
}

/// Rule 303.3: each word after the dash is a separate enchantment subtype:
/// an "Enchantment — Shrine Cartouche" is a Shrine and a Cartouche.
#[test]
fn each_enchantment_subtype_is_its_own() {
    let both = CardDefinition::enchantment(id("Relic"), "Relic", "{0}")
        .with_subtypes(&["Shrine", "Cartouche"]);
    let s = Scenario::new().permanent(P0, both).build();
    let relic = bf(&s, P0, "Relic");
    for subtype in ["Shrine", "Cartouche"] {
        let filter = ObjectFilter::permanent().subtype(subtype);
        assert_eq!(s.objects_matching(&filter, P0, None), vec![relic]);
    }
}

/// Rules 303.4b / 303.4m: an ability referring to "enchanted creature"
/// means whatever its permanent is attached to, even when that permanent
/// isn't an Aura: an Equipment with "Enchanted creature gets +1/+1"
/// pumps the creature it's attached to.
#[test]
fn enchanted_means_what_the_permanent_is_attached_to() {
    let charm = CardDefinition::equipment(id("Charm"), "Charm", "{0}", "{0}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1));
    let s = Scenario::new()
        .permanent(P0, charm)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let charm = bf(&s, P0, "Charm");
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let equip = ability_index(&s, charm, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            charm,
            equip,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(charm).unwrap().attached_to, Some(bears));
    assert_eq!(s.power(bears), Some(3));
}

/// An Aura: "Enchant creature. Enchanted creature gets +2/+2."
fn might() -> CardDefinition {
    CardDefinition::aura(id("Might"), "Might", "{0}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
}

/// "Target enchantment becomes a 3/3 creature in addition to its other
/// types until end of turn."
fn animate_enchantment() -> CardDefinition {
    instant(
        "Awaken",
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Enchantment),
        )],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_base_pt: Some((3, 3)),
                ..Default::default()
            }),
        ),
    )
}

/// Rule 303.4d: an Aura that's also a creature can't enchant anything: it
/// becomes unattached and is put into its owner's graveyard (a
/// state-based action).
#[test]
fn an_aura_that_becomes_a_creature_is_put_into_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, might())
        .card_in_hand(P0, animate_enchantment())
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_named(&s, P0, "Might", vec![Target::Object(bears)]));
    let aura = bf(&s, P0, "Might");
    assert_eq!(s.power(bears), Some(4));
    let s = resolve_top(&cast_named(&s, P0, "Awaken", vec![Target::Object(aura)]));
    assert!(s.find_on_battlefield_named(P0, "Might").is_none());
    assert!(s.find_in_graveyard_named(P0, "Might").is_some());
    assert_eq!(s.power(bears), Some(2));
}

/// Rule 303.4j: an effect that tries to attach an Aura to something it
/// can't legally enchant doesn't move it: the Aura with enchant creature
/// stays on the creature when told to attach to a land.
#[test]
fn an_aura_isnt_moved_onto_something_it_cant_enchant() {
    let mover = instant(
        "Shift",
        vec![
            TargetSpec::object(ObjectFilter::permanent().subtype("Aura")),
            TargetSpec::permanent(),
        ],
        Effect::Attach {
            what: Objects::Target(0),
            to: Objects::Target(1),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .card_in_hand(P0, might())
        .card_in_hand(P0, mover)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast_named(&s, P0, "Might", vec![Target::Object(bears)]));
    let aura = bf(&s, P0, "Might");
    let s = resolve_top(&cast_named(
        &s,
        P0,
        "Shift",
        vec![Target::Object(aura), Target::Object(forest)],
    ));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bears));
    assert_eq!(s.power(bears), Some(4));
}

/// Rule 303.5: a Saga is an enchantment with the subtype Saga (rule 715):
/// it enters with a lore counter and its chapter I triggers.
#[test]
fn a_saga_is_an_enchantment_subtype_with_chapters() {
    let saga = CardDefinition::saga(id("Saga"), "Tale", "{0}")
        .with_ability(Ability::chapter(&[1], vec![], Effect::gain_life(1)))
        .with_ability(Ability::chapter(&[2], vec![], Effect::gain_life(2)));
    let s = Scenario::new().card_in_hand(P0, saga).build();
    let s = resolve_top(&cast_named(&s, P0, "Tale", vec![]));
    let tale = bf(&s, P0, "Tale");
    let chars = s.characteristics(tale).unwrap();
    assert_eq!(chars.types, vec![CardType::Enchantment]);
    assert!(chars.has_subtype("Saga"));
    assert_eq!(s.object(tale).unwrap().counter(&CounterKind::lore()), 1);
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 21);
}

/// Rule 303.6: a Class is an enchantment with the subtype Class (rule 717):
/// it enters with no level, treated as level 1 (717.2d).
#[test]
fn a_class_is_an_enchantment_subtype_with_levels() {
    let class = CardDefinition::class(id("Class"), "Lessons", "{0}").class_level(
        2,
        "{1}",
        vec![Ability::anthem(
            ObjectFilter::creature().you_control(),
            1,
            1,
        )],
    );
    let s = Scenario::new().card_in_hand(P0, class).build();
    let s = resolve_top(&cast_named(&s, P0, "Lessons", vec![]));
    let lessons = bf(&s, P0, "Lessons");
    let chars = s.characteristics(lessons).unwrap();
    assert_eq!(chars.types, vec![CardType::Enchantment]);
    assert!(chars.has_subtype("Class"));
    assert_eq!(s.object(lessons).unwrap().class_level, None, "level 1");
}

// ----- 306: planeswalkers --------------------------------------------------

/// Rules 306.1 / 306.2 / 306.3 / 306.5 / 306.5a: a planeswalker is cast at
/// sorcery speed and resolves under its caster's control; its subtypes are
/// planeswalker types; loyalty is a characteristic only planeswalkers have,
/// the printed number off the battlefield, and it enters with that many
/// loyalty counters.
#[test]
fn a_planeswalker_is_cast_at_sorcery_speed_with_its_printed_loyalty() {
    let upkeep = Scenario::new()
        .step(Step::Upkeep)
        .card_in_hand(P0, walker())
        .build();
    assert!(try_cast_named(&upkeep, P0, "Test Walker", vec![]).is_err());
    let s = Scenario::new()
        .card_in_hand(P0, walker())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let card = hand(&s, P0, "Test Walker");
    assert_eq!(s.characteristics(card).unwrap().loyalty, Some(3));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.characteristics(bears).unwrap().loyalty, None);
    let s = resolve_top(&cast_named(&s, P0, "Test Walker", vec![]));
    let pw = bf(&s, P0, "Test Walker");
    assert_eq!(s.object(pw).unwrap().controller, P0);
    assert_eq!(s.object(pw).unwrap().counter(&CounterKind::Loyalty), 3);
    let teferis = ObjectFilter::permanent()
        .with_type(CardType::Planeswalker)
        .subtype("Teferi");
    assert_eq!(s.objects_matching(&teferis, P0, None), vec![pw]);
}

/// Rules 306.6 / 306.8: a planeswalker can be attacked, and damage dealt to
/// it (combat or not) removes that many loyalty counters.
#[test]
fn damage_to_a_planeswalker_removes_loyalty_counters() {
    let s = Scenario::new()
        .permanent(P1, walker())
        .permanent(P0, creature("Raider", 1, 1))
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let pw = bf(&s, P1, "Test Walker");
    let raider = bf(&s, P0, "Raider");
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(pw)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(pw).unwrap().counter(&CounterKind::Loyalty), 1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: raider,
                target: AttackTarget::Planeswalker(pw),
            }],
        )
        .build(),
    );
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_on_battlefield_named(P1, "Test Walker").is_none());
    assert!(s.find_in_graveyard_named(P1, "Test Walker").is_some());
}

/// Rule 306.9: a planeswalker with 0 loyalty is put into its owner's
/// graveyard as a state-based action, even under another player's control.
#[test]
fn a_planeswalker_with_no_loyalty_goes_to_its_owners_graveyard() {
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P1, walker())
        .hand(P1, &[HARMLESS_OFFERING])
        .mana(P1, ManaType::Red, 3)
        .card_in_hand(
            P1,
            instant(
                "Drain",
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Planeswalker),
                )],
                Effect::RemoveCounters {
                    from: Objects::Target(0),
                    counter: CounterKind::Loyalty,
                    count: Amount::Fixed(3),
                },
            ),
        )
        .build();
    let pw = bf(&s, P1, "Test Walker");
    let s = give_away(&s, P1, pw);
    let s = resolve_top(&cast_named(&s, P1, "Drain", vec![Target::Object(pw)]));
    assert!(s.find_on_battlefield_named(P0, "Test Walker").is_none());
    assert!(s.find_in_graveyard_named(P1, "Test Walker").is_some());
}

/// Rule 306.9: so is one that's also a creature, whatever its toughness and
/// though it's indestructible (it isn't destroyed): Gideon Blackblade on his
/// controller's turn, dealt damage that can't be prevented or with his last
/// loyalty counters removed.
#[test]
fn a_planeswalker_creature_with_no_loyalty_goes_to_the_graveyard() {
    let drain = |n: i32| {
        instant(
            "Drain",
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Planeswalker),
            )],
            Effect::RemoveCounters {
                from: Objects::Target(0),
                counter: CounterKind::Loyalty,
                count: Amount::Fixed(n),
            },
        )
    };
    for (n, stays) in [(3, true), (4, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[GIDEON_BLACKBLADE])
            .card_in_hand(P0, drain(n))
            .build();
        let gideon = s.find_on_battlefield(P0, &GIDEON_BLACKBLADE).unwrap();
        assert!(s.is_creature(gideon));
        let s = resolve_top(&cast_named(&s, P0, "Drain", vec![Target::Object(gideon)]));
        assert_eq!(s.object(gideon).is_some(), stays);
        let gone = s.find_in_graveyard(P0, &GIDEON_BLACKBLADE);
        assert_eq!(gone.is_some(), !stays);
    }
}

/// Rule 111.4: a token whose creating effect doesn't specify a name is
/// named its subtypes plus the word "Token": "create a 1/1 white Soldier
/// creature token" makes a "Soldier Token", a predefined Treasure (111.10a
/// names none) is a "Treasure Token", while a Royal Role (111.10m: "named
/// Royal") is "Royal".
#[test]
fn an_unnamed_token_is_named_its_subtypes_plus_token() {
    let soldier = CardDefinition::creature_token("Soldier", &[Color::White], &["Soldier"], 1, 1);
    let s = Scenario::new()
        .permanent(P0, soldier)
        .permanent(P0, token(&cards::token_ids::TREASURE))
        .build();
    let names: Vec<String> = s
        .permanents()
        .map(|o| s.characteristics(o.id).unwrap().name.clone())
        .collect();
    assert!(names.contains(&"Soldier Token".to_string()), "{names:?}");
    assert!(names.contains(&"Treasure Token".to_string()), "{names:?}");
}

// ----- 400: zones ----------------------------------------------------------

/// Rule 400.1: each player has their own library, hand and graveyard; the
/// exile zone is shared: cards each player exiles from their own graveyard
/// are in the one exile zone.
#[test]
fn each_player_has_their_own_graveyard_and_exile_is_shared() {
    let exile_all = instant(
        "Purge",
        vec![],
        Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard())),
    );
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[BEAR_CUB])
        .card_in_hand(P0, exile_all)
        .build();
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 1);
    let s = resolve_top(&cast_named(&s, P0, "Purge", vec![]));
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 0);
    assert_eq!(s.player(P0).graveyard.len(), 1, "the Purge itself");
}

/// Rules 400.4 / 400.4a: an instant card that would enter the battlefield
/// stays in its zone.
#[test]
fn an_instant_card_cant_enter_the_battlefield() {
    let s = Scenario::new()
        .graveyard(P0, &[LIGHTNING_BOLT])
        .card_in_hand(
            P0,
            instant(
                "Return Anything",
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::put_onto_battlefield(Objects::Target(0)),
            ),
        )
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast_named(
        &s,
        P0,
        "Return Anything",
        vec![Target::Object(bolt)],
    ));
    assert_eq!(s.permanents().count(), 0);
    assert_eq!(
        s.find_in_graveyard(P0, &LIGHTNING_BOLT),
        Some(bolt),
        "same object"
    );
}

/// Rule 400.5: the order of a library and of a graveyard doesn't change
/// unless something says so: cards discarded one after the other are in the
/// graveyard in that order, on top of what was there, and drawing doesn't
/// reorder the rest of the library.
#[test]
fn library_and_graveyard_keep_their_order() {
    let s = Scenario::new()
        .graveyard(P0, &[LIGHTNING_BOLT])
        .hand(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .permanent(P0, discarder())
        .build();
    let library = s.player(P0).library.clone();
    let first = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = discard_for_life(&s, first);
    let second = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = discard_for_life(&s, second);
    let order: Vec<OracleId> = s
        .player(P0)
        .graveyard
        .iter()
        .map(|g| s.object(*g).unwrap().card.oracle_id.clone().unwrap())
        .collect();
    assert_eq!(order, vec![LIGHTNING_BOLT, GRIZZLY_BEARS, BEAR_CUB]);
    assert_eq!(s.player(P0).library, library);
}

/// Rule 400.6: replacement effects from the moving object itself apply to
/// its move: Darksteel Colossus milled from the top of the library is
/// shuffled into it instead of going to the graveyard.
#[test]
fn an_objects_own_replacement_effect_applies_to_its_move() {
    let s = Scenario::new()
        .library(P0, &[DARKSTEEL_COLOSSUS, FOREST])
        .card_in_hand(
            P0,
            instant(
                "Mill",
                vec![],
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                },
            ),
        )
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Mill", vec![]));
    assert!(s.find_in_graveyard(P0, &DARKSTEEL_COLOSSUS).is_none());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Rules 400.7a / 112.4: an effect of a resolving spell that changes a
/// permanent spell's characteristics on the stack keeps applying to the permanent it becomes: the creature
/// spell given haste has haste on the battlefield.
#[test]
fn an_effect_on_a_permanent_spell_follows_it_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .card_in_hand(
            P0,
            instant(
                "Rush",
                vec![TargetSpec::creature_spell()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ),
        )
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = resolve_all(&cast_named(&s, P0, "Rush", vec![Target::Object(spell)]));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bears, Keyword::Haste));
}

/// Rule 400.8: a card in exile that's exiled doesn't change zones, but
/// becomes a new object.
#[test]
fn a_card_exiled_from_exile_becomes_a_new_object() {
    let s = Scenario::new()
        .exile(P0, &[GRIZZLY_BEARS])
        .card_in_hand(
            P0,
            instant(
                "Banish",
                vec![TargetSpec::object(ObjectFilter::card_in_exile())],
                Effect::exile(Objects::Target(0)),
            ),
        )
        .build();
    let before = exiled(&s, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_named(&s, P0, "Banish", vec![Target::Object(before)]));
    let after = exiled(&s, &GRIZZLY_BEARS);
    assert_ne!(after, before);
    assert!(s.object(before).is_none());
    assert_eq!(s.exile.len(), 1);
}

/// Rule 400.12: an instruction to do something to a zone ("shuffle your
/// graveyard into your library") is done to every card in it; the zone
/// itself stays, empty.
#[test]
fn an_instruction_about_a_zone_affects_every_card_in_it() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB, LIGHTNING_BOLT])
        .library(P0, &[FOREST])
        .card_in_hand(
            P0,
            CardDefinition::sorcery(id("Recall"), "Recall", "{0}").spell(
                vec![],
                Effect::PutIntoLibrary {
                    what: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                    position: LibraryPosition::Shuffled,
                },
            ),
        )
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Recall", vec![]));
    assert_eq!(s.player(P0).library.len(), 4);
    assert_eq!(s.player(P0).graveyard.len(), 1, "only Recall");
}

// ----- 405: the stack ------------------------------------------------------

/// Rule 405.2: each object put on the stack goes on top of those already
/// there, and the top one resolves first.
#[test]
fn the_last_object_put_on_the_stack_resolves_first() {
    let s = Scenario::new()
        .card_in_hand(P0, instant("Small Balm", vec![], Effect::gain_life(1)))
        .card_in_hand(P0, instant("Big Balm", vec![], Effect::gain_life(5)))
        .build();
    let s = cast_named(&s, P0, "Small Balm", vec![]);
    let s = cast_named(&s, P0, "Big Balm", vec![]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 25, "Big Balm, cast last, resolved first");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 26);
}

/// Rules 405.3 / 101.4: objects put on the stack at the same time go on in
/// APNAP order: the active player's first, lowest; the other player's on
/// top, resolving first.
#[test]
fn simultaneous_objects_go_on_the_stack_in_apnap_order() {
    let mourner = |name: &str| {
        CardDefinition::enchantment(id(name), name, "{0}").with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature()),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever a creature dies, you gain 1 life."),
        )
    };
    let s = Scenario::new()
        .permanent(P0, mourner("Mourner A"))
        .permanent(P1, mourner("Mourner B"))
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 2);
    assert_eq!(s.stack[0].controller, P0, "lowest");
    assert_eq!(s.stack[1].controller, P1);
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 21));
}

/// Rule 405.4: a spell has the characteristics of its card and is
/// controlled by its caster; an activated ability on the stack has its
/// ability's text and is controlled by the player who activated it.
#[test]
fn spells_and_abilities_on_the_stack() {
    let s = Scenario::new()
        .permanent(P0, life_giver())
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let chars = s.characteristics(spell).unwrap();
    assert_eq!(chars.name, "Grizzly Bears");
    assert_eq!(chars.mana_value(), 2);
    assert_eq!(chars.colors, vec![Color::Green]);
    assert_eq!(s.stack[0].controller, P0);
    let giver = bf(&s, P0, "Giver");
    let s = activate_named(&s, P0, giver, "You gain", vec![]).unwrap();
    assert_eq!(s.stack[1].controller, P0);
    assert_eq!(s.stack[1].text.as_deref(), Some("{0}: You gain 1 life."));
}

/// Rule 405.6a: effects don't go on the stack, but a delayed triggered
/// ability an effect creates does when it triggers: "At the beginning of
/// the next end step, you gain 3 life."
#[test]
fn a_delayed_trigger_goes_on_the_stack_when_it_triggers() {
    let s = Scenario::new()
        .card_in_hand(
            P0,
            instant(
                "Later",
                vec![],
                Effect::delayed(state::DelayedAt::NextEndStep, Effect::gain_life(3)),
            ),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Later", vec![]));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rules 405.6 / 405.6d: some things don't use the stack; special actions don't use the stack: playing a land puts it
/// onto the battlefield at once, and its player keeps priority.
#[test]
fn playing_a_land_doesnt_use_the_stack() {
    let s = Scenario::new().hand(P0, &[FOREST]).build();
    let s = play_land(&s, P0, &FOREST);
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(s.priority, Some(P0));
}

/// Rule 405.6e: turn-based actions don't use the stack: the draw step's
/// draw happens before anyone gets priority.
#[test]
fn the_draw_is_a_turn_based_action_off_the_stack() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .library(P0, &[FOREST, ISLAND])
        .build();
    let s = act(&s, GameAction::pass(P0));
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.turn.step, Step::Draw);
    assert_eq!(s.priority, Some(P0));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).hand.len(), 1, "drawn");
}

/// Rule 405.6f: state-based actions don't use the stack: a creature given
/// -2/-2 is put into the graveyard before anyone gets priority, with
/// nothing on the stack.
#[test]
fn state_based_actions_dont_use_the_stack() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(
            P0,
            instant(
                "Wither",
                vec![TargetSpec::creature()],
                Effect::pump(0, -2, -2),
            ),
        )
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_named(&s, P0, "Wither", vec![Target::Object(bears)]));
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.priority, Some(P0));
}

/// Rule 405.6g: a player may concede at any time, without priority and
/// with spells on the stack, and leaves the game at once.
#[test]
fn a_player_concedes_at_any_time() {
    let s = Scenario::new()
        .card_in_hand(P0, instant("Balm", vec![], Effect::gain_life(3)))
        .build();
    let s = cast_named(&s, P0, "Balm", vec![]);
    assert_eq!(s.priority, Some(P0));
    let s = act(&s, GameAction::Concede { player: P1 });
    assert!(s.is_finished());
    assert!(!s.player(P1).in_game());
}

// ----- 607: linked abilities -----------------------------------------------

/// "{0}: Exile target card from a graveyard" (with this).
fn exile_with_this() -> Ability {
    ability(
        "{0}: Exile target card from a graveyard.",
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::ExileWithSource(Objects::Target(0)),
    )
}

fn amount_of_exiled(what: Aggregate) -> Amount {
    Amount::Aggregate {
        over: Objects::ExiledWithThis,
        what,
    }
}

/// Rule 607.1b: abilities printed on either face of a transforming
/// double-faced card are linked: cards exiled by the front face's ability
/// are the ones the back face's ability counts.
#[test]
fn abilities_on_both_faces_of_a_double_faced_card_are_linked() {
    let dfc = OracleId::new("test-objects-linked-dfc");
    let back = CardDefinition::creature(dfc.clone(), "Keeper Risen", "", &["Spirit"], 3, 3)
        .with_ability(ability(
            "{0}: You gain 1 life for each card exiled with this creature.",
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: amount_of_exiled(Aggregate::Count),
            },
        ));
    let front = CardDefinition::creature(dfc, "Keeper", "{0}", &["Human"], 1, 1)
        .with_ability(exile_with_this())
        .with_ability(ability(
            "{0}: Transform this creature.",
            vec![],
            Effect::Transform(Objects::This),
        ))
        .with_back_face(back);
    let s = Scenario::new()
        .permanent(P0, front)
        .graveyard(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .build();
    let keeper = bf(&s, P0, "Keeper");
    let mut s = s;
    for card in [GRIZZLY_BEARS, BEAR_CUB] {
        let target = s.find_in_graveyard(P1, &card).unwrap();
        s = resolve_top(
            &activate_named(&s, P0, keeper, "Exile target", vec![Target::Object(target)]).unwrap(),
        );
    }
    let s = resolve_top(&activate_named(&s, P0, keeper, "Transform", vec![]).unwrap());
    assert_eq!(face_name(&s, keeper), "Keeper Risen");
    let s = resolve_top(&activate_named(&s, P0, keeper, "You gain 1 life", vec![]).unwrap());
    assert_eq!(s.player(P0).life, 22);
}

/// Rule 607.2i: "if it was kicked" refers to the kicker cost declared as the
/// card was cast: cast kicked it gains the life; put onto the battlefield
/// without being cast it doesn't.
#[test]
fn if_kicked_refers_only_to_the_kicker_paid_as_it_was_cast() {
    let kicked_card = || {
        CardDefinition::creature(id("Kicked"), "Kicked", "{0}", &["Soldier"], 1, 1)
            .with_ability(Ability::kicker("{0}"))
            .with_ability(
                Ability::triggered_if(
                    Trigger::this_enters(),
                    Condition::Kicked,
                    vec![],
                    Effect::gain_life(3),
                )
                .with_text("When this creature enters, if it was kicked, you gain 3 life."),
            )
    };
    let s = Scenario::new().card_in_hand(P0, kicked_card()).build();
    let card = hand(&s, P0, "Kicked");
    let s = resolve_all(&cast_from(&s, P0, card, vec![], kicked(&[])).unwrap());
    assert_eq!(s.player(P0).life, 23);
    let s = Scenario::new()
        .card_in_graveyard(P0, kicked_card())
        .card_in_hand(
            P0,
            instant(
                "Return",
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::put_onto_battlefield(Objects::Target(0)),
            ),
        )
        .build();
    let card = s.find_in_graveyard_named(P0, "Kicked").unwrap();
    let s = resolve_all(&cast_named(&s, P0, "Return", vec![Target::Object(card)]));
    assert!(s.find_on_battlefield_named(P0, "Kicked").is_some());
    assert_eq!(s.player(P0).life, 20);
}

/// Rule 607.2m: an ability preceded by an anchor word is linked to the
/// choice of that word: Glacierwood Siege with Temur chosen has the Temur
/// ability (an instant cast makes a player mill four), not the Sultai one.
#[test]
fn an_anchor_word_ability_is_linked_to_its_choice() {
    let s = Scenario::new()
        .hand(P0, &[GLACIERWOOD_SIEGE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .graveyard(P0, &[FOREST])
        .unknown_library(P1, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLACIERWOOD_SIEGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let siege = s.find_on_battlefield(P0, &GLACIERWOOD_SIEGE).unwrap();
    assert!(s.stack.is_empty());
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "the Temur trigger"
    );
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_all(&s);
    assert_eq!(s.player(P1).graveyard.len(), 4);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "not the Sultai ability"
    );
    let _ = siege;
}

/// Rule 607.3: a linked ability asking about "the exiled card" when several
/// were exiled with its pair gets every answer, summed for a number: the
/// life gained is the total mana value of both exiled cards.
#[test]
fn a_linked_ability_about_the_exiled_card_sees_every_exiled_card() {
    let vault = CardDefinition::artifact(id("Vault"), "Vault", "{0}")
        .with_ability(exile_with_this())
        .with_ability(ability(
            "{0}: You gain life equal to the exiled card's mana value.",
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: amount_of_exiled(Aggregate::TotalManaValue),
            },
        ));
    let s = Scenario::new()
        .permanent(P0, vault)
        .graveyard(P1, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .build();
    let vault = bf(&s, P0, "Vault");
    let mut s = s;
    for card in [GRIZZLY_BEARS, LIGHTNING_BOLT] {
        let target = s.find_in_graveyard(P1, &card).unwrap();
        s = resolve_top(
            &activate_named(&s, P0, vault, "Exile target", vec![Target::Object(target)]).unwrap(),
        );
    }
    let s = resolve_top(&activate_named(&s, P0, vault, "You gain life", vec![]).unwrap());
    assert_eq!(s.player(P0).life, 23, "2 + 1");
}

/// "As this enters, choose a color." with `abilities` referring to it.
fn chooser(abilities: Vec<Ability>) -> CardDefinition {
    let mut card = CardDefinition::enchantment(id("Prism"), "Prism", "{0}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color));
    for a in abilities {
        card = card.with_ability(a);
    }
    card
}

/// Rule 607.4: an ability may be part of more than one pair: "choose a
/// color" is linked both to "creatures of the chosen color get +1/+1" and
/// to "whenever you cast a spell of the chosen color, you gain 1 life".
#[test]
fn a_choice_may_be_linked_to_several_abilities() {
    let prism = chooser(vec![
        Ability::anthem(ObjectFilter::creature().chosen_color(), 1, 1),
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().chosen_color()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever you cast a spell of the chosen color, you gain 1 life."),
    ]);
    let s = Scenario::new()
        .card_in_hand(P0, prism)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Prism", vec![]));
    let s = option(&s, P0, GREEN);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(3));
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the cast trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

/// Rule 607.5a: an object that gains an ability referring to a choice
/// without the ability making that choice has an undefined choice, and
/// that part does nothing: the creature given "creatures of the chosen
/// color get +1/+1" pumps no creature.
#[test]
fn a_gained_ability_with_an_undefined_choice_does_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(
            P0,
            instant(
                "Inspire",
                vec![TargetSpec::creature()],
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::anthem(ObjectFilter::creature().chosen_color(), 1, 1),
                ),
            ),
        )
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_named(&s, P0, "Inspire", vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(2));
}

// ----- 712: double-faced cards ---------------------------------------------

/// A transforming double-faced card: "Day Self" {0} 1/1 with "{0}:
/// Transform this creature."; back face "Night Self" 3/3.
fn day_night() -> CardDefinition {
    let dfc = OracleId::new("test-objects-day-night");
    CardDefinition::creature(dfc.clone(), "Day Self", "{1}{G}", &["Human"], 1, 1)
        .with_ability(ability(
            "{0}: Transform this creature.",
            vec![],
            Effect::Transform(Objects::This),
        ))
        .with_back_face(
            CardDefinition::creature(dfc, "Night Self", "", &["Werewolf"], 3, 3).with_ability(
                ability(
                    "{0}: Transform this creature.",
                    vec![],
                    Effect::Transform(Objects::This),
                ),
            ),
        )
}

/// "Transform target permanent."
fn transformer() -> CardDefinition {
    instant(
        "Turn",
        vec![TargetSpec::permanent()],
        Effect::Transform(Objects::Target(0)),
    )
}

/// Rules 712.2 / 712.2b: a nonmodal double-faced card has an ability that
/// transforms it, turning it over to its back face (the face marked as the
/// back), and back again.
#[test]
fn a_transforming_card_turns_over_to_its_back_face_and_back() {
    let s = Scenario::new().permanent(P0, day_night()).build();
    let me = bf(&s, P0, "Day Self");
    let s = resolve_top(&activate_named(&s, P0, me, "Transform", vec![]).unwrap());
    assert_eq!(face_name(&s, me), "Night Self");
    assert_eq!(s.power(me), Some(3));
    let s = resolve_top(&activate_named(&s, P0, me, "Transform", vec![]).unwrap());
    assert_eq!(face_name(&s, me), "Day Self");
}

/// Rule 712.3b: a modal double-faced card's back face is the face it may be
/// cast as instead of its front; only its back face's characteristics
/// count then.
#[test]
fn a_modal_cards_back_face_is_cast_with_its_own_characteristics() {
    let mdfc = OracleId::new("test-objects-mdfc");
    let card = CardDefinition::creature(mdfc.clone(), "Front Hero", "{0}", &["Human"], 1, 1)
        .with_modal_back_face(CardDefinition::creature(
            mdfc,
            "Back Angel",
            "{0}",
            &["Angel"],
            4,
            4,
        ));
    let s = Scenario::new().card_in_hand(P0, card).build();
    let card = hand(&s, P0, "Front Hero");
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment::from_pool())
            .back_face(true)
            .build(),
    );
    let spell = spell_at(&s, 0);
    assert_eq!(s.characteristics(spell).unwrap().name, "Back Angel");
    let s = resolve_top(&s);
    let angel = s.permanents().find(|o| face_name(&s, o.id) == "Back Angel");
    assert!(angel.is_some());
}

/// Rules 713.1 / 713.1a / 713.6: the meld pair melded is one permanent,
/// represented by both cards, with their combined back face up.
#[test]
fn a_melded_permanent_is_one_object_of_two_cards_back_face_up() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGNAROK_DIVINE_DELIVERANCE])
        .build();
    let ragnarok = s
        .find_on_battlefield(P0, &RAGNAROK_DIVINE_DELIVERANCE)
        .unwrap();
    assert_eq!(s.permanents().count(), 1);
    assert_eq!(s.object(ragnarok).unwrap().melded.len(), 2);
    assert_eq!(
        s.characteristics(ragnarok).unwrap().name,
        "Ragnarok, Divine Deliverance"
    );
}

/// Rule 713.1c: a meld card can't be transformed: the instruction is
/// ignored; 713.5 / 713.5b: front face up on the battlefield, it has only
/// its front face's characteristics, so it stays Vanille.
#[test]
fn a_meld_card_cant_transform() {
    let s = Scenario::new()
        .battlefield(P0, &[VANILLE_CHEERFUL_LCIE])
        .card_in_hand(P0, transformer())
        .build();
    let vanille = s.find_on_battlefield(P0, &VANILLE_CHEERFUL_LCIE).unwrap();
    let s = resolve_top(&cast_named(&s, P0, "Turn", vec![Target::Object(vanille)]));
    assert_eq!(
        s.find_on_battlefield(P0, &VANILLE_CHEERFUL_LCIE),
        Some(vanille)
    );
    assert_eq!(face_name(&s, vanille), "Vanille, Cheerful l'Cie");
}

/// Rules 713.5 / 713.5a: a meld card on the stack has only its front face's
/// characteristics.
#[test]
fn a_meld_card_on_the_stack_has_its_front_face_only() {
    let s = Scenario::new()
        .hand(P0, &[VANILLE_CHEERFUL_LCIE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = cast(&s, P0, &VANILLE_CHEERFUL_LCIE, vec![], Payment::from_pool());
    let chars = s.characteristics(spell_at(&s, 0)).unwrap();
    assert_eq!(chars.name, "Vanille, Cheerful l'Cie");
    assert_eq!(chars.mana_value(), 4);
    assert_eq!((chars.power, chars.toughness), (Some(3), Some(2)));
}

/// Rule 713.8d: a replacement effect applied to a melded permanent
/// leaving the battlefield applies to both its cards: with "if a card
/// would be put into a graveyard, exile it instead", both are exiled.
#[test]
fn a_replacement_on_a_melded_permanent_leaving_applies_to_both_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGNAROK_DIVINE_DELIVERANCE, REST_IN_PEACE])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let ragnarok = s
        .find_on_battlefield(P0, &RAGNAROK_DIVINE_DELIVERANCE)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(ragnarok)],
        Payment::from_pool(),
    ));
    assert!(s.player(P0).graveyard.is_empty());
    let exiled: Vec<OracleId> = s
        .exile
        .iter()
        .filter_map(|e| s.object(*e).unwrap().card.oracle_id.clone())
        .collect();
    assert!(exiled.contains(&VANILLE_CHEERFUL_LCIE), "{exiled:?}");
    assert!(exiled.contains(&FANG_FEARLESS_LCIE), "{exiled:?}");
}

/// Rule 701.27e: transforming a permanent into an instant or sorcery face
/// does nothing.
#[test]
fn a_permanent_doesnt_transform_into_an_instant_face() {
    let dfc = OracleId::new("test-objects-spell-back");
    let card = CardDefinition::creature(dfc.clone(), "Caster", "{0}", &["Human"], 1, 1)
        .with_back_face(CardDefinition::instant(dfc, "Spell Side", ""));
    let s = Scenario::new()
        .permanent(P0, card)
        .card_in_hand(P0, transformer())
        .build();
    let caster = bf(&s, P0, "Caster");
    let s = resolve_top(&cast_named(&s, P0, "Turn", vec![Target::Object(caster)]));
    assert_eq!(face_name(&s, caster), "Caster");
    assert!(s.is_creature(caster));
}

/// Rule 712.8d: an ability of the front face letting the card be cast
/// transformed is considered when deciding whether the back-face spell can
/// be cast: disturb casts the card from the graveyard as its back face.
#[test]
fn a_front_face_ability_casting_it_transformed_is_considered() {
    let dfc = OracleId::new("test-objects-disturb");
    let card = CardDefinition::creature(dfc.clone(), "Villager", "{1}{W}", &["Human"], 1, 1)
        .with_ability(Ability::disturb("{W}"))
        .with_back_face(
            CardDefinition::creature(dfc, "Haunt", "", &["Spirit"], 2, 2)
                .with_color_indicator(&[Color::White]),
        );
    let s = Scenario::new()
        .card_in_graveyard(P0, card)
        .mana(P0, ManaType::White, 1)
        .build();
    let card = s.find_in_graveyard_named(P0, "Villager").unwrap();
    assert!(
        cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err(),
        "not from the graveyard without disturb"
    );
    let payment = Payment {
        alternative: Some(AlternativeCost::Disturb),
        ..Payment::from_pool()
    };
    let s = cast_from(&s, P0, card, vec![], payment).unwrap();
    assert_eq!(s.characteristics(spell_at(&s, 0)).unwrap().name, "Haunt");
}

/// Rule 712.12a: a face-down double-faced permanent can't transform; turned
/// face up, it has its front face up.
#[test]
fn a_face_down_double_faced_permanent_cant_transform() {
    let manifest = instant(
        "Manifest",
        vec![TargetSpec::object(ObjectFilter::card_in_hand())],
        Effect::PutOntoBattlefieldFaceDown {
            what: Objects::Target(0),
            face_down: mechanics::face_down::FaceDown::Manifest,
            under: None,
            tapped: false,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, day_night())
        .card_in_hand(P0, manifest)
        .card_in_hand(P0, transformer())
        .mana(P0, ManaType::Green, 2)
        .build();
    let card = hand(&s, P0, "Day Self");
    let s = resolve_top(&cast_named(&s, P0, "Manifest", vec![Target::Object(card)]));
    let face_down = s
        .permanents()
        .find(|o| o.face_down)
        .map(|o| o.id)
        .expect("a face-down permanent");
    let s = resolve_top(&cast_named(&s, P0, "Turn", vec![Target::Object(face_down)]));
    assert!(s.object(face_down).unwrap().face_down);
    assert_eq!(s.power(face_down), Some(2));
    let s = act(
        &s,
        GameAction::turn_face_up(P0, face_down)
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(face_name(&s, face_down), "Day Self");
    assert_eq!(s.power(face_down), Some(1));
}
