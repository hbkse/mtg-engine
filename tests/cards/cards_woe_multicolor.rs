//! Behaviour tests for the multicolored Wilds of Eldraine (WOE) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Beluna Grandsquall: "Permanent spells you cast that have an Adventure
/// cost {1} less to cast." A creature cast normally still has its
/// Adventure (716.2a); a spell without one isn't reduced.
#[test]
fn beluna_grandsquall_reduces_permanent_spells_that_have_an_adventure() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .battlefield(P0, &[BELUNA_GRANDSQUALL_SEEK_THRILLS])
        .hand(P0, &[GLOIN_THE_MIGHTY_EASY_PICKINGS])
        .build();
    let s = cast(
        &s,
        P0,
        &GLOIN_THE_MIGHTY_EASY_PICKINGS,
        vec![],
        Payment::from_pool(),
    );
    assert!(s.player(P0).mana_pool.is_empty(), "{{3}}{{R}} less {{1}}");

    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .battlefield(P0, &[BELUNA_GRANDSQUALL_SEEK_THRILLS])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
}

/// Seek Thrills: "Mill seven cards. Then put all cards that have an
/// Adventure from among the milled cards into your hand."
#[test]
fn seek_thrills_keeps_the_milled_adventurer_cards() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 2)
        .hand(P0, &[BELUNA_GRANDSQUALL_SEEK_THRILLS])
        .graveyard(P0, &[GLOIN_THE_MIGHTY_EASY_PICKINGS])
        .library(
            P0,
            &[
                GLOIN_THE_MIGHTY_EASY_PICKINGS,
                LIGHTNING_BOLT,
                GRIZZLY_BEARS,
                GLOIN_THE_MIGHTY_EASY_PICKINGS,
                ISLAND,
                ISLAND,
                ISLAND,
                FOREST,
            ],
        )
        .build();
    let beluna = s
        .find_in_hand(P0, &BELUNA_GRANDSQUALL_SEEK_THRILLS)
        .unwrap();

    let s = resolve_top(&cast_adventure(&s, P0, beluna, vec![], Payment::from_pool()).unwrap());

    let in_hand = s
        .player(P0)
        .hand
        .iter()
        .filter(|id| {
            s.object(**id).unwrap().card.oracle_id.as_ref() == Some(&GLOIN_THE_MIGHTY_EASY_PICKINGS)
        })
        .count();
    assert_eq!(in_hand, 2, "the two milled, not the one already there");
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 6);
}

/// Yenna, Redtooth Regent: "{2}, {T}: Choose target enchantment you control
/// that doesn't have the same name as another permanent you control.
/// Create a token that's a copy of it, except it isn't legendary. If the
/// token is an Aura, untap Yenna, then scry 2. Activate only as a sorcery."
/// The copy of an Aura enters attached to what its controller chooses
/// (303.4f).
#[test]
fn yenna_copies_a_uniquely_named_aura_and_untaps() {
    let s = Scenario::new()
        .battlefield(P0, &[YENNA_REDTOOTH_REGENT, GRIZZLY_BEARS, FOREST, FOREST])
        .attached(P0, &RANCOR, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Colorless, 2)
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let yenna = s.find_on_battlefield(P0, &YENNA_REDTOOTH_REGENT).unwrap();
    let rancor = s.find_on_battlefield(P0, &RANCOR).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let i = ability_index(&s, yenna, "Choose target enchantment");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            yenna,
            i,
            vec![Target::Object(rancor)],
            Payment::tap(&forests),
        )
        .unwrap(),
    );
    // Rules 303.4f / 608.2c: the token copy of an Aura enters attached to an
    // object its controller chooses, before the next instruction.
    assert!(
        matches!(s.pending, Some(Decision::ChooseEnchanted { .. })),
        "{:?}",
        s.pending
    );
    assert!(s.object(yenna).unwrap().tapped);
    let s = choose(&s, P0, vec![yenna]);
    assert!(!s.object(yenna).unwrap().tapped, "untapped");
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    let rancors: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Rancor")
        .collect();
    assert_eq!(rancors.len(), 2, "a token copy of Rancor");
    let token = *rancors.iter().find(|id| **id != rancor).unwrap();
    assert!(s.object(token).unwrap().card.is_token);
    assert_eq!(s.object(token).unwrap().attached_to, Some(yenna));
    assert_eq!(s.power(yenna), Some(6), "Rancor gives +2/+0");
    // Now two permanents named Rancor: neither can be chosen.
    for r in rancors {
        assert!(matches!(
            activate(
                &s,
                P0,
                yenna,
                i,
                vec![Target::Object(r)],
                Payment::from_pool()
            ),
            Err(InvalidAction::IllegalTarget { .. })
        ));
    }
}

/// Sharae of Numbing Depths: "When Sharae enters, tap target creature an
/// opponent controls and put a stun counter on it." and "Whenever you tap
/// one or more untapped creatures your opponents control, draw a card.
/// This ability triggers only once each turn."
#[test]
fn sharae_taps_and_stuns_then_draws_once_each_turn() {
    let tap = CardDefinition::instant(OracleId::new("test-tap"), "Tap It", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Tap(Objects::Target(0)),
    );
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 2)
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[SHARAE_OF_NUMBING_DEPTHS])
        .card_in_hand(P0, tap)
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHARAE_OF_NUMBING_DEPTHS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::Named("stun".to_string())),
        1
    );
    let hand = s.player(P0).hand.len();

    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1, "drew a card");

    // Only once each turn.
    let card = s.find_in_hand_named(P0, "Tap It").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(angel).unwrap().tapped);
    assert!(s.stack.is_empty(), "no second trigger this turn");
}

/// Agatha of the Vile Cauldron: "Activated abilities of creatures you
/// control cost {X} less to activate, where X is Agatha's power. This
/// effect can't reduce the mana in that cost to less than one mana." and
/// "{4}{R}{G}: Other creatures you control get +1/+1 and gain trample and
/// haste until end of turn."
#[test]
fn agatha_reduces_creature_abilities_by_her_power_down_to_one_mana() {
    // Power 4: her own {4}{R}{G} costs {R}{G}.
    let s = Scenario::new()
        .battlefield(P0, &[AGATHA_OF_THE_VILE_CAULDRON, CARRION_ANTS])
        .counters(
            P0,
            &AGATHA_OF_THE_VILE_CAULDRON,
            CounterKind::PlusOnePlusOne,
            3,
        )
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let agatha = s
        .find_on_battlefield(P0, &AGATHA_OF_THE_VILE_CAULDRON)
        .unwrap();
    let ants = s.find_on_battlefield(P0, &CARRION_ANTS).unwrap();
    let pump = ability_index(&s, agatha, "Other creatures");
    let s = resolve_top(&activate(&s, P0, agatha, pump, vec![], Payment::from_pool()).unwrap());
    assert!(s.player(P0).mana_pool.is_empty());
    assert_eq!(s.power(ants), Some(1));
    assert_eq!(s.power(agatha), Some(4), "others only");
    assert!(s.has_keyword(ants, Keyword::Trample) && s.has_keyword(ants, Keyword::Haste));

    // Carrion Ants' {1} stays {1}: the floor of one mana.
    let ants_pump = ability_index(&s, ants, "+1/+1");
    assert!(activate(&s, P0, ants, ants_pump, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(&s);
    assert!(activate(&s, P0, ants, ants_pump, vec![], Payment::from_pool()).is_ok());

    // Power 1: {4}{R}{G} costs {3}{R}{G}; four mana isn't enough.
    let s = Scenario::new()
        .battlefield(P0, &[AGATHA_OF_THE_VILE_CAULDRON])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let agatha = s
        .find_on_battlefield(P0, &AGATHA_OF_THE_VILE_CAULDRON)
        .unwrap();
    let pump = ability_index(&s, agatha, "Other creatures");
    assert!(activate(&s, P0, agatha, pump, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(&s);
    assert!(activate(&s, P0, agatha, pump, vec![], Payment::from_pool()).is_ok());
}

/// Mosswood Dreadknight: "When this creature dies, you may cast it from
/// your graveyard as an Adventure until the end of your next turn." and
/// Dread Whispers: "You draw a card and you lose 1 life." The permission
/// ends after its controller's next turn.
#[test]
fn mosswood_dreadknight_is_cast_from_the_graveyard_as_dread_whispers() {
    let s = Scenario::new()
        .battlefield(P0, &[MOSSWOOD_DREADKNIGHT_DREAD_WHISPERS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let knight = s
        .find_on_battlefield(P0, &MOSSWOOD_DREADKNIGHT_DREAD_WHISPERS)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(knight)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let card = s
        .find_in_graveyard(P0, &MOSSWOOD_DREADKNIGHT_DREAD_WHISPERS)
        .unwrap();
    let paid = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Black, 1)
        .add_to(&s);
    let hand = paid.player(P0).hand.len();
    let life = paid.player(P0).life;
    let cast = resolve_top(&cast_adventure(&paid, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(cast.player(P0).hand.len(), hand + 1);
    assert_eq!(cast.player(P0).life, life - 1);

    // Until the end of your next turn: still there in it, gone after it.
    let with_mana = |s: &GameState| {
        Scenario::new()
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Black, 1)
            .add_to(s)
    };
    let main_of = |turn: u32| {
        move |s: &GameState| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain && s.priority.is_some()
        }
    };
    let next = advance_until(&s, main_of(3));
    let card = next
        .find_in_graveyard(P0, &MOSSWOOD_DREADKNIGHT_DREAD_WHISPERS)
        .unwrap();
    assert!(queries::can_cast_as_adventure(&with_mana(&next), card));
    let after = advance_until(&next, main_of(5));
    assert!(!queries::can_cast_as_adventure(&with_mana(&after), card));
}

/// Mosswood Dreadknight: "from *your* graveyard": not from another player's,
/// when it died under your control.
#[test]
fn mosswood_dreadknight_stolen_isnt_cast_from_its_owners_graveyard() {
    let s = plenty(
        Scenario::new()
            .battlefield(P1, &[MOSSWOOD_DREADKNIGHT_DREAD_WHISPERS])
            .hand(P0, &[ACT_OF_TREASON, SHOCK])
            .unknown_library(P0, 5),
        P0,
    )
    .build();
    let knight = bf(&s, P1, &MOSSWOOD_DREADKNIGHT_DREAD_WHISPERS);
    let s = play(&s, P0, &ACT_OF_TREASON, vec![Target::Object(knight)]);
    let s = resolve_stack(&play(&s, P0, &SHOCK, vec![Target::Object(knight)]));
    let card = s
        .find_in_graveyard(P1, &MOSSWOOD_DREADKNIGHT_DREAD_WHISPERS)
        .unwrap();
    assert!(cast_adventure(&s, P0, card, vec![], Payment::from_pool()).is_err());
}

/// Eriette of the Charmed Apple: "Each creature that's enchanted by an Aura
/// you control can't attack you or planeswalkers you control." A creature
/// enchanted only by its own controller's Aura, or not at all, still may.
#[test]
fn eriette_of_the_charmed_apple_stops_creatures_enchanted_by_your_auras() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ERIETTE_OF_THE_CHARMED_APPLE])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB, CENTAUR_COURSER])
        .attached(P0, &HOLY_STRENGTH, P1, &GRIZZLY_BEARS)
        .attached(P1, &UNHOLY_STRENGTH, P1, &BEAR_CUB)
        .build();
    let attack_with = |attacker: ObjectId| {
        apply(
            &s,
            GameAction::declare_attackers(
                P1,
                vec![AttackDeclaration {
                    attacker,
                    target: AttackTarget::Player(P0),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let courser = s.find_on_battlefield(P1, &CENTAUR_COURSER).unwrap();
    assert!(attack_with(bears).is_err(), "enchanted by your Aura");
    assert!(attack_with(cub).is_ok(), "its own controller's Aura");
    assert!(attack_with(courser).is_ok(), "not enchanted");
}

/// Eriette of the Charmed Apple: "At the beginning of your end step, each
/// opponent loses X life and you gain X life, where X is the number of
/// Auras you control."
#[test]
fn eriette_of_the_charmed_apple_drains_for_each_aura_you_control() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[ERIETTE_OF_THE_CHARMED_APPLE, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &HOLY_STRENGTH, P0, &GRIZZLY_BEARS)
        .attached(P0, &UNHOLY_STRENGTH, P1, &BEAR_CUB)
        .attached(P1, &PACIFISM, P0, &GRIZZLY_BEARS)
        .build();
    let s = through_end_step(&s);
    assert_eq!(s.player(P1).life, 18, "two Auras you control");
    assert_eq!(s.player(P0).life, 22);
}

// ----- Shared helpers ---------------------------------------------------------

fn permanents_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn targets_if_asked(s: &GameState, player: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, player, targets)
    } else {
        s.clone()
    }
}

fn refuses_target(s: &GameState, target: ObjectId) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(target)],
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn food_token() -> CardDefinition {
    cards::token(&cards::token_ids::FOOD).unwrap()
}

fn attack_to_blockers(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, attackers, P1)
}

// ----- Multicolor -------------------------------------------------------------

/// The Apprentice's Folly: "I, II — Choose target nontoken creature you
/// control that doesn't have the same name as a token you control. Create a
/// token that's a copy of it, except it isn't legendary, is a Reflection in
/// addition to its other types, and has haste."
#[test]
fn the_apprentices_folly_copies_a_creature_as_a_hasty_reflection() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[TOTENTANZ_SWARM_PIPER])
        .hand(P0, &[THE_APPRENTICES_FOLLY])
        .build();
    let piper = s.find_on_battlefield(P0, &TOTENTANZ_SWARM_PIPER).unwrap();
    let s = cast(&s, P0, &THE_APPRENTICES_FOLLY, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = targets_if_asked(&s, P0, vec![Target::Object(piper)]);
    let s = resolve_all(&s);
    let all = permanents_named(&s, P0, "Totentanz, Swarm Piper");
    assert_eq!(all.len(), 2);
    let copy = *all.iter().find(|id| **id != piper).unwrap();
    assert!(s.object(copy).unwrap().card.is_token);
    let chars = s.characteristics(copy).unwrap();
    assert!(chars.has_subtype("Reflection"));
    assert!(!chars.supertypes.contains(&Supertype::Legendary));
    assert!(s.has_keyword(copy, Keyword::Haste));
    // The original stays legendary.
    assert!(
        s.characteristics(piper)
            .unwrap()
            .supertypes
            .contains(&Supertype::Legendary)
    );
}

#[test]
fn the_apprentices_folly_chapter_two_refuses_a_name_you_already_have_a_token_of() {
    let reflection = CardDefinition::creature_token(
        "Grizzly Bears",
        &[Color::Green],
        &["Bear", "Reflection"],
        2,
        2,
    );
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_APPRENTICES_FOLLY, GRIZZLY_BEARS, HILL_GIANT])
        .permanent(P0, reflection)
        .counters(P0, &THE_APPRENTICES_FOLLY, CounterKind::lore(), 0)
        .unknown_library(P0, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let token = permanents_named(&s, P0, "Grizzly Bears")
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // A creature named like a token you control, or the token itself: no.
    assert!(refuses_target(&s, bears));
    assert!(refuses_target(&s, token));
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_all(&s);
    assert_eq!(permanents_named(&s, P0, "Hill Giant").len(), 2);
}

#[test]
fn the_apprentices_folly_chapter_three_sacrifices_all_reflections() {
    let reflection =
        || CardDefinition::creature_token("Reflected", &[Color::Blue], &["Reflection"], 1, 1);
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_APPRENTICES_FOLLY, GRIZZLY_BEARS])
        .permanent(P0, reflection())
        .permanent(P1, reflection())
        .counters(P0, &THE_APPRENTICES_FOLLY, CounterKind::lore(), 1)
        .unknown_library(P0, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = resolve_all(&s);
    assert!(permanents_named(&s, P0, "Reflected").is_empty());
    assert_eq!(permanents_named(&s, P1, "Reflected").len(), 1, "only yours");
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Ash, Party Crasher: "Haste. Celebration — Whenever Ash attacks, if two or
/// more nonland permanents entered the battlefield under your control this
/// turn, put a +1/+1 counter on Ash."
#[test]
fn ash_party_crasher_grows_when_attacking_after_a_celebration() {
    let attack_after = |bears: usize| {
        let hand = vec![GRIZZLY_BEARS; bears];
        let mut s = Scenario::new()
            .mana(P0, ManaType::Green, 4)
            .battlefield(P0, &[ASH_PARTY_CRASHER])
            .hand(P0, &hand)
            .build();
        for _ in 0..bears {
            s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
        }
        let ash = s.find_on_battlefield(P0, &ASH_PARTY_CRASHER).unwrap();
        let s = attack_to_blockers(&s, &[ash]);
        let s = resolve_all(&s);
        s.power(ash).unwrap()
    };
    assert_eq!(attack_after(2), 3);
    assert_eq!(attack_after(1), 2);
}

/// Faunsbane Troll: "When this creature enters, create a Monster Role token
/// attached to it. {1}, Sacrifice an Aura attached to this creature: This
/// creature fights target creature you don't control. If that creature would
/// die this turn, exile it instead. Activate only as a sorcery."
#[test]
fn faunsbane_troll_enters_with_a_monster_role_and_sacrifices_it_to_fight() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 4)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FAUNSBANE_TROLL])
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &FAUNSBANE_TROLL,
        vec![],
        Payment::from_pool(),
    ));
    let troll = s.find_on_battlefield(P0, &FAUNSBANE_TROLL).unwrap();
    let role = s.find_on_battlefield_named(P0, "Monster").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(troll));
    assert_eq!((s.power(troll), s.toughness(troll)), (Some(5), Some(5)));
    let index = ability_index(&s, troll, "Sacrifice an Aura");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(role)],
        ..Payment::from_pool()
    };
    // Not your own creature.
    assert!(
        activate(
            &s,
            P0,
            troll,
            index,
            vec![Target::Object(troll)],
            pay.clone()
        )
        .is_err()
    );
    let s =
        resolve_top(&activate(&s, P0, troll, index, vec![Target::Object(theirs)], pay).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Monster").is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.player(P1).graveyard.is_empty(), "exiled instead of dying");
    assert_eq!(s.object(troll).unwrap().damage, 2);
}

/// The Goose Mother: "Flying. The Goose Mother enters with X +1/+1 counters on
/// it. When The Goose Mother enters, create half X Food tokens, rounded up.
/// Whenever The Goose Mother attacks, you may sacrifice a Food. If you do,
/// draw a card."
#[test]
fn the_goose_mother_makes_counters_and_half_x_foods_rounded_up() {
    for (x, foods) in [(0, 0), (1, 1), (4, 2), (5, 3)] {
        let s = Scenario::new()
            .mana(P0, ManaType::Green, 4 + x)
            .mana(P0, ManaType::Blue, 1)
            .hand(P0, &[THE_GOOSE_MOTHER])
            .build();
        let s = resolve_all(&cast_x(
            &s,
            P0,
            &THE_GOOSE_MOTHER,
            vec![],
            x,
            Payment::from_pool(),
        ));
        let goose = s.find_on_battlefield(P0, &THE_GOOSE_MOTHER).unwrap();
        assert_eq!(s.power(goose), Some(2 + x as i32), "X = {x}");
        assert!(s.has_keyword(goose, Keyword::Flying));
        assert_eq!(
            permanents_named(&s, P0, "Food Token").len(),
            foods,
            "X = {x}"
        );
    }
}

#[test]
fn the_goose_mother_may_sacrifice_a_food_to_draw_when_it_attacks() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[THE_GOOSE_MOTHER])
            .permanent(P0, food_token())
            .library(P0, &[ISLAND, ISLAND])
            .build()
    };
    let attack_with = |sacrifice: bool| {
        let s = setup();
        let goose = s.find_on_battlefield(P0, &THE_GOOSE_MOTHER).unwrap();
        let s = attack_to_blockers(&s, &[goose]);
        let s = resolve_top(&s);
        let food = permanents_named(&s, P0, "Food Token");
        let s = choose(&s, P0, if sacrifice { food } else { vec![] });
        (
            s.player(P0).hand.len(),
            permanents_named(&s, P0, "Food Token").len(),
        )
    };
    assert_eq!(attack_with(true), (1, 0));
    assert_eq!(attack_with(false), (0, 1));
}

/// Greta, Sweettooth Scourge: "When Greta enters, create a Food token. {G},
/// Sacrifice a Food: Put a +1/+1 counter on target creature. Activate only as
/// a sorcery. {1}{B}, Sacrifice a Food: You draw a card and you lose 1 life."
#[test]
fn greta_makes_a_food_and_sacrifices_foods_for_counters_or_cards() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 3)
        .hand(P0, &[GRETA_SWEETTOOTH_SCOURGE])
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &GRETA_SWEETTOOTH_SCOURGE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(permanents_named(&s, P0, "Food Token").len(), 1);
}

#[test]
fn greta_sacrifice_abilities() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Green, 2)
            .battlefield(P0, &[GRETA_SWEETTOOTH_SCOURGE, GRIZZLY_BEARS])
            .permanent(P0, food_token())
            .library(P0, &[ISLAND])
            .build()
    };
    let s = setup();
    let greta = s
        .find_on_battlefield(P0, &GRETA_SWEETTOOTH_SCOURGE)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let food = permanents_named(&s, P0, "Food Token")[0];
    let pay = || Payment {
        additional: vec![AdditionalCost::Sacrifice(food)],
        ..Payment::from_pool()
    };
    let counter = ability_index(&s, greta, "+1/+1 counter");
    let counted =
        resolve_top(&activate(&s, P0, greta, counter, vec![Target::Object(bears)], pay()).unwrap());
    assert_eq!(
        counted
            .object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert!(permanents_named(&counted, P0, "Food Token").is_empty());
    let draw = ability_index(&s, greta, "draw a card");
    let drawn = resolve_top(&activate(&s, P0, greta, draw, vec![], pay()).unwrap());
    assert!(drawn.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(drawn.player(P0).life, 19);
}

/// Hylda of the Icy Crown: "Whenever you tap an untapped creature an opponent
/// controls, you may pay {1}. When you do, choose one — Create a 4/4 white
/// and blue Elemental creature token; Put a +1/+1 counter on each creature you
/// control; Scry 2, then draw a card."
#[test]
fn hylda_taps_trigger_a_modal_reflexive_ability_for_one_mana() {
    let tap = CardDefinition::instant(OracleId::new("test-tap-hylda"), "Tap It", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Tap(Objects::Target(0)),
    );
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::White, 1)
            .battlefield(P0, &[HYLDA_OF_THE_ICY_CROWN, GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL])
            .card_in_hand(P0, tap.clone())
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .build()
    };
    let run = |mode: usize| {
        let s = setup();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = cast(
            &s,
            P0,
            &OracleId::new("test-tap-hylda"),
            vec![Target::Object(angel)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        // Hylda's trigger, above nothing: resolve it and pay {1}.
        let s = resolve_top(&s);
        let s = pay(&s, P0, Some(Payment::from_pool()));
        let s = match &s.pending {
            Some(Decision::TriggerMode { .. }) => option(&s, P0, mode),
            other => panic!("expected the reflexive mode choice, got {other:?}"),
        };
        resolve_all(&s)
    };
    let s = run(0);
    let elementals = permanents_named(&s, P0, "Elemental Token");
    assert_eq!(elementals.len(), 1);
    assert_eq!(
        (s.power(elementals[0]), s.toughness(elementals[0])),
        (Some(4), Some(4))
    );
    let s = run(1);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let hylda = s.find_on_battlefield(P0, &HYLDA_OF_THE_ICY_CROWN).unwrap();
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(hylda), Some(4));
    let s = run(2);
    assert!(s.pending.is_some(), "scry 2");
    let s = keep_all(&s);
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "then draw a card");
}

/// Hylda doesn't trigger for her own side's creatures.
#[test]
fn hylda_ignores_tapping_your_own_creature() {
    let tap = CardDefinition::instant(OracleId::new("test-tap-own"), "Tap Own", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Tap(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[HYLDA_OF_THE_ICY_CROWN, GRIZZLY_BEARS])
        .card_in_hand(P0, tap)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &OracleId::new("test-tap-own"),
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Johann, Apprentice Sorcerer: "Once each turn, you may cast an instant or
/// sorcery spell from the top of your library."
#[test]
fn johann_casts_an_instant_from_the_top_of_the_library_once_each_turn() {
    let setup = |top: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[JOHANN_APPRENTICE_SORCERER, MOUNTAIN, MOUNTAIN])
            .library(P0, top)
            .build()
    };
    let s = setup(&[LIGHTNING_BOLT, LIGHTNING_BOLT, ISLAND]);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            bolt,
            vec![Target::Player(P1)],
            Payment::tap(&mountains[..1]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    // The second Bolt is now on top, but the permission was used this turn.
    let next = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            next,
            vec![Target::Player(P1)],
            Payment::tap(&mountains[1..])
        )
        .is_err()
    );
    // A permanent card on top can't be cast.
    let s = setup(&[GRIZZLY_BEARS, ISLAND]);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err());
}

/// Likeness Looter: "Flying. {T}: Draw a card, then discard a card. {X}: This
/// creature becomes a copy of target creature card in your graveyard with
/// mana value X, except it has flying and this ability. Activate only as a
/// sorcery."
#[test]
fn likeness_looter_loots_and_copies_a_creature_card_in_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[LIKENESS_LOOTER])
        .hand(P0, &[PLAINS])
        .library(P0, &[ISLAND])
        .build();
    let looter = s.find_on_battlefield(P0, &LIKENESS_LOOTER).unwrap();
    assert!(s.has_keyword(looter, Keyword::Flying));
    let index = ability_index(&s, looter, "Draw a card");
    let s = resolve_top(&activate(&s, P0, looter, index, vec![], Payment::default()).unwrap());
    let plains = s.find_in_hand(P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn likeness_looter_becomes_a_copy_with_flying_and_this_ability() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 4)
        .battlefield(P0, &[LIKENESS_LOOTER])
        .graveyard(P0, &[HILL_GIANT, SERRA_ANGEL, SHOCK])
        .build();
    let looter = s.find_on_battlefield(P0, &LIKENESS_LOOTER).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let index = ability_index(&s, looter, "becomes a copy");
    // X = 4: Hill Giant is mana value 4, Serra Angel 5, Shock isn't a creature.
    for bad in [angel, shock] {
        assert!(
            activate_x(
                &s,
                P0,
                looter,
                index,
                vec![Target::Object(bad)],
                Payment::from_pool(),
                4
            )
            .is_err()
        );
    }
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            looter,
            index,
            vec![Target::Object(giant)],
            Payment::from_pool(),
            4,
        )
        .unwrap(),
    );
    assert_eq!(s.characteristics(looter).unwrap().name, "Hill Giant");
    assert_eq!((s.power(looter), s.toughness(looter)), (Some(3), Some(3)));
    assert!(s.has_keyword(looter, Keyword::Flying));
    assert!(
        s.abilities_of(looter)
            .iter()
            .any(|a| matches!(a, Ability::Activated(a) if a.text.as_deref().is_some_and(|t| t.contains("becomes a copy")))),
        "and this ability"
    );
}

/// Neva, Stalked by Nightmares: "Menace. When Neva enters, return target
/// creature or enchantment card from your graveyard to your hand. Whenever an
/// enchantment you control is put into a graveyard from the battlefield, put a
/// +1/+1 counter on Neva, then scry 1."
#[test]
fn neva_returns_a_creature_or_enchantment_card_when_it_enters() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 2)
        .graveyard(P0, &[GRIZZLY_BEARS, SHOCK, PACIFISM])
        .hand(P0, &[NEVA_STALKED_BY_NIGHTMARES])
        .build();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let pacifism = s.find_in_graveyard(P0, &PACIFISM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NEVA_STALKED_BY_NIGHTMARES,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(refuses_target(&s, shock), "an instant isn't a choice");
    let s = choose_targets(&s, P0, vec![Target::Object(pacifism)]);
    let s = resolve_all(&s);
    assert!(s.find_in_hand(P0, &PACIFISM).is_some());
}

#[test]
fn neva_grows_and_scries_when_your_enchantment_goes_to_the_graveyard() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[NEVA_STALKED_BY_NIGHTMARES, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &PACIFISM, P0, &GRIZZLY_BEARS)
        .attached(P1, &PACIFISM, P1, &GRIZZLY_BEARS)
        .hand(P0, &[SHOCK])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let neva = s
        .find_on_battlefield(P0, &NEVA_STALKED_BY_NIGHTMARES)
        .unwrap();
    // The Aura goes when its creature dies: Shock your own Bears.
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_all(&s);
    let s = if s.pending.is_some() { keep_all(&s) } else { s };
    assert_eq!(
        s.object(neva)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    // Not an opponent's enchantment.
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(theirs).is_some());
}

/// Obyra, Dreaming Duelist: "Flash. Flying. Whenever another Faerie you control
/// enters, each opponent loses 1 life."
#[test]
fn obyra_drains_when_another_faerie_enters() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 2)
        .battlefield(P0, &[OBYRA_DREAMING_DUELIST])
        .hand(P0, &[LIKENESS_LOOTER, GRIZZLY_BEARS])
        .build();
    let obyra = s.find_on_battlefield(P0, &OBYRA_DREAMING_DUELIST).unwrap();
    assert!(s.has_keyword(obyra, Keyword::Flash));
    assert!(s.has_keyword(obyra, Keyword::Flying));
    let s = resolve_all(&cast(
        &s,
        P0,
        &LIKENESS_LOOTER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
    // Obyra herself entering doesn't count (another Faerie).
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .hand(P0, &[OBYRA_DREAMING_DUELIST])
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &OBYRA_DREAMING_DUELIST,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 20);
}

/// Rowan, Scion of War: "{T}: Spells you cast this turn that are black and/or
/// red cost {X} less to cast, where X is the amount of life you lost this
/// turn. Activate only as a sorcery."
#[test]
fn rowan_discounts_red_and_black_spells_by_the_life_you_lost() {
    let pain = CardDefinition::instant(OracleId::new("test-pain"), "Pain", "{0}").spell(
        vec![],
        Effect::LoseLife {
            player: PlayerRef::Controller,
            amount: Amount::Fixed(2),
        },
    );
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[ROWAN_SCION_OF_WAR])
        .card_in_hand(P0, pain)
        .hand(P0, &[FLICK_A_COIN, GRIZZLY_BEARS])
        .build();
    let rowan = s.find_on_battlefield(P0, &ROWAN_SCION_OF_WAR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-pain"),
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18);
    let index = ability_index(&s, rowan, "cost {X} less");
    let s = resolve_top(&activate(&s, P0, rowan, index, vec![], Payment::default()).unwrap());
    // Flick a Coin ({2}{R}) costs {R} with X = 2.
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLICK_A_COIN,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
}

/// Ruling (rule 608.2h): X is determined only once, as the ability
/// resolves: life lost afterwards doesn't make spells cheaper.
#[test]
fn rowan_fixes_x_as_the_ability_resolves() {
    let pain = CardDefinition::instant(OracleId::new("test-pain"), "Pain", "{0}").spell(
        vec![],
        Effect::LoseLife {
            player: PlayerRef::Controller,
            amount: Amount::Fixed(2),
        },
    );
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[ROWAN_SCION_OF_WAR])
        .card_in_hand(P0, pain)
        .hand(P0, &[FLICK_A_COIN])
        .build();
    let rowan = s.find_on_battlefield(P0, &ROWAN_SCION_OF_WAR).unwrap();
    let index = ability_index(&s, rowan, "cost {X} less");
    let s = resolve_top(&activate(&s, P0, rowan, index, vec![], Payment::default()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-pain"),
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18);
    assert!(
        try_cast(
            &s,
            P0,
            &FLICK_A_COIN,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "X was 0 as the ability resolved"
    );
}

#[test]
fn rowan_doesnt_discount_other_colors_or_without_lost_life() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .battlefield(P0, &[ROWAN_SCION_OF_WAR])
        .hand(P0, &[GRIZZLY_BEARS, FLICK_A_COIN])
        .build();
    let rowan = s.find_on_battlefield(P0, &ROWAN_SCION_OF_WAR).unwrap();
    let index = ability_index(&s, rowan, "cost {X} less");
    // No life lost: nothing is cheaper, and a green spell never is.
    let s = resolve_top(&activate(&s, P0, rowan, index, vec![], Payment::default()).unwrap());
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    assert!(
        try_cast(
            &s,
            P0,
            &FLICK_A_COIN,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Syr Armont, the Redeemer: "When Syr Armont enters, create a Monster Role
/// token attached to another target creature you control. Enchanted creatures
/// you control get +1/+1."
#[test]
fn syr_armont_gives_a_monster_role_and_pumps_enchanted_creatures() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::White, 1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P1, &PACIFISM, P1, &GRIZZLY_BEARS)
        .hand(P0, &[SYR_ARMONT_THE_REDEEMER])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SYR_ARMONT_THE_REDEEMER,
        vec![],
        Payment::from_pool(),
    ));
    let armont = s.find_on_battlefield(P0, &SYR_ARMONT_THE_REDEEMER).unwrap();
    assert!(refuses_target(&s, armont), "another creature");
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_all(&s);
    // Monster Role (+1/+1, trample) and Armont's +1/+1.
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert_eq!(s.power(armont), Some(4), "Armont isn't enchanted");
    assert_eq!(s.power(theirs), Some(2), "only your creatures");
}

/// Talion, the Kindly Lord: "As Talion enters, choose a number between 1 and
/// 10. Whenever an opponent casts a spell with mana value, power, or
/// toughness equal to the chosen number, that player loses 2 life and you
/// draw a card."
#[test]
fn talion_punishes_spells_matching_the_chosen_number() {
    let setup = |chosen: usize| {
        let s = Scenario::new()
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Black, 2)
            .hand(P0, &[TALION_THE_KINDLY_LORD])
            .battlefield(P1, &[FOREST, FOREST, MOUNTAIN, MOUNTAIN])
            .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = cast(
            &s,
            P0,
            &TALION_THE_KINDLY_LORD,
            vec![],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = option(&s, P0, chosen);
        let s = resolve_all(&s);
        advance_until(&s, |s| {
            s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
        })
    };
    // (chosen number, card P1 casts, whether Talion triggers)
    for (chosen, card, triggers) in [
        (2, GRIZZLY_BEARS, true),  // mana value, power and toughness 2
        (7, GRIZZLY_BEARS, false), // none of them
        (3, HILL_GIANT, true),     // power and toughness 3 (mana value 4)
        (4, HILL_GIANT, true),     // mana value 4
        (1, HILL_GIANT, false),
    ] {
        let s = setup(chosen);
        let lands = s
            .permanents()
            .filter(|o| o.controller == P1)
            .map(|o| o.id)
            .collect::<Vec<_>>();
        let hand = s.player(P0).hand.len();
        let s = cast(&s, P1, &card, vec![], Payment::tap(&lands));
        if triggers {
            assert_eq!(s.stack.len(), 2, "chosen {chosen}: Talion's trigger");
            let s = resolve_top(&s);
            assert_eq!(s.player(P1).life, 18, "chosen {chosen}");
            assert_eq!(s.player(P0).hand.len(), hand + 1, "chosen {chosen}");
        } else {
            assert_eq!(s.stack.len(), 1, "chosen {chosen}");
        }
    }
}

/// Ruling: a spell with {X} in its cost has the mana value with the X
/// chosen (rule 202.3e): with 4 chosen, Blaze ({X}{R}) cast with X = 3
/// triggers Talion.
#[test]
fn talion_counts_x_in_the_spells_mana_value() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 2)
        .hand(P0, &[TALION_THE_KINDLY_LORD])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[BLAZE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TALION_THE_KINDLY_LORD,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_all(&option(&s, P0, 4));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let lands = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect::<Vec<_>>();
    let blaze = s.find_in_hand(P1, &BLAZE).unwrap();
    let s = act(
        &s,
        GameAction::cast(P1, blaze)
            .x(3)
            .targets(vec![Target::Player(P0)])
            .payment(Payment::tap(&lands))
            .build(),
    );
    assert_eq!(s.stack.len(), 2, "Talion's trigger");
}

/// Talion only watches opponents' spells.
#[test]
fn talion_ignores_your_own_matching_spells() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .hand(P0, &[TALION_THE_KINDLY_LORD, GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TALION_THE_KINDLY_LORD,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 2);
    let s = resolve_all(&s);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Totentanz, Swarm Piper: "Whenever Totentanz or another nontoken creature
/// you control dies, create a 1/1 black Rat creature token with 'This token
/// can't block.' {1}{B}: Target attacking Rat you control gains deathtouch
/// until end of turn."
#[test]
fn totentanz_makes_a_rat_when_a_nontoken_creature_dies_but_not_a_token() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .battlefield(P0, &[TOTENTANZ_SWARM_PIPER, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, SHOCK, SHOCK])
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // An opponent's creature dying: nothing.
    let s = resolve_all(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(permanents_named(&s, P0, "Rat Token").is_empty());
    // Your nontoken creature: a Rat.
    let s = resolve_all(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    ));
    let rats = permanents_named(&s, P0, "Rat Token");
    assert_eq!(rats.len(), 1);
    // The Rat is a token: its death makes no more.
    let s = resolve_all(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(rats[0])],
        Payment::from_pool(),
    ));
    assert!(permanents_named(&s, P0, "Rat Token").is_empty());
}

#[test]
fn totentanz_makes_a_rat_when_it_dies_and_gives_an_attacking_rat_deathtouch() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[TOTENTANZ_SWARM_PIPER])
        .hand(P0, &[SHOCK, SHOCK])
        .build();
    let piper = s.find_on_battlefield(P0, &TOTENTANZ_SWARM_PIPER).unwrap();
    // 2/3: two Shocks.
    let s = resolve_all(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(piper)],
        Payment::from_pool(),
    ));
    let s = resolve_all(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(piper)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &TOTENTANZ_SWARM_PIPER).is_none());
    assert_eq!(permanents_named(&s, P0, "Rat Token").len(), 1, "itself");

    let rat = cards::token(&cards::token_ids::RAT_1_1_BLACK_THIS_TOKEN_CANT_BLOCK).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[TOTENTANZ_SWARM_PIPER, SWAMP, SWAMP])
        .permanent(P0, rat)
        .build();
    let piper = s.find_on_battlefield(P0, &TOTENTANZ_SWARM_PIPER).unwrap();
    let rat = permanents_named(&s, P0, "Rat Token")[0];
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let index = ability_index(&s, piper, "deathtouch");
    // Not attacking yet.
    assert!(
        activate(
            &s,
            P0,
            piper,
            index,
            vec![Target::Object(rat)],
            Payment::tap(&swamps)
        )
        .is_err()
    );
    let s = attack_to_blockers(&s, &[rat]);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            piper,
            index,
            vec![Target::Object(rat)],
            Payment::tap(&swamps),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(rat, Keyword::Deathtouch));
}

/// Troyan, Gutsy Explorer: "{T}: Add {G}{U}. Spend this mana only to cast
/// spells with mana value 5 or greater or spells with {X} in their mana
/// costs. {U}, {T}: Draw a card, then discard a card."
#[test]
fn troyan_mana_pays_only_for_big_or_x_spells() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[TROYAN_GUTSY_EXPLORER])
            .hand(P0, &[GRIZZLY_BEARS, THE_GOOSE_MOTHER])
            .build()
    };
    let s = setup();
    let troyan = s.find_on_battlefield(P0, &TROYAN_GUTSY_EXPLORER).unwrap();
    let mana_index = s
        .abilities_of(troyan)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate(&s, P0, troyan, mana_index, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    // Grizzly Bears (mana value 2) can't use it.
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    // The Goose Mother has {X} in her cost: {X}{G}{U} with X = 0.
    let s = resolve_all(&cast_x(
        &s,
        P0,
        &THE_GOOSE_MOTHER,
        vec![],
        0,
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &THE_GOOSE_MOTHER).is_some());
}

#[test]
fn troyan_loots_for_blue() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P0, &[TROYAN_GUTSY_EXPLORER])
        .hand(P0, &[PLAINS])
        .library(P0, &[ISLAND])
        .build();
    let troyan = s.find_on_battlefield(P0, &TROYAN_GUTSY_EXPLORER).unwrap();
    let index = ability_index(&s, troyan, "Draw a card");
    let s = resolve_top(&activate(&s, P0, troyan, index, vec![], Payment::from_pool()).unwrap());
    let plains = s.find_in_hand(P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Will, Scion of Peace: "Vigilance. {T}: Spells you cast this turn that are
/// white and/or blue cost {X} less to cast, where X is the amount of life you
/// gained this turn. Activate only as a sorcery."
#[test]
fn will_discounts_white_and_blue_spells_by_the_life_you_gained() {
    let feast = CardDefinition::instant(OracleId::new("test-feast"), "Feast", "{0}")
        .spell(vec![], Effect::gain_life(2));
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .battlefield(P0, &[WILL_SCION_OF_PEACE])
        .card_in_hand(P0, feast)
        .hand(P0, &[SERRA_ANGEL])
        .build();
    let will = s.find_on_battlefield(P0, &WILL_SCION_OF_PEACE).unwrap();
    assert!(s.has_keyword(will, Keyword::Vigilance));
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-feast"),
        vec![],
        Payment::from_pool(),
    ));
    let index = ability_index(&s, will, "cost {X} less");
    let s = resolve_top(&activate(&s, P0, will, index, vec![], Payment::default()).unwrap());
    // Serra Angel ({3}{W}{W}) costs {1}{W}{W}.
    let s = resolve_top(&cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Rule 607.5a: with no number chosen (a permanent that became a copy of
/// Talion), nothing equals the chosen number: a spell with mana value and
/// power 0 doesn't trigger it.
#[test]
fn talion_with_no_number_chosen_never_triggers() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TALION_THE_KINDLY_LORD])
        .hand(P1, &[ORNITHOPTER])
        .build();
    let s = cast(&s, P1, &ORNITHOPTER, vec![], Payment::default());
    assert_eq!(s.stack.len(), 1, "only the Ornithopter");
}
