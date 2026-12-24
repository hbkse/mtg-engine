//! Behaviour tests for the colorless Doctor Who (WHO) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Adds this mana to the player's pool.
fn give(s: &GameState, player: PlayerId, mana: ManaType, n: u32) -> GameState {
    Scenario::new().mana(player, mana, n).add_to(s)
}

fn time(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::time())
}

fn life(s: &GameState) -> (i32, i32) {
    (s.player(P0).life, s.player(P1).life)
}

fn at(object: ObjectId) -> Vec<Target> {
    vec![Target::Object(object)]
}

/// Turn 2 with libraries, so that turns can pass.
fn long_game() -> Scenario {
    Scenario::new()
        .turn(2)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
}

/// The main phase of `player`'s next turn.
fn next_main(s: &GameState, player: PlayerId) -> GameState {
    let turn = s.turn.number;
    advance_until(s, |s| {
        s.turn.number > turn
            && s.turn.active_player == player
            && s.turn.step == Step::PrecombatMain
            && s.priority == Some(player)
    })
}

/// Crews `vehicle` by tapping `members`, and resolves the crew ability.
fn crew(
    s: &GameState,
    vehicle: ObjectId,
    members: &[ObjectId],
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, vehicle, "Crew");
    activate(s, P0, vehicle, i, vec![], tapping(members)).map(|s| resolve_top(&s))
}

fn choose_trigger_targets(s: &GameState, targets: Vec<Target>) -> Result<GameState, InvalidAction> {
    let player = P0;
    apply(
        s,
        GameAction::ChooseTargets { player, targets },
        &ApplyFlags::NONE,
    )
}

// ----- Clara Oswald ----------------------------------------------------------

#[test]
fn clara_oswald_doubles_a_doctors_triggers() {
    let milled = |clara_controller: PlayerId| {
        let s = long_game()
            .battlefield(clara_controller, &[CLARA_OSWALD])
            .hand(P0, &[THE_EIGHTH_DOCTOR])
            .mana(P0, ManaType::Green, 3)
            .mana(P0, ManaType::Blue, 3)
            .mana(P0, ManaType::White, 3)
            .build();
        let s = cast(&s, P0, &THE_EIGHTH_DOCTOR, vec![], Payment::from_pool());
        resolve_stack(&s).player(P0).graveyard.len()
    };
    assert_eq!(milled(P0), 6);
    assert_eq!(milled(P1), 3, "a Doctor Clara's controller doesn't control");
}

#[test]
fn clara_oswald_is_colorless_and_ignores_other_triggers() {
    let s = Scenario::new()
        .battlefield(P0, &[CLARA_OSWALD])
        .hand(P0, &[CONFESSION_DIAL])
        .library(P0, &[FOREST; 5])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let clara = s.characteristics(bf(&s, P0, &CLARA_OSWALD)).unwrap();
    assert!(clara.colors.is_empty());
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONFESSION_DIAL,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
}

// ----- Ace's Baseball Bat ----------------------------------------------------

#[test]
fn aces_baseball_bat_equips_legends_for_less() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[ACES_BASEBALL_BAT, ISAMARU_HOUND_OF_KONDA, GRIZZLY_BEARS],
        )
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bat = bf(&s, P0, &ACES_BASEBALL_BAT);
    let (isamaru, bears) = (
        bf(&s, P0, &ISAMARU_HOUND_OF_KONDA),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    let abilities = s.abilities_of(bat);
    let cheap = abilities
        .iter()
        .position(|a| matches!(a, Ability::EquipQuality { .. }))
        .unwrap();
    let full = ability_index(&s, bat, "Equip");
    let equip = |i, to| activate(&s, P0, bat, i, at(to), Payment::from_pool());
    assert!(equip(cheap, bears).is_err());
    assert!(equip(full, bears).is_err(), "{{3}}");
    let s = resolve_top(&equip(cheap, isamaru).unwrap());
    assert_eq!(pt(&s, isamaru), (5, 2));
    assert!(
        !s.has_keyword(isamaru, Keyword::FirstStrike),
        "not attacking"
    );
}

#[test]
fn aces_baseball_bat_makes_a_dalek_block() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &ACES_BASEBALL_BAT, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[DALEK_DRONE, HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let (dalek, giant) = (bf(&s, P1, &DALEK_DRONE), bf(&s, P1, &HILL_GIANT));
    let s = attack(&s, P0, &[bears], P1);
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(dalek, bears)]).is_ok());
    assert!(try_declare_blocks(&s, P1, &[(dalek, bears), (giant, bears)]).is_ok());
}

/// Ruling: with no Dalek that can block, nothing has to.
#[test]
fn aces_baseball_bat_without_a_dalek() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &ACES_BASEBALL_BAT, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[HILL_GIANT])
        .battlefield_tapped(P1, &[DALEK_DRONE])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    assert!(try_declare_blocks(&s, P1, &[]).is_ok());
}

// ----- Bessie, the Doctor's Roadster -----------------------------------------

#[test]
fn bessie_makes_another_legend_unblockable() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                BESSIE_THE_DOCTORS_ROADSTER,
                ISAMARU_HOUND_OF_KONDA,
                YASMIN_KHAN,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bessie = bf(&s, P0, &BESSIE_THE_DOCTORS_ROADSTER);
    let (isamaru, bears) = (
        bf(&s, P0, &ISAMARU_HOUND_OF_KONDA),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    let s = to_declare_attackers(&crew(&s, bessie, &[bears]).unwrap());
    assert!(s.has_keyword(bessie, Keyword::Haste));
    let s = attack(&s, P0, &[bessie, isamaru], P1);
    assert!(choose_trigger_targets(&s, at(bessie)).is_err());
    assert!(choose_trigger_targets(&s, at(bears)).is_err());
    let s = choose_trigger_targets(&s, at(isamaru)).unwrap();
    let s = to_declare_blockers(&s);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(try_declare_blocks(&s, P1, &[(giant, isamaru)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, bessie)]).is_ok());
}

// ----- Clockwork Droid -------------------------------------------------------

#[test]
fn clockwork_droid_exerted_is_unblockable_and_scries() {
    let s = long_game()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CLOCKWORK_DROID])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let droid = bf(&s, P0, &CLOCKWORK_DROID);
    let giant = bf(&s, P1, &HILL_GIANT);
    let plain = attack(&s, P0, &[droid], P1);
    assert!(plain.stack.is_empty());
    let plain = to_declare_blockers(&plain);
    assert!(try_declare_blocks(&plain, P1, &[(giant, droid)]).is_ok());
    let s = resolve_top(&attack_exerting(&s, P0, &[droid], &[droid], P1));
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { .. })),
        "scry 1"
    );
    let s = keep_all(&s);
    let hit = advance_until(&s, |s| {
        if matches!(s.pending, Some(Decision::DeclareBlockers { .. })) {
            assert!(try_declare_blocks(s, P1, &[(giant, droid)]).is_err());
        }
        s.turn.step == Step::EndOfCombat
    });
    assert_eq!(life(&hit), (20, 17));
    // It doesn't untap in your next untap step.
    let s = next_main(&hit, P0);
    assert!(s.object(droid).unwrap().tapped);
    let s = next_main(&s, P0);
    assert!(!s.object(droid).unwrap().tapped);
}

// ----- Confession Dial -------------------------------------------------------

#[test]
fn confession_dial_surveils_three() {
    let s = Scenario::new()
        .hand(P0, &[CONFESSION_DIAL])
        .library(P0, &[FOREST, SHOCK, GRIZZLY_BEARS, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONFESSION_DIAL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let top: Vec<_> = s.player(P0).library.iter().take(3).copied().collect();
    let s = choose(&s, P0, top);
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

#[test]
fn confession_dial_gives_a_legend_escape_this_turn() {
    let s = long_game()
        .battlefield(P0, &[CONFESSION_DIAL])
        .graveyard(P0, &[ISAMARU_HOUND_OF_KONDA, GRIZZLY_BEARS, FOREST, SHOCK])
        .build();
    let dial = bf(&s, P0, &CONFESSION_DIAL);
    let i = ability_index(&s, dial, "gains escape");
    let card = |id: &OracleId| s.find_in_graveyard(P0, id).unwrap();
    let isamaru = card(&ISAMARU_HOUND_OF_KONDA);
    let others = [card(&GRIZZLY_BEARS), card(&FOREST), card(&SHOCK)];
    let use_on = |id| activate(&s, P0, dial, i, at(id), Payment::default());
    assert!(use_on(others[0]).is_err(), "not legendary");
    let escape = |s: &GameState, exiled: &[ObjectId]| {
        let s = give(s, P0, ManaType::White, 1);
        let payment = Payment {
            alternative: Some(AlternativeCost::Escape),
            additional: exiled.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
            ..Payment::from_pool()
        };
        cast_from(&s, P0, isamaru, vec![], payment)
    };
    assert!(escape(&s, &others).is_err());
    let s = resolve_top(&use_on(isamaru).unwrap());
    assert!(escape(&s, &others[..2]).is_err());
    let escaped = resolve_top(&escape(&s, &others).unwrap());
    assert!(
        escaped
            .find_on_battlefield(P0, &ISAMARU_HOUND_OF_KONDA)
            .is_some()
    );
    assert_eq!(escaped.exile.len(), 3);
    // Until end of turn.
    assert!(escape(&next_main(&s, P0), &others).is_err());
}

// ----- Cyberman Patrol -------------------------------------------------------

#[test]
fn cyberman_patrol_gives_your_artifact_creatures_afflict() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CYBERMAN_PATROL, MEMNITE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, CRAW_WURM, GRIZZLY_BEARS])
        .build();
    let mine = [CYBERMAN_PATROL, MEMNITE, GRIZZLY_BEARS].map(|c| bf(&s, P0, &c));
    let theirs = [HILL_GIANT, CRAW_WURM, GRIZZLY_BEARS].map(|c| bf(&s, P1, &c));
    let s = to_declare_blockers(&attack(&s, P0, &mine, P1));
    let pairs: Vec<_> = theirs.into_iter().zip(mine).collect();
    let s = try_declare_blocks(&s, P1, &pairs).unwrap();
    // The Patrol and the Memnite, not the Bears.
    assert_eq!(s.stack.len(), 2);
    assert_eq!(life(&resolve_stack(&s)), (20, 14));
}

// ----- Cybermat --------------------------------------------------------------

#[test]
fn cybermat_grows_with_attacking_artifact_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CYBERMAT, MEMNITE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, ELVISH_MYSTIC])
        .build();
    let mat = bf(&s, P0, &CYBERMAT);
    let all = [mat, bf(&s, P0, &MEMNITE), bf(&s, P0, &GRIZZLY_BEARS)];
    let s = to_declare_blockers(&attack(&s, P0, &all, P1));
    // Skulk: not by a creature with greater power.
    let (giant, elf) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &ELVISH_MYSTIC));
    assert!(try_declare_blocks(&s, P1, &[(giant, mat)]).is_err());
    let blocked = try_declare_blocks(&s, P1, &[(elf, mat)]).unwrap();
    assert!(blocked.stack.is_empty());
    let s = try_declare_blocks(&s, P1, &[]).unwrap();
    assert_eq!(s.stack.len(), 1);
    assert_eq!(pt(&resolve_top(&s), mat), (4, 1));
}

// ----- Laser Screwdriver, Sonic Screwdriver ----------------------------------

fn screwdriver(card: &OracleId) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[card.clone(), GRIZZLY_BEARS])
        .battlefield_tapped(P0, &[SOL_RING])
        .battlefield(P1, &[MIND_STONE, HILL_GIANT])
        .library(P0, &[SHOCK, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let id = bf(&s, P0, card);
    (s, id)
}

#[test]
fn laser_screwdriver_has_four_uses() {
    let (s, laser) = screwdriver(&LASER_SCREWDRIVER);
    let run = |text: &str, targets| {
        let i = ability_index(&s, laser, text);
        activate(&s, P0, laser, i, targets, Payment::from_pool())
    };
    let red = activate_for_mana(&s, P0, laser, 0, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(red.player(P0).mana_pool.get(ManaType::Red), 1);
    let (stone, giant) = (bf(&s, P1, &MIND_STONE), bf(&s, P1, &HILL_GIANT));
    assert!(run("Tap target", at(giant)).is_err());
    let tapped = resolve_top(&run("Tap target", at(stone)).unwrap());
    assert!(tapped.object(stone).unwrap().tapped);
    let looked = resolve_top(&run("Surveil", vec![]).unwrap());
    let top = looked.player(P0).library[0];
    let looked = choose(&looked, P0, vec![top]);
    assert!(looked.find_in_graveyard(P0, &SHOCK).is_some());
    let goaded = resolve_top(&run("Goad", at(giant)).unwrap());
    assert_eq!(goaded.goaders(giant), [P0]);
}

#[test]
fn sonic_screwdriver_has_four_uses() {
    let (s, sonic) = screwdriver(&SONIC_SCREWDRIVER);
    let run = |text: &str, targets| {
        let i = ability_index(&s, sonic, text);
        activate(&s, P0, sonic, i, targets, Payment::from_pool())
    };
    let blue = activate_for_mana(&s, P0, sonic, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(blue.player(P0).mana_pool.get(ManaType::Blue), 1);
    let ring = bf(&s, P0, &SOL_RING);
    assert!(run("Untap another", at(sonic)).is_err());
    let untapped = resolve_top(&run("Untap another", at(ring)).unwrap());
    assert!(!untapped.object(ring).unwrap().tapped);
    let looked = resolve_top(&run("Scry", vec![]).unwrap());
    let top = looked.player(P0).library[0];
    let looked = choose(&looked, P0, vec![top]);
    assert_eq!(looked.player(P0).library.last(), Some(&top));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&run("can't be blocked", at(bears)).unwrap());
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = advance_until(&s, |s| {
        if matches!(s.pending, Some(Decision::DeclareBlockers { .. })) {
            assert!(try_declare_blocks(s, P1, &[(giant, bears)]).is_err());
        }
        s.turn.step == Step::EndOfCombat
    });
    assert_eq!(life(&s), (20, 18));
}

// ----- Midnight Crusader Shuttle ---------------------------------------------

/// The Shuttle, crewed, attacks P1, who has these creatures and now faces
/// the choice.
fn shuttle_attacks(theirs: &[OracleId]) -> GameState {
    let s = long_game()
        .battlefield(P0, &[MIDNIGHT_CRUSADER_SHUTTLE, GRIZZLY_BEARS])
        .battlefield(P1, theirs)
        .build();
    let shuttle = bf(&s, P0, &MIDNIGHT_CRUSADER_SHUTTLE);
    let s = crew(&s, shuttle, &[bf(&s, P0, &GRIZZLY_BEARS)]).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[shuttle], P1);
    let s = resolve_top(&s);
    assert_eq!(s.pending.as_ref().map(|d| d.player()), Some(P1));
    s
}

#[test]
fn midnight_crusader_shuttle_defending_player_sacrifices() {
    let s = option(&shuttle_attacks(&[HILL_GIANT, CRAW_WURM]), P1, 0);
    assert_eq!(s.pending.as_ref().map(|d| d.player()), Some(P1));
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = choose(&s, P1, vec![giant]);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &CRAW_WURM).is_some());
}

#[test]
fn midnight_crusader_shuttle_takes_a_creature_that_attacks() {
    let s = option(&shuttle_attacks(&[HILL_GIANT, CRAW_WURM]), P1, 1);
    // You choose, not that player.
    assert_eq!(s.pending.as_ref().map(|d| d.player()), Some(P0));
    let wurm = bf(&s, P1, &CRAW_WURM);
    let s = choose(&s, P0, vec![wurm]);
    let taken = s.object(wurm).unwrap();
    assert_eq!(taken.controller, P0);
    assert!(taken.tapped && taken.is_attacking());
    // 3 from the Shuttle and 6 from the Wurm.
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(life(&s), (20, 11));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.object(wurm).unwrap().controller, P1);
}

/// Rule 701.55b: an option may be chosen though it does nothing.
#[test]
fn midnight_crusader_shuttle_against_no_creatures() {
    for choice in [0, 1] {
        let s = option(&shuttle_attacks(&[]), P1, choice);
        assert!(s.pending.is_none());
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        assert_eq!(life(&s), (20, 17));
    }
}

// ----- The Moment ------------------------------------------------------------

fn phased_out(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().phased_out.is_some()
}

#[test]
fn the_moment_gets_a_time_counter_each_upkeep() {
    let s = at_upkeep_of(Scenario::new().battlefield(P0, &[THE_MOMENT]), P0);
    let s = resolve_top(&s);
    assert_eq!(time(&s, bf(&s, P0, &THE_MOMENT)), 1);
}

#[test]
fn the_moment_keeps_a_creature_phased_out_then_destroys() {
    let s = long_game()
        .battlefield(P0, &[THE_MOMENT, FOREST])
        .battlefield_tapped(P0, &[ELVISH_MYSTIC])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &THE_MOMENT, CounterKind::time(), 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let moment = bf(&s, P0, &THE_MOMENT);
    let elf = bf(&s, P0, &ELVISH_MYSTIC);
    let hold = ability_index(&s, moment, "phases out");
    let destroy = ability_index(&s, moment, "Destroy each");
    let theirs = at(bf(&s, P1, &GRIZZLY_BEARS));
    assert!(activate(&s, P0, moment, hold, theirs, Payment::from_pool()).is_err());
    let s = activate(&s, P0, moment, hold, at(elf), Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(phased_out(&s, elf));
    // Not in your untap step. Its upkeep trigger makes two counters.
    let s = give(&next_main(&s, P0), P0, ManaType::Colorless, 3);
    assert!(phased_out(&s, elf));
    assert_eq!(time(&s, moment), 2);
    let s = activate(&s, P0, moment, destroy, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    // The Moment (mana value 2) and the Bears, not the Giant or the land.
    assert!(s.find_in_graveyard(P0, &THE_MOMENT).is_some());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    // Phased in once The Moment had gone, untapped, and so not destroyed.
    assert!(!phased_out(&s, elf));
    assert!(!s.object(elf).unwrap().tapped);
}

#[test]
fn the_moment_with_no_counters_is_sacrificed_at_sorcery_speed() {
    let s = long_game()
        .battlefield(P0, &[THE_MOMENT, ORNITHOPTER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let moment = bf(&s, P0, &THE_MOMENT);
    let i = ability_index(&s, moment, "Destroy each");
    let done = activate(&s, P0, moment, i, vec![], Payment::from_pool()).unwrap();
    let done = resolve_top(&done);
    assert!(done.find_in_graveyard(P0, &THE_MOMENT).is_some());
    assert!(done.find_in_graveyard(P0, &ORNITHOPTER).is_some());
    assert!(done.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let later = advance_until(&s, |s| s.turn.step == Step::End);
    let later = give(&later, P0, ManaType::Colorless, 3);
    assert!(activate(&later, P0, moment, i, vec![], Payment::from_pool()).is_err());
}

/// Ruling: gone before the ability resolves, the creature is untapped but
/// doesn't phase out.
#[test]
fn the_moment_gone_in_response() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_MOMENT])
        .battlefield_tapped(P0, &[ELVISH_MYSTIC])
        .hand(P0, &[DISENCHANT])
        .mana(P0, ManaType::White, 4)
        .build();
    let moment = bf(&s, P0, &THE_MOMENT);
    let elf = bf(&s, P0, &ELVISH_MYSTIC);
    let i = ability_index(&s, moment, "phases out");
    let s = activate(&s, P0, moment, i, at(elf), Payment::from_pool()).unwrap();
    let s = cast(&s, P0, &DISENCHANT, at(moment), Payment::from_pool());
    let s = resolve_stack(&s);
    assert!(!s.object(elf).unwrap().tapped);
    assert!(!phased_out(&s, elf));
}

// ----- River Song's Diary ----------------------------------------------------

/// P0's upkeep on turn 5 or so, the Diary having seen `n` Shocks cast from
/// P0's hand.
fn diary_after(n: usize) -> GameState {
    let mut s = long_game()
        .battlefield(P0, &[RIVER_SONGS_DIARY])
        .hand(P0, &vec![SHOCK; n])
        .mana(P0, ManaType::Red, n as u32)
        .build();
    for _ in 0..n {
        let p1 = vec![Target::Player(P1)];
        s = cast(&s, P0, &SHOCK, p1, Payment::from_pool());
        assert_eq!(s.stack.len(), 2);
        s = resolve_stack(&s);
    }
    assert_eq!(s.exile.len(), n);
    s
}

fn upkeep(s: &GameState) -> GameState {
    let turn = s.turn.number;
    advance_until(s, |s| {
        s.turn.number > turn && s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    })
}

#[test]
fn river_songs_diary_casts_one_of_four() {
    assert!(upkeep(&diary_after(3)).stack.is_empty());
    let s = upkeep(&diary_after(4));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::CastIfAble { card, .. },
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(player, P0);
    let declined = option(&s, P0, 0);
    assert_eq!(declined.exile.len(), 4);
    let s = cast_from(&s, P0, card, vec![Target::Player(P1)], free()).unwrap();
    // Not cast from a hand: it goes to the graveyard.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_stack(&s);
    assert_eq!(life(&s), (20, 10));
    assert_eq!(s.exile.len(), 3);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert!(upkeep(&s).stack.is_empty(), "three left");
}

/// Any player's spell, but only as it resolves: a countered one goes to the
/// graveyard.
#[test]
fn river_songs_diary_exiles_an_opponents_spell_not_a_countered_one() {
    let s = Scenario::new()
        .battlefield(P0, &[RIVER_SONGS_DIARY])
        .hand(P0, &[SHOCK])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let p1 = vec![Target::Player(P1)];
    let s = resolve_top(&cast(&s, P0, &SHOCK, p1, Payment::from_pool()));
    let shock = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &COUNTERSPELL, at(shock), Payment::from_pool());
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    let counterspell = exiled(&s, &COUNTERSPELL);
    assert_eq!(s.exile.len(), 1);
    let diary = bf(&s, P0, &RIVER_SONGS_DIARY);
    assert_eq!(s.object(diary).unwrap().exiled_with, [counterspell]);
}

// ----- Rotating Fireplace ----------------------------------------------------

#[test]
fn rotating_fireplace_taps_for_its_time_counters() {
    let s = long_game()
        .hand(P0, &[ROTATING_FIREPLACE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROTATING_FIREPLACE,
        vec![],
        Payment::from_pool(),
    ));
    let fire = bf(&s, P0, &ROTATING_FIREPLACE);
    assert!(s.object(fire).unwrap().tapped);
    assert_eq!(time(&s, fire), 1);
    let s = give(&next_main(&s, P0), P0, ManaType::Colorless, 4);
    let i = ability_index(&s, fire, "Time travel");
    let s = resolve_top(&activate(&s, P0, fire, i, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![fire]);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert_eq!(time(&s, fire), 2);
    let s = next_main(&s, P0);
    let mana = s
        .abilities_of(fire)
        .iter()
        .position(|a| a.is_mana_ability())
        .unwrap();
    let s2 = activate(&s, P0, fire, mana, vec![], Payment::default()).unwrap();
    assert_eq!(s2.player(P0).mana_pool.get(ManaType::Colorless), 2);
    // Only as a sorcery.
    let end = give(
        &advance_until(&s, |s| s.turn.step == Step::End),
        P0,
        ManaType::Colorless,
        4,
    );
    assert!(activate(&end, P0, fire, i, vec![], Payment::from_pool()).is_err());
}

// ----- TARDIS ----------------------------------------------------------------

#[test]
fn tardis_gives_the_next_spell_cascade_with_a_time_lord() {
    let attacked = |others: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[TARDIS])
            .battlefield(P0, others)
            .hand(P0, &[HILL_GIANT, SHOCK])
            .library(P0, &[LIGHTNING_BOLT, FOREST, FOREST])
            .build();
        let tardis = bf(&s, P0, &TARDIS);
        let crew_member = bf(&s, P0, &others[0]);
        let s = crew(&s, tardis, &[crew_member]).unwrap();
        attack(&to_declare_attackers(&s), P0, &[tardis], P1)
    };
    assert!(attacked(&[GRIZZLY_BEARS]).stack.is_empty());
    let s = resolve_top(&attacked(&[THE_NINTH_DOCTOR]));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = give(&s, P0, ManaType::Red, 5);
    let s = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "cascade");
    let s = resolve_top(&s);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(life(&s), (20, 15));
    // Only the next spell.
    let p1 = vec![Target::Player(P1)];
    let s = cast(&s, P0, &SHOCK, p1, Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

// ----- Gallifrey Council Chamber ---------------------------------------------

#[test]
fn gallifrey_council_chamber_surveils_and_restricts_its_mana() {
    let s = Scenario::new()
        .hand(P0, &[GALLIFREY_COUNCIL_CHAMBER, MEMORY_WORM, GRIZZLY_BEARS])
        .battlefield(P0, &[THE_ELEVENTH_DOCTOR, LASER_SCREWDRIVER, MIND_STONE])
        .library(P0, &[SHOCK, FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&play_land(&s, P0, &GALLIFREY_COUNCIL_CHAMBER));
    assert!(s.pending.is_some(), "surveil 1");
    let s = keep_all(&s);
    let land = bf(&s, P0, &GALLIFREY_COUNCIL_CHAMBER);
    let mana: Vec<usize> = s
        .abilities_of(land)
        .iter()
        .enumerate()
        .filter(|(_, a)| a.is_mana_ability())
        .map(|(i, _)| i)
        .collect();
    let plain = activate(&s, P0, land, mana[0], vec![], Payment::default()).unwrap();
    assert_eq!(plain.player(P0).mana_pool.get(ManaType::Colorless), 1);
    let s = activate_for_mana(&s, P0, land, mana[1], Payment::default(), ManaType::Red).unwrap();
    let pool = Payment::from_pool;
    // {G} and the restricted {R}: an Alien, but not a Bear.
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], pool()).is_err());
    let worm = resolve_top(&cast(&s, P0, &MEMORY_WORM, vec![], pool()));
    assert!(worm.find_on_battlefield(P0, &MEMORY_WORM).is_some());
    // The Doctor's {2} ability, not the Screwdriver's.
    let (doctor, laser) = (
        bf(&s, P0, &THE_ELEVENTH_DOCTOR),
        bf(&s, P0, &LASER_SCREWDRIVER),
    );
    let i = ability_index(&s, doctor, "{2}");
    assert!(activate(&s, P0, doctor, i, at(doctor), pool()).is_ok());
    let i = ability_index(&s, laser, "Surveil");
    assert!(activate(&s, P0, laser, i, vec![], pool()).is_err());
}

// ----- Ominous Cemetery ------------------------------------------------------

#[test]
fn ominous_cemetery_shuffles_a_creature_away() {
    let s = Scenario::new()
        .battlefield(P0, &[OMINOUS_CEMETERY])
        .battlefield(P1, &[HILL_GIANT])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = use_ability(&s, P0, &OMINOUS_CEMETERY, "Exile this land", at(giant)).unwrap();
    exiled(&s, &OMINOUS_CEMETERY);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(find_in_library(&s, P1, &HILL_GIANT).is_some());
}

// ----- Trenzalore Clocktower -------------------------------------------------

#[test]
fn trenzalore_clocktower_adds_blue_and_a_time_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[TRENZALORE_CLOCKTOWER])
        .build();
    let tower = bf(&s, P0, &TRENZALORE_CLOCKTOWER);
    let s = activate(&s, P0, tower, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(time(&s, tower), 1);
}

#[test]
fn trenzalore_clocktower_regenerates_a_time_lords_hand() {
    let strike = |counters: u32, doctor: PlayerId| {
        let s = Scenario::new()
            .battlefield(P0, &[TRENZALORE_CLOCKTOWER])
            .battlefield(doctor, &[THE_NINTH_DOCTOR])
            .counters(P0, &TRENZALORE_CLOCKTOWER, CounterKind::time(), counters)
            .hand(P0, &[SHOCK, SHOCK])
            .graveyard(P0, &[GRIZZLY_BEARS])
            .graveyard(P1, &[HILL_GIANT])
            .library(P0, &[FOREST; 6])
            .mana(P0, ManaType::Blue, 2)
            .build();
        use_ability(&s, P0, &TRENZALORE_CLOCKTOWER, "Shuffle your", vec![])
    };
    assert!(strike(11, P0).is_err());
    assert!(strike(12, P1).is_err(), "no Time Lord of yours");
    let s = strike(12, P0).unwrap();
    exiled(&s, &TRENZALORE_CLOCKTOWER);
    let s = resolve_top(&s);
    let p0 = s.player(P0);
    assert_eq!(p0.hand.len(), 7);
    assert_eq!(p0.library.len(), 2);
    assert!(p0.graveyard.is_empty());
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

/// Cybership: combat damage puts the top two cards of that player's library
/// onto the battlefield face down under your control, whatever they are.
#[test]
fn cybership_converts_the_top_two_cards() {
    let s = long_game()
        .battlefield(P0, &[CYBERSHIP, SIEGE_WURM])
        .build();
    let s = Scenario::new()
        .library(P1, &[HILL_GIANT, LIGHTNING_BOLT, FOREST])
        .add_to(&s);
    let ship = bf(&s, P0, &CYBERSHIP);
    let wurm = bf(&s, P0, &SIEGE_WURM);
    let s = crew(&s, ship, &[wurm]).unwrap();
    let top = s.player(P1).library[..2].to_vec();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[ship], P1);
    let s = advance_until(&s, |s| s.player(P1).life == 12 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let cybermen: Vec<_> = s.permanents().filter(|o| o.face_down).collect();
    assert_eq!(cybermen.len(), 2);
    for o in cybermen {
        assert!(o.controller == P0 && o.owner == P1);
        assert!(o.previous_id.is_some_and(|p| top.contains(&p)));
        assert!(s.visible_to(o.id, P0) && !s.visible_to(o.id, P1));
        assert_eq!(s.characteristics(o.id).unwrap().subtypes, ["Cyberman"]);
        assert_eq!(pt(&s, o.id), (2, 2));
    }
}

// ----- Psychic Paper ---------------------------------------------------------

/// A name and a type are chosen each time it becomes attached to a creature,
/// and the equipped creature has the last ones chosen, ward {1}, and can't
/// be blocked.
#[test]
fn psychic_paper() {
    let s = Scenario::new()
        .battlefield(P0, &[PSYCHIC_PAPER, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Colorless, 4)
        .mana(P1, ManaType::Red, 1)
        .build();
    let paper = bf(&s, P0, &PSYCHIC_PAPER);
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let equip = |s: &GameState, to: ObjectId, called: &str, subtype: &str| {
        let i = ability_index(s, paper, "Equip");
        let s = activate(s, P0, paper, i, at(to), Payment::from_pool()).unwrap();
        name(&name(&resolve_top(&s), P0, called), P0, subtype)
    };
    let is = |s: &GameState, id: ObjectId| {
        let c = s.characteristics(id).unwrap();
        (c.name.clone(), c.subtypes.clone())
    };
    let s = equip(&s, bears, "Clara Oswald", "Human");
    assert_eq!(is(&s, bears), ("Clara Oswald".into(), vec!["Human".into()]));
    // Ward {1}: P1 has nothing left to pay it with.
    let shocked = act(&s, GameAction::pass(P0));
    let shocked = cast(&shocked, P1, &SHOCK, at(bears), Payment::from_pool());
    let shocked = resolve_stack(&shocked);
    assert!(shocked.object(bears).is_some());
    // Unblockable.
    let attacking = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let hit = advance_until(&attacking, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(life(&hit), (20, 18));
    let blocked = GameAction::declare_blockers(
        P1,
        vec![BlockDeclaration {
            blocker: bf(&s, P1, &BEAR_CUB),
            attacker: bears,
        }],
    );
    let blocking = to_declare_blockers(&attacking);
    assert!(apply(&blocking, blocked.build(), &ApplyFlags::NONE).is_err());
    // Moved: the Bears are themselves again, the Giant what's chosen now.
    let s = equip(&s, giant, "Craw Wurm", "Dalek");
    assert_eq!(is(&s, bears), ("Grizzly Bears".into(), vec!["Bear".into()]));
    assert_eq!(is(&s, giant), ("Craw Wurm".into(), vec!["Dalek".into()]));
}

/// Cybermen Squadron: your nonlegendary artifact creatures have myriad,
/// itself among them; a legendary one, one that's no artifact and an
/// opponent's don't.
#[test]
fn cybermen_squadron() {
    let s = long_game()
        .battlefield(
            P0,
            &[
                CYBERMEN_SQUADRON,
                ORNITHOPTER,
                GRIZZLY_BEARS,
                TRAXOS_SCOURGE_OF_KROOG,
            ],
        )
        .battlefield(P1, &[ORNITHOPTER])
        .build();
    let granted = |player: PlayerId, card: &OracleId| {
        let plain = Scenario::new()
            .battlefield(player, std::slice::from_ref(card))
            .build();
        s.characteristics(bf(&s, player, card))
            .unwrap()
            .abilities
            .len()
            - plain
                .characteristics(bf(&plain, player, card))
                .unwrap()
                .abilities
                .len()
    };
    assert_eq!(granted(P0, &ORNITHOPTER), 1);
    assert_eq!(granted(P0, &GRIZZLY_BEARS), 0);
    assert_eq!(granted(P0, &TRAXOS_SCOURGE_OF_KROOG), 0);
    assert_eq!(granted(P1, &ORNITHOPTER), 0);
    let attackers = [
        bf(&s, P0, &CYBERMEN_SQUADRON),
        bf(&s, P0, &ORNITHOPTER),
        bf(&s, P0, &GRIZZLY_BEARS),
    ];
    let s = attack(&to_declare_attackers(&s), P0, &attackers, P1);
    assert_eq!(s.stack.len(), 2, "the two artifacts");
}
