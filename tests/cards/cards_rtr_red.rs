//! Behaviour tests for the red Return to Ravnica (RTR) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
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

/// Answers a pending trigger-target prompt (when the engine asks one) and
/// resolves the stack.
fn target_trigger(s: &GameState, targets: Vec<Target>) -> GameState {
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    };
    settle(&s)
}

fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == name))
        .count()
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn cast_settled(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    targets: Vec<Target>,
) -> GameState {
    settle(&cast(s, player, card, targets, Payment::from_pool()))
}

fn use_ability(s: &GameState, card: &OracleId, text: &str, targets: Vec<Target>) -> GameState {
    let id = s.find_on_battlefield(P0, card).unwrap();
    let i = ability_index(s, id, text);
    settle(&activate(s, P0, id, i, targets, Payment::from_pool()).unwrap())
}

// ----- Spells ----------------------------------------------------------------------

/// Annihilating Fire: 3 damage to any target; a creature dealt damage this
/// way is exiled instead of dying this turn.
#[test]
fn annihilating_fire_exiles_what_it_kills() {
    let s = Scenario::new()
        .hand(P0, &[ANNIHILATING_FIRE])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_settled(&s, P0, &ANNIHILATING_FIRE, vec![Target::Object(bears)]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    let face = Scenario::new()
        .hand(P0, &[ANNIHILATING_FIRE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let face = cast_settled(&face, P0, &ANNIHILATING_FIRE, vec![Target::Player(P1)]);
    assert_eq!(face.player(P1).life, 17);
}

/// Explosive Impact: 5 damage to any target.
#[test]
fn explosive_impact_deals_five() {
    let s = Scenario::new()
        .hand(P0, &[EXPLOSIVE_IMPACT])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = cast_settled(&s, P0, &EXPLOSIVE_IMPACT, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 15);
}

/// Goblin Rally: four 1/1 Goblins.
#[test]
fn goblin_rally_makes_four_goblins() {
    let s = Scenario::new()
        .hand(P0, &[GOBLIN_RALLY])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = cast_settled(&s, P0, &GOBLIN_RALLY, vec![]);
    assert_eq!(named(&s, P0, "Goblin Token"), 4);
}

/// Survey the Wreckage: destroy a land and make a Goblin.
#[test]
fn survey_the_wreckage_destroys_a_land() {
    let s = Scenario::new()
        .hand(P0, &[SURVEY_THE_WRECKAGE])
        .battlefield(P1, &[ISLAND])
        .mana(P0, ManaType::Red, 5)
        .build();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let s = cast_settled(&s, P0, &SURVEY_THE_WRECKAGE, vec![Target::Object(island)]);
    assert!(s.find_on_battlefield(P1, &ISLAND).is_none());
    assert_eq!(named(&s, P0, "Goblin Token"), 1);
}

/// Traitorous Instinct: gain control until end of turn, untap, +2/+0 and
/// haste.
#[test]
fn traitorous_instinct_steals_a_creature_for_a_turn() {
    let s = Scenario::new()
        .hand(P0, &[TRAITOROUS_INSTINCT])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
        .mana(P0, ManaType::Red, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_settled(&s, P0, &TRAITOROUS_INSTINCT, vec![Target::Object(giant)]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(!s.object(giant).unwrap().tapped);
    assert_eq!(pt(&s, giant), (Some(5), Some(3)));
    assert!(s.has_keyword(giant, Keyword::Haste));
    let later = advance_until(&s, |s| s.turn.number >= 2);
    assert!(later.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

// ----- Creatures ----------------------------------------------------------------------

/// Ash Zealot: first strike, haste; whenever a player casts a spell from a
/// graveyard, it deals 3 damage to that player.
#[test]
fn ash_zealot_punishes_graveyard_casts() {
    let s = Scenario::new()
        .battlefield(P0, &[ASH_ZEALOT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P1, &[BULK_UP])
        .hand(P0, &[BULK_UP])
        .mana(P0, ManaType::Red, 2)
        .build();
    let zealot = s.find_on_battlefield(P0, &ASH_ZEALOT).unwrap();
    assert!(s.has_keyword(zealot, Keyword::FirstStrike) && s.has_keyword(zealot, Keyword::Haste));
    // A spell cast from a hand doesn't trigger it.
    let from_hand = cast_settled(&s, P0, &BULK_UP, vec![Target::Object(zealot)]);
    assert_eq!(from_hand.player(P0).life, 20);
    // Flashback from P1's graveyard does.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ASH_ZEALOT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P1, &[BULK_UP])
        .mana(P1, ManaType::Red, 6)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_graveyard(P1, &BULK_UP).unwrap();
    let cast_it = apply(
        &s,
        GameAction::cast(P1, card)
            .targets(vec![Target::Object(bears)])
            .payment(Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::from_pool()
            })
            .build(),
        &ApplyFlags::NONE,
    );
    let s = settle(&cast_it.unwrap_or_else(|e| panic!("{e}")));
    assert_eq!(s.player(P1).life, 17, "3 damage to the player who cast it");
    assert_eq!(s.player(P0).life, 20);
}

/// Batterhorn: you may destroy target artifact when it enters.
#[test]
fn batterhorn_may_destroy_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[BATTERHORN])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Red, 5)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = resolve_top(&cast(&s, P0, &BATTERHORN, vec![], Payment::from_pool()));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(ring)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let yes = settle(&option(&s, P0, 1));
    assert!(yes.find_on_battlefield(P1, &SOL_RING).is_none());
    let no = settle(&option(&s, P0, 0));
    assert!(no.find_on_battlefield(P1, &SOL_RING).is_some());
}

/// Lobber Crew: defender; {T}: 1 damage to each opponent; it untaps when you
/// cast a multicolored spell.
#[test]
fn lobber_crew_pings_and_untaps() {
    let s = Scenario::new()
        .hand(P0, &[KAMBAL_CONSUL_OF_ALLOCATION, GRIZZLY_BEARS])
        .battlefield(P0, &[LOBBER_CREW])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let crew = s.find_on_battlefield(P0, &LOBBER_CREW).unwrap();
    assert!(s.has_keyword(crew, Keyword::Defender));
    let s = use_ability(&s, &LOBBER_CREW, "1 damage to each opponent", vec![]);
    assert_eq!(s.player(P1).life, 19);
    assert!(s.object(crew).unwrap().tapped);
    // A mono-colored spell leaves it tapped; a multicolored one untaps it.
    let mono = cast_settled(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(mono.object(crew).unwrap().tapped);
    let multi = cast_settled(&s, P0, &KAMBAL_CONSUL_OF_ALLOCATION, vec![]);
    assert!(!multi.object(crew).unwrap().tapped);
}

/// Pyroconvergence: whenever you cast a multicolored spell, 2 damage to any
/// target.
#[test]
fn pyroconvergence_burns_for_multicolored_spells() {
    let s = Scenario::new()
        .hand(P0, &[KAMBAL_CONSUL_OF_ALLOCATION, GRIZZLY_BEARS])
        .battlefield(P0, &[PYROCONVERGENCE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let mono = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(
        mono.stack.len(),
        1,
        "a mono-colored spell doesn't trigger it"
    );
    let multi = cast(
        &s,
        P0,
        &KAMBAL_CONSUL_OF_ALLOCATION,
        vec![],
        Payment::from_pool(),
    );
    let multi = target_trigger(&multi, vec![Target::Player(P1)]);
    assert_eq!(multi.player(P1).life, 18);
}

/// Racecourse Fury: the enchanted land has "{T}: Target creature gains haste
/// until end of turn."
#[test]
fn racecourse_fury_grants_haste() {
    let s = Scenario::new()
        .hand(P0, &[RACECOURSE_FURY])
        .battlefield(P0, &[MOUNTAIN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_settled(&s, P0, &RACECOURSE_FURY, vec![Target::Object(mountain)]);
    let i = ability_index(&s, mountain, "gains haste");
    let s = settle(
        &activate(
            &s,
            P0,
            mountain,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bears, Keyword::Haste));
}

/// Pursuit of Flight: +2/+2 and {U}: flying.
#[test]
fn pursuit_of_flight_grants_flying_for_blue() {
    let s = Scenario::new()
        .hand(P0, &[PURSUIT_OF_FLIGHT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_settled(&s, P0, &PURSUIT_OF_FLIGHT, vec![Target::Object(bears)]);
    assert_eq!(pt(&s, bears), (Some(4), Some(4)));
    let s = Scenario::new().mana(P0, ManaType::Blue, 1).add_to(&s);
    let i = ability_index(&s, bears, "flying");
    let s = settle(&activate(&s, P0, bears, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Utvara Hellkite: whenever a Dragon you control attacks, a 6/6 Dragon token.
#[test]
fn utvara_hellkite_makes_dragons_when_attacking() {
    let s = Scenario::new().battlefield(P0, &[UTVARA_HELLKITE]).build();
    let kite = s.find_on_battlefield(P0, &UTVARA_HELLKITE).unwrap();
    assert!(s.has_keyword(kite, Keyword::Flying));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = settle(&attack(&s, P0, &[kite], P1));
    assert_eq!(named(&s, P0, "Dragon Token"), 1);
}

/// Viashino Racketeer: you may discard a card; if you do, draw a card.
#[test]
fn viashino_racketeer_loots() {
    let s = Scenario::new()
        .hand(P0, &[VIASHINO_RACKETEER, ISLAND])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VIASHINO_RACKETEER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.pending.is_some(), "may discard");
    let yes = option(&s, P0, 1);
    let yes = if yes.pending.is_some() {
        choose(&yes, P0, vec![yes.find_in_hand(P0, &ISLAND).unwrap()])
    } else {
        yes
    };
    let yes = settle(&yes);
    assert!(yes.find_in_graveyard(P0, &ISLAND).is_some());
    assert_eq!(yes.player(P0).hand.len(), 1, "drew a card");
    let no = settle(&option(&s, P0, 0));
    assert!(no.find_in_hand(P0, &ISLAND).is_some());
}

/// Minotaur Aggressor and Tenement Crasher: their keywords.
#[test]
fn red_vanilla_keyword_bodies() {
    let s = Scenario::new()
        .battlefield(P0, &[MINOTAUR_AGGRESSOR, TENEMENT_CRASHER])
        .build();
    let minotaur = s.find_on_battlefield(P0, &MINOTAUR_AGGRESSOR).unwrap();
    let crasher = s.find_on_battlefield(P0, &TENEMENT_CRASHER).unwrap();
    assert!(
        s.has_keyword(minotaur, Keyword::FirstStrike) && s.has_keyword(minotaur, Keyword::Haste)
    );
    assert!(s.has_keyword(crasher, Keyword::Haste));
    assert_eq!(pt(&s, minotaur), (Some(6), Some(2)));
    assert_eq!(pt(&s, crasher), (Some(5), Some(4)));
}

// ----- Unleash and Guild Feud -------------------------------------------------------

/// Casts `card` with `mana` and answers its unleash choice.
fn unleash_cast(card: &OracleId, red: u32, generic: u32, yes: bool) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .mana(P0, ManaType::Red, red)
        .mana(P0, ManaType::Colorless, generic)
        .build();
    let s = resolve_top(&cast(&s, P0, card, vec![], Payment::from_pool()));
    assert!(matches!(
        s.pending,
        Some(Decision::EnterChoice {
            kind: EnterChoiceKind::Unleash,
            ..
        })
    ));
    let s = option(&s, P0, usize::from(yes));
    let id = s.find_on_battlefield(P0, card).unwrap();
    (s, id)
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Bloodfray Giant: trample, unleash (4/3, or 5/4 that can't block).
#[test]
fn bloodfray_giant_unleashed_and_not() {
    let (s, id) = unleash_cast(&BLOODFRAY_GIANT, 2, 2, true);
    assert!(s.has_keyword(id, Keyword::Trample));
    assert_eq!(pt(&s, id), (Some(5), Some(4)));
    let (s, id) = unleash_cast(&BLOODFRAY_GIANT, 2, 2, false);
    assert_eq!(pt(&s, id), (Some(4), Some(3)));
    assert_eq!(counters(&s, id), 0);
}

/// Chaos Imps: flying; has trample only while it has a +1/+1 counter.
#[test]
fn chaos_imps_trample_with_a_counter() {
    let (s, id) = unleash_cast(&CHAOS_IMPS, 2, 4, true);
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(s.has_keyword(id, Keyword::Trample));
    assert_eq!(pt(&s, id), (Some(7), Some(6)));
    let (s, id) = unleash_cast(&CHAOS_IMPS, 2, 4, false);
    assert!(!s.has_keyword(id, Keyword::Trample));
    assert_eq!(pt(&s, id), (Some(6), Some(5)));
}

/// Gore-House Chainwalker: unleash (2/1, or 3/2).
#[test]
fn gore_house_chainwalker_unleashed_and_not() {
    let (s, id) = unleash_cast(&GORE_HOUSE_CHAINWALKER, 1, 1, true);
    assert_eq!(pt(&s, id), (Some(3), Some(2)));
    let (s, id) = unleash_cast(&GORE_HOUSE_CHAINWALKER, 1, 1, false);
    assert_eq!(pt(&s, id), (Some(2), Some(1)));
}

/// Splatter Thug: first strike, unleash (2/2, or 3/3).
#[test]
fn splatter_thug_unleashed_and_not() {
    let (s, id) = unleash_cast(&SPLATTER_THUG, 1, 2, true);
    assert!(s.has_keyword(id, Keyword::FirstStrike));
    assert_eq!(pt(&s, id), (Some(3), Some(3)));
    let (s, id) = unleash_cast(&SPLATTER_THUG, 1, 2, false);
    assert_eq!(pt(&s, id), (Some(2), Some(2)));
}

/// Guild Feud's position at P0's upkeep with the given libraries; returns
/// the state with the trigger resolved up to its first pending choice.
fn guild_feud(mine: &[OracleId], theirs: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[GUILD_FEUD])
        .library(P0, mine)
        .library(P1, theirs)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0
            && s.turn.number > 1
            && (matches!(s.pending, Some(Decision::TriggerTargets { .. })) || !s.stack.is_empty())
    });
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    resolve_top(&s)
}

/// Guild Feud: both put a creature onto the battlefield, the rest go to the
/// graveyard, and the two creatures fight.
#[test]
fn guild_feud_puts_two_creatures_and_they_fight() {
    let s = guild_feud(
        &[GRIZZLY_BEARS, FOREST, FOREST, FOREST, FOREST],
        &[FOREST, HILL_GIANT, FOREST, FOREST, FOREST, FOREST],
    );
    // The opponent chooses first.
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending);
    };
    assert_eq!(player, P1);
    let s = choose(&s, P1, candidates);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending);
    };
    assert_eq!(player, P0);
    let s = settle(&choose(&s, P0, candidates));
    assert_eq!(s.player(P1).graveyard.len(), 2, "the rest of their three");
    assert_eq!(
        s.player(P0).graveyard.len(),
        3,
        "bears fought and died, with the other two"
    );
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(s.object(giant).unwrap().damage, 2);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// The creature candidates of a pending `ChooseCards`.
fn feud_candidates(s: &GameState) -> Vec<ObjectId> {
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending);
    };
    candidates.clone()
}

/// Guild Feud: the opponent may decline; with only one creature put onto the
/// battlefield, no fight happens.
#[test]
fn guild_feud_without_two_creatures_no_fight() {
    let s = guild_feud(
        &[GRIZZLY_BEARS, FOREST, FOREST, FOREST, FOREST],
        &[FOREST, HILL_GIANT, FOREST, FOREST, FOREST, FOREST],
    );
    let s = choose(&s, P1, vec![]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let s = settle(&choose(&s, P0, feud_candidates(&s)));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.object(bears).unwrap().damage, 0);
    assert_eq!(
        s.player(P1).graveyard.len(),
        3,
        "the opponent's three, all to the graveyard"
    );
}

/// Guild Feud: no creature among the opponent's cards, none put onto the
/// battlefield, and they all go to the graveyard.
#[test]
fn guild_feud_with_no_creature_found_mills_the_three() {
    let s = guild_feud(
        &[FOREST, FOREST, FOREST, FOREST, FOREST],
        &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST],
    );
    let s = settle(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// Paid from the pool for the spell's overload cost (rule 702.96a).
fn overload_payment() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Overload),
        ..Payment::from_pool()
    }
}

fn board(card: OracleId, red: u32) -> GameState {
    Scenario::new()
        .hand(P0, &[card])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, LLANOWAR_ELVES])
        .mana(P0, ManaType::Red, red)
        .build()
}

#[test]
fn electrickery_deals_one_to_one_or_each_creature_you_dont_control() {
    let s = board(ELECTRICKERY, 2);
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let one = resolve_top(&cast(
        &s,
        P0,
        &ELECTRICKERY,
        vec![Target::Object(elves)],
        Payment::from_pool(),
    ));
    assert!(one.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    let all = resolve_top(&cast(&s, P0, &ELECTRICKERY, vec![], overload_payment()));
    assert!(all.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    let angel = all.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(all.object(angel).unwrap().damage, 1);
    let mine = all.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(all.object(mine).unwrap().damage, 0);
}

#[test]
fn mizzium_mortars_overloaded_kills_each_creature_you_dont_control() {
    let s = board(MIZZIUM_MORTARS, 6);
    let all = resolve_top(&cast(&s, P0, &MIZZIUM_MORTARS, vec![], overload_payment()));
    assert!(all.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(all.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(all.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn street_spasm_overloaded_deals_x_to_each_creature_without_flying() {
    let s = board(STREET_SPASM, 4);
    let card = s.find_in_hand(P0, &STREET_SPASM).unwrap();
    let all = act(
        &s,
        GameAction::cast(P0, card)
            .x(1)
            .payment(overload_payment())
            .build(),
    );
    assert!(
        all.player(P0).mana_pool.is_empty(),
        "{{X}}{{X}}{{R}}{{R}} with X=1"
    );
    let all = resolve_top(&all);
    assert!(all.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    let angel = all.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(all.object(angel).unwrap().damage, 0, "flying");
}

#[test]
fn vandalblast_destroys_artifacts_you_dont_control() {
    let s = Scenario::new()
        .hand(P0, &[VANDALBLAST])
        .battlefield(P0, &[ORNITHOPTER])
        .battlefield(P1, &[ORNITHOPTER, ORNITHOPTER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let all = resolve_top(&cast(&s, P0, &VANDALBLAST, vec![], overload_payment()));
    assert!(all.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert!(all.find_on_battlefield(P0, &ORNITHOPTER).is_some());
}

#[test]
fn dynacharge_pumps_each_creature_you_control() {
    let s = Scenario::new()
        .hand(P0, &[DYNACHARGE])
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let all = resolve_top(&cast(&s, P0, &DYNACHARGE, vec![], overload_payment()));
    assert_eq!(
        all.power(all.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap()),
        Some(3)
    );
    assert_eq!(
        all.power(all.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap()),
        Some(2)
    );
}

// ----- Unleash (rule 702.98) -----

/// Casts `card` from P0's hand (ample black and red mana) and answers its
/// unleash choice: `true` has it enter with a +1/+1 counter. P1 has a
/// Grizzly Bears, and both libraries are full for the turn change.
fn unleash_card(card: &OracleId, counter: bool) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 6)
        .mana(P0, ManaType::Red, 6)
        .library(P0, &[MOUNTAIN; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let s = resolve_top(&cast(&s, P0, card, vec![], Payment::from_pool()));
    assert!(
        matches!(
            s.pending,
            Some(Decision::EnterChoice {
                kind: EnterChoiceKind::Unleash,
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    let s = option(&s, P0, counter as usize);
    let me = s.permanents().find(|o| o.controller == P0).unwrap().id;
    (s, me)
}

fn unleash_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Whether `me` can block P1's attacking Grizzly Bears on P1's turn.
fn unleashed_can_block(s: &GameState, me: ObjectId) -> bool {
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    apply(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: me,
                attacker: bears,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

#[test]
fn bloodfray_giant_has_trample_and_unleashes() {
    let (s, me) = unleash_card(&BLOODFRAY_GIANT, true);
    assert!(s.has_keyword(me, Keyword::Trample));
    assert_eq!((s.power(me), s.toughness(me)), (Some(5), Some(4)));
    assert!(!unleashed_can_block(&s, me));
}

#[test]
fn chaos_imps_has_trample_only_with_a_counter() {
    let (s, me) = unleash_card(&CHAOS_IMPS, true);
    assert!(s.has_keyword(me, Keyword::Flying));
    assert!(s.has_keyword(me, Keyword::Trample));
    assert_eq!((s.power(me), s.toughness(me)), (Some(7), Some(6)));
    let (s, me) = unleash_card(&CHAOS_IMPS, false);
    assert!(s.has_keyword(me, Keyword::Flying));
    assert!(!s.has_keyword(me, Keyword::Trample));
    assert!(unleashed_can_block(&s, me));
}

#[test]
fn gore_house_chainwalker_unleashes() {
    let (s, me) = unleash_card(&GORE_HOUSE_CHAINWALKER, true);
    assert_eq!((s.power(me), s.toughness(me)), (Some(3), Some(2)));
    assert!(!unleashed_can_block(&s, me));
    let (s, me) = unleash_card(&GORE_HOUSE_CHAINWALKER, false);
    assert_eq!((s.power(me), s.toughness(me)), (Some(2), Some(1)));
}

#[test]
fn splatter_thug_has_first_strike_and_unleashes() {
    let (s, me) = unleash_card(&SPLATTER_THUG, true);
    assert!(s.has_keyword(me, Keyword::FirstStrike));
    assert_eq!(unleash_counters(&s, me), 1);
    let (s, me) = unleash_card(&SPLATTER_THUG, false);
    assert_eq!(unleash_counters(&s, me), 0);
    assert!(unleashed_can_block(&s, me));
}

/// Rules 120.3 / 615.6: a creature whose damage is all prevented (Cho-Manno)
/// isn't dealt damage this way, so it dies as usual.
#[test]
fn annihilating_fire_leaves_a_creature_it_dealt_no_damage_alone() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ANNIHILATING_FIRE, MURDER])
        .battlefield(P1, &[CHO_MANNO_REVOLUTIONARY])
        .build();
    let cho = Target::Object(bf(&s, P1, &CHO_MANNO_REVOLUTIONARY));
    let s = resolve_stack(&cast(
        &s,
        P0,
        &ANNIHILATING_FIRE,
        vec![cho],
        Payment::from_pool(),
    ));
    let s = resolve_stack(&cast(&s, P0, &MURDER, vec![cho], Payment::from_pool()));
    assert!(s.find_in_graveyard(P1, &CHO_MANNO_REVOLUTIONARY).is_some());
}
