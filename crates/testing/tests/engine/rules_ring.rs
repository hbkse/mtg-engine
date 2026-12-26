//! The Ring tempts you (rule 701.54): an emblem named The Ring that gains an
//! ability each time, and a creature chosen as that player's Ring-bearer.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "Test Ring" {0}: "{0}: The Ring tempts you.", "Whenever the Ring tempts
/// you, you gain 1 life." and "Whenever you choose a creature as your
/// Ring-bearer, you gain 10 life."
fn test_ring() -> CardDefinition {
    let gain = |n| Effect::GainLife {
        player: PlayerRef::Controller,
        amount: Amount::Fixed(n),
    };
    CardDefinition::artifact(OracleId::new("test-ring"), "Test Ring", "{0}")
        .with_ability(
            Ability::activated(vec![], vec![], Effect::ring_tempts_you())
                .with_text("{0}: The Ring tempts you."),
        )
        .with_ability(Ability::triggered(
            Trigger::ring_tempts_you(),
            vec![],
            gain(1),
        ))
        .with_ability(Ability::triggered(
            Trigger::you_choose_ring_bearer(ObjectFilter::creature()),
            vec![],
            gain(10),
        ))
}

/// The Ring tempts P0, who chooses `bearer` if they're asked; every trigger
/// resolves.
fn tempt(s: &GameState, bearer: Option<ObjectId>) -> GameState {
    let ring = s.find_on_battlefield_named(P0, "Test Ring").unwrap();
    let i = ability_index(s, ring, "The Ring tempts you");
    let s = resolve_top(&activate(s, P0, ring, i, vec![], Payment::from_pool()).unwrap());
    let s = match (&s.pending, bearer) {
        (Some(_), Some(bearer)) => choose(&s, P0, vec![bearer]),
        _ => s,
    };
    resolve_stack(&s)
}

fn tempted(mut s: GameState, times: u32, bearer: ObjectId) -> GameState {
    for _ in 0..times {
        s = tempt(&s, Some(bearer));
    }
    s
}

fn bearers(s: &GameState) -> Vec<ObjectId> {
    s.objects_matching(&ObjectFilter::permanent().ring_bearer(true), P0, None)
}

fn is_legendary(s: &GameState, id: ObjectId) -> bool {
    s.characteristics(id)
        .unwrap()
        .supertypes
        .contains(&Supertype::Legendary)
}

fn emblems(s: &GameState) -> Vec<&GameObject> {
    s.command
        .iter()
        .filter_map(|id| s.object(*id))
        .filter(|o| o.card.name == "The Ring")
        .collect()
}

/// Rules 701.54a, 701.54c: the player gets the emblem once and chooses one of
/// their creatures, which is legendary while it's the Ring-bearer; choosing
/// another takes the designation from the first.
#[test]
fn rule_701_54a_a_creature_becomes_the_ring_bearer_until_another_does() {
    let s = Scenario::new()
        .permanent(P0, test_ring())
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[GIANT_SPIDER])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let ring = s.find_on_battlefield_named(P0, "Test Ring").unwrap();
    let i = ability_index(&s, ring, "The Ring tempts you");
    let asked = resolve_top(&activate(&s, P0, ring, i, vec![], Payment::from_pool()).unwrap());
    assert!(
        matches!(&asked.pending, Some(Decision::EffectChoice { player, choice: EffectChoice::ChooseObjects { candidates, chosen_for: mtg_engine::state::ChosenFor::RingBearer, .. }, .. })
            if *player == P0 && candidates.len() == 2),
        "{:?}",
        asked.pending
    );
    assert_eq!(
        mtg_engine::queries::pending_description(&asked)
            .map(|d| d.text)
            .as_deref(),
        Some("Choose a creature to be your Ring-bearer")
    );
    let s = tempt(&s, Some(bears));
    assert_eq!(bearers(&s), vec![bears]);
    assert!(is_legendary(&s, bears) && !is_legendary(&s, lions));
    let s = tempt(&s, Some(lions));
    assert_eq!(bearers(&s), vec![lions]);
    assert!(is_legendary(&s, lions) && !is_legendary(&s, bears));
    assert_eq!(emblems(&s).len(), 1, "one emblem, however many times");
    assert_eq!(s.player(P0).ring_tempted, 2);
    assert_eq!(s.player(P1).ring_tempted, 0);
}

/// Rule 701.54d: the Ring tempts a player who controls no creature: they get
/// the emblem and "whenever the Ring tempts you" triggers, but they chose no
/// Ring-bearer. Choosing the creature that already is the Ring-bearer is
/// still choosing it.
#[test]
fn rule_701_54d_the_ring_tempts_a_player_with_no_creature() {
    let s = Scenario::new().permanent(P0, test_ring()).build();
    let s = tempt(&s, None);
    assert_eq!(emblems(&s).len(), 1);
    assert_eq!(s.player(P0).life, 21, "nobody chosen");
    let s = Scenario::new()
        .permanent(P0, test_ring())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = tempt(&tempt(&s, None), None);
    assert_eq!(bearers(&s), vec![bears]);
    assert_eq!(s.player(P0).life, 42, "chosen both times");
}

/// Rule 701.54c: with the first ability, creatures with greater power can't
/// block the Ring-bearer, and others can.
#[test]
fn rule_701_54c_creatures_with_greater_power_cant_block_the_ring_bearer() {
    let s = Scenario::new()
        .permanent(P0, test_ring())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
        .step(Step::DeclareAttackers)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(!s.cant_be_blocked_by(bears, giant));
    let ring = s.find_on_battlefield_named(P0, "Test Ring").unwrap();
    let i = ability_index(&s, ring, "The Ring tempts you");
    let attacked = attack(&s, P0, &[bears], P1);
    let s = resolve_stack(&activate(&attacked, P0, ring, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.cant_be_blocked_by(bears, giant));
    assert!(!s.cant_be_blocked_by(bears, lions));
}

/// Rule 701.54c: tempted once, attacking with the Ring-bearer does nothing;
/// tempted twice, it draws a card, then discards one.
#[test]
fn rule_701_54c_the_second_ability_draws_then_discards() {
    let s = Scenario::new()
        .permanent(P0, test_ring())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .library(P0, &[FOREST, FOREST])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let to_attack = |s: &GameState| {
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let once = attack(&to_attack(&tempted(s.clone(), 1, bears)), P0, &[bears], P1);
    assert!(once.stack.is_empty());
    let twice = attack(&to_attack(&tempted(s, 2, bears)), P0, &[bears], P1);
    assert_eq!(twice.stack.len(), 1);
    let drawn = resolve_top(&twice);
    assert_eq!(drawn.player(P0).hand.len(), 2);
    let murder = drawn.find_in_hand(P0, &MURDER).unwrap();
    let s = choose(&drawn, P0, vec![murder]);
    assert!(s.find_in_graveyard(P0, &MURDER).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Rule 701.54c: tempted four times, a creature that blocked the Ring-bearer
/// is sacrificed at end of combat, and the Ring-bearer's combat damage to a
/// player costs them 3 life more.
#[test]
fn rule_701_54c_the_third_and_fourth_abilities() {
    let s = Scenario::new()
        .permanent(P0, test_ring())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GIANT_SPIDER])
        .unknown_library(P0, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    let s = tempted(s, 4, bears);
    assert_eq!(emblems(&s)[0].card.abilities.len(), 5, "the first is two");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    // The second ability finds no card to draw, with a card to spare.
    let attacked = attack(&s, P0, &[bears], P1);
    let unblocked = advance_until(&resolve_stack(&attacked), |s| {
        s.turn.step == Step::EndOfCombat
    });
    assert_eq!(unblocked.player(P1).life, 15, "2 damage and 3 life");
    let s = advance_until(&resolve_stack(&attacked), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, spider, bears);
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P1, &GIANT_SPIDER).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.find_in_graveyard(P1, &GIANT_SPIDER).is_some());
    assert_eq!(s.player(P1).life, 20);
}

/// Rule 701.54a: a Ring-bearer another player gains control of stops being
/// one, even once its player has it back; its owner's emblem stays, and the
/// other player isn't tempted.
#[test]
fn rule_701_54a_a_stolen_ring_bearer_isnt_one() {
    let threaten = CardDefinition::instant(OracleId::new("test-take"), "Test Take", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::GainControl {
            what: Objects::Target(0),
            player: PlayerRef::Controller,
            until_end_of_turn: true,
        },
    );
    let s = Scenario::new()
        .permanent(P0, test_ring())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P1, threaten)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = tempt(&s, None);
    let s = act(&s, GameAction::pass(P0));
    let take = s.find_in_hand_named(P1, "Test Take").unwrap();
    let s = cast_from(
        &s,
        P1,
        take,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.object(bears).unwrap().controller, P1);
    assert!(bearers(&s).is_empty());
    assert!(!is_legendary(&s, bears));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.object(bears).unwrap().controller, P0);
    assert!(bearers(&s).is_empty());
    assert_eq!(emblems(&s).len(), 1);
}

/// Rule 701.54c: what a client shows of it. The emblem stands by its owner
/// under its own name and as its own card, says the abilities it has so far
/// and which creature it's about, which is said to be legendary now.
#[test]
fn the_ring_is_shown_with_what_it_does_so_far() {
    use mtg_engine::queries::{self, EffectViewKind};
    let s = Scenario::new()
        .permanent(P0, test_ring())
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .library(P0, &[FOREST, FOREST])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let shown = |s: &GameState| {
        let mut effects = queries::effects_view(s, Some(P0));
        assert_eq!(effects.len(), 1, "{effects:?}");
        effects.remove(0)
    };
    let view = |s: &GameState, id: ObjectId| queries::board_view(s).remove(&id.0).unwrap();
    let first =
        "Your Ring-bearer is legendary and can't be blocked by creatures with greater power.";
    let s = tempt(&s, Some(bears));
    let e = shown(&s);
    assert_eq!((e.kind, e.player), (EffectViewKind::Emblem, P0));
    assert_eq!(e.label, "The Ring");
    assert_eq!(e.text, first);
    assert_eq!(
        e.card.as_ref().map(|c| c.as_str()),
        Some("98737456-ac2a-420d-aa0e-778ba3a22cec")
    );
    assert_eq!(e.about, vec![bears]);
    assert_eq!(view(&s, bears).gained, ["legendary"]);
    assert_eq!(view(&s, bears).designations, ["Ring-bearer"]);
    assert_eq!(view(&s, lions).gained, [] as [&str; 0]);

    let s = tempt(&s, Some(lions));
    let e = shown(&s);
    assert_eq!(e.text.lines().count(), 2, "{}", e.text);
    assert_eq!(e.text.lines().next(), Some(first));
    assert_eq!(
        e.text.lines().nth(1),
        Some("Whenever your Ring-bearer attacks, draw a card, then discard a card.")
    );
    assert_eq!(e.about, vec![lions]);
    assert_eq!(view(&s, bears).gained, [] as [&str; 0]);
    assert_eq!(view(&s, lions).gained, ["legendary"]);

    let s = tempted(s, 3, lions);
    assert_eq!(shown(&s).text.lines().count(), 4, "four abilities at most");

    // Rule 113.7a: the emblem's ability on the stack is shown as its card.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[lions], P1);
    let stack = queries::stack_view(&s, Some(P0));
    let cards: Vec<_> = stack.iter().map(|i| i.card.clone()).collect();
    assert_eq!(cards, vec![e.card; stack.len()], "{stack:?}");
    assert!(!stack.is_empty());
}
