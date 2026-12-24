//! Ravnica Allegiance (RNA): black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::cards::token_ids;

use mtg_engine::*;

fn spectacle() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    }
}

/// A payment that sacrifices `ids` as additional costs, the rest from the pool.
fn sacrificing(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    }
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// A free instant destroying a creature, to make things die.
fn doom() -> CardDefinition {
    CardDefinition::instant(OracleId::new("rna-b-doom"), "Test Doom", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// A free instant dealing 1 damage to a creature.
fn ping() -> CardDefinition {
    CardDefinition::instant(OracleId::new("rna-b-ping"), "Test Ping", "{0}")
        .spell(vec![TargetSpec::creature()], Effect::damage(1, 0))
}

/// A free instant dealing 1 damage to a player.
fn drain_one() -> CardDefinition {
    CardDefinition::instant(OracleId::new("rna-b-bolt"), "Test Bolt", "{0}")
        .spell(vec![TargetSpec::player()], Effect::damage(1, 0))
}

fn cast_named(s: &GameState, p: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand_named(p, name).unwrap();
    cast_from(s, p, card, targets, Payment::from_pool()).unwrap()
}

fn spirits(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| {
            o.card.oracle_id == Some(token_ids::SPIRIT_1_1_WHITE_BLACK) && o.controller == p
        })
        .map(|o| o.id)
        .collect()
}

fn on_bf(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.zone == Zone::Battlefield)
}

fn counters_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn to_declare_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

// ----- Vanilla and keyword creatures ---------------------------------------

#[test]
fn catacomb_crocodile_is_a_three_seven() {
    let s = Scenario::new()
        .battlefield(P0, &[CATACOMB_CROCODILE])
        .build();
    let id = s.find_on_battlefield(P0, &CATACOMB_CROCODILE).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(7)));
}

#[test]
fn noxious_groodion_has_deathtouch() {
    let s = Scenario::new().battlefield(P0, &[NOXIOUS_GROODION]).build();
    let id = s.find_on_battlefield(P0, &NOXIOUS_GROODION).unwrap();
    assert!(s.has_keyword(id, Keyword::Deathtouch));
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
}

#[test]
fn orzhov_enforcer_has_deathtouch_and_leaves_one_spirit() {
    let s = Scenario::new()
        .battlefield(P0, &[ORZHOV_ENFORCER])
        .card_in_hand(P0, doom())
        .build();
    let id = s.find_on_battlefield(P0, &ORZHOV_ENFORCER).unwrap();
    assert!(s.has_keyword(id, Keyword::Deathtouch));
    let s = settle(&cast_named(&s, P0, "Test Doom", vec![Target::Object(id)]));
    assert!(!on_bf(&s, id));
    let tokens = spirits(&s, P0);
    assert_eq!(tokens.len(), 1);
    assert!(s.has_keyword(tokens[0], Keyword::Flying));
}

#[test]
fn debtors_transport_leaves_two_spirits() {
    let s = Scenario::new()
        .battlefield(P0, &[DEBTORS_TRANSPORT])
        .card_in_hand(P0, doom())
        .build();
    let id = s.find_on_battlefield(P0, &DEBTORS_TRANSPORT).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(3)));
    let s = settle(&cast_named(&s, P0, "Test Doom", vec![Target::Object(id)]));
    assert_eq!(spirits(&s, P0).len(), 2);
}

// ----- Orzhov Racketeers ---------------------------------------------------

#[test]
fn orzhov_racketeers_makes_the_player_discard_on_combat_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ORZHOV_RACKETEERS])
        .hand(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let id = s.find_on_battlefield(P0, &ORZHOV_RACKETEERS).unwrap();
    let s = attack(&s, P0, &[id], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 17);
    // P1 chooses which card to discard.
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Discard { .. },
            ..
        })
    ));
    let card = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P1, vec![card]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &SAVANNAH_LIONS).is_some());
}

#[test]
fn orzhov_racketeers_blocked_makes_nobody_discard_and_has_afterlife() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ORZHOV_RACKETEERS])
        .battlefield(P1, &[CATACOMB_CROCODILE])
        .hand(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let id = s.find_on_battlefield(P0, &ORZHOV_RACKETEERS).unwrap();
    let wall = s.find_on_battlefield(P1, &CATACOMB_CROCODILE).unwrap();
    let s = to_declare_blockers(&act(&attack(&s, P0, &[id], P1), GameAction::pass(P0)));
    let s = block(&s, P1, wall, id);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = settle(&s);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some(), "no discard");
    assert!(!on_bf(&s, id), "3/2 died to the 3/7");
    assert_eq!(spirits(&s, P0).len(), 2);
}

// ----- Pestilent Spirit ----------------------------------------------------

#[test]
fn pestilent_spirit_gives_your_instants_deathtouch_only() {
    let s = Scenario::new()
        .battlefield(P0, &[PESTILENT_SPIRIT])
        .battlefield(P1, &[CATACOMB_CROCODILE])
        .card_in_hand(P0, ping())
        .card_in_hand(P1, ping())
        .build();
    let spirit = s.find_on_battlefield(P0, &PESTILENT_SPIRIT).unwrap();
    assert!(s.has_keyword(spirit, Keyword::Menace));
    assert!(s.has_keyword(spirit, Keyword::Deathtouch));
    let wall = s.find_on_battlefield(P1, &CATACOMB_CROCODILE).unwrap();
    // Your 1 damage instant kills the 3/7 through deathtouch.
    let mine = settle(&cast_named(&s, P0, "Test Ping", vec![Target::Object(wall)]));
    assert!(!on_bf(&mine, wall));
    // The opponent's doesn't.
    let theirs = act(&s, GameAction::pass(P0));
    let theirs = settle(&cast_named(
        &theirs,
        P1,
        "Test Ping",
        vec![Target::Object(wall)],
    ));
    assert!(on_bf(&theirs, wall));
}

#[test]
fn pestilent_spirit_gives_your_sorceries_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[PESTILENT_SPIRIT])
        .battlefield(P1, &[CATACOMB_CROCODILE])
        .hand(P0, &[SKEWER_THE_CRITICS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let wall = s.find_on_battlefield(P1, &CATACOMB_CROCODILE).unwrap();
    // 3 damage doesn't kill a 3/7 by itself.
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKEWER_THE_CRITICS,
        vec![Target::Object(wall)],
        Payment::from_pool(),
    ));
    assert!(!on_bf(&s, wall));
}

// ----- Thirsting Shade and Rakdos Trumpeter --------------------------------

#[test]
fn thirsting_shade_has_lifelink_and_pumps_for_two_black() {
    let s = Scenario::new()
        .battlefield(P0, &[THIRSTING_SHADE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let id = s.find_on_battlefield(P0, &THIRSTING_SHADE).unwrap();
    assert!(s.has_keyword(id, Keyword::Lifelink));
    let i = ability_index(&s, id, "+1/+1");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    // Not without the mana.
    assert!(activate(&s, P0, id, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn rakdos_trumpeter_has_menace_and_pumps_for_red() {
    let s = Scenario::new()
        .battlefield(P0, &[RAKDOS_TRUMPETER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let id = s.find_on_battlefield(P0, &RAKDOS_TRUMPETER).unwrap();
    assert!(s.has_keyword(id, Keyword::Menace));
    let i = ability_index(&s, id, "+2/+0");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
    // Black mana can't pay the {R}.
    let s = Scenario::new()
        .battlefield(P0, &[RAKDOS_TRUMPETER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let id = s.find_on_battlefield(P0, &RAKDOS_TRUMPETER).unwrap();
    assert!(activate(&s, P0, id, i, vec![], Payment::from_pool()).is_err());
}

// ----- Grotesque Demise and Consign to the Pit -----------------------------

#[test]
fn grotesque_demise_exiles_power_three_or_less() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .hand(P0, &[GROTESQUE_DEMISE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GROTESQUE_DEMISE,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &GROTESQUE_DEMISE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_none(), "exiled");
}

#[test]
fn consign_to_the_pit_destroys_and_hurts_the_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CONSIGN_TO_THE_PIT])
        .mana(P0, ManaType::Black, 6)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONSIGN_TO_THE_PIT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

/// Ruling: if the target is legal but not destroyed (indestructible), its
/// controller is still dealt damage.
#[test]
fn consign_to_the_pit_still_deals_damage_to_an_indestructible_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[DARKSTEEL_COLOSSUS])
        .hand(P0, &[CONSIGN_TO_THE_PIT])
        .mana(P0, ManaType::Black, 6)
        .build();
    let colossus = s.find_on_battlefield(P1, &DARKSTEEL_COLOSSUS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONSIGN_TO_THE_PIT,
        vec![Target::Object(colossus)],
        Payment::from_pool(),
    ));
    assert!(on_bf(&s, colossus));
    assert_eq!(s.player(P1).life, 18);
}

/// Ruling: with an illegal target the spell doesn't resolve, so nobody is
/// dealt damage.
#[test]
fn consign_to_the_pit_does_nothing_if_the_target_is_gone() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CONSIGN_TO_THE_PIT])
        .card_in_hand(P1, doom())
        .mana(P0, ManaType::Black, 6)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &CONSIGN_TO_THE_PIT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Test Doom", vec![Target::Object(giant)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 20);
}

// ----- Spire Mangler -------------------------------------------------------

#[test]
fn spire_mangler_pumps_a_flier_you_control_when_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SPIRE_MANGLER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(&s, P0, &SPIRE_MANGLER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    // The trigger's targets: only the fliers you control (itself and the Angel).
    let mangler = s.find_on_battlefield(P0, &SPIRE_MANGLER).unwrap();
    assert!(s.has_keyword(mangler, Keyword::Flying));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    for bad in [bears, theirs] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(s.power(angel), Some(6));
}

#[test]
fn spire_mangler_can_target_itself_and_has_flash() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SPIRE_MANGLER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &SPIRE_MANGLER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let mangler = s.find_on_battlefield(P0, &SPIRE_MANGLER).unwrap();
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(mangler)]));
    assert_eq!((s.power(mangler), s.toughness(mangler)), (Some(4), Some(1)));
}

// ----- Awaken the Erstwhile ------------------------------------------------

#[test]
fn awaken_the_erstwhile_gives_each_player_a_zombie_per_card_they_discarded() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                AWAKEN_THE_ERSTWHILE,
                GRIZZLY_BEARS,
                SAVANNAH_LIONS,
                HILL_GIANT,
            ],
        )
        .hand(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AWAKEN_THE_ERSTWHILE,
        vec![],
        Payment::from_pool(),
    ));
    let zombies = |p: PlayerId| {
        s.permanents()
            .filter(|o| o.card.oracle_id == Some(token_ids::ZOMBIE_2_2_BLACK) && o.controller == p)
            .count()
    };
    assert_eq!(zombies(P0), 3, "its own count, not the total");
    assert_eq!(zombies(P1), 1);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn awaken_the_erstwhile_with_an_empty_hand_makes_no_tokens_for_that_player() {
    let s = Scenario::new()
        .hand(P0, &[AWAKEN_THE_ERSTWHILE])
        .hand(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AWAKEN_THE_ERSTWHILE,
        vec![],
        Payment::from_pool(),
    ));
    let zombies = |p: PlayerId| {
        s.permanents()
            .filter(|o| o.card.oracle_id == Some(token_ids::ZOMBIE_2_2_BLACK) && o.controller == p)
            .count()
    };
    assert_eq!(zombies(P0), 0);
    assert_eq!(zombies(P1), 2);
}

// ----- Bankrupt in Blood ---------------------------------------------------

#[test]
fn bankrupt_in_blood_sacrifices_exactly_two_creatures_and_draws_three() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT])
        .hand(P0, &[BANKRUPT_IN_BLOOD])
        .mana(P0, ManaType::Black, 2)
        .unknown_library(P0, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let cast_with =
        |ids: &[ObjectId]| try_cast(&s, P0, &BANKRUPT_IN_BLOOD, vec![], sacrificing(ids));
    assert!(cast_with(&[]).is_err());
    assert!(cast_with(&[bears]).is_err());
    assert!(cast_with(&[bears, lions, giant]).is_err());
    let after = resolve_top(&cast_with(&[bears, lions]).unwrap());
    assert!(!on_bf(&after, bears) && !on_bf(&after, lions));
    assert!(on_bf(&after, giant));
    assert_eq!(after.player(P0).hand.len(), 3);
}

#[test]
fn bankrupt_in_blood_needs_two_creatures_to_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BANKRUPT_IN_BLOOD])
        .mana(P0, ManaType::Black, 2)
        .unknown_library(P0, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(try_cast(&s, P0, &BANKRUPT_IN_BLOOD, vec![], sacrificing(&[bears])).is_err());
}

// ----- Blade Juggler -------------------------------------------------------

#[test]
fn blade_juggler_hurts_you_and_draws_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[BLADE_JUGGLER])
        .mana(P0, ManaType::Black, 5)
        .unknown_library(P0, 5)
        .build();
    // No opponent lost life: spectacle isn't available.
    assert!(try_cast(&s, P0, &BLADE_JUGGLER, vec![], spectacle()).is_err());
    let s = settle(&cast(&s, P0, &BLADE_JUGGLER, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &BLADE_JUGGLER).is_some());
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn blade_juggler_spectacle_costs_two_black() {
    let s = Scenario::new()
        .hand(P0, &[BLADE_JUGGLER])
        .card_in_hand(P0, drain_one())
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 5)
        .build();
    let s = settle(&cast_named(&s, P0, "Test Bolt", vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);
    let s = settle(&cast(&s, P0, &BLADE_JUGGLER, vec![], spectacle()));
    assert!(s.find_on_battlefield(P0, &BLADE_JUGGLER).is_some());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert_eq!(s.player(P0).life, 19);
}

// ----- Bloodmist Infiltrator -----------------------------------------------

fn bloodmist_attack() -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BLOODMIST_INFILTRATOR, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let blood = s.find_on_battlefield(P0, &BLOODMIST_INFILTRATOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[blood], P1);
    (s, blood, bears)
}

#[test]
fn bloodmist_infiltrator_becomes_unblockable_if_you_sacrifice_another_creature() {
    let (s, blood, bears) = bloodmist_attack();
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Sacrifice { optional: true, .. },
            ..
        })
    ));
    let s = choose(&s, P0, vec![bears]);
    assert!(!on_bf(&s, bears));
    assert!(s.cant_be_blocked(blood));
}

#[test]
fn bloodmist_infiltrator_stays_blockable_if_you_decline() {
    let (s, blood, bears) = bloodmist_attack();
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(on_bf(&s, bears));
    assert!(!s.cant_be_blocked(blood));
}

#[test]
fn bloodmist_infiltrator_cannot_sacrifice_itself() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BLOODMIST_INFILTRATOR])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let blood = s.find_on_battlefield(P0, &BLOODMIST_INFILTRATOR).unwrap();
    let s = settle(&attack(&s, P0, &[blood], P1));
    assert!(on_bf(&s, blood));
    assert!(!s.cant_be_blocked(blood));
}

// ----- Carrion Imp ---------------------------------------------------------

fn imp_on_stack() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[CARRION_IMP])
        .mana(P0, ManaType::Black, 4)
        .graveyard(P0, &[GRIZZLY_BEARS, SWAMP])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .build();
    resolve_top(&cast(&s, P0, &CARRION_IMP, vec![], Payment::from_pool()))
}

#[test]
fn carrion_imp_exiles_a_creature_card_from_any_graveyard_and_gains_two() {
    let s = imp_on_stack();
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let swamp = s.find_in_graveyard(P0, &SWAMP).unwrap();
    // A land card isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(swamp)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn carrion_imp_declining_exiles_nothing_and_gains_nothing() {
    let s = imp_on_stack();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = option(&resolve_top(&s), P0, 0);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).life, 20);
}

// ----- Clear the Stage -----------------------------------------------------

fn clear_the_stage_position(extra: &[OracleId]) -> GameState {
    Scenario::new()
        .battlefield(P0, extra)
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[CLEAR_THE_STAGE])
        .mana(P0, ManaType::Black, 5)
        .build()
}

#[test]
fn clear_the_stage_returns_a_creature_card_if_you_control_power_four() {
    let s = clear_the_stage_position(&[SERRA_ANGEL]);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &CLEAR_THE_STAGE,
        vec![Target::Object(giant), Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(
        s.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        "-3/-3 kills"
    );
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn clear_the_stage_may_decline_the_return() {
    let s = clear_the_stage_position(&[SERRA_ANGEL]);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &CLEAR_THE_STAGE,
        vec![Target::Object(giant), Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = option(&resolve_top(&s), P0, 0);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
}

#[test]
fn clear_the_stage_without_a_big_creature_returns_nothing_but_still_kills() {
    let s = clear_the_stage_position(&[SAVANNAH_LIONS]);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLEAR_THE_STAGE,
        vec![Target::Object(giant), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Ruling: the power check happens after the target gets -3/-3: shrinking
/// your own only big creature turns the return off.
#[test]
fn clear_the_stage_checks_power_after_the_shrink() {
    let s = clear_the_stage_position(&[SERRA_ANGEL]);
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLEAR_THE_STAGE,
        vec![Target::Object(angel), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert_eq!(s.power(angel), Some(1));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn clear_the_stage_works_with_only_the_creature_target() {
    let s = clear_the_stage_position(&[SERRA_ANGEL]);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLEAR_THE_STAGE,
        vec![Target::Object(giant), Target::Unchosen],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

// ----- Cry of the Carnarium ------------------------------------------------

fn wrath() -> CardDefinition {
    CardDefinition::instant(OracleId::new("rna-b-wrath"), "Test Wrath", "{0}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
    )
}

#[test]
fn cry_of_the_carnarium_shrinks_and_exiles_what_dies_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .graveyard(P1, &[CATACOMB_CROCODILE])
        .card_in_hand(P0, doom())
        .hand(P0, &[CRY_OF_THE_CARNARIUM])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // A creature that died earlier this turn is exiled from the graveyard.
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = settle(&cast_named(
        &s,
        P0,
        "Test Doom",
        vec![Target::Object(lions)],
    ));
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRY_OF_THE_CARNARIUM,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(1)));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(2)));
    // Lions (died earlier this turn) and Bears (died to -2/-2) are exiled.
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    // Not a creature put there this turn, and not a creature card at all.
    assert!(s.find_in_graveyard(P1, &CATACOMB_CROCODILE).is_some());
    assert!(s.find_in_graveyard(P0, &CLEAR_THE_STAGE).is_none());
}

#[test]
fn cry_of_the_carnarium_exiles_creatures_that_die_later_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[CRY_OF_THE_CARNARIUM])
        .card_in_hand(P0, doom())
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRY_OF_THE_CARNARIUM,
        vec![],
        Payment::from_pool(),
    ));
    assert!(on_bf(&s, giant));
    let s = settle(&cast_named(
        &s,
        P0,
        "Test Doom",
        vec![Target::Object(giant)],
    ));
    assert!(
        s.find_in_graveyard(P0, &HILL_GIANT).is_none(),
        "exiled instead"
    );
    // The instant itself goes to the graveyard as usual.
    assert!(s.find_in_graveyard_named(P0, "Test Doom").is_some());
}

// ----- Dead Revels ---------------------------------------------------------

fn dead_revels_position() -> GameState {
    Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT, SWAMP])
        .hand(P0, &[DEAD_REVELS])
        .card_in_hand(P0, drain_one())
        .mana(P0, ManaType::Black, 4)
        .build()
}

#[test]
fn dead_revels_returns_up_to_two_creature_cards() {
    let s = dead_revels_position();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let swamp = s.find_in_graveyard(P0, &SWAMP).unwrap();
    for bad in [vec![bears, lions, giant], vec![swamp]] {
        assert!(
            try_cast(
                &s,
                P0,
                &DEAD_REVELS,
                bad.into_iter().map(Target::Object).collect(),
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let one = resolve_top(&cast(
        &s,
        P0,
        &DEAD_REVELS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(one.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEAD_REVELS,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
}

#[test]
fn dead_revels_spectacle_costs_one_black_less() {
    let s = dead_revels_position();
    assert!(try_cast(&s, P0, &DEAD_REVELS, vec![], spectacle()).is_err());
    let s = settle(&cast_named(&s, P0, "Test Bolt", vec![Target::Player(P1)]));
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEAD_REVELS,
        vec![Target::Object(bears)],
        spectacle(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

// ----- Drill Bit -----------------------------------------------------------

#[test]
fn drill_bit_discards_a_nonland_card_you_choose() {
    let s = Scenario::new()
        .hand(P0, &[DRILL_BIT])
        .hand(P1, &[SWAMP, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast(
        &s,
        P0,
        &DRILL_BIT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let swamp = s.find_in_hand(P1, &SWAMP).unwrap();
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![swamp]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land can't be chosen"
    );
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &SWAMP).is_some());
    assert!(s.find_in_hand(P1, &SAVANNAH_LIONS).is_some());
}

#[test]
fn drill_bit_with_only_lands_discards_nothing_and_spectacle_costs_one() {
    let s = Scenario::new()
        .hand(P0, &[DRILL_BIT])
        .card_in_hand(P0, drain_one())
        .hand(P1, &[SWAMP])
        .mana(P0, ManaType::Black, 1)
        .build();
    assert!(try_cast(&s, P0, &DRILL_BIT, vec![Target::Player(P1)], spectacle()).is_err());
    let s = settle(&cast_named(&s, P0, "Test Bolt", vec![Target::Player(P1)]));
    let s = settle(&cast(
        &s,
        P0,
        &DRILL_BIT,
        vec![Target::Player(P1)],
        spectacle(),
    ));
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P1, &SWAMP).is_some());
}

// ----- Gutterbones ---------------------------------------------------------

#[test]
fn gutterbones_enters_tapped() {
    let s = Scenario::new()
        .hand(P0, &[GUTTERBONES])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &GUTTERBONES, vec![], Payment::from_pool()));
    let id = s.find_on_battlefield(P0, &GUTTERBONES).unwrap();
    assert!(s.object(id).unwrap().tapped);
}

#[test]
fn gutterbones_returns_during_your_turn_after_an_opponent_lost_life() {
    let s = Scenario::new()
        .graveyard(P0, &[GUTTERBONES])
        .card_in_hand(P0, drain_one())
        .mana(P0, ManaType::Black, 4)
        .build();
    let id = s.find_in_graveyard(P0, &GUTTERBONES).unwrap();
    let i = ability_index(&s, id, "Return this card");
    assert!(
        activate(&s, P0, id, i, vec![], Payment::from_pool()).is_err(),
        "no opponent lost life yet"
    );
    let s = settle(&cast_named(&s, P0, "Test Bolt", vec![Target::Player(P1)]));
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &GUTTERBONES).is_some());
}

#[test]
fn gutterbones_cannot_return_on_an_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .graveyard(P0, &[GUTTERBONES])
        .card_in_hand(P0, drain_one())
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast_named(&s, P0, "Test Bolt", vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);
    let id = s.find_in_graveyard(P0, &GUTTERBONES).unwrap();
    let i = ability_index(&s, id, "Return this card");
    assert!(activate(&s, P0, id, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn gutterbones_does_not_count_your_own_life_loss() {
    let s = Scenario::new()
        .graveyard(P0, &[GUTTERBONES])
        .card_in_hand(P0, drain_one())
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = settle(&cast_named(&s, P0, "Test Bolt", vec![Target::Player(P0)]));
    let id = s.find_in_graveyard(P0, &GUTTERBONES).unwrap();
    let i = ability_index(&s, id, "Return this card");
    assert!(activate(&s, P0, id, i, vec![], Payment::from_pool()).is_err());
}

// ----- Ill-Gotten Inheritance ----------------------------------------------

#[test]
fn ill_gotten_inheritance_drains_each_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[ILL_GOTTEN_INHERITANCE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn ill_gotten_inheritance_sacrifice_deals_four_to_an_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[ILL_GOTTEN_INHERITANCE])
        .mana(P0, ManaType::Black, 6)
        .build();
    let id = s.find_on_battlefield(P0, &ILL_GOTTEN_INHERITANCE).unwrap();
    let i = ability_index(&s, id, "Sacrifice this enchantment");
    assert!(
        activate(
            &s,
            P0,
            id,
            i,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "only an opponent"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            id,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!on_bf(&s, id));
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).life, 24);
}

// ----- Priest of Forgotten Gods --------------------------------------------

fn priest_position() -> GameState {
    Scenario::new()
        .battlefield(
            P0,
            &[PRIEST_OF_FORGOTTEN_GODS, GRIZZLY_BEARS, SAVANNAH_LIONS],
        )
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .build()
}

#[test]
fn priest_of_forgotten_gods_drains_sacrifices_and_pays_you() {
    let s = priest_position();
    let priest = s
        .find_on_battlefield(P0, &PRIEST_OF_FORGOTTEN_GODS)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, priest, "Sacrifice two other creatures");
    // Exactly two others (not the Priest, not one, not three).
    assert!(activate(&s, P0, priest, i, vec![], sacrificing(&[bears])).is_err());
    assert!(activate(&s, P0, priest, i, vec![], sacrificing(&[bears, priest])).is_err());
    let s = resolve_top(
        &activate(
            &s,
            P0,
            priest,
            i,
            vec![Target::Player(P1)],
            sacrificing(&[bears, lions]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(!on_bf(&s, giant), "sacrificed");
    assert!(s.object(priest).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 2);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn priest_of_forgotten_gods_works_with_no_targets_and_hits_players_without_creatures() {
    let s = priest_position();
    let priest = s
        .find_on_battlefield(P0, &PRIEST_OF_FORGOTTEN_GODS)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, priest, "Sacrifice two other creatures");
    let none =
        resolve_top(&activate(&s, P0, priest, i, vec![], sacrificing(&[bears, lions])).unwrap());
    assert_eq!(none.player(P1).life, 20);
    assert_eq!(none.player(P0).mana_pool.get(ManaType::Black), 2);
    assert_eq!(none.player(P0).hand.len(), 1);
    // A target with no creature still loses 2 life.
    let empty = Scenario::new()
        .battlefield(
            P0,
            &[PRIEST_OF_FORGOTTEN_GODS, GRIZZLY_BEARS, SAVANNAH_LIONS],
        )
        .unknown_library(P0, 5)
        .build();
    let priest = empty
        .find_on_battlefield(P0, &PRIEST_OF_FORGOTTEN_GODS)
        .unwrap();
    let bears = empty.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = empty.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(
        &activate(
            &empty,
            P0,
            priest,
            i,
            vec![Target::Player(P1)],
            sacrificing(&[bears, lions]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
}

// ----- Spawn of Mayhem -----------------------------------------------------

fn spawn_upkeep(life: i32) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .life(P0, life)
        .battlefield(P0, &[SPAWN_OF_MAYHEM])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let id = s.find_on_battlefield(P0, &SPAWN_OF_MAYHEM).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    (resolve_top(&s), id)
}

#[test]
fn spawn_of_mayhem_pings_each_player_and_grows_at_ten_or_less() {
    // 11 life -> 10 after the damage: the counter comes.
    let (s, id) = spawn_upkeep(11);
    assert_eq!(s.player(P0).life, 10);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(counters_on(&s, id), 1);
}

#[test]
fn spawn_of_mayhem_does_not_grow_above_ten() {
    let (s, id) = spawn_upkeep(12);
    assert_eq!(s.player(P0).life, 11);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(counters_on(&s, id), 0);
}

#[test]
fn spawn_of_mayhem_has_flying_trample_and_spectacle() {
    let s = Scenario::new()
        .hand(P0, &[SPAWN_OF_MAYHEM])
        .card_in_hand(P0, drain_one())
        .mana(P0, ManaType::Black, 3)
        .build();
    assert!(try_cast(&s, P0, &SPAWN_OF_MAYHEM, vec![], spectacle()).is_err());
    let s = settle(&cast_named(&s, P0, "Test Bolt", vec![Target::Player(P1)]));
    let s = settle(&cast(&s, P0, &SPAWN_OF_MAYHEM, vec![], spectacle()));
    let id = s.find_on_battlefield(P0, &SPAWN_OF_MAYHEM).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(s.has_keyword(id, Keyword::Trample));
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(4)));
}

// ----- Undercity Scavenger -------------------------------------------------

fn scavenger_entering() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[UNDERCITY_SCAVENGER])
        .mana(P0, ManaType::Black, 4)
        .unknown_library(P0, 5)
        .build();
    resolve_top(&cast(
        &s,
        P0,
        &UNDERCITY_SCAVENGER,
        vec![],
        Payment::from_pool(),
    ))
}

#[test]
fn undercity_scavenger_sacrifices_for_counters_and_scry() {
    let s = scavenger_entering();
    let s = resolve_top(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let scav = s.find_on_battlefield(P0, &UNDERCITY_SCAVENGER).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(!on_bf(&s, bears));
    assert_eq!(counters_on(&s, scav), 2);
    assert_eq!((s.power(scav), s.toughness(scav)), (Some(5), Some(5)));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

#[test]
fn undercity_scavenger_declined_does_nothing() {
    let s = resolve_top(&scavenger_entering());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let scav = s.find_on_battlefield(P0, &UNDERCITY_SCAVENGER).unwrap();
    let s = choose(&s, P0, vec![]);
    assert!(on_bf(&s, bears));
    assert_eq!(counters_on(&s, scav), 0);
    assert!(s.pending.is_none());
}

#[test]
fn undercity_scavenger_cannot_sacrifice_itself() {
    let s = Scenario::new()
        .hand(P0, &[UNDERCITY_SCAVENGER])
        .mana(P0, ManaType::Black, 4)
        .unknown_library(P0, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &UNDERCITY_SCAVENGER,
        vec![],
        Payment::from_pool(),
    ));
    let scav = s.find_on_battlefield(P0, &UNDERCITY_SCAVENGER).unwrap();
    assert_eq!(counters_on(&s, scav), 0);
    assert!(s.pending.is_none());
}

// ----- Undercity's Embrace -------------------------------------------------

fn embrace(mine: &[OracleId]) -> GameState {
    Scenario::new()
        .battlefield(P0, mine)
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[UNDERCITYS_EMBRACE])
        .mana(P0, ManaType::Black, 3)
        .build()
}

#[test]
fn undercitys_embrace_makes_the_opponent_sacrifice_and_gains_four_with_power_four() {
    let s = embrace(&[SERRA_ANGEL]);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNDERCITYS_EMBRACE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P1, vec![bears]);
    assert!(!on_bf(&s, bears), "their choice");
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.player(P0).life, 24);
}

#[test]
fn undercitys_embrace_gains_nothing_without_a_big_creature() {
    let s = embrace(&[HILL_GIANT]);
    assert!(
        try_cast(
            &s,
            P0,
            &UNDERCITYS_EMBRACE,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "opponent only"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNDERCITYS_EMBRACE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P1, vec![bears]);
    assert_eq!(s.player(P0).life, 20);
}

/// Ruling: you still gain 4 life if the opponent can't sacrifice.
#[test]
fn undercitys_embrace_gains_life_even_if_they_have_no_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[UNDERCITYS_EMBRACE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNDERCITYS_EMBRACE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 24);
}

// ----- Vindictive Vampire --------------------------------------------------

#[test]
fn vindictive_vampire_drains_when_another_creature_of_yours_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[VINDICTIVE_VAMPIRE, GRIZZLY_BEARS])
        .card_in_hand(P0, doom())
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast_named(
        &s,
        P0,
        "Test Doom",
        vec![Target::Object(bears)],
    ));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn vindictive_vampire_ignores_opponents_creatures_and_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[VINDICTIVE_VAMPIRE])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .card_in_hand(P0, doom())
        .card_in_hand(P0, doom())
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let vamp = s.find_on_battlefield(P0, &VINDICTIVE_VAMPIRE).unwrap();
    let s = settle(&cast_named(
        &s,
        P0,
        "Test Doom",
        vec![Target::Object(lions)],
    ));
    assert_eq!((s.player(P1).life, s.player(P0).life), (20, 20));
    let s = settle(&cast_named(&s, P0, "Test Doom", vec![Target::Object(vamp)]));
    assert_eq!((s.player(P1).life, s.player(P0).life), (20, 20));
}

/// Ruling: if the Vampire dies at the same time as other creatures you
/// control, its ability triggers for each of those other creatures.
#[test]
fn vindictive_vampire_triggers_for_each_other_creature_dying_with_it() {
    let s = Scenario::new()
        .battlefield(P0, &[VINDICTIVE_VAMPIRE, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .card_in_hand(P0, wrath())
        .build();
    let s = settle(&cast_named(&s, P0, "Test Wrath", vec![]));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

// ----- The Haunt of Hightower ----------------------------------------------

#[test]
fn the_haunt_of_hightower_attacks_for_a_discard() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_HAUNT_OF_HIGHTOWER])
        .hand(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let haunt = s.find_on_battlefield(P0, &THE_HAUNT_OF_HIGHTOWER).unwrap();
    assert!(s.has_keyword(haunt, Keyword::Flying));
    assert!(s.has_keyword(haunt, Keyword::Lifelink));
    let s = attack(&s, P0, &[haunt], P1);
    let s = resolve_top(&s);
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P1, vec![bears]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    // The discarded card is put into an opponent's graveyard: a counter.
    let s = settle(&s);
    assert_eq!(counters_on(&s, haunt), 1);
}

#[test]
fn the_haunt_of_hightower_grows_only_for_opponents_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_HAUNT_OF_HIGHTOWER, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS, ORZHOV_ENFORCER])
        .card_in_hand(P0, doom())
        .card_in_hand(P0, doom())
        .card_in_hand(P0, doom())
        .build();
    let haunt = s.find_on_battlefield(P0, &THE_HAUNT_OF_HIGHTOWER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let enforcer = s.find_on_battlefield(P1, &ORZHOV_ENFORCER).unwrap();
    // Your own card: nothing.
    let s = settle(&cast_named(
        &s,
        P0,
        "Test Doom",
        vec![Target::Object(bears)],
    ));
    assert_eq!(counters_on(&s, haunt), 0);
    // An opponent's card: a counter.
    let s = settle(&cast_named(
        &s,
        P0,
        "Test Doom",
        vec![Target::Object(lions)],
    ));
    assert_eq!(counters_on(&s, haunt), 1);
    assert_eq!((s.power(haunt), s.toughness(haunt)), (Some(4), Some(4)));
    let s = settle(&cast_named(
        &s,
        P0,
        "Test Doom",
        vec![Target::Object(enforcer)],
    ));
    assert_eq!(counters_on(&s, haunt), 2);
}

#[test]
fn the_haunt_of_hightower_ignores_tokens_dying() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_HAUNT_OF_HIGHTOWER])
        .battlefield(P1, &[ORZHOV_ENFORCER])
        .card_in_hand(P0, doom())
        .card_in_hand(P0, doom())
        .build();
    let haunt = s.find_on_battlefield(P0, &THE_HAUNT_OF_HIGHTOWER).unwrap();
    let enforcer = s.find_on_battlefield(P1, &ORZHOV_ENFORCER).unwrap();
    let s = settle(&cast_named(
        &s,
        P0,
        "Test Doom",
        vec![Target::Object(enforcer)],
    ));
    assert_eq!(counters_on(&s, haunt), 1);
    let token = spirits(&s, P1)[0];
    let s = settle(&cast_named(
        &s,
        P0,
        "Test Doom",
        vec![Target::Object(token)],
    ));
    assert!(!on_bf(&s, token));
    assert_eq!(counters_on(&s, haunt), 1, "a token is no card");
}

/// Font of Agonies: paying 4 life puts four blood counters on it; removing
/// them (and {1}{B}) destroys a creature.
#[test]
fn font_of_agonies_counts_life_paid_and_destroys() {
    let payer = CardDefinition::artifact(OracleId::new("rna-b-payer"), "Test Payer", "{0}")
        .with_ability(
            Ability::activated(vec![Cost::PayLife(4)], vec![], Effect::draw(1))
                .with_text("Pay 4 life: Draw a card."),
        );
    let s = Scenario::new()
        .battlefield(P0, &[FONT_OF_AGONIES])
        .permanent(P0, payer)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .unknown_library(P0, 3)
        .build();
    let font = s.find_on_battlefield(P0, &FONT_OF_AGONIES).unwrap();
    let payer = s.find_on_battlefield_named(P0, "Test Payer").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let blood = CounterKind::Named("blood".to_string());
    let idx = ability_index(&s, font, "Destroy target creature");
    assert!(
        activate(
            &s,
            P0,
            font,
            idx,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "no blood counters yet"
    );
    let s = activate(&s, P0, payer, 0, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.object(font).unwrap().counter(&blood), 4);
    let s = resolve_top(&s);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            font,
            idx,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.object(font).unwrap().counter(&blood), 0);
}

/// Plague Wight: each creature blocking it gets -1/-1, even once the Wight
/// has left the battlefield before its ability resolves (ruling).
#[test]
fn plague_wight_shrinks_its_blockers_even_after_it_left() {
    let bounce = CardDefinition::instant(OracleId::new("rna-b-bounce"), "Test Bounce", "{0}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        );
    let s = Scenario::new()
        .battlefield(P0, &[PLAGUE_WIGHT])
        .card_in_hand(P0, bounce)
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let wight = s.find_on_battlefield(P0, &PLAGUE_WIGHT).unwrap();
    let bears: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect();
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[wight], P1);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            bears
                .iter()
                .map(|b| BlockDeclaration {
                    blocker: *b,
                    attacker: wight,
                })
                .collect(),
        )
        .build(),
    );
    assert_eq!(s.stack.len(), 1, "the trigger");
    let card = s.find_in_hand_named(P0, "Test Bounce").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(wight)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &PLAGUE_WIGHT).is_some());
    let s = resolve_top(&s);
    for b in bears {
        assert_eq!((s.power(b), s.toughness(b)), (Some(1), Some(1)));
    }
}

/// Cry of the Carnarium: only creatures that would die are exiled; a
/// creature card discarded afterwards goes to the graveyard as usual.
#[test]
fn cry_of_the_carnarium_leaves_discarded_creature_cards_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[CRY_OF_THE_CARNARIUM, DIVEST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &CRY_OF_THE_CARNARIUM,
        vec![],
        Payment::from_pool(),
    ));
    // Divest on yourself: you choose the creature card in your hand.
    let c = resolve_top(&cast(
        &c,
        P0,
        &DIVEST,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let c = if c.pending.is_some() {
        let bears = c.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
        choose(&c, P0, vec![bears])
    } else {
        c
    };
    assert!(c.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Each player sacrifices at once (rule 101.4) ------------------------------

/// P0's "Whenever one or more creatures die, you gain 1 life.": a group of
/// creatures dying at the same time is one event, so one life.
fn sweep_mourner() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-mourner"), "Mourner", "{0}").with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::dies(ObjectFilter::creature())),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever one or more creatures die, you gain 1 life."),
    )
}

/// Resolves the stack, answering each sacrifice with creatures first and
/// declining each payment.
fn sweep_drive(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..60 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice:
                    EffectChoice::Sacrifice {
                        count, candidates, ..
                    },
                ..
            }) => {
                let mut picks = candidates.clone();
                picks.sort_by_key(|id| !s.object(*id).is_some_and(|o| o.card.is_creature()));
                picks.truncate(count);
                choose(&s, player, picks)
            }
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::PayCost { .. },
                ..
            }) => pay(&s, player, None),
            Some(_) => break,
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Priest of Forgotten Gods (rule 101.4): targeting both players, each
/// loses 2 life and they sacrifice at the same time: one event (besides the
/// two creatures sacrificed to activate it, another).
#[test]
fn priest_of_forgotten_gods_sacrifices_are_one_event() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[PRIEST_OF_FORGOTTEN_GODS, GRIZZLY_BEARS, SAVANNAH_LIONS],
        )
        .permanent(P0, sweep_mourner())
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .build();
    let priest = s
        .find_on_battlefield(P0, &PRIEST_OF_FORGOTTEN_GODS)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, priest, "Sacrifice two other creatures");
    let s = activate(
        &s,
        P0,
        priest,
        i,
        vec![Target::Player(P0), Target::Player(P1)],
        sacrificing(&[bears, lions]),
    )
    .unwrap();
    let s = sweep_drive(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &PRIEST_OF_FORGOTTEN_GODS).is_some());
    // 20 - 2, +1 for the cost's two creatures, +1 for the two sacrificed
    // together.
    assert_eq!(s.player(P0).life, 20);
}

/// Awaken the Erstwhile: every hand is discarded at the same time (rule
/// 608.2e).
#[test]
fn awaken_the_erstwhile_discards_both_hands_at_once() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(EventFilter::discarded(Who::Any)),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever one or more cards are discarded, you gain 1 life."),
        );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .hand(P0, &[AWAKEN_THE_ERSTWHILE, GRIZZLY_BEARS])
        .hand(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AWAKEN_THE_ERSTWHILE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "one trigger");
}
