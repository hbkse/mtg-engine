//! Behaviour tests for the green Tempest (TMP) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Aluren: any player may cast creature spells with mana value 3 or less
/// without paying their mana costs and as though they had flash — on an
/// opponent's turn only that way (rulings: paying the mana cost, the spell
/// is cast normally), and a creature with a greater mana value not at all.
#[test]
fn aluren_casts_small_creatures_free_at_instant_speed() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::Upkeep)
        .battlefield(P1, &[ALUREN])
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    assert!(cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err());
    assert!(cast_from(&s, P0, giant, vec![], free()).is_err());
    let s = cast_from(&s, P0, bears, vec![], free()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 6, "nothing paid");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Aluren's ruling: a creature with {X} cast this way has X = 0 (Wildwood
/// Scourge, a 0/0 entering with X +1/+1 counters, dies).
#[test]
fn aluren_casts_an_x_creature_with_x_zero() {
    let s = Scenario::new()
        .battlefield(P0, &[ALUREN])
        .hand(P0, &[WILDWOOD_SCOURGE])
        .build();
    let scourge = s.find_in_hand(P0, &WILDWOOD_SCOURGE).unwrap();
    let s = resolve_top(&cast_from(&s, P0, scourge, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &WILDWOOD_SCOURGE).is_none());
    assert!(s.player(P0).graveyard.len() == 1);
}

/// Eladamri's Vineyard: {G}{G} for each player in their first main phase.
#[test]
fn eladamris_vineyard_gives_each_player_mana() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .turn(2)
        .battlefield(P0, &[ELADAMRIS_VINEYARD])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let main = |s: &GameState, p| {
        let s = advance_until(s, |s| {
            s.turn.active_player == p && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
        });
        resolve_top(&s)
    };
    let s = main(&s, P0);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    let s = main(&s, P1);
    assert_eq!(s.player(P1).mana_pool.total(), 2);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Fugitive Druid: an Aura spell targeting it draws you a card, another
/// spell doesn't.
#[test]
fn fugitive_druid_draws_for_auras_alone() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FUGITIVE_DRUID])
        .hand(P0, &[HOLY_STRENGTH, GIANT_GROWTH])
        .unknown_library(P0, 3)
        .build();
    let on = || vec![Target::Object(s.battlefield[0])];
    let aura = cast(&s, P0, &HOLY_STRENGTH, on(), Payment::from_pool());
    assert_eq!(resolve_top(&aura).player(P0).hand.len(), 2);
    let growth = cast(&s, P0, &GIANT_GROWTH, on(), Payment::from_pool());
    assert_eq!(growth.stack.len(), 1);
}

/// Mongrel Pack: four Dogs if it dies during combat, even out of it, none
/// in a main phase.
#[test]
fn mongrel_pack_leaves_dogs_only_during_combat() {
    for (step, dogs) in [(Step::PrecombatMain, 0), (Step::BeginningOfCombat, 4)] {
        let s = Scenario::new()
            .step(step)
            .battlefield(P0, &[MONGREL_PACK])
            .hand(P0, &[SHOCK])
            .mana(P0, ManaType::Red, 1)
            .build();
        let on = vec![Target::Object(s.battlefield[0])];
        let s = resolve_stack(&cast(&s, P0, &SHOCK, on, Payment::from_pool()));
        assert_eq!(s.battlefield.len(), dogs);
    }
}

/// Reap: up to as many targets as the opponent has black permanents as it's
/// cast; fewer of them later changes nothing.
#[test]
fn reap_counts_black_permanents_as_it_is_cast() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P1, &[CARNOPHAGE, SARCOMANCY, HILL_GIANT])
        .hand(P0, &[REAP, SHOCK])
        .graveyard(P0, &[FOREST, HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let reap = |n: usize| {
        let mut on = vec![Target::Player(P1)];
        on.extend(
            s.player(P0).graveyard[..n]
                .iter()
                .map(|c| Target::Object(*c)),
        );
        try_cast(&s, P0, &REAP, on, Payment::from_pool())
    };
    assert!(reap(3).is_err());
    let two = reap(2).unwrap();
    let zombie = two.find_on_battlefield(P1, &CARNOPHAGE).unwrap();
    let on = vec![Target::Object(zombie)];
    let s = resolve_stack(&cast(&two, P0, &SHOCK, on, Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Recycle: no draw step, a card for each land played and spell cast, and
/// not for a copy of a card (its ruling); two cards kept at cleanup.
#[test]
fn recycle_draws_for_cards_played_and_not_for_copies() {
    let copier = CardDefinition::instant(OracleId::new("test-copier"), "Copier", "{0}").spell(
        vec![],
        Effect::cast_copies_free(Objects::Matching(ObjectFilter::card_in_exile()), 1),
    );
    let s = Scenario::new()
        .battlefield(P0, &[RECYCLE])
        .hand(P0, &[FOREST])
        .card_in_hand(P0, copier)
        .exile(P0, &[SHOCK])
        .unknown_library(P0, 9)
        .build();
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    let card = s.find_in_hand_named(P0, "Copier").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).hand.len(), 2, "drew for the Copier");
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastOneOfCopies { copies, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    let s = cast_from(&s, P0, copies[0], vec![Target::Player(P1)], free()).unwrap();
    assert_eq!(s.stack.len(), 1, "a copy of a card isn't a card");
}

/// Respite: no combat damage, and a life for each attacking creature.
#[test]
fn respite_gains_life_for_attackers() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[RESPITE])
        .build();
    let attackers: Vec<ObjectId> = [HILL_GIANT, GRIZZLY_BEARS]
        .iter()
        .map(|c| s.find_on_battlefield(P1, c).unwrap())
        .collect();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = act(&attack(&s, P1, &attackers, P0), GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &RESPITE, vec![], Payment::tap(&forests)));
    assert_eq!(s.player(P0).life, 22);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P0).life, 22);
}

/// Apes of Rath stays tapped through its controller's next untap step only.
#[test]
fn apes_of_rath_misses_an_untap_step() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[APES_OF_RATH])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let apes = s.battlefield[0];
    let s = resolve_stack(&attack(&s, P0, &[apes], P1));
    let tapped_in = |turn| {
        let s = advance_until(&s, |s| s.turn.number == turn && s.turn.step == Step::Draw);
        s.object(apes).unwrap().tapped
    };
    assert_eq!((tapped_in(3), tapped_in(5)), (true, false));
}

/// Flailing Drake: the creature it fights gets +1/+1, whichever attacks.
#[test]
fn flailing_drake_grows_what_it_fights() {
    for drake_attacks in [true, false] {
        let (attacker, blocker) = if drake_attacks {
            (FLAILING_DRAKE, WIND_DRAKE)
        } else {
            (WIND_DRAKE, FLAILING_DRAKE)
        };
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[attacker])
            .battlefield(P1, &[blocker])
            .build();
        let (a, b) = (s.battlefield[0], s.battlefield[1]);
        let s = to_declare_blockers(&attack(&s, P0, &[a], P1));
        let s = resolve_stack(&block(&s, P1, b, a));
        let other = if drake_attacks { b } else { a };
        assert_eq!((s.power(other), s.toughness(other)), (Some(3), Some(3)));
    }
}

/// Trumpeting Armodon: the target must block it that turn.
#[test]
fn trumpeting_armodon_is_blocked() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[TRUMPETING_ARMODON, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let armodon = s.find_on_battlefield(P0, &TRUMPETING_ARMODON).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let on = vec![Target::Object(giant)];
    let s = resolve_top(&activate(&s, P0, armodon, 0, on, Payment::from_pool()).unwrap());
    let s = attack(&to_declare_attackers(&s), P0, &[armodon, bears], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, armodon)]).is_ok());
}
