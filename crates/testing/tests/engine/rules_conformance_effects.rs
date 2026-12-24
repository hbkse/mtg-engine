//! Rules-conformance suite for the zones (400-408), the turn's steps
//! outside combat (500-505, 512-516), casting and activating (601, 602),
//! static abilities, mana and loyalty abilities (604-606), effects
//! (609-616), the general rules (700) and the special card kinds (705-717:
//! coin flips, dice, copies, face-down objects, Sagas, adventurers,
//! Classes), written from the Comprehensive Rules text rather than from
//! cards. Behaviour already tested elsewhere (the `rules_*` file for each
//! topic) isn't repeated here: this file covers the subrules no other test
//! showed.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::effect::{CardDestination, CardSource, TextWord};
use mtg_engine::state::DelayedAt;
use mtg_engine::*;

fn id(name: &str) -> OracleId {
    OracleId::new(format!("test-effects-{name}"))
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

/// A free sorcery: `targets`, `effect`.
fn sorcery(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(id(name), name, "{0}").spell(targets, effect)
}

/// A free activated ability with this text.
fn ability(text: &str, targets: Vec<TargetSpec>, effect: Effect) -> Ability {
    Ability::activated(vec![mana("{0}")], targets, effect).with_text(text)
}

/// An artifact with one free activated ability.
fn gadget(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::artifact(id(name), name, "{0}").with_ability(ability(
        "{0}: Do it.",
        targets,
        effect,
    ))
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

/// Activates the gadget named `name`'s ability 0 and resolves it.
fn use_gadget(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let source = bf(s, player, name);
    resolve_top(&activate(s, player, source, 0, targets, Payment::default()).unwrap())
}

/// "Destroy target enchantment."
fn shatter() -> CardDefinition {
    instant(
        "Shatter",
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Enchantment),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// "The number of [filter]".
fn count(filter: ObjectFilter) -> Amount {
    Amount::Aggregate {
        over: Objects::Matching(filter),
        what: Aggregate::Count,
    }
}

/// "You gain [amount] life."
fn gain(amount: Amount) -> Effect {
    Effect::GainLife {
        player: PlayerRef::Controller,
        amount,
    }
}

fn in_zone(s: &GameState, name: &str, zone: Zone) -> Vec<ObjectId> {
    s.objects
        .values()
        .filter(|o| o.card.name == name && o.zone == zone)
        .map(|o| o.id)
        .collect()
}

// ----- 400-408: zones ------------------------------------------------------

/// Rule 401.3: any player may count the cards in any player's library: the
/// view another player gets of the game hides which cards they are, never
/// how many.
#[test]
fn any_player_may_count_the_cards_in_any_library() {
    let s = Scenario::new()
        .library(P0, &[GRIZZLY_BEARS, FOREST, LIGHTNING_BOLT])
        .build();
    let view = s.view_for(P1);
    assert_eq!(view.player(P0).library.len(), 3);
    let top = view.player(P0).library[0];
    assert_ne!(
        view.object(top).unwrap().card.name,
        "Grizzly Bears",
        "which card it is stays hidden"
    );
}

/// Rule 402.1: the hand is where a player holds the cards they draw; at the
/// beginning of the game each player draws their starting hand size, seven,
/// and a card drawn later goes to the hand too.
#[test]
fn the_hand_holds_the_seven_cards_drawn_at_the_start_and_later_draws() {
    let mut g = Game::forests(20);
    for p in [P0, P1] {
        assert_eq!(g.s.player(p).hand.len(), 7);
        assert_eq!(g.s.player(p).library.len(), 13);
    }
    g.advance_to(2, Step::PrecombatMain);
    assert_eq!(g.s.player(P1).hand.len(), 8, "P1 drew in their draw step");
    assert!(
        g.s.player(P1)
            .hand
            .iter()
            .all(|&c| g.s.object(c).unwrap().zone == Zone::Hand(P1))
    );
}

/// Rules 403.2 / 609.2: an effect affects only the battlefield unless it
/// mentions another zone: "destroy all creatures" leaves creature cards in
/// hands and graveyards alone, and "creatures you control get +1/+1" doesn't
/// count a creature card in a graveyard or hand.
#[test]
fn an_effect_affects_only_the_battlefield_unless_it_says_otherwise() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .card_in_hand(
            P0,
            sorcery(
                "Wrath",
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            ),
        )
        .build();
    let in_hand = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let in_yard = s.player(P0).graveyard[0];
    let s = resolve_top(&cast_named(&s, P0, "Wrath", vec![]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.object(in_hand).unwrap().zone, Zone::Hand(P0));
    assert_eq!(
        s.object(in_yard).unwrap().zone,
        Zone::Graveyard(P0),
        "the card already in the graveyard is the same object"
    );
}

/// Rule 403.3: permanents exist only on the battlefield, and every object
/// there is a permanent: "count the permanents you control" counts the
/// lands and creatures on the battlefield, not the cards elsewhere.
#[test]
fn permanents_exist_only_on_the_battlefield() {
    let counter = gadget(
        "Counter",
        vec![],
        gain(count(ObjectFilter::permanent().you_control())),
    );
    let s = Scenario::new()
        .permanent(P0, counter)
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[GRIZZLY_BEARS, FOREST])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let s = use_gadget(&s, P0, "Counter", vec![]);
    assert_eq!(
        s.player(P0).life,
        23,
        "the gadget, the Bears and the Forest"
    );
}

/// Rule 404.3: if two or more cards are put into the same graveyard at the
/// same time, their owner may arrange them in any order: asked in a game
/// with a card that looks at that order (more in `rules_graveyard_order`).
#[test]
fn the_owner_orders_cards_put_into_a_graveyard_together() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .card_in_hand(
            P0,
            sorcery(
                "Exhume the top creature card",
                vec![],
                Effect::put_onto_battlefield(Objects::Matching(
                    ObjectFilter::top_creature_card_of_your_graveyard(),
                )),
            ),
        )
        .card_in_hand(
            P0,
            sorcery(
                "Wrath",
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            ),
        )
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Wrath", vec![]));
    assert!(
        s.pending.is_some(),
        "the owner is asked for the order of the two creature cards"
    );
}

/// Rule 406.2: to exile an object is to put it into exile from whatever
/// zone it's in: a permanent, a card in a graveyard and a card in a hand
/// are each exiled.
#[test]
fn exiling_puts_an_object_into_exile_from_any_zone() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .card_in_hand(
            P0,
            instant(
                "Banish",
                vec![
                    TargetSpec::creature(),
                    TargetSpec::object(ObjectFilter::card_in_graveyard()),
                ],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)),
                    Effect::exile(Objects::Target(1)),
                    Effect::exile(Objects::Matching(
                        ObjectFilter::card_in_hand().you_control(),
                    )),
                ]),
            ),
        )
        .hand(P0, &[FOREST])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.player(P1).graveyard[0];
    let s = resolve_top(&cast_named(
        &s,
        P0,
        "Banish",
        vec![Target::Object(bears), Target::Object(lions)],
    ));
    assert_eq!(in_zone(&s, "Grizzly Bears", Zone::Exile).len(), 1);
    assert_eq!(in_zone(&s, "Savannah Lions", Zone::Exile).len(), 1);
    assert_eq!(in_zone(&s, "Forest", Zone::Exile).len(), 1);
    assert!(s.player(P0).hand.is_empty());
}

/// "Exile target creature an opponent controls until this leaves the
/// battlefield."
fn jailer(name: &str) -> CardDefinition {
    CardDefinition::enchantment(id(name), name, "{0}").with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When this enters, exile target creature an opponent controls until this leaves the battlefield."),
    )
}

/// Rule 406.5: exiled cards that may return are kept apart by how they will
/// return: two cards exiled until two different permanents leave come back
/// each when its own exiler leaves.
#[test]
fn cards_exiled_by_different_permanents_return_each_with_its_own() {
    let s = Scenario::new()
        .card_in_hand(P0, jailer("Jail A"))
        .card_in_hand(P0, jailer("Jail B"))
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .card_in_hand(P0, shatter())
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast_named(&s, P0, "Jail A", vec![]));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let s = resolve_top(&cast_named(&s, P0, "Jail B", vec![]));
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    let s = resolve_top(&s);
    assert_eq!(
        s.permanents().filter(|o| o.controller == P1).count(),
        0,
        "both exiled"
    );
    let jail_b = bf(&s, P0, "Jail B");
    let s = resolve_all(&cast_named(&s, P0, "Shatter", vec![Target::Object(jail_b)]));
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "Jail A's card stays exiled"
    );
}

/// Rule 406.7: an object in exile that becomes exiled doesn't change zones,
/// but it becomes a new object, which has just been exiled: it's no longer
/// "exiled with" the permanent that first exiled it.
#[test]
fn exiling_an_exiled_card_makes_a_new_object() {
    let s = Scenario::new()
        .card_in_hand(P0, jailer("Jail"))
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(
            P0,
            instant(
                "Re-exile",
                vec![TargetSpec::object(ObjectFilter::card_in_exile())],
                Effect::exile(Objects::Target(0)),
            ),
        )
        .card_in_hand(P0, shatter())
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_named(&s, P0, "Jail", vec![]));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let exiled = in_zone(&s, "Grizzly Bears", Zone::Exile)[0];
    let s = resolve_top(&cast_named(
        &s,
        P0,
        "Re-exile",
        vec![Target::Object(exiled)],
    ));
    let now = in_zone(&s, "Grizzly Bears", Zone::Exile);
    assert_eq!(now.len(), 1, "still in exile");
    assert_ne!(now[0], exiled, "a new object");
    let jail = bf(&s, P0, "Jail");
    let s = resolve_all(&cast_named(&s, P0, "Shatter", vec![Target::Object(jail)]));
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "the new object isn't the one the Jail exiled"
    );
}

/// Rule 408.1: the command zone holds objects that aren't permanents and
/// can't be destroyed: an emblem there keeps applying through "destroy all
/// permanents".
#[test]
fn an_emblem_in_the_command_zone_isnt_a_permanent() {
    let s = Scenario::new()
        .permanent(
            P0,
            gadget(
                "Emblem Maker",
                vec![],
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: vec![Ability::anthem(
                        ObjectFilter::creature().you_control(),
                        1,
                        1,
                    )],
                },
            ),
        )
        .card_in_hand(
            P0,
            sorcery(
                "Armageddon",
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::permanent())),
            ),
        )
        .card_in_hand(P0, creature("Late", 1, 1))
        .build();
    let s = use_gadget(&s, P0, "Emblem Maker", vec![]);
    let emblem = s
        .objects
        .values()
        .find(|o| o.zone == Zone::Command)
        .expect("an emblem in the command zone")
        .id;
    let s = resolve_top(&cast_named(&s, P0, "Armageddon", vec![]));
    assert_eq!(s.object(emblem).unwrap().zone, Zone::Command);
    let s = resolve_top(&cast_named(&s, P0, "Late", vec![]));
    let late = bf(&s, P0, "Late");
    assert_eq!(s.power(late), Some(2), "the emblem still applies");
}

// ----- 500-516: turn structure ---------------------------------------------

/// P1's end step of turn 1, before P0's turn 2.
fn before_p0s_turn() -> Scenario {
    Scenario::new()
        .turn(1)
        .active_player(P1)
        .step(Step::End)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
}

/// An artifact: "`trigger`, you gain 1 life."
fn life_trigger(name: &str, trigger: Trigger) -> CardDefinition {
    CardDefinition::artifact(id(name), name, "{1}").with_ability(
        Ability::triggered(trigger, vec![], Effect::gain_life(1)).with_text("You gain 1 life."),
    )
}

/// Rule 500.3: a step in which no player gets priority (the untap step)
/// ends once its actions are done: after the last pass of P1's turn, the
/// next player to get priority is P0, in the upkeep, with P0's permanents
/// already untapped.
#[test]
fn the_untap_step_ends_on_its_own_without_priority() {
    let s = before_p0s_turn().battlefield_tapped(P0, &[FOREST]).build();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!((s.turn.step, s.priority), (Step::Upkeep, Some(P0)));
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(!s.object(forest).unwrap().tapped);
}

/// Rules 500.5b / 514.2: an "until end of turn" effect lasts through the
/// end step and ends in the cleanup step, not as the end step begins.
#[test]
fn until_end_of_turn_lasts_until_the_cleanup_step() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::PostcombatMain)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(
            P0,
            instant(
                "Growth",
                vec![TargetSpec::creature()],
                Effect::pump(0, 3, 3),
            ),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_named(&s, P0, "Growth", vec![Target::Object(bears)]));
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert_eq!(s.power(bears), Some(5), "still pumped in the end step");
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.power(bears), Some(2), "ended in cleanup");
}

/// Rules 500.12 / 500.6: nothing happens between steps: the last pass in
/// the precombat main phase leaves the game in the beginning of combat
/// step, its "at the beginning of combat" trigger already on the stack and
/// the active player with priority.
#[test]
fn no_game_events_happen_between_steps() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::PrecombatMain)
        .permanent(
            P0,
            life_trigger(
                "Bugle",
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            ),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = act(&s, GameAction::pass(P0));
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    assert_eq!(s.priority, Some(P0));
    assert_eq!(s.stack.len(), 1, "triggered as the step began");
}

/// Rules 505.1a / 505.1b: "first main phase" counts only this turn's main
/// phases: a Saga gets its lore counter as the precombat (first) main
/// phase begins, and not in a main phase added after an additional combat.
#[test]
fn only_the_first_main_phase_is_precombat() {
    let saga = CardDefinition::saga(id("Saga"), "Saga", "{0}").with_ability(Ability::chapter(
        &[1, 2, 3, 4],
        vec![],
        Effect::gain_life(1),
    ));
    let horn = gadget("Horn", vec![], Effect::additional_combat_and_main_phase());
    let s = Scenario::new()
        .turn(2)
        .step(Step::Draw)
        .permanent(P0, saga)
        .permanent(P0, horn)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let saga = bf(&s, P0, "Saga");
    let lore = |s: &GameState| s.object(saga).unwrap().counter(&CounterKind::lore());
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert_eq!(lore(&s), 2);
    let s = resolve_all(&s);
    let s = use_gadget(&s, P0, "Horn", vec![]);
    let mut s = s;
    let mut mains = 0;
    let mut last = s.turn.step;
    for _ in 0..200 {
        if s.turn.step == Step::End {
            break;
        }
        if s.turn.step != last && s.turn.step.is_main() {
            mains += 1;
        }
        last = s.turn.step;
        s = match s.pending.clone() {
            Some(Decision::DeclareAttackers { player }) => {
                act(&s, GameAction::declare_attackers(player, vec![]).build())
            }
            _ => act(&s, GameAction::pass(s.priority.unwrap())),
        };
    }
    assert_eq!(mains, 2, "two more main phases this turn");
    assert_eq!(lore(&s), 2, "no lore counter in the later main phases");
}

/// Rules 505.2 / 500.2: the main phase has no steps and ends when all
/// players pass in succession with the stack empty, not when a spell
/// resolves.
#[test]
fn the_main_phase_ends_when_all_pass_with_the_stack_empty() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::PrecombatMain)
        .card_in_hand(P0, creature("Cub", 1, 1))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = cast_named(&s, P0, "Cub", vec![]);
    let s = act(&s, GameAction::pass(P0));
    let s = act(&s, GameAction::pass(P1));
    assert!(s.find_on_battlefield_named(P0, "Cub").is_some());
    assert_eq!((s.turn.step, s.priority), (Step::PrecombatMain, Some(P0)));
    let s = act(&s, GameAction::pass(P0));
    assert_eq!(s.turn.step, Step::PrecombatMain);
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
}

/// Rule 505.6a: only the active player, and only in a main phase with the
/// stack empty, casts creature and sorcery spells: not in combat, not in
/// the opponent's main phase, not in response.
#[test]
fn sorcery_speed_spells_only_in_your_main_phase() {
    let base = || {
        Scenario::new()
            .turn(2)
            .card_in_hand(P0, creature("Cub", 1, 1))
            .card_in_hand(P0, sorcery("Ponder", vec![], Effect::gain_life(1)))
            .card_in_hand(P1, creature("Their Cub", 1, 1))
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
    };
    let s = base().step(Step::PrecombatMain).build();
    assert!(try_cast_named(&s, P0, "Cub", vec![]).is_ok());
    let s = base().step(Step::PostcombatMain).build();
    assert!(try_cast_named(&s, P0, "Ponder", vec![]).is_ok());
    let s = base().step(Step::BeginningOfCombat).build();
    assert!(
        try_cast_named(&s, P0, "Cub", vec![]).is_err(),
        "not in combat"
    );
    let s = base().step(Step::PrecombatMain).build();
    let s = act(&s, GameAction::pass(P0));
    assert_eq!(s.priority, Some(P1));
    assert!(
        try_cast_named(&s, P1, "Their Cub", vec![]).is_err(),
        "not in the other player's main phase"
    );
    let s = base().step(Step::PrecombatMain).build();
    let s = cast_named(&s, P0, "Cub", vec![]);
    assert!(
        try_cast_named(&s, P0, "Ponder", vec![]).is_err(),
        "not with a spell on the stack"
    );
}

/// Rules 505.6b / 305.2: in a main phase, with the stack empty, the active
/// player may play one land; playing it doesn't use the stack, so it's
/// there at once and nobody gets to respond; not with a spell on the
/// stack, and not a second one.
#[test]
fn playing_a_land_needs_an_empty_stack_and_doesnt_use_it() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::PrecombatMain)
        .hand(P0, &[FOREST, FOREST])
        .card_in_hand(P0, creature("Cub", 1, 1))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let with_spell = cast_named(&s, P0, "Cub", vec![]);
    let forest = with_spell.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        apply(
            &with_spell,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "not with a spell on the stack"
    );
    let s = play_land(&s, P0, &FOREST);
    assert!(s.stack.is_empty(), "no stack");
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(s.priority, Some(P0));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "one land a turn"
    );
}

/// Rule 513.1a: "at the beginning of your end step" (once printed "at end of
/// turn") triggers as the end step begins, on its controller's turn only.
#[test]
fn an_end_step_trigger_triggers_as_the_end_step_begins() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::PostcombatMain)
        .permanent(P0, life_trigger("Clock", Trigger::your_end_step()))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = act(&s, GameAction::pass(P0));
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.turn.step, Step::End);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End
    });
    assert!(s.stack.is_empty(), "not on the opponent's end step");
}

// ----- 601-602: casting spells and activating abilities ---------------------

/// "You may play the cards you own in exile this turn" (`cast_only`: "cast
/// spells from among them").
fn exile_permission(cast_only: bool) -> CardDefinition {
    gadget(
        if cast_only { "Caster" } else { "Player" },
        vec![],
        Effect::MayPlay {
            what: Objects::Matching(ObjectFilter::card_in_exile().you_own()),
            choose: None,
            until: PlayUntil::EndOfTurn,
            free: false,
            cast_only,
            terms: PlayTerms::default(),
        },
    )
}

/// Rule 601.1a: "playing a card" means playing it as a land or casting it as
/// a spell, whichever applies: "you may play" those cards lets a land card
/// be played (as the turn's land) and a creature card be cast, while "you
/// may cast" them leaves the land card where it is.
#[test]
fn playing_a_card_means_playing_a_land_or_casting_a_spell() {
    let base = |cast_only: bool| {
        Scenario::new()
            .turn(2)
            .permanent(P0, exile_permission(cast_only))
            .exile(P0, &[FOREST])
            .card_in_exile(P0, creature("Exiled Cub", 1, 1))
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = use_gadget(&base(false), P0, "Player", vec![]);
    let forest = in_zone(&s, "Forest", Zone::Exile)[0];
    let cub = in_zone(&s, "Exiled Cub", Zone::Exile)[0];
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(
        s.find_on_battlefield(P0, &FOREST).is_some(),
        "played as a land"
    );
    assert!(s.stack.is_empty());
    let s = resolve_top(&cast_from(&s, P0, cub, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Exiled Cub").is_some());

    let s = use_gadget(&base(true), P0, "Caster", vec![]);
    let forest = in_zone(&s, "Forest", Zone::Exile)[0];
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "\"cast\" doesn't let a land be played"
    );
}

/// Rules 601.3f / 406.3b: "you may cast spells from among the cards exiled
/// with this" covers a card it exiled face down only once its controller
/// may look at that card.
#[test]
fn a_face_down_exiled_card_is_cast_only_by_a_player_who_may_look_at_it() {
    let vault = CardDefinition::artifact(id("Vault"), "Vault", "{0}")
        .with_ability(ability(
            "{0}: Exile target card from a graveyard face down.",
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::ExileFaceDownWithSource(Objects::Target(0)),
        ))
        .with_ability(ability(
            "{0}: You may look at the cards exiled with this.",
            vec![],
            Effect::MayLookWhileExiled {
                what: Objects::ExiledWithThis,
                player: PlayerRef::Controller,
            },
        ))
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_exile().exiled_with_source(),
            cast_only: true,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
        }));
    let s = Scenario::new()
        .permanent(P0, vault)
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let vault = bf(&s, P0, "Vault");
    let bears = s.player(P1).graveyard[0];
    let s = resolve_top(
        &activate(
            &s,
            P0,
            vault,
            0,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let exiled = s.exile[0];
    assert!(s.object(exiled).unwrap().face_down);
    assert!(
        cast_from(&s, P0, exiled, vec![], Payment::from_pool()).is_err(),
        "nobody may look at it"
    );
    let s = resolve_top(&activate(&s, P0, vault, 1, vec![], Payment::default()).unwrap());
    let s = resolve_top(&cast_from(&s, P0, exiled, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// "You control an artifact."
fn controls_an_artifact() -> Condition {
    Condition::AmountAtLeast {
        amount: count(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        ),
        n: 1,
    }
}

/// Rule 601.6: what makes a spell's casting legal is judged once its
/// proposal is complete (601.2a-d); that paying its costs (601.2f-h), or
/// anything after it was cast, makes it illegal doesn't matter: "cast this
/// spell only if you control an artifact; as an additional cost, sacrifice
/// an artifact" may sacrifice the only artifact, and the spell resolves.
#[test]
fn a_cast_made_illegal_by_paying_its_costs_stays_cast() {
    let offering = CardDefinition::instant(id("Offering"), "Offering", "{0}")
        .with_ability(Ability::CastOnly(controls_an_artifact()))
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        )))
        .spell(vec![], Effect::gain_life(3));
    let s = Scenario::new()
        .permanent(
            P0,
            CardDefinition::artifact(id("Trinket"), "Trinket", "{0}"),
        )
        .card_in_hand(P0, offering.clone())
        .build();
    let trinket = bf(&s, P0, "Trinket");
    let s = cast_from(
        &s,
        P0,
        hand(&s, P0, "Offering"),
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(trinket)],
            ..Payment::from_pool()
        },
    )
    .expect("the proposal was legal");
    assert!(s.find_on_battlefield_named(P0, "Trinket").is_none());
    assert_eq!(resolve_top(&s).player(P0).life, 23);
    // Without an artifact, the proposal itself is illegal.
    let s = Scenario::new().card_in_hand(P0, offering).build();
    assert!(try_cast_named(&s, P0, "Offering", vec![]).is_err());
}

/// Rule 601.6a: a spell that had flash because a condition was met as its
/// casting began may finish being cast even if paying its costs ends that
/// condition: "you may cast this as though it had flash if you control an
/// artifact; as an additional cost, sacrifice an artifact", cast in the
/// upkeep by sacrificing the only artifact.
#[test]
fn conditional_flash_holds_through_the_costs_paid() {
    let ambush = CardDefinition::sorcery(id("Ambush"), "Ambush", "{0}")
        .with_ability(Ability::FlashIf(controls_an_artifact()))
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        )))
        .spell(vec![], Effect::gain_life(3));
    let s = Scenario::new()
        .step(Step::Upkeep)
        .permanent(
            P0,
            CardDefinition::artifact(id("Trinket"), "Trinket", "{0}"),
        )
        .card_in_hand(P0, ambush)
        .build();
    let trinket = bf(&s, P0, "Trinket");
    let s = cast_from(
        &s,
        P0,
        hand(&s, P0, "Ambush"),
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(trinket)],
            ..Payment::from_pool()
        },
    )
    .expect("it had flash as casting began");
    assert_eq!(resolve_top(&s).player(P0).life, 23);
}

/// Rule 602.1c: only an activated ability can be activated: asking to
/// activate a permanent's triggered or static ability is refused.
#[test]
fn only_activated_abilities_can_be_activated() {
    let watcher = creature("Watcher", 1, 1)
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![], Effect::gain_life(1))
                .with_text("When this enters, you gain 1 life."),
        )
        .with_ability(Ability::anthem(
            ObjectFilter::creature().you_control(),
            1,
            1,
        ))
        .with_ability(ability(
            "{0}: You gain 1 life.",
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new().permanent(P0, watcher).build();
    let w = bf(&s, P0, "Watcher");
    assert!(activate(&s, P0, w, 0, vec![], Payment::default()).is_err());
    assert!(activate(&s, P0, w, 1, vec![], Payment::default()).is_err());
    assert!(activate(&s, P0, w, 2, vec![], Payment::default()).is_ok());
}

/// Rule 602.4: activating an ability that alters costs doesn't affect the
/// abilities already on the stack: an ability activated for {0} resolves
/// though an ability making it cost {1} more resolved meanwhile; the next
/// activation costs {1}.
#[test]
fn a_cost_change_doesnt_reach_abilities_already_on_the_stack() {
    let tax = CardDefinition::enchantment(id("Tax"), "Tax", "{0}").with_ability(ability(
        "{0}: This gains \"Activated abilities of artifacts cost {1} more to activate\" until end of turn.",
        vec![],
        Effect::gain_ability(
            Objects::This,
            Ability::Static(StaticAbility::activation_cost_increase(
                ObjectFilter::permanent().with_type(CardType::Artifact),
                "{1}",
            )),
        ),
    ));
    let s = Scenario::new()
        .permanent(P0, tax)
        .permanent(P0, gadget("Spring", vec![], Effect::gain_life(1)))
        .build();
    let spring = bf(&s, P0, "Spring");
    let tax = bf(&s, P0, "Tax");
    let s = activate(&s, P0, spring, 0, vec![], Payment::default()).unwrap();
    let s = resolve_top(&activate(&s, P0, tax, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.stack.len(), 1, "the Spring's ability is still there");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    assert!(
        activate(&s, P0, spring, 0, vec![], Payment::default()).is_err(),
        "a new activation costs {{1}} more"
    );
}

/// Rule 602.5c: a restriction on an activated ability an object gained from
/// another object applies only to that ability as gained: a creature with
/// "{0}: You gain 1 life. Activate only once each turn." that gains an
/// identically worded ability may activate each once.
#[test]
fn a_gained_abilitys_restriction_is_its_own() {
    let once = || {
        ability(
            "{0}: You gain 1 life. Activate only once each turn.",
            vec![],
            Effect::gain_life(1),
        )
        .activate_only_once_each_turn()
    };
    let s = Scenario::new()
        .permanent(P0, creature("Monk", 1, 1).with_ability(once()))
        .card_in_hand(
            P0,
            instant(
                "Teach",
                vec![TargetSpec::creature()],
                Effect::gain_ability(Objects::Target(0), once()),
            ),
        )
        .build();
    let monk = bf(&s, P0, "Monk");
    let s = resolve_top(&cast_named(&s, P0, "Teach", vec![Target::Object(monk)]));
    assert_eq!(s.abilities_of(monk).len(), 2);
    let s = resolve_top(&activate(&s, P0, monk, 0, vec![], Payment::default()).unwrap());
    assert!(activate(&s, P0, monk, 0, vec![], Payment::default()).is_err());
    let s = resolve_top(
        &activate(&s, P0, monk, 1, vec![], Payment::default()).expect("the gained one is apart"),
    );
    assert!(activate(&s, P0, monk, 1, vec![], Payment::default()).is_err());
    assert_eq!(s.player(P0).life, 22);
}

/// Rule 602.5e: an ability with no timing restriction ("activate only as an
/// instant") may be activated whenever its controller has priority, in the
/// opponent's turn and in response to a spell, with no instant card needed.
#[test]
fn an_ability_activates_any_time_its_controller_has_priority() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::Upkeep)
        .permanent(P0, gadget("Spring", vec![], Effect::gain_life(1)))
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.priority, Some(P0));
    let spring = bf(&s, P0, "Spring");
    let s = activate(&s, P0, spring, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 18);
}

// ----- 604-606: static, mana and loyalty abilities -------------------------

/// Rule 604.5: some static abilities apply while the spell is on the stack:
/// "this spell can't be countered" stops a counterspell.
#[test]
fn a_static_ability_of_a_spell_works_on_the_stack() {
    let sure = CardDefinition::sorcery(id("Sure Thing"), "Sure Thing", "{0}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(vec![], Effect::gain_life(3));
    let s = Scenario::new()
        .card_in_hand(P0, sure)
        .hand(P1, &[COUNTERSPELL])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast_named(&s, P0, "Sure Thing", vec![]);
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 23, "it wasn't countered");
}

/// Rule 604.7: a static ability never uses last known information: once a
/// lord leaves the battlefield its bonus is gone at once, so a creature
/// with damage the bonus kept it alive through dies.
#[test]
fn a_static_ability_stops_when_its_source_leaves() {
    let s = Scenario::new()
        .active_player(P1)
        .permanent(
            P0,
            creature("Lord", 2, 2).with_ability(Ability::anthem(
                ObjectFilter::creature().you_control().other(),
                0,
                1,
            )),
        )
        .permanent(P0, creature("Squire", 1, 1))
        .hand(P1, &[LIGHTNING_BOLT])
        .card_in_hand(
            P1,
            instant("Prick", vec![TargetSpec::creature()], Effect::damage(1, 0)),
        )
        .mana(P1, ManaType::Red, 1)
        .build();
    let squire = bf(&s, P0, "Squire");
    let lord_now = bf(&s, P0, "Lord");
    let s = resolve_top(&cast_named(&s, P1, "Prick", vec![Target::Object(squire)]));
    assert_eq!(s.object(squire).unwrap().damage, 1, "a 1/2 with 1 damage");
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(lord_now)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield_named(P0, "Lord").is_none());
    assert!(
        s.find_on_battlefield_named(P0, "Squire").is_none(),
        "no bonus from the lord as it last existed"
    );
}

/// Rules 605.1 / 605.1a / 605.3 / 605.3b: "{T}: Add {G}" (no target, could
/// add mana, not a loyalty ability) is a mana ability: activated as any
/// activated ability is (its cost paid: a tapped Forest can't be tapped
/// again), but it resolves at once without using the stack.
#[test]
fn a_mana_ability_is_activated_like_any_and_resolves_at_once() {
    let s = Scenario::new().battlefield(P0, &[FOREST]).build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(s.priority, Some(P0));
    assert!(
        activate(&s, P0, forest, 0, vec![], Payment::default()).is_err(),
        "its cost can't be paid again"
    );
}

/// "{1}: Add {C}{C}."
fn battery() -> CardDefinition {
    CardDefinition::artifact(id("Battery"), "Battery", "{0}").with_ability(Ability::mana_ability(
        vec![mana("{1}")],
        Effect::produce(ManaProduce::Fixed(vec![
            ManaType::Colorless,
            ManaType::Colorless,
        ])),
    ))
}

/// Rule 605.3c: once a player begins to activate a mana ability, it can't be
/// activated again until it has resolved: "{1}: Add {C}{C}" can't pay its
/// own {1}.
#[test]
fn a_mana_ability_cant_pay_its_own_activation() {
    let s = Scenario::new().permanent(P0, battery()).build();
    let b = bf(&s, P0, "Battery");
    let itself = Payment {
        mana_sources: vec![ManaSource::new(b, 0, None)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, b, 0, vec![], itself).is_err());
    let s = Scenario::new()
        .permanent(P0, battery())
        .mana(P0, ManaType::Red, 1)
        .build();
    let b = bf(&s, P0, "Battery");
    let s = activate(&s, P0, b, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
}

/// Rules 605.4 / 605.4a / 605.1b: a triggered mana ability ("whenever you
/// tap a Forest for mana, add an additional {G}") triggers as any
/// triggered ability does, once for each event that matches, but resolves
/// right after the mana ability that triggered it, without the stack.
#[test]
fn a_triggered_mana_ability_triggers_normally_and_skips_the_stack() {
    let bloom =
        CardDefinition::enchantment(id("Bloom"), "Bloom", "{0}").with_ability(Ability::triggered(
            Trigger::TappedForMana(ObjectFilter::permanent().subtype("Forest").you_control()),
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green])),
        ));
    let s = Scenario::new()
        .permanent(P0, bloom)
        .battlefield(P0, &[FOREST, FOREST, MOUNTAIN])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = activate(&s, P0, forests[0], 0, vec![], Payment::default()).unwrap();
    let s = activate(&s, P0, forests[1], 0, vec![], Payment::default()).unwrap();
    let s = activate(&s, P0, mountain, 0, vec![], Payment::default()).unwrap();
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 4);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1, "no trigger");
}

/// Rules 605.5 / 605.5a: an ability with a target isn't a mana ability even
/// if it adds mana, and neither is a triggered ability that adds mana but
/// triggers on something other than a mana ability: both use the stack,
/// and the mana is added as they resolve.
#[test]
fn abilities_that_add_mana_but_arent_mana_abilities_use_the_stack() {
    let spigot = CardDefinition::artifact(id("Spigot"), "Spigot", "{0}").with_ability(ability(
        "{0}: Add {G}. Target player gains 1 life.",
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::add_mana(ManaType::Green),
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(1),
            },
        ]),
    ));
    let s = Scenario::new()
        .step(Step::Upkeep)
        .permanent(P0, spigot)
        .build();
    let spigot = bf(&s, P0, "Spigot");
    let s = activate(
        &s,
        P0,
        spigot,
        0,
        vec![Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1, "on the stack");
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(s.player(P1).life, 21);

    let fountain = CardDefinition::artifact(id("Fountain"), "Fountain", "{0}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::add_mana(ManaType::Red),
        )
        .with_text("At the beginning of your upkeep, add {R}."),
    );
    let s = before_p0s_turn().permanent(P0, fountain).build();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!(s.turn.step, Step::Upkeep);
    assert_eq!(s.stack.len(), 1, "the upkeep trigger is on the stack");
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Rule 605.5b: a spell is never a mana ability, even one that adds mana:
/// it's cast onto the stack, may be countered, and adds its mana only as
/// it resolves.
#[test]
fn a_spell_that_adds_mana_is_not_a_mana_ability() {
    let ritual = instant("Ritual", vec![], Effect::add_mana(ManaType::Black));
    let s = Scenario::new().card_in_hand(P0, ritual.clone()).build();
    let s = cast_named(&s, P0, "Ritual", vec![]);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);

    let s = Scenario::new()
        .card_in_hand(P0, ritual)
        .hand(P1, &[COUNTERSPELL])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast_named(&s, P0, "Ritual", vec![]);
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).mana_pool.total(), 0, "countered");
}

/// A planeswalker with loyalty `loyalty`: "+1: You gain 1 life." and "−2:
/// You gain 10 life."
fn walker(loyalty: u32) -> CardDefinition {
    CardDefinition::planeswalker(id("Walker"), "Walker", "{0}", "Test", loyalty)
        .with_ability(
            Ability::loyalty(1, vec![], Effect::gain_life(1)).with_text("+1: You gain 1 life."),
        )
        .with_ability(
            Ability::loyalty(-2, vec![], Effect::gain_life(10)).with_text("−2: You gain 10 life."),
        )
}

/// Rules 606.1 / 606.6: a loyalty ability's negative cost can't be paid
/// without that many loyalty counters: a planeswalker with one loyalty may
/// activate its +1, not its −2; with an additional [+1] cost (606.5) the
/// total is −1, which it can pay.
#[test]
fn a_negative_loyalty_cost_needs_that_many_counters() {
    let s = Scenario::new().permanent(P0, walker(1)).build();
    let w = bf(&s, P0, "Walker");
    assert!(activate(&s, P0, w, 1, vec![], Payment::default()).is_err());
    let plus = activate(&s, P0, w, 0, vec![], Payment::default()).unwrap();
    assert_eq!(plus.object(w).unwrap().counter(&CounterKind::Loyalty), 2);

    let s = Scenario::new()
        .permanent(P0, walker(1))
        .permanent(
            P0,
            CardDefinition::enchantment(id("Tithe"), "Tithe", "{0}")
                .with_ability(Ability::Static(StaticAbility::AdditionalLoyaltyCost(1))),
        )
        .build();
    let w = bf(&s, P0, "Walker");
    let s = activate(&s, P0, w, 1, vec![], Payment::default()).expect("−2 and +1 is −1");
    assert!(
        s.find_on_battlefield_named(P0, "Walker").is_none(),
        "no loyalty left"
    );
    assert_eq!(resolve_top(&s).player(P0).life, 30);
}

// ----- 609-613: effects ----------------------------------------------------

/// Rules 609.1 / 610.1: a resolving spell's "destroy all creatures" is a
/// one-shot effect: it happens once and is over, so a creature cast
/// afterwards survives; a static ability's "creatures get -1/-1" is a
/// continuous effect that applies to it too.
#[test]
fn a_one_shot_effect_happens_once_a_static_ability_keeps_applying() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(
            P0,
            sorcery(
                "Wrath",
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            ),
        )
        .card_in_hand(P0, creature("Late", 3, 3))
        .permanent(
            P1,
            CardDefinition::enchantment(id("Blight"), "Blight", "{0}")
                .with_ability(Ability::anthem(ObjectFilter::creature(), -1, -1)),
        )
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Wrath", vec![]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = resolve_top(&cast_named(&s, P0, "Late", vec![]));
    let late = bf(&s, P0, "Late");
    assert_eq!(s.power(late), Some(2), "only the static ability applies");
}

/// Rule 609.3: an effect that tries to do something impossible does as
/// much as it can: "target player discards two cards" with one card in
/// hand discards that one.
#[test]
fn an_effect_does_as_much_as_possible() {
    let s = Scenario::new()
        .card_in_hand(
            P0,
            sorcery(
                "Mind Rot",
                vec![TargetSpec::player()],
                Effect::Discard {
                    player: PlayerRef::Target(0),
                    count: Some(Amount::Fixed(2)),
                },
            ),
        )
        .hand(P1, &[FOREST])
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Mind Rot", vec![Target::Player(P1)]));
    let s = match s.pending {
        Some(Decision::Discard { player, .. }) => {
            let objects = s.player(player).hand.clone();
            act(&s, GameAction::ChooseObjects { player, objects })
        }
        _ => s,
    };
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

/// Rule 609.6: some continuous effects are prevention effects: "prevent all
/// damage that would be dealt to you this turn" lasts the turn and applies
/// to damage dealt after the spell that created it resolved.
#[test]
fn a_continuous_effect_can_be_a_prevention_effect() {
    let s = Scenario::new()
        .active_player(P1)
        .card_in_hand(
            P0,
            instant(
                "Shelter",
                vec![],
                Effect::prevent_damage_to_players(PlayerRef::Controller),
            ),
        )
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast_named(&s, P0, "Shelter", vec![]));
    let mut s = s;
    for _ in 0..2 {
        s = resolve_top(&cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        ));
    }
    assert_eq!(s.player(P0).life, 20);
}

/// Rule 610.2: a one-shot effect may create a delayed triggered ability,
/// which does its part later: "at the beginning of the next end step, you
/// gain 3 life" gains nothing as the spell resolves, and triggers as the
/// end step begins.
#[test]
fn a_one_shot_effect_creates_a_delayed_trigger() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::PostcombatMain)
        .card_in_hand(
            P0,
            sorcery(
                "Later",
                vec![],
                Effect::delayed(DelayedAt::NextEndStep, Effect::gain_life(3)),
            ),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Later", vec![]));
    assert_eq!(s.player(P0).life, 20);
    let s = act(&s, GameAction::pass(P0));
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.turn.step, Step::End);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(resolve_top(&s).player(P0).life, 23);
}

/// A creature: "Whenever another creature enters, you gain 1 life."
fn greeter(name: &str) -> CardDefinition {
    creature(name, 1, 1).with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().other()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever another creature enters, you gain 1 life."),
    )
}

/// Rule 610.3d: one-shot effects created at once after simultaneous events
/// are simultaneous: two "until this leaves" exiles ended by one "destroy
/// all enchantments" return their cards together, so each returning
/// creature sees the other enter.
#[test]
fn cards_returning_after_the_same_event_return_together() {
    let s = Scenario::new()
        .card_in_hand(P0, jailer("Jail A"))
        .card_in_hand(P0, jailer("Jail B"))
        .permanent(P1, greeter("Greeter A"))
        .permanent(P1, greeter("Greeter B"))
        .card_in_hand(
            P0,
            sorcery(
                "Purge",
                vec![],
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::permanent().with_type(CardType::Enchantment),
                )),
            ),
        )
        .build();
    let a = bf(&s, P1, "Greeter A");
    let b = bf(&s, P1, "Greeter B");
    let s = resolve_top(&cast_named(&s, P0, "Jail A", vec![]));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(a)]));
    let s = resolve_top(&cast_named(&s, P0, "Jail B", vec![]));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(b)]));
    assert!(s.permanents().all(|o| o.controller != P1));
    let s = resolve_top(&cast_named(&s, P0, "Purge", vec![]));
    assert!(s.find_on_battlefield_named(P1, "Greeter A").is_some());
    assert!(s.find_on_battlefield_named(P1, "Greeter B").is_some());
    let s = resolve_all(&s);
    assert_eq!(s.player(P1).life, 22, "each saw the other enter");
}

/// "Target permanent's text changes" (a text-changing spell).
fn rewrite() -> CardDefinition {
    instant(
        "Rewrite",
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::change_text_words(Objects::Target(0), None),
    )
}

/// Answers a text change by replacing `from` with `to`.
fn change_words(s: &GameState, from: Color, to: Color) -> GameState {
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChangeText { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a text change choice, got {:?}", s.pending);
    };
    let i = options
        .iter()
        .position(|o| *o == (TextWord::Color(from), TextWord::Color(to)))
        .expect("that change is offered");
    option(s, P0, i)
}

/// Rule 612.3: abilities an object gains from other effects aren't its
/// text, so a text change on it doesn't change them: a creature that
/// gained "white creatures you control get +1/+1" keeps boosting white
/// creatures after "white" becomes "red" in its text, while the same
/// printed ability changes.
#[test]
fn a_text_change_leaves_gained_abilities_alone() {
    let white_anthem = || {
        Ability::anthem(
            ObjectFilter::creature().you_control().color(Color::White),
            1,
            1,
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .permanent(P0, creature("Banner", 0, 1).with_ability(white_anthem()))
        .card_in_hand(
            P0,
            instant(
                "Teach",
                vec![TargetSpec::creature()],
                Effect::gain_ability(Objects::Target(0), white_anthem()),
            ),
        )
        .card_in_hand(P0, rewrite())
        .card_in_hand(P0, rewrite())
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let banner = bf(&s, P0, "Banner");
    let s = resolve_top(&cast_named(&s, P0, "Teach", vec![Target::Object(bears)]));
    assert_eq!(s.power(lions), Some(4), "two anthems");
    let s = resolve_top(&cast_named(&s, P0, "Rewrite", vec![Target::Object(bears)]));
    let s = change_words(&s, Color::White, Color::Red);
    assert_eq!(s.power(lions), Some(4), "the gained ability is unchanged");
    let s = resolve_top(&cast_named(&s, P0, "Rewrite", vec![Target::Object(banner)]));
    let s = change_words(&s, Color::White, Color::Red);
    assert_eq!(s.power(lions), Some(3), "the printed one changed");
}

/// Rule 612.4: a token's rules text is what the effect that created it
/// gave it, and a text-changing effect can change it: a token with "white
/// creatures you control get +1/+1" made to say "red".
#[test]
fn a_text_change_changes_a_tokens_text() {
    let banner = CardDefinition::creature_token("Banner", &[Color::White], &["Spirit"], 0, 1)
        .with_ability(Ability::anthem(
            ObjectFilter::creature().you_control().color(Color::White),
            1,
            1,
        ));
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .permanent(
            P0,
            gadget("Maker", vec![], Effect::create_tokens(banner, 1)),
        )
        .card_in_hand(P0, rewrite())
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = use_gadget(&s, P0, "Maker", vec![]);
    let token = bf(&s, P0, "Banner");
    assert_eq!(s.power(lions), Some(3));
    let s = resolve_top(&cast_named(&s, P0, "Rewrite", vec![Target::Object(token)]));
    let s = change_words(&s, Color::White, Color::Red);
    assert_eq!(s.power(lions), Some(2));
    assert_eq!(
        s.power(token),
        Some(0),
        "the token itself is white, not red"
    );
}

/// Rule 612.8: an effect that sets an object's name gives it only that
/// name: "destroy all permanents named Relic" misses it, "named Phoenix
/// Idol" finds it.
#[test]
fn a_name_setting_effect_replaces_every_name() {
    let idol = CardDefinition::artifact(id("Relic"), "Relic", "{0}").with_ability(ability(
        "{0}: This becomes an artifact named Phoenix Idol.",
        vec![],
        Effect::Continuous {
            what: Objects::This,
            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_name: Some("Phoenix Idol".to_string()),
                ..Default::default()
            }),
            until_end_of_turn: false,
        },
    ));
    let purge = |name: &str| {
        sorcery(
            &format!("Purge {name}"),
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::permanent().named(name))),
        )
    };
    let s = Scenario::new()
        .permanent(P0, idol)
        .card_in_hand(P0, purge("Relic"))
        .card_in_hand(P0, purge("Phoenix Idol"))
        .build();
    let relic = bf(&s, P0, "Relic");
    let s = resolve_top(&activate(&s, P0, relic, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.characteristics(relic).unwrap().name, "Phoenix Idol");
    let s = resolve_top(&cast_named(&s, P0, "Purge Relic", vec![]));
    assert!(s.object(relic).is_some_and(|o| o.zone == Zone::Battlefield));
    let s = resolve_top(&cast_named(&s, P0, "Purge Phoenix Idol", vec![]));
    assert!(s.object(relic).is_none_or(|o| o.zone != Zone::Battlefield));
}

/// An enchantment with a static ability granting `keyword` to `filter`.
fn granter(name: &str, filter: ObjectFilter, keyword: Keyword) -> CardDefinition {
    CardDefinition::enchantment(id(name), name, "{0}").with_ability(Ability::Static(
        StaticAbility::GrantAbility {
            filter,
            ability: Box::new(Ability::Keyword(keyword)),
        },
    ))
}

/// Rule 613.8c: after each effect is applied, the dependencies of those
/// left are judged again. In layer 6, in timestamp order: (1) "the Bird
/// has first strike", (2) "creatures with first strike have flying", (3)
/// "the Bird loses flying", (4) "the Bird has first strike". At first (2)
/// depends on (1) and (4); once (1) has applied, (4) no longer changes what
/// (2) applies to, so (2) is independent again and applies in timestamp
/// order, before (3): the Bird ends up without flying. Judged only once,
/// (2) would wait for (4) and apply after (3).
#[test]
fn dependencies_are_judged_again_after_each_effect() {
    let bird = || ObjectFilter::creature().named("Bird");
    let s = Scenario::new()
        .permanent(P0, creature("Bird", 1, 1))
        .permanent(P0, granter("First", bird(), Keyword::FirstStrike))
        .permanent(
            P0,
            granter(
                "Wings",
                ObjectFilter::creature().with_keyword(Keyword::FirstStrike),
                Keyword::Flying,
            ),
        )
        .permanent(
            P0,
            CardDefinition::enchantment(id("Clip"), "Clip", "{0}").with_ability(Ability::Static(
                StaticAbility::SetCharacteristics {
                    filter: bird(),
                    changes: CharacteristicChanges {
                        lose_keywords: vec![Keyword::Flying],
                        ..Default::default()
                    },
                },
            )),
        )
        .permanent(P0, granter("Second", bird(), Keyword::FirstStrike))
        .build();
    let b = bf(&s, P0, "Bird");
    assert!(s.has_keyword(b, Keyword::FirstStrike));
    assert!(!s.has_keyword(b, Keyword::Flying));
}

// ----- 700: general --------------------------------------------------------

/// "Separate the top three cards of your library into two piles; an
/// opponent chooses one: put it into your hand, the other into your
/// graveyard."
fn piles() -> CardDefinition {
    sorcery(
        "Piles",
        vec![],
        Effect::separate_piles(
            CardSource::TopOfLibrary(3),
            PlayerRef::EachOpponent,
            CardDestination::Hand,
            CardDestination::Graveyard,
        ),
    )
}

/// Rules 700.3a / 700.3b / 700.3d: separating cards into piles puts each in
/// exactly one pile (a card from elsewhere can't be named), a pile may be
/// empty, and the piles aren't objects: the cards stay individual cards,
/// each moved on its own when a pile is chosen.
#[test]
fn piles_hold_every_card_once_and_may_be_empty() {
    let s = Scenario::new()
        .card_in_hand(P0, piles())
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Piles", vec![]));
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::SeparatePiles { cards, .. },
            ..
        }) => cards.clone(),
        other => panic!("expected piles, got {other:?}"),
    };
    assert_eq!(cards.len(), 3);
    let fourth = s.player(P0).library[3];
    let mut with_stranger = cards.clone();
    with_stranger.push(fourth);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: with_stranger,
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a card that isn't being separated"
    );
    let s = choose(&s, P0, cards.clone());
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChoosePile { .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a pile choice, got {:?}", s.pending);
    };
    assert_eq!(player, P1);
    // The second pile is empty; P1 gives P0 nothing.
    let s = option(&s, P1, 1);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 4, "three cards and Piles");
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Rule 700.7: "this creature" names the object itself even when it no
/// longer has that quality: a creature turned into a noncreature artifact
/// still returns "this creature" to its owner's hand.
#[test]
fn this_creature_means_the_object_even_once_it_isnt_one() {
    let statue = creature("Statue", 2, 2).with_ability(ability(
        "{0}: Return this creature to its owner's hand.",
        vec![],
        Effect::ReturnToHand(Objects::This),
    ));
    let s = Scenario::new()
        .permanent(P0, statue)
        .card_in_hand(
            P0,
            instant(
                "Petrify",
                vec![TargetSpec::creature()],
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_types: vec![CardType::Creature],
                        ..Default::default()
                    }),
                ),
            ),
        )
        .build();
    let statue = bf(&s, P0, "Statue");
    let s = resolve_top(&cast_named(&s, P0, "Petrify", vec![Target::Object(statue)]));
    assert!(!s.is_creature(statue));
    let s = resolve_top(&activate(&s, P0, statue, 0, vec![], Payment::default()).unwrap());
    assert!(s.find_in_hand_named(P0, "Statue").is_some());
}

fn typed(name: &str, subtypes: &[&str]) -> CardDefinition {
    CardDefinition::creature(id(name), name, "{0}", subtypes, 1, 1)
}

/// Rules 700.8a / 700.8c: the number of creatures in a party is worked out
/// by the game, from zero to four, without anyone declaring them: eight
/// creatures of the four party types are a party of four, a full party.
#[test]
fn a_party_is_counted_automatically_up_to_four() {
    let party = Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature().you_control()),
        what: Aggregate::PartySize,
    };
    let mut sc = Scenario::new();
    for (i, t) in ["Cleric", "Rogue", "Warrior", "Wizard"]
        .iter()
        .cycle()
        .take(8)
        .enumerate()
    {
        sc = sc.permanent(P0, typed(&format!("{t} {i}"), &[t]));
    }
    let s = sc.build();
    assert_eq!(s.evaluate_amount(&party, P0, None), 4);
    let full = Condition::AmountAtLeast {
        amount: party,
        n: 4,
    };
    let s = Scenario::new()
        .permanent(P0, typed("Cleric", &["Cleric"]))
        .permanent(P0, typed("Rogue", &["Rogue"]))
        .permanent(P0, typed("Warrior", &["Warrior"]))
        .permanent(P0, typed("Wizard", &["Wizard"]))
        .card_in_hand(
            P0,
            sorcery(
                "Rally",
                vec![],
                Effect::If {
                    condition: full.clone(),
                    then: Box::new(Effect::gain_life(4)),
                    otherwise: None,
                },
            ),
        )
        .build();
    assert_eq!(
        resolve_top(&cast_named(&s, P0, "Rally", vec![]))
            .player(P0)
            .life,
        24
    );
}

/// Rules 700.12 / 700.12a: an outlaw is an Assassin, Mercenary, Pirate,
/// Rogue or Warlock; "outlaws you control" are only permanents: an outlaw
/// card in hand and an opponent's outlaw don't count.
#[test]
fn outlaws_you_control_are_permanents_of_the_outlaw_types() {
    let outlaws = || {
        ObjectFilter::permanent()
            .with(Predicate::Subtype(
                ["Assassin", "Mercenary", "Pirate", "Rogue", "Warlock"]
                    .iter()
                    .map(|t| t.to_string())
                    .collect(),
            ))
            .you_control()
    };
    let s = Scenario::new()
        .permanent(P0, typed("Pirate", &["Human", "Pirate"]))
        .permanent(P0, typed("Warlock", &["Warlock"]))
        .permanent(P0, typed("Knight", &["Knight"]))
        .permanent(P1, typed("Rogue", &["Rogue"]))
        .card_in_hand(P0, typed("Assassin", &["Assassin"]))
        .permanent(P0, gadget("Tally", vec![], gain(count(outlaws()))))
        .build();
    assert_eq!(use_gadget(&s, P0, "Tally", vec![]).player(P0).life, 22);
}

/// Rule 700.15: "enters" means "enters the battlefield": "whenever a
/// creature enters" doesn't trigger on a creature card put into a hand or
/// graveyard, only on one put onto the battlefield.
#[test]
fn enters_means_enters_the_battlefield() {
    let s = Scenario::new()
        .permanent(P0, greeter("Greeter"))
        .graveyard(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .card_in_hand(
            P0,
            sorcery(
                "Shuffle Around",
                vec![],
                Effect::seq(vec![
                    Effect::ReturnToHand(Objects::Matching(
                        ObjectFilter::card_in_graveyard().you_own(),
                    )),
                    Effect::Destroy(Objects::Matching(
                        ObjectFilter::creature().named("Savannah Lions"),
                    )),
                ]),
            ),
        )
        .card_in_hand(P0, creature("Newcomer", 1, 1))
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Shuffle Around", vec![]));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.stack.is_empty(), "nothing entered the battlefield");
    let s = cast_named(&s, P0, "Newcomer", vec![]);
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "a creature entered");
}

/// Rule 700.16: a worthy creature is legendary, isn't a Villain, and is
/// red and/or white.
#[test]
fn worthy_creatures_are_legendary_red_or_white_non_villains() {
    let worthy = ObjectFilter::creature()
        .supertype(Supertype::Legendary)
        .color(Color::Red)
        .color(Color::White)
        .except(ObjectFilter::creature().subtype("Villain"));
    let legend = |name: &str, colors: &[Color], subtypes: &[&str]| {
        let mut c = typed(name, subtypes).legendary();
        c.colors = colors.to_vec();
        c
    };
    let s = Scenario::new()
        .permanent(P0, legend("Hero", &[Color::Red], &["Human"]))
        .permanent(
            P0,
            legend("Paladin", &[Color::Red, Color::White], &["Knight"]),
        )
        .permanent(P0, legend("Tyrant", &[Color::White], &["Human", "Villain"]))
        .permanent(P0, legend("Druid", &[Color::Green], &["Elf"]))
        .permanent(P0, {
            let mut c = typed("Soldier", &["Human"]);
            c.colors = vec![Color::Red];
            c
        })
        .permanent(P0, gadget("Tally", vec![], gain(count(worthy))))
        .build();
    assert_eq!(use_gadget(&s, P0, "Tally", vec![]).player(P0).life, 22);
}

// ----- 705-717: dice, copies, face-down objects and other card kinds -------

/// Rule 706.1: "roll a d6" rolls one six-sided die: every result is from 1
/// to 6, and the roll is recorded with its die.
#[test]
fn a_die_roll_names_its_die() {
    let card = sorcery("Roll", vec![], Effect::roll_die(6, vec![]));
    for seed in 0..30 {
        let s = Scenario::new()
            .seed(seed)
            .card_in_hand(P0, card.clone())
            .build();
        let s = resolve_top(&cast_named(&s, P0, "Roll", vec![]));
        let rolls: Vec<(u32, u32)> = s
            .history
            .this_turn
            .iter()
            .filter_map(|e| match e {
                GameEvent::DieRolled { sides, natural, .. } => Some((*sides, *natural)),
                _ => None,
            })
            .collect();
        assert_eq!(rolls.len(), 1);
        assert_eq!(rolls[0].0, 6);
        assert!((1..=6).contains(&rolls[0].1));
    }
}

/// Rule 706.4: a roll without a results table does only what its text says
/// to do with the result, here nothing but the roll itself, which "whenever
/// you roll one or more dice" sees.
#[test]
fn a_roll_without_a_results_table() {
    let fan = CardDefinition::enchantment(id("Fan"), "Fan", "{0}").with_ability(
        Ability::triggered(Trigger::rolls_dice(Who::You), vec![], Effect::gain_life(1))
            .with_text("Whenever you roll one or more dice, you gain 1 life."),
    );
    let s = Scenario::new()
        .permanent(P0, fan)
        .card_in_hand(P0, sorcery("Roll", vec![], Effect::roll_die(20, vec![])))
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Roll", vec![]));
    assert_eq!(s.stack.len(), 1, "the roll triggered");
    assert_eq!(resolve_top(&s).player(P0).life, 21);
}

/// Rule 707.10g: a copy of a double-faced permanent spell cast back face up
/// is a double-faced permanent spell with its back face up, and it becomes
/// a double-faced token, back face up.
#[test]
fn a_copy_of_a_back_face_up_spell_is_a_double_faced_token() {
    let hero_id = id("Hero");
    let hero = CardDefinition::creature(hero_id.clone(), "Hero", "{0}", &["Human"], 1, 1)
        .with_modal_back_face(
            CardDefinition::creature(hero_id.clone(), "Champion", "{0}", &["Angel"], 5, 5)
                .with_keywords(&[Keyword::Flying]),
        );
    let s = Scenario::new()
        .card_in_hand(P0, hero)
        .card_in_hand(
            P0,
            instant(
                "Echo",
                vec![TargetSpec::creature_spell()],
                Effect::copy_spell(0),
            ),
        )
        .build();
    let s = try_cast_back_face(&s, P0, &hero_id, vec![], Payment::from_pool()).unwrap();
    let spell = spell_at(&s, 0);
    let s = resolve_top(&cast_named(&s, P0, "Echo", vec![Target::Object(spell)]));
    let copy = spell_at(&s, 1);
    let c = &s.object(copy).unwrap().card;
    assert!(c.is_double_faced() && c.is_back_face());
    assert_eq!(face_name(&s, copy), "Champion");
    let s = resolve_all(&s);
    let token = s
        .permanents()
        .find(|o| o.card.is_token)
        .expect("the copy became a token");
    assert!(token.card.is_double_faced() && token.card.is_back_face());
    assert_eq!(face_name(&s, token.id), "Champion");
}

/// "{0}: Manifest the top card of your library." and "{0}: Manifest target
/// creature."
fn manifester() -> CardDefinition {
    CardDefinition::artifact(id("Veil"), "Veil", "{0}")
        .with_ability(ability(
            "{0}: Manifest the top card of your library.",
            vec![],
            Effect::manifest_top(1),
        ))
        .with_ability(ability(
            "{0}: Manifest target creature.",
            vec![TargetSpec::creature()],
            Effect::manifest(Objects::Target(0)),
        ))
}

/// Rule 708.2b: a face-down permanent can't be turned face down; an effect
/// that tries does nothing: it stays the same object, face down.
#[test]
fn a_face_down_permanent_cant_be_turned_face_down() {
    let s = Scenario::new()
        .permanent(P0, manifester())
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .build();
    let veil = bf(&s, P0, "Veil");
    let s = resolve_top(&activate(&s, P0, veil, 0, vec![], Payment::default()).unwrap());
    let fd = *s.battlefield.last().unwrap();
    assert!(s.object(fd).unwrap().face_down);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            veil,
            1,
            vec![Target::Object(fd)],
            Payment::default(),
        )
        .unwrap(),
    );
    let o = s.object(fd).expect("the same object");
    assert!(o.face_down && o.zone == Zone::Battlefield);
    assert_eq!(s.permanents().filter(|o| o.face_down).count(), 1);
}

/// Rule 708.6: face-down permanents must stay distinguishable, including
/// what made each face down: the opponent's view of a manifested permanent
/// and a cloaked one still says which is which.
#[test]
fn face_down_permanents_stay_distinguishable() {
    let s = Scenario::new()
        .permanent(
            P0,
            gadget(
                "Shroud",
                vec![],
                Effect::seq(vec![Effect::manifest_top(1), Effect::cloak_top(1)]),
            ),
        )
        .library(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, FOREST])
        .build();
    let s = use_gadget(&s, P0, "Shroud", vec![]);
    let down: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.face_down)
        .map(|o| o.id)
        .collect();
    assert_eq!(down.len(), 2);
    let view = s.view_for(P1);
    let how: Vec<_> = down
        .iter()
        .map(|id| view.object(*id).unwrap().face_down_as)
        .collect();
    assert!(how.iter().all(|h| h.is_some()));
    assert_ne!(
        how[0], how[1],
        "P1 can tell the manifested from the cloaked"
    );
}

/// Rule 708.10: a face-down permanent that becomes a copy of another keeps
/// its face-down characteristics (a nameless 2/2) while face down; turned
/// face up, it has the copied values.
#[test]
fn a_face_down_copy_shows_what_it_copied_only_once_face_up() {
    let s = Scenario::new()
        .permanent(P0, manifester())
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(
            P0,
            instant(
                "Mimicry",
                vec![TargetSpec::creature(), TargetSpec::creature()],
                Effect::BecomeCopy {
                    what: Objects::Target(0),
                    of: Objects::Target(1),
                    except: Default::default(),
                    keep_this_ability: false,
                    until_end_of_turn: false,
                },
            ),
        )
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let veil = bf(&s, P0, "Veil");
    let s = resolve_top(&activate(&s, P0, veil, 0, vec![], Payment::default()).unwrap());
    let fd = *s.battlefield.last().unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast_named(
        &s,
        P0,
        "Mimicry",
        vec![Target::Object(fd), Target::Object(giant)],
    ));
    let c = s.characteristics(fd).unwrap();
    assert!(c.name.is_empty());
    assert_eq!((s.power(fd), s.toughness(fd)), (Some(2), Some(2)));
    let s = act(
        &s,
        GameAction::turn_face_up(P0, fd)
            .payment(Payment::from_pool())
            .build(),
    );
    assert!(!s.object(fd).unwrap().face_down);
    assert_eq!(face_name(&s, fd), "Hill Giant");
    assert_eq!((s.power(fd), s.toughness(fd)), (Some(3), Some(3)));
}

/// Rule 715.1a: a Saga creature's other abilities work independently of
/// its chapter abilities: its flying and its "whenever you gain life, put
/// a +1/+1 counter on this" work whatever its lore count.
#[test]
fn a_saga_creatures_other_abilities_are_independent_of_its_chapters() {
    let mut saga = CardDefinition::saga(id("Living Tale"), "Living Tale", "{0}")
        .with_ability(Ability::chapter(&[1, 2, 3], vec![], Effect::gain_life(1)))
        .with_ability(
            Ability::triggered(
                Trigger::gains_life(Who::You, false),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("Whenever you gain life, put a +1/+1 counter on this creature."),
        )
        .with_keywords(&[Keyword::Flying]);
    saga.types.push(CardType::Creature);
    saga.subtypes.push("Spirit".to_string());
    saga.power = Some(1);
    saga.toughness = Some(1);
    let s = Scenario::new().card_in_hand(P0, saga).build();
    let s = resolve_top(&cast_named(&s, P0, "Living Tale", vec![]));
    let tale = bf(&s, P0, "Living Tale");
    assert!(s.has_keyword(tale, Keyword::Flying));
    assert_eq!(s.stack.len(), 1, "chapter I");
    let s = resolve_top(&s);
    assert_eq!(
        s.stack.len(),
        1,
        "the life gain triggered its other ability"
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(tale), Some(2));
}

/// "Test Adventurer" 3/3 for {3}{G}, Adventure "Test Outing" {G}: gain 3
/// life.
fn adventurer() -> CardDefinition {
    let oracle = id("Adventurer");
    CardDefinition::creature(
        oracle.clone(),
        "Test Adventurer",
        "{3}{G}",
        &["Human"],
        3,
        3,
    )
    .with_adventure(
        CardDefinition::instant(oracle, "Test Outing", "{G}")
            .with_subtypes(&["Adventure"])
            .spell(vec![], Effect::gain_life(3)),
    )
}

/// Rule 716.2b: an adventurer card's Adventure is part of its copiable
/// values: a creature that becomes a copy of an adventurer permanent is a
/// creature "with an Adventure" too.
#[test]
fn a_copy_of_an_adventurer_has_its_adventure() {
    let s = Scenario::new()
        .permanent(P0, adventurer())
        .permanent(P0, creature("Mimic", 0, 1))
        .card_in_hand(
            P0,
            instant(
                "Mimicry",
                vec![TargetSpec::creature(), TargetSpec::creature()],
                Effect::BecomeCopy {
                    what: Objects::Target(0),
                    of: Objects::Target(1),
                    except: Default::default(),
                    keep_this_ability: false,
                    until_end_of_turn: false,
                },
            ),
        )
        .permanent(
            P0,
            gadget(
                "Tally",
                vec![],
                gain(count(ObjectFilter::creature().with_adventure())),
            ),
        )
        .build();
    let mimic = bf(&s, P0, "Mimic");
    let original = bf(&s, P0, "Test Adventurer");
    let s = resolve_top(&cast_named(
        &s,
        P0,
        "Mimicry",
        vec![Target::Object(mimic), Target::Object(original)],
    ));
    assert_eq!(face_name(&s, mimic), "Test Adventurer");
    assert_eq!(use_gadget(&s, P0, "Tally", vec![]).player(P0).life, 22);
}

/// Rule 716.2c: an adventurer card is one card: discarding it discards one
/// card.
#[test]
fn an_adventurer_card_is_one_card() {
    let s = Scenario::new()
        .card_in_hand(P0, adventurer())
        .card_in_hand(
            P0,
            sorcery(
                "Rummage",
                vec![],
                Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: None,
                    },
                    gain(Amount::cards_discarded_this_turn()),
                ]),
            ),
        )
        .build();
    let s = cast_named(&s, P0, "Rummage", vec![]);
    assert_eq!(s.player(P0).hand.len(), 1, "one card in hand");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).life, 21, "one card discarded");
}

/// Rule 717.3: an ability printed on a Class before its first class level
/// bar is an ordinary ability: the Class has it at level 1 and keeps it at
/// higher levels.
#[test]
fn a_classs_first_ability_works_at_every_level() {
    let class = CardDefinition::class(id("Class"), "Test Class", "{0}")
        .with_ability(Ability::anthem(
            ObjectFilter::creature().you_control(),
            1,
            0,
        ))
        .class_level(
            2,
            "{0}",
            vec![Ability::anthem(
                ObjectFilter::creature().you_control(),
                0,
                1,
            )],
        );
    let s = Scenario::new()
        .permanent(P0, class)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let class = bf(&s, P0, "Test Class");
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(2)));
    let bar = s
        .abilities_of(class)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .expect("the level 2 bar");
    let s = resolve_top(&activate(&s, P0, class, bar, vec![], Payment::default()).unwrap());
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
}

/// "[This creature] has all names of nonlegendary creature cards in
/// addition to its name."
fn all_names(filter: ObjectFilter) -> CardDefinition {
    CardDefinition::artifact(id("Kit"), "Kit", "{0}").with_ability(Ability::Static(
        StaticAbility::SetCharacteristics {
            filter,
            changes: CharacteristicChanges {
                all_nonlegendary_creature_names: true,
                ..Default::default()
            },
        },
    ))
}

/// Rule 201.2a: an object with additional names has the same name as an
/// object with any one of them. One with every nonlegendary creature card's
/// name is "named Grizzly Bears", keeps its own name, and has neither a
/// legendary creature card's, nor a noncreature card's, nor a name no card
/// has.
#[test]
fn rule_201_2a_a_creature_with_all_nonlegendary_creature_names() {
    let purge = |name: &str| {
        sorcery(
            &format!("Purge {name}"),
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::permanent().named(name))),
        )
    };
    let destroyed_by = |name: &str| {
        let s = Scenario::new()
            .permanent(P0, creature("Spy", 1, 1))
            .permanent(P0, all_names(ObjectFilter::creature().you_control()))
            .card_in_hand(P0, purge(name))
            .build();
        let s = resolve_top(&cast_named(&s, P0, &format!("Purge {name}"), vec![]));
        s.find_on_battlefield_named(P0, "Spy").is_none()
    };
    assert!(destroyed_by("Spy"));
    assert!(destroyed_by("Grizzly Bears"));
    assert!(!destroyed_by("Forest"));
    assert!(!destroyed_by("Lightning Bolt"));
    assert!(!destroyed_by("Beast Token"));
}

/// Rule 201.2a: "with the same name as target creature", whichever of the
/// two has the additional names; as a resolving effect fixes the name
/// (611.2c), all of them are fixed.
#[test]
fn rule_201_2a_the_same_name_as_a_creature_with_many_names() {
    let sweep = || {
        sorcery(
            "Sweep",
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::creature().with(Predicate::SameNameAsTarget(0)),
                )),
            ]),
        )
    };
    // "Creatures with the same name as target creature can't block": covers
    // later arrivals, so the names are written into the rule.
    let hush = || {
        sorcery(
            "Hush",
            vec![TargetSpec::creature()],
            Effect::restrict(
                Objects::Matching(ObjectFilter::creature().with(Predicate::SameNameAsTarget(0))),
                Restriction::CantBlock,
            ),
        )
    };
    let s = Scenario::new()
        .permanent(P0, creature("Spy", 1, 1))
        .permanent(P0, all_names(ObjectFilter::creature().you_control()))
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .permanent(P1, creature("Test Stranger", 1, 1))
        .card_in_hand(P0, sweep())
        .card_in_hand(P0, hush())
        .build();
    let spy = bf(&s, P0, "Spy");
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let stranger = bf(&s, P1, "Test Stranger");
    let there = |s: &GameState, id| s.object(id).is_some_and(|o| o.is_on_battlefield());

    // The target has them: every nonlegendary creature card's name counts,
    // read as it last existed.
    let swept = resolve_top(&cast_named(&s, P0, "Sweep", vec![Target::Object(spy)]));
    assert!(!there(&swept, bears) && !there(&swept, lions));
    assert!(there(&swept, stranger), "no card is named that");
    // Another creature has them.
    let swept = resolve_top(&cast_named(&s, P0, "Sweep", vec![Target::Object(bears)]));
    assert!(!there(&swept, spy) && there(&swept, lions) && there(&swept, stranger));

    let hushed = resolve_top(&cast_named(&s, P0, "Hush", vec![Target::Object(spy)]));
    let attacked = to_declare_blockers(&attack(&to_declare_attackers(&hushed), P0, &[spy], P1));
    assert!(try_declare_blocks(&attacked, P1, &[(stranger, spy)]).is_ok());
    assert!(try_declare_blocks(&attacked, P1, &[(bears, spy)]).is_err());
    assert!(try_declare_blocks(&attacked, P1, &[(lions, spy)]).is_err());
}

/// Rules 704.5j / 201.2a: a legendary creature with every nonlegendary
/// creature card's name shares none of them with another legendary
/// creature; two such creatures share them all.
#[test]
fn rule_704_5j_legends_with_all_nonlegendary_creature_names() {
    let legend = |name: &str| creature(name, 1, 1).legendary();
    let position = |filter: ObjectFilter| {
        let s = Scenario::new()
            .permanent(P0, legend("Ann"))
            .permanent(P0, legend("Bea"))
            .permanent(P0, all_names(filter))
            .build();
        act(&s, GameAction::pass(P0))
    };
    let one = position(ObjectFilter::creature().named("Ann"));
    assert!(one.pending.is_none());
    let both = position(ObjectFilter::creature());
    assert!(matches!(both.pending, Some(Decision::LegendRule { .. })));
}

/// Rule 201.2b: "the number of differently named creatures" counts one with
/// every nonlegendary creature card's name instead of those it shares a name
/// with.
#[test]
fn rule_201_2b_different_names_with_a_creature_that_has_many() {
    let names = |kit: bool| {
        let mut s = Scenario::new()
            .permanent(P0, creature("Spy", 1, 1))
            .permanent(P0, creature("Test Stranger", 1, 1))
            .battlefield(P0, &[GRIZZLY_BEARS])
            .permanent(
                P0,
                gadget(
                    "Counter",
                    vec![],
                    gain(Amount::Aggregate {
                        over: Objects::Matching(ObjectFilter::creature()),
                        what: Aggregate::DistinctNames,
                    }),
                ),
            );
        if kit {
            s = s.permanent(P0, all_names(ObjectFilter::creature().named("Spy")));
        }
        let s = s.build();
        use_gadget(&s, P0, "Counter", vec![]).player(P0).life - 20
    };
    assert_eq!(names(false), 3);
    assert_eq!(names(true), 2);
}
