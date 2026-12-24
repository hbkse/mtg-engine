//! Behaviour tests for the blue Born of the Gods (BNG) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Perplexing Chimera -----

/// P1 (the active player) casts `spell` with `targets` while P0 controls
/// Perplexing Chimera; its trigger resolves and P0 answers the "may".
fn chimera_trigger(
    spell: &OracleId,
    targets: Vec<Target>,
    mana: ManaType,
    n: u32,
    yes: bool,
) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PERPLEXING_CHIMERA])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, std::slice::from_ref(spell))
        .mana(P1, mana, n)
        .build();
    let s = cast(&s, P1, spell, targets, Payment::from_pool());
    assert_eq!(
        s.stack.len(),
        2,
        "the Chimera triggers on the opponent's spell"
    );
    option(&resolve_top(&s), P0, usize::from(yes))
}

/// Perplexing Chimera: you exchange control of it and an opponent's
/// instant, then may choose new targets; the instant resolves for you and
/// goes to its owner's graveyard (rulings).
#[test]
fn perplexing_chimera_steals_an_instant_and_redirects_it() {
    let s = chimera_trigger(&SHOCK, vec![Target::Player(P0)], ManaType::Red, 1, true);
    assert!(s.find_on_battlefield(P1, &PERPLEXING_CHIMERA).is_some());
    assert_eq!(s.stack[0].controller, P0);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.object(giant).unwrap().damage, 2);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
}

/// Perplexing Chimera: any spell, not just one with targets (ruling); a
/// permanent spell becomes a permanent under your control (reminder text).
#[test]
fn perplexing_chimera_takes_a_creature_spell() {
    let s = chimera_trigger(&GRIZZLY_BEARS, vec![], ManaType::Green, 2, true);
    assert!(s.pending.is_none(), "no targets to choose");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &PERPLEXING_CHIMERA).is_some());
}

/// Perplexing Chimera: declining keeps everything as it was.
#[test]
fn perplexing_chimera_may_decline() {
    let s = chimera_trigger(&SHOCK, vec![Target::Player(P0)], ManaType::Red, 1, false);
    assert!(s.find_on_battlefield(P0, &PERPLEXING_CHIMERA).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 18);
}

/// Perplexing Chimera: keeping the spell's targets is allowed (ruling: you
/// may change any of them, or none).
#[test]
fn perplexing_chimera_may_keep_the_targets() {
    let s = chimera_trigger(&SHOCK, vec![Target::Player(P0)], ManaType::Red, 1, true);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    assert_eq!(
        s.player(P0).life,
        18,
        "the Shock still hits P0, now as P0's spell"
    );
}

// ----- Nyxborn Triton -----

#[test]
fn nyxborn_triton_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&NYXBORN_TRITON, "{4}{U}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 2));
    assert_eq!(s.toughness(bear), Some(2 + 3));
}

#[test]
fn nyxborn_triton_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&NYXBORN_TRITON, "{2}{U}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(2));
    assert_eq!(s.toughness(id), Some(3));
}

// ----- Flitterstep Eidolon -----

#[test]
fn flitterstep_eidolon_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&FLITTERSTEP_EIDOLON, "{5}{U}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 1));
    assert_eq!(s.toughness(bear), Some(2 + 1));
}

#[test]
fn flitterstep_eidolon_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&FLITTERSTEP_EIDOLON, "{1}{U}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(1));
    assert_eq!(s.toughness(id), Some(1));
}

// Flitterstep Eidolon: can't be blocked, and so can't the creature it enchants.
#[test]
fn flitterstep_eidolon_bestowed_creature_cant_be_blocked() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[FLITTERSTEP_EIDOLON]),
        P0,
        "{5}{U}",
    )
    .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_bestowed(&s, P0, &FLITTERSTEP_EIDOLON, mine);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[mine], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(theirs, mine)]).is_err());
}

#[test]
fn flitterstep_eidolon_as_a_creature_cant_be_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[FLITTERSTEP_EIDOLON])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let e = s.find_on_battlefield(P0, &FLITTERSTEP_EIDOLON).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[e], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(theirs, e)]).is_err());
}

#[test]
fn flitterstep_eidolon_leaves_other_creatures_blockable() {
    let s = Scenario::new()
        .battlefield(P0, &[FLITTERSTEP_EIDOLON, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(theirs, bear)]).is_ok());
}

// ===== Mono-blue creatures, instants, sorceries and Auras =====

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .map(|o| {
            o.counters
                .get(&CounterKind::PlusOnePlusOne)
                .copied()
                .unwrap_or(0)
        })
        .unwrap_or(0)
}

fn named_count(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// P1's end step with P0's `creatures` tapped and libraries to draw from:
/// the game runs to P0's untap step, where an inspired ability triggers.
fn untap_scenario(creatures: &[OracleId]) -> Scenario {
    Scenario::new()
        .step(Step::End)
        .active_player(P1)
        .battlefield_tapped(P0, creatures)
        .unknown_library(P1, 5)
}

fn run_untap(s: &GameState) -> GameState {
    advance_until(s, |s| s.pending.is_some() || !s.stack.is_empty())
}

// ----- Aerie Worshippers -----

fn aerie_scenario() -> GameState {
    untap_scenario(&[AERIE_WORSHIPPERS])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P1, &[MURDER])
        .unknown_library(P0, 5)
        .build()
}

#[test]
fn aerie_worshippers_pay_for_a_flying_bird_enchantment_creature() {
    let s = run_untap(&aerie_scenario());
    let s = resolve_top(&s);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = pay(&s, P0, Some(Payment::tap(&islands)));
    let birds = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Bird Token")
        .map(|o| o.id)
        .collect::<Vec<_>>();
    assert_eq!(birds.len(), 1);
    assert_eq!(
        (s.power(birds[0]), s.toughness(birds[0])),
        (Some(2), Some(2))
    );
    assert!(s.has_keyword(birds[0], Keyword::Flying));
    let ch = s.characteristics(birds[0]).unwrap();
    assert!(ch.types.contains(&CardType::Enchantment));
    assert!(ch.types.contains(&CardType::Creature));
}

#[test]
fn aerie_worshippers_may_decline_to_pay() {
    let s = run_untap(&aerie_scenario());
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert_eq!(named_count(&s, P0, "Bird Token"), 0);
    assert!(s.object(bf(&s, P0, &ISLAND)).is_some_and(|o| !o.tapped));
}

// Ruling: the optional cost is paid on resolution even if it left.
#[test]
fn aerie_worshippers_still_pays_after_leaving_the_battlefield() {
    let s = run_untap(&aerie_scenario());
    let w = bf(&s, P0, &AERIE_WORSHIPPERS);
    let s = act(&s, GameAction::pass(P0));
    let murder = s.find_in_hand(P1, &MURDER).unwrap();
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let s = cast_from(&s, P1, murder, vec![obj(w)], Payment::tap(&swamps)).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &AERIE_WORSHIPPERS).is_none());
    let s = resolve_top(&s);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = pay(&s, P0, Some(Payment::tap(&islands)));
    assert_eq!(named_count(&s, P0, "Bird Token"), 1);
}

// Ruling: it doesn't trigger when the creature enters.
#[test]
fn aerie_worshippers_doesnt_trigger_on_entering() {
    let s = pool_for(Scenario::new().hand(P0, &[AERIE_WORSHIPPERS]), P0, "{3}{U}").build();
    let s = settle(&cast_pool(&s, &AERIE_WORSHIPPERS, vec![]));
    assert!(s.stack.is_empty() && s.pending.is_none());
}

// ----- Sphinx's Disciple -----

#[test]
fn sphinxs_disciple_draws_when_it_untaps() {
    let s = untap_scenario(&[SPHINXS_DISCIPLE])
        .unknown_library(P0, 5)
        .build();
    let s = run_untap(&s);
    let d = bf(&s, P0, &SPHINXS_DISCIPLE);
    assert!(s.has_keyword(d, Keyword::Flying));
    let s = resolve_top(&s);
    // The untap step's draw hasn't come yet.
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn sphinxs_disciple_triggers_when_a_spell_untaps_it() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[SPHINXS_DISCIPLE])
        .hand(P0, &[ACT_OF_HEROISM])
        .mana(P0, ManaType::White, 2)
        .unknown_library(P0, 5)
        .build();
    let d = bf(&s, P0, &SPHINXS_DISCIPLE);
    let s = settle(&cast_pool(&s, &ACT_OF_HEROISM, vec![obj(d)]));
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Deepwater Hypnotist -----

#[test]
fn deepwater_hypnotist_shrinks_an_opponents_creature() {
    let s = untap_scenario(&[DEEPWATER_HYPNOTIST])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .build();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = run_untap(&s);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // Only an opponent's creature is a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![obj(theirs)]);
    let s = settle(&s);
    assert_eq!(s.power(theirs), Some(-1));
    assert_eq!(s.toughness(theirs), Some(2));
}

// ----- Archetype of Imagination -----

#[test]
fn archetype_of_imagination_gives_flying_to_yours_and_takes_it_from_theirs() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHETYPE_OF_IMAGINATION, BEAR_CUB])
        .battlefield(P1, &[AIR_ELEMENTAL, BEAR_CUB])
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let air = bf(&s, P1, &AIR_ELEMENTAL);
    assert!(s.has_keyword(mine, Keyword::Flying));
    assert!(s.has_keyword(bf(&s, P0, &ARCHETYPE_OF_IMAGINATION), Keyword::Flying));
    assert!(!s.has_keyword(theirs, Keyword::Flying));
    assert!(!s.has_keyword(air, Keyword::Flying));
}

#[test]
fn archetype_of_imagination_stops_opponents_from_gaining_flying() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ARCHETYPE_OF_IMAGINATION])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[ACROBATIC_LEAP])
        .mana(P1, ManaType::White, 1)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast(
        &s,
        P1,
        &ACROBATIC_LEAP,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    // The spell's other effects still apply.
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.toughness(bear), Some(5));
    assert!(!s.has_keyword(bear, Keyword::Flying));
}

// Ruling: nothing has the ability if both players control an Archetype.
#[test]
fn archetype_of_imagination_with_two_of_them_nobody_flies() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHETYPE_OF_IMAGINATION, BEAR_CUB])
        .battlefield(P1, &[ARCHETYPE_OF_IMAGINATION, BEAR_CUB])
        .build();
    for id in s.find_all_on_battlefield(P0, &BEAR_CUB) {
        assert!(!s.has_keyword(id, Keyword::Flying));
    }
    for id in s.find_all_on_battlefield(P1, &BEAR_CUB) {
        assert!(!s.has_keyword(id, Keyword::Flying));
    }
}

// ----- Chorus of the Tides -----

#[test]
fn chorus_of_the_tides_scries_when_targeted_by_your_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[CHORUS_OF_THE_TIDES])
        .hand(P0, &[GIANT_GROWTH])
        .library(P0, &[BEAR_CUB, ISLAND, SWAMP])
        .mana(P0, ManaType::Green, 1)
        .build();
    let c = bf(&s, P0, &CHORUS_OF_THE_TIDES);
    assert!(s.has_keyword(c, Keyword::Flying));
    let s = cast_pool(&s, &GIANT_GROWTH, vec![obj(c)]);
    // Heroic goes on the stack above the spell.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

#[test]
fn chorus_of_the_tides_ignores_spells_that_target_others() {
    let s = Scenario::new()
        .battlefield(P0, &[CHORUS_OF_THE_TIDES, BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast_pool(&s, &GIANT_GROWTH, vec![obj(bear)]);
    assert_eq!(s.stack.len(), 1);
}

// Ruling: an ability (not a spell) targeting it doesn't trigger heroic.
#[test]
fn chorus_of_the_tides_ignores_targeting_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[CHORUS_OF_THE_TIDES])
        .attached(P0, &EVANESCENT_INTELLECT, P0, &CHORUS_OF_THE_TIDES)
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let c = bf(&s, P0, &CHORUS_OF_THE_TIDES);
    let i = ability_index(&s, c, "mills three");
    let s = activate(&s, P0, c, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1);
}

// ----- Crypsis -----

#[test]
fn crypsis_protects_from_opposing_creatures_and_untaps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[CRYPSIS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = settle(&cast_pool(&s, &CRYPSIS, vec![obj(mine)]));
    assert!(!s.object(mine).unwrap().tapped);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[mine], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(theirs, mine)]).is_err());
}

#[test]
fn crypsis_cant_target_an_opponents_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[CRYPSIS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(try_cast(&s, P0, &CRYPSIS, vec![obj(theirs)], Payment::from_pool()).is_err());
}

#[test]
fn crypsis_wears_off_at_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[CRYPSIS])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast_pool(&s, &CRYPSIS, vec![obj(mine)]));
    let has = |s: &GameState| {
        s.abilities_of(mine)
            .iter()
            .any(|a| matches!(a, Ability::ProtectionFrom(_)))
    };
    assert!(has(&s));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(!has(&s));
}

// Ruling: another player gaining control of it points the protection at the
// creatures of the new controller's opponents.
#[test]
fn crypsis_protection_follows_the_new_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .hand(P0, &[CRYPSIS, HARMLESS_OFFERING])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &CRYPSIS, vec![obj(bears[0])]));
    let s = give_away(&s, P0, bears[0]);
    assert_eq!(s.object(bears[0]).unwrap().controller, P1);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears[1]], P1);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears[0],
                attacker: bears[1],
            }],
        )
        .build(),
    );
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    // P0's creature can't hurt it, so it survives and the attacker dies.
    assert!(s.object(bears[0]).is_some());
    assert!(s.object(bears[1]).is_none());
}

// ----- Eternity Snare -----

#[test]
fn eternity_snare_draws_and_keeps_the_creature_tapped() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[ETERNITY_SNARE])
        .mana(P0, ManaType::Blue, 6)
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .unknown_library(P1, 5)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &ETERNITY_SNARE, vec![obj(bear)]));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(
        s.object(bf(&s, P0, &ETERNITY_SNARE)).unwrap().attached_to,
        Some(bear)
    );
    // P1's next untap step leaves it tapped.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(s.object(bear).unwrap().tapped);
}

#[test]
fn eternity_snare_only_enchants_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[ISLAND])
        .hand(P0, &[ETERNITY_SNARE])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let island = bf(&s, P1, &ISLAND);
    assert!(
        try_cast(
            &s,
            P0,
            &ETERNITY_SNARE,
            vec![obj(island)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Evanescent Intellect -----

#[test]
fn evanescent_intellect_lets_the_creature_mill_three() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &EVANESCENT_INTELLECT, P0, &BEAR_CUB)
        .library(P1, &[ISLAND, SWAMP, FOREST, PLAINS, MOUNTAIN])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, b, "mills three");
    let s = resolve_top(
        &activate(&s, P0, b, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert!(s.object(b).unwrap().tapped);
}

#[test]
fn evanescent_intellect_can_target_yourself_and_needs_the_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &EVANESCENT_INTELLECT, P0, &BEAR_CUB)
        .library(P0, &[ISLAND, SWAMP, FOREST, PLAINS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, b, "mills three");
    assert!(activate(&s, P0, b, i, vec![Target::Player(P0)], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &EVANESCENT_INTELLECT, P0, &BEAR_CUB)
        .library(P0, &[ISLAND, SWAMP, FOREST, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(
        &activate(&s, P0, b, i, vec![Target::Player(P0)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Oracle's Insight -----

#[test]
fn oracles_insight_scries_then_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &ORACLES_INSIGHT, P0, &BEAR_CUB)
        .library(P0, &[ISLAND, SWAMP, FOREST])
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, b, "Scry 1");
    let s = resolve_top(&activate(&s, P0, b, i, vec![], Payment::default()).unwrap());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    // Put the Island on the bottom: the Swamp is drawn.
    let s = keep_all(&s);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.object(b).unwrap().tapped);
}

// ----- Fated Infatuation -----

#[test]
fn fated_infatuation_copies_a_creature_and_scries_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[FATED_INFATUATION])
        .library(P0, &[ISLAND, SWAMP, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &FATED_INFATUATION, vec![obj(bear)]));
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    assert_eq!(bears.len(), 2);
    let token = *bears.iter().find(|b| **b != bear).unwrap();
    // The copy doesn't copy counters.
    assert_eq!(plus_counters(&s, token), 0);
    assert_eq!(s.power(token), Some(2));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

#[test]
fn fated_infatuation_doesnt_scry_on_an_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[FATED_INFATUATION])
        .library(P0, &[ISLAND, SWAMP, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast_pool(&s, &FATED_INFATUATION, vec![obj(bear)]));
    assert_eq!(s.find_all_on_battlefield(P0, &BEAR_CUB).len(), 2);
    assert!(s.pending.is_none());
}

#[test]
fn fated_infatuation_copy_enters_with_its_triggers() {
    let s = Scenario::new()
        .battlefield(P0, &[RAVENOUS_RATS])
        .hand(P0, &[FATED_INFATUATION])
        .hand(P1, &[ISLAND])
        .library(P0, &[ISLAND, SWAMP, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let rats = bf(&s, P0, &RAVENOUS_RATS);
    let s = resolve_top(&cast_pool(&s, &FATED_INFATUATION, vec![obj(rats)]));
    // The scry first, then the copy's own enters trigger on the stack.
    let s = keep_all(&s);
    let s = settle(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &RAVENOUS_RATS).len(), 2);
}

#[test]
fn fated_infatuation_only_targets_your_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FATED_INFATUATION])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let theirs = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &FATED_INFATUATION,
            vec![obj(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Floodtide Serpent -----

fn serpent_attack(
    s: &GameState,
    serpent: ObjectId,
    returned: Option<ObjectId>,
) -> Result<GameState, InvalidAction> {
    let pay = Payment {
        additional: returned.map(AdditionalCost::Return).into_iter().collect(),
        ..Payment::default()
    };
    apply(
        s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: serpent,
                target: AttackTarget::Player(P1),
            }],
        )
        .payment(pay)
        .build(),
        &ApplyFlags::NONE,
    )
}

#[test]
fn floodtide_serpent_attacks_by_returning_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[FLOODTIDE_SERPENT, RULE_OF_LAW])
        .build();
    let serpent = bf(&s, P0, &FLOODTIDE_SERPENT);
    let ench = bf(&s, P0, &RULE_OF_LAW);
    let s = to_declare_attackers(&s);
    assert!(serpent_attack(&s, serpent, None).is_err());
    let s = serpent_attack(&s, serpent, Some(ench)).unwrap();
    assert!(s.find_in_hand(P0, &RULE_OF_LAW).is_some());
    assert!(s.object(serpent).unwrap().tapped);
}

#[test]
fn floodtide_serpent_cant_attack_without_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[FLOODTIDE_SERPENT, BEAR_CUB])
        .build();
    let serpent = bf(&s, P0, &FLOODTIDE_SERPENT);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = to_declare_attackers(&s);
    assert!(serpent_attack(&s, serpent, None).is_err());
    // A nonenchantment can't pay it, and other attackers are free.
    assert!(serpent_attack(&s, serpent, Some(bear)).is_err());
    assert!(try_declare_attack(&s, P0, &[bear], P1).is_ok());
}

#[test]
fn floodtide_serpent_needs_your_own_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[FLOODTIDE_SERPENT])
        .battlefield(P1, &[RULE_OF_LAW])
        .build();
    let serpent = bf(&s, P0, &FLOODTIDE_SERPENT);
    let theirs = bf(&s, P1, &RULE_OF_LAW);
    let s = to_declare_attackers(&s);
    assert!(serpent_attack(&s, serpent, Some(theirs)).is_err());
}

// ----- Kraken of the Straits -----

#[test]
fn kraken_of_the_straits_cant_be_blocked_by_small_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[KRAKEN_OF_THE_STRAITS, ISLAND, ISLAND])
        .battlefield(P1, &[FLITTERSTEP_EIDOLON, BEAR_CUB])
        .build();
    let k = bf(&s, P0, &KRAKEN_OF_THE_STRAITS);
    let small = bf(&s, P1, &FLITTERSTEP_EIDOLON);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[k], P1);
    let s = to_declare_blockers(&s);
    // Two Islands: power 1 can't block, power 2 can.
    assert!(try_declare_blocks(&s, P1, &[(small, k)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bear, k)]).is_ok());
}

#[test]
fn kraken_of_the_straits_counts_only_its_controllers_islands() {
    let s = Scenario::new()
        .battlefield(P0, &[KRAKEN_OF_THE_STRAITS, ISLAND])
        .battlefield(P1, &[FLITTERSTEP_EIDOLON, ISLAND, ISLAND, ISLAND])
        .build();
    let k = bf(&s, P0, &KRAKEN_OF_THE_STRAITS);
    let small = bf(&s, P1, &FLITTERSTEP_EIDOLON);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[k], P1);
    let s = to_declare_blockers(&s);
    // One Island: only power 0 or less is shut out.
    assert!(try_declare_blocks(&s, P1, &[(small, k)]).is_ok());
}

#[test]
fn kraken_of_the_straits_without_islands_is_blockable() {
    let s = Scenario::new()
        .battlefield(P0, &[KRAKEN_OF_THE_STRAITS])
        .battlefield(P1, &[FLITTERSTEP_EIDOLON])
        .build();
    let k = bf(&s, P0, &KRAKEN_OF_THE_STRAITS);
    let small = bf(&s, P1, &FLITTERSTEP_EIDOLON);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[k], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(small, k)]).is_ok());
}

// ----- Meletis Astronomer -----

fn astronomer_scenario(top: &[OracleId]) -> GameState {
    Scenario::new()
        .battlefield(P0, &[MELETIS_ASTRONOMER])
        .hand(P0, &[GIANT_GROWTH])
        .library(P0, top)
        .mana(P0, ManaType::Green, 1)
        .build()
}

#[test]
fn meletis_astronomer_takes_an_enchantment_and_bottoms_the_rest() {
    let s = astronomer_scenario(&[BEAR_CUB, CLAUSTROPHOBIA, SWAMP, FOREST]);
    let a = bf(&s, P0, &MELETIS_ASTRONOMER);
    let s = cast_pool(&s, &GIANT_GROWTH, vec![obj(a)]);
    let s = resolve_top(&s);
    let bear = s.player(P0).library[0];
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only an enchantment card"
    );
    let claus = s.player(P0).library[1];
    let s = choose(&s, P0, vec![claus]);
    assert!(s.find_in_hand(P0, &CLAUSTROPHOBIA).is_some());
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp, bear]);
    // The Forest was never looked at.
    assert_eq!(
        s.player(P0)
            .library
            .first()
            .map(|id| s.object(*id).unwrap().card.name.clone()),
        Some("Forest".to_string())
    );
    assert_eq!(s.player(P0).library.len(), 3);
}

#[test]
fn meletis_astronomer_may_take_nothing() {
    let s = astronomer_scenario(&[BEAR_CUB, CLAUSTROPHOBIA, SWAMP, FOREST]);
    let a = bf(&s, P0, &MELETIS_ASTRONOMER);
    let s = cast_pool(&s, &GIANT_GROWTH, vec![obj(a)]);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).hand.len(), 0);
}

// ----- Mindreaver -----

fn mindreaver_with_exiled(top: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[MINDREAVER])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[GIANT_GROWTH])
        .hand(P1, &[SHOCK])
        .library(P1, top)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let m = bf(&s, P0, &MINDREAVER);
    let s = cast_pool(&s, &GIANT_GROWTH, vec![obj(m)]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    // The heroic trigger, then Giant Growth.
    settle(&s)
}

#[test]
fn mindreaver_exiles_three_cards_face_up() {
    let s = mindreaver_with_exiled(&[SHOCK, BEAR_CUB, SWAMP, FOREST]);
    assert_eq!(s.player(P1).library.len(), 1);
    assert_eq!(exiled_owned_by(&s, P1).len(), 3);
}

#[test]
fn mindreaver_counters_a_spell_with_the_same_name() {
    let s = mindreaver_with_exiled(&[SHOCK, BEAR_CUB, SWAMP, FOREST]);
    let m = bf(&s, P0, &MINDREAVER);
    // P1 casts Shock at Mindreaver; P0 sacrifices it to counter the spell.
    let s = act(&s, GameAction::pass(P0));
    let mountain = bf(&s, P1, &MOUNTAIN);
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let s = cast_from(&s, P1, shock, vec![obj(m)], Payment::tap(&[mountain])).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let on_stack = spell_at(&s, 0);
    let i = ability_index(&s, m, "Counter target spell");
    let s = activate(&s, P0, m, i, vec![obj(on_stack)], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
    assert!(s.find_on_battlefield(P0, &MINDREAVER).is_none());
    assert_eq!(life(&s, P0), 20);
}

#[test]
fn mindreaver_cant_counter_a_differently_named_spell() {
    let s = mindreaver_with_exiled(&[BEAR_CUB, SWAMP, FOREST, ISLAND]);
    let m = bf(&s, P0, &MINDREAVER);
    let s = act(&s, GameAction::pass(P0));
    let mountain = bf(&s, P1, &MOUNTAIN);
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let s = cast_from(&s, P1, shock, vec![obj(m)], Payment::tap(&[mountain])).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let on_stack = spell_at(&s, 0);
    let i = ability_index(&s, m, "Counter target spell");
    assert!(activate(&s, P0, m, i, vec![obj(on_stack)], Payment::from_pool()).is_err());
}

// ----- Nullify -----

fn nullify_scenario(
    p1_spell: &OracleId,
    mana: ManaType,
    n: u32,
    target: Option<ObjectId>,
) -> Result<GameState, InvalidAction> {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, std::slice::from_ref(p1_spell))
        .hand(P0, &[NULLIFY])
        .library(P0, &[PLAINS, FOREST])
        .library(P1, &[PLAINS, FOREST])
        .mana(P1, mana, n)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let spell = s.find_in_hand(P1, p1_spell).unwrap();
    let t = match target {
        Some(_) => vec![obj(s.find_on_battlefield(P1, &BEAR_CUB).unwrap())],
        None => vec![],
    };
    let s = cast_from(&s, P1, spell, t, Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let on_stack = spell_at(&s, 0);
    let c = s.find_in_hand(P0, &NULLIFY).unwrap();
    cast_from(&s, P0, c, vec![obj(on_stack)], Payment::from_pool())
}

#[test]
fn nullify_counters_a_creature_spell() {
    let s = nullify_scenario(&BEAR_CUB, ManaType::Green, 2, None).unwrap();
    let s = settle(&s);
    assert_eq!(s.find_all_on_battlefield(P1, &BEAR_CUB).len(), 1);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

#[test]
fn nullify_counters_an_aura_spell() {
    let s = nullify_scenario(&EPHARAS_RADIANCE, ManaType::White, 1, Some(ObjectId(0))).unwrap();
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &EPHARAS_RADIANCE).is_none());
    assert!(s.find_in_graveyard(P1, &EPHARAS_RADIANCE).is_some());
}

#[test]
fn nullify_cant_counter_an_instant() {
    assert!(nullify_scenario(&GIANT_GROWTH, ManaType::Green, 1, Some(ObjectId(0))).is_err());
}

// ----- Retraction Helix -----

#[test]
fn retraction_helix_gives_a_bounce_ability_until_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, ISLAND])
        .hand(P0, &[RETRACTION_HELIX])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let island = bf(&s, P1, &ISLAND);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &RETRACTION_HELIX, vec![obj(mine)]));
    let i = ability_index(&s, mine, "Return target nonland permanent");
    // A land isn't a legal target.
    assert!(activate(&s, P0, mine, i, vec![obj(island)], Payment::default()).is_err());
    let s = resolve_top(&activate(&s, P0, mine, i, vec![obj(theirs)], Payment::default()).unwrap());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(s.object(mine).unwrap().tapped);
}

// ----- Siren of the Fanged Coast -----

fn cast_siren() -> GameState {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[SIREN_OF_THE_FANGED_COAST])
            .battlefield(P1, &[BEAR_CUB]),
        P0,
        "{3}{U}{U}",
    )
    .build();
    resolve_top(&cast(
        &s,
        P0,
        &SIREN_OF_THE_FANGED_COAST,
        vec![],
        Payment::from_pool(),
    ))
}

#[test]
fn siren_of_the_fanged_coast_steals_a_creature_when_tribute_isnt_paid() {
    let s = cast_siren();
    assert!(matches!(
        s.pending,
        Some(Decision::EnterChoice {
            player: P1,
            kind: EnterChoiceKind::Tribute(3),
            ..
        })
    ));
    let s = option(&s, P1, 0);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = choose_targets(&s, P0, vec![obj(bear)]);
    let s = settle(&s);
    assert_eq!(s.object(bear).unwrap().controller, P0);
    let siren = bf(&s, P0, &SIREN_OF_THE_FANGED_COAST);
    assert_eq!((s.power(siren), s.toughness(siren)), (Some(1), Some(1)));
}

#[test]
fn siren_of_the_fanged_coast_with_tribute_is_a_four_four() {
    let s = cast_siren();
    let s = option(&s, P1, 1);
    let s = settle(&s);
    let siren = bf(&s, P0, &SIREN_OF_THE_FANGED_COAST);
    assert_eq!(plus_counters(&s, siren), 3);
    assert_eq!((s.power(siren), s.toughness(siren)), (Some(4), Some(4)));
    assert_eq!(
        bf(&s, P1, &BEAR_CUB),
        s.find_on_battlefield(P1, &BEAR_CUB).unwrap()
    );
}

// ----- Sudden Storm -----

#[test]
fn sudden_storm_taps_and_freezes_two_creatures_and_scries() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .hand(P0, &[SUDDEN_STORM])
        .library(P0, &[ISLAND, SWAMP, FOREST])
        .unknown_library(P1, 6)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(
        &s,
        &SUDDEN_STORM,
        bears.iter().map(|b| obj(*b)).collect(),
    ));
    assert!(bears.iter().all(|b| s.object(*b).unwrap().tapped));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    // P1's next untap step doesn't untap them.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(bears.iter().all(|b| s.object(*b).unwrap().tapped));
}

#[test]
fn sudden_storm_can_have_no_targets_and_just_scries() {
    let s = Scenario::new()
        .hand(P0, &[SUDDEN_STORM])
        .library(P0, &[ISLAND, SWAMP, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast_pool(&s, &SUDDEN_STORM, vec![]));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

#[test]
fn sudden_storm_freezes_an_already_tapped_creature() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[SUDDEN_STORM])
        .library(P0, &[ISLAND, SWAMP, FOREST])
        .unknown_library(P1, 6)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &SUDDEN_STORM, vec![obj(bear)]));
    let s = keep_all(&s);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(s.object(bear).unwrap().tapped);
}

// ----- Thassa's Rebuff -----

fn rebuff_scenario(p1_lands: u32, devotion_permanents: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, devotion_permanents)
        .battlefield(P1, &vec![FOREST; p1_lands as usize])
        .hand(P1, &[BEAR_CUB])
        .hand(P0, &[THASSAS_REBUFF])
        .library(P0, &[PLAINS, FOREST])
        .library(P1, &[PLAINS, FOREST])
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let spell = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let s = cast_from(&s, P1, spell, vec![], Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let on_stack = spell_at(&s, 0);
    let c = s.find_in_hand(P0, &THASSAS_REBUFF).unwrap();
    let s = cast_from(&s, P0, c, vec![obj(on_stack)], Payment::from_pool()).unwrap();
    resolve_top(&s)
}

#[test]
fn thassas_rebuff_counters_unless_the_controller_pays_devotion() {
    // Devotion to blue 2 (Archetype of Imagination's {U}{U}), no lands.
    let s = rebuff_scenario(0, &[ARCHETYPE_OF_IMAGINATION]);
    let s = pay(&s, P1, None);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

#[test]
fn thassas_rebuff_is_paid_with_enough_mana() {
    let s = rebuff_scenario(2, &[ARCHETYPE_OF_IMAGINATION]);
    assert!(s.pending.is_some());
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let s = pay(&s, P1, Some(Payment::tap(&forests)));
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
}

#[test]
fn thassas_rebuff_with_no_devotion_counters_nothing() {
    let s = rebuff_scenario(0, &[]);
    let s = settle(&s);
    // X is 0: it costs nothing to pay, so the spell resolves.
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
}

// ----- Tromokratis -----

#[test]
fn tromokratis_has_hexproof_unless_attacking_or_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[TROMOKRATIS])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[SHOCK])
        .build();
    let t = bf(&s, P0, &TROMOKRATIS);
    assert!(s.has_keyword(t, Keyword::Hexproof));
    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = act(&s, GameAction::pass(P0));
    assert!(try_cast(&s, P1, &SHOCK, vec![obj(t)], Payment::tap(&[mountain])).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[TROMOKRATIS])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[SHOCK])
        .build();
    let t = bf(&s, P0, &TROMOKRATIS);
    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[t], P1);
    assert!(!s.has_keyword(t, Keyword::Hexproof));
    let s = act(&s, GameAction::pass(P0));
    assert!(try_cast(&s, P1, &SHOCK, vec![obj(t)], Payment::tap(&[mountain])).is_ok());
}

#[test]
fn tromokratis_lacks_hexproof_while_blocking() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TROMOKRATIS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let t = bf(&s, P0, &TROMOKRATIS);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[bear], P0);
    let s = to_declare_blockers(&s);
    assert!(s.has_keyword(t, Keyword::Hexproof));
    let s = act(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: t,
                attacker: bear,
            }],
        )
        .build(),
    );
    assert!(!s.has_keyword(t, Keyword::Hexproof));
}

#[test]
fn tromokratis_can_be_blocked_only_by_all_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[TROMOKRATIS])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let t = bf(&s, P0, &TROMOKRATIS);
    let theirs = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[t], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(theirs[0], t)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(theirs[0], t), (theirs[1], t)]).is_ok());
    // Not blocking at all is fine too.
    assert!(try_declare_blocks(&s, P1, &[]).is_ok());
}

#[test]
fn tromokratis_cant_be_blocked_when_a_defender_is_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[TROMOKRATIS])
        .battlefield(P1, &[BEAR_CUB])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .build();
    let t = bf(&s, P0, &TROMOKRATIS);
    let theirs = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let untapped = *theirs
        .iter()
        .find(|b| !s.object(**b).unwrap().tapped)
        .unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[t], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(untapped, t)]).is_err());
}

// ----- Vortex Elemental -----

#[test]
fn vortex_elemental_puts_itself_and_its_blocked_creature_into_libraries() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VORTEX_ELEMENTAL, ISLAND])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let v = bf(&s, P0, &VORTEX_ELEMENTAL);
    let bear = bf(&s, P1, &BEAR_CUB);
    let island = bf(&s, P0, &ISLAND);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[bear], P0);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: v,
                attacker: bear,
            }],
        )
        .build(),
    );
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, v, "Put this creature");
    let s = settle(&activate(&s, P0, v, i, vec![], Payment::tap(&[island])).unwrap());
    assert!(s.find_on_battlefield(P0, &VORTEX_ELEMENTAL).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.player(P0).library.len(), 4);
    assert_eq!(s.player(P1).library.len(), 4);
    assert!(s.player(P0).graveyard.is_empty());
}

#[test]
fn vortex_elemental_alone_just_goes_to_its_owners_library() {
    let s = Scenario::new()
        .battlefield(P0, &[VORTEX_ELEMENTAL, ISLAND, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 3)
        .build();
    let v = bf(&s, P0, &VORTEX_ELEMENTAL);
    let island = bf(&s, P0, &ISLAND);
    let i = ability_index(&s, v, "Put this creature");
    let s = settle(&activate(&s, P0, v, i, vec![], Payment::tap(&[island])).unwrap());
    assert_eq!(s.player(P0).library.len(), 4);
    assert_eq!(s.find_all_on_battlefield(P0, &BEAR_CUB).len(), 1);
    assert_eq!(s.find_all_on_battlefield(P1, &BEAR_CUB).len(), 1);
}

#[test]
fn vortex_elemental_makes_a_creature_block_it() {
    let s = Scenario::new()
        .battlefield(P0, &[VORTEX_ELEMENTAL])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let v = bf(&s, P0, &VORTEX_ELEMENTAL);
    let bear = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, v, "blocks this creature");
    let s = settle(&activate(&s, P0, v, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[v], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bear, v)]).is_ok());
}

// ----- Whelming Wave -----

#[test]
fn whelming_wave_returns_all_creatures_except_sea_monsters() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, KRAKEN_OF_THE_STRAITS])
        .battlefield(P1, &[BEAR_CUB, FLOODTIDE_SERPENT, TROMOKRATIS])
        .hand(P0, &[WHELMING_WAVE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = settle(&cast_pool(&s, &WHELMING_WAVE, vec![]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &KRAKEN_OF_THE_STRAITS).is_some());
    assert!(s.find_on_battlefield(P1, &FLOODTIDE_SERPENT).is_some());
    assert!(s.find_on_battlefield(P1, &TROMOKRATIS).is_some());
}

// Ruling: if Vortex Elemental left before its ability resolves, the creatures
// that were blocking or blocked by it still go to their owners' libraries.
#[test]
fn vortex_elemental_still_moves_its_blocked_creature_after_it_left() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VORTEX_ELEMENTAL, ISLAND])
        .battlefield(P1, &[BEAR_CUB, SWAMP, SWAMP, SWAMP])
        .hand(P1, &[MURDER])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let v = bf(&s, P0, &VORTEX_ELEMENTAL);
    let bear = bf(&s, P1, &BEAR_CUB);
    let island = bf(&s, P0, &ISLAND);
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[bear], P0);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: v,
                attacker: bear,
            }],
        )
        .build(),
    );
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, v, "Put this creature");
    let s = activate(&s, P0, v, i, vec![], Payment::tap(&[island])).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let murder = s.find_in_hand(P1, &MURDER).unwrap();
    let s = cast_from(&s, P1, murder, vec![obj(v)], Payment::tap(&swamps)).unwrap();
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &VORTEX_ELEMENTAL).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.player(P1).library.len(), 4);
}

// Ruling: the triggered ability resolves even if Siren left the battlefield.
#[test]
fn siren_of_the_fanged_coast_steals_even_after_it_left() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[SIREN_OF_THE_FANGED_COAST])
            .hand(P1, &[MURDER])
            .battlefield(P1, &[BEAR_CUB, SWAMP, SWAMP, SWAMP]),
        P0,
        "{3}{U}{U}",
    )
    .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SIREN_OF_THE_FANGED_COAST,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P1, 0);
    let bear = bf(&s, P1, &BEAR_CUB);
    let siren = bf(&s, P0, &SIREN_OF_THE_FANGED_COAST);
    let s = choose_targets(&s, P0, vec![obj(bear)]);
    let s = act(&s, GameAction::pass(P0));
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let murder = s.find_in_hand(P1, &MURDER).unwrap();
    let s = cast_from(&s, P1, murder, vec![obj(siren)], Payment::tap(&swamps)).unwrap();
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P0, &SIREN_OF_THE_FANGED_COAST)
            .is_none()
    );
    assert_eq!(s.object(bear).unwrap().controller, P0);
}
// ----- Arbiter of the Ideal -----

fn arbiter_run(top: &[OracleId]) -> GameState {
    let s = untap_scenario(&[ARBITER_OF_THE_IDEAL])
        .library(P0, top)
        .build();
    let s = run_untap(&s);
    resolve_top(&s)
}

#[test]
fn arbiter_of_the_ideal_puts_a_permanent_in_as_an_enchantment() {
    let s = arbiter_run(&[BEAR_CUB, ISLAND, ISLAND, ISLAND]);
    let s = option(&s, P0, 1);
    let bear = bf(&s, P0, &BEAR_CUB);
    let ch = s.characteristics(bear).unwrap();
    assert!(ch.types.contains(&CardType::Enchantment));
    assert!(ch.types.contains(&CardType::Creature));
    let o = s.object(bear).unwrap();
    assert_eq!(
        o.counters
            .get(&CounterKind::Named("manifestation".into()))
            .copied(),
        Some(1)
    );
}

#[test]
fn arbiter_of_the_ideal_may_leave_it_on_top() {
    let s = arbiter_run(&[BEAR_CUB, ISLAND, ISLAND, ISLAND]);
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert_eq!(s.player(P0).library.len(), 4);
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Bear Cub"
    );
}

#[test]
fn arbiter_of_the_ideal_ignores_other_card_types() {
    let s = arbiter_run(&[GIANT_GROWTH, ISLAND, ISLAND, ISLAND]);
    assert!(s.pending.is_none());
    assert!(find_in_library(&s, P0, &GIANT_GROWTH).is_some());
}

#[test]
fn arbiter_of_the_ideal_puts_a_land_in_too() {
    let s = arbiter_run(&[ISLAND, ISLAND, ISLAND, ISLAND]);
    let s = option(&s, P0, 1);
    let land = s.find_all_on_battlefield(P0, &ISLAND);
    assert_eq!(land.len(), 1);
    assert!(
        s.characteristics(land[0])
            .unwrap()
            .types
            .contains(&CardType::Enchantment)
    );
}
