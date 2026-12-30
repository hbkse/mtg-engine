//! Craft (rule 702.167): "Craft with [materials] [cost]" is "[Cost], Exile
//! this permanent, Exile [materials] from among permanents you control
//! and/or cards in your graveyard: Return this card to the battlefield
//! transformed under its owner's control. Activate only as a sorcery."
//! (702.167a); a material named by type alone is a permanent or a card of
//! that type (702.167b); "the exiled cards used to craft it" (702.167c).

use crate::common::*;
use mtg_engine::*;

fn relic(name: &str) -> CardDefinition {
    CardDefinition::artifact(OracleId::new(format!("test-{name}")), name, "{1}")
}

fn raptor(name: &str, power: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{2}",
        &["Dinosaur"],
        power,
        power,
    )
}

/// "Craft with artifact {2}{W}"; back face a 1/4 artifact creature.
fn landmark() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-landmark"), "Landmark", "{W}")
        .with_ability(Ability::craft(
            "artifact",
            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
            mechanics::craft::exactly(1),
            "{2}{W}",
        ))
        .with_back_face(
            CardDefinition::creature(
                OracleId::new("test-landmark"),
                "Levitator",
                "",
                &["Golem"],
                1,
                4,
            )
            .also_type(CardType::Artifact)
            .with_color_indicator(&[Color::White]),
        )
}

/// "Craft with one or more Dinosaurs {1}"; back face "Its power is equal
/// to the total power of the exiled cards used to craft it."
fn lattice() -> CardDefinition {
    let used = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::used_to_craft_it()),
        what: Aggregate::TotalPower,
    };
    CardDefinition::artifact(OracleId::new("test-lattice"), "Lattice", "{R}")
        .with_ability(Ability::craft(
            "one or more Dinosaurs",
            ObjectFilter::in_zone(FilterZone::Any).subtype("Dinosaur"),
            mechanics::craft::at_least(1),
            "{1}",
        ))
        .with_back_face(
            CardDefinition::creature(
                OracleId::new("test-lattice"),
                "Mastercraft",
                "",
                &["Dinosaur"],
                0,
                4,
            )
            .also_type(CardType::Artifact)
            .star_pt(true, false)
            .with_color_indicator(&[Color::Red])
            .with_ability(Ability::Static(
                StaticAbility::CharacteristicPowerToughness {
                    power: used(),
                    toughness: Amount::Fixed(4),
                },
            )),
        )
}

/// "When this creature is exiled from the battlefield while you're
/// activating a craft ability, you gain 1 life."
fn gnome() -> CardDefinition {
    CardDefinition::creature(OracleId::new("test-gnome"), "Gnome", "{W}", &["Gnome"], 0, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::exiled_while_crafting(ObjectFilter::attached_self()),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("When this creature is exiled from the battlefield while you're activating a craft ability, you gain 1 life."),
        )
}

fn exile(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: ids.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::default()
    }
}

fn craft_index(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Craft(_)))
        .unwrap()
}

/// Rules 702.167 / 702.167a: the cost exiles this permanent and the material (a
/// permanent you control, or a card in your graveyard, 702.167b), and the
/// ability returns this card transformed under its owner's control.
#[test]
fn craft_exiles_this_and_its_materials_and_returns_it_transformed() {
    let s = Scenario::new()
        .permanent(P0, landmark())
        .permanent(P0, relic("Relic"))
        .card_in_graveyard(P0, relic("Old Relic"))
        .mana(P0, ManaType::White, 6)
        .build();
    let landmark = s.find_on_battlefield_named(P0, "Landmark").unwrap();
    let relic = s.find_on_battlefield_named(P0, "Relic").unwrap();
    let old = s.find_in_graveyard_named(P0, "Old Relic").unwrap();
    let i = craft_index(&s, landmark);

    // From the battlefield.
    let s2 = activate(&s, P0, landmark, i, vec![], exile(&[relic])).unwrap();
    assert_eq!(
        s2.exile.len(),
        2,
        "this and the material are exiled as a cost"
    );
    assert!(s2.find_on_battlefield_named(P0, "Relic").is_none());
    let s2 = resolve_top(&s2);
    let levitator = s2
        .find_on_battlefield_named(P0, "Levitator")
        .expect("transformed");
    assert_eq!(s2.object(levitator).unwrap().controller, P0);
    assert_eq!(s2.exile.len(), 1, "the material stays in exile");

    // From the graveyard.
    let s3 = resolve_top(&activate(&s, P0, landmark, i, vec![], exile(&[old])).unwrap());
    assert!(s3.find_on_battlefield_named(P0, "Levitator").is_some());
    assert!(s3.player(P0).graveyard.is_empty());
}

/// Rules 702.167a / 118.3: the materials are other than this permanent,
/// permanents its activator controls or cards in their graveyard, exactly
/// as many as the materials say, each of the right kind.
#[test]
fn craft_materials_are_your_permanents_and_graveyard_cards() {
    let s = Scenario::new()
        .permanent(P0, landmark())
        .permanent(P0, relic("Relic"))
        .permanent(P0, relic("Second Relic"))
        .permanent(P1, relic("Their Relic"))
        .card_in_graveyard(P1, relic("Their Old Relic"))
        .card_in_hand(P0, relic("Relic in Hand"))
        .permanent(P0, raptor("Raptor", 3))
        .mana(P0, ManaType::White, 6)
        .build();
    let landmark = s.find_on_battlefield_named(P0, "Landmark").unwrap();
    let relic = s.find_on_battlefield_named(P0, "Relic").unwrap();
    let second = s.find_on_battlefield_named(P0, "Second Relic").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Their Relic").unwrap();
    let their_old = s.find_in_graveyard_named(P1, "Their Old Relic").unwrap();
    let in_hand = s.player(P0).hand[0];
    let raptor = s.find_on_battlefield_named(P0, "Raptor").unwrap();
    let i = craft_index(&s, landmark);
    for bad in [
        vec![],
        vec![landmark],
        vec![theirs],
        vec![their_old],
        vec![in_hand],
        vec![raptor],
        vec![relic, second],
    ] {
        assert!(
            activate(&s, P0, landmark, i, vec![], exile(&bad)).is_err(),
            "{bad:?} isn't one artifact of yours"
        );
    }
    assert!(activate(&s, P0, landmark, i, vec![], exile(&[second])).is_ok());
}

/// Rule 702.167a: "Activate only as a sorcery."
#[test]
fn craft_only_as_a_sorcery() {
    let s = Scenario::new()
        .permanent(P0, landmark())
        .permanent(P0, relic("Relic"))
        .mana(P0, ManaType::White, 6)
        .step(Step::BeginningOfCombat)
        .build();
    let landmark = s.find_on_battlefield_named(P0, "Landmark").unwrap();
    let relic = s.find_on_battlefield_named(P0, "Relic").unwrap();
    let i = craft_index(&s, landmark);
    assert_eq!(
        activate(&s, P0, landmark, i, vec![], exile(&[relic])).unwrap_err(),
        InvalidAction::SorceryTiming
    );
}

/// Rule 702.167c: "the exiled cards used to craft it" are the cards in
/// exile that paid the craft cost: a token material ceased to exist (it was
/// never a card), and a card that leaves exile is a new object (400.7).
#[test]
fn the_exiled_cards_used_to_craft_it() {
    let token = CardDefinition::creature_token("Dinosaur", &[Color::Red], &["Dinosaur"], 0, 0);
    let maker = CardDefinition::sorcery(OracleId::new("test-dino-maker"), "Dino Maker", "{0}")
        .spell(
            vec![],
            Effect::sized_tokens_for(
                PlayerRef::Controller,
                token,
                Amount::Fixed(1),
                Amount::Fixed(2),
            ),
        );
    let returner = CardDefinition::sorcery(OracleId::new("test-returner"), "Returner", "{0}")
        .spell(
            vec![],
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::card_in_exile().named("Big Raptor"),
            )),
        );
    let s = Scenario::new()
        .permanent(P0, lattice())
        .permanent(P0, raptor("Raptor", 3))
        .card_in_graveyard(P0, raptor("Big Raptor", 5))
        .card_in_hand(P0, maker)
        .card_in_hand(P0, returner)
        .mana(P0, ManaType::Red, 2)
        .build();
    let maker = s.find_in_hand_named(P0, "Dino Maker").unwrap();
    let s = resolve_top(&cast_from(&s, P0, maker, vec![], Payment::from_pool()).unwrap());
    let lattice = s.find_on_battlefield_named(P0, "Lattice").unwrap();
    let small = s.find_on_battlefield_named(P0, "Raptor").unwrap();
    let big = s.find_in_graveyard_named(P0, "Big Raptor").unwrap();
    let token = s.find_on_battlefield_named(P0, "Dinosaur Token").unwrap();
    let i = craft_index(&s, lattice);
    let s =
        resolve_top(&activate(&s, P0, lattice, i, vec![], exile(&[small, big, token])).unwrap());
    let crafted = s.find_on_battlefield_named(P0, "Mastercraft").unwrap();
    // 3 + 5; the token ceased to exist (111.7).
    assert_eq!(s.power(crafted), Some(8));
    assert_eq!(s.toughness(crafted), Some(4));
    assert_eq!(s.object(crafted).unwrap().crafted_with.len(), 2);

    // A card used to craft it that leaves exile no longer is one.
    let returner = s.find_in_hand_named(P0, "Returner").unwrap();
    let s = resolve_top(&cast_from(&s, P0, returner, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand_named(P0, "Big Raptor").is_some());
    assert_eq!(s.power(crafted), Some(3));
}

/// Rule 702.167a: a permanent exiled while its controller is activating a
/// craft ability (as a material) is "exiled from the battlefield while
/// you're activating a craft ability"; exiled otherwise, it isn't.
#[test]
fn exiled_while_activating_a_craft_ability() {
    let s = Scenario::new()
        .permanent(P0, landmark())
        .permanent(P0, gnome())
        .mana(P0, ManaType::White, 3)
        .build();
    let landmark = s.find_on_battlefield_named(P0, "Landmark").unwrap();
    let gnome = s.find_on_battlefield_named(P0, "Gnome").unwrap();
    let i = craft_index(&s, landmark);
    let s = activate(&s, P0, landmark, i, vec![], exile(&[gnome])).unwrap();
    // The trigger is above the craft ability.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

/// The client's path: `abilities` offers the craft ability with an
/// `ExileAny` cost choice whose candidates are the materials from both
/// zones (not this permanent, not another player's), and the activation
/// it builds is accepted.
#[test]
fn craft_materials_are_offered_to_the_client() {
    let s = Scenario::new()
        .permanent(P0, landmark())
        .permanent(P0, relic("Relic"))
        .card_in_graveyard(P0, relic("Old Relic"))
        .permanent(P1, relic("Their Relic"))
        .card_in_graveyard(P1, relic("Their Old Relic"))
        .mana(P0, ManaType::White, 3)
        .build();
    let landmark = s.find_on_battlefield_named(P0, "Landmark").unwrap();
    let relic = s.find_on_battlefield_named(P0, "Relic").unwrap();
    let old = s.find_in_graveyard_named(P0, "Old Relic").unwrap();
    let list = queries::abilities(&s, landmark, None);
    let info = list
        .iter()
        .find(|a| a.kind == queries::AbilityKind::Activated)
        .expect("the craft ability");
    assert_eq!(info.description, "Craft with artifact {2}{W}");
    let choice = &info.costs[0];
    assert_eq!(choice.kind, queries::CostChoiceKind::ExileAny);
    assert_eq!(choice.count, 1);
    // Rule 702.167a: exactly one material ("Exile another artifact you
    // control or an artifact card from your graveyard"): one at most, and
    // the description says one rather than "any number".
    assert_eq!(choice.max, Some(1));
    assert!(
        choice.description.starts_with("exile another artifact")
            && !choice.description.contains("at most"),
        "{}",
        choice.description
    );
    let mut candidates = choice.candidates.clone();
    candidates.sort();
    let mut expected = vec![relic, old];
    expected.sort();
    assert_eq!(candidates, expected);
    // The client answers with one `AdditionalCost::Exile` per material.
    let next = apply(
        &s,
        GameAction::activate(P0, landmark, info.index)
            .payment(exile(&[old]))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(next.stack.len(), 1);
    assert!(queries::can_activate(&s, P0, landmark, info.index));
}

/// Rule 602.1: "with activated abilities" (The Enigma Jewel's materials):
/// an ability written "[cost]: [effect]", a keyword that is one (cycling,
/// 702.29a, on a card in a graveyard: 113.3b, it has it there), and mana
/// abilities (605.1a) count; a creature with none doesn't.
#[test]
fn materials_with_activated_abilities() {
    let jewel = CardDefinition::artifact(OracleId::new("test-jewel"), "Jewel", "{U}")
        .with_ability(Ability::craft(
            "two or more nonlands with activated abilities",
            ObjectFilter::in_zone(FilterZone::Any)
                .not_type(CardType::Land)
                .with_activated_ability(),
            mechanics::craft::at_least(2),
            "{0}",
        ))
        .with_back_face(
            CardDefinition::artifact(OracleId::new("test-jewel"), "Locus", "")
                .with_color_indicator(&[Color::Blue]),
        );
    let cycler = CardDefinition::creature(OracleId::new("test-cycler"), "Cycler", "{2}", &[], 2, 2)
        .with_ability(Ability::cycling("{2}"));
    let rock = CardDefinition::artifact(OracleId::new("test-rock"), "Rock", "{2}")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless));
    let s = Scenario::new()
        .permanent(P0, jewel)
        .card_in_graveyard(P0, cycler)
        .permanent(P0, rock)
        .permanent(P0, raptor("Vanilla", 2))
        .battlefield(P0, &[crate::cards::ids::FOREST])
        .build();
    let jewel = s.find_on_battlefield_named(P0, "Jewel").unwrap();
    let cycler = s.find_in_graveyard_named(P0, "Cycler").unwrap();
    let rock = s.find_on_battlefield_named(P0, "Rock").unwrap();
    let vanilla = s.find_on_battlefield_named(P0, "Vanilla").unwrap();
    let forest = s
        .find_on_battlefield(P0, &crate::cards::ids::FOREST)
        .unwrap();
    let i = craft_index(&s, jewel);
    assert!(activate(&s, P0, jewel, i, vec![], exile(&[cycler, vanilla])).is_err());
    assert!(
        activate(&s, P0, jewel, i, vec![], exile(&[rock, forest])).is_err(),
        "a land"
    );
    let s = resolve_top(&activate(&s, P0, jewel, i, vec![], exile(&[cycler, rock])).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Locus").is_some());
}

/// Rules 614.12a / 702.167c / 205.2a: "as it enters, choose a card type
/// shared among two exiled cards used to craft it": what was used is known
/// as it enters; among several shared types its controller chooses, the
/// only one is chosen, and with none (a token exiled) nothing is.
#[test]
fn choosing_a_card_type_shared_among_the_materials() {
    let eye = || {
        let back = CardDefinition::artifact(OracleId::new("test-eye"), "Observatory", "")
            .with_ability(Ability::Static(
                StaticAbility::AsEntersChooseSharedCardType {
                    of: ObjectFilter::used_to_craft_it(),
                },
            ));
        CardDefinition::artifact(OracleId::new("test-eye"), "Eye", "{3}")
            .with_ability(Ability::craft(
                "two that share a card type",
                ObjectFilter::in_zone(FilterZone::Any),
                {
                    let mut together = mechanics::craft::exactly(2);
                    together.push(Together::Share(SharedQuality::CardType));
                    together
                },
                "{0}",
            ))
            .with_back_face(back)
    };
    let golem = |name: &str| raptor(name, 2).also_type(CardType::Artifact);
    let s = Scenario::new()
        .permanent(P0, eye())
        .card_in_graveyard(P0, golem("One"))
        .card_in_graveyard(P0, golem("Two"))
        .card_in_graveyard(P0, relic("Relic"))
        .build();
    let eye = s.find_on_battlefield_named(P0, "Eye").unwrap();
    let card = |name| s.find_in_graveyard_named(P0, name).unwrap();
    let i = craft_index(&s, eye);
    let with = |materials: &[ObjectId]| {
        resolve_top(&activate(&s, P0, eye, i, vec![], exile(materials)).unwrap())
    };
    let chosen = |s: &GameState| {
        let id = s.find_on_battlefield_named(P0, "Observatory").unwrap();
        s.object(id).unwrap().chosen_card_type
    };
    let g = with(&[card("One"), card("Relic")]);
    assert!(g.pending.is_none(), "{:?}", g.pending);
    assert_eq!(chosen(&g), Some(CardType::Artifact));

    let g = with(&[card("One"), card("Two")]);
    let Some(Decision::EnterChoice { options, .. }) = &g.pending else {
        panic!("{:?}", g.pending);
    };
    assert_eq!(options, &["Artifact".to_string(), "Creature".to_string()]);
    let named = |name: &str| GameAction::ChooseName {
        player: P0,
        name: name.to_string(),
    };
    assert!(apply(&g, named("Land"), &ApplyFlags::NONE).is_err());
    let g = act(&g, named("Creature"));
    assert_eq!(chosen(&g), Some(CardType::Creature));
}

/// Rules 701.3a / 707.2c: "as this becomes attached to a creature, choose an
/// exiled creature card used to craft this; equipped creature is a copy of
/// the last chosen card", however it becomes attached; with none left to
/// choose, it's still the last one.
#[test]
fn choosing_a_material_as_it_becomes_attached() {
    let helm = CardDefinition::artifact(OracleId::new("test-helm"), "Pick", "{2}")
        .with_ability(Ability::craft(
            "one or more creatures",
            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
            mechanics::craft::at_least(1),
            "{0}",
        ))
        .with_back_face(
            CardDefinition::equipment(OracleId::new("test-helm"), "Headdress", "", "{0}")
                .with_ability(Ability::triggered(
                    Trigger::this_enters(),
                    vec![TargetSpec::creature().you_control()],
                    Effect::Attach {
                        what: Objects::This,
                        to: Objects::Target(0),
                    },
                ))
                .with_ability(Ability::Static(
                    StaticAbility::AsBecomesAttachedChooseObject {
                        filter: ObjectFilter::used_to_craft_it().with_type(CardType::Creature),
                    },
                ))
                .with_ability(Ability::Static(StaticAbility::AttachedIsCopyOfChosen)),
        );
    let empty_exile = CardDefinition::instant(OracleId::new("test-sweep"), "Sweep", "{0}").spell(
        vec![],
        Effect::ReturnToHand(Objects::Matching(ObjectFilter::card_in_exile())),
    );
    let s = Scenario::new()
        .permanent(P0, helm)
        .permanent(P0, raptor("Host", 1))
        .permanent(P0, raptor("Other", 1))
        .card_in_graveyard(P0, raptor("Four", 4))
        .card_in_graveyard(P0, raptor("Five", 5))
        .card_in_hand(P0, empty_exile)
        .build();
    let pick = s.find_on_battlefield_named(P0, "Pick").unwrap();
    let host = s.find_on_battlefield_named(P0, "Host").unwrap();
    let other = s.find_on_battlefield_named(P0, "Other").unwrap();
    let materials = ["Four", "Five"].map(|n| s.find_in_graveyard_named(P0, n).unwrap());
    let i = craft_index(&s, pick);
    let s = resolve_top(&activate(&s, P0, pick, i, vec![], exile(&materials)).unwrap());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(host)]));
    let Some(Decision::EnterChooseObject {
        candidates,
        becoming_attached: true,
        ..
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending);
    };
    let named = |s: &GameState, name: &str| {
        candidates
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.name == name)
            .unwrap()
    };
    assert_eq!(
        queries::pending_description(&s).unwrap().text,
        "Choose a creature card in exile for Headdress as it becomes attached"
    );
    let s = choose(&s, P0, vec![named(&s, "Five")]);
    assert_eq!(
        (face_name(&s, host), s.power(host)),
        ("Five".to_string(), Some(5))
    );

    // Equipping another creature asks again.
    let helm = s.find_on_battlefield_named(P0, "Headdress").unwrap();
    let equip = |s: &GameState, to| {
        let i = ability_index(s, helm, "Equip");
        resolve_top(
            &activate(s, P0, helm, i, vec![Target::Object(to)], Payment::default()).unwrap(),
        )
    };
    let s = equip(&s, other);
    let s = choose(&s, P0, vec![named(&s, "Four")]);
    assert_eq!((s.power(host), s.power(other)), (Some(1), Some(4)));

    // Nothing left to choose: the last chosen card.
    let sweep = s.find_in_hand_named(P0, "Sweep").unwrap();
    let s = resolve_top(&cast_from(&s, P0, sweep, vec![], Payment::default()).unwrap());
    let s = equip(&s, host);
    assert!(s.pending.is_none());
    assert_eq!((s.power(host), s.power(other)), (Some(4), Some(1)));
}
