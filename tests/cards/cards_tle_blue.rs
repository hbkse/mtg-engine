//! Behaviour tests for the blue Avatar: The Last Airbender Eternal (TLE)
//! cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The tokens on the battlefield with this name.
fn tokens(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.is_token && o.card.name == name)
        .count()
}

fn waterbend(ids: Vec<ObjectId>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Waterbend(ids)],
        ..Payment::from_pool()
    }
}

/// Katara's Reversal: counters a spell and an ability, and untaps an
/// artifact and a creature.
#[test]
fn kataras_reversal_counters_and_untaps() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .active_player(P1)
        .battlefield(P1, &[PRODIGAL_PYROMANCER])
        .battlefield_tapped(P0, &[BEAR_CUB, LOXODON_WARHAMMER, ISLAND])
        .hand(P1, &[SHOCK])
        .hand(P0, &[KATARAS_REVERSAL])
        .build();
    let me = Target::Player(P0);
    let s = cast(&s, P1, &SHOCK, vec![me], Payment::from_pool());
    let s = use_ability(&s, P1, &PRODIGAL_PYROMANCER, "damage", vec![me]).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let spell = obj(spell_at(&s, 0));
    let ability = obj(ability_at(&s, 1));
    let [bear, hammer, island] = [BEAR_CUB, LOXODON_WARHAMMER, ISLAND].map(|c| obj(bf(&s, P0, &c)));
    let none = Target::Unchosen;
    let reversal = |targets| try_cast(&s, P0, &KATARAS_REVERSAL, targets, Payment::from_pool());
    assert!(reversal(vec![none, none, none, none, island]).is_err());
    assert!(reversal(vec![spell, spell]).is_err(), "different targets");
    // One of each, the other two instructions' targets left out.
    let some = resolve_stack(&reversal(vec![none, ability, none, none, none, hammer]).unwrap());
    assert_eq!(some.player(P0).life, 18, "only the Shock");
    assert!(some.object(bf(&s, P0, &BEAR_CUB)).unwrap().tapped);
    let all = resolve_stack(&reversal(vec![spell, ability, none, none, hammer, bear]).unwrap());
    assert_eq!(all.player(P0).life, 20);
    for card in [BEAR_CUB, LOXODON_WARHAMMER] {
        assert!(!all.object(bf(&s, P0, &card)).unwrap().tapped);
    }
}

fn ability_at(s: &GameState, index: usize) -> ObjectId {
    s.stack[index].ability_id.unwrap()
}

/// Baboon Spirit: another nontoken Spirit of yours makes a Spirit token,
/// which can't block a non-Spirit; the token itself makes no other.
#[test]
fn baboon_spirit_makes_a_spirit_for_each_nontoken_spirit() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[BABOON_SPIRIT, CHAPEL_GEIST, BEAR_CUB])
        .build();
    let s = play(&s, P0, &BABOON_SPIRIT, vec![]);
    assert!(s.stack.is_empty(), "another");
    let s = play(&s, P0, &BEAR_CUB, vec![]);
    assert!(s.stack.is_empty(), "not a Spirit");
    let s = resolve_stack(&play(&s, P0, &CHAPEL_GEIST, vec![]));
    assert_eq!(tokens(&s, P0, "Spirit Token"), 1);
}

/// Baboon Spirit: {3}{U}: another creature of yours leaves until the next
/// end step.
#[test]
fn baboon_spirit_blinks_another_creature() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BABOON_SPIRIT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let blink = |t| use_ability(&s, P0, &BABOON_SPIRIT, "Exile another", vec![obj(t)]);
    assert!(blink(bf(&s, P0, &BABOON_SPIRIT)).is_err());
    assert!(blink(bf(&s, P1, &SAVANNAH_LIONS)).is_err());
    let s = resolve_top(&blink(bf(&s, P0, &BEAR_CUB)).unwrap());
    exiled(&s, &BEAR_CUB);
    let s = through_end_step(&s);
    assert!(s.object(bf(&s, P0, &BEAR_CUB)).unwrap().summoning_sick);
}

/// The Blue Spirit: the first creature spell each turn has flash, on
/// either player's turn, and only the first.
#[test]
fn the_blue_spirit_gives_the_first_creature_spell_flash() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .active_player(P1)
        .battlefield(P0, &[THE_BLUE_SPIRIT])
        .hand(P0, &[BEAR_CUB, SAVANNAH_LIONS, DIVINATION])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let can = |s: &GameState, c: OracleId| try_cast(s, P0, &c, vec![], Payment::from_pool());
    assert!(can(&s, DIVINATION).is_err(), "not a creature spell");
    let s = can(&s, BEAR_CUB).unwrap();
    assert!(can(&s, SAVANNAH_LIONS).is_err(), "the second");
    // His own casting is a creature spell too.
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THE_BLUE_SPIRIT, SAVANNAH_LIONS, OPT])
        .build();
    let s = play(&s, P0, &THE_BLUE_SPIRIT, vec![]);
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert!(can(&s, SAVANNAH_LIONS).is_err());
}

/// The Blue Spirit: a nontoken creature of yours entering during combat
/// draws a card; a token, or one entering outside combat, doesn't.
#[test]
fn the_blue_spirit_draws_for_creatures_entering_in_combat() {
    let at = |step| {
        plenty(Scenario::new(), P0)
            .step(step)
            .battlefield(P0, &[THE_BLUE_SPIRIT])
            .hand(P0, &[BEAR_CUB, RAISE_THE_ALARM])
            .library(P0, &[FOREST])
            .build()
    };
    let combat = at(Step::BeginningOfCombat);
    let s = play(&combat, P0, &RAISE_THE_ALARM, vec![]);
    assert!(s.stack.is_empty(), "tokens");
    let s = resolve_top(&play(&s, P0, &BEAR_CUB, vec![]));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = play(&at(Step::PrecombatMain), P0, &BEAR_CUB, vec![]);
    assert!(s.stack.is_empty());
}

/// Chakra Meditation: entering returns up to one instant or sorcery card;
/// each instant or sorcery you cast then draws, and discards unless three
/// Lessons are in your graveyard. The Lesson being cast doesn't count.
#[test]
fn chakra_meditation_returns_draws_and_discards() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CHAKRA_MEDITATION])
        .graveyard(P0, &[SHOCK, BEAR_CUB])
        .build();
    let s = play(&s, P0, &CHAKRA_MEDITATION, vec![]);
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(
        resolve_top(&choose_targets(&s, P0, vec![]))
            .player(P0)
            .hand
            .is_empty()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(shock)]));
    assert!(s.find_in_hand(P0, &SHOCK).is_some());

    let with = |lessons| {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[CHAKRA_MEDITATION, BEAR_CUB])
            .hand(P0, &[SOKKAS_SWORD_TRAINING, ISLAND])
            .library(P0, &[FOREST])
            .graveyard(P0, &vec![SOKKAS_SWORD_TRAINING; lessons])
            .build();
        let bear = obj(bf(&s, P0, &BEAR_CUB));
        let s = cast(
            &s,
            P0,
            &SOKKAS_SWORD_TRAINING,
            vec![bear],
            Payment::from_pool(),
        );
        // The trigger, above the spell.
        resolve_top(&s)
    };
    let two = with(2);
    assert!(two.find_in_hand(P0, &FOREST).is_some());
    let island = two.find_in_hand(P0, &ISLAND).unwrap();
    let two = choose(&two, P0, vec![island]);
    assert!(two.find_in_graveyard(P0, &ISLAND).is_some());
    let three = with(3);
    assert!(three.pending.is_none());
    assert_eq!(three.player(P0).hand.len(), 2);
}

/// Dutiful Knowledge Seeker: {3}: a card from any graveyard goes to the
/// bottom of its owner's library, which grows the Seeker.
#[test]
fn dutiful_knowledge_seeker_files_a_card_and_grows() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[DUTIFUL_KNOWLEDGE_SEEKER])
        .library(P1, &[ISLAND])
        .graveyard(P1, &[SHOCK])
        .build();
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let s = use_ability(&s, P0, &DUTIFUL_KNOWLEDGE_SEEKER, "{3}", vec![obj(shock)]).unwrap();
    let s = resolve_top(&s);
    assert_eq!(
        s.player(P1).library.last().copied(),
        find_in_library(&s, P1, &SHOCK)
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, bf(&s, P0, &DUTIFUL_KNOWLEDGE_SEEKER)), 1);
}

/// Dutiful Knowledge Seeker: once for cards put there together, whatever
/// zone they come from; not for a token, nor for cards already in it.
#[test]
fn dutiful_knowledge_seeker_triggers_once_for_one_or_more_cards() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[DUTIFUL_KNOWLEDGE_SEEKER, ELIXIR_OF_IMMORTALITY])
        .graveyard(P0, &[SHOCK, BEAR_CUB])
        .hand(P0, &[BRAINSTORM, MYSTICAL_TUTOR, RAISE_THE_ALARM, TIME_EBB])
        .library(P0, &[ISLAND, FOREST, OPT, PLAINS])
        .build();
    let seeker = bf(&s, P0, &DUTIFUL_KNOWLEDGE_SEEKER);
    let grown = |s: &GameState| plus_counters(&resolve_stack(s), seeker);
    // The Elixir and the graveyard, shuffled in together.
    let elixir = use_ability(&s, P0, &ELIXIR_OF_IMMORTALITY, "{2}", vec![]).unwrap();
    assert_eq!(grown(&elixir), 1);
    // Two cards from hand.
    let storm = play(&s, P0, &BRAINSTORM, vec![]);
    let two = [ISLAND, FOREST].map(|c| storm.find_in_hand(P0, &c).unwrap());
    let mut storm = choose(&storm, P0, two.to_vec());
    if storm.pending.is_some() {
        storm = choose(&storm, P0, two.to_vec());
    }
    assert_eq!(grown(&storm), 1);
    // From the library to its top.
    let tutor = play(&s, P0, &MYSTICAL_TUTOR, vec![]);
    let opt = find_in_library(&tutor, P0, &OPT).unwrap();
    assert_eq!(grown(&choose(&tutor, P0, vec![opt])), 0);
    // A token, then a card.
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    let soldier = s.find_on_battlefield_named(P0, "Soldier Token").unwrap();
    let ebbed = play(&s, P0, &TIME_EBB, vec![obj(soldier)]);
    assert_eq!(grown(&ebbed), 0);
}

fn lore() -> CounterKind {
    CounterKind::Named("lore".into())
}

/// Nightmares and Daydreams, chapters I to III: until your next turn, each
/// instant or sorcery you cast makes a target player mill its mana value.
#[test]
fn nightmares_and_daydreams_mills_for_your_spells() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(
            P0,
            &[NIGHTMARES_AND_DAYDREAMS, DIVINATION, SHOCK, BEAR_CUB, SHOCK],
        )
        .hand(P1, &[SHOCK])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .battlefield(P0, &[MOUNTAIN])
        .build();
    let s = resolve_top(&play(&s, P0, &NIGHTMARES_AND_DAYDREAMS, vec![]));
    let creature = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert!(creature.pending.is_none() && creature.stack.len() == 1);
    let s = cast(&s, P0, &DIVINATION, vec![], Payment::from_pool());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).graveyard.len(), 3);
    let s = resolve_top(&s);
    // Each time, the target chosen anew; not for an opponent's spell.
    let me = Target::Player(P0);
    let s = cast(&s, P0, &SHOCK, vec![me], Payment::from_pool());
    let s = resolve_stack(&choose_targets(&s, P0, vec![me]));
    assert_eq!(s.player(P0).graveyard.len(), 2 + 1);
    let s = act(&s, GameAction::pass(P0));
    let theirs = cast(&s, P1, &SHOCK, vec![me], Payment::from_pool());
    assert!(theirs.pending.is_none() && theirs.stack.len() == 1);
    // On your next turn, only chapter II's ability is left.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && s.stack.len() == 1
    });
    let mountain = Payment::tap(&[bf(&s, P0, &MOUNTAIN)]);
    let early = cast(&s, P0, &SHOCK, vec![me], mountain.clone());
    assert!(early.pending.is_none(), "the first one has ended");
    let s = cast(&resolve_top(&s), P0, &SHOCK, vec![me], mountain);
    let s = choose_targets(&s, P0, vec![me]);
    assert_eq!(s.stack.len(), 2, "the Shock and one trigger");
}

/// Nightmares and Daydreams, chapter IV: a card, or three with twenty cards
/// in any one graveyard; then it's sacrificed.
#[test]
fn nightmares_and_daydreams_ends_with_one_or_three_cards() {
    let drawn = |mine: usize, theirs: usize| {
        let s = Scenario::new()
            .turn(2)
            .step(Step::Upkeep)
            .battlefield(P0, &[NIGHTMARES_AND_DAYDREAMS])
            .counters(P0, &NIGHTMARES_AND_DAYDREAMS, lore(), 2)
            .graveyard(P0, &vec![FOREST; mine])
            .graveyard(P1, &vec![FOREST; theirs])
            .unknown_library(P0, 10)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
        assert_eq!(s.stack.len(), 1);
        let s = resolve_top(&s);
        assert!(
            s.find_on_battlefield(P0, &NIGHTMARES_AND_DAYDREAMS)
                .is_none()
        );
        // Not counting the draw step's.
        s.player(P0).hand.len() - 1
    };
    assert_eq!(drawn(0, 20), 3);
    assert_eq!(drawn(20, 0), 3);
    assert_eq!(drawn(19, 19), 1);
}

/// Princess Yue dies and returns tapped as a legendary land named Moon with
/// "{T}: Add {C}" and her scry ability.
#[test]
fn princess_yue_becomes_the_moon() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[PRINCESS_YUE])
        .hand(P0, &[MURDER, PRINCESS_YUE, SHOCK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let yue = bf(&s, P0, &PRINCESS_YUE);
    let s = resolve_top(&play(&s, P0, &MURDER, vec![obj(yue)]));
    let moon = bf(&s, P0, &PRINCESS_YUE);
    assert!(s.object(moon).unwrap().tapped);
    let c = s.characteristics(moon).unwrap();
    assert_eq!(c.name, "Moon");
    assert_eq!(c.types, vec![CardType::Land]);
    assert!(c.subtypes.is_empty(), "{:?}", c.subtypes);
    assert!(c.supertypes.contains(&Supertype::Legendary));
    // The legend rule lets her be there with another Princess Yue.
    let s = play(&s, P0, &PRINCESS_YUE, vec![]);
    assert!(s.pending.is_none());
    assert_eq!(s.find_all_on_battlefield(P0, &PRINCESS_YUE).len(), 2);
    // Next turn: she taps for {C}, or to scry 2.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let mana = s
        .abilities_of(moon)
        .iter()
        .position(|a| a.is_mana_ability())
        .unwrap();
    let paid = activate(&s, P0, moon, mana, vec![], Payment::default()).unwrap();
    assert_eq!(paid.player(P0).mana_pool.total(), 1);
    let i = ability_index(&s, moon, "Scry 2");
    let scry = resolve_top(&activate(&s, P0, moon, i, vec![], Payment::default()).unwrap());
    assert!(matches!(
        scry.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Princess Yue returns under the control of whoever controlled her; and
/// not at all if she was a land creature.
#[test]
fn princess_yue_returns_to_her_controller_unless_she_was_a_land() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[PRINCESS_YUE])
        .hand(P0, &[MURDER, CONTROL_MAGIC])
        .build();
    let theirs = bf(&s, P1, &PRINCESS_YUE);
    let s = play(&s, P0, &CONTROL_MAGIC, vec![obj(theirs)]);
    let yue = bf(&s, P0, &PRINCESS_YUE);
    let s = resolve_top(&play(&s, P0, &MURDER, vec![obj(yue)]));
    let moon = bf(&s, P0, &PRINCESS_YUE);
    assert_eq!(s.object(moon).unwrap().owner, P1);

    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PRINCESS_YUE])
        .hand(P0, &[MURDER, MURDER, SANDBENDERS_STORM])
        .build();
    let yue = bf(&s, P0, &PRINCESS_YUE);
    let s = resolve_top(&play(&s, P0, &MURDER, vec![obj(yue)]));
    let moon = bf(&s, P0, &PRINCESS_YUE);
    // Earthbend 3 makes the Moon a land creature.
    let storm = cast_mode(
        &s,
        P0,
        &SANDBENDERS_STORM,
        vec![obj(moon)],
        Payment::from_pool(),
        Some(1),
    );
    let s = play(&resolve_top(&storm), P0, &MURDER, vec![obj(moon)]);
    assert_eq!(s.stack.len(), 1, "earthbend's return, not her own");
    let s = resolve_top(&s);
    let c = s.characteristics(bf(&s, P0, &PRINCESS_YUE)).unwrap();
    assert_eq!(c.name, "Princess Yue");
    assert_eq!(c.types, vec![CardType::Creature]);
}

/// Tui and La: tapped (attacking), draw a card; untapped, a +1/+1 counter.
#[test]
fn tui_and_la_ebb_and_flow() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TUI_AND_LA_MOON_AND_OCEAN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let fish = bf(&s, P0, &TUI_AND_LA_MOON_AND_OCEAN);
    let s = resolve_top(&attack(&s, P0, &[fish], P1));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(plus_counters(&s, fish), 0);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert_eq!(plus_counters(&resolve_top(&s), fish), 1);
}

/// Unagi's Spray: -4/-0, and one card if you control one of the swimmers
/// as it resolves.
#[test]
fn unagis_spray_draws_with_a_swimmer() {
    let hand = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, mine)
            .battlefield(P1, &[SERRA_ANGEL])
            .battlefield(P1, theirs)
            .hand(P0, &[UNAGIS_SPRAY])
            .unknown_library(P0, 3)
            .build();
        let angel = bf(&s, P1, &SERRA_ANGEL);
        let s = play(&s, P0, &UNAGIS_SPRAY, vec![obj(angel)]);
        assert_eq!(pt(&s, angel), (0, 4));
        s.player(P0).hand.len()
    };
    assert_eq!(hand(&[BEAR_CUB], &[TURTLE_SEALS]), 0);
    assert_eq!(hand(&[TURTLE_SEALS, FLYING_DOLPHIN_FISH], &[]), 1);
    assert_eq!(hand(&[THE_TERROR_OF_SERPENTS_PASS], &[]), 1);
}

/// Wan Shi Tong, All-Knowing: the permanent's owner puts it second from
/// the top or on the bottom, and its going there makes two Spirits.
#[test]
fn wan_shi_tong_files_a_permanent_and_makes_spirits() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[SERRA_ANGEL, FOREST])
        .hand(P0, &[WAN_SHI_TONG_ALL_KNOWING])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .build();
    let s = play(&s, P0, &WAN_SHI_TONG_ALL_KNOWING, vec![]);
    let land = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bf(&s, P1, &FOREST))],
    };
    assert!(apply(&s, land, &ApplyFlags::NONE).is_err());
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    for (answer, place) in [(0, 1), (1, 3)] {
        let s = option(&s, P1, answer);
        assert_eq!(
            find_in_library(&s, P1, &SERRA_ANGEL),
            Some(s.player(P1).library[place])
        );
        let s = resolve_stack(&s);
        assert_eq!(tokens(&s, P0, "Spirit Token"), 2);
    }
}

/// Waterbender's Restoration: exactly X creatures of yours, X paid by
/// waterbending, return at the next end step.
#[test]
fn waterbenders_restoration_returns_x_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[WATERBENDERS_RESTORATION])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let [bear, lions, angel] = [BEAR_CUB, SAVANNAH_LIONS, SERRA_ANGEL].map(|c| bf(&s, P0, &c));
    let try_x = |targets: Vec<ObjectId>, x| {
        let card = s.find_in_hand(P0, &WATERBENDERS_RESTORATION).unwrap();
        let cast = GameAction::cast(P0, card)
            .targets(targets.into_iter().map(obj).collect())
            .x(x)
            .payment(waterbend(vec![angel]))
            .build();
        apply(&s, cast, &ApplyFlags::NONE)
    };
    assert!(try_x(vec![bear], 2).is_err(), "exactly X");
    assert!(try_x(vec![bear, bf(&s, P1, &BEAR_CUB)], 2).is_err());
    let s = resolve_top(&try_x(vec![bear, lions], 2).unwrap());
    assert!(s.object(angel).unwrap().tapped);
    exiled(&s, &BEAR_CUB);
    exiled(&s, &SAVANNAH_LIONS);
    let s = through_end_step(&s);
    bf(&s, P0, &BEAR_CUB);
    bf(&s, P0, &SAVANNAH_LIONS);
}

/// Whirlwind Technique: the player draws two and discards one of their
/// choice; up to two creatures are airbent.
#[test]
fn whirlwind_technique_loots_and_airbends() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[WHIRLWIND_TECHNIQUE])
        .library(P1, &[ISLAND, FOREST, PLAINS])
        .build();
    let (bear, angel) = (bf(&s, P0, &BEAR_CUB), bf(&s, P1, &SERRA_ANGEL));
    let whirl = |mut targets: Vec<Target>| {
        targets.insert(0, Target::Player(P1));
        let s = play(&s, P0, &WHIRLWIND_TECHNIQUE, targets);
        let forest = s.find_in_hand(P1, &FOREST).unwrap();
        choose(&s, P1, vec![forest])
    };
    let none = whirl(vec![]);
    assert!(none.find_in_graveyard(P1, &FOREST).is_some());
    assert_eq!(none.player(P1).hand.len(), 1);
    assert_eq!(none.permanents().count(), 2);
    let both = whirl(vec![obj(bear), obj(angel)]);
    for card in [BEAR_CUB, SERRA_ANGEL] {
        assert!(both.object(exiled(&both, &card)).unwrap().airbent);
    }
}

/// Deny Entry counters a creature spell only, and loots.
#[test]
fn deny_entry_counters_a_creature_spell() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .active_player(P1)
        .hand(P1, &[BEAR_CUB, SHOCK])
        .hand(P0, &[DENY_ENTRY, ISLAND])
        .library(P0, &[FOREST])
        .build();
    let shock = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let deny = |s: &GameState| {
        let s = act(s, GameAction::pass(P1));
        let spell = obj(spell_at(&s, 0));
        try_cast(&s, P0, &DENY_ENTRY, vec![spell], Payment::from_pool())
    };
    assert!(deny(&shock).is_err());
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let s = resolve_top(&deny(&s).unwrap());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Lost in the Spirit World: up to one creature bounced, and a Spirit that
/// can't be blocked by a non-Spirit.
#[test]
fn lost_in_the_spirit_world_bounces_and_makes_a_spirit() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LOST_IN_THE_SPIRIT_WORLD])
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let none = play(&s, P0, &LOST_IN_THE_SPIRIT_WORLD, vec![]);
    assert_eq!(tokens(&none, P0, "Spirit Token"), 1);
    let s = play(&s, P0, &LOST_IN_THE_SPIRIT_WORLD, vec![obj(bear)]);
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert_eq!(tokens(&s, P0, "Spirit Token"), 1);
}

/// Water Whip: {U}{U} and waterbend {5}; up to two creatures bounced, two
/// cards drawn.
#[test]
fn water_whip_waterbends_bounces_and_draws() {
    let with = |blue| {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, LOXODON_WARHAMMER])
            .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
            .hand(P0, &[WATER_WHIP])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Blue, blue)
            .build()
    };
    let whip = |s: &GameState| {
        let help = vec![bf(s, P0, &BEAR_CUB), bf(s, P0, &LOXODON_WARHAMMER)];
        let targets = [SERRA_ANGEL, SAVANNAH_LIONS].map(|c| obj(bf(s, P1, &c)));
        try_cast(s, P0, &WATER_WHIP, targets.to_vec(), waterbend(help))
    };
    assert!(whip(&with(4)).is_err());
    let s = resolve_top(&whip(&with(5)).unwrap());
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// `s` with P0 having `n` experience counters.
fn experienced(s: &GameState, n: u32) -> GameState {
    let mut s = s.clone();
    let counters = &mut s.player_mut(P0).counters;
    counters.insert(CounterKind::experience(), n);
    s
}

fn experience(s: &GameState) -> u32 {
    s.player(P0).counter(&CounterKind::experience())
}

/// Katara, Waterbending Master: spells you cast on an opponent's turn are
/// experience; attacking may draw that many, then discard one.
#[test]
fn katara_waterbending_master_learns_on_their_turn() {
    let scene = |active| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[KATARA_WATERBENDING_MASTER])
            .hand(P0, &[OPT])
            .mana(P0, ManaType::Blue, 1)
            .unknown_library(P0, 5)
            .build()
    };
    let mine = cast(&scene(P0), P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(mine.stack.len(), 1);
    let theirs = act(&scene(P1), GameAction::pass(P1));
    let theirs = cast(&theirs, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(experience(&resolve_top(&theirs)), 1);

    let s = Scenario::new()
        .battlefield(P0, &[KATARA_WATERBENDING_MASTER])
        .hand(P0, &[SHOCK])
        .unknown_library(P0, 5)
        .step(Step::DeclareAttackers)
        .build();
    let katara = bf(&s, P0, &KATARA_WATERBENDING_MASTER);
    let asked = resolve_top(&attack(&experienced(&s, 2), P0, &[katara], P1));
    let no = option(&asked, P0, 0);
    assert_eq!(no.player(P0).hand.len(), 1);
    let yes = option(&asked, P0, 1);
    assert_eq!(yes.player(P0).hand.len(), 3);
    let shock = yes.find_in_hand(P0, &SHOCK).unwrap();
    let yes = choose(&yes, P0, vec![shock]);
    assert_eq!(yes.player(P0).hand.len(), 2);
    assert!(yes.stack.is_empty() && yes.pending.is_none());
}

/// Wan Shi Tong, All-Knowing sees himself put into a library (603.10a),
/// but not a card put into a hand.
#[test]
fn wan_shi_tong_sees_himself_put_into_a_library() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[WAN_SHI_TONG_ALL_KNOWING, BEAR_CUB])
        .hand(P0, &[TIME_EBB, UNSUMMON])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(play(&s, P0, &UNSUMMON, vec![obj(bear)]).stack.is_empty());
    let tong = bf(&s, P0, &WAN_SHI_TONG_ALL_KNOWING);
    let s = resolve_stack(&play(&s, P0, &TIME_EBB, vec![obj(tong)]));
    assert_eq!(tokens(&s, P0, "Spirit Token"), 2);
}
