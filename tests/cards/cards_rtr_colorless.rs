//! Behaviour tests for the colourless Return to Ravnica (RTR) cards (the
//! artifacts and lands): each test casts, activates, triggers or attacks
//! with the card and checks the result against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Helpers ---------------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn use_ability(s: &GameState, card: &OracleId, text: &str, targets: Vec<Target>) -> GameState {
    let id = s.find_on_battlefield(P0, card).unwrap();
    let i = ability_index(s, id, text);
    settle(&activate(s, P0, id, i, targets, Payment::from_pool()).unwrap())
}

/// The index of `source`'s first mana ability.
fn mana_ability_index(s: &GameState, source: ObjectId) -> usize {
    s.characteristics(source)
        .unwrap()
        .abilities
        .iter()
        .position(|x| matches!(x, Ability::Activated(a) if a.mana_ability))
        .expect("a mana ability")
}

/// A Keyrune taps for either of its two colours, and becomes a creature of
/// the given kind until end of turn (and isn't one before).
fn check_keyrune(
    keyrune: OracleId,
    colours: (ManaType, ManaType),
    subtype: &str,
    size: (i32, i32),
    keyword: Option<Keyword>,
) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&keyrune))
        .mana(P0, colours.0, 1)
        .mana(P0, colours.1, 1)
        .build();
    let id = s.find_on_battlefield(P0, &keyrune).unwrap();
    // The mana ability.
    let i = mana_ability_index(&s, id);
    for chosen in [colours.0, colours.1] {
        let after = activate_for_mana(&s, P0, id, i, Payment::from_pool(), chosen).unwrap();
        assert_eq!(after.player(P0).mana_pool.get(chosen), 2);
    }
    // Not a creature until the ability resolves.
    assert!(!s.is_creature(id));
    let s = use_ability(&s, &keyrune, "becomes", vec![]);
    assert!(s.is_creature(id));
    let c = s.characteristics(id).unwrap();
    assert!(c.has_type(CardType::Artifact), "still an artifact");
    assert!(c.has_subtype(subtype));
    assert_eq!(c.colors.len(), 2);
    assert_eq!(pt(&s, id), (Some(size.0), Some(size.1)));
    if let Some(k) = keyword {
        assert!(s.has_keyword(id, k));
    }
}

// ----- Keyrunes ----------------------------------------------------------------

#[test]
fn azorius_keyrune_becomes_a_bird() {
    check_keyrune(
        AZORIUS_KEYRUNE,
        (ManaType::White, ManaType::Blue),
        "Bird",
        (2, 2),
        Some(Keyword::Flying),
    );
}

#[test]
fn golgari_keyrune_becomes_a_deathtouch_insect() {
    check_keyrune(
        GOLGARI_KEYRUNE,
        (ManaType::Black, ManaType::Green),
        "Insect",
        (2, 2),
        Some(Keyword::Deathtouch),
    );
}

#[test]
fn rakdos_keyrune_becomes_a_first_strike_devil() {
    check_keyrune(
        RAKDOS_KEYRUNE,
        (ManaType::Black, ManaType::Red),
        "Devil",
        (3, 1),
        Some(Keyword::FirstStrike),
    );
}

#[test]
fn selesnya_keyrune_becomes_a_wolf() {
    check_keyrune(
        SELESNYA_KEYRUNE,
        (ManaType::Green, ManaType::White),
        "Wolf",
        (3, 3),
        None,
    );
}

#[test]
fn izzet_keyrune_becomes_a_two_one_elemental() {
    check_keyrune(
        IZZET_KEYRUNE,
        (ManaType::Blue, ManaType::Red),
        "Elemental",
        (2, 1),
        None,
    );
}

/// A Keyrune is a creature only until end of turn.
#[test]
fn a_keyrune_stops_being_a_creature_at_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SELESNYA_KEYRUNE])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6])
        .build();
    let id = s.find_on_battlefield(P0, &SELESNYA_KEYRUNE).unwrap();
    let s = use_ability(&s, &SELESNYA_KEYRUNE, "becomes", vec![]);
    assert!(s.is_creature(id));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(!s.is_creature(id));
}

/// Izzet Keyrune: whenever it deals combat damage to a player, you may draw
/// a card; if you do, discard a card.
#[test]
fn izzet_keyrune_loots_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[IZZET_KEYRUNE])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6])
        .build();
    let id = s.find_on_battlefield(P0, &IZZET_KEYRUNE).unwrap();
    let s = use_ability(&s, &IZZET_KEYRUNE, "becomes", vec![]);
    // The mana is spent; it deals 2 combat damage.
    let hit = settle(&hit_unblocked(&s, id));
    assert_eq!(hit.player(P1).life, 18);
    let s = match &hit.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Optional { .. },
            ..
        }) => option(&hit, P0, 1),
        other => panic!("expected the optional loot, got {other:?}"),
    };
    assert_eq!(s.player(P0).hand.len(), 2, "Forest and the drawn Plains");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    // Declined: nothing is drawn or discarded.
    let declined = settle(&option(&hit, P0, 0));
    assert_eq!(declined.player(P0).hand.len(), 1);
}

// ----- Artifacts ---------------------------------------------------------------

/// Civic Saber: +1/+0 for each of the equipped creature's colours.
#[test]
fn civic_saber_counts_the_equipped_creatures_colours() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HUSSAR_PATROL, RISEN_SANCTUARY])
        .battlefield(P0, &[MILLENNIAL_GARGOYLE])
        .attached(P0, &CIVIC_SABER, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(pt(&s, bears), (Some(3), Some(2)), "one colour");
    // Equip {1} moves it to a two-colour creature.
    let s = Scenario::new().mana(P0, ManaType::Colorless, 2).add_to(&s);
    let saber = s.find_on_battlefield(P0, &CIVIC_SABER).unwrap();
    let patrol = s.find_on_battlefield(P0, &HUSSAR_PATROL).unwrap();
    let gargoyle = s.find_on_battlefield(P0, &MILLENNIAL_GARGOYLE).unwrap();
    let i = ability_index(&s, saber, "Equip");
    let moved = settle(
        &activate(
            &s,
            P0,
            saber,
            i,
            vec![Target::Object(patrol)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(pt(&moved, patrol), (Some(4), Some(4)), "white and blue");
    assert_eq!(pt(&moved, bears), (Some(2), Some(2)));
    // A colourless creature gets +0/+0.
    let colourless = settle(
        &activate(
            &s,
            P0,
            saber,
            i,
            vec![Target::Object(gargoyle)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(pt(&colourless, gargoyle), (Some(2), Some(2)), "no colours");
}

/// Codex Shredder: target player mills a card.
#[test]
fn codex_shredder_mills_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[CODEX_SHREDDER])
        .library(P1, &[GRIZZLY_BEARS, FOREST, ISLAND])
        .build();
    let s = use_ability(
        &s,
        &CODEX_SHREDDER,
        "mills a card",
        vec![Target::Player(P1)],
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).library.len(), 2);
}

/// Codex Shredder: {5}, {T}, sacrifice it: return a card from your graveyard
/// to your hand (not itself).
#[test]
fn codex_shredder_returns_a_card_when_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[CODEX_SHREDDER])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let shredder = s.find_on_battlefield(P0, &CODEX_SHREDDER).unwrap();
    let theirs = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, shredder, "Return target card");
    assert!(
        activate(
            &s,
            P0,
            shredder,
            i,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "your graveyard only"
    );
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(
        &activate(
            &s,
            P0,
            shredder,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(!on_bf(&s, P0, &CODEX_SHREDDER));
}

/// Street Sweeper: whenever it attacks, destroy all Auras attached to target
/// land.
#[test]
fn street_sweeper_destroys_auras_on_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[STREET_SWEEPER])
        .battlefield(P1, &[FOREST, ISLAND])
        .attached(P1, &SECURITY_BLOCKADE, P1, &FOREST)
        .attached(P1, &CIVIC_SABER, P1, &ISLAND)
        .step(Step::DeclareAttackers)
        .build();
    let sweeper = s.find_on_battlefield(P0, &STREET_SWEEPER).unwrap();
    assert_eq!(pt(&s, sweeper), (Some(4), Some(6)));
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = attack(&s, P0, &[sweeper], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &SECURITY_BLOCKADE).is_some());
    assert!(on_bf(&s, P1, &CIVIC_SABER), "an Equipment isn't an Aura");
}

/// Street Sweeper targets a land only.
#[test]
fn street_sweeper_targets_only_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[STREET_SWEEPER])
        .battlefield(P1, &[FOREST, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let sweeper = s.find_on_battlefield(P0, &STREET_SWEEPER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[sweeper], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Volatile Rig: trample, attacks each combat if able.
#[test]
fn volatile_rig_must_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[VOLATILE_RIG])
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6])
        .build();
    let rig = s.find_on_battlefield(P0, &VOLATILE_RIG).unwrap();
    assert!(s.has_keyword(rig, Keyword::Trample));
    assert_eq!(pt(&s, rig), (Some(4), Some(4)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "it attacks each combat if able"
    );
    let s = attack(&s, P0, &[rig], P1);
    assert!(s.pending.is_none() || s.stack.is_empty());
}

/// Volatile Rig: whenever it's dealt damage, flip a coin; if you lose the
/// flip, sacrifice it. Both outcomes occur.
#[test]
fn volatile_rig_flips_when_dealt_damage() {
    let mut sacrificed = 0;
    let mut kept = 0;
    for seed in 0..40 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[VOLATILE_RIG])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let rig = s.find_on_battlefield(P0, &VOLATILE_RIG).unwrap();
        let s = settle(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(rig)],
            Payment::from_pool(),
        ));
        // 3 damage doesn't kill a 4/4.
        if on_bf(&s, P0, &VOLATILE_RIG) {
            kept += 1;
        } else {
            assert!(s.find_in_graveyard(P0, &VOLATILE_RIG).is_some());
            sacrificed += 1;
        }
    }
    assert!(
        sacrificed > 0 && kept > 0,
        "{sacrificed} sacrificed, {kept} kept"
    );
}

/// Volatile Rig: when it dies, flip a coin; if you lose the flip it deals 4
/// damage to each creature and each player. Both outcomes occur.
#[test]
fn volatile_rig_explodes_when_it_dies() {
    let mut exploded = 0;
    let mut quiet = 0;
    for seed in 0..40 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[VOLATILE_RIG, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 2)
            .build();
        let rig = s.find_on_battlefield(P0, &VOLATILE_RIG).unwrap();
        // Two Bolts: the 6 damage kills the Rig, whatever the coins say.
        let s = settle(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(rig)],
            Payment::from_pool(),
        ));
        let s = if on_bf(&s, P0, &VOLATILE_RIG) {
            settle(&cast(
                &s,
                P0,
                &LIGHTNING_BOLT,
                vec![Target::Object(rig)],
                Payment::from_pool(),
            ))
        } else {
            s
        };
        if on_bf(&s, P0, &VOLATILE_RIG) {
            continue;
        }
        let p1_life = s.player(P1).life;
        let p0_life = s.player(P0).life;
        if !on_bf(&s, P1, &HILL_GIANT) {
            assert!(!on_bf(&s, P0, &GRIZZLY_BEARS));
            assert_eq!(p1_life, 16);
            assert_eq!(p0_life, 16);
            exploded += 1;
        } else {
            assert!(on_bf(&s, P0, &GRIZZLY_BEARS));
            assert_eq!(p1_life, 20);
            quiet += 1;
        }
    }
    assert!(
        exploded > 0 && quiet > 0,
        "{exploded} exploded, {quiet} quiet"
    );
}

// ----- Lands -------------------------------------------------------------------

/// Grove of the Guardian: {T}: Add {C}; {3}{G}{W}, {T}, tap two untapped
/// creatures you control, sacrifice it: an 8/8 Elemental with vigilance.
#[test]
fn grove_of_the_guardian_makes_an_elemental() {
    let s = Scenario::new()
        .battlefield(P0, &[GROVE_OF_THE_GUARDIAN, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let grove = s.find_on_battlefield(P0, &GROVE_OF_THE_GUARDIAN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    // The mana ability.
    let i = mana_ability_index(&s, grove);
    let tapped = activate(&s, P0, grove, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Colorless), 4);
    // Needs two untapped creatures to tap.
    let i = ability_index(&s, grove, "Create an 8/8");
    let one = Scenario::new()
        .battlefield(P0, &[GROVE_OF_THE_GUARDIAN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let grove1 = one.find_on_battlefield(P0, &GROVE_OF_THE_GUARDIAN).unwrap();
    assert!(activate(&one, P0, grove1, i, vec![], Payment::from_pool()).is_err());
    let paid = Payment {
        additional: vec![AdditionalCost::Tap(vec![bears, giant])],
        ..Payment::from_pool()
    };
    let s = settle(&activate(&s, P0, grove, i, vec![], paid).unwrap());
    assert!(!on_bf(&s, P0, &GROVE_OF_THE_GUARDIAN), "sacrificed");
    let elemental = s.find_on_battlefield_named(P0, "Elemental Token").unwrap();
    assert_eq!(pt(&s, elemental), (Some(8), Some(8)));
    assert!(s.has_keyword(elemental, Keyword::Vigilance));
    assert!(s.object(bears).unwrap().tapped && s.object(giant).unwrap().tapped);
}

/// Transguild Promenade: enters tapped; sacrifice it unless you pay {1}; taps
/// for one mana of any colour.
#[test]
fn transguild_promenade_costs_one_or_is_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[TRANSGUILD_PROMENADE])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let entered = play_land(&s, P0, &TRANSGUILD_PROMENADE);
    let entered = resolve_top(&entered);
    let paid = pay(&entered, P0, Some(Payment::from_pool()));
    let paid = settle(&paid);
    let promenade = paid.find_on_battlefield(P0, &TRANSGUILD_PROMENADE).unwrap();
    assert!(paid.object(promenade).unwrap().tapped, "enters tapped");
    let declined = settle(&pay(&entered, P0, None));
    assert!(!on_bf(&declined, P0, &TRANSGUILD_PROMENADE));
    assert!(
        declined
            .find_in_graveyard(P0, &TRANSGUILD_PROMENADE)
            .is_some()
    );
    // Untapped, it makes one mana of any colour.
    let s = Scenario::new()
        .battlefield(P0, &[TRANSGUILD_PROMENADE])
        .build();
    let id = s.find_on_battlefield(P0, &TRANSGUILD_PROMENADE).unwrap();
    let i = mana_ability_index(&s, id);
    for colour in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ] {
        let after = activate_for_mana(&s, P0, id, i, Payment::from_pool(), colour).unwrap();
        assert_eq!(after.player(P0).mana_pool.get(colour), 1);
    }
}

#[test]
fn tablet_of_the_guilds_gains_life_for_each_chosen_color_a_spell_is() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                TABLET_OF_THE_GUILDS,
                LLANOWAR_ELVES,
                GRIZZLY_BEARS,
                DREG_MANGLER,
            ],
        )
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TABLET_OF_THE_GUILDS,
        vec![],
        Payment::from_pool(),
    ));
    // The second color must differ from the first.
    let s = option(&s, P0, 2); // black
    assert!(act_refused(&s, 2));
    let s = option(&s, P0, 4); // green
    let tablet = s.find_on_battlefield(P0, &TABLET_OF_THE_GUILDS).unwrap();
    let o = s.object(tablet).unwrap();
    assert_eq!(
        (o.chosen_color, o.second_chosen_color),
        (Some(Color::Black), Some(Color::Green))
    );
    // One chosen color: 1 life.
    let s = resolve_all(&cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 21);
    // Both chosen colors: 2 life.
    let s = resolve_all(&cast(&s, P0, &DREG_MANGLER, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn tablet_of_the_guilds_ignores_spells_of_other_colors() {
    let s = Scenario::new()
        .hand(P0, &[TABLET_OF_THE_GUILDS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TABLET_OF_THE_GUILDS,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 2); // black
    let s = option(&s, P0, 4); // green
    let s = resolve_all(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20, "red isn't a chosen color");
    assert_eq!(s.player(P1).life, 17);
}

/// Resolves everything on the stack.
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Whether choosing option `n` is refused right now.
fn act_refused(s: &GameState, n: usize) -> bool {
    apply(
        s,
        GameAction::ChooseOption {
            player: P0,
            option: n,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}
