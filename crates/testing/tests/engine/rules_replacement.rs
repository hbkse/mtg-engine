//! Replacement and prevention effects (rules 614-616): regeneration,
//! skipping, draw replacements, unpreventable damage, "that much plus N"
//! with N an amount (614.1a).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// Rules 614.1a / 611.2a / 113.1b: "until end of turn, if one or more
/// tokens would be created under your control, twice that many of those
/// tokens are created instead": a replacement effect a resolved ability
/// gave a player for a duration.
#[test]
fn a_replacement_a_player_gets_until_end_of_turn() {
    let token = CardDefinition::creature_token("Test Thopter", &[], &["Thopter"], 1, 1);
    let doubling = CardDefinition::sorcery(OracleId::new("test-doubling"), "Test Doubling", "{0}")
        .spell(
            vec![],
            Effect::player_gets(
                PlayerRef::Controller,
                StaticAbility::Replace {
                    event: ProposedEvent::TokensCreated {
                        by: Who::You,
                        what: None,
                    },
                    instead: Instead::Double,
                },
            ),
        );
    let maker = CardDefinition::sorcery(OracleId::new("test-maker"), "Test Maker", "{0}")
        .spell(vec![], Effect::create_tokens(token, 1));
    let s = Scenario::new()
        .card_in_hand(P0, doubling)
        .card_in_hand(P0, maker)
        .build();
    let card = s.find_in_hand_named(P0, "Test Doubling").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let card = s.find_in_hand_named(P0, "Test Maker").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let thopters = s
        .battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == "Test Thopter")
        .count();
    assert_eq!(thopters, 2);
}

/// Rules 614.1c / 611.2a: "lands you control enter tapped this turn", a
/// resolved effect: a land played afterward enters tapped, a nonland
/// permanent doesn't, and it ends with the turn.
#[test]
fn lands_you_control_enter_tapped_this_turn() {
    let slow = CardDefinition::sorcery(OracleId::new("test-slow"), "Test Slow", "{0}").spell(
        vec![],
        Effect::this_turn_only(StaticAbility::EntersTapped {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        }),
    );
    let s = Scenario::new()
        .card_in_hand(P0, slow)
        .hand(P0, &[FOREST, BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let card = s.find_in_hand_named(P0, "Test Slow").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let s = play_land(&s, P0, &FOREST);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.object(bear).unwrap().tapped);
    // It lasts this turn only.
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(s.command.is_empty());
}

/// Rules 614.1c / 611.2a / 113.1b: "permanents enter tapped this turn", a
/// resolved effect giving its controller a replacement effect for the
/// turn: any player's permanent entering afterward enters tapped, one
/// already there stays untapped (Due Respect's ruling), and it ends with
/// the turn.
#[test]
fn rule_614_1c_permanents_enter_tapped_this_turn() {
    let respect = CardDefinition::instant(OracleId::new("test-respect"), "Respect", "{0}").spell(
        vec![],
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::EntersTapped {
            filter: ObjectFilter::permanent(),
        })]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, respect)
        .hand(P0, &[FOREST, BEAR_CUB])
        .hand(P1, &[BEAR_CUB])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[FOREST, FOREST])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let card = s.find_in_hand_named(P0, "Respect").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(!s.object(lions).unwrap().tapped);
    let s = play_land(&s, P0, &FOREST);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.object(bear).unwrap().tapped);
    // It lasts this turn only.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let s = resolve_top(&cast(&s, P1, &BEAR_CUB, vec![], Payment::tap(&forests)));
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(!s.object(theirs).unwrap().tapped, "a later turn");
}

/// A permanent of P0's that exiles with itself the cards `what` describes
/// as they'd be put into a graveyard, and a sorcery making each opponent
/// discard a card.
fn exile_with_source_from(what: ObjectFilter) -> GameState {
    let keeper = CardDefinition::enchantment(OracleId::new("test-keeper"), "Test Keeper", "{B}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard { what },
            instead: Instead::ExileWithSource(None),
        }));
    let raze = CardDefinition::sorcery(OracleId::new("test-raze"), "Test Raze", "{0}").spell(
        vec![],
        Effect::Discard {
            player: PlayerRef::EachOpponent,
            count: Some(Amount::Fixed(1)),
        },
    );
    let s = Scenario::new()
        .permanent(P0, keeper)
        .card_in_hand(P0, raze)
        .hand(P1, &[BEAR_CUB])
        .build();
    let card = s.find_in_hand_named(P0, "Test Raze").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
    resolve_top(&s)
}

/// Rules 614.1a / 607.2a: exiling "with" the source replaces a move to a
/// graveyard from the zone its filter names: "from anywhere" catches a
/// discarded card; a filter about creatures that would die (permanents)
/// doesn't.
#[test]
fn exiling_with_the_source_replaces_a_move_from_the_zone_its_filter_names() {
    let s = exile_with_source_from(
        ObjectFilter::in_zone(FilterZone::Any).owned_by(ControllerFilter::Opponent),
    );
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
    let keeper = s.find_on_battlefield_named(P0, "Test Keeper").unwrap();
    assert_eq!(s.object(keeper).unwrap().exiled_with.len(), 1);
    let s = exile_with_source_from(ObjectFilter::creature().opponent_controls());
    assert!(
        s.find_in_graveyard(P1, &BEAR_CUB).is_some(),
        "a creature card in a hand isn't a creature that would die"
    );
}

/// Rules 614.1a / 700.4: "if [a creature] would die, [put it somewhere]
/// instead" is about a creature going from the battlefield to a graveyard:
/// a creature card discarded from a hand isn't replaced, whatever it would
/// do instead. "If [this card] would be put into a graveyard from
/// anywhere" (a filter of any zone) is.
#[test]
fn rule_700_4_a_would_die_replacement_ignores_a_discarded_card() {
    let insteads = [
        Instead::Exile,
        Instead::ShuffleIntoLibrary,
        Instead::PutOnTopOfLibrary,
        Instead::PutOnBottomOfLibrary,
    ];
    let discard_it = || {
        CardDefinition::sorcery(OracleId::new("test-raze"), "Test Raze", "{0}").spell(
            vec![],
            Effect::Discard {
                player: PlayerRef::EachOpponent,
                count: Some(Amount::Fixed(1)),
            },
        )
    };
    for instead in insteads {
        for (what, replaced) in [
            (ObjectFilter::attached_self(), false),
            (ObjectFilter::in_zone(FilterZone::Any).this(), true),
        ] {
            let chosen = CardDefinition::creature(
                OracleId::new("test-chosen"),
                "Chosen",
                "{0}",
                &["Elf"],
                2,
                2,
            )
            .with_ability(Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::PutIntoGraveyard { what },
                instead: instead.clone(),
            }));
            let s = Scenario::new()
                .card_in_hand(P0, discard_it())
                .card_in_hand(P1, chosen)
                .library(P1, &[FOREST, FOREST])
                .build();
            let card = s.find_in_hand_named(P0, "Test Raze").unwrap();
            let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
            let in_graveyard = s
                .player(P1)
                .graveyard
                .iter()
                .any(|id| s.object(*id).unwrap().card.name == "Chosen");
            assert_eq!(in_graveyard, !replaced, "{instead:?}, replaced: {replaced}");
        }
    }
    // A creature an opponent controls that would die: not a discarded card.
    let warden = CardDefinition::enchantment(OracleId::new("test-warden"), "Warden", "{0}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::creature().opponent_controls(),
            },
            instead: Instead::Exile,
        }));
    let s = Scenario::new()
        .permanent(P0, warden)
        .card_in_hand(P0, discard_it())
        .hand(P1, &[BEAR_CUB])
        .build();
    let card = s.find_in_hand_named(P0, "Test Raze").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Rules 614.1a / 700.4: "if this creature would die, put it on the bottom
/// of its owner's library instead" replaces its dying.
#[test]
fn rule_614_1a_a_dying_creature_goes_to_the_bottom_of_the_library_instead() {
    let chosen = CardDefinition::creature(
        OracleId::new("test-chosen"),
        "Chosen",
        "{0}",
        &["Elf"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::attached_self(),
        },
        instead: Instead::PutOnBottomOfLibrary,
    }));
    let s = Scenario::new()
        .permanent(P1, chosen)
        .library(P1, &[FOREST, FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let chosen = s.find_on_battlefield_named(P1, "Chosen").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(chosen)],
        Payment::from_pool(),
    ));
    let bottom = *s.player(P1).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Chosen");
}

/// Rules 614.1 / 603.2c: a permanent with "if a creature an opponent
/// controls would die, exile it instead" destroyed at the same time as such
/// creatures still exiles them (one event, however the engine orders the
/// moves); destroyed by an earlier instruction, it no longer applies to a
/// later one.
#[test]
fn a_replacement_applies_to_events_simultaneous_with_its_sources_departure() {
    let warden = || {
        CardDefinition::creature(
            OracleId::new("test-warden"),
            "Warden",
            "{0}",
            &["Rat"],
            1,
            1,
        )
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::creature().opponent_controls(),
            },
            instead: Instead::Exile,
        }))
    };
    let one_by_one = CardDefinition::sorcery(OracleId::new("test-twice"), "Twice", "{0}").spell(
        vec![TargetSpec::creature(), TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::Destroy(Objects::Target(1)),
        ]),
    );
    let s = Scenario::new()
        .permanent(P0, warden())
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[WRATH_OF_GOD])
        .card_in_hand(P0, one_by_one)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let together = resolve_top(&cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    assert!(
        together.find_in_graveyard(P1, &BEAR_CUB).is_none(),
        "exiled"
    );
    let warden = s.find_on_battlefield_named(P0, "Warden").unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Twice").unwrap();
    let apart = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(warden), Target::Object(cub)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(apart.find_in_graveyard(P1, &BEAR_CUB).is_some(), "died");
}

/// Rule 614.12: permanents put onto the battlefield at the same time don't
/// get each other's "enters with" counters; one already there gives them.
#[test]
fn permanents_entering_together_dont_get_each_others_enters_with_counters() {
    let horn = || {
        CardDefinition::creature(OracleId::new("test-horn"), "Horn", "{0}", &["Rat"], 1, 1)
            .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
                filter: ObjectFilter::creature().you_control().other(),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
                condition: None,
            }))
    };
    let raise = || {
        CardDefinition::sorcery(OracleId::new("test-raise"), "Raise", "{0}").spell(
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .any_type(&[CardType::Creature]),
                ),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
    };
    let returned = |s: GameState| {
        let card = s.find_in_hand_named(P0, "Raise").unwrap();
        resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap())
    };
    let together = returned(
        Scenario::new()
            .card_in_graveyard(P0, horn())
            .graveyard(P0, &[BEAR_CUB])
            .card_in_hand(P0, raise())
            .build(),
    );
    let cub = together.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(together.power(cub), Some(2), "entered with Horn");
    let after = returned(
        Scenario::new()
            .permanent(P0, horn())
            .graveyard(P0, &[BEAR_CUB])
            .card_in_hand(P0, raise())
            .build(),
    );
    let cub = after.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(after.power(cub), Some(3), "Horn was already there");
}

fn shield_skeletons(s: &GameState) -> (GameState, ObjectId) {
    let skel = s.find_on_battlefield(P0, &DRUDGE_SKELETONS).unwrap();
    let s = activate(s, P0, skel, 0, vec![], Payment::from_pool()).unwrap();
    (resolve_top(&s), skel)
}

/// Rules 614.8 / 701.19a: a regeneration shield replaces the next
/// destruction (here by lethal damage, 704.5g): damage is removed, the
/// creature is tapped, and the shield is used up.
#[test]
fn regeneration_replaces_destruction_once() {
    let s = Scenario::new()
        .battlefield(P0, &[DRUDGE_SKELETONS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let (s, skel) = shield_skeletons(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(skel)],
        Payment::from_pool(),
    ));
    let o = s.object(skel).expect("regenerated, same object");
    assert!(o.is_on_battlefield() && o.tapped);
    assert_eq!(o.damage, 0);
    // The shield is gone: the next lethal damage destroys it.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(skel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &DRUDGE_SKELETONS).is_some());
}

/// Rule 701.19c: "They can't be regenerated": the shield isn't applied.
#[test]
fn wrath_of_god_ignores_regeneration_shields() {
    let s = Scenario::new()
        .battlefield(P0, &[DRUDGE_SKELETONS])
        .hand(P0, &[WRATH_OF_GOD])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::White, 4)
        .build();
    let (s, _) = shield_skeletons(&s);
    let s = resolve_top(&cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &DRUDGE_SKELETONS).is_some());
}

/// Rules 614.8 / 506.4: a regenerated blocker is removed from combat.
#[test]
fn regenerated_blocker_leaves_combat() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DRUDGE_SKELETONS, SWAMP])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let skel = s.find_on_battlefield(P0, &DRUDGE_SKELETONS).unwrap();
    let bears = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, skel, bears);
    let s = advance_until(&s, |s| s.priority == Some(P0));
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let s = activate_for_mana(&s, P0, swamp, 0, Payment::from_pool(), ManaType::Black).unwrap();
    let (s, _) = shield_skeletons(&s);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let o = s.object(skel).expect("regenerated");
    assert!(o.tapped && o.blocking.is_empty());
    assert!(s.object(bears).unwrap().blocked, "509.1h: stays blocked");
}

/// An animated Mountain (Crackling Emergence on it) for P0, and P1 with
/// red mana and `hand`.
fn emergence_on_mountain(hand: &[OracleId]) -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .attached(P0, &CRACKLING_EMERGENCE, P0, &MOUNTAIN)
        .hand(P1, hand)
        .mana(P1, ManaType::Red, 3)
        .active_player(P1)
        .build();
    let land = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let aura = s.find_on_battlefield(P0, &CRACKLING_EMERGENCE).unwrap();
    (s, land, aura)
}

/// Rules 614.1a / 701.8: "if enchanted land would be destroyed, instead
/// ...": the destruction by an effect doesn't happen and the effect does.
#[test]
fn destruction_by_an_effect_is_replaced() {
    let (s, land, aura) = emergence_on_mountain(&[STONE_RAIN]);
    let s = resolve_top(&cast(
        &s,
        P1,
        &STONE_RAIN,
        vec![Target::Object(land)],
        Payment::from_pool(),
    ));
    assert!(s.object(land).is_some_and(|o| o.is_on_battlefield()));
    assert!(s.object(aura).is_none(), "the Aura was sacrificed");
    assert!(s.find_in_graveyard(P0, &CRACKLING_EMERGENCE).is_some());
    assert!(s.has_keyword(land, Keyword::Indestructible));
    assert!(!s.is_creature(land));
}

/// Rules 701.8b / 704.5g: lethal damage destroys a permanent too, so the
/// same replacement applies.
#[test]
fn destruction_by_lethal_damage_is_replaced() {
    let (s, land, _) = emergence_on_mountain(&[LIGHTNING_BOLT]);
    assert!(s.is_creature(land));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(land)],
        Payment::from_pool(),
    ));
    assert!(s.object(land).is_some_and(|o| o.is_on_battlefield()));
    assert!(s.find_in_graveyard(P0, &CRACKLING_EMERGENCE).is_some());
    assert!(s.has_keyword(land, Keyword::Indestructible));
}

/// Rules 616.1 / 614.6: a regeneration shield and an "instead" effect both
/// apply; the earliest timestamp goes first by default (the Aura), and
/// once the destruction is replaced the shield no longer applies. The
/// choice is listed for the client.
#[test]
fn destruction_replacements_are_applied_one_at_a_time() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .attached(P0, &CRACKLING_EMERGENCE, P0, &MOUNTAIN)
        .hand(P0, &[REGENERATE, STONE_RAIN])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 3)
        .build();
    let land = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REGENERATE,
        vec![Target::Object(land)],
        Payment::from_pool(),
    ));
    let s = cast(
        &s,
        P0,
        &STONE_RAIN,
        vec![Target::Object(land)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.object(land).is_some_and(|o| o.is_on_battlefield()));
    assert!(s.find_in_graveyard(P0, &CRACKLING_EMERGENCE).is_some());
    assert!(!s.object(land).unwrap().tapped, "not regenerated");
    assert!(s.has_keyword(land, Keyword::Indestructible));
    assert!(!s.replacement_choices.is_empty(), "the order was a choice");
}

fn at_main(s: &GameState, turn: u32) -> GameState {
    advance_until(s, |s| {
        s.turn.number == turn && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    })
}

/// Rules 614.10 / 614.10a: "skips their next draw step" replaces the next
/// draw step with nothing; two such effects skip the next two.
#[test]
fn skipping_the_next_draw_step() {
    let s = Scenario::new()
        .turn(1)
        .step(Step::PrecombatMain)
        .hand(P0, &[FATIGUE, FATIGUE])
        .mana(P0, ManaType::Blue, 4)
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let fatigue = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &FATIGUE,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ))
    };
    let s = fatigue(&fatigue(&s));
    let s = at_main(&s, 2);
    assert_eq!(s.player(P1).hand.len(), 0, "turn 2's draw step skipped");
    let s = at_main(&s, 4);
    assert_eq!(s.player(P1).hand.len(), 0, "and turn 4's");
    let s = at_main(&s, 6);
    assert_eq!(s.player(P1).hand.len(), 1, "turn 6 draws");
}

/// Rule 614.1b: a static "skip your draw step" skips every one.
#[test]
fn yawgmoths_bargain_skips_every_draw_step() {
    let s = Scenario::new()
        .active_player(P1)
        .turn(1)
        .battlefield(P0, &[YAWGMOTHS_BARGAIN])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let s = at_main(&s, 2);
    assert_eq!(s.player(P0).hand.len(), 0);
    let bargain = s.find_on_battlefield(P0, &YAWGMOTHS_BARGAIN).unwrap();
    let s = activate(&s, P0, bargain, 1, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
}

/// Rule 614.11: a draw replacement applies even though the library is
/// empty, so the player never draws from an empty library.
#[test]
fn laboratory_maniac_replaces_a_draw_from_an_empty_library() {
    let s = Scenario::new()
        .battlefield(P0, &[LABORATORY_MANIAC])
        .hand(P0, &[OPT])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });

    // With cards in the library it's an ordinary draw.
    let s = Scenario::new()
        .battlefield(P0, &[LABORATORY_MANIAC])
        .hand(P0, &[OPT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    assert_eq!(s.status, GameStatus::InProgress);
}

/// Rule 615.12: after Skullcrack, damage can't be prevented this turn, so
/// Progenitus's protection prevents none of Slagstorm's damage; and
/// players can't gain life this turn. Both end with the turn.
#[test]
fn skullcrack_makes_damage_unpreventable_this_turn() {
    let s = Scenario::new()
        .battlefield(P1, &[PROGENITUS])
        .hand(P0, &[SKULLCRACK, SLAGSTORM, MOMENT_OF_TRIUMPH])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::White, 3)
        .library(P1, &[FOREST])
        .build();
    let progenitus = s.find_on_battlefield(P1, &PROGENITUS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKULLCRACK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOMENT_OF_TRIUMPH,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20, "can't gain life this turn");
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &SLAGSTORM,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.object(progenitus).unwrap().damage, 3);
    let s = at_main(&s, 2);
    assert!(s.command.is_empty(), "the effects ended with the turn");
}

/// Rules 614.13 / 614.13a: Sutured Ghoul's enters replacement exiles
/// creature cards from its controller's graveyard, each at most once, and
/// its power and toughness are the exiled cards' totals (607.2a). Returned
/// from the graveyard by Zombify, it can't exile itself.
#[test]
fn sutured_ghoul_exiles_cards_as_it_enters() {
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB, SAVANNAH_LIONS, SUTURED_GHOUL])
        .hand(P0, &[ZOMBIFY])
        .mana(P0, ManaType::Black, 4)
        .build();
    let ghoul_card = s.find_in_graveyard(P0, &SUTURED_GHOUL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZOMBIFY,
        vec![Target::Object(ghoul_card)],
        Payment::from_pool(),
    ));
    let Some(Decision::EnterExiling {
        candidates, object, ..
    }) = s.pending.clone()
    else {
        panic!("expected the exile choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2, "not itself");
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear, bear],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "the same card can't be chosen twice"
    );
    let s = choose(&s, P0, vec![bear, lions]);
    assert_eq!(s.object(object).unwrap().exiled_with.len(), 2);
    assert_eq!(s.power(object), Some(4), "2 + 2");
    assert_eq!(s.toughness(object), Some(3), "2 + 1");
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
}

/// Rules 614.13 / 107.3m / 614.1c / 122.6a: "As this enters, exile up to X
/// creature cards from your graveyard. It enters with three +1/+1 counters
/// on it for each creature card exiled this way": X is the spell's, and the
/// counters come with it as it enters (a 0/0 that survives).
#[test]
fn exiling_up_to_x_as_it_enters_with_counters_for_each() {
    let ooze = CardDefinition::creature(OracleId::new("test-ooze"), "Ooze", "{X}{G}", &[], 0, 0)
        .with_ability(Ability::as_enters_exile_up_to(
            ObjectFilter::card_in_graveyard()
                .you_control()
                .with_type(CardType::Creature),
            Amount::X,
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Scaled(
                    Box::new(Amount::Aggregate {
                        over: Objects::named("exiled"),
                        what: Aggregate::Count,
                    }),
                    3,
                ),
            },
        ));
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB, SAVANNAH_LIONS, GRIZZLY_BEARS])
        .card_in_hand(P0, ooze)
        .mana(P0, ManaType::Green, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Ooze").unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    let Some(Decision::EnterExiling {
        candidates,
        object,
        max,
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the exile choice, got {:?}", s.pending);
    };
    assert_eq!((candidates.len(), max), (3, Some(2)));
    let all = GameAction::ChooseObjects {
        player: P0,
        objects: candidates.clone(),
    };
    assert!(apply(&s, all, &ApplyFlags::NONE).is_err(), "up to two");
    let s = choose(&s, P0, candidates[..2].to_vec());
    let s = advance_until(&s, |s| s.priority.is_some() && s.stack.is_empty());
    assert_eq!(s.object(object).unwrap().exiled_with.len(), 2);
    assert_eq!(s.power(object), Some(6));
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Rule 614.12b: two Steam Vents return at once (Ghostly Flicker) with 3
/// life: "you may pay 2 life" can be chosen for only one of them, since the
/// combined costs must be payable.
#[test]
fn simultaneous_enter_choices_must_be_payable_together() {
    let s = Scenario::new()
        .life(P0, 3)
        .battlefield(P0, &[STEAM_VENTS, STEAM_VENTS])
        .hand(P0, &[GHOSTLY_FLICKER])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let vents = s.find_all_on_battlefield(P0, &STEAM_VENTS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GHOSTLY_FLICKER,
        vec![Target::Object(vents[0]), Target::Object(vents[1])],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).life, 1);
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 1
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "can't pay 2 more life"
    );
    let s = option(&s, P0, 0);
    let tapped = s
        .permanents()
        .filter(|o| o.card.name == "Steam Vents" && o.tapped)
        .count();
    assert_eq!(tapped, 1);
}

/// Rule 616.1b: Gather Specimens' "enters under your control instead" is
/// applied before other effects on how the creature enters: Authority of
/// the Consuls ("creatures your opponents control enter tapped") then sees
/// a creature of its own controller, so it enters untapped and its life
/// trigger doesn't fire.
#[test]
fn control_changing_enter_replacement_applies_first() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AUTHORITY_OF_THE_CONSULS])
        .hand(P0, &[GATHER_SPECIMENS])
        .mana(P0, ManaType::Blue, 6)
        .hand(P1, &[BEAR_CUB])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GATHER_SPECIMENS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let bear = s
        .find_on_battlefield(P0, &BEAR_CUB)
        .expect("under P0's control");
    assert_eq!(s.object(bear).unwrap().owner, P1);
    assert!(!s.object(bear).unwrap().tapped);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

/// Rules 614.1a / 608.2h: "if a source you control would deal noncombat
/// damage to an opponent or a permanent an opponent controls, instead it
/// deals that much damage plus X, where X is this creature's power"
/// (Hawkeye, Young Avenger): X is computed as the replacement applies.
#[test]
fn damage_plus_an_amount_instead() {
    let archer = CardDefinition::creature(
        OracleId::new("test-archer"),
        "Test Archer",
        "{3}{R}",
        &[],
        2,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            to: None,
            source: ObjectFilter::in_zone(FilterZone::Any).you_control(),
            opponents_only: true,
            to_player: None,
            combat: Some(false),
        },
        instead: Instead::Plus(Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        }),
    }));
    let s = Scenario::new()
        .permanent(P0, archer)
        .counters(
            P0,
            &OracleId::new("test-archer"),
            CounterKind::PlusOnePlusOne,
            1,
        )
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
    assert_eq!(s.player(P1).life, 20 - 3 - 3, "3 plus its power 3");
}

/// Rule 614.1a: "that many plus N" counters, with N an amount.
#[test]
fn counters_plus_an_amount_instead() {
    let hardened = CardDefinition::enchantment(OracleId::new("test-more"), "Test More", "{1}{G}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::counters_put(
                ObjectFilter::creature().you_control(),
                Some(CounterKind::PlusOnePlusOne),
                Who::Any,
            ),
            instead: Instead::Plus(Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::permanent().you_control()),
                what: Aggregate::Count,
            }),
        }));
    let pump = CardDefinition::instant(OracleId::new("test-pump"), "Test Pump", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .permanent(P0, hardened)
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, pump)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Test Pump").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        3,
        "one plus the two permanents you control"
    );
}

/// Rules 614.1a / 122.6: "if you would put one or more counters on a
/// permanent you control, put that many plus one instead" applies only to
/// counters its controller puts, not to an opponent's.
#[test]
fn counters_you_put_plus_one_instead() {
    let more = CardDefinition::enchantment(OracleId::new("test-more"), "Test More", "{0}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::counters_put(
                ObjectFilter::permanent().you_control(),
                None,
                Who::You,
            ),
            instead: Instead::plus(1),
        }));
    let pump = || {
        CardDefinition::instant(OracleId::new("test-pump"), "Test Pump", "{0}").spell(
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
    };
    let counters_after = |caster: PlayerId| {
        let s = Scenario::new()
            .active_player(caster)
            .permanent(P0, more.clone())
            .battlefield(P0, &[BEAR_CUB])
            .card_in_hand(caster, pump())
            .build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let card = s.find_in_hand_named(caster, "Test Pump").unwrap();
        let s = resolve_top(
            &cast_from(
                &s,
                caster,
                card,
                vec![Target::Object(bear)],
                Payment::default(),
            )
            .unwrap(),
        );
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne)
    };
    assert_eq!(counters_after(P0), 2, "you put them: one more");
    assert_eq!(counters_after(P1), 1, "an opponent puts them: unchanged");
}

/// Rule 614.1a: "if damage would be dealt to [this], instead that damage is
/// dealt, but all other damage already dealt to it is healed": the damage
/// marked before is removed, the new damage is marked.
#[test]
fn damage_to_a_permanent_replaced_by_healing_then_the_damage() {
    let healer = CardDefinition::creature(
        OracleId::new("test-healer"),
        "Test Healer",
        "{3}",
        &["Mutant"],
        3,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            source: ObjectFilter::in_zone(FilterZone::Any),
            opponents_only: false,
            to_player: None,
            combat: None,
            to: Some(ObjectFilter::attached_self()),
        },
        instead: Instead::EffectThenEvent(Box::new(Effect::RemoveMarkedDamage(Objects::This))),
    }));
    let s = Scenario::new()
        .permanent(P0, healer)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let healer = s.find_on_battlefield_named(P0, "Test Healer").unwrap();
    let bolt = |s: &GameState, target: ObjectId| {
        resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ))
    };
    let s = bolt(&s, healer);
    assert_eq!(s.object(healer).unwrap().damage, 3);
    // Six damage in total would destroy it; it has only the new three.
    let s = bolt(&s, healer);
    assert!(s.object(healer).is_some_and(|o| o.is_on_battlefield()));
    assert_eq!(s.object(healer).unwrap().damage, 3);
}

/// "If one or more [filter] tokens would be created under your control,
/// [instead]".
fn token_replacer(name: &str, what: Option<ObjectFilter>, instead: Instead) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new(name), name, "{0}").with_ability(Ability::Static(
        StaticAbility::Replace {
            event: ProposedEvent::TokensCreated { by: Who::You, what },
            instead,
        },
    ))
}

fn frog() -> CardDefinition {
    CardDefinition::creature_token("Frog", &[], &["Frog"], 1, 1)
}

/// Rules 614.1a / 111.1: "those tokens plus a 1/1 Frog are created
/// instead": two Soldiers and a Frog; 614.5: the added Frog isn't replaced
/// again.
#[test]
fn a_replacement_adds_a_token_to_those_created() {
    let s = Scenario::new()
        .permanent(
            P0,
            token_replacer("Qu", None, Instead::AlsoCreateToken(Box::new(frog()))),
        )
        .card_in_hand(P0, make_two_soldiers())
        .build();
    let s = muster(&s);
    assert_eq!(tokens_named(&s, "Soldier Token"), 2);
    assert_eq!(tokens_named(&s, "Frog Token"), 1);
}

/// Rules 616.1 / 614.5: with a doubler too, the order matters: the Frog
/// added first is doubled with the Soldiers (4 + 2); doubling first adds
/// one Frog to 4 Soldiers. The default order is by timestamp, and the
/// choice is listed.
#[test]
fn an_added_token_and_a_doubler_apply_in_order() {
    let frogger = || token_replacer("Qu", None, Instead::AlsoCreateToken(Box::new(frog())));
    let doubler = || token_replacer("Doubler", None, Instead::Double);
    let s = Scenario::new()
        .permanent(P0, frogger())
        .permanent(P0, doubler())
        .card_in_hand(P0, make_two_soldiers())
        .build();
    let after = muster(&s);
    assert_eq!(tokens_named(&after, "Soldier Token"), 4);
    assert_eq!(tokens_named(&after, "Frog Token"), 2);
    assert!(!after.replacement_choices.is_empty(), "the order matters");

    let s = Scenario::new()
        .permanent(P0, doubler())
        .permanent(P0, frogger())
        .card_in_hand(P0, make_two_soldiers())
        .build();
    let after = muster(&s);
    assert_eq!(tokens_named(&after, "Soldier Token"), 4);
    assert_eq!(tokens_named(&after, "Frog Token"), 1);
}

/// Rules 614.1a / 111.1: "three times that many of those tokens are
/// created instead", and with a doubler, six times as many (in either
/// order). A tripler of creature tokens leaves others alone.
#[test]
fn a_token_tripler_creates_three_times_that_many() {
    let s = Scenario::new()
        .permanent(
            P0,
            token_replacer("Tripler", Some(ObjectFilter::creature()), Instead::Triple),
        )
        .card_in_hand(P0, make_two_soldiers())
        .build();
    assert_eq!(tokens_named(&muster(&s), "Soldier Token"), 6);

    let s = Scenario::new()
        .permanent(P0, token_replacer("Tripler", None, Instead::Triple))
        .permanent(P0, token_replacer("Doubler", None, Instead::Double))
        .card_in_hand(P0, make_two_soldiers())
        .build();
    assert_eq!(tokens_named(&muster(&s), "Soldier Token"), 12);

    let s = Scenario::new()
        .permanent(
            P0,
            token_replacer(
                "Tripler",
                Some(ObjectFilter::permanent().subtype("Frog")),
                Instead::Triple,
            ),
        )
        .card_in_hand(P0, make_two_soldiers())
        .build();
    assert_eq!(tokens_named(&muster(&s), "Soldier Token"), 2);
}

/// Rule 614.1a: a replacement for "one or more Frog tokens" modifies only
/// the Frogs in an event that has other tokens too: once the Frog is added
/// to the Soldiers, a Frog doubler doubles the Frog alone.
#[test]
fn a_filtered_token_replacement_modifies_only_matching_tokens() {
    let s = Scenario::new()
        .permanent(
            P0,
            token_replacer("Qu", None, Instead::AlsoCreateToken(Box::new(frog()))),
        )
        .permanent(
            P0,
            token_replacer(
                "Frog Doubler",
                Some(ObjectFilter::permanent().subtype("Frog")),
                Instead::Double,
            ),
        )
        .card_in_hand(P0, make_two_soldiers())
        .build();
    let s = muster(&s);
    assert_eq!(tokens_named(&s, "Soldier Token"), 2);
    assert_eq!(tokens_named(&s, "Frog Token"), 2);
}

/// "Lands you control enter untapped."
fn untapper() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("untapper"), "Untapper", "{0}").with_ability(
        Ability::Static(StaticAbility::EntersUntapped {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        }),
    )
}

/// Rules 614.1c / 616.1: "lands you control enter untapped" and a land's
/// own "this land enters tapped" are both replacement effects on how it
/// enters: the engine applies the older first (untapped, then tapped:
/// tapped) and lists the choice; redone in the other order, it enters
/// untapped.
#[test]
fn enters_untapped_and_enters_tapped_are_ordered() {
    let before = Scenario::new()
        .permanent(P0, untapper())
        .hand(P0, &[SIMIC_GUILDGATE])
        .build();
    let card = before.find_in_hand(P0, &SIMIC_GUILDGATE).unwrap();
    let play = GameAction::play_land(P0, card).build();
    let s = apply(&before, play.clone(), &ApplyFlags::NONE).unwrap();
    let gate = s.find_on_battlefield(P0, &SIMIC_GUILDGATE).unwrap();
    assert!(s.object(gate).unwrap().tapped, "the default order");
    assert_eq!(s.replacement_choices.len(), 1, "the order matters");
    let redo = apply(
        &before,
        play.replacement_order(order(0, &[1, 0])),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let gate = redo.find_on_battlefield(P0, &SIMIC_GUILDGATE).unwrap();
    assert!(!redo.object(gate).unwrap().tapped);
}

/// Rules 110.5b / 614.1c: a land an effect puts onto the battlefield
/// tapped enters untapped under "lands you control enter untapped" (the
/// instruction isn't a replacement effect to order); a tapped token that
/// isn't a land still enters tapped.
#[test]
fn enters_untapped_overrides_a_tapped_instruction() {
    let ramp = CardDefinition::sorcery(OracleId::new("ramp"), "Ramp", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Matching(ObjectFilter::card_in_hand().you_own().named("Forest")),
                owner_controls: false,
                tapped: true,
                counters: vec![],
                under: None,
                attached_to: None,
            },
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(CardDefinition::creature_token(
                    "Soldier",
                    &[],
                    &["Soldier"],
                    1,
                    1,
                )),
                count: Amount::Fixed(1),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        ]),
    );
    let run = |with: bool| {
        let sc = Scenario::new()
            .card_in_hand(P0, ramp.clone())
            .hand(P0, &[FOREST]);
        let sc = if with {
            sc.permanent(P0, untapper())
        } else {
            sc
        };
        let s = sc.build();
        resolve_top(&cast(
            &s,
            P0,
            &OracleId::new("ramp"),
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = run(false);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    let s = run(true);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(!s.object(forest).unwrap().tapped);
    let soldier = s.find_on_battlefield_named(P0, "Soldier Token").unwrap();
    assert!(s.object(soldier).unwrap().tapped);
}

fn copying_meditation() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-mirror"), "Test Mirror", "{0}").with_ability(
        Ability::as_long_as(
            Condition::Not(Box::new(Condition::Happened {
                event: EventFilter::new(EventKind::Entered)
                    .object(ObjectFilter::permanent().you_control().token(true)),
                window: Window::ThisTurn,
            })),
            StaticAbility::Replace {
                event: ProposedEvent::TokensCreated {
                    by: Who::You,
                    what: None,
                },
                instead: Instead::Optional(Box::new(Instead::CreateTokenCopies(
                    Objects::Matching(ObjectFilter::creature().you_control().named("Bear Cub")),
                ))),
            },
        ),
    )
}

fn make_two_soldiers() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-muster"), "Test Muster", "{0}").spell(
        vec![],
        Effect::CreateTokens {
            player: PlayerRef::Controller,
            token: Box::new(CardDefinition::creature_token(
                "Soldier",
                &[],
                &["Soldier"],
                1,
                1,
            )),
            count: Amount::Fixed(2),
            tapped: false,
            counters: vec![],
            attached_to: None,
        },
    )
}

fn muster(s: &GameState) -> GameState {
    let card = s.find_in_hand_named(P0, "Test Muster").unwrap();
    resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap())
}

fn tokens_named(s: &GameState, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.card.is_token && o.card.name == name)
        .count()
}

/// Rules 614.1a / 707.2: "the first time you would create one or more
/// tokens each turn, you may instead create that many tokens that are
/// copies of [a permanent]": its controller is asked as the tokens would be
/// created; yes makes that many copies instead.
#[test]
fn an_optional_replacement_makes_token_copies_instead() {
    let s = Scenario::new()
        .permanent(P0, copying_meditation())
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, make_two_soldiers())
        .build();
    let s = muster(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::ApplyReplacement { .. },
            ..
        })
    ));
    let asker = mtg_engine::queries::request(&s).unwrap().asker;
    assert_eq!(asker.unwrap().source_name.as_deref(), Some("Test Mirror"));
    let s = option(&s, P0, 1);
    assert_eq!(tokens_named(&s, "Bear Cub"), 2);
    assert_eq!(tokens_named(&s, "Soldier Token"), 0);
}

/// Rule 614.1a: declining the optional replacement lets the event happen
/// as it would; and it was the first time this turn, so the next tokens
/// aren't asked about.
#[test]
fn a_declined_optional_replacement_leaves_the_event_and_is_used_up() {
    let s = Scenario::new()
        .permanent(P0, copying_meditation())
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, make_two_soldiers())
        .card_in_hand(P0, make_two_soldiers())
        .build();
    let s = option(&muster(&s), P0, 0);
    assert_eq!(tokens_named(&s, "Soldier Token"), 2);
    assert_eq!(tokens_named(&s, "Bear Cub"), 0);
    let s = muster(&s);
    assert_eq!(s.pending, None, "not the first time this turn");
    assert_eq!(tokens_named(&s, "Soldier Token"), 4);
}

/// "The first time you would create one or more tokens each turn, you may
/// instead [...]".
fn first_tokens_may(instead: Instead) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-first-tokens"),
        "Test Fractal",
        "{0}",
        &["Fractal"],
        4,
        4,
    )
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::Happened {
            event: EventFilter::new(EventKind::Entered)
                .object(ObjectFilter::permanent().you_own().token(true)),
            window: Window::ThisTurn,
        })),
        StaticAbility::Replace {
            event: ProposedEvent::TokensCreated {
                by: Who::You,
                what: None,
            },
            instead: Instead::Optional(Box::new(instead)),
        },
    ))
}

/// Rules 614.1a / 707.2: "you may instead choose a creature other than this
/// and create that many tokens that are copies of that creature": the
/// creature is chosen as the replacement applies, an opponent's too, and
/// the replacement isn't offered with none to choose.
#[test]
fn an_optional_replacement_copies_a_chosen_creature() {
    let chooser = || {
        first_tokens_may(Instead::CreateCopiesOfChosen(
            ObjectFilter::creature().other(),
        ))
    };
    let s = Scenario::new()
        .permanent(P0, chooser())
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, make_two_soldiers())
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let fractal = s.find_on_battlefield_named(P0, "Test Fractal").unwrap();
    let asked = muster(&s);
    let s = option(&asked, P0, 1);
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::ChooseObjects { candidates, .. },
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert!(candidates.contains(&cub) && candidates.contains(&bears));
    assert!(!candidates.contains(&fractal));
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(tokens_named(&s, "Grizzly Bears"), 2);
    assert_eq!(tokens_named(&s, "Soldier Token"), 0);
    // Declined: nothing is chosen.
    let s = option(&asked, P0, 0);
    assert_eq!(s.pending, None);
    assert_eq!(tokens_named(&s, "Soldier Token"), 2);

    // No other creature: nothing is asked.
    let s = Scenario::new()
        .permanent(P0, chooser())
        .card_in_hand(P0, make_two_soldiers())
        .build();
    let s = muster(&s);
    assert_eq!(s.pending, None);
    assert_eq!(tokens_named(&s, "Soldier Token"), 2);
}

/// Rule 111.1: the tokens one instruction creates are created at once,
/// whatever their kinds: one event, all of it replaced (614.1a), and
/// entering together.
#[test]
fn tokens_of_several_kinds_are_one_event_replaced_together() {
    let copy_each = CardDefinition::instant(OracleId::new("test-muster"), "Test Muster", "{0}")
        .spell(
            vec![],
            Effect::CreateTokenCopies {
                of: Objects::Matching(
                    ObjectFilter::creature()
                        .you_control()
                        .not_subtype("Fractal"),
                ),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
                tapped: false,
                attached_to: None,
            },
        );
    let s = Scenario::new()
        .permanent(
            P0,
            first_tokens_may(Instead::CreateTokens(Box::new(frog()))),
        )
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .card_in_hand(P0, copy_each)
        .build();
    let s = muster(&s);
    let made = option(&s, P0, 1);
    assert_eq!(tokens_named(&made, "Frog Token"), 2);
    assert_eq!(tokens_named(&made, "Bear Cub"), 0);
    assert_eq!(tokens_named(&made, "Grizzly Bears"), 0);
    let made = option(&s, P0, 0);
    assert_eq!(tokens_named(&made, "Bear Cub"), 1);
    assert_eq!(tokens_named(&made, "Grizzly Bears"), 1);
}

// ----- The order of replacement effects (rule 616.1) ------------------------

/// A Hardened Scales: "If one or more +1/+1 counters would be put on a
/// creature you control, that many plus one +1/+1 counters are put on it
/// instead."
fn test_scales() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-scales"), "Test Scales", "{G}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::counters_put(
                ObjectFilter::creature().you_control(),
                Some(CounterKind::PlusOnePlusOne),
                Who::Any,
            ),
            instead: Instead::plus(1),
        }),
    )
}

/// "Put a +1/+1 counter on target creature."
fn test_pump() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-pump"), "Test Pump", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        },
    )
}

/// Everyone but the last player passes with the top of the stack still
/// there: the state before the pass that resolves it, and that pass.
fn before_resolving(s: &GameState) -> (GameState, GameAction) {
    let mut s = s.clone();
    for _ in 1..s.players_in_game().count() {
        s = act(&s, GameAction::pass(s.priority.unwrap()));
    }
    let last = GameAction::pass(s.priority.unwrap());
    (s, last)
}

/// The order `order` (positions in the choice's effects) at choice `choice`.
fn order(choice: usize, order: &[usize]) -> Vec<ReplacementOrder> {
    vec![ReplacementOrder {
        choice,
        order: order.to_vec(),
    }]
}

/// P0's Bear Cub with Doubling Season (older) and Test Scales, and Test
/// Pump cast on it: the state before the pass that resolves the pump.
fn scales_and_season() -> (GameState, GameAction, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[DOUBLING_SEASON, BEAR_CUB])
        .permanent(P0, test_scales())
        .card_in_hand(P0, test_pump())
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let pump = s.find_in_hand_named(P0, "Test Pump").unwrap();
    let s = cast_from(&s, P0, pump, vec![Target::Object(bear)], Payment::default()).unwrap();
    let (s, pass) = before_resolving(&s);
    (s, pass, bear)
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Rule 616.1e: the bear's controller chooses the order of Doubling Season
/// and a Hardened Scales. The engine applies the older effect first
/// (doubled, then one more: 3) and lists the choice, since the other order
/// gives 4; resending the same pass with the other order gives 4.
#[test]
fn a_replacement_order_that_matters_is_listed_and_can_be_redone() {
    let (before, pass, bear) = scales_and_season();
    let season = before.find_on_battlefield(P0, &DOUBLING_SEASON).unwrap();
    let scales = before.find_on_battlefield_named(P0, "Test Scales").unwrap();

    let s = apply(&before, pass.clone(), &ApplyFlags::NONE).unwrap();

    assert_eq!(plus_counters(&s, bear), 3, "1 doubled, plus 1");
    let [choice] = s.replacement_choices.as_slice() else {
        panic!("one choice expected: {:?}", s.replacement_choices);
    };
    assert_eq!(choice.index, 0);
    assert_eq!(choice.player, P0);
    assert_eq!(choice.affected, Target::Object(bear));
    assert!(
        choice.event.render().contains("Bear Cub"),
        "{}",
        choice.event
    );
    let effects: Vec<(Option<ObjectId>, Option<usize>)> = choice
        .effects
        .iter()
        .map(|e| (e.source, e.ability))
        .collect();
    // Doubling Season's second ability is its counter doubling.
    assert_eq!(
        effects,
        vec![(Some(season), Some(1)), (Some(scales), Some(0))]
    );
    assert_eq!(choice.order, vec![0, 1], "the default was used");

    let redo = apply(
        &before,
        pass.replacement_order(order(0, &[1, 0])),
        &ApplyFlags::NONE,
    )
    .unwrap();

    assert_eq!(plus_counters(&redo, bear), 4, "1 plus 1, doubled");
    assert_eq!(redo.replacement_choices.len(), 1);
    assert_eq!(redo.replacement_choices[0].effects, choice.effects);
    assert_eq!(redo.replacement_choices[0].order, vec![1, 0]);
    // The next action starts a fresh list.
    let next = apply(&redo, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(next.replacement_choices.is_empty());
}

/// A Torbran: "If a red source you control would deal damage to an
/// opponent or a permanent an opponent controls, it deals that much damage
/// plus 2 instead." (Any source here.)
fn test_torbran() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-torbran"), "Test Torbran", "{R}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                to: None,
                source: ObjectFilter::in_zone(FilterZone::Any).you_control(),
                opponents_only: true,
                to_player: None,
                combat: None,
            },
            instead: Instead::plus(2),
        }),
    )
}

/// Rule 616.1e: the damaged player chooses the order of a doubler and a
/// "plus 2": Twinflame Tyrant is older, so by default 3 becomes 6 then 8;
/// the other order makes it 5 then 10.
#[test]
fn damage_plus_two_and_double_in_either_order() {
    let s = Scenario::new()
        .battlefield(P0, &[TWINFLAME_TYRANT])
        .permanent(P0, test_torbran())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let (before, pass) = before_resolving(&s);

    let s = apply(&before, pass.clone(), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.player(P1).life, 20 - 8);
    let [choice] = s.replacement_choices.as_slice() else {
        panic!("one choice expected: {:?}", s.replacement_choices);
    };
    assert_eq!(choice.player, P1, "the affected player chooses");
    assert_eq!(choice.affected, Target::Player(P1));

    let redo = apply(
        &before,
        pass.replacement_order(order(0, &[1, 0])),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(redo.player(P1).life, 20 - 10);
}

/// Rule 616.1e: two Doubling Seasons give four counters in either order,
/// so the choice isn't listed (and still logged as the default).
#[test]
fn a_replacement_order_that_doesnt_matter_isnt_listed() {
    let s = Scenario::new()
        .battlefield(P0, &[DOUBLING_SEASON, DOUBLING_SEASON, BEAR_CUB])
        .card_in_hand(P0, test_pump())
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let pump = s.find_in_hand_named(P0, "Test Pump").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, pump, vec![Target::Object(bear)], Payment::default()).unwrap(),
    );
    assert_eq!(plus_counters(&s, bear), 4);
    assert!(s.replacement_choices.is_empty());
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l.contains("default: earliest timestamp"))
    );
}

/// "Each other creature you control enters with an additional +1/+1 counter
/// on it."
fn test_mimic(name: &str) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new(format!("test-{name}")), name, "{0}").with_ability(
        Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::creature().you_control().other(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            condition: None,
        }),
    )
}

/// P0 casts Bear Cub with two effects that have creatures enter with an
/// additional +1/+1 counter, older than what `last` does.
fn a_cub_with_two_more(last: CardDefinition) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .permanent(P0, test_mimic("One"))
        .permanent(P0, test_mimic("Another"))
        .permanent(P0, last)
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    (s, cub)
}

/// Rules 614.5 / 614.16: "that many plus one" adds one to all the +1/+1
/// counters a creature enters with, once, however many effects have it
/// enter with them; so their order doesn't matter, and isn't listed.
#[test]
fn one_more_counter_is_one_more_of_all_it_enters_with() {
    let (s, cub) = a_cub_with_two_more(test_scales());
    assert_eq!(plus_counters(&s, cub), 3, "two, and one more");
    assert!(
        s.replacement_choices.is_empty(),
        "{:?}",
        s.replacement_choices
    );
}

/// Rules 122.6 / 603.2c: what a creature enters with is put on it at once,
/// though two effects have it enter with it: "whenever one or more +1/+1
/// counters are put on a creature you control" triggers once, for all.
#[test]
fn the_counters_it_enters_with_are_put_on_it_once() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::CountersPut)
                    .object(ObjectFilter::creature().you_control()),
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        ));
    let (s, cub) = a_cub_with_two_more(watcher);
    assert_eq!(plus_counters(&s, cub), 2);
    assert_eq!(s.stack.len(), 1, "one ability for both counters");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22, "that many");
}

/// Rule 616.1e: an override must be for a choice the action made, and
/// list each of its effects once; otherwise the action is refused (and
/// the state is unchanged, as always).
#[test]
fn an_invalid_replacement_order_is_refused() {
    let (before, pass, _) = scales_and_season();
    let refused = |orders: Vec<ReplacementOrder>| {
        matches!(
            apply(
                &before,
                pass.clone().replacement_order(orders),
                &ApplyFlags::NONE
            ),
            Err(InvalidAction::InvalidReplacementOrder { .. })
        )
    };
    assert!(refused(order(1, &[1, 0])), "no choice 1");
    assert!(refused(order(0, &[0, 0])), "not a permutation");
    assert!(refused(order(0, &[1])), "too short");
    assert!(refused(order(0, &[1, 0, 2])), "too long");
    let mut twice = order(0, &[1, 0]);
    twice.extend(order(0, &[0, 1]));
    assert!(refused(twice), "the same choice twice");
    // An action that makes no choice at all.
    let s = Scenario::new().build();
    assert!(matches!(
        apply(
            &s,
            GameAction::pass(P0).replacement_order(order(0, &[0])),
            &ApplyFlags::NONE
        ),
        Err(InvalidAction::InvalidReplacementOrder { choice: 0, .. })
    ));
    // The identity is a valid order.
    assert!(
        apply(
            &before,
            pass.replacement_order(order(0, &[0, 1])),
            &ApplyFlags::NONE
        )
        .is_ok()
    );
}

/// "Creatures you control enter with an additional +1/+1 counter."
fn test_welcome() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-welcome"), "Test Welcome", "{G}").with_ability(
        Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::creature().you_control(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            condition: None,
        }),
    )
}

/// Rule 616.1b: effects on whose control a creature enters under come
/// before the others, and among several its would-be controller chooses.
/// Two opponents' Gather Specimens (P2's resolved first, so it's older):
/// by default P2's applies, then P1's, so the bear enters under P1's
/// control; the other order leaves it with P2. Only then does P2's "enters
/// with an additional counter" apply, seeing the controller chosen.
#[test]
fn control_changing_replacements_come_first_and_their_order_is_chosen() {
    let p2 = PlayerId(2);
    let s = Scenario::new()
        .players(3)
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .hand(P1, &[GATHER_SPECIMENS])
        .mana(P1, ManaType::Blue, 6)
        .hand(p2, &[GATHER_SPECIMENS])
        .mana(p2, ManaType::Blue, 6)
        .permanent(p2, test_welcome())
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &GATHER_SPECIMENS, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, p2, &GATHER_SPECIMENS, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.stack.len(), 1, "the bear is left");
    let (before, pass) = before_resolving(&s);

    let s = apply(&before, pass.clone(), &ApplyFlags::NONE).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).expect("under P1");
    assert_eq!(plus_counters(&s, bear), 0, "not P2's creature");
    let [choice] = s.replacement_choices.as_slice() else {
        panic!("one choice expected: {:?}", s.replacement_choices);
    };
    assert_eq!(choice.player, P0, "its would-be controller chooses");
    assert_eq!(choice.effects.len(), 2);

    let redo = apply(
        &before,
        pass.replacement_order(order(0, &[1, 0])),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let bear = redo.find_on_battlefield(p2, &BEAR_CUB).expect("under P2");
    assert_eq!(plus_counters(&redo, bear), 1, "P2's effect applies after");
}

/// Rule 616.1c: entering as a copy comes before the other effects on how
/// it enters: a copy of Serra Angel is an Angel as Giada's "each other
/// Angel enters with an additional +1/+1 counter for each Angel you
/// already control" is applied (two Angels: two counters).
#[test]
fn entering_as_a_copy_comes_before_other_enter_replacements() {
    let clone = CardDefinition::creature(
        OracleId::new("test-clone"),
        "Test Clone",
        "{0}",
        &["Shapeshifter"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions::default(),
        then: None,
    }));
    let s = Scenario::new()
        .battlefield(P0, &[GIADA_FONT_OF_HOPE, SERRA_ANGEL])
        .card_in_hand(P0, clone)
        .build();
    let serra = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand_named(P0, "Test Clone").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(matches!(s.pending, Some(Decision::EnterAsCopy { .. })));
    let s = choose(&s, P0, vec![serra]);
    let copies = s.find_all_on_battlefield(P0, &SERRA_ANGEL);
    let copy = *copies.iter().find(|id| **id != serra).expect("a copy");
    assert_eq!(plus_counters(&s, copy), 2);
}

// ----- "If [filter] would enter, exile it instead" (rules 614.1a, 614.12) ----

/// "Return target artifact card from your graveyard to the battlefield."
fn test_dig() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-dig"), "Test Dig", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .you_control()
                .with_type(CardType::Artifact),
        )],
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    )
}

/// "Artifacts are 2/2 artifact creatures."
fn test_animation() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-animation"), "Test Animation", "{0}")
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent().with_type(CardType::Artifact),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_base_pt: Some((2, 2)),
                ..Default::default()
            },
        }))
}

fn test_trinket() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-trinket"), "Test Trinket", "{1}")
}

fn zombify_bear(s: &GameState) -> GameState {
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    resolve_top(&cast(
        s,
        P0,
        &ZOMBIFY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ))
}

/// Rule 614.1a: Containment Priest: a nontoken creature card put onto the
/// battlefield without being cast is exiled instead of entering.
#[test]
fn a_creature_put_onto_the_battlefield_is_exiled_instead() {
    let s = Scenario::new()
        .battlefield(P1, &[CONTAINMENT_PRIEST])
        .graveyard(P0, &[BEAR_CUB])
        .hand(P0, &[ZOMBIFY])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = zombify_bear(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
    exiled(&s, &BEAR_CUB);
}

/// Rule 601.2i: a creature spell that resolves was cast, so it enters.
#[test]
fn a_cast_creature_enters_despite_the_exile_replacement() {
    let s = Scenario::new()
        .battlefield(P1, &[CONTAINMENT_PRIEST])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Rule 614.12: whether it applies is judged on the permanent as it would
/// exist on the battlefield: an artifact card is a creature there while
/// artifacts are creatures, so it's exiled; without that effect it enters.
#[test]
fn the_exile_replacement_judges_the_card_as_it_would_exist_on_the_battlefield() {
    let build = |animated: bool| {
        let mut sc = Scenario::new()
            .battlefield(P1, &[CONTAINMENT_PRIEST])
            .card_in_graveyard(P0, test_trinket())
            .card_in_hand(P0, test_dig());
        if animated {
            sc = sc.permanent(P1, test_animation());
        }
        let s = sc.build();
        let trinket = s.find_in_graveyard_named(P0, "Test Trinket").unwrap();
        let dig = s.find_in_hand_named(P0, "Test Dig").unwrap();
        resolve_top(
            &cast_from(
                &s,
                P0,
                dig,
                vec![Target::Object(trinket)],
                Payment::default(),
            )
            .unwrap(),
        )
    };
    let s = build(true);
    assert!(s.find_on_battlefield_named(P0, "Test Trinket").is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Test Trinket")
    );
    let s = build(false);
    assert!(s.find_on_battlefield_named(P0, "Test Trinket").is_some());
}

/// "If [filter] would enter, [instead]", on a creature.
fn test_watcher(what: ObjectFilter, instead: Instead) -> CardDefinition {
    CardDefinition::creature(OracleId::new("test-watcher"), "Watcher", "{W}", &[], 1, 1)
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Enters { what },
            instead,
        }))
}

/// "If a creature would enter under an opponent's control, it enters under
/// your control instead."
fn test_thief() -> CardDefinition {
    test_watcher(
        ObjectFilter::creature().opponent_controls(),
        Instead::EntersUnderYourControl,
    )
}

/// Rules 614.4 / 614.12 / 614.17a: what sends a permanent elsewhere, gives it
/// to another player or keeps it from entering is what there was just before:
/// never what enters at the same time (Containment Priest's rulings),
/// whichever of them is put there first.
#[test]
fn what_enters_at_the_same_time_doesnt_keep_or_take_the_others() {
    let cub = || CardDefinition::creature(OracleId::new("test-cub"), "Cub", "{G}", &[], 2, 2);
    let exiler = || test_watcher(ObjectFilter::creature(), Instead::Exile);
    let rise = CardDefinition::sorcery(OracleId::new("test-rise"), "Rise", "{0}").spell(
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(ObjectFilter::card_in_graveyard()),
            owner_controls: true,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    );
    let pair = CardDefinition::sorcery(OracleId::new("test-pair"), "Pair", "{0}")
        .spell(vec![], Effect::create_tokens(exiler(), 2));
    let cast_it = |s: Scenario, name: &str| {
        let s = s.build();
        let card = s.find_in_hand_named(P0, name).unwrap();
        resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap())
    };
    let gate = CardDefinition::creature(OracleId::new("test-gate"), "Gate", "{W}", &[], 1, 1)
        .with_ability(Ability::Static(StaticAbility::cant_enter_battlefield(
            ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        )));
    for watcher in [exiler(), test_thief(), gate] {
        for (mine, theirs) in [(watcher.clone(), cub()), (cub(), watcher)] {
            let s = Scenario::new()
                .card_in_graveyard(P0, mine)
                .card_in_graveyard(P1, theirs)
                .card_in_hand(P0, rise.clone());
            let s = cast_it(s, "Rise");
            for player in [P0, P1] {
                assert_eq!(s.permanents_controlled_by(player).len(), 1);
            }
        }
    }
    let s = cast_it(Scenario::new().card_in_hand(P0, pair), "Pair");
    assert_eq!(s.permanents().count(), 2);
}

/// Rule 614.12: under whose control a permanent enters, too, is judged by
/// what it would be on the battlefield: an artifact card is a creature there
/// while artifacts are creatures, and a card manifested whatever it is
/// (701.40a).
#[test]
fn a_card_thats_a_creature_only_on_the_battlefield_enters_under_your_control_instead() {
    let taken = |animated: bool| {
        let s = Scenario::new()
            .permanent(P1, test_thief())
            .card_in_graveyard(P0, test_trinket())
            .card_in_hand(P0, test_dig());
        let s = match animated {
            true => s.permanent(P1, test_animation()).build(),
            false => s.build(),
        };
        let trinket = Target::Object(s.player(P0).graveyard[0]);
        let dig = s.find_in_hand_named(P0, "Test Dig").unwrap();
        let s = resolve_top(&cast_from(&s, P0, dig, vec![trinket], Payment::default()).unwrap());
        s.find_on_battlefield_named(P1, "Test Trinket").is_some()
    };
    assert!(taken(true));
    assert!(!taken(false));
    let hide = CardDefinition::sorcery(OracleId::new("test-hide"), "Hide", "{0}")
        .spell(vec![], Effect::manifest_top(1));
    let s = Scenario::new()
        .permanent(P1, test_thief())
        .library(P0, &[FOREST])
        .card_in_hand(P0, hide)
        .build();
    let hide = s.find_in_hand_named(P0, "Hide").unwrap();
    let s = resolve_top(&cast_from(&s, P0, hide, vec![], Payment::default()).unwrap());
    let hidden = s.permanents().find(|o| o.face_down).expect("manifested");
    assert_eq!((hidden.controller, hidden.owner), (P1, P0));
}

/// Rules 614.17d / 608.3e: "lands can't enter the battlefield" (Worms of the
/// Earth) is about what a permanent would be there: a creature spell that
/// would be a land, or enters as a copy of one, is put into its owner's
/// graveyard; a card put there from another zone stays in it (2008-08-01
/// ruling); a land card manifested isn't a land.
#[test]
fn rule_614_17d_what_would_be_a_land_cant_enter_as_one() {
    let worms = CardDefinition::enchantment(OracleId::new("test-worms"), "Worms", "{0}")
        .with_ability(Ability::Static(StaticAbility::cant_enter_battlefield(
            ObjectFilter::permanent().with_type(CardType::Land),
        )));
    let grove = CardDefinition::enchantment(OracleId::new("test-grove"), "Grove", "{0}")
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::creature(),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Land],
                ..Default::default()
            },
        }));
    let cub = || CardDefinition::creature(OracleId::new("test-cub"), "Cub", "{0}", &[], 2, 2);
    let arbor = CardDefinition::creature(OracleId::new("test-arbor"), "Arbor", "{0}", &[], 1, 1)
        .also_type(CardType::Land);
    let mirror = CardDefinition::artifact(OracleId::new("test-mirror"), "Mirror", "{0}")
        .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::creature(),
            except: CopyExceptions::default(),
            then: None,
        }));
    let hide = CardDefinition::sorcery(OracleId::new("test-hide"), "Hide", "{0}")
        .spell(vec![], Effect::manifest_top(1));
    let start = || Scenario::new().permanent(P1, worms.clone());
    let cast_it = |s: &GameState, name: &str, targets: Vec<Target>| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        resolve_top(&cast_from(s, P0, card, targets, Payment::default()).unwrap())
    };
    let mine = |s: &GameState| {
        let on = s.permanents_controlled_by(P0).len();
        (on, s.player(P0).graveyard.len())
    };
    let s = start().card_in_hand(P0, cub());
    assert_eq!(mine(&cast_it(&s.build(), "Cub", vec![])), (1, 0));
    let s = start().permanent(P1, grove).card_in_hand(P0, cub());
    assert_eq!(mine(&cast_it(&s.build(), "Cub", vec![])), (0, 1));
    let s = start().library(P0, &[FOREST]).card_in_hand(P0, hide);
    assert_eq!(mine(&cast_it(&s.build(), "Hide", vec![])), (1, 1));
    // The copy is asked about as it enters.
    for copies in [false, true] {
        let chosen = |s: GameState| {
            let Some(Decision::EnterAsCopy { candidates, .. }) = &s.pending else {
                panic!("{:?}", s.pending);
            };
            let candidates = candidates[..usize::from(copies)].to_vec();
            choose(&s, P0, candidates)
        };
        let s = start()
            .permanent(P1, arbor.clone())
            .card_in_hand(P0, mirror.clone())
            .build();
        let s = chosen(cast_it(&s, "Mirror", vec![]));
        assert_eq!(mine(&s), if copies { (0, 1) } else { (1, 0) });
        let s = start()
            .permanent(P1, arbor.clone())
            .card_in_graveyard(P0, mirror.clone())
            .card_in_hand(P0, test_dig())
            .build();
        let card = s.player(P0).graveyard[0];
        let s = chosen(cast_it(&s, "Test Dig", vec![Target::Object(card)]));
        assert_eq!(mine(&s), if copies { (0, 2) } else { (1, 1) });
        assert_eq!(s.player(P0).graveyard.contains(&card), copies);
    }
}

/// Rules 614.1a / 111.1: Hallowed Moonlight's "a creature" includes
/// tokens, which are never cast: tokens created this turn are exiled (and
/// cease to exist, 111.7); Containment Priest's "nontoken" lets them in.
#[test]
fn created_creature_tokens_are_exiled_by_an_until_end_of_turn_replacement() {
    let s = Scenario::new()
        .hand(P0, &[HALLOWED_MOONLIGHT])
        .card_in_hand(P0, make_two_soldiers())
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HALLOWED_MOONLIGHT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "and draws a card");
    let s = muster(&s);
    assert_eq!(tokens_named(&s, "Soldier Token"), 0);

    let s = Scenario::new()
        .battlefield(P1, &[CONTAINMENT_PRIEST])
        .card_in_hand(P0, make_two_soldiers())
        .build();
    assert_eq!(tokens_named(&muster(&s), "Soldier Token"), 2);
}

/// Mistcaller: sacrificed in response, its effect lasts the turn (611.2a)
/// and exiles the creature the resolving spell returns.
#[test]
fn a_sacrificed_ability_exiles_creatures_entering_this_turn() {
    let s = Scenario::new()
        .battlefield(P1, &[MISTCALLER])
        .graveyard(P0, &[BEAR_CUB])
        .hand(P0, &[ZOMBIFY])
        .mana(P0, ManaType::Black, 4)
        .build();
    let mistcaller = s.find_on_battlefield(P1, &MISTCALLER).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &ZOMBIFY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = activate(&s, P1, mistcaller, 0, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &MISTCALLER).is_some());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    exiled(&s, &BEAR_CUB);
}

// ----- "If it would leave the battlefield, exile it instead" (614.1a) -------

/// Rules 614.1a / 611.2a: Isareth returns a creature card with mana value X
/// with a corpse counter; that creature is exiled instead of going
/// anywhere else when it leaves, turns later too (the effect lasts while it
/// stays on the battlefield).
#[test]
fn a_returned_creature_is_exiled_instead_of_leaving_the_battlefield() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[ISARETH_THE_AWAKENER, SWAMP, SWAMP, MOUNTAIN])
        .graveyard(P0, &[BEAR_CUB, SIEGE_WURM])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let isareth = s.find_on_battlefield(P0, &ISARETH_THE_AWAKENER).unwrap();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[isareth], P1));
    let s = pay(&s, P0, Some(Payment::tap(&swamps)));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let wurm = s.find_in_graveyard(P0, &SIEGE_WURM).unwrap();
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(wurm)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "mana value 7, not X = 2");
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).expect("returned");
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::Named("corpse".into())),
        1
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::tap(&[mountain]),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
    exiled(&s, &BEAR_CUB);
}

/// "If you would put one or more counters on a permanent or player, put
/// twice that many of each of those kinds of counters on that permanent or
/// player instead."
fn counter_doubler() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-doubler"), "Test Doubler", "{0}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::counters_put(ObjectFilter::permanent(), None, Who::You)
                .or_players(Who::Any),
            instead: Instead::Double,
        }),
    )
}

/// "Target player gets N poison counters."
fn poisoner(n: u32) -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-poison"), "Test Poison", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::poison_counters(PlayerRef::Target(0), n as i32),
    )
}

/// Rules 122.6 / 614.1a / 122.1f: a counter replacement that names players
/// applies to poison counters you put on a player (an effect you control
/// giving them, rule 122.6), not to ones an opponent puts; one that names
/// only permanents doesn't apply to players.
#[test]
fn counters_put_on_a_player_are_replaced() {
    let poisoned = |doubler: CardDefinition, caster: PlayerId, victim: PlayerId| {
        let s = Scenario::new()
            .active_player(caster)
            .permanent(P0, doubler)
            .card_in_hand(caster, poisoner(2))
            .build();
        let card = s.find_in_hand_named(caster, "Test Poison").unwrap();
        let s = resolve_top(
            &cast_from(
                &s,
                caster,
                card,
                vec![Target::Player(victim)],
                Payment::default(),
            )
            .unwrap(),
        );
        s.player(victim).poison()
    };
    assert_eq!(
        poisoned(counter_doubler(), P0, P1),
        4,
        "you put them: twice"
    );
    assert_eq!(poisoned(counter_doubler(), P0, P0), 4, "on yourself too");
    assert_eq!(
        poisoned(counter_doubler(), P1, P0),
        2,
        "an opponent puts them"
    );
    let permanents_only =
        CardDefinition::enchantment(OracleId::new("test-doubler"), "Test Doubler", "{0}")
            .with_ability(Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::counters_put(ObjectFilter::permanent(), None, Who::You),
                instead: Instead::Double,
            }));
    assert_eq!(poisoned(permanents_only, P0, P1), 2, "only permanents");
}

/// Rules 120.3b / 122.6: damage from a source with infect gives poison
/// counters, put by the source's controller, so the replacement doubles
/// them.
#[test]
fn infect_damage_poison_counters_are_replaced() {
    let s = Scenario::new()
        .permanent(P0, counter_doubler())
        .battlefield(P0, &[GLISTENER_ELF])
        .build();
    let elf = s.find_on_battlefield(P0, &GLISTENER_ELF).unwrap();
    let s = hit_unblocked(&s, elf);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).poison(), 2);
}

/// Rule 614.1a: "if a source would deal damage to a player or battle this
/// turn, it deals that much damage plus 2 instead": a damage replacement
/// naming permanents (`to`) and players (`to_player`) applies to either,
/// and to nothing else.
#[test]
fn a_damage_replacement_names_permanents_and_players_together() {
    let amplifier =
        CardDefinition::enchantment(OracleId::new("test-amplifier"), "Test Amplifier", "{R}")
            .with_ability(Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::damage_dealt(
                    ObjectFilter::in_zone(FilterZone::Any),
                    Some(ObjectFilter::permanent().with_type(CardType::Battle)),
                    Some(Who::Any),
                ),
                instead: Instead::Plus(Amount::Fixed(2)),
            }));
    let siege = CardDefinition::battle(
        OracleId::new("test-amp-siege"),
        "Test Siege",
        "{1}",
        &["Siege"],
        9,
    )
    .with_back_face(
        CardDefinition::creature(
            OracleId::new("test-amp-siege"),
            "Test Back",
            "",
            &["Soldier"],
            1,
            1,
        )
        .with_color_indicator(&[Color::White]),
    );
    let ox = CardDefinition::creature(
        OracleId::new("test-amp-ox"),
        "Test Ox",
        "{1}",
        &["Ox"],
        1,
        6,
    );
    let build = || {
        Scenario::new()
            .permanent(P0, amplifier.clone())
            .permanent(P1, siege.clone())
            .permanent(P1, ox.clone())
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    // A player: 5.
    let s = build();
    let s = try_cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 15);
    // A battle: 5 defense counters removed.
    let s = build();
    let b = s
        .find_on_battlefield(P1, &OracleId::new("test-amp-siege"))
        .unwrap();
    let s = try_cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(b)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.object(b).unwrap().counter(&CounterKind::defense()), 4);
    // A creature: just 3.
    let s = build();
    let ox = s
        .find_on_battlefield(P1, &OracleId::new("test-amp-ox"))
        .unwrap();
    let s = try_cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(ox)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.object(ox).unwrap().damage, 3);
}

/// Rules 614.1a / 616.1: an optional replacement offering two ways to
/// replace the event ("you may instead create that many [A] or that many
/// [B]", Jinnie Fay) asks once, with each way and declining as options;
/// the way chosen replaces every token the instruction would create.
#[test]
fn an_optional_replacement_with_a_choice_of_ways_asks_once() {
    let s = Scenario::new()
        .battlefield(P0, &[JINNIE_FAY_JETMIRS_SECOND])
        .hand(P0, &[RAISE_THE_ALARM])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = cast(&s, P0, &RAISE_THE_ALARM, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ApplyReplacement { .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the replacement's choice, got {:?}", s.pending);
    };
    let labels = queries::choice_labels(&s);
    assert_eq!(labels.len(), 3);
    assert!(labels.iter().any(|l| l.contains("Dog")));
    // Option 3 doesn't exist.
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 3
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let names = |s: &GameState| {
        let mut n: Vec<String> = s
            .permanents()
            .filter(|o| o.card.is_token)
            .map(|o| o.card.name.clone())
            .collect();
        n.sort();
        n
    };
    let dogs = option(&s, P0, 2);
    assert_eq!(names(&dogs), vec!["Dog Token", "Dog Token"]);
    let cats = option(&s, P0, 1);
    assert_eq!(names(&cats), vec!["Cat Token", "Cat Token"]);
    let declined = option(&s, P0, 0);
    assert_eq!(names(&declined), vec!["Soldier Token", "Soldier Token"]);
    assert!(declined.pending.is_none());
}

/// Rules 614.1c / 611.2a / 614.12: "the next time one or more creatures
/// you control enter this turn, each enters with two additional +1/+1
/// counters": every creature entering in that one event gets them, then the
/// effect is used up; an opponent's creature entering doesn't use it.
#[test]
fn the_next_time_creatures_enter_each_enters_with_additional_counters() {
    let cub = || CardDefinition::creature_token("Cub", &[Color::Green], &["Bear"], 1, 1);
    let weave = CardDefinition::enchantment(OracleId::new("test-weave"), "Test Weave", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::Enters {
                    what: ObjectFilter::creature().you_control(),
                },
                instead: Instead::NextTimeOnly(Box::new(Instead::EntersWithCounters {
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(2),
                })),
            })]),
        ))
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
            vec![],
            Effect::create_tokens(cub(), 2),
        ))
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{2}").unwrap())],
            vec![],
            Effect::create_tokens_for(PlayerRef::EachOpponent, cub(), Amount::Fixed(1)),
        ));
    let s = Scenario::new()
        .permanent(P0, weave)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let weave = s.find_on_battlefield_named(P0, "Test Weave").unwrap();
    let run = |s: &GameState, i: usize| {
        resolve_top(&activate(s, P0, weave, i, vec![], Payment::from_pool()).unwrap())
    };
    let cubs = |s: &GameState, p: PlayerId| -> Vec<u32> {
        s.battlefield
            .iter()
            .filter_map(|id| s.object(*id))
            .filter(|o| o.controller == p && o.card.name == "Cub")
            .map(|o| o.counter(&CounterKind::PlusOnePlusOne))
            .collect()
    };
    let s = run(&s, 0);
    // An opponent's creature: not "you control"; it isn't used up.
    let s = run(&s, 2);
    assert_eq!(cubs(&s, P1), vec![0]);
    // Two at once: each gets two.
    let s = run(&s, 1);
    assert_eq!(cubs(&s, P0), vec![2, 2]);
    // Used up.
    let s = run(&s, 1);
    let mut counts = cubs(&s, P0);
    counts.sort();
    assert_eq!(counts, vec![0, 0, 2, 2]);
}

// ----- Replacing learning from a graveyard (113.6b, 614.1a, 701.48a) ---------------------

/// "As long as this card is in your graveyard, if you would learn, you may
/// instead return this card to the battlefield."
fn test_phoenix() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-phoenix"),
        "Test Phoenix",
        "{0}",
        &["Phoenix"],
        2,
        2,
    )
    .with_ability(Ability::as_long_as(
        Condition::this_card_in_your_graveyard(),
        StaticAbility::instead_of_learning(Effect::put_onto_battlefield(Objects::This), true),
    ))
}

/// "Learn."
fn test_lesson_hunt() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-lesson-hunt"), "Test Lesson Hunt", "{0}")
        .spell(vec![], Effect::learn())
}

fn learn_with(phoenix_on_battlefield: bool) -> GameState {
    let sc = Scenario::new()
        .card_in_hand(P0, test_lesson_hunt())
        .library(P0, &[ISLAND])
        .sideboard(P0, &[REDIRECT_LIGHTNING]);
    let sc = if phoenix_on_battlefield {
        sc.permanent(P0, test_phoenix())
    } else {
        sc.card_in_graveyard(P0, test_phoenix())
    };
    let s = sc.build();
    let hunt = s.find_in_hand_named(P0, "Test Lesson Hunt").unwrap();
    resolve_top(&cast_from(&s, P0, hunt, vec![], Payment::from_pool()).unwrap())
}

/// Rules 113.6b / 614.1a: the card's replacement works from the graveyard
/// it says it works in; taking it, the card returns and nothing is learned.
#[test]
fn a_graveyard_card_may_replace_learning() {
    let s = learn_with(false);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChoiceOf { .. },
            ..
        })
    ));
    let s = option(&s, P0, 0);
    assert!(
        s.permanents().any(|o| o.card.name == "Test Phoenix"),
        "returned to the battlefield"
    );
    assert!(
        s.player(P0)
            .graveyard
            .iter()
            .all(|id| s.object(*id).unwrap().card.name != "Test Phoenix")
    );
    assert!(s.pending.is_none(), "nothing learned");
    assert_eq!(s.player(P0).sideboard.len(), 1);
}

/// Rule 614.1a: "you may instead": declining, the player learns.
#[test]
fn declining_the_replacement_learns() {
    let s = learn_with(false);
    let s = option(&s, P0, 1);
    // An empty hand: straight to the Lesson.
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &REDIRECT_LIGHTNING).is_some());
    assert!(!s.permanents().any(|o| o.card.name == "Test Phoenix"));
}

/// Rule 113.6b: on the battlefield, the ability that works only from the
/// graveyard doesn't apply.
#[test]
fn the_graveyard_replacement_doesnt_work_on_the_battlefield() {
    let s = learn_with(true);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::FromOutsideGame { .. },
            ..
        })
    ));
}

/// Rules 614.1a / 616.1b / 111.2: "each token that would be created under
/// an opponent's control this turn is created under your control instead":
/// any token (not only creatures); its owner is still the player who
/// created it; tokens created under your own control are unaffected.
#[test]
fn rule_616_1b_tokens_created_under_your_control_instead() {
    let instant = |name: &str, effect: Effect| {
        CardDefinition::instant(OracleId::new(format!("test-{name}")), name, "{0}")
            .spell(vec![], effect)
    };
    let purse = instant(
        "Purse",
        Effect::this_turn_only(StaticAbility::Replace {
            event: ProposedEvent::TokensCreated {
                by: Who::Opponent,
                what: None,
            },
            instead: Instead::EntersUnderYourControl,
        }),
    );
    let trinket = CardDefinition::artifact_token("Trinket", &[]);
    let make = |name: &str| instant(name, Effect::create_tokens(trinket.clone(), 1));
    let s = Scenario::new()
        .card_in_hand(P0, purse)
        .card_in_hand(P0, make("Mine"))
        .card_in_hand(P1, make("Theirs"))
        .build();
    let cast_named = |s: &GameState, p: PlayerId, name: &str| {
        let card = s.find_in_hand_named(p, name).unwrap();
        resolve_top(&cast_from(s, p, card, vec![], Payment::default()).unwrap())
    };
    let s = cast_named(&s, P0, "Purse");
    let s = cast_named(&s, P0, "Mine");
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Theirs");
    let trinkets: Vec<(PlayerId, PlayerId)> = s
        .permanents()
        .filter(|o| o.card.name == "Trinket")
        .map(|o| (o.controller, o.owner))
        .collect();
    assert_eq!(trinkets, vec![(P0, P0), (P0, P1)]);
}

/// Rule 616.1b: whose control a token is created under is settled before the
/// other effects that would change its creation: "if tokens would be created
/// under your control, twice that many" is then the new controller's, not
/// the creating player's. Rule 111.2: the player creating it is still its
/// owner, so "if you would create a token, ..." is still theirs.
#[test]
fn rule_616_1b_who_gets_the_tokens_is_settled_before_how_many() {
    let trinket = || CardDefinition::artifact_token("Trinket", &[]);
    let replaces = |name: &str, by: Who, what: Option<ObjectFilter>, instead: Instead| {
        CardDefinition::enchantment(OracleId::new(format!("test-{name}")), name, "{0}")
            .with_ability(Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::TokensCreated { by, what },
                instead,
            }))
    };
    let purse = || {
        replaces(
            "Purse",
            Who::Opponent,
            None,
            Instead::EntersUnderYourControl,
        )
    };
    let twice = || replaces("Twice", Who::You, None, Instead::Double);
    let creating = || {
        let yours = Some(ObjectFilter::permanent().you_own());
        replaces("Creating", Who::Any, yours, Instead::Triple)
    };
    // The controllers and owners of the Trinkets `P0` creates one of.
    let made = |mine: Vec<CardDefinition>, theirs: Vec<CardDefinition>| {
        let make = CardDefinition::sorcery(OracleId::new("test-make"), "Make", "{0}")
            .spell(vec![], Effect::create_tokens(trinket(), 1));
        let mut s = Scenario::new().card_in_hand(P0, make);
        for (p, cards) in [(P0, mine), (P1, theirs)] {
            for card in cards {
                s = s.permanent(p, card);
            }
        }
        let s = s.build();
        let card = s.find_in_hand_named(P0, "Make").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        s.permanents()
            .filter(|o| o.card.name == "Trinket")
            .map(|o| (o.controller, o.owner))
            .collect::<Vec<_>>()
    };
    assert_eq!(made(vec![twice()], vec![]), vec![(P0, P0); 2]);
    assert_eq!(made(vec![twice()], vec![purse()]), vec![(P1, P0)]);
    assert_eq!(made(vec![], vec![purse(), twice()]), vec![(P1, P0); 2]);
    assert_eq!(made(vec![creating()], vec![purse()]), vec![(P1, P0); 3]);
    assert_eq!(made(vec![], vec![purse(), creating()]), vec![(P1, P0)]);
    // Each effect applies once (614.5): with one on each side the token
    // stays with the player creating it.
    assert_eq!(
        made(vec![purse(), twice()], vec![purse()]),
        vec![(P0, P0); 2]
    );
}

/// Rules 113.7a / 608.2h / 609.7a: "when this dies, it deals 1 damage to
/// any target": the creature as it last existed on the battlefield deals
/// the damage, so "if another red source you control would deal damage
/// ..., it deals that much damage plus 1 instead" (Jaya, Venerated
/// Firemage) applies to it: a red Devil token's or a red creature card's.
#[test]
fn a_dies_trigger_deals_damage_from_its_source_as_it_last_existed() {
    let jaya = CardDefinition::enchantment(OracleId::new("test-firemage"), "Test Firemage", "{0}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                to: None,
                source: ObjectFilter::in_zone(FilterZone::Any)
                    .you_control()
                    .color(Color::Red)
                    .other(),
                opponents_only: false,
                to_player: None,
                combat: None,
            },
            instead: Instead::plus(1),
        }));
    let kill = CardDefinition::instant(OracleId::new("test-kill"), "Test Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    for token in [false, true] {
        let mut devil = CardDefinition::creature(
            OracleId::new("test-devil"),
            "Test Devil",
            "{R}",
            &["Devil"],
            1,
            1,
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("When this creature dies, it deals 1 damage to any target."),
        );
        devil.is_token = token;
        let s = Scenario::new()
            .permanent(P0, jaya.clone())
            .permanent(P0, devil)
            .card_in_hand(P0, kill.clone())
            .build();
        let d = s.find_on_battlefield_named(P0, "Test Devil").unwrap();
        let card = s.find_in_hand_named(P0, "Test Kill").unwrap();
        let s = resolve_top(
            &cast_from(&s, P0, card, vec![Target::Object(d)], Payment::from_pool()).unwrap(),
        );
        let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        let s = resolve_top(&s);
        assert_eq!(s.player(P1).life, 18, "1 plus 1 (token: {token})");
    }
}

/// Rules 614.13, 609.3: "As this creature enters, exile an instant or
/// sorcery card from your graveyard" exiles exactly one when there is one
/// (choosing none, or two, is refused); its power and toughness are the
/// exiled card's mana value (607.2a).
#[test]
fn rule_614_13_exile_exactly_one_card_as_it_enters() {
    let lore = CardDefinition::creature(OracleId::new("test-lore"), "Lore", "{3}{U}", &[], 0, 0)
        .star_pt(true, true)
        .with_ability(Ability::as_enters_exile_exactly(
            ObjectFilter::card_in_graveyard()
                .you_control()
                .any_type(&[CardType::Instant, CardType::Sorcery]),
            Amount::Fixed(1),
        ))
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: Amount::Aggregate {
                    over: Objects::ExiledWithThis,
                    what: Aggregate::TotalManaValue,
                },
                toughness: Amount::Aggregate {
                    over: Objects::ExiledWithThis,
                    what: Aggregate::TotalManaValue,
                },
            },
        ));
    let s = Scenario::new()
        .graveyard(P0, &[LIGHTNING_BOLT, CANCEL, BEAR_CUB])
        .card_in_hand(P0, lore)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let card = s.find_in_hand_named(P0, "Lore").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EnterExiling {
        candidates,
        object,
        min,
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the exile choice, got {:?}", s.pending);
    };
    assert_eq!((candidates.len(), min), (2, 1));
    let none = GameAction::ChooseObjects {
        player: P0,
        objects: vec![],
    };
    assert!(apply(&s, none, &ApplyFlags::NONE).is_err(), "exactly one");
    let both = GameAction::ChooseObjects {
        player: P0,
        objects: candidates.clone(),
    };
    assert!(apply(&s, both, &ApplyFlags::NONE).is_err(), "exactly one");
    let cancel = s.find_in_graveyard(P0, &CANCEL).unwrap();
    let s = choose(&s, P0, vec![cancel]);
    assert_eq!(s.power(object), Some(3));
    assert_eq!(s.toughness(object), Some(3));
}

/// Rule 614.1a: "if a source you control would deal noncombat damage to a
/// creature an opponent controls, put that many -1/-1 counters on that
/// creature instead": the damage isn't dealt (no damage marked), the
/// counters are; damage to its controller's own creature or to a player
/// is dealt as usual.
#[test]
fn rule_614_1a_damage_replaced_by_an_effect_on_that_creature() {
    let scarrer = CardDefinition::creature(
        OracleId::new("test-scarrer"),
        "Scarrer",
        "{R}",
        &["Wizard"],
        1,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            source: ObjectFilter::in_zone(FilterZone::Any).you_control(),
            opponents_only: true,
            combat: Some(false),
            to: Some(ObjectFilter::creature()),
            to_player: None,
        },
        instead: Instead::Effect(Box::new(Effect::PutCounters {
            on: Objects::Triggering,
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::EventAmount,
        })),
    }));
    let s = Scenario::new()
        .permanent(P0, scarrer)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let o = s.object(giant).unwrap();
    assert_eq!(o.damage, 0);
    assert_eq!(o.counter(&CounterKind::MinusOneMinusOne), 2);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(1)));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none(),
        "dealt as usual"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
}

/// Rules 614.1c / 205.1b: "Each other creature you control enters with a
/// number of additional +1/+1 counters on it equal to this creature's
/// power and as a Mutant in addition to its other types" (Master
/// Biomancer): the power read as the creature enters; the type is part of
/// how it enters, so it's a Mutant from the start (and stays one).
#[test]
fn rule_614_1c_other_creatures_enter_as_a_type_with_counters() {
    let others = ObjectFilter::creature().you_control().other();
    let biomancer = CardDefinition::creature(
        OracleId::new("test-biomancer"),
        "Test Biomancer",
        "{2}{G}{U}",
        &["Elf", "Wizard"],
        2,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: others.clone(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        },
        condition: None,
    }))
    .with_ability(Ability::Static(StaticAbility::EntersAs {
        filter: others,
        changes: CharacteristicChanges {
            add_subtypes: vec!["Mutant".to_string()],
            ..Default::default()
        },
    }));
    let s = Scenario::new()
        .permanent(P0, biomancer)
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    let c = s.characteristics(bears).unwrap();
    assert!(c.subtypes.iter().any(|t| t == "Mutant"), "{:?}", c.subtypes);
    assert!(c.subtypes.iter().any(|t| t == "Bear"));
    let bio = s.find_on_battlefield_named(P0, "Test Biomancer").unwrap();
    assert!(
        !s.characteristics(bio)
            .unwrap()
            .subtypes
            .iter()
            .any(|t| t == "Mutant")
    );
}

/// Rules 614.1a / 303.4e / 702.5d: "if a source would deal damage to
/// enchanted player, it deals double that damage to that player instead",
/// on an Aura attached to a player: only damage to that player doubles,
/// and with the Aura attached to no one, none does.
#[test]
fn a_damage_replacement_for_the_enchanted_player() {
    let curse = CardDefinition::aura_enchanting_player(
        OracleId::new("test-bloodletting"),
        "Test Bloodletting",
        "{0}",
        ControllerFilter::Any,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::damage_dealt(
            ObjectFilter::in_zone(FilterZone::Any),
            None,
            Some(Who::EnchantedPlayer),
        ),
        instead: Instead::Double,
    }));
    let mut s = Scenario::new()
        .permanent(P0, curse)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let id = s
        .find_on_battlefield_named(P0, "Test Bloodletting")
        .unwrap();
    let unattached = s.clone();
    s.object_mut(id).unwrap().attached_to_player = Some(P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 14, "doubled to the enchanted player");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 17, "not to another player");

    let s = resolve_top(&cast(
        &unattached,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.player(P1).life,
        17,
        "enchanting no one, it applies to no one"
    );
}

/// Rule 614.1a: "if a creature you control would die, return it to its
/// owner's hand instead": it goes to its owner's hand, never to a
/// graveyard; a creature of an opponent's dies as usual.
#[test]
fn rule_614_1a_return_to_hand_instead_of_dying() {
    let magemark = CardDefinition::enchantment(OracleId::new("test-mark"), "Test Mark", "{0}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::creature().you_control(),
            },
            instead: Instead::ReturnToHand,
        }));
    let s = Scenario::new()
        .permanent(P0, magemark)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Rules 611.2a / 614.1a: "the next time [it] would be destroyed this turn,
/// [effect] instead" replaces one destruction.
#[test]
fn the_next_destruction_is_replaced_once() {
    let spell = |id: &str, effect| {
        CardDefinition::sorcery(OracleId::new(id), id, "{0}")
            .spell(vec![TargetSpec::creature()], effect)
    };
    let save = spell(
        "save",
        Effect::rule_about(Objects::Target(0), |it| StaticAbility::Replace {
            event: ProposedEvent::Destroyed { what: it },
            instead: Instead::NextTimeOnly(Box::new(Instead::Effect(Box::new(Effect::gain_life(
                1,
            ))))),
        }),
    );
    let destroy = spell("destroy", Effect::Destroy(Objects::Target(0)));
    let mut s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, save)
        .card_in_hand(P0, destroy.clone())
        .card_in_hand(P0, destroy)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    for (id, alive) in [("save", true), ("destroy", true), ("destroy", false)] {
        let target = vec![Target::Object(bears)];
        s = resolve_stack(&cast(
            &s,
            P0,
            &OracleId::new(id),
            target,
            Payment::default(),
        ));
        assert_eq!(s.object(bears).is_some(), alive, "{id}");
    }
    assert_eq!(s.player(P0).life, 21);
}

/// Rules 113.1b / 614.1a: "until your next upkeep, for each 1 damage that
/// would be dealt to you, remove a charge counter from this enchantment
/// instead": "this enchantment" is what gave the player the effect.
#[test]
fn a_replacement_a_player_gets_names_its_source() {
    let charge = CounterKind::Named("charge".into());
    let shell = CardDefinition::enchantment(OracleId::new("test-shell"), "Shell", "{0}")
        .with_ability(Ability::activated(
            vec![],
            vec![],
            Effect::player_gets(
                PlayerRef::Controller,
                StaticAbility::Replace {
                    event: ProposedEvent::damage_to_player(Who::You, None, None),
                    instead: Instead::Effect(Box::new(Effect::RemoveCounters {
                        from: Objects::This,
                        counter: charge.clone(),
                        count: Amount::EventAmount,
                    })),
                },
            ),
        ));
    let s = Scenario::new()
        .permanent(P0, shell)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let id = s.find_on_battlefield_named(P0, "Shell").unwrap();
    let mut s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::default()).unwrap());
    s.object_mut(id).unwrap().counters.insert(charge.clone(), 5);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.object(id).unwrap().counters.get(&charge), Some(&2));
}

/// Rules 614.1a / 614.12: "until end of turn, if one or more creatures would
/// enter from exile or after being cast from exile, their owners shuffle
/// them into their libraries instead": a creature returned from exile, or
/// cast from there, doesn't enter; one cast from hand or returned from a
/// graveyard does, and so does an artifact returned from exile.
#[test]
fn creatures_entering_from_exile_are_shuffled_into_their_owners_libraries() {
    let from_exile = |p: Predicate| ObjectFilter::in_zone(FilterZone::Any).with(p);
    let instant = |name: &str, targets, effect| {
        CardDefinition::instant(OracleId::new(name), name, "{0}").spell(targets, effect)
    };
    let blink = instant(
        "Dont",
        vec![],
        Effect::player_gets(
            PlayerRef::Controller,
            StaticAbility::Replace {
                event: ProposedEvent::Enters {
                    what: ObjectFilter::creature().any_of(vec![
                        from_exile(Predicate::EnteredFrom(FilterZone::Exile)),
                        from_exile(Predicate::CastFrom(FilterZone::Exile)),
                    ]),
                },
                instead: Instead::ShuffleIntoLibrary,
            },
        ),
    );
    let flicker = instant(
        "Flicker",
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(ObjectFilter::permanent())).named("exiled"),
            Effect::PutOntoBattlefield {
                what: Objects::named("exiled"),
                owner_controls: true,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        ]),
    );
    let raise = instant(
        "Raise",
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(ObjectFilter::card_in_graveyard()),
            owner_controls: true,
            tapped: false,
            counters: vec![],
            under: None,
            attached_to: None,
        },
    );
    let allow = instant(
        "Allow",
        vec![],
        Effect::MayPlay {
            what: Objects::Matching(ObjectFilter::card_in_exile()),
            choose: None,
            until: effect::PlayUntil::EndOfTurn,
            free: true,
            cast_only: true,
            terms: Default::default(),
        },
    );
    let trinket = CardDefinition::artifact(OracleId::new("trinket"), "Trinket", "{1}");
    let s = Scenario::new()
        .permanent(P0, trinket)
        .battlefield(P1, &[BEAR_CUB])
        .exile(P0, &[SIEGE_WURM])
        .graveyard(P0, &[HILL_GIANT])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .card_in_hand(P0, blink)
        .card_in_hand(P0, flicker)
        .card_in_hand(P0, raise)
        .card_in_hand(P0, allow)
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .build();
    let play = |s: &GameState, name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap())
    };
    let s = play(&s, "Dont");
    let wurm = exiled(&s, &SIEGE_WURM);
    let s = resolve_top(&cast_from(&play(&s, "Allow"), P0, wurm, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &SIEGE_WURM).is_none());
    assert!(find_in_library(&s, P0, &SIEGE_WURM).is_some());
    let s = play(&s, "Flicker");
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(find_in_library(&s, P1, &BEAR_CUB).is_some(), "its owner's");
    assert!(s.find_on_battlefield_named(P0, "Trinket").is_some());
    let s = play(&s, "Raise");
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Rules 614.1a / 111.1: "those tokens plus that many Frogs are created
/// instead"; two such effects apply one after the other, the second to the
/// Frogs of the first too; a doubler before or after it gives the same.
#[test]
fn a_replacement_adds_as_many_tokens_as_are_created() {
    let adder =
        |name: &str| token_replacer(name, None, Instead::AlsoCreateThatMany(Box::new(frog())));
    let doubler = || token_replacer("Doubler", None, Instead::Double);
    for (replacers, soldiers, frogs) in [
        (vec![adder("Adder")], 2, 2),
        (vec![adder("Adder"), adder("Other Adder")], 2, 6),
        (vec![adder("Adder"), doubler()], 4, 4),
        (vec![doubler(), adder("Adder")], 4, 4),
    ] {
        let mut scenario = Scenario::new().card_in_hand(P0, make_two_soldiers());
        for replacer in replacers {
            scenario = scenario.permanent(P0, replacer);
        }
        let s = muster(&scenario.build());
        assert_eq!(tokens_named(&s, "Soldier Token"), soldiers);
        assert_eq!(tokens_named(&s, "Frog Token"), frogs);
    }
    // The opponent's doesn't apply to P0's tokens.
    let s = Scenario::new()
        .permanent(P1, adder("Adder"))
        .card_in_hand(P0, make_two_soldiers())
        .build();
    assert_eq!(tokens_named(&muster(&s), "Frog Token"), 0);
}

/// Rule 614.1a, and the ruling on such effects ("anything else specified in
/// the effect creating the token applies to both"): added tokens enter
/// tapped and with counters as the others do; one that can't be attached
/// enters unattached beside an Aura token (303.7).
#[test]
fn added_tokens_enter_as_the_instruction_says() {
    let adder = || token_replacer("Adder", None, Instead::AlsoCreateThatMany(Box::new(frog())));
    let making = |effect: Effect| {
        let spell = CardDefinition::instant(OracleId::new("test-muster"), "Test Muster", "{0}")
            .spell(vec![], effect);
        let s = Scenario::new()
            .permanent(P0, adder())
            .battlefield(P0, &[BEAR_CUB])
            .card_in_hand(P0, spell)
            .build();
        muster(&s)
    };
    let the = |s: &GameState, name: &str| {
        s.permanents()
            .find(|o| o.card.name == name)
            .unwrap()
            .clone()
    };
    let soldier = CardDefinition::creature_token("Soldier", &[], &["Soldier"], 1, 1);
    let s = making(
        Effect::create_tokens(soldier, 1)
            .tokens_tapped()
            .entering_with_counters(CounterKind::PlusOnePlusOne, Amount::Fixed(2)),
    );
    for name in ["Soldier Token", "Frog Token"] {
        let token = the(&s, name);
        assert!(token.tapped);
        assert_eq!(token.counter(&CounterKind::PlusOnePlusOne), 2);
    }

    let role = crate::cards::token(&crate::cards::token_ids::ROYAL).unwrap();
    let s = making(
        Effect::create_tokens(role, 1)
            .attached_to(Objects::Matching(ObjectFilter::creature().subtype("Bear"))),
    );
    let bear = s.find_on_battlefield(P0, &BEAR_CUB);
    assert_eq!(the(&s, "Royal").attached_to, bear);
    assert_eq!(the(&s, "Frog Token").attached_to, None);
}

/// Rule 614.1a: "if you would create a Soldier or Frog token, instead
/// create one of each": for each one that would be created, other tokens in
/// the event left alone; with two of them, each token the first makes is
/// replaced by the second.
#[test]
fn a_replacement_creates_one_of_each_for_each_token() {
    let soldier = || CardDefinition::creature_token("Soldier", &[], &["Soldier"], 1, 1);
    let one_of_each = |name: &str| {
        token_replacer(
            name,
            Some(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::permanent().subtype("Soldier"),
                ObjectFilter::permanent().subtype("Frog"),
            ])),
            Instead::CreateOneOfEach(vec![soldier(), frog()]),
        )
    };
    let newt = || CardDefinition::creature_token("Newt", &[], &["Newt"], 1, 1);
    let count = |s: &GameState| {
        ["Soldier Token", "Frog Token", "Newt Token"].map(|name| tokens_named(s, name))
    };
    let s = Scenario::new()
        .permanent(P0, one_of_each("Manufactor"))
        .card_in_hand(P0, make_two_soldiers())
        .build();
    assert_eq!(count(&muster(&s)), [2, 2, 0]);

    // Two of them: twice as many again (each of the four becomes two).
    let s = Scenario::new()
        .permanent(P0, one_of_each("Manufactor"))
        .permanent(P0, one_of_each("Other Manufactor"))
        .card_in_hand(P0, make_two_soldiers())
        .build();
    assert_eq!(count(&muster(&s)), [4, 4, 0]);

    // A Newt created with the Soldiers isn't replaced.
    let s = Scenario::new()
        .permanent(
            P0,
            token_replacer("Qu", None, Instead::AlsoCreateToken(Box::new(newt()))),
        )
        .permanent(P0, one_of_each("Manufactor"))
        .card_in_hand(P0, make_two_soldiers())
        .build();
    assert_eq!(count(&muster(&s)), [2, 2, 1]);
}

/// Rule 608.2n: a spell leaves the stack after all its instructions, so "if a
/// card would be put into a graveyard, exile it instead" of a permanent the
/// spell itself removed doesn't apply to it.
#[test]
fn a_spell_isnt_exiled_by_the_permanent_it_removed() {
    let smash = CardDefinition::sorcery(OracleId::new("test-smash"), "Test Smash", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[REST_IN_PEACE, BEAR_CUB])
        .card_in_hand(P0, smash)
        .build();
    let card = s.find_in_hand_named(P0, "Test Smash").unwrap();
    let cast_at = |target: &OracleId| {
        let target = s.find_on_battlefield(P0, target).unwrap();
        let s = cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(target)],
            Payment::default(),
        );
        resolve_top(&s.unwrap())
    };
    let graveyard = |s: &GameState| s.player(P0).graveyard.len();
    assert_eq!(graveyard(&cast_at(&BEAR_CUB)), 0, "both exiled");
    // Rest in Peace itself is exiled (it applies to itself), the spell isn't.
    let s = cast_at(&REST_IN_PEACE);
    exiled(&s, &REST_IN_PEACE);
    assert_eq!(graveyard(&s), 1);
}

/// Rule 113.6: "if a card would be put into a graveyard from anywhere,
/// exile it instead" functions only on the battlefield, so the enchantment
/// that says it isn't exiled itself as it's milled or discarded. "If this
/// card would be put into a graveyard from anywhere" is about the card, and
/// works wherever it is.
#[test]
fn a_card_that_replaces_others_moves_doesnt_replace_its_own_off_the_battlefield() {
    let (player, one) = (PlayerRef::Controller, Amount::Fixed(1));
    let mill = Effect::Mill {
        player,
        count: one.clone(),
    };
    let discard = Effect::Discard {
        player,
        count: Some(one),
    };
    let after = |card: &OracleId, milled: bool| {
        let effect = if milled { &mill } else { &discard };
        let spell = CardDefinition::sorcery(OracleId::new("test-lose"), "Test Lose", "{0}")
            .spell(vec![], effect.clone());
        let s = Scenario::new();
        let s = match milled {
            true => s.library(P0, std::slice::from_ref(card)),
            false => s.hand(P0, std::slice::from_ref(card)),
        };
        let s = s.card_in_hand(P0, spell).build();
        let spell = s.find_in_hand_named(P0, "Test Lose").unwrap();
        let s = resolve_top(&cast_from(&s, P0, spell, vec![], Payment::default()).unwrap());
        assert_eq!(s.pending, None);
        s
    };
    for milled in [true, false] {
        let s = after(&REST_IN_PEACE, milled);
        assert!(s.exile.is_empty(), "nothing exiles it");
        assert!(s.find_in_graveyard(P0, &REST_IN_PEACE).is_some());
        let s = after(&PROGENITUS, milled);
        assert!(s.find_in_graveyard(P0, &PROGENITUS).is_none());
        assert_eq!(s.player(P0).library.len(), 1, "shuffled in");
    }
}

/// Rules 614.12 / 614.1a: "if this creature would enter and it wasn't cast,
/// exile it instead" is the entering permanent's own: it never enters, from
/// any zone, and a token with it never exists on the battlefield; cast, it
/// enters.
#[test]
fn a_permanent_exiled_instead_of_entering_by_its_own_ability() {
    let spawn = || {
        CardDefinition::creature(OracleId::new("test-spawn"), "Spawn", "{G}", &[], 3, 3)
            .with_ability(Ability::as_long_as(
                Condition::AmountEquals {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::ManaSpentToCast,
                    },
                    n: 0,
                },
                StaticAbility::Replace {
                    event: ProposedEvent::Enters {
                        what: ObjectFilter::attached_self(),
                    },
                    instead: Instead::Exile,
                },
            ))
    };
    let raise = CardDefinition::sorcery(OracleId::new("test-raise"), "Raise", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::put_onto_battlefield(Objects::Target(0)),
    );
    let twin = CardDefinition::sorcery(OracleId::new("test-twin"), "Twin", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::CreateTokenCopies {
            of: Objects::Target(0),
            count: Amount::Fixed(1),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            except: CopyExceptions::default(),
            tapped: false,
            attached_to: None,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, spawn())
        .card_in_hand(P0, raise)
        .card_in_hand(P0, twin)
        .card_in_graveyard(P0, spawn())
        .mana(P0, ManaType::Green, 1)
        .build();
    let hand = |s: &GameState, name: &str| s.find_in_hand_named(P0, name).unwrap();
    let cast_it = |s: &GameState, name: &str, targets, payment| {
        resolve_top(&cast_from(s, P0, hand(s, name), targets, payment).unwrap())
    };
    let entered = cast_it(&s, "Spawn", vec![], Payment::from_pool());
    let there = entered.find_on_battlefield_named(P0, "Spawn").unwrap();
    let dead = vec![Target::Object(entered.player(P0).graveyard[0])];
    let raised = cast_it(&entered, "Raise", dead, Payment::default());
    assert_eq!(raised.exile.len(), 1);
    assert_eq!(raised.permanents().count(), 1);
    let copied = cast_it(
        &entered,
        "Twin",
        vec![Target::Object(there)],
        Payment::default(),
    );
    assert_eq!(copied.permanents().count(), 1, "the token never entered");
}

/// Rules 616.1c / 614.12: "exile it instead" is judged on what a permanent
/// entering as a copy becomes, whether the ability is what it copied or
/// another permanent's: it never enters, and leaves the zone it was in for
/// exile. Not copying, it enters. "Its owner shuffles it into their library
/// instead" is judged the same way.
#[test]
fn a_permanent_entering_as_a_copy_is_exiled_instead() {
    let uncast = CardDefinition::creature(OracleId::new("test-spawn"), "Spawn", "{G}", &[], 3, 3)
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Enters {
                what: ObjectFilter::attached_self(),
            },
            instead: Instead::Exile,
        }));
    let mirror = CardDefinition::artifact(OracleId::new("test-mirror"), "Mirror", "{1}")
        .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::creature(),
            except: CopyExceptions::default(),
            then: None,
        }));
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{1}")
        .with_ability(Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Graveyard)
                    .object(ObjectFilter::in_zone(FilterZone::Any).you_own()),
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            },
        ));
    let entering = |other: CardDefinition, on: &[OracleId], copying: usize| {
        let s = Scenario::new()
            .permanent(P1, other)
            .permanent(P0, watcher.clone())
            .battlefield(P1, on)
            .card_in_graveyard(P0, mirror.clone())
            .card_in_hand(P0, test_dig())
            .build();
        let mirror = Target::Object(s.player(P0).graveyard[0]);
        let dig = s.find_in_hand_named(P0, "Test Dig").unwrap();
        let s = resolve_top(&cast_from(&s, P0, dig, vec![mirror], Payment::default()).unwrap());
        let Some(Decision::EnterAsCopy { candidates, .. }) = &s.pending else {
            panic!("{:?}", s.pending);
        };
        let s = resolve_stack(&choose(&s, P0, candidates[..copying].to_vec()));
        let mine = s.permanents_controlled_by(P0).len() - 1;
        let gone = s.exile.len() + 10 * s.player(P0).library.len();
        (mine, gone, s.player(P0).life)
    };
    let cub = || CardDefinition::creature(OracleId::new("test-cub"), "Cub", "{G}", &[], 2, 2);
    assert_eq!(entering(uncast.clone(), &[], 1), (0, 1, 21));
    assert_eq!(entering(uncast, &[], 0), (1, 0, 21));
    assert_eq!(entering(cub(), &[], 1), (1, 0, 21));
    assert_eq!(entering(cub(), &[CONTAINMENT_PRIEST], 1), (0, 1, 21));
    assert_eq!(entering(cub(), &[CONTAINMENT_PRIEST], 0), (1, 0, 21));
    let no_creatures = || {
        cub().with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Enters {
                what: ObjectFilter::creature(),
            },
            instead: Instead::ShuffleIntoLibrary,
        }))
    };
    assert_eq!(entering(no_creatures(), &[], 1), (0, 10, 21), "shuffled");
    assert_eq!(entering(no_creatures(), &[], 0), (1, 0, 21));
    // What it would take from the others, it hasn't yet.
    let hush = cub().with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::creature()
            .color(Color::White)
            .opponent_controls(),
        changes: CharacteristicChanges {
            lose_all_abilities: true,
            ..Default::default()
        },
    }));
    assert_eq!(entering(hush, &[CONTAINMENT_PRIEST], 1), (0, 1, 21));
}

/// Rules 111.1, 614.1a, 616.1: the event a replacement of token creation
/// modifies is everything one instruction would have the player create:
/// "those tokens plus a Frog" is one Frog, whatever kinds "those" are or
/// whatever they're copies of; "twice that many" is of each; "that many
/// Angels instead" of the ones it's about; and what was named stays named.
#[test]
fn replacing_tokens_of_several_kinds_created_together() {
    let made = |with: Vec<CardDefinition>, effect: Effect| {
        let make = CardDefinition::instant(OracleId::new("test-muster"), "Test Muster", "{0}")
            .spell(vec![], effect);
        let mut s = Scenario::new()
            .permanent(P0, frog())
            .permanent(P0, frog())
            .card_in_hand(P0, make);
        for card in with {
            s = s.permanent(P0, card);
        }
        let s = muster(&s.build());
        ["Soldier Token", "Clue Token", "Angel Token", "Elf Token"].map(|name| {
            let tokens = s.battlefield.iter().map(|id| s.object(*id).unwrap());
            let counters = |o: &GameObject| {
                let plus = o.counters.get(&CounterKind::PlusOnePlusOne);
                plus.copied().unwrap_or(0) as i32
            };
            let sizes = tokens
                .filter(|o| o.card.name == name)
                .map(|o| 1 + counters(o));
            let mut sizes: Vec<i32> = sizes.collect();
            sizes.sort();
            sizes
        })
    };
    let token = |name: &str| CardDefinition::creature_token(name, &[], &[name], 1, 1);
    let mut clue = token("Clue");
    clue.types = vec![CardType::Artifact];
    let kinds = || {
        Effect::seq(vec![
            Effect::create_together(vec![
                Effect::create_tokens(token("Soldier"), 2).named("soldiers"),
                Effect::create_tokens(clue.clone(), 1),
            ]),
            Effect::PutCounters {
                on: Objects::named("soldiers"),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        ])
    };
    let elf = || {
        let plus = Instead::AlsoCreateToken(Box::new(token("Elf")));
        token_replacer("Plus", None, plus)
    };
    let doubler = || token_replacer("Doubler", None, Instead::Double);
    let angels = || {
        let angel = Instead::CreateTokens(Box::new(token("Angel")));
        token_replacer("Angels", Some(ObjectFilter::creature()), angel)
    };
    let none: Vec<i32> = vec![];
    assert_eq!(
        made(vec![doubler()], kinds()),
        [vec![2; 4], vec![1; 2], none.clone(), none.clone()]
    );
    let [soldiers, clues, _, elves] = made(vec![elf()], kinds());
    assert_eq!((soldiers.len(), clues.len(), elves.len()), (2, 1, 1));
    assert_eq!(
        made(vec![angels()], kinds()),
        [none.clone(), vec![1], vec![2, 2], none.clone()]
    );
    // A copy of each of two creatures: one instruction as well.
    let copies = Effect::CreateTokenCopies {
        of: Objects::Matching(ObjectFilter::creature()),
        count: Amount::Fixed(1),
        extra: vec![],
        extra_subtypes: vec![],
        player: None,
        except: Default::default(),
        tapped: false,
        attached_to: None,
    };
    let [.., elves] = made(vec![elf()], copies);
    assert_eq!(elves.len(), 1);
}
