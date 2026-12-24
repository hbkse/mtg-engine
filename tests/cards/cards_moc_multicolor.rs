//! Behaviour tests for the multicolor March of the Machine Commander (MOC)
//! cards, each checked against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;
use mtg_engine::cards::token_ids;
use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// `player`'s permanents with this name.
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .collect()
}

fn made(id: &OracleId) -> CardDefinition {
    cards::token(id).unwrap()
}

fn convoke(ids: Vec<ObjectId>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Convoke(ids)],
        ..Payment::default()
    }
}

fn refuses(s: &GameState, action: GameAction) -> bool {
    apply(s, action, &ApplyFlags::NONE).is_err()
}

fn targets(player: PlayerId, ids: &[ObjectId]) -> GameAction {
    GameAction::ChooseTargets {
        player,
        targets: ids.iter().map(|id| Target::Object(*id)).collect(),
    }
}

/// Passes until something needs an answer or is on the stack.
fn to_trigger(s: &GameState) -> GameState {
    advance_until(s, |s| !s.stack.is_empty() || s.pending.is_some())
}

/// Begin the Invasion: up to X battle cards with different names, put onto
/// the battlefield.
#[test]
fn begin_the_invasion_finds_battles_with_different_names() {
    let (segovia, dominaria) = (
        INVASION_OF_SEGOVIA_CAETUS_SEA_TYRANT_OF_SEGOVIA,
        INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER,
    );
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BEGIN_THE_INVASION])
        .library(
            P0,
            &[
                segovia.clone(),
                segovia.clone(),
                dominaria.clone(),
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let card = s.find_in_hand(P0, &BEGIN_THE_INVASION).unwrap();
    let cast = |x: u32| {
        let action = GameAction::cast(P0, card)
            .x(x)
            .payment(Payment::from_pool());
        resolve_top(&act(&s, action.build()))
    };
    let library = s.player(P0).library.clone();
    let pick = |ids: &[usize]| GameAction::ChooseObjects {
        player: P0,
        objects: ids.iter().map(|i| library[*i]).collect(),
    };
    assert!(refuses(&cast(1), pick(&[0, 2])), "at most X");
    let two = cast(2);
    assert!(refuses(&two, pick(&[0, 1])), "the same name twice");
    assert!(refuses(&two, pick(&[3])), "not a battle");
    let s = act(&two, pick(&[0, 2]));
    bf(&s, P0, &segovia);
    bf(&s, P0, &dominaria);
}

/// Bright-Palm, Soul Awakener: doubles the +1/+1 counters on target
/// creature, which creatures with power 2 or less can't block.
#[test]
fn bright_palm_doubles_counters_and_slips_past_small_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BRIGHT_PALM_SOUL_AWAKENER, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 3)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let palm = bf(&s, P0, &BRIGHT_PALM_SOUL_AWAKENER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[palm, bears], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus(&s, bears), 6);
    let s = to_declare_blockers(&s);
    let (small, big) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    assert!(try_declare_blocks(&s, P1, &[(small, bears)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(small, palm)]).is_ok());
    assert!(try_declare_blocks(&s, P1, &[(big, bears)]).is_ok());
}

/// Brimaz, Blight of Oreskos: incubates once for a Phyrexian creature or
/// artifact creature spell, and not for a plain creature or artifact.
#[test]
fn brimaz_incubates_for_phyrexians_and_artifact_creatures() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BRIMAZ_BLIGHT_OF_ORESKOS])
        .hand(
            P0,
            &[
                MASTER_SPLICER,
                ORNITHOPTER,
                GRIZZLY_BEARS,
                LEONIN_SCIMITAR,
                PHYREXIAN_WALKER,
            ],
        )
        .build();
    for (card, triggers) in [
        (&MASTER_SPLICER, 1),
        (&ORNITHOPTER, 1),
        (&PHYREXIAN_WALKER, 1),
        (&GRIZZLY_BEARS, 0),
        (&LEONIN_SCIMITAR, 0),
    ] {
        let s = cast(&s, P0, card, vec![], Payment::from_pool());
        assert_eq!(s.stack.len(), 1 + triggers, "{card}");
        if *card == MASTER_SPLICER {
            let s = resolve_top(&s);
            assert_eq!(plus(&s, named(&s, P0, "Incubator Token")[0]), 4);
        }
    }
}

/// Brimaz: proliferates at each end step if a Phyrexian died under your
/// control this turn; otherwise it doesn't trigger.
#[test]
fn brimaz_proliferates_if_a_phyrexian_died() {
    for (victim, triggers) in [(&MASTER_SPLICER, true), (&GRIZZLY_BEARS, false)] {
        let s = Scenario::new()
            .battlefield(
                P0,
                &[BRIMAZ_BLIGHT_OF_ORESKOS, MASTER_SPLICER, GRIZZLY_BEARS],
            )
            .counters(
                P0,
                &BRIMAZ_BLIGHT_OF_ORESKOS,
                CounterKind::PlusOnePlusOne,
                1,
            )
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let brimaz = bf(&s, P0, &BRIMAZ_BLIGHT_OF_ORESKOS);
        let target = vec![Target::Object(bf(&s, P0, victim))];
        let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, target, Payment::from_pool()));
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        assert_eq!(!s.stack.is_empty(), triggers, "{victim}");
        if triggers {
            let s = choose_targets(&resolve_top(&s), P0, vec![Target::Object(brimaz)]);
            assert_eq!(plus(&s, brimaz), 2);
        }
    }
}

/// Cutthroat Negotiator: a tapped Treasure for you for each nonland card
/// revealed, whoever's; then each player draws.
#[test]
fn cutthroat_negotiator_parleys() {
    for (yours, theirs, treasures) in [
        (&SHOCK, &SHOCK, 2),
        (&FOREST, &SHOCK, 1),
        (&FOREST, &FOREST, 0),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[CUTTHROAT_NEGOTIATOR])
            .library(P0, &[yours.clone(), FOREST])
            .library(P1, &[theirs.clone(), FOREST])
            .step(Step::DeclareAttackers)
            .build();
        let orc = bf(&s, P0, &CUTTHROAT_NEGOTIATOR);
        let s = resolve_top(&attack(&s, P0, &[orc], P1));
        let made = named(&s, P0, "Treasure Token");
        assert_eq!(made.len(), treasures);
        assert!(made.iter().all(|id| s.object(*id).unwrap().tapped));
        assert!(named(&s, P1, "Treasure Token").is_empty());
        assert!(s.find_in_hand(P0, yours).is_some());
        assert!(s.find_in_hand(P1, theirs).is_some());
    }
}

/// Elenda and Azor: pay {X}{W}{U}{B} for X cards; at any end step, 4 life
/// for a Vampire Knight per card drawn this turn.
#[test]
fn elenda_and_azor_draw_x_and_make_a_knight_for_each_card() {
    let s = Scenario::new()
        .battlefield(P0, &[ELENDA_AND_AZOR, PLAINS, ISLAND, SWAMP, SWAMP, SWAMP])
        .unknown_library(P0, 9)
        .build();
    let lord = bf(&s, P0, &ELENDA_AND_AZOR);
    let lands: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| *id != lord)
        .collect();
    let s = resolve_top(&attack(&at_declare_attackers(&s), P0, &[lord], P1));
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).library.len(), 9);
    let s = pay(&s, P0, Some(Payment::tap(&lands)));
    assert_eq!(s.player(P0).library.len(), 7);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert!(named(&declined, P0, "Vampire Knight Token").is_empty());
    let s = pay(&s, P0, Some(Payment::default()));
    assert_eq!(s.player(P0).life, 16);
    let knights = named(&s, P0, "Vampire Knight Token");
    assert_eq!(knights.len(), 2);
    assert!(s.has_keyword(knights[0], Keyword::Lifelink));
}

/// Flockchaser Phantom: after it attacks, the next spell you cast this turn
/// has convoke (an attacking creature could pay too), the one after not.
#[test]
fn flockchaser_phantom_gives_the_next_spell_convoke() {
    let s = Scenario::new()
        .battlefield(P0, &[FLOCKCHASER_PHANTOM, GOBLIN_PIKER, GOBLIN_PIKER])
        .hand(P0, &[SHOCK, SHOCK])
        .step(Step::DeclareAttackers)
        .build();
    let goblins = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.oracle_id == Some(GOBLIN_PIKER))
        .collect::<Vec<_>>();
    let phantom = bf(&s, P0, &FLOCKCHASER_PHANTOM);
    let shock =
        |s: &GameState, id| try_cast(s, P0, &SHOCK, vec![Target::Player(P1)], convoke(vec![id]));
    let s = attack(&s, P0, &[phantom], P1);
    assert!(shock(&s, goblins[0]).is_err());
    let s = resolve_top(&s);
    let s = resolve_top(&shock(&s, goblins[0]).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert!(shock(&s, goblins[1]).is_err());
}

/// Gimbal, Gremlin Prodigy: the Gremlin counts itself among the
/// Goro-Goro and Satoru: one Dragon however many creatures that entered
/// this turn connect, none for the others.
#[test]
fn goro_goro_and_satoru_rewards_creatures_that_entered_this_turn() {
    for fresh in [true, false] {
        let sc = plenty(Scenario::new(), P0).battlefield(P0, &[GORO_GORO_AND_SATORU, HILL_GIANT]);
        let s = match fresh {
            true => sc.hand(P0, &[GRIZZLY_BEARS, HILL_GIANT]).build(),
            false => sc.build(),
        };
        let mut attackers = s.permanents_controlled_by(P0);
        let mut s = s;
        if fresh {
            for card in [&GRIZZLY_BEARS, &HILL_GIANT] {
                s = play(&s, P0, card, vec![]);
            }
            let hasty = use_ability(&s, P0, &GORO_GORO_AND_SATORU, "haste", vec![]).unwrap();
            s = resolve_top(&hasty);
            attackers = s.permanents_controlled_by(P0);
        }
        let s = attack(&at_declare_attackers(&s), P0, &attackers, P1);
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        let dragons = named(&s, P0, "Dragon Spirit Token");
        assert_eq!(dragons.len(), usize::from(fresh));
        if fresh {
            assert_eq!(pt(&s, dragons[0]), (5, 5));
        }
    }
}

/// Kasla, the Broken Halo: a spell with convoke triggers it whether or not
/// creatures helped; its own casting doesn't.
#[test]
fn kasla_scries_and_draws_for_convoke_spells() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[KASLA_THE_BROKEN_HALO])
        .hand(P0, &[SIEGE_WURM, GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .build();
    let plain = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(plain.stack.len(), 1);
    let s = cast(&s, P0, &SIEGE_WURM, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&resolve_top(&s), P0, vec![forest]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Katilda and Lier: a Human spell gives an instant or sorcery card in your
/// graveyard flashback for its mana cost.
#[test]
fn katilda_and_lier_gives_flashback_for_a_human_spell() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[KATILDA_AND_LIER])
        .hand(P0, &[GLORY_SEEKER, GRIZZLY_BEARS])
        .graveyard(P0, &[SHOCK, HILL_GIANT])
        .build();
    let plain = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert!(plain.pending.is_none() && plain.stack.len() == 1);
    let s = cast(&s, P0, &GLORY_SEEKER, vec![], Payment::from_pool());
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    assert!(refuses(&s, targets(P0, &[giant])));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(shock)]));
    let paid = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = cast_from(&s, P0, shock, vec![Target::Player(P1)], paid).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    exiled(&s, &SHOCK);
}

/// Mistmeadow Vanisher: as it becomes tapped, up to one target nonland,
/// nontoken permanent is exiled until the next end step.
#[test]
fn mistmeadow_vanisher_blinks_until_the_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[MISTMEADOW_VANISHER])
        .battlefield(P1, &[SERRA_ANGEL, FOREST])
        .permanent(P1, made(&token_ids::TREASURE))
        .step(Step::DeclareAttackers)
        .build();
    let vanisher = bf(&s, P0, &MISTMEADOW_VANISHER);
    let s = attack(&s, P0, &[vanisher], P1);
    for no in [bf(&s, P1, &FOREST), named(&s, P1, "Treasure Token")[0]] {
        assert!(refuses(&s, targets(P0, &[no])));
    }
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(none.exile.is_empty());
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    exiled(&s, &SERRA_ANGEL);
    let s = through_end_step(&s);
    bf(&s, P1, &SERRA_ANGEL);
}

/// Moira and Teshar: a historic spell returns a nonland permanent card with
/// haste; it's exiled at the next end step, or if it would leave.
#[test]
fn moira_and_teshar_returns_a_permanent_for_a_historic_spell() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MOIRA_AND_TESHAR])
        .hand(P0, &[ORNITHOPTER, GRIZZLY_BEARS, LIGHTNING_BOLT])
        .graveyard(P0, &[HILL_GIANT, FOREST, SHOCK])
        .build();
    let plain = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert!(plain.pending.is_none() && plain.stack.len() == 1);
    let s = cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool());
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    assert!(refuses(&s, targets(P0, &[forest])));
    let s = resolve_top(&act(&s, targets(P0, &[giant])));
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(s.has_keyword(giant, Keyword::Haste));
    let s = resolve_stack(&s);
    let bolt = vec![Target::Object(giant)];
    let dead = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, bolt, Payment::from_pool()));
    exiled(&dead, &HILL_GIANT);
    let s = through_end_step(&s);
    exiled(&s, &HILL_GIANT);
}

/// Rashmi and Ragavan with this card on top of the opponent's library and
/// two artifacts: the first spell's trigger, resolved.
fn rashmi(top: &OracleId) -> GameState {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[RASHMI_AND_RAGAVAN, SOL_RING, LEONIN_SCIMITAR])
        .hand(P0, &[SHOCK, SHOCK])
        .library(P1, &[top.clone(), FOREST])
        .build();
    let shock = |s: &GameState| {
        cast(
            s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    let s = shock(&s);
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        _ => s,
    };
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Treasure Token").len(), 1);
    // The second spell this turn doesn't trigger it.
    if s.pending.is_none() {
        assert_eq!(shock(&s).stack.len(), s.stack.len() + 1);
    }
    s
}

/// Rashmi and Ragavan: free below the number of artifacts (three, with the
/// new Treasure); otherwise, or if declined, castable this turn for its
/// cost. A land stays exiled.
#[test]
fn rashmi_and_ragavan_casts_the_opponents_top_card() {
    // Mana value 2, less than 3.
    let s = rashmi(&GRIZZLY_BEARS);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let cast_free = resolve_stack(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    bf(&cast_free, P0, &GRIZZLY_BEARS);
    let declined = resolve_stack(&option(&s, P0, 0));
    assert!(cast_from(&declined, P0, bears, vec![], free()).is_err());
    let paid = cast_from(&declined, P0, bears, vec![], Payment::from_pool()).unwrap();
    bf(&resolve_top(&paid), P0, &GRIZZLY_BEARS);
    // Mana value 3, not less than 3.
    let s = rashmi(&CENTAUR_COURSER);
    assert!(s.pending.is_none());
    let card = exiled(&s, &CENTAUR_COURSER);
    let s = resolve_stack(&s);
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    bf(&resolve_top(&s), P0, &CENTAUR_COURSER);
    // A land.
    let s = resolve_stack(&rashmi(&ISLAND));
    let island = exiled(&s, &ISLAND);
    assert!(refuses(&s, GameAction::play_land(P0, island).build()));
}

/// Rashmi and Ragavan: not on another player's turn.
#[test]
fn rashmi_and_ragavan_needs_your_turn() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[RASHMI_AND_RAGAVAN])
        .hand(P0, &[SHOCK])
        .library(P1, &[GRIZZLY_BEARS])
        .active_player(P1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

/// Saint Traft and Rem Karolus: Human, Spirit, Angel, then nothing, as it
/// becomes tapped again and again; a convoke spell untaps it.
#[test]
fn saint_traft_and_rem_karolus_makes_a_different_token_each_time() {
    let mut s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SAINT_TRAFT_AND_REM_KAROLUS])
        .hand(P0, &[SIEGE_WURM, SIEGE_WURM, SIEGE_WURM, SIEGE_WURM])
        .build();
    let saint = bf(&s, P0, &SAINT_TRAFT_AND_REM_KAROLUS);
    let names = ["Human Token", "Spirit Token", "Angel Token"];
    for n in 1..=4usize {
        // Tapped for convoke: the tapping trigger waits for the cast.
        let paid = Payment {
            additional: vec![AdditionalCost::Convoke(vec![saint])],
            ..Payment::from_pool()
        };
        s = cast(&s, P0, &SIEGE_WURM, vec![], paid);
        assert!(s.object(saint).unwrap().tapped);
        assert_eq!(s.stack.len(), 3);
        s = resolve_stack(&s);
        assert!(!s.object(saint).unwrap().tapped);
        let counts = names.map(|name| named(&s, P0, name).len());
        assert_eq!(counts, [1, 2, 3].map(|t| usize::from(n >= t)), "{n}");
    }
    let angel = named(&s, P0, "Angel Token")[0];
    assert_eq!(pt(&s, angel), (4, 4));
}

/// Shalai and Hallar: that much damage, once for each creature you control
/// that gets counters.
#[test]
fn shalai_and_hallar_deals_as_much_as_the_counters() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SHALAI_AND_HALLAR, CONCLAVE_SLEDGE_CAPTAIN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[EMERGENT_WOODWURM, GUARDIAN_SCALELORD])
        .build();
    let captain = bf(&s, P0, &CONCLAVE_SLEDGE_CAPTAIN);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &EMERGENT_WOODWURM, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(captain)]));
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        _ => s,
    };
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 17);
    let s = play(&s, P0, &GUARDIAN_SCALELORD, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(theirs)]));
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Sidar Jabari of Zhalfir: attacking with a Knight loots (once), if Sidar
/// Jabari is on the battlefield as it resolves too; its combat damage
/// returns a Knight.
#[test]
fn sidar_jabari_loots_for_knights_and_returns_one() {
    let s = Scenario::new()
        .battlefield(P0, &[SIDAR_JABARI_OF_ZHALFIR, GRIZZLY_BEARS, WHITE_KNIGHT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .graveyard(P0, &[EXSANGUINATOR_CAVALRY, HILL_GIANT])
        .library(P0, &[FOREST, FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let (sidar, bears, knight) = (
        bf(&s, P0, &SIDAR_JABARI_OF_ZHALFIR),
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P0, &WHITE_KNIGHT),
    );
    assert!(attack(&s, P0, &[bears], P1).stack.is_empty());
    let s = attack(&s, P0, &[sidar, knight], P1);
    assert_eq!(s.stack.len(), 1);
    let bolt = vec![Target::Object(sidar)];
    let gone = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, bolt, Payment::from_pool()));
    let gone = resolve_top(&gone);
    assert_eq!(gone.player(P0).library.len(), 2);
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    assert!(refuses(&s, targets(P0, &[giant])));
    let cavalry = s.find_in_graveyard(P0, &EXSANGUINATOR_CAVALRY).unwrap();
    let s = resolve_top(&act(&s, targets(P0, &[cavalry])));
    bf(&s, P0, &EXSANGUINATOR_CAVALRY);
}

/// Sidar Jabari of Zhalfir: "if Sidar Jabari is in the command zone or on
/// the battlefield".
#[test]
fn sidar_jabari_loots_from_the_command_zone() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, WHITE_KNIGHT])
            .library(P0, &[FOREST, FOREST])
            .step(Step::DeclareAttackers)
    };
    let s = position()
        .command_zone(P0, &[SIDAR_JABARI_OF_ZHALFIR])
        .build();
    let (bears, knight) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &WHITE_KNIGHT));
    assert!(attack(&s, P0, &[bears], P1).stack.is_empty());
    // The only card in hand is the one drawn.
    let s = resolve_top(&attack(&s, P0, &[knight], P1));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let s = position().hand(P0, &[SIDAR_JABARI_OF_ZHALFIR]).build();
    let knight = bf(&s, P0, &WHITE_KNIGHT);
    assert!(attack(&s, P0, &[knight], P1).stack.is_empty(), "in hand");
}

/// Slimefoot and Squee: a Saproling as it enters; from the graveyard only,
/// a Saproling returns it and up to one other creature card, and an
/// illegal target stops both.
#[test]
fn slimefoot_and_squee_comes_back_with_a_friend() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SLIMEFOOT_AND_SQUEE])
        .build();
    let s = resolve_stack(&play(&s, P0, &SLIMEFOOT_AND_SQUEE, vec![]));
    let saproling = named(&s, P0, "Saproling Token")[0];
    let on_field = bf(&s, P0, &SLIMEFOOT_AND_SQUEE);
    let i = ability_index(&s, on_field, "Return this card");
    assert!(activate(&s, P0, on_field, i, vec![], sacrificing(saproling)).is_err());

    let s = plenty(Scenario::new(), P0)
        .permanent(P0, made(&token_ids::SAPROLING))
        .graveyard(P0, &[SLIMEFOOT_AND_SQUEE, GRIZZLY_BEARS, SHOCK])
        .hand(P1, &[CREMATE])
        .library(P1, &[FOREST, FOREST])
        .mana(P1, ManaType::Black, 1)
        .build();
    let card = s.find_in_graveyard(P0, &SLIMEFOOT_AND_SQUEE).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let saproling = named(&s, P0, "Saproling Token")[0];
    let go = |targets: Vec<Target>| activate(&s, P0, card, i, targets, sacrificing(saproling));
    assert!(go(vec![Target::Object(card)]).is_err(), "another card");
    let alone = resolve_top(&go(vec![]).unwrap());
    bf(&alone, P0, &SLIMEFOOT_AND_SQUEE);
    assert!(alone.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let both = go(vec![Target::Object(bears)]).unwrap();
    let returned = resolve_top(&both);
    bf(&returned, P0, &SLIMEFOOT_AND_SQUEE);
    bf(&returned, P0, &GRIZZLY_BEARS);
    // The target exiled in response.
    let s = act(&both, GameAction::pass(P0));
    let cremate = vec![Target::Object(bears)];
    let s = resolve_top(&cast(&s, P1, &CREMATE, cremate, Payment::from_pool()));
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &SLIMEFOOT_AND_SQUEE).is_some());
}

/// Vodalian Wave-Knight: one counter on each other Merfolk and/or Knight
/// for each card drawn, one that is both included.
#[test]
fn vodalian_wave_knight_grows_merfolk_and_knights() {
    let both = CardDefinition::creature(
        OracleId::from_static("test-moc-merfolk-knight"),
        "Test Merfolk Knight",
        "{1}",
        &["Merfolk", "Knight"],
        1,
        1,
    );
    let s = plenty(Scenario::new(), P0)
        .battlefield(
            P0,
            &[
                VODALIAN_WAVE_KNIGHT,
                WHITE_KNIGHT,
                MERFOLK_LOOTER,
                GRIZZLY_BEARS,
            ],
        )
        .permanent(P0, both)
        .battlefield(P1, &[WHITE_KNIGHT])
        .hand(P0, &[DIVINATION])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_stack(&play(&s, P0, &DIVINATION, vec![]));
    let mine = [
        &VODALIAN_WAVE_KNIGHT,
        &WHITE_KNIGHT,
        &MERFOLK_LOOTER,
        &GRIZZLY_BEARS,
    ];
    assert_eq!(mine.map(|c| plus(&s, bf(&s, P0, c))), [0, 2, 2, 0]);
    assert_eq!(plus(&s, named(&s, P0, "Test Merfolk Knight")[0]), 2);
    assert_eq!(plus(&s, bf(&s, P1, &WHITE_KNIGHT)), 0);
}

/// Wildfire Awakener: X Elementals, each dealing 1 damage to target player
/// Elenda and Azor: "at the beginning of each end step", the opponent's too.
#[test]
fn elenda_and_azor_ask_at_the_opponents_end_step_too() {
    let s = Scenario::new()
        .battlefield(P0, &[ELENDA_AND_AZOR])
        .active_player(P1)
        .step(Step::PostcombatMain)
        .build();
    let s = to_trigger(&s);
    assert_eq!((s.turn.step, s.turn.active_player), (Step::End, P1));
}

/// Gimbal, Gremlin Prodigy: the Gremlin counts itself among the
/// differently named artifact tokens.
#[test]
fn gimbal_counts_the_new_gremlin_too() {
    let s = Scenario::new()
        .battlefield(P0, &[GIMBAL_GREMLIN_PRODIGY, SOL_RING])
        .permanent(P0, made(&token_ids::TREASURE))
        .permanent(P0, made(&token_ids::TREASURE))
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = resolve_top(&s);
    let gremlin = named(&s, P0, "Gremlin Token");
    assert_eq!(gremlin.len(), 1);
    assert_eq!(pt(&s, gremlin[0]), (2, 2));
    assert!(s.has_keyword(gremlin[0], Keyword::Trample));
    assert!(!s.has_keyword(bf(&s, P0, &GIMBAL_GREMLIN_PRODIGY), Keyword::Trample));
}

/// Wildfire Awakener: X Elementals, each dealing 1 damage to target player
/// as it becomes tapped.
#[test]
fn wildfire_awakener_makes_x_elementals_that_burn_when_tapped() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WILDFIRE_AWAKENER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let card = s.find_in_hand(P0, &WILDFIRE_AWAKENER).unwrap();
    let action = GameAction::cast(P0, card)
        .x(2)
        .payment(Payment::from_pool());
    let s = resolve_stack(&act(&s, action.build()));
    let elementals = named(&s, P0, "Elemental Token");
    assert_eq!(elementals.len(), 2);
    assert_eq!(pt(&s, elementals[0]), (1, 1));
    let s = Scenario::new()
        .permanent(P0, s.object(elementals[0]).unwrap().card.as_ref().clone())
        .step(Step::DeclareAttackers)
        .build();
    let id = named(&s, P0, "Elemental Token")[0];
    let s = attack(&s, P0, &[id], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);
}
