//! Behaviour tests for the black Reality Fracture (FRA) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

use ManaType::Black;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn cast0(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, P0, card, targets, Payment::from_pool())
}

fn cast_mode0(s: &GameState, card: &OracleId, targets: Vec<Target>, mode: usize) -> GameState {
    cast_mode(s, P0, card, targets, Payment::from_pool(), Some(mode))
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn gy(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_in_graveyard(p, card)
        .unwrap_or_else(|| panic!("{card} not in {p}'s graveyard"))
}

fn hand(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_in_hand(p, card)
        .unwrap_or_else(|| panic!("{card} not in {p}'s hand"))
}

fn on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn in_gy(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

fn in_exile(s: &GameState, card: &OracleId) -> bool {
    s.exile
        .iter()
        .any(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn counters(s: &GameState, id: ObjectId, kind: CounterKind) -> u32 {
    s.object(id).unwrap().counter(&kind)
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

/// The effect choice being asked, and of whom.
fn choice(s: &GameState) -> (PlayerId, EffectChoice) {
    match &s.pending {
        Some(Decision::EffectChoice { player, choice, .. }) => (*player, choice.clone()),
        other => panic!("expected an effect choice, got {other:?}"),
    }
}

/// The Jace planeswalker tokens `p` controls (rule 701.71a).
fn jaces(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == "Jace Token")
        .map(|o| o.id)
        .collect()
}

fn jace_loyalty(s: &GameState, p: PlayerId) -> u32 {
    let j = jaces(s, p);
    assert_eq!(j.len(), 1, "one Jace token");
    counters(s, j[0], CounterKind::Loyalty)
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Resolves the top of the stack, then answers the trigger's targets.
fn resolve_then_target(s: &GameState, player: PlayerId, targets: Vec<Target>) -> GameState {
    let s = resolve_top(s);
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected trigger targets, got {:?}",
        s.pending
    );
    choose_targets(&s, player, targets)
}

fn to_attack(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

fn blue_creature() -> CardDefinition {
    CardDefinition::creature_token("Drake", &[Color::Blue], &["Drake"], 2, 2)
}

// ---------------------------------------------------------------------------

#[test]
fn apex_witchstalker() {
    let s = Scenario::new()
        .hand(P0, &[APEX_WITCHSTALKER, HEROS_DOWNFALL])
        .mana(P0, Black, 9)
        .build();
    let s = resolve_top(&cast0(&s, &APEX_WITCHSTALKER, vec![]));
    let apex = bf(&s, P0, &APEX_WITCHSTALKER);
    assert_eq!(pt(&s, apex), (6, 4));
    assert!(s.has_keyword(apex, Keyword::Menace));
    // Enters: gain 2.
    let s = resolve_top(&s);
    assert_eq!(life(&s, P0), 22);
    // Dies: gain 2 more.
    let s = resolve_top(&cast0(&s, &HEROS_DOWNFALL, vec![obj(apex)]));
    assert!(in_gy(&s, P0, &APEX_WITCHSTALKER));
    let s = resolve_top(&s);
    assert_eq!(life(&s, P0), 24);
}

#[test]
fn apex_witchstalker_basic_landcycling() {
    let s = Scenario::new()
        .hand(P0, &[APEX_WITCHSTALKER])
        .library(P0, &[FIRE_ELEMENTAL, SWAMP])
        .mana(P0, Black, 2)
        .build();
    let apex = hand(&s, P0, &APEX_WITCHSTALKER);
    let s = activate(&s, P0, apex, 3, vec![], Payment::from_pool()).unwrap();
    assert!(in_gy(&s, P0, &APEX_WITCHSTALKER), "discarded to cycle it");
    let s = resolve_top(&s);
    let (_, c) = choice(&s);
    let EffectChoice::ChooseCards { candidates, .. } = c else {
        panic!("expected a search, got {c:?}");
    };
    // Only the basic land card can be found.
    assert_eq!(candidates.len(), 1);
    let s = choose(&s, P0, candidates);
    hand(&s, P0, &SWAMP);
}

#[test]
fn bloodline_recollector_prepares_at_end_step_after_three_deaths_and_ancestral_craving() {
    let base = Scenario::new()
        .battlefield(P0, &[BLOODLINE_RECOLLECTOR_ANCESTRAL_CRAVING])
        .step(Step::PostcombatMain);
    let two = base.clone().creatures_died_this_turn(2).build();
    let two = advance_until(&two, |s| s.turn.step == Step::End);
    assert!(two.stack.is_empty(), "only two died");
    let s = base
        .library(P1, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Black, 1)
        .creatures_died_this_turn(3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let rec = s
        .find_on_battlefield(P0, &BLOODLINE_RECOLLECTOR_ANCESTRAL_CRAVING)
        .unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    // Ancestral Craving is an instant: cast in the end step.
    let s = Scenario::new().mana(P0, ManaType::Black, 1).add_to(&s);
    let s = resolve_top(
        &cast_prepared(&s, P0, rec, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).hand.len(), 3);
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn break_under_pressure() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, FIRE_ELEMENTAL, LILIANA_DREADHORDE_GENERAL])
        .hand(P0, &[BREAK_UNDER_PRESSURE])
        .mana(P0, Black, 3)
        .build();
    let s = resolve_top(&cast0(&s, &BREAK_UNDER_PRESSURE, vec![Target::Player(P1)]));
    // The planeswalker has the greatest mana value (6).
    assert!(in_gy(&s, P1, &LILIANA_DREADHORDE_GENERAL));
    assert!(on_bf(&s, P1, &FIRE_ELEMENTAL) && on_bf(&s, P1, &BEAR_CUB));
    assert_eq!(life(&s, P0), 22);
}

#[test]
fn break_under_pressure_tie_is_the_opponents_choice() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, FIRE_ELEMENTAL, FIRE_ELEMENTAL])
        .hand(P0, &[BREAK_UNDER_PRESSURE])
        .mana(P0, Black, 3)
        .build();
    let s = resolve_top(&cast0(&s, &BREAK_UNDER_PRESSURE, vec![Target::Player(P1)]));
    let (who, c) = choice(&s);
    assert_eq!(who, P1);
    let EffectChoice::Sacrifice { candidates, .. } = c else {
        panic!("expected a sacrifice, got {c:?}");
    };
    let bear = bf(&s, P1, &BEAR_CUB);
    assert_eq!(candidates.len(), 2);
    assert!(!candidates.contains(&bear));
    let s = choose(&s, P1, vec![candidates[0]]);
    assert!(in_gy(&s, P1, &FIRE_ELEMENTAL));
    assert_eq!(life(&s, P0), 22);
}

#[test]
fn cast_away_doubt() {
    let s = Scenario::new()
        .hand(P0, &[CAST_AWAY_DOUBT])
        .library(P0, &[SWAMP, SWAMP, SWAMP])
        .mana(P0, Black, 3)
        .build();
    let s = resolve_top(&cast0(&s, &CAST_AWAY_DOUBT, vec![]));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(life(&s, P0), 18);
    assert_eq!(life(&s, P1), 18);
}

#[test]
fn dark_matter_manipulator() {
    let s = Scenario::new()
        .hand(P0, &[DARK_MATTER_MANIPULATOR])
        .graveyard(P0, &[SWAMP; 4])
        .library(P0, &[SWAMP; 5])
        .mana(P0, Black, 1)
        .build();
    let s = resolve_top(&cast0(&s, &DARK_MATTER_MANIPULATOR, vec![]));
    let dmm = bf(&s, P0, &DARK_MATTER_MANIPULATOR);
    // Four cards: no bonus yet.
    assert_eq!(pt(&s, dmm), (1, 2));
    // Mill three: seven cards.
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 7);
    assert_eq!(pt(&s, dmm), (3, 2));
}

#[test]
fn dark_matter_manipulator_counts_every_seven() {
    let s = Scenario::new()
        .battlefield(P0, &[DARK_MATTER_MANIPULATOR])
        .graveyard(P0, &[SWAMP; 14])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &DARK_MATTER_MANIPULATOR)), (5, 2));
    let s = Scenario::new()
        .battlefield(P0, &[DARK_MATTER_MANIPULATOR])
        .graveyard(P0, &[SWAMP; 13])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &DARK_MATTER_MANIPULATOR)), (3, 2));
}

fn phoenix_after_wrath(victims: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .graveyard(P0, &[DARKLIGHT_PHOENIX])
        .battlefield(P1, victims)
        .hand(P0, &[WRATH_OF_GOD])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast0(&s, &WRATH_OF_GOD, vec![]));
    advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat)
}

#[test]
fn darklight_phoenix() {
    let s = phoenix_after_wrath(&[BEAR_CUB, SAVANNAH_LIONS]);
    assert_eq!(s.stack.len(), 1, "the phoenix triggers");
    let s = resolve_top(&s);
    let phoenix = bf(&s, P0, &DARKLIGHT_PHOENIX);
    assert!(s.has_keyword(phoenix, Keyword::Flying));
    assert!(s.has_keyword(phoenix, Keyword::Haste));
    assert_eq!(pt(&s, phoenix), (3, 2));
}

#[test]
fn darklight_phoenix_needs_two_deaths() {
    let s = phoenix_after_wrath(&[BEAR_CUB]);
    assert!(s.stack.is_empty());
    assert!(in_gy(&s, P0, &DARKLIGHT_PHOENIX));
}

#[test]
fn extended_absence() {
    let s = Scenario::new()
        .battlefield(P1, &[LILIANA_DREADHORDE_GENERAL])
        .hand(P0, &[EXTENDED_ABSENCE])
        .mana(P0, Black, 4)
        .build();
    let lili = bf(&s, P1, &LILIANA_DREADHORDE_GENERAL);
    let s = resolve_top(&cast0(&s, &EXTENDED_ABSENCE, vec![obj(lili)]));
    assert!(in_exile(&s, &LILIANA_DREADHORDE_GENERAL));
    assert_eq!(life(&s, P1), 19);
    assert_eq!(life(&s, P0), 21);
}

#[test]
fn extrapolate_the_impossible() {
    let s = Scenario::new()
        .hand(P0, &[EXTRAPOLATE_THE_IMPOSSIBLE])
        .sideboard(P0, &[SWAMP, SWAMP, FIRE_ELEMENTAL])
        .mana(P0, Black, 2)
        .build();
    let s = resolve_top(&cast0(&s, &EXTRAPOLATE_THE_IMPOSSIBLE, vec![]));
    let (who, c) = choice(&s);
    assert_eq!(who, P0);
    let EffectChoice::RevealFromOutsideGame { candidates, .. } = c else {
        panic!("expected a reveal, got {c:?}");
    };
    assert_eq!(candidates, vec![0, 1, 2]);
    // Reveal a Swamp; the second card must have a different name.
    let s = option(&s, P0, 0);
    let (_, c) = choice(&s);
    let EffectChoice::RevealFromOutsideGame { candidates, .. } = c else {
        panic!("expected a second reveal, got {c:?}");
    };
    assert_eq!(candidates, vec![2]);
    // Declining is no longer possible.
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 1
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = option(&s, P0, 0);
    // The opponent chooses which one.
    let (who, c) = choice(&s);
    assert_eq!(who, P1);
    let EffectChoice::ChooseRevealedFromOutsideGame { revealed, .. } = c else {
        panic!("expected the opponent's choice, got {c:?}");
    };
    assert_eq!(revealed, vec![0, 2]);
    let s = option(&s, P1, 1);
    hand(&s, P0, &FIRE_ELEMENTAL);
    assert_eq!(s.player(P0).sideboard.len(), 2);
}

#[test]
fn extrapolate_the_impossible_is_optional_and_needs_two_names() {
    let base = Scenario::new()
        .hand(P0, &[EXTRAPOLATE_THE_IMPOSSIBLE])
        .mana(P0, Black, 2);
    // Declined.
    let s = base.clone().sideboard(P0, &[SWAMP, FIRE_ELEMENTAL]).build();
    let s = resolve_top(&cast0(&s, &EXTRAPOLATE_THE_IMPOSSIBLE, vec![]));
    let s = option(&s, P0, 2);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 0);
    // Only one name outside the game: nothing can be revealed.
    let s = base.sideboard(P0, &[SWAMP, SWAMP]).build();
    let s = resolve_top(&cast0(&s, &EXTRAPOLATE_THE_IMPOSSIBLE, vec![]));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).sideboard.len(), 2);
}

#[test]
fn last_gasp() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LAST_GASP])
        .mana(P0, Black, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast0(&s, &LAST_GASP, vec![obj(angel)]));
    assert_eq!(pt(&s, angel), (1, 1));
}

#[test]
fn lichs_relic() {
    let s = Scenario::new()
        .battlefield(P1, &[LILIANA_DREADHORDE_GENERAL, BEAR_CUB])
        .hand(P0, &[LICHS_RELIC])
        .mana(P0, Black, 3)
        .build();
    let s = resolve_top(&cast0(&s, &LICHS_RELIC, vec![]));
    // Enters: may pay {2}.
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    // When you do: up to one target creature or planeswalker of each opponent.
    let lili = bf(&s, P1, &LILIANA_DREADHORDE_GENERAL);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![obj(lili)]);
    let s = resolve_top(&s);
    assert!(in_gy(&s, P1, &LILIANA_DREADHORDE_GENERAL));
    assert!(on_bf(&s, P1, &BEAR_CUB));
}

#[test]
fn lichs_relic_payment_is_optional() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LICHS_RELIC])
        .mana(P0, Black, 3)
        .build();
    let s = resolve_top(&cast0(&s, &LICHS_RELIC, vec![]));
    let s = pay(&resolve_top(&s), P0, None);
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert!(on_bf(&s, P1, &BEAR_CUB));
    assert_eq!(s.player(P0).mana_pool.get(Black), 2);
}

#[test]
fn lichs_relic_equipped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &LICHS_RELIC, P0, &BEAR_CUB)
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (4, 3));
}

#[test]
fn multiply_by_zero() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[MULTIPLY_BY_ZERO])
        .mana(P0, Black, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast0(&s, &MULTIPLY_BY_ZERO, vec![obj(angel)]));
    // Base 0/0, plus its counter.
    assert_eq!(pt(&s, angel), (1, 1));
    assert!(s.has_keyword(angel, Keyword::Flying));
}

#[test]
fn overwrite_the_multiverse() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(
            P1,
            &[SERRA_ANGEL, SAVANNAH_LIONS, LILIANA_DREADHORDE_GENERAL],
        )
        .hand(P0, &[OVERWRITE_THE_MULTIVERSE])
        .mana(P0, Black, 6)
        .build();
    let s = resolve_top(&cast0(&s, &OVERWRITE_THE_MULTIVERSE, vec![]));
    assert!(in_exile(&s, &BEAR_CUB) && in_exile(&s, &SERRA_ANGEL) && in_exile(&s, &SAVANNAH_LIONS));
    assert!(on_bf(&s, P1, &LILIANA_DREADHORDE_GENERAL));
    // A new blue Jace token with three loyalty.
    assert_eq!(jace_loyalty(&s, P0), 3);
    let jace = jaces(&s, P0)[0];
    let chars = s.characteristics(jace).unwrap();
    assert_eq!(chars.colors, vec![Color::Blue]);
    assert!(chars.has_type(CardType::Planeswalker));
    assert_eq!(chars.subtypes, vec!["Jace".to_string()]);
}

#[test]
fn overwrite_the_multiverse_empowers_an_existing_jace() {
    // A Jace planeswalker token from an earlier empower.
    let mut jace = CardDefinition::artifact_token("Jace", &["Jace"]);
    jace.types = vec![CardType::Planeswalker];
    jace.colors = vec![Color::Blue];
    jace.loyalty = Some(2);
    let s = Scenario::new()
        .permanent(P0, jace)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[OVERWRITE_THE_MULTIVERSE])
        .mana(P0, Black, 6)
        .build();
    let s = resolve_top(&cast0(&s, &OVERWRITE_THE_MULTIVERSE, vec![]));
    assert_eq!(jace_loyalty(&s, P0), 3);
}

#[test]
fn overwrite_the_multiverse_exiles_a_creature_jace_before_empowering() {
    // Oracle order: exile all creatures, then empower Jace X. A Jace token
    // that is also a creature is exiled (and counted); empower then makes a
    // new Jace token with X (here 2) loyalty.
    let mut jace = CardDefinition::artifact_token("Jace", &["Jace"]);
    jace.types = vec![CardType::Planeswalker, CardType::Creature];
    jace.colors = vec![Color::Blue];
    jace.loyalty = Some(2);
    jace.power = Some(2);
    jace.toughness = Some(2);
    let s = Scenario::new()
        .permanent(P0, jace)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[OVERWRITE_THE_MULTIVERSE])
        .mana(P0, Black, 6)
        .build();
    let s = resolve_top(&cast0(&s, &OVERWRITE_THE_MULTIVERSE, vec![]));
    assert_eq!(jaces(&s, P0).len(), 1, "a new Jace token");
    assert_eq!(jace_loyalty(&s, P0), 2);
}

#[test]
fn rampart_hunter() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[RAMPART_HUNTER])
        .mana(P0, Black, 4)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_then_target(&cast0(&s, &RAMPART_HUNTER, vec![]), P0, vec![obj(bear)]);
    let hunter = bf(&s, P0, &RAMPART_HUNTER);
    assert!(s.has_keyword(hunter, Keyword::Deathtouch));
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bear), (4, 4));
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
}

#[test]
fn rank_rat() {
    let s = Scenario::new()
        .hand(P0, &[RANK_RAT])
        .hand(P1, &[SWAMP])
        .mana(P0, Black, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast0(&s, &RANK_RAT, vec![])));
    assert!(in_gy(&s, P1, &SWAMP));
    assert_eq!(pt(&s, bf(&s, P0, &RANK_RAT)), (1, 1));
}

#[test]
fn rewrite_regrets() {
    let s = Scenario::new()
        .graveyard(P0, &[LILIANA_DREADHORDE_GENERAL, CHANDRA_FLAMESHAPER])
        .hand(P0, &[REWRITE_REGRETS])
        .mana(P0, Black, 4)
        .build();
    // Mana value 7 is too much.
    let chandra = gy(&s, P0, &CHANDRA_FLAMESHAPER);
    assert!(
        try_cast(
            &s,
            P0,
            &REWRITE_REGRETS,
            vec![obj(chandra)],
            Payment::from_pool()
        )
        .is_err()
    );
    let lili = gy(&s, P0, &LILIANA_DREADHORDE_GENERAL);
    let s = resolve_top(&cast0(&s, &REWRITE_REGRETS, vec![obj(lili)]));
    let lili = bf(&s, P0, &LILIANA_DREADHORDE_GENERAL);
    assert_eq!(counters(&s, lili, CounterKind::Loyalty), 6);
    assert_eq!(jace_loyalty(&s, P0), 2);
}

#[test]
fn rise_of_the_deathbringer_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .library(P0, &[SWAMP; 6])
        .hand(P0, &[RISE_OF_THE_DEATHBRINGER])
        .mana(P0, Black, 5)
        .build();
    let s = resolve_top(&cast_mode0(&s, &RISE_OF_THE_DEATHBRINGER, vec![], 0));
    assert_eq!(s.player(P0).hand.len(), 4);
    assert_eq!(life(&s, P0), 16);
}

#[test]
fn rise_of_the_deathbringer_shrinks_all() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[RISE_OF_THE_DEATHBRINGER])
        .mana(P0, Black, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_mode0(&s, &RISE_OF_THE_DEATHBRINGER, vec![], 1));
    assert!(in_gy(&s, P0, &BEAR_CUB));
    assert_eq!(pt(&s, angel), (1, 1));
}

#[test]
fn sanctum_lurker() {
    let s = Scenario::new()
        .hand(P0, &[SANCTUM_LURKER])
        .mana(P0, Black, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast0(&s, &SANCTUM_LURKER, vec![])));
    assert_eq!(pt(&s, bf(&s, P0, &SANCTUM_LURKER)), (3, 2));
    assert_eq!(jace_loyalty(&s, P0), 1);
    // The Jace token has the granted [+2] after its own two abilities.
    let jace = jaces(&s, P0)[0];
    let s = resolve_top(&activate(&s, P0, jace, 2, vec![], Payment::default()).unwrap());
    assert_eq!(life(&s, P1), 19);
    assert_eq!(life(&s, P0), 21);
    assert_eq!(jace_loyalty(&s, P0), 3);
}

#[test]
fn sanctum_lurker_keeps_zero_loyalty_planeswalkers() {
    let s = Scenario::new()
        .hand(P0, &[SANCTUM_LURKER, HEROS_DOWNFALL])
        .mana(P0, Black, 6)
        .build();
    let s = resolve_top(&resolve_top(&cast0(&s, &SANCTUM_LURKER, vec![])));
    let jace = jaces(&s, P0)[0];
    // [−1]: Surveil 1 (nothing to surveil) takes Jace to 0 loyalty.
    let s = resolve_top(&activate(&s, P0, jace, 0, vec![], Payment::default()).unwrap());
    assert_eq!(jace_loyalty(&s, P0), 0);
    // Without the Lurker, it goes.
    let lurker = bf(&s, P0, &SANCTUM_LURKER);
    let s = resolve_top(&cast0(&s, &HEROS_DOWNFALL, vec![obj(lurker)]));
    assert!(jaces(&s, P0).is_empty());
}

#[test]
fn screeching_soulbreaker() {
    let s = Scenario::new()
        .battlefield(P0, &[SCREECHING_SOULBREAKER])
        .build();
    let sb = bf(&s, P0, &SCREECHING_SOULBREAKER);
    assert!(s.has_keyword(sb, Keyword::Flying));
    let s = attack(&to_attack(&s), P0, &[sb], P1);
    let s = resolve_top(&s);
    assert_eq!(life(&s, P1), 19);
    assert_eq!(life(&s, P0), 21);
}

#[test]
fn silence_the_echo_paying_three() {
    let s = Scenario::new()
        .battlefield(P1, &[LILIANA_DREADHORDE_GENERAL])
        .hand(P0, &[SILENCE_THE_ECHO])
        .mana(P0, Black, 5)
        .build();
    let lili = bf(&s, P1, &LILIANA_DREADHORDE_GENERAL);
    let s = resolve_top(&cast0(&s, &SILENCE_THE_ECHO, vec![obj(lili)]));
    assert!(in_gy(&s, P1, &LILIANA_DREADHORDE_GENERAL));
    assert_eq!(s.player(P0).mana_pool.get(Black), 0);
}

#[test]
fn silence_the_echo_sacrificing() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SILENCE_THE_ECHO])
        .mana(P0, Black, 2)
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let bear = bf(&s, P1, &BEAR_CUB);
    // Without the sacrifice, two mana isn't enough.
    assert!(
        try_cast(
            &s,
            P0,
            &SILENCE_THE_ECHO,
            vec![obj(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast(
        &s,
        P0,
        &SILENCE_THE_ECHO,
        vec![obj(bear)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(lions)],
            ..Payment::from_pool()
        },
    );
    assert!(in_gy(&s, P0, &SAVANNAH_LIONS));
    let s = resolve_top(&s);
    assert!(in_gy(&s, P1, &BEAR_CUB));
}

#[test]
fn solve_for_disappointment() {
    let s = Scenario::new()
        .hand(P1, &[SWAMP, SERRA_ANGEL, LAST_GASP])
        .hand(P0, &[SOLVE_FOR_DISAPPOINTMENT])
        .mana(P0, Black, 2)
        .build();
    let s = resolve_top(&cast0(
        &s,
        &SOLVE_FOR_DISAPPOINTMENT,
        vec![Target::Player(P1)],
    ));
    let (who, c) = choice(&s);
    assert_eq!(who, P0);
    let EffectChoice::ChooseCards { candidates, .. } = c else {
        panic!("expected a choice from the hand, got {c:?}");
    };
    // Only the nonland permanent card.
    let angel = hand(&s, P1, &SERRA_ANGEL);
    assert_eq!(candidates, vec![angel]);
    let s = choose(&s, P0, vec![angel]);
    assert!(in_gy(&s, P1, &SERRA_ANGEL));
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(jace_loyalty(&s, P0), 1);
}

#[test]
fn terminal_criticism() {
    let s = Scenario::new()
        .battlefield(P1, &[FIRE_ELEMENTAL, BEAR_CUB])
        .permanent(P1, blue_creature())
        .hand(P0, &[TERMINAL_CRITICISM])
        .mana(P0, Black, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &TERMINAL_CRITICISM,
            vec![obj(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let drake = tokens_named(&s, P1, "Drake Token")[0];
    assert!(
        try_cast(
            &s,
            P0,
            &TERMINAL_CRITICISM,
            vec![obj(drake)],
            Payment::from_pool()
        )
        .is_ok()
    );
    let fire = bf(&s, P1, &FIRE_ELEMENTAL);
    let s = resolve_top(&cast0(&s, &TERMINAL_CRITICISM, vec![obj(fire)]));
    assert!(in_gy(&s, P1, &FIRE_ELEMENTAL));
    assert_eq!(life(&s, P0), 21);
}

#[test]
fn theoretical_necromancer() {
    let s = Scenario::new()
        .graveyard(P0, &[THEORETICAL_NECROMANCER, SERRA_ANGEL])
        .mana(P0, Black, 4)
        .build();
    let necro = gy(&s, P0, &THEORETICAL_NECROMANCER);
    // "Another" creature card.
    assert!(activate(&s, P0, necro, 0, vec![obj(necro)], Payment::from_pool()).is_err());
    let angel = gy(&s, P0, &SERRA_ANGEL);
    let s = activate(&s, P0, necro, 0, vec![obj(angel)], Payment::from_pool()).unwrap();
    assert!(in_exile(&s, &THEORETICAL_NECROMANCER));
    let s = resolve_top(&s);
    hand(&s, P0, &SERRA_ANGEL);
}

#[test]
fn theoretical_necromancer_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[THEORETICAL_NECROMANCER])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &THEORETICAL_NECROMANCER)), (4, 1));
}

#[test]
fn void_extrapolator_has_threshold_and_omit_variables_mills_three() {
    let s = Scenario::new()
        .battlefield(P0, &[VOID_EXTRAPOLATOR_OMIT_VARIABLES])
        .prepared(P0, &VOID_EXTRAPOLATOR_OMIT_VARIABLES)
        .graveyard(P0, &[FOREST; 4])
        .library(P0, &[ISLAND; 5])
        .mana(P0, ManaType::Black, 1)
        .build();
    let void = s
        .find_on_battlefield(P0, &VOID_EXTRAPOLATOR_OMIT_VARIABLES)
        .unwrap();
    assert_eq!(s.power(void), Some(2));
    let s = resolve_top(&cast_prepared(&s, P0, void, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).graveyard.len(), 7);
    assert_eq!((s.power(void), s.toughness(void)), (Some(3), Some(3)));
}

#[test]
fn vraskas_final_mercy_destroys() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[VRASKAS_FINAL_MERCY])
        .mana(P0, Black, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_mode0(&s, &VRASKAS_FINAL_MERCY, vec![obj(angel)], 0));
    assert!(in_gy(&s, P1, &SERRA_ANGEL));
    assert_eq!(life(&s, P0), 18);
    assert!(jaces(&s, P0).is_empty());
}

#[test]
fn vraskas_final_mercy_empowers() {
    let s = Scenario::new()
        .hand(P0, &[VRASKAS_FINAL_MERCY])
        .mana(P0, Black, 2)
        .build();
    let s = resolve_top(&cast_mode0(&s, &VRASKAS_FINAL_MERCY, vec![], 1));
    assert_eq!(life(&s, P0), 18);
    assert_eq!(jace_loyalty(&s, P0), 6);
}

#[test]
fn danitha_spear_of_agony() {
    let s = Scenario::new()
        .battlefield(P0, &[DANITHA_SPEAR_OF_AGONY, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LAST_GASP, LAST_GASP, BREAK_UNDER_PRESSURE])
        .mana(P0, Black, 7)
        .build();
    let danitha = bf(&s, P0, &DANITHA_SPEAR_OF_AGONY);
    assert!(s.has_keyword(danitha, Keyword::FirstStrike));
    // Targeting your own creature: nothing.
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast0(&s, &LAST_GASP, vec![obj(bear)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    // A creature an opponent controls.
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast0(&s, &LAST_GASP, vec![obj(angel)]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(counters(&s, danitha, CounterKind::PlusOnePlusOne), 1);
    // An opponent.
    let s = cast0(&s, &BREAK_UNDER_PRESSURE, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, danitha, CounterKind::PlusOnePlusOne), 2);
    assert_eq!(pt(&s, danitha), (4, 4));
}

#[test]
fn gallia_tragic_host() {
    let s = Scenario::new()
        .graveyard(P0, &[GALLIA_TRAGIC_HOST, BEAR_CUB])
        .mana(P0, Black, 5)
        .build();
    let gallia = gy(&s, P0, &GALLIA_TRAGIC_HOST);
    let exiling = |id| Payment {
        additional: vec![AdditionalCost::Exile(id)],
        ..Payment::from_pool()
    };
    // Not herself.
    assert!(activate(&s, P0, gallia, 1, vec![], exiling(gallia)).is_err());
    let bear = gy(&s, P0, &BEAR_CUB);
    let s = activate(&s, P0, gallia, 1, vec![], exiling(bear)).unwrap();
    assert!(in_exile(&s, &BEAR_CUB));
    let s = resolve_top(&s);
    let gallia = bf(&s, P0, &GALLIA_TRAGIC_HOST);
    assert!(s.object(gallia).unwrap().tapped);
    assert_eq!(pt(&s, gallia), (3, 2));
    assert!(s.has_keyword(gallia, Keyword::Menace));
}

#[test]
fn garruk_exiles_opponents_dying_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_VEILED_BUTCHER, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[HEROS_DOWNFALL, HEROS_DOWNFALL])
        .mana(P0, Black, 6)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast0(&s, &HEROS_DOWNFALL, vec![obj(bear)]));
    assert!(in_exile(&s, &BEAR_CUB));
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = resolve_top(&cast0(&s, &HEROS_DOWNFALL, vec![obj(lions)]));
    assert!(in_gy(&s, P0, &SAVANNAH_LIONS));
}

#[test]
fn garruk_plus_two_lasts_until_your_next_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_VEILED_BUTCHER])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[SWAMP; 3])
        .library(P1, &[SWAMP; 3])
        .build();
    let garruk = bf(&s, P0, &GARRUK_VEILED_BUTCHER);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s =
        resolve_top(&activate(&s, P0, garruk, 1, vec![obj(angel)], Payment::default()).unwrap());
    assert_eq!(counters(&s, garruk, CounterKind::Loyalty), 7);
    assert_eq!(pt(&s, angel), (0, 3));
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(pt(&s, angel), (0, 3), "still during the opponent's turn");
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert_eq!(pt(&s, angel), (4, 4));
}

#[test]
fn garruk_minus_two() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_VEILED_BUTCHER, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let garruk = bf(&s, P0, &GARRUK_VEILED_BUTCHER);
    let s = resolve_top(&activate(&s, P0, garruk, 2, vec![], Payment::default()).unwrap());
    assert!(in_gy(&s, P0, &BEAR_CUB));
    // The opponent's creature would die: exiled instead.
    assert!(in_exile(&s, &SERRA_ANGEL));
    let beast = tokens_named(&s, P0, "Beast Token");
    assert_eq!(beast.len(), 1);
    assert_eq!(pt(&s, beast[0]), (4, 4));
    assert!(s.has_keyword(beast[0], Keyword::Trample));
    assert_eq!(counters(&s, garruk, CounterKind::Loyalty), 3);
}

#[test]
fn garruk_minus_two_without_your_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_VEILED_BUTCHER])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let garruk = bf(&s, P0, &GARRUK_VEILED_BUTCHER);
    let s = resolve_top(&activate(&s, P0, garruk, 2, vec![], Payment::default()).unwrap());
    assert!(in_exile(&s, &SERRA_ANGEL));
    assert!(tokens_named(&s, P0, "Beast Token").is_empty());
}

fn garruk_minus_three_discarding(discard: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_VEILED_BUTCHER])
        .hand(P1, &[SWAMP, SERRA_ANGEL, FIRE_ELEMENTAL])
        .library(P0, &[SWAMP])
        .build();
    let garruk = bf(&s, P0, &GARRUK_VEILED_BUTCHER);
    let s = resolve_top(&activate(&s, P0, garruk, 3, vec![], Payment::default()).unwrap());
    let chosen = discard.iter().map(|c| hand(&s, P1, c)).collect();
    choose(&s, P1, chosen)
}

#[test]
fn garruk_minus_three() {
    // Only one nonland card discarded: you draw.
    let s = garruk_minus_three_discarding(&[SWAMP, SERRA_ANGEL]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P0).hand.len(), 1);
    // Two nonland cards: no draw.
    let s = garruk_minus_three_discarding(&[FIRE_ELEMENTAL, SERRA_ANGEL]);
    assert_eq!(s.player(P0).hand.len(), 0);
}

#[test]
fn gideon_the_oathless_ward() {
    let base = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GIDEON_THE_OATHLESS])
        .hand(P1, &[LAST_GASP, SWAMP])
        .mana(P1, Black, 2);
    // Paid: the discard lets the spell resolve.
    let s = base.clone().build();
    let gideon = bf(&s, P0, &GIDEON_THE_OATHLESS);
    let s = cast(&s, P1, &LAST_GASP, vec![obj(gideon)], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "ward triggers");
    let s = resolve_top(&s);
    let swamp = hand(&s, P1, &SWAMP);
    let s = choose(&s, P1, vec![swamp]);
    assert!(in_gy(&s, P1, &SWAMP));
    let s = resolve_top(&s);
    assert!(in_gy(&s, P0, &GIDEON_THE_OATHLESS));
    // Declined: countered.
    let s = base.build();
    let s = cast(&s, P1, &LAST_GASP, vec![obj(gideon)], Payment::from_pool());
    let s = choose(&resolve_top(&s), P1, vec![]);
    assert!(s.stack.is_empty());
    assert!(in_gy(&s, P1, &LAST_GASP));
    assert!(on_bf(&s, P0, &GIDEON_THE_OATHLESS));
}

#[test]
fn gideon_the_oathless_punishes_creatures_and_loyalty_abilities() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GIDEON_THE_OATHLESS])
        .battlefield(P1, &[LILIANA_DREADHORDE_GENERAL])
        .hand(P1, &[BEAR_CUB])
        .mana(P1, ManaType::Green, 2)
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &GIDEON_THE_OATHLESS)), (3, 3));
    // A creature an opponent controls enters.
    let s = resolve_top(&cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(life(&s, P1), 19);
    // An opponent activates a loyalty ability.
    let lili = bf(&s, P1, &LILIANA_DREADHORDE_GENERAL);
    let s = activate(&s, P1, lili, 1, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(life(&s, P1), 18);
}

#[test]
fn liliana_mills_when_others_enter_and_exhausts_once() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_THE_REPENTANT])
        .hand(P0, &[BEAR_CUB])
        .graveyard(P0, &[BLOSSOM_BLESSED_ANGEL_SEED_SUTURE, FOREST])
        .library(P0, &[ISLAND; 4])
        .mana(P0, ManaType::Green, 2)
        .build();
    let liliana = s.find_on_battlefield(P0, &LILIANA_THE_REPENTANT).unwrap();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "another creature entered");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 2);

    let s = Scenario::new().mana(P0, ManaType::Black, 6).add_to(&s);
    let angel = s
        .find_in_graveyard(P0, &BLOSSOM_BLESSED_ANGEL_SEED_SUTURE)
        .unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    assert!(
        activate(
            &s,
            P0,
            liliana,
            1,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature or planeswalker card"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            liliana,
            1,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let angel = s
        .find_on_battlefield(P0, &BLOSSOM_BLESSED_ANGEL_SEED_SUTURE)
        .expect("returned");
    assert!(is_prepared(&s, angel), "it enters prepared");
    assert_eq!(s.power(liliana), Some(3));
    // The Angel entering triggered Liliana too.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    // Rule 702.177a: activate only once.
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 6)
        .graveyard(P0, &[BEAR_CUB])
        .add_to(&s);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        activate(
            &s,
            P0,
            liliana,
            1,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn loot_the_anomaly() {
    let s = Scenario::new().battlefield(P0, &[LOOT_THE_ANOMALY]).build();
    let loot = bf(&s, P0, &LOOT_THE_ANOMALY);
    assert_eq!(pt(&s, loot), (-2, 4));
    let s = attack(&to_attack(&s), P0, &[loot], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(
        life(&s, P1),
        18,
        "assigns 2 as though its power were positive"
    );
}

#[test]
fn loot_the_anomaly_threshold() {
    // Six cards: can't activate.
    let s = Scenario::new()
        .battlefield(P0, &[LOOT_THE_ANOMALY, BEAR_CUB])
        .graveyard(P0, &[SWAMP; 6])
        .build();
    let loot = bf(&s, P0, &LOOT_THE_ANOMALY);
    let bear = bf(&s, P0, &BEAR_CUB);
    let sacrificing = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, loot, 1, vec![], sacrificing.clone()).is_err());
    // Seven: -2/-0, so it hits harder.
    let s = Scenario::new()
        .battlefield(P0, &[LOOT_THE_ANOMALY, BEAR_CUB])
        .graveyard(P0, &[SWAMP; 7])
        .build();
    let loot = bf(&s, P0, &LOOT_THE_ANOMALY);
    let bear = bf(&s, P0, &BEAR_CUB);
    let sacrificing = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear)],
        ..Payment::default()
    };
    // Not himself.
    let self_sac = Payment {
        additional: vec![AdditionalCost::Sacrifice(loot)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, loot, 1, vec![], self_sac).is_err());
    let s = resolve_top(&activate(&s, P0, loot, 1, vec![], sacrificing).unwrap());
    assert!(in_gy(&s, P0, &BEAR_CUB));
    assert_eq!(pt(&s, loot), (-4, 4));
    let s = attack(&to_attack(&s), P0, &[loot], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(life(&s, P1), 16);
}

#[test]
fn mabel_bitter_recluse() {
    let oil = CounterKind::Named("oil".into());
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 2)
        .counters(P1, &SERRA_ANGEL, oil.clone(), 2)
        .hand(P0, &[MABEL_BITTER_RECLUSE])
        .mana(P0, Black, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_then_target(
        &cast0(&s, &MABEL_BITTER_RECLUSE, vec![]),
        P0,
        vec![obj(angel)],
    );
    let mabel = bf(&s, P0, &MABEL_BITTER_RECLUSE);
    assert!(s.has_keyword(mabel, Keyword::Deathtouch));
    let s = resolve_top(&s);
    let (who, c) = choice(&s);
    assert_eq!(who, P0);
    let EffectChoice::RemoveCounters { options, .. } = c else {
        panic!("expected a counter choice, got {c:?}");
    };
    // Any split of up to three counters, none included.
    assert!(
        options
            .iter()
            .all(|o| o.iter().map(|(_, n)| n).sum::<u32>() <= 3)
    );
    assert_eq!(options[0], vec![]);
    let want = vec![(CounterKind::PlusOnePlusOne, 2), (oil.clone(), 1)];
    let i = options
        .iter()
        .position(|o| {
            let mut o = o.clone();
            o.sort_by_key(|(k, _)| format!("{k:?}"));
            let mut w = want.clone();
            w.sort_by_key(|(k, _)| format!("{k:?}"));
            o == w
        })
        .expect("two +1/+1 counters and an oil counter");
    let s = option(&s, P0, i);
    assert_eq!(counters(&s, angel, CounterKind::PlusOnePlusOne), 0);
    assert_eq!(counters(&s, angel, oil), 1);
    assert_eq!(pt(&s, angel), (4, 4));
}

#[test]
fn massacre_girl_most_wanted() {
    let s = Scenario::new()
        .battlefield(P0, &[MASSACRE_GIRL_MOST_WANTED, BEAR_CUB])
        .hand(P0, &[HEROS_DOWNFALL])
        .mana(P0, Black, 3)
        .build();
    let girl = bf(&s, P0, &MASSACRE_GIRL_MOST_WANTED);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_then_target(
        &cast0(&s, &HEROS_DOWNFALL, vec![obj(bear)]),
        P0,
        vec![Target::Player(P1)],
    );
    let s = resolve_top(&s);
    assert_eq!(life(&s, P1), 19);
    assert_eq!(life(&s, P0), 21);
    // The opponent was dealt noncombat damage.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, girl, CounterKind::PlusOnePlusOne), 1);
    assert_eq!(pt(&s, girl), (5, 5));
}

#[test]
fn proft_sinister_mastermind_threshold() {
    let s = Scenario::new()
        .hand(P0, &[PROFT_SINISTER_MASTERMIND])
        .graveyard(P0, &[SWAMP; 6])
        .mana(P0, Black, 3)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &PROFT_SINISTER_MASTERMIND,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = Scenario::new()
        .hand(P0, &[PROFT_SINISTER_MASTERMIND])
        .graveyard(P0, &[SWAMP; 7])
        .mana(P0, Black, 3)
        .build();
    let s = resolve_top(&cast0(&s, &PROFT_SINISTER_MASTERMIND, vec![]));
    let proft = bf(&s, P0, &PROFT_SINISTER_MASTERMIND);
    assert_eq!(pt(&s, proft), (5, 5));
    assert!(s.has_keyword(proft, Keyword::Menace));
}

#[test]
fn proft_sinister_mastermind_discard() {
    let s = Scenario::new()
        .hand(P0, &[PROFT_SINISTER_MASTERMIND])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, Black, 1)
        .build();
    let proft = hand(&s, P0, &PROFT_SINISTER_MASTERMIND);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = activate(&s, P0, proft, 2, vec![obj(angel)], Payment::from_pool()).unwrap();
    assert!(in_gy(&s, P0, &PROFT_SINISTER_MASTERMIND));
    let s = resolve_top(&s);
    assert_eq!(pt(&s, angel), (1, 3));
}

/// Teyo cast with flash on the opponent's turn, targeting `target`.
fn teyo_targeting(target: &OracleId) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB, LILIANA_DREADHORDE_GENERAL])
        .hand(P0, &[TEYO_DIAMONDBLADE_MAGE])
        .mana(P0, Black, 4)
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let t = bf(&s, P0, target);
    let s = resolve_then_target(
        &cast0(&s, &TEYO_DIAMONDBLADE_MAGE, vec![]),
        P0,
        vec![obj(t)],
    );
    (resolve_top(&s), t)
}

#[test]
fn teyo_diamondblade_mage() {
    let (s, bear) = teyo_targeting(&BEAR_CUB);
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
    assert_eq!(counters(&s, bear, CounterKind::PlusOnePlusOne), 1);
    assert_eq!(counters(&s, bear, CounterKind::Loyalty), 0);
    let teyo = bf(&s, P0, &TEYO_DIAMONDBLADE_MAGE);
    assert_eq!(pt(&s, teyo), (3, 1));
    assert!(s.has_keyword(teyo, Keyword::Flash));
    // A planeswalker gets a loyalty counter instead.
    let (s, lili) = teyo_targeting(&LILIANA_DREADHORDE_GENERAL);
    assert_eq!(counters(&s, lili, CounterKind::Loyalty), 7);
    assert_eq!(counters(&s, lili, CounterKind::PlusOnePlusOne), 0);
}

#[test]
fn tinybones_pocket_nuisance() {
    let s = Scenario::new()
        .hand(P0, &[TINYBONES_POCKET_NUISANCE])
        .hand(P1, &[SWAMP])
        .mana(P0, Black, 3)
        .build();
    let s = resolve_top(&cast0(&s, &TINYBONES_POCKET_NUISANCE, vec![]));
    assert_eq!(pt(&s, bf(&s, P0, &TINYBONES_POCKET_NUISANCE)), (2, 1));
    let s = resolve_top(&s);
    assert!(in_gy(&s, P1, &SWAMP));
    // The discard triggers it.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(life(&s, P1), 19);
    assert_eq!(life(&s, P0), 20);
}

#[test]
fn tinybones_triggers_once_for_several_cards_and_for_any_player() {
    let s = Scenario::new()
        .battlefield(P0, &[TINYBONES_POCKET_NUISANCE, GARRUK_VEILED_BUTCHER])
        .hand(P0, &[PROFT_SINISTER_MASTERMIND])
        .hand(P1, &[SWAMP, SWAMP])
        .library(P0, &[SWAMP])
        .mana(P0, Black, 1)
        .build();
    // Garruk's −3: the opponent discards two cards at once.
    let garruk = bf(&s, P0, &GARRUK_VEILED_BUTCHER);
    let s = resolve_top(&activate(&s, P0, garruk, 3, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.stack.len(), 1, "one trigger for both cards");
    let s = resolve_top(&s);
    assert_eq!(life(&s, P1), 19);
    // You discarding a card counts too.
    let proft = hand(&s, P0, &PROFT_SINISTER_MASTERMIND);
    let tiny = bf(&s, P0, &TINYBONES_POCKET_NUISANCE);
    let s = activate(&s, P0, proft, 2, vec![obj(tiny)], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(life(&s, P1), 18);
}

#[test]
fn way_of_the_deathbringer() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[WAY_OF_THE_DEATHBRINGER])
        .mana(P0, Black, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast0(&s, &WAY_OF_THE_DEATHBRINGER, vec![])));
    assert_eq!(jace_loyalty(&s, P0), 5);
    // Jace has the granted [−2].
    let jace = jaces(&s, P0)[0];
    let s = resolve_top(&activate(&s, P0, jace, 2, vec![], Payment::default()).unwrap());
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = choose(&s, P0, vec![bear]);
    assert!(in_gy(&s, P0, &BEAR_CUB));
    let beast = tokens_named(&s, P0, "Beast Token");
    assert_eq!(beast.len(), 1);
    assert_eq!(pt(&s, beast[0]), (4, 4));
    assert!(s.has_keyword(beast[0], Keyword::Trample));
    assert_eq!(jace_loyalty(&s, P0), 3);
}

#[test]
fn way_of_the_deathbringer_sacrifice_is_optional() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BEAR_CUB, WAY_OF_THE_DEATHBRINGER, GARRUK_VEILED_BUTCHER],
        )
        .build();
    let garruk = bf(&s, P0, &GARRUK_VEILED_BUTCHER);
    // Garruk's own three, then the granted one.
    let s = resolve_top(&activate(&s, P0, garruk, 4, vec![], Payment::default()).unwrap());
    let s = choose(&s, P0, vec![]);
    assert!(on_bf(&s, P0, &BEAR_CUB));
    assert!(tokens_named(&s, P0, "Beast Token").is_empty());
    assert_eq!(counters(&s, garruk, CounterKind::Loyalty), 3);
}

#[test]
fn way_of_the_necromancer() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GARRUK_VEILED_BUTCHER])
        .hand(P0, &[WAY_OF_THE_NECROMANCER, HEROS_DOWNFALL])
        .mana(P0, Black, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast0(&s, &WAY_OF_THE_NECROMANCER, vec![])));
    assert_eq!(jace_loyalty(&s, P0), 2);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast0(&s, &HEROS_DOWNFALL, vec![obj(bear)]));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(jace_loyalty(&s, P0), 3);
    let garruk = bf(&s, P0, &GARRUK_VEILED_BUTCHER);
    assert_eq!(counters(&s, garruk, CounterKind::Loyalty), 6);
}

#[test]
fn winter_tormented_loner() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .graveyard(P0, &[SAVANNAH_LIONS, LILIANA_DREADHORDE_GENERAL, SWAMP])
        .hand(P0, &[WINTER_TORMENTED_LONER])
        .mana(P0, Black, 3)
        .build();
    let s = resolve_top(&cast0(&s, &WINTER_TORMENTED_LONER, vec![]));
    let winter = bf(&s, P0, &WINTER_TORMENTED_LONER);
    // A creature card and a planeswalker card.
    assert_eq!(pt(&s, winter), (2, 3));
    let s = resolve_top(&s);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = choose(&s, P0, vec![bear]);
    assert_eq!(pt(&s, winter), (3, 3));
    // When you do: each opponent sacrifices a creature.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(in_gy(&s, P1, &SERRA_ANGEL));
}

#[test]
fn winter_tormented_loner_sacrifice_is_optional() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[WINTER_TORMENTED_LONER])
        .mana(P0, Black, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast0(&s, &WINTER_TORMENTED_LONER, vec![])));
    let s = choose(&s, P0, vec![]);
    assert!(s.stack.is_empty());
    assert!(on_bf(&s, P0, &BEAR_CUB) && on_bf(&s, P1, &SERRA_ANGEL));
}

#[test]
fn yargle_glutton_of_urborg() {
    let s = Scenario::new()
        .hand(P0, &[YARGLE_GLUTTON_OF_URBORG])
        .mana(P0, Black, 5)
        .build();
    let s = resolve_top(&cast0(&s, &YARGLE_GLUTTON_OF_URBORG, vec![]));
    let yargle = bf(&s, P0, &YARGLE_GLUTTON_OF_URBORG);
    assert_eq!(pt(&s, yargle), (9, 3));
    assert!(s.characteristics(yargle).unwrap().is_legendary());
}
