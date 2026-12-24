//! Behaviour tests for the blue Battlebond (BBD) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn hand(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

/// The game's next coins come up as `coins` (won: `true`).
fn with_coins(s: &GameState, coins: &[bool]) -> GameState {
    let mut s = s.clone();
    s.rng = (0..5000)
        .map(mtg_engine::rng::Rng::new)
        .find(|r| {
            let mut r = r.clone();
            coins.iter().all(|won| (r.below(2) == 0) == *won)
        })
        .expect("a seed for these coins");
    s
}

fn combat_begins(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::BeginningOfCombat && (s.pending.is_some() || !s.stack.is_empty())
    })
}

/// Will's +2: two creatures are 0/3 with no abilities until your next turn;
/// a pump still counts.
#[test]
fn will_kenrith_shrinks_two_creatures_until_your_next_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[WILL_KENRITH])
        .battlefield(P1, &[SERRA_ANGEL, AIR_ELEMENTAL, HILL_GIANT])
        .counters(P1, &AIR_ELEMENTAL, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let (angel, air) = (bf(&s, P1, &SERRA_ANGEL), bf(&s, P1, &AIR_ELEMENTAL));
    let s = use_ability(
        &s,
        P0,
        &WILL_KENRITH,
        "+2:",
        vec![Target::Object(angel), Target::Object(air)],
    );
    let s = resolve_top(&s.unwrap());
    let shrunk = |s: &GameState| {
        pt(s, angel) == (0, 3)
            && pt(s, air) == (1, 4)
            && !s.has_keyword(angel, Keyword::Flying)
            && !s.has_keyword(air, Keyword::Flying)
    };
    assert!(shrunk(&s));
    let theirs = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End
    });
    assert!(shrunk(&theirs));
    let mine = advance_until(&theirs, |s| s.turn.active_player == P0);
    assert_eq!(pt(&mine, angel), (4, 4));
    assert!(mine.has_keyword(angel, Keyword::Flying));
}

/// Will's −2: the target player draws two and pays {2} less for instants,
/// sorceries and planeswalkers until Will's controller's next turn.
#[test]
fn will_kenriths_minus_two_discounts_the_target_players_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[WILL_KENRITH])
        .hand(P0, &[DIVINATION, HILL_GIANT])
        .hand(P1, &[DIVINATION])
        .mana(P0, ManaType::Blue, 1)
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST])
        .unknown_library(P1, 6)
        .build();
    let at = |who| {
        let s = use_ability(&s, P0, &WILL_KENRITH, "−2:", vec![Target::Player(who)]);
        resolve_top(&s.unwrap())
    };
    let mine = at(P0);
    assert_eq!(hand(&mine, P0), 4);
    // {2}{U} for {U}; a creature spell costs as much as ever.
    assert!(try_cast(&mine, P0, &DIVINATION, vec![], Payment::from_pool()).is_ok());
    assert!(try_cast(&at(P1), P0, &DIVINATION, vec![], Payment::from_pool()).is_err());

    let theirs = at(P1);
    assert_eq!(hand(&theirs, P1), 3);
    let theirs = advance_until(&theirs, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let mut cheap = theirs.clone();
    cheap.player_mut(P1).mana_pool.add(ManaType::Blue, 1);
    assert!(try_cast(&cheap, P1, &DIVINATION, vec![], Payment::from_pool()).is_ok());
    let over = advance_until(&theirs, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let mut over = act(&over, GameAction::pass(P0));
    over.turn.active_player = P1;
    over.priority = Some(P1);
    over.player_mut(P1).mana_pool.add(ManaType::Blue, 1);
    assert!(try_cast(&over, P1, &DIVINATION, vec![], Payment::from_pool()).is_err());
}

/// Will's emblem copies each instant and sorcery its owner casts.
#[test]
fn will_kenriths_emblem_copies_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[WILL_KENRITH])
        .counters(P0, &WILL_KENRITH, CounterKind::Loyalty, 4)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = use_ability(&s, P0, &WILL_KENRITH, "−8:", vec![Target::Player(P0)]);
    let s = resolve_top(&s.unwrap());
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(resolve_stack(&s).player(P1).life, 14);
}

/// Zndrsplt: at your beginning of combat, a card for each flip won, by
/// anyone.
#[test]
fn zndrsplt_draws_for_each_flip_won() {
    let start = |coins: &[bool]| {
        let s = Scenario::new()
            .battlefield(P0, &[ZNDRSPLT_EYE_OF_WISDOM])
            .unknown_library(P0, 9)
            .build();
        let s = with_coins(&combat_begins(&s), coins);
        resolve_stack(&s)
    };
    assert_eq!(hand(&start(&[false]), P0), 0);
    assert_eq!(hand(&start(&[true, true, true, false]), P0), 3);
}

/// Toothy: a counter for each card drawn, and as many cards as counters
/// when it leaves, however it leaves; with Pir two counters each.
#[test]
fn toothy_grows_with_draws_and_pays_them_back() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[TOOTHY_IMAGINARY_FRIEND])
            .hand(P0, &[DIVINATION, UNSUMMON])
            .unknown_library(P0, 9),
        P0,
    )
    .build();
    let toothy = bf(&s, P0, &TOOTHY_IMAGINARY_FRIEND);
    let s = resolve_stack(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert_eq!(plus(&s, toothy), 2);
    let before = hand(&s, P0);
    let s = cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(toothy)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    // Unsummon spent, Toothy back, two cards drawn.
    assert_eq!(hand(&s, P0), before - 1 + 1 + 2);
}

/// If -1/-1 counters kill Toothy, the +1/+1 counters it had before count.
#[test]
fn toothy_counts_the_counters_it_had_before_minus_ones_killed_it() {
    let shrink = CardDefinition::sorcery(OracleId::new("test-shrink"), "Shrink", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::Fixed(3),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[TOOTHY_IMAGINARY_FRIEND])
        .counters(P0, &TOOTHY_IMAGINARY_FRIEND, CounterKind::PlusOnePlusOne, 2)
        .card_in_hand(P0, shrink)
        .unknown_library(P0, 9)
        .build();
    let toothy = bf(&s, P0, &TOOTHY_IMAGINARY_FRIEND);
    let card = s.find_in_hand_named(P0, "Shrink").unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(toothy)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s.unwrap());
    assert!(s.find_in_graveyard(P0, &TOOTHY_IMAGINARY_FRIEND).is_some());
    assert_eq!(hand(&s, P0), 2);
}

/// Chakram Retriever: only a spell you cast, only on your turn; it untaps
/// before the spell resolves.
#[test]
fn chakram_retriever_untaps_when_you_cast_on_your_turn() {
    let on = |turn_of| {
        let s = plenty(
            Scenario::new()
                .active_player(turn_of)
                .battlefield(P0, &[CHAKRAM_RETRIEVER])
                .battlefield_tapped(P0, &[HILL_GIANT])
                .hand(P0, &[LIGHTNING_BOLT]),
            P0,
        )
        .build();
        let s = if turn_of == P1 {
            act(&s, GameAction::pass(P1))
        } else {
            s
        };
        cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    assert!(on(P1).pending.is_none());
    let s = on(P0);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(!s.object(giant).unwrap().tapped);
    assert_eq!((s.stack.len(), s.player(P1).life), (1, 20));
}

/// Lore Weaver: {5}{U}{U}: target player draws two cards.
#[test]
fn lore_weaver_draws_two_for_a_player() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[LORE_WEAVER])
            .unknown_library(P1, 3),
        P0,
    )
    .build();
    let s = use_ability(&s, P0, &LORE_WEAVER, "draws two", vec![Target::Player(P1)]);
    assert_eq!(hand(&resolve_top(&s.unwrap()), P1), 2);
}

fn artisan(hand: &[OracleId], top: &OracleId) -> GameState {
    plenty(
        Scenario::new()
            .battlefield(P0, &[ARCANE_ARTISAN])
            .hand(P0, &[LIGHTNING_BOLT])
            .hand(P1, hand)
            .library(P1, std::slice::from_ref(top))
            .unknown_library(P0, 4)
            .unknown_library(P1, 4),
        P0,
    )
    .build()
}

fn use_artisan(s: &GameState) -> GameState {
    use_ability(
        s,
        P0,
        &ARCANE_ARTISAN,
        "Target player",
        vec![Target::Player(P1)],
    )
    .unwrap()
}

/// Arcane Artisan: that player draws, then exiles a card of their choice; a
/// creature card becomes a token of theirs, another card nothing.
#[test]
fn arcane_artisan_makes_a_token_of_the_exiled_creature_card() {
    let s = resolve_top(&use_artisan(&artisan(&[FOREST], &HILL_GIANT)));
    assert_eq!(hand(&s, P1), 2);
    let (giant, forest) = (
        s.find_in_hand(P1, &HILL_GIANT).unwrap(),
        s.find_in_hand(P1, &FOREST).unwrap(),
    );
    let made = choose(&s, P1, vec![giant]);
    let token = bf(&made, P1, &HILL_GIANT);
    assert!(made.object(token).unwrap().card.is_token);
    assert_eq!((exiled_owned_by(&made, P1).len(), hand(&made, P1)), (1, 1));
    let none = choose(&s, P1, vec![forest]);
    assert!(none.permanents_controlled_by(P1).is_empty());
}

/// When it leaves, its tokens are exiled at the beginning of the next end
/// step, one its ability makes afterwards included.
#[test]
fn arcane_artisans_tokens_are_exiled_after_it_leaves() {
    let bolt = |s: &GameState| {
        let artisan = bf(s, P0, &ARCANE_ARTISAN);
        cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(artisan)],
            Payment::from_pool(),
        )
    };
    // The token first.
    let s = resolve_top(&use_artisan(&artisan(&[], &HILL_GIANT)));
    let made = resolve_stack(&bolt(&s));
    assert!(made.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let end = through_end_step(&made);
    assert!(end.find_on_battlefield(P1, &HILL_GIANT).is_none());

    // The Artisan dies in response: the token comes after.
    let s = resolve_stack(&bolt(&use_artisan(&artisan(&[], &HILL_GIANT))));
    assert!(s.find_on_battlefield(P0, &ARCANE_ARTISAN).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let end = through_end_step(&s);
    assert!(end.find_on_battlefield(P1, &HILL_GIANT).is_none());

    // While it stays, the token does.
    let s = resolve_top(&use_artisan(&artisan(&[], &HILL_GIANT)));
    assert!(
        through_end_step(&s)
            .find_on_battlefield(P1, &HILL_GIANT)
            .is_some()
    );
}

/// Fumble: the creature goes back to hand; its Aura and Equipment are yours
/// now and move together to a creature all of them can be attached to.
#[test]
fn fumble_takes_what_the_creature_wore() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[FUMBLE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, AIR_ELEMENTAL])
            .attached(P1, &BONESPLITTER, P1, &HILL_GIANT)
            .attached(P1, &HOLY_STRENGTH, P1, &HILL_GIANT),
        P0,
        "{1}{U}",
    )
    .build();
    let (axe, aura) = (bf(&s, P1, &BONESPLITTER), bf(&s, P1, &HOLY_STRENGTH));
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let air = bf(&s, P1, &AIR_ELEMENTAL);
    let s = play(&s, P0, &FUMBLE, vec![Target::Object(giant)]);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    for (to, size) in [(bears, (2 + 2 + 1, 2 + 2)), (air, (4 + 2 + 1, 4 + 2))] {
        let s = choose(&s, P0, vec![to]);
        for worn in [axe, aura] {
            let worn = s.object(worn).unwrap();
            assert_eq!(worn.controller, P0);
            assert_eq!(worn.attached_to, Some(to));
        }
        assert_eq!(pt(&s, to), size);
    }
}

/// With no other creature the Equipment stays, unattached, and the Aura goes
/// to its owner's graveyard; with nothing attached nothing is asked.
#[test]
fn fumble_leaves_the_pieces_with_no_creature_to_wear_them() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[FUMBLE])
            .battlefield(P1, &[HILL_GIANT])
            .attached(P1, &BONESPLITTER, P1, &HILL_GIANT)
            .attached(P1, &HOLY_STRENGTH, P1, &HILL_GIANT),
        P0,
        "{1}{U}",
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &FUMBLE, vec![Target::Object(giant)]);
    assert!(s.pending.is_none());
    let axe = bf(&s, P0, &BONESPLITTER);
    assert_eq!(s.object(axe).unwrap().attached_to, None);
    assert!(s.find_in_graveyard(P1, &HOLY_STRENGTH).is_some());

    let s = pool_for(
        Scenario::new()
            .hand(P0, &[FUMBLE])
            .battlefield(P0, &[GRIZZLY_BEARS, AIR_ELEMENTAL])
            .battlefield(P1, &[HILL_GIANT]),
        P0,
        "{1}{U}",
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &FUMBLE, vec![Target::Object(giant)]);
    assert!(s.pending.is_none() && s.find_in_hand(P1, &HILL_GIANT).is_some());
}

/// Nimbus Champion: judged as it resolves, against the Warriors you control
/// (itself one).
#[test]
fn nimbus_champion_returns_a_creature_no_stronger_than_your_warriors() {
    let s = Scenario::new()
        .battlefield(P0, &[NIMBUS_CHAMPION, SICKLE_DANCER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bf(&s, P0, &NIMBUS_CHAMPION)], P1);
    let at = |card: &OracleId| {
        let target = bf(&s, P1, card);
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(target)]));
        let s = if s.pending.is_some() {
            option(&s, P0, 1)
        } else {
            s
        };
        s.find_in_hand(P1, card).is_some()
    };
    assert!(at(&GRIZZLY_BEARS));
    assert!(!at(&HILL_GIANT));
}

/// Saltwater Stalwart: any damage to an opponent, combat or not.
#[test]
fn saltwater_stalwart_draws_for_a_target_player() {
    let s = Scenario::new()
        .battlefield(P0, &[SALTWATER_STALWART])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bf(&s, P0, &SALTWATER_STALWART)], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!((hand(&s, P0), hand(&s, P1)), (0, 1));
}

/// Soaring Show-Off: each player draws a card.
#[test]
fn soaring_show_off_draws_for_everyone() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[SOARING_SHOW_OFF])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3),
        P0,
        "{2}{U}",
    )
    .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SOARING_SHOW_OFF,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((hand(&s, P0), hand(&s, P1)), (1, 1));
}

/// Spellseeker: an instant or sorcery of mana value 2 or less, X being 0.
#[test]
fn spellseeker_finds_a_cheap_instant_or_sorcery() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[SPELLSEEKER])
            .library(P0, &[LIGHTNING_BOLT, BLAZE, DIVINATION, GRIZZLY_BEARS]),
        P0,
        "{2}{U}",
    )
    .build();
    let s = resolve_stack(&cast(&s, P0, &SPELLSEEKER, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    let card = |c: &OracleId| find_in_library(&s, P0, c).unwrap();
    for no in [&DIVINATION, &GRIZZLY_BEARS] {
        let pick = GameAction::ChooseObjects {
            player: P0,
            objects: vec![card(no)],
        };
        assert!(apply(&s, pick, &ApplyFlags::NONE).is_err());
    }
    for yes in [&LIGHTNING_BOLT, &BLAZE] {
        assert!(
            choose(&s, P0, vec![card(yes)])
                .find_in_hand(P0, yes)
                .is_some()
        );
    }
}

/// Zndrsplt's Judgment: a friend copies a creature they control, a foe
/// returns one, whoever each player is.
#[test]
fn zndrsplts_judgment_copies_for_friends_and_bounces_for_foes() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[ZNDRSPLTS_JUDGMENT])
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT]),
        P0,
        "{4}{U}",
    )
    .build();
    let (mine, theirs) = (bf(&s, P0, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let s = play(&s, P0, &ZNDRSPLTS_JUDGMENT, vec![]);
    let creatures = |s: &GameState, p| s.permanents_controlled_by(p).len();

    let a = option(&option(&s, P0, 0), P0, 1);
    let a = choose(&a, P0, vec![mine]);
    // The friend's token is there before the foe chooses.
    assert_eq!(creatures(&a, P0), 3);
    let a = choose(&a, P1, vec![theirs]);
    assert!(a.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!((creatures(&a, P0), creatures(&a, P1)), (3, 1));

    // Both friends: each gets a copy of their own, together.
    let b = option(&option(&s, P0, 0), P0, 0);
    let b = choose(&b, P0, vec![mine]);
    assert_eq!(creatures(&b, P0), 2, "not before both chose");
    let b = choose(&b, P1, vec![theirs]);
    let tokens = |p, name: &OracleId| {
        b.permanents_controlled_by(p)
            .iter()
            .filter(|id| {
                let o = b.object(**id).unwrap();
                o.card.is_token && o.card.oracle_id.as_ref() == Some(name)
            })
            .count()
    };
    assert_eq!(
        (tokens(P0, &HILL_GIANT), tokens(P1, &GRIZZLY_BEARS)),
        (1, 1)
    );
    assert_eq!((creatures(&b, P0), creatures(&b, P1)), (3, 3));

    // Both foes: both creatures return at once.
    let c = option(&option(&s, P0, 1), P0, 1);
    let c = choose(&c, P0, vec![mine]);
    assert_eq!(creatures(&c, P0), 2);
    let c = choose(&c, P1, vec![theirs]);
    assert_eq!((creatures(&c, P0), creatures(&c, P1)), (1, 1));
}

/// Game Plan: hands and graveyards are shuffled away, seven cards each, and
/// it's exiled.
#[test]
fn game_plan_deals_new_hands() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GAME_PLAN, GRIZZLY_BEARS])
        .graveyard(P1, &[HILL_GIANT])
        .unknown_library(P0, 9)
        .unknown_library(P1, 6)
        .build();
    let s = play(&s, P0, &GAME_PLAN, vec![]);
    assert_eq!((hand(&s, P0), hand(&s, P1)), (7, 7));
    assert_eq!(
        (s.player(P0).library.len(), s.player(P1).library.len()),
        (3, 0)
    );
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Huddle Up: two different players draw a card each.
#[test]
fn huddle_up_needs_two_players() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[HUDDLE_UP])
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .build();
    let twice = vec![Target::Player(P0); 2];
    assert!(try_cast(&s, P0, &HUDDLE_UP, twice, Payment::from_pool()).is_err());
    let both = vec![Target::Player(P0), Target::Player(P1)];
    let s = play(&s, P0, &HUDDLE_UP, both);
    assert_eq!((hand(&s, P0), hand(&s, P1)), (1, 1));
}

/// Out of Bounds counters any spell.
#[test]
fn out_of_bounds_counters_a_spell() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[OUT_OF_BOUNDS])
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = Target::Object(spell_at(&s, 0));
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &OUT_OF_BOUNDS, vec![bears]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Spellweaver Duo: it may return a tapped creature to its owner's hand.
#[test]
fn spellweaver_duo_returns_a_tapped_creature() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SPELLWEAVER_DUO])
        .battlefield(P1, &[HILL_GIANT])
        .battlefield_tapped(P1, &[CRAW_WURM])
        .build();
    let wurm = bf(&s, P1, &CRAW_WURM);
    let s = play(&s, P0, &SPELLWEAVER_DUO, vec![]);
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let untapped = GameAction::ChooseTargets {
        player: P0,
        targets: vec![giant],
    };
    assert!(apply(&s, untapped, &ApplyFlags::NONE).is_err());
    let asked = resolve_top(&choose_targets(&s, P0, vec![Target::Object(wurm)]));
    assert_eq!(hand(&option(&asked, P0, 0), P1), 0);
    assert_eq!(hand(&option(&asked, P0, 1), P1), 1);
}
