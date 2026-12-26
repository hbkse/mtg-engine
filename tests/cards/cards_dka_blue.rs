//! Behaviour tests for the blue Dark Ascension (DKA) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn flashback() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    }
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

/// Artful Dodge: the target can't be blocked this turn; flashback {U}.
#[test]
fn artful_dodge_makes_a_creature_unblockable_and_flashes_back() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ARTFUL_DODGE])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let blocker = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &ARTFUL_DODGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let card = s.find_in_graveyard(P0, &ARTFUL_DODGE).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![Target::Object(cub)], flashback()).unwrap());
    assert!(s.find_in_graveyard(P0, &ARTFUL_DODGE).is_none(), "exiled");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears, cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    for attacker in [bears, cub] {
        let r = try_declare_blocks(&s, P1, &[(blocker, attacker)]);
        assert!(r.is_err(), "an unblockable creature can't be blocked");
    }
}

/// Beguiler of Wills: gains control of a creature with power at most the
/// number of creatures you control, indefinitely.
#[test]
fn beguiler_of_wills_steals_a_small_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEGUILER_OF_WILLS, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, SILVERCLAW_GRIFFIN])
        .build();
    let b = s.find_on_battlefield(P0, &BEGUILER_OF_WILLS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let griffin = s.find_on_battlefield(P1, &SILVERCLAW_GRIFFIN).unwrap();
    let i = ability_index(&s, b, "Gain control of target creature");
    // Two creatures: power 3 is too big, power 2 is fine.
    assert!(
        activate(
            &s,
            P0,
            b,
            i,
            vec![Target::Object(griffin)],
            Payment::default()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            b,
            i,
            vec![Target::Object(theirs)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(b).unwrap().tapped);
    let stolen = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(), 2);
    let _ = stolen;
    // Indefinite: still ours on the next turn.
    let s = Scenario::new()
        .battlefield(P0, &[BEGUILER_OF_WILLS, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let b = s.find_on_battlefield(P0, &BEGUILER_OF_WILLS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(
        &activate(
            &s,
            P0,
            b,
            i,
            vec![Target::Object(theirs)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert_eq!(s.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(), 2);
}

/// Call to the Kindred: at your upkeep, look at the top five; you may put a
/// creature card sharing a type with the enchanted creature onto the
/// battlefield; the rest go to the bottom.
#[test]
fn call_to_the_kindred_puts_a_creature_sharing_a_type() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Untap)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &CALL_TO_THE_KINDRED, P0, &GRIZZLY_BEARS)
        .library(
            P0,
            &[
                DOOMED_TRAVELER,
                BEAR_CUB,
                MURDER,
                SILVERCLAW_GRIFFIN,
                SANCTUARY_CAT,
            ],
        )
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some());
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { .. })),
        "{:?}",
        s.pending
    );
    // Only the Bear shares a creature type with Grizzly Bears.
    let s = choose(&s, P0, vec![cub]);
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&s, P0, cards),
        _ => s,
    };
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 14);
}

/// Chant of the Skifsang: enchanted creature gets -13/-0.
#[test]
fn chant_of_the_skifsang_shrinks_power() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[CHANT_OF_THE_SKIFSANG])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &CHANT_OF_THE_SKIFSANG,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, bears), (Some(-11), Some(2)));
}

/// Chill of Foreboding: each player mills five; flashback {7}{U}.
#[test]
fn chill_of_foreboding_mills_each_player_and_flashes_back() {
    let s = Scenario::new()
        .hand(P0, &[CHILL_OF_FOREBODING])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .mana(P0, ManaType::Blue, 11)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &CHILL_OF_FOREBODING,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).library.len(), 15);
    assert_eq!(s.player(P1).library.len(), 15);
    let card = s.find_in_graveyard(P0, &CHILL_OF_FOREBODING).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    assert_eq!(s.player(P0).library.len(), 10);
    assert_eq!(s.player(P1).library.len(), 10);
    assert!(s.find_in_graveyard(P0, &CHILL_OF_FOREBODING).is_none());
}

/// Murder (from the store) on `target`, paid from the pool, with its dies
/// triggers settled up to a decision.
fn murder(s: &GameState, caster: PlayerId, target: ObjectId) -> GameState {
    settle(&cast(
        s,
        caster,
        &MURDER,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ))
}

/// Counterlash: counters the spell, then you may cast a spell sharing a card
/// type with it from your hand without paying its mana cost.
#[test]
fn counterlash_counters_and_casts_a_spell_sharing_a_type_free() {
    let build = || {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[GRIZZLY_BEARS])
            .mana(P1, ManaType::Green, 2)
            .hand(P0, &[COUNTERLASH, BEAR_CUB, MURDER])
            .mana(P0, ManaType::Blue, 6)
            .build();
        let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let s = act(&s, GameAction::pass(P1));
        let spell = spell_at(&s, 0);
        let s = cast(
            &s,
            P0,
            &COUNTERLASH,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        );
        resolve_top(&s)
    };
    let s = build();
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastIfAble { .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "countered"
    );
    // Murder doesn't share a card type with a creature spell.
    let murder_card = s.find_in_hand(P0, &MURDER).unwrap();
    assert!(cast_from(&s, P0, murder_card, vec![], free()).is_err());
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast_from(&s, P0, cub, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // Declining.
    let s = option(&build(), P0, 0);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Rules 601.3 / 716.3a: the types of the spell as it's cast, so an Adventure
/// that's an instant shares one with an instant, and its creature doesn't.
#[test]
fn counterlash_casts_an_adventure_sharing_a_type() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[COUNTERLASH, BONECRUSHER_GIANT_STOMP])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let cub = Target::Object(s.find_on_battlefield(P0, &BEAR_CUB).unwrap());
    let s = cast(&s, P1, &MURDER, vec![cub], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let murder = vec![Target::Object(spell_at(&s, 0))];
    let s = resolve_top(&cast(&s, P0, &COUNTERLASH, murder, Payment::from_pool()));
    let giant = s.find_in_hand(P0, &BONECRUSHER_GIANT_STOMP).unwrap();
    assert_eq!(castable_now(&s), [giant]);
    assert!(cast_from(&s, P0, giant, vec![], free()).is_err());
    let s = cast_adventure(&s, P0, giant, vec![Target::Player(P1)], free()).unwrap();
    assert_eq!(settle(&s).player(P1).life, 18);
}

/// Curse of Echoes: whenever enchanted player casts an instant or sorcery,
/// each other player may copy it and choose new targets.
#[test]
fn curse_of_echoes_lets_the_other_player_copy_and_retarget() {
    let build = || {
        let s = Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[CURSE_OF_ECHOES, MURDER])
            .mana(P0, ManaType::Blue, 5)
            .mana(P0, ManaType::Black, 3)
            .build();
        let s = settle(&cast(
            &s,
            P0,
            &CURSE_OF_ECHOES,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        ));
        let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = cast(
            &s,
            P0,
            &MURDER,
            vec![Target::Object(theirs)],
            Payment::from_pool(),
        );
        resolve_top(&s)
    };
    // Accept and retarget the copy at P0's Bear Cub.
    let s = build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = option(&s, P1, 1);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    let s = choose_targets(&s, P1, vec![Target::Object(cub)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none(), "the copy");
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "the original"
    );
    // Declining: only the original resolves.
    let s = option(&build(), P1, 0);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Geralf's Mindcrusher: target player mills five when it enters, and again
/// when it returns with undying.
#[test]
fn geralfs_mindcrusher_mills_five_and_has_undying() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GERALFS_MINDCRUSHER])
        .hand(P1, &[MURDER, MURDER])
        .mana(P1, ManaType::Black, 6)
        .unknown_library(P1, 20)
        .unknown_library(P0, 20)
        .build();
    let m = s.find_on_battlefield(P0, &GERALFS_MINDCRUSHER).unwrap();
    let s = murder(&s, P1, m);
    // Undying: back with a +1/+1 counter; the enters trigger asks a target.
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = settle(&s);
    let m = s.find_on_battlefield(P0, &GERALFS_MINDCRUSHER).unwrap();
    assert_eq!(stats(&s, m), (Some(6), Some(6)));
    assert_eq!(s.player(P1).library.len(), 15);
    let s = murder(&s, P1, m);
    assert!(s.find_on_battlefield(P0, &GERALFS_MINDCRUSHER).is_none());
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Havengul Runebinder: exile a creature card from your graveyard, make a
/// Zombie, then a +1/+1 counter on each Zombie you control (the token too).
#[test]
fn havengul_runebinder_pumps_every_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[HAVENGUL_RUNEBINDER, HIGHBORN_GHOUL, GRIZZLY_BEARS])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let r = s.find_on_battlefield(P0, &HAVENGUL_RUNEBINDER).unwrap();
    let ghoul = s.find_on_battlefield(P0, &HIGHBORN_GHOUL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, r, "Exile a creature card");
    let s = settle(
        &activate(
            &s,
            P0,
            r,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Exile(cub)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
    let token = s
        .permanents()
        .find(|o| o.card.name == "Zombie Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!(plus(&s, token), 1);
    assert_eq!(stats(&s, token), (Some(3), Some(3)));
    assert_eq!(stats(&s, ghoul), (Some(3), Some(2)));
    assert_eq!(plus(&s, bears), 0);
}

/// Headless Skaab: needs a creature card to exile; enters tapped.
#[test]
fn headless_skaab_exiles_a_creature_card_and_enters_tapped() {
    let s = Scenario::new()
        .hand(P0, &[HEADLESS_SKAAB])
        .mana(P0, ManaType::Blue, 3)
        .build();
    assert!(try_cast(&s, P0, &HEADLESS_SKAAB, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .hand(P0, &[HEADLESS_SKAAB])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let id = s.find_in_hand(P0, &HEADLESS_SKAAB).unwrap();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, id)
            .payment(Payment {
                additional: vec![AdditionalCost::Exile(bears)],
                ..Payment::from_pool()
            })
            .build(),
    ));
    let k = s.find_on_battlefield(P0, &HEADLESS_SKAAB).unwrap();
    assert!(s.object(k).unwrap().tapped);
    assert_eq!(stats(&s, k), (Some(3), Some(6)));
}

/// Relentless Skaabs: exile a creature card as you cast it; undying brings
/// it back once without exiling another.
#[test]
fn relentless_skaabs_has_undying() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RELENTLESS_SKAABS])
        .hand(P1, &[MURDER, MURDER])
        .mana(P1, ManaType::Black, 6)
        .build();
    let k = s.find_on_battlefield(P0, &RELENTLESS_SKAABS).unwrap();
    let s = murder(&s, P1, k);
    let k = s.find_on_battlefield(P0, &RELENTLESS_SKAABS).unwrap();
    assert_eq!(plus(&s, k), 1);
    assert_eq!(stats(&s, k), (Some(5), Some(5)));
    let s = murder(&s, P1, k);
    assert!(s.find_on_battlefield(P0, &RELENTLESS_SKAABS).is_none());
    let cast_s = Scenario::new()
        .hand(P0, &[RELENTLESS_SKAABS])
        .mana(P0, ManaType::Blue, 5)
        .build();
    assert!(
        try_cast(
            &cast_s,
            P0,
            &RELENTLESS_SKAABS,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Increasing Confusion: mills X; mills twice X cast from a graveyard.
#[test]
fn increasing_confusion_doubles_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[INCREASING_CONFUSION])
        .unknown_library(P1, 30)
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = settle(&cast_x(
        &s,
        P0,
        &INCREASING_CONFUSION,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).library.len(), 27);
    let card = s.find_in_graveyard(P0, &INCREASING_CONFUSION).unwrap();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Player(P1)])
            .x(2)
            .payment(flashback())
            .build(),
    ));
    assert_eq!(
        s.player(P1).library.len(),
        23,
        "twice X, still the target's library"
    );
    assert!(s.find_in_graveyard(P0, &INCREASING_CONFUSION).is_none());
}

/// Mystic Retrieval: returns an instant or sorcery card; flashback {2}{R}.
#[test]
fn mystic_retrieval_returns_an_instant_and_flashes_back() {
    let s = Scenario::new()
        .hand(P0, &[MYSTIC_RETRIEVAL])
        .graveyard(P0, &[MURDER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 3)
        .build();
    let murder_card = s.find_in_graveyard(P0, &MURDER).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MYSTIC_RETRIEVAL,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &MYSTIC_RETRIEVAL,
        vec![Target::Object(murder_card)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &MURDER).is_some());
    let card = s.find_in_graveyard(P0, &MYSTIC_RETRIEVAL).unwrap();
    // It can't target itself: it is on the stack when the target is
    // chosen, so nothing comes back to hand.
    let self_cast = cast_from(&s, P0, card, vec![Target::Object(card)], flashback());
    if let Ok(s) = self_cast {
        let s = settle(&s);
        assert!(s.find_in_hand(P0, &MYSTIC_RETRIEVAL).is_none());
        assert!(s.find_in_hand(P0, &MURDER).is_some());
    }
}

/// Niblis of the Breath: {U}, {T}: you may tap or untap target creature.
#[test]
fn niblis_of_the_breath_taps_or_untaps() {
    let s = Scenario::new()
        .battlefield(P0, &[NIBLIS_OF_THE_BREATH])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let n = s.find_on_battlefield(P0, &NIBLIS_OF_THE_BREATH).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, n, "tap or untap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            n,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 1);
    assert!(!s.object(bears).unwrap().tapped, "untapped");
    assert!(s.has_keyword(n, Keyword::Flying));
}

/// Saving Grasp: returns a creature you own, even one another player
/// controls; flashback {W}.
#[test]
fn saving_grasp_returns_a_creature_you_own() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[HARMLESS_OFFERING, SAVING_GRASP])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = give_away(&s, P0, bears);
    let s = settle(&cast(
        &s,
        P0,
        &SAVING_GRASP,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let card = s.find_in_graveyard(P0, &SAVING_GRASP).unwrap();
    assert!(
        cast_from(&s, P0, card, vec![], flashback()).is_err(),
        "needs a target"
    );
}

/// Secrets of the Dead: draws when you cast a spell from your graveyard, not
/// from your hand.
#[test]
fn secrets_of_the_dead_draws_for_graveyard_casts() {
    let s = Scenario::new()
        .battlefield(P0, &[SECRETS_OF_THE_DEAD, GRIZZLY_BEARS])
        .hand(P0, &[ARTFUL_DODGE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &ARTFUL_DODGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 0, "cast from hand: no draw");
    let card = s.find_in_graveyard(P0, &ARTFUL_DODGE).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![Target::Object(bears)], flashback()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Shriekgeist: flying; the damaged player mills two.
#[test]
fn shriekgeist_mills_the_damaged_player() {
    let s = Scenario::new()
        .battlefield(P0, &[SHRIEKGEIST])
        .unknown_library(P1, 10)
        .unknown_library(P0, 10)
        .build();
    let g = s.find_on_battlefield(P0, &SHRIEKGEIST).unwrap();
    let s = hit_unblocked(&s, g);
    let s = settle(&s);
    assert_eq!(s.player(P1).library.len(), 8);
    assert_eq!(s.player(P0).library.len(), 10);
}

/// Soul Seizer: on combat damage to a player, you may transform it and
/// attach it to a creature that player controls, taking control of it.
#[test]
fn soul_seizer_steals_a_creature() {
    let build = || {
        let s = Scenario::new()
            .battlefield(P0, &[SOUL_SEIZER_GHASTLY_HAUNTING])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build();
        let seizer = s
            .find_on_battlefield(P0, &SOUL_SEIZER_GHASTLY_HAUNTING)
            .unwrap();
        let s = to_declare_attackers(&s);
        let s = attack(&s, P0, &[seizer], P1);
        advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        })
    };
    let s = build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = settle(&s);
    assert_eq!(s.object(bears).unwrap().controller, P0);
    let seizer = s
        .permanents()
        .find(|o| o.attached_to == Some(bears))
        .map(|o| o.id);
    assert!(seizer.is_some_and(|id| face_name(&s, id) == "Ghastly Haunting"));
    // Declining: nothing changes.
    let s = build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(s.object(bears).unwrap().controller, P1);
    let seizer = s
        .find_on_battlefield(P0, &SOUL_SEIZER_GHASTLY_HAUNTING)
        .unwrap();
    assert_eq!(face_name(&s, seizer), "Soul Seizer");
}

/// Stormbound Geist: flying; can block only creatures with flying; undying.
#[test]
fn stormbound_geist_blocks_only_fliers() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STORMBOUND_GEIST])
        .battlefield(P1, &[GRIZZLY_BEARS, SILVERCLAW_GRIFFIN])
        .build();
    let geist = s.find_on_battlefield(P0, &STORMBOUND_GEIST).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let griffin = s.find_on_battlefield(P1, &SILVERCLAW_GRIFFIN).unwrap();
    let s = attack(&s, P1, &[bears, griffin], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P0, &[(geist, bears)]).is_err());
    assert!(try_declare_blocks(&s, P0, &[(geist, griffin)]).is_ok());
}

/// Stormbound Geist: undying.
#[test]
fn stormbound_geist_returns_with_a_counter() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[STORMBOUND_GEIST])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .build();
    let g = s.find_on_battlefield(P0, &STORMBOUND_GEIST).unwrap();
    let s = murder(&s, P1, g);
    let g = s.find_on_battlefield(P0, &STORMBOUND_GEIST).unwrap();
    assert_eq!(stats(&s, g), (Some(3), Some(3)));
}

/// Thought Scour: target player mills two, then you draw a card.
#[test]
fn thought_scour_mills_then_draws() {
    let s = Scenario::new()
        .hand(P0, &[THOUGHT_SCOUR])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &THOUGHT_SCOUR,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).library.len(), 8);
    assert_eq!(s.player(P0).library.len(), 9);
    assert_eq!(s.player(P0).hand.len(), 1);
}
