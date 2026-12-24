//! Behaviour tests for the multicolored Marvel Super Heroes Commander (MSC)
//! cards, each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// P0's main phase, with cards to draw for both and mana for anything.
fn multicolor_table() -> Scenario {
    plenty(Scenario::new(), P0)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
}

/// `multicolor_table` at P0's declare-attackers decision.
fn multicolor_combat() -> Scenario {
    multicolor_table().step(Step::DeclareAttackers)
}

fn multicolor_cast(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, P0, card, targets, Payment::from_pool())
}

/// Nobody blocks: on to combat damage (the regular one), its triggers on the
/// stack.
fn multicolor_damage(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::CombatDamage && (s.priority.is_some() || s.pending.is_some())
    })
}

fn multicolor_hand(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

fn multicolor_plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// How many permanents with this name `p` controls.
fn multicolor_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// `p`'s Prodigal Sorcerer deals 1 damage to the other player.
fn multicolor_ping(s: &GameState, p: PlayerId) -> GameState {
    let sorcerer = bf(s, p, &PRODIGAL_SORCERER);
    let i = ability_index(s, sorcerer, "1 damage");
    let to = if p == P0 { P1 } else { P0 };
    resolve_top(
        &activate(
            s,
            p,
            sorcerer,
            i,
            vec![Target::Player(to)],
            Payment::default(),
        )
        .unwrap(),
    )
}

#[test]
fn absorbing_man_and_titania_double_damage_from_your_creature_sources() {
    let s = multicolor_table()
        .battlefield(P0, &[ABSORBING_MAN_AND_TITANIA, PRODIGAL_SORCERER])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let after = multicolor_ping(&s, P0);
    assert_eq!(after.player(P1).life, 18, "noncombat damage, doubled");
    // An instant isn't a creature source.
    let bolted = resolve_top(&multicolor_cast(
        &s,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
    ));
    assert_eq!(bolted.player(P1).life, 17);
    // Combat damage too, their own included.
    let titania = bf(&s, P0, &ABSORBING_MAN_AND_TITANIA);
    assert_eq!(hit_unblocked(&s, titania).player(P1).life, 12);
}

#[test]
fn absorbing_man_and_titania_double_damage_to_creatures_but_not_an_opponents() {
    let s = multicolor_combat()
        .battlefield(P0, &[ABSORBING_MAN_AND_TITANIA, MEMNITE])
        .battlefield(P1, &[WALL_OF_STONE])
        .build();
    let memnite = bf(&s, P0, &MEMNITE);
    let wall = bf(&s, P1, &WALL_OF_STONE);
    let s = attack(&s, P0, &[memnite], P1);
    let s = to_declare_blockers(&s);
    let s = multicolor_damage(&block(&s, P1, wall, memnite));
    assert_eq!(s.object(wall).unwrap().damage, 2);
    // The other player's creature deals its usual damage.
    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .battlefield(P0, &[ABSORBING_MAN_AND_TITANIA])
        .battlefield(P1, &[PRODIGAL_SORCERER])
        .build();
    assert_eq!(multicolor_ping(&s, P1).player(P0).life, 19);
}

#[test]
fn absorbing_man_and_titania_double_a_creature_spells_damage_source() {
    // A creature that left the battlefield is still the creature source it
    // was (608.2h): sacrificed for its own ability.
    let s = multicolor_table()
        .battlefield(P0, &[ABSORBING_MAN_AND_TITANIA, MOGG_FANATIC])
        .build();
    let fanatic = bf(&s, P0, &MOGG_FANATIC);
    let i = ability_index(&s, fanatic, "1 damage");
    let s = activate(
        &s,
        P0,
        fanatic,
        i,
        vec![Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(resolve_top(&s).player(P1).life, 18);
}

#[test]
fn ant_man_elusive_avenger_evades_greater_power_and_makes_treasures() {
    let s = multicolor_combat()
        .battlefield(P0, &[ANT_MAN_ELUSIVE_AVENGER])
        .battlefield(P1, &[BEAR_CUB, MEMNITE])
        .hand(P0, &[GIANT_GROWTH])
        .build();
    let ant_man = bf(&s, P0, &ANT_MAN_ELUSIVE_AVENGER);
    let (bear, memnite) = (bf(&s, P1, &BEAR_CUB), bf(&s, P1, &MEMNITE));
    let attacked = attack(&s, P0, &[ant_man], P1);
    let b = to_declare_blockers(&attacked);
    assert!(
        try_declare_blocks(&b, P1, &[(bear, ant_man)]).is_err(),
        "2 power is greater than 1"
    );
    assert!(
        try_declare_blocks(&b, P1, &[(memnite, ant_man)]).is_ok(),
        "1 power isn't"
    );
    // With 4 power, a 2-power creature may block; unblocked, four Treasures.
    let grown = resolve_top(&multicolor_cast(
        &attacked,
        &GIANT_GROWTH,
        vec![Target::Object(ant_man)],
    ));
    let b = to_declare_blockers(&grown);
    assert!(try_declare_blocks(&b, P1, &[(bear, ant_man)]).is_ok());
    let s = resolve_stack(&multicolor_damage(&b));
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(multicolor_named(&s, P0, "Treasure Token"), 4);
}

#[test]
fn ant_man_reformed_rogue_grows_shrinks_and_draws() {
    let s = multicolor_table()
        .battlefield(P0, &[ANT_MAN_REFORMED_ROGUE])
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
        .hand(P0, &[BEAR_CUB, WIND_DRAKE, HILL_GIANT])
        .build();
    let ant_man = bf(&s, P0, &ANT_MAN_REFORMED_ROGUE);
    // A red spell: nothing.
    assert_eq!(multicolor_cast(&s, &HILL_GIANT, vec![]).stack.len(), 1);
    let green = resolve_top(&multicolor_cast(&s, &BEAR_CUB, vec![]));
    assert_eq!(pt(&green, ant_man), (3, 3));
    assert!(green.has_keyword(ant_man, Keyword::Trample));
    assert!(!green.cant_be_blocked(ant_man));
    let blue = resolve_top(&multicolor_cast(&s, &WIND_DRAKE, vec![]));
    assert_eq!(pt(&blue, ant_man), (1, 3));
    assert!(!blue.has_keyword(ant_man, Keyword::Trample));
    assert!(blue.cant_be_blocked(ant_man));
    let blue = resolve_stack(&blue);
    let before = multicolor_hand(&blue, P0);
    let hit = resolve_stack(&hit_unblocked(&blue, ant_man));
    assert_eq!(hit.player(P1).life, 19);
    assert_eq!(multicolor_hand(&hit, P0), before + 1);
}

/// Archnemesis on `P1`, cast there.
fn multicolor_archnemesis(scenario: Scenario) -> GameState {
    let s = scenario.hand(P0, &[ARCHNEMESIS]).build();
    assert!(
        try_cast(
            &s,
            P0,
            &ARCHNEMESIS,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "enchant opponent"
    );
    resolve_top(&multicolor_cast(&s, &ARCHNEMESIS, vec![Target::Player(P1)]))
}

#[test]
fn archnemesis_drains_once_as_you_attack_enchanted_player() {
    let s = multicolor_archnemesis(multicolor_table().battlefield(P0, &[BEAR_CUB, MEMNITE]));
    let (bear, memnite) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &MEMNITE));
    let s = to_declare_attackers(&s);
    let hand = multicolor_hand(&s, P0);
    let s = attack(&s, P0, &[bear, memnite], P1);
    assert_eq!(s.stack.len(), 1, "once for the attack");
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
    assert_eq!(multicolor_hand(&s, P0), hand + 1);
}

#[test]
fn archnemesis_ignores_an_attack_on_a_planeswalker() {
    let s = multicolor_archnemesis(
        multicolor_table()
            .battlefield(P0, &[BEAR_CUB])
            .permanent(P1, test_jace()),
    );
    let bear = bf(&s, P0, &BEAR_CUB);
    let jace = s.permanents_controlled_by(P1)[0];
    let s = to_declare_attackers(&s);
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: bear,
                target: AttackTarget::Planeswalker(jace),
            }],
        )
        .build(),
    );
    assert!(s.stack.is_empty(), "that player isn't attacked (508.6)");
}

#[test]
fn archnemesis_may_attach_to_an_attacking_player() {
    let s = multicolor_archnemesis(multicolor_table().battlefield(P1, &[BEAR_CUB, MEMNITE]));
    let (bear, memnite) = (bf(&s, P1, &BEAR_CUB), bf(&s, P1, &MEMNITE));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bear, memnite], P0);
    assert_eq!(s.stack.len(), 1, "once for the attack");
    let s = resolve_top(&s);
    for answer in [0, 1] {
        let s = option(&s, P0, answer);
        assert_eq!(
            s.object(bf(&s, P0, &ARCHNEMESIS))
                .unwrap()
                .attached_to_player,
            Some(P1)
        );
    }
}

#[test]
fn astonishing_spider_man_discards_the_hand_for_every_card_discarded_this_turn() {
    let s = multicolor_table()
        .battlefield(P0, &[ASTONISHING_SPIDER_MAN])
        .hand(P0, &[TORMENTING_VOICE, FOREST, ISLAND, SWAMP])
        .build();
    // One card discarded earlier this turn.
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = multicolor_cast_discarding(&s, &TORMENTING_VOICE, forest);
    assert_eq!(multicolor_hand(&s, P0), 4, "Island, Swamp and two drawn");
    let spider = bf(&s, P0, &ASTONISHING_SPIDER_MAN);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[spider], P1));
    let declined = option(&s, P0, 0);
    assert_eq!(multicolor_hand(&declined, P0), 4);
    let s = option(&s, P0, 1);
    assert_eq!(multicolor_hand(&s, P0), 5, "four now, one before");
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
}

/// Casts `card` discarding `discard` as its additional cost, and resolves it.
fn multicolor_cast_discarding(s: &GameState, card: &OracleId, discard: ObjectId) -> GameState {
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(discard)],
        ..Payment::from_pool()
    };
    resolve_stack(&cast(s, P0, card, vec![], payment))
}

#[test]
fn atlas_sizable_stooge_gains_life_attacking_and_blocking() {
    let s = multicolor_combat()
        .battlefield(P0, &[ATLAS_SIZABLE_STOOGE, SERRA_ANGEL, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let atlas = bf(&s, P0, &ATLAS_SIZABLE_STOOGE);
    let s = resolve_top(&attack(&s, P0, &[atlas], P1));
    assert_eq!(s.player(P0).life, 22, "Atlas and the Angel");

    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ATLAS_SIZABLE_STOOGE])
        .battlefield(P1, &[WIND_DRAKE])
        .build();
    let (atlas, drake) = (bf(&s, P0, &ATLAS_SIZABLE_STOOGE), bf(&s, P1, &WIND_DRAKE));
    let s = to_declare_blockers(&attack(&s, P1, &[drake], P0));
    let s = resolve_top(&block(&s, P0, atlas, drake));
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn bast_panther_goddess_needs_three_creatures_to_fight() {
    let two = multicolor_combat()
        .battlefield(P0, &[BAST_PANTHER_GODDESS, BEAR_CUB])
        .build();
    let bast = bf(&two, P0, &BAST_PANTHER_GODDESS);
    assert!(try_declare_attack(&two, P0, &[bast], P1).is_err());

    let s = multicolor_combat()
        .battlefield(P0, &[BAST_PANTHER_GODDESS, BEAR_CUB, MEMNITE])
        .hand(P0, &[QUICKSILVER_SPEEDSTER])
        .build();
    let (bast, bear, memnite) = (
        bf(&s, P0, &BAST_PANTHER_GODDESS),
        bf(&s, P0, &BEAR_CUB),
        bf(&s, P0, &MEMNITE),
    );
    let s = attack(&s, P0, &[bast, bear], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(memnite)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "target attacking creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(pt(&s, bear), (5, 5));
    // X was fixed as the ability resolved (608.2h).
    let s = resolve_top(&multicolor_cast(&s, &QUICKSILVER_SPEEDSTER, vec![]));
    assert_eq!(s.permanents_controlled_by(P0).len(), 4);
    assert_eq!(pt(&s, bear), (5, 5));
}

#[test]
fn bast_panther_goddess_cant_block_without_three_creatures() {
    for (cards, can) in [
        (vec![BAST_PANTHER_GODDESS, BEAR_CUB], false),
        (vec![BAST_PANTHER_GODDESS, BEAR_CUB, MEMNITE], true),
    ] {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &cards)
            .battlefield(P1, &[WIND_DRAKE])
            .build();
        let (bast, drake) = (bf(&s, P0, &BAST_PANTHER_GODDESS), bf(&s, P1, &WIND_DRAKE));
        let s = to_declare_blockers(&attack(&s, P1, &[drake], P0));
        assert_eq!(
            try_declare_blocks(&s, P0, &[(bast, drake)]).is_ok(),
            can,
            "{} creatures",
            cards.len()
        );
    }
}

#[test]
fn black_bolt_inhuman_king_grows_with_noncreature_spells() {
    let s = multicolor_table()
        .battlefield(P0, &[BLACK_BOLT_INHUMAN_KING])
        .hand(P0, &[OPT, BEAR_CUB])
        .build();
    let bolt = bf(&s, P0, &BLACK_BOLT_INHUMAN_KING);
    assert_eq!(multicolor_cast(&s, &BEAR_CUB, vec![]).stack.len(), 1);
    let s = resolve_top(&multicolor_cast(&s, &OPT, vec![]));
    assert_eq!(pt(&s, bolt), (5, 5));
}

#[test]
fn black_bolt_inhuman_king_speaks_when_an_opponent_targets_him() {
    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .battlefield(P0, &[BLACK_BOLT_INHUMAN_KING, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, SOL_RING, FOREST])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let king = bf(&s, P0, &BLACK_BOLT_INHUMAN_KING);
    let (giant, ring, forest) = (
        bf(&s, P1, &HILL_GIANT),
        bf(&s, P1, &SOL_RING),
        bf(&s, P1, &FOREST),
    );
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(king)],
        Payment::from_pool(),
    );
    for bad in [forest, bear] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "a nonland permanent that player controls"
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.object(giant).is_some());

    // Your own spell: nothing of the kind.
    let s = multicolor_table()
        .battlefield(P0, &[BLACK_BOLT_INHUMAN_KING])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GIANT_GROWTH])
        .build();
    let king = bf(&s, P0, &BLACK_BOLT_INHUMAN_KING);
    let s = multicolor_cast(&s, &GIANT_GROWTH, vec![Target::Object(king)]);
    assert_eq!(s.pending, None);
    assert_eq!(s.stack.len(), 2, "the spell and the +2/+2");
}

#[test]
fn black_widow_agile_avenger_answers_an_opponents_second_draw() {
    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .battlefield(P0, &[BLACK_WIDOW_AGILE_AVENGER])
        .hand(P1, &[DIVINATION, OPT])
        .build();
    let widow = bf(&s, P0, &BLACK_WIDOW_AGILE_AVENGER);
    let s = resolve_top(&cast(&s, P1, &DIVINATION, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(multicolor_plus_ones(&s, widow), 1);
    assert_eq!(multicolor_hand(&s, P0), 1);
    // The third doesn't.
    let s = cast(&s, P1, &OPT, vec![], Payment::from_pool());
    let s = keep_all(&resolve_top(&s));
    assert!(s.stack.is_empty());
}

#[test]
fn brawn_amadeus_cho_draws_and_powers_up_by_the_hand() {
    let s = multicolor_table()
        .hand(P0, &[BRAWN_AMADEUS_CHO, FOREST, ISLAND])
        .build();
    let s = resolve_stack(&multicolor_cast(&s, &BRAWN_AMADEUS_CHO, vec![]));
    assert_eq!(multicolor_hand(&s, P0), 3);
    let brawn = bf(&s, P0, &BRAWN_AMADEUS_CHO);
    let s = resolve_top(&use_ability(&s, P0, &BRAWN_AMADEUS_CHO, "Power-up", vec![]).unwrap());
    assert_eq!(multicolor_plus_ones(&s, brawn), 3);
    assert!(
        use_ability(&s, P0, &BRAWN_AMADEUS_CHO, "Power-up", vec![]).is_err(),
        "only once"
    );
}

#[test]
fn captain_america_team_leader_readies_another_hero() {
    let s = multicolor_table()
        .battlefield(P0, &[CAPTAIN_AMERICA_TEAM_LEADER])
        .hand(P0, &[HERO_IN_TRAINING, BEAR_CUB])
        .build();
    let cap = bf(&s, P0, &CAPTAIN_AMERICA_TEAM_LEADER);
    let other = resolve_top(&multicolor_cast(&s, &BEAR_CUB, vec![]));
    assert!(other.stack.is_empty(), "not a Hero");
    let s = resolve_stack(&multicolor_cast(&s, &HERO_IN_TRAINING, vec![]));
    let hero = bf(&s, P0, &HERO_IN_TRAINING);
    assert_eq!(multicolor_plus_ones(&s, hero), 1);
    assert_eq!(multicolor_plus_ones(&s, cap), 1);
    assert!(s.has_keyword(hero, Keyword::Vigilance));
    assert!(s.has_keyword(hero, Keyword::Haste));
    let end = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!end.has_keyword(hero, Keyword::Haste));
}

#[test]
fn cosmic_crucible_adds_four_mana_in_any_combination() {
    let s = at_upkeep_of(Scenario::new().battlefield(P0, &[COSMIC_CRUCIBLE]), P0);
    let mut s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert_eq!(s.stack.len(), 1);
    s = resolve_top(&s);
    // One color at a time, as the engine asks.
    for color in [0, 1, 4, 4] {
        s = option(&s, P0, color);
    }
    assert_eq!(s.pending, None);
    let pool = &s.player(P0).mana_pool;
    assert_eq!(pool.total(), 4);
    assert_eq!(pool.get(ManaType::Green), 2);
    assert_eq!(pool.get(ManaType::White), 1);
    assert_eq!(pool.get(ManaType::Blue), 1);
}

#[test]
fn cosmic_crucible_copies_one_noncreature_spell_each_turn() {
    let s = multicolor_table()
        .battlefield(P0, &[COSMIC_CRUCIBLE])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, SOL_RING, BEAR_CUB])
        .build();
    assert_eq!(multicolor_cast(&s, &BEAR_CUB, vec![]).stack.len(), 1);
    // Declined: another may still be copied this turn.
    let bolted = multicolor_cast(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let declined = resolve_top(&option(&resolve_top(&bolted), P0, 0));
    assert_eq!(declined.player(P1).life, 17);
    let s = multicolor_cast(&declined, &SOL_RING, vec![]);
    let s = option(&resolve_top(&s), P0, 1);
    let s = resolve_stack(&s);
    assert_eq!(multicolor_named(&s, P0, "Sol Ring"), 2, "the copy a token");
    // Once done, no more this turn.
    let s = multicolor_cast(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn cosmic_crucible_copy_may_have_new_targets() {
    let s = multicolor_table()
        .battlefield(P0, &[COSMIC_CRUCIBLE])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let s = multicolor_cast(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let s = option(&resolve_top(&s), P0, 1);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 17));
}

#[test]
fn crystal_inhuman_princess_counts_the_spells_colors() {
    let s = multicolor_table()
        .battlefield(P0, &[CRYSTAL_INHUMAN_PRINCESS])
        .hand(P0, &[LIGHTNING_HELIX, OPT, SOL_RING, BEAR_CUB])
        .build();
    let two = multicolor_cast(&s, &LIGHTNING_HELIX, vec![Target::Player(P0)]);
    assert_eq!(resolve_top(&two).player(P1).life, 18);
    let one = multicolor_cast(&s, &OPT, vec![]);
    assert_eq!(resolve_top(&one).player(P1).life, 19);
    let none = multicolor_cast(&s, &SOL_RING, vec![]);
    assert_eq!(resolve_top(&none).player(P1).life, 20);
    assert_eq!(multicolor_cast(&s, &BEAR_CUB, vec![]).stack.len(), 1);
    // {T}: Add {R}, {G}, {W}, or {U}.
    let crystal = bf(&s, P0, &CRYSTAL_INHUMAN_PRINCESS);
    let i = s
        .abilities_of(crystal)
        .iter()
        .position(|a| !matches!(a, Ability::Triggered(_) | Ability::Keyword(_)))
        .unwrap();
    let mut choices = s.mana_choices(crystal, i);
    choices.sort();
    let mut expected = vec![
        ManaType::White,
        ManaType::Blue,
        ManaType::Red,
        ManaType::Green,
    ];
    expected.sort();
    assert_eq!(choices, expected);
}

#[test]
fn director_nick_fury_cheapens_heroes_and_recruits() {
    // Hero in Training is {2}{W}: two mana do.
    let s = Scenario::new()
        .battlefield(P0, &[DIRECTOR_NICK_FURY])
        .hand(P0, &[HERO_IN_TRAINING, BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    assert!(try_cast(&s, P0, &HERO_IN_TRAINING, vec![], Payment::from_pool()).is_ok());
    let s = Scenario::new()
        .battlefield(P0, &[DIRECTOR_NICK_FURY])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DIRECTOR_NICK_FURY, MEMNITE])
        .library(
            P0,
            &[FOREST, HERO_IN_TRAINING, BEAR_CUB, ISLAND, SWAMP, PLAINS],
        )
        .build();
    let memnite = bf(&s, P0, &MEMNITE);
    let hero = find_in_library(&s, P0, &HERO_IN_TRAINING).unwrap();
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[memnite], P1));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a Hero card"
    );
    let none = choose(&s, P0, vec![]);
    assert_eq!(multicolor_hand(&none, P0), 0);
    let s = choose(&s, P0, vec![hero]);
    assert!(s.find_in_hand(P0, &HERO_IN_TRAINING).is_some());
    assert_eq!(s.player(P0).library.len(), 5);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Swamp");
}

#[test]
fn doctor_doom_king_of_latveria_connives_lands_into_life_loss() {
    let s = Scenario::new()
        .battlefield(P0, &[DOCTOR_DOOM_KING_OF_LATVERIA, BEAR_CUB])
        .battlefield(P1, &[HYDRA_TROOPERS])
        .library(P0, &[FOREST, HILL_GIANT])
        .hand(P0, &[SERRA_ANGEL])
        .build();
    let doom = bf(&s, P0, &DOCTOR_DOOM_KING_OF_LATVERIA);
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = if s.pending.is_some() {
        for bad in [bf(&s, P0, &BEAR_CUB), bf(&s, P1, &HYDRA_TROOPERS)] {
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
        choose_targets(&s, P0, vec![Target::Object(doom)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.has_keyword(doom, Keyword::Menace));
    // Discard the land: 2 life; the creature card: a counter instead.
    let land = resolve_stack(&choose(&s, P0, vec![s.find_in_hand(P0, &FOREST).unwrap()]));
    assert_eq!(land.player(P1).life, 18);
    assert_eq!(multicolor_plus_ones(&land, doom), 0);
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let nonland = resolve_stack(&choose(&s, P0, vec![angel]));
    assert_eq!(nonland.player(P1).life, 20);
    assert_eq!(multicolor_plus_ones(&nonland, doom), 1);
}

#[test]
fn doctor_doom_king_of_latveria_triggers_once_for_lands_discarded_together() {
    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .battlefield(P0, &[DOCTOR_DOOM_KING_OF_LATVERIA])
        .hand(P0, &[FOREST, ISLAND])
        .hand(P1, &[MIND_ROT])
        .build();
    let s = cast(
        &s,
        P1,
        &MIND_ROT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(resolve_top(&s).player(P1).life, 18);
}

#[test]
fn dragon_man_reformed_robot_power_is_the_greatest_noncreature_mana_value() {
    let power = |permanents: &[OracleId], graveyard: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[DRAGON_MAN_REFORMED_ROBOT])
            .battlefield(P0, permanents)
            .graveyard(P0, graveyard)
            .battlefield(P1, &[HEDRON_ARCHIVE])
            .graveyard(P1, &[HEDRON_ARCHIVE])
            .build();
        pt(&s, bf(&s, P0, &DRAGON_MAN_REFORMED_ROBOT))
    };
    // Himself and other creatures don't count, nor an opponent's things.
    assert_eq!(power(&[SERRA_ANGEL], &[SERRA_ANGEL]), (0, 5));
    assert_eq!(power(&[FOREST], &[]), (0, 5));
    assert_eq!(power(&[SOL_RING, GLORIOUS_ANTHEM], &[]), (4, 6));
    assert_eq!(power(&[SOL_RING], &[DIVINATION, SERRA_ANGEL]), (3, 5));
    assert_eq!(power(&[HEDRON_ARCHIVE], &[DIVINATION]), (4, 5));
}

#[test]
fn dragon_man_reformed_robot_is_cast_from_the_graveyard_by_discarding() {
    let s = multicolor_table()
        .graveyard(P0, &[DRAGON_MAN_REFORMED_ROBOT])
        .hand(P0, &[HEDRON_ARCHIVE])
        .build();
    let dragon = s.find_in_graveyard(P0, &DRAGON_MAN_REFORMED_ROBOT).unwrap();
    let archive = s.find_in_hand(P0, &HEDRON_ARCHIVE).unwrap();
    assert!(cast_from(&s, P0, dragon, vec![], Payment::from_pool()).is_err());
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(archive)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, dragon, vec![], payment).unwrap());
    let dragon = bf(&s, P0, &DRAGON_MAN_REFORMED_ROBOT);
    assert_eq!(pt(&s, dragon), (4, 5), "the discarded card counts");
}

#[test]
fn first_family_counts_colors_of_permanents_and_spells_cast() {
    // The spell itself was cast this turn: green and blue.
    let s = multicolor_table().hand(P0, &[FIRST_FAMILY]).build();
    let s = resolve_top(&multicolor_cast(&s, &FIRST_FAMILY, vec![]));
    assert_eq!(multicolor_hand(&s, P0), 2);
    assert_eq!(s.player(P0).life, 22);
    // A white permanent, a second green one, a red spell; not an opponent's
    // black permanent.
    let s = multicolor_table()
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB, SOL_RING])
        .battlefield(P1, &[HYDRA_TROOPERS])
        .hand(P0, &[LIGHTNING_BOLT, FIRST_FAMILY])
        .build();
    let s = resolve_top(&multicolor_cast(
        &s,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
    ));
    let s = resolve_top(&multicolor_cast(&s, &FIRST_FAMILY, vec![]));
    assert_eq!(multicolor_hand(&s, P0), 4);
    assert_eq!(s.player(P0).life, 24);
}

#[test]
fn gert_and_old_lace_runaways_trade_a_card_for_a_basic_land() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GERT_AND_OLD_LACE_RUNAWAYS, SERRA_ANGEL, OPT])
        .library(P0, &[ISLAND, AZORIUS_CHANCERY, HILL_GIANT])
        .build();
    let s = resolve_top(&resolve_top(&multicolor_cast(
        &s,
        &GERT_AND_OLD_LACE_RUNAWAYS,
        vec![],
    )));
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.pending, None);
    assert_eq!(multicolor_hand(&declined, P0), 2);
    assert_eq!(declined.player(P0).library.len(), 3);
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &OPT).unwrap()]);
    let (island, chancery) = (
        find_in_library(&s, P0, &ISLAND).unwrap(),
        find_in_library(&s, P0, &AZORIUS_CHANCERY).unwrap(),
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![chancery]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a basic land card"
    );
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &OPT).is_some());
}

#[test]
fn hawkeye_avenging_archer_draws_for_what_he_shot() {
    let s = multicolor_table()
        .battlefield(P0, &[HAWKEYE_AVENGING_ARCHER, MEMNITE])
        .battlefield(P1, &[HILL_GIANT, MEMNITE])
        .hand(P0, &[SHOCK, SHOCK, SHOCK])
        .build();
    let archer = bf(&s, P0, &HAWKEYE_AVENGING_ARCHER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, archer, "1 damage");
    let shot = |s: &GameState, at: ObjectId| {
        resolve_stack(
            &activate(
                s,
                P0,
                archer,
                i,
                vec![Target::Object(at)],
                Payment::default(),
            )
            .unwrap(),
        )
    };
    let shocked = |s: &GameState, at: ObjectId| {
        resolve_stack(&multicolor_cast(s, &SHOCK, vec![Target::Object(at)]))
    };
    // Damaged by him, then finished off by something else.
    let s1 = shocked(&shot(&s, giant), giant);
    assert!(s1.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(multicolor_hand(&s1, P0), 3, "a Shock spent, a card drawn");
    // Dead by his own shot.
    assert_eq!(multicolor_hand(&shot(&s, bf(&s, P1, &MEMNITE)), P0), 4);
    // Not damaged by him, or your own creature.
    assert_eq!(multicolor_hand(&shocked(&s, bf(&s, P1, &MEMNITE)), P0), 2);
    assert_eq!(multicolor_hand(&shot(&s, bf(&s, P0, &MEMNITE)), P0), 3);
}

#[test]
fn iceman_and_firestar_tap_and_rummage() {
    let s = multicolor_table()
        .battlefield(P0, &[ICEMAN_AND_FIRESTAR])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[OPT, SHOCK, BEAR_CUB, FOREST])
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    assert_eq!(multicolor_cast(&s, &BEAR_CUB, vec![]).stack.len(), 1);
    let blue = multicolor_cast(&s, &OPT, vec![]);
    let tapped = resolve_top(&choose_targets(&blue, P0, vec![Target::Object(bear)]));
    assert!(tapped.object(bear).unwrap().tapped);
    let no_target = resolve_top(&choose_targets(&blue, P0, vec![]));
    assert!(!no_target.object(bear).unwrap().tapped);

    let red = resolve_top(&multicolor_cast(&s, &SHOCK, vec![Target::Player(P1)]));
    let declined = choose(&red, P0, vec![]);
    assert_eq!(multicolor_hand(&declined, P0), 3);
    assert!(declined.find_in_graveyard(P0, &FOREST).is_none());
    let s = choose(&red, P0, vec![red.find_in_hand(P0, &FOREST).unwrap()]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(multicolor_hand(&s, P0), 3);
}

#[test]
fn iron_lad_young_avenger_cheapens_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[IRON_LAD_YOUNG_AVENGER])
        .hand(P0, &[DIVINATION, WIND_DRAKE])
        .mana(P0, ManaType::Blue, 2)
        .build();
    assert!(try_cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()).is_ok());
    assert!(
        try_cast(&s, P0, &WIND_DRAKE, vec![], Payment::from_pool()).is_err(),
        "a creature spell"
    );
    let lad = bf(&s, P0, &IRON_LAD_YOUNG_AVENGER);
    assert!(s.has_keyword(lad, Keyword::Flying));
}

#[test]
fn kang_prime_suspends_the_first_nonland_card() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[KANG_PRIME])
        .library(
            P0,
            &[
                FOREST,
                ISLAND,
                LIGHTNING_BOLT,
                SWAMP,
                PLAINS,
                PLAINS,
                PLAINS,
            ],
        )
        .unknown_library(P1, 10)
        .build();
    let s = resolve_stack(&multicolor_cast(&s, &KANG_PRIME, vec![]));
    let time = CounterKind::time();
    assert_eq!(s.exile.len(), 3);
    let counters =
        |s: &GameState, card: &OracleId| s.object(exiled(s, card)).unwrap().counter(&time);
    assert_eq!(counters(&s, &LIGHTNING_BOLT), 2);
    assert_eq!(counters(&s, &FOREST), 0);
    // P0's next two upkeeps take one each; then it's cast for nothing.
    let my_upkeep = |s: &GameState| {
        let s = advance_until(s, |s| {
            s.turn.active_player == P1 && s.turn.step == Step::End
        });
        advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep
        })
    };
    let s = resolve_stack(&my_upkeep(&s));
    assert_eq!(counters(&s, &LIGHTNING_BOLT), 1);
    let s = resolve_stack(&my_upkeep(&s));
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert!(s.pending.is_some(), "you may cast it");
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    assert_eq!(resolve_stack(&s).player(P1).life, 17);
}

#[test]
fn kang_prime_exiles_again_as_he_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KANG_PRIME])
        .library(P0, &[ANCESTRAL_VISION, PLAINS])
        .build();
    let kang = bf(&s, P0, &KANG_PRIME);
    let s = resolve_stack(&attack(&s, P0, &[kang], P1));
    assert_eq!(s.exile.len(), 1);
    let vision = exiled(&s, &ANCESTRAL_VISION);
    assert_eq!(s.object(vision).unwrap().counter(&CounterKind::time()), 2);
    // It has suspend already: it gains no second one.
    assert_eq!(
        s.abilities_of(vision)
            .iter()
            .filter(|a| matches!(a, Ability::Suspend(_)))
            .count(),
        1
    );
}

#[test]
fn loki_the_deceiver_conjures_an_attacking_illusion() {
    let s = multicolor_combat()
        .battlefield(P0, &[LOKI_THE_DECEIVER, MADAME_MASQUE, BEAR_CUB])
        .battlefield(P1, &[HYDRA_TROOPERS])
        .build();
    let loki = bf(&s, P0, &LOKI_THE_DECEIVER);
    let masque = bf(&s, P0, &MADAME_MASQUE);
    let s = attack(&s, P0, &[loki], P1);
    for bad in [loki, bf(&s, P0, &BEAR_CUB), bf(&s, P1, &HYDRA_TROOPERS)] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "another target Villain you control"
        );
    }
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(masque)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.pending, None, "no legend rule: it isn't legendary");
    let token = s
        .find_all_on_battlefield(P0, &MADAME_MASQUE)
        .into_iter()
        .chain(s.permanents_controlled_by(P0))
        .find(|id| *id != masque && s.object(*id).unwrap().card.name == "Madame Masque")
        .unwrap();
    let copy = s.characteristics(token).unwrap();
    assert!(copy.has_subtype("Illusion") && copy.has_subtype("Villain"));
    assert!(s.object(token).unwrap().tapped);
    // Her enters trigger: she connives; keep it simple by discarding a card.
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![s.player(P0).hand[0]])
    } else {
        s
    };
    let s = resolve_stack(&s);
    let hand = multicolor_hand(&s, P0);
    let s = multicolor_damage(&s);
    let power = s.power(token).unwrap();
    assert_eq!(s.player(P1).life, 20 - 4 - power, "it was attacking");
    assert_eq!(s.stack.len(), 1, "one or more Villains: once");
    let s = resolve_top(&s);
    assert_eq!(multicolor_hand(&s, P0), hand + 1);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.stack.is_empty());
    assert!(s.object(token).is_none_or(|o| o.zone != Zone::Battlefield));
    assert!(s.object(masque).is_some());
}

/// Love on the Battlefield with three creatures for P0, and the mana for an
/// extra combat.
fn multicolor_love() -> (GameState, [ObjectId; 3]) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .battlefield(
            P0,
            &[LOVE_ON_THE_BATTLEFIELD, BEAR_CUB, HILL_GIANT, MEMNITE],
        )
        .battlefield(P0, &[MOUNTAIN; 4])
        .battlefield(P1, &[WALL_OF_STONE])
        .hand(P0, &[RELENTLESS_ASSAULT])
        .build();
    let ids = [
        bf(&s, P0, &BEAR_CUB),
        bf(&s, P0, &HILL_GIANT),
        bf(&s, P0, &MEMNITE),
    ];
    (s, ids)
}

#[test]
fn love_on_the_battlefield_rewards_exactly_two_attackers() {
    let (s, [bear, giant, memnite]) = multicolor_love();
    assert!(attack(&s, P0, &[bear], P1).stack.is_empty(), "one");
    assert!(
        attack(&s, P0, &[bear, giant, memnite], P1).stack.is_empty(),
        "three"
    );
    let hand = multicolor_hand(&s, P0);
    let s = resolve_top(&attack(&s, P0, &[bear, giant], P1));
    assert_eq!(multicolor_hand(&s, P0), hand + 1);
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
    assert!(s.has_keyword(giant, Keyword::FirstStrike));
    assert!(!s.has_keyword(memnite, Keyword::FirstStrike));
    // One blocked, one through.
    let wall = bf(&s, P1, &WALL_OF_STONE);
    let s = block(&to_declare_blockers(&s), P1, wall, giant);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(multicolor_plus_ones(&s, bear), 1);
    assert_eq!(multicolor_plus_ones(&s, giant), 0);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn love_on_the_battlefield_lasts_only_this_combat() {
    let (s, [bear, giant, memnite]) = multicolor_love();
    let s = resolve_top(&attack(&s, P0, &[bear, giant], P1));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    assert_eq!(multicolor_plus_ones(&s, bear), 1);
    assert_eq!(multicolor_plus_ones(&s, giant), 1);
    assert_eq!(s.player(P1).life, 15);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RELENTLESS_ASSAULT,
        vec![],
        Payment::tap(&mountains),
    ));
    let s = to_declare_attackers(&s);
    // Three attackers: no new reward, and the old one is over.
    let s = attack(&s, P0, &[bear, giant, memnite], P1);
    assert!(s.stack.is_empty());
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 15 - 3 - 4 - 1);
    assert_eq!(multicolor_plus_ones(&s, bear), 1);
    assert_eq!(multicolor_plus_ones(&s, giant), 1);
}

#[test]
fn marvel_boy_noh_varr_grows_with_company_and_power_ups() {
    let s = multicolor_table()
        .battlefield(
            P0,
            &[MARVEL_BOY_NOH_VARR, BRAWN_AMADEUS_CHO, PRODIGAL_SORCERER],
        )
        .hand(P0, &[BEAR_CUB, SOL_RING])
        .build();
    let boy = bf(&s, P0, &MARVEL_BOY_NOH_VARR);
    let entered = resolve_stack(&multicolor_cast(&s, &BEAR_CUB, vec![]));
    assert_eq!(multicolor_plus_ones(&entered, boy), 1);
    let not = resolve_stack(&multicolor_cast(&s, &SOL_RING, vec![]));
    assert_eq!(multicolor_plus_ones(&not, boy), 0);
    let up = use_ability(&s, P0, &BRAWN_AMADEUS_CHO, "Power-up", vec![]).unwrap();
    assert_eq!(up.stack.len(), 2);
    assert_eq!(multicolor_plus_ones(&resolve_top(&up), boy), 1);
    let pinged = multicolor_ping(&s, P0);
    assert_eq!(
        multicolor_plus_ones(&pinged, boy),
        0,
        "not a power-up ability"
    );
}

#[test]
fn ms_marvel_elastic_ally_stretches_and_draws_once_each_turn() {
    let s = plenty(Scenario::new(), P0)
        .unknown_library(P0, 10)
        .hand(P0, &[MS_MARVEL_ELASTIC_ALLY])
        .battlefield(P0, &[BEAR_CUB, MEMNITE])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&multicolor_cast(&s, &MS_MARVEL_ELASTIC_ALLY, vec![]));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(pt(&s, bear), (4, 2));
    let hit = resolve_stack(&hit_unblocked(&s, bear));
    assert_eq!(multicolor_hand(&hit, P0), 1);
    let plain = resolve_stack(&hit_unblocked(&s, bf(&s, P0, &MEMNITE)));
    assert_eq!(multicolor_hand(&plain, P0), 0, "power equal to base power");

    // Two such creatures: once.
    let s = multicolor_combat()
        .battlefield(P0, &[MS_MARVEL_ELASTIC_ALLY, BEAR_CUB, MEMNITE])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &MEMNITE, CounterKind::PlusOnePlusOne, 1)
        .build();
    let (bear, memnite) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &MEMNITE));
    let s = multicolor_damage(&attack(&s, P0, &[bear, memnite], P1));
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn namor_atlantean_king_raises_merfolk() {
    let s = multicolor_table()
        .battlefield(P0, &[NAMOR_ATLANTEAN_KING])
        .hand(P0, &[OPT, BEAR_CUB])
        .build();
    assert_eq!(multicolor_cast(&s, &BEAR_CUB, vec![]).stack.len(), 1);
    let s = resolve_top(&multicolor_cast(&s, &OPT, vec![]));
    let merfolk = s.find_on_battlefield_named(P0, "Merfolk Token").unwrap();
    assert_eq!(pt(&s, merfolk), (1, 1));
    let is = s.characteristics(merfolk).unwrap();
    assert_eq!(is.colors, vec![Color::Blue]);
}

#[test]
fn namor_atlantean_king_leads_against_a_player_with_more_life() {
    for (life, bonus) in [(21, 2), (20, 0), (19, 0)] {
        let s = multicolor_combat()
            .life(P1, life)
            .battlefield(P0, &[NAMOR_ATLANTEAN_KING, BEAR_CUB, MEMNITE])
            .build();
        let namor = bf(&s, P0, &NAMOR_ATLANTEAN_KING);
        let (bear, memnite) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &MEMNITE));
        let s = attack(&s, P0, &[namor, bear], P1);
        assert_eq!(s.stack.len(), usize::from(bonus > 0));
        let s = resolve_stack(&s);
        assert_eq!(pt(&s, bear), (2 + bonus, 2));
        assert_eq!(pt(&s, namor), (2, 2), "other creatures");
        assert_eq!(pt(&s, memnite), (1, 1), "it isn't attacking");
    }
}

#[test]
fn namor_atlantean_king_triggers_whatever_happens_to_the_life_after() {
    // Not an intervening "if": P1 falls below in response, and it still works.
    let s = multicolor_combat()
        .life(P1, 21)
        .battlefield(P0, &[NAMOR_ATLANTEAN_KING, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let (namor, bear) = (bf(&s, P0, &NAMOR_ATLANTEAN_KING), bf(&s, P0, &BEAR_CUB));
    let s = attack(&s, P0, &[namor, bear], P1);
    let s = multicolor_cast(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(pt(&s, bear), (4, 2));
}

#[test]
fn patriot_young_avenger_leads_while_equipped() {
    let s = multicolor_table()
        .battlefield(P0, &[PATRIOT_YOUNG_AVENGER, BEAR_CUB, BONESPLITTER])
        .hand(P0, &[OPT])
        .build();
    let (patriot, bear) = (bf(&s, P0, &PATRIOT_YOUNG_AVENGER), bf(&s, P0, &BEAR_CUB));
    assert_eq!(pt(&s, bear), (2, 2));
    let i = ability_index(&s, bf(&s, P0, &BONESPLITTER), "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bf(&s, P0, &BONESPLITTER),
            i,
            vec![Target::Object(patriot)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, bear), (3, 2));
    assert_eq!(pt(&s, patriot), (5, 2), "only the Bonesplitter's");
    // Prowess.
    let s = resolve_top(&multicolor_cast(&s, &OPT, vec![]));
    assert_eq!(pt(&s, patriot), (6, 3));
}

#[test]
fn power_pack_replays_a_random_spell_next_upkeep() {
    let s = multicolor_table()
        .battlefield(P0, &[POWER_PACK])
        .graveyard(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .build();
    let pack = bf(&s, P0, &POWER_PACK);
    let s = resolve_stack(&hit_unblocked(&s, pack));
    assert_eq!(s.exile.len(), 1, "only the Bolt could be chosen");
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert!(
        cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).is_err(),
        "not yet"
    );
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(declined.exile.contains(&bolt));
    assert!(cast_from(&declined, P0, bolt, vec![Target::Player(P1)], free()).is_err());
    let life = s.player(P1).life;
    let s = resolve_stack(&cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(s.player(P1).life, life - 3);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    exiled(&s, &LIGHTNING_BOLT);
}

#[test]
fn power_pack_without_a_spell_in_the_graveyard_does_nothing() {
    let s = multicolor_table()
        .battlefield(P0, &[POWER_PACK])
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .build();
    let s = hit_unblocked(&s, bf(&s, P0, &POWER_PACK));
    assert!(s.stack.is_empty());
    assert_eq!(s.pending, None);
}

#[test]
fn quicksilver_speedster_hurries_spells_while_tapped() {
    let s = multicolor_combat()
        .battlefield(P0, &[QUICKSILVER_SPEEDSTER, MEMNITE])
        .hand(P0, &[DIVINATION, BEAR_CUB])
        .build();
    let (quick, memnite) = (bf(&s, P0, &QUICKSILVER_SPEEDSTER), bf(&s, P0, &MEMNITE));
    let untapped = attack(&s, P0, &[memnite], P1);
    assert!(try_cast(&untapped, P0, &DIVINATION, vec![], Payment::from_pool()).is_err());
    let s = attack(&s, P0, &[quick], P1);
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_ok());
    let s = resolve_top(&multicolor_cast(&s, &DIVINATION, vec![]));
    assert_eq!(multicolor_hand(&s, P0), 3);
    assert_eq!(multicolor_damage(&s).player(P1).life, 14, "double strike");
}

#[test]
fn quicksilver_speedster_has_flash_himself() {
    let s = plenty(Scenario::new(), P0)
        .active_player(P1)
        .hand(P0, &[QUICKSILVER_SPEEDSTER, BEAR_CUB])
        .build();
    let s = act(&s, GameAction::pass(P1));
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
    assert!(try_cast(&s, P0, &QUICKSILVER_SPEEDSTER, vec![], Payment::from_pool()).is_ok());
}

#[test]
fn red_ghost_intangible_genius_calls_apes() {
    let s = multicolor_table()
        .battlefield(P0, &[RED_GHOST_INTANGIBLE_GENIUS])
        .hand(P0, &[DIVINATION, OPT])
        .build();
    let ghost = bf(&s, P0, &RED_GHOST_INTANGIBLE_GENIUS);
    assert!(s.cant_be_blocked(ghost));
    let s = resolve_stack(&multicolor_cast(&s, &DIVINATION, vec![]));
    let ape = s
        .permanents()
        .find(|o| o.card.is_token && o.controller == P0)
        .unwrap()
        .id;
    assert_eq!(pt(&s, ape), (3, 3));
    assert!(s.has_keyword(ape, Keyword::Haste));
    let is = s.characteristics(ape).unwrap();
    assert!(is.has_subtype("Ape") && is.has_subtype("Villain"));
    assert_eq!(is.colors, vec![Color::Red]);
    let s = keep_all(&resolve_top(&multicolor_cast(&s, &OPT, vec![])));
    assert!(s.stack.is_empty(), "the third draw");
}

#[test]
fn red_ghost_intangible_genius_wards() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RED_GHOST_INTANGIBLE_GENIUS])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let ghost = bf(&s, P0, &RED_GHOST_INTANGIBLE_GENIUS);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(ghost)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        pay(&s, P1, None)
    } else {
        s
    };
    assert!(s.stack.is_empty(), "countered");
    assert_eq!(s.object(ghost).unwrap().damage, 0);
}

#[test]
fn scarlet_witch_chaotic_avenger_casts_from_her_hoard() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SCARLET_WITCH_CHAOTIC_AVENGER])
        .library(
            P0,
            &[BEAR_CUB, LIGHTNING_BOLT, HERO_IN_TRAINING, SHOCK, FOREST],
        )
        .build();
    let witch = bf(&s, P0, &SCARLET_WITCH_CHAOTIC_AVENGER);
    let s = resolve_top(&hit_unblocked(&s, witch));
    assert_eq!(s.exile.len(), 2);
    assert!(s.exile.iter().all(|id| s.object(*id).unwrap().face_down));
    let (bear, bolt) = (exiled(&s, &BEAR_CUB), exiled(&s, &LIGHTNING_BOLT));
    assert!(
        cast_from(&s, P0, bear, vec![], free()).is_err(),
        "a creature spell that isn't a Hero"
    );
    let declined = option(&s, P0, 0);
    assert_eq!(declined.pending, None);
    assert_eq!(declined.exile.len(), 2);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    assert_eq!(s.pending, None, "one spell");
    assert_eq!(resolve_stack(&s).player(P1).life, 14);
}

#[test]
fn scarlet_witch_chaotic_avenger_may_cast_what_she_exiled_before() {
    let s = Scenario::new()
        .battlefield(P0, &[SCARLET_WITCH_CHAOTIC_AVENGER])
        .library(
            P0,
            &[
                SHOCK,
                BEAR_CUB,
                FOREST,
                HERO_IN_TRAINING,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .unknown_library(P1, 5)
        .build();
    let witch = bf(&s, P0, &SCARLET_WITCH_CHAOTIC_AVENGER);
    let s = option(&resolve_top(&hit_unblocked(&s, witch)), P0, 0);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&multicolor_damage(&attack(&s, P0, &[witch], P1)));
    // The Shock from the first time, or the Hero from this one.
    let shock = exiled(&s, &SHOCK);
    assert!(cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).is_ok());
    let hero = exiled(&s, &HERO_IN_TRAINING);
    let s = cast_from(&s, P0, hero, vec![], free()).unwrap();
    assert_eq!(s.pending, None);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &HERO_IN_TRAINING).is_some());
}

#[test]
fn she_hulk_attorney_at_law_doubles_counters_on_your_creatures() {
    let s = multicolor_table()
        .battlefield(P0, &[SHE_HULK_ATTORNEY_AT_LAW, BEAR_CUB, MEMNITE])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 3)
        .counters(P0, &BEAR_CUB, CounterKind::Named("charge".into()), 1)
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .build();
    let s =
        resolve_top(&use_ability(&s, P0, &SHE_HULK_ATTORNEY_AT_LAW, "Power-up", vec![]).unwrap());
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(
        multicolor_plus_ones(&s, bf(&s, P0, &SHE_HULK_ATTORNEY_AT_LAW)),
        2
    );
    assert_eq!(multicolor_plus_ones(&s, bear), 6);
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::Named("charge".into())),
        1
    );
    assert_eq!(multicolor_plus_ones(&s, bf(&s, P0, &MEMNITE)), 0);
    assert_eq!(multicolor_plus_ones(&s, bf(&s, P1, &HILL_GIANT)), 1);
}

#[test]
fn shuri_vibranium_technologist_builds_or_draws() {
    let s = multicolor_table()
        .hand(P0, &[SHURI_VIBRANIUM_TECHNOLOGIST])
        .build();
    let s = resolve_top(&multicolor_cast(&s, &SHURI_VIBRANIUM_TECHNOLOGIST, vec![]));
    let drew = resolve_top(&option(&s, P0, 1));
    assert_eq!(multicolor_hand(&drew, P0), 1);
    assert_eq!(multicolor_named(&drew, P0, "Robot Hero Token"), 0);
    let s = resolve_top(&option(&s, P0, 0));
    assert_eq!(multicolor_hand(&s, P0), 0);
    let robot = s.find_on_battlefield_named(P0, "Robot Hero Token").unwrap();
    assert_eq!(pt(&s, robot), (1, 1));
    assert!(s.has_keyword(robot, Keyword::Flying));
    let is = s.characteristics(robot).unwrap();
    assert!(is.has_type(CardType::Artifact) && is.has_type(CardType::Creature));
    assert!(is.has_subtype("Robot") && is.has_subtype("Hero"));
    assert!(is.colors.is_empty());
}

#[test]
fn shuri_the_black_panther_counts_artifacts() {
    for (n, drawn, bonus) in [(2, 0, 0), (3, 1, 0), (5, 1, 0), (6, 1, 2)] {
        let s = multicolor_combat()
            .battlefield(P0, &[SHURI_THE_BLACK_PANTHER, BEAR_CUB])
            .battlefield(P0, &vec![SOL_RING; n])
            .battlefield(P1, &[SOL_RING])
            .build();
        let shuri = bf(&s, P0, &SHURI_THE_BLACK_PANTHER);
        let s = resolve_top(&attack(&s, P0, &[shuri], P1));
        assert_eq!(multicolor_hand(&s, P0), drawn, "{n} artifacts");
        assert_eq!(pt(&s, shuri), (2 + bonus, 3 + bonus));
        assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2 + bonus, 2 + bonus));
    }
}

#[test]
fn stature_young_avenger_becomes_a_giant() {
    let s = multicolor_table()
        .battlefield(P0, &[STATURE_YOUNG_AVENGER])
        .counters(P0, &STATURE_YOUNG_AVENGER, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[OPT, BEAR_CUB])
        .build();
    let stature = bf(&s, P0, &STATURE_YOUNG_AVENGER);
    assert_eq!(multicolor_cast(&s, &BEAR_CUB, vec![]).stack.len(), 1);
    let s = resolve_top(&multicolor_cast(&s, &OPT, vec![]));
    assert_eq!(pt(&s, stature), (5, 5), "base 4/4 and the counter");
    let s = keep_all(&resolve_top(&s));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(pt(&s, stature), (3, 3));
}

#[test]
fn storm_queen_of_wakanda_lifts_another_attacker() {
    let s = multicolor_combat()
        .battlefield(P0, &[STORM_QUEEN_OF_WAKANDA, BEAR_CUB, MEMNITE])
        .build();
    let storm = bf(&s, P0, &STORM_QUEEN_OF_WAKANDA);
    let (bear, memnite) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &MEMNITE));
    let s = attack(&s, P0, &[storm, bear], P1);
    let s = if s.pending.is_some() {
        for bad in [storm, memnite] {
            assert!(
                apply(
                    &s,
                    GameAction::ChooseTargets {
                        player: P0,
                        targets: vec![Target::Object(bad)]
                    },
                    &ApplyFlags::NONE
                )
                .is_err(),
                "another target attacking creature"
            );
        }
        choose_targets(&s, P0, vec![Target::Object(bear)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bear), (6, 2));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

#[test]
fn storm_queen_of_wakanda_strikes_flyers_attacking_you() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STORM_QUEEN_OF_WAKANDA])
        .permanent(P0, test_jace())
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .build();
    let (angel, bear) = (bf(&s, P1, &SERRA_ANGEL), bf(&s, P1, &BEAR_CUB));
    let storm = bf(&s, P0, &STORM_QUEEN_OF_WAKANDA);
    let jace = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| *id != storm)
        .unwrap();
    let on_jace = act(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![AttackDeclaration {
                attacker: angel,
                target: AttackTarget::Planeswalker(jace),
            }],
        )
        .build(),
    );
    assert!(
        on_jace.stack.is_empty(),
        "attacking a planeswalker, not you"
    );
    let s = attack(&s, P1, &[angel, bear], P0);
    assert_eq!(s.stack.len(), 1, "only the flyer");
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.object(bear).is_some());
}

#[test]
fn tchalla_the_black_panther_mines_vibranium() {
    let s = multicolor_table()
        .hand(P0, &[TCHALLA_THE_BLACK_PANTHER, HEDRON_ARCHIVE, SOL_RING])
        .build();
    let s = resolve_stack(&multicolor_cast(&s, &TCHALLA_THE_BLACK_PANTHER, vec![]));
    let vibranium = s.find_on_battlefield_named(P0, "Vibranium Token").unwrap();
    assert!(s.object(vibranium).unwrap().tapped);
    assert!(s.has_keyword(vibranium, Keyword::Indestructible));
    let panther = bf(&s, P0, &TCHALLA_THE_BLACK_PANTHER);
    assert_eq!(
        multicolor_cast(&s, &SOL_RING, vec![]).stack.len(),
        1,
        "mana value 1"
    );
    let s = resolve_top(&multicolor_cast(&s, &HEDRON_ARCHIVE, vec![]));
    assert_eq!(multicolor_plus_ones(&s, panther), 2);

    let s = multicolor_combat()
        .battlefield(P0, &[TCHALLA_THE_BLACK_PANTHER])
        .build();
    let panther = bf(&s, P0, &TCHALLA_THE_BLACK_PANTHER);
    let s = resolve_top(&attack(&s, P0, &[panther], P1));
    assert_eq!(multicolor_named(&s, P0, "Vibranium Token"), 1);
}

#[test]
fn the_fantastic_four_choose_each_mode_once_a_turn() {
    let s = multicolor_table()
        .battlefield(P0, &[THE_FANTASTIC_FOUR])
        .hand(
            P0,
            &[
                HEDRON_ARCHIVE,
                HEDRON_ARCHIVE,
                HEDRON_ARCHIVE,
                HEDRON_ARCHIVE,
                HEDRON_ARCHIVE,
            ],
        )
        .build();
    let four = bf(&s, P0, &THE_FANTASTIC_FOUR);
    let available = |s: &GameState| match &s.pending {
        Some(Decision::TriggerMode { available, .. }) => available.clone(),
        other => panic!("expected the modes, got {other:?}"),
    };
    let cast_one = |s: &GameState| multicolor_cast(s, &HEDRON_ARCHIVE, vec![]);
    let s = cast_one(&s);
    assert_eq!(available(&s), vec![0, 1, 2, 3]);
    let s = resolve_stack(&option(&s, P0, 0));
    let wall = s.find_on_battlefield_named(P0, "Wall Token").unwrap();
    assert_eq!(pt(&s, wall), (0, 4));
    assert!(s.has_keyword(wall, Keyword::Defender));
    let s = cast_one(&s);
    assert_eq!(available(&s), vec![1, 2, 3]);
    let s = resolve_stack(&option(&s, P0, 1));
    assert_eq!(s.player(P1).life, 17);
    let s = option(&cast_one(&s), P0, 2);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(four)]));
    assert_eq!(multicolor_plus_ones(&s, four), 2);
    // Only one is left: chosen, or offered alone.
    let hand = multicolor_hand(&s, P0);
    let s = cast_one(&s);
    let s = if s.pending.is_some() {
        assert_eq!(available(&s), vec![3]);
        option(&s, P0, 3)
    } else {
        s
    };
    let s = resolve_stack(&s);
    assert_eq!(multicolor_hand(&s, P0), hand, "one cast, one drawn");
    // Nothing left to choose this turn (603.3c).
    let s = cast_one(&s);
    assert_eq!(s.pending, None);
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn the_fantastic_four_look_for_a_four_and_trigger_entering() {
    // Power 4, toughness 4, mana value 4, and none of them.
    for (card, triggers) in [
        (SERRA_ANGEL, true),
        (GIANT_SPIDER, true),
        (HILL_GIANT, true),
        (GERT_AND_OLD_LACE_RUNAWAYS, true),
        (BEAR_CUB, false),
        (DIVINATION, false),
        (CRAW_WURM, true),
    ] {
        let s = multicolor_table()
            .battlefield(P0, &[THE_FANTASTIC_FOUR])
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let s = multicolor_cast(&s, &card, vec![]);
        assert_eq!(s.pending.is_some(), triggers, "{card}");
    }
    let s = multicolor_table().hand(P0, &[THE_FANTASTIC_FOUR]).build();
    let s = multicolor_cast(&s, &THE_FANTASTIC_FOUR, vec![]);
    assert_eq!(s.pending, None, "not on the battlefield as it's cast");
    let s = resolve_top(&option(&resolve_top(&s), P0, 3));
    assert_eq!(multicolor_hand(&s, P0), 1);
}

#[test]
fn the_squadron_sinister_lead_other_villains() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_SQUADRON_SINISTER, HYDRA_TROOPERS, BEAR_CUB])
        .battlefield(P1, &[HYDRA_TROOPERS])
        .build();
    let troopers = bf(&s, P0, &HYDRA_TROOPERS);
    assert_eq!(pt(&s, troopers), (5, 4));
    assert!(s.has_keyword(troopers, Keyword::Flying));
    assert!(s.has_keyword(troopers, Keyword::Haste));
    assert_eq!(pt(&s, bf(&s, P0, &THE_SQUADRON_SINISTER)), (5, 5));
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &HYDRA_TROOPERS)), (3, 2));
}

#[test]
fn the_squadron_sinister_have_mayhem() {
    let mayhem = Payment {
        alternative: Some(AlternativeCost::Mayhem),
        ..Payment::from_pool()
    };
    let s = multicolor_table()
        .graveyard(P0, &[THE_SQUADRON_SINISTER])
        .build();
    let card = s.find_in_graveyard(P0, &THE_SQUADRON_SINISTER).unwrap();
    assert!(
        cast_from(&s, P0, card, vec![], mayhem.clone()).is_err(),
        "it wasn't discarded this turn"
    );
    let s = multicolor_table()
        .hand(P0, &[TORMENTING_VOICE, THE_SQUADRON_SINISTER])
        .build();
    let card = s.find_in_hand(P0, &THE_SQUADRON_SINISTER).unwrap();
    let s = multicolor_cast_discarding(&s, &TORMENTING_VOICE, card);
    let card = s.find_in_graveyard(P0, &THE_SQUADRON_SINISTER).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], mayhem).unwrap());
    assert!(s.find_on_battlefield(P0, &THE_SQUADRON_SINISTER).is_some());
}

#[test]
fn tiger_shark_abyssal_hunter_connives_and_slips_by() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TIGER_SHARK_ABYSSAL_HUNTER, FOREST])
        .library(P0, &[SERRA_ANGEL, ISLAND])
        .build();
    let s = resolve_top(&resolve_top(&multicolor_cast(
        &s,
        &TIGER_SHARK_ABYSSAL_HUNTER,
        vec![],
    )));
    let shark = bf(&s, P0, &TIGER_SHARK_ABYSSAL_HUNTER);
    let land = choose(&s, P0, vec![s.find_in_hand(P0, &FOREST).unwrap()]);
    assert_eq!(multicolor_plus_ones(&land, shark), 0);
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &SERRA_ANGEL).unwrap()]);
    assert_eq!(multicolor_plus_ones(&s, shark), 1);
    assert!(!s.cant_be_blocked(shark));
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &TIGER_SHARK_ABYSSAL_HUNTER,
            "can't be blocked",
            vec![],
        )
        .unwrap(),
    );
    assert!(s.cant_be_blocked(shark));

    let s = multicolor_combat()
        .battlefield(P0, &[TIGER_SHARK_ABYSSAL_HUNTER])
        .build();
    let shark = bf(&s, P0, &TIGER_SHARK_ABYSSAL_HUNTER);
    let s = resolve_stack(&attack(&s, P0, &[shark], P1));
    assert_eq!(s.player(P0).graveyard.len(), 1, "drawn, then discarded");
}

#[test]
fn typhoid_mary_fractured_acts_at_random_without_a_discard() {
    let mut seen = [false; 3];
    for seed in 0..40 {
        let s = multicolor_combat()
            .seed(seed)
            .battlefield(P0, &[TYPHOID_MARY_FRACTURED])
            .build();
        let mary = bf(&s, P0, &TYPHOID_MARY_FRACTURED);
        let s = attack(&s, P0, &[mary], P1);
        assert_eq!(s.pending, None, "nobody chooses");
        assert_eq!(s.stack.len(), 1);
        let s = resolve_top(&s);
        let did = [
            multicolor_named(&s, P0, "Treasure Token") == 1,
            multicolor_hand(&s, P0) == 1,
            (s.player(P0).life, s.player(P1).life) == (22, 18),
        ];
        assert_eq!(did.iter().filter(|d| **d).count(), 1);
        for (seen, did) in seen.iter_mut().zip(did) {
            *seen |= did;
        }
    }
    assert_eq!(seen, [true; 3]);
}

#[test]
fn typhoid_mary_fractured_lets_you_choose_after_a_discard() {
    let s = multicolor_table()
        .battlefield(P0, &[TYPHOID_MARY_FRACTURED])
        .hand(P0, &[TORMENTING_VOICE, FOREST])
        .build();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = multicolor_cast_discarding(&s, &TORMENTING_VOICE, forest);
    let mary = bf(&s, P0, &TYPHOID_MARY_FRACTURED);
    let s = attack(&to_declare_attackers(&s), P0, &[mary], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let drain = option(&s, P0, 2);
    assert_eq!(drain.stack.len(), 1, "one ability");
    let drain = resolve_top(&drain);
    assert_eq!((drain.player(P0).life, drain.player(P1).life), (22, 18));
    let treasure = resolve_top(&option(&s, P0, 0));
    assert_eq!(multicolor_named(&treasure, P0, "Treasure Token"), 1);
}

#[test]
fn ultron_unlimited_builds_as_your_creatures_connive() {
    let s = multicolor_combat()
        .battlefield(P0, &[ULTRON_UNLIMITED])
        .hand(P0, &[FOREST])
        .build();
    let ultron = bf(&s, P0, &ULTRON_UNLIMITED);
    let s = resolve_top(&attack(&s, P0, &[ultron], P1));
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &FOREST).unwrap()]);
    assert_eq!(s.stack.len(), 1, "he connived");
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert_eq!(multicolor_named(&declined, P0, "Robot Villain Token"), 0);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let robot = s
        .find_on_battlefield_named(P0, "Robot Villain Token")
        .unwrap();
    assert_eq!(pt(&s, robot), (2, 2));
    let is = s.characteristics(robot).unwrap();
    assert!(is.has_type(CardType::Artifact) && is.has_subtype("Villain"));
}

#[test]
fn ultron_unlimited_watches_any_creature_you_control() {
    let s = multicolor_table()
        .battlefield(P0, &[ULTRON_UNLIMITED])
        .hand(P0, &[MADAME_MASQUE, FOREST])
        .build();
    let s = resolve_top(&resolve_top(&multicolor_cast(&s, &MADAME_MASQUE, vec![])));
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &FOREST).unwrap()]);
    assert_eq!(s.stack.len(), 1);
    let s = pay(&resolve_top(&s), P0, Some(Payment::from_pool()));
    assert_eq!(multicolor_named(&s, P0, "Robot Villain Token"), 1);
}

#[test]
fn wakandan_tusker_rests_well() {
    let s = multicolor_combat()
        .battlefield(P0, &[WAKANDAN_TUSKER, BEAR_CUB])
        .build();
    let (tusker, bear) = (bf(&s, P0, &WAKANDAN_TUSKER), bf(&s, P0, &BEAR_CUB));
    assert!(attack(&s, P0, &[bear], P1).stack.is_empty());
    let s = resolve_top(&attack(&s, P0, &[tusker], P1));
    assert_eq!(s.player(P0).life, 21);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).library.last(), Some(&top));
}

#[test]
fn war_machine_james_rhodes_taps_up_to_one_creature() {
    let s = multicolor_combat()
        .battlefield(P0, &[WAR_MACHINE_JAMES_RHODES])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P0, &[bf(&s, P0, &WAR_MACHINE_JAMES_RHODES)], P1);
    let tapped = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(tapped.object(bear).unwrap().tapped);
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert!(!none.object(bear).unwrap().tapped);
}

#[test]
fn willie_lumpkin_postman_trades_a_card_for_peace() {
    let s = Scenario::new()
        .battlefield(P0, &[WILLIE_LUMPKIN_POSTMAN])
        .permanent(P0, test_jace())
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let willie = bf(&s, P0, &WILLIE_LUMPKIN_POSTMAN);
    let bear = bf(&s, P1, &BEAR_CUB);
    let jace = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| *id != willie)
        .unwrap();
    assert!(s.cant_be_blocked(willie));
    let s = resolve_top(&hit_unblocked(&s, willie));
    assert_eq!(multicolor_hand(&s, P0), 1);
    let their_attack = |s: &GameState, turn: u32| {
        advance_until(s, |s| {
            s.turn.number == turn && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    // They decline: attacks are allowed.
    let declined = option(&s, P1, 0);
    assert_eq!(multicolor_hand(&declined, P1), 0);
    let a = their_attack(&declined, 2);
    assert!(try_declare_attack(&a, P1, &[bear], P0).is_ok());
    // They draw: no attacking you or your permanents next turn...
    let drew = option(&s, P1, 1);
    assert_eq!(multicolor_hand(&drew, P1), 1);
    let a = advance_until(&drew, |s| {
        s.turn.number == 2
            && (s.turn.step == Step::PostcombatMain
                || matches!(s.pending, Some(Decision::DeclareAttackers { .. })))
    });
    if matches!(a.pending, Some(Decision::DeclareAttackers { .. })) {
        assert!(try_declare_attack(&a, P1, &[bear], P0).is_err());
        let at_jace = GameAction::declare_attackers(
            P1,
            vec![AttackDeclaration {
                attacker: bear,
                target: AttackTarget::Planeswalker(jace),
            }],
        )
        .build();
        assert!(apply(&a, at_jace, &ApplyFlags::NONE).is_err());
    }
    // ... and the turn after that one it's over.
    let a = their_attack(&a, 4);
    assert!(try_declare_attack(&a, P1, &[bear], P0).is_ok());
}

/// What Captain Marvel has after answering `answer` to her one trigger, and
/// then the state.
fn multicolor_marvel(s: &GameState, answer: usize) -> GameState {
    assert_eq!(s.stack.len(), 1, "one trigger");
    let s = option(&resolve_top(s), P0, answer);
    assert_eq!(s.pending, None);
    s
}

#[test]
fn captain_marvel_apex_avenger_shares_your_counters() {
    let s = multicolor_table()
        .battlefield(P0, &[CAPTAIN_MARVEL_APEX_AVENGER, BEAR_CUB, KREE_COMMANDOS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[INCREASING_SAVAGERY, TRAVEL_PREPARATIONS])
        .build();
    let marvel = bf(&s, P0, &CAPTAIN_MARVEL_APEX_AVENGER);
    for keyword in [
        Keyword::Flying,
        Keyword::DoubleStrike,
        Keyword::Indestructible,
    ] {
        assert!(s.has_keyword(marvel, keyword));
    }
    let (bear, kree, giant) = (
        bf(&s, P0, &BEAR_CUB),
        bf(&s, P0, &KREE_COMMANDOS),
        bf(&s, P1, &HILL_GIANT),
    );
    // Kree Commandos' prowess resolves before the spell.
    let through = |card: &OracleId, targets: Vec<Target>| {
        let mut s = multicolor_cast(&s, card, targets);
        while s.find_in_graveyard(P0, card).is_none() {
            s = resolve_top(&s);
        }
        s
    };
    let savage = |on: ObjectId| through(&INCREASING_SAVAGERY, vec![Target::Object(on)]);
    let five = savage(bear);
    assert_eq!(
        multicolor_plus_ones(&multicolor_marvel(&five, 1), marvel),
        5
    );
    assert_eq!(
        multicolor_plus_ones(&multicolor_marvel(&five, 0), marvel),
        0
    );
    // Any other creature, an opponent's too.
    assert_eq!(
        multicolor_plus_ones(&multicolor_marvel(&savage(giant), 1), marvel),
        5
    );
    // Not a Kree, nor herself.
    assert!(savage(marvel).stack.is_empty(), "another creature");
    let on_kree = savage(kree);
    assert!(on_kree.stack.is_empty());
    assert_eq!(multicolor_plus_ones(&on_kree, kree), 5);
    assert_eq!(multicolor_plus_ones(&on_kree, marvel), 0);
    // Two creatures: once for each (603.2c).
    let two = through(
        &TRAVEL_PREPARATIONS,
        vec![Target::Object(bear), Target::Object(giant)],
    );
    assert_eq!(two.stack.len(), 2);
    let two = option(&resolve_top(&two), P0, 1);
    let two = option(&resolve_top(&two), P0, 0);
    assert_eq!(multicolor_plus_ones(&two, marvel), 1);
}

#[test]
fn captain_marvel_apex_avenger_copies_every_kind_put_at_once() {
    let oil = CounterKind::Named("oil".into());
    let s = multicolor_table()
        .battlefield(P0, &[CAPTAIN_MARVEL_APEX_AVENGER, BEAR_CUB, SOL_RING])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &BEAR_CUB, oil.clone(), 3)
        .counters(P0, &SOL_RING, oil.clone(), 1)
        .hand(P0, &[STEADY_PROGRESS])
        .build();
    let marvel = bf(&s, P0, &CAPTAIN_MARVEL_APEX_AVENGER);
    let (bear, ring) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &SOL_RING));
    let s = resolve_top(&multicolor_cast(&s, &STEADY_PROGRESS, vec![]));
    let s = choose_targets(&s, P0, vec![Target::Object(bear), Target::Object(ring)]);
    assert_eq!(s.object(ring).unwrap().counter(&oil), 2);
    // One more of each kind on the Cub: that many go on her; the Ring isn't a
    // creature.
    let s = multicolor_marvel(&s, 1);
    assert_eq!(multicolor_plus_ones(&s, marvel), 1);
    assert_eq!(s.object(marvel).unwrap().counter(&oil), 1);
}

#[test]
fn captain_marvel_apex_avenger_triggers_once_for_two_kinds_in_one_instruction() {
    // "Put a +1/+1 counter and a lifelink counter on target creature."
    let s = multicolor_table()
        .battlefield(P0, &[CAPTAIN_MARVEL_APEX_AVENGER, BEAR_CUB])
        .hand(P0, &[UNEXPECTED_FANGS])
        .build();
    let marvel = bf(&s, P0, &CAPTAIN_MARVEL_APEX_AVENGER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&multicolor_cast(
        &s,
        &UNEXPECTED_FANGS,
        vec![Target::Object(bear)],
    ));
    let s = multicolor_marvel(&s, 1);
    assert_eq!(multicolor_plus_ones(&s, marvel), 1);
    assert!(s.has_keyword(marvel, Keyword::Lifelink));
}

#[test]
fn captain_marvel_apex_avenger_ignores_counters_an_opponent_puts() {
    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .battlefield(P0, &[CAPTAIN_MARVEL_APEX_AVENGER, BEAR_CUB])
        .hand(P1, &[INCREASING_SAVAGERY])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P1,
        &INCREASING_SAVAGERY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
}

#[test]
fn captain_marvel_apex_avenger_sees_counters_a_creature_enters_with() {
    // Rule 122.6: entering with counters is putting them on it.
    let s = multicolor_table()
        .battlefield(P0, &[CAPTAIN_MARVEL_APEX_AVENGER])
        .hand(P0, &[HELICA_GLIDER])
        .build();
    let marvel = bf(&s, P0, &CAPTAIN_MARVEL_APEX_AVENGER);
    let s = option(
        &resolve_top(&multicolor_cast(&s, &HELICA_GLIDER, vec![])),
        P0,
        1,
    );
    let s = multicolor_marvel(&s, 1);
    assert!(s.has_keyword(marvel, Keyword::FirstStrike));
}

#[test]
fn astonishing_spider_man_can_discard_an_empty_hand() {
    // Rule 701.9b: an empty hand can be discarded; the card discarded before
    // is counted.
    let s = multicolor_table()
        .battlefield(P0, &[ASTONISHING_SPIDER_MAN])
        .hand(P0, &[TORMENTING_VOICE, FOREST, OPT])
        .library(P0, &[SHOCK, SHOCK])
        .build();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let mut s = multicolor_cast_discarding(&s, &TORMENTING_VOICE, forest);
    s.player_mut(P0).hand.clear();
    let spider = bf(&s, P0, &ASTONISHING_SPIDER_MAN);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[spider], P1));
    let s = option(&s, P0, 1);
    assert_eq!(multicolor_hand(&s, P0), 1);
}

#[test]
fn archnemesis_drains_the_player_it_enchanted_after_leaving() {
    let s = multicolor_archnemesis(
        multicolor_table()
            .battlefield(P0, &[BEAR_CUB, PLAINS, PLAINS])
            .hand(P0, &[DISENCHANT]),
    );
    let bear = bf(&s, P0, &BEAR_CUB);
    let aura = bf(&s, P0, &ARCHNEMESIS);
    let s = attack(&to_declare_attackers(&s), P0, &[bear], P1);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(aura)],
        Payment::tap(&plains),
    ));
    assert!(s.find_on_battlefield(P0, &ARCHNEMESIS).is_none());
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

#[test]
fn black_bolt_inhuman_king_speaks_when_an_ability_targets_him() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BLACK_BOLT_INHUMAN_KING])
        .battlefield(P1, &[PRODIGAL_SORCERER, HILL_GIANT])
        .build();
    let king = bf(&s, P0, &BLACK_BOLT_INHUMAN_KING);
    let sorcerer = bf(&s, P1, &PRODIGAL_SORCERER);
    let i = ability_index(&s, sorcerer, "1 damage");
    let s = activate(
        &s,
        P1,
        sorcerer,
        i,
        vec![Target::Object(king)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bf(&s, P1, &HILL_GIANT))],
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

#[test]
fn brawn_amadeus_cho_costs_less_the_turn_he_enters() {
    // {4}{G/U} less {1}{G/U} (702.193): {3}.
    let at = |green: u32, entered: bool| {
        let s = Scenario::new()
            .unknown_library(P0, 5)
            .hand(P0, &[BRAWN_AMADEUS_CHO, FOREST])
            .mana(P0, ManaType::Green, green)
            .build();
        if entered {
            return resolve_stack(&multicolor_cast(&s, &BRAWN_AMADEUS_CHO, vec![]));
        }
        Scenario::new()
            .battlefield(P0, &[BRAWN_AMADEUS_CHO])
            .hand(P0, &[FOREST])
            .mana(P0, ManaType::Green, green)
            .build()
    };
    let up = |s: &GameState| use_ability(s, P0, &BRAWN_AMADEUS_CHO, "Power-up", vec![]);
    assert!(up(&at(4, true)).is_err());
    assert!(up(&at(5, true)).is_ok(), "two for him, three for this");
    assert!(up(&at(4, false)).is_err());
    assert!(up(&at(5, false)).is_ok());
}

#[test]
fn cosmic_crucible_gives_mana_only_in_your_first_main_phase() {
    let s = Scenario::new()
        .battlefield(P0, &[COSMIC_CRUCIBLE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.stack.is_empty());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.stack.is_empty(), "an opponent's");
}

#[test]
fn first_family_counts_a_color_once_however_it_is_found() {
    // A countered spell was still cast; a multicolored permanent is each of
    // its colors; a colorless one is none.
    let s = multicolor_table()
        .battlefield(
            P0,
            &[ABSORBING_MAN_AND_TITANIA, DIRECTOR_NICK_FURY, SOL_RING],
        )
        .hand(P0, &[FIRST_FAMILY])
        .build();
    let s = resolve_top(&multicolor_cast(&s, &FIRST_FAMILY, vec![]));
    assert_eq!(multicolor_hand(&s, P0), 4, "white, blue, red, green");
    assert_eq!(s.player(P0).life, 24);
    // An opponent's spells don't count: P1's red Shock.
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .active_player(P1)
        .unknown_library(P0, 10)
        .hand(P0, &[FIRST_FAMILY])
        .hand(P1, &[SHOCK])
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&multicolor_cast(&s, &FIRST_FAMILY, vec![]));
    assert_eq!(multicolor_hand(&s, P0), 2);
}

#[test]
fn iceman_and_firestar_answer_a_blue_and_red_spell_twice() {
    let s = multicolor_table()
        .battlefield(P0, &[ICEMAN_AND_FIRESTAR])
        .hand(P0, &[ANT_MAN_ELUSIVE_AVENGER])
        .build();
    let s = multicolor_cast(&s, &ANT_MAN_ELUSIVE_AVENGER, vec![]);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![])
    } else {
        s
    };
    assert_eq!(s.stack.len(), 3);
}

#[test]
fn kang_prime_exiles_a_library_of_lands() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KANG_PRIME])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let kang = bf(&s, P0, &KANG_PRIME);
    let s = resolve_stack(&attack(&s, P0, &[kang], P1));
    assert_eq!(s.exile.len(), 2);
    for id in &s.exile {
        assert_eq!(s.object(*id).unwrap().counter(&CounterKind::time()), 0);
        assert!(
            s.abilities_of(*id)
                .iter()
                .all(|a| !matches!(a, Ability::Suspend(_)))
        );
    }
}

#[test]
fn love_on_the_battlefield_counts_creatures_whatever_they_attack() {
    let s = multicolor_combat()
        .battlefield(P0, &[LOVE_ON_THE_BATTLEFIELD, BEAR_CUB, HILL_GIANT])
        .permanent(P1, test_jace())
        .build();
    let (bear, giant) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &HILL_GIANT));
    let jace = s.permanents_controlled_by(P1)[0];
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![
                AttackDeclaration {
                    attacker: bear,
                    target: AttackTarget::Player(P1),
                },
                AttackDeclaration {
                    attacker: giant,
                    target: AttackTarget::Planeswalker(jace),
                },
            ],
        )
        .build(),
    );
    assert_eq!(s.stack.len(), 1);
    let s = advance_until(&resolve_top(&s), |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(multicolor_plus_ones(&s, bear), 1);
    assert_eq!(
        multicolor_plus_ones(&s, giant),
        0,
        "a planeswalker isn't a player"
    );
}

#[test]
fn namor_atlantean_king_leads_only_against_the_player() {
    let s = multicolor_combat()
        .life(P1, 25)
        .battlefield(P0, &[NAMOR_ATLANTEAN_KING, BEAR_CUB, MEMNITE])
        .permanent(P1, test_jace())
        .build();
    let (namor, bear, memnite) = (
        bf(&s, P0, &NAMOR_ATLANTEAN_KING),
        bf(&s, P0, &BEAR_CUB),
        bf(&s, P0, &MEMNITE),
    );
    let jace = s.permanents_controlled_by(P1)[0];
    let go = |at: [(ObjectId, AttackTarget); 3]| {
        act(
            &s,
            GameAction::declare_attackers(
                P0,
                at.into_iter()
                    .map(|(attacker, target)| AttackDeclaration { attacker, target })
                    .collect(),
            )
            .build(),
        )
    };
    let (player, walker) = (AttackTarget::Player(P1), AttackTarget::Planeswalker(jace));
    let on_jace = go([(namor, walker), (bear, player), (memnite, player)]);
    assert!(on_jace.stack.is_empty(), "he attacks a planeswalker");
    let s = resolve_stack(&go([(namor, player), (bear, player), (memnite, walker)]));
    assert_eq!(pt(&s, bear), (4, 2));
    assert_eq!(pt(&s, memnite), (1, 1), "attacking that player");
}

#[test]
fn the_fantastic_four_count_a_vehicle_cards_printed_power() {
    // Rule 208.3: Heart of Kiran, mana value 2, is a 4/4 on the stack.
    let s = multicolor_table()
        .battlefield(P0, &[THE_FANTASTIC_FOUR])
        .hand(P0, &[HEART_OF_KIRAN])
        .build();
    let s = multicolor_cast(&s, &HEART_OF_KIRAN, vec![]);
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
}

#[test]
fn scarlet_witch_chaotic_avenger_hides_her_hoard_from_the_opponent() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SCARLET_WITCH_CHAOTIC_AVENGER])
        .library(P0, &[FOREST, HILL_GIANT, SHOCK])
        .build();
    let witch = bf(&s, P0, &SCARLET_WITCH_CHAOTIC_AVENGER);
    let s = resolve_top(&hit_unblocked(&s, witch));
    assert_eq!(s.exile.len(), 2);
    let forest = exiled(&s, &FOREST);
    let names = |p: PlayerId| {
        s.view_for(p)
            .object(forest)
            .is_some_and(|o| o.card.name == "Forest")
    };
    assert!(names(P0), "looked at");
    assert!(!names(P1));
    // Neither can be cast: a land, and a creature that isn't a Hero.
    assert!(cast_from(&s, P0, exiled(&s, &HILL_GIANT), vec![], free()).is_err());
}

#[test]
fn storm_queen_of_wakanda_uses_her_power_as_it_resolves() {
    let s = multicolor_combat()
        .battlefield(P0, &[STORM_QUEEN_OF_WAKANDA, BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH])
        .build();
    let (storm, bear) = (bf(&s, P0, &STORM_QUEEN_OF_WAKANDA), bf(&s, P0, &BEAR_CUB));
    let s = attack(&s, P0, &[storm, bear], P1);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(bear)])
    } else {
        s
    };
    let s = resolve_top(&multicolor_cast(
        &s,
        &GIANT_GROWTH,
        vec![Target::Object(storm)],
    ));
    assert_eq!(pt(&resolve_top(&s), bear), (9, 2));
}

#[test]
fn ultron_unlimited_ignores_an_opponents_conniving() {
    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .unknown_library(P1, 5)
        .battlefield(P0, &[ULTRON_UNLIMITED])
        .hand(P1, &[MADAME_MASQUE, FOREST])
        .build();
    let s = cast(&s, P1, &MADAME_MASQUE, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let s = choose(&s, P1, vec![s.find_in_hand(P1, &FOREST).unwrap()]);
    assert!(s.stack.is_empty());
}

#[test]
fn captain_marvel_apex_avenger_checks_for_a_kree_again() {
    // Rule 603.4: a creature that became a Kree before the ability resolves.
    let kree_now = CardDefinition::instant(OracleId::new("test-kree-now"), "Kree Now", "{0}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_subtypes: vec!["Kree".into()],
                    ..Default::default()
                }),
            ),
        );
    let s = multicolor_table()
        .battlefield(P0, &[CAPTAIN_MARVEL_APEX_AVENGER, BEAR_CUB])
        .hand(P0, &[INCREASING_SAVAGERY])
        .card_in_hand(P0, kree_now)
        .build();
    let marvel = bf(&s, P0, &CAPTAIN_MARVEL_APEX_AVENGER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&multicolor_cast(
        &s,
        &INCREASING_SAVAGERY,
        vec![Target::Object(bear)],
    ));
    let s = resolve_top(&multicolor_cast(
        &s,
        &OracleId::new("test-kree-now"),
        vec![Target::Object(bear)],
    ));
    let s = resolve_top(&s);
    assert_eq!(s.pending, None);
    assert_eq!(multicolor_plus_ones(&s, marvel), 0);
}

#[test]
fn power_pack_exiles_a_spell_chosen_at_random() {
    let mut seen = [false; 2];
    for seed in 0..30 {
        let s = multicolor_table()
            .seed(seed)
            .battlefield(P0, &[POWER_PACK])
            .graveyard(P0, &[LIGHTNING_BOLT, DIVINATION, BEAR_CUB])
            .build();
        let s = hit_unblocked(&s, bf(&s, P0, &POWER_PACK));
        assert_eq!(s.pending, None, "nobody chooses");
        let s = resolve_stack(&s);
        assert_eq!(s.exile.len(), 1);
        let name = s.object(s.exile[0]).unwrap().card.name.clone();
        seen[usize::from(name == "Divination")] = true;
        assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    }
    assert_eq!(seen, [true; 2]);
}

#[test]
fn captain_america_team_leader_grows_though_the_hero_is_gone() {
    let s = multicolor_table()
        .battlefield(P0, &[CAPTAIN_AMERICA_TEAM_LEADER])
        .hand(P0, &[HERO_IN_TRAINING, MURDER])
        .build();
    let cap = bf(&s, P0, &CAPTAIN_AMERICA_TEAM_LEADER);
    let s = resolve_top(&multicolor_cast(&s, &HERO_IN_TRAINING, vec![]));
    let hero = bf(&s, P0, &HERO_IN_TRAINING);
    let s = resolve_stack(&multicolor_cast(&s, &MURDER, vec![Target::Object(hero)]));
    assert!(s.find_in_graveyard(P0, &HERO_IN_TRAINING).is_some());
    assert_eq!(multicolor_plus_ones(&s, cap), 1);
}

#[test]
fn storm_queen_of_wakanda_strikes_with_her_last_known_power() {
    // Rules 113.7a / 608.2h: killed in response, she still deals 4.
    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STORM_QUEEN_OF_WAKANDA])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P1, &[MURDER])
        .build();
    let (storm, angel) = (
        bf(&s, P0, &STORM_QUEEN_OF_WAKANDA),
        bf(&s, P1, &SERRA_ANGEL),
    );
    let s = attack(&s, P1, &[angel], P0);
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(storm)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &STORM_QUEEN_OF_WAKANDA).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

// ----- The monarch (rule 726) --------------------------------------------------

#[test]
fn okoye_makes_you_the_monarch() {
    let s = multicolor_table()
        .hand(P0, &[OKOYE_MIGHTY_AND_ADORED])
        .build();
    let s = resolve_stack(&multicolor_cast(&s, &OKOYE_MIGHTY_AND_ADORED, vec![]));
    assert_eq!(s.monarch, Some(P0));
}

#[test]
fn okoye_strengthens_that_creature_against_the_monarch() {
    let after = |monarch: Option<PlayerId>, passed: Option<PlayerId>| {
        let mut s = multicolor_table()
            .battlefield(P0, &[OKOYE_MIGHTY_AND_ADORED, GRIZZLY_BEARS])
            .build();
        s.monarch = monarch;
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let okoye = bf(&s, P0, &OKOYE_MIGHTY_AND_ADORED);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        });
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
        let mut s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        // Who the monarch is matters as it attacks.
        s.monarch = passed;
        let s = attack(&s, P0, &[bears, okoye], P1);
        let triggers = s.stack.len();
        let s = resolve_stack(&s);
        assert_eq!(pt(&s, bears), (3, 3));
        assert!(!s.has_keyword(okoye, Keyword::DoubleStrike));
        let strong = s.has_keyword(bears, Keyword::DoubleStrike);
        assert_eq!(strong, s.has_keyword(bears, Keyword::Trample));
        (triggers, strong)
    };
    assert_eq!(after(None, Some(P1)), (1, true));
    assert_eq!(after(Some(P1), Some(P1)), (1, true));
    assert_eq!(after(Some(P1), Some(P0)), (0, false));
    assert_eq!(after(None, None), (0, false));
}

#[test]
fn tchaka_mills_and_takes_an_artifact_or_land() {
    let s = plenty(Scenario::new(), P0)
        .library(P0, &[FOREST, GRIZZLY_BEARS, SOL_RING, HILL_GIANT])
        .hand(P0, &[TCHAKA_VENERABLE_KING])
        .build();
    let s = resolve_top(&multicolor_cast(&s, &TCHAKA_VENERABLE_KING, vec![]));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let pick = |cards: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: cards,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(vec![bears]).is_err());
    assert!(pick(vec![]).unwrap().player(P0).hand.is_empty(), "you may");
    let s = pick(vec![ring]).unwrap();
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

#[test]
fn tchaka_crowns_you_from_the_graveyard_with_your_commander() {
    let position = |card: CardDefinition, commander: bool| {
        let sc = multicolor_table().card_in_graveyard(P0, card);
        if commander {
            sc.battlefield(P0, &[GRIZZLY_BEARS]).build()
        } else {
            sc.battlefield(P1, &[GRIZZLY_BEARS]).build()
        }
    };
    let crown = |s: &GameState| {
        let king = s.find_in_graveyard(P0, &TCHAKA_VENERABLE_KING).unwrap();
        activate(s, P0, king, 1, vec![], Payment::from_pool())
    };
    let s = crown(&position(with_commanders(&TCHAKA_VENERABLE_KING), true)).unwrap();
    exiled(&s, &TCHAKA_VENERABLE_KING);
    assert_eq!(resolve_top(&s).monarch, Some(P0));
    assert!(crown(&position(with_commanders(&TCHAKA_VENERABLE_KING), false)).is_err());
    let real = cards::card(&TCHAKA_VENERABLE_KING).unwrap();
    assert!(crown(&position(real, true)).is_err(), "no commanders");
}
