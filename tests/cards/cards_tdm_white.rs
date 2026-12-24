//! Behaviour tests for the white Tarkir: Dragonstorm (TDM) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// A test Dragon that costs {R}.
fn test_dragon() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-tdm-dragon"),
        "Test Dragon",
        "{R}",
        &["Dragon"],
        1,
        1,
    )
}

fn soldiers(s: &GameState, player: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == "Soldier Token")
        .count()
}

/// Teeming Dragonstorm: "When this enchantment enters, create two 2/2 white
/// Soldier creature tokens. When a Dragon you control enters, return this
/// enchantment to its owner's hand."
#[test]
fn teeming_dragonstorm_makes_soldiers_and_returns_when_a_dragon_enters() {
    let s = Scenario::new()
        .hand(P0, &[TEEMING_DRAGONSTORM])
        .card_in_hand(P0, test_dragon())
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(&s, P0, &TEEMING_DRAGONSTORM, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(soldiers(&s, P0), 2);
    let tokens: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Soldier Token")
        .map(|o| o.id)
        .collect();
    assert!(
        tokens
            .iter()
            .all(|t| (s.power(*t), s.toughness(*t)) == (Some(2), Some(2)))
    );
    assert!(s.find_on_battlefield(P0, &TEEMING_DRAGONSTORM).is_some());

    // A Dragon entering returns it to hand; the tokens stay.
    let s = cast(
        &s,
        P0,
        &OracleId::new("test-tdm-dragon"),
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &TEEMING_DRAGONSTORM).is_none());
    assert!(s.find_in_hand(P0, &TEEMING_DRAGONSTORM).is_some());
    assert_eq!(soldiers(&s, P0), 2);
}

/// "A Dragon you control": an opponent's Dragon and a non-Dragon don't
/// return it.
#[test]
fn teeming_dragonstorm_ignores_other_players_dragons_and_non_dragons() {
    let s = Scenario::new()
        .battlefield(P0, &[TEEMING_DRAGONSTORM])
        .active_player(P1)
        .card_in_hand(P1, test_dragon())
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &OracleId::new("test-tdm-dragon"),
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &TEEMING_DRAGONSTORM).is_some(),
        "an opponent's Dragon"
    );

    let s = Scenario::new()
        .battlefield(P0, &[TEEMING_DRAGONSTORM])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &TEEMING_DRAGONSTORM).is_some(),
        "not a Dragon"
    );
}

/// The Warrior tokens P0 controls.
fn warrior_tokens(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == "Warrior Token" && o.card.is_token && o.controller == P0)
        .map(|o| o.id)
        .collect()
}

/// The white Spirit tokens P0 controls.
fn spirit_tokens(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == "Spirit Token" && o.card.is_token && o.controller == P0)
        .map(|o| o.id)
        .collect()
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

// ----- Dragonback Lancer ------------------------------------------------------

/// Mobilize 1: a tapped and attacking Warrior, sacrificed at the next end
/// step.
#[test]
fn dragonback_lancer_mobilizes_one_warrior() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONBACK_LANCER])
        .step(Step::DeclareAttackers)
        .build();
    let lancer = s.find_on_battlefield(P0, &DRAGONBACK_LANCER).unwrap();
    assert!(s.has_keyword(lancer, Keyword::Flying));
    let s = settle(&attack(&s, P0, &[lancer], P1));
    let tokens = warrior_tokens(&s);
    assert_eq!(tokens.len(), 1);
    let warrior = s.object(tokens[0]).unwrap();
    assert!(warrior.tapped);
    assert_eq!(warrior.attacking, Some(AttackTarget::Player(P1)));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(warrior_tokens(&s).is_empty());
    assert_eq!(
        s.player(P1).life,
        16,
        "3 from the Lancer, 1 from the Warrior"
    );
}

// ----- Fortress Kin-Guard -----------------------------------------------------

/// "When this creature enters, it endures 1": a +1/+1 counter on it ...
#[test]
fn fortress_kin_guard_endures_with_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[FORTRESS_KIN_GUARD])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = cast(&s, P0, &FORTRESS_KIN_GUARD, vec![], Payment::from_pool());
    let s = settle(&s);
    let s = settle(&s);
    let guard = s.find_on_battlefield(P0, &FORTRESS_KIN_GUARD).unwrap();
    // 0: the counters, 1: the Spirit.
    let s = settle(&option(&s, P0, 0));
    assert_eq!(s.power(guard), Some(2));
    assert_eq!(s.toughness(guard), Some(3));
    assert!(spirit_tokens(&s).is_empty());
}

/// ... or a 1/1 white Spirit creature token.
#[test]
fn fortress_kin_guard_endures_with_a_spirit() {
    let s = Scenario::new()
        .hand(P0, &[FORTRESS_KIN_GUARD])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = cast(&s, P0, &FORTRESS_KIN_GUARD, vec![], Payment::from_pool());
    let s = settle(&settle(&s));
    let guard = s.find_on_battlefield(P0, &FORTRESS_KIN_GUARD).unwrap();
    let s = settle(&option(&s, P0, 1));
    assert_eq!(s.power(guard), Some(1));
    let spirits = spirit_tokens(&s);
    assert_eq!(spirits.len(), 1);
    assert_eq!(s.power(spirits[0]), Some(1));
    assert_eq!(s.toughness(spirits[0]), Some(1));
    assert!(
        s.object(spirits[0])
            .unwrap()
            .card
            .colors
            .contains(&Color::White)
    );
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn in_exile(s: &GameState, card: &OracleId) -> bool {
    s.exile
        .iter()
        .any(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
}

/// Activates the loyalty ability of P0's `walker` whose text contains `cost`.
fn loyalty(s: &GameState, walker: &OracleId, cost: &str, targets: Vec<Target>) -> GameState {
    let id = s.find_on_battlefield(P0, walker).unwrap();
    let i = ability_index(s, id, cost);
    activate(s, P0, id, i, targets, Payment::from_pool()).unwrap()
}

/// Arashin Sunshield: "When this creature enters, exile up to two target
/// cards from a single graveyard."
#[test]
fn arashin_sunshield_exiles_two_cards_from_a_single_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[ARASHIN_SUNSHIELD])
        .graveyard(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .graveyard(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = cast(&s, P0, &ARASHIN_SUNSHIELD, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let elves = s.find_in_graveyard(P0, &LLANOWAR_ELVES).unwrap();
    // Two different graveyards are refused.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear), Target::Object(elves)],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bear), Target::Object(lions)]);
    let s = resolve_top(&s);
    assert!(in_exile(&s, &BEAR_CUB));
    assert!(in_exile(&s, &SAVANNAH_LIONS));
    assert!(s.find_in_graveyard(P0, &LLANOWAR_ELVES).is_some());
}

/// Arashin Sunshield: "{W}, {T}: Tap target creature."
#[test]
fn arashin_sunshield_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ARASHIN_SUNSHIELD])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .build();
    let sunshield = s.find_on_battlefield(P0, &ARASHIN_SUNSHIELD).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, sunshield, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sunshield,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bear).unwrap().tapped);
    assert!(s.object(sunshield).unwrap().tapped);
}

/// Bearer of Glory: "During your turn, this creature has first strike."
#[test]
fn bearer_of_glory_has_first_strike_only_on_your_turn() {
    let s = Scenario::new().battlefield(P0, &[BEARER_OF_GLORY]).build();
    let bearer = s.find_on_battlefield(P0, &BEARER_OF_GLORY).unwrap();
    assert!(s.has_keyword(bearer, Keyword::FirstStrike));
    let s = Scenario::new()
        .battlefield(P0, &[BEARER_OF_GLORY])
        .active_player(P1)
        .build();
    let bearer = s.find_on_battlefield(P0, &BEARER_OF_GLORY).unwrap();
    assert!(!s.has_keyword(bearer, Keyword::FirstStrike));
}

/// Bearer of Glory: "{4}{W}: Creatures you control get +1/+1 until end of
/// turn."
#[test]
fn bearer_of_glory_pumps_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEARER_OF_GLORY, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 5)
        .build();
    let bearer = s.find_on_battlefield(P0, &BEARER_OF_GLORY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, bearer, "+1/+1");
    let s = resolve_top(&activate(&s, P0, bearer, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bearer), Some(3));
    assert_eq!(s.toughness(bear), Some(3));
    assert_eq!(s.power(lions), Some(2), "not an opponent's creature");
}

/// Clarion Conqueror: "Activated abilities of artifacts, creatures, and
/// planeswalkers can't be activated." (Mana abilities too; lands aren't
/// covered.)
#[test]
fn clarion_conqueror_stops_activated_abilities_of_artifacts_and_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[CLARION_CONQUEROR, DRAGONSTORM_GLOBE, FOREST])
        .battlefield(P1, &[BEARER_OF_GLORY])
        .mana(P1, ManaType::White, 5)
        .active_player(P1)
        .build();
    let conqueror = s.find_on_battlefield(P0, &CLARION_CONQUEROR).unwrap();
    assert!(s.has_keyword(conqueror, Keyword::Flying));
    let bearer = s.find_on_battlefield(P1, &BEARER_OF_GLORY).unwrap();
    let i = ability_index(&s, bearer, "+1/+1");
    assert!(activate(&s, P1, bearer, i, vec![], Payment::from_pool()).is_err());
    // The Globe's mana ability (index 1, after its static ability) works
    // without the Conqueror and not with it.
    let globe = s.find_on_battlefield(P0, &DRAGONSTORM_GLOBE).unwrap();
    let alone = Scenario::new()
        .battlefield(P0, &[DRAGONSTORM_GLOBE])
        .build();
    let alone_globe = alone.find_on_battlefield(P0, &DRAGONSTORM_GLOBE).unwrap();
    assert!(
        activate_for_mana(
            &alone,
            P0,
            alone_globe,
            1,
            Payment::from_pool(),
            ManaType::Red
        )
        .is_ok()
    );
    let s0 = Scenario::new()
        .battlefield(P0, &[CLARION_CONQUEROR, DRAGONSTORM_GLOBE, FOREST])
        .build();
    let globe0 = s0.find_on_battlefield(P0, &DRAGONSTORM_GLOBE).unwrap();
    assert!(activate_for_mana(&s0, P0, globe0, 1, Payment::from_pool(), ManaType::Red).is_err());
    let _ = globe;
    // A land's mana ability still works.
    let forest = s0.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(activate(&s0, P0, forest, 0, vec![], Payment::from_pool()).is_ok());
}

/// Coordinated Maneuver: damage equal to the number of creatures you
/// control to target creature or planeswalker.
#[test]
fn coordinated_maneuver_deals_damage_equal_to_your_creature_count() {
    let s = Scenario::new()
        .hand(P0, &[COORDINATED_MANEUVER])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // A player isn't a legal target.
    assert!(
        try_cast(
            &s,
            P0,
            &COORDINATED_MANEUVER,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &COORDINATED_MANEUVER,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

/// Coordinated Maneuver: "Destroy target enchantment."
#[test]
fn coordinated_maneuver_destroys_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[COORDINATED_MANEUVER])
        .battlefield(P1, &[TEEMING_DRAGONSTORM, BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let storm = s.find_on_battlefield(P1, &TEEMING_DRAGONSTORM).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // A creature isn't a legal target of this mode.
    assert!(
        cast_mode_result(&s, vec![Target::Object(bear)], 1).is_err(),
        "creature"
    );
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &COORDINATED_MANEUVER,
        vec![Target::Object(storm)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_on_battlefield(P1, &TEEMING_DRAGONSTORM).is_none());
}

fn cast_mode_result(
    s: &GameState,
    targets: Vec<Target>,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &COORDINATED_MANEUVER).unwrap();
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

/// Duty Beyond Death: sacrifice a creature as an additional cost; your
/// creatures gain indestructible and each gets a +1/+1 counter.
#[test]
fn duty_beyond_death_sacrifices_a_creature_and_buffs_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[DUTY_BEYOND_DEATH])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // Without the sacrifice it can't be cast.
    assert!(try_cast(&s, P0, &DUTY_BEYOND_DEATH, vec![], Payment::from_pool()).is_err());
    let s = cast(
        &s,
        P0,
        &DUTY_BEYOND_DEATH,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(lions)],
            ..Payment::from_pool()
        },
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    assert_eq!(plus_counters(&s, bear), 1);
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    assert_eq!(plus_counters(&s, theirs), 0);
    assert!(!s.has_keyword(theirs, Keyword::Indestructible));
}

/// Elspeth, Storm Slayer: "If one or more tokens would be created under
/// your control, twice that many of those tokens are created instead." The
/// +1 makes two Soldiers.
#[test]
fn elspeth_storm_slayer_doubles_her_soldier_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[ELSPETH_STORM_SLAYER])
        .build();
    let s = resolve_top(&loyalty(&s, &ELSPETH_STORM_SLAYER, "+1:", vec![]));
    let soldiers = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Soldier Token")
        .count();
    assert_eq!(soldiers, 2);
    // An opponent's tokens aren't doubled.
    let s = Scenario::new()
        .battlefield(P0, &[ELSPETH_STORM_SLAYER])
        .hand(P1, &[TEEMING_DRAGONSTORM])
        .active_player(P1)
        .mana(P1, ManaType::White, 4)
        .build();
    let s = cast(&s, P1, &TEEMING_DRAGONSTORM, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let soldiers = s
        .permanents()
        .filter(|o| o.controller == P1 && o.card.name == "Soldier Token")
        .count();
    assert_eq!(soldiers, 2);
}

/// Elspeth, Storm Slayer: "0: Put a +1/+1 counter on each creature you
/// control. Those creatures gain flying until your next turn."
#[test]
fn elspeth_storm_slayer_counters_and_flying_for_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[ELSPETH_STORM_SLAYER, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&loyalty(&s, &ELSPETH_STORM_SLAYER, "0:", vec![]));
    for id in [
        s.find_on_battlefield(P0, &BEAR_CUB).unwrap(),
        s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap(),
    ] {
        assert_eq!(plus_counters(&s, id), 1);
        assert!(s.has_keyword(id, Keyword::Flying));
    }
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(plus_counters(&s, theirs), 0);
    assert!(!s.has_keyword(theirs, Keyword::Flying));
    // Still flying on the opponent's turn ("until your next turn").
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End
    });
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// Elspeth, Storm Slayer: "−3: Destroy target creature an opponent
/// controls with mana value 3 or greater."
#[test]
fn elspeth_storm_slayer_destroys_a_big_opposing_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ELSPETH_STORM_SLAYER, SERRA_ANGEL])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .build();
    let mine = s
        .find_all_on_battlefield(P0, &SERRA_ANGEL)
        .first()
        .copied()
        .unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let walker = s.find_on_battlefield(P0, &ELSPETH_STORM_SLAYER).unwrap();
    let i = ability_index(&s, walker, "−3:");
    // Mana value 2 and your own creature are refused.
    for t in [bear, mine] {
        assert!(
            activate(
                &s,
                P0,
                walker,
                i,
                vec![Target::Object(t)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(&loyalty(
        &s,
        &ELSPETH_STORM_SLAYER,
        "−3:",
        vec![Target::Object(angel)],
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Furious Forebear: "Whenever a creature you control dies while this card
/// is in your graveyard, you may pay {1}{W}. If you do, return this card
/// from your graveyard to your hand."
#[test]
fn furious_forebear_returns_when_a_creature_you_control_dies() {
    let s = Scenario::new()
        .graveyard(P0, &[FURIOUS_FOREBEAR])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "the Forebear's trigger");
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.find_in_hand(P0, &FURIOUS_FOREBEAR).is_some());
    assert!(s.find_in_graveyard(P0, &FURIOUS_FOREBEAR).is_none());
}

/// Furious Forebear: declining the payment, or an opponent's creature
/// dying, leaves it in the graveyard.
#[test]
fn furious_forebear_stays_when_declined_or_an_opponents_creature_dies() {
    let s = Scenario::new()
        .graveyard(P0, &[FURIOUS_FOREBEAR])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "no trigger for the opponent's creature");
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(s.find_in_graveyard(P0, &FURIOUS_FOREBEAR).is_some());
    assert!(s.find_in_hand(P0, &FURIOUS_FOREBEAR).is_none());
}

/// Lightfoot Technique: a +1/+1 counter, flying and indestructible.
#[test]
fn lightfoot_technique_counter_flying_and_indestructible() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTFOOT_TECHNIQUE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTFOOT_TECHNIQUE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&s, bear), 1);
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
}

/// Loxodon Battle Priest: "At the beginning of combat on your turn, put a
/// +1/+1 counter on another target creature you control."
#[test]
fn loxodon_battle_priest_counters_another_creature_at_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[LOXODON_BATTLE_PRIEST, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let priest = s.find_on_battlefield(P0, &LOXODON_BATTLE_PRIEST).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && (s.pending.is_some() || !s.stack.is_empty())
    });
    let s = if s.pending.is_some() {
        // "Another" and "you control": neither itself nor their creature.
        for t in [priest, lions] {
            assert!(
                apply(
                    &s,
                    GameAction::ChooseTargets {
                        player: P0,
                        targets: vec![Target::Object(t)],
                    },
                    &ApplyFlags::NONE,
                )
                .is_err()
            );
        }
        choose_targets(&s, P0, vec![Target::Object(bear)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!(plus_counters(&s, priest), 0);
}

/// Mardu Devotee: "When this creature enters, scry 2."
#[test]
fn mardu_devotee_scries_two_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[MARDU_DEVOTEE])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast(&s, P0, &MARDU_DEVOTEE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { looked, .. },
            ..
        }) => assert_eq!(looked.len(), 2),
        other => panic!("expected a scry, got {other:?}"),
    }
}

/// Mardu Devotee: "{1}: Add {R}, {W}, or {B}. Activate only once each
/// turn."
#[test]
fn mardu_devotee_adds_mana_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[MARDU_DEVOTEE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let devotee = s.find_on_battlefield(P0, &MARDU_DEVOTEE).unwrap();
    // The ETB trigger is index 0, the mana ability index 1.
    let s = activate_for_mana(&s, P0, devotee, 1, Payment::from_pool(), ManaType::Black).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);
    assert!(activate_for_mana(&s, P0, devotee, 1, Payment::from_pool(), ManaType::Red).is_err());
    // Green isn't one of its colours.
    let s = Scenario::new()
        .battlefield(P0, &[MARDU_DEVOTEE])
        .mana(P0, ManaType::Green, 1)
        .build();
    let devotee = s.find_on_battlefield(P0, &MARDU_DEVOTEE).unwrap();
    assert!(activate_for_mana(&s, P0, devotee, 1, Payment::from_pool(), ManaType::Green).is_err());
}

/// Osseous Exhale: 5 damage to target attacking or blocking creature; with
/// a Dragon beheld, you also gain 2 life.
#[test]
fn osseous_exhale_hits_an_attacker_and_gains_life_if_a_dragon_was_beheld() {
    let build = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[SAVANNAH_LIONS])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[OSSEOUS_EXHALE])
            .card_in_hand(P0, test_dragon())
            .mana(P0, ManaType::White, 2)
            .build()
    };
    let s = build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[lions], P1);
    // A creature that isn't attacking or blocking can't be targeted.
    assert!(
        try_cast(
            &s,
            P0,
            &OSSEOUS_EXHALE,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let after = resolve_top(&cast(
        &s,
        P0,
        &OSSEOUS_EXHALE,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(after.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    assert_eq!(after.player(P0).life, 20, "no Dragon beheld");

    let dragon = s
        .find_in_hand(P0, &OracleId::new("test-tdm-dragon"))
        .unwrap();
    let after = resolve_top(&cast(
        &s,
        P0,
        &OSSEOUS_EXHALE,
        vec![Target::Object(lions)],
        Payment {
            additional: vec![AdditionalCost::OptionalCost, AdditionalCost::Behold(dragon)],
            ..Payment::from_pool()
        },
    ));
    assert!(after.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    assert_eq!(after.player(P0).life, 22);
    assert!(
        after
            .find_in_hand(P0, &OracleId::new("test-tdm-dragon"))
            .is_some(),
        "beholding moves nothing"
    );
}

/// Poised Practitioner: "Flurry — Whenever you cast your second spell each
/// turn, put a +1/+1 counter on this creature. Scry 1."
#[test]
fn poised_practitioner_grows_on_the_second_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[POISED_PRACTITIONER])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let practitioner = s.find_on_battlefield(P0, &POISED_PRACTITIONER).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "the first spell doesn't trigger it");
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 3, "two bolts and the Flurry trigger");
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, practitioner), 1);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Boulderborn Dragon: "Whenever this creature attacks, surveil 1."
#[test]
fn boulderborn_dragon_surveils_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BOULDERBORN_DRAGON])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let dragon = s.find_on_battlefield(P0, &BOULDERBORN_DRAGON).unwrap();
    assert!(s.has_keyword(dragon, Keyword::Flying));
    assert!(s.has_keyword(dragon, Keyword::Vigilance));
    let s = attack(&s, P0, &[dragon], P1);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
}

/// A test gold instant that costs {R}{W}: 1 damage to target creature.
fn test_gold_bolt() -> CardDefinition {
    CardDefinition::instant(
        OracleId::new("test-tdm-gold-bolt"),
        "Test Gold Bolt",
        "{R}{W}",
    )
    .spell(vec![TargetSpec::creature()], Effect::damage(1, 0))
}

/// Dragonfire Blade: +2/+2 and hexproof from monocolored: a monocolored
/// source can't target the creature, a multicolored one can.
#[test]
fn dragonfire_blade_gives_plus_two_and_hexproof_from_monocolored() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P0, &[DRAGONFIRE_BLADE])
        .attached(P0, &DRAGONFIRE_BLADE, P0, &BEAR_CUB)
        .hand(P1, &[LIGHTNING_BOLT])
        .card_in_hand(P1, test_gold_bolt())
        .active_player(P1)
        .mana(P1, ManaType::Red, 2)
        .mana(P1, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P1,
            &OracleId::new("test-tdm-gold-bolt"),
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Dragonfire Blade: "Equip {4}. This ability costs {1} less to activate
/// for each color of the creature it targets."
#[test]
fn dragonfire_blade_equip_costs_one_less_per_color() {
    let build = |mana: u32, creature: OracleId| {
        Scenario::new()
            .battlefield(P0, &[DRAGONFIRE_BLADE, creature])
            .mana(P0, ManaType::Colorless, mana)
            .build()
    };
    // A green creature: {3}.
    let s = build(3, BEAR_CUB);
    let blade = s.find_on_battlefield(P0, &DRAGONFIRE_BLADE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = s
        .abilities_of(blade)
        .iter()
        .position(|a| matches!(a, Ability::EquipCostsLess { .. }))
        .unwrap();
    assert!(
        activate(
            &s,
            P0,
            blade,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_ok()
    );
    let s = build(2, BEAR_CUB);
    let blade = s.find_on_battlefield(P0, &DRAGONFIRE_BLADE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        activate(
            &s,
            P0,
            blade,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    // A colorless creature: the full {4}.
    let s = build(3, JADE_CAST_SENTINEL);
    let blade = s.find_on_battlefield(P0, &DRAGONFIRE_BLADE).unwrap();
    let sentinel = s.find_on_battlefield(P0, &JADE_CAST_SENTINEL).unwrap();
    assert!(
        activate(
            &s,
            P0,
            blade,
            i,
            vec![Target::Object(sentinel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = build(4, JADE_CAST_SENTINEL);
    let blade = s.find_on_battlefield(P0, &DRAGONFIRE_BLADE).unwrap();
    let sentinel = s.find_on_battlefield(P0, &JADE_CAST_SENTINEL).unwrap();
    assert!(
        activate(
            &s,
            P0,
            blade,
            i,
            vec![Target::Object(sentinel)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Dragonstorm Globe: "Each Dragon you control enters with an additional
/// +1/+1 counter on it." and "{T}: Add one mana of any color."
#[test]
fn dragonstorm_globe_adds_a_counter_to_dragons_and_makes_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONSTORM_GLOBE])
        .hand(P0, &[BEAR_CUB])
        .card_in_hand(P0, test_dragon())
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-tdm-dragon"),
        vec![],
        Payment::from_pool(),
    ));
    let dragon = s
        .find_on_battlefield(P0, &OracleId::new("test-tdm-dragon"))
        .unwrap();
    assert_eq!(plus_counters(&s, dragon), 1);
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(plus_counters(&s, bear), 0, "not a Dragon");
    // The mana ability (index 1, after the static ability).
    let globe = s.find_on_battlefield(P0, &DRAGONSTORM_GLOBE).unwrap();
    let s = activate_for_mana(&s, P0, globe, 1, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Dragonstorm Globe: "Each Dragon you control" is any Dragon permanent,
/// not only a creature: a Kindred Dragon artifact enters with the counter.
#[test]
fn dragonstorm_globe_counts_a_noncreature_dragon() {
    let mut kindred = CardDefinition::artifact(
        OracleId::new("test-tdm-kindred-dragon"),
        "Test Kindred Dragon",
        "{0}",
    )
    .with_subtypes(&["Dragon"]);
    kindred.types.insert(0, CardType::Kindred);
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONSTORM_GLOBE])
        .card_in_hand(P0, kindred)
        .build();
    let id = OracleId::new("test-tdm-kindred-dragon");
    let s = resolve_top(&cast(&s, P0, &id, vec![], Payment::from_pool()));
    let dragon = s.find_on_battlefield(P0, &id).unwrap();
    assert_eq!(plus_counters(&s, dragon), 1);
}

/// Embermouth Sentinel: you may search for a basic land and put it on top
/// of your library, or onto the battlefield tapped if you control a Dragon.
#[test]
fn embermouth_sentinel_puts_a_land_on_top_without_a_dragon() {
    let s = Scenario::new()
        .hand(P0, &[EMBERMOUTH_SENTINEL])
        .library(P0, &[ISLAND, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMBERMOUTH_SENTINEL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).library.first().copied(), Some(forest));
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
}

/// Embermouth Sentinel with a Dragon: the land enters tapped instead.
#[test]
fn embermouth_sentinel_puts_the_land_onto_the_battlefield_with_a_dragon() {
    let s = Scenario::new()
        .hand(P0, &[EMBERMOUTH_SENTINEL])
        .card_in_hand(P0, test_dragon())
        .library(P0, &[ISLAND, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-tdm-dragon"),
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMBERMOUTH_SENTINEL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let land = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(land).unwrap().tapped);
}

/// Embermouth Sentinel: declining the optional search leaves the library.
#[test]
fn embermouth_sentinel_search_is_optional() {
    let s = Scenario::new()
        .hand(P0, &[EMBERMOUTH_SENTINEL])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMBERMOUTH_SENTINEL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Jade-Cast Sentinel: "{2}, {T}: Put target card from a graveyard on the
/// bottom of its owner's library."
#[test]
fn jade_cast_sentinel_puts_a_graveyard_card_on_the_bottom_of_its_owners_library() {
    let s = Scenario::new()
        .battlefield(P0, &[JADE_CAST_SENTINEL])
        .graveyard(P1, &[BEAR_CUB])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let sentinel = s.find_on_battlefield(P0, &JADE_CAST_SENTINEL).unwrap();
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(sentinel, Keyword::Reach));
    let i = ability_index(&s, sentinel, "bottom of its owner's library");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sentinel,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
    assert!(find_in_library(&s, P1, &BEAR_CUB).is_some());
    let last = *s.player(P1).library.last().unwrap();
    assert_eq!(
        s.object(last).unwrap().card.oracle_id.as_ref(),
        Some(&BEAR_CUB)
    );
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// Rally the Monastery: costs {2} less if you've cast another spell this
/// turn.
#[test]
fn rally_the_monastery_costs_two_less_after_another_spell() {
    let s = Scenario::new()
        .hand(P0, &[RALLY_THE_MONASTERY, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    // Alone it costs {3}{W}.
    assert!(
        cast_mode_for(&s, RALLY_THE_MONASTERY, vec![], 0).is_err(),
        "no other spell cast yet"
    );
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(cast_mode_for(&s, RALLY_THE_MONASTERY, vec![], 0).is_ok());
}

fn cast_mode_for(
    s: &GameState,
    card: OracleId,
    targets: Vec<Target>,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, &card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Rally the Monastery, first mode: two 1/1 white Monk tokens with prowess.
#[test]
fn rally_the_monastery_makes_two_monks_with_prowess() {
    let s = Scenario::new()
        .hand(P0, &[RALLY_THE_MONASTERY])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast_mode_for(&s, RALLY_THE_MONASTERY, vec![], 0).unwrap());
    assert_eq!(count_named(&s, P0, "Monk Token"), 2);
    let monk = s.find_on_battlefield_named(P0, "Monk Token").unwrap();
    assert!(
        s.abilities_of(monk)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref() == Some("Prowess")))
    );
    assert_eq!((s.power(monk), s.toughness(monk)), (Some(1), Some(1)));
}

/// Rally the Monastery, second mode: up to two target creatures you
/// control each get +2/+2.
#[test]
fn rally_the_monastery_pumps_up_to_two_creatures() {
    let s = Scenario::new()
        .hand(P0, &[RALLY_THE_MONASTERY])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        cast_mode_for(&s, RALLY_THE_MONASTERY, vec![Target::Object(theirs)], 1).is_err(),
        "only creatures you control"
    );
    let s = resolve_top(
        &cast_mode_for(
            &s,
            RALLY_THE_MONASTERY,
            vec![Target::Object(bear), Target::Object(lions)],
            1,
        )
        .unwrap(),
    );
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(lions), Some(3));
    assert_eq!(s.power(theirs), Some(2));
}

/// Rally the Monastery, third mode: destroy target creature with power 4
/// or greater.
#[test]
fn rally_the_monastery_destroys_a_creature_with_power_four_or_more() {
    let s = Scenario::new()
        .hand(P0, &[RALLY_THE_MONASTERY])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        cast_mode_for(&s, RALLY_THE_MONASTERY, vec![Target::Object(bear)], 2).is_err(),
        "power 2"
    );
    let s = resolve_top(
        &cast_mode_for(&s, RALLY_THE_MONASTERY, vec![Target::Object(angel)], 2).unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Rebellious Strike: +3/+0 and draw a card.
#[test]
fn rebellious_strike_pumps_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[REBELLIOUS_STRIKE])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REBELLIOUS_STRIKE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(2)));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Sage of the Skies: with another spell cast this turn, copy it when you
/// cast it; with none, no copy.
#[test]
fn sage_of_the_skies_copies_itself_after_another_spell() {
    let s = Scenario::new()
        .hand(P0, &[SAGE_OF_THE_SKIES, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    // Alone: no trigger.
    let alone = cast(&s, P0, &SAGE_OF_THE_SKIES, vec![], Payment::from_pool());
    assert_eq!(alone.stack.len(), 1);
    let alone = resolve_top(&alone);
    assert_eq!(count_named(&alone, P0, "Sage of the Skies"), 1);

    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = cast(&s, P0, &SAGE_OF_THE_SKIES, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "Sage and its trigger");
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 2, "the copy is on the stack too");
    let s = resolve_top(&resolve_top(&s));
    let sages: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Sage of the Skies")
        .collect();
    assert_eq!(sages.len(), 2);
    assert_eq!(sages.iter().filter(|o| o.card.is_token).count(), 1);
    assert!(s.has_keyword(sages[0].id, Keyword::Lifelink));
}

/// Salt Road Packbeast: affinity for creatures, and it draws on entering.
#[test]
fn salt_road_packbeast_costs_less_per_creature_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[SALT_ROAD_PACKBEAST])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, LLANOWAR_ELVES])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = cast(&s, P0, &SALT_ROAD_PACKBEAST, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P0, &SALT_ROAD_PACKBEAST).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    // Without creatures, three mana isn't enough.
    let s = Scenario::new()
        .hand(P0, &[SALT_ROAD_PACKBEAST])
        .mana(P0, ManaType::White, 3)
        .build();
    assert!(try_cast(&s, P0, &SALT_ROAD_PACKBEAST, vec![], Payment::from_pool()).is_err());
}

/// Smile at Death: at your upkeep, return up to two creature cards with
/// power 2 or less from your graveyard to the battlefield with a +1/+1
/// counter each.
#[test]
fn smile_at_death_returns_small_creatures_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[SMILE_AT_DEATH])
        .graveyard(P0, &[BEAR_CUB, SAVANNAH_LIONS, SERRA_ANGEL])
        .active_player(P1)
        .step(Step::End)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "power 4"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bear), Target::Object(lions)]);
    let s = resolve_top(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!(plus_counters(&s, lions), 1);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

/// Starry-Eyed Skyrider: attacking tokens you control have flying, and
/// when it attacks another target creature you control gains flying.
#[test]
fn starry_eyed_skyrider_gives_flying_to_attacking_tokens_and_a_target() {
    let soldier = CardDefinition::creature_token("Soldier", &[Color::White], &["Soldier"], 1, 1);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STARRY_EYED_SKYRIDER, BEAR_CUB])
        .permanent(P0, soldier)
        .build();
    let skyrider = s.find_on_battlefield(P0, &STARRY_EYED_SKYRIDER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let token = s.find_on_battlefield_named(P0, "Soldier Token").unwrap();
    assert!(s.has_keyword(skyrider, Keyword::Flying));
    assert!(!s.has_keyword(token, Keyword::Flying), "not attacking yet");
    let s = attack(&s, P0, &[skyrider, token], P1);
    assert!(s.has_keyword(token, Keyword::Flying));
    assert!(!s.has_keyword(bear, Keyword::Flying));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        // "Another" creature: not itself.
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(skyrider)],
                },
                &ApplyFlags::NONE,
            )
            .is_err()
        );
        choose_targets(&s, P0, vec![Target::Object(bear)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// Static Snare: flash, costs {1} less for each attacking creature (any
/// player's), exiles an artifact or creature an opponent controls until it
/// leaves the battlefield.
#[test]
fn static_snare_exiles_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[STATIC_SNARE, COORDINATED_MANEUVER])
        .battlefield(P1, &[BEAR_CUB, SOL_RING, FOREST])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 7)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = cast(&s, P0, &STATIC_SNARE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    // A land and your own creature aren't legal targets.
    for t in [forest, lions] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(t)],
                },
                &ApplyFlags::NONE,
            )
            .is_err()
        );
    }
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(in_exile(&s, &BEAR_CUB));
    // Destroying the enchantment brings the creature back.
    let snare = s.find_on_battlefield(P0, &STATIC_SNARE).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &COORDINATED_MANEUVER,
        vec![Target::Object(snare)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Static Snare: "This spell costs {1} less to cast for each attacking
/// creature": an opponent's attackers count too.
#[test]
fn static_snare_costs_less_for_each_attacking_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .active_player(P1)
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[STATIC_SNARE])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(&s, P0, &STATIC_SNARE, vec![], Payment::from_pool()).is_err(),
        "no attackers: {{4}}{{W}}"
    );
    let s = attack(&s, P1, &[bear, lions], P0);
    let s = act(&s, GameAction::pass(P1));
    assert!(try_cast(&s, P0, &STATIC_SNARE, vec![], Payment::from_pool()).is_ok());
}

/// Stormbeacon Blade: +3/+0, and draw when the equipped creature attacks
/// while you control three or more attacking creatures.
#[test]
fn stormbeacon_blade_draws_with_three_attackers() {
    let build = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, LLANOWAR_ELVES])
            .battlefield(P0, &[STORMBEACON_BLADE])
            .attached(P0, &STORMBEACON_BLADE, P0, &BEAR_CUB)
            .library(P0, &[FOREST, ISLAND])
            .build()
    };
    let s = build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert_eq!(s.power(bear), Some(5));
    let three = resolve_top(&attack(&s, P0, &[bear, lions, elves], P1));
    assert_eq!(three.player(P0).hand.len(), 1);
    let two = resolve_top(&attack(&s, P0, &[bear, lions], P1));
    assert_eq!(two.player(P0).hand.len(), 0, "only two attackers");
}

/// Stormbeacon Blade: "Equip {2}".
#[test]
fn stormbeacon_blade_equips_for_two() {
    let s = Scenario::new()
        .battlefield(P0, &[STORMBEACON_BLADE, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let blade = s.find_on_battlefield(P0, &STORMBEACON_BLADE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, blade, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            blade,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bear), Some(5));
}

/// Stormplain Detainment: exile target nonland permanent an opponent
/// controls until this enchantment leaves the battlefield.
#[test]
fn stormplain_detainment_exiles_an_opposing_nonland_permanent() {
    let s = Scenario::new()
        .hand(P0, &[STORMPLAIN_DETAINMENT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SOL_RING, FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STORMPLAIN_DETAINMENT,
        vec![],
        Payment::from_pool(),
    ));
    for t in [forest, bear] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(t)],
                },
                &ApplyFlags::NONE,
            )
            .is_err()
        );
    }
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(in_exile(&s, &SOL_RING));
}

/// Sunpearl Kirin: flash, flying; returns up to one other nonland permanent
/// you control to hand; if it was a token, draw a card.
#[test]
fn sunpearl_kirin_returns_a_permanent_and_draws_for_a_token() {
    let soldier = CardDefinition::creature_token("Soldier", &[Color::White], &["Soldier"], 1, 1);
    let build = || {
        Scenario::new()
            .hand(P0, &[SUNPEARL_KIRIN])
            .battlefield(P0, &[BEAR_CUB, FOREST])
            .permanent(P0, soldier.clone())
            .library(P0, &[ISLAND])
            .mana(P0, ManaType::White, 2)
            .build()
    };
    let s = build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let token = s.find_on_battlefield_named(P0, "Soldier Token").unwrap();
    let s = resolve_top(&cast(&s, P0, &SUNPEARL_KIRIN, vec![], Payment::from_pool()));
    let kirin = s.find_on_battlefield(P0, &SUNPEARL_KIRIN).unwrap();
    assert!(s.has_keyword(kirin, Keyword::Flash));
    assert!(s.has_keyword(kirin, Keyword::Flying));
    for t in [kirin, forest] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(t)],
                },
                &ApplyFlags::NONE,
            )
            .is_err(),
            "other, nonland"
        );
    }
    // A nontoken: back to hand, no card drawn.
    let with_bear = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(with_bear.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(with_bear.find_in_hand(P0, &ISLAND).is_none());
    // A token: it ceases to exist and you draw.
    let with_token = resolve_top(&choose_targets(&s, P0, vec![Target::Object(token)]));
    assert!(
        with_token
            .find_on_battlefield_named(P0, "Soldier Token")
            .is_none()
    );
    assert!(with_token.find_in_hand(P0, &ISLAND).is_some());
    // Up to one: no target, nothing returns, no draw.
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(none.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(none.find_in_hand(P0, &ISLAND).is_none());
}

/// Tempest Hawk: when it deals combat damage to a player, you may search
/// for a card named Tempest Hawk.
#[test]
fn tempest_hawk_searches_for_another_hawk() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[TEMPEST_HAWK])
            .library(P0, &[FOREST, TEMPEST_HAWK, ISLAND])
            .build()
    };
    let s = build();
    let hawk = s.find_on_battlefield(P0, &TEMPEST_HAWK).unwrap();
    assert!(s.has_keyword(hawk, Keyword::Flying));
    let s = hit_unblocked(&s, hawk);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let found = find_in_library(&s, P0, &TEMPEST_HAWK).unwrap();
    let s = choose(&s, P0, vec![found]);
    assert!(s.find_in_hand(P0, &TEMPEST_HAWK).is_some());
    assert_eq!(s.player(P0).library.len(), 2);

    // Declining leaves it in the library.
    let s = build();
    let hawk = s.find_on_battlefield(P0, &TEMPEST_HAWK).unwrap();
    let s = resolve_top(&hit_unblocked(&s, hawk));
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &TEMPEST_HAWK).is_none());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// United Battlefront: an artifact land is a land, so it can't be put
/// onto the battlefield this way.
#[test]
fn united_battlefront_skips_an_artifact_land() {
    let s = Scenario::new()
        .hand(P0, &[UNITED_BATTLEFRONT])
        .library(P0, &[DARKSTEEL_CITADEL, SOL_RING, ISLAND])
        .mana(P0, ManaType::White, 4)
        .build();
    let ring = find_in_library(&s, P0, &SOL_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNITED_BATTLEFRONT,
        vec![],
        Payment::from_pool(),
    ));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![ring], "a nonland permanent card only"),
        other => panic!("expected the choice, got {other:?}"),
    }
}

/// United Battlefront: look at the top seven, put up to two noncreature,
/// nonland permanent cards with mana value 3 or less onto the battlefield,
/// the rest on the bottom.
#[test]
fn united_battlefront_puts_cheap_noncreature_permanents_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[UNITED_BATTLEFRONT])
        .library(
            P0,
            &[
                BEAR_CUB,
                FOREST,
                SOL_RING,
                TEEMING_DRAGONSTORM,
                DRAGONSTORM_GLOBE,
                STORMPLAIN_DETAINMENT,
                JESKAI_MONUMENT,
                ISLAND,
                MOUNTAIN,
                SWAMP,
            ],
        )
        .mana(P0, ManaType::White, 4)
        .build();
    let ring = find_in_library(&s, P0, &SOL_RING).unwrap();
    let globe = find_in_library(&s, P0, &DRAGONSTORM_GLOBE).unwrap();
    let detainment = find_in_library(&s, P0, &STORMPLAIN_DETAINMENT).unwrap();
    let monument = find_in_library(&s, P0, &JESKAI_MONUMENT).unwrap();
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let storm = find_in_library(&s, P0, &TEEMING_DRAGONSTORM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNITED_BATTLEFRONT,
        vec![],
        Payment::from_pool(),
    ));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => {
            let mut c = candidates.clone();
            c.sort();
            let mut want = vec![ring, globe, detainment, monument];
            want.sort();
            assert_eq!(c, want, "creatures, lands and expensive cards are out");
        }
        other => panic!("expected a card choice, got {other:?}"),
    }
    // At most two.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![ring, globe, detainment],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![ring, globe]);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P0, &DRAGONSTORM_GLOBE).is_some());
    // The unlooked cards stay on top; the other five are on the bottom.
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 8);
    let names: Vec<_> = library
        .iter()
        .map(|id| s.object(*id).unwrap().card.oracle_id.clone().unwrap())
        .collect();
    assert_eq!(&names[..3], &[ISLAND, MOUNTAIN, SWAMP]);
    for card in [
        BEAR_CUB,
        TEEMING_DRAGONSTORM,
        STORMPLAIN_DETAINMENT,
        JESKAI_MONUMENT,
        FOREST,
    ] {
        assert!(names[3..].contains(&card));
    }
    let _ = (bear, storm, monument, detainment);
}

/// Wayspeaker Bodyguard: when it enters, return target nonland permanent
/// card with mana value 2 or less from your graveyard to your hand.
#[test]
fn wayspeaker_bodyguard_returns_a_cheap_nonland_permanent_card() {
    let s = Scenario::new()
        .hand(P0, &[WAYSPEAKER_BODYGUARD])
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL, FOREST])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WAYSPEAKER_BODYGUARD,
        vec![],
        Payment::from_pool(),
    ));
    for t in [angel, forest, lions] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(t)],
                },
                &ApplyFlags::NONE,
            )
            .is_err(),
            "mana value, land, or not your graveyard"
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Wayspeaker Bodyguard: "Flurry — Whenever you cast your second spell each
/// turn, tap target creature an opponent controls."
#[test]
fn wayspeaker_bodyguard_flurry_taps_an_opposing_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[WAYSPEAKER_BODYGUARD, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "the first spell doesn't trigger it");
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "an opponent's creature"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    assert!(s.object(angel).unwrap().tapped);
}

/// Jeskai Monument: searches for a basic Island, Mountain or Plains, and
/// can be sacrificed for two 1/1 Birds with flying (sorcery speed).
#[test]
fn jeskai_monument_searches_and_makes_birds() {
    let s = Scenario::new()
        .hand(P0, &[JESKAI_MONUMENT])
        .library(P0, &[FOREST, ISLAND, SWAMP, PLAINS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JESKAI_MONUMENT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "not an Island, Mountain or Plains"
    );
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[JESKAI_MONUMENT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 2)
        .build();
    let monument = s.find_on_battlefield(P0, &JESKAI_MONUMENT).unwrap();
    let i = ability_index(&s, monument, "Create two");
    let s = resolve_top(&activate(&s, P0, monument, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &JESKAI_MONUMENT).is_none());
    assert_eq!(count_named(&s, P0, "Bird Token"), 2);
    let bird = s.find_on_battlefield_named(P0, "Bird Token").unwrap();
    assert!(s.has_keyword(bird, Keyword::Flying));
}

/// Jeskai Monument's ability is sorcery-speed: refused on the opponent's
/// turn.
#[test]
fn jeskai_monument_ability_is_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[JESKAI_MONUMENT])
        .active_player(P1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 2)
        .build();
    let monument = s.find_on_battlefield(P0, &JESKAI_MONUMENT).unwrap();
    let i = ability_index(&s, monument, "Create two");
    let s = act(&s, GameAction::pass(P1));
    assert!(activate(&s, P0, monument, i, vec![], Payment::from_pool()).is_err());
}

/// Sultai Monument: searches for a basic Swamp, Forest or Island and makes
/// two 2/2 Zombie Druids.
#[test]
fn sultai_monument_searches_and_makes_zombie_druids() {
    let s = Scenario::new()
        .hand(P0, &[SULTAI_MONUMENT])
        .library(P0, &[PLAINS, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SULTAI_MONUMENT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![plains],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[SULTAI_MONUMENT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let monument = s.find_on_battlefield(P0, &SULTAI_MONUMENT).unwrap();
    let i = ability_index(&s, monument, "Create two");
    let s = resolve_top(&activate(&s, P0, monument, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count_named(&s, P0, "Zombie Druid Token"), 2);
    let zombie = s
        .find_on_battlefield_named(P0, "Zombie Druid Token")
        .unwrap();
    assert_eq!((s.power(zombie), s.toughness(zombie)), (Some(2), Some(2)));
}

/// Mox Jasper: "{T}: Add one mana of any color. Activate only if you
/// control a Dragon."
#[test]
fn mox_jasper_needs_a_dragon() {
    let s = Scenario::new().battlefield(P0, &[MOX_JASPER]).build();
    let mox = s.find_on_battlefield(P0, &MOX_JASPER).unwrap();
    assert!(activate_for_mana(&s, P0, mox, 0, Payment::from_pool(), ManaType::Red).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[MOX_JASPER])
        .permanent(P0, test_dragon())
        .build();
    let mox = s.find_on_battlefield(P0, &MOX_JASPER).unwrap();
    let s = activate_for_mana(&s, P0, mox, 0, Payment::from_pool(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    // An opponent's Dragon doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[MOX_JASPER])
        .permanent(P1, test_dragon())
        .build();
    let mox = s.find_on_battlefield(P0, &MOX_JASPER).unwrap();
    assert!(activate_for_mana(&s, P0, mox, 0, Payment::from_pool(), ManaType::Red).is_err());
}

/// Watcher of the Wayside: target player mills two cards and you gain 2
/// life.
#[test]
fn watcher_of_the_wayside_mills_a_player_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[WATCHER_OF_THE_WAYSIDE])
        .library(P1, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WATCHER_OF_THE_WAYSIDE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).library.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P0).life, 22);
}

/// Ugin, Eye of the Storms: "When you cast this spell, exile up to one
/// target permanent that's one or more colors."
#[test]
fn ugin_eye_of_the_storms_exiles_a_colored_permanent_when_cast() {
    let s = Scenario::new()
        .hand(P0, &[UGIN_EYE_OF_THE_STORMS])
        .battlefield(P1, &[BEAR_CUB, SOL_RING])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = cast(
        &s,
        P0,
        &UGIN_EYE_OF_THE_STORMS,
        vec![],
        Payment::from_pool(),
    );
    // Colorless permanents aren't legal targets.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(ring)],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(in_exile(&s, &BEAR_CUB));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
    // Ugin itself then resolves.
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &UGIN_EYE_OF_THE_STORMS).is_some());
}

/// Ugin: "Whenever you cast a colorless spell, exile up to one target
/// permanent that's one or more colors." A colored spell doesn't trigger it.
#[test]
fn ugin_eye_of_the_storms_triggers_on_colorless_spells_only() {
    let s = Scenario::new()
        .battlefield(P0, &[UGIN_EYE_OF_THE_STORMS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SOL_RING, LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let colored = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(colored.stack.len(), 1, "a red spell doesn't trigger Ugin");
    let s = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(in_exile(&s, &BEAR_CUB));
}

/// Ugin: "+2: You gain 3 life and draw a card."
#[test]
fn ugin_eye_of_the_storms_plus_two_gains_life_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[UGIN_EYE_OF_THE_STORMS])
        .library(P0, &[FOREST])
        .build();
    let s = resolve_top(&loyalty(&s, &UGIN_EYE_OF_THE_STORMS, "+2:", vec![]));
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Ugin: "0: Add {C}{C}{C}."
#[test]
fn ugin_eye_of_the_storms_zero_adds_three_colorless() {
    let s = Scenario::new()
        .battlefield(P0, &[UGIN_EYE_OF_THE_STORMS])
        .build();
    let s = resolve_top(&loyalty(&s, &UGIN_EYE_OF_THE_STORMS, "0:", vec![]));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 3);
}

/// Ugin: "−11: Search your library for any number of colorless nonland
/// cards, exile them, then shuffle. Until end of turn, you may cast those
/// cards without paying their mana costs."
#[test]
fn ugin_eye_of_the_storms_minus_eleven_exiles_and_casts_colorless_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[UGIN_EYE_OF_THE_STORMS])
        .counters(P0, &UGIN_EYE_OF_THE_STORMS, CounterKind::Loyalty, 4)
        .library(P0, &[FOREST, SOL_RING, BEAR_CUB, JADE_CAST_SENTINEL])
        .build();
    let ring = find_in_library(&s, P0, &SOL_RING).unwrap();
    let sentinel = find_in_library(&s, P0, &JADE_CAST_SENTINEL).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = resolve_top(&loyalty(&s, &UGIN_EYE_OF_THE_STORMS, "−11:", vec![]));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => {
            let mut c = candidates.clone();
            c.sort();
            let mut want = vec![ring, sentinel];
            want.sort();
            assert_eq!(c, want, "no lands, no colored cards");
            assert!(!c.contains(&forest));
        }
        other => panic!("expected a card choice, got {other:?}"),
    }
    let s = choose(&s, P0, vec![ring, sentinel]);
    assert!(in_exile(&s, &SOL_RING));
    assert!(in_exile(&s, &JADE_CAST_SENTINEL));
    let ring_card = exiled(&s, &SOL_RING);
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            ring_card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::WithoutPayingManaCost),
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

// ----- Anafenza, Unyielding Lineage -------------------------------------------

/// P1 bolts `target` on their turn; P0's triggers are on the stack.
fn bolt_creature(s: &GameState, target: ObjectId) -> GameState {
    resolve_top(&cast(
        s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ))
}

fn anafenza_position() -> Scenario {
    Scenario::new()
        .battlefield(P0, &[ANAFENZA_UNYIELDING_LINEAGE, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
}

/// "Whenever another nontoken creature you control dies, Anafenza endures
/// 2": two +1/+1 counters on it ...
#[test]
fn anafenza_endures_with_counters_when_another_creature_dies() {
    let s = anafenza_position().build();
    let anafenza = s
        .find_on_battlefield(P0, &ANAFENZA_UNYIELDING_LINEAGE)
        .unwrap();
    assert!(s.has_keyword(anafenza, Keyword::Flash));
    assert!(s.has_keyword(anafenza, Keyword::FirstStrike));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&bolt_creature(&s, bear));
    // 0: the counters, 1: the Spirit.
    let s = settle(&option(&s, P0, 0));
    assert_eq!(
        (s.power(anafenza), s.toughness(anafenza)),
        (Some(4), Some(4))
    );
    assert!(spirit_tokens(&s).is_empty());
}

/// ... or a 2/2 white Spirit token.
#[test]
fn anafenza_endures_with_a_spirit_when_another_creature_dies() {
    let s = anafenza_position().build();
    let anafenza = s
        .find_on_battlefield(P0, &ANAFENZA_UNYIELDING_LINEAGE)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&bolt_creature(&s, bear));
    let s = settle(&option(&s, P0, 1));
    assert_eq!(
        (s.power(anafenza), s.toughness(anafenza)),
        (Some(2), Some(2))
    );
    let spirits = spirit_tokens(&s);
    assert_eq!(spirits.len(), 1);
    assert_eq!(
        (s.power(spirits[0]), s.toughness(spirits[0])),
        (Some(2), Some(2))
    );
}

/// Not for tokens, an opponent's creatures, or Anafenza itself.
#[test]
fn anafenza_ignores_tokens_opponents_creatures_and_itself() {
    let s = anafenza_position()
        .permanent(
            P0,
            CardDefinition::creature_token("Test Token", &[], &[], 1, 1),
        )
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 3)
        .build();
    let token = s.find_on_battlefield_named(P0, "Test Token").unwrap();
    let s = settle(&bolt_creature(&s, token));
    assert!(s.pending.is_none() && s.stack.is_empty(), "a token");
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = settle(&bolt_creature(&s, lions));
    assert!(s.pending.is_none() && s.stack.is_empty(), "an opponent's");
    let anafenza = s
        .find_on_battlefield(P0, &ANAFENZA_UNYIELDING_LINEAGE)
        .unwrap();
    let s = settle(&bolt_creature(&s, anafenza));
    assert!(s.pending.is_none() && s.stack.is_empty(), "itself");
    assert!(spirit_tokens(&s).is_empty());
}

// ----- Dalkovan Packbeasts ----------------------------------------------------

/// Mobilize 3: three tapped and attacking Warriors, sacrificed at the next
/// end step; vigilance keeps the 0/4 untapped.
#[test]
fn dalkovan_packbeasts_mobilizes_three_warriors() {
    let s = Scenario::new()
        .battlefield(P0, &[DALKOVAN_PACKBEASTS])
        .step(Step::DeclareAttackers)
        .build();
    let beast = s.find_on_battlefield(P0, &DALKOVAN_PACKBEASTS).unwrap();
    assert!(s.has_keyword(beast, Keyword::Vigilance));
    let s = settle(&attack(&s, P0, &[beast], P1));
    let tokens = warrior_tokens(&s);
    assert_eq!(tokens.len(), 3);
    for t in &tokens {
        let warrior = s.object(*t).unwrap();
        assert!(warrior.tapped);
        assert_eq!(warrior.attacking, Some(AttackTarget::Player(P1)));
    }
    assert!(!s.object(beast).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(warrior_tokens(&s).is_empty());
    assert_eq!(s.player(P1).life, 17, "three Warriors, 1 damage each");
}

// ----- Descendant of Storms ---------------------------------------------------

fn descendant_attacks() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[DESCENDANT_OF_STORMS])
        .mana(P0, ManaType::White, 2)
        .step(Step::DeclareAttackers)
        .build();
    let descendant = s.find_on_battlefield(P0, &DESCENDANT_OF_STORMS).unwrap();
    attack(&s, P0, &[descendant], P1)
}

/// Pay {1}{W}: it endures 1 (a +1/+1 counter) ...
#[test]
fn descendant_of_storms_pays_to_endure_with_a_counter() {
    let s = descendant_attacks();
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle(&option(&s, P0, 0));
    let descendant = s.find_on_battlefield(P0, &DESCENDANT_OF_STORMS).unwrap();
    assert_eq!(s.power(descendant), Some(3));
    assert_eq!(s.toughness(descendant), Some(2));
}

/// ... or a 1/1 Spirit.
#[test]
fn descendant_of_storms_pays_to_endure_with_a_spirit() {
    let s = descendant_attacks();
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle(&option(&s, P0, 1));
    let descendant = s.find_on_battlefield(P0, &DESCENDANT_OF_STORMS).unwrap();
    assert_eq!(s.power(descendant), Some(2));
    assert_eq!(spirit_tokens(&s).len(), 1);
}

/// Declining the payment: nothing happens.
#[test]
fn descendant_of_storms_does_nothing_when_the_payment_is_declined() {
    let s = descendant_attacks();
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(s.pending.is_none());
    let descendant = s.find_on_battlefield(P0, &DESCENDANT_OF_STORMS).unwrap();
    assert_eq!(s.power(descendant), Some(2));
    assert!(spirit_tokens(&s).is_empty());
}

// ----- Riling Dawnbreaker // Signaling Roar -----------------------------------

/// Riling Dawnbreaker: a 3/4 flying, vigilance Dragon.
#[test]
fn riling_dawnbreaker_is_a_flying_vigilance_dragon() {
    let s = Scenario::new()
        .hand(P0, &[RILING_DAWNBREAKER_SIGNALING_ROAR])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RILING_DAWNBREAKER_SIGNALING_ROAR,
        vec![],
        Payment::from_pool(),
    ));
    let dragon = s
        .find_on_battlefield(P0, &RILING_DAWNBREAKER_SIGNALING_ROAR)
        .unwrap();
    assert_eq!((s.power(dragon), s.toughness(dragon)), (Some(3), Some(4)));
    assert!(s.has_keyword(dragon, Keyword::Flying));
    assert!(s.has_keyword(dragon, Keyword::Vigilance));
}

/// "At the beginning of combat on your turn, another target creature you
/// control gets +1/+0 until end of turn."
#[test]
fn riling_dawnbreaker_pumps_another_creature_at_the_beginning_of_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[RILING_DAWNBREAKER_SIGNALING_ROAR, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let dragon = s
        .find_on_battlefield(P0, &RILING_DAWNBREAKER_SIGNALING_ROAR)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bear)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(dragon), Some(3), "another creature, not itself");
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert_eq!(s.power(lions), Some(2));
}

/// Only on your turn, and never on itself: alone, or on the opponent's
/// turn, the trigger doesn't go on the stack.
#[test]
fn riling_dawnbreaker_has_no_target_alone_or_on_the_opponents_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[RILING_DAWNBREAKER_SIGNALING_ROAR])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(
        s.stack.is_empty() && s.pending.is_none(),
        "no other creature"
    );

    let s = Scenario::new()
        .battlefield(P0, &[RILING_DAWNBREAKER_SIGNALING_ROAR, BEAR_CUB])
        .active_player(P1)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(s.stack.is_empty() && s.pending.is_none(), "not your turn");
}

/// Signaling Roar (the Omen): a 2/2 white Soldier, then the card is shuffled
/// into its owner's library (rule 721.3d).
#[test]
fn signaling_roar_makes_a_soldier_and_is_shuffled_away() {
    let s = Scenario::new()
        .hand(P0, &[RILING_DAWNBREAKER_SIGNALING_ROAR])
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s
        .find_in_hand(P0, &RILING_DAWNBREAKER_SIGNALING_ROAR)
        .unwrap();
    let s = resolve_top(&cast_omen(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(soldiers(&s, P0), 1);
    let soldier = s
        .permanents()
        .find(|o| o.card.name == "Soldier Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!((s.power(soldier), s.toughness(soldier)), (Some(2), Some(2)));
    assert!(s.player(P0).graveyard.is_empty());
    assert!(find_in_library(&s, P0, &RILING_DAWNBREAKER_SIGNALING_ROAR).is_some());
}

// ----- Voice of Victory -------------------------------------------------------

/// Mobilize 2: two tapped and attacking Warriors.
#[test]
fn voice_of_victory_mobilizes_two_warriors() {
    let s = Scenario::new()
        .battlefield(P0, &[VOICE_OF_VICTORY])
        .step(Step::DeclareAttackers)
        .build();
    let voice = s.find_on_battlefield(P0, &VOICE_OF_VICTORY).unwrap();
    let s = settle(&attack(&s, P0, &[voice], P1));
    let tokens = warrior_tokens(&s);
    assert_eq!(tokens.len(), 2);
    assert!(
        tokens
            .iter()
            .all(|t| s.object(*t).unwrap().attacking == Some(AttackTarget::Player(P1)))
    );
}

/// "Your opponents can't cast spells during your turn."
#[test]
fn voice_of_victory_stops_opponents_casting_on_your_turn() {
    let position = |voice: bool| {
        let s = Scenario::new()
            .hand(P0, &[BEAR_CUB])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Green, 2)
            .mana(P1, ManaType::Red, 1);
        if voice {
            s.battlefield(P0, &[VOICE_OF_VICTORY])
        } else {
            s
        }
        .build()
    };
    let try_bolt = |s: &GameState| {
        // P0 casts a spell and passes, so the opponent has priority.
        let s = cast(s, P0, &BEAR_CUB, vec![], Payment::from_pool());
        let s = act(&s, GameAction::pass(P0));
        let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
        cast_from(&s, P1, bolt, vec![Target::Player(P0)], Payment::from_pool())
    };
    assert!(try_bolt(&position(false)).is_ok(), "control: no Voice");
    assert!(
        try_bolt(&position(true)).is_err(),
        "an opponent can't cast during Voice of Victory's controller's turn"
    );
}

/// On the opponent's turn the opponent casts as usual.
#[test]
fn voice_of_victory_allows_casting_on_the_opponents_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[VOICE_OF_VICTORY])
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}
