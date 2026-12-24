//! Behaviour tests for the Commander Legends: Battle for Baldur's Gate
//! (CLB) colorless cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::mechanics::dungeon::UNDERCITY;
use mtg_engine::*;

/// How many tokens named `name` the player controls.
fn number_of(s: &GameState, player: PlayerId, name: &str) -> usize {
    let name = format!("{name} Token");
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .count()
}

fn counters(s: &GameState, id: ObjectId, name: &str) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::Named(name.into()))
        .copied()
        .unwrap_or(0)
}

/// The game's next d20 rolls come up `naturals`.
fn rigged(s: &GameState, naturals: &[u64]) -> GameState {
    let seed = (0..200_000u64)
        .find(|seed| {
            let mut r = mtg_engine::rng::Rng::new(*seed);
            naturals.iter().all(|n| r.below(20) + 1 == *n)
        })
        .expect("a seed");
    let mut s = s.clone();
    s.rng = mtg_engine::rng::Rng::new(seed);
    s
}

fn completed_dungeon(s: &GameState) -> GameState {
    let mut s = s.clone();
    s.player_mut(P0).completed_dungeons.push(UNDERCITY);
    s
}

/// The index of `id`'s first mana ability.
fn mana_index(s: &GameState, id: ObjectId) -> usize {
    s.ability_list(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap()
}

/// Bronze Walrus: scry 2 as it enters, then one mana of any color.
#[test]
fn bronze_walrus_scries_and_makes_mana() {
    let s = Scenario::new()
        .hand(P0, &[BRONZE_WALRUS])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&play(&s, P0, &BRONZE_WALRUS, vec![]));
    assert_eq!(s.player(P0).library.len(), 3);
    assert!(s.pending.is_some(), "a scry");
    let mut s = keep_all(&s);
    let walrus = bf(&s, P0, &BRONZE_WALRUS);
    s.object_mut(walrus).unwrap().summoning_sick = false;
    for kind in ManaType::ALL.into_iter().take(5) {
        let i = mana_index(&s, walrus);
        let made = activate_for_mana(&s, P0, walrus, i, Payment::default(), kind).unwrap();
        assert_eq!(made.player(P0).mana_pool.get(kind), 1);
    }
}

/// Campfire: {1}, {T}: 2 life. {2}, {T}, exile it: commanders of yours in
/// your graveyard to your hand, the rest of it into your library; as no
/// card is a commander, the whole graveyard. An opponent's stays.
#[test]
fn campfire_gains_life_then_shuffles_the_graveyard_away() {
    let position = |card: CardDefinition| {
        Scenario::new()
            .permanent(P0, card)
            .graveyard(P0, &[BEAR_CUB, FOREST])
            .graveyard(P1, &[BEAR_CUB])
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let use_it = |s: &GameState, text: &str| {
        let id = s.find_on_battlefield_named(P0, "Campfire").unwrap();
        let i = ability_index(s, id, text);
        resolve_top(&activate(s, P0, id, i, vec![], Payment::from_pool()).unwrap())
    };
    let card = registry::card(&CAMPFIRE).unwrap();
    let s = position(card);
    assert_eq!(use_it(&s, "gain 2 life").player(P0).life, 22);
    let after = use_it(&s, "Exile this artifact");
    assert!(after.player(P0).hand.is_empty());
    assert!(after.player(P0).graveyard.is_empty());
    assert_eq!(after.player(P0).library.len(), 2);
    assert_eq!(after.player(P1).graveyard.len(), 1);
    assert_eq!(exiled(&after, &CAMPFIRE), after.exile[0]);
    // Were every card a commander, they'd all go to hand.
    let after = use_it(&position(with_commanders(&CAMPFIRE)), "Exile this artifact");
    assert_eq!(after.player(P0).hand.len(), 2);
    assert!(after.player(P0).library.is_empty());
}

/// Clockwork Fox: leaving the battlefield any way, two cards for you and one
/// for the opponent. Decanter of Endless Water: no discard to hand size.
#[test]
fn clockwork_fox_draws_on_leaving_and_decanter_keeps_the_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[CLOCKWORK_FOX])
        .hand(P0, &[UNSUMMON])
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let fox = bf(&s, P0, &CLOCKWORK_FOX);
    let s = resolve_stack(&play(&s, P0, &UNSUMMON, vec![Target::Object(fox)]));
    assert_eq!(s.player(P0).hand.len(), 3, "the Fox and two cards");
    assert_eq!(s.player(P1).hand.len(), 1);

    for (cards, kept) in [(vec![DECANTER_OF_ENDLESS_WATER], 9), (vec![], 7)] {
        let s = Scenario::new()
            .turn(3)
            .battlefield(P0, &cards)
            .unknown_hand(P0, 9)
            .unknown_library(P1, 5)
            .step(Step::End)
            .build();
        let s = resolve_top(&s);
        let discards = matches!(s.pending, Some(Decision::Discard { .. }));
        assert_eq!(discards, kept == 7);
        assert_eq!(s.player(P0).hand.len(), 9);
    }
}

/// Dire Mimic: {3}: a 5/5 Shapeshifter artifact creature, no longer another
/// creature type but still a Treasure, until end of turn; {T}, sacrifice it:
/// one mana of any color.
#[test]
fn dire_mimic_is_a_treasure_and_a_shapeshifter() {
    let s = Scenario::new()
        .battlefield(P0, &[DIRE_MIMIC])
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P1, 5)
        .build();
    let mimic = bf(&s, P0, &DIRE_MIMIC);
    let animated =
        resolve_top(&use_ability(&s, P0, &DIRE_MIMIC, "becomes a Shapeshifter", vec![]).unwrap());
    assert_eq!(pt(&animated, mimic), (5, 5));
    let c = animated.characteristics(mimic).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert!(c.has_subtype("Shapeshifter") && c.has_subtype("Treasure"));
    let later = advance_until(&animated, |s| s.turn.active_player == P1);
    assert!(!later.is_creature(mimic));
    let i = mana_index(&s, mimic);
    let s = activate_for_mana(&s, P0, mimic, i, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(s.object(mimic).is_none() || !s.object(mimic).unwrap().is_on_battlefield());
}

/// Drillworks Mole: a counter on itself, and on up to one target commander
/// creature you control. No creature is one.
#[test]
fn drillworks_mole_grows_itself_and_a_commander() {
    let position = |card: CardDefinition| {
        Scenario::new()
            .permanent(P0, card)
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB])
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let drill = |s: &GameState, targets: Vec<Target>| {
        let mole = s.find_on_battlefield_named(P0, "Drillworks Mole").unwrap();
        let i = ability_index(s, mole, "+1/+1 counter");
        let s = activate(s, P0, mole, i, targets, Payment::from_pool())?;
        Ok::<_, InvalidAction>((resolve_top(&s), mole))
    };
    let s = position(registry::card(&DRILLWORKS_MOLE).unwrap());
    let bear = Target::Object(bf(&s, P0, &BEAR_CUB));
    assert!(drill(&s, vec![bear]).is_err(), "not a commander");
    let (after, mole) = drill(&s, vec![Target::Unchosen]).unwrap();
    assert_eq!(pt(&after, mole), (2, 2));

    let s = position(with_commanders(&DRILLWORKS_MOLE));
    let theirs = Target::Object(bf(&s, P1, &BEAR_CUB));
    assert!(drill(&s, vec![theirs]).is_err());
    let bear = bf(&s, P0, &BEAR_CUB);
    let (after, mole) = drill(&s, vec![Target::Object(bear)]).unwrap();
    assert_eq!((pt(&after, mole), pt(&after, bear)), ((2, 2), (3, 3)));
}

/// Dungeoneer's Pack: enters tapped; the initiative, 3 life, a card and a
/// Treasure, only as a sorcery.
#[test]
fn dungeoneers_pack_gives_all_four() {
    let s = Scenario::new()
        .hand(P0, &[DUNGEONEERS_PACK])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = play(&s, P0, &DUNGEONEERS_PACK, vec![]);
    assert!(s.object(bf(&s, P0, &DUNGEONEERS_PACK)).unwrap().tapped);

    let position = |active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[DUNGEONEERS_PACK])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = position(P0);
    let s = resolve_top(&use_ability(&s, P0, &DUNGEONEERS_PACK, "initiative", vec![]).unwrap());
    assert_eq!(s.initiative, Some(P0));
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (23, 1));
    assert_eq!(number_of(&s, P0, "Treasure"), 1);
    let s = act(&position(P1), GameAction::pass(P1));
    assert!(use_ability(&s, P0, &DUNGEONEERS_PACK, "initiative", vec![]).is_err());
}

/// Faceless One: no color is chosen, as it's nobody's commander: colorless.
/// With a color chosen, it's that color.
#[test]
fn faceless_one_is_the_chosen_color() {
    let mut s = Scenario::new().battlefield(P0, &[FACELESS_ONE]).build();
    let id = bf(&s, P0, &FACELESS_ONE);
    let c = s.characteristics(id).unwrap();
    assert!(c.colors.is_empty());
    assert!(c.has_type(CardType::Enchantment) && c.has_subtype("Background"));
    s.object_mut(id).unwrap().chosen_color = Some(Color::Red);
    assert_eq!(s.characteristics(id).unwrap().colors, vec![Color::Red]);
}

/// Fraying Line at the opponent's upkeep: they pay {2} and rope a creature of
/// theirs, or it and every creature without a rope are exiled and the
/// ropes come off.
#[test]
fn fraying_line_each_player_ropes_a_creature_or_it_frays() {
    let rope = CounterKind::Named("rope".into());
    let setup = Scenario::new()
        .battlefield(P0, &[FRAYING_LINE, BEAR_CUB])
        .counters(P0, &BEAR_CUB, rope, 1)
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES, FOREST, ISLAND]);
    let s = resolve_top(&at_upkeep_of(setup, P1));
    let (cub, bears) = (bf(&s, P0, &BEAR_CUB), bf(&s, P1, &GRIZZLY_BEARS));
    let lands = [bf(&s, P1, &FOREST), bf(&s, P1, &ISLAND)];

    let paid = pay(&s, P1, Some(Payment::tap(&lands)));
    let refused = apply(
        &paid,
        GameAction::ChooseObjects {
            player: P1,
            objects: vec![cub],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "a creature they control");
    let paid = choose(&paid, P1, vec![bears]);
    assert_eq!(counters(&paid, bears, "rope"), 1);
    assert_eq!(counters(&paid, cub, "rope"), 1);
    assert!(paid.find_on_battlefield(P0, &FRAYING_LINE).is_some());

    let frayed = pay(&s, P1, None);
    assert!(frayed.find_on_battlefield(P0, &FRAYING_LINE).is_none());
    assert!(frayed.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(frayed.exile.len(), 3);
    assert_eq!(counters(&frayed, bf(&frayed, P0, &BEAR_CUB), "rope"), 0);
}

/// Fraying Line: entering, a rope counter on target creature you control.
#[test]
fn fraying_line_ropes_your_creature_as_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[FRAYING_LINE])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = play(&s, P0, &FRAYING_LINE, vec![]);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(counters(&s, cub, "rope"), 1);
}

/// Iron Mastiff: a d20 for the player attacked: 1-9 its power to you, 10-19
/// to defending player, 20 to each opponent. Its power as it resolves.
#[test]
fn iron_mastiff_rolls_for_who_it_hurts() {
    let position = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[IRON_MASTIFF])
        .build();
    let mastiff = bf(&position, P0, &IRON_MASTIFF);
    for (roll, mine, theirs) in [
        (1, 16, 20),
        (9, 16, 20),
        (10, 20, 16),
        (19, 20, 16),
        (20, 20, 16),
    ] {
        let s = attack(&position, P0, &[mastiff], P1);
        let s = resolve_top(&rigged(&s, &[roll]));
        assert_eq!(
            (s.player(P0).life, s.player(P1).life),
            (mine, theirs),
            "rolled {roll}"
        );
    }
}

/// Iron Mastiff attacking a planeswalker: no player is being attacked, so
/// there's no roll; if another creature attacks the player, there is.
#[test]
fn iron_mastiff_rolls_only_for_players_attacked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[IRON_MASTIFF, BEAR_CUB])
        .battlefield(P1, &[CHANDRA_PYROMASTER])
        .build();
    let (mastiff, bear) = (bf(&s, P0, &IRON_MASTIFF), bf(&s, P0, &BEAR_CUB));
    let chandra = AttackTarget::Planeswalker(bf(&s, P1, &CHANDRA_PYROMASTER));
    let declare = |attacks: Vec<(ObjectId, AttackTarget)>| {
        let attacks = attacks
            .into_iter()
            .map(|(attacker, target)| AttackDeclaration { attacker, target })
            .collect();
        let s = act(&s, GameAction::declare_attackers(P0, attacks).build());
        let s = resolve_top(&rigged(&s, &[15]));
        (s.player(P0).life, s.player(P1).life)
    };
    assert_eq!(declare(vec![(mastiff, chandra)]), (20, 20));
    let both = vec![(mastiff, chandra), (bear, AttackTarget::Player(P1))];
    assert_eq!(declare(both), (20, 16));
}

/// Lantern of Revealing: a land on top may enter tapped; whatever isn't put
/// onto the battlefield may go to the bottom.
#[test]
fn lantern_of_revealing_lands_or_bottoms_the_top_card() {
    let look = |top: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[LANTERN_OF_REVEALING])
            .library(P0, &[top, ISLAND])
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let first = s.player(P0).library[0];
        let s =
            resolve_top(&use_ability(&s, P0, &LANTERN_OF_REVEALING, "top card", vec![]).unwrap());
        (s, first)
    };
    let (s, forest) = look(FOREST);
    let landed = choose(&s, P0, vec![forest]);
    assert!(landed.pending.is_none(), "it was put onto the battlefield");
    assert!(landed.object(bf(&landed, P0, &FOREST)).unwrap().tapped);
    let declined = choose(&s, P0, vec![]);
    let bottomed = choose(&declined, P0, vec![forest]);
    assert_eq!(bottomed.player(P0).library.last(), Some(&forest));
    let kept = choose(&declined, P0, vec![]);
    assert_eq!(kept.player(P0).library.first(), Some(&forest));

    let (s, bear) = look(BEAR_CUB);
    // A nonland card: only the bottom is offered.
    let s = choose(&s, P0, vec![bear]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library.last(), Some(&bear));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

/// Marching Duodrone: each player creates a Treasure as it attacks.
#[test]
fn marching_duodrone_gives_each_player_a_treasure() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MARCHING_DUODRONE])
        .build();
    let s = resolve_top(&attack(&s, P0, &[bf(&s, P0, &MARCHING_DUODRONE)], P1));
    assert_eq!(number_of(&s, P0, "Treasure"), 1);
    assert_eq!(number_of(&s, P1, "Treasure"), 1);
}

/// Marut: a Treasure for each mana from a Treasure spent to cast it; none
/// spent, no trigger.
#[test]
fn marut_gives_back_its_treasure_mana() {
    for treasures in [0, 2] {
        let rings = 4 - treasures as usize / 2;
        let mut s = Scenario::new()
            .hand(P0, &[MARUT])
            .battlefield(P0, &vec![SOL_RING; rings]);
        for _ in 0..treasures {
            s = s.permanent(
                P0,
                registry::token(&mtg_engine::cards::token_ids::TREASURE).unwrap(),
            );
        }
        let mut s = s.build();
        for id in s.permanents_controlled_by(P0) {
            let i = mana_index(&s, id);
            let treasure = s.object(id).unwrap().card.name == "Treasure Token";
            if treasure {
                s = activate_for_mana(&s, P0, id, i, Payment::default(), ManaType::Red).unwrap();
            } else {
                s = activate(&s, P0, id, i, vec![], Payment::default()).unwrap();
            }
        }
        assert_eq!(s.player(P0).mana_pool.total(), 8);
        let s = resolve_stack(&play(&s, P0, &MARUT, vec![]));
        assert_eq!(number_of(&s, P0, "Treasure"), treasures as usize);
    }
}

/// Mighty Servant of Leuk-o: crewed first this turn by exactly two
/// creatures, it draws two on combat damage; by one or three, or by two the
/// second time, it doesn't.
#[test]
fn mighty_servant_of_leuk_o_wants_exactly_two_drivers() {
    let position = Scenario::new()
        .battlefield(P0, &[MIGHTY_SERVANT_OF_LEUK_O])
        .permanent(P0, driver("Four", 4))
        .permanent(P0, driver("Two", 2))
        .permanent(P0, driver("Deuce", 2))
        .permanent(P0, driver("Zero", 0))
        .unknown_library(P0, 9)
        .build();
    let servant = bf(&position, P0, &MIGHTY_SERVANT_OF_LEUK_O);
    let crew = |s: &GameState, names: &[&str]| {
        let by: Vec<ObjectId> = names
            .iter()
            .map(|n| s.find_on_battlefield_named(P0, n).unwrap())
            .collect();
        let i = ability_index(s, servant, "Crew 4");
        resolve_stack(&activate(s, P0, servant, i, vec![], tapping(&by)).unwrap())
    };
    let drawn = |s: &GameState| {
        let s = resolve_stack(&hit_unblocked(s, servant));
        assert_eq!(s.player(P1).life, 14);
        s.player(P0).hand.len()
    };
    assert_eq!(drawn(&crew(&position, &["Two", "Deuce"])), 2);
    assert_eq!(drawn(&crew(&position, &["Four"])), 0);
    assert_eq!(drawn(&crew(&position, &["Two", "Deuce", "Zero"])), 0);
    let twice = crew(&crew(&position, &["Four"]), &["Two", "Deuce"]);
    assert_eq!(drawn(&twice), 0);
}

fn driver(name: &str, power: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        &[],
        power,
        3,
    )
}

/// Mighty Servant of Leuk-o: ward: the opponent discards a card or their
/// spell is countered.
#[test]
fn mighty_servant_of_leuk_o_wards_with_a_discard() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MIGHTY_SERVANT_OF_LEUK_O])
        .hand(P1, &[SMASH_TO_SMITHEREENS, FOREST])
        .mana(P1, ManaType::Red, 2)
        .build();
    let servant = bf(&s, P0, &MIGHTY_SERVANT_OF_LEUK_O);
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let target = vec![Target::Object(servant)];
    let s = cast(&s, P1, &SMASH_TO_SMITHEREENS, target, Payment::from_pool());
    let s = resolve_top(&s);
    let countered = resolve_stack(&choose(&s, P1, vec![]));
    assert_eq!(countered.player(P1).hand, vec![forest]);
    assert_eq!(countered.player(P0).life, 20);
    let s = resolve_stack(&choose(&s, P1, vec![forest]));
    assert!(s.player(P1).hand.is_empty());
    assert!(s.find_in_graveyard(P0, &MIGHTY_SERVANT_OF_LEUK_O).is_some());
    assert_eq!(s.player(P0).life, 17);
}

/// Mirror of Life Trapping: a creature that was cast is exiled, and the
/// permanent card exiled before comes back under its owner's control; the
/// returning creature wasn't cast, so it stays. One put onto the battlefield
/// uncast, or a token, isn't exiled.
#[test]
fn mirror_of_life_trapping_trades_one_creature_for_the_last() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MIRROR_OF_LIFE_TRAPPING])
        .hand(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let s = resolve_stack(&play(&s, P0, &BEAR_CUB, vec![]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    exiled(&s, &BEAR_CUB);
    let s = resolve_stack(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    exiled(&s, &GRIZZLY_BEARS);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.exile.len(), 1);
}

/// Mirror of Life Trapping: an opponent's creature returns to them; if the
/// new creature has left the battlefield before the ability resolves, it
/// isn't exiled, but the others still return.
#[test]
fn mirror_of_life_trapping_returns_to_owners_whatever_happens() {
    let s = plenty(plenty(Scenario::new(), P1), P0)
        .active_player(P1)
        .battlefield(P0, &[MIRROR_OF_LIFE_TRAPPING])
        .hand(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let s = resolve_stack(&play(&s, P1, &BEAR_CUB, vec![]));
    let s = play(&s, P1, &GRIZZLY_BEARS, vec![]);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.exile.is_empty());
}

/// Multiclass Baldric: a keyword for each class you control (whichever
/// creature has it), and no damage to the equipped creature with a full
/// party.
#[test]
fn multiclass_baldric_reads_your_party() {
    let member = |class: &str| {
        CardDefinition::creature(
            OracleId::new(format!("test-{class}")),
            class,
            "{0}",
            &[class],
            1,
            1,
        )
    };
    let keywords = [
        ("Cleric", Keyword::Lifelink),
        ("Rogue", Keyword::Deathtouch),
        ("Warrior", Keyword::Haste),
        ("Wizard", Keyword::Flying),
    ];
    let position = |classes: &[&str]| {
        let mut s = Scenario::new()
            .attached(P0, &MULTICLASS_BALDRIC, P0, &BEAR_CUB)
            .battlefield(P0, &[BEAR_CUB])
            .permanent(P1, member("Cleric"))
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1);
        for class in classes {
            s = s.permanent(P0, member(class));
        }
        s.build()
    };
    let equipped = |s: &GameState| {
        let baldric = bf(s, P0, &MULTICLASS_BALDRIC);
        s.object(baldric).unwrap().attached_to.unwrap()
    };
    for (class, _) in keywords {
        let s = position(&[class]);
        let bear = equipped(&s);
        for (of, keyword) in keywords {
            assert_eq!(s.has_keyword(bear, keyword), of == class, "{class}: {of}");
        }
    }
    let bolted = |classes: &[&str]| {
        let s = position(classes);
        let bear = equipped(&s);
        let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(bear)]);
        s.object(bear).is_some_and(|o| o.is_on_battlefield())
    };
    assert!(!bolted(&["Cleric", "Rogue", "Warrior"]));
    assert!(bolted(&["Cleric", "Rogue", "Warrior", "Wizard"]));
}

/// Nautiloid Ship: exiles target player's graveyard; on combat damage, one
/// of the creature cards it exiled may enter under your control (not a card
/// exiled some other way, nor a noncreature card).
#[test]
fn nautiloid_ship_crews_from_the_graveyard_it_took() {
    let s = plenty(Scenario::new(), P0)
        .turn(2)
        .hand(P0, &[NAUTILOID_SHIP])
        .battlefield(P0, &[HILL_GIANT])
        .graveyard(P1, &[BEAR_CUB, FOREST])
        .graveyard(P0, &[LLANOWAR_ELVES])
        .exile(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = play(&s, P0, &NAUTILOID_SHIP, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 1);
    // Next turn, crewed, it connects.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 2 && s.turn.step == Step::PrecombatMain
    });
    let ship = bf(&s, P0, &NAUTILOID_SHIP);
    let giant = bf(&s, P0, &HILL_GIANT);
    let i = ability_index(&s, ship, "Crew 3");
    let s = resolve_top(&activate(&s, P0, ship, i, vec![], tapping(&[giant])).unwrap());
    let s = resolve_top(&hit_unblocked(&s, ship));
    let cub = exiled(&s, &BEAR_CUB);
    let pick = |id: ObjectId| {
        let objects = vec![id];
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(exiled(&s, &GRIZZLY_BEARS)).is_err());
    assert!(pick(exiled(&s, &FOREST)).is_err());
    let taken = pick(cub).unwrap();
    assert!(taken.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

/// Navigation Orb: up to two basic lands and/or Gates, revealed: one enters
/// tapped, the other goes to hand; a lone one enters. A nonbasic land that
/// isn't a Gate can't be found.
#[test]
fn navigation_orb_finds_basics_and_gates() {
    let s = Scenario::new()
        .battlefield(P0, &[NAVIGATION_ORB])
        .library(P0, &[FOREST, SEA_GATE, STEAM_VENTS, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let find = |s: &GameState, card: &OracleId| find_in_library(s, P0, card).unwrap();
    let s = resolve_top(&use_ability(&s, P0, &NAVIGATION_ORB, "Search", vec![]).unwrap());
    let pick = |ids: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: ids,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(vec![find(&s, &STEAM_VENTS)]).is_err());
    let (forest, gate) = (find(&s, &FOREST), find(&s, &SEA_GATE));
    let both = pick(vec![forest, gate]).unwrap();
    assert!(log_names(&both, P1, "Sea Gate") && log_names(&both, P1, "Forest"));
    let both = choose(&both, P0, vec![forest]);
    assert!(both.object(bf(&both, P0, &FOREST)).unwrap().tapped);
    assert!(both.find_in_hand(P0, &SEA_GATE).is_some());
    assert_eq!(both.player(P0).library.len(), 2);
    let one = pick(vec![forest]).unwrap();
    assert!(one.pending.is_none());
    assert!(one.object(bf(&one, P0, &FOREST)).unwrap().tapped);
    assert!(one.player(P0).hand.is_empty());
}

/// Nimblewright Schematic (a Construct) and Prized Statue (a Treasure): one
/// as it enters, another as it's put into a graveyard from the battlefield.
#[test]
fn schematic_and_statue_make_a_token_coming_and_going() {
    for (card, token) in [
        (NIMBLEWRIGHT_SCHEMATIC, "Construct"),
        (PRIZED_STATUE, "Treasure"),
    ] {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[card.clone(), SHATTER])
            .build();
        let s = resolve_stack(&play(&s, P0, &card, vec![]));
        assert_eq!(number_of(&s, P0, token), 1);
        let it = bf(&s, P0, &card);
        let s = resolve_stack(&play(&s, P0, &SHATTER, vec![Target::Object(it)]));
        assert_eq!(number_of(&s, P0, token), 2);
    }
}

/// Noble's Purse: enters tapped with three coins; each coin a Treasure.
#[test]
fn nobles_purse_spends_three_coins() {
    let s = Scenario::new()
        .hand(P0, &[NOBLES_PURSE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let mut s = play(&s, P0, &NOBLES_PURSE, vec![]);
    let purse = bf(&s, P0, &NOBLES_PURSE);
    assert!(s.object(purse).unwrap().tapped);
    for left in [2, 1, 0] {
        s.object_mut(purse).unwrap().tapped = false;
        s = resolve_top(&use_ability(&s, P0, &NOBLES_PURSE, "Treasure", vec![]).unwrap());
        assert_eq!(counters(&s, purse, "coin"), left);
    }
    assert_eq!(number_of(&s, P0, "Treasure"), 3);
    s.object_mut(purse).unwrap().tapped = false;
    assert!(use_ability(&s, P0, &NOBLES_PURSE, "Treasure", vec![]).is_err());
}

/// Patriar's Seal: untaps a legendary creature you control, nothing else.
#[test]
fn patriars_seal_untaps_your_legend() {
    let s = Scenario::new()
        .battlefield(P0, &[PATRIARS_SEAL])
        .battlefield_tapped(P0, &[KORLESSA_SCALE_SINGER, BEAR_CUB])
        .battlefield_tapped(P1, &[NALIA_DEARNISE])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let untap = |id| use_ability(&s, P0, &PATRIARS_SEAL, "Untap", vec![Target::Object(id)]);
    assert!(untap(bf(&s, P0, &BEAR_CUB)).is_err());
    assert!(untap(bf(&s, P1, &NALIA_DEARNISE)).is_err());
    let legend = bf(&s, P0, &KORLESSA_SCALE_SINGER);
    let s = resolve_top(&untap(legend).unwrap());
    assert!(!s.object(legend).unwrap().tapped);
}

/// Rug of Smothering: a player's first spell each turn costs them 1 life,
/// the second 2; each player's own spells are counted.
#[test]
fn rug_of_smothering_counts_each_players_spells() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[RUG_OF_SMOTHERING])
        .hand(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let s = resolve_stack(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 19);
    let s = resolve_stack(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 17);
    let s = act(&s, GameAction::pass(P0));
    let bolt = vec![Target::Player(P0)];
    let s = resolve_stack(&cast(&s, P1, &LIGHTNING_BOLT, bolt, Payment::from_pool()));
    assert_eq!((s.player(P0).life, s.player(P1).life), (14, 19));
}

/// Sarevok's Tome: the initiative as it enters; {C}, or {C}{C} with the
/// initiative; with a dungeon completed, exile down to a nonland card and
/// cast it free, or not.
#[test]
fn sarevoks_tome_reads_the_initiative_and_the_dungeon() {
    let s = Scenario::new()
        .hand(P0, &[SAREVOKS_TOME])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&play(&s, P0, &SAREVOKS_TOME, vec![]));
    assert_eq!(s.initiative, Some(P0));

    let made = |s: Scenario| {
        let s = s.battlefield(P0, &[SAREVOKS_TOME]).build();
        let tome = bf(&s, P0, &SAREVOKS_TOME);
        let i = mana_index(&s, tome);
        let s = activate(&s, P0, tome, i, vec![], Payment::default()).unwrap();
        s.player(P0).mana_pool.get(ManaType::Colorless)
    };
    assert_eq!(made(Scenario::new()), 1);
    assert_eq!(made(Scenario::new().initiative(P1)), 1);
    assert_eq!(made(Scenario::new().initiative(P0)), 2);

    let s = Scenario::new()
        .battlefield(P0, &[SAREVOKS_TOME])
        .library(P0, &[FOREST, HILL_GIANT, ISLAND])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    assert!(use_ability(&s, P0, &SAREVOKS_TOME, "nonland", vec![]).is_err());
    let s = completed_dungeon(&s);
    let s = resolve_top(&use_ability(&s, P0, &SAREVOKS_TOME, "nonland", vec![]).unwrap());
    let giant = exiled(&s, &HILL_GIANT);
    assert_eq!(s.player(P0).library.len(), 1);
    let cast_it = resolve_stack(&cast_from(&s, P0, giant, vec![], free()).unwrap());
    assert!(cast_it.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let declined = option(&s, P0, 0);
    assert!(declined.pending.is_none());
    assert_eq!(declined.exile.len(), 2);
}

/// Stonespeaker Crystal: any number of target players' graveyards, none
/// included, then a card.
#[test]
fn stonespeaker_crystal_exiles_the_chosen_graveyards() {
    let s = Scenario::new()
        .battlefield(P0, &[STONESPEAKER_CRYSTAL])
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[BEAR_CUB])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let use_it = |targets: Vec<Target>| {
        let s = use_ability(&s, P0, &STONESPEAKER_CRYSTAL, "graveyards", targets).unwrap();
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).hand.len(), 1);
        (s.player(P0).graveyard.len(), s.player(P1).graveyard.len())
    };
    // The Crystal, sacrificed, is in its owner's graveyard.
    assert_eq!(use_it(vec![]), (2, 1));
    assert_eq!(use_it(vec![Target::Player(P1)]), (2, 0));
    assert_eq!(use_it(vec![Target::Player(P0), Target::Player(P1)]), (0, 0));
}

/// Trailblazer's Torch: the initiative as it enters; the equipped creature
/// deals 2 damage to each creature blocking it, once however many block.
#[test]
fn trailblazers_torch_burns_the_blockers() {
    let s = Scenario::new()
        .hand(P0, &[TRAILBLAZERS_TORCH])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&play(&s, P0, &TRAILBLAZERS_TORCH, vec![]));
    assert_eq!(s.initiative, Some(P0));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .attached(P0, &TRAILBLAZERS_TORCH, P0, &HILL_GIANT)
        .battlefield(P0, &[HILL_GIANT, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, LLANOWAR_ELVES])
        .build();
    let (giant, cub) = (bf(&s, P0, &HILL_GIANT), bf(&s, P0, &BEAR_CUB));
    let (bears, wall) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = to_declare_blockers(&attack(&s, P0, &[giant, cub], P1));
    let blocks = [(bears, giant), (wall, giant), (elves, cub)];
    let s = try_declare_blocks(&s, P1, &blocks).unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.object(wall).unwrap().damage, 2);
    assert_eq!(s.object(elves).unwrap().damage, 0);
}

/// Vexing Puzzlebox: its mana ability rolls a d20 without the stack; that
/// many charge counters by the trigger.
#[test]
fn vexing_puzzlebox_charges_by_the_roll() {
    let s = Scenario::new().battlefield(P0, &[VEXING_PUZZLEBOX]).build();
    let box_ = bf(&s, P0, &VEXING_PUZZLEBOX);
    let i = ability_index(&s, box_, "Roll a d20");
    let s = rigged(&s, &[13]);
    let s = activate_for_mana(&s, P0, box_, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(s.stack.len(), 1, "only the trigger");
    let s = resolve_top(&s);
    assert_eq!(counters(&s, box_, "charge"), 13);
}

/// Vexing Puzzlebox: a hundred charge counters buy any artifact card.
#[test]
fn vexing_puzzlebox_opens_at_a_hundred() {
    let position = |n: u32| {
        Scenario::new()
            .battlefield(P0, &[VEXING_PUZZLEBOX])
            .counters(
                P0,
                &VEXING_PUZZLEBOX,
                CounterKind::Named("charge".into()),
                n,
            )
            .library(P0, &[BEAR_CUB, MARUT])
            .build()
    };
    let open = |n| use_ability(&position(n), P0, &VEXING_PUZZLEBOX, "Search", vec![]);
    assert!(open(99).is_err());
    let s = resolve_top(&open(101).unwrap());
    let marut = find_in_library(&s, P0, &MARUT).unwrap();
    let s = choose(&s, P0, vec![marut]);
    assert!(s.find_on_battlefield(P0, &MARUT).is_some());
    assert_eq!(counters(&s, bf(&s, P0, &VEXING_PUZZLEBOX), "charge"), 1);
}

/// Rule 603.2c: both graveyards are exiled at once, so "whenever one or more
/// cards are put into exile" triggers once.
#[test]
fn stonespeaker_crystal_exiles_both_graveyards_at_once() {
    let s = Scenario::new()
        .battlefield(P0, &[STONESPEAKER_CRYSTAL, KETRAMOSE_THE_NEW_DAWN])
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let both = vec![Target::Player(P0), Target::Player(P1)];
    let s = use_ability(&s, P0, &STONESPEAKER_CRYSTAL, "graveyards", both).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 3);
    assert_eq!(s.stack.len(), 1);
}

/// Campfire: were every card a commander, those you own in the command zone
/// go to your hand with those in your graveyard.
#[test]
fn campfire_takes_commanders_from_the_command_zone() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&CAMPFIRE))
        .graveyard(P0, &[BEAR_CUB])
        .command_zone(P0, &[HILL_GIANT])
        .command_zone(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let campfire = bf(&s, P0, &CAMPFIRE);
    let i = ability_index(&s, campfire, "Exile this artifact");
    let s = activate(&s, P0, campfire, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some() && s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(s.command.len(), 1, "not the opponent's");
}
