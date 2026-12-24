//! Behaviour tests for the green Final Fantasy (FIN) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::cards::{token, token_ids};
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn cast0(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, P0, card, targets, Payment::from_pool())
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Answers a pending choice of targets for a trigger, if there is one.
fn trigger_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    match &s.pending {
        Some(Decision::TriggerTargets { player, .. }) => choose_targets(s, *player, targets),
        _ => s.clone(),
    }
}

/// Answers a pending "put on the bottom in any order" with the order offered.
fn keep_order(s: &GameState) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(s, *player, cards.clone()),
        _ => s.clone(),
    }
}

/// Resolves everything on the stack, declining every "up to" choice of
/// objects that comes up.
fn settle_declining(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::ChooseObjects { .. },
                ..
            }) => choose(&s, *player, vec![]),
            Some(other) => panic!("unexpected decision {other:?}"),
            None => resolve_top(&s),
        };
    }
    s
}

/// Resolves everything on the stack (and answers nothing).
fn settle(s: &GameState) -> GameState {
    advance_until(s, |s| s.stack.is_empty() && s.pending.is_none())
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn damage(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).unwrap().damage
}

fn bird(power_token: &OracleId) -> CardDefinition {
    token(power_token).unwrap()
}

/// A Realm Reborn: other permanents you control have "{T}: Add one mana of
/// any color" (not the Enchantment itself, not the opponent's).
#[test]
fn a_realm_reborn_gives_other_permanents_mana_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[A_REALM_REBORN, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let is_mana = |a: &Ability| matches!(a, Ability::Activated(a) if a.mana_ability);
    let realm = bf(&s, P0, &A_REALM_REBORN);
    assert!(!s.abilities_of(realm).iter().any(is_mana));
    let opposing = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(!s.abilities_of(opposing).iter().any(is_mana));
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = s.abilities_of(bear).iter().position(is_mana).unwrap();
    let s = activate_for_mana(&s, P0, bear, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(s.object(bear).unwrap().tapped);
}

/// Airship Crash destroys an artifact, an enchantment or a creature with
/// flying, but not a creature without flying; cycling {2} draws.
#[test]
fn airship_crash_destroys_artifacts_enchantments_and_flyers() {
    let position = || {
        Scenario::new()
            .battlefield(P1, &[SOL_RING, A_REALM_REBORN, SERRA_ANGEL, BEAR_CUB])
            .hand(P0, &[AIRSHIP_CRASH])
            .mana(P0, ManaType::Green, 3)
            .library(P0, &[FOREST])
            .build()
    };
    let s = position();
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &AIRSHIP_CRASH,
            vec![obj(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    for (card, _) in [(SOL_RING, ()), (A_REALM_REBORN, ()), (SERRA_ANGEL, ())] {
        let s = position();
        let target = bf(&s, P1, &card);
        let s = resolve_top(&cast0(&s, &AIRSHIP_CRASH, vec![obj(target)]));
        assert!(s.find_on_battlefield(P1, &card).is_none());
    }
    // Cycling {2}.
    let s = Scenario::new()
        .hand(P0, &[AIRSHIP_CRASH])
        .mana(P0, ManaType::Green, 2)
        .library(P0, &[FOREST])
        .build();
    let crash = s.find_in_hand(P0, &AIRSHIP_CRASH).unwrap();
    let i = ability_index(&s, crash, "cycling");
    let s = resolve_top(&activate(&s, P0, crash, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &AIRSHIP_CRASH).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Balamb T-Rexaur: gain 3 life as it enters; Forestcycling {2} finds a
/// Forest card (not a Mountain).
#[test]
fn balamb_t_rexaur_gains_life_and_forestcycles() {
    let s = Scenario::new()
        .hand(P0, &[BALAMB_T_REXAUR])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = settle(&cast0(&s, &BALAMB_T_REXAUR, vec![]));
    assert_eq!(s.player(P0).life, 23);
    let rex = bf(&s, P0, &BALAMB_T_REXAUR);
    assert!(s.has_keyword(rex, Keyword::Trample));

    let s = Scenario::new()
        .hand(P0, &[BALAMB_T_REXAUR])
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let rex = s.find_in_hand(P0, &BALAMB_T_REXAUR).unwrap();
    let i = ability_index(&s, rex, "cycling");
    let s = resolve_top(&activate(&s, P0, rex, i, vec![], Payment::from_pool()).unwrap());
    let forest = s.player(P0).library[1];
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_none());
}

/// Bartz and Boko: costs {1} less per Bird; each *other* Bird deals damage
/// equal to its own power to the target creature.
#[test]
fn bartz_and_boko_birds_deal_damage() {
    let position = || {
        Scenario::new()
            .permanent(P0, bird(&token_ids::BIRD_2_2_GREEN))
            .permanent(P0, bird(&token_ids::BIRD_3_3_WHITE_FLYING))
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[BALAMB_T_REXAUR])
            .hand(P0, &[BARTZ_AND_BOKO])
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    let s = position();
    let rex = bf(&s, P1, &BALAMB_T_REXAUR);
    let s = resolve_top(&cast0(&s, &BARTZ_AND_BOKO, vec![]));
    let s = trigger_targets(&s, vec![obj(rex)]);
    let s = settle(&s);
    // 2 + 3 = 5 damage: Bartz (power 4) and the Bear Cub don't deal any.
    assert_eq!(damage(&s, rex), 5);
    assert!(s.find_on_battlefield(P1, &BALAMB_T_REXAUR).is_some());

    // Without the Birds it costs all five mana.
    let s = Scenario::new()
        .hand(P0, &[BARTZ_AND_BOKO])
        .mana(P0, ManaType::Green, 4)
        .build();
    assert!(try_cast(&s, P0, &BARTZ_AND_BOKO, vec![], Payment::from_pool()).is_err());
}

/// Blitzball Shot: +3/+3 and trample until end of turn.
#[test]
fn blitzball_shot_pumps_and_grants_trample() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BLITZBALL_SHOT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast0(&s, &BLITZBALL_SHOT, vec![obj(bear)]));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(5)));
    assert!(s.has_keyword(bear, Keyword::Trample));
}

/// Cactuar returns to its owner's hand at the beginning of your end step
/// unless it entered this turn.
#[test]
fn cactuar_returns_unless_it_entered_this_turn() {
    let s = Scenario::new().battlefield(P0, &[CACTUAR]).build();
    let s = resolve_top(&advance_until(&s, |s| s.turn.step == Step::End));
    assert!(s.find_in_hand(P0, &CACTUAR).is_some());

    let s = Scenario::new()
        .hand(P0, &[CACTUAR])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast0(&s, &CACTUAR, vec![]));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty(), "it entered this turn: no trigger");
    assert!(s.find_on_battlefield(P0, &CACTUAR).is_some());
}

/// Chocobo Racetrack: landfall makes a 2/2 Bird that grows with landfall.
#[test]
fn chocobo_racetrack_makes_birds() {
    let s = Scenario::new()
        .battlefield(P0, &[CHOCOBO_RACETRACK])
        .hand(P0, &[FOREST, MOUNTAIN])
        .build();
    let s = settle(&play_land(&s, P0, &FOREST));
    let bird = s.find_on_battlefield_named(P0, "Bird Token").unwrap();
    assert_eq!((s.power(bird), s.toughness(bird)), (Some(2), Some(2)));
    // The second land triggers the Racetrack again and the Bird.
    let s = settle(&play_land(
        &Scenario::new()
            .battlefield(P0, &[CHOCOBO_RACETRACK])
            .permanent(P0, bird_token())
            .hand(P0, &[FOREST])
            .build(),
        P0,
        &FOREST,
    ));
    let birds = s.find_all_on_battlefield(P0, &token_ids::BIRD_2_2_GREEN);
    assert_eq!(birds.len(), 2);
    let mut powers: Vec<_> = birds.iter().map(|b| s.power(*b).unwrap()).collect();
    powers.sort();
    // The old Bird got +1/+0 from its own landfall; the new one is fresh.
    assert_eq!(powers, vec![2, 3]);
}

fn bird_token() -> CardDefinition {
    token(&token_ids::BIRD_2_2_GREEN).unwrap()
}

fn lore(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::lore())
}

fn cast_modes(
    s: &GameState,
    card: &OracleId,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .modes(modes)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Clash of the Eikons: one or more of fight, remove a lore counter (no
/// chapter trigger), put a lore counter (chapter trigger).
#[test]
fn clash_of_the_eikons_modes() {
    let position = |lore_counters: u32| {
        Scenario::new()
            .battlefield(P0, &[HILL_GIANT, THE_CLONE_SAGA])
            .counters(P0, &THE_CLONE_SAGA, CounterKind::lore(), lore_counters)
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[CLASH_OF_THE_EIKONS])
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = position(0);
    let giant = bf(&s, P0, &HILL_GIANT);
    let bear = bf(&s, P1, &BEAR_CUB);
    let saga = bf(&s, P0, &THE_CLONE_SAGA);
    // Fight.
    let fought = resolve_top(
        &cast_modes(
            &s,
            &CLASH_OF_THE_EIKONS,
            vec![0],
            vec![obj(giant), obj(bear)],
        )
        .unwrap(),
    );
    assert!(fought.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(damage(&fought, giant), 2);
    // Remove a lore counter: 2 -> 1, no chapter ability triggers.
    let s2 = position(1);
    let saga2 = bf(&s2, P0, &THE_CLONE_SAGA);
    assert_eq!(lore(&s2, saga2), 2);
    let removed =
        resolve_top(&cast_modes(&s2, &CLASH_OF_THE_EIKONS, vec![1], vec![obj(saga2)]).unwrap());
    assert_eq!(lore(&removed, saga2), 1);
    assert!(removed.stack.is_empty() && removed.pending.is_none());
    // Put a lore counter: a chapter ability triggers.
    let put = resolve_top(&cast_modes(&s, &CLASH_OF_THE_EIKONS, vec![2], vec![obj(saga)]).unwrap());
    assert_eq!(lore(&put, saga), 2);
    assert!(
        !put.stack.is_empty() || put.pending.is_some(),
        "chapter II triggered"
    );
    // Two modes at once: fight and put a lore counter.
    let both = resolve_top(
        &cast_modes(
            &s,
            &CLASH_OF_THE_EIKONS,
            vec![0, 2],
            vec![obj(giant), obj(bear), obj(saga)],
        )
        .unwrap(),
    );
    assert!(both.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(lore(&both, saga), 2);
    // At least one mode; the fight needs a creature of the opponent's.
    assert!(cast_modes(&s, &CLASH_OF_THE_EIKONS, vec![], vec![]).is_err());
    assert!(
        cast_modes(
            &s,
            &CLASH_OF_THE_EIKONS,
            vec![0],
            vec![obj(giant), obj(giant)]
        )
        .is_err()
    );
}

/// Coliseum Behemoth: as it enters, choose to destroy an artifact or
/// enchantment, or to draw a card.
#[test]
fn coliseum_behemoth_chooses_a_mode() {
    let position = || {
        Scenario::new()
            .battlefield(P1, &[SOL_RING, BEAR_CUB])
            .hand(P0, &[COLISEUM_BEHEMOTH])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Green, 7)
            .build()
    };
    let s = resolve_top(&cast0(&position(), &COLISEUM_BEHEMOTH, vec![]));
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let s = option(&s, P0, 1);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());

    let s = resolve_top(&cast0(&position(), &COLISEUM_BEHEMOTH, vec![]));
    let s = option(&s, P0, 0);
    let ring = bf(&s, P1, &SOL_RING);
    let bear = bf(&s, P1, &BEAR_CUB);
    // A creature isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle(&choose_targets(&s, P0, vec![obj(ring)]));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_in_hand(P0, &FOREST).is_none());
}

/// Commune with Beavers: take an artifact, creature or land card from the
/// top three (not an instant); the rest go to the bottom.
#[test]
fn commune_with_beavers_takes_one_of_three() {
    let position = || {
        Scenario::new()
            .hand(P0, &[COMMUNE_WITH_BEAVERS])
            .library(P0, &[SHOCK, BEAR_CUB, SOL_RING, FOREST])
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = resolve_top(&cast0(&position(), &COMMUNE_WITH_BEAVERS, vec![]));
    let candidates: Vec<_> = s.player(P0).library[..3].to_vec();
    let sol = s.player(P0).library[2];
    assert!(candidates.contains(&sol));
    let s = keep_order(&choose(&s, P0, vec![sol]));
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
    // The Forest wasn't among the top three and stays on top of... the
    // bottom cards are the two passed over: the top card is the Forest.
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Forest"
    );

    // Declining leaves all three cards on the bottom.
    let s = resolve_top(&cast0(&position(), &COMMUNE_WITH_BEAVERS, vec![]));
    let s = keep_order(&choose(&s, P0, vec![]));
    assert!(s.pending.is_none());
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 4);
}

/// Diamond Weapon costs {1} less for each permanent card in your graveyard
/// and prevents combat damage dealt to it (other damage isn't prevented).
#[test]
fn diamond_weapon_costs_less_and_prevents_combat_damage() {
    let position = |mana: u32| {
        Scenario::new()
            .hand(P0, &[DIAMOND_WEAPON])
            .graveyard(P0, &[BEAR_CUB, SOL_RING, FOREST, SHOCK])
            .mana(P0, ManaType::Green, mana)
            .build()
    };
    // {7}{G}{G} minus three permanent cards (the Shock isn't one).
    assert!(
        try_cast(
            &position(5),
            P0,
            &DIAMOND_WEAPON,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast0(&position(6), &DIAMOND_WEAPON, vec![]));
    let weapon = bf(&s, P0, &DIAMOND_WEAPON);
    assert!(s.has_keyword(weapon, Keyword::Reach));
    assert_eq!((s.power(weapon), s.toughness(weapon)), (Some(8), Some(8)));

    // Combat damage to it is prevented; the blocked attacker dies.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[DIAMOND_WEAPON])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let weapon = bf(&s, P1, &DIAMOND_WEAPON);
    let attacking = advance_until(&attack(&s, P0, &[bears], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = advance_until(&block(&attacking, P1, weapon, bears), |s| {
        s.turn.step == Step::PostcombatMain
    });
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(damage(&s, weapon), 0);

    // Noncombat damage isn't prevented.
    let s = Scenario::new()
        .battlefield(P1, &[DIAMOND_WEAPON])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let weapon = bf(&s, P1, &DIAMOND_WEAPON);
    let s = resolve_top(&cast0(&s, &SHOCK, vec![obj(weapon)]));
    assert_eq!(damage(&s, weapon), 2);
}

/// Galuf's Final Act: +1/+0, and when it dies, +1/+1 counters equal to its
/// power on up to one target creature (none if no target is chosen).
#[test]
fn galufs_final_act_passes_on_counters_when_it_dies() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
            .hand(P0, &[GALUFS_FINAL_ACT, SHOCK])
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let kill_the_bears = |with_target: bool| {
        let s = position();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let cub = bf(&s, P0, &BEAR_CUB);
        let s = resolve_top(&cast0(&s, &GALUFS_FINAL_ACT, vec![obj(bears)]));
        assert_eq!(s.power(bears), Some(3));
        let s = resolve_top(&cast0(&s, &SHOCK, vec![obj(bears)]));
        assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
        let targets = if with_target { vec![obj(cub)] } else { vec![] };
        let s = settle(&choose_targets(&s, P0, targets));
        assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
        plus_counters(&s, cub)
    };
    // Its power as it last existed: 2 + 1.
    assert_eq!(kill_the_bears(true), 3);
    assert_eq!(kill_the_bears(false), 0);
}

/// Gigantoad gets +2/+2 only while you control seven or more lands.
#[test]
fn gigantoad_grows_with_seven_lands() {
    let position = |lands: usize| {
        Scenario::new()
            .battlefield(P0, &[GIGANTOAD])
            .battlefield(P0, &vec![FOREST; lands])
            .battlefield(P1, &[FOREST; 7])
            .build()
    };
    let s = position(6);
    let toad = bf(&s, P0, &GIGANTOAD);
    assert_eq!((s.power(toad), s.toughness(toad)), (Some(4), Some(4)));
    let s = position(7);
    let toad = bf(&s, P0, &GIGANTOAD);
    assert_eq!((s.power(toad), s.toughness(toad)), (Some(6), Some(6)));
}

/// Goobbue Gardener: {T}: Add {G}.
#[test]
fn goobbue_gardener_taps_for_green() {
    let s = Scenario::new().battlefield(P0, &[GOOBBUE_GARDENER]).build();
    let gardener = bf(&s, P0, &GOOBBUE_GARDENER);
    let s = act(&s, GameAction::activate(P0, gardener, 0).build());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert!(s.object(gardener).unwrap().tapped);
}

/// Gran Pulse Ochu: deathtouch; {8}: +1/+1 for each permanent card in your
/// graveyard.
#[test]
fn gran_pulse_ochu_pumps_per_permanent_card() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAN_PULSE_OCHU])
        .graveyard(P0, &[BEAR_CUB, SOL_RING, FOREST, SHOCK])
        .graveyard(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 8)
        .build();
    let ochu = bf(&s, P0, &GRAN_PULSE_OCHU);
    assert!(s.has_keyword(ochu, Keyword::Deathtouch));
    let i = ability_index(&s, ochu, "{8}");
    let s = resolve_top(&activate(&s, P0, ochu, i, vec![], Payment::from_pool()).unwrap());
    // Three of your permanent cards: not the Shock, not the opponent's.
    assert_eq!((s.power(ochu), s.toughness(ochu)), (Some(4), Some(4)));
}

/// Gysahl Greens: a 2/2 Bird that grows with landfall; flashback {6}{G}.
#[test]
fn gysahl_greens_makes_a_bird_and_has_flashback() {
    let s = Scenario::new()
        .hand(P0, &[GYSAHL_GREENS, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast0(&s, &GYSAHL_GREENS, vec![]));
    let bird = s.find_on_battlefield_named(P0, "Bird Token").unwrap();
    assert_eq!((s.power(bird), s.toughness(bird)), (Some(2), Some(2)));
    // Landfall: +1/+0 until end of turn.
    let s = settle(&play_land(&s, P0, &FOREST));
    assert_eq!(s.power(bird), Some(3));

    // Flashback {6}{G}: exiled afterwards.
    let s = Scenario::new()
        .graveyard(P0, &[GYSAHL_GREENS])
        .mana(P0, ManaType::Green, 7)
        .build();
    let greens = s.find_in_graveyard(P0, &GYSAHL_GREENS).unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, greens, vec![], payment).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Bird Token").is_some());
    assert!(s.find_in_graveyard(P0, &GYSAHL_GREENS).is_none());
}

/// Makes the library card `id` a Town named `name` (there is no Town in the
/// card store used by these tests; a Forest with the subtype stands in).
fn make_town(s: &mut GameState, id: ObjectId, name: &str) {
    let mut card = (*s.object(id).unwrap().card).clone();
    card.name = name.to_string();
    card.supertypes.clear();
    card.subtypes = vec!["Town".to_string()];
    s.object_mut(id).unwrap().card = std::sync::Arc::new(card);
}

/// Jumbo Cactuar: +9999/+0 whenever it attacks.
#[test]
fn jumbo_cactuar_gets_9999_power_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[JUMBO_CACTUAR])
        .build();
    let cactuar = bf(&s, P0, &JUMBO_CACTUAR);
    assert_eq!(s.power(cactuar), Some(1));
    let s = resolve_top(&attack(&s, P0, &[cactuar], P1));
    assert_eq!(
        (s.power(cactuar), s.toughness(cactuar)),
        (Some(10000), Some(7))
    );
}

/// Loporrit Scout: +1/+1 when another creature *you* control enters, not
/// for an opponent's and not for itself.
#[test]
fn loporrit_scout_grows_when_your_other_creatures_enter() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, LOPORRIT_SCOUT])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast0(&s, &LOPORRIT_SCOUT, vec![]));
    let scout = bf(&s, P0, &LOPORRIT_SCOUT);
    assert_eq!(s.power(scout), Some(3), "it didn't trigger for itself");
    let s = settle(&cast0(&s, &GRIZZLY_BEARS, vec![]));
    let s = settle(&s);
    assert_eq!((s.power(scout), s.toughness(scout)), (Some(4), Some(3)));

    let s = Scenario::new()
        .battlefield(P0, &[LOPORRIT_SCOUT])
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let scout = bf(&s, P0, &LOPORRIT_SCOUT);
    let s = settle(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.power(scout), Some(3));
}

/// Prishe's Wanderings: a basic land card or a Town card comes in tapped,
/// and a +1/+1 counter goes on a creature you control.
#[test]
fn prishes_wanderings_fetches_a_basic_land_or_town() {
    let position = || {
        let mut s = Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[PRISHES_WANDERINGS])
            .library(P0, &[FOREST, FOREST, BEAR_CUB])
            .mana(P0, ManaType::Green, 3)
            .build();
        let town = s.player(P0).library[1];
        make_town(&mut s, town, "Test Town");
        s
    };
    for (index, name) in [(0, "Forest"), (1, "Test Town")] {
        let s = position();
        let bear = bf(&s, P0, &BEAR_CUB);
        let pick = s.player(P0).library[index];
        let s = resolve_top(&cast0(&s, &PRISHES_WANDERINGS, vec![]));
        // The creature card can't be chosen.
        let creature = s.player(P0).library[2];
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![creature]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
        let s = choose(&s, P0, vec![pick]);
        let s = settle(&trigger_targets(&s, vec![obj(bear)]));
        let land = s.find_on_battlefield_named(P0, name).unwrap();
        assert!(s.object(land).unwrap().tapped);
        assert_eq!(plus_counters(&s, bear), 1);
    }
}

/// Reach the Horizon: up to two basic land and/or Town cards with
/// different names, tapped.
#[test]
fn reach_the_horizon_needs_different_names() {
    let position = || {
        let mut s = Scenario::new()
            .hand(P0, &[REACH_THE_HORIZON])
            .library(P0, &[FOREST, FOREST, FOREST, BEAR_CUB])
            .mana(P0, ManaType::Green, 4)
            .build();
        let town = s.player(P0).library[2];
        make_town(&mut s, town, "Town A");
        s
    };
    let s = resolve_top(&cast0(&position(), &REACH_THE_HORIZON, vec![]));
    let lib = s.player(P0).library.clone();
    let try_choose = |cards: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: cards,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(try_choose(vec![lib[0], lib[1]]).is_err(), "two Forests");
    assert!(try_choose(vec![lib[2], lib[3]]).is_err(), "a creature card");
    let s = choose(&s, P0, vec![lib[0], lib[2]]);
    for name in ["Forest", "Town A"] {
        let land = s.find_on_battlefield_named(P0, name).unwrap();
        assert!(s.object(land).unwrap().tapped);
    }
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Ride the Shoopuf: landfall puts a counter on a creature you control;
/// {5}{G}{G} makes it a 7/7 Beast creature in addition to an enchantment.
#[test]
fn ride_the_shoopuf_counters_and_animates() {
    let s = Scenario::new()
        .battlefield(P0, &[RIDE_THE_SHOOPUF, BEAR_CUB])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Green, 7)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let shoopuf = bf(&s, P0, &RIDE_THE_SHOOPUF);
    let s = settle(&trigger_targets(
        &play_land(&s, P0, &FOREST),
        vec![obj(bear)],
    ));
    assert_eq!(plus_counters(&s, bear), 1);
    let i = ability_index(&s, shoopuf, "{5}{G}{G}");
    let s = resolve_top(&activate(&s, P0, shoopuf, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(shoopuf), s.toughness(shoopuf)), (Some(7), Some(7)));
    let def = s.characteristics(shoopuf).unwrap();
    assert!(def.has_subtype("Beast"));
    assert!(def.types.contains(&CardType::Creature));
    assert!(def.types.contains(&CardType::Enchantment));
}

/// Rydia's Return: creatures you control get +3/+3 (only yours), or up to
/// two permanent cards come back (not an instant).
#[test]
fn rydias_return_modes() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .graveyard(P0, &[BEAR_CUB, SOL_RING, FOREST, SHOCK])
            .hand(P0, &[RYDIAS_RETURN])
            .mana(P0, ManaType::Green, 5)
            .build()
    };
    let s = position();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &RYDIAS_RETURN,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.power(mine), Some(5));
    assert_eq!(s.power(theirs), Some(2));

    let s = position();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let try_return = |targets: Vec<Target>| {
        let card = s.find_in_hand(P0, &RYDIAS_RETURN).unwrap();
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets)
                .mode(1)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_return(vec![obj(ring), obj(cub), obj(forest)]).is_err());
    assert!(try_return(vec![obj(shock)]).is_err(), "an instant card");
    let s = resolve_top(&try_return(vec![obj(ring), obj(cub)]).unwrap());
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Sazh Katzroy: as it enters you may fetch a Bird or basic land card; when
/// it attacks, a counter goes on a creature and that creature's counters
/// are doubled.
#[test]
fn sazh_katzroy_fetches_and_doubles_counters() {
    let position = || {
        Scenario::new()
            .hand(P0, &[SAZH_KATZROY])
            .library(P0, &[SHOCK, SAZHS_CHOCOBO, MOUNTAIN, BEAR_CUB])
            .mana(P0, ManaType::Green, 4)
            .build()
    };
    let s = resolve_top(&resolve_top(&cast0(&position(), &SAZH_KATZROY, vec![])));
    assert!(s.pending.is_some(), "asks whether to search");
    let s = option(&s, P0, 1);
    // Only the Bird and the basic land are candidates.
    let lib = s.player(P0).library.clone();
    let try_choose = |id: ObjectId| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![id],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(try_choose(lib[0]).is_err(), "an instant");
    assert!(try_choose(lib[3]).is_err(), "a nonbird creature");
    let s = choose(&s, P0, vec![lib[1]]);
    assert!(s.find_in_hand(P0, &SAZHS_CHOCOBO).is_some());
    let s = resolve_top(&resolve_top(&cast0(&position(), &SAZH_KATZROY, vec![])));
    let s = option(&s, P0, 0);
    assert!(s.player(P0).hand.is_empty());

    // Attack: 0 counters -> 1 -> 2; 1 counter -> 2 -> 4.
    let position = |counters: u32| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[SAZH_KATZROY, BEAR_CUB])
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, counters)
            .build()
    };
    for (before, after) in [(0, 2), (1, 4)] {
        let s = position(before);
        let sazh = bf(&s, P0, &SAZH_KATZROY);
        let cub = bf(&s, P0, &BEAR_CUB);
        let s = attack(&s, P0, &[sazh], P1);
        let s = settle(&trigger_targets(&s, vec![obj(cub)]));
        assert_eq!(plus_counters(&s, cub), after);
    }
}

/// Sazh's Chocobo: landfall puts a +1/+1 counter on it.
#[test]
fn sazhs_chocobo_grows_with_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[SAZHS_CHOCOBO])
        .hand(P0, &[FOREST])
        .build();
    let chocobo = bf(&s, P0, &SAZHS_CHOCOBO);
    assert_eq!((s.power(chocobo), s.toughness(chocobo)), (Some(0), Some(1)));
    let s = settle(&play_land(&s, P0, &FOREST));
    assert_eq!((s.power(chocobo), s.toughness(chocobo)), (Some(1), Some(2)));
}

/// Torgal, A Fine Hound: your first Human creature spell each turn enters
/// with a +1/+1 counter for each Dog and/or Wolf you control; the second,
/// and non-Humans, get none.
#[test]
fn torgal_adds_counters_to_the_first_human_spell() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[TORGAL_A_FINE_HOUND, SUMMON_FENRIR])
            .hand(P0, &[TOWN_GREETER, TOWN_GREETER, GRIZZLY_BEARS])
            .library(P0, &[FOREST; 8])
            .mana(P0, ManaType::Green, 6)
            .build()
    };
    let s = position();
    let greeters: Vec<_> = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Town Greeter")
        .collect();
    // Torgal and Summon: Fenrir are both Wolves: two counters.
    let s =
        settle_declining(&cast_from(&s, P0, greeters[0], vec![], Payment::from_pool()).unwrap());
    let first = bf(&s, P0, &TOWN_GREETER);
    assert_eq!(plus_counters(&s, first), 2);
    // The second Human spell this turn gets none.
    let s =
        settle_declining(&cast_from(&s, P0, greeters[1], vec![], Payment::from_pool()).unwrap());
    let second = s
        .find_all_on_battlefield(P0, &TOWN_GREETER)
        .into_iter()
        .find(|id| *id != first)
        .unwrap();
    assert_eq!(plus_counters(&s, second), 0);
    // A non-Human creature spell doesn't trigger it.
    let s = position();
    let s = settle(&cast0(&s, &GRIZZLY_BEARS, vec![]));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(plus_counters(&s, bears), 0);
    // {T}: Add one mana of any color.
    let s = position();
    let torgal = bf(&s, P0, &TORGAL_A_FINE_HOUND);
    let i = s
        .abilities_of(torgal)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate_for_mana(&s, P0, torgal, i, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Torgal: the number of Dogs and Wolves is counted as the trigger resolves
/// (rule 608.2h: the effect it creates is fixed then), not as the creature
/// enters: Torgal dying in between still leaves two counters.
#[test]
fn torgal_counts_dogs_and_wolves_as_its_trigger_resolves() {
    let s = Scenario::new()
        .battlefield(P0, &[TORGAL_A_FINE_HOUND, SUMMON_FENRIR])
        .hand(P0, &[TOWN_GREETER, LIGHTNING_BOLT])
        .library(P0, &[FOREST; 8])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let torgal = bf(&s, P0, &TORGAL_A_FINE_HOUND);
    let s = cast(&s, P0, &TOWN_GREETER, vec![], Payment::from_pool());
    // Torgal's trigger resolves with two Wolves; then Torgal dies before
    // Town Greeter resolves.
    let s = resolve_top(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(torgal)],
        Payment::from_pool(),
    ));
    assert!(s.object(torgal).is_none(), "Torgal died");
    let s = settle_declining(&s);
    let greeter = bf(&s, P0, &TOWN_GREETER);
    assert_eq!(plus_counters(&s, greeter), 2);
}

/// Town Greeter: mill four; you may put a land card from among them into
/// your hand; a Town card gains 2 life.
#[test]
fn town_greeter_mills_and_takes_a_land() {
    let position = || {
        let mut s = Scenario::new()
            .hand(P0, &[TOWN_GREETER])
            .library(P0, &[SHOCK, FOREST, FOREST, BEAR_CUB, FOREST])
            .mana(P0, ManaType::Green, 2)
            .build();
        let town = s.player(P0).library[2];
        make_town(&mut s, town, "Test Town");
        s
    };
    let cast_it = || resolve_top(&resolve_top(&cast0(&position(), &TOWN_GREETER, vec![])));
    // A Town: land in hand and 2 life.
    let s = cast_it();
    let lib = s.player(P0).library.clone();
    let _ = lib;
    let in_gy = |s: &GameState, name: &str| {
        s.player(P0)
            .graveyard
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.name == name)
    };
    assert_eq!(s.player(P0).library.len(), 1);
    let town = in_gy(&s, "Test Town").unwrap();
    let s2 = choose(&s, P0, vec![town]);
    assert!(s2.find_in_hand_named(P0, "Test Town").is_some());
    assert_eq!(s2.player(P0).life, 22);
    // A basic land: in hand, no life.
    let forest = in_gy(&s, "Forest").unwrap();
    let s3 = choose(&s, P0, vec![forest]);
    assert!(s3.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s3.player(P0).life, 20);
    // Not a nonland card.
    let shock = in_gy(&s, "Shock").unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![shock]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // Declining.
    let s4 = choose(&s, P0, vec![]);
    assert!(s4.player(P0).hand.is_empty());
    assert_eq!(s4.player(P0).life, 20);
}

/// Tifa Lockhart: landfall doubles her power until end of turn.
#[test]
fn tifa_lockhart_doubles_power_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[TIFA_LOCKHART])
        .hand(P0, &[FOREST])
        .build();
    let tifa = bf(&s, P0, &TIFA_LOCKHART);
    assert!(s.has_keyword(tifa, Keyword::Trample));
    let s = settle(&play_land(&s, P0, &FOREST));
    assert_eq!((s.power(tifa), s.toughness(tifa)), (Some(2), Some(2)));
}

/// The Earth Crystal: green spells cost {1} less, +1/+1 counters on your
/// creatures are doubled, and {4}{G}{G}, {T} distributes two counters.
#[test]
fn the_earth_crystal_reduces_costs_and_doubles_counters() {
    // Cost reduction: Grizzly Bears ({1}{G}) for {G}; Hill Giant ({3}{R})
    // isn't green.
    let s = Scenario::new()
        .battlefield(P0, &[THE_EARTH_CRYSTAL])
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Red, 3)
        .build();
    assert!(try_cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[THE_EARTH_CRYSTAL])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast0(&s, &GRIZZLY_BEARS, vec![]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());

    // Doubling: a landfall counter on Sazh's Chocobo becomes two; the
    // opponent's creature doesn't get doubled counters.
    let s = Scenario::new()
        .battlefield(P0, &[THE_EARTH_CRYSTAL, SAZHS_CHOCOBO])
        .battlefield(P1, &[SAZHS_CHOCOBO])
        .hand(P0, &[FOREST])
        .build();
    let mine = bf(&s, P0, &SAZHS_CHOCOBO);
    let theirs = bf(&s, P1, &SAZHS_CHOCOBO);
    let s = settle(&play_land(&s, P0, &FOREST));
    assert_eq!(plus_counters(&s, mine), 2);
    assert_eq!(plus_counters(&s, theirs), 0);

    // {4}{G}{G}, {T}: two counters on one creature (doubled to four), or
    // one each on two creatures (two each).
    let position = || {
        Scenario::new()
            .battlefield(P0, &[THE_EARTH_CRYSTAL, BEAR_CUB, GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 6)
            .build()
    };
    let s = position();
    let crystal = bf(&s, P0, &THE_EARTH_CRYSTAL);
    let cub = bf(&s, P0, &BEAR_CUB);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, crystal, "Distribute");
    let one = resolve_top(
        &activate(
            &s,
            P0,
            crystal,
            i,
            vec![obj(cub), obj(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&one, cub), 4);
    let two = resolve_top(
        &activate(
            &s,
            P0,
            crystal,
            i,
            vec![obj(cub), obj(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&two, cub), 2);
    assert_eq!(plus_counters(&two, bears), 2);
    // At least one target, at most two, all yours.
    assert!(activate(&s, P0, crystal, i, vec![], Payment::from_pool()).is_err());
}

/// Advances to the next precombat main phase of the active player, where
/// a Saga gets its lore counter and its chapter ability triggers.
fn to_next_main(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::PrecombatMain && (!s.stack.is_empty() || s.pending.is_some())
    })
}

/// Summon: Fat Chocobo: chapter I makes a Bird; chapters II-IV give your
/// creatures trample (those on the battlefield as it resolves); a Saga
/// creature, it is sacrificed after IV.
#[test]
fn summon_fat_chocobo_chapters() {
    let s = Scenario::new()
        .hand(P0, &[SUMMON_FAT_CHOCOBO])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast0(&s, &SUMMON_FAT_CHOCOBO, vec![])));
    let saga = bf(&s, P0, &SUMMON_FAT_CHOCOBO);
    assert_eq!((s.power(saga), s.toughness(saga)), (Some(4), Some(4)));
    let bird = s.find_on_battlefield_named(P0, "Bird Token").unwrap();
    assert_eq!((s.power(bird), s.toughness(bird)), (Some(2), Some(2)));

    // Chapter II: your creatures gain trample; an opponent's don't.
    let s = Scenario::new()
        .step(Step::Draw)
        .turn(3)
        .battlefield(P0, &[SUMMON_FAT_CHOCOBO, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let saga = bf(&s, P0, &SUMMON_FAT_CHOCOBO);
    let cub = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_next_main(&s);
    assert_eq!(lore(&s, saga), 2);
    let s = resolve_top(&s);
    assert!(s.has_keyword(cub, Keyword::Trample));
    assert!(s.has_keyword(saga, Keyword::Trample));
    assert!(!s.has_keyword(theirs, Keyword::Trample));

    // After chapter IV it is sacrificed.
    let s = Scenario::new()
        .step(Step::Draw)
        .turn(3)
        .battlefield(P0, &[SUMMON_FAT_CHOCOBO])
        .counters(P0, &SUMMON_FAT_CHOCOBO, CounterKind::lore(), 2)
        .build();
    let s = resolve_top(&to_next_main(&s));
    assert!(s.find_in_graveyard(P0, &SUMMON_FAT_CHOCOBO).is_some());
}

/// Summon: Fenrir: I fetches a basic land tapped; II gives your next
/// creature spell this turn an extra counter; III draws if you control a
/// creature with the greatest power (ties included, over all creatures).
#[test]
fn summon_fenrir_chapters() {
    // I
    let s = Scenario::new()
        .hand(P0, &[SUMMON_FENRIR])
        .library(P0, &[SHOCK, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast0(&s, &SUMMON_FENRIR, vec![])));
    let forest = s.player(P0).library[1];
    let s = choose(&s, P0, vec![forest]);
    let land = bf(&s, P0, &FOREST);
    assert!(s.object(land).unwrap().tapped);

    // II: the next creature spell this turn enters with a counter, the
    // one after it doesn't.
    let s = Scenario::new()
        .step(Step::Draw)
        .turn(3)
        .battlefield(P0, &[SUMMON_FENRIR])
        .hand(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .library(P0, &[FOREST; 3])
        .build();
    let s = resolve_top(&to_next_main(&s));
    let s = {
        let mut s = s;
        s.player_mut(P0).mana_pool.add(ManaType::Green, 4);
        s
    };
    let first = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast_from(&s, P0, first, vec![], Payment::from_pool()).unwrap());
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    assert_eq!(bears.len(), 1);
    assert_eq!(plus_counters(&s, bears[0]), 1);
    let second = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast_from(&s, P0, second, vec![], Payment::from_pool()).unwrap());
    let plain = s
        .find_all_on_battlefield(P0, &GRIZZLY_BEARS)
        .into_iter()
        .find(|id| *id != bears[0])
        .unwrap();
    assert_eq!(plus_counters(&s, plain), 0);

    // III: draw only when your greatest power is at least everyone's.
    let draws = |opponent: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::Draw)
            .turn(3)
            .battlefield(P0, &[SUMMON_FENRIR])
            .counters(P0, &SUMMON_FENRIR, CounterKind::lore(), 1)
            .battlefield(P1, opponent)
            .library(P0, &[FOREST, FOREST])
            .build();
        let before = s.player(P0).hand.len();
        let s = resolve_top(&to_next_main(&s));
        s.player(P0).hand.len() - before
    };
    // Fenrir is a 3/2: a lesser creature draws, a tie draws, a bigger one
    // doesn't (the baseline is the turn's own draw).
    let baseline = draws(&[SHIVAN_DRAGON]);
    assert_eq!(draws(&[BEAR_CUB]), baseline + 1);
    assert_eq!(
        draws(&[HILL_GIANT]),
        baseline + 1,
        "tied for the greatest power"
    );
}

/// Summon: Titan: I mills five; II returns every land card from your
/// graveyard tapped; III gives another target creature you control trample
/// and +X/+X for X lands you control. It's a 7/7 with reach and trample.
#[test]
fn summon_titan_chapters() {
    // I
    let s = Scenario::new()
        .hand(P0, &[SUMMON_TITAN])
        .library(P0, &[FOREST; 7])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast0(&s, &SUMMON_TITAN, vec![])));
    let titan = bf(&s, P0, &SUMMON_TITAN);
    assert_eq!(s.player(P0).graveyard.len(), 5);
    assert_eq!((s.power(titan), s.toughness(titan)), (Some(7), Some(7)));
    assert!(s.has_keyword(titan, Keyword::Reach) && s.has_keyword(titan, Keyword::Trample));

    // II
    let s = Scenario::new()
        .step(Step::Draw)
        .turn(3)
        .battlefield(P0, &[SUMMON_TITAN])
        .graveyard(P0, &[FOREST, MOUNTAIN, BEAR_CUB, SHOCK])
        .graveyard(P1, &[FOREST])
        .build();
    let s = resolve_top(&to_next_main(&s));
    assert_eq!(s.find_all_on_battlefield(P0, &FOREST).len(), 1);
    let mountain = bf(&s, P0, &MOUNTAIN);
    assert!(s.object(mountain).unwrap().tapped);
    assert!(s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());

    // III: X is the number of lands you control as it resolves.
    let s = Scenario::new()
        .step(Step::Draw)
        .turn(3)
        .battlefield(P0, &[SUMMON_TITAN, BEAR_CUB, FOREST, FOREST, MOUNTAIN])
        .counters(P0, &SUMMON_TITAN, CounterKind::lore(), 1)
        .battlefield(P1, &[FOREST])
        .build();
    let titan = bf(&s, P0, &SUMMON_TITAN);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = to_next_main(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(titan)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(cub)]));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(5), Some(5)));
    assert!(s.has_keyword(cub, Keyword::Trample));
}

/// Sidequest: Raise a Chocobo: makes a Bird as it enters; at the beginning
/// of your first main phase with four or more Birds it transforms into
/// Black Chocobo, which fetches a land and pumps Birds on landfall.
#[test]
fn sidequest_raise_a_chocobo_transforms_with_four_birds() {
    let s = Scenario::new()
        .hand(P0, &[SIDEQUEST_RAISE_A_CHOCOBO_BLACK_CHOCOBO])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast0(
        &s,
        &SIDEQUEST_RAISE_A_CHOCOBO_BLACK_CHOCOBO,
        vec![],
    )));
    let bird = s.find_on_battlefield_named(P0, "Bird Token").unwrap();
    assert_eq!((s.power(bird), s.toughness(bird)), (Some(2), Some(2)));

    let position = |birds: usize| {
        Scenario::new()
            .step(Step::Draw)
            .turn(3)
            .battlefield(P0, &[SIDEQUEST_RAISE_A_CHOCOBO_BLACK_CHOCOBO])
            .permanent(P0, token(&token_ids::BIRD_2_2_GREEN).unwrap())
            .permanent(P0, token(&token_ids::BIRD_2_2_GREEN).unwrap())
            .permanent(P0, token(&token_ids::BIRD_2_2_GREEN).unwrap())
            .battlefield(P0, &vec![SAZHS_CHOCOBO; birds - 3])
            .library(P0, &[FOREST, MOUNTAIN, FOREST])
            .build()
    };
    // Three Birds: nothing happens at the beginning of the main phase.
    let s = advance_until(&position(3), |s| {
        s.turn.step == Step::PrecombatMain && s.pending.is_none()
    });
    assert!(s.stack.is_empty());
    let quest = bf(&s, P0, &SIDEQUEST_RAISE_A_CHOCOBO_BLACK_CHOCOBO);
    assert_eq!(face_name(&s, quest), "Sidequest: Raise a Chocobo");

    // Four Birds: it transforms, and Black Chocobo fetches a land tapped.
    let s = advance_until(&position(4), |s| {
        s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let quest = bf(&s, P0, &SIDEQUEST_RAISE_A_CHOCOBO_BLACK_CHOCOBO);
    assert_eq!(face_name(&s, quest), "Black Chocobo");
    assert_eq!((s.power(quest), s.toughness(quest)), (Some(2), Some(2)));
    let s = resolve_top(&s);
    let mountain = s.player(P0).library[1];
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.object(bf(&s, P0, &MOUNTAIN)).unwrap().tapped);

    // Landfall: Birds you control get +1/+0 (Black Chocobo is a Bird too).
    let s = settle(&play_land(
        &Scenario::new()
            .battlefield_transformed(P0, &[SIDEQUEST_RAISE_A_CHOCOBO_BLACK_CHOCOBO])
            .permanent(P0, token(&token_ids::BIRD_2_2_GREEN).unwrap())
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[SAZHS_CHOCOBO])
            .hand(P0, &[FOREST])
            .build(),
        P0,
        &FOREST,
    ));
    let quest = bf(&s, P0, &SIDEQUEST_RAISE_A_CHOCOBO_BLACK_CHOCOBO);
    assert_eq!(s.power(quest), Some(3));
    let token_bird = s.find_on_battlefield_named(P0, "Bird Token").unwrap();
    assert_eq!(s.power(token_bird), Some(4), "its own landfall too");
    assert_eq!(s.power(bf(&s, P0, &BEAR_CUB)), Some(2));
    assert_eq!(s.power(bf(&s, P1, &SAZHS_CHOCOBO)), Some(0));
}

/// Summon: Fenrir III needs you to control a creature: bounced in response
/// (you control none), it doesn't draw even against only 0-power creatures.
#[test]
fn summon_fenrir_iii_without_a_creature_doesnt_draw() {
    let s = Scenario::new()
        .step(Step::Draw)
        .turn(3)
        .battlefield(P0, &[SUMMON_FENRIR])
        .counters(P0, &SUMMON_FENRIR, CounterKind::lore(), 1)
        .battlefield(P1, &[WALL_OF_STONE])
        .hand(P0, &[UNSUMMON])
        .library(P0, &[FOREST, FOREST])
        .build();
    let fenrir = bf(&s, P0, &SUMMON_FENRIR);
    let s = to_next_main(&s);
    let hand = s.player(P0).hand.len();
    let s = {
        let mut s = s;
        s.player_mut(P0).mana_pool.add(ManaType::Blue, 1);
        s
    };
    let unsummon = s.find_in_hand(P0, &UNSUMMON).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            unsummon,
            vec![Target::Object(fenrir)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &SUMMON_FENRIR).is_some());
    let s = resolve_top(&s);
    // Unsummon left the hand and Fenrir came back: no card drawn.
    assert_eq!(s.player(P0).hand.len(), hand);
}

// ----- Esper Origins // Summon: Esper Maduin ----------------------------------

/// "Surveil 2. You gain 2 life." Cast from the hand, it stays a sorcery and
/// goes to the graveyard.
#[test]
fn esper_origins_from_hand_surveils_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[ESPER_ORIGINS_SUMMON_ESPER_MADUIN])
        .library(P0, &[FOREST, BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ESPER_ORIGINS_SUMMON_ESPER_MADUIN,
        vec![],
        Payment::from_pool(),
    ));
    let s = keep_all(&s);
    assert_eq!(s.player(P0).life, 22);
    assert!(
        s.find_in_graveyard(P0, &ESPER_ORIGINS_SUMMON_ESPER_MADUIN)
            .is_some()
    );
    assert!(
        s.find_on_battlefield(P0, &ESPER_ORIGINS_SUMMON_ESPER_MADUIN)
            .is_none()
    );
}

/// "If this spell was cast from a graveyard, exile it, then put it onto the
/// battlefield transformed under its owner's control with a finality
/// counter on it." Flashback {3}{G}. The Saga enters with its lore counter
/// too, and chapter I reveals the top card: a permanent card goes to the
/// hand.
#[test]
fn esper_origins_flashed_back_becomes_summon_esper_maduin() {
    let s = Scenario::new()
        .graveyard(P0, &[ESPER_ORIGINS_SUMMON_ESPER_MADUIN])
        .library(P0, &[BEAR_CUB, FOREST, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 4)
        .build();
    let card = s
        .find_in_graveyard(P0, &ESPER_ORIGINS_SUMMON_ESPER_MADUIN)
        .unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    let s = keep_all(&s);
    assert_eq!(s.player(P0).life, 22);
    let maduin = s
        .find_on_battlefield(P0, &ESPER_ORIGINS_SUMMON_ESPER_MADUIN)
        .expect("entered transformed");
    assert_eq!(face_name(&s, maduin), "Summon: Esper Maduin");
    let counters = &s.object(maduin).unwrap().counters;
    assert_eq!(counters.get(&CounterKind::finality()), Some(&1));
    assert_eq!(counters.get(&CounterKind::lore()), Some(&1));
    assert_eq!(s.power(maduin), Some(4));
    assert!(s.exile.is_empty() && s.player(P0).graveyard.is_empty());
    // Chapter I: the top card (Bear Cub) is a permanent card.
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Chapter I with a nonpermanent card on top leaves it there.
#[test]
fn summon_esper_maduin_chapter_one_keeps_a_nonpermanent_card_on_top() {
    let s = Scenario::new()
        .graveyard(P0, &[ESPER_ORIGINS_SUMMON_ESPER_MADUIN])
        .library(P0, &[LIGHTNING_BOLT, FOREST, BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let card = s
        .find_in_graveyard(P0, &ESPER_ORIGINS_SUMMON_ESPER_MADUIN)
        .unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    let s = resolve_top(&keep_all(&s));
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// The Saga back face at lore 1, then its precombat main phases: "II — Add
/// {G}{G}." and "III — Other creatures you control get +2/+2 and gain
/// trample until end of turn."
#[test]
fn summon_esper_maduin_adds_mana_then_pumps_the_team() {
    let back = cards::card(&ESPER_ORIGINS_SUMMON_ESPER_MADUIN)
        .unwrap()
        .turned_over()
        .unwrap();
    let s = Scenario::new()
        .permanent(P0, back)
        .battlefield(P0, &[BEAR_CUB])
        .step(Step::Draw)
        .build();
    let s = act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1));
    assert_eq!(s.turn.step, Step::PrecombatMain);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);

    let s = Scenario::new()
        .permanent(
            P0,
            cards::card(&ESPER_ORIGINS_SUMMON_ESPER_MADUIN)
                .unwrap()
                .turned_over()
                .unwrap(),
        )
        .counters(
            P0,
            &ESPER_ORIGINS_SUMMON_ESPER_MADUIN,
            CounterKind::lore(),
            1,
        )
        .battlefield(P0, &[BEAR_CUB])
        .step(Step::Draw)
        .build();
    let maduin_2 = s
        .find_on_battlefield(P0, &ESPER_ORIGINS_SUMMON_ESPER_MADUIN)
        .unwrap();
    let bear_2 = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1)));
    assert_eq!(s.power(bear_2), Some(4));
    assert_eq!(s.toughness(bear_2), Some(4));
    assert!(s.has_keyword(bear_2, Keyword::Trample));
    // Not itself ("other"); then it's sacrificed after chapter III.
    assert!(s.object(maduin_2).is_none());
    assert!(
        s.find_in_graveyard(P0, &ESPER_ORIGINS_SUMMON_ESPER_MADUIN)
            .is_some()
    );
}

/// A permanent with "Landfall — whenever a land you control enters, you
/// gain 1 life" and "whenever a creature you control enters, you gain 1
/// life".
fn enter_watcher() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("watcher"), "Watcher", "{1}")
        .with_ability(Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
            vec![],
            Effect::gain_life(1),
        ))
        .with_ability(Ability::triggered(
            Trigger::enters(ObjectFilter::creature().you_control()),
            vec![],
            Effect::gain_life(1),
        ))
}

/// Quina, Qu Gourmet: tokens we create come with a Frog; sacrificing a
/// Frog grows Quina.
#[test]
fn quina_adds_a_frog_and_eats_it() {
    let maker = CardDefinition::sorcery(OracleId::new("maker"), "Maker", "{0}").spell(
        vec![],
        Effect::CreateTokens {
            player: PlayerRef::Controller,
            token: Box::new(CardDefinition::creature_token(
                "Soldier",
                &[],
                &["Soldier"],
                1,
                1,
            )),
            count: Amount::Fixed(2),
            tapped: false,
            counters: vec![],
            attached_to: None,
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[QUINA_QU_GOURMET])
        .card_in_hand(P0, maker)
        .mana(P0, ManaType::Green, 2)
        .build();
    let quina = s.find_on_battlefield(P0, &QUINA_QU_GOURMET).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("maker"),
        vec![],
        Payment::from_pool(),
    ));
    let named = |s: &GameState, name: &str| -> Vec<ObjectId> {
        s.permanents_controlled_by(P0)
            .into_iter()
            .filter(|id| s.object(*id).unwrap().card.name == name)
            .collect()
    };
    assert_eq!(named(&s, "Soldier Token").len(), 2);
    let frogs = named(&s, "Frog Token");
    assert_eq!(frogs.len(), 1);
    let index = ability_index(&s, quina, "Sacrifice a Frog");
    let sacrificing = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    let soldier = named(&s, "Soldier Token")[0];
    assert!(activate(&s, P0, quina, index, vec![], sacrificing(soldier)).is_err());
    let s = resolve_top(&activate(&s, P0, quina, index, vec![], sacrificing(frogs[0])).unwrap());
    assert_eq!(s.power(quina), Some(3));
    assert!(named(&s, "Frog Token").is_empty());
}

/// Traveling Chocobo: "You may play lands and cast Bird spells from the
/// top of your library": a land and a Bird from the top; a land entering
/// makes the landfall ability trigger twice.
#[test]
fn traveling_chocobo_plays_lands_from_the_top_and_doubles_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[TRAVELING_CHOCOBO])
        .permanent(P0, enter_watcher())
        .library(P0, &[FOREST, RUSTWING_FALCON, SHOCK])
        .mana(P0, ManaType::White, 1)
        .build();
    let top = s.player(P0).library[0];
    let s = act(&s, GameAction::play_land(P0, top).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 22, "the land's entering triggered twice");
    // Now the Bird is on top: cast it; its entering triggers twice too.
    let falcon = s.player(P0).library[0];
    let s = cast_from(&s, P0, falcon, vec![], Payment::from_pool()).unwrap();
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &RUSTWING_FALCON).is_some());
    assert_eq!(s.player(P0).life, 24, "the Bird's entering triggered twice");
}

/// Traveling Chocobo: a non-Bird spell can't be cast from the top, and a
/// non-Bird creature entering triggers abilities only once.
#[test]
fn traveling_chocobo_doesnt_cast_or_double_non_birds() {
    let s = Scenario::new()
        .battlefield(P0, &[TRAVELING_CHOCOBO])
        .permanent(P0, enter_watcher())
        .library(P0, &[BEAR_CUB])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let top = s.player(P0).library[0];
    assert!(cast_from(&s, P0, top, vec![], Payment::from_pool()).is_err());
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 21);
}

/// Ancient Adamantoise: damage to us and to our other permanents is dealt
/// to it instead, and it keeps its damage through the cleanup step.
#[test]
fn ancient_adamantoise_takes_the_damage_and_keeps_it() {
    let s = Scenario::new()
        .battlefield(P0, &[ANCIENT_ADAMANTOISE, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let turtle = s.find_on_battlefield(P0, &ANCIENT_ADAMANTOISE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bears).unwrap().damage, 0);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.object(turtle).unwrap().damage, 5);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.object(turtle).unwrap().damage, 5, "kept through cleanup");
}

/// Ancient Adamantoise: when it dies, it's exiled and we get ten tapped
/// Treasures.
#[test]
fn ancient_adamantoise_dies_into_ten_tapped_treasures() {
    let s = Scenario::new()
        .battlefield(P0, &[ANCIENT_ADAMANTOISE])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let turtle = s.find_on_battlefield(P0, &ANCIENT_ADAMANTOISE).unwrap();
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(turtle)],
        Payment::from_pool(),
    );
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Ancient Adamantoise")
    );
    let treasures: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Treasure Token")
        .collect();
    assert_eq!(treasures.len(), 10);
    assert!(treasures.iter().all(|id| s.object(*id).unwrap().tapped));
}

/// Casts a job select Equipment from P0's hand and resolves it and its
/// trigger (rule 702.182a): the state, the Hero and the Equipment, attached
/// to it.
fn job_select(s: &GameState, card: &OracleId) -> (GameState, ObjectId, ObjectId) {
    let s = resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let hero = s
        .find_on_battlefield_named(P0, "Hero Token")
        .expect("a Hero");
    let equipment = s.find_on_battlefield(P0, card).unwrap();
    assert_eq!(s.object(equipment).unwrap().attached_to, Some(hero));
    (s, hero, equipment)
}

#[test]
fn bards_bow_gives_reach_and_makes_a_bard() {
    let s = Scenario::new()
        .hand(P0, &[BARDS_BOW])
        .mana(P0, ManaType::Green, 3)
        .build();
    let (s, hero, _) = job_select(&s, &BARDS_BOW);
    assert_eq!((s.power(hero), s.toughness(hero)), (Some(3), Some(3)));
    assert!(s.has_keyword(hero, Keyword::Reach));
    assert!(s.characteristics(hero).unwrap().has_subtype("Bard"));
}

fn chocobo_kick(additional: Vec<AdditionalCost>) -> Result<GameState, InvalidAction> {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CHOCOBO_KICK])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let additional = additional
        .into_iter()
        .map(|c| match c {
            AdditionalCost::Return(_) => AdditionalCost::Return(forest),
            other => other,
        })
        .collect();
    try_cast(
        &s,
        P0,
        &CHOCOBO_KICK,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment {
            additional,
            ..Payment::from_pool()
        },
    )
}

#[test]
fn chocobo_kick_deals_damage_equal_to_power() {
    let s = resolve_top(&chocobo_kick(vec![]).unwrap());
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(s.object(giant).unwrap().damage, 2);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

#[test]
fn chocobo_kick_kicked_returns_a_land_and_deals_twice_that() {
    let kicked = vec![
        AdditionalCost::Kicker { times: 1 },
        AdditionalCost::Return(ObjectId(0)),
    ];
    let s = resolve_top(&chocobo_kick(kicked).unwrap());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some(), "4 damage");
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(
        chocobo_kick(vec![AdditionalCost::Kicker { times: 1 }]).is_err(),
        "the kicker needs a land returned"
    );
}

#[test]
fn summoners_grimoire_puts_a_creature_from_hand_onto_the_battlefield() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &SUMMONERS_GRIMOIRE, P0, &BEAR_CUB)
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.characteristics(bear).unwrap().has_subtype("Shaman"));
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    let grizzly = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![grizzly]);
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let o = s.object(grizzly).unwrap();
    assert!(!o.tapped && !o.is_attacking(), "not an enchantment card");
}

#[test]
fn summoners_grimoire_puts_an_enchantment_creature_in_tapped_and_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &SUMMONERS_GRIMOIRE, P0, &BEAR_CUB)
        .hand(P0, &[SPIRIT_OF_THE_LABYRINTH])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    let spirit = s.find_in_hand(P0, &SPIRIT_OF_THE_LABYRINTH).unwrap();
    let s = choose(&s, P0, vec![spirit]);
    let spirit = s.find_on_battlefield(P0, &SPIRIT_OF_THE_LABYRINTH).unwrap();
    let o = s.object(spirit).unwrap();
    assert!(o.tapped && o.is_attacking());
}

#[test]
fn summoners_grimoire_may_put_nothing() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &SUMMONERS_GRIMOIRE, P0, &BEAR_CUB)
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn tifas_limit_break_pumps_doubles_or_triples() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[TIFAS_LIMIT_BREAK])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let limit_break = |mode| {
        resolve_top(&cast_mode(
            &s,
            P0,
            &TIFAS_LIMIT_BREAK,
            vec![Target::Object(giant)],
            Payment::from_pool(),
            Some(mode),
        ))
    };
    let s0 = limit_break(0);
    assert_eq!((s0.power(giant), s0.toughness(giant)), (Some(5), Some(5)));
    let s1 = limit_break(1);
    assert_eq!((s1.power(giant), s1.toughness(giant)), (Some(6), Some(6)));
    assert_eq!(s1.player(P0).mana_pool.total(), 5);
    let s2 = limit_break(2);
    assert_eq!((s2.power(giant), s2.toughness(giant)), (Some(9), Some(9)));
    assert_eq!(s2.player(P0).mana_pool.total(), 0);
}

#[test]
fn summoners_grimoire_job_select() {
    let s = Scenario::new()
        .hand(P0, &[SUMMONERS_GRIMOIRE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let (s, hero, _) = job_select(&s, &SUMMONERS_GRIMOIRE);
    assert_eq!((s.power(hero), s.toughness(hero)), (Some(1), Some(1)));
}

// ----- Vanille, Cheerful l'Cie ----------------------------------------------

#[test]
fn vanille_mills_two_then_returns_a_permanent_card() {
    let s = Scenario::new()
        .hand(P0, &[VANILLE_CHEERFUL_LCIE])
        .mana(P0, ManaType::Green, 4)
        .library(P0, &[BEAR_CUB, GIANT_GROWTH, FOREST])
        .build();
    let s = cast(&s, P0, &VANILLE_CHEERFUL_LCIE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    // Milled: Bear Cub and Giant Growth; only the Bear Cub is a permanent
    // card, and one must be returned.
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![bear])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &GIANT_GROWTH).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Vanille (and Fang, if `fang`) on the battlefield with five lands, at
/// the beginning of P0's first main phase.
fn vanille_first_main(fang: bool) -> (GameState, Vec<ObjectId>) {
    let mut sc = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[VANILLE_CHEERFUL_LCIE])
        .battlefield(P0, &[FOREST, FOREST, SWAMP, SWAMP, SWAMP])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    if fang {
        sc = sc.battlefield(P0, &[FANG_FEARLESS_LCIE]);
    }
    let s = sc.build();
    let lands = s
        .permanents()
        .filter(|o| o.card.is_land())
        .map(|o| o.id)
        .collect();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    (s, lands)
}

#[test]
fn vanille_melds_with_fang_into_ragnarok_when_paid() {
    let (s, lands) = vanille_first_main(true);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::tap(&lands)));
    let ragnarok = s
        .find_on_battlefield(P0, &RAGNAROK_DIVINE_DELIVERANCE)
        .unwrap();
    assert_eq!(s.power(ragnarok), Some(7));
    assert_eq!(s.find_on_battlefield(P0, &VANILLE_CHEERFUL_LCIE), None);
    assert_eq!(s.find_on_battlefield(P0, &FANG_FEARLESS_LCIE), None);
}

#[test]
fn vanille_stays_apart_when_its_controller_declines_to_pay() {
    let (s, _) = vanille_first_main(true);
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(s.find_on_battlefield(P0, &VANILLE_CHEERFUL_LCIE).is_some());
    assert!(s.find_on_battlefield(P0, &FANG_FEARLESS_LCIE).is_some());
    assert_eq!(
        s.find_on_battlefield(P0, &RAGNAROK_DIVINE_DELIVERANCE),
        None
    );
}

#[test]
fn vanille_does_not_trigger_without_fang() {
    // Rule 603.4: the intervening "if" doesn't hold.
    let (s, _) = vanille_first_main(false);
    assert!(s.stack.is_empty());
}
