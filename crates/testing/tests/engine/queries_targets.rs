//! Client queries about targets (`queries::target_options`): each "target"
//! of a spell or ability with its legal choices (rules 115, 601.2c-d,
//! 602.2b).

use crate::cards::ids::*;
use crate::common::*;
use crate::queries_common::*;
use mtg_engine::queries::{self, TargetQuery};
use mtg_engine::*;

#[test]
fn target_options_give_a_specs_number_of_targets() {
    // Wear Down: "Destroy target artifact or enchantment. If the gift was
    // promised, instead destroy two target artifacts and/or enchantments."
    let s = Scenario::new()
        .battlefield(P1, &named_all(&["Mind Stone", "Sol Ring"]))
        .hand(P0, &named_all(&["Wear Down"]))
        .build();
    let wear_down = in_hand(&s, "Wear Down");
    let promised = queries::target_options(&s, P0, &TargetQuery::spell(wear_down).gift(true))
        .expect("targets");
    assert_eq!(promised.len(), 1, "{promised:?}");
    assert_eq!(promised[0].max_count, Some(2));
    assert!(promised[0].exact);
    let not_promised =
        queries::target_options(&s, P0, &TargetQuery::spell(wear_down)).expect("targets");
    assert_eq!(not_promised[0].max_count, None);
    assert!(!not_promised[0].exact);
}

/// Rule 601.2c: a target's prompt asks for it in words, the number filled in.
#[test]
fn target_options_prompt_asks_for_the_target() {
    let s = Scenario::new()
        .hand(P0, &named_all(&["Lightning Bolt"]))
        .build();
    let bolt = in_hand(&s, "Lightning Bolt");
    let options = queries::target_options(&s, P0, &TargetQuery::spell(bolt)).expect("targets");
    assert_eq!(options[0].prompt, "Choose a target");
}

#[test]
fn a_divided_x_total_is_the_x_given() {
    // Hail of Arrows: "deals X damage divided as you choose among any
    // number of target attacking creatures."
    let s = Scenario::new()
        .hand(P0, &named_all(&["Hail of Arrows"]))
        .build();
    let hail = in_hand(&s, "Hail of Arrows");
    let with_x = queries::target_options(&s, P0, &TargetQuery::spell(hail).x(Some(3))).unwrap();
    assert_eq!(with_x[0].divide_total, Some(3));
    assert!(with_x[0].divide_x);
    let without = queries::target_options(&s, P0, &TargetQuery::spell(hail)).unwrap();
    assert_eq!(without[0].divide_total, None);
}

#[test]
fn an_exact_mana_value_reads_as_one_number() {
    // Spell Snare: "Counter target spell with mana value 2."
    let s = Scenario::new()
        .hand(P0, &named_all(&["Spell Snare"]))
        .build();
    let snare = in_hand(&s, "Spell Snare");
    let targets = queries::target_options(&s, P0, &TargetQuery::spell(snare)).unwrap();
    assert_eq!(targets[0].description, "target spell with mana value 2");
}

#[test]
fn a_token_target_says_token() {
    // A Killer Among Us: "... If target attacking creature token is the
    // chosen type, ..." (rule 111.1: a token, not a card).
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["A Killer Among Us"]))
        .build();
    let killer = s.battlefield[0];
    let targets = queries::target_options(&s, P0, &TargetQuery::ability(killer, 1)).unwrap();
    assert_eq!(targets[0].description, "target attacking creature token");
}

#[test]
fn a_bargain_cost_names_what_may_be_sacrificed() {
    // Torch the Tower: "Bargain (You may sacrifice an artifact,
    // enchantment, or token as you cast this spell.)" (rule 702.166a).
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Hedron Archive", "Mountain"]))
        .hand(P0, &named_all(&["Torch the Tower"]))
        .build();
    let torch = in_hand(&s, "Torch the Tower");
    let info = queries::cast_info(&s, torch, false).expect("cast info");
    let optional = info.optional_cost.expect("bargain");
    assert_eq!(
        optional.description,
        "sacrifice an artifact or enchantment or token you control"
    );
}

#[test]
fn target_options_say_which_specs_are_one_word_target() {
    // Pull Through the Weft: "Return up to two target nonland permanent
    // cards ..., then return up to two target land cards ...": two
    // instances of "target" (rule 115.3), two specs each.
    let s = Scenario::new()
        .battlefield(P0, &every_color_of_mana())
        .hand(P0, &named_all(&["Pull Through the Weft"]))
        .graveyard(P0, &named_all(&["Grizzly Bears", "Forest", "Island"]))
        .build();
    let weft = in_hand(&s, "Pull Through the Weft");
    let targets = queries::target_options(&s, P0, &TargetQuery::spell(weft)).unwrap();
    let words: Vec<usize> = targets.iter().map(|t| t.word).collect();
    assert_eq!(words, vec![0, 0, 1, 1]);
    // One land in both of the second word's specs is refused (115.3).
    let gy = s.player(P0).graveyard.clone();
    let cast =
        |targets: Vec<Target>| auto_paid(&s, GameAction::cast(P0, weft).targets(targets).build());
    let o = |i: usize| Target::Object(gy[i]);
    assert!(cast(vec![o(0), Target::Unchosen, o(1), o(2)]).is_ok());
    assert!(cast(vec![o(0), Target::Unchosen, o(1), o(1)]).is_err());
}

#[test]
fn a_modal_activated_ability_lists_its_modes_and_each_modes_targets() {
    // Lost Jitte: "Remove a charge counter from Lost Jitte: Choose one —
    // • Untap target land. • Target creature can't block this turn. • Put
    // a +1/+1 counter on equipped creature."
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Lost Jitte", "Forest"]))
        .battlefield(P1, &named_all(&["Grizzly Bears"]))
        .counters(
            P0,
            &named("Lost Jitte"),
            CounterKind::Named("charge".into()),
            1,
        )
        .build();
    let jitte = on_battlefield(&s, "Lost Jitte");
    let bears = s.find_on_battlefield(P1, &named("Grizzly Bears")).unwrap();
    let list = queries::abilities(&s, jitte, None);
    let ability = list
        .iter()
        .find(|a| !a.modes.is_empty())
        .unwrap_or_else(|| panic!("a modal ability: {list:?}"));
    let targets: Vec<usize> = ability.modes.iter().map(|m| m.targets).collect();
    assert_eq!(targets, vec![1, 1, 0]);
    let options = queries::target_options(
        &s,
        P0,
        &TargetQuery::ability(jitte, ability.index).mode(Some(1)),
    )
    .unwrap();
    assert!(
        options[0].legal.contains(&Target::Object(bears)),
        "{options:?}"
    );
    let next = apply(
        &s,
        GameAction::activate(P0, jitte, ability.index)
            .mode(1)
            .targets(vec![Target::Object(bears)])
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(next.is_ok(), "{next:?}");
    // A mode it doesn't have is an error.
    let wrong = queries::target_options(
        &s,
        P0,
        &TargetQuery::ability(jitte, ability.index).mode(Some(7)),
    );
    assert!(wrong.is_err());
}

#[test]
fn a_pending_trigger_lists_its_targets() {
    // Rule 603.3d: a triggered ability's targets are chosen as it's put on
    // the stack; with no source, `target_options` answers for it.
    let s = Scenario::new().build();
    assert!(
        queries::target_options(&s, P0, &TargetQuery::pending())
            .unwrap()
            .is_empty(),
        "no decision, no targets"
    );
}

/// Rule 601.2c: targets are chosen in order, so a spec described by an
/// earlier target ("destroy target land that player controls") lists its
/// options given the targets already chosen (`TargetQuery::chosen`).
#[test]
fn a_spec_bound_to_an_earlier_target_lists_options_given_it() {
    // The Fall of Kroog: "Choose target opponent. Destroy target land that
    // player controls. ..."
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Forest"]))
        .battlefield(P1, &named_all(&["Island"]))
        .hand(P0, &named_all(&["The Fall of Kroog"]))
        .build();
    let kroog = in_hand(&s, "The Fall of Kroog");
    let forest = s.find_on_battlefield(P0, &named("Forest")).unwrap();
    let island = s.find_on_battlefield(P1, &named("Island")).unwrap();
    let query = TargetQuery::spell(kroog).chosen(vec![Target::Player(P1)]);
    let options = queries::target_options(&s, P0, &query).unwrap();
    assert_eq!(options[0].legal, vec![Target::Player(P1)]);
    assert_eq!(options[1].legal, vec![Target::Object(island)]);
    assert!(!options[1].legal.contains(&Target::Object(forest)));
    assert!(!options[0].depends_on_earlier && options[1].depends_on_earlier);
}

/// Rule 601.2c: an earlier target may count the later ones ("up to X target
/// creatures, where X is the number of lands target opponent controls"): the
/// limit is known once it's chosen, and holds as the spell is cast.
#[test]
fn an_earlier_target_counts_the_later_ones() {
    let lands = Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .controlled_by_target(0),
        ),
        what: Aggregate::Count,
    };
    let id = OracleId::new("test-count");
    let card = CardDefinition::instant(id.clone(), "Test Count", "{0}").spell(
        vec![TargetSpec::opponent(), TargetSpec::creature().up_to(lands)],
        Effect::Tap(Objects::EachTarget),
    );
    let s = Scenario::new()
        .card_in_hand(P0, card)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, BEAR_CUB])
        .battlefield(P1, &named_all(&["Island", "Forest"]))
        .build();
    let spell = s.find_in_hand_named(P0, "Test Count").unwrap();
    let options = |chosen: Option<Vec<Target>>| {
        let query = TargetQuery::spell(spell);
        let query = match chosen {
            Some(chosen) => query.chosen(chosen),
            None => query,
        };
        queries::target_options(&s, P0, &query).unwrap()
    };
    let before = &options(None)[1];
    assert!(before.depends_on_earlier);
    assert_eq!(before.max_count, None, "not known yet");
    let after = &options(Some(vec![Target::Player(P1)]))[1];
    assert_eq!(after.max_count, Some(2));

    let cast_on = |n: usize| {
        let mut on = vec![Target::Player(P1)];
        on.extend(s.battlefield[..n].iter().map(|c| Target::Object(*c)));
        try_cast(&s, P0, &id, on, Payment::default())
    };
    assert!(cast_on(3).is_err(), "at most two");
    let s = resolve_top(&cast_on(2).unwrap());
    let tapped = |id: &&ObjectId| s.object(**id).unwrap().tapped;
    assert_eq!(s.battlefield.iter().filter(tapped).count(), 2);
}

/// Rule 601.2c: once the first of "two target creatures controlled by the
/// same player" (or "by different players") is chosen, only those that go
/// with it are offered as the second; with no such pair the spell can't be
/// cast.
#[test]
fn the_second_target_goes_with_the_first() {
    for same in [true, false] {
        let second = if same {
            TargetSpec::creature().same_controller_as(0)
        } else {
            TargetSpec::creature().different_controller_from(0)
        };
        let pair = CardDefinition::instant(OracleId::new("test-pair"), "Test Pair", "{0}").spell(
            vec![TargetSpec::creature(), second],
            Effect::Tap(Objects::Target(0)),
        );
        let start = |mine: &[OracleId], theirs: &[OracleId]| {
            let s = Scenario::new()
                .card_in_hand(P0, pair.clone())
                .battlefield(P0, mine)
                .battlefield(P1, theirs)
                .build();
            let card = s.find_in_hand_named(P0, "Test Pair").unwrap();
            (s, card)
        };
        let (s, card) = start(&[GRIZZLY_BEARS], &[HILL_GIANT, BEAR_CUB]);
        let on = |p, c: &OracleId| Target::Object(s.find_on_battlefield(p, c).unwrap());
        let giant = on(P1, &HILL_GIANT);
        let query = TargetQuery::spell(card).chosen(vec![giant]);
        let options = queries::target_options(&s, P0, &query).unwrap();
        assert!(options[1].depends_on_earlier);
        let want = if same {
            vec![giant, on(P1, &BEAR_CUB)]
        } else {
            vec![on(P0, &GRIZZLY_BEARS)]
        };
        assert_eq!(options[1].legal, want);
        let none = if same {
            start(&[GRIZZLY_BEARS], &[HILL_GIANT])
        } else {
            start(&[], &[HILL_GIANT, BEAR_CUB])
        };
        assert!(queries::cast_action(&none.0, none.1, false, None).is_none());
    }
}

/// Rule 115.3: where a text says "target" twice of the same things, each
/// question says which one it asks for.
#[test]
fn targets_asked_for_in_the_same_words_are_told_apart() {
    let which = |name: &str| -> Vec<Option<String>> {
        let s = Scenario::new().hand(P0, &named_all(&[name])).build();
        queries::target_options(&s, P0, &TargetQuery::spell(in_hand(&s, name)))
            .unwrap()
            .into_iter()
            .map(|o| o.which)
            .collect()
    };
    let said = |texts: &[&str]| -> Vec<Option<String>> {
        texts.iter().map(|t| Some(t.to_string())).collect()
    };
    assert_eq!(
        which("Dissection Practice"),
        said(&[
            "Target opponent loses 1 life and you gain 1 life.",
            "Up to one target creature gets +1/+1 until end of turn.",
            "Up to one target creature gets -1/-1 until end of turn.",
        ])
    );
    let trail = "Arc Trail deals 2 damage to any target and 1 damage to any other target.";
    assert_eq!(
        which("Arc Trail"),
        said(&[
            &format!("First target: {trail}"),
            &format!("Second target: {trail}"),
        ])
    );
    // One target, or two of different things.
    assert_eq!(which("Shock"), [None]);
    assert_eq!(which("Prey Upon"), [None, None]);
    // Both of "up to two target creature cards", whatever else the text says
    // about more of them.
    assert_eq!(which("Dewdrop Cure"), [None, None]);
}

/// Rules 601.2b-c: a spell whose cost names a creature type lists the types,
/// and its targets are of the type chosen; before that, of any.
#[test]
fn targets_of_the_type_chosen_for_the_cost() {
    let snare = CardDefinition::sorcery(OracleId::new("test-snare"), "Snare", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::ChooseCreatureType))
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().chosen_type())],
            Effect::ReturnToHand(Objects::EachTarget),
        );
    let s = Scenario::new()
        .card_in_hand(P0, snare)
        .battlefield(P0, &named_all(&["Grizzly Bears", "Hill Giant"]))
        .build();
    let id = s.find_in_hand_named(P0, "Snare").unwrap();
    let costs = queries::cast_info(&s, id, false).unwrap().costs;
    assert_eq!(costs[0].kind, queries::CostChoiceKind::CreatureType);
    let types = &costs[0].creature_types;
    assert_eq!(types[..3], ["Bear", "Giant", "Advisor"]);
    assert_eq!(types.iter().filter(|t| *t == "Bear").count(), 1);
    let legal = |chosen: Option<&str>| -> Vec<Target> {
        let query = TargetQuery::spell(id).creature_type(chosen.map(String::from));
        let options = queries::target_options(&s, P0, &query).unwrap();
        options[0].legal.clone()
    };
    let giant = Target::Object(on_battlefield(&s, "Hill Giant"));
    assert_eq!(legal(None).len(), 2);
    assert_eq!(legal(Some("Giant")), [giant]);
    assert!(legal(Some("Elf")).is_empty());
    let chosen = GameAction::cast(P0, id)
        .targets(vec![giant])
        .payment(Payment {
            additional: vec![AdditionalCost::CreatureType("Giant".into())],
            ..Payment::default()
        })
        .build();
    assert!(apply(&s, chosen, &ApplyFlags::default()).is_ok());
}

/// Rule 601.2b: any creature type may be named, whatever creatures there
/// are, so a spell that asks for one can be cast without any.
#[test]
fn a_spell_naming_a_creature_type_is_castable_without_creatures() {
    let caller = CardDefinition::creature(
        OracleId::new("test-caller"),
        "Caller",
        "{0}",
        &["Human"],
        1,
        1,
    )
    .with_ability(Ability::AdditionalCost(Cost::ChooseCreatureType));
    let sorcery = CardDefinition::sorcery(OracleId::new("test-named"), "Named", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::ChooseCreatureType))
        .spell(vec![], Effect::gain_life(1));
    for card in [caller, sorcery] {
        let s = Scenario::new().card_in_hand(P0, card).build();
        let cards = queries::playable_cards(&s, P0).cards;
        assert_eq!(cards.len(), 1);
        assert!(apply(&s, cards[0].action.clone(), &ApplyFlags::default()).is_ok());
    }
}
