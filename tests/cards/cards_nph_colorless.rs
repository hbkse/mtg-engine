//! Behaviour tests for the colorless New Phyrexia (NPH) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn germs(s: &GameState) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Phyrexian Germ Token")
        .collect()
}

/// Batterskull: "Living weapon. Equipped creature gets +4/+4 and has
/// vigilance and lifelink."
#[test]
fn batterskull_makes_a_four_four_germ() {
    let s = Scenario::new()
        .hand(P0, &[BATTERSKULL])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_stack(&cast(&s, P0, &BATTERSKULL, vec![], Payment::from_pool()));
    let s = act(&s, GameAction::pass(P0));
    let g = germs(&s);
    assert_eq!(g.len(), 1);
    assert_eq!(s.power(g[0]), Some(4));
    assert!(s.has_keyword(g[0], Keyword::Vigilance));
    assert!(s.has_keyword(g[0], Keyword::Lifelink));
}

/// Batterskull: "{3}: Return this Equipment to its owner's hand." The
/// Germ, no longer equipped, dies.
#[test]
fn batterskull_returns_to_hand() {
    let s = Scenario::new()
        .hand(P0, &[BATTERSKULL])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let s = resolve_stack(&cast(&s, P0, &BATTERSKULL, vec![], Payment::from_pool()));
    let skull = s.find_on_battlefield(P0, &BATTERSKULL).unwrap();
    let index = ability_index(&s, skull, "Return this Equipment");
    let s = activate(&s, P0, skull, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &BATTERSKULL).is_some());
    assert!(germs(&s).is_empty());
}

/// Myr Superion: only creatures' mana pays for it.
#[test]
fn myr_superion_spends_only_creature_mana() {
    let s = Scenario::new()
        .hand(P0, &[MYR_SUPERION])
        .battlefield(P0, &[FOREST, FOREST, LLANOWAR_ELVES, LLANOWAR_ELVES])
        .build();
    let myr = s.find_in_hand(P0, &MYR_SUPERION).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let elves = s.find_all_on_battlefield(P0, &LLANOWAR_ELVES);
    assert!(cast_from(&s, P0, myr, vec![], Payment::tap(&forests)).is_err());
    assert!(cast_from(&s, P0, myr, vec![], Payment::tap(&elves)).is_ok());
}

/// Norn's Annex: each attacker costs {W/P}; with no white mana, its
/// controller pays 2 life per attacker (the auto-payment finds it).
#[test]
fn norns_annex_attackers_paid_with_life() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .battlefield(P1, &[NORNS_ANNEX])
        .build();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let action = GameAction::declare_attackers(
        P0,
        bears
            .iter()
            .map(|a| AttackDeclaration {
                attacker: *a,
                target: AttackTarget::Player(P1),
            })
            .collect(),
    )
    .build();
    assert!(apply(&s, action.clone(), &ApplyFlags::NONE).is_err());
    let paid = mtg_engine::queries::auto_payment(&s, &action).unwrap();
    let s = apply(&s, paid, &ApplyFlags::NONE).unwrap();
    assert_eq!(s.player(P0).life, 16);
}

/// Hex Parasite: "{X}{B/P}: Remove up to X counters from target permanent.
/// For each counter removed this way, this creature gets +1/+0 until end
/// of turn." X is 2, paid {2} and 2 life: two counters off, +2/+0.
#[test]
fn hex_parasite_removes_up_to_x_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[HEX_PARASITE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let me = s.find_on_battlefield(P0, &HEX_PARASITE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let pay = Payment {
        phyrexian_life: 1,
        ..Payment::default()
    };
    let s = resolve_top(&activate_x(&s, P0, me, 0, vec![Target::Object(bears)], pay, 2).unwrap());
    let s = option(&s, P0, 2);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(s.power(me), Some(3));
    assert_eq!(s.player(P0).life, 18);
}

/// Caged Sun: "As this artifact enters, choose a color." "Creatures you
/// control of the chosen color get +1/+1." "Whenever a land's ability
/// causes you to add one or more mana of the chosen color, add an
/// additional one mana of that color." Green: the Bears grow, a Forest
/// makes {G}{G}, a Mountain only {R}.
#[test]
fn caged_sun_doubles_the_chosen_color() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, MOUNTAIN, GRIZZLY_BEARS])
        .hand(P0, &[CAGED_SUN])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &CAGED_SUN, vec![], Payment::from_pool()));
    assert_prompt_readable("Caged Sun", &s);
    let s = option(&s, P0, 4); // green
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(3));
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = activate(&s, P0, forest, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
    let s = activate(&s, P0, mountain, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Caged Sun cast, green chosen, beside `board` and with `hand`.
fn green_caged_sun(board: &[OracleId], hand: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, board)
        .hand(P0, &[CAGED_SUN])
        .hand(P0, hand)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &CAGED_SUN, vec![], Payment::from_pool()));
    option(&s, P0, 4)
}

/// Caged Sun triggers on any ability of a land that has you add mana, not
/// only on tapping it: Crumbling Vestige's as it enters. The mana is added at
/// once (605.1b).
#[test]
fn caged_sun_sees_mana_from_a_land_that_enters() {
    let s = green_caged_sun(&[], &[CRUMBLING_VESTIGE]);
    let mut s = resolve_top(&play_land(&s, P0, &CRUMBLING_VESTIGE));
    if s.pending.is_some() {
        s = option(&s, P0, 4);
    }
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
    assert!(s.stack.is_empty());
}

/// Caged Sun as a land (Toph, the First Metalbender) triggers on its own
/// mana for ever: a loop of mandatory actions, so a draw (104.4b).
#[test]
fn caged_sun_as_a_land_draws_the_game() {
    let s = green_caged_sun(&[TOPH_THE_FIRST_METALBENDER, FOREST, MOUNTAIN], &[]);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = activate(&s, P0, mountain, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.status, GameStatus::InProgress);
    let forest = bf(&s, P0, &FOREST);
    let s = activate(&s, P0, forest, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.status, GameStatus::Finished { winner: None });
}

/// Alloy Myr: "{T}: Add one mana of any color."
#[test]
fn alloy_myr_taps_for_any_color() {
    let s = Scenario::new().battlefield(P0, &[ALLOY_MYR]).build();
    let myr = s.find_on_battlefield(P0, &ALLOY_MYR).unwrap();
    assert!(s.characteristics(myr).unwrap().has_type(CardType::Artifact));
    for color in [ManaType::White, ManaType::Red, ManaType::Green] {
        let c = activate_for_mana(&s, P0, myr, 0, Payment::from_pool(), color).unwrap();
        assert_eq!(c.player(P0).mana_pool.get(color), 1);
    }
}

/// Blinding Souleater: "{W/P}, {T}: Tap target creature."
#[test]
fn blinding_souleater_taps_a_creature_for_life_or_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[BLINDING_SOULEATER])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 1)
        .build();
    let eater = s.find_on_battlefield(P0, &BLINDING_SOULEATER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, eater, "Tap target creature");
    let with_mana = resolve_top(
        &activate(
            &s,
            P0,
            eater,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(with_mana.object(giant).unwrap().tapped);
    assert_eq!(with_mana.player(P0).life, 20);
    let with_life = resolve_top(
        &activate(
            &s,
            P0,
            eater,
            i,
            vec![Target::Object(giant)],
            Payment {
                phyrexian_life: 1,
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(with_life.object(giant).unwrap().tapped);
    assert_eq!(with_life.player(P0).life, 18);
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn life_payment(n: u32) -> Payment {
    Payment {
        phyrexian_life: n,
        ..Payment::from_pool()
    }
}

fn charge() -> CounterKind {
    CounterKind::Named("charge".to_string())
}

fn cast_and_settle(s: &GameState, card: &OracleId) -> GameState {
    settle(&resolve_top(&cast(
        s,
        P0,
        card,
        vec![],
        Payment::from_pool(),
    )))
}

fn tokens(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.controller == player && o.card.is_token
        })
        .collect()
}

/// Conversion Chamber: "{2}, {T}: Exile target artifact card from a graveyard.
/// Put a charge counter on this artifact. {2}, {T}, Remove a charge counter:
/// Create a 3/3 colorless Phyrexian Golem artifact creature token."
#[test]
fn conversion_chamber_exiles_artifacts_and_makes_golems() {
    let s = Scenario::new()
        .battlefield(P0, &[CONVERSION_CHAMBER])
        .graveyard(P1, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let chamber = s.find_on_battlefield(P0, &CONVERSION_CHAMBER).unwrap();
    let ring = s.find_in_graveyard(P1, &SOL_RING).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, chamber, "Exile target artifact card");
    assert!(
        activate(
            &s,
            P0,
            chamber,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let c = settle(
        &activate(
            &s,
            P0,
            chamber,
            i,
            vec![Target::Object(ring)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(c.find_in_graveyard(P1, &SOL_RING).is_none());
    assert_eq!(c.object(chamber).unwrap().counter(&charge()), 1);
    // With a counter: a Golem.
    let s = Scenario::new()
        .battlefield(P0, &[CONVERSION_CHAMBER])
        .counters(P0, &CONVERSION_CHAMBER, charge(), 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let chamber = s.find_on_battlefield(P0, &CONVERSION_CHAMBER).unwrap();
    let j = ability_index(&s, chamber, "Create a 3/3");
    let c = settle(&activate(&s, P0, chamber, j, vec![], Payment::from_pool()).unwrap());
    let golem = tokens(&c, P0)[0];
    assert_eq!((c.power(golem), c.toughness(golem)), (Some(3), Some(3)));
    assert!(c.characteristics(golem).unwrap().has_subtype("Phyrexian"));
    assert_eq!(c.object(chamber).unwrap().counter(&charge()), 0);
    // No counter: can't.
    let s = Scenario::new()
        .battlefield(P0, &[CONVERSION_CHAMBER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let chamber = s.find_on_battlefield(P0, &CONVERSION_CHAMBER).unwrap();
    assert!(activate(&s, P0, chamber, j, vec![], Payment::from_pool()).is_err());
}

/// Darksteel Relic: a {0} indestructible artifact.
#[test]
fn darksteel_relic_survives_destroy_effects() {
    let s = Scenario::new()
        .hand(P0, &[DARKSTEEL_RELIC, SHATTER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let c = cast_and_settle(&s, &DARKSTEEL_RELIC);
    let relic = c.find_on_battlefield(P0, &DARKSTEEL_RELIC).unwrap();
    assert!(c.has_keyword(relic, Keyword::Indestructible));
    let c = settle(&resolve_top(&cast(
        &c,
        P0,
        &SHATTER,
        vec![Target::Object(relic)],
        Payment::from_pool(),
    )));
    assert!(c.find_on_battlefield(P0, &DARKSTEEL_RELIC).is_some());
}

/// Etched Monstrosity: "enters with five -1/-1 counters. {W}{U}{B}{R}{G},
/// Remove five -1/-1 counters: Target player draws three cards."
#[test]
fn etched_monstrosity_shrinks_then_cashes_in() {
    let s = Scenario::new()
        .hand(P0, &[ETCHED_MONSTROSITY])
        .library(P0, &[ISLAND, FOREST, ISLAND, FOREST])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let c = cast_and_settle(&s, &ETCHED_MONSTROSITY);
    let m = c.find_on_battlefield(P0, &ETCHED_MONSTROSITY).unwrap();
    assert_eq!(
        c.object(m).unwrap().counter(&CounterKind::MinusOneMinusOne),
        5
    );
    assert_eq!((c.power(m), c.toughness(m)), (Some(5), Some(5)));
    let mut c = c;
    for color in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ] {
        c.player_mut(P0).mana_pool.add(color, 1);
    }
    let i = ability_index(&c, m, "draws three");
    let d =
        settle(&activate(&c, P0, m, i, vec![Target::Player(P0)], Payment::from_pool()).unwrap());
    assert_eq!((d.power(m), d.toughness(m)), (Some(10), Some(10)));
    assert_eq!(d.player(P0).hand.len(), 3);
}

/// Gremlin Mine: "{1}, {T}, Sacrifice this artifact: It deals 4 damage to
/// target artifact creature." / "... Remove up to four charge counters from
/// target noncreature artifact."
#[test]
fn gremlin_mine_kills_an_artifact_creature_or_strips_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[GREMLIN_MINE])
        .battlefield(P1, &[PHYREXIAN_DIGESTER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &GREMLIN_MINE).unwrap();
    let digester = s.find_on_battlefield(P1, &PHYREXIAN_DIGESTER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, mine, "4 damage");
    assert!(
        activate(
            &s,
            P0,
            mine,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "not an artifact creature"
    );
    let c = settle(
        &activate(
            &s,
            P0,
            mine,
            i,
            vec![Target::Object(digester)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(c.find_on_battlefield(P1, &PHYREXIAN_DIGESTER).is_none());
    assert!(c.find_on_battlefield(P0, &GREMLIN_MINE).is_none());
    let s = Scenario::new()
        .battlefield(P0, &[GREMLIN_MINE, TITAN_FORGE])
        .counters(P0, &TITAN_FORGE, charge(), 3)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &GREMLIN_MINE).unwrap();
    let forge = s.find_on_battlefield(P0, &TITAN_FORGE).unwrap();
    let j = ability_index(&s, mine, "Remove up to four");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            mine,
            j,
            vec![Target::Object(forge)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    // "Up to four": the controller chooses a number from 0 to 4.
    assert!(matches!(
        c.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Number {
                min: 0,
                max: Some(4),
                ..
            },
            ..
        })
    ));
    // Choosing more than there are takes all the charge counters.
    let all = option(&c, P0, 4);
    assert_eq!(all.object(forge).unwrap().counter(&charge()), 0);
    let one = option(&c, P0, 1);
    assert_eq!(one.object(forge).unwrap().counter(&charge()), 2);
    assert!(one.find_on_battlefield(P0, &GREMLIN_MINE).is_none());
}

/// Gremlin Mine removes only charge counters: other kinds stay.
#[test]
fn gremlin_mine_leaves_other_counters_alone() {
    let time = CounterKind::Named("time".to_string());
    let s = Scenario::new()
        .battlefield(P0, &[GREMLIN_MINE, TITAN_FORGE])
        .counters(P0, &TITAN_FORGE, charge(), 2)
        .counters(P0, &TITAN_FORGE, time.clone(), 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &GREMLIN_MINE).unwrap();
    let forge = s.find_on_battlefield(P0, &TITAN_FORGE).unwrap();
    let j = ability_index(&s, mine, "Remove up to four");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            mine,
            j,
            vec![Target::Object(forge)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let c = option(&c, P0, 4);
    assert_eq!(c.object(forge).unwrap().counter(&charge()), 0);
    assert_eq!(c.object(forge).unwrap().counter(&time), 1);
}

/// Hovermyr: flying, vigilance.
#[test]
fn hovermyr_flies_with_vigilance() {
    let s = Scenario::new().battlefield(P0, &[HOVERMYR]).build();
    let id = s.find_on_battlefield(P0, &HOVERMYR).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying) && s.has_keyword(id, Keyword::Vigilance));
    assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(2)));
}

/// The Souleaters: each pays a Phyrexian mana symbol (here with 2 life) for its
/// ability.
#[test]
fn souleaters_use_phyrexian_mana() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                IMMOLATING_SOULEATER,
                INSATIABLE_SOULEATER,
                PESTILENT_SOULEATER,
                TRESPASSING_SOULEATER,
            ],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let imm = s.find_on_battlefield(P0, &IMMOLATING_SOULEATER).unwrap();
    let ins = s.find_on_battlefield(P0, &INSATIABLE_SOULEATER).unwrap();
    let pes = s.find_on_battlefield(P0, &PESTILENT_SOULEATER).unwrap();
    let tre = s.find_on_battlefield(P0, &TRESPASSING_SOULEATER).unwrap();
    let c = resolve_top(
        &activate(
            &s,
            P0,
            imm,
            ability_index(&s, imm, "+1/+0"),
            vec![],
            life_payment(1),
        )
        .unwrap(),
    );
    assert_eq!(c.power(imm), Some(2));
    assert_eq!(c.player(P0).life, 18);
    let c = resolve_top(
        &activate(
            &c,
            P0,
            ins,
            ability_index(&c, ins, "gains trample"),
            vec![],
            life_payment(1),
        )
        .unwrap(),
    );
    assert!(c.has_keyword(ins, Keyword::Trample));
    let c = resolve_top(
        &activate(
            &c,
            P0,
            pes,
            ability_index(&c, pes, "gains infect"),
            vec![],
            life_payment(1),
        )
        .unwrap(),
    );
    assert!(c.has_keyword(pes, Keyword::Infect));
    let c = resolve_top(
        &activate(
            &c,
            P0,
            tre,
            ability_index(&c, tre, "can't be blocked"),
            vec![],
            life_payment(1),
        )
        .unwrap(),
    );
    assert_eq!(c.player(P0).life, 12);
    let a = attack(&to_declare_attackers(&c), P0, &[tre], P1);
    let b = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let bears = b.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(try_declare_blocks(&b, P1, &[(bears, tre)]).is_err());
}

/// Isolation Cell: "Whenever an opponent casts a creature spell, that player
/// loses 2 life unless they pay {2}."
#[test]
fn isolation_cell_taxes_creature_spells() {
    let build = || {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[ISOLATION_CELL])
            .hand(P1, &[GRIZZLY_BEARS, SHOCK])
            .mana(P1, ManaType::Green, 2)
            .mana(P1, ManaType::Colorless, 2)
            .mana(P1, ManaType::Red, 1)
            .build()
    };
    let c = cast(&build(), P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let c = resolve_top(&c);
    let paid = pay(&c, P1, Some(Payment::from_pool()));
    assert_eq!(paid.player(P1).life, 20);
    let c = cast(&build(), P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let c = resolve_top(&c);
    let declined = pay(&c, P1, None);
    assert_eq!(declined.player(P1).life, 18);
    // A noncreature spell isn't taxed.
    let c = cast(
        &build(),
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(c.stack.len(), 1);
}

/// Kiln Walker: "Whenever this creature attacks, it gets +3/+0 until end of
/// turn."
#[test]
fn kiln_walker_pumps_when_it_attacks() {
    let s = Scenario::new().battlefield(P0, &[KILN_WALKER]).build();
    let kiln = s.find_on_battlefield(P0, &KILN_WALKER).unwrap();
    assert_eq!(s.power(kiln), Some(0));
    let a = attack(&to_declare_attackers(&s), P0, &[kiln], P1);
    let a = resolve_top(&a);
    assert_eq!((a.power(kiln), a.toughness(kiln)), (Some(3), Some(3)));
}

/// Lashwrithe: "Living weapon. Equipped creature gets +1/+1 for each Swamp you
/// control. Equip {B/P}{B/P}."
#[test]
fn lashwrithe_counts_swamps_and_equips_for_life() {
    let s = Scenario::new()
        .hand(P0, &[LASHWRITHE])
        .battlefield(P0, &[SWAMP, SWAMP, FOREST, GRIZZLY_BEARS])
        .battlefield(P1, &[SWAMP])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let c = cast_and_settle(&s, &LASHWRITHE);
    let germ = germs(&c)[0];
    assert_eq!(
        (c.power(germ), c.toughness(germ)),
        (Some(2), Some(2)),
        "two Swamps"
    );
    let lash = c.find_on_battlefield(P0, &LASHWRITHE).unwrap();
    let bears = c.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let equip = c
        .abilities_of(lash)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let d = settle(
        &activate(
            &c,
            P0,
            lash,
            equip,
            vec![Target::Object(bears)],
            life_payment(2),
        )
        .unwrap(),
    );
    assert_eq!(d.player(P0).life, 16);
    assert_eq!(d.power(bears), Some(4));
    assert!(germs(&d).is_empty());
}

/// Mindcrank: "Whenever an opponent loses life, that player mills that many
/// cards."
#[test]
fn mindcrank_mills_what_the_opponent_loses() {
    let s = Scenario::new()
        .battlefield(P0, &[MINDCRANK])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P1, &[ISLAND, FOREST, ISLAND, FOREST, ISLAND, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )));
    assert_eq!(c.player(P1).life, 17);
    assert_eq!(c.player(P1).graveyard.len(), 3);
    assert_eq!(c.player(P1).library.len(), 3);
    // Your own life loss doesn't.
    let s = Scenario::new()
        .battlefield(P0, &[MINDCRANK])
        .library(P0, &[ISLAND, FOREST])
        .hand(P0, &[GITAXIAN_PROBE])
        .build();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &GITAXIAN_PROBE,
        vec![Target::Player(P1)],
        life_payment(1),
    )));
    assert_eq!(c.player(P0).graveyard.len(), 1, "only the Probe");
}

/// Mycosynth Wellspring: "When this artifact enters or is put into a graveyard
/// from the battlefield, you may search your library for a basic land card,
/// reveal it, put it into your hand, then shuffle."
#[test]
fn mycosynth_wellspring_fetches_a_basic_land_twice() {
    let s = Scenario::new()
        .hand(P0, &[MYCOSYNTH_WELLSPRING, SHATTER])
        .library(P0, &[SOL_RING, FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &MYCOSYNTH_WELLSPRING,
        vec![],
        Payment::from_pool(),
    ));
    let c = resolve_top(&c);
    let c = option(&c, P0, 1);
    let forest = find_in_library(&c, P0, &FOREST).unwrap();
    let c = settle(&choose(&c, P0, vec![forest]));
    assert!(c.find_in_hand(P0, &FOREST).is_some());
    let well = c.find_on_battlefield(P0, &MYCOSYNTH_WELLSPRING).unwrap();
    let c = settle(&resolve_top(&cast(
        &c,
        P0,
        &SHATTER,
        vec![Target::Object(well)],
        Payment::from_pool(),
    )));
    let c = option(&c, P0, 1);
    let island = find_in_library(&c, P0, &ISLAND).unwrap();
    let c = settle(&choose(&c, P0, vec![island]));
    assert!(c.find_in_hand(P0, &ISLAND).is_some());
}

/// Necropouncer: living weapon; the Germ is a 3/1 with haste.
#[test]
fn necropouncer_germ_is_a_hasty_three_one() {
    let s = Scenario::new()
        .hand(P0, &[NECROPOUNCER])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let c = cast_and_settle(&s, &NECROPOUNCER);
    let germ = germs(&c)[0];
    assert_eq!((c.power(germ), c.toughness(germ)), (Some(3), Some(1)));
    assert!(c.has_keyword(germ, Keyword::Haste));
}

/// Pristine Talisman: "{T}: Add {C}. You gain 1 life." A mana ability: no stack.
#[test]
fn pristine_talisman_adds_mana_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P0, &[PRISTINE_TALISMAN])
        .build();
    let id = s.find_on_battlefield(P0, &PRISTINE_TALISMAN).unwrap();
    let c = activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap();
    assert!(c.stack.is_empty());
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Colorless), 1);
    assert_eq!(c.player(P0).life, 21);
}

/// The Shrines: a charge counter at your upkeep and for each spell of their
/// color. Shrine of Burning Rage deals that much damage.
#[test]
fn shrine_of_burning_rage_counts_upkeeps_and_red_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[SHRINE_OF_BURNING_RAGE])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let shrine = s.find_on_battlefield(P0, &SHRINE_OF_BURNING_RAGE).unwrap();
    let c = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0 && !s.stack.is_empty()
    });
    let c = settle(&c);
    assert_eq!(c.object(shrine).unwrap().counter(&charge()), 1);
    // A red spell adds one more; a green spell doesn't.
    let mut c = c;
    c.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    c.player_mut(P0).mana_pool.add(ManaType::Green, 2);
    let c = cast(
        &c,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let c = settle(&c);
    assert_eq!(c.object(shrine).unwrap().counter(&charge()), 2);
    // {3}, {T}, sacrifice: damage equal to the counters.
    let mut c = c;
    c.player_mut(P0).mana_pool.add(ManaType::Colorless, 3);
    let i = ability_index(&c, shrine, "deals damage equal");
    let d = settle(
        &activate(
            &c,
            P0,
            shrine,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(d.player(P1).life, 16, "2 from Shock, 2 from the Shrine");
    assert!(d.find_on_battlefield(P0, &SHRINE_OF_BURNING_RAGE).is_none());
}

/// The other Shrines' sacrifice abilities use the counters it had.
#[test]
fn shrines_use_their_charge_counters() {
    // Boundless Growth: {C} for each counter.
    let s = Scenario::new()
        .battlefield(P0, &[SHRINE_OF_BOUNDLESS_GROWTH])
        .counters(P0, &SHRINE_OF_BOUNDLESS_GROWTH, charge(), 3)
        .build();
    let shrine = s
        .find_on_battlefield(P0, &SHRINE_OF_BOUNDLESS_GROWTH)
        .unwrap();
    let i = s.abilities_of(shrine).len() - 1;
    let c = activate(&s, P0, shrine, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Colorless), 3);
    assert!(
        c.find_on_battlefield(P0, &SHRINE_OF_BOUNDLESS_GROWTH)
            .is_none()
    );
    // Limitless Power: discard a card for each.
    let s = Scenario::new()
        .battlefield(P0, &[SHRINE_OF_LIMITLESS_POWER])
        .counters(P0, &SHRINE_OF_LIMITLESS_POWER, charge(), 2)
        .hand(P1, &[SHOCK, ISLAND, FOREST])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let shrine = s
        .find_on_battlefield(P0, &SHRINE_OF_LIMITLESS_POWER)
        .unwrap();
    let i = ability_index(&s, shrine, "discards a card");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            shrine,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let hand: Vec<ObjectId> = c.player(P1).hand.iter().copied().take(2).collect();
    let c = settle(&choose(&c, P1, hand));
    assert_eq!(c.player(P1).hand.len(), 1);
    // Loyal Legions: a Phyrexian Myr for each.
    let s = Scenario::new()
        .battlefield(P0, &[SHRINE_OF_LOYAL_LEGIONS])
        .counters(P0, &SHRINE_OF_LOYAL_LEGIONS, charge(), 3)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let shrine = s.find_on_battlefield(P0, &SHRINE_OF_LOYAL_LEGIONS).unwrap();
    let i = ability_index(&s, shrine, "Create a 1/1");
    let c = settle(&activate(&s, P0, shrine, i, vec![], Payment::from_pool()).unwrap());
    let myr = tokens(&c, P0);
    assert_eq!(myr.len(), 3);
    for m in myr {
        let ch = c.characteristics(m).unwrap();
        assert!(ch.has_subtype("Phyrexian") && ch.has_subtype("Myr"));
        assert!(ch.has_type(CardType::Artifact));
    }
    // Piercing Vision: look at the top X, one to hand, the rest on the bottom.
    let s = Scenario::new()
        .battlefield(P0, &[SHRINE_OF_PIERCING_VISION])
        .counters(P0, &SHRINE_OF_PIERCING_VISION, charge(), 3)
        .library(P0, &[ISLAND, FOREST, SOL_RING, MOUNTAIN])
        .build();
    let shrine = s
        .find_on_battlefield(P0, &SHRINE_OF_PIERCING_VISION)
        .unwrap();
    let i = ability_index(&s, shrine, "Look at the top X");
    let c = resolve_top(&activate(&s, P0, shrine, i, vec![], Payment::from_pool()).unwrap());
    let ring = find_in_library(&c, P0, &SOL_RING).unwrap();
    let c = choose(&c, P0, vec![ring]);
    let c = match c.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&c, P0, cards),
        _ => c,
    };
    assert!(c.find_in_hand(P0, &SOL_RING).is_some());
    assert_eq!(c.player(P0).library.len(), 3);
}

/// Sickleslicer: living weapon; +2/+2, equip {4}.
#[test]
fn sickleslicer_germ_is_a_two_two() {
    let s = Scenario::new()
        .hand(P0, &[SICKLESLICER])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let c = cast_and_settle(&s, &SICKLESLICER);
    let germ = germs(&c)[0];
    assert_eq!((c.power(germ), c.toughness(germ)), (Some(2), Some(2)));
}

/// Soul Conduit: "{6}, {T}: Two target players exchange life totals."
#[test]
fn soul_conduit_exchanges_life_totals() {
    let s = Scenario::new()
        .battlefield(P0, &[SOUL_CONDUIT])
        .life(P0, 5)
        .life(P1, 12)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let conduit = s.find_on_battlefield(P0, &SOUL_CONDUIT).unwrap();
    let i = ability_index(&s, conduit, "exchange life totals");
    assert!(
        activate(
            &s,
            P0,
            conduit,
            i,
            vec![Target::Player(P0), Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "two different players"
    );
    let c = resolve_top(
        &activate(
            &s,
            P0,
            conduit,
            i,
            vec![Target::Player(P0), Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((c.player(P0).life, c.player(P1).life), (12, 5));
}

/// Spellskite: "{U/P}: Change a target of target spell or ability to this
/// creature."
#[test]
fn spellskite_redirects_a_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SPELLSKITE])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let skite = s.find_on_battlefield(P0, &SPELLSKITE).unwrap();
    let c = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let spell = spell_at(&c, 0);
    let c = act(&c, GameAction::pass(P1));
    let i = ability_index(&c, skite, "Change a target");
    let c = resolve_top(
        &activate(
            &c,
            P0,
            skite,
            i,
            vec![Target::Object(spell)],
            life_payment(1),
        )
        .unwrap(),
    );
    assert_eq!(c.player(P0).life, 18, "paid 2 life");
    let c = settle(&c);
    assert_eq!(c.object(skite).unwrap().damage, 2);
}

/// Surge Node: "enters with six charge counters. {1}, {T}, Remove a charge
/// counter: Put a charge counter on target artifact." It can target itself.
#[test]
fn surge_node_moves_charge_to_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[SURGE_NODE])
        .battlefield(P0, &[TITAN_FORGE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let c = cast_and_settle(&s, &SURGE_NODE);
    let node = c.find_on_battlefield(P0, &SURGE_NODE).unwrap();
    let forge = c.find_on_battlefield(P0, &TITAN_FORGE).unwrap();
    assert_eq!(c.object(node).unwrap().counter(&charge()), 6);
    let i = ability_index(&c, node, "Put a charge counter");
    let d = settle(
        &activate(
            &c,
            P0,
            node,
            i,
            vec![Target::Object(forge)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(d.object(node).unwrap().counter(&charge()), 5);
    assert_eq!(d.object(forge).unwrap().counter(&charge()), 1);
}

/// Sword of War and Peace: "+2/+2, protection from red and from white.
/// Whenever equipped creature deals combat damage to a player, this Equipment
/// deals damage to that player equal to the number of cards in their hand and
/// you gain 1 life for each card in your hand."
#[test]
fn sword_of_war_and_peace_punishes_a_full_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SWORD_OF_WAR_AND_PEACE, P0, &GRIZZLY_BEARS)
        .hand(P0, &[ISLAND, FOREST])
        .hand(P1, &[SHOCK, ISLAND, FOREST])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    let c = settle(&resolve_top(&hit_unblocked(&s, bears)));
    assert_eq!(
        c.player(P1).life,
        13,
        "4 combat damage and 3 from the Sword"
    );
    assert_eq!(c.player(P0).life, 22);
}

/// Sword of War and Peace: protection from red and white, not other colors.
#[test]
fn sword_of_war_and_peace_protects_from_red_and_white() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SWORD_OF_WAR_AND_PEACE, P0, &GRIZZLY_BEARS)
        .hand(P1, &[SHOCK, MURDER])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P1,
            &MURDER,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Unwinding Clock: "Untap all artifacts you control during each other player's
/// untap step."
#[test]
fn unwinding_clock_untaps_your_artifacts_on_their_turn() {
    let s = Scenario::new()
        .active_player(P0)
        .step(Step::End)
        .battlefield(P0, &[UNWINDING_CLOCK])
        .battlefield_tapped(P0, &[SOL_RING, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P1
    });
    assert!(!c.object(ring).unwrap().tapped, "artifact untapped");
    assert!(
        c.object(bears).unwrap().tapped,
        "a nonartifact stays tapped"
    );
}

/// Phyrexia's Core: "{T}: Add {C}. {1}, {T}, Sacrifice an artifact: You gain 1
/// life."
#[test]
fn phyrexias_core_sacrifices_artifacts_for_life() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAS_CORE, SOL_RING])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let core = s.find_on_battlefield(P0, &PHYREXIAS_CORE).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, core, "Sacrifice an artifact");
    let c = settle(
        &activate(
            &s,
            P0,
            core,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(ring)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(c.player(P0).life, 21);
    assert!(c.find_on_battlefield(P0, &SOL_RING).is_none());
    let m = activate_for_mana(&s, P0, core, 0, Payment::from_pool(), ManaType::Colorless).unwrap();
    assert_eq!(m.player(P0).mana_pool.get(ManaType::Colorless), 2);
}

/// Karn Liberated: "−3: Exile target permanent", "+4: Target player exiles
/// a card from their hand" and "−14: Restart the game, leaving in exile all
/// non-Aura permanent cards exiled with Karn. Then put those cards onto the
/// battlefield under your control." Rules 728.1-728.4: the new game starts
/// with Karn's controller, every other card back in its owner's deck; once
/// the hands are kept, the exiled creature enters under Karn's controller's
/// control before the first turn. Karn, at 0 loyalty, is gone before the
/// ability resolves: the cards exiled with it are still its (607.2a).
#[test]
fn karn_liberated_exiles_and_restarts_the_game() {
    let s = Scenario::new()
        .battlefield(P0, &[KARN_LIBERATED])
        .counters(P0, &KARN_LIBERATED, CounterKind::Loyalty, 7)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST; 12])
        .library(P1, &[MOUNTAIN; 12])
        .life(P1, 9)
        .build();
    let karn = s.find_on_battlefield(P0, &KARN_LIBERATED).unwrap();
    let loyalty = |s: &GameState| {
        s.object(karn)
            .unwrap()
            .counters
            .get(&CounterKind::Loyalty)
            .copied()
    };
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            karn,
            1,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1, "−3: the Bears exiled");
    let my_main = |n: u32| {
        move |s: &GameState| {
            s.turn.number == n && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
        }
    };
    let s = advance_until(&s, my_main(3));
    let mut s = resolve_top(
        &activate(
            &s,
            P0,
            karn,
            0,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    if s.pending.is_some() {
        let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
        s = choose(&s, P1, vec![bolt]);
    }
    assert!(s.find_in_hand(P1, &LIGHTNING_BOLT).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 2, "+4: the Bolt exiled");
    let s = advance_until(&s, my_main(5));
    assert_eq!(loyalty(&s), Some(14));
    let s = resolve_top(&activate(&s, P0, karn, 2, vec![], Payment::default()).unwrap());
    assert_eq!(s.status, GameStatus::Mulligans);
    assert_eq!(s.turn.active_player, P0, "728.1a: Karn's controller starts");
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.exile.len(), 1, "only the permanent card stays in exile");
    assert_eq!(
        s.object(s.exile[0]).unwrap().card.oracle_id,
        Some(GRIZZLY_BEARS)
    );
    let in_deck = |s: &GameState, p: PlayerId, card: &OracleId| {
        s.player(p)
            .hand
            .iter()
            .chain(&s.player(p).library)
            .any(|id| s.object(*id).unwrap().card.oracle_id == Some(card.clone()))
    };
    assert!(
        in_deck(&s, P1, &LIGHTNING_BOLT),
        "728.2: back in its owner's deck"
    );
    assert!(in_deck(&s, P0, &KARN_LIBERATED));
    let s = act(&s, GameAction::KeepHand { player: P0 });
    let s = act(&s, GameAction::KeepHand { player: P1 });
    assert_eq!(s.status, GameStatus::InProgress);
    assert_eq!(s.turn.number, 1);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.object(bears).unwrap().owner, P1);
    assert!(!s.object(bears).unwrap().summoning_sick);
}
