//! Parts of a card (rules 200-209): names, mana cost and color, color
//! indicators, the type line (subtypes and supertypes) and power/toughness.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

// ----- 201: names -------------------------------------------------------------

/// Rules 201.2a / 704.5j: the legend rule compares the names objects have
/// now. Jazal under Witness Protection is named Legitimate Businessperson, so
/// a second Jazal doesn't share a name with it.
#[test]
fn the_legend_rule_uses_current_names() {
    let s = Scenario::new()
        .battlefield(P0, &[JAZAL_GOLDMANE, PLAINS, PLAINS, PLAINS, PLAINS])
        .attached(P0, &WITNESS_PROTECTION, P0, &JAZAL_GOLDMANE)
        .hand(P0, &[JAZAL_GOLDMANE])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &JAZAL_GOLDMANE,
        vec![],
        Payment::tap(&plains),
    ));
    assert_eq!(s.pending, None, "no legend rule choice");
    assert_eq!(s.find_all_on_battlefield(P0, &JAZAL_GOLDMANE).len(), 2);
}

/// Rules 205.4d / 704.5j: two legendary permanents with the same name
/// are subject to the legend rule.
#[test]
fn two_legends_with_the_same_name_trigger_the_legend_rule() {
    let s = Scenario::new()
        .battlefield(P0, &[JAZAL_GOLDMANE, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[JAZAL_GOLDMANE])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &JAZAL_GOLDMANE,
        vec![],
        Payment::tap(&plains),
    ));
    assert!(matches!(s.pending, Some(Decision::LegendRule { .. })));
}

/// Rule 704.5j: "the legend rule doesn't apply to Spiders you control":
/// two legendary Spiders with the same name both stay; a legend it doesn't
/// name still follows the rule.
#[test]
fn a_static_ability_exempts_permanents_from_the_legend_rule() {
    let multiverse =
        CardDefinition::enchantment(OracleId::new("test-multiverse"), "Test Multiverse", "{0}")
            .with_ability(Ability::Static(StaticAbility::LegendRuleDoesntApply {
                filter: ObjectFilter::permanent().you_control().subtype("Spider"),
            }));
    let spider = || {
        CardDefinition::creature(
            OracleId::new("test-spider"),
            "Test Spider",
            "{0}",
            &["Spider", "Hero"],
            1,
            1,
        )
        .legendary()
    };
    let s = Scenario::new()
        .permanent(P0, multiverse)
        .permanent(P0, spider())
        .card_in_hand(P0, spider())
        .battlefield(P0, &[JAZAL_GOLDMANE, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[JAZAL_GOLDMANE])
        .build();
    let card = s.find_in_hand_named(P0, "Test Spider").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(s.pending, None, "no legend rule choice");
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Test Spider")
            .count(),
        2
    );
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &JAZAL_GOLDMANE,
        vec![],
        Payment::tap(&plains),
    ));
    assert!(matches!(s.pending, Some(Decision::LegendRule { .. })));
}

/// Rule 201.4: a chosen card name must be the name of a card; a token's
/// name (Rabbit) or a made-up one can't be chosen. Case doesn't matter.
#[test]
fn a_chosen_card_name_must_be_a_real_card_name() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[SORCEROUS_SPYGLASS])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SORCEROUS_SPYGLASS,
        vec![],
        Payment::tap(&forests),
    ));
    let spyglass = enter_choice_for(&s, &SORCEROUS_SPYGLASS);
    for bad in ["Rabbit", "Not A Real Card", ""] {
        let named = apply(
            &s,
            GameAction::ChooseName {
                player: P0,
                name: bad.into(),
            },
            &ApplyFlags::NONE,
        );
        assert!(
            matches!(named, Err(InvalidAction::InvalidChoice { .. })),
            "{bad:?} isn't a card name"
        );
    }
    let s = name(&s, P0, "  steel hellkite ");
    assert_eq!(
        s.object(spyglass).unwrap().chosen_name.as_deref(),
        Some("Steel Hellkite")
    );
}

// ----- 202 / 204: mana cost and color ------------------------------------------

/// Rules 202.2d / 202.3f-g: hybrid and Phyrexian symbols make the card each
/// of their colors, and each adds 1 to its mana value.
#[test]
fn hybrid_and_phyrexian_symbols_give_color_and_mana_value() {
    let s = Scenario::new()
        .hand(P0, &[MUTAGENIC_GROWTH, TEACH_BY_EXAMPLE])
        .build();
    let growth = s
        .characteristics(s.find_in_hand(P0, &MUTAGENIC_GROWTH).unwrap())
        .unwrap();
    assert_eq!(growth.mana_value(), 1);
    assert_eq!(growth.colors, vec![Color::Green]);
    let teach = s
        .characteristics(s.find_in_hand(P0, &TEACH_BY_EXAMPLE).unwrap())
        .unwrap();
    assert_eq!(teach.mana_value(), 2);
    assert_eq!(teach.colors, vec![Color::Blue, Color::Red]);
}

/// Rule 202.4: kicker is an additional cost, not part of the mana cost, so
/// a kicked spell's mana value is still its mana cost's.
#[test]
fn an_additional_cost_is_not_part_of_the_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 5])
        .hand(P0, &[GROW_FROM_THE_ASHES])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast(&s, P0, &GROW_FROM_THE_ASHES, vec![], kicked(&forests));
    let spell = match s.stack[0].source {
        mtg_engine::stack::StackSource::Spell(id) => id,
        _ => panic!("expected a spell"),
    };
    assert_eq!(s.stack[0].kicked, 1);
    assert_eq!(s.characteristics(spell).unwrap().mana_value(), 3);
}

/// Rules 204.1 / 204.2 / 202.2e: Dryad Arbor has no mana cost; its green color
/// indicator makes it green.
#[test]
fn a_color_indicator_gives_the_card_its_color() {
    let s = Scenario::new().battlefield(P0, &[DRYAD_ARBOR]).build();
    let arbor = s.find_on_battlefield(P0, &DRYAD_ARBOR).unwrap();
    let chars = s.characteristics(arbor).unwrap();
    assert_eq!(chars.mana_cost, None);
    assert_eq!(chars.colors, vec![Color::Green]);
    assert_eq!(chars.mana_value(), 0);
}

// ----- 205: type line -------------------------------------------------------------

/// Rule 205.3e: a chosen creature type must be one creature type (a land
/// type won't do); the answer is matched regardless of case.
#[test]
fn a_chosen_creature_type_must_be_an_existing_creature_type() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 5])
        .hand(P0, &[BANNER_OF_KINSHIP])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BANNER_OF_KINSHIP,
        vec![],
        Payment::tap(&forests),
    ));
    let banner = enter_choice_for(&s, &BANNER_OF_KINSHIP);
    for bad in ["Forest", "Equipment", "Elf Warrior", "Snorlax"] {
        let named = apply(
            &s,
            GameAction::ChooseName {
                player: P0,
                name: bad.into(),
            },
            &ApplyFlags::NONE,
        );
        assert!(named.is_err(), "{bad:?} isn't a creature type");
    }
    let s = name(&s, P0, "elf");
    assert_eq!(
        s.object(banner).unwrap().chosen_creature_type.as_deref(),
        Some("Elf")
    );
}

/// Rules 205.1a / 205.3c / 205.3d: a creature that stops being a creature loses its
/// creature types with the type; it can't have a subtype of a card type it
/// doesn't have.
#[test]
fn losing_the_creature_type_removes_creature_types() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ONE_WITH_THE_STARS])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ONE_WITH_THE_STARS,
        vec![Target::Object(bear)],
        Payment::tap(&islands),
    ));
    let chars = s.characteristics(bear).unwrap();
    assert_eq!(chars.types, vec![CardType::Enchantment]);
    assert!(chars.subtypes.is_empty(), "no longer a Bear: {chars:?}");
    assert_eq!(s.power(bear), None);
    assert!(
        s.object(bear).unwrap().is_on_battlefield(),
        "an enchantment, still enchanted"
    );
}

/// Rule 205.4e: a legendary sorcery needs a legendary creature or
/// planeswalker. Urza's Ruinous Blast then exiles every nonland permanent
/// that isn't legendary.
#[test]
fn a_legendary_sorcery_needs_a_legendary_creature_or_planeswalker() {
    let without = Scenario::new()
        .battlefield(P0, &[PLAINS; 5])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[URZAS_RUINOUS_BLAST])
        .build();
    let plains = without.find_all_on_battlefield(P0, &PLAINS);
    assert!(matches!(
        try_cast(
            &without,
            P0,
            &URZAS_RUINOUS_BLAST,
            vec![],
            Payment::tap(&plains)
        ),
        Err(InvalidAction::InvalidChoice { .. })
    ));

    let with = Scenario::new()
        .battlefield(P0, &[PLAINS; 5])
        .battlefield(P0, &[JAZAL_GOLDMANE, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS, FOREST])
        .hand(P0, &[URZAS_RUINOUS_BLAST])
        .build();
    let plains = with.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &with,
        P0,
        &URZAS_RUINOUS_BLAST,
        vec![],
        Payment::tap(&plains),
    ));
    assert!(s.find_on_battlefield(P0, &JAZAL_GOLDMANE).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some(), "lands stay");
    assert_eq!(s.exile.len(), 2);
    assert!(s.player(P0).graveyard.len() == 1, "the sorcery itself");
}

/// Rules 205.4f / 704.5k: of two world permanents, the older one goes to
/// its owner's graveyard.
#[test]
fn the_world_rule_keeps_only_the_newest_world_permanent() {
    let s = Scenario::new()
        .battlefield(P1, &[CONCORDANT_CROSSROADS])
        .battlefield(P0, &[FOREST])
        .hand(P0, &[CONCORDANT_CROSSROADS])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONCORDANT_CROSSROADS,
        vec![],
        Payment::tap(&[forest]),
    ));
    assert!(s.find_on_battlefield(P0, &CONCORDANT_CROSSROADS).is_some());
    assert!(s.find_on_battlefield(P1, &CONCORDANT_CROSSROADS).is_none());
    assert!(s.find_in_graveyard(P1, &CONCORDANT_CROSSROADS).is_some());
}

/// Concordant Crossroads: all creatures have haste, so a creature can
/// attack the turn it comes under its controller's control.
#[test]
fn concordant_crossroads_gives_every_creature_haste() {
    let s = Scenario::new()
        .battlefield(P1, &[CONCORDANT_CROSSROADS])
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::tap(&forests)));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(bear, Keyword::Haste));
}

// ----- 208: power and toughness -------------------------------------------------

/// Rules 208.2 / 208.2a: a */* characteristic-defining ability works in every zone:
/// Consuming Aberration in a hand counts its owner's opponents' graveyards.
#[test]
fn a_characteristic_defining_ability_works_outside_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[CONSUMING_ABERRATION])
        .graveyard(P1, &[BEAR_CUB, FOREST, SAVANNAH_LIONS])
        .build();
    let aberration = s.find_in_hand(P0, &CONSUMING_ABERRATION).unwrap();
    assert_eq!(s.power(aberration), Some(3));
    assert_eq!(s.toughness(aberration), Some(3));
}

/// Rules 208.3 / 208.3a / 301.7 / 301.7a-b: a Vehicle has no power or toughness
/// until it becomes a creature; then it has its printed values, modified
/// by what already applied to it (a +1/+1 counter put on it earlier).
#[test]
fn a_vehicle_has_its_printed_power_only_as_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[CULTIVATORS_CARAVAN, BEAR_CUB, SAVANNAH_LIONS])
        .counters(P0, &CULTIVATORS_CARAVAN, CounterKind::PlusOnePlusOne, 1)
        .build();
    let caravan = s.find_on_battlefield(P0, &CULTIVATORS_CARAVAN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(s.power(caravan), None, "not a creature: no power");
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::Tap(vec![bear, lions])];
    let s = resolve_top(&activate(&s, P0, caravan, 1, vec![], payment).unwrap());
    assert_eq!(s.power(caravan), Some(6));
    assert_eq!(s.toughness(caravan), Some(6));
}

/// Rule 201.2b: Maze's End counts Gates with different names: nine
/// different Guildgates plus a fetched tenth win the game, while a second
/// Azorius Guildgate adds nothing.
#[test]
fn gates_with_different_names_count_each_name_once() {
    let gates = |with_duplicate: bool| {
        let mut on_battlefield = vec![
            MAZES_END,
            AZORIUS_GUILDGATE,
            BOROS_GUILDGATE,
            DIMIR_GUILDGATE,
            GOLGARI_GUILDGATE,
            GRUUL_GUILDGATE,
            IZZET_GUILDGATE,
            ORZHOV_GUILDGATE,
            RAKDOS_GUILDGATE,
        ];
        on_battlefield.push(if with_duplicate {
            AZORIUS_GUILDGATE
        } else {
            SELESNYA_GUILDGATE
        });
        let s = Scenario::new()
            .battlefield(P0, &on_battlefield)
            .mana(P0, ManaType::Colorless, 3)
            .library(P0, &[SIMIC_GUILDGATE])
            .build();
        let maze = s.find_on_battlefield(P0, &MAZES_END).unwrap();
        let simic = s.player(P0).library[0];
        let s = resolve_top(&activate(&s, P0, maze, 2, vec![], Payment::from_pool()).unwrap());
        choose(&s, P0, vec![simic])
    };
    assert!(gates(false).is_finished(), "ten different Gates");
    assert!(!gates(true).is_finished(), "only nine different names");
}

/// Rule 205.4g: a snow permanent has the snow supertype; a Forest without it
/// is nonsnow, whatever it's called. Into the North finds only the snow land.
#[test]
fn only_snow_lands_are_snow() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST])
        .library(P0, &[FOREST, SNOW_COVERED_FOREST])
        .hand(P0, &[INTO_THE_NORTH])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let snow = s.player(P0).library[1];
    let s = resolve_top(&cast(
        &s,
        P0,
        &INTO_THE_NORTH,
        vec![],
        Payment::tap(&forests),
    ));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![snow]),
        other => panic!("expected the search, got {other:?}"),
    }
    let s = choose(&s, P0, vec![snow]);
    let land = s.find_on_battlefield(P0, &SNOW_COVERED_FOREST).unwrap();
    assert!(s.object(land).unwrap().tapped);
    let chars = s.characteristics(land).unwrap();
    assert!(chars.supertypes.contains(&Supertype::Snow));
    assert!(chars.supertypes.contains(&Supertype::Basic));
}

/// Rule 201.5a: each Fishing Pole grants "{1}, {T}, Tap Fishing Pole: Put a
/// bait counter on Fishing Pole", and each copy of that ability means the
/// Pole that granted it, not the other one with the same name.
#[test]
fn a_granted_ability_naming_its_source_means_that_object() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, FOREST])
        .attached(P0, &FISHING_POLE, P0, &BEAR_CUB)
        .attached(P0, &FISHING_POLE, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let poles = s.find_all_on_battlefield(P0, &FISHING_POLE);
    assert_eq!(poles.len(), 2);
    assert!(
        poles
            .iter()
            .all(|p| s.object(*p).unwrap().attached_to == Some(bear))
    );
    assert_eq!(s.abilities_of(bear).len(), 2, "one ability from each Pole");
    let bait = CounterKind::Named("bait".into());
    // Find the ability the second Pole granted: tapping the first Pole
    // for it is refused.
    let with = |pole: ObjectId| {
        let mut payment = Payment::tap(&[forest]);
        payment.additional = vec![AdditionalCost::Tap(vec![pole])];
        payment
    };
    let (index, pole, other) = [(0, poles[0], poles[1]), (1, poles[0], poles[1])]
        .into_iter()
        .find(|(i, p, _)| activate(&s, P0, bear, *i, vec![], with(*p)).is_ok())
        .unwrap();
    assert!(
        activate(&s, P0, bear, index, vec![], with(other)).is_err(),
        "this ability taps only the Pole that granted it"
    );
    let s = resolve_top(&activate(&s, P0, bear, index, vec![], with(pole)).unwrap());
    assert_eq!(s.object(pole).unwrap().counter(&bait), 1);
    assert_eq!(s.object(other).unwrap().counter(&bait), 0);
    assert!(!s.object(other).unwrap().tapped);
}

/// Rule 201.4a: Meddling Mage names a nonland card, so a land's name is
/// refused. Spells with the chosen name then can't be cast (rule 601.3),
/// by anyone; other spells can.
#[test]
fn meddling_mage_names_a_nonland_card() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, ISLAND])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[MEDDLING_MAGE])
        .hand(P1, &[LIGHTNING_BOLT, BURST_LIGHTNING])
        .library(P0, &[PLAINS; 2])
        .library(P1, &[PLAINS; 2])
        .build();
    let lands = [
        s.find_on_battlefield(P0, &PLAINS).unwrap(),
        s.find_on_battlefield(P0, &ISLAND).unwrap(),
    ];
    let s = resolve_top(&cast(&s, P0, &MEDDLING_MAGE, vec![], Payment::tap(&lands)));
    let mage = enter_choice_for(&s, &MEDDLING_MAGE);
    for bad in ["Forest", "Evolving Wilds"] {
        assert!(
            apply(
                &s,
                GameAction::ChooseName {
                    player: P0,
                    name: bad.into()
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "{bad} is a land"
        );
    }
    let s = name(&s, P0, "Lightning Bolt");
    assert_eq!(
        s.object(mage).unwrap().chosen_name.as_deref(),
        Some("Lightning Bolt")
    );
    // Hand the turn to P1, who can't cast Lightning Bolt but can cast Burst Lightning.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let mountains = s.find_all_on_battlefield(P1, &MOUNTAIN);
    assert!(matches!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::tap(&mountains[..1])
        ),
        Err(InvalidAction::InvalidChoice { .. })
    ));
    assert!(
        try_cast(
            &s,
            P1,
            &BURST_LIGHTNING,
            vec![Target::Player(P0)],
            Payment::tap(&mountains[..1])
        )
        .is_ok()
    );
}

/// Rule 201.2c: Light-Paws finds an Aura with a different name than each
/// Aura its controller controls: after casting Pacifism, another Pacifism
/// isn't a candidate, nor is an Aura with a greater mana value. The found
/// Aura isn't cast, so it doesn't trigger Light-Paws again.
#[test]
fn light_paws_finds_an_aura_with_a_different_name() {
    let s = Scenario::new()
        .battlefield(P0, &[LIGHT_PAWS_EMPERORS_VOICE, PLAINS, PLAINS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[PACIFISM])
        .library(P0, &[PACIFISM, WITNESS_PROTECTION, ANGELIC_DESTINY])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let paws = s
        .find_on_battlefield(P0, &LIGHT_PAWS_EMPERORS_VOICE)
        .unwrap();
    let witness = s.player(P0).library[1];
    let s = resolve_top(&cast(
        &s,
        P0,
        &PACIFISM,
        vec![Target::Object(bear)],
        Payment::tap(&plains),
    ));
    assert_eq!(s.stack.len(), 1, "Light-Paws triggered");
    // "You may search": its controller chooses to.
    let s = option(&resolve_top(&s), P0, 1);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![witness]),
        other => panic!("expected the search, got {other:?}"),
    }
    let s = choose(&s, P0, vec![witness]);
    let witness = s.find_on_battlefield(P0, &WITNESS_PROTECTION).unwrap();
    assert_eq!(s.object(witness).unwrap().attached_to, Some(paws));
    assert!(s.stack.is_empty(), "not cast: no new trigger");
}

/// Rule 208.2b: Primal Plasma's power and toughness are set as it enters,
/// from the options it lists; until then (in a hand) they're 0.
#[test]
fn primal_plasma_becomes_the_chosen_option_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 4])
        .hand(P0, &[PRIMAL_PLASMA])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let in_hand = s.find_in_hand(P0, &PRIMAL_PLASMA).unwrap();
    assert_eq!(s.power(in_hand), Some(0));
    assert_eq!(s.toughness(in_hand), Some(0));
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRIMAL_PLASMA,
        vec![],
        Payment::tap(&islands),
    ));
    let plasma = enter_choice_for(&s, &PRIMAL_PLASMA);
    assert!(matches!(
        s.pending,
        Some(Decision::EnterChoice {
            kind: EnterChoiceKind::Becomes { options: 3 },
            ..
        })
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 3
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = option(&s, P0, 1);
    assert_eq!(s.pending, None);
    assert_eq!(s.power(plasma), Some(2));
    assert_eq!(s.toughness(plasma), Some(2));
    assert!(s.has_keyword(plasma, Keyword::Flying));
    // The choice is part of the card now (its copiable values, 707.2).
    assert_eq!(s.object(plasma).unwrap().card.power, Some(2));
}

// ----- 207.5: circled colors --------------------------------------------------

/// "As you create your deck, circle two of the colors below. {T}: Add one
/// mana of either of the circled colors."
fn spires() -> CardDefinition {
    CardDefinition::land(OracleId::new("test-spires"), "Test Spires").with_ability(
        Ability::mana_ability(
            vec![Cost::Tap],
            Effect::produce(mtg_engine::effect::ManaProduce::CircledColors),
        ),
    )
}

fn mana_offered(s: &GameState, land: ObjectId) -> Vec<ManaType> {
    ManaType::ALL
        .into_iter()
        .filter(|m| {
            activate_for_mana(s, P0, land, 0, Payment::default(), *m)
                .is_ok_and(|s| s.player(P0).mana_pool.total() == 1)
        })
        .collect()
}

/// Rule 207.5: each copy of the card makes mana of the colors circled on it
/// as its deck was created; they stay with the card as it changes zones, are
/// saved with it and copied with it (707.2), and don't make it colored. With
/// none circled, or on a permanent that only has the ability (607.5a), it
/// makes no mana.
#[test]
fn rule_207_5_circled_colors() {
    use ManaType::{Black, Blue, White};
    let azorius = spires().with_circled_colors(&[Color::White, Color::Blue]);
    let dimir = spires().with_circled_colors(&[Color::Blue, Color::Black]);
    let copier = CardDefinition::land(OracleId::new("test-copycat"), "Copycat").with_ability(
        Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::permanent().with_type(CardType::Land),
            except: Default::default(),
            then: None,
        }),
    );
    let s = Scenario::new()
        .permanent(P0, azorius.clone())
        .permanent(P0, spires())
        .card_in_hand(P0, dimir)
        .card_in_hand(P0, copier)
        .build();
    let on_battlefield = s.find_all_on_battlefield(P0, &OracleId::new("test-spires"));
    let [first, second] = on_battlefield[..] else {
        panic!()
    };
    assert_eq!(mana_offered(&s, first), [White, Blue]);
    assert_eq!(mana_offered(&s, second), []);
    assert!(s.characteristics(first).unwrap().colors.is_empty());
    let view = &mtg_engine::queries::board_view(&s)[&first.0];
    assert_eq!(view.chosen, ["circled colors: white and blue"]);
    // Played from the hand, saved and loaded.
    let json = serde_json::to_string(&s).unwrap();
    let back: GameState = serde_json::from_str(&json).unwrap();
    assert_eq!(back, s);
    let played = play_land(&back, P0, &OracleId::new("test-spires"));
    let land = *played.battlefield.last().unwrap();
    assert_eq!(mana_offered(&played, land), [Blue, Black]);
    let copycat = back.find_in_hand_named(P0, "Copycat").unwrap();
    let copied = act(&back, GameAction::play_land(P0, copycat).build());
    let copied = choose(&copied, P0, vec![first]);
    let land = *copied.battlefield.last().unwrap();
    assert_eq!(mana_offered(&copied, land), [White, Blue]);
}

/// Rule 207.5: a deck list and a position say which two colors are circled
/// on each copy, after its oracle id; a registered card is saved by
/// reference with them.
#[test]
fn rule_207_5_a_deck_list_says_the_circled_colors() {
    let id = OracleId::new("listed-spires");
    let card = CardDefinition {
        oracle_id: Some(id.clone()),
        ..spires()
    };
    mtg_engine::registry::register([card.clone()]).unwrap();
    let listed = |text: &str| OracleId::new(text);
    let deck = mtg_engine::registry::deck(&[id.clone(), listed("listed-spires+RG")]).unwrap();
    assert_eq!(deck[0], card);
    assert_eq!(deck[1].circled_colors, [Color::Red, Color::Green]);
    let forest = format!("{}+RG", FOREST.as_str());
    for bad in [
        "listed-spires+R",
        "listed-spires+RR",
        "listed-spires+RX",
        &forest,
    ] {
        assert!(mtg_engine::registry::deck(&[listed(bad)]).is_err(), "{bad}");
    }
    let s = Scenario::new()
        .battlefield(P0, &[listed("listed-spires+RG")])
        .build();
    let land = s.find_on_battlefield(P0, &id).unwrap();
    assert_eq!(mana_offered(&s, land), [ManaType::Red, ManaType::Green]);
    let json = serde_json::to_value(&s).unwrap();
    let saved = &json["objects"][land.0.to_string()]["card"];
    assert_eq!(
        *saved,
        serde_json::json!({ "oracle_id": "listed-spires", "circled": ["Red", "Green"] })
    );
    assert_eq!(serde_json::from_value::<GameState>(json).unwrap(), s);
}
