//! Behaviour tests for the blue Bloomburrow (BLB) cards, each checked
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Into the Flood Maw: "Gift a tapped Fish. Return target creature an
/// opponent controls to its owner's hand. If the gift was promised,
/// instead return target nonland permanent an opponent controls to its
/// owner's hand."
#[test]
fn into_the_flood_maw_returns_a_creature_or_with_the_gift_a_nonland_permanent() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SOL_RING])
        .hand(P0, &[INTO_THE_FLOOD_MAW])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &INTO_THE_FLOOD_MAW,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err(),
        "an artifact needs the gift"
    );
    let n = resolve_top(&cast(
        &s,
        P0,
        &INTO_THE_FLOOD_MAW,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(n.find_in_hand(P1, &BEAR_CUB).is_some());
    let mut gift = Payment::from_pool();
    gift.additional.push(AdditionalCost::Gift(P1));
    let g = resolve_top(&cast(
        &s,
        P0,
        &INTO_THE_FLOOD_MAW,
        vec![Target::Object(ring)],
        gift,
    ));
    assert!(g.find_in_hand(P1, &SOL_RING).is_some());
    let fish = g.find_on_battlefield_named(P1, "Fish Token").unwrap();
    assert!(g.object(fish).unwrap().tapped, "the gift: a tapped Fish");
}

fn costing(name: &str, cost: &str) -> CardDefinition {
    CardDefinition::instant(OracleId::new(name), name, cost).spell(vec![], Effect::Sequence(vec![]))
}

fn flood() -> CounterKind {
    CounterKind::Named("flood".into())
}

/// Eluge, the Shoreless Sea: "Eluge's power and toughness are each equal to
/// the number of Islands you control. Whenever Eluge enters or attacks, put
/// a flood counter on target land. It's an Island in addition to its other
/// types for as long as it has a flood counter on it."
#[test]
fn eluge_floods_a_land_into_an_island() {
    let s = Scenario::new()
        .hand(P0, &[ELUGE_THE_SHORELESS_SEA])
        .battlefield(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let eluge = s.find_in_hand(P0, &ELUGE_THE_SHORELESS_SEA).unwrap();
    let s = resolve_top(&cast_from(&s, P0, eluge, vec![], Payment::from_pool()).unwrap());
    let eluge = s.find_on_battlefield(P0, &ELUGE_THE_SHORELESS_SEA).unwrap();
    assert_eq!(s.power(eluge), Some(1), "one Island");
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    assert_eq!(s.object(forest).unwrap().counter(&flood()), 1);
    assert!(s.characteristics(forest).unwrap().has_subtype("Island"));
    assert!(s.characteristics(forest).unwrap().has_subtype("Forest"));
    assert_eq!(
        (s.power(eluge), s.toughness(eluge)),
        (Some(2), Some(2)),
        "the flooded Forest is an Island"
    );
}

/// Eluge: "The first instant or sorcery spell you cast each turn costs {U}
/// (or {1}) less to cast for each land you control with a flood counter on
/// it."
#[test]
fn eluge_reduces_the_first_instant_or_sorcery_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ELUGE_THE_SHORELESS_SEA, ISLAND, FOREST, MOUNTAIN])
        .counters(P0, &ISLAND, flood(), 1)
        .counters(P0, &FOREST, flood(), 1)
        .card_in_hand(P0, costing("First", "{2}{U}"))
        .card_in_hand(P0, costing("Second", "{1}"))
        .mana(P0, ManaType::Red, 2)
        .build();
    // Two flooded lands: {U} takes the {U}, the other {U} one generic.
    let first = s.find_in_hand_named(P0, "First").unwrap();
    let s = resolve_top(&cast_from(&s, P0, first, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).mana_pool.total(), 1, "it cost {{1}}");
    let second = s.find_in_hand_named(P0, "Second").unwrap();
    let s = cast_from(&s, P0, second, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0, "the second pays {{1}}");
}

/// Dour Port-Mage: "Whenever one or more other creatures you control leave
/// the battlefield without dying, draw a card. {1}{U}, {T}: Return another
/// target creature you control to its owner's hand."
#[test]
fn dour_port_mage_draws_when_another_creature_leaves_without_dying() {
    let s = Scenario::new()
        .battlefield(P0, &[DOUR_PORT_MAGE, BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let mage = s.find_on_battlefield(P0, &DOUR_PORT_MAGE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let hand = s.player(P0).hand.len();
    let index = ability_index(&s, mage, "Return another target");
    let s = activate(
        &s,
        P0,
        mage,
        index,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.stack.len(), 1, "the bounce triggers it");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 2, "Bear Cub and a card");
}

/// Dour Port-Mage: leaving at the same time as another creature, it looks
/// back in time (rule 603.10a) and sees the other one leave.
#[test]
fn dour_port_mage_sees_creatures_leaving_with_it() {
    let bounce_all = CardDefinition::sorcery(OracleId::new("bounce-all"), "Bounce All", "{0}")
        .spell(
            vec![],
            Effect::ReturnToHand(Objects::Matching(ObjectFilter::creature())),
        );
    let s = Scenario::new()
        .battlefield(P0, &[DOUR_PORT_MAGE, BEAR_CUB])
        .card_in_hand(P0, bounce_all)
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let card = s.find_in_hand(P0, &OracleId::new("bounce-all")).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.stack.len(), 1, "one trigger, for Bear Cub");
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Dour Port-Mage: a creature that dies didn't leave without dying, and
/// the Port-Mage itself leaving isn't "other".
#[test]
fn dour_port_mage_ignores_dying_and_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[DOUR_PORT_MAGE, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Blue, 1)
        .hand(P0, &[MURDER, UNSUMMON])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let mage = s.find_on_battlefield(P0, &DOUR_PORT_MAGE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let murdered = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(murdered.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(murdered.stack.is_empty(), "dying doesn't trigger it");

    let bounced = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(mage)],
        Payment::from_pool(),
    ));
    assert!(bounced.find_in_hand(P0, &DOUR_PORT_MAGE).is_some());
    assert!(bounced.stack.is_empty(), "not for itself");
}

/// Casts `card` from P0's hand with the mana already in the pool and
/// resolves the spell (its enters trigger, if any, is then on the stack or
/// asks for targets).
fn cast_and_resolve(s: &GameState, card: &OracleId) -> GameState {
    resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()))
}

/// Whether the object has prowess (a triggered ability, 702.108a).
fn has_prowess(s: &GameState, id: ObjectId) -> bool {
    s.abilities_of(id).iter().any(|a| {
        matches!(a, Ability::Triggered(t) if t.text.as_deref().is_some_and(|t| t.starts_with("Prowess")))
    })
}

/// Whether P1's `blocker` may be declared as a blocker of `attacker`, from
/// the declare-blockers decision.
fn can_block_attacker(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    apply(
        &s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

/// Bellowing Crier: "When this creature enters, draw a card, then discard
/// a card."
#[test]
fn bellowing_crier_loots_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[BELLOWING_CRIER, GIANT_GROWTH])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast_and_resolve(&s, &BELLOWING_CRIER);
    assert!(s.find_on_battlefield(P0, &BELLOWING_CRIER).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "drew before discarding");
    let growth = s.find_in_hand(P0, &GIANT_GROWTH).unwrap();
    let s = choose(&s, P0, vec![growth]);
    assert!(s.find_in_graveyard(P0, &GIANT_GROWTH).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Thieving Otter: "Whenever this creature deals damage to an opponent,
/// draw a card." Damage to a blocking creature doesn't count.
#[test]
fn thieving_otter_draws_on_damage_to_an_opponent_only() {
    let s = Scenario::new()
        .battlefield(P0, &[THIEVING_OTTER])
        .unknown_library(P0, 5)
        .build();
    let otter = s.find_on_battlefield(P0, &THIEVING_OTTER).unwrap();
    let s = hit_unblocked(&s, otter);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).life, 18);

    let s = Scenario::new()
        .battlefield(P0, &[THIEVING_OTTER])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .step(Step::DeclareAttackers)
        .build();
    let otter = s.find_on_battlefield(P0, &THIEVING_OTTER).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[otter], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, angel, otter);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).hand.len(), 0, "no damage dealt to the player");
}

/// Charmed Sleep: "Enchant creature. When this Aura enters, tap enchanted
/// creature. Enchanted creature doesn't untap during its controller's
/// untap step."
#[test]
fn charmed_sleep_taps_and_keeps_the_creature_tapped() {
    let s = Scenario::new()
        .hand(P0, &[CHARMED_SLEEP])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &CHARMED_SLEEP,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.object(bear).unwrap().tapped, "tapped as the Aura enters");
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert!(s.object(bear).unwrap().tapped, "didn't untap");
}

/// Pearl of Wisdom: "This spell costs {1} less to cast if you control an
/// Otter. Draw two cards."
#[test]
fn pearl_of_wisdom_costs_one_less_with_an_otter() {
    let s = Scenario::new()
        .hand(P0, &[PEARL_OF_WISDOM])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    assert!(
        try_cast(&s, P0, &PEARL_OF_WISDOM, vec![], Payment::from_pool()).is_err(),
        "{{2}}{{U}} with two mana and no Otter"
    );
    let s = Scenario::new()
        .hand(P0, &[PEARL_OF_WISDOM])
        .battlefield(P0, &[THIEVING_OTTER])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PEARL_OF_WISDOM,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Shore Up: "Target creature you control gets +1/+1 and gains hexproof
/// until end of turn. Untap it."
#[test]
fn shore_up_pumps_untaps_and_grants_hexproof() {
    let s = Scenario::new()
        .hand(P0, &[SHORE_UP])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SHORE_UP,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "only a creature you control"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHORE_UP,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.toughness(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Hexproof));
    assert!(!s.object(bear).unwrap().tapped);
}

/// Calamitous Tide: "Return up to two target creatures to their owners'
/// hands. Draw two cards, then discard a card."
#[test]
fn calamitous_tide_bounces_two_creatures_then_loots() {
    let s = Scenario::new()
        .hand(P0, &[CALAMITOUS_TIDE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CALAMITOUS_TIDE,
        vec![Target::Object(bear), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).hand.len(), 3, "the Bear Cub and two drawn");
    let bear_card = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear_card]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Spellgyre: "Choose one — • Counter target spell. • Surveil 2, then draw
/// two cards."
#[test]
fn spellgyre_counters_a_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[BEAR_CUB])
        .hand(P0, &[SPELLGYRE])
        .mana(P1, ManaType::Green, 1)
        .mana(P1, ManaType::Colorless, 1)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast_mode(
        &s,
        P0,
        &SPELLGYRE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some(), "countered");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

#[test]
fn spellgyre_surveils_two_then_draws_two() {
    let s = Scenario::new()
        .hand(P0, &[SPELLGYRE])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &SPELLGYRE,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 4);
}

/// Dazzling Denial: "Counter target spell unless its controller pays {2}.
/// If you control a Bird, counter that spell unless its controller pays
/// {4} instead."
#[test]
fn dazzling_denial_asks_for_two_without_a_bird() {
    for (pays, countered) in [(true, false), (false, true)] {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[BEAR_CUB])
            .hand(P0, &[DAZZLING_DENIAL])
            .mana(P1, ManaType::Green, 1)
            .mana(P1, ManaType::Colorless, 3)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
        let spell = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let s = cast(
            &s,
            P0,
            &DAZZLING_DENIAL,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = pay(&s, P1, pays.then(Payment::from_pool));
        assert_eq!(
            s.find_in_graveyard(P1, &BEAR_CUB).is_some(),
            countered,
            "pays: {pays}"
        );
    }
}

#[test]
fn dazzling_denial_asks_for_four_with_a_bird() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[BEAR_CUB])
        .hand(P0, &[DAZZLING_DENIAL])
        .battlefield(P0, &[PLUMECREED_ESCORT])
        .mana(P1, ManaType::Green, 1)
        .mana(P1, ManaType::Colorless, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &DAZZLING_DENIAL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // Only three mana are left: {4} can't be paid, so declining is the only
    // way out and the spell is countered.
    assert!(
        apply(
            &s,
            GameAction::PayCost {
                player: P1,
                payment: Some(Payment::from_pool())
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = pay(&s, P1, None);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Splash Portal: "Exile target creature you control, then return it to
/// the battlefield under its owner's control. If that creature is a Bird,
/// Frog, Otter, or Rat, draw a card."
#[test]
fn splash_portal_draws_only_for_birds_frogs_otters_and_rats() {
    for (creature, draws) in [
        (BEAR_CUB, false),
        (SEEDPOD_SQUIRE, true),
        (THIEVING_OTTER, true),
        (NIGHTWHORL_HERMIT, true),
    ] {
        let s = Scenario::new()
            .hand(P0, &[SPLASH_PORTAL])
            .battlefield(P0, std::slice::from_ref(&creature))
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Blue, 1)
            .build();
        let c = s.find_on_battlefield(P0, &creature).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SPLASH_PORTAL,
            vec![Target::Object(c)],
            Payment::from_pool(),
        ));
        let back = s.find_on_battlefield(P0, &creature).unwrap();
        assert_ne!(back, c, "a new object");
        assert_eq!(s.player(P0).hand.len(), usize::from(draws));
    }
}

/// Plumecreed Escort: "Flash. Flying. When this creature enters, target
/// creature you control gains hexproof until end of turn."
#[test]
fn plumecreed_escort_grants_hexproof_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[PLUMECREED_ESCORT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_and_resolve(&s, &PLUMECREED_ESCORT);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(theirs)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(s.has_keyword(bear, Keyword::Hexproof));
}

/// Waterspout Warden: "Whenever this creature attacks, if another creature
/// entered the battlefield under your control this turn, this creature
/// gains flying until end of turn."
#[test]
fn waterspout_warden_flies_after_another_creature_entered() {
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB])
        .battlefield(P0, &[WATERSPOUT_WARDEN])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let warden = s.find_on_battlefield(P0, &WATERSPOUT_WARDEN).unwrap();
    let s = cast_and_resolve(&s, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[warden], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.has_keyword(warden, Keyword::Flying));

    // Nothing entered: no trigger.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WATERSPOUT_WARDEN, BEAR_CUB])
        .build();
    let warden = s.find_on_battlefield(P0, &WATERSPOUT_WARDEN).unwrap();
    let s = attack(&s, P0, &[warden], P1);
    assert!(s.stack.is_empty());
    assert!(!s.has_keyword(warden, Keyword::Flying));
}

/// Waterspout Warden: another creature "entered the battlefield under your
/// control" by who controlled it as it entered (rule 110.2): one given away
/// afterwards still counts.
#[test]
fn waterspout_warden_counts_a_creature_that_entered_under_your_control() {
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB, HARMLESS_OFFERING])
        .battlefield(P0, &[WATERSPOUT_WARDEN])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 3)
        .build();
    let warden = s.find_on_battlefield(P0, &WATERSPOUT_WARDEN).unwrap();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = give_away(&s, P0, bear);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[warden], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.has_keyword(warden, Keyword::Flying));
}

/// Dire Downdraft: "This spell costs {1} less to cast if it targets an
/// attacking or tapped creature. Target creature's owner puts it on their
/// choice of the top or bottom of their library."
#[test]
fn dire_downdraft_costs_less_against_a_tapped_creature() {
    let s = Scenario::new()
        .hand(P0, &[DIRE_DOWNDRAFT])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DIRE_DOWNDRAFT,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "an untapped, non-attacking creature costs {{3}}{{U}}"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIRE_DOWNDRAFT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::TopOrBottom { .. },
            ..
        })
    ));
    let s = option(&s, P1, 1);
    let bottom = *s.player(P1).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.oracle_id, Some(BEAR_CUB));
}

#[test]
fn dire_downdraft_costs_less_against_an_attacking_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .hand(P0, &[DIRE_DOWNDRAFT])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P1, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| {
        s.priority == Some(P0) && s.turn.step == Step::DeclareAttackers && s.pending.is_none()
    });
    let s = cast(
        &s,
        P0,
        &DIRE_DOWNDRAFT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

/// Seven cards in P0's graveyard: threshold (an ability word, 207.2c).
const SEVEN: [OracleId; 7] = [ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND];

/// The first `Otter` or other named token P0 controls.
fn token_named(s: &GameState, name: &str) -> Option<ObjectId> {
    s.permanents()
        .find(|o| o.controller == P0 && o.card.name == name)
        .map(|o| o.id)
}

/// Azure Beastbinder: "Vigilance. This creature can't be blocked by
/// creatures with power 2 or greater. Whenever this creature attacks, up
/// to one target artifact, creature, or planeswalker an opponent controls
/// loses all abilities until your next turn. If it's a creature, it also
/// has base power and toughness 2/2 until your next turn."
#[test]
fn azure_beastbinder_shrinks_a_creature_and_strips_an_artifact() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AZURE_BEASTBINDER])
        .battlefield(P1, &[SERRA_ANGEL, WISHING_WELL, BEAR_CUB])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let binder = s.find_on_battlefield(P0, &AZURE_BEASTBINDER).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let well = s.find_on_battlefield(P1, &WISHING_WELL).unwrap();
    let s = attack(&s, P0, &[binder], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // A creature of your own isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(binder)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let creature = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(creature.power(angel), Some(2));
    assert_eq!(creature.toughness(angel), Some(2));
    assert!(!creature.has_keyword(angel, Keyword::Flying));
    assert!(!creature.has_keyword(angel, Keyword::Vigilance));
    // An artifact that isn't a creature just loses its abilities.
    let artifact = resolve_top(&choose_targets(&s, P0, vec![Target::Object(well)]));
    assert!(artifact.abilities_of(well).is_empty());
    assert_eq!(artifact.power(angel), Some(4));
    // "Up to one": no target at all.
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(none.power(angel), Some(4));
    // It lasts until your next turn.
    let later = advance_until(&creature, |s| {
        s.turn.active_player == P0 && s.turn.number >= 3 && s.turn.step == Step::Upkeep
    });
    assert_eq!(later.power(angel), Some(4));
}

#[test]
fn azure_beastbinder_cant_be_blocked_by_power_two_or_greater() {
    for (blocker, can_block) in [(BEAR_CUB, false), (POND_PROPHET, true)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[AZURE_BEASTBINDER])
            .battlefield(P1, std::slice::from_ref(&blocker))
            .build();
        let binder = s.find_on_battlefield(P0, &AZURE_BEASTBINDER).unwrap();
        let s = attack(&s, P0, &[binder], P1);
        let s = choose_targets(&s, P0, vec![]);
        let s = resolve_top(&s);
        let blocker = s.find_on_battlefield(P1, &blocker).unwrap();
        assert_eq!(can_block_attacker(&s, blocker, binder), can_block);
    }
}

/// Eddymurk Crab: "Flash. This spell costs {1} less to cast for each
/// instant and sorcery card in your graveyard. This creature enters tapped
/// if it's not your turn. When this creature enters, tap up to two target
/// creatures."
#[test]
fn eddymurk_crab_costs_less_and_taps_two_creatures() {
    let build = |instants: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[EDDYMURK_CRAB])
            .graveyard(P0, instants)
            .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    assert!(
        try_cast(
            &build(&[GIANT_GROWTH]),
            P0,
            &EDDYMURK_CRAB,
            vec![],
            Payment::from_pool()
        )
        .is_err(),
        "one card in the graveyard isn't enough for five mana"
    );
    let s = build(&[GIANT_GROWTH, GIANT_GROWTH]);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_and_resolve(&s, &EDDYMURK_CRAB);
    let crab = s.find_on_battlefield(P0, &EDDYMURK_CRAB).unwrap();
    assert!(!s.object(crab).unwrap().tapped, "it's your turn");
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bear), Target::Object(angel)],
    ));
    assert!(s.object(bear).unwrap().tapped);
    assert!(s.object(angel).unwrap().tapped);
}

#[test]
fn eddymurk_crab_enters_tapped_on_an_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[EDDYMURK_CRAB])
        .hand(P1, &[BEAR_CUB])
        .graveyard(P0, &[GIANT_GROWTH, GIANT_GROWTH])
        .mana(P1, ManaType::Green, 1)
        .mana(P1, ManaType::Colorless, 1)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &EDDYMURK_CRAB, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let crab = s.find_on_battlefield(P0, &EDDYMURK_CRAB).unwrap();
    assert!(s.object(crab).unwrap().tapped);
}

/// Daring Waverider: "When this creature enters, you may cast target
/// instant or sorcery card with mana value 4 or less from your graveyard
/// without paying its mana cost. If that spell would be put into your
/// graveyard, exile it instead."
#[test]
fn daring_waverider_casts_a_cheap_spell_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[DARING_WAVERIDER])
        .graveyard(P0, &[SHORE_UP, CALAMITOUS_TIDE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let shore_up = s.find_in_graveyard(P0, &SHORE_UP).unwrap();
    let tide = s.find_in_graveyard(P0, &CALAMITOUS_TIDE).unwrap();
    let s = cast_and_resolve(&s, &DARING_WAVERIDER);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(tide)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 6"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(shore_up)]);
    let s = resolve_top(&s);
    let s = cast_from(&s, P0, shore_up, vec![Target::Object(bear)], free()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(3));
    assert!(s.find_in_graveyard(P0, &SHORE_UP).is_none());
    exiled(&s, &SHORE_UP);
}

/// Mindwhisker: "At the beginning of your upkeep, surveil 1. Threshold —
/// As long as there are seven or more cards in your graveyard, creatures
/// your opponents control get -1/-0."
#[test]
fn mindwhisker_shrinks_opposing_creatures_with_threshold() {
    for (graveyard, bear_power) in [(&SEVEN[..6], 2), (&SEVEN[..], 1)] {
        let s = Scenario::new()
            .battlefield(P0, &[MINDWHISKER, BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB])
            .graveyard(P0, graveyard)
            .build();
        let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        assert_eq!(s.power(theirs), Some(bear_power));
        assert_eq!(s.power(mine), Some(2));
    }
}

#[test]
fn mindwhisker_surveils_in_your_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[MINDWHISKER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
}

/// Nightwhorl Hermit: "Vigilance. Threshold — As long as there are seven or
/// more cards in your graveyard, this creature gets +1/+0 and can't be
/// blocked."
#[test]
fn nightwhorl_hermit_gets_stronger_and_unblockable_with_threshold() {
    for (graveyard, power, blockable) in [(&SEVEN[..6], 1, true), (&SEVEN[..], 2, false)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[NIGHTWHORL_HERMIT])
            .battlefield(P1, &[POND_PROPHET])
            .graveyard(P0, graveyard)
            .build();
        let hermit = s.find_on_battlefield(P0, &NIGHTWHORL_HERMIT).unwrap();
        assert_eq!(s.power(hermit), Some(power));
        let s = attack(&s, P0, &[hermit], P1);
        let prophet = s.find_on_battlefield(P1, &POND_PROPHET).unwrap();
        assert_eq!(can_block_attacker(&s, prophet, hermit), blockable);
        assert!(!s.object(hermit).unwrap().tapped, "vigilance");
    }
}

/// Shoreline Looter: "This creature can't be blocked. Threshold — Whenever
/// this creature deals combat damage to a player, draw a card. Then
/// discard a card unless there are seven or more cards in your graveyard."
#[test]
fn shoreline_looter_discards_only_below_threshold() {
    for (graveyard, hand) in [(&SEVEN[..5], 0), (&SEVEN[..], 1)] {
        let s = Scenario::new()
            .battlefield(P0, &[SHORELINE_LOOTER])
            .battlefield(P1, &[BEAR_CUB])
            .graveyard(P0, graveyard)
            .unknown_library(P0, 5)
            .build();
        let looter = s.find_on_battlefield(P0, &SHORELINE_LOOTER).unwrap();
        let s = hit_unblocked(&s, looter);
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).hand.len(), hand);
    }
}

/// Thought Shucker: "Threshold — {1}{U}: Put a +1/+1 counter on this
/// creature and draw a card. Activate only if there are seven or more cards
/// in your graveyard and only once."
#[test]
fn thought_shucker_activates_once_with_threshold() {
    let s = Scenario::new()
        .battlefield(P0, &[THOUGHT_SHUCKER])
        .graveyard(P0, &SEVEN[..6])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let shucker = s.find_on_battlefield(P0, &THOUGHT_SHUCKER).unwrap();
    let index = ability_index(&s, shucker, "Put a +1/+1");
    assert!(activate(&s, P0, shucker, index, vec![], Payment::from_pool()).is_err());

    let s = Scenario::new()
        .battlefield(P0, &[THOUGHT_SHUCKER])
        .graveyard(P0, &SEVEN)
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let shucker = s.find_on_battlefield(P0, &THOUGHT_SHUCKER).unwrap();
    let s = resolve_top(&activate(&s, P0, shucker, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(shucker), Some(2));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(
        activate(&s, P0, shucker, index, vec![], Payment::from_pool()).is_err(),
        "only once"
    );
}

/// Skyskipper Duo: "Flying. When this creature enters, exile up to one other
/// target creature you control. Return it to the battlefield under its
/// owner's control at the beginning of the next end step."
#[test]
fn skyskipper_duo_blinks_another_creature_at_end_of_turn() {
    let s = Scenario::new()
        .hand(P0, &[SKYSKIPPER_DUO])
        .battlefield(P0, &[BEAR_CUB])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let duo = {
        let s = cast_and_resolve(&s, &SKYSKIPPER_DUO);
        s.find_on_battlefield(P0, &SKYSKIPPER_DUO).unwrap()
    };
    let s = cast_and_resolve(&s, &SKYSKIPPER_DUO);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(duo)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "it returned"
    );
}

#[test]
fn skyskipper_duo_may_exile_nothing() {
    let s = Scenario::new()
        .hand(P0, &[SKYSKIPPER_DUO])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast_and_resolve(&s, &SKYSKIPPER_DUO);
    let s = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Valley Floodcaller: "Flash. You may cast noncreature spells as though
/// they had flash. Whenever you cast a noncreature spell, Birds, Frogs,
/// Otters, and Rats you control get +1/+1 until end of turn. Untap them."
#[test]
fn valley_floodcaller_pumps_and_untaps_its_tribes() {
    let s = Scenario::new()
        .hand(P0, &[GIANT_GROWTH])
        .battlefield(P0, &[VALLEY_FLOODCALLER])
        .battlefield_tapped(
            P0,
            &[
                SEEDPOD_SQUIRE,
                THIEVING_OTTER,
                BELLOWING_CRIER,
                NIGHTWHORL_HERMIT,
            ],
        )
        .battlefield_tapped(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    for (tribe, power) in [
        (SEEDPOD_SQUIRE, 4),
        (THIEVING_OTTER, 3),
        (BELLOWING_CRIER, 3),
        (NIGHTWHORL_HERMIT, 2),
    ] {
        let id = s.find_on_battlefield(P0, &tribe).unwrap();
        assert!(!s.object(id).unwrap().tapped);
        assert_eq!(s.power(id), Some(power));
    }
    assert!(s.object(bear).unwrap().tapped, "a Bear isn't one of them");
}

#[test]
fn valley_floodcaller_gives_noncreature_spells_flash() {
    for (floodcaller, allowed) in [(true, true), (false, false)] {
        let mut sc = Scenario::new()
            .active_player(P1)
            .hand(P1, &[BEAR_CUB])
            .hand(P0, &[PEARL_OF_WISDOM])
            .unknown_library(P0, 5)
            .mana(P1, ManaType::Green, 1)
            .mana(P1, ManaType::Colorless, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 2);
        if floodcaller {
            sc = sc.battlefield(P0, &[VALLEY_FLOODCALLER]);
        }
        let s = sc.build();
        let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
        let s = act(&s, GameAction::pass(P1));
        // A sorcery on an opponent's turn, with a spell on the stack.
        assert_eq!(
            try_cast(&s, P0, &PEARL_OF_WISDOM, vec![], Payment::from_pool()).is_ok(),
            allowed
        );
    }
}

/// Wishing Well: "{T}: Put a coin counter on this artifact. When you do,
/// you may cast target instant or sorcery card with mana value equal to the
/// number of coin counters on this artifact from your graveyard without
/// paying its mana cost. If that spell would be put into your graveyard,
/// exile it instead. Activate only as a sorcery."
#[test]
fn wishing_well_casts_a_spell_with_mana_value_equal_to_its_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[WISHING_WELL, BEAR_CUB])
        .graveyard(P0, &[SHORE_UP, OTTERBALL_ANTICS])
        .build();
    let well = s.find_on_battlefield(P0, &WISHING_WELL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let shore_up = s.find_in_graveyard(P0, &SHORE_UP).unwrap();
    let antics = s.find_in_graveyard(P0, &OTTERBALL_ANTICS).unwrap();
    let index = ability_index(&s, well, "coin counter");
    let s = resolve_top(&activate(&s, P0, well, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        s.object(well)
            .unwrap()
            .counter(&CounterKind::Named("coin".into())),
        1
    );
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(antics)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 2 with one coin counter"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(shore_up)]);
    let s = resolve_top(&s);
    let s = cast_from(&s, P0, shore_up, vec![Target::Object(bear)], free()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(3));
    exiled(&s, &SHORE_UP);
    assert!(s.find_in_graveyard(P0, &SHORE_UP).is_none());
}

#[test]
fn wishing_well_with_two_counters_reaches_mana_value_two() {
    let s = Scenario::new()
        .battlefield(P0, &[WISHING_WELL])
        .counters(P0, &WISHING_WELL, CounterKind::Named("coin".into()), 1)
        .graveyard(P0, &[SHORE_UP, OTTERBALL_ANTICS])
        .build();
    let well = s.find_on_battlefield(P0, &WISHING_WELL).unwrap();
    let shore_up = s.find_in_graveyard(P0, &SHORE_UP).unwrap();
    let antics = s.find_in_graveyard(P0, &OTTERBALL_ANTICS).unwrap();
    let index = ability_index(&s, well, "coin counter");
    let s = resolve_top(&activate(&s, P0, well, index, vec![], Payment::from_pool()).unwrap());
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(shore_up)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(antics)]);
    let s = resolve_top(&s);
    let s = cast_from(&s, P0, antics, vec![], free()).unwrap();
    let s = resolve_top(&s);
    assert!(token_named(&s, "Otter Token").is_some());
    exiled(&s, &OTTERBALL_ANTICS);
}

/// Otterball Antics: "Create a 1/1 blue and red Otter creature token with
/// prowess. If this spell was cast from anywhere other than your hand, put
/// a +1/+1 counter on that creature. Flashback {3}{U}"
#[test]
fn otterball_antics_makes_an_otter_with_a_counter_only_from_flashback() {
    let s = Scenario::new()
        .hand(P0, &[OTTERBALL_ANTICS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OTTERBALL_ANTICS,
        vec![],
        Payment::from_pool(),
    ));
    let otter = token_named(&s, "Otter Token").unwrap();
    assert_eq!(s.power(otter), Some(1));
    assert!(has_prowess(&s, otter));
    assert!(s.find_in_graveyard(P0, &OTTERBALL_ANTICS).is_some());
    // Flashback from the graveyard.
    let s = Scenario::new()
        .graveyard(P0, &[OTTERBALL_ANTICS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let card = s.find_in_graveyard(P0, &OTTERBALL_ANTICS).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback).unwrap());
    let otter = token_named(&s, "Otter Token").unwrap();
    assert_eq!(s.power(otter), Some(2), "with a +1/+1 counter");
    exiled(&s, &OTTERBALL_ANTICS);
}

/// Stormchaser's Talent: "When this Class enters, create a 1/1 blue and red
/// Otter creature token with prowess. {3}{U}: Level 2 — When this Class
/// becomes level 2, return target instant or sorcery card from your
/// graveyard to your hand. {5}{U}: Level 3 — Whenever you cast an instant or
/// sorcery spell, create a 1/1 blue and red Otter creature token with
/// prowess."
#[test]
fn stormchasers_talent_makes_an_otter_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[STORMCHASERS_TALENT])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast_and_resolve(&s, &STORMCHASERS_TALENT);
    let s = resolve_top(&s);
    let otter = token_named(&s, "Otter Token").unwrap();
    assert!(has_prowess(&s, otter));
}

#[test]
fn stormchasers_talent_level_two_returns_an_instant_or_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[STORMCHASERS_TALENT])
        .graveyard(P0, &[SHORE_UP, BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let class = s.find_on_battlefield(P0, &STORMCHASERS_TALENT).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let shore_up = s.find_in_graveyard(P0, &SHORE_UP).unwrap();
    let index = ability_index(&s, class, "Level 2");
    let s = resolve_top(&activate(&s, P0, class, index, vec![], Payment::from_pool()).unwrap());
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(shore_up)]));
    assert!(s.find_in_hand(P0, &SHORE_UP).is_some());
}

#[test]
fn stormchasers_talent_level_three_makes_an_otter_per_instant_or_sorcery() {
    for (level, otters) in [(2, 0), (3, 1)] {
        let s = Scenario::new()
            .battlefield(P0, &[STORMCHASERS_TALENT, BEAR_CUB])
            .class_level(P0, &STORMCHASERS_TALENT, level)
            .hand(P0, &[SHORE_UP])
            .mana(P0, ManaType::Blue, 1)
            .build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = cast(
            &s,
            P0,
            &SHORE_UP,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let made = s
            .permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Otter Token")
            .count();
        assert_eq!(made, otters, "level {level}");
    }
}

/// Sugar Coat: "Flash. Enchant creature or Food. Enchanted permanent is a
/// colorless Food artifact with '{2}, {T}, Sacrifice this artifact: You
/// gain 3 life' and loses all other card types and abilities."
#[test]
fn sugar_coat_turns_a_creature_into_a_food() {
    let s = Scenario::new()
        .hand(P0, &[SUGAR_COAT])
        .battlefield(P1, &[SERRA_ANGEL])
        .battlefield(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SUGAR_COAT,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_err(),
        "a land that isn't a Food or creature"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUGAR_COAT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let c = s.characteristics(angel).unwrap();
    assert!(c.has_type(CardType::Artifact));
    assert!(!c.has_type(CardType::Creature));
    assert!(c.has_subtype("Food"));
    assert!(c.colors.is_empty());
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(
        s.abilities_of(angel).iter().any(|a| matches!(
            a,
            Ability::Activated(a) if a.text.as_deref().is_some_and(|t| t.contains("gain 3 life"))
        )),
        "it has the Food ability"
    );
}

#[test]
fn sugar_coat_can_enchant_a_food() {
    let s = Scenario::new()
        .hand(P0, &[SUGAR_COAT])
        .permanent(P1, cards::token(&cards::token_ids::FOOD).unwrap())
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let food = s
        .permanents()
        .find(|o| o.controller == P1 && o.card.name == "Food Token")
        .unwrap()
        .id;
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUGAR_COAT,
        vec![Target::Object(food)],
        Payment::from_pool(),
    ));
    let sugar = s.find_on_battlefield(P0, &SUGAR_COAT).unwrap();
    assert_eq!(s.object(sugar).unwrap().attached_to, Some(food));
}

/// Kitnap: "Gift a card. Enchant creature. When this Aura enters, tap
/// enchanted creature. If the gift wasn't promised, put three stun counters
/// on it. You control enchanted creature."
#[test]
fn kitnap_takes_the_creature_and_stuns_it_unless_gifted() {
    for (gift, stun, opponent_hand) in [(false, 3, 0), (true, 0, 1)] {
        let s = Scenario::new()
            .hand(P0, &[KITNAP])
            .battlefield(P1, &[BEAR_CUB])
            .unknown_library(P1, 3)
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let payment = if gift {
            Payment {
                additional: vec![AdditionalCost::Gift(P1)],
                ..Payment::from_pool()
            }
        } else {
            Payment::from_pool()
        };
        let s = cast(&s, P0, &KITNAP, vec![Target::Object(bear)], payment);
        let s = resolve_top(&s);
        // The gift (when it enters) and the tap trigger.
        let mut s = s;
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        assert_eq!(s.object(bear).unwrap().controller, P0, "gift: {gift}");
        assert!(s.object(bear).unwrap().tapped);
        assert_eq!(
            s.object(bear)
                .unwrap()
                .counter(&CounterKind::Named("stun".into())),
            stun
        );
        assert_eq!(s.player(P1).hand.len(), opponent_hand);
    }
}

/// Kitsa, Otterball Elite: "Vigilance. Prowess. {T}: Draw a card, then
/// discard a card. {2}, {T}: Copy target instant or sorcery spell you
/// control. You may choose new targets for the copy. Activate only if
/// Kitsa's power is 3 or greater."
#[test]
fn kitsa_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[KITSA_OTTERBALL_ELITE])
        .hand(P0, &[GIANT_GROWTH])
        .unknown_library(P0, 3)
        .build();
    let kitsa = s.find_on_battlefield(P0, &KITSA_OTTERBALL_ELITE).unwrap();
    let index = ability_index(&s, kitsa, "Draw a card");
    let s = resolve_top(&activate(&s, P0, kitsa, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    let growth = s.find_in_hand(P0, &GIANT_GROWTH).unwrap();
    let s = choose(&s, P0, vec![growth]);
    assert!(s.find_in_graveyard(P0, &GIANT_GROWTH).is_some());
}

#[test]
fn kitsa_copies_a_spell_only_with_power_three() {
    for (counters, copies) in [(0, false), (2, true)] {
        let mut sc = Scenario::new()
            .battlefield(P0, &[KITSA_OTTERBALL_ELITE, BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[GIANT_GROWTH])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 2);
        if counters > 0 {
            sc = sc.counters(
                P0,
                &KITSA_OTTERBALL_ELITE,
                CounterKind::PlusOnePlusOne,
                counters,
            );
        }
        let s = sc.build();
        let kitsa = s.find_on_battlefield(P0, &KITSA_OTTERBALL_ELITE).unwrap();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = cast(
            &s,
            P0,
            &GIANT_GROWTH,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        );
        // The prowess trigger sits above the spell.
        let s = resolve_top(&s);
        let spell = spell_at(&s, 0);
        let index = ability_index(&s, kitsa, "Copy target instant");
        let result = activate(
            &s,
            P0,
            kitsa,
            index,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        );
        assert_eq!(result.is_ok(), copies, "{counters} counters");
        if let Ok(s) = result {
            // Rule 707.10c: the copy may get new targets.
            let s = resolve_top(&s);
            assert!(matches!(
                s.pending,
                Some(Decision::EffectChoice {
                    choice: EffectChoice::NewTargets { .. },
                    ..
                })
            ));
            let s = choose_targets(&s, P0, vec![Target::Object(theirs)]);
            let mut s = s;
            while !s.stack.is_empty() {
                s = resolve_top(&s);
            }
            assert_eq!(s.power(bear), Some(5), "the spell");
            assert_eq!(s.power(theirs), Some(5), "the copy, retargeted");
        }
    }
}

/// Knightfisher: "Flying. Whenever another nontoken Bird you control
/// enters, create a 1/1 blue Fish creature token."
#[test]
fn knightfisher_makes_a_fish_when_another_nontoken_bird_enters() {
    let s = Scenario::new()
        .hand(P0, &[SEEDPOD_SQUIRE])
        .battlefield(P0, &[KNIGHTFISHER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast_and_resolve(&s, &SEEDPOD_SQUIRE);
    let s = resolve_top(&s);
    let fish = token_named(&s, "Fish Token").unwrap();
    assert!(s.object(fish).unwrap().card.is_token);
    assert_eq!(s.power(fish), Some(1));
    // A non-Bird doesn't trigger it.
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB])
        .battlefield(P0, &[KNIGHTFISHER])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast_and_resolve(&s, &BEAR_CUB);
    assert!(s.stack.is_empty());
    // Neither does Knightfisher itself.
    let s = Scenario::new()
        .hand(P0, &[KNIGHTFISHER])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast_and_resolve(&s, &KNIGHTFISHER);
    assert!(s.stack.is_empty());
}

/// Long River Lurker: "Ward {1}. Other Frogs you control have ward {1}.
/// When this creature enters, target creature you control can't be blocked
/// this turn. Whenever that creature deals combat damage this turn, you may
/// exile it. If you do, return it to the battlefield under its owner's
/// control."
#[test]
fn long_river_lurker_gives_other_frogs_ward() {
    let s = Scenario::new()
        .battlefield(P0, &[LONG_RIVER_LURKER, BELLOWING_CRIER, BEAR_CUB])
        .build();
    let has_ward = |card: &OracleId| {
        let id = s.find_on_battlefield(P0, card).unwrap();
        s.abilities_of(id)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref() == Some("Ward {1}")))
    };
    assert!(has_ward(&LONG_RIVER_LURKER));
    assert!(has_ward(&BELLOWING_CRIER));
    assert!(!has_ward(&BEAR_CUB));
}

#[test]
fn long_river_lurker_makes_a_creature_unblockable_and_blinks_it_on_damage() {
    for accept in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[LONG_RIVER_LURKER])
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[POND_PROPHET])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = cast_and_resolve(&s, &LONG_RIVER_LURKER);
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[bear], P1);
        let prophet = s.find_on_battlefield(P1, &POND_PROPHET).unwrap();
        assert!(!can_block_attacker(&s, prophet, bear), "can't be blocked");
        let s = advance_until(&s, |s| {
            s.turn.step == Step::CombatDamage && !s.stack.is_empty()
        });
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(accept));
        assert_eq!(s.player(P1).life, 18);
        let back = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        assert_eq!(back != bear, accept, "returned as a new object: {accept}");
    }
}

/// Mind Spiral: "Gift a tapped Fish. Target player draws three cards. If
/// the gift was promised, tap target creature an opponent controls and put
/// a stun counter on it."
#[test]
fn mind_spiral_draws_three_and_stuns_with_the_gift() {
    for gift in [false, true] {
        let s = Scenario::new()
            .hand(P0, &[MIND_SPIRAL])
            .battlefield(P1, &[BEAR_CUB])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let (targets, payment) = if gift {
            (
                vec![Target::Player(P0), Target::Object(bear)],
                Payment {
                    additional: vec![AdditionalCost::Gift(P1)],
                    ..Payment::from_pool()
                },
            )
        } else {
            (vec![Target::Player(P0)], Payment::from_pool())
        };
        let s = resolve_top(&cast(&s, P0, &MIND_SPIRAL, targets, payment));
        assert_eq!(s.player(P0).hand.len(), 3);
        let bear_obj = s.object(bear).unwrap();
        assert_eq!(bear_obj.tapped, gift);
        assert_eq!(
            bear_obj.counter(&CounterKind::Named("stun".into())),
            u32::from(gift)
        );
        let fish = s
            .permanents()
            .find(|o| o.controller == P1 && o.card.name == "Fish Token");
        assert_eq!(fish.is_some(), gift, "the opponent's tapped Fish");
        if let Some(fish) = fish {
            assert!(fish.tapped);
        }
    }
}

#[test]
fn mind_spiral_needs_the_gift_for_its_creature_target() {
    let s = Scenario::new()
        .hand(P0, &[MIND_SPIRAL])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MIND_SPIRAL,
            vec![Target::Player(P0), Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Mockingbird: "Flying. You may have this creature enter as a copy of any
/// creature on the battlefield with mana value less than or equal to the
/// amount of mana spent to cast this creature, except it's a Bird in
/// addition to its other types and it has flying."
#[test]
fn mockingbird_copies_a_creature_up_to_the_mana_spent() {
    let s = Scenario::new()
        .hand(P0, &[MOCKINGBIRD])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &MOCKINGBIRD,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let Some(Decision::EnterAsCopy { candidates, .. }) = &s.pending else {
        panic!("expected the copy choice, got {:?}", s.pending);
    };
    // Three mana were spent: the Bear Cub (mana value 2) qualifies, the
    // Serra Angel (5) doesn't.
    assert!(candidates.contains(&bear));
    assert!(!candidates.contains(&angel));
    let s = choose(&s, P0, vec![bear]);
    let bird = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let c = s.characteristics(bird).unwrap();
    assert!(c.has_subtype("Bird") && c.has_subtype("Bear"));
    assert!(s.has_keyword(bird, Keyword::Flying));
    assert_eq!(s.power(bird), Some(2));
}

#[test]
fn mockingbird_with_x_zero_copies_only_a_mana_value_one_or_less_creature() {
    let s = Scenario::new()
        .hand(P0, &[MOCKINGBIRD])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &MOCKINGBIRD,
        vec![],
        0,
        Payment::from_pool(),
    ));
    // Only {U} was spent: the Bear Cub (mana value 2) can't be copied, so
    // it enters as itself, a 1/1 Bird with flying.
    let bird = s.find_on_battlefield(P0, &MOCKINGBIRD).unwrap();
    assert_eq!(s.power(bird), Some(1));
    assert!(s.has_keyword(bird, Keyword::Flying));
}

/// Gossip's Talent: "Whenever a creature you control enters, surveil 1."
#[test]
fn gossips_talent_surveils_when_a_creature_enters() {
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB])
        .battlefield(P0, &[GOSSIPS_TALENT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast_and_resolve(&s, &BEAR_CUB);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
}

/// Level 2 ({1}{U}): "Whenever you attack, target attacking creature with
/// power 3 or less can't be blocked this turn."
#[test]
fn gossips_talent_level_two_makes_a_small_attacker_unblockable() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GOSSIPS_TALENT, BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[SERRA_ANGEL])
        .class_level(P0, &GOSSIPS_TALENT, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let prophet = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[bear, angel], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "power 4"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block = |attacker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: prophet,
                    attacker,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!block(bear), "can't be blocked");
    assert!(block(angel));
}

/// Level 3 ({3}{U}): "Whenever a creature you control deals combat damage
/// to a player, you may exile it, then return it to the battlefield under
/// its owner's control."
#[test]
fn gossips_talent_level_three_blinks_a_creature_that_dealt_damage() {
    for accept in [true, false] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GOSSIPS_TALENT, BEAR_CUB])
            .class_level(P0, &GOSSIPS_TALENT, 3)
            .build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        // Level 2's attack trigger comes first.
        let s = resolve_top(&choose_targets(
            &attack(&s, P0, &[bear], P1),
            P0,
            vec![Target::Object(bear)],
        ));
        let s = advance_until(&s, |s| {
            s.turn.step == Step::CombatDamage && !s.stack.is_empty()
        });
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(accept));
        let back = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        assert_eq!(back != bear, accept);
        assert_eq!(s.player(P1).life, 18);
    }
}

/// Portent of Calamity: "Reveal the top X cards of your library. For each
/// card type, you may exile a card of that type from among them. Put the
/// rest into your graveyard. You may cast a spell from among the exiled
/// cards without paying its mana cost if you exiled four or more cards this
/// way. Then put the rest of the exiled cards into your hand."
#[test]
fn portent_of_calamity_casts_a_spell_when_four_types_are_exiled() {
    let s = Scenario::new()
        .hand(P0, &[PORTENT_OF_CALAMITY])
        .battlefield(P0, &[BEAR_CUB])
        .library(
            P0,
            &[BEAR_CUB, GIANT_GROWTH, ISLAND, CALAMITOUS_TIDE, FOREST],
        )
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let my_bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &PORTENT_OF_CALAMITY,
        vec![],
        4,
        Payment::from_pool(),
    ));
    let ids: Vec<ObjectId> = [BEAR_CUB, GIANT_GROWTH, ISLAND, CALAMITOUS_TIDE]
        .iter()
        .map(|c| find_in_library(&s, P0, c).unwrap())
        .collect();
    let s = choose(&s, P0, ids);
    let growth = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { .. } | EffectChoice::CastIfAble { .. },
            ..
        }) => exiled(&s, &GIANT_GROWTH),
        other => panic!("expected the free cast, got {other:?}"),
    };
    let s = cast_from(&s, P0, growth, vec![Target::Object(my_bear)], free()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.power(my_bear), Some(5));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &CALAMITOUS_TIDE).is_some());
    assert!(
        s.find_in_hand(P0, &GIANT_GROWTH).is_none(),
        "the cast card isn't returned"
    );
    assert_eq!(s.player(P0).library.len(), 1, "Forest stays");
}

#[test]
fn portent_of_calamity_takes_one_card_per_type_and_casts_nothing_below_four() {
    let s = Scenario::new()
        .hand(P0, &[PORTENT_OF_CALAMITY])
        .library(P0, &[BEAR_CUB, SERRA_ANGEL, GIANT_GROWTH, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &PORTENT_OF_CALAMITY,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let growth = find_in_library(&s, P0, &GIANT_GROWTH).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear, angel]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "two creature cards"
    );
    let s = choose(&s, P0, vec![bear, growth]);
    assert!(s.pending.is_none(), "only two cards exiled: no free cast");
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &GIANT_GROWTH).is_some());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some(), "the rest");
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Portent of Calamity: kindred is a card type (rule 205.2a, and the card's
/// ruling), so a Kindred Instant and an instant are two types' cards.
#[test]
fn portent_of_calamity_counts_kindred_as_a_card_type() {
    let s = Scenario::new()
        .hand(P0, &[PORTENT_OF_CALAMITY])
        .library(P0, &[TARFIRE, LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &PORTENT_OF_CALAMITY,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let tarfire = find_in_library(&s, P0, &TARFIRE).unwrap();
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    let two_instants = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bolt, shock],
    };
    assert!(apply(&s, two_instants, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![tarfire, bolt]);
    assert!(s.find_in_hand(P0, &TARFIRE).is_some());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some(), "the rest");
}

/// Finch Formation: "Offspring {3}. Flying. When this creature enters,
/// target creature you control gains flying until end of turn."
#[test]
fn finch_formation_with_offspring_gives_flying_twice() {
    let s = Scenario::new()
        .hand(P0, &[FINCH_FORMATION])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mut paid = Payment::from_pool();
    paid.additional.push(AdditionalCost::Offspring(0));
    let mut g = resolve_top(&cast(&s, P0, &FINCH_FORMATION, vec![], paid));
    while !g.stack.is_empty() || g.pending.is_some() {
        g = match &g.pending {
            Some(Decision::TriggerTargets { .. }) => {
                choose_targets(&g, P0, vec![Target::Object(bear)])
            }
            _ => resolve_top(&g),
        };
    }
    assert!(g.has_keyword(bear, Keyword::Flying));
    let token = g
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| g.object(*id).unwrap().card.is_token)
        .expect("the offspring token");
    assert_eq!(g.power(token), Some(1));
    assert_eq!(g.toughness(token), Some(1));
    assert!(g.has_keyword(token, Keyword::Flying));
    // Without offspring there's no token.
    let n = resolve_top(&cast(
        &s,
        P0,
        &FINCH_FORMATION,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        n.permanents_controlled_by(P0)
            .into_iter()
            .all(|id| !n.object(id).unwrap().card.is_token)
    );
}

/// Long River's Pull: "Gift a card. Counter target creature spell. If the
/// gift was promised, instead counter target spell."
#[test]
fn long_rivers_pull_counters_a_creature_spell_or_any_spell_with_the_gift() {
    let position = || {
        Scenario::new()
            .active_player(P1)
            .hand(P1, &[BEAR_CUB, SOL_RING])
            .library(P1, &[FOREST])
            .hand(P0, &[LONG_RIVERS_PULL])
            .mana(P1, ManaType::Green, 1)
            .mana(P1, ManaType::Colorless, 4)
            .mana(P0, ManaType::Blue, 2)
            .build()
    };
    // A creature spell without the gift; a noncreature spell isn't legal.
    let s = position();
    let s = cast(&s, P1, &SOL_RING, vec![], Payment::from_pool());
    let ring = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &LONG_RIVERS_PULL,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err(),
        "an artifact spell needs the gift"
    );
    let s = position();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LONG_RIVERS_PULL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).hand.len(), 1, "no gift: nothing drawn");
    // With the gift: any spell, and the opponent draws a card.
    let s = position();
    let s = cast(&s, P1, &SOL_RING, vec![], Payment::from_pool());
    let ring = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let mut gift = Payment::from_pool();
    gift.additional.push(AdditionalCost::Gift(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LONG_RIVERS_PULL,
        vec![Target::Object(ring)],
        gift,
    ));
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    assert_eq!(s.player(P1).hand.len(), 2, "Bear Cub left plus the gift");
}

/// Season of Weaving: "{P} — Draw a card. {P}{P} — Choose an artifact or
/// creature you control. Create a token that's a copy of it. {P}{P}{P} —
/// Return each nonland, nontoken permanent to its owner's hand."
#[test]
fn season_of_weaving_copies_then_bounces_nontoken_nonland_permanents() {
    let s = Scenario::new()
        .hand(P0, &[SEASON_OF_WEAVING])
        .battlefield(P0, &[BEAR_CUB, SOL_RING, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let season = s.find_in_hand(P0, &SEASON_OF_WEAVING).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    // Over the budget: {P}{P}{P} twice.
    assert!(
        try_cast_modes(&s, season, vec![2, 2]).is_err(),
        "six pawprints"
    );
    let s = act(
        &s,
        GameAction::cast(P0, season)
            .payment(Payment::from_pool())
            .modes(vec![1, 2])
            .build(),
    );
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![ring]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some(), "lands stay");
    let token = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Sol Ring")
        .expect("the token copy stays: it's a token");
    assert_eq!(token.controller, P0);
}

#[test]
fn season_of_weaving_draws_for_each_pawprint() {
    let s = Scenario::new()
        .hand(P0, &[SEASON_OF_WEAVING])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let season = s.find_in_hand(P0, &SEASON_OF_WEAVING).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, season)
            .payment(Payment::from_pool())
            .modes(vec![0, 0, 0, 0, 0])
            .build(),
    ));
    assert_eq!(s.player(P0).hand.len(), 5);
}

fn try_cast_modes(
    s: &GameState,
    card: ObjectId,
    modes: Vec<usize>,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::cast(P0, card)
            .payment(Payment::from_pool())
            .modes(modes)
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Splash Lasher: "Offspring {1}{U}. When this creature enters, tap up to
/// one target creature and put a stun counter on it."
#[test]
fn splash_lasher_taps_and_stuns_up_to_one_creature() {
    for target in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[SPLASH_LASHER])
            .battlefield(P1, &[BEAR_CUB])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let g = resolve_top(&cast(&s, P0, &SPLASH_LASHER, vec![], Payment::from_pool()));
        let chosen = if target {
            Target::Object(bear)
        } else {
            Target::Unchosen
        };
        let g = resolve_top(&choose_targets(&g, P0, vec![chosen]));
        let o = g.object(bear).unwrap();
        assert_eq!(o.tapped, target);
        assert_eq!(
            o.counter(&CounterKind::Named("stun".into())),
            u32::from(target)
        );
    }
}

#[test]
fn splash_lasher_with_offspring_makes_a_one_one_copy() {
    let s = Scenario::new()
        .hand(P0, &[SPLASH_LASHER])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let mut paid = Payment::from_pool();
    paid.additional.push(AdditionalCost::Offspring(0));
    let mut g = resolve_top(&cast(&s, P0, &SPLASH_LASHER, vec![], paid));
    while !g.stack.is_empty() || g.pending.is_some() {
        g = match &g.pending {
            Some(Decision::TriggerTargets { .. }) => choose_targets(&g, P0, vec![Target::Unchosen]),
            _ => resolve_top(&g),
        };
    }
    let token = g
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| g.object(*id).unwrap().card.is_token)
        .expect("the offspring token");
    assert_eq!(g.power(token), Some(1));
    assert_eq!(g.toughness(token), Some(1));
}

/// Thundertrap Trainer: "Offspring {4}. When this creature enters, look at
/// the top four cards of your library. You may reveal a noncreature,
/// nonland card from among them and put it into your hand. Put the rest on
/// the bottom of your library in a random order."
#[test]
fn thundertrap_trainer_takes_a_noncreature_nonland_card_from_the_top_four() {
    let s = Scenario::new()
        .hand(P0, &[THUNDERTRAP_TRAINER])
        .library(P0, &[BEAR_CUB, FOREST, SOL_RING, GIANT_GROWTH, MURDER])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let g = resolve_top(&cast(
        &s,
        P0,
        &THUNDERTRAP_TRAINER,
        vec![],
        Payment::from_pool(),
    ));
    let g = resolve_top(&g);
    let ring = find_in_library(&g, P0, &SOL_RING).unwrap();
    let cub = find_in_library(&g, P0, &BEAR_CUB).unwrap();
    let murder = find_in_library(&g, P0, &MURDER).unwrap();
    let forest = find_in_library(&g, P0, &FOREST).unwrap();
    for refused in [cub, forest, murder] {
        assert!(
            apply(
                &g,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![refused]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "a creature, a land, or below the top four"
        );
    }
    let g = choose(&g, P0, vec![ring]);
    assert!(g.find_in_hand(P0, &SOL_RING).is_some());
    assert_eq!(g.player(P0).hand.len(), 1);
    assert!(find_in_library(&g, P0, &BEAR_CUB).is_some());
    assert!(find_in_library(&g, P0, &GIANT_GROWTH).is_some());
}

#[test]
fn thundertrap_trainer_may_take_nothing() {
    let s = Scenario::new()
        .hand(P0, &[THUNDERTRAP_TRAINER])
        .library(P0, &[SOL_RING, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let g = resolve_top(&cast(
        &s,
        P0,
        &THUNDERTRAP_TRAINER,
        vec![],
        Payment::from_pool(),
    ));
    let g = resolve_top(&g);
    let g = choose(&g, P0, vec![]);
    assert_eq!(g.player(P0).hand.len(), 0);
    assert!(find_in_library(&g, P0, &SOL_RING).is_some());
}

/// Otterball Antics: a copy of it was never cast (707.10), so it isn't
/// "cast from anywhere other than your hand": its Otter gets no counter.
#[test]
fn otterball_antics_copy_puts_no_counter_on_its_otter() {
    let s = Scenario::new()
        .hand(P0, &[OTTERBALL_ANTICS, REVERBERATE])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P0, &OTTERBALL_ANTICS, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = cast(
        &s,
        P0,
        &REVERBERATE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let mut s = s;
    while s.stack.len() > 1 {
        s = resolve_top(&s);
    }
    let otter = token_named(&s, "Otter Token").expect("the copy's Otter");
    assert_eq!(s.power(otter), Some(1), "no +1/+1 counter");
}

/// Long River Lurker: "Whenever that creature deals combat damage this
/// turn" triggers once per combat damage step, even when a trampler deals
/// damage to its blocker and the player at once (510.2).
#[test]
fn long_river_lurker_triggers_once_for_trample_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[LONG_RIVER_LURKER, COLOSSAL_DREADMAW, PLAINS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[CLOUDSHIFT])
        .build();
    let lurker = s.find_on_battlefield(P0, &LONG_RIVER_LURKER).unwrap();
    let maw = s.find_on_battlefield(P0, &COLOSSAL_DREADMAW).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[maw], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, cub, maw);
    assert_eq!(s.priority, Some(P0));
    // Flicker the Lurker after blocks: its enters trigger targets the
    // blocked Dreadmaw.
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLOUDSHIFT,
        vec![Target::Object(lurker)],
        Payment::tap(&[plains]),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(maw)]));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    assert_eq!(s.player(P1).life, 16, "4 trampled over");
    assert_eq!(s.stack.len(), 1, "one trigger for one combat damage step");
}

/// Knightfisher: "another nontoken Bird you control enters" is any Bird
/// permanent, a noncreature changeling artifact too.
#[test]
fn knightfisher_triggers_for_a_noncreature_bird() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHTFISHER])
        .hand(P0, &[FIRDOCH_CORE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &FIRDOCH_CORE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Fish Token").is_some());
}

/// Pearl of Wisdom: "if you control an Otter" counts a noncreature Otter
/// permanent (a changeling artifact).
#[test]
fn pearl_of_wisdom_costs_less_with_a_noncreature_otter() {
    let s = Scenario::new()
        .hand(P0, &[PEARL_OF_WISDOM])
        .battlefield(P0, &[FIRDOCH_CORE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PEARL_OF_WISDOM,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Dazzling Denial: "If you control a Bird" counts a noncreature Bird
/// permanent (a changeling artifact): {4} is asked for.
#[test]
fn dazzling_denial_asks_for_four_with_a_noncreature_bird() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[BEAR_CUB])
        .hand(P0, &[DAZZLING_DENIAL])
        .battlefield(P0, &[FIRDOCH_CORE])
        .mana(P1, ManaType::Green, 1)
        .mana(P1, ManaType::Colorless, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &DAZZLING_DENIAL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // Only two mana are left: {4} can't be paid.
    assert!(
        apply(
            &s,
            GameAction::PayCost {
                player: P1,
                payment: Some(Payment::from_pool())
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}
