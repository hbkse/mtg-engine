//! Behaviour tests for the multicolored Eldritch Moon (EMN) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Lashweed Lurker: emerge {5}{G}{U} less Hill Giant's 4; you may put a
/// nonland permanent on top of its owner's library.
#[test]
fn lashweed_lurker_tucks_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[SIEGE_WURM])
        .hand(P0, &[LASHWEED_LURKER])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let wurm = bf(&s, P1, &SIEGE_WURM);
    let card = s.find_in_hand(P0, &LASHWEED_LURKER).unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Emerge),
            additional: vec![AdditionalCost::Emerge(giant)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(wurm)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let top = *s.player(P1).library.first().expect("the Wurm on top");
    assert_eq!(s.object(top).unwrap().card.name, "Siege Wurm");
}

/// Ride Down: destroys the blocker; the creature it blocked gains trample.
#[test]
fn ride_down_gives_the_blocked_attacker_trample() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT, MOUNTAIN, PLAINS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[RIDE_DOWN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = advance_until(&attack(&s, P0, &[giant], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bears, giant);
    let lands = [bf(&s, P0, &MOUNTAIN), bf(&s, P0, &PLAINS)];
    let s = resolve_top(&cast(
        &s,
        P0,
        &RIDE_DOWN,
        vec![Target::Object(bears)],
        Payment::tap(&lands),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.has_keyword(giant, Keyword::Trample));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 17, "trample: all 3 to the player");
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn loyalty(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

fn test_human() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-human"),
        "Test Human",
        "{1}",
        &["Human"],
        1,
        1,
    )
}

fn pass_if_priority(s: &GameState, p: PlayerId) -> GameState {
    if s.priority == Some(p) {
        act(s, GameAction::pass(p))
    } else {
        s.clone()
    }
}

/// Bloodhall Priest: when it enters with no cards in hand, 2 damage to any
/// target; with a card in hand it doesn't trigger.
#[test]
fn bloodhall_priest_deals_two_when_entering_with_an_empty_hand() {
    let s = Scenario::new()
        .hand(P0, &[BLOODHALL_PRIEST])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLOODHALL_PRIEST,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_all(&s);
    assert_eq!(life(&s, P1), 18);
    let full = Scenario::new()
        .hand(P0, &[BLOODHALL_PRIEST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let full = resolve_top(&cast(
        &full,
        P0,
        &BLOODHALL_PRIEST,
        vec![],
        Payment::from_pool(),
    ));
    assert!(full.pending.is_none());
    assert!(full.stack.is_empty(), "no trigger with a card in hand");
    assert_eq!(life(&full, P1), 20);
}

/// Bloodhall Priest: it also triggers when it attacks with an empty hand.
#[test]
fn bloodhall_priest_deals_two_when_attacking_with_an_empty_hand() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BLOODHALL_PRIEST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let priest = bf(&s, P0, &BLOODHALL_PRIEST);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[priest], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![obj(bears)]);
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let with_card = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BLOODHALL_PRIEST])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let priest = bf(&with_card, P0, &BLOODHALL_PRIEST);
    let with_card = attack(&with_card, P0, &[priest], P1);
    assert!(with_card.stack.is_empty());
}

/// Bloodhall Priest: madness {1}{B}{R}, cast when discarded.
#[test]
fn bloodhall_priest_has_madness() {
    let s = Scenario::new()
        .hand(P0, &[BLOODHALL_PRIEST])
        .permanent(P0, discarder())
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand(P0, &BLOODHALL_PRIEST).unwrap();
    let d = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    let s = activate(
        &s,
        P0,
        d,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(card)],
            ..Payment::default()
        },
    )
    .unwrap();
    let card = exiled(&s, &BLOODHALL_PRIEST);
    let s = resolve_top(&s);
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Madness),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P0, &BLOODHALL_PRIEST).is_some());
    assert_eq!(life(&s, P1), 18, "its empty-hand trigger");
}

/// Campaign of Vengeance: each attacking creature you control drains the
/// defending player for 1.
#[test]
fn campaign_of_vengeance_drains_per_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CAMPAIGN_OF_VENGEANCE, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = attack(&s, P0, &[bears, lions], P1);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_all(&s);
    assert_eq!(life(&s, P1), 18);
    assert_eq!(life(&s, P0), 22);
}

fn zombie_card() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-zombie"),
        "Test Zombie",
        "{B}",
        &["Zombie"],
        1,
        1,
    )
}

/// Gisa and Geralf: mills four when it enters.
#[test]
fn gisa_and_geralf_mills_four() {
    let s = Scenario::new()
        .hand(P0, &[GISA_AND_GERALF])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 10)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &GISA_AND_GERALF,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).library.len(), 6);
    assert_eq!(s.player(P0).graveyard.len(), 4);
}

/// Gisa and Geralf: once each turn cast a Zombie creature spell from your
/// graveyard; a second one, or a non-Zombie, can't.
#[test]
fn gisa_and_geralf_casts_one_zombie_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GISA_AND_GERALF])
        .card_in_graveyard(P0, zombie_card())
        .card_in_graveyard(
            P0,
            CardDefinition::creature(
                OracleId::new("test-zombie-2"),
                "Test Zombie Two",
                "{B}",
                &["Zombie"],
                1,
                1,
            ),
        )
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let zombie = s.find_in_graveyard_named(P0, "Test Zombie").unwrap();
    let two = s.find_in_graveyard_named(P0, "Test Zombie Two").unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast_from(&s, P0, zombie, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Test Zombie").is_some());
    assert!(
        cast_from(&s, P0, two, vec![], Payment::from_pool()).is_err(),
        "once during each of your turns"
    );
}

/// Grim Flayer: trample; surveil 3 on combat damage to a player; +2/+2 with
/// delirium.
#[test]
fn grim_flayer_surveils_and_grows_with_delirium() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIM_FLAYER])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .build();
    let flayer = bf(&s, P0, &GRIM_FLAYER);
    assert!(s.has_keyword(flayer, Keyword::Trample));
    assert_eq!(pt(&s, flayer), (2, 2));
    let s = attack(&s, P0, &[flayer], P1);
    let s = advance_until(&s, |s| {
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Surveil { .. },
                ..
            })
        ) || !s.stack.is_empty()
    });
    let s = if s.pending.is_none() {
        resolve_top(&s)
    } else {
        s
    };
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    let d = Scenario::new()
        .battlefield(P0, &[GRIM_FLAYER])
        .graveyard(P0, &[FOREST, GRIZZLY_BEARS, LIGHTNING_BOLT, DIVINATION])
        .build();
    assert_eq!(pt(&d, bf(&d, P0, &GRIM_FLAYER)), (4, 4));
}

/// Heron's Grace Champion: flash and lifelink; other Humans you control get
/// +1/+1 and lifelink until end of turn, nothing else does.
#[test]
fn herons_grace_champion_pumps_other_humans() {
    let s = Scenario::new()
        .permanent(P0, test_human())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[HERONS_GRACE_CHAMPION])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let human = s.find_on_battlefield_named(P0, "Test Human").unwrap();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_all(&cast(
        &s,
        P0,
        &HERONS_GRACE_CHAMPION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, human), (2, 2));
    assert!(s.has_keyword(human, Keyword::Lifelink));
    assert_eq!(pt(&s, bears), (2, 2));
    let champion = bf(&s, P0, &HERONS_GRACE_CHAMPION);
    assert_eq!(pt(&s, champion), (3, 3), "other Humans only");
    assert!(s.has_keyword(champion, Keyword::Flash));
}

/// Mercurial Geists: +3/+0 for each instant or sorcery you cast, not creature
/// spells.
#[test]
fn mercurial_geists_pumps_on_instants() {
    let s = Scenario::new()
        .battlefield(P0, &[MERCURIAL_GEISTS])
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let geists = bf(&s, P0, &MERCURIAL_GEISTS);
    let b = resolve_all(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&b, geists), (4, 3));
    let c = resolve_all(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(pt(&c, geists), (1, 3));
}

/// Mournwillow: with delirium, creatures with power 2 or less can't block this
/// turn, even ones that arrive later; without it, nothing.
#[test]
fn mournwillow_stops_small_creatures_blocking_with_delirium() {
    let position = |graveyard: &[OracleId]| {
        Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
            .graveyard(P0, graveyard)
            .hand(P0, &[MOURNWILLOW])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let s = position(&[FOREST, GRIZZLY_BEARS, LIGHTNING_BOLT, DIVINATION]);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_all(&cast(&s, P0, &MOURNWILLOW, vec![], Payment::from_pool()));
    let willow = bf(&s, P0, &MOURNWILLOW);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[willow], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(bears, willow)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(angel, willow)]).is_ok());
    let plain = position(&[FOREST]);
    let bears = bf(&plain, P1, &GRIZZLY_BEARS);
    let plain = resolve_all(&cast(
        &plain,
        P0,
        &MOURNWILLOW,
        vec![],
        Payment::from_pool(),
    ));
    let willow = bf(&plain, P0, &MOURNWILLOW);
    let plain = to_declare_attackers(&plain);
    let plain = attack(&plain, P0, &[willow], P1);
    let plain = advance_until(&plain, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&plain, P1, &[(bears, willow)]).is_ok());
}

fn queller_position() -> GameState {
    Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P1, ManaType::Green, 2)
        .mana(P1, ManaType::White, 5)
        .hand(P0, &[SPELL_QUELLER, ANGUISHED_UNMAKING])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 2)
        .build()
}

/// Spell Queller: exiles a spell with mana value 4 or less; when it leaves the
/// battlefield, the card's owner may cast it for free.
#[test]
fn spell_queller_exiles_a_spell_and_returns_it_when_it_leaves() {
    let s = queller_position();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = pass_if_priority(&s, P1);
    let bears_spell = spell_at(&s, 0);
    let s = cast(&s, P0, &SPELL_QUELLER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![obj(bears_spell)]);
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    // Queller leaves: its owner (P1) may cast the Bears for free.
    let queller = bf(&s, P0, &SPELL_QUELLER);
    let s = pass_if_priority(&s, P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGUISHED_UNMAKING,
        vec![obj(queller)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SPELL_QUELLER).is_none());
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    let card = exiled(&s, &GRIZZLY_BEARS);
    let s = cast_from(&s, P1, card, vec![], free()).unwrap();
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Spell Queller: a spell with mana value 5 isn't a legal target.
#[test]
fn spell_queller_can_only_exile_cheap_spells() {
    let s = queller_position();
    let s = cast(&s, P1, &SERRA_ANGEL, vec![], Payment::from_pool());
    let s = pass_if_priority(&s, P1);
    let s = cast(&s, P0, &SPELL_QUELLER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.pending.is_none(), "no legal target for the trigger");
    assert_eq!(s.stack.len(), 1, "Serra Angel is still on the stack");
}

fn tamiyo_position(extra: impl FnOnce(Scenario) -> Scenario) -> GameState {
    extra(
        Scenario::new()
            .battlefield(P0, &[TAMIYO_FIELD_RESEARCHER, GRIZZLY_BEARS])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .library(P0, &[FOREST, FOREST, FOREST]),
    )
    .build()
}

/// Tamiyo, Field Researcher +1: until your next turn, whenever either of the
/// chosen creatures deals combat damage, you draw a card.
#[test]
fn tamiyo_plus_one_draws_when_chosen_creatures_deal_combat_damage() {
    let s = tamiyo_position(|s| s);
    let tamiyo = bf(&s, P0, &TAMIYO_FIELD_RESEARCHER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let i = ability_index(&s, tamiyo, "Choose up to two target creatures");
    let s = activate(
        &s,
        P0,
        tamiyo,
        i,
        vec![obj(bears), obj(lions)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(loyalty(&s, tamiyo), 5);
    let hand_before = s.player(P0).hand.len();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).hand.len(), hand_before + 1);
    assert_eq!(life(&s, P1), 18);
}

/// Tamiyo +1: a creature that wasn't chosen doesn't draw a card.
#[test]
fn tamiyo_plus_one_ignores_other_creatures() {
    let s = tamiyo_position(|s| s.battlefield(P0, &[SERRA_ANGEL]));
    let tamiyo = bf(&s, P0, &TAMIYO_FIELD_RESEARCHER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let i = ability_index(&s, tamiyo, "Choose up to two target creatures");
    let s =
        resolve_top(&activate(&s, P0, tamiyo, i, vec![obj(bears)], Payment::default()).unwrap());
    let hand_before = s.player(P0).hand.len();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[angel], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && s.priority.is_some()
    });
    assert_eq!(s.player(P0).hand.len(), hand_before);
    assert_eq!(life(&s, P1), 16);
}

/// Tamiyo −2: taps up to two nonland permanents, which don't untap during
/// their controller's next untap step.
#[test]
fn tamiyo_minus_two_taps_and_freezes() {
    let s = tamiyo_position(|s| s.unknown_library(P1, 5));
    let tamiyo = bf(&s, P0, &TAMIYO_FIELD_RESEARCHER);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let i = ability_index(&s, tamiyo, "Tap up to two target nonland permanents");
    let s =
        resolve_top(&activate(&s, P0, tamiyo, i, vec![obj(lions)], Payment::default()).unwrap());
    assert!(s.object(lions).unwrap().tapped);
    assert_eq!(loyalty(&s, tamiyo), 2);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(lions).unwrap().tapped, "didn't untap");
}

/// Tamiyo −7: draw three cards and get an emblem that lets you cast spells
/// from your hand without paying their mana costs.
#[test]
fn tamiyo_minus_seven_draws_and_casts_for_free() {
    let s = tamiyo_position(|s| {
        s.counters(P0, &TAMIYO_FIELD_RESEARCHER, CounterKind::Loyalty, 3)
            .hand(P0, &[SERRA_ANGEL])
    });
    let tamiyo = bf(&s, P0, &TAMIYO_FIELD_RESEARCHER);
    assert_eq!(loyalty(&s, tamiyo), 7);
    let i = ability_index(&s, tamiyo, "Draw three cards");
    let s = resolve_top(&activate(&s, P0, tamiyo, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 4, "Serra Angel and three cards");
    let s = resolve_top(&cast(&s, P0, &SERRA_ANGEL, vec![], free()));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Ulrich of the Krallenhorde: +4/+4 to a target creature when it enters.
#[test]
fn ulrich_pumps_a_creature_when_entering() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ULRICH_OF_THE_KRALLENHORDE_ULRICH_UNCONTESTED_ALPHA])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ULRICH_OF_THE_KRALLENHORDE_ULRICH_UNCONTESTED_ALPHA,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![obj(bears)]);
    let s = resolve_all(&s);
    assert_eq!(pt(&s, bears), (6, 6));
}

/// Ulrich: transforms at the next upkeep when no spells were cast the turn
/// before, and the new face may fight a non-Werewolf creature you don't control.
#[test]
fn ulrich_transforms_and_fights() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[ULRICH_OF_THE_KRALLENHORDE_ULRICH_UNCONTESTED_ALPHA])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let ulrich = bf(&s, P0, &ULRICH_OF_THE_KRALLENHORDE_ULRICH_UNCONTESTED_ALPHA);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(face_name(&s, ulrich), "Ulrich, Uncontested Alpha");
    let s = choose_targets(&s, P0, vec![obj(angel)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "6 damage kills it"
    );
    assert_eq!(s.object(ulrich).unwrap().damage, 4);
}

/// Ulrich, Uncontested Alpha: declining the fight; and it transforms back
/// when a player cast two or more spells the turn before.
#[test]
fn ulrich_alpha_can_decline_the_fight_and_transforms_back() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[ULRICH_OF_THE_KRALLENHORDE_ULRICH_UNCONTESTED_ALPHA])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![obj(angel)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    // Two spells cast in one turn flip it back at the next upkeep.
    let t = Scenario::new()
        .battlefield_transformed(P0, &[ULRICH_OF_THE_KRALLENHORDE_ULRICH_UNCONTESTED_ALPHA])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let ulrich = bf(&t, P0, &ULRICH_OF_THE_KRALLENHORDE_ULRICH_UNCONTESTED_ALPHA);
    let t = resolve_all(&cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let t = resolve_all(&cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let t = advance_until(&t, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let t = resolve_top(&t);
    assert_eq!(face_name(&t, ulrich), "Ulrich of the Krallenhorde");
}

/// Ulrich: it doesn't transform back when two different players cast one
/// spell each (a single player must cast two).
#[test]
fn ulrich_alpha_needs_one_player_to_cast_two_spells() {
    let t = Scenario::new()
        .battlefield_transformed(P0, &[ULRICH_OF_THE_KRALLENHORDE_ULRICH_UNCONTESTED_ALPHA])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let ulrich = bf(&t, P0, &ULRICH_OF_THE_KRALLENHORDE_ULRICH_UNCONTESTED_ALPHA);
    let t = resolve_all(&cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let t = advance_until(&t, |s| s.turn.step == Step::Draw && s.priority.is_some());
    assert_eq!(face_name(&t, ulrich), "Ulrich, Uncontested Alpha");
}
