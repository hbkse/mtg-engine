//! Behaviour tests for the green Bloomburrow Commander (BLC) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The permanents with this name the player controls.
fn all_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .collect()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn count(s: &GameState, p: PlayerId, name: &str) -> usize {
    all_named(s, p, name).len()
}

fn token_of(id: &OracleId) -> CardDefinition {
    cards::token(id).unwrap()
}

/// Bloodroot Apothecary: "When this creature enters, you and target opponent
/// each create a Treasure token. Whenever an opponent sacrifices a
/// noncreature token, that player gets two poison counters."
#[test]
fn bloodroot_apothecary_poisons_the_treasure() {
    let s = Scenario::new()
        .hand(P0, &[BLOODROOT_APOTHECARY])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = play(&s, P0, &BLOODROOT_APOTHECARY, vec![]);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(count(&s, P0, "Treasure Token"), 1);
    assert_eq!(count(&s, P1, "Treasure Token"), 1);
    // Yours doesn't poison you.
    let mine = all_named(&s, P0, "Treasure Token")[0];
    let s = activate_for_mana(&s, P0, mine, 0, Payment::default(), ManaType::Red).unwrap();
    assert!(s.stack.is_empty());
    let s = act(&s, GameAction::pass(P0));
    let theirs = all_named(&s, P1, "Treasure Token")[0];
    let s = activate_for_mana(&s, P1, theirs, 0, Payment::default(), ManaType::Red).unwrap();
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).poison(), s.player(P1).poison()), (0, 2));
}

/// A creature token or a nontoken permanent isn't "a noncreature token".
#[test]
fn bloodroot_apothecary_ignores_creature_tokens_and_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODROOT_APOTHECARY])
        .battlefield(P1, &[VISCERA_SEER, TORMODS_CRYPT])
        .permanent(P1, token_of(&cards::token_ids::SAPROLING))
        .build();
    let s = act(&s, GameAction::pass(P0));
    let saproling = all_named(&s, P1, "Saproling Token")[0];
    let seer = bf(&s, P1, &VISCERA_SEER);
    let sacrificed = activate(&s, P1, seer, 0, vec![], sacrificing(saproling)).unwrap();
    assert_eq!(sacrificed.stack.len(), 1);
    let crypt = use_ability(&s, P1, &TORMODS_CRYPT, "Exile", vec![Target::Player(P0)]).unwrap();
    assert_eq!(crypt.stack.len(), 1);
}

/// "Toxic 2".
#[test]
fn bloodroot_apothecary_is_toxic() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODROOT_APOTHECARY])
        .build();
    let s = hit_unblocked(&s, bf(&s, P0, &BLOODROOT_APOTHECARY));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P1).poison(), 2);
}

/// Brightcap Badger: "Each Fungus and Saproling you control has '{T}: Add
/// {G}.' At the beginning of your end step, create a 1/1 green Saproling
/// creature token."
#[test]
fn brightcap_badger_taps_fungi_and_saprolings_for_mana() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BRIGHTCAP_BADGER_FUNGUS_FROLIC, TUKATONGUE_THALLID, BEAR_CUB],
        )
        .permanent(P0, token_of(&cards::token_ids::SAPROLING))
        .permanent(P1, token_of(&cards::token_ids::SAPROLING))
        .build();
    let thallid = bf(&s, P0, &TUKATONGUE_THALLID);
    let saproling = all_named(&s, P0, "Saproling Token")[0];
    let last = |id| s.abilities_of(id).len() - 1;
    let t = activate(&s, P0, thallid, last(thallid), vec![], Payment::default()).unwrap();
    let t = activate(&t, P0, saproling, 0, vec![], Payment::default()).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Green), 2);
    assert!(s.abilities_of(bf(&s, P0, &BEAR_CUB)).is_empty());
    let theirs = all_named(&s, P1, "Saproling Token")[0];
    assert!(s.abilities_of(theirs).is_empty());
    let end = through_end_step(&s);
    assert_eq!(count(&end, P0, "Saproling Token"), 2);
}

/// Fungus Frolic: "Create two 1/1 green Saproling creature tokens", then the
/// Badger may be cast from exile.
#[test]
fn fungus_frolic_makes_two_saprolings_then_the_badger() {
    let s = Scenario::new()
        .hand(P0, &[BRIGHTCAP_BADGER_FUNGUS_FROLIC])
        .mana(P0, ManaType::Green, 7)
        .build();
    let card = s.find_in_hand(P0, &BRIGHTCAP_BADGER_FUNGUS_FROLIC).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count(&s, P0, "Saproling Token"), 2);
    let card = exiled(&s, &BRIGHTCAP_BADGER_FUNGUS_FROLIC);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &BRIGHTCAP_BADGER_FUNGUS_FROLIC)), (3, 4));
}

fn ingredients(s: &GameState) -> u32 {
    s.object(bf(s, P0, &COMMUNAL_BREWING))
        .unwrap()
        .counter(&CounterKind::Named("ingredient".into()))
}

/// Communal Brewing: "When this enchantment enters, any number of target
/// opponents each draw a card. Put an ingredient counter on this
/// enchantment, then put an ingredient counter on it for each card drawn
/// this way."
#[test]
fn communal_brewing_adds_an_ingredient_for_each_card_drawn() {
    let s = Scenario::new()
        .hand(P0, &[COMMUNAL_BREWING])
        .library(P1, &[FOREST; 2])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = play(&s, P0, &COMMUNAL_BREWING, vec![]);
    let shared = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(shared.player(P1).hand.len(), 1);
    assert_eq!(ingredients(&shared), 2);
    let alone = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(alone.player(P1).hand.len(), 0);
    assert_eq!(ingredients(&alone), 1);
}

/// "Whenever you cast a creature spell, that creature enters with X
/// additional +1/+1 counters on it, where X is the number of ingredient
/// counters on this enchantment", as it last existed if it's gone.
#[test]
fn communal_brewing_feeds_the_creatures_you_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[COMMUNAL_BREWING])
        .counters(
            P0,
            &COMMUNAL_BREWING,
            CounterKind::Named("ingredient".into()),
            2,
        )
        .hand(P0, &[BEAR_CUB, SOL_RING, DISENCHANT])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let ring = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    assert_eq!(ring.stack.len(), 1, "not a creature spell");
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let fed = resolve_stack(&s);
    assert_eq!(pt(&fed, bf(&fed, P0, &BEAR_CUB)), (4, 4));

    let brewing = bf(&s, P0, &COMMUNAL_BREWING);
    let gone = cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(brewing)],
        Payment::from_pool(),
    );
    let gone = resolve_stack(&gone);
    assert!(gone.find_on_battlefield(P0, &COMMUNAL_BREWING).is_none());
    assert_eq!(pt(&gone, bf(&gone, P0, &BEAR_CUB)), (4, 4));
}

/// An Evercoat Ursine that hid away Serra Angel and Forest as it entered,
/// having just dealt combat damage to P1 on P0's next turn: its trigger is on
/// the stack.
fn ursine_connected() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[EVERCOAT_URSINE])
        .library(
            P0,
            &[
                SERRA_ANGEL,
                ISLAND,
                ISLAND,
                FOREST,
                SWAMP,
                SWAMP,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .library(P1, &[FOREST; 5])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&play(&s, P0, &EVERCOAT_URSINE, vec![]));
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let fourth = find_in_library(&s, P0, &FOREST).unwrap();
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
        "only among the top three"
    );
    let s = resolve_top(&choose(&s, P0, vec![angel]));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let ursine = bf(&s, P0, &EVERCOAT_URSINE);
    let hidden = s.object(ursine).unwrap().exiled_with.clone();
    assert_eq!(hidden.len(), 2);
    assert!(hidden.iter().all(|id| s.object(*id).unwrap().face_down));
    assert!(hidden.iter().all(|id| s.visible_to(*id, P0)));
    assert!(!hidden.iter().any(|id| s.visible_to(*id, P1)));
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let s = hit_unblocked(&s, ursine);
    assert_eq!(s.stack.len(), 1);
    s
}

fn hidden_card(s: &GameState, name: &str) -> ObjectId {
    exiled_owned_by(s, P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == name)
        .unwrap()
}

/// Evercoat Ursine: "Hideaway 3, hideaway 3. Whenever this creature deals
/// combat damage to a player, if there are cards exiled with it, you may play
/// one of them without paying its mana cost."
#[test]
fn evercoat_ursine_plays_one_of_its_two_hidden_cards() {
    let s = resolve_top(&ursine_connected());
    let angel = hidden_card(&s, "Serra Angel");
    let forest = hidden_card(&s, "Forest");
    let play_forest = |s: &GameState| {
        apply(
            s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE,
        )
    };
    let cast = cast_from(&s, P0, angel, vec![], free()).unwrap();
    assert!(cast.pending.is_none(), "one of them");
    assert!(play_forest(&cast).is_err());
    let cast = resolve_stack(&cast);
    assert!(cast.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(exiled_owned_by(&cast, P0).len(), 1);
    let main = advance_until(&cast, |s| s.turn.step == Step::PostcombatMain);
    assert!(play_forest(&main).is_err(), "not later in the turn");

    let played = play_forest(&s).unwrap();
    assert!(played.pending.is_none());
    assert!(cast_from(&played, P0, angel, vec![], free()).is_err());
    assert!(played.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(exiled_owned_by(&played, P0).len(), 1);
    assert_eq!(played.lands_played_this_turn(P0), 1);

    let declined = option(&s, P0, 0);
    assert!(declined.pending.is_none());
    assert_eq!(exiled_owned_by(&declined, P0).len(), 2);
}

/// A hidden land can be played only with a land play left (its ruling), and
/// the other card stays exiled with it for the next time.
#[test]
fn evercoat_ursine_plays_the_other_card_the_next_time() {
    let s = Scenario::new()
        .hand(P0, &[PLAINS])
        .add_to(&ursine_connected());
    let forest = hidden_card(&s, "Forest");
    let angel = hidden_card(&s, "Serra Angel");
    let play = |s: &GameState| {
        apply(
            s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE,
        )
    };
    let s = resolve_stack(&cast_from(&resolve_top(&s), P0, angel, vec![], free()).unwrap());
    let s = advance_until(&s, |s| {
        s.turn.number == 5 && s.turn.step == Step::PrecombatMain
    });
    let connect = |s: &GameState| resolve_top(&hit_unblocked(s, bf(s, P0, &EVERCOAT_URSINE)));
    let used = connect(&play_land(&s, P0, &PLAINS));
    assert!(play(&used).is_err(), "no land play left");
    let played = play(&connect(&s)).unwrap();
    assert!(played.pending.is_none());
    assert!(exiled_owned_by(&played, P0).is_empty());
}

/// It needn't still be there: the cards stay exiled with it (607.2a).
#[test]
fn evercoat_ursine_killed_in_response_still_plays_a_hidden_card() {
    let s = Scenario::new()
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .add_to(&ursine_connected());
    let ursine = bf(&s, P0, &EVERCOAT_URSINE);
    let s = play(&s, P0, &MURDER, vec![Target::Object(ursine)]);
    assert!(s.find_on_battlefield(P0, &EVERCOAT_URSINE).is_none());
    let s = resolve_top(&s);
    let angel = hidden_card(&s, "Serra Angel");
    let s = resolve_stack(&cast_from(&s, P0, angel, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// With nothing exiled with it, the ability doesn't trigger (603.4).
#[test]
fn evercoat_ursine_without_hidden_cards_does_nothing() {
    let s = Scenario::new().battlefield(P0, &[EVERCOAT_URSINE]).build();
    let s = hit_unblocked(&s, bf(&s, P0, &EVERCOAT_URSINE));
    assert_eq!(s.player(P1).life, 14);
    assert!(s.stack.is_empty());
}

/// Gourmand's Talent: "During your turn, artifacts you control are Foods in
/// addition to their other types and have '{2}, {T}, Sacrifice this artifact:
/// You gain 3 life.'"
#[test]
fn gourmands_talent_makes_your_artifacts_food_on_your_turn() {
    let position = |active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[GOURMANDS_TALENT, SOL_RING])
            .battlefield(P1, &[SOL_RING])
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let is_food = |s: &GameState, p| {
        s.characteristics(bf(s, p, &SOL_RING))
            .unwrap()
            .has_subtype("Food")
    };
    let s = position(P0);
    assert!(is_food(&s, P0) && !is_food(&s, P1));
    let s = resolve_top(&use_ability(&s, P0, &SOL_RING, "gain 3 life", vec![]).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    assert!(!is_food(&position(P1), P0));
}

const SIP: OracleId = OracleId::from_static("test-blc-sip");

/// A free test instant: "You gain 1 life."
fn sip() -> CardDefinition {
    CardDefinition::instant(SIP, "Test Sip", "{0}").spell(vec![], Effect::gain_life(1))
}

/// Levels 2 and 3: "Whenever you gain life for the first time each turn,
/// create a 3/3 green Raccoon creature token" / "put a +1/+1 counter on each
/// creature you control."
#[test]
fn gourmands_talent_rewards_the_first_life_gained_each_turn() {
    let position = |level| {
        Scenario::new()
            .battlefield(P0, &[GOURMANDS_TALENT, BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB])
            .class_level(P0, &GOURMANDS_TALENT, level)
            .card_in_hand(P0, sip())
            .card_in_hand(P0, sip())
            .build()
    };
    let sip = |s: &GameState| resolve_stack(&play(s, P0, &SIP, vec![]));
    let one = sip(&position(1));
    assert_eq!(count(&one, P0, "Raccoon Token"), 0);
    let two = sip(&sip(&position(2)));
    assert_eq!(count(&two, P0, "Raccoon Token"), 1);
    assert_eq!(pt(&two, all_named(&two, P0, "Raccoon Token")[0]), (3, 3));
    assert_eq!(plus_counters(&two, bf(&two, P0, &BEAR_CUB)), 0);
    let three = sip(&sip(&position(3)));
    assert_eq!(count(&three, P0, "Raccoon Token"), 1);
    assert_eq!(plus_counters(&three, bf(&three, P0, &BEAR_CUB)), 1);
    assert_eq!(plus_counters(&three, bf(&three, P1, &BEAR_CUB)), 0);
}

/// "{2}{G}: Level 2", "{3}{G}: Level 3", in order. A level gained after
/// you've already gained life this turn doesn't trigger for later life.
#[test]
fn gourmands_talent_levels_up_in_order() {
    let s = Scenario::new()
        .battlefield(P0, &[GOURMANDS_TALENT])
        .card_in_hand(P0, sip())
        .card_in_hand(P0, sip())
        .mana(P0, ManaType::Green, 7)
        .build();
    assert!(use_ability(&s, P0, &GOURMANDS_TALENT, "Level 3", vec![]).is_err());
    let s = play(&s, P0, &SIP, vec![]);
    let s = resolve_top(&use_ability(&s, P0, &GOURMANDS_TALENT, "Level 2", vec![]).unwrap());
    let s = play(&s, P0, &SIP, vec![]);
    assert!(s.stack.is_empty(), "not the first time this turn");
    let s = resolve_top(&use_ability(&s, P0, &GOURMANDS_TALENT, "Level 3", vec![]).unwrap());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

fn apprenticeship(s: &GameState, modes: Vec<usize>, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand(P0, &ROOTCAST_APPRENTICESHIP).unwrap();
    resolve_top(&act(
        s,
        GameAction::cast(P0, card)
            .modes(modes)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
    ))
}

/// Rootcast Apprenticeship: "Choose three. You may choose the same mode more
/// than once. • Put two +1/+1 counters on target creature. • Create a token
/// that's a copy of target token you control. • Target player creates a 1/1
/// green Squirrel creature token. • Target opponent sacrifices a nontoken
/// artifact of their choice."
#[test]
fn rootcast_apprenticeship_chooses_three_modes() {
    let s = Scenario::new()
        .hand(P0, &[ROOTCAST_APPRENTICESHIP])
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, token_of(&cards::token_ids::FOOD))
        .permanent(P1, token_of(&cards::token_ids::FOOD))
        .battlefield(P1, &[SOL_RING, MIND_STONE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let mine = all_named(&s, P0, "Food Token")[0];
    let each = apprenticeship(
        &s,
        vec![0, 1, 3],
        vec![
            Target::Object(cub),
            Target::Object(mine),
            Target::Player(P1),
        ],
    );
    assert_eq!(plus_counters(&each, cub), 2);
    assert_eq!(count(&each, P0, "Food Token"), 2);
    // Which artifact is the opponent's choice, never the token.
    let theirs = all_named(&each, P1, "Food Token")[0];
    assert!(
        apply(
            &each,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![theirs]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let stone = bf(&each, P1, &MIND_STONE);
    let each = choose(&each, P1, vec![stone]);
    assert!(each.find_on_battlefield(P1, &MIND_STONE).is_none());
    assert!(each.find_on_battlefield(P1, &SOL_RING).is_some());

    let same = apprenticeship(
        &s,
        vec![0, 2, 2],
        vec![Target::Object(cub), Target::Player(P0), Target::Player(P1)],
    );
    assert_eq!(count(&same, P0, "Squirrel Token"), 1);
    assert_eq!(count(&same, P1, "Squirrel Token"), 1);
    assert_eq!(plus_counters(&same, cub), 2);
}

/// Thickest in the Thicket: "When this enchantment enters, put X +1/+1
/// counters on target creature, where X is that creature's power."
#[test]
fn thickest_in_the_thicket_doubles_a_creatures_power() {
    let s = Scenario::new()
        .hand(P0, &[THICKEST_IN_THE_THICKET])
        .battlefield(P0, &[HILL_GIANT, BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = play(&s, P0, &THICKEST_IN_THE_THICKET, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(pt(&s, giant), (6, 6));
}

/// "At the beginning of your end step, draw two cards if you control the
/// creature with the greatest power or tied for the greatest power."
#[test]
fn thickest_in_the_thicket_draws_two_with_the_greatest_power() {
    let drawn = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[THICKEST_IN_THE_THICKET])
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .library(P0, &[FOREST; 3])
            .build();
        // It triggers whoever has the greatest power (ruling).
        let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
        assert_eq!(s.stack.len(), 1);
        resolve_top(&s).player(P0).hand.len()
    };
    assert_eq!(drawn(&[HILL_GIANT], &[BEAR_CUB]), 2);
    assert_eq!(drawn(&[BEAR_CUB], &[BEAR_CUB]), 2);
    assert_eq!(drawn(&[BEAR_CUB], &[HILL_GIANT]), 0);
    assert_eq!(drawn(&[], &[]), 0);
}

/// Trailtracker Scout: "{T}: Add one mana of any color. Whenever you expend
/// 8, return up to one target permanent card from your graveyard to your
/// hand."
#[test]
fn trailtracker_scout_returns_a_permanent_card_at_the_eighth_mana() {
    let big = OracleId::new("test-blc-big");
    let position = |cost: &str| {
        let s = Scenario::new()
            .battlefield(P0, &[TRAILTRACKER_SCOUT])
            .card_in_hand(
                P0,
                CardDefinition::sorcery(big.clone(), "Test Big", cost)
                    .spell(vec![], Effect::gain_life(1)),
            )
            .graveyard(P0, &[FOREST, SHOCK])
            .graveyard(P1, &[BEAR_CUB])
            .mana(P0, ManaType::Colorless, 7)
            .build();
        let scout = bf(&s, P0, &TRAILTRACKER_SCOUT);
        let s = activate_for_mana(&s, P0, scout, 0, Payment::default(), ManaType::Blue).unwrap();
        assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
        cast(&s, P0, &big, vec![], Payment::from_pool())
    };
    let seven = position("{7}");
    assert!(seven.pending.is_none() && seven.stack.len() == 1);
    let s = position("{8}");
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let cub = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    for bad in [shock, cub] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let back = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    assert!(back.find_in_hand(P0, &FOREST).is_some());
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(none.player(P0).hand.is_empty());
}

/// Scurry of Squirrels: two myriad abilities, no token against one
/// opponent; the counter goes on any creature of yours, itself included.
#[test]
fn scurry_of_squirrels_puts_a_counter_on_your_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SCURRY_OF_SQUIRRELS, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let scurry = bf(&s, P0, &SCURRY_OF_SQUIRRELS);
    let s = attack(&to_declare_attackers(&s), P0, &[scurry], P1);
    assert_eq!(s.stack.len(), 2, "each myriad triggers separately");
    let s = resolve_stack(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let giant = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(bf(&s, P1, &HILL_GIANT))],
        },
        &ApplyFlags::NONE,
    );
    assert!(giant.is_err());
    for id in [scurry, bf(&s, P0, &GRIZZLY_BEARS)] {
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(id)]));
        assert_eq!(plus_counters(&s, id), 1);
    }
}
