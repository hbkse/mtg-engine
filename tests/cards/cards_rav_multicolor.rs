//! Behaviour tests for the multicolor Ravnica: City of Guilds (RAV) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Perplex: "Counter target spell unless its controller discards their
/// hand." Paid: the caster's hand is discarded and the spell resolves;
/// refused: it's countered.
#[test]
fn perplex_counters_unless_its_controller_discards_their_hand() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS, FOREST])
        .hand(P1, &[PERPLEX])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Blue, 2)
        .mana(P1, ManaType::Black, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &PERPLEX,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let s = act(&act(&s, GameAction::pass(P1)), GameAction::pass(P0));
    let paid = option(&s, P0, 0);
    assert!(paid.player(P0).hand.is_empty());
    assert_eq!(resolve_top(&paid).player(P1).life, 17);
    let refused = option(&s, P0, 1);
    assert_eq!(refused.player(P0).hand.len(), 2);
    assert_eq!(refused.player(P1).life, 20);
}

/// Shadow of Doubt: "Players can't search libraries this turn. Draw a
/// card." Cast in response to a search, it stops it; next turn searches
/// work again.
#[test]
fn shadow_of_doubt_stops_searches_this_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[RAMPANT_GROWTH, RAMPANT_GROWTH])
        .mana(P1, ManaType::Green, 2)
        .battlefield(P1, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST, ISLAND])
        .hand(P0, &[SHADOW_OF_DOUBT])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 3)
        .build();
    let s = cast(&s, P1, &RAMPANT_GROWTH, vec![], Payment::from_pool());
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHADOW_OF_DOUBT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
    let s = resolve_top(&s);
    assert!(s.pending.is_none(), "no search");
    assert_eq!(s.player(P1).library.len(), 3);
    // P1's next turn: it searches.
    let s = advance_until(&s, |s| s.turn.active_player == P0);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let forests: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).is_some_and(|o| o.controller == P1))
        .collect();
    let s = resolve_top(&cast(
        &s,
        P1,
        &RAMPANT_GROWTH,
        vec![],
        Payment::tap(&forests),
    ));
    assert!(s.pending.is_some(), "searches again");
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn tokens_of(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.controller == player && o.card.is_token
        })
        .collect()
}

/// Agrus Kos: "Whenever Agrus Kos attacks, attacking red creatures get +2/+0 and
/// attacking white creatures get +0/+2 until end of turn." Ruling: a red and white
/// attacker gets both.
#[test]
fn agrus_kos_pumps_attacking_red_and_white_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                AGRUS_KOS_WOJEK_VETERAN,
                HILL_GIANT,
                SAVANNAH_LIONS,
                GRIZZLY_BEARS,
                GOBLIN_PIKER,
            ],
        )
        .build();
    let agrus = s.find_on_battlefield(P0, &AGRUS_KOS_WOJEK_VETERAN).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let piker = s.find_on_battlefield(P0, &GOBLIN_PIKER).unwrap();
    let c = settle(&attack(&s, P0, &[agrus, giant, lions, bears], P1));
    assert_eq!(
        (c.power(agrus), c.toughness(agrus)),
        (Some(5), Some(5)),
        "red and white"
    );
    assert_eq!(
        (c.power(giant), c.toughness(giant)),
        (Some(5), Some(3)),
        "red"
    );
    assert_eq!(
        (c.power(lions), c.toughness(lions)),
        (Some(2), Some(3)),
        "white"
    );
    assert_eq!(
        (c.power(bears), c.toughness(bears)),
        (Some(2), Some(2)),
        "green"
    );
    assert_eq!(
        (c.power(piker), c.toughness(piker)),
        (Some(2), Some(1)),
        "red but not attacking"
    );
}

/// Autochthon Wurm: a 9/14 trampler with convoke.
#[test]
fn autochthon_wurm_convokes() {
    let s = Scenario::new()
        .hand(P0, &[AUTOCHTHON_WURM])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(try_cast(&s, P0, &AUTOCHTHON_WURM, vec![], Payment::from_pool()).is_err());
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &AUTOCHTHON_WURM,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Convoke(vec![bears, lions])],
            ..Payment::from_pool()
        },
    )));
    let wurm = c.find_on_battlefield(P0, &AUTOCHTHON_WURM).unwrap();
    assert!(c.has_keyword(wurm, Keyword::Trample));
    assert_eq!((c.power(wurm), c.toughness(wurm)), (Some(9), Some(14)));
}

/// Bloodbond March: "Whenever a player casts a creature spell, each player returns
/// all cards with the same name as that spell from their graveyard to the
/// battlefield." Each card returns under its owner's control.
#[test]
fn bloodbond_march_returns_same_named_cards_for_both_players() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODBOND_MARCH])
        .hand(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .active_player(P1)
        .mana(P1, ManaType::Green, 2)
        .build();
    let c = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let c = settle(&resolve_top(&c));
    let mine = c.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let theirs = c.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    assert_eq!(mine.len(), 1, "P0's own copy returns for P0");
    assert_eq!(theirs.len(), 2, "P1's graveyard copy and the spell");
    assert!(
        c.find_in_graveyard(P0, &HILL_GIANT).is_some(),
        "other names stay"
    );
}

/// Bloodbond March: a noncreature spell doesn't trigger it.
#[test]
fn bloodbond_march_ignores_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODBOND_MARCH])
        .hand(P0, &[LIGHTNING_BOLT])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(c.stack.len(), 1);
}

/// Boros Swiftblade: double strike.
#[test]
fn boros_swiftblade_deals_damage_twice() {
    let s = Scenario::new()
        .battlefield(P0, &[BOROS_SWIFTBLADE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let blade = s.find_on_battlefield(P0, &BOROS_SWIFTBLADE).unwrap();
    assert!(s.has_keyword(blade, Keyword::DoubleStrike));
    let c = settle(&hit_unblocked(&s, blade));
    let c = advance_until(&c, |s| s.turn.step == Step::End);
    assert_eq!(c.player(P1).life, 18, "1 + 1");
}

/// Brightflame: "Radiance — deals X damage to target creature and each other
/// creature that shares a color with it. You gain life equal to the damage dealt
/// this way." A colorless target shares a color with nothing.
#[test]
fn brightflame_burns_the_color_group_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_PIKER])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, RUNED_SERVITOR])
        .hand(P0, &[BRIGHTFLAME])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = settle(&resolve_top(&cast_x(
        &s,
        P0,
        &BRIGHTFLAME,
        vec![Target::Object(giant)],
        2,
        Payment::from_pool(),
    )));
    assert_eq!(c.object(giant).unwrap().damage, 2);
    assert!(
        c.find_on_battlefield(P0, &GOBLIN_PIKER).is_none(),
        "own red creature too"
    );
    assert_eq!(c.object(bears).unwrap().damage, 0);
    assert_eq!(c.player(P0).life, 24, "2 + 2 damage dealt");
    // Colorless target: only itself.
    let s2 = Scenario::new()
        .battlefield(P1, &[RUNED_SERVITOR, RUNED_SERVITOR])
        .hand(P0, &[BRIGHTFLAME])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ids = s2.find_all_on_battlefield(P1, &RUNED_SERVITOR);
    let d = settle(&resolve_top(&cast_x(
        &s2,
        P0,
        &BRIGHTFLAME,
        vec![Target::Object(ids[0])],
        1,
        Payment::from_pool(),
    )));
    assert_eq!(d.object(ids[0]).unwrap().damage, 1);
    assert_eq!(d.object(ids[1]).unwrap().damage, 0);
    assert_eq!(d.player(P0).life, 21);
}

/// Circu, Dimir Lobotomist: "Whenever you cast a blue / black spell, exile the top
/// card of target player's library. Your opponents can't cast spells with the same
/// name as a card exiled with Circu."
#[test]
fn circu_exiles_and_locks_names() {
    let s = Scenario::new()
        .battlefield(P0, &[CIRCU_DIMIR_LOBOTOMIST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[DIZZY_SPELL, DARK_RITUAL, LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = cast(
        &s,
        P0,
        &DIZZY_SPELL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let c = choose_targets(&c, P0, vec![Target::Player(P1)]);
    let c = settle(&c);
    assert!(c.player(P1).library.len() == 1, "top card exiled");
    // P1 can't cast Lightning Bolt now; P0 still can.
    assert!(
        try_cast(
            &c,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "opponents can't cast it"
    );
    assert!(
        try_cast(
            &c,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok(),
        "its controller can"
    );
    // A black spell triggers the other ability.
    let d = cast(&c, P0, &DARK_RITUAL, vec![], Payment::from_pool());
    let d = choose_targets(&d, P0, vec![Target::Player(P1)]);
    let d = settle(&d);
    assert_eq!(d.player(P1).library.len(), 0);
}

/// Circu: a blue-black spell triggers both abilities, each with its own target.
#[test]
fn circu_two_triggers_for_a_blue_black_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[CIRCU_DIMIR_LOBOTOMIST])
        .hand(P0, &[DIMIR_CUTPURSE])
        .library(P0, &[ISLAND, FOREST, MOUNTAIN])
        .library(P1, &[PLAINS, SWAMP, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let c = cast(&s, P0, &DIMIR_CUTPURSE, vec![], Payment::from_pool());
    let c = choose_targets(&c, P0, vec![Target::Player(P1)]);
    let c = choose_targets(&c, P0, vec![Target::Player(P0)]);
    let c = settle(&c);
    assert_eq!(c.player(P1).library.len(), 2);
    assert_eq!(c.player(P0).library.len(), 2);
}

/// Clutch of the Undercity: "Return target permanent to its owner's hand. Its
/// controller loses 3 life." and transmute.
#[test]
fn clutch_of_the_undercity_bounces_and_drains_its_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CLUTCH_OF_THE_UNDERCITY])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &CLUTCH_OF_THE_UNDERCITY,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(c.find_in_hand(P1, &HILL_GIANT).is_some());
    assert_eq!(c.player(P1).life, 17);
    assert_eq!(c.player(P0).life, 20);
    let d = resolve_top(&cast(
        &s,
        P0,
        &CLUTCH_OF_THE_UNDERCITY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(d.player(P0).life, 17, "you, as its controller");
}

#[test]
fn clutch_of_the_undercity_transmutes_for_a_four_drop() {
    let s = Scenario::new()
        .hand(P0, &[CLUTCH_OF_THE_UNDERCITY])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let card = s.find_in_hand(P0, &CLUTCH_OF_THE_UNDERCITY).unwrap();
    let i = ability_index(&s, card, "Transmute");
    let c = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let giant = find_in_library(&c, P0, &HILL_GIANT).unwrap();
    let c = choose(&c, P0, vec![giant]);
    assert!(c.find_in_hand(P0, &HILL_GIANT).is_some());
}

/// Congregation at Dawn: "Search your library for up to three creature cards,
/// reveal them, then shuffle and put those cards on top in any order."
#[test]
fn congregation_at_dawn_stacks_three_creatures() {
    let s = Scenario::new()
        .hand(P0, &[CONGREGATION_AT_DAWN])
        .library(
            P0,
            &[
                FOREST,
                GRIZZLY_BEARS,
                HILL_GIANT,
                ISLAND,
                SAVANNAH_LIONS,
                GOBLIN_PIKER,
            ],
        )
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .seed(3)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &CONGREGATION_AT_DAWN,
        vec![],
        Payment::from_pool(),
    ));
    let forest = find_in_library(&c, P0, &FOREST).unwrap();
    assert!(
        apply(
            &c,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "creature cards only"
    );
    let bears = find_in_library(&c, P0, &GRIZZLY_BEARS).unwrap();
    let giant = find_in_library(&c, P0, &HILL_GIANT).unwrap();
    let lions = find_in_library(&c, P0, &SAVANNAH_LIONS).unwrap();
    let c = choose(&c, P0, vec![bears, giant, lions]);
    let c = choose(&c, P0, vec![lions, bears, giant]);
    let top: Vec<String> = c.player(P0).library[..3]
        .iter()
        .map(|id| c.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(top, vec!["Savannah Lions", "Grizzly Bears", "Hill Giant"]);
    assert_eq!(c.player(P0).library.len(), 6);
}

/// Consult the Necrosages: "Choose one — Target player draws two cards. / Target
/// player discards two cards."
#[test]
fn consult_the_necrosages_both_modes() {
    let s = Scenario::new()
        .hand(P0, &[CONSULT_THE_NECROSAGES])
        .hand(P1, &[FOREST, ISLAND, MOUNTAIN])
        .library(P1, &[PLAINS, SWAMP, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let draw = resolve_top(&cast_mode(
        &s,
        P0,
        &CONSULT_THE_NECROSAGES,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(draw.player(P1).hand.len(), 5);
    let disc = resolve_top(&cast_mode(
        &s,
        P0,
        &CONSULT_THE_NECROSAGES,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(1),
    ));
    let forest = disc.find_in_hand(P1, &FOREST).unwrap();
    let island = disc.find_in_hand(P1, &ISLAND).unwrap();
    let disc = choose(&disc, P1, vec![forest, island]);
    assert_eq!(disc.player(P1).hand.len(), 1);
    assert_eq!(disc.player(P1).graveyard.len(), 2);
}

/// Dark Heart of the Wood: "Sacrifice a Forest: You gain 3 life."
#[test]
fn dark_heart_of_the_wood_sacrifices_a_forest() {
    let s = Scenario::new()
        .battlefield(P0, &[DARK_HEART_OF_THE_WOOD, FOREST, MOUNTAIN])
        .build();
    let heart = s.find_on_battlefield(P0, &DARK_HEART_OF_THE_WOOD).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let i = ability_index(&s, heart, "Sacrifice a Forest");
    let sac = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, heart, i, vec![], sac(mountain)).is_err());
    let c = resolve_top(&activate(&s, P0, heart, i, vec![], sac(forest)).unwrap());
    assert_eq!(c.player(P0).life, 23);
    assert!(c.find_on_battlefield(P0, &FOREST).is_none());
}

/// Dimir Cutpurse: "Whenever this creature deals combat damage to a player, that
/// player discards a card and you draw a card."
#[test]
fn dimir_cutpurse_makes_them_discard_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[DIMIR_CUTPURSE])
        .hand(P1, &[FOREST, ISLAND])
        .library(P0, &[PLAINS, SWAMP])
        .build();
    let cutpurse = s.find_on_battlefield(P0, &DIMIR_CUTPURSE).unwrap();
    let c = resolve_top(&hit_unblocked(&s, cutpurse));
    let forest = c.find_in_hand(P1, &FOREST).unwrap();
    let c = settle(&choose(&c, P1, vec![forest]));
    assert_eq!(c.player(P1).hand.len(), 1);
    assert_eq!(c.player(P1).graveyard.len(), 1);
    assert_eq!(c.player(P0).hand.len(), 1);
    assert_eq!(c.player(P1).life, 18);
}

/// Dimir Doppelganger: "{1}{U}{B}: Exile target creature card from a graveyard.
/// This creature becomes a copy of that card, except it has this ability." A new
/// copy overwrites the old one.
#[test]
fn dimir_doppelganger_copies_and_recopies() {
    let s = Scenario::new()
        .battlefield(P0, &[DIMIR_DOPPELGANGER])
        .graveyard(P1, &[HILL_GIANT, LIGHTNING_BOLT])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let dg = s.find_on_battlefield(P0, &DIMIR_DOPPELGANGER).unwrap();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, dg, "Exile target creature card");
    assert!(
        activate(
            &s,
            P0,
            dg,
            i,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err(),
        "creature cards only"
    );
    let c = resolve_top(
        &activate(
            &s,
            P0,
            dg,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let id = c
        .find_on_battlefield(P0, &HILL_GIANT)
        .expect("it's a Hill Giant now");
    assert_eq!((c.power(id), c.toughness(id)), (Some(3), Some(3)));
    assert!(c.find_in_graveyard(P1, &HILL_GIANT).is_none(), "exiled");
    // It still has the ability: copy something else.
    let i2 = ability_index(&c, id, "Exile target creature card");
    let d = resolve_top(
        &activate(
            &c,
            P0,
            id,
            i2,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let id = d
        .find_on_battlefield(P0, &GRIZZLY_BEARS)
        .expect("now a Grizzly Bears");
    assert_eq!((d.power(id), d.toughness(id)), (Some(2), Some(2)));
    assert!(d.find_on_battlefield(P0, &HILL_GIANT).is_none());
}

/// Dimir Infiltrator: "This creature can't be blocked. Transmute {1}{U}{B}."
#[test]
fn dimir_infiltrator_is_unblockable_and_transmutes() {
    let s = Scenario::new()
        .battlefield(P0, &[DIMIR_INFILTRATOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let inf = s.find_on_battlefield(P0, &DIMIR_INFILTRATOR).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let a = attack(&to_declare_attackers(&s), P0, &[inf], P1);
    let b = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step == Step::CombatDamage
    });
    if matches!(b.pending, Some(Decision::DeclareBlockers { .. })) {
        assert!(try_declare_blocks(&b, P1, &[(bears, inf)]).is_err());
    }
    let t = Scenario::new()
        .hand(P0, &[DIMIR_INFILTRATOR])
        .library(P0, &[GRIZZLY_BEARS, DARK_RITUAL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let card = t.find_in_hand(P0, &DIMIR_INFILTRATOR).unwrap();
    let i = ability_index(&t, card, "Transmute");
    let c = resolve_top(&activate(&t, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let bears = find_in_library(&c, P0, &GRIZZLY_BEARS).unwrap();
    let ritual = find_in_library(&c, P0, &DARK_RITUAL).unwrap();
    assert!(
        apply(
            &c,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![ritual]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 1 isn't 2"
    );
    let c = choose(&c, P0, vec![bears]);
    assert!(c.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Drooling Groodion: "{2}{B}{G}, Sacrifice a creature: Target creature gets +2/+2
/// until end of turn. Another target creature gets -2/-2 until end of turn."
#[test]
fn drooling_groodion_pumps_one_and_shrinks_another() {
    let s = Scenario::new()
        .battlefield(P0, &[DROOLING_GROODION, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let gr = s.find_on_battlefield(P0, &DROOLING_GROODION).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, gr, "Sacrifice a creature");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(lions)],
        ..Payment::from_pool()
    };
    assert!(
        activate(
            &s,
            P0,
            gr,
            i,
            vec![Target::Object(giant), Target::Object(giant)],
            pay.clone()
        )
        .is_err(),
        "the two targets differ"
    );
    let c = settle(
        &activate(
            &s,
            P0,
            gr,
            i,
            vec![Target::Object(bears), Target::Object(giant)],
            pay,
        )
        .unwrap(),
    );
    assert_eq!((c.power(bears), c.toughness(bears)), (Some(4), Some(4)));
    assert_eq!((c.power(giant), c.toughness(giant)), (Some(1), Some(1)));
    assert!(c.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
}

/// Firemane Angel: "At the beginning of your upkeep, if Firemane Angel is in your
/// graveyard or on the battlefield, you may gain 1 life." and its graveyard return.
#[test]
fn firemane_angel_gains_life_on_battlefield_and_in_graveyard() {
    for zone in ["battlefield", "graveyard"] {
        let mut sc = Scenario::new().turn(3).step(Step::Untap).active_player(P0);
        sc = if zone == "battlefield" {
            sc.battlefield(P0, &[FIREMANE_ANGEL])
        } else {
            sc.graveyard(P0, &[FIREMANE_ANGEL])
        };
        let s = sc.unknown_library(P0, 5).unknown_library(P1, 5).build();
        let c = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
        let c = settle(&c);
        let c = if c.pending.is_some() {
            option(&c, P0, 1)
        } else {
            c
        };
        assert_eq!(c.player(P0).life, 21, "{zone}");
    }
    // Declined: no life.
    let s = Scenario::new()
        .turn(3)
        .step(Step::Untap)
        .active_player(P0)
        .battlefield(P0, &[FIREMANE_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let c = settle(&c);
    let c = if c.pending.is_some() {
        option(&c, P0, 0)
    } else {
        c
    };
    assert_eq!(c.player(P0).life, 20);
}

#[test]
fn firemane_angel_returns_from_the_graveyard_only_in_the_upkeep() {
    let build = |step| {
        Scenario::new()
            .turn(3)
            .step(step)
            .active_player(P0)
            .graveyard(P0, &[FIREMANE_ANGEL])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::White, 2)
            .mana(P0, ManaType::Colorless, 6)
            .build()
    };
    let main = build(Step::PrecombatMain);
    let card = main.find_in_graveyard(P0, &FIREMANE_ANGEL).unwrap();
    let i = ability_index(&main, card, "Return this card from your graveyard");
    assert!(activate(&main, P0, card, i, vec![], Payment::from_pool()).is_err());
    let up = build(Step::Upkeep);
    let card = up.find_in_graveyard(P0, &FIREMANE_ANGEL).unwrap();
    let c = resolve_top(&activate(&up, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(c.find_on_battlefield(P0, &FIREMANE_ANGEL).is_some());
}

/// Flame-Kin Zealot: "When this creature enters, creatures you control get +1/+1
/// and gain haste until end of turn." Only creatures on the battlefield then.
#[test]
fn flame_kin_zealot_pumps_current_creatures_only() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[FLAME_KIN_ZEALOT, SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &FLAME_KIN_ZEALOT,
        vec![],
        Payment::from_pool(),
    )));
    let zealot = c.find_on_battlefield(P0, &FLAME_KIN_ZEALOT).unwrap();
    assert_eq!((c.power(zealot), c.toughness(zealot)), (Some(3), Some(3)));
    assert!(c.has_keyword(zealot, Keyword::Haste));
    assert_eq!((c.power(bears), c.toughness(bears)), (Some(3), Some(3)));
    assert!(c.has_keyword(bears, Keyword::Haste));
    assert_eq!(c.power(giant), Some(3), "not an opponent's");
    assert!(!c.has_keyword(giant, Keyword::Haste));
}

/// Glare of Subdual: "Tap an untapped creature you control: Tap target artifact or
/// creature."
#[test]
fn glare_of_subdual_taps_artifacts_and_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GLARE_OF_SUBDUAL, GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[HILL_GIANT, SOL_RING])
        .build();
    let glare = s.find_on_battlefield(P0, &GLARE_OF_SUBDUAL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let i = ability_index(&s, glare, "Tap target artifact or creature");
    let pay = Payment {
        additional: vec![AdditionalCost::Tap(vec![bears])],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, glare, i, vec![Target::Object(forest)], pay.clone()).is_err(),
        "a land is neither"
    );
    let c =
        resolve_top(&activate(&s, P0, glare, i, vec![Target::Object(giant)], pay.clone()).unwrap());
    assert!(c.object(giant).unwrap().tapped && c.object(bears).unwrap().tapped);
    let d = resolve_top(&activate(&s, P0, glare, i, vec![Target::Object(ring)], pay).unwrap());
    assert!(d.object(ring).unwrap().tapped);
    // The cost needs an untapped creature.
    assert!(
        activate(
            &c,
            P0,
            glare,
            i,
            vec![Target::Object(ring)],
            Payment::default()
        )
        .is_err()
    );
}

/// Glimpse the Unthinkable: "Target player mills ten cards."
#[test]
fn glimpse_the_unthinkable_mills_ten() {
    let s = Scenario::new()
        .hand(P0, &[GLIMPSE_THE_UNTHINKABLE])
        .unknown_library(P1, 12)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &GLIMPSE_THE_UNTHINKABLE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(c.player(P1).library.len(), 2);
    assert_eq!(c.player(P1).graveyard.len(), 10);
}

/// Golgari Germination: "Whenever a nontoken creature you control dies, create a
/// 1/1 green Saproling creature token."
#[test]
fn golgari_germination_makes_saprolings_for_nontoken_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLGARI_GERMINATION, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )));
    assert_eq!(tokens_of(&c, P0).len(), 1);
    // The token dying makes no token; an opponent's creature neither.
    let sap = tokens_of(&c, P0)[0];
    let d = settle(&resolve_top(&cast(
        &c,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(sap)],
        Payment::from_pool(),
    )));
    assert!(tokens_of(&d, P0).is_empty());
}

/// Golgari Rotwurm: "{B}, Sacrifice a creature: Target player loses 1 life."
#[test]
fn golgari_rotwurm_drains_for_sacrifices() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLGARI_ROTWURM, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let rot = s.find_on_battlefield(P0, &GOLGARI_ROTWURM).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, rot, "Target player loses 1 life");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            rot,
            i,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(c.player(P1).life, 19);
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Grave-Shell Scarab: "{1}, Sacrifice this creature: Draw a card. Dredge 1."
/// Ruling: sacrifice it to draw, then dredge it back with that very draw.
#[test]
fn grave_shell_scarab_sacrifices_to_draw_and_dredges_back() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAVE_SHELL_SCARAB])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let scarab = s.find_on_battlefield(P0, &GRAVE_SHELL_SCARAB).unwrap();
    let i = ability_index(&s, scarab, "Sacrifice this creature");
    let c = resolve_top(&activate(&s, P0, scarab, i, vec![], Payment::from_pool()).unwrap());
    // The draw offers the dredge replacement.
    let c = option(&c, P0, 1);
    assert!(c.find_in_hand(P0, &GRAVE_SHELL_SCARAB).is_some());
    assert_eq!(c.player(P0).library.len(), 2, "one card milled instead");
    assert_eq!(c.player(P0).hand.len(), 1);
}

/// Guardian of Vitu-Ghazi: a 4/7 with convoke and vigilance.
#[test]
fn guardian_of_vitu_ghazi_has_convoke_and_vigilance() {
    let s = Scenario::new()
        .hand(P0, &[GUARDIAN_OF_VITU_GHAZI])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &GUARDIAN_OF_VITU_GHAZI,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Convoke(vec![bears, lions])],
            ..Payment::from_pool()
        },
    )));
    let g = c.find_on_battlefield(P0, &GUARDIAN_OF_VITU_GHAZI).unwrap();
    assert!(c.has_keyword(g, Keyword::Vigilance));
    assert_eq!((c.power(g), c.toughness(g)), (Some(4), Some(7)));
}

/// Loxodon Hierarch: "When this creature enters, you gain 4 life. {G}{W}, Sacrifice
/// this creature: Regenerate each creature you control."
#[test]
fn loxodon_hierarch_gains_life_and_regenerates_the_team() {
    let s = Scenario::new()
        .hand(P0, &[LOXODON_HIERARCH])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &LOXODON_HIERARCH,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(c.player(P0).life, 24);
    let t = Scenario::new()
        .battlefield(P0, &[LOXODON_HIERARCH, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P1, ManaType::Red, 2)
        .build();
    let hier = t.find_on_battlefield(P0, &LOXODON_HIERARCH).unwrap();
    let bears = t.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = t.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let d = cast(
        &t,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let d = cast(
        &d,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    );
    let d = act(&d, GameAction::pass(P1));
    let i = ability_index(&d, hier, "Regenerate each creature");
    let d = resolve_top(&activate(&d, P0, hier, i, vec![], Payment::from_pool()).unwrap());
    let d = settle(&resolve_top(&resolve_top(&d)));
    assert!(d.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(d.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(
        d.find_on_battlefield(P0, &LOXODON_HIERARCH).is_none(),
        "sacrificed"
    );
}

// ----- Chorus of the Conclave -----

/// Chorus of the Conclave: paying {3} more for Grizzly Bears makes it enter
/// with three +1/+1 counters; the client is offered the payment.
#[test]
fn chorus_of_the_conclave_pays_mana_for_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[CHORUS_OF_THE_CONCLAVE])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let chorus = s.find_on_battlefield(P0, &CHORUS_OF_THE_CONCLAVE).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let info = queries::cast_info(&s, bears, false).unwrap();
    assert_eq!(info.mana_for_counters.len(), 1);
    assert_eq!(info.mana_for_counters[0].source, chorus);
    let payment = Payment {
        additional: vec![AdditionalCost::ManaForCounters {
            source: chorus,
            amount: 3,
        }],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], payment).unwrap());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
}

/// Ruling: only while Chorus is on the battlefield, so not for Chorus
/// itself.
#[test]
fn chorus_of_the_conclave_doesnt_offer_it_for_itself() {
    let s = Scenario::new().hand(P0, &[CHORUS_OF_THE_CONCLAVE]).build();
    let chorus = s.find_in_hand(P0, &CHORUS_OF_THE_CONCLAVE).unwrap();
    assert!(
        queries::cast_info(&s, chorus, false)
            .unwrap()
            .mana_for_counters
            .is_empty()
    );
}

fn bf_ids(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().controller == p)
        .collect()
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn dmg(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).unwrap().damage
}

/// Mindleech Mass: "Trample. Whenever this creature deals combat damage to a
/// player, you may look at that player's hand. If you do, you may cast a spell from
/// among those cards without paying its mana cost." A permanent enters under your
/// control; an instant goes to its owner's graveyard.
#[test]
fn mindleech_mass_casts_a_spell_from_their_hand() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[MINDLEECH_MASS])
            .hand(P1, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = build();
    let mass = s.find_on_battlefield(P0, &MINDLEECH_MASS).unwrap();
    assert!(s.has_keyword(mass, Keyword::Trample));
    let h = hit_unblocked(&s, mass);
    let c = resolve_top(&h);
    assert_eq!(life(&c, P1), 14);
    let c = option(&c, P0, 1);
    let bears = c.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let d = settle(&resolve_top(
        &cast_from(&c, P0, bears, vec![], free()).unwrap(),
    ));
    assert!(
        d.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "enters under your control"
    );
    assert!(d.find_in_hand(P1, &LIGHTNING_BOLT).is_some());
    // An instant cast this way goes to its owner's graveyard.
    let h = resolve_top(&hit_unblocked(&build(), mass));
    let h = option(&h, P0, 1);
    let bolt = h.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let h = settle(&resolve_top(
        &cast_from(&h, P0, bolt, vec![Target::Player(P1)], free()).unwrap(),
    ));
    assert!(h.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(life(&h, P1), 11);
    // Declined: nothing is cast.
    let e = hit_unblocked(&build(), mass);
    let e = resolve_top(&e);
    let e = option(&e, P0, 0);
    assert_eq!(e.player(P1).hand.len(), 2);
}

/// Moroii: "At the beginning of your upkeep, you lose 1 life."
#[test]
fn moroii_costs_its_controller_life_each_upkeep() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Untap)
        .active_player(P0)
        .battlefield(P0, &[MOROII])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let c = settle(&c);
    assert_eq!(life(&c, P0), 19);
    let id = c.find_on_battlefield(P0, &MOROII).unwrap();
    assert!(c.has_keyword(id, Keyword::Flying));
}

/// Phytohydra: "If damage would be dealt to this creature, put that many +1/+1
/// counters on it instead." Not prevention.
#[test]
fn phytohydra_turns_damage_into_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYTOHYDRA])
        .hand(P1, &[SHOCK, LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 2)
        .build();
    let hydra = s.find_on_battlefield(P0, &PHYTOHYDRA).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(hydra)],
        Payment::from_pool(),
    )));
    let h = c.object(hydra).unwrap();
    assert_eq!(h.counter(&CounterKind::PlusOnePlusOne), 2);
    assert_eq!(h.damage, 0, "no damage was dealt");
    assert_eq!((c.power(hydra), c.toughness(hydra)), (Some(3), Some(3)));
    let d = settle(&resolve_top(&cast(
        &c,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(hydra)],
        Payment::from_pool(),
    )));
    assert_eq!(
        d.object(hydra)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        5
    );
}

/// Pollenbright Wings: "Enchanted creature has flying. Whenever enchanted creature
/// deals combat damage to a player, create that many 1/1 green Saproling creature
/// tokens."
#[test]
fn pollenbright_wings_flies_and_makes_saprolings() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[POLLENBRIGHT_WINGS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &POLLENBRIGHT_WINGS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )));
    assert!(c.has_keyword(bears, Keyword::Flying));
    let d = settle(&resolve_top(&hit_unblocked(&c, bears)));
    assert_eq!(tokens_of(&d, P0).len(), 2, "as many as the damage");
}

/// Psychic Drain: "Target player mills X cards and you gain X life."
#[test]
fn psychic_drain_mills_and_gains_x() {
    let s = Scenario::new()
        .hand(P0, &[PSYCHIC_DRAIN])
        .unknown_library(P1, 8)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let c = resolve_top(&cast_x(
        &s,
        P0,
        &PSYCHIC_DRAIN,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(c.player(P1).library.len(), 5);
    assert_eq!(life(&c, P0), 23);
    let z = resolve_top(&cast_x(
        &s,
        P0,
        &PSYCHIC_DRAIN,
        vec![Target::Player(P1)],
        0,
        Payment::from_pool(),
    ));
    assert_eq!(life(&z, P0), 20);
}

/// Rally the Righteous: "Radiance — Untap target creature and each other creature
/// that shares a color with it. Those creatures get +2/+0 until end of turn."
#[test]
fn rally_the_righteous_untaps_and_pumps_the_color_group() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GOBLIN_PIKER, GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .hand(P0, &[RALLY_THE_RIGHTEOUS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let piker = s.find_on_battlefield(P0, &GOBLIN_PIKER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &RALLY_THE_RIGHTEOUS,
        vec![Target::Object(piker)],
        Payment::from_pool(),
    ));
    for id in [piker, giant] {
        assert!(!c.object(id).unwrap().tapped);
    }
    assert!(c.object(bears).unwrap().tapped);
    assert_eq!(c.power(piker), Some(4));
    assert_eq!(c.power(giant), Some(5));
    assert_eq!(c.power(bears), Some(2));
}

/// Razia, Boros Archangel: "{T}: The next 3 damage that would be dealt to target
/// creature you control this turn is dealt to another target creature instead."
/// Ruling: it needn't be from one source; a partial redirect continues.
#[test]
fn razia_redirects_three_damage_across_sources() {
    let s = Scenario::new()
        .battlefield(P0, &[RAZIA_BOROS_ARCHANGEL, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .hand(P1, &[SHOCK, SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Red, 2)
        .build();
    let razia = s.find_on_battlefield(P0, &RAZIA_BOROS_ARCHANGEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, razia, "The next 3 damage");
    assert!(
        activate(
            &s,
            P0,
            razia,
            i,
            vec![Target::Object(giant), Target::Object(bears)],
            Payment::default()
        )
        .is_err(),
        "the first target is yours"
    );
    let a = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let a = act(&a, GameAction::pass(P1));
    let a = resolve_top(
        &activate(
            &a,
            P0,
            razia,
            i,
            vec![Target::Object(bears), Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    let a = settle(&resolve_top(&a));
    assert_eq!(dmg(&a, giant), 2);
    assert_eq!(dmg(&a, bears), 0);
    // Second Shock: only 1 more is redirected, 1 hits the Bears.
    let b = cast(
        &a,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let b = settle(&resolve_top(&b));
    assert_eq!(dmg(&b, giant), 3);
    assert_eq!(dmg(&b, bears), 1);
}

/// Razia's Purification: "Each player chooses three permanents they control, then
/// sacrifices the rest." With three or fewer, nothing is sacrificed.
#[test]
fn razias_purification_keeps_three_each() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[GRIZZLY_BEARS, HILL_GIANT, FOREST, MOUNTAIN, SAVANNAH_LIONS],
        )
        .battlefield(P1, &[GOBLIN_PIKER, ISLAND])
        .hand(P0, &[RAZIAS_PURIFICATION])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let keep: Vec<ObjectId> = [GRIZZLY_BEARS, HILL_GIANT, FOREST]
        .iter()
        .map(|c| s.find_on_battlefield(P0, c).unwrap())
        .collect();
    let c = resolve_top(&cast(
        &s,
        P0,
        &RAZIAS_PURIFICATION,
        vec![],
        Payment::from_pool(),
    ));
    let c = choose(&c, P0, keep.clone());
    let c = if c.pending.is_some() {
        let ids = bf_ids(&c, P1);
        choose(&c, P1, ids)
    } else {
        c
    };
    let c = settle(&c);
    assert_eq!(bf_ids(&c, P0).len(), 3);
    for id in keep {
        assert!(c.battlefield.contains(&id));
    }
    assert_eq!(bf_ids(&c, P1).len(), 2, "nothing sacrificed");
}

/// Savra: black creature sacrificed: pay 2 life, each other player sacrifices a
/// creature; green: may gain 2; a black-green one triggers both.
#[test]
fn savra_punishes_black_sacrifices_and_gains_for_green() {
    let build = || {
        Scenario::new()
            .battlefield(
                P0,
                &[
                    SAVRA_QUEEN_OF_THE_GOLGARI,
                    GOLGARI_ROTWURM,
                    DIMIR_CUTPURSE,
                    GRIZZLY_BEARS,
                ],
            )
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let s = build();
    let rot = s.find_on_battlefield(P0, &GOLGARI_ROTWURM).unwrap();
    let cut = s.find_on_battlefield(P0, &DIMIR_CUTPURSE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, rot, "Target player loses 1 life");
    let sac = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    // Black: pay the life.
    let c = resolve_top(&activate(&s, P0, rot, i, vec![Target::Player(P1)], sac(cut)).unwrap());
    let c = pay(&c, P0, Some(Payment::default()));
    let c = settle(&c);
    assert_eq!(life(&c, P0), 18);
    assert!(c.find_on_battlefield(P1, &HILL_GIANT).is_none());
    // Black: decline.
    let d = resolve_top(&activate(&s, P0, rot, i, vec![Target::Player(P1)], sac(cut)).unwrap());
    let d = pay(&d, P0, None);
    let d = settle(&d);
    assert_eq!(life(&d, P0), 20);
    assert!(d.find_on_battlefield(P1, &HILL_GIANT).is_some());
    // Green: may gain 2.
    let e = resolve_top(&activate(&s, P0, rot, i, vec![Target::Player(P1)], sac(bears)).unwrap());
    let e = option(&e, P0, 1);
    assert_eq!(life(&e, P0), 22);
}

/// Searing Meditation: "Whenever you gain life, you may pay {2}. If you do, this
/// enchantment deals 2 damage to any target." Once per life-gaining event.
#[test]
fn searing_meditation_triggers_once_per_gain() {
    let s = Scenario::new()
        .battlefield(P0, &[SEARING_MEDITATION])
        .hand(P0, &[LOXODON_HIERARCH])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &LOXODON_HIERARCH,
        vec![],
        Payment::from_pool(),
    ));
    // Hierarch's gain-4 trigger resolves; Meditation then triggers for it.
    let c = resolve_top(&c);
    let c = choose_targets(&c, P0, vec![Target::Player(P1)]);
    assert_eq!(c.stack.len(), 1, "one trigger for 4 life");
    let paid = resolve_top(&c);
    let paid = pay(&paid, P0, Some(Payment::from_pool()));
    assert_eq!(life(&paid, P1), 18);
    let unpaid = resolve_top(&c);
    let unpaid = pay(&unpaid, P0, None);
    assert_eq!(life(&unpaid, P1), 20);
}

/// Seeds of Strength: "Target creature gets +1/+1 until end of turn." three times;
/// the same creature may be chosen each time.
#[test]
fn seeds_of_strength_stacks_on_one_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[SEEDS_OF_STRENGTH])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &SEEDS_OF_STRENGTH,
        vec![
            Target::Object(bears),
            Target::Object(bears),
            Target::Object(bears),
        ],
        Payment::from_pool(),
    ));
    assert_eq!((c.power(bears), c.toughness(bears)), (Some(5), Some(5)));
    let d = resolve_top(&cast(
        &s,
        P0,
        &SEEDS_OF_STRENGTH,
        vec![
            Target::Object(bears),
            Target::Object(lions),
            Target::Object(bears),
        ],
        Payment::from_pool(),
    ));
    assert_eq!(d.power(bears), Some(4));
    assert_eq!(d.power(lions), Some(3));
}

/// Selesnya Evangel: "{1}, {T}, Tap an untapped creature you control: Create a 1/1
/// green Saproling creature token."
#[test]
fn selesnya_evangel_taps_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SELESNYA_EVANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ev = s.find_on_battlefield(P0, &SELESNYA_EVANGEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, ev, "Create a 1/1 green Saproling");
    let pay = Payment {
        additional: vec![AdditionalCost::Tap(vec![bears])],
        ..Payment::from_pool()
    };
    let c = settle(&activate(&s, P0, ev, i, vec![], pay).unwrap());
    assert_eq!(tokens_of(&c, P0).len(), 1);
    assert!(c.object(ev).unwrap().tapped && c.object(bears).unwrap().tapped);
    // Alone, it has nothing else to tap.
    let t = Scenario::new()
        .battlefield(P0, &[SELESNYA_EVANGEL])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ev = t.find_on_battlefield(P0, &SELESNYA_EVANGEL).unwrap();
    assert!(activate(&t, P0, ev, i, vec![], Payment::from_pool()).is_err());
}

/// Selesnya Sagittars: "Reach. This creature can block an additional creature each
/// combat."
#[test]
fn selesnya_sagittars_blocks_two_attackers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[SELESNYA_SAGITTARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let sag = s.find_on_battlefield(P1, &SELESNYA_SAGITTARS).unwrap();
    assert!(s.has_keyword(sag, Keyword::Reach));
    let a = attack(&s, P0, &[bears, lions], P1);
    let b = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&b, P1, &[(sag, bears), (sag, lions)]).is_ok());
}

/// Shambling Shell: "Sacrifice this creature: Put a +1/+1 counter on target
/// creature. Dredge 3."
#[test]
fn shambling_shell_sacrifices_for_a_counter_and_dredges() {
    let s = Scenario::new()
        .battlefield(P0, &[SHAMBLING_SHELL, GRIZZLY_BEARS])
        .build();
    let shell = s.find_on_battlefield(P0, &SHAMBLING_SHELL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, shell, "Put a +1/+1 counter");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            shell,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(
        c.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert!(c.find_in_graveyard(P0, &SHAMBLING_SHELL).is_some());
    let d = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .graveyard(P0, &[SHAMBLING_SHELL])
        .library(P0, &[FOREST; 5])
        .build();
    let d = act(&act(&d, GameAction::pass(P0)), GameAction::pass(P1));
    let d = option(&d, P0, 1);
    assert!(d.find_in_hand(P0, &SHAMBLING_SHELL).is_some());
}

/// Sunhome Enforcer: "Whenever this creature deals combat damage, you gain that
/// much life. {1}{R}: This creature gets +1/+0 until end of turn."
#[test]
fn sunhome_enforcer_gains_life_for_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNHOME_ENFORCER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let en = s.find_on_battlefield(P0, &SUNHOME_ENFORCER).unwrap();
    let i = ability_index(&s, en, "+1/+0");
    let c = resolve_top(&activate(&s, P0, en, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(c.power(en), Some(3));
    let d = settle(&hit_unblocked(&c, en));
    assert_eq!(life(&d, P1), 17);
    assert_eq!(life(&d, P0), 23, "gains the 3 damage dealt");
}

/// Szadek: "If Szadek would deal combat damage to a player, instead put that many
/// +1/+1 counters on Szadek and that player mills that many cards."
#[test]
fn szadek_grows_and_mills_instead_of_damaging() {
    let s = Scenario::new()
        .battlefield(P0, &[SZADEK_LORD_OF_SECRETS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 10)
        .build();
    let sz = s.find_on_battlefield(P0, &SZADEK_LORD_OF_SECRETS).unwrap();
    let c = settle(&hit_unblocked(&s, sz));
    assert_eq!(life(&c, P1), 20, "no damage dealt");
    assert_eq!(
        c.object(sz).unwrap().counter(&CounterKind::PlusOnePlusOne),
        5
    );
    assert_eq!(c.player(P1).library.len(), 5);
}

/// Thundersong Trumpeter: "{T}: Target creature can't attack or block this turn."
#[test]
fn thundersong_trumpeter_stops_attacks_and_blocks() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .battlefield(P0, &[THUNDERSONG_TRUMPETER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let tr = s.find_on_battlefield(P0, &THUNDERSONG_TRUMPETER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, tr, "can't attack or block");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            tr,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let d = to_declare_attackers(&c);
    assert!(try_declare_attack(&d, P0, &[bears], P1).is_err());
}

/// Tolsimir Wolfblood: "Other green creatures you control get +1/+1. Other white
/// creatures you control get +1/+1. {T}: Create Voja, a legendary 2/2 green and
/// white Wolf creature token." Voja, green and white, gets +2/+2; the legend rule
/// applies to a second Voja.
#[test]
fn tolsimir_pumps_and_makes_voja() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                TOLSIMIR_WOLFBLOOD,
                GRIZZLY_BEARS,
                SAVANNAH_LIONS,
                HILL_GIANT,
            ],
        )
        .build();
    let tol = s.find_on_battlefield(P0, &TOLSIMIR_WOLFBLOOD).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(lions), Some(3));
    assert_eq!(s.power(giant), Some(3), "red");
    assert_eq!(s.power(tol), Some(3), "other creatures only");
    let i = ability_index(&s, tol, "Create Voja");
    let c = settle(&activate(&s, P0, tol, i, vec![], Payment::default()).unwrap());
    let voja = tokens_of(&c, P0)[0];
    assert_eq!((c.power(voja), c.toughness(voja)), (Some(4), Some(4)));
    let o = c.object(voja).unwrap();
    assert_eq!(o.card.name, "Voja");
    assert!(c.characteristics(voja).unwrap().has_subtype("Wolf"));
}

/// Twisted Justice: "Target player sacrifices a creature of their choice. You draw
/// cards equal to that creature's power."
#[test]
fn twisted_justice_draws_for_the_sacrificed_power() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[TWISTED_JUSTICE])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN, SWAMP])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &TWISTED_JUSTICE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )));
    assert!(c.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(c.player(P0).hand.len(), 3);
}

/// Vulturous Zombie: "Flying. Whenever a card is put into an opponent's graveyard
/// from anywhere, put a +1/+1 counter on this creature." Cards only.
#[test]
fn vulturous_zombie_grows_when_opponents_cards_hit_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[VULTUROUS_ZOMBIE])
        .hand(P1, &[SHOCK])
        .hand(P0, &[LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let vz = s.find_on_battlefield(P0, &VULTUROUS_ZOMBIE).unwrap();
    assert!(s.has_keyword(vz, Keyword::Flying));
    let c = settle(&resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    )));
    assert_eq!(
        c.object(vz).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Watchwolf: a 3/3 Wolf for {G}{W}.
#[test]
fn watchwolf_is_a_three_three() {
    let s = Scenario::new().battlefield(P0, &[WATCHWOLF]).build();
    let w = s.find_on_battlefield(P0, &WATCHWOLF).unwrap();
    assert_eq!((s.power(w), s.toughness(w)), (Some(3), Some(3)));
}

/// Woodwraith Corrupter: "{1}{B}{G}, {T}: Target Forest becomes a 4/4 black and
/// green Elemental Horror creature. It's still a land." No duration.
#[test]
fn woodwraith_corrupter_animates_a_forest_for_good() {
    let s = Scenario::new()
        .battlefield(P0, &[WOODWRAITH_CORRUPTER, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let wc = s.find_on_battlefield(P0, &WOODWRAITH_CORRUPTER).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let i = ability_index(&s, wc, "Target Forest becomes");
    assert!(
        activate(
            &s,
            P0,
            wc,
            i,
            vec![Target::Object(mountain)],
            Payment::from_pool()
        )
        .is_err(),
        "a Forest only"
    );
    let c = resolve_top(
        &activate(
            &s,
            P0,
            wc,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let ch = c.characteristics(forest).unwrap();
    assert!(ch.has_type(CardType::Creature) && ch.has_type(CardType::Land));
    assert_eq!((c.power(forest), c.toughness(forest)), (Some(4), Some(4)));
    let d = advance_until(&c, |s| s.turn.number > c.turn.number);
    assert_eq!(d.power(forest), Some(4), "lasts past the turn");
}

/// Woodwraith Strangler: "Exile a creature card from your graveyard: Regenerate
/// this creature."
#[test]
fn woodwraith_strangler_exiles_a_creature_card_to_regenerate() {
    let s = Scenario::new()
        .battlefield(P0, &[WOODWRAITH_STRANGLER])
        .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .hand(P1, &[SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let ws = s.find_on_battlefield(P0, &WOODWRAITH_STRANGLER).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let c = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(ws)],
        Payment::from_pool(),
    );
    let c = act(&c, GameAction::pass(P1));
    let i = ability_index(&c, ws, "Regenerate");
    let pay = |id| Payment {
        additional: vec![AdditionalCost::Exile(id)],
        ..Payment::default()
    };
    assert!(
        activate(&c, P0, ws, i, vec![], pay(bolt)).is_err(),
        "creature cards only"
    );
    let d = resolve_top(&activate(&c, P0, ws, i, vec![], pay(bears)).unwrap());
    let d = settle(&resolve_top(&d));
    assert!(d.find_on_battlefield(P0, &WOODWRAITH_STRANGLER).is_some());
    assert!(d.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
}

/// Boros Guildmage: hybrid {R/W}{R/W}; "{1}{R}: Target creature gains haste until
/// end of turn. {1}{W}: Target creature gains first strike until end of turn."
#[test]
fn boros_guildmage_grants_haste_and_first_strike() {
    let s = Scenario::new()
        .hand(P0, &[BOROS_GUILDMAGE])
        .mana(P0, ManaType::White, 2)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &BOROS_GUILDMAGE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        c.find_on_battlefield(P0, &BOROS_GUILDMAGE).is_some(),
        "hybrid paid with W"
    );
    let s = Scenario::new()
        .battlefield(P0, &[BOROS_GUILDMAGE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let gm = s.find_on_battlefield(P0, &BOROS_GUILDMAGE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let h = ability_index(&s, gm, "gains haste");
    let f = ability_index(&s, gm, "gains first strike");
    let d = resolve_top(
        &activate(
            &s,
            P0,
            gm,
            h,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(d.has_keyword(bears, Keyword::Haste));
    let e = resolve_top(
        &activate(
            &d,
            P0,
            gm,
            f,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(e.has_keyword(bears, Keyword::FirstStrike));
}

/// Boros Recruit: first strike, castable with {R} or {W}.
#[test]
fn boros_recruit_is_hybrid_with_first_strike() {
    for color in [ManaType::Red, ManaType::White] {
        let s = Scenario::new()
            .hand(P0, &[BOROS_RECRUIT])
            .mana(P0, color, 1)
            .build();
        let c = resolve_top(&cast(&s, P0, &BOROS_RECRUIT, vec![], Payment::from_pool()));
        let id = c.find_on_battlefield(P0, &BOROS_RECRUIT).unwrap();
        assert!(c.has_keyword(id, Keyword::FirstStrike));
    }
    let s = Scenario::new()
        .hand(P0, &[BOROS_RECRUIT])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(try_cast(&s, P0, &BOROS_RECRUIT, vec![], Payment::from_pool()).is_err());
}

/// Centaur Safeguard: "When this creature dies, you may gain 3 life." Hybrid {G/W}.
#[test]
fn centaur_safeguard_may_gain_three_on_death() {
    let s = Scenario::new()
        .battlefield(P0, &[CENTAUR_SAFEGUARD])
        .hand(P1, &[SHOCK, SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let cs = s.find_on_battlefield(P0, &CENTAUR_SAFEGUARD).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(cs)],
        Payment::from_pool(),
    )));
    let yes = option(&c, P0, 1);
    assert_eq!(life(&yes, P0), 23);
    let no = option(&c, P0, 0);
    assert_eq!(life(&no, P0), 20);
}

/// Dimir Guildmage: "{3}{U}: Target player draws a card. Activate only as a
/// sorcery. {3}{B}: Target player discards a card. Activate only as a sorcery."
#[test]
fn dimir_guildmage_draws_and_discards_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[DIMIR_GUILDMAGE])
        .hand(P1, &[FOREST])
        .library(P1, &[ISLAND, SWAMP])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let gm = s.find_on_battlefield(P0, &DIMIR_GUILDMAGE).unwrap();
    let d = ability_index(&s, gm, "draws a card");
    let x = ability_index(&s, gm, "discards a card");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            gm,
            d,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(c.player(P1).hand.len(), 2);
    let e = resolve_top(
        &activate(
            &s,
            P0,
            gm,
            x,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(e.player(P1).hand.len(), 0, "their only card is discarded");
    assert!(e.find_in_graveyard(P1, &FOREST).is_some());
    // Not in combat: sorcery speed only.
    let t = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[DIMIR_GUILDMAGE])
        .library(P1, &[ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let gm = t.find_on_battlefield(P0, &DIMIR_GUILDMAGE).unwrap();
    assert!(
        activate(
            &t,
            P0,
            gm,
            d,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Gleancrawler: "Trample. At the beginning of your end step, return to your hand
/// all creature cards in your graveyard that were put there from the battlefield
/// this turn."
#[test]
fn gleancrawler_returns_creatures_that_died_this_turn() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .battlefield(P0, &[GLEANCRAWLER, GRIZZLY_BEARS])
        .graveyard(P0, &[HILL_GIANT])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let crawler = s.find_on_battlefield(P0, &GLEANCRAWLER).unwrap();
    assert!(s.has_keyword(crawler, Keyword::Trample));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = act(&s, GameAction::pass(P0));
    let c = cast(
        &c,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let c = act(&c, GameAction::pass(P1));
    let c = settle(&resolve_top(&c));
    assert!(c.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let d = advance_until(&c, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let d = settle(&d);
    assert!(
        d.find_in_hand(P0, &GRIZZLY_BEARS).is_some(),
        "died this turn"
    );
    assert!(
        d.find_in_graveyard(P0, &HILL_GIANT).is_some(),
        "was there already"
    );
}

// ----- Gaze of the Gorgon -----

/// P0 attacks with Grizzly Bears and Hill Giant; Giant Spider blocks the
/// Bears and Wall of Denial the Giant; then P0 casts Gaze of the Gorgon on
/// the Bears.
fn gaze_of_the_gorgon_in_combat() -> (GameState, [ObjectId; 4]) {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GIANT_SPIDER, WALL_OF_DENIAL])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, ISLAND])
        .hand(P0, &[GAZE_OF_THE_GORGON, UNSUMMON])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    let wall = s.find_on_battlefield(P1, &WALL_OF_DENIAL).unwrap();
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[bears, giant], P1));
    let s = try_declare_blocks(&s, P1, &[(spider, bears), (wall, giant)]).unwrap();
    let forests: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|&id| s.object(id).unwrap().card.name == "Forest")
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GAZE_OF_THE_GORGON,
        vec![Target::Object(bears)],
        Payment::tap(&forests),
    ));
    (s, [bears, giant, spider, wall])
}

/// The Bears regenerate from the Spider's damage; at end of combat the
/// Spider that blocked them is destroyed, the other pair isn't.
#[test]
fn gaze_of_the_gorgon_destroys_only_its_targets_blockers() {
    let (s, [bears, giant, spider, wall]) = gaze_of_the_gorgon_in_combat();
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.object(bears).is_some(), "regenerated");
    assert!(s.object(spider).is_none());
    assert!(s.object(giant).is_some());
    assert!(s.object(wall).is_some());
}

/// Ruling: it doesn't matter whether the target is still on the
/// battlefield at end of combat: the Bears are returned to hand, the
/// Spider that blocked them is still destroyed.
#[test]
fn gaze_of_the_gorgon_works_after_its_target_is_gone() {
    let (s, [bears, giant, spider, wall]) = gaze_of_the_gorgon_in_combat();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(bears)],
        Payment::tap(&[s.find_on_battlefield(P0, &ISLAND).unwrap()]),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.object(spider).is_none());
    assert!(s.object(giant).is_some());
    assert!(s.object(wall).is_some());
}

/// Golgari Guildmage: hybrid {B/G}{B/G}; "{4}{B}, Sacrifice a creature: Return target
/// creature card from your graveyard to your hand. {4}{G}: Put a +1/+1 counter on
/// target creature."
#[test]
fn golgari_guildmage_recurs_creatures_and_adds_counters() {
    let s = Scenario::new()
        .hand(P0, &[GOLGARI_GUILDMAGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &GOLGARI_GUILDMAGE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        c.find_on_battlefield(P0, &GOLGARI_GUILDMAGE).is_some(),
        "hybrid paid with G"
    );
    let s = Scenario::new()
        .battlefield(P0, &[GOLGARI_GUILDMAGE, GRIZZLY_BEARS])
        .graveyard(P0, &[HILL_GIANT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let gm = s.find_on_battlefield(P0, &GOLGARI_GUILDMAGE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let r = ability_index(&s, gm, "Return target creature card");
    let p = ability_index(&s, gm, "+1/+1 counter");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, gm, r, vec![Target::Object(bolt)], pay.clone()).is_err(),
        "creature cards only"
    );
    let c = resolve_top(&activate(&s, P0, gm, r, vec![Target::Object(giant)], pay).unwrap());
    assert!(c.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let d = resolve_top(
        &activate(
            &s,
            P0,
            gm,
            p,
            vec![Target::Object(gm)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        d.object(gm).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Lurking Informant: "{2}, {T}: Look at the top card of target player's library.
/// You may put that card into that player's graveyard."
#[test]
fn lurking_informant_may_mill_the_top_card() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[LURKING_INFORMANT])
            .library(P1, &[HILL_GIANT, FOREST])
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = build();
    let li = s.find_on_battlefield(P0, &LURKING_INFORMANT).unwrap();
    let i = ability_index(&s, li, "Look at the top card");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            li,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let top = c.player(P1).library[0];
    let yes = choose(&c, P0, vec![top]);
    assert!(
        yes.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        "that player's graveyard"
    );
    let no = choose(&c, P0, vec![]);
    assert_eq!(no.player(P1).library.len(), 2);
    // Hybrid {U/B}: payable with black.
    let t = Scenario::new()
        .hand(P0, &[LURKING_INFORMANT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    assert!(try_cast(&t, P0, &LURKING_INFORMANT, vec![], Payment::from_pool()).is_ok());
}

/// Privileged Position: "Other permanents you control have hexproof."
#[test]
fn privileged_position_protects_other_permanents_only() {
    let s = Scenario::new()
        .battlefield(P0, &[PRIVILEGED_POSITION, GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let pos = s.find_on_battlefield(P0, &PRIVILEGED_POSITION).unwrap();
    assert!(s.has_keyword(bears, Keyword::Hexproof));
    assert!(
        !s.has_keyword(pos, Keyword::Hexproof),
        "other permanents only"
    );
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "opponents can't target it"
    );
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Selesnya Guildmage: "{3}{G}: Create a 1/1 green Saproling creature token.
/// {3}{W}: Creatures you control get +1/+1 until end of turn."
#[test]
fn selesnya_guildmage_makes_saprolings_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[SELESNYA_GUILDMAGE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let gm = s.find_on_battlefield(P0, &SELESNYA_GUILDMAGE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let sap = ability_index(&s, gm, "Saproling");
    let pump = ability_index(&s, gm, "+1/+1 until end of turn");
    let c = resolve_top(&activate(&s, P0, gm, sap, vec![], Payment::from_pool()).unwrap());
    assert_eq!(tokens_of(&c, P0).len(), 1);
    let d = resolve_top(&activate(&c, P0, gm, pump, vec![], Payment::from_pool()).unwrap());
    assert_eq!(d.power(bears), Some(3));
    assert_eq!(d.power(tokens_of(&d, P0)[0]), Some(2));
    assert_eq!(d.power(giant), Some(3), "only your creatures");
}

/// On the opponent's turn: you choose their attackers, they declare those,
/// and you still block as usual. Not after attackers are declared.
#[test]
fn master_warcraft_chooses_the_opponents_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P1, &[MASTER_WARCRAFT, MASTER_WARCRAFT])
        .mana(P1, ManaType::Red, 8)
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let s = act(&s, GameAction::PassPriority { player: P0 });
    let s = play(&s, P1, &MASTER_WARCRAFT, vec![]);
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    assert_eq!(
        s.pending,
        Some(Decision::ChooseAttackers {
            player: P1,
            attacking: P0,
            candidates: vec![bears, giant],
        })
    );
    let s = choose(&s, P1, vec![bears]);
    let s = attack(&s, P0, &[bears], P1);
    assert!(s.object(bears).unwrap().is_attacking());
    let theirs = act(&s, GameAction::PassPriority { player: P0 });
    let second = theirs.find_in_hand(P1, &MASTER_WARCRAFT).unwrap();
    assert!(cast_from(&theirs, P1, second, vec![], Payment::from_pool()).is_err());
    let s = to_declare_blockers(&s);
    assert_eq!(s.pending, Some(Decision::declare_blockers(P1)));
}

/// On your turn: you choose how the opponent's creatures block.
#[test]
fn master_warcraft_chooses_the_opponents_blocks() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MASTER_WARCRAFT])
        .mana(P0, ManaType::White, 4)
        .build();
    let (giant, bears) = (bf(&s, P0, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let s = to_declare_attackers(&play(&s, P0, &MASTER_WARCRAFT, vec![]));
    let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    let s = block(&s, P0, bears, giant);
    assert!(s.object(giant).unwrap().blocked);
}

/// Razia's Purification: exactly three are chosen, not fewer.
#[test]
fn razias_purification_keeps_no_fewer_than_three() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST, MOUNTAIN])
        .hand(P0, &[RAZIAS_PURIFICATION])
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::White, 1)
        .build();
    let two = vec![bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &FOREST)];
    let s = play(&s, P0, &RAZIAS_PURIFICATION, vec![]);
    let two = GameAction::ChooseObjects {
        player: P0,
        objects: two,
    };
    assert!(apply(&s, two, &ApplyFlags::NONE).is_err());
}
