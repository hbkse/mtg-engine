//! Modern Horizons (mh1): the colorless cards and the lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

const COLORS: [ManaType; 5] = [
    ManaType::White,
    ManaType::Blue,
    ManaType::Black,
    ManaType::Red,
    ManaType::Green,
];

/// The indices of the permanent's mana abilities.
fn mana_abilities(s: &GameState, id: ObjectId) -> Vec<usize> {
    let list = s.abilities_of(id);
    (0..list.len())
        .filter(|i| list[*i].is_mana_ability())
        .collect()
}

fn pool(s: &GameState, kind: ManaType) -> u32 {
    s.player(P0).mana_pool.get(kind)
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Morophon on the battlefield with `kind` chosen, `cards` in hand and `mana`
/// floating.
fn morophon(kind: &str, cards: &[OracleId], mana: &[(ManaType, u32)]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[MOROPHON_THE_BOUNDLESS])
        .hand(P0, cards)
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let s = name(&play(&s, P0, &MOROPHON_THE_BOUNDLESS, vec![]), P0, kind);
    let mut more = Scenario::new();
    for (kind, n) in mana {
        more = more.mana(P0, *kind, *n);
    }
    more.add_to(&s)
}

/// Morophon: one mana of each color less, never generic mana; only spells of
/// the chosen type.
#[test]
fn morophon_takes_one_of_each_color_off_the_chosen_type() {
    // {W}{U}{B}{R}{G} for nothing.
    let s = morophon("Sliver", &[THE_FIRST_SLIVER], &[]);
    assert!(try_cast(&s, P0, &THE_FIRST_SLIVER, vec![], Payment::default()).is_ok());
    let s = morophon("Goblin", &[THE_FIRST_SLIVER], &[]);
    assert!(try_cast(&s, P0, &THE_FIRST_SLIVER, vec![], Payment::default()).is_err());

    // {1}{G}: the {1} is still paid.
    let bears = |mana: &[(ManaType, u32)]| {
        let s = morophon("Bear", &[GRIZZLY_BEARS], mana);
        try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool())
    };
    assert!(bears(&[]).is_err());
    assert!(bears(&[(ManaType::Colorless, 1)]).is_ok());

    // {R}{R} in one cost: only one of them ({1}{R}{R} Goblin Chieftain).
    let goblin = |mana: &[(ManaType, u32)]| {
        let s = morophon("Goblin", &[GOBLIN_CHIEFTAIN], mana);
        try_cast(&s, P0, &GOBLIN_CHIEFTAIN, vec![], Payment::from_pool())
    };
    assert!(goblin(&[(ManaType::Colorless, 2)]).is_err());
    assert!(goblin(&[(ManaType::Colorless, 1), (ManaType::Red, 1)]).is_ok());
}

/// Morophon: other creatures you control of the chosen type get +1/+1; it's
/// every creature type itself but isn't "other".
#[test]
fn morophon_pumps_the_others() {
    let s = Scenario::new()
        .hand(P0, &[MOROPHON_THE_BOUNDLESS])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, UNIVERSAL_AUTOMATON])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let s = name(&play(&s, P0, &MOROPHON_THE_BOUNDLESS, vec![]), P0, "Bear");
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &UNIVERSAL_AUTOMATON)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &HILL_GIANT)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &MOROPHON_THE_BOUNDLESS)), (6, 6));
    assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
}

/// Amorphous Axe: +3/+0 and every creature type.
#[test]
fn amorphous_axe_gives_power_and_every_type() {
    let s = Scenario::new()
        .battlefield(P0, &[AMORPHOUS_AXE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = use_ability(&s, P0, &AMORPHOUS_AXE, "Equip", vec![Target::Object(bears)]).unwrap();
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bears), (5, 2));
    let c = s.characteristics(bears).unwrap();
    assert!(c.has_subtype("Sliver") && c.has_subtype("Bear"));
}

/// Arcum's Astrolabe and Icehide Golem cost {S}: only mana from a snow
/// source pays.
#[test]
fn snow_costs_take_snow_mana_only() {
    for card in [ARCUMS_ASTROLABE, ICEHIDE_GOLEM] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .battlefield(P0, &[FOREST, SNOW_COVERED_FOREST])
            .library(P0, &[SHOCK])
            .build();
        let forest = bf(&s, P0, &FOREST);
        let snow = bf(&s, P0, &SNOW_COVERED_FOREST);
        assert!(try_cast(&s, P0, &card, vec![], Payment::tap(&[forest])).is_err());
        let s = settle(&cast(&s, P0, &card, vec![], Payment::tap(&[snow])));
        assert!(s.find_on_battlefield(P0, &card).is_some());
        assert_eq!(
            s.find_in_hand(P0, &SHOCK).is_some(),
            card == ARCUMS_ASTROLABE
        );
    }
}

/// Arcum's Astrolabe and Cave of Temptation: {1}, {T}: one mana of any
/// color.
#[test]
fn filters_one_mana_into_any_color() {
    for card in [ARCUMS_ASTROLABE, CAVE_OF_TEMPTATION] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let id = bf(&s, P0, &card);
        let i = *mana_abilities(&s, id).last().unwrap();
        for color in COLORS {
            let t = activate_for_mana(&s, P0, id, i, Payment::from_pool(), color).unwrap();
            assert_eq!((pool(&t, color), pool(&t, ManaType::Colorless)), (1, 0));
            assert!(t.object(id).unwrap().tapped);
        }
        let empty = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let id = bf(&empty, P0, &card);
        assert!(activate_for_mana(&empty, P0, id, i, Payment::default(), COLORS[0]).is_err());
    }
}

/// Birthing Boughs: a 2/2 colorless Shapeshifter with changeling.
#[test]
fn birthing_boughs_makes_a_changeling() {
    let s = Scenario::new()
        .battlefield(P0, &[BIRTHING_BOUGHS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = use_ability(&s, P0, &BIRTHING_BOUGHS, "Create", vec![]).unwrap();
    let s = resolve_top(&s);
    let token = *s.battlefield.last().unwrap();
    assert_eq!(pt(&s, token), (2, 2));
    let c = s.characteristics(token).unwrap();
    assert!(c.colors.is_empty() && c.has_subtype("Sliver") && c.has_subtype("Shapeshifter"));
}

/// Farmstead Gleaner: {Q} needs it tapped, and it stays tapped otherwise.
#[test]
fn farmstead_gleaner_untaps_only_for_its_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[FARMSTEAD_GLEANER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    assert!(use_ability(&s, P0, &FARMSTEAD_GLEANER, "counter", vec![]).is_err());
    let s = Scenario::new()
        .battlefield_tapped(P0, &[FARMSTEAD_GLEANER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let gleaner = bf(&s, P0, &FARMSTEAD_GLEANER);
    let s = use_ability(&s, P0, &FARMSTEAD_GLEANER, "counter", vec![]).unwrap();
    assert!(!s.object(gleaner).unwrap().tapped, "untapped as the cost");
    assert_eq!(pt(&resolve_top(&s), gleaner), (3, 3));

    let s = at_upkeep_of(
        Scenario::new().battlefield_tapped(P0, &[FARMSTEAD_GLEANER, GRIZZLY_BEARS]),
        P0,
    );
    assert!(s.object(bf(&s, P0, &FARMSTEAD_GLEANER)).unwrap().tapped);
    assert!(!s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().tapped);
}

/// Fountain of Ichor: a 3/3 Dinosaur artifact creature until end of turn,
/// which still taps for mana.
#[test]
fn fountain_of_ichor_becomes_a_dinosaur() {
    let s = Scenario::new()
        .battlefield(P0, &[FOUNTAIN_OF_ICHOR])
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P1, 3)
        .build();
    let fountain = bf(&s, P0, &FOUNTAIN_OF_ICHOR);
    let s = use_ability(&s, P0, &FOUNTAIN_OF_ICHOR, "Dinosaur", vec![]).unwrap();
    let s = resolve_top(&s);
    assert_eq!(pt(&s, fountain), (3, 3));
    let c = s.characteristics(fountain).unwrap();
    assert!(c.has_subtype("Dinosaur"));
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    let i = mana_abilities(&s, fountain)[0];
    let t = activate_for_mana(&s, P0, fountain, i, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(pool(&t, ManaType::Red), 1);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let c = s.characteristics(fountain).unwrap();
    assert!(!c.has_type(CardType::Creature) && !c.has_subtype("Dinosaur"));
}

/// Lesser Masticore: a card discarded to cast it, a ping, and persist, which
/// asks for no discard.
#[test]
fn lesser_masticore_costs_a_card_and_persists() {
    let s = Scenario::new()
        .hand(P0, &[LESSER_MASTICORE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    assert!(
        try_cast(&s, P0, &LESSER_MASTICORE, vec![], Payment::from_pool()).is_err(),
        "nothing to discard"
    );
    let s = Scenario::new()
        .hand(P0, &[LESSER_MASTICORE, FOREST])
        .mana(P0, ManaType::Colorless, 6)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let discard = Payment {
        additional: vec![AdditionalCost::Discard(
            s.find_in_hand(P0, &FOREST).unwrap(),
        )],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &LESSER_MASTICORE, vec![], discard));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let ping = vec![Target::Object(bears)];
    let t = use_ability(&s, P0, &LESSER_MASTICORE, "1 damage", ping).unwrap();
    assert_eq!(resolve_top(&t).object(bears).unwrap().damage, 1);

    // Dies, comes back as a 1/1; dies again, for good.
    let bolt = |s: &GameState| {
        let s = Scenario::new()
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .add_to(s);
        let it = vec![Target::Object(bf(&s, P0, &LESSER_MASTICORE))];
        settle(&play(&s, P0, &LIGHTNING_BOLT, it))
    };
    let s = bolt(&s);
    assert_eq!(pt(&s, bf(&s, P0, &LESSER_MASTICORE)), (1, 1));
    let s = bolt(&s);
    assert!(s.find_in_graveyard(P0, &LESSER_MASTICORE).is_some());
}

/// Mox Tantalite: no mana cost, so it's only suspended, for {0}; the third
/// upkeep casts it.
#[test]
fn mox_tantalite_is_suspended() {
    let s = Scenario::new()
        .hand(P0, &[MOX_TANTALITE])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let mox = s.find_in_hand(P0, &MOX_TANTALITE).unwrap();
    assert!(cast_from(&s, P0, mox, vec![], Payment::default()).is_err());
    let mut s = act(&s, GameAction::suspend(P0, mox).build());
    assert_eq!(s.exile.len(), 1);
    for _ in 0..3 {
        let turn = s.turn.number;
        s = advance_until(&s, |s| {
            s.turn.number > turn
                && s.turn.active_player == P0
                && s.turn.step == Step::Upkeep
                && !s.stack.is_empty()
        });
        s = settle(&s);
    }
    let id = exiled(&s, &MOX_TANTALITE);
    let s = settle(&cast_from(&s, P0, id, vec![], free()).unwrap());
    let mox = bf(&s, P0, &MOX_TANTALITE);
    let i = mana_abilities(&s, mox)[0];
    let s = activate_for_mana(&s, P0, mox, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(pool(&s, ManaType::Blue), 1);
    assert!(s.object(mox).unwrap().tapped, "it isn't sacrificed");
}

/// Scrapyard Recombiner: any artifact, itself included (its counters then
/// move with modular), fetches a Construct card.
#[test]
fn scrapyard_recombiner_finds_a_construct() {
    let s = Scenario::new()
        .battlefield(P0, &[SCRAPYARD_RECOMBINER, BIRTHING_BOUGHS, ICEHIDE_GOLEM])
        .counters(P0, &SCRAPYARD_RECOMBINER, CounterKind::PlusOnePlusOne, 2)
        .library(
            P0,
            &[ICEHIDE_GOLEM, UNIVERSAL_AUTOMATON, ARCBOUND_WORKER, FOREST],
        )
        .build();
    let it = bf(&s, P0, &SCRAPYARD_RECOMBINER);
    let i = ability_index(&s, it, "Construct");
    let boughs = bf(&s, P0, &BIRTHING_BOUGHS);
    let t = resolve_top(&activate(&s, P0, it, i, vec![], sacrificing(boughs)).unwrap());
    let worker = find_in_library(&t, P0, &ARCBOUND_WORKER).unwrap();
    let golem = find_in_library(&t, P0, &ICEHIDE_GOLEM).unwrap();
    let pick = |objects: Vec<ObjectId>| {
        apply(
            &t,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(vec![golem]).is_err(), "a Golem isn't a Construct");
    assert!(
        pick(vec![worker])
            .unwrap()
            .find_in_hand(P0, &ARCBOUND_WORKER)
            .is_some()
    );
    // A changeling card is a Construct card.
    let automaton = find_in_library(&t, P0, &UNIVERSAL_AUTOMATON).unwrap();
    assert!(pick(vec![automaton]).is_ok());

    let golem = bf(&s, P0, &ICEHIDE_GOLEM);
    let s = activate(&s, P0, it, i, vec![], sacrificing(it)).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(golem)]));
    let s = option(&s, P0, 1);
    assert_eq!(pt(&s, golem), (4, 4));
}

/// Sword of Sinew and Steel: one planeswalker, one artifact, both or
/// neither.
#[test]
fn sword_of_sinew_and_steel_destroys_a_planeswalker_and_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SWORD_OF_SINEW_AND_STEEL, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[WRENN_AND_SIX, BIRTHING_BOUGHS, HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (4, 4));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.player(P1).life, 16);
    let walker = Target::Object(bf(&s, P1, &WRENN_AND_SIX));
    let boughs = Target::Object(bf(&s, P1, &BIRTHING_BOUGHS));
    let both = resolve_top(&choose_targets(&s, P0, vec![walker, boughs]));
    assert!(both.find_in_graveyard(P1, &WRENN_AND_SIX).is_some());
    assert!(both.find_in_graveyard(P1, &BIRTHING_BOUGHS).is_some());
    let one = resolve_top(&choose_targets(&s, P0, vec![Target::Unchosen, boughs]));
    assert!(one.find_on_battlefield(P1, &WRENN_AND_SIX).is_some());
    assert!(one.find_in_graveyard(P1, &BIRTHING_BOUGHS).is_some());
}

/// The Swords' protections: neither color can target the equipped creature.
#[test]
fn the_swords_protect_from_their_colors() {
    let cases = [
        (SWORD_OF_SINEW_AND_STEEL, SHOCK, ManaType::Red, true),
        (
            SWORD_OF_SINEW_AND_STEEL,
            SWORDS_TO_PLOWSHARES,
            ManaType::White,
            false,
        ),
        (SWORD_OF_TRUTH_AND_JUSTICE, SHOCK, ManaType::Red, false),
        (
            SWORD_OF_TRUTH_AND_JUSTICE,
            SWORDS_TO_PLOWSHARES,
            ManaType::White,
            true,
        ),
    ];
    for (sword, spell, mana, protected) in cases {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &sword, P0, &GRIZZLY_BEARS)
            .hand(P0, std::slice::from_ref(&spell))
            .mana(P0, mana, 1)
            .build();
        let bears = vec![Target::Object(bf(&s, P0, &GRIZZLY_BEARS))];
        let result = try_cast(&s, P0, &spell, bears, Payment::from_pool());
        assert_eq!(result.is_err(), protected);
    }
}

/// Sword of Truth and Justice: a counter on a creature of yours, then
/// proliferate, which can add to the one just put.
#[test]
fn sword_of_truth_and_justice_counters_then_proliferates() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &SWORD_OF_TRUTH_AND_JUSTICE, P0, &GRIZZLY_BEARS)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = hit_unblocked(&s, bf(&s, P0, &GRIZZLY_BEARS));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![giant]);
    assert_eq!(pt(&s, giant), (4, 4));
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    assert_eq!(pt(&s, giant), (5, 5));
}

/// The Talismans: {C} for free, or either of two colors for 1 damage.
#[test]
fn talismans_deal_damage_for_colored_mana() {
    use ManaType::*;
    let cases = [
        (TALISMAN_OF_CONVICTION, [Red, White]),
        (TALISMAN_OF_CREATIVITY, [Blue, Red]),
        (TALISMAN_OF_CURIOSITY, [Green, Blue]),
        (TALISMAN_OF_HIERARCHY, [White, Black]),
        (TALISMAN_OF_RESILIENCE, [Black, Green]),
    ];
    for (card, colors) in cases {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let id = bf(&s, P0, &card);
        let abilities = mana_abilities(&s, id);
        let t = activate(&s, P0, id, abilities[0], vec![], Payment::default()).unwrap();
        assert_eq!((pool(&t, Colorless), t.player(P0).life), (1, 20));
        for color in COLORS {
            let t = activate_for_mana(&s, P0, id, abilities[1], Payment::default(), color);
            assert_eq!(t.is_ok(), colors.contains(&color), "{card} {color:?}");
            if let Ok(t) = t {
                assert_eq!((pool(&t, color), t.player(P0).life), (1, 19));
            }
        }
    }
}

/// Cave of Temptation: sacrificed for two +1/+1 counters, as a sorcery.
#[test]
fn cave_of_temptation_puts_two_counters() {
    let position = |active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[CAVE_OF_TEMPTATION, GRIZZLY_BEARS])
            .mana(P0, ManaType::Colorless, 4)
            .build()
    };
    let use_it = |s: &GameState| {
        let bears = vec![Target::Object(bf(s, P0, &GRIZZLY_BEARS))];
        use_ability(s, P0, &CAVE_OF_TEMPTATION, "counters", bears)
    };
    let s = resolve_top(&use_it(&position(P0)).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (4, 4));
    assert!(s.find_in_graveyard(P0, &CAVE_OF_TEMPTATION).is_some());
    let s = act(&position(P1), GameAction::pass(P1));
    assert_eq!(s.priority, Some(P0));
    assert!(use_it(&s).is_err(), "only as a sorcery");
}

/// Frostwalk Bastion: a 2/3 Construct artifact creature that's still a snow
/// land; a creature it damages in combat is tapped and held down.
#[test]
fn frostwalk_bastion_animates_and_freezes() {
    let animate = |s: &GameState, payment: Payment| {
        let id = bf(s, P0, &FROSTWALK_BASTION);
        let i = ability_index(s, id, "Construct");
        activate(s, P0, id, i, vec![], payment)
    };
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(
            P0,
            &[FROSTWALK_BASTION, SNOW_COVERED_ISLAND, ISLAND, ISLAND],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let snow = bf(&s, P0, &SNOW_COVERED_ISLAND);
    assert!(animate(&s, Payment::tap(&islands)).is_err(), "no snow mana");
    let s = act(
        &animate(&s, Payment::tap(&[islands[0], snow])).unwrap(),
        GameAction::pass(P0),
    );
    let s = act(&s, GameAction::pass(P1));
    let bastion = bf(&s, P0, &FROSTWALK_BASTION);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bastion), (2, 3));
    let c = s.characteristics(bastion).unwrap();
    assert!(c.has_subtype("Construct") && c.supertypes.contains(&Supertype::Snow));
    for kind in [CardType::Land, CardType::Artifact, CardType::Creature] {
        assert!(c.has_type(kind));
    }
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = to_declare_blockers(&attack(&s, P1, &[bears], P0));
    let s = block(&s, P0, bastion, bears);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 1, "it triggers though the Bears died");
}

/// Frostwalk Bastion: the damaged creature stays tapped through its
/// controller's next untap step.
#[test]
fn frostwalk_bastion_holds_a_survivor_down() {
    let s = Scenario::new()
        .battlefield(P0, &[FROSTWALK_BASTION, SNOW_COVERED_ISLAND, ISLAND])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let lands = [bf(&s, P0, &SNOW_COVERED_ISLAND), bf(&s, P0, &ISLAND)];
    let bastion = bf(&s, P0, &FROSTWALK_BASTION);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, bastion, "Construct");
    let s = activate(&s, P0, bastion, i, vec![], Payment::tap(&lands)).unwrap();
    let s = to_declare_attackers(&resolve_top(&s));
    let s = to_declare_blockers(&attack(&s, P0, &[bastion], P1));
    let s = block(&s, P1, giant, bastion);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = settle(&s);
    assert!(s.object(giant).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(giant).unwrap().tapped);
}

/// Hall of Heliod's Generosity: an enchantment card of yours goes on top.
#[test]
fn hall_of_heliods_generosity_returns_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[HALL_OF_HELIODS_GENEROSITY])
        .graveyard(P0, &[ETCHINGS_OF_THE_CHOSEN, SHOCK])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let get = |card: &OracleId| {
        let it = vec![Target::Object(s.find_in_graveyard(P0, card).unwrap())];
        use_ability(&s, P0, &HALL_OF_HELIODS_GENEROSITY, "enchantment", it)
    };
    assert!(get(&SHOCK).is_err());
    let s = resolve_top(&get(&ETCHINGS_OF_THE_CHOSEN).unwrap());
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Etchings of the Chosen");
}

/// Prismatic Vista: any basic land card, a snow-covered one too, untapped.
#[test]
fn prismatic_vista_finds_a_basic_land() {
    let s = Scenario::new()
        .battlefield(P0, &[PRISMATIC_VISTA])
        .library(P0, &[FROSTWALK_BASTION, SNOW_COVERED_FOREST, SHOCK, ISLAND])
        .build();
    let s = use_ability(&s, P0, &PRISMATIC_VISTA, "Search", vec![]).unwrap();
    assert_eq!(s.player(P0).life, 19);
    let s = resolve_top(&s);
    let pick = |card: &OracleId| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![find_in_library(&s, P0, card).unwrap()],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(&FROSTWALK_BASTION).is_err(), "not basic");
    let s = pick(&SNOW_COVERED_FOREST).unwrap();
    let land = bf(&s, P0, &SNOW_COVERED_FOREST);
    assert!(!s.object(land).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &PRISMATIC_VISTA).is_some());
}

/// The Horizon lands: 1 life for either color; {1} and the land for a card.
#[test]
fn horizon_lands_cost_life_and_draw() {
    use ManaType::*;
    let cases = [
        (NURTURING_PEATLAND, [Black, Green]),
        (SILENT_CLEARING, [White, Black]),
        (SUNBAKED_CANYON, [Red, White]),
        (WATERLOGGED_GROVE, [Green, Blue]),
    ];
    for (card, colors) in cases {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .library(P0, &[SHOCK])
            .mana(P0, Colorless, 1)
            .build();
        let id = bf(&s, P0, &card);
        let abilities = mana_abilities(&s, id);
        for color in COLORS {
            let t = activate_for_mana(&s, P0, id, abilities[0], Payment::default(), color);
            assert_eq!(t.is_ok(), colors.contains(&color), "{card} {color:?}");
            if let Ok(t) = t {
                assert_eq!((pool(&t, color), t.player(P0).life), (1, 19));
            }
        }
        let s = resolve_top(&use_ability(&s, P0, &card, "Draw a card", vec![]).unwrap());
        assert!(s.find_in_hand(P0, &SHOCK).is_some());
        assert!(s.find_in_graveyard(P0, &card).is_some());
    }
}
