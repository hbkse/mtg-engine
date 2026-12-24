//! Abilities (rule 113): where abilities work (113.6), abilities gained
//! with their activation instructions (113.10a), "can't have" (113.11), and
//! qualities that aren't abilities (113.12).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

#[test]
fn a_creature_that_cant_have_counters_gets_none() {
    // Rule 113.6i: Tatterkite can't have counters put on it; the rest of
    // Fleeting Flight still happens.
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, TATTERKITE])
        .hand(P0, &[FLEETING_FLIGHT])
        .build();
    let kite = s.find_on_battlefield(P0, &TATTERKITE).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = cast(
        &s,
        P0,
        &FLEETING_FLIGHT,
        vec![Target::Object(kite)],
        Payment::tap(&plains),
    );

    let s = resolve_top(&s);

    assert!(s.object(kite).unwrap().counters.is_empty());
    assert_eq!(s.power(kite), Some(2));
}

#[test]
fn creatures_that_cant_have_deathtouch_lose_it() {
    // Rule 113.11: Archetype of Finality: opponents' creatures lose
    // deathtouch and can't have it; its controller's creatures have it.
    let s = Scenario::new()
        .battlefield(P0, &[ARCHETYPE_OF_FINALITY, BEAR_CUB])
        .battlefield(P1, &[VILE_ENTOMBER])
        .build();
    let entomber = s.find_on_battlefield(P1, &VILE_ENTOMBER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();

    assert!(!s.has_keyword(entomber, Keyword::Deathtouch));
    assert!(
        !s.abilities_of(entomber)
            .contains(&Ability::Keyword(Keyword::Deathtouch))
    );
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
}

/// An enchantment: "Creatures can't have flying" (rule 113.11) and "{0}:
/// Sacrifice this enchantment".
fn grounding() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-grounding"), "Test Grounding", "{0}")
        .with_ability(Ability::Static(StaticAbility::CantHaveKeyword {
            filter: ObjectFilter::creature(),
            keyword: Keyword::Flying,
        }))
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::sacrifice(Objects::This),
        ))
}

/// Casts a spell with `effect` targeting the Bear, resolves it, then
/// sacrifices the "can't have flying" enchantment.
fn grant_then_remove_the_ban(effect: Effect) -> (GameState, ObjectId) {
    let spell = CardDefinition::instant(OracleId::new("test-grant"), "Test Grant", "{0}")
        .spell(vec![TargetSpec::creature()], effect);
    let s = Scenario::new()
        .permanent(P0, grounding())
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, spell)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let ban = s.find_on_battlefield_named(P0, "Test Grounding").unwrap();
    let spell = s.find_in_hand_named(P0, "Test Grant").unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, spell)
                .targets(vec![Target::Object(bear)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert!(!s.has_keyword(bear, Keyword::Flying));
    let s = resolve_top(&activate(&s, P0, ban, 1, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Test Grounding").is_none());
    (s, bear)
}

/// Rule 113.11: a resolving spell's "gains flying until end of turn", given
/// while the creature can't have flying, doesn't apply to it at all: it
/// doesn't fly once the "can't have" effect ends (Archetype of Finality's
/// ruling).
#[test]
fn a_resolved_grant_of_an_ability_it_cant_have_never_applies() {
    let (s, bear) =
        grant_then_remove_the_ban(Effect::gain_keyword(Objects::Target(0), Keyword::Flying));
    assert!(!s.has_keyword(bear, Keyword::Flying));
}

/// Rule 113.11: only that part of the effect doesn't apply: "becomes 4/4
/// and gains flying" still makes it 4/4.
#[test]
fn the_other_parts_of_that_effect_still_apply() {
    let (s, bear) = grant_then_remove_the_ban(Effect::until_end_of_turn(
        Objects::Target(0),
        ContinuousEffectKind::Characteristics(CharacteristicChanges {
            set_base_pt: Some((4, 4)),
            add_abilities: vec![Ability::Keyword(Keyword::Flying)],
            ..Default::default()
        }),
    ));
    assert!(!s.has_keyword(bear, Keyword::Flying));
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(4));
}

fn skygames(step: Step) -> GameState {
    Scenario::new()
        .step(step)
        .battlefield(P0, &[ISLAND, BEAR_CUB])
        .attached(P0, &SKYGAMES, P0, &ISLAND)
        .build()
}

#[test]
fn a_gained_activated_ability_keeps_its_activation_instructions() {
    // Rule 113.10a: the land gained "{T}: ... Activate only as a sorcery."
    let s = skygames(Step::PrecombatMain);
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();

    let next = activate(
        &s,
        P0,
        island,
        1,
        vec![Target::Object(bear)],
        Payment::default(),
    )
    .unwrap();
    let next = resolve_top(&next);

    assert!(next.has_keyword(bear, Keyword::Flying));
}

#[test]
fn a_gained_sorcery_speed_ability_cant_be_activated_in_upkeep() {
    let s = skygames(Step::Upkeep);
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();

    let err = activate(
        &s,
        P0,
        island,
        1,
        vec![Target::Object(bear)],
        Payment::default(),
    )
    .unwrap_err();

    assert!(matches!(err, InvalidAction::SorceryTiming), "{err}");
}

fn raider_in_hand() -> GameState {
    Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GHOST_LIT_RAIDER])
        .build()
}

#[test]
fn a_discard_this_card_ability_works_from_the_hand() {
    // Rule 113.6j: channel's cost can be paid only from the hand.
    let s = raider_in_hand();
    let raider = s.find_in_hand(P0, &GHOST_LIT_RAIDER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);

    let next = activate(
        &s,
        P0,
        raider,
        1,
        vec![Target::Object(bear)],
        Payment::tap(&mountains),
    )
    .unwrap();
    assert!(
        next.find_in_graveyard(P0, &GHOST_LIT_RAIDER).is_some(),
        "discarded as the cost"
    );
    let next = resolve_top(&next);

    assert!(
        next.find_on_battlefield(P1, &BEAR_CUB).is_none(),
        "4 damage killed it"
    );
}

#[test]
fn a_battlefield_ability_doesnt_work_from_the_hand() {
    let s = raider_in_hand();
    let raider = s.find_in_hand(P0, &GHOST_LIT_RAIDER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);

    let err = activate(
        &s,
        P0,
        raider,
        0,
        vec![Target::Object(bear)],
        Payment::tap(&mountains[..3]),
    )
    .unwrap_err();

    assert!(matches!(err, InvalidAction::WrongZone { .. }), "{err}");
}

/// Rule 113.6m: "{2}, Return a tapped creature you control to its owner's
/// hand: Put this card from your hand onto the battlefield." works only
/// from the hand, since its effect moves the card out of it; the cost
/// returns one matching creature.
#[test]
fn an_ability_whose_effect_moves_the_card_from_the_hand_works_there() {
    let retreat = || {
        CardDefinition::land(OracleId::new("test-retreat"), "Test Retreat").with_ability(
            Ability::activated(
                vec![
                    Cost::Mana(ManaCost::parse("{2}").unwrap()),
                    Cost::return_permanent(ObjectFilter::creature().you_control().tapped(true)),
                ],
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(ObjectFilter::this_card_in_hand()),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            ),
        )
    };
    let s = Scenario::new()
        .card_in_hand(P0, retreat())
        .permanent(P0, retreat())
        .battlefield(P0, &[BEAR_CUB])
        .battlefield_tapped(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let in_hand = s.find_in_hand_named(P0, "Test Retreat").unwrap();
    let on_field = s.find_on_battlefield_named(P0, "Test Retreat").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let returning = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Return(id)],
        ..Payment::from_pool()
    };
    let err = activate(&s, P0, on_field, 0, vec![], returning(lions)).unwrap_err();
    assert!(matches!(err, InvalidAction::WrongZone { .. }), "{err}");
    assert!(
        activate(&s, P0, in_hand, 0, vec![], returning(bear)).is_err(),
        "an untapped creature doesn't pay it"
    );
    assert!(
        activate(&s, P0, in_hand, 0, vec![], Payment::from_pool()).is_err(),
        "a creature must be returned"
    );
    let s = activate(&s, P0, in_hand, 0, vec![], returning(lions)).unwrap();
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    let s = resolve_top(&s);
    assert_eq!(
        s.permanents_controlled_by(P0).len(),
        3,
        "both Retreats and the Bear"
    );
    assert!(s.find_in_hand_named(P0, "Test Retreat").is_none());
}

#[test]
fn a_put_into_graveyard_from_library_trigger_works_from_the_graveyard() {
    // Rule 113.6k: Narcomoeba milled by Inspiration from Beyond triggers
    // from the graveyard and may put itself onto the battlefield.
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[INSPIRATION_FROM_BEYOND])
        .library(P0, &[NARCOMOEBA, FOREST, FOREST, FOREST])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = cast(
        &s,
        P0,
        &INSPIRATION_FROM_BEYOND,
        vec![],
        Payment::tap(&islands),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "Narcomoeba's ability triggered");

    let s = resolve_top(&s);
    let s = option(&s, P0, 1);

    assert!(s.find_on_battlefield(P0, &NARCOMOEBA).is_some());
}

#[test]
fn losing_all_abilities_doesnt_remove_a_quality() {
    // Rule 113.12: "can't be blocked this turn" isn't an ability, so Eaten
    // by Piranhas' "loses all abilities" leaves it in place.
    let s = Scenario::new()
        .battlefield(P0, &[GATEWAY_SNEAK, ISLAND, ISLAND])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[DIMIR_GUILDGATE, EATEN_BY_PIRANHAS])
        .build();
    let sneak = s.find_on_battlefield(P0, &GATEWAY_SNEAK).unwrap();
    let s = play_land(&s, P0, &DIMIR_GUILDGATE);
    let s = resolve_top(&s);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = cast(
        &s,
        P0,
        &EATEN_BY_PIRANHAS,
        vec![Target::Object(sneak)],
        Payment::tap(&islands),
    );
    let s = resolve_top(&s);
    assert!(s.abilities_of(sneak).is_empty(), "it lost all abilities");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[sneak], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();

    let err = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bear,
                attacker: sneak,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap_err();

    assert!(matches!(err, InvalidAction::IllegalBlocker { .. }), "{err}");
}
