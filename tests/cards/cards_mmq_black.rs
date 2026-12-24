//! Behaviour tests for the black Mercadian Masques (MMQ) cards, against their oracle text and
//! rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Pays with `n` untapped lands of this name `p` controls.
fn mmq_lands(s: &GameState, p: PlayerId, land: &OracleId, n: usize) -> Payment {
    let lands: Vec<ObjectId> = s
        .find_all_on_battlefield(p, land)
        .into_iter()
        .filter(|id| !s.object(*id).unwrap().tapped)
        .take(n)
        .collect();
    assert_eq!(lands.len(), n);
    Payment::tap(&lands)
}

/// Insubordination: 2 damage at each of the enchanted creature's
/// controller's end steps, unless that creature attacked that turn.
#[test]
fn insubordination_punishes_a_creature_that_stayed_home() {
    let s = Scenario::new()
        .attached(P0, &INSUBORDINATION, P1, &GRIZZLY_BEARS)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // Not at P0's end step.
    let s = through_end_step(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(through_end_step(&s).player(P1).life, 18);
    let s = attack(&to_declare_attackers(&s), P1, &[bears], P0);
    let s = through_end_step(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 20));
}

/// Unnatural Hunger: its creature's controller may sacrifice another
/// creature, or is dealt damage equal to the enchanted creature's power.
#[test]
fn unnatural_hunger_eats_another_creature_or_bites() {
    let build = |theirs: &[OracleId]| {
        Scenario::new()
            .step(Step::End)
            .battlefield(P0, &[ORNITHOPTER])
            .battlefield(P1, theirs)
            .attached(P0, &UNNATURAL_HUNGER, P1, &HILL_GIANT)
            .unknown_library(P1, 5)
            .build()
    };
    let upkeep = |s: &GameState| {
        resolve_top(&advance_until(s, |s| {
            s.turn.step == Step::Upkeep && !s.stack.is_empty()
        }))
    };
    let s = upkeep(&build(&[HILL_GIANT, GRIZZLY_BEARS]));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::Sacrifice { candidates, .. },
            ..
        }) => assert_eq!((*player, candidates), (P1, &vec![bears])),
        other => panic!("{other:?}"),
    }
    let paid = choose(&s, P1, vec![bears]);
    assert_eq!(paid.player(P1).life, 20);
    assert!(paid.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let bitten = choose(&s, P1, vec![]);
    assert_eq!(bitten.player(P1).life, 17);
    assert!(bitten.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    // Nothing else to sacrifice.
    assert_eq!(upkeep(&build(&[HILL_GIANT])).player(P1).life, 17);
}

/// Unnatural Hunger: with the Aura gone in response, "another creature" and
/// "that creature's power" still look at the creature it enchanted.
#[test]
fn unnatural_hunger_destroyed_in_response() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, FOREST, FOREST])
        .attached(P0, &UNNATURAL_HUNGER, P1, &HILL_GIANT)
        .hand(P1, &[NATURALIZE])
        .unknown_library(P1, 5)
        .build();
    let hunger = s.find_on_battlefield(P0, &UNNATURAL_HUNGER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let pay = mmq_lands(&s, P1, &FOREST, 2);
    let s = cast(&s, P1, &NATURALIZE, vec![Target::Object(hunger)], pay);
    let s = resolve_top(&resolve_top(&s));
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice { choice: EffectChoice::Sacrifice { candidates, .. }, .. })
            if *candidates == vec![bears]
    ));
    assert_eq!(choose(&s, P1, vec![]).player(P1).life, 17);
}

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn on_all(s: &GameState, p: PlayerId, card: &OracleId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            s.objects
                .get(id)
                .is_some_and(|o| o.controller == p && o.card.oracle_id.as_ref() == Some(card))
        })
        .collect()
}

fn pool() -> Payment {
    Payment::from_pool()
}

fn run(
    s: &GameState,
    p: PlayerId,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, source, fragment);
    activate(s, p, source, i, targets, payment).map(|s| resolve_stack(&s))
}

fn discarding(card: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    }
}

/// The end of P1's turn 2: the next upkeep is P0's.
fn before_my_upkeep() -> Scenario {
    Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
}

/// Passes until P0's upkeep has a trigger on the stack or the draw step.
fn to_my_upkeep(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.active_player == P0
            && (s.turn.step == Step::Upkeep && (!s.stack.is_empty() || s.pending.is_some())
                || s.turn.step == Step::Draw)
    })
}

#[test]
fn intimidation_gives_your_creatures_fear_only() {
    let s = Scenario::new()
        .battlefield(P0, &[INTIMIDATION, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, DRUDGE_SKELETONS])
        .step(Step::DeclareAttackers)
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    let giant = on(&s, P1, &HILL_GIANT);
    let skeletons = on(&s, P1, &DRUDGE_SKELETONS);
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(skeletons, bears)]).is_ok());
}

#[test]
fn liability_makes_the_owner_lose_life_for_nontoken_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[LIABILITY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(bears)], pool());
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 19);
    // The instant went to the graveyard from the stack.
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn liability_ignores_tokens_dying() {
    let s = Scenario::new()
        .battlefield(P0, &[LIABILITY])
        .hand(P0, &[RAISE_THE_ALARM, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_stack(&cast(&s, P0, &RAISE_THE_ALARM, vec![], pool()));
    let token = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.objects[id].card.is_token)
        .unwrap();
    let s = cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(token)], pool());
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn maggot_therapy_has_flash_and_gives_plus_two_minus_two() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[MAGGOT_THERAPY])
        .active_player(P1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = on(&s, P0, &HILL_GIANT);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &MAGGOT_THERAPY, vec![Target::Object(giant)], pool());
    let s = resolve_stack(&s);
    assert_eq!(s.power(giant), Some(5));
    assert_eq!(s.toughness(giant), Some(1));
}

#[test]
fn misshapen_fiend_flies() {
    let s = Scenario::new()
        .battlefield(P0, &[MISSHAPEN_FIEND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let fiend = on(&s, P0, &MISSHAPEN_FIEND);
    let s = to_declare_blockers(&attack(&s, P0, &[fiend], P1));
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    assert!(try_declare_blocks(&s, P1, &[(bears, fiend)]).is_err());
}

#[test]
fn molting_harpy_is_kept_by_paying_two() {
    let s = before_my_upkeep()
        .battlefield(P0, &[MOLTING_HARPY, SWAMP, SWAMP])
        .build();
    let lands = on_all(&s, P0, &SWAMP);
    let s = to_my_upkeep(&s);
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(Payment::tap(&lands)));
    assert!(paid.find_on_battlefield(P0, &MOLTING_HARPY).is_some());
    let refused = pay(&s, P0, None);
    assert!(refused.find_on_battlefield(P0, &MOLTING_HARPY).is_none());
}

#[test]
fn nether_spirit_returns_when_it_is_the_only_creature_card() {
    let s = before_my_upkeep()
        .graveyard(P0, &[NETHER_SPIRIT, LIGHTNING_BOLT])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&to_my_upkeep(&s));
    let back = option(&s, P0, 1);
    assert!(back.find_on_battlefield(P0, &NETHER_SPIRIT).is_some());
    let stays = option(&s, P0, 0);
    assert!(stays.find_in_graveyard(P0, &NETHER_SPIRIT).is_some());
}

#[test]
fn nether_spirit_does_not_trigger_with_another_creature_card() {
    for other in [GRIZZLY_BEARS, NETHER_SPIRIT] {
        let s = before_my_upkeep()
            .graveyard(P0, &[NETHER_SPIRIT, other])
            .build();
        let s = to_my_upkeep(&s);
        assert_eq!(s.turn.step, Step::Draw);
        assert!(s.find_on_battlefield(P0, &NETHER_SPIRIT).is_none());
    }
}

#[test]
fn nether_spirit_stays_if_a_creature_card_joins_it() {
    let s = before_my_upkeep()
        .graveyard(P0, &[NETHER_SPIRIT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let s = to_my_upkeep(&s);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    let s = cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(bears)], pool());
    let s = resolve_stack(&s);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &NETHER_SPIRIT).is_some());
}

#[test]
fn notorious_assassin_destroys_a_nonblack_creature_past_regeneration() {
    let s = Scenario::new()
        .battlefield(P0, &[NOTORIOUS_ASSASSIN])
        .battlefield(P1, &[GRIZZLY_BEARS, DRUDGE_SKELETONS])
        .hand(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let assassin = on(&s, P0, &NOTORIOUS_ASSASSIN);
    let card = s.find_in_hand(P0, &SWAMP).unwrap();
    let skeletons = on(&s, P1, &DRUDGE_SKELETONS);
    assert!(
        run(
            &s,
            P0,
            assassin,
            "Destroy",
            vec![Target::Object(skeletons)],
            discarding(card)
        )
        .is_err()
    );
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let s = run(
        &s,
        P0,
        assassin,
        "Destroy",
        vec![Target::Object(bears)],
        discarding(card),
    )
    .unwrap();
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
}

#[test]
fn pretenders_claim_taps_the_defending_players_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SWAMP])
        .battlefield(P1, &[HILL_GIANT, FOREST, PLAINS])
        .hand(P0, &[PRETENDERS_CLAIM])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &PRETENDERS_CLAIM,
        vec![Target::Object(bears)],
        pool(),
    ));
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    let giant = on(&s, P1, &HILL_GIANT);
    let s = resolve_stack(&block(&s, P1, giant, bears));
    for land in [on(&s, P1, &FOREST), on(&s, P1, &PLAINS)] {
        assert!(s.objects[&land].tapped);
    }
    assert!(!s.objects[&on(&s, P0, &SWAMP)].tapped);
}

#[test]
fn putrefaction_makes_the_caster_of_a_green_or_white_spell_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[PUTREFACTION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[GIANT_GROWTH, SWAMP])
        .hand(P0, &[LIGHTNING_BOLT, RAISE_THE_ALARM, SWAMP])
        .mana(P1, ManaType::Green, 1)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    // White, cast by the enchantment's own controller.
    let white = cast(&s, P0, &RAISE_THE_ALARM, vec![], pool());
    let white = resolve_top(&white);
    let card = white.find_in_hand(P0, &SWAMP).unwrap();
    let white = choose(&white, P0, vec![card]);
    assert_eq!(white.player(P0).hand.len(), 1);
    assert_eq!(white.player(P1).hand.len(), 2);
    // Red doesn't trigger it.
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let red = cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(bears)], pool());
    assert_eq!(red.stack.len(), 1);
    // Green, cast by the opponent: they discard.
    let s = act(&s, GameAction::pass(P0));
    let green = cast(&s, P1, &GIANT_GROWTH, vec![Target::Object(bears)], pool());
    assert_eq!(green.stack.len(), 2);
    let green = resolve_top(&green);
    assert_eq!(green.player(P1).hand.len(), 0);
    assert_eq!(green.player(P0).hand.len(), 3);
}

#[test]
fn quagmire_lamprey_shrinks_each_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[QUAGMIRE_LAMPREY])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let lamprey = on(&s, P0, &QUAGMIRE_LAMPREY);
    let s = to_declare_blockers(&attack(&s, P0, &[lamprey], P1));
    let giant = on(&s, P1, &HILL_GIANT);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let s = try_declare_blocks(&s, P1, &[(giant, lamprey), (bears, lamprey)]).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(s.power(giant), Some(2));
    assert_eq!(s.power(bears), Some(1));
}

#[test]
fn rampart_crawler_cant_be_blocked_by_walls() {
    let s = Scenario::new()
        .battlefield(P0, &[RAMPART_CRAWLER])
        .battlefield(P1, &[WALL_OF_WOOD, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let crawler = on(&s, P0, &RAMPART_CRAWLER);
    let s = to_declare_blockers(&attack(&s, P0, &[crawler], P1));
    let wall = on(&s, P1, &WALL_OF_WOOD);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    assert!(try_declare_blocks(&s, P1, &[(wall, crawler)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears, crawler)]).is_ok());
}

fn for_life(
    card: &OracleId,
    s: &GameState,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    try_cast(
        s,
        P0,
        card,
        targets,
        Payment {
            alternative: Some(AlternativeCost::Printed),
            ..Payment::default()
        },
    )
}

#[test]
fn rouse_costs_two_life_with_a_swamp() {
    let base = |land: OracleId| {
        Scenario::new()
            .battlefield(P0, &[land, GRIZZLY_BEARS])
            .hand(P0, &[ROUSE])
            .build()
    };
    let s = base(SWAMP);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&for_life(&ROUSE, &s, vec![Target::Object(bears)]).unwrap());
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.toughness(bears), Some(2));
    let s = base(FOREST);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    assert!(for_life(&ROUSE, &s, vec![Target::Object(bears)]).is_err());
}

#[test]
fn snuff_out_costs_four_life_with_a_swamp_and_beats_regeneration() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP])
        .battlefield(P1, &[GRIZZLY_BEARS, DRUDGE_SKELETONS])
        .hand(P0, &[SNUFF_OUT])
        .build();
    let skeletons = on(&s, P1, &DRUDGE_SKELETONS);
    assert!(for_life(&SNUFF_OUT, &s, vec![Target::Object(skeletons)]).is_err());
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_stack(&for_life(&SNUFF_OUT, &s, vec![Target::Object(bears)]).unwrap());
    assert_eq!(s.player(P0).life, 16);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

#[test]
fn scandalmonger_is_activated_by_any_player_as_a_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[SCANDALMONGER])
        .hand(P0, &[SWAMP])
        .hand(P1, &[FOREST])
        .active_player(P1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let boar = on(&s, P0, &SCANDALMONGER);
    // The opponent, in their main phase, activates their controller's Boar.
    let used = run(
        &s,
        P1,
        boar,
        "Target player",
        vec![Target::Player(P0)],
        pool(),
    )
    .unwrap();
    assert!(used.find_in_graveyard(P0, &SWAMP).is_some());
    // Its controller can't on that turn.
    let s = act(&s, GameAction::pass(P1));
    assert!(
        run(
            &s,
            P0,
            boar,
            "Target player",
            vec![Target::Player(P1)],
            pool()
        )
        .is_err()
    );
}

#[test]
fn silent_assassin_destroys_a_blocker_at_end_of_combat() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SILENT_ASSASSIN, GRIZZLY_BEARS, SWAMP, SWAMP, SWAMP, SWAMP],
        )
        .battlefield(P1, &[HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let assassin = on(&s, P0, &SILENT_ASSASSIN);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let lands = on_all(&s, P0, &SWAMP);
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    let giant = on(&s, P1, &HILL_GIANT);
    let s = block(&s, P1, giant, bears);
    let i = ability_index(&s, assassin, "Destroy");
    // An attacking creature isn't a blocking one.
    assert!(
        activate(
            &s,
            P0,
            assassin,
            i,
            vec![Target::Object(bears)],
            Payment::tap(&lands)
        )
        .is_err()
    );
    let s = activate(
        &s,
        P0,
        assassin,
        i,
        vec![Target::Object(giant)],
        Payment::tap(&lands),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

#[test]
fn skulking_fugitive_is_sacrificed_when_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[SKULKING_FUGITIVE])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let fugitive = on(&s, P0, &SKULKING_FUGITIVE);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(fugitive)],
        pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &SKULKING_FUGITIVE).is_some());
}

#[test]
fn soul_channeling_regenerates_the_enchanted_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SOUL_CHANNELING, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SOUL_CHANNELING,
        vec![Target::Object(bears)],
        pool(),
    ));
    let aura = on(&s, P0, &SOUL_CHANNELING);
    let s = run(&s, P0, aura, "Regenerate", vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).life, 18);
    let s = cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(bears)], pool());
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.objects[&bears].tapped);
}

#[test]
fn specters_wail_discards_one_card_at_random() {
    let s = Scenario::new()
        .hand(P0, &[SPECTERS_WAIL])
        .hand(P1, &[SWAMP, FOREST, PLAINS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = cast(&s, P0, &SPECTERS_WAIL, vec![Target::Player(P1)], pool());
    let s = resolve_stack(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).hand.len(), 2);
}

#[test]
fn strongarm_thug_may_return_a_mercenary_card() {
    let s = Scenario::new()
        .hand(P0, &[STRONGARM_THUG])
        .graveyard(P0, &[RAMPART_CRAWLER, MOLTING_HARPY, GRIZZLY_BEARS])
        .graveyard(P1, &[MISSHAPEN_FIEND])
        .mana(P0, ManaType::Black, 3)
        .build();
    let crawler = s.find_in_graveyard(P0, &RAMPART_CRAWLER).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_in_graveyard(P1, &MISSHAPEN_FIEND).unwrap();
    let s = resolve_top(&cast(&s, P0, &STRONGARM_THUG, vec![], pool()));
    for wrong in [bears, theirs] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(wrong)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = choose_targets(&s, P0, vec![Target::Object(crawler)]);
    let s = resolve_top(&s);
    let yes = option(&s, P0, 1);
    assert!(yes.find_in_hand(P0, &RAMPART_CRAWLER).is_some());
    let no = option(&s, P0, 0);
    assert!(no.find_in_graveyard(P0, &RAMPART_CRAWLER).is_some());
}

#[test]
fn thrashing_wumpus_damages_each_creature_and_player() {
    let s = Scenario::new()
        .battlefield(P0, &[THRASHING_WUMPUS])
        .battlefield(P1, &[GRIZZLY_BEARS, DRUDGE_SKELETONS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let wumpus = on(&s, P0, &THRASHING_WUMPUS);
    let s = run(&s, P0, wumpus, "1 damage", vec![], pool()).unwrap();
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_on_battlefield(P1, &DRUDGE_SKELETONS).is_none());
    let s = run(&s, P0, wumpus, "1 damage", vec![], pool()).unwrap();
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &THRASHING_WUMPUS).is_some());
}

#[test]
fn unmask_takes_a_nonland_card_you_choose() {
    let s = Scenario::new()
        .hand(P0, &[UNMASK, DRUDGE_SKELETONS, GRIZZLY_BEARS])
        .hand(P1, &[SWAMP, LIGHTNING_BOLT, HILL_GIANT])
        .build();
    let black = s.find_in_hand(P0, &DRUDGE_SKELETONS).unwrap();
    let green = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let exile = |card| Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: vec![AdditionalCost::Exile(card)],
        ..Payment::default()
    };
    let at_them = vec![Target::Player(P1)];
    assert!(try_cast(&s, P0, &UNMASK, at_them.clone(), exile(green)).is_err());
    let s = resolve_stack(&cast(&s, P0, &UNMASK, at_them, exile(black)));
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let land = s.find_in_hand(P1, &SWAMP).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![land]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &SWAMP).is_some());
}

#[test]
fn wall_of_distortion_makes_a_player_discard_as_a_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[WALL_OF_DISTORTION])
        .hand(P1, &[SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let wall = on(&s, P0, &WALL_OF_DISTORTION);
    let done = run(&s, P0, wall, "discards", vec![Target::Player(P1)], pool()).unwrap();
    assert!(done.find_in_graveyard(P1, &SWAMP).is_some());
    let theirs = Scenario::new()
        .battlefield(P0, &[WALL_OF_DISTORTION])
        .active_player(P1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let theirs = act(&theirs, GameAction::pass(P1));
    let wall = on(&theirs, P0, &WALL_OF_DISTORTION);
    assert!(
        run(
            &theirs,
            P0,
            wall,
            "discards",
            vec![Target::Player(P1)],
            pool()
        )
        .is_err()
    );
}

#[test]
fn silent_assassin_used_at_end_of_combat_waits_for_the_next_one() {
    let s = Scenario::new()
        .battlefield(P0, &[SILENT_ASSASSIN, GRIZZLY_BEARS])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .step(Step::DeclareAttackers)
        .build();
    let assassin = on(&s, P0, &SILENT_ASSASSIN);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let lands = on_all(&s, P0, &SWAMP);
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    let giant = on(&s, P1, &HILL_GIANT);
    let s = block(&s, P1, giant, bears);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let i = ability_index(&s, assassin, "Destroy");
    let s = activate(
        &s,
        P0,
        assassin,
        i,
        vec![Target::Object(giant)],
        Payment::tap(&lands),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    // The next end of combat step is on the opponent's turn.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PostcombatMain
    });
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

#[test]
fn unmask_can_target_its_caster() {
    let s = Scenario::new()
        .hand(P0, &[UNMASK, SWAMP, LIGHTNING_BOLT, HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_stack(&cast(&s, P0, &UNMASK, vec![Target::Player(P0)], pool()));
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

fn held(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_in_hand(p, card)
        .unwrap_or_else(|| panic!("{card} not in {p}'s hand"))
}

fn buried(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_in_graveyard(p, card)
        .unwrap_or_else(|| panic!("{card} not in {p}'s graveyard"))
}

fn paying(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        additional,
        ..Payment::from_pool()
    }
}

fn alternative(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        ..paying(additional)
    }
}

fn use_ability(
    s: &GameState,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, source, fragment);
    activate(s, P0, source, i, targets, payment)
}

/// P0 attacks with `card` and P1's Grizzly Bears blocks it.
fn blocked(card: OracleId, scenario: Scenario) -> (GameState, ObjectId) {
    let s = scenario
        .battlefield(P0, std::slice::from_ref(&card))
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let attacker = on(&s, P0, &card);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P0, &[attacker], P1);
    let s = to_declare_blockers(&s);
    (block(&s, P1, bears, attacker), attacker)
}

#[test]
fn alley_grifters_make_the_defending_player_discard_when_blocked() {
    let (s, _) = blocked(ALLEY_GRIFTERS, Scenario::new().hand(P1, &[FOREST, ISLAND]));
    let s = resolve_top(&s);
    let forest = held(&s, P1, &FOREST);
    let s = choose(&s, P1, vec![forest]);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert!(s.find_in_hand(P1, &ISLAND).is_some());
}

#[test]
fn black_market_counts_every_death_and_pays_out_in_the_first_main_phase() {
    let s = Scenario::new()
        .battlefield(P0, &[BLACK_MARKET, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FORCED_MARCH])
        .mana(P0, ManaType::Black, 5)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let market = on(&s, P0, &BLACK_MARKET);
    let march = held(&s, P0, &FORCED_MARCH);
    let s = apply(
        &s,
        GameAction::cast(P0, march)
            .x(2)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_stack(&s);
    assert_eq!(
        s.object(market)
            .unwrap()
            .counter(&CounterKind::Named("charge".into())),
        2
    );
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

#[test]
fn bog_smugglers_cant_be_blocked_by_a_swamp_controller() {
    for (land, allowed) in [(SWAMP, false), (FOREST, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[BOG_SMUGGLERS])
            .battlefield(P1, &[GRIZZLY_BEARS, land])
            .build();
        let smugglers = on(&s, P0, &BOG_SMUGGLERS);
        let bears = on(&s, P1, &GRIZZLY_BEARS);
        let s = attack(&to_declare_attackers(&s), P0, &[smugglers], P1);
        let s = to_declare_blockers(&s);
        assert_eq!(
            try_declare_blocks(&s, P1, &[(bears, smugglers)]).is_ok(),
            allowed
        );
    }
}

#[test]
fn bog_witch_trades_a_card_for_three_black_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[BOG_WITCH])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let witch = on(&s, P0, &BOG_WITCH);
    let i = s
        .abilities_of(witch)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    assert!(activate(&s, P0, witch, i, vec![], Payment::from_pool()).is_err());
    let card = held(&s, P0, &FOREST);
    let s = activate(
        &s,
        P0,
        witch,
        i,
        vec![],
        paying(vec![AdditionalCost::Discard(card)]),
    )
    .unwrap();
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).mana_pool.total(), 3);
}

#[test]
fn cackling_witch_pumps_power_by_x() {
    let s = Scenario::new()
        .battlefield(P0, &[CACKLING_WITCH, GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let witch = on(&s, P0, &CACKLING_WITCH);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let card = held(&s, P0, &FOREST);
    let i = ability_index(&s, witch, "gets +X/+0");
    let s = activate_x(
        &s,
        P0,
        witch,
        i,
        vec![Target::Object(bears)],
        paying(vec![AdditionalCost::Discard(card)]),
        3,
    )
    .unwrap();
    let s = resolve_top(&s);
    let c = s.characteristics(bears).unwrap();
    assert_eq!((c.power, c.toughness), (Some(5), Some(2)));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Activates the search of `searcher` with `library` and `mana` in the pool.
fn search(searcher: OracleId, mana: u32, library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&searcher))
        .library(P0, library)
        .mana(P0, ManaType::Black, mana)
        .build();
    let source = on(&s, P0, &searcher);
    resolve_top(
        &use_ability(
            &s,
            source,
            "Search your library",
            vec![],
            Payment::from_pool(),
        )
        .unwrap(),
    )
}

/// The search finds `good` and not `bad`, which is over the limit.
fn finds(searcher: OracleId, mana: u32, good: OracleId, bad: OracleId) {
    let s = search(searcher, mana, &[good.clone(), bad.clone()]);
    let too_big = find_in_library(&s, P0, &bad).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![too_big]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let card = find_in_library(&s, P0, &good).unwrap();
    let s = choose(&s, P0, vec![card]);
    assert!(s.find_on_battlefield(P0, &good).is_some());
}

#[test]
fn cateran_persuader_finds_mana_value_one() {
    finds(CATERAN_PERSUADER, 1, HIRED_CLAW, CATERAN_PERSUADER);
}

#[test]
fn cateran_brute_finds_mana_value_two() {
    finds(CATERAN_BRUTE, 2, CATERAN_PERSUADER, CATERAN_BRUTE);
}

#[test]
fn cateran_kidnappers_find_mana_value_three() {
    finds(CATERAN_KIDNAPPERS, 3, CATERAN_BRUTE, CATERAN_KIDNAPPERS);
}

#[test]
fn cateran_enforcer_finds_mana_value_four() {
    finds(CATERAN_ENFORCER, 4, CATERAN_KIDNAPPERS, CATERAN_ENFORCER);
}

#[test]
fn cateran_slaver_finds_mana_value_five() {
    finds(CATERAN_SLAVER, 5, CATERAN_ENFORCER, CATERAN_SLAVER);
}

#[test]
fn cateran_overlord_finds_mana_value_six() {
    finds(CATERAN_OVERLORD, 6, CATERAN_SLAVER, CATERAN_OVERLORD);
}

#[test]
fn cateran_overlord_sacrifices_a_creature_to_regenerate() {
    let s = Scenario::new()
        .battlefield(P0, &[CATERAN_OVERLORD, GRIZZLY_BEARS])
        .battlefield(P0, &[SWAMP])
        .hand(P0, &[FORCED_MARCH])
        .mana(P0, ManaType::Black, 10)
        .build();
    let overlord = on(&s, P0, &CATERAN_OVERLORD);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = use_ability(
        &s,
        overlord,
        "Regenerate",
        vec![],
        paying(vec![AdditionalCost::Sacrifice(bears)]),
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&s);
    let march = held(&s, P0, &FORCED_MARCH);
    let s = apply(
        &s,
        GameAction::cast(P0, march)
            .x(7)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &CATERAN_OVERLORD).is_some());
}

#[test]
fn cateran_summons_puts_any_mercenary_card_into_hand() {
    let s = Scenario::new()
        .hand(P0, &[CATERAN_SUMMONS])
        .library(P0, &[CATERAN_OVERLORD, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CATERAN_SUMMONS,
        vec![],
        Payment::from_pool(),
    ));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let overlord = find_in_library(&s, P0, &CATERAN_OVERLORD).unwrap();
    let s = choose(&s, P0, vec![overlord]);
    assert!(s.find_in_hand(P0, &CATERAN_OVERLORD).is_some());
}

#[test]
fn corrupt_official_makes_the_defender_discard_at_random_when_blocked() {
    let (s, _) = blocked(CORRUPT_OFFICIAL, Scenario::new().hand(P1, &[FOREST]));
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
}

#[test]
fn corrupt_official_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[CORRUPT_OFFICIAL])
        .hand(P0, &[FORCED_MARCH])
        .mana(P0, ManaType::Black, 11)
        .build();
    let official = on(&s, P0, &CORRUPT_OFFICIAL);
    let s = resolve_top(
        &use_ability(&s, official, "Regenerate", vec![], Payment::from_pool()).unwrap(),
    );
    let march = held(&s, P0, &FORCED_MARCH);
    let s = apply(
        &s,
        GameAction::cast(P0, march)
            .x(5)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &CORRUPT_OFFICIAL).is_some());
}

#[test]
fn deepwood_legate_is_free_with_their_forest_and_your_swamp() {
    for (mine, theirs, free) in [
        (SWAMP, FOREST, true),
        (FOREST, FOREST, false),
        (SWAMP, SWAMP, false),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&mine))
            .battlefield(P1, std::slice::from_ref(&theirs))
            .hand(P0, &[DEEPWOOD_LEGATE])
            .build();
        let r = try_cast(&s, P0, &DEEPWOOD_LEGATE, vec![], alternative(vec![]));
        assert_eq!(r.is_ok(), free);
    }
}

#[test]
fn deepwood_legate_pumps_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[DEEPWOOD_LEGATE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let legate = on(&s, P0, &DEEPWOOD_LEGATE);
    let go = |s: &GameState| {
        resolve_top(&use_ability(s, legate, "+1/+1", vec![], Payment::from_pool()).unwrap())
    };
    let s = go(&go(&s));
    let c = s.characteristics(legate).unwrap();
    assert_eq!((c.power, c.toughness), (Some(3), Some(3)));
}

#[test]
fn delraich_takes_three_black_creatures_instead_of_mana() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BOG_SMUGGLERS, BOG_WITCH, CACKLING_WITCH, GRIZZLY_BEARS],
        )
        .hand(P0, &[DELRAICH])
        .build();
    let smugglers = on(&s, P0, &BOG_SMUGGLERS);
    let witch = on(&s, P0, &BOG_WITCH);
    let cackler = on(&s, P0, &CACKLING_WITCH);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let give =
        |ids: &[ObjectId]| alternative(ids.iter().map(|i| AdditionalCost::Sacrifice(*i)).collect());
    assert!(try_cast(&s, P0, &DELRAICH, vec![], give(&[smugglers, witch])).is_err());
    assert!(try_cast(&s, P0, &DELRAICH, vec![], give(&[smugglers, witch, bears])).is_err());
    let s = cast(
        &s,
        P0,
        &DELRAICH,
        vec![],
        give(&[smugglers, witch, cackler]),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &DELRAICH).is_some());
}

/// P0 casts Enslaved Horror and lets its trigger resolve.
fn horror() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[ENSLAVED_HORROR])
        .graveyard(P0, &[HILL_GIANT])
        .graveyard(P1, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = cast(&s, P0, &ENSLAVED_HORROR, vec![], Payment::from_pool());
    resolve_top(&resolve_top(&s))
}

#[test]
fn enslaved_horror_lets_the_opponent_return_a_creature() {
    let s = horror();
    let bears = buried(&s, P1, &GRIZZLY_BEARS);
    let s = choose(&s, P1, vec![bears]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

#[test]
fn enslaved_horror_return_is_optional() {
    let s = horror();
    let s = choose(&s, P1, vec![]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

fn extortion(target: PlayerId) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[EXTORTION, SWAMP])
        .hand(P1, &[FOREST, ISLAND, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &EXTORTION,
        vec![Target::Player(target)],
        Payment::from_pool(),
    );
    resolve_top(&s)
}

#[test]
fn extortion_discards_up_to_two_chosen_cards() {
    let s = extortion(P1);
    let cards: Vec<ObjectId> = [FOREST, GRIZZLY_BEARS, ISLAND]
        .iter()
        .map(|c| held(&s, P1, c))
        .collect();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: cards.clone()
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let done = choose(&s, P0, cards[..2].to_vec());
    assert!(done.find_in_graveyard(P1, &FOREST).is_some());
    assert!(done.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(done.find_in_hand(P1, &ISLAND).is_some());
    let none = choose(&s, P0, vec![]);
    assert_eq!(none.player(P1).hand.len(), 3);
}

#[test]
fn extortion_may_target_yourself() {
    let s = extortion(P0);
    let s = if s.pending.is_some() {
        let swamp = held(&s, P0, &SWAMP);
        choose(&s, P0, vec![swamp])
    } else {
        s
    };
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
}

#[test]
fn forced_march_destroys_creatures_up_to_x() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, SWAMP])
        .hand(P0, &[FORCED_MARCH])
        .mana(P0, ManaType::Black, 6)
        .build();
    let march = held(&s, P0, &FORCED_MARCH);
    let s = apply(
        &s,
        GameAction::cast(P0, march)
            .x(3)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &SWAMP).is_some());
}

#[test]
fn ghouls_feast_counts_your_creature_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[HILL_GIANT, GRIZZLY_BEARS, FOREST])
        .graveyard(P1, &[HILL_GIANT])
        .hand(P0, &[GHOULS_FEAST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &GHOULS_FEAST,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let c = resolve_top(&s).characteristics(bears).unwrap();
    assert_eq!((c.power, c.toughness), (Some(4), Some(2)));
}

#[test]
fn haunted_crossroads_puts_your_creature_card_on_top() {
    let s = Scenario::new()
        .battlefield(P0, &[HAUNTED_CROSSROADS])
        .library(P0, &[FOREST])
        .graveyard(P0, &[GRIZZLY_BEARS, SWAMP])
        .graveyard(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let crossroads = on(&s, P0, &HAUNTED_CROSSROADS);
    let go = |card: ObjectId| {
        use_ability(
            &s,
            crossroads,
            "on top of your library",
            vec![Target::Object(card)],
            Payment::from_pool(),
        )
    };
    assert!(go(buried(&s, P0, &SWAMP)).is_err());
    assert!(go(buried(&s, P1, &HILL_GIANT)).is_err());
    let done = resolve_top(&go(buried(&s, P0, &GRIZZLY_BEARS)).unwrap());
    let top = done.player(P0).library.first().copied();
    assert_eq!(top, find_in_library(&done, P0, &GRIZZLY_BEARS));
}

#[test]
fn instigator_forces_the_target_players_creatures_to_attack() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[INSTIGATOR, HILL_GIANT])
        .hand(P0, &[FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[RAGING_GOBLIN])
        .mana(P0, ManaType::Black, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let instigator = on(&s, P0, &INSTIGATOR);
    let card = held(&s, P0, &FOREST);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(
        &use_ability(
            &s,
            instigator,
            "attack this turn",
            vec![Target::Player(P1)],
            paying(vec![AdditionalCost::Discard(card)]),
        )
        .unwrap(),
    );
    // Rule 611.2c: it covers a creature that arrives afterwards too.
    let s = resolve_top(&cast(&s, P1, &RAGING_GOBLIN, vec![], Payment::from_pool()));
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let goblin = on(&s, P1, &RAGING_GOBLIN);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[bears, goblin], P0).is_ok());
}

#[test]
fn alley_grifters_trigger_once_however_many_creatures_block() {
    let s = Scenario::new()
        .battlefield(P0, &[ALLEY_GRIFTERS])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .hand(P1, &[FOREST, ISLAND])
        .build();
    let grifters = on(&s, P0, &ALLEY_GRIFTERS);
    let bears = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P0, &[grifters], P1);
    let s = to_declare_blockers(&s);
    let s = try_declare_blocks(&s, P1, &[(bears[0], grifters), (bears[1], grifters)]).unwrap();
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn cateran_search_may_fail_to_find() {
    let s = search(CATERAN_BRUTE, 2, &[CATERAN_PERSUADER]);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &CATERAN_PERSUADER).is_none());
    assert!(find_in_library(&s, P0, &CATERAN_PERSUADER).is_some());
}

/// Black Market destroyed with its mana ability on the stack: the counters it
/// last had are counted (rule 608.2h).
#[test]
fn black_market_destroyed_in_response_still_pays_out() {
    let s = before_my_upkeep()
        .battlefield(P0, &[BLACK_MARKET, FOREST, FOREST])
        .counters(P0, &BLACK_MARKET, CounterKind::Named("charge".into()), 3)
        .hand(P0, &[NATURALIZE])
        .build();
    let forests = on_all(&s, P0, &FOREST);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let market = on(&s, P0, &BLACK_MARKET);
    assert_eq!(
        s.object(market)
            .unwrap()
            .counter(&CounterKind::Named("charge".into())),
        3
    );
    let s = cast(
        &s,
        P0,
        &NATURALIZE,
        vec![Target::Object(market)],
        Payment::tap(&forests),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BLACK_MARKET).is_none());
    assert_eq!(resolve_top(&s).player(P0).mana_pool.total(), 3);
}

/// Insubordination: a creature that died in response is judged as it last
/// existed: 2 damage only if it hadn't attacked (rule 608.2h).
#[test]
fn insubordination_judges_a_creature_that_died_in_response() {
    for attacks in [true, false] {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .attached(P0, &INSUBORDINATION, P1, &GRIZZLY_BEARS)
            .battlefield(P1, &[GRIZZLY_BEARS, MOUNTAIN])
            .hand(P1, &[LIGHTNING_BOLT])
            .build();
        let bears = on(&s, P1, &GRIZZLY_BEARS);
        let mountain = on(&s, P1, &MOUNTAIN);
        let attackers = if attacks { vec![bears] } else { vec![] };
        let s = attack(&s, P1, &attackers, P0);
        let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::tap(&[mountain]),
        );
        let s = resolve_stack(&s);
        assert!(s.find_on_battlefield(P0, &INSUBORDINATION).is_none());
        assert_eq!(s.player(P1).life, if attacks { 20 } else { 18 });
    }
}

/// Nether Spirit exiled in response while another creature card becomes the
/// only one: the exiled card is a new object and isn't returned (rule 400.7).
#[test]
fn nether_spirit_exiled_in_response_stays_exiled() {
    let s = before_my_upkeep()
        .graveyard(P0, &[NETHER_SPIRIT])
        .battlefield(P0, &[GRIZZLY_BEARS, MOUNTAIN, SWAMP])
        .hand(P0, &[LIGHTNING_BOLT, CREMATE])
        .build();
    let s = to_my_upkeep(&s);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let mountain = on(&s, P0, &MOUNTAIN);
    let swamp = on(&s, P0, &SWAMP);
    let spirit = buried(&s, P0, &NETHER_SPIRIT);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::tap(&[mountain]),
    );
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &CREMATE,
        vec![Target::Object(spirit)],
        Payment::tap(&[swamp]),
    );
    let s = resolve_top(&resolve_top(&s));
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &NETHER_SPIRIT).is_none());
}

/// Silent Assassin: a blocking creature stays one once the attacker it
/// blocked has left combat (rule 509.1g).
#[test]
fn silent_assassin_targets_a_blocker_whose_attacker_left_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SILENT_ASSASSIN, DRUDGE_SKELETONS, MOUNTAIN])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let skeletons = on(&s, P0, &DRUDGE_SKELETONS);
    let assassin = on(&s, P0, &SILENT_ASSASSIN);
    let mountain = on(&s, P0, &MOUNTAIN);
    let giant = on(&s, P1, &HILL_GIANT);
    let swamps = on_all(&s, P0, &SWAMP);
    let s = to_declare_blockers(&attack(&s, P0, &[skeletons], P1));
    let s = block(&s, P1, giant, skeletons);
    let s = use_ability(
        &s,
        skeletons,
        "Regenerate",
        vec![],
        Payment::tap(&swamps[..1]),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(skeletons)],
        Payment::tap(&[mountain]),
    );
    let s = resolve_top(&s);
    assert!(!s.object(skeletons).unwrap().is_attacking());
    let s = use_ability(
        &s,
        assassin,
        "blocking creature",
        vec![Target::Object(giant)],
        Payment::tap(&swamps[1..]),
    )
    .unwrap();
    let s = advance_until(&resolve_top(&s), |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    assert!(
        resolve_top(&s)
            .find_on_battlefield(P1, &HILL_GIANT)
            .is_none()
    );
}
