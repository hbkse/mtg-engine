//! Behaviour tests for the multicolored Murders at Karlov Manor (MKM)
//! cards: each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn collecting(cards: Vec<ObjectId>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::CollectEvidence(cards)],
        ..Payment::from_pool()
    }
}

/// Crowd-Control Warden: "As this creature enters or is turned face up, put
/// X +1/+1 counters on it, where X is the number of other creatures you
/// control." Cast face up it enters with them; cast face down it doesn't,
/// and gets them as it's turned face up.
#[test]
fn crowd_control_warden_counts_the_crowd_entering_or_turning_up() {
    let s = Scenario::new()
        .hand(P0, &[CROWD_CONTROL_WARDEN])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::White, 5)
        .build();
    let face_up = resolve_top(&cast(
        &s,
        P0,
        &CROWD_CONTROL_WARDEN,
        vec![],
        Payment::from_pool(),
    ));
    let id = face_up
        .find_on_battlefield(P0, &CROWD_CONTROL_WARDEN)
        .unwrap();
    assert_eq!(
        face_up
            .object(id)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    let card = s.find_in_hand(P0, &CROWD_CONTROL_WARDEN).unwrap();
    let disguise = Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    };
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card).payment(disguise.clone()).build(),
    ));
    let id = *s.battlefield.last().unwrap();
    assert_eq!(
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0
    );
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(disguise).build(),
    );
    assert_eq!(
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(s.power(id), Some(6));
}

/// Yarus, Roar of the Old Gods: "Whenever a face-down creature you control
/// dies, return it to the battlefield face down under its owner's control
/// if it's a permanent card, then turn it face up."
#[test]
fn yarus_returns_a_dead_face_down_creature_and_turns_it_face_up() {
    let s = Scenario::new()
        .battlefield(P0, &[YARUS_ROAR_OF_THE_OLD_GODS])
        .hand(P0, &[DEFENESTRATED_PHANTOM, SHOCK])
        .mana(P0, ManaType::Red, 4)
        .build();
    let card = s.find_in_hand(P0, &DEFENESTRATED_PHANTOM).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                alternative: Some(AlternativeCost::Disguise),
                ..Payment::from_pool()
            })
            .build(),
    ));
    let id = *s.battlefield.last().unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(id)],
        Payment::from_pool(),
    ));
    // Ward {2} triggers only for opponents; Shock kills the 2/2.
    assert!(s.object(id).is_none());
    let s = resolve_top(&s);
    let back = s.find_on_battlefield(P0, &DEFENESTRATED_PHANTOM).unwrap();
    let o = s.object(back).unwrap();
    assert!(!o.face_down);
    assert_eq!(o.controller, P0);
    assert_eq!((s.power(back), s.toughness(back)), (Some(4), Some(3)));
    assert!(
        s.has_keyword(back, Keyword::Haste),
        "other creatures have haste"
    );
}

/// Yarus: "Whenever one or more face-down creatures you control deal combat
/// damage to a player, draw a card." A face-down creature with haste from
/// Yarus attacks the turn it arrives.
#[test]
fn yarus_draws_when_a_face_down_creature_connects() {
    let s = Scenario::new()
        .battlefield(P0, &[YARUS_ROAR_OF_THE_OLD_GODS])
        .hand(P0, &[DEFENESTRATED_PHANTOM])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = s.find_in_hand(P0, &DEFENESTRATED_PHANTOM).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                alternative: Some(AlternativeCost::Disguise),
                ..Payment::from_pool()
            })
            .build(),
    ));
    let id = *s.battlefield.last().unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[id], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!(s.player(P1).life, 18);
}

/// Relive the Past: an artifact land can be both the artifact card and the
/// land card (rule 115.3); it returns once.
#[test]
fn relive_the_past_may_target_one_card_twice() {
    let s = Scenario::new()
        .hand(P0, &[RELIVE_THE_PAST])
        .graveyard(P0, &[DARKSTEEL_CITADEL])
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::White, 1)
        .build();
    let citadel = Target::Object(s.find_in_graveyard(P0, &DARKSTEEL_CITADEL).unwrap());
    let targets = vec![citadel, citadel, Target::Unchosen];
    let s = cast(&s, P0, &RELIVE_THE_PAST, targets, Payment::from_pool());
    let s = resolve_top(&s);
    let citadel = s.find_on_battlefield(P0, &DARKSTEEL_CITADEL).unwrap();
    assert_eq!((s.battlefield.len(), s.power(citadel)), (1, Some(5)));
}

/// Urgent Necropsy: "As an additional cost to cast this spell, collect
/// evidence X, where X is the total mana value of the permanents this spell
/// targets. Destroy up to one target artifact, up to one target creature,
/// up to one target enchantment, and up to one target planeswalker."
#[test]
fn urgent_necropsy_collects_the_targets_total_mana_value() {
    let s = Scenario::new()
        .hand(P0, &[URGENT_NECROPSY])
        .battlefield(P1, &[CRYPTEX, BEAR_CUB])
        .graveyard(P0, &[MURDER, SHOCK, SHOCK])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let necropsy = s.find_in_hand(P0, &URGENT_NECROPSY).unwrap();
    let cryptex = s.find_on_battlefield(P1, &CRYPTEX).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let murder = s.find_in_graveyard(P0, &MURDER).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let targets = vec![
        Target::Object(cryptex),
        Target::Object(bear),
        Target::Unchosen,
        Target::Unchosen,
    ];
    let casting = |cards: Vec<ObjectId>| {
        GameAction::cast(P0, necropsy)
            .targets(targets.clone())
            .payment(collecting(cards))
            .build()
    };
    // 2 + 2 = 4: Murder alone (3) isn't enough.
    assert!(apply(&s, casting(vec![murder]), &ApplyFlags::NONE).is_err());
    let s = resolve_top(&act(&s, casting(vec![murder, shock])));
    assert!(s.find_on_battlefield(P1, &CRYPTEX).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.player(P0).graveyard.len(), 2, "a Shock and the Necropsy");
}

/// Kylox's Voltstrider: "Collect evidence 6: This Vehicle becomes an
/// artifact creature until end of turn." and "Whenever this Vehicle
/// attacks, you may cast an instant or sorcery spell from among cards
/// exiled with it. If that spell would be put into a graveyard, put it on
/// the bottom of its owner's library instead."
#[test]
fn kyloxs_voltstrider_casts_its_evidence() {
    let s = Scenario::new()
        .battlefield(P0, &[KYLOXS_VOLTSTRIDER, MOUNTAIN])
        .graveyard(P0, &[SHOCK, MURDER, BEAR_CUB])
        .build();
    let strider = s.find_on_battlefield(P0, &KYLOXS_VOLTSTRIDER).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    assert!(!s.is_creature(strider));
    let evidence = s.player(P0).graveyard.clone();
    let animate = ability_index(&s, strider, "Collect evidence 6");
    let s = resolve_top(&activate(&s, P0, strider, animate, vec![], collecting(evidence)).unwrap());
    assert!(s.is_creature(strider));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[strider], P1);
    let s = advance_until(&s, |s| s.pending.is_some());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastAnyOf { cards, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a cast choice, got {:?}", s.pending);
    };
    assert_eq!(cards.len(), 2, "Shock and Murder, not Bear Cub");
    let shock = cards
        .iter()
        .copied()
        .find(|c| s.object(*c).unwrap().card.oracle_id == Some(SHOCK))
        .unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, shock)
            .targets(vec![Target::Player(P1)])
            .payment(Payment::tap(&[mountain]))
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.player(P0).graveyard.is_empty());
    assert!(find_in_library(&s, P0, &SHOCK).is_some(), "on the bottom");
}

/// Officious Interrogation: "This spell costs {W}{U} more to cast for each
/// target beyond the first. Choose any number of target players.
/// Investigate X times, where X is the total number of creatures those
/// players control."
#[test]
fn officious_interrogation_counts_the_target_players_creatures() {
    let s = Scenario::new()
        .hand(P0, &[OFFICIOUS_INTERROGATION])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, FORENSIC_RESEARCHER])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s.find_in_hand(P0, &OFFICIOUS_INTERROGATION).unwrap();
    let clues = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.is_token && o.card.name == "Clue Token")
            .count()
    };
    let both = vec![Target::Player(P0), Target::Player(P1)];
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(both.clone())
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err(),
        "two targets cost {{W}}{{U}}{{W}}{{U}}"
    );
    let one = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Player(P1)])
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!(clues(&one), 2);
    let s = Scenario::new().mana(P0, ManaType::Blue, 1).add_to(&s);
    let two = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .targets(both)
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!(clues(&two), 3);
}

/// A test instant: "Suspect target creature." ({0})
fn suspect_spell(id: &str) -> CardDefinition {
    CardDefinition::instant(OracleId::new(id), id, "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::suspect(Objects::Target(0)),
    )
}

/// Resolves everything on the stack (stopping at a decision).
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The Clue artifacts `player` controls.
fn clues(s: &GameState, player: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.has_subtype("Clue"))
        .count()
}

/// The tokens named `name` that `player` controls.
fn tokens_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.is_token && o.card.name == name)
        .count()
}

/// The disguise payment (casting face down, or turning face up).
fn disguise() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    }
}

/// Casts the card face down, resolves it and returns the face-down permanent.
fn cast_face_down(s: &GameState, card: &OracleId) -> (GameState, ObjectId) {
    let id = s.find_in_hand(P0, card).unwrap();
    let s = resolve_top(&act(
        s,
        GameAction::cast(P0, id).payment(disguise()).build(),
    ));
    let face_down = *s.battlefield.last().unwrap();
    (s, face_down)
}

/// Agrus Kos, Spirit of Justice: "Whenever Agrus Kos enters or attacks,
/// choose up to one target creature. If it's suspected, exile it.
/// Otherwise, suspect it."
#[test]
fn agrus_kos_suspects_when_it_enters_and_exiles_the_suspected_when_it_attacks() {
    let s = Scenario::new()
        .hand(P0, &[AGRUS_KOS_SPIRIT_OF_JUSTICE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AGRUS_KOS_SPIRIT_OF_JUSTICE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.object(bears).unwrap().suspected, "not suspected: suspect");

    // Attacking with a suspected creature as the target: exile it.
    let s = Scenario::new()
        .battlefield(P0, &[AGRUS_KOS_SPIRIT_OF_JUSTICE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, suspect_spell("suspect-a"))
        .step(Step::PrecombatMain)
        .build();
    let agrus = s
        .find_on_battlefield(P0, &AGRUS_KOS_SPIRIT_OF_JUSTICE)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("suspect-a"),
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).unwrap().suspected);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[agrus], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.object(bears).is_none(), "suspected: exiled");
    assert_eq!(s.exile.len(), 1);

    // "Up to one": no target, nothing happens.
    let s = Scenario::new()
        .battlefield(P0, &[AGRUS_KOS_SPIRIT_OF_JUSTICE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let agrus = s
        .find_on_battlefield(P0, &AGRUS_KOS_SPIRIT_OF_JUSTICE)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[agrus], P1);
    let s = resolve_all(&choose_targets(&s, P0, vec![]));
    assert!(!s.object(bears).unwrap().suspected);
}

/// Alquist Proft, Master Sleuth: "When Alquist Proft enters, investigate."
/// and "{X}{W}{U}{U}, {T}, Sacrifice a Clue: You draw X cards and gain X
/// life."
#[test]
fn alquist_proft_investigates_and_sacrifices_a_clue_to_draw_and_gain_x() {
    let s = Scenario::new()
        .hand(P0, &[ALQUIST_PROFT_MASTER_SLEUTH])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &ALQUIST_PROFT_MASTER_SLEUTH,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(clues(&s, P0), 1);

    // Wrench is a Clue too ("Sacrifice a Clue": any Clue artifact).
    let s = Scenario::new()
        .battlefield(P0, &[ALQUIST_PROFT_MASTER_SLEUTH, WRENCH, BEAR_CUB])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let alquist = s
        .find_on_battlefield(P0, &ALQUIST_PROFT_MASTER_SLEUTH)
        .unwrap();
    let wrench = s.find_on_battlefield(P0, &WRENCH).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, alquist, "Sacrifice a Clue");
    let sacrificing = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(
        activate_x(&s, P0, alquist, i, vec![], sacrificing(cub), 2).is_err(),
        "a Bear Cub isn't a Clue"
    );
    let life = s.player(P0).life;
    let s = resolve_top(&activate_x(&s, P0, alquist, i, vec![], sacrificing(wrench), 2).unwrap());
    assert_eq!(s.player(P0).library.len(), 1, "drew X = 2 cards");
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, life + 2);
    assert!(s.find_on_battlefield(P0, &WRENCH).is_none());
}

/// Anzrag, the Quake-Mole: "Whenever Anzrag becomes blocked, untap each
/// creature you control. After this phase, there is an additional combat
/// phase." and "{3}{R}{R}{G}{G}: Anzrag must be blocked each combat this
/// turn if able."
#[test]
fn anzrag_untaps_and_adds_a_combat_when_blocked_and_must_be_blocked_on_demand() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ANZRAG_THE_QUAKE_MOLE, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let anzrag = s.find_on_battlefield(P0, &ANZRAG_THE_QUAKE_MOLE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[anzrag, bears], P1);
    assert!(s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, cub, anzrag);
    let s = resolve_all(&s);
    assert!(!s.object(anzrag).unwrap().tapped, "untapped");
    assert!(!s.object(bears).unwrap().tapped, "untapped");
    // Past the first combat's damage, a second declare-attackers step comes.
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert_eq!(s.turn.step, Step::DeclareAttackers, "an additional combat");

    // Unblocked: no trigger, no additional combat.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ANZRAG_THE_QUAKE_MOLE])
        .build();
    let anzrag = s.find_on_battlefield(P0, &ANZRAG_THE_QUAKE_MOLE).unwrap();
    let s = attack(&s, P0, &[anzrag], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 12, "8 damage");

    // The activated ability.
    let s = Scenario::new()
        .battlefield(P0, &[ANZRAG_THE_QUAKE_MOLE])
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::Green, 2)
        .build();
    let anzrag = s.find_on_battlefield(P0, &ANZRAG_THE_QUAKE_MOLE).unwrap();
    assert!(!s.must_be_blocked(anzrag));
    let i = ability_index(&s, anzrag, "must be blocked");
    let s = resolve_top(&activate(&s, P0, anzrag, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.must_be_blocked(anzrag));
}

/// Assassin's Trophy: "Destroy target permanent an opponent controls. Its
/// controller may search their library for a basic land card, put it onto
/// the battlefield, then shuffle."
#[test]
fn assassins_trophy_destroys_and_lets_its_controller_fetch_a_basic() {
    let s = Scenario::new()
        .hand(P0, &[ASSASSINS_TROPHY])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P1, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ASSASSINS_TROPHY,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "an opponent's permanent only"
    );
    let cast_s = cast(
        &s,
        P0,
        &ASSASSINS_TROPHY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    // Yes: the opponent searches.
    let yes = resolve_top(&cast_s);
    assert!(yes.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let yes = option(&yes, P1, 1);
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseCards {
            candidates: cards, ..
        },
        ..
    }) = &yes.pending
    else {
        panic!("expected a search, got {:?}", yes.pending);
    };
    assert_eq!(*player, P1);
    assert_eq!(cards.len(), 2);
    let forest = find_in_library(&yes, P1, &FOREST).unwrap();
    let yes = choose(&yes, P1, vec![forest]);
    assert!(yes.find_on_battlefield(P1, &FOREST).is_some());
    assert!(
        !yes.object(yes.find_on_battlefield(P1, &FOREST).unwrap())
            .unwrap()
            .tapped
    );
    // No: nothing is fetched.
    let no = option(&resolve_top(&cast_s), P1, 0);
    assert!(no.find_on_battlefield(P1, &FOREST).is_none());
    assert!(no.pending.is_none());
}

/// Aurelia, the Law Above: "Whenever a player attacks with three or more
/// creatures, you draw a card." and "Whenever a player attacks with five or
/// more creatures, Aurelia deals 3 damage to each of your opponents and you
/// gain 3 life."
#[test]
fn aurelia_rewards_big_attacks_by_any_player() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                AURELIA_THE_LAW_ABOVE,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                BEAR_CUB,
                BEAR_CUB,
            ],
        )
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .build();
    let all: Vec<ObjectId> = s.battlefield.clone();
    let life = (s.player(P0).life, s.player(P1).life);
    let five = attack(&s, P0, &all, P1);
    assert_eq!(five.stack.len(), 2, "both triggers");
    let five = resolve_all(&five);
    assert_eq!(five.player(P0).hand.len(), 1);
    assert_eq!(five.player(P0).life, life.0 + 3);
    assert_eq!(five.player(P1).life, life.1 - 3);

    // Two attackers: nothing.
    let two = attack(&s, P0, &all[..2], P1);
    assert!(two.stack.is_empty());
    // Three attackers: only the draw.
    let three = resolve_all(&attack(&s, P0, &all[..3], P1));
    assert_eq!(three.player(P0).hand.len(), 1);
    assert_eq!(three.player(P1).life, life.1);

    // An opponent's attack counts too: you draw.
    let theirs = Scenario::new()
        .step(Step::DeclareAttackers)
        .active_player(P1)
        .battlefield(P0, &[AURELIA_THE_LAW_ABOVE])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS, BEAR_CUB])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let theirs_all = theirs.permanents_controlled_by(P1);
    let theirs = resolve_all(&attack(&theirs, P1, &theirs_all, P0));
    assert_eq!(theirs.player(P0).hand.len(), 1);
}

/// Blood Spatter Analysis's ruling: a card is returned only if it is
/// sacrificed while resolving that trigger. With two triggers waiting at
/// four counters, the first sacrifices it and returns a card; the second
/// finds it gone and returns nothing.
#[test]
fn blood_spatter_analysis_returns_only_when_it_is_sacrificed_this_way() {
    let bloodstain = CounterKind::Named("bloodstain".into());
    let s = Scenario::new()
        .hand(P0, &[MURDER, SHOCK])
        .battlefield(P0, &[BLOOD_SPATTER_ANALYSIS])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .graveyard(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .counters(P0, &BLOOD_SPATTER_ANALYSIS, bloodstain, 4)
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the first trigger");
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 2, "both triggers");
    let s = resolve_top(&s);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    let s = resolve_all(&s);
    assert!(s.pending.is_none(), "no second return");
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
}

/// Blood Spatter Analysis: "When this enchantment enters, it deals 3 damage
/// to target creature an opponent controls." and "Whenever one or more
/// creatures die, mill a card and put a bloodstain counter on this
/// enchantment. Then sacrifice it if it has five or more bloodstain
/// counters on it. When you do, return target creature card from your
/// graveyard to your hand."
#[test]
fn blood_spatter_analysis_deals_damage_counts_deaths_and_returns_a_creature() {
    let bloodstain = CounterKind::Named("bloodstain".into());
    let s = Scenario::new()
        .hand(P0, &[BLOOD_SPATTER_ANALYSIS])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLOOD_SPATTER_ANALYSIS,
        vec![],
        Payment::from_pool(),
    ));
    let targets_refused = |t: ObjectId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(t)],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(targets_refused(cub), "an opponent's creature only");
    let s = resolve_all(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "3 damage"
    );
    // The Bears died with it on the battlefield: a counter and a mill.
    let spatter = s.find_on_battlefield(P0, &BLOOD_SPATTER_ANALYSIS).unwrap();
    assert_eq!(s.object(spatter).unwrap().counter(&bloodstain), 1);
    assert_eq!(s.player(P0).graveyard.len(), 1, "milled a card");

    // With four counters already, the fifth sacrifices it and returns a
    // creature card from your graveyard.
    let s = Scenario::new()
        .hand(P0, &[MURDER])
        .battlefield(P0, &[BLOOD_SPATTER_ANALYSIS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[BEAR_CUB, SHOCK])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .counters(P0, &BLOOD_SPATTER_ANALYSIS, bloodstain, 4)
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &BLOOD_SPATTER_ANALYSIS).is_none(),
        "sacrificed"
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(shock)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature card only"
    );
    let s = resolve_all(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Break Out: "Look at the top six cards of your library. You may reveal a
/// creature card from among them. If that card has mana value 2 or less,
/// you may put it onto the battlefield and it gains haste until end of turn.
/// If you didn't put the revealed card onto the battlefield this way, put it
/// into your hand. Put the rest on the bottom of your library in a random
/// order."
#[test]
fn break_out_puts_a_cheap_creature_onto_the_battlefield_or_into_hand() {
    let position = |creature: OracleId| {
        Scenario::new()
            .hand(P0, &[BREAK_OUT])
            .library(
                P0,
                &[FOREST, creature, ISLAND, PLAINS, FOREST, ISLAND, SWAMP],
            )
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let cast_it =
        |s: &GameState| resolve_top(&cast(s, P0, &BREAK_OUT, vec![], Payment::from_pool()));
    let pending_cards = |s: &GameState| match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    };

    // Mana value 2: onto the battlefield, with haste.
    let s = cast_it(&position(BEAR_CUB));
    let candidates = pending_cards(&s);
    assert_eq!(candidates.len(), 1, "only the creature card");
    let s = choose(&s, P0, candidates);
    let s = option(&s, P0, 0);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(cub, Keyword::Haste));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
    assert_eq!(s.player(P0).library.len(), 6, "the rest, on the bottom");
    assert_eq!(
        s.object(*s.player(P0).library.first().unwrap())
            .unwrap()
            .card
            .oracle_id,
        Some(SWAMP),
        "the unrevealed seventh card is on top"
    );

    // Mana value 2, but declining the battlefield: into hand.
    let s = cast_it(&position(BEAR_CUB));
    let s = choose(&s, P0, pending_cards(&s));
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());

    // Mana value 4: always into hand.
    let s = cast_it(&position(HILL_GIANT));
    let s = choose(&s, P0, pending_cards(&s));
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());

    // No creature revealed: nothing moves but the rest.
    let s = cast_it(&position(BEAR_CUB));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
    assert_eq!(s.player(P0).library.len(), 7);
}

/// Buried in the Garden: "Enchant land", "When this Aura enters, exile
/// target nonland permanent you don't control until this Aura leaves the
/// battlefield." and "Whenever enchanted land is tapped for mana, its
/// controller adds an additional one mana of any color."
#[test]
fn buried_in_the_garden_exiles_until_it_leaves_and_adds_mana() {
    let disenchant = CardDefinition::instant(OracleId::new("test-disenchant"), "Disenchant", "{0}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        );
    let s = Scenario::new()
        .hand(P0, &[BURIED_IN_THE_GARDEN])
        .card_in_hand(P0, disenchant)
        .battlefield(P0, &[FOREST, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, MOUNTAIN])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BURIED_IN_THE_GARDEN,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "enchants a land"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURIED_IN_THE_GARDEN,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    let refused = |t: ObjectId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(t)],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(refused(mountain), "nonland");
    assert!(refused(cub), "you don't control");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "exiled"
    );

    // Tapping the enchanted land: one more mana of any color.
    let tapped = apply(
        &s,
        GameAction::activate(P0, forest, 0)
            .payment(Payment {
                additional: vec![AdditionalCost::TriggeredManaChoice {
                    source: forest,
                    mana: vec![ManaType::Blue],
                }],
                ..Payment::default()
            })
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Blue), 1);

    // The Aura leaves: the exiled permanent returns.
    let aura = s.find_on_battlefield(P0, &BURIED_IN_THE_GARDEN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-disenchant"),
        vec![Target::Object(aura)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Coerced to Kill: "Enchant creature", "You control enchanted creature."
/// and "Enchanted creature has base power and toughness 1/1, has deathtouch,
/// and is an Assassin in addition to its other types."
#[test]
fn coerced_to_kill_steals_and_shrinks_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[COERCED_TO_KILL])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &COERCED_TO_KILL,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "enchants a creature"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &COERCED_TO_KILL,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(giant).unwrap().controller, P0);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(1)));
    assert!(s.has_keyword(giant, Keyword::Deathtouch));
    let c = s.characteristics(giant).unwrap();
    assert!(c.has_subtype("Assassin") && c.has_subtype("Giant"));
}

/// Curious Cadaver: "Flying" and "When you sacrifice a Clue, return this
/// card from your graveyard to your hand."
#[test]
fn curious_cadaver_returns_when_you_sacrifice_a_clue() {
    let s = Scenario::new()
        .battlefield(P0, &[WRENCH])
        .graveyard(P0, &[CURIOUS_CADAVER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let wrench = s.find_on_battlefield(P0, &WRENCH).unwrap();
    let i = ability_index(&s, wrench, "Draw a card");
    let s = resolve_all(&activate(&s, P0, wrench, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &CURIOUS_CADAVER).is_some());
    assert!(s.find_in_graveyard(P0, &CURIOUS_CADAVER).is_none());

    // An opponent's Clue doesn't count.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[WRENCH])
        .graveyard(P0, &[CURIOUS_CADAVER])
        .library(P1, &[FOREST])
        .mana(P1, ManaType::Green, 2)
        .build();
    let wrench = s.find_on_battlefield(P1, &WRENCH).unwrap();
    let i = ability_index(&s, wrench, "Draw a card");
    let s = resolve_all(&activate(&s, P1, wrench, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &CURIOUS_CADAVER).is_some());
}

/// Deadly Complication: "Choose one or both — • Destroy target creature. •
/// Put a +1/+1 counter on target suspected creature you control. You may have
/// it become no longer suspected."
#[test]
fn deadly_complication_destroys_and_or_grows_a_suspect() {
    let position = || {
        Scenario::new()
            .hand(P0, &[DEADLY_COMPLICATION])
            .card_in_hand(P0, suspect_spell("suspect-a"))
            .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = position();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("suspect-a"),
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let card = s.find_in_hand(P0, &DEADLY_COMPLICATION).unwrap();
    let cast_modes = |s: &GameState, modes: Vec<usize>, targets: Vec<Target>| {
        apply(
            s,
            GameAction::cast(P0, card)
                .targets(targets)
                .modes(modes)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        cast_modes(&s, vec![1], vec![Target::Object(bears)]).is_err(),
        "the creature must be suspected"
    );
    assert!(cast_modes(&s, vec![], vec![]).is_err(), "at least one mode");

    // Both modes, becoming no longer suspected.
    let both = cast_modes(
        &s,
        vec![0, 1],
        vec![Target::Object(giant), Target::Object(cub)],
    )
    .unwrap();
    let both = resolve_top(&both);
    assert!(both.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let both = option(&both, P0, 1);
    assert_eq!(
        both.object(cub)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert!(!both.object(cub).unwrap().suspected);

    // The second mode alone, staying suspected.
    let second = resolve_top(&cast_modes(&s, vec![1], vec![Target::Object(cub)]).unwrap());
    let second = option(&second, P0, 0);
    assert!(second.object(cub).unwrap().suspected);
    assert_eq!(
        second
            .object(cub)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert!(second.find_on_battlefield(P1, &HILL_GIANT).is_some());

    // The first mode alone.
    let first = resolve_top(&cast_modes(&s, vec![0], vec![Target::Object(giant)]).unwrap());
    assert!(first.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(first.object(cub).unwrap().suspected);
}

/// Detective's Satchel: "When this artifact enters, investigate twice." and
/// "{T}: Create a 1/1 colorless Thopter artifact creature token with flying.
/// Activate only if you've sacrificed an artifact this turn."
#[test]
fn detectives_satchel_investigates_twice_and_makes_thopters_after_a_sacrifice() {
    let s = Scenario::new()
        .hand(P0, &[DETECTIVES_SATCHEL])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &DETECTIVES_SATCHEL,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(clues(&s, P0), 2);
    let satchel = s.find_on_battlefield(P0, &DETECTIVES_SATCHEL).unwrap();
    let make = ability_index(&s, satchel, "Create a 1/1 colorless Thopter");
    assert!(
        activate(&s, P0, satchel, make, vec![], Payment::default()).is_err(),
        "nothing sacrificed yet"
    );
    let clue = s
        .permanents()
        .find(|o| o.card.has_subtype("Clue"))
        .map(|o| o.id)
        .unwrap();
    let i = ability_index(&s, clue, "Draw a card");
    let s = resolve_all(&activate(&s, P0, clue, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(clues(&s, P0), 1);
    let s = resolve_top(&activate(&s, P0, satchel, make, vec![], Payment::default()).unwrap());
    assert_eq!(tokens_named(&s, P0, "Thopter Token"), 1);
}

/// Dog Walker: "Vigilance", "Disguise {R/W}{R/W}" and "When this creature is
/// turned face up, create two tapped 1/1 white Dog creature tokens."
#[test]
fn dog_walker_makes_two_tapped_dogs_when_turned_face_up() {
    let s = Scenario::new()
        .hand(P0, &[DOG_WALKER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let (s, id) = cast_face_down(&s, &DOG_WALKER);
    assert!(s.object(id).unwrap().face_down);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(disguise()).build(),
    );
    let s = resolve_all(&s);
    assert_eq!(tokens_named(&s, P0, "Dog Token"), 2);
    assert!(
        s.permanents()
            .filter(|o| o.card.name == "Dog Token")
            .all(|o| o.tapped),
        "tapped"
    );
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(1)));
    assert!(s.has_keyword(id, Keyword::Vigilance));

    // Cast face up, it doesn't make Dogs.
    let s = Scenario::new()
        .hand(P0, &[DOG_WALKER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_all(&cast(&s, P0, &DOG_WALKER, vec![], Payment::from_pool()));
    assert_eq!(tokens_named(&s, P0, "Dog Token"), 0);
}

/// Doppelgang: "For each of X target permanents, create X tokens that are
/// copies of that permanent."
#[test]
fn doppelgang_makes_x_copies_of_each_of_x_targets() {
    let s = Scenario::new()
        .hand(P0, &[DOPPELGANG])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 7)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &DOPPELGANG).unwrap();
    let with_targets = |targets: Vec<Target>, x: u32| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets)
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        with_targets(vec![Target::Object(cub)], 2).is_err(),
        "X = 2 needs two targets"
    );
    assert!(
        with_targets(vec![Target::Object(cub), Target::Object(bears)], 3).is_err(),
        "three X is more mana than there is"
    );
    let s =
        resolve_top(&with_targets(vec![Target::Object(cub), Target::Object(bears)], 2).unwrap());
    assert_eq!(tokens_named(&s, P0, "Bear Cub"), 2);
    assert_eq!(
        tokens_named(&s, P0, "Grizzly Bears"),
        2,
        "the tokens are yours, copies of the opponent's permanent"
    );
}

/// Etrata, Deadly Fugitive: "Deathtouch" and "Whenever an Assassin you
/// control deals combat damage to an opponent, cloak the top card of that
/// player's library."
#[test]
fn etrata_cloaks_the_top_card_when_an_assassin_connects() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ETRATA_DEADLY_FUGITIVE, GRIZZLY_BEARS])
        .library(P1, &[FOREST, ISLAND, PLAINS])
        .build();
    let etrata = s.find_on_battlefield(P0, &ETRATA_DEADLY_FUGITIVE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[etrata, bears], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.stack.len(), 1, "only the Assassin triggers it");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).library.len(), 2);
    let cloaked = *s.battlefield.last().unwrap();
    let o = s.object(cloaked).unwrap();
    assert!(o.face_down);
    assert_eq!(o.controller, P0, "it enters under your control");
    assert_eq!((s.power(cloaked), s.toughness(cloaked)), (Some(2), Some(2)));
}

/// Etrata's second ability: "Face-down creatures you control have '{2}{U}{B}:
/// Turn this creature face up. If you can't, exile it, then you may cast the
/// exiled card without paying its mana cost.'" A creature turns face up; a
/// cloaked instant can't, so it's exiled and may be cast for free.
#[test]
fn etrata_lets_face_down_creatures_turn_up_or_cast_the_card() {
    let s = Scenario::new()
        .hand(P0, &[DEFENESTRATED_PHANTOM])
        .battlefield(P0, &[ETRATA_DEADLY_FUGITIVE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let (s, id) = cast_face_down(&s, &DEFENESTRATED_PHANTOM);
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 2)
        .add_to(&s);
    let i = ability_index(&s, id, "Turn this creature face up");
    let s = resolve_all(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let o = s.object(id).unwrap();
    assert!(!o.face_down, "turned face up");
    assert_eq!(s.characteristics(id).unwrap().name, "Defenestrated Phantom");

    // A cloaked Shock can't be turned face up: exile it and cast it for free.
    let s = Scenario::new()
        .hand(P0, &[CRYPTIC_COAT])
        .battlefield(P0, &[ETRATA_DEADLY_FUGITIVE])
        .library(P0, &[SHOCK, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_all(&cast(&s, P0, &CRYPTIC_COAT, vec![], Payment::from_pool()));
    let cloaked = s
        .permanents()
        .find(|o| o.face_down && o.controller == P0)
        .map(|o| o.id)
        .expect("a cloaked card");
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 2)
        .add_to(&s);
    let i = ability_index(&s, cloaked, "Turn this creature face up");
    let s = resolve_top(&activate(&s, P0, cloaked, i, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastIfAble { card: shock, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a free cast, got {:?}", s.pending);
    };
    let shock = *shock;
    let s = act(
        &s,
        GameAction::cast(P0, shock)
            .targets(vec![Target::Player(P1)])
            .payment(Payment {
                alternative: Some(AlternativeCost::WithoutPayingManaCost),
                ..Payment::default()
            })
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

/// Evidence Examiner: "At the beginning of combat on your turn, you may
/// collect evidence 4." and "Whenever you collect evidence, investigate."
#[test]
fn evidence_examiner_investigates_when_it_collects_evidence() {
    let s = Scenario::new()
        .battlefield(P0, &[EVIDENCE_EXAMINER])
        .graveyard(P0, &[MURDER, SHOCK])
        .build();
    let murder = s.find_in_graveyard(P0, &MURDER).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let to_combat = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    // Collecting: Murder (3) and Shock (1) reach 4.
    let asked = resolve_top(&to_combat);
    let paid = pay(
        &asked,
        P0,
        Some(Payment {
            additional: vec![AdditionalCost::CollectEvidence(vec![murder, shock])],
            ..Payment::default()
        }),
    );
    let paid = resolve_all(&paid);
    assert_eq!(clues(&paid, P0), 1);
    assert!(paid.player(P0).graveyard.is_empty());
    // Declining: no evidence, no Clue.
    let declined = resolve_all(&pay(&asked, P0, None));
    assert_eq!(clues(&declined, P0), 0);
    assert_eq!(declined.player(P0).graveyard.len(), 2);

    // Not enough in the graveyard (Shock is 1): it can't be collected.
    let s = Scenario::new()
        .battlefield(P0, &[EVIDENCE_EXAMINER])
        .graveyard(P0, &[SHOCK])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_all(&s);
    assert_eq!(clues(&s, P0), 0);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Ezrim, Agency Chief: "Flying", "When Ezrim enters, investigate twice." and
/// "{1}, Sacrifice an artifact: Ezrim gains your choice of vigilance,
/// lifelink, or hexproof until end of turn."
#[test]
fn ezrim_investigates_twice_and_sacrifices_artifacts_for_a_keyword() {
    let s = Scenario::new()
        .hand(P0, &[EZRIM_AGENCY_CHIEF])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &EZRIM_AGENCY_CHIEF,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(clues(&s, P0), 2);

    let s = Scenario::new()
        .battlefield(P0, &[EZRIM_AGENCY_CHIEF, WRENCH, BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    let ezrim = s.find_on_battlefield(P0, &EZRIM_AGENCY_CHIEF).unwrap();
    let wrench = s.find_on_battlefield(P0, &WRENCH).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, ezrim, "Sacrifice an artifact");
    let sacrificing = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, ezrim, i, vec![], sacrificing(cub)).is_err(),
        "an artifact"
    );
    let asked = resolve_top(&activate(&s, P0, ezrim, i, vec![], sacrificing(wrench)).unwrap());
    assert!(!asked.has_keyword(ezrim, Keyword::Vigilance));
    for (choice, keyword) in [
        (0, Keyword::Vigilance),
        (1, Keyword::Lifelink),
        (2, Keyword::Hexproof),
    ] {
        let s = option(&asked, P0, choice);
        assert!(s.has_keyword(ezrim, keyword), "{keyword:?}");
        for other in [Keyword::Vigilance, Keyword::Lifelink, Keyword::Hexproof] {
            assert_eq!(s.has_keyword(ezrim, other), other == keyword);
        }
    }
}

/// Faerie Snoop: "Flying", "Disguise {1}{U/B}{U/B}" and "When this creature
/// is turned face up, look at the top two cards of your library. Put one into
/// your hand and the other into your graveyard."
#[test]
fn faerie_snoop_puts_one_of_the_top_two_in_hand_and_one_in_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[FAERIE_SNOOP])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let (s, id) = cast_face_down(&s, &FAERIE_SNOOP);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(disguise()).build(),
    );
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2, "the top two cards");
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 1, "the third card is untouched");
}

/// Gadget Technician: "When this creature enters or is turned face up, create
/// a 1/1 colorless Thopter artifact creature token with flying." and
/// "Disguise {U/R}{U/R}".
#[test]
fn gadget_technician_makes_a_thopter_entering_and_turning_up() {
    let s = Scenario::new()
        .hand(P0, &[GADGET_TECHNICIAN])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &GADGET_TECHNICIAN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&s, P0, "Thopter Token"), 1);

    let s = Scenario::new()
        .hand(P0, &[GADGET_TECHNICIAN])
        .mana(P0, ManaType::Red, 5)
        .build();
    let (s, id) = cast_face_down(&s, &GADGET_TECHNICIAN);
    assert_eq!(
        tokens_named(&s, P0, "Thopter Token"),
        0,
        "face down isn't a trigger"
    );
    let s = resolve_all(&act(
        &s,
        GameAction::turn_face_up(P0, id).payment(disguise()).build(),
    ));
    assert_eq!(tokens_named(&s, P0, "Thopter Token"), 1);
}

/// Gleaming Geardrake: "Flying", "When this creature enters, investigate."
/// and "Whenever you sacrifice an artifact, put a +1/+1 counter on this
/// creature."
#[test]
fn gleaming_geardrake_grows_when_you_sacrifice_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[GLEAMING_GEARDRAKE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &GLEAMING_GEARDRAKE,
        vec![],
        Payment::from_pool(),
    ));
    let drake = s.find_on_battlefield(P0, &GLEAMING_GEARDRAKE).unwrap();
    assert_eq!(clues(&s, P0), 1);
    assert!(s.has_keyword(drake, Keyword::Flying));
    assert_eq!((s.power(drake), s.toughness(drake)), (Some(1), Some(1)));
    let clue = s
        .permanents()
        .find(|o| o.card.has_subtype("Clue"))
        .map(|o| o.id)
        .unwrap();
    let i = ability_index(&s, clue, "Draw a card");
    let s = resolve_all(&activate(&s, P0, clue, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(drake), s.toughness(drake)), (Some(2), Some(2)));
}

/// Granite Witness: "Flying, vigilance", "Disguise {W/U}{W/U}" and "When this
/// creature is turned face up, you may tap or untap target creature."
#[test]
fn granite_witness_taps_or_untaps_a_creature_when_turned_face_up() {
    let position = || {
        Scenario::new()
            .hand(P0, &[GRANITE_WITNESS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .battlefield_tapped(P1, &[BEAR_CUB])
            .mana(P0, ManaType::White, 5)
            .build()
    };
    let turned_up = |s: &GameState| {
        let (s, id) = cast_face_down(s, &GRANITE_WITNESS);
        let s = act(
            &s,
            GameAction::turn_face_up(P0, id).payment(disguise()).build(),
        );
        assert!(s.object(id).is_some());
        s
    };
    let s = position();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let up = turned_up(&s);

    // Tap an untapped creature.
    let tap = resolve_top(&choose_targets(&up, P0, vec![Target::Object(bears)]));
    let tap = option(&option(&tap, P0, 1), P0, 0);
    assert!(tap.object(bears).unwrap().tapped);
    // Untap a tapped one.
    let untap = resolve_top(&choose_targets(&up, P0, vec![Target::Object(cub)]));
    let untap = option(&option(&untap, P0, 1), P0, 1);
    assert!(!untap.object(cub).unwrap().tapped);
    // "You may": declined.
    let declined = resolve_top(&choose_targets(&up, P0, vec![Target::Object(bears)]));
    let declined = option(&declined, P0, 0);
    assert!(!declined.object(bears).unwrap().tapped);
    assert!(declined.pending.is_none());
}

/// Ill-Timed Explosion: "Draw two cards. Then you may discard two cards.
/// When you do, Ill-Timed Explosion deals X damage to each creature, where X
/// is the greatest mana value among cards discarded this way."
#[test]
fn ill_timed_explosion_discards_two_for_x_damage_to_every_creature() {
    let position = || {
        Scenario::new()
            .hand(P0, &[ILL_TIMED_EXPLOSION, HILL_GIANT, SHOCK])
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
            .library(P0, &[FOREST, ISLAND, PLAINS])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let s = position();
    let giant_card = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let cast_it = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &ILL_TIMED_EXPLOSION,
            vec![],
            Payment::from_pool(),
        ))
    };

    // Discarding Hill Giant (4) and Shock (1): X = 4.
    let asked = cast_it(&s);
    assert_eq!(asked.player(P0).hand.len(), 4, "two cards drawn");
    let s4 = resolve_all(&choose(&asked, P0, vec![giant_card, shock]));
    assert!(s4.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s4.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(
        s4.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "4 damage to a 4/4 Angel: lethal"
    );
    assert!(s4.find_in_graveyard(P0, &HILL_GIANT).is_some());

    // Discarding Shock (1) and a land (0): X = 1.
    let one = resolve_all(&choose(
        &asked,
        P0,
        vec![shock, find_in_hand_of(&asked, FOREST)],
    ));
    assert!(
        one.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "2/2 survives 1"
    );
    assert_eq!(
        one.object(one.find_on_battlefield(P1, &HILL_GIANT).unwrap())
            .unwrap()
            .damage,
        1
    );

    // Two lands: X = 0.
    let lands = resolve_all(&choose(
        &asked,
        P0,
        vec![
            find_in_hand_of(&asked, FOREST),
            find_in_hand_of(&asked, ISLAND),
        ],
    ));
    assert_eq!(
        lands
            .object(lands.find_on_battlefield(P1, &HILL_GIANT).unwrap())
            .unwrap()
            .damage,
        0
    );

    // "You may": declining discards nothing and deals no damage.
    let declined = resolve_all(&choose(&asked, P0, vec![]));
    assert_eq!(declined.player(P0).hand.len(), 4);
    assert!(declined.find_on_battlefield(P0, &BEAR_CUB).is_some());

    // With fewer than two cards in hand nothing can be discarded "this way":
    // no choice, no damage.
    let s = Scenario::new()
        .hand(P0, &[ILL_TIMED_EXPLOSION])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_all(&cast_it(&s));
    assert!(s.pending.is_none(), "no discard asked");
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(
        s.object(s.find_on_battlefield(P0, &BEAR_CUB).unwrap())
            .unwrap()
            .damage,
        0
    );
}

/// The token's definition, for placing it on the battlefield.
fn token_of(id: &OracleId) -> CardDefinition {
    mtg_engine::cards::token(id).unwrap()
}

/// The first card in P0's hand with this oracle id.
fn find_in_hand_of(s: &GameState, card: OracleId) -> ObjectId {
    s.find_in_hand(P0, &card).unwrap()
}

/// Insidious Roots: "Creature tokens you control have '{T}: Add one mana of
/// any color.'" and "Whenever one or more creature cards leave your
/// graveyard, create a 0/1 green Plant creature token, then put a +1/+1
/// counter on each Plant you control."
#[test]
fn insidious_roots_gives_tokens_mana_and_grows_plants_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[INSIDIOUS_ROOTS, GRIZZLY_BEARS])
        .permanent(P0, token_of(&mtg_engine::cards::token_ids::DOG_1_1_WHITE))
        .build();
    let dog = s
        .permanents()
        .find(|o| o.card.name == "Dog Token")
        .map(|o| o.id)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mana_ability = |id| {
        s.abilities_of(id)
            .iter()
            .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
    };
    assert!(mana_ability(bears).is_none(), "not a token");
    let i = mana_ability(dog).expect("a token taps for mana");
    let tapped = activate_for_mana(&s, P0, dog, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Blue), 1);

    // A creature card leaving the graveyard makes a Plant; every Plant
    // you control gets a counter, the old one too.
    let raise = CardDefinition::instant(OracleId::new("test-raise"), "Raise", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().you_control(),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[INSIDIOUS_ROOTS])
        .permanent(P0, token_of(&mtg_engine::cards::token_ids::PLANT_0_1_GREEN))
        .card_in_hand(P0, raise)
        .graveyard(P0, &[BEAR_CUB, SHOCK])
        .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let raise = OracleId::new("test-raise");
    // A noncreature card leaving it doesn't.
    let none = resolve_all(&cast(
        &s,
        P0,
        &raise,
        vec![Target::Object(shock)],
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&none, P0, "Plant Token"), 1);
    let s = resolve_all(&cast(
        &s,
        P0,
        &raise,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&s, P0, "Plant Token"), 2);
    for plant in s.permanents().filter(|o| o.card.name == "Plant Token") {
        assert_eq!(plant.counter(&CounterKind::PlusOnePlusOne), 1);
        assert_eq!(
            (s.power(plant.id), s.toughness(plant.id)),
            (Some(1), Some(2))
        );
    }
}

/// Izoni, Center of the Web: "Menace", "Whenever Izoni enters or attacks, you
/// may collect evidence 4. If you do, create two 2/1 black and green Spider
/// creature tokens with reach and menace." and "Sacrifice four tokens:
/// Surveil 2, then draw two cards. You gain 2 life."
#[test]
fn izoni_collects_evidence_for_spiders_and_sacrifices_tokens() {
    let s = Scenario::new()
        .hand(P0, &[IZONI_CENTER_OF_THE_WEB])
        .graveyard(P0, &[MURDER, SHOCK])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 5)
        .build();
    let murder = s.find_in_graveyard(P0, &MURDER).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let asked = resolve_top(&cast(
        &s,
        P0,
        &IZONI_CENTER_OF_THE_WEB,
        vec![],
        Payment::from_pool(),
    ));
    let asked = resolve_top(&asked);
    let paid = resolve_all(&pay(
        &asked,
        P0,
        Some(Payment {
            additional: vec![AdditionalCost::CollectEvidence(vec![murder, shock])],
            ..Payment::default()
        }),
    ));
    assert_eq!(tokens_named(&paid, P0, "Spider Token"), 2);
    let spider = paid
        .permanents()
        .find(|o| o.card.name == "Spider Token")
        .map(|o| o.id)
        .unwrap();
    assert!(paid.has_keyword(spider, Keyword::Reach));
    assert!(paid.has_keyword(spider, Keyword::Menace));
    assert_eq!(
        (paid.power(spider), paid.toughness(spider)),
        (Some(2), Some(1))
    );
    let declined = resolve_all(&pay(&asked, P0, None));
    assert_eq!(tokens_named(&declined, P0, "Spider Token"), 0);

    // Attacking does the same.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[IZONI_CENTER_OF_THE_WEB])
        .graveyard(P0, &[MURDER, SHOCK])
        .build();
    let izoni = s.find_on_battlefield(P0, &IZONI_CENTER_OF_THE_WEB).unwrap();
    let murder = s.find_in_graveyard(P0, &MURDER).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let s = resolve_top(&attack(&s, P0, &[izoni], P1));
    let s = resolve_all(&pay(
        &s,
        P0,
        Some(Payment {
            additional: vec![AdditionalCost::CollectEvidence(vec![murder, shock])],
            ..Payment::default()
        }),
    ));
    assert_eq!(tokens_named(&s, P0, "Spider Token"), 2);

    // Sacrifice four tokens.
    let s = Scenario::new()
        .battlefield(P0, &[IZONI_CENTER_OF_THE_WEB, BEAR_CUB])
        .permanent(P0, token_of(&mtg_engine::cards::token_ids::DOG_1_1_WHITE))
        .permanent(P0, token_of(&mtg_engine::cards::token_ids::DOG_1_1_WHITE))
        .permanent(P0, token_of(&mtg_engine::cards::token_ids::DOG_1_1_WHITE))
        .permanent(P0, token_of(&mtg_engine::cards::token_ids::DOG_1_1_WHITE))
        .library(P0, &[FOREST, ISLAND, PLAINS, SWAMP])
        .build();
    let izoni = s.find_on_battlefield(P0, &IZONI_CENTER_OF_THE_WEB).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let dogs: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Dog Token")
        .map(|o| o.id)
        .collect();
    let i = ability_index(&s, izoni, "Sacrifice four tokens");
    let sacrificing = |ids: &[ObjectId]| Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, izoni, i, vec![], sacrificing(&dogs[..3])).is_err(),
        "three tokens"
    );
    let mut with_a_card = dogs[..3].to_vec();
    with_a_card.push(cub);
    assert!(
        activate(&s, P0, izoni, i, vec![], sacrificing(&with_a_card)).is_err(),
        "a nontoken isn't a token"
    );
    let life = s.player(P0).life;
    let s = resolve_top(&activate(&s, P0, izoni, i, vec![], sacrificing(&dogs)).unwrap());
    let s = keep_all(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, life + 2);
    assert_eq!(tokens_named(&s, P0, "Dog Token"), 0);
}

/// Judith, Carnage Connoisseur: "Whenever you cast an instant or sorcery
/// spell, choose one — • That spell gains deathtouch and lifelink. • Create a
/// 2/2 red Imp creature token with 'When this token dies, it deals 2 damage to
/// each opponent.'"
#[test]
fn judith_gives_a_spell_deathtouch_and_lifelink_or_makes_an_imp() {
    let position = || {
        Scenario::new()
            .hand(P0, &[SHOCK, BEAR_CUB])
            .battlefield(P0, &[JUDITH_CARNAGE_CONNOISSEUR])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let s = position();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // Deathtouch and lifelink: 2 damage kills the 3/3 and gains 2.
    let cast_s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    assert!(
        matches!(cast_s.pending, Some(Decision::TriggerMode { .. })),
        "{:?}",
        cast_s.pending
    );
    let life = s.player(P0).life;
    let gained = resolve_all(&option(&cast_s, P0, 0));
    assert!(
        gained.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        "deathtouch"
    );
    assert_eq!(gained.player(P0).life, life + 2, "lifelink");

    // The Imp: dies for 2 damage to each opponent.
    let imp_s = resolve_all(&option(&cast_s, P0, 1));
    assert_eq!(tokens_named(&imp_s, P0, "Imp Token"), 1);
    assert!(
        imp_s.find_on_battlefield(P1, &HILL_GIANT).is_some(),
        "plain Shock"
    );
    assert_eq!(imp_s.object(giant).unwrap().damage, 2);
    assert_eq!(imp_s.player(P0).life, life);

    // A creature spell doesn't trigger it.
    let creature = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert!(creature.pending.is_none());
    assert_eq!(creature.stack.len(), 1);
}

/// Judith's Imp token: "When this token dies, it deals 2 damage to each
/// opponent." The dead token is the damage's source by last known information
/// (rules 603.10a / 608.2h).
#[test]
fn judiths_imp_deals_two_damage_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK, SHOCK])
        .battlefield(P0, &[JUDITH_CARNAGE_CONNOISSEUR])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_all(&option(&s, P0, 1));
    let imp = s
        .permanents()
        .find(|o| o.card.name == "Imp Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!(s.player(P1).life, 18);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(imp)],
        Payment::from_pool(),
    );
    let s = resolve_all(&option(&s, P0, 0));
    assert!(
        s.find_on_battlefield(P0, &JUDITH_CARNAGE_CONNOISSEUR)
            .is_some()
    );
    assert_eq!(tokens_named(&s, P0, "Imp Token"), 0);
    assert_eq!(s.player(P1).life, 16, "2 from the Imp");
}

/// The candidates of a pending "choose objects" decision.
fn object_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected an object choice, got {other:?}"),
    }
}

/// Kaya, Spirits' Justice: "Whenever one or more creatures you control
/// and/or creature cards in your graveyard are put into exile, you may choose
/// a creature card from among them. Until end of turn, target token you
/// control becomes a copy of it, except it has flying." Her own −2 exiles a
/// creature you control.
#[test]
fn kaya_copies_an_exiled_creature_onto_a_token() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[KAYA_SPIRITS_JUSTICE, BEAR_CUB])
            .permanent(P0, token_of(&mtg_engine::cards::token_ids::DOG_1_1_WHITE))
            .battlefield(P1, &[HILL_GIANT])
            .build()
    };
    let s = position();
    let kaya = s.find_on_battlefield(P0, &KAYA_SPIRITS_JUSTICE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let dog = s
        .permanents()
        .find(|o| o.card.name == "Dog Token")
        .map(|o| o.id)
        .unwrap();
    let i = ability_index(&s, kaya, "Exile target creature you control");
    assert!(
        activate(
            &s,
            P0,
            kaya,
            i,
            vec![Target::Object(giant), Target::Object(giant)],
            Payment::default()
        )
        .is_err(),
        "the first target is yours"
    );
    assert!(
        activate(
            &s,
            P0,
            kaya,
            i,
            vec![Target::Object(cub), Target::Object(cub)],
            Payment::default()
        )
        .is_err(),
        "the second target is an opponent's"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            kaya,
            i,
            vec![Target::Object(cub), Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.exile.len(), 2);
    // Only the creature you controlled triggers it: choose it, then the token.
    let s = choose_targets(&s, P0, vec![Target::Object(dog)]);
    let s = resolve_top(&s);
    let candidates = object_candidates(&s);
    assert_eq!(
        candidates.len(),
        1,
        "the Bear Cub, not the opponent's Giant"
    );
    let s = choose(&s, P0, candidates);
    assert_eq!(s.characteristics(dog).unwrap().name, "Bear Cub");
    assert!(s.has_keyword(dog, Keyword::Flying));
    assert_eq!((s.power(dog), s.toughness(dog)), (Some(2), Some(2)));

    // Declining the choice leaves the token alone.
    let s = position();
    let i = ability_index(&s, kaya, "Exile target creature you control");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            kaya,
            i,
            vec![Target::Object(cub), Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(dog)]));
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.characteristics(dog).unwrap().name, "Dog Token");

    // With no token to target, it doesn't trigger at all.
    let s = Scenario::new()
        .battlefield(P0, &[KAYA_SPIRITS_JUSTICE, BEAR_CUB])
        .build();
    let i = ability_index(&s, kaya_of(&s), "Exile target creature you control");
    let s = resolve_all(
        &activate(
            &s,
            P0,
            kaya_of(&s),
            i,
            vec![Target::Object(
                s.find_on_battlefield(P0, &BEAR_CUB).unwrap(),
            )],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.pending.is_none() && s.stack.is_empty());
}

fn kaya_of(s: &GameState) -> ObjectId {
    s.find_on_battlefield(P0, &KAYA_SPIRITS_JUSTICE).unwrap()
}

/// Kaya's +2: "Surveil 2, then exile a card from a graveyard." A creature
/// card exiled from your own graveyard triggers her first ability; one from an
/// opponent's graveyard doesn't.
#[test]
fn kaya_plus_two_exiles_from_a_graveyard_and_may_trigger_her_copy() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[KAYA_SPIRITS_JUSTICE])
            .permanent(P0, token_of(&mtg_engine::cards::token_ids::DOG_1_1_WHITE))
            .graveyard(P0, &[BEAR_CUB])
            .graveyard(P1, &[HILL_GIANT])
            .library(P0, &[FOREST, ISLAND, PLAINS])
            .build()
    };
    let s = position();
    let kaya = kaya_of(&s);
    let own = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let dog = s
        .permanents()
        .find(|o| o.card.name == "Dog Token")
        .map(|o| o.id)
        .unwrap();
    let plus_two = |s: &GameState| {
        let i = ability_index(s, kaya, "Surveil 2");
        let s = resolve_top(&activate(s, P0, kaya, i, vec![], Payment::default()).unwrap());
        keep_all(&s)
    };
    assert_eq!(
        position()
            .object(kaya)
            .unwrap()
            .counter(&CounterKind::Loyalty),
        3
    );

    // Your own graveyard's creature card: she triggers.
    let asked = plus_two(&s);
    assert_eq!(object_candidates(&asked).len(), 2, "either graveyard");
    let exiled = choose(&asked, P0, vec![own]);
    assert_eq!(
        exiled.object(kaya).unwrap().counter(&CounterKind::Loyalty),
        5
    );
    let exiled = resolve_top(&choose_targets(&exiled, P0, vec![Target::Object(dog)]));
    let exiled = choose(&exiled, P0, object_candidates(&exiled));
    assert_eq!(exiled.characteristics(dog).unwrap().name, "Bear Cub");

    // An opponent's graveyard doesn't.
    let theirs_s = choose(&asked, P0, vec![theirs]);
    assert!(theirs_s.pending.is_none() && theirs_s.stack.is_empty());
    assert!(theirs_s.find_in_graveyard(P1, &HILL_GIANT).is_none());
}

/// Kaya's +1: "Create a 1/1 white and black Spirit creature token with
/// flying."
#[test]
fn kaya_plus_one_makes_a_spirit() {
    let s = Scenario::new()
        .battlefield(P0, &[KAYA_SPIRITS_JUSTICE])
        .build();
    let kaya = kaya_of(&s);
    let i = ability_index(&s, kaya, "Create a 1/1 white and black Spirit");
    let s = resolve_top(&activate(&s, P0, kaya, i, vec![], Payment::default()).unwrap());
    assert_eq!(tokens_named(&s, P0, "Spirit Token"), 1);
    assert_eq!(s.object(kaya).unwrap().counter(&CounterKind::Loyalty), 4);
    let spirit = s
        .permanents()
        .find(|o| o.card.name == "Spirit Token")
        .map(|o| o.id)
        .unwrap();
    assert!(s.has_keyword(spirit, Keyword::Flying));
}

/// Kellan, Inquisitive Prodigy: "Flying, vigilance" and "Whenever Kellan
/// attacks, destroy up to one target artifact. If you controlled that
/// permanent, draw a card."
#[test]
fn kellan_destroys_an_artifact_and_draws_if_it_was_yours() {
    let position = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[KELLAN_INQUISITIVE_PRODIGY_TAIL_THE_SUSPECT, WRENCH])
            .battlefield(P1, &[CRYPTEX])
            .library(P0, &[FOREST, ISLAND])
            .build()
    };
    let s = position();
    let kellan = s
        .find_on_battlefield(P0, &KELLAN_INQUISITIVE_PRODIGY_TAIL_THE_SUSPECT)
        .unwrap();
    let wrench = s.find_on_battlefield(P0, &WRENCH).unwrap();
    let cryptex = s.find_on_battlefield(P1, &CRYPTEX).unwrap();
    assert!(s.has_keyword(kellan, Keyword::Flying));
    assert!(s.has_keyword(kellan, Keyword::Vigilance));

    let attacked = attack(&s, P0, &[kellan], P1);
    assert!(
        apply(
            &attacked,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(kellan)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an artifact only"
    );
    let own = resolve_all(&choose_targets(&attacked, P0, vec![Target::Object(wrench)]));
    assert!(own.find_on_battlefield(P0, &WRENCH).is_none());
    assert_eq!(own.player(P0).hand.len(), 1, "you controlled it: draw");
    let theirs = resolve_all(&choose_targets(
        &attacked,
        P0,
        vec![Target::Object(cryptex)],
    ));
    assert!(theirs.find_on_battlefield(P1, &CRYPTEX).is_none());
    assert_eq!(theirs.player(P0).hand.len(), 0, "an opponent's: no card");
    let none = resolve_all(&choose_targets(&attacked, P0, vec![]));
    assert!(none.find_on_battlefield(P0, &WRENCH).is_some());
    assert_eq!(none.player(P0).hand.len(), 0);
}

/// Tail the Suspect (Kellan's Adventure): "Investigate. You may play an
/// additional land this turn." Then Kellan may be cast from exile.
#[test]
fn tail_the_suspect_investigates_gives_a_land_drop_and_leaves_kellan_castable() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                KELLAN_INQUISITIVE_PRODIGY_TAIL_THE_SUSPECT,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s
        .find_in_hand(P0, &KELLAN_INQUISITIVE_PRODIGY_TAIL_THE_SUSPECT)
        .unwrap();
    let s = resolve_all(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(clues(&s, P0), 1);
    let s = play_land(&s, P0, &FOREST);
    let s = play_land(&s, P0, &FOREST);
    let third = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, third).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "one additional land only"
    );
    // The creature, from exile.
    let kellan = exiled(&s, &KELLAN_INQUISITIVE_PRODIGY_TAIL_THE_SUSPECT);
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 1)
        .add_to(&s);
    let s = resolve_all(&cast_from(&s, P0, kellan, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &KELLAN_INQUISITIVE_PRODIGY_TAIL_THE_SUSPECT)
            .is_some()
    );
}

/// Kraul Whipcracker: "Reach" and "When this creature enters, destroy target
/// token an opponent controls."
#[test]
fn kraul_whipcracker_destroys_an_opponents_token() {
    let s = Scenario::new()
        .hand(P0, &[KRAUL_WHIPCRACKER])
        .permanent(P0, token_of(&mtg_engine::cards::token_ids::DOG_1_1_WHITE))
        .permanent(P1, token_of(&mtg_engine::cards::token_ids::DOG_1_1_WHITE))
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let own = s
        .permanents()
        .find(|o| o.card.name == "Dog Token" && o.controller == P0)
        .map(|o| o.id)
        .unwrap();
    let theirs = s
        .permanents()
        .find(|o| o.card.name == "Dog Token" && o.controller == P1)
        .map(|o| o.id)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KRAUL_WHIPCRACKER,
        vec![],
        Payment::from_pool(),
    ));
    let refused = |t: ObjectId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(t)],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(refused(cub), "a token");
    assert!(refused(own), "an opponent's");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(theirs)]));
    assert!(s.object(theirs).is_none());
    assert!(s.object(own).is_some());
    let whip = s.find_on_battlefield(P0, &KRAUL_WHIPCRACKER).unwrap();
    assert!(s.has_keyword(whip, Keyword::Reach));
}

/// Kylox, Visionary Inventor: "Menace, ward {2}, haste" and "Whenever Kylox
/// attacks, sacrifice any number of other creatures, then exile the top X
/// cards of your library, where X is their total power. You may cast any
/// number of instant and/or sorcery spells from among the exiled cards
/// without paying their mana costs."
#[test]
fn kylox_sacrifices_creatures_to_exile_that_many_cards_and_casts_spells() {
    let position = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[KYLOX_VISIONARY_INVENTOR, BEAR_CUB, HILL_GIANT])
            .library(
                P0,
                &[SHOCK, FOREST, ISLAND, PLAINS, SWAMP, MOUNTAIN, FOREST],
            )
            .build()
    };
    let s = position();
    let kylox = s
        .find_on_battlefield(P0, &KYLOX_VISIONARY_INVENTOR)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(kylox, Keyword::Menace));
    assert!(s.has_keyword(kylox, Keyword::Haste));
    let asked = resolve_top(&attack(&s, P0, &[kylox], P1));
    let candidates = object_candidates(&asked);
    assert!(!candidates.contains(&kylox), "other creatures");
    assert_eq!(candidates.len(), 2);

    // Both sacrificed: X = 2 + 3 = 5, and Shock is castable for free.
    let both = choose(&asked, P0, vec![cub, giant]);
    assert!(both.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(both.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert_eq!(both.exile.len(), 5, "the top five");
    assert_eq!(both.player(P0).library.len(), 2);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastAnyOf { cards, .. },
        ..
    }) = &both.pending
    else {
        panic!("expected a cast choice, got {:?}", both.pending);
    };
    assert_eq!(cards.len(), 1, "only the instant, not the lands");
    let shock = cards[0];
    let cast_s = act(
        &both,
        GameAction::cast(P0, shock)
            .targets(vec![Target::Player(P1)])
            .payment(Payment {
                alternative: Some(AlternativeCost::WithoutPayingManaCost),
                ..Payment::default()
            })
            .build(),
    );
    let done = resolve_all(&cast_s);
    assert_eq!(done.player(P1).life, 18);

    // One sacrificed: X = 2, exiling Shock and a Forest.
    let one = choose(&asked, P0, vec![cub]);
    assert_eq!(one.exile.len(), 2);
    assert!(one.find_on_battlefield(P0, &HILL_GIANT).is_some());

    // None sacrificed: X = 0, nothing is exiled.
    let none = choose(&asked, P0, vec![]);
    assert!(none.exile.is_empty());
    assert!(none.pending.is_none());
    assert_eq!(none.player(P0).library.len(), 7);
}

/// Kylox's ward {2}: an opponent's spell that targets it needs {2} more.
#[test]
fn kylox_has_ward_two() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KYLOX_VISIONARY_INVENTOR])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let kylox = s
        .find_on_battlefield(P0, &KYLOX_VISIONARY_INVENTOR)
        .unwrap();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(kylox)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the spell and the ward trigger");
}

/// Lazav, Wearer of Faces: "Whenever Lazav attacks, exile target card from a
/// graveyard, then investigate." and "Whenever you sacrifice a Clue, you may
/// have Lazav become a copy of a creature card exiled with it until end of
/// turn."
#[test]
fn lazav_exiles_a_card_and_copies_an_exiled_creature_when_a_clue_is_sacrificed() {
    let position = |graveyard: OracleId| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[LAZAV_WEARER_OF_FACES])
            .graveyard(P1, &[graveyard])
            .library(P0, &[FOREST, ISLAND])
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let attack_and_exile = |s: &GameState| {
        let lazav = s.find_on_battlefield(P0, &LAZAV_WEARER_OF_FACES).unwrap();
        let card = s.player(P1).graveyard[0];
        let s = attack(s, P0, &[lazav], P1);
        resolve_all(&choose_targets(&s, P0, vec![Target::Object(card)]))
    };
    let sacrifice_clue = |s: &GameState| {
        let clue = s
            .permanents()
            .find(|o| o.card.has_subtype("Clue"))
            .map(|o| o.id)
            .unwrap();
        let i = ability_index(s, clue, "Draw a card");
        resolve_top(&activate(s, P0, clue, i, vec![], Payment::from_pool()).unwrap())
    };

    let s = position(HILL_GIANT);
    let lazav = s.find_on_battlefield(P0, &LAZAV_WEARER_OF_FACES).unwrap();
    let s = attack_and_exile(&s);
    assert!(s.player(P1).graveyard.is_empty(), "exiled");
    assert_eq!(clues(&s, P0), 1);
    let sacrificed = sacrifice_clue(&s);
    // The trigger is on top: yes, Lazav becomes the Giant.
    let yes = resolve_all(&option(&sacrificed, P0, 1));
    assert_eq!(yes.characteristics(lazav).unwrap().name, "Hill Giant");
    assert_eq!((yes.power(lazav), yes.toughness(lazav)), (Some(3), Some(3)));
    // No: it stays Lazav.
    let no = resolve_all(&option(&sacrificed, P0, 0));
    assert_eq!(
        no.characteristics(lazav).unwrap().name,
        "Lazav, Wearer of Faces"
    );
    // It lasts until end of turn.
    let later = advance_until(&yes, |s| s.turn.step == Step::End);
    assert_eq!(
        later.characteristics(lazav).unwrap().name,
        "Hill Giant",
        "still this turn"
    );

    // A noncreature card exiled: nothing to copy, and no question.
    let s = attack_and_exile(&position(SHOCK));
    let sacrificed = resolve_all(&sacrifice_clue(&s));
    assert!(sacrificed.pending.is_none());
    assert_eq!(
        sacrificed.characteristics(lazav).unwrap().name,
        "Lazav, Wearer of Faces"
    );
}

/// Leyline of the Guildpact: "If this card is in your opening hand, you may
/// begin the game with it on the battlefield.", "Each nonland permanent you
/// control is all colors." and "Lands you control are every basic land type
/// in addition to their other types."
#[test]
fn leyline_of_the_guildpact_makes_permanents_five_colors_and_lands_every_type() {
    let s = Scenario::new()
        .battlefield(P0, &[LEYLINE_OF_THE_GUILDPACT, FOREST, GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST, BEAR_CUB])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let leyline = s
        .find_on_battlefield(P0, &LEYLINE_OF_THE_GUILDPACT)
        .unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let their_forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let their_cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(s.characteristics(bears).unwrap().colors.len(), 5);
    assert_eq!(s.characteristics(leyline).unwrap().colors.len(), 5);
    assert!(
        s.characteristics(forest).unwrap().colors.is_empty(),
        "a land"
    );
    assert_eq!(s.characteristics(their_cub).unwrap().colors.len(), 1);
    for t in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
        assert!(s.characteristics(forest).unwrap().has_subtype(t), "{t}");
        assert_eq!(
            s.characteristics(their_forest).unwrap().has_subtype(t),
            t == "Forest",
            "an opponent's land: {t}"
        );
    }
    // Each basic land type's mana ability (rule 305.7).
    let mut produced = std::collections::HashSet::new();
    for i in 0..s.abilities_of(forest).len() {
        if let Ok(tapped) = activate(&s, P0, forest, i, vec![], Payment::default()) {
            for m in [
                ManaType::White,
                ManaType::Blue,
                ManaType::Black,
                ManaType::Red,
                ManaType::Green,
            ] {
                if tapped.player(P0).mana_pool.get(m) > 0 {
                    produced.insert(m);
                }
            }
        }
    }
    assert_eq!(produced.len(), 5, "{produced:?}");
}

#[test]
fn leyline_of_the_guildpact_begins_the_game_on_the_battlefield() {
    let mut deck0: Vec<OracleId> = vec![LEYLINE_OF_THE_GUILDPACT];
    deck0.extend(vec![FOREST; 20]);
    let g = Game::new(&deck0, &[FOREST; 20]);
    let leyline = g.hand(P0, &LEYLINE_OF_THE_GUILDPACT);
    let s = choose(&g.s, P0, vec![leyline]);
    assert!(
        s.find_on_battlefield(P0, &LEYLINE_OF_THE_GUILDPACT)
            .is_some()
    );
}

/// Answers a trigger's target decision when the engine asks for one.
fn trigger_targets(s: &GameState, player: PlayerId, targets: Vec<Target>) -> GameState {
    match &s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(s, player, targets),
        _ => s.clone(),
    }
}

/// A test instant: "Draw N cards." ({0})
fn draw_spell(id: &str, n: i32) -> CardDefinition {
    CardDefinition::instant(OracleId::new(id), id, "{0}").spell(vec![], Effect::draw(n))
}

/// Drag the Canal: "Create a 2/2 white and blue Detective creature token. If
/// a creature died this turn, you gain 2 life, surveil 2, then investigate."
#[test]
fn drag_the_canal_makes_a_detective_and_rewards_a_death_this_turn() {
    let setup = |died: bool| {
        Scenario::new()
            .hand(P0, &[DRAG_THE_CANAL])
            .library(P0, &[ISLAND, SWAMP, FOREST])
            .creature_died_this_turn(died)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    let s = resolve_top(&cast(
        &setup(false),
        P0,
        &DRAG_THE_CANAL,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&s, P0, "Detective Token"), 1);
    let detective = s
        .permanents()
        .find(|o| o.card.name == "Detective Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!(
        (s.power(detective), s.toughness(detective)),
        (Some(2), Some(2))
    );
    assert_eq!(clues(&s, P0), 0, "nothing died this turn");
    assert_eq!(s.player(P0).life, 20);
    assert!(s.pending.is_none());

    let s = resolve_top(&cast(
        &setup(true),
        P0,
        &DRAG_THE_CANAL,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&s, P0, "Detective Token"), 1);
    assert_eq!(s.player(P0).life, 22);
    let s = keep_all(&s);
    assert_eq!(clues(&s, P0), 1);
}

/// Lightning Helix: "Lightning Helix deals 3 damage to any target and you
/// gain 3 life."
#[test]
fn lightning_helix_deals_three_damage_and_gains_three_life() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_HELIX])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let hit_player = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_HELIX,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(hit_player.player(P1).life, 17);
    assert_eq!(hit_player.player(P0).life, 23);
    let hit_creature = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_HELIX,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(hit_creature.object(bears).is_none());
    assert_eq!(hit_creature.player(P0).life, 23);
    // It needs a target.
    assert!(try_cast(&s, P0, &LIGHTNING_HELIX, vec![], Payment::from_pool()).is_err());
}

/// Meddling Youths: "Haste" and "Whenever you attack with three or more
/// creatures, investigate."
#[test]
fn meddling_youths_investigates_when_attacking_with_three() {
    let s = Scenario::new()
        .battlefield(P0, &[MEDDLING_YOUTHS, BEAR_CUB, GRIZZLY_BEARS, HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let ids: Vec<ObjectId> = [MEDDLING_YOUTHS, BEAR_CUB, GRIZZLY_BEARS, HILL_GIANT]
        .iter()
        .map(|c| s.find_on_battlefield(P0, c).unwrap())
        .collect();
    assert!(s.has_keyword(ids[0], Keyword::Haste));
    let three = resolve_all(&attack(&s, P0, &ids[..3], P1));
    assert_eq!(clues(&three, P0), 1);
    // Two attackers: no trigger.
    let two = attack(&s, P0, &ids[..2], P1);
    assert!(two.stack.is_empty());
    assert_eq!(clues(&two, P0), 0);
    // An opponent attacking with three doesn't trigger it.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MEDDLING_YOUTHS])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS, HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let theirs: Vec<ObjectId> = [BEAR_CUB, GRIZZLY_BEARS, HILL_GIANT]
        .iter()
        .map(|c| s.find_on_battlefield(P1, c).unwrap())
        .collect();
    let s = attack(&s, P1, &theirs, P0);
    assert!(s.stack.is_empty());
}

/// No More Lies: "Counter target spell unless its controller pays {3}. If
/// that spell is countered this way, exile it instead of putting it into its
/// owner's graveyard."
#[test]
fn no_more_lies_counters_and_exiles_unless_its_controller_pays_three() {
    let setup = |spare: u32| {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1 + spare)
            .hand(P0, &[NO_MORE_LIES])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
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
        resolve_top(&cast(
            &s,
            P0,
            &NO_MORE_LIES,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        ))
    };
    // Pays {3}: the Bolt resolves.
    let s = setup(3);
    let paid = resolve_top(&pay(&s, P1, Some(Payment::from_pool())));
    assert_eq!(paid.player(P0).life, 17);
    // Declines: countered and exiled, not in the graveyard.
    let declined = pay(&s, P1, None);
    assert_eq!(declined.player(P0).life, 20);
    assert!(declined.find_in_graveyard(P1, &LIGHTNING_BOLT).is_none());
    exiled(&declined, &LIGHTNING_BOLT);
    // Can't pay {3} with two mana left: countered.
    let s = setup(2);
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        pay(&s, P1, None)
    } else {
        s
    };
    assert_eq!(s.player(P0).life, 20);
    exiled(&s, &LIGHTNING_BOLT);
}

/// Private Eye: "Other Detectives you control get +1/+1." and "Whenever you
/// draw your second card each turn, target Detective can't be blocked this
/// turn."
#[test]
fn private_eye_pumps_other_detectives_and_makes_one_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[PRIVATE_EYE, MEDDLING_YOUTHS, BEAR_CUB])
        .battlefield(P1, &[MEDDLING_YOUTHS])
        .card_in_hand(P0, draw_spell("draw-two", 2))
        .card_in_hand(P0, draw_spell("draw-one", 1))
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .build();
    let eye = s.find_on_battlefield(P0, &PRIVATE_EYE).unwrap();
    let youths = s.find_on_battlefield(P0, &MEDDLING_YOUTHS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &MEDDLING_YOUTHS).unwrap();
    assert_eq!((s.power(eye), s.toughness(eye)), (Some(3), Some(3)));
    assert_eq!((s.power(youths), s.toughness(youths)), (Some(5), Some(6)));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(2)));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(4), Some(5)));

    // One card: no trigger. A second draw this turn: the trigger.
    let one = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("draw-one"),
        vec![],
        Payment::from_pool(),
    ));
    assert!(one.stack.is_empty() && one.pending.is_none());
    let s = resolve_top(&cast(
        &one,
        P0,
        &OracleId::new("draw-two"),
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // A Bear isn't a Detective.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // Any Detective: an opponent's is a legal target.
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(theirs)]));
    assert!(s.cant_be_blocked(theirs));
    assert!(!s.cant_be_blocked(youths));
}

/// Rakdos, Patron of Chaos: "Flying, trample" and "At the beginning of your
/// end step, target opponent may sacrifice two nonland, nontoken permanents
/// of their choice. If they don't, you draw two cards."
#[test]
fn rakdos_patron_of_chaos_makes_the_opponent_sacrifice_or_draws() {
    let setup = |theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[RAKDOS_PATRON_OF_CHAOS])
            .battlefield(P1, theirs)
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .build();
        let rakdos = s.find_on_battlefield(P0, &RAKDOS_PATRON_OF_CHAOS).unwrap();
        assert!(s.has_keyword(rakdos, Keyword::Flying));
        assert!(s.has_keyword(rakdos, Keyword::Trample));
        let s = advance_until(&s, |s| {
            s.turn.step == Step::End && (s.pending.is_some() || !s.stack.is_empty())
        });
        resolve_top(&trigger_targets(&s, P0, vec![Target::Player(P1)]))
    };
    let hand = |s: &GameState| s.player(P0).hand.len();
    // They sacrifice two nonland permanents: no cards.
    let s = setup(&[BEAR_CUB, GRIZZLY_BEARS, FOREST]);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    // A land isn't a legal sacrifice.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![bear, forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let paid = choose(&s, P1, vec![bear, bears]);
    assert!(paid.object(bear).is_none() && paid.object(bears).is_none());
    assert_eq!(hand(&paid), 0);
    // They decline: Rakdos's controller draws two.
    let declined = choose(&s, P1, vec![]);
    assert!(declined.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert_eq!(hand(&declined), 2);
    // Only one nonland permanent (and a land): they can't pay.
    let s = setup(&[BEAR_CUB, FOREST]);
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        choose(&s, P1, vec![])
    } else {
        s
    };
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert_eq!(hand(&s), 2);
}

/// Rakish Scoundrel: "Deathtouch", "When this creature enters or is turned
/// face up, target creature gains indestructible until end of turn." and
/// "Disguise {4}{B/G}{B/G}".
#[test]
fn rakish_scoundrel_gives_indestructible_entering_or_turned_face_up() {
    let s = Scenario::new()
        .hand(P0, &[RAKISH_SCOUNDREL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAKISH_SCOUNDREL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&trigger_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    let scoundrel = s.find_on_battlefield(P0, &RAKISH_SCOUNDREL).unwrap();
    assert!(s.has_keyword(scoundrel, Keyword::Deathtouch));

    // Cast face down it has no abilities; turned face up, the trigger.
    let s = Scenario::new()
        .hand(P0, &[RAKISH_SCOUNDREL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 9)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let (s, id) = cast_face_down(&s, &RAKISH_SCOUNDREL);
    assert!(s.stack.is_empty() && s.pending.is_none());
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(disguise()).build(),
    );
    let s = resolve_top(&trigger_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
}

/// Riftburst Hellion: "Reach" and "Disguise {4}{R/G}{R/G}".
#[test]
fn riftburst_hellion_is_a_big_reach_creature_when_turned_face_up() {
    let s = Scenario::new()
        .hand(P0, &[RIFTBURST_HELLION])
        .mana(P0, ManaType::Red, 9)
        .build();
    let (s, id) = cast_face_down(&s, &RIFTBURST_HELLION);
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    assert!(!s.has_keyword(id, Keyword::Reach));
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(disguise()).build(),
    );
    assert_eq!((s.power(id), s.toughness(id)), (Some(6), Some(7)));
    assert!(s.has_keyword(id, Keyword::Reach));
    // Turning it face up costs {4}{R/G}{R/G}: nothing is left to do it again.
    assert!(s.object(id).is_some_and(|o| !o.face_down));
}

/// Sanguine Savior: "Flying, lifelink", "Disguise {W/B}{W/B}" and "When this
/// creature is turned face up, another target creature you control gains
/// lifelink until end of turn."
#[test]
fn sanguine_savior_gives_another_creature_lifelink_when_turned_face_up() {
    let s = Scenario::new()
        .hand(P0, &[SANGUINE_SAVIOR])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let (s, id) = cast_face_down(&s, &SANGUINE_SAVIOR);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(disguise()).build(),
    );
    assert!(s.has_keyword(id, Keyword::Flying) && s.has_keyword(id, Keyword::Lifelink));
    // Another creature you control: not itself, not an opponent's.
    for illegal in [id, bears] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(illegal)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.has_keyword(bear, Keyword::Lifelink));
    assert!(!s.has_keyword(bears, Keyword::Lifelink));
}

/// Shady Informant: "When this creature dies, it deals 2 damage to any
/// target." and "Disguise {2}{B/R}{B/R}". Face down it has no ability.
#[test]
fn shady_informant_deals_two_damage_when_it_dies_face_up_only() {
    let s = Scenario::new()
        .battlefield(P0, &[SHADY_INFORMANT])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let informant = s.find_on_battlefield(P0, &SHADY_INFORMANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(informant)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&trigger_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);

    // Face down: a plain 2/2 that dies without the ability.
    let s = Scenario::new()
        .hand(P0, &[SHADY_INFORMANT, SHOCK])
        .mana(P0, ManaType::Red, 4)
        .build();
    let (s, id) = cast_face_down(&s, &SHADY_INFORMANT);
    let s = resolve_all(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(id)],
        Payment::from_pool(),
    ));
    assert!(s.object(id).is_none());
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).life, 20);
}

/// Sumala Sentry: "Reach" and "Whenever a face-down permanent you control is
/// turned face up, put a +1/+1 counter on it and a +1/+1 counter on this
/// creature."
#[test]
fn sumala_sentry_grows_with_a_permanent_turned_face_up() {
    let s = Scenario::new()
        .battlefield(P0, &[SUMALA_SENTRY])
        .hand(P0, &[DEFENESTRATED_PHANTOM])
        .mana(P0, ManaType::White, 8)
        .build();
    let sentry = s.find_on_battlefield(P0, &SUMALA_SENTRY).unwrap();
    assert!(s.has_keyword(sentry, Keyword::Reach));
    let (s, id) = cast_face_down(&s, &DEFENESTRATED_PHANTOM);
    assert!(s.stack.is_empty(), "entering face down isn't turning up");
    let s = resolve_all(&act(
        &s,
        GameAction::turn_face_up(P0, id).payment(disguise()).build(),
    ));
    let counters = |o: ObjectId| s.object(o).unwrap().counter(&CounterKind::PlusOnePlusOne);
    assert_eq!(counters(id), 1);
    assert_eq!(counters(sentry), 1);
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(4)));
    assert_eq!((s.power(sentry), s.toughness(sentry)), (Some(2), Some(4)));

    // Cast face up, nothing is turned face up.
    let s = Scenario::new()
        .battlefield(P0, &[SUMALA_SENTRY])
        .hand(P0, &[DEFENESTRATED_PHANTOM])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &DEFENESTRATED_PHANTOM,
        vec![],
        Payment::from_pool(),
    ));
    let sentry = s.find_on_battlefield(P0, &SUMALA_SENTRY).unwrap();
    assert_eq!(
        s.object(sentry)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Undercover Crocodelf: "Whenever this creature deals combat damage to a
/// player, investigate." and "Disguise {3}{G/U}{G/U}".
#[test]
fn undercover_crocodelf_investigates_when_it_connects() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[UNDERCOVER_CROCODELF])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build()
    };
    let s = setup();
    let croc = s.find_on_battlefield(P0, &UNDERCOVER_CROCODELF).unwrap();
    let s = resolve_all(&hit_unblocked(&s, croc));
    assert_eq!(clues(&s, P0), 1);
    assert_eq!(s.player(P1).life, 15);

    // Blocked, it deals its damage to the blocker: no Clue.
    let s = setup();
    let croc = s.find_on_battlefield(P0, &UNDERCOVER_CROCODELF).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[croc], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bears, croc);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(clues(&s, P0), 0);
    assert_eq!(s.player(P1).life, 20);
}

/// Wispdrinker Vampire: "Flying", "Whenever another creature you control
/// with power 2 or less enters, each opponent loses 1 life and you gain 1
/// life." and "{5}{W}{B}: Creatures you control with power 2 or less gain
/// deathtouch and lifelink until end of turn."
#[test]
fn wispdrinker_vampire_drains_for_small_creatures_and_grants_keywords() {
    // It doesn't trigger for itself.
    let s = Scenario::new()
        .hand(P0, &[WISPDRINKER_VAMPIRE])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &WISPDRINKER_VAMPIRE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 20);

    let s = Scenario::new()
        .battlefield(P0, &[WISPDRINKER_VAMPIRE, BEAR_CUB, HILL_GIANT])
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 4)
        .build();
    // A power 3 creature entering doesn't trigger it.
    let s = resolve_all(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 20);
    // A power 2 creature does.
    let s = resolve_all(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);

    let vampire = s.find_on_battlefield(P0, &WISPDRINKER_VAMPIRE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::Green, 2)
        .add_to(&s);
    let index = ability_index(&s, vampire, "deathtouch and lifelink");
    let s = resolve_top(&activate(&s, P0, vampire, index, vec![], Payment::from_pool()).unwrap());
    for small in [vampire, bear] {
        assert!(s.has_keyword(small, Keyword::Deathtouch));
        assert!(s.has_keyword(small, Keyword::Lifelink));
    }
    assert!(!s.has_keyword(giant, Keyword::Deathtouch));
    // Creatures that arrive later don't get it (611.2c).
    let s = resolve_all(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let late = *s.battlefield.last().unwrap();
    assert!(!s.has_keyword(late, Keyword::Deathtouch));
}

/// Warleader's Call: "Creatures you control get +1/+1." and "Whenever a
/// creature you control enters, this enchantment deals 1 damage to each
/// opponent."
#[test]
fn warleaders_call_pumps_and_pings_for_your_creatures_only() {
    let s = Scenario::new()
        .battlefield(P0, &[WARLEADERS_CALL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_all(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.player(P1).life, 19);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(2), Some(2)));

    // An opponent's creature entering doesn't ping.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[WARLEADERS_CALL])
        .hand(P1, &[BEAR_CUB])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = resolve_all(&cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, 20);
}

/// Trostani, Three Whispers: "{1}{G}: Target creature gains deathtouch until
/// end of turn.", "{G/W}: Target creature gains vigilance until end of turn."
/// and "{2}{W}: Target creature gains double strike until end of turn."
#[test]
fn trostani_three_whispers_grants_three_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[TROSTANI_THREE_WHISPERS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::White, 3)
        .build();
    let trostani = s.find_on_battlefield(P0, &TROSTANI_THREE_WHISPERS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let grant = |s: &GameState, fragment: &str| {
        let index = ability_index(s, trostani, fragment);
        resolve_top(
            &activate(
                s,
                P0,
                trostani,
                index,
                vec![Target::Object(bears)],
                Payment::from_pool(),
            )
            .unwrap(),
        )
    };
    let s = grant(&s, "deathtouch");
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    let s = grant(&s, "vigilance");
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    let s = grant(&s, "double strike");
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
    // Each needs a target.
    let index = ability_index(&s, trostani, "vigilance");
    assert!(activate(&s, P0, trostani, index, vec![], Payment::from_pool()).is_err());
}

/// Voja, Jaws of the Conclave: "Vigilance, trample, ward {3}" and "Whenever
/// Voja attacks, put X +1/+1 counters on each creature you control, where X
/// is the number of Elves you control. Draw a card for each Wolf you
/// control."
#[test]
fn voja_counts_elves_and_wolves_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                VOJA_JAWS_OF_THE_CONCLAVE,
                LLANOWAR_ELVES,
                ARBOR_ELF,
                AMBUSH_WOLF,
                BEAR_CUB,
            ],
        )
        .battlefield(P1, &[LLANOWAR_ELVES])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .step(Step::DeclareAttackers)
        .build();
    let voja = s
        .find_on_battlefield(P0, &VOJA_JAWS_OF_THE_CONCLAVE)
        .unwrap();
    assert!(s.has_keyword(voja, Keyword::Vigilance));
    assert!(s.has_keyword(voja, Keyword::Trample));
    let hand = s.player(P0).hand.len();
    let s = resolve_all(&attack(&s, P0, &[voja], P1));
    // Two Elves of yours (not the opponent's): two counters on each
    // creature; two Wolves (Voja and the Ambush Wolf): two cards.
    for card in [
        VOJA_JAWS_OF_THE_CONCLAVE,
        LLANOWAR_ELVES,
        ARBOR_ELF,
        AMBUSH_WOLF,
        BEAR_CUB,
    ] {
        let id = s.find_on_battlefield(P0, &card).unwrap();
        assert_eq!(
            s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
            2
        );
    }
    let theirs = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    assert_eq!(
        s.object(theirs)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    assert_eq!(s.player(P0).hand.len(), hand + 2);
    assert_eq!(s.power(voja), Some(7));

    // Ward {3}: an opponent targeting it triggers the ward.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VOJA_JAWS_OF_THE_CONCLAVE])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let voja = s
        .find_on_battlefield(P0, &VOJA_JAWS_OF_THE_CONCLAVE)
        .unwrap();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(voja)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "Shock and the ward trigger");
}

/// Soul Search: "Target opponent reveals their hand. You choose a nonland
/// card from it. Exile that card. If the card's mana value is 1 or less,
/// create a 1/1 white and black Spirit creature token with flying."
#[test]
fn soul_search_exiles_a_nonland_card_and_makes_a_spirit_for_a_cheap_one() {
    let setup = || {
        let s = Scenario::new()
            .hand(P0, &[SOUL_SEARCH])
            .hand(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES, FOREST])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Black, 1)
            .build();
        resolve_top(&cast(
            &s,
            P0,
            &SOUL_SEARCH,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ))
    };
    let s = setup();
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { .. },
            ..
        })
    ));
    // A land can't be chosen.
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // Mana value 1: exiled, and a Spirit.
    let elves = s.find_in_hand(P1, &LLANOWAR_ELVES).unwrap();
    let cheap = choose(&s, P0, vec![elves]);
    assert!(cheap.find_in_hand(P1, &LLANOWAR_ELVES).is_none());
    exiled(&cheap, &LLANOWAR_ELVES);
    assert_eq!(tokens_named(&cheap, P0, "Spirit Token"), 1);
    // Mana value 2: exiled, no Spirit.
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let dear = choose(&s, P0, vec![bears]);
    exiled(&dear, &GRIZZLY_BEARS);
    assert_eq!(tokens_named(&dear, P0, "Spirit Token"), 0);

    // Only lands in hand: nothing to exile, no Spirit.
    let s = Scenario::new()
        .hand(P0, &[SOUL_SEARCH])
        .hand(P1, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOUL_SEARCH,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert!(s.find_in_hand(P1, &FOREST).is_some());
    assert_eq!(tokens_named(&s, P0, "Spirit Token"), 0);
}

/// Treacherous Greed: "As an additional cost to cast this spell, sacrifice a
/// creature that dealt damage this turn. Draw three cards. Each opponent
/// loses 3 life and you gain 3 life."
#[test]
fn treacherous_greed_sacrifices_a_creature_that_dealt_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS, PLAINS, SWAMP, MOUNTAIN])
        .hand(P0, &[TREACHEROUS_GREED])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lands: Vec<ObjectId> = [PLAINS, SWAMP, MOUNTAIN]
        .iter()
        .map(|l| s.find_on_battlefield(P0, l).unwrap())
        .collect();
    let s = hit_unblocked(&s, bear);
    let payment = |sacrifice: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(sacrifice)],
        ..Payment::tap(&lands)
    };
    // The Grizzly Bears didn't deal damage this turn.
    assert!(try_cast(&s, P0, &TREACHEROUS_GREED, vec![], payment(bears)).is_err());
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&cast(&s, P0, &TREACHEROUS_GREED, vec![], payment(bear)));
    assert!(s.object(bear).is_none(), "sacrificed");
    assert_eq!(s.player(P0).hand.len(), hand - 1 + 3);
    assert_eq!(s.player(P1).life, 20 - 2 - 3);
    assert_eq!(s.player(P0).life, 23);

    // Without a creature that dealt damage it can't be cast.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[TREACHEROUS_GREED])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TREACHEROUS_GREED,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
}

/// Teysa, Opulent Oligarch: "Deathtouch", "At the beginning of your end
/// step, investigate for each opponent who lost life this turn." and
/// "Whenever a Clue you control is put into a graveyard from the battlefield,
/// create a 1/1 white and black Spirit creature token with flying. This
/// ability triggers only once each turn."
#[test]
fn teysa_investigates_for_life_lost_and_makes_spirits_from_clues() {
    let end_step = |s: &GameState| {
        resolve_all(&advance_until(s, |s| {
            s.turn.step == Step::End && !s.stack.is_empty()
        }))
    };
    // An opponent lost life this turn: one Clue.
    let s = Scenario::new()
        .battlefield(P0, &[TEYSA_OPULENT_OLIGARCH])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let teysa = s.find_on_battlefield(P0, &TEYSA_OPULENT_OLIGARCH).unwrap();
    assert!(s.has_keyword(teysa, Keyword::Deathtouch));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(clues(&end_step(&s), P0), 1);
    // Nobody lost life: the trigger does nothing.
    let s = Scenario::new()
        .battlefield(P0, &[TEYSA_OPULENT_OLIGARCH])
        .build();
    assert_eq!(clues(&end_step(&s), P0), 0);

    // A Clue (Wrench is one) put into a graveyard: a Spirit, once a turn.
    let s = Scenario::new()
        .battlefield(P0, &[TEYSA_OPULENT_OLIGARCH, WRENCH, WRENCH])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 4)
        .build();
    let wrenches: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id == Some(WRENCH))
        .map(|o| o.id)
        .collect();
    let index = ability_index(&s, wrenches[0], "Sacrifice this Equipment");
    let s =
        resolve_all(&activate(&s, P0, wrenches[0], index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(tokens_named(&s, P0, "Spirit Token"), 1);
    let s =
        resolve_all(&activate(&s, P0, wrenches[1], index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2, "both Wrenches drew a card");
    assert_eq!(
        tokens_named(&s, P0, "Spirit Token"),
        1,
        "only once each turn"
    );
}

/// Tin Street Gossip: "Vigilance" and "{T}: Add {R}{G}. Spend this mana only
/// to cast face-down spells or to turn creatures face up."
#[test]
fn tin_street_gossip_mana_is_for_face_down_spells_and_turning_up() {
    let s = Scenario::new()
        .battlefield(P0, &[TIN_STREET_GOSSIP])
        .hand(P0, &[RIFTBURST_HELLION, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let gossip = s.find_on_battlefield(P0, &TIN_STREET_GOSSIP).unwrap();
    assert!(s.has_keyword(gossip, Keyword::Vigilance));
    let ability = s
        .abilities_of(gossip)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .expect("the mana ability");
    let from_gossip = |alternative: Option<AlternativeCost>| Payment {
        alternative,
        mana_sources: vec![ManaSource::new(gossip, ability, None)],
        ..Payment::default()
    };
    // For a face-down spell ({3}): {R}{G} and the spare {R}.
    let hellion = s.find_in_hand(P0, &RIFTBURST_HELLION).unwrap();
    let down = resolve_top(&act(
        &s,
        GameAction::cast(P0, hellion)
            .payment(from_gossip(Some(AlternativeCost::Disguise)))
            .build(),
    ));
    let id = *down.battlefield.last().unwrap();
    assert!(down.object(id).unwrap().face_down);
    assert!(down.object(gossip).unwrap().tapped);
}

/// Tin Street Gossip's mana can't pay for a face-up spell (rule 106.6).
#[test]
fn tin_street_gossip_mana_cant_cast_a_face_up_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[TIN_STREET_GOSSIP])
        .hand(P0, &[BEAR_CUB])
        .build();
    let gossip = s.find_on_battlefield(P0, &TIN_STREET_GOSSIP).unwrap();
    let ability = s
        .abilities_of(gossip)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .expect("the mana ability");
    let payment = Payment {
        mana_sources: vec![ManaSource::new(gossip, ability, None)],
        ..Payment::default()
    };
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], payment).is_err());
}

/// Tin Street Gossip's mana also turns a creature face up.
#[test]
fn tin_street_gossip_mana_turns_a_creature_face_up() {
    let s = Scenario::new()
        .battlefield(P0, &[TIN_STREET_GOSSIP])
        .hand(P0, &[RIFTBURST_HELLION])
        .mana(P0, ManaType::Red, 3)
        .build();
    let gossip = s.find_on_battlefield(P0, &TIN_STREET_GOSSIP).unwrap();
    let ability = s
        .abilities_of(gossip)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .expect("the mana ability");
    let (s, id) = cast_face_down(&s, &RIFTBURST_HELLION);
    // {4}{R/G}{R/G}: the {R}{G} from the Gossip and four more.
    let s = Scenario::new().mana(P0, ManaType::Red, 4).add_to(&s);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(Payment {
                alternative: Some(AlternativeCost::Disguise),
                mana_sources: vec![ManaSource::new(gossip, ability, None)],
                ..Payment::default()
            })
            .build(),
    );
    assert!(!s.object(id).unwrap().face_down);
    assert!(s.object(gossip).unwrap().tapped);
}

/// Tolsimir, Midnight's Light: "Lifelink", "When Tolsimir enters, create
/// Voja Fenstalker, a legendary 5/5 green and white Wolf creature token with
/// trample." and "Whenever a Wolf you control attacks, if Tolsimir attacked
/// this combat, target creature an opponent controls blocks that Wolf this
/// combat if able."
#[test]
fn tolsimir_makes_voja_and_forces_a_block_on_an_attacking_wolf() {
    let s = Scenario::new()
        .hand(P0, &[TOLSIMIR_MIDNIGHTS_LIGHT])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &TOLSIMIR_MIDNIGHTS_LIGHT,
        vec![],
        Payment::from_pool(),
    ));
    let voja = s
        .permanents()
        .find(|o| o.card.name == "Voja Fenstalker")
        .map(|o| o.id)
        .expect("the Voja token");
    assert_eq!((s.power(voja), s.toughness(voja)), (Some(5), Some(5)));
    assert!(s.has_keyword(voja, Keyword::Trample));

    let setup = || {
        Scenario::new()
            .battlefield(P0, &[TOLSIMIR_MIDNIGHTS_LIGHT, AMBUSH_WOLF])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .step(Step::DeclareAttackers)
            .build()
    };
    let s = setup();
    let tolsimir = s
        .find_on_battlefield(P0, &TOLSIMIR_MIDNIGHTS_LIGHT)
        .unwrap();
    let wolf = s.find_on_battlefield(P0, &AMBUSH_WOLF).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // The Wolf alone: Tolsimir didn't attack, no trigger.
    let alone = attack(&s, P0, &[wolf], P1);
    assert!(alone.stack.is_empty() && alone.pending.is_none());
    // Both attack: the Grizzly Bears must block the Wolf.
    let s = attack(&s, P0, &[tolsimir, wolf], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // It must be a creature an opponent controls.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(wolf)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let declare = |blocks: Vec<BlockDeclaration>| {
        apply(
            &s,
            GameAction::declare_blockers(P1, blocks).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(vec![]).is_err(), "must block the Wolf if able");
    assert!(
        declare(vec![BlockDeclaration {
            blocker: bears,
            attacker: tolsimir
        }])
        .is_err(),
        "must block the Wolf, not Tolsimir"
    );
    // The Hill Giant is free to block anything or nothing.
    assert!(
        declare(vec![
            BlockDeclaration {
                blocker: bears,
                attacker: wolf
            },
            BlockDeclaration {
                blocker: giant,
                attacker: tolsimir
            }
        ])
        .is_ok()
    );
    assert!(
        declare(vec![BlockDeclaration {
            blocker: bears,
            attacker: wolf
        }])
        .is_ok()
    );
}

/// Tomik, Wielder of Law: "Affinity for planeswalkers", "Flying, vigilance"
/// and "Whenever an opponent attacks with creatures, if two or more of those
/// creatures are attacking you and/or planeswalkers you control, that
/// opponent loses 3 life and you draw a card."
#[test]
fn tomik_costs_less_with_planeswalkers_and_punishes_big_attacks() {
    // Affinity: one planeswalker makes it {W}{B}.
    let s = Scenario::new()
        .hand(P0, &[TOMIK_WIELDER_OF_LAW])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    assert!(try_cast(&s, P0, &TOMIK_WIELDER_OF_LAW, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .hand(P0, &[TOMIK_WIELDER_OF_LAW])
        .permanent(P0, test_jace())
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOMIK_WIELDER_OF_LAW,
        vec![],
        Payment::from_pool(),
    ));
    let tomik = s.find_on_battlefield(P0, &TOMIK_WIELDER_OF_LAW).unwrap();
    assert!(s.has_keyword(tomik, Keyword::Flying));
    assert!(s.has_keyword(tomik, Keyword::Vigilance));

    let setup = || {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[TOMIK_WIELDER_OF_LAW])
            .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
            .library(P0, &[ISLAND, ISLAND])
            .step(Step::DeclareAttackers)
            .build()
    };
    let s = setup();
    let attackers: Vec<ObjectId> = [BEAR_CUB, GRIZZLY_BEARS]
        .iter()
        .map(|c| s.find_on_battlefield(P1, c).unwrap())
        .collect();
    let hand = s.player(P0).hand.len();
    let two = resolve_all(&attack(&s, P1, &attackers, P0));
    assert_eq!(two.player(P1).life, 17);
    assert_eq!(two.player(P0).hand.len(), hand + 1);
    // One attacker: no trigger.
    let one = attack(&s, P1, &attackers[..1], P0);
    assert!(one.stack.is_empty());
    assert_eq!(one.player(P1).life, 20);
}

/// Melek, Reforged Researcher: "Melek's power and toughness are each equal
/// to twice the number of instant and sorcery cards in your graveyard." and
/// "The first instant or sorcery spell you cast each turn costs {3} less to
/// cast."
#[test]
fn melek_counts_your_spells_and_discounts_the_first_one_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[MELEK_REFORGED_RESEARCHER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .graveyard(P0, &[SHOCK, MURDER, BEAR_CUB])
        .graveyard(P1, &[SHOCK, SHOCK])
        .hand(P0, &[MURDER, MURDER])
        .mana(P0, ManaType::Black, 2)
        .build();
    let melek = s
        .find_on_battlefield(P0, &MELEK_REFORGED_RESEARCHER)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // Two of your instants and sorceries (not the opponent's): 4/4.
    assert_eq!((s.power(melek), s.toughness(melek)), (Some(4), Some(4)));
    // The first one costs {3} less: Murder for {B}{B}; the second costs
    // {1}{B}{B}.
    let first = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert_eq!(first.stack.len(), 1);
    let more = Scenario::new().mana(P0, ManaType::Black, 2).add_to(&first);
    let second = |s: &GameState| {
        try_cast(
            s,
            P0,
            &MURDER,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
    };
    assert!(second(&more).is_err());
    let more = Scenario::new().mana(P0, ManaType::Black, 1).add_to(&more);
    assert!(second(&more).is_ok());
    // A creature spell isn't discounted.
    let s2 = Scenario::new()
        .battlefield(P0, &[MELEK_REFORGED_RESEARCHER])
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .build();
    assert!(try_cast(&s2, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_err());
    // With no instants or sorceries in the graveyard it's 0/0 and dies.
    let s = Scenario::new()
        .battlefield(P0, &[MELEK_REFORGED_RESEARCHER])
        .graveyard(P1, &[SHOCK])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let melek = s
        .find_on_battlefield(P0, &MELEK_REFORGED_RESEARCHER)
        .unwrap();
    assert_eq!((s.power(melek), s.toughness(melek)), (Some(0), Some(0)));
}

/// Vannifar, Evolved Enigma: "At the beginning of combat on your turn, choose
/// one — • Cloak a card from your hand. • Put a +1/+1 counter on each
/// colorless creature you control."
#[test]
fn vannifar_cloaks_a_card_or_grows_colorless_creatures() {
    let setup = || {
        Scenario::new()
            .battlefield(
                P0,
                &[VANNIFAR_EVOLVED_ENIGMA, SANITATION_AUTOMATON, BEAR_CUB],
            )
            .battlefield(P1, &[SANITATION_AUTOMATON])
            .hand(P0, &[GRIZZLY_BEARS])
            .build()
    };
    let to_combat = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.step == Step::BeginningOfCombat && s.pending.is_some()
        })
    };
    // Mode 1: cloak a card from hand.
    let s = to_combat(&setup());
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let s = option(&s, P0, 0);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bears]);
    let cloaked = *s.battlefield.last().unwrap();
    let o = s.object(cloaked).unwrap();
    assert!(o.face_down && o.controller == P0);
    assert_eq!((s.power(cloaked), s.toughness(cloaked)), (Some(2), Some(2)));
    assert!(s.player(P0).hand.is_empty());

    // Mode 2: a counter on each colorless creature you control (not on
    // Vannifar, the Bear or the opponent's).
    let s = to_combat(&setup());
    let s = resolve_top(&option(&s, P0, 1));
    let counters = |s: &GameState, p: PlayerId, c: &OracleId| {
        let id = s.find_on_battlefield(p, c).unwrap();
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
    };
    assert_eq!(counters(&s, P0, &SANITATION_AUTOMATON), 1);
    assert_eq!(counters(&s, P0, &BEAR_CUB), 0);
    assert_eq!(counters(&s, P0, &VANNIFAR_EVOLVED_ENIGMA), 0);
    assert_eq!(counters(&s, P1, &SANITATION_AUTOMATON), 0);
}

/// A face-down creature is colorless: Vannifar's second mode grows it.
#[test]
fn vannifar_counts_a_face_down_creature_as_colorless() {
    let s = Scenario::new()
        .battlefield(P0, &[VANNIFAR_EVOLVED_ENIGMA])
        .hand(P0, &[DEFENESTRATED_PHANTOM])
        .mana(P0, ManaType::White, 3)
        .build();
    let (s, id) = cast_face_down(&s, &DEFENESTRATED_PHANTOM);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.pending.is_some()
    });
    let s = resolve_top(&option(&s, P0, 1));
    assert_eq!(
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
}

/// Worldsoul's Rage: "Worldsoul's Rage deals X damage to any target. Put up
/// to X land cards from your hand and/or graveyard onto the battlefield
/// tapped."
#[test]
fn worldsouls_rage_deals_x_and_puts_up_to_x_lands_onto_the_battlefield_tapped() {
    let s = Scenario::new()
        .hand(P0, &[WORLDSOULS_RAGE, FOREST, MOUNTAIN, BEAR_CUB])
        .graveyard(P0, &[SWAMP])
        .graveyard(P1, &[ISLAND])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let swamp = s.find_in_graveyard(P0, &SWAMP).unwrap();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let island = s.find_in_graveyard(P1, &ISLAND).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &WORLDSOULS_RAGE,
        vec![Target::Player(P1)],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    // Up to X = 2 land cards, from hand and graveyard, not a creature card or
    // another player's graveyard.
    for illegal in [vec![forest, mountain, swamp], vec![bear], vec![island]] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: illegal
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = choose(&s, P0, vec![forest, swamp]);
    for land in [FOREST, SWAMP] {
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(s.object(id).unwrap().tapped, "tapped");
    }
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
}

/// Relive the Past: "Return up to one target artifact card, up to one target
/// land card, and up to one target non-Aura enchantment card from your
/// graveyard to the battlefield. They are 5/5 Elemental creatures in
/// addition to their other types."
#[test]
fn relive_the_past_returns_three_cards_as_five_five_elementals() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[RELIVE_THE_PAST])
            .graveyard(
                P0,
                &[CRYPTEX, FOREST, CASE_OF_THE_SHATTERED_PACT, AETHER_TUNNEL],
            )
            .graveyard(P1, &[WRENCH])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Red, 5)
            .build()
    };
    let s = setup();
    let id = |s: &GameState, c: &OracleId| s.find_in_graveyard(P0, c).unwrap();
    let (artifact, land, enchantment, aura) = (
        id(&s, &CRYPTEX),
        id(&s, &FOREST),
        id(&s, &CASE_OF_THE_SHATTERED_PACT),
        id(&s, &AETHER_TUNNEL),
    );
    let wrench = s.find_in_graveyard(P1, &WRENCH).unwrap();
    // An Aura isn't a legal enchantment target; neither is an opponent's
    // graveyard card.
    for targets in [
        vec![Target::Unchosen, Target::Unchosen, Target::Object(aura)],
        vec![Target::Object(wrench), Target::Unchosen, Target::Unchosen],
        vec![Target::Object(land), Target::Unchosen, Target::Unchosen],
    ] {
        assert!(
            try_cast(&s, P0, &RELIVE_THE_PAST, targets, Payment::from_pool()).is_err(),
            "illegal targets"
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &RELIVE_THE_PAST,
        vec![
            Target::Object(artifact),
            Target::Object(land),
            Target::Object(enchantment),
        ],
        Payment::from_pool(),
    ));
    for card in [CRYPTEX, FOREST, CASE_OF_THE_SHATTERED_PACT] {
        let id = s.find_on_battlefield(P0, &card).unwrap();
        assert!(s.is_creature(id), "{card:?} is a creature");
        assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(5)));
        assert!(s.characteristics(id).unwrap().has_subtype("Elemental"));
    }
    let cryptex = s.find_on_battlefield(P0, &CRYPTEX).unwrap();
    assert!(
        s.characteristics(cryptex)
            .unwrap()
            .types
            .contains(&CardType::Artifact),
        "in addition to its other types"
    );
    assert!(s.find_in_graveyard(P0, &AETHER_TUNNEL).is_some());

    // Up to one of each: only the land.
    let s = setup();
    let land = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RELIVE_THE_PAST,
        vec![Target::Unchosen, Target::Object(land), Target::Unchosen],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &CRYPTEX).is_some());
}

/// Repulsive Mutation: "Put X +1/+1 counters on target creature you control.
/// Then counter up to one target spell unless its controller pays mana equal
/// to the greatest power among creatures you control."
#[test]
fn repulsive_mutation_grows_a_creature_and_counters_unless_paid() {
    let setup = |spare: u32| {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1 + spare)
            .hand(P0, &[REPULSIVE_MUTATION])
            .battlefield(P0, &[BEAR_CUB])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::White, 2)
            .build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let bolt = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let s = cast_x(
            &s,
            P0,
            &REPULSIVE_MUTATION,
            vec![Target::Object(bear), Target::Object(bolt)],
            2,
            Payment::from_pool(),
        );
        (resolve_top(&s), bear)
    };
    // The Bear becomes 4/4, so the Bolt's controller must pay {4}.
    let (s, bear) = setup(4);
    assert_eq!(s.power(bear), Some(4));
    let paid = resolve_top(&pay(&s, P1, Some(Payment::from_pool())));
    assert_eq!(paid.player(P0).life, 17, "the Bolt resolved");
    let declined = pay(&s, P1, None);
    assert_eq!(declined.player(P0).life, 20);
    assert!(declined.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    // Not enough mana left for {4}: countered.
    let (s, _) = setup(3);
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        pay(&s, P1, None)
    } else {
        s
    };
    assert_eq!(s.player(P0).life, 20);

    // "Up to one target spell": with none, only the counters.
    let s = Scenario::new()
        .hand(P0, &[REPULSIVE_MUTATION])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_all(&cast_x(
        &s,
        P0,
        &REPULSIVE_MUTATION,
        vec![Target::Object(bear), Target::Unchosen],
        1,
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(3));
    // The target must be a creature you control.
    let s = Scenario::new()
        .hand(P0, &[REPULSIVE_MUTATION])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &REPULSIVE_MUTATION,
            vec![Target::Object(theirs), Target::Unchosen],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Rune-Brand Juggler: "When this creature enters, suspect up to one target
/// creature you control." and "{3}{B}{R}, Sacrifice a suspected creature:
/// Target creature gets -5/-5 until end of turn."
#[test]
fn rune_brand_juggler_suspects_and_sacrifices_a_suspect_for_minus_five() {
    let s = Scenario::new()
        .hand(P0, &[RUNE_BRAND_JUGGLER])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let entered = resolve_top(&cast(
        &s,
        P0,
        &RUNE_BRAND_JUGGLER,
        vec![],
        Payment::from_pool(),
    ));
    // An opponent's creature isn't a legal target.
    assert!(
        apply(
            &entered,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let suspected = resolve_top(&choose_targets(&entered, P0, vec![Target::Object(bear)]));
    assert!(suspected.object(bear).unwrap().suspected);
    // Up to one: no target, nobody is suspected.
    let none = resolve_all(&choose_targets(&entered, P0, vec![]));
    assert!(!none.object(bear).unwrap().suspected);

    // The activated ability: sacrifice a suspected creature.
    let s = Scenario::new()
        .battlefield(P0, &[RUNE_BRAND_JUGGLER, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, suspect_spell("suspect-b"))
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 4)
        .build();
    let juggler = s.find_on_battlefield(P0, &RUNE_BRAND_JUGGLER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let index = ability_index(&s, juggler, "Sacrifice a suspected creature");
    let sacrificing = |what: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(what)],
        ..Payment::from_pool()
    };
    // Nothing is suspected yet.
    assert!(
        activate(
            &s,
            P0,
            juggler,
            index,
            vec![Target::Object(giant)],
            sacrificing(bear)
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("suspect-b"),
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    // The Juggler itself isn't suspected.
    assert!(
        activate(
            &s,
            P0,
            juggler,
            index,
            vec![Target::Object(giant)],
            sacrificing(juggler)
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            juggler,
            index,
            vec![Target::Object(giant)],
            sacrificing(bear),
        )
        .unwrap(),
    );
    assert!(s.object(bear).is_none(), "sacrificed");
    assert!(s.object(giant).is_none(), "3/3 gets -5/-5");
}

/// Push // Pull: "Push {1}{W/B}: Destroy target tapped creature." and "Pull
/// {4}{B/R}{B/R}: Put up to two target creature cards from a single
/// graveyard onto the battlefield under your control. They gain haste until
/// end of turn. Sacrifice them at the beginning of the next end step."
#[test]
fn push_destroys_a_tapped_creature_and_pull_reanimates_for_a_turn() {
    let s = Scenario::new()
        .hand(P0, &[PUSH_PULL])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let push = |s: &GameState, target: ObjectId| {
        try_cast_half(s, SplitHalf::Left, vec![Target::Object(target)])
    };
    assert!(push(&s, giant).is_err(), "an untapped creature");
    let s = resolve_top(&push(&s, bears).unwrap());
    assert!(s.object(bears).is_none());
    assert!(s.object(giant).is_some());
    assert!(s.find_in_graveyard(P0, &PUSH_PULL).is_some());

    // Pull.
    let s = Scenario::new()
        .hand(P0, &[PUSH_PULL])
        .graveyard(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .graveyard(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 6)
        .build();
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    // Both from a single graveyard.
    assert!(
        try_cast_half(
            &s,
            SplitHalf::Right,
            vec![Target::Object(bear), Target::Object(giant)]
        )
        .is_err()
    );
    let s = resolve_top(
        &try_cast_half(
            &s,
            SplitHalf::Right,
            vec![Target::Object(bear), Target::Object(bears)],
        )
        .unwrap(),
    );
    for card in [BEAR_CUB, GRIZZLY_BEARS] {
        let id = s.find_on_battlefield(P0, &card).unwrap();
        assert!(s.has_keyword(id, Keyword::Haste));
    }
    // Sacrificed at the beginning of the next end step.
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    // Back in their owner's graveyard.
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Casts the half of Push // Pull in P0's hand, paying from the pool.
fn try_cast_half(
    s: &GameState,
    half: SplitHalf,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    try_cast_split(s, &PUSH_PULL, half, targets)
}

/// The beginning of combat on P0's turn: P0 has priority, outside a main
/// phase (an instant may be cast, a sorcery not).
fn in_combat(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.priority == Some(P0)
    })
}

/// Cease // Desist: "Cease: Exile up to two target cards from a single
/// graveyard. Target player gains 2 life and draws a card." (an instant,
/// cast here in the beginning of combat step) // "Desist: Destroy all
/// artifacts and enchantments." (a sorcery: not then, but in a main phase).
#[test]
fn cease_exiles_from_one_graveyard_and_desist_destroys_artifacts_and_enchantments() {
    let s = Scenario::new()
        .hand(P0, &[CEASE_DESIST])
        .graveyard(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .graveyard(P0, &[HILL_GIANT])
        .unknown_library(P0, 2)
        .battlefield(P0, &[FOREST, FOREST])
        .build();
    let s = in_combat(&s);
    let s = Scenario::new().mana(P0, ManaType::Black, 2).add_to(&s);
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let cease = |targets: Vec<Target>| try_cast_split(&s, &CEASE_DESIST, SplitHalf::Left, targets);
    assert!(
        cease(vec![
            Target::Object(bear),
            Target::Object(giant),
            Target::Player(P0)
        ])
        .is_err(),
        "two graveyards"
    );
    let hand = s.player(P0).hand.len();
    let done = resolve_top(
        &cease(vec![
            Target::Object(bear),
            Target::Object(bears),
            Target::Player(P0),
        ])
        .unwrap(),
    );
    exiled(&done, &BEAR_CUB);
    exiled(&done, &GRIZZLY_BEARS);
    assert_eq!(done.player(P0).life, 22);
    assert_eq!(done.player(P0).hand.len(), hand, "Cease left, a card drawn");
    // Desist is a sorcery: not in combat.
    let s = Scenario::new().mana(P0, ManaType::Green, 6).add_to(&s);
    assert!(try_cast_split(&s, &CEASE_DESIST, SplitHalf::Right, vec![]).is_err());

    let s = Scenario::new()
        .hand(P0, &[CEASE_DESIST])
        .battlefield(P0, &[ORNITHOPTER])
        .battlefield(P1, &[PACIFISM, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&try_cast_split(&s, &CEASE_DESIST, SplitHalf::Right, vec![]).unwrap());
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_none());
    assert!(s.find_on_battlefield(P1, &PACIFISM).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Flotsam // Jetsam: "Flotsam: Mill three cards. Investigate." (an
/// instant) // "Jetsam: Each opponent mills three cards, then you may cast a
/// spell from each opponent's graveyard without paying its mana cost. If a
/// spell cast this way would be put into a graveyard, exile it instead."
#[test]
fn flotsam_mills_and_investigates_and_jetsam_casts_from_their_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[FLOTSAM_JETSAM])
        .library(P0, &[BEAR_CUB, GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .battlefield(P0, &[FOREST])
        .build();
    let s = in_combat(&s);
    let s = Scenario::new().mana(P0, ManaType::Blue, 2).add_to(&s);
    let s = resolve_top(&try_cast_split(&s, &FLOTSAM_JETSAM, SplitHalf::Left, vec![]).unwrap());
    assert_eq!(s.player(P0).graveyard.len(), 4, "three milled, and Flotsam");
    assert_eq!(clues(&s, P0), 1);

    let s = Scenario::new()
        .hand(P0, &[FLOTSAM_JETSAM])
        .library(P1, &[DIVINATION, FOREST, HILL_GIANT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = try_cast_split(&s, &FLOTSAM_JETSAM, SplitHalf::Right, vec![]).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 3);
    // The candidates are the opponent's nonland cards.
    let candidates = object_candidates(&s);
    let divination = s.find_in_graveyard(P1, &DIVINATION).unwrap();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    assert_eq!(candidates.len(), 2);
    assert!(candidates.contains(&divination) && candidates.contains(&giant));
    // Declining casts nothing.
    let declined = resolve_all(&choose(&s, P0, vec![]));
    assert!(declined.stack.is_empty());
    assert_eq!(declined.player(P1).graveyard.len(), 3);
    // Divination, cast free, draws two and is exiled.
    let s = choose(&s, P0, vec![divination]);
    let s = cast_from(
        &s,
        P0,
        divination,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .unwrap();
    let hand = s.player(P0).hand.len();
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 2);
    exiled(&s, &DIVINATION);
    assert!(s.find_in_graveyard(P1, &DIVINATION).is_none());
}

/// Fuss // Bother: "Fuss: Put a +1/+1 counter on each attacking creature
/// you control." (an instant, cast during combat) // "Bother: Create three
/// 1/1 colorless Thopter artifact creature tokens with flying. Surveil 2."
#[test]
fn fuss_counters_attackers_and_bother_makes_thopters_and_surveils() {
    let s = Scenario::new()
        .hand(P0, &[FUSS_BOTHER])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    let s = Scenario::new().mana(P0, ManaType::Red, 3).add_to(&s);
    let s = resolve_top(&try_cast_split(&s, &FUSS_BOTHER, SplitHalf::Left, vec![]).unwrap());
    let plus = |id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    assert_eq!(plus(bear), 1);
    assert_eq!(plus(bears), 0, "not attacking");

    let s = Scenario::new()
        .hand(P0, &[FUSS_BOTHER])
        .library(P0, &[FOREST, HILL_GIANT])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&try_cast_split(&s, &FUSS_BOTHER, SplitHalf::Right, vec![]).unwrap());
    assert_eq!(tokens_named(&s, P0, "Thopter Token"), 3);
    let forest = s.player(P0).library[0];
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some(), "surveil 2");
}

/// Hustle // Bustle: "Hustle: Target creature attacks or blocks this turn
/// if able." // "Bustle: Creatures you control get +2/+2 and gain trample
/// until end of turn. You may turn a creature you control face up."
#[test]
fn hustle_forces_an_attack_and_bustle_pumps_and_turns_face_up() {
    let s = Scenario::new()
        .hand(P0, &[HUSTLE_BUSTLE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &try_cast_split(
            &s,
            &HUSTLE_BUSTLE,
            SplitHalf::Left,
            vec![Target::Object(bear)],
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "it attacks if able"
    );
    // On the opponent's turn it would have to block instead.
    let theirs = Scenario::new()
        .hand(P0, &[HUSTLE_BUSTLE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .active_player(P1)
        .build();
    let bear = theirs.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = theirs.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let theirs = act(&theirs, GameAction::pass(P1));
    let theirs = resolve_top(
        &try_cast_split(
            &theirs,
            &HUSTLE_BUSTLE,
            SplitHalf::Left,
            vec![Target::Object(bear)],
        )
        .unwrap(),
    );
    let theirs = advance_until(&theirs, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let theirs = attack(&theirs, P1, &[bears], P0);
    let theirs = advance_until(&theirs, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &theirs,
            GameAction::declare_blockers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "it blocks if able"
    );

    // Bustle.
    let s = Scenario::new()
        .hand(P0, &[HUSTLE_BUSTLE, RIFTBURST_HELLION])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .build();
    let (s, down) = cast_face_down(&s, &RIFTBURST_HELLION);
    let s = Scenario::new().mana(P0, ManaType::Red, 6).add_to(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&try_cast_split(&s, &HUSTLE_BUSTLE, SplitHalf::Right, vec![]).unwrap());
    assert_eq!(object_candidates(&s), vec![down]);
    let declined = choose(&s, P0, vec![]);
    assert!(declined.object(down).unwrap().face_down);
    let s = choose(&s, P0, vec![down]);
    assert!(
        !s.object(down).unwrap().face_down,
        "turned face up for free"
    );
    assert_eq!(s.power(bear), Some(4));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert!(s.has_keyword(down, Keyword::Trample));
    let printed = s.object(down).unwrap().card.power;
    assert_eq!(s.power(down), printed.map(|p| p + 2));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Casts the half of the split card `card` in P0's hand, paying from the
/// pool.
fn try_cast_split(
    s: &GameState,
    card: &OracleId,
    half: SplitHalf,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .half(half)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}
