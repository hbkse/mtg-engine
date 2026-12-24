//! Behaviour tests for the black Time Spiral "Timeshifted" (TSB) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Avatar of Woe: with ten or more creature cards in all graveyards it costs
/// {6} less; otherwise full price.
#[test]
fn avatar_of_woe_costs_six_less_with_ten_creatures_in_graveyards() {
    let build = |in_yards: usize| {
        let mine = vec![GRIZZLY_BEARS; in_yards / 2];
        let theirs = vec![GRIZZLY_BEARS; in_yards - in_yards / 2];
        Scenario::new()
            .hand(P0, &[AVATAR_OF_WOE])
            .graveyard(P0, &mine)
            .graveyard(P1, &theirs)
            .mana(P0, ManaType::Black, 2)
            .build()
    };
    let s = build(10);
    let s = settle(&cast(&s, P0, &AVATAR_OF_WOE, vec![], Payment::from_pool()));
    let avatar = bf(&s, P0, &AVATAR_OF_WOE);
    assert_eq!((s.power(avatar), s.toughness(avatar)), (Some(6), Some(5)));
    assert!(s.has_keyword(avatar, Keyword::Fear));
    let s = build(9);
    assert!(try_cast(&s, P0, &AVATAR_OF_WOE, vec![], Payment::from_pool()).is_err());
}

/// Avatar of Woe: "{T}: Destroy target creature. It can't be regenerated."
#[test]
fn avatar_of_woe_destroys_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[AVATAR_OF_WOE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let avatar = bf(&s, P0, &AVATAR_OF_WOE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, avatar, "Destroy target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            avatar,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).is_none());
}

/// Conspiracy: choose a creature type; creatures you control (and creature
/// cards you own outside the battlefield) are only that type.
#[test]
fn conspiracy_makes_your_creatures_the_chosen_type() {
    let s = Scenario::new()
        .hand(P0, &[CONSPIRACY, HILL_GIANT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = settle(&cast(&s, P0, &CONSPIRACY, vec![], Payment::from_pool()));
    let s = name(&s, P0, "Goblin");
    let s = settle(&s);
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let chars = s.characteristics(mine).unwrap();
    assert!(chars.has_subtype("Goblin"));
    assert!(!chars.has_subtype("Bear"), "its other types are lost");
    assert!(s.characteristics(theirs).unwrap().has_subtype("Bear"));
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let chars = s.characteristics(giant).unwrap();
    assert!(chars.has_subtype("Goblin"));
    assert!(!chars.has_subtype("Giant"));
}

/// Darkness: prevent all combat damage that would be dealt this turn.
#[test]
fn darkness_prevents_all_combat_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[DARKNESS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P1, &[giant], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(&s, P0, &DARKNESS, vec![], Payment::from_pool()));
    let s = to_declare_blockers(&s);
    let s = try_declare_blocks(&s, P0, &[(bears, giant)]).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.object(bears).unwrap().damage, 0);
    assert_eq!(s.object(giant).unwrap().damage, 0);
    assert_eq!(s.player(P0).life, 20);
}

/// Dauthi Slayer: shadow (can't be blocked by a non-shadow creature) and it
/// attacks each combat if able.
#[test]
fn dauthi_slayer_has_shadow_and_must_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DAUTHI_SLAYER, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let slayer = bf(&s, P0, &DAUTHI_SLAYER);
    assert!(s.has_keyword(slayer, Keyword::Shadow));
    let mine = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS)[0];
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    assert!(
        try_declare_attack(&s, P0, &[mine], P1).is_err(),
        "must attack"
    );
    let s = try_declare_attack(&s, P0, &[slayer], P1).unwrap();
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(theirs, slayer)]).is_err());
}

/// Faceless Butcher: exile another target creature (not optional); when it leaves the
/// battlefield, return the exiled card under its owner's control.
#[test]
fn faceless_butcher_exiles_and_returns() {
    let s = Scenario::new()
        .hand(P0, &[FACELESS_BUTCHER])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FACELESS_BUTCHER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    exiled(&s, &HILL_GIANT);
}

/// Faceless Butcher: when it dies, the exiled creature returns.
#[test]
fn faceless_butcher_returns_the_creature_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[FACELESS_BUTCHER, SHOCK, SHOCK])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FACELESS_BUTCHER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let mut s = settle(&s);
    let butcher = bf(&s, P0, &FACELESS_BUTCHER);
    for _ in 0..2 {
        s = settle(&cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(butcher)],
            Payment::from_pool(),
        ));
    }
    assert!(s.find_on_battlefield(P0, &FACELESS_BUTCHER).is_none());
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_some(),
        "back under P1"
    );
}

/// Funeral Charm: choose one: a discard; +2/-1; or swampwalk.
#[test]
fn funeral_charm_has_three_modes() {
    let build = || {
        Scenario::new()
            .hand(P0, &[FUNERAL_CHARM])
            .hand(P1, &[GRIZZLY_BEARS])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    let s = build();
    let card = s.find_in_hand(P0, &FUNERAL_CHARM).unwrap();
    let discard = settle(&cast_mode(
        &s,
        P0,
        &FUNERAL_CHARM,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    ));
    let _ = card;
    let discard = match &discard.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Discard { .. },
            ..
        }) => {
            let hand = discard.player(P1).hand.clone();
            choose(&discard, P1, hand)
        }
        _ => discard,
    };
    assert!(discard.player(P1).hand.is_empty());
    let s = build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let pump = settle(&cast_mode(
        &s,
        P0,
        &FUNERAL_CHARM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(
        (pump.power(bears), pump.toughness(bears)),
        (Some(4), Some(1))
    );
    let s = build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let walk = settle(&cast_mode(
        &s,
        P0,
        &FUNERAL_CHARM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(2),
    ));
    assert!(walk.has_keyword(bears, Keyword::Swampwalk));
}

/// Shadow Guildmage: "{U}, {T}: Put target creature you control on top of its
/// owner's library."
#[test]
fn shadow_guildmage_tucks_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SHADOW_GUILDMAGE, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let guildmage = bf(&s, P0, &SHADOW_GUILDMAGE);
    let theirs = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS)[0];
    let giant = bf(&s, P0, &HILL_GIANT);
    let i = ability_index(&s, guildmage, "on top of its owner's library");
    assert!(
        activate(
            &s,
            P0,
            guildmage,
            i,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "only your creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            guildmage,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Hill Giant");
}

/// Shadow Guildmage: "{R}, {T}: 1 damage to any target and 1 damage to you."
#[test]
fn shadow_guildmage_pings_at_a_price() {
    let s = Scenario::new()
        .battlefield(P0, &[SHADOW_GUILDMAGE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let guildmage = bf(&s, P0, &SHADOW_GUILDMAGE);
    let i = ability_index(&s, guildmage, "1 damage to any target");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            guildmage,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 19);
}

/// Soul Collector: flying; whenever a creature dealt damage by it this turn
/// dies, return that card to the battlefield under your control.
#[test]
fn soul_collector_steals_the_creatures_it_kills() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SOUL_COLLECTOR])
        .battlefield(P1, &[FLYING_MEN])
        .build();
    let collector = bf(&s, P0, &SOUL_COLLECTOR);
    let men = bf(&s, P1, &FLYING_MEN);
    assert!(s.has_keyword(collector, Keyword::Flying));
    let s = to_declare_blockers(&attack(&s, P0, &[collector], P1));
    let s = try_declare_blocks(&s, P1, &[(men, collector)]).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let s = settle(&s);
    let back = bf(&s, P0, &FLYING_MEN);
    assert_eq!(s.object(back).unwrap().controller, P0);
    assert_eq!(s.object(back).unwrap().owner, P1);
}

/// Soul Collector: morph {B}{B}{B}.
#[test]
fn soul_collector_morphs() {
    let s = Scenario::new()
        .hand(P0, &[SOUL_COLLECTOR])
        .mana(P0, ManaType::Black, 6)
        .build();
    let card = s.find_in_hand(P0, &SOUL_COLLECTOR).unwrap();
    let morph = || Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    };
    let s = act(&s, GameAction::cast(P0, card).payment(morph()).build());
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(morph()).build(),
    );
    assert!(!s.object(id).unwrap().face_down);
}

/// Undead Warchief: Zombie spells you cast cost {1} less; Zombie creatures
/// you control get +2/+1.
#[test]
fn undead_warchief_helps_zombies() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDEAD_WARCHIEF])
        .battlefield(P1, &[WITHERED_WRETCH])
        .hand(P0, &[ABATTOIR_GHOUL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let warchief = bf(&s, P0, &UNDEAD_WARCHIEF);
    assert_eq!(
        (s.power(warchief), s.toughness(warchief)),
        (Some(3), Some(2))
    );
    let theirs = bf(&s, P1, &WITHERED_WRETCH);
    assert_eq!(s.power(theirs), Some(2), "only your Zombies");
    // Abattoir Ghoul {3}{B} costs {2}{B}.
    let s = settle(&cast(&s, P0, &ABATTOIR_GHOUL, vec![], Payment::from_pool()));
    let ghoul = bf(&s, P0, &ABATTOIR_GHOUL);
    assert_eq!((s.power(ghoul), s.toughness(ghoul)), (Some(5), Some(3)));
}

/// Undertaker: "{B}, {T}, Discard a card: Return target creature card from
/// your graveyard to your hand."
#[test]
fn undertaker_raises_a_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDERTAKER])
        .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let undertaker = bf(&s, P0, &UNDERTAKER);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let i = ability_index(&s, undertaker, "Return target creature card");
    let pay = || Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, undertaker, i, vec![Target::Object(shock)], pay()).is_err(),
        "only a creature card"
    );
    let s =
        resolve_top(&activate(&s, P0, undertaker, i, vec![Target::Object(bears)], pay()).unwrap());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Withered Wretch: "{1}: Exile target card from a graveyard" (any
/// graveyard).
#[test]
fn withered_wretch_exiles_from_any_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[WITHERED_WRETCH])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let wretch = bf(&s, P0, &WITHERED_WRETCH);
    let card = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, wretch, "Exile target card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            wretch,
            i,
            vec![Target::Object(card)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    exiled(&s, &GRIZZLY_BEARS);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
}
