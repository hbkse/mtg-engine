//! Behaviour tests for the black Gatecrash (GTC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Helpers ---------------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn attack_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, attackers, P1)
}

fn to_declare_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

/// Casts a spell with `card` on the battlefield (extort), pays extort or
/// declines it, and returns the two players' life totals afterwards.
fn extort_with(card: OracleId, pay_it: bool) -> (i32, i32) {
    let s = Scenario::new()
        .battlefield(P0, &[card])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment {
            pool: Some(vec![0]),
            ..Payment::default()
        },
    );
    assert_eq!(s.stack.len(), 2, "the extort trigger above the spell");
    let s = resolve_top(&s);
    let s = pay(&s, P0, pay_it.then(Payment::from_pool));
    (s.player(P0).life, s.player(P1).life)
}

fn token_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == name))
        .collect()
}

// ----- Extort ------------------------------------------------------------------

/// Basilica Screecher: flying, extort.
#[test]
fn basilica_screecher_flies_and_extorts() {
    let s = Scenario::new()
        .battlefield(P0, &[BASILICA_SCREECHER])
        .build();
    let bat = s.find_on_battlefield(P0, &BASILICA_SCREECHER).unwrap();
    assert!(s.has_keyword(bat, Keyword::Flying));
    assert_eq!(extort_with(BASILICA_SCREECHER, true), (21, 19));
    assert_eq!(extort_with(BASILICA_SCREECHER, false), (20, 20));
}

/// Syndicate Enforcer: extort.
#[test]
fn syndicate_enforcer_extorts() {
    assert_eq!(extort_with(SYNDICATE_ENFORCER, true), (21, 19));
}

/// Crypt Ghast: extort, and whenever you tap a Swamp for mana, add an
/// additional {B} (only your Swamps).
#[test]
fn crypt_ghast_extorts_and_doubles_swamps() {
    assert_eq!(extort_with(CRYPT_GHAST, true), (21, 19));
    let s = Scenario::new()
        .battlefield(P0, &[CRYPT_GHAST, SWAMP, FOREST])
        .battlefield(P1, &[SWAMP])
        .build();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let theirs = s.find_on_battlefield(P1, &SWAMP).unwrap();
    let doubled = activate(&s, P0, swamp, 0, vec![], Payment::default()).unwrap();
    assert_eq!(doubled.player(P0).mana_pool.total(), 2);
    let plain = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(plain.player(P0).mana_pool.total(), 1);
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CRYPT_GHAST])
        .battlefield(P1, &[SWAMP])
        .build();
    let theirs = s.find_on_battlefield(P1, &SWAMP).unwrap_or(theirs);
    let opp = activate(&s, P1, theirs, 0, vec![], Payment::default()).unwrap();
    assert_eq!(opp.player(P1).mana_pool.total(), 1);
}

/// Thrull Parasite: extort; {T}, pay 2 life: remove a counter from target
/// nonland permanent.
#[test]
fn thrull_parasite_removes_a_counter() {
    assert_eq!(extort_with(THRULL_PARASITE, true), (21, 19));
    let s = Scenario::new()
        .battlefield(P0, &[THRULL_PARASITE])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 2)
        .build();
    let parasite = s.find_on_battlefield(P0, &THRULL_PARASITE).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let i = ability_index(&s, parasite, "Remove a counter");
    assert!(
        activate(
            &s,
            P0,
            parasite,
            i,
            vec![Target::Object(forest)],
            Payment::default()
        )
        .is_err(),
        "a land isn't a legal target"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            parasite,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(
        s.object(giant)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

// ----- Spells and Auras ---------------------------------------------------------------

/// Contaminated Ground: enchanted land is a Swamp; whenever it becomes
/// tapped, its controller loses 2 life.
#[test]
fn contaminated_ground_makes_a_swamp_and_hurts_its_controller() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[FOREST])
        .attached(P0, &CONTAMINATED_GROUND, P1, &FOREST)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let chars = s.characteristics(forest).unwrap();
    assert!(chars.has_subtype("Swamp"));
    assert!(!chars.has_subtype("Forest"));
    let s = activate(&s, P1, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P1).mana_pool.total(), 1);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

/// Contaminated Ground enchants a land, and the cast puts it on it.
#[test]
fn contaminated_ground_can_be_cast_on_a_land() {
    let s = Scenario::new()
        .battlefield(P1, &[PLAINS])
        .hand(P0, &[CONTAMINATED_GROUND])
        .mana(P0, ManaType::Black, 2)
        .build();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONTAMINATED_GROUND,
        vec![Target::Object(plains)],
        Payment::from_pool(),
    ));
    assert!(s.characteristics(plains).unwrap().has_subtype("Swamp"));
}

/// Death's Approach: enchanted creature gets -X/-X, X the creature cards in
/// its controller's graveyard (the other player's graveyard doesn't count).
#[test]
fn deaths_approach_counts_its_controllers_graveyard() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P1, &[BEAR_CUB, SAVANNAH_LIONS, SHOCK])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[DEATHS_APPROACH])
        .mana(P0, ManaType::Black, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEATHS_APPROACH,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, giant), (Some(1), Some(1)));
}

/// Devour Flesh: the target player sacrifices a creature of their choice,
/// then gains life equal to its toughness.
#[test]
fn devour_flesh_sacrifices_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .hand(P0, &[DEVOUR_FLESH])
        .mana(P0, ManaType::Black, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEVOUR_FLESH,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    // The player chooses which creature.
    let s = choose(&s, P1, vec![giant]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).life, 23);
}

/// Devour Flesh with no creature does nothing (no life gained).
#[test]
fn devour_flesh_without_a_creature_gains_nothing() {
    let s = Scenario::new()
        .hand(P0, &[DEVOUR_FLESH])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEVOUR_FLESH,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 20);
}

/// Dying Wish: when enchanted creature dies, target player loses X life and
/// you gain X life, X its power.
#[test]
fn dying_wish_drains_for_the_creatures_power() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &DYING_WISH, P0, &HILL_GIANT)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment {
            pool: Some(vec![0]),
            ..Payment::default()
        },
    ));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

/// Grisly Spectacle: destroy target nonartifact creature; its controller mills
/// cards equal to its power.
#[test]
fn grisly_spectacle_destroys_and_mills() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, JUGGERNAUT])
        .unknown_library(P1, 10)
        .hand(P0, &[GRISLY_SPECTACLE])
        .mana(P0, ManaType::Black, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let jug = s.find_on_battlefield(P1, &JUGGERNAUT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GRISLY_SPECTACLE,
            vec![Target::Object(jug)],
            Payment::from_pool()
        )
        .is_err(),
        "an artifact creature isn't a legal target"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRISLY_SPECTACLE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.player(P1).library.len(), 7);
}

/// Illness in the Ranks: creature tokens get -1/-1 (nontoken creatures don't).
#[test]
fn illness_in_the_ranks_shrinks_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[ILLNESS_IN_THE_RANKS, BEAR_CUB])
        .hand(P0, &[KNIGHT_WATCH])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &KNIGHT_WATCH, vec![], Payment::from_pool()));
    let knights = token_named(&s, P0, "Knight Token");
    assert_eq!(knights.len(), 2);
    for k in knights {
        assert_eq!(pt(&s, k), (Some(1), Some(1)));
    }
    assert_eq!(pt(&s, bear), (Some(2), Some(2)));
}

/// Killing Glare: destroy target creature with power X or less (checked when
/// targeting and again on resolution).
#[test]
fn killing_glare_checks_power_against_x() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .hand(P0, &[KILLING_GLARE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &KILLING_GLARE,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "X is 0 with this cast: the giant's power is too big"
    );
    let s2 = resolve_top(&cast_x(
        &s,
        P0,
        &KILLING_GLARE,
        vec![Target::Object(bear)],
        2,
        Payment::from_pool(),
    ));
    assert!(s2.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// Killing Glare checks again as it resolves: a creature that grew past X
/// survives.
#[test]
fn killing_glare_fizzles_if_the_power_grows() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[KILLING_GLARE])
        .hand(P1, &[GIANT_GROWTH])
        .mana(P0, ManaType::Black, 4)
        .mana(P1, ManaType::Green, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_x(
        &s,
        P0,
        &KILLING_GLARE,
        vec![Target::Object(giant)],
        3,
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

// ----- Creatures ---------------------------------------------------------------------

/// Balustrade Spy: flying; when it enters, target player reveals cards from
/// the top of their library until a land, putting those cards (the land
/// too) into their graveyard.
#[test]
fn balustrade_spy_mills_until_a_land() {
    let s = Scenario::new()
        .hand(P0, &[BALUSTRADE_SPY])
        .library(P1, &[BEAR_CUB, SHOCK, FOREST, HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &BALUSTRADE_SPY, vec![], Payment::from_pool()));
    let spy = s.find_on_battlefield(P0, &BALUSTRADE_SPY).unwrap();
    assert!(s.has_keyword(spy, Keyword::Flying));
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert_eq!(s.player(P1).library.len(), 1);
}

/// With no land in the library, the whole library is revealed and milled.
#[test]
fn balustrade_spy_mills_the_whole_library_without_a_land() {
    let s = Scenario::new()
        .hand(P0, &[BALUSTRADE_SPY])
        .library(P1, &[BEAR_CUB, SHOCK])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &BALUSTRADE_SPY, vec![], Payment::from_pool()));
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert!(s.player(P1).library.is_empty());
}

/// Undercity Informer: {1}, sacrifice a creature: the same reveal.
#[test]
fn undercity_informer_sacrifices_a_creature_to_mill() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDERCITY_INFORMER, BEAR_CUB])
        .library(P1, &[SHOCK, SWAMP, HILL_GIANT])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let informer = s.find_on_battlefield(P0, &UNDERCITY_INFORMER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, informer, "reveals cards from the top");
    let s = settle(
        &activate(
            &s,
            P0,
            informer,
            i,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bear)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P1).library.len(), 1);
}

/// Corpse Blockade: defender; sacrifice another creature: deathtouch.
#[test]
fn corpse_blockade_sacrifices_another_creature_for_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[CORPSE_BLOCKADE, BEAR_CUB])
        .build();
    let blockade = s.find_on_battlefield(P0, &CORPSE_BLOCKADE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(blockade, Keyword::Defender));
    let i = ability_index(&s, blockade, "Sacrifice another creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            blockade,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bear)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.has_keyword(blockade, Keyword::Deathtouch));
    // It can't sacrifice itself.
    let alone = Scenario::new().battlefield(P0, &[CORPSE_BLOCKADE]).build();
    let blockade = alone.find_on_battlefield(P0, &CORPSE_BLOCKADE).unwrap();
    let i = ability_index(&alone, blockade, "Sacrifice another creature");
    assert!(
        activate(
            &alone,
            P0,
            blockade,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(blockade)],
                ..Payment::default()
            }
        )
        .is_err()
    );
}

/// Gateway Shade: {B}: +1/+1; tap an untapped Gate you control: +2/+2.
#[test]
fn gateway_shade_pumps_with_black_mana_or_a_gate() {
    let s = Scenario::new()
        .battlefield(P0, &[GATEWAY_SHADE, AZORIUS_GUILDGATE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let shade = s.find_on_battlefield(P0, &GATEWAY_SHADE).unwrap();
    let gate = s.find_on_battlefield(P0, &AZORIUS_GUILDGATE).unwrap();
    let black = ability_index(&s, shade, "{B}: This creature gets +1/+1");
    let tap = ability_index(&s, shade, "Tap an untapped Gate");
    let s = resolve_top(&activate(&s, P0, shade, black, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, shade), (Some(2), Some(2)));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            shade,
            tap,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![gate])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, shade), (Some(4), Some(4)));
    assert!(s.object(gate).unwrap().tapped);
}

/// Gutter Skulk: a 2/2 Zombie Rat.
#[test]
fn gutter_skulk_is_a_vanilla_zombie_rat() {
    let s = Scenario::new().battlefield(P0, &[GUTTER_SKULK]).build();
    let skulk = s.find_on_battlefield(P0, &GUTTER_SKULK).unwrap();
    assert_eq!(pt(&s, skulk), (Some(2), Some(2)));
    assert!(s.characteristics(skulk).unwrap().has_subtype("Rat"));
}

/// Horror of the Dim: {U}: gains hexproof until end of turn.
#[test]
fn horror_of_the_dim_gains_hexproof() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HORROR_OF_THE_DIM])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let horror = s.find_on_battlefield(P0, &HORROR_OF_THE_DIM).unwrap();
    let before = try_cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(horror)],
        Payment::from_pool(),
    );
    assert!(before.is_ok(), "no hexproof yet");
    let i = ability_index(&s, horror, "gains hexproof");
    // P1 passes with an empty stack so P0 may act.
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&activate(&s, P0, horror, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(horror, Keyword::Hexproof));
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(horror)],
            Payment::from_pool()
        )
        .is_err(),
        "an opponent can't target it now"
    );
}

/// Lord of the Void: whenever it deals combat damage to a player, exile the
/// top seven cards of that player's library, then put a creature card from
/// among them onto the battlefield under your control.
#[test]
fn lord_of_the_void_steals_a_creature_from_the_top_seven() {
    let s = Scenario::new()
        .battlefield(P0, &[LORD_OF_THE_VOID])
        .library(
            P1,
            &[
                FOREST,
                BEAR_CUB,
                HILL_GIANT,
                SHOCK,
                SWAMP,
                ISLAND,
                MOUNTAIN,
                SERRA_ANGEL,
                PLAINS,
            ],
        )
        .build();
    let lord = s.find_on_battlefield(P0, &LORD_OF_THE_VOID).unwrap();
    let s = hit_unblocked(&s, lord);
    let s = resolve_top(&s);
    let giant = exiled(&s, &HILL_GIANT);
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    // The other six are exiled, and the cards below the seven stay.
    assert_eq!(exiled_owned_by(&s, P1).len(), 6);
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.player(P1).life, 13);
}

/// With no creature among the seven nothing enters.
#[test]
fn lord_of_the_void_finding_no_creature_exiles_only() {
    let s = Scenario::new()
        .battlefield(P0, &[LORD_OF_THE_VOID])
        .library(
            P1,
            &[
                FOREST, SHOCK, SWAMP, ISLAND, MOUNTAIN, PLAINS, SHOCK, BEAR_CUB,
            ],
        )
        .build();
    let lord = s.find_on_battlefield(P0, &LORD_OF_THE_VOID).unwrap();
    let s = hit_unblocked(&s, lord);
    let s = settle(&s);
    assert_eq!(s.permanents_controlled_by(P0), vec![lord]);
    assert_eq!(exiled_owned_by(&s, P1).len(), 7);
    assert_eq!(s.player(P1).library.len(), 1);
}

/// Ogre Slumlord: whenever another nontoken creature dies, you may create a
/// 1/1 black Rat; Rats you control have deathtouch.
#[test]
fn ogre_slumlord_makes_rats_when_nontoken_creatures_die() {
    let s = Scenario::new()
        .battlefield(P0, &[OGRE_SLUMLORD, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // Another creature's death, mine or the opponent's, triggers it.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(theirs)],
        Payment {
            pool: Some(vec![0]),
            ..Payment::default()
        },
    );
    let s = settle(&s);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let s = option(&s, P0, 1);
    let rats = token_named(&s, P0, "Rat Token");
    assert_eq!(rats.len(), 1);
    assert!(s.has_keyword(rats[0], Keyword::Deathtouch));
    assert_eq!(pt(&s, rats[0]), (Some(1), Some(1)));
    // May decline.
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        settle(&option(&s, P0, 0))
    } else {
        s
    };
    assert_eq!(token_named(&s, P0, "Rat Token").len(), 1);
}

/// The death of a token (or of Slumlord itself) doesn't trigger it.
#[test]
fn ogre_slumlord_ignores_tokens_and_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[OGRE_SLUMLORD])
        .permanent(P0, cards::token(&cards::token_ids::RAT_1_1_BLACK).unwrap())
        .hand(P1, &[LIGHTNING_BOLT, SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Red, 2)
        .build();
    let rat = token_named(&s, P0, "Rat Token")[0];
    let slumlord = s.find_on_battlefield(P0, &OGRE_SLUMLORD).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(rat)],
        Payment {
            pool: Some(vec![0]),
            ..Payment::default()
        },
    ));
    assert!(s.stack.is_empty() && s.pending.is_none(), "a token died");
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(slumlord)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &OGRE_SLUMLORD).is_none());
    assert!(s.pending.is_none());
}

/// Sepulchral Primordial: intimidate; when it enters, you may put up to one
/// target creature card from an opponent's graveyard onto the battlefield
/// under your control.
#[test]
fn sepulchral_primordial_reanimates_from_an_opponents_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[SEPULCHRAL_PRIMORDIAL])
        .graveyard(P1, &[HILL_GIANT, SHOCK])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 7)
        .build();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let mine = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEPULCHRAL_PRIMORDIAL,
        vec![],
        Payment::from_pool(),
    ));
    let primordial = s.find_on_battlefield(P0, &SEPULCHRAL_PRIMORDIAL).unwrap();
    assert!(s.has_keyword(primordial, Keyword::Intimidate));
    for illegal in [mine, shock] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(illegal)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "only creature cards in an opponent's graveyard"
        );
    }
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Sepulchral Primordial's target is "up to one".
#[test]
fn sepulchral_primordial_may_take_nothing() {
    let s = Scenario::new()
        .hand(P0, &[SEPULCHRAL_PRIMORDIAL])
        .graveyard(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEPULCHRAL_PRIMORDIAL,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Shadow Alley Denizen: whenever another black creature you control enters,
/// target creature gains intimidate until end of turn.
#[test]
fn shadow_alley_denizen_grants_intimidate() {
    let s = Scenario::new()
        .battlefield(P0, &[SHADOW_ALLEY_DENIZEN, BEAR_CUB])
        .hand(P0, &[WALKING_CORPSE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // A green creature doesn't trigger it.
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment {
            pool: Some(vec![2, 3]),
            ..Payment::default()
        },
    ));
    assert!(s.stack.is_empty());
    let s = resolve_top(&cast(&s, P0, &WALKING_CORPSE, vec![], Payment::from_pool()));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.has_keyword(bear, Keyword::Intimidate));
}

/// Slate Street Ruffian: whenever it becomes blocked, defending player
/// discards a card.
#[test]
fn slate_street_ruffian_makes_the_defender_discard_when_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[SLATE_STREET_RUFFIAN])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[SHOCK, HILL_GIANT])
        .build();
    let ruffian = s.find_on_battlefield(P0, &SLATE_STREET_RUFFIAN).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack_with(&s, &[ruffian]);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, bear, ruffian);
    let s = settle(&s);
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        let shock = s.find_in_hand(P1, &SHOCK).unwrap();
        choose(&s, P1, vec![shock])
    } else {
        s
    };
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
}

/// No block, no discard.
#[test]
fn slate_street_ruffian_unblocked_does_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[SLATE_STREET_RUFFIAN])
        .hand(P1, &[SHOCK])
        .build();
    let ruffian = s.find_on_battlefield(P0, &SLATE_STREET_RUFFIAN).unwrap();
    let s = attack_with(&s, &[ruffian]);
    let s = to_declare_blockers(&s);
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.stack.is_empty());
}

/// Smog Elemental: flying; creatures with flying your opponents control get -1/-1.
#[test]
fn smog_elemental_shrinks_opposing_flyers() {
    let s = Scenario::new()
        .battlefield(P0, &[SMOG_ELEMENTAL, WIND_DRAKE])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .build();
    let smog = s.find_on_battlefield(P0, &SMOG_ELEMENTAL).unwrap();
    let drake = s.find_on_battlefield(P0, &WIND_DRAKE).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(smog, Keyword::Flying));
    assert_eq!(pt(&s, angel), (Some(3), Some(3)));
    assert_eq!(pt(&s, giant), (Some(3), Some(3)));
    assert_eq!(pt(&s, drake), (Some(2), Some(2)));
    assert_eq!(pt(&s, smog), (Some(3), Some(3)));
}

/// Wight of Precinct Six: +1/+1 for each creature card in your opponents'
/// graveyards.
#[test]
fn wight_of_precinct_six_counts_opposing_creature_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[WIGHT_OF_PRECINCT_SIX])
        .graveyard(P1, &[BEAR_CUB, HILL_GIANT, SHOCK])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let wight = s.find_on_battlefield(P0, &WIGHT_OF_PRECINCT_SIX).unwrap();
    assert_eq!(pt(&s, wight), (Some(3), Some(3)));
    let alone = Scenario::new()
        .battlefield(P0, &[WIGHT_OF_PRECINCT_SIX])
        .build();
    let wight = alone
        .find_on_battlefield(P0, &WIGHT_OF_PRECINCT_SIX)
        .unwrap();
    assert_eq!(pt(&alone, wight), (Some(1), Some(1)));
}

/// Plenty of blue and black mana.
fn rich(sc: Scenario) -> Scenario {
    sc.mana(P0, ManaType::Blue, 8).mana(P0, ManaType::Black, 8)
}

/// Casts `card` and resolves it up to its encode choice (or a decision of its
/// own before that).
fn cast_spell(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// Answers the encode choice (rule 702.99a): the card goes encoded on `on`.
fn encode(s: &GameState, on: ObjectId) -> GameState {
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseObjects { .. },
                ..
            })
        ),
        "the encode choice: {:?}",
        s.pending
    );
    choose(s, P0, vec![on])
}

/// `attacker` hits P1; the encoded trigger resolves and its copy is cast
/// free at `targets` and resolves (rule 702.99a).
fn copy_on_hit(s: &GameState, attacker: ObjectId, targets: Vec<Target>) -> GameState {
    let s = resolve_top(&hit_unblocked(s, attacker));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = &s.pending
    else {
        panic!("cast the copy: {:?}", s.pending);
    };
    let copy = *copy;
    resolve_top(&cast_from(&s, P0, copy, targets, free()).unwrap())
}

#[test]
fn mental_vapors_discards_and_again_from_the_copy() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[MENTAL_VAPORS])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P1, &[FOREST, FOREST, FOREST]),
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_spell(&s, &MENTAL_VAPORS, vec![Target::Player(P1)]);
    let card = s.player(P1).hand[0];
    let s = encode(&choose(&s, P1, vec![card]), bears);
    assert_eq!(s.player(P1).hand.len(), 2);
    let s = copy_on_hit(&s, bears, vec![Target::Player(P1)]);
    let card = s.player(P1).hand[0];
    let s = choose(&s, P1, vec![card]);
    assert_eq!(s.player(P1).hand.len(), 1);
}

#[test]
fn midnight_recovery_returns_a_creature_card_from_your_graveyard() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[MIDNIGHT_RECOVERY])
            .battlefield(P0, &[SERRA_ANGEL])
            .graveyard(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES, FOREST])
            .graveyard(P1, &[GRIZZLY_BEARS]),
    )
    .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_in_graveyard(P0, &LLANOWAR_ELVES).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    // Refused: a noncreature card, and a creature card in an opponent's
    // graveyard.
    assert!(
        try_cast(
            &s,
            P0,
            &MIDNIGHT_RECOVERY,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let theirs = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MIDNIGHT_RECOVERY,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = encode(
        &cast_spell(&s, &MIDNIGHT_RECOVERY, vec![Target::Object(bears)]),
        angel,
    );
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let s = copy_on_hit(&s, angel, vec![Target::Object(elves)]);
    assert!(s.find_in_hand(P0, &LLANOWAR_ELVES).is_some());
}

#[test]
fn shadow_slice_drains_three_from_an_opponent_twice() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[SHADOW_SLICE])
            .battlefield(P0, &[GRIZZLY_BEARS]),
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // Refused: yourself.
    assert!(
        try_cast(
            &s,
            P0,
            &SHADOW_SLICE,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = encode(
        &cast_spell(&s, &SHADOW_SLICE, vec![Target::Player(P1)]),
        bears,
    );
    assert_eq!(s.player(P1).life, 17);
    let s = copy_on_hit(&s, bears, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 17 - 2 - 3);
}

#[test]
fn undercity_plague_costs_a_life_a_card_and_a_permanent() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[UNDERCITY_PLAGUE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL, FOREST])
            .hand(P1, &[FOREST, FOREST]),
    )
    .mana(P0, ManaType::Black, 2)
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = cast_spell(&s, &UNDERCITY_PLAGUE, vec![Target::Player(P1)]);
    // The discard, then the sacrifice, both the target player's choices.
    let card = s.player(P1).hand[0];
    let s = choose(&s, P1, vec![card]);
    let s = choose(&s, P1, vec![forest]);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let s = encode(&s, bears);
    let s = copy_on_hit(&s, bears, vec![Target::Player(P1)]);
    // The one card is discarded and the Angel, the only permanent left, is
    // sacrificed: nothing to choose.
    assert_eq!(s.player(P1).hand.len(), 0);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}
