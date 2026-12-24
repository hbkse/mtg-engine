//! Behaviour tests for the red Battlebond (BBD) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn hand(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

/// P0's `attackers` attack P1.
fn attacks(s: &GameState, attackers: &[&OracleId]) -> GameState {
    let s = to_declare_attackers(s);
    let ids: Vec<ObjectId> = attackers.iter().map(|c| bf(&s, P0, c)).collect();
    attack(&s, P0, &ids, P1)
}

fn combat_begins(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::BeginningOfCombat && (s.pending.is_some() || !s.stack.is_empty())
    })
}

/// Rowan's +2: in that player's next turn, not before or after, each
/// creature they control attacks if able, one that arrived later included.
#[test]
fn rowan_kenrith_makes_the_next_turns_creatures_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[ROWAN_KENRITH])
        .battlefield(P1, &[GRIZZLY_BEARS, MOUNTAIN, MOUNTAIN, FOREST])
        .hand(P1, &[RAGING_GOBLIN])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = use_ability(&s, P0, &ROWAN_KENRITH, "+2:", vec![Target::Player(P1)]);
    let s = resolve_top(&s.unwrap());
    let main = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
        })
    };
    let s = main(&s);
    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = cast(&s, P1, &RAGING_GOBLIN, vec![], Payment::tap(&[mountain]));
    let s = resolve_top(&s);
    let goblin = bf(&s, P1, &RAGING_GOBLIN);
    let s = to_declare_attackers(&s);
    for some in [&[][..], &[bears][..], &[goblin][..]] {
        assert!(try_declare_attack(&s, P1, some, P0).is_err());
    }
    let s = attack(&s, P1, &[bears, goblin], P0);
    // Their turn after that is their own.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    let s = to_declare_attackers(&main(&s));
    assert!(try_declare_attack(&s, P1, &[], P0).is_ok());
}

/// Rowan's −2: only the tapped creatures of the target player.
#[test]
fn rowan_kenriths_minus_two_burns_tapped_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[ROWAN_KENRITH])
        .battlefield_tapped(P0, &[HILL_GIANT])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let s = use_ability(&s, P0, &ROWAN_KENRITH, "−2:", vec![Target::Player(P1)]);
    let s = resolve_top(&s.unwrap());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Rowan's emblem copies an activated ability, not a mana ability.
#[test]
fn rowan_kenriths_emblem_copies_activated_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[ROWAN_KENRITH, CHAKRAM_SLINGER, MOUNTAIN])
        .counters(P0, &ROWAN_KENRITH, CounterKind::Loyalty, 4)
        .build();
    let s = use_ability(&s, P0, &ROWAN_KENRITH, "−8:", vec![Target::Player(P0)]);
    let s = resolve_top(&s.unwrap());
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = act(&s, GameAction::activate(P0, mountain, 0).build());
    assert!(s.stack.is_empty(), "not for mana");
    let s = use_ability(
        &s,
        P0,
        &CHAKRAM_SLINGER,
        "2 damage",
        vec![Target::Player(P1)],
    );
    let s = resolve_top(&s.unwrap());
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(life(&resolve_stack(&s), P1), 16);
}

/// Okaun: power and toughness doubled for each flip won, one flip at a time.
#[test]
fn okaun_doubles_for_each_flip_won() {
    let s = Scenario::new()
        .battlefield(P0, &[OKAUN_EYE_OF_CHAOS])
        .build();
    let okaun = bf(&s, P0, &OKAUN_EYE_OF_CHAOS);
    let mut s = combat_begins(&s);
    s.rng = (0..5000)
        .map(mtg_engine::rng::Rng::new)
        .find(|r| {
            let mut r = r.clone();
            [true, true, false]
                .iter()
                .all(|won| (r.below(2) == 0) == *won)
        })
        .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, okaun), (12, 12));
}

/// Khorvath: Knights you control fly and have haste.
#[test]
fn khorvath_brightflame_gives_knights_flying_and_haste() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[KHORVATH_BRIGHTFLAME, SYLVIA_BRIGHTSPEAR, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[WHITE_KNIGHT])
        .build();
    let both = |id| s.has_keyword(id, Keyword::Flying) && s.has_keyword(id, Keyword::Haste);
    assert!(both(bf(&s, P0, &SYLVIA_BRIGHTSPEAR)) && both(bf(&s, P0, &KHORVATH_BRIGHTFLAME)));
    assert!(!both(bf(&s, P0, &GRIZZLY_BEARS)) && !both(bf(&s, P1, &WHITE_KNIGHT)));
}

/// Impetuous Protege: the greatest power among the opponent's tapped
/// creatures as it resolves, never less than 0.
#[test]
fn impetuous_protege_measures_tapped_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPETUOUS_PROTEGE])
        .battlefield_tapped(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[SHIVAN_DRAGON])
        .build();
    let it = bf(&s, P0, &IMPETUOUS_PROTEGE);
    let s = resolve_top(&attacks(&s, &[&IMPETUOUS_PROTEGE]));
    assert_eq!(pt(&s, it), (3, 4));
    let s = Scenario::new()
        .battlefield(P0, &[IMPETUOUS_PROTEGE])
        .battlefield(P1, &[SHIVAN_DRAGON])
        .build();
    let it = bf(&s, P0, &IMPETUOUS_PROTEGE);
    let s = resolve_top(&attacks(&s, &[&IMPETUOUS_PROTEGE]));
    assert_eq!(pt(&s, it), (0, 4));
}

/// Bull-Rush Bruiser: first strike beside another Warrior.
#[test]
fn bull_rush_bruiser_gains_first_strike_beside_a_warrior() {
    for (other, strikes) in [(&SICKLE_DANCER, true), (&GRIZZLY_BEARS, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[BULL_RUSH_BRUISER, other.clone()])
            .build();
        let it = bf(&s, P0, &BULL_RUSH_BRUISER);
        let s = resolve_stack(&attacks(&s, &[&BULL_RUSH_BRUISER]));
        assert_eq!(s.has_keyword(it, Keyword::FirstStrike), strikes);
    }
}

/// Azra Bladeseeker: discard a card to draw one, or neither.
#[test]
fn azra_bladeseeker_may_trade_a_card() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[AZRA_BLADESEEKER, FOREST, MOUNTAIN])
            .library(P0, &[GRIZZLY_BEARS, FOREST]),
        P0,
        "{2}{R}",
    )
    .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &AZRA_BLADESEEKER,
        vec![],
        Payment::from_pool(),
    ));
    let no = choose(&s, P0, vec![]);
    assert_eq!((hand(&no, P0), no.pending.is_none()), (2, true));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let yes = choose(&s, P0, vec![forest]);
    assert!(yes.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(yes.find_in_graveyard(P0, &FOREST).is_some());
}

/// Bonus Round: every player's instants and sorceries this turn are copied
/// by the player who cast them, countered or not; the copies aren't cast.
#[test]
fn bonus_round_copies_everyones_spells_this_turn() {
    let s = plenty(
        plenty(
            Scenario::new()
                .hand(P0, &[BONUS_ROUND, LIGHTNING_BOLT])
                .hand(P1, &[LIGHTNING_BOLT]),
            P0,
        ),
        P1,
    )
    .build();
    let s = play(&s, P0, &BONUS_ROUND, vec![]);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = choose_targets(&resolve_top(&s), P0, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 2, "the copy isn't cast");
    let s = resolve_stack(&s);
    assert_eq!(life(&s, P1), 14);

    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // P1 chooses the copy's targets.
    let s = resolve_stack(&choose_targets(&s, P1, vec![Target::Player(P0)]));
    assert_eq!(life(&s, P0), 14);
}

/// Cheering Fanatic: this turn anyone's spells with the chosen name cost {1}
/// less; naming again adds a second name and keeps the first.
#[test]
fn cheering_fanatic_cheapens_the_named_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[CHEERING_FANATIC])
        .hand(P0, &[HILL_GIANT, DIVINATION])
        .hand(P1, &[LIGHTNING_BOLT, SHATTER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&attacks(&s, &[&CHEERING_FANATIC]));
    let s = name(&s, P0, "Shatter");
    // {1}{R} for {R}, whoever casts it.
    let relic = Scenario::new().battlefield(P0, &[SOL_RING]).add_to(&s);
    let ring = bf(&relic, P0, &SOL_RING);
    let mut theirs = act(&relic, GameAction::pass(P0));
    theirs.player_mut(P1).mana_pool.add(ManaType::Red, 1);
    let at_ring = || vec![Target::Object(ring)];
    assert!(try_cast(&theirs, P1, &SHATTER, at_ring(), Payment::from_pool()).is_ok());

    // Only this turn.
    let mut later = advance_until(&relic, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    later.player_mut(P1).mana_pool.add(ManaType::Red, 1);
    assert!(try_cast(&later, P1, &SHATTER, at_ring(), Payment::from_pool()).is_err());

    // Another name doesn't get it.
    let mut mine = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    mine.player_mut(P0).mana_pool.add(ManaType::Red, 3);
    assert!(try_cast(&mine, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_err());
}

/// Two Fanatics' names both count.
#[test]
fn two_cheering_fanatics_choose_two_names() {
    let s = Scenario::new()
        .battlefield(P0, &[CHEERING_FANATIC, CHEERING_FANATIC])
        .hand(P0, &[HILL_GIANT, DIVINATION])
        .build();
    let ids = s.permanents_controlled_by(P0);
    let s = attack(&to_declare_attackers(&s), P0, &ids, P1);
    let s = name(&resolve_top(&s), P0, "Hill Giant");
    let s = name(&resolve_top(&s), P0, "Divination");
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    for (card, kind, n) in [
        (&HILL_GIANT, ManaType::Red, 3),
        (&DIVINATION, ManaType::Blue, 2),
    ] {
        let mut s = s.clone();
        s.player_mut(P0).mana_pool.add(kind, n);
        assert!(try_cast(&s, P0, card, vec![], Payment::from_pool()).is_ok());
    }
}

/// Khorvath's Fury: friends discard their hand and draw that many plus one,
/// then each foe is dealt damage for the cards in their hand.
#[test]
fn khorvaths_fury_refills_friends_and_burns_foes() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[KHORVATHS_FURY, FOREST, MOUNTAIN])
            .unknown_hand(P1, 4)
            .unknown_library(P0, 9)
            .unknown_library(P1, 9),
        P0,
        "{4}{R}",
    )
    .build();
    let s = play(&s, P0, &KHORVATHS_FURY, vec![]);
    let after = |you: usize, them: usize| {
        let s = option(&option(&s, P0, you), P0, them);
        assert!(s.pending.is_none());
        [(hand(&s, P0), life(&s, P0)), (hand(&s, P1), life(&s, P1))]
    };
    assert_eq!(after(0, 1), [(3, 20), (4, 16)]);
    assert_eq!(after(1, 0), [(2, 18), (5, 20)]);
    assert_eq!(after(1, 1), [(2, 18), (4, 16)]);
    assert_eq!(after(0, 0), [(3, 20), (5, 20)]);
}

/// A friend with no cards in hand draws one.
#[test]
fn khorvaths_fury_draws_one_for_an_empty_handed_friend() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[KHORVATHS_FURY])
            .unknown_library(P0, 2),
        P0,
        "{4}{R}",
    )
    .build();
    let s = play(&s, P0, &KHORVATHS_FURY, vec![]);
    let s = option(&option(&s, P0, 0), P0, 1);
    assert_eq!((hand(&s, P0), life(&s, P1)), (1, 20));
}

fn warrior_tokens(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    let warrior = ObjectFilter::permanent().token(true).subtype("Warrior");
    s.objects_matching(&warrior, P0, None)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().controller == p)
        .collect()
}

/// Najeela: each attacking Warrior may bring a token that's tapped and
/// attacking, controlled by the attacker's controller, which wasn't declared
/// (so it brings no other).
#[test]
fn najeela_adds_attacking_warriors() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[NAJEELA_THE_BLADE_BLOSSOM, SICKLE_DANCER, GRIZZLY_BEARS],
        )
        .build();
    let s = attacks(&s, &[&NAJEELA_THE_BLADE_BLOSSOM, &GRIZZLY_BEARS]);
    let no = option(&resolve_top(&s), P0, 0);
    assert!(warrior_tokens(&no, P0).is_empty());
    let s = option(&resolve_top(&s), P0, 1);
    let tokens = warrior_tokens(&s, P0);
    assert_eq!(tokens.len(), 1);
    let token = s.object(tokens[0]).unwrap();
    assert!(token.tapped);
    assert_eq!(token.attacking, Some(AttackTarget::Player(P1)));
    assert!(s.stack.is_empty(), "it was never declared as an attacker");
}

/// An opponent's Warrior triggers it too: you choose whether, they get the
/// token and choose what it attacks.
#[test]
fn najeela_works_for_an_opponents_warrior() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[NAJEELA_THE_BLADE_BLOSSOM, GIDEON_JURA])
        .battlefield(P1, &[SICKLE_DANCER])
        .build();
    let gideon = bf(&s, P0, &GIDEON_JURA);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[bf(&s, P1, &SICKLE_DANCER)], P0);
    let s = option(&resolve_top(&s), P0, 1);
    let Some(Decision::EffectChoice { player, choice, .. }) = &s.pending else {
        panic!("what the token attacks: {:?}", s.pending)
    };
    assert_eq!(*player, P1);
    let EffectChoice::AttackTarget { options, .. } = choice else {
        panic!("{choice:?}")
    };
    let at = AttackTarget::Planeswalker(gideon);
    let i = options.iter().position(|o| *o == at).unwrap();
    let s = option(&s, P1, i);
    let token = warrior_tokens(&s, P1)[0];
    assert_eq!(s.object(token).unwrap().attacking, Some(at));
}

/// Najeela's activated ability: only in combat; it untaps the attackers,
/// gives them the three keywords and adds a combat phase right after this
/// one.
#[test]
fn najeela_untaps_attackers_for_another_combat() {
    let lands = [PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST];
    let s = Scenario::new()
        .battlefield(P0, &[NAJEELA_THE_BLADE_BLOSSOM, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P0, &lands)
        .build();
    let najeela = bf(&s, P0, &NAJEELA_THE_BLADE_BLOSSOM);
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let taps: Vec<ObjectId> = lands.iter().map(|l| bf(&s, P0, l)).collect();
    let i = ability_index(&s, najeela, "Untap all attacking");
    let go = |s: &GameState| activate(s, P0, najeela, i, vec![], Payment::tap(&taps));
    assert!(go(&s).is_err(), "not in a main phase");
    let s = attacks(&s, &[&GRIZZLY_BEARS]);
    assert!(s.object(bears).unwrap().tapped);
    let s = resolve_top(&go(&s).unwrap());
    let o = s.object(bears).unwrap();
    assert!(!o.tapped && o.attacking.is_some());
    for k in [Keyword::Trample, Keyword::Lifelink, Keyword::Haste] {
        assert!(s.has_keyword(bears, k) && !s.has_keyword(giant, k));
    }
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!((life(&s, P0), life(&s, P1)), (22, 18));
    let s = advance_until(&s, |s| s.turn.step != Step::EndOfCombat);
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[bears], P1).is_ok());
}

/// Stadium Vendors: the chosen player gets two mana of one color they
/// choose.
#[test]
fn stadium_vendors_gives_a_player_two_mana_of_one_color() {
    let s = pool_for(Scenario::new().hand(P0, &[STADIUM_VENDORS]), P0, "{3}{R}").build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &STADIUM_VENDORS,
        vec![],
        Payment::from_pool(),
    ));
    for (i, p) in [P0, P1].into_iter().enumerate() {
        let s = option(&s, P0, i);
        let Some(Decision::EffectChoice { player, .. }) = &s.pending else {
            panic!("the color: {:?}", s.pending)
        };
        assert_eq!(*player, p);
        let s = option(&s, p, 0);
        let other = if p == P0 { P1 } else { P0 };
        assert_eq!(s.player(p).mana_pool.total(), 2);
        assert_eq!(s.player(p).mana_pool.get(ManaType::White), 2);
        assert_eq!(s.player(other).mana_pool.total(), 0);
    }
}

/// Stolen Strategy: the top card of the opponent's library, castable this
/// turn with mana of any color; a land isn't, and next turn neither.
#[test]
fn stolen_strategy_casts_the_opponents_top_card() {
    let start = |top: &OracleId| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[STOLEN_STRATEGY, SWAMP])
            .unknown_library(P0, 9)
            .library(P1, std::slice::from_ref(top))
            .unknown_library(P1, 9)
            .build();
        let s = resolve_stack(&to_upkeep_trigger(&s));
        advance_until(&s, |s| s.turn.step == Step::PrecombatMain)
    };
    let s = start(&LIGHTNING_BOLT);
    let (bolt, swamp) = (exiled(&s, &LIGHTNING_BOLT), bf(&s, P0, &SWAMP));
    let shoot = |s: &GameState| {
        cast_from(
            s,
            P0,
            bolt,
            vec![Target::Player(P1)],
            Payment::tap(&[swamp]),
        )
    };
    assert_eq!(life(&resolve_top(&shoot(&s).unwrap()), P1), 17);
    let later = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(shoot(&act(&later, GameAction::pass(P1))).is_err());

    let s = start(&FOREST);
    let forest = exiled(&s, &FOREST);
    let land = GameAction::play_land(P0, forest).build();
    assert!(apply(&s, land, &ApplyFlags::NONE).is_err());
}

/// Lava-Field Overlord: 4 damage to a creature an opponent controls.
#[test]
fn lava_field_overlord_burns_an_opponents_creature() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[LAVA_FIELD_OVERLORD])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, CRAW_WURM])
        .build();
    let s = play(&s, P0, &LAVA_FIELD_OVERLORD, vec![]);
    let mine = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bf(&s, P0, &GRIZZLY_BEARS))],
    };
    assert!(apply(&s, mine, &ApplyFlags::NONE).is_err());
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let s = resolve_top(&choose_targets(&s, P0, vec![giant]));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Magma Hellion: trample and haste.
#[test]
fn magma_hellion_attacks_at_once_and_tramples() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MAGMA_HELLION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let s = play(&s, P0, &MAGMA_HELLION, vec![]);
    let hellion = bf(&s, P0, &MAGMA_HELLION);
    let s = to_declare_attackers(&s);
    let s = to_declare_blockers(&attack(&s, P0, &[hellion], P1));
    let s = block(&s, P1, bf(&s, P1, &GRIZZLY_BEARS), hellion);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(life(&s, P1), 17);
}

/// Khorvath's Fury: every friend discards before any friend draws (rule
/// 608.2e), and the discards are one event.
#[test]
fn khorvaths_fury_has_friends_discard_together_then_draw() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(EventFilter::discarded(Who::Any)),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever one or more cards are discarded, you gain 1 life."),
        );
    let s = pool_for(
        Scenario::new()
            .permanent(P0, watcher)
            .hand(P0, &[KHORVATHS_FURY, FOREST])
            .hand(P1, &[MOUNTAIN, MOUNTAIN])
            .graveyard(P0, &[DARKBLAST])
            .unknown_library(P0, 9)
            .unknown_library(P1, 9),
        P0,
        "{4}{R}",
    )
    .build();
    let s = play(&s, P0, &KHORVATHS_FURY, vec![]);
    let s = option(&option(&s, P0, 0), P0, 0);
    // The first friend's first draw, which dredge may replace.
    assert!(s.pending.is_some());
    assert_eq!((hand(&s, P0), hand(&s, P1)), (0, 0));
    let s = option(&option(&s, P0, 0), P0, 0);
    assert_eq!((hand(&s, P0), hand(&s, P1)), (2, 3));
    assert_eq!(s.stack.len(), 1, "one trigger");
}
