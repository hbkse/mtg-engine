//! Enlist (rule 702.154): an optional cost to attack (702.154b, 508.1g),
//! tapping a nonattacking creature, and the linked triggered ability that
//! adds the tapped creature's power to the attacker's.

use crate::common::*;
use mtg_engine::*;

fn creature(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{}", name.to_lowercase().replace(' ', "-"))),
        name,
        "{0}",
        &["Test"],
        power,
        toughness,
    )
}

/// A 2/2 with enlist.
fn enlister_card() -> CardDefinition {
    creature("Enlister", 2, 2).with_ability(Ability::enlist())
}

/// P0 in the declare attackers step with the Enlister and a 3/1 Helper.
fn position() -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, enlister_card())
        .permanent(P0, creature("Helper", 3, 1))
        .build();
    let enlister = s.find_on_battlefield_named(P0, "Enlister").unwrap();
    let helper = s.find_on_battlefield_named(P0, "Helper").unwrap();
    (s, enlister, helper)
}

fn declare(
    s: &GameState,
    attackers: &[ObjectId],
    enlist: &[(ObjectId, ObjectId)],
) -> Result<GameState, InvalidAction> {
    let mut action = GameAction::declare_attackers(
        P0,
        attackers
            .iter()
            .map(|a| AttackDeclaration {
                attacker: *a,
                target: AttackTarget::Player(P1),
            })
            .collect(),
    );
    for (attacker, creature) in enlist {
        action = action.enlist(*attacker, *creature);
    }
    apply(s, action.build(), &ApplyFlags::NONE)
}

/// Rules 702.154 / 702.154a-b / 508.1g / 508.1j: as it attacks, the Enlister taps
/// the Helper; when it does, it gets +3/+0 until end of turn.
#[test]
fn enlisting_taps_the_creature_and_adds_its_power() {
    let (s, enlister, helper) = position();
    let s = declare(&s, &[enlister], &[(enlister, helper)]).unwrap();
    assert!(s.object(helper).unwrap().tapped);
    assert!(s.object(helper).unwrap().attacking.is_none());
    assert!(s.object(enlister).unwrap().attacking.is_some());
    assert_eq!(s.stack.len(), 1, "the linked trigger");
    assert_eq!(s.power(enlister), Some(2));
    let s = resolve_top(&s);
    assert_eq!(s.power(enlister), Some(5));
    assert_eq!(s.toughness(enlister), Some(2));
    // Until end of turn.
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.power(enlister), Some(2));
}

/// Rule 508.1g: enlist is optional: attacking without it taps nothing and
/// triggers nothing.
#[test]
fn enlist_is_optional() {
    let (s, enlister, helper) = position();
    let s = declare(&s, &[enlister], &[]).unwrap();
    assert!(!s.object(helper).unwrap().tapped);
    assert!(s.stack.is_empty());
    assert_eq!(s.power(enlister), Some(2));
}

/// Rules 702.154a / 702.154c: it can't enlist itself, a creature chosen to
/// attack, a tapped creature or an opponent's; and only a creature with
/// enlist that attacks enlists.
#[test]
fn what_cant_be_enlisted() {
    let (s, enlister, helper) = position();
    let illegal = |r: Result<GameState, InvalidAction>| {
        assert!(
            matches!(r, Err(InvalidAction::IllegalAttacker { .. })),
            "{r:?}"
        )
    };
    illegal(declare(&s, &[enlister], &[(enlister, enlister)]));
    illegal(declare(&s, &[enlister, helper], &[(enlister, helper)]));
    // The Helper has no enlist.
    illegal(declare(&s, &[helper], &[(helper, enlister)]));
    // Not attacking.
    illegal(declare(&s, &[], &[(enlister, helper)]));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, enlister_card())
        .permanent_tapped(P0, creature("Helper", 3, 1))
        .permanent(P1, creature("Foe", 3, 3))
        .build();
    let enlister = s.find_on_battlefield_named(P0, "Enlister").unwrap();
    let tapped = s.find_on_battlefield_named(P0, "Helper").unwrap();
    let foe = s.find_on_battlefield_named(P1, "Foe").unwrap();
    illegal(declare(&s, &[enlister], &[(enlister, tapped)]));
    illegal(declare(&s, &[enlister], &[(enlister, foe)]));
}

/// Rule 702.154a: the tapped creature must have haste or have been under
/// its controller's control continuously since the turn began.
#[test]
fn a_summoning_sick_creature_needs_haste_to_be_enlisted() {
    let recruit = creature("Recruit", 1, 1);
    let hasty = creature("Hasty Recruit", 1, 1).with_keywords(&[Keyword::Haste]);
    let s = Scenario::new()
        .permanent(P0, enlister_card())
        .card_in_hand(P0, recruit)
        .card_in_hand(P0, hasty)
        .build();
    let enlister = s.find_on_battlefield_named(P0, "Enlister").unwrap();
    let mut s = s;
    for name in ["Recruit", "Hasty Recruit"] {
        let card = s.find_in_hand_named(P0, name).unwrap();
        s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    }
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let recruit = s.find_on_battlefield_named(P0, "Recruit").unwrap();
    let hasty = s.find_on_battlefield_named(P0, "Hasty Recruit").unwrap();
    assert!(matches!(
        declare(&s, &[enlister], &[(enlister, recruit)]),
        Err(InvalidAction::IllegalAttacker { .. })
    ));
    let options = queries::attack_options(&s, P0);
    let option = options.iter().find(|o| o.attacker == enlister).unwrap();
    assert_eq!(option.enlist, vec![hasty]);
    let s = declare(&s, &[enlister], &[(enlister, hasty)]).unwrap();
    assert_eq!(resolve_top(&s).power(enlister), Some(3));
}

/// Rule 702.154d: each instance of enlist pays for one creature and
/// triggers only for it; one instance can't tap two creatures, nor can two
/// attackers tap the same one.
#[test]
fn one_creature_for_each_instance() {
    let double = creature("Double Enlister", 1, 1)
        .with_ability(Ability::enlist())
        .with_ability(Ability::enlist());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, double)
        .permanent(P0, enlister_card())
        .permanent(P0, creature("Helper", 3, 1))
        .permanent(P0, creature("Other Helper", 4, 1))
        .build();
    let double = s.find_on_battlefield_named(P0, "Double Enlister").unwrap();
    let enlister = s.find_on_battlefield_named(P0, "Enlister").unwrap();
    let helper = s.find_on_battlefield_named(P0, "Helper").unwrap();
    let other = s.find_on_battlefield_named(P0, "Other Helper").unwrap();
    assert!(matches!(
        declare(&s, &[enlister], &[(enlister, helper), (enlister, other)]),
        Err(InvalidAction::IllegalAttacker { .. })
    ));
    assert!(matches!(
        declare(
            &s,
            &[enlister, double],
            &[(enlister, helper), (double, helper)]
        ),
        Err(InvalidAction::IllegalAttacker { .. })
    ));
    let s = declare(&s, &[double], &[(double, helper), (double, other)]).unwrap();
    assert_eq!(s.stack.len(), 2, "one trigger for each instance paid");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(double), Some(1 + 3 + 4));
}

/// Rules 702.154a / 608.2h: X is the tapped creature's power as the
/// ability resolves, or as it last existed.
#[test]
fn x_is_the_tapped_creatures_power_as_the_ability_resolves() {
    let rally = CardDefinition::instant(OracleId::new("test-rally"), "Test Rally", "{0}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 2, 0));
    let slay = CardDefinition::instant(OracleId::new("test-slay"), "Test Slay", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, enlister_card())
        .permanent(P0, creature("Helper", 3, 1))
        .card_in_hand(P0, rally)
        .card_in_hand(P0, slay)
        .build();
    let enlister = s.find_on_battlefield_named(P0, "Enlister").unwrap();
    let helper = s.find_on_battlefield_named(P0, "Helper").unwrap();
    let declared = declare(&s, &[enlister], &[(enlister, helper)]).unwrap();
    let spell = |s: &GameState, name: &str| s.find_in_hand_named(P0, name).unwrap();
    // Pumped in response: 5 power when the trigger resolves.
    let rallied = cast_from(
        &declared,
        P0,
        spell(&declared, "Test Rally"),
        vec![Target::Object(helper)],
        Payment::default(),
    )
    .unwrap();
    let rallied = resolve_top(&resolve_top(&rallied));
    assert_eq!(rallied.power(enlister), Some(2 + 5));
    // Destroyed in response: its power as it last existed.
    let slain = cast_from(
        &declared,
        P0,
        spell(&declared, "Test Slay"),
        vec![Target::Object(helper)],
        Payment::default(),
    )
    .unwrap();
    let slain = resolve_top(&slain);
    assert!(slain.object(helper).is_none());
    let slain = resolve_top(&slain);
    assert_eq!(slain.power(enlister), Some(2 + 3));
}

/// Rule 702.154c: "whenever this creature enlists a creature" triggers on
/// paying the enlist cost (`GameEvent::Enlisted`), and is about the attacker
/// and the enlisted creature.
#[test]
fn enlisting_is_an_event() {
    let recruiter = creature("Recruiter", 2, 2)
        .with_ability(Ability::enlist())
        .with_ability(
            Ability::triggered(
                Trigger::enlists(ObjectFilter::attached_self()),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever this creature enlists a creature, you gain 1 life."),
        );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, recruiter)
        .permanent(P0, creature("Helper", 3, 1))
        .build();
    let recruiter = s.find_on_battlefield_named(P0, "Recruiter").unwrap();
    let helper = s.find_on_battlefield_named(P0, "Helper").unwrap();
    let without = declare(&s, &[recruiter], &[]).unwrap();
    assert!(without.stack.is_empty());
    let with = declare(&s, &[recruiter], &[(recruiter, helper)]).unwrap();
    assert_eq!(with.stack.len(), 2, "the enlist trigger and the life gain");
    let life = with.player(P0).life;
    let done = resolve_top(&resolve_top(&with));
    assert_eq!(done.player(P0).life, life + 1);
    assert_eq!(done.power(recruiter), Some(5));
}

/// The client's view: `attack_options` lists each attacker's instances of
/// enlist and the creatures it could enlist (702.154a).
#[test]
fn attack_options_list_what_each_attacker_may_enlist() {
    let (s, enlister, helper) = position();
    let options = queries::attack_options(&s, P0);
    let of = |id: ObjectId| options.iter().find(|o| o.attacker == id).unwrap();
    assert_eq!(of(enlister).enlist_instances, 1);
    assert_eq!(of(enlister).enlist, vec![helper]);
    assert_eq!(of(helper).enlist_instances, 0);
    assert!(of(helper).enlist.is_empty());
    // Its words come from the engine.
    let words = of(enlister).enlist_labels.clone().unwrap();
    assert_eq!(words.label, "Enlist");
    assert_eq!(words.prompt, "Choose a creature for Enlister to enlist");
    assert_eq!(
        words.detail,
        "Tap it as Enlister attacks; Enlister gets +X/+0 until end of turn, where X is its power."
    );
    assert!(of(helper).enlist_labels.is_none());
}

/// Rules 508.2b / 603.3b: the enlist bonus goes on the stack with the
/// attack triggers, above them (the engine's order; it doesn't ask), so an
/// attack trigger reading the attacker's power sees the bonus.
#[test]
fn the_bonus_resolves_before_the_attack_triggers() {
    let gauger = creature("Gauger", 2, 2)
        .with_ability(Ability::enlist())
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("Whenever this creature attacks, you gain life equal to its power."),
        );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, gauger)
        .permanent(P0, creature("Helper", 3, 1))
        .build();
    let gauger = s.find_on_battlefield_named(P0, "Gauger").unwrap();
    let helper = s.find_on_battlefield_named(P0, "Helper").unwrap();
    let s = declare(&s, &[gauger], &[(gauger, helper)]).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 20 + 5);
}
