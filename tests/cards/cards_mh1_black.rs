//! Behaviour tests for the black Modern Horizons (MH1) cards, each checked
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves everything on the stack, stopping at a pending decision.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Casts `card` from P0's hand, paid from the pool, and resolves what needs
/// no decision.
fn cast_it(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    settle(&cast(s, P0, card, targets, Payment::from_pool()))
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Activates the ability of P0's `source` whose text holds `text`, paid from
/// the pool.
fn use_text(s: &GameState, source: ObjectId, text: &str, targets: Vec<Target>) -> GameState {
    let i = ability_index(s, source, text);
    settle(&activate(s, P0, source, i, targets, Payment::from_pool()).unwrap())
}

/// Casts `card` for `alternative`, paid from the pool.
fn cast_for(s: &GameState, card: &OracleId, alternative: AlternativeCost) -> GameState {
    let payment = Payment {
        alternative: Some(alternative),
        ..Payment::from_pool()
    };
    settle(&cast(s, P0, card, vec![], payment))
}

/// P0's attackers, declared and (as `blocks` says) blocked, at the declare
/// blockers step.
fn blocked(s: &GameState, attackers: &[ObjectId], blocks: &[(ObjectId, ObjectId)]) -> GameState {
    let s = to_declare_blockers(&attack(s, P0, attackers, P1));
    try_declare_blocks(&s, P1, blocks).unwrap()
}

// ----- Azra Smokeshaper --------------------------------------------------

#[test]
fn azra_smokeshaper_makes_your_creature_indestructible() {
    let s = Scenario::new()
        .hand(P0, &[AZRA_SMOKESHAPER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast_it(&s, &AZRA_SMOKESHAPER, vec![]);
    let theirs = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(giant)],
    };
    assert!(apply(&s, theirs, &ApplyFlags::NONE).is_err());
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
}

/// Swapped in for an unblocked attacker, it enters tapped and attacking and
/// its own ability triggers.
#[test]
fn azra_smokeshaper_ninjutsu() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[AZRA_SMOKESHAPER])
        .battlefield(P0, &[SWAMP, SWAMP])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = blocked(&s, &[bears], &[]);
    let card = s.find_in_hand(P0, &AZRA_SMOKESHAPER).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Return(bears)],
        ..Payment::tap(&s.find_all_on_battlefield(P0, &SWAMP))
    };
    let i = ability_index(&s, card, "Ninjutsu");
    let s = settle(&activate(&s, P0, card, i, vec![], payment).unwrap());
    let azra = bf(&s, P0, &AZRA_SMOKESHAPER);
    assert!(s.object(azra).unwrap().tapped);
    assert!(s.object(azra).unwrap().attacking.is_some());
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(azra)]));
    assert!(s.has_keyword(azra, Keyword::Indestructible));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Cabal Therapist ----------------------------------------------------

fn therapist_trigger() -> GameState {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[CABAL_THERAPIST, GRIZZLY_BEARS])
        .hand(P1, &[SHOCK, SHOCK, OPT])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::PrecombatMain);
    settle(&s)
}

#[test]
fn cabal_therapist_names_a_card_as_the_reflexive_trigger_resolves() {
    let s = therapist_trigger();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    // The target first, the name only as it resolves.
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 1);
    let s = name(&settle(&s), P0, "Shock");
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

#[test]
fn cabal_therapist_may_be_declined() {
    let s = settle(&choose(&therapist_trigger(), P0, vec![]));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).hand.len(), 3);
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
}

#[test]
fn cabal_therapist_does_not_trigger_in_the_second_main_phase() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield(P0, &[CABAL_THERAPIST])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.stack.is_empty());
}

// ----- Changeling Outcast -------------------------------------------------

#[test]
fn changeling_outcast_neither_blocks_nor_is_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CHANGELING_OUTCAST, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, CHANGELING_OUTCAST])
        .build();
    let outcast = bf(&s, P0, &CHANGELING_OUTCAST);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let theirs = bf(&s, P1, &CHANGELING_OUTCAST);
    assert!(s.characteristics(outcast).unwrap().has_subtype("Zombie"));
    let s = to_declare_blockers(&attack(&s, P0, &[outcast, bears], P1));
    assert!(try_declare_blocks(&s, P1, &[(giant, outcast)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(theirs, bears)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_ok());
}

// ----- Cordial Vampire ----------------------------------------------------

/// Any creature dying counts, whoever controlled it; only your Vampires
/// grow.
#[test]
fn cordial_vampire_grows_your_vampires() {
    let s = Scenario::new()
        .battlefield(P0, &[CORDIAL_VAMPIRE, CHANGELING_OUTCAST, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS, CHANGELING_OUTCAST])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let t = cast_it(&s, &SHOCK, vec![Target::Object(lions)]);
    assert_eq!(plus(&t, bf(&t, P0, &CORDIAL_VAMPIRE)), 1);
    assert_eq!(plus(&t, bf(&t, P0, &CHANGELING_OUTCAST)), 1);
    assert_eq!(plus(&t, bf(&t, P0, &GRIZZLY_BEARS)), 0);
    assert_eq!(plus(&t, bf(&t, P1, &CHANGELING_OUTCAST)), 0);
}

/// Dying with other creatures, it triggers for each of them and itself.
#[test]
fn cordial_vampire_triggers_for_each_creature_dying_with_it() {
    let s = Scenario::new()
        .battlefield(P0, &[CORDIAL_VAMPIRE, GRIZZLY_BEARS, VENOMOUS_CHANGELING])
        .battlefield(P0, &[SNOW_COVERED_SWAMP, SNOW_COVERED_SWAMP])
        .hand(P0, &[DEAD_OF_WINTER])
        .mana(P0, ManaType::Black, 3)
        .build();
    // The 1/3 changeling lives at -1/1 and is a Vampire.
    let s = cast_it(&s, &DEAD_OF_WINTER, vec![]);
    let changeling = bf(&s, P0, &VENOMOUS_CHANGELING);
    assert_eq!(plus(&s, changeling), 2);
}

// ----- Dead of Winter -----------------------------------------------------

#[test]
fn dead_of_winter_spares_snow_creatures_and_fixes_x() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SNOW_COVERED_SWAMP, SNOW_COVERED_SWAMP, SWAMP, ICEHIDE_GOLEM],
        )
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS, SNOW_COVERED_SWAMP])
        .hand(P0, &[DEAD_OF_WINTER, SNOW_COVERED_SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let golem = bf(&s, P0, &ICEHIDE_GOLEM);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast_it(&s, &DEAD_OF_WINTER, vec![]);
    // Two lands and the Golem: X is 3.
    assert_eq!(pt(&s, golem), (2, 2));
    assert_eq!(pt(&s, angel), (1, 1));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    // X doesn't follow the snow permanents.
    let s = play_land(&s, P0, &SNOW_COVERED_SWAMP);
    assert_eq!(pt(&s, angel), (1, 1));
}

// ----- Defile -------------------------------------------------------------

#[test]
fn defile_counts_your_swamps() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, FOREST])
        .battlefield(P1, &[SERRA_ANGEL, SWAMP])
        .hand(P0, &[DEFILE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast_it(&s, &DEFILE, vec![Target::Object(angel)]);
    assert_eq!(pt(&s, angel), (1, 1));
}

// ----- Dregscape Sliver ---------------------------------------------------

#[test]
fn dregscape_sliver_gives_slivers_in_your_graveyard_unearth() {
    let s = Scenario::new()
        .battlefield(P0, &[DREGSCAPE_SLIVER])
        .graveyard(P0, &[MUSCLE_SLIVER, GRIZZLY_BEARS])
        .graveyard(P1, &[MUSCLE_SLIVER])
        .mana(P0, ManaType::Black, 2)
        .build();
    let has_unearth = |s: &GameState, id: ObjectId| {
        let c = s.characteristics(id).unwrap();
        c.abilities.contains(&Ability::unearth("{2}"))
    };
    let sliver = s.find_in_graveyard(P0, &MUSCLE_SLIVER).unwrap();
    assert!(has_unearth(&s, sliver));
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!has_unearth(&s, bears));
    let theirs = s.find_in_graveyard(P1, &MUSCLE_SLIVER).unwrap();
    assert!(!has_unearth(&s, theirs));
    let s = use_text(&s, sliver, "Unearth", vec![]);
    let sliver = bf(&s, P0, &MUSCLE_SLIVER);
    assert!(s.has_keyword(sliver, Keyword::Haste));
    let s = through_end_step(&s);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Its own unearth works from the graveyard; what it grants doesn't.
#[test]
fn dregscape_sliver_unearths_itself_but_grants_nothing_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[DREGSCAPE_SLIVER, MUSCLE_SLIVER])
        .mana(P0, ManaType::Black, 2)
        .build();
    let muscle = s.find_in_graveyard(P0, &MUSCLE_SLIVER).unwrap();
    let c = s.characteristics(muscle).unwrap();
    assert!(!c.abilities.contains(&Ability::unearth("{2}")));
    let dregscape = s.find_in_graveyard(P0, &DREGSCAPE_SLIVER).unwrap();
    let s = use_text(&s, dregscape, "Unearth", vec![]);
    assert!(s.find_on_battlefield(P0, &DREGSCAPE_SLIVER).is_some());
}

// ----- Endling ------------------------------------------------------------

#[test]
fn endling_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[ENDLING])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let e = bf(&s, P0, &ENDLING);
    let s = use_text(&s, e, "menace", vec![]);
    assert!(s.has_keyword(e, Keyword::Menace));
    let s = use_text(&s, e, "deathtouch", vec![]);
    assert!(s.has_keyword(e, Keyword::Deathtouch));
    let s = use_text(&s, e, "undying", vec![]);
    let pumped = use_text(&s, e, "+1/-1", vec![]);
    assert_eq!(pt(&option(&pumped, P0, 1), e), (2, 4));
    let s = option(&pumped, P0, 0);
    assert_eq!(pt(&s, e), (4, 2));
    let s = cast_it(&s, &SHOCK, vec![Target::Object(e)]);
    let back = bf(&s, P0, &ENDLING);
    assert_ne!(back, e);
    assert_eq!(plus(&s, back), 1);
    assert_eq!(pt(&s, back), (4, 4));
}

// ----- Feaster of Fools ---------------------------------------------------

/// It can devour the creatures that convoked it.
#[test]
fn feaster_of_fools_devours_what_convoked_it() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .hand(P0, &[FEASTER_OF_FOOLS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let payment = Payment {
        additional: vec![AdditionalCost::Convoke(bears.clone())],
        ..Payment::from_pool()
    };
    let s = settle(&cast(&s, P0, &FEASTER_OF_FOOLS, vec![], payment));
    let s = settle(&choose(&s, P0, bears));
    let feaster = bf(&s, P0, &FEASTER_OF_FOOLS);
    assert_eq!(pt(&s, feaster), (7, 7));
    assert!(s.has_keyword(feaster, Keyword::Flying));
}

// ----- First-Sphere Gargantua ---------------------------------------------

#[test]
fn first_sphere_gargantua_unearths_and_draws() {
    let s = Scenario::new()
        .graveyard(P0, &[FIRST_SPHERE_GARGANTUA])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let card = s.find_in_graveyard(P0, &FIRST_SPHERE_GARGANTUA).unwrap();
    let s = use_text(&s, card, "Unearth", vec![]);
    assert_eq!((s.player(P0).hand.len(), s.player(P0).life), (1, 19));
    let gargantua = bf(&s, P0, &FIRST_SPHERE_GARGANTUA);
    assert!(s.has_keyword(gargantua, Keyword::Haste));
}

// ----- Force of Despair ---------------------------------------------------

/// Free on the opponent's turn only; destroys what entered this turn.
#[test]
fn force_of_despair_is_free_on_their_turn() {
    let position = |active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .hand(P0, &[FORCE_OF_DESPAIR, MOB, SHOCK])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P1, &[SAVANNAH_LIONS])
            .mana(P1, ManaType::White, 1)
            .build()
    };
    let pitch = |s: &GameState, card: &OracleId| Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: vec![AdditionalCost::Exile(s.find_in_hand(P0, card).unwrap())],
        ..Payment::default()
    };
    let s = position(P0);
    assert!(try_cast(&s, P0, &FORCE_OF_DESPAIR, vec![], pitch(&s, &MOB)).is_err());
    let s = position(P1);
    let s = resolve_top(&cast(&s, P1, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let s = act(&s, GameAction::pass(P1));
    let red = pitch(&s, &SHOCK);
    assert!(try_cast(&s, P0, &FORCE_OF_DESPAIR, vec![], red).is_err());
    let s = settle(&cast(&s, P0, &FORCE_OF_DESPAIR, vec![], pitch(&s, &MOB)));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

// ----- Gluttonous Slug ----------------------------------------------------

#[test]
fn gluttonous_slug_evolves() {
    let s = Scenario::new()
        .battlefield(P0, &[GLUTTONOUS_SLUG])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let slug = bf(&s, P0, &GLUTTONOUS_SLUG);
    assert!(s.has_keyword(slug, Keyword::Menace));
    let s = cast_it(&s, &GRIZZLY_BEARS, vec![]);
    assert_eq!(pt(&s, slug), (1, 4));
}

// ----- Headless Specter ---------------------------------------------------

#[test]
fn headless_specter_needs_an_empty_hand() {
    for (mine, left) in [(vec![], 1), (vec![SHOCK], 2)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HEADLESS_SPECTER])
            .hand(P0, &mine)
            .unknown_hand(P1, 2)
            .build();
        let specter = bf(&s, P0, &HEADLESS_SPECTER);
        let s = settle(&hit_unblocked(&s, specter));
        assert_eq!(s.player(P1).life, 18);
        assert_eq!(s.player(P1).hand.len(), left);
    }
}

// ----- Mind Rake ----------------------------------------------------------

#[test]
fn mind_rake_one_player_or_overloaded_every_player() {
    let s = Scenario::new()
        .hand(P0, &[MIND_RAKE, SHOCK, OPT])
        .hand(P1, &[SHOCK, OPT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let one = cast_it(&s, &MIND_RAKE, vec![Target::Player(P1)]);
    assert_eq!(one.player(P1).hand.len(), 0);
    assert_eq!(one.player(P0).hand.len(), 2);
    // Overloaded, you discard too.
    let all = cast_for(&s, &MIND_RAKE, AlternativeCost::Overload);
    assert_eq!(all.player(P1).hand.len(), 0);
    assert_eq!(all.player(P0).hand.len(), 0);
}

// ----- Mob ----------------------------------------------------------------

#[test]
fn mob_can_be_convoked() {
    let s = Scenario::new()
        .battlefield(P0, &[VENOMOUS_CHANGELING, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MOB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let payment = Payment {
        additional: vec![AdditionalCost::Convoke(vec![
            bf(&s, P0, &VENOMOUS_CHANGELING),
            bf(&s, P0, &GRIZZLY_BEARS),
        ])],
        ..Payment::from_pool()
    };
    let s = settle(&cast(&s, P0, &MOB, vec![Target::Object(giant)], payment));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

// ----- Plague Engineer ----------------------------------------------------

#[test]
fn plague_engineer_shrinks_their_creatures_of_the_type() {
    let s = Scenario::new()
        .hand(P0, &[PLAGUE_ENGINEER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&name(&cast_it(&s, &PLAGUE_ENGINEER, vec![]), P0, "Bear"));
    assert_eq!(pt(&s, mine), (2, 2));
    assert_eq!(pt(&s, theirs), (1, 1));
    assert_eq!(pt(&s, giant), (3, 3));
}

// ----- Putrid Goblin ------------------------------------------------------

#[test]
fn putrid_goblin_persists_once() {
    let s = Scenario::new()
        .battlefield(P0, &[PUTRID_GOBLIN, SLING_GANG_LIEUTENANT])
        .build();
    let gang = bf(&s, P0, &SLING_GANG_LIEUTENANT);
    let feed = |s: &GameState| {
        let goblin = bf(s, P0, &PUTRID_GOBLIN);
        let i = ability_index(s, gang, "Sacrifice a Goblin");
        let paid = sacrificing(goblin);
        settle(&activate(s, P0, gang, i, vec![Target::Player(P1)], paid).unwrap())
    };
    let s = feed(&s);
    assert_eq!(pt(&s, bf(&s, P0, &PUTRID_GOBLIN)), (1, 1));
    let s = feed(&s);
    assert!(s.find_on_battlefield(P0, &PUTRID_GOBLIN).is_none());
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

// ----- Rank Officer -------------------------------------------------------

#[test]
fn rank_officer_trades_a_card_for_a_zombie() {
    let s = Scenario::new()
        .hand(P0, &[RANK_OFFICER, SHOCK, OPT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let asked = cast_it(&s, &RANK_OFFICER, vec![]);
    let shock = asked.find_in_hand(P0, &SHOCK).unwrap();
    let paid = settle(&choose(&asked, P0, vec![shock]));
    assert!(paid.find_in_graveyard(P0, &SHOCK).is_some());
    assert_eq!(paid.permanents_controlled_by(P0).len(), 2);
    let zombie = *paid.battlefield.last().unwrap();
    assert_eq!(pt(&paid, zombie), (2, 2));
    assert!(paid.characteristics(zombie).unwrap().has_subtype("Zombie"));
    let declined = settle(&choose(&asked, P0, vec![]));
    assert_eq!(declined.player(P0).hand.len(), 2);
    assert_eq!(declined.permanents_controlled_by(P0).len(), 1);
}

#[test]
fn rank_officer_exiles_a_creature_card_to_drain() {
    let s = Scenario::new()
        .battlefield(P0, &[RANK_OFFICER])
        .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Black, 2)
        .build();
    let officer = bf(&s, P0, &RANK_OFFICER);
    let i = ability_index(&s, officer, "Each opponent loses");
    let exiling = |card: &OracleId| Payment {
        additional: vec![AdditionalCost::Exile(
            s.find_in_graveyard(P0, card).unwrap(),
        )],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, officer, i, vec![], exiling(&SHOCK)).is_err());
    let s = settle(&activate(&s, P0, officer, i, vec![], exiling(&GRIZZLY_BEARS)).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
}

// ----- Ransack the Lab ----------------------------------------------------

#[test]
fn ransack_the_lab_keeps_one_of_three() {
    let s = Scenario::new()
        .hand(P0, &[RANSACK_THE_LAB])
        .library(P0, &[SHOCK, OPT, FOREST, SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let opt = find_in_library(&s, P0, &OPT).unwrap();
    let s = settle(&choose(
        &cast_it(&s, &RANSACK_THE_LAB, vec![]),
        P0,
        vec![opt],
    ));
    assert!(s.find_in_hand(P0, &OPT).is_some());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Return from Extinction ---------------------------------------------

#[test]
fn return_from_extinction_wants_a_shared_creature_type() {
    let s = Scenario::new()
        .hand(P0, &[RETURN_FROM_EXTINCTION])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, VENOMOUS_CHANGELING])
        .mana(P0, ManaType::Black, 2)
        .build();
    let in_yard = |card: &OracleId| Target::Object(s.find_in_graveyard(P0, card).unwrap());
    let card = s.find_in_hand(P0, &RETURN_FROM_EXTINCTION).unwrap();
    let mode = |mode: usize, targets: Vec<Target>| {
        let action = GameAction::cast(P0, card)
            .mode(Some(mode))
            .targets(targets)
            .payment(Payment::from_pool());
        apply(&s, action.build(), &ApplyFlags::NONE)
    };
    let (bears, giant) = (in_yard(&GRIZZLY_BEARS), in_yard(&HILL_GIANT));
    let changeling = in_yard(&VENOMOUS_CHANGELING);
    assert!(mode(1, vec![bears, giant]).is_err());
    assert!(mode(1, vec![bears]).is_err(), "two targets");
    let one = settle(&mode(0, vec![giant]).unwrap());
    assert_eq!(one.player(P0).hand.len(), 1);
    let two = settle(&mode(1, vec![giant, changeling]).unwrap());
    assert_eq!(two.player(P0).hand.len(), 2);
    assert!(two.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Sadistic Obsession -------------------------------------------------

#[test]
fn sadistic_obsession_gives_the_creature_the_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SADISTIC_OBSESSION])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast_it(&s, &SADISTIC_OBSESSION, vec![Target::Object(bears)]);
    let s = use_text(&s, bears, "-1/-1 counter", vec![Target::Object(giant)]);
    assert_eq!(pt(&s, giant), (2, 2));
    assert!(s.object(bears).unwrap().tapped);
}

// ----- Shatter Assumptions ------------------------------------------------

#[test]
fn shatter_assumptions_colorless_nonland_or_multicolored() {
    let s = Scenario::new()
        .hand(P0, &[SHATTER_ASSUMPTIONS])
        .hand(P1, &[SHOCK, SWAMP, ICEHIDE_GOLEM, LIGHTNING_HELIX])
        .mana(P0, ManaType::Black, 3)
        .build();
    let them = vec![Target::Player(P1)];
    let cast = |mode| {
        let s = cast_mode(
            &s,
            P0,
            &SHATTER_ASSUMPTIONS,
            them.clone(),
            Payment::from_pool(),
            Some(mode),
        );
        settle(&s)
    };
    let colorless = cast(0);
    assert_eq!(colorless.player(P1).hand.len(), 3);
    assert!(colorless.find_in_graveyard(P1, &ICEHIDE_GOLEM).is_some());
    let gold = cast(1);
    assert_eq!(gold.player(P1).hand.len(), 3);
    assert!(gold.find_in_graveyard(P1, &LIGHTNING_HELIX).is_some());
}

// ----- Silumgar Scavenger -------------------------------------------------

/// The exploited creature's death gives haste; another's only the counter.
#[test]
fn silumgar_scavenger_gains_haste_for_what_it_exploited() {
    let s = Scenario::new()
        .hand(P0, &[SILUMGAR_SCAVENGER, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let paid = Payment::from_pool();
    let asked = settle(&cast(&s, P0, &SILUMGAR_SCAVENGER, vec![], paid));
    let scavenger = bf(&asked, P0, &SILUMGAR_SCAVENGER);
    let s = settle(&choose(&asked, P0, vec![bears]));
    assert_eq!(plus(&s, scavenger), 1);
    assert!(s.has_keyword(scavenger, Keyword::Haste));

    let s = settle(&choose(&asked, P0, vec![]));
    assert_eq!(plus(&s, scavenger), 0);
    let s = cast_it(&s, &SHOCK, vec![Target::Object(lions)]);
    assert_eq!(plus(&s, scavenger), 1);
    assert!(!s.has_keyword(scavenger, Keyword::Haste));
}

/// Another creature exploited it: that isn't this one exploiting.
#[test]
fn silumgar_scavenger_ignores_anothers_exploit() {
    let s = Scenario::new()
        .hand(P0, &[SILUMGAR_SCAVENGER])
        .battlefield(P0, &[SILUMGAR_SCAVENGER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let old = bf(&s, P0, &SILUMGAR_SCAVENGER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast_it(&s, &SILUMGAR_SCAVENGER, vec![]);
    let s = settle(&choose(&s, P0, vec![bears]));
    assert_eq!(plus(&s, old), 1);
    assert!(!s.has_keyword(old, Keyword::Haste));
}

// ----- Sling-Gang Lieutenant ----------------------------------------------

#[test]
fn sling_gang_lieutenant_can_throw_itself() {
    let s = Scenario::new()
        .hand(P0, &[SLING_GANG_LIEUTENANT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast_it(&s, &SLING_GANG_LIEUTENANT, vec![]);
    assert_eq!(s.permanents_controlled_by(P0).len(), 4);
    let gang = bf(&s, P0, &SLING_GANG_LIEUTENANT);
    let i = ability_index(&s, gang, "Sacrifice a Goblin");
    let them = vec![Target::Player(P1)];
    let bear = sacrificing(bears);
    assert!(activate(&s, P0, gang, i, them.clone(), bear).is_err());
    let s = settle(&activate(&s, P0, gang, i, them, sacrificing(gang)).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
}

// ----- Smiting Helix ------------------------------------------------------

#[test]
fn smiting_helix_flashes_back_for_red_and_white() {
    let s = Scenario::new()
        .graveyard(P0, &[SMITING_HELIX])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let card = s.find_in_graveyard(P0, &SMITING_HELIX).unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = settle(&cast_from(&s, P0, card, vec![Target::Player(P1)], payment).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 17));
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

// ----- Throatseeker -------------------------------------------------------

#[test]
fn throatseeker_gives_unblocked_attacking_ninjas_lifelink() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THROATSEEKER, NINJA_OF_THE_NEW_MOON, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let seeker = bf(&s, P0, &THROATSEEKER);
    let ninja = bf(&s, P0, &NINJA_OF_THE_NEW_MOON);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let attacking = attack(&s, P0, &[seeker, ninja, bears], P1);
    assert!(
        !attacking.has_keyword(seeker, Keyword::Lifelink),
        "neither blocked nor unblocked yet"
    );
    let s = blocked(&s, &[seeker, ninja, bears], &[(giant, ninja)]);
    assert!(s.has_keyword(seeker, Keyword::Lifelink));
    assert!(!s.has_keyword(ninja, Keyword::Lifelink));
    assert!(!s.has_keyword(bears, Keyword::Lifelink));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 15));
}

// ----- Umezawa's Charm ----------------------------------------------------

#[test]
fn umezawas_charm_modes() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[UMEZAWAS_CHARM])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let mode = |mode, targets| {
        let paid = Payment::from_pool();
        settle(&cast_mode(
            &s,
            P0,
            &UMEZAWAS_CHARM,
            targets,
            paid,
            Some(mode),
        ))
    };
    assert_eq!(pt(&mode(0, vec![Target::Object(bears)]), bears), (4, 4));
    assert_eq!(pt(&mode(1, vec![Target::Object(bears)]), bears), (1, 1));
    assert_eq!(mode(2, vec![]).player(P0).life, 22);
}

// ----- Undead Augur -------------------------------------------------------

/// Itself and each other Zombie of yours dying with it.
#[test]
fn undead_augur_triggers_for_each_zombie_dying_with_it() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                UNDEAD_AUGUR,
                CHANGELING_OUTCAST,
                GRIZZLY_BEARS,
                SNOW_COVERED_SWAMP,
            ],
        )
        .battlefield(P0, &[SNOW_COVERED_SWAMP])
        .battlefield(P1, &[UNDEAD_AUGUR])
        .hand(P0, &[DEAD_OF_WINTER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast_it(&s, &DEAD_OF_WINTER, vec![]);
    assert_eq!((s.player(P0).hand.len(), s.player(P0).life), (2, 18));
    assert_eq!((s.player(P1).hand.len(), s.player(P1).life), (1, 19));
}

// ----- Warteye Witch ------------------------------------------------------

#[test]
fn warteye_witch_scries_for_your_creatures() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[WARTEYE_WITCH, GRIZZLY_BEARS])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .library(P0, &[FOREST, SWAMP])
            .hand(P0, &[SHOCK])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    for (player, card, scries) in [
        (P0, &GRIZZLY_BEARS, true),
        (P0, &WARTEYE_WITCH, true),
        (P1, &SAVANNAH_LIONS, false),
    ] {
        let s = position();
        let it = Target::Object(bf(&s, player, card));
        let s = cast_it(&s, &SHOCK, vec![it]);
        assert!(s.find_in_graveyard(player, card).is_some());
        assert_eq!(
            matches!(s.pending, Some(Decision::EffectChoice { .. })),
            scries
        );
    }
}

// ----- Yawgmoth, Thran Physician ------------------------------------------

#[test]
fn yawgmoth_sacrifices_with_or_without_a_target() {
    let s = Scenario::new()
        .battlefield(P0, &[YAWGMOTH_THRAN_PHYSICIAN, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .build();
    let yawgmoth = bf(&s, P0, &YAWGMOTH_THRAN_PHYSICIAN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, yawgmoth, "Pay 1 life");
    let with = |targets, victim| activate(&s, P0, yawgmoth, i, targets, sacrificing(victim));
    assert!(with(vec![], yawgmoth).is_err(), "another creature");
    let t = settle(&with(vec![], bears).unwrap());
    assert_eq!((t.player(P0).life, t.player(P0).hand.len()), (19, 1));
    let t = settle(&with(vec![Target::Object(giant)], bears).unwrap());
    assert_eq!(pt(&t, giant), (2, 2));
    assert_eq!(t.player(P0).hand.len(), 1);
    // A target gone before it resolves: no card either (608.2b).
    let t = settle(&with(vec![Target::Object(bears)], bears).unwrap());
    assert_eq!(t.player(P0).hand.len(), 0);
}

#[test]
fn yawgmoth_discards_to_proliferate() {
    let s = Scenario::new()
        .battlefield(P0, &[YAWGMOTH_THRAN_PHYSICIAN])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::MinusOneMinusOne, 1)
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Black, 2)
        .build();
    let yawgmoth = bf(&s, P0, &YAWGMOTH_THRAN_PHYSICIAN);
    let giant = bf(&s, P1, &HILL_GIANT);
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let i = ability_index(&s, yawgmoth, "Proliferate");
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(shock)],
        ..Payment::from_pool()
    };
    let s = settle(&activate(&s, P0, yawgmoth, i, vec![], payment).unwrap());
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(pt(&s, giant), (1, 1));
}

#[test]
fn yawgmoth_has_protection_from_humans() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[YAWGMOTH_THRAN_PHYSICIAN])
        .battlefield(P1, &[FIRST_SPHERE_GARGANTUA, ELITE_VANGUARD])
        .build();
    let yawgmoth = bf(&s, P0, &YAWGMOTH_THRAN_PHYSICIAN);
    let human = bf(&s, P1, &ELITE_VANGUARD);
    let horror = bf(&s, P1, &FIRST_SPHERE_GARGANTUA);
    let s = to_declare_blockers(&attack(&s, P0, &[yawgmoth], P1));
    assert!(try_declare_blocks(&s, P1, &[(human, yawgmoth)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(horror, yawgmoth)]).is_ok());
}
