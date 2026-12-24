//! Onslaught (ONS): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Its creature types are replaced: no longer a Wall, it loses defender.
#[test]
fn mistform_wall_loses_defender_as_another_type() {
    let s = Scenario::new()
        .battlefield(P0, &[MISTFORM_WALL])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let id = s.find_on_battlefield(P0, &MISTFORM_WALL).unwrap();
    assert!(s.has_keyword(id, Keyword::Defender));
    let i = ability_index(&s, id, "becomes the creature type");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let s = name(&s, P0, "Goblin");
    assert_eq!(
        s.characteristics(id).unwrap().subtypes,
        vec!["Goblin".to_string()]
    );
    assert!(!s.has_keyword(id, Keyword::Defender));
}

#[test]
fn imagecrafter_changes_a_creatures_type_but_not_to_wall() {
    let s = Scenario::new()
        .battlefield(P0, &[IMAGECRAFTER])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let id = s.find_on_battlefield(P0, &IMAGECRAFTER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            id,
            0,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    let wall = GameAction::ChooseName {
        player: P0,
        name: "Wall".into(),
    };
    assert!(apply(&s, wall, &ApplyFlags::NONE).is_err());
    let s = name(&s, P0, "Elf");
    assert_eq!(
        s.characteristics(bear).unwrap().subtypes,
        vec!["Elf".to_string()]
    );
}

#[test]
fn backslide_turns_only_a_creature_with_morph_face_down() {
    let s = Scenario::new()
        .hand(P0, &[BACKSLIDE])
        .mana(P0, ManaType::Blue, 2)
        .battlefield(P1, &[BEAR_CUB, ICEFEATHER_AVEN])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let aven = s.find_on_battlefield(P1, &ICEFEATHER_AVEN).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BACKSLIDE,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BACKSLIDE,
        vec![Target::Object(aven)],
        Payment::from_pool(),
    ));
    assert!(s.object(aven).unwrap().face_down);
}

/// Chain of Vapor: the permanent's controller, who may not be its owner,
/// may sacrifice a land after it's returned, then copy the spell.
#[test]
fn chain_of_vapor_goes_back_and_forth() {
    let s = Scenario::new()
        .hand(P0, &[CHAIN_OF_VAPOR])
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, FOREST])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let on = |t| {
        try_cast(
            &s,
            P0,
            &CHAIN_OF_VAPOR,
            vec![Target::Object(t)],
            Payment::from_pool(),
        )
    };
    assert!(on(forest).is_err());
    let asked = resolve_top(&on(bears).unwrap());
    assert!(asked.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(choose(&asked, P1, vec![]).stack.is_empty());
    let paid = choose(&asked, P1, vec![forest]);
    let s = choose_targets(&option(&paid, P1, 1), P1, vec![Target::Object(giant)]);
    // P0 has no land to sacrifice: the chain ends.
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Quicksilver Dragon: any spell can be targeted, but only one whose one
/// target is the Dragon is redirected, and only to another creature.
#[test]
fn quicksilver_dragon_redirects_only_a_spell_at_itself() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P0, &[QUICKSILVER_DRAGON])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let dragon = s.find_on_battlefield(P0, &QUICKSILVER_DRAGON).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let respond = |t| {
        let s = cast(&s, P1, &LIGHTNING_BOLT, vec![t], Payment::from_pool());
        let s = act(&s, GameAction::pass(P1));
        let bolt = s.stack[0].source_object();
        let i = ability_index(&s, dragon, "only one target");
        resolve_top(
            &activate(
                &s,
                P0,
                dragon,
                i,
                vec![Target::Object(bolt)],
                Payment::from_pool(),
            )
            .unwrap(),
        )
    };
    assert!(respond(Target::Player(P0)).pending.is_none());
    let s = choose_targets(
        &respond(Target::Object(dragon)),
        P0,
        vec![Target::Object(bears)],
    );
    assert!(
        resolve_top(&s)
            .find_in_graveyard(P1, &GRIZZLY_BEARS)
            .is_some()
    );
}

/// Chain of Vapor on a permanent another player owns: it goes to its
/// owner's hand, and whoever controlled it may copy the spell; the copy may
/// keep a target that's gone, and then does nothing.
#[test]
fn chain_of_vapor_on_a_borrowed_creature() {
    let s = Scenario::new()
        .hand(P0, &[CHAIN_OF_VAPOR, HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .battlefield(P0, &[HILL_GIANT, ISLAND])
        .battlefield(P1, &[FOREST])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = give_away(&s, P0, giant);
    let target = vec![Target::Object(giant)];
    let s = cast(
        &s,
        P0,
        &CHAIN_OF_VAPOR,
        target.clone(),
        Payment::tap(&[island]),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    let s = option(&choose(&s, P1, vec![forest]), P1, 1);
    let s = resolve_top(&choose_targets(&s, P1, target));
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Blatant Thievery: a permanent the opponent controls, for good.
#[test]
fn blatant_thievery_takes_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[BLATANT_THIEVERY])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let forest = Target::Object(bf(&s, P1, &FOREST));
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let steal = |t| try_cast(&s, P0, &BLATANT_THIEVERY, vec![t], Payment::from_pool());
    assert!(steal(bears).is_err());
    let s = resolve_top(&steal(forest).unwrap());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Callous Oppressor: an opponent names a type it can't steal, and it keeps
/// what it stole while it stays tapped.
#[test]
fn callous_oppressor_borrows_a_creature_of_another_type() {
    let s = Scenario::new()
        .hand(P0, &[CALLOUS_OPPRESSOR])
        .mana(P0, ManaType::Blue, 3)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CALLOUS_OPPRESSOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P1, "Giant");
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let take = |t| {
        use_ability(
            &s,
            P0,
            &CALLOUS_OPPRESSOR,
            "Gain control",
            vec![Target::Object(t)],
        )
    };
    assert!(take(giant).is_err());
    let s = resolve_top(&take(bears).unwrap());
    assert_eq!(s.object(bears).unwrap().controller, P0);
    let oppressor = bf(&s, P0, &CALLOUS_OPPRESSOR);
    let s = act(&s, GameAction::pass(P0));
    let s = advance_until(&s, |s| s.turn.number == 4 && s.priority.is_some());
    assert_eq!(s.object(bears).unwrap().controller, P0);
    let s = Scenario::new()
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .add_to(&s);
    let s = play(&s, P1, &SHOCK, vec![Target::Object(oppressor)]);
    assert_eq!(s.object(bears).unwrap().controller, P1);
}

/// Future Sight: the top card is revealed; a land from there uses the land
/// play, a spell its mana cost.
#[test]
fn future_sight_plays_from_the_top() {
    let s = Scenario::new()
        .battlefield(P0, &[FUTURE_SIGHT])
        .library(P0, &[FOREST, FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let top = |s: &GameState| s.player(P0).library.first().copied().unwrap();
    let land = |s: &GameState| {
        let (player, card) = (P0, top(s));
        apply(
            s,
            GameAction::play_land(player, card).build(),
            &ApplyFlags::NONE,
        )
    };
    let s = land(&s).unwrap();
    assert!(land(&s).is_err(), "one land a turn");
}

/// Graxiplon: unblockable unless three of the defending player's creatures
/// share one creature type.
#[test]
fn graxiplon_is_blocked_only_by_a_tribe() {
    let blockable = |creatures: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GRAXIPLON])
            .battlefield(P1, creatures)
            .build();
        let graxiplon = bf(&s, P0, &GRAXIPLON);
        let blocker = bf(&s, P1, &creatures[0]);
        let s = to_declare_blockers(&attack(&s, P0, &[graxiplon], P1));
        try_declare_blocks(&s, P1, &[(blocker, graxiplon)]).is_ok()
    };
    // Goblin Warrior, Elf Warrior, Human Soldier: only two share a type.
    assert!(!blockable(&[GOBLIN_PIKER, ELVISH_WARRIOR, GLORY_SEEKER]));
    assert!(blockable(&[GOBLIN_PIKER, ELVISH_WARRIOR, GOBLIN_PIKER]));
}

/// Ixidor: +1/+1 for face-down creatures, and {2}{U} turns one face up.
#[test]
fn ixidor_boosts_and_turns_up_face_down_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[IXIDOR_REALITY_SCULPTOR])
        .hand(P0, &[TOWERING_BALOTH])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let (s, id) = play_face_down(&s, P0, &TOWERING_BALOTH);
    assert_eq!(pt(&s, id), (3, 3));
    let up = use_ability(
        &s,
        P0,
        &IXIDOR_REALITY_SCULPTOR,
        "face up",
        vec![Target::Object(id)],
    );
    let s = resolve_top(&up.unwrap());
    assert_eq!(pt(&s, id), (7, 6));
}

/// Ixidor's Will: {2} for each Wizard on the battlefield, as it resolves.
#[test]
fn ixidors_will_counts_wizards() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FUGITIVE_WIZARD])
        .battlefield(P1, &[FUGITIVE_WIZARD])
        .hand(P1, &[SHOCK])
        .hand(P0, &[IXIDORS_WILL])
        .mana(P1, ManaType::Red, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = Target::Object(spell_at(&s, 0));
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &IXIDORS_WILL, vec![shock]);
    let paid = pay(&s, P1, Some(Payment::from_pool()));
    assert_eq!(paid.player(P1).mana_pool.get(ManaType::Red), 0);
    assert_eq!(paid.stack.len(), 1);
    assert_eq!(pay(&s, P1, None).stack.len(), 0);
}

/// Mistform Mask changes the enchanted creature's type.
#[test]
fn mistform_mask_changes_the_enchanted_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &MISTFORM_MASK, P1, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&use_ability(&s, P0, &MISTFORM_MASK, "becomes", vec![]).unwrap());
    let s = name(&s, P0, "Wall");
    assert_eq!(s.characteristics(bears).unwrap().subtypes, ["Wall"]);
}

/// Standardize: every creature becomes the one type, which can't be Wall.
#[test]
fn standardize_makes_every_creature_one_type() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[STANDARDIZE])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = play(&s, P0, &STANDARDIZE, vec![]);
    let wall = GameAction::ChooseName {
        player: P0,
        name: "Wall".into(),
    };
    assert!(apply(&s, wall, &ApplyFlags::NONE).is_err());
    let s = name(&s, P0, "Elf");
    for id in [bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT)] {
        assert_eq!(s.characteristics(id).unwrap().subtypes, ["Elf"]);
    }
}

/// Peer Pressure: all creatures of the type, only with strictly more.
#[test]
fn peer_pressure_needs_a_majority() {
    for (mine, taken) in [(1, false), (2, true)] {
        let s = Scenario::new()
            .battlefield(P0, &vec![GRIZZLY_BEARS; mine])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .hand(P0, &[PEER_PRESSURE])
            .mana(P0, ManaType::Blue, 4)
            .build();
        let s = name(&play(&s, P0, &PEER_PRESSURE, vec![]), P0, "Bear");
        assert_eq!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(), taken);
        assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    }
}

/// Psychic Trance: the Wizards you control as it resolves.
#[test]
fn psychic_trance_gives_wizards_a_counterspell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FUGITIVE_WIZARD])
        .hand(P0, &[PSYCHIC_TRANCE])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Blue, 4)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = Target::Object(spell_at(&s, 0));
    let s = play(&act(&s, GameAction::pass(P1)), P0, &PSYCHIC_TRANCE, vec![]);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&use_ability(&s, P0, &FUGITIVE_WIZARD, "Counter", vec![shock]).unwrap());
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

/// Read the Runes: draw X, sacrifice up to that many permanents, discard
/// for the rest (rulings).
#[test]
fn read_the_runes_trades_permanents_for_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, GRIZZLY_BEARS])
        .hand(P0, &[READ_THE_RUNES])
        .library(P0, &[HILL_GIANT, SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &READ_THE_RUNES,
        vec![],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    let forest = bf(&s, P0, &FOREST);
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let one = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![giant, one]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Riptide Entrancer: the target is chosen first, then it may be
/// sacrificed for it.
#[test]
fn riptide_entrancer_trades_itself_for_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[RIPTIDE_ENTRANCER])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let entrancer = bf(&s, P0, &RIPTIDE_ENTRANCER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&to_declare_attackers(&s), P0, &[entrancer], P1);
    let s = advance_until(&s, |s| {
        s.pending.is_some() && s.turn.step == Step::CombatDamage
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let kept = choose(&s, P0, vec![]);
    assert_eq!(kept.object(giant).unwrap().controller, P1);
    let s = choose(&s, P0, vec![entrancer]);
    assert_eq!(s.object(giant).unwrap().controller, P0);
    assert!(s.find_in_graveyard(P0, &RIPTIDE_ENTRANCER).is_some());
}

/// Riptide Shapeshifter: the first creature card of the chosen type.
#[test]
fn riptide_shapeshifter_finds_the_type() {
    let s = Scenario::new()
        .battlefield(P0, &[RIPTIDE_SHAPESHIFTER])
        .library(P0, &[FOREST, GRIZZLY_BEARS, HILL_GIANT, SHOCK])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = use_ability(
        &s,
        P0,
        &RIPTIDE_SHAPESHIFTER,
        "Choose a creature type",
        vec![],
    );
    let s = name(&resolve_top(&s.unwrap()), P0, "Giant");
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Trade Secrets: two for the opponent, up to four for you, again as often
/// as the opponent says.
#[test]
fn trade_secrets_repeats_at_the_opponents_will() {
    let s = Scenario::new()
        .hand(P0, &[TRADE_SECRETS])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let s = play(&s, P0, &TRADE_SECRETS, vec![Target::Player(P1)]);
    let s = option(&option(&s, P0, 4), P1, 1);
    let s = option(&option(&s, P0, 1), P1, 0);
    assert_eq!(s.player(P0).hand.len(), 5);
    assert_eq!(s.player(P1).hand.len(), 4);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Wheel and Deal: with no opponent targeted, only the last card.
#[test]
fn wheel_and_deal_wheels_the_targeted_opponent() {
    let s = Scenario::new()
        .hand(P0, &[WHEEL_AND_DEAL, SHOCK])
        .unknown_hand(P1, 3)
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let none = play(&s, P0, &WHEEL_AND_DEAL, vec![]);
    assert_eq!(
        (none.player(P0).hand.len(), none.player(P1).hand.len()),
        (2, 3)
    );
    let s = play(&s, P0, &WHEEL_AND_DEAL, vec![Target::Player(P1)]);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (2, 7));
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

/// Words of Wind: each player returns a permanent of their choice instead
/// of the draw.
#[test]
fn words_of_wind_bounces_a_permanent_each() {
    let s = Scenario::new()
        .battlefield(P0, &[WORDS_OF_WIND, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[TRADE_SECRETS])
        .hand(P1, &[])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &WORDS_OF_WIND, "next time", vec![]).unwrap());
    let s = Scenario::new()
        .hand(P0, &[AIRBORNE_AID])
        .battlefield(P0, &[STORM_CROW])
        .mana(P0, ManaType::Blue, 4)
        .add_to(&s);
    let s = play(&s, P0, &AIRBORNE_AID, vec![]);
    let forest = bf(&s, P0, &FOREST);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = choose(&choose(&s, P0, vec![forest]), P1, vec![giant]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Supreme Inquisitor: up to five cards of any player's library, exiled.
#[test]
fn supreme_inquisitor_exiles_from_a_library() {
    let s = Scenario::new()
        .battlefield(P0, &[SUPREME_INQUISITOR])
        .battlefield(P0, &[FUGITIVE_WIZARD; 4])
        .library(P1, &[FOREST, SHOCK, HILL_GIANT])
        .build();
    let inquisitor = bf(&s, P0, &SUPREME_INQUISITOR);
    let i = ability_index(&s, inquisitor, "Search target");
    let wizards = s.permanents_controlled_by(P0);
    let target = vec![Target::Player(P1)];
    let s = resolve_top(&activate(&s, P0, inquisitor, i, target, tapping(&wizards)).unwrap());
    let giant = find_in_library(&s, P1, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}
