//! Behaviour tests for the green cards of Conspiracy: Take the Crown (CN2): each test plays the card and
//! checks the result against its Oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The permanents `player` controls with this name, a token's without its
/// "Token" (rule 111.4).
fn all_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|&id| {
            let its = s.characteristics(id).unwrap().name.clone();
            its.strip_suffix(" Token").unwrap_or(&its) == name
        })
        .collect()
}

/// Borderland Explorer: each player may discard a card; only those who did
/// may search for a basic land card.
#[test]
fn borderland_explorer_each_discarder_may_search() {
    let position = || {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[BORDERLAND_EXPLORER, SHOCK])
            .hand(P1, &[HILL_GIANT])
            .library(P0, &[GRIZZLY_BEARS, FOREST])
            .library(P1, &[GRIZZLY_BEARS, PLAINS])
            .build();
        resolve_top(&play(&s, P0, &BORDERLAND_EXPLORER, vec![]))
    };
    let s = position();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let plains = find_in_library(&s, P1, &PLAINS).unwrap();
    // Both discard, at the same time; both find a land.
    let both = choose(&s, P0, vec![shock]);
    assert!(both.find_in_hand(P0, &SHOCK).is_some(), "set aside");
    assert!(!log_names(&both, P1, "Shock"), "101.4a: not what it is");
    let both = choose(&both, P1, vec![giant]);
    assert!(both.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(both.find_in_graveyard(P1, &HILL_GIANT).is_some());
    // Ruling: the land found is set aside, unseen, until both have searched.
    let both = choose(&option(&both, P0, 1), P0, vec![forest]);
    assert!(both.find_in_hand(P0, &FOREST).is_none() && !both.knows(forest, P1));
    assert!(!log_names(&both, P1, "Forest"));
    let both = choose(&option(&both, P1, 1), P1, vec![plains]);
    assert!(log_names(&both, P1, "Forest") && log_names(&both, P0, "Plains"));
    assert!(both.find_in_hand(P0, &FOREST).is_some());
    assert!(both.find_in_hand(P1, &PLAINS).is_some());
    // Only the opponent does: only they search.
    let theirs = choose(&choose(&s, P0, vec![]), P1, vec![giant]);
    let theirs = option(&theirs, P1, 0);
    assert!(theirs.pending.is_none() && theirs.stack.is_empty());
    assert!(theirs.find_in_hand(P0, &SHOCK).is_some());
    // Neither: nobody searches.
    let neither = choose(&choose(&s, P0, vec![]), P1, vec![]);
    assert!(neither.pending.is_none() && neither.stack.is_empty());
}

/// Animus of Predation and Leovold's Operative do nothing in the game.
#[test]
fn animus_of_predation_has_no_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[ANIMUS_OF_PREDATION, LEOVOLDS_OPERATIVE])
        .build();
    let animus = bf(&s, P0, &ANIMUS_OF_PREDATION);
    assert_eq!(pt(&s, animus), (4, 4));
    assert!(!s.has_keyword(animus, Keyword::Flying));
}

/// Caller of the Untamed: no card was exiled before the game, so X is
/// undefined and the ability can't be activated.
#[test]
fn caller_of_the_untamed_cant_be_activated() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CALLER_OF_THE_UNTAMED])
        .build();
    assert!(use_ability(&s, P0, &CALLER_OF_THE_UNTAMED, "Create a token", vec![]).is_err());
}

/// Domesticated Hydra: X counters and trample once monstrous.
#[test]
fn domesticated_hydra_grows_by_x_and_tramples() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[DOMESTICATED_HYDRA])
        .build();
    let hydra = bf(&s, P0, &DOMESTICATED_HYDRA);
    let i = ability_index(&s, hydra, "Monstrosity X");
    let s = activate_x(&s, P0, hydra, i, vec![], Payment::from_pool(), 5).unwrap();
    assert!(!s.has_keyword(hydra, Keyword::Trample));
    let s = resolve_top(&s);
    assert_eq!(plus(&s, hydra), 5);
    assert!(s.has_keyword(hydra, Keyword::Trample));
}

/// Splitting Slime: becoming monstrous makes a token copy with no counters
/// that isn't monstrous, and whose own monstrosity makes another (ruling).
#[test]
fn splitting_slime_splits_and_the_token_splits_again() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SPLITTING_SLIME])
        .build();
    let slime = bf(&s, P0, &SPLITTING_SLIME);
    let split = |s: &GameState, id| {
        let i = ability_index(s, id, "Monstrosity 3");
        let s = resolve_top(&activate(s, P0, id, i, vec![], Payment::from_pool()).unwrap());
        resolve_top(&s)
    };
    let s = split(&s, slime);
    assert_eq!(pt(&s, slime), (6, 6));
    let slimes = all_named(&s, P0, "Splitting Slime");
    assert_eq!(slimes.len(), 2);
    let token = *slimes.iter().find(|&&id| id != slime).unwrap();
    assert_eq!(pt(&s, token), (3, 3));
    assert!(!is_monstrous(&s, token));
    let s = split(&s, token);
    assert_eq!(all_named(&s, P0, "Splitting Slime").len(), 3);
}

/// Selvala, Heart of the Wilds: the entering creature's controller may draw
/// only if its power is greater than each other creature's.
#[test]
fn selvala_heart_of_the_wilds_rewards_the_greatest_power() {
    let entering = |player, card: OracleId, bigger: &[OracleId]| {
        let s = plenty(plenty(Scenario::new().active_player(player), P0), P1)
            .battlefield(P0, &[SELVALA_HEART_OF_THE_WILDS])
            .battlefield(P1, bigger)
            .hand(player, std::slice::from_ref(&card))
            .unknown_library(P0, 2)
            .unknown_library(P1, 2)
            .build();
        let s = play(&s, player, &card, vec![]);
        assert_eq!(s.stack.len(), 1);
        resolve_top(&s)
    };
    // Greater than Selvala's 2: yes or no.
    let s = entering(P0, HILL_GIANT, &[]);
    assert_eq!(option(&s, P0, 1).player(P0).hand.len(), 1);
    assert!(option(&s, P0, 0).player(P0).hand.is_empty());
    // A tie, or a bigger creature anywhere: no draw.
    assert!(entering(P0, GRIZZLY_BEARS, &[]).pending.is_none());
    assert!(entering(P0, HILL_GIANT, &[HILL_GIANT]).pending.is_none());
    // The opponent's creature: they draw.
    let s = option(&entering(P1, HILL_GIANT, &[]), P1, 1);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.player(P0).hand.is_empty());
}

/// Ruling: if the creature left, its power as it last existed counts,
/// what reduced it included.
#[test]
fn selvala_heart_of_the_wilds_uses_last_known_power() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SELVALA_HEART_OF_THE_WILDS])
        .hand(P0, &[HILL_GIANT, LIGHTNING_BOLT])
        .unknown_library(P0, 2)
        .build();
    let s = play(&s, P0, &HILL_GIANT, vec![]);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![obj(giant)]);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// {G}, {T}: X mana in any combination, X the greatest power among your
/// creatures; a mana ability.
#[test]
fn selvala_heart_of_the_wilds_adds_mana_in_any_combination() {
    let s = Scenario::new()
        .battlefield(P0, &[SELVALA_HEART_OF_THE_WILDS, HILL_GIANT])
        .battlefield(P1, &[CRAW_WURM])
        .mana(P0, ManaType::Green, 1)
        .build();
    let selvala = bf(&s, P0, &SELVALA_HEART_OF_THE_WILDS);
    let i = ability_index(&s, selvala, "Add X mana");
    let with = |mana: Vec<ManaType>| {
        let combination = AdditionalCost::ManaCombination {
            source: selvala,
            ability: i,
            mana,
        };
        let payment = Payment {
            additional: vec![combination],
            ..Payment::from_pool()
        };
        activate(&s, P0, selvala, i, vec![], payment)
    };
    assert!(with(vec![ManaType::Blue; 6]).is_err(), "yours, not theirs");
    let s = with(vec![ManaType::Blue, ManaType::Blue, ManaType::Red]).unwrap();
    assert!(s.stack.is_empty());
    let pool = &s.player(P0).mana_pool;
    assert_eq!(pool.total(), 3);
    assert_eq!(pool.get(ManaType::Blue), 2);
}

/// Entourage of Trest: you become the monarch; while you are, it blocks two
/// attackers.
#[test]
fn entourage_of_trest_blocks_two_for_the_monarch() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ENTOURAGE_OF_TREST])
        .build();
    let s = resolve_top(&play(&s, P0, &ENTOURAGE_OF_TREST, vec![]));
    assert_eq!(s.monarch, Some(P0));

    for (monarch, able) in [(P0, true), (P1, false)] {
        let s = Scenario::new()
            .monarch(monarch)
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[ENTOURAGE_OF_TREST])
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
            .build();
        let entourage = bf(&s, P0, &ENTOURAGE_OF_TREST);
        let attackers = [bf(&s, P1, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS)];
        let s = to_declare_blockers(&attack(&s, P1, &attackers, P0));
        let both = attackers.map(|a| (entourage, a));
        assert_eq!(try_declare_blocks(&s, P0, &both).is_ok(), able);
    }
}

/// Fang of the Pack: melee, and at your combat another creature of yours
/// gains melee; two instances trigger separately (702.121b).
#[test]
fn fang_of_the_pack_shares_melee() {
    let s = Scenario::new()
        .battlefield(P0, &[FANG_OF_THE_PACK, MENAGERIE_LIBERATOR])
        .build();
    let fang = bf(&s, P0, &FANG_OF_THE_PACK);
    let liberator = bf(&s, P0, &MENAGERIE_LIBERATOR);
    let s = advance_until(&s, |s| s.pending.is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(liberator)]));
    let s = to_declare_attackers(&s);
    let mut s = attack(&s, P0, &[fang, liberator], P1);
    assert_eq!(s.stack.len(), 3);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!((pt(&s, fang), pt(&s, liberator)), ((6, 4), (5, 4)));
    assert!(s.has_keyword(liberator, Keyword::Trample));
}

/// Regal Behemoth: while you're the monarch, each land you tap for mana adds
/// one more mana of any color, without the stack (ruling).
#[test]
fn regal_behemoth_doubles_the_monarchs_lands() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[REGAL_BEHEMOTH])
        .build();
    let s = resolve_top(&play(&s, P0, &REGAL_BEHEMOTH, vec![]));
    assert_eq!(s.monarch, Some(P0));

    for (monarch, total) in [(P0, 2), (P1, 1)] {
        let s = Scenario::new()
            .monarch(monarch)
            .battlefield(P0, &[REGAL_BEHEMOTH, FOREST])
            .build();
        let forest = bf(&s, P0, &FOREST);
        let s = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
        assert!(s.stack.is_empty());
        assert_eq!(s.player(P0).mana_pool.total(), total);
    }

    // The extra mana pays for a spell of another color.
    let s = Scenario::new()
        .monarch(P0)
        .battlefield(P0, &[REGAL_BEHEMOTH, FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert!(queries::can_cast(&s, bolt, false, None));
}

/// Orchard Elemental: two counters for each sprout vote, 3 life for each
/// harvest vote.
#[test]
fn orchard_elemental_sprouts_and_harvests() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ORCHARD_ELEMENTAL])
        .build();
    let s = resolve_top(&play(&s, P0, &ORCHARD_ELEMENTAL, vec![]));
    let result = |a, b| {
        let s = option(&option(&s, P0, a), P1, b);
        let elemental = bf(&s, P0, &ORCHARD_ELEMENTAL);
        (plus(&s, elemental), s.player(P0).life)
    };
    assert_eq!(result(0, 0), (4, 20));
    assert_eq!(result(0, 1), (2, 23));
    assert_eq!(result(1, 1), (0, 26));
}

/// Selvala's Stampede: a creature card off the library for each wild vote,
/// all at once, then up to a permanent card from hand for each free vote.
#[test]
fn selvalas_stampede_brings_creatures() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SELVALAS_STAMPEDE, SOL_RING, LIGHTNING_BOLT])
        .library(
            P0,
            &[FOREST, GRIZZLY_BEARS, MOUNTAIN, HILL_GIANT, CRAW_WURM],
        )
        .build();
    let s = play(&s, P0, &SELVALAS_STAMPEDE, vec![]);
    let wild = option(&option(&s, P0, 0), P1, 0);
    assert!(wild.pending.is_none(), "{:?}", wild.pending);
    for card in [GRIZZLY_BEARS, HILL_GIANT] {
        assert!(wild.find_on_battlefield(P0, &card).is_some());
    }
    assert_eq!(wild.player(P0).library.len(), 3);

    let s = option(&option(&s, P0, 0), P1, 1);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let instant = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bolt],
    };
    assert!(apply(&s, instant, &ApplyFlags::NONE).is_err());
    assert!(choose(&s, P0, vec![]).pending.is_none(), "you may");
    let ring = s.find_in_hand(P0, &SOL_RING).unwrap();
    let s = choose(&s, P0, vec![ring]);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}
