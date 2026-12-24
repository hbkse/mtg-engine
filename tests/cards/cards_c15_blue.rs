//! Behaviour tests for the blue Commander 2015 (C15) cards, each checked
//! against its Oracle text and its rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Rulings: "if a source deals 5 damage to Illusory Ambusher, you'll draw
/// five cards", though its toughness is 1.
#[test]
fn illusory_ambusher_draws_the_damage_it_is_dealt() {
    let s = Scenario::new()
        .battlefield(P0, &[ILLUSORY_AMBUSHER])
        .battlefield(P1, &[CRAW_WURM])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .active_player(P1)
        .build();
    let ambusher = bf(&s, P0, &ILLUSORY_AMBUSHER);
    let bolted = play(&s, P1, &LIGHTNING_BOLT, vec![obj(ambusher)]);
    assert_eq!(resolve_stack(&bolted).player(P0).hand.len(), 3);

    let wurm = bf(&s, P1, &CRAW_WURM);
    let s = attack(&to_declare_attackers(&s), P1, &[wurm], P0);
    let s = block(&to_declare_blockers(&s), P0, ambusher, wurm);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(resolve_stack(&s).player(P0).hand.len(), 6);
}

#[test]
fn illusory_ambusher_has_flash() {
    let s = Scenario::new()
        .hand(P0, &[ILLUSORY_AMBUSHER])
        .mana(P0, ManaType::Blue, 5)
        .active_player(P1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &ILLUSORY_AMBUSHER, vec![]);
    assert!(s.find_on_battlefield(P0, &ILLUSORY_AMBUSHER).is_some());
}

// ----- Synthetic Destiny -----------------------------------------------------

/// P0's Synthetic Destiny resolved, up to the end step's trigger resolving.
fn destined(mine: &[OracleId], library: &[OracleId]) -> GameState {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[SYNTHETIC_DESTINY])
            .battlefield(P0, mine)
            .battlefield(P1, &[HILL_GIANT])
            .library(P0, library),
        P0,
    )
    .build();
    let s = play(&s, P0, &SYNTHETIC_DESTINY, vec![]);
    assert_eq!(exiled_owned_by(&s, P0).len(), mine.len());
    assert!(s.permanents_controlled_by(P0).is_empty());
    assert_eq!(
        s.player(P0).library.len(),
        library.len(),
        "nothing until the end step"
    );
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    resolve_stack(&s)
}

/// Rulings: the exiled cards stay exiled; the number carries to the end
/// step.
#[test]
fn synthetic_destiny_reveals_as_many_creatures_as_it_exiled() {
    let s = destined(
        &[GRIZZLY_BEARS, LLANOWAR_ELVES],
        &[FOREST, SERRA_ANGEL, ISLAND, CRAW_WURM, SHIVAN_DRAGON],
    );
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &CRAW_WURM).is_some());
    assert!(s.find_on_battlefield(P0, &SHIVAN_DRAGON).is_none());
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(exiled_owned_by(&s, P0).len(), 2);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Ruling: with fewer creature cards left, the whole library is revealed and
/// all of them enter.
#[test]
fn synthetic_destiny_puts_in_what_there_is_or_nothing() {
    let s = destined(&[GRIZZLY_BEARS, LLANOWAR_ELVES], &[FOREST, SERRA_ANGEL]);
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
    assert_eq!(s.player(P0).library.len(), 1);

    let s = destined(&[], &[SERRA_ANGEL, FOREST]);
    assert!(s.permanents_controlled_by(P0).is_empty());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Ruling: "Creature tokens you exile this way will count".
#[test]
fn synthetic_destiny_counts_tokens() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[SYNTHETIC_DESTINY, RAISE_THE_ALARM])
            .library(P0, &[SERRA_ANGEL, CRAW_WURM, SHIVAN_DRAGON]),
        P0,
    )
    .build();
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    let s = play(&s, P0, &SYNTHETIC_DESTINY, vec![]);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_stack(&s);
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
    assert!(s.find_on_battlefield(P0, &SHIVAN_DRAGON).is_none());
}

// ----- Aethersnatch ----------------------------------------------------------

/// P0 casts `spell`; P1 may answer with Aethersnatch.
fn snatchable(spell: &OracleId, targets: Vec<Target>) -> GameState {
    let s = plenty(
        plenty(
            Scenario::new()
                .hand(P0, std::slice::from_ref(spell))
                .hand(P1, &[AETHERSNATCH]),
            P0,
        ),
        P1,
    )
    .build();
    let s = cast(&s, P0, spell, targets, Payment::from_pool());
    act(&s, GameAction::pass(P0))
}

#[test]
fn aethersnatch_takes_a_creature_spell() {
    let s = snatchable(&SERRA_ANGEL, vec![]);
    let spell = spell_at(&s, 0);
    let s = play(&s, P1, &AETHERSNATCH, vec![obj(spell)]);
    let s = resolve_stack(&s);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).expect("P1's");
    assert_eq!(s.object(angel).unwrap().owner, P0);
}

/// Rulings: any or none of the targets may change; an instant goes to its
/// owner's graveyard.
#[test]
fn aethersnatch_may_change_a_spells_targets() {
    let s = snatchable(&LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let spell = spell_at(&s, 0);
    let s = play(&s, P1, &AETHERSNATCH, vec![obj(spell)]);
    let turned = resolve_stack(&choose_targets(&s, P1, vec![Target::Player(P0)]));
    assert_eq!((turned.player(P0).life, turned.player(P1).life), (17, 20));
    assert!(turned.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    let left = resolve_stack(&choose_targets(&s, P1, vec![Target::Player(P1)]));
    assert_eq!((left.player(P0).life, left.player(P1).life), (20, 17));
}

// ----- Mirror Match ----------------------------------------------------------

/// P1 attacks P0 with `attackers`; the declare blockers step, P0 having
/// priority and declared no block.
fn mirrored(attackers: &[OracleId], mine: &[OracleId]) -> (GameState, Vec<ObjectId>) {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, attackers)
        .battlefield(P0, mine)
        .battlefield(P0, &[ISLAND; 6])
        .hand(P0, &[MIRROR_MATCH])
        .build();
    let ids: Vec<ObjectId> = attackers.iter().map(|c| bf(&s, P1, c)).collect();
    let s = attack(&s, P1, &ids, P0);
    (s, ids)
}

fn to_blocks(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::DeclareBlockers && s.priority == Some(P0)
    })
}

fn cast_mirror_match(s: &GameState) -> Result<GameState, InvalidAction> {
    let islands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.oracle_id.as_ref() == Some(&ISLAND))
        .map(|o| o.id)
        .collect();
    try_cast(s, P0, &MIRROR_MATCH, vec![], Payment::tap(&islands))
}

/// P0's tokens that aren't lands, and what each blocks.
fn copies(s: &GameState) -> Vec<(String, Vec<ObjectId>)> {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.is_token)
        .map(|o| (o.card.name.clone(), o.blocking.clone()))
        .collect()
}

#[test]
fn mirror_match_blocks_each_attacker_with_its_copy() {
    let (s, ids) = mirrored(&[HILL_GIANT, INVISIBLE_STALKER], &[]);
    // Only during the declare blockers step.
    let early = act(&s, GameAction::pass(P1));
    assert_eq!(early.turn.step, Step::DeclareAttackers);
    assert!(cast_mirror_match(&early).is_err());

    let s = to_blocks(&s);
    let s = resolve_top(&cast_mirror_match(&s).unwrap());
    let mut made = copies(&s);
    made.sort();
    // Ruling: also a creature that can't be blocked.
    assert_eq!(
        made,
        [
            ("Hill Giant".to_string(), vec![ids[0]]),
            ("Invisible Stalker".to_string(), vec![ids[1]]),
        ]
    );
    // Both are blocked: P0 takes nothing, and like trades with like.
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(copies(&s).is_empty());
}

/// "Exile those tokens at end of combat"; the copied creature's enters
/// abilities work (a ruling).
#[test]
fn mirror_match_exiles_the_tokens_at_end_of_combat() {
    let (s, _) = mirrored(&[THRABEN_INSPECTOR], &[]);
    let s = to_blocks(&s);
    let s = resolve_stack(&cast_mirror_match(&s).unwrap());
    let names = |s: &GameState| -> Vec<String> {
        let mut names: Vec<String> = copies(s).into_iter().map(|(name, _)| name).collect();
        names.sort();
        names
    };
    // A 1/2 doesn't die to its copy; it investigated.
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(names(&s), ["Clue Token", "Thraben Inspector"]);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(names(&s), ["Clue Token"]);
}

/// "Attacking you or a planeswalker you control".
#[test]
fn mirror_match_copies_what_attacks_a_planeswalker() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P0, &[JACE_BELEREN])
        .battlefield(P0, &[ISLAND; 6])
        .hand(P0, &[MIRROR_MATCH])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let jace = bf(&s, P0, &JACE_BELEREN);
    let attackers = vec![AttackDeclaration {
        attacker: giant,
        target: AttackTarget::Planeswalker(jace),
    }];
    let s = act(&s, GameAction::declare_attackers(P1, attackers).build());
    let s = to_blocks(&s);
    let s = resolve_top(&cast_mirror_match(&s).unwrap());
    assert_eq!(copies(&s), [("Hill Giant".to_string(), vec![giant])]);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.find_on_battlefield(P0, &JACE_BELEREN).is_some());
}

/// Ruling: with twice the tokens, each blocks the creature it's a copy of.
#[test]
fn mirror_match_doubled_blocks_with_both() {
    let (s, ids) = mirrored(&[HILL_GIANT], &[PARALLEL_LIVES]);
    let s = resolve_top(&cast_mirror_match(&to_blocks(&s)).unwrap());
    let blocks = ("Hill Giant".to_string(), vec![ids[0]]);
    assert_eq!(copies(&s), [blocks.clone(), blocks]);
}

/// Ruling: a copy of an animated land isn't a creature, so it enters but
/// isn't blocking, and the attacker stays unblocked.
#[test]
fn mirror_match_copy_of_an_animated_land_doesnt_block() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[MUTAVAULT, FOREST])
        .battlefield(P0, &[ISLAND; 6])
        .hand(P0, &[MIRROR_MATCH])
        .build();
    let vault = bf(&s, P1, &MUTAVAULT);
    let forest = bf(&s, P1, &FOREST);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.priority == Some(P1)
    });
    let i = ability_index(&s, vault, "becomes");
    let s = activate(&s, P1, vault, i, vec![], Payment::tap(&[forest])).unwrap();
    let s = attack(&to_declare_attackers(&resolve_top(&s)), P1, &[vault], P0);
    let s = resolve_top(&cast_mirror_match(&to_blocks(&s)).unwrap());
    assert_eq!(copies(&s), [("Mutavault".to_string(), vec![])]);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P0).life, 18);
    assert!(copies(&s).is_empty(), "still exiled at end of combat");
}

// ----- Broodbirth Viper ------------------------------------------------------

/// Myriad makes no tokens against its only opponent (a ruling); "you may
/// draw a card" when it connects.
#[test]
fn broodbirth_viper_may_draw_when_it_connects() {
    let s = Scenario::new()
        .battlefield(P0, &[BROODBIRTH_VIPER])
        .unknown_library(P0, 3)
        .build();
    let viper = bf(&s, P0, &BROODBIRTH_VIPER);
    let s = attack(&to_declare_attackers(&s), P0, &[viper], P1);
    assert_eq!(s.stack.len(), 1, "myriad");
    let s = resolve_top(&s);
    assert_eq!(s.battlefield.len(), 1);
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(option(&s, P0, 1).player(P0).hand.len(), 1);
    assert_eq!(option(&s, P0, 0).player(P0).hand.len(), 0);
}
