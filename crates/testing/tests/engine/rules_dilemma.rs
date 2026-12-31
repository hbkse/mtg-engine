//! Facing a dilemma (rule 700.17): a player faces a dilemma whenever they
//! choose one or more modes for a spell or ability — as a modal spell is
//! cast (601.2b), a modal ability activated (602.2b) or a modal triggered
//! ability put on the stack (603.3c); "whenever you face a dilemma", "if you
//! faced a dilemma this turn", "for each dilemma you've faced this turn".

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// The dilemmas faced this turn, as (player, spell or ability's source).
fn dilemmas(s: &GameState) -> Vec<(PlayerId, ObjectId)> {
    s.history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::ModesChosen { player, source } => Some((*player, *source)),
            _ => None,
        })
        .collect()
}

/// "Whenever you face a dilemma, you gain 1 life."
fn dilemma_watcher() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("Dilemma Watcher"),
        "Dilemma Watcher",
        "{1}",
        &["Advisor"],
        1,
        1,
    )
    .with_ability(Ability::triggered(
        Trigger::faces_dilemma(Who::You),
        vec![],
        Effect::gain_life(1),
    ))
}

/// "Choose one or both — • You gain 2 life. • You gain 3 life."
fn dilemma_charm() -> CardDefinition {
    CardDefinition::instant(OracleId::new("Dilemma Charm"), "Dilemma Charm", "{U}")
        .modal_choose(
            2,
            false,
            vec![
                (vec![], Effect::gain_life(2)),
                (vec![], Effect::gain_life(3)),
            ],
        )
        .choosing_at_least(1)
}

/// "An opponent chooses one — • You gain 2 life. • You gain 3 life."
fn their_choice() -> CardDefinition {
    CardDefinition::instant(OracleId::new("Their Choice"), "Their Choice", "{U}")
        .modal(vec![
            (vec![], Effect::gain_life(2)),
            (vec![], Effect::gain_life(3)),
        ])
        .modes_chosen_by_opponent()
}

/// "{0}: Choose one — • You gain 1 life. • You gain 2 life."
fn modal_relic() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("Modal Relic"), "Modal Relic", "{1}").with_ability(
        Ability::Activated(ActivatedAbility {
            modes: vec![
                SpellMode::new(vec![], Effect::gain_life(1)),
                SpellMode::new(vec![], Effect::gain_life(2)),
            ],
            ..ActivatedAbility::new(vec![], vec![], Effect::seq(vec![]))
        })
        .with_text("{0}: Choose one —"),
    )
}

/// "When this creature enters, choose one — • You gain 1 life. • You gain
/// 2 life." (`random`: "choose one at random"; `up_to`: "choose up to
/// one").
fn modal_entrant(random: bool, up_to: bool) -> CardDefinition {
    let mut ability = Ability::triggered_modal(
        Trigger::this_enters(),
        None,
        vec![
            (vec![], Effect::gain_life(1)),
            (vec![], Effect::gain_life(2)),
        ],
        false,
    );
    if random {
        ability = ability.modes_at_random();
    }
    if up_to {
        ability = ability.choosing_up_to();
    }
    CardDefinition::creature(
        OracleId::new("Modal Entrant"),
        "Modal Entrant",
        "{G}",
        &["Elf"],
        1,
        1,
    )
    .with_ability(ability.with_text("When this creature enters, choose one —"))
}

/// Rules 700.17 / 601.2b: casting a modal spell is facing a dilemma, once
/// however many modes are chosen; the trigger goes on the stack above the
/// spell. A spell with no modes isn't one.
#[test]
fn rule_700_17_casting_a_modal_spell_faces_one_dilemma() {
    let s = Scenario::new()
        .permanent(P0, dilemma_watcher())
        .card_in_hand(P0, dilemma_charm())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bolted = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(dilemmas(&bolted).is_empty(), "no modes, no dilemma");
    let charm = s.find_in_hand_named(P0, "Dilemma Charm").unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, charm)
            .modes(vec![0, 1])
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(dilemmas(&s), vec![(P0, spell_at(&s, 0))], "one dilemma");
    assert_eq!(s.stack.len(), 2, "the trigger is above the spell");
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20 + 1 + 2 + 3);
}

/// Rule 700.17: "whenever you face a dilemma" doesn't see an opponent's
/// choice of modes.
#[test]
fn rule_700_17_an_opponents_modal_spell_isnt_your_dilemma() {
    let s = Scenario::new()
        .permanent(P1, dilemma_watcher())
        .card_in_hand(P0, dilemma_charm())
        .mana(P0, ManaType::Blue, 1)
        .build();
    let charm = s.find_in_hand_named(P0, "Dilemma Charm").unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, charm)
            .modes(vec![0])
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(dilemmas(&s), vec![(P0, spell_at(&s, 0))]);
    assert_eq!(s.stack.len(), 1, "their watcher doesn't trigger");
}

/// Rules 700.17 / 700.2e: when an opponent chooses the spell's mode, the
/// opponent is the one who faces the dilemma.
#[test]
fn rule_700_17_the_player_who_chooses_faces_the_dilemma() {
    let s = Scenario::new()
        .permanent(P1, dilemma_watcher())
        .card_in_hand(P0, their_choice())
        .mana(P0, ManaType::Blue, 1)
        .build();
    let spell = s.find_in_hand_named(P0, "Their Choice").unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, spell)
            .payment(Payment::from_pool())
            .build(),
    );
    assert!(dilemmas(&s).is_empty(), "nothing is chosen yet");
    let s = option(&s, P1, 0);
    assert_eq!(dilemmas(&s).len(), 1);
    assert_eq!(dilemmas(&s)[0].0, P1);
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P1).life, 21, "P1's watcher triggered");
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 700.17 / 602.2b: activating a modal ability is facing a dilemma.
#[test]
fn rule_700_17_activating_a_modal_ability_faces_a_dilemma() {
    let s = Scenario::new()
        .permanent(P0, dilemma_watcher())
        .permanent(P0, modal_relic())
        .build();
    let relic = s.find_on_battlefield_named(P0, "Modal Relic").unwrap();
    let index = ability_index(&s, relic, "Choose one");
    let s = act(&s, GameAction::activate(P0, relic, index).mode(1).build());
    assert_eq!(dilemmas(&s), vec![(P0, relic)]);
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 23);
}

/// Rules 700.17 / 603.3c: choosing the mode of a modal triggered ability
/// as it's put on the stack is facing a dilemma.
#[test]
fn rule_700_17_choosing_a_triggered_abilitys_mode_faces_a_dilemma() {
    let s = Scenario::new()
        .permanent(P0, dilemma_watcher())
        .card_in_hand(P0, modal_entrant(false, false))
        .mana(P0, ManaType::Green, 1)
        .build();
    let entrant = s.find_in_hand_named(P0, "Modal Entrant").unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, entrant)
            .payment(Payment::from_pool())
            .build(),
    );
    assert!(dilemmas(&s).is_empty(), "a creature spell has no modes");
    let s = advance_until(&s, |s| s.pending.is_some());
    let s = option(&s, P0, 1);
    assert_eq!(dilemmas(&s).len(), 1);
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 23);
}

/// Rule 700.17: a player who chooses a mode at random has chosen one;
/// choosing no mode ("choose up to one") isn't choosing one or more, and is
/// no dilemma.
#[test]
fn rule_700_17_a_random_mode_is_a_dilemma_and_no_mode_is_none() {
    let random = Scenario::new()
        .card_in_hand(P0, modal_entrant(true, false))
        .mana(P0, ManaType::Green, 1)
        .build();
    let entrant = random.find_in_hand_named(P0, "Modal Entrant").unwrap();
    let s = act(
        &random,
        GameAction::cast(P0, entrant)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert!(s.player(P0).life > 20, "a random mode resolved");
    assert_eq!(dilemmas(&s).len(), 1);

    let up_to = Scenario::new()
        .card_in_hand(P0, modal_entrant(false, true))
        .mana(P0, ManaType::Green, 1)
        .build();
    let entrant = up_to.find_in_hand_named(P0, "Modal Entrant").unwrap();
    let s = act(
        &up_to,
        GameAction::cast(P0, entrant)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = advance_until(&s, |s| s.pending.is_some());
    let Some(Decision::TriggerMode { choose_none, .. }) = &s.pending else {
        panic!("expected the trigger's mode, got {:?}", s.pending);
    };
    let s = option(&s, P0, choose_none.expect("no mode may be chosen"));
    assert!(dilemmas(&s).is_empty());
}

/// Rules 700.17 / 707.10: a copy of a modal spell has the original's
/// modes, copied rather than chosen: no dilemma for the copy.
#[test]
fn rule_700_17_a_copys_modes_are_no_dilemma() {
    let s = Scenario::new()
        .card_in_hand(P0, dilemma_charm())
        .hand(P0, &[TWINCAST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let charm = s.find_in_hand_named(P0, "Dilemma Charm").unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, charm)
            .modes(vec![0])
            .payment(Payment::from_pool())
            .build(),
    );
    let original = spell_at(&s, 0);
    let s = cast(
        &s,
        P0,
        &TWINCAST,
        vec![Target::Object(original)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 2, "the copy is on the stack");
    assert_eq!(dilemmas(&s).len(), 1, "only the cast");
}

/// "This creature gets +2/+0 as long as you faced a dilemma this turn."
fn dilemma_brute() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("Dilemma Brute"),
        "Dilemma Brute",
        "{1}",
        &["Rogue"],
        1,
        1,
    )
    .with_ability(Ability::as_long_as(
        Condition::faced_dilemma_this_turn(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
}

/// Rule 700.17: "if you faced a dilemma this turn" and "for each dilemma
/// you've faced this turn" count the spells and abilities you chose modes
/// for.
#[test]
fn rule_700_17_dilemmas_faced_this_turn() {
    let s = Scenario::new()
        .permanent(P0, modal_relic())
        .permanent(P0, dilemma_brute())
        .permanent(P1, dilemma_brute())
        .build();
    let relic = s.find_on_battlefield_named(P0, "Modal Relic").unwrap();
    let mine = s.find_on_battlefield_named(P0, "Dilemma Brute").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Dilemma Brute").unwrap();
    let index = ability_index(&s, relic, "Choose one");
    let count = |s: &GameState| s.evaluate_amount(&Amount::dilemmas_faced_this_turn(), P0, None);
    assert_eq!(count(&s), 0);
    assert_eq!(s.power(mine), Some(1));
    let s = act(&s, GameAction::activate(P0, relic, index).mode(0).build());
    let s = act(&s, GameAction::activate(P0, relic, index).mode(1).build());
    assert_eq!(count(&s), 2);
    assert_eq!(s.power(mine), Some(3));
    assert_eq!(s.power(theirs), Some(1), "P1 faced none");
}
