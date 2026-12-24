//! Avatar: The Last Airbender Eternal (TLE) red cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn red(s: &GameState, player: PlayerId) -> u32 {
    s.player(player).mana_pool.get(ManaType::Red)
}

fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == format!("{name} Token"))
        .count()
}

fn lore(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::lore())
}

fn bolt(s: &GameState, player: PlayerId, at: Target) -> GameState {
    resolve_top(&cast(
        s,
        player,
        &LIGHTNING_BOLT,
        vec![at],
        Payment::from_pool(),
    ))
}

/// To the beginning of combat with something on the stack or to decide.
fn to_combat_trigger(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::BeginningOfCombat && (s.pending.is_some() || !s.stack.is_empty())
    })
}

/// Fire Nation Turret: at combat up to one creature gets +2/+0 and
/// firebending 2.
#[test]
fn fire_nation_turret_arms_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRE_NATION_TURRET, GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_combat_trigger(&s);
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(pt(&none, bears), (2, 2));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(pt(&s, bears), (4, 2));
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[bears], P1));
    assert_eq!(red(&s, P0), 2);
}

/// Fire Nation Turret: {R} for a charge counter, and fifty of them removed
/// for 50 damage; 49 aren't enough.
#[test]
fn fire_nation_turret_fires_fifty_charges() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRE_NATION_TURRET])
        .counters(
            P0,
            &FIRE_NATION_TURRET,
            CounterKind::Named("charge".into()),
            49,
        )
        .mana(P0, ManaType::Red, 1)
        .build();
    let fire = |s: &GameState| {
        use_ability(
            s,
            P0,
            &FIRE_NATION_TURRET,
            "Remove fifty",
            vec![Target::Player(P1)],
        )
    };
    assert!(fire(&s).is_err());
    let s = resolve_top(&use_ability(&s, P0, &FIRE_NATION_TURRET, "{R}: Put", vec![]).unwrap());
    let s = fire(&s).unwrap();
    let turret = s.object(bf(&s, P0, &FIRE_NATION_TURRET)).unwrap();
    assert_eq!(turret.counter(&CounterKind::Named("charge".into())), 0);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, -30);
}

/// Momo's Heist: an artifact is taken, untapped and hasty, and sacrificed at
/// the next end step.
#[test]
fn momos_heist_borrows_an_artifact() {
    let s = plenty(Scenario::new(), P0)
        .battlefield_tapped(P1, &[ORNITHOPTER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MOMOS_HEIST])
        .build();
    let bears = vec![Target::Object(bf(&s, P1, &GRIZZLY_BEARS))];
    assert!(try_cast(&s, P0, &MOMOS_HEIST, bears, Payment::from_pool()).is_err());
    let thopter = bf(&s, P1, &ORNITHOPTER);
    let s = play(&s, P0, &MOMOS_HEIST, vec![Target::Object(thopter)]);
    let o = s.object(thopter).unwrap();
    assert_eq!(o.controller, P0);
    assert!(!o.tapped);
    assert!(s.has_keyword(thopter, Keyword::Haste));
    let s = attack(&to_declare_attackers(&s), P0, &[thopter], P1);
    let s = through_end_step(&s);
    assert!(s.find_in_graveyard(P1, &ORNITHOPTER).is_some());
}

/// Avatar Roku: whichever player attacks, once, his controller gets six {R}
/// that last until the end of combat.
#[test]
fn avatar_roku_adds_mana_whenever_a_player_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[AVATAR_ROKU_FIREBENDER, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = attack(&to_declare_attackers(&s), P0, &[bears, giant], P1);
    assert_eq!(s.stack.len(), 1, "once for the attack");
    let s = resolve_top(&s);
    assert_eq!(red(&s, P0), 6);
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &AVATAR_ROKU_FIREBENDER,
            "+3/+0",
            vec![Target::Object(bears)],
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, bears), (5, 2));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(red(&s, P0), 3);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(red(&s, P0), 0);

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AVATAR_ROKU_FIREBENDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P1, &[bears], P0));
    assert_eq!(red(&s, P0), 6);
    assert_eq!(red(&s, P1), 0);
}

fn chong_attack(attackers: &[&OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[CHONG_AND_LILY_NOMADS, MOKU_MEANDERING_DRUMMER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[FOUNDING_OF_OMASHU, THE_CAVE_OF_TWO_LOVERS])
        .battlefield(P1, &[FOUNDING_OF_OMASHU])
        .step(Step::BeginningOfCombat)
        .build();
    let ids: Vec<ObjectId> = attackers.iter().map(|c| bf(&s, P0, c)).collect();
    attack(&to_declare_attackers(&s), P0, &ids, P1)
}

/// Chong and Lily: a Bard attacking puts a lore counter on each of any
/// number of target Sagas, whose chapters trigger.
#[test]
fn chong_and_lily_advance_sagas() {
    let s = chong_attack(&[&GRIZZLY_BEARS]);
    assert!(s.pending.is_none() && s.stack.is_empty(), "no Bard attacks");

    let s = option(
        &chong_attack(&[&CHONG_AND_LILY_NOMADS, &MOKU_MEANDERING_DRUMMER]),
        P0,
        0,
    );
    let mine = [
        bf(&s, P0, &FOUNDING_OF_OMASHU),
        bf(&s, P0, &THE_CAVE_OF_TWO_LOVERS),
    ];
    let theirs = Target::Object(bf(&s, P1, &FOUNDING_OF_OMASHU));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![theirs]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let none = choose_targets(&s, P0, vec![]);
    assert_eq!(none.stack.len(), 1, "once for both Bards");
    assert_eq!(lore(&resolve_top(&none), mine[0]), 1);
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        mine.iter().map(|id| Target::Object(*id)).collect(),
    ));
    assert_eq!((lore(&s, mine[0]), lore(&s, mine[1])), (2, 2));
    assert_eq!(s.stack.len(), 2, "both second chapters");
}

/// Chong and Lily's other mode: +1/+0 for each lore counter among the
/// Sagas their controller controls.
#[test]
fn chong_and_lily_pump_for_lore_counters() {
    let s = resolve_top(&option(&chong_attack(&[&MOKU_MEANDERING_DRUMMER]), P0, 1));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (4, 2));
    assert_eq!(pt(&s, bf(&s, P0, &CHONG_AND_LILY_NOMADS)), (5, 3));
}

/// Fang attacking gives another legendary creature +X/+0, X his power as it
/// resolves.
#[test]
fn fang_lends_his_power() {
    let s = Scenario::new()
        .battlefield(P0, &[FANG_ROKUS_COMPANION, ISAMARU_HOUND_OF_KONDA])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &FANG_ROKUS_COMPANION, CounterKind::PlusOnePlusOne, 1)
        .build();
    let fang = bf(&s, P0, &FANG_ROKUS_COMPANION);
    let isamaru = bf(&s, P0, &ISAMARU_HOUND_OF_KONDA);
    let s = attack(&to_declare_attackers(&s), P0, &[fang], P1);
    let s = if s.pending.is_some() {
        for wrong in [fang, bf(&s, P0, &GRIZZLY_BEARS)] {
            assert!(
                apply(
                    &s,
                    GameAction::ChooseTargets {
                        player: P0,
                        targets: vec![Target::Object(wrong)]
                    },
                    &ApplyFlags::NONE
                )
                .is_err()
            );
        }
        choose_targets(&s, P0, vec![Target::Object(isamaru)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(pt(&s, isamaru), (7, 2));
}

/// Fang dies: he comes back a Dragon Spirit, and dies for good the second
/// time.
#[test]
fn fang_returns_once_as_a_spirit() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FANG_ROKUS_COMPANION])
        .hand(P0, &[MURDER, MURDER])
        .build();
    let murder = |s: &GameState| {
        let fang = Target::Object(bf(s, P0, &FANG_ROKUS_COMPANION));
        play(s, P0, &MURDER, vec![fang])
    };
    let s = resolve_stack(&murder(&s));
    let fang = bf(&s, P0, &FANG_ROKUS_COMPANION);
    let c = s.characteristics(fang).unwrap();
    assert!(c.has_subtype("Dragon") && c.has_subtype("Spirit"));
    let s = murder(&s);
    assert!(s.stack.is_empty(), "he was a Spirit");
    assert!(s.find_in_graveyard(P0, &FANG_ROKUS_COMPANION).is_some());
}

/// Fang dying under another player's control comes back under that
/// player's.
#[test]
fn fang_returns_under_his_last_controllers_control() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FANG_ROKUS_COMPANION])
        .hand(P0, &[HARMLESS_OFFERING, MURDER])
        .build();
    let fang = bf(&s, P0, &FANG_ROKUS_COMPANION);
    let s = give_away(&s, P0, fang);
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![Target::Object(fang)]));
    assert!(s.find_on_battlefield(P1, &FANG_ROKUS_COMPANION).is_some());
}

/// Founding of Omashu: two Allies, then a rummage that may be declined,
/// then +1/+0 for the team.
#[test]
fn founding_of_omashu_tells_its_chapters() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FOUNDING_OF_OMASHU])
        .build();
    let s = resolve_stack(&play(&s, P0, &FOUNDING_OF_OMASHU, vec![]));
    assert_eq!(named(&s, P0, "Ally"), 2);

    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[FOUNDING_OF_OMASHU, GRIZZLY_BEARS])
        .hand(P0, &[MOUNTAIN])
        .library(P0, &[SWAMP, FOREST, ISLAND, ISLAND])
        .unknown_library(P1, 9)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let no = choose(&s, P0, vec![]);
    assert!(no.find_in_hand(P0, &FOREST).is_none());
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (3, 2));
    assert!(s.find_in_graveyard(P0, &FOUNDING_OF_OMASHU).is_some());
}

/// Frantic Confrontation: +X/+0, first strike and trample, on a creature
/// its caster controls.
#[test]
fn frantic_confrontation_pumps_by_x() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[FRANTIC_CONFRONTATION])
        .build();
    let theirs = vec![Target::Object(bf(&s, P1, &HILL_GIANT))];
    assert!(try_cast(&s, P0, &FRANTIC_CONFRONTATION, theirs, Payment::from_pool()).is_err());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &FRANTIC_CONFRONTATION,
        vec![Target::Object(bears)],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (5, 2));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

/// Freedom Fighter Recruit's power counts its controller's creatures, in
/// every zone.
#[test]
fn freedom_fighter_recruit_counts_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[FREEDOM_FIGHTER_RECRUIT, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[FREEDOM_FIGHTER_RECRUIT])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &FREEDOM_FIGHTER_RECRUIT)), (2, 2));
    let card = s.find_in_hand(P0, &FREEDOM_FIGHTER_RECRUIT).unwrap();
    assert_eq!(s.characteristics(card).unwrap().power, Some(2));
}

/// Iroh, Dragon of the West: at combat, creatures with any counter gain
/// firebending 2; mentor puts a counter on a weaker attacker.
#[test]
fn iroh_dragon_of_the_west_teaches_firebending() {
    let s = Scenario::new()
        .battlefield(P0, &[IROH_DRAGON_OF_THE_WEST, GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("lore".into()), 1)
        .build();
    let s = resolve_top(&to_combat_trigger(&s));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let iroh = bf(&s, P0, &IROH_DRAGON_OF_THE_WEST);
    let bends = |s: &GameState, id| {
        s.abilities_of(id)
            .iter()
            .any(|a| *a == Ability::firebending(2))
    };
    assert!(bends(&s, bears));
    assert!(!bends(&s, giant) && !bends(&s, iroh), "no counter");
    let s = attack(&to_declare_attackers(&s), P0, &[iroh, bears, giant], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, giant), (4, 4));
    assert_eq!(red(&s, P0), 2);
}

/// Longshot: noncreature spells cost {1} less and deal 2 damage to the
/// opponent as they're cast; creature spells do neither.
#[test]
fn longshot_shoots_with_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[LONGSHOT_REBEL_BOWMAN])
        .hand(P0, &[DIVINATION, HILL_GIANT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &DIVINATION, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    let mut s = resolve_top(&s);
    s.player_mut(P0).mana_pool.add(ManaType::Red, 3);
    assert!(try_cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_err());
    s.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    let s = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Lost in Memories: the enchanted creature gets +1/+1, and its combat
/// damage gives an instant or sorcery card flashback for its mana cost.
#[test]
fn lost_in_memories_remembers_a_spell() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LOST_IN_MEMORIES])
        .graveyard(P0, &[LIGHTNING_BOLT, HILL_GIANT])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .build();
    let theirs = vec![Target::Object(bf(&s, P1, &HILL_GIANT))];
    assert!(try_cast(&s, P0, &LOST_IN_MEMORIES, theirs, Payment::from_pool()).is_err());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &LOST_IN_MEMORIES, vec![Target::Object(bears)]);
    assert_eq!(pt(&s, bears), (3, 3));
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && (s.pending.is_some() || !s.stack.is_empty())
    });
    let card = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let mut s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(card)]));
    assert!(s.pending.is_none());
    let flashback = |s: &GameState| {
        cast_from(
            s,
            P0,
            card,
            vec![Target::Player(P1)],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::from_pool()
            },
        )
    };
    assert!(flashback(&s).is_err(), "it costs {{R}}");
    s.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    let s = resolve_top(&flashback(&s).unwrap());
    assert_eq!(s.player(P1).life, 14);
    exiled(&s, &LIGHTNING_BOLT);
}

/// Moku: a noncreature spell and {1} give +2/+1 and the team haste;
/// declining or a creature spell doesn't.
#[test]
fn moku_drums_up_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[MOKU_MEANDERING_DRUMMER, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let moku = bf(&s, P0, &MOKU_MEANDERING_DRUMMER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    assert_eq!(lions.stack.len(), 1, "a creature spell");
    let s = bolt(&s, P0, Target::Player(P1));
    let no = pay(&s, P0, None);
    assert_eq!(pt(&no, moku), (2, 2));
    assert!(!no.has_keyword(bears, Keyword::Haste));
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(pt(&s, moku), (4, 3));
    assert!(s.has_keyword(moku, Keyword::Haste));
    assert!(s.has_keyword(bears, Keyword::Haste));
}

/// Overwhelming Victory: X is the excess damage, damage already marked
/// included; with none, only trample.
#[test]
fn overwhelming_victory_shares_the_excess() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .hand(P0, &[OVERWHELMING_VICTORY, SHOCK])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let won = play(&s, P0, &OVERWHELMING_VICTORY, vec![giant]);
    assert_eq!(pt(&won, bears), (4, 2));
    assert!(won.has_keyword(bears, Keyword::Trample));
    assert!(won.find_on_battlefield(P1, &HILL_GIANT).is_none());

    let marked = play(&s, P0, &SHOCK, vec![giant]);
    let marked = play(&marked, P0, &OVERWHELMING_VICTORY, vec![giant]);
    assert_eq!(pt(&marked, bears), (6, 2), "2 already marked");

    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(
            P1,
            CardDefinition::creature(OracleId::new("test-wall"), "Wall", "{1}", &["Wall"], 0, 9),
        )
        .hand(P0, &[OVERWHELMING_VICTORY])
        .build();
    let wall = Target::Object(s.permanents_controlled_by(P1)[0]);
    let s = play(&s, P0, &OVERWHELMING_VICTORY, vec![wall]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (2, 2));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

/// Reckless Blaze: 5 damage to each creature; {R} for each creature its
/// caster controls that dies, then or later this turn; not for the
/// opponent's, nor for one that wasn't dealt the damage.
#[test]
fn reckless_blaze_pays_for_its_casters_dead() {
    let big = CardDefinition::creature(
        OracleId::new("test-big"),
        "Big",
        "{5}",
        &["Elemental"],
        6,
        6,
    );
    let token = CardDefinition::creature_token("Ally", &[Color::White], &["Ally"], 1, 1);
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P0, token)
        .permanent(P0, big)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[RECKLESS_BLAZE, SHOCK, SAVANNAH_LIONS, SHOCK])
        .mana(P0, ManaType::Red, 7)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = play(&s, P0, &RECKLESS_BLAZE, vec![]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.stack.len(), 2, "a creature and a token of P0's died");
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).mana_pool.total(), 5);

    // Later this turn, the one it damaged but didn't kill.
    let big = s.find_on_battlefield_named(P0, "Big").unwrap();
    let s = play(&s, P0, &SHOCK, vec![Target::Object(big)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_stack(&s);

    // A creature that arrived later wasn't dealt that damage.
    let s = play(&s, P0, &SAVANNAH_LIONS, vec![]);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = play(&s, P0, &SHOCK, vec![Target::Object(lions)]);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    assert!(s.stack.is_empty());
}

/// Smellerbee: other creatures have haste; discarding the hand as she
/// attacks draws a card for each attacking creature.
#[test]
fn smellerbee_rummages_for_the_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[SMELLERBEE_REBEL_FIGHTER, GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[MOUNTAIN, SHOCK, SHOCK])
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let bee = bf(&s, P0, &SMELLERBEE_REBEL_FIGHTER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert!(!s.has_keyword(bee, Keyword::Haste));
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[bee, bears], P1));
    let no = option(&s, P0, 0);
    assert_eq!(no.player(P0).hand.len(), 3);
    assert!(no.find_in_hand(P0, &FOREST).is_none());
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// Storm of Memories exiles an instant or sorcery card of mana value 3 or
/// less and may cast it free; it's exiled after. Declined, it stays exiled.
#[test]
fn storm_of_memories_recasts_a_cheap_spell() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[STORM_OF_MEMORIES])
        .graveyard(P0, &[LIGHTNING_BOLT, OVERWHELMING_VICTORY, GRIZZLY_BEARS])
        .build();
    // The storm trigger, then the spell.
    let s = play(&s, P0, &STORM_OF_MEMORIES, vec![]);
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &OVERWHELMING_VICTORY).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let card = exiled(&s, &LIGHTNING_BOLT);
    let no = option(&s, P0, 0);
    assert!(no.stack.is_empty());
    exiled(&no, &LIGHTNING_BOLT);
    let s = cast_from(&s, P0, card, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 17);
    exiled(&s, &LIGHTNING_BOLT);
    assert!(s.find_in_graveyard(P0, &STORM_OF_MEMORIES).is_some());

    // Nothing to exile: nothing happens.
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[STORM_OF_MEMORIES])
        .graveyard(P0, &[OVERWHELMING_VICTORY])
        .build();
    let s = resolve_stack(&play(&s, P0, &STORM_OF_MEMORIES, vec![]));
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Storm of Memories' storm copies each exile and cast a card of their own,
/// each cast spell resolving before the next copy.
#[test]
fn storm_of_memories_storms() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[LIGHTNING_BOLT, STORM_OF_MEMORIES])
        .graveyard(P0, &[SHOCK])
        .build();
    let s = bolt(&s, P0, Target::Player(P1));
    assert_eq!(s.player(P1).life, 17);
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &STORM_OF_MEMORIES,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 2, "the spell and one copy");
    for left in [1, 0] {
        s = resolve_top(&s);
        let card = exiled_owned_by(&s, P0)
            .into_iter()
            .find(|id| cast_from(&s, P0, *id, vec![Target::Player(P1)], free()).is_ok())
            .unwrap();
        s = cast_from(&s, P0, card, vec![Target::Player(P1)], free()).unwrap();
        assert_eq!(s.stack.len(), left + 1);
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P1).life, 12, "a Bolt and a Shock again");
}

/// Fire Nation Archers: {5}: 2 damage to the opponent and a 2/2 Soldier.
#[test]
fn fire_nation_archers_shoot_and_recruit() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FIRE_NATION_ARCHERS])
        .build();
    let s = resolve_top(&use_ability(&s, P0, &FIRE_NATION_ARCHERS, "{5}", vec![]).unwrap());
    assert_eq!(s.player(P1).life, 18);
    let soldier = s.find_on_battlefield_named(P0, "Soldier Token").unwrap();
    assert_eq!(pt(&s, soldier), (2, 2));
    assert!(s.abilities_of(soldier).is_empty());
    assert_eq!(s.characteristics(soldier).unwrap().colors, vec![Color::Red]);
}

/// Fire Nation's Conquest: +1/+0 for its controller's creatures only.
#[test]
fn fire_nations_conquest_pumps_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRE_NATIONS_CONQUEST, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (3, 2));
    assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
}

/// Iroh, Firebending Instructor: attacking creatures, himself included, get
/// +1/+1.
#[test]
fn iroh_firebending_instructor_leads_the_attack() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[IROH_FIREBENDING_INSTRUCTOR, GRIZZLY_BEARS, HILL_GIANT],
        )
        .build();
    let iroh = bf(&s, P0, &IROH_FIREBENDING_INSTRUCTOR);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[iroh, bears], P1));
    assert_eq!(pt(&s, iroh), (3, 3));
    assert_eq!(pt(&s, bears), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &HILL_GIANT)), (3, 3));
}

/// Loyal Fire Sage: firebending 1, and {5} for an Ally.
#[test]
fn loyal_fire_sage_firebends_and_calls_allies() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LOYAL_FIRE_SAGE])
        .build();
    let s = resolve_top(&use_ability(&s, P0, &LOYAL_FIRE_SAGE, "{5}", vec![]).unwrap());
    assert_eq!(named(&s, P0, "Ally"), 1);
    let sage = bf(&s, P0, &LOYAL_FIRE_SAGE);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[sage], P1));
    assert_eq!(red(&s, P0), 1);
}

/// Roku's Mastery: X damage, and scry 2 only if X is 4 or more.
#[test]
fn rokus_mastery_scries_at_four() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ROKUS_MASTERY])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .build();
    let master = |x| {
        resolve_top(&cast_x(
            &s,
            P0,
            &ROKUS_MASTERY,
            vec![Target::Object(bf(&s, P1, &HILL_GIANT))],
            x,
            Payment::from_pool(),
        ))
    };
    let three = master(3);
    assert!(three.pending.is_none());
    assert!(three.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let four = master(4);
    assert!(matches!(
        four.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let forest = four.player(P0).library[0];
    let four = choose(&four, P0, vec![forest]);
    assert_eq!(*four.player(P0).library.last().unwrap(), forest);
}

/// Explosive Shot and Zuko's Offense deal 4 to a creature and 2 to any
/// target.
#[test]
fn explosive_shot_and_zukos_offense_burn() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[EXPLOSIVE_SHOT, ZUKOS_OFFENSE])
        .build();
    let face = vec![Target::Player(P1)];
    assert!(try_cast(&s, P0, &EXPLOSIVE_SHOT, face.clone(), Payment::from_pool()).is_err());
    let s = play(&s, P0, &ZUKOS_OFFENSE, face);
    assert_eq!(s.player(P1).life, 18);
    let angel = Target::Object(bf(&s, P1, &SERRA_ANGEL));
    let s = play(&s, P0, &EXPLOSIVE_SHOT, vec![angel]);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Zuko, Avatar Hunter: a red spell makes a Soldier; another doesn't.
#[test]
fn zuko_avatar_hunter_recruits_with_red_spells() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ZUKO_AVATAR_HUNTER])
        .hand(P0, &[SHOCK, SAVANNAH_LIONS])
        .build();
    let lions = cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    assert_eq!(lions.stack.len(), 1);
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(named(&s, P0, "Soldier"), 1);
}

/// `s` with P0 having `n` experience counters.
fn experienced(s: &GameState, n: u32) -> GameState {
    let mut s = s.clone();
    let counters = &mut s.player_mut(P0).counters;
    counters.insert(CounterKind::experience(), n);
    s
}

fn experience(s: &GameState) -> u32 {
    s.player(P0).counter(&CounterKind::experience())
}

/// Zuko, Firebending Master: spells you cast in combat, yours or theirs, are
/// experience, and firebending X adds that much {R}.
#[test]
fn zuko_firebending_master_learns_in_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[ZUKO_FIREBENDING_MASTER, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .build();
    let (zuko, land) = (bf(&s, P0, &ZUKO_FIREBENDING_MASTER), bf(&s, P0, &MOUNTAIN));
    let shock = |s: &GameState| {
        let at = vec![Target::Player(P1)];
        cast(s, P0, &SHOCK, at, Payment::tap(&[land]))
    };
    assert_eq!(shock(&s).stack.len(), 1, "a main phase");
    let s = attack(&to_declare_attackers(&experienced(&s, 2)), P0, &[zuko], P1);
    let s = resolve_top(&s);
    assert_eq!(red(&s, P0), 2);
    assert_eq!(experience(&resolve_top(&shock(&s))), 3);
}
