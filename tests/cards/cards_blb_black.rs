//! Behaviour tests for the black Bloomburrow (BLB) cards, each checked
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Savor: "Target creature gets -2/-2 until end of turn. Create a Food
/// token."
#[test]
fn savor_shrinks_a_creature_and_makes_a_food() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SAVOR])
        .mana(P0, ManaType::Black, 2)
        .build();
    let lions = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SAVOR,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(lions), Some(2));
    assert!(
        s.permanents()
            .any(|o| o.controller == P0 && o.card.name == "Food Token")
    );
}

// ---------------------------------------------------------------------------

fn gift_to(p: PlayerId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Gift(p)],
        ..Payment::default()
    }
}

/// Casts `card` from hand with `payment` and resolves the spell.
fn cast_resolve(
    s: &GameState,
    card: &OracleId,
    targets: Vec<Target>,
    payment: Payment,
) -> GameState {
    resolve_top(&cast(s, P0, card, targets, payment))
}

/// P0 attacks P1 with `attackers` and the attack triggers resolve.
fn attack_and_resolve(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let mut s = attack(s, P0, attackers, P1);
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

// ---------------------------------------------------------------------------

/// Agate-Blade Assassin: "Whenever this creature attacks, defending player
/// loses 1 life and you gain 1 life."
#[test]
fn agate_blade_assassin_drains_the_defending_player_on_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AGATE_BLADE_ASSASSIN, BEAR_CUB])
        .build();
    let assassin = s.find_on_battlefield(P0, &AGATE_BLADE_ASSASSIN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // A different attacker doesn't trigger it.
    let other = attack(&s, P0, &[bear], P1);
    assert!(other.stack.is_empty());
    let s = attack_and_resolve(&s, &[assassin]);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// Bandit's Talent: "When this Class enters, each opponent discards two
/// cards unless they discard a nonland card." Discarding a nonland card
/// pays; declining discards two.
#[test]
fn bandits_talent_enters_each_opponent_discards() {
    let build = || {
        Scenario::new()
            .hand(P0, &[BANDITS_TALENT])
            .hand(P1, &[BEAR_CUB, ISLAND, ISLAND])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    // Paying: discard the nonland card.
    let s = build();
    let s = cast_resolve(&s, &BANDITS_TALENT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P1, vec![bear]);
    assert_eq!(s.player(P1).hand.len(), 2, "one card discarded");
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    // Declining the payment: two cards.
    let s = build();
    let s = cast_resolve(&s, &BANDITS_TALENT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose(&s, P1, vec![]);
    let hand = s.player(P1).hand.clone();
    let s = choose(&s, P1, vec![hand[0], hand[1]]);
    assert_eq!(s.player(P1).hand.len(), 1, "two cards discarded");
}

/// Bandit's Talent level 2: "At the beginning of each opponent's upkeep, if
/// that player has one or fewer cards in hand, they lose 2 life."
#[test]
fn bandits_talent_level_two_punishes_a_small_hand() {
    for (hand, loses) in [(1, true), (2, false)] {
        let s = Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::Untap)
            .battlefield(P0, &[BANDITS_TALENT])
            .class_level(P0, &BANDITS_TALENT, 2)
            .unknown_hand(P1, hand)
            .unknown_library(P1, 3)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && s.priority.is_some());
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(s.player(P1).life, if loses { 18 } else { 20 }, "{hand}");
    }
}

/// Bandit's Talent level 2 doesn't trigger on its controller's own upkeep.
#[test]
fn bandits_talent_level_two_ignores_your_own_upkeep() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Untap)
        .battlefield(P0, &[BANDITS_TALENT])
        .class_level(P0, &BANDITS_TALENT, 2)
        .unknown_hand(P1, 0)
        .unknown_library(P0, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && s.priority.is_some());
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
}

/// Bandit's Talent level 3: "At the beginning of your draw step, draw an
/// additional card for each opponent who has one or fewer cards in hand."
#[test]
fn bandits_talent_level_three_draws_extra_against_a_small_hand() {
    for (hand, extra) in [(1, 1), (3, 0)] {
        let s = Scenario::new()
            .turn(3)
            .step(Step::Upkeep)
            .battlefield(P0, &[BANDITS_TALENT])
            .class_level(P0, &BANDITS_TALENT, 3)
            .unknown_hand(P1, hand)
            .unknown_library(P0, 5)
            .build();
        let before = s.player(P0).hand.len();
        let s = advance_until(&s, |s| s.turn.step == Step::Draw && s.priority.is_some());
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(s.player(P0).hand.len(), before + 1 + extra, "{hand}");
    }
}

/// Bonebind Orator: "{3}{B}, Exile this card from your graveyard: Return
/// another target creature card from your graveyard to your hand." It can't
/// return itself or a land.
#[test]
fn bonebind_orator_returns_another_creature_card_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[BONEBIND_ORATOR, BEAR_CUB, ISLAND])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let orator = s.find_in_graveyard(P0, &BONEBIND_ORATOR).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    let index = ability_index(&s, orator, "Return another target");
    for bad in [orator, island] {
        assert!(
            activate(
                &s,
                P0,
                orator,
                index,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = activate(
        &s,
        P0,
        orator,
        index,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &BONEBIND_ORATOR).is_none());
    assert!(
        s.exile
            .iter()
            .any(|o| s.object(*o).unwrap().card.name == "Bonebind Orator")
    );
}

/// Bonecache Overseer: "{T}, Pay 1 life: Draw a card. Activate only if
/// three or more cards left your graveyard this turn or if you've
/// sacrificed a Food this turn." Neither: refused.
#[test]
fn bonecache_overseer_is_refused_without_either_condition() {
    let s = Scenario::new()
        .battlefield(P0, &[BONECACHE_OVERSEER])
        .unknown_library(P0, 3)
        .build();
    let overseer = s.find_on_battlefield(P0, &BONECACHE_OVERSEER).unwrap();
    let index = ability_index(&s, overseer, "Draw a card");
    assert!(activate(&s, P0, overseer, index, vec![], Payment::default()).is_err());
}

/// Three cards leaving the graveyard in one turn (two returned by Hazel's
/// Nocturne, Bonebind Orator exiling itself): two aren't enough, three are.
#[test]
fn bonecache_overseer_draws_after_three_cards_left_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[BONECACHE_OVERSEER])
        .graveyard(
            P0,
            &[BEAR_CUB, GRIZZLY_BEARS, BONEBIND_ORATOR, SAVANNAH_LIONS],
        )
        .hand(P0, &[HAZELS_NOCTURNE])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 6)
        .unknown_library(P0, 3)
        .build();
    let overseer = s.find_on_battlefield(P0, &BONECACHE_OVERSEER).unwrap();
    let draw = ability_index(&s, overseer, "Draw a card");
    let a = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let b = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let orator = s.find_in_graveyard(P0, &BONEBIND_ORATOR).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = cast_resolve(
        &s,
        &HAZELS_NOCTURNE,
        vec![Target::Object(a), Target::Object(b)],
        Payment::from_pool(),
    );
    assert!(
        activate(&s, P0, overseer, draw, vec![], Payment::default()).is_err(),
        "two cards left"
    );
    let index = ability_index(&s, orator, "Return another target");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            orator,
            index,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&activate(&s, P0, overseer, draw, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    // Hazel's Nocturne gained 2, the Overseer cost 1.
    assert_eq!(s.player(P0).life, 21);
}

/// Bonecache Overseer: sacrificing a Food this turn lets it draw.
#[test]
fn bonecache_overseer_draws_after_sacrificing_a_food() {
    let s = Scenario::new()
        .battlefield(P0, &[BONECACHE_OVERSEER])
        .hand(P0, &[SAVOR])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 3)
        .build();
    let overseer = s.find_on_battlefield(P0, &BONECACHE_OVERSEER).unwrap();
    let draw = ability_index(&s, overseer, "Draw a card");
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_resolve(&s, &SAVOR, vec![Target::Object(bear)], Payment::from_pool());
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    assert!(activate(&s, P0, overseer, draw, vec![], Payment::default()).is_err());
    let i = ability_index(&s, food, "Sacrifice this token");
    let s = resolve_top(&activate(&s, P0, food, i, vec![], Payment::from_pool()).unwrap());
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&activate(&s, P0, overseer, draw, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Coiling Rebirth: "Gift a card. Return target creature card from your
/// graveyard to the battlefield. Then if the gift was promised and that
/// creature isn't legendary, create a token that's a copy of that creature,
/// except it's 1/1."
#[test]
fn coiling_rebirth_with_the_gift_copies_a_nonlegendary_creature() {
    let s = Scenario::new()
        .hand(P0, &[COILING_REBIRTH])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P1, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_resolve(
        &s,
        &COILING_REBIRTH,
        vec![Target::Object(bears)],
        gift_to(P1),
    );
    assert_eq!(s.player(P1).hand.len(), 1, "the gifted card");
    let bears: Vec<_> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
        .collect();
    assert_eq!(bears.len(), 2);
    let token = bears
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .expect("a token copy");
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(1)));
    let real = bears.iter().copied().find(|id| *id != token).unwrap();
    assert_eq!((s.power(real), s.toughness(real)), (Some(2), Some(2)));
}

/// Coiling Rebirth without the gift: only the return.
#[test]
fn coiling_rebirth_without_the_gift_only_returns_the_creature() {
    let s = Scenario::new()
        .hand(P0, &[COILING_REBIRTH])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_resolve(
        &s,
        &COILING_REBIRTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
}

/// Coiling Rebirth with the gift, but a legendary creature: no copy.
#[test]
fn coiling_rebirth_doesnt_copy_a_legendary_creature() {
    let s = Scenario::new()
        .hand(P0, &[COILING_REBIRTH])
        .graveyard(P0, &[MAHA_ITS_FEATHERS_NIGHT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P1, 2)
        .build();
    let maha = s.find_in_graveyard(P0, &MAHA_ITS_FEATHERS_NIGHT).unwrap();
    let s = cast_resolve(
        &s,
        &COILING_REBIRTH,
        vec![Target::Object(maha)],
        gift_to(P1),
    );
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Consumed by Greed: "Gift a card. Target opponent sacrifices a creature
/// with the greatest power among creatures they control. If the gift was
/// promised, return target creature card from your graveyard to your hand."
#[test]
fn consumed_by_greed_sacrifices_the_greatest_power_creature() {
    let s = Scenario::new()
        .hand(P0, &[CONSUMED_BY_GREED])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast_resolve(
        &s,
        &CONSUMED_BY_GREED,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Consumed by Greed: with a tie for the greatest power the opponent picks
/// among the tied creatures only.
#[test]
fn consumed_by_greed_with_a_tie_lets_the_opponent_choose_among_them() {
    let s = Scenario::new()
        .hand(P0, &[CONSUMED_BY_GREED])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast_resolve(
        &s,
        &CONSUMED_BY_GREED,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![elves]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not among the greatest power"
    );
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P1, vec![bears]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Consumed by Greed with the gift: the opponent draws, then sacrifices, and
/// the target creature card returns to your hand.
#[test]
fn consumed_by_greed_with_the_gift_returns_a_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[CONSUMED_BY_GREED])
        .graveyard(P0, &[SAVANNAH_LIONS, ISLAND])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P1, 2)
        .mana(P0, ManaType::Black, 3)
        .build();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CONSUMED_BY_GREED,
            vec![Target::Player(P1), Target::Object(island)],
            gift_to(P1)
        )
        .is_err(),
        "a land card"
    );
    let s = cast_resolve(
        &s,
        &CONSUMED_BY_GREED,
        vec![Target::Player(P1), Target::Object(lions)],
        gift_to(P1),
    );
    assert_eq!(s.player(P1).hand.len(), 1, "the gifted card");
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
}

/// Cruelclaw's Heist: "Gift a card. Target opponent reveals their hand. You
/// choose a nonland card from it. Exile that card. If the gift was promised,
/// you may cast that card for as long as it remains exiled, and mana of any
/// type can be spent to cast it."
#[test]
fn cruelclaws_heist_with_the_gift_lets_you_cast_the_card_with_any_mana() {
    let s = Scenario::new()
        .hand(P0, &[CRUELCLAWS_HEIST])
        .hand(P1, &[ISLAND, BEAR_CUB])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let s = cast_resolve(&s, &CRUELCLAWS_HEIST, vec![Target::Player(P1)], gift_to(P1));
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![island]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land"
    );
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_none());
    let exiled = exiled(&s, &BEAR_CUB);
    // {1}{G} paid with black mana.
    let s = resolve_top(&cast_from(&s, P0, exiled, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Cruelclaw's Heist without the gift: the card stays exiled and can't be
/// cast.
#[test]
fn cruelclaws_heist_without_the_gift_only_exiles() {
    let s = Scenario::new()
        .hand(P0, &[CRUELCLAWS_HEIST])
        .hand(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = cast_resolve(
        &s,
        &CRUELCLAWS_HEIST,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
        choose(&s, P0, vec![bear])
    } else {
        s
    };
    let exiled = exiled(&s, &BEAR_CUB);
    assert!(cast_from(&s, P0, exiled, vec![], Payment::from_pool()).is_err());
}

/// Daggerfang Duo: "Deathtouch. When this creature enters, you may mill two
/// cards." Both branches.
#[test]
fn daggerfang_duo_may_mill_two() {
    let build = || {
        Scenario::new()
            .hand(P0, &[DAGGERFANG_DUO])
            .library(P0, &[ISLAND, SWAMP, FOREST])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = build();
    let s = cast_resolve(&s, &DAGGERFANG_DUO, vec![], Payment::from_pool());
    let duo = s.find_on_battlefield(P0, &DAGGERFANG_DUO).unwrap();
    assert!(s.has_keyword(duo, Keyword::Deathtouch));
    let yes = resolve_top(&option(&resolve_top(&s), P0, 1));
    assert_eq!(yes.player(P0).graveyard.len(), 2);
    assert_eq!(yes.player(P0).library.len(), 1);
    let no = option(&resolve_top(&s), P0, 0);
    assert_eq!(no.player(P0).graveyard.len(), 0);
}

/// Diresight: "Surveil 2, then draw two cards. You lose 2 life."
#[test]
fn diresight_surveils_draws_and_loses_life() {
    let s = Scenario::new()
        .hand(P0, &[DIRESIGHT])
        .library(P0, &[ISLAND, SWAMP, FOREST, PLAINS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let top = s.player(P0).library[0];
    let s = resolve_top(&cast(&s, P0, &DIRESIGHT, vec![], Payment::from_pool()));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
    let s = choose(&s, P0, vec![top]);
    assert_eq!(
        s.player(P0).graveyard.len(),
        2,
        "Diresight and the surveilled card"
    );
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P0).life, 18);
}

/// Downwind Ambusher: "Flash. When this creature enters, choose one —
/// Target creature an opponent controls gets -1/-1 until end of turn."
#[test]
fn downwind_ambusher_mode_one_shrinks_an_opponents_creature() {
    let s = Scenario::new()
        .hand(P0, &[DOWNWIND_AMBUSHER])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let ambusher = s.find_in_hand(P0, &DOWNWIND_AMBUSHER).unwrap();
    assert!(s.has_keyword(ambusher, Keyword::Flash));
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOWNWIND_AMBUSHER,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "your own creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(theirs)]));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(1), Some(1)));
}

/// Downwind Ambusher: "Destroy target creature an opponent controls that was
/// dealt damage this turn." An undamaged creature isn't a legal target.
#[test]
fn downwind_ambusher_mode_two_destroys_a_damaged_creature() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK, DOWNWIND_AMBUSHER])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_resolve(
        &s,
        &SHOCK,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOWNWIND_AMBUSHER,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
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
        "not dealt damage"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Early Winter: "Choose one — Exile target creature."
#[test]
fn early_winter_exiles_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[EARLY_WINTER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &EARLY_WINTER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.exile.len(), 1);
}

/// Early Winter: "Target opponent exiles an enchantment they control." They
/// choose which of several, and a non-enchantment stays.
#[test]
fn early_winter_makes_the_opponent_exile_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[EARLY_WINTER])
        .battlefield(P1, &[LUNAR_CONVOCATION, BANISHING_LIGHT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &EARLY_WINTER,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })),);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not an enchantment"
    );
    let lunar = s.find_on_battlefield(P1, &LUNAR_CONVOCATION).unwrap();
    let s = choose(&s, P1, vec![lunar]);
    assert!(s.find_on_battlefield(P1, &LUNAR_CONVOCATION).is_none());
    assert!(s.find_on_battlefield(P1, &BANISHING_LIGHT).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Fell: "Destroy target creature."
#[test]
fn fell_destroys_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[FELL])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &FELL,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_resolve(&s, &FELL, vec![Target::Object(angel)], Payment::from_pool());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Glidedive Duo: "Flying. When this creature enters, each opponent loses 2
/// life and you gain 2 life."
#[test]
fn glidedive_duo_drains_two_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[GLIDEDIVE_DUO])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast_resolve(&s, &GLIDEDIVE_DUO, vec![], Payment::from_pool());
    let duo = s.find_on_battlefield(P0, &GLIDEDIVE_DUO).unwrap();
    assert!(s.has_keyword(duo, Keyword::Flying));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

/// Hazel's Nocturne: "Return up to two target creature cards from your
/// graveyard to your hand. Each opponent loses 2 life and you gain 2 life."
#[test]
fn hazels_nocturne_returns_up_to_two_creature_cards() {
    let build = || {
        Scenario::new()
            .hand(P0, &[HAZELS_NOCTURNE])
            .graveyard(P0, &[BEAR_CUB, GRIZZLY_BEARS, SAVANNAH_LIONS, ISLAND])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = build();
    let a = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let b = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let c = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    for bad in [
        vec![Target::Object(a), Target::Object(b), Target::Object(c)],
        vec![Target::Object(island)],
    ] {
        assert!(try_cast(&s, P0, &HAZELS_NOCTURNE, bad, Payment::from_pool()).is_err());
    }
    let two = cast_resolve(
        &s,
        &HAZELS_NOCTURNE,
        vec![Target::Object(a), Target::Object(b)],
        Payment::from_pool(),
    );
    assert!(two.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(two.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(two.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!((two.player(P1).life, two.player(P0).life), (18, 22));
    // Up to: no targets at all still drains.
    let none = cast_resolve(&s, &HAZELS_NOCTURNE, vec![], Payment::from_pool());
    assert_eq!((none.player(P1).life, none.player(P0).life), (18, 22));
    assert!(none.find_in_hand(P0, &BEAR_CUB).is_none());
}

/// Huskburster Swarm: "This spell costs {1} less to cast for each creature
/// card you own in exile and in your graveyard." Opponents' cards and
/// non-creature cards don't count: here 2 (one in each zone).
#[test]
fn huskburster_swarm_costs_less_for_your_creature_cards_in_exile_and_graveyard() {
    let build = |mana: u32| {
        Scenario::new()
            .hand(P0, &[HUSKBURSTER_SWARM])
            .graveyard(P0, &[BEAR_CUB, ISLAND])
            .graveyard(P1, &[GRIZZLY_BEARS])
            .exile(P0, &[SAVANNAH_LIONS])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, mana)
            .build()
    };
    // {7}{B} - 2 = {5}{B}.
    assert!(
        try_cast(
            &build(4),
            P0,
            &HUSKBURSTER_SWARM,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast_resolve(&build(5), &HUSKBURSTER_SWARM, vec![], Payment::from_pool());
    let swarm = s.find_on_battlefield(P0, &HUSKBURSTER_SWARM).unwrap();
    assert!(s.has_keyword(swarm, Keyword::Menace));
    assert!(s.has_keyword(swarm, Keyword::Deathtouch));
}

/// Maha, Its Feathers Night: "Creatures your opponents control have base
/// toughness 1." Counters and pumps still apply on top; its controller's
/// creatures are unaffected.
#[test]
fn maha_sets_opponents_creatures_base_toughness_to_one() {
    let s = Scenario::new()
        .battlefield(P0, &[MAHA_ITS_FEATHERS_NIGHT, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let maha = s.find_on_battlefield(P0, &MAHA_ITS_FEATHERS_NIGHT).unwrap();
    assert_eq!(s.toughness(angel), Some(2), "base 1 plus the counter");
    assert_eq!(s.power(angel), Some(5));
    assert_eq!(s.toughness(bear), Some(2));
    assert_eq!(s.toughness(maha), Some(5));
    assert!(s.has_keyword(maha, Keyword::Flying));
    assert!(s.has_keyword(maha, Keyword::Trample));
}

/// Maha: "Ward—Discard a card." An opponent targeting it must discard or the
/// spell is countered.
#[test]
fn maha_has_ward_discard_a_card() {
    let build = || {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[MAHA_ITS_FEATHERS_NIGHT])
            .hand(P1, &[MURDER, ISLAND])
            .mana(P1, ManaType::Black, 3)
            .build()
    };
    for (pays, dies) in [(false, false), (true, true)] {
        let s = build();
        let maha = s.find_on_battlefield(P0, &MAHA_ITS_FEATHERS_NIGHT).unwrap();
        let s = cast_from(
            &s,
            P1,
            s.find_in_hand(P1, &MURDER).unwrap(),
            vec![Target::Object(maha)],
            Payment::from_pool(),
        )
        .unwrap();
        let s = resolve_top(&s);
        assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
        let s = if pays {
            let island = s.find_in_hand(P1, &ISLAND).unwrap();
            choose(&s, P1, vec![island])
        } else {
            choose(&s, P1, vec![])
        };
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(
            s.find_on_battlefield(P0, &MAHA_ITS_FEATHERS_NIGHT)
                .is_none(),
            dies,
            "pays: {pays}"
        );
    }
}

/// Moonstone Harbinger: "Whenever you gain or lose life during your turn,
/// Bats you control get +1/+0 and gain deathtouch until end of turn. This
/// ability triggers only once each turn." Two life gains trigger it once;
/// non-Bats are unaffected.
#[test]
fn moonstone_harbinger_pumps_bats_once_per_turn() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                MOONSTONE_HARBINGER,
                MOONRISE_CLERIC,
                GLIDEDIVE_DUO,
                BEAR_CUB,
            ],
        )
        .hand(P0, &[HEALING_SALVE])
        .mana(P0, ManaType::White, 1)
        .build();
    let harbinger = s.find_on_battlefield(P0, &MOONSTONE_HARBINGER).unwrap();
    let cleric = s.find_on_battlefield(P0, &MOONRISE_CLERIC).unwrap();
    let duo = s.find_on_battlefield(P0, &GLIDEDIVE_DUO).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // The Cleric's attack trigger gains life: the first gain this turn.
    let s = attack(&s, P0, &[cleric], P1);
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "the Harbinger trigger");
    let s = resolve_top(&s);
    assert_eq!(s.power(harbinger), Some(2));
    assert_eq!(s.power(cleric), Some(3));
    assert_eq!(s.power(duo), Some(4));
    assert_eq!(s.power(bear), Some(2));
    assert!(s.has_keyword(duo, Keyword::Deathtouch));
    assert!(!s.has_keyword(bear, Keyword::Deathtouch));
    // A second gain this turn doesn't trigger it again.
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &HEALING_SALVE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.stack.is_empty());
    assert_eq!(s.power(harbinger), Some(2));
}

/// Moonstone Harbinger doesn't trigger on life gained during an opponent's
/// turn.
#[test]
fn moonstone_harbinger_ignores_life_gained_on_the_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MOONSTONE_HARBINGER])
        .hand(P0, &[HEALING_SALVE])
        .mana(P0, ManaType::White, 1)
        .build();
    let harbinger = s.find_on_battlefield(P0, &MOONSTONE_HARBINGER).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &HEALING_SALVE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.player(P0).life, 23);
    assert!(s.stack.is_empty());
    assert_eq!(s.power(harbinger), Some(1));
}

/// Moonstone Harbinger: losing life on your own turn triggers it too.
#[test]
fn moonstone_harbinger_triggers_on_life_loss_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[MOONSTONE_HARBINGER])
        .hand(P0, &[DIRESIGHT])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let harbinger = s.find_on_battlefield(P0, &MOONSTONE_HARBINGER).unwrap();
    let s = resolve_top(&cast(&s, P0, &DIRESIGHT, vec![], Payment::from_pool()));
    let s = keep_all(&s);
    assert_eq!(s.stack.len(), 1, "the Harbinger trigger");
    let s = resolve_top(&s);
    assert_eq!(s.power(harbinger), Some(2));
}

// ---------------------------------------------------------------------------

/// Nocturnal Hunger: "Gift a Food. Destroy target creature. If the gift
/// wasn't promised, you lose 2 life." Promised: the opponent creates a Food
/// and you keep your life.
#[test]
fn nocturnal_hunger_with_the_gift_gives_the_opponent_a_food() {
    let s = Scenario::new()
        .hand(P0, &[NOCTURNAL_HUNGER])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_resolve(
        &s,
        &NOCTURNAL_HUNGER,
        vec![Target::Object(angel)],
        gift_to(P1),
    );
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield_named(P1, "Food Token").is_some());
    assert_eq!(s.player(P0).life, 20);
}

/// Nocturnal Hunger without the gift: you lose 2 life.
#[test]
fn nocturnal_hunger_without_the_gift_costs_two_life() {
    let s = Scenario::new()
        .hand(P0, &[NOCTURNAL_HUNGER])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &NOCTURNAL_HUNGER,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_resolve(
        &s,
        &NOCTURNAL_HUNGER,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield_named(P1, "Food Token").is_none());
    assert_eq!(s.player(P0).life, 18);
}

/// Persistent Marshstalker: "This creature gets +1/+0 for each other Rat
/// you control." Opposing Rats and itself don't count.
#[test]
fn persistent_marshstalker_gets_bigger_with_other_rats() {
    let s = Scenario::new()
        .battlefield(P0, &[PERSISTENT_MARSHSTALKER, DAGGERFANG_DUO, WICKS_PATROL])
        .battlefield(P1, &[DAGGERFANG_DUO])
        .build();
    let stalker = s.find_on_battlefield(P0, &PERSISTENT_MARSHSTALKER).unwrap();
    assert_eq!((s.power(stalker), s.toughness(stalker)), (Some(5), Some(1)));
}

/// Persistent Marshstalker: "Threshold — Whenever you attack with one or
/// more Rats, if there are seven or more cards in your graveyard, you may
/// pay {2}{B}. If you do, return this card from your graveyard to the
/// battlefield tapped and attacking."
#[test]
fn persistent_marshstalker_returns_from_the_graveyard_attacking() {
    let build = |filler: usize| {
        let mut gy = vec![PERSISTENT_MARSHSTALKER];
        gy.extend(std::iter::repeat_n(ISLAND, filler));
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[DAGGERFANG_DUO])
            .graveyard(P0, &gy)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    // Seven cards: pay.
    let s = build(6);
    let duo = s.find_on_battlefield(P0, &DAGGERFANG_DUO).unwrap();
    let s = attack(&s, P0, &[duo], P1);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let stalker = s.find_on_battlefield(P0, &PERSISTENT_MARSHSTALKER).unwrap();
    assert!(s.object(stalker).unwrap().tapped);
    assert!(
        s.objects_matching(&ObjectFilter::creature().attacking(), P0, None)
            .contains(&stalker)
    );
    // Declining leaves it there.
    let s = build(6);
    let duo = s.find_on_battlefield(P0, &DAGGERFANG_DUO).unwrap();
    let s = resolve_top(&attack(&s, P0, &[duo], P1));
    let s = pay(&s, P0, None);
    assert!(s.find_in_graveyard(P0, &PERSISTENT_MARSHSTALKER).is_some());
    // Six cards: no trigger.
    let s = build(5);
    let duo = s.find_on_battlefield(P0, &DAGGERFANG_DUO).unwrap();
    let s = attack(&s, P0, &[duo], P1);
    assert!(s.stack.is_empty());
}

/// Persistent Marshstalker: "return this card from your graveyard": a card
/// exiled from the graveyard in response is a new object (400.7) and stays
/// in exile.
#[test]
fn persistent_marshstalker_exiled_in_response_stays_in_exile() {
    let mut gy = vec![PERSISTENT_MARSHSTALKER];
    gy.extend(std::iter::repeat_n(ISLAND, 7));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DAGGERFANG_DUO, KEEN_EYED_CURATOR])
        .graveyard(P0, &gy)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let duo = s.find_on_battlefield(P0, &DAGGERFANG_DUO).unwrap();
    let curator = s.find_on_battlefield(P0, &KEEN_EYED_CURATOR).unwrap();
    let s = attack(&s, P0, &[duo], P1);
    assert_eq!(s.stack.len(), 1);
    let stalker = s.find_in_graveyard(P0, &PERSISTENT_MARSHSTALKER).unwrap();
    let i = ability_index(&s, curator, "Exile target card from a graveyard");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            curator,
            i,
            vec![Target::Object(stalker)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(
        s.find_on_battlefield(P0, &PERSISTENT_MARSHSTALKER)
            .is_none()
    );
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Persistent Marshstalker")
    );
}

/// Persistent Marshstalker's trigger needs a Rat attacking.
#[test]
fn persistent_marshstalker_ignores_attacks_without_rats() {
    let mut gy = vec![PERSISTENT_MARSHSTALKER];
    gy.extend(std::iter::repeat_n(ISLAND, 6));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .graveyard(P0, &gy)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    assert!(s.stack.is_empty());
}

/// Psychic Whorl: "Target opponent discards two cards. Then if you control a
/// Rat, surveil 2."
#[test]
fn psychic_whorl_discards_and_surveils_with_a_rat() {
    for (rat, surveils) in [(true, true), (false, false)] {
        let s = Scenario::new()
            .hand(P0, &[PSYCHIC_WHORL])
            .hand(P1, &[ISLAND, SWAMP, FOREST])
            .battlefield(P0, &[if rat { DAGGERFANG_DUO } else { BEAR_CUB }])
            .library(P0, &[PLAINS, PLAINS, PLAINS])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &PSYCHIC_WHORL,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        let hand = s.player(P1).hand.clone();
        let s = choose(&s, P1, vec![hand[0], hand[1]]);
        assert_eq!(s.player(P1).hand.len(), 1);
        assert_eq!(
            matches!(
                s.pending,
                Some(Decision::EffectChoice {
                    choice: EffectChoice::Surveil { .. },
                    ..
                })
            ),
            surveils,
            "rat: {rat}"
        );
    }
}

/// Ravine Raider: "Menace. {1}{B}: This creature gets +1/+1 until end of
/// turn."
#[test]
fn ravine_raider_pumps_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[RAVINE_RAIDER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let raider = s.find_on_battlefield(P0, &RAVINE_RAIDER).unwrap();
    assert!(s.has_keyword(raider, Keyword::Menace));
    let i = ability_index(&s, raider, "+1/+1");
    let s = resolve_top(&activate(&s, P0, raider, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(raider), s.toughness(raider)), (Some(2), Some(2)));
    let s = resolve_top(&activate(&s, P0, raider, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(raider), Some(3));
    // The mana is spent: a third activation is refused.
    assert!(activate(&s, P0, raider, i, vec![], Payment::from_pool()).is_err());
}

/// Ruthless Negotiation: "Target opponent exiles a card from their hand. If
/// this spell was cast from a graveyard, draw a card. Flashback {4}{B}."
#[test]
fn ruthless_negotiation_makes_the_opponent_exile_a_card() {
    let s = Scenario::new()
        .hand(P0, &[RUTHLESS_NEGOTIATION])
        .hand(P1, &[ISLAND, BEAR_CUB])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUTHLESS_NEGOTIATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let s = choose(&s, P1, vec![island]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(
        s.exile
            .iter()
            .any(|o| s.object(*o).unwrap().card.name == "Island")
    );
    assert_eq!(s.player(P0).hand.len(), 0, "no draw when cast from hand");
}

#[test]
fn ruthless_negotiation_flashback_draws_a_card() {
    let s = Scenario::new()
        .graveyard(P0, &[RUTHLESS_NEGOTIATION])
        .hand(P1, &[ISLAND, BEAR_CUB])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let card = s.find_in_graveyard(P0, &RUTHLESS_NEGOTIATION).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Player(P1)],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let s = choose(&s, P1, vec![island]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
    assert!(s.find_in_graveyard(P0, &RUTHLESS_NEGOTIATION).is_none());
}

/// Scales of Shale: "Affinity for Lizards. Target creature gets +2/+0 and
/// gains lifelink and indestructible until end of turn."
#[test]
fn scales_of_shale_costs_less_with_lizards_and_pumps() {
    let build = |lizards: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[SCALES_OF_SHALE])
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P0, lizards)
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    // {2}{B} with one Black mana needs two Lizards.
    let s = build(&[AGATE_BLADE_ASSASSIN]);
    assert!(
        try_cast(
            &s,
            P0,
            &SCALES_OF_SHALE,
            vec![Target::Object(
                s.find_on_battlefield(P0, &BEAR_CUB).unwrap()
            )],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = build(&[AGATE_BLADE_ASSASSIN, RAVINE_RAIDER]);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_resolve(
        &s,
        &SCALES_OF_SHALE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert_eq!(s.power(bear), Some(4));
    assert!(s.has_keyword(bear, Keyword::Lifelink));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
}

/// Scavenger's Talent: "Whenever one or more creatures you control die,
/// create a Food token. This ability triggers only once each turn." Two
/// deaths in one turn make one Food; an opponent's creature dying makes none.
#[test]
fn scavengers_talent_makes_one_food_per_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SCAVENGERS_TALENT, BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[FELL, MURDER])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // An opponent's creature dying doesn't trigger it.
    let none = cast_resolve(&s, &FELL, vec![Target::Object(angel)], Payment::from_pool());
    assert!(none.stack.is_empty());
    assert!(none.find_on_battlefield_named(P0, "Food Token").is_none());
    // Two of yours dying in one turn: one Food.
    let s = cast_resolve(&s, &FELL, vec![Target::Object(cub)], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_some());
    let s = cast_resolve(
        &s,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert!(s.stack.is_empty(), "once each turn");
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let foods = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Food Token")
        .count();
    assert_eq!(foods, 1);
}

/// Scavenger's Talent level 2: "Whenever you sacrifice a permanent, target
/// player mills two cards."
#[test]
fn scavengers_talent_level_two_mills_when_you_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[SCAVENGERS_TALENT, BONECACHE_OVERSEER])
        .class_level(P0, &SCAVENGERS_TALENT, 2)
        .hand(P0, &[SAVOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_resolve(
        &s,
        &SAVOR,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert!(s.stack.is_empty(), "no sacrifice yet");
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let i = ability_index(&s, food, "Sacrifice this token");
    let s = activate(&s, P0, food, i, vec![], Payment::from_pool()).unwrap();
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).library.len(), 1);
    assert_eq!(
        s.player(P1).graveyard.len(),
        3,
        "Grizzly Bears and two milled"
    );
}

/// Scavenger's Talent level 1 has no sacrifice trigger.
#[test]
fn scavengers_talent_level_one_doesnt_mill_on_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[SCAVENGERS_TALENT])
        .hand(P0, &[SAVOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_resolve(
        &s,
        &SAVOR,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let i = ability_index(&s, food, "Sacrifice this token");
    let s = resolve_top(&activate(&s, P0, food, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).library.len(), 3);
}

/// Scavenger's Talent level 3: "At the beginning of your end step, you may
/// sacrifice three other nonland permanents. If you do, return a creature
/// card from your graveyard to the battlefield with a finality counter on
/// it."
#[test]
fn scavengers_talent_level_three_sacrifices_for_a_reanimation() {
    let build = |others: &[OracleId]| {
        Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[SCAVENGERS_TALENT, ISLAND])
            .battlefield(P0, others)
            .class_level(P0, &SCAVENGERS_TALENT, 3)
            .graveyard(P0, &[SERRA_ANGEL, SAVANNAH_LIONS])
            .build()
    };
    let s = build(&[BEAR_CUB, BEAR_CUB, GRIZZLY_BEARS]);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let talent = s.find_on_battlefield(P0, &SCAVENGERS_TALENT).unwrap();
    for bad in [island, talent] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![bad]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let mut victims: Vec<_> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name.contains("Bear"))
        .collect();
    victims.truncate(3);
    let angel_card = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, victims);
    // Any creature card in the graveyard, the sacrificed ones included.
    let s = choose(&s, P0, vec![angel_card]);
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(
        s.object(angel).unwrap().counter(&CounterKind::finality()),
        1
    );
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
}

/// Scavenger's Talent level 3 declined: nothing is sacrificed or returned.
#[test]
fn scavengers_talent_level_three_can_decline() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[SCAVENGERS_TALENT, BEAR_CUB, BEAR_CUB, GRIZZLY_BEARS])
        .class_level(P0, &SCAVENGERS_TALENT, 3)
        .graveyard(P0, &[SERRA_ANGEL])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Sinister Monolith: "At the beginning of combat on your turn, each
/// opponent loses 1 life and you gain 1 life."
#[test]
fn sinister_monolith_drains_at_the_beginning_of_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[SINISTER_MONOLITH])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!((s.player(P1).life, s.player(P0).life), (19, 21));
}

/// Sinister Monolith: "{T}, Pay 2 life, Sacrifice this artifact: Draw two
/// cards. Activate only as a sorcery."
#[test]
fn sinister_monolith_sacrifices_to_draw_two_at_sorcery_speed() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[SINISTER_MONOLITH])
        .unknown_library(P0, 3)
        .build();
    let monolith = s.find_on_battlefield(P0, &SINISTER_MONOLITH).unwrap();
    let i = ability_index(&s, monolith, "Draw two cards");
    assert!(activate(&s, P0, monolith, i, vec![], Payment::default()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[SINISTER_MONOLITH])
        .unknown_library(P0, 3)
        .build();
    let monolith = s.find_on_battlefield(P0, &SINISTER_MONOLITH).unwrap();
    let s = resolve_top(&activate(&s, P0, monolith, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
    assert!(s.find_on_battlefield(P0, &SINISTER_MONOLITH).is_none());
}

/// Stargaze: "Look at twice X cards from the top of your library. Put X
/// cards from among them into your hand and the rest into your graveyard.
/// You lose X life."
#[test]
fn stargaze_puts_x_of_twice_x_cards_in_hand() {
    let s = Scenario::new()
        .hand(P0, &[STARGAZE])
        .library(P0, &[ISLAND, SWAMP, FOREST, PLAINS, MOUNTAIN])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let top = s.player(P0).library.clone();
    let s = resolve_top(&cast_x(&s, P0, &STARGAZE, vec![], 2, Payment::from_pool()));
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![top[0]]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "exactly X cards"
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![top[0], top[4]]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only among the top four"
    );
    let s = choose(&s, P0, vec![top[0], top[3]]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 3, "Stargaze and the two rest");
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P0).life, 18);
}

/// Starlit Soothsayer: "Flying. At the beginning of your end step, if you
/// gained or lost life this turn, surveil 1."
#[test]
fn starlit_soothsayer_surveils_after_gaining_or_losing_life() {
    let build = || {
        Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[STARLIT_SOOTHSAYER])
            .hand(P0, &[HEALING_SALVE, DIRESIGHT])
            .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let end =
        |s: &GameState| advance_until(s, |s| s.turn.step == Step::End && s.priority.is_some());
    // Nothing happened: no trigger.
    let s = end(&build());
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none());
    // Life gained.
    let s = resolve_top(&cast_mode(
        &build(),
        P0,
        &HEALING_SALVE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
        Some(0),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
    // Life lost (Diresight's 2 life; its surveil is answered first).
    let s = resolve_top(&cast(
        &build(),
        P0,
        &DIRESIGHT,
        vec![],
        Payment::from_pool(),
    ));
    let s = keep_all(&s);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
}

/// Thought-Stalker Warlock: "When this creature enters, choose target
/// opponent. If they lost life this turn, they reveal their hand, you choose
/// a nonland card from it, and they discard that card. Otherwise, they
/// discard a card."
#[test]
fn thought_stalker_warlock_takes_a_nonland_card_if_they_lost_life() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK, THOUGHT_STALKER_WARLOCK])
        .hand(P1, &[ISLAND, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast_resolve(&s, &SHOCK, vec![Target::Player(P1)], Payment::from_pool());
    let s = resolve_top(&cast(
        &s,
        P0,
        &THOUGHT_STALKER_WARLOCK,
        vec![],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![island]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land"
    );
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
}

#[test]
fn thought_stalker_warlock_makes_them_discard_otherwise() {
    let s = Scenario::new()
        .hand(P0, &[THOUGHT_STALKER_WARLOCK])
        .hand(P1, &[ISLAND, BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THOUGHT_STALKER_WARLOCK,
        vec![],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    // They choose what to discard: the land, not the card P0 would pick.
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let s = choose(&s, P1, vec![island]);
    assert!(s.find_in_graveyard(P1, &ISLAND).is_some());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
}

/// Valley Rotcaller: "Menace. Whenever this creature attacks, each opponent
/// loses X life and you gain X life, where X is the number of other
/// Squirrels, Bats, Lizards, and Rats you control."
#[test]
fn valley_rotcaller_drains_for_other_squirrels_bats_lizards_and_rats() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                VALLEY_ROTCALLER,
                AGATE_BLADE_ASSASSIN,
                GLIDEDIVE_DUO,
                DAGGERFANG_DUO,
                BEAR_CUB,
            ],
        )
        .battlefield(P1, &[BONEBIND_ORATOR])
        .build();
    let rotcaller = s.find_on_battlefield(P0, &VALLEY_ROTCALLER).unwrap();
    assert!(s.has_keyword(rotcaller, Keyword::Menace));
    let s = attack_and_resolve(&s, &[rotcaller]);
    // Lizard, Bat Lizard (once), Rat Squirrel (once): three others.
    assert_eq!((s.player(P1).life, s.player(P0).life), (17, 23));
}

/// Wick, the Whorled Mind: "Whenever Wick or another Rat you control enters,
/// create a 1/1 black Snail creature token if you don't control a Snail.
/// Otherwise, put a +1/+1 counter on a Snail you control."
#[test]
fn wick_makes_a_snail_then_grows_it() {
    let s = Scenario::new()
        .hand(P0, &[WICK_THE_WHORLED_MIND, DAGGERFANG_DUO, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = cast_resolve(&s, &WICK_THE_WHORLED_MIND, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let snail = s.find_on_battlefield_named(P0, "Snail Token").unwrap();
    assert_eq!((s.power(snail), s.toughness(snail)), (Some(1), Some(1)));
    // A non-Rat doesn't trigger it.
    let s = cast_resolve(&s, &BEAR_CUB, vec![], Payment::from_pool());
    assert!(s.stack.is_empty());
    // Another Rat: a counter on the Snail, not a second Snail.
    let mut s = resolve_top(&cast(&s, P0, &DAGGERFANG_DUO, vec![], Payment::from_pool()));
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match &s.pending {
            // Daggerfang Duo's own "you may mill".
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            }) => option(&s, P0, 0),
            Some(Decision::EffectChoice { .. }) => choose(&s, P0, vec![snail]),
            _ => resolve_top(&s),
        };
    }
    assert_eq!(counters(&s, snail), 1);
    assert_eq!(
        s.permanents_controlled_by(P0)
            .into_iter()
            .filter(|id| s.object(*id).unwrap().card.name == "Snail Token")
            .count(),
        1
    );
}

/// Wick, the Whorled Mind: "{U}{B}{R}, Sacrifice a Snail: Wick deals damage
/// equal to the sacrificed creature's power to each opponent. Then draw
/// cards equal to the sacrificed creature's power."
#[test]
fn wick_sacrifices_a_snail_for_damage_and_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[WICK_THE_WHORLED_MIND])
        .permanent(P0, {
            let mut t = mtg_engine::cards::token(&mtg_engine::cards::token_ids::SNAIL).unwrap();
            t.power = Some(3);
            t
        })
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .build();
    let wick = s.find_on_battlefield(P0, &WICK_THE_WHORLED_MIND).unwrap();
    let snail = s.find_on_battlefield_named(P0, "Snail Token").unwrap();
    let i = ability_index(&s, wick, "Sacrifice a Snail");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            wick,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(snail)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield_named(P0, "Snail Token").is_none());
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Wick's Patrol: "When this creature enters, mill three cards. When you do,
/// target creature an opponent controls gets -X/-X until end of turn, where
/// X is the greatest mana value among cards in your graveyard."
#[test]
fn wicks_patrol_shrinks_by_the_greatest_mana_value_in_your_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[WICKS_PATROL])
        .graveyard(P0, &[SERRA_ANGEL])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_resolve(&s, &WICKS_PATROL, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 1, "milled three");
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "your own creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(), "-5/-5");
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Wick's Patrol with only lands in the graveyard: X is 0.
#[test]
fn wicks_patrol_with_only_lands_in_the_graveyard_does_nothing() {
    let s = Scenario::new()
        .hand(P0, &[WICKS_PATROL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_resolve(&s, &WICKS_PATROL, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
}

/// Darkstar Augur: "Offspring {B}. Flying. At the beginning of your upkeep,
/// reveal the top card of your library and put that card into your hand.
/// You lose life equal to its mana value." The offspring token is a 1/1
/// flying copy.
#[test]
fn darkstar_augur_offspring_is_a_one_one_flier() {
    let s = Scenario::new()
        .hand(P0, &[DARKSTAR_AUGUR])
        .mana(P0, ManaType::Black, 4)
        .build();
    let mut paid = Payment::from_pool();
    paid.additional.push(AdditionalCost::Offspring(0));
    let g = resolve_top(&cast(&s, P0, &DARKSTAR_AUGUR, vec![], paid));
    assert_eq!(g.stack.len(), 1, "the offspring trigger");
    let g = resolve_top(&g);
    let augurs = g.find_all_on_battlefield(P0, &DARKSTAR_AUGUR);
    assert_eq!(augurs.len(), 2);
    let token = augurs
        .into_iter()
        .find(|id| g.object(*id).unwrap().card.is_token)
        .unwrap();
    assert_eq!(g.power(token), Some(1));
    assert_eq!(g.toughness(token), Some(1));
    assert!(g.has_keyword(token, Keyword::Flying));
}

/// Darkstar Augur's upkeep trigger: the top card goes to hand and its
/// controller loses life equal to its mana value.
#[test]
fn darkstar_augur_reveals_and_loses_life() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P0)
        .step(Step::Untap)
        .battlefield(P0, &[DARKSTAR_AUGUR])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && s.priority.is_some());
    let life = s.player(P0).life;
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).life, life - 1);
}

fn food() -> CardDefinition {
    cards::token(&cards::token_ids::FOOD).unwrap()
}

/// Feed the Cycle: "As an additional cost to cast this spell, forage or pay
/// {B}. Destroy target creature or planeswalker." Foraging with a Food
/// saves the {B}; without it the {B} is paid.
#[test]
fn feed_the_cycle_forages_or_pays_black() {
    let s = Scenario::new()
        .hand(P0, &[FEED_THE_CYCLE])
        .permanent(P0, food())
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let paid = cast(
        &s,
        P0,
        &FEED_THE_CYCLE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    assert_eq!(paid.player(P0).mana_pool.total(), 0, "{{1}}{{B}} and {{B}}");
    assert!(
        resolve_top(&paid)
            .find_in_graveyard(P1, &BEAR_CUB)
            .is_some()
    );
    let mut forage = Payment::from_pool();
    forage.additional.push(AdditionalCost::Sacrifice(food));
    let foraged = cast(&s, P0, &FEED_THE_CYCLE, vec![Target::Object(cub)], forage);
    assert_eq!(foraged.player(P0).mana_pool.total(), 1);
    assert!(
        foraged
            .find_on_battlefield_named(P0, "Food Token")
            .is_none()
    );
}

/// Osteomancer Adept: "{T}: Until end of turn, you may cast creature
/// spells from your graveyard by foraging in addition to paying their
/// other costs. If you cast a spell this way, that creature enters with a
/// finality counter on it."
#[test]
fn osteomancer_adept_casts_creatures_from_the_graveyard_by_foraging() {
    let s = Scenario::new()
        .battlefield(P0, &[OSTEOMANCER_ADEPT])
        .graveyard(P0, &[BEAR_CUB, FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Green, 2)
        .build();
    let adept = s.find_on_battlefield(P0, &OSTEOMANCER_ADEPT).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let others: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| *id != cub)
        .collect();
    let forage = Payment {
        additional: others.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::from_pool()
    };
    assert!(
        cast_from(&s, P0, cub, vec![], forage.clone()).is_err(),
        "not yet"
    );
    let i = ability_index(&s, adept, "Until end of turn");
    let s = resolve_top(&activate(&s, P0, adept, i, vec![], Payment::default()).unwrap());
    assert!(
        cast_from(&s, P0, cub, vec![], Payment::from_pool()).is_err(),
        "foraging is required"
    );
    let s = resolve_top(&cast_from(&s, P0, cub, vec![], forage).unwrap());
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.object(bear).unwrap().counter(&CounterKind::finality()), 1);
    assert!(s.player(P0).graveyard.is_empty(), "three cards exiled");
}

/// Rottenmouth Viper: "As an additional cost to cast this spell, you may
/// sacrifice any number of nonland permanents. This spell costs {1} less to
/// cast for each permanent sacrificed this way. Whenever this creature
/// enters or attacks, put a blight counter on it. Then for each blight
/// counter on it, each opponent loses 4 life unless that player sacrifices
/// a nonland permanent of their choice or discards a card."
#[test]
fn rottenmouth_viper_costs_less_per_sacrifice_and_punishes() {
    let s = Scenario::new()
        .hand(P0, &[ROTTENMOUTH_VIPER])
        .battlefield(P0, &[BEAR_CUB, SOL_RING])
        .mana(P0, ManaType::Black, 4)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let pay = Payment {
        additional: vec![
            AdditionalCost::Sacrifice(cub),
            AdditionalCost::Sacrifice(ring),
        ],
        ..Payment::from_pool()
    };
    let s = cast(&s, P0, &ROTTENMOUTH_VIPER, vec![], pay);
    assert_eq!(s.player(P0).mana_pool.total(), 0, "{{5}}{{B}} less {{2}}");
    let s = resolve_top(&resolve_top(&s));
    let viper = s.find_on_battlefield(P0, &ROTTENMOUTH_VIPER).unwrap();
    assert_eq!(
        s.object(viper)
            .unwrap()
            .counter(&CounterKind::Named("blight".into())),
        1
    );
    // Nothing to sacrifice or discard: the opponent loses 4.
    assert_eq!(s.player(P1).life, 16);
}

// ---------------------------------------------------------------------------

fn offspring_paid() -> Payment {
    let mut paid = Payment::from_pool();
    paid.additional.push(AdditionalCost::Offspring(0));
    paid
}

/// Iridescent Vinelasher: "Landfall — Whenever a land you control enters,
/// this creature deals 1 damage to target opponent." The offspring copy is a
/// 1/1 with the same landfall.
#[test]
fn iridescent_vinelasher_pings_on_landfall_and_has_a_token_copy() {
    let s = Scenario::new()
        .hand(P0, &[IRIDESCENT_VINELASHER, ISLAND])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &IRIDESCENT_VINELASHER,
        vec![],
        offspring_paid(),
    ));
    let s = resolve_top(&s);
    let all = s.find_all_on_battlefield(P0, &IRIDESCENT_VINELASHER);
    assert_eq!(all.len(), 2);
    let token = all
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .unwrap();
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(1)));
    // One land: both copies trigger.
    let s = play_land(&s, P0, &ISLAND);
    let mut s = s;
    while matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P1).life, 18);
}

/// Iridescent Vinelasher without offspring: one creature, one ping, and a
/// land an opponent plays doesn't trigger it.
#[test]
fn iridescent_vinelasher_unpaid_makes_no_token() {
    let s = Scenario::new()
        .hand(P0, &[IRIDESCENT_VINELASHER, ISLAND])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &IRIDESCENT_VINELASHER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.find_all_on_battlefield(P0, &IRIDESCENT_VINELASHER).len(),
        1
    );
    assert!(s.stack.is_empty());
    let s = play_land(&s, P0, &ISLAND);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

/// Starscape Cleric: "Flying. This creature can't block. Whenever you gain
/// life, each opponent loses 1 life."
#[test]
fn starscape_cleric_drains_when_you_gain_life() {
    let s = Scenario::new()
        .battlefield(P0, &[STARSCAPE_CLERIC])
        .hand(P0, &[HEALING_SALVE])
        .mana(P0, ManaType::White, 1)
        .build();
    let cleric = s.find_on_battlefield(P0, &STARSCAPE_CLERIC).unwrap();
    assert!(s.has_keyword(cleric, Keyword::Flying));
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &HEALING_SALVE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
        Some(0),
    ));
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 19));
}

/// Starscape Cleric: the opponent's life gain doesn't trigger it.
#[test]
fn starscape_cleric_ignores_the_opponents_life_gain() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[STARSCAPE_CLERIC])
        .hand(P1, &[HEALING_SALVE])
        .mana(P1, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P1,
        &HEALING_SALVE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

/// Starscape Cleric can't block.
#[test]
fn starscape_cleric_cant_block() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STARSCAPE_CLERIC, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let cleric = s.find_on_battlefield(P0, &STARSCAPE_CLERIC).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[lions], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let declare = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker,
                    attacker: lions,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(cleric).is_err());
    assert!(declare(cub).is_ok());
}

/// Starscape Cleric: offspring {2}{B}: a 1/1 flying copy that also drains.
#[test]
fn starscape_cleric_offspring_copy_is_a_one_one_flier() {
    let s = Scenario::new()
        .hand(P0, &[STARSCAPE_CLERIC])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &STARSCAPE_CLERIC, vec![], offspring_paid()));
    let s = resolve_top(&s);
    let all = s.find_all_on_battlefield(P0, &STARSCAPE_CLERIC);
    assert_eq!(all.len(), 2);
    let token = all
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .unwrap();
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(1)));
    assert!(s.has_keyword(token, Keyword::Flying));
}

/// Thornplate Intimidator: "When this creature enters, target opponent loses
/// 3 life unless they sacrifice a nonland permanent of their choice or
/// discard a card." All three outcomes.
#[test]
fn thornplate_intimidator_punishes_unless_they_sacrifice_or_discard() {
    let build = || {
        Scenario::new()
            .hand(P0, &[THORNPLATE_INTIMIDATOR])
            .battlefield(P1, &[BEAR_CUB, ISLAND])
            .hand(P1, &[SWAMP])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let start = || {
        let s = resolve_top(&cast(
            &build(),
            P0,
            &THORNPLATE_INTIMIDATOR,
            vec![],
            Payment::from_pool(),
        ));
        let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            s
        };
        resolve_top(&s)
    };
    // Decline: lose 3.
    let s = choose(&start(), P1, vec![]);
    assert_eq!(s.player(P1).life, 17);
    // Discard.
    let s = start();
    let swamp = s.find_in_hand(P1, &SWAMP).unwrap();
    let s = choose(&s, P1, vec![swamp]);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_in_graveyard(P1, &SWAMP).is_some());
    // Sacrifice a nonland permanent; a land isn't allowed.
    let s = start();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![island]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P1, vec![cub]);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// Thornplate Intimidator with offspring: the 1/1 copy has the enters
/// trigger too, so the opponent is asked twice.
#[test]
fn thornplate_intimidator_offspring_copy_triggers_again() {
    let s = Scenario::new()
        .hand(P0, &[THORNPLATE_INTIMIDATOR])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &THORNPLATE_INTIMIDATOR,
        vec![],
        offspring_paid(),
    ));
    let mut guard = 0;
    while (!s.stack.is_empty() || s.pending.is_some()) && guard < 20 {
        guard += 1;
        s = match &s.pending {
            Some(Decision::TriggerTargets { .. }) => {
                choose_targets(&s, P0, vec![Target::Player(P1)])
            }
            Some(_) => choose(&s, P1, vec![]),
            None => resolve_top(&s),
        };
    }
    // Nothing to sacrifice or discard: both triggers cost 3 life.
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(
        s.find_all_on_battlefield(P0, &THORNPLATE_INTIMIDATOR).len(),
        2
    );
}

/// Season of Loss: "{P} — Each player sacrifices a creature of their choice.
/// {P}{P} — Draw a card for each creature that died under your control this
/// turn." Both modes in one cast: your sacrificed creature counts.
#[test]
fn season_of_loss_sacrifices_then_draws_for_creatures_that_died() {
    let s = Scenario::new()
        .hand(P0, &[SEASON_OF_LOSS])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let season = s.find_in_hand(P0, &SEASON_OF_LOSS).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, season)
            .payment(Payment::from_pool())
            .modes(vec![0, 1])
            .build(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).hand.len(), 1, "only your creature counts");
}

/// Season of Loss: "{P}{P}{P} — Each opponent loses X life, where X is the
/// number of creature cards in your graveyard." Non-creature cards and the
/// opponent's graveyard don't count.
#[test]
fn season_of_loss_drains_for_creature_cards_in_your_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[SEASON_OF_LOSS])
        .graveyard(P0, &[BEAR_CUB, GRIZZLY_BEARS, ISLAND])
        .graveyard(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let season = s.find_in_hand(P0, &SEASON_OF_LOSS).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, season)
            .payment(Payment::from_pool())
            .modes(vec![2])
            .build(),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

/// Season of Loss: five {P} at most: three of the {P} mode is fine; the {P}{P}{P}
/// mode twice (six) is refused; modes can repeat.
#[test]
fn season_of_loss_is_limited_to_five_pawprints() {
    let s = Scenario::new()
        .hand(P0, &[SEASON_OF_LOSS])
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, SERRA_ANGEL, SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let season = s.find_in_hand(P0, &SEASON_OF_LOSS).unwrap();
    let cast_with = |modes: Vec<usize>| {
        apply(
            &s,
            GameAction::cast(P0, season)
                .payment(Payment::from_pool())
                .modes(modes)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_with(vec![2, 2]).is_err(), "six pawprints");
    assert!(cast_with(vec![1, 1, 1]).is_err(), "six pawprints");
    assert!(
        cast_with(vec![0, 0, 0, 0, 0]).is_ok(),
        "the same mode five times"
    );
    assert!(cast_with(vec![1, 2]).is_ok(), "five pawprints");
    assert!(cast_with(vec![2, 1]).is_err(), "in the order written");
}

/// Season of Loss: creatures that died earlier this turn count for its draw
/// mode, an opponent's don't.
#[test]
fn season_of_loss_counts_creatures_that_died_earlier_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[SEASON_OF_LOSS, FELL, MURDER])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 5)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_resolve(&s, &FELL, vec![Target::Object(cub)], Payment::from_pool());
    let s = cast_resolve(
        &s,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let season = s.find_in_hand(P0, &SEASON_OF_LOSS).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, season)
            .payment(Payment::from_pool())
            .modes(vec![1])
            .build(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Camellia, the Seedmiser: "Menace. Other Squirrels you control have
/// menace." Other Squirrels only, and only yours.
#[test]
fn camellia_gives_other_squirrels_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[CAMELLIA_THE_SEEDMISER, DAGGERFANG_DUO, BEAR_CUB])
        .battlefield(P1, &[VALLEY_ROTCALLER])
        .build();
    let camellia = s.find_on_battlefield(P0, &CAMELLIA_THE_SEEDMISER).unwrap();
    let duo = s.find_on_battlefield(P0, &DAGGERFANG_DUO).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &VALLEY_ROTCALLER).unwrap();
    assert!(s.has_keyword(camellia, Keyword::Menace));
    assert!(s.has_keyword(duo, Keyword::Menace), "a Squirrel Rat");
    assert!(!s.has_keyword(cub, Keyword::Menace));
    assert!(s.has_keyword(theirs, Keyword::Menace), "its own menace");
    let plain = Scenario::new().battlefield(P0, &[DAGGERFANG_DUO]).build();
    let plain_duo = plain.find_on_battlefield(P0, &DAGGERFANG_DUO).unwrap();
    assert!(!plain.has_keyword(plain_duo, Keyword::Menace));
}

/// Camellia: "Whenever you sacrifice one or more Foods, create a 1/1 green
/// Squirrel creature token." Sacrificing a non-Food doesn't.
#[test]
fn camellia_makes_a_squirrel_when_you_sacrifice_a_food() {
    let s = Scenario::new()
        .battlefield(P0, &[CAMELLIA_THE_SEEDMISER])
        .permanent(P0, food())
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let i = ability_index(&s, food, "Sacrifice this token");
    let s = activate(&s, P0, food, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    let squirrel = s.find_on_battlefield_named(P0, "Squirrel Token").unwrap();
    assert_eq!(
        (s.power(squirrel), s.toughness(squirrel)),
        (Some(1), Some(1))
    );
    assert!(s.has_keyword(squirrel, Keyword::Menace), "Camellia's gift");
}

/// Camellia: "{2}, Forage: Put a +1/+1 counter on each other Squirrel you
/// control." Foraging by exiling three cards from the graveyard.
#[test]
fn camellia_forages_by_exiling_for_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[CAMELLIA_THE_SEEDMISER, DAGGERFANG_DUO, BEAR_CUB])
        .battlefield(P1, &[VALLEY_ROTCALLER])
        .graveyard(P0, &[ISLAND, SWAMP, FOREST, PLAINS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let camellia = s.find_on_battlefield(P0, &CAMELLIA_THE_SEEDMISER).unwrap();
    let duo = s.find_on_battlefield(P0, &DAGGERFANG_DUO).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &VALLEY_ROTCALLER).unwrap();
    let i = ability_index(&s, camellia, "Forage");
    let three: Vec<_> = [&ISLAND, &SWAMP, &FOREST]
        .iter()
        .map(|c| s.find_in_graveyard(P0, c).unwrap())
        .collect();
    // Two cards aren't enough.
    assert!(
        activate(
            &s,
            P0,
            camellia,
            i,
            vec![],
            Payment {
                additional: three[..2]
                    .iter()
                    .map(|id| AdditionalCost::Exile(*id))
                    .collect(),
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
    let s = activate(
        &s,
        P0,
        camellia,
        i,
        vec![],
        Payment {
            additional: three.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(counters(&s, duo), 1);
    assert_eq!(counters(&s, camellia), 0, "each other Squirrel");
    assert_eq!(counters(&s, cub), 0);
    assert_eq!(counters(&s, theirs), 0, "only yours");
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Camellia: foraging by sacrificing a Food is also sacrificing a Food, so
/// it makes a Squirrel as well.
#[test]
fn camellia_forages_by_sacrificing_a_food() {
    let s = Scenario::new()
        .battlefield(P0, &[CAMELLIA_THE_SEEDMISER, DAGGERFANG_DUO])
        .permanent(P0, food())
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let camellia = s.find_on_battlefield(P0, &CAMELLIA_THE_SEEDMISER).unwrap();
    let duo = s.find_on_battlefield(P0, &DAGGERFANG_DUO).unwrap();
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let i = ability_index(&s, camellia, "Forage");
    let s = activate(
        &s,
        P0,
        camellia,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(food)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let mut s = s;
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_none());
    assert!(s.find_on_battlefield_named(P0, "Squirrel Token").is_some());
    // The ability's counters go on each other Squirrel as it resolves.
    assert_eq!(counters(&s, duo), 1);
}

/// Wick's Patrol: "mill three cards. When you do, …": with two cards in the
/// library it mills them, but the reflexive ability doesn't trigger (the
/// card's ruling).
#[test]
fn wicks_patrol_needs_three_cards_milled_for_its_reflexive_trigger() {
    let s = Scenario::new()
        .hand(P0, &[WICKS_PATROL])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast_resolve(&s, &WICKS_PATROL, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 2, "milled what it could");
    assert!(
        s.pending.is_none() && s.stack.is_empty(),
        "no reflexive trigger"
    );
}

/// Wick, the Whorled Mind: "Whenever Wick or another Rat you control
/// enters": Wick triggers it even when it isn't a Rat (creatures lose all
/// creature types).
#[test]
fn wick_triggers_for_itself_without_its_creature_types() {
    let eraser = CardDefinition::enchantment(OracleId::new("Type Eraser"), "Type Eraser", "{0}")
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::creature(),
            changes: CharacteristicChanges {
                lose_all_creature_types: true,
                ..Default::default()
            },
        }));
    let s = Scenario::new()
        .permanent(P0, eraser)
        .hand(P0, &[WICK_THE_WHORLED_MIND])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast_resolve(&s, &WICK_THE_WHORLED_MIND, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "Wick's enters trigger");
}

/// Wick, the Whorled Mind: "Wick or another Rat you control enters" is any
/// Rat permanent, a noncreature changeling artifact entering too.
#[test]
fn wick_triggers_for_a_noncreature_rat() {
    let s = Scenario::new()
        .battlefield(P0, &[WICK_THE_WHORLED_MIND])
        .hand(P0, &[FIRDOCH_CORE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &FIRDOCH_CORE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    // The Core is a Snail as well, so Wick puts a counter on it instead of
    // making a token.
    let core = s.find_on_battlefield(P0, &FIRDOCH_CORE).unwrap();
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![core])
    } else {
        s
    };
    assert_eq!(
        s.object(core)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert!(s.find_on_battlefield_named(P0, "Snail Token").is_none());
}

// ----- Each player sacrifices at once (rule 101.4) ------------------------------

/// P0's "Whenever one or more creatures die, you gain 1 life.": a group of
/// creatures dying at the same time is one event, so one life.
fn sweep_mourner() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-mourner"), "Mourner", "{0}").with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::dies(ObjectFilter::creature())),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever one or more creatures die, you gain 1 life."),
    )
}

/// Resolves the stack, answering each sacrifice with creatures first and
/// declining each payment.
fn sweep_drive(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..60 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice:
                    EffectChoice::Sacrifice {
                        count, candidates, ..
                    },
                ..
            }) => {
                let mut picks = candidates.clone();
                picks.sort_by_key(|id| !s.object(*id).is_some_and(|o| o.card.is_creature()));
                picks.truncate(count);
                choose(&s, player, picks)
            }
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::PayCost { .. },
                ..
            }) => pay(&s, player, None),
            Some(_) => break,
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Season of Loss (ruling): "each player sacrifices a creature": all the
/// chosen creatures are sacrificed simultaneously, one event.
#[test]
fn season_of_loss_sacrifices_are_one_event() {
    let s = Scenario::new()
        .hand(P0, &[SEASON_OF_LOSS])
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, sweep_mourner())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let season = s.find_in_hand(P0, &SEASON_OF_LOSS).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, season)
            .payment(Payment::from_pool())
            .modes(vec![0])
            .build(),
    ));
    let s = sweep_drive(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).life, 21, "one event");
}
