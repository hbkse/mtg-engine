//! Behaviour tests for the blue Mercadian Masques (MMQ) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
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

fn pool() -> Payment {
    Payment::from_pool()
}

fn discarding(card: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    }
}

#[test]
fn aerial_caravan_exiles_a_card_that_may_be_played_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[AERIAL_CARAVAN])
        .library(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let caravan = on(&s, P0, &AERIAL_CARAVAN);
    let s = run(&s, P0, caravan, "Exile the top", vec![], pool()).unwrap();
    let card = exiled(&s, &GRIZZLY_BEARS);
    let s = cast_from(&s, P0, card, vec![], pool()).unwrap();
    assert!(
        resolve_stack(&s)
            .find_on_battlefield(P0, &GRIZZLY_BEARS)
            .is_some()
    );
}

#[test]
fn balloon_peddler_gives_flying_until_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BALLOON_PEDDLER, GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let peddler = on(&s, P0, &BALLOON_PEDDLER);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &FOREST).unwrap();
    let s = run(
        &s,
        P0,
        peddler,
        "flying",
        vec![Target::Object(bears)],
        discarding(card),
    )
    .unwrap();
    assert!(s.has_keyword(bears, Keyword::Flying));
}

#[test]
fn blockade_runner_cant_be_blocked_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOCKADE_RUNNER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let runner = on(&s, P0, &BLOCKADE_RUNNER);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let s = run(&s, P0, runner, "can't be blocked", vec![], pool()).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[runner], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(bears, runner)]).is_err());
}

#[test]
fn buoyancy_flashes_in_and_grants_flying() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BUOYANCY])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &BUOYANCY, vec![Target::Object(bears)], pool());
    let s = resolve_stack(&s);
    assert!(s.has_keyword(bears, Keyword::Flying));
}

#[test]
fn chambered_nautilus_may_draw_when_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CHAMBERED_NAUTILUS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .build();
    let nautilus = on(&s, P0, &CHAMBERED_NAUTILUS);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[nautilus], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, bears, nautilus);
    let s = resolve_top(&s);
    assert_eq!(option(&s, P0, 1).player(P0).hand.len(), 1);
    assert_eq!(option(&s, P0, 0).player(P0).hand.len(), 0);
}

#[test]
fn customs_depot_pays_one_to_loot_on_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[CUSTOMS_DEPOT])
        .hand(P0, &[GRIZZLY_BEARS, FOREST])
        .library(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], pool());
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).hand.len(), 1);
    let paid = pay(&s, P0, Some(pool()));
    let forest = paid.find_in_hand(P0, &FOREST).unwrap();
    let paid = choose(&paid, P0, vec![forest]);
    assert!(paid.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(paid.find_in_hand(P0, &FOREST).is_none());
}

#[test]
fn darting_merfolk_returns_to_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[DARTING_MERFOLK])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let merfolk = on(&s, P0, &DARTING_MERFOLK);
    let s = run(&s, P0, merfolk, "Return", vec![], pool()).unwrap();
    assert!(s.find_in_hand(P0, &DARTING_MERFOLK).is_some());
}

#[test]
fn diplomatic_escort_counters_only_what_targets_a_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DIPLOMATIC_ESCORT, GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .hand(P1, &[SHOCK, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Red, 2)
        .build();
    let escort = on(&s, P0, &DIPLOMATIC_ESCORT);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &FOREST).unwrap();
    let at_player = cast(&s, P1, &SHOCK, vec![Target::Player(P0)], pool());
    let at_player = act(&at_player, GameAction::pass(P1));
    let spell = spell_at(&at_player, 0);
    assert!(
        run(
            &at_player,
            P0,
            escort,
            "Counter",
            vec![Target::Object(spell)],
            discarding(card)
        )
        .is_err()
    );
    let at_bears = cast(&s, P1, &SHOCK, vec![Target::Object(bears)], pool());
    let at_bears = act(&at_bears, GameAction::pass(P1));
    let spell = spell_at(&at_bears, 0);
    let s = run(
        &at_bears,
        P0,
        escort,
        "Counter",
        vec![Target::Object(spell)],
        discarding(card),
    )
    .unwrap();
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn diplomatic_immunity_gives_shroud_to_both() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[DIPLOMATIC_IMMUNITY, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &DIPLOMATIC_IMMUNITY,
        vec![Target::Object(bears)],
        pool(),
    );
    let s = resolve_stack(&s);
    let aura = on(&s, P0, &DIPLOMATIC_IMMUNITY);
    assert!(s.has_keyword(aura, Keyword::Shroud));
    assert!(try_cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(bears)], pool()).is_err());
}

#[test]
fn drake_hatchling_pumps_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAKE_HATCHLING])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let drake = on(&s, P0, &DRAKE_HATCHLING);
    let s = run(&s, P0, drake, "+1/+0", vec![], pool()).unwrap();
    assert_eq!(s.characteristics(drake).unwrap().power, Some(2));
    assert!(run(&s, P0, drake, "+1/+0", vec![], pool()).is_err());
}

#[test]
fn embargo_stops_untapping_and_drains_its_controller() {
    let s = Scenario::new()
        .step(Step::End)
        .active_player(P1)
        .battlefield(P0, &[EMBARGO])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS, FOREST])
        .unknown_library(P0, 3)
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let forest = on(&s, P0, &FOREST);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Draw
    });
    assert!(s.object(bears).unwrap().tapped);
    assert!(!s.object(forest).unwrap().tapped);
    assert_eq!(s.players[0].life, 18);
}

fn controller(s: &GameState, id: ObjectId) -> PlayerId {
    s.object(id).unwrap().controller
}

/// Charisma: combat damage to a blocker takes it, for good past the turn,
/// until the Aura leaves.
#[test]
fn charisma_takes_what_the_enchanted_creature_damages() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, PLAINS, PLAINS])
        .attached(P0, &CHARISMA, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[WALL_OF_AIR])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[DISENCHANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let (bears, wall) = (on(&s, P0, &GRIZZLY_BEARS), on(&s, P1, &WALL_OF_AIR));
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    let s = block(&s, P1, wall, bears);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(controller(&s, wall), P1, "the ability is on the stack");
    // Only its own trigger: the Wall dealing damage to the Bears takes
    // nothing.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(controller(&s, wall), P0);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert_eq!(controller(&s, wall), P0);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(on(&s, P0, &CHARISMA))],
        Payment::tap(&plains),
    ));
    assert_eq!(controller(&s, wall), P1);
}

/// Charisma: the duration never starts if the Aura is gone before the
/// ability resolves (611.2b); noncombat damage counts; damage the creature
/// deals to itself is no "other creature".
#[test]
fn charisma_duration_and_the_other_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[PRODIGAL_SORCERER, PLAINS, PLAINS])
        .attached(P0, &CHARISMA, P0, &PRODIGAL_SORCERER)
        .battlefield(P1, &[CRAW_WURM])
        .hand(P0, &[DISENCHANT])
        .build();
    let (tim, wurm) = (on(&s, P0, &PRODIGAL_SORCERER), on(&s, P1, &CRAW_WURM));
    let ping = |at: ObjectId| {
        let i = ability_index(&s, tim, "1 damage");
        resolve_top(
            &activate(
                &s,
                P0,
                tim,
                i,
                vec![Target::Object(at)],
                Payment::from_pool(),
            )
            .unwrap(),
        )
    };
    let pinged = ping(wurm);
    assert_eq!(pinged.stack.len(), 1);
    assert_eq!(controller(&resolve_top(&pinged), wurm), P0);
    let plains = pinged.find_all_on_battlefield(P0, &PLAINS);
    let answered = resolve_top(&cast(
        &pinged,
        P0,
        &DISENCHANT,
        vec![Target::Object(on(&pinged, P0, &CHARISMA))],
        Payment::tap(&plains),
    ));
    assert_eq!(controller(&resolve_top(&answered), wurm), P1);
    assert!(ping(tim).stack.is_empty());
}

/// Statecraft: no combat damage to or by its controller's creatures; other
/// combat damage and noncombat damage are dealt.
#[test]
fn statecraft_prevents_combat_damage_to_and_by_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[STATECRAFT, HILL_GIANT, ORNITHOPTER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P1, 3)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();

    let bolted = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(bolted.find_on_battlefield(P0, &HILL_GIANT).is_none());

    // Blocked by the Bears: nobody is dealt damage.
    let fight = attack(&to_declare_attackers(&s), P0, &[giant], P1);
    let fight = block(&to_declare_blockers(&fight), P1, bears, giant);
    let fight = advance_until(&fight, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(fight.object(giant).unwrap().damage, 0);
    assert_eq!(fight.object(bears).unwrap().damage, 0);
    // Unblocked: nor is the player.
    assert_eq!(hit_unblocked(&s, giant).player(P1).life, 20);

    // On P1's turn, the unblocked Giant deals its damage to P0, the blocked
    // Bears none to the Ornithopter.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = attack(&to_declare_attackers(&s), P1, &[bears, theirs], P0);
    let s = block(&to_declare_blockers(&s), P0, thopter, bears);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.object(thopter).unwrap().damage, 0);
}

fn islands_returned(islands: &[ObjectId]) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: islands.iter().map(|i| AdditionalCost::Return(*i)).collect(),
        ..Payment::from_pool()
    }
}

#[test]
fn thwart_returns_three_islands_to_counter() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[THWART])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = Target::Object(spell_at(&s, 0));
    let s = act(&s, GameAction::pass(P1));
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let try_with = |n: usize| {
        try_cast(
            &s,
            P0,
            &THWART,
            vec![spell],
            islands_returned(&islands[..n]),
        )
    };
    assert!(try_with(2).is_err());
    let s = resolve_top(&try_with(3).unwrap());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_none());
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// P0 casts Tidal Bore on `bears`, returning an Island; the "may" is next.
fn tidal_bore(s: &GameState, bears: ObjectId) -> GameState {
    let island = on(s, P0, &ISLAND);
    let s = cast(
        s,
        P0,
        &TIDAL_BORE,
        vec![Target::Object(bears)],
        islands_returned(&[island]),
    );
    resolve_top(&s)
}

#[test]
fn tidal_bore_may_tap_untap_or_neither() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[TIDAL_BORE])
        .build();
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let asked = tidal_bore(&s, bears);
    let declined = option(&asked, P0, 0);
    assert!(!declined.object(bears).unwrap().tapped);
    let tapped = option(&option(&asked, P0, 1), P0, 0);
    assert!(tapped.object(bears).unwrap().tapped);
}

#[test]
fn tidal_bore_untaps() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[TIDAL_BORE])
        .build();
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let asked = tidal_bore(&s, bears);
    let s = option(&option(&asked, P0, 1), P0, 1);
    assert!(!s.object(bears).unwrap().tapped);
}

#[test]
fn timid_drake_bounces_itself_when_any_other_creature_enters() {
    for caster in [P0, P1] {
        let s = Scenario::new()
            .active_player(caster)
            .battlefield(P0, &[TIMID_DRAKE])
            .hand(caster, &[GRIZZLY_BEARS])
            .mana(caster, ManaType::Green, 2)
            .build();
        let s = cast(&s, caster, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let s = resolve_stack(&s);
        assert!(s.find_in_hand(P0, &TIMID_DRAKE).is_some());
    }
}

#[test]
fn timid_drake_stays_when_it_enters_itself() {
    let s = Scenario::new()
        .hand(P0, &[TIMID_DRAKE])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P0, &TIMID_DRAKE, vec![], Payment::from_pool());
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &TIMID_DRAKE).is_some());
}

#[test]
fn waterfront_bouncer_returns_any_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[WATERFRONT_BOUNCER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bouncer = on(&s, P0, &WATERFRONT_BOUNCER);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &FOREST).unwrap();
    let s = run(
        &s,
        P0,
        bouncer,
        "owner's hand",
        vec![Target::Object(bears)],
        discarding(card),
    )
    .unwrap();
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

fn alt(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        additional,
        ..Payment::from_pool()
    }
}

fn on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn in_hand(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_in_hand(p, card).unwrap()
}

fn has(s: &GameState, id: ObjectId, k: Keyword) -> bool {
    s.has_keyword(id, k)
}

/// Activates the ability of `source` whose text has `text`.
fn use_ability(
    s: &GameState,
    p: PlayerId,
    source: ObjectId,
    text: &str,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, source, text);
    activate(s, p, source, i, targets, payment)
}

fn to_upkeep_of_p0(s: &GameState) -> GameState {
    advance_until(s, |s| !s.stack.is_empty())
}

#[test]
fn extravagant_spirit_costs_one_for_each_card_in_hand() {
    let go = |cards: usize, mana: u32, pays: bool| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[EXTRAVAGANT_SPIRIT])
            .hand(P0, &vec![ISLAND; cards])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let s = to_upkeep_of_p0(&s);
        let mut s = resolve_top(&s);
        if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            s = Scenario::new()
                .mana(P0, ManaType::Colorless, mana)
                .add_to(&s);
            s = pay(&s, P0, pays.then(Payment::from_pool));
        }
        s.find_on_battlefield(P0, &EXTRAVAGANT_SPIRIT).is_some()
    };
    assert!(go(2, 2, true));
    assert!(!go(2, 2, false));
    // No cards: nothing to pay.
    assert!(go(0, 0, true));
}

#[test]
fn false_demise_returns_the_creature_under_your_control() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FALSE_DEMISE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &FALSE_DEMISE, vec![Target::Object(bears)], pool());
    let s = resolve_top(&s);
    let s = cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(bears)], pool());
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

#[test]
fn glowing_anemone_may_return_any_land() {
    for accept in [true, false] {
        let s = Scenario::new()
            .battlefield(P1, &[FOREST])
            .hand(P0, &[GLOWING_ANEMONE])
            .mana(P0, ManaType::Blue, 4)
            .build();
        let forest = on_bf(&s, P1, &FOREST);
        let s = cast(&s, P0, &GLOWING_ANEMONE, vec![], pool());
        let s = resolve_top(&s);
        let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
        let s = resolve_top(&s);
        let s = option(&s, P0, accept as usize);
        assert_eq!(s.find_in_hand(P1, &FOREST).is_some(), accept);
    }
}

#[test]
fn gush_may_return_two_islands_instead_of_paying() {
    let s = Scenario::new()
        .hand(P0, &[GUSH])
        .battlefield_tapped(P0, &[ISLAND, ISLAND])
        .unknown_library(P0, 3)
        .build();
    let islands: Vec<_> = s.battlefield.to_vec();
    let returns = |n: usize| {
        alt(islands[..n]
            .iter()
            .map(|i| AdditionalCost::Return(*i))
            .collect())
    };
    assert!(try_cast(&s, P0, &GUSH, vec![], returns(1)).is_err());
    let s = cast(&s, P0, &GUSH, vec![], returns(2));
    assert!(s.battlefield.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 4);
}

#[test]
fn high_seas_taxes_red_and_green_creature_spells_once() {
    let s = Scenario::new()
        .battlefield(P0, &[HIGH_SEAS])
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], pool()).is_err());
    // A noncreature spell costs no more.
    cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)], pool());
    let s = Scenario::new()
        .battlefield(P0, &[HIGH_SEAS])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], pool());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = Scenario::new()
        .battlefield(P1, &[HIGH_SEAS])
        .hand(P0, &[RAGING_GOBLIN])
        .mana(P0, ManaType::Red, 1)
        .build();
    assert!(try_cast(&s, P0, &RAGING_GOBLIN, vec![], pool()).is_err());
}

#[test]
fn hoodwink_returns_artifacts_enchantments_and_lands_only() {
    let s = Scenario::new()
        .battlefield(P1, &[ORNITHOPTER, HIGH_SEAS, FOREST, GRIZZLY_BEARS])
        .hand(P0, &[HOODWINK])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = vec![Target::Object(on_bf(&s, P1, &GRIZZLY_BEARS))];
    assert!(try_cast(&s, P0, &HOODWINK, bears, pool()).is_err());
    for card in [ORNITHOPTER, HIGH_SEAS, FOREST] {
        let t = vec![Target::Object(on_bf(&s, P1, &card))];
        let s = resolve_top(&cast(&s, P0, &HOODWINK, t, pool()));
        assert!(s.find_in_hand(P1, &card).is_some());
    }
}

#[test]
fn indentured_djinn_lets_the_opponent_draw_up_to_three() {
    for n in 0..=3 {
        let s = Scenario::new()
            .hand(P0, &[INDENTURED_DJINN])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .mana(P0, ManaType::Blue, 3)
            .build();
        let s = cast(&s, P0, &INDENTURED_DJINN, vec![], pool());
        let s = resolve_top(&resolve_top(&s));
        let s = option(&s, P1, n);
        assert_eq!(s.player(P1).hand.len(), n);
        assert_eq!(s.player(P0).hand.len(), 0);
    }
}

#[test]
fn karns_touch_animates_a_noncreature_artifact_at_its_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING, ORNITHOPTER])
        .hand(P0, &[KARNS_TOUCH])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let thopter = vec![Target::Object(on_bf(&s, P0, &ORNITHOPTER))];
    assert!(try_cast(&s, P0, &KARNS_TOUCH, thopter, pool()).is_err());
    let ring = on_bf(&s, P0, &SOL_RING);
    let s = resolve_top(&cast(
        &s,
        P0,
        &KARNS_TOUCH,
        vec![Target::Object(ring)],
        pool(),
    ));
    let c = s.characteristics(ring).unwrap();
    assert_eq!((c.power, c.toughness), (Some(1), Some(1)));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.characteristics(ring).unwrap().power, None);
}

#[test]
fn misdirection_moves_a_spell_and_may_exile_a_blue_card() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[MISDIRECTION, GUSH, GRIZZLY_BEARS])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(&s, P1, &LIGHTNING_BOLT, vec![Target::Player(P0)], pool());
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let target = vec![Target::Object(bolt)];
    let green = in_hand(&s, P0, &GRIZZLY_BEARS);
    let blue = in_hand(&s, P0, &GUSH);
    assert!(
        try_cast(
            &s,
            P0,
            &MISDIRECTION,
            target.clone(),
            alt(vec![AdditionalCost::Exile(green)])
        )
        .is_err()
    );
    let s = cast(
        &s,
        P0,
        &MISDIRECTION,
        target,
        alt(vec![AdditionalCost::Exile(blue)]),
    );
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 17));
}

#[test]
fn misstep_keeps_even_later_creatures_tapped_for_one_untap() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .battlefield_tapped(P0, &[ORNITHOPTER])
        .hand(P0, &[MISSTEP])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &MISSTEP, vec![Target::Player(P1)], pool()));
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.objects.get(&bears).unwrap().tapped);
    let next = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    let next = advance_until(&next, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(!next.objects.get(&bears).unwrap().tapped);
}

#[test]
fn misstep_covers_a_creature_that_arrives_afterwards() {
    let s = Scenario::new()
        .hand(P0, &[MISSTEP, RAGING_GOBLIN])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &MISSTEP, vec![Target::Player(P0)], pool()));
    let s = resolve_top(&cast(&s, P0, &RAGING_GOBLIN, vec![], pool()));
    let goblin = on_bf(&s, P0, &RAGING_GOBLIN);
    let s = attack(&to_declare_attackers(&s), P0, &[goblin], P1);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert!(s.objects.get(&goblin).unwrap().tapped);
}

#[test]
fn overtaker_borrows_an_untapped_hasty_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[OVERTAKER])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(in_hand(&s, P0, &ISLAND))],
        ..pool()
    };
    let src = on_bf(&s, P0, &OVERTAKER);
    let s = use_ability(
        &s,
        P0,
        src,
        "Untap target",
        vec![Target::Object(bears)],
        payment,
    )
    .unwrap();
    let s = resolve_top(&s);
    let o = s.objects.get(&bears).unwrap();
    assert!(!o.tapped);
    assert_eq!(o.controller, P0);
    assert!(has(&s, bears, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.objects.get(&bears).unwrap().controller, P1);
}

#[test]
fn port_inspector_may_look_at_the_defending_hand_when_blocked() {
    for accept in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[PORT_INSPECTOR])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P1, &[ISLAND])
            .build();
        let inspector = on_bf(&s, P0, &PORT_INSPECTOR);
        let blocker = on_bf(&s, P1, &GRIZZLY_BEARS);
        let s = attack(&to_declare_attackers(&s), P0, &[inspector], P1);
        let s = block(&to_declare_blockers(&s), P1, blocker, inspector);
        let s = resolve_top(&s);
        let s = option(&s, P0, accept as usize);
        assert!(s.pending.is_none());
    }
}

#[test]
fn rishadan_airship_blocks_only_fliers() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RISHADAN_AIRSHIP])
        .battlefield(P1, &[GRIZZLY_BEARS, ORNITHOPTER])
        .build();
    let ship = on_bf(&s, P0, &RISHADAN_AIRSHIP);
    assert!(has(&s, ship, Keyword::Flying));
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    let thopter = on_bf(&s, P1, &ORNITHOPTER);
    let s = attack(&to_declare_attackers(&s), P1, &[bears, thopter], P0);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P0, &[(ship, bears)]).is_err());
    assert!(try_declare_blocks(&s, P0, &[(ship, thopter)]).is_ok());
}

#[test]
fn rishadan_pirates_make_the_opponent_pay_or_sacrifice() {
    for (card, n) in [
        (RISHADAN_CUTPURSE, 1),
        (RISHADAN_FOOTPAD, 2),
        (RISHADAN_BRIGAND, 3),
    ] {
        for pays in [true, false] {
            let s = Scenario::new()
                .battlefield(P1, &[FOREST])
                .hand(P0, std::slice::from_ref(&card))
                .mana(P0, ManaType::Blue, 5)
                .mana(P1, ManaType::Green, n)
                .build();
            let s = cast(&s, P0, &card, vec![], pool());
            let s = resolve_top(&resolve_top(&s));
            let s = pay(&s, P1, pays.then(Payment::from_pool));
            assert_eq!(s.find_on_battlefield(P1, &FOREST).is_some(), pays);
            assert_eq!(s.player(P1).mana_pool.total(), if pays { 0 } else { n });
        }
    }
}

#[test]
fn sailmonger_grants_flying_at_the_call_of_either_player() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SAILMONGER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let monger = on_bf(&s, P0, &SAILMONGER);
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    let s = use_ability(
        &s,
        P1,
        monger,
        "flying",
        vec![Target::Object(bears)],
        pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(has(&s, bears, Keyword::Flying));
}

#[test]
fn sand_squid_holds_a_creature_tapped_while_it_stays_tapped() {
    for keep in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[SAND_SQUID])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let squid = on_bf(&s, P0, &SAND_SQUID);
        let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
        assert!(has(&s, squid, Keyword::Islandwalk));
        let s = use_ability(
            &s,
            P0,
            squid,
            "Tap target",
            vec![Target::Object(bears)],
            pool(),
        )
        .unwrap();
        let s = resolve_top(&s);
        assert!(s.objects.get(&bears).unwrap().tapped);
        let s = advance_until(&s, |s| s.turn.active_player == P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::UntapStep { .. }))
        });
        // P0's untap step: untap the Squid or not.
        let s = choose(&s, P0, if keep { vec![] } else { vec![squid] });
        let s = advance_until(&s, |s| {
            s.turn.active_player == P1 && s.turn.step == Step::Upkeep
        });
        assert_eq!(s.objects.get(&bears).unwrap().tapped, keep);
    }
}

#[test]
fn saprazzan_breaker_is_unblockable_only_after_milling_a_land() {
    for (top, land) in [(ISLAND, true), (GRIZZLY_BEARS, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[SAPRAZZAN_BREAKER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .library(P0, &[top])
            .mana(P0, ManaType::Blue, 1)
            .build();
        let breaker = on_bf(&s, P0, &SAPRAZZAN_BREAKER);
        let blocker = on_bf(&s, P1, &GRIZZLY_BEARS);
        let s = use_ability(&s, P0, breaker, "Mill", vec![], pool()).unwrap();
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).graveyard.len(), 1);
        let s = attack(&to_declare_attackers(&s), P0, &[breaker], P1);
        let s = to_declare_blockers(&s);
        assert_eq!(
            try_declare_blocks(&s, P1, &[(blocker, breaker)]).is_err(),
            land
        );
    }
}

/// `attacker` of P0 attacks and both P1's Bears block it.
fn blocked_twice(card: OracleId) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&card))
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .unknown_library(P0, 8)
        .build();
    let attacker = on_bf(&s, P0, &card);
    let blockers: Vec<_> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| *id != attacker)
        .map(|b| (b, attacker))
        .collect();
    let s = attack(&to_declare_attackers(&s), P0, &[attacker], P1);
    let s = try_declare_blocks(&to_declare_blockers(&s), P1, &blockers).unwrap();
    (s, attacker)
}

#[test]
fn saprazzan_heir_draws_three_once_when_blocked() {
    for accept in [true, false] {
        let (s, _) = blocked_twice(SAPRAZZAN_HEIR);
        assert_eq!(s.stack.len(), 1);
        let s = option(&resolve_top(&s), P0, accept as usize);
        assert_eq!(s.player(P0).hand.len(), if accept { 3 } else { 0 });
    }
}

#[test]
fn saprazzan_raider_returns_to_hand_when_blocked() {
    let (s, _) = blocked_twice(SAPRAZZAN_RAIDER);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &SAPRAZZAN_RAIDER).is_some());
}

#[test]
fn saprazzan_legate_is_free_with_an_island_against_a_mountain() {
    for (mine, theirs, free) in [
        (ISLAND, MOUNTAIN, true),
        (ISLAND, FOREST, false),
        (FOREST, MOUNTAIN, false),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[mine])
            .battlefield(P1, &[theirs])
            .hand(P0, &[SAPRAZZAN_LEGATE])
            .build();
        let r = try_cast(&s, P0, &SAPRAZZAN_LEGATE, vec![], alt(vec![]));
        assert_eq!(r.is_ok(), free);
    }
}

#[test]
fn saprazzan_outrigger_goes_back_on_the_library_after_combat() {
    for attacking in [true, false] {
        let (me, other) = if attacking { (P0, P1) } else { (P1, P0) };
        let s = Scenario::new()
            .active_player(me)
            .battlefield(P0, &[SAPRAZZAN_OUTRIGGER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build();
        let rigger = on_bf(&s, P0, &SAPRAZZAN_OUTRIGGER);
        let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
        let attacker = if attacking { rigger } else { bears };
        let mut s = attack(&to_declare_attackers(&s), me, &[attacker], other);
        if !attacking {
            s = block(&to_declare_blockers(&s), P0, rigger, bears);
        }
        let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        assert!(s.find_on_battlefield(P0, &SAPRAZZAN_OUTRIGGER).is_none());
        assert_eq!(s.player(P0).library.len(), 1);
    }
}

#[test]
fn soothsaying_reorders_the_top_x_and_shuffles() {
    let s = Scenario::new()
        .battlefield(P0, &[SOOTHSAYING])
        .library(P0, &[ISLAND, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let src = on_bf(&s, P0, &SOOTHSAYING);
    let i = ability_index(&s, src, "Look at the top");
    let s2 = activate_x(&s, P0, src, i, vec![], pool(), 2).unwrap();
    let s2 = resolve_top(&s2);
    assert!(s2.pending.is_some());
    assert_eq!(s2.player(P0).library.len(), 3);
    let s3 = Scenario::new()
        .battlefield(P0, &[SOOTHSAYING])
        .library(P0, &[ISLAND, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let src = on_bf(&s3, P0, &SOOTHSAYING);
    let s3 = use_ability(&s3, P0, src, "Shuffle", vec![], pool()).unwrap();
    assert_eq!(resolve_top(&s3).player(P0).library.len(), 3);
}

#[test]
fn squeeze_taxes_only_sorceries() {
    let s = Scenario::new()
        .battlefield(P0, &[SQUEEZE])
        .hand(P0, &[MISSTEP, HOODWINK])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    assert!(try_cast(&s, P0, &MISSTEP, vec![Target::Player(P1)], pool()).is_err());
    let forest = vec![Target::Object(on_bf(&s, P1, &FOREST))];
    let s = cast(&s, P0, &HOODWINK, forest, pool());
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

#[test]
fn stinging_barrier_pings_and_cannot_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[STINGING_BARRIER])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let wall = on_bf(&s, P0, &STINGING_BARRIER);
    assert!(try_declare_attack(&to_declare_attackers(&s), P0, &[wall], P1).is_err());
    let s = use_ability(&s, P0, wall, "1 damage", vec![Target::Player(P1)], pool()).unwrap();
    assert_eq!(resolve_top(&s).player(P1).life, 19);
}

/// Ten mana of each colour in `player`'s pool.
fn rich(scenario: Scenario, player: PlayerId) -> Scenario {
    [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ]
    .into_iter()
    .fold(scenario, |sc, m| sc.mana(player, m, 10))
}

/// P0 casts `card` from the pool and it resolves.
fn play(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

/// Chameleon Spirit: as big as the opponents' permanents of the chosen
/// color, lands (colorless) and your own not counted.
#[test]
fn chameleon_spirit_counts_the_chosen_color() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES, HILL_GIANT, FOREST])
        .hand(P0, &[CHAMELEON_SPIRIT, LIGHTNING_BOLT])
        .build();
    let s = play(&s, &CHAMELEON_SPIRIT, vec![]);
    let green = option(&s, P0, 4);
    let spirit = green.find_on_battlefield(P0, &CHAMELEON_SPIRIT).unwrap();
    assert_eq!(pt(&green, spirit), (2, 2));
    let elves = green.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let after = play(&green, &LIGHTNING_BOLT, vec![Target::Object(elves)]);
    assert_eq!(pt(&after, spirit), (1, 1));
    let white = option(&s, P0, 0);
    assert!(
        white.find_in_graveyard(P0, &CHAMELEON_SPIRIT).is_some(),
        "0/0"
    );
}

/// Saprazzan Bailiff: exiles the artifact and enchantment cards in all
/// graveyards as it enters; leaving, returns those there to their owners.
#[test]
fn saprazzan_bailiff_exiles_then_returns() {
    let graves = |sc: Scenario| {
        rich(sc, P0)
            .graveyard(P0, &[SOL_RING, GRIZZLY_BEARS])
            .graveyard(P1, &[PACIFISM, ORNITHOPTER, FOREST])
    };
    let s = graves(Scenario::new())
        .hand(P0, &[SAPRAZZAN_BAILIFF])
        .build();
    let s = resolve_top(&play(&s, &SAPRAZZAN_BAILIFF, vec![]));
    assert_eq!(s.exile.len(), 3);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 1);
    let s = graves(Scenario::new())
        .battlefield(P0, &[SAPRAZZAN_BAILIFF])
        .hand(P0, &[UNSUMMON])
        .build();
    let bailiff = s.find_on_battlefield(P0, &SAPRAZZAN_BAILIFF).unwrap();
    let s = resolve_stack(&play(&s, &UNSUMMON, vec![Target::Object(bailiff)]));
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert!(s.find_in_hand(P1, &PACIFISM).is_some());
    assert!(s.find_in_hand(P1, &ORNITHOPTER).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Shoving Match: every creature there now can tap to tap a creature until
/// end of turn; one arriving later can't (611.2c), nor a summoning-sick one.
#[test]
fn shoving_match_lets_creatures_tap_each_other() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOVING_MATCH, LLANOWAR_ELVES])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = play(&play(&s, &SHOVING_MATCH, vec![]), &LLANOWAR_ELVES, vec![]);
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert_eq!(s.abilities_of(elves).len(), 1, "only its own");
    let s = use_ability(
        &s,
        P0,
        giant,
        "Tap target",
        vec![Target::Object(bears)],
        Payment::default(),
    )
    .unwrap();
    assert!(s.object(giant).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(s.abilities_of(giant).is_empty());
}

/// War Tax: this turn creatures can't attack unless their controller pays
/// {X} for each, the X announced.
#[test]
fn war_tax_charges_each_attacker() {
    let s = Scenario::new()
        .battlefield(P1, &[WAR_TAX])
        .battlefield(
            P0,
            &[GRIZZLY_BEARS, HILL_GIANT, FOREST, FOREST, FOREST, FOREST],
        )
        .mana(P1, ManaType::Blue, 3)
        .build();
    let tax = s.find_on_battlefield(P1, &WAR_TAX).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = activate_x(&s, P1, tax, 0, vec![], Payment::from_pool(), 2).unwrap();
    let s = to_declare_attackers(&resolve_top(&s));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let attack = |paying: usize| {
        let attackers = [bears, giant]
            .map(|attacker| AttackDeclaration {
                attacker,
                target: AttackTarget::Player(P1),
            })
            .to_vec();
        apply(
            &s,
            GameAction::declare_attackers(P0, attackers)
                .payment(Payment::tap(&forests[..paying]))
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(attack(0).is_err());
    assert!(attack(3).is_err());
    assert!(attack(4).is_ok());
}

/// Karn's Touch: the mana value is read once, as the spell resolves (rules
/// 611.2d, 608.2h): the artifact becoming a copy of something cheaper later
/// doesn't shrink it.
#[test]
fn karns_touch_reads_the_mana_value_once() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[MIRAGE_MIRROR, SOL_RING])
        .hand(P0, &[KARNS_TOUCH])
        .build();
    let mirror = on_bf(&s, P0, &MIRAGE_MIRROR);
    let ring = on_bf(&s, P0, &SOL_RING);
    let s = play(&s, &KARNS_TOUCH, vec![Target::Object(mirror)]);
    assert_eq!(pt(&s, mirror), (3, 3));
    let s = run(
        &s,
        P0,
        mirror,
        "becomes a copy",
        vec![Target::Object(ring)],
        pool(),
    )
    .unwrap();
    assert_eq!(face_name(&s, mirror), "Sol Ring");
    assert_eq!(pt(&s, mirror), (3, 3));
}

/// Saprazzan Outrigger: once it has left the battlefield it is a new object
/// (603.7c): from the graveyard, or back on the battlefield, it stays there.
#[test]
fn saprazzan_outrigger_stays_where_it_went_during_combat() {
    for removal in [MURDER, CLOUDSHIFT] {
        let s = Scenario::new()
            .battlefield(P0, &[SAPRAZZAN_OUTRIGGER, PLAINS, SWAMP, SWAMP, SWAMP])
            .hand(P0, std::slice::from_ref(&removal))
            .unknown_library(P0, 3)
            .build();
        for respond in [true, false] {
            let rigger = on_bf(&s, P0, &SAPRAZZAN_OUTRIGGER);
            let lands: Vec<ObjectId> = if removal == MURDER {
                s.find_all_on_battlefield(P0, &SWAMP)
            } else {
                s.find_all_on_battlefield(P0, &PLAINS)
            };
            let mut s = attack(&to_declare_attackers(&s), P0, &[rigger], P1);
            if !respond {
                s = resolve_top(&s);
            }
            let s = cast(
                &s,
                P0,
                &removal,
                vec![Target::Object(rigger)],
                Payment::tap(&lands),
            );
            let s = advance_until(&resolve_stack(&s), |s| s.turn.step == Step::PostcombatMain);
            assert_eq!(s.player(P0).library.len(), 3, "{removal} {respond}");
        }
    }
}

/// Soothsaying: an X beyond the library looks at all of it, in the order
/// chosen.
#[test]
fn soothsaying_puts_the_cards_back_as_ordered() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[SOOTHSAYING])
        .library(P0, &[ISLAND, FOREST, MOUNTAIN])
        .build();
    let src = on_bf(&s, P0, &SOOTHSAYING);
    let i = ability_index(&s, src, "Look at the top");
    let s = resolve_top(&activate_x(&s, P0, src, i, vec![], pool(), 5).unwrap());
    let old = s.player(P0).library.to_vec();
    let s = choose(&s, P0, vec![old[2], old[0], old[1]]);
    let names: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .map(|id| face_name(&s, *id))
        .collect();
    assert_eq!(names, ["Mountain", "Island", "Forest"]);
}

/// Misdirection: a spell that targets a spell can be pointed at Misdirection
/// itself, still on the stack as it resolves (ruling), and then does nothing.
#[test]
fn misdirection_can_take_a_counterspell_onto_itself() {
    let s = rich(rich(Scenario::new(), P0), P1)
        .hand(P0, &[GRIZZLY_BEARS, MISDIRECTION])
        .hand(P1, &[COUNTERSPELL])
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], pool());
    let bears = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &COUNTERSPELL, vec![Target::Object(bears)], pool());
    let counter = spell_at(&s, 1);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &MISDIRECTION, vec![Target::Object(counter)], pool());
    let misdirection = spell_at(&s, 2);
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(misdirection)]);
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Misdirection: the new target is legal for the spell's controller, not for
/// Misdirection's (rule 115.7a): "target creature an opponent controls" goes
/// to another creature of the spell's controller's opponent.
#[test]
fn misdirection_moves_public_execution_among_its_controllers_opponents_creatures() {
    let s = rich(rich(Scenario::new(), P0), P1)
        .active_player(P1)
        .hand(P1, &[PUBLIC_EXECUTION])
        .hand(P0, &[MISDIRECTION])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[ORNITHOPTER])
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let giant = on_bf(&s, P0, &HILL_GIANT);
    let s = cast(
        &s,
        P1,
        &PUBLIC_EXECUTION,
        vec![Target::Object(bears)],
        pool(),
    );
    let execution = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &MISDIRECTION,
        vec![Target::Object(execution)],
        pool(),
    );
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    }
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert_eq!(s.power(bears), Some(0));
}

/// Extravagant Spirit with an empty hand asks for {0}; the player may still
/// let it go.
#[test]
fn extravagant_spirit_with_an_empty_hand() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .battlefield(P0, &[EXTRAVAGANT_SPIRIT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&to_upkeep_of_p0(&s));
    assert!(s.pending.is_some());
    let kept = pay(&s, P0, Some(Payment::default()));
    assert!(kept.find_on_battlefield(P0, &EXTRAVAGANT_SPIRIT).is_some());
    let gone = pay(&s, P0, None);
    assert!(gone.find_on_battlefield(P0, &EXTRAVAGANT_SPIRIT).is_none());
}

/// Diplomatic Escort: a spell whose target is a creature card in a graveyard
/// doesn't target a creature (109.2).
#[test]
fn diplomatic_escort_ignores_creature_cards_elsewhere() {
    let s = rich(rich(Scenario::new(), P0), P1)
        .battlefield(P1, &[DIPLOMATIC_ESCORT])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[REANIMATE])
        .hand(P1, &[ISLAND])
        .build();
    let dead = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &REANIMATE, vec![Target::Object(dead)], pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let escort = on_bf(&s, P1, &DIPLOMATIC_ESCORT);
    let i = ability_index(&s, escort, "Counter target");
    let island = in_hand(&s, P1, &ISLAND);
    assert!(
        activate(
            &s,
            P1,
            escort,
            i,
            vec![Target::Object(spell)],
            discarding(island)
        )
        .is_err()
    );
}

/// Rule 701.17d: a land among any of the cards milled counts.
#[test]
fn saprazzan_breaker_notices_a_land_milled_second() {
    let s = Scenario::new()
        .battlefield(P0, &[SAPRAZZAN_BREAKER])
        .battlefield(P1, &[BRUVAC_THE_GRANDILOQUENT])
        .library(P0, &[GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let breaker = on_bf(&s, P0, &SAPRAZZAN_BREAKER);
    let blocker = on_bf(&s, P1, &BRUVAC_THE_GRANDILOQUENT);
    let s = resolve_top(&use_ability(&s, P0, breaker, "Mill", vec![], pool()).unwrap());
    assert_eq!(s.player(P0).graveyard.len(), 2);
    let s = attack(&to_declare_attackers(&s), P0, &[breaker], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(blocker, breaker)]).is_err());
}
