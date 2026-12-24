//! The Brothers' War (BRO): green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Argothian Opportunist: "When this creature enters, create a tapped
/// Powerstone token."
#[test]
fn argothian_opportunist_makes_a_tapped_powerstone() {
    let s = Scenario::new()
        .hand(P0, &[ARGOTHIAN_OPPORTUNIST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &ARGOTHIAN_OPPORTUNIST,
        vec![],
        Payment::from_pool(),
    )));
    let stone = s.find_on_battlefield_named(P0, "Powerstone Token").unwrap();
    assert!(s.object(stone).unwrap().tapped);
    let c = s.characteristics(stone).unwrap();
    assert!(c.is_token && c.colors.is_empty());
    assert_eq!(c.types, vec![CardType::Artifact]);
}

// ----- Titania, Voice of Gaea ----------------------------------------------

#[test]
fn titania_gains_two_life_once_when_land_cards_go_to_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[TITANIA_VOICE_OF_GAEA, ARGOTH_SANCTUM_OF_NATURE])
        .library(P0, &[FOREST, FOREST, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let titania = s.find_on_battlefield(P0, &TITANIA_VOICE_OF_GAEA).unwrap();
    assert!(s.has_keyword(titania, Keyword::Reach));
    let argoth = s
        .find_on_battlefield(P0, &ARGOTH_SANCTUM_OF_NATURE)
        .unwrap();
    let index = ability_index(&s, argoth, "Create a 2/2");
    let s = activate(&s, P0, argoth, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    // Two land cards milled at once: one trigger.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// Titania and Argoth on the battlefield, `lands` land cards in P0's
/// graveyard, at the beginning of P0's upkeep.
fn titania_upkeep(lands: usize) -> GameState {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Untap)
        .battlefield(
            P0,
            &[TITANIA_VOICE_OF_GAEA, ARGOTH_SANCTUM_OF_NATURE, FOREST],
        )
        .graveyard(P0, &vec![FOREST; lands])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    advance_until(&s, |s| s.turn.step == Step::Upkeep)
}

#[test]
fn titania_melds_with_argoth_in_upkeep_with_four_lands_in_the_graveyard() {
    let s = titania_upkeep(4);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let titania = s.find_on_battlefield(P0, &TITANIA_GAEA_INCARNATE).unwrap();
    assert_eq!(s.find_on_battlefield(P0, &TITANIA_VOICE_OF_GAEA), None);
    assert_eq!(s.find_on_battlefield(P0, &ARGOTH_SANCTUM_OF_NATURE), None);
    // Its enter trigger returns the four Forests tapped.
    let s = resolve_top(&s);
    assert!(s.player(P0).graveyard.is_empty());
    let forests: Vec<&GameObject> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&FOREST))
        .collect();
    assert_eq!(forests.len(), 5);
    assert_eq!(forests.iter().filter(|o| o.tapped).count(), 4);
    // Rule 604.3: as big as the lands its controller controls.
    assert_eq!(s.power(titania), Some(5));
    assert_eq!(s.toughness(titania), Some(5));
}

#[test]
fn titania_does_not_meld_with_three_lands_in_the_graveyard() {
    // Rule 603.4: the intervening "if" doesn't hold.
    let s = titania_upkeep(3);
    assert!(s.stack.is_empty());
}

// ----- Titania, Gaea Incarnate ---------------------------------------------

#[test]
fn titania_gaea_incarnate_animates_a_land_with_four_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[TITANIA_GAEA_INCARNATE, FOREST, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let titania = s.find_on_battlefield(P0, &TITANIA_GAEA_INCARNATE).unwrap();
    for keyword in [
        Keyword::Reach,
        Keyword::Vigilance,
        Keyword::Trample,
        Keyword::Haste,
    ] {
        assert!(s.has_keyword(titania, keyword));
    }
    assert_eq!(s.power(titania), Some(2));
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let index = ability_index(&s, titania, "{3}{G}:");
    let s = activate(
        &s,
        P0,
        titania,
        index,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let land = s.characteristics(forest).unwrap();
    assert!(land.has_type(CardType::Creature) && land.has_type(CardType::Land));
    assert!(land.has_subtype("Elemental"));
    assert_eq!(s.power(forest), Some(4));
    assert_eq!(s.toughness(forest), Some(4));
    assert!(s.has_keyword(forest, Keyword::Haste));
    // Still a land: Titania still counts it.
    assert_eq!(s.power(titania), Some(2));
}

// ----- helpers ---------------------------------------------------------------

/// Resolves the stack until it's empty (no decision may be pending).
fn bro_g_drain(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(
            s.pending.is_none(),
            "a decision is pending: {:?}",
            s.pending
        );
        s = resolve_top(&s);
    }
    s
}

/// The permanents `player` controls with this oracle id.
fn bro_g_count(s: &GameState, player: PlayerId, id: &OracleId) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.oracle_id.as_ref() == Some(id))
        .count()
}

fn bro_g_taps(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(ids.to_vec())],
        ..Payment::from_pool()
    }
}

// ----- Alloy Animist ---------------------------------------------------------

/// "{2}{G}: Until end of turn, target noncreature artifact you control
/// becomes a 4/4 artifact creature."
#[test]
fn alloy_animist_animates_a_noncreature_artifact_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[ALLOY_ANIMIST, RATCHET_BOMB, BEAR_CUB])
        .battlefield(P1, &[RATCHET_BOMB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let animist = s.find_on_battlefield(P0, &ALLOY_ANIMIST).unwrap();
    let bomb = s.find_on_battlefield(P0, &RATCHET_BOMB).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &RATCHET_BOMB).unwrap();
    for bad in [bear, theirs, animist] {
        assert!(
            activate(
                &s,
                P0,
                animist,
                0,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            animist,
            0,
            vec![Target::Object(bomb)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let c = s.characteristics(bomb).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert_eq!((s.power(bomb), s.toughness(bomb)), (Some(4), Some(4)));
}

/// Alloy Animist: "becomes a 4/4 artifact creature" keeps the artifact's
/// other types and subtypes (rule 205.1b; ruling): an artifact land stays
/// a land.
#[test]
fn alloy_animist_keeps_an_artifact_lands_land_type() {
    let s = Scenario::new()
        .battlefield(P0, &[ALLOY_ANIMIST, DARKSTEEL_CITADEL])
        .mana(P0, ManaType::Green, 3)
        .build();
    let animist = s.find_on_battlefield(P0, &ALLOY_ANIMIST).unwrap();
    let citadel = s.find_on_battlefield(P0, &DARKSTEEL_CITADEL).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            animist,
            0,
            vec![Target::Object(citadel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let c = s.characteristics(citadel).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert!(c.has_type(CardType::Land), "still a land");
    assert_eq!((s.power(citadel), s.toughness(citadel)), (Some(4), Some(4)));
}

// ----- Argothian Sprite ------------------------------------------------------

/// "This creature can't be blocked by artifact creatures."
#[test]
fn argothian_sprite_cant_be_blocked_by_artifact_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ARGOTHIAN_SPRITE])
        .battlefield(P1, &[BEAR_CUB, GENE_POLLINATOR])
        .build();
    let sprite = s.find_on_battlefield(P0, &ARGOTHIAN_SPRITE).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let robot = s.find_on_battlefield(P1, &GENE_POLLINATOR).unwrap();
    let s = resolve_top(&attack(&s, P0, &[sprite], P1));
    let bad = GameAction::declare_blockers(
        P1,
        vec![BlockDeclaration {
            blocker: robot,
            attacker: sprite,
        }],
    )
    .build();
    assert!(apply(&s, bad, &ApplyFlags::NONE).is_err());
    let s = block(&s, P1, bear, sprite);
    assert_eq!(s.turn.step, Step::DeclareBlockers);
}

/// "{7}: Put two +1/+1 counters on this creature."
#[test]
fn argothian_sprite_grows_for_seven() {
    let s = Scenario::new()
        .battlefield(P0, &[ARGOTHIAN_SPRITE])
        .mana(P0, ManaType::Green, 7)
        .build();
    let sprite = s.find_on_battlefield(P0, &ARGOTHIAN_SPRITE).unwrap();
    let index = ability_index(&s, sprite, "{7}");
    let s = resolve_top(&activate(&s, P0, sprite, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(sprite), s.toughness(sprite)), (Some(4), Some(4)));
}

// ----- Audacity --------------------------------------------------------------

/// "Enchanted creature gets +2/+0 and has trample. When this Aura is put
/// into a graveyard from the battlefield, draw a card."
#[test]
fn audacity_pumps_and_draws_when_it_goes_to_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[AUDACITY, LIGHTNING_BOLT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AUDACITY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(4));
    assert!(s.has_keyword(bear, Keyword::Trample));
    // Kill the creature: the Aura goes to the graveyard and draws.
    let s = bro_g_drain(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &AUDACITY).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Awaken the Woods ------------------------------------------------------

#[test]
fn awaken_the_woods_makes_x_forest_dryads() {
    let s = Scenario::new()
        .hand(P0, &[AWAKEN_THE_WOODS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &AWAKEN_THE_WOODS,
        vec![],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(bro_g_count(&s, P0, &cards::token_ids::FOREST_DRYAD), 3);
    let dryad = s
        .find_on_battlefield_named(P0, "Forest Dryad Token")
        .unwrap();
    let c = s.characteristics(dryad).unwrap();
    assert!(c.has_type(CardType::Land) && c.has_type(CardType::Creature));
    assert_eq!((s.power(dryad), s.toughness(dryad)), (Some(1), Some(1)));
}

// ----- Blanchwood Prowler ----------------------------------------------------

fn blanchwood_prowler_entered(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[BLANCHWOOD_PROWLER])
        .library(P0, library)
        .mana(P0, ManaType::Green, 2)
        .build();
    resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BLANCHWOOD_PROWLER,
        vec![],
        Payment::from_pool(),
    )))
}

#[test]
fn blanchwood_prowler_takes_a_milled_land_and_gets_no_counter() {
    let s = blanchwood_prowler_entered(&[BEAR_CUB, FOREST, BEAR_CUB, BEAR_CUB]);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let prowler = s.find_on_battlefield(P0, &BLANCHWOOD_PROWLER).unwrap();
    assert_eq!(s.power(prowler), Some(1));
}

#[test]
fn blanchwood_prowler_gets_a_counter_when_you_decline_the_land() {
    let s = blanchwood_prowler_entered(&[BEAR_CUB, FOREST, BEAR_CUB, BEAR_CUB]);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &FOREST).is_none());
    let prowler = s.find_on_battlefield(P0, &BLANCHWOOD_PROWLER).unwrap();
    assert_eq!(s.power(prowler), Some(2));
}

#[test]
fn blanchwood_prowler_gets_a_counter_when_no_land_was_milled() {
    let s = blanchwood_prowler_entered(&[BEAR_CUB, BEAR_CUB, BEAR_CUB, FOREST]);
    assert!(s.pending.is_none());
    let prowler = s.find_on_battlefield(P0, &BLANCHWOOD_PROWLER).unwrap();
    assert_eq!(s.power(prowler), Some(2));
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

// ----- Burrowing Razormaw ----------------------------------------------------

#[test]
fn burrowing_razormaw_mills_four_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BURROWING_RAZORMAW])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST; 6])
        .mana(P0, ManaType::Red, 1)
        .build();
    let razormaw = s.find_on_battlefield(P0, &BURROWING_RAZORMAW).unwrap();
    let s = bro_g_drain(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(razormaw)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 6);
}

// ----- Citanul Stalwart ------------------------------------------------------

/// "{T}, Tap an untapped artifact or creature you control: Add one mana of
/// any color."
#[test]
fn citanul_stalwart_taps_another_artifact_or_creature_for_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[CITANUL_STALWART, BEAR_CUB, RATCHET_BOMB, FOREST])
        .battlefield_tapped(P0, &[ARGOTHIAN_SPRITE])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let stalwart = s.find_on_battlefield(P0, &CITANUL_STALWART).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bomb = s.find_on_battlefield(P0, &RATCHET_BOMB).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let tapped = s.find_on_battlefield(P0, &ARGOTHIAN_SPRITE).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    for bad in [stalwart, forest, tapped, theirs] {
        assert!(
            activate_for_mana(&s, P0, stalwart, 0, bro_g_taps(&[bad]), ManaType::Blue).is_err()
        );
    }
    let a = activate_for_mana(&s, P0, stalwart, 0, bro_g_taps(&[bear]), ManaType::Blue).unwrap();
    assert_eq!(a.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(a.object(stalwart).unwrap().tapped && a.object(bear).unwrap().tapped);
    let b = activate_for_mana(&s, P0, stalwart, 0, bro_g_taps(&[bomb]), ManaType::Red).unwrap();
    assert_eq!(b.player(P0).mana_pool.get(ManaType::Red), 1);
}

// ----- Epic Confrontation ----------------------------------------------------

#[test]
fn epic_confrontation_pumps_and_fights() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[EPIC_CONFRONTATION])
        .mana(P0, ManaType::Green, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // Their creature can't be the first target; yours can't be the second.
    for targets in [
        vec![Target::Object(theirs), Target::Object(theirs)],
        vec![Target::Object(mine), Target::Object(mine)],
    ] {
        assert!(try_cast(&s, P0, &EPIC_CONFRONTATION, targets, Payment::from_pool()).is_err());
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &EPIC_CONFRONTATION,
        vec![Target::Object(mine), Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(3), Some(4)));
    assert_eq!(s.object(mine).unwrap().damage, 2);
}

// ----- Fade from History -----------------------------------------------------

#[test]
fn fade_from_history_gives_bears_to_artifact_or_enchantment_controllers() {
    let s = Scenario::new()
        .battlefield(P0, &[RATCHET_BOMB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FADE_FROM_HISTORY])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FADE_FROM_HISTORY,
        vec![],
        Payment::from_pool(),
    ));
    let bear = cards::token_ids::BEAR_2_2_GREEN;
    assert_eq!(bro_g_count(&s, P0, &bear), 1);
    assert_eq!(bro_g_count(&s, P1, &bear), 0);
    assert!(s.find_in_graveyard(P0, &RATCHET_BOMB).is_some());
}

#[test]
fn fade_from_history_gives_both_players_a_bear_and_destroys_every_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[RATCHET_BOMB])
        .battlefield(P1, &[RATCHET_BOMB, GENE_POLLINATOR])
        .hand(P0, &[FADE_FROM_HISTORY])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FADE_FROM_HISTORY,
        vec![],
        Payment::from_pool(),
    ));
    let bear = cards::token_ids::BEAR_2_2_GREEN;
    assert_eq!(bro_g_count(&s, P0, &bear), 1);
    assert_eq!(bro_g_count(&s, P1, &bear), 1);
    assert!(s.find_on_battlefield(P1, &RATCHET_BOMB).is_none());
    assert!(s.find_on_battlefield(P1, &GENE_POLLINATOR).is_none());
}

// ----- Fallaji Excavation ----------------------------------------------------

#[test]
fn fallaji_excavation_makes_three_tapped_powerstones_and_gains_three() {
    let s = Scenario::new()
        .hand(P0, &[FALLAJI_EXCAVATION])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FALLAJI_EXCAVATION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(bro_g_count(&s, P0, &cards::token_ids::POWERSTONE), 3);
    for o in s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&cards::token_ids::POWERSTONE))
    {
        assert!(o.tapped);
    }
    assert_eq!(s.player(P0).life, 23);
}

// ----- Fog of War ------------------------------------------------------------

/// Gains 1 life per creature (all of them), and creatures with power 3 or
/// less deal no combat damage this turn: the 4-power one does.
#[test]
fn fog_of_war_gains_life_and_prevents_small_creatures_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BURROWING_RAZORMAW, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FOG_OF_WAR])
        .mana(P0, ManaType::Green, 3)
        .build();
    let razormaw = s.find_on_battlefield(P0, &BURROWING_RAZORMAW).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &FOG_OF_WAR, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 23);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = advance_until(&attack(&s, P0, &[razormaw, bear], P1), |s| {
        s.turn.step == Step::EndOfCombat
    });
    assert_eq!(s.player(P1).life, 16, "only the 4-power creature hit");
}

// ----- Gaea's Courser --------------------------------------------------------

fn gaeas_courser_attack(creature_cards: usize) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GAEAS_COURSER])
        .graveyard(P0, &vec![BEAR_CUB; creature_cards])
        .library(P0, &[FOREST, FOREST])
        .build();
    let courser = s.find_on_battlefield(P0, &GAEAS_COURSER).unwrap();
    attack(&s, P0, &[courser], P1)
}

#[test]
fn gaeas_courser_draws_with_three_creature_cards_in_your_graveyard() {
    let s = gaeas_courser_attack(3);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn gaeas_courser_does_nothing_with_two_creature_cards_in_your_graveyard() {
    // Rule 603.4: the intervening "if" doesn't hold, so it never triggers.
    let s = gaeas_courser_attack(2);
    assert!(s.stack.is_empty());
}

// ----- Gaea's Gift -----------------------------------------------------------

#[test]
fn gaeas_gift_counters_and_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GAEAS_GIFT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GAEAS_GIFT,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &GAEAS_GIFT,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(mine), Some(3));
    for k in [
        Keyword::Reach,
        Keyword::Trample,
        Keyword::Hexproof,
        Keyword::Indestructible,
    ] {
        assert!(s.has_keyword(mine, k), "{k:?}");
    }
}

// ----- Gnarlroot Pallbearer --------------------------------------------------

#[test]
fn gnarlroot_pallbearer_pumps_by_creature_cards_in_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[GNARLROOT_PALLBEARER])
        .graveyard(P0, &[BEAR_CUB, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 6)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GNARLROOT_PALLBEARER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    let big = s.find_on_battlefield(P0, &GNARLROOT_PALLBEARER).unwrap();
    assert!(s.has_keyword(big, Keyword::Trample));
}

// ----- Gwenna, Eyes of Gaea --------------------------------------------------

fn gwenna_pays(id: ObjectId, mana: Vec<ManaType>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::ManaCombination {
            source: id,
            ability: 0,
            mana,
        }],
        ..Payment::default()
    }
}

/// Her mana can pay for creature spells only.
#[test]
fn gwenna_mana_pays_only_for_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[GWENNA_EYES_OF_GAEA])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BEAR_CUB, LIGHTNING_BOLT])
        .build();
    let gwenna = s.find_on_battlefield(P0, &GWENNA_EYES_OF_GAEA).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = activate(
        &s,
        P0,
        gwenna,
        0,
        vec![],
        gwenna_pays(gwenna, vec![ManaType::Red, ManaType::Green]),
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "not a creature spell"
    );
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// "Whenever you cast a creature spell with power 5 or greater, put a +1/+1
/// counter on Gwenna and untap it."
#[test]
fn gwenna_grows_and_untaps_for_a_big_creature_spell_only() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GWENNA_EYES_OF_GAEA])
        .hand(P0, &[SHIVAN_DRAGON, BEAR_CUB])
        .mana(P0, ManaType::Red, 6)
        .mana(P0, ManaType::Green, 2)
        .build();
    let gwenna = s.find_on_battlefield(P0, &GWENNA_EYES_OF_GAEA).unwrap();
    let small = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(small.stack.len(), 1, "power 2: no trigger");
    let s = cast(&s, P0, &SHIVAN_DRAGON, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.power(gwenna), Some(3));
    assert!(!s.object(gwenna).unwrap().tapped);
}

// ----- Hoarding Recluse ------------------------------------------------------

fn hoarding_recluse_dies() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[HOARDING_RECLUSE])
        .hand(P0, &[LIGHTNING_BOLT])
        .graveyard(P1, &[BEAR_CUB])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let recluse = s.find_on_battlefield(P0, &HOARDING_RECLUSE).unwrap();
    assert!(s.has_keyword(recluse, Keyword::Reach) && s.has_keyword(recluse, Keyword::Deathtouch));
    // 3 damage kills the 2/3.
    cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(recluse)],
        Payment::from_pool(),
    )
}

#[test]
fn hoarding_recluse_puts_a_graveyard_card_on_the_bottom_of_its_owners_library() {
    let s = resolve_top(&hoarding_recluse_dies());
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
    let bottom = *s.player(P1).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.oracle_id, Some(BEAR_CUB));
}

/// "Up to one other": it can't target itself, and may target nothing.
#[test]
fn hoarding_recluse_cant_target_itself_and_may_target_nothing() {
    let s = resolve_top(&hoarding_recluse_dies());
    let itself = s.find_in_graveyard(P0, &HOARDING_RECLUSE).unwrap();
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(itself)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err());
    let s = choose_targets(&s, P0, vec![Target::Unchosen]);
    let s = bro_g_drain(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

// ----- Perimeter Patrol ------------------------------------------------------

#[test]
fn perimeter_patrol_gets_plus_one_power_when_an_artifact_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[PERIMETER_PATROL])
        .hand(P0, &[RATCHET_BOMB, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let patrol = s.find_on_battlefield(P0, &PERIMETER_PATROL).unwrap();
    // A nonartifact creature doesn't count.
    let s = bro_g_drain(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.power(patrol), Some(3));
    let s = bro_g_drain(&cast(&s, P0, &RATCHET_BOMB, vec![], Payment::from_pool()));
    assert_eq!(s.power(patrol), Some(4));
}

// ----- Sarinth Steelseeker ---------------------------------------------------

fn sarinth_artifact_enters(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[SARINTH_STEELSEEKER])
        .hand(P0, &[RATCHET_BOMB])
        .library(P0, library)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &RATCHET_BOMB,
        vec![],
        Payment::from_pool(),
    )))
}

#[test]
fn sarinth_steelseeker_puts_a_land_on_top_into_your_hand() {
    let s = sarinth_artifact_enters(&[FOREST, BEAR_CUB]);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn sarinth_steelseeker_may_bin_a_land_you_declined() {
    let s = sarinth_artifact_enters(&[FOREST, BEAR_CUB]);
    let s = choose(&s, P0, vec![]);
    let binned = option(&s, P0, 1);
    assert!(binned.find_in_graveyard(P0, &FOREST).is_some());
    let kept = option(&s, P0, 0);
    assert!(kept.find_in_graveyard(P0, &FOREST).is_none());
    assert_eq!(kept.player(P0).library.len(), 2);
}

#[test]
fn sarinth_steelseeker_may_bin_a_nonland_top_card() {
    let s = sarinth_artifact_enters(&[BEAR_CUB, FOREST]);
    let binned = option(&s, P0, 1);
    assert!(binned.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(binned.find_in_hand(P0, &BEAR_CUB).is_none());
}

// ----- Shoot Down ------------------------------------------------------------

#[test]
fn shoot_down_exiles_an_artifact_or_a_flyer_but_not_a_ground_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[RATCHET_BOMB, SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[SHOOT_DOWN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bomb = s.find_on_battlefield(P1, &RATCHET_BOMB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SHOOT_DOWN,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let a = resolve_top(&cast(
        &s,
        P0,
        &SHOOT_DOWN,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(a.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(a.find_in_graveyard(P1, &SERRA_ANGEL).is_none(), "exiled");
    let b = resolve_top(&cast(
        &s,
        P0,
        &SHOOT_DOWN,
        vec![Target::Object(bomb)],
        Payment::from_pool(),
    ));
    assert!(b.find_on_battlefield(P1, &RATCHET_BOMB).is_none());
}

// ----- Tawnos's Tinkering ----------------------------------------------------

#[test]
fn tawnoss_tinkering_animates_a_land() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[TAWNOSS_TINKERING])
        .mana(P0, ManaType::Green, 4)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TAWNOSS_TINKERING,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAWNOSS_TINKERING,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    let c = s.characteristics(forest).unwrap();
    assert!(c.has_type(CardType::Land) && c.has_type(CardType::Creature));
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(2), Some(2)));
    assert!(!s.object(forest).unwrap().tapped);
}

#[test]
fn tawnoss_tinkering_on_a_creature_just_counters_and_untaps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[TAWNOSS_TINKERING])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAWNOSS_TINKERING,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(!s.object(bear).unwrap().tapped);
}

#[test]
fn tawnoss_tinkering_makes_an_artifact_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[RATCHET_BOMB])
        .hand(P0, &[TAWNOSS_TINKERING])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bomb = s.find_on_battlefield(P0, &RATCHET_BOMB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAWNOSS_TINKERING,
        vec![Target::Object(bomb)],
        Payment::from_pool(),
    ));
    let c = s.characteristics(bomb).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert_eq!(s.power(bomb), Some(2));
}

// ----- Teething Wurmlet ------------------------------------------------------

#[test]
fn teething_wurmlet_has_deathtouch_with_three_artifacts() {
    let two = Scenario::new()
        .battlefield(P0, &[TEETHING_WURMLET, RATCHET_BOMB, RATCHET_BOMB])
        .build();
    let wurmlet = two.find_on_battlefield(P0, &TEETHING_WURMLET).unwrap();
    assert!(!two.has_keyword(wurmlet, Keyword::Deathtouch));
    let three = Scenario::new()
        .battlefield(
            P0,
            &[TEETHING_WURMLET, RATCHET_BOMB, RATCHET_BOMB, RATCHET_BOMB],
        )
        .build();
    let wurmlet = three.find_on_battlefield(P0, &TEETHING_WURMLET).unwrap();
    assert!(three.has_keyword(wurmlet, Keyword::Deathtouch));
}

/// A life each artifact, but the counter only the first time each turn.
#[test]
fn teething_wurmlet_grows_only_the_first_time_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[TEETHING_WURMLET])
        .hand(P0, &[RATCHET_BOMB, RATCHET_BOMB])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let wurmlet = s.find_on_battlefield(P0, &TEETHING_WURMLET).unwrap();
    let s = bro_g_drain(&cast(&s, P0, &RATCHET_BOMB, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.power(wurmlet), Some(2));
    let s = bro_g_drain(&cast(&s, P0, &RATCHET_BOMB, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.power(wurmlet), Some(2));
}

// ----- Titania's Command -----------------------------------------------------

fn titanias_command(s: &GameState, modes: Vec<usize>, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand(P0, &TITANIAS_COMMAND).unwrap();
    resolve_top(&act(
        s,
        GameAction::cast(P0, card)
            .modes(modes)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
    ))
}

fn titanias_command_position() -> Scenario {
    Scenario::new()
        .hand(P0, &[TITANIAS_COMMAND])
        .mana(P0, ManaType::Green, 6)
}

/// Exile target player's graveyard, gaining 1 life per card; and search for
/// up to two lands onto the battlefield tapped.
#[test]
fn titanias_command_exiles_a_graveyard_and_fetches_two_lands() {
    let s = titanias_command_position()
        .graveyard(P1, &[BEAR_CUB, BEAR_CUB, FOREST])
        .library(P0, &[FOREST, FOREST, FOREST, BEAR_CUB])
        .build();
    let s = titanias_command(&s, vec![0, 1], vec![Target::Player(P1)]);
    assert_eq!(s.player(P0).life, 23);
    assert!(s.player(P1).graveyard.is_empty());
    // The search asks which lands.
    let candidates: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id == Some(FOREST))
        .collect();
    let s = choose(&s, P0, candidates[..2].to_vec());
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert_eq!(forests.len(), 2);
    for f in forests {
        assert!(s.object(f).unwrap().tapped);
    }
}

/// Two bears, then two +1/+1 counters on each creature you control (the
/// new bears too, as the modes are followed in printed order).
#[test]
fn titanias_command_makes_bears_and_pumps_every_creature() {
    let s = titanias_command_position()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = titanias_command(&s, vec![2, 3], vec![]);
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.power(theirs), Some(2), "only yours");
    let bears: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&cards::token_ids::BEAR_2_2_GREEN))
        .map(|o| o.id)
        .collect();
    assert_eq!(bears.len(), 2);
    for b in bears {
        assert_eq!(s.power(b), Some(4));
    }
}

// ----- Tomakul Honor Guard ---------------------------------------------------

#[test]
fn tomakul_honor_guard_has_ward_two() {
    let s = Scenario::new()
        .battlefield(P0, &[TOMAKUL_HONOR_GUARD])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let guard = s.find_on_battlefield(P0, &TOMAKUL_HONOR_GUARD).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(guard)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the Bolt and the ward trigger");
    // Unpaid, the Bolt is countered.
    let s = resolve_top(&s);
    let s = resolve_top(&pay(&s, P1, None));
    assert!(s.find_on_battlefield(P0, &TOMAKUL_HONOR_GUARD).is_some());
}

// ----- Wasteful Harvest ------------------------------------------------------

#[test]
fn wasteful_harvest_mills_five_and_takes_a_permanent_card() {
    let s = Scenario::new()
        .hand(P0, &[WASTEFUL_HARVEST])
        .library(
            P0,
            &[
                LIGHTNING_BOLT,
                BEAR_CUB,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                FOREST,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WASTEFUL_HARVEST,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).library.len(), 1);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    // A nonpermanent card isn't offered.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bolt]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}
