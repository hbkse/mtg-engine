//! Text-changing effects (rule 612): Mind Bend.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::effect::TextWord;
use mtg_engine::*;

fn mind_bend(s: &GameState, target: ObjectId, from: TextWord, to: TextWord) -> GameState {
    let s = resolve_top(&cast(
        s,
        P0,
        &MIND_BEND,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChangeText { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a text change choice, got {:?}", s.pending);
    };
    let i = options
        .iter()
        .position(|o| *o == (from.clone(), to.clone()))
        .unwrap();
    option(&s, P0, i)
}

#[test]
fn mind_bend_changes_a_color_word_in_an_ability() {
    // Wilt-Leaf Liege: "Other white creatures you control get +1/+1" becomes
    // "other red creatures"; its "other green creatures" is untouched.
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P0, &[WILT_LEAF_LIEGE, SAVANNAH_LIONS, FRENZIED_GOBLIN])
        .hand(P0, &[MIND_BEND])
        .build();
    let liege = s.find_on_battlefield(P0, &WILT_LEAF_LIEGE).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let goblin = s.find_on_battlefield(P0, &FRENZIED_GOBLIN).unwrap();
    assert_eq!(s.power(lions), Some(3));
    let s = mind_bend(
        &s,
        liege,
        TextWord::Color(Color::White),
        TextWord::Color(Color::Red),
    );
    assert_eq!(s.power(lions), Some(2), "no longer boosted");
    assert_eq!(s.power(goblin), Some(2), "red creatures are now");
    // Rule 612.2: its name and its own colors aren't text that changes.
    let liege_now = s.characteristics(liege).unwrap();
    assert_eq!(liege_now.name, "Wilt-Leaf Liege");
    assert!(liege_now.colors.contains(&Color::White));
}

#[test]
fn mind_bend_changes_a_basic_land_type_in_the_type_line() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P1, &[SWAMP])
        .hand(P0, &[MIND_BEND])
        .build();
    let swamp = s.find_on_battlefield(P1, &SWAMP).unwrap();
    let s = mind_bend(
        &s,
        swamp,
        TextWord::BasicLandType("Swamp".into()),
        TextWord::BasicLandType("Island".into()),
    );
    let chars = s.characteristics(swamp).unwrap();
    assert_eq!(chars.subtypes, vec!["Island".to_string()]);
    assert_eq!(chars.name, "Swamp", "rule 612.2: never the name");
}

/// Rules 612.1 / 611.2a / 514.2: a text-changing effect "until end of
/// turn" changes the text this turn only: Wilt-Leaf Liege's "other white
/// creatures" reads "other red creatures" until the cleanup step.
#[test]
fn a_text_change_until_end_of_turn() {
    let doctoring =
        CardDefinition::sorcery(OracleId::new("test-doctoring"), "Test Doctoring", "{0}").spell(
            vec![TargetSpec::permanent()],
            Effect::change_text_until_end_of_turn(Objects::Target(0), None),
        );
    let s = Scenario::new()
        .battlefield(P0, &[WILT_LEAF_LIEGE, SAVANNAH_LIONS, FRENZIED_GOBLIN])
        .card_in_hand(P0, doctoring)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let liege = s.find_on_battlefield(P0, &WILT_LEAF_LIEGE).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let goblin = s.find_on_battlefield(P0, &FRENZIED_GOBLIN).unwrap();
    let card = s.find_in_hand_named(P0, "Test Doctoring").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(liege)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChangeText { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a text change choice, got {:?}", s.pending);
    };
    assert_eq!(options.len(), 40, "color words or basic land types");
    let i = options
        .iter()
        .position(|o| *o == (TextWord::Color(Color::White), TextWord::Color(Color::Red)))
        .unwrap();
    let s = option(&s, P0, i);
    assert_eq!(s.power(lions), Some(2));
    assert_eq!(s.power(goblin), Some(2));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.power(lions), Some(3), "white again after the turn");
    assert_eq!(s.power(goblin), Some(1));
}

/// Rules 612.1 / 612.2: a text change limited to one kind of word offers
/// only replacements of that kind (Sleight of Mind: color words; Magical
/// Hack: basic land types).
#[test]
fn a_text_change_limited_to_one_kind_of_word() {
    for (card, colors) in [(SLEIGHT_OF_MIND, true), (MAGICAL_HACK, false)] {
        let s = Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .mana(P0, ManaType::Blue, 1)
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &card,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        ));
        let Some(Decision::EffectChoice {
            choice: EffectChoice::ChangeText { options, .. },
            ..
        }) = &s.pending
        else {
            panic!("expected a text change choice, got {:?}", s.pending);
        };
        assert_eq!(options.len(), 20);
        assert!(
            options
                .iter()
                .all(|(from, _)| matches!(from, TextWord::Color(_)) == colors)
        );
    }
}

/// Rules 612.2 / 702.14a: the land type in a landwalk ability is a word like
/// any other: "swampwalk" becomes "islandwalk" (Magical Hack), and so does
/// the one an effect names ("creatures with swampwalk can be blocked as
/// though they didn't have swampwalk").
#[test]
fn a_changed_land_type_changes_landwalk() {
    let wall = CardDefinition::enchantment(OracleId::new("test-wall"), "Wall", "{0}").with_ability(
        Ability::Static(Restriction::can_be_blocked_as_though_without(
            Keyword::Swampwalk,
        )),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BOG_WRAITH])
        .battlefield(P1, &[SWAMP, GRIZZLY_BEARS])
        .permanent(P1, wall)
        .mana(P0, ManaType::Blue, 1)
        .hand(P0, &[MAGICAL_HACK])
        .build();
    let wraith = s.find_on_battlefield(P0, &BOG_WRAITH).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let hack = |target: ObjectId| {
        let s = resolve_top(&cast(
            &s,
            P0,
            &MAGICAL_HACK,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        let Some(Decision::EffectChoice {
            choice: EffectChoice::ChangeText { options, .. },
            ..
        }) = &s.pending
        else {
            panic!("expected a text change choice, got {:?}", s.pending);
        };
        let word = |w: &str| TextWord::BasicLandType(w.into());
        let i = options
            .iter()
            .position(|o| *o == (word("Swamp"), word("Island")))
            .unwrap();
        option(&s, P0, i)
    };
    let blockable = |s: &GameState| {
        let s = attack(&to_declare_attackers(s), P0, &[wraith], P1);
        try_declare_blocks(&to_declare_blockers(&s), P1, &[(bears, wraith)]).is_ok()
    };
    assert!(blockable(&s), "the enchantment lifts swampwalk");
    let hacked = hack(wraith);
    assert!(hacked.has_keyword(wraith, Keyword::Islandwalk));
    assert!(!hacked.has_keyword(wraith, Keyword::Swampwalk));
    let wall = s.find_on_battlefield_named(P1, "Wall").unwrap();
    assert!(!blockable(&hack(wall)), "it lifts islandwalk now");
}

/// Rules 612.1 / 404.2 / 707.2: "as long as the top card of your graveyard
/// is a creature card, this creature has the full text of that card and has
/// the text ...": that card's name, mana cost, colors, types, abilities,
/// power and toughness, and the added ability. Its enters abilities don't
/// trigger as it changes, and a copy of it copies the shapeshifting text.
#[test]
fn rule_612_1_the_full_text_of_the_top_card_of_your_graveyard() {
    let own = || {
        Ability::activated(
            vec![],
            vec![],
            Effect::Discard {
                player: PlayerRef::Controller,
                count: Some(Amount::Fixed(1)),
            },
        )
        .with_text("Discard a card.")
    };
    let shifter = CardDefinition::creature(
        OracleId::new("test-shifter"),
        "Shifter",
        "{1}{U}",
        &["Shapeshifter"],
        0,
        1,
    )
    .with_ability(Ability::Static(
        StaticAbility::HasFullTextOfTopGraveyardCard {
            filter: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            with: vec![own()],
        },
    ))
    .with_ability(own());
    let greeter = |name: &'static str| {
        CardDefinition::creature(OracleId::new(name), name, "{3}{G}", &["Elf"], 3, 3)
            .with_keywords(&[Keyword::Trample])
            .with_ability(Ability::when_enters(Effect::gain_life(1)))
    };
    let clone = CardDefinition::instant(OracleId::new("test-clone"), "Clone", "{0}").spell(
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
        .permanent(P0, shifter)
        .graveyard(P0, &[FOREST])
        .card_in_graveyard(P0, greeter("Greeter"))
        .graveyard(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, clone)
        .card_in_hand(P0, greeter("Guest"))
        .build();
    let it = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Shifter")
        .unwrap();
    let now = |s: &GameState, id| s.characteristics(id).unwrap();
    let c = now(&s, it);
    assert_eq!(
        (c.name.as_str(), c.power, c.toughness, c.mana_value()),
        ("Greeter", Some(3), Some(3), 4)
    );
    assert_eq!(c.colors, [Color::Green]);
    assert_eq!(c.subtypes, ["Elf"]);
    assert!(s.has_keyword(it, Keyword::Trample));

    // The token copies the creature's own text, and enters while the Greeter
    // is still the top card, so as a Greeter (603.6a). Then the instant is
    // the top card, and both are Shifters again.
    let card = s.find_in_hand_named(P0, "Clone").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Object(it)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.stack.len(), 1, "the token entered as a Greeter");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    let token = *s.battlefield.iter().find(|id| **id != it).unwrap();
    for id in [it, token] {
        let c = now(&s, id);
        assert_eq!((c.name.as_str(), c.power), ("Shifter", Some(0)));
        assert!(!s.has_keyword(id, Keyword::Trample));
    }

    // Its own ability puts a creature card there.
    let i = ability_index(&s, it, "Discard a card.");
    let s = resolve_top(&activate(&s, P0, it, i, vec![], Payment::from_pool()).unwrap());
    let guest = s.player(P0).hand.first().copied();
    let s = match guest {
        Some(guest) => choose(&s, P0, vec![guest]),
        None => s,
    };
    for id in [it, token] {
        assert_eq!(now(&s, id).name, "Guest");
        ability_index(&s, id, "Discard a card.");
    }
    assert!(s.stack.is_empty(), "nothing entered");
    assert_eq!(s.player(P0).life, 21);
}

/// Swirl the Mists (612.1): every color word on spells and permanents is the
/// chosen one, those that arrive later included, until it leaves. Colors
/// themselves and mana symbols aren't color words (612.2).
#[test]
fn every_color_word_becomes_the_chosen_one() {
    let s = Scenario::new()
        .battlefield(P0, &[WILT_LEAF_LIEGE, SAVANNAH_LIONS, FRENZIED_GOBLIN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SWIRL_THE_MISTS, DOOM_BLADE, DISENCHANT])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let on = |s: &GameState, p, card: &OracleId| s.find_on_battlefield(p, card).unwrap();
    let lions = on(&s, P0, &SAVANNAH_LIONS);
    let goblin = on(&s, P0, &FRENZIED_GOBLIN);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let before = (s.power(lions), s.power(goblin));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWIRL_THE_MISTS,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EnterChoice { .. }) = &s.pending else {
        panic!("expected the color, got {:?}", s.pending)
    };
    let s = option(&s, P0, 3); // red
    assert_eq!(before, (Some(3), Some(1)));
    assert_eq!(s.power(lions), Some(2), "no longer named");
    // "Other green creatures" and "other white creatures" both say red.
    assert_eq!(s.power(goblin), Some(3));
    // Doom Blade: "destroy target nonred creature".
    let blade = |target| {
        try_cast(
            &s,
            P0,
            &DOOM_BLADE,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert!(blade(goblin).is_err());
    let s2 = resolve_top(&blade(bears).unwrap());
    assert!(s2.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let swirl = on(&s, P0, &SWIRL_THE_MISTS);
    let gone = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(swirl)],
        Payment::from_pool(),
    ));
    assert_eq!((gone.power(lions), gone.power(goblin)), before);
}

/// "As this creature enters, you may exchange its text box and another
/// creature's. At the beginning of your upkeep, you lose 3 life."
fn trader() -> CardDefinition {
    CardDefinition::creature(OracleId::new("test-trader"), "Trader", "{0}", &[], 5, 3)
        .with_ability(Ability::as_enters_may_choose_object(
            ObjectFilter::creature().other(),
            Effect::ExchangeTextBoxes {
                a: Objects::This,
                b: Objects::named("chosen"),
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::You),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(3),
                },
            )
            .with_text("At the beginning of your upkeep, you lose 3 life."),
        )
}

/// The trader cast by P0, its text box exchanged with `with`'s, if it's
/// said.
fn trade(s: &GameState, with: Option<ObjectId>) -> (GameState, ObjectId) {
    let s = Scenario::new().card_in_hand(P0, trader()).add_to(s);
    let card = s.find_in_hand_named(P0, "Trader").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let s = match &s.pending {
        Some(Decision::EnterChooseObject { .. }) => choose(&s, P0, with.into_iter().collect()),
        _ => s,
    };
    let trader = s.find_on_battlefield_named(P0, "Trader").unwrap();
    (s, trader)
}

/// Rules 612.5 / 701.12h: exchanging text boxes gives each creature the
/// other's rules text, and changes nothing else of either. An ability it
/// has gained isn't its text (612.3). It lasts (611.2a), whatever becomes of
/// the other.
#[test]
fn two_creatures_exchange_text_boxes() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let gift = CardDefinition::instant(OracleId::new("test-gift"), "Gift", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
    );
    let s = Scenario::new().card_in_hand(P0, gift).add_to(&s);
    let card = s.find_in_hand_named(P0, "Gift").unwrap();
    let targets = vec![Target::Object(angel)];
    let s = resolve_top(&cast_from(&s, P0, card, targets, Payment::default()).unwrap());
    let (declined, trader) = trade(&s, None);
    assert!(!declined.has_keyword(trader, Keyword::Flying));
    let (s, trader) = trade(&s, Some(angel));
    let has = |s: &GameState, id| {
        [Keyword::Flying, Keyword::Vigilance, Keyword::Trample].map(|k| s.has_keyword(id, k))
    };
    assert_eq!(has(&s, trader), [true, true, false]);
    assert_eq!(has(&s, angel), [false, false, true]);
    assert_eq!((pt(&s, trader), pt(&s, angel)), ((5, 3), (4, 4)));
    assert_eq!(s.characteristics(angel).unwrap().name, "Serra Angel");
    // Saved and loaded, it plays on.
    let json = serde_json::to_string(&s).unwrap();
    assert_eq!(serde_json::from_str::<GameState>(&json).unwrap(), s);
    // The upkeep trigger is the Angel's now: P1 loses the life.
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 17));
    // The Angel leaves: the trader keeps its text; the card is itself again.
    let kill = CardDefinition::instant(OracleId::new("test-kill"), "Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new().card_in_hand(P1, kill).add_to(&s);
    let card = s.find_in_hand_named(P1, "Kill").unwrap();
    let targets = vec![Target::Object(angel)];
    let s = resolve_top(&cast_from(&s, P1, card, targets, Payment::default()).unwrap());
    assert_eq!(has(&s, trader), [true, true, false]);
    let named = |id: &&ObjectId| s.object(**id).unwrap().card.name == "Serra Angel";
    let card = s.player(P1).graveyard.iter().find(named).unwrap();
    assert!(s.has_keyword(*card, Keyword::Flying));
}

/// Rule 707.2: exchanged text isn't copiable: a copy of either has its own
/// text, and a copy of the trader may exchange as it enters. Rule 701.12h:
/// a text box exchanged again is what it had become.
#[test]
fn a_copy_doesnt_have_exchanged_text() {
    let clone = CardDefinition::creature(OracleId::new("test-clone"), "Clone", "{0}", &[], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::creature(),
            except: Default::default(),
            then: None,
        }));
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .card_in_hand(P0, clone)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let (s, trader) = trade(&s, Some(angel));
    let card = s.find_in_hand_named(P0, "Clone").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let of_angel = choose(&s, P0, vec![angel]);
    let copy = *of_angel.battlefield.last().unwrap();
    assert!(of_angel.has_keyword(copy, Keyword::Flying));
    let s = choose(&s, P0, vec![trader]);
    let copy = s.pending.as_ref().map(|d| match d {
        Decision::EnterChooseObject { object, .. } => *object,
        other => panic!("{other:?}"),
    });
    // The copy takes the Angel's text back from the trader.
    let s = choose(&s, P0, vec![trader]);
    assert!(s.has_keyword(copy.unwrap(), Keyword::Flying));
    assert!(!s.has_keyword(trader, Keyword::Flying));
    let upkeep = |id| {
        s.abilities_of(id)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(_)))
    };
    assert!(upkeep(trader) && upkeep(angel) && !upkeep(copy.unwrap()));
}

/// Rules 208.2 / 604.3 / 613.4a: the ability that defines a creature's "*"
/// is in its text box: without it the "*" is 0, and the creature that has it
/// now takes its power and toughness from it. Rule 614.12a: an "as this
/// enters" ability it gets as it enters applies too. A static ability in it
/// affects others from its new place.
#[test]
fn exchanged_text_works_where_it_is_now() {
    let star = CardDefinition::creature(OracleId::new("test-star"), "Star", "{0}", &[], 0, 0)
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: Amount::Fixed(7),
                toughness: Amount::Fixed(7),
            },
        ));
    let star = CardDefinition {
        power: None,
        toughness: None,
        ..star
    };
    let s = Scenario::new()
        .permanent(P0, star)
        .battlefield(P0, &[WILT_LEAF_LIEGE, SAVANNAH_LIONS])
        .battlefield(P1, &[ADAPTIVE_AUTOMATON, SAVANNAH_LIONS])
        .build();
    let id = s.find_on_battlefield_named(P0, "Star").unwrap();
    let (traded, trader) = trade(&s, Some(id));
    assert_eq!(pt(&traded, trader), (7, 7));
    assert!(
        traded.find_on_battlefield_named(P0, "Star").is_none(),
        "0/0"
    );
    // Adaptive Automaton: "As this creature enters, choose a creature type."
    let automaton = bf(&s, P1, &ADAPTIVE_AUTOMATON);
    let (chosen, trader) = trade(&s, Some(automaton));
    let chosen = name(&chosen, P0, "Cat");
    assert_eq!(pt(&chosen, bf(&chosen, P0, &SAVANNAH_LIONS)).0, 4);
    assert_eq!(
        chosen
            .object(trader)
            .unwrap()
            .chosen_creature_type
            .as_deref(),
        Some("Cat")
    );
    // Wilt-Leaf Liege: "Other white creatures you control get +1/+1", for
    // whoever controls the creature with the text.
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[WILT_LEAF_LIEGE, SAVANNAH_LIONS])
        .build();
    let powers = |s: &GameState| [P0, P1].map(|p| s.power(bf(s, p, &SAVANNAH_LIONS)).unwrap());
    let before = powers(&s);
    let (s, _) = trade(&s, Some(bf(&s, P1, &WILT_LEAF_LIEGE)));
    assert_eq!(powers(&s), [before[0] + 1, before[1] - 1]);
}

/// Rule 612.6: a permanent with the full text of the top card of a graveyard
/// has that card's static abilities, though no card in play has them printed.
#[test]
fn the_text_of_a_card_in_a_graveyard_works_in_play() {
    let shifter = CardDefinition::creature(
        OracleId::new("test-mimic"),
        "Mimic",
        "{1}{U}",
        &["Shapeshifter"],
        0,
        1,
    )
    .with_ability(Ability::Static(
        StaticAbility::HasFullTextOfTopGraveyardCard {
            filter: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            with: vec![],
        },
    ));
    let scout =
        CardDefinition::creature(OracleId::new("test-scout"), "Scout", "{G}", &["Elf"], 1, 1)
            .with_ability(Ability::Static(StaticAbility::AdditionalLand));
    let lands = |on_top: bool| {
        let s = Scenario::new().permanent(P0, shifter.clone());
        let s = if on_top {
            s.card_in_graveyard(P0, scout.clone())
        } else {
            s
        };
        s.build().lands_allowed_per_turn(P0)
    };
    assert_eq!((lands(false), lands(true)), (1, 2));
}
