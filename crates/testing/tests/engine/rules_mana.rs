//! Mana an ability "could produce" (rule 106.7) and mana of an undefined
//! type (rule 106.5): Exotic Orchard; tapping for mana (106.12): triggers
//! (106.12a, Zendikar Resurgent) and replacements (106.12b, Mana
//! Reflection, another type or a color of your choice instead); mana in any combination of colors and one of each color
//! among permanents (106.1a); mana another player adds (106.12a).

use crate::cards;

use crate::common::*;

use crate::cards::ids::*;

use mtg_engine::mana::{ManaRestriction, ManaRider, ManaSymbol, ManaUnit, XMana};

use mtg_engine::effect::That;

use mtg_engine::*;

#[test]
fn exotic_orchard_adds_a_color_an_opponents_land_could_produce() {
    let s = Scenario::new()
        .battlefield(P0, &[EXOTIC_ORCHARD])
        .battlefield_tapped(P1, &[STEAM_VENTS, MOUNTAIN])
        .build();
    let orchard = s.find_on_battlefield(P0, &EXOTIC_ORCHARD).unwrap();
    // Rule 106.7: costs are ignored, so tapped lands count too.
    assert_eq!(
        s.mana_choices(orchard, 0),
        vec![ManaType::Blue, ManaType::Red]
    );

    let next = activate_for_mana(&s, P0, orchard, 0, Payment::default(), ManaType::Blue).unwrap();

    assert_eq!(next.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(next.object(orchard).unwrap().tapped);
}

#[test]
fn exotic_orchard_cant_add_a_color_no_opponents_land_could_produce() {
    let s = Scenario::new()
        .battlefield(P0, &[EXOTIC_ORCHARD, FOREST])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let orchard = s.find_on_battlefield(P0, &EXOTIC_ORCHARD).unwrap();

    let err =
        activate_for_mana(&s, P0, orchard, 0, Payment::default(), ManaType::Green).unwrap_err();

    assert!(matches!(err, InvalidAction::InvalidChoice { .. }), "{err}");
}

#[test]
fn exotic_orchard_adds_nothing_when_no_color_can_be_defined() {
    // Rule 106.5: the opponent's only land makes colorless mana, which isn't
    // a color; with no type defined, the ability produces no mana.
    let s = Scenario::new()
        .battlefield(P0, &[EXOTIC_ORCHARD])
        .battlefield(P1, &[MAZES_END])
        .build();
    let orchard = s.find_on_battlefield(P0, &EXOTIC_ORCHARD).unwrap();
    assert!(s.mana_choices(orchard, 0).is_empty());

    let next = activate(&s, P0, orchard, 0, vec![], Payment::default()).unwrap();

    assert!(next.object(orchard).unwrap().tapped);
    assert!(next.player(P0).mana_pool.is_empty());
}

#[test]
fn two_exotic_orchards_facing_each_other_produce_nothing() {
    // Rule 106.7: each could produce only what the other could, and
    // neither has any other source to draw on.
    let s = Scenario::new()
        .battlefield(P0, &[EXOTIC_ORCHARD])
        .battlefield(P1, &[EXOTIC_ORCHARD])
        .build();
    let orchard = s.find_on_battlefield(P0, &EXOTIC_ORCHARD).unwrap();

    assert!(s.mana_choices(orchard, 0).is_empty());
}

#[test]
fn exotic_orchard_sees_what_an_opponents_orchard_could_produce() {
    // The opponent's Orchard could produce whatever P0's lands could.
    let s = Scenario::new()
        .battlefield(P0, &[EXOTIC_ORCHARD, FOREST])
        .battlefield(P1, &[EXOTIC_ORCHARD])
        .build();
    let orchard = s.find_on_battlefield(P0, &EXOTIC_ORCHARD).unwrap();

    assert_eq!(s.mana_choices(orchard, 0), vec![ManaType::Green]);
}

fn tap_forest(extra: &[OracleId]) -> GameState {
    let mut mine = vec![FOREST];
    mine.extend_from_slice(extra);
    let s = Scenario::new().battlefield(P0, &mine).build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap()
}

#[test]
fn a_tapped_for_mana_trigger_adds_mana_at_once() {
    // Rule 106.12a: Zendikar Resurgent's triggered mana ability resolves
    // right after the Forest's, adding a type the Forest produced.
    let s = tap_forest(&[ZENDIKAR_RESURGENT]);

    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
    assert!(s.stack.is_empty(), "no stack involved");
}

/// Rules 106.12a / 113.7a: a Treasure's mana ability ("{T}, Sacrifice this
/// token: Add one mana of any color.") taps it for mana though its cost also
/// sacrifices it: "whenever you tap an artifact token for mana" triggers,
/// judging the Treasure as it last existed on the battlefield, both a
/// triggered mana ability and one that uses the stack.
#[test]
fn tapping_a_sacrificed_treasure_for_mana_triggers() {
    let filter = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .token(true)
            .you_control()
    };
    let amplifier = CardDefinition::enchantment(OracleId::new("test-amp"), "Test Amp", "{0}")
        .with_ability(Ability::triggered(
            Trigger::TappedForMana(filter()),
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless])),
        ));
    let healer = CardDefinition::enchantment(OracleId::new("test-heal"), "Test Heal", "{0}")
        .with_ability(Ability::triggered(
            Trigger::TappedForMana(filter()),
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .permanent(P0, amplifier)
        .permanent(P0, healer)
        .permanent(P0, cards::token(&cards::token_ids::TREASURE).unwrap())
        .build();
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let s = activate_for_mana(&s, P0, treasure, 0, Payment::default(), ManaType::Red).unwrap();
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_none());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
    assert_eq!(s.stack.len(), 1, "the life gain trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn a_tapped_for_mana_trigger_adds_the_type_that_was_chosen() {
    let s = Scenario::new()
        .battlefield(P0, &[STEAM_VENTS, ZENDIKAR_RESURGENT])
        .build();
    let vents = s.find_on_battlefield(P0, &STEAM_VENTS).unwrap();

    let s = activate_for_mana(&s, P0, vents, 0, Payment::default(), ManaType::Red).unwrap();

    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
}

/// Rule 106.12a: "whenever you tap a land for {C}" triggers only when the
/// mana ability produced that type of mana.
#[test]
fn a_tapped_for_mana_of_a_type_trigger() {
    let amplifier = CardDefinition::enchantment(OracleId::new("test-amp"), "Test Amp", "{0}")
        .with_ability(Ability::triggered(
            Trigger::TappedForManaOfType {
                what: ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
                mana: ManaType::Colorless,
            },
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless])),
        ));
    let s = Scenario::new()
        .permanent(P0, amplifier)
        .battlefield(P0, &[RELIQUARY_TOWER, FOREST])
        .build();
    let tower = s.find_on_battlefield(P0, &RELIQUARY_TOWER).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let tower_mana = s
        .abilities_of(tower)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s1 = activate(&s, P0, tower, tower_mana, vec![], Payment::default()).unwrap();
    assert_eq!(s1.player(P0).mana_pool.get(ManaType::Colorless), 2);
    assert!(s1.stack.is_empty(), "a triggered mana ability");
    let s2 = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s2.player(P0).mana_pool.total(), 1, "not tapped for {{C}}");
}

#[test]
fn a_tapped_for_mana_replacement_doubles_the_mana() {
    // Rule 106.12b: Mana Reflection.
    let s = tap_forest(&[MANA_REFLECTION]);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);

    let s = tap_forest(&[MANA_REFLECTION, ZENDIKAR_RESURGENT]);
    assert_eq!(
        s.player(P0).mana_pool.get(ManaType::Green),
        3,
        "the trigger's mana isn't from tapping, so it isn't doubled"
    );
}

#[test]
fn mana_without_tapping_isnt_tapped_for_mana() {
    // Rule 106.12: only a mana ability with {T} in its cost taps for mana.
    let s = Scenario::new()
        .battlefield(P0, &[RASPUTIN_DREAMWEAVER, MANA_REFLECTION])
        .counters(
            P0,
            &RASPUTIN_DREAMWEAVER,
            CounterKind::Named("dream".into()),
            7,
        )
        .build();
    let rasputin = s.find_on_battlefield(P0, &RASPUTIN_DREAMWEAVER).unwrap();

    let s = activate(&s, P0, rasputin, 1, vec![], Payment::default()).unwrap();

    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

#[test]
fn a_tapped_for_mana_trigger_helps_pay_for_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, ZENDIKAR_RESURGENT])
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .build();
    let forest = s.find_all_on_battlefield(P0, &FOREST);

    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::tap(&forest));

    assert_eq!(s.stack.len(), 2, "Bear Cub and Resurgent's draw trigger");
}

/// Rules 106.8-106.10: Elemental Resonance adds mana equal to a mana cost:
/// a generic symbol as that much colorless mana (106.10), a Phyrexian
/// symbol as one mana of its color (106.9), and each hybrid symbol as the
/// half its controller chooses (106.8).
#[test]
fn elemental_resonance_adds_mana_equal_to_a_mana_cost() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[PORCELAIN_LEGIONNAIRE])
        .attached(P0, &ELEMENTAL_RESONANCE, P0, &PORCELAIN_LEGIONNAIRE)
        .library(P0, &[FOREST, FOREST])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let pool = &s.player(P0).mana_pool;
    assert_eq!(pool.get(ManaType::Colorless), 2);
    assert_eq!(pool.get(ManaType::White), 1);
    assert_eq!(pool.total(), 3);

    // {1}{G/W}{G/W}{G/W}: one colorless, then a choice for each hybrid.
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[WILT_LEAF_LIEGE])
        .attached(P0, &ELEMENTAL_RESONANCE, P0, &WILT_LEAF_LIEGE)
        .library(P0, &[FOREST, FOREST])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = resolve_top(&s);
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::HybridMana { .. },
            ..
        })
    ));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
    let s = option(&option(&option(&s, P0, 0), P0, 1), P0, 1);
    let pool = &s.player(P0).mana_pool;
    assert_eq!(pool.get(ManaType::Green), 1);
    assert_eq!(pool.get(ManaType::White), 2);
    assert_eq!(pool.total(), 4);
    assert!(s.pending.is_none());
}

/// Rules 702.189 / 702.189a: "firebending X, where X is this creature's power": X
/// computed as the ability resolves.
#[test]
fn firebending_x() {
    let bender = CardDefinition::creature(
        OracleId::new("test-firebender"),
        "Firebender",
        "{R}",
        &["Human"],
        3,
        1,
    )
    .with_ability(Ability::firebending_x(Amount::Quantity {
        of: Objects::This,
        what: Quantity::Power,
    }));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, bender)
        .build();
    let bender = s.find_on_battlefield_named(P0, "Firebender").unwrap();
    let s = resolve_top(&attack(&s, P0, &[bender], P1));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 3);
}

/// Rule 106.4: "until end of turn, you don't lose unspent red mana as
/// steps and phases end" (an ability the player has until the turn ends):
/// red mana stays in the pool from step to step; other mana empties.
#[test]
fn keeping_unspent_mana_until_end_of_turn() {
    let spell = CardDefinition::instant(OracleId::new("test-keep-red"), "Keep Red", "{0}").spell(
        vec![],
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::KeepUnspentMana {
            mana: Some(ManaType::Red),
            who: Who::You,
        })]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-keep-red"),
        vec![],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 0);
}

/// Rule 106.4: "players don't lose unspent mana as steps and phases end"
/// keeps every player's mana, its controller's opponent's too; "that player
/// loses all unspent mana" empties the pool anyway.
#[test]
fn players_dont_lose_unspent_mana_and_losing_it_by_an_effect() {
    let upwelling = CardDefinition::enchantment(OracleId::new("test-well"), "Test Well", "{0}")
        .with_ability(Ability::Static(StaticAbility::KeepUnspentMana {
            mana: None,
            who: Who::Any,
        }));
    let short = CardDefinition::instant(OracleId::new("test-short"), "Test Short", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::LoseUnspentMana(PlayerRef::Target(0)),
    );
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, upwelling)
        .card_in_hand(P1, short)
        .mana(P1, ManaType::Red, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert_eq!(s.player(P1).mana_pool.get(ManaType::Red), 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    let card = s.find_in_hand_named(P1, "Test Short").unwrap();
    let s = resolve_top(
        &cast_from(&s, P1, card, vec![Target::Player(P0)], Payment::default()).unwrap(),
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert_eq!(s.player(P1).mana_pool.get(ManaType::Red), 2);
}

fn combiner(count: i32) -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-combiner"), "Test Combiner", "{4}").with_ability(
        Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::produce(ManaProduce::any_combination(Amount::Fixed(count))),
            )
        }),
    )
}

fn combination(source: ObjectId, mana: Vec<ManaType>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::ManaCombination {
            source,
            ability: 0,
            mana,
        }],
        ..Payment::default()
    }
}

/// Rules 106.1a / 605.3b: "{T}: Add two mana in any combination of colors":
/// the color of each is chosen as it's activated; colorless isn't a color.
#[test]
fn mana_in_any_combination_of_colors_is_chosen_as_its_activated() {
    let s = Scenario::new().permanent(P0, combiner(2)).build();
    let me = s.find_on_battlefield_named(P0, "Test Combiner").unwrap();
    assert!(activate(&s, P0, me, 0, vec![], Payment::default()).is_err());
    assert!(activate(&s, P0, me, 0, vec![], combination(me, vec![ManaType::Red])).is_err());
    let colorless = combination(me, vec![ManaType::Red, ManaType::Colorless]);
    assert!(activate(&s, P0, me, 0, vec![], colorless).is_err());
    let red_blue = combination(me, vec![ManaType::Red, ManaType::Blue]);
    let s = activate(&s, P0, me, 0, vec![], red_blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Rules 106.1a / 605.3b: "Add two mana in any combination of {U} and/or
/// {R}": only those types may be chosen, as it's activated or as a
/// resolving effect adds it.
#[test]
fn mana_in_any_combination_of_named_types() {
    let blue_red =
        || ManaProduce::any_combination_of(Amount::Fixed(2), vec![ManaType::Blue, ManaType::Red]);
    let source = CardDefinition::artifact(OracleId::new("test-izzet"), "Test Izzet", "{4}")
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(vec![Cost::Tap], vec![], Effect::produce(blue_red()))
        }));
    let s = Scenario::new().permanent(P0, source).build();
    let me = s.find_on_battlefield_named(P0, "Test Izzet").unwrap();
    let green = combination(me, vec![ManaType::Blue, ManaType::Green]);
    assert!(activate(&s, P0, me, 0, vec![], green).is_err());
    let s = activate(
        &s,
        P0,
        me,
        0,
        vec![],
        combination(me, vec![ManaType::Red, ManaType::Red]),
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);

    let ritual = CardDefinition::instant(OracleId::new("test-ritual"), "Test Ritual", "{0}")
        .spell(vec![], Effect::produce(blue_red()));
    let s = Scenario::new().card_in_hand(P0, ritual).build();
    let card = s.find_in_hand_named(P0, "Test Ritual").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::HybridMana { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a mana choice: {:?}", s.pending)
    };
    assert_eq!(options, &vec![ManaType::Blue, ManaType::Red]);
}

/// Rules 106.1a / 605.3b / 107.3a: "{T}, Remove X storage counters from
/// this: Add X mana in any combination of colors": X is announced as it's
/// activated, then the X colors are chosen; it pays for a spell the same
/// way, its X with it.
#[test]
fn x_mana_in_any_combination_of_colors() {
    let storage = || CounterKind::Named("storage".into());
    let crucible = CardDefinition::artifact(OracleId::new("test-crucible"), "Test Crucible", "{0}")
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap, Cost::RemoveXCounters(storage())],
                vec![],
                Effect::produce(ManaProduce::any_combination(Amount::X)),
            )
        }));
    let spell = CardDefinition::instant(OracleId::new("test-spell"), "Test Spell", "{U}{R}{G}")
        .spell(vec![], Effect::gain_life(2));
    let s = Scenario::new()
        .permanent(P0, crucible)
        .card_in_hand(P0, spell)
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Crucible").unwrap();
    let mut s = s;
    s.object_mut(me).unwrap().counters.insert(storage(), 4);
    let three = vec![ManaType::Blue, ManaType::Red, ManaType::Green];
    assert!(
        activate_x(
            &s,
            P0,
            me,
            0,
            vec![],
            combination(me, vec![ManaType::Red]),
            3
        )
        .is_err(),
        "three colors for X = 3"
    );
    let paid = activate_x(&s, P0, me, 0, vec![], combination(me, three.clone()), 3).unwrap();
    assert_eq!(paid.player(P0).mana_pool.total(), 3);
    assert_eq!(paid.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(paid.object(me).unwrap().counter(&storage()), 1);
    // The client is told how many colors to name for the X it announces.
    let info = &queries::abilities(&s, me, Some(3))[0];
    assert_eq!(info.mana_combination, 3);
    // Paying for a spell: its X travels with the payment.
    let card = s.find_in_hand_named(P0, "Test Spell").unwrap();
    let mut payment = combination(me, three);
    payment.mana_sources = Payment::tap(&[me]).mana_sources;
    payment.additional.push(AdditionalCost::ManaAbilityX {
        source: me,
        ability: 0,
        x: 3,
    });
    let s = resolve_top(&cast_from(&s, P0, card, vec![], payment).unwrap());
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 605.1b / 106.12a / 106.1a: "whenever enchanted land is tapped for
/// mana, its controller adds an additional two mana in any combination of
/// colors": a triggered mana ability whose colors are named with the
/// land's activation (`AdditionalCost::TriggeredManaChoice`, two of them).
#[test]
fn a_triggered_mana_ability_adding_mana_in_any_combination_of_colors() {
    let festival =
        CardDefinition::enchantment(OracleId::new("test-festival"), "Test Festival", "{0}")
            .with_ability(Ability::triggered(
                Trigger::TappedForMana(ObjectFilter::permanent().with_type(CardType::Land)),
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::ControllerOf(That::Triggering),
                    effect: Box::new(Effect::produce(ManaProduce::any_combination(
                        Amount::Fixed(2),
                    ))),
                },
            ));
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .permanent(P0, festival)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let chosen = Payment {
        additional: vec![AdditionalCost::TriggeredManaChoice {
            source: forest,
            mana: vec![ManaType::White, ManaType::Black],
        }],
        ..Payment::default()
    };
    let s = activate(&s, P0, forest, 0, vec![], chosen).unwrap();
    let pool = &s.player(P0).mana_pool;
    assert_eq!(pool.get(ManaType::Green), 1);
    assert_eq!(pool.get(ManaType::White), 1);
    assert_eq!(pool.get(ManaType::Black), 1);
    assert!(s.stack.is_empty(), "no stack involved");
}

/// The combination travels with the payment when the ability pays for a
/// spell.
#[test]
fn a_combination_mana_ability_pays_for_a_spell() {
    let spell = CardDefinition::instant(OracleId::new("test-spell"), "Test Spell", "{U}{R}")
        .spell(vec![], Effect::gain_life(2));
    let s = Scenario::new()
        .permanent(P0, combiner(2))
        .card_in_hand(P0, spell)
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Combiner").unwrap();
    let card = s.find_in_hand_named(P0, "Test Spell").unwrap();
    let mut payment = combination(me, vec![ManaType::Blue, ManaType::Red]);
    payment.mana_sources = Payment::tap(&[me]).mana_sources;
    let s = resolve_top(&cast_from(&s, P0, card, vec![], payment).unwrap());
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 608.2d / 106.1a: a resolving spell's "add three mana in any
/// combination of colors" asks for the color of each mana in turn.
#[test]
fn a_spell_adding_mana_in_any_combination_asks_for_each_color() {
    let ritual = CardDefinition::instant(OracleId::new("test-ritual"), "Test Ritual", "{0}").spell(
        vec![],
        Effect::produce(ManaProduce::any_combination(Amount::Fixed(3))),
    );
    let s = Scenario::new().card_in_hand(P0, ritual).build();
    let card = s.find_in_hand_named(P0, "Test Ritual").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let color = |s: &GameState, m: ManaType| {
        let Some(Decision::EffectChoice {
            choice: EffectChoice::HybridMana { options, .. },
            ..
        }) = &s.pending
        else {
            panic!("expected a mana choice: {:?}", s.pending)
        };
        let i = options.iter().position(|o| *o == m).unwrap();
        option(s, P0, i)
    };
    let s = color(&s, ManaType::Green);
    let s = color(&s, ManaType::Green);
    let s = color(&s, ManaType::Black);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);
}

/// Rules 105.1 / 106.1a: "for each color among permanents you control, add
/// one mana of that color" (Bloom Tender): no choice, colorless excluded.
#[test]
fn one_mana_of_each_color_among_permanents() {
    let tender = CardDefinition::creature(
        OracleId::new("test-tender"),
        "Test Tender",
        "{1}{G}",
        &[],
        1,
        1,
    )
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            Effect::produce(ManaProduce::EachColorAmong(
                ObjectFilter::permanent().you_control(),
            )),
        )
    }));
    let s = Scenario::new()
        .permanent(P0, tender)
        .battlefield(P0, &[SAVANNAH_LIONS, FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Tender").unwrap();
    let s = activate(&s, P0, me, 0, vec![], Payment::default()).unwrap();
    let pool = &s.player(P0).mana_pool;
    assert_eq!(pool.get(ManaType::Green), 1, "green once, however many");
    assert_eq!(pool.get(ManaType::White), 1);
    assert_eq!(pool.total(), 2);
}

/// Rule 106.12a: "whenever a player taps a basic land for mana, that player
/// adds one mana of any type that land produced" (Lavaleaper): the mana
/// goes to the player who tapped it, not the ability's controller.
#[test]
fn a_triggered_mana_ability_adds_mana_to_another_player() {
    let leaper = CardDefinition::creature(
        OracleId::new("test-leaper"),
        "Test Leaper",
        "{3}{R}",
        &[],
        4,
        4,
    )
    .with_ability(Ability::triggered(
        Trigger::TappedForMana(ObjectFilter::permanent().supertype(Supertype::Basic)),
        vec![],
        Effect::ForEachPlayer {
            players: PlayerRef::ControllerOf(That::Triggering),
            effect: Box::new(Effect::produce(ManaProduce::OneOfTypesProduced)),
        },
    ));
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, leaper)
        .battlefield(P1, &[FOREST])
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = activate(&s, P1, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P1).mana_pool.get(ManaType::Green), 2);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Rules 107.4 / 107.4e: "whenever you cast a noncreature spell with one
/// or more blue mana symbols in its mana cost, [gain] that many": a hybrid
/// symbol with blue counts.
#[test]
fn counting_the_mana_symbols_of_a_color_in_a_spells_cost() {
    let namor = CardDefinition::creature(
        OracleId::new("test-namor"),
        "Test Namor",
        "{1}{U}{U}",
        &[],
        1,
        4,
    )
    .with_ability(Ability::triggered(
        Trigger::you_cast(
            ObjectFilter::spell()
                .not_type(CardType::Creature)
                .with_mana_symbol(Color::Blue),
        ),
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Quantity {
                of: Objects::Triggering,
                what: Quantity::ManaSymbols(Color::Blue),
            },
        },
    ));
    let blue = CardDefinition::instant(OracleId::new("test-blue"), "Test Blue", "{1}{U}{U/R}")
        .spell(vec![], Effect::gain_life(0));
    let red = CardDefinition::instant(OracleId::new("test-red"), "Test Red", "{1}{R}")
        .spell(vec![], Effect::gain_life(0));
    let s = Scenario::new()
        .permanent(P0, namor)
        .card_in_hand(P0, blue)
        .card_in_hand(P0, red)
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let red = s.find_in_hand_named(P0, "Test Red").unwrap();
    let after = cast_from(&s, P0, red, vec![], Payment::from_pool()).unwrap();
    assert_eq!(after.stack.len(), 1, "no blue symbol: no trigger");
    let blue = s.find_in_hand_named(P0, "Test Blue").unwrap();
    let s = resolve_top(&cast_from(&s, P0, blue, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 22);
}

// ----- The sources of the mana spent on a spell (601.2h, 106.3) ------------

/// "Whenever you cast a spell, if mana from a Treasure was spent to cast
/// it, you gain 1 life."
fn treasure_watcher() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-treasure-watch"), "Treasure Watch", "{0}")
        .with_ability(
            Ability::triggered_if(
                Trigger::you_cast(ObjectFilter::spell()),
                Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ManaFromSourcesSpentToCast(
                            ObjectFilter::permanent().subtype("Treasure"),
                        ),
                    },
                    n: 1,
                },
                vec![],
                Effect::gain_life(1),
            )
            .with_text(
                "Whenever you cast a spell, if mana from a Treasure was spent to cast it, you gain 1 life.",
            ),
        )
}

/// Rules 601.2h / 106.3: a spell remembers the sources of the mana spent
/// on it, a Treasure sacrificed for its mana as it last existed.
#[test]
fn mana_from_a_sacrificed_treasure_was_spent_to_cast_a_spell() {
    let s = Scenario::new()
        .permanent(P0, treasure_watcher())
        .permanent(P0, cards::token(&cards::token_ids::TREASURE).unwrap())
        .battlefield(P0, &[FOREST])
        .hand(P0, &[BEAR_CUB])
        .build();
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let payment = Payment {
        mana_sources: vec![
            ManaSource::new(treasure, 0, Some(ManaType::Green)),
            ManaSource::new(forest, 0, None),
        ],
        ..Payment::default()
    };
    let s = cast(&s, P0, &BEAR_CUB, vec![], payment);
    let bear = spell_at(&s, 0);
    assert_eq!(s.object(bear).unwrap().mana_spent_sources.len(), 2);
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_none());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

/// Mana from other sources isn't mana from a Treasure.
#[test]
fn mana_from_lands_isnt_mana_from_a_treasure() {
    let s = Scenario::new()
        .permanent(P0, treasure_watcher())
        .permanent(P0, cards::token(&cards::token_ids::TREASURE).unwrap())
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::tap(&forests));
    assert_eq!(s.stack.len(), 1, "no trigger");
    assert_eq!(s.player(P0).life, 20);
}

// ----- The mana spent to activate an ability (602.2b, 106.3) -----------------

/// "{1}: You gain 1 life. If mana from a Treasure was spent to activate
/// this ability, you gain 5 life instead. If exactly two colors of mana
/// were spent, draw a card."
fn spent_watcher() -> CardDefinition {
    let treasure = Condition::AmountAtLeast {
        amount: Amount::ManaSpentToActivate(ManaSpent::FromSources(
            ObjectFilter::permanent().subtype("Treasure"),
        )),
        n: 1,
    };
    let two_colors = Condition::AmountEquals {
        amount: Amount::ManaSpentToActivate(ManaSpent::Colors),
        n: 2,
    };
    CardDefinition::artifact(OracleId::new("test-spent-watch"), "Spent Watch", "{0}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{2}").unwrap())],
            vec![],
            Effect::Sequence(vec![
                Effect::if_else(treasure, Effect::gain_life(5), Effect::gain_life(1)),
                Effect::if_else(two_colors, Effect::draw(1), Effect::Sequence(vec![])),
            ]),
        )
        .with_text("{2}: Spent watch."),
    )
}

/// Rules 602.2b / 106.3: an ability on the stack remembers the sources of
/// the mana spent to activate it (a Treasure sacrificed for its mana, as it
/// last existed) and the types of that mana.
#[test]
fn the_mana_spent_to_activate_an_ability_is_remembered() {
    let s = Scenario::new()
        .permanent(P0, spent_watcher())
        .permanent(P0, cards::token(&cards::token_ids::TREASURE).unwrap())
        .battlefield(P0, &[FOREST, MOUNTAIN, FOREST])
        .library(P0, &[FOREST; 2])
        .build();
    let watch = s.find_on_battlefield_named(P0, "Spent Watch").unwrap();
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let life = s.player(P0).life;

    // A Treasure and a Forest: Treasure mana, one color.
    let payment = Payment {
        mana_sources: vec![
            ManaSource::new(treasure, 0, Some(ManaType::Green)),
            ManaSource::new(forests[0], 0, None),
        ],
        ..Payment::default()
    };
    let paid = activate(&s, P0, watch, 0, vec![], payment).unwrap();
    assert!(
        paid.find_on_battlefield_named(P0, "Treasure Token")
            .is_none()
    );
    let done = resolve_top(&paid);
    assert_eq!(done.player(P0).life, life + 5);
    assert_eq!(done.player(P0).hand.len(), 0, "one color");

    // A Forest and a Mountain: no Treasure mana, two colors.
    let paid = activate(
        &s,
        P0,
        watch,
        0,
        vec![],
        Payment::tap(&[forests[1], mountain]),
    )
    .unwrap();
    let done = resolve_top(&paid);
    assert_eq!(done.player(P0).life, life + 1);
    assert_eq!(done.player(P0).hand.len(), 1, "two colors");

    // Two Forests: two green is one color.
    let paid = activate(&s, P0, watch, 0, vec![], Payment::tap(&forests)).unwrap();
    assert_eq!(resolve_top(&paid).player(P0).hand.len(), 0);
}

// ----- Restricted mana (106.6) -------------------------------------------------

/// A land whose mana may be spent only on spells matching `spells`.
fn restricted_land(spells: ObjectFilter) -> CardDefinition {
    land_with_restriction(ManaRestriction {
        spells: Some(spells),
        ..ManaRestriction::default()
    })
}

/// A land whose "{T}: Add {R}" mana has this restriction.
fn land_with_restriction(restriction: ManaRestriction) -> CardDefinition {
    CardDefinition::land(OracleId::new("test-restricted-land"), "Restricted Land").with_ability(
        Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Fixed(vec![ManaType::Red]),
                    restriction: Some(restriction),
                    rider: None,
                    persistent: false,
                },
            )
        }),
    )
}

/// Rules 106.6 / 601.2a: a restriction naming where the spell is cast from
/// is judged by the zone it's being cast from, while the card is still
/// there ("spend this mana only to cast spells from your hand").
#[test]
fn mana_restricted_to_spells_cast_from_hand_pays_for_one_from_hand() {
    let s = Scenario::new()
        .permanent(P0, restricted_land(ObjectFilter::spell().cast_from_hand()))
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let land = s.find_on_battlefield_named(P0, "Restricted Land").unwrap();

    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&[land]),
    );

    assert_eq!(s.stack.len(), 1);
}

#[test]
fn mana_restricted_to_spells_not_cast_from_hand_cant_pay_for_one_from_hand() {
    let s = Scenario::new()
        .permanent(
            P0,
            restricted_land(ObjectFilter::spell().not_cast_from_hand()),
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let land = s.find_on_battlefield_named(P0, "Restricted Land").unwrap();

    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::tap(&[land]),
        )
        .is_err()
    );
}

/// Rule 106.6: "this mana can't be spent to cast a nonartifact spell"
/// (Powerstones) pays for an artifact spell and for an activated ability,
/// never for a nonartifact spell.
#[test]
fn mana_that_cant_cast_nonartifact_spells() {
    let s = Scenario::new()
        .permanent(
            P0,
            land_with_restriction(ManaRestriction::cant_cast_nonartifact_spells()),
        )
        .battlefield(P0, &[MIND_STONE])
        .hand(P0, &[LIGHTNING_BOLT, SOL_RING])
        .build();
    let land = s.find_on_battlefield_named(P0, "Restricted Land").unwrap();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();

    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::tap(&[land]),
        )
        .is_err(),
        "a nonartifact spell"
    );
    let cast_ring = cast(&s, P0, &SOL_RING, vec![], Payment::tap(&[land]));
    assert_eq!(cast_ring.stack.len(), 1, "an artifact spell");
    let activated =
        activate(&s, P0, stone, 1, vec![], Payment::tap(&[land])).expect("an activated ability");
    assert_eq!(activated.stack.len(), 1);
}

/// Rules 106.6 / 702.6a: "spend this mana only to activate equip
/// abilities": any equip ability, but not an Equipment's other abilities.
#[test]
fn mana_for_equip_abilities_pays_an_equip_cost_only() {
    let equipment = CardDefinition::artifact(OracleId::new("test-gear"), "Test Gear", "{1}")
        .with_subtypes(&["Equipment"])
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
                vec![],
                Effect::gain_life(1),
            )
            .with_text("{1}: You gain 1 life."),
        )
        .with_ability(Ability::equip("{1}"));
    let s = Scenario::new()
        .permanent(
            P0,
            land_with_restriction(ManaRestriction {
                equip_abilities: true,
                ..ManaRestriction::default()
            }),
        )
        .permanent(P0, equipment)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let land = s.find_on_battlefield_named(P0, "Restricted Land").unwrap();
    let gear = s.find_on_battlefield_named(P0, "Test Gear").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();

    assert!(
        activate(&s, P0, gear, 0, vec![], Payment::tap(&[land])).is_err(),
        "not an equip ability"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            gear,
            1,
            vec![Target::Object(bear)],
            Payment::tap(&[land]),
        )
        .unwrap(),
    );
    assert_eq!(s.object(gear).unwrap().attached_to, Some(bear));
}

fn spend_as_though(mana: Option<Color>, as_color: Option<Color>) -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-lens"), "Lens", "{0}").with_ability(
        Ability::Static(StaticAbility::spend_mana_as_though(mana, as_color)),
    )
}

/// Rule 609.4b: "you may spend mana as though it were mana of any color to
/// cast Case spells": red mana pays a Case spell's {W}, but not a
/// non-Case spell's {G}, nor a Case's activated ability's {W}.
#[test]
fn spending_mana_as_though_any_color_for_some_spells_only() {
    let auditor = CardDefinition::artifact(OracleId::new("test-auditor"), "Auditor", "{0}")
        .with_ability(Ability::Static(
            StaticAbility::spend_mana_as_though(None, None)
                .for_spells(ObjectFilter::in_zone(FilterZone::Any).subtype("Case")),
        ));
    let case = CardDefinition::case(OracleId::new("test-case"), "Test Case", "{1}{W}")
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{W}").unwrap())],
                vec![],
                Effect::gain_life(1),
            )
            .with_text("{W}: You gain 1 life."),
        );
    let run = |auditor_too: bool| {
        let mut sc = Scenario::new()
            .card_in_hand(P0, case.clone())
            .hand(P0, &[BEAR_CUB])
            .mana(P0, ManaType::Red, 2);
        if auditor_too {
            sc = sc.permanent(P0, auditor.clone());
        }
        sc.build()
    };
    let s = run(false);
    let card = s.find_in_hand_named(P0, "Test Case").unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());

    let s = run(true);
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(
        cast_from(&s, P0, cub, vec![], Payment::from_pool()).is_err(),
        "Bear Cub isn't a Case"
    );
    let card = s.find_in_hand_named(P0, "Test Case").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let case = s.find_on_battlefield_named(P0, "Test Case").unwrap();
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let i = ability_index(&s, case, "You gain 1 life");
    assert!(
        activate(&s, P0, case, i, vec![], Payment::from_pool()).is_err(),
        "only to cast Case spells"
    );
}

/// Rule 609.4b: "you may spend mana as though it were mana of any color":
/// colorless mana pays a colored cost.
#[test]
fn spending_any_mana_as_though_any_color() {
    let run = |lens: bool| {
        let mut scenario = Scenario::new()
            .hand(P0, &[BEAR_CUB])
            .mana(P0, ManaType::Colorless, 2);
        if lens {
            scenario = scenario.permanent(P0, spend_as_though(None, None));
        }
        let s = scenario.build();
        let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
        cast_from(&s, P0, cub, vec![], Payment::from_pool()).is_ok()
    };
    assert!(!run(false));
    assert!(run(true));
}

/// Rule 609.4b: "you may spend white mana as though it were red mana": only
/// for red symbols.
#[test]
fn spending_one_color_as_though_another() {
    let lens = spend_as_though(Some(Color::White), Some(Color::Red));
    let run = |card: &OracleId| {
        let s = Scenario::new()
            .permanent(P0, lens.clone())
            .hand(P0, std::slice::from_ref(card))
            .mana(P0, ManaType::White, 2)
            .build();
        let id = s.find_in_hand(P0, card).unwrap();
        cast_from(&s, P0, id, vec![], Payment::from_pool()).is_ok()
    };
    assert!(run(&EXPRESSIVE_FIREDANCER), "{{1}}{{R}} paid with white");
    assert!(!run(&BEAR_CUB), "{{1}}{{G}} isn't");
}

/// Rules 106.6 / 116.2b: mana spendable only on special actions (Creeping
/// Peeper's: "to cast an enchantment spell, unlock a door, or turn a
/// permanent face up") pays the morph cost of turning a face-down
/// permanent face up, a special action; it can't pay for a creature spell
/// (Atarka Efreet cast face down for {3}).
#[test]
fn mana_restricted_to_special_actions_turns_permanents_face_up() {
    let s = Scenario::new()
        .battlefield(P0, &[CREEPING_PEEPER])
        .hand(P0, &[ATARKA_EFREET])
        .mana(P0, ManaType::Red, 5)
        .build();
    let peeper = s.find_on_battlefield(P0, &CREEPING_PEEPER).unwrap();
    let card = s.find_in_hand(P0, &ATARKA_EFREET).unwrap();
    let morph = || Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    };
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card).payment(morph()).build(),
    ));
    let efreet = *s.battlefield.last().unwrap();
    // {R}{R} left, plus the Peeper's {U}: {2}{R}.
    let s = act(&s, GameAction::activate(P0, peeper, 0).build());
    assert_eq!(s.player(P0).mana_pool.total(), 3);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, efreet)
            .payment(morph())
            .build(),
    );
    assert!(!s.object(efreet).unwrap().face_down);
    assert!(s.player(P0).mana_pool.is_empty());

    // Not a face-down creature spell's {3}.
    let s = Scenario::new()
        .battlefield(P0, &[CREEPING_PEEPER])
        .hand(P0, &[ATARKA_EFREET])
        .mana(P0, ManaType::Red, 2)
        .build();
    let peeper = s.find_on_battlefield(P0, &CREEPING_PEEPER).unwrap();
    let card = s.find_in_hand(P0, &ATARKA_EFREET).unwrap();
    let s = act(&s, GameAction::activate(P0, peeper, 0).build());
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card).payment(morph()).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Rules 107.4 / 202.1: "the number of colored mana symbols in its mana
/// cost": a hybrid symbol is one symbol ({R/G}{G}{G/W} is three), a
/// Phyrexian or monocolored hybrid symbol is colored, generic, {X} and {C}
/// aren't.
#[test]
fn colored_mana_symbols_in_a_mana_cost() {
    let counter = CardDefinition::instant(OracleId::new("test-count"), "Test Count", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::ColoredManaSymbols,
            },
        },
    );
    for (cost, n) in [("{R/G}{G}{G/W}", 3), ("{2}{B/P}{U}", 2), ("{X}{C}{2/W}", 1)] {
        let target = CardDefinition::artifact(OracleId::new("test-target"), "Test Target", cost);
        let s = Scenario::new()
            .permanent(P1, target)
            .card_in_hand(P0, counter.clone())
            .build();
        let target = s.find_on_battlefield_named(P1, "Test Target").unwrap();
        let card = s.find_in_hand_named(P0, "Test Count").unwrap();
        let s = resolve_top(
            &cast_from(
                &s,
                P0,
                card,
                vec![Target::Object(target)],
                Payment::default(),
            )
            .unwrap(),
        );
        assert_eq!(s.player(P0).life, 20 + n, "{cost}");
    }
}

/// Rule 106.1a: "add N mana in any combination of its colors": only the
/// colors of the objects named, as a resolving effect adds it or as a mana
/// ability is activated.
#[test]
fn mana_in_any_combination_of_an_objects_colors() {
    let its_colors = || {
        ManaProduce::any_combination_of_colors_of(
            Amount::Fixed(2),
            ObjectFilter::creature().you_control(),
        )
    };
    let lions_and_merfolk = || {
        Scenario::new()
            .battlefield(P0, &[SAVANNAH_LIONS])
            .permanent(
                P0,
                CardDefinition::creature(
                    OracleId::new("test-merfolk"),
                    "Test Merfolk",
                    "{U}",
                    &[],
                    1,
                    1,
                ),
            )
    };
    let ritual = CardDefinition::instant(OracleId::new("test-ritual"), "Test Ritual", "{0}")
        .spell(vec![], Effect::produce(its_colors()));
    let s = lions_and_merfolk().card_in_hand(P0, ritual).build();
    let card = s.find_in_hand_named(P0, "Test Ritual").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::HybridMana { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a mana choice: {:?}", s.pending)
    };
    assert_eq!(options, &vec![ManaType::White, ManaType::Blue]);

    let source = CardDefinition::artifact(OracleId::new("test-prism"), "Test Prism", "{4}")
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(vec![Cost::Tap], vec![], Effect::produce(its_colors()))
        }));
    let s = lions_and_merfolk().permanent(P0, source).build();
    let me = s.find_on_battlefield_named(P0, "Test Prism").unwrap();
    let red = combination(me, vec![ManaType::White, ManaType::Red]);
    assert!(activate(&s, P0, me, 0, vec![], red).is_err());
    let s = activate(
        &s,
        P0,
        me,
        0,
        vec![],
        combination(me, vec![ManaType::White, ManaType::Blue]),
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(
        queries::mana_sources(&s, P0).len(),
        0,
        "the prism is tapped"
    );
}

/// Rule 609.4b: "you may spend mana as though it were mana of any color to
/// activate [its] abilities": any mana, colorless included, pays a colored
/// symbol of those activation costs (and only of those), and `auto_payment`
/// finds it.
#[test]
fn spending_any_mana_as_though_any_color_for_its_abilities() {
    let spender = |as_any: bool| {
        let card = CardDefinition::creature(
            OracleId::new("test-spender"),
            "Test Spender",
            "{2}",
            &[],
            2,
            2,
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{G}{G}").unwrap())],
                vec![],
                Effect::gain_life(1),
            )
            .with_text("{G}{G}: You gain 1 life."),
        );
        if as_any {
            card.with_ability(Ability::Static(StaticAbility::SpendAsThoughAnyColor {
                any_type: false,
                mana: None,
                abilities_of: ObjectFilter::attached_self(),
            }))
        } else {
            card
        }
    };
    let position = |as_any: bool| {
        Scenario::new()
            .permanent(P0, spender(as_any))
            .mana(P0, ManaType::Colorless, 1)
            .mana(P0, ManaType::White, 1)
            .build()
    };
    let s = position(false);
    let me = s.find_on_battlefield_named(P0, "Test Spender").unwrap();
    assert!(activate(&s, P0, me, 0, vec![], Payment::from_pool()).is_err());
    let s = position(true);
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 21);
    assert!(s.player(P0).mana_pool.is_empty());

    // The client's payment: two Plains pay {G}{G}.
    let s = Scenario::new()
        .permanent(P0, spender(true))
        .battlefield(P0, &[PLAINS, PLAINS])
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Spender").unwrap();
    assert!(queries::can_activate(&s, P0, me, 0));
    let action = queries::auto_payment(&s, &GameAction::activate(P0, me, 0).build()).unwrap();
    let s = resolve_top(&apply(&s, action, &ApplyFlags::NONE).unwrap());
    assert_eq!(s.player(P0).life, 21);
}

/// Rules 605.3b / 608.2h: a mana ability's amount reads the object its cost
/// sacrificed ("add {C} equal to the sacrificed artifact's mana value"), as
/// it last existed.
#[test]
fn a_mana_ability_adds_mana_by_the_object_sacrificed_for_its_cost() {
    let altar = CardDefinition::artifact(OracleId::new("test-smelter"), "Smelter", "{1}")
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                )],
                vec![],
                Effect::produce(ManaProduce::ChoiceCounted {
                    options: vec![ManaType::Colorless],
                    count: Amount::Quantity {
                        of: Objects::PaidForCost,
                        what: Quantity::ManaValue,
                    },
                }),
            )
        }));
    let relic = CardDefinition::artifact(OracleId::new("test-relic"), "Relic", "{3}");
    let s = Scenario::new()
        .permanent(P0, altar)
        .permanent(P0, relic)
        .build();
    let smelter = s.find_on_battlefield_named(P0, "Smelter").unwrap();
    let relic = s.find_on_battlefield_named(P0, "Relic").unwrap();
    let s = activate(
        &s,
        P0,
        smelter,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(relic)],
            ..Payment::default()
        },
    )
    .unwrap();
    assert!(s.find_in_graveyard_named(P0, "Relic").is_some());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 3);
}

/// Rules 106.6 / 101.2: "{T}: Add {G}. If that mana is spent on a creature
/// spell, that spell can't be countered": a Counterspell does nothing to a
/// creature spell cast with it; one cast without it is countered.
#[test]
fn mana_whose_spell_cant_be_countered() {
    let spring = CardDefinition::land(OracleId::new("test-spring"), "Soul Spring").with_ability(
        Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Fixed(vec![ManaType::Green]),
                    restriction: None,
                    rider: Some(ManaRider::SpellCantBeCountered {
                        spells: ObjectFilter::spell().with_type(CardType::Creature),
                    }),
                    persistent: false,
                },
            )
        }),
    );
    let run = |with_spring: bool| {
        let s = Scenario::new()
            .permanent(P0, spring.clone())
            .battlefield(P0, &[FOREST, FOREST])
            .hand(P0, &[GRIZZLY_BEARS])
            .hand(P1, &[COUNTERSPELL])
            .mana(P1, ManaType::Blue, 2)
            .build();
        let spring = s.find_on_battlefield_named(P0, "Soul Spring").unwrap();
        let forests: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.card.name == "Forest")
            .map(|o| o.id)
            .collect();
        let sources = if with_spring {
            vec![spring, forests[0]]
        } else {
            forests
        };
        let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::tap(&sources));
        let bears = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P0));
        let s = cast(
            &s,
            P1,
            &COUNTERSPELL,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        }
    };
    assert!(run(true).find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let countered = run(false);
    assert!(countered.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(countered.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn a_tapped_for_mana_replacement_triples_and_combines_with_doubling() {
    // Rule 106.12b: Virtue of Strength produces three times as much; with
    // Mana Reflection, either order gives six times as much (614.1a).
    let s = tap_forest(&[VIRTUE_OF_STRENGTH_GARENBRIG_GROWTH]);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 3);
    let s = tap_forest(&[VIRTUE_OF_STRENGTH_GARENBRIG_GROWTH, MANA_REFLECTION]);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 6);
}

/// Rules 602.1 / 605.1a: "creatures with activated abilities that aren't
/// mana abilities" counts keyword activated abilities (equip, cycling) and
/// not mana abilities; with mana abilities counted, "another activated
/// ability" is at least two.
#[test]
fn objects_with_activated_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[CARRION_ANTS, LLANOWAR_ELVES, GRIZZLY_BEARS])
        .graveyard(P0, &[ACCORDERS_SHIELD])
        .build();
    let ants = s.find_on_battlefield(P0, &CARRION_ANTS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let shield = s.find_in_graveyard(P0, &ACCORDERS_SHIELD).unwrap();
    let matching = |filter: ObjectFilter| s.objects_matching(&filter, P0, None);
    let nonmana = ObjectFilter::in_zone(FilterZone::Any).with_activated_abilities(1, false);
    let found = matching(nonmana);
    assert!(
        found.contains(&ants) && found.contains(&shield),
        "equip counts"
    );
    assert!(!found.contains(&elves) && !found.contains(&bears));
    let any = matching(ObjectFilter::permanent().with_activated_abilities(1, true));
    assert!(any.contains(&elves) && !any.contains(&bears));
    assert!(matching(ObjectFilter::permanent().with_activated_abilities(2, true)).is_empty());
}

/// Rules 903.3 / 903.4f: outside a Commander game no player has a
/// commander: "add one mana of any color in your commander's color
/// identity" adds no mana (its cost is still paid), and "whenever your
/// commander enters" never triggers.
#[test]
fn commander_references_without_a_commander() {
    let tower = CardDefinition::land(OracleId::new("test-tower"), "Test Tower").with_ability(
        Ability::mana_ability(
            vec![Cost::Tap],
            Effect::ProduceMana {
                mana: ManaProduce::CommanderColorIdentity,
                restriction: None,
                rider: None,
                persistent: false,
            },
        ),
    );
    let tome = CardDefinition::artifact(OracleId::new("test-tome"), "Test Tome", "{2}")
        .with_ability(Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .commander()
                    .owned_by(ControllerFilter::You),
            ),
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .permanent(P0, tower)
        .permanent(P0, tome)
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let tower = s.find_on_battlefield_named(P0, "Test Tower").unwrap();
    let s = act(&s, GameAction::activate(P0, tower, 0).build());
    assert!(s.object(tower).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.total(), 2, "no mana added");
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.stack.is_empty(), "no creature is a commander");
}

// ----- A mana ability activated only as a sorcery (602.5d, 605.3a) -----------------------

/// "{R}, Return this creature to its owner's hand: Add {C}{C}{R}. Activate
/// only as a sorcery."
fn sorcery_speed_mana_creature() -> CardDefinition {
    let ability = Ability::mana_ability(
        vec![
            Cost::Mana(ManaCost::parse("{R}").unwrap()),
            Cost::ReturnThisToHand,
        ],
        Effect::produce(ManaProduce::Fixed(vec![
            ManaType::Colorless,
            ManaType::Colorless,
            ManaType::Red,
        ])),
    )
    .activate_only_as_sorcery();
    CardDefinition::creature(
        OracleId::new("test-ignus"),
        "Test Ignus",
        "{2}{R}",
        &["Elemental"],
        2,
        2,
    )
    .with_ability(ability)
}

/// Rule 602.5d: on its own, it's activated when a sorcery could be cast.
#[test]
fn a_sorcery_speed_mana_ability_works_on_its_own_in_a_main_phase() {
    let s = Scenario::new()
        .permanent(P0, sorcery_speed_mana_creature())
        .mana(P0, ManaType::Red, 1)
        .build();
    let ignus = s
        .permanents()
        .find(|o| o.card.name == "Test Ignus")
        .unwrap()
        .id;
    let s = apply(
        &s,
        GameAction::activate(P0, ignus, 0)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Rules 602.5d / 601.2g: while a spell is being cast it's on the stack,
/// so a mana ability activated only as a sorcery can't pay for it.
#[test]
fn a_sorcery_speed_mana_ability_cant_pay_for_a_spell() {
    let s = Scenario::new()
        .permanent(P0, sorcery_speed_mana_creature())
        .mana(P0, ManaType::Red, 1)
        .card_in_hand(
            P0,
            CardDefinition::artifact(OracleId::new("test-rock"), "Test Rock", "{3}"),
        )
        .build();
    let ignus = s
        .permanents()
        .find(|o| o.card.name == "Test Ignus")
        .unwrap()
        .id;
    let rock = s.find_in_hand_named(P0, "Test Rock").unwrap();
    let payment = Payment {
        mana_sources: vec![ManaSource::new(ignus, 0, None)],
        ..Payment::from_pool()
    };
    assert!(
        apply(
            &s,
            GameAction::cast(P0, rock).payment(payment).build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

/// Rule 106.1a: "add two mana of any one color and two mana of any other
/// color": the first color is chosen among the five, the second among the
/// four others.
#[test]
fn mana_of_two_different_colors() {
    let paths = CardDefinition::instant(OracleId::new("test-paths"), "Paths", "{0}").spell(
        vec![],
        Effect::ProduceMana {
            mana: ManaProduce::DifferentColors {
                options: vec![
                    ManaType::White,
                    ManaType::Blue,
                    ManaType::Black,
                    ManaType::Red,
                    ManaType::Green,
                ],
                counts: vec![2, 2],
            },
            restriction: None,
            rider: None,
            persistent: false,
        },
    );
    let s = Scenario::new().card_in_hand(P0, paths).build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-paths"),
        vec![],
        Payment::default(),
    ));
    let options = |s: &GameState| match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::HybridMana { options, .. },
            ..
        }) => options.clone(),
        other => panic!("expected a mana choice: {other:?}"),
    };
    assert_eq!(options(&s).len(), 5);
    let red = options(&s)
        .iter()
        .position(|m| *m == ManaType::Red)
        .unwrap();
    let s = option(&s, P0, red);
    assert_eq!(options(&s).len(), 4, "not red again");
    assert!(!options(&s).contains(&ManaType::Red));
    let green = options(&s)
        .iter()
        .position(|m| *m == ManaType::Green)
        .unwrap();
    let s = option(&s, P0, green);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
}

/// Rules 106.1a / 605.3b: a mana ability adding "two mana of different
/// colors": activated by itself it asks for each color; in a payment the
/// colors are named, never twice the same, and an automatic payment finds
/// them.
#[test]
fn rule_106_1a_a_mana_ability_adds_mana_of_different_colors() {
    let prism = test_land(
        "Prism",
        ManaProduce::DifferentColors {
            options: ManaType::ALL[..5].to_vec(),
            counts: vec![1, 1],
        },
    );
    let spell = |name: &str, cost: &str| {
        CardDefinition::sorcery(OracleId::new(name), name, cost).spell(vec![], Effect::gain_life(1))
    };
    let s = Scenario::new()
        .permanent(P0, prism)
        .card_in_hand(P0, spell("Red Green", "{R}{G}"))
        .card_in_hand(P0, spell("Red Red", "{R}{R}"))
        .build();
    let prism = s.find_on_battlefield_named(P0, "Prism").unwrap();
    let source = mana_source(&s, P0, prism);
    assert_eq!(
        (source.combination, source.combination_counts.clone()),
        (2, vec![1, 1])
    );
    assert_eq!(source.different_colors().len(), 10);

    let asked = activate(&s, P0, prism, 0, vec![], Payment::default()).unwrap();
    let options = |s: &GameState| match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::HybridMana { options, .. },
            ..
        }) => options.clone(),
        other => panic!("expected a mana choice: {other:?}"),
    };
    assert_eq!(options(&asked).len(), 5);
    let second = option(&asked, P0, 0);
    assert_eq!(options(&second).len(), 4);
    let done = option(&second, P0, 0);
    assert!(done.pending.is_none());
    assert_eq!(done.player(P0).mana_pool.total(), 2);

    let named = |mana: &[ManaType]| Payment {
        additional: vec![AdditionalCost::ManaCombination {
            source: prism,
            ability: 0,
            mana: mana.to_vec(),
        }],
        ..Payment::default()
    };
    let (red, green) = (ManaType::Red, ManaType::Green);
    let s2 = activate(&s, P0, prism, 0, vec![], named(&[red, green])).unwrap();
    assert!(s2.pending.is_none());
    assert_eq!(s2.player(P0).mana_pool.get(red), 1);
    assert_eq!(s2.player(P0).mana_pool.get(green), 1);
    for bad in [vec![red, red], vec![red], vec![red, ManaType::Colorless]] {
        assert!(activate(&s, P0, prism, 0, vec![], named(&bad)).is_err());
    }

    let pay = |name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        queries::auto_payment(&s, &GameAction::cast(P0, card).build())
    };
    let paid = act(&s, pay("Red Green").unwrap());
    assert_eq!(paid.stack.len(), 1);
    assert_eq!(paid.player(P0).mana_pool.total(), 0);
    assert!(pay("Red Red").is_err());
}

/// Rules 107.4h / 106.3: {S} is paid with mana produced by a snow source,
/// of any type; mana from a nonsnow source can't pay it; a generic
/// reduction doesn't reduce it.
#[test]
fn snow_mana_pays_snow_symbols() {
    let flake = CardDefinition::creature(OracleId::new("test-flake"), "Flake", "{1}{S}", &[], 1, 1);
    let s = Scenario::new()
        .card_in_hand(P0, flake.clone())
        .battlefield(P0, &[FOREST, MOUNTAIN])
        .build();
    let lands = vec![
        s.find_on_battlefield(P0, &FOREST).unwrap(),
        s.find_on_battlefield(P0, &MOUNTAIN).unwrap(),
    ];
    let err = try_cast(
        &s,
        P0,
        &OracleId::new("test-flake"),
        vec![],
        Payment::tap(&lands),
    );
    assert!(err.is_err(), "no snow mana");

    let s = Scenario::new()
        .card_in_hand(P0, flake)
        .battlefield(P0, &[SNOW_COVERED_FOREST, MOUNTAIN])
        .build();
    let lands = vec![
        s.find_on_battlefield(P0, &SNOW_COVERED_FOREST).unwrap(),
        s.find_on_battlefield(P0, &MOUNTAIN).unwrap(),
    ];
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-flake"),
        vec![],
        Payment::tap(&lands),
    ));
    assert!(s.find_on_battlefield_named(P0, "Flake").is_some());
}

/// Rules 106.11 / 118.7g: {S} added to a pool is colorless mana; a cost
/// reduced by {S} is reduced by generic mana.
#[test]
fn snow_symbols_added_or_reducing() {
    let add = CardDefinition::instant(OracleId::new("test-add-snow"), "Add Snow", "{0}").spell(
        vec![],
        Effect::ProduceMana {
            mana: ManaProduce::Symbols(vec![ManaSymbol::Snow]),
            restriction: None,
            rider: None,
            persistent: false,
        },
    );
    let s = Scenario::new().card_in_hand(P0, add).build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-add-snow"),
        vec![],
        Payment::default(),
    ));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

/// Rules 107.4h / 601.2h: "the amount of {S} spent to cast this spell"
/// counts the mana from snow sources that paid it (judged as each was
/// produced); "if {S} of any of that spell's colors was spent" only those
/// of its colors. The query marks snow mana sources.
#[test]
fn snow_mana_spent_to_cast() {
    let lore = CardDefinition::sorcery(OracleId::new("test-snow-lore"), "Snow Lore", "{2}{G}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::SnowManaSpentToCast,
                    },
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Scaled(
                        Box::new(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::SnowManaOfItsColorsSpentToCast,
                        }),
                        10,
                    ),
                },
            ]),
        );
    let s = Scenario::new()
        .card_in_hand(P0, lore)
        .battlefield(P0, &[SNOW_COVERED_FOREST, SNOW_COVERED_ISLAND, MOUNTAIN])
        .build();
    let sources = mtg_engine::queries::mana_sources(&s, P0);
    assert_eq!(sources.iter().filter(|m| m.snow).count(), 2);
    let lands: Vec<ObjectId> = sources.iter().map(|m| m.object).collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-snow-lore"),
        vec![],
        Payment::tap(&lands),
    ));
    // Two snow mana; one of them green.
    assert_eq!(s.player(P0).life, 20 + 2 + 10);
}

/// Rules 609.4b / 107.4h: "you may spend mana from snow sources as though
/// it were mana of any color": snow mana of another type pays a colored
/// symbol; nonsnow mana doesn't.
#[test]
fn snow_mana_spent_as_though_any_color() {
    let rime = CardDefinition::enchantment(OracleId::new("test-rime"), "Rime", "{0}").with_ability(
        Ability::Static(StaticAbility::spend_mana_as_though(None, None).from_snow_sources()),
    );
    let s = Scenario::new()
        .permanent(P0, rime.clone())
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[SNOW_COVERED_FOREST])
        .build();
    let forest = s.find_on_battlefield(P0, &SNOW_COVERED_FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&[forest]),
    ));
    assert_eq!(s.player(P1).life, 17);

    let s = Scenario::new()
        .permanent(P0, rime)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[FOREST])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::tap(&[forest])
        )
        .is_err()
    );
}

fn devotee(cost: &str) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-devotee-{cost}")),
        "Test Devotee",
        cost,
        &["Human"],
        1,
        1,
    )
}

fn altar() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-altar"), "Test Altar", "{3}")
        .with_ability(Ability::Static(StaticAbility::DevotionModifier(1)))
}

/// "You gain life equal to your devotion to [colors]."
fn devotion_meter(colors: Vec<Color>) -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-meter"), "Test Meter", "{0}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Devotion(colors),
        },
    )
}

fn devotion_measured(s: &GameState) -> i32 {
    let life = s.player(P0).life;
    let card = s.find_in_hand_named(P0, "Test Meter").unwrap();
    let s = resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap());
    s.player(P0).life - life
}

/// Rule 700.5a: "Your devotion to each color and each combination of colors
/// is increased by one": once per count, however many colors it's to, and
/// even with no symbols of them.
#[test]
fn an_effect_that_modifies_devotion_adds_once_to_each_count() {
    let s = Scenario::new()
        .permanent(P0, devotee("{B}{B}"))
        .permanent(P0, altar())
        .card_in_hand(P0, devotion_meter(vec![Color::Black]))
        .build();
    assert_eq!(devotion_measured(&s), 3);
    let s = Scenario::new()
        .permanent(P0, devotee("{B}{B}"))
        .permanent(P0, altar())
        .card_in_hand(P0, devotion_meter(vec![Color::Black, Color::Red]))
        .build();
    assert_eq!(devotion_measured(&s), 3, "+1, not +2");
    let s = Scenario::new()
        .permanent(P0, altar())
        .card_in_hand(P0, devotion_meter(vec![Color::Green]))
        .build();
    assert_eq!(devotion_measured(&s), 1);
    // An opponent's doesn't count for you.
    let s = Scenario::new()
        .permanent(P1, altar())
        .card_in_hand(P0, devotion_meter(vec![Color::Green]))
        .build();
    assert_eq!(devotion_measured(&s), 0);
}

/// Rules 700.5 / 106.1a / 605.3b: "{T}: Choose a color. Add an amount of
/// mana of that color equal to your devotion to that color": counted for
/// the color chosen as the mana ability is activated.
#[test]
fn mana_equal_to_devotion_to_the_chosen_color() {
    let lotus = CardDefinition::artifact(OracleId::new("test-lotus"), "Test Lotus", "{4}")
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: vec![
                    ManaType::White,
                    ManaType::Blue,
                    ManaType::Black,
                    ManaType::Red,
                    ManaType::Green,
                ],
                count: Amount::DevotionToChosenColor,
            }),
        ));
    let s = Scenario::new()
        .permanent(P0, devotee("{B}{B}"))
        .permanent(P0, devotee("{G}"))
        .permanent(P0, lotus)
        .build();
    let lotus = s.find_on_battlefield_named(P0, "Test Lotus").unwrap();
    let black = activate_for_mana(&s, P0, lotus, 0, Payment::default(), ManaType::Black).unwrap();
    assert_eq!(black.player(P0).mana_pool.total(), 2);
    let green = activate_for_mana(&s, P0, lotus, 0, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(green.player(P0).mana_pool.total(), 1);
}

/// Rules 106.6 / 109.2: "spend this mana only to activate abilities of
/// creatures" means creatures on the battlefield: it pays for a creature's
/// ability, not for a creature card's cycling from hand; "of creature
/// sources" (any zone) pays for both.
#[test]
fn mana_for_abilities_of_creatures_is_judged_on_the_battlefield() {
    let pumper = CardDefinition::creature(
        OracleId::new("test-pumper"),
        "Pumper",
        "{1}",
        &["Test"],
        1,
        1,
    )
    .with_ability(Ability::activated(
        vec![Cost::Mana(ManaCost::parse("{1}{R}").unwrap())],
        vec![],
        Effect::pump_self(1, 1),
    ));
    let position = |abilities_of: ObjectFilter| {
        let land = land_with_restriction(ManaRestriction {
            abilities_of: Some(abilities_of),
            ..ManaRestriction::default()
        });
        Scenario::new()
            .permanent(P0, land.clone())
            .permanent(P0, land)
            .permanent(P0, pumper.clone())
            .hand(P0, &[KULRATH_ZEALOT])
            .library(P0, &[MOUNTAIN])
            .build()
    };
    let try_both = |s: &GameState| {
        let lands: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.card.name == "Restricted Land")
            .map(|o| o.id)
            .collect();
        let pumper = s.find_on_battlefield_named(P0, "Pumper").unwrap();
        let zealot = s.find_in_hand(P0, &KULRATH_ZEALOT).unwrap();
        let cycling = s
            .abilities_of(zealot)
            .iter()
            .position(|a| matches!(a, Ability::Cycling { .. }))
            .unwrap();
        (
            activate(s, P0, pumper, 0, vec![], Payment::tap(&lands)).is_ok(),
            activate(s, P0, zealot, cycling, vec![], Payment::tap(&lands)).is_ok(),
        )
    };
    assert_eq!(
        try_both(&position(ObjectFilter::creature())),
        (true, false),
        "abilities of creatures: the creature's, not the card's in hand"
    );
    assert_eq!(
        try_both(&position(
            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature)
        )),
        (true, true),
        "abilities of creature sources: both"
    );
}

/// Rules 614.1c / 122.6a: "other creatures you control enter with an
/// additional +1/+1 counter on them for each mana from a Treasure spent to
/// cast them": the number is judged for each entering creature
/// (`Objects::Affected`), not for the static's source.
#[test]
fn enters_with_counters_counted_for_the_entering_creature() {
    let painter = CardDefinition::enchantment(OracleId::new("test-painter"), "Test Painter", "{0}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::creature().you_control().other(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Quantity {
                of: Objects::Affected,
                what: Quantity::ManaFromSourcesSpentToCast(
                    ObjectFilter::permanent().subtype("Treasure"),
                ),
            },
            condition: None,
        }));
    let s = Scenario::new()
        .permanent(P0, painter)
        .permanent(P0, cards::token(&cards::token_ids::TREASURE).unwrap())
        .battlefield(P0, &[FOREST])
        .hand(P0, &[BEAR_CUB])
        .build();
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let payment = Payment {
        mana_sources: vec![
            ManaSource::new(treasure, 0, Some(ManaType::Green)),
            ManaSource::new(forest, 0, None),
        ],
        ..Payment::default()
    };
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], payment));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Rules 106.6 / 717.2a: mana spendable "only to gain a Class level" pays a
/// Class's level-up ability, and nothing else.
#[test]
fn mana_only_to_gain_a_class_level() {
    let channeler = CardDefinition::creature(
        OracleId::new("test-channeler"),
        "Test Channeler",
        "{0}",
        &["Wizard"],
        1,
        1,
    )
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![ManaType::Red]),
                restriction: Some(ManaRestriction {
                    class_levels: true,
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        )
    }));
    let class = CardDefinition::class(OracleId::new("test-class"), "Test Class", "{0}")
        .class_level(2, "{R}", vec![]);
    let s = Scenario::new()
        .permanent(P0, channeler)
        .permanent(P0, class)
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Channeler").unwrap();
    let class = s.find_on_battlefield_named(P0, "Test Class").unwrap();
    let s = activate_for_mana(&s, P0, me, 0, Payment::default(), ManaType::Red).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).is_err(),
        "not for a spell"
    );
    let level = ability_index(&s, class, "Level 2");
    assert!(activate(&s, P0, class, level, vec![], Payment::from_pool()).is_ok());
}

/// Rule 106.7: "add one mana of any type that a land you control could
/// produce. If [condition], add three mana of that type instead": one
/// mana ability, the type chosen among those the lands could produce and
/// the amount decided as it resolves.
#[test]
fn rule_106_7_could_produce_with_an_amount() {
    let druid = |counters: bool| {
        let card =
            CardDefinition::creature(OracleId::new("test-druid"), "Druid", "{0}", &["Elf"], 0, 2)
                .with_ability(Ability::Activated(ActivatedAbility {
                    mana_ability: true,
                    ..ActivatedAbility::new(
                        vec![Cost::Tap],
                        vec![],
                        Effect::produce(
                            ManaProduce::could_produce(
                                ObjectFilter::permanent()
                                    .with_type(CardType::Land)
                                    .you_control(),
                                false,
                            )
                            .with_count(Amount::IfElse {
                                condition: Box::new(Condition::Matches {
                                    what: Objects::This,
                                    filter: ObjectFilter::attached_self()
                                        .with_counter(CounterKind::PlusOnePlusOne),
                                }),
                                then: Box::new(Amount::Fixed(3)),
                                otherwise: Box::new(Amount::Fixed(1)),
                            }),
                        ),
                    )
                }));
        let s = Scenario::new()
            .permanent(P0, card)
            .battlefield(P0, &[FOREST, ISLAND])
            .build();
        let id = s.find_on_battlefield_named(P0, "Druid").unwrap();
        let mut s = s;
        if counters {
            s.object_mut(id)
                .unwrap()
                .counters
                .insert(CounterKind::PlusOnePlusOne, 1);
        }
        (s, id)
    };
    let (s, id) = druid(false);
    assert_eq!(s.mana_choices(id, 0), vec![ManaType::Blue, ManaType::Green]);
    let s1 = activate_for_mana(&s, P0, id, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s1.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(activate_for_mana(&s, P0, id, 0, Payment::default(), ManaType::Red).is_err());
    let (s, id) = druid(true);
    let s3 = activate_for_mana(&s, P0, id, 0, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s3.player(P0).mana_pool.get(ManaType::Green), 3);
}

/// Rules 106.6 / 400.7a / 614.1c / 614.12: "if that mana is spent on a
/// creature spell, it gains [an ability]": riot (asked as it enters), or
/// "enters with an additional +1/+1 counter"; the ability carries over to
/// the permanent the spell becomes and modifies how it enters.
#[test]
fn rule_106_6_mana_that_gives_its_spell_an_ability() {
    let spring = |ability: Ability| {
        CardDefinition::land(OracleId::new("test-spring"), "Gift Spring").with_ability(
            Ability::Activated(ActivatedAbility {
                mana_ability: true,
                ..ActivatedAbility::new(
                    vec![Cost::Tap],
                    vec![],
                    Effect::ProduceMana {
                        mana: ManaProduce::Fixed(vec![ManaType::Green]),
                        restriction: None,
                        rider: Some(ManaRider::SpellGainsAbility {
                            spells: ObjectFilter::spell().with_type(CardType::Creature),
                            ability: Box::new(ability),
                        }),
                        persistent: false,
                    },
                )
            }),
        )
    };
    let run = |ability: Ability| {
        let s = Scenario::new()
            .permanent(P0, spring(ability))
            .battlefield(P0, &[FOREST])
            .hand(P0, &[GRIZZLY_BEARS])
            .build();
        let spring = s.find_on_battlefield_named(P0, "Gift Spring").unwrap();
        let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
        resolve_top(&cast(
            &s,
            P0,
            &GRIZZLY_BEARS,
            vec![],
            Payment::tap(&[spring, forest]),
        ))
    };
    let s = run(Ability::riot());
    assert!(
        matches!(s.pending, Some(Decision::EnterChoice { .. })),
        "riot is asked: {:?}",
        s.pending
    );
    let s = run(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: None,
    }));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Rules 106.12b / 614.1a: "if a land is tapped for two or more mana, it
/// produces {C} instead of any other type and amount": a land tapped for
/// {G}{G} produces {C}; one tapped for {G} is unchanged.
#[test]
fn rule_106_12b_tapped_for_two_or_more_produces_colorless_instead() {
    let sphere = CardDefinition::artifact(OracleId::new("test-sphere"), "Sphere", "{0}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::tapped_for_mana(
                ObjectFilter::permanent().with_type(CardType::Land),
            )
            .producing_at_least(2),
            instead: Instead::Produces(vec![ManaType::Colorless]),
        }));
    let grove = CardDefinition::land(OracleId::new("test-grove"), "Twin Grove").with_ability(
        Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Green, ManaType::Green])),
            )
        }),
    );
    let s = Scenario::new()
        .permanent(P0, sphere)
        .permanent(P0, grove)
        .battlefield(P0, &[FOREST])
        .build();
    let grove = s.find_on_battlefield_named(P0, "Twin Grove").unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = activate(&s, P0, grove, 0, vec![], Payment::default()).unwrap();
    let pool = &s.player(P0).mana_pool;
    assert_eq!(
        (pool.get(ManaType::Colorless), pool.get(ManaType::Green)),
        (1, 0)
    );
    let s = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

/// Rules 106.6 / 107.4c: mana "spend this mana only to ... pay a cost
/// that contains {C}" pays any part of a spell's cost with a {C} in it,
/// whatever the spell is, and nothing of a cost without one.
#[test]
fn mana_for_costs_that_contain_c_pays_only_those() {
    let with_c = CardDefinition::sorcery(OracleId::new("test-with-c"), "With C", "{C}{R}")
        .spell(vec![], Effect::gain_life(1));
    let without_c = CardDefinition::sorcery(OracleId::new("test-without-c"), "Without C", "{1}{R}")
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .permanent(
            P0,
            land_with_restriction(ManaRestriction {
                costs_with_colorless_symbol: true,
                ..ManaRestriction::default()
            }),
        )
        .card_in_hand(P0, with_c)
        .card_in_hand(P0, without_c)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let land = s.find_on_battlefield_named(P0, "Restricted Land").unwrap();
    let without = s.find_in_hand_named(P0, "Without C").unwrap();
    assert!(cast_from(&s, P0, without, vec![], Payment::tap(&[land])).is_err());
    let with = s.find_in_hand_named(P0, "With C").unwrap();
    let s = resolve_top(&cast_from(&s, P0, with, vec![], Payment::tap(&[land])).unwrap());
    assert_eq!(s.player(P0).life, 21);
}

/// Rules 106.6 / 107.3: "spend this mana only on costs that contain {X}"
/// (Rosheen Meanderer): the mana pays any part of a cost with {X}, and
/// nothing else.
#[test]
fn rule_106_6_mana_spent_only_on_costs_that_contain_x() {
    let blast = CardDefinition::sorcery(OracleId::new("test-blast"), "Test Blast", "{X}{2}").spell(
        vec![TargetSpec::any_target()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::X,
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[ROSHEEN_MEANDERER])
        .card_in_hand(P0, blast)
        .hand(P0, &[BEAR_CUB])
        .build();
    let rosheen = s.find_on_battlefield(P0, &ROSHEEN_MEANDERER).unwrap();
    let s = activate_for_mana(&s, P0, rosheen, 0, Payment::default(), ManaType::Colorless).unwrap();
    assert_eq!(s.player(P0).mana_pool.units.len(), 4);
    // Bear Cub's {1}{G} has no {X}: none of it is usable.
    let with_generic = ManaRestriction::only_costs_with_x();
    assert!(with_generic.costs_with_x);
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s1 = Scenario::new().mana(P0, ManaType::Green, 1).add_to(&s);
    assert!(cast_from(&s1, P0, bear, vec![], Payment::from_pool()).is_err());
    // X = 2: {2}{2}, all four from Rosheen, the {2} as well as the X.
    let blast = s.find_in_hand_named(P0, "Test Blast").unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, blast)
            .targets(vec![Target::Player(P1)])
            .x(2)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.player(P0).mana_pool.units.is_empty());
}

/// Rules 106.6 / 601.2f: an activation cost with {X} still contains it when
/// a reduction has cut into the mana X was chosen to be.
#[test]
fn mana_for_costs_with_x_pays_an_ability_whose_x_is_reduced() {
    let altar = CardDefinition::enchantment(OracleId::new("test-altar"), "Test Altar", "{1}")
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{X}{2}").unwrap())],
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::X,
                },
            )
            .with_text("{X}{2}: You gain X life."),
        );
    let reducer = CardDefinition::enchantment(OracleId::new("test-reducer"), "Reducer", "{1}")
        .with_ability(Ability::Static(StaticAbility::activation_cost_reduction(
            ObjectFilter::permanent(),
            Amount::Fixed(3),
        )));
    let s = Scenario::new()
        .battlefield(P0, &[ROSHEEN_MEANDERER])
        .permanent(P0, altar)
        .permanent(P0, reducer)
        .build();
    let rosheen = s.find_on_battlefield(P0, &ROSHEEN_MEANDERER).unwrap();
    let altar = s
        .find_on_battlefield(P0, &OracleId::new("test-altar"))
        .unwrap();
    let s = activate_for_mana(&s, P0, rosheen, 0, Payment::default(), ManaType::Colorless).unwrap();
    // {4}{2} less {3}: three of Rosheen's four mana.
    let s = activate_x(&s, P0, altar, 0, vec![], Payment::from_pool(), 4).unwrap();
    assert_eq!(s.player(P0).mana_pool.units.len(), 1);
    assert_eq!(resolve_top(&s).player(P0).life, 24);
}

/// "Exile this card from your hand: Add {R}." (Simian Spirit Guide's
/// shape).
fn spirit_guide() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-guide"),
        "Guide",
        "{2}{R}",
        &["Ape"],
        2,
        2,
    )
    .with_ability(Ability::mana_ability(
        vec![Cost::ExileThisFromHand],
        Effect::produce(ManaProduce::Fixed(vec![ManaType::Red])),
    ))
}

/// Rules 605.1a / 113.6j / 601.2g: a mana ability of a card in hand whose
/// cost exiles it from there functions in the hand: it can pay for a
/// spell, the mana-source query lists it, and auto-payment spends it only
/// when no permanent can pay.
#[test]
fn rule_605_1a_mana_ability_of_a_card_in_hand_pays_for_a_spell() {
    let s = Scenario::new()
        .card_in_hand(P0, spirit_guide())
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let guide = s.find_in_hand_named(P0, "Guide").unwrap();
    assert!(
        mtg_engine::queries::mana_sources(&s, P0)
            .iter()
            .any(|m| m.object == guide)
    );
    let cast = |s: &GameState| {
        let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
        let action = GameAction::cast(P0, bolt)
            .targets(vec![Target::Player(P1)])
            .build();
        let auto = mtg_engine::queries::auto_payment(s, &action).unwrap();
        apply(s, auto, &ApplyFlags::NONE).unwrap()
    };
    let paid = cast(&s);
    assert!(
        paid.find_in_hand_named(P0, "Guide").is_none(),
        "exiled for the mana"
    );

    let s = Scenario::new()
        .card_in_hand(P0, spirit_guide())
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[MOUNTAIN])
        .build();
    let paid = cast(&s);
    assert!(
        paid.find_in_hand_named(P0, "Guide").is_some(),
        "the Mountain paid"
    );
}

/// "{T}: Choose a player. That player adds {G}{G}{G}." (Valleymaker's
/// shape).
fn valley_card() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-valley"), "Valley", "{0}").with_ability(
        Ability::mana_ability(
            vec![Cost::Tap],
            Effect::ForEachPlayer {
                players: PlayerRef::ChosenForManaAbility,
                effect: Box::new(Effect::produce(ManaProduce::Fixed(vec![
                    ManaType::Green,
                    ManaType::Green,
                    ManaType::Green,
                ]))),
            },
        ),
    )
}

/// Rules 605.1a / 605.3a / 106.4: a mana ability may add mana to a player
/// its controller chooses as it resolves (still a mana ability: no target).
/// The choice rides in the payment (`AdditionalCost::ManaAbilityPlayer`),
/// the activator when none is named; the mana-source query offers the
/// players, and the mana can pay for the activator's spell.
#[test]
fn rule_605_1a_mana_ability_adds_mana_for_a_chosen_player() {
    let s = Scenario::new().permanent(P0, valley_card()).build();
    let valley = s.find_on_battlefield_named(P0, "Valley").unwrap();
    let to = |p: PlayerId| Payment {
        additional: vec![AdditionalCost::ManaAbilityPlayer {
            source: valley,
            ability: 0,
            player: p,
        }],
        ..Payment::default()
    };
    let s2 = activate(&s, P0, valley, 0, vec![], to(P1)).unwrap();
    assert_eq!(s2.player(P1).mana_pool.total(), 3);
    assert_eq!(s2.player(P0).mana_pool.total(), 0);
    let s3 = activate(&s, P0, valley, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s3.player(P0).mana_pool.total(), 3);
    let option = mtg_engine::queries::mana_sources(&s, P0)
        .into_iter()
        .find(|m| m.object == valley)
        .unwrap();
    assert_eq!(option.players, vec![P0, P1]);
    assert_eq!(option.produces.len(), 3);

    let s = Scenario::new()
        .permanent(P0, valley_card())
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let action = GameAction::cast(P0, bears).build();
    let paid = mtg_engine::queries::auto_payment(&s, &action).unwrap();
    let next = apply(&s, paid, &ApplyFlags::NONE).unwrap();
    assert_eq!(next.stack.len(), 1);
    assert_eq!(next.player(P0).mana_pool.total(), 1);
}

/// "{T}: Choose a player. That player adds one mana of any color they
/// choose." (Spectral Searchlight's shape).
fn searchlight_card() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-searchlight"), "Searchlight", "{0}").with_ability(
        Ability::mana_ability(
            vec![Cost::Tap],
            Effect::ForEachPlayer {
                players: PlayerRef::ChosenForManaAbility,
                effect: Box::new(Effect::produce(ManaProduce::Choice {
                    options: vec![
                        ManaType::White,
                        ManaType::Blue,
                        ManaType::Black,
                        ManaType::Red,
                        ManaType::Green,
                    ],
                    count: 1,
                })),
            },
        ),
    )
}

/// Rules 605.3a / 106.4: a mana ability adding mana for another player who
/// chooses its color: that player chooses it before the action goes on
/// (`Decision::ChooseManaForChosenPlayer`), whether the ability is
/// activated on its own or while paying for a spell; the activator can't
/// name it. Choosing themselves, the activator names it as usual.
#[test]
fn rule_605_3a_the_chosen_player_chooses_the_mana() {
    let s = Scenario::new()
        .permanent(P0, searchlight_card())
        .card_in_hand(
            P0,
            CardDefinition::sorcery(OracleId::new("test-free"), "Free", "{0}")
                .spell(vec![], Effect::Sequence(vec![])),
        )
        .build();
    let light = s.find_on_battlefield_named(P0, "Searchlight").unwrap();
    let for_p1 = Payment {
        additional: vec![AdditionalCost::ManaAbilityPlayer {
            source: light,
            ability: 0,
            player: P1,
        }],
        ..Payment::default()
    };
    let activation = |choice: Option<ManaType>, payment: Payment| {
        let mut action = GameAction::activate(P0, light, 0).payment(payment).build();
        if let GameAction::ActivateAbility { mana_choice, .. } = &mut action {
            *mana_choice = choice;
        }
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(activation(Some(ManaType::Red), for_p1.clone()).is_err());
    let asked = activation(None, for_p1.clone()).unwrap();
    let Some(Decision::ChooseManaForChosenPlayer {
        player, options, ..
    }) = &asked.pending
    else {
        panic!("{:?}", asked.pending);
    };
    assert_eq!(*player, P1);
    assert!(mtg_engine::queries::pending_description(&asked).is_some());
    let red = options.iter().position(|m| *m == ManaType::Red).unwrap();
    let done = option(&asked, P1, red);
    assert_eq!(done.player(P1).mana_pool.total(), 1);
    assert_eq!(done.player(P0).mana_pool.total(), 0);
    assert_eq!(done.priority, Some(P0));
    // For the activator, named in the action.
    let own = activation(Some(ManaType::Green), Payment::default()).unwrap();
    assert_eq!(own.player(P0).mana_pool.total(), 1);

    // While paying for a spell: the cast goes on once P1 has chosen.
    let free = s.find_in_hand_named(P0, "Free").unwrap();
    let payment = Payment {
        mana_sources: vec![ManaSource::new(light, 0, None)],
        ..for_p1
    };
    let asked = cast_from(&s, P0, free, vec![], payment).unwrap();
    assert!(asked.stack.is_empty());
    let done = option(&asked, P1, red);
    assert_eq!(done.stack.len(), 1);
    assert_eq!(done.player(P1).mana_pool.total(), 1);
}

/// "{T}: Reveal any number of creature cards with power 5 or greater from
/// your hand. Add {G} for each card revealed this way." (Sacellum
/// Godspeaker's shape).
fn godspeaker_card() -> CardDefinition {
    let big = ObjectFilter::card_in_hand()
        .you_control()
        .with_type(CardType::Creature)
        .min_power(5);
    CardDefinition::artifact(OracleId::new("test-godspeaker"), "Godspeaker", "{0}").with_ability(
        Ability::mana_ability(
            vec![Cost::Tap],
            Effect::seq(vec![
                Effect::choose_any_number(PlayerRef::Controller, big).named("chosen"),
                Effect::Reveal(Objects::named("chosen")).named("revealed"),
                Effect::produce(ManaProduce::Per {
                    mana: ManaType::Green,
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .among(Objects::named("revealed")),
                }),
            ]),
        ),
    )
}

/// Rule 605.3b: a mana ability's choice of objects made as it resolves is
/// named with its activation (`AdditionalCost::ManaAbilityChoice`): two
/// big creature cards named add {G}{G}; none named, none chosen; a card
/// that isn't a candidate is refused; the mana-source query lists the
/// candidates, and auto-payment names them.
#[test]
fn rule_605_3b_a_mana_ability_chooses_with_its_activation() {
    let s = Scenario::new()
        .permanent(P0, godspeaker_card())
        .hand(P0, &[CRAW_WURM, FIRE_ELEMENTAL, GRIZZLY_BEARS])
        .build();
    let source = s.find_on_battlefield_named(P0, "Godspeaker").unwrap();
    let wurm = s.find_in_hand(P0, &CRAW_WURM).unwrap();
    let elemental = s.find_in_hand(P0, &FIRE_ELEMENTAL).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let naming = |objects: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::ManaAbilityChoice {
            source,
            ability: 0,
            objects,
        }],
        ..Payment::default()
    };
    let option = mtg_engine::queries::mana_sources(&s, P0)
        .into_iter()
        .find(|m| m.object == source)
        .unwrap();
    assert_eq!(option.choices.len(), 2);
    assert!(option.choices.contains(&wurm) && option.choices.contains(&elemental));
    let two = activate(&s, P0, source, 0, vec![], naming(vec![wurm, elemental])).unwrap();
    assert_eq!(two.player(P0).mana_pool.total(), 2);
    let none = activate(&s, P0, source, 0, vec![], Payment::default()).unwrap();
    assert_eq!(none.player(P0).mana_pool.total(), 0);
    assert!(activate(&s, P0, source, 0, vec![], naming(vec![bears])).is_err());
    assert!(activate(&s, P0, source, 0, vec![], naming(vec![wurm, wurm])).is_err());

    let s = Scenario::new()
        .permanent(P0, godspeaker_card())
        .hand(P0, &[CRAW_WURM, LLANOWAR_ELVES])
        .build();
    let elves = s.find_in_hand(P0, &LLANOWAR_ELVES).unwrap();
    let action = GameAction::cast(P0, elves).build();
    let paid = mtg_engine::queries::auto_payment(&s, &action).unwrap();
    let next = apply(&s, paid, &ApplyFlags::NONE).unwrap();
    assert_eq!(next.stack.len(), 1, "the Wurm revealed paid for the Elves");
}

/// A spell giving its controller, until end of turn, "if [what] is tapped
/// for mana, it produces [`instead`]".
fn mana_changer(what: ObjectFilter, instead: Instead) -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-mana-changer"), "Mana Changer", "{0}").spell(
        vec![],
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::tapped_for_mana(what.with_type(CardType::Land)),
            instead,
        })]),
    )
}

/// A nonbasic land with "{T}: [effect]".
fn test_land(name: &str, mana: ManaProduce) -> CardDefinition {
    CardDefinition::land(OracleId::new(name), name).with_ability(Ability::mana_ability(
        vec![Cost::Tap],
        Effect::produce(mana),
    ))
}

fn cast_changer(s: &GameState) -> GameState {
    let spell = s.find_in_hand_named(P0, "Mana Changer").unwrap();
    resolve_top(&cast_from(s, P0, spell, vec![], Payment::default()).unwrap())
}

fn mana_source(s: &GameState, player: PlayerId, object: ObjectId) -> queries::ManaSourceOption {
    queries::mana_sources(s, player)
        .into_iter()
        .find(|m| m.object == object)
        .unwrap()
}

/// Rule 106.12b: "it produces colorless mana instead of any other type"
/// changes the type, not the amount, for any player tapping such a land and
/// until end of turn; rule 106.7: what a land "could produce" takes it into
/// account; the client is told what the land produces.
#[test]
fn rule_106_12b_a_replaced_type_keeps_the_amount() {
    let nonbasic =
        ObjectFilter::permanent().with(Predicate::Not(Box::new(Predicate::Supertype(vec![
            Supertype::Basic,
        ]))));
    let colorless = Instead::ProducesType {
        options: vec![ManaType::Colorless],
        amount: None,
    };
    let s = Scenario::new()
        .card_in_hand(P0, mana_changer(nonbasic, colorless))
        .battlefield(P0, &[EXOTIC_ORCHARD, FOREST])
        .permanent(
            P1,
            test_land(
                "Red Green",
                ManaProduce::Fixed(vec![ManaType::Red, ManaType::Green, ManaType::Green]),
            ),
        )
        .permanent(
            P1,
            test_land(
                "Dual",
                ManaProduce::Choice {
                    options: vec![ManaType::Blue, ManaType::Black],
                    count: 1,
                },
            ),
        )
        .build();
    let land = |s: &GameState, name: &str| s.find_on_battlefield_named(P1, name).unwrap();
    let (triple, dual) = (land(&s, "Red Green"), land(&s, "Dual"));
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = cast_changer(&s);
    assert_eq!(s.could_produce(triple), vec![ManaType::Colorless]);
    assert_eq!(s.could_produce(dual), vec![ManaType::Colorless]);
    assert_eq!(s.could_produce(forest), vec![ManaType::Green]);
    assert_eq!(
        mana_source(&s, P1, triple).produces,
        vec![ManaType::Colorless; 3]
    );
    // Rule 106.5: no color for Exotic Orchard, which is nonbasic too.
    let orchard = s.find_on_battlefield(P0, &EXOTIC_ORCHARD).unwrap();
    assert!(s.mana_choices(orchard, 0).is_empty());
    let s = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    let s = act(&s, GameAction::pass(P0));
    let s = activate(&s, P1, triple, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P1).mana_pool.get(ManaType::Colorless), 3);
    let s = activate_for_mana(&s, P1, dual, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P1).mana_pool.get(ManaType::Colorless), 4);
    assert_eq!(s.player(P1).mana_pool.total(), 4);
    // Rule 514.2.
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(
        s.could_produce(triple),
        vec![ManaType::Red, ManaType::Green]
    );
}

fn any_color(amount: Option<u32>) -> Instead {
    Instead::ProducesType {
        options: vec![
            ManaType::White,
            ManaType::Blue,
            ManaType::Black,
            ManaType::Red,
            ManaType::Green,
        ],
        amount,
    }
}

/// Rules 106.12b / 605.3b: "if you tap a land for mana, it produces one
/// mana of a color of your choice instead of any other type and amount":
/// the color is named as the land is tapped, whatever the land would
/// produce or offer, and auto-payment names it.
#[test]
fn rule_106_12b_a_color_of_your_choice_instead() {
    let combination = ManaProduce::AnyCombination {
        count: Amount::Fixed(2),
        options: vec![ManaType::Blue, ManaType::Red],
        colors_of: None,
    };
    let s = Scenario::new()
        .card_in_hand(
            P0,
            mana_changer(ObjectFilter::permanent().you_control(), any_color(Some(1))),
        )
        .battlefield(P0, &[FOREST, FOREST])
        .permanent(P0, test_land("Combination", combination))
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.mana_choices(forest, 0).is_empty());
    let s = cast_changer(&s);
    assert_eq!(s.mana_choices(forest, 0).len(), 5);
    assert_eq!(s.could_produce(forest).len(), 5);
    let info = mana_source(&s, P0, forest);
    assert_eq!((info.options.len(), info.produces.len()), (5, 0));
    // It has to be named, and can't be colorless.
    assert!(activate(&s, P0, forest, 0, vec![], Payment::default()).is_err());
    assert!(activate_for_mana(&s, P0, forest, 0, Payment::default(), ManaType::Colorless).is_err());
    let next = activate_for_mana(&s, P0, forest, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(next.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(next.player(P0).mana_pool.total(), 1);
    // In place of the colors the ability itself has its player choose, and
    // of its two mana.
    let land = s.find_on_battlefield_named(P0, "Combination").unwrap();
    let info = mana_source(&s, P0, land);
    assert_eq!((info.options.len(), info.combination), (5, 0));
    let next = activate_for_mana(&s, P0, land, 0, Payment::default(), ManaType::White).unwrap();
    assert_eq!(next.player(P0).mana_pool.get(ManaType::White), 1);
    assert_eq!(next.player(P0).mana_pool.total(), 1);
    // Auto-payment: a Forest pays {R}.
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let action = GameAction::cast(P0, bolt)
        .targets(vec![Target::Player(P1)])
        .build();
    let paid = queries::auto_payment(&s, &action).unwrap();
    assert_eq!(act(&s, paid).stack.len(), 1);
    // Another player's lands are theirs.
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    assert!(s.mana_choices(mountain, 0).is_empty());
}

/// Rules 106.12b / 614.1a: "mana of a color of your choice instead of any
/// other type" keeps the amount; rules 616.1 / 106.7: with "it produces
/// {C} instead" for two or more mana too, either may apply last.
#[test]
fn rule_106_12b_a_color_of_your_choice_keeps_the_amount() {
    let sphere = CardDefinition::artifact(OracleId::new("test-sphere"), "Sphere", "{2}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::tapped_for_mana(
                ObjectFilter::permanent().with_type(CardType::Land),
            )
            .producing_at_least(2),
            instead: Instead::Produces(vec![ManaType::Colorless]),
        }));
    let two = test_land("Two", ManaProduce::Fixed(vec![ManaType::Green; 2]));
    let changer = mana_changer(ObjectFilter::permanent().you_control(), any_color(None));
    let s = Scenario::new()
        .card_in_hand(P0, changer.clone())
        .permanent(P0, two.clone())
        .build();
    let s = cast_changer(&s);
    let land = s.find_on_battlefield_named(P0, "Two").unwrap();
    let next = activate_for_mana(&s, P0, land, 0, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(next.player(P0).mana_pool.get(ManaType::Red), 2);

    let s = Scenario::new()
        .card_in_hand(P0, changer)
        .permanent(P0, two)
        .permanent(P0, sphere)
        .build();
    let land = s.find_on_battlefield_named(P0, "Two").unwrap();
    assert_eq!(s.could_produce(land), vec![ManaType::Colorless]);
    let s = cast_changer(&s);
    assert_eq!(s.could_produce(land).len(), 6);
}

/// Rules 602.1b / 605.3a: "any player may activate this ability" on a mana
/// ability: another player pays with it, only when its condition holds for
/// them ("during their turn before the end step"), and the client lists it
/// among their mana sources.
#[test]
fn rule_602_1b_any_player_may_activate_a_mana_ability() {
    let cache = CardDefinition::enchantment(OracleId::new("test-cache"), "Cache", "{2}")
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            activator: Activator::AnyPlayer,
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::before_end_step(),
            ])),
            ..ActivatedAbility::new(
                vec![Cost::RemoveCounters {
                    counter: CounterKind::Named("charge".into()),
                    count: 1,
                }],
                vec![],
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless])),
            )
        }));
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, cache)
        .counters(
            P0,
            &OracleId::new("test-cache"),
            CounterKind::Named("charge".into()),
            3,
        )
        .unknown_library(P1, 3)
        .unknown_library(P0, 3)
        .build();
    let cache = s.find_on_battlefield_named(P0, "Cache").unwrap();
    assert_eq!(mana_source(&s, P1, cache).object, cache);
    let next = activate(&s, P1, cache, 0, vec![], Payment::default()).unwrap();
    assert_eq!(next.player(P1).mana_pool.get(ManaType::Colorless), 1);
    assert_eq!(
        next.object(cache)
            .unwrap()
            .counter(&CounterKind::Named("charge".into())),
        2
    );
    // Not its controller, on another player's turn.
    let p0 = act(&next, GameAction::pass(P1));
    assert!(activate(&p0, P0, cache, 0, vec![], Payment::default()).is_err());
    // Not from the end step on.
    let end = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(end.turn.active_player, P1);
    assert!(activate(&end, P1, cache, 0, vec![], Payment::default()).is_err());
}

/// Rules 106.12b / 113.7a: a land its own mana ability sacrifices was still
/// tapped for mana: what it makes is replaced.
#[test]
fn rule_106_12b_a_land_that_sacrifices_itself_is_still_tapped_for_mana() {
    let stronghold = CardDefinition::land(OracleId::new("test-stronghold"), "Stronghold")
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Black, ManaType::Black])),
        ));
    let colorless = Instead::ProducesType {
        options: vec![ManaType::Colorless],
        amount: None,
    };
    let s = Scenario::new()
        .card_in_hand(P0, mana_changer(ObjectFilter::permanent(), colorless))
        .permanent(P0, stronghold)
        .build();
    let land = s.find_on_battlefield_named(P0, "Stronghold").unwrap();
    let s = cast_changer(&s);
    let s = activate(&s, P0, land, 0, vec![], Payment::default()).unwrap();
    assert!(s.object(land).is_none());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

/// "{T}: If [player 0 has more than 10 life], add {U}; otherwise {B}."
fn conditional_land(life: i32) -> CardDefinition {
    CardDefinition::land(OracleId::new("test-conditional"), "Conditional").with_ability(
        Ability::mana_ability(
            vec![Cost::Tap],
            Effect::If {
                condition: Condition::AmountAtLeast {
                    amount: Amount::LifeOf(PlayerRef::Controller),
                    n: life,
                },
                then: Box::new(Effect::produce(ManaProduce::Fixed(vec![ManaType::Blue]))),
                otherwise: Some(Box::new(Effect::produce(ManaProduce::Fixed(vec![
                    ManaType::Black,
                ])))),
            },
        ),
    )
}

/// Rule 106.7: what a land could produce is what it would if its ability
/// resolved now: one branch of a condition, not both, and no color it would
/// make no mana of.
#[test]
fn rule_106_7_could_produce_is_judged_as_it_is_now() {
    let produces = |land: CardDefinition| {
        let name = land.name.clone();
        let s = Scenario::new()
            .permanent(P0, land)
            .battlefield(P0, &[SERRA_ANGEL])
            .build();
        s.could_produce(s.find_on_battlefield_named(P0, &name).unwrap())
    };
    assert_eq!(produces(conditional_land(10)), vec![ManaType::Blue]);
    assert_eq!(produces(conditional_land(30)), vec![ManaType::Black]);
    // Rule 700.5: devotion to white alone.
    let shrine = test_land(
        "Shrine",
        ManaProduce::ChoiceCounted {
            options: vec![ManaType::White, ManaType::Blue, ManaType::Green],
            count: Amount::DevotionToChosenColor,
        },
    );
    assert_eq!(produces(shrine), vec![ManaType::White]);
}

/// Rule 106.12b: a land whose mana depends on a condition still offers the
/// color of the player's choice, so paying automatically works with it.
#[test]
fn rule_106_12b_a_conditional_land_offers_the_chosen_color() {
    let s = Scenario::new()
        .card_in_hand(
            P0,
            mana_changer(ObjectFilter::permanent().you_control(), any_color(Some(1))),
        )
        .permanent(P0, conditional_land(10))
        .battlefield(P0, &[FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let land = s.find_on_battlefield_named(P0, "Conditional").unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = cast_changer(&s);
    assert_eq!(mana_source(&s, P0, land).options.len(), 5);
    let cast = GameAction::cast(P0, bolt)
        .targets(vec![Target::Player(P1)])
        .build();
    let paid = queries::auto_payment(&s, &cast).unwrap();
    assert!(apply(&s, paid, &ApplyFlags::NONE).is_ok());
}

/// Rule 605.3a: a mana ability paid with counters alone may be activated
/// several times for one cost, and paying automatically does.
#[test]
fn a_mana_ability_paid_with_counters_pays_more_than_once() {
    let charge = || CounterKind::Named("charge".into());
    let cache = CardDefinition::artifact(OracleId::new("test-cache"), "Cache", "{0}").with_ability(
        Ability::mana_ability(
            vec![Cost::RemoveCounters {
                counter: charge(),
                count: 1,
            }],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless])),
        ),
    );
    let spell = CardDefinition::sorcery(OracleId::new("test-three"), "Three", "{3}")
        .spell(vec![], Effect::gain_life(1));
    let with = |n: u32| {
        let s = Scenario::new()
            .card_in_hand(P0, spell.clone())
            .permanent(P0, cache.clone())
            .counters(P0, &OracleId::new("test-cache"), charge(), n)
            .build();
        let card = s.find_in_hand_named(P0, "Three").unwrap();
        let cast = GameAction::cast(P0, card).build();
        queries::auto_payment(&s, &cast).map(|paid| apply(&s, paid, &ApplyFlags::NONE).unwrap())
    };
    assert!(with(2).is_err());
    let paid = with(4).unwrap();
    let cache = paid.find_on_battlefield_named(P0, "Cache").unwrap();
    assert_eq!(paid.object(cache).unwrap().counter(&charge()), 1);
}

/// Rules 106.12b / 605.3b: a land that itself has its player choose a color
/// ("choose a color. Add an amount of mana of that color equal to your
/// devotion to that color") tapped while "it produces one mana of a color of
/// your choice instead": two choices, each its own.
#[test]
fn rule_106_12b_a_lands_own_color_choice_is_apart_from_the_replacements() {
    let five = || {
        vec![
            ManaType::White,
            ManaType::Blue,
            ManaType::Black,
            ManaType::Red,
            ManaType::Green,
        ]
    };
    let shrine = || {
        test_land(
            "Shrine",
            ManaProduce::ChoiceCounted {
                options: five(),
                count: Amount::DevotionToChosenColor,
            },
        )
    };
    let board = |pip: OracleId| {
        let s = Scenario::new()
            .card_in_hand(
                P0,
                mana_changer(ObjectFilter::permanent().you_control(), any_color(Some(1))),
            )
            .permanent(P0, shrine())
            .battlefield(P0, &[pip])
            .build();
        let land = s.find_on_battlefield_named(P0, "Shrine").unwrap();
        (cast_changer(&s), land)
    };
    // Devotion to green only: green for the Shrine, blue for the effect.
    let (s, land) = board(GRIZZLY_BEARS);
    let own = &mana_source(&s, P0, land).own_options;
    assert_eq!((own.len(), own[0]), (5, ManaType::Green));
    let pool = |s: &GameState| {
        let pool = &s.player(P0).mana_pool;
        (pool.get(ManaType::Blue), pool.total())
    };
    let next = activate_for_mana(&s, P0, land, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(pool(&next), (1, 1));
    // Named: green makes mana to replace, red (no devotion) makes none.
    let naming = |mana| Payment {
        additional: vec![AdditionalCost::OwnManaChoice {
            source: land,
            ability: 0,
            mana,
        }],
        ..Payment::default()
    };
    let next = activate_for_mana(&s, P0, land, 0, naming(ManaType::Green), ManaType::Blue).unwrap();
    assert_eq!(pool(&next), (1, 1));
    let next = activate_for_mana(&s, P0, land, 0, naming(ManaType::Red), ManaType::Blue).unwrap();
    assert_eq!(pool(&next), (0, 0));
    assert!(
        activate_for_mana(&s, P0, land, 0, naming(ManaType::Colorless), ManaType::Blue).is_err()
    );
    // No devotion at all: nothing to replace, whatever is chosen.
    let (s, land) = board(FOREST);
    let next = activate_for_mana(&s, P0, land, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(pool(&next), (0, 0));
}

/// "{T}: Choose a color. Add one mana of that color unless any player pays
/// {1}. Activate only as an instant."
fn asking_land() -> CardDefinition {
    CardDefinition::land(OracleId::new("test-asking"), "Asking").with_ability(
        Ability::mana_ability(
            vec![Cost::Tap],
            Effect::AnyPlayerMayPay {
                cost: ResolutionCost::Mana {
                    mana: ManaCost::parse("{1}").unwrap(),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::produce(ManaProduce::Choice {
                    options: vec![
                        ManaType::White,
                        ManaType::Blue,
                        ManaType::Black,
                        ManaType::Red,
                        ManaType::Green,
                    ],
                    count: 1,
                }))),
            },
        )
        .activate_only_as_instant(),
    )
}

/// Rules 605.3b / 118.12a: a mana ability that asks every player something
/// resolves at once, without the stack; if one pays, it adds no mana and
/// the land wasn't tapped for mana (106.12a). Its player then has priority
/// again (117.3c), in whoever's turn.
#[test]
fn rule_605_3b_a_mana_ability_that_asks_as_it_resolves() {
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, asking_land())
        .battlefield(P0, &[ZENDIKAR_RESURGENT, WASTES])
        .battlefield(P1, &[FOREST])
        .build();
    let land = s.find_on_battlefield_named(P0, "Asking").unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    // Rule 106.7.
    assert_eq!(s.could_produce(land).len(), 5);
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.mana_choices(land, 0).len(), 5);
    let s = activate_for_mana(&s, P0, land, 0, Payment::default(), ManaType::Blue).unwrap();
    assert!(s.stack.is_empty());
    // The active player first (101.4).
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P1, .. })
    ));
    let declined = pay(&pay(&s, P1, None), P0, None);
    assert_eq!(declined.pending, None);
    assert_eq!(declined.priority, Some(P0));
    // Zendikar Resurgent adds one more of a type it produced.
    assert_eq!(declined.player(P0).mana_pool.get(ManaType::Blue), 2);

    let paid = pay(&s, P1, Some(Payment::tap(&[forest])));
    // The other player still gets the option (Dash Hopes's ruling).
    let paid = pay(&paid, P0, None);
    assert_eq!(paid.priority, Some(P0));
    assert_eq!(paid.player(P0).mana_pool.total(), 0);
    assert!(paid.object(land).unwrap().tapped);
}

/// Rules 602.5e / 605.3a: a mana ability to activate "only as an instant"
/// can't be activated while casting a spell, and isn't offered as a way to
/// pay.
#[test]
fn rule_602_5e_a_mana_ability_only_as_an_instant_pays_for_nothing() {
    let s = Scenario::new()
        .permanent(P0, asking_land())
        .hand(P0, &[LLANOWAR_ELVES])
        .build();
    let land = s.find_on_battlefield_named(P0, "Asking").unwrap();
    let elves = s.find_in_hand(P0, &LLANOWAR_ELVES).unwrap();
    assert!(queries::mana_sources(&s, P0).is_empty());
    let payment = Payment {
        mana_sources: vec![ManaSource::new(land, 0, Some(ManaType::Green))],
        ..Payment::default()
    };
    assert!(cast_from(&s, P0, elves, vec![], payment).is_err());
    // Used first, its mana pays.
    let s = activate_for_mana(&s, P0, land, 0, Payment::default(), ManaType::Green).unwrap();
    let s = pay(&pay(&s, P0, None), P1, None);
    assert!(cast_from(&s, P0, elves, vec![], Payment::from_pool()).is_ok());
}

/// Rule 608.2h: "1 plus the exiled creature's mana value" is the creature's
/// as it last existed: 0 for a face-down one, whatever card is exiled.
#[test]
fn rule_608_2h_the_permanent_a_cost_exiled_as_it_last_existed() {
    let chain = CardDefinition::enchantment(OracleId::new("test-chain"), "Chain", "{0}")
        .with_ability(Ability::mana_ability(
            vec![Cost::ExileMatching(ObjectFilter::creature().you_control())],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: vec![ManaType::Green],
                count: Amount::Quantity {
                    of: Objects::PermanentsPaidForCost,
                    what: Quantity::ManaValue,
                },
            }),
        ));
    let costly = CardDefinition::creature(
        OracleId::new("test-costly"),
        "Costly",
        "{5}",
        &["Test"],
        1,
        1,
    );
    let s = Scenario::new()
        .permanent(P0, chain)
        .permanent(P0, costly)
        .build();
    let chain = s.find_on_battlefield_named(P0, "Chain").unwrap();
    let creature = s.find_on_battlefield_named(P0, "Costly").unwrap();
    let exile = Payment {
        additional: vec![AdditionalCost::Exile(creature)],
        ..Payment::default()
    };
    let mana = |s: &GameState| {
        activate(s, P0, chain, 0, vec![], exile.clone())
            .unwrap()
            .player(P0)
            .mana_pool
            .total()
    };
    assert_eq!(mana(&s), 5);
    // Face down, it has no mana cost (708.2a).
    let mut down = s.clone();
    let o = down.object_mut(creature).unwrap();
    o.face_down = true;
    o.face_down_as = Some(mtg_engine::mechanics::face_down::FaceDown::Morph);
    assert_eq!(mana(&down), 0);
}

/// "Spend only black and/or red mana on X. You gain life equal to the
/// amount of {B} spent on X" (or whatever X is spent with).
fn burn(cost: &str, mana: XMana) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-burn"), "Burn", cost)
        .with_ability(Ability::SpendOnlyColorOnX(mana))
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::ManaOfTypeSpentOnX(ManaType::Black),
                },
            },
        )
}

/// Casts the only card in P0's hand for X, all from the pool.
fn cast_hand_x(s: &GameState, x: u32, payment: Payment) -> Result<GameState, InvalidAction> {
    let card = s.player(P0).hand[0];
    apply(
        s,
        GameAction::cast(P0, card).x(x).payment(payment).build(),
        &ApplyFlags::NONE,
    )
}

fn with_pool(card: CardDefinition, mana: &[(ManaType, u32)]) -> Scenario {
    mana.iter()
        .fold(Scenario::new().card_in_hand(P0, card), |sc, (kind, n)| {
            sc.mana(P0, *kind, *n)
        })
}

/// Rules 107.3 / 601.2h: "spend only black and/or red mana on X", and "the
/// amount of {B} spent on X".
#[test]
fn rule_601_2h_x_paid_with_either_of_two_colors() {
    let black_or_red = XMana::only(&[Color::Black, Color::Red]);
    let life = |x: u32, mana: &[(ManaType, u32)], payment: Payment| {
        let s = with_pool(burn("{X}{2}{B}", black_or_red), mana).build();
        cast_hand_x(&s, x, payment).map(|s| resolve_top(&s).player(P0).life - 20)
    };
    use ManaType::*;
    let pool = Payment::from_pool;
    // {B} and X = 3 from {B}{B}{R}{R}; {2} from {G}{G}.
    assert_eq!(life(3, &[(Black, 2), (Red, 2), (Green, 2)], pool()), Ok(1));
    // As much black as there is goes to X, the {2} taking other mana.
    assert_eq!(life(2, &[(Black, 3), (Red, 2)], pool()), Ok(2));
    assert!(life(3, &[(Black, 1), (Red, 2), (Green, 3)], pool()).is_err());
    // The mana named: {B}, X = {R}{R}, {2} = {G}{G}, no black on X.
    let named = Payment {
        pool: Some(vec![0, 2, 3, 4, 5]),
        ..Payment::default()
    };
    assert_eq!(life(2, &[(Black, 2), (Red, 2), (Green, 2)], named), Ok(0));
}

/// Rules 118.7a / 107.3: a reduction takes the generic mana with no
/// restriction first; what's left of X is still only black mana.
#[test]
fn rule_118_7a_a_reduction_leaves_the_restriction_on_the_rest_of_x() {
    let less = CardDefinition::artifact(OracleId::new("test-less"), "Less", "{0}").with_ability(
        Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell(),
            amount: 2,
            per: None,
        }),
    );
    let run = |black: u32, red: u32| {
        let s = with_pool(
            burn("{X}{1}{B}", XMana::only(&[Color::Black])),
            &[(ManaType::Black, black), (ManaType::Red, red)],
        )
        .permanent(P0, less.clone())
        .build();
        cast_hand_x(&s, 3, Payment::from_pool()).map(|s| resolve_top(&s).player(P0).life - 20)
    };
    // {3}{1}{B} less {2}: {B} and two of the three black mana for X.
    assert_eq!(run(3, 0), Ok(2));
    assert!(run(1, 2).is_err());
}

/// Rules 106.6 / 107.3: a cost whose X only some mana pays still contains
/// {X}.
#[test]
fn rule_106_6_a_restricted_x_is_still_an_x() {
    let land = land_with_restriction(ManaRestriction::only_costs_with_x());
    let s = Scenario::new()
        .permanent(P0, land)
        .card_in_hand(P0, burn("{X}{R}", XMana::only(&[Color::Red])))
        .mana(P0, ManaType::Red, 1)
        .build();
    let land = s.battlefield[0];
    let s = activate(&s, P0, land, 0, vec![], Payment::default()).unwrap();
    assert!(cast_hand_x(&s, 1, Payment::from_pool()).is_ok());
}

/// Rules 601.2h / 702.33a: "Kicker {X}. Spend only colored mana on X. No
/// more than one mana of each color may be spent this way."
#[test]
fn rule_601_2h_no_more_than_one_mana_of_each_color_on_x() {
    let golem = CardDefinition::creature(
        OracleId::new("test-golem"),
        "Golem",
        "{2}",
        &["Golem"],
        1,
        2,
    )
    .with_ability(Ability::kicker("{X}"))
    .with_ability(Ability::SpendOnlyColorOnX(
        XMana::only(&Color::ALL).one_of_each(),
    ));
    let run = |x: u32, mana: &[(ManaType, u32)]| {
        let s = with_pool(golem.clone(), mana).build();
        cast_hand_x(&s, x, kicked(&[]))
    };
    use ManaType::*;
    // The {2} takes the second red and the colorless.
    let s = run(2, &[(Red, 2), (Green, 1), (Colorless, 1)]).unwrap();
    assert!(s.player(P0).mana_pool.is_empty());
    assert!(run(3, &[(Red, 2), (Green, 1), (Colorless, 2)]).is_err());
    assert!(run(1, &[(Colorless, 3)]).is_err());
    let every = [
        (White, 1),
        (Blue, 1),
        (Black, 1),
        (Red, 1),
        (Green, 1),
        (Colorless, 2),
    ];
    assert!(run(5, &every).is_ok());
    assert!(
        run(
            6,
            &[(White, 3), (Blue, 2), (Black, 1), (Red, 1), (Green, 1)]
        )
        .is_err()
    );
}

/// Rule 707.10: no mana was spent on a copy's X.
#[test]
fn rule_707_10_no_mana_was_spent_on_a_copys_x() {
    let twin = CardDefinition::instant(OracleId::new("test-twin"), "Twin", "{0}")
        .spell(vec![TargetSpec::spell()], Effect::copy_spell(0));
    let s = with_pool(
        burn("{X}", XMana::only(&[Color::Black])),
        &[(ManaType::Black, 2)],
    )
    .card_in_hand(P0, twin)
    .build();
    let s = cast_hand_x(&s, 2, Payment::from_pool()).unwrap();
    let card = s.player(P0).hand[0];
    let burn = spell_at(&s, 0);
    let s = cast_from(&s, P0, card, vec![Target::Object(burn)], Payment::default()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 20, "the copy");
    assert_eq!(resolve_top(&s).player(P0).life, 22);
}

/// Rule 609.4b: each effect that lets mana be spent as though it were
/// another applies to the mana itself: several at once, hybrid symbols too,
/// and whichever mana the cost needs is found (white for {R}, leaving the
/// red mana for {G}).
#[test]
fn rule_609_4b_several_ways_to_spend_mana_as_though() {
    let as_though = |from: Color, to: Option<Color>| {
        CardDefinition::artifact(OracleId::new("test-as"), "As", "{0}").with_ability(
            Ability::Static(StaticAbility::spend_mana_as_though(Some(from), to)),
        )
    };
    let run = |cost: &str, lenses: &[CardDefinition], mana: &[(ManaType, u32)]| {
        let card = CardDefinition::sorcery(OracleId::new("test-s"), "S", cost)
            .spell(vec![], Effect::gain_life(1));
        let mut sc = with_pool(card, mana);
        for l in lenses {
            sc = sc.permanent(P0, l.clone());
        }
        cast_hand_x(&sc.build(), 0, Payment::from_pool()).is_ok()
    };
    use ManaType::*;
    let white_any = as_though(Color::White, None);
    let red_green = as_though(Color::Red, Some(Color::Green));
    assert!(run(
        "{U/B}",
        std::slice::from_ref(&white_any),
        &[(White, 1)]
    ));
    assert!(run(
        "{U/P}",
        std::slice::from_ref(&white_any),
        &[(White, 1)]
    ));
    assert!(!run("{C}", std::slice::from_ref(&white_any), &[(White, 1)]));
    let both = [white_any, red_green];
    assert!(run("{R}{G}", &both, &[(White, 1), (Red, 1)]));
    assert!(run("{G}{G}", &both, &[(White, 1), (Red, 1)]));
    assert!(!run("{G}{U}", &both, &[(Red, 2)]));
    // The red mana must go to {G}, the white one to {U}.
    assert!(run("{U}{G}", &both, &[(Red, 1), (White, 1)]));
}

/// Rule 609.4b: it doesn't change what mana was spent: white mana spent on
/// X as though it were black isn't {B}.
#[test]
fn rule_609_4b_mana_spent_as_though_it_were_black_isnt_black() {
    let lens = spend_as_though(Some(Color::White), None);
    let s = with_pool(
        burn("{X}{B}", XMana::only(&[Color::Black])),
        &[(ManaType::White, 2), (ManaType::Black, 1)],
    )
    .permanent(P0, lens)
    .build();
    let s = resolve_top(&cast_hand_x(&s, 2, Payment::from_pool()).unwrap());
    // The black mana pays X, a white one the {B}.
    assert_eq!(s.player(P0).life, 21);
}

/// "Until end of turn, spells and abilities you control that would add
/// colored mana instead add that much white mana. Until end of turn, you
/// may spend white mana as though it were mana of any color."
fn dawn() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-dawn"), "Dawn", "{0}").spell(
        vec![],
        Effect::grant_player_abilities(vec![
            Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::ColoredManaAdded { by: Who::You },
                instead: Instead::ProducesType {
                    options: vec![ManaType::White],
                    amount: None,
                },
            }),
            Ability::Static(StaticAbility::spend_mana_as_though(
                Some(Color::White),
                None,
            )),
        ]),
    )
}

/// Rules 106.3 / 614.1a: every spell and ability of the player's, tapped
/// for mana or not, adds white mana instead of colored mana, colorless mana
/// staying; 106.7: and their lands could produce only that.
#[test]
fn rule_614_1a_colored_mana_added_as_white_mana_instead() {
    let ritual = CardDefinition::sorcery(OracleId::new("test-ritual"), "Ritual", "{0}").spell(
        vec![],
        Effect::produce(ManaProduce::Fixed(vec![
            ManaType::Red,
            ManaType::Red,
            ManaType::Colorless,
        ])),
    );
    let double = CardDefinition::sorcery(OracleId::new("test-double"), "Double", "{0}")
        .spell(vec![], Effect::DoubleMana);
    let s = Scenario::new()
        .card_in_hand(P0, dawn())
        .card_in_hand(P0, ritual)
        .card_in_hand(P0, double)
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[FOREST, EXOTIC_ORCHARD])
        .hand(P0, &[BEAR_CUB])
        .build();
    let cast = |s: &GameState, name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap())
    };
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let theirs = s.find_on_battlefield(P1, &FOREST).unwrap();
    let orchard = s.find_on_battlefield(P1, &EXOTIC_ORCHARD).unwrap();
    let s = cast(&s, "Dawn");
    assert_eq!(s.mana_choices(orchard, 0), vec![ManaType::White]);
    let options = queries::mana_sources(&s, P0);
    assert_eq!(options[0].produces, vec![ManaType::White]);
    let s = cast(&s, "Ritual");
    let pool = |s: &GameState, p: PlayerId, m: ManaType| s.player(p).mana_pool.get(m);
    assert_eq!(pool(&s, P0, ManaType::White), 2);
    assert_eq!(pool(&s, P0, ManaType::Colorless), 1);
    let s = act(&s, GameAction::activate(P0, forest, 0).build());
    assert_eq!(pool(&s, P0, ManaType::White), 3);
    // {1}{G} with white mana.
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(cast_from(&s, P0, cub, vec![], Payment::from_pool()).is_ok());
    // An opponent's isn't replaced.
    let p1 = act(&s, GameAction::pass(P0));
    let p1 = act(&p1, GameAction::activate(P1, theirs, 0).build());
    assert_eq!(pool(&p1, P1, ManaType::Green), 1);
    // Doubling adds as much of each type: white and colorless.
    let s = cast(&s, "Double");
    assert_eq!(pool(&s, P0, ManaType::White), 6);
    assert_eq!(pool(&s, P0, ManaType::Colorless), 2);
    assert_state_readable("dawn", &s);
}

/// Doubling mana that was there before the effect adds white mana for it.
#[test]
fn rule_614_1a_doubled_colored_mana_is_added_white() {
    let double = CardDefinition::sorcery(OracleId::new("test-double"), "Double", "{0}")
        .spell(vec![], Effect::DoubleMana);
    let s = Scenario::new()
        .card_in_hand(P0, dawn())
        .card_in_hand(P0, double)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast_hand_x(&s, 0, Payment::default()).unwrap());
    let s = resolve_top(&cast_hand_x(&s, 0, Payment::default()).unwrap());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 2);
}

// ----- "One mana of any type that land produced" (106.12a) ------------------

/// "Whenever a player taps a land for mana, that player adds one mana of any
/// type that land produced."
fn flare(name: &str) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new(format!("test-{name}")), name, "{0}").with_ability(
        Ability::triggered(
            Trigger::TappedForMana(ObjectFilter::permanent().with_type(CardType::Land)),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::Triggering,
                effect: Box::new(Effect::produce(ManaProduce::OneOfTypesProduced)),
            },
        ),
    )
}

/// A land with "{T}: [produce]."
fn tap_land(mana: ManaProduce) -> CardDefinition {
    CardDefinition::land(OracleId::new("test-tap-land"), "Test Land").with_ability(
        Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(vec![Cost::Tap], vec![], Effect::produce(mana))
        }),
    )
}

/// Rules 106.12a / 605.3b: a land that produced two types: the player
/// chooses which one each such ability adds, two of them apart
/// (`AdditionalCost::TriggeredManaChoice`).
#[test]
fn two_triggered_mana_abilities_each_add_a_type_the_land_produced() {
    let s = Scenario::new()
        .permanent(P0, flare("Flare One"))
        .permanent(P0, flare("Flare Two"))
        .permanent(
            P0,
            tap_land(ManaProduce::Fixed(vec![ManaType::White, ManaType::Blue])),
        )
        .build();
    let land = s.find_on_battlefield_named(P0, "Test Land").unwrap();
    assert!(activate(&s, P0, land, 0, vec![], Payment::default()).is_err());
    // A client is told what there is to choose.
    let source = &queries::mana_sources(&s, P0)[0];
    assert_eq!(source.options, vec![ManaType::White, ManaType::Blue]);
    assert_eq!(source.produces, vec![ManaType::White, ManaType::Blue]);

    let both_blue = activate_for_mana(&s, P0, land, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(both_blue.player(P0).mana_pool.get(ManaType::Blue), 3);

    let apart = Payment {
        additional: vec![AdditionalCost::TriggeredManaChoice {
            source: land,
            mana: vec![ManaType::White, ManaType::Blue],
        }],
        ..Payment::default()
    };
    let s = activate_for_mana(&s, P0, land, 0, apart, ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 2);
}

/// Rules 106.12a / 106.1a: also of a land whose own mana is a combination
/// its player chose ("add {W}{W}, {W}{U}, or {U}{U}"): with two types, they
/// choose; with one, there's nothing to choose.
#[test]
fn a_type_among_a_chosen_combination_is_the_players_choice() {
    let s = Scenario::new()
        .permanent(P0, flare("Flare One"))
        .permanent(
            P0,
            tap_land(ManaProduce::AnyCombination {
                count: Amount::Fixed(2),
                options: vec![ManaType::White, ManaType::Blue],
                colors_of: None,
            }),
        )
        .build();
    let land = s.find_on_battlefield_named(P0, "Test Land").unwrap();
    let mixed = combination(land, vec![ManaType::White, ManaType::Blue]);
    assert!(activate(&s, P0, land, 0, vec![], mixed.clone()).is_err());
    // A client is told so before it tries.
    assert!(queries::mana_sources(&s, P0)[0].asks_type);
    assert!(queries::abilities(&s, land, None)[0].asks_mana_type);
    let alone = Scenario::new()
        .permanent(P0, s.object(land).unwrap().card.as_ref().clone())
        .build();
    assert!(!queries::mana_sources(&alone, P0)[0].asks_type);
    let done = activate_for_mana(&s, P0, land, 0, mixed, ManaType::Blue).unwrap();
    assert_eq!(done.player(P0).mana_pool.get(ManaType::Blue), 2);
    assert_eq!(done.player(P0).mana_pool.get(ManaType::White), 1);
    let plain = combination(land, vec![ManaType::White, ManaType::White]);
    let done = activate(&s, P0, land, 0, vec![], plain).unwrap();
    assert_eq!(done.player(P0).mana_pool.get(ManaType::White), 3);
}

/// Rule 106.12a: and of one that adds "one mana of each color among
/// permanents you control".
#[test]
fn a_type_among_one_of_each_color_is_the_players_choice() {
    let s = Scenario::new()
        .permanent(P0, flare("Flare One"))
        .permanent(
            P0,
            tap_land(ManaProduce::EachColorAmong(
                ObjectFilter::permanent().you_control(),
            )),
        )
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB])
        .build();
    let land = s.find_on_battlefield_named(P0, "Test Land").unwrap();
    assert!(activate(&s, P0, land, 0, vec![], Payment::default()).is_err());
    let s = activate_for_mana(&s, P0, land, 0, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
}

/// "Whenever a land you control is tapped for mana, add an additional one
/// mana of any type that land produced for each other land you control with
/// the same name as it."
fn same_name_flare() -> CardDefinition {
    let land = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control()
    };
    CardDefinition::enchantment(OracleId::new("test-essence"), "Essence", "{0}").with_ability(
        Ability::triggered(
            Trigger::TappedForMana(land()),
            vec![],
            Effect::produce(ManaProduce::AnyOfTypesProduced {
                count: Amount::Aggregate {
                    over: Objects::Matching(
                        land()
                            .same_name_as(Objects::Triggering)
                            .other_than(Objects::Triggering),
                    ),
                    what: Aggregate::Count,
                },
            }),
        ),
    )
}

/// Rule 106.12a: "one mana of any type that land produced for each ...":
/// with nothing to count it adds none, so there's no type to choose.
#[test]
fn no_type_is_chosen_for_no_mana_of_a_type_the_land_produced() {
    let both = ManaProduce::Fixed(vec![ManaType::Red, ManaType::Green]);
    for lands in [1, 2] {
        let s = (0..lands)
            .fold(Scenario::new().permanent(P0, same_name_flare()), |s, _| {
                s.permanent(P0, tap_land(both.clone()))
            })
            .build();
        let land = s
            .find_on_battlefield(P0, &OracleId::new("test-tap-land"))
            .unwrap();
        let options = queries::mana_sources(&s, P0)[0].options.len();
        assert_eq!(options, if lands == 1 { 0 } else { 2 });
        let tapped = apply(
            &s,
            GameAction::activate(P0, land, 0).build(),
            &ApplyFlags::default(),
        );
        assert_eq!(tapped.is_ok(), lands == 1);
    }
}

/// Rule 113.7a: a land its mana ability's cost sacrificed has the name it
/// last had: the others of that name count.
#[test]
fn a_sacrificed_land_counts_the_others_of_its_name() {
    let vein = CardDefinition::land(OracleId::new("test-vein"), "Vein").with_ability(
        Ability::mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless; 2])),
        ),
    );
    let s = Scenario::new()
        .permanent(P0, same_name_flare())
        .permanent(P0, vein.clone())
        .permanent(P0, vein.clone())
        .permanent(P0, vein)
        .build();
    let land = s
        .find_on_battlefield(P0, &OracleId::new("test-vein"))
        .unwrap();
    let s = act(&s, GameAction::activate(P0, land, 0).build());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 4);
}

// ----- What a permanent paying the cost could produce (106.7) -----------------

fn mana_ability(costs: Vec<Cost>, effect: Effect) -> Ability {
    Ability::Activated(ActivatedAbility {
        mana_ability: true,
        ..ActivatedAbility::new(costs, vec![], effect)
    })
}

fn land() -> ObjectFilter {
    ObjectFilter::permanent().with_type(CardType::Land)
}

fn additional(cost: AdditionalCost) -> Payment {
    Payment {
        additional: vec![cost],
        ..Payment::default()
    }
}

/// Rules 106.7 / 608.2h: "Sacrifice a land: Add one mana of any type the
/// sacrificed land could produce": the types of the land named in the
/// payment, as it last existed; one that could produce nothing adds nothing
/// (106.5). A client is offered every type some land could.
#[test]
fn rule_106_7_the_sacrificed_land_could_produce() {
    let altar = CardDefinition::enchantment(OracleId::new("test-squander"), "Squander", "{0}")
        .with_ability(mana_ability(
            vec![Cost::SacrificeMatching(land().you_control())],
            Effect::produce(ManaProduce::could_produce_of(
                Objects::PermanentsPaidForCost,
                false,
            )),
        ));
    let blank = CardDefinition::land(OracleId::new("test-blank-land"), "Blank Land");
    let s = Scenario::new()
        .permanent(P0, altar)
        .battlefield_tapped(P0, &[FOREST])
        .battlefield(P0, &[STEAM_VENTS])
        .battlefield(P1, &[SWAMP])
        .permanent(P0, blank)
        .build();
    let on = |card: &OracleId| s.find_on_battlefield(P0, card).unwrap();
    let altar = s.find_on_battlefield_named(P0, "Squander").unwrap();
    let blank = s.find_on_battlefield_named(P0, "Blank Land").unwrap();
    assert_eq!(
        s.mana_choices(altar, 0),
        vec![ManaType::Blue, ManaType::Red, ManaType::Green]
    );
    // What each land gives, for a client.
    let info = &mtg_engine::queries::abilities(&s, altar, None)[0];
    let with = |id: ObjectId| {
        let found = info.mana_options_paid_with.iter().find(|p| p.object == id);
        found.unwrap().options.clone()
    };
    assert_eq!(with(on(&FOREST)), vec![ManaType::Green]);
    assert!(with(blank).is_empty());
    let go = |id: ObjectId, kind: ManaType| {
        activate_for_mana(
            &s,
            P0,
            altar,
            0,
            additional(AdditionalCost::Sacrifice(id)),
            kind,
        )
    };
    let green = go(on(&FOREST), ManaType::Green).unwrap();
    assert_eq!(green.player(P0).mana_pool.get(ManaType::Green), 1);
    assert!(green.find_in_graveyard(P0, &FOREST).is_some());
    assert!(go(on(&FOREST), ManaType::Blue).is_err(), "not the Forest");
    let red = go(on(&STEAM_VENTS), ManaType::Red).unwrap();
    assert_eq!(red.player(P0).mana_pool.get(ManaType::Red), 1);
    let none = activate(
        &s,
        P0,
        altar,
        0,
        vec![],
        additional(AdditionalCost::Sacrifice(blank)),
    )
    .unwrap();
    assert_eq!(none.player(P0).mana_pool.total(), 0);
    assert!(mtg_engine::queries::can_activate(&s, P0, altar, 0));
}

/// Rules 602.2b / 701.26b / 106.7: "{T}, Untap a tapped land an opponent
/// controls: Add one mana of any type that land could produce": the filter
/// says whose permanent it is, and the land that untapped is "that land".
#[test]
fn rule_106_7_the_untapped_land_could_produce() {
    let scout = CardDefinition::creature(
        OracleId::new("test-scout"),
        "Test Scout",
        "{0}",
        &["Scout"],
        2,
        4,
    )
    .with_ability(mana_ability(
        vec![
            Cost::Tap,
            Cost::UntapMatching {
                filter: land().opponent_controls(),
                count: 1,
            },
        ],
        Effect::produce(ManaProduce::could_produce_of(
            Objects::PermanentsPaidForCost,
            false,
        )),
    ));
    let s = Scenario::new()
        .permanent(P0, scout)
        .battlefield_tapped(P0, &[FOREST])
        .battlefield_tapped(P1, &[SWAMP])
        .battlefield(P1, &[ISLAND])
        .build();
    let scout = s.find_on_battlefield_named(P0, "Test Scout").unwrap();
    let theirs = s.find_on_battlefield(P1, &SWAMP).unwrap();
    let go = |id: ObjectId, kind: ManaType| {
        activate_for_mana(
            &s,
            P0,
            scout,
            0,
            additional(AdditionalCost::Untap(vec![id])),
            kind,
        )
    };
    assert_eq!(s.mana_choices(scout, 0), vec![ManaType::Black]);
    let done = go(theirs, ManaType::Black).unwrap();
    assert_eq!(done.player(P0).mana_pool.get(ManaType::Black), 1);
    assert!(!done.object(theirs).unwrap().tapped);
    let mine = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(go(mine, ManaType::Green).is_err(), "yours");
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(go(island, ManaType::Blue).is_err(), "already untapped");
    // Rule 106.7: with no cost paid there's no "that land": it could
    // produce nothing itself.
    assert!(s.could_produce(scout).is_empty());
}

/// Rule 106.7: "tap all lands that player controls that could produce any
/// type of mana that land could produce": by any of its abilities, not the
/// one just used, and as it last existed if it's gone.
#[test]
fn rule_106_7_lands_sharing_a_type_they_could_produce() {
    let web = CardDefinition::artifact(OracleId::new("test-web"), "Test Web", "{0}").with_ability(
        Ability::triggered(
            Trigger::TappedForMana(land().opponent_controls()),
            vec![],
            Effect::Tap(Objects::Matching(
                land()
                    .controlled_by(ControllerFilter::TriggeringPlayer)
                    .could_produce_type_of(Objects::Triggering),
            )),
        )
        .with_text("Whenever a land an opponent controls is tapped for mana, tap them."),
    );
    let burst =
        CardDefinition::land(OracleId::new("test-burst"), "Burst Land").with_ability(mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green, ManaType::Green])),
        ));
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, web)
        .battlefield(P0, &[ISLAND])
        .battlefield(P1, &[STEAM_VENTS, ISLAND, MOUNTAIN, FOREST])
        .permanent(P1, burst)
        .build();
    let tapped = |s: &GameState, card: &OracleId| {
        s.object(s.find_on_battlefield(P1, card).unwrap())
            .unwrap()
            .tapped
    };
    let vents = s.find_on_battlefield(P1, &STEAM_VENTS).unwrap();
    let blue = activate_for_mana(&s, P1, vents, 0, Payment::default(), ManaType::Blue).unwrap();
    let blue = resolve_top(&blue);
    assert!(tapped(&blue, &ISLAND) && tapped(&blue, &MOUNTAIN));
    assert!(!tapped(&blue, &FOREST));
    let mine = blue.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(!blue.object(mine).unwrap().tapped);
    // Rule 608.2h.
    let burst = s.find_on_battlefield_named(P1, "Burst Land").unwrap();
    let green = activate(&s, P1, burst, 0, vec![], Payment::default()).unwrap();
    let green = resolve_top(&green);
    assert!(tapped(&green, &FOREST) && !tapped(&green, &ISLAND));
}

/// Rules 603.7b / 605.4a: "until end of turn, whenever a player taps an
/// Island for mana, that player adds an additional {U}": for either
/// player, also for an Island that enters later, at once, and only this
/// turn.
#[test]
fn rule_603_7b_whenever_a_player_taps_this_turn() {
    use mtg_engine::state::{DelayedAt, TapsForMana};
    let tide = CardDefinition::instant(OracleId::new("test-tide"), "Test Tide", "{0}").spell(
        vec![],
        Effect::Delayed {
            at: DelayedAt::TapsForManaThisTurn(TapsForMana {
                who: Who::Any,
                what: ObjectFilter::permanent().subtype("Island"),
            }),
            effect: Box::new(Effect::ForEachPlayer {
                players: PlayerRef::Triggering,
                effect: Box::new(Effect::add_mana(ManaType::Blue)),
            }),
            targets: vec![],
            this_turn: false,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, tide)
        .hand(P0, &[ISLAND])
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[ISLAND])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let card = s.find_in_hand_named(P0, "Test Tide").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let words: Vec<String> = mtg_engine::queries::effects_view(&s, Some(P0))
        .iter()
        .map(|e| format!("{e:?}"))
        .collect();
    assert!(
        words.iter().any(|w| w.contains("whenever a player taps")),
        "{words:?}"
    );
    let s = play_land(&s, P0, &ISLAND);
    let tap = |s: &GameState, p: PlayerId, card: &OracleId| {
        let id = s.find_on_battlefield(p, card).unwrap();
        activate(s, p, id, 0, vec![], Payment::default()).unwrap()
    };
    let mine = tap(&tap(&s, P0, &ISLAND), P0, &FOREST);
    assert_eq!(mine.player(P0).mana_pool.get(ManaType::Blue), 2);
    assert_eq!(mine.player(P0).mana_pool.total(), 3);
    assert_eq!(mine.player(P1).mana_pool.total(), 0);
    let theirs = tap(&act(&s, GameAction::pass(P0)), P1, &ISLAND);
    assert_eq!(theirs.player(P1).mana_pool.get(ManaType::Blue), 2);
    assert_eq!(theirs.player(P0).mana_pool.total(), 0);
    let later = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    let later = tap(&later, P1, &ISLAND);
    assert_eq!(later.player(P1).mana_pool.total(), 1);
}

/// Rules 605.1b / 605.4a: "whenever a Forest is tapped for mana, its
/// controller may add an additional {G}. If that Forest is snow, they may
/// add {G}{G} instead": a triggered mana ability, whose "may" is answered
/// with the Forest's activation: added unless declined, each such permanent
/// on its own.
#[test]
fn rule_605_4a_a_triggered_mana_ability_that_may_add() {
    let bloom = CardDefinition::enchantment(OracleId::new("test-may"), "Test May", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::TappedForMana(ObjectFilter::permanent().subtype("Forest")),
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::ControllerOf(That::Triggering),
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::if_else(
                            Condition::Matches {
                                what: Objects::Triggering,
                                filter: ObjectFilter::permanent().supertype(Supertype::Snow),
                            },
                            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green; 2])),
                            Effect::add_mana(ManaType::Green),
                        )),
                    }),
                },
            )
            .with_text("Whenever a Forest is tapped for mana, its controller may add more."),
        );
    let snowy = CardDefinition::land(OracleId::new("test-snow-forest"), "Snowy Forest")
        .with_subtypes(&["Forest"])
        .with_supertype(Supertype::Snow);
    let s = Scenario::new()
        .permanent(P0, bloom.clone())
        .permanent(P0, bloom)
        .battlefield(P0, &[FOREST])
        .permanent(P0, snowy)
        .build();
    let blooms: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Test May")
        .map(|o| o.id)
        .collect();
    let tap = |id: ObjectId, declined: &[ObjectId]| {
        let payment = Payment {
            additional: declined
                .iter()
                .map(|by| AdditionalCost::DeclineTriggeredMana {
                    source: id,
                    by: *by,
                })
                .collect(),
            ..Payment::default()
        };
        let s = activate(&s, P0, id, 0, vec![], payment).unwrap();
        assert!(s.stack.is_empty());
        s.player(P0).mana_pool.total()
    };
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let snowy = s.find_on_battlefield_named(P0, "Snowy Forest").unwrap();
    // The client is told whose mana it may decline.
    assert_eq!(
        queries::abilities(&s, forest, None)[0].optional_mana_from,
        blooms
    );
    assert_eq!(mana_source(&s, P0, forest).optional_mana_from, blooms);
    assert_eq!(tap(forest, &[]), 3);
    assert_eq!(tap(forest, &blooms[..1]), 2);
    assert_eq!(tap(forest, &blooms), 1);
    assert_eq!(tap(snowy, &[]), 5);
}

// ----- "Activates a mana ability of each land they control" (106.13) ----------

fn drain() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-drain"), "Test Drain", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::ActivateManaAbilityOfEach {
                player: PlayerRef::Target(0),
                what: land(),
            },
            Effect::LoseUnspentMana(PlayerRef::Target(0)).named("lost"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("lost"),
            },
            Effect::AddManaLostThisWay,
        ]),
    )
}

fn drained(scenario: Scenario) -> GameState {
    let s = scenario.card_in_hand(P0, drain()).build();
    let card = s.find_in_hand_named(P0, "Test Drain").unwrap();
    resolve_top(&cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::default()).unwrap())
}

/// Rules 605.3 / 608.2d / 106.13: the player activates a mana ability of
/// each untapped land in the order they choose, choosing the mana; what
/// triggers on it triggers; the mana lost keeps its restrictions.
#[test]
fn rule_106_13_a_player_activates_each_lands_mana_ability() {
    let s = drained(
        Scenario::new()
            .battlefield(P1, &[STEAM_VENTS, MOUNTAIN])
            .battlefield_tapped(P1, &[FOREST])
            .permanent(P1, restricted_land(ObjectFilter::creature()))
            .battlefield(P1, &[SOL_RING])
            .battlefield(P0, &[ISLAND])
            .mana(P1, ManaType::White, 1),
    );
    assert_prompt_from_catalog("a mana ability of each land", &s);
    let Some(Decision::EffectChoice {
        player: P1,
        choice: EffectChoice::ActivateManaAbilities { may_stop, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert!(!may_stop);
    let stop = GameAction::ChooseOption {
        player: P1,
        option: 0,
    };
    let refused = apply(&s, stop, &ApplyFlags::NONE).unwrap_err();
    assert_refusal_from_catalog("stopping", &refused);
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let refused = activate(&s, P1, ring, 0, vec![], Payment::default()).unwrap_err();
    assert_refusal_from_catalog("not a land", &refused);
    let vents = s.find_on_battlefield(P1, &STEAM_VENTS).unwrap();
    assert!(mtg_engine::queries::can_activate(&s, P1, vents, 0));
    let s = activate_for_mana(&s, P1, vents, 0, Payment::default(), ManaType::Red).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = activate(&s, P1, mountain, 0, vec![], Payment::default()).unwrap();
    let last = s.find_on_battlefield_named(P1, "Restricted Land").unwrap();
    let s = activate(&s, P1, last, 0, vec![], Payment::default()).unwrap();
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P1).mana_pool.total(), 0);
    assert_eq!(s.player(P0).life, 24);
    let pool = &s.player(P0).mana_pool;
    assert_eq!(pool.get(ManaType::Red), 3);
    assert_eq!(pool.get(ManaType::White), 1);
    let restricted: Vec<_> = pool
        .units
        .iter()
        .filter(|u| u.restriction.is_some())
        .collect();
    assert_eq!(restricted.len(), 1);
    assert_eq!(restricted[0].source, Some(last), "still that land's mana");
    assert!(!s.object(ring).unwrap().tapped);
}

/// Rule 609.3: nothing is asked with no mana ability to activate; mana
/// they already had is lost all the same.
#[test]
fn rule_106_13_with_no_land_to_activate() {
    let s = drained(
        Scenario::new()
            .battlefield_tapped(P1, &[FOREST])
            .mana(P1, ManaType::White, 2),
    );
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 2);
}

/// Rule 605.3a: activating another mana ability to pay for one ("{1}, {T}:
/// Add {U}{B}") is the player's choice, so they may stop when only that is
/// left; a land activated to pay for it has had its mana ability activated;
/// with the mana in their pool, they must.
#[test]
fn rule_605_3a_nobody_has_to_pay_with_other_mana_abilities() {
    let filter_land = || {
        CardDefinition::land(OracleId::new("test-filter-land"), "Filter Land").with_ability(
            mana_ability(
                vec![Cost::Mana(ManaCost::parse("{1}").unwrap()), Cost::Tap],
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Blue, ManaType::Black])),
            ),
        )
    };
    let may_stop = |s: &GameState| match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ActivateManaAbilities { may_stop, .. },
            ..
        }) => *may_stop,
        other => panic!("{other:?}"),
    };
    // A Sol Ring could pay for it.
    let s = drained(
        Scenario::new()
            .permanent(P1, filter_land())
            .battlefield(P1, &[SOL_RING]),
    );
    assert!(may_stop(&s));
    assert_prompt_from_catalog("a mana ability that needs mana", &s);
    let stopped = option(&s, P1, 0);
    assert!(stopped.pending.is_none());
    assert_eq!(stopped.player(P0).mana_pool.total(), 0);
    // The Mountain pays for it: both are done.
    let s = drained(
        Scenario::new()
            .permanent(P1, filter_land())
            .battlefield(P1, &[MOUNTAIN]),
    );
    assert!(!may_stop(&s));
    let land = s.find_on_battlefield_named(P1, "Filter Land").unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let both = activate(&s, P1, land, 0, vec![], Payment::tap(&[mountain])).unwrap();
    assert!(both.pending.is_none());
    assert_eq!(both.player(P0).mana_pool.total(), 2);
    // The Mountain's mana is there: the other land's cost can be paid.
    let first = activate(&s, P1, mountain, 0, vec![], Payment::default()).unwrap();
    assert!(!may_stop(&first));
}

/// Rules 106.7 / 106.5: a permanent whose ability would add no mana now
/// could produce no type of it; with X or what the cost sacrifices not known
/// while no cost is paid, it could.
#[test]
fn rule_106_7_no_mana_has_no_type() {
    let any = |count: Amount| ManaProduce::ChoiceCounted {
        options: vec![ManaType::Red, ManaType::Green],
        count,
    };
    let creatures = Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature().you_control()),
        what: Aggregate::Count,
    };
    let sacrificed = Amount::Quantity {
        of: Objects::PermanentsPaidForCost,
        what: Quantity::ManaValue,
    };
    for (count, with, without) in [
        (creatures.clone(), 2, 0),
        (Amount::X, 2, 2),
        (Amount::Plus(Box::new(sacrificed), 1), 2, 2),
    ] {
        let land = test_land("Counted", any(count));
        let types = |creature: bool| {
            let mut b = Scenario::new().permanent(P0, land.clone());
            if creature {
                b = b.battlefield(P0, &[BEAR_CUB]);
            }
            let s = b.build();
            let id = s.find_on_battlefield_named(P0, "Counted").unwrap();
            s.could_produce(id).len()
        };
        assert_eq!((types(true), types(false)), (with, without));
    }
}

/// Rules 106.7 / 608.2h / 106.12b: what the sacrificed land could produce is
/// judged as it last existed: with the replacement effects that applied to
/// it and what it had chosen as it entered.
#[test]
fn rule_106_7_the_sacrificed_land_as_it_last_existed() {
    let altar = CardDefinition::enchantment(OracleId::new("test-squander"), "Squander", "{0}")
        .with_ability(mana_ability(
            vec![Cost::SacrificeMatching(land().you_control())],
            Effect::produce(ManaProduce::could_produce_of(
                Objects::PermanentsPaidForCost,
                false,
            )),
        ));
    let dull = CardDefinition::enchantment(OracleId::new("test-dull"), "Dull", "{0}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::tapped_for_mana(
                ObjectFilter::permanent().subtype("Mountain").you_control(),
            ),
            instead: Instead::ProducesType {
                options: vec![ManaType::Colorless],
                amount: None,
            },
        }),
    );
    let s = Scenario::new()
        .permanent(P0, altar)
        .permanent(P0, dull)
        .battlefield(P0, &[MOUNTAIN, FOREST])
        .build();
    let altar = s.find_on_battlefield_named(P0, "Squander").unwrap();
    let go = |card: &OracleId, kind: ManaType| {
        let id = s.find_on_battlefield(P0, card).unwrap();
        let pay = additional(AdditionalCost::Sacrifice(id));
        activate_for_mana(&s, P0, altar, 0, pay, kind)
    };
    assert!(go(&MOUNTAIN, ManaType::Red).is_err());
    let s1 = go(&MOUNTAIN, ManaType::Colorless).unwrap();
    assert_eq!(s1.player(P0).mana_pool.get(ManaType::Colorless), 1);
    let s1 = go(&FOREST, ManaType::Green).unwrap();
    assert_eq!(s1.player(P0).mana_pool.get(ManaType::Green), 1);
}

// ----- Mana abilities whose own costs name objects, while paying (601.2g) -----

/// "Sacrifice a creature: Add one mana of any color."
fn bone_altar() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-bone-altar"), "Bone Altar", "{0}").with_ability(
        mana_ability(
            vec![Cost::SacrificeMatching(
                ObjectFilter::creature().you_control(),
            )],
            Effect::produce(ManaProduce::Choice {
                options: ManaType::ALL[..5].to_vec(),
                count: 1,
            }),
        ),
    )
}

fn body(name: &str) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        &["Elf"],
        1,
        1,
    )
}

/// The first mana ability of `source`, sacrificing `id` for it.
fn sacrificing(source: ObjectId, id: ObjectId, mana: ManaType) -> ManaSource {
    ManaSource::new(source, 0, Some(mana)).paying(vec![AdditionalCost::Sacrifice(id)])
}

fn from_sources(mana_sources: Vec<ManaSource>) -> Payment {
    Payment {
        mana_sources,
        ..Payment::default()
    }
}

fn on(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name).unwrap()
}

/// "Zap deals 2 damage to target creature."
fn zap(cost: &str) -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-zap"), "Zap", cost)
        .spell(vec![TargetSpec::creature()], Effect::damage(2, 0))
}

/// Rules 601.2c / 601.2g: a creature is sacrificed for the spell's mana,
/// also the one it targets, chosen before; another player's can't be.
#[test]
fn rule_601_2g_a_spells_target_is_sacrificed_for_its_mana() {
    let s = Scenario::new()
        .permanent(P0, bone_altar())
        .permanent(P0, body("Mine"))
        .permanent(P1, body("Theirs"))
        .card_in_hand(P0, zap("{R}"))
        .build();
    let (altar, mine, theirs) = (
        on(&s, P0, "Bone Altar"),
        on(&s, P0, "Mine"),
        on(&s, P1, "Theirs"),
    );
    let spell = s.find_in_hand_named(P0, "Zap").unwrap();
    let go = |source: ManaSource| {
        cast_from(
            &s,
            P0,
            spell,
            vec![Target::Object(mine)],
            from_sources(vec![source]),
        )
    };
    let t = go(sacrificing(altar, mine, ManaType::Red)).unwrap();
    assert!(t.object(mine).is_none());
    assert_eq!(t.stack.len(), 1);
    assert_eq!(t.player(P0).mana_pool.total(), 0);
    // Rule 608.2b: its only target gone, it doesn't resolve.
    let t = resolve_top(&t);
    assert!(t.find_in_graveyard_named(P0, "Zap").is_some());
    assert!(go(sacrificing(altar, theirs, ManaType::Red)).is_err());
    assert!(go(ManaSource::new(altar, 0, Some(ManaType::Red))).is_err());
    // Nothing in it that isn't a cost of the ability.
    let mut extra = sacrificing(altar, mine, ManaType::Red);
    extra.costs.push(AdditionalCost::Discard(spell));
    assert!(go(extra).is_err());
}

/// Rules 118.3 / 601.2g-h: a creature is sacrificed once: not for two mana
/// abilities, nor for one and the spell's own cost.
#[test]
fn rule_118_3_a_creature_is_sacrificed_for_one_thing() {
    let fling = CardDefinition::instant(OracleId::new("test-fling"), "Fling", "{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::creature().you_control(),
        )))
        .spell(vec![], Effect::draw(1));
    let s = Scenario::new()
        .permanent(P0, bone_altar())
        .permanent(P0, body("One"))
        .permanent(P0, body("Two"))
        .card_in_hand(P0, fling)
        .card_in_hand(P0, zap("{R}{R}"))
        .build();
    let (altar, one, two) = (
        on(&s, P0, "Bone Altar"),
        on(&s, P0, "One"),
        on(&s, P0, "Two"),
    );
    let red = |id| sacrificing(altar, id, ManaType::Red);
    let fling = s.find_in_hand_named(P0, "Fling").unwrap();
    let go = |mana: ObjectId, cost: ObjectId| {
        let payment = Payment {
            additional: vec![AdditionalCost::Sacrifice(cost)],
            ..from_sources(vec![red(mana)])
        };
        cast_from(&s, P0, fling, vec![], payment)
    };
    assert!(go(one, two).is_ok());
    let refused = go(one, one).unwrap_err().to_string();
    assert_eq!(
        refused,
        "cannot pay the cost: One has already been given up for mana, so it can't pay for this"
    );
    let zap = s.find_in_hand_named(P0, "Zap").unwrap();
    let twice = |a: ObjectId, b: ObjectId| {
        cast_from(
            &s,
            P0,
            zap,
            vec![Target::Object(one)],
            from_sources(vec![red(a), red(b)]),
        )
    };
    let t = twice(one, two).unwrap();
    assert!(t.object(one).is_none() && t.object(two).is_none());
    assert!(
        twice(one, one)
            .unwrap_err()
            .to_string()
            .contains("given up")
    );
}

/// Rules 601.2a / 118.3: the card being cast is on the stack: it isn't
/// discarded for its own mana. Another is; and the {B} in the ability's cost
/// is paid with the mana made before it.
#[test]
fn rule_601_2g_a_discard_for_mana_while_casting() {
    let witch = body("Witch").with_ability(mana_ability(
        vec![
            Cost::Mana(ManaCost::parse("{B}").unwrap()),
            Cost::Tap,
            Cost::DiscardCard,
        ],
        Effect::produce(ManaProduce::Fixed(vec![ManaType::Black; 3])),
    ));
    let s = Scenario::new()
        .permanent(P0, witch)
        .battlefield(P0, &[SWAMP])
        .card_in_hand(P0, zap("{2}{B}"))
        .hand(P0, &[FOREST])
        .build();
    let (witch, swamp) = (
        on(&s, P0, "Witch"),
        s.find_on_battlefield(P0, &SWAMP).unwrap(),
    );
    let spell = s.find_in_hand_named(P0, "Zap").unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let go = |swamp_first: bool, card: ObjectId| {
        let mut sources = vec![
            ManaSource::new(swamp, 0, None),
            ManaSource::new(witch, 0, None).paying(vec![AdditionalCost::Discard(card)]),
        ];
        if !swamp_first {
            sources.reverse();
        }
        cast_from(
            &s,
            P0,
            spell,
            vec![Target::Object(witch)],
            from_sources(sources),
        )
    };
    let t = go(true, forest).unwrap();
    assert!(t.find_in_graveyard(P0, &FOREST).is_some());
    assert!(go(false, forest).is_err(), "no {{B}} yet");
    assert!(go(true, spell).is_err());
}

/// Rules 106.7 / 118.3: "any type the sacrificed land could produce" of the
/// land each source names; a land tapped for mana, then sacrificed for more.
#[test]
fn rule_106_7_the_land_sacrificed_while_paying() {
    let squander = CardDefinition::enchantment(OracleId::new("test-squander"), "Squander", "{0}")
        .with_ability(mana_ability(
            vec![Cost::SacrificeMatching(land().you_control())],
            Effect::produce(ManaProduce::could_produce_of(
                Objects::PermanentsPaidForCost,
                false,
            )),
        ));
    let s = Scenario::new()
        .permanent(P0, squander)
        .permanent(P0, body("Mine"))
        .battlefield(P0, &[MOUNTAIN, FOREST])
        .card_in_hand(P0, zap("{R}{R}"))
        .build();
    let squander = on(&s, P0, "Squander");
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let spell = s.find_in_hand_named(P0, "Zap").unwrap();
    let go = |sources: Vec<ManaSource>| {
        cast_from(
            &s,
            P0,
            spell,
            vec![Target::Object(on(&s, P0, "Mine"))],
            from_sources(sources),
        )
    };
    let tap = ManaSource::new(mountain, 0, None);
    assert!(
        go(vec![
            tap.clone(),
            sacrificing(squander, mountain, ManaType::Red)
        ])
        .is_ok()
    );
    assert!(
        go(vec![
            sacrificing(squander, mountain, ManaType::Red),
            tap.clone()
        ])
        .is_err()
    );
    assert!(go(vec![tap, sacrificing(squander, forest, ManaType::Red)]).is_err());
    // A client is told what each land gives.
    let option = mana_source(&s, P0, squander);
    assert_eq!(option.costs[0].candidates, vec![mountain, forest]);
    let given: Vec<_> = option
        .options_paid_with
        .iter()
        .map(|p| (p.object, p.options.clone()))
        .collect();
    assert_eq!(
        given,
        vec![
            (mountain, vec![ManaType::Red]),
            (forest, vec![ManaType::Green])
        ]
    );
}

/// Rules 602.2b / 701.26: a creature untapped for a mana ability taps for
/// mana again in the same payment.
#[test]
fn rule_118_3_an_elf_untapped_for_mana_taps_again() {
    let elf = |name: &str| {
        body(name).with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green])),
        ))
    };
    let seeker = CardDefinition::artifact(OracleId::new("test-seeker"), "Seeker", "{0}")
        .with_ability(mana_ability(
            vec![
                Cost::Tap,
                Cost::UntapMatching {
                    filter: ObjectFilter::creature().you_control(),
                    count: 1,
                },
            ],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green])),
        ));
    let s = Scenario::new()
        .permanent(P0, elf("Elf"))
        .permanent(P0, seeker)
        .card_in_hand(P0, zap("{3}"))
        .build();
    let (elf, seeker) = (on(&s, P0, "Elf"), on(&s, P0, "Seeker"));
    let spell = s.find_in_hand_named(P0, "Zap").unwrap();
    let tap = ManaSource::new(elf, 0, None);
    let untap = ManaSource::new(seeker, 0, None).paying(vec![AdditionalCost::Untap(vec![elf])]);
    let go = |sources: Vec<ManaSource>| {
        cast_from(
            &s,
            P0,
            spell,
            vec![Target::Object(elf)],
            from_sources(sources),
        )
    };
    assert!(go(vec![tap.clone(), untap.clone(), tap.clone()]).is_ok());
    assert!(go(vec![untap.clone(), tap.clone(), tap.clone()]).is_err());
    assert!(go(vec![tap.clone(), tap]).is_err());
}

/// Rules 602.2b / 118.3: activating an ability: its source may be given up
/// for its mana, unless the source itself pays part of the cost.
#[test]
fn rule_602_2b_an_abilitys_source_is_sacrificed_for_its_mana() {
    let one = || Cost::Mana(ManaCost::parse("{1}").unwrap());
    let sage = body("Sage")
        .with_ability(Ability::activated(vec![one()], vec![], Effect::draw(1)))
        .with_ability(Ability::activated(
            vec![one(), Cost::Tap],
            vec![],
            Effect::draw(1),
        ))
        .with_ability(Ability::activated(
            vec![one(), Cost::SacrificeThis],
            vec![],
            Effect::draw(1),
        ));
    let s = Scenario::new()
        .permanent(P0, bone_altar())
        .permanent(P0, sage)
        .unknown_library(P0, 5)
        .build();
    let (altar, sage) = (on(&s, P0, "Bone Altar"), on(&s, P0, "Sage"));
    let go = |ability: usize| {
        let payment = from_sources(vec![sacrificing(altar, sage, ManaType::Red)]);
        activate(&s, P0, sage, ability, vec![], payment)
    };
    let t = resolve_top(&go(0).unwrap());
    assert_eq!(t.player(P0).hand.len(), 1);
    for ability in [1, 2] {
        let refused = go(ability).unwrap_err().to_string();
        assert!(
            refused.contains("Sage has already been given up"),
            "{refused}"
        );
    }
}

/// Rule 118.2: a cost paid as something resolves.
#[test]
fn rule_118_2_a_sacrifice_for_mana_as_something_resolves() {
    let tax = CardDefinition::sorcery(OracleId::new("test-tax"), "Tax", "{0}").spell(
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: ManaCost::parse("{1}").unwrap(),
                life: 0,
            },
            then: None,
            otherwise: Some(Box::new(Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(5),
            })),
        },
    );
    let s = Scenario::new()
        .permanent(P0, bone_altar())
        .permanent(P0, body("Mine"))
        .card_in_hand(P0, tax)
        .build();
    let (altar, mine) = (on(&s, P0, "Bone Altar"), on(&s, P0, "Mine"));
    let card = s.find_in_hand_named(P0, "Tax").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let paid = pay(
        &s,
        P0,
        Some(from_sources(vec![sacrificing(altar, mine, ManaType::Red)])),
    );
    assert!(paid.pending.is_none());
    assert!(paid.object(mine).is_none());
    assert_eq!(paid.player(P0).life, 20);
}

/// Rules 508.1f / 508.1i-k: an attacker sacrificed for the mana of its own
/// attack tax doesn't become an attacking creature; it's tapped before the
/// tax is paid, so it can't tap for it.
#[test]
fn rule_508_1k_an_attacker_sacrificed_for_its_attack_tax() {
    let elf = body("Elf").with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::Fixed(vec![ManaType::Green; 2])),
    ));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, bone_altar())
        .permanent(P0, elf)
        .permanent(P0, body("Two"))
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[PROPAGANDA])
        .build();
    let (altar, elf, two) = (
        on(&s, P0, "Bone Altar"),
        on(&s, P0, "Elf"),
        on(&s, P0, "Two"),
    );
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let go = |sources: Vec<ManaSource>| {
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: elf,
                    target: AttackTarget::Player(P1),
                }],
            )
            .payment(from_sources(sources))
            .build(),
            &ApplyFlags::NONE,
        )
    };
    let land = ManaSource::new(forest, 0, None);
    let t = go(vec![land.clone(), sacrificing(altar, two, ManaType::Red)]).unwrap();
    assert!(t.object(elf).unwrap().is_attacking());
    let t = go(vec![land, sacrificing(altar, elf, ManaType::Red)]).unwrap();
    assert!(t.object(elf).is_none());
    assert!(!t.permanents().any(|o| o.is_attacking()));
    assert!(go(vec![ManaSource::new(elf, 0, None)]).is_err());
}

/// `auto_payment` taps for a mana ability that names what it taps only when
/// nothing else pays, and gives nothing up by itself; `can_cast` says the
/// spell can be cast all the same.
#[test]
fn auto_payment_leaves_what_is_given_up_to_the_player() {
    let drum = CardDefinition::artifact(OracleId::new("test-drum"), "Drum", "{0}").with_ability(
        mana_ability(
            vec![Cost::tap_matching(
                ObjectFilter::creature().you_control(),
                1,
            )],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Red])),
        ),
    );
    let board = |extra: CardDefinition, lands: &[OracleId]| {
        Scenario::new()
            .permanent(P0, extra)
            .permanent(P0, body("One"))
            .permanent(P0, body("Two"))
            .battlefield(P0, lands)
            .card_in_hand(P0, zap("{R}{R}"))
            .build()
    };
    let paid = |s: &GameState| {
        let spell = s.find_in_hand_named(P0, "Zap").unwrap();
        let action = GameAction::cast(P0, spell)
            .targets(vec![Target::Object(on(s, P0, "One"))])
            .build();
        assert!(queries::can_cast(s, spell, false, None));
        queries::auto_payment(s, &action).map(|a| match a {
            GameAction::CastSpell { payment, .. } => payment.mana_sources,
            other => panic!("{other:?}"),
        })
    };
    let s = board(drum.clone(), &[MOUNTAIN, MOUNTAIN]);
    assert!(paid(&s).unwrap().iter().all(|m| m.costs.is_empty()));
    let s = board(drum, &[]);
    let sources = paid(&s).unwrap();
    assert_eq!(sources.len(), 2);
    assert!(sources.iter().all(|m| m.costs.len() == 1));
    assert!(paid(&board(bone_altar(), &[])).is_err());
}

/// Rule 302.6: a creature that came under your control this turn can't tap
/// for mana; lands still pay without it.
#[test]
fn auto_payment_passes_over_a_creature_that_cant_tap() {
    let elf = body("Elf").with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::Fixed(vec![ManaType::Red])),
    ));
    let s = Scenario::new()
        .permanent(P0, elf)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .card_in_hand(P0, zap("{R}{R}"))
        .build();
    let mut s = s;
    let id = on(&s, P0, "Elf");
    s.object_mut(id).unwrap().summoning_sick = true;
    let spell = s.find_in_hand_named(P0, "Zap").unwrap();
    let action = GameAction::cast(P0, spell)
        .targets(vec![Target::Object(id)])
        .build();
    assert!(queries::auto_payment(&s, &action).is_ok());
}

/// Rule 603.2c: creatures sacrificed for two mana abilities die one after
/// the other.
#[test]
fn rule_603_2c_two_sacrifices_for_mana_are_two_events() {
    let mourner = CardDefinition::enchantment(OracleId::new("test-mourner"), "Mourner", "{0}")
        .with_ability(Ability::triggered(
            Trigger::OneOrMore(EventFilter::dies(ObjectFilter::creature())),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            },
        ));
    let s = Scenario::new()
        .permanent(P0, bone_altar())
        .permanent(P0, mourner)
        .permanent(P0, body("One"))
        .permanent(P0, body("Two"))
        .permanent(P1, body("Theirs"))
        .card_in_hand(P0, zap("{R}{R}"))
        .build();
    let altar = on(&s, P0, "Bone Altar");
    let spell = s.find_in_hand_named(P0, "Zap").unwrap();
    let sources = ["One", "Two"].map(|n| sacrificing(altar, on(&s, P0, n), ManaType::Red));
    let t = cast_from(
        &s,
        P0,
        spell,
        vec![Target::Object(on(&s, P1, "Theirs"))],
        from_sources(sources.to_vec()),
    )
    .unwrap();
    assert_eq!(t.stack.len(), 3, "the spell and two triggers");
}

/// Rule 509.1g: a blocker sacrificed for the mana of its cost to block
/// doesn't become a blocking creature, and the attacker isn't blocked.
#[test]
fn rule_509_1g_a_blocker_sacrificed_for_its_cost_to_block() {
    let toll = CardDefinition::enchantment(OracleId::new("test-toll"), "Toll", "{0}").with_ability(
        Ability::Static(StaticAbility::cost_to_block(
            ObjectFilter::creature(),
            ManaCost::parse("{1}").unwrap(),
        )),
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, body("Attacker"))
        .permanent(P0, toll)
        .permanent(P1, bone_altar())
        .permanent(P1, body("Blocker"))
        .permanent(P1, body("Other"))
        .build();
    let (attacker, altar) = (on(&s, P0, "Attacker"), on(&s, P1, "Bone Altar"));
    let (blocker, other) = (on(&s, P1, "Blocker"), on(&s, P1, "Other"));
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
    );
    let s = act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1));
    let go = |given_up: ObjectId| {
        act(
            &s,
            GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }])
                .payment(from_sources(vec![sacrificing(
                    altar,
                    given_up,
                    ManaType::Red,
                )]))
                .build(),
        )
    };
    let t = go(other);
    assert_eq!(t.object(blocker).unwrap().blocking, vec![attacker]);
    let t = go(blocker);
    assert!(t.object(blocker).is_none());
    assert!(!t.object(attacker).unwrap().blocked);
}

/// Rules 116.2 / 118.3: the card a special action is taken with isn't
/// discarded for its mana (plot, 702.170a).
#[test]
fn rule_116_2_a_card_isnt_discarded_to_plot_it() {
    let bin = CardDefinition::artifact(OracleId::new("test-bin"), "Bin", "{0}").with_ability(
        mana_ability(
            vec![Cost::DiscardCard],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Red])),
        ),
    );
    let s = Scenario::new()
        .permanent(P0, bin)
        .card_in_hand(P0, zap("{5}").with_ability(Ability::plot("{R}")))
        .hand(P0, &[FOREST])
        .build();
    let bin = on(&s, P0, "Bin");
    let card = s.find_in_hand_named(P0, "Zap").unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let go = |discarded: ObjectId| {
        let source = ManaSource::new(bin, 0, None).paying(vec![AdditionalCost::Discard(discarded)]);
        apply(
            &s,
            GameAction::plot(P0, card)
                .payment(from_sources(vec![source]))
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert_eq!(go(forest).unwrap().exile.len(), 1);
    assert!(go(card).unwrap_err().to_string().contains("given up"));
}

/// Rule 118.3: a card exiled from the graveyard for mana doesn't also pay
/// the rest of a cost paid as something resolves.
#[test]
fn rule_118_3_a_card_exiled_for_mana_as_something_resolves() {
    let nest = CardDefinition::enchantment(OracleId::new("test-nest"), "Nest", "{0}").with_ability(
        mana_ability(
            vec![Cost::ExileMatching(
                ObjectFilter::card_in_graveyard().you_own(),
            )],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Red])),
        ),
    );
    let tax = CardDefinition::sorcery(OracleId::new("test-tax"), "Tax", "{0}").spell(
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::ManaAndExileFromGraveyard {
                mana: ManaCost::parse("{1}").unwrap(),
                count: 1,
            },
            then: Some(Box::new(Effect::draw(1))),
            otherwise: None,
        },
    );
    let s = Scenario::new()
        .permanent(P0, nest)
        .card_in_hand(P0, tax)
        .graveyard(P0, &[FOREST, MOUNTAIN])
        .unknown_library(P0, 3)
        .build();
    let nest = on(&s, P0, "Nest");
    let card = s.find_in_hand_named(P0, "Tax").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let mountain = s.find_in_graveyard(P0, &MOUNTAIN).unwrap();
    let go = |for_mana: ObjectId, for_cost: ObjectId| {
        let source = ManaSource::new(nest, 0, None).paying(vec![AdditionalCost::Exile(for_mana)]);
        let payment = Payment {
            additional: vec![AdditionalCost::Exile(for_cost)],
            ..from_sources(vec![source])
        };
        apply(
            &s,
            GameAction::PayCost {
                player: P0,
                payment: Some(payment),
            },
            &ApplyFlags::NONE,
        )
    };
    assert_eq!(go(forest, mountain).unwrap().player(P0).hand.len(), 1);
    assert!(go(forest, forest).is_err());
}

/// Rule 609.4b: "You may spend white mana as though it were mana of any
/// color. You may spend other mana only as though it were colorless mana":
/// white pays for anything, other mana only for generic and colorless costs.
#[test]
fn rule_609_4b_other_mana_spent_only_as_colorless() {
    let dawn = CardDefinition::enchantment(OracleId::new("test-dawn"), "Dawn", "{0}")
        .with_ability(Ability::Static(StaticAbility::spend_mana_as_though(
            Some(Color::White),
            None,
        )))
        .with_ability(Ability::Static(StaticAbility::SpendManaOnlyAsColorless {
            except: Some(Color::White),
        }));
    let spell = |name: &str, cost: &str| {
        CardDefinition::sorcery(OracleId::new(name), name, cost).spell(vec![], Effect::gain_life(1))
    };
    let castable = |cost: &str, mana: &[ManaType]| {
        let mut scenario = Scenario::new()
            .permanent(P0, dawn.clone())
            .card_in_hand(P0, spell("test-spell", cost));
        for m in mana {
            scenario = scenario.mana(P0, *m, 1);
        }
        let s = scenario.build();
        let card = s.find_in_hand_named(P0, "test-spell").unwrap();
        cast_from(&s, P0, card, vec![], Payment::from_pool()).is_ok()
    };
    use ManaType::*;
    assert!(castable("{G}", &[White]));
    assert!(!castable("{G}", &[Green]), "green pays no colored cost");
    assert!(castable("{1}", &[Green]));
    assert!(castable("{C}", &[Green]), "as though it were colorless");
    assert!(castable("{2}{B}", &[White, Green, Red]));
    assert!(!castable("{1}{B}{B}", &[White, Black, Black]));
}

/// Rules 106.12b / 614.1a: "That player chooses a color. Until end of turn,
/// lands tapped for mana produce mana of the chosen color instead of any
/// other color": as much of it, colorless mana unchanged, for this turn.
#[test]
fn rule_106_12b_lands_produce_the_chosen_color_instead_of_any_other() {
    let turn_to = |c: Color| {
        Effect::when(
            Condition::ChosenColorIs(c),
            Effect::this_turn_only(StaticAbility::Replace {
                event: ProposedEvent::tapped_for_mana(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )
                .colored_mana_only(),
                instead: Instead::ProducesType {
                    options: vec![ManaType::from_color(c)],
                    amount: None,
                },
            }),
        )
    };
    let hall = CardDefinition::sorcery(OracleId::new("test-hall"), "Hall", "{0}").spell(
        vec![],
        Effect::seq(
            std::iter::once(Effect::ChooseColor)
                .chain(Color::ALL.map(turn_to))
                .collect(),
        ),
    );
    let mixed = CardDefinition::land(OracleId::new("test-mixed"), "Mixed").with_ability(
        Ability::mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![
                ManaType::Colorless,
                ManaType::Red,
                ManaType::Green,
            ])),
        ),
    );
    let s = Scenario::new()
        .card_in_hand(P0, hall)
        .battlefield(P0, &[FOREST])
        .permanent(P0, mixed)
        .build();
    let hall = s.find_in_hand_named(P0, "Hall").unwrap();
    let s = resolve_top(&cast_from(&s, P0, hall, vec![], Payment::default()).unwrap());
    let s = option(&s, P0, 1); // blue
    let tap = |s: &GameState, name: &str| {
        let land = s.find_on_battlefield_named(P0, name).unwrap();
        let s = activate(s, P0, land, 0, vec![], Payment::default()).unwrap();
        let pool = &s.player(P0).mana_pool;
        [
            ManaType::Colorless,
            ManaType::Blue,
            ManaType::Red,
            ManaType::Green,
        ]
        .map(|m| pool.units.iter().filter(|u| u.kind == m).count())
    };
    assert_eq!(tap(&s, "Forest"), [0, 1, 0, 0]);
    assert_eq!(tap(&s, "Mixed"), [1, 2, 0, 0]);
}

/// Hall of the Bandit Lord: a creature spell its mana is spent on gains
/// haste for good (rules 106.6, 400.7a, 611.2a); without the mana it doesn't.
#[test]
fn haste_from_the_mana_spent_lasts() {
    let s = Scenario::new()
        .battlefield(P0, &[HALL_OF_THE_BANDIT_LORD])
        .hand(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let hall = s.find_on_battlefield(P0, &HALL_OF_THE_BANDIT_LORD).unwrap();
    let plain = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = plain.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!plain.has_keyword(bears, Keyword::Haste));
    let index = s
        .abilities_of(hall)
        .iter()
        .position(Ability::is_mana_ability)
        .unwrap();
    let paid = Payment {
        mana_sources: vec![ManaSource::new(hall, index, None)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], paid));
    assert_eq!(s.player(P0).life, 17);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bears, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.has_keyword(bears, Keyword::Haste), "no duration");
}

/// "For each colored mana symbol in [a card]'s mana cost, add one mana of
/// that color" (rules 107.4, 107.4e): a monocolored hybrid or Phyrexian
/// symbol one of its color, a two-color hybrid one of either, chosen;
/// generic, colorless and X add nothing.
#[test]
fn mana_for_each_colored_symbol_of_a_mana_cost() {
    let instant = |name: &str, cost: &str| {
        CardDefinition::instant(OracleId::new(format!("test-{name}")), name, cost)
    };
    let reader = instant("Reader", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::produce(ManaProduce::ColoredSymbolsOf(Objects::Target(0))),
    );
    let read = |cost: &str| {
        let s = Scenario::new()
            .card_in_hand(P0, reader.clone())
            .card_in_graveyard(P0, instant("Read", cost))
            .build();
        let card = s.find_in_hand_named(P0, "Reader").unwrap();
        let of = s.player(P0).graveyard[0];
        resolve_top(&cast_from(&s, P0, card, vec![Target::Object(of)], Payment::default()).unwrap())
    };
    let pool = |s: &GameState| ManaType::ALL.map(|m| s.player(P0).mana_pool.get(m));
    let expected = |list: &[(ManaType, u32)]| {
        ManaType::ALL.map(|m| {
            list.iter()
                .filter(|(k, _)| *k == m)
                .map(|(_, n)| *n)
                .sum::<u32>()
        })
    };
    use ManaType::*;
    assert_eq!(
        pool(&read("{3}{U}{U}{B}")),
        expected(&[(Blue, 2), (Black, 1)])
    );
    assert_eq!(pool(&read("{X}{C}{5}")), expected(&[]));
    assert_eq!(pool(&read("{2/W}{R/P}")), expected(&[(White, 1), (Red, 1)]));
    let s = read("{G}{W/U}{B}");
    assert_eq!(
        pool(&option(&s, P0, 1)),
        expected(&[(Green, 1), (Blue, 1), (Black, 1)])
    );
    assert_eq!(
        pool(&option(&s, P0, 0)),
        expected(&[(Green, 1), (White, 1), (Black, 1)])
    );
}

/// "[Cost], Mill a card: [something about] the milled card" (rules 701.17c,
/// 608.2h): the card milled for the cost is among what paid it.
#[test]
fn mana_from_the_card_milled_for_the_cost() {
    let pendant = CardDefinition::artifact(OracleId::new("test-pendant"), "Pendant", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::Mill(1)],
            vec![],
            Effect::produce(ManaProduce::ColoredSymbolsOf(Objects::PaidForCost)),
        ));
    let milled = CardDefinition::instant(OracleId::new("test-milled"), "Milled", "{1}{U}{B}");
    let s = Scenario::new()
        .permanent(P0, pendant)
        .card_in_library(P0, milled)
        .build();
    let id = s.find_on_battlefield_named(P0, "Pendant").unwrap();
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

/// Rules 106.12b / 614.1a: "it produces colorless mana instead of white
/// mana": only white mana among what it produces is changed.
#[test]
fn a_land_can_produce_one_type_instead_of_another() {
    let gnomes = CardDefinition::enchantment(OracleId::new("test-gnomes"), "Gnomes", "{0}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::TappedForMana {
                what: ObjectFilter::permanent().with_type(CardType::Land),
                at_least: 0,
                colored_only: false,
            },
            instead: Instead::ProducesInsteadOf {
                from: ManaType::White,
                to: ManaType::Colorless,
            },
        }));
    let s = Scenario::new()
        .permanent(P1, gnomes)
        .battlefield(P0, &[PLAINS, FOREST])
        .build();
    for (land, mana) in [(PLAINS, ManaType::Colorless), (FOREST, ManaType::Green)] {
        let id = s.find_on_battlefield(P0, &land).unwrap();
        let s = activate(&s, P0, id, 0, vec![], Payment::default()).unwrap();
        let pool = &s.player(P0).mana_pool.units;
        assert_eq!(pool.iter().map(|u| u.kind).collect::<Vec<_>>(), [mana]);
    }
}

/// Rules 609.4b / 118.8: "for one spell this turn, you may spend mana as
/// though it were mana of any type to pay that spell's mana cost": its
/// additional costs are paid as always, and it's used up by the first spell
/// whose mana cost needs it.
#[test]
fn mana_of_any_type_can_pay_one_spells_mana_cost_and_no_additional_cost() {
    let star = || {
        CardDefinition::instant(OracleId::new("test-star"), "Star", "{0}").spell(
            vec![],
            Effect::player_gets(PlayerRef::Controller, StaticAbility::AnyTypeForOneManaCost),
        )
    };
    let gainer = |name: &str, cost: &str| {
        CardDefinition::instant(OracleId::new(format!("test-{name}")), name, cost)
            .with_ability(Ability::kicker("{B}"))
            .spell(vec![], Effect::gain_life(1))
    };
    let s = Scenario::new()
        .card_in_hand(P0, star())
        .card_in_hand(P0, gainer("Red One", "{R}"))
        .card_in_hand(P0, gainer("Green One", "{G}"))
        .card_in_hand(P0, gainer("Blue One", "{U}{C}"))
        .mana(P0, ManaType::Green, 4)
        .build();
    let named = |s: &GameState, name: &str| s.find_in_hand_named(P0, name).unwrap();
    let pay = |s: &GameState, name: &str, kicked: bool| {
        let mut payment = Payment::from_pool();
        if kicked {
            payment.additional = vec![AdditionalCost::Kicker { times: 1 }];
        }
        cast_from(s, P0, named(s, name), vec![], payment)
    };
    assert!(pay(&s, "Red One", false).is_err());
    let s = resolve_top(&pay(&s, "Star", false).unwrap());
    // It isn't needed for a spell its colors pay for.
    let s = resolve_top(&pay(&s, "Green One", false).unwrap());
    assert!(
        pay(&s, "Red One", true).is_err(),
        "the kicker still asks for black mana"
    );
    let once = resolve_top(&pay(&s, "Blue One", false).unwrap());
    assert_eq!(once.player(P0).life, 22);
    assert!(pay(&once, "Red One", false).is_err(), "one spell only");
    assert!(pay(&s, "Red One", false).is_ok());
}

/// Rule 106.12: "each player who tapped a land for mana this turn": a mana
/// ability of the land with {T} in its cost was activated, not another of
/// its abilities.
#[test]
fn rule_106_12_who_tapped_a_land_for_mana_this_turn() {
    let tapped = |who| {
        Condition::happened_this_turn(
            EventFilter::new(EventKind::AbilityActivated)
                .source(ObjectFilter::permanent().with_type(CardType::Land))
                .with(EventPredicate::ManaAbility)
                .with(EventPredicate::TapInCost(true))
                .with(EventPredicate::PlayerIs(who)),
        )
    };
    let check = CardDefinition::instant(OracleId::new("test-check"), "Check", "{0}").spell(
        vec![],
        Effect::ForEachPlayer {
            players: PlayerRef::EachPlayer,
            effect: Box::new(Effect::when(
                tapped(PlayerRef::ThatPlayer),
                Effect::LoseLife {
                    player: PlayerRef::ThatPlayer,
                    amount: Amount::Fixed(1),
                },
            )),
        },
    );
    let port = CardDefinition::land(OracleId::new("test-port"), "Port").with_ability(
        Ability::activated(vec![Cost::Tap], vec![], Effect::gain_life(0)),
    );
    let s = Scenario::new()
        .card_in_hand(P0, check)
        .battlefield(P0, &[FOREST])
        .permanent(P0, port)
        .build();
    let check = |s: &GameState| {
        let card = s.find_in_hand_named(P0, "Check").unwrap();
        let s = resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap());
        (s.player(P0).life, s.player(P1).life)
    };
    let tap = |s: &GameState, name: &str| {
        let land = s.find_on_battlefield_named(P0, name).unwrap();
        activate(s, P0, land, 0, vec![], Payment::default()).unwrap()
    };
    assert_eq!(check(&resolve_top(&tap(&s, "Port"))), (20, 20));
    assert_eq!(check(&tap(&s, "Forest")), (19, 20));
}

/// "Whenever a land is tapped for mana, its controller adds an additional
/// one mana of any color."
fn any_color_flare(name: &str) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new(format!("test-{name}")), name, "{0}").with_ability(
        Ability::triggered(
            Trigger::TappedForMana(ObjectFilter::permanent().with_type(CardType::Land)),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::Triggering,
                effect: Box::new(Effect::produce(ManaProduce::Choice {
                    options: vec![
                        ManaType::White,
                        ManaType::Blue,
                        ManaType::Black,
                        ManaType::Red,
                        ManaType::Green,
                    ],
                    count: 1,
                })),
            },
        ),
    )
}

/// `Scenario` with a land tapping for `mana` and two such abilities.
fn land_with_two_any_color_flares(mana: ManaProduce) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .permanent(P0, any_color_flare("Flare One"))
        .permanent(P0, any_color_flare("Flare Two"))
        .permanent(P0, tap_land(mana))
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-grixis"), "Test Grixis", "{U}{B}{G}")
                .spell(vec![], Effect::gain_life(2)),
        )
        .build();
    let land = s.find_on_battlefield_named(P0, "Test Land").unwrap();
    (s, land)
}

/// Rules 106.1a / 605.3b: a client is told of each color to choose, of a
/// land with no choice of its own too, and may name them apart.
#[test]
fn each_triggered_mana_ability_asks_for_its_own_color() {
    let green = ManaProduce::Fixed(vec![ManaType::Green]);
    let (s, land) = land_with_two_any_color_flares(green);
    let asked = queries::triggered_mana_asked(&s, P0, land, 0, None, &[]);
    assert_eq!(asked.len(), 2);
    assert_eq!(
        asked.iter().map(|a| a.by).collect::<Vec<_>>(),
        ["Flare One", "Flare Two"].map(|n| s.find_on_battlefield_named(P0, n).unwrap())
    );
    assert!(asked.iter().all(|a| a.options.len() == 5));
    let named = Payment {
        additional: vec![AdditionalCost::TriggeredManaChoice {
            source: land,
            mana: vec![ManaType::Blue, ManaType::Red],
        }],
        ..Payment::default()
    };
    let s = activate(&s, P0, land, 0, vec![], named).unwrap();
    for m in [ManaType::Green, ManaType::Blue, ManaType::Red] {
        assert_eq!(s.player(P0).mana_pool.get(m), 1);
    }
}

/// Rule 106.12a: what "one mana of any type that land produced" asks
/// follows what the land is chosen to make.
#[test]
fn the_types_asked_for_follow_the_lands_own_choice() {
    let combination = |n| ManaProduce::AnyCombination {
        count: Amount::Fixed(n),
        options: vec![ManaType::White, ManaType::Blue],
        colors_of: None,
    };
    let s = Scenario::new()
        .permanent(P0, flare("Flare One"))
        .permanent(P0, any_color_flare("Flare Two"))
        .permanent(P0, tap_land(combination(2)))
        .build();
    let land = s.find_on_battlefield_named(P0, "Test Land").unwrap();
    let options = |mana: &[ManaType]| -> Vec<usize> {
        queries::triggered_mana_asked(&s, P0, land, 0, mana.first().copied(), mana)
            .iter()
            .map(|a| a.options.len())
            .collect()
    };
    assert_eq!(options(&[ManaType::White, ManaType::Blue]), vec![2, 5]);
    assert_eq!(options(&[ManaType::White, ManaType::White]), vec![5]);
    assert_eq!(options(&[]), Vec::<usize>::new(), "no mana, no trigger");
}

/// Rules 601.2g / 605.3b: automatic payment counts the colors triggered
/// mana abilities may add, whatever the land's own mana is.
#[test]
fn automatic_payment_names_the_triggered_mana_abilities_colors() {
    let either = ManaProduce::Choice {
        options: vec![ManaType::Green, ManaType::White],
        count: 1,
    };
    for mana in [ManaProduce::Fixed(vec![ManaType::Green]), either] {
        let (s, _) = land_with_two_any_color_flares(mana);
        let card = s.find_in_hand_named(P0, "Test Grixis").unwrap();
        assert_eq!(queries::playable_cards(&s, P0).cards.len(), 1);
        let paid = queries::auto_payment(&s, &GameAction::cast(P0, card).build()).unwrap();
        let s = resolve_top(&apply(&s, paid, &ApplyFlags::NONE).unwrap());
        assert_eq!(s.player(P0).life, 22);
        assert!(s.player(P0).mana_pool.units.is_empty());
    }
}

/// Rules 106.6 / 702.193a: "spend this mana only to activate power-up
/// abilities": any power-up ability, but neither the same creature's other
/// abilities nor a spell.
#[test]
fn mana_for_power_up_abilities_pays_a_power_up_cost_only() {
    let one = || vec![Cost::Mana(ManaCost::parse("{1}").unwrap())];
    let hero = CardDefinition::creature(OracleId::new("test-hero"), "Test Hero", "{5}", &[], 2, 2)
        .with_ability(
            Ability::activated(one(), vec![], Effect::gain_life(1))
                .with_text("{1}: You gain 1 life."),
        )
        .with_ability(
            Ability::power_up(one(), vec![], Effect::plus_one_counters_on_self(1))
                .with_text("Power-up — {1}: Put a +1/+1 counter on this creature."),
        );
    let s = Scenario::new()
        .permanent(
            P0,
            land_with_restriction(ManaRestriction::only_power_up_abilities()),
        )
        .permanent(P0, hero)
        .hand(P0, &[SOL_RING])
        .build();
    let land = s.find_on_battlefield_named(P0, "Restricted Land").unwrap();
    let hero = s.find_on_battlefield_named(P0, "Test Hero").unwrap();
    assert!(
        activate(&s, P0, hero, 0, vec![], Payment::tap(&[land])).is_err(),
        "not a power-up ability"
    );
    assert!(
        try_cast(&s, P0, &SOL_RING, vec![], Payment::tap(&[land])).is_err(),
        "a spell"
    );
    let s = resolve_top(&activate(&s, P0, hero, 1, vec![], Payment::tap(&[land])).unwrap());
    assert_eq!(s.power(hero), Some(3));
}

/// "Until end of turn, you may tap lands you don't control for mana. Spend
/// this mana only to cast spells" (Piracy).
fn borrowed_lands() -> CardDefinition {
    CardDefinition::enchantment(
        OracleId::new("test-borrowed-lands"),
        "Borrowed Lands",
        "{0}",
    )
    .with_ability(Ability::Static(StaticAbility::TapForMana {
        filter: ObjectFilter::permanent()
            .with_type(CardType::Land)
            .controlled_by(ControllerFilter::Opponent),
        spells_only: true,
    }))
}

/// Rules 602.1b / 106.12: an effect lets a player tap another's lands for
/// mana. The mana is theirs, and only casts spells (106.6); the land's
/// controller can still tap it, and nobody else's permission changes.
#[test]
fn a_player_may_tap_lands_they_dont_control_for_mana() {
    let s = Scenario::new()
        .permanent(P0, borrowed_lands())
        .battlefield(P0, &[MOUNTAIN])
        .battlefield(P1, &[FOREST, STEAM_VENTS])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let vents = s.find_on_battlefield(P1, &STEAM_VENTS).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let offered: Vec<ObjectId> = queries::mana_sources(&s, P0)
        .iter()
        .map(|m| m.object)
        .collect();
    for land in [forest, vents, mountain] {
        assert!(offered.contains(&land));
    }
    assert!(queries::can_activate(&s, P0, forest, 0));
    let tapped = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert!(tapped.object(forest).unwrap().tapped);
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(tapped.player(P1).mana_pool.total(), 0);
    assert!(
        activate(&tapped, P0, forest, 0, vec![], Payment::default()).is_err(),
        "it's tapped"
    );
    // What a client lists for them: the land's mana ability, and nothing of
    // a permanent they may not tap.
    let listed = |by, id| {
        let list = queries::abilities_for(&s, id, by, None);
        list.iter()
            .map(|a| a.mana_options.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(listed(P0, forest).len(), 1);
    let vents_mana = listed(P0, vents).concat();
    assert_eq!(vents_mana, [ManaType::Blue, ManaType::Red]);
    assert!(listed(P1, mountain).is_empty());
    assert_eq!(listed(P1, forest).len(), 1);
    // The other way round, nothing lets them.
    let s1 = act(&s, GameAction::pass(P0));
    assert!(activate(&s1, P1, mountain, 0, vec![], Payment::default()).is_err());
    assert!(activate(&s1, P1, forest, 0, vec![], Payment::default()).is_ok());

    // It pays for a spell.
    let red = activate_for_mana(&s, P0, vents, 0, Payment::default(), ManaType::Red).unwrap();
    let cast = try_cast(
        &red,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(resolve_top(&cast).player(P1).life, 17);
}

/// Rule 106.6: not for an ability; their own land's mana is unrestricted.
/// On mana with a restriction of its own, both hold: artifact spells only,
/// and nothing but spells.
#[test]
fn mana_from_lands_a_player_doesnt_control_is_only_for_spells() {
    let pump = CardDefinition::creature(OracleId::new("test-pump"), "Pump", "{0}", &[], 1, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
                vec![],
                Effect::pump_self(1, 0),
            )
            .with_text("{1}: This creature gets +1/+0 until end of turn."),
        );
    let picky = CardDefinition::land(OracleId::new("test-picky-land"), "Picky Land").with_ability(
        Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..match Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Fixed(vec![ManaType::Red]),
                    restriction: Some(ManaRestriction::cant_cast_nonartifact_spells()),
                    rider: None,
                    persistent: false,
                },
            ) {
                Ability::Activated(a) => a,
                _ => unreachable!(),
            }
        }),
    );
    let s = Scenario::new()
        .permanent(P0, borrowed_lands())
        .permanent(P0, pump)
        .battlefield(P0, &[MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN])
        .permanent(P1, picky)
        .hand(P0, &[LIGHTNING_BOLT, SOL_RING])
        .build();
    let id = s.find_on_battlefield_named(P0, "Pump").unwrap();
    let mine = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let theirs = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let picky = s.find_on_battlefield_named(P1, "Picky Land").unwrap();
    let tap = |land| activate(&s, P0, land, 0, vec![], Payment::default()).unwrap();
    let pays = |s: &GameState| activate(s, P0, id, 0, vec![], Payment::from_pool()).is_ok();
    let bolts = |s: &GameState| {
        let at = vec![Target::Player(P1)];
        try_cast(s, P0, &LIGHTNING_BOLT, at, Payment::from_pool()).is_ok()
    };
    let rings = |s: &GameState| try_cast(s, P0, &SOL_RING, vec![], Payment::from_pool()).is_ok();
    assert!(pays(&tap(mine)) && bolts(&tap(mine)));
    assert!(!pays(&tap(theirs)) && bolts(&tap(theirs)));
    assert!(!pays(&tap(picky)) && !bolts(&tap(picky)) && rings(&tap(picky)));
}

/// Rules 109.5 / 602.2a: the "you" of the land's ability is whoever taps it:
/// an opponent's Exotic Orchard offers what the lands of their opponent,
/// the one who controls it, could produce.
#[test]
fn a_land_tapped_by_another_player_has_that_player_as_its_you() {
    let s = Scenario::new()
        .permanent(P0, borrowed_lands())
        .battlefield(P0, &[ISLAND])
        .battlefield(P1, &[EXOTIC_ORCHARD, MOUNTAIN])
        .build();
    let orchard = s.find_on_battlefield(P1, &EXOTIC_ORCHARD).unwrap();
    let offered = queries::mana_sources(&s, P0);
    let option = offered.iter().find(|m| m.object == orchard).unwrap();
    assert_eq!(option.options, vec![ManaType::Red]);
    let take = |kind| activate_for_mana(&s, P0, orchard, 0, Payment::default(), kind);
    assert_eq!(
        take(ManaType::Red)
            .unwrap()
            .player(P0)
            .mana_pool
            .get(ManaType::Red),
        1
    );
    assert!(take(ManaType::Blue).is_err());
    // For its controller it's still the other way round.
    let s = act(&s, GameAction::pass(P0));
    let theirs = activate_for_mana(&s, P1, orchard, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(theirs.player(P1).mana_pool.get(ManaType::Blue), 1);
}

/// Rules 607.2d / 106.1a / 106.7: "as this land enters, choose a color
/// other than red. {T}: Add {R} or one mana of the chosen color": one mana
/// ability with a choice of two; with no color chosen (607.5a), only {R}.
#[test]
fn rule_607_2d_one_ability_adds_a_named_color_or_the_chosen_one() {
    let bluff = || {
        test_land(
            "Bluff",
            ManaProduce::ChoiceOrChosenColor {
                options: vec![ManaType::Red],
            },
        )
        .with_ability(Ability::as_enters_choose_among(
            EnterChoiceKind::Color,
            &["White", "Blue", "Black", "Green"],
        ))
    };
    let s = Scenario::new().card_in_hand(P0, bluff()).build();
    let card = s.find_in_hand_named(P0, "Bluff").unwrap();
    let s = act(&s, GameAction::play_land(P0, card).build());
    let s = option(&s, P0, 1);
    let land = s.find_on_battlefield_named(P0, "Bluff").unwrap();
    assert_eq!(s.object(land).unwrap().chosen_color, Some(Color::Blue));
    assert_eq!(
        mana_source(&s, P0, land).options,
        vec![ManaType::Red, ManaType::Blue]
    );
    assert_eq!(s.could_produce(land), vec![ManaType::Blue, ManaType::Red]);
    for mana in [ManaType::Red, ManaType::Blue] {
        let s = activate_for_mana(&s, P0, land, 0, Payment::default(), mana).unwrap();
        let pool = &s.player(P0).mana_pool.units;
        assert_eq!(pool.iter().map(|u| u.kind).collect::<Vec<_>>(), [mana]);
    }
    assert!(activate_for_mana(&s, P0, land, 0, Payment::default(), ManaType::Green).is_err());
    // Put there with nothing chosen.
    let s = Scenario::new().permanent(P0, bluff()).build();
    let land = s.find_on_battlefield_named(P0, "Bluff").unwrap();
    assert_eq!(s.could_produce(land), vec![ManaType::Red]);
}

/// Rules 106.6 / 603.7a / 707.10: "when you spend this mana to cast an
/// instant or sorcery spell or activate an ability, copy that spell or
/// ability": the delayed ability is put on the stack above what the mana
/// paid for, not for a mana ability or a spell it doesn't name.
#[test]
fn what_happens_when_this_mana_is_spent() {
    let palace = CardDefinition::land(OracleId::new("test-palace"), "Test Palace").with_ability(
        Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Fixed(vec![ManaType::Red]),
                    restriction: None,
                    rider: Some(ManaRider::WhenSpent {
                        spells: ObjectFilter::spell().with_type(CardType::Instant),
                        effect: Box::new(Effect::copy_spell(Objects::Triggering)),
                        on_ability: Some(Box::new(Effect::CopyAbility {
                            target: Objects::Triggering,
                        })),
                        this_turn: false,
                    }),
                    persistent: false,
                },
            )
        }),
    );
    let pinger = CardDefinition::artifact(OracleId::new("test-font"), "Test Font", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
            vec![],
            Effect::gain_life(1),
        ));
    let bear = CardDefinition::creature(
        OracleId::new("test-red-bear"),
        "Red Bear",
        "{R}",
        &["Bear"],
        2,
        2,
    );
    let s = Scenario::new()
        .permanent(P0, palace)
        .permanent(P0, pinger)
        .hand(P0, &[LIGHTNING_BOLT])
        .card_in_hand(P0, bear)
        .build();
    let palace = s.find_on_battlefield_named(P0, "Test Palace").unwrap();
    let font = s.find_on_battlefield_named(P0, "Test Font").unwrap();
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&[palace]),
    );
    assert_eq!(bolt.stack.len(), 2, "the trigger above the spell");
    let mut bolt = resolve_top(&bolt);
    while bolt.pending.is_some() {
        bolt = choose_targets(&bolt, P0, vec![Target::Player(P1)]);
    }
    let bolt = resolve_stack(&bolt);
    assert_eq!(bolt.player(P1).life, 14);

    let gain = activate(&s, P0, font, 0, vec![], Payment::tap(&[palace])).unwrap();
    assert_eq!(gain.stack.len(), 2);
    assert_eq!(resolve_stack(&gain).player(P0).life, 22);

    let bear = cast(
        &s,
        P0,
        &OracleId::new("test-red-bear"),
        vec![],
        Payment::tap(&[palace]),
    );
    assert_eq!(bear.stack.len(), 1, "a creature spell isn't one it names");
}

/// Rules 106.4 / 514.2: "when you spend this mana to cast an instant spell
/// this turn": nothing happens when mana kept into a later turn is spent.
#[test]
fn what_happens_when_this_mana_is_spent_this_turn() {
    let well = CardDefinition::enchantment(OracleId::new("test-well"), "Test Well", "{0}")
        .with_ability(Ability::Static(StaticAbility::KeepUnspentMana {
            mana: None,
            who: Who::Any,
        }));
    let rite = CardDefinition::instant(OracleId::new("test-rite"), "Test Rite", "{0}").spell(
        vec![],
        Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::Red]),
            restriction: None,
            rider: Some(ManaRider::WhenSpent {
                spells: ObjectFilter::spell().with_type(CardType::Instant),
                effect: Box::new(Effect::gain_life(1)),
                on_ability: None,
                this_turn: true,
            }),
            persistent: false,
        },
    );
    let s = Scenario::new()
        .permanent(P0, well)
        .card_in_hand(P0, rite)
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let card = s.find_in_hand_named(P0, "Test Rite").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let bolt = |s: &GameState| {
        let at = vec![Target::Player(P1)];
        cast(s, P0, &LIGHTNING_BOLT, at, Payment::from_pool())
            .stack
            .len()
    };
    assert_eq!(bolt(&s), 2);
    let later = advance_until(&s, |s| s.turn.number > 1 && s.priority == Some(P0));
    assert_eq!(later.player(P0).mana_pool.total(), 1);
    assert_eq!(bolt(&later), 1);
}

/// Rules 106.4 / 106.6 / 614.1a: unspent mana that becomes another type is
/// the same mana: what it may be spent on stays with it.
#[test]
fn unspent_mana_that_changes_type_keeps_its_restrictions() {
    let stone = CardDefinition::artifact(OracleId::new("test-stone"), "Test Stone", "{0}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::LoseUnspentMana { who: Who::You },
            instead: Instead::BecomeMana(ManaType::Colorless),
        }));
    let mut s = Scenario::new().permanent(P0, stone).build();
    let restriction = Some(ManaRestriction::only_cumulative_upkeep());
    s.player_mut(P0)
        .mana_pool
        .add_unit(mtg_engine::mana::ManaUnit {
            restriction: restriction.clone(),
            snow: true,
            ..mtg_engine::mana::ManaUnit::plain(ManaType::Green)
        });
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let units = &s.player(P0).mana_pool.units;
    assert_eq!(units.len(), 1);
    assert_eq!(units[0].kind, ManaType::Colorless);
    assert_eq!(units[0].restriction, restriction);
    assert!(units[0].snow);
}

/// Rule 106.4: "a player losing unspent mana causes that player to lose that
/// much life": each player, once however many say so, as steps end or by an
/// effect, and not for mana kept or turned into another type.
#[test]
fn losing_unspent_mana_costs_life() {
    let burn = || {
        CardDefinition::enchantment(OracleId::new("test-burn"), "Test Burn", "{0}").with_ability(
            Ability::Static(StaticAbility::UnspentManaCostsLife { who: Who::Any }),
        )
    };
    let becomes = CardDefinition::artifact(OracleId::new("test-stone"), "Test Stone", "{0}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::LoseUnspentMana { who: Who::You },
            instead: Instead::BecomeMana(ManaType::Colorless),
        }));
    let short = CardDefinition::instant(OracleId::new("test-short"), "Test Short", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::LoseUnspentMana(PlayerRef::Target(0)),
    );
    let table = || {
        Scenario::new()
            .permanent(P0, burn())
            .permanent(P1, burn())
            .mana(P0, ManaType::Red, 3)
            .mana(P1, ManaType::Blue, 2)
    };
    let life = |s: &GameState| (s.player(P0).life, s.player(P1).life);
    let combat = |s: &GameState| advance_until(s, |s| s.turn.step == Step::BeginningOfCombat);
    let s = combat(&table().build());
    assert_eq!(life(&s), (17, 18));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(life(&s), (17, 18), "nothing more to lose");
    let s = combat(&table().permanent(P0, becomes).build());
    assert_eq!(life(&s), (20, 18));
    let s = table().card_in_hand(P0, short).build();
    let card = s.find_in_hand_named(P0, "Test Short").unwrap();
    let s = cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::default()).unwrap();
    assert_eq!(life(&resolve_top(&s)), (20, 18));
}

/// Rules 106.6 / 603.7a: "{T}: Add {G}. When you spend this mana to cast a
/// spell with mana value 2 or greater, you gain 1 life": one trigger for
/// each such mana, resolving before the spell; none for a cheaper spell, and
/// none for other mana.
#[test]
fn rule_106_6_when_you_spend_this_mana_to_cast() {
    let caller = || {
        CardDefinition::land(OracleId::new("test-caller"), "Caller").with_ability(
            Ability::Activated(ActivatedAbility {
                mana_ability: true,
                ..ActivatedAbility::new(
                    vec![Cost::Tap],
                    vec![],
                    Effect::ProduceMana {
                        mana: ManaProduce::Fixed(vec![ManaType::Green]),
                        restriction: None,
                        rider: Some(ManaRider::WhenSpent {
                            spells: ObjectFilter::spell().min_mana_value(2),
                            effect: Box::new(Effect::gain_life(1)),
                            on_ability: None,
                            this_turn: false,
                        }),
                        persistent: false,
                    },
                )
            }),
        )
    };
    for (callers, spell, life) in [
        (2, GRIZZLY_BEARS, 22),
        (1, GRIZZLY_BEARS, 21),
        (1, LLANOWAR_ELVES, 20),
    ] {
        let mut position = Scenario::new().hand(P0, std::slice::from_ref(&spell));
        for _ in 0..callers {
            position = position.permanent(P0, caller());
        }
        let cost = if spell == GRIZZLY_BEARS { 2 } else { 1 };
        let s = position
            .battlefield(P0, &vec![FOREST; cost - callers])
            .build();
        let lands: Vec<ObjectId> = s.permanents().map(|o| o.id).collect();
        let mut s = cast(&s, P0, &spell, vec![], Payment::tap(&lands));
        assert_eq!(s.stack.len() as i32, 1 + life - 20);
        while s.stack.len() > 1 {
            s = resolve_top(&s);
        }
        assert_eq!(s.player(P0).life, life, "before the spell resolves");
        assert!(s.find_on_battlefield(P0, &spell).is_none());
    }
}

/// Rules 106.6 / 603.7a: "when you spend this mana to cast a creature spell,
/// [effect]": a delayed triggered ability above the spell, once for each
/// mana so spent, about the spell; nothing for another spell.
#[test]
fn rule_106_6_when_you_spend_this_mana_triggers() {
    let spring = || {
        CardDefinition::land(OracleId::new("test-spring"), "Gift Spring").with_ability(
            Ability::Activated(ActivatedAbility {
                mana_ability: true,
                ..ActivatedAbility::new(
                    vec![Cost::Tap],
                    vec![],
                    Effect::ProduceMana {
                        mana: ManaProduce::Fixed(vec![ManaType::Green]),
                        restriction: None,
                        rider: Some(ManaRider::WhenSpent {
                            on_ability: None,
                            spells: ObjectFilter::spell().with_type(CardType::Creature),
                            effect: Box::new(Effect::seq(vec![
                                Effect::gain_life(2),
                                Effect::EntersWithCounters {
                                    what: Objects::Triggering,
                                    filter: ObjectFilter::creature(),
                                    counter: CounterKind::PlusOnePlusOne,
                                    count: Amount::Fixed(1),
                                },
                            ])),
                            this_turn: false,
                        }),
                        persistent: false,
                    },
                )
            }),
        )
    };
    let growth = CardDefinition::sorcery(OracleId::new("test-draw"), "Draw", "{1}{G}")
        .spell(vec![], Effect::draw(1));
    let s = Scenario::new()
        .permanent(P0, spring())
        .permanent(P0, spring())
        .hand(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, growth)
        .unknown_library(P0, 3)
        .build();
    let springs: Vec<_> = s.battlefield.clone();
    let cast_bears = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::tap(&springs));
    assert_eq!(cast_bears.stack.len(), 3, "one trigger for each mana");
    let done = resolve_stack(&cast_bears);
    assert_eq!(done.player(P0).life, 24);
    let bears = done.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        (done.power(bears), done.toughness(bears)),
        (Some(4), Some(4))
    );

    let other = cast(
        &s,
        P0,
        &OracleId::new("test-draw"),
        vec![],
        Payment::tap(&springs),
    );
    assert_eq!(other.stack.len(), 1, "not a creature spell");
}

/// Rules 601.2h / 602.2b / 607.2d: "spend only mana of the chosen color to
/// activate this ability": no other mana pays for its generic cost, by hand
/// or automatically, and while no color is chosen none does.
#[test]
fn an_ability_only_mana_of_the_chosen_color_pays_for() {
    let mut draw = ActivatedAbility::new(
        vec![Cost::Mana(ManaCost::parse("{3}").unwrap()), Cost::Tap],
        vec![],
        Effect::draw(2),
    );
    draw.only_chosen_color = true;
    let throne = CardDefinition::artifact(OracleId::new("test-throne"), "Throne", "{0}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(Ability::Activated(draw));
    let setup = |forests: usize| {
        Scenario::new()
            .battlefield(P0, &vec![FOREST; forests])
            .battlefield(P0, &[MOUNTAIN])
            .card_in_hand(P0, throne.clone())
            .unknown_library(P0, 5)
            .build()
    };
    let chosen = |forests: usize| {
        let s = cast(
            &setup(forests),
            P0,
            &OracleId::new("test-throne"),
            vec![],
            Payment::default(),
        );
        let s = resolve_top(&s);
        // White, blue, black, red, green.
        option(&s, P0, 4)
    };
    let draw = |s: &GameState| {
        let throne = s.find_on_battlefield_named(P0, "Throne").unwrap();
        GameAction::activate(P0, throne, 1).build()
    };
    let s = chosen(3);
    let paid = queries::auto_payment(&s, &draw(&s)).expect("three Forests pay for it");
    let s = resolve_top(&apply(&s, paid, &ApplyFlags::NONE).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    assert!(!s.object(mountain).unwrap().tapped);

    let s = chosen(2);
    assert!(queries::auto_payment(&s, &draw(&s)).is_err());
    // With the mana in the pool, too.
    let pool = |green, red| {
        let mut s = chosen(0);
        s.player_mut(P0).mana_pool = Default::default();
        for (color, n) in [(ManaType::Green, green), (ManaType::Red, red)] {
            for _ in 0..n {
                s.player_mut(P0).mana_pool.add(color, 1);
            }
        }
        apply(
            &s,
            GameAction::activate(P0, s.find_on_battlefield_named(P0, "Throne").unwrap(), 1)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(pool(3, 0).is_ok());
    assert!(pool(2, 1).is_err());

    // Put there without choosing: no mana is of "the chosen color".
    let s = Scenario::new()
        .permanent(P0, throne)
        .mana(P0, ManaType::Green, 3)
        .build();
    let paid = GameAction::activate(P0, s.find_on_battlefield_named(P0, "Throne").unwrap(), 1)
        .payment(Payment::from_pool())
        .build();
    assert!(apply(&s, paid, &ApplyFlags::NONE).is_err());
}

/// Rule 607.2d: "{T}: Add {B} or one mana of the chosen color" is one mana
/// ability offering both, the fixed one first; with no color chosen, only
/// that one (rule 607.5a). Another land's "could produce" sees both (106.7).
#[test]
fn a_fixed_color_or_the_chosen_one() {
    let gate = CardDefinition::land(OracleId::new("test-gate"), "Gate").with_ability(
        Ability::mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::ChoiceOrChosenColor {
                options: vec![ManaType::Black],
            }),
        ),
    );
    let position = |chosen: Option<Color>| {
        let mut s = Scenario::new()
            .permanent(P0, gate.clone())
            .battlefield(P1, &[EXOTIC_ORCHARD])
            .build();
        let gate = s.find_on_battlefield_named(P0, "Gate").unwrap();
        s.object_mut(gate).unwrap().chosen_color = chosen;
        (s, gate)
    };
    let (s, gate) = position(Some(Color::Green));
    assert_eq!(
        s.mana_choices(gate, 0),
        vec![ManaType::Black, ManaType::Green]
    );
    let orchard = s.find_on_battlefield(P1, &EXOTIC_ORCHARD).unwrap();
    assert_eq!(
        s.mana_choices(orchard, 0),
        vec![ManaType::Black, ManaType::Green]
    );
    for color in [ManaType::Black, ManaType::Green] {
        let next = activate_for_mana(&s, P0, gate, 0, Payment::default(), color).unwrap();
        assert_eq!(next.player(P0).mana_pool.get(color), 1);
        assert_eq!(next.player(P0).mana_pool.total(), 1);
    }
    let red = activate_for_mana(&s, P0, gate, 0, Payment::default(), ManaType::Red);
    assert!(matches!(red, Err(InvalidAction::InvalidChoice { .. })));

    let (s, gate) = position(None);
    assert_eq!(s.mana_choices(gate, 0), vec![ManaType::Black]);
    let next = activate_for_mana(&s, P0, gate, 0, Payment::default(), ManaType::Black).unwrap();
    assert_eq!(next.player(P0).mana_pool.get(ManaType::Black), 1);
}

/// Rules 106.6 / 601.3e: whether mana may be spent on a spell is judged with
/// the abilities the spell is given as it's cast ("creature spells you cast
/// have convoke" leaves none "with no abilities").
#[test]
fn restricted_mana_looks_at_the_abilities_a_spell_is_given() {
    let plain = ObjectFilter::spell()
        .with_type(CardType::Creature)
        .with_no_abilities();
    let granter = CardDefinition::enchantment(OracleId::new("test-convoker"), "Convoker", "{2}")
        .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter::spell().with_type(CardType::Creature),
            ability: Box::new(Ability::Keyword(Keyword::Convoke)),
        }));
    for granting in [false, true] {
        let ogre = CardDefinition::creature(OracleId::new("test-ogre"), "Ogre", "{R}", &[], 1, 1);
        let s = Scenario::new()
            .permanent(P0, restricted_land(plain.clone()))
            .card_in_hand(P0, ogre);
        let s = match granting {
            true => s.permanent(P0, granter.clone()).build(),
            false => s.build(),
        };
        let land = s.find_on_battlefield_named(P0, "Restricted Land").unwrap();
        let card = s.find_in_hand_named(P0, "Ogre").unwrap();
        let cast = cast_from(&s, P0, card, vec![], Payment::tap(&[land]));
        assert_eq!(cast.is_ok(), !granting);
    }
}

/// Rules 107.4e / 202.2d / 202.3f: {C/W} is paid with one colorless mana or
/// one white, not with another color; it's white and counts 1 toward mana
/// value and devotion.
#[test]
fn a_hybrid_symbol_with_a_colorless_half() {
    let cost = ManaCost::parse("{C/W}{C/U}").unwrap();
    assert_eq!(cost.to_string(), "{C/W}{C/U}");
    assert_eq!(cost.mana_value(), 2);
    assert_eq!(cost.colors(), vec![Color::White, Color::Blue]);
    assert!(ManaCost::parse("{C/C}").is_err());
    let card = CardDefinition::creature(
        OracleId::new("test-fused"),
        "Fused",
        "{C/W}{C/U}",
        &["Eldrazi"],
        2,
        2,
    );
    let casts = |mana: &[(ManaType, u32)]| {
        let s = mana
            .iter()
            .fold(Scenario::new(), |s, (kind, n)| s.mana(P0, *kind, *n))
            .card_in_hand(P0, card.clone())
            .build();
        let id = s.find_in_hand_named(P0, "Fused").unwrap();
        cast_from(&s, P0, id, vec![], Payment::from_pool()).is_ok()
    };
    use ManaType::*;
    assert!(casts(&[(White, 1), (Blue, 1)]));
    assert!(casts(&[(Colorless, 2)]));
    assert!(casts(&[(Colorless, 1), (Blue, 1)]));
    assert!(!casts(&[(White, 2)]));
    assert!(!casts(&[(Red, 1), (Blue, 1)]));
    assert!(!casts(&[(Colorless, 1)]));

    // Lands pay for it by themselves too, and a white creature by convoke.
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, ISLAND])
        .card_in_hand(P0, card)
        .build();
    let id = s.find_in_hand_named(P0, "Fused").unwrap();
    let action = GameAction::cast(P0, id).build();
    assert!(queries::auto_payment(&s, &action).is_ok());
}

/// Rules 106.12b / 601.2g: "if you tap a basic land for mana, it produces
/// three times as much of that mana instead": one Forest then pays for a
/// spell that takes three mana, and not for one that takes four.
#[test]
fn automatic_payment_counts_mana_a_replacement_effect_multiplies() {
    let tripler = || {
        CardDefinition::enchantment(OracleId::new("test-tripler"), "Tripler", "{4}{G}")
            .with_ability(Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::tapped_for_mana(
                    ObjectFilter::permanent()
                        .supertype(Supertype::Basic)
                        .you_control(),
                ),
                instead: Instead::Triple,
            }))
    };
    let bear = |id: &str, name: &str, cost: &str| {
        CardDefinition::creature(OracleId::new(id), name, cost, &[], 2, 2)
    };
    let hand = |s: Scenario| {
        s.battlefield(P0, &[FOREST])
            .card_in_hand(P0, bear("test-three", "Three", "{2}{G}"))
            .card_in_hand(P0, bear("test-four", "Four", "{3}{G}"))
            .build()
    };
    let playable = |s: &GameState| -> Vec<ObjectId> {
        let p = queries::playable_cards(s, P0);
        p.cards.iter().map(|c| c.object).collect()
    };
    let s = hand(Scenario::new());
    assert!(playable(&s).is_empty());

    let s = hand(Scenario::new().permanent(P0, tripler()));
    let three = s.find_in_hand_named(P0, "Three").unwrap();
    assert_eq!(playable(&s), vec![three]);
    let paid = queries::auto_payment(&s, &GameAction::cast(P0, three).build()).unwrap();
    let s = apply(&s, paid, &ApplyFlags::NONE).unwrap();
    assert!(s.player(P0).mana_pool.is_empty());

    // The opponent's doesn't count.
    let s = hand(Scenario::new().permanent(P1, tripler()));
    assert!(playable(&s).is_empty());
}

/// Rule 601.2g: a spell or ability that takes many of the player's lands is
/// found payable, however many ways there are to tap fewer, with lands
/// played over many turns.
#[test]
fn automatic_payment_finds_a_way_among_many_lands() {
    let mut lands = vec![DIMIR_GUILDGATE; 2];
    lands.extend([ISLAND; 5]);
    lands.extend([SWAMP; 5]);
    let spell = CardDefinition::creature(OracleId::new("test-big"), "Big", "{5}{B}", &[], 4, 4);
    let ability = Ability::Activated(ActivatedAbility::new(
        vec![Cost::Mana(ManaCost::parse("{6}").unwrap())],
        vec![],
        Effect::gain_life(1),
    ));
    let maker = CardDefinition::creature(OracleId::new("test-maker"), "Maker", "{G}", &[], 1, 1)
        .with_ability(ability);
    let mut s = Scenario::new()
        .battlefield(P0, &lands)
        .permanent(P0, maker)
        .card_in_hand(P0, spell)
        .build();
    for (turn, id) in s.permanents_controlled_by(P0).into_iter().enumerate() {
        s.object_mut(id).unwrap().zone_entered_turn = turn as u32;
    }
    s.turn.number = 30;
    let big = s.find_in_hand_named(P0, "Big").unwrap();
    let playable = queries::playable_cards(&s, P0).cards;
    assert_eq!(playable.iter().map(|c| c.object).collect::<Vec<_>>(), [big]);
    let maker = s
        .permanents()
        .find(|o| &*o.card.name == "Maker")
        .unwrap()
        .id;
    assert!(queries::activation_action(&s, P0, maker, 0).is_some());
}

/// Rules 106.4 / 601.2h: which mana in the pool pays is the player's to
/// decide; where they don't say, what their other cards and abilities need,
/// all of them together, is spent last: mana that could pay for those (rule
/// 106.6) and not mana that only looks like it.
#[test]
fn a_pool_pays_with_what_the_other_cards_do_not_need() {
    let unit = |c: char| match c {
        'B' => ManaUnit::plain(ManaType::Black),
        'R' => ManaUnit::plain(ManaType::Red),
        'G' => ManaUnit::plain(ManaType::Green),
        // Red mana for creature spells only, and red mana that does
        // something when it's spent on one.
        'c' => ManaUnit {
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(CardType::Creature)),
                ..ManaRestriction::default()
            }),
            ..ManaUnit::plain(ManaType::Red)
        },
        'r' => ManaUnit {
            rider: Some(ManaRider::CopySpell {
                spells: ObjectFilter::spell().with_type(CardType::Creature),
            }),
            ..ManaUnit::plain(ManaType::Red)
        },
        _ => unreachable!("{c}"),
    };
    let creature = |name: &str, cost: &str| {
        CardDefinition::creature(OracleId::new(format!("test-{name}")), name, cost, &[], 1, 1)
            .with_keywords(&[Keyword::Flash])
    };
    let instant = |name: &str, cost: &str| {
        CardDefinition::instant(OracleId::new(format!("test-{name}")), name, cost)
    };
    #[derive(Clone, Copy, Debug)]
    enum Other {
        Creature(&'static str),
        Instant(&'static str),
        Flashback(&'static str),
        Equip(&'static str),
    }
    use Other::*;
    let cases: Vec<(&str, &str, Vec<Other>)> = vec![
        // All the others together, not the most any one needs.
        ("BBR", "{1}", vec![Instant("{B}"), Creature("{B}")]),
        ("RGB", "{1}", vec![Instant("{R}"), Instant("{B}")]),
        ("RB", "{1}", vec![Flashback("{R}")]),
        ("BR", "{1}", vec![Equip("{B}")]),
        // A hybrid symbol of the other card's, and of the one paid for.
        ("RB", "{1}", vec![Instant("{R/G}")]),
        ("BR", "{B/R}", vec![Instant("{B}")]),
        ("RB", "{B/R}", vec![Instant("{R}")]),
        // Mana that may be spent on creatures only, and mana that does
        // something for them.
        ("cG", "{1}", vec![Creature("{R}")]),
        ("rG", "{1}", vec![Creature("{R}")]),
        ("Rc", "{1}", vec![Instant("{R}")]),
        ("cR", "{R}", vec![Instant("{R}")]),
        ("RcG", "{1}", vec![Instant("{R}"), Creature("{R}")]),
        ("GcR", "{1}", vec![Instant("{G}"), Instant("{R}")]),
    ];
    for (pool, cost, others) in cases {
        let mut s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .card_in_hand(P0, creature("First", cost));
        for (i, other) in others.iter().enumerate() {
            let name = format!("Other {i}");
            s = match other {
                Creature(cost) => s.card_in_hand(P0, creature(&name, cost)),
                Instant(cost) => s.card_in_hand(P0, instant(&name, cost)),
                Flashback(cost) => s.card_in_graveyard(
                    P0,
                    instant(&name, "{9}").with_ability(Ability::flashback(cost)),
                ),
                Equip(cost) => s.permanent(
                    P0,
                    CardDefinition::artifact(OracleId::new("test-equipment"), &name, "{1}")
                        .with_subtypes(&["Equipment"])
                        .with_ability(Ability::equip(cost)),
                ),
            };
        }
        let mut s = s.build();
        for c in pool.chars() {
            s.player_mut(P0).mana_pool.add_unit(unit(c));
        }
        let first = s.find_in_hand_named(P0, "First").unwrap();
        s = act(
            &s,
            GameAction::cast(P0, first)
                .payment(Payment::from_pool())
                .build(),
        );
        if others.iter().any(|o| matches!(o, Equip(_))) {
            s = resolve_top(&s);
        }
        for (i, other) in others.iter().enumerate() {
            let name = format!("Other {i}");
            let action = match other {
                Creature(_) | Instant(_) => {
                    let card = s.find_in_hand_named(P0, &name).unwrap();
                    queries::cast_action(&s, card, false, None)
                }
                Flashback(_) => queries::cast_action(&s, s.player(P0).graveyard[0], false, None),
                Equip(_) => {
                    let equipment = s.find_on_battlefield_named(P0, &name).unwrap();
                    queries::activation_action(&s, P0, equipment, 0)
                }
            };
            let action = action.unwrap_or_else(|| panic!("{pool} for {cost}, then {other:?}"));
            s = act(&s, action);
        }
    }
}
