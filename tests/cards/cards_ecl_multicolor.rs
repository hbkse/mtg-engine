//! Behaviour tests for the multicolored Lorwyn Eclipsed (ECL) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Vibrance evoked for {R/G}{R/G} with two Mountains: "if {R}{R} was spent
/// to cast it, this creature deals 3 damage to any target" (it still
/// deals it after the evoke sacrifice, from last known information), and
/// the {G}{G} ability doesn't trigger; it's sacrificed as it enters.
#[test]
fn vibrance_evoked_with_red_deals_three_and_is_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[VIBRANCE])
        .library(P0, &[FOREST; 3])
        .build();
    let payment = Payment {
        alternative: Some(AlternativeCost::Evoke),
        ..Payment::tap(&s.find_all_on_battlefield(P0, &MOUNTAIN))
    };
    let s = resolve_top(&cast(&s, P0, &VIBRANCE, vec![], payment));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    assert_eq!(
        s.stack.len(),
        2,
        "the {{R}}{{R}} ability and the evoke sacrifice"
    );
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &VIBRANCE).is_none());
    assert!(s.find_in_graveyard(P0, &VIBRANCE).is_some());
    assert_eq!(s.player(P1).life, 17);
}

/// Vibrance cast for its mana cost with {G}{G} among the mana: "search your
/// library for a land card, reveal it, put it into your hand, then
/// shuffle. You gain 2 life"; it stays.
#[test]
fn vibrance_with_green_finds_a_land_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[VIBRANCE])
        .library(P0, &[PLAINS, FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VIBRANCE,
        vec![],
        Payment::tap(&s.find_all_on_battlefield(P0, &FOREST)),
    ));
    assert_eq!(s.stack.len(), 1, "only the {{G}}{{G}} ability");
    let life = s.player(P0).life;
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        let plains = s
            .player(P0)
            .library
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.name == "Plains")
            .unwrap();
        choose(&s, P0, vec![plains])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert_eq!(s.player(P0).life, life + 2);
    assert!(s.find_on_battlefield(P0, &VIBRANCE).is_some());
}

/// Answers the targets of a trigger if it asks for them.
fn trigger_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    }
}

/// The tokens `player` controls.
fn tokens(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.is_token)
        .map(|o| o.id)
        .collect()
}

/// Casts a modal spell from P0's hand with these modes and targets, paying
/// from the pool, and resolves it.
fn cast_modes(
    s: &GameState,
    card: &OracleId,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> GameState {
    let card = s.find_in_hand(P0, card).unwrap();
    resolve_top(
        &apply(
            s,
            GameAction::cast(P0, card)
                .targets(targets)
                .payment(Payment::from_pool())
                .modes(modes)
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    )
}

/// Catharsis cast for its mana cost with white mana: two Kithkin tokens,
/// and the {R}{R} ability doesn't trigger.
#[test]
fn catharsis_with_white_makes_two_kithkin() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[CATHARSIS])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &CATHARSIS, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "only the {{W}}{{W}} ability");
    let s = resolve_top(&s);
    let tokens = tokens(&s, P0);
    assert_eq!(tokens.len(), 2);
    assert!(s.characteristics(tokens[0]).unwrap().has_subtype("Kithkin"));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(2));
    assert!(s.find_on_battlefield(P0, &CATHARSIS).is_some());
}

/// Catharsis evoked with {R}{R}: creatures you control get +1/+1 and gain
/// haste until end of turn; it's sacrificed.
#[test]
fn catharsis_evoked_with_red_pumps_and_hastes_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[CATHARSIS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let payment = Payment {
        alternative: Some(AlternativeCost::Evoke),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &CATHARSIS, vec![], payment));
    assert_eq!(s.stack.len(), 2, "the {{R}}{{R}} ability and the sacrifice");
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &CATHARSIS).is_some());
    assert!(tokens(&s, P0).is_empty());
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(3), Some(3)));
    assert!(s.has_keyword(mine, Keyword::Haste));
    assert_eq!(s.power(theirs), Some(2));
    assert!(!s.has_keyword(theirs, Keyword::Haste));
}

/// Deceit cast with blue mana: returns up to one other target nonland
/// permanent to its owner's hand.
#[test]
fn deceit_with_blue_bounces_a_nonland_permanent() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, FOREST])
        .hand(P0, &[DECEIT])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(&s, P0, &DECEIT, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 0, "the trigger waits for its target");
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(forest)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "nonland"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &DECEIT).is_some());
}

/// Deceit evoked with {B}{B}: the opponent reveals their hand and discards
/// the nonland card you choose; Deceit is sacrificed.
#[test]
fn deceit_evoked_with_black_makes_the_opponent_discard_your_choice() {
    let s = Scenario::new()
        .hand(P0, &[DECEIT])
        .hand(P1, &[FOREST, LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let payment = Payment {
        alternative: Some(AlternativeCost::Evoke),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &DECEIT, vec![], payment));
    let s = trigger_targets(&s, vec![Target::Player(P1)]);
    let s = advance_until(&s, |s| s.pending.is_some() || s.stack.is_empty());
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => {
            assert_eq!(*player, P0, "you choose");
            assert!(candidates.contains(&bolt));
            assert!(!candidates.contains(&forest), "a nonland card");
        }
        other => panic!("expected a choice, got {other:?}"),
    }
    let s = choose(&s, P0, vec![bolt]);
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(s.find_in_graveyard(P0, &DECEIT).is_some());
}

/// Abigale: "up to one other target creature loses all abilities. Put a
/// flying counter, a first strike counter, and a lifelink counter on that
/// creature."
#[test]
fn abigale_swaps_a_creatures_abilities_for_keyword_counters() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[ABIGALE_ELOQUENT_FIRST_YEAR])
        .mana(P0, ManaType::White, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ABIGALE_ELOQUENT_FIRST_YEAR,
        vec![],
        Payment::from_pool(),
    ));
    let abigale = s
        .find_on_battlefield(P0, &ABIGALE_ELOQUENT_FIRST_YEAR)
        .unwrap();
    for keyword in [Keyword::Flying, Keyword::FirstStrike, Keyword::Lifelink] {
        assert!(s.has_keyword(abigale, keyword));
    }
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(abigale)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another creature"
    );
    let declined = resolve_top(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(declined.has_keyword(angel, Keyword::Vigilance));
    assert!(!declined.has_keyword(angel, Keyword::Lifelink));

    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(
        !s.has_keyword(angel, Keyword::Vigilance),
        "lost its abilities"
    );
    for keyword in [Keyword::Flying, Keyword::FirstStrike, Keyword::Lifelink] {
        assert!(
            s.has_keyword(angel, keyword),
            "{keyword:?} from its counter"
        );
    }
}

/// Ashling's Command: copy an Elemental you control and have a player
/// create two Treasures.
#[test]
fn ashlings_command_copies_an_elemental_and_makes_treasures() {
    let s = Scenario::new()
        .battlefield(P0, &[VIBRANCE, BEAR_CUB])
        .hand(P0, &[ASHLINGS_COMMAND])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let vibrance = s.find_on_battlefield(P0, &VIBRANCE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand(P0, &ASHLINGS_COMMAND).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(bear), Target::Player(P0)])
                .modes(vec![0, 3])
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err(),
        "the Cub isn't an Elemental"
    );
    let s = cast_modes(
        &s,
        &ASHLINGS_COMMAND,
        vec![0, 3],
        vec![Target::Object(vibrance), Target::Player(P0)],
    );
    // The copy enters (its enter triggers need {R}{R} or {G}{G} spent).
    let s = advance_until(&s, |s| s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.find_all_on_battlefield(P0, &VIBRANCE).len(), 2);
    let treasures = tokens(&s, P0)
        .into_iter()
        .filter(|t| s.object(*t).unwrap().card.name == "Treasure Token")
        .count();
    assert_eq!(treasures, 2);
}

/// Ashling's Command: a player draws two cards, and 2 damage to each
/// creature target player controls.
#[test]
fn ashlings_command_draws_and_damages_a_players_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .hand(P0, &[ASHLINGS_COMMAND])
        .library(P1, &[FOREST; 3])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast_modes(
        &s,
        &ASHLINGS_COMMAND,
        vec![1, 2],
        vec![Target::Player(P1), Target::Player(P1)],
    );
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(s.object(angel).unwrap().damage, 2);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Boggart Cursecrafter: "Whenever another Goblin you control dies, this
/// creature deals 1 damage to each opponent."
#[test]
fn boggart_cursecrafter_pings_when_another_goblin_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BOGGART_CURSECRAFTER, ELDER_AUNTIE, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let crafter = s.find_on_battlefield(P0, &BOGGART_CURSECRAFTER).unwrap();
    assert!(s.has_keyword(crafter, Keyword::Deathtouch));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "the Cub isn't a Goblin");
    let auntie = s.find_on_battlefield(P0, &ELDER_AUNTIE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(auntie)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

/// Bre of Clan Stoutarm: "{1}{W}, {T}: Another target creature you control
/// gains flying and lifelink until end of turn."
#[test]
fn bre_grants_flying_and_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[BRE_OF_CLAN_STOUTARM, BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let bre = s.find_on_battlefield(P0, &BRE_OF_CLAN_STOUTARM).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, bre, "gains flying and lifelink");
    assert!(
        activate(
            &s,
            P0,
            bre,
            index,
            vec![Target::Object(bre)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bre,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert!(s.has_keyword(bear, Keyword::Lifelink));
    assert!(s.object(bre).unwrap().tapped);
}

/// Bre's end step: after gaining 1 life, exile until a nonland card; with
/// mana value 1 it may be cast free, with mana value 2 it goes to hand.
fn bre_end_step(library: &[OracleId], gain_life: bool) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[BRE_OF_CLAN_STOUTARM, VIRULENT_EMISSARY])
        .hand(P0, &[LLANOWAR_ELVES])
        .library(P0, library)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = if gain_life {
        let s = resolve_top(&cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool()));
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).life, 21);
        s
    } else {
        s
    };
    // The first priority in the end step: the trigger, if any, is on the stack.
    advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some())
}

#[test]
fn bre_casts_a_cheap_card_free_after_you_gained_life() {
    let s = bre_end_step(&[FOREST, SAVANNAH_LIONS, BEAR_CUB], true);
    assert_eq!(s.stack.len(), 1, "the end step trigger");
    let s = resolve_top(&s);
    exiled(&s, &FOREST);
    let lions = exiled(&s, &SAVANNAH_LIONS);
    let declined = option(&s, P0, 0);
    assert!(
        declined.find_in_hand(P0, &SAVANNAH_LIONS).is_some(),
        "otherwise, into your hand"
    );
    let s = cast_from(&s, P0, lions, vec![], free()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.player(P0).library.len(), 1, "the Cub stays");
}

#[test]
fn bre_puts_a_pricier_card_into_hand() {
    let s = bre_end_step(&[FOREST, BEAR_CUB], true);
    let s = resolve_top(&s);
    assert!(
        s.find_in_hand(P0, &BEAR_CUB).is_some(),
        "mana value 2 > 1 life"
    );
    assert!(s.stack.is_empty());
}

#[test]
fn bre_does_nothing_without_life_gained() {
    let s = bre_end_step(&[FOREST, BEAR_CUB], false);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Brigid's Command: copy a Kithkin you control and have a player create a
/// Kithkin token.
#[test]
fn brigids_command_copies_a_kithkin_and_makes_one() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLDMEADOW_NOMAD, BEAR_CUB])
        .hand(P0, &[BRIGIDS_COMMAND])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let nomad = s.find_on_battlefield(P0, &GOLDMEADOW_NOMAD).unwrap();
    let s = cast_modes(
        &s,
        &BRIGIDS_COMMAND,
        vec![0, 1],
        vec![Target::Object(nomad), Target::Player(P1)],
    );
    assert_eq!(s.find_all_on_battlefield(P0, &GOLDMEADOW_NOMAD).len(), 2);
    let theirs = tokens(&s, P1);
    assert_eq!(theirs.len(), 1);
    assert_eq!(s.object(theirs[0]).unwrap().card.name, "Kithkin Token");
}

/// Brigid's Command: +3/+3 to a creature you control, and a creature you
/// control fights one an opponent controls.
#[test]
fn brigids_command_pumps_and_fights() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[BRIGIDS_COMMAND])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &BRIGIDS_COMMAND).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![
                    Target::Object(bear),
                    Target::Object(angel),
                    Target::Object(lions)
                ])
                .modes(vec![2, 3])
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err(),
        "the fighter must be yours"
    );
    let s = cast_modes(
        &s,
        &BRIGIDS_COMMAND,
        vec![2, 3],
        vec![
            Target::Object(bear),
            Target::Object(bear),
            Target::Object(angel),
        ],
    );
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(), "5 damage");
    assert_eq!(s.object(bear).unwrap().damage, 4);
    assert_eq!(s.toughness(bear), Some(5));
}

/// Chaos Spewer: "you may pay {2}. If you don't, blight 2."
#[test]
fn chaos_spewer_blights_unless_you_pay() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[CHAOS_SPEWER])
            .mana(P0, ManaType::Black, 5)
            .build()
    };
    let enter = |s: &GameState| {
        let s = resolve_top(&cast(s, P0, &CHAOS_SPEWER, vec![], Payment::from_pool()));
        resolve_top(&s)
    };
    let s = pay(&enter(&position()), P0, Some(Payment::from_pool()));
    let spewer = s.find_on_battlefield(P0, &CHAOS_SPEWER).unwrap();
    assert_eq!(s.power(spewer), Some(5));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).mana_pool.total(), 0);

    let s = pay(&enter(&position()), P0, None);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(
        s.find_in_graveyard(P0, &BEAR_CUB).is_some(),
        "two -1/-1 counters"
    );
    let spewer = s.find_on_battlefield(P0, &CHAOS_SPEWER).unwrap();
    assert_eq!(s.power(spewer), Some(5));
}

/// Chitinous Graspling: changeling and reach.
#[test]
fn chitinous_graspling_is_every_type_with_reach() {
    let s = Scenario::new()
        .battlefield(P0, &[CHITINOUS_GRASPLING])
        .build();
    let graspling = s.find_on_battlefield(P0, &CHITINOUS_GRASPLING).unwrap();
    assert!(s.has_keyword(graspling, Keyword::Reach));
    let c = s.characteristics(graspling).unwrap();
    assert!(c.has_subtype("Elf") && c.has_subtype("Goblin"));
}

/// Answers a pending trigger-target choice with `targets`, if one is asked.
fn answer_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    }
}

/// The candidates of a pending `ChooseCards`.
fn offered_cards(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    }
}

/// Casts an Eclipsed creature from `mana` and resolves its enter trigger up
/// to the choice among the top four cards.
fn eclipsed(card: &OracleId, mana: ManaType, library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .mana(P0, mana, 3)
        .hand(P0, std::slice::from_ref(card))
        .library(P0, library)
        .build();
    let s = resolve_top(&cast(&s, P0, card, vec![], Payment::from_pool()));
    resolve_top(&s)
}

/// Eclipsed Boggart: "look at the top four cards of your library. You may
/// reveal a Goblin, Swamp, or Mountain card from among them and put it
/// into your hand. Put the rest on the bottom of your library in a random
/// order." Only the Swamp and the Goblin among the top four can be taken.
#[test]
fn eclipsed_boggart_takes_a_goblin_swamp_or_mountain_from_the_top_four() {
    let library = [LIGHTNING_BOLT, SWAMP, ECLIPSED_BOGGART, FOREST, BEAR_CUB];
    let s = eclipsed(&ECLIPSED_BOGGART, ManaType::Black, &library);
    let top: Vec<ObjectId> = s.player(P0).library[..4].to_vec();
    assert_eq!(offered_cards(&s), vec![top[1], top[2]]);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![top[0]]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a Lightning Bolt isn't a Goblin, Swamp, or Mountain"
    );
    let took = choose(&s, P0, vec![top[1]]);
    assert!(took.find_in_hand(P0, &SWAMP).is_some());
    let rest = &took.player(P0).library;
    assert_eq!(rest.len(), 4);
    assert_eq!(took.object(rest[0]).unwrap().card.name, "Bear Cub");
    let declined = choose(&s, P0, vec![]);
    assert!(declined.player(P0).hand.is_empty());
    assert_eq!(declined.player(P0).library.len(), 5);
    let top = declined.player(P0).library[0];
    assert_eq!(declined.object(top).unwrap().card.name, "Bear Cub");
}

/// The other Eclipsed creatures offer their own creature type and basic
/// land types from the top four.
#[test]
fn eclipsed_cycle_offers_its_type_and_two_basics() {
    let cases = [
        (
            ECLIPSED_ELF,
            ManaType::Green,
            [LLANOWAR_ELVES, SWAMP, ISLAND, FOREST],
            vec![0, 1, 3],
        ),
        (
            ECLIPSED_FLAMEKIN,
            ManaType::Red,
            [ECLIPSED_FLAMEKIN, FOREST, ISLAND, MOUNTAIN],
            vec![0, 2, 3],
        ),
        (
            ECLIPSED_KITHKIN,
            ManaType::White,
            [ECLIPSED_KITHKIN, FOREST, PLAINS, ISLAND],
            vec![0, 1, 2],
        ),
        (
            ECLIPSED_MERROW,
            ManaType::Blue,
            [ECLIPSED_MERROW, PLAINS, SWAMP, ISLAND],
            vec![0, 1, 3],
        ),
    ];
    for (card, mana, library, expected) in cases {
        let s = eclipsed(&card, mana, &library);
        let top = &s.player(P0).library;
        let expected: Vec<ObjectId> = expected.iter().map(|i| top[*i]).collect();
        assert_eq!(offered_cards(&s), expected, "{card}");
    }
}

/// Deepchannel Duelist: "Other Merfolk you control get +1/+1" and "At the
/// beginning of your end step, untap target Merfolk you control."
#[test]
fn deepchannel_duelist_pumps_merfolk_and_untaps_one_at_end_step() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[DEEPCHANNEL_DUELIST])
        .battlefield_tapped(P0, &[ECLIPSED_MERROW])
        .build();
    let duelist = s.find_on_battlefield(P0, &DEEPCHANNEL_DUELIST).unwrap();
    let merrow = s.find_on_battlefield(P0, &ECLIPSED_MERROW).unwrap();
    assert_eq!((s.power(merrow), s.toughness(merrow)), (Some(3), Some(4)));
    assert_eq!(s.power(duelist), Some(2));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = answer_targets(&s, vec![Target::Object(merrow)]);
    let s = resolve_top(&s);
    assert!(!s.object(merrow).unwrap().tapped);
}

/// Dream Harvest with two opponents: "Each opponent exiles cards from the
/// top of their library until they have exiled cards with total mana value
/// 5 or greater this way. Until end of turn, you may cast cards exiled this
/// way without paying their mana costs" — cards from both opponents.
#[test]
fn dream_harvest_exiles_from_each_opponent_and_casts_them_free() {
    const P2: PlayerId = PlayerId(2);
    let s = Scenario::new()
        .players(3)
        .mana(P0, ManaType::Blue, 7)
        .hand(P0, &[DREAM_HARVEST])
        .library(P1, &[BEAR_CUB, LIGHTNING_BOLT, SERRA_ANGEL, FOREST])
        .library(P2, &[SERRA_ANGEL, FOREST])
        .build();
    let s = resolve_top(&cast(&s, P0, &DREAM_HARVEST, vec![], Payment::from_pool()));
    assert_eq!(s.exile.len(), 4, "three from one, one from the other");
    assert_eq!(s.player(P1).library.len(), 1);
    assert_eq!(s.player(P2).library.len(), 1);
    let owned_by = |s: &GameState, p: PlayerId, card: &OracleId| {
        *s.exile
            .iter()
            .find(|id| {
                let o = s.object(**id).unwrap();
                o.owner == p && o.card.oracle_id.as_ref() == Some(card)
            })
            .unwrap()
    };
    let angel = owned_by(&s, P2, &SERRA_ANGEL);
    let s = resolve_top(&cast_from(&s, P0, angel, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    let cub = owned_by(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_from(&s, P0, cub, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Deepway Navigator: "When this creature enters, untap each other Merfolk
/// you control."
#[test]
fn deepway_navigator_untaps_the_other_merfolk_as_it_enters() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .battlefield_tapped(P0, &[ECLIPSED_MERROW, SAVANNAH_LIONS])
        .hand(P0, &[DEEPWAY_NAVIGATOR])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEEPWAY_NAVIGATOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let merrow = s.find_on_battlefield(P0, &ECLIPSED_MERROW).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(!s.object(merrow).unwrap().tapped);
    assert!(s.object(lions).unwrap().tapped, "not a Merfolk");
}

/// Deepway Navigator: "As long as you attacked with three or more Merfolk
/// this turn, Merfolk you control get +1/+0" — two attackers aren't enough.
#[test]
fn deepway_navigator_pumps_merfolk_after_three_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DEEPWAY_NAVIGATOR, ECLIPSED_MERROW, ECLIPSED_MERROW])
        .battlefield(P0, &[ECLIPSED_MERROW])
        .build();
    let merrows = s.find_all_on_battlefield(P0, &ECLIPSED_MERROW);
    let navigator = s.find_on_battlefield(P0, &DEEPWAY_NAVIGATOR).unwrap();
    assert_eq!(s.power(navigator), Some(2));
    let three = attack(&s, P0, &merrows, P1);
    assert_eq!(three.power(merrows[0]), Some(3));
    assert_eq!(three.power(navigator), Some(3), "it's a Merfolk too");
    let two = attack(&s, P0, &merrows[..2], P1);
    assert_eq!(two.power(merrows[0]), Some(2));
}

/// Doran, Besieged by Time: "Each creature spell you cast with toughness
/// greater than its power costs {1} less to cast": a 1/4 for three mana
/// costs two, a 4/2 doesn't.
#[test]
fn doran_reduces_creature_spells_with_more_toughness_than_power() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[DORAN_BESIEGED_BY_TIME])
        .hand(P0, &[ECLIPSED_FLAMEKIN, GANGLY_STOMPLING])
        .build();
    assert!(try_cast(&s, P0, &GANGLY_STOMPLING, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &ECLIPSED_FLAMEKIN,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &ECLIPSED_FLAMEKIN).is_some());
}

/// Doran: "Whenever a creature you control attacks or blocks, it gets
/// +X/+X until end of turn, where X is the difference between its power
/// and toughness": a 1/4 attacker becomes 4/7, a 4/2 attacker 6/4, and a
/// 1/4 blocker 4/7.
#[test]
fn doran_pumps_attackers_and_blockers_by_the_difference() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[DORAN_BESIEGED_BY_TIME, ECLIPSED_FLAMEKIN, GANGLY_STOMPLING],
        )
        .build();
    let flamekin = s.find_on_battlefield(P0, &ECLIPSED_FLAMEKIN).unwrap();
    let stompling = s.find_on_battlefield(P0, &GANGLY_STOMPLING).unwrap();
    let s = attack(&s, P0, &[flamekin, stompling], P1);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(
        (s.power(flamekin), s.toughness(flamekin)),
        (Some(4), Some(7))
    );
    assert_eq!(
        (s.power(stompling), s.toughness(stompling)),
        (Some(6), Some(4))
    );

    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DORAN_BESIEGED_BY_TIME, ECLIPSED_FLAMEKIN])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let flamekin = s.find_on_battlefield(P0, &ECLIPSED_FLAMEKIN).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[cub], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, flamekin, cub);
    assert_eq!(s.stack.len(), 1, "only the blocker triggers");
    let s = resolve_top(&s);
    assert_eq!(
        (s.power(flamekin), s.toughness(flamekin)),
        (Some(4), Some(7))
    );
}

/// Casts Emptiness with the lands given (for its mana cost, or evoked).
fn cast_emptiness(
    lands: &[OracleId],
    evoke: bool,
    targets: impl Fn(&GameState) -> Vec<Target>,
) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, lands)
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .hand(P0, &[EMPTINESS])
        .build();
    let mut lands = s.find_all_on_battlefield(P0, &PLAINS);
    lands.extend(s.find_all_on_battlefield(P0, &SWAMP));
    let payment = Payment {
        alternative: evoke.then_some(AlternativeCost::Evoke),
        ..Payment::tap(&lands)
    };
    let s = resolve_top(&cast(&s, P0, &EMPTINESS, vec![], payment));
    let s = answer_targets(&s, targets(&s));
    advance_until(&s, |s| s.stack.is_empty() && s.pending.is_none())
}

/// Emptiness with {W}{W} spent: "return target creature card with mana
/// value 3 or less from your graveyard to the battlefield"; the {B}{B}
/// ability doesn't trigger.
#[test]
fn emptiness_with_white_returns_a_small_creature() {
    let s = cast_emptiness(&[PLAINS; 6], false, |s| {
        vec![Target::Object(
            s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap(),
        )]
    });
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &EMPTINESS).is_some());
}

/// Emptiness evoked with {B}{B}: "put three -1/-1 counters on up to one
/// target creature", then it's sacrificed.
#[test]
fn emptiness_evoked_with_black_shrinks_a_creature() {
    let s = cast_emptiness(&[SWAMP; 2], true, |s| {
        vec![Target::Object(
            s.find_on_battlefield(P1, &BEAR_CUB).unwrap(),
        )]
    });
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    assert!(s.find_in_graveyard(P0, &EMPTINESS).is_some());
}

/// Emptiness evoked with one {W} and one {B}: neither ability triggers.
#[test]
fn emptiness_with_mixed_mana_triggers_neither() {
    let s = cast_emptiness(&[PLAINS, SWAMP], true, |_| vec![]);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P0, &EMPTINESS).is_some());
}

/// Figure of Fable: each step up works only from the one before — Scout
/// 2/3, Soldier 4/5, Avatar 7/8 with protection from each opponent.
#[test]
fn figure_of_fable_levels_up_through_scout_and_soldier() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 30)
        .battlefield(P0, &[FIGURE_OF_FABLE])
        .build();
    let fig = s.find_on_battlefield(P0, &FIGURE_OF_FABLE).unwrap();
    let scout = ability_index(&s, fig, "becomes a Kithkin Scout");
    let soldier = ability_index(&s, fig, "If this creature is a Scout");
    let avatar = ability_index(&s, fig, "If this creature is a Soldier");
    let run = |s: &GameState, i: usize| {
        resolve_top(&activate(s, P0, fig, i, vec![], Payment::from_pool()).unwrap())
    };
    let s = run(&run(&s, avatar), soldier);
    assert_eq!(
        (s.power(fig), s.toughness(fig)),
        (Some(1), Some(1)),
        "not a Scout yet"
    );
    let s = run(&s, scout);
    assert_eq!((s.power(fig), s.toughness(fig)), (Some(2), Some(3)));
    let s = run(&s, avatar);
    assert_eq!(s.power(fig), Some(2), "a Scout, not a Soldier");
    let s = run(&s, soldier);
    assert_eq!((s.power(fig), s.toughness(fig)), (Some(4), Some(5)));
    let c = s.characteristics(fig).unwrap();
    assert!(c.has_subtype("Soldier") && c.has_subtype("Kithkin") && !c.has_subtype("Scout"));
    let s = run(&s, avatar);
    assert_eq!((s.power(fig), s.toughness(fig)), (Some(7), Some(8)));
    assert!(s.characteristics(fig).unwrap().has_subtype("Avatar"));
    assert!(
        s.abilities_of(fig)
            .iter()
            .any(|a| matches!(a, Ability::ProtectionFrom(_)))
    );
}

/// Flaring Cinder: "When this creature enters and whenever you cast a
/// spell with mana value 4 or greater, you may discard a card. If you do,
/// draw a card."
#[test]
fn flaring_cinder_loots_on_entering_and_on_big_spells() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .hand(P0, &[FLARING_CINDER, FOREST])
        .library(P0, &[PLAINS, ISLAND])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &FLARING_CINDER,
        vec![],
        Payment::from_pool(),
    )));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &PLAINS).is_some());

    let s = Scenario::new()
        .mana(P0, ManaType::White, 6)
        .battlefield(P0, &[FLARING_CINDER])
        .hand(P0, &[EMPTINESS, ECLIPSED_MERROW, FOREST])
        .library(P0, &[PLAINS])
        .build();
    let small = cast(&s, P0, &ECLIPSED_MERROW, vec![], Payment::from_pool());
    assert_eq!(small.stack.len(), 1, "mana value 3: no trigger");
    let big = cast(&s, P0, &EMPTINESS, vec![], Payment::from_pool());
    assert_eq!(big.stack.len(), 2);
    let big = resolve_top(&big);
    let declined = choose(&big, P0, vec![]);
    assert!(declined.find_in_hand(P0, &FOREST).is_some());
    assert!(declined.find_in_hand(P0, &PLAINS).is_none());
}

/// Glister Bairn: "Vivid — At the beginning of combat on your turn, another
/// target creature you control gets +X/+X until end of turn, where X is the
/// number of colors among permanents you control" (green and blue Bairn,
/// white Lions: 3).
#[test]
fn glister_bairn_pumps_another_creature_by_the_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[GLISTER_BAIRN, SAVANNAH_LIONS, FOREST])
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = resolve_top(&answer_targets(&s, vec![Target::Object(lions)]));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(5), Some(4)));
}

/// Hovel Hurler: "This creature enters with two -1/-1 counters on it" and
/// "{R/W}{R/W}, Remove a counter from this creature: Another target
/// creature you control gets +1/+0 and gains flying until end of turn.
/// Activate only as a sorcery."
#[test]
fn hovel_hurler_spends_its_counters_to_fling_a_flyer() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 7)
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[HOVEL_HURLER])
        .build();
    let s = resolve_top(&cast(&s, P0, &HOVEL_HURLER, vec![], Payment::from_pool()));
    let hurler = s.find_on_battlefield(P0, &HOVEL_HURLER).unwrap();
    assert_eq!((s.power(hurler), s.toughness(hurler)), (Some(4), Some(5)));
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let index = ability_index(&s, hurler, "Remove a counter");
    let payment = Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            hurler,
            CounterKind::MinusOneMinusOne,
            1,
        )])],
        ..Payment::from_pool()
    };
    assert!(
        activate(
            &s,
            P0,
            hurler,
            index,
            vec![Target::Object(hurler)],
            payment.clone()
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(
        &activate(&s, P0, hurler, index, vec![Target::Object(lions)], payment).unwrap(),
    );
    assert_eq!((s.power(hurler), s.toughness(hurler)), (Some(5), Some(6)));
    assert_eq!(s.power(lions), Some(3));
    assert!(s.has_keyword(lions, Keyword::Flying));
}

/// Casts Grub's Command with the modes and targets given.
fn grubs_command(s: &GameState, modes: Vec<usize>, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand(P0, &GRUBS_COMMAND).unwrap();
    let s = apply(
        s,
        GameAction::cast(P0, card)
            .modes(modes)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    resolve_top(&s)
}

fn command_position() -> Scenario {
    Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 2)
        .hand(P0, &[GRUBS_COMMAND])
}

/// Grub's Command, modes one and two: "Create a token that's a copy of
/// target Goblin you control" and "Creatures target player controls get
/// +1/+1 and gain haste until end of turn" (the new token too).
#[test]
fn grubs_command_copies_a_goblin_and_pumps_a_team() {
    let s = command_position()
        .battlefield(P0, &[ECLIPSED_BOGGART])
        .library(P0, &[FOREST; 4])
        .build();
    let boggart = s.find_on_battlefield(P0, &ECLIPSED_BOGGART).unwrap();
    let s = grubs_command(
        &s,
        vec![0, 1],
        vec![Target::Object(boggart), Target::Player(P0)],
    );
    let boggarts = s.find_all_on_battlefield(P0, &ECLIPSED_BOGGART);
    assert_eq!(boggarts.len(), 2);
    for b in boggarts {
        assert_eq!(s.power(b), Some(3));
        assert!(s.has_keyword(b, Keyword::Haste));
    }
    assert_eq!(s.stack.len(), 1, "the token's enter trigger");
}

/// Grub's Command, modes three and four: "Destroy target artifact or
/// creature" and "Target player mills five cards, then puts each Goblin
/// card milled this way into their hand".
#[test]
fn grubs_command_destroys_and_mills_for_goblins() {
    let s = command_position()
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[ECLIPSED_BOGGART])
        .library(
            P0,
            &[FOREST, ECLIPSED_BOGGART, PLAINS, BEAR_CUB, ISLAND, SWAMP],
        )
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = grubs_command(
        &s,
        vec![2, 3],
        vec![Target::Object(cub), Target::Player(P0)],
    );
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).hand.len(), 1, "only the milled Goblin");
    assert!(s.find_in_hand(P0, &ECLIPSED_BOGGART).is_some());
    assert!(
        s.find_in_graveyard(P0, &ECLIPSED_BOGGART).is_some(),
        "the Goblin already there stays"
    );
    assert_eq!(s.player(P0).library.len(), 1);
}

/// High Perfect Morcant: "Whenever High Perfect Morcant or another Elf you
/// control enters, each opponent blights 1" — not for a non-Elf.
#[test]
fn high_perfect_morcant_makes_opponents_blight_as_elves_enter() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 5)
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[HIGH_PERFECT_MORCANT, LLANOWAR_ELVES, BEAR_CUB])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let minus = |s: &GameState| {
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne)
    };
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &HIGH_PERFECT_MORCANT,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(minus(&s), 1);
    let s = resolve_top(&cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(minus(&s), 2);
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "a Bear isn't an Elf");
}

/// High Perfect Morcant: "Tap three untapped Elves you control:
/// Proliferate. Activate only as a sorcery."
#[test]
fn high_perfect_morcant_taps_three_elves_to_proliferate() {
    let s = Scenario::new()
        .battlefield(P0, &[HIGH_PERFECT_MORCANT, LLANOWAR_ELVES, LLANOWAR_ELVES])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::MinusOneMinusOne, 1)
        .build();
    let morcant = s.find_on_battlefield(P0, &HIGH_PERFECT_MORCANT).unwrap();
    let elves = s.find_all_on_battlefield(P0, &LLANOWAR_ELVES);
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, morcant, "Proliferate");
    let tapping = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::default()
    };
    assert!(
        activate(
            &s,
            P0,
            morcant,
            index,
            vec![],
            tapping(vec![morcant, elves[0], lions])
        )
        .is_err(),
        "a Cat isn't an Elf"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            morcant,
            index,
            vec![],
            tapping(vec![morcant, elves[0], elves[1]]),
        )
        .unwrap(),
    );
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        2
    );
}

/// Kirol, Attentive First-Year: "Tap two untapped creatures you control:
/// Copy target triggered ability you control. ... Activate only once each
/// turn." Noggle Robber's Treasure trigger, copied: two Treasures.
#[test]
fn kirol_copies_a_triggered_ability_once_each_turn() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .battlefield(P0, &[KIROL_ATTENTIVE_FIRST_YEAR, SAVANNAH_LIONS, BEAR_CUB])
        .hand(P0, &[NOGGLE_ROBBER])
        .build();
    let kirol = s
        .find_on_battlefield(P0, &KIROL_ATTENTIVE_FIRST_YEAR)
        .unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &NOGGLE_ROBBER, vec![], Payment::from_pool()));
    let trigger = s.stack.last().unwrap().ability_id.expect("an ability");
    let index = ability_index(&s, kirol, "Copy target triggered ability");
    let tapping = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::default()
    };
    let s = activate(
        &s,
        P0,
        kirol,
        index,
        vec![Target::Object(trigger)],
        tapping(vec![kirol, lions]),
    )
    .unwrap();
    assert!(
        activate(
            &s,
            P0,
            kirol,
            index,
            vec![Target::Object(trigger)],
            tapping(vec![
                cub,
                s.find_on_battlefield(P0, &NOGGLE_ROBBER).unwrap()
            ]),
        )
        .is_err(),
        "only once each turn"
    );
    let s = advance_until(&s, |s| s.stack.is_empty());
    let treasures = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Treasure Token")
        .count();
    assert_eq!(treasures, 2);
}

/// Lluwen, Imperfect Naturalist: "When Lluwen enters, mill four cards, then
/// you may put a creature or land card from among the milled cards on top
/// of your library."
#[test]
fn lluwen_mills_four_and_may_put_a_creature_or_land_back_on_top() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 2)
        .graveyard(P0, &[SERRA_ANGEL])
        .hand(P0, &[LLUWEN_IMPERFECT_NATURALIST])
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, FOREST, PLAINS, ISLAND])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &LLUWEN_IMPERFECT_NATURALIST,
        vec![],
        Payment::from_pool(),
    )));
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let plains = s.find_in_graveyard(P0, &PLAINS).unwrap();
    assert_eq!(offered_cards(&s), vec![cub, forest, plains]);
    let back = choose(&s, P0, vec![cub]);
    let top = back.player(P0).library[0];
    assert_eq!(back.object(top).unwrap().card.name, "Bear Cub");
    assert_eq!(back.player(P0).graveyard.len(), 4);
    let none = choose(&s, P0, vec![]);
    let top = none.player(P0).library[0];
    assert_eq!(none.object(top).unwrap().card.name, "Island");
}

/// Lluwen: "{2}{B/G}{B/G}{B/G}, {T}, Discard a land card: Create a 1/1
/// black and green Worm creature token for each land card in your
/// graveyard" (the discarded land counts).
#[test]
fn lluwen_discards_a_land_for_a_worm_per_land_in_the_graveyard() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 5)
        .battlefield(P0, &[LLUWEN_IMPERFECT_NATURALIST])
        .graveyard(P0, &[PLAINS, LIGHTNING_BOLT])
        .hand(P0, &[FOREST, BEAR_CUB])
        .build();
    let lluwen = s
        .find_on_battlefield(P0, &LLUWEN_IMPERFECT_NATURALIST)
        .unwrap();
    let index = ability_index(&s, lluwen, "Discard a land card");
    let discarding = |card: ObjectId| Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    };
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(activate(&s, P0, lluwen, index, vec![], discarding(cub)).is_err());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = resolve_top(&activate(&s, P0, lluwen, index, vec![], discarding(forest)).unwrap());
    let worms = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Worm Token")
        .count();
    assert_eq!(worms, 2);
}

/// Maralen, Fae Ascendant: "Whenever Maralen or another Elf or Faerie you
/// control enters, exile the top two cards of target opponent's library"
/// and, once each turn, a spell with mana value up to the number of Elves
/// and Faeries you control from among those cards is free.
#[test]
fn maralen_exiles_and_casts_one_cheap_card_each_turn() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .battlefield(P0, &[MARALEN_FAE_ASCENDANT])
        .hand(P0, &[LLANOWAR_ELVES, LLANOWAR_ELVES])
        .library(
            P1,
            &[SERRA_ANGEL, LIGHTNING_BOLT, LIGHTNING_BOLT, FOREST, FOREST],
        )
        .build();
    let s = resolve_top(&cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool()));
    let s = resolve_top(&answer_targets(&s, vec![Target::Player(P1)]));
    assert_eq!(s.exile.len(), 2);
    let angel = exiled(&s, &SERRA_ANGEL);
    assert!(
        cast_from(&s, P0, angel, vec![], free()).is_err(),
        "mana value 5, two Elves and Faeries"
    );
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = resolve_top(&cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(s.player(P1).life, 17);
    let s = resolve_top(&cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool()));
    let s = resolve_top(&answer_targets(&s, vec![Target::Player(P1)]));
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert!(
        cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).is_err(),
        "only once each turn"
    );
}

/// Feisty Spikeling, Gangly Stompling, Mischievous Sneakling and Prideful
/// Feastling are changelings (every creature type) with their keywords;
/// Feisty Spikeling has first strike only during its controller's turn.
#[test]
fn ecl_changeling_hybrids_have_every_type_and_their_keywords() {
    let cards = [
        FEISTY_SPIKELING,
        GANGLY_STOMPLING,
        MISCHIEVOUS_SNEAKLING,
        PRIDEFUL_FEASTLING,
    ];
    let mine = Scenario::new().battlefield(P0, &cards).build();
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &cards)
        .build();
    let id = |s: &GameState, c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    for card in &cards {
        let c = mine.characteristics(id(&mine, card)).unwrap();
        assert!(
            c.has_subtype("Goblin") && c.has_subtype("Merfolk"),
            "{card}"
        );
    }
    assert!(mine.has_keyword(id(&mine, &FEISTY_SPIKELING), Keyword::FirstStrike));
    assert!(!theirs.has_keyword(id(&theirs, &FEISTY_SPIKELING), Keyword::FirstStrike));
    assert!(mine.has_keyword(id(&mine, &GANGLY_STOMPLING), Keyword::Trample));
    assert!(mine.has_keyword(id(&mine, &MISCHIEVOUS_SNEAKLING), Keyword::Flash));
    assert!(mine.has_keyword(id(&mine, &PRIDEFUL_FEASTLING), Keyword::Lifelink));
}

/// Mischievous Sneakling has flash: it can be cast on the opponent's turn.
#[test]
fn mischievous_sneakling_can_be_cast_at_instant_speed() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P0, ManaType::Blue, 2)
        .hand(P0, &[MISCHIEVOUS_SNEAKLING])
        .build();
    let s = act_pass(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MISCHIEVOUS_SNEAKLING,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &MISCHIEVOUS_SNEAKLING).is_some());
}

fn act_pass(s: &GameState) -> GameState {
    apply(s, GameAction::pass(s.priority.unwrap()), &ApplyFlags::NONE).unwrap()
}

/// Merrow Skyswimmer: convoke (five white creatures pay for it); "When
/// this creature enters, create a 1/1 white and blue Merfolk creature
/// token."
#[test]
fn merrow_skyswimmer_convokes_and_makes_a_merfolk() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS; 5])
        .hand(P0, &[MERROW_SKYSWIMMER])
        .build();
    let payment = Payment {
        additional: vec![AdditionalCost::Convoke(
            s.find_all_on_battlefield(P0, &SAVANNAH_LIONS),
        )],
        ..Payment::default()
    };
    let s = resolve_top(&cast(&s, P0, &MERROW_SKYSWIMMER, vec![], payment));
    let sky = s.find_on_battlefield(P0, &MERROW_SKYSWIMMER).unwrap();
    assert!(s.has_keyword(sky, Keyword::Flying) && s.has_keyword(sky, Keyword::Vigilance));
    let s = resolve_top(&s);
    let merfolk = s.find_on_battlefield_named(P0, "Merfolk Token").unwrap();
    assert_eq!((s.power(merfolk), s.toughness(merfolk)), (Some(1), Some(1)));
}

/// Morcant's Loyalist: "Other Elves you control get +1/+1. When this
/// creature dies, return another target Elf card from your graveyard to
/// your hand" — never itself.
#[test]
fn morcants_loyalist_pumps_elves_and_returns_another_elf_when_it_dies() {
    let bolt_it = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[MORCANTS_LOYALIST, LLANOWAR_ELVES, MOUNTAIN])
            .graveyard(P0, graveyard)
            .hand(P0, &[LIGHTNING_BOLT])
            .build();
        let loyalist = s.find_on_battlefield(P0, &MORCANTS_LOYALIST).unwrap();
        let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
        assert_eq!(s.power(elves), Some(2));
        assert_eq!(s.power(loyalist), Some(3));
        let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
        resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(loyalist)],
            Payment::tap(&[mountain]),
        ))
    };
    let s = bolt_it(&[ECLIPSED_ELF]);
    let elf = s.find_in_graveyard(P0, &ECLIPSED_ELF).unwrap();
    let s = resolve_top(&answer_targets(&s, vec![Target::Object(elf)]));
    assert!(s.find_in_hand(P0, &ECLIPSED_ELF).is_some());
    assert!(s.find_in_graveyard(P0, &MORCANTS_LOYALIST).is_some());
    let alone = bolt_it(&[]);
    assert!(
        alone.stack.is_empty() && alone.pending.is_none(),
        "it can't return itself: no legal target, the trigger is removed"
    );
    assert!(alone.find_in_graveyard(P0, &MORCANTS_LOYALIST).is_some());
}

/// Noggle Robber: "When this creature enters or dies, create a Treasure
/// token."
#[test]
fn noggle_robber_makes_a_treasure_on_entering_and_dying() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[NOGGLE_ROBBER, LIGHTNING_BOLT])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &NOGGLE_ROBBER,
        vec![],
        Payment::from_pool(),
    )));
    let treasures = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Treasure Token")
            .count()
    };
    assert_eq!(treasures(&s), 1);
    let robber = s.find_on_battlefield(P0, &NOGGLE_ROBBER).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(robber)],
        Payment::tap(&[mountain]),
    ));
    let s = resolve_top(&s);
    assert_eq!(treasures(&s), 2);
}

/// Raiding Schemes: "Each noncreature spell you cast has conspire": a
/// Lightning Bolt cast by tapping two red creatures is copied; a creature
/// spell can't conspire.
#[test]
fn raiding_schemes_gives_noncreature_spells_conspire() {
    let goblin = |name: &str| {
        CardDefinition::creature(
            OracleId::new(format!("test-{name}")),
            name,
            "{R}",
            &["Goblin"],
            1,
            1,
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[RAIDING_SCHEMES, MOUNTAIN, MOUNTAIN])
        .permanent(P0, goblin("Goblin One"))
        .permanent(P0, goblin("Goblin Two"))
        .hand(P0, &[LIGHTNING_BOLT])
        .card_in_hand(P0, goblin("Goblin Three"))
        .build();
    let one = s.find_on_battlefield_named(P0, "Goblin One").unwrap();
    let two = s.find_on_battlefield_named(P0, "Goblin Two").unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let conspiring = |m: ObjectId| Payment {
        additional: vec![AdditionalCost::Conspire(vec![one, two])],
        ..Payment::tap(&[m])
    };
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        conspiring(mountains[0]),
    );
    assert_eq!(bolt.stack.len(), 2, "the conspire trigger");
    let mut b = bolt;
    while !b.stack.is_empty() || b.pending.is_some() {
        b = match &b.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&b, P0, vec![Target::Player(P1)]),
            _ => resolve_top(&b),
        };
    }
    assert_eq!(b.player(P1).life, 14, "two Lightning Bolts");
    let creature = s.find_in_hand_named(P0, "Goblin Three").unwrap();
    assert!(cast_from(&s, P0, creature, vec![], conspiring(mountains[1])).is_err());
}

/// Sanar, Innovative First-Year: "Vivid — At the beginning of your first
/// main phase, reveal cards from the top of your library until you reveal X
/// nonland cards, where X is the number of colors among permanents you
/// control. For each of those colors, you may exile a card of that color
/// from among the revealed cards. Then shuffle. You may cast the exiled
/// cards this turn."
#[test]
fn sanar_exiles_a_revealed_card_of_each_color_to_cast_this_turn() {
    let in_library = |s: &GameState, card: &OracleId| {
        s.player(P0)
            .library
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
    };
    // Sanar is blue and red: X is 2 (the Mountain is colorless).
    let mut g = Game::from(
        Scenario::new()
            .step(Step::Draw)
            .battlefield(P0, &[SANAR_INNOVATIVE_FIRST_YEAR, MOUNTAIN])
            .library(
                P0,
                &[FOREST, LIGHTNING_BOLT, MOUNTAIN, SERRA_ANGEL, BEAR_CUB],
            ),
    );
    g.pass();
    g.pass();
    assert_eq!(g.s.turn.step, Step::PrecombatMain);
    g.resolve_top();
    let s = g.s.clone();
    let bolt = in_library(&s, &LIGHTNING_BOLT).unwrap();
    let angel = in_library(&s, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "you control no white permanent"
    );
    let s = choose(&s, P0, vec![bolt]);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert!(in_library(&s, &SERRA_ANGEL).is_some(), "shuffled back");
    assert_eq!(s.player(P0).library.len(), 4);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            bolt,
            vec![Target::Player(P1)],
            Payment::tap(&[mountain]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

/// A vanilla test creature card.
fn test_creature(name: &str, cost: &str, subtypes: &[&str]) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        cost,
        subtypes,
        1,
        1,
    )
}

/// Wistfulness cast for its mana cost with {G}{G}: "exile target artifact
/// or enchantment an opponent controls"; the {U}{U} ability doesn't
/// trigger; it stays.
#[test]
fn wistfulness_with_green_exiles_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 5])
        .battlefield(P1, &[SPRINGLEAF_DRUM])
        .hand(P0, &[WISTFULNESS])
        .build();
    let drum = s.find_on_battlefield(P1, &SPRINGLEAF_DRUM).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(&s, P0, &WISTFULNESS, vec![], Payment::tap(&forests)));
    let s = choose_targets(&s, P0, vec![Target::Object(drum)]);
    assert_eq!(s.stack.len(), 1, "only the {{G}}{{G}} ability");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SPRINGLEAF_DRUM).is_none());
    assert_eq!(s.exile.len(), 1);
    assert!(s.find_on_battlefield(P0, &WISTFULNESS).is_some());
}

/// Wistfulness evoked for {G/U}{G/U} with two Islands: "draw two cards,
/// then discard a card"; the {G}{G} ability doesn't trigger; it's
/// sacrificed.
#[test]
fn wistfulness_evoked_with_blue_draws_two_and_discards_one() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P0, &[WISTFULNESS])
        .library(P0, &[PLAINS, FOREST, PLAINS])
        .build();
    let payment = Payment {
        alternative: Some(AlternativeCost::Evoke),
        ..Payment::tap(&s.find_all_on_battlefield(P0, &ISLAND))
    };
    let s = resolve_top(&cast(&s, P0, &WISTFULNESS, vec![], payment));
    assert_eq!(
        s.stack.len(),
        2,
        "the {{U}}{{U}} ability and the evoke sacrifice"
    );
    let s = advance_until(&s, |s| s.pending.is_some() || s.stack.is_empty());
    let hand = s.player(P0).hand.clone();
    assert_eq!(hand.len(), 2);
    let s = choose(&s, P0, vec![hand[0]]);
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &WISTFULNESS).is_some());
}

/// Reaping Willow: "Lifelink"; "This creature enters with two -1/-1
/// counters on it."
#[test]
fn reaping_willow_enters_with_two_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 4])
        .hand(P0, &[REAPING_WILLOW])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &REAPING_WILLOW,
        vec![],
        Payment::tap(&plains),
    ));
    let willow = s.find_on_battlefield(P0, &REAPING_WILLOW).unwrap();
    assert_eq!((s.power(willow), s.toughness(willow)), (Some(1), Some(4)));
    assert!(s.has_keyword(willow, Keyword::Lifelink));
}

/// Reaping Willow: "{1}{W/B}, Remove two counters from this creature:
/// Return target creature card with mana value 3 or less from your
/// graveyard to the battlefield. Activate only as a sorcery."
#[test]
fn reaping_willow_returns_a_small_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[REAPING_WILLOW, SWAMP, SWAMP])
        .counters(P0, &REAPING_WILLOW, CounterKind::MinusOneMinusOne, 2)
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let willow = s.find_on_battlefield(P0, &REAPING_WILLOW).unwrap();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, willow, "Remove two counters");
    let payment = || Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            willow,
            CounterKind::MinusOneMinusOne,
            2,
        )])],
        ..Payment::tap(&swamps)
    };
    assert!(
        activate(
            &s,
            P0,
            willow,
            index,
            vec![Target::Object(angel)],
            payment()
        )
        .is_err(),
        "mana value 5"
    );
    let s = resolve_top(
        &activate(&s, P0, willow, index, vec![Target::Object(bear)], payment()).unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!((s.power(willow), s.toughness(willow)), (Some(3), Some(6)));
    // Without counters it can't be activated again.
    assert!(
        activate(
            &s,
            P0,
            willow,
            index,
            vec![Target::Object(angel)],
            payment()
        )
        .is_err()
    );
}

/// Shadow Urchin: "Whenever this creature attacks, blight 1." With no other
/// creature, the counter goes on the Urchin itself.
#[test]
fn shadow_urchin_blights_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SHADOW_URCHIN])
        .build();
    let urchin = s.find_on_battlefield(P0, &SHADOW_URCHIN).unwrap();
    let s = resolve_top(&attack(&s, P0, &[urchin], P1));
    assert_eq!(
        s.object(urchin)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    assert_eq!((s.power(urchin), s.toughness(urchin)), (Some(2), Some(3)));
}

/// Shadow Urchin: "Whenever a creature you control with one or more
/// counters on it dies, exile that many cards from the top of your library.
/// Until your next end step, you may play those cards." A creature without
/// counters doesn't trigger it.
#[test]
fn shadow_urchin_exiles_a_card_per_counter_on_a_dead_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SHADOW_URCHIN, BEAR_CUB, MOUNTAIN])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &BEAR_CUB, CounterKind::Named("stun".into()), 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST, OPT, PLAINS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::tap(&[mountain]),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.stack.len(), 1, "the Urchin's trigger");
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 2, "two counters: two cards");
    assert_eq!(s.player(P0).library.len(), 1);
    let forest = exiled(&s, &FOREST);
    let s = apply(
        &s,
        GameAction::play_land(P0, forest).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());

    // A creature with no counters.
    let s = Scenario::new()
        .battlefield(P0, &[SHADOW_URCHIN, BEAR_CUB, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::tap(&[mountain]),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.stack.is_empty());
}

/// Stoic Grove-Guide: "{1}{B/G}, Exile this card from your graveyard:
/// Create a 2/2 black and green Elf creature token. Activate only as a
/// sorcery."
#[test]
fn stoic_grove_guide_makes_an_elf_from_the_graveyard() {
    let scenario = || {
        Scenario::new()
            .battlefield(P0, &[FOREST, FOREST])
            .graveyard(P0, &[STOIC_GROVE_GUIDE])
    };
    let s = scenario().build();
    let guide = s.find_in_graveyard(P0, &STOIC_GROVE_GUIDE).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let index = ability_index(&s, guide, "Exile this card");
    let s = resolve_top(&activate(&s, P0, guide, index, vec![], Payment::tap(&forests)).unwrap());
    assert!(exiled(&s, &STOIC_GROVE_GUIDE) != guide);
    let elf = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Elf Token")
        .map(|o| o.id)
        .expect("an Elf token");
    assert_eq!((s.power(elf), s.toughness(elf)), (Some(2), Some(2)));
    // Not on an opponent's turn.
    let s = scenario().active_player(P1).build();
    let guide = s.find_in_graveyard(P0, &STOIC_GROVE_GUIDE).unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert!(activate(&s, P0, guide, index, vec![], Payment::tap(&forests)).is_err());
}

/// Sygg's Command, modes one and three: "Create a token that's a copy of
/// target Merfolk you control"; "Target player draws a card."
#[test]
fn syggs_command_copies_a_merfolk_and_draws() {
    let s = Scenario::new()
        .permanent(P0, test_creature("Test Merfolk", "{U}", &["Merfolk"]))
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[SYGGS_COMMAND])
        .library(P1, &[PLAINS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let merfolk = s.find_on_battlefield_named(P0, "Test Merfolk").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand(P0, &SYGGS_COMMAND).unwrap();
    let cast_with = |modes: Vec<usize>, targets: Vec<Target>| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets)
                .modes(modes)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        cast_with(vec![0, 2], vec![Target::Object(bear), Target::Player(P1)]).is_err(),
        "not a Merfolk"
    );
    let s = resolve_top(
        &cast_with(
            vec![0, 2],
            vec![Target::Object(merfolk), Target::Player(P1)],
        )
        .unwrap(),
    );
    let copies = s
        .permanents()
        .filter(|o| o.card.is_token && o.card.name == "Test Merfolk")
        .count();
    assert_eq!(copies, 1);
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Sygg's Command, modes two and four: "Creatures target player controls
/// gain lifelink until end of turn"; "Tap target creature. Put a stun
/// counter on it."
#[test]
fn syggs_command_grants_lifelink_and_stuns() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SYGGS_COMMAND])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &SYGGS_COMMAND).unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Player(P0), Target::Object(angel)])
                .modes(vec![1, 3])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Lifelink));
    assert!(!s.has_keyword(angel, Keyword::Lifelink));
    let angel_now = s.object(angel).unwrap();
    assert!(angel_now.tapped);
    assert_eq!(angel_now.counter(&CounterKind::Named("stun".into())), 1);
}

/// Trystan's Command, modes one and two: "Create a token that's a copy of
/// target Elf you control"; "Return one or two target permanent cards from
/// your graveyard to your hand."
#[test]
fn trystans_command_copies_an_elf_and_returns_permanent_cards() {
    let s = Scenario::new()
        .permanent(P0, test_creature("Test Elf", "{G}", &["Elf"]))
        .graveyard(P0, &[BEAR_CUB, FOREST, LIGHTNING_BOLT])
        .hand(P0, &[TRYSTANS_COMMAND])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let elf = s.find_on_battlefield_named(P0, "Test Elf").unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let card = s.find_in_hand(P0, &TRYSTANS_COMMAND).unwrap();
    let cast_with = |targets: Vec<Target>| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets)
                .modes(vec![0, 1])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        cast_with(vec![Target::Object(elf), Target::Object(bolt)]).is_err(),
        "an instant isn't a permanent card"
    );
    let s = resolve_top(
        &cast_with(vec![
            Target::Object(elf),
            Target::Object(bear),
            Target::Object(forest),
        ])
        .unwrap(),
    );
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.is_token && o.card.name == "Test Elf")
            .count(),
        1
    );
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Trystan's Command, modes three and four: "Destroy target creature or
/// enchantment"; "Creatures target player controls get +3/+3 until end of
/// turn. Untap them."
#[test]
fn trystans_command_destroys_and_pumps_and_untaps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BEAR_CUB])
        .battlefield(P1, &[RAIDING_SCHEMES, SERRA_ANGEL])
        .hand(P0, &[TRYSTANS_COMMAND])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let schemes = s.find_on_battlefield(P1, &RAIDING_SCHEMES).unwrap();
    let card = s.find_in_hand(P0, &TRYSTANS_COMMAND).unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(schemes), Target::Player(P0)])
                .modes(vec![2, 3])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &RAIDING_SCHEMES).is_none());
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(5)));
    assert!(!s.object(bear).unwrap().tapped);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(4), Some(4)));
}

/// Tam, Mindful First-Year: "Each other creature you control has hexproof
/// from each of its colors": an opponent's green spell can't target your
/// green Bear, a red one can, and Tam itself isn't covered. "{T}: Target
/// creature you control becomes all colors until end of turn": then the
/// red spell can't either.
#[test]
fn tam_gives_hexproof_from_each_color_of_the_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TAM_MINDFUL_FIRST_YEAR, BEAR_CUB])
        .battlefield(P1, &[FOREST, MOUNTAIN])
        .hand(P1, &[GIANT_GROWTH, LIGHTNING_BOLT])
        .build();
    let tam = s.find_on_battlefield(P0, &TAM_MINDFUL_FIRST_YEAR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let growth_on = |s: &GameState, target: ObjectId| {
        try_cast(
            s,
            P1,
            &GIANT_GROWTH,
            vec![Target::Object(target)],
            Payment::tap(&[forest]),
        )
    };
    let bolt_on = |s: &GameState, target: ObjectId| {
        try_cast(
            s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(target)],
            Payment::tap(&[mountain]),
        )
    };
    assert!(growth_on(&s, bear).is_err(), "hexproof from green");
    assert!(growth_on(&s, tam).is_ok(), "Tam isn't another creature");
    assert!(bolt_on(&s, bear).is_ok());
    // Tam makes the Bear all colors on the opponent's turn.
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let index = ability_index(&s, tam, "becomes all colors");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tam,
            index,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.characteristics(bear).unwrap().colors.len(), 5);
    assert_eq!(s.priority, Some(P1));
    assert!(bolt_on(&s, bear).is_err(), "hexproof from red now");
}

/// Thoughtweft Lieutenant: "Whenever this creature or another Kithkin you
/// control enters, target creature you control gets +1/+1 and gains
/// trample until end of turn." A Bear entering doesn't trigger it.
#[test]
fn thoughtweft_lieutenant_pumps_when_it_or_a_kithkin_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, PLAINS, FOREST, FOREST])
        .hand(P0, &[THOUGHTWEFT_LIEUTENANT, BEAR_CUB])
        .card_in_hand(P0, test_creature("Test Kithkin", "{1}", &["Kithkin"]))
        .build();
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0)
        .map(|o| o.id)
        .collect();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert_eq!(lands.len(), 4);
    let s = resolve_top(&cast(
        &s,
        P0,
        &THOUGHTWEFT_LIEUTENANT,
        vec![],
        Payment::tap(&[forests[0], plains]),
    ));
    let lieutenant = s.find_on_battlefield(P0, &THOUGHTWEFT_LIEUTENANT).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lieutenant)]));
    assert_eq!(s.power(lieutenant), Some(3));
    assert!(s.has_keyword(lieutenant, Keyword::Trample));
    // Another Kithkin.
    let kithkin = s.find_in_hand_named(P0, "Test Kithkin").unwrap();
    let k = resolve_top(&cast_from(&s, P0, kithkin, vec![], Payment::tap(&forests[1..2])).unwrap());
    let k = resolve_top(&choose_targets(&k, P0, vec![Target::Object(lieutenant)]));
    assert_eq!(k.power(lieutenant), Some(4));
    // A Bear.
    let b = resolve_top(&cast(
        &s,
        P0,
        &BEAR_CUB,
        vec![],
        Payment::tap(&forests[1..3]),
    ));
    assert!(b.stack.is_empty() && b.pending.is_none());
}

/// An Elemental (or not) with "When this creature enters, you gain 1
/// life."
fn life_on_entering(name: &str, subtype: &str) -> CardDefinition {
    test_creature(name, "{1}", &[subtype]).with_ability(
        Ability::when_enters(Effect::gain_life(1))
            .with_text("When this creature enters, you gain 1 life."),
    )
}

/// Twinflame Travelers: "Flying"; "If a triggered ability of another
/// Elemental you control triggers, it triggers an additional time."
#[test]
fn twinflame_travelers_doubles_other_elementals_triggers() {
    let s = Scenario::new()
        .battlefield(P0, &[TWINFLAME_TRAVELERS, FOREST])
        .card_in_hand(P0, life_on_entering("Test Elemental", "Elemental"))
        .card_in_hand(P0, life_on_entering("Test Bear", "Bear"))
        .build();
    let travelers = s.find_on_battlefield(P0, &TWINFLAME_TRAVELERS).unwrap();
    assert!(s.has_keyword(travelers, Keyword::Flying));
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let elemental = s.find_in_hand_named(P0, "Test Elemental").unwrap();
    let e = resolve_top(&cast_from(&s, P0, elemental, vec![], Payment::tap(&[forest])).unwrap());
    assert_eq!(e.stack.len(), 2);
    let e = advance_until(&e, |s| s.stack.is_empty());
    assert_eq!(e.player(P0).life, 22);
    let bear = s.find_in_hand_named(P0, "Test Bear").unwrap();
    let b = resolve_top(&cast_from(&s, P0, bear, vec![], Payment::tap(&[forest])).unwrap());
    assert_eq!(b.stack.len(), 1);
}

/// Voracious Tome-Skimmer: "Whenever you cast a spell during an opponent's
/// turn, you may pay 1 life. If you do, draw a card." Not on your own turn.
#[test]
fn voracious_tome_skimmer_pays_life_to_draw_on_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VORACIOUS_TOME_SKIMMER, ISLAND])
        .hand(P0, &[OPT])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .build();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = cast(&s, P0, &OPT, vec![], Payment::tap(&[island]));
    assert_eq!(s.stack.len(), 2, "Opt and the trigger");
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).hand.len(), 0);
    assert_eq!(declined.player(P0).life, 20);
    let paid = pay(&s, P0, Some(Payment::default()));
    assert_eq!(paid.player(P0).hand.len(), 1);
    assert_eq!(paid.player(P0).life, 19);

    let s = Scenario::new()
        .battlefield(P0, &[VORACIOUS_TOME_SKIMMER, ISLAND])
        .hand(P0, &[OPT])
        .library(P0, &[PLAINS])
        .build();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = cast(&s, P0, &OPT, vec![], Payment::tap(&[island]));
    assert_eq!(s.stack.len(), 1, "your own turn");
}

/// Wary Farmer: "At the beginning of your end step, if another creature
/// entered the battlefield under your control this turn, surveil 1."
#[test]
fn wary_farmer_surveils_if_another_creature_entered() {
    let scenario = || {
        Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[WARY_FARMER, FOREST, FOREST])
            .hand(P0, &[BEAR_CUB])
            .library(P0, &[PLAINS, PLAINS])
    };
    let s = scenario().build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::tap(&forests)));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).graveyard.len(), 1);

    // Nothing else entered: no trigger.
    let s = advance_until(&scenario().build(), |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
}

/// Wary Farmer: another creature "entered the battlefield under your
/// control" by who controlled it as it entered (rule 110.2): one given away
/// afterwards still counts.
#[test]
fn wary_farmer_counts_a_creature_that_entered_under_your_control() {
    let s = Scenario::new()
        .battlefield(P0, &[WARY_FARMER])
        .hand(P0, &[BEAR_CUB, HARMLESS_OFFERING])
        .library(P0, &[PLAINS, PLAINS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = give_away(&s, P0, bear);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.stack.len(), 1);
}

/// Ashling's Command: "target Elemental you control" is any Elemental
/// permanent (rule 109.2), a noncreature changeling artifact too.
#[test]
fn ashlings_command_copies_a_noncreature_elemental() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRDOCH_CORE])
        .hand(P0, &[ASHLINGS_COMMAND])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let core = s.find_on_battlefield(P0, &FIRDOCH_CORE).unwrap();
    let s = cast_modes(
        &s,
        &ASHLINGS_COMMAND,
        vec![0, 3],
        vec![Target::Object(core), Target::Player(P0)],
    );
    assert_eq!(s.find_all_on_battlefield(P0, &FIRDOCH_CORE).len(), 2);
}

/// Brigid's Command: "target Kithkin you control" is any Kithkin permanent.
#[test]
fn brigids_command_copies_a_noncreature_kithkin() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRDOCH_CORE])
        .hand(P0, &[BRIGIDS_COMMAND])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let core = s.find_on_battlefield(P0, &FIRDOCH_CORE).unwrap();
    let s = cast_modes(
        &s,
        &BRIGIDS_COMMAND,
        vec![0, 1],
        vec![Target::Object(core), Target::Player(P1)],
    );
    assert_eq!(s.find_all_on_battlefield(P0, &FIRDOCH_CORE).len(), 2);
}

/// Grub's Command: "target Goblin you control" is any Goblin permanent.
#[test]
fn grubs_command_copies_a_noncreature_goblin() {
    let s = command_position()
        .battlefield(P0, &[FIRDOCH_CORE])
        .library(P0, &[FOREST; 4])
        .build();
    let core = s.find_on_battlefield(P0, &FIRDOCH_CORE).unwrap();
    let s = grubs_command(
        &s,
        vec![0, 1],
        vec![Target::Object(core), Target::Player(P0)],
    );
    assert_eq!(s.find_all_on_battlefield(P0, &FIRDOCH_CORE).len(), 2);
}
