//! Behaviour tests for the black Morningtide (MOR) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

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

fn answer_targets(s: &GameState, p: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, p, targets)
    } else {
        s.clone()
    }
}

/// Passes priority until a decision is pending or the stack is empty.
fn pass_until_decision(s: &GameState) -> GameState {
    let mut s = s.clone();
    while s.pending.is_none() && !s.stack.is_empty() {
        s = act(&s, GameAction::pass(s.priority.unwrap()));
    }
    s
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// Bitterblossom: at the beginning of your upkeep, you lose 1 life and
/// create a 1/1 black Faerie Rogue token with flying.
#[test]
fn bitterblossom_drains_you_and_makes_a_faerie() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[BITTERBLOSSOM])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    assert!(
        s.characteristics(bf(&s, P0, &BITTERBLOSSOM))
            .unwrap()
            .has_subtype("Faerie")
    );
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 19);
    let token = s
        .permanents()
        .find(|o| o.card.name == "Faerie Rogue Token")
        .expect("a token")
        .id;
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(1)));
    assert!(s.has_keyword(token, Keyword::Flying));
}

/// Blightsoil Druid: {T}, pay 1 life: add {G}.
#[test]
fn blightsoil_druid_pays_life_for_green() {
    let s = Scenario::new().battlefield(P0, &[BLIGHTSOIL_DRUID]).build();
    let d = bf(&s, P0, &BLIGHTSOIL_DRUID);
    let s = activate(&s, P0, d, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(s.player(P0).life, 19);
}

/// Fendeep Summoner: {T}: up to two target Swamps each become 3/5 Treefolk
/// Warrior creatures until end of turn (zero, one or two targets).
#[test]
fn fendeep_summoner_animates_swamps() {
    let s = Scenario::new()
        .battlefield(P0, &[FENDEEP_SUMMONER, SWAMP, SWAMP, FOREST])
        .build();
    let f = bf(&s, P0, &FENDEEP_SUMMONER);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let forest = bf(&s, P0, &FOREST);
    let i = ability_index(&s, f, "target Swamps");
    assert!(
        activate(
            &s,
            P0,
            f,
            i,
            vec![Target::Object(forest)],
            Payment::default()
        )
        .is_err(),
        "a Forest isn't a Swamp"
    );
    let s = settle(
        &activate(
            &s,
            P0,
            f,
            i,
            vec![Target::Object(swamps[0]), Target::Object(swamps[1])],
            Payment::default(),
        )
        .unwrap(),
    );
    for swamp in swamps {
        let c = s.characteristics(swamp).unwrap();
        assert!(c.is_creature() && c.has_subtype("Treefolk") && c.has_subtype("Swamp"));
        assert_eq!((s.power(swamp), s.toughness(swamp)), (Some(3), Some(5)));
    }
}

/// Fendeep Summoner: it may target no Swamps at all.
#[test]
fn fendeep_summoner_may_target_zero_swamps() {
    let s = Scenario::new().battlefield(P0, &[FENDEEP_SUMMONER]).build();
    let f = bf(&s, P0, &FENDEEP_SUMMONER);
    let i = ability_index(&s, f, "target Swamps");
    let s = settle(&activate(&s, P0, f, i, vec![], Payment::default()).unwrap());
    assert!(s.object(f).unwrap().tapped);
}

/// Festercreep: enters with a +1/+1 counter; {1}{B}, remove it: all other
/// creatures get -1/-1 until end of turn.
#[test]
fn festercreep_shrinks_every_other_creature() {
    let s = Scenario::new()
        .hand(P0, &[FESTERCREEP])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, CURSECATCHER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = settle(&cast(&s, P0, &FESTERCREEP, vec![], Payment::from_pool()));
    let f = bf(&s, P0, &FESTERCREEP);
    assert_eq!((s.power(f), s.toughness(f)), (Some(1), Some(1)));
    let i = ability_index(&s, f, "All other creatures");
    let s = settle(&activate(&s, P0, f, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bf(&s, P0, &GRIZZLY_BEARS)), Some(1));
    assert_eq!(s.power(bf(&s, P1, &HILL_GIANT)), Some(2));
    assert!(s.find_in_graveyard(P1, &CURSECATCHER).is_some(), "1/1 dies");
}

/// Final-Sting Faerie: flying; when it enters, destroy target creature that
/// was dealt damage this turn.
#[test]
fn final_sting_faerie_destroys_a_damaged_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[FINAL_STING_FAERIE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    // The Bears are damaged, and die of it; the Giant isn't.
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&cast(
        &s,
        P0,
        &FINAL_STING_FAERIE,
        vec![],
        Payment::from_pool(),
    ));
    // Nothing damaged is left (the Giant wasn't hurt): no legal target.
    let r = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(giant)],
        },
        &ApplyFlags::NONE,
    );
    assert!(r.is_err(), "undamaged creatures aren't legal targets");
}

/// Final-Sting Faerie: it can destroy a creature that was dealt damage and
/// still has it.
#[test]
fn final_sting_faerie_hits_a_creature_that_survived_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[FINAL_STING_FAERIE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &FINAL_STING_FAERIE,
        vec![],
        Payment::from_pool(),
    ));
    let s = answer_targets(&s, P0, vec![Target::Object(angel)]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Frogtosser Banneret: haste; Goblin spells and Rogue spells you cast cost
/// {1} less (once for a spell that's both).
#[test]
fn frogtosser_banneret_discounts_goblin_and_rogue_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[FROGTOSSER_BANNERET])
        .hand(P0, &[PRICKLY_BOGGART, SCUZZBACK_SCRAPPER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &FROGTOSSER_BANNERET), Keyword::Haste));
    // Squeaking Pie Sneak ({1}{B}, a Goblin Rogue) costs {B}; not {B} minus 2.
    let s3 = Scenario::new()
        .battlefield(P0, &[FROGTOSSER_BANNERET])
        .hand(P0, &[SPIDERWIG_BOGGART])
        .mana(P0, ManaType::Black, 2)
        .build();
    assert!(
        try_cast(&s3, P0, &SPIDERWIG_BOGGART, vec![], Payment::from_pool()).is_ok(),
        "{{2}}{{B}} costs {{1}}{{B}}"
    );
    let s4 = Scenario::new()
        .battlefield(P0, &[FROGTOSSER_BANNERET])
        .hand(P0, &[SPIDERWIG_BOGGART])
        .mana(P0, ManaType::Black, 1)
        .build();
    assert!(try_cast(&s4, P0, &SPIDERWIG_BOGGART, vec![], Payment::from_pool()).is_err());
}

/// Maralen of the Mornsong: players can't draw cards; at each player's draw
/// step, that player loses 3 life and searches for a card.
#[test]
fn maralen_replaces_each_players_draw_with_a_tutor() {
    let s = Scenario::new()
        .battlefield(P0, &[MARALEN_OF_THE_MORNSONG])
        .library(P0, &[FOREST, ISLAND, GRIZZLY_BEARS])
        .unknown_library(P1, 5)
        .step(Step::Upkeep)
        .build();
    let s = advance_until(&s, |s| {
        s.pending.is_some() || (s.turn.step == Step::Draw && !s.stack.is_empty())
    });
    let s = pass_until_decision(&s);
    let target = s.player(P0).library[2];
    let s = choose(&s, P0, vec![target]);
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(
        s.object(s.player(P0).hand[0]).unwrap().card.name,
        "Grizzly Bears"
    );
}

/// Maralen of the Mornsong: nobody can draw (a draw spell does nothing).
#[test]
fn maralen_stops_all_drawing() {
    let s = Scenario::new()
        .battlefield(P0, &[MARALEN_OF_THE_MORNSONG])
        .hand(P0, &[FLOW_OF_IDEAS])
        .battlefield(P0, &[ISLAND, ISLAND])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = settle(&cast(&s, P0, &FLOW_OF_IDEAS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Moonglove Changeling: {B}: gains deathtouch until end of turn.
#[test]
fn moonglove_changeling_gains_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[MOONGLOVE_CHANGELING])
        .mana(P0, ManaType::Black, 1)
        .build();
    let m = bf(&s, P0, &MOONGLOVE_CHANGELING);
    assert!(!s.has_keyword(m, Keyword::Deathtouch));
    let i = ability_index(&s, m, "gains deathtouch");
    let s = settle(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(m, Keyword::Deathtouch));
}

/// Offalsnout: flash; when it leaves the battlefield, exile target card from
/// a graveyard; evoke {B}.
#[test]
fn offalsnout_evoked_exiles_a_graveyard_card() {
    let s = Scenario::new()
        .graveyard(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[OFFALSNOUT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bear = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &OFFALSNOUT,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Evoke),
            ..Payment::from_pool()
        },
    );
    let s = pass_until_decision(&resolve_top(&s));
    let s = answer_targets(&s, P0, vec![Target::Object(bear)]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &OFFALSNOUT).is_some());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
    );
}

/// Oona's Blackguard: flying; other Rogues you control enter with an extra
/// +1/+1 counter; a creature with a +1/+1 counter that deals combat damage
/// to a player makes that player discard.
#[test]
fn oonas_blackguard_counters_rogues_and_discards() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OONAS_BLACKGUARD])
        .hand(P1, &[GRIZZLY_BEARS])
        .build();
    let g = bf(&s, P0, &OONAS_BLACKGUARD);
    assert!(s.has_keyword(g, Keyword::Flying));
    let s = attack(&s, P0, &[g], P1);
    // No +1/+1 counter on the Blackguard itself: no discard.
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Oona's Blackguard: another Rogue enters with a +1/+1 counter.
#[test]
fn oonas_blackguard_gives_rogues_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[OONAS_BLACKGUARD])
        .hand(P0, &[PRICKLY_BOGGART])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &PRICKLY_BOGGART,
        vec![],
        Payment::from_pool(),
    ));
    let boggart = bf(&s, P0, &PRICKLY_BOGGART);
    assert_eq!(
        s.object(boggart)
            .unwrap()
            .counters
            .get(&CounterKind::PlusOnePlusOne),
        Some(&1)
    );
    assert_eq!(s.power(boggart), Some(2));
}

/// Oona's Blackguard: a creature with a +1/+1 counter that deals combat
/// damage to a player makes that player discard a card.
#[test]
fn oonas_blackguard_makes_a_player_discard_for_a_countered_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OONAS_BLACKGUARD, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P1, &[OPT])
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        !s.stack.is_empty() || s.turn.step == Step::EndOfCombat
    });
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P1).hand.len(), 0, "the lone card was discarded");
}

/// Pack's Disdain: choose a creature type; target creature gets -1/-1 for
/// each permanent of that type you control.
#[test]
fn packs_disdain_counts_permanents_of_the_chosen_type() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                PRICKLY_BOGGART,
                SCUZZBACK_SCRAPPER,
                BOGGART_FORAGER,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[PACKS_DISDAIN])
        .mana(P0, ManaType::Black, 2)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PACKS_DISDAIN,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Goblin");
    // Three Goblins (Prickly Boggart, Scuzzback Scrapper, Boggart Forager).
    assert!(
        s.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        "3/3 gets -3/-3"
    );
}

/// Prickly Boggart: fear.
#[test]
fn prickly_boggart_has_fear() {
    let s = Scenario::new().battlefield(P0, &[PRICKLY_BOGGART]).build();
    assert!(s.has_keyword(bf(&s, P0, &PRICKLY_BOGGART), Keyword::Fear));
}

/// Scarblade Elite: {T}, exile an Assassin card from your graveyard: destroy
/// target creature.
#[test]
fn scarblade_elite_exiles_an_assassin_to_destroy() {
    let s = Scenario::new()
        .battlefield(P0, &[SCARBLADE_ELITE])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[FINAL_STING_FAERIE, GRIZZLY_BEARS])
        .build();
    let e = bf(&s, P0, &SCARBLADE_ELITE);
    let giant = bf(&s, P1, &HILL_GIANT);
    let faerie = s.find_in_graveyard(P0, &FINAL_STING_FAERIE).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, e, "Exile an Assassin card");
    let pay = |c| Payment {
        additional: vec![AdditionalCost::Exile(c)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, e, i, vec![Target::Object(giant)], pay(bears)).is_err());
    let s = settle(&activate(&s, P0, e, i, vec![Target::Object(giant)], pay(faerie)).unwrap());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Stenchskipper: flying; at the beginning of the end step, if you control no
/// Goblins, sacrifice it.
#[test]
fn stenchskipper_needs_a_goblin_at_the_end_step() {
    for (extra, survives) in [(&[][..], false), (&[PRICKLY_BOGGART][..], true)] {
        let s = Scenario::new()
            .step(Step::EndOfCombat)
            .battlefield(P0, &[STENCHSKIPPER])
            .battlefield(P0, extra)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
        let s = settle(&s);
        assert_eq!(
            s.find_on_battlefield(P0, &STENCHSKIPPER).is_some(),
            survives
        );
    }
}

/// Stenchskipper: it triggers at each end step, the opponent's too.
#[test]
fn stenchskipper_triggers_at_every_end_step() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::EndOfCombat)
        .battlefield(P0, &[STENCHSKIPPER])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &STENCHSKIPPER).is_some());
}

/// Violet Pall: destroy target nonblack creature; you create a 1/1 black
/// Faerie Rogue token with flying.
#[test]
fn violet_pall_destroys_a_nonblack_creature_and_makes_a_faerie() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, ASHENMOOR_COHORT])
        .hand(P0, &[VIOLET_PALL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let cohort = bf(&s, P1, &ASHENMOOR_COHORT);
    assert!(
        try_cast(
            &s,
            P0,
            &VIOLET_PALL,
            vec![Target::Object(cohort)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &VIOLET_PALL,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(
        count_named(&s, P0, "Faerie Rogue Token"),
        1,
        "the caster gets the token"
    );
    assert_eq!(count_named(&s, P1, "Faerie Rogue Token"), 0);
}

/// Runs P0's upkeep with `top` on their library and answers the kinship
/// trigger's two "may"s: `look`, then `reveal` (when asked).
fn kinship_upkeep(
    kin: &OracleId,
    top: &OracleId,
    extra: &[OracleId],
    look: bool,
    reveal: bool,
) -> (GameState, bool) {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, std::slice::from_ref(kin))
        .battlefield(P0, extra)
        .library(P0, &[top.clone(), FOREST, ISLAND])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .hand(P1, &[GRIZZLY_BEARS])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && (!s.stack.is_empty() || s.pending.is_some())
    });
    let mut s = s;
    let mut asked_reveal = false;
    let mut answered = 0;
    for _ in 0..8 {
        if matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            })
        ) {
            let yes = if answered == 0 {
                look
            } else {
                asked_reveal = true;
                reveal
            };
            answered += 1;
            s = option(&s, P0, usize::from(yes));
        } else if !s.stack.is_empty() {
            s = act(&s, GameAction::pass(s.priority.unwrap()));
        } else {
            break;
        }
    }
    (s, asked_reveal)
}

/// Nightshade Schemers (kinship): a shared type lets you reveal for 2 life loss.
#[test]
fn nightshade_schemers_kinship_drains_two() {
    let (s, asked) = kinship_upkeep(&NIGHTSHADE_SCHEMERS, &CURSECATCHER, &[], true, true);
    assert!(asked);
    assert_eq!(s.player(P1).life, 18);
    let (s, asked) = kinship_upkeep(&NIGHTSHADE_SCHEMERS, &CURSECATCHER, &[], true, false);
    assert!(asked && s.player(P1).life == 20, "declined");
    let (s, asked) = kinship_upkeep(&NIGHTSHADE_SCHEMERS, &GRIZZLY_BEARS, &[], true, true);
    assert!(!asked && s.player(P1).life == 20, "no shared type");
}

/// Squeaking Pie Grubfellows (kinship): the opponent discards a card.
#[test]
fn squeaking_pie_grubfellows_kinship_discards() {
    let (s, asked) = kinship_upkeep(
        &SQUEAKING_PIE_GRUBFELLOWS,
        &PRICKLY_BOGGART,
        &[],
        true,
        true,
    );
    assert!(asked);
    let s = if s.pending.is_some() {
        choose(&s, P1, vec![s.player(P1).hand[0]])
    } else {
        s
    };
    assert_eq!(s.player(P1).hand.len(), 0);
    let (s, asked) = kinship_upkeep(&SQUEAKING_PIE_GRUBFELLOWS, &GRIZZLY_BEARS, &[], true, true);
    assert!(!asked && s.player(P1).hand.len() == 1, "no shared type");
}

/// `attacker` (P0's) attacks P1 unblocked; the state in the postcombat
/// main phase with `mana` added to P0's pool, `hand` in hand.
fn prowl_after_combat(attacker: &OracleId, hand: &[OracleId], mana: ManaType, n: u32) -> GameState {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, std::slice::from_ref(attacker))
            .hand(P0, hand)
            .library(P0, &[SWAMP, SWAMP, ISLAND, ISLAND, ISLAND])
            .unknown_library(P1, 5)
            .build(),
    );
    let a = s.find_on_battlefield(P0, attacker).unwrap();
    let s = attack(&s, P0, &[a], P1);
    let mut s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    s.players[0].mana_pool.add(mana, n);
    s
}

fn prowled() -> Payment {
    let mut p = Payment::from_pool();
    p.alternative = Some(AlternativeCost::Printed);
    p
}

/// Morsel Theft: prowled, it also draws a card; cast for its mana cost it
/// doesn't.
#[test]
fn morsel_theft_prowl_draws() {
    let s = prowl_after_combat(&STINKDRINKER_BANDIT, &[MORSEL_THEFT], ManaType::Black, 2);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MORSEL_THEFT,
        vec![Target::Player(P1)],
        prowled(),
    ));
    assert_eq!(
        s.player(P1).life,
        13,
        "4 combat (Stinkdrinker pumps itself) + 3"
    );
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Stinkdrinker Bandit: an unblocked Rogue gets +2/+1 (itself here).
#[test]
fn stinkdrinker_bandit_pumps_unblocked_rogues() {
    let s = prowl_after_combat(&STINKDRINKER_BANDIT, &[], ManaType::Black, 0);
    assert_eq!(s.player(P1).life, 16);
}

/// Bitterblossom ruling: the life loss is mandatory and not a payment: at 1
/// life you lose it and still get the token.
#[test]
fn bitterblossom_at_one_life_still_makes_the_token() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .life(P0, 1)
        .battlefield(P0, &[BITTERBLOSSOM])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.active_player == P0 && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 0);
    assert_eq!(count_named(&s, P0, "Faerie Rogue Token"), 1);
}

/// Fendeep Summoner ruling: an animated Swamp is subject to summoning
/// sickness, and can't be tapped for mana the turn it arrived.
#[test]
fn fendeep_summoner_animated_new_swamp_is_summoning_sick() {
    let s = Scenario::new()
        .battlefield(P0, &[FENDEEP_SUMMONER])
        .hand(P0, &[SWAMP])
        .build();
    let s = play_land(&s, P0, &SWAMP);
    let swamp = bf(&s, P0, &SWAMP);
    let f = bf(&s, P0, &FENDEEP_SUMMONER);
    let i = ability_index(&s, f, "target Swamps");
    let s = settle(
        &activate(
            &s,
            P0,
            f,
            i,
            vec![Target::Object(swamp)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.characteristics(swamp).unwrap().is_creature());
    assert!(
        activate_for_mana(&s, P0, swamp, 0, Payment::default(), ManaType::Black).is_err(),
        "a creature that hasn't been under your control since the turn began"
    );
}

/// Maralen ruling: the trigger works on the opponent's draw step too (they
/// lose 3 and tutor), and an empty library loses nobody the game.
#[test]
fn maralen_works_on_the_opponents_draw_step_and_empty_library() {
    let s = Scenario::new()
        .active_player(P0)
        .step(Step::End)
        .battlefield(P0, &[MARALEN_OF_THE_MORNSONG])
        .unknown_library(P0, 5)
        .library(P1, &[FOREST, GRIZZLY_BEARS])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1
            && s.turn.step == Step::Draw
            && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = pass_until_decision(&s);
    let bears = s.player(P1).library[1];
    let s = choose(&s, P1, vec![bears]);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P1).hand.len(), 1);
    // Empty library: loses 3, no search, doesn't lose the game.
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[MARALEN_OF_THE_MORNSONG])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw && !s.stack.is_empty());
    let s = settle(&pass_until_decision(&s));
    assert_eq!(s.player(P0).life, 17);
    assert!(s.player(P0).library.is_empty());
}

/// Pack's Disdain ruling: counts every permanent of the chosen type, kindred
/// ones included.
#[test]
fn packs_disdain_counts_kindred_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[BITTERBLOSSOM])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[PACKS_DISDAIN])
        .mana(P0, ManaType::Black, 2)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PACKS_DISDAIN,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Faerie");
    assert_eq!(s.power(giant), Some(2), "Bitterblossom is a Faerie: -1/-1");
}

/// Stenchskipper ruling: the intervening "if" is rechecked on resolution: a
/// Goblin that arrives in response keeps it.
#[test]
fn stenchskipper_stays_if_a_goblin_arrives_in_response() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield(P0, &[STENCHSKIPPER])
        .hand(P0, &[MISCHIEVOUS_SNEAKLING])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = Scenario::new().mana(P0, ManaType::Black, 2).add_to(&s);
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &MISCHIEVOUS_SNEAKLING,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &STENCHSKIPPER).is_some());
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Warren Weirding: target player sacrifices a creature of their choice; if
/// it was a Goblin, that player creates two Goblin Rogues with haste.
#[test]
fn warren_weirding_pays_out_for_a_sacrificed_goblin() {
    let s = Scenario::new()
        .battlefield(P1, &[WEIRDING_SHAMAN, GRIZZLY_BEARS])
        .hand(P0, &[WARREN_WEIRDING])
        .mana(P0, ManaType::Black, 2)
        .build();
    let goblin = bf(&s, P1, &WEIRDING_SHAMAN);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &WARREN_WEIRDING,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // They choose which to sacrifice: the Goblin.
    let s = settle(&choose(&s, P1, vec![goblin]));
    let rogues = tokens_named(&s, P1, "Goblin Rogue Token");
    assert_eq!(rogues.len(), 2, "the target player gets the tokens");
    assert!(rogues.iter().all(|r| s.has_keyword(*r, Keyword::Haste)));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let _ = bear;
}

/// Warren Weirding: sacrificing a non-Goblin makes no tokens.
#[test]
fn warren_weirding_gives_nothing_for_a_non_goblin() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[WARREN_WEIRDING])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &WARREN_WEIRDING,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(tokens_named(&s, P1, "Goblin Rogue Token").is_empty());
    assert!(tokens_named(&s, P0, "Goblin Rogue Token").is_empty());
}

/// Warren Weirding: a Kindred Goblin sorcery.
#[test]
fn warren_weirding_is_a_kindred_goblin() {
    let s = Scenario::new().hand(P0, &[WARREN_WEIRDING]).build();
    let id = s.find_in_hand(P0, &WARREN_WEIRDING).unwrap();
    assert!(s.characteristics(id).unwrap().has_subtype("Goblin"));
}

/// Weed-Pruner Poplar: at your upkeep, target creature other than it gets
/// -1/-1 until end of turn (mandatory, even your own).
#[test]
fn weed_pruner_poplar_shrinks_a_creature_each_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[WEED_PRUNER_POPLAR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let poplar = bf(&s, P0, &WEED_PRUNER_POPLAR);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let mut s = advance_until(&s, |s| {
        s.turn.active_player == P0 && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let r = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(poplar)],
        },
        &ApplyFlags::NONE,
    );
    assert!(r.is_err(), "not itself");
    s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = settle(&s);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(1), Some(1)));
}

/// Weirding Shaman: {3}{B}, sacrifice a Goblin: two Goblin Rogue tokens (it
/// may sacrifice itself).
#[test]
fn weirding_shaman_sacrifices_a_goblin_for_two_rogues() {
    let s = Scenario::new()
        .battlefield(P0, &[WEIRDING_SHAMAN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let w = bf(&s, P0, &WEIRDING_SHAMAN);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, w, "Sacrifice a Goblin");
    let pay = |o| Payment {
        additional: vec![AdditionalCost::Sacrifice(o)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, w, i, vec![], pay(bear)).is_err(),
        "not a Goblin"
    );
    let s = settle(&activate(&s, P0, w, i, vec![], pay(w)).unwrap());
    assert_eq!(tokens_named(&s, P0, "Goblin Rogue Token").len(), 2);
    assert!(s.find_in_graveyard(P0, &WEIRDING_SHAMAN).is_some());
}

/// Earwig Squad: prowled, its enters trigger targets the opponent;
/// cast for its mana cost, nothing triggers.
#[test]
fn earwig_squad_searches_only_when_prowled() {
    let s = prowl_after_combat(&STINKDRINKER_BANDIT, &[EARWIG_SQUAD], ManaType::Black, 5);
    let prowl = resolve_top(&cast(&s, P0, &EARWIG_SQUAD, vec![], prowled()));
    let prowl = answer_targets(&prowl, P0, vec![Target::Player(P1)]);
    assert_eq!(prowl.stack.len(), 1, "the trigger");
    let plain = resolve_top(&cast(&s, P0, &EARWIG_SQUAD, vec![], Payment::from_pool()));
    assert!(plain.stack.is_empty() && plain.pending.is_none());
}

/// Auntie's Snitch: in the graveyard, it returns to hand when a Rogue of
/// P0's deals combat damage to a player.
#[test]
fn aunties_snitch_returns_when_a_rogue_connects() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[STINKDRINKER_BANDIT])
            .graveyard(P0, &[AUNTIES_SNITCH])
            .library(P0, &[SWAMP; 3])
            .library(P1, &[SWAMP; 3])
            .build(),
    );
    let a = s.find_on_battlefield(P0, &STINKDRINKER_BANDIT).unwrap();
    let s = attack(&s, P0, &[a], P1);
    let mut s = advance_until(&s, |s| {
        s.pending.is_some() || s.turn.step == Step::PostcombatMain
    });
    for _ in 0..6 {
        match s.pending.as_ref().map(|d| d.player()) {
            None => break,
            // No blocks.
            Some(P1) => {
                s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
            }
            // "You may return this card": yes.
            Some(_) => s = option(&s, P0, 1),
        }
        s = advance_until(&s, |s| {
            s.pending.is_some() || s.turn.step == Step::PostcombatMain
        });
    }
    assert!(s.find_in_hand(P0, &AUNTIES_SNITCH).is_some());
}

/// Noggin Whack: P1 reveals three cards, P0 picks two, P1 discards them.
#[test]
fn noggin_whack_discards_two_of_three_revealed() {
    let s = Scenario::new()
        .hand(P0, &[NOGGIN_WHACK])
        .hand(P1, &[SWAMP, ISLAND, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NOGGIN_WHACK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let three: Vec<ObjectId> = s.player(P1).hand.iter().take(3).copied().collect();
    let s = choose(&s, P1, three.clone());
    let s = choose(&s, P0, three[..2].to_vec());
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// Answers a clash: both players keep their revealed card on top (APNAP).
fn keep_tops(s: &GameState) -> GameState {
    option(&option(s, P0, 0), P1, 0)
}

/// Pulling Teeth: a won clash makes the target player discard two cards,
/// otherwise one.
#[test]
fn pulling_teeth_discards_two_on_a_won_clash() {
    for (mine, left) in [(SERRA_ANGEL, 1), (FOREST, 2)] {
        let s = Scenario::new()
            .hand(P0, &[PULLING_TEETH])
            .hand(P1, &[ISLAND, ISLAND, ISLAND])
            .library(P0, &[mine])
            .library(P1, &[ISLAND])
            .mana(P0, ManaType::Black, 2)
            .build();
        let s = keep_tops(&resolve_top(&cast(
            &s,
            P0,
            &PULLING_TEETH,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )));
        let s = if s.pending.is_some() {
            let hand = s.player(P1).hand.clone();
            choose(&s, P1, hand[..3 - left].to_vec())
        } else {
            s
        };
        assert_eq!(s.player(P1).hand.len(), left);
    }
}

/// Revive the Fallen: returns a creature card from any graveyard to its
/// owner's hand; a won clash returns the spell too.
#[test]
fn revive_the_fallen_returns_a_creature_and_itself() {
    let s = Scenario::new()
        .hand(P0, &[REVIVE_THE_FALLEN])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = keep_tops(&resolve_top(&cast(
        &s,
        P0,
        &REVIVE_THE_FALLEN,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &REVIVE_THE_FALLEN).is_some());
}
