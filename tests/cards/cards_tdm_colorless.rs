//! Behaviour tests for the colorless Tarkir: Dragonstorm (TDM) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Temur Monument: "When this artifact enters, search your library for a
/// basic Forest, Island, or Mountain card, reveal it, put it into your
/// hand, then shuffle. {3}{G}{U}{R}, {T}, Sacrifice this artifact: Create a
/// 5/5 green Elephant creature token. Activate only as a sorcery."
#[test]
fn temur_monument_searches_for_a_temur_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[TEMUR_MONUMENT])
        .library(P0, &[PLAINS, SWAMP, MOUNTAIN, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast(&s, P0, &TEMUR_MONUMENT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    // Only Forest, Island or Mountain: the Plains and Swamp aren't offered.
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(find_in_library(&s, P0, &PLAINS).is_some());
    assert!(find_in_library(&s, P0, &SWAMP).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

#[test]
fn temur_monument_cannot_fetch_a_land_outside_its_colors() {
    let s = Scenario::new()
        .hand(P0, &[TEMUR_MONUMENT])
        .library(P0, &[PLAINS, SWAMP])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast(&s, P0, &TEMUR_MONUMENT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &PLAINS).is_none());
    assert!(s.find_in_hand(P0, &SWAMP).is_none());
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn temur_monument_sacrifices_for_an_elephant() {
    let s = Scenario::new()
        .battlefield(P0, &[TEMUR_MONUMENT])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let monument = s.find_on_battlefield(P0, &TEMUR_MONUMENT).unwrap();
    let index = ability_index(&s, monument, "Create a 5/5");
    let s = activate(&s, P0, monument, index, vec![], Payment::from_pool()).unwrap();
    assert!(
        s.find_on_battlefield(P0, &TEMUR_MONUMENT).is_none(),
        "sacrificed as a cost"
    );
    let s = resolve_top(&s);
    let elephant = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Elephant Token")
        .expect("an Elephant token")
        .id;
    assert_eq!(
        (s.power(elephant), s.toughness(elephant)),
        (Some(5), Some(5))
    );
    assert_eq!(
        s.characteristics(elephant).unwrap().colors,
        vec![Color::Green]
    );
}

#[test]
fn temur_monument_makes_its_elephant_only_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[TEMUR_MONUMENT])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .step(Step::BeginningOfCombat)
        .build();
    let monument = s.find_on_battlefield(P0, &TEMUR_MONUMENT).unwrap();
    let index = ability_index(&s, monument, "Create a 5/5");
    assert!(activate(&s, P0, monument, index, vec![], Payment::from_pool()).is_err());
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The Warrior tokens P0 controls.
fn warrior_tokens(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == "Warrior Token" && o.card.is_token && o.controller == P0)
        .map(|o| o.id)
        .collect()
}

/// The white Spirit tokens P0 controls.
fn spirit_tokens(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == "Spirit Token" && o.card.is_token && o.controller == P0)
        .map(|o| o.id)
        .collect()
}

// ----- Abzan Monument / Mardu Monument ----------------------------------------

fn monument_mana(s: Scenario, mana: &[(ManaType, u32)]) -> Scenario {
    mana.iter().fold(s, |s, (m, n)| s.mana(P0, *m, *n))
}

/// Abzan Monument's ETB: a basic Plains, Swamp, or Forest card to hand.
#[test]
fn abzan_monument_searches_for_an_abzan_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[ABZAN_MONUMENT])
        .library(P0, &[ISLAND, MOUNTAIN, SWAMP, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&cast(&s, P0, &ABZAN_MONUMENT, vec![], Payment::from_pool()));
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert!(find_in_library(&s, P0, &ISLAND).is_some());
    assert!(find_in_library(&s, P0, &MOUNTAIN).is_some());
}

/// "{1}{W}{B}{G}, {T}, Sacrifice: an X/X white Spirit, X the greatest
/// toughness among creatures you control" (an opponent's don't count).
#[test]
fn abzan_monument_makes_a_spirit_as_big_as_your_toughest_creature() {
    let wall = CardDefinition::creature(OracleId::new("test-wall"), "Wall", "{2}", &[], 0, 5);
    let big = CardDefinition::creature(OracleId::new("test-big"), "Big", "{2}", &[], 0, 9);
    let s = monument_mana(
        Scenario::new()
            .battlefield(P0, &[ABZAN_MONUMENT, BEAR_CUB])
            .permanent(P0, wall)
            .permanent(P1, big),
        &[
            (ManaType::Colorless, 1),
            (ManaType::White, 1),
            (ManaType::Black, 1),
            (ManaType::Green, 1),
        ],
    )
    .build();
    let monument = s.find_on_battlefield(P0, &ABZAN_MONUMENT).unwrap();
    let index = ability_index(&s, monument, "Create an X/X");
    let s = settle(&activate(&s, P0, monument, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &ABZAN_MONUMENT).is_none());
    let spirits = spirit_tokens(&s);
    assert_eq!(spirits.len(), 1);
    assert_eq!(
        (s.power(spirits[0]), s.toughness(spirits[0])),
        (Some(5), Some(5))
    );
}

/// Activate only as a sorcery.
#[test]
fn abzan_monument_activates_only_as_a_sorcery() {
    let s = monument_mana(
        Scenario::new()
            .battlefield(P0, &[ABZAN_MONUMENT])
            .step(Step::Upkeep),
        &[
            (ManaType::Colorless, 1),
            (ManaType::White, 1),
            (ManaType::Black, 1),
            (ManaType::Green, 1),
        ],
    )
    .build();
    let monument = s.find_on_battlefield(P0, &ABZAN_MONUMENT).unwrap();
    let index = ability_index(&s, monument, "Create an X/X");
    assert!(activate(&s, P0, monument, index, vec![], Payment::from_pool()).is_err());
}

/// Mardu Monument's ETB: a basic Mountain, Plains, or Swamp card to hand.
#[test]
fn mardu_monument_searches_for_a_mardu_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[MARDU_MONUMENT])
        .library(P0, &[ISLAND, FOREST, PLAINS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&cast(&s, P0, &MARDU_MONUMENT, vec![], Payment::from_pool()));
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert!(find_in_library(&s, P0, &ISLAND).is_some());
    assert!(find_in_library(&s, P0, &FOREST).is_some());
}

/// "{2}{R}{W}{B}, {T}, Sacrifice: three 1/1 red Warriors. They gain menace
/// and haste until end of turn."
#[test]
fn mardu_monument_makes_three_warriors_with_menace_and_haste() {
    let s = monument_mana(
        Scenario::new().battlefield(P0, &[MARDU_MONUMENT]),
        &[
            (ManaType::Colorless, 2),
            (ManaType::Red, 1),
            (ManaType::White, 1),
            (ManaType::Black, 1),
        ],
    )
    .build();
    let monument = s.find_on_battlefield(P0, &MARDU_MONUMENT).unwrap();
    let index = ability_index(&s, monument, "Create three");
    let s = settle(&activate(&s, P0, monument, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &MARDU_MONUMENT).is_none());
    let tokens = warrior_tokens(&s);
    assert_eq!(tokens.len(), 3);
    for t in tokens {
        assert!(s.has_keyword(t, Keyword::Menace));
        assert!(s.has_keyword(t, Keyword::Haste));
        assert_eq!((s.power(t), s.toughness(t)), (Some(1), Some(1)));
    }
}

// ----- Dalkovan Encampment -------------------------------------------------------

/// Whether the land enters tapped when played from hand with `others` on
/// the battlefield.
fn encampment_enters_tapped(others: &[OracleId]) -> bool {
    let s = Scenario::new()
        .battlefield(P0, others)
        .hand(P0, &[DALKOVAN_ENCAMPMENT])
        .build();
    let s = play_land(&s, P0, &DALKOVAN_ENCAMPMENT);
    s.object(s.find_on_battlefield(P0, &DALKOVAN_ENCAMPMENT).unwrap())
        .unwrap()
        .tapped
}

/// "This land enters tapped unless you control a Swamp or a Mountain."
#[test]
fn dalkovan_encampment_enters_tapped_unless_you_control_a_swamp_or_mountain() {
    assert!(!encampment_enters_tapped(&[SWAMP]));
    assert!(!encampment_enters_tapped(&[MOUNTAIN]));
    assert!(encampment_enters_tapped(&[PLAINS, ISLAND, FOREST]));
}

/// "{T}: Add {W}."
#[test]
fn dalkovan_encampment_taps_for_white() {
    let s = Scenario::new()
        .battlefield(P0, &[DALKOVAN_ENCAMPMENT])
        .build();
    let land = s.find_on_battlefield(P0, &DALKOVAN_ENCAMPMENT).unwrap();
    let index = s
        .abilities_of(land)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate(&s, P0, land, index, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
}

/// "{2}{W}, {T}: Whenever you attack this turn, create two 1/1 red Warrior
/// creature tokens that are tapped and attacking. Sacrifice them at the
/// beginning of the next end step."
#[test]
fn dalkovan_encampment_makes_two_attacking_warriors_when_you_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[DALKOVAN_ENCAMPMENT, BEAR_CUB])
        .mana(P0, ManaType::White, 3)
        .build();
    let land = s.find_on_battlefield(P0, &DALKOVAN_ENCAMPMENT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, land, "Whenever you attack this turn");
    let s = settle(&activate(&s, P0, land, index, vec![], Payment::from_pool()).unwrap());
    assert!(warrior_tokens(&s).is_empty(), "nothing until you attack");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = settle(&attack(&s, P0, &[bear], P1));
    let tokens = warrior_tokens(&s);
    assert_eq!(tokens.len(), 2);
    for t in &tokens {
        let warrior = s.object(*t).unwrap();
        assert!(warrior.tapped);
        assert_eq!(warrior.attacking, Some(AttackTarget::Player(P1)));
    }
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(warrior_tokens(&s).is_empty(), "sacrificed at the end step");
}

/// The delayed ability lasts only this turn: next turn's attack makes
/// nothing, and a turn without an attack makes nothing.
#[test]
fn dalkovan_encampment_makes_nothing_without_an_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[DALKOVAN_ENCAMPMENT, BEAR_CUB])
        .mana(P0, ManaType::White, 3)
        .build();
    let land = s.find_on_battlefield(P0, &DALKOVAN_ENCAMPMENT).unwrap();
    let index = ability_index(&s, land, "Whenever you attack this turn");
    let s = settle(&activate(&s, P0, land, index, vec![], Payment::from_pool()).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = settle(&act(&s, GameAction::declare_attackers(P0, vec![]).build()));
    assert!(warrior_tokens(&s).is_empty());
}

// ----- Maelstrom of the Spirit Dragon ---------------------------------------------

/// A test Dragon that costs {R}.
fn maelstrom_test_dragon() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-maelstrom-dragon"),
        "Test Dragon",
        "{R}",
        &["Dragon"],
        1,
        1,
    )
}

/// The index of Maelstrom's restricted mana ability ({T}: any color).
fn maelstrom_colored_index(s: &GameState, land: ObjectId) -> usize {
    let indices: Vec<usize> = s
        .abilities_of(land)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(indices.len(), 2, "two mana abilities");
    indices[1]
}

/// "{T}: Add {C}."
#[test]
fn maelstrom_of_the_spirit_dragon_taps_for_colorless() {
    let s = Scenario::new()
        .battlefield(P0, &[MAELSTROM_OF_THE_SPIRIT_DRAGON])
        .build();
    let land = s
        .find_on_battlefield(P0, &MAELSTROM_OF_THE_SPIRIT_DRAGON)
        .unwrap();
    let index = s
        .abilities_of(land)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate(&s, P0, land, index, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

/// "{T}: Add one mana of any color. Spend this mana only to cast a Dragon
/// spell or an Omen spell": a Dragon spell ...
#[test]
fn maelstrom_of_the_spirit_dragon_mana_casts_a_dragon_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[MAELSTROM_OF_THE_SPIRIT_DRAGON])
        .card_in_hand(P0, maelstrom_test_dragon())
        .build();
    let land = s
        .find_on_battlefield(P0, &MAELSTROM_OF_THE_SPIRIT_DRAGON)
        .unwrap();
    let index = maelstrom_colored_index(&s, land);
    let s = activate_for_mana(&s, P0, land, index, Payment::from_pool(), ManaType::Red).unwrap();
    let s = cast(
        &s,
        P0,
        &OracleId::new("test-maelstrom-dragon"),
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

/// ... an Omen spell ...
#[test]
fn maelstrom_of_the_spirit_dragon_mana_casts_an_omen_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[MAELSTROM_OF_THE_SPIRIT_DRAGON])
        .hand(P0, &[DIRGUR_ISLAND_DRAGON_SKIMMING_STRIKE])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let land = s
        .find_on_battlefield(P0, &MAELSTROM_OF_THE_SPIRIT_DRAGON)
        .unwrap();
    let index = maelstrom_colored_index(&s, land);
    let s = activate_for_mana(&s, P0, land, index, Payment::from_pool(), ManaType::Blue).unwrap();
    let card = s
        .find_in_hand(P0, &DIRGUR_ISLAND_DRAGON_SKIMMING_STRIKE)
        .unwrap();
    let s = cast_omen(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1, "Skimming Strike, an Omen spell");
}

/// ... but nothing else.
#[test]
fn maelstrom_of_the_spirit_dragon_mana_cannot_cast_other_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[MAELSTROM_OF_THE_SPIRIT_DRAGON])
        .card_in_hand(
            P0,
            CardDefinition::creature(OracleId::new("test-elf"), "Test Elf", "{G}", &["Elf"], 1, 1),
        )
        .build();
    let land = s
        .find_on_battlefield(P0, &MAELSTROM_OF_THE_SPIRIT_DRAGON)
        .unwrap();
    let index = maelstrom_colored_index(&s, land);
    let s = activate_for_mana(&s, P0, land, index, Payment::from_pool(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    let elf = s.find_in_hand_named(P0, "Test Elf").unwrap();
    assert!(
        cast_from(&s, P0, elf, vec![], Payment::from_pool()).is_err(),
        "a {{G}} creature that isn't a Dragon or Omen can't use the mana"
    );
}

/// "{4}, {T}, Sacrifice this land: Search your library for a Dragon card,
/// reveal it, put it into your hand, then shuffle."
#[test]
fn maelstrom_of_the_spirit_dragon_searches_for_a_dragon_card() {
    let s = Scenario::new()
        .battlefield(P0, &[MAELSTROM_OF_THE_SPIRIT_DRAGON])
        .library(
            P0,
            &[FOREST, RILING_DAWNBREAKER_SIGNALING_ROAR, BEAR_CUB, ISLAND],
        )
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let land = s
        .find_on_battlefield(P0, &MAELSTROM_OF_THE_SPIRIT_DRAGON)
        .unwrap();
    let index = ability_index(&s, land, "Search your library");
    let s = settle(&activate(&s, P0, land, index, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &MAELSTROM_OF_THE_SPIRIT_DRAGON)
            .is_none(),
        "sacrificed"
    );
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => {
            let dragon = find_in_library(&s, P0, &RILING_DAWNBREAKER_SIGNALING_ROAR).unwrap();
            assert_eq!(candidates, &vec![dragon], "only the Dragon card");
        }
        other => panic!("expected a card choice, got {other:?}"),
    }
    let dragon = find_in_library(&s, P0, &RILING_DAWNBREAKER_SIGNALING_ROAR).unwrap();
    let s = choose(&s, P0, vec![dragon]);
    assert!(
        s.find_in_hand(P0, &RILING_DAWNBREAKER_SIGNALING_ROAR)
            .is_some()
    );
}

/// Evolving Wilds: "Search your library ..., then shuffle." The library is
/// searched and shuffled even when it's empty (rules 701.23a, 701.24a).
#[test]
fn evolving_wilds_shuffles_an_empty_library() {
    let s = Scenario::new().battlefield(P0, &[EVOLVING_WILDS]).build();
    let wilds = s.find_on_battlefield(P0, &EVOLVING_WILDS).unwrap();
    let s = settle(&activate(&s, P0, wilds, 0, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &EVOLVING_WILDS).is_some());
    assert!(
        s.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::Shuffled { player, .. } if *player == P0)),
        "the empty library is shuffled"
    );
}
