//! Behaviour tests for the black Commander Masters (CMM) cards, each
//! checked against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Cacophony Unleashed: "When this enchantment enters, if you cast it,
/// destroy all nonenchantment creatures", and it becomes a legendary 6/6
/// Nightmare God creature with menace and deathtouch until end of turn.
#[test]
fn cacophony_unleashed_destroys_nonenchantment_creatures_and_awakens() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS, COURSER_OF_KRUPHIX])
        .battlefield(P1, &[CRAW_WURM])
        .hand(P0, &[CACOPHONY_UNLEASHED])
        .unknown_library(P1, 3)
        .build();
    let s = play(&s, P0, &CACOPHONY_UNLEASHED, vec![]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &CRAW_WURM).is_some());
    bf(&s, P0, &COURSER_OF_KRUPHIX);
    let it = bf(&s, P0, &CACOPHONY_UNLEASHED);
    assert_eq!(pt(&s, it), (6, 6));
    let c = s.characteristics(it).unwrap();
    assert!(c.types.contains(&CardType::Enchantment));
    assert!(c.has_subtype("Nightmare") && c.has_subtype("God"));
    assert!(c.supertypes.contains(&Supertype::Legendary));
    assert!(s.has_keyword(it, Keyword::Menace));
    assert!(s.has_keyword(it, Keyword::Deathtouch));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.is_creature(it));
    assert!(s.characteristics(it).unwrap().supertypes.is_empty());
}

/// Cacophony Unleashed: another enchantment you control entering awakens
/// it; put onto the battlefield without being cast, it destroys nothing.
#[test]
fn cacophony_unleashed_not_cast_destroys_nothing() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CACOPHONY_UNLEASHED, GRIZZLY_BEARS])
        .hand(P0, &[GLORIOUS_ANTHEM, CLOUDSHIFT])
        .build();
    let s = resolve_top(&play(&s, P0, &GLORIOUS_ANTHEM, vec![]));
    let it = bf(&s, P0, &CACOPHONY_UNLEASHED);
    // 6/6, and the Anthem.
    assert_eq!(pt(&s, it), (7, 7));
    let s = play(&s, P0, &CLOUDSHIFT, vec![obj(it)]);
    assert_eq!(s.stack.len(), 1, "only the second ability");
    let s = resolve_stack(&s);
    bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.is_creature(bf(&s, P0, &CACOPHONY_UNLEASHED)));
}

fn for_life() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::default()
    }
}

/// Demon of Fate's Design: "Once during each of your turns, you may cast
/// an enchantment spell by paying life equal to its mana value rather than
/// paying its mana cost."
#[test]
fn demon_of_fates_design_casts_an_enchantment_for_life_once() {
    let s = Scenario::new()
        .battlefield(P0, &[DEMON_OF_FATES_DESIGN])
        .hand(P0, &[GLORIOUS_ANTHEM, HOWLPACK_RESURGENCE, GRIZZLY_BEARS])
        .build();
    // Not a creature spell that isn't an enchantment.
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], for_life()).is_err());
    let s = resolve_top(&cast(&s, P0, &GLORIOUS_ANTHEM, vec![], for_life()));
    bf(&s, P0, &GLORIOUS_ANTHEM);
    assert_eq!(s.player(P0).life, 17);
    assert!(try_cast(&s, P0, &HOWLPACK_RESURGENCE, vec![], for_life()).is_err());
}

/// Demon of Fate's Design: only during your turn, and only with that much
/// life (rule 119.4).
#[test]
fn demon_of_fates_design_needs_your_turn_and_the_life() {
    let at = |active: PlayerId, life: i32| {
        let s = Scenario::new()
            .active_player(active)
            .life(P0, life)
            .battlefield(P0, &[DEMON_OF_FATES_DESIGN])
            .hand(P0, &[HOWLPACK_RESURGENCE])
            .build();
        let s = if active == P1 {
            act(&s, GameAction::pass(P1))
        } else {
            s
        };
        try_cast(&s, P0, &HOWLPACK_RESURGENCE, vec![], for_life())
    };
    assert_eq!(at(P0, 4).unwrap().player(P0).life, 1);
    assert!(at(P0, 2).is_err());
    assert!(at(P1, 20).is_err());
}

/// Ruling: "If you cast a spell with {X} in its mana cost this way, the
/// only legal choice for X is 0."
#[test]
fn demon_of_fates_design_casts_x_spells_for_zero() {
    let s = Scenario::new()
        .battlefield(P0, &[DEMON_OF_FATES_DESIGN])
        .hand(P0, &[MANA_BLOOM])
        .build();
    let bloom = s.find_in_hand(P0, &MANA_BLOOM).unwrap();
    let with_x = |x| {
        apply(
            &s,
            GameAction::cast(P0, bloom).x(x).payment(for_life()).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(with_x(1).is_err());
    assert_eq!(with_x(0).unwrap().player(P0).life, 19);
}

/// Demon of Fate's Design: "{2}{B}, Sacrifice another enchantment: This
/// creature gets +X/+0 until end of turn, where X is the sacrificed
/// enchantment's mana value."
#[test]
fn demon_of_fates_design_grows_by_the_sacrificed_mana_value() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[DEMON_OF_FATES_DESIGN, HOWLPACK_RESURGENCE])
        .build();
    let demon = bf(&s, P0, &DEMON_OF_FATES_DESIGN);
    let i = ability_index(&s, demon, "Sacrifice another");
    let other = bf(&s, P0, &HOWLPACK_RESURGENCE);
    assert!(activate(&s, P0, demon, i, vec![], sacrificing(demon)).is_err());
    let s = resolve_top(&activate(&s, P0, demon, i, vec![], sacrificing(other)).unwrap());
    assert_eq!(pt(&s, demon), (9, 6));
    assert!(s.find_in_graveyard(P0, &HOWLPACK_RESURGENCE).is_some());
}

/// Lazotep Sliver: "Whenever a nontoken Sliver you control dies, amass
/// Slivers 2": a 0/0 black Sliver Army with two +1/+1 counters.
#[test]
fn lazotep_sliver_amasses_for_each_nontoken_sliver_that_dies() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LAZOTEP_SLIVER, METALLIC_SLIVER, GRIZZLY_BEARS])
        .permanent(
            P0,
            CardDefinition::creature_token("Sliver", &[], &["Sliver"], 1, 1),
        )
        .hand(P0, &[MURDER])
        .build();
    let kill = |id| play(&s, P0, &MURDER, vec![obj(id)]);
    let token = s.find_on_battlefield_named(P0, "Sliver Token").unwrap();
    assert!(kill(token).stack.is_empty());
    assert!(kill(bf(&s, P0, &GRIZZLY_BEARS)).stack.is_empty());
    // Itself included.
    for sliver in [METALLIC_SLIVER, LAZOTEP_SLIVER] {
        let s = resolve_stack(&kill(bf(&s, P0, &sliver)));
        let army = s
            .find_on_battlefield_named(P0, "Sliver Army Token")
            .unwrap();
        assert_eq!(pt(&s, army), (2, 2));
        let c = s.characteristics(army).unwrap();
        assert!(c.has_subtype("Sliver") && c.has_subtype("Army"));
        assert_eq!(c.colors, vec![Color::Black]);
    }
}

/// Lazotep Sliver: "Sliver creatures you control have afflict 2."
#[test]
fn lazotep_sliver_gives_slivers_afflict() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LAZOTEP_SLIVER, METALLIC_SLIVER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let sliver = bf(&s, P0, &METALLIC_SLIVER);
    let s = to_declare_blockers(&attack(&s, P0, &[sliver], P1));
    let s = resolve_top(&block(&s, P1, bf(&s, P1, &GRIZZLY_BEARS), sliver));
    assert_eq!(s.player(P1).life, 18);
}

/// Ghoulish Impetus: +1/+1, deathtouch and goaded while it enchants the
/// creature; when that dies, the Aura comes back at the next end step on
/// another creature.
#[test]
fn ghoulish_impetus_goads_and_comes_back() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[GHOULISH_IMPETUS, LIGHTNING_BOLT])
        .build();
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let play = |s: &GameState, card: &OracleId| {
        resolve_top(&cast(s, P0, card, vec![obj(bears)], Payment::from_pool()))
    };
    let s = play(&s, &GHOULISH_IMPETUS);
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    assert_eq!(s.goaders(bears), vec![P0]);
    let s = resolve_stack(&play(&s, &LIGHTNING_BOLT));
    assert!(s.find_in_graveyard(P0, &GHOULISH_IMPETUS).is_some());
    let s = through_end_step(&s);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![giant])
    } else {
        s
    };
    let aura = bf(&s, P0, &GHOULISH_IMPETUS);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(giant));
    assert_eq!(s.goaders(giant), vec![P0]);
}

// ----- Cunning Rhetoric --------------------------------------------------------------------

/// One trigger for the whole attack; the card stays playable, with any mana,
/// on later turns.
#[test]
fn cunning_rhetoric_takes_the_attackers_top_card() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CUNNING_RHETORIC])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P1, &[LIGHTNING_BOLT, SHOCK])
        .build();
    let attackers = [bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT)];
    let s = attack(&s, P1, &attackers, P0);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert!(find_in_library(&s, P1, &SHOCK).is_some());
    // Its owner may not cast it, and you may with mana of any color.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .add_to(&s);
    assert!(cast_from(&s, P1, bolt, vec![Target::Player(P0)], Payment::from_pool()).is_err());
    let s = act(&s, GameAction::pass(P1));
    let now = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    assert_eq!(resolve_top(&now).player(P1).life, 17);
    // For as long as it remains exiled.
    let later = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let later = Scenario::new().mana(P0, ManaType::White, 1).add_to(&later);
    let later = cast_from(
        &later,
        P0,
        bolt,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(resolve_top(&later).player(P1).life, 17);
}

/// Your own attacks don't trigger it, and a land taken needs a land play on
/// your own turn.
#[test]
fn cunning_rhetoric_and_a_land() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CUNNING_RHETORIC, GRIZZLY_BEARS])
        .build();
    let s = attack(&s, P0, &[bf(&s, P0, &GRIZZLY_BEARS)], P1);
    assert!(s.stack.is_empty());

    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CUNNING_RHETORIC])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P1, &[FOREST])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&attack(&s, P1, &[bf(&s, P1, &GRIZZLY_BEARS)], P0));
    let land = exiled(&s, &FOREST);
    let mine = act(&s, GameAction::pass(P1));
    let play = GameAction::play_land(P0, land).build();
    assert!(apply(&mine, play.clone(), &ApplyFlags::NONE).is_err());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    assert!(act(&s, play).find_on_battlefield(P0, &FOREST).is_some());
}

// ----- Gorex, the Tombshell ----------------------------------------------------------------

fn exiling(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: ids.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::from_pool()
    }
}

/// Each creature card exiled saves {2}, never the {B}{B}, and more than three
/// may be exiled; only creature cards of yours.
#[test]
fn gorex_costs_less_for_each_creature_card_exiled() {
    let dead = [
        GRIZZLY_BEARS,
        HILL_GIANT,
        SERRA_ANGEL,
        ELITE_VANGUARD,
        SHOCK,
    ];
    let s = Scenario::new()
        .hand(P0, &[GOREX_THE_TOMBSHELL])
        .graveyard(P0, &dead)
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = |c: &OracleId| s.find_in_graveyard(P0, c).unwrap();
    let gorex = |s: &GameState, ids: &[ObjectId]| {
        try_cast(s, P0, &GOREX_THE_TOMBSHELL, vec![], exiling(ids))
    };
    let four: Vec<ObjectId> = dead[..4].iter().map(card).collect();
    assert!(gorex(&s, &four[..2]).is_err(), "still {{2}}{{B}}{{B}}");
    assert!(gorex(&s, &[four[0], four[1], card(&SHOCK)]).is_err());
    let theirs = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    assert!(gorex(&s, &[four[0], four[1], theirs]).is_err());
    for n in [3, 4] {
        let s = resolve_top(&gorex(&s, &four[..n]).unwrap());
        assert!(s.has_keyword(bf(&s, P0, &GOREX_THE_TOMBSHELL), Keyword::Deathtouch));
        assert_eq!(s.exile.len(), n);
    }
    // Without exiling anything, the full {6}{B}{B}.
    let rich = Scenario::new().mana(P0, ManaType::Black, 6).add_to(&s);
    let s = resolve_top(&gorex(&rich, &[]).unwrap());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Attacking and dying each return one of the exiled cards.
#[test]
fn gorex_returns_a_card_exiled_with_it() {
    let s = Scenario::new()
        .hand(P0, &[GOREX_THE_TOMBSHELL])
        .hand(P1, &[MURDER])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .exile(P0, &[SHOCK])
        .mana(P0, ManaType::Black, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let dead: Vec<ObjectId> = s.player(P0).graveyard.clone();
    let s = try_cast(&s, P0, &GOREX_THE_TOMBSHELL, vec![], exiling(&dead)).unwrap();
    let s = resolve_top(&s);
    let gorex = bf(&s, P0, &GOREX_THE_TOMBSHELL);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[gorex], P1));
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!(s.exile.len(), 3);
    // Rule 603.10a: dying looks back at what it exiled.
    let s = Scenario::new().mana(P1, ManaType::Black, 3).add_to(&s);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(
        &s,
        P1,
        &MURDER,
        vec![obj(gorex)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), hand + 2);
    assert_eq!(s.exile.len(), 2);
    exiled(&s, &SHOCK);
}

/// "You and/or one or more planeswalkers you control": once for both, and
/// for a planeswalker alone.
#[test]
fn cunning_rhetoric_covers_planeswalkers() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CUNNING_RHETORIC, JACE_BELEREN])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P1, &[LIGHTNING_BOLT, SHOCK])
        .build();
    let jace = AttackTarget::Planeswalker(bf(&s, P0, &JACE_BELEREN));
    let declare = |attackers: &[(&OracleId, AttackTarget)]| {
        let attackers = attackers
            .iter()
            .map(|(card, target)| AttackDeclaration {
                attacker: bf(&s, P1, card),
                target: *target,
            })
            .collect();
        act(&s, GameAction::declare_attackers(P1, attackers).build())
    };
    let you = AttackTarget::Player(P0);
    let both = declare(&[(&GRIZZLY_BEARS, you), (&HILL_GIANT, jace)]);
    assert_eq!(both.stack.len(), 1);
    assert_eq!(declare(&[(&HILL_GIANT, jace)]).stack.len(), 1);
}
