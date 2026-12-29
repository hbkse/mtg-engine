//! Special actions (rule 116.2) that end an effect (116.2c) or let a player
//! ignore one (116.2d).

use crate::common::*;
use mtg_engine::*;

/// "{1}, {T}: This creature loses this ability and becomes an Aura
/// enchantment with enchant creature. Attach it to target creature. You may
/// pay {1} to end this effect." "Enchanted creature gets +1/+1."
fn licid() -> CardDefinition {
    let mut licid =
        CardDefinition::creature(OracleId::new("licid"), "Licid", "{1}", &["Licid"], 1, 1)
            .with_ability(Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{1}").unwrap()), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::become_aura_until_paid(ManaCost::parse("{1}").unwrap()),
            ))
            .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            }));
    licid.types.push(CardType::Artifact);
    licid
}

/// Rules 116.2c / 613.1d / 704.5p: a Licid stops being a creature (and an
/// artifact), keeps its id, and enchants; paying at any time, on a later
/// turn too, makes it a creature again, no longer attached.
#[test]
fn rule_116_2c_paying_ends_the_effect_that_made_a_creature_an_aura() {
    let s = Scenario::new()
        .permanent(P0, licid())
        .permanent(P1, licid())
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let id = s.find_on_battlefield_named(P0, "Licid").unwrap();
    let host = s.find_on_battlefield_named(P1, "Licid").unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            id,
            0,
            vec![Target::Object(host)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let c = s.characteristics(id).unwrap();
    assert_eq!(c.types, vec![CardType::Enchantment]);
    assert_eq!(c.subtypes, vec!["Aura".to_string()]);
    assert!(
        !c.abilities
            .iter()
            .any(|a| matches!(a, Ability::Activated(_)))
    );
    assert_eq!(s.object(id).unwrap().attached_to, Some(host));
    assert_eq!(s.power(host), Some(2));
    // It lasts past the turn, and so does the action, for its controller.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    let s = act(&s, GameAction::pass(P1));
    let s = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(&s);
    let offers = queries::special_actions(&s, P0);
    assert_eq!(offers.len(), 1);
    assert!(queries::special_actions(&s, P1).is_empty());
    let s = act(
        &s,
        GameAction::TakeSpecialAction {
            player: P0,
            index: offers[0].index,
            payment: Payment::from_pool(),
        },
    );
    assert!(s.stack.is_empty(), "it doesn't use the stack");
    let c = s.characteristics(id).unwrap();
    assert!(c.is_creature() && c.types.contains(&CardType::Artifact));
    assert_eq!(c.subtypes, vec!["Licid".to_string()]);
    assert!(
        c.abilities
            .iter()
            .any(|a| matches!(a, Ability::Activated(_)))
    );
    assert_eq!(s.object(id).unwrap().attached_to, None);
    assert_eq!(s.power(host), Some(1));
    assert!(queries::special_actions(&s, P0).is_empty());
}

/// Rule 303.4d: one that would enchant itself can't, and goes to the
/// graveyard as an Aura attached to nothing (704.5m).
#[test]
fn a_creature_made_an_aura_cant_enchant_itself() {
    let s = Scenario::new()
        .permanent(P0, licid())
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let id = s.find_on_battlefield_named(P0, "Licid").unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            id,
            0,
            vec![Target::Object(id)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(id).is_none());
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert!(s.special_actions.iter().all(|g| !g.live(&s)));
}

/// Rule 116.2d: the player an effect is about may pay its cost, not mana,
/// to ignore it until end of turn; both of its abilities, but only for that
/// player.
#[test]
fn rule_116_2d_ignoring_an_effect_for_a_sacrifice() {
    let ignorable = |restriction| {
        Ability::Static(StaticAbility::MayIgnore {
            ability: Box::new(StaticAbility::Restriction {
                filter: ObjectFilter::attached(),
                restriction,
            }),
            who: PlayerRef::ControllerOfAttached,
            costs: vec![Cost::SacrificeMatching(ObjectFilter::permanent())],
        })
    };
    let curse = CardDefinition::aura(
        OracleId::new("curse"),
        "Curse",
        "{1}",
        ObjectFilter::creature(),
    )
    .with_ability(ignorable(Restriction::CantBlock))
    .with_ability(ignorable(Restriction::CantAttack));
    let bear = CardDefinition::creature(OracleId::new("bear"), "Bear", "{1}", &["Bear"], 2, 2);
    let cast = CardDefinition::sorcery(OracleId::new("x"), "X", "{0}");
    let s = Scenario::new()
        .card_in_hand(P0, curse)
        .card_in_hand(P0, cast)
        .mana(P0, ManaType::Colorless, 1)
        .permanent(P1, bear.clone())
        .permanent(P1, bear)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let bears: Vec<_> = s.permanents_controlled_by(P1);
    let card = s.find_in_hand_named(P0, "Curse").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears[0])],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.cant_attack(bears[0]));
    assert!(queries::special_actions(&s, P0).is_empty());
    let s = act(&s, GameAction::pass(P0));
    let offers = queries::special_actions(&s, P1);
    assert_eq!(offers.len(), 1, "one effect");
    assert!(offers[0].cost.to_lowercase().contains("sacrifice"));
    // What it may sacrifice, for a client.
    assert_eq!(offers[0].costs.len(), 1);
    assert_eq!(offers[0].costs[0].candidates.len(), 2);
    assert!(offers[0].payable);
    let take = |payment| GameAction::TakeSpecialAction {
        player: P1,
        index: offers[0].index,
        payment,
    };
    assert!(apply(&s, take(Payment::default()), &ApplyFlags::default()).is_err());
    let s = act(
        &s,
        take(Payment {
            additional: vec![AdditionalCost::Sacrifice(bears[1])],
            ..Payment::default()
        }),
    );
    assert!(s.object(bears[1]).is_none());
    assert!(!s.cant_attack(bears[0]));
    assert!(queries::special_actions(&s, P1).is_empty());
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.cant_attack(bears[0]), "only until end of turn");
    assert_eq!(queries::special_actions(&s, P1).len(), 1);
}

/// Rule 113.10b: "loses this ability" is the ability that resolves, even
/// if the permanent already lost it: activated twice, the second one
/// doesn't take another of its abilities away. Each effect is ended on its
/// own (116.2c).
#[test]
fn rule_113_10b_this_ability_is_the_one_that_resolves() {
    let untap = CardDefinition::instant(OracleId::new("untap"), "Untap", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Untap(Objects::Target(0)),
    );
    let s = Scenario::new()
        .permanent(P0, licid())
        .permanent(P1, licid())
        .card_in_hand(P0, untap)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let id = s.find_on_battlefield_named(P0, "Licid").unwrap();
    let host = s.find_on_battlefield_named(P1, "Licid").unwrap();
    let go = |s: &GameState| {
        activate(
            s,
            P0,
            id,
            0,
            vec![Target::Object(host)],
            Payment::from_pool(),
        )
        .unwrap()
    };
    let s = go(&s);
    let card = s.player(P0).hand[0];
    let s = cast_from(&s, P0, card, vec![Target::Object(id)], Payment::from_pool()).unwrap();
    let s = resolve_stack(&go(&resolve_top(&s)));
    assert_eq!(s.object(id).unwrap().attached_to, Some(host));
    assert_eq!(s.power(host), Some(2), "it still has its other ability");
    let end = |s: &GameState| {
        let index = queries::special_actions(s, P0)[0].index;
        act(
            s,
            GameAction::TakeSpecialAction {
                player: P0,
                index,
                payment: Payment::from_pool(),
            },
        )
    };
    let s = end(&s);
    assert!(!s.is_creature(id) && s.object(id).unwrap().attached_to == Some(host));
    let s = end(&s);
    assert!(s.is_creature(id));
}

/// Rule 116.2c: there's no effect to end if the creature was gone as the
/// ability resolved, nor once the Aura left.
#[test]
fn rule_116_2c_nothing_to_end_without_the_permanent() {
    let kill = CardDefinition::instant(OracleId::new("kill"), "Kill", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .permanent(P0, licid())
        .permanent(P1, licid())
        .card_in_hand(P0, kill)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let id = s.find_on_battlefield_named(P0, "Licid").unwrap();
    let host = s.find_on_battlefield_named(P1, "Licid").unwrap();
    let kill = |s: &GameState| {
        let card = s.player(P0).hand[0];
        cast_from(s, P0, card, vec![Target::Object(id)], Payment::from_pool()).unwrap()
    };
    let s = activate(
        &s,
        P0,
        id,
        0,
        vec![Target::Object(host)],
        Payment::from_pool(),
    )
    .unwrap();
    let in_response = resolve_stack(&kill(&s));
    assert!(queries::special_actions(&in_response, P0).is_empty());
    let after = resolve_stack(&kill(&resolve_stack(&s)));
    assert!(after.object(id).is_none());
    assert!(queries::special_actions(&after, P0).is_empty());
}

/// Rule 116.2e: "You may discard this card any time you could cast an
/// instant": a special action only its owner may take, with priority, that
/// uses no stack and isn't an activated ability ("activated abilities can't
/// be activated" doesn't stop it).
#[test]
fn rule_116_2e_discarding_a_card_any_time() {
    let vultures = CardDefinition::creature(
        OracleId::new("test-vultures"),
        "Vultures",
        "{B}",
        &["Bird"],
        3,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::MayDiscardThis));
    let hush = CardDefinition::enchantment(OracleId::new("test-hush"), "Hush", "{0}").with_ability(
        Ability::Static(StaticAbility::cant_be_activated(ObjectFilter::in_zone(
            FilterZone::Any,
        ))),
    );
    let s = Scenario::new()
        .active_player(P1)
        .card_in_hand(P0, vultures.clone())
        .card_in_hand(P1, vultures)
        .permanent(P1, hush)
        .build();
    let discard = |s: &GameState, player| {
        let offered = queries::special_actions(s, player);
        assert_eq!(offered.len(), 1);
        let action = GameAction::TakeSpecialAction {
            player,
            index: offered[0].index,
            payment: Payment::default(),
        };
        apply(s, action, &ApplyFlags::NONE)
    };
    assert!(discard(&s, P0).is_err(), "without priority");
    let s = act(&s, GameAction::pass(P1));
    let s = discard(&s, P0).unwrap();
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.priority, Some(P0));
    assert!(queries::special_actions(&s, P0).is_empty());
}
