//! Behaviour tests for the multicolored Shards of Alara (ALA) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text and rulings.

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

fn permanents_named(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Casts a modal spell from `player`'s hand with the chosen modes.
fn cast_modes(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(player, card).unwrap();
    apply(
        s,
        GameAction::cast(player, id)
            .targets(targets)
            .payment(Payment::from_pool())
            .modes(modes)
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Casts a "choose one" spell from `player`'s hand with mode `mode`.
fn cast_mode(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    mode: usize,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(player, card).unwrap();
    apply(
        s,
        GameAction::cast(player, id)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Answers P0's pending card choices with every candidate and resolves.
/// Declines further casts from a pile (answers `CastAnyOf` with 0).
fn stop_casting(s: &GameState) -> GameState {
    let mut s = s.clone();
    while matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { .. },
            ..
        })
    ) {
        s = option(&s, P0, 0);
    }
    s
}

fn all(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..8 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(&s, P0, candidates.clone()),
            Some(other) => panic!("unexpected decision {other:?}"),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Agony Warp: -3/-0 on one target creature and -0/-3 on another; both
/// targets may be the same creature.
#[test]
fn agony_warp_shrinks_two_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[AGONY_WARP])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(
        &s,
        P0,
        &AGONY_WARP,
        vec![Target::Object(giant), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((t.power(giant), t.toughness(giant)), (Some(0), Some(3)));
    assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    // The same creature twice: -3/-3.
    let t = resolve_top(&cast(
        &s,
        P0,
        &AGONY_WARP,
        vec![Target::Object(giant), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Ajani Vengeant: +1 keeps a permanent tapped through its controller's
/// next untap step (other permanents untap); -2 is 3 damage and 3 life;
/// -7 destroys all lands of a player.
#[test]
fn ajani_vengeant_plus_one_keeps_a_permanent_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_VENGEANT])
        .battlefield_tapped(P1, &[FOREST, ISLAND])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let ajani = bf(&s, P0, &AJANI_VENGEANT);
    let forest = bf(&s, P1, &FOREST);
    let island = bf(&s, P1, &ISLAND);
    let t = settle(
        &activate(
            &s,
            P0,
            ajani,
            0,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(t.object(ajani).unwrap().counter(&CounterKind::Loyalty), 4);
    let t = advance_until(&t, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(t.object(forest).unwrap().tapped);
    assert!(!t.object(island).unwrap().tapped);
}

#[test]
fn ajani_vengeant_minus_two_and_minus_seven() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_VENGEANT, FOREST])
        .battlefield(P1, &[FOREST, ISLAND, GRIZZLY_BEARS])
        .build();
    let ajani = bf(&s, P0, &AJANI_VENGEANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let t = settle(
        &activate(
            &s,
            P0,
            ajani,
            1,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(t.player(P0).life, 23);
    assert_eq!(t.object(ajani).unwrap().counter(&CounterKind::Loyalty), 1);
    let t = settle(
        &activate(
            &s,
            P0,
            ajani,
            1,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(t.player(P1).life, 17);
    // The ultimate needs seven loyalty.
    assert!(
        activate(
            &s,
            P0,
            ajani,
            2,
            vec![Target::Player(P1)],
            Payment::default()
        )
        .is_err()
    );
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_VENGEANT, FOREST])
        .battlefield(P1, &[FOREST, ISLAND, GRIZZLY_BEARS])
        .counters(P0, &AJANI_VENGEANT, CounterKind::Loyalty, 4)
        .build();
    let ajani = bf(&s, P0, &AJANI_VENGEANT);
    let t = settle(
        &activate(
            &s,
            P0,
            ajani,
            2,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(t.find_on_battlefield(P1, &FOREST).is_none());
    assert!(t.find_on_battlefield(P1, &ISLAND).is_none());
    assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(t.find_on_battlefield(P0, &FOREST).is_some());
}

/// Bant Charm: destroy an artifact; a creature to the bottom of its
/// owner's library; counter an instant (not a creature) spell.
#[test]
fn bant_charm_modes() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[BANT_CHARM])
            .battlefield(P1, &[MARBLE_CHALICE, GRIZZLY_BEARS])
            .library(P1, &[FOREST, ISLAND])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .build()
    };
    let s = setup();
    let chalice = bf(&s, P1, &MARBLE_CHALICE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let t = resolve_top(&cast_mode(&s, P0, &BANT_CHARM, 0, vec![Target::Object(chalice)]).unwrap());
    assert!(t.find_on_battlefield(P1, &MARBLE_CHALICE).is_none());
    // A creature isn't an artifact (Bears can't be mode 0's target).
    assert!(cast_mode(&s, P0, &BANT_CHARM, 0, vec![Target::Object(bears)]).is_err());
    let t = resolve_top(&cast_mode(&s, P0, &BANT_CHARM, 1, vec![Target::Object(bears)]).unwrap());
    assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(t.player(P1).library.len(), 3);
    let last = *t.player(P1).library.last().unwrap();
    assert_eq!(t.object(last).unwrap().card.name, "Grizzly Bears");
}

#[test]
fn bant_charm_counters_only_instants() {
    let setup = |card: OracleId, targets: bool| {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P0, &[BANT_CHARM])
            .hand(P1, std::slice::from_ref(&card))
            .battlefield(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P1, ManaType::Red, 4)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = cast(
            &s,
            P1,
            &card,
            if targets {
                vec![Target::Object(bears)]
            } else {
                vec![]
            },
            Payment::from_pool(),
        );
        act(&s, GameAction::pass(P1))
    };
    let s = setup(LIGHTNING_BOLT, true);
    let bolt = spell_at(&s, 0);
    let t = resolve_stack(&cast_mode(&s, P0, &BANT_CHARM, 2, vec![Target::Object(bolt)]).unwrap());
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(t.player(P1).graveyard.len(), 1);
    // A creature spell isn't an instant.
    let s = setup(HILL_GIANT, false);
    let giant = spell_at(&s, 0);
    assert!(cast_mode(&s, P0, &BANT_CHARM, 2, vec![Target::Object(giant)]).is_err());
}

/// Blightning: 3 damage to a player and they discard two; against a
/// planeswalker its controller discards.
#[test]
fn blightning_damages_and_discards() {
    let s = Scenario::new()
        .hand(P0, &[BLIGHTNING])
        .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let t = resolve_stack(&cast(
        &s,
        P0,
        &BLIGHTNING,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P1).life, 17);
    assert!(t.player(P1).hand.is_empty());
    assert_eq!(t.player(P1).graveyard.len(), 2);
    let s = Scenario::new()
        .hand(P0, &[BLIGHTNING])
        .battlefield(P1, &[AJANI_VENGEANT])
        .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ajani = bf(&s, P1, &AJANI_VENGEANT);
    let t = resolve_stack(&cast(
        &s,
        P0,
        &BLIGHTNING,
        vec![Target::Object(ajani)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &AJANI_VENGEANT).is_none());
    assert_eq!(t.player(P1).life, 20);
    assert!(t.player(P1).hand.is_empty());
    // A creature isn't a legal target.
    let s = Scenario::new()
        .hand(P0, &[BLIGHTNING])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &BLIGHTNING,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Blood Cultist: {T}: 1 damage to a creature; a +1/+1 counter whenever a
/// creature it damaged this turn dies, from its own ping or later damage.
#[test]
fn blood_cultist_grows_when_its_victims_die() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOOD_CULTIST])
        .battlefield(P1, &[SAVANNAH_LIONS, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = bf(&s, P0, &BLOOD_CULTIST);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let counters = |s: &GameState| {
        s.object(c)
            .map(|o| o.counter(&CounterKind::PlusOnePlusOne))
            .unwrap()
    };
    // The 2/1 dies to the ping.
    let t = settle(
        &activate(
            &s,
            P0,
            c,
            0,
            vec![Target::Object(lions)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(t.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(counters(&t), 1);
    assert_eq!((t.power(c), t.toughness(c)), (Some(2), Some(2)));
    // The 2/2 survives the ping, then a Bolt finishes it: the Cultist
    // damaged it this turn.
    let t = settle(
        &activate(
            &s,
            P0,
            c,
            0,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(counters(&t), 0);
    let t = settle(&cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(counters(&t), 1);
    // A creature it didn't damage dying doesn't count.
    let t = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(counters(&t), 0);
}

/// Branching Bolt: one or both modes, each with its own target (flying or
/// not flying).
#[test]
fn branching_bolt_modes() {
    let s = Scenario::new()
        .battlefield(P1, &[CLOUDHEATH_DRAKE, HILL_GIANT])
        .hand(P0, &[BRANCHING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let drake = bf(&s, P1, &CLOUDHEATH_DRAKE);
    let giant = bf(&s, P1, &HILL_GIANT);
    let both = settle(
        &cast_modes(
            &s,
            P0,
            &BRANCHING_BOLT,
            vec![0, 1],
            vec![Target::Object(drake), Target::Object(giant)],
        )
        .unwrap(),
    );
    assert!(both.find_on_battlefield(P1, &CLOUDHEATH_DRAKE).is_none());
    assert!(both.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let first = settle(
        &cast_modes(
            &s,
            P0,
            &BRANCHING_BOLT,
            vec![0],
            vec![Target::Object(drake)],
        )
        .unwrap(),
    );
    assert!(first.find_on_battlefield(P1, &CLOUDHEATH_DRAKE).is_none());
    assert!(first.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let second = settle(
        &cast_modes(
            &s,
            P0,
            &BRANCHING_BOLT,
            vec![1],
            vec![Target::Object(giant)],
        )
        .unwrap(),
    );
    assert!(second.find_on_battlefield(P1, &CLOUDHEATH_DRAKE).is_some());
    assert!(second.find_on_battlefield(P1, &HILL_GIANT).is_none());
    // The flying mode can't target a creature without flying, nor the
    // other way round.
    assert!(
        cast_modes(
            &s,
            P0,
            &BRANCHING_BOLT,
            vec![0],
            vec![Target::Object(giant)]
        )
        .is_err()
    );
    assert!(
        cast_modes(
            &s,
            P0,
            &BRANCHING_BOLT,
            vec![1],
            vec![Target::Object(drake)]
        )
        .is_err()
    );
}

/// Brilliant Ultimatum: exile the top five; an opponent separates them;
/// from the pile you choose you may play a land (one land play) and cast
/// spells free; what's left stays exiled.
#[test]
fn brilliant_ultimatum_plays_a_pile() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[BRILLIANT_ULTIMATUM])
            .library(
                P0,
                &[FOREST, PLAINS, GRIZZLY_BEARS, HILL_GIANT, SWAMP, ISLAND],
            )
            .mana(P0, ManaType::White, 2)
            .mana(P0, ManaType::Blue, 3)
            .mana(P0, ManaType::Black, 2)
            .build()
    };
    let s = setup();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRILLIANT_ULTIMATUM,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(exiled_owned_by(&s, P0).len(), 5);
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::SeparatePiles { cards, .. },
            ..
        }) => cards.clone(),
        other => panic!("expected P1 to separate, got {other:?}"),
    };
    let lands = s.find_on_battlefield(P0, &FOREST);
    assert!(lands.is_none());
    // Pile one: Forest, Plains; pile two: the rest.
    let named = |n: &str| {
        *cards
            .iter()
            .find(|c| s.object(**c).unwrap().card.name == n)
            .unwrap()
    };
    let forest = named("Forest");
    let plains = named("Plains");
    let s2 = choose(&s, P1, vec![forest, plains]);
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::ChoosePile { .. },
        ..
    }) = &s2.pending
    else {
        panic!("expected P0 to choose a pile, got {:?}", s2.pending);
    };
    let s3 = option(&s2, P0, 0);
    let Some(Decision::EffectChoice {
        choice:
            EffectChoice::CastAnyOf {
                lands,
                cards,
                free: is_free,
                ..
            },
        ..
    }) = s3.pending.clone()
    else {
        panic!("expected the cast choice, got {:?}", s3.pending);
    };
    assert!(is_free);
    assert!(cards.is_empty());
    assert_eq!(lands.len(), 2);
    let s4 = act(&s3, GameAction::play_land(P0, lands[0]).build());
    assert_eq!(
        permanents_named(&s4, "Forest").len() + permanents_named(&s4, "Plains").len(),
        1
    );
    // Only one land play: the other land is refused.
    assert!(
        apply(
            &s4,
            GameAction::play_land(P0, lands[1]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s5 = option(&s4, P0, 0);
    assert!(s5.pending.is_none());
    assert_eq!(exiled_owned_by(&s5, P0).len(), 4);
    // The other pile: spells cast free.
    let s = setup();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRILLIANT_ULTIMATUM,
        vec![],
        Payment::from_pool(),
    ));
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::SeparatePiles { cards, .. },
            ..
        }) => cards.clone(),
        other => panic!("expected a separation, got {other:?}"),
    };
    let forest = *cards
        .iter()
        .find(|c| s.object(**c).unwrap().card.name == "Forest")
        .unwrap();
    let s = choose(&s, P1, vec![forest]);
    let s = option(&s, P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastAnyOf { cards, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the cast choice, got {:?}", s.pending);
    };
    let creature = cards
        .iter()
        .copied()
        .find(|c| s.object(*c).unwrap().card.name == "Grizzly Bears");
    let bears = creature.expect("Grizzly Bears is in the chosen pile");
    let s = cast_from(&s, P0, bears, vec![], free()).unwrap();
    let s = resolve_stack(&stop_casting(&s));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Broodmate Dragon: flying, and a 4/4 flying red Dragon token when it
/// enters.
#[test]
fn broodmate_dragon_makes_a_dragon() {
    let s = Scenario::new()
        .hand(P0, &[BROODMATE_DRAGON])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &BROODMATE_DRAGON,
        vec![],
        Payment::from_pool(),
    )));
    let dragon = bf(&s, P0, &BROODMATE_DRAGON);
    assert!(s.has_keyword(dragon, Keyword::Flying));
    let token = permanents_named(&s, "Dragon Token");
    assert_eq!(token.len(), 1);
    assert_eq!(
        (s.power(token[0]), s.toughness(token[0])),
        (Some(4), Some(4))
    );
    assert!(s.has_keyword(token[0], Keyword::Flying));
}

/// Bull Cerodon: vigilance and haste (it attacks the turn it's cast and
/// stays untapped).
#[test]
fn bull_cerodon_has_vigilance_and_haste() {
    let s = Scenario::new()
        .hand(P0, &[BULL_CERODON])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = resolve_top(&cast(&s, P0, &BULL_CERODON, vec![], Payment::from_pool()));
    let b = bf(&s, P0, &BULL_CERODON);
    assert!(s.has_keyword(b, Keyword::Vigilance));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[b], P1);
    assert!(!s.object(b).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 15);
}

/// Carrion Thrash: when it dies you may pay {2} to return another
/// creature card from your graveyard (declined: nothing; with only itself
/// there, no target).
#[test]
fn carrion_thrash_returns_another_creature() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[CARRION_THRASH])
            .graveyard(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[BLAZE])
            .mana(P0, ManaType::Red, 7)
            .build()
    };
    let kill = |s: &GameState| {
        let thrash = bf(s, P0, &CARRION_THRASH);
        cast_x(
            s,
            P0,
            &BLAZE,
            vec![Target::Object(thrash)],
            4,
            Payment::from_pool(),
        )
    };
    let s = resolve_top(&kill(&setup()));
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    let paid = resolve_stack(&paid);
    assert!(paid.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&kill(&setup()));
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert!(declined.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
    assert!(declined.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    // Only Carrion Thrash in the graveyard: it can't target itself.
    let s = Scenario::new()
        .battlefield(P0, &[CARRION_THRASH])
        .hand(P0, &[BLAZE])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_stack(&kill(&s));
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &CARRION_THRASH).is_some());
    // It may target a creature that died with it (Wrath of God).
    let s = Scenario::new()
        .battlefield(P0, &[CARRION_THRASH, SAVANNAH_LIONS])
        .hand(P0, &[WRATH_OF_GOD])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
}

fn try_choose(s: &GameState, objects: &[ObjectId]) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseObjects {
            player: P0,
            objects: objects.to_vec(),
        },
        &ApplyFlags::NONE,
    )
}

fn candidates_named(s: &GameState, name: &str) -> Vec<ObjectId> {
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a card choice");
    };
    candidates
        .iter()
        .copied()
        .filter(|c| s.object(*c).unwrap().card.name == name)
        .collect()
}

/// Clarion Ultimatum: choose five permanents you control and search for a
/// card with the same name as each, onto the battlefield tapped.
#[test]
fn clarion_ultimatum_fetches_same_named_cards() {
    let s = Scenario::new()
        .hand(P0, &[CLARION_ULTIMATUM])
        .battlefield(P0, &[FOREST, FOREST, PLAINS, ISLAND, GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST, FOREST, PLAINS, GRIZZLY_BEARS, SWAMP])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLARION_ULTIMATUM,
        vec![],
        Payment::from_pool(),
    ));
    // Exactly five permanents: all chosen; two Forests find two Forests
    // (not the third), Plains and Bears one each, no Island in the library.
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    // Three Forests are offered; only two may be taken (two Forests were
    // chosen), with the Plains and the Bears.
    let mut picks = vec![];
    let mut forests = 0;
    for c in candidates {
        let name = s.object(c).unwrap().card.name.clone();
        if name == "Forest" {
            forests += 1;
            if forests > 2 {
                continue;
            }
        }
        picks.push(c);
    }
    assert!(try_choose(&s, &picks[..]).is_ok());
    let all_forests = candidates_named(&s, "Forest");
    assert!(try_choose(&s, &all_forests).is_err());
    let s = choose(&s, P0, picks);
    assert!(s.pending.is_none());
    let tapped_new = s
        .permanents()
        .filter(|o| o.controller == P0 && o.tapped)
        .count();
    let forests = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Forest")
        .count();
    assert_eq!(forests, 4);
    assert!(tapped_new >= 4);
    assert_eq!(s.player(P0).library.len(), 1 + 1);
}

/// Clarion Ultimatum with fewer than five permanents chooses each of them.
#[test]
fn clarion_ultimatum_with_fewer_than_five_permanents() {
    let s = Scenario::new()
        .hand(P0, &[CLARION_ULTIMATUM])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLARION_ULTIMATUM,
        vec![],
        Payment::from_pool(),
    ));
    let mut s = s;
    for _ in 0..4 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(&s, P0, candidates.clone()),
            Some(other) => panic!("unexpected decision {other:?}"),
            None => break,
        };
    }
    assert_eq!(permanents_named(&s, "Grizzly Bears").len(), 2);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
}

/// Clarion Ultimatum with more than five permanents: each card found shares
/// its name with a different chosen one, not with one left out.
#[test]
fn clarion_ultimatum_counts_only_the_chosen_permanents() {
    let s = Scenario::new()
        .hand(P0, &[CLARION_ULTIMATUM])
        .battlefield(P0, &[FOREST, FOREST, PLAINS, ISLAND, SWAMP, GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLARION_ULTIMATUM,
        vec![],
        Payment::from_pool(),
    ));
    // One of the two Forests is left out.
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let five: Vec<_> = s
        .permanents()
        .map(|o| o.id)
        .filter(|id| *id != forest)
        .collect();
    assert_eq!(five.len(), 5);
    let s = choose(&s, P0, five);
    let forests = candidates_named(&s, "Forest");
    assert_eq!(forests.len(), 2);
    assert!(try_choose(&s, &forests).is_err());
    assert!(try_choose(&s, &forests[..1]).is_ok());
}

/// Cruel Ultimatum: the opponent sacrifices a creature, discards three
/// and loses 5; you return a creature card, draw three and gain 5.
#[test]
fn cruel_ultimatum_both_halves() {
    let s = Scenario::new()
        .hand(P0, &[CRUEL_ULTIMATUM])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[SWAMP, ISLAND, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let t = all(&resolve_top(&cast(
        &s,
        P0,
        &CRUEL_ULTIMATUM,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )));
    assert!(t.pending.is_none(), "{:?}", t.pending);
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(t.player(P1).hand.is_empty());
    assert_eq!(t.player(P1).life, 15);
    assert!(t.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(t.player(P0).hand.len(), 1 + 3);
    assert_eq!(t.player(P0).life, 25);
    // Yourself isn't a legal target.
    assert!(
        try_cast(
            &s,
            P0,
            &CRUEL_ULTIMATUM,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Cruel Ultimatum with nothing to sacrifice, discard or return: the rest
/// still happens.
#[test]
fn cruel_ultimatum_with_nothing_to_take() {
    let s = Scenario::new()
        .hand(P0, &[CRUEL_ULTIMATUM])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let t = resolve_stack(&cast(
        &s,
        P0,
        &CRUEL_ULTIMATUM,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P1).life, 15);
    assert_eq!(t.player(P0).life, 25);
    assert_eq!(t.player(P0).hand.len(), 3);
}

/// Deft Duelist: first strike and shroud (nobody can target it).
#[test]
fn deft_duelist_has_first_strike_and_shroud() {
    let s = Scenario::new()
        .battlefield(P0, &[DEFT_DUELIST])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let d = bf(&s, P0, &DEFT_DUELIST);
    assert!(s.has_keyword(d, Keyword::FirstStrike));
    assert!(s.has_keyword(d, Keyword::Shroud));
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(d)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Empyrial Archangel: flying, shroud, and all damage that would be dealt
/// to you is dealt to it instead (not damage to your opponent).
#[test]
fn empyrial_archangel_takes_the_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[EMPYRIAL_ARCHANGEL])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .active_player(P1)
        .build();
    let a = bf(&s, P0, &EMPYRIAL_ARCHANGEL);
    assert!(s.has_keyword(a, Keyword::Flying));
    assert!(s.has_keyword(a, Keyword::Shroud));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(a)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P0).life, 20);
    assert_eq!(t.object(a).unwrap().damage, 3);
    // Its controller's own damage to the opponent isn't redirected.
    let s = Scenario::new()
        .battlefield(P0, &[EMPYRIAL_ARCHANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let a = bf(&s, P0, &EMPYRIAL_ARCHANGEL);
    let t = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P1).life, 17);
    assert_eq!(t.object(a).unwrap().damage, 0);
}

/// Esper Charm: destroy an enchantment, draw two, or target player
/// discards two.
#[test]
fn esper_charm_modes() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[ESPER_CHARM])
            .battlefield(P1, &[OOZE_GARDEN, GRIZZLY_BEARS])
            .hand(P1, &[SWAMP, ISLAND])
            .library(P0, &[FOREST, FOREST, FOREST])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    let s = setup();
    let garden = bf(&s, P1, &OOZE_GARDEN);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let t = resolve_top(&cast_mode(&s, P0, &ESPER_CHARM, 0, vec![Target::Object(garden)]).unwrap());
    assert!(t.find_on_battlefield(P1, &OOZE_GARDEN).is_none());
    assert!(cast_mode(&s, P0, &ESPER_CHARM, 0, vec![Target::Object(bears)]).is_err());
    let t = resolve_top(&cast_mode(&s, P0, &ESPER_CHARM, 1, vec![]).unwrap());
    assert_eq!(t.player(P0).hand.len(), 2);
    let t = resolve_stack(&cast_mode(&s, P0, &ESPER_CHARM, 2, vec![Target::Player(P1)]).unwrap());
    assert!(t.player(P1).hand.is_empty());
    assert_eq!(t.player(P1).graveyard.len(), 2);
}

/// Fire-Field Ogre: first strike; unearth {U}{B}{R}.
#[test]
fn fire_field_ogre_unearths() {
    let s = Scenario::new()
        .graveyard(P0, &[FIRE_FIELD_OGRE])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let card = s.find_in_graveyard(P0, &FIRE_FIELD_OGRE).unwrap();
    let i = ability_index(&s, card, "Unearth");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let o = bf(&s, P0, &FIRE_FIELD_OGRE);
    assert!(s.has_keyword(o, Keyword::FirstStrike));
    assert!(s.has_keyword(o, Keyword::Haste));
    assert_eq!((s.power(o), s.toughness(o)), (Some(4), Some(2)));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &FIRE_FIELD_OGRE).is_none());
    assert!(s.find_in_graveyard(P0, &FIRE_FIELD_OGRE).is_none());
}

/// Goblin Deathraiders: trample (a 3/1 blocked by a 2/1 tramples over 2).
#[test]
fn goblin_deathraiders_tramples() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GOBLIN_DEATHRAIDERS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let g = bf(&s, P0, &GOBLIN_DEATHRAIDERS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    assert!(s.has_keyword(g, Keyword::Trample));
    let s = attack(&s, P0, &[g], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareBlockers);
    let s = block(&s, P1, lions, g);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18);
}

/// Godsire: vigilance and "{T}: create an 8/8 red, green and white Beast".
#[test]
fn godsire_makes_beasts() {
    let s = Scenario::new().battlefield(P0, &[GODSIRE]).build();
    let g = bf(&s, P0, &GODSIRE);
    assert!(s.has_keyword(g, Keyword::Vigilance));
    let i = ability_index(&s, g, "Beast");
    let t = settle(&activate(&s, P0, g, i, vec![], Payment::default()).unwrap());
    let beasts = permanents_named(&t, "Beast Token");
    assert_eq!(beasts.len(), 1);
    assert_eq!(
        (t.power(beasts[0]), t.toughness(beasts[0])),
        (Some(8), Some(8))
    );
    let colors = t.characteristics(beasts[0]).unwrap().colors;
    assert_eq!(colors.len(), 3);
    assert!(t.object(g).unwrap().tapped);
    // Tapped, it can't do it again.
    assert!(activate(&t, P0, g, i, vec![], Payment::default()).is_err());
}

/// Answers P0's pending trigger targets (as given), yes-no, payments and
/// card choices, and resolves the stack.
fn run(s: &GameState, targets: Vec<Target>, yes: bool) -> GameState {
    let mut s = s.clone();
    for _ in 0..16 {
        s = match &s.pending {
            Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, targets.clone()),
            Some(Decision::EffectChoice {
                choice: EffectChoice::PayCost { .. },
                ..
            }) => pay(&s, P0, yes.then(Payment::from_pool)),
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(&s, P0, candidates.clone()),
            Some(_) => option(&s, P0, usize::from(yes)),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

fn attackers(attackers: &[OracleId], extra: &[OracleId]) -> (GameState, Vec<ObjectId>) {
    let mut all = attackers.to_vec();
    all.extend_from_slice(extra);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &all)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let ids = attackers.iter().map(|c| bf(&s, P0, c)).collect();
    (s, ids)
}

/// Grixis Charm: bounce a permanent, -4/-4, or +2/+0 for your creatures.
#[test]
fn grixis_charm_modes() {
    let s = Scenario::new()
        .hand(P0, &[GRIXIS_CHARM])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let forest = bf(&s, P1, &FOREST);
    let t =
        resolve_top(&cast_mode(&s, P0, &GRIXIS_CHARM, 0, vec![Target::Object(forest)]).unwrap());
    assert!(t.find_in_hand(P1, &FOREST).is_some());
    let t = resolve_top(&cast_mode(&s, P0, &GRIXIS_CHARM, 1, vec![Target::Object(giant)]).unwrap());
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let t = resolve_top(&cast_mode(&s, P0, &GRIXIS_CHARM, 2, vec![]).unwrap());
    assert_eq!((t.power(mine), t.toughness(mine)), (Some(4), Some(2)));
    assert_eq!(t.power(giant), Some(3));
}

/// Hellkite Overlord: flying, trample, haste; {R}: +1/+0; {B}{G}:
/// regenerate (it survives lethal damage).
#[test]
fn hellkite_overlord_pumps_and_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[HELLKITE_OVERLORD])
        .hand(P0, &[BLAZE])
        .mana(P0, ManaType::Red, 10)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let h = bf(&s, P0, &HELLKITE_OVERLORD);
    for k in [Keyword::Flying, Keyword::Trample, Keyword::Haste] {
        assert!(s.has_keyword(h, k));
    }
    let pump = ability_index(&s, h, "+1/+0");
    let regen = ability_index(&s, h, "Regenerate");
    let t = resolve_top(&activate(&s, P0, h, pump, vec![], Payment::from_pool()).unwrap());
    assert_eq!(t.power(h), Some(9));
    let t = resolve_top(&activate(&s, P0, h, regen, vec![], Payment::from_pool()).unwrap());
    let t = resolve_stack(&cast_x(
        &t,
        P0,
        &BLAZE,
        vec![Target::Object(h)],
        8,
        Payment::from_pool(),
    ));
    let t = act(&t, GameAction::pass(P0));
    assert!(t.find_on_battlefield(P0, &HELLKITE_OVERLORD).is_some());
    assert!(t.object(h).unwrap().tapped);
}

/// Hindering Light: counters a spell that targets you or a permanent you
/// control (even with other targets), then you draw; not one that targets
/// only the opponent's things.
#[test]
fn hindering_light_counters_spells_aimed_at_you() {
    let setup = |card: OracleId, targets: &dyn Fn(&GameState) -> Vec<Target>| {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P0, &[HINDERING_LIGHT])
            .hand(P1, std::slice::from_ref(&card))
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P1, ManaType::Red, 1)
            .mana(P1, ManaType::Blue, 1)
            .mana(P1, ManaType::Black, 1)
            .build();
        let t = targets(&s);
        let s = cast(&s, P1, &card, t, Payment::from_pool());
        act(&s, GameAction::pass(P1))
    };
    let bolt_me = |_: &GameState| vec![Target::Player(P0)];
    let s = setup(LIGHTNING_BOLT, &bolt_me);
    let spell = spell_at(&s, 0);
    let t = resolve_stack(&cast(
        &s,
        P0,
        &HINDERING_LIGHT,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P0).life, 20);
    assert!(t.find_in_hand(P0, &FOREST).is_some());
    // A permanent you control, together with an opponent's creature.
    let split = |s: &GameState| {
        vec![
            Target::Object(bf(s, P1, &HILL_GIANT)),
            Target::Object(bf(s, P0, &GRIZZLY_BEARS)),
        ]
    };
    let s = setup(AGONY_WARP, &split);
    let spell = spell_at(&s, 0);
    let t = resolve_stack(&cast(
        &s,
        P0,
        &HINDERING_LIGHT,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(t.find_in_hand(P0, &FOREST).is_some());
    let bears = bf(&t, P0, &GRIZZLY_BEARS);
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(2), Some(2)));
    // Aimed at the opponent's own creature: not a legal target.
    let own = |s: &GameState| vec![Target::Object(bf(s, P1, &HILL_GIANT))];
    let s = setup(LIGHTNING_BOLT, &own);
    let spell = spell_at(&s, 0);
    assert!(
        try_cast(
            &s,
            P0,
            &HINDERING_LIGHT,
            vec![Target::Object(spell)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Jhessian Infiltrator can't be blocked.
#[test]
fn jhessian_infiltrator_is_unblockable() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[JHESSIAN_INFILTRATOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let j = bf(&s, P0, &JHESSIAN_INFILTRATOR);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[j], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareBlockers);
    assert!(try_declare_blocks(&s, P1, &[(bears, j)]).is_err());
}

/// Jund Charm: exile a player's graveyard, 2 damage to each creature, or
/// two +1/+1 counters.
#[test]
fn jund_charm_modes() {
    let s = Scenario::new()
        .hand(P0, &[JUND_CHARM])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[FOREST])
        .graveyard(P1, &[ISLAND, SWAMP])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let mine = bf(&s, P0, &HILL_GIANT);
    let t = resolve_top(&cast_mode(&s, P0, &JUND_CHARM, 0, vec![Target::Player(P1)]).unwrap());
    assert!(t.player(P1).graveyard.is_empty());
    // Yours stays (plus the resolved Charm).
    assert_eq!(t.player(P0).graveyard.len(), 2);
    let t = resolve_top(&cast_mode(&s, P0, &JUND_CHARM, 1, vec![]).unwrap());
    assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(t.object(mine).unwrap().damage, 2);
    let t = resolve_top(&cast_mode(&s, P0, &JUND_CHARM, 2, vec![Target::Object(mine)]).unwrap());
    assert_eq!((t.power(mine), t.toughness(mine)), (Some(5), Some(5)));
}

/// Kederekt Creeper: menace and deathtouch.
#[test]
fn kederekt_creeper_keywords() {
    let s = Scenario::new().battlefield(P0, &[KEDEREKT_CREEPER]).build();
    let k = bf(&s, P0, &KEDEREKT_CREEPER);
    assert!(s.has_keyword(k, Keyword::Menace));
    assert!(s.has_keyword(k, Keyword::Deathtouch));
}

/// Kiss of the Amesha: target player (either) gains 7 and draws two.
#[test]
fn kiss_of_the_amesha_helps_the_target_player() {
    for who in [P0, P1] {
        let s = Scenario::new()
            .hand(P0, &[KISS_OF_THE_AMESHA])
            .library(P0, &[FOREST, FOREST])
            .library(P1, &[ISLAND, ISLAND])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let t = resolve_top(&cast(
            &s,
            P0,
            &KISS_OF_THE_AMESHA,
            vec![Target::Player(who)],
            Payment::from_pool(),
        ));
        assert_eq!(t.player(who).life, 27);
        assert_eq!(t.player(who).hand.len(), 2);
    }
}

/// Kresh the Bloodbraided: whenever another creature dies you may put X
/// +1/+1 counters on it, X that creature's power as it last existed.
#[test]
fn kresh_counts_the_dead_creatures_power() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[KRESH_THE_BLOODBRAIDED])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
            .hand(P0, &[BLAZE])
            .mana(P0, ManaType::Red, 6)
            .build()
    };
    let s = setup();
    let k = bf(&s, P0, &KRESH_THE_BLOODBRAIDED);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let kill = |s: &GameState| {
        cast_x(
            s,
            P0,
            &BLAZE,
            vec![Target::Object(bears)],
            4,
            Payment::from_pool(),
        )
    };
    // A 4/4 dies: four counters (its power as it last existed).
    let t = run(&resolve_top(&kill(&s)), vec![], true);
    assert_eq!(
        t.object(k).unwrap().counter(&CounterKind::PlusOnePlusOne),
        4
    );
    // Declined: none.
    let t = run(&resolve_top(&kill(&s)), vec![], false);
    assert_eq!(
        t.object(k).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0
    );
    // Kresh itself dying doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[KRESH_THE_BLOODBRAIDED])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let k = bf(&s, P0, &KRESH_THE_BLOODBRAIDED);
    let t = run(
        &resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(k)],
            Payment::from_pool(),
        )),
        vec![],
        true,
    );
    assert!(t.pending.is_none());
}

/// Mayael the Anima: look at the top five, may put a creature with power 5
/// or greater onto the battlefield; the rest go to the bottom.
#[test]
fn mayael_puts_a_big_creature_onto_the_battlefield() {
    let setup = |top: &[OracleId]| {
        let mut lib = top.to_vec();
        lib.push(ISLAND);
        Scenario::new()
            .battlefield(P0, &[MAYAEL_THE_ANIMA])
            .library(P0, &lib)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = setup(&[GRIZZLY_BEARS, CRAW_WURM, HILL_GIANT, FOREST, PLAINS]);
    let m = bf(&s, P0, &MAYAEL_THE_ANIMA);
    let i = ability_index(&s, m, "Look at the top five");
    let t = resolve_top(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the choice, got {:?}", t.pending);
    };
    // Only the Craw Wurm qualifies (the Hill Giant has power 3).
    assert_eq!(candidates.len(), 1);
    let mut t = choose(&t, P0, candidates);
    while t.pending.is_some() {
        t = match &t.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::OrderCards { cards, .. },
                ..
            }) => choose(&t, P0, cards.clone()),
            other => panic!("unexpected decision {other:?}"),
        };
    }
    assert!(t.find_on_battlefield(P0, &CRAW_WURM).is_some());
    assert_eq!(t.player(P0).library.len(), 5);
    // No big creature: nothing enters, all five go to the bottom.
    let s = setup(&[GRIZZLY_BEARS, HILL_GIANT, FOREST, PLAINS, SWAMP]);
    let m = bf(&s, P0, &MAYAEL_THE_ANIMA);
    let i = ability_index(&s, m, "Look at the top five");
    let t = resolve_top(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    let mut t = t;
    while let Some(Decision::EffectChoice { choice, .. }) = t.pending.clone() {
        t = match choice {
            EffectChoice::OrderCards { cards, .. } => choose(&t, P0, cards),
            EffectChoice::ChooseCards { .. } => choose(&t, P0, vec![]),
            other => panic!("unexpected choice {other:?}"),
        };
    }
    assert_eq!(t.player(P0).library.len(), 6);
    let top = t.player(P0).library[0];
    assert_eq!(t.object(top).unwrap().card.name, "Island");
}

/// Naya Charm: 3 damage to a creature; a card from any graveyard to its
/// owner's hand; tap all creatures a player controls.
#[test]
fn naya_charm_modes() {
    let s = Scenario::new()
        .hand(P0, &[NAYA_CHARM])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .graveyard(P1, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let t = resolve_top(&cast_mode(&s, P0, &NAYA_CHARM, 0, vec![Target::Object(giant)]).unwrap());
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let t = resolve_top(&cast_mode(&s, P0, &NAYA_CHARM, 1, vec![Target::Object(forest)]).unwrap());
    assert!(t.find_in_hand(P1, &FOREST).is_some());
    let t = resolve_top(&cast_mode(&s, P0, &NAYA_CHARM, 2, vec![Target::Player(P1)]).unwrap());
    assert!(t.object(giant).unwrap().tapped && t.object(bears).unwrap().tapped);
    assert!(!t.object(lions).unwrap().tapped);
}

/// Necrogenesis: {2}: exile a creature card from a graveyard (anyone's),
/// create a Saproling; noncreature cards aren't targets.
#[test]
fn necrogenesis_exiles_and_makes_saprolings() {
    let s = Scenario::new()
        .battlefield(P0, &[NECROGENESIS])
        .graveyard(P1, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let g = bf(&s, P0, &NECROGENESIS);
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    assert!(
        activate(
            &s,
            P0,
            g,
            0,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = resolve_stack(
        &activate(
            &s,
            P0,
            g,
            0,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(t.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(permanents_named(&t, "Saproling Token").len(), 1);
}

/// Prince of Thralls: when an opponent's permanent is put into a graveyard
/// you get it unless they pay 3 life; yours and tokens-aside are ignored.
#[test]
fn prince_of_thralls_steals_unless_the_opponent_pays() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[PRINCE_OF_THRALLS, SAVANNAH_LIONS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = setup();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let t = resolve_top(&t);
    // The opponent decides: declined payment gives it to the Prince's controller.
    assert!(matches!(
        t.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::PayCost { .. },
            ..
        })
    ));
    let declined = resolve_stack(&pay(&t, P1, None));
    let stolen = declined.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(declined.object(stolen).unwrap().controller, P0);
    assert_eq!(declined.player(P1).life, 20);
    let paid = resolve_stack(&pay(&t, P1, Some(Payment::default())));
    assert!(paid.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(paid.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(paid.player(P1).life, 17);
    // Your own permanents dying don't trigger it.
    let s = setup();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let t = resolve_stack(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(t.pending.is_none());
    assert!(t.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
}

/// Punish Ignorance: counter a spell, its controller loses 3, you gain 3.
#[test]
fn punish_ignorance_counters_and_drains() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[PUNISH_IGNORANCE])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let t = resolve_stack(&cast(
        &s,
        P0,
        &PUNISH_IGNORANCE,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P1).life, 17);
    assert_eq!(t.player(P0).life, 23);
    assert!(t.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

/// Rafiq of the Many: exalted, and the lone attacker gains double strike.
#[test]
fn rafiq_gives_a_lone_attacker_double_strike() {
    let (s, ids) = attackers(&[GRIZZLY_BEARS], &[RAFIQ_OF_THE_MANY]);
    let t = settle(&attack(&s, P0, &ids, P1));
    assert_eq!((t.power(ids[0]), t.toughness(ids[0])), (Some(3), Some(3)));
    assert!(t.has_keyword(ids[0], Keyword::DoubleStrike));
    let (s, ids) = attackers(&[GRIZZLY_BEARS, SAVANNAH_LIONS], &[RAFIQ_OF_THE_MANY]);
    let t = settle(&attack(&s, P0, &ids, P1));
    assert!(!t.has_keyword(ids[0], Keyword::DoubleStrike));
    assert_eq!(t.power(ids[0]), Some(2));
}

/// Rakeclaw Gargantuan: {1} gives a creature with power 5 or greater first
/// strike, not a smaller one.
#[test]
fn rakeclaw_gargantuan_grants_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[RAKECLAW_GARGANTUAN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let r = bf(&s, P0, &RAKECLAW_GARGANTUAN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, r, "first strike");
    assert!(
        activate(
            &s,
            P0,
            r,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = resolve_top(
        &activate(&s, P0, r, i, vec![Target::Object(r)], Payment::from_pool()).unwrap(),
    );
    assert!(t.has_keyword(r, Keyword::FirstStrike));
}

/// Realm Razer: exiles all lands (anyone's) as it enters; when it leaves
/// they return tapped under their owners' control; if it leaves before the
/// first ability resolves the lands stay exiled.
#[test]
fn realm_razer_exiles_and_returns_lands() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[REALM_RAZER, LIGHTNING_BOLT])
            .battlefield(P0, &[FOREST])
            .battlefield(P1, &[ISLAND, GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 8)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::White, 1)
            .build()
    };
    let s = setup();
    let t = resolve_stack(&cast(&s, P0, &REALM_RAZER, vec![], Payment::from_pool()));
    assert!(t.find_on_battlefield(P0, &FOREST).is_none());
    assert!(t.find_on_battlefield(P1, &ISLAND).is_none());
    let razer = bf(&t, P0, &REALM_RAZER);
    let t = resolve_stack(&cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(razer)],
        Payment::from_pool(),
    ));
    let forest = t.find_on_battlefield(P0, &FOREST).expect("Forest returns");
    let island = t.find_on_battlefield(P1, &ISLAND).expect("Island returns");
    assert!(t.object(forest).unwrap().tapped && t.object(island).unwrap().tapped);
    // Bolted in response to its enters trigger: the lands are gone for good.
    let s = setup();
    let s = resolve_top(&cast(&s, P0, &REALM_RAZER, vec![], Payment::from_pool()));
    let razer = bf(&s, P0, &REALM_RAZER);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(razer)],
        Payment::from_pool(),
    );
    let t = resolve_stack(&s);
    assert!(t.find_on_battlefield(P0, &FOREST).is_none());
    assert!(t.find_on_battlefield(P1, &ISLAND).is_none());
    assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Rhox War Monk has lifelink; Rip-Clan Crasher has haste.
#[test]
fn rhox_war_monk_and_rip_clan_crasher() {
    let (s, ids) = attackers(&[RHOX_WAR_MONK], &[]);
    assert!(s.has_keyword(ids[0], Keyword::Lifelink));
    let s = advance_until(&attack(&s, P0, &ids, P1), |s| {
        s.turn.step == Step::EndOfCombat
    });
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
    let s = Scenario::new()
        .hand(P0, &[RIP_CLAN_CRASHER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RIP_CLAN_CRASHER,
        vec![],
        Payment::from_pool(),
    ));
    let c = bf(&s, P0, &RIP_CLAN_CRASHER);
    assert!(s.has_keyword(c, Keyword::Haste));
    let s = attack(&to_declare_attackers(&s), P0, &[c], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18);
}

/// Sangrite Surge: +3/+3 and double strike until end of turn.
#[test]
fn sangrite_surge_grants_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SANGRITE_SURGE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(
        &s,
        P0,
        &SANGRITE_SURGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(5), Some(5)));
    assert!(t.has_keyword(bears, Keyword::DoubleStrike));
}

/// Sarkhan Vol: +1 pumps and hastens the creatures you control as it
/// resolves (not later ones); -2 steals a creature until end of turn,
/// untapped and hasty; -6 makes five 4/4 flying Dragons.
#[test]
fn sarkhan_vol_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_VOL, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let sarkhan = bf(&s, P0, &SARKHAN_VOL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let t = settle(&activate(&s, P0, sarkhan, 0, vec![], Payment::default()).unwrap());
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(3), Some(3)));
    assert!(t.has_keyword(bears, Keyword::Haste));
    let t = resolve_top(&cast(&t, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let lions = bf(&t, P0, &SAVANNAH_LIONS);
    assert_eq!(t.power(lions), Some(2));
    assert!(!t.has_keyword(lions, Keyword::Haste));
    // -2: the opponent's tapped creature.
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_VOL])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let sarkhan = bf(&s, P0, &SARKHAN_VOL);
    let giant = bf(&s, P1, &HILL_GIANT);
    let t = settle(
        &activate(
            &s,
            P0,
            sarkhan,
            1,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(t.object(giant).unwrap().controller, P0);
    assert!(!t.object(giant).unwrap().tapped);
    assert!(t.has_keyword(giant, Keyword::Haste));
    let t = advance_until(&t, |s| s.turn.step == Step::End);
    assert_eq!(t.object(giant).unwrap().controller, P0);
    let t = advance_until(&t, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert_eq!(t.object(giant).unwrap().controller, P1);
    // -6.
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_VOL])
        .counters(P0, &SARKHAN_VOL, CounterKind::Loyalty, 2)
        .build();
    let sarkhan = bf(&s, P0, &SARKHAN_VOL);
    assert!(activate(&s, P0, sarkhan, 2, vec![], Payment::default()).is_ok());
    let t = settle(&activate(&s, P0, sarkhan, 2, vec![], Payment::default()).unwrap());
    let dragons = permanents_named(&t, "Dragon Token");
    assert_eq!(dragons.len(), 5);
    assert!(t.has_keyword(dragons[0], Keyword::Flying));
    // Not with only four loyalty.
    let s = Scenario::new().battlefield(P0, &[SARKHAN_VOL]).build();
    let sarkhan = bf(&s, P0, &SARKHAN_VOL);
    assert!(activate(&s, P0, sarkhan, 2, vec![], Payment::default()).is_err());
}

/// Sedraxis Specter: flying; combat damage to a player makes them discard;
/// unearth {1}{B}.
#[test]
fn sedraxis_specter_discards_and_unearths() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SEDRAXIS_SPECTER])
        .hand(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let sp = bf(&s, P0, &SEDRAXIS_SPECTER);
    assert!(s.has_keyword(sp, Keyword::Flying));
    let s = attack(&s, P0, &[sp], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.player(P1).hand.is_empty());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let s = Scenario::new()
        .graveyard(P0, &[SEDRAXIS_SPECTER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let card = s.find_in_graveyard(P0, &SEDRAXIS_SPECTER).unwrap();
    let i = ability_index(&s, card, "Unearth");
    let t = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let sp = bf(&t, P0, &SEDRAXIS_SPECTER);
    assert!(t.has_keyword(sp, Keyword::Haste));
}

/// Sedris, the Traitor King: each creature card in your graveyard has
/// unearth {2}{B}.
#[test]
fn sedris_grants_unearth_to_graveyard_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SEDRIS_THE_TRAITOR_KING])
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST])
        .graveyard(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let has_unearth = |s: &GameState, id| {
        s.abilities_of(id)
            .iter()
            .any(|a| matches!(a, Ability::Unearth(_)))
    };
    assert!(has_unearth(&s, bears));
    assert!(!has_unearth(&s, forest));
    assert!(!has_unearth(&s, giant));
    let i = ability_index(&s, bears, "Unearth");
    let t = settle(&activate(&s, P0, bears, i, vec![], Payment::from_pool()).unwrap());
    let b = bf(&t, P0, &GRIZZLY_BEARS);
    assert!(t.has_keyword(b, Keyword::Haste));
    // Without Sedris there's no unearth.
    let s = Scenario::new().graveyard(P0, &[GRIZZLY_BEARS]).build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!has_unearth(&s, bears));
}

/// Sharuum the Hegemon: flying; when it enters you may return an artifact
/// card from your graveyard to the battlefield.
#[test]
fn sharuum_returns_an_artifact() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[SHARUUM_THE_HEGEMON])
            .graveyard(P0, &[MARBLE_CHALICE, GRIZZLY_BEARS])
            .graveyard(P1, &[MARBLE_CHALICE])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = setup();
    let chalice = s.find_in_graveyard(P0, &MARBLE_CHALICE).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &SHARUUM_THE_HEGEMON,
        vec![],
        Payment::from_pool(),
    ));
    let sh = bf(&t, P0, &SHARUUM_THE_HEGEMON);
    assert!(t.has_keyword(sh, Keyword::Flying));
    let t = run(&t, vec![Target::Object(chalice)], true);
    assert!(t.find_on_battlefield(P0, &MARBLE_CHALICE).is_some());
    assert!(t.find_in_graveyard(P1, &MARBLE_CHALICE).is_some());
    // Declined.
    let t = resolve_top(&cast(
        &setup(),
        P0,
        &SHARUUM_THE_HEGEMON,
        vec![],
        Payment::from_pool(),
    ));
    let t = run(&t, vec![Target::Object(chalice)], false);
    assert!(t.find_on_battlefield(P0, &MARBLE_CHALICE).is_none());
}

/// Sigil Blessing: the target gets +3/+3, your other creatures +1/+1; if the
/// target is gone the whole spell does nothing.
#[test]
fn sigil_blessing_pumps_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SIGIL_BLESSING])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let cast_it = cast(
        &s,
        P0,
        &SIGIL_BLESSING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let t = resolve_top(&cast_it);
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(5), Some(5)));
    assert_eq!((t.power(lions), t.toughness(lions)), (Some(3), Some(2)));
    assert_eq!(t.power(giant), Some(3));
    // The target dies in response: the other creatures get nothing.
    let t = act(&cast_it, GameAction::pass(P0));
    let t = cast(
        &t,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let t = resolve_stack(&t);
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(t.power(lions), Some(2));
}

/// Sphinx Sovereign: flying; at your end step you gain 3 if it's untapped,
/// otherwise each opponent loses 3.
#[test]
fn sphinx_sovereign_end_step() {
    for tapped in [false, true] {
        let mut sc = Scenario::new();
        sc = if tapped {
            sc.battlefield_tapped(P0, &[SPHINX_SOVEREIGN])
        } else {
            sc.battlefield(P0, &[SPHINX_SOVEREIGN])
        };
        let s = sc.build();
        let id = bf(&s, P0, &SPHINX_SOVEREIGN);
        assert!(s.has_keyword(id, Keyword::Flying));
        let t = advance_until(&s, |s| s.turn.step == Step::End);
        let t = settle(&t);
        if tapped {
            assert_eq!((t.player(P0).life, t.player(P1).life), (20, 17));
        } else {
            assert_eq!((t.player(P0).life, t.player(P1).life), (23, 20));
        }
    }
}

/// Sprouting Thrinax: dies into three Saprolings.
#[test]
fn sprouting_thrinax_leaves_saprolings() {
    let s = Scenario::new()
        .battlefield(P0, &[SPROUTING_THRINAX])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let t = bf(&s, P0, &SPROUTING_THRINAX);
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(t)],
        Payment::from_pool(),
    ));
    assert_eq!(permanents_named(&s, "Saproling Token").len(), 3);
}

/// Steward of Valeron: vigilance and {T}: add {G}.
#[test]
fn steward_of_valeron_taps_for_green() {
    let s = Scenario::new()
        .battlefield(P0, &[STEWARD_OF_VALERON])
        .build();
    let id = bf(&s, P0, &STEWARD_OF_VALERON);
    assert!(s.has_keyword(id, Keyword::Vigilance));
    let i = s
        .abilities_of(id)
        .iter()
        .position(|a| !matches!(a, Ability::Keyword(_)))
        .unwrap();
    let t = activate_for_mana(&s, P0, id, i, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(t.player(P0).mana_pool.total(), 1);
    assert!(t.object(id).unwrap().tapped);
}

/// Stoic Angel: flying, vigilance; each player untaps at most one creature
/// in their untap step (other permanents untap normally).
#[test]
fn stoic_angel_limits_creature_untapping() {
    let s = Scenario::new()
        .battlefield(P0, &[STOIC_ANGEL])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS, ISLAND])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let angel = bf(&s, P0, &STOIC_ANGEL);
    assert!(s.has_keyword(angel, Keyword::Flying));
    assert!(s.has_keyword(angel, Keyword::Vigilance));
    let t = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::UntapStep { .. }))
    });
    let Some(Decision::UntapStep {
        player,
        candidates,
        limits,
        ..
    }) = t.pending.clone()
    else {
        unreachable!()
    };
    assert_eq!(player, P1);
    // The Island is free to untap; the two creatures share a limit of one.
    assert_eq!(limits.len(), 1);
    assert_eq!(limits[0].max, 1);
    assert_eq!(candidates.len(), 3);
    let bears = bf(&t, P1, &GRIZZLY_BEARS);
    let island = bf(&t, P1, &ISLAND);
    assert!(
        apply(
            &t,
            GameAction::ChooseObjects {
                player: P1,
                objects: candidates.clone()
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let t = choose(&t, P1, vec![bears, island]);
    assert!(!t.object(bears).unwrap().tapped);
    assert!(!t.object(island).unwrap().tapped);
    let lions = bf(&t, P1, &SAVANNAH_LIONS);
    assert!(t.object(lions).unwrap().tapped);
}

/// Swerve: change the target of a spell with a single target; a spell with
/// two targets, or the same target twice, can't be chosen.
#[test]
fn swerve_changes_a_single_target() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, SWERVE, AGONY_WARP])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s1 = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s1, 0);
    let t = resolve_top(&cast(
        &s1,
        P0,
        &SWERVE,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    let t = resolve_stack(&choose_targets(&t, P0, vec![Target::Object(giant)]));
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // The Bolt now hits the 3/3 Hill Giant instead.
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Swerve (ruling): an Aura spell targets what it will enchant (115.1b,
/// 303.4a), so it's a spell with a single target; Swerve moves it, and it
/// enters enchanting the new target.
#[test]
fn swerve_moves_an_aura_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[PACIFISM, SWERVE])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast(
        &s,
        P0,
        &PACIFISM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let pacifism = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWERVE,
        vec![Target::Object(pacifism)],
        Payment::from_pool(),
    ));
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let aura = bf(&s, P0, &PACIFISM);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(giant));
}

#[test]
fn swerve_refuses_multiple_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SWERVE, AGONY_WARP])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    for targets in [
        vec![Target::Object(bears), Target::Object(giant)],
        vec![Target::Object(giant), Target::Object(giant)],
    ] {
        let s1 = cast(&s, P0, &AGONY_WARP, targets, Payment::from_pool());
        let warp = spell_at(&s1, 0);
        assert!(
            try_cast(
                &s1,
                P0,
                &SWERVE,
                vec![Target::Object(warp)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
}

/// Thoughtcutter Agent: {U}{B},{T}: target player loses 1 life (and
/// reveals their hand).
#[test]
fn thoughtcutter_agent_drains_a_life() {
    let s = Scenario::new()
        .battlefield(P0, &[THOUGHTCUTTER_AGENT])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let a = bf(&s, P0, &THOUGHTCUTTER_AGENT);
    let t =
        settle(&activate(&s, P0, a, 0, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert_eq!(t.player(P1).life, 19);
    assert!(t.object(a).unwrap().tapped);
    // Yourself is a legal target too.
    let t =
        settle(&activate(&s, P0, a, 0, vec![Target::Player(P0)], Payment::from_pool()).unwrap());
    assert_eq!(t.player(P0).life, 19);
}

/// Tidehollow Sculler: exiles a nonland card from the target opponent's
/// hand; when it leaves the card goes back to its owner's hand; if it
/// leaves first the card stays exiled.
#[test]
fn tidehollow_sculler_takes_and_returns_a_card() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[TIDEHOLLOW_SCULLER, LIGHTNING_BOLT])
            .hand(P1, &[FOREST, GRIZZLY_BEARS, HILL_GIANT])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = setup();
    let t = resolve_top(&cast(
        &s,
        P0,
        &TIDEHOLLOW_SCULLER,
        vec![],
        Payment::from_pool(),
    ));
    let t = choose_targets(&t, P0, vec![Target::Player(P1)]);
    let t = resolve_top(&t);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the choice, got {:?}", t.pending);
    };
    // Lands can't be chosen.
    assert_eq!(candidates.len(), 2);
    let bears = t.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let t = choose(&t, P0, vec![bears]);
    assert!(t.find_in_hand(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(t.player(P1).hand.len(), 2);
    // Killing the Sculler returns it.
    let sculler = bf(&t, P0, &TIDEHOLLOW_SCULLER);
    let u = settle(&cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(sculler)],
        Payment::from_pool(),
    ));
    assert!(u.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    // Bolted in response to the enters trigger: the card stays exiled.
    let s = setup();
    let t = resolve_top(&cast(
        &s,
        P0,
        &TIDEHOLLOW_SCULLER,
        vec![],
        Payment::from_pool(),
    ));
    let t = choose_targets(&t, P0, vec![Target::Player(P1)]);
    let sculler = bf(&t, P0, &TIDEHOLLOW_SCULLER);
    let t = cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(sculler)],
        Payment::from_pool(),
    );
    let mut t = t;
    for _ in 0..8 {
        t = match &t.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(&t, P0, vec![candidates[0]]),
            None if !t.stack.is_empty() => resolve_top(&t),
            _ => break,
        };
    }
    assert!(t.find_on_battlefield(P0, &TIDEHOLLOW_SCULLER).is_none());
    assert_eq!(t.player(P1).hand.len(), 2);
    assert!(!exiled_owned_by(&t, P1).is_empty());
}

/// Tidehollow Strix, Tower Gargoyle and Woolly Thoctar: statlines and
/// keywords (the first two are artifact creatures).
#[test]
fn vanilla_ish_multicolors() {
    let s = Scenario::new()
        .battlefield(P0, &[TIDEHOLLOW_STRIX, TOWER_GARGOYLE, WOOLLY_THOCTAR])
        .build();
    let strix = bf(&s, P0, &TIDEHOLLOW_STRIX);
    let gargoyle = bf(&s, P0, &TOWER_GARGOYLE);
    let thoctar = bf(&s, P0, &WOOLLY_THOCTAR);
    assert!(s.has_keyword(strix, Keyword::Flying) && s.has_keyword(strix, Keyword::Deathtouch));
    assert_eq!((s.power(strix), s.toughness(strix)), (Some(2), Some(1)));
    assert!(s.has_keyword(gargoyle, Keyword::Flying));
    assert_eq!(
        (s.power(gargoyle), s.toughness(gargoyle)),
        (Some(4), Some(4))
    );
    assert_eq!((s.power(thoctar), s.toughness(thoctar)), (Some(5), Some(4)));
    for id in [strix, gargoyle] {
        assert!(
            s.characteristics(id)
                .unwrap()
                .types
                .contains(&CardType::Artifact)
        );
    }
}

/// Titanic Ultimatum: your creatures get +5/+5, first strike, trample and
/// lifelink until end of turn (only those on the battlefield as it
/// resolves).
#[test]
fn titanic_ultimatum_pumps_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[TITANIC_ULTIMATUM, LLANOWAR_ELVES])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let t = resolve_top(&cast(
        &s,
        P0,
        &TITANIC_ULTIMATUM,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(7), Some(7)));
    for k in [Keyword::FirstStrike, Keyword::Trample, Keyword::Lifelink] {
        assert!(t.has_keyword(bears, k));
        assert!(!t.has_keyword(giant, k));
    }
    assert_eq!(t.power(giant), Some(3));
    // A creature that arrives later gets nothing.
    let t = resolve_top(&cast(&t, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool()));
    let elves = bf(&t, P0, &LLANOWAR_ELVES);
    assert_eq!(t.power(elves), Some(1));
    assert!(!t.has_keyword(elves, Keyword::Lifelink));
}

/// Violent Ultimatum: destroys exactly three different target permanents.
#[test]
fn violent_ultimatum_destroys_three_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[HILL_GIANT, ISLAND, MARBLE_CHALICE])
        .hand(P0, &[VIOLENT_ULTIMATUM])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let island = bf(&s, P1, &ISLAND);
    let chalice = bf(&s, P1, &MARBLE_CHALICE);
    let t = resolve_top(&cast(
        &s,
        P0,
        &VIOLENT_ULTIMATUM,
        vec![
            Target::Object(giant),
            Target::Object(island),
            Target::Object(chalice),
        ],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(t.find_on_battlefield(P1, &ISLAND).is_none());
    assert!(t.find_on_battlefield(P1, &MARBLE_CHALICE).is_none());
    assert!(t.find_on_battlefield(P0, &FOREST).is_some());
    // Two targets, or one chosen twice, aren't enough.
    assert!(
        try_cast(
            &s,
            P0,
            &VIOLENT_ULTIMATUM,
            vec![Target::Object(giant), Target::Object(island)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &VIOLENT_ULTIMATUM,
            vec![
                Target::Object(giant),
                Target::Object(giant),
                Target::Object(island)
            ],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Waveskimmer Aven: flying and exalted.
#[test]
fn waveskimmer_aven_has_exalted() {
    let (s, ids) = attackers(&[GRIZZLY_BEARS], &[WAVESKIMMER_AVEN]);
    let aven = bf(&s, P0, &WAVESKIMMER_AVEN);
    assert!(s.has_keyword(aven, Keyword::Flying));
    let t = settle(&attack(&s, P0, &ids, P1));
    assert_eq!((t.power(ids[0]), t.toughness(ids[0])), (Some(3), Some(3)));
}

/// Windwright Mage: lifelink; flying only while an artifact card is in
/// your own graveyard.
#[test]
fn windwright_mage_flies_with_an_artifact_in_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[WINDWRIGHT_MAGE])
        .graveyard(P1, &[MARBLE_CHALICE])
        .build();
    let m = bf(&s, P0, &WINDWRIGHT_MAGE);
    assert!(s.has_keyword(m, Keyword::Lifelink));
    assert!(!s.has_keyword(m, Keyword::Flying));
    let s = Scenario::new()
        .battlefield(P0, &[WINDWRIGHT_MAGE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let m = bf(&s, P0, &WINDWRIGHT_MAGE);
    assert!(!s.has_keyword(m, Keyword::Flying));
    let s = Scenario::new()
        .battlefield(P0, &[WINDWRIGHT_MAGE])
        .graveyard(P0, &[MARBLE_CHALICE])
        .build();
    let m = bf(&s, P0, &WINDWRIGHT_MAGE);
    assert!(s.has_keyword(m, Keyword::Flying));
}

// ----- Qasali Ambusher -----

/// P1's Grizzly Bears attack P0, who has priority in the declare attackers
/// step with `lands` and Qasali Ambusher in hand.
fn qasali_under_attack(lands: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, lands)
        .hand(P0, &[QASALI_AMBUSHER])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P1, &[bears], P0);
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.priority, Some(P0));
    s
}

fn qasali_free() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    }
}

/// Qasali Ambusher: with a creature attacking you and a Forest and a
/// Plains, cast without paying its mana cost at instant speed (rules
/// 118.9, 601.3d).
#[test]
fn qasali_ambusher_is_cast_free_with_flash_while_attacked() {
    let s = qasali_under_attack(&[FOREST, PLAINS]);
    let s = resolve_top(&cast(&s, P0, &QASALI_AMBUSHER, vec![], qasali_free()));
    let ambusher = s.find_on_battlefield(P0, &QASALI_AMBUSHER).unwrap();
    assert!(s.has_keyword(ambusher, Keyword::Reach));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Qasali Ambusher: without a Plains, the free cast isn't available.
#[test]
fn qasali_ambusher_needs_a_forest_and_a_plains() {
    let s = qasali_under_attack(&[FOREST, FOREST]);
    assert!(try_cast(&s, P0, &QASALI_AMBUSHER, vec![], qasali_free()).is_err());
}

/// Qasali Ambusher: cast for its mana cost it doesn't have flash, even
/// while attacked with a Forest and a Plains.
#[test]
fn qasali_ambusher_paid_for_has_no_flash() {
    let s = qasali_under_attack(&[FOREST, PLAINS, FOREST]);
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_land())
        .map(|o| o.id)
        .collect();
    assert_eq!(
        try_cast(&s, P0, &QASALI_AMBUSHER, vec![], Payment::tap(&lands)).unwrap_err(),
        InvalidAction::SorceryTiming
    );
}

/// Sedris in the graveyard gives nothing unearth, itself included (113.6).
#[test]
fn sedris_in_the_graveyard_has_no_unearth() {
    let s = Scenario::new()
        .graveyard(P0, &[SEDRIS_THE_TRAITOR_KING])
        .build();
    let sedris = s.find_in_graveyard(P0, &SEDRIS_THE_TRAITOR_KING).unwrap();
    assert_eq!(s.abilities_of(sedris).len(), 1, "only the printed one");
}
