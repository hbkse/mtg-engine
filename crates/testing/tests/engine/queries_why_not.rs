//! `queries::why_not`: why a player can't use a card or permanent now, in
//! words (rules 601.2, 602.2, 305.2).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::queries::why_not;
use mtg_engine::*;

const CARD: OracleId = OracleId::from_static("test-why-not");

const MANA: &str = "Not enough mana";
const TARGETS: &str = "No legal targets";
const TIMING: &str = "Only in your main phase, with nothing on the stack";

fn instant() -> CardDefinition {
    CardDefinition::instant(CARD, "Test Card", "{1}").spell(vec![], Effect::gain_life(1))
}

fn creature() -> CardDefinition {
    CardDefinition::creature(CARD, "Test Card", "{1}", &["Cat"], 1, 1)
}

/// Why P0 can't use the first card of their hand.
fn in_hand(s: &GameState) -> Option<String> {
    why_not(s, P0, s.player(P0).hand[0])
}

/// Why P0 can't use the first card of their graveyard.
fn in_graveyard(s: &GameState) -> Option<String> {
    why_not(s, P0, s.player(P0).graveyard[0])
}

fn some(why: &str) -> Option<String> {
    Some(why.to_string())
}

/// Rules 601.2g-h: mana alone is wanting; and nothing is, once it's there.
#[test]
fn not_enough_mana() {
    let with = |mana| {
        Scenario::new()
            .card_in_hand(P0, instant())
            .mana(P0, ManaType::Green, mana)
            .build()
    };
    assert_eq!(in_hand(&with(0)), some(MANA));
    assert_eq!(in_hand(&with(1)), None);
    // Mana of the wrong colour.
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[FOREST, FOREST])
        .build();
    assert_eq!(in_hand(&s), some(MANA));
    // Only the player with priority, and about their own cards.
    assert_eq!(why_not(&s, P1, s.player(P0).hand[0]), None);
}

/// Rule 601.2c: with mana or without, what has nothing to target says so.
#[test]
fn no_legal_targets() {
    for mana in [0, 5] {
        let s = Scenario::new()
            .hand(P0, &[MURDER])
            .mana(P0, ManaType::Black, mana)
            .build();
        assert_eq!(in_hand(&s), some(TARGETS));
    }
    let s = Scenario::new()
        .hand(P0, &[MURDER])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    assert_eq!(in_hand(&s), some(MANA));
}

/// Rule 601.2c: a target an opponent chooses.
#[test]
fn no_target_for_an_opponent_to_choose() {
    let takes = CardDefinition::sorcery(CARD, "Test Card", "{1}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature().opponent_controls())
                .of_an_opponents_choice(),
        ],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .card_in_hand(P0, takes)
        .mana(P0, ManaType::White, 1)
        .build();
    assert_eq!(
        in_hand(&s),
        some("There is no target an opponent could choose for it")
    );
}

/// Rules 307.1 / 302.1: at a time only an instant can be cast.
#[test]
fn not_at_this_time() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .hand(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 9)
        .build();
    assert_eq!(in_hand(&s), some(TIMING));
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .hand(P0, &[FOREST])
        .build();
    assert_eq!(in_hand(&s), some(TIMING));
}

/// Rule 305.2: one land each turn.
#[test]
fn another_land() {
    let s = Scenario::new().hand(P0, &[FOREST, MOUNTAIN]).build();
    assert_eq!(in_hand(&s), None);
    let s = act(&s, GameAction::play_land(P0, s.player(P0).hand[0]).build());
    assert_eq!(in_hand(&s), some("You can't play another land this turn"));
}

/// Rule 601.2h: a cost there's nothing to pay with, the spell's own or that
/// of the keyword it's cast from the graveyard by.
#[test]
fn a_cost_with_nothing_to_pay_it() {
    let sacrifices = instant().with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
        ObjectFilter::creature(),
    )));
    let s = Scenario::new()
        .card_in_hand(P0, sacrifices)
        .mana(P0, ManaType::White, 3)
        .build();
    assert_eq!(in_hand(&s), some("You can't sacrifice a creature"));

    let s = Scenario::new()
        .card_in_graveyard(P0, instant().with_ability(Ability::jump_start()))
        .mana(P0, ManaType::White, 3)
        .build();
    assert_eq!(in_graveyard(&s), some("You can't discard a card"));

    let s = Scenario::new()
        .card_in_graveyard(P0, instant().with_ability(Ability::escape("{W}", 2)))
        .mana(P0, ManaType::White, 3)
        .build();
    assert_eq!(
        in_graveyard(&s),
        some("You can't exile 2 other cards in your graveyard")
    );
}

/// Rules 702.140a, 702.196a: a keyword that's cast in a way of its own.
#[test]
fn a_keyword_with_a_way_of_its_own() {
    let beams = instant().with_ability(Ability::beam_me_up("{W}"));
    let s = Scenario::new()
        .card_in_graveyard(P0, beams)
        .mana(P0, ManaType::White, 3)
        .build();
    assert_eq!(
        in_graveyard(&s),
        some("You can't return a creature you control to its owner's hand")
    );
}

/// "Tap another untapped creature you control", in words that read right.
#[test]
fn a_creature_to_tap() {
    let taps = creature().with_ability(Ability::Activated(ActivatedAbility::new(
        vec![Cost::tap_matching(
            ObjectFilter::creature().you_control().other(),
            1,
        )],
        vec![],
        Effect::gain_life(1),
    )));
    let s = Scenario::new().permanent(P0, taps).build();
    assert_eq!(
        why_not(&s, P0, s.battlefield[0]),
        some("You can't tap another untapped creature you control")
    );
}

/// A card cast from the graveyard lacks what any other would; one nothing
/// lets be used from there has nothing to say.
#[test]
fn from_the_graveyard() {
    let flashback = |s: Scenario| {
        s.card_in_graveyard(
            P0,
            CardDefinition::sorcery(CARD, "Test Card", "{1}")
                .spell(
                    vec![TargetSpec::creature()],
                    Effect::Destroy(Objects::Target(0)),
                )
                .with_ability(Ability::flashback("{2}{W}")),
        )
    };
    let s = flashback(Scenario::new().battlefield(P1, &[BEAR_CUB]))
        .mana(P0, ManaType::White, 2)
        .build();
    assert_eq!(in_graveyard(&s), some(MANA));
    let s = flashback(Scenario::new())
        .mana(P0, ManaType::White, 3)
        .build();
    assert_eq!(in_graveyard(&s), some(TARGETS));
    let s = flashback(Scenario::new().battlefield(P1, &[BEAR_CUB]))
        .step(Step::BeginningOfCombat)
        .mana(P0, ManaType::White, 3)
        .build();
    assert_eq!(in_graveyard(&s), some(TIMING));
    let s = Scenario::new()
        .card_in_graveyard(P0, instant())
        .graveyard(P0, &[FOREST])
        .build();
    for card in &s.player(P0).graveyard {
        assert_eq!(why_not(&s, P0, *card), None);
    }
}

/// "You may cast this card from your graveyard if [condition]", and it isn't
/// so.
#[test]
fn a_condition_that_isnt_met() {
    let s = Scenario::new()
        .card_in_graveyard(
            P0,
            creature().with_ability(Ability::CastFromGraveyardIf(
                Condition::creature_died_this_turn(),
            )),
        )
        .mana(P0, ManaType::White, 3)
        .build();
    assert_eq!(
        in_graveyard(&s),
        some("The condition for casting it from there isn't met")
    );
}

/// Rules 602.2b, 602.5a: what a permanent's ability lacks.
#[test]
fn a_permanents_ability() {
    let first = |s: &GameState| why_not(s, P0, s.battlefield[0]);
    let pumps = |cost: Vec<Cost>| {
        creature().with_ability(Ability::Activated(ActivatedAbility::new(
            cost,
            vec![],
            Effect::gain_life(1),
        )))
    };
    let mana = || Cost::Mana("{2}".parse().unwrap());
    let s = Scenario::new().permanent(P0, pumps(vec![mana()])).build();
    assert_eq!(first(&s), some(MANA));
    let s = Scenario::new()
        .permanent(P0, pumps(vec![mana(), Cost::Tap]))
        .build();
    let id = s.battlefield[0];
    assert_eq!(first(&s), some(MANA));
    let mut tapped = s.clone();
    tapped.object_mut(id).unwrap().tapped = true;
    assert_eq!(first(&tapped), some("It's tapped"));
    // One with nothing to activate has nothing to say.
    let s = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    assert_eq!(first(&s), None);
}

/// Rule 302.6.
#[test]
fn a_summoning_sick_creature() {
    let s = Scenario::new()
        .hand(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool()));
    let elves = s.battlefield[0];
    assert_eq!(why_not(&s, P0, elves), some("It has summoning sickness"));
}

/// Rules 606.3, 606.6.
#[test]
fn a_planeswalkers_abilities() {
    let walker = CardDefinition::planeswalker(CARD, "Test Card", "{2}", "Ajani", 3)
        .with_ability(Ability::loyalty(-4, vec![], Effect::gain_life(4)));
    let s = Scenario::new().permanent(P0, walker.clone()).build();
    let id = s.battlefield[0];
    assert_eq!(why_not(&s, P0, id), some("Not enough loyalty"));
    let walker = walker.with_ability(Ability::loyalty(1, vec![], Effect::gain_life(1)));
    let s = Scenario::new().permanent(P0, walker).build();
    let id = s.battlefield[0];
    assert_eq!(why_not(&s, P0, id), None);
    let s = resolve_top(&act(&s, GameAction::activate(P0, id, 1).build()));
    assert_eq!(
        why_not(&s, P0, id),
        some("You've already activated one of its loyalty abilities this turn")
    );
}

/// Rule 702.62a: a card with suspend lacks the mana to suspend it, though
/// it could never be cast from the hand (118.6).
#[test]
fn rule_702_62a_a_card_with_suspend() {
    let waits = CardDefinition::sorcery(CARD, "Test Card", "")
        .with_color_indicator(&[Color::Blue])
        .spell(vec![], Effect::gain_life(1))
        .suspend(4, "{U}");
    let with = |mana| {
        Scenario::new()
            .card_in_hand(P0, waits.clone())
            .mana(P0, ManaType::Blue, mana)
            .build()
    };
    assert_eq!(in_hand(&with(0)), some(MANA));
    assert_eq!(in_hand(&with(1)), None);
}

/// Rules 205.4e, 101.2: what keeps a spell from being cast at all is said in
/// the words it's refused with.
#[test]
fn what_forbids_it() {
    let s = Scenario::new()
        .hand(P0, &[URZAS_RUINOUS_BLAST])
        .mana(P0, ManaType::White, 9)
        .build();
    let why = in_hand(&s).unwrap();
    assert!(why.contains("legendary"), "{why}");
}
