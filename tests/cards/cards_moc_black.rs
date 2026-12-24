//! Behaviour tests for the black March of the Machine Commander (MOC)
//! cards, each checked against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Blight Titan: mills two, then incubates the creature cards in your
/// graveyard, the milled ones included.
#[test]
fn blight_titan_mills_then_incubates() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BLIGHT_TITAN])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[SERRA_ANGEL])
        .library(P0, &[SERRA_ANGEL, FOREST, FOREST])
        .build();
    let s = resolve_stack(&play(&s, P0, &BLIGHT_TITAN, vec![]));
    assert_eq!(s.player(P0).library.len(), 1);
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus(&s, incubator), 2);
}

/// Exsanguinator Cavalry: any Knight you control, itself included, gets
/// the counter and makes a Blood for its combat damage to a player.
#[test]
fn exsanguinator_cavalry_rewards_each_knight() {
    let s = Scenario::new()
        .battlefield(P0, &[EXSANGUINATOR_CAVALRY, WHITE_KNIGHT, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let (cavalry, knight, bears) = (
        bf(&s, P0, &EXSANGUINATOR_CAVALRY),
        bf(&s, P0, &WHITE_KNIGHT),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    let s = attack(&s, P0, &[cavalry, knight, bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!([cavalry, knight, bears].map(|id| plus(&s, id)), [1, 1, 0]);
    let blood = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Blood Token")
        .count();
    assert_eq!(blood, 2);
}

/// Infernal Sovereign: no draw step, and a card and a life for each land
/// played and spell cast.
#[test]
fn infernal_sovereign_draws_for_lands_and_spells() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[INFERNAL_SOVEREIGN])
        .hand(P0, &[FOREST, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    assert_eq!((s.player(P0).life, s.player(P0).library.len()), (19, 4));
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!((s.player(P0).life, s.player(P0).library.len()), (18, 3));

    let s = at_upkeep_of(Scenario::new().battlefield(P0, &[INFERNAL_SOVEREIGN]), P0);
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert_eq!(s.player(P0).library.len(), 10);
}

/// Liliana's Talent: a creature that deals any damage to the enchanted
/// planeswalker is destroyed; a noncreature source isn't.
#[test]
fn lilianas_talent_destroys_creatures_that_damage_the_planeswalker() {
    let s = Scenario::new()
        .battlefield(P0, &[ELSPETH_SUNS_CHAMPION])
        .attached(P0, &LILIANAS_TALENT, P0, &ELSPETH_SUNS_CHAMPION)
        .battlefield(P1, &[GRIZZLY_BEARS, PRODIGAL_SORCERER])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let elspeth = bf(&s, P0, &ELSPETH_SUNS_CHAMPION);
    let tim = bf(&s, P1, &PRODIGAL_SORCERER);
    let target = vec![Target::Object(elspeth)];
    let i = ability_index(&s, tim, "1 damage");
    let pinged = activate(&s, P1, tim, i, target.clone(), Payment::default()).unwrap();
    let pinged = resolve_stack(&pinged);
    assert!(pinged.find_in_graveyard(P1, &PRODIGAL_SORCERER).is_some());
    let bolted = cast(&s, P1, &LIGHTNING_BOLT, target, Payment::from_pool());
    let bolted = resolve_top(&bolted);
    assert!(bolted.stack.is_empty());

    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = at_declare_attackers(&s);
    let declared = vec![AttackDeclaration {
        attacker: bears,
        target: AttackTarget::Planeswalker(elspeth),
    }];
    let s = act(&s, GameAction::declare_attackers(P1, declared).build());
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &PRODIGAL_SORCERER).is_some());
}

/// Liliana's Talent: "[−8]: Put all creature cards from all graveyards onto
/// the battlefield under your control."
#[test]
fn lilianas_talent_gives_the_planeswalker_a_minus_eight() {
    let s = Scenario::new()
        .battlefield(P0, &[ELSPETH_SUNS_CHAMPION])
        .counters(P0, &ELSPETH_SUNS_CHAMPION, CounterKind::Loyalty, 5)
        .attached(P0, &LILIANAS_TALENT, P0, &ELSPETH_SUNS_CHAMPION)
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[SERRA_ANGEL, FOREST])
        .build();
    let elspeth = bf(&s, P0, &ELSPETH_SUNS_CHAMPION);
    let i = ability_index(&s, elspeth, "all graveyards");
    let s = resolve_top(&activate(&s, P0, elspeth, i, vec![], Payment::default()).unwrap());
    bf(&s, P0, &GRIZZLY_BEARS);
    bf(&s, P0, &SERRA_ANGEL);
}

/// Locthwain Lancer: it and another nontoken Knight dying together trigger
/// once each; a token Knight doesn't.
#[test]
fn locthwain_lancer_sees_each_nontoken_knight_die() {
    let token = cards::token(&cards::token_ids::KNIGHT_2_2_WHITE_BLUE).unwrap();
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LOCTHWAIN_LANCER, WHITE_KNIGHT, GRIZZLY_BEARS])
        .battlefield(P1, &[WHITE_KNIGHT])
        .permanent(P0, token)
        .hand(P0, &[WRATH_OF_GOD])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_stack(&play(&s, P0, &WRATH_OF_GOD, vec![]));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Path of the Schemer: a creature card just milled, or one that was in a
/// graveyard already, whoever's (ruling), comes back yours and an artifact;
/// then both vote.
#[test]
fn path_of_the_schemer_builds_a_creature() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PATH_OF_THE_SCHEMER])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST, FOREST])
        .library(P1, &[HILL_GIANT, FOREST, FOREST])
        .build();
    let s = play(&s, P0, &PATH_OF_THE_SCHEMER, vec![]);
    for (owner, card) in [(P0, GRIZZLY_BEARS), (P1, HILL_GIANT)] {
        let s = choose(&s, P0, vec![s.find_in_graveyard(owner, &card).unwrap()]);
        let back = bf(&s, P0, &card);
        let types = s.characteristics(back).unwrap().types;
        assert!(types.contains(&CardType::Artifact) && types.contains(&CardType::Creature));
        let s = option(&option(&s, P0, 1), P1, 1);
        assert!(s.pending.is_none() && s.stack.is_empty());
    }
}
