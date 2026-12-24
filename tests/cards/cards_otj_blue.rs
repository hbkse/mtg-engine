//! Behaviour tests for the blue Outlaws of Thunder Junction (OTJ) cards:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// "{0}: Exile target card from a graveyard." (a test card that targets
/// graveyard cards).
fn grave_robber() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("Grave Robber"),
        "Grave Robber",
        "{1}",
        &["Rogue"],
        1,
        1,
    )
    .with_ability(Ability::activated(
        vec![],
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::exile(Objects::Target(0)),
    ))
}

fn is_surveil(s: &GameState) -> bool {
    matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    )
}

/// Marauding Sphinx: "Whenever you commit a crime, surveil 2. This ability
/// triggers only once each turn." Targeting an opponent is a crime; the
/// second crime of the turn doesn't trigger it again.
#[test]
fn marauding_sphinx_surveils_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[MARAUDING_SPHINX])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the bolt and the crime trigger");
    let s = resolve_top(&s);
    assert!(is_surveil(&s));
    let s = keep_all(&s);
    let s = advance_until(&s, |s| s.stack.is_empty());
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "once each turn");
}

/// Marauding Sphinx: targeting a permanent an opponent controls or a card
/// in an opponent's graveyard is a crime; your own creature or your own
/// graveyard isn't.
#[test]
fn marauding_sphinx_counts_what_opponents_control_and_their_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[MARAUDING_SPHINX, GRIZZLY_BEARS])
        .permanent(P0, grave_robber())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[ISLAND])
        .graveyard(P1, &[ISLAND])
        .library(P0, &[ISLAND, ISLAND])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let robber = s.find_on_battlefield_named(P0, "Grave Robber").unwrap();
    let bolt = |t| cast(&s, P0, &LIGHTNING_BOLT, vec![t], Payment::from_pool());
    assert_eq!(bolt(Target::Object(mine)).stack.len(), 1, "own creature");
    assert_eq!(
        bolt(Target::Object(theirs)).stack.len(),
        2,
        "their creature"
    );
    let rob = |p| {
        let card = s.find_in_graveyard(p, &ISLAND).unwrap();
        activate(
            &s,
            P0,
            robber,
            0,
            vec![Target::Object(card)],
            Payment::from_pool(),
        )
        .unwrap()
    };
    assert_eq!(rob(P0).stack.len(), 1, "own graveyard");
    assert_eq!(rob(P1).stack.len(), 2, "their graveyard");
}

/// Marauding Sphinx: a copy isn't cast, so copying your own bolt (which
/// targets your own spell) and the copy's opponent target commit no crime
/// after the first.
#[test]
fn marauding_sphinx_ignores_a_copy() {
    let s = Scenario::new()
        .battlefield(P0, &[MARAUDING_SPHINX])
        .library(P0, &[ISLAND, ISLAND])
        .hand(P0, &[LIGHTNING_BOLT, TWINCAST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    // Bolt yourself (no crime), then copy it toward the opponent.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let mut s = cast(
        &s,
        P0,
        &TWINCAST,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "your own spell: no crime");
    while !s.stack.is_empty() || s.pending.is_some() {
        assert!(!is_surveil(&s), "the copy commits no crime");
        s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!(s.player(P1).life, 17);
}

/// Slickshot Vault-Buster: "This creature gets +2/+0 as long as you've
/// committed a crime this turn."
#[test]
fn slickshot_vault_buster_gets_two_after_a_crime() {
    let s = Scenario::new()
        .battlefield(P0, &[SLICKSHOT_VAULT_BUSTER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let buster = s.find_on_battlefield(P0, &SLICKSHOT_VAULT_BUSTER).unwrap();
    assert_eq!(s.power(buster), Some(1));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.power(buster), Some(3), "as the spell is cast");
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.power(buster), Some(1), "only this turn");
}

/// Canyon Crab: "At the beginning of your end step, if you haven't cast a
/// spell from your hand this turn, draw a card, then discard a card."
#[test]
fn canyon_crab_loots_only_if_no_spell_was_cast_from_hand() {
    let run = |cast_spell: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[CANYON_CRAB])
            .hand(P0, &[LIGHTNING_BOLT, ISLAND])
            .library(P0, &[FOREST, FOREST, FOREST])
            .mana(P0, ManaType::Red, 1)
            .build();
        let s = if cast_spell {
            let s = cast(
                &s,
                P0,
                &LIGHTNING_BOLT,
                vec![Target::Player(P1)],
                Payment::from_pool(),
            );
            resolve_top(&s)
        } else {
            s
        };
        let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
        (s.stack.len(), s.player(P0).library.len())
    };
    assert_eq!(run(true), (0, 3), "a spell was cast from the hand");
    let (stack, library) = run(false);
    assert_eq!(stack, 1, "the trigger is on the stack");
    assert_eq!(library, 3);
    // Resolving it draws, then discards.
    let s = Scenario::new()
        .battlefield(P0, &[CANYON_CRAB])
        .hand(P0, &[ISLAND])
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![island]);
    assert_eq!(s.player(P0).library.len(), 2, "drew a card");
    assert_eq!(s.player(P0).graveyard.len(), 1, "discarded a card");
    assert_eq!(s.player(P0).hand.len(), 1);
}

fn plot_with(s: &GameState, card: ObjectId, ability: usize) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::plot(P0, card)
            .payment(Payment::from_pool())
            .ability(ability)
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Fblthp, Lost on the Range: "The top card of your library has plot. The
/// plot cost is equal to its mana cost. You may plot nonland cards from
/// the top of your library." The top card is plotted from the library for
/// its mana cost; the next card is then on top.
#[test]
fn fblthp_plots_the_top_card_of_the_library_for_its_mana_cost() {
    let s = Scenario::new()
        .battlefield(P0, &[FBLTHP_LOST_ON_THE_RANGE])
        .library(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.player(P0).library[0];
    let s = plot_with(&s, bears, 0).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let exiled = *s.exile.last().unwrap();
    assert_eq!(s.object(exiled).unwrap().card.name, "Grizzly Bears");
    assert_eq!(s.object(exiled).unwrap().plotted_turn, Some(1));
    assert_eq!(s.player(P0).library.len(), 2);
    // The bolt is on top now, with plot {R}.
    let bolt = s.player(P0).library[0];
    assert_eq!(
        mtg_engine::mechanics::plot::plot_costs(&s, P0, bolt),
        vec![Some(ManaCost::parse("{R}").unwrap())]
    );
    assert!(mtg_engine::mechanics::plot::plot_costs(&s, P0, s.player(P0).library[1]).is_empty());
}

/// Fblthp: a land on top has plot but can't be plotted ("nonland cards");
/// and a top card with its own plot may use either (Longhorn Sharpshooter:
/// its own {3}{R}, or its mana cost {2}{R}).
#[test]
fn fblthp_plots_only_nonland_cards_and_offers_both_plot_costs() {
    let s = Scenario::new()
        .battlefield(P0, &[FBLTHP_LOST_ON_THE_RANGE])
        .library(P0, &[FOREST])
        .build();
    let forest = s.player(P0).library[0];
    assert!(plot_with(&s, forest, 0).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[FBLTHP_LOST_ON_THE_RANGE])
        .library(P0, &[LONGHORN_SHARPSHOOTER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let top = s.player(P0).library[0];
    assert_eq!(
        mtg_engine::mechanics::plot::plot_costs(&s, P0, top),
        vec![
            Some(ManaCost::parse("{3}{R}").unwrap()),
            Some(ManaCost::parse("{2}{R}").unwrap())
        ]
    );
    assert!(
        plot_with(&s, top, 0).is_err(),
        "{{3}}{{R}} with {{R}}{{R}}{{R}}"
    );
    let s = plot_with(&s, top, 1).unwrap();
    // It became plotted: its own trigger.
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(resolve_top(&s).player(P1).life, 18);
}

// ----- helpers ---------------------------------------------------------------

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn tap_payment(creatures: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(creatures.to_vec())],
        ..Payment::from_pool()
    }
}

/// Activates the Mount's saddle ability tapping `saddlers` and resolves it.
fn saddle(s: &GameState, mount: ObjectId, saddlers: &[ObjectId]) -> GameState {
    let i = ability_index(s, mount, "Saddle");
    let s = activate(s, P0, mount, i, vec![], tap_payment(saddlers)).unwrap();
    resolve_top(&s)
}

/// The payment with the flashback alternative cost chosen.
fn flashback(payment: Payment) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..payment
    }
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

/// Whether a trigger's target choice naming `target` is refused.
fn rejects_target(s: &GameState, target: ObjectId) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(target)],
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn card_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    }
}

/// Plots the card from hand paying exactly `mana` of `color` (one less is
/// refused), checks it can't be cast the turn it was plotted, and casts it
/// without paying its mana cost on the controller's next turn. Returns the
/// state with that spell on the stack.
fn plot_then_cast_free(card: OracleId, color: ManaType, mana: u32) -> GameState {
    let build = |n: u32| {
        Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .library(P0, &[FOREST; 8])
            .library(P1, &[FOREST; 8])
            .mana(P0, color, n)
            .build()
    };
    let plot = |s: &GameState| {
        let c = s.find_in_hand(P0, &card).unwrap();
        apply(
            s,
            GameAction::plot(P0, c)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(plot(&build(mana - 1)).is_err(), "one mana short");
    let plotted = plot(&build(mana)).unwrap();
    let exiled_card = exiled(&plotted, &card);
    assert_eq!(plotted.object(exiled_card).unwrap().plotted_turn, Some(1));
    assert!(
        cast_from(&plotted, P0, exiled_card, vec![], free()).is_err(),
        "not the turn it was plotted"
    );
    let mut g = Game { s: plotted };
    g.advance_to(3, Step::PrecombatMain);
    g.act(GameAction::cast(P0, exiled_card).payment(free()).build());
    g.s
}

/// Attacks with `attacker` and runs to the combat damage step, stopping if a
/// trigger asks for targets.
fn hit_until_trigger(s: &GameState, attacker: ObjectId) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[attacker], P1);
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
            || (s.turn.step == Step::CombatDamage && s.priority.is_some())
    })
}

/// Archmage's Newt: "Whenever this creature deals combat damage to a player,
/// target instant or sorcery card in your graveyard gains flashback until end
/// of turn. The flashback cost is equal to its mana cost. That card gains
/// flashback {0} until end of turn instead if this creature is saddled."
#[test]
fn archmages_newt_gives_flashback_for_the_mana_cost() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHMAGES_NEWT, MOUNTAIN])
        .graveyard(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .graveyard(P1, &[SHOCK])
        .build();
    let newt = s.find_on_battlefield(P0, &ARCHMAGES_NEWT).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = hit_until_trigger(&s, newt);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    for bad in [
        s.find_in_graveyard(P0, &BEAR_CUB).unwrap(),
        s.find_in_graveyard(P1, &SHOCK).unwrap(),
    ] {
        assert!(
            rejects_target(&s, bad),
            "not an instant or sorcery of yours"
        );
    }
    let s = choose_targets(&s, P0, vec![Target::Object(bolt)]);
    let s = resolve_top(&s);
    // The flashback cost is its mana cost, {R}: nothing paid isn't enough.
    assert!(
        cast_from(
            &s,
            P0,
            bolt,
            vec![Target::Player(P1)],
            flashback(Payment::from_pool())
        )
        .is_err(),
        "flashback costs {{R}}"
    );
    let s = cast_from(
        &s,
        P0,
        bolt,
        vec![Target::Player(P1)],
        flashback(Payment::tap(&[mountain])),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 15, "2 from the Newt, 3 from the Bolt");
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none(), "exiled");
}

#[test]
fn archmages_newt_gives_flashback_zero_when_saddled() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHMAGES_NEWT, HILL_GIANT, MOUNTAIN])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .build();
    let newt = s.find_on_battlefield(P0, &ARCHMAGES_NEWT).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = saddle(&s, newt, &[giant]);
    let s = hit_until_trigger(&s, newt);
    let s = choose_targets(&s, P0, vec![Target::Object(bolt)]);
    let s = resolve_top(&s);
    // Flashback {0}: castable without paying anything.
    let s = cast_from(
        &s,
        P0,
        bolt,
        vec![Target::Player(P1)],
        flashback(Payment::from_pool()),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 15, "2 from the Newt, 3 from the Bolt");
}

/// Daring Thunder-Thief: "Flash. This creature enters tapped."
#[test]
fn daring_thunder_thief_has_flash_and_enters_tapped() {
    let s = Scenario::new()
        .step(Step::End)
        .hand(P0, &[DARING_THUNDER_THIEF])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DARING_THUNDER_THIEF,
        vec![],
        Payment::from_pool(),
    ));
    let thief = s
        .find_on_battlefield(P0, &DARING_THUNDER_THIEF)
        .expect("cast at instant speed");
    assert!(s.object(thief).unwrap().tapped);
    assert_eq!((s.power(thief), s.toughness(thief)), (Some(4), Some(4)));
}

/// Djinn of Fool's Fall: "Flying. Plot {3}{U}"
#[test]
fn djinn_of_fools_fall_can_be_plotted() {
    let s = plot_then_cast_free(DJINN_OF_FOOLS_FALL, ManaType::Blue, 4);
    let s = resolve_top(&s);
    let djinn = s.find_on_battlefield(P0, &DJINN_OF_FOOLS_FALL).unwrap();
    assert!(s.has_keyword(djinn, Keyword::Flying));
    assert_eq!((s.power(djinn), s.toughness(djinn)), (Some(4), Some(3)));
}

/// Double Down: "Whenever you cast an outlaw spell, copy that spell."
/// (Copies of permanent spells become tokens.)
#[test]
fn double_down_copies_only_your_outlaw_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[DOUBLE_DOWN])
        .hand(P0, &[OUTLAW_MEDIC, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 4)
        .build();
    // A Rogue: copied, the copy being a token.
    let after = resolve_all(&cast(&s, P0, &OUTLAW_MEDIC, vec![], Payment::from_pool()));
    let medics = after.find_all_on_battlefield(P0, &OUTLAW_MEDIC);
    assert_eq!(medics.len(), 2, "the spell and its copy");
    let tokens = medics
        .iter()
        .filter(|m| after.object(**m).unwrap().card.is_token)
        .count();
    assert_eq!(tokens, 1, "the copy is a token (707.10f)");
    // Not an outlaw: not copied.
    let after = resolve_all(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert_eq!(after.find_all_on_battlefield(P0, &SAVANNAH_LIONS).len(), 1);
}

/// Double Down's copy says nothing about new targets (rule 707.10): a copy
/// of a Kindred Rogue Aura spell enchants the same creature, with no choice.
#[test]
fn double_down_copy_keeps_the_originals_target() {
    let mut aura = CardDefinition::aura(
        OracleId::new("test-rogue-aura"),
        "Test Rogue Aura",
        "{0}",
        ObjectFilter::creature(),
    );
    aura.types.insert(0, CardType::Kindred);
    aura.subtypes = vec!["Rogue".into(), "Aura".into()];
    let s = Scenario::new()
        .battlefield(P0, &[DOUBLE_DOWN, SAVANNAH_LIONS])
        .card_in_hand(P0, aura)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let card = s.find_in_hand_named(P0, "Test Rogue Aura").unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.pending.is_none(), "no new targets are offered");
    assert_eq!(s.stack.len(), 2, "the copy above the spell");
    assert_eq!(s.stack[1].targets, vec![Target::Object(lions)]);
}

#[test]
fn double_down_ignores_an_opponents_outlaw_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DOUBLE_DOWN])
        .hand(P1, &[DARING_THUNDER_THIEF])
        .mana(P1, ManaType::Blue, 4)
        .build();
    let after = resolve_all(&cast(
        &s,
        P1,
        &DARING_THUNDER_THIEF,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(
        after
            .find_all_on_battlefield(P1, &DARING_THUNDER_THIEF)
            .len(),
        1,
        "you cast an outlaw spell, not an opponent"
    );
}

/// Emergent Haunting: "At the beginning of your end step, if you haven't
/// cast a spell from your hand this turn and this enchantment isn't a
/// creature, it becomes a 3/3 Spirit creature with flying in addition to its
/// other types. {2}{U}: Surveil 1."
#[test]
fn emergent_haunting_becomes_a_spirit_creature_for_good() {
    let at_end_step = |s: &GameState, turn: u32| {
        advance_until(s, |s| {
            s.turn.number == turn && s.turn.step == Step::End && s.priority.is_some()
        })
    };
    let s = Scenario::new()
        .battlefield(P0, &[EMERGENT_HAUNTING])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let haunting = s.find_on_battlefield(P0, &EMERGENT_HAUNTING).unwrap();
    let s = at_end_step(&s, 1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let c = s.characteristics(haunting).unwrap();
    assert!(c.has_subtype("Spirit"));
    assert!(s.has_keyword(haunting, Keyword::Flying));
    assert_eq!(
        (s.power(haunting), s.toughness(haunting)),
        (Some(3), Some(3))
    );
    assert!(
        c.has_type(CardType::Creature) && c.has_type(CardType::Enchantment),
        "in addition to its other types"
    );
    // It stays a creature on later turns, and doesn't trigger again.
    let s = at_end_step(&s, 3);
    assert!(s.stack.is_empty());
    assert_eq!(
        (s.power(haunting), s.toughness(haunting)),
        (Some(3), Some(3))
    );

    // A spell cast from the hand this turn: nothing.
    let s = Scenario::new()
        .battlefield(P0, &[EMERGENT_HAUNTING])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = at_end_step(&s, 1);
    assert!(s.stack.is_empty());
}

#[test]
fn emergent_haunting_surveils_for_three_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[EMERGENT_HAUNTING])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let haunting = s.find_on_battlefield(P0, &EMERGENT_HAUNTING).unwrap();
    let i = ability_index(&s, haunting, "Surveil 1");
    let s = resolve_top(&activate(&s, P0, haunting, i, vec![], Payment::from_pool()).unwrap());
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Failed Fording: "Return target nonland permanent to its owner's hand. If
/// you control a Desert, surveil 1."
#[test]
fn failed_fording_surveils_only_with_a_desert() {
    let desert = || {
        CardDefinition::land(OracleId::new("test-otj-desert"), "Test Desert")
            .with_subtypes(&["Desert"])
    };
    let build = |with_desert: bool| {
        let mut sc = Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS, PLAINS])
            .hand(P0, &[FAILED_FORDING])
            .library(P0, &[FOREST, ISLAND])
            .mana(P0, ManaType::Blue, 2);
        if with_desert {
            sc = sc.permanent(P0, desert());
        }
        sc.build()
    };
    let s = build(true);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FAILED_FORDING,
            vec![Target::Object(plains)],
            Payment::from_pool()
        )
        .is_err(),
        "nonland only"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &FAILED_FORDING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Surveil { .. },
                ..
            })
        ),
        "a Desert: surveil 1"
    );
    let s = build(false);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FAILED_FORDING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.pending.is_none(), "no Desert: no surveil");
}

/// Fleeting Reflection: "Target creature you control gains hexproof until
/// end of turn. Untap that creature. Until end of turn, it becomes a copy of
/// up to one other target creature."
#[test]
fn fleeting_reflection_hexproofs_untaps_and_copies() {
    let build = || {
        Scenario::new()
            .battlefield_tapped(P0, &[BEAR_CUB])
            .battlefield(P0, &[SAVANNAH_LIONS])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[FLEETING_REFLECTION])
            .mana(P0, ManaType::Blue, 2)
            .build()
    };
    let s = build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FLEETING_REFLECTION,
            vec![Target::Object(angel), Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "the first target is a creature you control"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &FLEETING_REFLECTION,
            vec![Target::Object(cub), Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "the second target is another creature"
    );
    let after = resolve_top(&cast(
        &s,
        P0,
        &FLEETING_REFLECTION,
        vec![Target::Object(cub), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(!after.object(cub).unwrap().tapped, "untapped");
    assert!(after.has_keyword(cub, Keyword::Hexproof));
    assert_eq!(face_name(&after, cub), "Serra Angel");
    assert_eq!((after.power(cub), after.toughness(cub)), (Some(4), Some(4)));
    assert!(after.has_keyword(cub, Keyword::Flying));
    // Up to one: without a second target it's just hexproof and untapped.
    let s = build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let after = resolve_top(&cast(
        &s,
        P0,
        &FLEETING_REFLECTION,
        vec![Target::Object(cub), Target::Unchosen],
        Payment::from_pool(),
    ));
    assert!(!after.object(cub).unwrap().tapped);
    assert!(after.has_keyword(cub, Keyword::Hexproof));
    assert_eq!(face_name(&after, cub), "Bear Cub");
}

/// Geralf, the Fleshwright: "Whenever you cast a spell during your turn other
/// than your first spell that turn, create a 2/2 blue and black Zombie Rogue
/// creature token." and "Whenever a Zombie you control enters, put a +1/+1
/// counter on it for each other Zombie that entered the battlefield under
/// your control this turn."
#[test]
fn geralf_makes_zombies_for_each_spell_after_the_first_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GERALF_THE_FLESHWRIGHT])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let zombies = |s: &GameState| -> Vec<ObjectId> {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.is_token)
            .map(|o| o.id)
            .collect()
    };
    let bolt = |s: &GameState| {
        cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    let s = bolt(&s);
    assert_eq!(s.stack.len(), 1, "the first spell: no trigger");
    let s = bolt(&s);
    assert_eq!(s.stack.len(), 3, "the second spell triggers Geralf");
    let s = resolve_top(&s);
    let first = zombies(&s);
    assert_eq!(first.len(), 1);
    let s = resolve_top(&s); // its enters trigger
    assert_eq!(plus_counters(&s, first[0]), 0, "no other Zombie entered");
    let token = s.object(first[0]).unwrap();
    assert!(token.card.has_subtype("Zombie") && token.card.has_subtype("Rogue"));
    assert_eq!(
        (s.power(first[0]), s.toughness(first[0])),
        (Some(2), Some(2))
    );
    let s = bolt(&s);
    let s = resolve_all(&s);
    let all = zombies(&s);
    assert_eq!(all.len(), 2, "a third spell makes another");
    let second = *all.iter().find(|z| **z != first[0]).unwrap();
    assert_eq!(plus_counters(&s, second), 1, "one other Zombie entered");
    assert_eq!(plus_counters(&s, first[0]), 0);
}

#[test]
fn geralf_makes_no_zombies_on_an_opponents_turn() {
    let s = Scenario::new()
        .step(Step::End)
        .active_player(P1)
        .battlefield(P0, &[GERALF_THE_FLESHWRIGHT])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let bolt = |s: &GameState| {
        cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    let s = bolt(&bolt(&s));
    assert_eq!(s.stack.len(), 2, "no trigger during their turn");
}

/// Geyser Drake: "Flying. During turns other than yours, spells you cast
/// cost {1} less to cast."
#[test]
fn geyser_drake_reduces_costs_only_on_other_turns() {
    // Their turn: {3}{U} costs {2}{U}.
    let theirs = |mana: u32| {
        let s = Scenario::new()
            .step(Step::End)
            .active_player(P1)
            .battlefield(P0, &[GEYSER_DRAKE])
            .hand(P0, &[DARING_THUNDER_THIEF])
            .mana(P0, ManaType::Blue, mana)
            .build();
        let s = act(&s, GameAction::pass(P1));
        try_cast(&s, P0, &DARING_THUNDER_THIEF, vec![], Payment::from_pool())
    };
    assert!(theirs(3).is_ok(), "{{2}}{{U}} on their turn");
    assert!(theirs(2).is_err());
    // Your turn: full price.
    let mine = |mana: u32| {
        let s = Scenario::new()
            .step(Step::End)
            .battlefield(P0, &[GEYSER_DRAKE])
            .hand(P0, &[DARING_THUNDER_THIEF])
            .mana(P0, ManaType::Blue, mana)
            .build();
        try_cast(&s, P0, &DARING_THUNDER_THIEF, vec![], Payment::from_pool())
    };
    assert!(mine(3).is_err(), "no reduction on your turn");
    assert!(mine(4).is_ok());
    // Only your spells: the opponent's cost the same on their own turn.
    let s = Scenario::new()
        .step(Step::End)
        .active_player(P1)
        .battlefield(P0, &[GEYSER_DRAKE])
        .hand(P1, &[DARING_THUNDER_THIEF])
        .mana(P1, ManaType::Blue, 3)
        .build();
    assert!(
        try_cast(&s, P1, &DARING_THUNDER_THIEF, vec![], Payment::from_pool()).is_err(),
        "spells you cast, not theirs"
    );
}

/// Harrier Strix: "Flying. When this creature enters, tap target permanent.
/// {2}{U}: Draw a card, then discard a card."
#[test]
fn harrier_strix_taps_a_permanent_when_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[HARRIER_STRIX])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = resolve_top(&cast(&s, P0, &HARRIER_STRIX, vec![], Payment::from_pool()));
    let strix = s.find_on_battlefield(P0, &HARRIER_STRIX).unwrap();
    assert!(s.has_keyword(strix, Keyword::Flying));
    // Any permanent: your own land too.
    let tapped_island = resolve_top(&choose_targets(&s, P0, vec![Target::Object(island)]));
    assert!(tapped_island.object(island).unwrap().tapped);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.object(bears).unwrap().tapped);
}

#[test]
fn harrier_strix_loots_for_three_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[HARRIER_STRIX])
        .hand(P0, &[MOUNTAIN])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let strix = s.find_on_battlefield(P0, &HARRIER_STRIX).unwrap();
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let i = ability_index(&s, strix, "Draw a card, then discard");
    let s = resolve_top(&activate(&s, P0, strix, i, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "drew");
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some(), "discarded");
}

/// The Key to the Vault: "Whenever equipped creature deals combat damage to a
/// player, look at that many cards from the top of your library. You may
/// exile a nonland card from among them. Put the rest on the bottom of your
/// library in a random order. You may cast the exiled card without paying
/// its mana cost."
#[test]
fn the_key_to_the_vault_exiles_a_nonland_card_and_casts_it_free() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .attached(P0, &THE_KEY_TO_THE_VAULT, P0, &BEAR_CUB)
            .library(P0, &[FOREST, SERRA_ANGEL, ISLAND, MOUNTAIN])
            .build()
    };
    let hit = |s: &GameState| {
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = hit_unblocked(s, cub);
        resolve_top(&s)
    };
    let s = hit(&build());
    // Two damage: two cards looked at; only the nonland one may be exiled.
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    assert_eq!(card_candidates(&s), vec![angel]);
    let s = choose(&s, P0, vec![angel]);
    let card = exiled(&s, &SERRA_ANGEL);
    let cast_free = act(&s, GameAction::cast(P0, card).payment(free()).build());
    let cast_free = resolve_top(&cast_free);
    assert!(cast_free.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    // Three cards stay in the library: the unlooked Mountain on top, the two
    // looked-at lands beneath it.
    assert_eq!(cast_free.player(P0).library.len(), 3);
    let top = cast_free.player(P0).library[0];
    assert_eq!(
        cast_free.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&ISLAND)
    );
}

/// The Key to the Vault's damage amount is how many cards are looked at, and
/// the exiled card may be left uncast.
#[test]
fn the_key_to_the_vault_may_decline() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &THE_KEY_TO_THE_VAULT, P0, &BEAR_CUB)
        .library(P0, &[SERRA_ANGEL, FOREST, ISLAND])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&hit_unblocked(&s, cub));
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    // Declining the free cast leaves it exiled.
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    exiled(&s, &SERRA_ANGEL);
}

/// Loan Shark: "When this creature enters, if you've cast two or more spells
/// this turn, draw a card. Plot {3}{U}"
#[test]
fn loan_shark_draws_only_after_casting_two_spells() {
    let build = || {
        Scenario::new()
            .hand(P0, &[LOAN_SHARK, LIGHTNING_BOLT])
            .library(P0, &[FOREST, ISLAND])
            .mana(P0, ManaType::Blue, 4)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    // The Shark alone is the first spell: no card.
    let s = resolve_all(&cast(
        &build(),
        P0,
        &LOAN_SHARK,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &LOAN_SHARK).is_some());
    assert_eq!(s.player(P0).hand.len(), 1, "no draw");
    // After a Bolt it's the second spell.
    let s = resolve_top(&cast(
        &build(),
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = cast(&s, P0, &LOAN_SHARK, vec![], Payment::from_pool());
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P0, &LOAN_SHARK).is_some());
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn loan_shark_can_be_plotted() {
    let s = plot_then_cast_free(LOAN_SHARK, ManaType::Blue, 4);
    let s = resolve_all(&s);
    let shark = s.find_on_battlefield(P0, &LOAN_SHARK).unwrap();
    assert_eq!((s.power(shark), s.toughness(shark)), (Some(3), Some(4)));
}

/// Outlaw Stitcher: "When this creature enters, create a 2/2 blue and black
/// Zombie Rogue creature token, then put two +1/+1 counters on that token for
/// each spell you've cast this turn other than the first."
#[test]
fn outlaw_stitcher_counts_spells_other_than_the_first() {
    let run = |bolts: usize| {
        let s = Scenario::new()
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, OUTLAW_STITCHER])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Blue, 4)
            .build();
        let mut s = s;
        for _ in 0..bolts {
            s = resolve_top(&cast(
                &s,
                P0,
                &LIGHTNING_BOLT,
                vec![Target::Player(P1)],
                Payment::from_pool(),
            ));
        }
        s = cast(&s, P0, &OUTLAW_STITCHER, vec![], Payment::from_pool());
        let s = resolve_all(&s);
        let token = s
            .permanents()
            .find(|o| o.controller == P0 && o.card.is_token)
            .map(|o| o.id)
            .expect("a Zombie Rogue token");
        let c = s.characteristics(token).unwrap();
        assert!(c.has_subtype("Zombie") && c.has_subtype("Rogue"));
        (plus_counters(&s, token), s.power(token))
    };
    assert_eq!(run(0), (0, Some(2)), "the Stitcher is the first spell");
    assert_eq!(run(1), (2, Some(4)), "one other spell");
    assert_eq!(run(2), (4, Some(6)), "two other spells");
}

#[test]
fn outlaw_stitcher_can_be_plotted() {
    let s = plot_then_cast_free(OUTLAW_STITCHER, ManaType::Blue, 5);
    let s = resolve_all(&s);
    let stitcher = s.find_on_battlefield(P0, &OUTLAW_STITCHER).unwrap();
    assert_eq!(
        (s.power(stitcher), s.toughness(stitcher)),
        (Some(1), Some(4))
    );
    let token = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.is_token)
        .map(|o| o.id)
        .unwrap();
    assert_eq!(
        plus_counters(&s, token),
        0,
        "the plotted cast is the first spell"
    );
}

/// Peerless Ropemaster: "When this creature enters, return up to one target
/// tapped creature to its owner's hand."
#[test]
fn peerless_ropemaster_returns_a_tapped_creature() {
    let build = || {
        Scenario::new()
            .battlefield_tapped(P1, &[GRIZZLY_BEARS])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[PEERLESS_ROPEMASTER])
            .mana(P0, ManaType::Blue, 5)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PEERLESS_ROPEMASTER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(rejects_target(&s, cub), "untapped");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    // Up to one: no target at all is fine.
    let s = resolve_top(&cast(
        &build(),
        P0,
        &PEERLESS_ROPEMASTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_all(&choose_targets(&s, P0, vec![]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Plan the Heist: "Surveil 3 if you have no cards in hand. Then draw three
/// cards. Plot {3}{U}"
#[test]
fn plan_the_heist_surveils_only_with_an_empty_hand() {
    let build = |extra: &[OracleId]| {
        let mut hand = vec![PLAN_THE_HEIST];
        hand.extend_from_slice(extra);
        Scenario::new()
            .hand(P0, &hand)
            .library(P0, &[FOREST, ISLAND, MOUNTAIN, SWAMP, PLAINS])
            .mana(P0, ManaType::Blue, 4)
            .build()
    };
    // With another card in hand: just draw three.
    let s = resolve_top(&cast(
        &build(&[SHOCK]),
        P0,
        &PLAN_THE_HEIST,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none(), "no surveil");
    assert_eq!(s.player(P0).hand.len(), 4);
    // With an empty hand: surveil 3 first.
    let s = resolve_top(&cast(
        &build(&[]),
        P0,
        &PLAN_THE_HEIST,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(
        s.player(P0).graveyard.len(),
        2,
        "the surveilled card and the spell"
    );
    assert_eq!(s.player(P0).hand.len(), 3, "then drew three");
}

#[test]
fn plan_the_heist_can_be_plotted() {
    let s = plot_then_cast_free(PLAN_THE_HEIST, ManaType::Blue, 4);
    let s = resolve_top(&s);
    // The hand held the card drawn for the turn: no surveil, just three cards.
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 4);
}

/// Razzle-Dazzler: "Whenever you cast your second spell each turn, put a
/// +1/+1 counter on this creature. It can't be blocked this turn."
#[test]
fn razzle_dazzler_triggers_on_the_second_spell_only() {
    let s = Scenario::new()
        .battlefield(P0, &[RAZZLE_DAZZLER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let dazzler = s.find_on_battlefield(P0, &RAZZLE_DAZZLER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let bolt = |s: &GameState| {
        cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    let s = bolt(&s);
    assert_eq!(s.stack.len(), 1, "the first spell");
    let s = bolt(&s);
    assert_eq!(s.stack.len(), 3, "the second spell triggers");
    let s = bolt(&s);
    assert_eq!(s.stack.len(), 4, "the third doesn't");
    let s = resolve_all(&s);
    assert_eq!(plus_counters(&s, dazzler), 1);
    // It can't be blocked this turn.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[dazzler], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: dazzler
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "can't be blocked"
    );
}

/// Shackle Slinger: "Whenever you cast your second spell each turn, choose
/// target creature an opponent controls. If it's tapped, put a stun counter on
/// it. Otherwise, tap it."
#[test]
fn shackle_slinger_taps_or_stuns_an_opponents_creature() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[SHACKLE_SLINGER, BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .battlefield_tapped(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let second_spell = |s: &GameState| {
        let s = cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        assert_eq!(s.stack.len(), 1, "the first spell: no trigger");
        cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    let s = second_spell(&build());
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(rejects_target(&s, cub), "an opponent's creature");
    // Untapped: tap it.
    let tapped = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(tapped.object(bears).unwrap().tapped);
    assert_eq!(
        tapped
            .object(bears)
            .unwrap()
            .counter(&CounterKind::Named("stun".into())),
        0
    );
    // Tapped: stun counter.
    let stunned = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert_eq!(
        stunned
            .object(lions)
            .unwrap()
            .counter(&CounterKind::Named("stun".into())),
        1
    );
}

/// Slickshot Lockpicker: "When this creature enters, target instant or
/// sorcery card in your graveyard gains flashback until end of turn. The
/// flashback cost is equal to its mana cost. Plot {2}{U}"
#[test]
fn slickshot_lockpicker_gives_flashback_when_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .graveyard(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .graveyard(P1, &[SHOCK])
        .hand(P0, &[SLICKSHOT_LOCKPICKER])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SLICKSHOT_LOCKPICKER,
        vec![],
        Payment::from_pool(),
    ));
    for bad in [
        s.find_in_graveyard(P0, &BEAR_CUB).unwrap(),
        s.find_in_graveyard(P1, &SHOCK).unwrap(),
    ] {
        assert!(
            rejects_target(&s, bad),
            "not an instant or sorcery of yours"
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bolt)]));
    let s = cast_from(
        &s,
        P0,
        bolt,
        vec![Target::Player(P1)],
        flashback(Payment::tap(&[mountain])),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn slickshot_lockpicker_can_be_plotted() {
    let s = plot_then_cast_free(SLICKSHOT_LOCKPICKER, ManaType::Blue, 3);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SLICKSHOT_LOCKPICKER).is_some());
}

/// Spring Splasher: "Whenever this creature attacks, target creature
/// defending player controls gets -3/-0 until end of turn."
#[test]
fn spring_splasher_shrinks_a_defending_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SPRING_SPLASHER, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let splasher = s.find_on_battlefield(P0, &SPRING_SPLASHER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[splasher], P1);
    assert!(
        rejects_target(&s, cub),
        "a creature defending player controls"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(0), Some(3)));
}

/// Step Between Worlds: "Each player may shuffle their hand and graveyard into
/// their library. Each player who does draws seven cards. Exile Step Between
/// Worlds. Plot {4}{U}{U}"
#[test]
fn step_between_worlds_lets_each_player_decide() {
    let s = Scenario::new()
        .hand(P0, &[STEP_BETWEEN_WORLDS, SHOCK])
        .graveyard(P0, &[BEAR_CUB])
        .library(P0, &[FOREST; 10])
        .hand(P1, &[LIGHTNING_BOLT])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .library(P1, &[ISLAND; 10])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STEP_BETWEEN_WORLDS,
        vec![],
        Payment::from_pool(),
    ));
    // You first (yes), then your opponent (no).
    let s = option(&s, P0, 1);
    let s = option(&s, P1, 0);
    assert_eq!(s.player(P0).hand.len(), 7, "drew seven");
    assert!(s.player(P0).graveyard.is_empty(), "graveyard shuffled in");
    assert_eq!(s.player(P0).library.len(), 10 + 1 + 1 - 7);
    assert_eq!(s.player(P1).hand.len(), 1, "the opponent declined");
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert_eq!(s.player(P1).library.len(), 10);
    assert!(
        s.find_in_graveyard(P0, &STEP_BETWEEN_WORLDS).is_none(),
        "exiled, not in the graveyard"
    );
    exiled(&s, &STEP_BETWEEN_WORLDS);
}

/// Step Between Worlds: an opponent with an empty hand and graveyard who
/// says yes still shuffles their own library (701.24d; ruling: they "can
/// still choose to shuffle ... they'll still draw seven cards"), and only
/// theirs.
#[test]
fn step_between_worlds_shuffles_an_empty_handed_players_library() {
    let s = Scenario::new()
        .hand(P0, &[STEP_BETWEEN_WORLDS])
        .library(P0, &[FOREST; 10])
        .library(P1, &[ISLAND; 10])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STEP_BETWEEN_WORLDS,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let s = option(&s, P1, 1);
    assert_eq!(s.player(P1).hand.len(), 7);
    let shuffled: Vec<PlayerId> = s
        .history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::Shuffled { player, .. } => Some(*player),
            _ => None,
        })
        .collect();
    assert_eq!(shuffled, vec![P1]);
}

#[test]
fn step_between_worlds_can_be_plotted() {
    let s = plot_then_cast_free(STEP_BETWEEN_WORLDS, ManaType::Blue, 6);
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
}

/// Stoic Sphinx: "Flash. Flying. This creature has hexproof as long as you
/// haven't cast a spell this turn."
#[test]
fn stoic_sphinx_has_hexproof_until_you_cast_a_spell() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[STOIC_SPHINX])
            .hand(P0, &[LIGHTNING_BOLT])
            .hand(P1, &[SHOCK])
            .mana(P0, ManaType::Red, 1)
            .mana(P1, ManaType::Red, 1)
            .build()
    };
    let s = build();
    let sphinx = s.find_on_battlefield(P0, &STOIC_SPHINX).unwrap();
    assert!(s.has_keyword(sphinx, Keyword::Flying));
    assert!(s.has_keyword(sphinx, Keyword::Hexproof));
    // The opponent can't target it.
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(sphinx)],
            Payment::from_pool()
        )
        .is_err(),
        "hexproof"
    );
    // After you cast a spell it loses hexproof.
    let s = build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(!s.has_keyword(sphinx, Keyword::Hexproof));
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(sphinx)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Stop Cold: "Flash. Enchant artifact or creature. When this Aura enters, tap
/// enchanted permanent. Enchanted permanent loses all abilities and doesn't
/// untap during its controller's untap step."
#[test]
fn stop_cold_taps_and_freezes_the_enchanted_permanent() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P1, &[SERRA_ANGEL, PLAINS, SOL_RING])
        .hand(P0, &[STOP_COLD])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &STOP_COLD,
            vec![Target::Object(plains)],
            Payment::from_pool()
        )
        .is_err(),
        "artifact or creature"
    );
    let s = resolve_all(&cast(
        &s,
        P0,
        &STOP_COLD,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.object(angel).unwrap().tapped, "tapped as it enters");
    assert!(
        !s.has_keyword(angel, Keyword::Flying),
        "loses all abilities"
    );
    assert!(!s.has_keyword(angel, Keyword::Vigilance));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(4), Some(4)));
    // Their next untap step: it stays tapped.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && s.priority.is_some()
    });
    assert!(s.object(angel).unwrap().tapped, "doesn't untap");
}

#[test]
fn stop_cold_can_enchant_an_artifact() {
    let s = Scenario::new()
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[STOP_COLD])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &STOP_COLD,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(s.object(ring).unwrap().tapped);
}

/// Take the Fall: "Target creature gets -1/-0 until end of turn. It gets -4/-0
/// until end of turn instead if you control an outlaw. Draw a card."
#[test]
fn take_the_fall_shrinks_more_with_an_outlaw() {
    let build = |mine: &[OracleId], theirs: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, mine)
            .battlefield(P1, &[HILL_GIANT])
            .battlefield(P1, theirs)
            .hand(P0, &[TAKE_THE_FALL])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Blue, 1)
            .build()
    };
    let run = |s: GameState| {
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &TAKE_THE_FALL,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        ));
        assert!(s.find_in_hand(P0, &FOREST).is_some(), "draw a card");
        s.power(giant)
    };
    assert_eq!(run(build(&[], &[])), Some(2), "no outlaw: -1/-0");
    assert_eq!(run(build(&[OUTLAW_MEDIC], &[])), Some(-1), "a Rogue: -4/-0");
    assert_eq!(
        run(build(&[STERLING_KEYKEEPER], &[])),
        Some(-1),
        "a Mercenary"
    );
    assert_eq!(
        run(build(&[BEAR_CUB], &[OUTLAW_MEDIC])),
        Some(2),
        "an opponent's outlaw doesn't count"
    );
}

/// This Town Ain't Big Enough: "This spell costs {3} less to cast if it
/// targets a permanent you control. Return up to two target nonland
/// permanents to their owners' hands."
#[test]
fn this_town_aint_big_enough_costs_less_targeting_your_permanent() {
    let build = |mana: u32| {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, PLAINS])
            .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
            .hand(P0, &[THIS_TOWN_AINT_BIG_ENOUGH])
            .mana(P0, ManaType::Blue, mana)
            .build()
    };
    let try_it = |mana: u32, pick: &dyn Fn(&GameState) -> Vec<Target>| {
        let s = build(mana);
        let targets = pick(&s);
        try_cast(
            &s,
            P0,
            &THIS_TOWN_AINT_BIG_ENOUGH,
            targets,
            Payment::from_pool(),
        )
    };
    let cub = |s: &GameState| s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = |s: &GameState| s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = |s: &GameState| s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    // Targeting only an opponent's permanents: full price {4}{U}.
    assert!(try_it(2, &|s| vec![Target::Object(bears(s))]).is_err());
    assert!(try_it(5, &|s| vec![Target::Object(bears(s))]).is_ok());
    // Targeting one of yours: {1}{U}.
    assert!(try_it(1, &|s| vec![Target::Object(cub(s))]).is_err());
    assert!(try_it(2, &|s| vec![Target::Object(cub(s))]).is_ok());
    // Either of two targets counts.
    assert!(
        try_it(2, &|s| vec![
            Target::Object(bears(s)),
            Target::Object(cub(s))
        ])
        .is_ok()
    );
    assert!(
        try_it(2, &|s| vec![
            Target::Object(cub(s)),
            Target::Object(bears(s))
        ])
        .is_ok()
    );
    assert!(
        try_it(2, &|s| vec![
            Target::Object(bears(s)),
            Target::Object(lions(s))
        ])
        .is_err()
    );
    // Nonland only.
    assert!(
        try_it(5, &|s| vec![Target::Object(
            s.find_on_battlefield(P0, &PLAINS).unwrap()
        )])
        .is_err()
    );
    // Up to two: both are returned.
    let s = build(2);
    let (c, b) = (cub(&s), bears(&s));
    let s = resolve_top(&cast(
        &s,
        P0,
        &THIS_TOWN_AINT_BIG_ENOUGH,
        vec![Target::Object(c), Target::Object(b)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

/// Visage Bandit: "You may have this creature enter as a copy of a creature
/// you control, except it's a Shapeshifter Rogue in addition to its other
/// types. Plot {2}{U}"
#[test]
fn visage_bandit_may_enter_as_a_copy_of_your_creature() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[VISAGE_BANDIT])
            .mana(P0, ManaType::Blue, 4)
            .build()
    };
    let s = build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &VISAGE_BANDIT, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature you control only"
    );
    let copied = choose(&s, P0, vec![giant]);
    let copy = copied
        .find_all_on_battlefield(P0, &HILL_GIANT)
        .into_iter()
        .find(|c| *c != giant)
        .expect("it entered as a copy");
    assert_eq!(
        (copied.power(copy), copied.toughness(copy)),
        (Some(3), Some(3))
    );
    let c = copied.characteristics(copy).unwrap();
    assert!(c.has_subtype("Shapeshifter") && c.has_subtype("Rogue"));
    assert!(c.has_subtype("Giant"), "in addition to its other types");
    // Declined: a 2/2 Shapeshifter Rogue.
    let declined = choose(&s, P0, vec![]);
    let bandit = declined.find_on_battlefield(P0, &VISAGE_BANDIT).unwrap();
    assert_eq!(
        (declined.power(bandit), declined.toughness(bandit)),
        (Some(2), Some(2))
    );
}

#[test]
fn visage_bandit_can_be_plotted() {
    let s = plot_then_cast_free(VISAGE_BANDIT, ManaType::Blue, 3);
    // Nothing to copy: no choice is asked, it's a 2/2.
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &VISAGE_BANDIT).is_some());
}

/// Casts a spree spell from P0's hand with the chosen modes (indices) and
/// the targets of those modes in order, paying from the pool.
fn spree_cast(
    s: &GameState,
    card: &OracleId,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    act(
        s,
        GameAction::cast(P0, id)
            .modes(modes)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
    )
}

/// Whether casting the spree spell this way is refused.
fn spree_refused(s: &GameState, card: &OracleId, modes: Vec<usize>, targets: Vec<Target>) -> bool {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .modes(modes)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn bolt_face(s: &GameState) -> GameState {
    cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
}

/// Deepmuck Desperado: "Whenever you commit a crime, each opponent mills
/// three cards. This ability triggers only once each turn."
#[test]
fn deepmuck_desperado_mills_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[DEEPMUCK_DESPERADO])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .library(P1, &[ISLAND; 10])
        .build();
    let s = bolt_face(&s);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).library.len(), 7);
    assert_eq!(s.player(P1).graveyard.len(), 3);
    let s = resolve_top(&s);
    let s = bolt_face(&s);
    assert_eq!(s.stack.len(), 1, "once each turn");
    // Targeting yourself isn't a crime.
    let s = Scenario::new()
        .battlefield(P0, &[DEEPMUCK_DESPERADO])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

/// Duelist of the Mind: "power is equal to the number of cards you've
/// drawn this turn. Whenever you commit a crime, you may draw a card. If
/// you do, discard a card. This ability triggers only once each turn."
#[test]
fn duelist_of_the_mind_loots_on_a_crime() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[DUELIST_OF_THE_MIND])
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, FOREST])
            .mana(P0, ManaType::Red, 2)
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .build()
    };
    let s = build();
    let duelist = s.find_on_battlefield(P0, &DUELIST_OF_THE_MIND).unwrap();
    assert_eq!(s.power(duelist), Some(0));
    assert_eq!(s.toughness(duelist), Some(3));
    let s = resolve_top(&bolt_face(&s));
    // Yes: draw, then discard a card of your choice.
    let s = option(&s, P0, 1);
    assert_eq!(s.power(duelist), Some(1), "one card drawn this turn");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
    // Once each turn.
    let s = resolve_all(&bolt_face(&resolve_all(&s)));
    assert!(s.pending.is_none(), "no second loot");
    assert_eq!(s.player(P0).library.len(), 2);
    // No: nothing is drawn.
    let s = resolve_top(&bolt_face(&build()));
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(s.power(duelist), Some(0));
}

/// Duelist of the Mind: "you may draw a card. If you do, discard a card":
/// with an empty library nothing is drawn, so nothing is discarded.
#[test]
fn duelist_of_the_mind_discards_only_if_it_drew() {
    let s = Scenario::new()
        .battlefield(P0, &[DUELIST_OF_THE_MIND])
        .hand(P0, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&bolt_face(&s));
    let s = option(&s, P0, 1);
    assert!(
        !matches!(s.pending, Some(Decision::EffectChoice { .. })),
        "no discard: {:?}",
        s.pending
    );
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Nimble Brigand: "can't be blocked if you've committed a crime this
/// turn. Whenever this creature deals combat damage to a player, draw a
/// card."
#[test]
fn nimble_brigand_is_unblockable_after_a_crime_and_draws() {
    let blocked_after = |crime: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[NIMBLE_BRIGAND])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .library(P0, &[ISLAND, ISLAND])
            .build();
        let brigand = s.find_on_battlefield(P0, &NIMBLE_BRIGAND).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = if crime {
            resolve_all(&bolt_face(&s))
        } else {
            s
        };
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[brigand], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: brigand,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(blocked_after(false), "can be blocked without a crime");
    assert!(!blocked_after(true), "can't be blocked after a crime");
    // Combat damage to a player draws a card.
    let s = Scenario::new()
        .battlefield(P0, &[NIMBLE_BRIGAND])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let brigand = s.find_on_battlefield(P0, &NIMBLE_BRIGAND).unwrap();
    let s = hit_unblocked(&s, brigand);
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).life, 19);
}

/// Seize the Secrets: "This spell costs {1} less to cast if you've
/// committed a crime this turn. Draw two cards."
#[test]
fn seize_the_secrets_is_cheaper_after_a_crime() {
    let build = |blue: u32| {
        Scenario::new()
            .hand(P0, &[SEIZE_THE_SECRETS, LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Blue, blue)
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .build()
    };
    // Without a crime it costs {2}{U}: two blue mana (and the red) is enough
    // for three, two mana alone isn't.
    let two = Scenario::new()
        .hand(P0, &[SEIZE_THE_SECRETS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    assert!(try_cast(&two, P0, &SEIZE_THE_SECRETS, vec![], Payment::from_pool()).is_err());
    // After a crime it costs {1}{U}.
    let s = resolve_all(&bolt_face(&build(2)));
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    let s = resolve_all(&cast(
        &s,
        P0,
        &SEIZE_THE_SECRETS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2, "drew two cards");
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Jailbreak Scheme: "+ {3} — Put a +1/+1 counter on target creature. It
/// can't be blocked this turn." ({U} + {3})
#[test]
fn jailbreak_scheme_counter_and_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[JAILBREAK_SCHEME])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&spree_cast(
        &s,
        &JAILBREAK_SCHEME,
        vec![0],
        vec![Target::Object(bears)],
    ));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert_eq!(plus_counters(&s, bears), 1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: lions,
                    attacker: bears
                }]
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err(),
        "can't be blocked"
    );
}

/// Jailbreak Scheme: "+ {2} — Target artifact or creature's owner puts it
/// on their choice of the top or bottom of their library." Both choices;
/// a land isn't a legal target.
#[test]
fn jailbreak_scheme_puts_it_on_top_or_bottom_of_its_owners_library() {
    let build = || {
        Scenario::new()
            .battlefield(P1, &[SOL_RING, FOREST])
            .library(P1, &[ISLAND, ISLAND])
            .hand(P0, &[JAILBREAK_SCHEME])
            .mana(P0, ManaType::Blue, 3)
            .build()
    };
    let s = build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(spree_refused(
        &s,
        &JAILBREAK_SCHEME,
        vec![1],
        vec![Target::Object(forest)]
    ));
    for (choice, on_top) in [(0usize, true), (1usize, false)] {
        let s = build();
        let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
        let s = resolve_top(&spree_cast(
            &s,
            &JAILBREAK_SCHEME,
            vec![1],
            vec![Target::Object(ring)],
        ));
        let s = option(&s, P1, choice);
        let lib = &s.player(P1).library;
        assert_eq!(lib.len(), 3);
        let pos = if on_top { 0 } else { 2 };
        assert_eq!(
            s.object(lib[pos]).unwrap().card.oracle_id.as_ref(),
            Some(&SOL_RING)
        );
    }
}

/// Metamorphic Blast: "+ {1} — Until end of turn, target creature becomes a
/// white Rabbit with base power and toughness 0/1. + {3} — Target player
/// draws two cards." Both: {U} + {1} + {3}.
#[test]
fn metamorphic_blast_makes_a_rabbit_and_draws_two() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[METAMORPHIC_BLAST])
        .mana(P0, ManaType::Blue, 5)
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = spree_cast(
        &s,
        &METAMORPHIC_BLAST,
        vec![0, 1],
        vec![Target::Object(angel), Target::Player(P0)],
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(0), Some(1)));
    let ch = s.characteristics(angel).unwrap();
    assert!(ch.has_subtype("Rabbit"));
    assert!(!ch.has_subtype("Angel"));
    assert_eq!(ch.colors, vec![Color::White]);
    assert!(s.has_keyword(angel, Keyword::Flying), "keeps its abilities");
    assert_eq!(s.player(P0).hand.len(), 2);
    // At end of turn it's an Angel again.
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(4), Some(4)));
}

/// Metamorphic Blast's "becomes a white Rabbit" sets creature types only
/// (rule 205.1a: the new subtypes replace those of the same kind; it isn't
/// "in addition", so 205.1b doesn't keep them): a changeling is a Rabbit
/// and nothing else, a crewed Vehicle keeps its artifact type Vehicle.
#[test]
fn metamorphic_blast_replaces_only_creature_types() {
    let s = Scenario::new()
        .battlefield(P0, &[TAUREAN_MAULER, LUXURIOUS_LOCOMOTIVE, GRIZZLY_BEARS])
        .hand(P0, &[METAMORPHIC_BLAST, METAMORPHIC_BLAST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let mauler = s.find_on_battlefield(P0, &TAUREAN_MAULER).unwrap();
    let train = s.find_on_battlefield(P0, &LUXURIOUS_LOCOMOTIVE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let crew = ability_index(&s, train, "Crew");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            train,
            crew,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bears])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let s = resolve_top(&spree_cast(
        &s,
        &METAMORPHIC_BLAST,
        vec![0],
        vec![Target::Object(mauler)],
    ));
    let s = resolve_top(&spree_cast(
        &s,
        &METAMORPHIC_BLAST,
        vec![0],
        vec![Target::Object(train)],
    ));
    let m = s.characteristics(mauler).unwrap();
    assert!(m.has_subtype("Rabbit"));
    assert!(!m.has_subtype("Elf") && !m.has_subtype("Shapeshifter"));
    let t = s.characteristics(train).unwrap();
    assert!(t.has_subtype("Rabbit") && t.has_subtype("Vehicle"));
    assert!(t.types.contains(&CardType::Artifact));
    assert_eq!((s.power(train), s.toughness(train)), (Some(0), Some(1)));
}

/// Phantom Interference: "+ {3} — Create a 2/2 white Spirit creature token
/// with flying. + {1} — Counter target spell unless its controller pays
/// {2}."
#[test]
fn phantom_interference_makes_a_spirit() {
    let s = Scenario::new()
        .hand(P0, &[PHANTOM_INTERFERENCE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&spree_cast(&s, &PHANTOM_INTERFERENCE, vec![0], vec![]));
    let spirit = s.find_on_battlefield_named(P0, "Spirit Token").unwrap();
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(2), Some(2)));
    assert!(s.has_keyword(spirit, Keyword::Flying));
    assert_eq!(s.player(P0).mana_pool.total(), 0, "{{U}}+{{3}}");
}

/// Phantom Interference counters a spell unless its controller pays {2}:
/// declined, it's countered; paid, it resolves.
#[test]
fn phantom_interference_counters_unless_its_controller_pays() {
    let run = |pays: bool| {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P0, &[PHANTOM_INTERFERENCE])
            .mana(P0, ManaType::Blue, 2)
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 3)
            .library(P0, &[FOREST; 5])
            .library(P1, &[FOREST; 5])
            .build();
        let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
        let s = act(
            &s,
            GameAction::cast(P1, bolt)
                .targets(vec![Target::Player(P0)])
                .payment(Payment::from_pool())
                .build(),
        );
        let bolt = s.stack[0].source_object();
        let s = act(&s, GameAction::pass(P1));
        let s = spree_cast_by(
            &s,
            P0,
            &PHANTOM_INTERFERENCE,
            vec![1],
            vec![Target::Object(bolt)],
        );
        let s = resolve_top(&s);
        let s = pay(&s, P1, pays.then(Payment::from_pool));
        resolve_all(&s)
    };
    assert_eq!(run(false).player(P0).life, 20, "countered");
    assert_eq!(run(true).player(P0).life, 17, "paid: the bolt resolves");
}

/// Casts a spree spell from `player`'s hand.
fn spree_cast_by(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> GameState {
    let id = s.find_in_hand(player, card).unwrap();
    act(
        s,
        GameAction::cast(player, id)
            .modes(modes)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
    )
}

/// Shifting Grift: "+ {2} — Exchange control of two target creatures. + {1}
/// — Exchange control of two target artifacts." ({U}{U} + {2} + {1})
#[test]
fn shifting_grift_exchanges_creatures_and_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING])
        .battlefield(P1, &[SAVANNAH_LIONS, SOL_RING])
        .hand(P0, &[SHIFTING_GRIFT])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let ring0 = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let ring1 = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    // The same creature can't be both targets.
    assert!(spree_refused(
        &s,
        &SHIFTING_GRIFT,
        vec![0],
        vec![Target::Object(bears), Target::Object(bears)]
    ));
    let s = spree_cast(
        &s,
        &SHIFTING_GRIFT,
        vec![0, 1],
        vec![
            Target::Object(bears),
            Target::Object(lions),
            Target::Object(ring0),
            Target::Object(ring1),
        ],
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    assert_eq!(s.object(bears).unwrap().controller, P1);
    assert_eq!(s.object(lions).unwrap().controller, P0);
    assert_eq!(s.object(ring0).unwrap().controller, P1);
    assert_eq!(s.object(ring1).unwrap().controller, P0);
}

/// Shifting Grift: "+ {1} — Exchange control of two target enchantments."
/// A creature isn't a legal target of that mode.
#[test]
fn shifting_grift_exchanges_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .attached(P0, &PACIFISM, P1, &SAVANNAH_LIONS)
        .attached(P1, &PACIFISM, P0, &GRIZZLY_BEARS)
        .hand(P0, &[SHIFTING_GRIFT])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let mine = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    let theirs = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(spree_refused(
        &s,
        &SHIFTING_GRIFT,
        vec![2],
        vec![Target::Object(mine), Target::Object(bears)]
    ));
    let s = resolve_top(&spree_cast(
        &s,
        &SHIFTING_GRIFT,
        vec![2],
        vec![Target::Object(mine), Target::Object(theirs)],
    ));
    assert_eq!(s.object(mine).unwrap().controller, P1);
    assert_eq!(s.object(theirs).unwrap().controller, P0);
}

/// Three Steps Ahead: "+ {1}{U} — Counter target spell." ({U} + {1}{U})
#[test]
fn three_steps_ahead_counters_a_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[THREE_STEPS_AHEAD])
        .mana(P0, ManaType::Blue, 3)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = act(
        &s,
        GameAction::cast(P1, bolt)
            .targets(vec![Target::Player(P0)])
            .payment(Payment::from_pool())
            .build(),
    );
    let bolt = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    let s = spree_cast_by(
        &s,
        P0,
        &THREE_STEPS_AHEAD,
        vec![0],
        vec![Target::Object(bolt)],
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 20);
}

/// Three Steps Ahead: "+ {3} — Create a token that's a copy of target
/// artifact or creature you control. + {2} — Draw two cards, then discard a
/// card." ({U} + {3} + {2})
#[test]
fn three_steps_ahead_copies_and_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[THREE_STEPS_AHEAD, FOREST])
        .mana(P0, ManaType::Blue, 6)
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        spree_refused(&s, &THREE_STEPS_AHEAD, vec![1], vec![Target::Object(lions)]),
        "only your own"
    );
    let s = spree_cast(
        &s,
        &THREE_STEPS_AHEAD,
        vec![1, 2],
        vec![Target::Object(bears)],
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    let bears_now = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    assert_eq!(bears_now.len(), 2, "a token copy");
    assert!(
        bears_now
            .iter()
            .any(|b| s.object(*b).unwrap().card.is_token)
    );
    // Drew two (hand: forest + 2 islands), discards one.
    assert_eq!(s.player(P0).hand.len(), 3);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Jace Reawakened: "You can't cast Jace Reawakened during your first,
/// second, or third turns of the game."
#[test]
fn jace_reawakened_cant_be_cast_in_your_first_three_turns() {
    let build = |turns: u32| {
        Scenario::new()
            .turns_taken(P0, turns)
            .hand(P0, &[JACE_REAWAKENED])
            .mana(P0, ManaType::Blue, 2)
            .build()
    };
    assert!(
        try_cast(
            &build(3),
            P0,
            &JACE_REAWAKENED,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &build(4),
        P0,
        &JACE_REAWAKENED,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &JACE_REAWAKENED).is_some());
}

/// Jace Reawakened: "+1: Draw a card, then discard a card."
#[test]
fn jace_reawakened_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_REAWAKENED])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let jace = s.find_on_battlefield(P0, &JACE_REAWAKENED).unwrap();
    let idx = ability_index(&s, jace, "Draw a card, then discard");
    let s = resolve_top(&activate(&s, P0, jace, idx, vec![], Payment::default()).unwrap());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(
        s.object(jace).unwrap().counter(&CounterKind::Loyalty),
        4,
        "+1"
    );
}

/// Jace Reawakened: "+1: You may exile a nonland card with mana value 3 or
/// less from your hand. If you do, it becomes plotted." A land and an MV 4
/// card aren't eligible.
#[test]
fn jace_reawakened_plots_a_cheap_nonland_card() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_REAWAKENED])
        .hand(P0, &[LIGHTNING_BOLT, FOREST, SERRA_ANGEL])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let jace = s.find_on_battlefield(P0, &JACE_REAWAKENED).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let idx = ability_index(&s, jace, "exile a nonland card");
    let s = resolve_top(&activate(&s, P0, jace, idx, vec![], Payment::default()).unwrap());
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![bolt], "only the bolt is eligible"),
        other => panic!("expected a choice, got {other:?}"),
    }
    let s = choose(&s, P0, vec![bolt]);
    let exiled_bolt = exiled(&s, &LIGHTNING_BOLT);
    assert_eq!(s.object(exiled_bolt).unwrap().plotted_turn, Some(1));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Jace Reawakened: "−6: Until end of turn, whenever you cast a spell, copy
/// it. You may choose new targets for the copy."
#[test]
fn jace_reawakened_copies_each_spell_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_REAWAKENED])
        .counters(P0, &JACE_REAWAKENED, CounterKind::Loyalty, 3)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let jace = s.find_on_battlefield(P0, &JACE_REAWAKENED).unwrap();
    let idx = ability_index(&s, jace, "copy it");
    let s = resolve_top(&activate(&s, P0, jace, idx, vec![], Payment::default()).unwrap());
    // The cast trigger copies it; the copy may get new targets.
    let copied = |s: &GameState| {
        let s = resolve_top(&bolt_face(s));
        assert!(matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { copy: true, .. },
                ..
            })
        ));
        choose_targets(&s, P0, vec![Target::Player(P1)])
    };
    let s = copied(&s);
    assert_eq!(s.stack.len(), 2, "the spell and its copy");
    let s = resolve_all(&s);
    assert_eq!(s.player(P1).life, 14, "two bolts");
    // Each spell this turn is copied.
    let s = resolve_all(&copied(&s));
    assert_eq!(s.player(P1).life, 8);
}
