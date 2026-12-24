//! Drawing cards (rule 121): "can't draw more than one card each turn"
//! (121.2b, Spirit of the Labyrinth), replacing an instruction to draw
//! several cards (121.2a, Alms Collector), choosing to draw (121.3,
//! 121.3a, Dire Undercurrents), additional actions on a drawn card
//! (121.6c, Sindbad) and drawing while paying a cost (121.8, Chromatic
//! Sphere).

use crate::common::*;

use crate::cards::ids::*;

use mtg_engine::*;

fn quick_study(extra: &[OracleId], opponent: &[OracleId], library: &[OracleId]) -> GameState {
    let mut mine = vec![ISLAND, ISLAND, ISLAND];
    mine.extend_from_slice(extra);
    let s = Scenario::new()
        .battlefield(P0, &mine)
        .battlefield(P1, opponent)
        .hand(P0, &[QUICK_STUDY])
        .library(P0, library)
        .library(P1, &[FOREST, FOREST])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = cast(&s, P0, &QUICK_STUDY, vec![], Payment::tap(&islands[..3]));
    resolve_top(&s)
}

#[test]
fn a_player_who_cant_draw_more_than_one_card_draws_just_one() {
    // Rule 121.2b: the second draw of "draw two cards" doesn't happen.
    let s = quick_study(&[SPIRIT_OF_THE_LABYRINTH], &[], &[FOREST, FOREST]);

    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn an_instruction_to_draw_two_is_replaced_as_a_whole() {
    // Rule 121.2a: Alms Collector replaces "draw two cards" before any
    // single draw: its controller and the caster each draw one.
    let s = quick_study(&[], &[ALMS_COLLECTOR], &[FOREST, FOREST]);

    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 1);
}

fn undercurrents_trigger(spirit: bool, target: PlayerId, p1_library: &[OracleId]) -> GameState {
    let mut mine = vec![DIRE_UNDERCURRENTS, ISLAND];
    if spirit {
        mine.push(SPIRIT_OF_THE_LABYRINTH);
    }
    let s = Scenario::new()
        .battlefield(P0, &mine)
        .hand(P0, &[AEGIS_TURTLE])
        .library(P1, p1_library)
        .build();
    let island = s.find_all_on_battlefield(P0, &ISLAND);
    let s = cast(&s, P0, &AEGIS_TURTLE, vec![], Payment::tap(&island));
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(target)]);
    resolve_top(&s)
}

#[test]
fn a_player_may_be_made_to_draw_from_an_empty_library() {
    // Rules 121.3 / 121.3a: the choice can be taken for a player with no
    // cards in their library.
    let s = undercurrents_trigger(false, P1, &[]);

    let s = option(&s, P0, 1);

    assert_eq!(
        s.player(P1).status,
        PlayerStatus::Lost,
        "drew from an empty library"
    );
}

#[test]
fn a_player_who_cant_draw_cant_be_chosen_to_draw() {
    // Rules 121.3 / 121.3a: player 0 already drew this turn and Spirit of
    // the Labyrinth is out, so the choice to have them draw can't be taken.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SPIRIT_OF_THE_LABYRINTH,
                DIRE_UNDERCURRENTS,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .hand(P0, &[QUICK_STUDY, AEGIS_TURTLE])
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = cast(&s, P0, &QUICK_STUDY, vec![], Payment::tap(&islands[..3]));
    let s = resolve_top(&s);
    assert_eq!(
        s.player(P0).hand.len(),
        2,
        "one card drawn, plus the Turtle"
    );
    let s = cast(&s, P0, &AEGIS_TURTLE, vec![], Payment::tap(&islands[3..]));
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P0)]);
    let s = resolve_top(&s);

    assert!(s.pending.is_none(), "not offered: {:?}", s.pending);
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Rules 608.2d / 121.2b: "you may draw a card. If you do, ..." isn't
/// offered to a player who can't draw, nor "you may draw two cards" to one
/// who can draw only one more, whether the draw is alone or first of
/// several instructions; what follows doesn't happen.
#[test]
fn drawing_isnt_offered_to_a_player_who_cant() {
    let offered = |limit: u32, count: i32| {
        let spell = CardDefinition::instant(OracleId::new("test-look"), "Look", "{0}").spell(
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::draw(count).named("drawn"),
                    Effect::gain_life(1),
                ])),
            },
        );
        let narset = CardDefinition::enchantment(OracleId::new("test-narset"), "Narset", "{0}")
            .with_ability(Ability::Static(StaticAbility::cant_draw_more_than(
                Who::Any,
                limit,
            )));
        let s = Scenario::new()
            .permanent(P1, narset)
            .card_in_hand(P0, spell)
            .unknown_library(P0, 1)
            .build();
        let card = s.find_in_hand_named(P0, "Look").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        assert_eq!(s.player(P0).life, 20);
        s.pending.is_some()
    };
    assert!(!offered(0, 1));
    assert!(offered(1, 1));
    assert!(!offered(1, 2));
    assert!(offered(2, 2), "an empty library doesn't matter");
}

fn sindbad(library: &[OracleId], maniac: bool) -> GameState {
    let mut mine = vec![SINDBAD];
    if maniac {
        mine.push(LABORATORY_MANIAC);
    }
    let s = Scenario::new()
        .battlefield(P0, &mine)
        .hand(P0, &[BEAR_CUB])
        .library(P0, library)
        .build();
    let sindbad = s.find_on_battlefield(P0, &SINDBAD).unwrap();
    let s = activate(&s, P0, sindbad, 0, vec![], Payment::default()).unwrap();
    resolve_top(&s)
}

#[test]
fn sindbad_discards_a_drawn_nonland_and_keeps_a_land() {
    let s = sindbad(&[BEAR_CUB], false);
    assert_eq!(
        s.player(P0).hand.len(),
        1,
        "the drawn Bear Cub was discarded"
    );
    assert_eq!(s.player(P0).graveyard.len(), 1);

    let s = sindbad(&[FOREST], false);
    assert_eq!(s.player(P0).hand.len(), 2, "the Forest is kept");
}

#[test]
fn a_replaced_draw_gets_no_additional_action() {
    // Rules 121.6 / 121.6c: Laboratory Maniac replaces the draw; there's no drawn
    // card, so nothing is discarded.
    let s = sindbad(&[], true);

    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.player(P0).hand.len(), 1);
}

fn thrill_with_sphere() -> GameState {
    Scenario::new()
        .battlefield(P0, &[CHROMATIC_SPHERE, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[THRILL_OF_POSSIBILITY, BEAR_CUB])
        .library(P0, &[FOREST, FOREST, FOREST])
        .build()
}

fn sphere_payment(s: &GameState, discard: ObjectId) -> Payment {
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let m = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let src = |source: ObjectId, choice: Option<ManaType>| ManaSource::new(source, 0, choice);
    Payment {
        mana_sources: vec![
            src(m[0], None),
            src(sphere, Some(ManaType::Red)),
            src(m[1], None),
            src(m[2], None),
        ],
        additional: vec![AdditionalCost::Discard(discard)],
        ..Payment::default()
    }
}

/// Rule 605.1a: an ability that moves a card out of a library isn't a mana
/// ability, so Chromatic Sphere can't be activated while paying for a spell;
/// it goes on the stack, and its mana and card come as it resolves.
#[test]
fn an_ability_that_draws_isnt_a_mana_ability() {
    let s = thrill_with_sphere();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let payment = sphere_payment(&s, bear);

    let err = try_cast(&s, P0, &THRILL_OF_POSSIBILITY, vec![], payment).unwrap_err();
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");

    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = activate(&s, P0, sphere, 0, vec![], Payment::tap(&[mountain])).unwrap();
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.player(P0).hand.len(), 2, "nothing drawn yet");
    let s = option(&resolve_top(&s), P0, 0);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

/// Rules 603.11 / 607.2h: Primitive Etchings' static ability reveals the
/// first card its controller draws each turn, and its linked trigger fires
/// only on what that static revealed: a creature card, the first draw only.
#[test]
fn primitive_etchings_reveals_the_first_draw() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[PRIMITIVE_ETCHINGS, ISLAND])
        .hand(P0, &[OPT])
        .library(P0, &[BEAR_CUB, SAVANNAH_LIONS, FOREST, FOREST])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.stack.len(), 1, "revealed a creature card");
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.stack.is_empty(), "the second draw isn't revealed");
    // Nor is a later draw that turn, creature or not.
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::tap(&[island])));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.stack.is_empty());

    // A land card as the first draw: revealed, but no trigger.
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[PRIMITIVE_ETCHINGS])
        .library(P0, &[FOREST, BEAR_CUB])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert!(s.stack.is_empty());
}

/// Rule 121.9: Inquisitor Eisenhorn lets its controller reveal their first
/// draw each turn, after seeing it; an instant or sorcery revealed this way
/// makes Cherubael. They're asked as they draw it, whatever it is, so the
/// opponent learns nothing of a card that isn't revealed.
#[test]
fn inquisitor_eisenhorn_may_reveal_the_first_draw() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[INQUISITOR_EISENHORN])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .build();
    let asked = |s: &GameState| matches!(s.pending, Some(Decision::RevealDrawn { .. }));
    let s = advance_until(&s, asked);
    assert!(s.stack.is_empty());
    assert!(!log_names(&s, P1, "Lightning Bolt"), "not revealed yet");
    let log = queries::log_text(&s);
    assert!(!log.iter().any(|l| l.contains("reveals")), "{log:?}");
    let revealed = option(&s, P0, 1);
    assert!(log_names(&revealed, P1, "Lightning Bolt"));
    assert_eq!(revealed.stack.len(), 1);
    let made = resolve_top(&revealed);
    assert!(made.permanents().any(|o| o.card.name == "Cherubael"));
    let kept_hidden = option(&s, P0, 0);
    assert!(!log_names(&kept_hidden, P1, "Lightning Bolt"));
    assert!(kept_hidden.stack.is_empty());

    // A land card: asked too, revealed without a trigger.
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[INQUISITOR_EISENHORN])
        .library(P0, &[FOREST, FOREST])
        .build();
    let revealed = option(&advance_until(&s, asked), P0, 1);
    assert!(log_names(&revealed, P1, "Forest"));
    assert!(revealed.stack.is_empty());
}

/// "If you would draw a card except the first one you draw in each of your
/// draw steps, draw two cards instead" (rules 614.11, 614.5).
fn bard() -> CardDefinition {
    let first_in_draw_step = Condition::All(vec![
        Condition::YourTurn,
        Condition::DuringStep(Step::Draw),
        Condition::Not(Box::new(Condition::Happened {
            event: EventFilter::drew(Who::You),
            window: Window::ThisStep,
        })),
    ]);
    CardDefinition::enchantment(OracleId::new("bard"), "Bardic Rule", "{0}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::You,
                condition: Some(Condition::Not(Box::new(first_in_draw_step))),
                already_drawn: 0,
            },
            instead: Instead::Double,
        }),
    )
}

#[test]
fn a_draw_replaced_by_two_draws_except_the_first_in_the_draw_step() {
    // Rules 504.1 / 614.11: the draw step's draw is the first one there, so
    // it isn't replaced; a later draw becomes two (614.5: those two aren't
    // replaced again).
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .permanent(P0, bard())
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[QUICK_STUDY])
        .library(P0, &[FOREST; 8])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw && s.priority.is_some());
    assert_eq!(s.player(P0).hand.len(), 2, "the draw step's draw, once");
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::tap(&islands)));
    // Quick Study's two draws become four.
    assert_eq!(s.player(P0).hand.len(), 5);
}

#[test]
fn an_instruction_to_draw_becomes_that_many_plus_one() {
    // Rules 121.2a / 614.11: "if you would draw one or more cards, you draw
    // that many cards plus one instead", while you have one or fewer cards
    // in hand; the draw step's draw is an instruction to draw one.
    let riddler = CardDefinition::enchantment(OracleId::new("riddle"), "Riddle", "{0}")
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                    what: Aggregate::Count,
                },
                n: 2,
            })),
            StaticAbility::Replace {
                event: ProposedEvent::DrawsSeveral {
                    who: Who::You,
                    at_least: 1,
                },
                instead: Instead::plus(1),
            },
        ));
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .permanent(P0, riddler)
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[QUICK_STUDY])
        .library(P0, &[FOREST; 8])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw && s.priority.is_some());
    assert_eq!(s.player(P0).hand.len(), 3, "one card in hand: draws two");
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::tap(&islands)));
    // Two in hand after casting it: not replaced.
    assert_eq!(s.player(P0).hand.len(), 4);
}

// ----- Draws replaced by effects that ask for choices (614.1a, 121.6b) ------

fn cast_quick_study(s: &GameState) -> GameState {
    resolve_top(&cast(s, P0, &QUICK_STUDY, vec![], Payment::from_pool()))
}

fn names(s: &GameState, ids: &[ObjectId]) -> Vec<String> {
    ids.iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect()
}

/// Rules 614.1a / 121.6b / 614.11a / 401.4: Abundance: each draw of Quick Study
/// asks whether to apply it; applied, "land" reveals until a land, which
/// goes to hand, and the other revealed cards go on the bottom in the
/// order chosen, before the second draw; declined, the draw happens
/// (Abundance leaves it alone, 614.5).
#[test]
fn an_optional_draw_replacement_asks_and_its_effect_makes_choices() {
    let s = Scenario::new()
        .battlefield(P0, &[ABUNDANCE])
        .hand(P0, &[QUICK_STUDY])
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, FOREST, SWAMP, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast_quick_study(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::ApplyReplacement { .. },
            ..
        })
    ));
    assert_eq!(
        queries::pending_description(&s).unwrap().text,
        "Abundance: apply it instead"
    );
    let s = option(&s, P0, 1); // apply Abundance
    let s = option(&s, P0, 0); // land
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { bottom: true, .. },
            ..
        })
    ));
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bolt, bear]);
    assert_eq!(names(&s, &s.player(P0).hand), vec!["Forest"]);
    // The second draw asks again; declined, it's an ordinary draw.
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ApplyReplacement { .. },
            ..
        })
    ));
    let s = option(&s, P0, 0);
    assert_eq!(names(&s, &s.player(P0).hand), vec!["Forest", "Swamp"]);
    assert_eq!(
        names(&s, &s.player(P0).library),
        vec!["Island", "Lightning Bolt", "Bear Cub"]
    );
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Rules 504.1 / 614.1a: the draw step's draw is replaced too, and its
/// choices are made before the active player gets priority.
#[test]
fn the_draw_steps_draw_can_be_replaced_by_an_effect_with_choices() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[ABUNDANCE])
        .library(P0, &[BEAR_CUB, FOREST])
        .build();
    let s = advance_until(&s, |s| s.pending.is_some());
    let s = option(&s, P0, 1); // apply Abundance
    let s = option(&s, P0, 1); // nonland
    assert_eq!(names(&s, &s.player(P0).hand), vec!["Bear Cub"]);
    assert_eq!(s.turn.step, Step::Draw);
    assert_eq!(s.priority, Some(P0));
}

/// "If a player would draw a card, they reveal it instead. Then any other
/// player may pay 2 life. If a player does, put that card into its owner's
/// graveyard. Otherwise, that player draws a card." (Zur's Weirding's
/// replacement.)
fn test_weirding() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-weirding"), "Test Weirding", "{0}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::Any,
                condition: None,
                already_drawn: 0,
            },
            instead: Instead::Effect(Box::new(Effect::seq(vec![
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::ThatPlayer,
                    count: Box::new(Amount::Fixed(1)),
                }),
                Effect::PayOrElse {
                    payer: PlayerRef::EachOtherThanThatPlayer,
                    cost: ResolutionCost::Life {
                        amount: Amount::Fixed(2),
                    },
                    then: Some(Box::new(Effect::PutIntoGraveyard(Objects::TopOfLibrary {
                        of: PlayerRef::ThatPlayer,
                        count: Box::new(Amount::Fixed(1)),
                    }))),
                    otherwise: Some(Box::new(Effect::DrawCards {
                        player: PlayerRef::ThatPlayer,
                        count: Amount::Fixed(1),
                    })),
                },
            ]))),
        }))
}

/// Rules 614.1a / 614.5 / 121.6b: a draw replaced by an effect in which
/// another player decides: paying 2 life mills the revealed card; not
/// paying, "that player draws a card", which this replacement doesn't
/// replace again (it had its opportunity); the second draw of the
/// instruction comes after.
#[test]
fn a_draw_replacement_another_player_decides() {
    let s = Scenario::new()
        .permanent(P1, test_weirding())
        .hand(P0, &[QUICK_STUDY])
        .library(P0, &[FOREST, SWAMP, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast_quick_study(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::PayCost { .. },
            ..
        })
    ));
    let s = pay(&s, P1, Some(Payment::default()));
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let s = pay(&s, P1, None);
    assert_eq!(names(&s, &s.player(P0).hand), vec!["Swamp"]);
    assert!(s.pending.is_none());
    assert_eq!(names(&s, &s.player(P0).library), vec!["Island"]);
}

/// Rules 115.1 / 614.1a: Plagiarize: this turn, the target player's draws
/// are replaced: they skip them and its caster draws instead (here the
/// draw step's draw).
#[test]
fn a_draw_replacement_for_a_target_player() {
    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .step(Step::Upkeep)
        .hand(P0, &[PLAGIARIZE])
        .mana(P0, ManaType::Blue, 4)
        .library(P0, &[FOREST])
        .library(P1, &[SWAMP])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &PLAGIARIZE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert!(s.player(P1).hand.is_empty(), "skipped");
    assert_eq!(names(&s, &s.player(P0).hand), vec!["Forest"]);
    assert_eq!(names(&s, &s.player(P1).library), vec!["Swamp"]);
}

/// Rules 614.1a / 611.2a: Aladdin's Lamp: the next draw is replaced by
/// looking at the top X cards, keeping one on top and drawing it; the
/// effect is then used up, so the following draw is ordinary.
#[test]
fn a_next_time_draw_replacement_applies_once() {
    let s = Scenario::new()
        .battlefield(P0, &[ALADDINS_LAMP])
        .hand(P0, &[QUICK_STUDY])
        .library(P0, &[FOREST, SWAMP, ISLAND])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let lamp = s.find_on_battlefield(P0, &ALADDINS_LAMP).unwrap();
    let s = act(
        &s,
        GameAction::activate(P0, lamp, 0)
            .x(2)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    let s = cast_quick_study(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { .. },
            ..
        })
    ));
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    // Swamp drawn by the Lamp, Island by the second, ordinary draw; Forest
    // went to the bottom.
    assert_eq!(names(&s, &s.player(P0).hand), vec!["Swamp", "Island"]);
    assert_eq!(names(&s, &s.player(P0).library), vec!["Forest"]);
}

/// Rules 614.1a / 121.6b: a draw made in the middle of another event (Lich's
/// "draw that many cards instead" of gaining life) is replaced too by an
/// effect that asks a choice (Aladdin's Lamp choosing among the top two
/// cards), asked then and there.
#[test]
fn a_draw_replacement_asks_its_choice_in_the_middle_of_another_event() {
    let salve = CardDefinition::instant(OracleId::new("test-salve"), "Salve", "{0}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Fixed(2),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[ALADDINS_LAMP, LICH])
        .card_in_hand(P0, salve)
        .library(P0, &[FOREST, SWAMP, ISLAND])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let lamp = s.find_on_battlefield(P0, &ALADDINS_LAMP).unwrap();
    let s = act(
        &s,
        GameAction::activate(P0, lamp, 0)
            .x(2)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    let card = s.find_in_hand_named(P0, "Salve").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    // 2 life become 2 draws, the first replaced by the Lamp.
    let s = resolve_top(&s);
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.pending.is_none());
    assert_eq!(names(&s, &s.player(P0).hand), vec!["Swamp", "Island"]);
    assert_eq!(s.player(P0).life, 20);
}

/// Rules 121.2b / 101.2: "each opponent can't draw more than one card each
/// turn": an opponent asked to draw two draws one; its controller draws
/// freely.
#[test]
fn opponents_cant_draw_more_than_one_card_each_turn() {
    let veil =
        CardDefinition::enchantment(OracleId::new("test-veil"), "Test Veil", "{0}").with_ability(
            Ability::Static(StaticAbility::cant_draw_more_than(Who::Opponent, 1)),
        );
    let draw_two = |id: &str| {
        CardDefinition::sorcery(OracleId::new(id), id, "{0}").spell(
            vec![TargetSpec::player()],
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        )
    };
    let s = Scenario::new()
        .permanent(P0, veil)
        .card_in_hand(P0, draw_two("test-draw-a"))
        .card_in_hand(P0, draw_two("test-draw-b"))
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[FOREST, FOREST, FOREST])
        .build();
    let a = s.find_in_hand_named(P0, "test-draw-a").unwrap();
    let s =
        resolve_top(&cast_from(&s, P0, a, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).hand.len(), 1, "one card");
    let b = s.find_in_hand_named(P0, "test-draw-b").unwrap();
    let s =
        resolve_top(&cast_from(&s, P0, b, vec![Target::Player(P0)], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2, "the controller isn't limited");
}

/// Rules 614.1a / 702.29a: a draw replacement for draws a cycling ability
/// of another nonland card causes; other draws aren't replaced, and the
/// cycled card is `Affected` for what happens instead.
#[test]
fn a_draw_caused_by_a_cycling_ability_can_be_replaced() {
    let tide = CardDefinition::enchantment(OracleId::new("test-tide"), "Test Tide", "{0}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::You,
                condition: Some(Condition::ResolvingCyclingAbilityOf(
                    ObjectFilter::in_zone(FilterZone::Any)
                        .not_type(CardType::Land)
                        .other(),
                )),
                already_drawn: 0,
            },
            instead: Instead::Effect(Box::new(Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Affected,
                    what: Quantity::ManaValue,
                },
            })),
        }));
    let cycler = CardDefinition::creature(
        OracleId::new("test-cycler"),
        "Test Cycler",
        "{4}",
        &["Beast"],
        4,
        4,
    )
    .with_ability(Ability::cycling("{0}"));
    let s = Scenario::new()
        .permanent(P0, tide)
        .card_in_hand(P0, cycler)
        .hand(P0, &[DIVINATION])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Test Cycler").unwrap();
    let index = ability_index(&s, card, "Cycling");
    let life = s.player(P0).life;
    let s = activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, life + 4, "the cycled card's mana value");
    assert_eq!(s.player(P0).hand.len(), 1, "nothing drawn");
    // A spell's draws aren't replaced.
    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Rules 614.1a / 115.1 / 611.2a: "{0}: The next time you would draw a card
/// this turn, this enchantment deals 2 damage to any target instead": the
/// target is chosen on activation and kept until the draw, the damage is the
/// enchantment's, and only one draw is replaced.
#[test]
fn a_replaced_draw_keeps_the_target_of_the_ability() {
    let war = CardDefinition::enchantment(OracleId::new("test-war"), "Test War", "{0}")
        .with_ability(Ability::activated(
            vec![],
            vec![TargetSpec::any_target()],
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::Draw {
                    who: Who::You,
                    condition: None,
                    already_drawn: 0,
                },
                instead: Instead::NextTimeOnly(Box::new(Instead::Effect(Box::new(
                    Effect::damage(2, 0),
                )))),
            })]),
        ));
    let study = CardDefinition::sorcery(OracleId::new("test-study"), "Study", "{0}")
        .spell(vec![], Effect::draw(2));
    let s = Scenario::new()
        .permanent(P0, war)
        .card_in_hand(P0, study)
        .library(P0, &[FOREST, FOREST])
        .build();
    let id = s.find_on_battlefield_named(P0, "Test War").unwrap();
    let to = vec![Target::Player(P1)];
    let s = resolve_top(&activate(&s, P0, id, 0, to, Payment::default()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-study"),
        vec![],
        Payment::default(),
    ));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(
        s.history.this_turn.iter().any(|e| matches!(
            e,
            GameEvent::DamageDealt { source, .. } if *source == id
        )),
        "the enchantment dealt it"
    );
}

/// Rule 121.1: "you draw cards from the bottom of your library rather than
/// the top": every card its controller draws, in the draw step and by an
/// effect, and drawn it is; what isn't drawing (milling, looking at the top)
/// uses the top, and the other player draws from theirs.
#[test]
fn a_player_may_draw_from_the_bottom_of_their_library() {
    let river = CardDefinition::creature(
        OracleId::new("test-river"),
        "Test River",
        "{1}{U}{R}",
        &["Human"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::DrawFromBottom))
    .with_ability(Ability::triggered(
        Trigger::draws(Who::You, None),
        vec![],
        Effect::gain_life(1),
    ));
    let both = CardDefinition::sorcery(OracleId::new("test-both"), "Both Draw", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(2),
            },
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            },
        ]),
    );
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .permanent(P0, river)
        .card_in_hand(P0, both)
        .library(P0, &[ISLAND, SWAMP, PLAINS, FOREST, MOUNTAIN])
        .library(P1, &[ISLAND, SWAMP, FOREST])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some(), "its draw step");
    let card = s.find_in_hand_named(P0, "Both Draw").unwrap();
    let s = resolve_stack(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some(), "milled the top");
    assert!(s.find_in_hand(P1, &ISLAND).is_some());
    assert!(s.find_in_hand(P1, &SWAMP).is_some());
    assert_eq!(s.player(P0).life, 23, "each was drawn");
}

/// Rules 504.1 / 614.11: "the first time you would draw a card each turn
/// except the first card you draw during each of your draw steps, you draw
/// four cards instead": the draw step's own draw neither is replaced nor
/// uses it up; the next one is, and only that one.
#[test]
fn a_draw_other_than_the_first_in_the_draw_step() {
    let smartest = CardDefinition::enchantment(OracleId::new("test-smart"), "Test Smart", "{0}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::You,
                condition: Some(Condition::All(vec![
                    Condition::Not(Box::new(Condition::All(vec![
                        Condition::YourTurn,
                        Condition::DuringStep(Step::Draw),
                        Condition::Not(Box::new(Condition::Happened {
                            event: EventFilter::drew(Who::You),
                            window: Window::ThisStep,
                        })),
                    ]))),
                    Condition::Not(Box::new(Condition::Happened {
                        event: EventFilter::drew(Who::You).without(EventPredicate::FirstInDrawStep),
                        window: Window::ThisTurn,
                    })),
                ])),
                already_drawn: 0,
            },
            instead: Instead::Effect(Box::new(Effect::draw(4))),
        }));
    let drawer = CardDefinition::artifact(OracleId::new("test-drawer"), "Test Drawer", "{0}")
        .with_ability(
            Ability::activated(vec![], vec![], Effect::draw(1)).with_text("{0}: Draw a card."),
        );
    let draw = |s: &GameState| {
        let drawer = s.find_on_battlefield_named(P0, "Test Drawer").unwrap();
        resolve_top(&activate(s, P0, drawer, 0, vec![], Payment::default()).unwrap())
    };
    let hand = |s: &GameState| s.player(P0).hand.len();
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .permanent(P0, smartest)
        .permanent(P0, drawer)
        .library(P0, &[PLAINS; 40])
        .library(P1, &[PLAINS; 5])
        .build();
    let step = advance_until(&s, |s| s.turn.step == Step::Draw && s.priority == Some(P0));
    assert_eq!(hand(&step), 1, "the first draw of the draw step");
    // The second one in the draw step, or the first one in the main phase.
    let main = advance_until(&step, |s| {
        s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    for s in [step, main] {
        let s = draw(&s);
        assert_eq!(hand(&s), 5, "four cards instead");
        let s = draw(&s);
        assert_eq!(hand(&s), 6, "only the first time each turn");
    }
    // Before the draw step, it uses the turn's one up; the draw step's draw
    // is still one card.
    let s = draw(&s);
    assert_eq!(hand(&s), 4);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    assert_eq!(hand(&s), 5);
    assert_eq!(hand(&draw(&s)), 6);
    // An opponent's turn, their draw step included, has its own first time.
    let s = advance_until(&s, |s| {
        s.turn.number == 4 && s.turn.step == Step::Draw && s.priority == Some(P0)
    });
    let before = hand(&s);
    let s = draw(&s);
    assert_eq!(hand(&s), before + 4, "it isn't their draw step's draw");
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(hand(&draw(&s)), before + 5);
}

/// A sorcery of player 0's with `effect`, resolved with Spirit of the
/// Labyrinth out if `spirit`, after player 0 has drawn a card this turn.
fn after_a_draw(spirit: bool, effect: Effect) -> GameState {
    let study = CardDefinition::sorcery(OracleId::new("study"), "Study", "{0}")
        .spell(vec![], Effect::draw(1));
    let offer =
        CardDefinition::sorcery(OracleId::new("offer"), "Offer", "{0}").spell(vec![], effect);
    let mine: &[OracleId] = if spirit {
        &[SPIRIT_OF_THE_LABYRINTH]
    } else {
        &[]
    };
    let mut s = Scenario::new()
        .battlefield(P0, mine)
        .card_in_hand(P0, study)
        .card_in_hand(P0, offer)
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    for card in ["study", "offer"] {
        s = resolve_top(&cast(
            &s,
            P0,
            &OracleId::new(card),
            vec![],
            Payment::default(),
        ));
    }
    s
}

/// Rules 121.3a / 118.12: "unless an opponent has you draw a card" can't be
/// chosen while you can't draw, so what it's unless happens.
#[test]
fn having_a_player_who_cant_draw_draw_isnt_a_cost_that_can_be_paid() {
    let unless = || Effect::PayOrElse {
        payer: PlayerRef::Specific(P1),
        cost: ResolutionCost::Perform {
            effect: Box::new(Effect::draw(1)),
            payable: None,
        },
        then: None,
        otherwise: Some(Box::new(Effect::gain_life(5))),
    };

    let s = after_a_draw(true, unless());
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (25, 1));

    let s = option(&after_a_draw(false, unless()), P1, 0);
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (20, 2));
}

/// Rules 121.3 / 608.2d: of "gain 5 life or draw a card", a player who can't
/// draw can choose only the life.
#[test]
fn a_player_who_cant_draw_cant_choose_a_draw_among_other_effects() {
    let either = || Effect::ChoiceOf(vec![Effect::draw(1), Effect::gain_life(5)]);

    let s = after_a_draw(true, either());
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (25, 1));

    let s = option(&after_a_draw(false, either()), P0, 0);
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (20, 2));
}
