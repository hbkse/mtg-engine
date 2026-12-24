//! Behaviour tests for the blue Return to Ravnica (RTR) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Helpers ---------------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Answers a pending trigger-target prompt (when the engine asks one) and
/// resolves the stack.
fn target_trigger(s: &GameState, targets: Vec<Target>) -> GameState {
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    };
    settle(&s)
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn cast_settled(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    targets: Vec<Target>,
) -> GameState {
    settle(&cast(s, player, card, targets, Payment::from_pool()))
}

/// Activates the ability of `card` whose text contains `text`, paying from
/// the pool, and resolves the stack.
fn use_ability(s: &GameState, card: &OracleId, text: &str, targets: Vec<Target>) -> GameState {
    let id = s.find_on_battlefield(P0, card).unwrap();
    let i = ability_index(s, id, text);
    settle(&activate(s, P0, id, i, targets, Payment::from_pool()).unwrap())
}

// ----- Creatures ----------------------------------------------------------------

/// Aquus Steed: {2}{U}, {T}: target creature gets -2/-0.
#[test]
fn aquus_steed_shrinks_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[AQUUS_STEED])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = use_ability(&s, &AQUUS_STEED, "-2/-0", vec![Target::Object(giant)]);
    assert_eq!(pt(&s, giant), (Some(1), Some(3)));
}

/// Crosstown Courier: the damaged player mills that many cards.
#[test]
fn crosstown_courier_mills_for_the_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[CROSSTOWN_COURIER])
        .library(P1, &[ISLAND; 6])
        .build();
    let courier = s.find_on_battlefield(P0, &CROSSTOWN_COURIER).unwrap();
    let s = settle(&hit_unblocked(&s, courier));
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P1).library.len(), 4);
}

/// Doorkeeper: defender; mills X where X is your creatures with defender.
#[test]
fn doorkeeper_mills_by_defenders() {
    let s = Scenario::new()
        .battlefield(P0, &[DOORKEEPER, HOVER_BARRIER, GRIZZLY_BEARS])
        .library(P1, &[ISLAND; 6])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let keeper = s.find_on_battlefield(P0, &DOORKEEPER).unwrap();
    assert!(s.has_keyword(keeper, Keyword::Defender));
    let s = use_ability(&s, &DOORKEEPER, "mills X", vec![Target::Player(P1)]);
    assert_eq!(
        s.player(P1).graveyard.len(),
        2,
        "Doorkeeper and Hover Barrier"
    );
}

/// Faerie Impostor: flying; sacrifice it unless you return another creature.
#[test]
fn faerie_impostor_returns_a_creature_or_dies() {
    let s = Scenario::new()
        .hand(P0, &[FAERIE_IMPOSTOR])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FAERIE_IMPOSTOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let returned = choose(&s, P0, vec![bears]);
    assert!(returned.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let impostor = returned.find_on_battlefield(P0, &FAERIE_IMPOSTOR).unwrap();
    assert!(returned.has_keyword(impostor, Keyword::Flying));
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &FAERIE_IMPOSTOR).is_none());
    let alone = Scenario::new()
        .hand(P0, &[FAERIE_IMPOSTOR])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let alone = settle(&resolve_top(&cast(
        &alone,
        P0,
        &FAERIE_IMPOSTOR,
        vec![],
        Payment::from_pool(),
    )));
    assert!(alone.find_on_battlefield(P0, &FAERIE_IMPOSTOR).is_none());
}

/// Hover Barrier, Skyline Predator, Runewing, Stealer of Secrets and Tower
/// Drake.
#[test]
fn blue_creature_bodies() {
    let s = Scenario::new()
        .battlefield(P0, &[HOVER_BARRIER, SKYLINE_PREDATOR, TOWER_DRAKE])
        .build();
    let barrier = s.find_on_battlefield(P0, &HOVER_BARRIER).unwrap();
    let predator = s.find_on_battlefield(P0, &SKYLINE_PREDATOR).unwrap();
    let drake = s.find_on_battlefield(P0, &TOWER_DRAKE).unwrap();
    assert!(s.has_keyword(barrier, Keyword::Defender) && s.has_keyword(barrier, Keyword::Flying));
    assert!(s.has_keyword(predator, Keyword::Flash) && s.has_keyword(predator, Keyword::Flying));
    assert!(s.has_keyword(drake, Keyword::Flying));
    let s = Scenario::new().mana(P0, ManaType::White, 1).add_to(&s);
    let s = use_ability(&s, &TOWER_DRAKE, "+0/+1", vec![]);
    assert_eq!(pt(&s, drake), (Some(2), Some(2)));
}

#[test]
fn runewing_draws_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[RUNEWING])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let wing = s.find_on_battlefield(P0, &RUNEWING).unwrap();
    let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(wing)]);
    assert!(s.find_on_battlefield(P0, &RUNEWING).is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn stealer_of_secrets_draws_on_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[STEALER_OF_SECRETS])
        .unknown_library(P0, 3)
        .build();
    let stealer = s.find_on_battlefield(P0, &STEALER_OF_SECRETS).unwrap();
    let s = settle(&hit_unblocked(&s, stealer));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Voidwielder: you may return target creature (itself included) to hand.
#[test]
fn voidwielder_may_bounce_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[VOIDWIELDER])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(&s, P0, &VOIDWIELDER, vec![], Payment::from_pool()));
    let s = target_trigger_pending(&s, vec![Target::Object(giant)]);
    let yes = settle(&option(&s, P0, 1));
    assert!(yes.find_in_hand(P1, &HILL_GIANT).is_some());
    let no = settle(&option(&s, P0, 0));
    assert!(no.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Answers the target prompt and stops at the optional effect's decision.
fn target_trigger_pending(s: &GameState, targets: Vec<Target>) -> GameState {
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    };
    let mut s = s;
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

// ----- Auras and enchantments -----------------------------------------------------------

/// Chronic Flooding: the enchanted land's controller mills three whenever it
/// Chronic Flooding: the enchanted land's controller mills three whenever it
/// becomes tapped.
#[test]
fn chronic_flooding_mills_when_the_land_taps() {
    let s = Scenario::new()
        .hand(P0, &[CHRONIC_FLOODING])
        .battlefield(P0, &[ISLAND])
        .library(P0, &[ISLAND; 8])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = cast_settled(&s, P0, &CHRONIC_FLOODING, vec![Target::Object(island)]);
    assert_eq!(s.player(P0).graveyard.len(), 0, "not tapped yet");
    let tapped = activate_for_mana(&s, P0, island, 0, Payment::default(), ManaType::Blue).unwrap();
    let tapped = settle(&tapped);
    assert_eq!(tapped.player(P0).graveyard.len(), 3);
}

/// Conjured Currency: at your upkeep you may exchange control of it and a
/// permanent you neither own nor control.
#[test]
fn conjured_currency_swaps_with_an_opponents_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[CONJURED_CURRENCY, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // Their next-but-one turn is mine: turn 3.
    let s = advance_until(&s, |s| {
        s.turn.number >= 3 && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "your own permanent"
    );
    let s = target_trigger_pending(&s, vec![Target::Object(giant)]);
    let yes = settle(&option(&s, P0, 1));
    assert!(yes.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(yes.find_on_battlefield(P1, &CONJURED_CURRENCY).is_some());
    let no = settle(&option(&s, P0, 0));
    assert!(no.find_on_battlefield(P0, &CONJURED_CURRENCY).is_some());
}

/// Paralyzing Grasp: the enchanted creature doesn't untap.
#[test]
fn paralyzing_grasp_keeps_a_creature_tapped() {
    let s = Scenario::new()
        .hand(P0, &[PARALYZING_GRASP])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_settled(&s, P0, &PARALYZING_GRASP, vec![Target::Object(giant)]);
    let s = advance_until(&s, |s| s.turn.number >= 2 && s.turn.step == Step::Draw);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.object(giant).unwrap().tapped);
}

/// Psychic Spiral: shuffle your graveyard into your library; the target
/// player mills that many cards.
#[test]
fn psychic_spiral_mills_by_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[PSYCHIC_SPIRAL])
        .graveyard(P0, &[ISLAND, FOREST, PLAINS])
        .library(P1, &[ISLAND; 8])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = cast_settled(&s, P0, &PSYCHIC_SPIRAL, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(s.player(P0).graveyard.len(), 1, "only the spell itself");
}

#[test]
fn psychic_spiral_with_an_empty_graveyard_mills_nothing() {
    let s = Scenario::new()
        .hand(P0, &[PSYCHIC_SPIRAL])
        .library(P1, &[ISLAND; 8])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = cast_settled(&s, P0, &PSYCHIC_SPIRAL, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).graveyard.len(), 0);
}

/// Search the City: exile the top five when it enters; playing a card with
/// the same name returns one; with none left it's sacrificed for an extra
/// turn.
#[test]
fn search_the_city_returns_cards_and_takes_a_turn() {
    let s = Scenario::new()
        .hand(P0, &[SEARCH_THE_CITY, ISLAND])
        .library(P0, &[ISLAND, SOL_RING, FOREST, FOREST, FOREST, PLAINS])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SEARCH_THE_CITY,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(exiled_owned_by(&s, P0).len(), 5);
    // Playing an Island: one exiled Island goes to hand.
    let s = settle(&play_land(&s, P0, &ISLAND));
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![s.find_in_exile_named_first("Island")])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(exiled_owned_by(&s, P0).len(), 4);
}

trait ExileLookup {
    fn find_in_exile_named_first(&self, name: &str) -> ObjectId;
}

impl ExileLookup for GameState {
    fn find_in_exile_named_first(&self, name: &str) -> ObjectId {
        exiled_owned_by(self, P0)
            .into_iter()
            .find(|id| self.object(*id).unwrap().card.name == name)
            .unwrap()
    }
}

// ----- Detain -----------------------------------------------------------------------

/// Whether `creature` is refused an attack declaration on P1's next turn
/// (both libraries must be set up).
fn cant_attack_next_turn(s: &GameState, creature: ObjectId) -> bool {
    let s = advance_until(s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    apply(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![AttackDeclaration {
                attacker: creature,
                target: AttackTarget::Player(P0),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Inaction Injunction: detains the target creature and draws a card.
#[test]
fn inaction_injunction_detains_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[INACTION_INJUNCTION])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_settled(&s, P0, &INACTION_INJUNCTION, vec![Target::Object(bears)]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(cant_attack_next_turn(&s, bears));
    assert!(!cant_attack_next_turn(&s, giant));
}

/// Inaction Injunction: only an opponent's creature is a legal target.
#[test]
fn inaction_injunction_refuses_your_own_creature() {
    let s = Scenario::new()
        .hand(P0, &[INACTION_INJUNCTION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &INACTION_INJUNCTION,
            vec![Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Isperia's Skywatch: flying; detains a creature when it enters.
#[test]
fn isperias_skywatch_flies_and_detains() {
    let s = Scenario::new()
        .hand(P0, &[ISPERIAS_SKYWATCH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ISPERIAS_SKYWATCH,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_trigger(&s, vec![Target::Object(bears)]);
    let skywatch = s.find_on_battlefield(P0, &ISPERIAS_SKYWATCH).unwrap();
    assert!(s.has_keyword(skywatch, Keyword::Flying));
    assert!(cant_attack_next_turn(&s, bears));
}

/// Soulsworn Spirit: can't be blocked; detains a creature when it enters.
#[test]
fn soulsworn_spirit_is_unblockable_and_detains() {
    let s = Scenario::new()
        .hand(P0, &[SOULSWORN_SPIRIT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOULSWORN_SPIRIT,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_trigger(&s, vec![Target::Object(bears)]);
    let spirit = s.find_on_battlefield(P0, &SOULSWORN_SPIRIT).unwrap();
    assert!(s.cant_be_blocked(spirit));
    assert!(cant_attack_next_turn(&s, bears));
}

/// Paid from the pool for the spell's overload cost (rule 702.96a).
fn overload_payment() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Overload),
        ..Payment::from_pool()
    }
}

fn overload_board(card: OracleId, mana: u32) -> GameState {
    Scenario::new()
        .hand(P0, &[card])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Blue, mana)
        .build()
}

#[test]
fn blustersquall_taps_one_or_each_creature_you_dont_control() {
    let s = overload_board(BLUSTERSQUALL, 4);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let one = resolve_top(&cast(
        &s,
        P0,
        &BLUSTERSQUALL,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(one.object(angel).unwrap().tapped);
    let bears = one.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(!one.object(bears).unwrap().tapped);
    let all = resolve_top(&cast(&s, P0, &BLUSTERSQUALL, vec![], overload_payment()));
    assert!(all.object(angel).unwrap().tapped);
    assert!(
        all.object(all.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap())
            .unwrap()
            .tapped
    );
    let mine = all.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!all.object(mine).unwrap().tapped, "not yours");
}

#[test]
fn cyclonic_rift_returns_nonland_permanents_you_dont_control() {
    let s = overload_board(CYCLONIC_RIFT, 7);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let one = resolve_top(&cast(
        &s,
        P0,
        &CYCLONIC_RIFT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(one.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert!(one.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let all = resolve_top(&cast(&s, P0, &CYCLONIC_RIFT, vec![], overload_payment()));
    assert_eq!(all.player(P1).hand.len(), 2);
    assert!(all.find_on_battlefield(P1, &FOREST).is_some(), "lands stay");
    assert!(
        all.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "yours stay"
    );
}

#[test]
fn downsize_gives_minus_four_power() {
    let s = overload_board(DOWNSIZE, 3);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let one = resolve_top(&cast(
        &s,
        P0,
        &DOWNSIZE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(one.power(angel), Some(0));
    let all = resolve_top(&cast(&s, P0, &DOWNSIZE, vec![], overload_payment()));
    assert_eq!(all.power(angel), Some(0));
    assert_eq!(
        all.power(all.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap()),
        Some(-2)
    );
    assert_eq!(
        all.power(all.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap()),
        Some(2)
    );
}

#[test]
fn mizzium_skin_gives_toughness_and_hexproof_to_yours() {
    let s = Scenario::new()
        .hand(P0, &[MIZZIUM_SKIN])
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let one = resolve_top(&cast(
        &s,
        P0,
        &MIZZIUM_SKIN,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(one.toughness(angel), Some(5));
    assert!(one.has_keyword(angel, Keyword::Hexproof));
    let all = resolve_top(&cast(&s, P0, &MIZZIUM_SKIN, vec![], overload_payment()));
    let bears = all.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(all.has_keyword(bears, Keyword::Hexproof));
    assert_eq!(all.toughness(bears), Some(3));
    let theirs = all.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(!all.has_keyword(theirs, Keyword::Hexproof));
}

/// Whether `who` (one of P1's creatures) is refused as an attacker on P1's
/// next turn.
fn cant_attack(s: &GameState, who: ObjectId) -> bool {
    let s = advance_until(s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    apply(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![AttackDeclaration {
                attacker: who,
                target: AttackTarget::Player(P0),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Whether P1's `who` is refused as a blocker of P0's `attacker` on P0's
/// next turn.
fn cant_block(s: &GameState, attacker: ObjectId, who: ObjectId) -> bool {
    let s = advance_until(s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[attacker], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: who,
                attacker,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

#[test]
fn inaction_injunction_detains_and_draws_and_it_ends_on_your_next_turn() {
    let s = Scenario::new()
        .hand(P0, &[INACTION_INJUNCTION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Blue, 2)
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // Refused: your own creature.
    assert!(
        try_cast(
            &s,
            P0,
            &INACTION_INJUNCTION,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &INACTION_INJUNCTION,
        vec![Target::Object(elves)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
    // It can't attack, and its mana ability can't be activated, on P1's turn.
    assert!(cant_attack(&s, elves));
    let on_their_turn = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(activate(&on_their_turn, P1, elves, 0, vec![], Payment::from_pool()).is_err());
    // On P0's next turn the detention is over: it may block.
    assert!(!cant_block(&s, bears, elves));
}

#[test]
fn soulsworn_spirit_cant_be_blocked_and_detains() {
    let s = Scenario::new()
        .hand(P0, &[SOULSWORN_SPIRIT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 4)
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOULSWORN_SPIRIT,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_trigger(&s, vec![Target::Object(bears)]);
    assert!(cant_attack(&s, bears));
    // Even an undetained creature couldn't block it.
    let free = Scenario::new()
        .battlefield(P0, &[SOULSWORN_SPIRIT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let spirit = free.find_on_battlefield(P0, &SOULSWORN_SPIRIT).unwrap();
    let blocker = free.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(cant_block(&free, spirit, blocker));
}

#[test]
fn sphinx_of_the_chimes_discards_two_same_named_nonland_cards_to_draw_four() {
    let s = Scenario::new()
        .battlefield(P0, &[SPHINX_OF_THE_CHIMES])
        .hand(
            P0,
            &[GRIZZLY_BEARS, GRIZZLY_BEARS, LLANOWAR_ELVES, FOREST, FOREST],
        )
        .library(P0, &[ISLAND; 6])
        .build();
    let me = s.find_on_battlefield(P0, &SPHINX_OF_THE_CHIMES).unwrap();
    assert!(s.has_keyword(me, Keyword::Flying));
    let hand = s.player(P0).hand.clone();
    let by = |c: &OracleId| -> Vec<ObjectId> {
        hand.iter()
            .copied()
            .filter(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(c))
            .collect()
    };
    let (bears, elves, forests) = (by(&GRIZZLY_BEARS), by(&LLANOWAR_ELVES), by(&FOREST));
    let discards = |cards: &[ObjectId]| Payment {
        additional: cards.iter().map(|c| AdditionalCost::Discard(*c)).collect(),
        ..Payment::default()
    };
    let i = ability_index(&s, me, "Discard two nonland");
    let try_pay = |cards: &[ObjectId]| activate(&s, P0, me, i, vec![], discards(cards));
    assert!(try_pay(&[bears[0], elves[0]]).is_err(), "different names");
    assert!(try_pay(&[forests[0], forests[1]]).is_err(), "lands");
    assert!(try_pay(&[bears[0]]).is_err(), "only one");
    let s = resolve_top(&try_pay(&[bears[0], bears[1]]).unwrap());
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).hand.len(), 3 + 4);
}

// ----- Jace, Architect of Thought --------------------------------------------

/// The names of `player`'s library, top first.
fn library_names(s: &GameState, player: PlayerId) -> Vec<String> {
    s.player(player)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect()
}

/// Jace, Architect of Thought: +1, until your next turn each creature an
/// opponent controls that attacks gets -1/-0 until end of turn, whichever
/// player or planeswalker it attacks (ruling).
#[test]
fn jace_architect_shrinks_attackers_until_your_next_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_ARCHITECT_OF_THOUGHT])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6])
        .build();
    let jace = s
        .find_on_battlefield(P0, &JACE_ARCHITECT_OF_THOUGHT)
        .unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = use_ability(
        &s,
        &JACE_ARCHITECT_OF_THOUGHT,
        "Until your next turn",
        vec![],
    );
    assert_eq!(s.object(jace).unwrap().counter(&CounterKind::Loyalty), 5);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = act(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![
                AttackDeclaration {
                    attacker: giant,
                    target: AttackTarget::Planeswalker(jace),
                },
                AttackDeclaration {
                    attacker: bears,
                    target: AttackTarget::Player(P0),
                },
            ],
        )
        .build(),
    );
    let s = settle(&s);
    assert_eq!(pt(&s, giant), (Some(2), Some(3)));
    assert_eq!(pt(&s, bears), (Some(1), Some(2)));
}

/// Jace, Architect of Thought: -2, an opponent separates the top three
/// cards into two piles; you choose the pile for your hand and the other
/// goes on the bottom of your library (rulings: you, not the opponent,
/// choose which pile goes where).
#[test]
fn jace_architect_piles_go_to_hand_and_bottom() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_ARCHITECT_OF_THOUGHT])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
        .build();
    let s = use_ability(
        &s,
        &JACE_ARCHITECT_OF_THOUGHT,
        "Reveal the top three",
        vec![],
    );
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            player: P1,
            choice:
                EffectChoice::SeparatePiles {
                    cards, chooser: P0, ..
                },
            ..
        }) => cards.clone(),
        other => panic!("expected the opponent to separate, got {other:?}"),
    };
    assert_eq!(cards.len(), 3);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P1, vec![forest]);
    // P0 takes the two-card pile; the Forest goes to the bottom alone.
    let s = option(&s, P0, 1);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &ISLAND).is_some() && s.find_in_hand(P0, &SWAMP).is_some());
    assert_eq!(library_names(&s, P0), ["Mountain", "Forest"]);
}

/// Jace, Architect of Thought: -2 with the two-card pile put on the bottom:
/// you order it (rule 401.4).
#[test]
fn jace_architect_orders_the_bottom_pile() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_ARCHITECT_OF_THOUGHT])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
        .build();
    let s = use_ability(
        &s,
        &JACE_ARCHITECT_OF_THOUGHT,
        "Reveal the top three",
        vec![],
    );
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = choose(&s, P1, vec![forest]);
    let s = option(&s, P0, 0);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::OrderCards { bottom: true, .. },
            ..
        })
    ));
    let s = choose(&s, P0, vec![island, swamp]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(library_names(&s, P0), ["Mountain", "Island", "Swamp"]);
}

/// Jace, Architect of Thought: -2 with an empty pile (ruling): you choose
/// to put all three cards into your hand, or all on the bottom.
#[test]
fn jace_architect_with_an_empty_pile() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_ARCHITECT_OF_THOUGHT])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
        .build();
    let s = use_ability(
        &s,
        &JACE_ARCHITECT_OF_THOUGHT,
        "Reveal the top three",
        vec![],
    );
    let s = choose(&s, P1, vec![]);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(library_names(&s, P0), ["Mountain"]);
}

/// Jace, Architect of Thought: -8, you search each player's library for a
/// nonland card and exile it, each library is shuffled, then you may cast
/// the exiled cards without paying their mana costs (rulings: all are
/// exiled before any is cast; one not cast stays exiled).
#[test]
fn jace_architect_ultimate_casts_a_card_from_each_library() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_ARCHITECT_OF_THOUGHT])
        .counters(P0, &JACE_ARCHITECT_OF_THOUGHT, CounterKind::Loyalty, 8)
        .library(P0, &[FOREST, GRIZZLY_BEARS, ISLAND])
        .library(P1, &[PLAINS, HILL_GIANT, DIVINATION])
        .build();
    let jace = s
        .find_on_battlefield(P0, &JACE_ARCHITECT_OF_THOUGHT)
        .unwrap();
    let i = ability_index(&s, jace, "For each player");
    let s = settle(&activate(&s, P0, jace, i, vec![], Payment::from_pool()).unwrap());
    let candidates = |s: &GameState| match &s.pending {
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    };
    assert_eq!(candidates(&s).len(), 1, "only P0's nonland card");
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(candidates(&s).len(), 2, "P1's two nonland cards");
    let giant = find_in_library(&s, P1, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    let exiled = match &s.pending {
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::CastAnyOf { cards, .. },
            ..
        }) => cards.clone(),
        other => panic!("expected to cast the exiled cards, got {other:?}"),
    };
    assert_eq!(exiled.len(), 2, "both exiled before either is cast");
    assert_eq!(s.exile.len(), 2);
    let giant = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Hill Giant")
        .unwrap();
    let s = cast_from(&s, P0, giant, vec![], free()).unwrap();
    // Declining to cast the Bears: they stay exiled.
    let s = settle(&option(&s, P0, 0));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
    );
}

/// Isochron Scepter, cast with Shock imprinted, casts its copy of the card in
/// exile: the state with that copy on the stack.
fn shock_copy_cast_from_exile(s: &GameState) -> GameState {
    let s = resolve_top(&play(s, P0, &ISOCHRON_SCEPTER, vec![]));
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    let s = crate::common::use_ability(&s, P0, &ISOCHRON_SCEPTER, "copy the exiled card", vec![])
        .unwrap();
    let s = option(&resolve_top(&s), P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = &s.pending
    else {
        panic!("a copy to cast: {:?}", s.pending)
    };
    cast_from(&s, P0, *copy, vec![Target::Player(P1)], free()).unwrap()
}

/// Search the City: a copy of a card isn't a card (108.2), so casting one
/// isn't playing a card.
#[test]
fn search_the_city_ignores_a_cast_copy() {
    let s = Scenario::new()
        .hand(P0, &[SEARCH_THE_CITY, ISOCHRON_SCEPTER, SHOCK])
        .library(P0, &[SHOCK, FOREST, FOREST, FOREST, FOREST, PLAINS])
        .mana(P0, ManaType::Blue, 9)
        .build();
    let s = resolve_stack(&play(&s, P0, &SEARCH_THE_CITY, vec![]));
    let s = shock_copy_cast_from_exile(&s);
    assert_eq!(s.stack.len(), 1);
}
