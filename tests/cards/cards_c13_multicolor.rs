//! Behaviour tests for the multicolored cards of Commander 2013 (c13).

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn tokens(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.is_token && o.controller == player)
        .map(|o| o.id)
        .collect()
}

/// `scenario` with one mana of each of `colors` in P0's pool, a time each.
fn with_mana(scenario: Scenario, colors: &[(ManaType, u32)]) -> Scenario {
    colors
        .iter()
        .fold(scenario, |s, (color, n)| s.mana(P0, *color, *n))
}

/// Derevi, Empyrial Tactician: "When Derevi enters and whenever a creature
/// you control deals combat damage to a player, you may tap or untap target
/// permanent."
#[test]
fn derevi_taps_or_untaps_on_entering_and_on_each_hit() {
    let s = with_mana(
        Scenario::new()
            .hand(P0, &[DEREVI_EMPYRIAL_TACTICIAN])
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[FOREST]),
        &[
            (ManaType::Green, 1),
            (ManaType::White, 1),
            (ManaType::Blue, 1),
        ],
    )
    .build();
    let forest = bf(&s, P1, &FOREST);
    let tapped = |s: &GameState, id| s.object(id).unwrap().tapped;
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEREVI_EMPYRIAL_TACTICIAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    let no = option(&s, P0, 0);
    assert!(!tapped(&no, forest));
    let s = option(&option(&s, P0, 1), P0, 0);
    assert!(tapped(&s, forest));
    assert!(s.has_keyword(bf(&s, P0, &DEREVI_EMPYRIAL_TACTICIAN), Keyword::Flying));

    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let s = attack(&to_declare_attackers(&s), P0, &[bears, giant], P1);
    // One trigger for each creature that dealt damage.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    assert_eq!(s.stack.len(), 2);
    let mut s = s;
    for _ in 0..2 {
        s = option(&option(&resolve_top(&s), P0, 1), P0, 1);
    }
    assert!(!tapped(&s, bears) && !tapped(&s, giant));
}

/// Derevi, Empyrial Tactician: "{1}{G}{W}{U}: Put Derevi onto the battlefield
/// from the command zone.", only from there (the second ruling).
#[test]
fn derevi_isnt_put_onto_the_battlefield_from_elsewhere() {
    let position = || {
        with_mana(
            Scenario::new().hand(P0, &[DEREVI_EMPYRIAL_TACTICIAN]),
            &[
                (ManaType::Green, 2),
                (ManaType::White, 1),
                (ManaType::Blue, 1),
            ],
        )
    };
    let s = position().build();
    let in_hand = s.find_in_hand(P0, &DEREVI_EMPYRIAL_TACTICIAN).unwrap();
    let i = ability_index(&s, in_hand, "from the command zone");
    let use_it = |s: &GameState, id| activate(s, P0, id, i, vec![], Payment::from_pool());
    assert!(use_it(&s, in_hand).is_err());
    let s = position()
        .battlefield(P0, &[DEREVI_EMPYRIAL_TACTICIAN])
        .build();
    assert!(use_it(&s, bf(&s, P0, &DEREVI_EMPYRIAL_TACTICIAN)).is_err());
}

/// The same ability from the command zone (rule 113.6b), her owner's alone;
/// the tapping ability triggers as she enters.
#[test]
fn derevi_is_put_onto_the_battlefield_from_the_command_zone() {
    let s = with_mana(
        Scenario::new().command_zone(P0, &[DEREVI_EMPYRIAL_TACTICIAN]),
        &[
            (ManaType::Green, 2),
            (ManaType::White, 1),
            (ManaType::Blue, 1),
        ],
    )
    .build();
    let there = s.command[0];
    let i = ability_index(&s, there, "from the command zone");
    assert!(activate(&s, P1, there, i, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&activate(&s, P0, there, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.command.is_empty());
    let derevi = bf(&s, P0, &DEREVI_EMPYRIAL_TACTICIAN);
    let s = choose_targets(&s, P0, vec![Target::Object(derevi)]);
    assert_eq!(s.stack.len(), 1, "she entered");
}

/// Gahiji, Honored One: "Whenever a creature attacks one of your opponents or
/// a planeswalker an opponent controls, that creature gets +2/+0 until end of
/// turn."
#[test]
fn gahiji_strengthens_attacks_on_your_opponents() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GAHIJI_HONORED_ONE, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P0, &[INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER])
        .battlefield(P1, &[CHANDRA_NALAAR])
        .build();
    let ids = [GAHIJI_HONORED_ONE, GRIZZLY_BEARS, HILL_GIANT].map(|c| bf(&s, P0, &c));
    let targets = [
        AttackTarget::Battle(bf(&s, P0, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)),
        AttackTarget::Player(P1),
        AttackTarget::Planeswalker(bf(&s, P1, &CHANDRA_NALAAR)),
    ];
    let attacks = ids
        .iter()
        .zip(targets)
        .map(|(attacker, target)| AttackDeclaration {
            attacker: *attacker,
            target,
        })
        .collect();
    let s = act(&s, GameAction::declare_attackers(P0, attacks).build());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(ids.map(|id| pt(&s, id)), [(4, 4), (4, 2), (5, 3)]);

    // An attack on you gets nothing.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GAHIJI_HONORED_ONE])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = attack(&s, P1, &[bf(&s, P1, &HILL_GIANT)], P0);
    assert!(s.stack.is_empty());
}

/// P0 has cast Jeleva for {1}{U}{B}{R} and its enters trigger has resolved.
fn jeleva(library: &[OracleId], theirs: &[OracleId]) -> GameState {
    let s = with_mana(
        Scenario::new()
            .hand(P0, &[JELEVA_NEPHALIAS_SCOURGE])
            .library(P0, library)
            .library(P1, theirs)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        &[
            (ManaType::Blue, 2),
            (ManaType::Black, 1),
            (ManaType::Red, 1),
        ],
    )
    .build();
    resolve_stack(&cast(
        &s,
        P0,
        &JELEVA_NEPHALIAS_SCOURGE,
        vec![],
        Payment::from_pool(),
    ))
}

/// Jeleva, Nephalia's Scourge: "When Jeleva enters, each player exiles the top
/// X cards of their library, where X is the amount of mana spent to cast
/// Jeleva. Whenever Jeleva attacks, you may cast an instant or sorcery spell
/// from among cards exiled with Jeleva without paying its mana cost."
#[test]
fn jeleva_exiles_and_casts_one_spell_an_attack() {
    let s = jeleva(
        &[SHOCK, GRIZZLY_BEARS, FOREST, SOL_RING, DEMYSTIFY],
        &[DIVINATION, HILL_GIANT, ISLAND, MIND_STONE, LIGHTNING_BOLT],
    );
    assert_eq!(exiled_owned_by(&s, P0).len(), 4);
    assert_eq!(exiled_owned_by(&s, P1).len(), 4);
    let s = advance_until(&s, |s| s.turn.number == 3);
    let scourge = bf(&s, P0, &JELEVA_NEPHALIAS_SCOURGE);
    assert!(s.has_keyword(scourge, Keyword::Flying));
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[scourge], P1));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastAnyOf { cards, lands, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the cast choice, got {:?}", s.pending);
    };
    let (shock, divination) = (exiled(&s, &SHOCK), exiled(&s, &DIVINATION));
    let mut both = [shock, divination];
    both.sort();
    let mut offered = cards.clone();
    offered.sort();
    assert_eq!((offered, lands.len()), (both.to_vec(), 0));
    // The opponent's card, a sorcery, in combat, for nothing; then no more.
    let hand = s.player(P0).hand.len();
    let theirs = cast_from(&s, P0, divination, vec![], free()).unwrap();
    assert!(theirs.pending.is_none());
    let theirs = resolve_top(&theirs);
    assert_eq!(theirs.player(P0).hand.len(), hand + 2);
    assert!(theirs.find_in_graveyard(P1, &DIVINATION).is_some());
    // Or none.
    let none = option(&s, P0, 0);
    assert!(none.stack.is_empty() && none.pending.is_none());
    assert!(exiled_owned_by(&none, P0).contains(&shock));
}

/// Jeleva put onto the battlefield without being cast exiles nothing, and a
/// new Jeleva can't cast what another exiled (the rulings).
#[test]
fn jeleva_knows_only_what_it_exiled() {
    let s = jeleva(&[SHOCK, SHOCK, SHOCK, SHOCK], &[]);
    let old = bf(&s, P0, &JELEVA_NEPHALIAS_SCOURGE);
    let resurrected = Scenario::new()
        .hand(P0, &[CLOUDSHIFT])
        .mana(P0, ManaType::White, 1)
        .add_to(&s);
    let s = resolve_stack(&cast(
        &resurrected,
        P0,
        &CLOUDSHIFT,
        vec![Target::Object(old)],
        Payment::from_pool(),
    ));
    let new = bf(&s, P0, &JELEVA_NEPHALIAS_SCOURGE);
    assert_ne!(old, new);
    assert_eq!(exiled_owned_by(&s, P0).len(), 4, "X is 0");
    let s = advance_until(&s, |s| s.turn.number == 3);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[new], P1));
    assert!(s.pending.is_none());
}

/// Marath, Will of the Wild: "Marath enters with a number of +1/+1 counters on
/// it equal to the amount of mana spent to cast it."; none if it wasn't cast.
#[test]
fn marath_enters_with_the_mana_spent() {
    let s = with_mana(
        Scenario::new().hand(P0, &[MARATH_WILL_OF_THE_WILD]),
        &[
            (ManaType::Red, 1),
            (ManaType::Green, 1),
            (ManaType::White, 1),
        ],
    )
    .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MARATH_WILL_OF_THE_WILD,
        vec![],
        Payment::from_pool(),
    ));
    let marath = bf(&s, P0, &MARATH_WILL_OF_THE_WILD);
    assert_eq!((plus(&s, marath), pt(&s, marath)), (3, (3, 3)));

    let s = Scenario::new()
        .hand(P0, &[RESURRECTION])
        .graveyard(P0, &[MARATH_WILL_OF_THE_WILD])
        .mana(P0, ManaType::White, 4)
        .build();
    let dead = s.find_in_graveyard(P0, &MARATH_WILL_OF_THE_WILD).unwrap();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &RESURRECTION,
        vec![Target::Object(dead)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &MARATH_WILL_OF_THE_WILD).is_some());
}

/// Marath, Will of the Wild: "{X}, Remove X +1/+1 counters from Marath: Choose
/// one — • Put X +1/+1 counters on target creature. X can't be 0. • Marath
/// deals X damage to any target. X can't be 0. • Create an X/X green
/// Elemental creature token. X can't be 0."
#[test]
fn marath_spends_its_counters_three_ways() {
    let s = Scenario::new()
        .battlefield(P0, &[MARATH_WILL_OF_THE_WILD])
        .counters(P0, &MARATH_WILL_OF_THE_WILD, CounterKind::PlusOnePlusOne, 3)
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let marath = bf(&s, P0, &MARATH_WILL_OF_THE_WILD);
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let i = ability_index(&s, marath, "Remove X");
    let use_it = |mode, targets: Vec<Target>, x| {
        apply(
            &s,
            GameAction::activate(P0, marath, i)
                .mode(mode)
                .targets(targets)
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let grown = use_it(0, vec![giant], 2).unwrap();
    assert_eq!(plus(&grown, marath), 1, "a cost");
    assert_eq!(grown.player(P0).mana_pool.units.len(), 2);
    let grown = resolve_top(&grown);
    assert_eq!(pt(&grown, bf(&grown, P1, &HILL_GIANT)), (5, 5));
    let burned = resolve_top(&use_it(1, vec![Target::Player(P1)], 2).unwrap());
    assert_eq!(burned.player(P1).life, 18);
    let made = resolve_top(&use_it(2, vec![], 2).unwrap());
    let elemental = tokens(&made, P0)[0];
    assert_eq!(pt(&made, elemental), (2, 2));
    assert_eq!(
        made.characteristics(elemental).unwrap().colors,
        [Color::Green]
    );
    // All three: Marath dies, and still deals the damage (113.7a).
    let all = use_it(1, vec![giant], 3).unwrap();
    assert!(
        all.find_on_battlefield(P0, &MARATH_WILL_OF_THE_WILD)
            .is_none()
    );
    let all = resolve_top(&all);
    assert!(all.find_in_graveyard(P1, &HILL_GIANT).is_some());
    // X can't be 0, nor more than its counters.
    for mode in 0..3 {
        let targets = if mode == 2 { vec![] } else { vec![giant] };
        assert!(use_it(mode, targets.clone(), 0).is_err());
        assert!(use_it(mode, targets, 4).is_err());
    }
}

/// Nekusar, the Mindrazer: "At the beginning of each player's draw step, that
/// player draws an additional card. Whenever an opponent draws a card,
/// Nekusar deals 1 damage to that player."
#[test]
fn nekusar_hurts_opponents_for_each_card() {
    let position = |active| {
        Scenario::new()
            .turn(3)
            .active_player(active)
            .step(Step::Upkeep)
            .battlefield(P0, &[NEKUSAR_THE_MINDRAZER])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = advance_until(&position(P1), |s| s.turn.step == Step::PrecombatMain);
    assert_eq!((s.player(P1).hand.len(), s.player(P1).life), (2, 18));
    assert_eq!((s.player(P0).hand.len(), s.player(P0).life), (0, 20));
    let s = advance_until(&position(P0), |s| s.turn.step == Step::PrecombatMain);
    assert_eq!((s.player(P0).hand.len(), s.player(P0).life), (2, 20));
    assert_eq!((s.player(P1).hand.len(), s.player(P1).life), (0, 20));
}

/// Oloro, Ageless Ascetic: "At the beginning of your upkeep, you gain 2 life.
/// Whenever you gain life, you may pay {1}. If you do, draw a card and each
/// opponent loses 1 life."
#[test]
fn oloro_gains_life_and_draws_for_it() {
    let s = at_upkeep_of(
        Scenario::new().battlefield(P0, &[OLORO_AGELESS_ASCETIC, FOREST]),
        P0,
    );
    assert_eq!(s.stack.len(), 1, "not the command zone's");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.stack.len(), 1, "once, however much life");
    let s = resolve_top(&s);
    let forest = bf(&s, P0, &FOREST);
    let yes = pay(&s, P0, Some(Payment::tap(&[forest])));
    assert_eq!((yes.player(P0).hand.len(), yes.player(P1).life), (1, 19));
    let no = pay(&s, P0, None);
    assert_eq!((no.player(P0).hand.len(), no.player(P1).life), (0, 20));
    // Not at the opponent's upkeep.
    let s = at_upkeep_of(
        Scenario::new().battlefield(P0, &[OLORO_AGELESS_ASCETIC]),
        P1,
    );
    assert!(s.stack.is_empty());
}

/// Oloro, Ageless Ascetic: "At the beginning of your upkeep, if Oloro is in
/// the command zone, you gain 2 life."; no ability of it works in a hand or a
/// graveyard.
#[test]
fn oloro_does_nothing_from_a_hand_or_graveyard() {
    let s = at_upkeep_of(
        Scenario::new()
            .hand(P0, &[OLORO_AGELESS_ASCETIC])
            .graveyard(P0, &[OLORO_AGELESS_ASCETIC]),
        P0,
    );
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

/// The same ability from the command zone (rule 113.6b), on his owner's
/// upkeep alone; the one about gaining life works only on the battlefield.
#[test]
fn oloro_gains_life_from_the_command_zone() {
    for (owner, life) in [(P0, 22), (P1, 20)] {
        let s = at_upkeep_of(
            Scenario::new().command_zone(owner, &[OLORO_AGELESS_ASCETIC]),
            P0,
        );
        let s = resolve_stack(&s);
        assert!(s.pending.is_none());
        assert_eq!(s.player(owner).life, life);
    }
}

/// Prossh, Skyraider of Kher: "When you cast this spell, create X 0/1 red
/// Kobold creature tokens named Kobolds of Kher Keep, where X is the amount of
/// mana spent to cast it. Flying. Sacrifice another creature: Prossh gets
/// +1/+0 until end of turn."
#[test]
fn prossh_brings_kobolds_before_it_lands() {
    let s = with_mana(
        Scenario::new().hand(P0, &[PROSSH_SKYRAIDER_OF_KHER]),
        &[
            (ManaType::Black, 4),
            (ManaType::Red, 1),
            (ManaType::Green, 1),
        ],
    )
    .build();
    let s = cast(
        &s,
        P0,
        &PROSSH_SKYRAIDER_OF_KHER,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let kobolds = tokens(&s, P0);
    assert_eq!(kobolds.len(), 6);
    assert!(
        s.find_on_battlefield(P0, &PROSSH_SKYRAIDER_OF_KHER)
            .is_none()
    );
    let c = s.characteristics(kobolds[0]).unwrap();
    assert_eq!(c.name, "Kobolds of Kher Keep");
    assert_eq!(
        (pt(&s, kobolds[0]), c.colors.clone()),
        ((0, 1), vec![Color::Red])
    );
    let s = resolve_top(&s);
    let prossh = bf(&s, P0, &PROSSH_SKYRAIDER_OF_KHER);
    assert!(s.has_keyword(prossh, Keyword::Flying));
    let i = ability_index(&s, prossh, "Sacrifice another");
    let eat = |s: &GameState, id| activate(s, P0, prossh, i, vec![], sacrificing(id));
    assert!(eat(&s, prossh).is_err());
    let s = resolve_top(&eat(&s, kobolds[0]).unwrap());
    let s = resolve_top(&eat(&s, kobolds[1]).unwrap());
    assert_eq!(pt(&s, prossh), (7, 5));
    assert_eq!(tokens(&s, P0).len(), 4);

    // Not cast: no Kobolds (the first ruling).
    let s = Scenario::new()
        .hand(P0, &[RESURRECTION])
        .graveyard(P0, &[PROSSH_SKYRAIDER_OF_KHER])
        .mana(P0, ManaType::White, 4)
        .build();
    let dead = s.find_in_graveyard(P0, &PROSSH_SKYRAIDER_OF_KHER).unwrap();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &RESURRECTION,
        vec![Target::Object(dead)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &PROSSH_SKYRAIDER_OF_KHER)
            .is_some()
    );
    assert!(tokens(&s, P0).is_empty());
}

/// Roon of the Hidden Realm: "{2}, {T}: Exile another target creature. Return
/// that card to the battlefield under its owner's control at the beginning of
/// the next end step."
#[test]
fn roon_hides_a_creature_until_the_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[ROON_OF_THE_HIDDEN_REALM, WALL_OF_OMENS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 3)
        .build();
    let roon = bf(&s, P0, &ROON_OF_THE_HIDDEN_REALM);
    assert!(s.has_keyword(roon, Keyword::Vigilance) && s.has_keyword(roon, Keyword::Trample));
    let i = ability_index(&s, roon, "Exile another");
    let hide = |id| {
        let targets = vec![Target::Object(id)];
        activate(&s, P0, roon, i, targets, Payment::from_pool())
    };
    assert!(hide(roon).is_err());
    let own = resolve_top(&hide(bf(&s, P0, &WALL_OF_OMENS)).unwrap());
    assert!(own.find_on_battlefield(P0, &WALL_OF_OMENS).is_none());
    let own = advance_until(&own, |s| s.turn.step == Step::End);
    let own = resolve_top(&own);
    assert!(own.find_on_battlefield(P0, &WALL_OF_OMENS).is_some());
    assert_eq!(own.stack.len(), 1, "it entered: draw a card");
    let theirs = resolve_top(&hide(bf(&s, P1, &HILL_GIANT)).unwrap());
    let theirs = advance_until(&theirs, |s| s.turn.step == Step::End);
    let theirs = resolve_top(&theirs);
    assert!(theirs.find_on_battlefield(P1, &HILL_GIANT).is_some());

    // A stolen creature goes back to its owner.
    let s = Scenario::new()
        .battlefield(P0, &[ROON_OF_THE_HIDDEN_REALM])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &CONTROL_MAGIC, P1, &HILL_GIANT)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let roon = bf(&s, P0, &ROON_OF_THE_HIDDEN_REALM);
    let giant = vec![Target::Object(bf(&s, P0, &HILL_GIANT))];
    let s = activate(&s, P0, roon, i, giant, Payment::from_pool()).unwrap();
    let s = advance_until(&resolve_top(&s), |s| s.turn.step == Step::End);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Shattergang Brothers: "{2}{B}, Sacrifice a creature: Each other player
/// sacrifices a creature.", and the same with {2}{R} and an artifact, and
/// {2}{G} and an enchantment.
#[test]
fn shattergang_brothers_trade_one_for_one() {
    for (mana, fragment, yours, theirs) in [
        (
            ManaType::Black,
            "a creature",
            SAVANNAH_LIONS,
            [HILL_GIANT, GRIZZLY_BEARS],
        ),
        (
            ManaType::Red,
            "an artifact",
            MIND_STONE,
            [SOL_RING, MOX_PEARL],
        ),
        (
            ManaType::Green,
            "an enchantment",
            GLORIOUS_ANTHEM,
            [CRUSADE, BAD_MOON],
        ),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[SHATTERGANG_BROTHERS])
            .battlefield(P0, &[SAVANNAH_LIONS, MIND_STONE, GLORIOUS_ANTHEM])
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, SOL_RING, MOX_PEARL])
            .battlefield(P1, &[CRUSADE, BAD_MOON])
            .mana(P0, mana, 3)
            .build();
        let brothers = bf(&s, P0, &SHATTERGANG_BROTHERS);
        let i = ability_index(&s, brothers, &format!("Sacrifice {fragment}"));
        let use_it = |s: &GameState, id| activate(s, P0, brothers, i, vec![], sacrificing(id));
        let wrong = if yours == MIND_STONE {
            bf(&s, P0, &SAVANNAH_LIONS)
        } else {
            bf(&s, P0, &MIND_STONE)
        };
        assert!(use_it(&s, wrong).is_err());
        let s = resolve_top(&use_it(&s, bf(&s, P0, &yours)).unwrap());
        assert!(s.find_in_graveyard(P0, &yours).is_some());
        // They choose which.
        let s = choose(&s, P1, vec![bf(&s, P1, &theirs[1])]);
        assert!(s.find_in_graveyard(P1, &theirs[1]).is_some());
        assert!(s.find_on_battlefield(P1, &theirs[0]).is_some());
        assert_eq!(s.permanents().filter(|o| o.controller == P0).count(), 3);
    }
}

/// Shattergang Brothers may sacrifice themselves.
#[test]
fn shattergang_brothers_can_go_too() {
    let s = Scenario::new()
        .battlefield(P0, &[SHATTERGANG_BROTHERS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let brothers = bf(&s, P0, &SHATTERGANG_BROTHERS);
    let i = ability_index(&s, brothers, "Sacrifice a creature");
    let s = activate(&s, P0, brothers, i, vec![], sacrificing(brothers)).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Sydri, Galvanic Genius: "{U}: Target noncreature artifact becomes an
/// artifact creature with power and toughness each equal to its mana value
/// until end of turn. {W}{B}: Target artifact creature gains deathtouch and
/// lifelink until end of turn."
#[test]
fn sydri_animates_artifacts() {
    let s = with_mana(
        Scenario::new()
            .battlefield(
                P0,
                &[SYDRI_GALVANIC_GENIUS, MIND_STONE, ORNITHOPTER, BONESPLITTER],
            )
            .attached(P0, &LOXODON_WARHAMMER, P0, &ORNITHOPTER)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3),
        &[
            (ManaType::Blue, 1),
            (ManaType::White, 1),
            (ManaType::Black, 1),
        ],
    )
    .build();
    let sydri = bf(&s, P0, &SYDRI_GALVANIC_GENIUS);
    let (stone, ornithopter) = (bf(&s, P0, &MIND_STONE), bf(&s, P0, &ORNITHOPTER));
    let hammer = bf(&s, P0, &LOXODON_WARHAMMER);
    let wake = |s: &GameState, id| {
        let targets = vec![Target::Object(id)];
        use_ability(
            s,
            P0,
            &SYDRI_GALVANIC_GENIUS,
            "becomes an artifact",
            targets,
        )
    };
    let sharpen = |s: &GameState, id| {
        let targets = vec![Target::Object(id)];
        use_ability(s, P0, &SYDRI_GALVANIC_GENIUS, "deathtouch", targets)
    };
    assert!(wake(&s, ornithopter).is_err());
    assert!(wake(&s, sydri).is_err());
    assert!(sharpen(&s, stone).is_err());
    assert!(sharpen(&s, sydri).is_err());
    let awake = resolve_top(&wake(&s, stone).unwrap());
    assert_eq!(pt(&awake, stone), (2, 2));
    let c = awake.characteristics(stone).unwrap();
    assert!(c.types.contains(&CardType::Artifact) && c.types.contains(&CardType::Creature));
    assert!(c.subtypes.is_empty());
    let awake = resolve_top(&sharpen(&awake, stone).unwrap());
    assert!(awake.has_keyword(stone, Keyword::Deathtouch));
    assert!(awake.has_keyword(stone, Keyword::Lifelink));
    let later = advance_until(&awake, |s| s.turn.number == 2);
    assert!(!later.is_creature(stone));
    assert!(!later.has_keyword(stone, Keyword::Deathtouch));
    // An Equipment that becomes a creature falls off (the third ruling).
    assert_eq!(pt(&s, ornithopter), (3, 2));
    let s = resolve_top(&wake(&s, hammer).unwrap());
    assert_eq!((pt(&s, hammer), pt(&s, ornithopter)), ((3, 3), (0, 2)));
    assert!(s.characteristics(hammer).unwrap().has_subtype("Equipment"));
}
