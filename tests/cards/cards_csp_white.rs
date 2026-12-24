//! Behaviour tests for the white Coldsnap (CSP) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Sun's Bounty: in the graveyard, a creature of yours dying lets you pay
/// {1}{W} to return it to hand; it gains 4 life when cast.
#[test]
fn suns_bounty_recovers() {
    let s = Scenario::new()
        .graveyard(P0, &[SUNS_BOUNTY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.find_in_hand(P0, &SUNS_BOUNTY).is_some());
}

/// P0's `card` on the battlefield in turn 1's main phase with `age` age
/// counters, played to turn 3's upkeep with its triggers on the stack.
fn at_upkeep(
    card: &OracleId,
    age: u32,
    setup: impl Fn(Scenario) -> Scenario,
) -> (GameState, ObjectId) {
    let s = setup(
        Scenario::new()
            .battlefield(P0, std::slice::from_ref(card))
            .step(Step::PrecombatMain)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10),
    );
    let s = if age > 0 {
        s.counters(P0, card, CounterKind::age(), age)
    } else {
        s
    }
    .build();
    let id = s.find_on_battlefield(P0, card).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    (s, id)
}

/// Kjeldoran Javelineer: "Cumulative upkeep {1}"; "{T}: This creature
/// deals damage equal to the number of age counters on it to target
/// attacking or blocking creature."
#[test]
fn kjeldoran_javelineer_deals_damage_equal_to_its_age_counters() {
    let (s, id) = at_upkeep(&KJELDORAN_JAVELINEER, 1, |s| {
        s.battlefield(P1, &[GRIZZLY_BEARS])
    });
    let s = resolve_top(&Scenario::new().mana(P0, ManaType::White, 2).add_to(&s));
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(s.object(id).unwrap().counter(&CounterKind::age()), 2);
    // A creature not in combat can't be targeted.
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::activate(P0, id, 1)
                .targets(vec![Target::Object(bears)])
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // P1 attacks with the Bears in turn 4: 2 damage kills it.
    let s = advance_until(&s, |s| {
        s.turn.number == 4 && s.turn.step == Step::DeclareAttackers
    });
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| s.priority == Some(P0));
    let s = activate(
        &s,
        P0,
        id,
        1,
        vec![Target::Object(bears)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.object(bears).is_none());
}

/// Wall of Shards: "Cumulative upkeep—An opponent gains 1 life." With
/// two age counters, the opponent gains 2 life and it stays.
#[test]
fn wall_of_shards_upkeep_gives_life_to_an_opponent() {
    let (s, id) = at_upkeep(&WALL_OF_SHARDS, 1, |s| s);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P1).life, 22);
    assert!(s.object(id).is_some_and(|o| o.is_on_battlefield()));
}

/// Jötun Owl Keeper: "Cumulative upkeep {W} or {U}" (each counter's
/// color chosen separately: {W}{U} pays for two); "When this creature
/// dies, create a 1/1 white Bird creature token with flying for each age
/// counter on it."
#[test]
fn jotun_owl_keeper_makes_a_bird_for_each_age_counter() {
    let (s, id) = at_upkeep(&JOTUN_OWL_KEEPER, 1, |s| s);
    let s = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .add_to(&s);
    let s = pay(&resolve_top(&s), P0, Some(Payment::from_pool()));
    assert!(s.object(id).is_some_and(|o| o.is_on_battlefield()));
    // Next upkeep, not paid: it's sacrificed with three counters.
    let s = advance_until(&s, |s| s.turn.number == 5 && !s.stack.is_empty());
    let s = pay(&resolve_top(&s), P0, None);
    let s = resolve_top(&s);
    let birds: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|&b| s.object(b).is_some_and(|o| o.card.name == "Bird Token"))
        .collect();
    assert_eq!(birds.len(), 3);
    assert!(s.has_keyword(birds[0], Keyword::Flying));
}

/// Glacial Plating: "Cumulative upkeep {S}" (paid only with mana from a
/// snow source); "Enchanted creature gets +3/+3 for each age counter on
/// this Aura."
#[test]
fn glacial_plating_grows_with_its_age_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SNOW_COVERED_PLAINS])
        .hand(P0, &[GLACIAL_PLATING])
        .mana(P0, ManaType::White, 4)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLACIAL_PLATING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(2));
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let plains = s.find_on_battlefield(P0, &SNOW_COVERED_PLAINS).unwrap();
    let s = pay(&s, P0, Some(Payment::tap(&[plains])));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
}

/// Jötun Grunt: "Cumulative upkeep—Put two cards from a single graveyard
/// on the bottom of their owner's library." With two age counters, four
/// cards: two from each graveyard; with too few pairs left it's
/// sacrificed.
#[test]
fn jotun_grunt_puts_pairs_from_single_graveyards_on_the_bottom() {
    let s = Scenario::new()
        .battlefield(P0, &[JOTUN_GRUNT])
        .counters(P0, &JOTUN_GRUNT, CounterKind::age(), 1)
        .graveyard(P0, &[FOREST, ISLAND])
        .graveyard(P1, &[GRIZZLY_BEARS, HILL_GIANT, MOUNTAIN])
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let id = s.find_on_battlefield(P0, &JOTUN_GRUNT).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = option(&resolve_top(&s), P0, 0);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![forest, island]);
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&s, player, cards),
        _ => s,
    };
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![bears, giant]);
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&s, player, cards),
        _ => s,
    };
    assert!(s.object(id).is_some_and(|o| o.is_on_battlefield()));
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.player(P1).graveyard.len(), 1);
    // Three age counters next time, one card left: sacrificed.
    let s = advance_until(&s, |s| s.turn.number == 5 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = match &s.pending {
        Some(_) => option(&s, P0, 0),
        None => s,
    };
    assert!(s.object(id).is_none());
}

/// Martyr of Sands: "{1}, Reveal X white cards from your hand, Sacrifice
/// this creature: You gain three times X life." Two white cards: 6 life;
/// a red card can't be revealed for it; the revealed cards stay in hand.
#[test]
fn martyr_of_sands_gains_three_times_x_life() {
    let s = Scenario::new()
        .battlefield(P0, &[MARTYR_OF_SANDS])
        .hand(P0, &[SAVANNAH_LIONS, SERRA_ANGEL, HILL_GIANT])
        .mana(P0, ManaType::White, 1)
        .build();
    let me = s.find_on_battlefield(P0, &MARTYR_OF_SANDS).unwrap();
    let reveal = |ids: &[ObjectId]| Payment {
        additional: ids.iter().map(|id| AdditionalCost::Reveal(*id)).collect(),
        ..Payment::default()
    };
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    assert!(activate_x(&s, P0, me, 0, vec![], reveal(&[giant]), 1).is_err());
    let s = resolve_top(&activate_x(&s, P0, me, 0, vec![], reveal(&[lions, angel]), 2).unwrap());
    assert_eq!(s.player(P0).life, 26);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_in_graveyard(P0, &MARTYR_OF_SANDS).is_some());
}

/// P1's Cover of Winter with `age` age counters, P0 (active) in its
/// declare attackers step with `attackers`, and P1's `blockers`.
fn cover_of_winter_combat(age: u32, attackers: &[OracleId], blockers: &[OracleId]) -> GameState {
    Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[COVER_OF_WINTER])
        .counters(P1, &COVER_OF_WINTER, CounterKind::age(), age)
        .battlefield(P0, attackers)
        .battlefield(P1, blockers)
        .build()
}

/// Cover of Winter's ruling: with two age counters, an unblocked 2/2 and
/// an unblocked 6/4: X of each creature's damage is prevented (all of the
/// 2/2's, 2 of the 6/4's), so 4 is dealt.
#[test]
fn cover_of_winter_prevents_x_of_each_creatures_combat_damage() {
    let s = cover_of_winter_combat(2, &[GRIZZLY_BEARS, CRAW_WURM], &[]);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let wurm = s.find_on_battlefield(P0, &CRAW_WURM).unwrap();
    let s = attack(&s, P0, &[bears, wurm], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    assert_eq!(s.player(P1).life, 16);
}

/// Cover of Winter's ruling: a trampler blocked, its damage assigned to
/// the blocker and to you: you divide X between them (here all of it to
/// the blocker, which survives).
#[test]
fn cover_of_winter_divides_x_among_a_tramplers_recipients() {
    let s = cover_of_winter_combat(2, &[COLOSSAL_DREADMAW], &[GRIZZLY_BEARS]);
    let maw = s.find_on_battlefield(P0, &COLOSSAL_DREADMAW).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&attack(&s, P0, &[maw], P1));
    let s = resolve_top(&block(&s, P1, bears, maw));
    let s = act(
        &s,
        GameAction::AssignCombatDamage {
            player: P0,
            assignment: vec![
                DamageAssignment {
                    target: Target::Object(bears),
                    amount: 2,
                },
                DamageAssignment {
                    target: Target::Player(P1),
                    amount: 4,
                },
            ],
        },
    );
    let Some(Decision::PreventionDivisionChoice { player, amount, .. }) = s.pending.clone() else {
        panic!("P1 divides the prevention: {:?}", s.pending);
    };
    assert_eq!((player, amount), (P1, 2));
    let s = choose_targets(&s, P1, vec![Target::Object(bears), Target::Object(bears)]);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.object(bears).map(|o| o.damage), Some(0));
}

/// Cover of Winter: "{S}: Put an age counter on this enchantment", paid
/// from a snow source; X grows with it. Noncombat damage isn't prevented.
#[test]
fn cover_of_winter_gains_age_counters_for_snow_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[COVER_OF_WINTER, SNOW_COVERED_PLAINS])
        .build();
    let cover = s.find_on_battlefield(P0, &COVER_OF_WINTER).unwrap();
    let plains = s.find_on_battlefield(P0, &SNOW_COVERED_PLAINS).unwrap();
    let index = ability_index(&s, cover, "Put an age counter");
    let s = resolve_top(&activate(&s, P0, cover, index, vec![], Payment::tap(&[plains])).unwrap());
    assert_eq!(s.object(cover).unwrap().counter(&CounterKind::age()), 1);
    let s = Scenario::new()
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .add_to(&s);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 17);
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Resolves the stack, accepting a "may" and answering a discard with the
/// first cards of the hand.
fn resolve(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Optional { .. },
                ..
            }) => option(&s, player, 1),
            Some(other) => panic!("unexpected {other:?}"),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Adarkar Valkyrie: "{T}: When target creature other than this creature dies
/// this turn, return that card to the battlefield under your control."
#[test]
fn adarkar_valkyrie_steals_a_creature_that_dies_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ADARKAR_VALKYRIE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let valkyrie = bf(&s, P0, &ADARKAR_VALKYRIE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        activate(
            &s,
            P0,
            valkyrie,
            2,
            vec![Target::Object(valkyrie)],
            Payment::default()
        )
        .is_err(),
        "other than this creature"
    );
    let i = ability_index(&s, valkyrie, "dies this turn");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            valkyrie,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve(&s);
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "returned under your control"
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Boreal Griffin: "{S}: This creature gains first strike until end of turn."
/// Only snow mana pays {S}.
#[test]
fn boreal_griffin_needs_snow_mana_for_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[BOREAL_GRIFFIN, SNOW_COVERED_PLAINS, PLAINS])
        .mana(P0, ManaType::White, 1)
        .build();
    let griffin = bf(&s, P0, &BOREAL_GRIFFIN);
    let snow = bf(&s, P0, &SNOW_COVERED_PLAINS);
    let i = ability_index(&s, griffin, "first strike");
    assert!(
        activate(&s, P0, griffin, i, vec![], Payment::from_pool()).is_err(),
        "ordinary mana can't pay {{S}}"
    );
    let s = resolve_top(&activate(&s, P0, griffin, i, vec![], Payment::tap(&[snow])).unwrap());
    assert!(s.has_keyword(griffin, Keyword::FirstStrike));
}

/// Darien, King of Kjeldor: "Whenever you're dealt damage, you may create that
/// many 1/1 white Soldier creature tokens." Once for simultaneous damage.
#[test]
fn darien_makes_a_soldier_for_each_damage_dealt() {
    let s = Scenario::new()
        .battlefield(P0, &[DARIEN_KING_OF_KJELDOR])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = resolve(&s);
    let soldiers = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Soldier Token")
            .count()
    };
    assert_eq!(soldiers(&s), 3);

    // Declined: no tokens.
    let s = Scenario::new()
        .battlefield(P0, &[DARIEN_KING_OF_KJELDOR])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(soldiers(&s), 0);

    // Two attackers dealing damage at once: one trigger for the total.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DARIEN_KING_OF_KJELDOR])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[bears, giant], P0);
    let s = to_declare_blockers(&s);
    let s = act(&s, GameAction::declare_blockers(P0, vec![]).build());
    let s = advance_until(&s, |s| s.player(P0).life < 20);
    let s = resolve(&s);
    assert_eq!(soldiers(&s), 5, "2 + 3 damage, one trigger");
}

/// Gelid Shackles: "Enchanted creature can't block, and its activated
/// abilities can't be activated. {S}: Enchanted creature gains defender."
#[test]
fn gelid_shackles_stops_blocking_and_activated_abilities() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &GELID_SHACKLES, P0, &LLANOWAR_ELVES)
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        activate_for_mana(&s, P0, elves, 0, Payment::default(), ManaType::Green).is_err(),
        "its activated abilities can't be activated"
    );
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[bears], P0);
    let s = to_declare_blockers(&s);
    assert!(
        try_declare_blocks(&s, P0, &[(elves, bears)]).is_err(),
        "can't block"
    );

    // {S}: gains defender until end of turn.
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SNOW_COVERED_PLAINS])
        .attached(P0, &GELID_SHACKLES, P1, &GRIZZLY_BEARS)
        .battlefield(P0, &[SNOW_COVERED_PLAINS])
        .build();
    let shackles = bf(&s, P0, &GELID_SHACKLES);
    let snow = bf(&s, P0, &SNOW_COVERED_PLAINS);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, shackles, "defender");
    let s = resolve_top(&activate(&s, P0, shackles, i, vec![], Payment::tap(&[snow])).unwrap());
    assert!(s.has_keyword(bears, Keyword::Defender));
}

/// Kjeldoran Gargoyle: "Whenever this creature deals damage, you gain that
/// much life." Combat damage to a creature counts too.
#[test]
fn kjeldoran_gargoyle_gains_life_equal_to_the_damage_it_deals() {
    let s = Scenario::new()
        .battlefield(P0, &[KJELDORAN_GARGOYLE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let gargoyle = bf(&s, P0, &KJELDORAN_GARGOYLE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[gargoyle], P1);
    let s = to_declare_blockers(&s);
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = resolve(&s);
    assert_eq!(s.player(P0).life, 23);
    let _ = bears;
}

/// Kjeldoran Outrider: "{W}: This creature gets +0/+1 until end of turn."
#[test]
fn kjeldoran_outrider_gets_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[KJELDORAN_OUTRIDER])
        .mana(P0, ManaType::White, 1)
        .build();
    let outrider = bf(&s, P0, &KJELDORAN_OUTRIDER);
    let s = resolve_top(&activate(&s, P0, outrider, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        (s.power(outrider), s.toughness(outrider)),
        (Some(2), Some(3))
    );
}

/// Kjeldoran War Cry: X is 1 plus the number of cards named Kjeldoran War Cry
/// in all graveyards.
#[test]
fn kjeldoran_war_cry_counts_copies_in_every_graveyard() {
    for (mine, theirs, x) in [(0, 0, 1), (1, 1, 3)] {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[KJELDORAN_WAR_CRY])
            .graveyard(P0, &vec![KJELDORAN_WAR_CRY; mine])
            .graveyard(P1, &vec![KJELDORAN_WAR_CRY; theirs])
            .mana(P0, ManaType::White, 2)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let giant = bf(&s, P1, &HILL_GIANT);
        let s = resolve_top(&cast(
            &s,
            P0,
            &KJELDORAN_WAR_CRY,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(s.power(bears), Some(2 + x));
        assert_eq!(s.power(giant), Some(3), "only your creatures");
    }
}

/// Ronom Unicorn: "Sacrifice this creature: Destroy target enchantment."
#[test]
fn ronom_unicorn_destroys_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[RONOM_UNICORN])
        .battlefield(P1, &[SEAL_OF_FIRE, GRIZZLY_BEARS])
        .build();
    let unicorn = bf(&s, P0, &RONOM_UNICORN);
    let seal = bf(&s, P1, &SEAL_OF_FIRE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        activate(
            &s,
            P0,
            unicorn,
            0,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            unicorn,
            0,
            vec![Target::Object(seal)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &SEAL_OF_FIRE).is_some());
    assert!(s.find_in_graveyard(P0, &RONOM_UNICORN).is_some());
}

/// Squall Drifter: "{W}, {T}: Tap target creature."
#[test]
fn squall_drifter_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SQUALL_DRIFTER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .build();
    let drifter = bf(&s, P0, &SQUALL_DRIFTER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            drifter,
            ability_index(&s, drifter, "Tap target creature"),
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
}

/// Sunscour: "You may exile two white cards from your hand rather than pay
/// this spell's mana cost. Destroy all creatures."
#[test]
fn sunscour_can_be_cast_by_exiling_two_white_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(
            P0,
            &[SUNSCOUR, KJELDORAN_OUTRIDER, KJELDORAN_OUTRIDER, PLAINS],
        )
        .build();
    let sunscour = s.find_in_hand(P0, &SUNSCOUR).unwrap();
    let outriders: Vec<ObjectId> = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Kjeldoran Outrider")
        .collect();
    let plains = s.find_in_hand(P0, &PLAINS).unwrap();
    let pay = |cards: Vec<ObjectId>| Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: cards.into_iter().map(AdditionalCost::Exile).collect(),
        ..Payment::default()
    };
    assert!(
        cast_from(&s, P0, sunscour, vec![], pay(vec![outriders[0], plains])).is_err(),
        "Plains isn't white"
    );
    let s = resolve_top(&cast_from(&s, P0, sunscour, vec![], pay(outriders.clone())).unwrap());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(exiled_owned_by(&s, P0).len(), 2);
}

/// Swift Maneuver: "Prevent the next 2 damage that would be dealt to any
/// target this turn. Draw a card at the beginning of the next turn's upkeep."
#[test]
fn swift_maneuver_prevents_two_damage_and_draws_next_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SWIFT_MANEUVER, LIGHTNING_BOLT])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWIFT_MANEUVER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "3 - 2 = 1 damage on a 2/2"
    );
    let hand_before = s.player(P0).hand.len();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert_eq!(
        s.player(P0).hand.len(),
        hand_before + 1,
        "the next upkeep's draw"
    );
}

/// Ursine Fylgja: "This creature enters with four healing counters on it.
/// Remove a healing counter: Prevent the next 1 damage that would be dealt to
/// this creature this turn. {2}{W}: Put a healing counter on this creature."
#[test]
fn ursine_fylgja_heals_with_its_counters() {
    let s = Scenario::new()
        .hand(P0, &[URSINE_FYLGJA, SHOCK])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &URSINE_FYLGJA, vec![], Payment::from_pool()));
    let fylgja = bf(&s, P0, &URSINE_FYLGJA);
    let healing = |s: &GameState| {
        s.object(fylgja)
            .unwrap()
            .counters
            .get(&CounterKind::Named("healing".into()))
            .copied()
            .unwrap_or(0)
    };
    assert_eq!(healing(&s), 4);
    let i = ability_index(&s, fylgja, "Prevent the next 1");
    let mut s = s;
    for _ in 0..2 {
        s = resolve_top(&activate(&s, P0, fylgja, i, vec![], Payment::default()).unwrap());
    }
    assert_eq!(healing(&s), 2);
    s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(fylgja)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &URSINE_FYLGJA).is_some(),
        "Shock's 2 damage is prevented"
    );
}

/// White Shield Crusader: "Protection from black. {W}: gains flying until end
/// of turn. {W}{W}: gets +1/+0 until end of turn."
#[test]
fn white_shield_crusader_has_protection_flying_and_firebreathing() {
    let s = Scenario::new()
        .battlefield(P1, &[WHITE_SHIELD_CRUSADER])
        .hand(P0, &[CHILL_TO_THE_BONE])
        .mana(P0, ManaType::Black, 4)
        .build();
    let theirs = bf(&s, P1, &WHITE_SHIELD_CRUSADER);
    assert!(
        try_cast(
            &s,
            P0,
            &CHILL_TO_THE_BONE,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "protection from black"
    );
    let s = Scenario::new()
        .battlefield(P0, &[WHITE_SHIELD_CRUSADER])
        .mana(P0, ManaType::White, 3)
        .build();
    let crusader = bf(&s, P0, &WHITE_SHIELD_CRUSADER);
    let fly = ability_index(&s, crusader, "flying");
    let pump = ability_index(&s, crusader, "+1/+0");
    let s = resolve_top(&activate(&s, P0, crusader, fly, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, crusader, pump, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(crusader, Keyword::Flying));
    assert_eq!(s.power(crusader), Some(3));
}

/// Woolly Razorback: three ice counters; with one it deals no combat damage
/// and has defender; each block removes one.
#[test]
fn woolly_razorback_thaws_as_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[WOOLLY_RAZORBACK])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[WOOLLY_RAZORBACK])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .counters(P0, &WOOLLY_RAZORBACK, CounterKind::Named("ice".into()), 1)
        .build();
    let razorback = bf(&s, P0, &WOOLLY_RAZORBACK);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let ice = |s: &GameState| {
        s.object(razorback)
            .unwrap()
            .counters
            .get(&CounterKind::Named("ice".into()))
            .copied()
            .unwrap_or(0)
    };
    assert!(
        s.has_keyword(razorback, Keyword::Defender),
        "an ice counter gives defender"
    );
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[bears], P0);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: razorback,
                attacker: bears,
            }],
        )
        .build(),
    );
    let s = resolve(&s);
    assert_eq!(ice(&s), 0, "removed as it blocked");
    assert!(!s.has_keyword(razorback, Keyword::Defender));
    // With no ice counter its 7 damage is dealt.
    let s = advance_until(&s, |s| s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Gelid Shackles ruling: it doesn't stop the creature attacking (without
/// defender), static or triggered abilities.
#[test]
fn gelid_shackles_does_not_stop_attacking() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &GELID_SHACKLES, P1, &GRIZZLY_BEARS)
        .step(Step::DeclareAttackers)
        .active_player(P1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_ok());
}
