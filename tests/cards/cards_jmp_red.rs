//! Behaviour tests for the red cards whose first printing in scope is in
//! Jumpstart (JMP): each test puts the card in a position and checks it
//! does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// How many permanents of this subtype the player controls.
fn of_type(s: &GameState, p: PlayerId, subtype: &str) -> usize {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().has_subtype(subtype))
        .count()
}

/// Casts the card from hand with the pool and resolves the stack (its enters
/// triggers with it) until a decision is asked for.
fn cast_all(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// Whether the opponent may declare this block.
fn can_block(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    try_declare_blocks(&to_declare_blockers(s), P1, &[(blocker, attacker)]).is_ok()
}

/// Goes on to this turn's end step, its triggers on the stack.
fn to_end_step(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::End)
}

/// Chained Brute: stays tapped in your untap step; {1} and another creature
/// untap it, only during your turn.
#[test]
fn chained_brute_untaps_for_a_sacrifice() {
    let build = |active: PlayerId| {
        Scenario::new()
            .turn(2)
            .active_player(active)
            .battlefield_tapped(P0, &[CHAINED_BRUTE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = build(P1);
    let brute = bf(&s, P0, &CHAINED_BRUTE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, brute, "Untap this creature");
    let on_theirs = act(&s, GameAction::pass(P1));
    assert!(activate(&on_theirs, P0, brute, i, vec![], sacrificing(bears)).is_err());
    let next = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    assert!(next.object(brute).unwrap().tapped);
    let s = build(P0);
    let brute = bf(&s, P0, &CHAINED_BRUTE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(activate(&s, P0, brute, i, vec![], sacrificing(brute)).is_err());
    let s = activate(&s, P0, brute, i, vec![], sacrificing(bears)).unwrap();
    assert!(!resolve_top(&s).object(brute).unwrap().tapped);
}

/// Immolating Gyre: X is the instants and sorceries in your graveyard, not
/// itself; your own creatures are spared.
#[test]
fn immolating_gyre_burns_what_you_dont_control() {
    let s = Scenario::new()
        .hand(P0, &[IMMOLATING_GYRE])
        .graveyard(P0, &[SHOCK, DIVINATION, FOREST])
        .graveyard(P1, &[SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, JACE_BELEREN])
        .mana(P0, ManaType::Red, 6)
        .build();
    let loyalty =
        |s: &GameState| s.object(bf(s, P1, &JACE_BELEREN)).unwrap().counters[&CounterKind::Loyalty];
    let before = loyalty(&s);
    let s = cast_all(&s, &IMMOLATING_GYRE, vec![]);
    assert_eq!(s.object(bf(&s, P1, &HILL_GIANT)).unwrap().damage, 2);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(loyalty(&s), before - 2);
    assert_eq!(s.player(P1).life, 20);
}

/// Lightning Phoenix: at your end step, {R} returns it from the graveyard if
/// an opponent was dealt 3 or more damage in all this turn.
#[test]
fn lightning_phoenix_returns_after_three_damage() {
    for (shocks, returns) in [(1, false), (2, true)] {
        let mut s = Scenario::new()
            .graveyard(P0, &[LIGHTNING_PHOENIX])
            .hand(P0, &vec![SHOCK; shocks])
            .mana(P0, ManaType::Red, shocks as u32)
            .battlefield(P0, &[MOUNTAIN])
            .build();
        for _ in 0..shocks {
            let shock = cast(
                &s,
                P0,
                &SHOCK,
                vec![Target::Player(P1)],
                Payment::from_pool(),
            );
            s = resolve_stack(&shock);
        }
        let s = to_end_step(&s);
        assert_eq!(s.stack.len(), usize::from(returns));
        if returns {
            let s = resolve_top(&s);
            let declined = pay(&s, P0, None);
            assert!(declined.find_in_graveyard(P0, &LIGHTNING_PHOENIX).is_some());
            let mountain = bf(&s, P0, &MOUNTAIN);
            let s = pay(&s, P0, Some(Payment::tap(&[mountain])));
            assert!(s.find_on_battlefield(P0, &LIGHTNING_PHOENIX).is_some());
        }
    }
}

/// It can't block.
#[test]
fn lightning_phoenix_cant_block() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[LIGHTNING_PHOENIX])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bears], P1);
    assert!(!can_block(&s, bf(&s, P1, &LIGHTNING_PHOENIX), bears));
}

/// Living Lightning: "When this creature dies, return target instant or
/// sorcery card from your graveyard to your hand", the spell that killed it
/// included.
#[test]
fn living_lightning_returns_the_spell_that_killed_it() {
    let s = Scenario::new()
        .battlefield(P0, &[LIVING_LIGHTNING])
        .hand(P0, &[SHOCK])
        .graveyard(P0, &[DIVINATION, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let lightning = bf(&s, P0, &LIVING_LIGHTNING);
    let s = cast_all(&s, &SHOCK, vec![obj(lightning)]);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let target = |t: ObjectId| GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(t)],
    };
    assert!(apply(&s, target(bears), &ApplyFlags::NONE).is_err());
    let s = resolve_stack(&act(&s, target(shock)));
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
}

/// Muxus, Goblin Grandee: every Goblin creature card of mana value 5 or less
/// among the top six enters; the rest go to the bottom.
#[test]
fn muxus_brings_every_small_goblin() {
    let s = Scenario::new()
        .hand(P0, &[MUXUS_GOBLIN_GRANDEE])
        .library(
            P0,
            &[
                GOBLIN_PIKER,
                FOREST,
                MUXUS_GOBLIN_GRANDEE,
                GRIZZLY_BEARS,
                SIEGE_GANG_COMMANDER,
                SHOCK,
                RAGING_GOBLIN,
            ],
        )
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = cast_all(&s, &MUXUS_GOBLIN_GRANDEE, vec![]);
    assert!(s.pending.is_none(), "no choice: all of them");
    assert!(s.find_on_battlefield(P0, &GOBLIN_PIKER).is_some());
    assert!(s.find_on_battlefield(P0, &SIEGE_GANG_COMMANDER).is_some());
    assert_eq!(
        s.find_all_on_battlefield(P0, &MUXUS_GOBLIN_GRANDEE).len(),
        1
    );
    assert_eq!(s.player(P0).library.len(), 5);
    let top = s.object(s.player(P0).library[0]).unwrap();
    assert_eq!(top.card.name, "Raging Goblin", "the seventh is now first");
}

/// "Whenever Muxus attacks, it gets +1/+1 until end of turn for each other
/// Goblin you control."
#[test]
fn muxus_attacks_with_the_goblins_behind_him() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                MUXUS_GOBLIN_GRANDEE,
                GOBLIN_PIKER,
                RAGING_GOBLIN,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[GOBLIN_PIKER])
        .build();
    let muxus = bf(&s, P0, &MUXUS_GOBLIN_GRANDEE);
    let s = resolve_stack(&attack(&s, P0, &[muxus], P1));
    assert_eq!(pt(&s, muxus), (6, 6));
}

/// Sethron, Hurloon General: a Minotaur token for itself and for another
/// nontoken Minotaur, not for a token or another creature; and the pump.
#[test]
fn sethron_raises_a_herd() {
    let s = plenty(
        Scenario::new().hand(
            P0,
            &[SETHRON_HURLOON_GENERAL, BORDERLAND_MINOTAUR, GRIZZLY_BEARS],
        ),
        P0,
    )
    .build();
    let s = cast_all(&s, &SETHRON_HURLOON_GENERAL, vec![]);
    let tokens = |s: &GameState| s.permanents().filter(|o| o.card.is_token).count();
    assert_eq!(tokens(&s), 1);
    let s = cast_all(&s, &GRIZZLY_BEARS, vec![]);
    assert_eq!(tokens(&s), 1);
    let s = cast_all(&s, &BORDERLAND_MINOTAUR, vec![]);
    assert_eq!(tokens(&s), 2);
    let s = plenty(Scenario::new(), P0).add_to(&s);
    let s = use_ability(
        &s,
        P0,
        &SETHRON_HURLOON_GENERAL,
        "Minotaurs you control",
        vec![],
    );
    let s = resolve_stack(&s.unwrap());
    let sethron = bf(&s, P0, &SETHRON_HURLOON_GENERAL);
    assert_eq!(pt(&s, sethron), (5, 4));
    let token = s.permanents().find(|o| o.card.is_token).unwrap().id;
    assert_eq!(pt(&s, token), (3, 3));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    for k in [Keyword::Menace, Keyword::Haste] {
        assert!(s.has_keyword(token, k) && s.has_keyword(sethron, k));
        assert!(!s.has_keyword(bears, k));
    }
}

/// Spiteful Prankster: first strike on your turn; 1 damage for each other
/// creature that dies, one that dies with it included.
#[test]
fn spiteful_prankster_pings_for_the_dead() {
    let sweep = CardDefinition::instant(OracleId::new("test-sweep"), "Sweep", "{0}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
    );
    let s = Scenario::new()
        .battlefield(P0, &[SPITEFUL_PRANKSTER, GRIZZLY_BEARS])
        .battlefield(P1, &[SPITEFUL_PRANKSTER])
        .card_in_hand(P0, sweep)
        .build();
    let mine = bf(&s, P0, &SPITEFUL_PRANKSTER);
    let theirs = bf(&s, P1, &SPITEFUL_PRANKSTER);
    assert!(s.has_keyword(mine, Keyword::FirstStrike));
    assert!(!s.has_keyword(theirs, Keyword::FirstStrike));
    let card = s.find_in_hand_named(P0, "Sweep").unwrap();
    let mut s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    while let Some(Decision::TriggerTargets { .. }) = &s.pending {
        let player = s.pending.as_ref().unwrap().player();
        let other = if player == P0 { P1 } else { P0 };
        s = choose_targets(&s, player, vec![Target::Player(other)]);
    }
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 18));
}

fn drawer(player: PlayerRef, n: i32) -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-drawer"), "Drawer", "{0}").spell(
        vec![],
        Effect::DrawCards {
            player,
            count: Amount::Fixed(n),
        },
    )
}

/// Zurzoth, Chaos Rider: a Devil for an opponent's first draw of a turn that
/// isn't theirs.
#[test]
fn zurzoth_makes_a_devil_for_an_off_turn_draw() {
    for (active, devils) in [(P0, 1), (P1, 0)] {
        let s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &[ZURZOTH_CHAOS_RIDER])
            .card_in_hand(active, drawer(PlayerRef::EachPlayer, 2))
            .library(P0, &[FOREST; 3])
            .library(P1, &[FOREST; 3])
            .build();
        let card = s.find_in_hand_named(active, "Drawer").unwrap();
        let s = cast_from(&s, active, card, vec![], Payment::default()).unwrap();
        let s = resolve_stack(&s);
        // Zurzoth is a Devil too.
        assert_eq!(of_type(&s, P0, "Devil"), 1 + devils);
    }
}

/// "Whenever one or more Devils you control attack one or more players, you
/// and those players each draw a card, then discard a card at random."
#[test]
fn zurzoth_rummages_for_both_when_devils_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ZURZOTH_CHAOS_RIDER, GRIZZLY_BEARS])
        .battlefield(P1, &[JACE_BELEREN])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[ISLAND, ISLAND])
        .build();
    let zurzoth = bf(&s, P0, &ZURZOTH_CHAOS_RIDER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let hit = resolve_stack(&attack(&s, P0, &[zurzoth, bears], P1));
    for p in [P0, P1] {
        assert_eq!(hit.player(p).library.len(), 1);
        assert_eq!(hit.player(p).graveyard.len(), 1);
        assert!(hit.player(p).hand.is_empty());
    }
    // Their first draw this turn, on yours: a Devil besides.
    assert_eq!(of_type(&hit, P0, "Devil"), 2);
    assert!(attack(&s, P0, &[bears], P1).stack.is_empty());
    let walker = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: zurzoth,
                target: AttackTarget::Planeswalker(bf(&s, P1, &JACE_BELEREN)),
            }],
        )
        .build(),
    );
    assert!(walker.stack.is_empty());
}
