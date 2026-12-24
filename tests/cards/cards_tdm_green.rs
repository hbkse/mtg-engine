//! Behaviour tests for the green Tarkir: Dragonstorm (TDM) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Nature's Rhythm from hand: X = 3 finds a creature card with mana value
/// 3 or less and puts it onto the battlefield.
#[test]
fn natures_rhythm_puts_a_creature_with_mana_value_x_or_less_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[NATURES_RHYTHM])
        .library(P0, &[HILL_GIANT, CENTAUR_COURSER])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &NATURES_RHYTHM,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let courser = find_in_library(&s, P0, &CENTAUR_COURSER).unwrap();
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![courser])
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &CENTAUR_COURSER).is_some());
    assert!(
        find_in_library(&s, P0, &HILL_GIANT).is_some(),
        "mana value 4"
    );
}

/// Nature's Rhythm's harmonize cost {X}{G}{G}{G}{G}: the tapped creature's
/// power reduces its generic mana, X included once chosen (rule 118.7a):
/// X = 3 with Hill Giant (power 3) tapped costs {G}{G}{G}{G}.
#[test]
fn natures_rhythm_harmonizes_with_x_reduced_by_power() {
    let s = Scenario::new()
        .graveyard(P0, &[NATURES_RHYTHM])
        .battlefield(P0, &[HILL_GIANT])
        .library(P0, &[CENTAUR_COURSER])
        .mana(P0, ManaType::Green, 4)
        .build();
    let card = s.find_in_graveyard(P0, &NATURES_RHYTHM).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .x(3)
            .payment(Payment {
                alternative: Some(AlternativeCost::Harmonize),
                additional: vec![AdditionalCost::Harmonize(giant)],
                ..Payment::from_pool()
            })
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.player(P0).mana_pool.is_empty());
    assert!(s.object(giant).unwrap().tapped);
    let s = resolve_top(&s);
    let s = match find_in_library(&s, P0, &CENTAUR_COURSER) {
        Some(courser) if s.pending.is_some() => choose(&s, P0, vec![courser]),
        _ => s,
    };
    assert!(s.find_on_battlefield(P0, &CENTAUR_COURSER).is_some());
    assert!(s.find_in_graveyard(P0, &NATURES_RHYTHM).is_none(), "exiled");
}

// ----- Helpers ------------------------------------------------------------------

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn named_counters(s: &GameState, id: ObjectId, name: &str) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named(name.into()))
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn spirit_tokens(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == "Spirit Token" && o.card.is_token && o.controller == P0)
        .map(|o| o.id)
        .collect()
}

/// A test Dragon that costs {R}.
fn test_dragon() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-tdm-green-dragon"),
        "Test Dragon",
        "{R}",
        &["Dragon"],
        1,
        1,
    )
}

const TEST_DRAGON: &str = "test-tdm-green-dragon";

fn in_graveyard(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

/// P0 attacks with `attackers`; stops at P1's declare-blockers decision.
fn to_blockers(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = attack(s, P0, attackers, P1);
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn try_block(
    s: &GameState,
    blocker: ObjectId,
    attacker: ObjectId,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
}

// ----- Ainok Wayfarer ---------------------------------------------------------

fn ainok_entered(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[AINOK_WAYFARER])
        .library(P0, library)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &AINOK_WAYFARER, vec![], Payment::from_pool());
    settle(&s)
}

/// "Mill three cards. You may put a land card from among them into your
/// hand": taking the land leaves the Wayfarer without a counter.
#[test]
fn ainok_wayfarer_puts_a_milled_land_into_hand() {
    let s = ainok_entered(&[FOREST, GRIZZLY_BEARS, HILL_GIANT, SWAMP]);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let wayfarer = s.find_on_battlefield(P0, &AINOK_WAYFARER).unwrap();
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(plus_counters(&s, wayfarer), 0);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert!(
        find_in_library(&s, P0, &SWAMP).is_some(),
        "only three milled"
    );
}

/// Declining the land (or milling none) puts the +1/+1 counter on it.
#[test]
fn ainok_wayfarer_gets_a_counter_when_you_decline_the_land() {
    let s = ainok_entered(&[FOREST, GRIZZLY_BEARS, HILL_GIANT]);
    let s = choose(&s, P0, vec![]);
    let wayfarer = s.find_on_battlefield(P0, &AINOK_WAYFARER).unwrap();
    assert!(s.find_in_hand(P0, &FOREST).is_none());
    assert_eq!(plus_counters(&s, wayfarer), 1);
}

#[test]
fn ainok_wayfarer_gets_a_counter_when_no_land_was_milled() {
    let s = ainok_entered(&[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL, FOREST]);
    let wayfarer = s.find_on_battlefield(P0, &AINOK_WAYFARER).unwrap();
    assert_eq!(plus_counters(&s, wayfarer), 1);
    assert!(s.pending.is_none());
    assert!(
        find_in_library(&s, P0, &FOREST).is_some(),
        "the land below the three milled cards stays"
    );
}

// ----- Attuned Hunter ---------------------------------------------------------

/// "Whenever one or more cards leave your graveyard during your turn": the
/// third mode of Heritage Reclamation exiles a card from my graveyard.
#[test]
fn attuned_hunter_grows_when_a_card_leaves_your_graveyard_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ATTUNED_HUNTER])
        .hand(P0, &[HERITAGE_RECLAMATION])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let hunter = s.find_on_battlefield(P0, &ATTUNED_HUNTER).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(hunter, Keyword::Trample));
    let s = cast_mode(
        &s,
        P0,
        &HERITAGE_RECLAMATION,
        vec![obj(bears)],
        Payment::from_pool(),
        Some(2),
    );
    let s = settle(&s);
    assert_eq!(plus_counters(&s, hunter), 1);
}

/// ... but not during an opponent's turn.
#[test]
fn attuned_hunter_ignores_cards_leaving_on_an_opponents_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ATTUNED_HUNTER])
        .active_player(P1)
        .hand(P1, &[HERITAGE_RECLAMATION])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .library(P1, &[FOREST])
        .mana(P1, ManaType::Green, 2)
        .build();
    let hunter = s.find_on_battlefield(P0, &ATTUNED_HUNTER).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_mode(
        &s,
        P1,
        &HERITAGE_RECLAMATION,
        vec![obj(bears)],
        Payment::from_pool(),
        Some(2),
    );
    let s = settle(&s);
    assert!(!in_graveyard(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(plus_counters(&s, hunter), 0);
}

// ----- Bloomvine Regent // Claim Territory ----------------------------------------

/// "Whenever this creature or another Dragon you control enters, you gain 3
/// life": itself ...
#[test]
fn bloomvine_regent_gains_life_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[BLOOMVINE_REGENT_CLAIM_TERRITORY])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &BLOOMVINE_REGENT_CLAIM_TERRITORY,
        vec![],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// ... another Dragon you control, but not an opponent's.
#[test]
fn bloomvine_regent_gains_life_for_your_dragons_only() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOOMVINE_REGENT_CLAIM_TERRITORY])
        .card_in_hand(P0, test_dragon())
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &OracleId::new(TEST_DRAGON),
        vec![],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 23);

    let s = Scenario::new()
        .battlefield(P0, &[BLOOMVINE_REGENT_CLAIM_TERRITORY])
        .active_player(P1)
        .card_in_hand(P1, test_dragon())
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &OracleId::new(TEST_DRAGON),
        vec![],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20);
}

/// Claim Territory: one of up to two basic Forests onto the battlefield
/// tapped, the other into hand; the Omen card is shuffled into the library.
#[test]
fn claim_territory_fetches_two_forests() {
    let s = Scenario::new()
        .hand(P0, &[BLOOMVINE_REGENT_CLAIM_TERRITORY])
        .library(P0, &[FOREST, PLAINS, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let card = s
        .find_in_hand(P0, &BLOOMVINE_REGENT_CLAIM_TERRITORY)
        .unwrap();
    let s = cast_omen(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let forests: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Forest")
        .collect();
    assert_eq!(forests.len(), 2);
    let s = choose(&s, P0, forests.clone());
    // Which goes onto the battlefield.
    let s = choose(&s, P0, vec![forests[0]]);
    let on_bf: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Forest" && o.controller == P0)
        .collect();
    assert_eq!(on_bf.len(), 1);
    assert!(on_bf[0].tapped);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(find_in_library(&s, P0, &PLAINS).is_some());
    assert!(find_in_library(&s, P0, &BLOOMVINE_REGENT_CLAIM_TERRITORY).is_some());
}

// ----- Champion of Dusan ------------------------------------------------------

/// Renew: a +1/+1 counter and a trample counter on target creature, from
/// the graveyard, at sorcery speed.
#[test]
fn champion_of_dusan_renews_with_two_counters() {
    let s = Scenario::new()
        .graveyard(P0, &[CHAMPION_OF_DUSAN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let champion = s.find_in_graveyard(P0, &CHAMPION_OF_DUSAN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, champion, "Renew");
    let s = activate(
        &s,
        P0,
        champion,
        index,
        vec![obj(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(
        s.find_in_graveyard(P0, &CHAMPION_OF_DUSAN).is_none(),
        "exiled as a cost"
    );
    let s = settle(&s);
    assert_eq!(plus_counters(&s, bears), 1);
    assert_eq!(named_counters(&s, bears, "trample"), 1);
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert_eq!(s.power(bears), Some(3));
}

#[test]
fn champion_of_dusan_renews_only_as_a_sorcery() {
    let s = Scenario::new()
        .graveyard(P0, &[CHAMPION_OF_DUSAN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .step(Step::Upkeep)
        .build();
    let champion = s.find_in_graveyard(P0, &CHAMPION_OF_DUSAN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, champion, "Renew");
    assert!(
        activate(
            &s,
            P0,
            champion,
            index,
            vec![obj(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Craterhoof Behemoth ----------------------------------------------------

/// "Creatures you control gain trample and get +X/+X until end of turn,
/// where X is the number of creatures you control": X is 3 with the
/// Behemoth and two others; the opponent's creature is unchanged.
#[test]
fn craterhoof_behemoth_pumps_and_tramples_your_creatures() {
    let s = Scenario::new()
        .hand(P0, &[CRATERHOOF_BEHEMOTH])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 8)
        .build();
    let s = cast(&s, P0, &CRATERHOOF_BEHEMOTH, vec![], Payment::from_pool());
    let s = settle(&s);
    let hoof = s.find_on_battlefield(P0, &CRATERHOOF_BEHEMOTH).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert_eq!(s.power(hoof), Some(8));
    assert_eq!(s.power(bears), Some(5));
    assert_eq!(s.toughness(giant), Some(6));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(s.has_keyword(hoof, Keyword::Haste));
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(theirs), Some(2));
    assert!(!s.has_keyword(theirs, Keyword::Trample));
}

// ----- Dragon Sniper ----------------------------------------------------------

#[test]
fn dragon_sniper_has_reach_vigilance_and_deathtouch() {
    let s = Scenario::new().battlefield(P0, &[DRAGON_SNIPER]).build();
    let sniper = s.find_on_battlefield(P0, &DRAGON_SNIPER).unwrap();
    assert!(s.has_keyword(sniper, Keyword::Reach));
    assert!(s.has_keyword(sniper, Keyword::Vigilance));
    assert!(s.has_keyword(sniper, Keyword::Deathtouch));
}

// ----- Dragonbroods' Relic ----------------------------------------------------

fn mana_ability_index(s: &GameState, source: ObjectId) -> usize {
    s.abilities_of(source)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap()
}

/// "{T}, Tap an untapped creature you control: Add one mana of any color."
#[test]
fn dragonbroods_relic_taps_a_creature_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONBROODS_RELIC, GRIZZLY_BEARS])
        .build();
    let relic = s.find_on_battlefield(P0, &DRAGONBROODS_RELIC).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = mana_ability_index(&s, relic);
    let after = activate_for_mana(
        &s,
        P0,
        relic,
        index,
        Payment {
            additional: vec![AdditionalCost::Tap(vec![bears])],
            ..Payment::from_pool()
        },
        ManaType::Blue,
    )
    .unwrap();
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(after.object(relic).unwrap().tapped);
    assert!(after.object(bears).unwrap().tapped);
}

/// With no untapped creature the cost can't be paid.
#[test]
fn dragonbroods_relic_needs_an_untapped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONBROODS_RELIC])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .build();
    let relic = s.find_on_battlefield(P0, &DRAGONBROODS_RELIC).unwrap();
    let tapped = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = mana_ability_index(&s, relic);
    assert!(
        activate_for_mana(
            &s,
            P0,
            relic,
            index,
            Payment {
                additional: vec![AdditionalCost::Tap(vec![tapped])],
                ..Payment::from_pool()
            },
            ManaType::Blue
        )
        .is_err()
    );
}

fn relic_dragon_mana(step: Step) -> GameState {
    Scenario::new()
        .battlefield(P0, &[DRAGONBROODS_RELIC])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .step(step)
        .build()
}

/// The five-colour ability sacrifices it for a Reliquary Dragon: a 4/4 of
/// all colors with flying, lifelink and a 3-damage enters trigger.
#[test]
fn dragonbroods_relic_makes_a_reliquary_dragon() {
    let s = relic_dragon_mana(Step::PrecombatMain);
    let relic = s.find_on_battlefield(P0, &DRAGONBROODS_RELIC).unwrap();
    let index = ability_index(&s, relic, "Reliquary Dragon");
    let s = activate(&s, P0, relic, index, vec![], Payment::from_pool()).unwrap();
    assert!(s.find_on_battlefield(P0, &DRAGONBROODS_RELIC).is_none());
    let s = resolve_top(&s);
    let dragon = s
        .permanents()
        .find(|o| o.card.name == "Reliquary Dragon")
        .unwrap()
        .id;
    assert_eq!((s.power(dragon), s.toughness(dragon)), (Some(4), Some(4)));
    assert!(s.has_keyword(dragon, Keyword::Flying));
    assert!(s.has_keyword(dragon, Keyword::Lifelink));
    assert_eq!(s.characteristics(dragon).unwrap().colors.len(), 5);
    // Its enters trigger asks for a target.
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// Only as a sorcery.
#[test]
fn dragonbroods_relic_dragon_is_sorcery_speed() {
    let s = relic_dragon_mana(Step::Upkeep);
    let relic = s.find_on_battlefield(P0, &DRAGONBROODS_RELIC).unwrap();
    let index = ability_index(&s, relic, "Reliquary Dragon");
    assert!(activate(&s, P0, relic, index, vec![], Payment::from_pool()).is_err());
}

// ----- Dusyut Earthcarver -----------------------------------------------------

fn dusyut_entered() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[DUSYUT_EARTHCARVER])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = cast(&s, P0, &DUSYUT_EARTHCARVER, vec![], Payment::from_pool());
    settle(&s)
}

/// "It endures 3": three +1/+1 counters ...
#[test]
fn dusyut_earthcarver_endures_with_counters() {
    let s = dusyut_entered();
    let s = settle(&option(&s, P0, 0));
    let carver = s.find_on_battlefield(P0, &DUSYUT_EARTHCARVER).unwrap();
    assert_eq!(plus_counters(&s, carver), 3);
    assert!(spirit_tokens(&s).is_empty());
    assert!(s.has_keyword(carver, Keyword::Reach));
}

/// ... or a 3/3 white Spirit.
#[test]
fn dusyut_earthcarver_endures_with_a_spirit() {
    let s = dusyut_entered();
    let s = settle(&option(&s, P0, 1));
    let carver = s.find_on_battlefield(P0, &DUSYUT_EARTHCARVER).unwrap();
    assert_eq!(plus_counters(&s, carver), 0);
    let spirits = spirit_tokens(&s);
    assert_eq!(spirits.len(), 1);
    assert_eq!(
        (s.power(spirits[0]), s.toughness(spirits[0])),
        (Some(3), Some(3))
    );
}

// ----- Encroaching Dragonstorm ------------------------------------------------

/// Two basic lands tapped onto the battlefield; a Dragon entering returns
/// the enchantment to hand.
#[test]
fn encroaching_dragonstorm_ramps_and_returns_when_a_dragon_enters() {
    let s = Scenario::new()
        .hand(P0, &[ENCROACHING_DRAGONSTORM])
        .card_in_hand(P0, test_dragon())
        .library(P0, &[FOREST, PLAINS, ISLAND])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &ENCROACHING_DRAGONSTORM,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![forest, plains]);
    let lands: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.types.contains(&CardType::Land))
        .collect();
    assert_eq!(lands.len(), 2);
    assert!(lands.iter().all(|l| l.tapped));
    assert!(find_in_library(&s, P0, &ISLAND).is_some());

    let s = cast(
        &s,
        P0,
        &OracleId::new(TEST_DRAGON),
        vec![],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P0, &ENCROACHING_DRAGONSTORM)
            .is_none()
    );
    assert!(s.find_in_hand(P0, &ENCROACHING_DRAGONSTORM).is_some());
}

// ----- Formation Breaker ------------------------------------------------------

/// Creatures with power less than its power can't block it: a 2/1 can be
/// blocked by a 2-power creature (2 isn't less than 2).
#[test]
fn formation_breaker_can_be_blocked_by_equal_power() {
    let s = Scenario::new()
        .battlefield(P0, &[FORMATION_BREAKER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let breaker = s.find_on_battlefield(P0, &FORMATION_BREAKER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(breaker), Some(2));
    let s = to_blockers(&s, &[breaker]);
    assert!(try_block(&s, bears, breaker).is_ok());
}

/// As long as you control a creature with a counter on it, it's a 3/3, so a
/// 2-power creature can't block it and a 3-power one can.
#[test]
fn formation_breaker_with_a_counter_creature_is_three_three_and_bears_cant_block() {
    let s = Scenario::new()
        .battlefield(P0, &[FORMATION_BREAKER, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let breaker = s.find_on_battlefield(P0, &FORMATION_BREAKER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(
        (s.power(breaker), s.toughness(breaker)),
        (Some(3), Some(3)),
        "+1/+2 with a creature that has a counter"
    );
    let s = to_blockers(&s, &[breaker]);
    assert!(try_block(&s, bears, breaker).is_err(), "2 < 3");
    assert!(try_block(&s, giant, breaker).is_ok(), "3 isn't less than 3");
}

// ----- Herd Heirloom ----------------------------------------------------------

/// "{T}: Add one mana of any color. Spend this mana only to cast a creature
/// spell."
#[test]
fn herd_heirloom_mana_pays_only_for_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[HERD_HEIRLOOM])
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let heirloom = s.find_on_battlefield(P0, &HERD_HEIRLOOM).unwrap();
    let index = mana_ability_index(&s, heirloom);
    let with_mana =
        activate_for_mana(&s, P0, heirloom, index, Payment::from_pool(), ManaType::Red).unwrap();
    assert!(
        try_cast(
            &with_mana,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "not for an instant"
    );
    let with_mana = activate_for_mana(
        &s,
        P0,
        heirloom,
        index,
        Payment::from_pool(),
        ManaType::Green,
    )
    .unwrap();
    let after = cast(&with_mana, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(after.stack.len(), 1);
}

fn heirloom_ability(s: &GameState) -> (ObjectId, usize) {
    let heirloom = s.find_on_battlefield(P0, &HERD_HEIRLOOM).unwrap();
    (heirloom, ability_index(s, heirloom, "gains trample"))
}

/// "{T}: Until end of turn, target creature you control with power 4 or
/// greater gains trample and 'Whenever this creature deals combat damage to
/// a player, draw a card.'"
#[test]
fn herd_heirloom_gives_a_big_creature_trample_and_card_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[HERD_HEIRLOOM, SERRA_ANGEL])
        .library(P0, &[FOREST, FOREST])
        .unknown_library(P1, 5)
        .build();
    let (heirloom, index) = heirloom_ability(&s);
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = activate(
        &s,
        P0,
        heirloom,
        index,
        vec![obj(angel)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.has_keyword(angel, Keyword::Trample));
    let hand = s.player(P0).hand.len();
    let s = hit_unblocked(&s, angel);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!(s.player(P1).life, 16);
}

/// Power 3 or less isn't a legal target.
#[test]
fn herd_heirloom_needs_power_four_or_greater() {
    let s = Scenario::new()
        .battlefield(P0, &[HERD_HEIRLOOM, HILL_GIANT])
        .build();
    let (heirloom, index) = heirloom_ability(&s);
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(
        activate(
            &s,
            P0,
            heirloom,
            index,
            vec![obj(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Heritage Reclamation ---------------------------------------------------

fn reclamation(
    scenario: Scenario,
    mode: usize,
    targets: impl FnOnce(&GameState) -> Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let s = scenario
        .hand(P0, &[HERITAGE_RECLAMATION])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let targets = targets(&s);
    let card = s.find_in_hand(P0, &HERITAGE_RECLAMATION).unwrap();
    apply(
        &s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
    .map(|s| settle(&s))
}

#[test]
fn heritage_reclamation_destroys_an_artifact() {
    let s = reclamation(Scenario::new().battlefield(P1, &[SOL_RING]), 0, |s| {
        vec![obj(s.find_on_battlefield(P1, &SOL_RING).unwrap())]
    })
    .unwrap();
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
}

#[test]
fn heritage_reclamation_destroys_an_enchantment() {
    let s = reclamation(
        Scenario::new().battlefield(P1, &[ENCROACHING_DRAGONSTORM]),
        1,
        |s| {
            vec![obj(s
                .find_on_battlefield(P1, &ENCROACHING_DRAGONSTORM)
                .unwrap())]
        },
    )
    .unwrap();
    assert!(
        s.find_on_battlefield(P1, &ENCROACHING_DRAGONSTORM)
            .is_none()
    );
}

/// Each destroy mode refuses the other's permanent type.
#[test]
fn heritage_reclamation_destroy_modes_check_the_type() {
    let scenario = || Scenario::new().battlefield(P1, &[SOL_RING, ENCROACHING_DRAGONSTORM]);
    assert!(
        reclamation(scenario(), 0, |s| vec![obj(s
            .find_on_battlefield(P1, &ENCROACHING_DRAGONSTORM)
            .unwrap())])
        .is_err()
    );
    assert!(
        reclamation(scenario(), 1, |s| vec![obj(s
            .find_on_battlefield(P1, &SOL_RING)
            .unwrap())])
        .is_err()
    );
}

/// The third mode exiles a card from any graveyard and draws.
#[test]
fn heritage_reclamation_exiles_a_graveyard_card_and_draws() {
    let s = reclamation(Scenario::new().graveyard(P1, &[GRIZZLY_BEARS]), 2, |s| {
        vec![obj(s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap())]
    })
    .unwrap();
    assert!(!in_graveyard(&s, P1, &GRIZZLY_BEARS));
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}

/// "Up to one": with no target you still draw.
#[test]
fn heritage_reclamation_third_mode_draws_without_a_target() {
    let s = reclamation(Scenario::new(), 2, |_| vec![Target::Unchosen]).unwrap();
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Inspirited Vanguard ----------------------------------------------------

fn vanguard_entered() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[INSPIRITED_VANGUARD])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = cast(&s, P0, &INSPIRITED_VANGUARD, vec![], Payment::from_pool());
    settle(&s)
}

/// "Whenever this creature enters or attacks, it endures 2": two counters
/// ...
#[test]
fn inspirited_vanguard_endures_two_with_counters_when_it_enters() {
    let s = vanguard_entered();
    let s = settle(&option(&s, P0, 0));
    let vanguard = s.find_on_battlefield(P0, &INSPIRITED_VANGUARD).unwrap();
    assert_eq!(plus_counters(&s, vanguard), 2);
}

/// ... or a 2/2 white Spirit.
#[test]
fn inspirited_vanguard_endures_two_with_a_spirit_when_it_enters() {
    let s = vanguard_entered();
    let s = settle(&option(&s, P0, 1));
    let spirits = spirit_tokens(&s);
    assert_eq!(spirits.len(), 1);
    assert_eq!(
        (s.power(spirits[0]), s.toughness(spirits[0])),
        (Some(2), Some(2))
    );
}

#[test]
fn inspirited_vanguard_endures_again_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[INSPIRITED_VANGUARD])
        .step(Step::DeclareAttackers)
        .build();
    let vanguard = s.find_on_battlefield(P0, &INSPIRITED_VANGUARD).unwrap();
    let s = settle(&attack(&s, P0, &[vanguard], P1));
    let s = settle(&option(&s, P0, 0));
    assert_eq!(plus_counters(&s, vanguard), 2);
}

// ----- Knockout Maneuver ------------------------------------------------------

/// A +1/+1 counter on my creature, then it deals damage equal to its power
/// (with the counter) to the opponent's creature.
#[test]
fn knockout_maneuver_counts_the_new_counter_in_the_damage() {
    let s = Scenario::new()
        .hand(P0, &[KNOCKOUT_MANEUVER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &KNOCKOUT_MANEUVER,
        vec![obj(bears), obj(giant)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(plus_counters(&s, bears), 1);
    assert!(in_graveyard(&s, P1, &HILL_GIANT), "3 damage kills a 3/3");
    assert_eq!(s.object(bears).unwrap().damage, 0, "one-sided");
}

#[test]
fn knockout_maneuver_refuses_the_wrong_controllers() {
    let s = Scenario::new()
        .hand(P0, &[KNOCKOUT_MANEUVER])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let attempt = |targets| try_cast(&s, P0, &KNOCKOUT_MANEUVER, targets, Payment::from_pool());
    assert!(
        attempt(vec![obj(bears), obj(giant)]).is_err(),
        "own second target"
    );
    assert!(
        attempt(vec![obj(angel), obj(angel)]).is_err(),
        "their first target"
    );
    assert!(attempt(vec![obj(bears), obj(angel)]).is_ok());
}

// ----- Krotiq Nestguard -------------------------------------------------------

/// "{2}{G}: This creature can attack this turn as though it didn't have
/// defender."
#[test]
fn krotiq_nestguard_attacks_after_the_activation() {
    let s = Scenario::new()
        .battlefield(P0, &[KROTIQ_NESTGUARD])
        .mana(P0, ManaType::Green, 3)
        .build();
    let nestguard = s.find_on_battlefield(P0, &KROTIQ_NESTGUARD).unwrap();
    assert!(s.has_keyword(nestguard, Keyword::Defender));
    let index = ability_index(&s, nestguard, "didn't have defender");
    let s = settle(&activate(&s, P0, nestguard, index, vec![], Payment::from_pool()).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: nestguard,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_ok()
    );
}

#[test]
fn krotiq_nestguard_cant_attack_without_the_activation() {
    let s = Scenario::new()
        .battlefield(P0, &[KROTIQ_NESTGUARD])
        .step(Step::DeclareAttackers)
        .build();
    let nestguard = s.find_on_battlefield(P0, &KROTIQ_NESTGUARD).unwrap();
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: nestguard,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Lasyd Prowler ----------------------------------------------------------

fn lasyd_entered() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[LASYD_PROWLER])
        .battlefield(P0, &[FOREST, FOREST])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL, STORM_CROW])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = cast(&s, P0, &LASYD_PROWLER, vec![], Payment::from_pool());
    settle(&s)
}

/// "You may mill cards equal to the number of lands you control": two lands,
/// two cards.
#[test]
fn lasyd_prowler_mills_cards_equal_to_your_lands() {
    let s = lasyd_entered();
    let s = settle(&option(&s, P0, 1));
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn lasyd_prowler_may_decline_to_mill() {
    let s = lasyd_entered();
    let s = settle(&option(&s, P0, 0));
    assert!(s.player(P0).graveyard.is_empty());
}

/// Renew: X +1/+1 counters, X the number of land cards in my graveyard.
#[test]
fn lasyd_prowler_renews_for_the_lands_in_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[LASYD_PROWLER, FOREST, SWAMP, GRIZZLY_BEARS])
        .battlefield(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let prowler = s.find_in_graveyard(P0, &LASYD_PROWLER).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let index = ability_index(&s, prowler, "Renew");
    let s = settle(
        &activate(
            &s,
            P0,
            prowler,
            index,
            vec![obj(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, giant), 2);
}

// ----- Piercing Exhale --------------------------------------------------------

fn exhale_position() -> Scenario {
    Scenario::new()
        .hand(P0, &[PIERCING_EXHALE])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, SWAMP, ISLAND])
        .mana(P0, ManaType::Green, 2)
}

/// "Target creature you control deals damage equal to its power to target
/// creature or planeswalker": one-sided; no surveil without a beheld Dragon.
#[test]
fn piercing_exhale_deals_damage_equal_to_power() {
    let s = exhale_position().build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &PIERCING_EXHALE,
        vec![obj(giant), obj(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &GRIZZLY_BEARS));
    assert_eq!(s.object(giant).unwrap().damage, 0);
    assert!(s.pending.is_none(), "no surveil");
}

/// If a Dragon was beheld, surveil 2.
#[test]
fn piercing_exhale_surveils_when_a_dragon_was_beheld() {
    let s = exhale_position().permanent(P0, test_dragon()).build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let dragon = s.find_on_battlefield_named(P0, "Test Dragon").unwrap();
    let card = s.find_in_hand(P0, &PIERCING_EXHALE).unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![obj(giant), obj(bears)],
        Payment {
            additional: vec![AdditionalCost::OptionalCost, AdditionalCost::Behold(dragon)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.pending.is_some(), "the surveil choice");
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(in_graveyard(&s, P0, &FOREST));
    assert!(in_graveyard(&s, P1, &GRIZZLY_BEARS));
}

/// The first target must be my creature.
#[test]
fn piercing_exhale_needs_your_own_creature_as_the_source() {
    let s = exhale_position().build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &PIERCING_EXHALE,
            vec![obj(bears), obj(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Rainveil Rejuvenator ---------------------------------------------------

/// "{T}: Add an amount of {G} equal to this creature's power."
#[test]
fn rainveil_rejuvenator_taps_for_green_equal_to_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[RAINVEIL_REJUVENATOR])
        .counters(P0, &RAINVEIL_REJUVENATOR, CounterKind::PlusOnePlusOne, 1)
        .build();
    let rejuvenator = s.find_on_battlefield(P0, &RAINVEIL_REJUVENATOR).unwrap();
    let index = mana_ability_index(&s, rejuvenator);
    let s = activate_for_mana(
        &s,
        P0,
        rejuvenator,
        index,
        Payment::from_pool(),
        ManaType::Green,
    )
    .unwrap();
    assert_eq!(
        s.player(P0).mana_pool.get(ManaType::Green),
        3,
        "power 2 + 1"
    );
}

/// "When this creature enters, you may mill three cards."
#[test]
fn rainveil_rejuvenator_may_mill_three() {
    let entered = |answer: usize| {
        let s = Scenario::new()
            .hand(P0, &[RAINVEIL_REJUVENATOR])
            .library(P0, &[FOREST, SWAMP, ISLAND, PLAINS])
            .mana(P0, ManaType::Green, 4)
            .build();
        let s = cast(&s, P0, &RAINVEIL_REJUVENATOR, vec![], Payment::from_pool());
        settle(&option(&settle(&s), P0, answer))
    };
    assert_eq!(entered(1).player(P0).graveyard.len(), 3);
    assert!(entered(0).player(P0).graveyard.is_empty());
}

// ----- Rite of Renewal --------------------------------------------------------

fn rite_position() -> GameState {
    Scenario::new()
        .hand(P0, &[RITE_OF_RENEWAL])
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST, LIGHTNING_BOLT, SWAMP])
        .graveyard(P1, &[HILL_GIANT, SERRA_ANGEL, SHOCK])
        .library(P1, &[PLAINS])
        .mana(P0, ManaType::Green, 4)
        .build()
}

fn rite_targets(
    s: &GameState,
    back: &[(PlayerId, &OracleId)],
    shuffled: &[&OracleId],
) -> Vec<Target> {
    let mut targets = vec![Target::Unchosen, Target::Unchosen];
    for (i, (p, card)) in back.iter().enumerate() {
        targets[i] = obj(s.find_in_graveyard(*p, card).unwrap());
    }
    targets.push(Target::Player(P1));
    for i in 0..4 {
        targets.push(match shuffled.get(i) {
            Some(card) => obj(s.find_in_graveyard(P1, card).unwrap()),
            None => Target::Unchosen,
        });
    }
    targets
}

/// Up to two permanent cards from my graveyard return to hand; the target
/// player shuffles up to four target cards from their graveyard into their
/// library; Rite of Renewal is exiled.
#[test]
fn rite_of_renewal_returns_permanent_cards_and_shuffles_a_graveyard_in() {
    let s = rite_position();
    let targets = rite_targets(
        &s,
        &[(P0, &GRIZZLY_BEARS), (P0, &FOREST)],
        &[&HILL_GIANT, &SERRA_ANGEL, &SHOCK],
    );
    let s = cast(&s, P0, &RITE_OF_RENEWAL, targets, Payment::from_pool());
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(in_graveyard(&s, P0, &SWAMP), "untargeted cards stay");
    assert!(in_graveyard(&s, P0, &LIGHTNING_BOLT));
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P1).library.len(), 4);
    let _ = exiled(&s, &RITE_OF_RENEWAL);
    assert!(!in_graveyard(&s, P0, &RITE_OF_RENEWAL));
}

/// With fewer targets chosen, only they move: one card back, none shuffled.
#[test]
fn rite_of_renewal_works_with_fewer_targets() {
    let s = rite_position();
    let targets = rite_targets(&s, &[(P0, &SWAMP)], &[]);
    let s = cast(&s, P0, &RITE_OF_RENEWAL, targets, Payment::from_pool());
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert!(in_graveyard(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert_eq!(s.player(P1).library.len(), 1);
}

/// The shuffled cards come from the target player's graveyard: with myself
/// as the player, the returned cards are not shuffled away.
#[test]
fn rite_of_renewal_on_yourself_keeps_the_two_parts_apart() {
    let s = rite_position();
    let mut targets = rite_targets(&s, &[(P0, &GRIZZLY_BEARS)], &[]);
    targets[2] = Target::Player(P0);
    targets[3] = obj(s.find_in_graveyard(P0, &SWAMP).unwrap());
    let s = cast(&s, P0, &RITE_OF_RENEWAL, targets, Payment::from_pool());
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(find_in_library(&s, P0, &SWAMP).is_some());
    assert!(s.find_in_hand(P0, &SWAMP).is_none());
}

/// Only permanent cards return (an instant doesn't), and only from my graveyard.
#[test]
fn rite_of_renewal_refuses_nonpermanent_and_opposing_cards() {
    let s = rite_position();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let attempt = |first| {
        let mut targets = rite_targets(&s, &[], &[]);
        targets[0] = obj(first);
        try_cast(&s, P0, &RITE_OF_RENEWAL, targets, Payment::from_pool())
    };
    assert!(attempt(bolt).is_err());
    assert!(attempt(giant).is_err());
}

fn rite_shuffles(s: &GameState, player: PlayerId) -> usize {
    s.history
        .this_turn
        .iter()
        .filter(|e| matches!(e, GameEvent::Shuffled { player: p, .. } if *p == player))
        .count()
}

/// "Shuffles up to four target cards ... into their library" is one
/// shuffle of the target player's library (rule 701.24a), even with no
/// card chosen (701.24d); never the caster's.
#[test]
fn rite_of_renewal_shuffles_the_target_players_library_once() {
    let s = rite_position();
    let targets = rite_targets(&s, &[], &[&HILL_GIANT, &SERRA_ANGEL, &SHOCK]);
    let three = settle(&cast(
        &s,
        P0,
        &RITE_OF_RENEWAL,
        targets,
        Payment::from_pool(),
    ));
    assert_eq!(three.player(P1).library.len(), 4);
    assert_eq!(rite_shuffles(&three, P1), 1, "one shuffle");
    assert_eq!(rite_shuffles(&three, P0), 0);

    let targets = rite_targets(&s, &[(P0, &SWAMP)], &[]);
    let none = settle(&cast(
        &s,
        P0,
        &RITE_OF_RENEWAL,
        targets,
        Payment::from_pool(),
    ));
    assert_eq!(rite_shuffles(&none, P1), 1, "shuffled all the same");
    assert_eq!(rite_shuffles(&none, P0), 0);
}

/// Rule 115.3: "up to four target cards" is one instance of the word
/// "target", so it can't take the same card twice; the "up to two" before
/// it is another, so a card of mine may be chosen for both.
#[test]
fn rite_of_renewal_targets_each_card_once_per_instance_of_target() {
    let s = rite_position();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let mut twice = rite_targets(&s, &[], &[]);
    twice[3] = obj(giant);
    twice[4] = obj(giant);
    assert!(try_cast(&s, P0, &RITE_OF_RENEWAL, twice, Payment::from_pool()).is_err());

    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let mut both = rite_targets(&s, &[(P0, &GRIZZLY_BEARS)], &[]);
    both[2] = Target::Player(P0);
    both[3] = obj(bears);
    let s = settle(&cast(&s, P0, &RITE_OF_RENEWAL, both, Payment::from_pool()));
    assert!(
        s.find_in_hand(P0, &GRIZZLY_BEARS).is_some(),
        "returned first; the shuffle's target has left the graveyard"
    );
}

// ----- Roamer's Routine -------------------------------------------------------

/// "Search your library for a basic land card, put it onto the battlefield
/// tapped."
#[test]
fn roamers_routine_puts_a_basic_land_onto_the_battlefield_tapped() {
    let s = Scenario::new()
        .hand(P0, &[ROAMERS_ROUTINE])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROAMERS_ROUTINE,
        vec![],
        Payment::from_pool(),
    ));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert!(
        s.pending.is_some(),
        "only the basic land is a candidate for the search"
    );
    let s = choose(&s, P0, vec![forest]);
    let land = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(land).unwrap().tapped);
    assert!(find_in_library(&s, P0, &GRIZZLY_BEARS).is_some());
}

/// Harmonize {4}{G}: tapping a 3-power creature reduces it to {1}{G}; the
/// spell is exiled afterwards.
#[test]
fn roamers_routine_harmonizes_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[ROAMERS_ROUTINE])
        .battlefield(P0, &[HILL_GIANT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let card = s.find_in_graveyard(P0, &ROAMERS_ROUTINE).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Harmonize),
            additional: vec![AdditionalCost::Harmonize(giant)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert!(s.object(giant).unwrap().tapped);
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(!in_graveyard(&s, P0, &ROAMERS_ROUTINE), "exiled");
}

// ----- Sage of the Fang -------------------------------------------------------

/// "When this creature enters, put a +1/+1 counter on target creature."
#[test]
fn sage_of_the_fang_puts_a_counter_on_a_target_creature_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[SAGE_OF_THE_FANG])
        .battlefield(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SAGE_OF_THE_FANG,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![obj(giant)]);
    let s = settle(&s);
    assert_eq!(plus_counters(&s, giant), 1);
}

/// Renew: a counter, then the number of +1/+1 counters is doubled:
/// 1 + 1 = 2, doubled to 4.
#[test]
fn sage_of_the_fang_renew_doubles_the_counters() {
    let s = Scenario::new()
        .graveyard(P0, &[SAGE_OF_THE_FANG])
        .battlefield(P0, &[HILL_GIANT])
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Green, 4)
        .build();
    let sage = s.find_in_graveyard(P0, &SAGE_OF_THE_FANG).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let index = ability_index(&s, sage, "Renew");
    let s = settle(&activate(&s, P0, sage, index, vec![obj(giant)], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, giant), 4);
}

// ----- Sagu Pummeler ----------------------------------------------------------

/// Renew: two +1/+1 counters and a reach counter.
#[test]
fn sagu_pummeler_renews_with_counters_and_reach() {
    let s = Scenario::new()
        .graveyard(P0, &[SAGU_PUMMELER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let pummeler = s.find_in_graveyard(P0, &SAGU_PUMMELER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.has_keyword(bears, Keyword::Reach));
    let index = ability_index(&s, pummeler, "Renew");
    let s = settle(
        &activate(
            &s,
            P0,
            pummeler,
            index,
            vec![obj(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, bears), 2);
    assert_eq!(named_counters(&s, bears, "reach"), 1);
    assert!(s.has_keyword(bears, Keyword::Reach));
    assert_eq!(s.power(bears), Some(4));
}

// ----- Sagu Wildling // Roost Seek --------------------------------------------

#[test]
fn sagu_wildling_gains_three_life_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[SAGU_WILDLING_ROOST_SEEK])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &SAGU_WILDLING_ROOST_SEEK,
        vec![],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 23);
    let wildling = s
        .find_on_battlefield(P0, &SAGU_WILDLING_ROOST_SEEK)
        .unwrap();
    assert!(s.has_keyword(wildling, Keyword::Flying));
}

/// Roost Seek: a basic land card into hand, then the Omen card is shuffled
/// into the library.
#[test]
fn roost_seek_fetches_a_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[SAGU_WILDLING_ROOST_SEEK])
        .library(P0, &[GRIZZLY_BEARS, SWAMP])
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_hand(P0, &SAGU_WILDLING_ROOST_SEEK).unwrap();
    let s = resolve_top(&cast_omen(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert!(find_in_library(&s, P0, &SAGU_WILDLING_ROOST_SEEK).is_some());
    assert_eq!(s.player(P0).life, 20, "the creature half never entered");
}

// ----- Sarkhan's Resolve ------------------------------------------------------

#[test]
fn sarkhans_resolve_gives_plus_three_plus_three() {
    let s = Scenario::new()
        .hand(P0, &[SARKHANS_RESOLVE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_mode(
        &s,
        P0,
        &SARKHANS_RESOLVE,
        vec![obj(bears)],
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_top(&s);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
}

#[test]
fn sarkhans_resolve_destroys_a_creature_with_flying_only() {
    let s = Scenario::new()
        .hand(P0, &[SARKHANS_RESOLVE])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s.find_in_hand(P0, &SARKHANS_RESOLVE).unwrap();
    let cast_on = |target| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![obj(target)])
                .payment(Payment::from_pool())
                .mode(Some(1))
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_on(giant).is_err(), "no flying");
    let s = resolve_top(&cast_on(angel).unwrap());
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
}

// ----- Sultai Devotee ---------------------------------------------------------

/// "{1}: Add {B}, {G}, or {U}. Activate only once each turn."
#[test]
fn sultai_devotee_adds_one_of_its_colors_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SULTAI_DEVOTEE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let devotee = s.find_on_battlefield(P0, &SULTAI_DEVOTEE).unwrap();
    assert!(s.has_keyword(devotee, Keyword::Deathtouch));
    let index = mana_ability_index(&s, devotee);
    let activate_with =
        |s: &GameState, mana| activate_for_mana(s, P0, devotee, index, Payment::from_pool(), mana);
    for mana in [ManaType::Black, ManaType::Green, ManaType::Blue] {
        assert!(activate_with(&s, mana).is_ok());
    }
    assert!(activate_with(&s, ManaType::Red).is_err());
    assert!(activate_with(&s, ManaType::White).is_err());
    let after = activate_with(&s, ManaType::Black).unwrap();
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Black), 1);
    assert!(
        activate_with(&after, ManaType::Green).is_err(),
        "once each turn"
    );
}

// ----- Surrak, Elusive Hunter -------------------------------------------------

/// "Whenever a creature you control ... becomes the target of a spell or
/// ability an opponent controls, draw a card."
#[test]
fn surrak_draws_when_an_opponent_targets_your_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SURRAK_ELUSIVE_HUNTER])
        .active_player(P1)
        .hand(P1, &[SHOCK])
        .library(P0, &[FOREST])
        .mana(P1, ManaType::Red, 1)
        .build();
    let surrak = s.find_on_battlefield(P0, &SURRAK_ELUSIVE_HUNTER).unwrap();
    assert!(s.has_keyword(surrak, Keyword::Trample));
    let s = cast(&s, P1, &SHOCK, vec![obj(surrak)], Payment::from_pool());
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}

/// ... but not when you target it yourself.
#[test]
fn surrak_doesnt_draw_when_you_target_your_own_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SURRAK_ELUSIVE_HUNTER])
        .hand(P0, &[SHOCK])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let surrak = s.find_on_battlefield(P0, &SURRAK_ELUSIVE_HUNTER).unwrap();
    let s = cast(&s, P0, &SHOCK, vec![obj(surrak)], Payment::from_pool());
    let s = settle(&s);
    assert!(s.player(P0).hand.is_empty());
}

/// A creature spell you control becoming the target of an opponent's spell
/// also draws.
#[test]
fn surrak_draws_when_a_creature_spell_you_control_is_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[SURRAK_ELUSIVE_HUNTER])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .hand(P1, &[COUNTERSPELL])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![obj(spell)],
        Payment::from_pool(),
    );
    // Surrak's trigger sits above the Counterspell.
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "drew from the targeted spell");
}

/// "This spell can't be countered."
#[test]
fn surrak_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[SURRAK_ELUSIVE_HUNTER])
        .mana(P0, ManaType::Green, 3)
        .hand(P1, &[COUNTERSPELL])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &SURRAK_ELUSIVE_HUNTER, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![obj(spell)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &SURRAK_ELUSIVE_HUNTER).is_some());
    assert!(!in_graveyard(&s, P0, &SURRAK_ELUSIVE_HUNTER));
}

// ----- Synchronized Charge ----------------------------------------------------

fn charge_position() -> Scenario {
    Scenario::new()
        .hand(P0, &[SYNCHRONIZED_CHARGE])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .counters(P0, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Green, 2)
}

/// Two counters divided among two targets (one each); every creature I
/// control with a counter then gains vigilance and trample, those without
/// one don't.
#[test]
fn synchronized_charge_divides_counters_and_grants_keywords_to_countered_creatures() {
    let s = charge_position().build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SYNCHRONIZED_CHARGE,
        vec![obj(bears), obj(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&s, bears), 1);
    assert_eq!(plus_counters(&s, giant), 1);
    for creature in [bears, giant, angel] {
        assert!(s.has_keyword(creature, Keyword::Vigilance));
        assert!(s.has_keyword(creature, Keyword::Trample));
    }
}

/// Both counters on one creature; a creature with no counters gets nothing.
#[test]
fn synchronized_charge_may_put_both_counters_on_one_creature() {
    let s = Scenario::new()
        .hand(P0, &[SYNCHRONIZED_CHARGE])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SYNCHRONIZED_CHARGE,
        vec![obj(bears), obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&s, bears), 2);
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(!s.has_keyword(giant, Keyword::Trample));
    assert!(!s.has_keyword(giant, Keyword::Vigilance));
}

/// Only my creatures are legal targets.
#[test]
fn synchronized_charge_refuses_an_opponents_creature() {
    let s = charge_position().battlefield(P1, &[STORM_CROW]).build();
    let crow = s.find_on_battlefield(P1, &STORM_CROW).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SYNCHRONIZED_CHARGE,
            vec![obj(crow), obj(crow)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Harmonize {4}{G}.
#[test]
fn synchronized_charge_harmonizes_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[SYNCHRONIZED_CHARGE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let card = s.find_in_graveyard(P0, &SYNCHRONIZED_CHARGE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![obj(bears), obj(bears)],
        Payment {
            alternative: Some(AlternativeCost::Harmonize),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = settle(&s);
    assert_eq!(plus_counters(&s, bears), 2);
    assert!(!in_graveyard(&s, P0, &SYNCHRONIZED_CHARGE), "exiled");
}

// ----- Trade Route Envoy ------------------------------------------------------

/// "Draw a card if you control a creature with a counter on it."
#[test]
fn trade_route_envoy_draws_if_you_control_a_creature_with_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[TRADE_ROUTE_ENVOY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &TRADE_ROUTE_ENVOY,
        vec![],
        Payment::from_pool(),
    ));
    let envoy = s.find_on_battlefield(P0, &TRADE_ROUTE_ENVOY).unwrap();
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(plus_counters(&s, envoy), 0);
}

/// "If you don't draw a card this way, put a +1/+1 counter on this
/// creature."
#[test]
fn trade_route_envoy_gets_a_counter_otherwise() {
    let s = Scenario::new()
        .hand(P0, &[TRADE_ROUTE_ENVOY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &TRADE_ROUTE_ENVOY,
        vec![],
        Payment::from_pool(),
    ));
    let envoy = s.find_on_battlefield(P0, &TRADE_ROUTE_ENVOY).unwrap();
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(plus_counters(&s, envoy), 1);
}

/// "If you don't draw a card this way": a draw replaced by another effect
/// isn't a draw (rule 614.6), so the Envoy gets its counter.
#[test]
fn trade_route_envoy_gets_a_counter_when_the_draw_is_replaced() {
    // "If you would draw a card, you gain 1 life instead."
    let replacer = CardDefinition::enchantment(
        OracleId::new("test-tdm-draw-replacer"),
        "Test Draw Replacer",
        "{0}",
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Draw {
            who: Who::You,
            condition: None,
            already_drawn: 0,
        },
        instead: Instead::Effect(Box::new(Effect::gain_life(1))),
    }));
    let s = Scenario::new()
        .hand(P0, &[TRADE_ROUTE_ENVOY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P0, replacer)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &TRADE_ROUTE_ENVOY,
        vec![],
        Payment::from_pool(),
    ));
    let envoy = s.find_on_battlefield(P0, &TRADE_ROUTE_ENVOY).unwrap();
    assert!(s.player(P0).hand.is_empty(), "the draw was replaced");
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(plus_counters(&s, envoy), 1);
}

// ----- Traveling Botanist -----------------------------------------------------

fn botanist_attacks(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[TRAVELING_BOTANIST])
        .library(P0, library)
        .step(Step::DeclareAttackers)
        .build();
    let botanist = s.find_on_battlefield(P0, &TRAVELING_BOTANIST).unwrap();
    settle(&attack(&s, P0, &[botanist], P1))
}

/// A land on top may be revealed and put into hand.
#[test]
fn traveling_botanist_puts_a_land_on_top_into_hand() {
    let s = botanist_attacks(&[FOREST, GRIZZLY_BEARS]);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.pending.is_none(), "no graveyard option after taking it");
    assert!(s.player(P0).graveyard.is_empty());
}

/// Declining the land: it may go into the graveyard instead ...
#[test]
fn traveling_botanist_may_put_a_declined_land_into_the_graveyard() {
    let s = botanist_attacks(&[FOREST, GRIZZLY_BEARS]);
    let s = choose(&s, P0, vec![]);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(in_graveyard(&s, P0, &FOREST));
    assert!(s.find_in_hand(P0, &FOREST).is_none());
}

/// ... or stay on top.
#[test]
fn traveling_botanist_may_leave_the_card_on_top() {
    let s = botanist_attacks(&[GRIZZLY_BEARS, FOREST]);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    // A nonland card: no hand option, only the graveyard one.
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).library.first(), Some(&bears));
    assert!(s.player(P0).graveyard.is_empty());
}

/// A nonland card on top may be put into the graveyard.
#[test]
fn traveling_botanist_may_put_a_nonland_card_into_the_graveyard() {
    let s = botanist_attacks(&[GRIZZLY_BEARS, FOREST]);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(in_graveyard(&s, P0, &GRIZZLY_BEARS));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
}

// ----- Undergrowth Leopard ----------------------------------------------------

/// "{1}, Sacrifice this creature: Destroy target artifact or enchantment."
#[test]
fn undergrowth_leopard_sacrifices_to_destroy_an_artifact_or_enchantment() {
    for victim in [SOL_RING, ENCROACHING_DRAGONSTORM] {
        let s = Scenario::new()
            .battlefield(P0, &[UNDERGROWTH_LEOPARD])
            .battlefield(P1, std::slice::from_ref(&victim))
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let leopard = s.find_on_battlefield(P0, &UNDERGROWTH_LEOPARD).unwrap();
        assert!(s.has_keyword(leopard, Keyword::Vigilance));
        let target = s.find_on_battlefield(P1, &victim).unwrap();
        let index = ability_index(&s, leopard, "Destroy target");
        let s = activate(
            &s,
            P0,
            leopard,
            index,
            vec![obj(target)],
            Payment::from_pool(),
        )
        .unwrap();
        assert!(
            in_graveyard(&s, P0, &UNDERGROWTH_LEOPARD),
            "sacrificed as a cost"
        );
        let s = resolve_top(&s);
        assert!(s.find_on_battlefield(P1, &victim).is_none());
    }
}

#[test]
fn undergrowth_leopard_cant_target_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDERGROWTH_LEOPARD])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let leopard = s.find_on_battlefield(P0, &UNDERGROWTH_LEOPARD).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, leopard, "Destroy target");
    assert!(
        activate(
            &s,
            P0,
            leopard,
            index,
            vec![obj(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Warden of the Grove ----------------------------------------------------

/// "At the beginning of your end step, put a +1/+1 counter on this
/// creature."
#[test]
fn warden_of_the_grove_grows_at_your_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[WARDEN_OF_THE_GROVE])
        .step(Step::PostcombatMain)
        .build();
    let warden = s.find_on_battlefield(P0, &WARDEN_OF_THE_GROVE).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(plus_counters(&s, warden), 1);
}

fn warden_with_counters(n: u32) -> Scenario {
    Scenario::new()
        .battlefield(P0, &[WARDEN_OF_THE_GROVE])
        .counters(P0, &WARDEN_OF_THE_GROVE, CounterKind::PlusOnePlusOne, n)
}

/// "Whenever another nontoken creature you control enters, it endures X,
/// where X is the number of counters on this creature": counters on it ...
#[test]
fn warden_of_the_grove_makes_entering_creatures_endure_with_counters() {
    let s = warden_with_counters(2)
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = settle(&option(&s, P0, 0));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(plus_counters(&s, bears), 2);
}

/// ... or an X/X Spirit.
#[test]
fn warden_of_the_grove_makes_entering_creatures_endure_with_a_spirit() {
    let s = warden_with_counters(2)
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = settle(&option(&s, P0, 1));
    let spirits = spirit_tokens(&s);
    assert_eq!(spirits.len(), 1);
    assert_eq!(
        (s.power(spirits[0]), s.toughness(spirits[0])),
        (Some(2), Some(2))
    );
}

/// Not for tokens (the Spirit from Inspirited Vanguard's endure) ...
#[test]
fn warden_of_the_grove_ignores_tokens() {
    let s = warden_with_counters(1)
        .battlefield(P0, &[INSPIRITED_VANGUARD])
        .step(Step::DeclareAttackers)
        .build();
    let vanguard = s.find_on_battlefield(P0, &INSPIRITED_VANGUARD).unwrap();
    let s = settle(&attack(&s, P0, &[vanguard], P1));
    let s = settle(&option(&s, P0, 1));
    assert_eq!(spirit_tokens(&s).len(), 1);
    assert!(s.pending.is_none(), "the token didn't trigger the Warden");
    assert!(s.stack.is_empty());
}

/// ... nor for an opponent's creatures.
#[test]
fn warden_of_the_grove_ignores_opponents_creatures() {
    let s = warden_with_counters(2)
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.pending.is_none());
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(plus_counters(&s, bears), 0);
}
