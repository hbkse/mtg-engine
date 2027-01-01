//! Client queries about casting (`queries::can_cast`, `cast_info`,
//! `pending_cast`): what they tell the client agrees with what `apply`
//! accepts (rules 601.2, 118.8-118.9, 608.2g).

use crate::common::*;
use crate::queries_common::*;
use mtg_engine::queries::{self, CostChoiceKind};
use mtg_engine::*;

/// Rules 305.1-305.3: "you may play lands and cast spells from among them"
/// (Gix's third ability): `pending_cast` lists the offered lands and which
/// of them can be played now — none once the turn's land play is used.
#[test]
fn pending_cast_says_which_offered_lands_can_be_played_now() {
    use crate::cards::ids::*;
    let gix_exiles = |land_played: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[GIX_YAWGMOTH_PRAETOR])
            .hand(P0, &[SWAMP, ISLAND])
            .library(P1, &[FOREST, GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, 14)
            .build();
        let gix = s.find_on_battlefield(P0, &GIX_YAWGMOTH_PRAETOR).unwrap();
        let index = ability_index(&s, gix, "Discard X cards");
        let swamp = s.find_in_hand(P0, &SWAMP).unwrap();
        let s = if land_played {
            play_land(&s, P0, &ISLAND)
        } else {
            s
        };
        let pay = Payment {
            additional: vec![AdditionalCost::Discard(swamp)],
            ..Payment::from_pool()
        };
        resolve_top(&activate_x(&s, P0, gix, index, vec![Target::Player(P1)], pay, 1).unwrap())
    };
    let s = gix_exiles(false);
    let forest = exiled(&s, &FOREST);
    let pending = queries::pending_cast(&s).expect("a pending cast");
    assert_eq!(pending.lands, vec![forest]);
    assert_eq!(pending.playable_lands, vec![forest]);
    let s = gix_exiles(true);
    let forest = exiled(&s, &FOREST);
    let pending = queries::pending_cast(&s).expect("a pending cast");
    assert_eq!(pending.lands, vec![forest]);
    assert!(pending.playable_lands.is_empty(), "the land play is used");
}

#[test]
fn divided_damage_among_one_or_two_targets_is_castable() {
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Mountain", "Mountain"]))
        .battlefield(P1, &named_all(&["Grizzly Bears"]))
        .hand(P0, &named_all(&["Twin Bolt"]))
        .build();
    assert_castable(&s, "Twin Bolt");
}

#[test]
fn distributed_counters_on_one_creature_is_castable() {
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Forest", "Forest", "Grizzly Bears"]))
        .hand(P0, &named_all(&["Synchronized Charge"]))
        .build();
    assert_castable(&s, "Synchronized Charge");
}

#[test]
fn gift_spells_are_castable_with_or_without_the_gift() {
    let names = [
        "Valley Rally",
        "Into the Flood Maw",
        "Mind Spiral",
        "Consumed by Greed",
        "Sazacap's Brew",
        "Wildfire Howl",
    ];
    let s = Scenario::new()
        .battlefield(
            P0,
            &named_all(&[
                "Mountain",
                "Mountain",
                "Mountain",
                "Island",
                "Island",
                "Island",
                "Island",
                "Island",
                "Swamp",
                "Swamp",
                "Swamp",
                "Grizzly Bears",
            ]),
        )
        .battlefield(P1, &named_all(&["Bear Cub"]))
        .graveyard(P0, &named_all(&["Llanowar Elves"]))
        .hand(P0, &named_all(&names))
        .build();
    for name in names {
        assert_castable(&s, name);
    }
}

#[test]
fn gift_spells_whose_targets_exist_only_with_the_gift_are_castable() {
    // No opponent's creature: Into the Flood Maw's unpromised target is
    // missing, but promised it returns a nonland permanent.
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Island"]))
        .battlefield(P1, &named_all(&["Mind Stone"]))
        .hand(P0, &named_all(&["Into the Flood Maw"]))
        .build();
    assert_castable(&s, "Into the Flood Maw");
}

#[test]
fn a_gift_counterspell_for_a_noncreature_spell_is_castable() {
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Island", "Island", "Mountain"]))
        .hand(P0, &named_all(&["Long River's Pull", "Shock"]))
        .build();
    let shock = in_hand(&s, "Shock");
    let mountain = on_battlefield(&s, "Mountain");
    let s = act(
        &s,
        GameAction::cast(P0, shock)
            .targets(vec![Target::Player(P1)])
            .payment(Payment::tap(&[mountain]))
            .build(),
    );
    assert_eq!(s.priority, Some(P0));
    assert_castable(&s, "Long River's Pull");
}

#[test]
fn a_spell_whose_additional_cost_returns_a_permanent_is_castable() {
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Island", "Island"]))
        .hand(P0, &named_all(&["Fear of Isolation"]))
        .build();
    assert_castable(&s, "Fear of Isolation");
}

#[test]
fn a_spree_spell_with_one_mode_is_castable() {
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Plains"; 5]))
        .graveyard(P0, &named_all(&["Grizzly Bears"]))
        .hand(P0, &named_all(&["One Last Job"]))
        .build();
    assert_castable(&s, "One Last Job");
}

#[test]
fn spells_with_targets_bound_to_each_other_are_castable() {
    let names = ["Trial of Agony", "Run Away Together", "Shifting Grift"];
    let s = Scenario::new()
        .battlefield(
            P0,
            &named_all(&[
                "Mountain",
                "Island",
                "Island",
                "Island",
                "Island",
                // Two of the caster's own creatures listed first: the first
                // legal choice for each target isn't a legal pair.
                "Grizzly Bears",
                "Grizzly Bears",
            ]),
        )
        .battlefield(P1, &named_all(&["Bear Cub", "Llanowar Elves"]))
        .hand(P0, &named_all(&names))
        .build();
    for name in names {
        assert_castable(&s, name);
    }
}

#[test]
fn every_alternative_cost_has_a_route() {
    // `ALTERNATIVE_COSTS` must list every variant (`alternative_route`'s
    // match is exhaustive, the list can't be): read them off the schema.
    let schema: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../schema/engine.schema.json"
    )))
    .expect("schema");
    let variants = schema["$defs"]["AlternativeCost"]["oneOf"]
        .as_array()
        .expect("AlternativeCost's variants");
    assert_eq!(variants.len(), queries::ALTERNATIVE_COSTS.len());
    for v in variants {
        let a: AlternativeCost = serde_json::from_value(v["const"].clone()).expect("a variant");
        assert!(queries::ALTERNATIVE_COSTS.contains(&a), "{a:?} missing");
    }
}

#[test]
fn a_morph_creature_is_offered_and_castable_face_down() {
    // Battering Craghorn costs {2}{R}{R}; three lands pay only the {3} of
    // casting it face down (rule 702.37c).
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Mountain", "Mountain", "Mountain"]))
        .hand(P0, &named_all(&["Battering Craghorn"]))
        .build();
    let craghorn = in_hand(&s, "Battering Craghorn");
    let info = queries::cast_info(&s, craghorn, false).expect("cast info");
    let morph = info
        .keyword_costs
        .iter()
        .find(|k| k.alternative == AlternativeCost::Morph)
        .unwrap_or_else(|| panic!("morph offered: {:?}", info.keyword_costs));
    assert!(morph.costs.is_empty());
    assert!(can(&s, craghorn), "castable face down");
    let action = GameAction::cast(P0, craghorn)
        .payment(Payment {
            alternative: Some(AlternativeCost::Morph),
            ..Payment::default()
        })
        .build();
    let next = auto_paid(&s, action);
    assert!(next.is_ok(), "{next:?}");
}

/// Rules 300.2a / 708.4 / 702.168b: a land card can't be cast, but a land
/// with disguise (Branch of Vitu-Ghazi) can be cast face down, as a 2/2
/// creature spell: `can_cast` agrees with `apply`.
#[test]
fn a_land_with_disguise_is_castable_face_down() {
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Plains", "Plains", "Plains"]))
        .hand(P0, &named_all(&["Branch of Vitu-Ghazi"]))
        .build();
    let branch = in_hand(&s, "Branch of Vitu-Ghazi");
    assert!(can(&s, branch), "castable face down");
    let info = queries::cast_info(&s, branch, false).expect("cast info");
    assert!(
        info.keyword_costs
            .iter()
            .any(|k| k.alternative == AlternativeCost::Disguise),
        "disguise offered: {:?}",
        info.keyword_costs
    );
    let action = GameAction::cast(P0, branch)
        .payment(Payment {
            alternative: Some(AlternativeCost::Disguise),
            ..Payment::default()
        })
        .build();
    let next = auto_paid(&s, action);
    assert!(next.is_ok(), "{next:?}");
}

/// The Treasure token's definition.
fn treasure() -> CardDefinition {
    crate::cards::tokens::token(&crate::cards::token_ids::TREASURE).expect("a Treasure token")
}

#[test]
fn spells_paid_with_several_treasures_are_castable() {
    // Craw Wurm ({4}{G}{G}): the {G}{G} from two of five Treasures (each
    // "any color"), the rest from the lands and the other Treasures.
    let mut scenario = Scenario::new()
        .battlefield(P0, &named_all(&["Mountain", "Island"]))
        .hand(P0, &named_all(&["Craw Wurm"]));
    for _ in 0..5 {
        scenario = scenario.permanent(P0, treasure());
    }
    let s = scenario.build();
    assert_castable(&s, "Craw Wurm");
}

/// Rule 601.2c: a legal choice of exactly twenty targets among forty is found
/// without listing every one there is.
#[test]
fn many_exact_targets_among_many_are_found() {
    use crate::cards::ids::MOUNTAIN;
    let mut s = Scenario::new();
    for _ in 0..40 {
        s = s.permanent(
            P1,
            CardDefinition::creature_token("Goblin", &[], &["Goblin"], 1, 1),
        );
    }
    let s = s.battlefield(P0, &[MOUNTAIN]).build();
    let twenty = [TargetSpec::creature().exactly(Amount::Fixed(20))];
    let source = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let found = queries::first_legal_targets(&s, &twenty, P0, source, None, None);
    assert_eq!(found.map(|targets| targets.len()), Some(20));
}

#[test]
fn spells_with_exactly_n_targets_teamwork_or_two_cost_cards_are_castable() {
    let names = [
        // "Exile two target artifacts" / "two target lands" / "two target
        // cards from your graveyard" (rule 601.2c: exactly two).
        "Dust to Dust",
        "Plow Under",
        "Restock",
        // Teamwork (rules 702.194b-c): one target without it.
        "Cruel Alliance",
        "Too Evil to Stay Dead",
        // Two "exile a creature card from your graveyard" costs: two cards.
        "Skaab Goliath",
    ];
    let s = Scenario::new()
        .battlefield(P0, &every_color_of_mana())
        .battlefield(P1, &named_all(&["Mind Stone", "Sol Ring", "Grizzly Bears"]))
        .hand(P0, &named_all(&names))
        .graveyard(P0, &named_all(&["Grizzly Bears", "Hill Giant"]))
        .build();
    for name in names {
        assert_castable(&s, name);
    }
}

#[test]
fn an_adventure_on_a_land_card_is_castable() {
    // Rule 716.3d: the Adventure of a Town is a sorcery, cast from hand.
    let names = [
        "Ishgard, the Holy See // Faith & Grief",
        "Jidoor, Aristocratic Capital // Overture",
        "Lindblum, Industrial Regency // Mage Siege",
        "Midgar, City of Mako // Reactor Raid",
        "Zanarkand, Ancient Metropolis // Lasting Fayth",
    ];
    let s = Scenario::new()
        .battlefield(P0, &every_color_of_mana())
        .hand(P0, &named_all(&names))
        .library(P1, &named_all(&["Forest", "Forest"]))
        .build();
    for name in names {
        let id = in_hand(&s, name);
        assert!(can(&s, id), "{name}'s Adventure should be castable");
        assert!(queries::can_cast_as_adventure(&s, id));
    }
}

/// Rules 107.3a / 601.2f: with X announced for its targets ("target creature
/// with mana value X"), the ones the spell costs least with are tried, X
/// counted in what it costs.
#[test]
fn a_cast_with_x_takes_the_target_it_costs_least_with() {
    let cheaper = CardDefinition::enchantment(OracleId::new("test-cheaper"), "Cheaper", "{0}")
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().targeting(ObjectFilter::creature().tapped(true)),
            amount: 2,
            per: None,
        }));
    let spell = CardDefinition::instant(OracleId::new("test-spell"), "Spell", "{X}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().mana_value_amount(Amount::X),
        )],
        Effect::gain_life(1),
    );
    let s = Scenario::new()
        .permanent(P0, cheaper)
        .battlefield(P0, &named_all(&["Island"]))
        .battlefield(P1, &named_all(&["Bear Cub"]))
        .battlefield_tapped(P1, &named_all(&["Bear Cub"]))
        .card_in_hand(P0, spell)
        .build();
    let card = s.find_in_hand_named(P0, "Spell").unwrap();
    let cast = queries::cast_action(&s, card, false, None).expect("{U} for the tapped one");
    let after = apply(&s, cast, &ApplyFlags::NONE).unwrap();
    assert_eq!(after.stack.len(), 1);
}

/// Rules 601.2c / 601.2f: "this spell costs {3} less to cast if it targets a
/// tapped creature" counts for any of its targets, for one that may be left
/// unchosen and for each of "any number": with no mana but what it takes
/// then, it's offered, with those targets.
#[test]
fn a_cast_takes_any_targets_it_costs_least_with() {
    let less = |spells: ObjectFilter| {
        CardDefinition::enchantment(OracleId::new("test-less"), "Less", "{0}").with_ability(
            Ability::Static(StaticAbility::CostReduction {
                spells,
                amount: 3,
                per: None,
            }),
        )
    };
    let if_tapped = || less(ObjectFilter::spell().targeting(ObjectFilter::creature().tapped(true)));
    let for_each = || {
        CardDefinition::enchantment(OracleId::new("test-each"), "Each", "{0}").with_ability(
            Ability::Static(StaticAbility::CostReductionBy {
                spells: ObjectFilter::spell(),
                amount: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::creature().among_targets()),
                    what: Aggregate::Count,
                },
            }),
        )
    };
    let yours = || TargetSpec::creature().you_control();
    let theirs = || TargetSpec::object(ObjectFilter::creature().opponent_controls());
    let cases: [(CardDefinition, Vec<TargetSpec>, usize); 4] = [
        (if_tapped(), vec![yours(), theirs()], 2),
        (if_tapped(), vec![theirs().optional()], 1),
        (if_tapped(), vec![yours(), theirs().optional()], 2),
        (for_each(), vec![TargetSpec::creature().any_number()], 3),
    ];
    for (case, (reducer, specs, targeted)) in cases.into_iter().enumerate() {
        let spell = CardDefinition::instant(OracleId::new("test-spell"), "Spell", "{3}{U}")
            .spell(specs, Effect::gain_life(1));
        let s = Scenario::new()
            .permanent(P0, reducer)
            .battlefield(P0, &named_all(&["Island", "Bear Cub"]))
            .battlefield(P1, &named_all(&["Bear Cub"]))
            .battlefield_tapped(P1, &named_all(&["Bear Cub"]))
            .card_in_hand(P0, spell)
            .build();
        let card = s.find_in_hand_named(P0, "Spell").unwrap();
        let cast = queries::cast_action(&s, card, false, None);
        let cast = cast.unwrap_or_else(|| panic!("{{U}} is enough in case {case}"));
        let GameAction::CastSpell { targets, .. } = &cast else {
            panic!("a cast")
        };
        assert_eq!(targets.len(), targeted, "case {case}: {targets:?}");
        let after = apply(&s, cast, &ApplyFlags::NONE).unwrap();
        assert_eq!(after.stack.len(), 1);
    }
}

#[test]
fn a_spell_whose_target_names_x_is_castable() {
    // Spell Blast: "Counter target spell with mana value X." Llanowar
    // Elves on the stack: X = 1.
    let s = Scenario::new()
        .battlefield(P0, &every_color_of_mana())
        .hand(P0, &named_all(&["Spell Blast", "Llanowar Elves"]))
        .build();
    let elves = in_hand(&s, "Llanowar Elves");
    let s = auto_paid(&s, GameAction::cast(P0, elves).build()).expect("cast");
    assert_castable(&s, "Spell Blast");
}

/// Rules 107.3a / 118.9 / 601.2b: an alternative cost names X ("you may exile
/// a green card with mana value X from your hand rather than pay this spell's
/// mana cost"). With no mana it's castable that way alone, and the X found is
/// the exiled card's mana value.
#[test]
fn a_spell_whose_alternative_cost_names_x_is_castable() {
    let shoal = CardDefinition::instant(OracleId::new("test-shoal"), "Shoal", "{X}{G}{G}")
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![Cost::exile_cards(
                ObjectFilter::card_in_hand()
                    .you_own()
                    .color(Color::Green)
                    .mana_value_amount(Amount::X),
                1,
            )],
            spend_only_mana_from: None,
        })
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        );
    let holding = |card: &str| {
        Scenario::new()
            .hand(P0, &named_all(&[card]))
            .card_in_hand(P0, shoal.clone())
            .build()
    };
    let s = holding("Giant Spider");
    let card = s.find_in_hand_named(P0, "Shoal").unwrap();
    let spider = in_hand(&s, "Giant Spider");
    let found = queries::cast_action(&s, card, false, None).expect("castable");
    assert!(
        matches!(
            &found,
            GameAction::CastSpell { x: 4, payment, .. }
                if payment.alternative == Some(AlternativeCost::Printed)
                    && payment.additional == [AdditionalCost::Exile(spider)]
        ),
        "{found:?}"
    );
    assert!(queries::can_cast(&s, card, false, None));
    // The client is asked for the card to exile, at the X it pays for.
    let info = queries::cast_info(&s, card, false).unwrap();
    let instead = info
        .keyword_costs
        .iter()
        .find(|k| k.alternative == AlternativeCost::Printed)
        .expect("offered");
    assert_eq!(instead.costs.len(), 1);
    assert_eq!(instead.costs[0].candidates, vec![spider]);
    assert_eq!(instead.costs[0].x_values, vec![4]);

    // A card that isn't green pays for no X.
    let s = holding("Hill Giant");
    let card = s.find_in_hand_named(P0, "Shoal").unwrap();
    assert!(!queries::can_cast(&s, card, false, None));
}

#[test]
fn x_damage_divided_among_attackers_is_castable() {
    // Hail of Arrows: "deals X damage divided as you choose among any
    // number of target attacking creatures."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &every_color_of_mana())
        .battlefield(P0, &named_all(&["Grizzly Bears"]))
        .hand(P0, &named_all(&["Hail of Arrows"]))
        .build();
    let bears = on_battlefield(&s, "Grizzly Bears");
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: bears,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
    );
    assert_castable(&s, "Hail of Arrows");
}

#[test]
fn a_spell_that_cant_target_untapped_creatures_offers_only_tapped_ones() {
    // Enthralling Hold: "You can't choose an untapped creature as this
    // spell's target as you cast it."
    let s = Scenario::new()
        .battlefield(P0, &every_color_of_mana())
        .battlefield(P1, &named_all(&["Grizzly Bears"]))
        .battlefield_tapped(P1, &named_all(&["Hill Giant"]))
        .hand(P0, &named_all(&["Enthralling Hold"]))
        .build();
    let hold = in_hand(&s, "Enthralling Hold");
    let giant = s.find_on_battlefield(P1, &named("Hill Giant")).unwrap();
    let targets =
        queries::target_options(&s, P0, &queries::TargetQuery::spell(hold)).expect("targets");
    assert_eq!(targets[0].legal, vec![Target::Object(giant)]);
    assert_castable(&s, "Enthralling Hold");
}

#[test]
fn a_spell_whose_mode_an_opponent_chooses_is_castable_without_a_mode() {
    // Library of Lat-Nam: "An opponent chooses one —" (rule 700.2e).
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Island"; 5]))
        .hand(P0, &named_all(&["Library of Lat-Nam"]))
        .build();
    let library = in_hand(&s, "Library of Lat-Nam");
    assert!(can(&s, library));
    let info = queries::cast_info(&s, library, false).unwrap();
    assert!(info.modes_chosen_by_opponent);
    assert_eq!(info.modes, 2);
    let cast = auto_paid(&s, GameAction::cast(P0, library).build()).expect("cast");
    assert!(matches!(
        cast.pending,
        Some(Decision::ChooseSpellMode { player: P1, .. })
    ));
    // Not castable without the mana.
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Island"; 4]))
        .hand(P0, &named_all(&["Library of Lat-Nam"]))
        .build();
    assert!(!can(&s, in_hand(&s, "Library of Lat-Nam")));
}

#[test]
fn every_optional_additional_cost_is_listed_with_its_candidates_for_each_type() {
    // Celestial Reunion: "you may choose a creature type and behold two
    // creatures of that type" (rule 118.8b, two optional costs).
    let s = Scenario::new()
        .battlefield(
            P0,
            &named_all(&[
                "Forest",
                "Forest",
                "Grizzly Bears",
                "Bear Cub",
                "Llanowar Elves",
            ]),
        )
        .hand(P0, &named_all(&["Celestial Reunion"]))
        .library(P0, &named_all(&["Grizzly Bears"]))
        .build();
    let reunion = in_hand(&s, "Celestial Reunion");
    let bears = on_battlefield(&s, "Grizzly Bears");
    let cub = on_battlefield(&s, "Bear Cub");
    let elves = on_battlefield(&s, "Llanowar Elves");
    let info = queries::cast_info(&s, reunion, false).unwrap();
    let costs = info.optional_cost.expect("an optional cost").costs;
    let kinds: Vec<CostChoiceKind> = costs.iter().map(|c| c.kind).collect();
    assert_eq!(
        kinds,
        vec![CostChoiceKind::CreatureType, CostChoiceKind::Behold]
    );
    let by_type = &costs[1].by_creature_type;
    let mut bear_ids = by_type["Bear"].clone();
    bear_ids.sort();
    let mut expected = vec![bears, cub];
    expected.sort();
    assert_eq!(bear_ids, expected);
    assert_eq!(by_type["Elf"], vec![elves]);
    // Paid with the type and two of its creatures.
    let pay = |t: &str, beheld: Vec<ObjectId>| {
        let mut additional = vec![
            AdditionalCost::OptionalCost,
            AdditionalCost::CreatureType(t.into()),
        ];
        additional.extend(beheld.into_iter().map(AdditionalCost::Behold));
        let action = GameAction::cast(P0, reunion)
            .x(1)
            .payment(Payment {
                additional,
                ..Payment::default()
            })
            .build();
        auto_paid(&s, action)
    };
    assert!(pay("Bear", vec![bears, cub]).is_ok());
    assert!(pay("Elf", vec![bears, cub]).is_err());
}

/// "Exile cards from the top until a nonland card. You may cast that card
/// by discarding a card rather than paying its mana cost" (The Infamous
/// Cruelclaw's trigger, as a sorcery).
fn cruel_exile() -> CardDefinition {
    use mtg_engine::effect::{ExileUntil, OfferedCost};
    let that_card = ObjectFilter::card_in_exile()
        .among(Objects::named("exiled"))
        .not_type(CardType::Land);
    CardDefinition::sorcery(OracleId::new("test-cruel-exile"), "Test Cruel Exile", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ExileFromTopUntil {
                player: PlayerRef::Controller,
                until: ExileUntil::Matching(
                    ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                ),
                with_source: false,
            }
            .named("exiled"),
            Effect::CastIfAble {
                less: 0,
                what: Objects::Matching(that_card),
                player: PlayerRef::Controller,
                free: false,
                optional: true,
                exiled_instead_of_graveyard: false,
                cost: Some(OfferedCost::rather_than_mana_cost(vec![Cost::DiscardCard])),
                any_mana: false,
                transformed: false,
                face_down: false,
                spell_max_mana_value: None,
                spells: None,
            },
        ]),
    )
}

fn exiled_bolt(s: &GameState) -> ObjectId {
    let bolt = named("Lightning Bolt");
    *s.exile
        .iter()
        .find(|id| {
            s.object(**id)
                .is_some_and(|o| o.card.oracle_id.as_ref() == Some(&bolt))
        })
        .expect("the exiled Bolt")
}

#[test]
fn a_card_an_effect_offers_for_a_cost_is_castable_paying_it() {
    let position = |hand: &[&str]| {
        let s = Scenario::new()
            .card_in_hand(P0, cruel_exile())
            .hand(P0, &named_all(hand))
            .library(P0, &named_all(&["Forest", "Lightning Bolt", "Island"]))
            .build();
        let exile = s.find_in_hand_named(P0, "Test Cruel Exile").unwrap();
        resolve_top(&act(&s, GameAction::cast(P0, exile).build()))
    };
    let s = position(&["Savannah Lions"]);
    let lions = in_hand(&s, "Savannah Lions");
    let bolt = exiled_bolt(&s);
    assert!(can(&s, bolt), "castable by discarding the Lions");
    let pending = queries::pending_cast(&s).expect("a pending cast");
    assert_eq!(pending.cards, vec![bolt]);
    assert_eq!(pending.castable, vec![bolt]);
    assert!(!pending.required);
    assert_eq!(pending.alternative, Some(AlternativeCost::Offered));
    assert_eq!(pending.mana, None);
    assert_eq!(pending.costs[0].kind, CostChoiceKind::Discard);
    assert_eq!(pending.costs[0].candidates, vec![lions]);
    let action = GameAction::cast(P0, bolt)
        .targets(vec![Target::Player(P1)])
        .payment(Payment {
            alternative: Some(AlternativeCost::Offered),
            additional: vec![AdditionalCost::Discard(lions)],
            ..Payment::default()
        })
        .build();
    assert!(auto_paid(&s, action).is_ok());
    // Nothing to discard: it can't be cast.
    let s = position(&[]);
    let bolt = exiled_bolt(&s);
    assert!(!can(&s, bolt));
    assert!(queries::pending_cast(&s).unwrap().castable.is_empty());
}

#[test]
fn copies_cast_if_able_are_castable_and_must_be_cast() {
    // Spelltwine: "Copy those cards. Cast the copies if able without
    // paying their mana costs" (rules 707.12, 608.2g).
    let s = Scenario::new()
        .battlefield(P0, &named_all(&["Island"; 6]))
        .hand(P0, &named_all(&["Spelltwine"]))
        .graveyard(P0, &named_all(&["Lightning Bolt"]))
        .graveyard(P1, &named_all(&["Lightning Bolt"]))
        .build();
    let twine = in_hand(&s, "Spelltwine");
    let targets = vec![
        Target::Object(s.player(P0).graveyard[0]),
        Target::Object(s.player(P1).graveyard[0]),
    ];
    let s = resolve_top(
        &auto_paid(&s, GameAction::cast(P0, twine).targets(targets).build()).expect("cast"),
    );
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the choice of copy, got {:?}", s.pending);
    };
    let first = candidates[0];
    let s = choose(&s, P0, vec![first]);
    assert!(can(&s, first));
    let pending = queries::pending_cast(&s).expect("a pending cast");
    assert_eq!(pending.cards, vec![first]);
    assert_eq!(pending.castable, vec![first]);
    assert!(pending.required);
    assert_eq!(
        pending.alternative,
        Some(AlternativeCost::WithoutPayingManaCost)
    );
    let action = GameAction::cast(P0, first)
        .targets(vec![Target::Player(P1)])
        .payment(Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        })
        .build();
    assert!(auto_paid(&s, action).is_ok());
    // No pending cast: none.
    let s = Scenario::new().build();
    assert_eq!(queries::pending_cast(&s), None);
}

#[test]
fn a_spell_castable_only_on_an_opponents_turn_after_upkeep_is_castable_then() {
    // Reset: "only during an opponent's turn after their upkeep step".
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &named_all(&["Island", "Island"]))
        .hand(P0, &named_all(&["Reset"]))
        .build();
    let reset = in_hand(&s, "Reset");
    assert!(!can(&s, reset), "P1 has priority");
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.priority, Some(P0));
    let cast = auto_paid(&s, GameAction::cast(P0, reset).build());
    assert!(cast.is_ok(), "{cast:?} at {:?}", s.turn.step);
    assert!(can(&s, reset));
}

#[test]
fn ninjutsu_is_a_hand_ability_returning_an_unblocked_attacker() {
    let s = Scenario::new()
        .hand(P0, &named_all(&["Kaito, Bane of Nightmares"]))
        .build();
    let kaito = in_hand(&s, "Kaito, Bane of Nightmares");
    let index = queries::abilities(&s, kaito, None)
        .iter()
        .find(|a| a.from_hand)
        .map(|a| a.index)
        .expect("ninjutsu listed");
    let info = queries::cast_info(&s, kaito, false).unwrap();
    // Asked about casting alone, it's the same but for those.
    let mut alone = info.clone();
    alone.hand_abilities.clear();
    assert_eq!(queries::cast_info_alone(&s, kaito, false).unwrap(), alone);
    let hand = &info.hand_abilities[0];
    assert_eq!(hand.index, index);
    assert_eq!(hand.costs[0].kind, CostChoiceKind::Return);
    assert_eq!(
        hand.costs[0].description,
        "return an unblocked attacking creature you control to its owner's hand"
    );
    let targets =
        queries::target_options(&s, P0, &queries::TargetQuery::ability(kaito, index)).unwrap();
    assert!(targets.is_empty(), "no targets, not an error");
}

/// Rule 107.4f: a hybrid Phyrexian symbol is offered like a Phyrexian one
/// (`CastInfo.phyrexian`), and a card castable only by paying it with life
/// is castable, with `phyrexian_life` in the cast found.
#[test]
fn a_hybrid_phyrexian_symbol_may_be_paid_with_life() {
    let card = CardDefinition::sorcery(OracleId::new("test-rwp"), "Torn Gift", "{1}{R/W/P}")
        .spell(vec![], Effect::Sequence(vec![]));
    let s = Scenario::new()
        .card_in_hand(P0, card)
        .battlefield(P0, &named_all(&["Forest"]))
        .build();
    let id = s.find_in_hand(P0, &OracleId::new("test-rwp")).unwrap();
    assert_eq!(queries::cast_info(&s, id, false).unwrap().phyrexian, 1);
    let action = queries::cast_action(&s, id, false, None).expect("castable with 2 life");
    let GameAction::CastSpell { payment, .. } = &action else {
        panic!("{action:?}");
    };
    // Trying the cast tells of it too, unpaid for or not.
    let unpaid = GameAction::cast(P0, id).build();
    let (tried, told) = queries::mana_taken(|| apply(&s, unpaid.clone(), &ApplyFlags::default()));
    assert!(tried.is_err());
    let payable = queries::life_payable_symbols(&s, &unpaid);
    assert_eq!(payable.len(), 1);
    assert_eq!(told.life_payable, Some(payable));
    assert_eq!(payment.phyrexian_life, 1);
    let next = apply(&s, action, &ApplyFlags::NONE).unwrap();
    assert_eq!(next.player(P0).life, 18);
}

/// Rules 601.2c / 601.2f: "if that spell doesn't target a creature you
/// control, it costs {8} more to cast this way" (Mavinda): with only the
/// mana for the cheap way, `can_cast` and `playable_cards` still offer the
/// card, with an action that targets the caster's creature, which `apply`
/// accepts.
#[test]
fn a_cast_cheaper_with_some_targets_is_offered_with_those_targets() {
    use crate::cards::ids::*;
    let s = Scenario::new()
        // The opponent's creature first: the first legal target.
        .battlefield(P1, &[BEAR_CUB])
        .battlefield(P0, &[MAVINDA_STUDENTS_ADVOCATE])
        .graveyard(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let mavinda = s
        .find_on_battlefield(P0, &MAVINDA_STUDENTS_ADVOCATE)
        .unwrap();
    let index = ability_index(&s, mavinda, "You may cast target instant");
    let growth = s.player(P0).graveyard[0];
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mavinda,
            index,
            vec![Target::Object(growth)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let action = queries::cast_action(&s, growth, false, None).expect("castable the cheap way");
    let GameAction::CastSpell { targets, .. } = &action else {
        panic!("a cast")
    };
    assert_eq!(targets, &vec![Target::Object(mavinda)]);
    assert!(queries::can_cast(&s, growth, false, None));
    assert!(
        queries::playable_cards(&s, P0)
            .cards
            .iter()
            .any(|c| c.object == growth)
    );
    assert!(apply(&s, action, &ApplyFlags::NONE).is_ok());
}

/// Rules 107.3 / 601.2b: "X can't be 0" on a spell with X only in its mana
/// cost (Mind Grind): X is announced as it's cast, so `can_cast` tries an X
/// the condition allows, as `apply` accepts X = 1 and refuses X = 0.
#[test]
fn can_cast_tries_an_x_a_cast_only_condition_on_x_allows() {
    let grind = CardDefinition::sorcery(OracleId::new("test-x-not-zero"), "Test Grind", "{X}{U}")
        .with_ability(Ability::CastOnly(Condition::AmountAtLeast {
            amount: Amount::X,
            n: 1,
        }))
        .spell(vec![], Effect::draw(1));
    let s = Scenario::new()
        .card_in_hand(P0, grind)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let id = s
        .find_in_hand(P0, &OracleId::new("test-x-not-zero"))
        .unwrap();
    // `apply` agrees: X = 0 is refused, X = 1 accepted.
    let cast = |x| {
        apply(
            &s,
            GameAction::cast(P0, id)
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast(0).is_err());
    assert!(cast(1).is_ok());
    assert!(queries::can_cast(&s, id, false, None));
}

/// Rules 118.9 / 601.3 / 702.119a / 702.109a: `cast_info`'s
/// `keyword_costs` lists only the alternative costs a card may be cast for
/// from where it is now: an emerge or dash card in a graveyard or in exile,
/// with nothing letting it be cast from there, lists none, as `can_cast`
/// and `apply` agree; in hand, both are offered.
#[test]
fn keyword_costs_are_offered_only_where_the_card_may_be_cast() {
    let emerger = CardDefinition::creature(
        OracleId::new("test-emerger"),
        "Emerger",
        "{7}",
        &["Eldrazi"],
        4,
        4,
    )
    .with_ability(Ability::emerge("{6}{B}"));
    let dasher = CardDefinition::creature(
        OracleId::new("test-dasher"),
        "Dasher",
        "{1}{R}",
        &["Goblin"],
        2,
        1,
    )
    .dash("{R}");
    for (card, alternative) in [
        (emerger, AlternativeCost::Emerge),
        (dasher, AlternativeCost::Dash),
    ] {
        let name = card.name.clone();
        let s = Scenario::new()
            .battlefield(P0, &named_all(&["Grizzly Bears", "Swamp", "Mountain"]))
            .card_in_hand(P0, card.clone())
            .card_in_graveyard(P0, card.clone())
            .card_in_exile(P0, card)
            .build();
        let bears = on_battlefield(&s, "Grizzly Bears");
        let in_hand = s.find_in_hand_named(P0, &name).unwrap();
        let info = queries::cast_info(&s, in_hand, false).expect("cast info");
        assert!(
            info.keyword_costs
                .iter()
                .any(|k| k.alternative == alternative),
            "{name} in hand: {:?}",
            info.keyword_costs
        );
        let elsewhere = s
            .player(P0)
            .graveyard
            .iter()
            .chain(&s.exile)
            .copied()
            .filter(|id| s.object(*id).is_some_and(|o| o.card.name == name))
            .collect::<Vec<_>>();
        assert_eq!(elsewhere.len(), 2);
        for id in elsewhere {
            let zone = s.object(id).unwrap().zone;
            if let Ok(info) = queries::cast_info(&s, id, false) {
                assert!(
                    info.keyword_costs.is_empty(),
                    "{name} in {zone:?}: {:?}",
                    info.keyword_costs
                );
            }
            assert!(
                !queries::can_cast(&s, id, false, None),
                "{name} in {zone:?}"
            );
            let mut payment = Payment {
                alternative: Some(alternative),
                ..Payment::default()
            };
            if alternative == AlternativeCost::Emerge {
                payment.additional.push(AdditionalCost::Emerge(bears));
            }
            let refused = apply(
                &s,
                GameAction::cast(P0, id).payment(payment).build(),
                &ApplyFlags::NONE,
            );
            assert!(
                matches!(refused, Err(InvalidAction::WrongZone { .. })),
                "{name} in {zone:?}: {refused:?}"
            );
        }
    }
}

/// Rules 702.103a-b / 118.9: a card with bestow lists its bestow cost among
/// `cast_info`'s `keyword_costs` (in hand, where it may be cast), and the
/// cast a client builds from it (the alternative, a creature to enchant
/// from `target_options` with `bestowed`) is accepted.
#[test]
fn bestow_is_offered_as_a_keyword_cost() {
    let eidolon = CardDefinition::creature(
        OracleId::new("test-eidolon"),
        "Test Eidolon",
        "{W}",
        &["Spirit"],
        1,
        1,
    )
    .also_type(CardType::Enchantment)
    .bestow("{2}{W}")
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1));
    let s = Scenario::new()
        .card_in_hand(P0, eidolon)
        .battlefield(P0, &named_all(&["Grizzly Bears"]))
        .mana(P0, ManaType::White, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Test Eidolon").unwrap();
    let bears = on_battlefield(&s, "Grizzly Bears");
    let info = queries::cast_info(&s, card, false).expect("cast info");
    let bestow = info
        .keyword_costs
        .iter()
        .find(|k| k.alternative == AlternativeCost::Bestow)
        .unwrap_or_else(|| panic!("bestow offered: {:?}", info.keyword_costs));
    assert_eq!(bestow.cost, "{2}{W}");
    let query = queries::TargetQuery {
        source: Some(card),
        bestowed: true,
        ..Default::default()
    };
    let options = queries::target_options(&s, P0, &query).expect("targets");
    assert!(
        options[0].legal.contains(&Target::Object(bears)),
        "{options:?}"
    );
    let cast = GameAction::cast(P0, card)
        .targets(vec![Target::Object(bears)])
        .payment(Payment {
            alternative: Some(AlternativeCost::Bestow),
            ..Payment::from_pool()
        })
        .build();
    assert!(apply(&s, cast, &ApplyFlags::NONE).is_ok());
}

/// Rule 702.96b: overload replaces "target" with "each", so an overloaded
/// spell has no targets: `target_options` with `overloaded` says so, and the
/// cast built from its answer is accepted.
#[test]
fn rule_702_96b_target_options_of_an_overloaded_spell() {
    use crate::cards::ids::*;
    let s = Scenario::new()
        .hand(P0, &[MIZZIUM_MORTARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 6)
        .build();
    let mortars = s.find_in_hand(P0, &MIZZIUM_MORTARS).unwrap();
    let plain = queries::target_options(&s, P0, &queries::TargetQuery::spell(mortars)).unwrap();
    assert_eq!(plain.len(), 1, "{plain:?}");
    let overloaded = queries::TargetQuery::spell(mortars).overloaded(true);
    let options = queries::target_options(&s, P0, &overloaded).unwrap();
    assert!(options.is_empty(), "{options:?}");
    let pay = Payment {
        alternative: Some(AlternativeCost::Overload),
        ..Payment::from_pool()
    };
    let action = GameAction::cast(P0, mortars).payment(pay).build();
    apply(&s, action, &ApplyFlags::NONE).expect("overloaded cast accepted");
}

// ----- Queries agree with `apply` on granted keywords, permissions and
// ----- cost-paying keywords -----------------------------------------------

/// Rules 702.143a / 702.143d / 613.1f: a card granted foretell (Dream
/// Devourer: "each nonland card in your hand without foretell has
/// foretell") may be foretold, and `cast_info` offers it the way `apply`
/// accepts it: `foretell` and its label.
#[test]
fn rule_702_143a_cast_info_offers_a_granted_foretell() {
    use crate::cards::ids::*;
    let s = Scenario::new()
        .battlefield(P0, &[DREAM_DEVOURER, ISLAND, ISLAND])
        .hand(P0, &[FROST_BITE])
        .build();
    let bite = s.find_in_hand(P0, &FROST_BITE).unwrap();
    let foretell = GameAction::Foretell {
        player: P0,
        card: bite,
        payment: Payment::default(),
    };
    auto_paid(&s, foretell).expect("apply foretells it");
    let info = queries::cast_info(&s, bite, false).unwrap();
    assert!(info.foretell.is_some(), "cast_info offers foretelling it");
    assert!(info.labels.foretell.is_some(), "with a label");
}

/// Rules 702.143a / 118.6: a card with no mana cost granted foretell by
/// Dream Devourer ("its foretell cost is equal to its mana cost reduced by
/// {2}") has an unpayable foretell cost, but foretelling it is allowed:
/// `cast_info` offers it, its foretell cost empty, its words saying so.
#[test]
fn rule_118_6_cast_info_offers_foretelling_a_card_with_no_mana_cost() {
    use crate::cards::ids::*;
    let wheel = CardDefinition::sorcery(OracleId::new("test-no-cost"), "Test Wheel", "");
    let s = Scenario::new()
        .battlefield(P0, &[DREAM_DEVOURER, ISLAND, ISLAND])
        .card_in_hand(P0, wheel)
        .build();
    let card = s.find_in_hand_named(P0, "Test Wheel").unwrap();
    let foretell = GameAction::Foretell {
        player: P0,
        card,
        payment: Payment::default(),
    };
    auto_paid(&s, foretell).expect("apply foretells it");
    let info = queries::cast_info(&s, card, false).unwrap();
    assert_eq!(
        info.foretell.as_deref(),
        Some(""),
        "offered, unpayable cost"
    );
    assert!(info.labels.foretell.is_some(), "with a label");
    assert_eq!(
        info.labels.foretell_detail.as_deref(),
        Some("Pay {2} and exile it face down now; it has no foretell cost to cast it for later")
    );
}

/// "`player` may play that card this turn."
fn may_play(s: &mut GameState, player: PlayerId, card: ObjectId) {
    s.play_permissions.push(mtg_engine::state::PlayPermission {
        player,
        card,
        until: mtg_engine::effect::PlayUntil::EndOfTurn,
        granted_on_turn: s.turn.number,
        granted_by: None,
        free: false,
        cast_only: false,
        any_mana: false,
        any_color: false,
        colorless_as_any_color: false,
        extra_generic: 0,
        extra_mana: None,
        extra_generic_unless_targets: None,
        lands_enter_tapped: false,
        permanents_enter_tapped: false,
        exiled_instead_of_graveyard: false,
        life_for_mana_value: false,
        waterbend_for_mana_value: false,
        condition: None,
        group: None,
        group_plays: 1,
        spell_max_mana_value: None,
        library_bottom_instead_of_graveyard: false,
        spells: None,
        source: None,
        generic_reduction: 0,
        one_of_each_type: vec![],
        while_resolving: false,
    });
}

/// Rules 601.3 / 118.9 / 702.176a: a card an effect lets its owner cast
/// from exile (Norin's "you may play that card from exile this turn") may
/// be cast there for its impending cost, and `cast_info` lists it among
/// `keyword_costs` (not only from the hand); `can_cast` finds it.
#[test]
fn rule_118_9_keyword_alternative_costs_are_offered_from_exile_with_a_permission() {
    use crate::cards::ids::*;
    let mut s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .exile(P0, &[OVERLORD_OF_THE_BOILERBILGES])
        .build();
    let overlord = exiled(&s, &OVERLORD_OF_THE_BOILERBILGES);
    may_play(&mut s, P0, overlord);
    let impending = GameAction::cast(P0, overlord)
        .payment(Payment {
            alternative: Some(AlternativeCost::Impending),
            ..Payment::default()
        })
        .build();
    auto_paid(&s, impending).expect("apply casts it for its impending cost");
    let info = queries::cast_info(&s, overlord, false).unwrap();
    let offered = info
        .keyword_costs
        .iter()
        .find(|k| k.alternative == AlternativeCost::Impending)
        .expect("cast_info offers impending from exile");
    assert!(!offered.required, "its mana cost may be paid there too");
    assert!(can(&s, overlord), "can_cast finds the impending cast");
}

/// Rules 702.51a / 601.2h: a spell with convoke that the lands alone can't
/// pay for is castable with creatures tapped for convoke: `can_cast` and
/// `playable_cards` say so, and the cast they give is accepted.
#[test]
fn rule_702_51a_convoke_counts_as_payment_for_can_cast() {
    use crate::cards::ids::*;
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, GRIZZLY_BEARS, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[APPEAL_TO_EIRDU])
        .build();
    let appeal = s.find_in_hand(P0, &APPEAL_TO_EIRDU).unwrap();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let convoked = GameAction::cast(P0, appeal)
        .targets(vec![Target::Object(lions)])
        .payment(Payment {
            additional: vec![AdditionalCost::Convoke(vec![bears[0], bears[1], lions])],
            ..Payment::default()
        })
        .build();
    auto_paid(&s, convoked).expect("apply casts it with convoke");
    let found = queries::cast_action(&s, appeal, false, None).expect("can_cast finds a cast");
    apply(&s, found, &ApplyFlags::NONE).expect("which apply accepts");
    assert!(
        queries::playable_cards(&s, P0)
            .cards
            .iter()
            .any(|c| c.object == appeal),
        "playable_cards lists it"
    );
}

/// Rules 702.66a / 601.2h: delve: cards exiled from the graveyard pay for
/// the generic mana the lands can't.
#[test]
fn rule_702_66a_delve_counts_as_payment_for_can_cast() {
    use crate::cards::ids::*;
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND])
        .graveyard(P0, &[FOREST; 7])
        .hand(P0, &[TREASURE_CRUISE])
        .library(P0, &[FOREST; 4])
        .build();
    let cruise = s.find_in_hand(P0, &TREASURE_CRUISE).unwrap();
    let found = queries::cast_action(&s, cruise, false, None).expect("can_cast finds a cast");
    apply(&s, found, &ApplyFlags::NONE).expect("which apply accepts");
}

/// Rules 702.126a / 601.2h: improvise: untapped artifacts tapped pay for
/// the generic mana the lands can't.
#[test]
fn rule_702_126a_improvise_counts_as_payment_for_can_cast() {
    use crate::cards::ids::*;
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ORNITHOPTER, ORNITHOPTER])
        .hand(P0, &[REFEREE_SQUAD])
        .build();
    let squad = s.find_in_hand(P0, &REFEREE_SQUAD).unwrap();
    let found = queries::cast_action(&s, squad, false, None).expect("can_cast finds a cast");
    apply(&s, found, &ApplyFlags::NONE).expect("which apply accepts");
}

/// Rules 702.51a / 702.126a / 702.66a / 601.2h: a spell with convoke,
/// improvise and delve may pay with all three in one cast. When the lands
/// with any one of them can't pay its cost but all of them together can,
/// `can_cast` says it's castable, and a client naming the first candidates
/// `cast_info` offers for each of the three (as many as the found cast
/// pays with), auto-paid, casts it.
#[test]
fn convoke_improvise_and_delve_pay_together() {
    use crate::cards::ids::*;
    let colossus = CardDefinition::creature(
        OracleId::new("test-every-payer"),
        "Every Payer Colossus",
        "{7}",
        &["Golem"],
        11,
        11,
    )
    .with_keywords(&[Keyword::Convoke, Keyword::Improvise, Keyword::Delve]);
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                FOREST,
                ISLAND,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                CRUCIBLE_OF_WORLDS,
            ],
        )
        .graveyard(P0, &[FOREST, FOREST])
        .card_in_hand(P0, colossus)
        .build();
    let card = s.player(P0).hand[0];
    let found = queries::cast_action(&s, card, false, None).expect("can_cast finds a cast");
    apply(&s, found.clone(), &ApplyFlags::NONE).expect("which apply accepts");
    let GameAction::CastSpell { payment, .. } = &found else {
        panic!("a cast: {found:?}");
    };
    let info = queries::cast_info(&s, card, false).unwrap();
    let named: Vec<AdditionalCost> = payment
        .additional
        .iter()
        .filter_map(|a| {
            let (kind, n, pay): (_, _, fn(Vec<ObjectId>) -> AdditionalCost) = match a {
                AdditionalCost::Convoke(os) => {
                    (CostChoiceKind::Convoke, os.len(), AdditionalCost::Convoke)
                }
                AdditionalCost::Improvise(os) => (
                    CostChoiceKind::Improvise,
                    os.len(),
                    AdditionalCost::Improvise,
                ),
                AdditionalCost::Delve(os) => {
                    (CostChoiceKind::Delve, os.len(), AdditionalCost::Delve)
                }
                _ => return None,
            };
            let choice = info.costs.iter().find(|c| c.kind == kind)?;
            Some(pay(choice.candidates.iter().copied().take(n).collect()))
        })
        .collect();
    assert_eq!(named.len(), 3, "it pays with all three: {found:?}");
    let client = GameAction::cast(P0, card)
        .payment(Payment {
            additional: named,
            ..Payment::default()
        })
        .build();
    auto_paid(&s, client).expect("the client's cast is accepted");
}

/// Rule 602.2b: a permanent taps once, so of two lands alike with a mana
/// ability for each of two colors, one pays each color: `can_cast` finds
/// the cast that taps one for {W} and the other for {U}.
#[test]
fn rule_602_2b_two_lands_alike_pay_two_colors() {
    let land = || {
        CardDefinition::land(OracleId::new("test-two-ability-land"), "Two-Way Land")
            .with_ability(Ability::tap_for_mana(ManaType::White))
            .with_ability(Ability::tap_for_mana(ManaType::Blue))
    };
    let spell = CardDefinition::creature(
        OracleId::new("test-azorius-bear"),
        "Azorius Bear",
        "{W}{U}",
        &["Bear"],
        2,
        2,
    );
    let s = Scenario::new()
        .permanent(P0, land())
        .permanent(P0, land())
        .card_in_hand(P0, spell)
        .build();
    let card = s.player(P0).hand[0];
    let found = queries::cast_action(&s, card, false, None).expect("can_cast finds a cast");
    apply(&s, found, &ApplyFlags::NONE).expect("which apply accepts");
}

/// Rules 702.51a / 602.2b: two creatures alike, green and tapping for
/// {B}: one taps for {B}, the other for convoke pays {G}. Neither both for
/// mana ({B}{B}) nor both for convoke ({G}{G}) pays {G}{B}; `can_cast` finds
/// the cast that mixes them.
#[test]
fn rule_702_51a_creatures_alike_pay_with_mana_and_convoke() {
    let dork = || {
        CardDefinition::creature(
            OracleId::new("test-green-black-dork"),
            "Shadow Elf",
            "{G}",
            &["Elf"],
            1,
            1,
        )
        .with_ability(Ability::tap_for_mana(ManaType::Black))
    };
    let spell = CardDefinition::sorcery(OracleId::new("test-convoke-gb"), "Shadow Rite", "{G}{B}")
        .with_keywords(&[Keyword::Convoke]);
    let s = Scenario::new()
        .permanent(P0, dork())
        .permanent(P0, dork())
        .card_in_hand(P0, spell)
        .build();
    let card = s.player(P0).hand[0];
    let found = queries::cast_action(&s, card, false, None).expect("can_cast finds a cast");
    apply(&s, found, &ApplyFlags::NONE).expect("which apply accepts");
}

/// Rules 702.146a / 118.9: a card with disturb in its owner's graveyard can
/// be cast there (transformed, for its disturb cost): `can_cast` says so,
/// and the cast it gives is accepted.
#[test]
fn rule_702_146a_can_cast_counts_disturb() {
    let id = OracleId::new("test-disturb-squire");
    let squire = CardDefinition::creature(id.clone(), "Test Squire", "{1}{W}", &["Human"], 1, 1)
        .with_ability(Ability::disturb("{2}{W}"))
        .with_back_face(
            CardDefinition::creature(id.clone(), "Test Shade", "", &["Spirit"], 2, 2)
                .with_color_indicator(&[Color::White])
                .with_keywords(&[Keyword::Flying]),
        );
    let s = Scenario::new()
        .card_in_graveyard(P0, squire)
        .mana(P0, ManaType::White, 3)
        .build();
    let card = s.find_in_graveyard(P0, &id).unwrap();
    let found = queries::cast_action(&s, card, false, None).expect("can_cast finds a cast");
    apply(&s, found, &ApplyFlags::NONE).expect("which apply accepts");
}

/// Rule 702.180a: tapping a creature is a choice: with none to tap, a card
/// with harmonize is castable from the graveyard for the whole cost.
#[test]
fn a_harmonize_card_is_castable_without_a_creature_to_tap() {
    use crate::cards::ids::*;
    let card = CardDefinition::sorcery(OracleId::new("test-harmonize"), "Test Harmonize", "{U}")
        .spell(vec![], Effect::draw(1))
        .with_ability(Ability::harmonize("{3}{U}"));
    let with = |islands: usize| {
        let s = Scenario::new()
            .battlefield(P0, &vec![ISLAND; islands])
            .card_in_graveyard(P0, card.clone())
            .build();
        let listed = queries::playable_cards(&s, P0).cards;
        listed.iter().any(|c| c.kind == queries::PlayKind::Spell)
    };
    assert!(with(4));
    assert!(!with(3));
}

/// Rules 601.2b / 601.2f: "you may sacrifice any number of creatures; this
/// spell costs {2} less for each" is castable by sacrificing them.
#[test]
fn a_spell_that_costs_less_for_each_creature_sacrificed_is_castable() {
    use crate::cards::ids::*;
    let card = CardDefinition::creature(OracleId::new("test-big"), "Test Big", "{6}{U}", &[], 7, 6)
        .with_ability(Ability::AdditionalCost(Cost::sacrifice_any_number(
            ObjectFilter::creature().you_control(),
            0,
        )))
        .with_ability(Ability::CostsLessBy(Amount::Scaled(
            Box::new(Amount::Aggregate {
                over: Objects::PaidForCost,
                what: Aggregate::Count,
            }),
            2,
        )));
    let with = |creatures: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
            .battlefield(P0, &vec![GRIZZLY_BEARS; creatures])
            .card_in_hand(P0, card.clone())
            .build();
        let spell = s.find_in_hand_named(P0, "Test Big").unwrap();
        queries::can_cast(&s, spell, false, None)
    };
    assert!(with(2));
    assert!(!with(1));
}

/// Rules 118.3 / 601.2g-h: what's tapped or sacrificed for a cost can't pay
/// mana too, so what makes no mana goes first, and of what does, any that
/// leaves enough.
#[test]
fn additional_costs_leave_the_mana_a_spell_needs() {
    use crate::cards::ids::*;
    let tap_two = Cost::tap_matching(ObjectFilter::permanent().you_control().tapped(false), 2);
    let sacrifice = Cost::SacrificeMatching(
        ObjectFilter::permanent()
            .with(Predicate::Type(vec![
                CardType::Artifact,
                CardType::Creature,
            ]))
            .you_control(),
    );
    let spell = |cost: &Cost| {
        CardDefinition::sorcery(OracleId::new("test-spell"), "Test Spell", "{1}{U}")
            .spell(vec![], Effect::draw(1))
            .with_ability(Ability::AdditionalCost(cost.clone()))
    };
    let with_these = |before: Scenario, cost: &Cost, permanents: &[OracleId]| {
        let s = before
            .battlefield(P0, permanents)
            .card_in_hand(P0, spell(cost))
            .build();
        let id = s.find_in_hand_named(P0, "Test Spell").unwrap();
        queries::can_cast(&s, id, false, None)
    };
    let with = |cost: &Cost, permanents: &[OracleId]| with_these(Scenario::new(), cost, permanents);
    // The creatures, not the lands, which come first.
    let bears = [ISLAND, FOREST, GRIZZLY_BEARS, GRIZZLY_BEARS];
    assert!(with(&tap_two, &bears));
    // Two of the lands, but not the only Island.
    assert!(with(&tap_two, &[ISLAND, FOREST, FOREST, FOREST]));
    assert!(with(&tap_two, &[FOREST, FOREST, FOREST, ISLAND]));
    assert!(!with(&tap_two, &[FOREST, FOREST, FOREST, FOREST]));
    assert!(!with(&tap_two, &[ISLAND, FOREST, FOREST]));
    // The Bears, when the Treasure has to pay.
    let with_treasure = |permanents: &[OracleId]| {
        let treasure = Scenario::new().permanent(P0, treasure());
        with_these(treasure, &sacrifice, permanents)
    };
    assert!(with_treasure(&[ISLAND, GRIZZLY_BEARS]));
    assert!(!with_treasure(&[ISLAND]));

    // So too for an activated ability.
    let machine = CardDefinition::artifact(OracleId::new("test-machine"), "Test Machine", "{1}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{1}{U}").unwrap()), tap_two],
            vec![],
            Effect::draw(1),
        ));
    let can_activate = |lands: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, lands)
            .permanent(P0, machine.clone())
            .build();
        let id = s.find_on_battlefield_named(P0, "Test Machine").unwrap();
        queries::can_activate(&s, P0, id, 0)
    };
    assert!(can_activate(&[ISLAND, FOREST, FOREST]));
    assert!(!can_activate(&[ISLAND, FOREST]));
}

/// Rule 605.3a: mana that pays for a mana ability of another permanent, one
/// that taps nothing, once each turn.
#[test]
fn mana_turned_into_another_color_once_each_turn_pays() {
    use crate::cards::ids::*;
    let mut turning = ActivatedAbility::new(
        vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
        vec![],
        Effect::produce(ManaProduce::Choice {
            options: ManaType::ALL[..5].to_vec(),
            count: 1,
        }),
    );
    turning.mana_ability = true;
    turning.once_per_turn = true;
    let mascot = CardDefinition::creature(
        OracleId::new("test-mascot"),
        "Test Mascot",
        "{2}",
        &[],
        2,
        1,
    )
    .with_ability(Ability::Activated(turning));
    let with = |cost: &str, lands: [OracleId; 3]| {
        let spell = CardDefinition::sorcery(OracleId::new("test-spell"), "Test Spell", cost)
            .spell(vec![], Effect::draw(1));
        let s = Scenario::new()
            .permanent(P0, mascot.clone())
            .battlefield(P0, &lands)
            .card_in_hand(P0, spell)
            .hand(P0, &[SHIVAN_DRAGON])
            .build();
        let id = s.find_in_hand_named(P0, "Test Spell").unwrap();
        queries::can_cast(&s, id, false, None)
    };
    // The Swamp's mana isn't what the ability is paid with, whichever order
    // the lands are in and whatever else is in hand.
    for lands in [[SWAMP, MOUNTAIN, MOUNTAIN], [MOUNTAIN, MOUNTAIN, SWAMP]] {
        assert!(with("{1}{B}{B}", lands.clone()));
        assert!(!with("{B}{B}{B}", lands));
    }
}

/// Rule 605.1b: a trigger on a mana ability that makes no mana isn't one, so
/// Tyvar giving creatures such a trigger leaves the search for a payment
/// knowing what each land makes, and it ends.
#[test]
fn a_payment_is_found_beside_a_given_trigger_on_mana_abilities() {
    use crate::cards::ids::*;
    let spell = CardDefinition::sorcery(OracleId::new("test-spell"), "Test Spell", "{13}")
        .spell(vec![], Effect::draw(1));
    let lands = [PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST];
    let lands = [&lands[..]; 4].concat();
    let s = Scenario::new()
        .battlefield(P0, &[TYVAR_THE_BELLICOSE, GRIZZLY_BEARS])
        .battlefield(P0, &lands)
        .card_in_hand(P0, spell)
        .build();
    let id = s.find_in_hand_named(P0, "Test Spell").unwrap();
    assert!(queries::can_cast(&s, id, false, None));
}

/// Rule 118.3: a payment is found for the lands left when a cost already
/// taps others like them, or takes one of two Treasures.
#[test]
fn what_a_cost_already_takes_is_left_out_of_the_payment() {
    use crate::cards::ids::*;
    let spell = |cost: Cost| {
        CardDefinition::sorcery(OracleId::new("test-spell"), "Test Spell", "{1}{G}")
            .spell(vec![], Effect::draw(1))
            .with_ability(Ability::AdditionalCost(cost))
    };
    let paid = |s: &GameState, additional: Vec<AdditionalCost>| {
        let id = s.find_in_hand_named(P0, "Test Spell").unwrap();
        let payment = Payment {
            additional,
            ..Payment::default()
        };
        let action = GameAction::cast(P0, id).payment(payment).build();
        auto_paid(s, action).is_ok()
    };
    let tap = Cost::tap_matching(ObjectFilter::permanent().you_control().tapped(false), 2);
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .card_in_hand(P0, spell(tap))
        .build();
    let lands = s.battlefield.clone();
    for two in [[0, 1], [1, 2], [2, 3]] {
        let two = two.map(|i| lands[i]).to_vec();
        assert!(paid(&s, vec![AdditionalCost::Tap(two)]));
    }
    let sacrifice = Cost::SacrificeMatching(
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control(),
    );
    let s = Scenario::new()
        .permanent(P0, treasure())
        .permanent(P0, treasure())
        .battlefield(P0, &[FOREST])
        .card_in_hand(P0, spell(sacrifice))
        .build();
    for i in 0..2 {
        let one = AdditionalCost::Sacrifice(s.battlefield[i]);
        assert!(paid(&s, vec![one]));
    }
}

/// Rules 107.3a / 601.2b / 602.2b: "sacrifice X", "tap X", "return X",
/// "discard X" and "exile X": when X has to be more than 0, a card or an ability with such a
/// cost is offered if there are as many as it takes, and paid for with them.
#[test]
fn a_cost_of_x_objects_is_paid_with_the_x_needed() {
    use crate::cards::ids::*;
    let bears = || {
        ObjectFilter::creature()
            .named("Grizzly Bears")
            .you_control()
    };
    let costs = [
        Cost::SacrificeX(bears()),
        Cost::TapXMatching(bears()),
        Cost::ReturnX(bears()),
        Cost::DiscardX,
        Cost::DiscardXMatching(ObjectFilter::card_in_hand().with_type(CardType::Creature)),
        Cost::ExileAnyNumber {
            filter: ObjectFilter::card_in_graveyard().you_control(),
            together: vec![Together::AtLeast(Amount::X), Together::AtMost(Amount::X)],
        },
    ];
    let position = |have: usize| {
        Scenario::new()
            .battlefield(P0, &vec![GRIZZLY_BEARS; have])
            .hand(P0, &vec![GRIZZLY_BEARS; have])
            .graveyard(P0, &vec![GRIZZLY_BEARS; have])
            .battlefield(P1, &[HILL_GIANT])
    };
    // The Hill Giant, the only one to target, has power 3.
    let theirs = || {
        let filter = ObjectFilter::creature().opponent_controls();
        TargetSpec::object(filter.max_power_amount(Amount::X))
    };
    for cost in costs {
        let source = CardDefinition::artifact(OracleId::new("test-machine"), "Test Machine", "{1}")
            .with_ability(Ability::activated(
                vec![cost.clone()],
                vec![theirs()],
                Effect::Destroy(Objects::Target(0)),
            ));
        let activated = |have: usize| {
            let s = position(have).permanent(P0, source.clone()).build();
            let id = s.find_on_battlefield_named(P0, "Test Machine").unwrap();
            let action = queries::activation_action(&s, P0, id, 0)?;
            Some(apply(&s, action, &ApplyFlags::NONE).unwrap())
        };
        assert!(activated(3).is_some(), "{cost:?}");
        assert!(activated(2).is_none(), "{cost:?}");

        let spell = CardDefinition::sorcery(OracleId::new("test-spell"), "Test Spell", "{0}")
            .spell(vec![theirs()], Effect::Destroy(Objects::Target(0)))
            .with_ability(Ability::AdditionalCost(cost.clone()));
        let castable = |have: usize| {
            let s = position(have).card_in_hand(P0, spell.clone()).build();
            let id = s.find_in_hand_named(P0, "Test Spell").unwrap();
            queries::can_cast(&s, id, false, None)
        };
        assert!(castable(3), "{cost:?}");
        assert!(!castable(2), "{cost:?}");
    }
}

/// Rule 118.3: of the artifacts X counts, the one left is one that can still
/// pay the mana.
#[test]
fn sacrificing_x_artifacts_leaves_the_mana_the_ability_needs() {
    use crate::cards::ids::*;
    let artifacts = ObjectFilter::permanent()
        .with_type(CardType::Artifact)
        .you_control();
    let machine = CardDefinition::creature(
        OracleId::new("test-machine"),
        "Test Machine",
        "{1}",
        &[],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Mana(ManaCost::parse("{B}").unwrap()),
                Cost::SacrificeX(artifacts),
            ],
            vec![],
            Effect::draw(1),
        )
        .x_at_least(2),
    );
    let relic = CardDefinition::artifact(OracleId::new("test-relic"), "Test Relic", "{1}");
    let with = |treasures: usize| {
        let mut s = Scenario::new().permanent(P0, machine.clone());
        for _ in 0..treasures {
            s = s.permanent(P0, treasure());
        }
        let s = s
            .permanent(P0, relic.clone())
            .battlefield(P0, &[FOREST])
            .build();
        let id = s.find_on_battlefield_named(P0, "Test Machine").unwrap();
        queries::can_activate(&s, P0, id, 0)
    };
    assert!(with(2));
    assert!(!with(1));
}

/// Rule 602.5b: a mana ability that can be activated once each turn makes
/// its mana once, however many counters are left to pay for more.
#[test]
fn a_mana_ability_used_once_each_turn_is_tried_once() {
    let mut making = ActivatedAbility::new(
        vec![Cost::RemoveCounters {
            counter: CounterKind::Named("charge".into()),
            count: 1,
        }],
        vec![],
        Effect::produce(ManaProduce::Choice {
            options: ManaType::ALL[..5].to_vec(),
            count: 1,
        }),
    );
    making.mana_ability = true;
    making.once_per_turn = true;
    let bloom = CardDefinition::enchantment(OracleId::new("test-bloom"), "Test Bloom", "{G}")
        .with_ability(Ability::Activated(making));
    let spell = CardDefinition::sorcery(OracleId::new("test-spell"), "Test Spell", "{5}{U}")
        .spell(vec![], Effect::draw(1));
    let castable = |treasures: usize| {
        let mut s = Scenario::new()
            .permanent(P0, bloom.clone())
            .card_in_hand(P0, spell.clone());
        for _ in 0..treasures {
            s = s.permanent(P0, treasure());
        }
        let mut s = s.build();
        let source = s.find_on_battlefield_named(P0, "Test Bloom").unwrap();
        let counters = &mut s.object_mut(source).unwrap().counters;
        counters.insert(CounterKind::Named("charge".into()), 9);
        let id = s.find_in_hand_named(P0, "Test Spell").unwrap();
        queries::can_cast(&s, id, false, None)
    };
    // A generous cap: trying it nine times over takes many seconds.
    let started = std::time::Instant::now();
    assert!(castable(5));
    assert!(!castable(4));
    let took = started.elapsed();
    assert!(took < std::time::Duration::from_secs(3), "{took:?}");
}

/// A land with `counters` storage counters and the mana ability "[cost],
/// Remove X storage counters from this land: Add [mana]".
fn storage_land(name: &str, cost: Cost, mana: ManaProduce) -> CardDefinition {
    let mut storing = ActivatedAbility::new(
        vec![
            cost,
            Cost::RemoveXCounters(CounterKind::Named("storage".into())),
        ],
        vec![],
        Effect::produce(mana),
    );
    storing.mana_ability = true;
    CardDefinition::land(OracleId::new("test-storage"), name)
        .with_ability(Ability::Activated(storing))
}

/// Whether P0 can cast a spell for `cost` with `lands` and `storage`, which
/// has as many counters as said; if so, how many are left after a payment
/// found for it.
fn counters_left(
    cost: &str,
    lands: &[OracleId],
    storage: &CardDefinition,
    counters: u32,
) -> Option<u32> {
    let kind = CounterKind::Named("storage".into());
    let spell = CardDefinition::sorcery(OracleId::new("test-spell"), "Test Spell", cost)
        .spell(vec![], Effect::draw(1));
    let mut s = Scenario::new()
        .permanent(P0, storage.clone())
        .battlefield(P0, lands)
        .card_in_hand(P0, spell)
        .build();
    let land = s.find_on_battlefield_named(P0, &storage.name).unwrap();
    let has = &mut s.object_mut(land).unwrap().counters;
    has.insert(kind.clone(), counters);
    let id = s.find_in_hand_named(P0, "Test Spell").unwrap();
    let paid = auto_paid(&s, GameAction::cast(P0, id).build());
    assert_eq!(queries::can_cast(&s, id, false, None), paid.is_ok());
    let s = paid.ok()?;
    Some(s.object(land).unwrap().counter(&kind))
}

/// Rules 107.3a / 605.3a: "{T}, Remove any number of storage counters from
/// this land: Add {U} for each" pays with as many as it takes.
#[test]
fn a_storage_land_pays_with_the_counters_needed() {
    use crate::cards::ids::*;
    let blue = |count: Amount| ManaProduce::ChoiceCounted {
        options: vec![ManaType::Blue],
        count,
    };
    let silos = storage_land("Test Silos", Cost::Tap, blue(Amount::X));
    assert_eq!(counters_left("{1}{U}", &[], &silos, 3), Some(1));
    assert_eq!(counters_left("{2}{U}", &[], &silos, 3), Some(0));
    assert_eq!(counters_left("{3}{U}", &[], &silos, 3), None);
    assert_eq!(counters_left("{3}{U}", &[FOREST], &silos, 3), Some(0));
    assert_eq!(counters_left("{1}{G}", &[FOREST], &silos, 3), Some(2));
    // "Add {U}, then an additional {U} for each".
    let battery = storage_land(
        "Test Battery",
        Cost::Tap,
        blue(Amount::Plus(Box::new(Amount::X), 1)),
    );
    assert_eq!(counters_left("{1}{U}", &[], &battery, 3), Some(2));
    assert_eq!(counters_left("{U}", &[], &battery, 0), Some(0));
    assert_eq!(counters_left("{4}{U}", &[], &battery, 3), None);
}

/// Rules 106.1a / 107.3a: "{1}, Remove X storage counters from this land:
/// Add X mana in any combination of {B} and/or {R}".
#[test]
fn a_storage_land_pays_in_a_combination_of_its_colors() {
    use crate::cards::ids::*;
    let either = vec![ManaType::Black, ManaType::Red];
    let slagheap = storage_land(
        "Test Slagheap",
        Cost::Mana(ManaCost::parse("{1}").unwrap()),
        ManaProduce::any_combination_of(Amount::X, either),
    );
    let left = |cost, lands: &[OracleId], n| counters_left(cost, lands, &slagheap, n);
    assert_eq!(left("{B}{R}", &[FOREST], 3), Some(1));
    assert_eq!(left("{1}{B}{B}{R}", &[FOREST], 4), Some(0));
    assert_eq!(left("{1}{B}{B}{R}", &[FOREST], 3), None);
    assert_eq!(left("{B}{R}", &[], 3), None);
    // Lands that pay by themselves do, whatever else could be tried.
    let seven = [PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST, PLAINS, ISLAND];
    let started = std::time::Instant::now();
    assert_eq!(left("{5}{U}", &seven, 0), Some(0));
    assert_eq!(left("{5}{U}", &seven, 5), Some(5));
    assert_eq!(left("{7}{U}", &seven, 0), None);
    let took = started.elapsed();
    assert!(took < std::time::Duration::from_secs(3), "{took:?}");
}

/// Rule 106.1a: "Add five mana in any combination of colors" pays for a
/// cost of several colors.
#[test]
fn mana_in_any_combination_pays_for_several_colors() {
    use crate::cards::ids::*;
    let mut five = ActivatedAbility::new(
        vec![Cost::Mana(ManaCost::parse("{1}").unwrap()), Cost::Tap],
        vec![],
        Effect::produce(ManaProduce::any_combination(Amount::Fixed(3))),
    );
    five.mana_ability = true;
    let cataracts = CardDefinition::land(OracleId::new("test-land"), "Test Cataracts")
        .with_ability(Ability::Activated(five));
    for (cost, pays) in [
        ("{W}{U}{B}", true),
        ("{G}{G}{R}", true),
        ("{W}{W}{W}", true),
        ("{W}{U}{B}{R}", false),
    ] {
        let spell = CardDefinition::sorcery(OracleId::new("test-spell"), "Test Spell", cost)
            .spell(vec![], Effect::draw(1));
        let s = Scenario::new()
            .permanent(P0, cataracts.clone())
            .battlefield(P0, &[FOREST])
            .card_in_hand(P0, spell)
            .build();
        let id = s.find_in_hand_named(P0, "Test Spell").unwrap();
        assert_eq!(queries::can_cast(&s, id, false, None), pays, "{cost}");
    }
}

/// Rules 605.3a / 602.2b: a mana ability that costs {4} takes four mana made
/// before it, so sets of sources that make less aren't tried with it.
#[test]
fn a_mana_ability_that_costs_mana_pays_once_enough_is_made_for_it() {
    use crate::cards::ids::*;
    let mut four = ActivatedAbility::new(
        vec![Cost::Mana(ManaCost::parse("{4}").unwrap()), Cost::Tap],
        vec![],
        Effect::produce(ManaProduce::any_combination(Amount::Fixed(4))),
    );
    four.mana_ability = true;
    let building = CardDefinition::land(OracleId::new("test-land"), "Test Building")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(Ability::Activated(four));
    let castable = |cost: &str, lands: &[OracleId]| {
        let spell = CardDefinition::sorcery(OracleId::new("test-spell"), "Test Spell", cost)
            .spell(vec![], Effect::draw(1));
        let s = Scenario::new()
            .battlefield(P0, lands)
            .permanent(P0, building.clone())
            .permanent(P0, building.clone())
            .card_in_hand(P0, spell)
            .build();
        let id = s.find_in_hand_named(P0, "Test Spell").unwrap();
        queries::can_cast(&s, id, false, None)
    };
    let started = std::time::Instant::now();
    let five = [PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST];
    assert!(castable("{1}{W}{W}", &five));
    assert!(castable("{W}{W}{U}{U}{B}", &five));
    // One Building's mana, and the other's {C}, and the land left over.
    assert!(!castable("{4}{W}{W}{W}", &five));
    assert!(castable("{W}{W}", &five[..3]));
    assert!(!castable("{W}{W}", &five[..2]));
    let took = started.elapsed();
    assert!(took < std::time::Duration::from_secs(5), "{took:?}");
}

/// Rules 107.14 / 118.3: a mana ability that costs more energy than its
/// player has pays for nothing, and doesn't keep the other sources from
/// being tried.
#[test]
fn a_mana_ability_that_costs_energy_waits_for_the_energy() {
    use crate::cards::ids::*;
    let mut three = ActivatedAbility::new(
        vec![Cost::Tap, Cost::PayEnergy(3)],
        vec![],
        Effect::produce(ManaProduce::any_combination(Amount::Fixed(3))),
    );
    three.mana_ability = true;
    let apparatus = CardDefinition::artifact(OracleId::new("test-rock"), "Test Apparatus", "{3}")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(Ability::Activated(three));
    let storage = storage_land(
        "Test Storage",
        Cost::Mana(ManaCost::parse("{1}").unwrap()),
        ManaProduce::any_combination_of(Amount::X, vec![ManaType::Blue, ManaType::Black]),
    );
    let castable = |cost: &str, energy: u32| {
        let spell = CardDefinition::sorcery(OracleId::new("test-spell"), "Test Spell", cost)
            .spell(vec![], Effect::draw(1));
        let mut s = Scenario::new()
            .battlefield(P0, &[PLAINS, SWAMP, MOUNTAIN, FOREST])
            .permanent(P0, apparatus.clone())
            .permanent(P0, storage.clone())
            .card_in_hand(P0, spell)
            .build();
        s.player_mut(P0).set_energy(energy);
        let land = s.find_on_battlefield_named(P0, "Test Storage").unwrap();
        let has = &mut s.object_mut(land).unwrap().counters;
        has.insert(CounterKind::Named("storage".into()), 1);
        let id = s.find_in_hand_named(P0, "Test Spell").unwrap();
        queries::can_cast(&s, id, false, None)
    };
    // The lands' four mana, {1} of it for the stored {U}, and {C}.
    assert!(castable("{4}{U}", 0));
    assert!(!castable("{4}{U}{U}", 2));
    assert!(castable("{4}{U}{U}", 3));
}

/// Rules 701.67a / 107.3a: "Waterbend {X}: ... X can't be 0" can be paid by
/// tapping artifacts and creatures alone, as many as X.
#[test]
fn waterbend_x_is_paid_by_tapping_alone() {
    use crate::cards::ids::*;
    let bender = CardDefinition::enchantment(OracleId::new("test-bender"), "Test Bender", "{U}")
        .with_ability(
            Ability::activated(vec![Cost::waterbend("{X}")], vec![], Effect::draw(1)).x_at_least(2),
        );
    let usable = |creatures: &[OracleId]| {
        let s = Scenario::new()
            .permanent(P0, bender.clone())
            .battlefield(P0, creatures)
            .build();
        let id = s.find_on_battlefield_named(P0, "Test Bender").unwrap();
        queries::can_activate(&s, P0, id, 0)
    };
    assert!(usable(&[BEAR_CUB, BEAR_CUB]));
    assert!(usable(&[BEAR_CUB, BEAR_CUB, BEAR_CUB]));
    assert!(usable(&[BEAR_CUB, FOREST]));
    assert!(!usable(&[BEAR_CUB]));
}

/// Rules 106.1a / 106.6: colors neither the cost nor another source asks for
/// pay alike, so "two mana in any combination of colors" doesn't make too
/// many ways to try, one of them able to pay only for others here.
#[test]
fn colors_the_cost_does_not_ask_for_are_tried_once() {
    use crate::cards::ids::*;
    let two = |name: &str, costs: Vec<Cost>, restriction| {
        let mut two = ActivatedAbility::new(
            costs,
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::any_combination(Amount::Fixed(2)),
                restriction,
                rider: None,
                persistent: false,
            },
        );
        two.mana_ability = true;
        CardDefinition::artifact(OracleId::new(name), name, "{1}")
            .with_ability(Ability::Activated(two))
    };
    let cost = Cost::Mana(ManaCost::parse("{2}").unwrap());
    let filter = two("Test Filter", vec![cost, Cost::Tap], None);
    let only = mtg_engine::mana::ManaRestriction {
        spells: Some(ObjectFilter::spell().subtype("Elemental")),
        ..Default::default()
    };
    let elemental = two("Test Rock", vec![Cost::Tap], Some(only));
    let lands = [ISLAND, SWAMP, MOUNTAIN, FOREST, PLAINS, ISLAND, SWAMP];
    let castable = |cost: &str| {
        let spell = CardDefinition::sorcery(OracleId::new("test-spell"), "Test Spell", cost)
            .spell(vec![], Effect::draw(1));
        let s = Scenario::new()
            .battlefield(P0, &lands)
            .permanent(P0, elemental.clone())
            .permanent(P0, filter.clone())
            .card_in_hand(P0, spell)
            .build();
        let id = s.find_in_hand_named(P0, "Test Spell").unwrap();
        queries::can_cast(&s, id, false, None)
    };
    assert!(castable("{3}{R}{R}"));
    assert!(castable("{4}{W}{G}{G}"));
    assert!(!castable("{5}{U}{U}{U}"));
}

/// Rules 107.3a / 605.3a: a mana ability whose cost has an X of its own
/// (objects tapped or sacrificed, or mana) pays with the X that's needed.
#[test]
fn a_mana_ability_pays_with_the_x_its_own_cost_needs() {
    use crate::cards::ids::*;
    let source = |costs: Vec<Cost>, mana| {
        let mut ability = ActivatedAbility::new(costs, vec![], Effect::produce(mana));
        ability.mana_ability = true;
        CardDefinition::artifact(OracleId::new("test-source"), "Test Source", "{1}")
            .with_ability(Ability::Activated(ability))
    };
    let one_color = ManaProduce::ChoiceCounted {
        options: vec![ManaType::Blue, ManaType::Red],
        count: Amount::X,
    };
    let bears = || ObjectFilter::creature().you_control();
    let pasture = source(vec![Cost::Tap, Cost::SacrificeX(bears())], one_color);
    let any = || ManaProduce::any_combination(Amount::X);
    let druid = source(vec![Cost::Tap, Cost::TapXMatching(bears())], any());
    let x = Cost::Mana(ManaCost::parse("{X}").unwrap());
    let rockets = source(vec![x, Cost::Tap, Cost::SacrificeThis], any());
    let castable = |cost: &str, source: &CardDefinition, others: &[OracleId]| {
        let spell = CardDefinition::sorcery(OracleId::new("test-spell"), "Test Spell", cost)
            .spell(vec![], Effect::draw(1));
        let s = Scenario::new()
            .permanent(P0, source.clone())
            .battlefield(P0, others)
            .card_in_hand(P0, spell)
            .build();
        let id = s.find_in_hand_named(P0, "Test Spell").unwrap();
        queries::can_cast(&s, id, false, None)
    };
    let three = [BEAR_CUB, BEAR_CUB, BEAR_CUB];
    assert!(castable("{2}{U}", &pasture, &three));
    assert!(!castable("{3}{U}", &pasture, &three));
    assert!(!castable("{U}{R}", &pasture, &three));
    let with_land = [BEAR_CUB, BEAR_CUB, FOREST];
    assert!(castable("{G}{U}{U}", &pasture, &with_land));
    assert!(castable("{W}{U}{B}", &druid, &three));
    assert!(!castable("{W}{U}{B}{R}", &druid, &three));
    let lands = [FOREST, FOREST, FOREST, FOREST];
    assert!(castable("{W}{U}", &rockets, &lands));
    assert!(castable("{G}{W}{U}{B}", &rockets, &lands));
    assert!(!castable("{G}{G}{W}{U}{B}", &rockets, &lands));
}

/// Rules 118.8 / 602.2b: a cost with several options is paid with any that
/// can be: with no mana for the first, the counter of the second.
#[test]
fn an_ability_is_offered_for_any_option_of_its_cost() {
    use crate::cards::ids::*;
    let with_options = |options: Vec<Cost>| {
        CardDefinition::artifact(OracleId::new("test-options"), "Test Options", "{2}").with_ability(
            Ability::activated(vec![Cost::OneOf(options)], vec![], Effect::draw(1)),
        )
    };
    let mana = || Cost::Mana(ManaCost::parse("{3}").unwrap());
    let life = || Cost::PayLife(3);
    let creature = || Cost::SacrificeMatching(ObjectFilter::creature().you_control());
    let offered = |options, others: &[OracleId], life| {
        let s = Scenario::new()
            .permanent(P0, with_options(options))
            .battlefield(P0, others)
            .life(P0, life)
            .build();
        let id = s.find_on_battlefield_named(P0, "Test Options").unwrap();
        let found = queries::activation_action(&s, P0, id, 0);
        found.map(|action| apply(&s, action, &ApplyFlags::NONE).unwrap());
        queries::can_activate(&s, P0, id, 0)
    };
    assert!(offered(vec![mana(), life()], &[], 20));
    assert!(!offered(vec![mana(), life()], &[], 2));
    assert!(offered(vec![mana(), life()], &[FOREST, FOREST, FOREST], 2));
    assert!(offered(vec![life(), mana()], &[FOREST, FOREST, FOREST], 2));
    assert!(offered(vec![mana(), life(), creature()], &[BEAR_CUB], 2));
    assert!(!offered(vec![mana(), life(), creature()], &[FOREST], 2));
}

/// Rule 601.2g: where the player's other cards miss none of them, the lands
/// that pay are of the colors most lands make, so that a land of each is left
/// for what isn't known yet: a card drawn, the spell itself cast again.
#[test]
fn a_payment_leaves_a_land_of_each_color() {
    let (m, w, u) = ("Mountain", "Swamp", "Island");
    for (lands, hand, cost, left) in [
        (vec![m, m, m, w, w], Some("{R}"), "{1}{B}", vec![m, m, w]),
        (vec![m, w, w], None, "{1}", vec![m, w]),
        (vec![w, w, m], None, "{1}", vec![w, m]),
        (vec![u, m, m, w, w], None, "{2}", vec![u, m, w]),
        // A land that makes no color goes first.
        (vec![m, m, "Wastes"], Some("{R}"), "{1}", vec![m, m]),
        // What's in hand comes before what isn't known.
        (vec![m, m, w], Some("{R}{R}"), "{1}", vec![m, m]),
    ] {
        let spell = |name: &str, cost: &str| {
            CardDefinition::instant(OracleId::new(format!("test-{name}")), name, cost)
        };
        let mut s = Scenario::new()
            .battlefield(P0, &named_all(&lands))
            .card_in_hand(P0, spell("First", cost));
        if let Some(cost) = hand {
            s = s.card_in_hand(P0, spell("Other", cost));
        }
        let s = s.build();
        let first = s.find_in_hand_named(P0, "First").unwrap();
        let action = queries::auto_payment(&s, &GameAction::cast(P0, first).build());
        let s = act(&s, action.unwrap());
        let untapped: Vec<&str> = s
            .permanents_controlled_by(P0)
            .iter()
            .filter(|id| !s.object(**id).unwrap().tapped)
            .map(|id| s.object(*id).unwrap().card.name.as_str())
            .collect();
        assert_eq!(untapped, left, "{lands:?} for {cost}, {hand:?} in hand");
    }
}

/// Rule 601.2g: which lands pay is the player's to decide, so of as many the
/// payment found taps those their other cards and abilities can best do
/// without: what they could pay beside the spell, they still can.
#[test]
fn a_payment_leaves_the_mana_the_other_cards_need() {
    // Each letter a land makes is an ability of its own; after a "*", one
    // ability makes any of them. After a "+" it's an artifact. A "!" is an
    // ability of its own for {B} and {T}, a "?" one that makes mana of any
    // color for {1} and {T}.
    let land = |makes: &str| {
        let (artifact, makes) = match makes.strip_prefix('+') {
            Some(makes) => (true, makes),
            None => (false, makes),
        };
        let kind = |c: char| {
            *ManaCost::parse(&format!("{{{c}}}"))
                .unwrap()
                .symbols
                .first()
                .unwrap()
        };
        let kind = |c: char| match kind(c) {
            mana::ManaSymbol::Colored(color) => ManaType::from_color(color),
            _ => ManaType::Colorless,
        };
        let id = OracleId::new(format!("test-source-{artifact}-{makes}"));
        let costs = |mana: &str| vec![Cost::Mana(ManaCost::parse(mana).unwrap()), Cost::Tap];
        let mut others = vec![];
        if makes.contains('!') {
            others.push(Ability::activated(
                costs("{B}"),
                vec![],
                Effect::gain_life(1),
            ));
        }
        if makes.contains('?') {
            let any = ManaProduce::Choice {
                options: Color::ALL.map(ManaType::from_color).to_vec(),
                count: 1,
            };
            others.push(Ability::mana_ability(costs("{1}"), Effect::produce(any)));
        }
        let land = match artifact {
            true => CardDefinition::artifact(id, makes, "{2}"),
            false => CardDefinition::land(id, makes),
        };
        let land = others.into_iter().fold(land, CardDefinition::with_ability);
        let makes = makes.trim_end_matches(['!', '?']);
        match makes.strip_prefix('*') {
            Some(any) => {
                let any: Vec<ManaType> = any.chars().map(kind).collect();
                land.with_ability(Ability::tap_for_mana_of_choice(&any))
            }
            None => makes
                .chars()
                .fold(land, |l, c| l.with_ability(Ability::tap_for_mana(kind(c)))),
        }
    };
    let spell = |name: &str, cost: &str| {
        CardDefinition::instant(OracleId::new(format!("test-{name}")), name, cost)
    };
    // What else there is to pay for: in hand, by flashback, in a graveyard
    // it may be cast from, an ability of a permanent.
    enum Other {
        InHand(&'static str),
        WithFlashback(&'static str),
        InGraveyard(&'static str),
        OnPermanent(&'static str),
    }
    use Other::*;
    let cases: Vec<(&[&str], &str, Vec<Other>)> = vec![
        // The land nothing else needs.
        (&["U", "R"], "{1}", vec![InHand("{U}")]),
        (&["U", "R"], "{1}", vec![WithFlashback("{U}")]),
        (&["U", "R"], "{1}", vec![InGraveyard("{U}")]),
        (&["U", "R"], "{1}", vec![OnPermanent("{U}")]),
        // The land that makes only what's asked for.
        (&["UR", "R"], "{R}", vec![InHand("{U}")]),
        (&["*UR", "R"], "{R}", vec![InHand("{U}")]),
        (&["UR", "U"], "{1}", vec![InHand("{R}")]),
        (&["*WUBRG", "U"], "{U}", vec![InHand("{G}")]),
        // Of a color several lands make, rather than the only one of its.
        (&["R", "U", "U"], "{1}", vec![InHand("{U}"), InHand("{R}")]),
        (
            &["U", "U", "R", "R"],
            "{2}",
            vec![InHand("{U}"), InHand("{R}")],
        ),
        (&["UR", "U", "U"], "{1}", vec![InHand("{U}"), InHand("{R}")]),
        (&["U", "U", "R", "R"], "{1}", vec![InHand("{U}{U}{R}")]),
        (
            &["R", "U", "U", "R"],
            "{1}",
            vec![InHand("{R}{R}"), InHand("{U}")],
        ),
        // Where the spell itself needs what makes several colors.
        (&["UR", "R", "B"], "{1}{U}", vec![InHand("{R}")]),
        (&["BRG", "W", "R", "G"], "{2}{B}", vec![OnPermanent("{R}")]),
        (
            &["*WUBRG", "B", "U", "WB", "G"],
            "{2}{R}",
            vec![InHand("{1}{U}")],
        ),
        (&["U", "*UB", "R", "*BR"], "{1}{B}", vec![InHand("{U}{R}")]),
        // A card in hand rather than a land's own ability, which goes with
        // its mana anyway.
        (&["GW", "BG", "B!", "G"], "{1}{G}{G}", vec![InHand("{W}")]),
        // What turns other mana into the color needed.
        (&["C?", "C", "U", "B"], "{1}", vec![InHand("{1}{G}")]),
        // An artifact rather than the land something needs.
        (&["U", "+C"], "{1}", vec![InHand("{U}")]),
        (&["U", "R", "+C"], "{1}{R}", vec![InHand("{U}")]),
    ];
    for (lands, cost, others) in cases {
        let mut s = lands
            .iter()
            .fold(Scenario::new(), |s, l| s.permanent(P0, land(l)))
            .card_in_hand(P0, spell("First", cost));
        for (i, other) in others.iter().enumerate() {
            let name = format!("Other {i}");
            s = match other {
                InHand(cost) => s.card_in_hand(P0, spell(&name, cost)),
                WithFlashback(cost) => s.card_in_graveyard(
                    P0,
                    spell(&name, "{5}{U}").with_ability(Ability::flashback(cost)),
                ),
                InGraveyard(cost) => s.card_in_graveyard(
                    P0,
                    spell(&name, cost)
                        .with_ability(Ability::may_cast_this_from(FilterZone::Graveyard)),
                ),
                OnPermanent(cost) => s.permanent(
                    P0,
                    CardDefinition::artifact(OracleId::new("test-other"), &name, "{1}")
                        .with_ability(Ability::activated(
                            vec![Cost::Mana(ManaCost::parse(cost).unwrap())],
                            vec![],
                            Effect::gain_life(1),
                        )),
                ),
            };
        }
        let mut s = s.build();
        let first = s.find_in_hand_named(P0, "First").unwrap();
        let action = queries::auto_payment(&s, &GameAction::cast(P0, first).build());
        s = act(&s, action.unwrap());
        for (i, other) in others.iter().enumerate() {
            let name = format!("Other {i}");
            let left = || format!("{lands:?} for {cost}, then {name}");
            let action = match other {
                InHand(_) => {
                    queries::cast_action(&s, s.find_in_hand_named(P0, &name).unwrap(), false, None)
                }
                WithFlashback(_) | InGraveyard(_) => {
                    queries::cast_action(&s, s.player(P0).graveyard[0], false, None)
                }
                OnPermanent(_) => queries::activation_action(
                    &s,
                    P0,
                    s.find_on_battlefield_named(P0, &name).unwrap(),
                    0,
                ),
            };
            s = act(&s, action.unwrap_or_else(|| panic!("{}", left())));
        }
    }
}

/// A payment taps a creature, or sacrifices something, only where the lands
/// and artifacts don't pay: not to keep the mana another card needs.
#[test]
fn a_payment_gives_up_nothing_for_the_other_cards() {
    use crate::cards::ids::*;
    let colorless = || vec![Ability::tap_for_mana(ManaType::Colorless)];
    let creature = CardDefinition::creature(OracleId::new("test-c"), "Maker", "{1}", &[], 1, 1);
    let treasure = Ability::mana_ability(
        vec![Cost::Tap, Cost::SacrificeThis],
        Effect::add_mana(ManaType::Colorless),
    );
    let artifact = CardDefinition::artifact(OracleId::new("test-t"), "Maker", "{1}");
    let makers = [(creature, colorless()), (artifact, vec![treasure])];
    for (maker, abilities) in makers {
        let maker = abilities
            .into_iter()
            .fold(maker, CardDefinition::with_ability);
        let s = Scenario::new()
            .permanent(P0, maker)
            .battlefield(P0, &[ISLAND])
            .card_in_hand(
                P0,
                CardDefinition::instant(OracleId::new("test-a"), "First", "{1}"),
            )
            .card_in_hand(
                P0,
                CardDefinition::instant(OracleId::new("test-b"), "Other", "{U}"),
            )
            .build();
        let first = s.find_in_hand_named(P0, "First").unwrap();
        let paid = queries::auto_payment(&s, &GameAction::cast(P0, first).build()).unwrap();
        let s = act(&s, paid);
        let maker = s.find_on_battlefield_named(P0, "Maker");
        assert!(!s.object(maker.expect("still there")).unwrap().tapped);
    }
}

/// Rules 601.3 / 601.2b / 118.9: another player's card you may cast is
/// described for you, who'd pay for it: a cost your permanent allows, and
/// your creatures to sacrifice.
#[test]
fn rule_601_3_what_casting_another_players_card_asks_is_asked_of_the_caster() {
    use crate::cards::ids::*;
    let costly = CardDefinition::sorcery(OracleId::new("test-costly"), "Costly", "{7}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::creature(),
        )));
    let smile = CardDefinition::enchantment(OracleId::new("test-smile"), "Smile", "{0}")
        .with_ability(Ability::Static(StaticAbility::SpellAlternativeCost {
            spells: ObjectFilter::card_in_exile(),
            cost: ManaCost::parse("{0}").unwrap(),
            once_each_turn: true,
            casters: mtg_engine::ability::Who::You,
            x_is: None,
            other: vec![],
            as_though_flash: false,
        }));
    let mut s = Scenario::new()
        .permanent(P0, smile)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_exile(P1, costly)
        .build();
    let card = exiled_owned_by(&s, P1)[0];
    may_play(&mut s, P0, card);
    let info = queries::cast_info(&s, card, false).unwrap();
    let free = info
        .keyword_costs
        .iter()
        .find(|k| k.alternative == AlternativeCost::Allowed)
        .expect("{0} rather than its mana cost");
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(info.costs[0].candidates, [bears]);
    let cast = GameAction::cast(P0, card)
        .payment(Payment {
            alternative: Some(free.alternative),
            alternative_instance: free.instance,
            additional: vec![AdditionalCost::Sacrifice(bears)],
            ..Payment::default()
        })
        .build();
    assert!(apply(&s, cast, &ApplyFlags::NONE).is_ok());
}
