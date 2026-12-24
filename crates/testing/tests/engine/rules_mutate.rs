//! Mutate (rule 702.140) and merged permanents (rule 731).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

const TOP: usize = 0;
const BOTTOM: usize = 1;

fn beast(name: &str, pt: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{1}{G}",
        &["Beast"],
        pt,
        pt,
    )
}

/// "Mutate {0}. Flying. Whenever this creature mutates, you gain 1 life."
fn flyer() -> CardDefinition {
    beast("Flyer", 4)
        .mutate("{0}")
        .with_ability(Ability::Keyword(Keyword::Flying))
        .with_ability(Ability::triggered(
            Trigger::this_mutates(),
            vec![],
            Effect::gain_life(1),
        ))
}

/// "Mutate {0}. Trample. Whenever this creature mutates, you gain 10 life."
fn trampler() -> CardDefinition {
    beast("Trampler", 6)
        .mutate("{0}")
        .with_ability(Ability::Keyword(Keyword::Trample))
        .with_ability(Ability::triggered(
            Trigger::this_mutates(),
            vec![],
            Effect::gain_life(10),
        ))
}

/// "{0}: You gain 100 life. Activate only once each turn."
fn host() -> CardDefinition {
    beast("Host", 2).with_ability(Ability::activated_once_per_turn(
        vec![],
        vec![],
        Effect::gain_life(100),
    ))
}

const DESTROY: usize = 0;
const BOUNCE: usize = 1;
const TOKEN_COPY: usize = 2;
const COPY_UNTIL_EOT: usize = 3;
const FACE_DOWN: usize = 4;
const FACE_UP: usize = 5;
const TRANSFORM: usize = 6;

fn toolbox() -> CardDefinition {
    let one = |e: Effect| Ability::activated(vec![], vec![TargetSpec::permanent()], e);
    CardDefinition::artifact(OracleId::new("test-toolbox"), "Toolbox", "{1}")
        .with_ability(one(Effect::Destroy(Objects::Target(0))))
        .with_ability(one(Effect::ReturnToHand(Objects::Target(0))))
        .with_ability(one(Effect::CreateTokenCopies {
            tapped: false,
            attached_to: None,
            of: Objects::Target(0),
            count: Amount::Fixed(1),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            except: Default::default(),
        }))
        .with_ability(Ability::activated(
            vec![],
            vec![TargetSpec::creature(), TargetSpec::creature()],
            Effect::BecomeCopy {
                what: Objects::Target(0),
                of: Objects::Target(1),
                except: Default::default(),
                keep_this_ability: false,
                until_end_of_turn: true,
            },
        ))
        .with_ability(one(Effect::TurnFaceDown(Objects::Target(0))))
        .with_ability(one(Effect::TurnFaceUp(Objects::Target(0))))
        .with_ability(one(Effect::Transform(Objects::Target(0))))
}

fn start(host: CardDefinition, hand: Vec<CardDefinition>) -> (GameState, ObjectId) {
    let mut sc = Scenario::new()
        .permanent(P0, toolbox())
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    for c in hand {
        sc = sc.card_in_hand(P0, c);
    }
    let s = sc.permanent(P0, host).build();
    let id = *s.battlefield.last().unwrap();
    (s, id)
}

fn cast_mutating(s: &GameState, name: &str, on: ObjectId) -> GameState {
    let card = s.find_in_hand_named(P0, name).unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Mutate),
        ..Payment::default()
    };
    cast_from(s, P0, card, vec![Target::Object(on)], payment).unwrap()
}

fn mutate(s: &GameState, name: &str, on: ObjectId, place: usize) -> GameState {
    let s = resolve_top(&cast_mutating(s, name, on));
    let s = option(&s, P0, place);
    resolve_stack(&s)
}

fn tool(s: &GameState, which: usize, targets: &[ObjectId]) -> GameState {
    let tb = s.find_on_battlefield_named(P0, "Toolbox").unwrap();
    let targets = targets.iter().map(|t| Target::Object(*t)).collect();
    resolve_top(&activate(s, P0, tb, which, targets, Payment::default()).unwrap())
}

fn names(s: &GameState, ids: &[ObjectId]) -> Vec<String> {
    let mut n: Vec<String> = ids
        .iter()
        .map(|i| s.object(*i).unwrap().card.name.clone())
        .collect();
    n.sort();
    n
}

fn creatures(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| s.is_creature(o.id))
        .map(|o| o.id)
        .collect()
}

#[test]
fn under_keeps_the_creature_and_adds_abilities() {
    let (s, h) = start(host(), vec![flyer()]);
    let s = mutate(&s, "Flyer", h, BOTTOM);
    assert_eq!(creatures(&s), vec![h]);
    assert_eq!(s.characteristics(h).unwrap().name, "Host");
    assert_eq!(s.power(h), Some(2));
    assert!(s.has_keyword(h, Keyword::Flying));
    assert_eq!(s.player(P0).life, 21);
    assert!(s.stack.is_empty());
}

#[test]
fn over_becomes_the_new_creature_and_stays_the_same_object() {
    let (mut s, h) = start(host(), vec![flyer(), trampler()]);
    s.object_mut(h).unwrap().tapped = true;
    s.object_mut(h)
        .unwrap()
        .counters
        .insert(CounterKind::PlusOnePlusOne, 1);
    let s = mutate(&s, "Flyer", h, TOP);
    assert_eq!(s.characteristics(h).unwrap().name, "Flyer");
    assert_eq!(s.power(h), Some(5));
    let s = mutate(&s, "Trampler", h, TOP);
    let o = s.object(h).unwrap();
    assert!(o.tapped && !o.summoning_sick && o.represented_by().len() == 3);
    assert_eq!(s.power(h), Some(7));
    assert!(s.has_keyword(h, Keyword::Flying) && s.has_keyword(h, Keyword::Trample));
    // 1 for the first, 1 + 10 for the second.
    assert_eq!(s.player(P0).life, 32);
    // 731.2b: nothing entered.
    assert!(
        !s.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::Entered { .. }))
    );
}

#[test]
fn an_illegal_target_makes_it_an_ordinary_creature() {
    let (s, h) = start(host(), vec![flyer()]);
    let s = cast_mutating(&s, "Flyer", h);
    let s = resolve_stack(&tool(&s, DESTROY, &[h]));
    assert_eq!(names(&s, &creatures(&s)), vec!["Flyer"]);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn humans_and_other_peoples_creatures_arent_targets() {
    let human = CardDefinition::creature(OracleId::new("h"), "Man", "{1}", &["Human"], 1, 1);
    let (s, h) = start(human, vec![flyer()]);
    let card = s.find_in_hand_named(P0, "Flyer").unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Mutate),
        ..Payment::default()
    };
    assert!(cast_from(&s, P0, card, vec![Target::Object(h)], payment).is_err());
}

#[test]
fn a_pile_of_three_dies_as_one_creature_and_three_cards() {
    let (s, h) = start(host(), vec![flyer(), trampler()]);
    let s = mutate(&mutate(&s, "Flyer", h, TOP), "Trampler", h, BOTTOM);
    let d = tool(&s, DESTROY, &[h]);
    let yard = &d.player(P0).graveyard;
    assert_eq!(names(&d, yard), vec!["Flyer", "Host", "Trampler"]);
    let left = d
        .history
        .this_turn
        .iter()
        .filter(|e| matches!(e, GameEvent::ZoneChange { .. }) && e.left_battlefield())
        .count();
    assert_eq!(left, 1);
    let b = tool(&s, BOUNCE, &[h]);
    assert_eq!(
        names(&b, &b.player(P0).hand),
        vec!["Flyer", "Host", "Trampler"]
    );
}

#[test]
fn cloudshift_returns_every_card() {
    let (s, h) = start(host(), vec![flyer()]);
    let s = mutate(&s, "Flyer", h, TOP);
    let s = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .hand(P0, &[CLOUDSHIFT])
        .add_to(&s);
    let s = cast(
        &s,
        P0,
        &CLOUDSHIFT,
        vec![Target::Object(h)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert_eq!(names(&s, &creatures(&s)), vec!["Flyer", "Host"]);
}

#[test]
fn a_token_copy_has_everything_and_is_one_token() {
    let (s, h) = start(host(), vec![flyer()]);
    let s = mutate(&s, "Flyer", h, BOTTOM);
    let s = tool(&s, TOKEN_COPY, &[h]);
    let copy = *creatures(&s).iter().find(|c| **c != h).unwrap();
    assert!(s.object(copy).unwrap().card.is_token);
    assert!(s.has_keyword(copy, Keyword::Flying));
    assert_eq!(s.power(copy), Some(2));
    let s = act(&tool(&s, DESTROY, &[copy]), GameAction::pass(P0));
    assert_eq!(s.player(P0).graveyard, vec![]);
}

#[test]
fn a_copy_until_end_of_turn_ends_as_the_merged_creature() {
    let (s, h) = start(host(), vec![flyer(), trampler()]);
    let s = Scenario::new().battlefield(P0, &[BEAR_CUB]).add_to(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = mutate(&s, "Flyer", h, TOP);
    let s = tool(&s, COPY_UNTIL_EOT, &[h, bear]);
    assert_eq!(s.characteristics(h).unwrap().name, "Bear Cub");
    assert!(!s.has_keyword(h, Keyword::Flying));
    // Mutating during it: the bear with trample now ...
    let s = mutate(&s, "Trampler", h, BOTTOM);
    assert_eq!(s.characteristics(h).unwrap().name, "Bear Cub");
    assert!(s.has_keyword(h, Keyword::Trample) && !s.has_keyword(h, Keyword::Flying));
    // ... and the whole pile once it ends.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.characteristics(h).unwrap().name, "Flyer");
    assert!(s.has_keyword(h, Keyword::Trample) && s.has_keyword(h, Keyword::Flying));
    let s = act(&s, GameAction::pass(P1));
    let s = tool(&s, DESTROY, &[h]);
    assert_eq!(
        names(&s, &s.player(P0).graveyard),
        vec!["Flyer", "Host", "Trampler"]
    );
}

#[test]
fn a_token_under_a_card_isnt_a_token_and_only_the_card_stays() {
    let mut token = host();
    token.is_token = true;
    let (s, h) = start(token, vec![flyer()]);
    let top = mutate(&s, "Flyer", h, TOP);
    assert!(!top.object(h).unwrap().card.is_token);
    let under = mutate(&s, "Flyer", h, BOTTOM);
    assert!(under.object(h).unwrap().card.is_token);
    for s in [top, under] {
        let s = act(&tool(&s, BOUNCE, &[h]), GameAction::pass(P0));
        assert_eq!(names(&s, &s.player(P0).hand), vec!["Flyer"]);
    }
}

#[test]
fn once_each_turn_stays_used_when_something_goes_on_top() {
    let (s, h) = start(host(), vec![flyer()]);
    let s = resolve_top(&activate(&s, P0, h, 0, vec![], Payment::default()).unwrap());
    let s = mutate(&s, "Flyer", h, TOP);
    let i = s
        .ability_list(h)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.once_per_turn))
        .unwrap();
    assert!(activate(&s, P0, h, i, vec![], Payment::default()).is_err());
}

#[test]
fn a_pile_is_saved_and_loaded() {
    let (s, h) = start(host(), vec![flyer()]);
    let s = mutate(&s, "Flyer", h, TOP);
    let json = serde_json::to_string(&s).unwrap();
    let back: GameState = serde_json::from_str(&json).unwrap();
    assert!(back == s);
}

#[test]
fn undying_returns_every_card() {
    let (s, h) = start(host().with_ability(Ability::undying()), vec![flyer()]);
    let s = mutate(&s, "Flyer", h, TOP);
    let s = resolve_stack(&tool(&s, DESTROY, &[h]));
    assert_eq!(names(&s, &creatures(&s)), vec!["Flyer", "Host"]);
}

#[test]
fn on_top_of_a_face_down_creature_it_is_face_up() {
    let (s, h) = start(host(), vec![flyer()]);
    let s = tool(&s, FACE_DOWN, &[h]);
    let s = mutate(&s, "Flyer", h, TOP);
    let c = s.characteristics(h).unwrap();
    assert_eq!((c.name.as_str(), s.power(h)), ("Flyer", Some(4)));
    // 708.2: the face-down card has no abilities to give.
    assert!(
        !c.abilities
            .iter()
            .any(|a| matches!(a, Ability::Activated(_)))
    );
}

#[test]
fn under_a_face_down_creature_its_abilities_show() {
    let (s, h) = start(host(), vec![flyer()]);
    let s = tool(&s, FACE_DOWN, &[h]);
    let s = mutate(&s, "Flyer", h, BOTTOM);
    assert_eq!(s.power(h), Some(2));
    assert!(s.has_keyword(h, Keyword::Flying));
}

#[test]
fn a_pile_turned_face_down_and_up_again() {
    let (s, h) = start(host(), vec![flyer()]);
    let s = mutate(&s, "Flyer", h, TOP);
    let s = tool(&s, FACE_DOWN, &[h]);
    assert!(!s.has_keyword(h, Keyword::Flying));
    let s = tool(&s, FACE_UP, &[h]);
    assert!(s.has_keyword(h, Keyword::Flying));
    assert_eq!(s.characteristics(h).unwrap().name, "Flyer");
}

#[test]
fn an_opponent_doesnt_see_a_face_down_piles_cards() {
    let (s, h) = start(host(), vec![flyer()]);
    let s = tool(&mutate(&s, "Flyer", h, TOP), FACE_DOWN, &[h]);
    let view = serde_json::to_string(s.view_for(P1).object(h).unwrap()).unwrap();
    assert!(!view.contains("Flyer") && !view.contains("Host"), "{view}");
}

#[test]
fn a_double_faced_card_in_a_pile_transforms() {
    let back = beast("Back", 9).with_ability(Ability::Keyword(Keyword::Menace));
    let dfc = beast("Front", 1)
        .with_ability(Ability::Keyword(Keyword::Reach))
        .with_back_face(back);
    let (s, h) = start(dfc, vec![flyer()]);
    let s = mutate(&s, "Flyer", h, TOP);
    assert!(s.has_keyword(h, Keyword::Reach));
    let s = tool(&s, TRANSFORM, &[h]);
    assert!(s.has_keyword(h, Keyword::Menace) && !s.has_keyword(h, Keyword::Reach));
    assert_eq!(s.characteristics(h).unwrap().name, "Flyer");
}

#[test]
fn what_replaces_its_move_sends_every_card() {
    let (s, h) = start(host(), vec![flyer()]);
    let s = mutate(&s, "Flyer", h, TOP);
    let s = Scenario::new()
        .battlefield(P1, &[LEYLINE_OF_THE_VOID])
        .add_to(&s);
    let s = tool(&s, DESTROY, &[h]);
    assert_eq!(names(&s, &s.exile), vec!["Flyer", "Host"]);
}

/// `card`'s names in the graveyard, exile and hand of P0, in that order.
fn where_they_went(s: &GameState) -> [Vec<String>; 3] {
    [
        names(s, &s.player(P0).graveyard),
        names(s, &s.exile),
        names(s, &s.player(P0).hand),
    ]
}

fn token(card: CardDefinition) -> CardDefinition {
    let mut card = card;
    card.is_token = true;
    card
}

/// Rule 731.3e: Leyline of the Void replaces cards, not tokens.
#[test]
fn a_token_piles_cards_are_exiled_and_the_token_dies() {
    let (s, h) = start(token(host()), vec![flyer(), trampler()]);
    let s = mutate(&mutate(&s, "Flyer", h, BOTTOM), "Trampler", h, BOTTOM);
    let s = Scenario::new()
        .battlefield(P1, &[LEYLINE_OF_THE_VOID])
        .add_to(&s);
    let s = tool(&s, DESTROY, &[h]);
    assert_eq!(where_they_went(&s)[1], vec!["Flyer", "Trampler"]);
    // The creature died: it was a token going to the graveyard.
    assert!(s.history.this_turn.iter().any(|e| matches!(
        e,
        GameEvent::ZoneChange {
            from: Zone::Battlefield,
            to: Zone::Graveyard(_),
            melded_card: false,
            ..
        }
    )));
    assert_eq!(names(&s, &s.player(P0).graveyard), Vec::<String>::new());
}

/// Rule 731.3a: its owner orders its cards in the library, and tokens
/// aren't cards.
#[test]
fn its_owner_orders_its_cards_in_their_library() {
    let on_top = Ability::activated(
        vec![],
        vec![TargetSpec::permanent()],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Top,
        },
    );
    let lid =
        CardDefinition::artifact(OracleId::new("test-lid"), "Lid", "{1}").with_ability(on_top);
    let (s, h) = start(host(), vec![flyer(), trampler()]);
    let s = mutate(&mutate(&s, "Flyer", h, TOP), "Trampler", h, BOTTOM);
    let s = Scenario::new().permanent(P0, lid).add_to(&s);
    let lid = s.find_on_battlefield_named(P0, "Lid").unwrap();
    let s = resolve_top(
        &activate(&s, P0, lid, 0, vec![Target::Object(h)], Payment::default()).unwrap(),
    );
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::OrderCards {
            cards,
            bottom: false,
        },
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending)
    };
    let named = |name: &str| {
        let is = |c: &&ObjectId| s.object(**c).unwrap().card.name == name;
        *cards.iter().find(is).unwrap()
    };
    let order = vec![named("Trampler"), named("Flyer"), named("Host")];
    let s = choose(&s, P0, order);
    let top: Vec<String> = s.player(P0).library[..3]
        .iter()
        .map(|c| s.object(*c).unwrap().card.name.clone())
        .collect();
    assert_eq!(top, vec!["Trampler", "Flyer", "Host"]);
}

/// Rules 707.10 / 608.3f: a copy of a mutating creature spell merges too,
/// as a token.
#[test]
fn a_copy_of_the_spell_merges_as_a_token() {
    let copier = CardDefinition::artifact(OracleId::new("test-copier"), "Copier", "{1}")
        .with_ability(Ability::activated(
            vec![],
            vec![TargetSpec::object(ObjectFilter::spell())],
            Effect::copy_spell_same_targets(Objects::Target(0)),
        ));
    let (s, h) = start(host(), vec![flyer()]);
    let s = Scenario::new().permanent(P0, copier).add_to(&s);
    let copier = s.find_on_battlefield_named(P0, "Copier").unwrap();
    let s = cast_mutating(&s, "Flyer", h);
    let mtg_engine::stack::StackSource::Spell(spell) = s.stack.last().unwrap().source else {
        panic!("the spell")
    };
    let s = resolve_top(
        &activate(
            &s,
            P0,
            copier,
            0,
            vec![Target::Object(spell)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = option(&resolve_top(&s), P0, TOP);
    assert!(s.object(h).unwrap().card.is_token);
    assert_eq!(s.object(h).unwrap().times_mutated(), 1);
    // Its trigger, then the card.
    let s = option(&resolve_top(&resolve_top(&s)), P0, BOTTOM);
    let s = resolve_stack(&s);
    assert_eq!(s.object(h).unwrap().times_mutated(), 2);
    assert!(s.object(h).unwrap().card.is_token);
    assert_eq!(s.player(P0).life, 20 + 1 + 2);
    let s = act(&tool(&s, BOUNCE, &[h]), GameAction::pass(P0));
    assert_eq!(where_they_went(&s)[2], vec!["Flyer", "Host"]);
}

/// Rule 731.2f / 731.2a: a creature that's a copy for good when something
/// merges with it, and one that becomes a copy after.
#[test]
fn copy_effects_and_merging_apply_in_timestamp_order() {
    let copier = CardDefinition::artifact(OracleId::new("test-copier"), "Copier", "{1}")
        .with_ability(Ability::activated(
            vec![],
            vec![TargetSpec::creature(), TargetSpec::creature()],
            Effect::BecomeCopy {
                what: Objects::Target(0),
                of: Objects::Target(1),
                except: Default::default(),
                keep_this_ability: false,
                until_end_of_turn: false,
            },
        ));
    let (s, h) = start(host(), vec![flyer(), trampler()]);
    let s = Scenario::new()
        .permanent(P0, copier)
        .battlefield(P0, &[BEAR_CUB])
        .add_to(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let copier = s.find_on_battlefield_named(P0, "Copier").unwrap();
    let copy = |s: &GameState| {
        let targets = vec![Target::Object(h), Target::Object(bear)];
        resolve_top(&activate(s, P0, copier, 0, targets, Payment::default()).unwrap())
    };
    // A copy, then merged with: the bear with flying, not the host.
    let s = mutate(&copy(&s), "Flyer", h, BOTTOM);
    let c = s.characteristics(h).unwrap();
    assert_eq!(c.name, "Bear Cub");
    assert!(s.has_keyword(h, Keyword::Flying));
    assert!(
        !c.abilities
            .iter()
            .any(|a| matches!(a, Ability::Activated(_)))
    );
    // Then a copy again: the bear alone; then the bear with trample.
    let s = copy(&s);
    assert!(!s.has_keyword(h, Keyword::Flying));
    let s = mutate(&s, "Trampler", h, BOTTOM);
    assert_eq!(s.characteristics(h).unwrap().name, "Bear Cub");
    assert!(s.has_keyword(h, Keyword::Trample) && !s.has_keyword(h, Keyword::Flying));
    let s = tool(&s, DESTROY, &[h]);
    assert_eq!(where_they_went(&s)[0], vec!["Flyer", "Host", "Trampler"]);
}

/// Rules 708.9 / 731.2e: the card face down under a face-up one is hidden
/// from the opponent while it's there and revealed as it leaves.
#[test]
fn a_face_down_card_under_a_face_up_one_is_hidden() {
    let (s, h) = start(host(), vec![flyer()]);
    let s = mutate(&tool(&s, FACE_DOWN, &[h]), "Flyer", h, TOP);
    let view = s.view_for(P1);
    let sent = serde_json::to_string(view.object(h).unwrap()).unwrap();
    assert!(sent.contains("Flyer") && !sent.contains("Host"), "{sent}");
    let shown = |p| queries::board_view_for(&s, Some(p))[&h.0].melded.clone();
    assert_eq!(shown(P1), vec![]);
    assert_eq!(shown(P0), vec![OracleId::new("test-Host")]);
    let s = tool(&s, BOUNCE, &[h]);
    assert!(s.log.iter().any(|m| m.key == "log-revealed-as"));
}

/// Rule 731.2g: a face-down permanent with an instant card in it is
/// revealed and stays face down.
#[test]
fn a_pile_with_an_instant_cant_be_turned_face_up() {
    let (mut s, h) = start(host(), vec![flyer()]);
    let bolt = CardDefinition::instant(OracleId::new("test-bolt"), "Bolt", "{R}");
    let o = s.object_mut(h).unwrap();
    o.card = std::sync::Arc::new(bolt);
    o.face_down = true;
    o.face_down_as = Some(mechanics::face_down::FaceDown::Manifest);
    let s = mutate(&s, "Flyer", h, BOTTOM);
    assert!(s.has_keyword(h, Keyword::Flying));
    let up = tool(&s, FACE_UP, &[h]);
    assert!(up.object(h).unwrap().face_down);
    assert!(
        !up.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::TurnedFaceUp { .. }))
    );
}

/// Rule 731.2j.
#[test]
fn a_pile_with_a_double_faced_card_cant_be_turned_face_down() {
    let dfc = beast("Front", 1).with_back_face(beast("Back", 9));
    let (s, h) = start(dfc, vec![flyer()]);
    let s = tool(&mutate(&s, "Flyer", h, TOP), FACE_DOWN, &[h]);
    assert!(!s.object(h).unwrap().face_down);
}

/// Rules 731.2i / 602.5b: the abilities after the ones that turned keep
/// what's known of them; anywhere else its front face is up.
#[test]
fn transforming_a_pile_moves_its_other_abilities_with_what_they_did() {
    let back = beast("Back", 9)
        .with_ability(Ability::Keyword(Keyword::Menace))
        .with_ability(Ability::Keyword(Keyword::Reach))
        .with_ability(Ability::Keyword(Keyword::Vigilance));
    let dfc = beast("Front", 1).with_back_face(back);
    let once = beast("Once", 3)
        .mutate("{0}")
        .with_ability(Ability::activated_once_per_turn(
            vec![],
            vec![],
            Effect::gain_life(100),
        ));
    let (s, h) = start(dfc, vec![once]);
    let s = mutate(&s, "Once", h, BOTTOM);
    let index = |s: &GameState| {
        s.ability_list(h)
            .iter()
            .position(|a| matches!(a, Ability::Activated(a) if a.once_per_turn))
            .unwrap()
    };
    let s = resolve_top(&activate(&s, P0, h, index(&s), vec![], Payment::default()).unwrap());
    let s = tool(&s, TRANSFORM, &[h]);
    assert_eq!(s.power(h), Some(9));
    assert!(activate(&s, P0, h, index(&s), vec![], Payment::default()).is_err());
    let s = tool(&s, BOUNCE, &[h]);
    assert_eq!(where_they_went(&s)[2], vec!["Front", "Once"]);
}

/// Rule 702.140a: the same owner as the spell, whoever casts it.
#[test]
fn its_target_is_a_creature_the_spells_owner_owns() {
    let (s, h) = start(host(), vec![flyer()]);
    let mut s = Scenario::new().permanent(P1, beast("Theirs", 2)).add_to(&s);
    let theirs = s.find_on_battlefield_named(P1, "Theirs").unwrap();
    let card = s.find_in_hand_named(P0, "Flyer").unwrap();
    let query = queries::TargetQuery::spell(card).mutating(true);
    let options = queries::target_options(&s, P0, &query).unwrap();
    assert_eq!(options.len(), 1);
    assert_eq!(options[0].legal, vec![Target::Object(h)]);
    // One they own that the player controls isn't; their own that an
    // opponent controls is.
    s.object_mut(theirs).unwrap().controller = P0;
    s.object_mut(h).unwrap().controller = P1;
    let options = queries::target_options(&s, P0, &query).unwrap();
    assert_eq!(options[0].legal, vec![Target::Object(h)]);
    let s = mutate(&s, "Flyer", h, TOP);
    assert_eq!(s.object(h).unwrap().controller, P1);
}

/// What a client is shown: the way to cast it, the question and the log.
#[test]
fn the_words_for_it() {
    let (s, h) = start(host(), vec![flyer()]);
    let card = s.find_in_hand_named(P0, "Flyer").unwrap();
    let info = queries::cast_info(&s, card, false).unwrap();
    let way = &info.keyword_costs[0];
    assert_eq!(way.alternative, AlternativeCost::Mutate);
    assert!(way.label.contains("Mutate"), "{}", way.label);
    let casts = queries::playable_cards(&s, P0).cards;
    // Rule 118.9: castable for its mutate cost alone, with nothing to pay its mana cost.
    assert!(queries::can_cast(&s, card, false, None));
    let labels: Vec<&str> = casts.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(labels, vec!["Cast Flyer mutating"]);
    let s = resolve_top(&cast_mutating(&s, "Flyer", h));
    assert_eq!(
        queries::pending_description(&s).unwrap().text,
        "Mutate Flyer over or under Host"
    );
    assert_eq!(queries::choice_labels(&s), vec!["Over", "Under"]);
    let s = option(&s, P0, TOP);
    let log: Vec<String> = queries::log_text(&s);
    assert!(
        log.iter().any(|l| l.contains("mutates Flyer over Host")),
        "{log:?}"
    );
}
