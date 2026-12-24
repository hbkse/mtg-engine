//! Roles (rule 303.7) and tokens created attached to an object: "create a
//! [Role] token attached to [object]" names what the Aura enchants
//! (303.4f), creates nothing for an object it can't legally enchant
//! (303.4i), and a player keeps only their newest Role on a permanent, a
//! state-based action (303.7a / 704.5z).

use crate::cards::ids::*;
use crate::cards::{self, token_ids};
use crate::common::*;
use mtg_engine::*;

fn role(id: &OracleId) -> CardDefinition {
    cards::token(id).expect("a Role token")
}

/// "{0} sorcery: Create a [Role] token attached to target creature."
fn role_spell(name: &str, id: &OracleId) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::creature())],
        Effect::create_tokens(role(id), 1).attached_to(Objects::Target(0)),
    )
}

fn cast_named(s: &GameState, p: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand_named(p, name).unwrap();
    resolve_top(&cast_from(s, p, card, targets, Payment::from_pool()).unwrap())
}

fn roles_on(s: &GameState, host: ObjectId) -> Vec<(String, PlayerId)> {
    s.battlefield
        .iter()
        .filter_map(|id| s.object(*id))
        .filter(|o| o.attached_to == Some(host))
        .map(|o| (o.card.name.clone(), o.controller))
        .collect()
}

#[test]
fn a_role_token_enters_attached_to_the_object_the_effect_names() {
    // Rules 303.4f / 111.10k: nobody chooses what it enchants; it's the
    // caster's Role even on an opponent's creature.
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, role_spell("Monstrify", &token_ids::MONSTER))
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();

    let s = cast_named(&s, P0, "Monstrify", vec![Target::Object(bears)]);

    assert!(s.pending.is_none(), "no choice of what it enchants");
    assert_eq!(roles_on(&s, bears), vec![("Monster".to_string(), P0)]);
    let bears_now = s.characteristics(bears).unwrap();
    assert_eq!((bears_now.power, bears_now.toughness), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Trample));
    let monster = s.find_on_battlefield_named(P0, "Monster").unwrap();
    let card = s.characteristics(monster).unwrap();
    assert!(card.is_token && card.has_subtype("Role") && card.has_subtype("Aura"));
    assert!(card.colors.is_empty(), "rule 111.10: colorless");
}

#[test]
fn a_players_newer_role_on_a_permanent_replaces_their_older_one() {
    // Rules 303.7a / 704.5z: the Monster goes; the Cursed stays and sets
    // the base power and toughness to 1/1 (111.10j).
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, role_spell("Monstrify", &token_ids::MONSTER))
        .card_in_hand(P0, role_spell("Curse", &token_ids::CURSED))
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_named(&s, P0, "Monstrify", vec![Target::Object(bears)]);

    let s = cast_named(&s, P0, "Curse", vec![Target::Object(bears)]);

    assert_eq!(roles_on(&s, bears), vec![("Cursed".to_string(), P0)]);
    let bears_now = s.characteristics(bears).unwrap();
    assert_eq!((bears_now.power, bears_now.toughness), (Some(1), Some(1)));
    assert!(
        s.objects.values().all(|o| o.card.name != "Monster"),
        "rule 111.7: the token ceased to exist"
    );
}

#[test]
fn roles_controlled_by_different_players_stay_on_the_same_permanent() {
    // Rule 704.5z: only Roles controlled by the same player replace each
    // other. "Each opponent creates a Cursed Role token attached to target
    // creature": the opponent's Role.
    let gift = CardDefinition::sorcery(OracleId::new("test-gift"), "Gift", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::creature())],
        Effect::create_tokens_for(
            PlayerRef::EachOpponent,
            role(&token_ids::CURSED),
            Amount::Fixed(1),
        )
        .attached_to(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, role_spell("Monstrify", &token_ids::MONSTER))
        .card_in_hand(P0, gift)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_named(&s, P0, "Monstrify", vec![Target::Object(bears)]);

    let s = cast_named(&s, P0, "Gift", vec![Target::Object(bears)]);

    let mut roles = roles_on(&s, bears);
    roles.sort();
    assert_eq!(
        roles,
        vec![("Cursed".to_string(), P1), ("Monster".to_string(), P0)]
    );
    // Layer 7b sets 1/1, then 7c adds +1/+1.
    let bears_now = s.characteristics(bears).unwrap();
    assert_eq!((bears_now.power, bears_now.toughness), (Some(2), Some(2)));
}

#[test]
fn a_role_replaced_by_the_state_based_action_is_put_into_a_graveyard_from_the_battlefield() {
    // Rule 704.5z puts the Wicked Role into its owner's graveyard: its "when
    // this Aura is put into a graveyard from the battlefield" triggers
    // (111.10q).
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, role_spell("Wicked Ways", &token_ids::WICKED))
        .card_in_hand(P0, role_spell("Monstrify", &token_ids::MONSTER))
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_named(&s, P0, "Wicked Ways", vec![Target::Object(bears)]);
    let life = s.player(P1).life;

    let s = cast_named(&s, P0, "Monstrify", vec![Target::Object(bears)]);
    assert_eq!(roles_on(&s, bears), vec![("Monster".to_string(), P0)]);
    let s = resolve_top(&s);

    assert_eq!(s.player(P1).life, life - 1);
}

#[test]
fn roles_for_each_object_are_created_at_once_and_none_for_an_object_it_cant_enchant() {
    // "For each creature your opponents control, create a Cursed Role token
    // attached to that creature" (one effect, 111.1); rule 303.4i: a token
    // attached to something it can't legally enchant isn't created.
    let spell = CardDefinition::sorcery(OracleId::new("test-antics"), "Antics", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(role(&token_ids::CURSED), 1)
                .attached_to(Objects::Matching(
                    ObjectFilter::permanent().opponent_controls(),
                ))
                .named("created"),
            // How many were created: "LastMoved" is the tokens.
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Aggregate {
                    over: Objects::named("created"),
                    what: Aggregate::Count,
                },
            },
        ]),
    );
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS, SOL_RING])
        .card_in_hand(P0, spell)
        .build();
    let life = s.player(P0).life;

    let s = cast_named(&s, P0, "Antics", vec![]);

    let bears = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    for b in &bears {
        assert_eq!(roles_on(&s, *b), vec![("Cursed".to_string(), P0)]);
    }
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    assert!(roles_on(&s, ring).is_empty());
    assert_eq!(
        s.objects
            .values()
            .filter(|o| o.card.name == "Cursed")
            .count(),
        2,
        "no token for the artifact (303.4i)"
    );
    assert_eq!(s.player(P0).life, life + 2);
}

#[test]
fn a_role_isnt_created_on_a_creature_with_protection_from_enchantments() {
    // Rules 303.4i / 702.16c: it can't legally enchant that creature (the
    // sorcery can still target it).
    let warded = CardDefinition::creature(
        OracleId::new("test-warded"),
        "Warded",
        "{0}",
        &["Bear"],
        2,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Enchantment),
    ));
    let s = Scenario::new()
        .permanent(P1, warded)
        .card_in_hand(P0, role_spell("Monstrify", &token_ids::MONSTER))
        .build();
    let target = s.find_on_battlefield_named(P1, "Warded").unwrap();

    let s = cast_named(&s, P0, "Monstrify", vec![Target::Object(target)]);

    assert!(s.objects.values().all(|o| o.card.name != "Monster"));
    let card = s.characteristics(target).unwrap();
    assert_eq!((card.power, card.toughness), (Some(2), Some(2)));
}

/// Rules 303.4f / 303.4g: an Aura token created without the effect saying
/// what it enchants is attached to what its controller chooses as it
/// enters; with nothing it could enchant, it isn't created.
#[test]
fn an_aura_token_created_unattached_enchants_what_its_controller_chooses() {
    let spell = || {
        CardDefinition::sorcery(OracleId::new("test-loose"), "Loose Role", "{0}")
            .spell(vec![], Effect::create_tokens(role(&token_ids::MONSTER), 1))
    };
    let s = Scenario::new().card_in_hand(P0, spell()).build();
    let s = cast_named(&s, P0, "Loose Role", vec![]);
    assert!(s.pending.is_none());
    assert!(
        s.objects.values().all(|o| o.card.name != "Monster"),
        "rule 303.4g: no creature to enchant"
    );

    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, spell())
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_named(&s, P0, "Loose Role", vec![]);
    assert!(matches!(s.pending, Some(Decision::ChooseEnchanted { .. })));
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(roles_on(&s, bears), vec![("Monster".to_string(), P0)]);
}

/// "For each creature you control other than its host, create a token that's
/// a copy of [an Aura] attached to that creature" (rules 707.2, 303.4f): one
/// copy for each, created at once, so each sees the others enter (111.1,
/// 603.6a); none where the copy can't enchant (303.4i). Gone from the
/// battlefield, the Aura is copied as it last existed there (608.2h).
#[test]
fn copies_of_an_aura_enter_attached_to_each_object() {
    let training = CardDefinition::aura(
        OracleId::new("test-training"),
        "Training",
        "{0}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(1),
    }))
    .with_ability(Ability::triggered(
        Trigger::enters(ObjectFilter::permanent().subtype("Aura").other()),
        vec![],
        Effect::gain_life(1),
    ));
    let shares = |first: Effect, copied: Objects| {
        CardDefinition::sorcery(OracleId::new("test-share"), "Share", "{0}").spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Aura"),
            )],
            Effect::seq(vec![
                first.named("gone"),
                Effect::CreateTokenCopies {
                    of: copied,
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
                    tapped: false,
                    attached_to: None,
                }
                .attached_to(Objects::Matching(
                    ObjectFilter::creature()
                        .you_control()
                        .with(Predicate::Not(Box::new(Predicate::Name(
                            "Host".to_string(),
                        )))),
                )),
            ]),
        )
    };
    let bear = |id: &str, name: &str| {
        CardDefinition::creature(OracleId::new(id), name, "{1}{G}", &["Bear"], 2, 2)
    };
    let board = |share: CardDefinition| {
        let warded = bear("test-warded", "Warded").with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Enchantment),
        ));
        let s = Scenario::new()
            .permanent(P0, bear("test-host", "Host"))
            .permanent(P0, bear("test-one", "One"))
            .permanent(P0, bear("test-two", "Two"))
            .permanent(P0, warded)
            .card_in_hand(P0, training.clone())
            .card_in_hand(P0, share)
            .build();
        let host = s.find_on_battlefield_named(P0, "Host").unwrap();
        let s = cast_named(&s, P0, "Training", vec![Target::Object(host)]);
        let aura = s.find_on_battlefield_named(P0, "Training").unwrap();
        resolve_stack(&cast_named(&s, P0, "Share", vec![Target::Object(aura)]))
    };
    let size = |s: &GameState, name: &str| s.power(s.find_on_battlefield_named(P0, name).unwrap());

    let s = board(shares(Effect::seq(vec![]), Objects::Target(0)));
    for (name, power) in [("Host", 3), ("One", 3), ("Two", 3), ("Warded", 2)] {
        assert_eq!(size(&s, name), Some(power), "{name}");
    }
    // The Aura saw two enter, and each copy the other one.
    assert_eq!(s.player(P0).life, 24);

    let s = board(shares(
        Effect::sacrifice(Objects::Target(0)),
        Objects::named("gone"),
    ));
    for (name, power) in [("Host", 2), ("One", 3), ("Two", 3), ("Warded", 2)] {
        assert_eq!(size(&s, name), Some(power), "{name}, the Aura sacrificed");
    }
    assert_eq!(s.player(P0).life, 22, "the copies saw each other enter");
}
