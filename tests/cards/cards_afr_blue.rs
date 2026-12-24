//! Behaviour tests for the blue Adventures in the Forgotten Realms (AFR) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn refused(s: &GameState, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn to_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

/// Air-Cult Elemental: flying; returns up to one other creature.
#[test]
fn air_cult_elemental_bounces_another_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[AIR_CULT_ELEMENTAL])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AIR_CULT_ELEMENTAL,
        vec![],
        Payment::from_pool(),
    ));
    let e = s.find_on_battlefield(P0, &AIR_CULT_ELEMENTAL).unwrap();
    assert!(refused(&s, vec![Target::Object(e)]), "another creature");
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.has_keyword(e, Keyword::Flying));
}

/// The Blackstaff of Waterdeep: animates another nontoken artifact while it stays tapped.
#[test]
fn blackstaff_animates_an_artifact_while_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_BLACKSTAFF_OF_WATERDEEP, SOL_RING])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let staff = s
        .find_on_battlefield(P0, &THE_BLACKSTAFF_OF_WATERDEEP)
        .unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, staff, "Animate Walking Statue");
    assert!(
        activate(
            &s,
            P0,
            staff,
            i,
            vec![Target::Object(staff)],
            Payment::from_pool()
        )
        .is_err(),
        "another artifact"
    );
    let mut s = s;
    s.object_mut(staff).unwrap().summoning_sick = false;
    let s = resolve_top(
        &activate(
            &s,
            P0,
            staff,
            i,
            vec![Target::Object(ring)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(ring), s.toughness(ring)), (Some(4), Some(4)));
    assert!(
        s.characteristics(ring)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
    // It stays a creature through the opponent's turn (the Blackstaff stays tapped).
    let s = advance_until(&s, |n| n.turn.number == 2 && n.turn.step == Step::Upkeep);
    assert_eq!(s.power(ring), Some(4));
    let untap = |s: &GameState| {
        advance_until(s, |n| {
            n.turn.number == 3 && matches!(n.pending, Some(Decision::UntapStep { .. }))
        })
    };
    // Kept tapped: still a creature.
    let kept = choose(&untap(&s), P0, vec![]);
    assert_eq!(kept.power(ring), Some(4));
    // Untapped: no longer a creature.
    let freed = choose(&untap(&s), P0, vec![staff]);
    assert_eq!(freed.power(ring), None);
}

/// Blue Dragon: flying; -3/-0, -2/-0 and -1/-0 on up to three targets.
#[test]
fn blue_dragon_shrinks_three_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, GRIZZLY_BEARS])
        .hand(P0, &[BLUE_DRAGON])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &BLUE_DRAGON, vec![], Payment::from_pool()));
    assert!(
        refused(
            &s,
            vec![
                Target::Object(giant),
                Target::Object(giant),
                Target::Object(bears)
            ]
        ),
        "different creatures"
    );
    let s = settle(&choose_targets(
        &s,
        P0,
        vec![
            Target::Object(giant),
            Target::Object(angel),
            Target::Object(bears),
        ],
    ));
    assert_eq!(s.power(giant), Some(0));
    assert_eq!(s.power(angel), Some(2));
    assert_eq!(s.power(bears), Some(1));
}

/// Clever Conjurer: untaps any permanent not named Clever Conjurer, at sorcery speed.
#[test]
fn clever_conjurer_untaps_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[CLEVER_CONJURER, CLEVER_CONJURER, SOL_RING])
        .build();
    let conj: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Clever Conjurer")
        .map(|o| o.id)
        .collect();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let mut s = s;
    s.object_mut(ring).unwrap().tapped = true;
    for c in &conj {
        s.object_mut(*c).unwrap().summoning_sick = false;
    }
    let i = ability_index(&s, conj[0], "Untap target permanent");
    assert!(
        activate(
            &s,
            P0,
            conj[0],
            i,
            vec![Target::Object(conj[1])],
            Payment::default()
        )
        .is_err(),
        "not named Clever Conjurer"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            conj[0],
            i,
            vec![Target::Object(ring)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!s.object(ring).unwrap().tapped);
}

/// Demilich: cheaper per instant and sorcery cast this turn.
#[test]
fn demilich_costs_less_per_instant_or_sorcery() {
    let s = Scenario::new()
        .hand(P0, &[DEMILICH, SHOCKING_GRASP, SHOCKING_GRASP])
        .library(P0, &[FOREST, FOREST, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 6)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // {U}{U}{U}{U} costs {U}{U} after two instants.
    let s = settle(&cast(
        &s,
        P0,
        &SHOCKING_GRASP,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = settle(&cast(
        &s,
        P0,
        &SHOCKING_GRASP,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let before = s.player(P0).mana_pool.total();
    let s = resolve_top(&cast(&s, P0, &DEMILICH, vec![], Payment::from_pool()));
    assert_eq!(before - s.player(P0).mana_pool.total(), 2);
    assert!(s.find_on_battlefield(P0, &DEMILICH).is_some());
}

#[test]
fn demilich_casts_itself_from_the_graveyard_by_exiling_four() {
    let s = Scenario::new()
        .graveyard(P0, &[DEMILICH, SHOCK, SHOCK, SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let d = s.find_in_graveyard(P0, &DEMILICH).unwrap();
    let shocks: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| *id != d)
        .collect();
    let with = |n: usize| Payment {
        additional: shocks[..n]
            .iter()
            .map(|c| AdditionalCost::Exile(*c))
            .collect(),
        ..Payment::from_pool()
    };
    assert!(
        cast_from(&s, P0, d, vec![], with(3)).is_err(),
        "exactly four"
    );
    assert!(
        cast_from(&s, P0, d, vec![], with(5)).is_err(),
        "exactly four"
    );
    let s = resolve_top(&cast_from(&s, P0, d, vec![], with(4)).unwrap());
    assert!(s.find_on_battlefield(P0, &DEMILICH).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Dragon Turtle: flash; taps itself and a creature, which don't untap.
#[test]
fn dragon_turtle_taps_itself_and_a_creature() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[DRAGON_TURTLE])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &DRAGON_TURTLE, vec![], Payment::from_pool()));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let t = s.find_on_battlefield(P0, &DRAGON_TURTLE).unwrap();
    assert!(s.object(t).unwrap().tapped);
    assert!(s.object(bears).unwrap().tapped);
}

/// Grazilaxx: bounces a blocked creature; draws on combat damage to a player.
#[test]
fn grazilaxx_returns_a_blocked_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAZILAXX_ILLITHID_SCHOLAR, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = to_blockers(&attack(&s, P0, &[giant], P1));
    let s = block(&s, P1, bears, giant);
    let s = advance_until(&s, |n| {
        matches!(
            n.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            })
        )
    });
    let s = option(&s, P0, 1);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
}

#[test]
fn grazilaxx_draws_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAZILAXX_ILLITHID_SCHOLAR, HILL_GIANT])
        .library(P0, &[FOREST, FOREST])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let g = s
        .find_on_battlefield(P0, &GRAZILAXX_ILLITHID_SCHOLAR)
        .unwrap();
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[giant, g], P1);
    let s = advance_until(&s, |n| n.turn.step == Step::EndOfCombat);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "one card for both creatures");
}

/// Guild Thief: grows on combat damage; can become unblockable.
#[test]
fn guild_thief_grows_and_evades() {
    let s = Scenario::new()
        .battlefield(P0, &[GUILD_THIEF])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let t = s.find_on_battlefield(P0, &GUILD_THIEF).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, t, "can't be blocked");
    let s = resolve_top(&activate(&s, P0, t, i, vec![], Payment::from_pool()).unwrap());
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = to_blockers(&attack(&s, P0, &[t], P1));
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: t
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = advance_until(&s, |n| n.turn.step == Step::EndOfCombat);
    let s = settle(&s);
    assert_eq!(s.power(t), Some(2));
}

/// Iymrith: ward {4} while untapped; refills your hand to three.
#[test]
fn iymrith_has_ward_only_while_untapped() {
    // Ward as a triggered ability: an opposing spell aimed at it costs a tax.
    let untapped = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[IYMRITH_DESERT_DOOM])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let id = untapped
        .find_on_battlefield(P0, &IYMRITH_DESERT_DOOM)
        .unwrap();
    let after = settle(&cast(
        &untapped,
        P1,
        &SHOCK,
        vec![Target::Object(id)],
        Payment::from_pool(),
    ));
    assert!(
        after
            .find_on_battlefield(P0, &IYMRITH_DESERT_DOOM)
            .is_some(),
        "ward countered Shock"
    );
    let mut tapped = untapped.clone();
    tapped.object_mut(id).unwrap().tapped = true;
    let after = settle(&cast(
        &tapped,
        P1,
        &SHOCK,
        vec![Target::Object(id)],
        Payment::from_pool(),
    ));
    assert_eq!(after.object(id).unwrap().damage, 2, "no ward while tapped");
}

#[test]
fn iymrith_draws_up_to_three() {
    let s = Scenario::new()
        .battlefield(P0, &[IYMRITH_DESERT_DOOM])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .build();
    let i = s.find_on_battlefield(P0, &IYMRITH_DESERT_DOOM).unwrap();
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[i], P1);
    let s = advance_until(&s, |n| n.turn.step == Step::EndOfCombat);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Mind Flayer: control lasts as long as you control it.
#[test]
fn mind_flayer_steals_a_creature_while_it_stays() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MIND_FLAYER, SHOCK, SHOCK])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(&s, P0, &MIND_FLAYER, vec![], Payment::from_pool()));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(s.object(giant).unwrap().controller, P0);
    let flayer = s.find_on_battlefield(P0, &MIND_FLAYER).unwrap();
    // The Flayer dies: control returns.
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(flayer)],
        Payment::from_pool(),
    ));
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(flayer)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &MIND_FLAYER).is_none());
    assert_eq!(s.object(giant).unwrap().controller, P1);
}

/// Mordenkainen.
#[test]
fn mordenkainen_plus_two_draws_and_bottoms() {
    let s = Scenario::new()
        .battlefield(P0, &[MORDENKAINEN])
        .hand(P0, &[SHOCK])
        .library(P0, &[FOREST, PLAINS, ISLAND])
        .build();
    let m = s.find_on_battlefield(P0, &MORDENKAINEN).unwrap();
    let i = ability_index(&s, m, "Draw two cards");
    let s = settle(&activate(&s, P0, m, i, vec![], Payment::default()).unwrap());
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 2);
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Shock");
}

#[test]
fn mordenkainen_minus_two_makes_a_dog_illusion() {
    let s = Scenario::new()
        .battlefield(P0, &[MORDENKAINEN])
        .hand(P0, &[SHOCK, SHOCK, SHOCK])
        .build();
    let m = s.find_on_battlefield(P0, &MORDENKAINEN).unwrap();
    let i = ability_index(&s, m, "Dog Illusion");
    let s = settle(&activate(&s, P0, m, i, vec![], Payment::default()).unwrap());
    let dog = s
        .permanents()
        .find(|o| o.card.name == "Dog Illusion Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!((s.power(dog), s.toughness(dog)), (Some(6), Some(6)));
}

#[test]
fn mordenkainen_ultimate_swaps_hand_and_library() {
    let s = Scenario::new()
        .battlefield(P0, &[MORDENKAINEN])
        .counters(P0, &MORDENKAINEN, CounterKind::Loyalty, 5)
        .hand(P0, &[SHOCK])
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let m = s.find_on_battlefield(P0, &MORDENKAINEN).unwrap();
    let i = ability_index(&s, m, "Exchange your hand and library");
    let s = settle(&activate(&s, P0, m, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Mordenkainen's Polymorph: a 4/4 flying Dragon until end of turn.
#[test]
fn mordenkainens_polymorph_makes_a_dragon() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MORDENKAINENS_POLYMORPH])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MORDENKAINENS_POLYMORPH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Flying));
    let c = s.characteristics(bears).unwrap();
    assert!(c.has_subtype("Dragon") && !c.has_subtype("Bear"));
}

/// Ray of Frost: always keeps the creature tapped; a red one is tapped and loses its abilities.
#[test]
fn ray_of_frost_freezes_and_strips_red_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[AKOUM_WARRIOR_AKOUM_TEETH, GRIZZLY_BEARS])
        .hand(P0, &[RAY_OF_FROST, RAY_OF_FROST])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let warrior = s
        .find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let red = settle(&cast(
        &s,
        P0,
        &RAY_OF_FROST,
        vec![Target::Object(warrior)],
        Payment::from_pool(),
    ));
    assert!(red.object(warrior).unwrap().tapped);
    let abilities = red.characteristics(warrior).unwrap().abilities.len();
    assert_eq!(abilities, 0);
    let green = settle(&cast(
        &s,
        P0,
        &RAY_OF_FROST,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(!green.object(bears).unwrap().tapped);
}

/// Rimeshield Frost Giant: ward {3}.
#[test]
fn rimeshield_frost_giant_has_ward() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RIMESHIELD_FROST_GIANT])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let g = s.find_on_battlefield(P0, &RIMESHIELD_FROST_GIANT).unwrap();
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(g)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(g).unwrap().damage, 0, "countered by ward");
}

/// Shocking Grasp: -2/-0 and a card.
#[test]
fn shocking_grasp_shrinks_and_draws() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCKING_GRASP])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCKING_GRASP,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(0));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Silver Raven: flying artifact creature that scries.
#[test]
fn silver_raven_scries() {
    let s = Scenario::new()
        .hand(P0, &[SILVER_RAVEN])
        .library(P0, &[FOREST, SHOCK])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SILVER_RAVEN,
        vec![],
        Payment::from_pool(),
    )));
    let s = choose(&s, P0, vec![s.player(P0).library[0]]);
    let r = s.find_on_battlefield(P0, &SILVER_RAVEN).unwrap();
    assert!(s.has_keyword(r, Keyword::Flying));
    let c = s.characteristics(r).unwrap();
    assert!(c.types.contains(&CardType::Artifact) && c.types.contains(&CardType::Creature));
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Forest");
}

/// Soulknife Spy: draws on combat damage.
#[test]
fn soulknife_spy_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[SOULKNIFE_SPY])
        .library(P0, &[FOREST])
        .build();
    let spy = s.find_on_battlefield(P0, &SOULKNIFE_SPY).unwrap();
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[spy], P1);
    let s = advance_until(&s, |n| n.turn.step == Step::EndOfCombat);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Split the Party: half the creatures, rounded up, chosen by you.
#[test]
fn split_the_party_returns_half_rounded_up() {
    for (count, back) in [(3usize, 2usize), (2, 1), (1, 1)] {
        let cards = [GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL];
        let s = Scenario::new()
            .battlefield(P1, &cards[..count])
            .hand(P0, &[SPLIT_THE_PARTY])
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let ids: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.controller == P1)
            .map(|o| o.id)
            .collect();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SPLIT_THE_PARTY,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        let s = if s.pending.is_some() {
            choose(&s, P0, ids[..back].to_vec())
        } else {
            s
        };
        assert_eq!(s.player(P1).hand.len(), back, "{count} creatures");
    }
}

/// Sudden Insight: one card per different mana value in your graveyard.
#[test]
fn sudden_insight_counts_different_mana_values() {
    let s = Scenario::new()
        .graveyard(
            P0,
            &[SHOCK, GRIZZLY_BEARS, GRIZZLY_BEARS, HILL_GIANT, FOREST],
        )
        .hand(P0, &[SUDDEN_INSIGHT])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &SUDDEN_INSIGHT, vec![], Payment::from_pool()));
    assert_eq!(
        s.player(P0).hand.len(),
        3,
        "mana values 1, 2 and 4; lands don't count"
    );
}

/// Tasha's Hideous Laughter: exiles from the top until the total mana value is 20.
#[test]
fn tashas_hideous_laughter_exiles_until_twenty() {
    let s = Scenario::new()
        .library(
            P1,
            &[
                SERRA_ANGEL,
                SERRA_ANGEL,
                SERRA_ANGEL,
                SERRA_ANGEL,
                SERRA_ANGEL,
                SERRA_ANGEL,
            ],
        )
        .hand(P0, &[TASHAS_HIDEOUS_LAUGHTER])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TASHAS_HIDEOUS_LAUGHTER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).library.len(), 2, "four 5s make 20");
}

/// Trickster's Talisman: +1/+1; sacrifice it on combat damage to copy the creature.
#[test]
fn tricksters_talisman_copies_its_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &TRICKSTERS_TALISMAN, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(3));
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |n| {
        n.pending.is_some() && !matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
            || n.turn.step == Step::EndOfCombat
    });
    let s = if s.pending.is_some() {
        choose(
            &s,
            P0,
            vec![s.find_on_battlefield(P0, &TRICKSTERS_TALISMAN).unwrap()],
        )
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &TRICKSTERS_TALISMAN).is_none());
    let bears_now = s
        .permanents()
        .filter(|o| o.card.name == "Grizzly Bears")
        .count();
    assert_eq!(bears_now, 2);
}

/// True Polymorph: one becomes a copy of another.
#[test]
fn true_polymorph_copies_another_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[TRUE_POLYMORPH])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TRUE_POLYMORPH,
            vec![Target::Object(bears), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "another"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRUE_POLYMORPH,
        vec![Target::Object(bears), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Wizard Class.
#[test]
fn wizard_class_levels() {
    let s = Scenario::new()
        .battlefield(P0, &[WIZARD_CLASS, GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let c = s.find_on_battlefield(P0, &WIZARD_CLASS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let l2 = ability_index(&s, c, "Level 2");
    let l3 = ability_index(&s, c, "Level 3");
    let s = settle(&activate(&s, P0, c, l2, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = settle(&activate(&s, P0, c, l3, vec![], Payment::from_pool()).unwrap());
    let s = act(&s, GameAction::pass(P0));
    let _ = (s, bears);
}

/// You Come to a River.
#[test]
fn you_come_to_a_river_modes() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[YOU_COME_TO_A_RIVER])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let bounced =
        resolve_top(&cast_mode(&s, &YOU_COME_TO_A_RIVER, vec![Target::Object(bears)], 0).unwrap());
    assert!(bounced.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    let pumped =
        resolve_top(&cast_mode(&s, &YOU_COME_TO_A_RIVER, vec![Target::Object(bears)], 1).unwrap());
    assert_eq!(pumped.power(bears), Some(3));
}

fn cast_mode(
    s: &GameState,
    card: &OracleId,
    targets: Vec<Target>,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// You Find the Villains' Lair.
#[test]
fn you_find_the_villains_lair_modes() {
    let s = Scenario::new()
        .hand(P0, &[YOU_FIND_THE_VILLAINS_LAIR, SHOCK, SHOCK])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let looted = resolve_top(&cast_mode(&s, &YOU_FIND_THE_VILLAINS_LAIR, vec![], 1).unwrap());
    let looted = if looted.pending.is_some() {
        let hand = looted.player(P0).hand.clone();
        choose(&looted, P0, hand[..2].to_vec())
    } else {
        looted
    };
    assert_eq!(looted.player(P0).hand.len(), 2);

    let counter = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[YOU_FIND_THE_VILLAINS_LAIR])
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let c = cast(&counter, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = spell_at(&c, 0);
    let c = act(&c, GameAction::pass(P1));
    let c = settle(
        &cast_mode(
            &c,
            &YOU_FIND_THE_VILLAINS_LAIR,
            vec![Target::Object(spell)],
            0,
        )
        .unwrap(),
    );
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// You See a Guard Approach.
#[test]
fn you_see_a_guard_approach_modes() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[YOU_SEE_A_GUARD_APPROACH])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let tapped = resolve_top(
        &cast_mode(
            &s,
            &YOU_SEE_A_GUARD_APPROACH,
            vec![Target::Object(giant)],
            0,
        )
        .unwrap(),
    );
    assert!(tapped.object(giant).unwrap().tapped);
    assert!(
        cast_mode(
            &s,
            &YOU_SEE_A_GUARD_APPROACH,
            vec![Target::Object(giant)],
            1
        )
        .is_err()
    );
    let hidden = resolve_top(
        &cast_mode(
            &s,
            &YOU_SEE_A_GUARD_APPROACH,
            vec![Target::Object(bears)],
            1,
        )
        .unwrap(),
    );
    assert!(hidden.has_keyword(bears, Keyword::Hexproof));
}

// ----- Pixie Guide -----------------------------------------------------------------------

/// Pixie Guide: a roll uses the higher of two dice (rule 706.6).
#[test]
fn pixie_guide_rolls_with_advantage() {
    let roller = CardDefinition::sorcery(OracleId::new("test-roll"), "Test Roll", "{0}")
        .spell(vec![], Effect::roll_die(20, vec![]));
    let s = Scenario::new()
        .battlefield(P0, &[PIXIE_GUIDE])
        .card_in_hand(P0, roller)
        .build();
    let (seed, high) = (0..100_000u64)
        .find_map(|seed| {
            let mut r = mtg_engine::rng::Rng::new(seed);
            let (a, b) = (r.below(20) + 1, r.below(20) + 1);
            (a < b).then_some((seed, b))
        })
        .unwrap();
    let mut s = s;
    s.rng = mtg_engine::rng::Rng::new(seed);
    let card = s.find_in_hand_named(P0, "Test Roll").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let naturals: Vec<u32> = s
        .history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::DieRolled { natural, .. } => Some(*natural),
            _ => None,
        })
        .collect();
    assert_eq!(naturals, vec![high as u32]);
}

// ----- Venture and dice cards (blue) -----------------------------------------------------

use mtg_engine::mechanics::dungeon::LOST_MINE_OF_PHANDELVER;
use mtg_engine::rng::Rng;

/// Resolves the stack, choosing Lost Mine of Phandelver when a dungeon is
/// asked for and keeping the whole scry; stops at any other decision.
fn settle_stack(s: &GameState) -> GameState {
    let mut s = s.clone();
    loop {
        match &s.pending {
            None if s.stack.is_empty() => return s,
            None => s = resolve_top(&s),
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseDungeon { options, .. },
                ..
            }) => {
                let i = options
                    .iter()
                    .position(|d| *d == LOST_MINE_OF_PHANDELVER)
                    .unwrap();
                s = option(&s, P0, i);
            }
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            }) => s = keep_all(&s),
            Some(_) => return s,
        }
    }
}

fn room(s: &GameState) -> Option<u32> {
    queries::dungeon_view(s, P0).map(|v| v.room)
}

fn with_completed_dungeon(s: &GameState) -> GameState {
    let mut done = s.clone();
    done.player_mut(P0)
        .completed_dungeons
        .push(LOST_MINE_OF_PHANDELVER);
    done
}

/// The game's next d20 rolls come up `naturals`.
fn rigged(s: &GameState, naturals: &[u64]) -> GameState {
    let seed = (0..200_000u64)
        .find(|seed| {
            let mut r = Rng::new(*seed);
            naturals.iter().all(|n| r.below(20) + 1 == *n)
        })
        .expect("a seed");
    let mut s = s.clone();
    s.rng = Rng::new(seed);
    s
}

/// Answers a pending trigger-target choice.
fn targets(s: &GameState, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    }
}

fn rolled(s: &GameState) -> bool {
    s.history
        .this_turn
        .iter()
        .any(|e| matches!(e, GameEvent::DieRolled { .. }))
}

/// Aberrant Mind Sorcerer: low roll, may put the card on top of the
/// library (both answers); high roll, returns it; only an instant or
/// sorcery card is a legal target.
#[test]
fn aberrant_mind_sorcerer_rolls_for_a_graveyard_spell() {
    let s = Scenario::new()
        .hand(P0, &[ABERRANT_MIND_SORCERER])
        .graveyard(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ABERRANT_MIND_SORCERER,
        vec![],
        Payment::from_pool(),
    ));
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(refused(&s, vec![Target::Object(bears)]), "a creature card");
    let s = targets(&s, vec![Target::Object(bolt)]);
    // 5: may put on top of the library.
    let yes = option(&resolve_top(&rigged(&s, &[5])), P0, 1);
    assert!(yes.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    assert!(yes.find_in_hand(P0, &LIGHTNING_BOLT).is_none());
    assert_eq!(yes.player(P0).library.len(), 3);
    let no = option(&resolve_top(&rigged(&s, &[5])), P0, 0);
    assert!(no.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(no.player(P0).library.len(), 2);
    // 15: returns it to hand.
    let high = resolve_top(&rigged(&s, &[15]));
    assert!(high.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

/// Arcane Investigator: {5}{U} rolls; low draws a card, high looks at three
/// and keeps one.
#[test]
fn arcane_investigator_searches_the_room() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCANE_INVESTIGATOR])
        .library(P0, &[ISLAND, FOREST, MOUNTAIN, SWAMP])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let inv = s.find_on_battlefield(P0, &ARCANE_INVESTIGATOR).unwrap();
    let i = ability_index(&s, inv, "Search the Room");
    let s = activate(&s, P0, inv, i, vec![], Payment::from_pool()).unwrap();
    let low = resolve_top(&rigged(&s, &[4]));
    assert_eq!(low.player(P0).hand.len(), 1);
    assert_eq!(low.player(P0).library.len(), 3);
    let high = resolve_top(&rigged(&s, &[14]));
    assert!(high.pending.is_some(), "chooses one of three");
    let forest = find_in_library(&high, P0, &FOREST).unwrap();
    let high = choose(&high, P0, vec![forest]);
    let high = settle_stack(&high);
    assert!(high.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(high.player(P0).hand.len(), 1);
    assert_eq!(high.player(P0).library.len(), 3);
    assert!(find_in_library(&high, P0, &SWAMP).is_some());
}

/// Bar the Gate: counters a creature spell and ventures; a noncreature
/// spell isn't a legal target.
#[test]
fn bar_the_gate_counters_a_creature_spell_and_ventures() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, OPT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .hand(P1, &[BAR_THE_GATE])
        .mana(P1, ManaType::Blue, 3)
        .library(P1, &[ISLAND, ISLAND])
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = cast(
        &s,
        P1,
        &BAR_THE_GATE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let mut s = resolve_top(&s);
    loop {
        match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseDungeon { options, .. },
                ..
            }) => {
                let i = options
                    .iter()
                    .position(|d| *d == LOST_MINE_OF_PHANDELVER)
                    .unwrap();
                s = option(&s, P1, i);
            }
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            }) => s = keep_all(&s),
            _ => break,
        }
    }
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(queries::dungeon_view(&s, P1).map(|v| v.room), Some(0));

    let s = Scenario::new()
        .hand(P0, &[OPT])
        .mana(P0, ManaType::Blue, 1)
        .hand(P1, &[BAR_THE_GATE])
        .mana(P1, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let opt = spell_at(&s, 0);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &BAR_THE_GATE,
            vec![Target::Object(opt)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Contact Other Plane: each band draws (and scries) its amount.
#[test]
fn contact_other_plane_draws_by_the_roll() {
    let s = Scenario::new()
        .hand(P0, &[CONTACT_OTHER_PLANE])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast(&s, P0, &CONTACT_OTHER_PLANE, vec![], Payment::from_pool());
    for (n, scry, drawn) in [(3, false, 2), (12, true, 2), (20, true, 3)] {
        let mut after = resolve_top(&rigged(&s, &[n]));
        if scry {
            assert!(
                matches!(
                    after.pending,
                    Some(Decision::EffectChoice {
                        choice: EffectChoice::Scry { .. },
                        ..
                    })
                ),
                "scry for {n}"
            );
            after = keep_all(&after);
        }
        assert_eq!(after.player(P0).hand.len(), drawn, "roll {n}");
    }
}

/// Displacer Beast: ventures as it enters; {3}{U} bounces it.
#[test]
fn displacer_beast_ventures_and_returns_to_hand() {
    let s = Scenario::new()
        .hand(P0, &[DISPLACER_BEAST])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle_stack(&cast(
        &s,
        P0,
        &DISPLACER_BEAST,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(room(&s), Some(0));
    let beast = s.find_on_battlefield(P0, &DISPLACER_BEAST).unwrap();
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Blue, 1);
    s.player_mut(P0).mana_pool.add(ManaType::Colorless, 3);
    let i = ability_index(&s, beast, "Return this creature");
    let s = resolve_top(&activate(&s, P0, beast, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &DISPLACER_BEAST).is_some());
}

/// Djinni Windseer: scries 1, 2 or 3 by the roll.
#[test]
fn djinni_windseer_scries_by_the_roll() {
    let s = Scenario::new()
        .hand(P0, &[DJINNI_WINDSEER])
        .library(P0, &[ISLAND, FOREST, MOUNTAIN, SWAMP])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DJINNI_WINDSEER,
        vec![],
        Payment::from_pool(),
    ));
    for (n, looked) in [(5, 1), (15, 2), (20, 3)] {
        let after = resolve_top(&rigged(&s, &[n]));
        match &after.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { looked: l, .. },
                ..
            }) => assert_eq!(l.len(), looked, "roll {n}"),
            other => panic!("expected a scry, got {other:?}"),
        }
    }
}

/// Eccentric Apprentice: ventures as it enters; with a completed dungeon,
/// at the beginning of combat an up-to-one target becomes a 1/1 flying
/// Bird (losing its other creature types); without one, nothing.
#[test]
fn eccentric_apprentice_ventures_and_makes_a_bird() {
    let s = Scenario::new()
        .hand(P0, &[ECCENTRIC_APPRENTICE])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle_stack(&cast(
        &s,
        P0,
        &ECCENTRIC_APPRENTICE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(room(&s), Some(0));

    let build = || {
        Scenario::new()
            .step(Step::PrecombatMain)
            .battlefield(P0, &[ECCENTRIC_APPRENTICE, HILL_GIANT])
            .library(P0, &[ISLAND, ISLAND])
            .build()
    };
    let none = build();
    let none = advance_until(&none, |s| {
        s.turn.step == Step::DeclareAttackers || s.pending.is_some() || !s.stack.is_empty()
    });
    assert!(none.stack.is_empty(), "no completed dungeon: no trigger");
    let done = with_completed_dungeon(&build());
    let done = advance_until(&done, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let giant = done.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let done = settle_stack(&targets(&done, vec![Target::Object(giant)]));
    assert_eq!(
        (done.power(giant), done.toughness(giant)),
        (Some(1), Some(1))
    );
    assert!(done.has_keyword(giant, Keyword::Flying));
    let ch = done.characteristics(giant).unwrap();
    assert!(ch.has_subtype("Bird") && !ch.has_subtype("Giant"));
}

/// Feywild Trickster: a Faerie Dragon for each roll of dice.
#[test]
fn feywild_trickster_makes_a_faerie_dragon_when_rolling() {
    let s = Scenario::new()
        .battlefield(P0, &[FEYWILD_TRICKSTER])
        .hand(P0, &[CONTACT_OTHER_PLANE])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast(&s, P0, &CONTACT_OTHER_PLANE, vec![], Payment::from_pool());
    let s = rigged(&s, &[2]);
    let s = settle_stack(&s);
    let dragon = s
        .find_on_battlefield_named(P0, "Faerie Dragon Token")
        .expect("a token");
    assert!(s.has_keyword(dragon, Keyword::Flying));
    assert!(rolled(&s));
}

/// Fly: enchanted creature has flying and ventures on combat damage to a
/// player.
#[test]
fn fly_gives_flying_and_ventures_on_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &FLY, P0, &GRIZZLY_BEARS)
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bears, Keyword::Flying));
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = settle_stack(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(room(&s), Some(0));
}

/// Power of Persuasion: 1-9 bounce, 10-19 owner's choice of top or
/// bottom, 20 steals until the end of your next turn; only an opponent's
/// creature is a legal target.
#[test]
fn power_of_persuasion_by_the_roll() {
    let s = Scenario::new()
        .hand(P0, &[POWER_OF_PERSUASION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .library(P1, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s.find_in_hand(P0, &POWER_OF_PERSUASION).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "own creature"
    );
    let s = cast(
        &s,
        P0,
        &POWER_OF_PERSUASION,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let low = resolve_top(&rigged(&s, &[6]));
    assert!(low.find_in_hand(P1, &HILL_GIANT).is_some());
    let mid = resolve_top(&rigged(&s, &[13]));
    let mid_top = option(&mid, P1, 0);
    assert!(mid_top.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(mid_top.player(P1).library.len(), 3);
    let top_id = mid_top.player(P1).library.first().copied().unwrap();
    assert_eq!(mid_top.object(top_id).unwrap().card.name, "Hill Giant");
    let mid_bottom = option(&mid, P1, 1);
    let bottom_id = mid_bottom.player(P1).library.last().copied().unwrap();
    assert_eq!(
        mid_bottom.object(bottom_id).unwrap().card.name,
        "Hill Giant"
    );
    let high = resolve_top(&rigged(&s, &[20]));
    let stolen = high.find_on_battlefield(P0, &HILL_GIANT).expect("stolen");
    assert_eq!(high.object(stolen).unwrap().controller, P0);
}

/// Scion of Stygia: flash; taps the creature, and on 10+ it also stays
/// tapped through its controller's next untap step.
#[test]
fn scion_of_stygia_taps_and_freezes() {
    let s = Scenario::new()
        .hand(P0, &[SCION_OF_STYGIA])
        .battlefield(P1, &[HILL_GIANT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCION_OF_STYGIA,
        vec![],
        Payment::from_pool(),
    ));
    assert!(refused(&s, vec![Target::Object(bears)]), "own creature");
    let s = targets(&s, vec![Target::Object(giant)]);
    let low = resolve_top(&rigged(&s, &[3]));
    assert!(low.object(giant).unwrap().tapped);
    let high = resolve_top(&rigged(&s, &[17]));
    assert!(high.object(giant).unwrap().tapped);
    // Through the opponent's untap step: low untaps, high doesn't.
    let through = |st: &GameState| {
        let mut st = st.clone();
        st.player_mut(P0).mana_pool = Default::default();
        advance_until(&st, |x| x.turn.number >= 2 && x.turn.step == Step::Draw)
    };
    let low = through(&low);
    let high = through(&high);
    assert!(!low.object(giant).unwrap().tapped, "untapped normally");
    assert!(high.object(giant).unwrap().tapped, "doesn't untap");
}

/// Secret Door: {4}{U}, sorcery speed, ventures.
#[test]
fn secret_door_ventures_at_sorcery_speed() {
    let build = |step: Step| {
        Scenario::new()
            .step(step)
            .battlefield(P0, &[SECRET_DOOR])
            .library(P0, &[ISLAND, ISLAND])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build()
    };
    let s = build(Step::PrecombatMain);
    let door = s.find_on_battlefield(P0, &SECRET_DOOR).unwrap();
    let i = ability_index(&s, door, "Venture");
    let busy = build(Step::BeginningOfCombat);
    assert!(activate(&busy, P0, door, i, vec![], Payment::from_pool()).is_err());
    let s = settle_stack(&activate(&s, P0, door, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(room(&s), Some(0));
}

/// Shortcut Seeker and Yuan-Ti Malison: combat damage to a player ventures.
#[test]
fn shortcut_seeker_and_malison_venture_on_damage() {
    for card in [SHORTCUT_SEEKER, YUAN_TI_MALISON] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, std::slice::from_ref(&card))
            .library(P0, &[ISLAND, ISLAND])
            .build();
        let c = s.find_on_battlefield(P0, &card).unwrap();
        let s = attack(&s, P0, &[c], P1);
        let s = advance_until(&s, |s| {
            s.turn.step == Step::CombatDamage && s.priority.is_some()
        });
        let s = settle_stack(&s);
        assert_eq!(room(&s), Some(0));
    }
}

/// Yuan-Ti Malison: can't be blocked while attacking alone, but can be
/// when another creature attacks with it.
#[test]
fn yuan_ti_malison_is_unblockable_only_alone() {
    let build = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[YUAN_TI_MALISON, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .library(P0, &[ISLAND, ISLAND])
            .build()
    };
    let s = build();
    let m = s.find_on_battlefield(P0, &YUAN_TI_MALISON).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let alone = advance_until(&attack(&s, P0, &[m], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step == Step::CombatDamage
    });
    if matches!(alone.pending, Some(Decision::DeclareBlockers { .. })) {
        assert!(
            apply(
                &alone,
                GameAction::declare_blockers(
                    P1,
                    vec![BlockDeclaration {
                        blocker: giant,
                        attacker: m
                    }]
                )
                .build(),
                &ApplyFlags::NONE
            )
            .is_err(),
            "can't block it alone"
        );
    }
    let s = build();
    let together = advance_until(&attack(&s, P0, &[m, bears], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &together,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: giant,
                    attacker: m
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_ok(),
        "can block it when not alone"
    );
}

/// Wizard's Spellbook exiling a Lightning Bolt from a graveyard with a
/// roll of `natural`: the choice to cast a copy.
fn spellbook(natural: u64, mana: &[ManaType]) -> GameState {
    let mut s = Scenario::new()
        .battlefield(P0, &[WIZARDS_SPELLBOOK])
        .graveyard(P1, &[LIGHTNING_BOLT]);
    for m in mana {
        s = s.mana(P0, *m, 1);
    }
    let mut s = s.build();
    s.rng = Rng::new(
        (0..1000)
            .find(|seed| Rng::new(*seed).below(20) + 1 == natural)
            .unwrap(),
    );
    let book = s.find_on_battlefield(P0, &WIZARDS_SPELLBOOK).unwrap();
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let i = ability_index(&s, book, "Exile target instant");
    let s = activate(
        &s,
        P0,
        book,
        i,
        vec![Target::Object(bolt)],
        Payment::default(),
    )
    .unwrap();
    resolve_top(&s)
}

/// The copy P0 is offered.
fn spellbook_copy(s: &GameState) -> ObjectId {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { copy, .. },
            ..
        }) => *copy,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => *card,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastOneOfCopies { copies, .. },
            ..
        }) => copies[0],
        other => panic!("no copy offered: {other:?}"),
    }
}

/// Wizard's Spellbook: on 1-9 the copy costs its mana, on 10-19 exactly
/// {1} of any mana, on 20 nothing; a copy not cast is gone.
#[test]
fn wizards_spellbook_casts_the_copy_by_the_roll() {
    let face = || vec![Target::Player(P1)];
    let offered = || Payment {
        alternative: Some(AlternativeCost::Offered),
        ..Payment::from_pool()
    };
    let bolted = |s: GameState| {
        let s = settle_stack(&s);
        assert_eq!(s.player(P1).life, 17);
        exiled(&s, &LIGHTNING_BOLT);
        assert_eq!(s.exile.len(), 1, "only the card itself");
    };
    let s = spellbook(5, &[ManaType::Red]);
    bolted(cast_from(&s, P0, spellbook_copy(&s), face(), Payment::from_pool()).unwrap());
    let s = spellbook(5, &[ManaType::Blue]);
    assert!(cast_from(&s, P0, spellbook_copy(&s), face(), Payment::from_pool()).is_err());

    let s = spellbook(15, &[ManaType::Blue]);
    let copy = spellbook_copy(&s);
    bolted(cast_from(&s, P0, copy, face(), offered()).unwrap());
    let declined = settle_stack(&option(&s, P0, 0));
    assert!(declined.object(copy).is_none());
    assert_eq!(declined.exile.len(), 1);
    // Its mana cost can't be paid instead.
    let s = spellbook(15, &[ManaType::Red]);
    assert!(cast_from(&s, P0, spellbook_copy(&s), face(), Payment::from_pool()).is_err());

    let s = spellbook(20, &[]);
    bolted(cast_from(&s, P0, spellbook_copy(&s), face(), free()).unwrap());
}
