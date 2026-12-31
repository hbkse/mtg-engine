//! Behaviour tests for the colorless Time Spiral (TSP) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Locket of Yesterdays: Hill Giant {3}{R} with two Hill Giants in the
/// graveyard costs {1}{R}; a Grizzly Bears with none costs its full {1}{G}.
#[test]
fn locket_of_yesterdays_counts_cards_named_like_the_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[LOCKET_OF_YESTERDAYS])
        .hand(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .graveyard(P0, &[HILL_GIANT, HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .build();
    assert!(try_cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_ok());
    let s = Scenario::new()
        .battlefield(P0, &[LOCKET_OF_YESTERDAYS])
        .hand(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[HILL_GIANT, HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
}

/// Sarpadian Empires, Vol. VII: "As this artifact enters, choose white
/// Citizen, blue Camarid, black Thrull, red Goblin, or green Saproling."
/// "{3}, {T}: Create a 1/1 creature token of the chosen color and type."
/// Camarid chosen: a 1/1 blue Camarid.
#[test]
fn sarpadian_empires_makes_the_chosen_token() {
    let s = Scenario::new()
        .hand(P0, &[SARPADIAN_EMPIRES_VOL_VII])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SARPADIAN_EMPIRES_VOL_VII,
        vec![],
        Payment::from_pool(),
    ));
    assert_prompt_readable("Sarpadian Empires", &s);
    let s = name(&s, P0, "Camarid");
    let book = s
        .find_on_battlefield(P0, &SARPADIAN_EMPIRES_VOL_VII)
        .unwrap();
    let s = Scenario::new().mana(P0, ManaType::Colorless, 3).add_to(&s);
    let index = ability_index(&s, book, "{3}, {T}: Create");
    let s = resolve_top(&activate(&s, P0, book, index, vec![], Payment::from_pool()).unwrap());
    let tokens: Vec<_> = s.permanents().filter(|o| o.card.is_token).collect();
    assert_eq!(tokens.len(), 1);
    let token = tokens[0].id;
    let chars = s.characteristics_arc(token).unwrap();
    assert_eq!(chars.subtypes, vec!["Camarid".to_string()]);
    assert_eq!(chars.colors, vec![Color::Blue]);
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(1)));
}

// ----- Time Spiral artifacts: Assembly-Worker to Weatherseed Totem -----

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// The index of the first mana ability the object has now.
fn mana_ability(s: &GameState, id: ObjectId) -> usize {
    let chars = s.characteristics(id).unwrap();
    (0..chars.abilities.len())
        .find(|i| {
            matches!(
                chars.abilities[*i],
                Ability::Activated(ActivatedAbility {
                    mana_ability: true,
                    ..
                })
            )
        })
        .expect("a mana ability")
}

/// Assembly-Worker: "{T}: Target Assembly-Worker creature gets +1/+1 until
/// end of turn" (any Assembly-Worker, not only itself; ruling).
#[test]
fn assembly_worker_pumps_assembly_workers() {
    let s = Scenario::new()
        .battlefield(P0, &[ASSEMBLY_WORKER, ASSEMBLY_WORKER, GRIZZLY_BEARS])
        .build();
    let workers = s.find_all_on_battlefield(P0, &ASSEMBLY_WORKER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, workers[0], "Assembly-Worker creature");
    assert!(
        activate(
            &s,
            P0,
            workers[0],
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            workers[0],
            i,
            vec![Target::Object(workers[1])],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(
        (s.power(workers[1]), s.toughness(workers[1])),
        (Some(3), Some(3))
    );
    assert_eq!(s.power(workers[0]), Some(2));
}

fn gnat_untaps(pay: bool) -> bool {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BRASS_GNAT])
        .battlefield(P0, &[FOREST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && !s.stack.is_empty()
    });
    let gnat = bf(&s, P0, &BRASS_GNAT);
    assert!(
        s.object(gnat).unwrap().tapped,
        "doesn't untap in the untap step"
    );
    let s = resolve_top(&s);
    let forest = bf(&s, P0, &FOREST);
    let s = pay_or_not(&s, pay, forest);
    !s.object(gnat).unwrap().tapped
}

fn pay_or_not(s: &GameState, pay_it: bool, forest: ObjectId) -> GameState {
    if pay_it {
        crate::common::pay(s, P0, Some(Payment::tap(&[forest])))
    } else {
        crate::common::pay(s, P0, None)
    }
}

/// Brass Gnat: flying; doesn't untap during your untap step; at the
/// beginning of your upkeep you may pay {1} to untap it.
#[test]
fn brass_gnat_untaps_only_when_you_pay() {
    assert!(gnat_untaps(true));
    assert!(!gnat_untaps(false));
}

fn candles(top: OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[CANDLES_OF_LENG])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .library(P0, &[top, FOREST])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let candles = bf(&s, P0, &CANDLES_OF_LENG);
    let i = ability_index(&s, candles, "Reveal the top card");
    settle(&activate(&s, P0, candles, i, vec![], Payment::from_pool()).unwrap())
}

/// Candles of Leng: a revealed card with the name of a card in your
/// graveyard goes to the graveyard; otherwise you draw it.
#[test]
fn candles_of_leng_mills_a_duplicate_or_draws() {
    let dup = candles(GRIZZLY_BEARS);
    assert!(dup.player(P0).hand.is_empty());
    assert_eq!(
        dup.player(P0)
            .graveyard
            .iter()
            .filter(|c| dup
                .object(**c)
                .is_some_and(|o| o.card.name == "Grizzly Bears"))
            .count(),
        2
    );
    let new = candles(HILL_GIANT);
    assert_eq!(new.player(P0).hand.len(), 1);
}

/// Chronatog Totem: "{T}: Add {U}"; "{1}{U}: becomes a 1/2 blue Atog
/// artifact creature until end of turn".
#[test]
fn chronatog_totem_becomes_an_atog() {
    let s = Scenario::new()
        .battlefield(P0, &[CHRONATOG_TOTEM])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let totem = bf(&s, P0, &CHRONATOG_TOTEM);
    let i = ability_index(&s, totem, "Atog");
    let s = resolve_top(&activate(&s, P0, totem, i, vec![], Payment::from_pool()).unwrap());
    let chars = s.characteristics(totem).unwrap();
    assert!(chars.types.contains(&CardType::Creature));
    assert!(chars.types.contains(&CardType::Artifact));
    assert!(chars.has_subtype("Atog"));
    assert_eq!((s.power(totem), s.toughness(totem)), (Some(1), Some(2)));
}

/// Chronatog Totem: "{0}: +3/+3 until end of turn. You skip your next turn.
/// Activate only once each turn and only if this permanent is a creature."
#[test]
fn chronatog_totem_pumps_and_skips_your_next_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[CHRONATOG_TOTEM])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let totem = bf(&s, P0, &CHRONATOG_TOTEM);
    let pump = ability_index(&s, totem, "gets +3/+3");
    assert!(
        activate(&s, P0, totem, pump, vec![], Payment::default()).is_err(),
        "not a creature"
    );
    let animate = ability_index(&s, totem, "Atog");
    let s = resolve_top(&activate(&s, P0, totem, animate, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, totem, pump, vec![], Payment::default()).unwrap());
    assert_eq!((s.power(totem), s.toughness(totem)), (Some(4), Some(5)));
    assert!(
        activate(&s, P0, totem, pump, vec![], Payment::default()).is_err(),
        "once each turn"
    );
    // P1's turn 2 happens, then P0's turn is skipped: P1 again.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::End);
    let s = advance_until(&s, |s| s.turn.number > 2 && s.turn.step == Step::Upkeep);
    assert_eq!(s.turn.active_player, P1);
}

/// Clockwork Hydra: enters with four +1/+1 counters; whenever it attacks,
/// remove a counter and it deals 1 damage to any target; "{T}: Put a +1/+1
/// counter on this creature."
#[test]
fn clockwork_hydra_pings_when_it_attacks() {
    let s = Scenario::new()
        .hand(P0, &[CLOCKWORK_HYDRA])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &CLOCKWORK_HYDRA,
        vec![],
        Payment::from_pool(),
    ));
    let hydra = bf(&s, P0, &CLOCKWORK_HYDRA);
    assert_eq!((s.power(hydra), s.toughness(hydra)), (Some(4), Some(4)));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CLOCKWORK_HYDRA])
        .counters(P0, &CLOCKWORK_HYDRA, CounterKind::PlusOnePlusOne, 4)
        .build();
    let hydra = bf(&s, P0, &CLOCKWORK_HYDRA);
    let s = attack(&s, P0, &[hydra], P1);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!((s.power(hydra), s.toughness(hydra)), (Some(3), Some(3)));
}

/// Clockwork Hydra: also when it blocks; and "{T}: Put a +1/+1 counter on
/// this creature."
#[test]
fn clockwork_hydra_pings_when_it_blocks_and_grows() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CLOCKWORK_HYDRA])
        .counters(P0, &CLOCKWORK_HYDRA, CounterKind::PlusOnePlusOne, 4)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let hydra = bf(&s, P0, &CLOCKWORK_HYDRA);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P1, &[bears], P0));
    let s = try_declare_blocks(&s, P0, &[(hydra, bears)]).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.power(hydra), Some(3));
}

/// Foriysian Totem: "{T}: Add {R}"; "{4}{R}: becomes a 4/4 red Giant
/// artifact creature with trample"; as a creature it can block an
/// additional creature.
#[test]
fn foriysian_totem_blocks_two_when_animated() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FORIYSIAN_TOTEM])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let totem = bf(&s, P0, &FORIYSIAN_TOTEM);
    let bears = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let s = attack(&s, P1, &bears, P0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, totem, "4/4 red Giant");
    let s = resolve_top(&activate(&s, P0, totem, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(totem), s.toughness(totem)), (Some(4), Some(4)));
    assert!(s.has_keyword(totem, Keyword::Trample));
    let s = to_declare_blockers(&s);
    let s = try_declare_blocks(&s, P0, &[(totem, bears[0]), (totem, bears[1])]).unwrap();
    assert_eq!(s.object(totem).unwrap().blocking.len(), 2);
}

/// Gauntlet of Power: choose a color; creatures of that color get +1/+1; a
/// basic land tapped for mana of that color gives its controller an extra
/// mana of it, whoever that is.
#[test]
fn gauntlet_of_power_boosts_the_chosen_color() {
    let s = Scenario::new()
        .hand(P0, &[GAUNTLET_OF_POWER])
        .battlefield(P0, &[MOUNTAIN, FOREST, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = settle(&cast(
        &s,
        P0,
        &GAUNTLET_OF_POWER,
        vec![],
        Payment::from_pool(),
    ));
    // Red is the fourth color (WUBRG).
    let s = option(&s, P0, 3);
    let s = settle(&s);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(4), Some(4)));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(s.power(bears), Some(2), "green isn't chosen");
    let mountain = bf(&s, P0, &MOUNTAIN);
    let forest = bf(&s, P0, &FOREST);
    let fi = mana_ability(&s, forest);
    let s = activate(&s, P0, forest, fi, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1, "no extra");
    let mi = mana_ability(&s, mountain);
    let s = activate(&s, P0, mountain, mi, vec![], Payment::default()).unwrap();
    assert_eq!(
        s.player(P0).mana_pool.get(ManaType::Red),
        2,
        "plus one more"
    );
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let theirs = bf(&s, P1, &MOUNTAIN);
    let s = activate(&s, P1, theirs, mi, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P1).mana_pool.get(ManaType::Red), 2, "theirs too");
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 0);
}

/// Hivestone: creatures you control are Slivers in addition to their other
/// types (yours only).
#[test]
fn hivestone_makes_your_creatures_slivers() {
    let s = Scenario::new()
        .battlefield(P0, &[HIVESTONE, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(s.characteristics(mine).unwrap().has_subtype("Sliver"));
    assert!(s.characteristics(mine).unwrap().has_subtype("Bear"));
    assert!(!s.characteristics(theirs).unwrap().has_subtype("Sliver"));
}

/// Jhoira's Timebug: "{T}: Choose target permanent you control or suspended
/// card you own. If it has a time counter on it, you may remove a time
/// counter from it or put another time counter on it."
#[test]
fn jhoiras_timebug_moves_time_counters() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[JHOIRAS_TIMEBUG, GRIZZLY_BEARS])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::time(), 2)
            .build()
    };
    let go = |choice: Option<usize>| {
        let s = build();
        let bug = bf(&s, P0, &JHOIRAS_TIMEBUG);
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let i = ability_index(&s, bug, "time counter");
        let s = resolve_top(
            &activate(
                &s,
                P0,
                bug,
                i,
                vec![Target::Object(bears)],
                Payment::default(),
            )
            .unwrap(),
        );
        let s = match choice {
            Some(c) => settle(&option(&option(&s, P0, 1), P0, c)),
            None => settle(&option(&s, P0, 0)),
        };
        s.object(bears).unwrap().counter(&CounterKind::time())
    };
    assert_eq!(go(Some(0)), 1, "remove");
    assert_eq!(go(Some(1)), 3, "add");
    assert_eq!(go(None), 2, "declined");
}

/// Jhoira's Timebug: it can target a suspended card you own.
#[test]
fn jhoiras_timebug_targets_a_suspended_card() {
    let s = Scenario::new()
        .battlefield(P0, &[JHOIRAS_TIMEBUG])
        .hand(P0, &[RIFT_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bolt = s.find_in_hand(P0, &RIFT_BOLT).unwrap();
    let s = act(
        &s,
        GameAction::suspend(P0, bolt)
            .payment(Payment::from_pool())
            .build(),
    );
    let bolt = exiled(&s, &RIFT_BOLT);
    let bug = bf(&s, P0, &JHOIRAS_TIMEBUG);
    let i = ability_index(&s, bug, "time counter");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bug,
            i,
            vec![Target::Object(bolt)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = settle(&option(&option(&s, P0, 1), P0, 1));
    assert_eq!(
        s.object(exiled(&s, &RIFT_BOLT))
            .unwrap()
            .counter(&CounterKind::time()),
        2
    );
}

/// Lotus Bloom: no mana cost; suspend 3—{0}; "{T}, Sacrifice this artifact:
/// Add three mana of any one color."
#[test]
fn lotus_bloom_is_suspended_for_free_and_makes_three_mana() {
    let s = Scenario::new().hand(P0, &[LOTUS_BLOOM]).build();
    assert!(try_cast(&s, P0, &LOTUS_BLOOM, vec![], Payment::from_pool()).is_err());
    let card = s.find_in_hand(P0, &LOTUS_BLOOM).unwrap();
    assert_eq!(
        queries::cast_info(&s, card, false)
            .unwrap()
            .suspend
            .as_deref(),
        Some("{0}")
    );
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::default())
            .build(),
    );
    let id = exiled(&s, &LOTUS_BLOOM);
    assert_eq!(s.object(id).unwrap().counter(&CounterKind::time()), 3);
    let s = Scenario::new().battlefield(P0, &[LOTUS_BLOOM]).build();
    let bloom = bf(&s, P0, &LOTUS_BLOOM);
    let mi = mana_ability(&s, bloom);
    let s = activate_for_mana(&s, P0, bloom, mi, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 3);
    assert!(s.find_in_graveyard(P0, &LOTUS_BLOOM).is_some());
}

/// Paradise Plume: choose a color; "{T}: Add one mana of the chosen color";
/// whenever a player casts a spell of the chosen color, you may gain 1 life.
#[test]
fn paradise_plume_adds_and_gains_for_the_chosen_color() {
    let s = Scenario::new()
        .hand(P0, &[PARADISE_PLUME])
        .hand(P1, &[SHOCK])
        .active_player(P0)
        .mana(P0, ManaType::Colorless, 4)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = settle(&cast(&s, P0, &PARADISE_PLUME, vec![], Payment::from_pool()));
    let s = option(&s, P0, 3);
    let s = settle(&s);
    let plume = bf(&s, P0, &PARADISE_PLUME);
    let i = mana_ability(&s, plume);
    let s = activate(&s, P0, plume, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Paradise Plume: the opponent's red spell lets you gain 1 life (you may);
/// another color's doesn't.
#[test]
fn paradise_plume_gains_life_when_a_red_spell_is_cast() {
    let s = Scenario::new()
        .hand(P0, &[PARADISE_PLUME, SHOCK])
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast(&s, P0, &PARADISE_PLUME, vec![], Payment::from_pool()));
    let s = settle(&option(&s, P0, 3));
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 21);
}

/// Phyrexian Totem: "{T}: Add {B}"; "{2}{B}: becomes a 5/5 black Phyrexian
/// Horror artifact creature with trample until end of turn"; whenever it's
/// dealt damage while a creature, sacrifice that many permanents.
#[test]
fn phyrexian_totem_sacrifices_permanents_for_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_TOTEM, FOREST, FOREST, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let totem = bf(&s, P0, &PHYREXIAN_TOTEM);
    let i = ability_index(&s, totem, "Phyrexian Horror");
    let s = resolve_top(&activate(&s, P0, totem, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(totem), s.toughness(totem)), (Some(5), Some(5)));
    assert!(s.has_keyword(totem, Keyword::Trample));
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(totem)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Sacrifice { .. },
        ..
    }) = &s.pending
    else {
        panic!("sacrifice: {:?}", s.pending)
    };
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = choose(&s, P0, forests.clone());
    assert!(forests.iter().all(|f| s.object(*f).is_none()));
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// Prismatic Lens: "{T}: Add {C}"; "{1}, {T}: Add one mana of any color."
#[test]
fn prismatic_lens_makes_colorless_or_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[PRISMATIC_LENS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let lens = bf(&s, P0, &PRISMATIC_LENS);
    let any = activate_for_mana(&s, P0, lens, 1, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(any.player(P0).mana_pool.get(ManaType::Blue), 1);
    let plain = activate(&s, P0, lens, 0, vec![], Payment::default()).unwrap();
    assert_eq!(plain.player(P0).mana_pool.get(ManaType::Colorless), 2);
}

/// Thunder Totem: "{T}: Add {W}"; "{1}{W}{W}: becomes a 2/2 white Spirit
/// artifact creature with flying and first strike until end of turn."
#[test]
fn thunder_totem_becomes_a_flying_first_striker() {
    let s = Scenario::new()
        .battlefield(P0, &[THUNDER_TOTEM])
        .mana(P0, ManaType::White, 3)
        .build();
    let totem = bf(&s, P0, &THUNDER_TOTEM);
    let i = ability_index(&s, totem, "Spirit");
    let s = resolve_top(&activate(&s, P0, totem, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(totem), s.toughness(totem)), (Some(2), Some(2)));
    assert!(s.has_keyword(totem, Keyword::Flying));
    assert!(s.has_keyword(totem, Keyword::FirstStrike));
}

/// Triskelavus: flying; enters with three +1/+1 counters; "{1}, Remove a
/// +1/+1 counter: Create a 1/1 colorless Triskelavite artifact creature
/// token with flying. It has 'Sacrifice this token: deals 1 damage to any
/// target.'"
#[test]
fn triskelavus_makes_triskelavites_that_can_sacrifice_to_ping() {
    let s = Scenario::new()
        .hand(P0, &[TRISKELAVUS])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let s = settle(&cast(&s, P0, &TRISKELAVUS, vec![], Payment::from_pool()));
    let tris = bf(&s, P0, &TRISKELAVUS);
    assert_eq!((s.power(tris), s.toughness(tris)), (Some(4), Some(4)));
    let i = ability_index(&s, tris, "Create a 1/1 colorless Triskelavite");
    let s = resolve_top(&activate(&s, P0, tris, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(tris), s.toughness(tris)), (Some(3), Some(3)));
    let token = s
        .battlefield
        .iter()
        .copied()
        .find(|b| {
            s.object(*b)
                .is_some_and(|o| o.card.name == "Triskelavite Token")
        })
        .expect("a token");
    assert!(s.has_keyword(token, Keyword::Flying));
    let j = ability_index(&s, token, "Sacrifice this token");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            token,
            j,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert!(s.object(token).is_none());
}

/// Venser's Sliver: a vanilla 3/3 artifact Sliver (Slivers get no bonus
/// from itself).
#[test]
fn vensers_sliver_is_a_vanilla_artifact_sliver() {
    let s = Scenario::new().battlefield(P0, &[VENSERS_SLIVER]).build();
    let id = bf(&s, P0, &VENSERS_SLIVER);
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
    let chars = s.characteristics(id).unwrap();
    assert!(chars.types.contains(&CardType::Artifact));
    assert!(chars.has_subtype("Sliver"));
}

/// Weatherseed Totem: "{2}{G}{G}{G}: becomes a 5/3 green Treefolk artifact
/// creature with trample until end of turn"; if it was a creature when put
/// into a graveyard from the battlefield, it returns to its owner's hand.
#[test]
fn weatherseed_totem_returns_when_it_dies_as_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[WEATHERSEED_TOTEM])
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let totem = bf(&s, P0, &WEATHERSEED_TOTEM);
    let i = ability_index(&s, totem, "Treefolk");
    let s = resolve_top(&activate(&s, P0, totem, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(totem), s.toughness(totem)), (Some(5), Some(3)));
    let mut s = s;
    for _ in 0..2 {
        s = settle(&cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(totem)],
            Payment::from_pool(),
        ));
    }
    assert!(s.find_in_hand(P0, &WEATHERSEED_TOTEM).is_some());
}

/// Weatherseed Totem: destroyed as a noncreature artifact, it stays in the
/// graveyard.
#[test]
fn weatherseed_totem_stays_when_destroyed_as_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[WEATHERSEED_TOTEM])
        .hand(P1, &[KROSAN_GRIP])
        .active_player(P1)
        .mana(P1, ManaType::Green, 3)
        .build();
    let totem = bf(&s, P0, &WEATHERSEED_TOTEM);
    let s = settle(&cast(
        &s,
        P1,
        &KROSAN_GRIP,
        vec![Target::Object(totem)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &WEATHERSEED_TOTEM).is_some());
    assert!(s.find_in_hand(P0, &WEATHERSEED_TOTEM).is_none());
}

/// Clockwork Hydra: "{T}: Put a +1/+1 counter on this creature."
#[test]
fn clockwork_hydra_grows_when_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[CLOCKWORK_HYDRA])
        .counters(P0, &CLOCKWORK_HYDRA, CounterKind::PlusOnePlusOne, 2)
        .build();
    let hydra = bf(&s, P0, &CLOCKWORK_HYDRA);
    let i = ability_index(&s, hydra, "Put a +1/+1 counter");
    let s = resolve_top(&activate(&s, P0, hydra, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.power(hydra), Some(3));
}
