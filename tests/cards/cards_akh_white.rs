//! Behaviour tests for the white Amonkhet (AKH) cards, each checked against
//! its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves everything on the stack, stopping at a pending decision.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn refuses_targets(s: &GameState, player: PlayerId, target: ObjectId) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player,
            targets: vec![Target::Object(target)],
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Embalms the card in `player`'s graveyard and resolves the ability.
fn embalm(s: &GameState, player: PlayerId, card: &OracleId) -> GameState {
    let id = s.find_in_graveyard(player, card).unwrap();
    let i = ability_index(s, id, "Embalm");
    resolve_top(&activate(s, player, id, i, vec![], Payment::from_pool()).unwrap())
}

/// The token of the given name `player` controls.
fn token_named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.permanents()
        .find(|o| o.controller == player && o.card.name == name && o.card.is_token)
        .map(|o| o.id)
        .unwrap_or_else(|| panic!("no {name} token"))
}

// ----- Angel of Sanctions ------------------------------------------------------------------

/// Angel of Sanctions: "When this creature enters, you may exile target
/// nonland permanent an opponent controls until this creature leaves the
/// battlefield." Lands and your own permanents aren't legal targets; the
/// exiled card returns when the Angel leaves.
#[test]
fn angel_of_sanctions_exiles_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[ANGEL_OF_SANCTIONS, MURDER])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGEL_OF_SANCTIONS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(refuses_targets(&s, P0, forest), "a land");
    assert!(refuses_targets(&s, P0, cub), "your own permanent");
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
    );

    // The Angel dies: the card comes back under its owner's control.
    let angel = s.find_on_battlefield(P0, &ANGEL_OF_SANCTIONS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &ANGEL_OF_SANCTIONS).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn angel_of_sanctions_may_decline() {
    let s = Scenario::new()
        .hand(P0, &[ANGEL_OF_SANCTIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGEL_OF_SANCTIONS,
        vec![],
        Payment::from_pool(),
    ));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Angel of Sanctions' ruling: if it leaves the battlefield before its
/// triggered ability resolves, the target isn't exiled.
#[test]
fn angel_of_sanctions_gone_before_the_trigger_resolves_exiles_nothing() {
    let s = Scenario::new()
        .hand(P0, &[ANGEL_OF_SANCTIONS, MURDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGEL_OF_SANCTIONS,
        vec![],
        Payment::from_pool(),
    ));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let angel = s.find_on_battlefield(P0, &ANGEL_OF_SANCTIONS).unwrap();
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &ANGEL_OF_SANCTIONS).is_some());
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "the Bears are never exiled for good"
    );
}

/// Embalm {5}{W}: the token is a white Zombie Angel with no mana cost, and
/// its copied enters trigger works.
#[test]
fn angel_of_sanctions_embalm_token_exiles_too() {
    let s = Scenario::new()
        .graveyard(P0, &[ANGEL_OF_SANCTIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = embalm(&s, P0, &ANGEL_OF_SANCTIONS);
    assert!(s.find_in_graveyard(P0, &ANGEL_OF_SANCTIONS).is_none());
    let token = token_named(&s, P0, "Angel of Sanctions");
    let c = s.characteristics(token).unwrap();
    assert!(c.has_subtype("Zombie") && c.has_subtype("Angel"));
    assert_eq!(c.colors, vec![Color::White]);
    assert!(c.mana_cost.is_none());
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

// ----- Anointed Procession -----------------------------------------------------------------

/// Anointed Procession: "If an effect would create one or more tokens under
/// your control, it creates twice that many of those tokens instead." Not
/// for the opponent's tokens.
#[test]
fn anointed_procession_doubles_only_your_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[ANOINTED_PROCESSION, BEAR_CUB])
        .hand(P0, &[CARTOUCHE_OF_SOLIDARITY])
        .mana(P0, ManaType::White, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &CARTOUCHE_OF_SOLIDARITY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Warrior Token"), 2);

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ANOINTED_PROCESSION])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[CARTOUCHE_OF_SOLIDARITY])
        .mana(P1, ManaType::White, 1)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P1,
        &CARTOUCHE_OF_SOLIDARITY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P1, "Warrior Token"), 1);
}

/// Ruling: two Processions make four times as many.
#[test]
fn anointed_procession_stacks() {
    let s = Scenario::new()
        .battlefield(P0, &[ANOINTED_PROCESSION, ANOINTED_PROCESSION, BEAR_CUB])
        .hand(P0, &[CARTOUCHE_OF_SOLIDARITY])
        .mana(P0, ManaType::White, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &CARTOUCHE_OF_SOLIDARITY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Warrior Token"), 4);
}

// ----- Anointer Priest ---------------------------------------------------------------------

/// Anointer Priest: "Whenever a creature token you control enters, you gain
/// 1 life." Not for a nontoken creature, nor the opponent's token. An
/// embalmed Priest triggers on itself (ruling).
#[test]
fn anointer_priest_gains_life_for_your_creature_tokens_only() {
    let s = Scenario::new()
        .battlefield(P0, &[ANOINTER_PRIEST, BEAR_CUB])
        .hand(P0, &[CARTOUCHE_OF_SOLIDARITY, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &CARTOUCHE_OF_SOLIDARITY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 21);
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 21, "a nontoken creature");

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ANOINTER_PRIEST])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[CARTOUCHE_OF_SOLIDARITY])
        .mana(P1, ManaType::White, 1)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P1,
        &CARTOUCHE_OF_SOLIDARITY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20, "an opponent's token");
}

#[test]
fn anointer_priest_embalm_token_triggers_on_itself() {
    let s = Scenario::new()
        .graveyard(P0, &[ANOINTER_PRIEST])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = settle(&embalm(&s, P0, &ANOINTER_PRIEST));
    assert_eq!(count_named(&s, P0, "Anointer Priest"), 1);
    assert_eq!(s.player(P0).life, 21);
}

// ----- Binding Mummy -----------------------------------------------------------------------

/// Binding Mummy: "Whenever another Zombie you control enters, you may tap
/// target artifact or creature." Not for itself, a non-Zombie or an
/// opponent's Zombie.
#[test]
fn binding_mummy_taps_when_another_zombie_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[BINDING_MUMMY])
        .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING])
        .hand(P0, &[THOSE_WHO_SERVE, BEAR_CUB])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    // A non-Zombie creature doesn't trigger it.
    let s1 = settle(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s1.pending.is_none() && s1.stack.is_empty());

    let s = resolve_top(&cast(
        &s,
        P0,
        &THOSE_WHO_SERVE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    let s = option(&s, P0, 1);
    assert!(s.object(ring).unwrap().tapped);
    assert!(!s.object(bears).unwrap().tapped);
}

#[test]
fn binding_mummy_may_decline_and_ignores_itself_and_opponents_zombies() {
    let s = Scenario::new()
        .battlefield(P0, &[BINDING_MUMMY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[THOSE_WHO_SERVE])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THOSE_WHO_SERVE,
        vec![],
        Payment::from_pool(),
    ));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let s = option(&s, P0, 0);
    assert!(!s.object(bears).unwrap().tapped);

    // It doesn't trigger for itself entering.
    let s = Scenario::new()
        .hand(P0, &[BINDING_MUMMY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = settle(&cast(&s, P0, &BINDING_MUMMY, vec![], Payment::from_pool()));
    assert!(s.pending.is_none() && s.stack.is_empty());

    // An opponent's Zombie entering doesn't trigger it either.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BINDING_MUMMY])
        .hand(P1, &[THOSE_WHO_SERVE])
        .mana(P1, ManaType::White, 3)
        .build();
    let s = settle(&cast(
        &s,
        P1,
        &THOSE_WHO_SERVE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none() && s.stack.is_empty());
}

// ----- Cartouche of Solidarity -------------------------------------------------------------

/// Cartouche of Solidarity: "Enchant creature you control. When this Aura
/// enters, create a 1/1 white Warrior creature token with vigilance.
/// Enchanted creature gets +1/+1 and has first strike."
#[test]
fn cartouche_of_solidarity_buffs_and_makes_a_warrior() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[CARTOUCHE_OF_SOLIDARITY])
        .mana(P0, ManaType::White, 1)
        .build();
    // Only a creature you control can be enchanted.
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CARTOUCHE_OF_SOLIDARITY,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &CARTOUCHE_OF_SOLIDARITY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    let warrior = token_named(&s, P0, "Warrior Token");
    assert_eq!((s.power(warrior), s.toughness(warrior)), (Some(1), Some(1)));
    assert!(s.has_keyword(warrior, Keyword::Vigilance));
    assert!(
        s.characteristics(s.find_on_battlefield(P0, &CARTOUCHE_OF_SOLIDARITY).unwrap())
            .unwrap()
            .has_subtype("Cartouche")
    );
}

// ----- Cast Out ----------------------------------------------------------------------------

/// Cast Out: "Flash. When this enchantment enters, exile target nonland
/// permanent an opponent controls until this enchantment leaves the
/// battlefield."
#[test]
fn cast_out_exiles_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[CAST_OUT, DISENCHANT])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &CAST_OUT, vec![], Payment::from_pool()));
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(refuses_targets(&s, P0, forest), "a land");
    assert!(refuses_targets(&s, P0, cub), "your own permanent");
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let out = s.find_on_battlefield(P0, &CAST_OUT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(out)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn cast_out_has_flash_and_cycles() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[CAST_OUT])
        .mana(P0, ManaType::White, 4)
        .build();
    // Flash: castable on the opponent's turn once they pass priority.
    let s = act(&s, GameAction::pass(P1));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &CAST_OUT, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());

    let s = Scenario::new()
        .hand(P0, &[CAST_OUT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let card = s.find_in_hand(P0, &CAST_OUT).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &CAST_OUT).is_some());
}

// ----- Compulsory Rest ---------------------------------------------------------------------

/// Compulsory Rest: "Enchanted creature can't attack or block."
#[test]
fn compulsory_rest_stops_attacking_and_blocking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .active_player(P1)
        .attached(P0, &COMPULSORY_REST, P1, &GRIZZLY_BEARS)
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P1,
                vec![AttackDeclaration {
                    attacker: bears,
                    target: AttackTarget::Player(P0),
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let _ = attack(&s, P1, &[lions], P0);
}

#[test]
fn compulsory_rest_enchanted_creature_cannot_block() {
    let s = Scenario::new()
        .attached(P1, &COMPULSORY_REST, P1, &GRIZZLY_BEARS)
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[lions], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: lions
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// "Enchanted creature has '{2}, Sacrifice this creature: You gain 2
/// life.'": its controller, not the Aura's, may activate it.
#[test]
fn compulsory_rest_gives_the_creature_a_sacrifice_ability() {
    let build = |active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .attached(P0, &COMPULSORY_REST, P1, &GRIZZLY_BEARS)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Colorless, 2)
            .mana(P1, ManaType::Colorless, 2)
            .build()
    };
    let s = build(P0);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, bears, "Sacrifice this creature");
    assert!(activate(&s, P0, bears, i, vec![], Payment::from_pool()).is_err());
    let s = build(P1);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&activate(&s, P1, bears, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 22);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

// ----- Djeru's Resolve ---------------------------------------------------------------------

/// Djeru's Resolve: "Untap target creature. Prevent all damage that would
/// be dealt to it this turn." (It can target an untapped creature too.)
#[test]
fn djerus_resolve_untaps_and_prevents_damage() {
    let s = Scenario::new()
        .hand(P0, &[DJERUS_RESOLVE, LIGHTNING_BOLT])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DJERUS_RESOLVE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(!s.object(bears).unwrap().tapped);
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn djerus_resolve_on_an_untapped_creature_still_prevents() {
    let s = Scenario::new()
        .hand(P0, &[DJERUS_RESOLVE, LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DJERUS_RESOLVE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // Only that creature: the player still takes damage.
    let s = Scenario::new()
        .hand(P0, &[DJERUS_RESOLVE, LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DJERUS_RESOLVE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn djerus_resolve_cycles() {
    let s = Scenario::new()
        .hand(P0, &[DJERUS_RESOLVE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &DJERUS_RESOLVE).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Fan Bearer --------------------------------------------------------------------------

/// Fan Bearer: "{2}, {T}: Tap target creature."
#[test]
fn fan_bearer_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[FAN_BEARER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let fan = s.find_on_battlefield(P0, &FAN_BEARER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, fan, "Tap target creature");
    let s = settle(
        &activate(
            &s,
            P0,
            fan,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
    assert!(s.object(fan).unwrap().tapped);
    // It is tapped now: it can't pay {T} again.
    assert!(
        activate(
            &s,
            P0,
            fan,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Forsake the Worldly -----------------------------------------------------------------

/// Forsake the Worldly: "Exile target artifact or enchantment."
#[test]
fn forsake_the_worldly_exiles_an_artifact_or_enchantment_only() {
    let s = Scenario::new()
        .hand(P0, &[FORSAKE_THE_WORLDLY, FORSAKE_THE_WORLDLY])
        .battlefield(P1, &[SOL_RING, GLORIOUS_ANTHEM, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 6)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FORSAKE_THE_WORLDLY,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let anthem = s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &FORSAKE_THE_WORLDLY,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    let s = settle(&cast(
        &s,
        P0,
        &FORSAKE_THE_WORLDLY,
        vec![Target::Object(anthem)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_none());
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_none(), "exiled");
}

#[test]
fn forsake_the_worldly_cycles() {
    let s = Scenario::new()
        .hand(P0, &[FORSAKE_THE_WORLDLY])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &FORSAKE_THE_WORLDLY).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Gideon of the Trials ----------------------------------------------------------------

fn loyalty(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

/// Gideon of the Trials +1: "Until your next turn, prevent all damage
/// target permanent would deal." It outlasts the opponent's turn and ends
/// as yours begins.
#[test]
fn gideon_of_the_trials_plus_one_prevents_a_permanents_damage_until_your_next_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEON_OF_THE_TRIALS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let gideon = s.find_on_battlefield(P0, &GIDEON_OF_THE_TRIALS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, gideon, "Until your next turn");
    let s = settle(
        &activate(
            &s,
            P0,
            gideon,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(loyalty(&s, gideon), 4);
    // The opponent's turn: the Bears' damage is prevented.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P0).life, 20);
    // After my next turn begins the effect has ended: damage goes through.
    let s = advance_until(&s, |s| {
        s.turn.number == 4 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P0).life, 18);
}

/// Gideon of the Trials 0: becomes a 4/4 Human Soldier creature with
/// indestructible that's still a planeswalker, and damage to him is
/// prevented.
#[test]
fn gideon_of_the_trials_becomes_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEON_OF_THE_TRIALS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let gideon = s.find_on_battlefield(P0, &GIDEON_OF_THE_TRIALS).unwrap();
    assert!(!s.is_creature(gideon));
    let i = ability_index(&s, gideon, "becomes a 4/4");
    let s = settle(&activate(&s, P0, gideon, i, vec![], Payment::default()).unwrap());
    assert!(s.is_creature(gideon));
    assert_eq!((s.power(gideon), s.toughness(gideon)), (Some(4), Some(4)));
    assert!(s.has_keyword(gideon, Keyword::Indestructible));
    let c = s.characteristics(gideon).unwrap();
    assert!(c.has_subtype("Human") && c.has_subtype("Soldier") && c.has_subtype("Gideon"));
    assert!(c.types.contains(&CardType::Planeswalker));
    // Damage dealt to him this turn is prevented (loyalty stays).
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(gideon)],
        Payment::from_pool(),
    ));
    assert_eq!(loyalty(&s, gideon), 3);
    assert!(s.find_on_battlefield(P0, &GIDEON_OF_THE_TRIALS).is_some());
}

/// Gideon of the Trials 0 (emblem): "As long as you control a Gideon
/// planeswalker, you can't lose the game and your opponents can't win the
/// game." The emblem stays after Gideon leaves, but it protects only while
/// a Gideon is around.
#[test]
fn gideon_of_the_trials_emblem_protects_only_while_you_control_a_gideon() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEON_OF_THE_TRIALS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .life(P0, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let gideon = s.find_on_battlefield(P0, &GIDEON_OF_THE_TRIALS).unwrap();
    let i = ability_index(&s, gideon, "emblem");
    let s = settle(&activate(&s, P0, gideon, i, vec![], Payment::default()).unwrap());
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 0);
    assert_eq!(s.status, GameStatus::InProgress, "can't lose");
    // Gideon (loyalty 3) dies: the emblem no longer holds back the loss.
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(gideon)],
        Payment::from_pool(),
    ));
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P1) });
}

// ----- Gideon's Intervention ---------------------------------------------------------------

/// Gideon's Intervention: "Your opponents can't cast spells with the
/// chosen name. Prevent all damage that would be dealt to you and
/// permanents you control by sources with the chosen name."
#[test]
fn gideons_intervention_stops_casting_and_prevents_damage_to_you_and_your_permanents() {
    let s = Scenario::new()
        .hand(P0, &[GIDEONS_INTERVENTION, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(&s, P0, &GIDEONS_INTERVENTION, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = name(&s, P0, "Lightning Bolt");
    let s = settle(&s);
    // Damage to you and to your permanents by a source with that name.
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // Damage to the opponent isn't prevented, and opponents can't cast it.
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn gideons_intervention_prevents_a_named_creatures_combat_damage() {
    // Choose "Grizzly Bears": the Bears deal no damage to the player or to
    // a creature blocking them; the Lions still do.
    let run = |attacker: OracleId, blocked: bool| {
        let s = Scenario::new()
            .hand(P0, &[GIDEONS_INTERVENTION])
            .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
            .battlefield(P0, &[BEAR_CUB])
            .mana(P0, ManaType::White, 4)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &GIDEONS_INTERVENTION,
            vec![],
            Payment::from_pool(),
        ));
        let s = settle(&name(&s, P0, "Grizzly Bears"));
        let attacker_id = s.find_on_battlefield(P1, &attacker).unwrap();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = advance_until(&s, |s| {
            s.turn.number == 2 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P1, &[attacker_id], P0);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let s = if blocked {
            block(&s, P0, cub, attacker_id)
        } else {
            s
        };
        advance_until(&s, |s| s.turn.step == Step::End)
    };
    assert_eq!(run(GRIZZLY_BEARS, false).player(P0).life, 20);
    assert_eq!(run(SAVANNAH_LIONS, false).player(P0).life, 18);
    let s = run(GRIZZLY_BEARS, true);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some(), "no damage");
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let s = run(SAVANNAH_LIONS, true);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

// ----- Impeccable Timing -------------------------------------------------------------------

/// Impeccable Timing: 3 damage to target attacking or blocking creature.
#[test]
fn impeccable_timing_hits_attackers_and_blockers_only() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P0, &[IMPECCABLE_TIMING])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    assert!(
        try_cast(
            &s,
            P0,
            &IMPECCABLE_TIMING,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &IMPECCABLE_TIMING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn impeccable_timing_hits_a_blocker() {
    let s = Scenario::new()
        .hand(P0, &[IMPECCABLE_TIMING])
        .battlefield(P0, &[BEAR_CUB, PLAINS, PLAINS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bears, cub);
    let s = settle(&cast(
        &s,
        P0,
        &IMPECCABLE_TIMING,
        vec![Target::Object(bears)],
        Payment::tap(&s.find_all_on_battlefield(P0, &PLAINS)),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

// ----- In Oketra's Name --------------------------------------------------------------------

/// In Oketra's Name: Zombies you control get +2/+1, other creatures you
/// control +1/+1, until end of turn. Locked in on resolution (ruling).
#[test]
fn in_oketras_name_pumps_zombies_more_and_locks_in_the_set() {
    let s = Scenario::new()
        .hand(P0, &[IN_OKETRAS_NAME, BEAR_CUB])
        .battlefield(P0, &[THOSE_WHO_SERVE, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let zombie = s.find_on_battlefield(P0, &THOSE_WHO_SERVE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &IN_OKETRAS_NAME,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(zombie), s.toughness(zombie)), (Some(4), Some(5)));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(2), Some(1)));
    let s = settle(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(2), Some(2)));
}

// ----- Oketra the True ---------------------------------------------------------------------

/// Oketra the True: double strike, indestructible; can't attack or block
/// unless you control at least three other creatures.
#[test]
fn oketra_the_true_needs_three_other_creatures_to_attack() {
    let declare = |s: &GameState, oketra: ObjectId| {
        apply(
            s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: oketra,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OKETRA_THE_TRUE, BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS, SAVANNAH_LIONS, SAVANNAH_LIONS])
        .build();
    let oketra = s.find_on_battlefield(P0, &OKETRA_THE_TRUE).unwrap();
    assert!(s.has_keyword(oketra, Keyword::DoubleStrike));
    assert!(s.has_keyword(oketra, Keyword::Indestructible));
    assert!(declare(&s, oketra).is_err(), "two other creatures");

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[OKETRA_THE_TRUE, BEAR_CUB, GRIZZLY_BEARS, SAVANNAH_LIONS],
        )
        .build();
    let oketra = s.find_on_battlefield(P0, &OKETRA_THE_TRUE).unwrap();
    assert!(declare(&s, oketra).is_ok());
}

#[test]
fn oketra_the_true_needs_three_other_creatures_to_block() {
    let blocked = |others: &[OracleId]| {
        let mut p1 = vec![OKETRA_THE_TRUE];
        p1.extend_from_slice(others);
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &p1)
            .build();
        let attacker = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let oketra = s.find_on_battlefield(P1, &OKETRA_THE_TRUE).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[attacker], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: oketra,
                    attacker,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocked(&[BEAR_CUB, SAVANNAH_LIONS]).is_err());
    assert!(blocked(&[BEAR_CUB, SAVANNAH_LIONS, SAVANNAH_LIONS]).is_ok());
}

/// Ruling: once attacking, Oketra stays in combat though the number of other
/// creatures drops below three.
#[test]
fn oketra_the_true_stays_attacking_when_the_count_drops() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P0, &[MURDER])
        .battlefield(
            P0,
            &[OKETRA_THE_TRUE, BEAR_CUB, GRIZZLY_BEARS, SAVANNAH_LIONS],
        )
        .mana(P0, ManaType::Black, 3)
        .build();
    let oketra = s.find_on_battlefield(P0, &OKETRA_THE_TRUE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[oketra], P1);
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.object(oketra).unwrap().is_attacking());
}

/// "{3}{W}: Create a 1/1 white Warrior creature token with vigilance."
#[test]
fn oketra_the_true_makes_warriors() {
    let s = Scenario::new()
        .battlefield(P0, &[OKETRA_THE_TRUE])
        .mana(P0, ManaType::White, 4)
        .build();
    let oketra = s.find_on_battlefield(P0, &OKETRA_THE_TRUE).unwrap();
    let i = ability_index(&s, oketra, "Warrior");
    let s = settle(&activate(&s, P0, oketra, i, vec![], Payment::from_pool()).unwrap());
    let warrior = token_named(&s, P0, "Warrior Token");
    assert!(s.has_keyword(warrior, Keyword::Vigilance));
    assert_eq!((s.power(warrior), s.toughness(warrior)), (Some(1), Some(1)));
}

// ----- Oketra's Attendant ------------------------------------------------------------------

#[test]
fn oketras_attendant_cycles_and_embalms_into_a_flying_zombie() {
    let s = Scenario::new()
        .hand(P0, &[OKETRAS_ATTENDANT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &OKETRAS_ATTENDANT).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &OKETRAS_ATTENDANT).is_some());
    let s = Scenario::new()
        .graveyard(P0, &[OKETRAS_ATTENDANT])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = embalm(&s, P0, &OKETRAS_ATTENDANT);
    let token = token_named(&s, P0, "Oketra's Attendant");
    assert!(s.has_keyword(token, Keyword::Flying));
    let c = s.characteristics(token).unwrap();
    assert!(c.has_subtype("Zombie") && c.has_subtype("Bird") && c.has_subtype("Soldier"));
    assert_eq!(c.colors, vec![Color::White]);
}

// ----- Protection of the Hekma -------------------------------------------------------------

/// Protection of the Hekma: "If a source an opponent controls would deal
/// damage to you, prevent 1 of that damage." Per source, not for your
/// creatures, not for your own sources.
#[test]
fn protection_of_the_hekma_prevents_one_from_each_opposing_source() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PROTECTION_OF_THE_HEKMA])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P1, &[bears, lions], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(
        s.player(P0).life,
        18,
        "1 prevented from each of two sources"
    );
}

#[test]
fn protection_of_the_hekma_only_covers_you_and_opposing_sources() {
    // A burn spell: 3 -> 2.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PROTECTION_OF_THE_HEKMA, GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18);
    // Damage to a creature is unaffected (ruling).
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    // Your own source isn't an opponent's source.
    let s = Scenario::new()
        .battlefield(P0, &[PROTECTION_OF_THE_HEKMA])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 17);
}

// ----- Renewed Faith -----------------------------------------------------------------------

#[test]
fn renewed_faith_gains_six() {
    let s = Scenario::new()
        .hand(P0, &[RENEWED_FAITH])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = settle(&cast(&s, P0, &RENEWED_FAITH, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 26);
}

/// Cycling it: the trigger resolves before the draw, and "you may gain 2".
#[test]
fn renewed_faith_cycling_trigger_may_gain_two() {
    for (answer, life) in [(1, 22), (0, 20)] {
        let s = Scenario::new()
            .hand(P0, &[RENEWED_FAITH])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::White, 2)
            .build();
        let card = s.find_in_hand(P0, &RENEWED_FAITH).unwrap();
        let i = ability_index(&s, card, "Cycling");
        let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
        assert_eq!(s.stack.len(), 2, "the cycling ability and the trigger");
        let s = resolve_top(&s);
        let s = option(&s, P0, answer);
        let s = settle(&s);
        assert_eq!(s.player(P0).life, life);
        assert!(s.find_in_hand(P0, &FOREST).is_some(), "drew a card");
    }
}

// ----- Sacred Cat --------------------------------------------------------------------------

#[test]
fn sacred_cat_has_lifelink_and_embalms() {
    let s = Scenario::new()
        .battlefield(P0, &[SACRED_CAT])
        .graveyard(P0, &[SACRED_CAT])
        .mana(P0, ManaType::White, 1)
        .build();
    let cat = s.find_on_battlefield(P0, &SACRED_CAT).unwrap();
    assert!(s.has_keyword(cat, Keyword::Lifelink));
    let s = embalm(&s, P0, &SACRED_CAT);
    let token = token_named(&s, P0, "Sacred Cat");
    assert!(s.has_keyword(token, Keyword::Lifelink));
    let c = s.characteristics(token).unwrap();
    assert!(c.has_subtype("Zombie") && c.has_subtype("Cat"));
    assert!(c.mana_cost.is_none());
}

// ----- Seraph of the Suns ------------------------------------------------------------------

#[test]
fn seraph_of_the_suns_flies_and_is_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[SERAPH_OF_THE_SUNS])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .build();
    let seraph = s.find_on_battlefield(P0, &SERAPH_OF_THE_SUNS).unwrap();
    assert!(s.has_keyword(seraph, Keyword::Flying));
    assert!(s.has_keyword(seraph, Keyword::Indestructible));
    assert_eq!((s.power(seraph), s.toughness(seraph)), (Some(4), Some(4)));
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(seraph)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SERAPH_OF_THE_SUNS).is_some());
}

// ----- Sparring Mummy ----------------------------------------------------------------------

/// Sparring Mummy: "When this creature enters, untap target creature."
#[test]
fn sparring_mummy_untaps_any_creature() {
    let s = Scenario::new()
        .hand(P0, &[SPARRING_MUMMY])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &SPARRING_MUMMY, vec![], Payment::from_pool()));
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert!(!s.object(lions).unwrap().tapped);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(bears).unwrap().tapped);
}

// ----- Supply Caravan ----------------------------------------------------------------------

/// Supply Caravan: "When this creature enters, if you control a tapped
/// creature, create a 1/1 white Warrior creature token with vigilance."
#[test]
fn supply_caravan_needs_a_tapped_creature_you_control() {
    let run = |mine: bool, theirs: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[SUPPLY_CARAVAN])
            .battlefield(P0, &[BEAR_CUB])
            .mana(P0, ManaType::White, 5);
        if mine {
            sc = sc.battlefield_tapped(P0, &[GRIZZLY_BEARS]);
        }
        if theirs {
            sc = sc.battlefield_tapped(P1, &[SAVANNAH_LIONS]);
        }
        let s = sc.build();
        let s = settle(&cast(&s, P0, &SUPPLY_CARAVAN, vec![], Payment::from_pool()));
        count_named(&s, P0, "Warrior Token")
    };
    assert_eq!(run(true, false), 1);
    assert_eq!(run(false, false), 0);
    assert_eq!(run(false, true), 0, "an opponent's tapped creature");
}

// ----- Those Who Serve ---------------------------------------------------------------------

#[test]
fn those_who_serve_is_a_two_four_zombie() {
    let s = Scenario::new().battlefield(P0, &[THOSE_WHO_SERVE]).build();
    let id = s.find_on_battlefield(P0, &THOSE_WHO_SERVE).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(4)));
    assert!(s.characteristics(id).unwrap().has_subtype("Zombie"));
}

// ----- Trial of Solidarity -----------------------------------------------------------------

/// Trial of Solidarity: creatures you control get +2/+1 and vigilance until
/// end of turn: only the ones you control as it resolves.
#[test]
fn trial_of_solidarity_pumps_creatures_you_control_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[TRIAL_OF_SOLIDARITY, GRIZZLY_BEARS])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &TRIAL_OF_SOLIDARITY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(3)));
    assert!(s.has_keyword(cub, Keyword::Vigilance));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(2), Some(1)));
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
    assert!(!s.has_keyword(bears, Keyword::Vigilance));
}

/// "When a Cartouche you control enters, return this enchantment to its
/// owner's hand": not for an opponent's Cartouche.
#[test]
fn trial_of_solidarity_returns_when_your_cartouche_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[TRIAL_OF_SOLIDARITY, BEAR_CUB])
        .hand(P0, &[CARTOUCHE_OF_SOLIDARITY])
        .mana(P0, ManaType::White, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &CARTOUCHE_OF_SOLIDARITY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &TRIAL_OF_SOLIDARITY).is_some());
    assert!(s.find_on_battlefield(P0, &TRIAL_OF_SOLIDARITY).is_none());

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TRIAL_OF_SOLIDARITY])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[CARTOUCHE_OF_SOLIDARITY])
        .mana(P1, ManaType::White, 1)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P1,
        &CARTOUCHE_OF_SOLIDARITY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &TRIAL_OF_SOLIDARITY).is_some());
}

// ----- Trueheart Duelist -------------------------------------------------------------------

/// Trueheart Duelist: "This creature can block an additional creature each
/// combat." An ordinary creature can't block two; the embalmed token can.
#[test]
fn trueheart_duelist_blocks_two_creatures() {
    let blocks = |blocker_card: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
            .battlefield(P1, std::slice::from_ref(&blocker_card))
            .build();
        let a = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let b = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
        let blocker = s.find_on_battlefield(P1, &blocker_card).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[a, b], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![
                    BlockDeclaration {
                        blocker,
                        attacker: a,
                    },
                    BlockDeclaration {
                        blocker,
                        attacker: b,
                    },
                ],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(blocks(TRUEHEART_DUELIST));
    assert!(!blocks(BEAR_CUB));
}

#[test]
fn trueheart_duelist_embalm_token_keeps_the_ability() {
    let s = Scenario::new()
        .graveyard(P0, &[TRUEHEART_DUELIST])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = embalm(&s, P0, &TRUEHEART_DUELIST);
    let token = token_named(&s, P0, "Trueheart Duelist");
    let c = s.characteristics(token).unwrap();
    assert!(c.has_subtype("Zombie") && c.has_subtype("Human") && c.has_subtype("Warrior"));
    assert_eq!(c.colors, vec![Color::White]);
}

// ----- Unwavering Initiate -----------------------------------------------------------------

#[test]
fn unwavering_initiate_has_vigilance_and_embalms() {
    let s = Scenario::new()
        .graveyard(P0, &[UNWAVERING_INITIATE])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = embalm(&s, P0, &UNWAVERING_INITIATE);
    let token = token_named(&s, P0, "Unwavering Initiate");
    assert!(s.has_keyword(token, Keyword::Vigilance));
    assert_eq!((s.power(token), s.toughness(token)), (Some(3), Some(2)));
    let c = s.characteristics(token).unwrap();
    assert!(c.has_subtype("Zombie") && c.has_subtype("Human") && c.has_subtype("Warrior"));
    assert!(c.mana_cost.is_none());
}

// ----- Vizier of Deferment -----------------------------------------------------------------

/// Vizier of Deferment: flash; "you may exile target creature if it attacked
/// or blocked this turn. Return that card to the battlefield under its
/// owner's control at the beginning of the next end step."
#[test]
fn vizier_of_deferment_exiles_an_attacker_until_the_end_step() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P1, &[VIZIER_OF_DEFERMENT])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P1, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &VIZIER_OF_DEFERMENT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P1, vec![Target::Object(bears)]));
    let s = option(&s, P1, 1);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.object(back).unwrap().is_attacking(), "a new object");
}

#[test]
fn vizier_of_deferment_does_nothing_to_a_creature_that_did_not_fight() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P1, &[VIZIER_OF_DEFERMENT])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P1, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &VIZIER_OF_DEFERMENT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P1, vec![Target::Object(cub)]));
    let s = if s.pending.is_some() {
        option(&s, P1, 1)
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn vizier_of_deferment_may_decline_and_hits_blockers() {
    let s = Scenario::new()
        .hand(P0, &[VIZIER_OF_DEFERMENT])
        .battlefield(
            P0,
            &[BEAR_CUB, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bears, cub);
    let after_block = s.clone();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    // Decline.
    let s = resolve_top(&cast(
        &s,
        P0,
        &VIZIER_OF_DEFERMENT,
        vec![],
        Payment::tap(&plains[..3]),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    // Accept: the blocker is exiled.
    let s = resolve_top(&cast(
        &after_block,
        P0,
        &VIZIER_OF_DEFERMENT,
        vec![],
        Payment::tap(&plains[3..]),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

// ----- Vizier of Remedies ------------------------------------------------------------------

fn counter_spell() -> CardDefinition {
    CardDefinition::instant(OracleId::new("akh-w-wither"), "Test Wither", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::Fixed(2),
        },
    )
}

fn minus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::MinusOneMinusOne)
}

/// Vizier of Remedies: -1/-1 counters put on a creature you control: one
/// fewer. Not an opponent's creature; each Vizier takes one off.
#[test]
fn vizier_of_remedies_reduces_minus_counters_on_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[VIZIER_OF_REMEDIES, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .card_in_hand(P0, counter_spell())
        .card_in_hand(P0, counter_spell())
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let id = OracleId::new("akh-w-wither");
    let s = settle(&cast(
        &s,
        P0,
        &id,
        vec![Target::Object(bears)],
        Payment::default(),
    ));
    assert_eq!(minus_counters(&s, bears), 1);
    let s = settle(&cast(
        &s,
        P0,
        &id,
        vec![Target::Object(angel)],
        Payment::default(),
    ));
    assert_eq!(minus_counters(&s, angel), 2);
}

#[test]
fn vizier_of_remedies_stacks_and_stops_at_zero() {
    let s = Scenario::new()
        .battlefield(P0, &[VIZIER_OF_REMEDIES, VIZIER_OF_REMEDIES, GRIZZLY_BEARS])
        .card_in_hand(P0, counter_spell())
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let id = OracleId::new("akh-w-wither");
    let s = settle(&cast(
        &s,
        P0,
        &id,
        vec![Target::Object(bears)],
        Payment::default(),
    ));
    assert_eq!(minus_counters(&s, bears), 0);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
}

/// Ruling: it also applies to a creature entering with -1/-1 counters.
#[test]
fn vizier_of_remedies_reduces_counters_a_creature_enters_with() {
    let thing =
        CardDefinition::creature(OracleId::new("akh-w-thing"), "Test Thing", "{0}", &[], 3, 3)
            .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
                filter: ObjectFilter::attached_self(),
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Fixed(2),
                condition: None,
            }));
    let s = Scenario::new()
        .battlefield(P0, &[VIZIER_OF_REMEDIES])
        .card_in_hand(P0, thing)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &OracleId::new("akh-w-thing"),
        vec![],
        Payment::default(),
    ));
    let thing = s.find_on_battlefield_named(P0, "Test Thing").unwrap();
    assert_eq!(minus_counters(&s, thing), 1);
}

// ----- Winged Shepherd ---------------------------------------------------------------------

#[test]
fn winged_shepherd_flies_with_vigilance_and_cycles() {
    let s = Scenario::new().battlefield(P0, &[WINGED_SHEPHERD]).build();
    let id = s.find_on_battlefield(P0, &WINGED_SHEPHERD).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying) && s.has_keyword(id, Keyword::Vigilance));
    let s = Scenario::new()
        .hand(P0, &[WINGED_SHEPHERD])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let card = s.find_in_hand(P0, &WINGED_SHEPHERD).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Gideon, Martial Paragon -------------------------------------------------------------

/// +2: untap all creatures you control, which get +1/+1 until end of turn
/// (all of them, only those present as it resolves).
#[test]
fn gideon_martial_paragon_plus_two_untaps_and_pumps_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEON_MARTIAL_PARAGON, GRIZZLY_BEARS])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .battlefield_tapped(P1, &[SAVANNAH_LIONS])
        .build();
    let gideon = s.find_on_battlefield(P0, &GIDEON_MARTIAL_PARAGON).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, gideon, "Untap all creatures");
    let s = settle(&activate(&s, P0, gideon, i, vec![], Payment::default()).unwrap());
    assert_eq!(loyalty(&s, gideon), 7);
    assert!(!s.object(cub).unwrap().tapped);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
    assert!(s.object(lions).unwrap().tapped);
    assert_eq!(s.power(lions), Some(2));
}

#[test]
fn gideon_martial_paragon_becomes_a_five_five_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEON_MARTIAL_PARAGON])
        .build();
    let gideon = s.find_on_battlefield(P0, &GIDEON_MARTIAL_PARAGON).unwrap();
    let i = ability_index(&s, gideon, "becomes a 5/5");
    let s = settle(&activate(&s, P0, gideon, i, vec![], Payment::default()).unwrap());
    assert!(s.is_creature(gideon));
    assert_eq!((s.power(gideon), s.toughness(gideon)), (Some(5), Some(5)));
    assert!(s.has_keyword(gideon, Keyword::Indestructible));
    assert!(s.characteristics(gideon).unwrap().has_subtype("Soldier"));
}

/// -10: your creatures get +2/+2, tap all creatures your opponents control.
#[test]
fn gideon_martial_paragon_ultimate_pumps_and_taps() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEON_MARTIAL_PARAGON, GRIZZLY_BEARS])
        .counters(P0, &GIDEON_MARTIAL_PARAGON, CounterKind::Loyalty, 5)
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB])
        .build();
    let gideon = s.find_on_battlefield(P0, &GIDEON_MARTIAL_PARAGON).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, gideon, "Tap all creatures");
    let s = settle(&activate(&s, P0, gideon, i, vec![], Payment::default()).unwrap());
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    for id in s.permanents_controlled_by(P1) {
        assert!(s.object(id).unwrap().tapped);
    }
    assert!(!s.object(bears).unwrap().tapped);
}

// ----- Companion of the Trials -------------------------------------------------------------

#[test]
fn companion_of_the_trials_untaps_only_with_a_gideon() {
    let build = |gideon: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[COMPANION_OF_THE_TRIALS])
            .battlefield_tapped(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::White, 2);
        if gideon {
            sc = sc.battlefield(P0, &[GIDEON_OF_THE_TRIALS]);
        }
        sc.build()
    };
    let s = build(false);
    let companion = s.find_on_battlefield(P0, &COMPANION_OF_THE_TRIALS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(companion, Keyword::Flying));
    let i = ability_index(&s, companion, "Untap target creature");
    assert!(
        activate(
            &s,
            P0,
            companion,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = build(true);
    let companion = s.find_on_battlefield(P0, &COMPANION_OF_THE_TRIALS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(
        &activate(
            &s,
            P0,
            companion,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!s.object(bears).unwrap().tapped);
}

// ----- Gideon's Resolve --------------------------------------------------------------------

#[test]
fn gideons_resolve_pumps_and_fetches_gideon() {
    let s = Scenario::new()
        .hand(P0, &[GIDEONS_RESOLVE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .library(P0, &[FOREST, GIDEON_MARTIAL_PARAGON])
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIDEONS_RESOLVE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    let s = resolve_top(&s);
    let mut s = option(&s, P0, 1);
    for _ in 0..3 {
        let is_cards = matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { .. },
                ..
            })
        );
        if is_cards || s.pending.is_none() {
            break;
        }
        s = option(&s, P0, 0);
    }
    let gideon = find_in_library(&s, P0, &GIDEON_MARTIAL_PARAGON).unwrap();
    let s = choose(&s, P0, vec![gideon]);
    assert!(s.find_in_hand(P0, &GIDEON_MARTIAL_PARAGON).is_some());
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert_eq!(s.power(lions), Some(2), "only your creatures");
}

// ----- Graceful Cat ------------------------------------------------------------------------

#[test]
fn graceful_cat_grows_when_it_attacks() {
    let s = Scenario::new().battlefield(P0, &[GRACEFUL_CAT]).build();
    let cat = s.find_on_battlefield(P0, &GRACEFUL_CAT).unwrap();
    assert_eq!(s.power(cat), Some(2));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = settle(&attack(&s, P0, &[cat], P1));
    assert_eq!((s.power(cat), s.toughness(cat)), (Some(3), Some(3)));
}

// ----- Aftermath (rule 702.127) -----

/// Dusk destroys each creature with power 3 or greater; Dawn, cast from the
/// graveyard (aftermath), returns the creature cards with power 2 or less
/// from it to the hand and is exiled.
#[test]
fn dusk_dawn_destroys_the_big_and_returns_the_small() {
    let s = Scenario::new()
        .hand(P0, &[DUSK_DAWN])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SIEGE_WURM])
        .graveyard(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::White, 9)
        .build();
    let s = resolve_top(&cast_first_half(&s, P0, &DUSK_DAWN, vec![]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &SIEGE_WURM).is_none());
    let s = resolve_top(&cast_aftermath(&s, P0, &DUSK_DAWN, vec![], 0));
    assert!(s.find_in_hand(P0, &LLANOWAR_ELVES).is_some());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    exiled(&s, &DUSK_DAWN);
}

// ----- Exert as it attacks (rule 701.43d) -----

/// Glory-Bound Initiate: exerted as it attacks, it gets +1/+3 and lifelink.
#[test]
fn glory_bound_initiate_exerts_for_plus_one_three_and_lifelink() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[GLORY_BOUND_INITIATE])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &GLORY_BOUND_INITIATE).unwrap();
    let s = resolve_top(&attack_exerting(&s, P0, &[id], &[id], P1));
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(4)));
    assert!(s.has_keyword(id, Keyword::Lifelink));
    assert!(s.object(id).unwrap().tapped);
}

/// Rhet-Crop Spearmaster: exerted, +1/+0 and first strike.
#[test]
fn rhet_crop_spearmaster_exerts_for_first_strike() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[RHET_CROP_SPEARMASTER])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &RHET_CROP_SPEARMASTER).unwrap();
    let s = resolve_top(&attack_exerting(&s, P0, &[id], &[id], P1));
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(1)));
    assert!(s.has_keyword(id, Keyword::FirstStrike));
    assert!(s.object(id).unwrap().tapped);
}

/// Gust Walker: exerted, +1/+1 and flying; attacking without exerting it
/// triggers nothing, and it untaps as usual.
#[test]
fn gust_walker_exerts_for_flying() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[GUST_WALKER])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &GUST_WALKER).unwrap();
    let plain = attack_exerting(&s, P0, &[id], &[], P1);
    assert!(plain.stack.is_empty());
    let s = resolve_top(&attack_exerting(&s, P0, &[id], &[id], P1));
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
    assert!(s.has_keyword(id, Keyword::Flying));
    // Rule 701.43a: it doesn't untap during its controller's next untap step.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Draw
    });
    assert!(s.object(id).unwrap().tapped);
}

/// Devoted Crop-Mate: exerted, it returns a creature card with mana value 2
/// or less from your graveyard to the battlefield.
#[test]
fn devoted_crop_mate_exerts_to_reanimate() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[DEVOTED_CROP_MATE])
            .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &DEVOTED_CROP_MATE).unwrap();
    let s = attack_exerting(&s, P0, &[id], &[id], P1);
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Tah-Crop Elite (flying): exerted, creatures you control get +1/+1.
#[test]
fn tah_crop_elite_exerts_to_pump_the_team() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[TAH_CROP_ELITE, GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &TAH_CROP_ELITE).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&attack_exerting(&s, P0, &[id], &[id], P1));
    assert_eq!(s.power(id), Some(3));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
}

/// Time to Reflect: after combat, exile a creature that blocked a Zombie;
/// one that didn't block isn't a legal target.
#[test]
fn time_to_reflect_exiles_a_creature_that_blocked_a_zombie() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[GRAVEDIGGER, PLAINS])
            .battlefield(P1, &[WALL_OF_STONE, HILL_GIANT])
            .hand(P0, &[TIME_TO_REFLECT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let zombie = s.find_on_battlefield(P0, &GRAVEDIGGER).unwrap();
    let wall = s.find_on_battlefield(P1, &WALL_OF_STONE).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[zombie], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, wall, zombie);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let card = s.find_in_hand(P0, &TIME_TO_REFLECT).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(giant)],
            Payment::tap(&[plains])
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(wall)],
            Payment::tap(&[plains]),
        )
        .unwrap(),
    );
    exiled(&s, &WALL_OF_STONE);
}

/// Approach of the Second Sun: the first goes seventh from the top and
/// gains 7 life; the second, cast from hand, wins the game.
#[test]
fn approach_of_the_second_sun_wins_the_second_time() {
    let s = Scenario::new()
        .hand(
            P0,
            &[APPROACH_OF_THE_SECOND_SUN, APPROACH_OF_THE_SECOND_SUN],
        )
        .unknown_library(P0, 10)
        .mana(P0, ManaType::White, 14)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &APPROACH_OF_THE_SECOND_SUN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 27);
    assert_eq!(
        find_in_library(&s, P0, &APPROACH_OF_THE_SECOND_SUN),
        Some(s.player(P0).library[6]),
        "seventh from the top"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &APPROACH_OF_THE_SECOND_SUN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
}
