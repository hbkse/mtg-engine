//! Behaviour tests for the black Assassin's Creed (ACR) cards, each checked
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The state with this much more mana in the player's pool.
fn with_mana(s: &GameState, mana: &[(ManaType, u32)]) -> GameState {
    let mut s = s.clone();
    for (m, n) in mana {
        s.players[0].mana_pool.add(*m, *n);
    }
    s
}

fn freerunning() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Freerunning),
        ..Payment::from_pool()
    }
}

/// `attacker` attacks P1 unblocked: P0's postcombat main phase, with every
/// trigger resolved.
fn after_hit(s: &GameState, attacker: ObjectId) -> GameState {
    let s = hit_unblocked(s, attacker);
    advance_until(&s, |s| s.turn.step == Step::PostcombatMain)
}

/// Assassin Initiate: "{1}: This creature gains your choice of flying,
/// deathtouch, or lifelink until end of turn."
#[test]
fn assassin_initiate_gains_the_chosen_keyword() {
    let s = Scenario::new()
        .battlefield(P0, &[ASSASSIN_INITIATE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let id = bf(&s, P0, &ASSASSIN_INITIATE);
    let s = resolve_top(&use_ability(&s, P0, &ASSASSIN_INITIATE, "your choice", vec![]).unwrap());
    let s = option(&s, P0, 1);
    assert!(s.has_keyword(id, Keyword::Deathtouch));
    assert!(!s.has_keyword(id, Keyword::Flying));
    let s = resolve_top(&use_ability(&s, P0, &ASSASSIN_INITIATE, "your choice", vec![]).unwrap());
    let s = option(&s, P0, 2);
    assert!(s.has_keyword(id, Keyword::Deathtouch) && s.has_keyword(id, Keyword::Lifelink));
}

/// Brotherhood Patriarch: "When this creature dies, each opponent loses 2
/// life and you gain 2 life."
#[test]
fn brotherhood_patriarch_drains_two_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BROTHERHOOD_PATRIARCH])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let id = bf(&s, P0, &BROTHERHOOD_PATRIARCH);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(id)]);
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

fn chain_assassination(earlier_death: bool, target: &OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, DARKSTEEL_MYR, BEAR_CUB])
        .hand(P0, &[CHAIN_ASSASSINATION, LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = if earlier_death {
        let cub = bf(&s, P1, &BEAR_CUB);
        play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(cub)])
    } else {
        s
    };
    let id = bf(&s, P1, target);
    play(&s, P0, &CHAIN_ASSASSINATION, vec![Target::Object(id)])
}

/// Chain Assassination: "Destroy target creature. If another creature died
/// this turn, draw a card." The target's own death isn't another's.
#[test]
fn chain_assassination_draws_only_for_another_creatures_death() {
    let s = chain_assassination(false, &GRIZZLY_BEARS);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).library.len(), 3);
    let s = chain_assassination(true, &GRIZZLY_BEARS);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Chain Assassination's ruling: with an indestructible target you still
/// draw if another creature died this turn.
#[test]
fn chain_assassination_draws_though_the_target_survives() {
    let s = chain_assassination(true, &DARKSTEEL_MYR);
    assert!(s.find_on_battlefield(P1, &DARKSTEEL_MYR).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Chain Assassination: "Freerunning {1}{B}", only once an Assassin of
/// yours dealt combat damage to a player this turn.
#[test]
fn chain_assassination_for_its_freerunning_cost() {
    let s = Scenario::new()
        .battlefield(P0, &[ASSASSIN_INITIATE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[CHAIN_ASSASSINATION])
        .unknown_library(P0, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let mana = [(ManaType::Black, 2)];
    let early = with_mana(&s, &mana);
    let target = || vec![Target::Object(bears)];
    assert!(try_cast(&early, P0, &CHAIN_ASSASSINATION, target(), freerunning()).is_err());
    let s = with_mana(&after_hit(&s, bf(&s, P0, &ASSASSIN_INITIATE)), &mana);
    let s = resolve_top(&cast(&s, P0, &CHAIN_ASSASSINATION, target(), freerunning()));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Desmond Miles: "+1/+0 for each other Assassin you control and each
/// Assassin card in your graveyard", then "surveil X, where X is the amount
/// of damage it dealt to that player".
#[test]
fn desmond_miles_counts_assassins_and_surveils_the_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[DESMOND_MILES, ASSASSIN_INITIATE, GRIZZLY_BEARS])
        .battlefield(P1, &[ASSASSIN_INITIATE])
        .graveyard(P0, &[BROTHERHOOD_PATRIARCH, BEAR_CUB])
        .graveyard(P1, &[BROTHERHOOD_PATRIARCH])
        .unknown_library(P0, 5)
        .build();
    let desmond = bf(&s, P0, &DESMOND_MILES);
    assert_eq!(pt(&s, desmond), (3, 3));
    let s = resolve_top(&hit_unblocked(&s, desmond));
    assert_eq!(s.player(P1).life, 17);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Surveil { looked, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a surveil, got {:?}", s.pending);
    };
    assert_eq!(looked.len(), 3);
}

/// Ezio Auditore da Firenze: "Assassin spells you cast have freerunning
/// {B}{B}."
#[test]
fn ezio_auditore_gives_assassin_spells_freerunning() {
    let s = Scenario::new()
        .battlefield(P0, &[EZIO_AUDITORE_DA_FIRENZE])
        .hand(P0, &[BROTHERHOOD_PATRIARCH, PRIMEVAL_BOUNTY])
        .build();
    let mana = [(ManaType::Black, 2)];
    let early = with_mana(&s, &mana);
    assert!(try_cast(&early, P0, &BROTHERHOOD_PATRIARCH, vec![], freerunning()).is_err());
    let s = after_hit(&s, bf(&s, P0, &EZIO_AUDITORE_DA_FIRENZE));
    let s = with_mana(&s, &mana);
    assert!(try_cast(&s, P0, &PRIMEVAL_BOUNTY, vec![], freerunning()).is_err());
    let s = resolve_top(&cast(&s, P0, &BROTHERHOOD_PATRIARCH, vec![], freerunning()));
    assert!(s.find_on_battlefield(P0, &BROTHERHOOD_PATRIARCH).is_some());
}

/// Ezio with one land of each basic type connects with P1 at `life`: his
/// trigger resolved.
fn ezio_connects(life: i32) -> GameState {
    let lands = [PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST];
    let s = Scenario::new()
        .battlefield(P0, &[EZIO_AUDITORE_DA_FIRENZE])
        .battlefield(P0, &lands)
        .hand(P1, &[HEALING_SALVE])
        .battlefield(P1, &[PLAINS])
        .life(P1, life)
        .build();
    resolve_top(&hit_unblocked(&s, bf(&s, P0, &EZIO_AUDITORE_DA_FIRENZE)))
}

/// Ezio: "you may pay {W}{U}{B}{R}{G} if that player has 10 or less life.
/// When you do, that player loses the game": the life total is checked as
/// the trigger resolves, and no longer once the cost is paid.
#[test]
fn ezio_auditore_makes_a_weakened_player_lose() {
    // 14 - 3 = 11: nothing to pay.
    let s = ezio_connects(14);
    assert!(s.pending.is_none() && s.stack.is_empty(), "{:?}", s.pending);
    let s = ezio_connects(13);
    let declined = pay(&s, P0, None);
    assert!(declined.stack.is_empty() && declined.player(P1).in_game());
    let sources: Vec<ObjectId> = [PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST]
        .iter()
        .map(|l| bf(&s, P0, l))
        .collect();
    let s = pay(&s, P0, Some(Payment::tap(&sources)));
    assert_eq!(s.stack.len(), 1, "a reflexive trigger");
    // P1 gains 3 in response: 13 life, and loses all the same.
    let s = act(&s, GameAction::pass(P0));
    let plains = bf(&s, P1, &PLAINS);
    let s = resolve_top(&cast_mode(
        &s,
        P1,
        &HEALING_SALVE,
        vec![Target::Player(P1)],
        Payment::tap(&[plains]),
        Some(0),
    ));
    assert_eq!(s.player(P1).life, 13);
    let s = resolve_top(&s);
    assert!(!s.player(P1).in_game());
}

/// Hemlock Vial: "you draw a card and you lose 1 life", then "Each equipped
/// creature and Equipment you control gains deathtouch until end of turn":
/// not an unequipped creature, nor one equipped later.
#[test]
fn hemlock_vial_poisons_equipped_creatures_and_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, LEONIN_SCIMITAR])
        .attached(P0, &BONESPLITTER, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[SILVERCOAT_LION])
        .attached(P1, &BONESPLITTER, P1, &SILVERCOAT_LION)
        .hand(P0, &[HEMLOCK_VIAL])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&play(&s, P0, &HEMLOCK_VIAL, vec![]));
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (19, 1));
    let s = resolve_top(&use_ability(&s, P0, &HEMLOCK_VIAL, "gains deathtouch", vec![]).unwrap());
    assert!(s.find_in_graveyard(P0, &HEMLOCK_VIAL).is_some());
    let has = |s: &GameState, p, c: &OracleId| s.has_keyword(bf(s, p, c), Keyword::Deathtouch);
    assert!(has(&s, P0, &GRIZZLY_BEARS));
    assert!(has(&s, P0, &BONESPLITTER) && has(&s, P0, &LEONIN_SCIMITAR));
    assert!(!has(&s, P0, &BEAR_CUB));
    assert!(!has(&s, P1, &SILVERCOAT_LION) && !has(&s, P1, &BONESPLITTER));
    let cub = Target::Object(bf(&s, P0, &BEAR_CUB));
    let s = resolve_top(&use_ability(&s, P0, &LEONIN_SCIMITAR, "Equip", vec![cub]).unwrap());
    assert!(!has(&s, P0, &BEAR_CUB));
}

/// Merciless Harlequin: freerunning {1}{B}, and "you draw a card and you
/// lose 1 life" as it enters.
#[test]
fn merciless_harlequin_draws_when_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[ASSASSIN_INITIATE])
        .hand(P0, &[MERCILESS_HARLEQUIN])
        .unknown_library(P0, 2)
        .build();
    let s = after_hit(&s, bf(&s, P0, &ASSASSIN_INITIATE));
    let s = with_mana(&s, &[(ManaType::Black, 2)]);
    let s = resolve_top(&cast(&s, P0, &MERCILESS_HARLEQUIN, vec![], freerunning()));
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (19, 1));
}

/// Petty Larceny: the top two cards of target opponent's library are exiled
/// face down; you may play them (a land included), with mana of any type for
/// the spells; the opponent may not look. "Create a Treasure token."
#[test]
fn petty_larceny_steals_the_top_two_cards() {
    let s = Scenario::new()
        .hand(P0, &[PETTY_LARCENY])
        .library(P1, &[GRIZZLY_BEARS, FOREST, BEAR_CUB])
        .mana(P0, ManaType::Black, 6)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &PETTY_LARCENY,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = play(&s, P0, &PETTY_LARCENY, vec![Target::Player(P1)]);
    let taken = exiled_owned_by(&s, P1);
    assert_eq!(taken.len(), 2);
    assert_eq!(s.player(P1).library.len(), 1);
    assert!(taken.iter().all(|&c| s.visible_to(c, P0)));
    assert!(taken.iter().all(|&c| !s.visible_to(c, P1)));
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
    let s = act(&s, GameAction::play_land(P0, taken[1]).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    // {1}{G} with black mana.
    let s = resolve_top(&cast_from(&s, P0, taken[0], vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Phantom Blade: "attach it to up to one target creature you control.
/// Destroy up to one other target creature."
#[test]
fn phantom_blade_attaches_and_destroys() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[PHANTOM_BLADE])
        .mana(P0, ManaType::Black, 5)
        .build();
    let (bears, cub) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &BEAR_CUB));
    let s = play(&s, P0, &PHANTOM_BLADE, vec![]);
    let same = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bears), Target::Object(bears)],
    };
    assert!(
        apply(&s, same, &ApplyFlags::NONE).is_err(),
        "another target"
    );
    let both = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(cub)]);
    let both = resolve_top(&both);
    assert!(both.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(pt(&both, bears), (3, 3));
    assert!(both.has_keyword(bears, Keyword::Menace));
    // Only the second target: nothing is attached.
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Unchosen, Target::Object(bears)],
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Poison-Blade Mentor: "Whenever this creature attacks, another target
/// Assassin you control gains deathtouch until end of turn."
#[test]
fn poison_blade_mentor_teaches_another_assassin() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[POISON_BLADE_MENTOR, ASSASSIN_INITIATE, GRIZZLY_BEARS])
        .build();
    let (mentor, initiate) = (
        bf(&s, P0, &POISON_BLADE_MENTOR),
        bf(&s, P0, &ASSASSIN_INITIATE),
    );
    let s = attack(&s, P0, &[mentor], P1);
    for wrong in [mentor, bf(&s, P0, &GRIZZLY_BEARS)] {
        let wrong = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(wrong)],
        };
        assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(initiate)]));
    assert!(s.has_keyword(initiate, Keyword::Deathtouch));
}

/// Restart Sequence: "Return target creature card from your graveyard to the
/// battlefield."
#[test]
fn restart_sequence_returns_your_creature() {
    let s = Scenario::new()
        .hand(P0, &[RESTART_SEQUENCE])
        .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .graveyard(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let cub = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    for wrong in [bolt, cub] {
        let wrong = vec![Target::Object(wrong)];
        assert!(try_cast(&s, P0, &RESTART_SEQUENCE, wrong, Payment::from_pool()).is_err());
    }
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = play(&s, P0, &RESTART_SEQUENCE, vec![Target::Object(bears)]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Roshan, Hidden Magister: "Other creatures you control are Assassins in
/// addition to their other types", and so are your creature spells and
/// creature cards elsewhere, noncreature and opponents' cards aren't.
#[test]
fn roshan_makes_your_creatures_assassins_everywhere() {
    let s = Scenario::new()
        .battlefield(P0, &[ROSHAN_HIDDEN_MAGISTER, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BEAR_CUB, LIGHTNING_BOLT])
        .library(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .exile(P0, &[SILVERCOAT_LION])
        .mana(P0, ManaType::Green, 2)
        .build();
    let is = |s: &GameState, id| s.characteristics(id).unwrap().has_subtype("Assassin");
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(is(&s, bears) && s.characteristics(bears).unwrap().has_subtype("Bear"));
    assert!(!is(&s, bf(&s, P1, &BEAR_CUB)));
    assert!(is(&s, s.find_in_hand(P0, &BEAR_CUB).unwrap()));
    assert!(!is(&s, s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap()));
    assert!(is(&s, find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap()));
    assert!(is(&s, s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap()));
    assert!(!is(&s, s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap()));
    assert!(is(&s, exiled(&s, &SILVERCOAT_LION)));
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert!(is(&s, spell_at(&s, 0)));
}

/// Roshan: "Face-down creatures you control have menace. Whenever a
/// permanent you control is turned face up, you draw a card and you lose 1
/// life."
#[test]
fn roshan_rewards_turning_permanents_face_up() {
    let s = Scenario::new()
        .battlefield(P0, &[ROSHAN_HIDDEN_MAGISTER])
        .hand(P0, &[ARNO_DORIAN])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let id = s.find_in_hand(P0, &ARNO_DORIAN).unwrap();
    let down = Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, id, vec![], down).unwrap());
    let arno = *s
        .permanents_controlled_by(P0)
        .iter()
        .find(|&&p| s.object(p).unwrap().face_down)
        .unwrap();
    assert!(s.has_keyword(arno, Keyword::Menace));
    let s = act(
        &s,
        GameAction::TurnFaceUp {
            player: P0,
            permanent: arno,
            payment: Payment {
                alternative: Some(AlternativeCost::Disguise),
                ..Payment::from_pool()
            },
            x: 0,
        },
    );
    assert!(!s.has_keyword(arno, Keyword::Menace));
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (19, 1));
}

/// The Revelations of Ezio, chapters I and II: "Destroy target tapped
/// creature an opponent controls", then "Whenever an Assassin you control
/// attacks this turn, put a +1/+1 counter on it."
#[test]
fn the_revelations_of_ezio_first_two_chapters() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[THE_REVELATIONS_OF_EZIO])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = play(&s, P0, &THE_REVELATIONS_OF_EZIO, vec![]);
    let wrong = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bf(&s, P1, &BEAR_CUB))],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err(), "untapped");
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let s = resolve_top(&choose_targets(&s, P0, vec![bears]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());

    let s = Scenario::new()
        .turn(3)
        .step(Step::Draw)
        .battlefield(
            P0,
            &[THE_REVELATIONS_OF_EZIO, ASSASSIN_INITIATE, GRIZZLY_BEARS],
        )
        .build();
    let (initiate, bears) = (bf(&s, P0, &ASSASSIN_INITIATE), bf(&s, P0, &GRIZZLY_BEARS));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[initiate, bears], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!((pt(&s, initiate), pt(&s, bears)), ((2, 2), (2, 2)));
}

/// The Revelations of Ezio, chapter III: "Return target Assassin creature
/// card from your graveyard to the battlefield with an additional +1/+1
/// counter on it."
#[test]
fn the_revelations_of_ezio_returns_an_assassin() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Draw)
        .battlefield(P0, &[THE_REVELATIONS_OF_EZIO])
        .counters(P0, &THE_REVELATIONS_OF_EZIO, CounterKind::lore(), 1)
        .graveyard(P0, &[ASSASSIN_INITIATE, GRIZZLY_BEARS])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let wrong = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bears)],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    let initiate = s.find_in_graveyard(P0, &ASSASSIN_INITIATE).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(initiate)]));
    assert_eq!(pt(&s, bf(&s, P0, &ASSASSIN_INITIATE)), (2, 2));
    assert!(
        s.find_in_graveyard(P0, &THE_REVELATIONS_OF_EZIO).is_some(),
        "sacrificed after III"
    );
}

/// Jacob Frye: "Whenever one or more Assassins you control deal combat
/// damage to a player, exile up to one target Assassin card or card with
/// freerunning from your graveyard. If you do, copy it. You may cast the
/// copy": for its costs, now.
#[test]
fn jacob_frye_reuses_a_card_with_freerunning() {
    let s = Scenario::new()
        .battlefield(P0, &[JACOB_FRYE, ASSASSIN_INITIATE])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[CHAIN_ASSASSINATION, BROTHERHOOD_PATRIARCH, SHOCK])
        .build();
    let attackers = [JACOB_FRYE, ASSASSIN_INITIATE].map(|c| bf(&s, P0, &c));
    let s = attack(&to_declare_attackers(&s), P0, &attackers, P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let card = |c: &OracleId| vec![Target::Object(s.find_in_graveyard(P0, c).unwrap())];
    let wrong = GameAction::ChooseTargets {
        player: P0,
        targets: card(&SHOCK),
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    let assassin = choose_targets(&s, P0, card(&BROTHERHOOD_PATRIARCH));
    assert_eq!(assassin.stack.len(), 1, "once for both attackers");
    let s = resolve_top(&choose_targets(&s, P0, card(&CHAIN_ASSASSINATION)));
    exiled(&s, &CHAIN_ASSASSINATION);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = s.pending
    else {
        panic!("may cast the copy: {:?}", s.pending)
    };
    let cub = Target::Object(bf(&s, P1, &BEAR_CUB));
    let mana: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|&id| s.characteristics(id).unwrap().has_subtype("Swamp"))
        .collect();
    let s = cast_from(&s, P0, copy, vec![cub], Payment::tap(&mana)).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// Jacob Frye, partner with Evie Frye (702.124j): "target player may search
/// their library for a card named [Evie Frye], reveal it, put it into their
/// hand, then shuffle."
#[test]
fn jacob_frye_calls_evie() {
    let evie = CardDefinition::creature(
        OracleId::new("test-evie"),
        "Evie Frye",
        "{1}{U}",
        &["Human", "Assassin"],
        2,
        3,
    );
    let s = Scenario::new()
        .hand(P0, &[JACOB_FRYE])
        .card_in_library(P1, evie)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = play(&s, P0, &JACOB_FRYE, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    // The target player chooses.
    let s = option(&s, P1, 1);
    let evie = *s
        .player(P1)
        .library
        .iter()
        .find(|&&id| s.object(id).unwrap().card.name == "Evie Frye")
        .unwrap();
    let s = choose(&s, P1, vec![evie]);
    assert!(s.find_in_hand_named(P1, "Evie Frye").is_some());
    assert_eq!(s.player(P1).library.len(), 3);
}
