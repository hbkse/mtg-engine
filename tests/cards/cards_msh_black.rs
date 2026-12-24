//! Marvel Super Heroes (MSH) black cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Agents of HYDRA leave a 2/1 Villain with menace when they die.
#[test]
fn agents_of_hydra_leave_a_villain() {
    let s = Scenario::new()
        .battlefield(P0, &[AGENTS_OF_HYDRA])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let agents = s.find_on_battlefield(P0, &AGENTS_OF_HYDRA).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(agents)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let villain = s
        .find_on_battlefield(P0, &cards::token_ids::VILLAIN)
        .unwrap();
    assert!(s.has_keyword(villain, Keyword::Menace));
    assert_eq!(s.power(villain), Some(2));
}

/// Arnim Zola makes a tapped Villain only with two or more creature cards
/// in its controller's graveyard.
#[test]
fn arnim_zola_needs_two_creature_cards_in_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[ARNIM_ZOLA_BIO_FANATIC])
        .graveyard(P0, &[BEAR_CUB, LIGHTNING_BOLT])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let zola = s.find_on_battlefield(P0, &ARNIM_ZOLA_BIO_FANATIC).unwrap();
    let i = ability_index(&s, zola, "{3}, {T}");
    assert!(activate(&s, P0, zola, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn arnim_zola_makes_a_tapped_villain() {
    let s = Scenario::new()
        .battlefield(P0, &[ARNIM_ZOLA_BIO_FANATIC])
        .graveyard(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let zola = s.find_on_battlefield(P0, &ARNIM_ZOLA_BIO_FANATIC).unwrap();
    let i = ability_index(&s, zola, "{3}, {T}");
    let s = resolve_top(&activate(&s, P0, zola, i, vec![], Payment::from_pool()).unwrap());
    let villain = s
        .find_on_battlefield(P0, &cards::token_ids::VILLAIN)
        .unwrap();
    assert!(s.object(villain).unwrap().tapped);
    assert!(s.object(zola).unwrap().tapped);
}

/// Baron Strucker: Villain spells cost {1} less; another Villain entering
/// may connive, only once each turn (a declined one doesn't count).
#[test]
fn baron_strucker_discounts_villains_and_connives_once() {
    let s = Scenario::new()
        .battlefield(P0, &[BARON_STRUCKER_HYDRA_OVERLORD])
        .hand(P0, &[AGENTS_OF_HYDRA, AGENTS_OF_HYDRA, AGENTS_OF_HYDRA])
        .library(P0, &[SAVANNAH_LIONS, ISLAND])
        .mana(P0, ManaType::Black, 3)
        .build();
    // {1}{B} costs {B}.
    let s = resolve_top(&cast(
        &s,
        P0,
        &AGENTS_OF_HYDRA,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).hand.len(), 2, "declined");
    let s = resolve_top(&cast(
        &s,
        P0,
        &AGENTS_OF_HYDRA,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    // Drew the Lions; discard them (a nonland card).
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let s = choose(&s, P0, vec![lions]);
    let agents = s.find_all_on_battlefield(P0, &AGENTS_OF_HYDRA);
    assert_eq!(agents.iter().map(|a| plus(&s, *a)).sum::<u32>(), 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &AGENTS_OF_HYDRA,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "only once each turn");
    assert_eq!(s.find_all_on_battlefield(P0, &AGENTS_OF_HYDRA).len(), 3);
}

/// Black Widow's combat damage to a player: they exile until a nonland
/// card; she takes a +1/+1 counter ...
fn black_widow_connects() -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BLACK_WIDOW_SUPER_SPY, FOREST])
        .library(P1, &[ISLAND, OPT, PLAINS])
        .unknown_library(P0, 3)
        .build();
    let widow = s.find_on_battlefield(P0, &BLACK_WIDOW_SUPER_SPY).unwrap();
    assert!(s.has_keyword(widow, Keyword::Menace));
    let s = attack(&s, P0, &[widow], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.player(P1).library.len() == 1, "Island and Opt exiled");
    s
}

#[test]
fn black_widow_takes_a_counter() {
    let s = black_widow_connects();
    let widow = s.find_on_battlefield(P0, &BLACK_WIDOW_SUPER_SPY).unwrap();
    let s = option(&s, P0, 0);
    assert_eq!(plus(&s, widow), 1);
    let opt = exiled(&s, &OPT);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(cast_from(&s, P0, opt, vec![], Payment::tap(&[forest])).is_err());
}

/// ... or lets her controller cast the exiled card this turn, with mana of
/// any type.
#[test]
fn black_widow_casts_the_exiled_card() {
    let s = black_widow_connects();
    let widow = s.find_on_battlefield(P0, &BLACK_WIDOW_SUPER_SPY).unwrap();
    let s = option(&s, P0, 1);
    assert_eq!(plus(&s, widow), 0);
    let opt = exiled(&s, &OPT);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast_from(&s, P0, opt, vec![], Payment::tap(&[forest])).unwrap());
    let s = keep_all(&s);
    assert!(s.find_in_graveyard(P1, &OPT).is_some());
}

fn villain() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-villain"),
        "Test Villain",
        "{0}",
        &["Human", "Villain"],
        1,
        1,
    )
}

fn plan() -> CounterKind {
    CounterKind::Named("plan".into())
}

/// Casts the test Villain and resolves everything up to the first
/// decision (or an empty stack).
fn villain_enters(s: &GameState) -> GameState {
    let v = s.find_in_hand_named(P0, "Test Villain").unwrap();
    let mut s = resolve_top(&cast_from(s, P0, v, vec![], Payment::default()).unwrap());
    while s.pending.is_none() && !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

/// Ronin's two mana of one color (paying 2 life), in the pool.
fn ronin_mana(s: &GameState, mana: ManaType) -> GameState {
    let ronin = s.find_on_battlefield(P0, &RONIN_SHADOW_STALKER).unwrap();
    activate_for_mana(s, P0, ronin, 0, Payment::default(), mana).unwrap()
}

#[test]
fn ronin_mana_casts_an_equipment_and_pays_its_equip_cost() {
    let s = Scenario::new()
        .battlefield(P0, &[RONIN_SHADOW_STALKER])
        .hand(P0, &[WELL_WORN_SPATULA])
        .build();
    let s = ronin_mana(&s, ManaType::Black);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P0).mana_pool.units.len(), 2);

    let s = resolve_top(&cast(
        &s,
        P0,
        &WELL_WORN_SPATULA,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s); // its enters trigger
    let spatula = s.find_on_battlefield(P0, &WELL_WORN_SPATULA).unwrap();
    let ronin = s.find_on_battlefield(P0, &RONIN_SHADOW_STALKER).unwrap();
    let equip = s
        .abilities_of(spatula)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            spatula,
            equip,
            vec![Target::Object(ronin)],
            Payment::from_pool(),
        )
        .unwrap(),
    );

    assert_eq!(s.object(spatula).unwrap().attached_to, Some(ronin));
}

#[test]
fn ronin_mana_cant_cast_other_spells_and_is_made_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[RONIN_SHADOW_STALKER])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let s = ronin_mana(&s, ManaType::Red);

    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let ronin = s.find_on_battlefield(P0, &RONIN_SHADOW_STALKER).unwrap();
    assert!(activate_for_mana(&s, P0, ronin, 0, Payment::default(), ManaType::Red).is_err());
}

#[test]
fn ronin_sacrifices_an_attached_equipment_to_give_minus_four() {
    let s = Scenario::new()
        .battlefield(P0, &[RONIN_SHADOW_STALKER])
        .attached(P0, &WELL_WORN_SPATULA, P0, &RONIN_SHADOW_STALKER)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let ronin = s.find_on_battlefield(P0, &RONIN_SHADOW_STALKER).unwrap();
    let spatula = s.find_on_battlefield(P0, &WELL_WORN_SPATULA).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, ronin, "Sacrifice an Equipment");

    let s = resolve_top(
        &activate(
            &s,
            P0,
            ronin,
            index,
            vec![Target::Object(bear)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(spatula)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );

    assert!(s.find_on_battlefield(P0, &WELL_WORN_SPATULA).is_none());
    assert!(
        s.find_on_battlefield(P1, &BEAR_CUB).is_none(),
        "Bear Cub died"
    );
}

#[test]
fn doom_reigns_supreme_drains_and_gets_a_plan_counter_when_a_villain_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[DOOM_REIGNS_SUPREME])
        .card_in_hand(P0, villain())
        .build();

    let s = villain_enters(&s);

    let doom = s.find_on_battlefield(P0, &DOOM_REIGNS_SUPREME).unwrap();
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.object(doom).unwrap().counter(&plan()), 1);
}

#[test]
fn doom_reigns_supreme_fifth_plan_counter_casts_up_to_two_exiled_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[DOOM_REIGNS_SUPREME])
        .counters(P0, &DOOM_REIGNS_SUPREME, plan(), 4)
        .card_in_hand(P0, villain())
        .library(
            P1,
            &[
                LIGHTNING_BOLT,
                LAVA_SPIKE,
                GIANT_GROWTH,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .build();

    let s = villain_enters(&s);
    // The reflexive trigger ("when you do") targets an opponent.
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));

    assert!(
        s.find_on_battlefield(P0, &DOOM_REIGNS_SUPREME).is_none(),
        "it was sacrificed"
    );
    assert_eq!(s.exile.len(), 5, "the top five cards of P1's library");
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf {
                cards, free: true, ..
            },
            ..
        }) => cards.clone(),
        other => panic!("expected CastAnyOf, got {other:?}"),
    };
    assert_eq!(cards.len(), 3, "the three nonland cards");
    let s = cast_from(
        &s,
        P0,
        exiled(&s, &LIGHTNING_BOLT),
        vec![Target::Player(P1)],
        free(),
    )
    .unwrap();
    let s = cast_from(
        &s,
        P0,
        exiled(&s, &LAVA_SPIKE),
        vec![Target::Player(P1)],
        free(),
    )
    .unwrap();
    assert!(s.pending.is_none(), "two were cast: that's all");
    assert!(
        cast_from(
            &s,
            P0,
            exiled(&s, &GIANT_GROWTH),
            vec![Target::Object(
                s.find_on_battlefield_named(P0, "Test Villain").unwrap()
            )],
            free()
        )
        .is_err()
    );
    let s = resolve_top(&resolve_top(&s));
    // 20 - 1 (drain) - 3 (Bolt) - 3 (Spike).
    assert_eq!(s.player(P1).life, 13);
}

/// Baron Helmut Zemo: "Whenever you cast a black spell from your hand,
/// Baron Helmut Zemo connives."
#[test]
fn baron_helmut_zemo_connives_when_you_cast_a_black_spell_from_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[BARON_HELMUT_ZEMO])
        .hand(P0, &[DOOM_REIGNS_SUPREME, RONIN_SHADOW_STALKER])
        .library(P0, &[SWAMP, SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = cast(&s, P0, &DOOM_REIGNS_SUPREME, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the spell and the connive trigger");

    let s = resolve_top(&s);
    let ronin = s.find_in_hand(P0, &RONIN_SHADOW_STALKER).unwrap();
    let s = choose(&s, P0, vec![ronin]);

    let zemo = s.find_on_battlefield(P0, &BARON_HELMUT_ZEMO).unwrap();
    assert_eq!(
        s.object(zemo)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1,
        "a nonland card was discarded"
    );
}

/// Zemo's boast: "Exile any number of black cards from your graveyard with
/// fifteen or more black mana symbols among their mana costs: Copy those
/// exiled cards. You may cast up to three of the copies without paying
/// their mana costs."
#[test]
fn baron_helmut_zemo_boasts_copies_of_the_exiled_cards() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BARON_HELMUT_ZEMO])
        .graveyard(
            P0,
            &[POX_PLAGUE, POX_PLAGUE, POX_PLAGUE, DOOM_REIGNS_SUPREME],
        )
        .build();
    let zemo = s.find_on_battlefield(P0, &BARON_HELMUT_ZEMO).unwrap();
    let boast = ability_index(&s, zemo, "Boast");
    let s = attack(&s, P0, &[zemo], P1);
    let graveyard = s.player(P0).graveyard.clone();
    let exiling = |ids: &[ObjectId]| Payment {
        additional: ids.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, zemo, boast, vec![], exiling(&graveyard[..2])).is_err(),
        "ten black mana symbols"
    );

    let s = resolve_top(&activate(&s, P0, zemo, boast, vec![], exiling(&graveyard)).unwrap());

    let copies = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastOneOfCopies { copies, .. },
            ..
        }) => copies.clone(),
        other => panic!("expected CastOneOfCopies, got {other:?}"),
    };
    assert_eq!(copies.len(), 4, "a copy of each exiled card");
    // Cast the Doom Reigns Supreme copy, then stop.
    let doom = copies
        .iter()
        .copied()
        .find(|c| s.object(*c).unwrap().card.oracle_id.as_ref() == Some(&DOOM_REIGNS_SUPREME))
        .unwrap();
    let s = cast_from(&s, P0, doom, vec![], free()).unwrap();
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastOneOfCopies { .. },
                ..
            })
        ),
        "up to two more"
    );
    let s = option(&s, P0, 0);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &DOOM_REIGNS_SUPREME).is_some());
    assert_eq!(s.exile.len(), 4, "the exiled cards stay in exile");
}

fn on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Answers a pending trigger-target choice, if the engine asks.
fn targets_if_asked(s: &GameState, player: PlayerId, targets: Vec<Target>) -> GameState {
    match &s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(s, player, targets),
        _ => s.clone(),
    }
}

/// Crossbones: another Villain entering gives him a +1/+1 counter and
/// deals 2 damage to each opponent, only once each turn.
#[test]
fn crossbones_grows_and_pings_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[CROSSBONES_MALICIOUS_MERCENARY])
        .hand(P0, &[AGENTS_OF_HYDRA, AGENTS_OF_HYDRA])
        .mana(P0, ManaType::Black, 4)
        .build();
    let crossbones = on_bf(&s, P0, &CROSSBONES_MALICIOUS_MERCENARY);
    assert!(s.has_keyword(crossbones, Keyword::Deathtouch));
    let s = resolve_top(&cast(
        &s,
        P0,
        &AGENTS_OF_HYDRA,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(plus(&s, crossbones), 1);
    assert_eq!(s.player(P1).life, 18);
    let s = resolve_top(&cast(
        &s,
        P0,
        &AGENTS_OF_HYDRA,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "only once each turn");
    assert_eq!(s.player(P1).life, 18);
}

fn cruel_alliance_position() -> GameState {
    Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .hand(P0, &[CRUEL_ALLIANCE])
        .mana(P0, ManaType::Black, 3)
        .build()
}

/// Cruel Alliance without teamwork: only a creature with mana value 3 or
/// less, and no life.
#[test]
fn cruel_alliance_exiles_a_small_creature() {
    let s = cruel_alliance_position();
    let angel = on_bf(&s, P1, &SERRA_ANGEL);
    let lions = on_bf(&s, P1, &SAVANNAH_LIONS);
    assert!(
        try_cast(
            &s,
            P0,
            &CRUEL_ALLIANCE,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRUEL_ALLIANCE,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_none(), "exiled");
    assert_eq!(s.player(P0).life, 20);
}

/// Cast using teamwork: any creature, and 3 life.
#[test]
fn cruel_alliance_with_teamwork_exiles_any_creature() {
    let s = cruel_alliance_position();
    let angel = on_bf(&s, P1, &SERRA_ANGEL);
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRUEL_ALLIANCE,
        vec![Target::Object(angel)],
        Payment {
            additional: vec![AdditionalCost::Teamwork(vec![bear])],
            ..Payment::from_pool()
        },
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn dark_deed_shrinks_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[DARK_DEED])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = on_bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DARK_DEED,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Decoy Ploy: one or both modes, a Villain card and a Hero card.
#[test]
fn decoy_ploy_returns_a_villain_and_or_a_hero() {
    let s = Scenario::new()
        .graveyard(P0, &[AGENTS_OF_HYDRA, BRAVE_BRAWLER])
        .hand(P0, &[DECOY_PLOY])
        .mana(P0, ManaType::Black, 2)
        .build();
    let villain = s.find_in_graveyard(P0, &AGENTS_OF_HYDRA).unwrap();
    let hero = s.find_in_graveyard(P0, &BRAVE_BRAWLER).unwrap();
    let card = s.find_in_hand(P0, &DECOY_PLOY).unwrap();
    // The Hero isn't a Villain.
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(hero)])
                .modes(vec![0])
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let both = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(villain), Target::Object(hero)])
                .modes(vec![0, 1])
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert!(both.find_in_hand(P0, &AGENTS_OF_HYDRA).is_some());
    assert!(both.find_in_hand(P0, &BRAVE_BRAWLER).is_some());
    let one = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(hero)])
                .modes(vec![1])
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert!(one.find_in_hand(P0, &BRAVE_BRAWLER).is_some());
    assert!(one.find_in_graveyard(P0, &AGENTS_OF_HYDRA).is_some());
}

/// Doctor Doom makes two Doombots, which give him indestructible.
#[test]
fn doctor_doom_makes_doombots_and_is_indestructible_with_them() {
    let s = Scenario::new()
        .hand(P0, &[DOCTOR_DOOM])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &DOCTOR_DOOM, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let bots = s.find_all_on_battlefield(P0, &cards::token_ids::DOOMBOT);
    assert_eq!(bots.len(), 2);
    assert_eq!(s.power(bots[0]), Some(3));
    let doom = on_bf(&s, P0, &DOCTOR_DOOM);
    assert!(s.has_keyword(doom, Keyword::Indestructible));
}

/// Without an artifact creature or a Plan he isn't indestructible; a Plan
/// is enough.
#[test]
fn doctor_doom_is_indestructible_with_a_plan() {
    let alone = Scenario::new().battlefield(P0, &[DOCTOR_DOOM]).build();
    let doom = on_bf(&alone, P0, &DOCTOR_DOOM);
    assert!(!alone.has_keyword(doom, Keyword::Indestructible));
    let plan = Scenario::new()
        .battlefield(P0, &[DOCTOR_DOOM, ROBOT_DOMINATION])
        .build();
    let doom = on_bf(&plan, P0, &DOCTOR_DOOM);
    assert!(plan.has_keyword(doom, Keyword::Indestructible));
}

/// At the beginning of his controller's end step: draw a card, lose 1 life.
#[test]
fn doctor_doom_draws_and_drains_at_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[DOCTOR_DOOM])
        .library(P0, &[FOREST])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::End);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).life, 19);
}

/// Elektra destroys a creature an opponent controls with power 3 or less.
#[test]
fn elektra_destroys_a_small_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .hand(P0, &[ELEKTRA_DAUGHTER_OF_THE_HAND])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = on_bf(&s, P1, &SERRA_ANGEL);
    let lions = on_bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELEKTRA_DAUGHTER_OF_THE_HAND,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(lions)]));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

fn grim_reaper_attacks() -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIM_REAPER_LETHAL_LEGIONNAIRE])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let reaper = on_bf(&s, P0, &GRIM_REAPER_LETHAL_LEGIONNAIRE);
    resolve_top(&attack(&s, P0, &[reaper], P1))
}

/// Grim Reaper: paying {3}{B} returns a creature card tapped and attacking
/// with a finality counter.
#[test]
fn grim_reaper_returns_a_creature_attacking() {
    let s = grim_reaper_attacks();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = targets_if_asked(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let o = s.object(bear).unwrap();
    assert!(o.tapped);
    assert!(o.is_attacking());
    assert_eq!(o.counter(&CounterKind::finality()), 1);
}

#[test]
fn grim_reaper_may_decline() {
    let s = grim_reaper_attacks();
    let s = pay(&s, P0, None);
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Hour of Defeat destroys a creature, then surveils 1.
#[test]
fn hour_of_defeat_destroys_and_surveils() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[FOREST, ISLAND])
        .hand(P0, &[HOUR_OF_DEFEAT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = on_bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOUR_OF_DEFEAT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let forest = s.player(P0).library[0];
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// HYDRA Infiltration: the opponent discards two as it enters.
#[test]
fn hydra_infiltration_makes_an_opponent_discard_two() {
    let s = Scenario::new()
        .hand(P0, &[HYDRA_INFILTRATION])
        .hand(P1, &[FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HYDRA_INFILTRATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Player(P1)]));
    let two = s.player(P1).hand[..2].to_vec();
    let s = choose(&s, P1, two);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// A creature attacking alone drains 1; two attackers don't.
#[test]
fn hydra_infiltration_drains_when_a_creature_attacks_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HYDRA_INFILTRATION, SAVANNAH_LIONS, BEAR_CUB])
        .build();
    let lions = on_bf(&s, P0, &SAVANNAH_LIONS);
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let alone = attack(&s, P0, &[lions], P1);
    let alone = resolve_top(&targets_if_asked(&alone, P0, vec![Target::Player(P1)]));
    assert_eq!(alone.player(P1).life, 19);
    assert_eq!(alone.player(P0).life, 21);
    let both = attack(&s, P0, &[lions, bear], P1);
    assert!(both.stack.is_empty());
}

/// HYDRA Troopers: a tapped Villain with two creature cards in the
/// graveyard, otherwise mill two.
#[test]
fn hydra_troopers_make_a_villain_or_mill() {
    let with = Scenario::new()
        .graveyard(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .hand(P0, &[HYDRA_TROOPERS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let with = resolve_top(&resolve_top(&cast(
        &with,
        P0,
        &HYDRA_TROOPERS,
        vec![],
        Payment::from_pool(),
    )));
    let villain = on_bf(&with, P0, &cards::token_ids::VILLAIN);
    assert!(with.object(villain).unwrap().tapped);
    assert_eq!(with.player(P0).library.len(), 3);
    let without = Scenario::new()
        .graveyard(P0, &[BEAR_CUB, LIGHTNING_BOLT])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .hand(P0, &[HYDRA_TROOPERS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let without = resolve_top(&resolve_top(&cast(
        &without,
        P0,
        &HYDRA_TROOPERS,
        vec![],
        Payment::from_pool(),
    )));
    assert!(
        without
            .find_on_battlefield(P0, &cards::token_ids::VILLAIN)
            .is_none()
    );
    assert_eq!(without.player(P0).library.len(), 1);
}

/// Kingpin's Enforcers: {2}{B}, sacrifice an artifact or creature: draw.
#[test]
fn kingpins_enforcers_sacrifice_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[KINGPINS_ENFORCERS, BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let enforcers = on_bf(&s, P0, &KINGPINS_ENFORCERS);
    let bear = on_bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(enforcers, Keyword::Lifelink));
    let i = ability_index(&s, enforcers, "Sacrifice an artifact");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            enforcers,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bear)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Madame Masque connives as she enters; the second card drawn in a turn
/// makes a Villain.
#[test]
fn madame_masque_connives_and_rewards_the_second_draw() {
    let s = Scenario::new()
        .hand(P0, &[MADAME_MASQUE, OPT])
        .library(P0, &[SAVANNAH_LIONS, FOREST, ISLAND])
        .mana(P0, ManaType::Black, 5)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &MADAME_MASQUE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let s = choose(&s, P0, vec![lions]);
    let masque = on_bf(&s, P0, &MADAME_MASQUE);
    assert_eq!(plus(&s, masque), 1, "discarded a nonland card");
    assert!(
        s.find_on_battlefield(P0, &cards::token_ids::VILLAIN)
            .is_none()
    );
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let s = keep_all(&s);
    assert_eq!(s.stack.len(), 1, "the second card drawn this turn");
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &cards::token_ids::VILLAIN)
            .is_some()
    );
}

/// The Masters of Evil: other Villains get +2/+1.
#[test]
fn the_masters_of_evil_pump_other_villains() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_MASTERS_OF_EVIL, AGENTS_OF_HYDRA, BEAR_CUB])
        .build();
    let masters = on_bf(&s, P0, &THE_MASTERS_OF_EVIL);
    let agents = on_bf(&s, P0, &AGENTS_OF_HYDRA);
    let bear = on_bf(&s, P0, &BEAR_CUB);
    assert_eq!((s.power(agents), s.toughness(agents)), (Some(3), Some(2)));
    assert_eq!((s.power(masters), s.toughness(masters)), (Some(5), Some(6)));
    assert_eq!(s.power(bear), Some(2));
}

/// ... and, discarded from hand, find a Plan.
#[test]
fn the_masters_of_evil_search_for_a_plan() {
    let s = Scenario::new()
        .hand(P0, &[THE_MASTERS_OF_EVIL])
        .library(P0, &[FOREST, ROBOT_DOMINATION])
        .mana(P0, ManaType::Black, 2)
        .build();
    let masters = s.find_in_hand(P0, &THE_MASTERS_OF_EVIL).unwrap();
    let i = ability_index(&s, masters, "Discard this card");
    let s = activate(&s, P0, masters, i, vec![], Payment::from_pool()).unwrap();
    assert!(s.find_in_graveyard(P0, &THE_MASTERS_OF_EVIL).is_some());
    let s = resolve_top(&s);
    let plan = s.player(P0).library[1];
    let s = choose(&s, P0, vec![plan]);
    assert!(s.find_in_hand(P0, &ROBOT_DOMINATION).is_some());
}

/// M.O.D.O.K.: opponents' creatures get -1/-1; paying 3 life, he connives,
/// only during his controller's turn.
#[test]
fn modok_shrinks_opponents_and_connives_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[M_O_D_O_K, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[SAVANNAH_LIONS])
        .build();
    let modok = on_bf(&s, P0, &M_O_D_O_K);
    let angel = on_bf(&s, P1, &SERRA_ANGEL);
    let bear = on_bf(&s, P0, &BEAR_CUB);
    assert_eq!(s.power(angel), Some(3));
    assert_eq!(s.power(bear), Some(2));
    assert!(s.has_keyword(modok, Keyword::Flying));
    assert!(s.has_keyword(modok, Keyword::Lifelink));
    let i = ability_index(&s, modok, "Pay 3 life");
    let s2 = resolve_top(&activate(&s, P0, modok, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s2.player(P0).life, 17);
    // One card in hand: the Lions are discarded at once.
    assert!(s2.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(plus(&s2, modok), 1);
    // Not during an opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[M_O_D_O_K])
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let modok = on_bf(&s, P0, &M_O_D_O_K);
    assert!(activate(&s, P0, modok, i, vec![], Payment::from_pool()).is_err());
}

fn moonstone_discards_a_bolt() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[MOONSTONE_HARSH_MISTRESS, M_O_D_O_K])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let modok = on_bf(&s, P0, &M_O_D_O_K);
    let i = ability_index(&s, modok, "Pay 3 life");
    let s = resolve_top(&activate(&s, P0, modok, i, vec![], Payment::from_pool()).unwrap());
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![bolt]);
    assert_eq!(s.stack.len(), 1, "Moonstone's trigger");
    resolve_top(&s)
}

/// Moonstone: the discarded card may be exiled and played.
#[test]
fn moonstone_exiles_a_discarded_card_to_play_it() {
    let s = moonstone_discards_a_bolt();
    let s = option(&s, P0, 1);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn moonstone_may_leave_the_card_in_the_graveyard() {
    let s = moonstone_discards_a_bolt();
    let s = option(&s, P0, 0);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

/// Ninja of the Hand's power-up: each opponent discards, and a counter.
#[test]
fn ninja_of_the_hand_powers_up() {
    let s = Scenario::new()
        .battlefield(P0, &[NINJA_OF_THE_HAND])
        .hand(P1, &[FOREST])
        .mana(P0, ManaType::Black, 5)
        .build();
    let ninja = on_bf(&s, P0, &NINJA_OF_THE_HAND);
    assert!(s.has_keyword(ninja, Keyword::Deathtouch));
    let i = ability_index(&s, ninja, "Power-up");
    let s = resolve_top(&activate(&s, P0, ninja, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(plus(&s, ninja), 1);
}

/// Project Deathlok Soldier returns from the graveyard to hand.
#[test]
fn project_deathlok_soldier_returns_to_hand() {
    let s = Scenario::new()
        .graveyard(P0, &[PROJECT_DEATHLOK_SOLDIER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let soldier = s.find_in_graveyard(P0, &PROJECT_DEATHLOK_SOLDIER).unwrap();
    let i = ability_index(&s, soldier, "Return this card");
    let s = resolve_top(&activate(&s, P0, soldier, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &PROJECT_DEATHLOK_SOLDIER).is_some());
}

/// Red Room Recruit connives: a counter for a nonland discard only.
#[test]
fn red_room_recruit_connives() {
    let s = Scenario::new()
        .hand(P0, &[RED_ROOM_RECRUIT, FOREST])
        .library(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &RED_ROOM_RECRUIT,
        vec![],
        Payment::from_pool(),
    )));
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let nonland = choose(&s, P0, vec![lions]);
    let recruit = on_bf(&nonland, P0, &RED_ROOM_RECRUIT);
    assert_eq!(plus(&nonland, recruit), 1);
    let land = choose(&s, P0, vec![forest]);
    assert_eq!(plus(&land, recruit), 0);
}

/// Robot Domination: a creature card put into its controller's graveyard
/// draws, drains 1 and adds a plan counter; the third sacrifices it for
/// three Robot Villains.
#[test]
fn robot_domination_plans_robots() {
    let s = Scenario::new()
        .battlefield(P0, &[ROBOT_DOMINATION, BEAR_CUB])
        .counters(P0, &ROBOT_DOMINATION, CounterKind::Named("plan".into()), 2)
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.stack.len(), 1, "the third plan counter");
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &ROBOT_DOMINATION).is_some());
    assert_eq!(
        s.find_all_on_battlefield(P0, &cards::token_ids::ROBOT_VILLAIN)
            .len(),
        3
    );
}

/// A noncreature card doesn't trigger it.
#[test]
fn robot_domination_ignores_noncreature_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[ROBOT_DOMINATION])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
}

/// Roxxon Brutes: the second card drawn each turn puts a +1/+1 counter on
/// target creature.
#[test]
fn roxxon_brutes_reward_the_second_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[ROXXON_BRUTES, BEAR_CUB])
        .hand(P0, &[OPT, OPT])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let brutes = on_bf(&s, P0, &ROXXON_BRUTES);
    let bear = on_bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(brutes, Keyword::Menace));
    let s = keep_all(&resolve_top(&cast(
        &s,
        P0,
        &OPT,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.stack.is_empty());
    let s = keep_all(&resolve_top(&cast(
        &s,
        P0,
        &OPT,
        vec![],
        Payment::from_pool(),
    )));
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(plus(&s, bear), 1);
}

/// Stolen Stark Tech attaches itself as it enters, and the creature gains
/// indestructible until end of turn.
#[test]
fn stolen_stark_tech_attaches_and_protects() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[STOLEN_STARK_TECH])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &STOLEN_STARK_TECH,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(bear)]));
    let tech = on_bf(&s, P0, &STOLEN_STARK_TECH);
    assert_eq!(s.object(tech).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(!s.has_keyword(bear, Keyword::Indestructible));
    assert_eq!(s.power(bear), Some(3));
}

/// Super-Skrull's four abilities.
#[test]
fn super_skrull_uses_every_color() {
    let s = Scenario::new()
        .battlefield(P0, &[SUPER_SKRULL])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P1, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 14)
        .build();
    let skrull = on_bf(&s, P0, &SUPER_SKRULL);
    let angel = on_bf(&s, P1, &SERRA_ANGEL);
    assert!(s.has_keyword(skrull, Keyword::Flying));
    let run = |s: &GameState, text: &str, targets: Vec<Target>| {
        let i = ability_index(s, skrull, text);
        resolve_top(&activate(s, P0, skrull, i, targets, Payment::from_pool()).unwrap())
    };
    let s = run(&s, "{2}{W}", vec![]);
    let wall = on_bf(&s, P0, &cards::token_ids::WALL_0_4_COLORLESS_DEFENDER);
    assert!(s.has_keyword(wall, Keyword::Defender));
    let s = run(&s, "{3}{G}", vec![]);
    assert_eq!(s.power(skrull), Some(8));
    let s = run(&s, "{4}{R}", vec![Target::Object(angel)]);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let s = run(&s, "{5}{U}", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).hand.len(), 4);
}

/// Swordsman: another Villain entering moves an Equipment onto a creature.
#[test]
fn swordsman_attaches_equipment_when_a_villain_enters() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SWORDSMAN_SHARP_SCOUNDREL, STOLEN_STARK_TECH, BEAR_CUB],
        )
        .hand(P0, &[AGENTS_OF_HYDRA])
        .mana(P0, ManaType::Black, 2)
        .build();
    let tech = on_bf(&s, P0, &STOLEN_STARK_TECH);
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &AGENTS_OF_HYDRA,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(tech), Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!(s.object(tech).unwrap().attached_to, Some(bear));
}

/// ... and an equipped creature attacking connives.
#[test]
fn swordsman_makes_equipped_attackers_connive() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[SWORDSMAN_SHARP_SCOUNDREL, STOLEN_STARK_TECH, BEAR_CUB],
        )
        .attached(P0, &STOLEN_STARK_TECH, P0, &BEAR_CUB)
        .library(P0, &[SAVANNAH_LIONS])
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let swordsman = on_bf(&s, P0, &SWORDSMAN_SHARP_SCOUNDREL);
    let s = attack(&s, P0, &[bear, swordsman], P1);
    assert_eq!(s.stack.len(), 1, "only the equipped attacker");
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(plus(&s, bear), 1);
}

/// Klaw, Sonic Subjugator: "When Klaw enters, target player reveals a
/// number of cards from their hand equal to one plus the number of creature
/// cards in your graveyard. You choose one of them. That player discards
/// that card."
#[test]
fn klaw_has_a_player_reveal_and_discard_the_card_you_choose() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .hand(P0, &[KLAW_SONIC_SUBJUGATOR])
        .graveyard(P0, &[BEAR_CUB, FOREST])
        .hand(P1, &[LIGHTNING_BOLT, FOREST, SERRA_ANGEL])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KLAW_SONIC_SUBJUGATOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    // One plus one creature card: two cards, chosen by the player.
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let angel = s.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::ChooseObjects { count: 2, .. },
            ..
        })
    ));
    let s = choose(&s, P1, vec![bolt, angel]);
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Thunderbolts Conspiracy: a Villain that dies comes back with a
/// finality counter, a Hero in addition; a non-Villain doesn't.
#[test]
fn thunderbolts_conspiracy_returns_a_villain_as_a_hero() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                THUNDERBOLTS_CONSPIRACY,
                YELLOWJACKET_HEARTLESS_MARAUDER,
                BEAR_CUB,
            ],
        )
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "a Bear isn't a Villain");
    let jacket = on_bf(&s, P0, &YELLOWJACKET_HEARTLESS_MARAUDER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(jacket)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let jacket = on_bf(&s, P0, &YELLOWJACKET_HEARTLESS_MARAUDER);
    assert_eq!(
        s.object(jacket).unwrap().counter(&CounterKind::finality()),
        1
    );
    let subtypes = s.characteristics(jacket).unwrap().subtypes;
    assert!(subtypes.contains(&"Hero".to_string()));
    assert!(subtypes.contains(&"Villain".to_string()));
}

fn too_evil_position() -> GameState {
    Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .graveyard(P0, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[TOO_EVIL_TO_STAY_DEAD])
        .mana(P0, ManaType::Black, 3)
        .build()
}

/// Too Evil to Stay Dead: mana value 4 or less, or any creature card with
/// teamwork.
#[test]
fn too_evil_to_stay_dead_returns_a_small_creature() {
    let s = too_evil_position();
    let big = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let small = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TOO_EVIL_TO_STAY_DEAD,
            vec![Target::Object(big)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOO_EVIL_TO_STAY_DEAD,
        vec![Target::Object(small)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn too_evil_to_stay_dead_with_teamwork_returns_any_creature() {
    let s = too_evil_position();
    let angel = on_bf(&s, P0, &SERRA_ANGEL);
    let big = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOO_EVIL_TO_STAY_DEAD,
        vec![Target::Object(big)],
        Payment {
            additional: vec![AdditionalCost::Teamwork(vec![angel])],
            ..Payment::from_pool()
        },
    ));
    assert_eq!(s.find_all_on_battlefield(P0, &SERRA_ANGEL).len(), 2);
}

/// Unliving Legionnaire's power-up returns up to one creature card and
/// grows it.
#[test]
fn unliving_legionnaire_powers_up() {
    let s = Scenario::new()
        .battlefield(P0, &[UNLIVING_LEGIONNAIRE])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let legionnaire = on_bf(&s, P0, &UNLIVING_LEGIONNAIRE);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, legionnaire, "Power-up");
    // No target: just the counters.
    let alone =
        resolve_top(&activate(&s, P0, legionnaire, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus(&alone, legionnaire), 2);
    assert!(alone.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = resolve_top(
        &activate(
            &s,
            P0,
            legionnaire,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(plus(&s, legionnaire), 2);
    assert!(s.has_keyword(legionnaire, Keyword::Flying));
}

/// Visions of Villainy costs {1} less with a Villain; draw two, lose 2.
#[test]
fn visions_of_villainy_is_cheaper_with_a_villain() {
    let base = Scenario::new()
        .hand(P0, &[VISIONS_OF_VILLAINY])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Black, 2);
    let s = base.clone().build();
    assert!(try_cast(&s, P0, &VISIONS_OF_VILLAINY, vec![], Payment::from_pool()).is_err());
    let s = base
        .battlefield(P0, &[YELLOWJACKET_HEARTLESS_MARAUDER])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VISIONS_OF_VILLAINY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
}

/// Whiplash enters tapped.
#[test]
fn whiplash_enters_tapped() {
    let s = Scenario::new()
        .hand(P0, &[WHIPLASH_VENGEFUL_ENGINEER])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WHIPLASH_VENGEFUL_ENGINEER,
        vec![],
        Payment::from_pool(),
    ));
    let whiplash = on_bf(&s, P0, &WHIPLASH_VENGEFUL_ENGINEER);
    assert!(s.object(whiplash).unwrap().tapped);
}

/// Attacking equipped, Whiplash drains X, X the Equipment attached to him;
/// unequipped, nothing.
#[test]
fn whiplash_drains_for_each_equipment() {
    let base = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WHIPLASH_VENGEFUL_ENGINEER]);
    let s = base.clone().build();
    let whiplash = on_bf(&s, P0, &WHIPLASH_VENGEFUL_ENGINEER);
    let s = attack(&s, P0, &[whiplash], P1);
    assert!(s.stack.is_empty(), "not equipped");
    let s = base
        .attached(P0, &BASILISK_COLLAR, P0, &WHIPLASH_VENGEFUL_ENGINEER)
        .attached(P0, &BASILISK_COLLAR, P0, &WHIPLASH_VENGEFUL_ENGINEER)
        .build();
    let whiplash = on_bf(&s, P0, &WHIPLASH_VENGEFUL_ENGINEER);
    let s = resolve_top(&attack(&s, P0, &[whiplash], P1));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

/// Widow's Bite: one mode, both with teamwork.
#[test]
fn widows_bite_shrinks_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[WIDOWS_BITE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = on_bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &WIDOWS_BITE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

#[test]
fn widows_bite_with_teamwork_does_both() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[WIDOWS_BITE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let mine = on_bf(&s, P0, &SERRA_ANGEL);
    let theirs = on_bf(&s, P1, &SERRA_ANGEL);
    let card = s.find_in_hand(P0, &WIDOWS_BITE).unwrap();
    let s = resolve_top(&act_ok(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(theirs), Target::Object(theirs)])
            .payment(Payment {
                additional: vec![AdditionalCost::Teamwork(vec![mine])],
                ..Payment::from_pool()
            })
            .modes(vec![0, 1])
            .build(),
    ));
    assert!(s.has_keyword(theirs, Keyword::Deathtouch));
    assert_eq!(s.power(theirs), Some(2));
}

fn act_ok(s: &GameState, action: GameAction) -> GameState {
    apply(s, action, &ApplyFlags::NONE).unwrap_or_else(|e| panic!("{e}"))
}

/// Yellowjacket gets +1/+0 and lifelink when another Villain enters.
#[test]
fn yellowjacket_grows_when_a_villain_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[YELLOWJACKET_HEARTLESS_MARAUDER])
        .hand(P0, &[BEAR_CUB, LOKI_LAUFEYSON])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let jacket = on_bf(&s, P0, &YELLOWJACKET_HEARTLESS_MARAUDER);
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "not a Villain");
    let s = resolve_top(&cast(&s, P0, &LOKI_LAUFEYSON, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.power(jacket), Some(2));
    assert!(s.has_keyword(jacket, Keyword::Lifelink));
}

/// Yellowjacket, Heartless Marauder: "another Villain you control enters"
/// is any Villain permanent, a noncreature changeling artifact too.
#[test]
fn yellowjacket_grows_for_a_noncreature_villain() {
    let s = Scenario::new()
        .battlefield(P0, &[YELLOWJACKET_HEARTLESS_MARAUDER])
        .hand(P0, &[FIRDOCH_CORE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let jacket = s
        .find_on_battlefield(P0, &YELLOWJACKET_HEARTLESS_MARAUDER)
        .unwrap();
    let power = s.power(jacket).unwrap();
    let s = resolve_top(&cast(&s, P0, &FIRDOCH_CORE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.power(jacket), Some(power + 1));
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

/// Pox Plague (rule 101.4): each step is done by every player at once: the
/// halves of the permanents are sacrificed together, one event.
#[test]
fn pox_plague_sacrifices_are_one_event() {
    let s = Scenario::new()
        .hand(P0, &[POX_PLAGUE])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .permanent(P0, sweep_mourner())
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &POX_PLAGUE, vec![], Payment::from_pool()));
    let s = sweep_drive(&s);
    assert_eq!(s.player(P1).life, 10, "half their life");
    let mine = s.permanents().filter(|o| o.controller == P0).count();
    let theirs = s.permanents().filter(|o| o.controller == P1).count();
    assert_eq!((mine, theirs), (2, 1), "half of three, half of two");
    assert_eq!(s.player(P0).life, 11, "half of 20, then one life");
}

/// The second card drawn each turn makes a Villain and a plan counter; the
/// seventh counter sacrifices it, and then the opponent's next turn is
/// yours.
#[test]
fn construct_a_cosmic_cube_plans_to_a_controlled_turn() {
    let plan = CounterKind::Named("plan".into());
    let drawn = |counters: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[CONSTRUCT_A_COSMIC_CUBE])
            .counters(P0, &CONSTRUCT_A_COSMIC_CUBE, plan.clone(), counters)
            .hand(P0, &[DIVINATION])
            .mana(P0, ManaType::Blue, 3)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
        assert_eq!(s.stack.len(), 1, "one trigger, for the second card");
        let s = resolve_top(&s);
        assert!(
            s.find_on_battlefield(P0, &cards::token_ids::VILLAIN)
                .is_some()
        );
        s
    };
    let s = drawn(5);
    let cube = s.find_on_battlefield(P0, &CONSTRUCT_A_COSMIC_CUBE).unwrap();
    assert_eq!(s.object(cube).unwrap().counter(&plan), 6);
    assert!(s.stack.is_empty());

    let s = resolve_top(&drawn(6));
    assert!(s.find_in_graveyard(P0, &CONSTRUCT_A_COSMIC_CUBE).is_some());
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == mtg_engine::turn::Step::Upkeep
    });
    assert_eq!(s.decides_for(P1), P0);
}

/// An enchantment that gains its controller 1 life whenever a permanent of
/// this type enters.
fn watcher_for(subtype: &str) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype(subtype)),
            vec![],
            Effect::gain_life(1),
        ),
    )
}

#[test]
fn thunderbolts_conspiracy_brings_in_a_hero() {
    // Rule 611.2e: "that creature is a Hero" applies as it enters.
    let s = Scenario::new()
        .permanent(P0, watcher_for("Hero"))
        .battlefield(
            P0,
            &[THUNDERBOLTS_CONSPIRACY, YELLOWJACKET_HEARTLESS_MARAUDER],
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let jacket = on_bf(&s, P0, &YELLOWJACKET_HEARTLESS_MARAUDER);
    let mut s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(jacket)],
        Payment::from_pool(),
    );
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P0).life, 21);
}
