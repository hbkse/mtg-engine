//! Card types (rules 300-307): lands that are also creatures, Auras put
//! onto the battlefield without being cast, setting a land's basic land
//! type, lands put onto the battlefield, and who controls an Aura or
//! Equipment and its abilities.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

// ----- 300 / 302 / 305: Dryad Arbor ------------------------------------------------

/// Rule 300.2a: a land creature can only be played as a land, never cast.
#[test]
fn a_land_creature_is_played_not_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[DRYAD_ARBOR])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(matches!(
        try_cast(&s, P0, &DRYAD_ARBOR, vec![], Payment::tap(&[forest])),
        Err(InvalidAction::CannotCastLand { .. })
    ));
    let s = play_land(&s, P0, &DRYAD_ARBOR);
    let arbor = s.find_on_battlefield(P0, &DRYAD_ARBOR).unwrap();
    assert!(s.stack.is_empty(), "playing a land doesn't use the stack");
    assert!(s.is_creature(arbor));
    assert_eq!(s.lands_played_this_turn(P0), 1);
}

/// Rule 302.6: a land that is also a creature is summoning sick, so its
/// {T} mana ability can't be activated the turn it's played.
#[test]
fn a_land_creature_has_summoning_sickness() {
    let s = Scenario::new().hand(P0, &[DRYAD_ARBOR]).build();
    let s = play_land(&s, P0, &DRYAD_ARBOR);
    let arbor = s.find_on_battlefield(P0, &DRYAD_ARBOR).unwrap();
    assert!(activate(&s, P0, arbor, 0, vec![], Payment::from_pool()).is_err());
}

/// Rules 302.6 / 602.5a: "You may activate abilities of creatures you
/// control as though those creatures had haste": the land creature's {T}
/// ability works the turn it's played, but it still can't attack.
#[test]
fn activating_as_though_creatures_had_haste() {
    let mentor = CardDefinition::enchantment(OracleId::new("test-mentor"), "Test Mentor", "{1}")
        .with_ability(Ability::Static(StaticAbility::ActivateAsThoughHaste {
            filter: ObjectFilter::creature(),
        }));
    let s = Scenario::new()
        .permanent(P0, mentor)
        .hand(P0, &[DRYAD_ARBOR])
        .build();
    let s = play_land(&s, P0, &DRYAD_ARBOR);
    let arbor = s.find_on_battlefield(P0, &DRYAD_ARBOR).unwrap();
    let tapped = activate(&s, P0, arbor, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.total(), 1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: arbor,
                    target: AttackTarget::Player(P1),
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "it can't attack"
    );
}

// ----- 305: lands -------------------------------------------------------------------

/// Rule 305.4: putting a land onto the battlefield with an effect isn't
/// playing a land, so the land play is still available afterwards.
#[test]
fn putting_a_land_onto_the_battlefield_is_not_a_land_play() {
    let s = Scenario::new()
        .battlefield(P0, &[EVOLVING_WILDS])
        .library(P0, &[FOREST])
        .hand(P0, &[PLAINS])
        .build();
    let wilds = s.find_on_battlefield(P0, &EVOLVING_WILDS).unwrap();
    let forest = s.player(P0).library[0];
    let s = resolve_top(&activate(&s, P0, wilds, 0, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(s.lands_played_this_turn(P0), 0);
    let s = play_land(&s, P0, &PLAINS);
    assert_eq!(s.lands_played_this_turn(P0), 1);
}

/// Rule 305.2b: no land can be played, from anywhere, once the turn's land
/// plays are used up.
#[test]
fn no_land_can_be_played_beyond_the_limit() {
    let s = Scenario::new().hand(P0, &[PLAINS, DRYAD_ARBOR]).build();
    let s = play_land(&s, P0, &PLAINS);
    let arbor = s.find_in_hand(P0, &DRYAD_ARBOR).unwrap();
    assert_eq!(
        apply(
            &s,
            GameAction::play_land(P0, arbor).build(),
            &ApplyFlags::NONE
        ),
        Err(InvalidAction::LandLimitReached)
    );
}

fn land_rule(st: StaticAbility) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-land-rule"), "Land Rule", "{0}")
        .with_ability(Ability::Static(st))
}

/// Rules 305.1 / 101.2: "you can't play lands" stops its controller, not
/// the opponent.
#[test]
fn you_cant_play_lands() {
    let s = Scenario::new()
        .permanent(P0, land_rule(StaticAbility::cant_play_lands(Who::You)))
        .hand(P0, &[PLAINS])
        .hand(P1, &[FOREST])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let plains = s.find_in_hand(P0, &PLAINS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, plains).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let s = play_land(&s, P1, &FOREST);
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

/// Rules 305.1 / 101.2 / 113.1b: "target player can't play lands this turn"
/// given to a player by a resolved spell stops that player, until the turn
/// ends.
#[test]
fn rule_305_1_a_player_given_cant_play_lands() {
    let ban = CardDefinition::instant(OracleId::new("test-land-ban"), "Land Ban", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::player_gets(
            PlayerRef::Target(0),
            StaticAbility::cant_play_lands(Who::You),
        ),
    );
    let s = Scenario::new()
        .card_in_hand(P0, ban)
        .hand(P0, &[PLAINS, FOREST])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Land Ban").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P0)], Payment::default()).unwrap(),
    );
    let plains = s.find_in_hand(P0, &PLAINS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, plains).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // Its next turn, it may.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let s = play_land(&s, P0, &PLAINS);
    assert!(s.find_on_battlefield(P0, &PLAINS).is_some());
}

/// Rules 305.1 / 101.2 / 201.4: "lands with the chosen name can't be
/// played" stops only lands of that name, for every player it's given to,
/// the name fixed as the effect begins (608.2h).
#[test]
fn rule_305_1_lands_with_the_chosen_name_cant_be_played() {
    let ban = CardDefinition::sorcery(OracleId::new("test-name-ban"), "Name Ban", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCardName(EnterChoiceKind::CardName),
            Effect::UntilYourNextTurn(Box::new(Effect::player_gets(
                PlayerRef::EachPlayer,
                StaticAbility::cant_play_lands_matching(
                    Who::You,
                    ObjectFilter::in_zone(FilterZone::Any).chosen_name(),
                ),
            ))),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, ban)
        .hand(P0, &[PLAINS, FOREST])
        .build();
    let card = s.find_in_hand_named(P0, "Name Ban").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let s = apply(
        &s,
        GameAction::ChooseName {
            player: P0,
            name: "Plains".into(),
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    let plains = s.find_in_hand(P0, &PLAINS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, plains).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = play_land(&s, P0, &FOREST);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Rules 305.2 / 305.2a: "each player may play an additional land on each
/// of their turns" counts for its controller's opponent too.
#[test]
fn each_player_may_play_an_additional_land() {
    let s = Scenario::new()
        .active_player(P1)
        .permanent(
            P0,
            land_rule(StaticAbility::PlayersPlayAdditionalLand { who: Who::Any }),
        )
        .hand(P1, &[PLAINS, FOREST, ISLAND])
        .build();
    assert_eq!(s.lands_allowed_per_turn(P1), 2);
    assert_eq!(s.lands_allowed_per_turn(P0), 2);
    let s = play_land(&s, P1, &PLAINS);
    let s = play_land(&s, P1, &FOREST);
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    assert_eq!(
        apply(
            &s,
            GameAction::play_land(P1, island).build(),
            &ApplyFlags::NONE
        ),
        Err(InvalidAction::LandLimitReached)
    );
}

/// Rule 305.2: "you may play any number of lands on each of your turns":
/// no limit for its controller, the usual one for the other player.
#[test]
fn any_number_of_lands() {
    let s = Scenario::new()
        .permanent(P0, land_rule(StaticAbility::AnyNumberOfLands))
        .hand(P0, &[PLAINS, FOREST, ISLAND])
        .build();
    let s = play_land(&s, P0, &PLAINS);
    let s = play_land(&s, P0, &FOREST);
    let s = play_land(&s, P0, &ISLAND);
    assert_eq!(s.lands_played_this_turn(P0), 3);
    assert_eq!(s.lands_allowed_per_turn(P1), 1);
}

/// Rule 305.7: "enchanted land is an Island" replaces the land's land types
/// and its rules-text abilities with the Island mana ability. Evolving Wilds
/// can no longer be sacrificed to search; it taps for {U}.
#[test]
fn setting_a_basic_land_type_replaces_the_lands_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[EVOLVING_WILDS])
        .attached(P1, &SPREADING_SEAS, P0, &EVOLVING_WILDS)
        .library(P0, &[FOREST])
        .build();
    let wilds = s.find_on_battlefield(P0, &EVOLVING_WILDS).unwrap();
    let chars = s.characteristics(wilds).unwrap();
    assert_eq!(chars.subtypes, vec!["Island".to_string()]);
    assert_eq!(chars.abilities.len(), 1, "{:?}", chars.abilities);
    let s = activate(&s, P0, wilds, 0, vec![], Payment::from_pool()).unwrap();
    assert!(s.stack.is_empty(), "a mana ability, not the search");
    assert!(s.object(wilds).is_some(), "not sacrificed");
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Rule 305.7: only the land types change; Dryad Arbor under Spreading Seas
/// is still a Dryad creature, but an Island instead of a Forest.
#[test]
fn setting_a_land_type_keeps_creature_types() {
    let s = Scenario::new()
        .battlefield(P0, &[DRYAD_ARBOR])
        .attached(P1, &SPREADING_SEAS, P0, &DRYAD_ARBOR)
        .build();
    let arbor = s.find_on_battlefield(P0, &DRYAD_ARBOR).unwrap();
    let chars = s.characteristics(arbor).unwrap();
    assert!(chars.is_creature());
    assert_eq!(
        chars.subtypes,
        vec!["Dryad".to_string(), "Island".to_string()]
    );
}

// ----- 303: Auras ---------------------------------------------------------------------

/// Rule 303.4f: an Aura returned to the battlefield by Replenish isn't cast
/// and targets nothing; as it enters, its controller chooses what it
/// enchants among the legal objects.
#[test]
fn an_aura_put_onto_the_battlefield_has_its_object_chosen() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 4])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .graveyard(P0, &[PACIFISM])
        .hand(P0, &[REPLENISH])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &REPLENISH, vec![], Payment::tap(&plains)));
    let pacifism = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    match &s.pending {
        Some(Decision::ChooseEnchanted {
            player,
            object,
            candidates,
            ..
        }) => {
            assert_eq!(*player, P0);
            assert_eq!(*object, pacifism);
            assert_eq!(candidates.len(), 2);
        }
        other => panic!("expected a choice of what to enchant, got {other:?}"),
    }
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![plains[0]],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![lions]);
    assert_eq!(s.object(pacifism).unwrap().attached_to, Some(lions));
    assert!(s.cant_attack(lions));
    assert!(!s.cant_attack(bear));
    assert_eq!(s.priority, Some(P0));
}

/// Rule 303.4g (with 303.4f): an Aura with nothing it could enchant stays
/// in the graveyard, while the other enchantments return.
#[test]
fn an_aura_with_nothing_to_enchant_stays_where_it_was() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 4])
        .graveyard(P0, &[PACIFISM, CONCORDANT_CROSSROADS])
        .hand(P0, &[REPLENISH])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(&s, P0, &REPLENISH, vec![], Payment::tap(&plains)));
    assert!(s.find_on_battlefield(P0, &CONCORDANT_CROSSROADS).is_some());
    assert!(s.find_in_graveyard(P0, &PACIFISM).is_some());
    assert_eq!(s.pending, None);
}

/// Rule 303.4f: with one legal object there is nothing to choose.
#[test]
fn an_aura_with_one_legal_object_enchants_it() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 4])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[PACIFISM])
        .hand(P0, &[REPLENISH])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &REPLENISH, vec![], Payment::tap(&plains)));
    assert_eq!(s.pending, None);
    let pacifism = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    assert_eq!(s.object(pacifism).unwrap().attached_to, Some(bear));
}

/// Rule 303.4f: the Aura is attached as it enters, so its "when this Aura
/// enters" trigger comes after the choice, and its static ability applies
/// to the chosen land.
#[test]
fn an_auras_enters_trigger_follows_the_choice_of_what_it_enchants() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 4])
        .graveyard(P0, &[SPREADING_SEAS])
        .library(P0, &[FOREST])
        .hand(P0, &[REPLENISH])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(&s, P0, &REPLENISH, vec![], Payment::tap(&plains)));
    assert!(matches!(
        s.pending,
        Some(Decision::ChooseEnchanted { ref candidates, .. }) if candidates.len() == 4
    ));
    assert!(s.stack.is_empty(), "no trigger before it has entered");
    let s = choose(&s, P0, vec![plains[0]]);
    let seas = s.find_on_battlefield(P0, &SPREADING_SEAS).unwrap();
    assert_eq!(s.object(seas).unwrap().attached_to, Some(plains[0]));
    assert_eq!(
        s.characteristics(plains[0]).unwrap().subtypes,
        vec!["Island".to_string()]
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}

// ----- 301 / 303: who controls an Aura or Equipment ----------------------------------

/// Rules 301.5c / 704.5n: an Equipment that becomes a creature (Iron Man
/// Armor's {2}) can't equip a creature, so it becomes unattached and stays
/// on the battlefield.
#[test]
fn an_equipment_that_becomes_a_creature_becomes_unattached() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &IRON_MAN_ARMOR, P0, &BEAR_CUB)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let armor = s.find_on_battlefield(P0, &IRON_MAN_ARMOR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(4));
    let i = ability_index(&s, armor, "{2}: If this Equipment");
    let s = resolve_top(&activate(&s, P0, armor, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.is_creature(armor));
    assert_eq!(s.object(armor).unwrap().attached_to, None);
    assert_eq!(s.power(bear), Some(2));
}

/// Rules 301.5d / 303.4e: an Equipment's controller is separate from the
/// equipped creature's. Stealing the creature with Confiscate doesn't take
/// the Equipment; only its controller can activate its equip ability.
#[test]
fn stealing_an_equipped_creature_leaves_the_equipment_with_its_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 6])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS, FOREST, FOREST])
        .attached(P1, &BASILISK_COLLAR, P1, &BEAR_CUB)
        .hand(P0, &[CONFISCATE])
        .library(P1, &[PLAINS])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let collar = s.find_on_battlefield(P1, &BASILISK_COLLAR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONFISCATE,
        vec![Target::Object(bear)],
        Payment::tap(&islands),
    ));
    assert_eq!(s.object(bear).unwrap().controller, P0);
    assert_eq!(s.object(collar).unwrap().controller, P1);
    assert_eq!(s.object(collar).unwrap().attached_to, Some(bear));
    assert!(s.has_keyword(bear, Keyword::Lifelink), "still equipped");
    // It's P0's turn; only P1 could equip the Collar (and at sorcery speed,
    // on P1's turn), so P0 can't use it.
    assert!(matches!(
        activate(
            &s,
            P0,
            collar,
            0,
            vec![Target::Object(bear)],
            Payment::from_pool()
        ),
        Err(InvalidAction::NotController { .. })
    ));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let s = resolve_top(
        &activate(
            &s,
            P1,
            collar,
            0,
            vec![Target::Object(lions)],
            Payment::tap(&forests),
        )
        .unwrap(),
    );
    assert_eq!(s.object(collar).unwrap().attached_to, Some(lions));
}

// ----- 208 / 301: Baird and Danitha --------------------------------------------------

/// Rule 208.4b: Baird checks for a creature whose power is greater than its
/// base power; a +1/+1 counter does that, a base-P/T-setting effect alone
/// doesn't.
#[test]
fn baird_sees_power_above_base_power() {
    let end_step =
        |s: GameState| advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let without = end_step(
        Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[BAIRD_ARGIVIAN_RECRUITER, BEAR_CUB])
            .attached(P0, &WITNESS_PROTECTION, P0, &BEAR_CUB)
            .build(),
    );
    assert!(without.stack.is_empty(), "base 1/1 and power 1: no trigger");
    let with = end_step(
        Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[BAIRD_ARGIVIAN_RECRUITER, BEAR_CUB])
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
            .build(),
    );
    let bear = with.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(with.base_power(bear), Some(2));
    assert_eq!(with.power(bear), Some(3));
    let s = resolve_top(&with);
    assert!(s.permanents().any(|o| o.card.name == "Soldier Token"));
}

/// Danitha puts an Equipment from the graveyard onto the battlefield
/// attached to her.
#[test]
fn danitha_puts_an_equipment_onto_the_battlefield_attached_to_her() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 5])
        .graveyard(P0, &[BASILISK_COLLAR])
        .hand(P0, &[DANITHA_BENALIAS_HOPE])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DANITHA_BENALIAS_HOPE,
        vec![],
        Payment::tap(&plains),
    ));
    let s = resolve_top(&s);
    let collar = s.find_in_graveyard(P0, &BASILISK_COLLAR).unwrap();
    let s = choose(&s, P0, vec![collar]);
    let danitha = s.find_on_battlefield(P0, &DANITHA_BENALIAS_HOPE).unwrap();
    let collar = s.find_on_battlefield(P0, &BASILISK_COLLAR).unwrap();
    assert_eq!(s.object(collar).unwrap().attached_to, Some(danitha));
    assert!(s.has_keyword(danitha, Keyword::Deathtouch));
}

/// Rules 301.5e / 303.4i: if Danitha is gone when her ability resolves, an
/// Equipment still enters, unattached, but an Aura (which would have to
/// enchant her) stays where it is.
#[test]
fn with_danitha_gone_equipment_enters_unattached_and_auras_stay() {
    let setup = || {
        let s = Scenario::new()
            .battlefield(P0, &[PLAINS; 5])
            .battlefield(P0, &[SWAMP; 4])
            .graveyard(P0, &[BASILISK_COLLAR])
            .hand(P0, &[DANITHA_BENALIAS_HOPE, PACIFISM, BAKE_INTO_A_PIE])
            .build();
        let plains = s.find_all_on_battlefield(P0, &PLAINS);
        let swamps = s.find_all_on_battlefield(P0, &SWAMP);
        let s = resolve_top(&cast(
            &s,
            P0,
            &DANITHA_BENALIAS_HOPE,
            vec![],
            Payment::tap(&plains),
        ));
        let danitha = s.find_on_battlefield(P0, &DANITHA_BENALIAS_HOPE).unwrap();
        // In response to her trigger, she is destroyed.
        let s = cast(
            &s,
            P0,
            &BAKE_INTO_A_PIE,
            vec![Target::Object(danitha)],
            Payment::tap(&swamps),
        );
        let s = resolve_top(&s);
        assert!(s.find_in_graveyard(P0, &DANITHA_BENALIAS_HOPE).is_some());
        resolve_top(&s)
    };
    let s = setup();
    let collar = s.find_in_graveyard(P0, &BASILISK_COLLAR).unwrap();
    let s = choose(&s, P0, vec![collar]);
    let collar = s.find_on_battlefield(P0, &BASILISK_COLLAR).unwrap();
    assert_eq!(s.object(collar).unwrap().attached_to, None);

    let s = setup();
    let pacifism = s.find_in_hand(P0, &PACIFISM).unwrap();
    let s = choose(&s, P0, vec![pacifism]);
    assert!(s.find_in_hand(P0, &PACIFISM).is_some());
    assert!(s.find_on_battlefield(P0, &PACIFISM).is_none());
}

// ----- 307: sorcery timing ------------------------------------------------------------

/// Rule 307.5a: Parapet may be cast as though it had flash; cast on the
/// opponent's turn (when a sorcery couldn't have been), it's sacrificed at
/// the beginning of the next cleanup step.
#[test]
fn parapet_cast_at_instant_speed_is_sacrificed_at_cleanup() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PLAINS, PLAINS, BEAR_CUB])
        .hand(P0, &[PARAPET])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // P1 passes priority in their main phase; P0 responds with Parapet.
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(&s, P0, &PARAPET, vec![], Payment::tap(&plains)));
    let parapet = s.find_on_battlefield(P0, &PARAPET).unwrap();
    assert_eq!(s.toughness(bear), Some(3));
    // Rule 603.7g: a delayed trigger, from Parapet (the permanent it
    // became), controlled by the player who cast it.
    assert_eq!(s.delayed_triggers.len(), 1);
    assert_eq!(s.delayed_triggers[0].controller, P0);
    assert_eq!(s.delayed_triggers[0].source, parapet);
    let s = advance_until(&s, |s| s.turn.active_player == P0 && s.priority.is_some());
    assert!(s.find_on_battlefield(P0, &PARAPET).is_none());
    assert!(s.find_in_graveyard(P0, &PARAPET).is_some());
}

/// Rule 307.5a: cast in its controller's main phase with an empty stack, a
/// sorcery could have been cast, so Parapet stays.
#[test]
fn parapet_cast_at_sorcery_speed_stays() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS])
        .hand(P0, &[PARAPET])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(&s, P0, &PARAPET, vec![], Payment::tap(&plains)));
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert!(s.find_on_battlefield(P0, &PARAPET).is_some());
}

/// Rules 300.2b / 308.1: a kindred card is cast and resolves by the rules
/// for its other card type (Tarfire: an instant, so on an opponent's turn);
/// 308.2: its subtypes are creature types.
#[test]
fn kindred_instant_tarfire() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::Upkeep)
        .hand(P0, &[TARFIRE])
        .battlefield(P0, &[MOUNTAIN])
        .build();
    let s = act_pass(&s, P1);
    let tarfire = s.find_in_hand(P0, &TARFIRE).unwrap();
    let c = s.characteristics(tarfire).unwrap();
    assert!(c.has_type(CardType::Kindred) && c.has_type(CardType::Instant));
    assert_eq!(c.subtypes, vec!["Goblin".to_string()]);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TARFIRE,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P0, &TARFIRE).is_some());
}

fn act_pass(s: &GameState, p: PlayerId) -> GameState {
    apply(s, GameAction::pass(p), &ApplyFlags::NONE).unwrap()
}

/// Rules 301.7a-b / 208.3a: a Vehicle has its printed power and toughness
/// only while it's a creature; a +1/+1 counter put on it before then
/// applies once it becomes one.
#[test]
fn vehicle_power_and_toughness_only_as_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[CULTIVATORS_CARAVAN, SIEGE_WURM])
        .counters(P0, &CULTIVATORS_CARAVAN, CounterKind::PlusOnePlusOne, 1)
        .build();
    let caravan = s.find_on_battlefield(P0, &CULTIVATORS_CARAVAN).unwrap();
    let wurm = s.find_on_battlefield(P0, &SIEGE_WURM).unwrap();
    assert_eq!(s.power(caravan), None);
    let crew = s
        .abilities_of(caravan)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.text.as_deref() == Some("Crew 3")))
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            caravan,
            crew,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![wurm])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.power(caravan), Some(6));
    assert_eq!(s.toughness(caravan), Some(6));
}

/// Rules 611.2c / 613.4c / 208.3a: "target creature or Vehicle gets +2/+2
/// until end of turn" on a Vehicle that isn't a creature still creates the
/// effect; it applies to the Vehicle once it becomes a creature.
#[test]
fn a_pump_on_a_noncreature_vehicle_applies_once_it_is_crewed() {
    let boost = CardDefinition::instant(OracleId::new("test-boost"), "Test Boost", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::pump(0, 2, 2),
    );
    let s = Scenario::new()
        .battlefield(P0, &[CULTIVATORS_CARAVAN, SIEGE_WURM])
        .card_in_hand(P0, boost)
        .build();
    let caravan = s.find_on_battlefield(P0, &CULTIVATORS_CARAVAN).unwrap();
    let wurm = s.find_on_battlefield(P0, &SIEGE_WURM).unwrap();
    let boost = s.find_in_hand_named(P0, "Test Boost").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            boost,
            vec![Target::Object(caravan)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(caravan), None);
    let crew = s
        .abilities_of(caravan)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.text.as_deref() == Some("Crew 3")))
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            caravan,
            crew,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![wurm])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!((s.power(caravan), s.toughness(caravan)), (Some(7), Some(7)));
}

/// Rule 110.4: "permanent types among cards in your graveyard" (Matzalantli,
/// the Great Door) counts artifact, battle, creature, enchantment, land and
/// planeswalker only: an instant or sorcery adds none, a land creature two.
#[test]
fn permanent_types_among_cards() {
    let count = |cards: &[OracleId]| {
        let s = Scenario::new().graveyard(P0, cards).build();
        s.evaluate_amount(
            &Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::card_in_graveyard().you_control()),
                what: Aggregate::DistinctPermanentTypes,
            },
            P0,
            None,
        )
    };
    assert_eq!(count(&[SHOCK, MURDER]), 0);
    assert_eq!(count(&[DRYAD_ARBOR, SHOCK]), 2);
    assert_eq!(count(&[DRYAD_ARBOR, BEAR_CUB, FOREST]), 2);
}

/// Rule 205.3j: "planeswalker types among planeswalkers you control"
/// (Tam, the Possibility) counts only planeswalker types: a Gideon that is
/// also a Human Soldier creature adds one, and a second Gideon none.
#[test]
fn planeswalker_types_among_planeswalkers() {
    let walker = |id: &str, name: &str, kind: &str| {
        CardDefinition::planeswalker(OracleId::new(id), name, "{0}", kind, 4)
    };
    let gideon = walker("test-gideon", "Test Gideon", "Gideon")
        .also_type(CardType::Creature)
        .with_subtypes(&["Gideon", "Human", "Soldier"]);
    let s = Scenario::new()
        .permanent(P0, gideon)
        .permanent(P0, walker("test-gideon-2", "Test Gideon Two", "Gideon"))
        .build();
    let count = |s: &GameState| {
        s.evaluate_amount(
            &Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Planeswalker)
                        .you_control(),
                ),
                what: Aggregate::DistinctSubtypes(CardType::Planeswalker),
            },
            P0,
            None,
        )
    };
    assert_eq!(count(&s), 1);
    let s = Scenario::new()
        .permanent(P0, walker("test-gideon", "Test Gideon", "Gideon"))
        .permanent(P0, walker("test-jace", "Test Jace", "Jace"))
        .build();
    assert_eq!(count(&s), 2);
}

/// Rules 205.3m / 702.73a: an object that is every creature type
/// (changeling, Taurean Mauler) adds every creature type to "creature types
/// among creatures you control", not only its printed ones; a Bear beside it
/// adds nothing more. "Non-Borg" leaves it out: it is a Borg too.
#[test]
fn creature_types_among_creatures_count_every_type_of_a_changeling() {
    let count = |s: &GameState, filter: ObjectFilter| {
        s.evaluate_amount(
            &Amount::Aggregate {
                over: Objects::Matching(filter),
                what: Aggregate::DistinctSubtypes(CardType::Creature),
            },
            P0,
            None,
        )
    };
    let every = mtg_engine::subtypes::CREATURE_TYPES.len() as i32;
    let s = Scenario::new()
        .battlefield(P0, &[TAUREAN_MAULER, GRIZZLY_BEARS])
        .build();
    let yours = || ObjectFilter::creature().you_control();
    assert_eq!(count(&s, yours()), every);
    assert_eq!(count(&s, yours().not_subtype("Borg")), 1);
    let s = Scenario::new().battlefield(P0, &[GRIZZLY_BEARS]).build();
    assert_eq!(count(&s, yours()), 1);
}

/// Rules 205.2a / 608.2d: "exile any number of cards from your graveyard
/// with three or more card types among them": each type counts once, an
/// artifact creature has two.
#[test]
fn cards_chosen_together_with_card_types_among_them() {
    let spell = CardDefinition::sorcery(OracleId::new("test-sift"), "Test Sift", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::card_in_graveyard().you_own(),
                count: Amount::Fixed(i32::MAX),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![Together::CardTypesAtLeast(3)],
            }
            .named("chosen"),
            Effect::exile(Objects::named("chosen")),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .graveyard(P0, &[ORNITHOPTER, BEAR_CUB, SOL_RING, FOREST, DRYAD_ARBOR])
        .build();
    let card = s.find_in_hand_named(P0, "Test Sift").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let words = queries::pending_description(&s).unwrap().text;
    assert!(
        words.contains("with 3 or more card types among them"),
        "{words}"
    );
    assert_state_readable("card types among them", &s);
    let find = |id| s.find_in_graveyard(P0, id).unwrap();
    let [thopter, bear, ring, forest, arbor] =
        [&ORNITHOPTER, &BEAR_CUB, &SOL_RING, &FOREST, &DRYAD_ARBOR].map(find);
    let exiling = |objects: &[ObjectId]| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: objects.to_vec(),
            },
            &ApplyFlags::NONE,
        )
    };
    for few in [
        vec![],
        vec![thopter, bear, ring],
        vec![forest, arbor],
        vec![ring, bear],
    ] {
        assert!(exiling(&few).is_err(), "{few:?}");
    }
    assert_eq!(exiling(&[thopter, forest]).unwrap().exile.len(), 2);
    assert_eq!(exiling(&[ring, arbor, bear]).unwrap().exile.len(), 3);
}
