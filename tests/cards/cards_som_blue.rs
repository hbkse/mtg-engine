//! Behaviour tests for the blue Scars of Mirrodin (SOM) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// P0's Argent Sphinx with `rings` Sol Rings and {U}{U} in the pool.
fn sphinx_position(rings: usize) -> GameState {
    let mut cards = vec![ARGENT_SPHINX];
    cards.extend(std::iter::repeat_n(SOL_RING, rings));
    Scenario::new()
        .battlefield(P0, &cards)
        .mana(P0, ManaType::Blue, 2)
        .build()
}

/// Argent Sphinx: "Metalcraft - {U}: Exile this creature. Return it to the
/// battlefield under your control at the beginning of the next end step.
/// Activate only if you control three or more artifacts."
#[test]
fn argent_sphinx_blinks_itself_with_metalcraft() {
    let s = sphinx_position(3);
    let sphinx = s.find_on_battlefield(P0, &ARGENT_SPHINX).unwrap();
    let i = ability_index(&s, sphinx, "Exile this creature");
    let s = resolve_top(&activate(&s, P0, sphinx, i, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &ARGENT_SPHINX).is_none(),
        "exiled"
    );
    let s = settle(&advance_until(&s, |s| s.turn.step == Step::End));
    assert!(s.find_on_battlefield(P0, &ARGENT_SPHINX).is_some(), "back");
}

/// Argent Sphinx: it can't be activated without metalcraft, and an
/// opponent's artifacts don't count.
#[test]
fn argent_sphinx_needs_three_of_your_artifacts() {
    let s = sphinx_position(2);
    let sphinx = s.find_on_battlefield(P0, &ARGENT_SPHINX).unwrap();
    let i = ability_index(&s, sphinx, "Exile this creature");
    assert!(activate(&s, P0, sphinx, i, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[ARGENT_SPHINX, SOL_RING, SOL_RING])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let sphinx = s.find_on_battlefield(P0, &ARGENT_SPHINX).unwrap();
    assert!(activate(&s, P0, sphinx, i, vec![], Payment::from_pool()).is_err());
}

/// Argent Sphinx ruling: it returns at the next end step no matter how many
/// artifacts you control then.
#[test]
fn argent_sphinx_returns_even_after_metalcraft_is_lost() {
    let s = Scenario::new()
        .battlefield(P0, &[ARGENT_SPHINX, SOL_RING, SOL_RING, SOL_RING])
        .hand(P0, &[SHATTER])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let sphinx = s.find_on_battlefield(P0, &ARGENT_SPHINX).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, sphinx, "Exile this creature");
    let s = resolve_top(&activate(&s, P0, sphinx, i, vec![], Payment::from_pool()).unwrap());
    // A Ring is destroyed before the end step: only two artifacts remain.
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHATTER,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    let s = settle(&advance_until(&s, |s| s.turn.step == Step::End));
    assert!(s.find_on_battlefield(P0, &ARGENT_SPHINX).is_some());
}

/// Bonds of Quicksilver: "Flash. Enchant creature. Enchanted creature
/// doesn't untap during its controller's untap step." A tapped creature
/// stays tapped through its controller's untap step; a bystander untaps.
#[test]
fn bonds_of_quicksilver_keeps_the_creature_tapped() {
    let s = Scenario::new()
        .step(Step::End)
        .hand(P0, &[BONDS_OF_QUICKSILVER])
        .battlefield_tapped(P1, &[HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BONDS_OF_QUICKSILVER,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(giant).unwrap().tapped);
    assert!(!s.object(angel).unwrap().tapped, "untapped normally");
}

/// Bonds of Quicksilver ruling: it may enchant an untapped creature (and
/// has flash, so it can be cast in the opponent's turn).
#[test]
fn bonds_of_quicksilver_can_enchant_an_untapped_creature() {
    let s = Scenario::new()
        .hand(P0, &[BONDS_OF_QUICKSILVER])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BONDS_OF_QUICKSILVER,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.object(giant).is_some());
    assert!(s.find_on_battlefield(P0, &BONDS_OF_QUICKSILVER).is_some());
}

/// Darkslick Drake: "When this creature dies, draw a card."
#[test]
fn darkslick_drake_draws_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[DARKSLICK_DRAKE])
        .hand(P1, &[MURDER])
        .library(P0, &[ISLAND, FOREST])
        .mana(P1, ManaType::Black, 3)
        .active_player(P1)
        .build();
    let drake = s.find_on_battlefield(P0, &DARKSLICK_DRAKE).unwrap();
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(drake)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &DARKSLICK_DRAKE).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Dissipation Field: "Whenever a permanent deals damage to you, return it
/// to its owner's hand." P1's Hill Giant attacks P0.
fn field_position() -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DISSIPATION_FIELD, MOUNTAIN])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let s = to_declare_attackers(&s);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P1, &[giant], P0);
    advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    })
}

#[test]
fn dissipation_field_returns_the_permanent_that_dealt_damage() {
    let s = field_position();
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 17);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

/// Dissipation Field: if the permanent left the battlefield before the
/// ability resolves, it isn't returned from its new zone (400.7).
#[test]
fn dissipation_field_does_nothing_if_the_permanent_is_gone() {
    let s = field_position();
    let s = act(&s, GameAction::pass(P1));
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let giant = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).is_some_and(|o| o.controller == P1))
        .unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::tap(&[mountain]),
    );
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_none());
}

/// Dissipation Field triggers for any damage by a permanent, including a
/// noncombat source, and not for a spell's damage.
#[test]
fn dissipation_field_ignores_spell_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[DISSIPATION_FIELD])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 17);
    assert!(s.stack.is_empty());
}

fn answer_discard(s: &GameState) -> GameState {
    // With exactly one card to discard the engine asks nothing.
    if s.pending.is_none() {
        return s.clone();
    }
    let hand = s.player(P0).hand.clone();
    choose(s, P0, hand[..1].to_vec())
}

/// Plated Seastrider: a 1/4 with no abilities.
#[test]
fn plated_seastrider_is_a_vanilla_one_four() {
    let s = Scenario::new()
        .battlefield(P0, &[PLATED_SEASTRIDER])
        .build();
    let id = s.find_on_battlefield(P0, &PLATED_SEASTRIDER).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(4)));
}

/// Grand Architect: "Other blue creatures you control get +1/+1."
/// Itself, non-blue creatures and the opponent's blue creatures don't.
#[test]
fn grand_architect_pumps_other_blue_creatures_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAND_ARCHITECT, PLATED_SEASTRIDER, GRIZZLY_BEARS])
        .battlefield(P1, &[PLATED_SEASTRIDER])
        .build();
    let architect = s.find_on_battlefield(P0, &GRAND_ARCHITECT).unwrap();
    let mine = s.find_on_battlefield(P0, &PLATED_SEASTRIDER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &PLATED_SEASTRIDER).unwrap();
    assert_eq!(s.power(architect), Some(1));
    assert_eq!(s.power(mine), Some(2));
    assert_eq!(s.power(bears), Some(2));
    assert_eq!(s.power(theirs), Some(1));
}

/// Grand Architect: "{U}: Target artifact creature becomes blue until end
/// of turn." Ruling: it loses its other colors but stays an artifact; being
/// blue, it then gets the +1/+1.
#[test]
fn grand_architect_turns_an_artifact_creature_blue() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAND_ARCHITECT, ORNITHOPTER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let architect = s.find_on_battlefield(P0, &GRAND_ARCHITECT).unwrap();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, architect, "becomes blue");
    assert!(
        activate(
            &s,
            P0,
            architect,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "not an artifact creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            architect,
            i,
            vec![Target::Object(thopter)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        s.characteristics(thopter).unwrap().colors,
        vec![Color::Blue]
    );
    assert!(
        s.characteristics(thopter)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
    assert_eq!(s.power(thopter), Some(1), "0/2 plus the anthem");
}

/// Grand Architect: "Tap an untapped blue creature you control: Add
/// {C}{C}. Spend this mana only to cast artifact spells or activate
/// abilities of artifacts." Ruling: any untapped blue creature, Grand
/// Architect itself included (even one that just arrived).
#[test]
fn grand_architect_mana_pays_for_artifact_spells_only() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAND_ARCHITECT])
        .hand(P0, &[SOL_RING, GRIZZLY_BEARS, RAUGRIN_CRYSTAL])
        .build();
    let architect = s.find_on_battlefield(P0, &GRAND_ARCHITECT).unwrap();
    let i = s
        .abilities_of(architect)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let tapped = activate(
        &s,
        P0,
        architect,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Tap(vec![architect])],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert!(tapped.object(architect).unwrap().tapped);
    assert!(
        try_cast(&tapped, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err(),
        "not an artifact spell"
    );
    let crystal = tapped.find_in_hand(P0, &RAUGRIN_CRYSTAL).unwrap();
    let cycling = ability_index(&tapped, crystal, "ycling");
    assert!(
        activate(&tapped, P0, crystal, cycling, vec![], Payment::from_pool()).is_err(),
        "an artifact card in hand isn't an artifact"
    );
    let s = cast(&tapped, P0, &SOL_RING, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// P1 casts `card` (P0 holds priority after P1 passes); P0 has Blue mana.
fn p1_casts(card: OracleId, p0_hand: &[OracleId], p0_cards: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, std::slice::from_ref(&card))
        .hand(P0, p0_hand)
        .battlefield(P0, p0_cards)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P1, ManaType::Green, 2)
        .mana(P1, ManaType::Colorless, 1)
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let s = cast(&s, P1, &card, vec![], Payment::from_pool());
    act(&s, GameAction::pass(P1))
}

/// Halt Order: "Counter target artifact spell. Draw a card." A nonartifact
/// spell isn't a legal target.
#[test]
fn halt_order_counters_an_artifact_spell_and_draws() {
    let s = p1_casts(SOL_RING, &[HALT_ORDER], &[]);
    let ring = spell_at(&s, 0);
    let c = cast(
        &s,
        P0,
        &HALT_ORDER,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    );
    let c = settle(&c);
    assert!(c.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(c.find_in_graveyard(P1, &SOL_RING).is_some(), "countered");
    assert_eq!(c.player(P0).hand.len(), 1, "drew");
    let bears = p1_casts(GRIZZLY_BEARS, &[HALT_ORDER], &[]);
    let spell = spell_at(&bears, 0);
    assert!(
        try_cast(
            &bears,
            P0,
            &HALT_ORDER,
            vec![Target::Object(spell)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Stoic Rebuttal: "Counter target spell." Metalcraft: costs {1} less if
/// you control three or more artifacts (checked as you cast it).
#[test]
fn stoic_rebuttal_costs_one_less_with_metalcraft() {
    let build = |rings: usize| {
        let mut mine = vec![];
        mine.extend(std::iter::repeat_n(SOL_RING, rings));
        Scenario::new()
            .active_player(P1)
            .hand(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[STOIC_REBUTTAL])
            .battlefield(P0, &mine)
            .mana(P0, ManaType::Blue, 2)
            .mana(P1, ManaType::Green, 2)
            .mana(P1, ManaType::Colorless, 1)
            .build()
    };
    let go = |s: &GameState| {
        let s = cast(s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let s = act(&s, GameAction::pass(P1));
        let spell = spell_at(&s, 0);
        try_cast(
            &s,
            P0,
            &STOIC_REBUTTAL,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        )
    };
    let with = go(&build(3)).expect("{U}{U} with metalcraft");
    let with = settle(&with);
    assert!(
        with.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "countered"
    );
    assert!(go(&build(2)).is_err(), "{{1}}{{U}}{{U}} without metalcraft");
}

/// Inexorable Tide: "Whenever you cast a spell, proliferate." Choosing
/// nothing adds nothing; it resolves before the spell.
#[test]
fn inexorable_tide_proliferates_when_you_cast_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[INEXORABLE_TIDE, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cast_s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(cast_s.stack.len(), 2, "trigger above the spell");
    let resolved = resolve_top(&cast_s);
    assert!(matches!(
        resolved.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Proliferate { .. },
            ..
        })
    ));
    assert_eq!(resolved.player(P1).life, 20, "the spell hasn't resolved");
    let yes = choose_targets(&resolved, P0, vec![Target::Object(bears)]);
    assert_eq!(
        yes.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    let no = choose_targets(&resolved, P0, vec![]);
    assert_eq!(
        no.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Lumengrid Drake: "Metalcraft - When this creature enters, if you control
/// three or more artifacts, return target creature to its owner's hand."
#[test]
fn lumengrid_drake_bounces_a_creature_with_metalcraft() {
    let s = Scenario::new()
        .hand(P0, &[LUMENGRID_DRAKE])
        .battlefield(P0, &[SOL_RING, SOL_RING, SOL_RING])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LUMENGRID_DRAKE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

/// Lumengrid Drake ruling: the ability is mandatory; with no other
/// creature, the Drake must target itself. Without metalcraft it doesn't
/// trigger at all.
#[test]
fn lumengrid_drake_targets_itself_if_alone_and_needs_metalcraft() {
    let s = Scenario::new()
        .hand(P0, &[LUMENGRID_DRAKE])
        .battlefield(P0, &[SOL_RING, SOL_RING, SOL_RING])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LUMENGRID_DRAKE,
        vec![],
        Payment::from_pool(),
    ));
    let drake = s.find_on_battlefield(P0, &LUMENGRID_DRAKE).unwrap();
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(drake)]));
    assert!(
        s.find_in_hand(P0, &LUMENGRID_DRAKE).is_some(),
        "bounced itself"
    );
    let s = Scenario::new()
        .hand(P0, &[LUMENGRID_DRAKE])
        .battlefield(P0, &[SOL_RING, SOL_RING])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LUMENGRID_DRAKE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none() && s.stack.is_empty(), "no trigger");
}

/// Neurok Invisimancer: "This creature can't be blocked. When this creature
/// enters, target creature can't be blocked this turn."
#[test]
fn neurok_invisimancer_makes_a_creature_unblockable() {
    let s = Scenario::new()
        .hand(P0, &[NEUROK_INVISIMANCER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.cant_be_blocked(bears));
    let s = resolve_top(&cast(
        &s,
        P0,
        &NEUROK_INVISIMANCER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let neurok = s.find_on_battlefield(P0, &NEUROK_INVISIMANCER).unwrap();
    assert!(s.cant_be_blocked(bears));
    assert!(s.cant_be_blocked(neurok));
}

/// Quicksilver Gargantuan: "You may have this creature enter as a copy of
/// any creature on the battlefield, except it's 7/7." Rulings: it copies
/// everything else, and may copy nothing.
#[test]
fn quicksilver_gargantuan_copies_a_creature_as_a_seven_seven() {
    let s = Scenario::new()
        .hand(P0, &[QUICKSILVER_GARGANTUAN])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUICKSILVER_GARGANTUAN,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::EnterAsCopy { .. })));
    let copied = choose(&s, P0, vec![angel]);
    let copy = copied.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(
        (copied.power(copy), copied.toughness(copy)),
        (Some(7), Some(7))
    );
    assert!(copied.has_keyword(copy, Keyword::Flying));
    assert!(copied.has_keyword(copy, Keyword::Vigilance));
    let plain = choose(&s, P0, vec![]);
    let g = plain
        .find_on_battlefield(P0, &QUICKSILVER_GARGANTUAN)
        .unwrap();
    assert_eq!((plain.power(g), plain.toughness(g)), (Some(7), Some(7)));
}

/// Riddlesmith: "Whenever you cast an artifact spell, you may draw a card.
/// If you do, discard a card." Declining does nothing.
#[test]
fn riddlesmith_loots_on_artifact_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[RIDDLESMITH])
        .hand(P0, &[SOL_RING])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let cast_s = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    let yes = option(&resolve_top(&cast_s), P0, 1);
    let yes = settle(&answer_discard(&yes));
    assert_eq!(yes.player(P0).hand.len(), 0, "drew then discarded");
    assert_eq!(yes.player(P0).graveyard.len(), 1);
    assert_eq!(yes.player(P0).library.len(), 1);
    let no = settle(&option(&resolve_top(&cast_s), P0, 0));
    assert_eq!(no.player(P0).library.len(), 2);
}

/// Scrapdiver Serpent: "This creature can't be blocked as long as
/// defending player controls an artifact."
#[test]
fn scrapdiver_serpent_is_unblockable_against_artifacts() {
    let with = Scenario::new()
        .battlefield(P0, &[SCRAPDIVER_SERPENT])
        .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING])
        .build();
    let serpent = with.find_on_battlefield(P0, &SCRAPDIVER_SERPENT).unwrap();
    let bears = with.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(with.cant_be_blocked_by(serpent, bears));
    let without = Scenario::new()
        .battlefield(P0, &[SCRAPDIVER_SERPENT, SOL_RING])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let serpent = without
        .find_on_battlefield(P0, &SCRAPDIVER_SERPENT)
        .unwrap();
    let bears = without.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(!without.cant_be_blocked_by(serpent, bears), "own artifact");
}

/// Scrapdiver Serpent ruling: it matters only as blockers are declared; a
/// creature that became blocked stays blocked.
#[test]
fn scrapdiver_serpent_blocked_stays_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[SCRAPDIVER_SERPENT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let serpent = s.find_on_battlefield(P0, &SCRAPDIVER_SERPENT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[serpent], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, bears, serpent);
    assert!(s.object(serpent).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 20, "it was blocked: no damage to P1");
}

/// Screeching Silcaw: "Metalcraft - Whenever this creature deals combat
/// damage to a player, if you control three or more artifacts, that player
/// mills four cards."
#[test]
fn screeching_silcaw_mills_four_with_metalcraft() {
    let build = |rings: usize| {
        let mut mine = vec![SCREECHING_SILCAW];
        mine.extend(std::iter::repeat_n(SOL_RING, rings));
        Scenario::new()
            .battlefield(P0, &mine)
            .unknown_library(P1, 6)
            .build()
    };
    let s = build(3);
    let silcaw = s.find_on_battlefield(P0, &SCREECHING_SILCAW).unwrap();
    let s = settle(&hit_unblocked(&s, silcaw));
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.player(P1).life, 19);
    let s = build(2);
    let silcaw = s.find_on_battlefield(P0, &SCREECHING_SILCAW).unwrap();
    let s = settle(&hit_unblocked(&s, silcaw));
    assert_eq!(s.player(P1).library.len(), 6);
}

/// Shape Anew: "The controller of target artifact sacrifices it, then
/// reveals cards from the top of their library until they reveal an
/// artifact card. That player puts that card onto the battlefield, then
/// shuffles all other cards revealed this way into their library."
#[test]
fn shape_anew_replaces_an_artifact_with_the_next_one() {
    let s = Scenario::new()
        .hand(P0, &[SHAPE_ANEW])
        .battlefield(P1, &[SOL_RING])
        .library(P1, &[GRIZZLY_BEARS, ISLAND, ORNITHOPTER, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SHAPE_ANEW,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(
        s.find_on_battlefield(P1, &ORNITHOPTER).is_some(),
        "P1 controls it"
    );
    assert_eq!(
        s.player(P1).library.len(),
        3,
        "the revealed rest is shuffled back"
    );
}

/// Shape Anew ruling: with no artifact card in the library, everything is
/// revealed and shuffled, and the artifact stays sacrificed.
#[test]
fn shape_anew_without_an_artifact_in_the_library() {
    let s = Scenario::new()
        .hand(P0, &[SHAPE_ANEW])
        .battlefield(P1, &[SOL_RING])
        .library(P1, &[GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SHAPE_ANEW,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert_eq!(s.player(P1).library.len(), 2);
}

/// Sky-Eel School: "When this creature enters, draw a card, then discard a
/// card."
#[test]
fn sky_eel_school_loots_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[SKY_EEL_SCHOOL])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &SKY_EEL_SCHOOL, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = settle(&answer_discard(&s));
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Trinket Mage: "you may search your library for an artifact card with
/// mana value 1 or less". A mana value 3 artifact isn't found; declining
/// leaves the library alone.
#[test]
fn trinket_mage_fetches_a_cheap_artifact() {
    let s = Scenario::new()
        .hand(P0, &[TRINKET_MAGE])
        .library(P0, &[FOREST, LOXODON_WARHAMMER, SOL_RING])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let cast_s = resolve_top(&cast(&s, P0, &TRINKET_MAGE, vec![], Payment::from_pool()));
    let cast_s = resolve_top(&cast_s);
    let yes = option(&cast_s, P0, 1);
    let ring = find_in_library(&yes, P0, &SOL_RING).unwrap();
    let hammer = find_in_library(&yes, P0, &LOXODON_WARHAMMER).unwrap();
    assert!(
        apply(
            &yes,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![hammer]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 3 isn't offered"
    );
    let yes = choose(&yes, P0, vec![ring]);
    assert!(yes.find_in_hand(P0, &SOL_RING).is_some());
    let no = option(&cast_s, P0, 0);
    assert_eq!(no.player(P0).library.len(), 3);
}

/// Vault Skyward: "Target creature gains flying until end of turn. Untap
/// it."
#[test]
fn vault_skyward_gives_flying_and_untaps() {
    let s = Scenario::new()
        .hand(P0, &[VAULT_SKYWARD])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VAULT_SKYWARD,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(!s.object(bears).unwrap().tapped);
}

/// Vedalken Certarch: "Metalcraft - {T}: Tap target artifact, creature, or
/// land. Activate only if you control three or more artifacts."
#[test]
fn vedalken_certarch_taps_things_only_with_metalcraft() {
    let build = |rings: usize| {
        let mut mine = vec![VEDALKEN_CERTARCH];
        mine.extend(std::iter::repeat_n(SOL_RING, rings));
        Scenario::new()
            .battlefield(P0, &mine)
            .battlefield(P1, &[HILL_GIANT, ISLAND, SERRA_ANGEL])
            .build()
    };
    let s = build(3);
    let certarch = s.find_on_battlefield(P0, &VEDALKEN_CERTARCH).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, certarch, "Tap target");
    let tapped = resolve_top(
        &activate(
            &s,
            P0,
            certarch,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(tapped.object(giant).unwrap().tapped);
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(
        activate(
            &s,
            P0,
            certarch,
            i,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_ok()
    );
    let s = build(2);
    let certarch = s.find_on_battlefield(P0, &VEDALKEN_CERTARCH).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        activate(
            &s,
            P0,
            certarch,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Volition Reins: "You control enchanted permanent. When this Aura enters,
/// if enchanted permanent is tapped, untap it." Rulings: it may enchant an
/// untapped permanent (no trigger then); control of attachments doesn't
/// change.
#[test]
fn volition_reins_steals_a_permanent_and_untaps_it() {
    let s = Scenario::new()
        .hand(P0, &[VOLITION_REINS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .attached(P1, &LEONIN_SCIMITAR, P1, &HILL_GIANT)
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let c = cast(
        &s,
        P0,
        &VOLITION_REINS,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let c = settle(&c);
    let giant_now = c.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(!c.object(giant_now).unwrap().tapped, "untapped");
    let scimitar = c.find_on_battlefield(P1, &LEONIN_SCIMITAR).unwrap();
    assert_eq!(c.object(scimitar).unwrap().controller, P1);
    let c = resolve_top(&cast(
        &s,
        P0,
        &VOLITION_REINS,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(c.stack.is_empty(), "an untapped permanent: no trigger");
    assert!(c.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}
