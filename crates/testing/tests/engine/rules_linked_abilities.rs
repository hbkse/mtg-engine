//! Linked abilities (rule 607) and "until" effects (rule 610.3): an ability
//! that refers to "the exiled card" finds only what its linked ability of
//! the same object exiled, and a permanent that changed zones is a new
//! object whose abilities aren't linked to anything (400.7).

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::*;

/// "Test Watcher" 2/2: "When this creature enters, choose a creature an
/// opponent controls. When the chosen creature leaves the battlefield, you
/// gain 5 life."
fn watcher() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-watcher"),
        "Test Watcher",
        "{0}",
        &["Human"],
        2,
        2,
    )
    .with_ability(Ability::when_enters(Effect::seq(vec![
        Effect::choose_objects(
            PlayerRef::Controller,
            ObjectFilter::creature().opponent_controls(),
            1,
        )
        .named("chosen"),
        Effect::Remember(Objects::named("chosen")),
    ])))
    .with_ability(Ability::triggered(
        Trigger::leaves_battlefield(ObjectFilter::permanent().remembered_by_source()),
        vec![],
        Effect::gain_life(5),
    ))
}

/// Rules 607.2 / 603.10a / 400.7: "when the chosen creature leaves the
/// battlefield" looks back at the creature as it last existed there: it's
/// the object the linked ability chose, though in its new zone it's a new
/// object. Another creature leaving doesn't trigger it.
#[test]
fn the_chosen_creature_leaving_the_battlefield_triggers() {
    let s = Scenario::new()
        .card_in_hand(P0, watcher())
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let watcher = s.find_in_hand_named(P0, "Test Watcher").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let grizzly = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, watcher, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bear]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(grizzly)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "not the chosen creature");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the chosen creature left");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 25);
}

/// Rules 607.2d / 114.4: "Sacrifice this: choose a creature type. You get
/// an emblem with 'creatures you control of the chosen type get +1/+1'":
/// the choice belongs to the resolving ability, so the emblem gets it
/// though the source is gone.
#[test]
fn a_choice_made_after_the_source_left_reaches_the_emblem() {
    let chosen = || ObjectFilter::creature().you_control().chosen_type();
    let totem = CardDefinition::artifact(OracleId::new("test-totem"), "Totem", "{0}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                Effect::ChooseCreatureType,
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: vec![Ability::anthem(chosen(), 1, 1)],
                },
            ]),
        ),
    );
    let s = Scenario::new()
        .permanent(P0, totem)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let totem = s
        .find_on_battlefield(P0, &OracleId::new("test-totem"))
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&activate(&s, P0, totem, 0, vec![], Payment::default()).unwrap());
    let s = name(&s, P0, "Bear");
    assert_eq!(s.power(bear), Some(3));
}

/// Fiend Hunter resolves and its enters trigger is waiting for a target.
fn hunter_entered() -> GameState {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FIEND_HUNTER, LIGHTNING_BOLT])
        .build();
    let s = resolve_top(&cast(&s, P0, &FIEND_HUNTER, vec![], Payment::from_pool()));
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    choose_targets(&s, P0, vec![Target::Object(bear)])
}

fn bolt_the_hunter(s: &GameState) -> GameState {
    let hunter = s.find_on_battlefield(P0, &FIEND_HUNTER).unwrap();
    cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(hunter)],
        Payment::from_pool(),
    )
}

#[test]
fn the_exiled_card_returns_when_fiend_hunter_leaves() {
    // Rule 607.2a: "the exiled card" is the card the enters ability exiled.
    let s = resolve_top(&hunter_entered());
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    exiled(&s, &BEAR_CUB);

    // Bolt resolves, the Hunter dies, its leaves-the-battlefield ability
    // looks back (603.10a) and returns the Bear to its owner (610.3c-style).
    let s = resolve_top(&bolt_the_hunter(&s));
    assert!(s.find_in_graveyard(P0, &FIEND_HUNTER).is_some());
    assert_eq!(s.stack.len(), 1, "the leaves-the-battlefield trigger");
    let s = resolve_top(&s);
    let bear = s
        .find_on_battlefield(P1, &BEAR_CUB)
        .expect("returned under its owner's control");
    assert_eq!(s.object(bear).unwrap().controller, P1);
}

#[test]
fn fiend_hunter_leaving_before_its_exile_resolves_exiles_the_card_for_good() {
    // In response to the enters trigger the Hunter dies: its leaves ability
    // resolves first and finds nothing, then the enters ability exiles the
    // Bear. The Hunter is gone, so nothing is linked to the Bear any more.
    let s = bolt_the_hunter(&hunter_entered());
    let s = resolve_top(&s); // Bolt; the Hunter dies
    assert_eq!(
        s.stack.len(),
        2,
        "enters trigger below, leaves trigger on top"
    );
    let s = resolve_top(&s); // leaves trigger: nothing to return
    let s = resolve_top(&s); // enters trigger
    let s = option(&s, P0, 1);
    exiled(&s, &BEAR_CUB);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.stack.is_empty());
}

#[test]
fn exile_until_leaves_does_nothing_if_the_source_already_left() {
    // Rule 610.3b: Banishing Light's trigger resolves after Banishing Light
    // was destroyed: the target isn't exiled at all.
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 4])
        .battlefield(P0, &[CATHAR_COMMANDO])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BANISHING_LIGHT])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BANISHING_LIGHT,
        vec![],
        Payment::tap(&plains[..3]),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let light = s.find_on_battlefield(P0, &BANISHING_LIGHT).unwrap();
    let commando = s.find_on_battlefield(P0, &CATHAR_COMMANDO).unwrap();
    let s = activate(
        &s,
        P0,
        commando,
        1,
        vec![Target::Object(light)],
        Payment::tap(&plains[3..]),
    )
    .unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_in_graveyard(P0, &BANISHING_LIGHT).is_some());
    assert_eq!(s.find_on_battlefield(P1, &BEAR_CUB), Some(bear));
    assert!(s.exile.is_empty());
}

/// Rules 607.2a / 610.3: cards Pinnacle Starcage exiled "until this
/// artifact leaves the battlefield" are cards "exiled with" it.
#[test]
fn cards_exiled_until_it_leaves_are_exiled_with_it() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .hand(P0, &[PINNACLE_STARCAGE])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .exile(P1, &[SAVANNAH_LIONS])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PINNACLE_STARCAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let cage = s.find_on_battlefield(P0, &PINNACLE_STARCAGE).unwrap();
    let bear = exiled(&s, &BEAR_CUB);
    let with_it = ObjectFilter::card_in_exile().exiled_with_source();
    assert_eq!(s.objects_matching(&with_it, P0, Some(cage)), vec![bear]);
}

/// Rules 607.2a / 701.13a: "each opponent exiles cards from the top of
/// their library until they exile a nonland card" (Krang & Shredder): the
/// cards are exiled with it, for "a card exiled with Krang & Shredder".
#[test]
fn cards_exiled_from_the_top_until_are_exiled_with_it() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 6)
        .hand(P0, &[KRANG_SHREDDER])
        .library(P1, &[FOREST, LIGHTNING_BOLT, BEAR_CUB])
        .build();
    let s = resolve_top(&cast(&s, P0, &KRANG_SHREDDER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let krang = s.find_on_battlefield(P0, &KRANG_SHREDDER).unwrap();
    let with_it = ObjectFilter::card_in_exile().exiled_with_source();
    let mut found = s.objects_matching(&with_it, P0, Some(krang));
    found.sort();
    let mut expected = vec![exiled(&s, &FOREST), exiled(&s, &LIGHTNING_BOLT)];
    expected.sort();
    assert_eq!(found, expected);
    assert_eq!(s.player(P1).library.len(), 1);
}

/// Diabolic Servitude resolves and returns Savannah Lions from P0's
/// graveyard; P0 also has a Bear Cub.
fn servitude() -> GameState {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[BEAR_CUB])
        .graveyard(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[DIABOLIC_SERVITUDE, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIABOLIC_SERVITUDE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    s
}

#[test]
fn diabolic_servitude_the_creature_put_onto_the_battlefield_with_it_dies() {
    // Rule 607.2c: only the Lions are linked; the Bear Cub dying does
    // nothing.
    let s = servitude();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    exiled(&s, &SAVANNAH_LIONS);
    assert!(s.find_in_hand(P0, &DIABOLIC_SERVITUDE).is_some());
    // Its leaves-the-battlefield ability finds nothing left to exile.
    assert!(s.stack.len() <= 1);
}

#[test]
fn diabolic_servitude_leaving_exiles_its_creature() {
    let s = servitude();
    let servitude = s.find_on_battlefield(P0, &DIABOLIC_SERVITUDE).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[CATHAR_COMMANDO])
        .add_to(&s);
    let commando = s.find_on_battlefield(P0, &CATHAR_COMMANDO).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            commando,
            1,
            vec![Target::Object(servitude)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.stack.len(), 1, "leaves-the-battlefield trigger");
    let s = resolve_top(&s);
    exiled(&s, &SAVANNAH_LIONS);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn mimic_vat_is_linked_to_itself() {
    // Rule 607.1c: its imprint ability exiles a card and returns the
    // others it exiled; its activated ability copies what it exiled.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 5)
        .battlefield(P0, &[MIMIC_VAT])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let bolt = |s: &GameState, card: &OracleId| {
        let target = s.find_on_battlefield(P1, card).unwrap();
        let s = resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        option(&resolve_top(&s), P0, 1)
    };
    let s = bolt(&s, &BEAR_CUB);
    exiled(&s, &BEAR_CUB);
    let s = bolt(&s, &SAVANNAH_LIONS);
    exiled(&s, &SAVANNAH_LIONS);
    assert!(
        s.find_in_graveyard(P1, &BEAR_CUB).is_some(),
        "the other card went back"
    );
    let vat = s.find_on_battlefield(P0, &MIMIC_VAT).unwrap();
    let s = resolve_top(&activate(&s, P0, vat, 1, vec![], Payment::from_pool()).unwrap());
    let copy = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(copy, Keyword::Haste));
    assert!(s.object(copy).unwrap().card.is_token);
}

#[test]
fn phyrexian_processor_remembers_the_life_paid_as_it_entered() {
    // Rule 607.2g.
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 8)
        .hand(P0, &[PHYREXIAN_PROCESSOR])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PHYREXIAN_PROCESSOR,
        vec![],
        Payment::from_pool(),
    ));
    enter_choice_for(&s, &PHYREXIAN_PROCESSOR);
    let s = option(&s, P0, 5);
    assert_eq!(s.player(P0).life, 15);
    let processor = s.find_on_battlefield(P0, &PHYREXIAN_PROCESSOR).unwrap();
    let s = resolve_top(&activate(&s, P0, processor, 1, vec![], Payment::from_pool()).unwrap());
    let minion = s
        .find_on_battlefield_named(P0, "Phyrexian Minion Token")
        .unwrap();
    assert_eq!((s.power(minion), s.toughness(minion)), (Some(5), Some(5)));
}

#[test]
fn the_darkness_crystal_exiles_dying_creatures_with_it() {
    // Rule 607.2b: its replacement effect exiles the card "with" it, and
    // its activated ability can return only such a card.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 6)
        .battlefield(P0, &[THE_DARKNESS_CRYSTAL])
        .battlefield(P1, &[BEAR_CUB])
        .exile(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let exiled_bear = exiled(&s, &BEAR_CUB);
    assert_eq!(s.player(P0).life, 22);
    let crystal = s.find_on_battlefield(P0, &THE_DARKNESS_CRYSTAL).unwrap();
    let lions = exiled(&s, &SAVANNAH_LIONS);
    assert!(
        activate(
            &s,
            P0,
            crystal,
            2,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            crystal,
            2,
            vec![Target::Object(exiled_bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.object(bear).unwrap().tapped);
    assert_eq!(s.power(bear), Some(4));
}

#[test]
fn lavabrink_venturer_protection_from_the_chosen_quality() {
    // Rule 607.2f: "odd" (a word with no rules meaning) chosen as it
    // entered decides what its protection covers.
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .mana(P1, ManaType::Red, 1)
        .hand(P0, &[LAVABRINK_VENTURER])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LAVABRINK_VENTURER,
        vec![],
        Payment::from_pool(),
    ));
    enter_choice_for(&s, &LAVABRINK_VENTURER);
    let s = option(&s, P0, 1);
    let venturer = s.find_on_battlefield(P0, &LAVABRINK_VENTURER).unwrap();
    assert_eq!(s.object(venturer).unwrap().chosen_parity, Some(1));
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(venturer)],
            Payment::from_pool()
        )
        .is_err(),
        "Lightning Bolt has mana value 1"
    );
}

#[test]
fn fear_of_abduction_returns_the_card_exiled_to_cast_it() {
    // Rule 607.2q: the creature exiled to pay its cost is "exiled with" it.
    let s = Scenario::new()
        .mana(P0, ManaType::White, 10)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[FEAR_OF_ABDUCTION, WRATH_OF_GOD])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Exile(bear)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &FEAR_OF_ABDUCTION, vec![], payment));
    exiled(&s, &BEAR_CUB);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    exiled(&s, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &SAVANNAH_LIONS).is_some());
}

#[test]
fn jeweled_amulet_remembers_the_type_of_mana_spent() {
    // Rule 607.2e: the mana ability adds the type the other ability noted.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[JEWELED_AMULET])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let amulet = s.find_on_battlefield(P0, &JEWELED_AMULET).unwrap();
    let s = resolve_top(&activate(&s, P0, amulet, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.object(amulet).unwrap().noted_mana, Some(ManaType::Red));
    // Next turn, untapped: it adds one mana of the noted type.
    let s = advance_until(&s, |s| s.turn.number == 3 && s.priority == Some(P0));
    let s = activate(&s, P0, amulet, 1, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    // With a charge counter the first ability can't be activated.
    let charged = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[JEWELED_AMULET])
        .counters(P0, &JEWELED_AMULET, CounterKind::Named("charge".into()), 1)
        .build();
    let amulet = charged.find_on_battlefield(P0, &JEWELED_AMULET).unwrap();
    assert!(activate(&charged, P0, amulet, 0, vec![], Payment::from_pool()).is_err());
}

/// "Whenever another nontoken creature you control dies, exile it. If you
/// do, create a token that's a copy of that creature, except it's a Spirit
/// in addition to its other types and it has 'When this token leaves the
/// battlefield, return the exiled card to its owner's graveyard.'"
fn test_ghostforge() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-ghostforge"),
        "Test Ghostforge",
        "{0}",
        &["Dwarf"],
        4,
        5,
    )
    .with_ability(Ability::triggered(
        Trigger::dies(ObjectFilter::creature().you_control().token(false).other()),
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::Triggering).named("exiled"),
            Effect::call("remembered", Objects::named("exiled")),
            Effect::when(
                Condition::Matches {
                    what: Objects::named("remembered"),
                    filter: ObjectFilter::in_zone(FilterZone::Exile),
                },
                Effect::seq(vec![
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        tapped: false,
                        of: Objects::Triggering,
                        count: Amount::Fixed(1),
                        extra: vec![Ability::triggered(
                            Trigger::this_leaves(),
                            vec![],
                            Effect::PutIntoGraveyard(Objects::ExiledWithThis),
                        )],
                        extra_subtypes: vec![],
                        player: None,
                        except: CopyExceptions {
                            add_subtypes: vec!["Spirit".into()],
                            ..Default::default()
                        },
                    }
                    .named("created"),
                    Effect::exiled_with(Objects::named("remembered"), Objects::named("created")),
                ]),
            ),
        ]),
    ))
}

/// Rules 607.2a / 400.7: an effect that exiled a card and then created a
/// token may link the card to the token ("the exiled card" of an ability
/// the token has): when the token leaves, that card returns.
#[test]
fn an_exiled_card_linked_to_a_token_returns_when_it_leaves() {
    let s = Scenario::new()
        .permanent(P0, test_ghostforge())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none(), "exiled");
    let token = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Grizzly Bears")
        .expect("a token copy")
        .id;
    assert!(s.characteristics(token).unwrap().has_subtype("Spirit"));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(token)],
        Payment::from_pool(),
    );
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "the exiled card returned"
    );
}

/// "Test Librarian": "{0}: Exile the top card of your library. You may play
/// that card this turn." and "Whenever you play a card exiled with this,
/// you gain 3 life."
fn librarian() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-librarian"),
        "Test Librarian",
        "{1}{R}",
        &["Human"],
        1,
        1,
    )
    .with_ability(Ability::activated(
        vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
        vec![],
        Effect::seq(vec![
            Effect::ExileWithSource(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(1)),
            })
            .named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: false,
                terms: PlayTerms::default(),
            },
        ]),
    ))
    .with_ability(Ability::triggered(
        Trigger::AnyOf(vec![
            Trigger::On(
                EventFilter::cast(Who::You, ObjectFilter::spell())
                    .with(EventPredicate::PlayedExiledWithSource),
            ),
            Trigger::On(
                EventFilter::new(EventKind::LandPlayed)
                    .by(Who::You)
                    .with(EventPredicate::PlayedExiledWithSource),
            ),
        ]),
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Fixed(3),
        },
    ))
}

#[test]
fn playing_a_card_exiled_with_the_source() {
    // Rules 607.2a / 400.7: the land played and the spell cast were cards
    // exiled with it, judged by the ids they had in exile; a card from the
    // hand wasn't.
    let s = Scenario::new()
        .permanent(P0, librarian())
        .hand(P0, &[FOREST])
        .library(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 1)
        .build();
    let id = s.find_on_battlefield_named(P0, "Test Librarian").unwrap();
    let life = s.player(P0).life;
    let s = play_land(&s, P0, &FOREST);
    assert!(s.stack.is_empty(), "a card from the hand wasn't");
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::default()).unwrap());
    let elves = s
        .objects
        .values()
        .find(|o| o.zone == Zone::Exile && o.card.name == "Llanowar Elves")
        .unwrap()
        .id;
    let s = cast_from(&s, P0, elves, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "the cast spell was exiled with it");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, life + 3);
}

/// Rules 607.2a / 603.10a: a permanent that exiles itself with its own
/// ability is a card "exiled with it": its "when this leaves the
/// battlefield" ability returns it with the others.
#[test]
fn a_permanent_that_exiles_itself_returns_with_its_linked_ability() {
    let wave = CardDefinition::creature(OracleId::new("test-wave"), "Wave", "{0}", &[], 1, 1)
        .with_ability(Ability::activated(
            vec![],
            vec![TargetSpec::creature()],
            Effect::ExileWithSource(Objects::Target(0)),
        ))
        .with_ability(Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::ExiledWithThis,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ));
    let s = Scenario::new()
        .permanent(P0, wave)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let wave = s.find_on_battlefield_named(P0, "Wave").unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let exile = |s: &GameState, target| {
        activate(
            s,
            P0,
            wave,
            0,
            vec![Target::Object(target)],
            Payment::default(),
        )
        .unwrap()
    };
    let s = resolve_top(&exile(&s, giant));
    let s = resolve_top(&exile(&s, wave));
    assert!(s.find_on_battlefield_named(P0, "Wave").is_none());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Wave").is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// The same for an activation still on the stack as the permanent leaves: it
/// resolves before the "leaves" trigger, which finds what it exiled; one
/// that resolves after the trigger exiles for good (400.7).
#[test]
fn cards_exiled_after_the_source_left_are_found_only_by_a_waiting_trigger() {
    let wave = CardDefinition::artifact(OracleId::new("test-box"), "Box", "{0}")
        .with_ability(Ability::activated(
            vec![],
            vec![TargetSpec::creature()],
            Effect::ExileWithSource(Objects::Target(0)),
        ))
        .with_ability(Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::gain_life(1),
        ))
        .with_ability(Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::ReturnToHand(Objects::ExiledWithThis),
        ));
    let s = Scenario::new()
        .permanent(P0, wave)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let source = s.find_on_battlefield_named(P0, "Box").unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = activate(
        &s,
        P0,
        source,
        0,
        vec![Target::Object(giant)],
        Payment::default(),
    )
    .unwrap();
    let s = activate(&s, P0, source, 1, vec![], Payment::default()).unwrap();
    // The trigger and the life are above the exile: it comes too late.
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Rule 607.2e: "the last noted type and amount of mana" is all the mana
/// spent to activate the other ability, each of its type, whatever X was.
#[test]
fn an_artifact_notes_the_type_and_amount_of_mana() {
    let store = CardDefinition::artifact(OracleId::new("test-store"), "Test Store", "{0}")
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{X}").unwrap())],
                vec![],
                Effect::NoteManaSpent,
            )
            .with_text("{X}: Note the type and amount of mana spent to pay this cost."),
        )
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::produce(ManaProduce::NotedTypeAndAmount),
            )
        }));
    let start = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 1)
        .permanent(P0, store)
        .build();
    let id = start.find_on_battlefield_named(P0, "Test Store").unwrap();
    let s = resolve_top(&activate_x(&start, P0, id, 0, vec![], Payment::from_pool(), 3).unwrap());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = activate(&s, P0, id, 1, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
    // With X 0 the last noted amount is none.
    let s = resolve_top(&activate_x(&start, P0, id, 0, vec![], Payment::from_pool(), 0).unwrap());
    let s = activate(&s, P0, id, 1, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 3, "nothing is added");
}

/// "When this creature enters, target player loses 6 life. When this
/// creature leaves the battlefield, that player gains 6 life."
fn champion() -> CardDefinition {
    let life = |player, gain| match gain {
        true => Effect::GainLife {
            player,
            amount: Amount::Fixed(6),
        },
        false => Effect::LoseLife {
            player,
            amount: Amount::Fixed(6),
        },
    };
    CardDefinition::creature(
        OracleId::new("test-champion"),
        "Test Champion",
        "{0}",
        &["Horror"],
        6,
        3,
    )
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::player()],
        life(PlayerRef::Target(0), false),
    ))
    .with_ability(Ability::triggered(
        Trigger::this_leaves(),
        vec![],
        life(PlayerRef::LastTargeted, true),
    ))
}

/// "[Do this] to target creature" for {0}.
fn on_a_creature(name: &str, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(format!("test-{name}")), name, "{0}")
        .spell(vec![TargetSpec::creature()], effect)
}

/// Rule 607.2: "that player" is the player the creature's other ability
/// targeted, turns later as well.
#[test]
fn that_player_is_the_one_the_linked_ability_targeted() {
    let s = Scenario::new()
        .card_in_hand(P0, champion())
        .card_in_hand(
            P0,
            on_a_creature("Kill", Effect::Destroy(Objects::Target(0))),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let card = s.find_in_hand_named(P0, "Test Champion").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 14);
    let later = s.turn.number + 4;
    let s = advance_until(&s, |s| {
        s.turn.number == later && s.turn.step == Step::PrecombatMain
    });
    let creature = s.find_on_battlefield_named(P0, "Test Champion").unwrap();
    let kill = s.find_in_hand_named(P0, "Kill").unwrap();
    let to = vec![Target::Object(creature)];
    let s = resolve_stack(&cast_from(&s, P0, kill, to, Payment::default()).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
}

/// Rules 607.2 / 608.2h: it's the target also while that ability is still
/// on the stack; one that had no target has nobody to refer to.
#[test]
fn that_player_is_known_while_the_linked_ability_is_on_the_stack() {
    let s = Scenario::new()
        .card_in_hand(P0, champion())
        .card_in_hand(
            P0,
            on_a_creature("Kill", Effect::Destroy(Objects::Target(0))),
        )
        .build();
    let card = s.find_in_hand_named(P0, "Test Champion").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let creature = s.find_on_battlefield_named(P0, "Test Champion").unwrap();
    let kill = s.find_in_hand_named(P0, "Kill").unwrap();
    let to = vec![Target::Object(creature)];
    let s = cast_from(&s, P0, kill, to, Payment::default()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 26);
    assert_eq!(resolve_stack(&s).player(P1).life, 20);

    let s = Scenario::new()
        .permanent(P0, champion())
        .card_in_hand(
            P0,
            on_a_creature("Kill", Effect::Destroy(Objects::Target(0))),
        )
        .build();
    let creature = s.find_on_battlefield_named(P0, "Test Champion").unwrap();
    let kill = s.find_in_hand_named(P0, "Kill").unwrap();
    let to = vec![Target::Object(creature)];
    let s = resolve_stack(&cast_from(&s, P0, kill, to, Payment::default()).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
}

/// "Exile up to one target card from your graveyard. Target creature gains
/// 'Whenever this creature attacks, you gain life equal to the exiled card's
/// mana value.'"
fn lesson() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-lesson"), "Test Lesson", "{0}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature()),
            TargetSpec::object(ObjectFilter::card_in_graveyard().you_own()),
        ],
        Effect::seq(vec![
            Effect::exile(Objects::Target(1)).named("the card"),
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::GainAbility(Box::new(Ability::triggered(
                    Trigger::this_attacks(),
                    vec![],
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Quantity {
                            of: Objects::named("the card"),
                            what: Quantity::ManaValue,
                        },
                    },
                ))),
                until_end_of_turn: false,
            },
        ]),
    )
}

/// Rules 607.1 / 608.2h / 611.2: an ability an effect gives refers to "the
/// exiled card" the effect exiled, each time it triggers, and two such
/// effects each to their own.
#[test]
fn an_ability_an_effect_gives_remembers_the_card_the_effect_exiled() {
    let s = Scenario::new()
        .card_in_hand(P0, lesson())
        .card_in_hand(P0, lesson())
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .graveyard(P0, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let teach = |s: &GameState, creature: &OracleId, card: &OracleId| {
        let spell = s.find_in_hand_named(P0, "Test Lesson").unwrap();
        let targets = vec![
            Target::Object(s.find_on_battlefield(P0, creature).unwrap()),
            Target::Object(s.find_in_graveyard(P0, card).unwrap()),
        ];
        resolve_top(&cast_from(s, P0, spell, targets, Payment::default()).unwrap())
    };
    let s = teach(&s, &BEAR_CUB, &HILL_GIANT);
    let s = teach(&s, &GRIZZLY_BEARS, &SERRA_ANGEL);
    let attacked = |creature: &OracleId| {
        let id = s.find_on_battlefield(P0, creature).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        resolve_top(&attack(&s, P0, &[id], P1)).player(P0).life
    };
    assert_eq!((attacked(&BEAR_CUB), attacked(&GRIZZLY_BEARS)), (24, 25));
}

/// "Note the mana value of each card as it's put into exile. This creature's
/// power is equal to the greatest number noted for it this turn." Rules
/// 202.3 / 604.3 / 400.7 / 702.26b / 111.6: the card's mana value in exile,
/// wherever it goes next; only while the permanent is there with the
/// ability; not a token's; and nothing once the turn is over.
#[test]
fn the_greatest_mana_value_noted_this_turn() {
    let sergeant = CardDefinition::creature(
        OracleId::new("test-sergeant"),
        "Test Sergeant",
        "{0}",
        &["Spirit"],
        0,
        5,
    )
    .star_pt(true, false)
    .with_ability(Ability::Static(StaticAbility::NotesManaValuesOfExiledCards))
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: Amount::GreatestNotedThisTurn,
            toughness: Amount::Fixed(5),
        },
    ));
    let does = |name: &str, effect: Effect| {
        CardDefinition::instant(OracleId::new(name), name, "{0}").spell(vec![], effect)
    };
    let top = |face_down: bool| {
        let top = Objects::TopOfLibrary {
            of: PlayerRef::Controller,
            count: Box::new(Amount::Fixed(1)),
        };
        if face_down {
            Effect::ExileFaceDown(top)
        } else {
            Effect::exile(top)
        }
    };
    let mut token = CardDefinition::creature(OracleId::new("t"), "Big", "{9}", &["Giant"], 9, 9)
        .also_type(CardType::Artifact);
    token.is_token = true;
    let artifacts = || Objects::Matching(ObjectFilter::permanent().with_type(CardType::Artifact));
    let base = Scenario::new()
        .card_in_hand(P0, sergeant.clone())
        .card_in_hand(P0, does("Top", top(false)))
        .card_in_hand(P0, does("Hidden", top(true)))
        .card_in_hand(P0, does("Again", top(false)))
        .card_in_hand(
            P0,
            does(
                "Flicker",
                Effect::seq(vec![
                    Effect::exile(artifacts()).named("flickered"),
                    Effect::ReturnToHand(Objects::named("flickered")),
                ]),
            ),
        )
        .library(P0, &[SERRA_ANGEL, SERRA_ANGEL, BEAR_CUB, FOREST])
        .unknown_library(P1, 9)
        .permanent(P0, token)
        .build();
    let cast = |s: &GameState, name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap())
    };
    let power = |s: &GameState| {
        let it = s
            .permanents()
            .find(|o| o.card.name == "Test Sergeant")
            .unwrap();
        s.power(it.id).unwrap()
    };
    // Before it's there: not noted.
    let s = cast(&cast(&base, "Top"), "Test Sergeant");
    assert_eq!(power(&s), 0);
    // Face down, it has mana value 0.
    let s = cast(&s, "Hidden");
    assert_eq!(power(&s), 0);
    let s = cast(&s, "Again");
    assert_eq!(power(&s), 2, "Bear Cub");
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(power(&s), 0, "a new turn");

    // A card that has left exile is still noted; a token isn't a card.
    let relic = CardDefinition::artifact(OracleId::new("test-relic"), "Relic", "{4}");
    let s = Scenario::new()
        .permanent(P0, sergeant)
        .permanent(P0, relic)
        .add_to(&base);
    let s = cast(&s, "Flicker");
    assert!(s.exile.is_empty());
    assert_eq!(power(&s), 4);
}

/// Rule 607.2d: "all creatures with a name chosen for this" (Day of the
/// Moon): every name an ability of this permanent has chosen so far, not
/// only the last ("the chosen name").
#[test]
fn every_name_chosen_for_a_permanent_counts() {
    let moon = CardDefinition::enchantment(OracleId::new("test-moon"), "Moon", "{0}").with_ability(
        Ability::activated(
            vec![],
            vec![],
            Effect::seq(vec![
                Effect::ChooseCardName(EnterChoiceKind::CreatureCardName),
                Effect::Tap(Objects::Matching(
                    ObjectFilter::creature().any_name_chosen(),
                )),
            ]),
        ),
    );
    let s = Scenario::new()
        .permanent(P0, moon)
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let moon = s.find_on_battlefield_named(P0, "Moon").unwrap();
    let choosing = |s: &GameState, chosen: &str| {
        let s = activate(s, P0, moon, 0, vec![], Payment::default()).unwrap();
        name(&resolve_top(&s), P0, chosen)
    };
    let s = choosing(&s, "Bear Cub");
    let mut s = choosing(&s, "Savannah Lions");
    let (cub, bears) = (bf(&s, P1, &BEAR_CUB), bf(&s, P1, &GRIZZLY_BEARS));
    assert!(s.object(cub).unwrap().tapped);
    s.object_mut(cub).unwrap().tapped = false;
    let s = choosing(&s, "Hill Giant");
    let tapped = |id| s.object(id).unwrap().tapped;
    assert!(tapped(cub), "chosen first");
    assert!(tapped(bf(&s, P1, &HILL_GIANT)), "chosen last");
    assert!(!tapped(bears));
    let names = |filter: ObjectFilter| s.objects_matching(&filter, P0, Some(moon)).len();
    assert_eq!(names(ObjectFilter::creature().chosen_name()), 1);
    assert_eq!(names(ObjectFilter::creature().any_name_chosen()), 2);
}

/// Rules 607.2e / 205.3m: "whenever you cast a creature spell, note one of
/// its creature types that hasn't been noted for this": the caster picks,
/// with one left there's no question, with none nothing is noted; another
/// ability counts them.
#[test]
fn rule_607_2e_creature_types_noted() {
    let journal = CardDefinition::artifact(OracleId::new("test-journal"), "Journal", "{0}")
        .with_ability(Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Creature)),
            vec![],
            Effect::NoteCreatureTypeOf(Objects::Triggering),
        ))
        .with_ability(Ability::activated(
            vec![],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::NotedCreatureTypes,
                },
            },
        ));
    let creature = |name: &str, id: &'static str, types: &[&str]| {
        CardDefinition::creature(OracleId::new(id), name, "{0}", types, 1, 1)
    };
    let s = Scenario::new()
        .permanent(P0, journal)
        .card_in_hand(P0, creature("Druid", "test-druid", &["Elf", "Druid"]))
        .card_in_hand(P0, creature("Elder", "test-elder", &["Elf", "Druid"]))
        .card_in_hand(P0, creature("Third", "test-third", &["Druid", "Elf"]))
        .card_in_hand(
            P0,
            creature("Shifter", "test-shifter", &["Shapeshifter"])
                .with_keywords(&[Keyword::Changeling]),
        )
        .build();
    let journal = s.find_on_battlefield_named(P0, "Journal").unwrap();
    let noted = |s: &GameState| s.object(journal).unwrap().noted_types.clone();
    let go = |s: &GameState, card: &str| {
        let s = &resolve_stack(s);
        let card = s.find_in_hand_named(P0, card).unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap())
    };
    let s = go(&s, "Druid");
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P0, .. })
    ));
    assert_prompt_readable("noting a type", &s);
    assert!(
        apply(
            &s,
            GameAction::ChooseName {
                player: P0,
                name: "Goblin".into()
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = name(&s, P0, "Druid");
    assert_eq!(noted(&s), ["Druid"]);
    let s = go(&s, "Elder");
    assert!(s.pending.is_none(), "only Elf is left");
    assert_eq!(noted(&s), ["Druid", "Elf"]);
    let s = go(&s, "Third");
    assert_eq!(noted(&s).len(), 2, "nothing left to note");
    let s = name(&go(&s, "Shifter"), P0, "Goblin");
    assert_eq!(noted(&s), ["Druid", "Elf", "Goblin"]);
    let words = serde_json::to_string(&mtg_engine::queries::board_view(&s)).unwrap();
    assert!(
        words.contains("noted creature types: Druid, Elf and Goblin"),
        "{words}"
    );
    let s = resolve_top(
        &activate(
            &resolve_stack(&s),
            P0,
            journal,
            1,
            vec![],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 23);
}

/// Rule 607.2a: "until end of turn, you may play cards you own exiled with
/// this artifact" is an ability its controller has: "this artifact" is still
/// what gave it, in play or not.
#[test]
fn exiled_with_this_in_an_ability_a_player_is_given() {
    let music_box = CardDefinition::artifact(OracleId::new("test-box"), "Box", "{0}")
        .with_ability(
            Ability::activated(
                vec![Cost::PayLife(1)],
                vec![],
                Effect::ExileWithSource(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }),
            )
            .with_text("Exile the top card."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::may_play(
                    ObjectFilter::card_in_exile().you_own().exiled_with_source(),
                ))]),
            )
            .with_text("Until end of turn, you may play them."),
        );
    let s = Scenario::new()
        .permanent(P0, music_box)
        .exile(P0, &[ISLAND])
        .library(P0, &[FOREST])
        .build();
    let id = s.find_on_battlefield_named(P0, "Box").unwrap();
    let used = |s: &GameState, i| {
        resolve_top(&activate(s, P0, id, i, vec![], Payment::default()).unwrap())
    };
    let s = used(&s, 0);
    let plays = |s: &GameState, card: &OracleId| {
        let land = GameAction::play_land(P0, exiled(s, card)).build();
        apply(s, land, &ApplyFlags::NONE).is_ok()
    };
    assert!(!plays(&s, &FOREST));
    let s = used(&s, 1);
    assert!(plays(&s, &FOREST));
    assert!(!plays(&s, &ISLAND), "exiled by something else");
}
