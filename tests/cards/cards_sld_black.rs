//! Behaviour tests for the black cards of Secret Lair Drop (SLD): each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Not a creature until you control three permanents you don't own.
#[test]
fn arvinox_the_mind_flail_needs_three_stolen_permanents() {
    let mut s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ARVINOX_THE_MIND_FLAIL])
        .battlefield(P1, &[FOREST, SWAMP, ISLAND])
        .hand(
            P1,
            &[HARMLESS_OFFERING, HARMLESS_OFFERING, HARMLESS_OFFERING],
        )
        .mana(P1, ManaType::Red, 9)
        .build();
    let arvinox = bf(&s, P0, &ARVINOX_THE_MIND_FLAIL);
    for land in [FOREST, SWAMP, ISLAND] {
        assert!(
            !s.characteristics(arvinox)
                .unwrap()
                .types
                .contains(&CardType::Creature)
        );
        s = give_away(&s, P1, bf(&s, P1, &land));
    }
    let c = s.characteristics(arvinox).unwrap();
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Enchantment));
    assert_eq!(pt(&s, arvinox), (9, 9));
}

/// The bottom card goes face down; you may cast it, with any colour of
/// mana, on a later turn, if it's a permanent spell.
#[test]
fn arvinox_the_mind_flail_casts_permanents_from_the_bottom() {
    for (bottom, castable) in [(GRIZZLY_BEARS, true), (LIGHTNING_BOLT, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[ARVINOX_THE_MIND_FLAIL])
            .unknown_library(P0, 10)
            .library(P1, &[HILL_GIANT, FOREST, FOREST, FOREST, bottom.clone()])
            .build();
        let s = through_end_step(&s);
        let card = exiled(&s, &bottom);
        assert!(s.object(card).unwrap().face_down);
        assert_eq!(s.player(P1).library.len(), 4);
        let s = advance_until(&s, |s| {
            s.turn.number == 3 && s.turn.step == Step::PrecombatMain
        });
        let s = Scenario::new().mana(P0, ManaType::Blue, 2).add_to(&s);
        let targets = if castable {
            vec![]
        } else {
            vec![Target::Player(P1)]
        };
        let cast = cast_from(&s, P0, card, targets, Payment::from_pool());
        assert_eq!(cast.is_ok(), castable, "{cast:?}");
        if let Ok(s) = cast {
            bf(&resolve_top(&s), P0, &GRIZZLY_BEARS);
        }
    }
}

/// The defending player picks which creature; you get a Walker. With no
/// creature to sacrifice, no Walker.
#[test]
fn gisas_favorite_shovel_digs_up_a_walker() {
    let set_up = |theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &GISAS_FAVORITE_SHOVEL, P0, &GRIZZLY_BEARS)
            .battlefield(P1, theirs)
            .step(Step::DeclareAttackers)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        assert_eq!(pt(&s, bears), (4, 2));
        assert!(s.has_keyword(bears, Keyword::Menace));
        resolve_top(&attack(&s, P0, &[bears], P1))
    };
    let s = set_up(&[HILL_GIANT, ELVISH_MYSTIC]);
    let s = choose(&s, P1, vec![bf(&s, P1, &ELVISH_MYSTIC)]);
    bf(&s, P1, &HILL_GIANT);
    assert!(s.find_in_graveyard(P1, &ELVISH_MYSTIC).is_some());
    let walker = s.find_on_battlefield_named(P0, "Walker").unwrap();
    assert_eq!(pt(&s, walker), (2, 2));
    assert!(s.characteristics(walker).unwrap().has_subtype("Zombie"));
    let s = set_up(&[]);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield_named(P0, "Walker").is_none());
}

/// Rule 608.2k: the defending player is the one the creature attacked, even
/// with the Equipment gone.
#[test]
fn gisas_favorite_shovel_works_once_destroyed() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &GISAS_FAVORITE_SHOVEL, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[SHATTER])
        .mana(P1, ManaType::Red, 2)
        .step(Step::DeclareAttackers)
        .build();
    let shovel = bf(&s, P0, &GISAS_FAVORITE_SHOVEL);
    let s = attack(&s, P0, &[bf(&s, P0, &GRIZZLY_BEARS)], P1);
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &SHATTER, vec![Target::Object(shovel)]);
    assert!(s.find_in_graveyard(P0, &GISAS_FAVORITE_SHOVEL).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield_named(P0, "Walker").is_some());
}

/// +2/+0 for each Treasure, one tapped Treasure a turn whoever sacrifices,
/// tokens and all.
#[test]
fn evin_waterdeep_opportunist_makes_one_treasure_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[EVIN_WATERDEEP_OPPORTUNIST, GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[DIABOLIC_EDICT, VILLAGE_RITES])
        .battlefield(P1, &[ELVISH_MYSTIC])
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 5)
        .build();
    let evin = bf(&s, P0, &EVIN_WATERDEEP_OPPORTUNIST);
    assert_eq!(pt(&s, evin), (2, 4));
    let s = resolve_stack(&play(&s, P0, &DIABOLIC_EDICT, vec![Target::Player(P1)]));
    let treasure = bf(&s, P0, &cards::token_ids::TREASURE);
    assert!(s.object(treasure).unwrap().tapped);
    assert_eq!(pt(&s, evin), (4, 4));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast(&s, P0, &VILLAGE_RITES, vec![], sacrificing(bears)));
    assert_eq!(
        s.find_all_on_battlefield(P0, &cards::token_ids::TREASURE)
            .len(),
        1
    );
}

/// Ward—Sacrifice a creature: countered unless its controller does; the
/// sacrifice makes the Treasure too.
#[test]
fn evin_waterdeep_opportunist_has_ward_sacrifice_a_creature() {
    for pays in [false, true] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[EVIN_WATERDEEP_OPPORTUNIST])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P1, &[MURDER])
            .mana(P1, ManaType::Black, 3)
            .build();
        let evin = bf(&s, P0, &EVIN_WATERDEEP_OPPORTUNIST);
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let murder = cast(
            &s,
            P1,
            &MURDER,
            vec![Target::Object(evin)],
            Payment::from_pool(),
        );
        let s = resolve_top(&murder);
        let s = choose(&s, P1, if pays { vec![bears] } else { vec![] });
        assert_eq!(s.stack.len(), if pays { 2 } else { 0 });
        let s = resolve_stack(&s);
        assert_eq!(
            s.find_on_battlefield(P0, &EVIN_WATERDEEP_OPPORTUNIST)
                .is_none(),
            pays
        );
        assert_eq!(
            s.find_on_battlefield(P0, &cards::token_ids::TREASURE)
                .is_some(),
            pays
        );
    }
}

/// The Meep: sacrificing another creature as it attacks sets your creatures'
/// base power and toughness to its mana value, this turn, counters on top.
#[test]
fn the_meep_resizes_your_creatures_to_the_sacrificed_ones_mana_value() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_MEEP, SERRA_ANGEL, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let meep = bf(&s, P0, &THE_MEEP);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let asked = resolve_top(&attack(&s, P0, &[meep], P1));
    let declined = choose(&asked, P0, vec![]);
    assert_eq!(pt(&declined, meep), (0, 4));
    assert!(
        apply(
            &asked,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![meep]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another creature"
    );
    let s = choose(&asked, P0, vec![angel]);
    assert_eq!(pt(&s, meep), (5, 5));
    assert_eq!(pt(&s, bears), (6, 6));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(pt(&s, meep), (0, 4));
}

/// The Meep: a sacrificed token has mana value 0, so the creatures die.
#[test]
fn the_meep_sacrificing_a_token_makes_everything_zero() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_MEEP])
        .hand(P0, &[DRAGON_FODDER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = to_declare_attackers(&play(&s, P0, &DRAGON_FODDER, vec![]));
    let goblin = s.find_on_battlefield_named(P0, "Goblin Token").unwrap();
    let s = resolve_top(&attack(&s, P0, &[bf(&s, P0, &THE_MEEP)], P1));
    let s = choose(&s, P0, vec![goblin]);
    assert!(s.find_in_graveyard(P0, &THE_MEEP).is_some());
    assert!(s.permanents().next().is_none());
}

/// The Meep: ward, pay 3 life.
#[test]
fn the_meep_wards_for_three_life() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THE_MEEP])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .build();
    let meep = bf(&s, P0, &THE_MEEP);
    let asked = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(meep)],
        Payment::from_pool(),
    ));
    let declined = resolve_stack(&pay(&asked, P1, None));
    assert!(declined.find_on_battlefield(P0, &THE_MEEP).is_some());
    assert_eq!(declined.player(P1).life, 20);
    let paid = resolve_stack(&pay(&asked, P1, Some(Payment::default())));
    assert!(paid.find_in_graveyard(P0, &THE_MEEP).is_some());
    assert_eq!(paid.player(P1).life, 17);
}

/// The Ghoul: his own death, or another nontoken Zombie's, gives a player
/// two rad counters, and you a Treasure if you chose yourself.
#[test]
fn the_ghoul_irradiates_a_player_as_zombies_die() {
    let zombie = cards::token(&cards::token_ids::ZOMBIE_2_2_BLACK).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[THE_GHOUL_GUNSLINGER, BOG_RAIDERS])
        .permanent(P0, zombie)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bolt = |s: &GameState, id| {
        let at = vec![Target::Object(id)];
        resolve_top(&cast(s, P0, &LIGHTNING_BOLT, at, Payment::from_pool()))
    };
    let rad = |s: &GameState, p| s.player(p).counter(&CounterKind::rad());
    let treasures = |s: &GameState| s.find_on_battlefield_named(P0, "Treasure Token").is_some();
    let s = bolt(&s, s.find_on_battlefield_named(P0, "Zombie Token").unwrap());
    assert!(s.stack.is_empty() && s.pending.is_none(), "a token");
    let s = bolt(&s, bf(&s, P0, &BOG_RAIDERS));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!((rad(&s, P1), treasures(&s)), (2, false));
    let s = bolt(&s, bf(&s, P0, &THE_GHOUL_GUNSLINGER));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    assert_eq!((rad(&s, P0), treasures(&s)), (2, true));
}

/// Shaddam IV: you become the monarch; while you are, another nontoken
/// creature dying offers a Treasure for 1 life; your end step destroys the
/// opponents' creature with the greatest power.
#[test]
fn shaddam_iv_profits_from_death_while_he_reigns() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PADISHAH_EMPEROR_SHADDAM_IV])
        .unknown_library(P0, 5)
        .battlefield(P0, &[CRAW_WURM])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let s = resolve_stack(&play(&s, P0, &PADISHAH_EMPEROR_SHADDAM_IV, vec![]));
    assert_eq!(s.monarch, Some(P0));
    let end = advance_until(&s, |s| s.turn.step == Step::End);
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let choose = |target| {
        let targets = vec![Target::Object(target)];
        let choice = GameAction::ChooseTargets {
            player: P0,
            targets,
        };
        apply(&end, choice, &ApplyFlags::NONE)
    };
    assert!(choose(bears).is_err(), "not the greatest power");
    assert!(choose(bf(&s, P0, &CRAW_WURM)).is_err(), "yours");
    let treasures = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.name.starts_with("Treasure"))
            .count()
    };
    // Under the monarch's card for the end step.
    let after = |monarch| {
        let mut s = choose(giant).unwrap_or_else(|_| end.clone());
        s.monarch = Some(monarch);
        while s.pending.is_none() && !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
        s
    };
    let no = after(P1);
    assert!(no.pending.is_none(), "no longer the monarch");
    assert_eq!(treasures(&no), 0);
    let dead = after(P0);
    let paid = apply(
        &dead,
        GameAction::PayCost {
            player: P0,
            payment: Some(Payment::default()),
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!((treasures(&paid), paid.player(P0).life), (1, 19));
}

/// Incarnation Technique: mills five, then a creature card must be returned,
/// one milled or one that was there already.
#[test]
fn incarnation_technique_returns_any_creature_card() {
    let s = pool_for(Scenario::new(), P0, "{4}{B}")
        .hand(P0, &[INCARNATION_TECHNIQUE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, HILL_GIANT, FOREST, FOREST, FOREST, ISLAND])
        .build();
    let s = option(&play(&s, P0, &INCARNATION_TECHNIQUE, vec![]), P0, 0);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 1);
    let none = GameAction::ChooseObjects {
        player: P0,
        objects: vec![],
    };
    assert!(apply(&s, none, &ApplyFlags::NONE).is_err(), "not a may");
    for card in [GRIZZLY_BEARS, HILL_GIANT] {
        let back = s.find_in_graveyard(P0, &card).unwrap();
        bf(&choose(&s, P0, vec![back]), P0, &card);
    }
}

/// Incarnation Technique: demonstrated, each player mills and returns from
/// their own graveyard, the opponent first.
#[test]
fn incarnation_technique_demonstrated() {
    let s = pool_for(Scenario::new(), P0, "{4}{B}")
        .hand(P0, &[INCARNATION_TECHNIQUE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[HILL_GIANT])
        .library(P0, &[FOREST; 12])
        .library(P1, &[FOREST; 12])
        .build();
    let settled = |s: &GameState, p| match s.pending {
        Some(_) => {
            let left = s.player(p).graveyard.clone();
            let creature = |id: &ObjectId| s.object(*id).unwrap().card.name != "Forest";
            choose(s, p, left.into_iter().filter(creature).collect())
        }
        None => s.clone(),
    };
    let s = option(&play(&s, P0, &INCARNATION_TECHNIQUE, vec![]), P0, 1);
    let s = settled(&resolve_top(&s), P1);
    bf(&s, P1, &HILL_GIANT);
    assert_eq!(s.player(P1).library.len(), 7);
    assert_eq!(s.player(P0).library.len(), 12);
    let s = settled(&resolve_top(&s), P0);
    bf(&s, P0, &GRIZZLY_BEARS);
    // The spell itself mills five more and finds no creature card.
    let s = resolve_top(&s);
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Saw in Half: the creature's controller gets two copies of half its size
/// as it last was, rounded up (rule 608.2h).
#[test]
fn saw_in_half_leaves_two_halves() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[SAW_IN_HALF])
        .mana(P0, ManaType::Black, 3)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(
        &try_cast(
            &s,
            P0,
            &SAW_IN_HALF,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let halves = s.permanents_controlled_by(P1);
    assert_eq!(halves.len(), 2);
    for id in halves {
        assert_eq!(face_name(&s, id), "Serra Angel");
        // 5/5: half, rounded up, and no counter.
        assert_eq!(pt(&s, id), (3, 3));
        assert!(s.has_keyword(id, Keyword::Flying));
    }
}

/// Saw in Half: a creature that isn't destroyed leaves no tokens.
#[test]
fn saw_in_half_needs_the_creature_to_die() {
    let s = Scenario::new()
        .battlefield(P1, &[DARKSTEEL_MYR])
        .hand(P0, &[SAW_IN_HALF])
        .mana(P0, ManaType::Black, 3)
        .build();
    let myr = bf(&s, P1, &DARKSTEEL_MYR);
    let target = vec![Target::Object(myr)];
    let s = try_cast(&s, P0, &SAW_IN_HALF, target, Payment::from_pool()).unwrap();
    assert_eq!(resolve_top(&s).permanents_controlled_by(P1), [myr]);
}
