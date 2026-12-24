//! Foundations Jumpstart (J25): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// How many permanents called `name` the player controls.
fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// A payment from the pool that also sacrifices these permanents.
fn sacrificing_all(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    }
}

// ----- Markov Enforcer ---------------------------------------------------------------------

/// It fights as it or another Vampire enters, and what it dealt damage to
/// leaves a Blood token as it dies.
#[test]
fn markov_enforcer_fights_and_makes_blood() {
    let s = Scenario::new()
        .hand(P0, &[MARKOV_ENFORCER, CHILD_OF_NIGHT, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 6)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &MARKOV_ENFORCER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let enforcer = bf(&s, P0, &MARKOV_ENFORCER);
    let refused = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(enforcer)],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bf(&s, P1, &HILL_GIANT))]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.object(enforcer).unwrap().damage, 3);
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Blood Token"), 1);
    let bears = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(bears.stack.is_empty() && bears.pending.is_none());
}

/// "Up to one": it may fight nothing.
#[test]
fn markov_enforcer_needs_no_target() {
    let s = Scenario::new()
        .battlefield(P0, &[MARKOV_ENFORCER])
        .hand(P0, &[CHILD_OF_NIGHT])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = play(&s, P0, &CHILD_OF_NIGHT, vec![]);
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert!(none.find_on_battlefield(P1, &HILL_GIANT).is_some());
    // It, not the Vampire that entered, fights.
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bf(&s, P1, &HILL_GIANT))]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P0, &CHILD_OF_NIGHT).is_some());
}

// ----- Scion of Opulence -------------------------------------------------------------------

#[test]
fn scion_of_opulence_pays_for_dead_vampires() {
    let s = Scenario::new()
        .battlefield(P0, &[SCION_OF_OPULENCE, CHILD_OF_NIGHT, GRIZZLY_BEARS])
        .permanent(
            P0,
            cards::token(&cards::token_ids::VAMPIRE_1_1_WHITE_BLACK).unwrap(),
        )
        .battlefield(P1, &[CHILD_OF_NIGHT])
        .hand(P0, &[WRATH_OF_GOD])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_stack(&play(&s, P0, &WRATH_OF_GOD, vec![]));
    // Itself and your nontoken Vampire: not the token, the Bears or theirs.
    assert_eq!(count_named(&s, P0, "Treasure Token"), 2);
}

#[test]
fn scion_of_opulence_digs_for_two_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[SCION_OF_OPULENCE, SOL_RING, ORNITHOPTER])
        .library(P0, &[SHOCK, FOREST])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 2)
        .build();
    let scion = bf(&s, P0, &SCION_OF_OPULENCE);
    let i = ability_index(&s, scion, "Sacrifice two artifacts");
    let ring = bf(&s, P0, &SOL_RING);
    let two = [ring, bf(&s, P0, &ORNITHOPTER)];
    assert!(activate(&s, P0, scion, i, vec![], sacrificing_all(&[ring])).is_err());
    let s = resolve_top(&activate(&s, P0, scion, i, vec![], sacrificing_all(&two)).unwrap());
    let shock = exiled(&s, &SHOCK);
    let face = vec![Target::Player(P1)];
    let cast = cast_from(&s, P0, shock, face.clone(), Payment::from_pool()).unwrap();
    assert_eq!(resolve_top(&cast).player(P1).life, 18);
    // Only this turn.
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority == Some(P0));
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    assert!(cast_from(&s, P0, shock, face, Payment::from_pool()).is_err());
}

/// Both die in the fight: the Enforcer dealt the other damage, so it makes
/// Blood as they die together (rule 603.10a).
#[test]
fn markov_enforcer_makes_blood_dying_with_what_it_fought() {
    let s = Scenario::new()
        .hand(P0, &[MARKOV_ENFORCER])
        .battlefield(P1, &[COLOSSAL_DREADMAW])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MARKOV_ENFORCER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![obj(bf(&s, P1, &COLOSSAL_DREADMAW))]);
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &MARKOV_ENFORCER).is_some());
    assert!(s.find_in_graveyard(P1, &COLOSSAL_DREADMAW).is_some());
    assert_eq!(count_named(&s, P0, "Blood Token"), 1);
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .map_or(0, |o| o.counter(&CounterKind::PlusOnePlusOne))
}

/// Casts the card from the pool; it's left on the stack.
fn cast_pool(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, P0, card, targets, Payment::from_pool())
}

/// Player 0 declaring attackers with these creatures, with mana of every
/// kind.
fn attacking(cards: &[OracleId]) -> Scenario {
    plenty(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, cards)
            .unknown_library(P0, 9)
            .unknown_library(P1, 9),
        P0,
    )
}

// ----- Anep, Vizier of Hazoret ---------------------------------------------------

/// "You may exert Anep as it attacks. When you do, exile the top two cards of
/// your library. Until the end of your next turn, you may play those cards."
#[test]
fn anep_vizier_of_hazoret_exerts_for_two_cards() {
    let s = plenty(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[ANEP_VIZIER_OF_HAZORET])
            .library(P0, &[SHOCK, MOUNTAIN, GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let anep = bf(&s, P0, &ANEP_VIZIER_OF_HAZORET);
    assert!(attack(&s, P0, &[anep], P1).stack.is_empty());
    let s = resolve_top(&attack_exerting(&s, P0, &[anep], &[anep], P1));
    assert_eq!(exiled_owned_by(&s, P0).len(), 2);
    let shock = exiled(&s, &SHOCK);
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    // The land only in a main phase with an empty stack.
    let land = exiled(&s, &MOUNTAIN);
    let play = GameAction::play_land(P0, land).build();
    assert!(apply(&s, play.clone(), &ApplyFlags::NONE).is_err());
    let main = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(apply(&main, play, &ApplyFlags::NONE).is_ok());
}

// ----- Cleon, Merry Champion -----------------------------------------------------

/// "Heroic — Whenever you cast a spell that targets Cleon, exile the top card
/// of your library. You may play that card until the end of your next turn."
#[test]
fn cleon_merry_champion_exiles_a_card_to_play() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[CLEON_MERRY_CHAMPION, GRIZZLY_BEARS])
            .hand(P0, &[GIANT_GROWTH])
            .library(P0, &[MOUNTAIN])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
    )
    .build();
    let at = |card: &OracleId| vec![Target::Object(bf(&s, P0, card))];
    assert_eq!(
        cast_pool(&s, &GIANT_GROWTH, at(&GRIZZLY_BEARS)).stack.len(),
        1
    );
    let s = cast_pool(&s, &GIANT_GROWTH, at(&CLEON_MERRY_CHAMPION));
    // It resolves before the spell.
    let s = resolve_top(&s);
    let land = exiled(&s, &MOUNTAIN);
    assert_eq!(s.stack.len(), 1);
    let play = GameAction::play_land(P0, land).build();
    let playable = |turn| {
        let s = advance_until(&s, |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain && s.stack.is_empty()
        });
        apply(&s, play.clone(), &ApplyFlags::NONE).is_ok()
    };
    assert!(playable(1));
    assert!(playable(3), "until the end of your next turn");
    assert!(!playable(5));
}

// ----- Hearts on Fire ------------------------------------------------------------

/// "One or two target creatures each get +2/+1 until end of turn."
#[test]
fn hearts_on_fire_pumps_one_or_two() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .hand(P0, &[HEARTS_ON_FIRE]),
        P0,
    )
    .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let on = |ids: &[ObjectId]| {
        let targets = ids.iter().map(|id| Target::Object(*id)).collect();
        try_cast(&s, P0, &HEARTS_ON_FIRE, targets, Payment::from_pool())
    };
    assert!(on(&[]).is_err());
    assert!(on(&[bears, bears]).is_err());
    let one = resolve_top(&on(&[bears]).unwrap());
    assert_eq!((pt(&one, bears), pt(&one, giant)), ((4, 3), (3, 3)));
    let two = resolve_top(&on(&[bears, giant]).unwrap());
    assert_eq!((pt(&two, bears), pt(&two, giant)), ((4, 3), (5, 4)));
}

// ----- Ivora, Insatiable Heir ----------------------------------------------------

/// "When Ivora enters and whenever it deals combat damage to a player, create
/// a Blood token. Whenever you discard a card, put a +1/+1 counter on Ivora."
#[test]
fn ivora_insatiable_heir_makes_blood_and_grows_on_discards() {
    let s = plenty(Scenario::new().hand(P0, &[IVORA_INSATIABLE_HEIR]), P0).build();
    let s = resolve_top(&play(&s, P0, &IVORA_INSATIABLE_HEIR, vec![]));
    assert_eq!(tokens_named(&s, P0, "Blood Token").len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[IVORA_INSATIABLE_HEIR, MOUNTAIN])
        .hand(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 2)
        .build();
    let ivora = bf(&s, P0, &IVORA_INSATIABLE_HEIR);
    let s = resolve_top(&hit_unblocked(&s, ivora));
    let blood = tokens_named(&s, P0, "Blood Token");
    assert_eq!(blood.len(), 1);
    // The Blood's cost discards.
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(
            s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap(),
        )],
        ..Payment::tap(&[bf(&s, P0, &MOUNTAIN)])
    };
    let s = activate(&s, P0, blood[0], 0, vec![], payment).unwrap();
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, ivora), 1);
}

// ----- Sandstorm Crasher ---------------------------------------------------------

/// "You may exert this creature as it attacks. When you do, create a tapped
/// and attacking token that's a copy of target creature you control.
/// Sacrifice the token at the beginning of the next end step."
#[test]
fn sandstorm_crasher_copies_a_creature_into_the_attack() {
    let s = attacking(&[SANDSTORM_CRASHER, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let crasher = bf(&s, P0, &SANDSTORM_CRASHER);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(attack(&s, P0, &[crasher], P1).stack.is_empty());
    let s = attack_exerting(&s, P0, &[crasher], &[crasher], P1);
    let theirs = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bf(&s, P1, &GRIZZLY_BEARS))],
    };
    assert!(apply(&s, theirs, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let copies = tokens_named(&s, P0, "Hill Giant");
    assert_eq!(copies.len(), 1);
    assert!(s.object(copies[0]).unwrap().tapped);
    let attackers = ObjectFilter::creature().attacking();
    assert!(
        s.objects_matching(&attackers, P0, None)
            .contains(&copies[0])
    );
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20 - 3 - 3);
    let s = resolve_top(&s);
    assert!(tokens_named(&s, P0, "Hill Giant").is_empty());
    assert!(s.object(giant).is_some());
}

// ----- Scholar of Combustion -----------------------------------------------------

/// "When this creature enters, exile up to one target instant or sorcery card
/// from your graveyard. You may cast that card until the end of your next
/// turn."
#[test]
fn scholar_of_combustion_recasts_a_spell() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[SCHOLAR_OF_COMBUSTION])
            .graveyard(P0, &[SHOCK, GRIZZLY_BEARS])
            .graveyard(P1, &[LIGHTNING_BOLT]),
        P0,
    )
    .build();
    let s = play(&s, P0, &SCHOLAR_OF_COMBUSTION, vec![]);
    let target = |p, card: &OracleId| Target::Object(s.find_in_graveyard(p, card).unwrap());
    for wrong in [target(P0, &GRIZZLY_BEARS), target(P1, &LIGHTNING_BOLT)] {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![wrong],
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(none.exile.is_empty());
    let s = resolve_top(&choose_targets(&s, P0, vec![target(P0, &SHOCK)]));
    let shock = exiled(&s, &SHOCK);
    let s = cast_from(
        &s,
        P0,
        shock,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(resolve_top(&s).player(P1).life, 18);
}
