//! Behaviour tests for the artifacts of The Lord of the Rings: Tales of
//! Middle-earth (LTR), each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// The top trigger gets `targets` if it asks for them, then resolves.
fn target_and_resolve(s: &GameState, targets: Vec<Target>) -> GameState {
    let s = match &s.pending {
        Some(Decision::TriggerTargets { player, .. }) => choose_targets(s, *player, targets),
        _ => s.clone(),
    };
    resolve_top(&s)
}

/// The permanents `player` controls with this name.
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// The index of `id`'s first mana ability with a cost beyond {T} alone, or
/// its first one.
fn mana_index(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .expect("no mana ability")
}

/// A test artifact with `effect` as "{0}: [text]".
fn gadget(text: &str, effect: Effect) -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-gadget"), "Gadget", "{0}")
        .with_ability(Ability::activated(vec![], vec![], effect).with_text(text))
}

/// Player 0 uses the `gadget(..)` they control.
fn use_gadget(s: &GameState) -> GameState {
    let gadget = s.find_on_battlefield_named(P0, "Gadget").unwrap();
    resolve_top(&activate(s, P0, gadget, 0, vec![], Payment::from_pool()).unwrap())
}

/// Andúril: +3/+1; "Whenever equipped creature attacks, create two tapped 1/1
/// white Spirit creature tokens with flying. If that creature is legendary,
/// instead create two of those tokens that are tapped and attacking."
#[test]
fn anduril_makes_spirits_that_attack_only_beside_a_legend() {
    for (host, legendary) in [(BEAR_CUB, false), (ISAMARU_HOUND_OF_KONDA, true)] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&host))
            .attached(P0, &ANDURIL_FLAME_OF_THE_WEST, P0, &host)
            .step(Step::DeclareAttackers)
            .build();
        let attacker = bf(&s, P0, &host);
        assert_eq!(pt(&s, attacker), (5, 3));
        let s = resolve_top(&attack(&s, P0, &[attacker], P1));
        let spirits = named(&s, P0, "Spirit Token");
        assert_eq!(spirits.len(), 2);
        for spirit in spirits {
            let o = s.object(spirit).unwrap();
            assert!(o.tapped);
            assert_eq!(o.is_attacking(), legendary, "{host}");
            assert!(s.has_keyword(spirit, Keyword::Flying));
        }
    }
}

/// Ruling: equipped to an opponent's creature, even a legendary one, it makes
/// Andúril's controller tapped Spirits that aren't attacking.
#[test]
fn anduril_on_an_opponents_legend_makes_spirits_that_dont_attack() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[ISAMARU_HOUND_OF_KONDA])
        .attached(P0, &ANDURIL_FLAME_OF_THE_WEST, P1, &ISAMARU_HOUND_OF_KONDA)
        .step(Step::DeclareAttackers)
        .build();
    let dog = bf(&s, P1, &ISAMARU_HOUND_OF_KONDA);
    let s = resolve_top(&attack(&s, P1, &[dog], P0));
    let spirits = named(&s, P0, "Spirit Token");
    assert_eq!(spirits.len(), 2);
    for spirit in spirits {
        let o = s.object(spirit).unwrap();
        assert!(o.tapped && !o.is_attacking());
    }
}

/// Barrow-Blade: +1/+1; "Whenever equipped creature blocks or becomes blocked
/// by a creature, that creature loses all abilities until end of turn."
#[test]
fn barrow_blade_strips_the_other_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &BARROW_BLADE, P0, &BEAR_CUB)
        .battlefield(P1, &[SERRA_ANGEL])
        .step(Step::DeclareAttackers)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert_eq!(pt(&s, bear), (3, 3));
    let s = to_declare_blockers(&attack(&s, P0, &[bear], P1));
    let s = resolve_top(&block(&s, P1, angel, bear));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(!s.has_keyword(angel, Keyword::Vigilance));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(!s.has_keyword(angel, Keyword::Flying), "until end of turn");

    // Blocking.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &BARROW_BLADE, P0, &BEAR_CUB)
        .battlefield(P1, &[WHITE_KNIGHT])
        .step(Step::DeclareAttackers)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let knight = bf(&s, P1, &WHITE_KNIGHT);
    let s = to_declare_blockers(&attack(&s, P1, &[knight], P0));
    let s = resolve_top(&block(&s, P0, bear, knight));
    assert!(!s.has_keyword(knight, Keyword::FirstStrike));
}

/// Ent-Draught Basin: "{X}, {T}: Put a +1/+1 counter on target creature with
/// power X. Activate only as a sorcery."
#[test]
fn ent_draught_basin_counters_a_creature_with_exactly_that_power() {
    let at = |step| {
        Scenario::new()
            .step(step)
            .battlefield(P0, &[ENT_DRAUGHT_BASIN, BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let go = |s: &GameState, target, x| {
        let basin = bf(s, P0, &ENT_DRAUGHT_BASIN);
        let i = ability_index(s, basin, "power X");
        activate_x(s, P0, basin, i, vec![obj(target)], Payment::from_pool(), x)
    };
    let s = at(Step::PrecombatMain);
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(go(&s, giant, 2).is_err(), "power 3");
    assert!(go(&s, bear, 3).is_err(), "power 2");
    let paid = go(&s, bear, 2).unwrap();
    assert_eq!(paid.player(P0).mana_pool.total(), 1);
    assert_eq!(pt(&resolve_top(&paid), bear), (3, 3));
    let s2 = resolve_top(&go(&s, giant, 3).unwrap());
    assert_eq!(pt(&s2, giant), (4, 4));
    let s = at(Step::Upkeep);
    assert!(go(&s, bf(&s, P0, &BEAR_CUB), 2).is_err(), "as a sorcery");
}

/// Glamdring: first strike and +1/+0 for each instant and sorcery card in
/// your graveyard; combat damage to a player lets you cast an instant or
/// sorcery spell with mana value up to that damage for free, once.
#[test]
fn glamdring_counts_the_graveyard_and_casts_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &GLAMDRING, P0, &BEAR_CUB)
        .graveyard(P0, &[LIGHTNING_BOLT, DIVINATION, HILL_GIANT])
        .graveyard(P1, &[SHOCK])
        .hand(P0, &[DIVINATION, OPT, FLAME_JAVELIN, BEAR_CUB, FOREST])
        .unknown_library(P0, 5)
        .step(Step::DeclareAttackers)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(pt(&s, bear), (4, 2));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
    let s = to_declare_blockers(&attack(&s, P0, &[bear], P1));
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.player(P1).life, 16);
    let s = resolve_top(&s);
    let divination = s.find_in_hand(P0, &DIVINATION).unwrap();
    let opt = s.find_in_hand(P0, &OPT).unwrap();
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf {
                cards, free: true, ..
            },
            ..
        }) => assert_eq!(cards, &vec![divination, opt]),
        other => panic!("expected CastAnyOf, got {other:?}"),
    }
    let declined = option(&s, P0, 0);
    assert!(declined.pending.is_none() && declined.stack.is_empty());
    let s = cast_from(&s, P0, divination, vec![], free()).unwrap();
    assert!(s.pending.is_none(), "one spell only");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 6);
}

/// Horn of Gondor: a Human Soldier as it enters; "{3}, {T}: Create X 1/1
/// white Human Soldier creature tokens, where X is the number of Humans you
/// control."
#[test]
fn horn_of_gondor_doubles_your_humans() {
    let s = Scenario::new()
        .hand(P0, &[HORN_OF_GONDOR])
        .battlefield(P0, &[ELITE_VANGUARD, BEAR_CUB])
        .battlefield(P1, &[ELITE_VANGUARD])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = resolve_top(&play(&s, P0, &HORN_OF_GONDOR, vec![]));
    assert_eq!(named(&s, P0, "Human Soldier Token").len(), 1);
    let s = resolve_top(&use_ability(&s, P0, &HORN_OF_GONDOR, "Create X", vec![]).unwrap());
    assert_eq!(named(&s, P0, "Human Soldier Token").len(), 3);
}

/// Horn of the Mark: "Whenever two or more creatures you control attack a
/// player, look at the top five cards of your library. You may reveal a
/// creature card from among them and put it into your hand. Put the rest on
/// the bottom of your library in a random order."
#[test]
fn horn_of_the_mark_needs_two_creatures_attacking_the_player() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[HORN_OF_THE_MARK, BEAR_CUB, HILL_GIANT, ELITE_VANGUARD],
        )
        .permanent(P1, test_jace())
        .library(
            P0,
            &[FOREST, SERRA_ANGEL, OPT, SAVANNAH_LIONS, OPT, ORNITHOPTER],
        )
        .step(Step::DeclareAttackers)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    let vanguard = bf(&s, P0, &ELITE_VANGUARD);
    assert!(attack(&s, P0, &[bear], P1).stack.is_empty());
    // Ruling: a creature attacking a planeswalker doesn't count.
    let jace = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
    let declare = |s: &GameState, at: &[(ObjectId, AttackTarget)]| {
        let attackers = at
            .iter()
            .map(|(attacker, target)| AttackDeclaration {
                attacker: *attacker,
                target: *target,
            })
            .collect();
        act(s, GameAction::declare_attackers(P0, attackers).build())
    };
    let split = declare(
        &s,
        &[
            (bear, AttackTarget::Player(P1)),
            (giant, AttackTarget::Planeswalker(jace)),
        ],
    );
    assert!(split.stack.is_empty());
    let s = declare(
        &s,
        &[
            (bear, AttackTarget::Player(P1)),
            (vanguard, AttackTarget::Player(P1)),
            (giant, AttackTarget::Planeswalker(jace)),
        ],
    );
    assert_eq!(s.stack.len(), 1, "once");
    let s = resolve_top(&s);
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let lions = find_in_library(&s, P0, &SAVANNAH_LIONS).unwrap();
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![angel, lions]),
        other => panic!("{other:?}"),
    }
    let none = choose(&s, P0, vec![]);
    assert!(none.player(P0).hand.is_empty());
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).library.len(), 5);
    let top = s.object(s.player(P0).library[0]).unwrap();
    assert_eq!(top.card.name, "Ornithopter");
}

/// Inherited Envelope: "When this artifact enters, the Ring tempts you. {T}:
/// Add one mana of any color."
#[test]
fn inherited_envelope_tempts_and_makes_any_color() {
    let s = Scenario::new()
        .hand(P0, &[INHERITED_ENVELOPE])
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&play(&s, P0, &INHERITED_ENVELOPE, vec![]));
    let s = choose(&s, P0, vec![bear]);
    assert_eq!(s.player(P0).ring_tempted, 1);
    assert_eq!(s.object(bear).unwrap().ring_bearer_of, Some(P0));
    let envelope = bf(&s, P0, &INHERITED_ENVELOPE);
    let i = mana_index(&s, envelope);
    for color in [ManaType::White, ManaType::Green] {
        let s = activate_for_mana(&s, P0, envelope, i, Payment::default(), color).unwrap();
        assert_eq!(s.player(P0).mana_pool.get(color), 1);
    }
}

/// Lembas: scry 1, then draw a card; "{2}, {T}, Sacrifice this artifact: You
/// gain 3 life."; put into a graveyard from the battlefield, its owner
/// shuffles it into their library.
#[test]
fn lembas_scries_draws_feeds_and_goes_back() {
    let s = Scenario::new()
        .hand(P0, &[LEMBAS])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&play(&s, P0, &LEMBAS, vec![]));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "scry, then draw");
    let lembas = bf(&s, P0, &LEMBAS);
    assert!(s.characteristics(lembas).unwrap().has_subtype("Food"));
    let s = use_ability(&s, P0, &LEMBAS, "You gain 3 life", vec![]).unwrap();
    assert!(s.find_in_graveyard(P0, &LEMBAS).is_some());
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_in_graveyard(P0, &LEMBAS).is_none());
    assert!(find_in_library(&s, P0, &LEMBAS).is_some());
}

/// Lembas another player controls goes back to its owner's library.
#[test]
fn lembas_is_shuffled_into_its_owners_library() {
    let s = Scenario::new()
        .battlefield(P0, &[LEMBAS])
        .hand(P0, &[SHATTER, HARMLESS_OFFERING])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Red, 5)
        .build();
    let lembas = bf(&s, P0, &LEMBAS);
    let s = give_away(&s, P0, lembas);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SHATTER,
        vec![obj(lembas)],
        Payment::from_pool(),
    ));
    assert!(find_in_library(&s, P0, &LEMBAS).is_some());
    assert_eq!(s.player(P1).library.len(), 3);
}

/// Mirror of Galadriel: "{5}, {T}: Scry 1, then draw a card. This ability
/// costs {1} less to activate for each legendary creature you control."
#[test]
fn mirror_of_galadriel_costs_less_for_each_legendary_creature() {
    let with = |mine: &[OracleId], mana| {
        Scenario::new()
            .battlefield(P0, &[MIRROR_OF_GALADRIEL])
            .battlefield(P0, mine)
            .battlefield(P1, &[ISAMARU_HOUND_OF_KONDA])
            .library(P0, &[FOREST, ISLAND])
            .mana(P0, ManaType::Colorless, mana)
            .build()
    };
    let go = |s: &GameState| use_ability(s, P0, &MIRROR_OF_GALADRIEL, "Scry 1", vec![]);
    assert!(go(&with(&[BEAR_CUB], 4)).is_err());
    let legends = [ISAMARU_HOUND_OF_KONDA, KRENKO_MOB_BOSS];
    assert!(go(&with(&legends, 2)).is_err());
    let s = resolve_top(&go(&with(&legends, 3)).unwrap());
    let s = keep_all(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Mithril Coat: flash, indestructible; entering, it attaches to target
/// legendary creature you control, which has indestructible.
#[test]
fn mithril_coat_attaches_to_a_legendary_creature() {
    let s = Scenario::new()
        .hand(P0, &[MITHRIL_COAT])
        .battlefield(P0, &[BEAR_CUB, ISAMARU_HOUND_OF_KONDA, KRENKO_MOB_BOSS])
        .battlefield(P1, &[ISAMARU_HOUND_OF_KONDA])
        .step(Step::Upkeep)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let dog = bf(&s, P0, &ISAMARU_HOUND_OF_KONDA);
    let krenko = bf(&s, P0, &KRENKO_MOB_BOSS);
    let s = play(&s, P0, &MITHRIL_COAT, vec![]);
    match &s.pending {
        Some(Decision::TriggerTargets { .. }) => {}
        other => panic!("{other:?}"),
    }
    let bear = bf(&s, P0, &BEAR_CUB);
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(bear)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err());
    let s = target_and_resolve(&s, vec![obj(dog)]);
    let coat = bf(&s, P0, &MITHRIL_COAT);
    assert!(s.has_keyword(coat, Keyword::Indestructible));
    assert!(s.has_keyword(dog, Keyword::Indestructible));
    assert!(!s.has_keyword(krenko, Keyword::Indestructible));

    // Without a legendary creature it stays unattached.
    let s = Scenario::new()
        .hand(P0, &[MITHRIL_COAT])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = play(&s, P0, &MITHRIL_COAT, vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert!(!s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Indestructible));
}

/// The One Ring: "When The One Ring enters, if you cast it, you gain
/// protection from everything until your next turn."
#[test]
fn the_one_ring_protects_its_caster_until_their_next_turn() {
    let s = Scenario::new()
        .hand(P0, &[THE_ONE_RING])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[LIGHTNING_BOLT, SHOCK])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&play(&s, P0, &THE_ONE_RING, vec![]));
    assert!(s.has_keyword(bf(&s, P0, &THE_ONE_RING), Keyword::Indestructible));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P1, &[giant], P0);
    let mountains = named(&s, P1, "Mountain");
    let bolt = |s: &GameState| {
        try_cast(
            s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::tap(&mountains[..1]),
        )
    };
    assert!(bolt(&s).is_err(), "protection from everything");
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P0).life, 20, "the combat damage was prevented");
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    let s = act(&s, GameAction::pass(P0));
    assert!(bolt(&s).is_ok(), "until your next turn");
}

/// The One Ring put onto the battlefield without being cast protects nobody.
#[test]
fn the_one_ring_protects_nobody_when_it_wasnt_cast() {
    let s = Scenario::new()
        .graveyard(P0, &[THE_ONE_RING])
        .permanent(
            P0,
            gadget(
                "{0}: Return every card.",
                Effect::put_onto_battlefield(Objects::Matching(
                    ObjectFilter::card_in_graveyard().you_own(),
                )),
            ),
        )
        .build();
    let s = use_gadget(&s);
    assert!(s.find_on_battlefield(P0, &THE_ONE_RING).is_some());
    assert!(s.stack.is_empty());
}

/// The One Ring: "{T}: Put a burden counter on The One Ring, then draw a card
/// for each burden counter on The One Ring."; at your upkeep you lose 1 life
/// for each.
#[test]
fn the_one_ring_draws_and_burdens() {
    let burden = || CounterKind::Named("burden".into());
    let scenario = |n| {
        Scenario::new()
            .battlefield(P0, &[THE_ONE_RING])
            .counters(P0, &THE_ONE_RING, burden(), n)
            .unknown_library(P0, 5)
    };
    let s = scenario(2).build();
    let s = resolve_top(&use_ability(&s, P0, &THE_ONE_RING, "{T}: Put", vec![]).unwrap());
    let ring = bf(&s, P0, &THE_ONE_RING);
    assert_eq!(s.object(ring).unwrap().counter(&burden()), 3);
    assert_eq!(s.player(P0).hand.len(), 3);
    let s = resolve_top(&at_upkeep_of(scenario(2), P0));
    assert_eq!(s.player(P0).life, 18);
    let s = resolve_stack(&at_upkeep_of(scenario(0), P0));
    assert_eq!(s.player(P0).life, 20);
}

/// Palantír of Orthanc: a counter and scry 2, then the opponent has you draw
/// or you mill X and they lose life equal to the cards' total mana value.
#[test]
fn palantir_of_orthanc_draws_or_mills() {
    let influence = || CounterKind::Named("influence".into());
    let s = Scenario::new()
        .battlefield(P0, &[PALANTIR_OF_ORTHANC])
        .counters(P0, &PALANTIR_OF_ORTHANC, influence(), 1)
        .library(P0, &[HILL_GIANT, BEAR_CUB, SERRA_ANGEL])
        .step(Step::PostcombatMain)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && (s.pending.is_some() || !s.stack.is_empty())
    });
    let s = target_and_resolve(&s, vec![Target::Player(P1)]);
    let palantir = bf(&s, P0, &PALANTIR_OF_ORTHANC);
    assert_eq!(s.object(palantir).unwrap().counter(&influence()), 2);
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice { player, choice: EffectChoice::Scry { looked }, .. })
            if *player == P0 && looked.len() == 2
    ));
    let s = keep_all(&s);
    let drawn = option(&s, P1, 0);
    assert!(drawn.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(drawn.player(P1).life, 20);
    let milled = option(&s, P1, 1);
    assert_eq!(milled.player(P0).graveyard.len(), 2);
    assert!(milled.player(P0).hand.is_empty());
    assert_eq!(milled.player(P1).life, 14, "4 + 2");
}

/// Phial of Galadriel: "If you would draw a card while you have no cards in
/// hand, draw two cards instead.", with the rulings on "draw two cards" and
/// on two Phials.
#[test]
fn phial_of_galadriel_draws_two_with_an_empty_hand() {
    let drawn = |phials: &[OracleId], hand: &[OracleId], n| {
        let s = Scenario::new()
            .battlefield(P0, phials)
            .battlefield(P0, &[MIRROR_GALLERY])
            .permanent(P0, gadget("{0}: Draw.", Effect::draw(n)))
            .hand(P0, hand)
            .unknown_library(P0, 9)
            .build();
        use_gadget(&s).player(P0).hand.len() - hand.len()
    };
    let one = [PHIAL_OF_GALADRIEL];
    let two = [PHIAL_OF_GALADRIEL, PHIAL_OF_GALADRIEL];
    assert_eq!(drawn(&one, &[], 1), 2);
    assert_eq!(drawn(&one, &[FOREST], 1), 1);
    assert_eq!(drawn(&one, &[], 2), 3, "only the first is replaced");
    assert_eq!(drawn(&two, &[], 1), 3);
}

/// Phial of Galadriel: "If you would gain life while you have 5 or less life,
/// you gain twice that much life instead.", with the rulings on several
/// Phials and on a life total that becomes a number.
#[test]
fn phial_of_galadriel_doubles_life_gained_at_five_or_less() {
    let life = |phials: &[OracleId], life, effect: Effect| {
        let s = Scenario::new()
            .battlefield(P0, phials)
            .battlefield(P0, &[MIRROR_GALLERY])
            .permanent(P0, gadget("{0}: Life.", effect))
            .life(P0, life)
            .build();
        use_gadget(&s).player(P0).life
    };
    let one = [PHIAL_OF_GALADRIEL];
    let two = [PHIAL_OF_GALADRIEL, PHIAL_OF_GALADRIEL];
    assert_eq!(life(&one, 5, Effect::gain_life(3)), 11);
    assert_eq!(life(&one, 6, Effect::gain_life(3)), 9);
    assert_eq!(life(&two, 5, Effect::gain_life(3)), 17);
    let becomes_ten = Effect::SetLifeTotal {
        player: PlayerRef::Controller,
        amount: Amount::Fixed(10),
    };
    assert_eq!(life(&one, 3, becomes_ten), 17);
    let s = Scenario::new().battlefield(P0, &one).build();
    let phial = bf(&s, P0, &PHIAL_OF_GALADRIEL);
    let i = mana_index(&s, phial);
    let s = activate_for_mana(&s, P0, phial, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Shire Scarecrow: a defender with "{1}: Add one mana of any color. Activate
/// only once each turn."
#[test]
fn shire_scarecrow_filters_one_mana_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SHIRE_SCARECROW])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let scarecrow = bf(&s, P0, &SHIRE_SCARECROW);
    assert!(s.has_keyword(scarecrow, Keyword::Defender));
    let i = mana_index(&s, scarecrow);
    let go =
        |s: &GameState| activate_for_mana(s, P0, scarecrow, i, Payment::from_pool(), ManaType::Red);
    let s = go(&s).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert!(go(&s).is_err(), "once each turn");
}

/// Sting: +1/+1 and haste; "At the beginning of each combat, untap equipped
/// creature."
#[test]
fn sting_untaps_the_equipped_creature_each_combat() {
    for active in [P0, P1] {
        let s = Scenario::new()
            .active_player(active)
            .battlefield_tapped(P0, &[BEAR_CUB])
            .attached(P0, &STING_THE_GLINTING_DAGGER, P0, &BEAR_CUB)
            .build();
        let bear = bf(&s, P0, &BEAR_CUB);
        assert_eq!(pt(&s, bear), (3, 3));
        assert!(s.has_keyword(bear, Keyword::Haste));
        assert!(!s.has_keyword(bear, Keyword::FirstStrike));
        let s = advance_until(&s, |s| {
            s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
        });
        assert!(s.object(bear).unwrap().tapped);
        assert!(!resolve_top(&s).object(bear).unwrap().tapped);
    }
}

/// Sting: "Equipped creature has first strike as long as it's blocking or
/// blocked by a Goblin or Orc."
#[test]
fn sting_has_first_strike_against_goblins_and_orcs() {
    for (other, glows) in [(GOBLIN_PIKER, true), (HILL_GIANT, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .attached(P0, &STING_THE_GLINTING_DAGGER, P0, &BEAR_CUB)
            .battlefield(P1, std::slice::from_ref(&other))
            .step(Step::DeclareAttackers)
            .build();
        let bear = bf(&s, P0, &BEAR_CUB);
        let theirs = bf(&s, P1, &other);
        let s = to_declare_blockers(&attack(&s, P0, &[bear], P1));
        assert!(!s.has_keyword(bear, Keyword::FirstStrike));
        let s = block(&s, P1, theirs, bear);
        assert_eq!(s.has_keyword(bear, Keyword::FirstStrike), glows, "{other}");
        assert!(!s.has_keyword(theirs, Keyword::FirstStrike));

        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[BEAR_CUB])
            .attached(P0, &STING_THE_GLINTING_DAGGER, P0, &BEAR_CUB)
            .battlefield(P1, std::slice::from_ref(&other))
            .step(Step::DeclareAttackers)
            .build();
        let bear = bf(&s, P0, &BEAR_CUB);
        let theirs = bf(&s, P1, &other);
        let s = to_declare_blockers(&attack(&s, P1, &[theirs], P0));
        let s = block(&s, P0, bear, theirs);
        assert_eq!(s.has_keyword(bear, Keyword::FirstStrike), glows, "{other}");
    }
}

/// Stone of Erech: "If a creature an opponent controls would die, exile it
/// instead."
#[test]
fn stone_of_erech_exiles_opponents_dying_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[STONE_OF_ERECH, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[DAY_OF_JUDGMENT])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = play(&s, P0, &DAY_OF_JUDGMENT, vec![]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

/// Stone of Erech: "{2}, {T}, Sacrifice Stone of Erech: Exile target player's
/// graveyard. Draw a card."
#[test]
fn stone_of_erech_exiles_a_graveyard_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[STONE_OF_ERECH])
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[HILL_GIANT, SHOCK])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let target = vec![Target::Player(P1)];
    let s = resolve_top(&use_ability(&s, P0, &STONE_OF_ERECH, "Exile target", target).unwrap());
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Wizard's Rockets: enters tapped; "{X}, {T}, Sacrifice this artifact: Add X
/// mana in any combination of colors."; it draws a card however it's put into
/// a graveyard.
#[test]
fn wizards_rockets_turn_mana_into_colors_and_draw() {
    let s = Scenario::new()
        .hand(P0, &[WIZARDS_ROCKETS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = play(&s, P0, &WIZARDS_ROCKETS, vec![]);
    assert!(s.object(bf(&s, P0, &WIZARDS_ROCKETS)).unwrap().tapped);

    let s = Scenario::new()
        .battlefield(P0, &[WIZARDS_ROCKETS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let rockets = bf(&s, P0, &WIZARDS_ROCKETS);
    let i = mana_index(&s, rockets);
    let go = |x, mana: Vec<ManaType>| {
        let payment = Payment {
            additional: vec![AdditionalCost::ManaCombination {
                source: rockets,
                ability: i,
                mana,
            }],
            ..Payment::from_pool()
        };
        activate_x(&s, P0, rockets, i, vec![], payment, x)
    };
    use ManaType::{Green, Red};
    assert!(go(2, vec![Red, Red, Green]).is_err());
    assert!(go(4, vec![Red, Red, Green, Green]).is_err(), "only 3 mana");
    let s = go(3, vec![Red, Red, Green]).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(Red), 2);
    assert_eq!(s.player(P0).mana_pool.get(Green), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 3);
    assert!(s.player(P0).hand.is_empty(), "the draw is on the stack");
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[WIZARDS_ROCKETS])
        .hand(P0, &[SHATTER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let rockets = bf(&s, P0, &WIZARDS_ROCKETS);
    let s = resolve_stack(&play(&s, P0, &SHATTER, vec![obj(rockets)]));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Rule 107.3a: the X a spell's colors need, found by the payment.
#[test]
fn wizards_rockets_pay_for_a_spells_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[WIZARDS_ROCKETS, FOREST, FOREST, FOREST])
        .library(P0, &[FOREST])
        .hand(P0, &[RHOX_WAR_MONK])
        .build();
    let spell = s.find_in_hand(P0, &RHOX_WAR_MONK).unwrap();
    let cast = queries::auto_payment(&s, &GameAction::cast(P0, spell).build()).unwrap();
    let s = apply(&s, cast, &ApplyFlags::NONE).unwrap();
    assert!(s.find_on_battlefield(P0, &WIZARDS_ROCKETS).is_none());
    assert!(s.permanents().all(|o| o.tapped));
}
