//! The List (PLST): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn token(id: &OracleId) -> CardDefinition {
    cards::token(id).unwrap()
}

// ----- Curiosity Crafter -------------------------------------------------------------------

#[test]
fn curiosity_crafter_draws_for_creature_tokens() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CURIOSITY_CRAFTER, HILL_GIANT])
        .permanent(P0, token(&cards::token_ids::WOLF_2_2_GREEN))
        .permanent(P0, token(&cards::token_ids::BEAST_3_3_GREEN))
        .unknown_library(P0, 10)
        .unknown_hand(P0, 8)
        .build();
    let attackers: Vec<ObjectId> = s.permanents().map(|o| o.id).collect();
    let s = attack(&s, P0, &attackers, P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 2, "once for each token");
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).hand.len(), 10);
    // No maximum hand size.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.player(P0).hand.len(), 10);
}

// ----- Dazzling Sphinx ---------------------------------------------------------------------

fn sphinx_hits() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[DAZZLING_SPHINX])
        .library(P1, &[FOREST, GRIZZLY_BEARS, LIGHTNING_BOLT, SHOCK])
        .build();
    resolve_top(&hit_unblocked(&s, bf(&s, P0, &DAZZLING_SPHINX)))
}

#[test]
fn dazzling_sphinx_casts_their_spell_free() {
    let s = sphinx_hits();
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.exile.len(), 3);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    // The others go under their library as the ability finishes.
    assert!(s.exile.is_empty());
    assert_eq!(s.player(P1).library.len(), 3);
    assert_eq!(
        s.player(P1).library.first(),
        find_in_library(&s, P1, &SHOCK).as_ref()
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 13);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

/// A card not cast goes to the bottom with the rest, not kept for later.
#[test]
fn dazzling_sphinx_may_decline() {
    let s = option(&sphinx_hits(), P0, 0);
    assert!(s.exile.is_empty());
    assert_eq!(s.player(P1).library.len(), 4);
    assert_eq!(
        s.player(P1).library.first(),
        find_in_library(&s, P1, &SHOCK).as_ref()
    );
}

// ----- Deekah, Fractal Theorist ------------------------------------------------------------

fn fractals(s: &GameState) -> Vec<(i32, i32)> {
    let mut all: Vec<(i32, i32)> = s
        .permanents()
        .filter(|o| o.card.name == "Fractal Token")
        .map(|o| pt(s, o.id))
        .collect();
    all.sort();
    all
}

#[test]
fn deekah_makes_fractals_the_size_of_the_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[DEEKAH_FRACTAL_THEORIST])
        .hand(P0, &[DIVINATION, TWINCAST, MEMNITE])
        .hand(P0, &[BRAINGEYSER])
        .unknown_library(P0, 20)
        .mana(P0, ManaType::Blue, 9)
        .build();
    let s = play(&s, P0, &MEMNITE, vec![]);
    assert!(s.stack.is_empty());
    let one = resolve_stack(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert_eq!(fractals(&one), [(3, 3)]);
    // X counts on the stack.
    let x = cast_x(
        &s,
        P0,
        &BRAINGEYSER,
        vec![Target::Player(P0)],
        4,
        Payment::from_pool(),
    );
    assert_eq!(fractals(&resolve_stack(&x)), [(6, 6)]);
}

/// Copying a spell triggers it too, with the copy's mana value.
#[test]
fn deekah_sees_copies() {
    let s = Scenario::new()
        .battlefield(P0, &[DEEKAH_FRACTAL_THEORIST])
        .hand(P0, &[LIGHTNING_BOLT, TWINCAST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = cast(&s, P0, &TWINCAST, vec![obj(bolt)], Payment::from_pool());
    let mut s = resolve_stack(&s);
    while s.pending.is_some() {
        s = resolve_stack(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    }
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(fractals(&s), [(1, 1), (1, 1), (2, 2)]);
}

#[test]
fn deekah_slips_a_token_past_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[DEEKAH_FRACTAL_THEORIST])
        .permanent(P0, token(&cards::token_ids::WOLF_2_2_GREEN))
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let deekah = bf(&s, P0, &DEEKAH_FRACTAL_THEORIST);
    let giant = bf(&s, P1, &HILL_GIANT);
    let wolf = s
        .permanents()
        .find(|o| o.card.name == "Wolf Token")
        .unwrap()
        .id;
    let with = |id| {
        use_ability(
            &s,
            P0,
            &DEEKAH_FRACTAL_THEORIST,
            "can't be blocked",
            vec![obj(id)],
        )
    };
    assert!(with(deekah).is_err());
    let s = resolve_top(&with(wolf).unwrap());
    let s = attack(&to_declare_attackers(&s), P0, &[wolf, deekah], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giant, wolf)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, deekah)]).is_ok());
}

// ----- Drown in Dreams ---------------------------------------------------------------------

/// One mode: nobody has a commander in these games.
#[test]
fn drown_in_dreams_draws_or_mills_twice() {
    let s = Scenario::new()
        .hand(P0, &[DROWN_IN_DREAMS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let card = s.find_in_hand(P0, &DROWN_IN_DREAMS).unwrap();
    let with = |modes: Vec<usize>, targets: Vec<Target>| {
        let action = GameAction::cast(P0, card)
            .targets(targets)
            .x(3)
            .payment(Payment::from_pool());
        let action = match modes[..] {
            [one] => action.mode(one),
            _ => action.modes(modes),
        };
        apply(&s, action.build(), &ApplyFlags::NONE)
    };
    let drew = resolve_top(&with(vec![0], vec![Target::Player(P0)]).unwrap());
    assert_eq!(drew.player(P0).hand.len(), 3);
    let milled = resolve_top(&with(vec![1], vec![Target::Player(P1)]).unwrap());
    assert_eq!(milled.player(P1).graveyard.len(), 6);
    let both = vec![Target::Player(P0), Target::Player(P1)];
    assert!(with(vec![0, 1], both).is_err());
}

fn refuses_target(s: &GameState, player: PlayerId, target: ObjectId) -> bool {
    let action = GameAction::ChooseTargets {
        player,
        targets: vec![Target::Object(target)],
    };
    apply(s, action, &ApplyFlags::NONE).is_err()
}

/// It triggers as it enters and for a spell with mana value 6 (before that
/// spell resolves), not 5; the return is optional.
#[test]
fn brinelin_returns_a_nonland_permanent() {
    let s = Scenario::new()
        .hand(P0, &[BRINELIN_THE_MOON_KRAKEN, SHIVAN_DRAGON, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Blue, 8)
        .mana(P0, ManaType::Red, 6)
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let forest = bf(&s, P1, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRINELIN_THE_MOON_KRAKEN,
        vec![],
        Payment::from_pool(),
    ));
    assert!(refuses_target(&s, P0, forest));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let s = option(&s, P0, 0);
    assert!(s.object(bears).is_some_and(|o| o.is_on_battlefield()));

    let s = Scenario::new().mana(P0, ManaType::Red, 6).add_to(&s);
    let dragon = cast(&s, P0, &SHIVAN_DRAGON, vec![], Payment::from_pool());
    let t = resolve_top(&choose_targets(&dragon, P0, vec![Target::Object(bears)]));
    let t = option(&t, P0, 1);
    assert!(t.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(t.stack.len(), 1, "Shivan Dragon hasn't resolved");

    let s = Scenario::new().mana(P0, ManaType::White, 5).add_to(&s);
    let s = cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool());
    assert!(s.pending.is_none() && s.stack.len() == 1);
}

/// No commander: a spell targeting Esior itself costs what it says.
#[test]
fn esior_taxes_only_spells_that_target_a_commander() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ESIOR_WARDWING_FAMILIAR])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let esior = bf(&s, P0, &ESIOR_WARDWING_FAMILIAR);
    let s = play(&s, P1, &SHOCK, vec![Target::Object(esior)]);
    assert_eq!(s.object(esior).unwrap().damage, 2);
}

/// Cards discarded or milled this turn, in any graveyard, not one that was
/// there before or a spell that resolved.
#[test]
fn ghost_of_ramirez_returns_a_discarded_or_milled_card() {
    let s = Scenario::new()
        .battlefield(P0, &[GHOST_OF_RAMIREZ_DEPIETRO])
        .battlefield(P1, &[GIANT_SPIDER, GRIZZLY_BEARS])
        .graveyard(P1, &[SHIVAN_DRAGON])
        .hand(P0, &[MIND_ROT, THOUGHT_SCOUR])
        .hand(P1, &[SERRA_ANGEL, FOREST])
        .library(P0, &[AIR_ELEMENTAL, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let ghost = bf(&s, P0, &GHOST_OF_RAMIREZ_DEPIETRO);
    let spider = bf(&s, P1, &GIANT_SPIDER);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &MIND_ROT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = Scenario::new().mana(P0, ManaType::Blue, 1).add_to(&s);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &THOUGHT_SCOUR,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[ghost], P1));
    assert!(
        try_declare_blocks(&s, P1, &[(spider, ghost)]).is_err(),
        "toughness 4"
    );
    let s = try_declare_blocks(&s, P1, &[]).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some());
    let card = |p, id: OracleId| s.find_in_graveyard(p, &id).unwrap();
    assert!(refuses_target(&s, P0, card(P1, SHIVAN_DRAGON)));
    assert!(refuses_target(&s, P0, card(P0, MIND_ROT)));

    let angel = vec![Target::Object(card(P1, SERRA_ANGEL))];
    let t = resolve_top(&choose_targets(&s, P0, angel));
    assert!(t.find_in_hand(P1, &SERRA_ANGEL).is_some());
    let air = vec![Target::Object(card(P0, AIR_ELEMENTAL))];
    let t = resolve_top(&choose_targets(&s, P0, air));
    assert!(t.find_in_hand(P0, &AIR_ELEMENTAL).is_some());
}

/// X artifacts tapped, X cards looked at: one to the hand, the rest to the
/// graveyard.
#[test]
fn glacian_looks_at_a_card_for_each_artifact_tapped() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[GLACIAN_POWERSTONE_ENGINEER, SOL_RING, HOWLING_MINE, MEMNITE],
        )
        .library(P0, &[ISLAND, SHOCK, FOREST, SWAMP])
        .build();
    let glacian = bf(&s, P0, &GLACIAN_POWERSTONE_ENGINEER);
    let i = ability_index(&s, glacian, "Look at the top X");
    let artifacts = [&SOL_RING, &HOWLING_MINE, &MEMNITE].map(|c| bf(&s, P0, c));
    let paid = Payment {
        additional: vec![AdditionalCost::Tap(artifacts.to_vec())],
        ..Payment::default()
    };
    let s = resolve_top(&activate_x(&s, P0, glacian, i, vec![], paid, 3).unwrap());
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// It keeps the "legend rule" exception as a copy, so the original and the
/// copy both stay; only your creature may be copied, and it may enter as
/// itself.
#[test]
fn sakashima_copies_a_legend_and_both_stay() {
    let s = Scenario::new()
        .hand(P0, &[SAKASHIMA_OF_A_THOUSAND_FACES])
        .battlefield(P0, &[ISAMARU_HOUND_OF_KONDA])
        .battlefield(P1, &[SHIVAN_DRAGON])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let isamaru = bf(&s, P0, &ISAMARU_HOUND_OF_KONDA);
    let dragon = bf(&s, P1, &SHIVAN_DRAGON);
    let s = play(&s, P0, &SAKASHIMA_OF_A_THOUSAND_FACES, vec![]);
    let refused = GameAction::ChooseObjects {
        player: P0,
        objects: vec![dragon],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());

    let itself = choose(&s, P0, vec![]);
    let sakashima = bf(&itself, P0, &SAKASHIMA_OF_A_THOUSAND_FACES);
    assert_eq!(pt(&itself, sakashima), (3, 1));

    let s = act(&choose(&s, P0, vec![isamaru]), GameAction::pass(P0));
    assert!(s.pending.is_none(), "no legend rule: {:?}", s.pending);
    let dogs: Vec<ObjectId> = s
        .permanents()
        .filter(|o| face_name(&s, o.id) == "Isamaru, Hound of Konda")
        .map(|o| o.id)
        .collect();
    assert_eq!(dogs.len(), 2);
    assert!(dogs.iter().all(|d| pt(&s, *d) == (2, 2)));
}

/// "At the beginning of your upkeep, you gain 1 life."
fn upkeep_gainer() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-upkeep-gainer"), "Upkeep Gainer", "{1}")
        .with_ability(
            Ability::triggered(Trigger::your_upkeep(), vec![], Effect::gain_life(1))
                .with_text("At the beginning of your upkeep, you gain 1 life."),
        )
}

/// After the postcombat main phase comes a whole beginning phase: everything
/// untaps, upkeep triggers trigger, a card is drawn; then the ending phase,
/// all in the same turn.
#[test]
fn sphinx_of_the_second_sun_adds_a_beginning_phase() {
    let s = Scenario::new()
        .turn(3)
        .battlefield(P0, &[SPHINX_OF_THE_SECOND_SUN])
        .battlefield_tapped(P0, &[ISLAND])
        .battlefield_tapped(P1, &[FOREST])
        .permanent(P0, upkeep_gainer())
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let island = bf(&s, P0, &ISLAND);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.turn.step, Step::PostcombatMain);
    assert!(s.object(island).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep);
    assert!(!s.object(island).unwrap().tapped);
    assert!(s.object(bf(&s, P1, &FOREST)).unwrap().tapped);
    assert_eq!(s.stack.len(), 1, "the upkeep trigger");
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (21, 1));
    let s = advance_until(&s, |s| s.turn.step != Step::Draw);
    assert_eq!((s.turn.step, s.turn.number), (Step::End, 3));
    let s = advance_until(&s, |s| s.turn.number == 4);
    assert_eq!(s.turn.active_player, P1);
}

/// Another creature attacking the same player gains flying; the
/// planeswalker's attacker isn't a legal target. The encore token does it
/// again.
#[test]
fn kitesail_skirmisher_lifts_a_fellow_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[KITESAIL_SKIRMISHER, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[JACE_BELEREN])
        .step(Step::DeclareAttackers)
        .build();
    let skirmisher = bf(&s, P0, &KITESAIL_SKIRMISHER);
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let jace = AttackTarget::Planeswalker(bf(&s, P1, &JACE_BELEREN));
    let player = AttackTarget::Player(P1);
    let attackers = [(skirmisher, player), (bears, player), (giant, jace)]
        .map(|(attacker, target)| AttackDeclaration { attacker, target });
    let s = act(
        &s,
        GameAction::declare_attackers(P0, attackers.to_vec()).build(),
    );
    assert!(refuses_target(&s, P0, giant) && refuses_target(&s, P0, skirmisher));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.has_keyword(bears, Keyword::Flying));
    let s = Scenario::new()
        .graveyard(P0, &[KITESAIL_SKIRMISHER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let card = s.find_in_graveyard(P0, &KITESAIL_SKIRMISHER).unwrap();
    let i = ability_index(&s, card, "Encore");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let token = bf(&s, P0, &KITESAIL_SKIRMISHER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P0, &[token, bears], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Player 0 declaring attackers with these creatures, with mana of every
/// kind.
fn attacking(cards: &[OracleId]) -> Scenario {
    plenty(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, cards)
            .unknown_library(P0, 9)
            .unknown_library(P1, 9),
        P0,
    )
}

// ----- Plagon, Lord of the Beach -------------------------------------------------

/// "When Plagon enters, draw a card for each creature you control with
/// toughness greater than its power.": Plagon itself is one.
#[test]
fn plagon_lord_of_the_beach_draws_for_sturdy_creatures() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[WALL_OF_OMENS, GRIZZLY_BEARS, GOBLIN_PIKER])
            .battlefield(P1, &[WALL_OF_OMENS])
            .hand(P0, &[PLAGON_LORD_OF_THE_BEACH])
            .unknown_library(P0, 5),
        P0,
    )
    .build();
    let s = resolve_top(&play(&s, P0, &PLAGON_LORD_OF_THE_BEACH, vec![]));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// "{W/U}: Target creature you control assigns combat damage equal to its
/// toughness rather than its power this turn."
#[test]
fn plagon_lord_of_the_beach_hits_with_toughness() {
    let s = attacking(&[PLAGON_LORD_OF_THE_BEACH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let plagon = bf(&s, P0, &PLAGON_LORD_OF_THE_BEACH);
    let s = attack(&s, P0, &[plagon], P1);
    let on = |t| {
        use_ability(
            &s,
            P0,
            &PLAGON_LORD_OF_THE_BEACH,
            "assigns combat damage",
            vec![Target::Object(t)],
        )
    };
    assert!(on(bf(&s, P1, &GRIZZLY_BEARS)).is_err());
    let after = |s: &GameState| {
        advance_until(s, |s| s.turn.step == Step::EndOfCombat)
            .player(P1)
            .life
    };
    assert_eq!(after(&s), 20);
    assert_eq!(after(&resolve_top(&on(plagon).unwrap())), 17);
}

/// P0's next upkeep, with `court`'s trigger waiting (for its targets, if it
/// has any).
fn to_upkeep(s: Scenario) -> GameState {
    let s = s
        .turn(2)
        .active_player(P1)
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    advance_until(&s, |s| {
        s.turn.active_player == P0 && (s.pending.is_some() || !s.stack.is_empty())
    })
}

/// Court of Vantress: "choose up to one other target enchantment or artifact.
/// If you're the monarch, you may create a token that's a copy of it."
#[test]
fn court_of_vantress_copies_for_the_monarch() {
    let s = to_upkeep(
        Scenario::new()
            .monarch(P0)
            .battlefield(P0, &[COURT_OF_VANTRESS])
            .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS]),
    );
    // Not itself, and not a creature.
    for id in [bf(&s, P0, &COURT_OF_VANTRESS), bf(&s, P1, &GRIZZLY_BEARS)] {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(id)],
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let ring = Target::Object(bf(&s, P1, &SOL_RING));
    let s = resolve_top(&choose_targets(&s, P0, vec![ring]));
    let declined = option(&s, P0, 0);
    assert!(declined.find_on_battlefield(P0, &SOL_RING).is_none());
    let s = option(&s, P0, 1);
    let token = bf(&s, P0, &SOL_RING);
    assert!(s.object(token).unwrap().card.is_token);
    assert!(s.find_on_battlefield(P0, &COURT_OF_VANTRESS).is_some());
}

/// "If you're not the monarch, you may have this enchantment become a copy of
/// it, except it has this ability." The copy keeps copying in later upkeeps.
#[test]
fn court_of_vantress_becomes_a_copy_that_keeps_the_ability() {
    let s = to_upkeep(
        Scenario::new()
            .monarch(P1)
            .battlefield(P0, &[COURT_OF_VANTRESS])
            .battlefield(P1, &[SOL_RING, HOWLING_MINE]),
    );
    let court = bf(&s, P0, &COURT_OF_VANTRESS);
    let become_ = |s: &GameState, card: &OracleId| {
        let target = Target::Object(bf(s, P1, card));
        option(&resolve_top(&choose_targets(s, P0, vec![target])), P0, 1)
    };
    let s = become_(&s, &SOL_RING);
    let copy = s.characteristics(court).unwrap();
    assert_eq!(copy.name, "Sol Ring");
    // The artifact's own ability and this one; the first Court ability isn't
    // copied over.
    assert_eq!(copy.abilities.len(), 2);
    // It isn't a copy of a creature or enchantment any more.
    assert!(!copy.has_type(CardType::Enchantment));
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.pending.is_none());
    let s = advance_until(&s, |s| s.turn.active_player == P0 && s.pending.is_some());
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = become_(&s, &HOWLING_MINE);
    assert_eq!(s.characteristics(court).unwrap().name, "Howling Mine");
}

/// The monarch's creatures can't block it; another player's can.
#[test]
fn azure_fleet_admiral_is_unblockable_by_the_monarch() {
    let s = Scenario::new()
        .hand(P0, &[AZURE_FLEET_ADMIRAL])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&play(&s, P0, &AZURE_FLEET_ADMIRAL, vec![]));
    assert_eq!(s.monarch, Some(P0));
    for (monarch, blocked) in [(P0, true), (P1, false)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[AZURE_FLEET_ADMIRAL])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .monarch(monarch)
            .build();
        let admiral = bf(&s, P0, &AZURE_FLEET_ADMIRAL);
        let s = to_declare_blockers(&attack(&s, P0, &[admiral], P1));
        let block = try_declare_blocks(&s, P1, &[(bf(&s, P1, &GRIZZLY_BEARS), admiral)]);
        assert_eq!(block.is_ok(), blocked);
    }
}

/// The creature stays tapped through its controller's untap step until that
/// player is the monarch.
#[test]
fn fall_from_favor_holds_a_creature_down_until_its_controller_is_the_monarch() {
    let s = Scenario::new()
        .hand(P0, &[FALL_FROM_FAVOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&play(&s, P0, &FALL_FROM_FAVOR, vec![Target::Object(bears)]));
    assert_eq!(s.monarch, Some(P0));
    let tapped = |s: &GameState| s.object(bears).unwrap().tapped;
    assert!(tapped(&s));
    let their_upkeep = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.active_player == P1 && s.turn.step == Step::Upkeep
        })
    };
    assert!(tapped(&their_upkeep(&s)));
    let mut s = s;
    s.monarch = Some(P1);
    assert!(!tapped(&their_upkeep(&s)));
}

/// Each has the other's rules text for as long as the enchantment stays,
/// whatever becomes of the other creature; not with one target gone.
#[test]
fn exchange_of_words_swaps_text_boxes_while_it_stays() {
    let s = Scenario::new()
        .hand(P0, &[EXCHANGE_OF_WORDS])
        .mana(P0, ManaType::Blue, 3)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let (bears, angel) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &SERRA_ANGEL));
    let s = play(&s, P0, &EXCHANGE_OF_WORDS, vec![]);
    let s = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(angel)]);
    let shock = |s: &GameState, target: ObjectId| {
        let s = Scenario::new()
            .hand(P0, &[SHOCK])
            .mana(P0, ManaType::Red, 1)
            .add_to(s);
        play(&s, P0, &SHOCK, vec![Target::Object(target)])
    };
    let too_late = resolve_stack(&shock(&s, bears));
    assert!(too_late.has_keyword(angel, Keyword::Flying));
    let s = resolve_top(&s);
    let flies = |s: &GameState, id: ObjectId| s.has_keyword(id, Keyword::Flying);
    assert!(flies(&s, bears) && !flies(&s, angel));
    assert_eq!((pt(&s, bears), pt(&s, angel)), ((2, 2), (4, 4)));
    let alone = shock(&s, bears);
    assert!(alone.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(!flies(&alone, angel));
    let next = to_next_turn(&Scenario::new().unknown_library(P1, 2).add_to(&s));
    assert!(flies(&next, bears), "not only this turn");
    let words = bf(&s, P0, &EXCHANGE_OF_WORDS);
    let s = Scenario::new()
        .hand(P0, &[DISENCHANT])
        .mana(P0, ManaType::White, 2)
        .add_to(&s);
    let s = play(&s, P0, &DISENCHANT, vec![Target::Object(words)]);
    assert!(!flies(&s, bears) && flies(&s, angel));
}
