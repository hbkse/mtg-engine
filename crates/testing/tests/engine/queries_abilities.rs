//! Client queries about abilities and costs (`queries::abilities`, cost
//! choices, `mana_sources`, `auto_payment`, special actions): the choices
//! listed are ones `apply` accepts (rules 602.2, 118.3, 605, 116.2).

use crate::cards::ids::{LIGHTNING_BOLT, MOUNTAIN};
use crate::common::*;
use crate::queries_common::*;
use mtg_engine::mana::{ManaRestriction, ManaUnit};
use mtg_engine::mechanics::station::charge;
use mtg_engine::queries::{self, CostChoiceKind, FaceUpKind, TargetQuery};
use mtg_engine::*;

#[test]
fn a_cost_naming_x_lists_its_candidates_for_each_x() {
    // Sidisi: "{T}, Sacrifice a creature you control with mana value X
    // other than Sidisi: Return target creature card with mana value X
    // plus 1 from your graveyard to the battlefield."
    let s = Scenario::new()
        .battlefield(
            P0,
            &named_all(&[
                "Sidisi, Regent of the Mire",
                "Grizzly Bears",
                "Llanowar Elves",
            ]),
        )
        .graveyard(P0, &named_all(&["Centaur Courser", "Hill Giant"]))
        .build();
    let sidisi = on_battlefield(&s, "Sidisi, Regent of the Mire");
    let bears = on_battlefield(&s, "Grizzly Bears");
    let elves = on_battlefield(&s, "Llanowar Elves");
    let courser = s.find_in_graveyard(P0, &named("Centaur Courser")).unwrap();

    // X not announced yet: every creature that pays for some X, with the X.
    let list = queries::abilities(&s, sidisi, None);
    let ability = activated(&list);
    assert!(ability.has_x);
    let sacrifice = &ability.costs[0];
    assert_eq!(sacrifice.kind, CostChoiceKind::Sacrifice);
    assert_eq!(sacrifice.candidates.len(), 2, "{sacrifice:?}");
    for (id, x) in [(bears, 2), (elves, 1)] {
        let i = sacrifice
            .candidates
            .iter()
            .position(|c| *c == id)
            .expect("listed");
        assert_eq!(sacrifice.x_values[i], x, "{sacrifice:?}");
    }
    assert!(!sacrifice.candidates.contains(&sidisi), "other than Sidisi");

    // X = 2: only the Bears, and the targets have mana value 3.
    let list = queries::abilities(&s, sidisi, Some(2));
    let ability = activated(&list);
    assert_eq!(ability.costs[0].candidates, vec![bears]);
    let index = ability.index;
    let targets =
        queries::target_options(&s, P0, &TargetQuery::ability(sidisi, index).x(Some(2))).unwrap();
    assert_eq!(targets[0].legal, vec![Target::Object(courser)]);

    // And the engine accepts what the listing offers.
    let next = apply(
        &s,
        GameAction::activate(P0, sidisi, index)
            .x(2)
            .targets(vec![Target::Object(courser)])
            .payment(Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::default()
            })
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(next.is_ok(), "{next:?}");
}

#[test]
fn sacrificing_one_or_more_permanents_is_a_cost_choice() {
    // Radiant Lotus: "{T}, Sacrifice one or more artifacts: ..."
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Radiant Lotus", "Mind Stone", "Sol Ring"]))
        .build();
    let lotus = on_battlefield(&s, "Radiant Lotus");
    let stone = on_battlefield(&s, "Mind Stone");
    let ring = on_battlefield(&s, "Sol Ring");
    let list = queries::abilities(&s, lotus, None);
    let ability = activated(&list);
    let choice = &ability.costs[0];
    assert_eq!(choice.kind, CostChoiceKind::SacrificeAny, "{choice:?}");
    assert_eq!(choice.count, 1, "at least one");
    assert_eq!(choice.max, None, "no most");
    let mut candidates = choice.candidates.clone();
    candidates.sort();
    let mut all = vec![lotus, stone, ring];
    all.sort();
    assert_eq!(candidates, all, "Radiant Lotus may be among them");
    let next = apply(
        &s,
        GameAction::activate(P0, lotus, ability.index)
            .targets(vec![Target::Player(P0)])
            .payment(Payment {
                additional: vec![
                    AdditionalCost::Sacrifice(stone),
                    AdditionalCost::Sacrifice(ring),
                ],
                ..Payment::default()
            })
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(next.is_ok(), "{next:?}");
}

#[test]
fn a_tap_cost_beside_tap_symbol_does_not_list_the_source() {
    // Lathril: "{T}, Tap ten untapped Elves you control" (rule 602.2b:
    // Lathril is tapped by {T}, so it isn't one of the ten).
    let mut names = vec!["Lathril, Blade of the Elves"];
    names.extend(["Llanowar Elves"; 10]);
    let s = Scenario::new().battlefield(P0, &named_all(&names)).build();
    let lathril = on_battlefield(&s, "Lathril, Blade of the Elves");
    let list = queries::abilities(&s, lathril, None);
    let tap = &activated(&list).costs[0];
    assert_eq!(tap.candidates.len(), 10);
    assert!(!tap.candidates.contains(&lathril));
    assert_eq!(tap.description, "tap 10 untapped Elves you control");
}

#[test]
fn costs_naming_objects_are_paid_with_their_listed_candidates() {
    // Each activated ability's object costs answered from `abilities`
    // (each cost a different object, rule 118.3), the mana auto-paid.
    let activate_listed = |s: &GameState, name: &str, index: usize, targets: Vec<Target>| {
        let source = on_battlefield(s, name);
        let list = queries::abilities(s, source, None);
        let ability = list.iter().find(|a| a.index == index).expect("the ability");
        let mut additional: Vec<AdditionalCost> = vec![];
        let mut used: Vec<ObjectId> = vec![];
        for choice in &ability.costs {
            let picked: Vec<ObjectId> = choice
                .candidates
                .iter()
                .copied()
                .filter(|c| !used.contains(c))
                .take(choice.count)
                .collect();
            used.extend(picked.iter().copied());
            match choice.kind {
                CostChoiceKind::Sacrifice => additional.push(AdditionalCost::Sacrifice(picked[0])),
                CostChoiceKind::Discard => additional.push(AdditionalCost::Discard(picked[0])),
                CostChoiceKind::Exile => additional.push(AdditionalCost::Exile(picked[0])),
                CostChoiceKind::Tap => additional.push(AdditionalCost::Tap(picked)),
                other => panic!("{name}: {other:?}"),
            }
        }
        let action = GameAction::activate(P0, source, index)
            .targets(targets)
            .payment(Payment {
                additional,
                ..Payment::default()
            })
            .build();
        if let Err(e) = auto_paid(s, action) {
            panic!("{name}: {e}");
        }
    };
    let caribou = CardDefinition::creature_token("Caribou", &[Color::White], &["Caribou"], 0, 1);
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Plains"]))
        .attached(P0, &named("Caribou Range"), P0, &named("Plains"))
        .permanent(P0, caribou)
        .build();
    activate_listed(&s, "Caribou Range", 2, vec![]);
    let mut names = vec!["Swamp"];
    names.extend(["Shadowborn Apostle"; 6]);
    let s = Scenario::new().battlefield(P0, &named_all(&names)).build();
    activate_listed(&s, "Shadowborn Apostle", 0, vec![]);
    let s = Scenario::new()
        .battlefield(
            P0,
            &named_all(&[
                "Swamp",
                "Bubbling Cauldron",
                "Festering Newt",
                "Grizzly Bears",
            ]),
        )
        .build();
    activate_listed(&s, "Bubbling Cauldron", 0, vec![]);
    activate_listed(&s, "Bubbling Cauldron", 1, vec![]);
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Ronin, Shadow Stalker"]))
        .attached(
            P0,
            &named("Short Sword"),
            P0,
            &named("Ronin, Shadow Stalker"),
        )
        .battlefield(P1, &named_all(&["Grizzly Bears"]))
        .build();
    let bears = s.find_on_battlefield(P1, &named("Grizzly Bears")).unwrap();
    activate_listed(&s, "Ronin, Shadow Stalker", 1, vec![Target::Object(bears)]);
    let s = Scenario::new()
        .battlefield(
            P0,
            &named_all(&["Swamp", "Key to the Side-Door", "Kethis, the Hidden Hand"]),
        )
        .hand(P0, &named_all(&["Kethis, the Hidden Hand"]))
        .graveyard(
            P0,
            &named_all(&["Ronin, Shadow Stalker", "Kethis, the Hidden Hand"]),
        )
        .build();
    activate_listed(&s, "Key to the Side-Door", 1, vec![]);
    activate_listed(&s, "Kethis, the Hidden Hand", 1, vec![]);
    let mut names = vec!["Captivating Vampire"];
    names.extend(["Vampire Interloper"; 4]);
    let s = Scenario::new()
        .battlefield(P0, &named_all(&names))
        .battlefield(P1, &named_all(&["Grizzly Bears"]))
        .build();
    let bears = s.find_on_battlefield(P1, &named("Grizzly Bears")).unwrap();
    activate_listed(&s, "Captivating Vampire", 1, vec![Target::Object(bears)]);
    let mut names = vec!["Lathril, Blade of the Elves"];
    names.extend(["Llanowar Elves"; 10]);
    let s = Scenario::new().battlefield(P0, &named_all(&names)).build();
    activate_listed(&s, "Lathril, Blade of the Elves", 2, vec![]);
}

#[test]
fn ability_modes_read_as_their_oracle_bullets() {
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Lost Jitte"]))
        .build();
    let jitte = on_battlefield(&s, "Lost Jitte");
    let list = queries::abilities(&s, jitte, None);
    let ability = list
        .iter()
        .find(|a| !a.modes.is_empty())
        .unwrap_or_else(|| panic!("a modal ability: {list:?}"));
    let labels: Vec<&str> = ability
        .modes
        .iter()
        .map(|m| m.description.as_str())
        .collect();
    assert_eq!(
        labels,
        vec![
            "Untap target land.",
            "Target creature can't block this turn.",
            "Put a +1/+1 counter on equipped creature.",
        ]
    );
}

/// Passes priority, declining blocks, until `done`; P0 attacks P1 with
/// `attackers` when asked.
fn advance(s: &GameState, attackers: &[ObjectId], done: impl Fn(&GameState) -> bool) -> GameState {
    let mut s = s.clone();
    for _ in 0..100 {
        if done(&s) {
            return s;
        }
        let action = match s.pending.clone() {
            None => GameAction::pass(s.priority.expect("somebody has priority")),
            Some(Decision::DeclareAttackers { player }) => GameAction::declare_attackers(
                player,
                attackers
                    .iter()
                    .map(|a| AttackDeclaration {
                        attacker: *a,
                        target: AttackTarget::Player(P1),
                    })
                    .collect(),
            )
            .build(),
            Some(Decision::DeclareBlockers { player, .. }) => {
                GameAction::declare_blockers(player, vec![]).build()
            }
            other => panic!("unexpected decision {other:?}"),
        };
        s = act(&s, action);
    }
    panic!("never got there");
}

/// Each "activate only if" condition met, the auto-paid activation is
/// accepted; not met, the engine refuses (rule 602.5b).
#[test]
fn restricted_abilities_are_usable_once_their_condition_holds() {
    let activate = |s: &GameState, source: ObjectId, index: usize, targets: Vec<Target>| {
        auto_paid(
            s,
            GameAction::activate(P0, source, index)
                .targets(targets)
                .build(),
        )
    };
    // Weathered Wayfarer: "only if an opponent controls more lands".
    for (their_lands, legal) in [(2, true), (1, false)] {
        let s = Scenario::new()
            .battlefield(P0, &named_all(&["Plains", "Weathered Wayfarer"]))
            .battlefield(P1, &named_all(&vec!["Forest"; their_lands]))
            .library(P0, &named_all(&["Forest"]))
            .build();
        let wayfarer = on_battlefield(&s, "Weathered Wayfarer");
        let i = ability_starting(&s, wayfarer, "{W}, {T}");
        assert_eq!(activate(&s, wayfarer, i, vec![]).is_ok(), legal);
    }
    // Haunted Plate Mail: "only if you control no creatures".
    for (creatures, legal) in [(vec![], true), (vec!["Grizzly Bears"], false)] {
        let mut names = vec!["Haunted Plate Mail"];
        names.extend(creatures);
        let s = Scenario::new().battlefield(P0, &named_all(&names)).build();
        let mail = on_battlefield(&s, "Haunted Plate Mail");
        let i = ability_starting(&s, mail, "{0}");
        assert_eq!(activate(&s, mail, i, vec![]).is_ok(), legal);
    }
    // Vivien's Jaguar, from the graveyard: "only if you control a Vivien
    // planeswalker".
    for (vivien, legal) in [(vec!["Vivien Reid"], true), (vec![], false)] {
        let mut names = vec!["Forest", "Forest", "Forest"];
        names.extend(vivien);
        let s = Scenario::new()
            .battlefield(P0, &named_all(&names))
            .graveyard(P0, &named_all(&["Vivien's Jaguar"]))
            .build();
        let jaguar = s.player(P0).graveyard[0];
        let i = ability_starting(&s, jaguar, "{2}{G}");
        assert_eq!(activate(&s, jaguar, i, vec![]).is_ok(), legal);
    }
    // Blitzball: "only if an opponent was dealt combat damage by a
    // legendary creature this turn".
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Blitzball", "Adelbert Steiner"]))
        .library(P0, &named_all(&["Forest", "Forest"]))
        .build();
    let ball = on_battlefield(&s, "Blitzball");
    let steiner = on_battlefield(&s, "Adelbert Steiner");
    let i = ability_starting(&s, ball, "GOOOOAAAALLL!");
    assert!(activate(&s, ball, i, vec![]).is_err());
    let s = advance(&s, &[steiner], |s| {
        s.turn.step == Step::PostcombatMain && s.priority == Some(P0)
    });
    assert!(activate(&s, ball, i, vec![]).is_ok());
    // Baron Helmut Zemo's boast: "only if this creature attacked this
    // turn"; four Phages are sixteen black mana symbols.
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Baron Helmut Zemo"]))
        .graveyard(P0, &named_all(&["Phage the Untouchable"; 4]))
        .build();
    let zemo = on_battlefield(&s, "Baron Helmut Zemo");
    let i = ability_starting(&s, zemo, "Boast");
    let exile_all = |s: &GameState| {
        let additional = s
            .player(P0)
            .graveyard
            .iter()
            .map(|c| AdditionalCost::Exile(*c))
            .collect();
        auto_paid(
            s,
            GameAction::activate(P0, zemo, i)
                .payment(Payment {
                    additional,
                    ..Payment::default()
                })
                .build(),
        )
    };
    assert!(exile_all(&s).is_err(), "it hasn't attacked");
    let s = advance(&s, &[zemo], |s| {
        s.turn.step == Step::PostcombatMain && s.priority == Some(P0)
    });
    assert!(exile_all(&s).is_ok(), "{:?}", exile_all(&s));
    // The Darkness Crystal: "{4}{B}{B}, {T}: Put target creature card
    // exiled with The Darkness Crystal onto the battlefield".
    let s = Scenario::new()
        .battlefield(
            P0,
            &named_all(&[
                "The Darkness Crystal",
                "Mountain",
                "Swamp",
                "Swamp",
                "Island",
                "Island",
                "Island",
                "Island",
            ]),
        )
        .battlefield(P1, &named_all(&["Grizzly Bears"]))
        .hand(P0, &named_all(&["Lightning Bolt"]))
        .build();
    let bears = s.find_on_battlefield(P1, &named("Grizzly Bears")).unwrap();
    let bolt = in_hand(&s, "Lightning Bolt");
    let mountain = on_battlefield(&s, "Mountain");
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, bolt)
            .targets(vec![Target::Object(bears)])
            .payment(Payment::tap(&[mountain]))
            .build(),
    ));
    assert_eq!(s.exile.len(), 1, "the Bears, exiled with the Crystal");
    let exiled = s.exile[0];
    let crystal = on_battlefield(&s, "The Darkness Crystal");
    let i = ability_starting(&s, crystal, "{4}{B}{B}");
    let result = activate(&s, crystal, i, vec![Target::Object(exiled)]);
    assert!(result.is_ok(), "{result:?}");
}

/// Rule 302.6: a creature that came under its controller's control this
/// turn can't pay {T}, so it's no mana source, unless it has haste.
#[test]
fn a_summoning_sick_creature_is_no_mana_source() {
    let elf = |keywords: &[Keyword]| {
        CardDefinition::creature(OracleId::new("test-elf"), "Elf", "{G}", &["Elf"], 1, 1)
            .with_keywords(keywords)
            .with_ability(Ability::mana_ability(
                vec![Cost::Tap],
                Effect::add_mana(ManaType::Green),
            ))
    };
    for (keywords, listed) in [(vec![], 0), (vec![Keyword::Haste], 1)] {
        let mut s = Scenario::new().permanent(P0, elf(&keywords)).build();
        let id = s.find_on_battlefield_named(P0, "Elf").unwrap();
        assert_eq!(queries::mana_sources(&s, P0).len(), 1);
        s.object_mut(id).unwrap().summoning_sick = true;
        assert_eq!(queries::mana_sources(&s, P0).len(), listed);
    }
}

#[test]
fn a_mana_ability_adding_several_of_one_chosen_color_lists_the_colors() {
    // Redshift: "{T}: Add X mana of any one color, where X is Redshift's
    // power."
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Redshift, Rocketeer Chief"]))
        .build();
    let redshift = on_battlefield(&s, "Redshift, Rocketeer Chief");
    let sources = queries::mana_sources(&s, P0);
    let source = sources
        .iter()
        .find(|m| m.object == redshift)
        .expect("Redshift is a mana source");
    assert_eq!(source.options.len(), 5, "{source:?}");
}

#[test]
fn a_mana_ability_naming_its_own_colors_is_auto_paid_as_given() {
    // Thornvault Forager: "{T}, Forage: Add two mana in any combination of
    // colors."
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Thornvault Forager"]))
        .graveyard(
            P0,
            &named_all(&["Grizzly Bears", "Hill Giant", "Llanowar Elves"]),
        )
        .build();
    let forager = on_battlefield(&s, "Thornvault Forager");
    let mut additional = vec![AdditionalCost::ManaCombination {
        source: forager,
        ability: 1,
        mana: vec![ManaType::Green, ManaType::Red],
    }];
    additional.extend(
        s.player(P0)
            .graveyard
            .iter()
            .map(|c| AdditionalCost::Exile(*c)),
    );
    let action = GameAction::activate(P0, forager, 1)
        .payment(Payment {
            additional,
            ..Payment::default()
        })
        .build();
    assert!(apply(&s, action.clone(), &ApplyFlags::NONE).is_ok());
    let paid = queries::auto_payment(&s, &action).expect("paid");
    assert_eq!(paid, action, "nothing else to pay");
}

#[test]
fn a_tapped_permanents_mana_ability_that_doesnt_tap_it_is_a_mana_source() {
    // Rule 605.1a: Skirk Prospector's "Sacrifice a Goblin: Add {R}." can
    // be activated while it's tapped (its cost doesn't tap it); a tapped
    // Mountain's "{T}: Add {R}." can't.
    let s = Scenario::new()
        .battlefield_tapped(P0, &named_all(&["Skirk Prospector", "Mountain"]))
        .build();
    let prospector = on_battlefield(&s, "Skirk Prospector");
    let mountain = on_battlefield(&s, "Mountain");
    let sources = queries::mana_sources(&s, P0);
    let source = sources
        .iter()
        .find(|m| m.object == prospector)
        .unwrap_or_else(|| panic!("the Prospector is a source: {sources:?}"));
    assert!(!sources.iter().any(|m| m.object == mountain), "{sources:?}");
    // And it is activated as listed, sacrificing itself.
    let action = GameAction::activate(P0, prospector, source.ability)
        .payment(Payment {
            additional: vec![AdditionalCost::Sacrifice(prospector)],
            ..Payment::default()
        })
        .build();
    let after = apply(&s, action, &ApplyFlags::NONE).expect("activated while tapped");
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Red), 1);
}

#[test]
fn mana_sources_are_described_readably() {
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Forest", "Llanowar Elves"]))
        .build();
    let descriptions: Vec<String> = queries::mana_sources(&s, P0)
        .into_iter()
        .map(|m| m.description)
        .collect();
    assert_eq!(descriptions, vec!["{T}: Add {G}.", "{T}: Add {G}."]);
}

#[test]
fn turning_a_permanent_face_up_is_auto_paid() {
    let (s, face_down) = face_down_craghorn(3);
    // Rule 702.37e: its morph cost, {1}{R}{R}, from the three Mountains.
    let action = GameAction::turn_face_up(P0, face_down)
        .payment(Payment {
            alternative: Some(AlternativeCost::Morph),
            ..Payment::default()
        })
        .build();
    let next = auto_paid(&s, action).expect("turned face up");
    assert!(!next.object(face_down).unwrap().face_down);
}

#[test]
fn face_up_options_list_each_way_to_turn_a_permanent_face_up() {
    let (s, face_down) = face_down_craghorn(3);
    let options = queries::face_up_options(&s, P0);
    assert_eq!(options.len(), 1);
    assert_eq!(options[0].permanent, face_down);
    assert_eq!(options[0].kind, FaceUpKind::Morph);
    assert_eq!(options[0].alternative, Some(AlternativeCost::Morph));
    assert_eq!(options[0].cost, "{1}{R}{R}");
    assert!(options[0].payable);
    let (poor, face_down) = face_down_craghorn(2);
    let options = queries::face_up_options(&poor, P0);
    assert_eq!(options[0].permanent, face_down);
    assert!(!options[0].payable);
    // The other player has none to turn face up.
    assert!(queries::face_up_options(&s, P1).is_empty());
}

/// Rules 107.4f / 602.2b: an activation cost with a Phyrexian symbol: the
/// ability says how many it has, and `can_activate` / `auto_payment` pay
/// them with 2 life each when the mana isn't there (mana first when it is).
#[test]
fn phyrexian_symbols_in_an_activation_cost_may_be_paid_with_life() {
    let font = || {
        CardDefinition::artifact(OracleId::new("test-phyrexian"), "Phyrexian Font", "{2}")
            .with_ability(
                Ability::activated(
                    vec![Cost::Mana(ManaCost::parse("{1}{G/P}").unwrap())],
                    vec![],
                    Effect::gain_life(3),
                )
                .with_text("{1}{G/P}: You gain 3 life."),
            )
    };
    let position = |lands: &[OracleId], life: i32| {
        Scenario::new()
            .permanent(P0, font())
            .battlefield(P0, lands)
            .life(P0, life)
            .build()
    };
    let s = position(&[crate::cards::ids::PLAINS], 20);
    let id = s.find_on_battlefield_named(P0, "Phyrexian Font").unwrap();
    assert_eq!(queries::abilities(&s, id, None)[0].phyrexian, 1);
    assert!(queries::can_activate(&s, P0, id, 0));
    let action = queries::auto_payment(&s, &GameAction::activate(P0, id, 0).build()).unwrap();
    let GameAction::ActivateAbility { payment, .. } = &action else {
        panic!("{action:?}")
    };
    assert_eq!(payment.phyrexian_life, 1, "2 life for {{G/P}}");
    let s = resolve_top(&apply(&s, action, &ApplyFlags::NONE).unwrap());
    assert_eq!(s.player(P0).life, 21);

    // With a Forest, mana pays it.
    let s = position(&[crate::cards::ids::PLAINS, crate::cards::ids::FOREST], 20);
    let id = s.find_on_battlefield_named(P0, "Phyrexian Font").unwrap();
    let action = queries::auto_payment(&s, &GameAction::activate(P0, id, 0).build()).unwrap();
    let GameAction::ActivateAbility { payment, .. } = &action else {
        panic!("{action:?}")
    };
    assert_eq!(payment.phyrexian_life, 0);

    // Not enough life, and no green: it can't be activated.
    let s = position(&[crate::cards::ids::PLAINS], 1);
    let id = s.find_on_battlefield_named(P0, "Phyrexian Font").unwrap();
    assert!(!queries::can_activate(&s, P0, id, 0));
}

/// A legendary instant's text opens with a line of nothing but reminder text
/// (rule 207.2a): its label is the first line after it.
#[test]
fn a_label_passes_over_a_line_of_reminder_text() {
    let s = Scenario::new()
        .hand(P0, &named_all(&["Isildur's Fateful Strike"]))
        .build();
    let id = s
        .find_in_hand_named(P0, "Isildur's Fateful Strike")
        .unwrap();
    let label = &queries::abilities(&s, id, None)[0].label;
    assert!(label.starts_with("Destroy target creature."), "{label:?}");
}

/// An ability's label drops its reminder text (rule 207.2a: it has no
/// rules meaning) without leaving a gap before the punctuation after it.
#[test]
fn an_ability_label_drops_reminder_text_mid_sentence() {
    let text = "Whenever you get one or more {E} (energy counters), this creature gets +2/+2 until end of turn.";
    let card = CardDefinition::creature(
        OracleId::new("test-reminder-label"),
        "Reminder Tester",
        "{1}",
        &["Gremlin"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::gets_counters(Who::You, CounterKind::energy()),
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text(text),
    );
    let s = Scenario::new().permanent(P0, card).build();
    let id = s.permanents_controlled_by(P0)[0];
    let infos = queries::abilities(&s, id, None);
    assert_eq!(
        infos[0].label,
        "Whenever you get one or more {E}, this creature gets +2/+2 until end of turn."
    );
}

/// Rules 602.2b / 601.2g-h: an activation whose costs other than mana can't
/// be paid ("Pay {E}" with no energy, "tap an untapped creature you
/// control" naming none) is refused by `auto_payment` with `apply`'s
/// reason, decided once rather than for every choice among many mana
/// sources: every one fails the same way, so the search stops at once.
#[test]
fn auto_payment_refuses_unpayable_non_mana_costs_without_trying_every_source() {
    let rock = |i: usize| {
        CardDefinition::artifact(
            OracleId::new(format!("test-rock-{i}")),
            &format!("Rock {i}"),
            "{0}",
        )
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless])),
        ))
    };
    let activated = |name: &str, cost: Cost| {
        CardDefinition::artifact(OracleId::new(format!("test-{name}")), name, "{0}").with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{1}").unwrap()), Cost::Tap, cost],
                vec![],
                Effect::draw(1),
            )
            .with_text("Draw a card."),
        )
    };
    // Twelve mana sources no two alike: 4096 choices of sources.
    let mut scenario = Scenario::new()
        .permanent(P0, activated("Energy Engine", Cost::PayEnergy(1)))
        .permanent(
            P0,
            activated(
                "Tapping Engine",
                Cost::tap_matching(ObjectFilter::creature(), 1),
            ),
        );
    for i in 0..12 {
        scenario = scenario.permanent(P0, rock(i));
    }
    let s = scenario.build();
    for name in ["Energy Engine", "Tapping Engine"] {
        let engine = s.find_on_battlefield_named(P0, name).unwrap();
        let action = GameAction::activate(P0, engine, 0).build();
        let refused = mtg_engine::apply(&s, action.clone(), &ApplyFlags::NONE)
            .expect_err("the cost other than mana can't be paid")
            .to_string();
        // A generous cap: trying every choice of sources takes seconds even
        // here (and about a minute in a real position); deciding it once
        // takes a few `apply` calls.
        let started = std::time::Instant::now();
        assert_eq!(queries::auto_payment(&s, &action), Err(refused), "{name}");
        assert!(
            started.elapsed() < std::time::Duration::from_secs(2),
            "{name}: {:?}",
            started.elapsed()
        );
    }
}

/// Rules 602.1e / 602.2b: "for each mana in this ability's activation
/// cost, you may tap an untapped creature you control rather than pay that
/// mana" (Heirloom Epic): with too few lands, creatures tapped pay the
/// rest, and `can_activate` / `activation_action` say so.
#[test]
fn rule_602_1e_creatures_tapped_for_mana_count_for_can_activate() {
    use crate::cards::ids::*;
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                HEIRLOOM_EPIC,
                FOREST,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                SAVANNAH_LIONS,
            ],
        )
        .library(P0, &[FOREST; 3])
        .build();
    let epic = s.find_on_battlefield(P0, &HEIRLOOM_EPIC).unwrap();
    assert!(
        queries::can_activate(&s, P0, epic, 0),
        "can_activate finds it"
    );
    let found = queries::activation_action(&s, P0, epic, 0).expect("an activation");
    apply(&s, found, &ApplyFlags::NONE).expect("which apply accepts");
}

/// Rule 107.3c: "{X}, {T}: ... X is twice the mana value of that spell":
/// nothing is announced, and the action found pays for the spell it
/// targets.
#[test]
fn an_x_read_from_the_target_is_paid_by_the_action_found() {
    let mirror = CardDefinition::artifact(OracleId::new("test-mirror"), "Test Mirror", "{4}")
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{X}").unwrap())],
                vec![TargetSpec::object(ObjectFilter::spell())],
                Effect::counter(0),
            )
            .with_x_is(Amount::Scaled(
                Box::new(Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                }),
                2,
            )),
        );
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .permanent(P0, mirror)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Mirror").unwrap();
    let bolt = vec![Target::Player(P0)];
    let s = cast(&s, P1, &LIGHTNING_BOLT, bolt, Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    assert!(!queries::abilities(&s, me, None)[0].has_x);
    let found = queries::activation_action(&s, P0, me, 0).expect("an activation");
    let s = resolve_top(&act(&s, found));
    assert!(s.stack.is_empty());
    let untapped = s.permanents().filter(|o| o.controller == P0 && !o.tapped);
    assert_eq!(untapped.count(), 2, "the Mirror and one Mountain");
}

/// Rules 201.5a / 602.2b: the Equipment named in the costs of an ability it
/// grants ("Equipped creature has '{T}, Tap [this Equipment]: ...'") is what
/// the cost's choice offers, not another of the same name, and the ability is
/// offered while it can pay.
#[test]
fn a_cost_paid_with_the_object_that_granted_the_ability() {
    let costs: [fn(ObjectFilter) -> Cost; 2] =
        [Cost::SacrificeMatching, |f| Cost::tap_matching(f, 1)];
    for cost in costs {
        let rod = CardDefinition::equipment(OracleId::new("test-rod"), "Rod", "{0}", "{0}")
            .with_ability(Ability::Static(StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::activated(
                    vec![Cost::Tap, cost(ObjectFilter::permanent().granting_source())],
                    vec![],
                    Effect::gain_life(3),
                )),
            }));
        let s = Scenario::new()
            .permanent(P0, rod.clone())
            .permanent(P0, rod)
            .battlefield(P0, &[MOUNTAIN])
            .permanent(
                P0,
                CardDefinition::creature_token("Angler", &[], &["Human"], 1, 1),
            )
            .build();
        let rods = s.permanents_controlled_by(P0)[..2].to_vec();
        let angler = s.find_on_battlefield_named(P0, "Angler").unwrap();
        let equip = vec![Target::Object(angler)];
        let s = resolve_top(&activate(&s, P0, rods[1], 0, equip, Payment::default()).unwrap());
        let ability = &queries::abilities(&s, angler, None)[0];
        assert_eq!(ability.costs[0].candidates, [rods[1]]);
        let action = queries::activation_action(&s, P0, angler, 0).unwrap();
        let s = resolve_top(&apply(&s, action, &ApplyFlags::NONE).unwrap());
        assert_eq!(s.player(P0).life, 23);
    }
}

/// Rules 602.2b / 605.3a: a permanent's own mana pays for its other ability,
/// when nothing else does, unless that ability needs what the mana takes.
#[test]
fn a_permanent_pays_for_its_own_ability() {
    let den = |costs: Vec<Cost>| {
        CardDefinition::land(OracleId::new("test-den"), "Den")
            .with_ability(Ability::mana_ability(
                vec![Cost::Tap],
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless])),
            ))
            .with_ability(Ability::activated(costs, vec![], Effect::gain_life(1)))
    };
    let two = || Cost::Mana("{2}".parse().unwrap());
    let with = |costs: Vec<Cost>, mountains: usize| {
        Scenario::new()
            .permanent(P0, den(costs))
            .battlefield(P0, &vec![MOUNTAIN; mountains])
            .build()
    };
    let found = |s: &GameState| {
        let den = s.find_on_battlefield_named(P0, "Den").unwrap();
        let action = queries::activation_action(s, P0, den, 1)?;
        let after = apply(s, action, &ApplyFlags::NONE).unwrap();
        Some(after.object(den).unwrap().tapped)
    };
    assert_eq!(found(&with(vec![two()], 0)), None);
    assert_eq!(found(&with(vec![two()], 1)), Some(true));
    assert_eq!(found(&with(vec![two()], 2)), Some(false));
    assert_eq!(found(&with(vec![two(), Cost::Tap], 1)), None);
    assert_eq!(found(&with(vec![two(), Cost::Tap], 2)), Some(true));
}

/// Rules 601.2g-h / 602.2b / 118.3: mana is made before the ability's other
/// costs are paid. So a permanent tapped for mana can still be sacrificed for
/// the ability, and one gives counters for its mana, but it's neither tapped
/// nor sacrificed for both.
#[test]
fn a_permanent_makes_mana_for_what_it_pays_itself() {
    let charge = || CounterKind::Named("charge".into());
    let mana = |mut costs: Vec<Cost>, counters: bool| {
        if counters {
            costs.push(Cost::RemoveCounters {
                counter: charge(),
                count: 1,
            });
        }
        let made = ManaProduce::Fixed(vec![ManaType::Colorless; 3]);
        Ability::mana_ability(costs, Effect::produce(made))
    };
    let found = |mana: Ability, costs: Vec<Cost>, effect: Effect| {
        let relic = CardDefinition::artifact(OracleId::new("test-relic"), "Relic", "{3}")
            .with_ability(mana)
            .with_ability(Ability::activated(costs, vec![], effect));
        let s = Scenario::new()
            .permanent(P0, relic)
            .counters(P0, &OracleId::new("test-relic"), charge(), 1)
            .build();
        let relic = s.find_on_battlefield_named(P0, "Relic").unwrap();
        let action = queries::activation_action(&s, P0, relic, 1)?;
        Some(resolve_top(&apply(&s, action, &ApplyFlags::NONE).unwrap()))
    };
    let three = || Cost::Mana("{3}".parse().unwrap());
    let life = |s: Option<GameState>| s.map(|s| (s.player(P0).life, s.battlefield.len()));
    let gain = || Effect::gain_life(1);
    // Tapped for mana, then sacrificed.
    let cost = vec![three(), Cost::SacrificeThis];
    let tapped = found(mana(vec![Cost::Tap], false), cost.clone(), gain());
    assert_eq!(life(tapped), Some((21, 0)));
    let cost_too = vec![three(), Cost::Tap];
    let twice = found(mana(vec![Cost::Tap], false), cost_too.clone(), gain());
    assert_eq!(life(twice), None);
    // Its counter for mana, then tapped.
    let counter = found(mana(vec![], true), cost_too.clone(), gain());
    assert_eq!(life(counter), Some((21, 1)));
    // Sacrificed for mana: its ability still resolves (113.7a).
    let once = || mana(vec![Cost::Tap, Cost::SacrificeThis], false);
    assert_eq!(life(found(once(), vec![three()], gain())), Some((21, 0)));
    assert_eq!(life(found(once(), cost, gain())), None);
    assert_eq!(life(found(once(), cost_too, gain())), None);
    // But that isn't offered for what would then do nothing.
    let only_itself = Effect::seq(vec![Effect::pump_self(1, 1), Effect::Untap(Objects::This)]);
    assert_eq!(life(found(once(), vec![three()], only_itself)), None);
    let more = Effect::seq(vec![Effect::pump_self(1, 1), gain()]);
    assert_eq!(life(found(once(), vec![three()], more)), Some((21, 0)));
}

/// Rules 602.2b / 605.1b: a card in the game that adds mana of its own, but
/// none to a land's mana ability (Savage Ventmaw), doesn't get in the way of
/// paying with many lands that each make several colors.
#[test]
fn many_lands_pay_in_a_game_with_other_mana() {
    let mut s = Scenario::new().hand(P0, &named_all(&["Savage Ventmaw"]));
    for i in 0..12 {
        let id = OracleId::new(format!("test-land-{i}"));
        let any = ManaProduce::Choice {
            options: Color::ALL.map(ManaType::from_color).to_vec(),
            count: 1,
        };
        let mut land = CardDefinition::land(id, &format!("Land {i}"));
        for _ in 0..1 + i % 2 {
            land = land.with_ability(Ability::mana_ability(
                vec![Cost::Tap],
                Effect::produce(any.clone()),
            ));
        }
        s = s.permanent(P0, land);
    }
    let invoker = CardDefinition::creature_token("Invoker", &[], &["Elf"], 4, 3).with_ability(
        Ability::activated(
            vec![Cost::Mana("{11}{W}".parse().unwrap())],
            vec![],
            Effect::gain_life(1),
        ),
    );
    let s = s.permanent(P0, invoker).build();
    let invoker = s.find_on_battlefield_named(P0, "Invoker").unwrap();
    assert!(queries::activation_action(&s, P0, invoker, 0).is_some());
}

/// A land with a mana ability for each of these types.
fn land_for(i: usize, types: &[ManaType], snow: bool) -> CardDefinition {
    let id = OracleId::new(format!("test-land-{i}"));
    let mut land = CardDefinition::land(id, &format!("Land {i}"));
    if snow {
        land.supertypes.push(Supertype::Snow);
    }
    types.iter().fold(land, |land, kind| {
        land.with_ability(Ability::mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![*kind])),
        ))
    })
}

/// Rule 601.2g: a spell only two of many lands have the color for is found
/// to be castable wherever those are among them, and one only one land has
/// the color for isn't.
#[test]
fn the_right_lands_are_found_among_many() {
    let castable = |green: &[usize]| {
        let mut s = Scenario::new().hand(P0, &named_all(&["Craw Wurm"]));
        for i in 0..16 {
            let types: &[ManaType] = match green.contains(&i) {
                true => &[ManaType::Green],
                false => &[ManaType::White, ManaType::Blue],
            };
            s = s.permanent(P0, land_for(i, types, false));
        }
        let s = s.build();
        queries::can_cast(&s, s.player(P0).hand[0], false, None)
    };
    for green in [[0, 1], [7, 8], [14, 15]] {
        assert!(castable(&green), "{green:?}");
    }
    assert!(!castable(&[15]));
}

/// Rules 107.4, 601.2g-h: a payment is found exactly when some choice of one
/// mana from each land pays the cost.
#[test]
fn a_payment_is_found_whenever_there_is_one() {
    use ManaType::{Black, Blue, Colorless, Green, Red, White};
    let boards: [&[(&[ManaType], bool)]; 5] = [
        &[(&[White, Blue], false), (&[Blue], true), (&[Black], false)],
        &[
            (&[White, Blue], false),
            (&[White, Blue], false),
            (&[White, Blue], false),
            (&[White, Blue], false),
        ],
        &[
            (&[Red], true),
            (&[Red, Green], true),
            (&[Colorless, Green], false),
        ],
        &[
            (&[White, Black], false),
            (&[White, Red], false),
            (&[Black, Red], true),
            (&[Colorless], false),
        ],
        &[(&[Green, White, Blue], false), (&[Green, White], true)],
    ];
    let costs = [
        "{W}{U}",
        "{W}{W}",
        "{1}{U}{U}",
        "{S}{U}",
        "{S}{S}",
        "{S}{S}{S}",
        "{W/U}{W/U}{B}",
        "{2/W}{2/U}",
        "{2/B}{R}",
        "{C}{G}",
        "{C}{C}",
        "{C/G}{G}{R}",
        "{2}{R}{G}",
        "{3}{B}",
        "{W}{B}{R}{C}",
        "{B/R}{B/R}{R/W}{1}",
        "{4}",
        "{5}",
        "{X}{R}",
    ];
    let mut paid = 0;
    for board in boards {
        for text in costs {
            let cost: ManaCost = text.parse().unwrap();
            let mut s = Scenario::new();
            for (i, (types, snow)) in board.iter().enumerate() {
                s = s.permanent(P0, land_for(i, types, *snow));
            }
            let ability =
                Ability::activated(vec![Cost::Mana(cost.clone())], vec![], Effect::gain_life(1));
            let host = CardDefinition::creature_token("Host", &[], &["Elf"], 1, 1);
            let s = s.permanent(P0, host.with_ability(ability)).build();
            let host = s.find_on_battlefield_named(P0, "Host").unwrap();
            let x = cost.contains_x().then_some(2);
            let mut action = GameAction::activate(P0, host, 0);
            if let Some(x) = x {
                action = action.x(x);
            }
            let found = queries::auto_payment(&s, &action.build()).is_ok();
            // Each land's choice in turn.
            let ways: usize = board.iter().map(|(types, _)| types.len()).product();
            let by_hand = (0..ways).any(|mut way| {
                let units = board.iter().map(|(types, snow)| {
                    let kind = types[way % types.len()];
                    way /= types.len();
                    ManaUnit {
                        snow: *snow,
                        ..ManaUnit::plain(kind)
                    }
                });
                let mut pool = ManaPool {
                    units: units.collect(),
                };
                pool.pay(&cost, x.unwrap_or(0)).is_ok()
            });
            assert_eq!(found, by_hand, "{text} with {board:?}");
            paid += usize::from(found);
        }
    }
    assert!((20..75).contains(&paid), "{paid} of 95 can be paid");
}

/// Rules 605.1b, 106.12: among things that add to the mana of a permanent
/// tapped for mana, a payment is found exactly when some choice of lands,
/// each tapped one way, is accepted.
#[test]
fn a_payment_is_found_with_mana_added() {
    use ManaType::{Black, Blue, Colorless, Green, White};
    let land = || ObjectFilter::permanent().with_type(CardType::Land);
    let enchantment = |name: &str, ability: Ability| {
        let mut card = CardDefinition::creature_token(name, &[], &[], 0, 5);
        card.types = vec![CardType::Enchantment];
        card.power = None;
        card.toughness = None;
        card.with_ability(ability)
    };
    let when_tapped = |what: ObjectFilter, effect: Effect| {
        Ability::triggered(Trigger::TappedForMana(what), vec![], effect)
    };
    let of_any_type = || Effect::produce(ManaProduce::OneOfTypesProduced);
    let green = |n: usize| Effect::produce(ManaProduce::Fixed(vec![Green; n]));
    let twice = Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::tapped_for_mana(land().you_control()),
        instead: Instead::Double,
    });
    let snow = || land().supertype(Supertype::Snow);
    // Something to come adds nothing yet.
    let at_upkeep = Ability::triggered(
        Trigger::step_begins(Step::Upkeep, Who::Any),
        vec![],
        Effect::seq(vec![
            Effect::produce(ManaProduce::OneOfTypesProduced),
            Effect::grant_player_abilities(vec![twice.clone()]),
        ]),
    );
    let boards: [Vec<Ability>; 8] = [
        vec![when_tapped(land(), of_any_type())],
        vec![when_tapped(snow(), green(2))],
        vec![
            when_tapped(snow(), of_any_type()),
            when_tapped(land(), green(1)),
        ],
        vec![when_tapped(land().opponent_controls(), green(1))],
        vec![when_tapped(
            snow(),
            Effect::produce(ManaProduce::any_combination(Amount::Fixed(2))),
        )],
        vec![when_tapped(
            land(),
            Effect::seq(vec![of_any_type(), Effect::gain_life(1)]),
        )],
        vec![twice],
        vec![at_upkeep],
    ];
    let lands: [(&[ManaType], bool); 3] = [
        (&[White, Blue], false),
        (&[Black], true),
        (&[Colorless], false),
    ];
    let mut paid = 0;
    let mut asked = 0;
    for (board, abilities) in boards.iter().enumerate() {
        for text in [
            "{W}{W}",
            "{W}{U}",
            "{G}",
            "{G}{G}{B}",
            "{3}{U}",
            "{B}{B}",
            "{C}{C}{G}",
            "{5}",
            "{6}",
            "{R}",
            "{S}{S}",
            "{W/G}{W/G}{W/G}",
        ] {
            let mut s = Scenario::new();
            for (i, (types, snow)) in lands.iter().enumerate() {
                s = s.permanent(P0, land_for(i, types, *snow));
            }
            for (i, ability) in abilities.iter().enumerate() {
                s = s.permanent(P0, enchantment(&format!("Adder {i}"), ability.clone()));
            }
            let host = CardDefinition::creature_token("Host", &[], &["Elf"], 1, 1);
            let cost = Cost::Mana(text.parse().unwrap());
            let gain = Ability::activated(vec![cost], vec![], Effect::gain_life(1));
            let s = s.permanent(P0, host.with_ability(gain)).build();
            let host = s.find_on_battlefield_named(P0, "Host").unwrap();
            let action = GameAction::activate(P0, host, 0).build();
            let found = queries::auto_payment(&s, &action);
            if let Ok(found) = &found {
                assert!(apply(&s, found.clone(), &ApplyFlags::NONE).is_ok());
            }
            let names: Vec<String> = (0..lands.len()).map(|i| format!("Land {i}")).collect();
            let by_hand = paid_by_hand(&s, &names, |payment| {
                GameAction::activate(P0, host, 0).payment(payment).build()
            });
            assert_eq!(found.is_ok(), by_hand, "{text} on board {board}: {found:?}");
            paid += usize::from(by_hand);
            asked += 1;
        }
    }
    assert!((25..60).contains(&paid), "{paid} of {asked} can be paid");
}

/// Rules 605.1b, 607.5a: "whenever a land's ability causes you to add one or
/// more mana of the chosen color, add an additional one" adds to that color
/// alone, to its controller's mana, and nothing while no color is chosen. A
/// spell or ability the lands just pay for is found beside it all the same.
#[test]
fn a_payment_is_found_beside_mana_added_to_the_chosen_color() {
    use ManaType::{Black, Blue, Green, Red, White};
    let sun = || {
        CardDefinition::artifact(OracleId::new("test-sun"), "Sun", "{6}").with_ability(
            Ability::triggered(
                Trigger::CausesYouToAddManaOfChosenColor(
                    ObjectFilter::permanent().with_type(CardType::Land),
                ),
                vec![],
                Effect::produce(ManaProduce::ChosenColor {
                    count: Amount::Fixed(1),
                }),
            ),
        )
    };
    let basics = |n: usize| -> Vec<CardDefinition> {
        let kinds = [White, Blue, Black, Red, Green];
        let land = |i: usize| land_for(i, &[kinds[i % 5]], false);
        (0..n).map(land).collect()
    };
    let board = |lands: Vec<CardDefinition>, sun_of: PlayerId, color: Option<Color>, text: &str| {
        let mut s = Scenario::new();
        for land in lands {
            s = s.permanent(P0, land);
        }
        let host = CardDefinition::creature_token("Host", &[], &["Elf"], 1, 1);
        let cost = Cost::Mana(text.parse().unwrap());
        let gain = Ability::activated(vec![cost], vec![], Effect::gain_life(1));
        let s = s.permanent(sun_of, sun());
        let mut s = s.permanent(P0, host.with_ability(gain)).build();
        let sun = s.find_on_battlefield_named(sun_of, "Sun").unwrap();
        s.object_mut(sun).unwrap().chosen_color = color;
        let host = s.find_on_battlefield_named(P0, "Host").unwrap();
        (s, host)
    };
    for (sun_of, color, text, pays) in [
        (P1, Some(Color::White), "{8}{W}{W}", true),
        (P1, Some(Color::White), "{9}{W}{W}", false),
        (P0, None, "{8}{W}{W}", true),
        (P0, None, "{9}{W}{W}", false),
        (P0, Some(Color::White), "{10}{W}{W}", true),
        (P0, Some(Color::White), "{11}{W}{W}", false),
        (P0, Some(Color::White), "{W}{W}{W}{W}", true),
        (P0, Some(Color::White), "{U}{U}{U}", false),
    ] {
        let (s, host) = board(basics(10), sun_of, color, text);
        let can = queries::can_activate(&s, P0, host, 0);
        assert_eq!(can, pays, "{text} beside {sun_of:?}'s, {color:?} chosen");
    }
    // Beside a source of any color that costs mana itself, too.
    let stones = || {
        let costs = vec![
            Cost::Mana("{1}".parse().unwrap()),
            Cost::Tap,
            Cost::PayLife(1),
        ];
        let any = ManaProduce::Choice {
            options: Color::ALL.map(ManaType::from_color).to_vec(),
            count: 1,
        };
        CardDefinition::artifact(OracleId::new("test-stones"), "Stones", "{3}")
            .with_ability(Ability::mana_ability(costs, Effect::produce(any)))
    };
    for (sun_of, color) in [(P1, Some(Color::White)), (P0, None), (P0, Some(Color::Red))] {
        let mut sources = basics(10);
        sources.push(stones());
        let (s, host) = board(sources, sun_of, color, "{5}{W}{W}");
        let can = queries::can_activate(&s, P0, host, 0);
        assert!(can, "beside {sun_of:?}'s, {color:?} chosen");
    }
    // It isn't only about tapping: "a land's ability causes you to add".
    let given_up = CardDefinition::land(OracleId::new("test-given-up"), "Given up").with_ability(
        Ability::mana_ability(vec![Cost::SacrificeThis], Effect::add_mana(Green)),
    );
    let (s, host) = board(vec![given_up], P0, Some(Color::Green), "{G}{G}");
    assert!(queries::can_activate(&s, P0, host, 0));
}

/// Whether activating some of the mana abilities of these permanents of P0's,
/// one each at most and in this order, pays for the action.
fn paid_by_hand(
    s: &GameState,
    permanents: &[String],
    action: impl Fn(Payment) -> GameAction,
) -> bool {
    let sources = queries::mana_sources(s, P0);
    let mut ways: Vec<Payment> = vec![Payment::default()];
    for name in permanents {
        let id = s.find_on_battlefield_named(P0, name).unwrap();
        let mut tapped = vec![];
        for m in sources.iter().filter(|m| m.object == id) {
            let kinds = match m.options.is_empty() {
                true => vec![None],
                false => m.options.iter().copied().map(Some).collect(),
            };
            for mana_choice in kinds {
                let named = vec![];
                let way = queries::ManaWay { mana_choice, named };
                for way in queries::with_triggered_mana(s, P0, m, &[], way) {
                    tapped.extend(ways.iter().cloned().map(|mut p| {
                        let source = ManaSource::new(id, m.ability, way.mana_choice);
                        p.mana_sources.push(source);
                        p.additional.extend(way.named.clone());
                        p
                    }));
                }
            }
        }
        ways.extend(tapped);
    }
    ways.into_iter()
        .any(|payment| apply(s, action(payment), &ApplyFlags::NONE).is_ok())
}

/// Rules 106.6, 106.7, 602.2b: among mana that may be spent only on some
/// things, lands that make what others could, and sources that cost mana
/// themselves, a payment is found exactly when there is one.
#[test]
fn a_payment_is_found_among_uneven_sources() {
    use ManaType::{Blue, Colorless, Green, Red, White};
    let tap = |costs: Vec<Cost>, effect: Effect| Ability::mana_ability(costs, effect);
    let named = |name: &str, abilities: Vec<Ability>| {
        let card = CardDefinition::land(OracleId::new(format!("test-{name}")), name);
        abilities
            .into_iter()
            .fold(card, CardDefinition::with_ability)
    };
    let any = || ManaProduce::Choice {
        options: Color::ALL.map(ManaType::from_color).to_vec(),
        count: 1,
    };
    let only = |restriction: ManaRestriction, mana: ManaProduce| Effect::ProduceMana {
        mana,
        restriction: Some(restriction),
        rider: None,
        persistent: false,
    };
    let for_spells = || ManaRestriction {
        spells: Some(ObjectFilter::spell()),
        ..ManaRestriction::default()
    };
    let for_creatures = || ManaRestriction {
        abilities_of: Some(ObjectFilter::creature()),
        ..ManaRestriction::default()
    };
    let two = || Cost::Mana("{2}".parse().unwrap());
    let reflecting = ManaProduce::CouldProduce {
        of: Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        ),
        colors_only: false,
        count: Amount::Fixed(1),
    };
    let boards: Vec<Vec<CardDefinition>> = vec![
        vec![
            land_for(0, &[White, Blue], false),
            named(
                "Spells",
                vec![tap(vec![Cost::Tap], only(for_spells(), any()))],
            ),
            named(
                "Creatures",
                vec![tap(vec![Cost::Tap], only(for_creatures(), any()))],
            ),
        ],
        vec![
            land_for(0, &[Red], false),
            land_for(1, &[Colorless], true),
            named(
                "Reflecting",
                vec![tap(vec![Cost::Tap], Effect::produce(reflecting))],
            ),
        ],
        vec![
            land_for(0, &[White, Blue], false),
            named(
                "Colorless",
                vec![tap(vec![Cost::Tap], only(for_spells(), any()))],
            ),
            land_for(1, &[Green], false),
            named(
                "Filter",
                vec![
                    tap(vec![Cost::Tap], Effect::add_mana(Colorless)),
                    tap(
                        vec![two(), Cost::Tap],
                        Effect::produce(ManaProduce::Fixed(vec![Red, Red, Green])),
                    ),
                ],
            ),
        ],
        vec![
            named("Any", vec![tap(vec![Cost::Tap], Effect::produce(any()))]),
            named(
                "Not generic",
                vec![tap(
                    vec![Cost::Tap],
                    only(ManaRestriction::not_for_generic_costs(), any()),
                )],
            ),
            named(
                "Counting",
                vec![tap(
                    vec![Cost::Tap],
                    Effect::seq(vec![Effect::add_mana(Green), Effect::gain_life(1)]),
                )],
            ),
        ],
    ];
    let mut paid = 0;
    let mut asked = 0;
    for (n, board) in boards.iter().enumerate() {
        for text in [
            "{W}",
            "{G}",
            "{1}{G}",
            "{W}{U}",
            "{R}{R}",
            "{R}{R}{G}",
            "{2}",
            "{3}",
            "{4}",
            "{2}{R}",
            "{B}{G}",
            "{W/B}{R/G}",
            "{C}{R}",
            "{S}{R}{R}",
        ] {
            let mut s = Scenario::new();
            for land in board {
                s = s.permanent(P0, land.clone());
            }
            let host = CardDefinition::creature_token("Host", &[], &["Elf"], 1, 1);
            let cost = Cost::Mana(text.parse().unwrap());
            let gain = Ability::activated(vec![cost], vec![], Effect::gain_life(1));
            let s = s.permanent(P0, host.with_ability(gain)).build();
            let host = s.find_on_battlefield_named(P0, "Host").unwrap();
            let action = GameAction::activate(P0, host, 0).build();
            let found = queries::auto_payment(&s, &action);
            let names: Vec<String> = board.iter().map(|card| card.name.clone()).collect();
            let by_hand = paid_by_hand(&s, &names, |payment| {
                GameAction::activate(P0, host, 0).payment(payment).build()
            });
            assert_eq!(found.is_ok(), by_hand, "{text} on board {n}: {found:?}");
            paid += usize::from(by_hand);
            asked += 1;
        }
    }
    assert!((15..45).contains(&paid), "{paid} of {asked} can be paid");
}

/// Rules 106.12b, 605.1b, 608.2h: with every pair of these changing the mana
/// or adding to it, and mana counted as it's made, a payment is found exactly
/// when there is one.
#[test]
fn a_payment_is_found_when_the_mana_is_changed() {
    use ManaType::{Blue, Colorless, Green, Red, White};
    let land = || ObjectFilter::permanent().with_type(CardType::Land);
    let replacing = |event: ProposedEvent, instead: Instead| {
        Ability::Static(StaticAbility::Replace { event, instead })
    };
    let tapped = || ProposedEvent::tapped_for_mana(land());
    let one_of = |options: &[ManaType], amount: Option<u32>| Instead::ProducesType {
        options: options.to_vec(),
        amount,
    };
    let white_or_blue = ObjectFilter::permanent().supertype(Supertype::Snow);
    let changers: Vec<Ability> = vec![
        replacing(tapped(), Instead::Double),
        replacing(tapped(), one_of(&[Red, Green], Some(1))),
        replacing(
            tapped().producing_at_least(2),
            Instead::Produces(vec![Colorless]),
        ),
        replacing(
            tapped(),
            Instead::ProducesInsteadOf {
                from: White,
                to: Red,
            },
        ),
        replacing(
            ProposedEvent::ColoredManaAdded { by: Who::You },
            one_of(&[White], None),
        ),
        Ability::triggered(
            Trigger::TappedForMana(white_or_blue),
            vec![],
            Effect::add_mana(Green),
        ),
    ];
    let mana =
        |costs: Vec<Cost>, mana: ManaProduce| Ability::mana_ability(costs, Effect::produce(mana));
    let named = |name: &str, ability: Ability| {
        CardDefinition::land(OracleId::new(format!("test-{name}")), name).with_ability(ability)
    };
    let board = || {
        vec![
            land_for(0, &[White, Blue], true),
            named(
                "Counting",
                mana(
                    vec![Cost::Tap],
                    ManaProduce::Per {
                        mana: Blue,
                        filter: land().tapped(true),
                    },
                ),
            ),
            named(
                "Leaving",
                mana(
                    vec![Cost::SacrificeThis],
                    ManaProduce::Fixed(vec![White, Colorless]),
                ),
            ),
        ]
    };
    let names: Vec<String> = board().iter().map(|card| card.name.clone()).collect();
    let orders = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ]
    .map(|order| order.map(|i| names[i].clone()).to_vec());
    let (mut paid, mut asked) = (0, 0);
    for (n, first) in changers.iter().enumerate() {
        for (m, second) in changers.iter().enumerate().skip(n) {
            let mut s = Scenario::new();
            let mut lands = board();
            lands.rotate_left((n + m) % 3);
            for land in lands {
                s = s.permanent(P0, land);
            }
            let mut changer = CardDefinition::creature_token("Changer", &[], &["Elf"], 1, 1)
                .with_ability(first.clone());
            if m != n {
                changer = changer.with_ability(second.clone());
            }
            let costs = [
                "{G}",
                "{R}{R}",
                "{C}{C}",
                "{1}{W}",
                "{4}",
                "{G}{G}",
                "{W}{W}{W}",
                "{6}",
            ];
            for text in costs {
                let cost = Cost::Mana(text.parse().unwrap());
                changer = changer.with_ability(Ability::activated(
                    vec![cost],
                    vec![],
                    Effect::gain_life(1),
                ));
            }
            let s = s.permanent(P0, changer).build();
            let host = s.find_on_battlefield_named(P0, "Changer").unwrap();
            let before = 1 + usize::from(m != n);
            for (i, text) in costs.iter().enumerate() {
                let action = |payment| {
                    GameAction::activate(P0, host, before + i)
                        .payment(payment)
                        .build()
                };
                let found = queries::auto_payment(&s, &action(Payment::default()));
                let by_hand = orders.iter().any(|names| paid_by_hand(&s, names, action));
                assert_eq!(found.is_ok(), by_hand, "{text} with {n} and {m}: {found:?}");
                paid += usize::from(by_hand);
                asked += 1;
            }
        }
    }
    assert!((40..130).contains(&paid), "{paid} of {asked} can be paid");
}

/// Rule 106.6: a spell only the lands can pay for is found to be castable
/// among creatures whose mana can't be spent on it, and lands of any color
/// don't take a try for each of their colors.
#[test]
fn a_spell_is_castable_among_mana_for_other_things() {
    let any = || ManaProduce::Choice {
        options: Color::ALL.map(ManaType::from_color).to_vec(),
        count: 1,
    };
    let castable = |green: usize, of_any_color: usize| {
        let mut s = Scenario::new().hand(P0, &named_all(&["Craw Wurm"]));
        for i in 0..8 {
            let kind = if i < 8 - green {
                ManaType::Red
            } else {
                ManaType::Green
            };
            s = s.permanent(P0, land_for(i, &[kind], false));
        }
        for i in 8..8 + of_any_color {
            let id = OracleId::new(format!("test-land-{i}"));
            let land = CardDefinition::land(id, &format!("Land {i}"));
            let any = Ability::mana_ability(vec![Cost::Tap], Effect::produce(any()));
            s = s.permanent(P0, land.with_ability(any));
        }
        for i in 0..6 {
            let id = OracleId::new(format!("test-elf-{i}"));
            let restriction = ManaRestriction {
                abilities_of: Some(ObjectFilter::creature()),
                ..ManaRestriction::default()
            };
            let mana = Effect::ProduceMana {
                mana: any(),
                restriction: Some(restriction),
                rider: None,
                persistent: false,
            };
            let mut elf = CardDefinition::creature_token(&format!("Elf {i}"), &[], &["Elf"], 1, 1);
            elf.oracle_id = Some(id);
            s = s.permanent(
                P0,
                elf.with_ability(Ability::mana_ability(vec![Cost::Tap], mana)),
            );
        }
        let s = s.build();
        queries::can_cast(&s, s.player(P0).hand[0], false, None)
    };
    assert!(castable(2, 0));
    assert!(!castable(1, 0));
    assert!(castable(0, 6));
    assert!(!castable(0, 1));
}

/// Rule 605.1b: what adds mana to one land doesn't keep a payment from being
/// found, or found to be missing, among many others.
#[test]
fn many_lands_pay_with_mana_added_to_one() {
    let lands = |green: usize| {
        let mut s = Scenario::new().hand(P0, &named_all(&["Craw Wurm"]));
        for i in 0..14 {
            let types = [ManaType::White, ManaType::Blue];
            s = s.permanent(P0, land_for(i, &types, i == 7));
        }
        let mut adder = CardDefinition::creature_token("Adder", &[], &["Elf"], 1, 1);
        adder = adder.with_ability(Ability::triggered(
            Trigger::TappedForMana(ObjectFilter::permanent().supertype(Supertype::Snow)),
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green; green])),
        ));
        let s = s.permanent(P0, adder).build();
        queries::can_cast(&s, s.player(P0).hand[0], false, None)
    };
    assert!(lands(2));
    assert!(!lands(1));
}

/// Rule 106.12b: what replaces the mana of tapped lands doesn't keep a
/// payment from being found, or found to be missing, among many of them.
#[test]
fn many_lands_pay_with_replaced_mana() {
    let replacing = |instead: Instead| {
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::tapped_for_mana(ObjectFilter::permanent()),
            instead,
        })
    };
    let paid = |abilities: Vec<Ability>, cost: &str| {
        let spell = CardDefinition::sorcery(OracleId::new("test-hymn"), "Hymn", cost)
            .spell(vec![], Effect::gain_life(3));
        let mut s = Scenario::new().card_in_hand(P0, spell);
        for i in 0..14 {
            let types = [ManaType::White, ManaType::Blue];
            s = s.permanent(P0, land_for(i, &types, false));
        }
        let changer = CardDefinition::creature_token("Changer", &[], &["Elf"], 1, 1);
        let changer = abilities
            .into_iter()
            .fold(changer, CardDefinition::with_ability);
        let s = s.permanent(P1, changer).build();
        let action = GameAction::cast(P0, s.player(P0).hand[0]).build();
        queries::auto_payment(&s, &action)
    };
    let refused = |abilities: Vec<Ability>, cost: &str| {
        let why = paid(abilities, cost).expect_err(cost);
        assert!(!why.contains("too many"), "{cost}: {why}");
    };
    let any_color = || Instead::ProducesType {
        options: Color::ALL.map(ManaType::from_color).to_vec(),
        amount: Some(1),
    };
    paid(vec![replacing(any_color())], "{6}{B}{B}{R}").expect("one mana of any color each");
    refused(vec![replacing(any_color())], "{12}{B}{B}{R}");
    refused(vec![replacing(any_color())], "{2}{C}");
    paid(vec![replacing(Instead::Double)], "{24}{W}{W}").expect("two mana each");
    refused(vec![replacing(Instead::Double)], "{27}{W}{W}");
    refused(vec![replacing(Instead::Triple)], "{3}{G}");
    let colorless = || Instead::Produces(vec![ManaType::Colorless]);
    paid(vec![replacing(colorless())], "{12}{C}{C}").expect("one colorless mana each");
    refused(vec![replacing(colorless())], "{3}{W}");
    let red_for_white = Instead::ProducesInsteadOf {
        from: ManaType::White,
        to: ManaType::Red,
    };
    let both = || vec![replacing(red_for_white.clone()), replacing(Instead::Double)];
    paid(both(), "{20}{R}{R}{U}{U}").expect("two red or two blue mana each");
    refused(both(), "{2}{W}");
}

/// Rule 608.2h: a permanent whose mana is counted as it's made doesn't keep a
/// payment from being found, or found to be missing, among many lands; also
/// when tapping what pays for it changes the count.
#[test]
fn many_lands_pay_with_counted_mana() {
    let paid = |lands: usize, counted: ObjectFilter, spawn: bool, cost: &str| {
        let spell = CardDefinition::sorcery(OracleId::new("test-hymn"), "Hymn", cost)
            .spell(vec![], Effect::gain_life(3));
        let mut s = Scenario::new().card_in_hand(P0, spell);
        for i in 0..lands {
            let types = [ManaType::White, ManaType::Blue];
            s = s.permanent(P0, land_for(i, &types, false));
        }
        if spawn {
            let token = CardDefinition::creature_token("Spawn", &[], &["Spawn"], 0, 1);
            s = s.permanent(
                P0,
                token.with_ability(Ability::mana_ability(
                    vec![Cost::SacrificeThis],
                    Effect::add_mana(ManaType::Colorless),
                )),
            );
        }
        let counter = CardDefinition::creature_token("Counter", &[], &["Elf"], 1, 1);
        let count = Effect::produce(ManaProduce::Per {
            mana: ManaType::Green,
            filter: counted,
        });
        let counter = counter.with_ability(Ability::mana_ability(vec![Cost::Tap], count));
        let elf = CardDefinition::creature_token("Elf", &[], &["Elf"], 1, 1);
        let s = s.permanent(P0, counter).permanent(P0, elf).build();
        let action = GameAction::cast(P0, s.player(P0).hand[0]).build();
        queries::auto_payment(&s, &action)
    };
    let elves = || ObjectFilter::permanent().subtype("Elf");
    paid(14, elves(), false, "{14}{G}{G}").expect("{G} for each of two Elves");
    paid(14, elves(), true, "{3}{G}{G}").expect("{G} for each of two Elves");
    for cost in ["{3}{G}{G}{G}", "{17}", "{2}{R}"] {
        let why = paid(14, elves(), false, cost).expect_err(cost);
        assert!(!why.contains("too many"), "{cost}: {why}");
    }
    let tapped = ObjectFilter::permanent().tapped(true);
    paid(5, tapped, false, "{G}{G}{G}{G}{G}").expect("{G} for each permanent tapped before");
}

/// Rules 106.1 / 608.2h: how much mana an ability that counts something adds
/// may not be known before it's made, but of which type is, so among many
/// lands it's found at once not to pay for another type; and nothing done to
/// pay changes how many cards were drawn this turn.
#[test]
fn many_lands_and_counted_mana_of_another_type() {
    let paid = |count: Amount, spawn: bool, cost: &str| {
        let spell = CardDefinition::sorcery(OracleId::new("test-hymn"), "Hymn", cost)
            .spell(vec![], Effect::gain_life(3));
        let mut s = Scenario::new().card_in_hand(P0, spell);
        for i in 0..14 {
            let types = [ManaType::White, ManaType::Blue];
            s = s.permanent(P0, land_for(i, &types, false));
        }
        if spawn {
            let token = CardDefinition::creature_token("Spawn", &[], &["Spawn"], 0, 1);
            s = s.permanent(
                P0,
                token.with_ability(Ability::mana_ability(
                    vec![Cost::SacrificeThis],
                    Effect::add_mana(ManaType::Colorless),
                )),
            );
        }
        let counter = CardDefinition::creature_token("Counter", &[], &["Elf"], 1, 1);
        let mana = Effect::produce(ManaProduce::ChoiceCounted {
            options: vec![ManaType::Green],
            count,
        });
        let counter = counter.with_ability(Ability::mana_ability(vec![Cost::Tap], mana));
        let s = s.permanent(P0, counter).build();
        let action = GameAction::cast(P0, s.player(P0).hand[0]).build();
        queries::auto_payment(&s, &action)
    };
    let elves = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::permanent().subtype("Elf")),
        what: Aggregate::Count,
    };
    paid(elves(), true, "{3}{G}").expect("{G} for one Elf");
    paid(Amount::cards_drawn_this_turn(), false, "{14}").expect("the lands' mana");
    for (count, spawn, cost) in [
        (elves(), true, "{3}{R}{R}"),
        (Amount::cards_drawn_this_turn(), true, "{3}{R}{R}"),
        (Amount::cards_drawn_this_turn(), false, "{3}{R}{R}"),
        (Amount::cards_drawn_this_turn(), false, "{15}"),
        (Amount::cards_drawn_this_turn(), false, "{3}{G}"),
    ] {
        let why = paid(count, spawn, cost).expect_err(cost);
        assert!(!why.contains("too many"), "{cost}, {spawn}: {why}");
    }
}

/// Whether a spell with this cost and these keywords can be cast, among
/// fourteen different lands that each add {W} or {U} and these other
/// permanents, with a graveyard of three cards. (Trying every set of them
/// would take minutes.)
fn among_many_lands(cost: &str, keywords: &[Keyword], others: &[CardDefinition]) -> bool {
    let spell = CardDefinition::sorcery(OracleId::new("test-hymn"), "Hymn", cost)
        .with_keywords(keywords)
        .spell(vec![], Effect::gain_life(3));
    let mut s = Scenario::new().card_in_hand(P0, spell);
    for i in 0..14 {
        let types = [ManaType::White, ManaType::Blue];
        s = s.permanent(P0, land_for(i, &types, false));
    }
    for other in others {
        s = s.permanent(P0, other.clone());
    }
    let s = s.graveyard(P0, &[MOUNTAIN; 3]).build();
    queries::can_cast(&s, s.player(P0).hand[0], false, None)
}

/// Rules 702.51a / 702.66a / 702.126a: a card exiled for delve and an
/// artifact tapped for improvise pay for generic mana, and a creature tapped
/// for convoke for that or a mana of its color, so none of them is tried
/// among many lands for a color they lack.
#[test]
fn many_lands_and_what_pays_in_place_of_mana() {
    let of = |name: &str, color: Color| {
        let mut elf = CardDefinition::creature_token(name, &[color], &["Elf"], 1, 1);
        elf.name = name.into();
        elf
    };
    let creatures = [of("One", Color::Green), of("Another", Color::Black)];
    let rocks = ["Rock", "Stone", "Pebble"]
        .map(|name| CardDefinition::artifact(OracleId::new(name), name, "{1}"));
    use Keyword::{Convoke, Delve, Improvise};
    let pays = |cost: &str, keyword: Keyword| {
        let others = match keyword {
            Convoke => &creatures[..],
            Improvise => &rocks[..],
            _ => &[],
        };
        among_many_lands(cost, &[keyword], others)
    };
    for (cost, keyword, paid) in [
        ("{15}{W}{U}", Delve, true),
        ("{16}{W}{U}", Delve, false),
        ("{5}{B}", Delve, false),
        ("{15}{W}{U}", Improvise, true),
        ("{5}{B}", Improvise, false),
        ("{12}{W}{U}{B}{G}", Convoke, true),
        ("{5}{B}{G}", Convoke, true),
        ("{5}{B}{B}", Convoke, false),
        ("{5}{R}", Convoke, false),
    ] {
        assert_eq!(pays(cost, keyword), paid, "{cost} with {keyword:?}");
    }
}

/// Rules 118.12 / 508.1j / 702.170a / 702.132a: a cost paid as a spell
/// resolves, to attack, to plot a card or to help with a spell is refused at
/// once too when many lands lack a color it asks for, or are too few.
#[test]
fn many_lands_and_costs_other_than_a_spells() {
    let lands = |mut s: Scenario, player: PlayerId| {
        for i in 0..14 {
            let types = [ManaType::White, ManaType::Blue];
            s = s.permanent(player, land_for(i, &types, false));
        }
        s
    };
    let pays = |s: &GameState, action: &GameAction| {
        let paid = queries::auto_payment(s, action);
        if let Ok(paid) = &paid {
            apply(s, paid.clone(), &ApplyFlags::NONE).unwrap();
        }
        paid.is_ok()
    };
    for (cost, paid) in [
        ("{12}{W}{U}", true),
        ("{5}{B}", false),
        ("{13}{W}{U}", false),
    ] {
        let mana = ManaCost::parse(cost).unwrap();
        // "You may pay [cost]. If you do, you gain 3 life."
        let offer = CardDefinition::sorcery(OracleId::new("test-offer"), "Offer", "{0}").spell(
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: mana.clone(),
                    life: 0,
                },
                then: Some(Box::new(Effect::gain_life(3))),
                otherwise: None,
            },
        );
        let s = lands(Scenario::new().card_in_hand(P0, offer), P0).build();
        let card = s.player(P0).hand[0];
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        let pay = GameAction::PayCost {
            player: P0,
            payment: Some(Payment::default()),
        };
        assert_eq!(pays(&s, &pay), paid, "{cost} as a spell resolves");

        let toll = CardDefinition::enchantment(OracleId::new("test-toll"), "Toll", "{2}")
            .with_ability(Ability::Static(StaticAbility::cost_to_attack(
                ObjectFilter::creature(),
                Who::You,
                mana.clone(),
            )));
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[crate::cards::ids::GRIZZLY_BEARS])
            .permanent(P1, toll);
        let s = lands(s, P0).build();
        let attack = AttackDeclaration {
            attacker: s
                .find_on_battlefield(P0, &crate::cards::ids::GRIZZLY_BEARS)
                .unwrap(),
            target: AttackTarget::Player(P1),
        };
        let attack = GameAction::declare_attackers(P0, vec![attack]).build();
        assert_eq!(pays(&s, &attack), paid, "{cost} to attack");

        let plotted = CardDefinition::sorcery(OracleId::new("test-plot"), "Plotted", "{9}")
            .with_ability(Ability::plot(cost))
            .spell(vec![], Effect::gain_life(3));
        let s = lands(Scenario::new().card_in_hand(P0, plotted), P0).build();
        let plot = GameAction::plot(P0, s.player(P0).hand[0]).build();
        assert_eq!(pays(&s, &plot), paid, "{cost} to plot");
    }
    // The opponent's lands are too few, or there's a color neither has.
    for (cost, paid) in [("{17}{W}", true), ("{29}{W}", false), ("{17}{B}", false)] {
        let helped = CardDefinition::sorcery(OracleId::new("test-relay"), "Relay", cost)
            .with_ability(Ability::assist())
            .spell(vec![], Effect::gain_life(3));
        let s = lands(Scenario::new().card_in_hand(P0, helped), P0);
        let s = lands(s, P1).build();
        let card = s.player(P0).hand[0];
        assert_eq!(
            queries::can_cast(&s, card, false, None),
            paid,
            "{cost} with help"
        );
    }
}

/// Rules 106.1 / 607.2d: an ability that adds one thing or another, or mana
/// of its source's chosen color, or one of each color among some permanents,
/// makes only mana of the types that could be.
#[test]
fn many_lands_and_mana_the_board_settles() {
    let land = |name: &str, costs: Vec<Cost>, effect: Effect| {
        CardDefinition::land(OracleId::new(name), name)
            .with_ability(Ability::mana_ability(costs, effect))
    };
    let colorless = |n: usize| Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless; n]));
    let mine = land(
        "Test Mine",
        vec![Cost::Tap],
        Effect::if_else(
            Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::permanent().subtype("Tower")),
                    what: Aggregate::Count,
                },
                n: 1,
            },
            colorless(3),
            colorless(1),
        ),
    );
    // No color was chosen as it entered.
    let unchosen = land(
        "Test Haven",
        vec![Cost::Tap],
        Effect::produce(ManaProduce::ChosenColor { count: 1.into() }),
    );
    let vista = land(
        "Test Vista",
        vec![Cost::Mana("{1}".parse().unwrap()), Cost::Tap],
        Effect::produce(ManaProduce::EachColorAmong(
            ObjectFilter::permanent().with_type(CardType::Creature),
        )),
    );
    let elf = CardDefinition::creature_token("Elf", &[Color::Green, Color::Black], &["Elf"], 1, 1);
    let others = [mine, unchosen, vista, elf];
    for (cost, paid) in [
        ("{C}{W}{U}", true),
        ("{5}{G}{B}", true),
        ("{5}{R}", false),
        ("{5}{G}{G}", false),
        ("{5}{C}{C}", false),
    ] {
        assert_eq!(among_many_lands(cost, &[], &others), paid, "{cost}");
    }
}

/// Lands that do something besides adding mana ("This land deals 2 damage to
/// you") make mana of the types they say: many of them are found at once not
/// to pay for another.
#[test]
fn many_lands_that_do_more_than_add_mana() {
    let paid = |cost: &str| {
        let spell = CardDefinition::sorcery(OracleId::new("test-hymn"), "Hymn", cost)
            .spell(vec![], Effect::gain_life(3));
        let mut s = Scenario::new().card_in_hand(P0, spell);
        for i in 0..14 {
            let id = OracleId::new(format!("test-land-{i}"));
            let mana = ManaProduce::Choice {
                options: vec![ManaType::White, ManaType::Blue],
                count: 1,
            };
            let effect = Effect::seq(vec![Effect::produce(mana), Effect::gain_life(1)]);
            let land = CardDefinition::land(id, &format!("Land {i}"));
            s = s.permanent(
                P0,
                land.with_ability(Ability::mana_ability(vec![Cost::Tap], effect)),
            );
        }
        let s = s.build();
        let action = GameAction::cast(P0, s.player(P0).hand[0]).build();
        queries::auto_payment(&s, &action)
    };
    paid("{10}{W}{W}{U}{U}").expect("one mana of either type each");
    let why = paid("{2}{R}").expect_err("no red mana");
    assert!(!why.contains("too many"), "{why}");
}

/// Mana added to a land's is of the type its text says: with {G} added to one
/// of many lands, they pay for {G} and not for {R}, and that's found at once.
#[test]
fn mana_added_to_a_land_is_of_its_type() {
    let castable = |spell: &str| {
        let mut s = Scenario::new().hand(P0, &named_all(&[spell]));
        for i in 0..14 {
            let types = [ManaType::White, ManaType::Blue];
            s = s.permanent(P0, land_for(i, &types, i == 7));
        }
        let adder = CardDefinition::creature_token("Adder", &[], &["Elf"], 1, 1);
        let s = s
            .permanent(
                P0,
                adder.with_ability(Ability::triggered(
                    Trigger::TappedForMana(ObjectFilter::permanent().supertype(Supertype::Snow)),
                    vec![],
                    Effect::produce(ManaProduce::Fixed(vec![ManaType::Green])),
                )),
            )
            .build();
        let card = s.player(P0).hand[0];
        let action = GameAction::cast(P0, card).build();
        (s, action)
    };
    let (s, hill_giant) = castable("Hill Giant");
    let refused = queries::auto_payment(&s, &hill_giant).expect_err("no red mana");
    assert!(!refused.contains("too many"), "{refused}");
    let (s, bears) = castable("Grizzly Bears");
    queries::auto_payment(&s, &bears).expect("one green mana");
}

/// Rules 118.3 / 602.2b: a cost taking several objects is paid with as many,
/// and one that asks something of them together with the first that meet it
/// ("three cards with different names"), wherever they are among the
/// candidates.
#[test]
fn a_cost_naming_several_objects_is_paid_with_a_set_that_meets_it() {
    let cards =
        |count, together| Cost::discard_cards(ObjectFilter::card_in_hand(), count, together);
    let creatures = || ObjectFilter::creature().you_control();
    let share = |what| vec![Together::Share(what)];
    let costs = [
        // Two of any, three different, two of one name.
        (cards(2, vec![]), true),
        (cards(3, vec![Together::DifferentNames]), true),
        (cards(4, vec![Together::DifferentNames]), false),
        (cards(2, share(SharedQuality::Name)), true),
        (cards(3, share(SharedQuality::Name)), false),
        (cards(5, vec![]), false),
        (
            Cost::RevealCards {
                filter: ObjectFilter::card_in_hand(),
                count: Amount::Fixed(3),
                together: vec![Together::DifferentNames],
            },
            true,
        ),
        (
            Cost::TapMatching {
                filter: creatures(),
                count: 2,
                together: share(SharedQuality::CreatureType),
            },
            true,
        ),
        (
            Cost::TapMatching {
                filter: creatures(),
                count: 3,
                together: share(SharedQuality::CreatureType),
            },
            false,
        ),
        (
            Cost::sacrifice_permanents(creatures(), 3, vec![Together::DifferentNames]),
            true,
        ),
        // At least the fewest, and as many more as it takes.
        (
            Cost::SacrificeAnyNumber {
                filter: creatures(),
                min: Amount::Fixed(1),
                together: vec![Together::TotalPowerAtLeast(Amount::Fixed(6))],
            },
            true,
        ),
        (
            Cost::ExileAnyNumber {
                filter: creatures(),
                together: vec![
                    Together::TotalManaValueAtLeast(Amount::Fixed(3)),
                    Together::TotalManaValueAtMost(Amount::Fixed(3)),
                ],
            },
            true,
        ),
    ];
    let mut wrong = vec![];
    for (cost, payable) in costs {
        let source = CardDefinition::creature_token("Source", &[], &["Wall"], 0, 5).with_ability(
            Ability::activated(vec![cost.clone()], vec![], Effect::gain_life(1)),
        );
        let s = Scenario::new()
            .hand(
                P0,
                &named_all(&["Hill Giant", "Hill Giant", "Craw Wurm", "Giant Spider"]),
            )
            .battlefield(
                P0,
                &named_all(&[
                    "Grizzly Bears",
                    "Grizzly Bears",
                    "Hill Giant",
                    "Llanowar Elves",
                ]),
            )
            .permanent(P0, source)
            .build();
        let id = s
            .permanents()
            .find(|o| o.card.name == "Source")
            .expect("on the battlefield")
            .id;
        let found = queries::activation_action(&s, P0, id, 0);
        if found.is_some() != payable {
            wrong.push((cost, found));
        } else if let Some(action) = found {
            apply(&s, action, &ApplyFlags::NONE).expect("accepted");
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// `without_words`: an answer without its words is the same otherwise, and
/// the words are back after it.
#[test]
fn an_answer_without_its_words() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(
            P0,
            &named_all(&["Sidisi, Regent of the Mire", "Grizzly Bears"]),
        )
        .build();
    let sidisi = on_battlefield(&s, "Sidisi, Regent of the Mire");
    let with = queries::abilities(&s, sidisi, None);
    let without = queries::without_words(|| queries::abilities(&s, sidisi, None));
    assert_eq!((with.len(), without.len()), (1, 1));
    assert!(!with[0].label.is_empty() && !with[0].costs[0].description.is_empty());
    assert!(without[0].label.is_empty() && without[0].costs[0].description.is_empty());
    assert_eq!(with[0].costs[0].candidates, without[0].costs[0].candidates);
    check_without_words("abilities", || queries::abilities(&s, sidisi, None)).unwrap();
    let bolt = s.player(P0).hand[0];
    check_without_words("cast_info", || queries::cast_info(&s, bolt, false)).unwrap();
    let query = TargetQuery::spell(bolt);
    check_without_words("targets", || queries::target_options(&s, P0, &query)).unwrap();
    assert_eq!(queries::abilities(&s, sidisi, None), with);
}

/// The mana abilities of the only permanent, as a menu lists them: each
/// one's label and the types it offers.
fn mana_menu(name: &str) -> Vec<(String, Vec<ManaType>)> {
    let s = Scenario::new().battlefield(P0, &[named(name)]).build();
    let id = on_battlefield(&s, name);
    queries::abilities_for(&s, id, P0, None)
        .into_iter()
        .filter(|a| a.mana_ability)
        .map(|a| (a.label, a.mana_options))
        .collect()
}

/// A mana ability is called by its own line of the card's oracle text, so
/// two of one card never read the same.
#[test]
fn a_mana_ability_is_called_by_its_line_of_the_card() {
    use ManaType::{Black, White};
    let any = vec![White, ManaType::Blue, Black, ManaType::Red, ManaType::Green];
    let line = |text: &str, options: &[ManaType]| (text.to_string(), options.to_vec());
    assert_eq!(
        mana_menu("Arbor Adherent"),
        [
            line("{T}: Add one mana of any color.", &any),
            line(
                "{T}: Add X mana of any one color, where X is the greatest toughness among \
                 other creatures you control.",
                &any
            ),
        ]
    );
    assert_eq!(
        mana_menu("Sunken Citadel"),
        [
            line("{T}: Add one mana of the chosen color.", &[]),
            line(
                "{T}: Add two mana of the chosen color. Spend this mana only to activate \
                 abilities of land sources.",
                &[]
            ),
        ]
    );
    // What it does besides is said too, in the card's words.
    assert_eq!(
        mana_menu("Talisman of Hierarchy"),
        [
            line("{T}: Add {C}.", &[]),
            line(
                "{T}: Add {W} or {B}. This artifact deals 1 damage to you.",
                &[White, Black]
            ),
        ]
    );
}

/// An ability something else gave isn't on the card: it's described.
#[test]
fn a_mana_ability_given_to_a_permanent_isnt_a_line_of_its_card() {
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Arbor Adherent", "Cryptolith Rite"]))
        .build();
    let list = queries::abilities_for(&s, on_battlefield(&s, "Arbor Adherent"), P0, None);
    let labels: Vec<&str> = list.iter().map(|a| a.label.as_str()).collect();
    assert_eq!(labels.len(), 3, "{labels:?}");
    assert!(labels[1].starts_with("{T}: Add X mana"), "{labels:?}");
    assert_eq!(list[2].text, None, "{labels:?}");
}

/// Rule 305.6: "({T}: Add {U} or {R}.)" on an Island Mountain is its two
/// intrinsic mana abilities, not one beside them; a land type it's given has
/// its own.
#[test]
fn a_land_with_two_basic_types_has_its_mana_once() {
    use ManaType::{Blue, Red};
    assert_eq!(
        mana_menu("Steam Vents"),
        [("{T}: Add {U} or {R}.".to_string(), vec![Blue, Red])]
    );
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Steam Vents", "Urborg, Tomb of Yawgmoth"]))
        .build();
    let vents = on_battlefield(&s, "Steam Vents");
    let labels: Vec<String> = queries::abilities_for(&s, vents, P0, None)
        .into_iter()
        .filter(|a| a.mana_ability)
        .map(|a| a.label)
        .collect();
    assert_eq!(labels, ["{T}: Add {U} or {R}.", "{T}: Add {B}"]);
}

/// Rule 722.2: a mana ability at a station symbol is called by what
/// follows the symbol.
#[test]
fn a_mana_ability_at_a_station_symbol_is_called_by_its_line() {
    let name = "The Eternity Elevator";
    let s = Scenario::new()
        .battlefield(P0, &[named(name)])
        .counters(P0, &named(name), charge(), 20)
        .build();
    let id = on_battlefield(&s, name);
    let labels: Vec<String> = queries::abilities_for(&s, id, P0, None)
        .into_iter()
        .filter(|a| a.mana_ability)
        .map(|a| a.label)
        .collect();
    assert_eq!(
        labels,
        [
            "{T}: Add {C}{C}{C}.",
            "{T}: Add X mana of any one color, where X is the number of charge counters on \
             The Eternity Elevator.",
        ]
    );
}

/// Rules 118.3 / 602.2b: one object pays one cost, so what pays the first of
/// several isn't the only one that can pay a later one.
#[test]
fn a_cost_leaves_what_the_next_ones_need() {
    // "{2}{W}, {T}, Sacrifice a green creature, a white creature, and a blue
    // creature": the green and blue creature comes first, and is the only
    // blue one.
    let herald = "Angel's Herald";
    let board = |others: &[&str]| {
        let s = Scenario::new()
            .battlefield(P0, &named_all(&["Plains", "Plains", "Plains"]))
            .battlefield(P0, &named_all(others))
            .battlefield(P0, &[named(herald)])
            .build();
        let id = on_battlefield(&s, herald);
        let found = queries::activation_action(&s, P0, id, 0);
        assert_eq!(found.is_some(), queries::can_activate(&s, P0, id, 0));
        found.map(|action| apply(&s, action, &ApplyFlags::default()).unwrap())
    };
    for others in [
        ["Aeromunculus", "Grizzly Bears"],
        ["Grizzly Bears", "Aeromunculus"],
    ] {
        let after = board(&others).expect("an activation");
        assert_eq!(after.player(P0).graveyard.len(), 3);
    }
    assert!(board(&["Aeromunculus"]).is_none(), "one short");
    assert!(board(&["Grizzly Bears", "Grizzly Bears"]).is_none());
}

/// Rule 107.4f: an ability says in words how the Phyrexian mana in its cost
/// may be paid, whatever else it costs.
#[test]
fn an_ability_offers_life_for_phyrexian_mana_in_words() {
    let label = |cost: &str| {
        let def = CardDefinition::artifact(OracleId::new("test-pod"), "Pod", "{0}").with_ability(
            Ability::activated(
                vec![
                    Cost::Mana(ManaCost::parse(cost).unwrap()),
                    Cost::SacrificeMatching(ObjectFilter::creature().you_control()),
                ],
                vec![],
                Effect::gain_life(1),
            ),
        );
        let s = Scenario::new().permanent(P0, def).build();
        let me = s.find_on_battlefield_named(P0, "Pod").unwrap();
        let ability = queries::abilities(&s, me, None).remove(0);
        (ability.phyrexian, ability.phyrexian_label)
    };
    let one = label("{1}{G/P}");
    assert_eq!(one.0, 1);
    assert!(one.1.unwrap().contains("{G/P}"));
    let two = label("{B/P}{B/P}");
    assert_eq!(two.0, 2);
    assert!(two.1.is_some());
    assert_eq!(label("{1}"), (0, None));
}
