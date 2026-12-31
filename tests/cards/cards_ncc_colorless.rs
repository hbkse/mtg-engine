//! New Capenna Commander, colorless cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn named_on(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name.trim_end_matches(" Token") == name)
        .collect()
}

/// Currency Converter in play, `card` discarded to its {2}, {T} and its
/// first trigger on the way.
fn converter_discards(card: &OracleId) -> GameState {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CURRENCY_CONVERTER])
        .library(P0, std::slice::from_ref(card))
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &CURRENCY_CONVERTER, "Draw a card", vec![]).unwrap());
    assert!(s.find_in_graveyard(P0, card).is_some());
    resolve_top(&s)
}

/// Currency Converter: a land exiled with it becomes a Treasure, a nonland
/// a Rogue; the card goes back to the graveyard.
#[test]
fn currency_converter_pays_for_the_card_it_exiled() {
    for (card, token) in [(FOREST, "Treasure"), (GRIZZLY_BEARS, "Rogue")] {
        let s = option(&converter_discards(&card), P0, 1);
        assert_eq!(exiled_owned_by(&s, P0).len(), 1);
        let s = advance_until(&s, |s| {
            s.turn.number == 3 && s.turn.step == Step::PrecombatMain
        });
        let s =
            resolve_top(&use_ability(&s, P0, &CURRENCY_CONVERTER, "Put a card", vec![]).unwrap());
        assert!(exiled_owned_by(&s, P0).is_empty());
        assert!(s.find_in_graveyard(P0, &card).is_some());
        assert_eq!(named_on(&s, P0, token).len(), 1);
        assert_eq!(s.permanents_controlled_by(P0).len(), 2);
    }
}

/// Currency Converter: declined, the card stays in the graveyard, and with
/// nothing exiled its last ability makes nothing.
#[test]
fn currency_converter_may_leave_the_card() {
    let s = option(&converter_discards(&FOREST), P0, 0);
    assert!(exiled_owned_by(&s, P0).is_empty());
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CURRENCY_CONVERTER])
        .graveyard(P0, &[FOREST])
        .build();
    let s = resolve_top(&use_ability(&s, P0, &CURRENCY_CONVERTER, "Put a card", vec![]).unwrap());
    assert!(s.pending.is_none());
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// False Floor: it enters tapped, creatures enter tapped (everyone's), and
/// it exiles only the untapped ones.
#[test]
fn false_floor_exiles_the_untapped() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FALSE_FLOOR, HILL_GIANT])
        .hand(P0, &[GRIZZLY_BEARS, FALSE_FLOOR])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .build();
    let floor = bf(&s, P0, &FALSE_FLOOR);
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let s = play(&s, P0, &FALSE_FLOOR, vec![]);
    let floors = s.find_all_on_battlefield(P0, &FALSE_FLOOR);
    assert!(
        floors
            .iter()
            .all(|id| s.object(*id).unwrap().tapped == (*id != floor))
    );
    let exile = ability_index(&s, floor, "Exile all untapped");
    let s = resolve_top(&activate(&s, P0, floor, exile, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "it entered tapped"
    );
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
}

/// Gavel of the Righteous: every kind of counter counts; four give double
/// strike, and equipping may take one off instead of {3}.
#[test]
fn gavel_of_the_righteous_counts_and_spends_its_counters() {
    let charge = CounterKind::Named("charge".into());
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &GAVEL_OF_THE_RIGHTEOUS, P0, &GRIZZLY_BEARS)
        .counters(P0, &GAVEL_OF_THE_RIGHTEOUS, charge.clone(), 2)
        .counters(P0, &GAVEL_OF_THE_RIGHTEOUS, CounterKind::shield(), 1)
        .build();
    let gavel = bf(&s, P0, &GAVEL_OF_THE_RIGHTEOUS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert_eq!(pt(&s, bears), (5, 5));
    assert!(!s.has_keyword(bears, Keyword::DoubleStrike));
    let four = resolve_top(&advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    }));
    assert_eq!(pt(&four, bears), (6, 6));
    assert!(four.has_keyword(bears, Keyword::DoubleStrike));
    let abilities = s.characteristics(gavel).unwrap().abilities.clone();
    let is_equip = |a: &Ability| matches!(a, Ability::EquipWith(_));
    let equip = abilities.iter().position(is_equip).unwrap();
    let with = |costs: Vec<AdditionalCost>, base: Payment| Payment {
        additional: costs,
        ..base
    };
    let go = |s: &GameState, p: Payment| activate(s, P0, gavel, equip, vec![obj(giant)], p);
    assert!(queries::can_activate(&s, P0, gavel, equip));
    let pool = Payment::from_pool;
    assert!(
        go(&s, with(vec![AdditionalCost::OneOf(0)], pool())).is_err(),
        "no mana"
    );
    let remove = |kind: &CounterKind| {
        with(
            vec![
                AdditionalCost::OneOf(1),
                AdditionalCost::RemoveCountersOfKind(vec![(gavel, kind.clone(), 1)]),
            ],
            pool(),
        )
    };
    let moved = resolve_top(&go(&s, remove(&CounterKind::shield())).unwrap());
    assert_eq!(pt(&moved, bears), (2, 2));
    assert_eq!(pt(&moved, giant), (5, 5));
    let paid = Scenario::new().mana(P0, ManaType::Red, 3).add_to(&s);
    let paid = resolve_top(&go(&paid, with(vec![AdditionalCost::OneOf(0)], pool())).unwrap());
    assert_eq!(pt(&paid, giant), (6, 6));
    // With no counters, only the mana will do.
    let bare = Scenario::new()
        .battlefield(P0, &[GAVEL_OF_THE_RIGHTEOUS, HILL_GIANT])
        .build();
    let g = bf(&bare, P0, &GAVEL_OF_THE_RIGHTEOUS);
    let h = bf(&bare, P0, &HILL_GIANT);
    let p = with(
        vec![
            AdditionalCost::OneOf(1),
            AdditionalCost::RemoveCountersOfKind(vec![(g, charge, 1)]),
        ],
        pool(),
    );
    assert!(activate(&bare, P0, g, equip, vec![obj(h)], p).is_err());
}

/// Smuggler's Buggy having hidden `card`, crewed and connecting on a later
/// turn: the trigger's offer is pending.
fn buggy_connects(card: &OracleId) -> GameState {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[SMUGGLERS_BUGGY])
        .library(P0, &[card.clone(), FOREST, FOREST, FOREST, FOREST])
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&play(&s, P0, &SMUGGLERS_BUGGY, vec![]));
    let hidden = find_in_library(&s, P0, card).unwrap();
    let s = choose(&s, P0, vec![hidden]);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let buggy = bf(&s, P0, &SMUGGLERS_BUGGY);
    let crew = ability_index(&s, buggy, "Crew");
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&activate(&s, P0, buggy, crew, vec![], tapping(&[giant])).unwrap());
    let s = hit_unblocked(&s, buggy);
    assert_eq!(s.player(P1).life, 15);
    resolve_top(&s)
}

/// Smuggler's Buggy: casting the exiled card free returns it to hand;
/// declining leaves both where they are, and a land can't be cast.
#[test]
fn smugglers_buggy_casts_the_hidden_card() {
    let s = buggy_connects(&SHIVAN_DRAGON);
    let hidden = exiled_owned_by(&s, P0)[0];
    let no = option(&s, P0, 0);
    assert!(no.find_on_battlefield(P0, &SMUGGLERS_BUGGY).is_some());
    assert_eq!(exiled_owned_by(&no, P0).len(), 1);
    let s = cast_from(&s, P0, hidden, vec![], free()).unwrap();
    assert!(s.find_in_hand(P0, &SMUGGLERS_BUGGY).is_some());
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &SHIVAN_DRAGON).is_some());
    let s = buggy_connects(&MOUNTAIN);
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &SMUGGLERS_BUGGY).is_some());
}

/// Threefold Signal: a three-color spell has replicate {3} (a permanent
/// spell's copy is a token); two-color and one-color spells don't.
#[test]
fn threefold_signal_replicates_three_color_spells() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THREEFOLD_SIGNAL])
        .hand(P0, &[SIEGE_RHINO, HILL_GIANT, RAKDOS_CHARM])
        .build();
    let replicated = |times: u32| Payment {
        additional: vec![AdditionalCost::Replicate { instance: 0, times }],
        ..Payment::from_pool()
    };
    assert!(try_cast(&s, P0, &HILL_GIANT, vec![], replicated(1)).is_err());
    let charm = s.find_in_hand(P0, &RAKDOS_CHARM).unwrap();
    let two_colors = GameAction::cast(P0, charm)
        .mode(Some(2))
        .payment(replicated(1))
        .build();
    assert!(apply(&s, two_colors, &ApplyFlags::NONE).is_err());
    let s = resolve_stack(&cast(&s, P0, &SIEGE_RHINO, vec![], replicated(2)));
    let rhinos = named_on(&s, P0, "Siege Rhino");
    assert_eq!(rhinos.len(), 3);
    let tokens = s.objects_matching(&ObjectFilter::creature().token(true), P0, None);
    assert_eq!(tokens.len(), 2);
    assert_eq!(s.player(P1).life, 11, "each one's enters trigger");
}

/// Rule 702.102c: a fused spell has the colors of both halves, so Beck //
/// Call is exactly three colors and may be replicated.
#[test]
fn threefold_signal_replicates_a_fused_spell() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THREEFOLD_SIGNAL])
        .hand(P0, &[BECK_CALL])
        .unknown_library(P0, 20)
        .build();
    let card = s.find_in_hand(P0, &BECK_CALL).unwrap();
    let replicated = Payment {
        additional: vec![AdditionalCost::Replicate {
            instance: 0,
            times: 1,
        }],
        ..Payment::from_pool()
    };
    let mut s = act(
        &s,
        GameAction::cast(P0, card)
            .fused()
            .payment(replicated)
            .build(),
    );
    while !s.stack.is_empty() || s.pending.is_some() {
        s = if s.pending.is_some() {
            option(&s, P0, 1)
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!(named_on(&s, P0, "Bird").len(), 8);
    // The copy's birds find one Beck, the original's two.
    assert_eq!(s.player(P0).hand.len(), 12);
}

/// Threefold Signal: scry 3 as it enters.
#[test]
fn threefold_signal_scries() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THREEFOLD_SIGNAL])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
        .build();
    let s = resolve_top(&play(&s, P0, &THREEFOLD_SIGNAL, vec![]));
    let bottom: Vec<ObjectId> = s.player(P0).library.iter().take(3).copied().collect();
    let s = choose(&s, P0, bottom);
    assert_eq!(
        find_in_library(&s, P0, &MOUNTAIN),
        s.player(P0).library.first().copied()
    );
}

/// Weathered Sentinels: it attacks a player who attacked you on their last
/// turn, +3/+3 and indestructible.
#[test]
fn weathered_sentinels_strike_back() {
    for provoked in [true, false] {
        let s = Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[WEATHERED_SENTINELS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let sentinels = bf(&s, P0, &WEATHERED_SENTINELS);
        let bears = [bf(&s, P1, &GRIZZLY_BEARS)];
        let s = attack(&s, P1, if provoked { &bears } else { &[] }, P0);
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
        });
        let s = to_declare_attackers(&s);
        let attacked = try_declare_attack(&s, P0, &[sentinels], P1);
        assert_eq!(attacked.is_ok(), provoked);
        if let Ok(s) = attacked {
            let s = resolve_top(&s);
            assert_eq!(pt(&s, sentinels), (5, 8));
            assert!(s.has_keyword(sentinels, Keyword::Indestructible));
        }
    }
}
