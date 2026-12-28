//! Tokens (rule 111): a token that has left the battlefield can't come
//! back (111.8) and ceases to exist (111.7). Cloudshift.

use crate::cards::ids::*;

use crate::cards::{self, token_ids};

use crate::common::*;

use mtg_engine::*;

#[test]
fn cloudshift_returns_a_card_as_a_new_object() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, BEAR_CUB])
        .hand(P0, &[CLOUDSHIFT])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = cast(
        &s,
        P0,
        &CLOUDSHIFT,
        vec![Target::Object(bear)],
        Payment::tap(&plains),
    );

    let s = resolve_top(&s);

    let back = s.find_on_battlefield(P0, &BEAR_CUB).expect("it came back");
    assert_ne!(back, bear, "rule 400.7: a new object");
    assert!(s.exile.is_empty());
}

#[test]
fn a_token_exiled_by_cloudshift_stays_in_exile_and_ceases_to_exist() {
    let token = CardDefinition::creature_token("Cat", &[Color::White], &["Cat"], 1, 1);
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS])
        .permanent(P0, token)
        .hand(P0, &[CLOUDSHIFT])
        .build();
    let cat = s.find_on_battlefield_named(P0, "Cat Token").unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = cast(
        &s,
        P0,
        &CLOUDSHIFT,
        vec![Target::Object(cat)],
        Payment::tap(&plains),
    );

    let s = resolve_top(&s);

    assert!(
        s.find_on_battlefield_named(P0, "Cat Token").is_none(),
        "rule 111.8: it can't come back onto the battlefield"
    );
    assert!(s.exile.is_empty(), "rule 111.7: it ceased to exist");
    assert!(s.objects.values().all(|o| o.card.name != "Cat Token"));
}

#[test]
fn create_name_a_legendary_token_makes_a_legendary_token_with_that_name() {
    // Rule 111.9: Rufus Shinra creates Darkstar.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RUFUS_SHINRA])
        .build();
    let rufus = s.find_on_battlefield(P0, &RUFUS_SHINRA).unwrap();
    let s = attack(&s, P0, &[rufus], P1);

    let s = resolve_top(&s);

    let darkstar = s
        .find_on_battlefield_named(P0, "Darkstar")
        .expect("created");
    let card = s.characteristics(darkstar).unwrap();
    assert!(card.is_legendary() && card.is_token);
    assert_eq!((card.power, card.toughness), (Some(2), Some(2)));
}

/// A token a card makes is the shared definition of that token, keyed by
/// Scryfall's token oracle id, and shows the printing from the maker's set's
/// token set (Rufus Shinra is Final Fantasy: tfin's Darkstar).
#[test]
fn a_created_token_has_its_token_identity_and_the_makers_token_printing() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RUFUS_SHINRA])
        .build();
    let rufus = s.find_on_battlefield(P0, &RUFUS_SHINRA).unwrap();
    let s = resolve_top(&attack(&s, P0, &[rufus], P1));

    let darkstar = s.find_on_battlefield_named(P0, "Darkstar").unwrap();
    let card = &s.object(darkstar).unwrap().card;
    assert_eq!(card.oracle_id, Some(token_ids::DARKSTAR));
    let printing = card.printing.as_ref().expect("tfin prints Darkstar");
    assert_eq!(
        (printing.set.as_str(), printing.collector_number.as_str()),
        ("tfin", "20")
    );
}

/// A token a rule makes (investigate, rule 701.16a) is the shared Clue,
/// with no printing of its own: clients show the token's default image.
#[test]
fn investigate_creates_the_clue_token() {
    // Rule 701.16a: the Clue, then the investigation's event.
    let Effect::Sequence(steps) = Effect::investigate() else {
        panic!("investigate is a sequence")
    };
    let Some(Effect::CreateTokens { token, .. }) = steps.first() else {
        panic!("investigate creates tokens")
    };
    assert_eq!(**token, cards::tokens::token(&token_ids::CLUE).unwrap());
    assert_eq!(token.printing, None);
}

#[test]
fn rufus_shinra_makes_no_second_darkstar() {
    let darkstar = cards::tokens::token(&token_ids::DARKSTAR).unwrap();
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RUFUS_SHINRA])
        .permanent(P0, darkstar)
        .build();
    let rufus = s.find_on_battlefield(P0, &RUFUS_SHINRA).unwrap();

    let s = attack(&s, P0, &[rufus], P1);

    assert!(s.stack.is_empty(), "the intervening if doesn't hold");
}

/// Rule 111.11: "Create a Tarmogoyf token" names no predefined token, so the
/// token has the Tarmogoyf card's characteristics (its */1+* ability
/// included).
#[test]
fn tarmogoyf_nest_creates_a_token_by_card_name() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .attached(P0, &TARMOGOYF_NEST, P0, &FOREST)
        .graveyard(P1, &[BEAR_CUB, LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let index = s
        .abilities_of(forest)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if !x.mana_ability))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, forest, index, vec![], Payment::from_pool()).unwrap());
    let goyf = s
        .permanents()
        .find(|o| o.card.name == "Tarmogoyf")
        .map(|o| o.id)
        .expect("a Tarmogoyf token");
    assert!(s.object(goyf).unwrap().card.is_token);
    assert_eq!(s.power(goyf), Some(3), "creature, instant, land");
    assert_eq!(s.toughness(goyf), Some(4));
}

/// Rule 604.3: the Avatar token's characteristic-defining ability sets its
/// power and toughness to its controller's life total.
#[test]
fn the_avatar_token_is_as_big_as_its_controllers_life_total() {
    let avatar = cards::tokens::token(&token_ids::AVATAR_X_X_WHITE).unwrap();
    let s = Scenario::new().life(P0, 13).permanent(P0, avatar).build();
    let avatar = s.find_on_battlefield_named(P0, "Avatar Token").unwrap();

    assert_eq!((s.power(avatar), s.toughness(avatar)), (Some(13), Some(13)));
}

/// Rule 604.3: the Treefolk Warrior token counts the Forests its
/// controller controls.
#[test]
fn the_treefolk_warrior_token_counts_its_controllers_forests() {
    let treefolk = cards::tokens::token(&token_ids::TREEFOLK_WARRIOR).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, PLAINS])
        .battlefield(P1, &[FOREST])
        .permanent(P0, treefolk)
        .build();
    let treefolk = s
        .find_on_battlefield_named(P0, "Treefolk Warrior Token")
        .unwrap();

    assert_eq!(
        (s.power(treefolk), s.toughness(treefolk)),
        (Some(2), Some(2))
    );
}

/// Rule 106.6: a Powerstone's mana pays for an artifact spell, never for a
/// nonartifact one.
#[test]
fn the_powerstone_tokens_mana_cant_cast_a_nonartifact_spell() {
    let powerstone = cards::tokens::token(&token_ids::POWERSTONE).unwrap();
    let s = Scenario::new()
        .permanent(P0, powerstone)
        .hand(P0, &[LIGHTNING_BOLT, SOL_RING])
        .build();
    let stone = s.find_on_battlefield_named(P0, "Powerstone Token").unwrap();

    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::tap(&[stone]),
        )
        .is_err()
    );
    let s = cast(&s, P0, &SOL_RING, vec![], Payment::tap(&[stone]));
    assert_eq!(s.stack.len(), 1);
}

/// Rule 305.6: the Forest Dryad land creature token taps for {G} as a
/// Forest, once it's no longer summoning sick (302.6).
#[test]
fn the_forest_dryad_token_taps_for_green() {
    let dryad = cards::tokens::token(&token_ids::FOREST_DRYAD).unwrap();
    let s = Scenario::new()
        .permanent(P0, dryad)
        .hand(P0, &[LLANOWAR_ELVES])
        .build();
    let dryad = s
        .find_on_battlefield_named(P0, "Forest Dryad Token")
        .unwrap();

    let s = cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::tap(&[dryad]));
    assert_eq!(s.stack.len(), 1);
}

/// The blue Spirit token gets a +1/+1 counter whenever its controller draws
/// a card.
#[test]
fn the_blue_spirit_token_grows_as_you_draw() {
    let spirit = cards::tokens::token(&token_ids::SPIRIT_2_2_BLUE).unwrap();
    let s = Scenario::new()
        .permanent(P0, spirit)
        .hand(P0, &[DIVINATION])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let spirit = s.find_on_battlefield_named(P0, "Spirit Token").unwrap();

    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 2, "one trigger per card drawn");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(4), Some(4)));
}

/// The 2/2 Ooze token's dies trigger makes two of the shared 1/1 Ooze
/// token.
#[test]
fn the_two_two_ooze_token_splits_into_two_one_one_oozes_when_it_dies() {
    let ooze = cards::tokens::token(&token_ids::OOZE_2_2_GREEN_WHEN_THIS_CREATURE_DIES).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .permanent(P1, ooze)
        .build();
    let ooze = s.find_on_battlefield_named(P1, "Ooze Token").unwrap();
    let mountain = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(ooze)],
        Payment::tap(&mountain),
    );

    let s = resolve_top(&resolve_top(&s));

    let oozes: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|&id| s.object(id).unwrap().card.oracle_id == Some(token_ids::OOZE_1_1_GREEN))
        .collect();
    assert_eq!(oozes.len(), 2);
    assert!(
        oozes
            .iter()
            .all(|&id| s.object(id).unwrap().controller == P1)
    );
}

/// The 2/2 Dragon token's "{R}: This creature gets +1/+0 until end of
/// turn."
#[test]
fn the_two_two_dragon_token_pumps_its_power_for_red() {
    let dragon = cards::tokens::token(&token_ids::DRAGON_2_2_RED).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .permanent(P0, dragon)
        .build();
    let dragon = s.find_on_battlefield_named(P0, "Dragon Token").unwrap();
    let mountain = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let index = ability_index(&s, dragon, "{R}:");
    let s = activate(&s, P0, dragon, index, vec![], Payment::tap(&mountain)).unwrap();

    let s = resolve_top(&s);

    assert_eq!((s.power(dragon), s.toughness(dragon)), (Some(3), Some(2)));
}

/// Rule 607.2c: "tokens created with this creature" (Tetravus): the tokens
/// an ability of it created are linked to it, for its ability that exiles
/// any number of them.
#[test]
fn tokens_created_with_this() {
    let tetravite = CardDefinition::creature_token("Tetravite", &[], &["Tetravite"], 1, 1);
    let tetravus =
        CardDefinition::creature(OracleId::new("test-tetravus"), "Tetravus", "{0}", &[], 1, 1)
            .with_ability(
                Ability::activated(
                    vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
                    vec![],
                    Effect::seq(vec![
                        Effect::create_tokens(tetravite.clone(), 2).named("created"),
                        Effect::Link(Objects::named("created")),
                    ]),
                )
                .with_text("{0}: Create two Tetravites."),
            )
            .with_ability(
                Ability::activated(
                    vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
                    vec![],
                    Effect::seq(vec![
                        Effect::ChooseObjects {
                            chooser: PlayerRef::Controller,
                            filter: ObjectFilter::permanent().token(true).linked_to_source(),
                            count: Amount::Fixed(i32::MAX),
                            add_to_chosen: false,
                            per_type: false,
                            up_to: true,
                            together: vec![],
                        }
                        .named("chosen"),
                        Effect::exile(Objects::named("chosen")).named("exiled"),
                        Effect::PutCounters {
                            on: Objects::This,
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::named("exiled"),
                        },
                    ]),
                )
                .with_text("{1}: Exile any number of tokens created with this creature."),
            );
    let s = Scenario::new()
        .permanent(P0, tetravus)
        .permanent(P0, tetravite)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let tetravus = s.find_on_battlefield_named(P0, "Tetravus").unwrap();
    let s = resolve_top(&activate(&s, P0, tetravus, 0, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, tetravus, 1, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2, "not the other Tetravite");
    let s = choose(&s, P0, candidates.clone());
    assert_eq!(
        s.object(tetravus)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

/// Rules 111.2 / 111.4: "target player creates an X/X Spirit": the player
/// who creates a token owns it and controls it as it enters, whoever
/// controls the effect; X is computed as the effect resolves.
#[test]
fn another_player_creates_sized_tokens() {
    let spirit = CardDefinition::creature_token("Spirit", &[Color::White], &["Spirit"], 0, 0);
    let gift = CardDefinition::sorcery(OracleId::new("test-sized-gift"), "Sized Gift", "{0}")
        .spell(
            vec![TargetSpec::player()],
            Effect::sized_tokens_for(
                PlayerRef::Target(0),
                spirit,
                Amount::Fixed(2),
                Amount::Fixed(3),
            ),
        );
    let s = Scenario::new().card_in_hand(P0, gift).build();
    let card = s.find_in_hand_named(P0, "Sized Gift").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    let spirits: Vec<_> = s
        .permanents()
        .filter(|o| o.card.is_token && o.card.name == "Spirit Token")
        .map(|o| (o.owner, o.controller, o.id))
        .collect();
    assert_eq!(spirits.len(), 2);
    for (owner, controller, id) in spirits {
        assert_eq!((owner, controller), (P1, P1));
        assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
    }
}

/// Rules 111.4 / 110.5b / 508.4: "create a tapped and attacking X/X
/// Dinosaur, where X is the greatest power among attacking creatures": the
/// size is computed as it resolves, the token enters tapped (it never
/// "becomes tapped") and is then put into combat attacking.
#[test]
fn a_tapped_and_attacking_sized_token() {
    let dinosaur = CardDefinition::creature_token("Dinosaur", &[Color::Green], &["Dinosaur"], 0, 0);
    let charge = CardDefinition::instant(OracleId::new("test-charge"), "Test Charge", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::sized_tokens(
                dinosaur,
                Amount::Fixed(1),
                Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::creature().attacking()),
                    what: Aggregate::GreatestPower,
                },
            )
            .tapped()
            .named("created"),
            Effect::PutIntoCombatAttacking(Objects::named("created")),
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .card_in_hand(P0, charge)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[angel], P1);
    let s = advance_until(&s, |s| s.priority == Some(P0));
    let charge = s.player(P0).hand[0];
    let s = resolve_top(&cast_from(&s, P0, charge, vec![], Payment::from_pool()).unwrap());
    let token = s
        .permanents()
        .find(|o| o.card.name == "Dinosaur Token")
        .expect("the Dinosaur token");
    assert!(token.tapped);
    assert!(token.attacking.is_some());
    assert_eq!(s.power(token.id), Some(4));
    let id = token.id;
    assert!(
        !s.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::Tapped { object, .. } if *object == id)),
        "it entered tapped"
    );
}

/// "Test Grime" {G} enchantment: "{0}: Create a green Ooze creature token
/// with 'This token's power and toughness are each equal to the number of
/// slime counters on Test Grime.'"
fn grime() -> CardDefinition {
    let slime = CounterKind::Named("slime".into());
    let on_creator = Amount::Quantity {
        of: Objects::Matching(ObjectFilter::permanent().created_this_token()),
        what: Quantity::Counters(slime),
    };
    let ooze = CardDefinition::creature_token("Ooze", &[Color::Green], &["Ooze"], 0, 0)
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: on_creator.clone(),
                toughness: on_creator,
            },
        ));
    CardDefinition::enchantment(OracleId::new("test-grime"), "Test Grime", "{G}").with_ability(
        Ability::activated(vec![], vec![], Effect::create_tokens(ooze, 1))
            .with_text("{0}: Create an Ooze."),
    )
}

/// Rules 111.1 / 604.3: a token remembers the object whose ability created
/// it ("the number of slime counters on Gutter Grime" is that Gutter Grime,
/// not another with the same name), and once that object has left the
/// battlefield it refers to nothing.
#[test]
fn rule_111_1_a_token_refers_to_the_object_that_created_it() {
    let slime = CounterKind::Named("slime".into());
    let s = Scenario::new()
        .permanent(P0, grime())
        .permanent(P0, grime())
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-shatter"), "Shatter", "{0}").spell(
                vec![TargetSpec::permanent()],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .build();
    let grimes: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Test Grime")
        .collect();
    let (a, b) = (grimes[0], grimes[1]);
    let mut s = s;
    s.object_mut(a).unwrap().counters.insert(slime.clone(), 2);
    s.object_mut(b).unwrap().counters.insert(slime, 5);
    let s = resolve_top(&activate(&s, P0, a, 0, vec![], Payment::default()).unwrap());
    let ooze = s.find_on_battlefield_named(P0, "Ooze Token").unwrap();
    assert_eq!(s.power(ooze), Some(2), "its creator's counters only");
    assert_eq!(s.toughness(ooze), Some(2));
    // Its creator leaves: 0/0, and it dies (704.5f).
    let shatter = s.find_in_hand_named(P0, "Shatter").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, shatter, vec![Target::Object(a)], Payment::default()).unwrap(),
    );
    assert!(s.find_on_battlefield_named(P0, "Ooze Token").is_none());
}

/// Rule 201.5a: a copy of a token whose ability names the object that
/// created it ("the number of slime counters on Test Grime") names the same
/// object, whatever created the copy.
#[test]
fn rule_201_5a_a_copied_token_names_the_original_creator() {
    let slime = CounterKind::Named("slime".into());
    let twin = CardDefinition::sorcery(OracleId::new("test-twin"), "Twin", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::CreateTokenCopies {
            attached_to: None,
            of: Objects::Target(0),
            count: Amount::Fixed(1),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            except: Default::default(),
            tapped: false,
        },
    );
    let s = Scenario::new()
        .permanent(P0, grime())
        .counters(P0, &OracleId::new("test-grime"), slime.clone(), 3)
        .card_in_hand(P0, twin)
        .build();
    let id = s.find_on_battlefield_named(P0, "Test Grime").unwrap();
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::default()).unwrap());
    let ooze = s.find_on_battlefield_named(P0, "Ooze Token").unwrap();
    let twin = s.find_in_hand_named(P0, "Twin").unwrap();
    let mut s = resolve_top(
        &cast_from(&s, P0, twin, vec![Target::Object(ooze)], Payment::default()).unwrap(),
    );
    let sizes = |s: &GameState| -> Vec<Option<i32>> {
        s.battlefield
            .iter()
            .filter(|id| s.object(**id).unwrap().card.name == "Ooze Token")
            .map(|id| s.power(*id))
            .collect()
    };
    assert_eq!(sizes(&s), [Some(3), Some(3)]);
    s.object_mut(id).unwrap().counters.insert(slime, 1);
    assert_eq!(sizes(&s), [Some(1), Some(1)]);
}

/// Rules 607.2d / 111.4: "an X/X creature token of the chosen color and
/// type": the choices made as the source entered, kept if it has left since
/// (113.7a); the type is its name too.
#[test]
fn a_token_of_the_chosen_color_and_type() {
    let id = OracleId::new("replicator");
    let maker = CardDefinition::artifact(id.clone(), "replicator", "{0}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::sized_tokens_of_chosen_color_and_type(Amount::Fixed(1), Amount::Fixed(2)),
        ));
    let s = Scenario::new().card_in_hand(P0, maker).build();
    let s = resolve_top(&cast(&s, P0, &id, vec![], Payment::default()));
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = option(&s, P0, red);
    let s = name(&s, P0, "Bird");
    let source = s.find_on_battlefield(P0, &id).unwrap();
    let s = resolve_top(&activate(&s, P0, source, 2, vec![], Payment::default()).unwrap());
    let c = s.characteristics(s.battlefield[0]).unwrap();
    assert_eq!(c.colors, vec![Color::Red]);
    assert_eq!(c.subtypes, vec!["Bird".to_string()]);
    assert_eq!(c.name, "Bird Token");
    assert!(c.is_token && c.is_creature());
    assert_eq!((c.power, c.toughness), (Some(2), Some(2)));
}

/// "For each creature token on the battlefield, its controller creates a
/// token that's a copy of that creature" (rules 111.2, 608.2h): each under
/// its original's controller, all at once, so none copies another new one.
#[test]
fn each_token_is_copied_by_its_own_controller() {
    let token = |name: &str| {
        let mut card =
            CardDefinition::creature(OracleId::new(format!("test-{name}")), name, "", &[], 1, 1);
        card.is_token = true;
        card
    };
    let evolve = CardDefinition::sorcery(OracleId::new("test-evolve"), "Evolve", "{0}").spell(
        vec![],
        Effect::CreateTokenCopies {
            attached_to: None,
            of: Objects::Matching(ObjectFilter::creature().token(true)),
            count: Amount::Fixed(1),
            extra: vec![],
            extra_subtypes: vec![],
            player: Some(PlayerRef::ItsController),
            except: Default::default(),
            tapped: false,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, evolve)
        .permanent(P0, token("Mine"))
        .permanent(P1, token("Theirs"))
        .permanent(P1, token("Theirs"))
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let card = s.find_in_hand_named(P0, "Evolve").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let count = |p, name: &str| {
        s.battlefield
            .iter()
            .filter_map(|id| s.object(*id))
            .filter(|o| o.controller == p && o.card.name == name)
            .count()
    };
    assert_eq!((count(P0, "Mine"), count(P0, "Theirs")), (2, 0));
    assert_eq!((count(P1, "Mine"), count(P1, "Theirs")), (0, 4));
    assert_eq!(s.battlefield.len(), 7);
}

/// Rules 303.4i / 301.5e / 707.2: "for each permanent attached to it, create
/// a token that's a copy of that permanent attached to that creature": an
/// Aura's and an Equipment's copies enter attached to it, asking nothing;
/// once it's gone, the Aura's isn't created and the Equipment's enters
/// unattached, and so for an Aura that can't enchant it.
#[test]
fn token_copies_enter_attached_to_the_named_object() {
    let twin = |to: usize| {
        CardDefinition::sorcery(OracleId::new("test-outfit"), "Outfit", "{0}").spell(
            vec![TargetSpec::creature(), TargetSpec::creature()],
            Effect::CreateTokenCopies {
                of: Objects::Matching(
                    ObjectFilter::permanent()
                        .token(false)
                        .attached_to(ObjectFilter::creature().with(Predicate::IsTarget(0))),
                ),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
                tapped: false,
                attached_to: None,
            }
            .attached_to(Objects::Target(to)),
        )
    };
    let sword = CardDefinition::equipment(OracleId::new("test-sword"), "Test Sword", "{0}", "{1}");
    let veil = CardDefinition::aura(
        OracleId::new("test-veil"),
        "Test Veil",
        "{0}",
        ObjectFilter::creature().you_control(),
    );
    let mut s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .permanent(P0, sword)
        .permanent(P0, veil)
        .card_in_hand(P0, twin(1))
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    for name in ["Test Sword", "Test Veil"] {
        let id = s.find_on_battlefield_named(P0, name).unwrap();
        s.object_mut(id).unwrap().attached_to = Some(bears);
    }
    let after = |host: ObjectId| -> Vec<(String, Option<ObjectId>)> {
        let card = s.find_in_hand_named(P0, "Outfit").unwrap();
        let targets = vec![Target::Object(bears), Target::Object(host)];
        let cast = cast_from(&s, P0, card, targets, Payment::default()).unwrap();
        let done = resolve_top(&cast);
        assert!(done.pending.is_none(), "{:?}", done.pending);
        done.permanents()
            .filter(|o| o.card.is_token)
            .map(|o| (o.card.name.clone(), o.attached_to))
            .collect()
    };
    assert_eq!(
        after(giant),
        vec![
            ("Test Sword".to_string(), Some(giant)),
            ("Test Veil".to_string(), Some(giant)),
        ]
    );
    assert_eq!(after(angel), vec![("Test Sword".to_string(), Some(angel))]);
}

/// Rules 111.6 / 401.1: a token put into a library isn't one of its cards:
/// what the same spell then does with the library's cards passes it over.
#[test]
fn a_token_in_a_library_isnt_among_its_cards() {
    let recall = |position| {
        CardDefinition::sorcery(OracleId::new("test-recall"), "Test Recall", "{0}").spell(
            vec![],
            Effect::seq(vec![
                Effect::PutIntoLibrary {
                    what: Objects::Matching(ObjectFilter::creature()),
                    position,
                },
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(2),
                },
            ]),
        )
    };
    let goblin = || CardDefinition::creature_token("Goblin", &[], &["Goblin"], 1, 1);
    for position in [LibraryPosition::Top, LibraryPosition::Shuffled] {
        let s = Scenario::new()
            .permanent(P0, goblin())
            .permanent(P0, goblin())
            .permanent(P0, goblin())
            .library(P0, &[FOREST, FOREST, FOREST])
            .card_in_hand(P0, recall(position))
            .build();
        let card = s.find_in_hand_named(P0, "Test Recall").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        assert_eq!(s.permanents().count(), 0);
        assert_eq!(s.player(P0).hand.len(), 2, "two Forests drawn");
        assert_eq!(s.player(P0).library.len(), 1);
    }
}

/// "For each creature token you control, create a token that's a copy of
/// it."
fn harvest() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-harvest"), "Harvest", "{0}").spell(
        vec![],
        Effect::CreateTokenCopies {
            of: Objects::Matching(ObjectFilter::creature().token(true).you_control()),
            count: Amount::Fixed(1),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            except: Default::default(),
            tapped: false,
            attached_to: None,
        },
    )
}

fn creature_token(name: &str) -> CardDefinition {
    let mut card =
        CardDefinition::creature(OracleId::new(format!("test-{name}")), name, "", &[], 1, 1);
    card.is_token = true;
    card
}

/// Rule 603.6a: the copies one instruction creates of several permanents
/// enter at the same time, so each sees the others enter.
#[test]
fn copies_of_several_permanents_enter_at_the_same_time() {
    let warden = creature_token("Warden").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().other()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever another creature enters, you gain 1 life."),
    );
    let s = Scenario::new()
        .card_in_hand(P0, harvest())
        .permanent(P0, warden.clone())
        .permanent(P0, warden)
        .build();
    let card = s.find_in_hand_named(P0, "Harvest").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(s.battlefield.len(), 4);
    assert_eq!(
        s.stack.len(),
        6,
        "two each for the old, one for each new one"
    );
}

/// Rules 614.1a / 603.6a: a token created with the others isn't there yet
/// to replace their creation.
#[test]
fn a_token_doesnt_double_those_created_with_it() {
    let doubler = creature_token("Doubler").with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::TokensCreated {
            by: Who::You,
            what: None,
        },
        instead: Instead::Double,
    }));
    let s = Scenario::new()
        .card_in_hand(P0, harvest())
        .permanent(P0, doubler)
        .permanent(P0, creature_token("Cub"))
        .build();
    let card = s.find_in_hand_named(P0, "Harvest").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let count = |name: &str| s.permanents().filter(|o| o.card.name == name).count();
    assert_eq!((count("Doubler"), count("Cub")), (3, 3));
}

/// "Create a token that's a copy of that creature and that's blocking that
/// creature" (rules 509.4, 707.2; `Objects::CopiedBy`): each token blocks
/// the creature it was created as a copy of, both of them when an effect
/// creates twice as many.
#[test]
fn tokens_enter_blocking_what_they_are_copies_of() {
    let ambush = CardDefinition::instant(OracleId::new("test-ambush"), "Ambush", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::CreateTokenCopies {
                of: Objects::Matching(ObjectFilter::creature().attacking()),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
                tapped: false,
                attached_to: None,
            }
            .named("created"),
            Effect::ForEachObject {
                what: Objects::named("created"),
                effect: Box::new(Effect::PutIntoCombatBlocking {
                    what: Objects::Affected,
                    attacker: Objects::CopiedBy(Box::new(Objects::Affected)),
                }),
            },
        ]),
    );
    let doubler = CardDefinition::enchantment(OracleId::new("test-doubler"), "Doubler", "{0}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::TokensCreated {
                by: Who::You,
                what: None,
            },
            instead: Instead::Double,
        }));
    let creature = |name: &str| {
        CardDefinition::creature(
            OracleId::new(format!("test-{name}")),
            name,
            "{0}",
            &[],
            1,
            3,
        )
    };
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .permanent(P1, creature("Elk"))
        .permanent(P1, creature("Owl"))
        .permanent(P0, doubler)
        .card_in_hand(P0, ambush)
        .build();
    let elk = s.find_on_battlefield_named(P1, "Elk").unwrap();
    let owl = s.find_on_battlefield_named(P1, "Owl").unwrap();
    let s = attack(&s, P1, &[elk, owl], P0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers && s.priority == Some(P0)
    });
    let card = s.find_in_hand_named(P0, "Ambush").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let blocks = |name: &str, attacker: ObjectId| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == name)
            .filter(|o| o.blocking == [attacker])
            .count()
    };
    assert_eq!((blocks("Elk", elk), blocks("Owl", owl)), (2, 2));
    assert_eq!((blocks("Elk", owl), blocks("Owl", elk)), (0, 0));
    assert!(s.object(elk).unwrap().blocked && s.object(owl).unwrap().blocked);
}

/// Rule 111.13: a copy of a permanent spell becomes a token as it resolves,
/// but isn't "created": it entered from the stack, which a created token
/// didn't.
#[test]
fn a_spell_copys_token_enters_from_the_stack() {
    let watcher = CardDefinition::artifact(OracleId::new("test-watcher"), "Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(
                EventFilter::enters(ObjectFilter::permanent().token(true).you_control())
                    .without(EventPredicate::From(FilterZone::Stack)),
            ),
            vec![],
            Effect::gain_life(1),
        ));
    let twin = CardDefinition::instant(OracleId::new("test-twin"), "Twin", "{0}")
        .spell(vec![TargetSpec::creature_spell()], Effect::copy_spell(0));
    let mut bird = CardDefinition::creature(OracleId::new("test-bird"), "Bird", "", &[], 1, 1);
    bird.is_token = true;
    let hatch = CardDefinition::instant(OracleId::new("test-hatch"), "Hatch", "{0}")
        .spell(vec![], Effect::create_tokens(bird, 1));
    let cub = CardDefinition::creature(OracleId::new("test-cub"), "Cub", "{0}", &[], 2, 2);
    let s = Scenario::new()
        .permanent(P0, watcher)
        .card_in_hand(P0, cub)
        .card_in_hand(P0, twin)
        .card_in_hand(P0, hatch)
        .build();
    let cast_named = |s: &GameState, name: &str, targets| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        cast_from(s, P0, card, targets, Payment::from_pool()).unwrap()
    };
    let s = cast_named(&s, "Cub", vec![]);
    let spell = Target::Object(spell_at(&s, 0));
    let mut s = cast_named(&s, "Twin", vec![spell]);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.battlefield.len(), 3);
    assert_eq!(s.player(P0).life, 20);
    let s = resolve_top(&resolve_top(&cast_named(&s, "Hatch", vec![])));
    assert_eq!(s.player(P0).life, 21);
}

fn token_of(name: &str, kind: CardType) -> CardDefinition {
    let mut token = CardDefinition::creature_token(name, &[], &[name], 1, 1);
    token.types = vec![kind];
    token
}

/// The state after `P0` cast a sorcery with this effect, and it resolved.
fn after(s: Scenario, effect: Effect) -> GameState {
    let card =
        CardDefinition::sorcery(OracleId::new("test-make"), "Make", "{0}").spell(vec![], effect);
    let s = s.card_in_hand(P0, card).build();
    let card = s.find_in_hand_named(P0, "Make").unwrap();
    resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap())
}

/// Rules 111.1, 603.2c, 603.6a: "create an A token, a B token, and a C
/// token" is one instruction: they enter at once, so "whenever one or more
/// artifacts enter" triggers once, and each sees the others enter. "Create
/// an A token, then create a B token" isn't.
#[test]
fn tokens_of_several_kinds_created_together() {
    let watcher = || {
        CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}").with_ability(
            Ability::triggered(
                Trigger::OneOrMore(EventFilter::enters(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )),
                vec![],
                Effect::gain_life(1),
            ),
        )
    };
    let greeter = |name: &str| {
        token_of(name, CardType::Artifact).with_ability(Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .other(),
            ),
            vec![],
            Effect::gain_life(10),
        ))
    };
    let parts = |player| {
        vec![
            Effect::create_tokens(greeter("Clue"), 1),
            Effect::create_tokens_for(player, greeter("Food"), Amount::Fixed(1)),
        ]
    };
    for player in [PlayerRef::Controller, PlayerRef::EachOpponent] {
        let s = Scenario::new().permanent(P0, watcher());
        let s = after(s, Effect::create_together(parts(player)));
        assert_eq!(s.stack.len(), 3, "one, and each saw the other");
        let owner = |name: &str| {
            let of = |p| s.find_on_battlefield_named(p, name).is_some();
            (of(P0), of(P1))
        };
        assert_eq!(owner("Clue Token"), (true, false));
        let mine = player == PlayerRef::Controller;
        assert_eq!(owner("Food Token"), (mine, !mine));
    }
    let s = Scenario::new().permanent(P0, watcher());
    let s = after(s, Effect::seq(parts(PlayerRef::Controller)));
    assert_eq!(s.stack.len(), 3, "each one, and the first saw the second");
    assert_eq!(resolve_stack(&s).player(P0).life, 32);
}

/// Rule 608.2c: what one part of such an instruction created, or all of it,
/// can be named for later text.
#[test]
fn tokens_created_together_by_name() {
    let make = |name: &str, n| Effect::create_tokens(token_of(name, CardType::Creature), n);
    let plus = |name: &'static str| Effect::PutCounters {
        on: Objects::named(name),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
    };
    let s = after(
        Scenario::new(),
        Effect::seq(vec![
            Effect::create_together(vec![
                make("Knight", 1),
                make("Rhino", 2).named("rhinos"),
                make("Squire", 1).named("squire"),
                make("Page", 1).joining("squire"),
            ])
            .named("all"),
            plus("all"),
            plus("rhinos"),
            plus("squire"),
            plus("squire"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("all"),
            },
        ]),
    );
    let sizes = |name: &str| {
        let mut sizes: Vec<_> = s
            .battlefield
            .iter()
            .filter(|id| s.object(**id).unwrap().card.name == name)
            .map(|id| pt(&s, *id).0)
            .collect();
        sizes.sort();
        sizes
    };
    assert_eq!(sizes("Knight Token"), [2]);
    assert_eq!(sizes("Rhino Token"), [3, 3]);
    assert_eq!(sizes("Squire Token"), [4]);
    assert_eq!(sizes("Page Token"), [4]);
    assert_eq!(s.player(P0).life, 25, "five in all");
}

/// A token copy of the `card` in the scenario, dead to a Lightning Bolt cast
/// once `trigger` has put an ability of it on the stack.
fn dead_token_copy(
    scenario: Scenario,
    card: &OracleId,
    trigger: impl Fn(&GameState, ObjectId) -> GameState,
) -> GameState {
    let s = scenario
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[RITE_OF_REPLICATION, LIGHTNING_BOLT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .battlefield(P0, &[MOUNTAIN])
        .build();
    let original = s.find_on_battlefield(P0, card).unwrap();
    let s = cast(
        &s,
        P0,
        &RITE_OF_REPLICATION,
        vec![Target::Object(original)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let token = s.find_all_on_battlefield(P0, card)[1];
    let s = trigger(&s, token);
    let mountain = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(token)],
        Payment::tap(&mountain),
    ));
    assert!(s.object(token).is_none(), "nothing is left of the token");
    s
}

/// Rules 111.7 / 608.2h: "its counters" are those a token had as it died.
#[test]
fn a_dead_tokens_counters_go_on_another_creature() {
    let pupil = Scenario::new().battlefield(P0, &[STAR_PUPIL]).counters(
        P0,
        &STAR_PUPIL,
        CounterKind::PlusOnePlusOne,
        1,
    );
    let s = dead_token_copy(pupil, &STAR_PUPIL, |s, _| s.clone());
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();

    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));

    let counters = s
        .object(bear)
        .unwrap()
        .counter(&CounterKind::PlusOnePlusOne);
    assert_eq!(counters, 1);
}

/// Rules 111.7 / 701.44c: a token that died before its ability resolved
/// still explores: the land on top goes to its controller's hand.
#[test]
fn a_dead_token_still_explores() {
    let walker = Scenario::new().battlefield(P0, &[MERFOLK_BRANCHWALKER]);
    let s = dead_token_copy(walker, &MERFOLK_BRANCHWALKER, |s, _| s.clone());

    let s = resolve_top(&s);

    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Rules 111.7 / 701.50b: and it still connives: the only card its controller
/// has, the land drawn, is discarded.
#[test]
fn a_dead_token_still_connives() {
    let informant = Scenario::new().battlefield(P0, &[RAFFINES_INFORMANT]);
    let s = dead_token_copy(informant, &RAFFINES_INFORMANT, |s, _| s.clone());

    let s = resolve_top(&s);

    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Rules 111.7 / 508.1b: "the player it's attacking" is the one a token was
/// attacking as it died.
#[test]
fn a_dead_token_still_burns_the_player_it_attacked() {
    let id = OracleId::new("test-burns-what-it-attacks");
    let spitter = CardDefinition::creature(id.clone(), "Test Spitter", "{R}", &["Lizard"], 1, 1)
        .with_ability(Ability::Keyword(Keyword::Haste))
        .with_ability(Ability::when_attacks(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::WhatItAttacks(Objects::This),
            amount: Amount::Fixed(1),
        }));
    let s = dead_token_copy(Scenario::new().permanent(P0, spitter), &id, |s, token| {
        attack(&to_declare_attackers(s), P0, &[token], P1)
    });

    let s = resolve_top(&s);

    assert_eq!(s.player(P1).life, 19);
}
