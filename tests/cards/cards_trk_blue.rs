//! Behaviour tests for the blue Star Trek (TRK) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn quest() -> CounterKind {
    CounterKind::Named("quest".into())
}

fn stun() -> CounterKind {
    CounterKind::Named("stun".into())
}

fn blue(s: Scenario, n: u32) -> Scenario {
    s.mana(P0, ManaType::Blue, n)
}

/// Resolves the stack until it is empty (no decisions expected).
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

fn refused_targets(s: &GameState, target: ObjectId) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(target)],
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Casts a modal spell from P0's hand with the mode, returning the result.
fn try_mode(
    s: &GameState,
    card: &OracleId,
    targets: Vec<Target>,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Anthropological Mission: "Whenever you cast a noncreature spell, put a
/// quest counter on this enchantment. Draw a card. Then discard a card
/// unless this enchantment has three or more quest counters on it."
#[test]
fn anthropological_mission_discards_until_three_quest_counters() {
    let position = |counters: u32| {
        let mut s = Scenario::new()
            .mana(P0, ManaType::White, 2)
            .hand(P0, &[SET_PHASERS_TO, SAVANNAH_LIONS])
            .battlefield(P0, &[ANTHROPOLOGICAL_MISSION])
            .battlefield(P1, &[SERRA_ANGEL])
            .unknown_library(P0, 5);
        if counters > 0 {
            s = s.counters(P0, &ANTHROPOLOGICAL_MISSION, quest(), counters);
        }
        s.build()
    };
    let cast_phasers = |s: &GameState| {
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        try_mode(s, &SET_PHASERS_TO, vec![obj(angel)], 0).unwrap()
    };
    // The first counter: draw, then discard.
    let s = position(0);
    let mission = s.find_on_battlefield(P0, &ANTHROPOLOGICAL_MISSION).unwrap();
    let s = resolve_top(&cast_phasers(&s));
    assert_eq!(s.object(mission).unwrap().counter(&quest()), 1);
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { .. })),
        "{:?}",
        s.pending
    );
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let s = choose(&s, P0, vec![lions]);
    assert_eq!(s.player(P0).hand.len(), 1);
    // The second: still discards.
    let s = position(1);
    let s = resolve_top(&cast_phasers(&s));
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    // The third counter: no discard.
    let s = position(2);
    let mission = s.find_on_battlefield(P0, &ANTHROPOLOGICAL_MISSION).unwrap();
    let s = resolve_top(&cast_phasers(&s));
    assert_eq!(s.object(mission).unwrap().counter(&quest()), 3);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 2, "Lions and the drawn card");
    // A creature spell doesn't trigger it.
    let s = position(0);
    let mission = s.find_on_battlefield(P0, &ANTHROPOLOGICAL_MISSION).unwrap();
    let s = cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.object(mission).unwrap().counter(&quest()), 0);
}

/// Cetacean Ops: "Ward {1}. Whenever you cast a noncreature spell, put a
/// +1/+1 counter on this creature."
#[test]
fn cetacean_ops_grows_on_noncreature_spells() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .hand(P0, &[SET_PHASERS_TO, SAVANNAH_LIONS])
        .battlefield(P0, &[CETACEAN_OPS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let ops = s.find_on_battlefield(P0, &CETACEAN_OPS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.abilities_of(ops).contains(&Ability::ward("{1}", 0)));
    let creature = cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    assert_eq!(
        creature.stack.len(),
        1,
        "a creature spell doesn't trigger it"
    );
    let s = resolve_all(&try_mode(&s, &SET_PHASERS_TO, vec![obj(angel)], 0).unwrap());
    assert_eq!(plus(&s, ops), 1);
    assert_eq!((s.power(ops), s.toughness(ops)), (Some(4), Some(4)));
}

/// Cloak and Phaser: "Strange new worlds — This spell costs {X} less to
/// cast, where X is the number of differently named lands you control.
/// Create two 2/2 black Romulan creature tokens. Draw two cards, then
/// discard a card."
#[test]
fn cloak_and_phaser_costs_less_per_differently_named_land() {
    let position = |mana: u32| {
        Scenario::new()
            .hand(P0, &[CLOAK_AND_PHASER])
            .battlefield(P0, &[PLAINS, PLAINS, ISLAND, FOREST])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, mana - 1)
            .unknown_library(P0, 6)
            .build()
    };
    // Three names (the two Plains count once): {5}{U}.
    assert!(
        try_cast(
            &position(5),
            P0,
            &CLOAK_AND_PHASER,
            vec![],
            Payment::from_pool()
        )
        .is_err(),
        "costs 6"
    );
    let s = resolve_top(&cast(
        &position(6),
        P0,
        &CLOAK_AND_PHASER,
        vec![],
        Payment::from_pool(),
    ));
    let romulans: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == "Romulan Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(romulans.len(), 2);
    assert!(
        romulans
            .iter()
            .all(|&r| s.power(r) == Some(2) && s.toughness(r) == Some(2))
    );
    assert_eq!(s.player(P0).hand.len(), 2, "drew two");
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let card = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![card]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 2, "itself and the discard");
}

/// Cloistered Telepath: "Flash. When this creature enters, draw a card,
/// then discard a card."
#[test]
fn cloistered_telepath_has_flash_and_loots() {
    let s = blue(Scenario::new(), 2)
        .active_player(P1)
        .hand(P0, &[CLOISTERED_TELEPATH])
        .unknown_library(P0, 3)
        .build();
    let s = if s.priority == Some(P1) {
        act(&s, GameAction::pass(P1))
    } else {
        s
    };
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CLOISTERED_TELEPATH,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &CLOISTERED_TELEPATH).is_some());
    // The drawn card was the only one to discard, so no choice was asked.
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 2, "drew a card");
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Consider the Prime Directive: "Choose one — Interfere: counter target
/// spell unless its controller pays {3}. Observe: tap up to one target
/// creature and put a stun counter on it. Draw a card."
#[test]
fn consider_the_prime_directive_counters_or_observes() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P0, ManaType::Blue, 3)
        .mana(P1, ManaType::White, 4)
        .hand(P0, &[CONSIDER_THE_PRIME_DIRECTIVE])
        .hand(P1, &[SAVANNAH_LIONS])
        .unknown_library(P0, 3)
        .build();
    let s = cast(&s, P1, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    let lions_spell = s.stack.last().unwrap().source_object();
    let s = act(&s, GameAction::pass(P1));
    let id = s.find_in_hand(P0, &CONSIDER_THE_PRIME_DIRECTIVE).unwrap();
    let cast_interfere = act(
        &s,
        GameAction::cast(P0, id)
            .targets(vec![obj(lions_spell)])
            .payment(Payment::from_pool())
            .mode(Some(0))
            .build(),
    );
    // The caster declines to pay: countered.
    let resolved = resolve_top(&cast_interfere);
    let declined = pay(&resolved, P1, None);
    assert!(declined.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(declined.player(P1).graveyard.len(), 1);
    // Paying {3} lets it resolve.
    let resolved = resolve_top(&cast_interfere);
    let paid = pay(&resolved, P1, Some(Payment::from_pool()));
    let paid = resolve_all(&paid);
    assert!(paid.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());

    // Observe: a target taps and gets a stun counter; a card is drawn either way.
    let s = blue(Scenario::new(), 3)
        .hand(P0, &[CONSIDER_THE_PRIME_DIRECTIVE])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let with =
        resolve_top(&try_mode(&s, &CONSIDER_THE_PRIME_DIRECTIVE, vec![obj(angel)], 1).unwrap());
    let o = with.object(angel).unwrap();
    assert!(o.tapped);
    assert_eq!(o.counter(&stun()), 1);
    assert_eq!(with.player(P0).hand.len(), 1);
    let without = resolve_top(
        &try_mode(&s, &CONSIDER_THE_PRIME_DIRECTIVE, vec![Target::Unchosen], 1)
            .or_else(|_| try_mode(&s, &CONSIDER_THE_PRIME_DIRECTIVE, vec![], 1))
            .unwrap(),
    );
    assert!(!without.object(angel).unwrap().tapped, "up to one target");
    assert_eq!(without.player(P0).hand.len(), 1, "drew anyway");
}

/// Data, New Life: "Whenever you draw a card, put a +1/+1 counter on Data."
#[test]
fn data_grows_whenever_you_draw() {
    let s = blue(Scenario::new(), 3)
        .hand(P0, &[CONSIDER_THE_PRIME_DIRECTIVE])
        .battlefield(P0, &[DATA_NEW_LIFE])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let data = s.find_on_battlefield(P0, &DATA_NEW_LIFE).unwrap();
    assert_eq!((s.power(data), s.toughness(data)), (Some(0), Some(1)));
    let s = resolve_all(
        &try_mode(&s, &CONSIDER_THE_PRIME_DIRECTIVE, vec![Target::Unchosen], 1)
            .or_else(|_| try_mode(&s, &CONSIDER_THE_PRIME_DIRECTIVE, vec![], 1))
            .unwrap(),
    );
    assert_eq!(plus(&s, data), 1);
    // The opponent's draw doesn't count.
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::Upkeep)
        .battlefield(P0, &[DATA_NEW_LIFE])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let data = s.find_on_battlefield(P0, &DATA_NEW_LIFE).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(plus(&s, data), 0);
}

/// Deep Space Scan: "Strange new worlds — Draw X cards, where X is the
/// number of differently named lands you control. You have no maximum hand
/// size until your next turn."
#[test]
fn deep_space_scan_draws_and_lifts_the_hand_limit_until_your_next_turn() {
    let s = blue(Scenario::new(), 6)
        .hand(P0, &[DEEP_SPACE_SCAN])
        .battlefield(P0, &[ISLAND, ISLAND, PLAINS, FOREST])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEEP_SPACE_SCAN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3, "three names");
    assert_eq!(s.max_hand_size(P0).unwrap_or(usize::MAX), usize::MAX);
    // Through the opponent's turn: still no maximum.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End
    });
    assert_eq!(s.max_hand_size(P0).unwrap_or(usize::MAX), usize::MAX);
    // Their turn ends, mine begins: the usual seven.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert_eq!(s.max_hand_size(P0), Some(7));
}

/// Emergency Holographic Crew: "When this creature enters, choose one —
/// Return target Spacecraft card from your graveyard to your hand; or
/// surveil 2."
#[test]
fn emergency_holographic_crew_returns_a_spacecraft_or_surveils() {
    let s = blue(Scenario::new(), 4)
        .hand(P0, &[EMERGENCY_HOLOGRAPHIC_CREW])
        .graveyard(P0, &[ENTERPRISE_NX_01, BEAR_CUB])
        .graveyard(P1, &[U_S_S_EXCELSIOR_CUTTING_EDGE])
        .library(P0, &[PLAINS, FOREST, ISLAND])
        .build();
    let ship = s.find_in_graveyard(P0, &ENTERPRISE_NX_01).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let theirs = s
        .find_in_graveyard(P1, &U_S_S_EXCELSIOR_CUTTING_EDGE)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMERGENCY_HOLOGRAPHIC_CREW,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let returned = option(&s, P0, 0);
    assert!(refused_targets(&returned, bear), "not a Spacecraft");
    assert!(refused_targets(&returned, theirs), "your graveyard");
    let returned = resolve_top(&choose_targets(&returned, P0, vec![obj(ship)]));
    assert!(returned.find_in_hand(P0, &ENTERPRISE_NX_01).is_some());
    // Surveil 2: put the top card into the graveyard.
    let surveil = resolve_top(&option(&s, P0, 1));
    let top = *surveil.player(P0).library.first().unwrap();
    assert!(matches!(
        surveil.pending,
        Some(Decision::EffectChoice { .. })
    ));
    let surveil = choose(&surveil, P0, vec![top]);
    assert_eq!(surveil.player(P0).library.len(), 2);
    assert_eq!(surveil.player(P0).graveyard.len(), 3);
}

/// Ensign Pavel Chekov: "Strange new worlds — When Ensign Chekov enters,
/// each opponent exiles the top X cards of their library, where X is the
/// number of differently named lands you control. For each opponent, choose
/// a land card that player owns exiled this way. You may play the chosen
/// cards for as long as they remain exiled."
#[test]
fn chekov_exiles_cards_and_lets_you_play_a_chosen_land() {
    let s = blue(Scenario::new(), 4)
        .hand(P0, &[ENSIGN_PAVEL_CHEKOV])
        .battlefield(P0, &[ISLAND, ISLAND, PLAINS, FOREST])
        .library(P1, &[BEAR_CUB, MOUNTAIN, SWAMP, SAVANNAH_LIONS, PLAINS])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENSIGN_PAVEL_CHEKOV,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // Three names: the top three of the opponent's library are exiled.
    let exiled_cards: Vec<ObjectId> = s
        .exile
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().owner == P1)
        .collect();
    assert_eq!(exiled_cards.len(), 3);
    assert_eq!(s.player(P1).library.len(), 2);
    let mountain = exiled(&s, &MOUNTAIN);
    let swamp = exiled(&s, &SWAMP);
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { .. })),
        "{:?}",
        s.pending
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![exiled(&s, &BEAR_CUB)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land card"
    );
    let s = choose(&s, P0, vec![mountain]);
    // The chosen land can be played; the other can't.
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, swamp).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = act(&s, GameAction::play_land(P0, mountain).build());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// Enterprise NX-01: "When Enterprise NX-01 enters, tap target creature an
/// opponent controls and put a stun counter on it. Station. 6+ | Flying,
/// vigilance"
#[test]
fn enterprise_nx_01_stuns_an_opposing_creature() {
    let s = blue(Scenario::new(), 4)
        .hand(P0, &[ENTERPRISE_NX_01])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENTERPRISE_NX_01,
        vec![],
        Payment::from_pool(),
    ));
    assert!(refused_targets(&s, bear), "an opponent's creature");
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    let o = s.object(angel).unwrap();
    assert!(o.tapped);
    assert_eq!(o.counter(&stun()), 1);
    let ship = s.find_on_battlefield(P0, &ENTERPRISE_NX_01).unwrap();
    assert!(!s.is_creature(ship));
}

/// Federation Probe: "Flying. When this creature enters, choose one —
/// target creature gets +1/+1 until end of turn; or surveil 1."
#[test]
fn federation_probe_pumps_or_surveils() {
    let s = blue(Scenario::new(), 1)
        .hand(P0, &[FEDERATION_PROBE])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[PLAINS, FOREST])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FEDERATION_PROBE,
        vec![],
        Payment::from_pool(),
    ));
    let probe = s.find_on_battlefield(P0, &FEDERATION_PROBE).unwrap();
    assert!(s.has_keyword(probe, Keyword::Flying));
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let pumped = resolve_top(&choose_targets(&option(&s, P0, 0), P0, vec![obj(bear)]));
    assert_eq!(
        (pumped.power(bear), pumped.toughness(bear)),
        (Some(3), Some(3))
    );
    let surveil = resolve_top(&option(&s, P0, 1));
    assert!(matches!(
        surveil.pending,
        Some(Decision::EffectChoice { .. })
    ));
    let top = *surveil.player(P0).library.first().unwrap();
    let surveil = choose(&surveil, P0, vec![top]);
    assert_eq!(surveil.player(P0).graveyard.len(), 1);
    assert_eq!(surveil.player(P0).library.len(), 1);
}

/// Guidance Failure: "This spell costs {1} less to cast if it targets an
/// attacking creature. Target creature or Spacecraft's owner puts it on
/// their choice of the top or bottom of their library."
#[test]
fn guidance_failure_costs_less_against_an_attacker() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .hand(P0, &[GUIDANCE_FAILURE])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P0, &[ENTERPRISE_NX_01])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P1, 3)
        .unknown_library(P0, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let ship = s.find_on_battlefield(P0, &ENTERPRISE_NX_01).unwrap();
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| {
        s.priority == Some(P0) && s.turn.step == Step::DeclareAttackers && s.pending.is_none()
    });
    assert!(
        try_cast(
            &s,
            P0,
            &GUIDANCE_FAILURE,
            vec![obj(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking: {{3}}{{U}}"
    );
    let cast_it = cast(
        &s,
        P0,
        &GUIDANCE_FAILURE,
        vec![obj(bear)],
        Payment::from_pool(),
    );
    let resolved = resolve_top(&cast_it);
    assert!(matches!(
        resolved.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::TopOrBottom { .. },
            ..
        })
    ));
    let top = option(&resolved, P1, 0);
    let first = *top.player(P1).library.first().unwrap();
    assert_eq!(top.object(first).unwrap().card.oracle_id, Some(BEAR_CUB));
    let bottom = option(&resolved, P1, 1);
    let last = *bottom.player(P1).library.last().unwrap();
    assert_eq!(bottom.object(last).unwrap().card.oracle_id, Some(BEAR_CUB));
    // A Spacecraft that isn't a creature is a legal target too (full price).
    assert!(
        try_cast(
            &s,
            P0,
            &GUIDANCE_FAILURE,
            vec![obj(ship)],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking: {{3}}{{U}}"
    );
    let s = Scenario::new()
        .hand(P0, &[GUIDANCE_FAILURE])
        .battlefield(P0, &[ENTERPRISE_NX_01])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P0, 3)
        .build();
    let ship = s.find_on_battlefield(P0, &ENTERPRISE_NX_01).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GUIDANCE_FAILURE,
        vec![obj(ship)],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::TopOrBottom { .. },
            ..
        })
    ));
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &ENTERPRISE_NX_01).is_none());
}

/// Gwyndala, the Progeny: "When Gwyndala enters, create a colorless
/// Equipment artifact token named Neuroflux Heirloom with "Equipped
/// creature gets +1/+1" and equip {2}. Attach it to Gwyndala. {2}: Each
/// Equipment token you control becomes a copy of target Equipment you
/// control until end of turn."
#[test]
fn gwyndala_makes_and_attaches_an_equipment_and_copies_equipment() {
    let s = blue(Scenario::new(), 2)
        .hand(P0, &[GWYNDALA_THE_PROGENY])
        .battlefield(P0, &[ANCESTRAL_BLADE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let blade = s.find_on_battlefield(P0, &ANCESTRAL_BLADE).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &GWYNDALA_THE_PROGENY,
        vec![],
        Payment::from_pool(),
    ));
    let gwyndala = s.find_on_battlefield(P0, &GWYNDALA_THE_PROGENY).unwrap();
    let heirloom = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Neuroflux Heirloom")
        .map(|o| o.id)
        .unwrap();
    assert_eq!(s.object(heirloom).unwrap().attached_to, Some(gwyndala));
    assert_eq!(
        (s.power(gwyndala), s.toughness(gwyndala)),
        (Some(2), Some(2))
    );
    // {2}: the token becomes a copy of the Ancestral Blade; the real one is
    // unchanged.
    let i = ability_index(&s, gwyndala, "becomes a copy");
    let s = resolve_top(
        &activate(&s, P0, gwyndala, i, vec![obj(blade)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.characteristics(heirloom).unwrap().name, "Ancestral Blade");
    assert_eq!(s.characteristics(blade).unwrap().name, "Ancestral Blade");
    assert!(s.object(heirloom).unwrap().card.is_token);
    assert!(!s.object(blade).unwrap().card.is_token);
    // Only your own Equipment can be targeted.
    let theirs = Scenario::new()
        .battlefield(P0, &[GWYNDALA_THE_PROGENY])
        .battlefield(P1, &[ANCESTRAL_BLADE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let g2 = theirs
        .find_on_battlefield(P0, &GWYNDALA_THE_PROGENY)
        .unwrap();
    let their_blade = theirs.find_on_battlefield(P1, &ANCESTRAL_BLADE).unwrap();
    let i2 = ability_index(&theirs, g2, "becomes a copy");
    assert!(
        activate(
            &theirs,
            P0,
            g2,
            i2,
            vec![obj(their_blade)],
            Payment::from_pool()
        )
        .is_err()
    );
    // It lasts until end of turn.
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.characteristics(heirloom).unwrap().name, "Ancestral Blade");
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(
        s.characteristics(heirloom).unwrap().name,
        "Neuroflux Heirloom"
    );
}

fn charge() -> CounterKind {
    mtg_engine::mechanics::station::charge()
}

/// Kicks once, paying from the pool.
fn kicked_from_pool() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    }
}

/// P1's turn: P1 casts `card` at `targets`, tapping their `tap` lands (and
/// holding `spare` untapped), then passes so that P0 holds priority with the
/// spell on the stack.
fn opponent_spell_on_stack(
    card: &OracleId,
    targets: Vec<Target>,
    tap: &[OracleId],
    spare: &[OracleId],
    p0: Scenario,
) -> GameState {
    let lands: Vec<OracleId> = tap.iter().chain(spare).cloned().collect();
    let s = p0
        .active_player(P1)
        .hand(P1, std::slice::from_ref(card))
        .battlefield(P1, &lands)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let mut ids: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect();
    ids.sort();
    let s = cast(&s, P1, card, targets, Payment::tap(&ids[..tap.len()]));
    act(&s, GameAction::pass(P1))
}

/// Highly Illogical: "Kicker {1}{U}. Counter target spell with mana value 2
/// or less. If this spell was kicked, instead counter target spell."
#[test]
fn highly_illogical_counters_cheap_spells_or_any_spell_when_kicked() {
    let position = |card: &OracleId, tap: &[OracleId]| {
        opponent_spell_on_stack(
            card,
            vec![],
            tap,
            &[],
            Scenario::new()
                .hand(P0, &[HIGHLY_ILLOGICAL])
                .mana(P0, ManaType::Blue, 4),
        )
    };
    let id = |s: &GameState| s.stack.last().unwrap().source_object();
    // Mana value 2: countered either way.
    let s = position(&GRIZZLY_BEARS, &[FOREST, FOREST]);
    let target = id(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &HIGHLY_ILLOGICAL,
        vec![obj(target)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P1).graveyard.len(), 1);
    // Mana value 4: only when kicked.
    let s = position(&HILL_GIANT, &[MOUNTAIN, FOREST, FOREST, FOREST]);
    let target = id(&s);
    assert!(
        try_cast(
            &s,
            P0,
            &HIGHLY_ILLOGICAL,
            vec![obj(target)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 4 needs the kicker"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &HIGHLY_ILLOGICAL,
        vec![obj(target)],
        kicked_from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

/// Hoshi Sato, Exolinguist: "Federation — When Hoshi Sato enters, look at
/// the top X cards of your library, where X is the number of creature types
/// among non-Borg creatures you control. Put one of them into your hand and
/// the rest on the bottom of your library in a random order."
#[test]
fn hoshi_sato_looks_at_one_card_per_creature_type() {
    let s = blue(Scenario::new(), 5)
        .hand(P0, &[HOSHI_SATO_EXOLINGUIST])
        .battlefield(P0, &[BEAR_CUB, VEXING_DRONE])
        .library(P0, &[FOREST, ISLAND, PLAINS, MOUNTAIN, SWAMP])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &HOSHI_SATO_EXOLINGUIST,
        vec![],
        Payment::from_pool(),
    )));
    // Human, Scientist and Bear (the Borg is ignored): the top three.
    let fourth = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![fourth]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only the top three"
    );
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
    let top = s.object(s.player(P0).library[0]).unwrap();
    assert_eq!(
        top.card.oracle_id,
        Some(MOUNTAIN),
        "the unseen cards stay on top"
    );
}

/// Humpback Whales: "Vigilance, ward {2}. Basic landcycling {2}."
#[test]
fn humpback_whales_have_vigilance_ward_and_basic_landcycling() {
    let s = blue(Scenario::new(), 2)
        .hand(P0, &[HUMPBACK_WHALES])
        .battlefield(P0, &[HUMPBACK_WHALES])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .build();
    let on_bf = s.find_on_battlefield(P0, &HUMPBACK_WHALES).unwrap();
    assert!(s.has_keyword(on_bf, Keyword::Vigilance));
    assert!(s.abilities_of(on_bf).contains(&Ability::ward("{2}", 0)));
    let me = s.find_in_hand(P0, &HUMPBACK_WHALES).unwrap();
    let i = s
        .abilities_of(me)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &HUMPBACK_WHALES).is_some());
    let forest = s.player(P0).library[1];
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Interstellar Effigy: "When this creature enters, return target creature
/// an opponent controls to its owner's hand."
#[test]
fn interstellar_effigy_bounces_an_opposing_creature() {
    let s = blue(Scenario::new(), 5)
        .hand(P0, &[INTERSTELLAR_EFFIGY])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INTERSTELLAR_EFFIGY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(refused_targets(&s, bear), "an opponent's creature");
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
}

/// Kobayashi Maru Scenario: "At the beginning of your upkeep, choose one
/// that hasn't been chosen — Hail; Sensors; Transport; Abandon Ship."
#[test]
fn kobayashi_maru_scenario_modes() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[KOBAYASHI_MARU_SCENARIO])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && s.pending.is_some()
    });
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    // Sensors: draw two.
    let hand = s.player(P0).hand.len();
    let sensors = resolve_top(&option(&s, P0, 1));
    assert_eq!(sensors.player(P0).hand.len(), hand + 2);
    // Transport: two Officers.
    let transport = resolve_top(&option(&s, P0, 2));
    let officers = transport
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Officer Token")
        .count();
    assert_eq!(officers, 2);
    // Abandon Ship: you lose the game.
    let lost = resolve_top(&option(&s, P0, 3));
    assert!(!lost.player(P0).in_game());
    // Hail: an opponent's creature with mana value 3 or less (the Bear, not
    // the Angel).
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let hail = option(&s, P0, 0);
    assert!(refused_targets(&hail, angel), "mana value 5");
    let hail = resolve_top(&choose_targets(&hail, P0, vec![obj(bear)]));
    assert!(hail.find_in_hand(P1, &BEAR_CUB).is_some());
    // Up to one target: none is fine.
    let none = resolve_top(&choose_targets(&option(&s, P0, 0), P0, vec![]));
    assert!(none.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Kobayashi Maru Scenario: a mode already chosen isn't offered again.
#[test]
fn kobayashi_maru_scenario_does_not_repeat_a_mode() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[KOBAYASHI_MARU_SCENARIO])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let upkeep = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && s.pending.is_some()
        })
    };
    let s = resolve_top(&option(&upkeep(&s), P0, 1));
    // P0's next upkeep: Sensors is no longer a choice.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End
    });
    let s = upkeep(&s);
    match &s.pending {
        Some(Decision::TriggerMode { available, .. }) => {
            assert_eq!(available, &vec![0, 2, 3], "Sensors was chosen")
        }
        other => panic!("{other:?}"),
    }
}

/// Lieutenant Commander Data: "Whenever a player casts a noncreature spell,
/// put a +1/+1 counter on Lieutenant Commander Data. {1}, Remove three
/// counters from among creatures you control: Draw a card."
#[test]
fn lieutenant_commander_data_grows_and_cashes_in_counters() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .hand(P0, &[SET_PHASERS_TO])
        .battlefield(P0, &[LIEUTENANT_COMMANDER_DATA, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .counters(
            P0,
            &LIEUTENANT_COMMANDER_DATA,
            CounterKind::PlusOnePlusOne,
            1,
        )
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let data = s
        .find_on_battlefield(P0, &LIEUTENANT_COMMANDER_DATA)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // Counters from among creatures you control: two on the Bear, one on Data.
    let i = ability_index(&s, data, "Remove three counters");
    let pay = Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![
            (bear, CounterKind::PlusOnePlusOne, 2),
            (data, CounterKind::PlusOnePlusOne, 1),
        ])],
        ..Payment::from_pool()
    };
    let drawn = resolve_top(&activate(&s, P0, data, i, vec![], pay).unwrap());
    assert_eq!(drawn.player(P0).hand.len(), 2);
    assert_eq!(plus(&drawn, bear), 0);
    // A spell by anyone grows it (the Phasers' own mode: stun the Angel).
    let s = resolve_all(&try_mode(&s, &SET_PHASERS_TO, vec![obj(angel)], 0).unwrap());
    assert_eq!(plus(&s, data), 2);
}

/// Lieutenant Commander Data: an opponent's noncreature spell counts too,
/// a creature spell doesn't.
#[test]
fn lieutenant_commander_data_counts_opponents_noncreature_spells() {
    let position = |card: &OracleId, targets: Vec<Target>, tap: &[OracleId]| {
        opponent_spell_on_stack(
            card,
            targets,
            tap,
            &[],
            Scenario::new().battlefield(P0, &[LIEUTENANT_COMMANDER_DATA]),
        )
    };
    let s = position(&LIGHTNING_BOLT, vec![Target::Player(P0)], &[MOUNTAIN]);
    let data = s
        .find_on_battlefield(P0, &LIEUTENANT_COMMANDER_DATA)
        .unwrap();
    assert_eq!(s.stack.len(), 2, "Data's trigger is above the bolt");
    let s = resolve_top(&s);
    assert_eq!(plus(&s, data), 1);
    let s = position(&GRIZZLY_BEARS, vec![], &[FOREST, FOREST]);
    assert_eq!(s.stack.len(), 1, "a creature spell");
}

/// Lt. Cmdr. Geordi La Forge: "If you would put one or more charge counters
/// on an artifact you control, put twice that many charge counters on that
/// artifact instead."
#[test]
fn geordi_doubles_charge_counters_on_your_artifacts() {
    let station = |s: &GameState, ship: ObjectId, creature: ObjectId| {
        let i = s
            .abilities_of(ship)
            .iter()
            .position(|a| *a == Ability::station())
            .unwrap();
        let payment = Payment {
            additional: vec![AdditionalCost::Tap(vec![creature])],
            ..Payment::from_pool()
        };
        resolve_top(&activate(s, P0, ship, i, vec![], payment).unwrap())
    };
    let with = Scenario::new()
        .battlefield(
            P0,
            &[
                LT_CMDR_GEORDI_LA_FORGE,
                SUUROK_CLASS_SCIENCE_VESSEL,
                BEAR_CUB,
            ],
        )
        .build();
    let ship = with
        .find_on_battlefield(P0, &SUUROK_CLASS_SCIENCE_VESSEL)
        .unwrap();
    let bear = with.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = station(&with, ship, bear);
    assert_eq!(s.object(ship).unwrap().counter(&charge()), 4, "2 doubled");
    let without = Scenario::new()
        .battlefield(P0, &[SUUROK_CLASS_SCIENCE_VESSEL, BEAR_CUB])
        .build();
    let ship = without
        .find_on_battlefield(P0, &SUUROK_CLASS_SCIENCE_VESSEL)
        .unwrap();
    let bear = without.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = station(&without, ship, bear);
    assert_eq!(s.object(ship).unwrap().counter(&charge()), 2);
    // Only charge counters: a +1/+1 counter on a creature isn't doubled.
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .hand(P0, &[SHIELDS_UP])
        .battlefield(P0, &[LT_CMDR_GEORDI_LA_FORGE, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHIELDS_UP,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(plus(&s, bear), 1);
}

/// Make It So: "Choose one — Untap target permanent you control. Target
/// player draws two cards; or create a 1/1 red Officer creature token and
/// draw two cards."
#[test]
fn make_it_so_untaps_and_draws_or_makes_an_officer() {
    let s = blue(Scenario::new(), 4)
        .hand(P0, &[MAKE_IT_SO])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_mode(&s, &MAKE_IT_SO, vec![obj(angel), Target::Player(P1)], 0).is_err(),
        "a permanent you control"
    );
    let a =
        resolve_top(&try_mode(&s, &MAKE_IT_SO, vec![obj(bear), Target::Player(P1)], 0).unwrap());
    assert!(!a.object(bear).unwrap().tapped);
    assert_eq!(a.player(P1).hand.len(), 2, "target player draws two");
    assert_eq!(a.player(P0).hand.len(), 0);
    let b = resolve_top(&try_mode(&s, &MAKE_IT_SO, vec![], 1).unwrap());
    assert_eq!(b.player(P0).hand.len(), 2);
    let officers = b
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == "Officer Token")
        .count();
    assert_eq!(officers, 1);
}

/// Mr. Spock, Science Officer: "If you would draw a card, draw two cards
/// instead."
#[test]
fn mr_spock_doubles_your_draws_only() {
    let s = blue(Scenario::new(), 3)
        .hand(P0, &[CONSIDER_THE_PRIME_DIRECTIVE])
        .battlefield(P0, &[MR_SPOCK_SCIENCE_OFFICER])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let s = resolve_all(
        &try_mode(&s, &CONSIDER_THE_PRIME_DIRECTIVE, vec![Target::Unchosen], 1)
            .or_else(|_| try_mode(&s, &CONSIDER_THE_PRIME_DIRECTIVE, vec![], 1))
            .unwrap(),
    );
    assert_eq!(s.player(P0).hand.len(), 2, "one draw became two");
    // The opponent's draw step is unaffected.
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::Upkeep)
        .battlefield(P0, &[MR_SPOCK_SCIENCE_OFFICER])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Nyota Uhura, Communications: "As Nyota Uhura enters, choose a number
/// between 0 and 10. Whenever an opponent casts a spell with mana value
/// equal to the chosen number, you draw a card."
#[test]
fn uhura_draws_when_an_opponent_casts_the_chosen_mana_value() {
    let setup = |chosen: usize| {
        let s = blue(Scenario::new(), 3)
            .hand(P0, &[NYOTA_UHURA_COMMUNICATIONS])
            .battlefield(P1, &[FOREST, FOREST, MOUNTAIN, MOUNTAIN])
            .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &NYOTA_UHURA_COMMUNICATIONS,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_all(&option(&s, P0, chosen));
        advance_until(&s, |s| {
            s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
        })
    };
    // (chosen number, card P1 casts, whether Uhura triggers)
    for (chosen, card, triggers) in [
        (2, GRIZZLY_BEARS, true),
        (3, GRIZZLY_BEARS, false),
        (4, HILL_GIANT, true),
        (2, HILL_GIANT, false),
    ] {
        let s = setup(chosen);
        let lands: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.controller == P1 && o.card.name != "Nyota Uhura, Communications")
            .map(|o| o.id)
            .collect();
        let hand = s.player(P0).hand.len();
        let s = cast(&s, P1, &card, vec![], Payment::tap(&lands));
        if triggers {
            assert_eq!(s.stack.len(), 2, "chosen {chosen}: Uhura's trigger");
            let s = resolve_top(&s);
            assert_eq!(s.player(P0).hand.len(), hand + 1, "chosen {chosen}");
        } else {
            assert_eq!(s.stack.len(), 1, "chosen {chosen}");
        }
    }
}

/// Romulan Bird-of-Prey: "Cloaking Device — As long as this Spacecraft isn't
/// a creature, it has hexproof. Whenever you cast a noncreature spell, if
/// this Spacecraft isn't a creature, put two charge counters on it. Station.
/// 8+ | Flying"
#[test]
fn romulan_bird_of_prey_cloaks_and_charges_while_not_a_creature() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .hand(P0, &[SET_PHASERS_TO])
        .battlefield(P0, &[ROMULAN_BIRD_OF_PREY])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let ship = s.find_on_battlefield(P0, &ROMULAN_BIRD_OF_PREY).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(!s.is_creature(ship));
    assert!(s.has_keyword(ship, Keyword::Hexproof));
    let s1 = resolve_all(&try_mode(&s, &SET_PHASERS_TO, vec![obj(angel)], 0).unwrap());
    assert_eq!(s1.object(ship).unwrap().counter(&charge()), 2);
    // At 8 charge counters it is a creature: no hexproof, no more counters.
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .hand(P0, &[SET_PHASERS_TO])
        .battlefield(P0, &[ROMULAN_BIRD_OF_PREY])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P0, &ROMULAN_BIRD_OF_PREY, charge(), 8)
        .build();
    let ship = s.find_on_battlefield(P0, &ROMULAN_BIRD_OF_PREY).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.is_creature(ship));
    assert!(!s.has_keyword(ship, Keyword::Hexproof));
    assert!(s.has_keyword(ship, Keyword::Flying));
    let s = try_mode(&s, &SET_PHASERS_TO, vec![obj(angel)], 0).unwrap();
    assert_eq!(s.stack.len(), 1, "no trigger while a creature");
}

/// Rules of Acquisition: "Choose one — Follow the 3rd Rule: gain control of
/// target nonland permanent an opponent controls. That opponent draws three
/// cards. Follow the 98th Rule: target opponent gains control of target
/// nonland permanent you control. If they do, you draw three cards."
#[test]
fn rules_of_acquisition_trades_permanents_for_cards() {
    let s = blue(Scenario::new(), 5)
        .hand(P0, &[RULES_OF_ACQUISITION])
        .battlefield(P0, &[BEAR_CUB, PLAINS])
        .battlefield(P1, &[SERRA_ANGEL, FOREST])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(try_mode(&s, &RULES_OF_ACQUISITION, vec![obj(forest)], 0).is_err());
    let a = resolve_top(&try_mode(&s, &RULES_OF_ACQUISITION, vec![obj(angel)], 0).unwrap());
    assert_eq!(a.object(angel).unwrap().controller, P0);
    assert_eq!(a.player(P1).hand.len(), 3, "that opponent draws three");
    assert_eq!(a.player(P0).hand.len(), 0);
    assert!(
        try_mode(
            &s,
            &RULES_OF_ACQUISITION,
            vec![Target::Player(P1), obj(plains)],
            1
        )
        .is_err()
    );
    let b = resolve_top(
        &try_mode(
            &s,
            &RULES_OF_ACQUISITION,
            vec![Target::Player(P1), obj(bear)],
            1,
        )
        .unwrap(),
    );
    assert_eq!(b.object(bear).unwrap().controller, P1);
    assert_eq!(b.player(P0).hand.len(), 3, "you draw three");
    assert_eq!(b.player(P1).hand.len(), 0);
}

/// Seven of Nine, Unassimilated: "At the beginning of your first main phase,
/// draw a card. Then discard a card unless you control five or more
/// differently named lands."
#[test]
fn seven_of_nine_discards_unless_five_land_names() {
    let at_main = |lands: &[OracleId]| {
        let s = Scenario::new()
            .turn(2)
            .step(Step::Upkeep)
            .battlefield(P0, &[SEVEN_OF_NINE_UNASSIMILATED])
            .battlefield(P0, lands)
            .hand(P0, &[BEAR_CUB, SAVANNAH_LIONS])
            .unknown_library(P0, 6)
            .unknown_library(P1, 6)
            .build();
        advance_until(&s, |s| {
            s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
        })
    };
    // Five names: just the draw.
    let s = resolve_top(&at_main(&[PLAINS, PLAINS, ISLAND, FOREST, MOUNTAIN, SWAMP]));
    assert!(s.pending.is_none());
    assert_eq!(
        s.player(P0).hand.len(),
        4,
        "two, the draw step and the trigger"
    );
    // Four names (the two Plains count once): draw, then discard.
    let s = resolve_top(&at_main(&[PLAINS, PLAINS, ISLAND, FOREST, MOUNTAIN]));
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let card = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![card]);
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Seven of Nine: "{6}{U}: Seven of Nine's base power and toughness become
/// 7/9. Activate only if you control seven or more differently named
/// lands."
#[test]
fn seven_of_nine_becomes_seven_nine_with_seven_land_names() {
    let position = |lands: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[SEVEN_OF_NINE_UNASSIMILATED])
            .battlefield(P0, lands)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 6)
            .build()
    };
    let six = position(&[PLAINS, ISLAND, FOREST, MOUNTAIN, SWAMP, COMMAND_TOWER]);
    let seven = six
        .find_on_battlefield(P0, &SEVEN_OF_NINE_UNASSIMILATED)
        .unwrap();
    let i = ability_index(&six, seven, "7/9");
    assert!(activate(&six, P0, seven, i, vec![], Payment::from_pool()).is_err());
    let s = position(&[
        PLAINS,
        ISLAND,
        FOREST,
        MOUNTAIN,
        SWAMP,
        COMMAND_TOWER,
        RELIQUARY_TOWER,
    ]);
    let seven = s
        .find_on_battlefield(P0, &SEVEN_OF_NINE_UNASSIMILATED)
        .unwrap();
    assert_eq!((s.power(seven), s.toughness(seven)), (Some(0), Some(4)));
    let s = resolve_top(&activate(&s, P0, seven, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(seven), s.toughness(seven)), (Some(7), Some(9)));
}

/// Starfleet Spanner Jockey: "Defender. As long as you've cast a noncreature
/// spell this turn, this creature can attack as though it didn't have
/// defender."
#[test]
fn spanner_jockey_attacks_after_a_noncreature_spell() {
    let position = || {
        Scenario::new()
            .mana(P0, ManaType::White, 1)
            .hand(P0, &[SET_PHASERS_TO])
            .battlefield(P0, &[STARFLEET_SPANNER_JOCKEY])
            .battlefield(P1, &[SERRA_ANGEL])
            .build()
    };
    let to_attackers = |s: &GameState| {
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let s = position();
    let jockey = s
        .find_on_battlefield(P0, &STARFLEET_SPANNER_JOCKEY)
        .unwrap();
    let s = to_attackers(&s);
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: jockey,
                    target: AttackTarget::Player(P1)
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "defender"
    );
    let s = position();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_all(&try_mode(&s, &SET_PHASERS_TO, vec![obj(angel)], 0).unwrap());
    let s = to_attackers(&s);
    let s = attack(&s, P0, &[jockey], P1);
    assert!(s.object(jockey).unwrap().tapped);
}

/// Subcommander T'Pol: "Flash. When Subcommander T'Pol enters, choose one —
/// Counter target activated or triggered ability; or tap up to one target
/// artifact or creature and put a stun counter on it."
#[test]
fn tpol_counters_an_ability_or_stuns() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[PRODIGAL_PYROMANCER])
        .hand(P0, &[SUBCOMMANDER_TPOL])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let pyromancer = s.find_on_battlefield(P1, &PRODIGAL_PYROMANCER).unwrap();
    let ping = ability_index(&s, pyromancer, "damage");
    let s = activate(
        &s,
        P1,
        pyromancer,
        ping,
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    let ability = s.stack[0].ability_id.unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUBCOMMANDER_TPOL,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ability)]));
    assert!(s.stack.is_empty(), "the ping was countered");
    assert_eq!(s.player(P0).life, 20);

    let s = blue(Scenario::new(), 3)
        .hand(P0, &[SUBCOMMANDER_TPOL])
        .battlefield(P1, &[SERRA_ANGEL, ENTERPRISE_NX_01])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let ship = s.find_on_battlefield(P1, &ENTERPRISE_NX_01).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUBCOMMANDER_TPOL,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    assert!(
        !refused_targets(&s, ship),
        "an artifact that isn't a creature is legal"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    let o = s.object(angel).unwrap();
    assert!(o.tapped);
    assert_eq!(o.counter(&stun()), 1);
}

/// Suurok-Class Science Vessel: "When this Spacecraft enters, draw a card.
/// Station. 5+ | Flying"
#[test]
fn suurok_class_science_vessel_draws_and_flies_at_five() {
    let s = blue(Scenario::new(), 3)
        .hand(P0, &[SUUROK_CLASS_SCIENCE_VESSEL])
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .unknown_library(P0, 3)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &SUUROK_CLASS_SCIENCE_VESSEL,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
    let ship = s
        .find_on_battlefield(P0, &SUUROK_CLASS_SCIENCE_VESSEL)
        .unwrap();
    let station = |s: &GameState, creature: ObjectId| {
        let i = s
            .abilities_of(ship)
            .iter()
            .position(|a| *a == Ability::station())
            .unwrap();
        let payment = Payment {
            additional: vec![AdditionalCost::Tap(vec![creature])],
            ..Payment::from_pool()
        };
        resolve_top(&activate(s, P0, ship, i, vec![], payment).unwrap())
    };
    let s = station(&s, bear);
    assert!(!s.is_creature(ship), "2 charge counters");
    let s = station(&s, angel);
    assert!(s.is_creature(ship));
    assert!(s.has_keyword(ship, Keyword::Flying));
    assert_eq!((s.power(ship), s.toughness(ship)), (Some(3), Some(2)));
}

/// Suus Mahna Practitioner: "Strange new worlds — {4}{U}, {T}: Tap target
/// creature. This ability costs {X} less to activate, where X is the number
/// of differently named lands you control."
#[test]
fn suus_mahna_practitioner_ability_costs_less_per_land_name() {
    let position = |mana: u32| {
        Scenario::new()
            .battlefield(
                P0,
                &[SUUS_MAHNA_PRACTITIONER, PLAINS, PLAINS, ISLAND, FOREST],
            )
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, mana - 1)
            .build()
    };
    // Three names: {1}{U}.
    let s = position(1);
    let me = s.find_on_battlefield(P0, &SUUS_MAHNA_PRACTITIONER).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, me, "Tap target creature");
    assert!(activate(&s, P0, me, i, vec![obj(angel)], Payment::from_pool()).is_err());
    let s = position(2);
    let s = resolve_top(&activate(&s, P0, me, i, vec![obj(angel)], Payment::from_pool()).unwrap());
    assert!(s.object(angel).unwrap().tapped);
    assert!(s.object(me).unwrap().tapped, "{{T}} is part of the cost");
}

/// Test of Priorities: "Choose one — Power to Engines: surveil 2, then draw
/// a card. Power to Life Support: exile target creature you control. Return
/// that card to the battlefield under its owner's control at the beginning
/// of the next end step."
#[test]
fn test_of_priorities_surveils_or_flickers() {
    let s = blue(Scenario::new(), 2)
        .hand(P0, &[TEST_OF_PRIORITIES])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[PLAINS, FOREST, ISLAND])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let a = resolve_top(&try_mode(&s, &TEST_OF_PRIORITIES, vec![], 0).unwrap());
    assert!(matches!(a.pending, Some(Decision::EffectChoice { .. })));
    let a = keep_all(&a);
    assert_eq!(a.player(P0).hand.len(), 1, "then draw a card");
    let b = resolve_top(&try_mode(&s, &TEST_OF_PRIORITIES, vec![obj(bear)], 1).unwrap());
    assert!(b.find_on_battlefield(P0, &BEAR_CUB).is_none(), "exiled");
    let b = advance_until(&b, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let b = resolve_top(&b);
    assert!(b.find_on_battlefield(P0, &BEAR_CUB).is_some(), "returned");
}

/// Those Old Scientists: "I — Draw two cards, then discard two cards. II —
/// Return up to one target artifact, instant, or sorcery card from your
/// graveyard to your hand. III — Choose up to two target cards in
/// graveyards. The owners of those cards shuffle them into their libraries."
#[test]
fn those_old_scientists_chapters() {
    // I
    let s = blue(Scenario::new(), 3)
        .hand(P0, &[THOSE_OLD_SCIENTISTS])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &THOSE_OLD_SCIENTISTS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 2);
    // II
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[THOSE_OLD_SCIENTISTS])
        .graveyard(P0, &[SET_PHASERS_TO, BEAR_CUB])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let phasers = s.find_in_graveyard(P0, &SET_PHASERS_TO).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.pending.is_some()
    });
    assert!(
        refused_targets(&s, bear),
        "not an artifact, instant or sorcery"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(phasers)]));
    assert!(s.find_in_hand(P0, &SET_PHASERS_TO).is_some());
    // III
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[THOSE_OLD_SCIENTISTS])
        .counters(P0, &THOSE_OLD_SCIENTISTS, CounterKind::lore(), 1)
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.pending.is_some()
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear), obj(angel)]));
    // The Saga itself is sacrificed after III: it's all P0's graveyard holds.
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P0).library.len(), 6, "6, the draw, the Bear");
    assert_eq!(s.player(P1).library.len(), 7, "6 and the Angel");
}

/// V'Ger, the Intruder: "Flying. Whenever V'Ger enters or attacks, choose
/// one — Look at target opponent's hand, then draw a card; or creatures your
/// opponents control get -1/-0 until your next turn."
#[test]
fn vger_looks_at_a_hand_or_shrinks_opposing_creatures() {
    let s = blue(Scenario::new(), 7)
        .hand(P0, &[VGER_THE_INTRUDER])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P1, &[PLAINS])
        .unknown_library(P0, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VGER_THE_INTRUDER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let drawn = resolve_top(&choose_targets(
        &option(&s, P0, 0),
        P0,
        vec![Target::Player(P1)],
    ));
    assert_eq!(drawn.player(P0).hand.len(), 1);
    let shrunk = resolve_top(&option(&s, P0, 1));
    assert_eq!(shrunk.power(angel), Some(3));
    assert_eq!(shrunk.power(bear), Some(2), "only opponents' creatures");
}

/// V'Ger: the attack trigger too.
#[test]
fn vger_triggers_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VGER_THE_INTRUDER])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let vger = s.find_on_battlefield(P0, &VGER_THE_INTRUDER).unwrap();
    let s = attack(&s, P0, &[vger], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&option(&s, P0, 1));
    assert_eq!(s.power(angel), Some(3));
}

/// Vulcan Mind-Meld: "Target opponent looks at the top card of your library,
/// then exiles it face down. You look at the top two cards of their library,
/// then exile them face down. For each card exiled this way, the player who
/// exiled it may play it for as long as it remains exiled. Mana of any type
/// can be spent to cast spells this way."
#[test]
fn vulcan_mind_meld_exiles_cards_each_player_may_play() {
    let s = blue(Scenario::new(), 1)
        .hand(P0, &[VULCAN_MIND_MELD])
        .library(P0, &[FOREST, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .library(P1, &[MOUNTAIN, SWAMP, ISLAND, ISLAND, ISLAND, ISLAND])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VULCAN_MIND_MELD,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let forest = exiled(&s, &FOREST);
    let mountain = exiled(&s, &MOUNTAIN);
    let swamp = exiled(&s, &SWAMP);
    assert_eq!(s.player(P0).library.len(), 5);
    assert_eq!(s.player(P1).library.len(), 4);
    // Your own card was exiled by the opponent: you may not play it.
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // You play one of theirs (one land per turn).
    let played = act(&s, GameAction::play_land(P0, mountain).build());
    assert!(played.find_on_battlefield(P0, &MOUNTAIN).is_some());
    assert!(
        apply(
            &played,
            GameAction::play_land(P0, swamp).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // The opponent may play yours on their turn.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority == Some(P1)
    });
    let s = act(&s, GameAction::play_land(P1, forest).build());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

/// Wesley Crusher, Starfleet Cadet: "Flash. When Wesley Crusher enters,
/// choose two — counter target noncreature spell unless its controller pays
/// {2}; return target creature with mana value 2 or less to its owner's
/// hand; target creature can't be blocked this turn; target player draws
/// two cards, then discards two cards."
#[test]
fn wesley_crusher_chooses_two_modes() {
    let s = blue(Scenario::new(), 4)
        .hand(P0, &[WESLEY_CRUSHER_STARFLEET_CADET])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .unknown_library(P1, 6)
        .hand(P1, &[SWAMP, SWAMP, SWAMP])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WESLEY_CRUSHER_STARFLEET_CADET,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    // Bounce (mana value 2 or less) and "can't be blocked".
    let s1 = option(&option(&s, P0, 1), P0, 2);
    assert!(refused_targets(&s1, angel), "mana value 5");
    let s1 = resolve_top(&choose_targets(&s1, P0, vec![obj(lions), obj(bear)]));
    assert!(s1.find_in_hand(P1, &SAVANNAH_LIONS).is_some());
    // Draw two then discard two, for the opponent, and can't be blocked.
    let s2 = option(&option(&s, P0, 2), P0, 3);
    let s2 = choose_targets(&s2, P0, vec![obj(angel), Target::Player(P1)]);
    let s2 = resolve_top(&s2);
    // P1 drew two cards (hand of three plus two) and discards two.
    assert!(matches!(s2.pending, Some(Decision::EffectChoice { .. })));
    let hand = s2.player(P1).hand.clone();
    let s2 = choose(&s2, P1, hand[..2].to_vec());
    assert_eq!(s2.player(P1).hand.len(), 3);
}

/// Wesley Crusher: the counter mode.
#[test]
fn wesley_crusher_counters_a_noncreature_spell_unless_its_controller_pays() {
    let s = opponent_spell_on_stack(
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        &[MOUNTAIN],
        &[MOUNTAIN, MOUNTAIN],
        blue(Scenario::new(), 4).hand(P0, &[WESLEY_CRUSHER_STARFLEET_CADET]),
    );
    let bolt = s.stack.last().unwrap().source_object();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WESLEY_CRUSHER_STARFLEET_CADET,
        vec![],
        Payment::from_pool(),
    ));
    // Counter, plus "target player draws two, then discards two" (me).
    let s = option(&option(&s, P0, 0), P0, 3);
    let s = choose_targets(&s, P0, vec![obj(bolt), Target::Player(P0)]);
    let paid = {
        let s = resolve_top(&s);
        let spare: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.controller == P1 && !o.tapped)
            .map(|o| o.id)
            .collect();
        pay(&s, P1, Some(Payment::tap(&spare)))
    };
    assert_eq!(paid.stack.len(), 1, "the Bolt wasn't countered");
    let declined = pay(&resolve_top(&s), P1, None);
    assert!(declined.stack.is_empty(), "the Bolt was countered");
    assert_eq!(declined.player(P1).graveyard.len(), 1);
}

/// Zefram Cochrane, Warp Pioneer: "You may look at the top card of your
/// library any time. Once during each of your turns, you may cast an
/// artifact spell from the top of your library. Spacecraft you control enter
/// with two additional charge counters on them."
#[test]
fn zefram_cochrane_casts_artifacts_from_the_top_and_charges_spacecraft() {
    let s = blue(Scenario::new(), 6)
        .battlefield(P0, &[ZEFRAM_COCHRANE_WARP_PIONEER])
        .library(
            P0,
            &[SUUROK_CLASS_SCIENCE_VESSEL, ENTERPRISE_NX_01, BEAR_CUB],
        )
        .unknown_library(P1, 3)
        .build();
    let top = s.player(P0).library[0];
    let s = resolve_all(&cast_from(&s, P0, top, vec![], Payment::from_pool()).unwrap());
    let ship = s
        .find_on_battlefield(P0, &SUUROK_CLASS_SCIENCE_VESSEL)
        .unwrap();
    assert_eq!(s.object(ship).unwrap().counter(&charge()), 2);
    // Once each turn: the next top artifact can't be cast.
    let next = s.player(P0).library[0];
    assert!(cast_from(&s, P0, next, vec![], Payment::from_pool()).is_err());
    // Not an artifact: never.
    let s = blue(Scenario::new(), 3)
        .battlefield(P0, &[ZEFRAM_COCHRANE_WARP_PIONEER])
        .library(P0, &[SAVANNAH_LIONS])
        .build();
    let top = s.player(P0).library[0];
    assert!(cast_from(&s, P0, top, vec![], Payment::from_pool()).is_err());
}

/// Paying a beam me up cost from the pool, returning `returned`.
fn trk_beaming(returned: ObjectId) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::BeamMeUp),
        additional: vec![AdditionalCost::Return(returned)],
        ..Payment::from_pool()
    }
}

fn trk_exiled(s: &GameState, card: &OracleId) -> bool {
    s.exile
        .iter()
        .any(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
}

/// Energize returns a creature an opponent controls (not one of yours) to
/// its owner's hand, cast normally from hand for {1}{U}.
#[test]
fn energize_returns_an_opponents_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ENERGIZE])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s.find_in_hand(P0, &ENERGIZE).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(theirs)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &ENERGIZE).is_some());
}

/// Energize's beam me up {3}{U} (rule 702.196a): cast from the graveyard,
/// returning a creature you control; it's exiled as it resolves.
#[test]
fn energize_beams_up_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[ENERGIZE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let card = s.find_in_graveyard(P0, &ENERGIZE).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(queries::can_cast(&s, card, false, None));
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(theirs)],
        trk_beaming(mine),
    )
    .unwrap();
    assert!(s.player(P0).mana_pool.is_empty(), "{{3}}{{U}} paid");
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &ENERGIZE).is_none());
    assert!(trk_exiled(&s, &ENERGIZE));
}

/// Energize cast with beam me up and countered is exiled, not put into the
/// graveyard (rule 702.196a).
#[test]
fn energize_beamed_up_and_countered_is_exiled() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[ENERGIZE])
        .mana(P0, ManaType::Blue, 4)
        .hand(P1, &[CANCEL])
        .mana(P1, ManaType::Blue, 3)
        .build();
    let card = s.find_in_graveyard(P0, &ENERGIZE).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(theirs)],
        trk_beaming(mine),
    )
    .unwrap();
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let cancel = s.find_in_hand(P1, &CANCEL).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P1,
            cancel,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &ENERGIZE).is_none());
    assert!(trk_exiled(&s, &ENERGIZE));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Marooned: "you may pay {3}. If you do, tap enchanted permanent".
#[test]
fn marooned_may_pay_to_tap_the_enchanted_permanent() {
    for pay_it in [true, false] {
        let s = Scenario::new()
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[MAROONED])
            .mana(P0, ManaType::Blue, 4)
            .build();
        let card = s.find_in_hand(P0, &MAROONED).unwrap();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let s = resolve_top(
            &cast_from(
                &s,
                P0,
                card,
                vec![Target::Object(giant)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        let s = resolve_top(&s);
        let s = if pay_it {
            pay(&s, P0, Some(Payment::from_pool()))
        } else {
            pay(&s, P0, None)
        };
        assert_eq!(s.object(giant).unwrap().tapped, pay_it);
    }
}

/// Marooned: the enchanted permanent doesn't untap during its controller's
/// untap step.
#[test]
fn marooned_keeps_the_permanent_tapped() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[HILL_GIANT])
        .attached(P0, &MAROONED, P1, &HILL_GIANT)
        .library(P1, &[FOREST; 3])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(giant).unwrap().tapped);
}

/// Marooned: the enchanted creature can't be beamed up (rule 702.196b):
/// it can't be returned to pay a beam me up cost; another creature can.
#[test]
fn marooned_creature_cant_be_beamed_up() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P1, &MAROONED, P0, &HILL_GIANT)
        .graveyard(P0, &[ENERGIZE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let card = s.find_in_graveyard(P0, &ENERGIZE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(cast_from(&s, P0, card, vec![Target::Object(cub)], trk_beaming(giant)).is_err());
    let info = queries::cast_info(&s, card, false).unwrap();
    let option = info
        .keyword_costs
        .iter()
        .find(|k| k.alternative == AlternativeCost::BeamMeUp)
        .unwrap();
    assert_eq!(option.costs[0].candidates, vec![bears]);
    assert!(cast_from(&s, P0, card, vec![Target::Object(cub)], trk_beaming(bears)).is_ok());
}

/// Scotty, during your main phase: an instant or sorcery card in your
/// graveyard has beam me up equal to its mana cost; Scotty can't be returned
/// for it, another creature can.
#[test]
fn scotty_grants_beam_me_up_but_cant_be_beamed_up_for_it() {
    let s = Scenario::new()
        .battlefield(P0, &[SCOTTY_MIRACLE_WORKER, GRIZZLY_BEARS])
        .graveyard(P0, &[DIVINATION])
        .library(P0, &[FOREST; 3])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = s.find_in_graveyard(P0, &DIVINATION).unwrap();
    let scotty = s.find_on_battlefield(P0, &SCOTTY_MIRACLE_WORKER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&s, P0, card, vec![], trk_beaming(scotty)).is_err());
    let s = cast_from(&s, P0, card, vec![], trk_beaming(bears)).unwrap();
    assert!(
        s.player(P0).mana_pool.is_empty(),
        "{{2}}{{U}}, its mana cost"
    );
    let s = resolve_top(&s);
    assert!(trk_exiled(&s, &DIVINATION));
}

/// Scotty can be returned to pay a card's own printed beam me up cost.
#[test]
fn scotty_can_be_beamed_up_for_a_printed_beam_me_up() {
    let s = Scenario::new()
        .battlefield(P0, &[SCOTTY_MIRACLE_WORKER])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[ENERGIZE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let card = s.find_in_graveyard(P0, &ENERGIZE).unwrap();
    let scotty = s.find_on_battlefield(P0, &SCOTTY_MIRACLE_WORKER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(giant)],
        trk_beaming(scotty),
    )
    .unwrap();
    assert!(s.find_in_hand(P0, &SCOTTY_MIRACLE_WORKER).is_some());
}

/// Scotty's grant is only during your main phase, and only instants and
/// sorceries can be cast with it.
#[test]
fn scotty_grant_only_in_your_main_phase_and_only_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SCOTTY_MIRACLE_WORKER, GRIZZLY_BEARS])
        .graveyard(P0, &[DIVINATION, HILL_GIANT])
        .mana(P0, ManaType::Blue, 4)
        .step(Step::BeginningOfCombat)
        .build();
    let card = s.find_in_graveyard(P0, &DIVINATION).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&s, P0, card, vec![], trk_beaming(bears)).is_err());
    let main = Scenario::new()
        .battlefield(P0, &[SCOTTY_MIRACLE_WORKER, GRIZZLY_BEARS])
        .graveyard(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let giant = main.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let bears = main.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&main, P0, giant, vec![], trk_beaming(bears)).is_err());
}

/// Moves a TRK blue test position to the next declare-attackers decision.
fn trk_blue_to_attacks(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// H.M.S. Bounty at 8+ flies, and its combat damage draws a card and, with
/// a Whale, gives an extra turn.
#[test]
fn hms_bounty_draws_and_takes_an_extra_turn_with_a_whale() {
    let s = Scenario::new()
        .battlefield(P0, &[H_M_S_BOUNTY_UNLIKELY_TIMESHIP, COLOSSAL_WHALE])
        .counters(P0, &H_M_S_BOUNTY_UNLIKELY_TIMESHIP, charge(), 8)
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .build();
    let bounty = s
        .find_on_battlefield(P0, &H_M_S_BOUNTY_UNLIKELY_TIMESHIP)
        .unwrap();
    assert!(s.has_keyword(bounty, Keyword::Flying));
    let s = attack(&trk_blue_to_attacks(&s), P0, &[bounty], P1);
    let s = advance_until(&s, |s| s.stack.len() == 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "drew a card");
    assert_eq!(s.turn.extra_turns.len(), 1, "an extra turn");
}

/// Dominion Saboteur enters as a nonlegendary copy of a legendary creature
/// with that creature's counters (rule 707.9e); declining, it's itself.
#[test]
fn dominion_saboteur_copies_with_counters_and_isnt_legendary() {
    let s = Scenario::new()
        .hand(P0, &[DOMINION_SABOTEUR, DOMINION_SABOTEUR])
        .battlefield(P1, &[SEVEN_OF_NINE])
        .counters(P1, &SEVEN_OF_NINE, CounterKind::PlusOnePlusOne, 3)
        .mana(P0, ManaType::Blue, 10)
        .build();
    let seven = s.find_on_battlefield(P1, &SEVEN_OF_NINE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOMINION_SABOTEUR,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![seven]);
    let copy = s.find_on_battlefield(P0, &SEVEN_OF_NINE).expect("the copy");
    let c = s.characteristics(copy).unwrap();
    assert!(!c.is_legendary(), "isn't legendary");
    assert_eq!(
        s.object(copy)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        3
    );
    assert_eq!(s.power(copy), Some(5));
    // Declining the copy: a plain 3/3 with no counters.
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOMINION_SABOTEUR,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    let saboteur = s.find_on_battlefield(P0, &DOMINION_SABOTEUR).unwrap();
    assert_eq!(s.power(saboteur), Some(3));
}

/// Without a Whale, H.M.S. Bounty only draws.
#[test]
fn hms_bounty_without_a_whale_only_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[H_M_S_BOUNTY_UNLIKELY_TIMESHIP])
        .counters(P0, &H_M_S_BOUNTY_UNLIKELY_TIMESHIP, charge(), 8)
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let bounty = s
        .find_on_battlefield(P0, &H_M_S_BOUNTY_UNLIKELY_TIMESHIP)
        .unwrap();
    let s = attack(&trk_blue_to_attacks(&s), P0, &[bounty], P1);
    let s = advance_until(&s, |s| s.stack.len() == 1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.turn.extra_turns.is_empty());
}

/// Casts Boros Charm choosing its "permanents you control gain
/// indestructible" mode: a dilemma faced (rule 700.17), with no target.
fn face_a_dilemma(s: &GameState) -> GameState {
    let charm = s.find_in_hand(P0, &BOROS_CHARM).unwrap();
    act(
        s,
        GameAction::cast(P0, charm)
            .mode(1)
            .payment(Payment::from_pool())
            .build(),
    )
}

/// Melkotian Adjudicator flies and gets a +1/+1 counter whenever you face
/// a dilemma.
#[test]
fn melkotian_adjudicator_grows_on_a_dilemma() {
    let s = Scenario::new()
        .battlefield(P0, &[MELKOTIAN_ADJUDICATOR])
        .hand(P0, &[BOROS_CHARM])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let adjudicator = s.find_on_battlefield(P0, &MELKOTIAN_ADJUDICATOR).unwrap();
    assert!(s.has_keyword(adjudicator, Keyword::Flying));
    assert!(s.has_keyword(adjudicator, Keyword::Vigilance));
    let s = resolve_top(&face_a_dilemma(&s));
    assert_eq!(s.power(adjudicator), Some(3));
}

/// Jett Reno grows on a dilemma; becoming tapped with power 4 or more, she
/// draws instead of surveilling.
#[test]
fn jett_reno_draws_when_tapped_at_power_four() {
    let s = Scenario::new()
        .battlefield(P0, &[JETT_RENO_PROBLEM_SOLVER])
        .counters(
            P0,
            &JETT_RENO_PROBLEM_SOLVER,
            CounterKind::PlusOnePlusOne,
            2,
        )
        .hand(P0, &[BOROS_CHARM])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .build();
    let jett = s
        .find_on_battlefield(P0, &JETT_RENO_PROBLEM_SOLVER)
        .unwrap();
    let s = resolve_top(&face_a_dilemma(&s));
    assert_eq!(s.power(jett), Some(4));
    let s = resolve_top(&s);
    let s = attack(&trk_blue_to_attacks(&s), P0, &[jett], P1);
    assert_eq!(s.stack.len(), 1, "the becomes-tapped trigger");
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "drew instead");
}

/// The Caretaker: at an end step after you faced a dilemma, the target
/// opponent exiles until a nonland card, which you may cast free.
#[test]
fn the_caretaker_casts_an_opponents_card_after_a_dilemma() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_CARETAKER])
        .hand(P0, &[BOROS_CHARM])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .library(P0, &[ISLAND; 3])
        .library(P1, &[FOREST, LIGHTNING_BOLT, FOREST])
        .build();
    let caretaker = s.find_on_battlefield(P0, &THE_CARETAKER).unwrap();
    assert!(s.has_keyword(caretaker, Keyword::Vigilance));
    let s = resolve_top(&face_a_dilemma(&s));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let bolt = s
        .exile
        .iter()
        .copied()
        .find(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.oracle_id == Some(LIGHTNING_BOLT))
        })
        .expect("exiled the Bolt");
    let s = cast_from(
        &s,
        P0,
        bolt,
        vec![Target::Player(P1)],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// Once you've begun an extra turn this game, H.M.S. Bounty gives no more
/// (rule 500.7): attacking in the extra turn it gave only draws.
#[test]
fn hms_bounty_gives_no_extra_turn_once_one_has_begun() {
    let s = Scenario::new()
        .battlefield(P0, &[H_M_S_BOUNTY_UNLIKELY_TIMESHIP, COLOSSAL_WHALE])
        .counters(P0, &H_M_S_BOUNTY_UNLIKELY_TIMESHIP, charge(), 8)
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
        .build();
    let bounty = s
        .find_on_battlefield(P0, &H_M_S_BOUNTY_UNLIKELY_TIMESHIP)
        .unwrap();
    let s = attack(&trk_blue_to_attacks(&s), P0, &[bounty], P1);
    let s = advance_until(&s, |s| s.stack.len() == 1);
    let s = resolve_top(&s);
    assert_eq!(s.turn.extra_turns.len(), 1);
    // The extra turn: attack again.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert_eq!(s.turn.active_player, P0, "the extra turn");
    let s = attack(&s, P0, &[bounty], P1);
    let s = advance_until(&s, |s| s.stack.len() == 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 14);
    assert!(s.turn.extra_turns.is_empty(), "no second extra turn");
}

/// Open Communications: "Draw a card. Beam me up {2}{U}"
#[test]
fn open_communications_draws_from_hand_or_by_beaming_up() {
    let position = |graveyard: bool| {
        let s = blue(Scenario::new(), 3)
            .battlefield(P0, &[BEAR_CUB])
            .unknown_library(P0, 4);
        let s = if graveyard {
            s.graveyard(P0, &[OPEN_COMMUNICATIONS])
        } else {
            s.hand(P0, &[OPEN_COMMUNICATIONS])
        };
        s.build()
    };
    let s = resolve_top(&cast(
        &position(false),
        P0,
        &OPEN_COMMUNICATIONS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
    // Beam me up: the cast needs a creature to return.
    let s = position(true);
    let card = s.find_in_graveyard(P0, &OPEN_COMMUNICATIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let beam = Payment {
        alternative: Some(AlternativeCost::BeamMeUp),
        additional: vec![AdditionalCost::Return(bear)],
        ..Payment::from_pool()
    };
    let cast = cast_from(&s, P0, card, vec![], beam).unwrap();
    assert!(cast.player(P0).mana_pool.is_empty(), "{{2}}{{U}} paid");
    assert!(cast.find_in_hand(P0, &BEAR_CUB).is_some(), "returned");
    let s = resolve_top(&cast);
    assert_eq!(s.player(P0).hand.len(), 2, "the Bear and the drawn card");
    assert!(s.find_in_graveyard(P0, &OPEN_COMMUNICATIONS).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&OPEN_COMMUNICATIONS))
    );
}

/// V'Ger: the -1/-0 lasts through the opponent's turn, doesn't reach a
/// creature that enters afterwards (611.2c), and ends as your next turn
/// begins.
#[test]
fn vger_shrink_lasts_until_your_next_turn_and_skips_later_creatures() {
    let s = blue(Scenario::new(), 7)
        .hand(P0, &[VGER_THE_INTRUDER])
        .battlefield(P1, &[SERRA_ANGEL, PLAINS])
        .hand(P1, &[SAVANNAH_LIONS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VGER_THE_INTRUDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&option(&s, P0, 1));
    assert_eq!(s.power(angel), Some(3));
    // The opponent's turn: still shrunk.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain && s.priority == Some(P1)
    });
    assert_eq!(s.power(angel), Some(3), "through the opponent's turn");
    // A creature that enters now isn't affected.
    let s = resolve_top(&cast(
        &s,
        P1,
        &SAVANNAH_LIONS,
        vec![],
        Payment::tap(&[plains]),
    ));
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert_eq!(s.power(lions), Some(2), "entered after it resolved");
    // Your next turn begins: over.
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert_eq!(s.power(angel), Some(4));
}

/// Vulcan Mind-Meld: face down and visible only to the player who may play
/// each card; a nonland card is cast with mana of any type.
#[test]
fn vulcan_mind_meld_cards_are_face_down_visible_to_the_player_who_may_play_them() {
    let s = blue(Scenario::new(), 1)
        .mana(P0, ManaType::Red, 2)
        .hand(P0, &[VULCAN_MIND_MELD])
        .library(P0, &[SAVANNAH_LIONS, PLAINS, PLAINS])
        .library(P1, &[GRIZZLY_BEARS, FOREST, ISLAND, ISLAND])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VULCAN_MIND_MELD,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let lions = exiled(&s, &SAVANNAH_LIONS);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let forest = exiled(&s, &FOREST);
    for id in [lions, bears, forest] {
        assert!(s.object(id).unwrap().face_down, "exiled face down");
    }
    // The opponent sees your card, you don't; you see their two, they don't.
    assert!(s.visible_to(lions, P1));
    assert!(!s.visible_to(lions, P0));
    for id in [bears, forest] {
        assert!(s.visible_to(id, P0));
        assert!(!s.visible_to(id, P1));
    }
    // Mana of any type: {1}{G} paid with the two red mana left in the pool.
    let c = cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap();
    let c = resolve_top(&c);
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // The opponent casts yours ({W}) from a Mountain on their turn.
    let t = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority == Some(P1)
    });
    let mountain = t.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let t = cast_from(&t, P1, lions, vec![], Payment::tap(&[mountain])).unwrap();
    let t = resolve_top(&t);
    assert!(t.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

/// Data, New Life: each card drawn is a separate trigger: two cards, two
/// counters.
#[test]
fn data_grows_for_each_card_drawn() {
    let s = blue(Scenario::new(), 6)
        .hand(P0, &[DEEP_SPACE_SCAN])
        .battlefield(P0, &[DATA_NEW_LIFE, ISLAND, PLAINS])
        .unknown_library(P0, 6)
        .build();
    let data = s.find_on_battlefield(P0, &DATA_NEW_LIFE).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &DEEP_SPACE_SCAN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2, "drew two");
    assert_eq!(plus(&s, data), 2);
}

/// Anthropological Mission (ruling, 608.2h): if it left the battlefield
/// before its trigger resolves, the quest counters it last had decide
/// whether you discard. (Casting the removal spell triggers it a second
/// time; that trigger resolves first, while it is still there.)
#[test]
fn anthropological_mission_uses_its_last_known_counters_when_it_has_left() {
    // Starting with 2 counters it reaches 3 before leaving: no discard at
    // all; starting with 1 it reaches 2: both triggers make you discard.
    for (counters, prompts) in [(2, 0), (1, 2)] {
        let s = Scenario::new()
            .mana(P0, ManaType::White, 2)
            .hand(P0, &[SET_PHASERS_TO, SAVANNAH_LIONS, DISENCHANT])
            .battlefield(P0, &[ANTHROPOLOGICAL_MISSION, PLAINS, PLAINS])
            .battlefield(P1, &[SERRA_ANGEL])
            .counters(P0, &ANTHROPOLOGICAL_MISSION, quest(), counters)
            .unknown_library(P0, 5)
            .build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let mission = s.find_on_battlefield(P0, &ANTHROPOLOGICAL_MISSION).unwrap();
        let plains: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.card.oracle_id.as_ref() == Some(&PLAINS))
            .map(|o| o.id)
            .collect();
        let c = try_mode(&s, &SET_PHASERS_TO, vec![obj(angel)], 0).unwrap();
        assert_eq!(c.stack.len(), 2, "the spell and the Mission's trigger");
        let mut c = cast(
            &c,
            P0,
            &DISENCHANT,
            vec![obj(mission)],
            Payment::tap(&plains),
        );
        assert_eq!(c.stack.len(), 4, "its trigger fires for Disenchant too");
        let mut asked = 0;
        while c.stack.len() > 1 || c.pending.is_some() {
            if matches!(c.pending, Some(Decision::EffectChoice { .. })) {
                asked += 1;
                let card = c.player(P0).hand[0];
                c = choose(&c, P0, vec![card]);
            } else {
                c = resolve_top(&c);
            }
        }
        assert!(
            c.find_on_battlefield(P0, &ANTHROPOLOGICAL_MISSION)
                .is_none()
        );
        assert_eq!(asked, prompts, "{counters} counters to start");
    }
}

/// Jett Reno (ruling): with power below 4 she surveils and draws nothing.
#[test]
fn jett_reno_surveils_below_power_four() {
    let s = Scenario::new()
        .battlefield(P0, &[JETT_RENO_PROBLEM_SOLVER])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .build();
    let jett = s
        .find_on_battlefield(P0, &JETT_RENO_PROBLEM_SOLVER)
        .unwrap();
    let s = attack(&trk_blue_to_attacks(&s), P0, &[jett], P1);
    let s = resolve_top(&s);
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { .. })),
        "{:?}",
        s.pending
    );
    let s = keep_all(&s);
    assert!(s.player(P0).hand.is_empty(), "no draw");
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Jett Reno (608.2h): if she has left the battlefield when the ability
/// resolves, her last known power decides: 4 draws, 3 surveils.
#[test]
fn jett_reno_uses_her_last_known_power_when_she_has_left() {
    for (dilemma, draws) in [(true, true), (false, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[JETT_RENO_PROBLEM_SOLVER, ISLAND])
            .counters(
                P0,
                &JETT_RENO_PROBLEM_SOLVER,
                CounterKind::PlusOnePlusOne,
                2,
            )
            .hand(P0, &[BOROS_CHARM, UNSUMMON])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::White, 1)
            .library(P0, &[ISLAND; 3])
            .library(P1, &[ISLAND; 3])
            .build();
        let jett = s
            .find_on_battlefield(P0, &JETT_RENO_PROBLEM_SOLVER)
            .unwrap();
        let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
        let s = if dilemma {
            resolve_all(&face_a_dilemma(&s))
        } else {
            s
        };
        assert_eq!(s.power(jett), Some(if dilemma { 4 } else { 3 }));
        let s = attack(&trk_blue_to_attacks(&s), P0, &[jett], P1);
        assert_eq!(s.stack.len(), 1, "the becomes-tapped trigger");
        let s = cast(&s, P0, &UNSUMMON, vec![obj(jett)], Payment::tap(&[island]));
        let s = resolve_top(&s);
        assert!(
            s.find_on_battlefield(P0, &JETT_RENO_PROBLEM_SOLVER)
                .is_none()
        );
        let s = resolve_top(&s);
        if draws {
            assert!(s.find_in_hand(P0, &ISLAND).is_some(), "last known power 4");
        } else {
            assert!(
                matches!(s.pending, Some(Decision::EffectChoice { .. })),
                "last known power 3"
            );
        }
    }
}

/// The Caretaker: no dilemma faced this turn, no trigger at the end step.
#[test]
fn the_caretaker_does_nothing_without_a_dilemma() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_CARETAKER])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[FOREST, LIGHTNING_BOLT, FOREST])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(s.stack.is_empty() && s.pending.is_none(), "no trigger");
}

/// The Caretaker: the cast is optional (declining leaves the card in exile),
/// and the free cast ignores sorcery timing.
#[test]
fn the_caretaker_cast_is_optional_and_ignores_timing() {
    let position = |top: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[THE_CARETAKER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[BOROS_CHARM])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::White, 1)
            .library(P0, &[ISLAND; 3])
            .library(P1, &[FOREST, top, FOREST])
            .build();
        let s = resolve_top(&face_a_dilemma(&s));
        let s = advance_until(&s, |s| {
            s.turn.step == Step::End && (!s.stack.is_empty() || s.pending.is_some())
        });
        let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            s
        };
        resolve_top(&s)
    };
    // Declined: still in exile after the end step passes.
    let s = position(LIGHTNING_BOLT);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert_eq!(s.turn.step, Step::End);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.exile.contains(&bolt));
    // A sorcery is cast in the end step all the same.
    let s = position(RENDER_INERT);
    let render = exiled(&s, &RENDER_INERT);
    assert_eq!(s.turn.step, Step::End, "not a main phase");
    let angel = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = cast_from(
        &s,
        P0,
        render,
        vec![obj(angel)],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .unwrap();
    assert_eq!(c.stack.len(), 1);
}

/// Test of Priorities: a creature you control but don't own returns under
/// its owner's control; a token that was exiled doesn't return.
#[test]
fn test_of_priorities_returns_to_the_owner_and_not_tokens() {
    // P1 owns the Bear; P0 controls it.
    let s = Scenario::new()
        .active_player(P1)
        .mana(P1, ManaType::Red, 3)
        .battlefield(P1, &[BEAR_CUB])
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P1, &[HARMLESS_OFFERING])
        .hand(P0, &[TEST_OF_PRIORITIES])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let islands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&ISLAND))
        .map(|o| o.id)
        .collect();
    let s = give_away(&s, P1, bear);
    let s = act(&s, GameAction::pass(P1));
    let id = s.find_in_hand(P0, &TEST_OF_PRIORITIES).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, id)
            .targets(vec![obj(bear)])
            .payment(Payment::tap(&islands))
            .mode(Some(1))
            .build(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P1, &BEAR_CUB).is_some(),
        "under its owner's control"
    );
    // A token ceases to exist in exile.
    let s = blue(Scenario::new(), 2)
        .hand(P0, &[TEST_OF_PRIORITIES])
        .permanent(
            P0,
            cards::token(&cards::token_ids::KLINGON_WARRIOR).unwrap(),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let warrior = s
        .permanents()
        .find(|o| o.card.is_token)
        .map(|o| o.id)
        .unwrap();
    let s = resolve_top(&try_mode(&s, &TEST_OF_PRIORITIES, vec![obj(warrior)], 1).unwrap());
    assert!(!s.permanents().any(|o| o.card.is_token));
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = resolve_all(&s);
    assert!(!s.permanents().any(|o| o.card.is_token), "never returns");
}

/// Geordi with Zefram: a Spacecraft entering with two additional charge
/// counters gets four.
#[test]
fn geordi_doubles_zeframs_charge_counters_on_a_spacecraft() {
    let s = blue(Scenario::new(), 6)
        .battlefield(P0, &[ZEFRAM_COCHRANE_WARP_PIONEER, LT_CMDR_GEORDI_LA_FORGE])
        .library(P0, &[SUUROK_CLASS_SCIENCE_VESSEL, ISLAND])
        .unknown_library(P1, 3)
        .build();
    let top = s.player(P0).library[0];
    let s = resolve_all(&cast_from(&s, P0, top, vec![], Payment::from_pool()).unwrap());
    let ship = s
        .find_on_battlefield(P0, &SUUROK_CLASS_SCIENCE_VESSEL)
        .unwrap();
    assert_eq!(s.object(ship).unwrap().counter(&charge()), 4, "2 doubled");
}

/// Zefram Cochrane: you may look at the top card any time (and only you);
/// the cast from the top is for your turns only, even for a flash artifact.
#[test]
fn zefram_cochrane_looks_at_the_top_and_casts_only_on_your_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P0, &[ZEFRAM_COCHRANE_WARP_PIONEER])
        .library(P0, &[BEAR_TRAP, ISLAND])
        .unknown_library(P1, 3)
        .build();
    let top = s.player(P0).library[0];
    assert!(s.visible_to(top, P0), "you may look at the top card");
    assert!(!s.visible_to(top, P1));
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.priority, Some(P0));
    assert!(
        cast_from(&s, P0, top, vec![], Payment::from_pool()).is_err(),
        "only during your turn"
    );
    // On your own turn the same flash artifact is cast.
    let mine = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P0, &[ZEFRAM_COCHRANE_WARP_PIONEER])
        .library(P0, &[BEAR_TRAP, ISLAND])
        .build();
    let top = mine.player(P0).library[0];
    assert!(cast_from(&mine, P0, top, vec![], Payment::from_pool()).is_ok());
    // Without Zefram the top card is hidden.
    let bare = Scenario::new().library(P0, &[BEAR_TRAP, ISLAND]).build();
    assert!(!bare.visible_to(bare.player(P0).library[0], P0));
}

/// Rules of Acquisition, 98th Rule: if the permanent you control is gone
/// when the spell resolves, they gain nothing and you draw nothing ("if they
/// do").
#[test]
fn rules_of_acquisition_draws_nothing_if_the_permanent_is_gone() {
    let s = blue(Scenario::new(), 5)
        .hand(P0, &[RULES_OF_ACQUISITION, UNSUMMON])
        .battlefield(P0, &[BEAR_CUB, ISLAND])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let c = try_mode(
        &s,
        &RULES_OF_ACQUISITION,
        vec![Target::Player(P1), obj(bear)],
        1,
    )
    .unwrap();
    let c = cast(&c, P0, &UNSUMMON, vec![obj(bear)], Payment::tap(&[island]));
    let c = resolve_all(&c);
    assert_eq!(in_hand_count(&c, P0, &BEAR_CUB), 1, "returned to hand");
    assert!(c.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(c.player(P0).hand.len(), 1, "only the Bear: no draw");
}

fn in_hand_count(s: &GameState, p: PlayerId, id: &OracleId) -> usize {
    s.player(p)
        .hand
        .iter()
        .filter(|h| s.object(**h).unwrap().card.oracle_id.as_ref() == Some(id))
        .count()
}

/// Scotty: the grant works only in your own main phase: not in the
/// opponent's, even for an instant.
#[test]
fn scotty_grant_is_not_active_in_the_opponents_main_phase() {
    let position = |active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[SCOTTY_MIRACLE_WORKER, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .graveyard(P0, &[UNSUMMON])
            .mana(P0, ManaType::Blue, 4)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build()
    };
    let try_it = |s: &GameState| {
        let card = s.find_in_graveyard(P0, &UNSUMMON).unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        cast_from(s, P0, card, vec![obj(giant)], trk_beaming(bears))
    };
    // Your own main phase: possible (returning another creature).
    assert!(try_it(&position(P0)).is_ok());
    // The opponent's main phase: refused.
    let theirs = act(&position(P1), GameAction::pass(P1));
    assert_eq!(theirs.priority, Some(P0));
    assert!(try_it(&theirs).is_err());
}

/// Ensign Pavel Chekov: when none of the exiled cards is a land, there is
/// nothing to choose and nothing may be played.
#[test]
fn chekov_does_nothing_more_when_no_exiled_card_is_a_land() {
    let s = blue(Scenario::new(), 4)
        .hand(P0, &[ENSIGN_PAVEL_CHEKOV])
        .battlefield(P0, &[ISLAND, PLAINS, FOREST])
        .library(P1, &[BEAR_CUB, SAVANNAH_LIONS, BEAR_CUB, HILL_GIANT])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENSIGN_PAVEL_CHEKOV,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).library.len(), 1, "the top three were exiled");
    assert!(s.pending.is_none(), "{:?}", s.pending);
    let cub = exiled(&s, &BEAR_CUB);
    assert!(
        cast_from(&s, P0, cub, vec![], Payment::from_pool()).is_err(),
        "nothing was chosen: none may be played"
    );
}

/// Rule 607.5a: with no number chosen (a permanent that became a copy of
/// Nyota Uhura), no spell's mana value is the chosen number, 0 included.
#[test]
fn nyota_uhura_with_no_number_chosen_never_triggers() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[NYOTA_UHURA_COMMUNICATIONS])
        .hand(P1, &[ORNITHOPTER])
        .build();
    let s = cast(&s, P1, &ORNITHOPTER, vec![], Payment::default());
    assert_eq!(s.stack.len(), 1, "only the Ornithopter");
}
