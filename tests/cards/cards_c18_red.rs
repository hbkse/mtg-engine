//! Commander 2018 (C18): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// The permanents with this name `player` controls.
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Enchanter's Bane: the targeted enchantment deals its mana value to its
/// controller, who may sacrifice it instead.
#[test]
fn enchanters_bane_damages_unless_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[ENCHANTERS_BANE])
        .battlefield(P1, &[CASTLE])
        .build();
    let castle = bf(&s, P1, &CASTLE);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(castle)]));
    let kept = choose(&s, P1, vec![]);
    assert_eq!((kept.player(P0).life, kept.player(P1).life), (20, 16));
    assert!(kept.find_on_battlefield(P1, &CASTLE).is_some());
    let given = choose(&s, P1, vec![castle]);
    assert_eq!(given.player(P1).life, 20);
    assert!(given.find_on_battlefield(P1, &CASTLE).is_none());
}

/// Enchanter's Bane's ruling: alone, it must target itself.
#[test]
fn enchanters_bane_alone_targets_itself() {
    let s = Scenario::new().battlefield(P0, &[ENCHANTERS_BANE]).build();
    let bane = bf(&s, P0, &ENCHANTERS_BANE);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = match s.pending {
        Some(_) => choose_targets(&s, P0, vec![Target::Object(bane)]),
        None => s,
    };
    let s = choose(&resolve_top(&s), P0, vec![]);
    assert_eq!(s.player(P0).life, 18);
}

/// Loyal Apprentice: with your commander, a Thopter that has haste this turn.
#[test]
fn loyal_apprentice_builds_a_hasty_thopter() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&LOYAL_APPRENTICE))
        .unknown_library(P1, 2)
        .build();
    let s = resolve_top(&advance_until(&s, |s| s.stack.len() == 1));
    let thopters: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_token)
        .map(|o| o.id)
        .collect();
    let [thopter] = thopters[..] else {
        panic!("one Thopter")
    };
    assert_eq!(pt(&s, thopter), (1, 1));
    assert!(s.has_keyword(thopter, Keyword::Flying));
    let s = attack(&to_declare_attackers(&s), P0, &[thopter], P1);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(s.player(P1).life, 19);
    assert!(!s.has_keyword(thopter, Keyword::Haste));
    let s = Scenario::new().battlefield(P0, &[LOYAL_APPRENTICE]).build();
    assert_eq!(to_declare_attackers(&s).permanents().count(), 1);
}

/// Nesting Dragon: a land makes a 0/2 defender Egg, which hatches into a 2/2
/// flying Dragon with "{R}: +1/+0" as it dies.
#[test]
fn nesting_dragon_lays_eggs() {
    let s = Scenario::new()
        .battlefield(P0, &[NESTING_DRAGON])
        .hand(P0, &[MOUNTAIN, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&play_land(&s, P0, &MOUNTAIN));
    let tokens = |s: &GameState| -> Vec<ObjectId> {
        let tokens = s.permanents().filter(|o| o.card.is_token);
        tokens.map(|o| o.id).collect()
    };
    let egg = tokens(&s)[0];
    assert_eq!(pt(&s, egg), (0, 2));
    assert!(s.has_keyword(egg, Keyword::Defender));
    let s = resolve_stack(&play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(egg)]));
    let [dragon] = tokens(&s)[..] else {
        panic!("one Dragon")
    };
    assert_eq!(pt(&s, dragon), (2, 2));
    assert!(s.has_keyword(dragon, Keyword::Flying));
    let i = ability_index(&s, dragon, "+1/+0");
    let s = resolve_top(&activate(&s, P0, dragon, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, dragon), (3, 2));
}

/// Reality Scramble: the first card sharing a card type with the permanent
/// as it last existed (a Swamp Kormus Bell made a creature) is put onto the
/// battlefield, the rest on the bottom. Retrace.
#[test]
fn reality_scramble_swaps_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[KORMUS_BELL, SWAMP])
        .battlefield(P1, &[SOL_RING])
        .graveyard(P0, &[REALITY_SCRAMBLE])
        .hand(P0, &[FOREST])
        .library(P0, &[LIGHTNING_BOLT, BLACK_LOTUS, GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let card = s.find_in_graveyard(P0, &REALITY_SCRAMBLE).unwrap();
    let discard = Payment {
        additional: vec![AdditionalCost::Discard(s.player(P0).hand[0])],
        ..Payment::from_pool()
    };
    let ring = bf(&s, P1, &SOL_RING);
    assert!(cast_from(&s, P0, card, vec![Target::Object(ring)], discard.clone()).is_err());
    let swamp = bf(&s, P0, &SWAMP);
    let s = resolve_top(&cast_from(&s, P0, card, vec![Target::Object(swamp)], discard).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 4);
    let top = s.object(library[0]).unwrap();
    assert_eq!(top.card.oracle_id, Some(FOREST), "what wasn't revealed");
    assert!(find_in_library(&s, P0, &SWAMP).is_some());
    assert!(s.find_in_graveyard(P0, &REALITY_SCRAMBLE).is_some());
}

/// Reality Scramble's rulings: with nothing else to find, the permanent's
/// own card comes back; for a token, nothing.
#[test]
fn reality_scramble_finds_the_card_itself_or_nothing() {
    let egg = registry::card(&NESTING_DRAGON).unwrap();
    let mut token = egg.clone();
    token.is_token = true;
    for (permanent, found) in [(egg, true), (token, false)] {
        let s = Scenario::new()
            .permanent(P0, permanent)
            .hand(P0, &[REALITY_SCRAMBLE])
            .library(P0, &[LIGHTNING_BOLT, BLACK_LOTUS])
            .mana(P0, ManaType::Red, 4)
            .build();
        let dragon = named(&s, P0, "Nesting Dragon")[0];
        let s = play(&s, P0, &REALITY_SCRAMBLE, vec![Target::Object(dragon)]);
        assert_eq!(named(&s, P0, "Nesting Dragon").len(), found as usize);
        assert_eq!(s.player(P0).library.len(), 2);
    }
}

/// Saheeli's Directive with X = 3, an artifact tapped for improvise: artifact
/// cards with mana value 3 or less among the top three, the rest to the
/// graveyard.
#[test]
fn saheelis_directive_puts_artifacts_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[KORMUS_BELL])
        .hand(P0, &[SAHEELIS_DIRECTIVE])
        .library(P0, &[SOL_RING, JUGGERNAUT, HILL_GIANT, BLACK_LOTUS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let card = s.find_in_hand(P0, &SAHEELIS_DIRECTIVE).unwrap();
    let improvise = Payment {
        additional: vec![AdditionalCost::Improvise(vec![bf(&s, P0, &KORMUS_BELL)])],
        ..Payment::from_pool()
    };
    let action = GameAction::cast(P0, card).x(3).payment(improvise);
    let s = resolve_top(&act(&s, action.build()));
    let (ring, juggernaut) = (
        find_in_library(&s, P0, &SOL_RING).unwrap(),
        find_in_library(&s, P0, &JUGGERNAUT).unwrap(),
    );
    let refused = GameAction::ChooseObjects {
        player: P0,
        objects: vec![juggernaut],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![ring]);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 3, "two cards and the spell");
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Treasure Nabber: an artifact an opponent taps for mana is yours until the
/// end of your next turn: your turn after this one if they tap it during
/// yours. Your own artifacts, and one gone as it resolves, change nothing.
#[test]
fn treasure_nabber_borrows_until_the_end_of_your_next_turn() {
    for (active, turn, until) in [(P1, 2, 3), (P0, 3, 5)] {
        let s = Scenario::new()
            .turn(turn)
            .active_player(active)
            .battlefield(P0, &[TREASURE_NABBER, SOL_RING])
            .battlefield(P1, &[SOL_RING, BLACK_LOTUS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let theirs = bf(&s, P1, &SOL_RING);
        let s = if active == P0 {
            let own = bf(&s, P0, &SOL_RING);
            let s = activate(&s, P0, own, 0, vec![], Payment::default()).unwrap();
            assert!(s.stack.is_empty(), "not an opponent");
            act(&s, GameAction::pass(P0))
        } else {
            s
        };
        let lotus = bf(&s, P1, &BLACK_LOTUS);
        let gone = activate_for_mana(&s, P1, lotus, 0, Payment::default(), ManaType::Red).unwrap();
        let gone = resolve_stack(&gone);
        assert!(gone.find_on_battlefield(P0, &BLACK_LOTUS).is_none());
        let s = activate(&s, P1, theirs, 0, vec![], Payment::default()).unwrap();
        assert_eq!(s.stack.len(), 1);
        let s = resolve_top(&s);
        let holder = |s: &GameState| s.object(theirs).unwrap().controller;
        assert!(s.object(theirs).unwrap().tapped);
        assert_eq!(holder(&s), P0);
        let s = advance_until(&s, |s| s.turn.number == until && s.turn.step == Step::End);
        assert_eq!(holder(&s), P0);
        let s = advance_until(&s, |s| s.turn.number == until + 1);
        assert_eq!(holder(&s), P1);
    }
}

/// Varchild: the damaged player gets that many Survivors, which can't block
/// or attack Varchild's controller; when it leaves, its controller gets them.
#[test]
fn varchild_hands_out_survivors() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VARCHILD_BETRAYER_OF_KJELDOR, GRIZZLY_BEARS])
        .permanent(P1, test_jace())
        .hand(P0, &[UNSUMMON])
        .battlefield(P0, &[ISLAND])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let varchild = bf(&s, P0, &VARCHILD_BETRAYER_OF_KJELDOR);
    let s = hit_unblocked(&s, varchild);
    let s = resolve_stack(&s);
    let survivors: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_token && o.controller == P1)
        .map(|o| o.id)
        .collect();
    assert_eq!(survivors.len(), 3);
    assert!(
        survivors
            .iter()
            .all(|id| s.object(*id).unwrap().owner == P1)
    );
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P1, &survivors[..1], P0).is_err());
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bears], P1);
    let blocks = to_declare_blockers(&s);
    assert!(try_declare_blocks(&blocks, P1, &[(survivors[0], bears)]).is_err());
    let island = bf(&s, P0, &ISLAND);
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(varchild)],
        Payment::tap(&[island]),
    ));
    let s = resolve_top(&s);
    assert!(
        survivors
            .iter()
            .all(|id| s.object(*id).unwrap().controller == P0)
    );
}

/// Fury Storm copies the targeted spell, and is copied itself for each time
/// you've cast your commander.
#[test]
fn fury_storm_copies_a_spell_twice() {
    let s = Scenario::new()
        .card_in_command_zone(P0, test_commander())
        .card_in_hand(P0, with_commanders(&FURY_STORM))
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let storm = s.find_in_hand(P0, &FURY_STORM).unwrap();
    let s = resolve_top(&cast_from(&s, P0, s.command[0], vec![], Payment::default()).unwrap());
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let target = vec![Target::Object(spell_at(&bolt, 0))];
    let mut s = cast_from(&bolt, P0, storm, target, Payment::from_pool()).unwrap();
    // The copies keep their targets, but for the last Bolt.
    let mut asked = 0;
    while s.pending.is_some() || !s.stack.is_empty() {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => {
                asked += 1;
                let targets = match asked {
                    1 => vec![Target::Object(spell_at(&s, 0))],
                    2 => vec![Target::Player(P1)],
                    _ => vec![Target::Player(P0)],
                };
                choose_targets(&s, P0, targets)
            }
            Some(other) => panic!("unexpected {other:?}"),
            None => resolve_top(&s),
        };
    }
    assert_eq!(asked, 3);
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 14));
}

/// Emissary of Grudges redirects the chosen player's spell or ability, once,
/// if it targets you or a permanent you control.
#[test]
fn emissary_of_grudges_redirects_what_the_chosen_player_aims_at_you() {
    let s = Scenario::new()
        .hand(P0, &[EMISSARY_OF_GRUDGES])
        .battlefield(P1, &[PRODIGAL_SORCERER])
        .hand(P0, &[LIGHTNING_BOLT, HARMLESS_OFFERING])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = cast(&s, P0, &EMISSARY_OF_GRUDGES, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.pending.is_none(), "one opponent: chosen as it entered");
    let emissary = bf(&s, P0, &EMISSARY_OF_GRUDGES);
    let shown = |s: &GameState| s.view_for(P1).object(emissary).unwrap().chosen_player;
    assert_eq!(shown(&s), None, "secretly");
    let i = ability_index(&s, emissary, "Reveal the player");
    let redirect = |s: &GameState, by, what| {
        let on = vec![Target::Object(what)];
        activate(s, by, emissary, i, on, Payment::default())
    };
    let asks = |s: &GameState| {
        matches!(
            &s.pending,
            Some(Decision::EffectChoice {
                player: P0,
                choice: EffectChoice::NewTargets { .. },
                ..
            })
        )
    };
    let with_red = |s: &GameState, player| {
        let mut s = s.clone();
        s.player_mut(player).mana_pool.add(ManaType::Red, 1);
        s
    };
    let pass = |s: &GameState, by| apply(s, GameAction::pass(by), &ApplyFlags::NONE).unwrap();
    let sorcerer = bf(&s, P1, &PRODIGAL_SORCERER);

    // An opponent's spell aimed at you, sent back.
    let theirs = with_red(&pass(&s, P0), P1);
    let bolt = |at| cast(&theirs, P1, &LIGHTNING_BOLT, vec![at], Payment::from_pool());
    let at_you = pass(&bolt(Target::Player(P0)), P1);
    let revealed = redirect(&at_you, P0, spell_at(&at_you, 0)).unwrap();
    assert_eq!(shown(&revealed), Some(P1));
    let revealed = resolve_top(&revealed);
    assert!(asks(&revealed));
    let back = choose_targets(&revealed, P0, vec![Target::Player(P1)]);
    let back = resolve_top(&back);
    assert_eq!((back.player(P0).life, back.player(P1).life), (20, 17));

    // Only once.
    let again = pass(
        &cast(
            &with_red(&pass(&back, P0), P1),
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        ),
        P1,
    );
    assert!(redirect(&again, P0, spell_at(&again, 0)).is_err());

    // Aimed at itself, or at a permanent of the opponent's: nothing.
    let at_it = pass(&bolt(Target::Object(emissary)), P1);
    assert!(asks(&resolve_top(
        &redirect(&at_it, P0, spell_at(&at_it, 0)).unwrap()
    )));
    let elsewhere = pass(&bolt(Target::Object(sorcerer)), P1);
    let nothing = resolve_top(&redirect(&elsewhere, P0, spell_at(&elsewhere, 0)).unwrap());
    assert!(nothing.pending.is_none());
    assert_eq!(nothing.stack.len(), 1);

    // Your own spell aimed at you isn't the chosen player's.
    let own = cast(
        &with_red(&s, P0),
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let nothing = resolve_top(&redirect(&own, P0, spell_at(&own, 0)).unwrap());
    assert!(nothing.pending.is_none());

    // An ability.
    let ping = ability_index(&theirs, sorcerer, "1 damage");
    let on = vec![Target::Player(P0)];
    let pinged = activate(&theirs, P1, sorcerer, ping, on, Payment::default()).unwrap();
    let pinged = pass(&pinged, P1);
    let ability = pinged.stack[0].ability_id.unwrap();
    let pinged = resolve_top(&redirect(&pinged, P0, ability).unwrap());
    assert!(asks(&pinged));
    let pinged = choose_targets(&pinged, P0, vec![Target::Object(sorcerer)]);
    assert!(resolve_top(&pinged).object(sorcerer).is_none());

    // The choice is its first controller's to reveal.
    let given = with_red(&with_red(&with_red(&s, P0), P0), P0);
    let given = pass(&give_away(&given, P0, emissary), P0);
    let given = cast(
        &with_red(&given, P1),
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(redirect(&given, P1, spell_at(&given, 0)).is_err());
}
