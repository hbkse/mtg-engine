//! Ravnica Allegiance (RNA): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn rna_r_spectacle() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    }
}

#[test]
fn skewer_the_critics_full_cost_and_spectacle() {
    let s = Scenario::new()
        .hand(P0, &[SKEWER_THE_CRITICS, SKEWER_THE_CRITICS])
        .mana(P0, ManaType::Red, 4)
        .build();
    // No opponent has lost life: spectacle isn't available.
    assert!(
        try_cast(
            &s,
            P0,
            &SKEWER_THE_CRITICS,
            vec![Target::Player(P1)],
            rna_r_spectacle()
        )
        .is_err()
    );
    // For {2}{R}: 3 damage.
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKEWER_THE_CRITICS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    // P1 lost life this turn: the second costs only {R}.
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKEWER_THE_CRITICS,
        vec![Target::Player(P1)],
        rna_r_spectacle(),
    ));
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

// ----- helpers for the cards below ---------------------------------------------------------

fn hand_size(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

fn gy_size(s: &GameState, p: PlayerId) -> usize {
    s.player(p).graveyard.len()
}

fn damage_on(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).unwrap().damage
}

/// Passes priority to the declare-attackers decision of P0 (the scenario
/// starts in the precombat main phase).
fn to_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { player: P0 }))
    })
}

/// P0 attacks P1 with `attackers`.
fn attack_p1(s: &GameState, attackers: &[ObjectId]) -> GameState {
    attack(&to_attackers(s), P0, attackers, P1)
}

/// Can P1 declare `blocker` as a blocker of `attacker` now?
fn can_block(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    apply(
        s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

fn at_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

// ----- Amplifire ---------------------------------------------------------------------------

/// Amplifire: at upkeep reveal until a creature; base P/T become twice
/// that card's until your next turn; all revealed cards go to the bottom.
#[test]
fn amplifire_doubles_the_revealed_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[AMPLIFIRE])
        .step(Step::End)
        .active_player(P1)
        .library(P0, &[FOREST, ISLAND, SERRA_ANGEL, MOUNTAIN])
        .unknown_library(P0, 3)
        .unknown_library(P1, 5)
        .build();
    let me = s.find_on_battlefield(P0, &AMPLIFIRE).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!((s.power(me), s.toughness(me)), (Some(8), Some(8)));
    // Three revealed cards went to the bottom; the Mountain is on top.
    let names: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(names[0], "Mountain");
    assert_eq!(names.len(), 7);
    assert!(names[4..].contains(&"Serra Angel".to_string()));
}

/// Amplifire with no creature in the library becomes 0/0.
#[test]
fn amplifire_without_a_creature_becomes_zero_zero() {
    let s = Scenario::new()
        .battlefield(P0, &[AMPLIFIRE])
        .step(Step::End)
        .active_player(P1)
        .library(P0, &[FOREST, ISLAND])
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield(P0, &AMPLIFIRE).is_none(), "0/0 dies");
}

// ----- Burning-Tree Vandal -----------------------------------------------------------------

#[test]
fn burning_tree_vandal_riots_and_loots_when_attacking() {
    let s = Scenario::new()
        .hand(P0, &[BURNING_TREE_VANDAL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURNING_TREE_VANDAL,
        vec![],
        Payment::from_pool(),
    ));
    let me = enter_choice_for(&s, &BURNING_TREE_VANDAL);
    let s = option(&s, P0, 0);
    assert!(s.has_keyword(me, Keyword::Haste));
    let s = attack_p1(&s, &[me]);
    let s = resolve_top(&s);
    // Discard the Bears: draw a card.
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(hand_size(&s, P0), 1);
    assert_eq!(gy_size(&s, P0), 1);
}

#[test]
fn burning_tree_vandal_may_decline_to_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[BURNING_TREE_VANDAL])
        .hand(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let me = s.find_on_battlefield(P0, &BURNING_TREE_VANDAL).unwrap();
    let s = attack_p1(&s, &[me]);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert_eq!(hand_size(&s, P0), 1);
    assert_eq!(gy_size(&s, P0), 0);
}

// ----- Cavalcade of Calamity ---------------------------------------------------------------

#[test]
fn cavalcade_of_calamity_pings_for_small_attackers_only() {
    let s = Scenario::new()
        .battlefield(P0, &[CAVALCADE_OF_CALAMITY, LLANOWAR_ELVES, GRIZZLY_BEARS])
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack_p1(&s, &[elves, bears]);
    assert_eq!(s.stack.len(), 1, "only the 1/1 triggers");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn cavalcade_of_calamity_triggers_for_each_small_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[CAVALCADE_OF_CALAMITY, LLANOWAR_ELVES, LLANOWAR_ELVES])
        .build();
    let elves = s.find_all_on_battlefield(P0, &LLANOWAR_ELVES);
    let s = attack_p1(&s, &elves);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 18);
}

// ----- Clamor Shaman -----------------------------------------------------------------------

#[test]
fn clamor_shaman_riots_and_stops_a_blocker() {
    let s = Scenario::new()
        .hand(P0, &[CLAMOR_SHAMAN])
        .mana(P0, ManaType::Red, 3)
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_GHOUL])
        .build();
    let s = resolve_top(&cast(&s, P0, &CLAMOR_SHAMAN, vec![], Payment::from_pool()));
    let me = enter_choice_for(&s, &CLAMOR_SHAMAN);
    let s = option(&s, P0, 0);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ghoul = s.find_on_battlefield(P1, &GRIZZLY_GHOUL).unwrap();
    let s = attack_p1(&s, &[me]);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let s = at_blockers(&s);
    assert!(!can_block(&s, bears, me));
    assert!(can_block(&s, ghoul, me));
}

// ----- Dagger Caster -----------------------------------------------------------------------

#[test]
fn dagger_caster_pings_opponent_and_their_creatures_only() {
    let s = Scenario::new()
        .hand(P0, &[DAGGER_CASTER])
        .mana(P0, ManaType::Red, 4)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &DAGGER_CASTER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(damage_on(&s, theirs), 1);
    assert_eq!(damage_on(&s, mine), 0);
}

// ----- Deface ------------------------------------------------------------------------------

fn deface(s: &GameState, targets: Vec<Target>, mode: usize) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &DEFACE).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

#[test]
fn deface_destroys_an_artifact_or_a_defender() {
    let s = Scenario::new()
        .hand(P0, &[DEFACE])
        .mana(P0, ManaType::Red, 1)
        .battlefield(P1, &[SOL_RING, SPEAR_SPEWER, GRIZZLY_BEARS])
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let spewer = s.find_on_battlefield(P1, &SPEAR_SPEWER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        deface(&s, vec![Target::Object(bears)], 1).is_err(),
        "no defender"
    );
    assert!(deface(&s, vec![Target::Object(bears)], 0).is_err());
    assert!(deface(&s, vec![Target::Object(spewer)], 0).is_err());
    assert!(deface(&s, vec![Target::Object(ring)], 1).is_err());
    let a = resolve_top(&deface(&s, vec![Target::Object(ring)], 0).unwrap());
    assert!(a.find_on_battlefield(P1, &SOL_RING).is_none());
    let b = resolve_top(&deface(&s, vec![Target::Object(spewer)], 1).unwrap());
    assert!(b.find_on_battlefield(P1, &SPEAR_SPEWER).is_none());
    assert!(b.find_on_battlefield(P1, &SOL_RING).is_some());
}

// ----- Electrodominance --------------------------------------------------------------------

#[test]
fn electrodominance_deals_x_and_casts_a_cheap_spell_free() {
    let s = Scenario::new()
        .hand(P0, &[ELECTRODOMINANCE, GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast_x(
        &s,
        P0,
        &ELECTRODOMINANCE,
        vec![Target::Player(P1)],
        2,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    // Only the mana value 2 Bears are eligible (the Angel costs 4): offered
    // at once.
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastIfAble { card, .. },
                ..
            }) if card == bears
        ),
        "{:?}",
        s.pending
    );
    let s = cast_from(&s, P0, bears, vec![], free()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

#[test]
fn electrodominance_can_only_choose_spells_up_to_x() {
    let s = Scenario::new()
        .hand(P0, &[ELECTRODOMINANCE, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast_x(
        &s,
        P0,
        &ELECTRODOMINANCE,
        vec![Target::Player(P1)],
        2,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.pending.is_none(), "nothing with mana value 2 or less");
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

// ----- Feral Maaka -------------------------------------------------------------------------

#[test]
fn feral_maaka_is_a_vanilla_two_two() {
    let s = Scenario::new().battlefield(P0, &[FERAL_MAAKA]).build();
    let id = s.find_on_battlefield(P0, &FERAL_MAAKA).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
}

// ----- Flames of the Raze-Boar -------------------------------------------------------------

#[test]
fn flames_of_the_raze_boar_second_half_needs_power_four() {
    let setup = |power: i32| {
        let bruiser = CardDefinition::creature(
            OracleId::new("rna-r-bruiser"),
            "Test Bruiser",
            "{0}",
            &["Giant"],
            power,
            5,
        );
        Scenario::new()
            .hand(P0, &[FLAMES_OF_THE_RAZE_BOAR])
            .mana(P0, ManaType::Red, 6)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .permanent(P0, bruiser)
            .battlefield(P1, &[SERRA_ANGEL, SERRA_ANGEL, GRIZZLY_BEARS])
            .build()
    };
    for (power, others_hit) in [(3, false), (4, true)] {
        let s = setup(power);
        let angels = s.find_all_on_battlefield(P1, &SERRA_ANGEL);
        let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &FLAMES_OF_THE_RAZE_BOAR,
            vec![Target::Object(angels[0])],
            Payment::from_pool(),
        ));
        assert!(
            s.object(angels[0]).is_none()
                || s.find_on_battlefield(P1, &SERRA_ANGEL) != Some(angels[0])
        );
        assert_eq!(
            s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
            others_hit,
            "power {power}"
        );
        let other = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        assert_eq!(damage_on(&s, other), if others_hit { 2 } else { 0 });
        assert_eq!(damage_on(&s, mine), 0, "never your own creatures");
    }
}

// ----- Gates Ablaze ------------------------------------------------------------------------

#[test]
fn gates_ablaze_deals_damage_equal_to_your_gates() {
    let s = Scenario::new()
        .hand(P0, &[GATES_ABLAZE])
        .mana(P0, ManaType::Red, 3)
        .battlefield(P0, &[AZORIUS_GUILDGATE, GRUUL_GUILDGATE, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, AZORIUS_GUILDGATE])
        .build();
    let s = resolve_top(&cast(&s, P0, &GATES_ABLAZE, vec![], Payment::from_pool()));
    // Two Gates are yours (theirs doesn't count): both Bears die.
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

#[test]
fn gates_ablaze_with_no_gates_does_nothing() {
    let s = Scenario::new()
        .hand(P0, &[GATES_ABLAZE])
        .mana(P0, ManaType::Red, 3)
        .battlefield(P1, &[GRIZZLY_BEARS, AZORIUS_GUILDGATE])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &GATES_ABLAZE, vec![], Payment::from_pool()));
    assert_eq!(damage_on(&s, bears), 0);
}

// ----- Ghor-Clan Wrecker -------------------------------------------------------------------

#[test]
fn ghor_clan_wrecker_riots_and_has_menace() {
    let s = Scenario::new()
        .hand(P0, &[GHOR_CLAN_WRECKER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GHOR_CLAN_WRECKER,
        vec![],
        Payment::from_pool(),
    ));
    let me = enter_choice_for(&s, &GHOR_CLAN_WRECKER);
    let counter = option(&s, P0, 1);
    assert_eq!(counter.power(me), Some(3));
    assert!(!counter.has_keyword(me, Keyword::Haste));
    assert!(counter.has_keyword(me, Keyword::Menace));
    let haste = option(&s, P0, 0);
    assert!(haste.has_keyword(me, Keyword::Haste));
    assert_eq!(haste.power(me), Some(2));
}

// ----- Goblin Gathering --------------------------------------------------------------------

#[test]
fn goblin_gathering_counts_copies_in_the_graveyard() {
    for in_gy in [0usize, 2] {
        let gy = vec![GOBLIN_GATHERING; in_gy];
        let s = Scenario::new()
            .hand(P0, &[GOBLIN_GATHERING])
            .mana(P0, ManaType::Red, 3)
            .graveyard(P0, &gy)
            .graveyard(P1, &[GOBLIN_GATHERING])
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &GOBLIN_GATHERING,
            vec![],
            Payment::from_pool(),
        ));
        let goblins = s
            .permanents()
            .filter(|o| o.card.oracle_id == Some(mtg_engine::cards::token_ids::GOBLIN_1_1_RED))
            .count();
        assert_eq!(goblins, 2 + in_gy, "it doesn't count itself or theirs");
    }
}

// ----- Gravel-Hide Goblin ------------------------------------------------------------------

#[test]
fn gravel_hide_goblin_pumps_with_green() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAVEL_HIDE_GOBLIN])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let me = s.find_on_battlefield(P0, &GRAVEL_HIDE_GOBLIN).unwrap();
    let idx = ability_index(&s, me, "+2/+2");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(me), s.toughness(me)), (Some(4), Some(3)));
}

// ----- Immolation Shaman -------------------------------------------------------------------

#[test]
fn immolation_shaman_punishes_opponents_activations() {
    let s = Scenario::new()
        .battlefield(P0, &[IMMOLATION_SHAMAN])
        .battlefield(P1, &[SPEAR_SPEWER, FOREST])
        .active_player(P1)
        .build();
    let spewer = s.find_on_battlefield(P1, &SPEAR_SPEWER).unwrap();
    let idx = ability_index(&s, spewer, "1 damage to each player");
    let a = activate(&s, P1, spewer, idx, vec![], Payment::default()).unwrap();
    assert_eq!(a.stack.len(), 2, "the trigger above the ability");
    let a = resolve_top(&a);
    assert_eq!(a.player(P1).life, 19, "the Shaman's damage first");
    assert_eq!(a.player(P0).life, 20);
    let a = resolve_top(&a);
    assert_eq!(a.player(P1).life, 18);
    assert_eq!(a.player(P0).life, 19);
    // A mana ability doesn't trigger it.
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let b = activate_for_mana(&s, P1, forest, 0, Payment::default(), ManaType::Green).unwrap();
    assert!(b.stack.is_empty());
    assert_eq!(b.player(P1).life, 20);
}

#[test]
fn immolation_shaman_ignores_your_own_activations_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[IMMOLATION_SHAMAN, SPEAR_SPEWER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let spewer = s.find_on_battlefield(P0, &SPEAR_SPEWER).unwrap();
    let me = s.find_on_battlefield(P0, &IMMOLATION_SHAMAN).unwrap();
    let idx = ability_index(&s, spewer, "1 damage to each player");
    let a = activate(&s, P0, spewer, idx, vec![], Payment::default()).unwrap();
    assert_eq!(a.stack.len(), 1, "own activation: no trigger");
    let idx = ability_index(&s, me, "+3/+3");
    let b = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    assert_eq!((b.power(me), b.toughness(me)), (Some(4), Some(6)));
    assert!(b.has_keyword(me, Keyword::Menace));
}

// ----- Light Up the Stage ------------------------------------------------------------------

#[test]
fn light_up_the_stage_exiles_two_you_may_play() {
    let s = Scenario::new()
        .hand(P0, &[LIGHT_UP_THE_STAGE])
        .mana(P0, ManaType::Red, 3)
        .library(P0, &[MOUNTAIN, GRIZZLY_BEARS, FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHT_UP_THE_STAGE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
    // The land can be played from exile.
    let mountain = exiled(&s, &MOUNTAIN);
    let s = act(&s, GameAction::play_land(P0, mountain).build());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

#[test]
fn light_up_the_stage_spectacle_costs_r_after_life_loss() {
    let s = Scenario::new()
        .hand(P0, &[LIGHT_UP_THE_STAGE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 5)
        .build();
    assert!(
        try_cast(&s, P0, &LIGHT_UP_THE_STAGE, vec![], rna_r_spectacle()).is_err(),
        "no life lost yet"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHT_UP_THE_STAGE,
        vec![],
        rna_r_spectacle(),
    ));
    assert_eq!(s.exile.len(), 2);
}

// ----- Rix Maadi Reveler -------------------------------------------------------------------

#[test]
fn rix_maadi_reveler_loots_normally() {
    let s = Scenario::new()
        .hand(P0, &[RIX_MAADI_REVELER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RIX_MAADI_REVELER,
        vec![],
        Payment::from_pool(),
    ));
    // The Bears are the only card: discarded at once, then one is drawn.
    let s = resolve_top(&s);
    assert_eq!(hand_size(&s, P0), 1);
    assert_eq!(gy_size(&s, P0), 1);
}

#[test]
fn rix_maadi_reveler_spectacle_discards_hand_and_draws_three() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                RIX_MAADI_REVELER,
                LIGHTNING_BOLT,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
            ],
        )
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 8)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(&s, P0, &RIX_MAADI_REVELER, vec![], rna_r_spectacle()));
    let s = resolve_top(&s);
    assert_eq!(hand_size(&s, P0), 3);
    assert_eq!(gy_size(&s, P0), 3, "bolt and the two Bears");
}

// ----- Rubble Reading ----------------------------------------------------------------------

#[test]
fn rubble_reading_destroys_a_land_and_scries() {
    let s = Scenario::new()
        .hand(P0, &[RUBBLE_READING])
        .mana(P0, ManaType::Red, 4)
        .battlefield(P1, &[FOREST, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RUBBLE_READING,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUBBLE_READING,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

// ----- Rumbling Ruin -----------------------------------------------------------------------

#[test]
fn rumbling_ruin_stops_small_creatures_from_blocking() {
    let s = Scenario::new()
        .hand(P0, &[RUMBLING_RUIN])
        .mana(P0, ManaType::Red, 6)
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &RUMBLING_RUIN,
        vec![],
        Payment::from_pool(),
    )));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack_p1(&s, &[elves]);
    let s = at_blockers(&s);
    // Two counters: creatures with power 2 or less can't block.
    assert!(!can_block(&s, bears, elves));
    assert!(can_block(&s, angel, elves));
}

#[test]
fn rumbling_ruin_without_counters_stops_only_power_zero_creatures() {
    let wall = CardDefinition::creature(
        OracleId::new("rna-r-wall"),
        "Test Wall",
        "{0}",
        &["Wall"],
        0,
        4,
    );
    let s = Scenario::new()
        .hand(P0, &[RUMBLING_RUIN])
        .mana(P0, ManaType::Red, 6)
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P1, wall)
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &RUMBLING_RUIN,
        vec![],
        Payment::from_pool(),
    )));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let wall = s.find_on_battlefield_named(P1, "Test Wall").unwrap();
    let s = attack_p1(&s, &[elves]);
    let s = at_blockers(&s);
    assert!(can_block(&s, bears, elves));
    assert!(!can_block(&s, wall, elves));
}

// ----- Scorchmark --------------------------------------------------------------------------

#[test]
fn scorchmark_exiles_the_creature_if_it_dies_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[SCORCHMARK])
        .mana(P0, ManaType::Red, 2)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCORCHMARK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.exile.len(), 1);
}

#[test]
fn scorchmark_leaves_a_survivor_alone() {
    let s = Scenario::new()
        .hand(P0, &[SCORCHMARK])
        .mana(P0, ManaType::Red, 2)
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCORCHMARK,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(damage_on(&s, angel), 2);
}

// ----- Skarrgan Hellkite -------------------------------------------------------------------

#[test]
fn skarrgan_hellkite_riots_and_divides_damage_only_with_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[SKARRGAN_HELLKITE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKARRGAN_HELLKITE,
        vec![],
        Payment::from_pool(),
    ));
    let me = enter_choice_for(&s, &SKARRGAN_HELLKITE);
    let with_haste = option(&s, P0, 0);
    let with_counter = option(&s, P0, 1);
    assert!(with_haste.has_keyword(me, Keyword::Flying));
    assert!(with_haste.has_keyword(me, Keyword::Haste));
    assert_eq!(with_counter.power(me), Some(5));

    let idx = ability_index(&with_counter, me, "divided");
    let ready = |s: &GameState| {
        let mut s = s.clone();
        s.player_mut(P0).mana_pool.add(ManaType::Red, 4);
        s
    };
    // Haste, no counter: refused.
    assert!(
        activate(
            &ready(&with_haste),
            P0,
            me,
            idx,
            vec![Target::Player(P1), Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    // With the counter: all 2 on one target (listed twice).
    let one = resolve_top(
        &activate(
            &ready(&with_counter),
            P0,
            me,
            idx,
            vec![Target::Player(P1), Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(one.player(P1).life, 18);
}

#[test]
fn skarrgan_hellkite_splits_two_damage_between_two_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[SKARRGAN_HELLKITE])
        .counters(P0, &SKARRGAN_HELLKITE, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let me = s.find_on_battlefield(P0, &SKARRGAN_HELLKITE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let idx = ability_index(&s, me, "divided");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Player(P1), Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(damage_on(&s, bears), 1);
}

// ----- Smelt-Ward Ignus --------------------------------------------------------------------

#[test]
fn smelt_ward_ignus_steals_a_small_creature_for_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SMELT_WARD_IGNUS])
        .mana(P0, ManaType::Red, 3)
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let me = s.find_on_battlefield(P0, &SMELT_WARD_IGNUS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let idx = ability_index(&s, me, "Gain control");
    assert!(
        activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "power 4 is too big"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &SMELT_WARD_IGNUS).is_none());
    let stolen = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.object(stolen).unwrap().tapped, "untapped");
    assert!(s.has_keyword(stolen, Keyword::Haste));
    // It goes home at end of turn.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn smelt_ward_ignus_is_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[SMELT_WARD_IGNUS])
        .mana(P0, ManaType::Red, 3)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .active_player(P1)
        .build();
    let me = s.find_on_battlefield(P0, &SMELT_WARD_IGNUS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let idx = ability_index(&s, me, "Gain control");
    assert!(
        activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Spear Spewer ------------------------------------------------------------------------

#[test]
fn spear_spewer_pings_each_player() {
    let s = Scenario::new().battlefield(P0, &[SPEAR_SPEWER]).build();
    let me = s.find_on_battlefield(P0, &SPEAR_SPEWER).unwrap();
    let idx = ability_index(&s, me, "1 damage to each player");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::default()).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
    assert!(s.has_keyword(me, Keyword::Defender));
}

// ----- Spikewheel Acrobat ------------------------------------------------------------------

#[test]
fn spikewheel_acrobat_spectacle_costs_two_r() {
    let s = Scenario::new()
        .hand(P0, &[SPIKEWHEEL_ACROBAT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 4)
        .build();
    assert!(try_cast(&s, P0, &SPIKEWHEEL_ACROBAT, vec![], rna_r_spectacle()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPIKEWHEEL_ACROBAT,
        vec![],
        rna_r_spectacle(),
    ));
    let me = s.find_on_battlefield(P0, &SPIKEWHEEL_ACROBAT).unwrap();
    assert_eq!((s.power(me), s.toughness(me)), (Some(5), Some(2)));
    assert_eq!(
        s.player(P0).mana_pool.total(),
        0,
        "{{2}}{{R}} after the bolt's {{R}}"
    );
}

// ----- Storm Strike ------------------------------------------------------------------------

#[test]
fn storm_strike_pumps_gives_first_strike_and_scries() {
    let s = Scenario::new()
        .hand(P0, &[STORM_STRIKE])
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STORM_STRIKE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(2)));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

// ----- Tin Street Dodger -------------------------------------------------------------------

#[test]
fn tin_street_dodger_is_blockable_only_by_defenders_once_activated() {
    let s = Scenario::new()
        .battlefield(P0, &[TIN_STREET_DODGER])
        .mana(P0, ManaType::Red, 1)
        .battlefield(P1, &[GRIZZLY_BEARS, SPEAR_SPEWER])
        .build();
    let me = s.find_on_battlefield(P0, &TIN_STREET_DODGER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let spewer = s.find_on_battlefield(P1, &SPEAR_SPEWER).unwrap();
    assert!(s.has_keyword(me, Keyword::Haste));
    // Unactivated: anyone can block.
    let plain = at_blockers(&attack_p1(&s, &[me]));
    assert!(can_block(&plain, bears, me));
    let idx = ability_index(&s, me, "can't be blocked");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    let s = at_blockers(&attack_p1(&s, &[me]));
    assert!(!can_block(&s, bears, me));
    assert!(can_block(&s, spewer, me));
}

// ----- Ragefire ----------------------------------------------------------------------------

#[test]
fn ragefire_deals_three_to_a_creature_only() {
    let s = Scenario::new()
        .hand(P0, &[RAGEFIRE])
        .mana(P0, ManaType::Red, 2)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RAGEFIRE,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAGEFIRE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Mirror March: a Grizzly Bears entering makes one hasty token copy per
/// flip won before the first lost (none on some seeds, some on others).
#[test]
fn mirror_march_copies_for_each_flip_won() {
    let tokens = |seed: u64| {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[MIRROR_MARCH])
            .hand(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
        let s = resolve_top(&s);
        let copies: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.card.is_token && o.card.name == "Grizzly Bears")
            .map(|o| o.id)
            .collect();
        assert!(copies.iter().all(|id| s.has_keyword(*id, Keyword::Haste)));
        copies.len()
    };
    let counts: Vec<usize> = (0..20).map(tokens).collect();
    assert!(
        counts.contains(&0) && counts.iter().any(|n| *n >= 1),
        "{counts:?}"
    );
}

/// Rumbling Ruin's ruling: the number of counters is counted as the ability
/// resolves and doesn't change later in the turn.
#[test]
fn rumbling_ruin_number_is_fixed_as_it_resolves() {
    let grow = CardDefinition::instant(OracleId::new("rna-r-grow"), "Test Grow", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        },
    );
    let three = CardDefinition::creature(
        OracleId::new("rna-r-three"),
        "Test Three",
        "{0}",
        &["Giant"],
        3,
        3,
    );
    let s = Scenario::new()
        .hand(P0, &[RUMBLING_RUIN])
        .card_in_hand(P0, grow)
        .mana(P0, ManaType::Red, 6)
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .permanent(P1, three)
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &RUMBLING_RUIN,
        vec![],
        Payment::from_pool(),
    )));
    // A third counter after it resolved.
    let g = s.find_in_hand_named(P0, "Test Grow").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, g, vec![Target::Object(elves)], Payment::from_pool()).unwrap(),
    );
    let three = s.find_on_battlefield_named(P1, "Test Three").unwrap();
    let s = attack_p1(&s, &[elves]);
    let s = at_blockers(&s);
    assert!(can_block(&s, three, elves), "power 3 > the counted 2");
}
