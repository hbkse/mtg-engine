//! Commander Legends: Battle for Baldur's Gate (CLB): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Sly Instigator: an opponent's creature must attack and can't be blocked,
/// until your next turn.
#[test]
fn sly_instigator_goads_an_unblockable_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[SLY_INSTIGATOR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, CORAL_MERFOLK])
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let merfolk = bf(&s, P1, &CORAL_MERFOLK);
    let go = |at| {
        use_ability(
            &s,
            P0,
            &SLY_INSTIGATOR,
            "Until your next",
            vec![Target::Object(at)],
        )
    };
    assert!(go(bears).is_err(), "an opponent's");
    let s = resolve_top(&go(giant).unwrap());
    assert!(s.object(bf(&s, P0, &SLY_INSTIGATOR)).unwrap().tapped);
    let attackers = |s: &GameState, turn| {
        advance_until(s, |s| {
            s.turn.number == turn && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let s = attackers(&s, 2);
    assert!(try_declare_attack(&s, P1, &[merfolk], P0).is_err());
    let s = to_declare_blockers(&attack(&s, P1, &[giant, merfolk], P0));
    assert!(try_declare_blocks(&s, P0, &[(bears, giant)]).is_err());
    let s = act(&s, GameAction::declare_blockers(P0, vec![]).build());
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(s.goaders(giant).is_empty(), "your next turn");
    let s = attackers(&s, 4);
    assert!(try_declare_attack(&s, P1, &[], P0).is_ok());
    let s = to_declare_blockers(&attack(&s, P1, &[giant], P0));
    assert!(try_declare_blocks(&s, P0, &[(bears, giant)]).is_ok());
}

use mtg_engine::mechanics::dungeon::UNDERCITY;

/// A runtime spell for {0}, to put in a hand.
fn free_instant(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(format!("test-{name}")), name, "{0}")
        .spell(targets, effect)
}

fn free_sorcery(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, "{0}")
        .spell(targets, effect)
}

/// "Destroy target permanent", for {0}.
fn vindicate() -> CardDefinition {
    free_instant(
        "Vindicate It",
        vec![TargetSpec::permanent()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// "Exile target permanent, then return it", for {0}.
fn blink() -> CardDefinition {
    free_instant(
        "Blink It",
        vec![TargetSpec::permanent()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::PutOntoBattlefield {
                what: Objects::named("exiled"),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ]),
    )
}

/// A runtime creature for {0} with these creature types.
fn creature_of(name: &str, types: &[&str], power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        types,
        power,
        toughness,
    )
}

fn on(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

/// `player` casts the card of this name in their hand, paying from the pool.
fn cast_named(
    s: &GameState,
    player: PlayerId,
    name: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand_named(player, name).unwrap();
    cast_from(s, player, card, targets, Payment::from_pool())
}

/// The same, and it resolves.
fn play_named(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    resolve_top(&cast_named(s, player, name, targets).unwrap())
}

/// The player's permanents of this name (a token's is its subtypes and
/// "Token", rule 111.4).
fn all_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| face_name(s, *id).trim_end_matches(" Token") == name)
        .collect()
}

fn the(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    all_named(s, player, name)[0]
}

/// Resolves everything on the stack, stopping at a decision.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The next d20 rolled comes up `natural`.
fn rig(s: &GameState, natural: u64) -> GameState {
    let seed = (0..10_000u64)
        .find(|seed| mtg_engine::rng::Rng::new(*seed).below(20) + 1 == natural)
        .unwrap();
    let mut s = s.clone();
    s.rng = mtg_engine::rng::Rng::new(seed);
    s
}

fn completed_undercity(s: &GameState) -> GameState {
    let mut s = s.clone();
    s.player_mut(P0).completed_dungeons.push(UNDERCITY);
    s
}

fn hand(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

fn tapped(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().tapped
}

fn refuses_targets(s: &GameState, player: PlayerId, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets { player, targets },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// P0's main phase with mana and libraries.
fn main_phase() -> Scenario {
    plenty(
        Scenario::new()
            .turn(3)
            .unknown_library(P0, 30)
            .unknown_library(P1, 30),
        P0,
    )
}

// ----- The initiative -------------------------------------------------------

#[test]
fn aarakocra_sneak_takes_the_initiative() {
    let s = main_phase().hand(P0, &[AARAKOCRA_SNEAK]).build();
    let s = resolve_top(&play(&s, P0, &AARAKOCRA_SNEAK, vec![]));
    assert_eq!(s.initiative, Some(P0));
    assert_eq!(s.stack.len(), 1, "the venture into Undercity");
}

#[test]
fn feywild_caretaker_makes_a_dragon_while_you_have_the_initiative() {
    let s = main_phase().battlefield(P0, &[FEYWILD_CARETAKER]);
    let with = through_end_step(&s.clone().initiative(P0).build());
    let dragon = the(&with, P0, "Faerie Dragon");
    assert_eq!(pt(&with, dragon), (1, 1));
    assert!(with.has_keyword(dragon, Keyword::Flying));
    let without = through_end_step(&s.initiative(P1).build());
    assert!(all_named(&without, P0, "Faerie Dragon").is_empty());
}

/// Rule 603.4: the initiative is checked again as the ability resolves; a
/// completed dungeon draws another card.
#[test]
fn imoen_draws_one_or_two() {
    let s = main_phase()
        .battlefield(P0, &[IMOEN_MYSTIC_TRICKSTER])
        .initiative(P0)
        .build();
    assert_eq!(hand(&through_end_step(&s), P0), 1);
    assert_eq!(hand(&through_end_step(&completed_undercity(&s)), P0), 2);
    let mut lost = completed_undercity(&s);
    lost.initiative = Some(P1);
    assert_eq!(hand(&through_end_step(&lost), P0), 0);
    let mut lost_in_response = advance_until(&completed_undercity(&s), |s| {
        s.turn.step == Step::End && !s.stack.is_empty()
    });
    lost_in_response.initiative = None;
    assert_eq!(hand(&resolve_top(&lost_in_response), P0), 0);
}

/// "Whenever you cast your second spell each turn, copy it": one copy, or
/// two instead with a completed dungeon; new targets may be chosen; the copy
/// of a permanent spell becomes a token (ruling, 608.3f).
#[test]
fn tomb_of_horrors_adventurer_copies_the_second_spell() {
    let zap = || free_instant("Zap", vec![TargetSpec::any_target()], Effect::damage(1, 0));
    let s = main_phase()
        .battlefield(P0, &[TOMB_OF_HORRORS_ADVENTURER])
        .card_in_hand(P0, zap())
        .card_in_hand(P0, zap())
        .card_in_hand(P0, zap())
        .card_in_hand(P0, creature_of("Cub", &["Bear"], 2, 2))
        .build();
    let one = settle(&cast_named(&s, P0, "Zap", vec![Target::Player(P1)]).unwrap());
    assert_eq!(one.player(P1).life, 19, "the first isn't copied");
    let go = |s: &GameState| {
        let mut s = cast_named(s, P0, "Zap", vec![Target::Player(P1)]).unwrap();
        while !s.stack.is_empty() || s.pending.is_some() {
            s = match &s.pending {
                Some(_) => keep_targets(&s),
                None => resolve_top(&s),
            };
        }
        s
    };
    let two = go(&one);
    assert_eq!(two.player(P1).life, 17);
    assert_eq!(go(&two).player(P1).life, 16, "nor is the third");
    assert_eq!(go(&completed_undercity(&one)).player(P1).life, 16);
    let cubs = settle(&cast_named(&one, P0, "Cub", vec![]).unwrap());
    assert_eq!(all_named(&cubs, P0, "Cub").len(), 2);
}

/// Answers a "you may choose new targets" with the targets it has.
fn keep_targets(s: &GameState) -> GameState {
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::NewTargets { .. },
        })
    ));
    choose_targets(s, P0, vec![Target::Player(P1)])
}

/// Rule 309.4c / 603.2d: with a commander, room abilities of dungeons you own
/// trigger twice; the real card does nothing without one.
#[test]
fn dungeon_delver_doubles_room_abilities() {
    let base = || {
        main_phase()
            .battlefield(P0, &[SAVANNAH_LIONS])
            .card_in_hand(
                P0,
                free_sorcery("Go", vec![], Effect::take_the_initiative()),
            )
    };
    let rooms = |s: Scenario| {
        let s = play_named(&s.build(), P0, "Go", vec![]);
        resolve_top(&s).stack.len()
    };
    assert_eq!(rooms(base().battlefield(P0, &[DUNGEON_DELVER])), 1);
    assert_eq!(
        rooms(base().permanent(P0, with_commanders(&DUNGEON_DELVER))),
        2
    );
    // Two creatures with it: once more for each.
    let both = base()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P0, with_commanders(&DUNGEON_DELVER));
    assert_eq!(rooms(both), 3);
}

// ----- Backgrounds and commanders --------------------------------------------

/// Candlekeep Sage: entering and leaving the battlefield (603.10a), with the
/// real card doing nothing for creatures that aren't commanders.
#[test]
fn candlekeep_sage_draws_as_it_enters_and_leaves() {
    let run = |sage: CardDefinition| {
        let s = main_phase()
            .permanent(P0, sage)
            .card_in_hand(P0, creature_of("Cub", &["Bear"], 2, 2))
            .card_in_hand(P0, vindicate())
            .build();
        let s = settle(&cast_named(&s, P0, "Cub", vec![]).unwrap());
        let entered = hand(&s, P0);
        let cub = the(&s, P0, "Cub");
        let s = settle(&cast_named(&s, P0, "Vindicate It", on(cub)).unwrap());
        (entered, hand(&s, P0))
    };
    assert_eq!(run(with_commanders(&CANDLEKEEP_SAGE)), (2, 2));
    assert_eq!(run(registry::card(&CANDLEKEEP_SAGE).unwrap()), (1, 0));
}

#[test]
fn clan_crafter_sacrifices_an_artifact() {
    let s = main_phase()
        .permanent(P0, with_commanders(&CLAN_CRAFTER))
        .battlefield(P0, &[SAVANNAH_LIONS, ORNITHOPTER, SOL_RING])
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let i = ability_index(&s, lions, "Sacrifice an artifact");
    let go = |what| activate(&s, P0, lions, i, vec![], sacrificing(what));
    assert!(go(lions).is_err(), "not an artifact");
    let s2 = settle(&go(bf(&s, P0, &SOL_RING)).unwrap());
    assert_eq!(pt(&s2, lions), (3, 2));
    assert_eq!(hand(&s2, P0), 1);
}

/// Feywild Visitor: one trigger for all the nontoken creatures that connect,
/// none for tokens alone.
#[test]
fn feywild_visitor_counts_nontoken_creatures() {
    let s = main_phase()
        .permanent(P0, with_commanders(&FEYWILD_VISITOR))
        .battlefield(P0, &[SAVANNAH_LIONS])
        .card_in_hand(
            P0,
            free_sorcery(
                "Bears",
                vec![],
                Effect::create_tokens(
                    CardDefinition::creature_token("Bear", &[Color::Green], &["Bear"], 2, 2)
                        .with_keywords(&[Keyword::Haste]),
                    1,
                ),
            ),
        )
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    // The Lions have it, so do the tokens: watch the nontoken one alone.
    let hit = settle(&hit_unblocked(&s, lions));
    assert_eq!(all_named(&hit, P0, "Faerie Dragon").len(), 1);
    let s = play_named(&s, P0, "Bears", vec![]);
    let bear = the(&s, P0, "Bear");
    let hit = settle(&hit_unblocked(&s, bear));
    assert!(all_named(&hit, P0, "Faerie Dragon").is_empty());
}

/// Shameless Charlatan: a copy with no duration, of another creature.
#[test]
fn shameless_charlatan_becomes_a_copy() {
    let s = main_phase()
        .permanent(P0, with_commanders(&SHAMELESS_CHARLATAN))
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, lions, "becomes a copy");
    let go = |t| activate(&s, P0, lions, i, on(t), Payment::from_pool());
    assert!(go(lions).is_err(), "another creature");
    let s = resolve_top(&go(giant).unwrap());
    assert_eq!(face_name(&s, lions), "Hill Giant");
    let s = advance_until(&s, |s| s.turn.number == 4 && s.priority.is_some());
    assert_eq!(pt(&s, lions), (3, 3), "for good");
}

/// Sword Coast Sailor: "if no opponent has more life than that player": in a
/// two-player game that player is the only opponent, so always; attacking a
/// planeswalker isn't attacking a player.
#[test]
fn sword_coast_sailor_attacking_a_player() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, with_commanders(&SWORD_COAST_SAILOR))
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P1, test_jace())
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let hit = settle(&attack(&s, P0, &[lions], P1));
    let hit = to_declare_blockers(&hit);
    assert!(try_declare_blocks(&hit, P1, &[(bears, lions)]).is_err());
    let jace = s
        .permanents_controlled_by(P1)
        .into_iter()
        .find(|id| *id != bears)
        .unwrap();
    let at_jace = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: lions,
                target: AttackTarget::Planeswalker(jace),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(at_jace.stack.is_empty());
}

/// Bane's Contingency: scry 2 and a card only if the spell targets a
/// commander you control; it's judged as the spell is countered.
#[test]
fn banes_contingency() {
    let run = |card: CardDefinition, mine: bool| {
        let s = main_phase()
            .card_in_hand(P0, card)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[LIGHTNING_BOLT])
            .build();
        let at = if mine {
            bf(&s, P0, &GRIZZLY_BEARS)
        } else {
            bf(&s, P1, &HILL_GIANT)
        };
        let s = cast(&s, P0, &LIGHTNING_BOLT, on(at), Payment::from_pool());
        let bolt = spell_at(&s, 0);
        let s = resolve_top(&cast_named(&s, P0, "Bane's Contingency", on(bolt)).unwrap());
        assert!(s.stack.is_empty(), "countered");
        s
    };
    let s = run(with_commanders(&BANES_CONTINGENCY), true);
    assert!(s.pending.is_some(), "scry 2");
    assert_eq!(hand(&keep_all(&s), P0), 1);
    let s = run(with_commanders(&BANES_CONTINGENCY), false);
    assert!(s.pending.is_none());
    assert_eq!(hand(&s, P0), 0);
    let s = run(registry::card(&BANES_CONTINGENCY).unwrap(), true);
    assert!(s.pending.is_none(), "no commander in a two-player game");
}

/// Gray Harbor Merfolk: unblockable; +2/+0 with a commander that's a
/// creature.
#[test]
fn gray_harbor_merfolk() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAY_HARBOR_MERFOLK, GRIZZLY_BEARS])
        .permanent(P0, with_commanders(&GRAY_HARBOR_MERFOLK))
        .build();
    let two: Vec<_> = all_named(&s, P0, "Gray Harbor Merfolk")
        .into_iter()
        .map(|id| pt(&s, id))
        .collect();
    assert_eq!(two, [(0, 3), (2, 3)]);
}

/// Font of Magic: {1} less for each commander cast from the command zone:
/// none in a two-player game, and a spell cast from hand doesn't count.
/// (As if from hand, to see the count: this game, by you.)
#[test]
fn font_of_magic_counts_casts() {
    let bear = || creature_of("Cub", &["Bear"], 2, 2);
    let run = |font: CardDefinition, turn: bool| {
        let s = main_phase()
            .permanent(P0, font)
            .card_in_hand(P0, bear())
            .card_in_hand(P0, bear())
            .card_in_hand(
                P0,
                CardDefinition::sorcery(OracleId::new("test-dear"), "Dear", "{3}")
                    .spell(vec![], Effect::gain_life(1)),
            )
            .build();
        let mut s = play_named(&play_named(&s, P0, "Cub", vec![]), P0, "Cub", vec![]);
        if turn {
            s = advance_until(&s, |s| {
                s.turn.number == 5 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
            });
        }
        let dear = s.find_in_hand_named(P0, "Dear").unwrap();
        s.player_mut(P0).mana_pool = ManaPool::default();
        let s = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(&s);
        cast_from(&s, P0, dear, vec![], Payment::from_pool()).is_ok()
    };
    let real = registry::card(&FONT_OF_MAGIC).unwrap();
    assert!(!run(real, false));
    assert!(
        !run(with_commanders(&FONT_OF_MAGIC), false),
        "cast from hand"
    );
    let mut json = serde_json::to_value(with_commanders(&FONT_OF_MAGIC)).unwrap();
    let text = json.to_string();
    assert!(text.contains(r#"{"CastFrom":"Command"}"#), "{text}");
    json =
        serde_json::from_str(&text.replace(r#"{"CastFrom":"Command"}"#, r#"{"CastFrom":"Hand"}"#))
            .unwrap();
    let from_hand: CardDefinition = serde_json::from_value(json).unwrap();
    assert!(run(from_hand.clone(), false), "two cast: {{2}} less");
    assert!(run(from_hand, true), "this game, not this turn");
}

// ----- Creatures ------------------------------------------------------------

/// Aboleth Spawn: only triggers a creature's own entering caused, under an
/// opponent's control; the copy may get new targets; you may decline.
#[test]
fn aboleth_spawn_copies_enter_triggers() {
    let pinger = creature_of("Pinger", &["Goblin"], 1, 1).with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::any_target()],
        Effect::damage(1, 0),
    ));
    // "Whenever another creature enters, you gain 1 life."
    let watcher = creature_of("Watcher", &["Cleric"], 1, 1).with_ability(Ability::triggered(
        Trigger::enters(ObjectFilter::creature().other()),
        vec![],
        Effect::gain_life(1),
    ));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ABOLETH_SPAWN])
        .permanent(P1, watcher.clone())
        .card_in_hand(P1, pinger.clone())
        .build();
    let s = resolve_top(&cast_named(&s, P1, "Pinger", vec![]).unwrap());
    let s = choose_targets(&s, P1, vec![Target::Player(P0)]);
    assert_eq!(
        s.stack.iter().filter(|e| e.controller == P0).count(),
        1,
        "the pinger's trigger alone"
    );
    let mut asked = s.clone();
    while asked.pending.is_none() {
        asked = resolve_top(&asked);
    }
    let yes = option(&asked, P0, 1);
    let yes = settle(&choose_targets(&yes, P0, vec![Target::Player(P1)]));
    assert_eq!((yes.player(P0).life, yes.player(P1).life), (19, 20));
    let no = settle(&option(&asked, P0, 0));
    assert_eq!((no.player(P0).life, no.player(P1).life), (19, 21));
    // Under your own control: nothing.
    let s = Scenario::new()
        .battlefield(P0, &[ABOLETH_SPAWN])
        .card_in_hand(P0, pinger)
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Pinger", vec![]).unwrap());
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 1);
}

/// Alora: once for an attack; the creature goes back at the next end step,
/// if it's the same object (400.7).
#[test]
fn alora_returns_the_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ALORA_MERRY_THIEF, SAVANNAH_LIONS, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, blink())
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let alora = bf(&s, P0, &ALORA_MERRY_THIEF);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[lions, bears], P1);
    assert!(refuses_targets(&s, P0, on(alora)), "she isn't attacking");
    let none = settle(&choose_targets(&s, P0, vec![]));
    assert!(none.stack.is_empty());
    let s = settle(&choose_targets(&s, P0, on(lions)));
    let blinked = settle(&cast_named(&s, P0, "Blink It", on(lions)).unwrap());
    let blinked = through_end_step(&blinked);
    assert!(blinked.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giant, lions)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_ok());
    let s = through_end_step(&s);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Astral Dragon: two flying 3/3 Dragon copies that keep their other types.
#[test]
fn astral_dragon_makes_dragons() {
    let s = main_phase()
        .hand(P0, &[ASTRAL_DRAGON])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .build();
    let s = play(&s, P0, &ASTRAL_DRAGON, vec![]);
    let ring = bf(&s, P1, &SOL_RING);
    assert!(refuses_targets(&s, P0, on(bf(&s, P1, &GRIZZLY_BEARS))));
    let s = settle(&choose_targets(&s, P0, on(ring)));
    let rings = all_named(&s, P0, "Sol Ring");
    assert_eq!(rings.len(), 2);
    for r in rings {
        let c = s.characteristics(r).unwrap();
        assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
        assert_eq!(c.subtypes, ["Dragon"]);
        assert_eq!(pt(&s, r), (3, 3));
        assert!(s.has_keyword(r, Keyword::Flying));
    }
}

/// Displacer Kitten: a noncreature spell blinks up to one nonland permanent
/// you control, back under its owner's control.
#[test]
fn displacer_kitten_blinks() {
    let s = main_phase()
        .battlefield(P0, &[DISPLACER_KITTEN, FOREST])
        .battlefield_tapped(P0, &[SOL_RING])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, free_instant("Nothing", vec![], Effect::gain_life(1)))
        .card_in_hand(P0, creature_of("Cub", &["Bear"], 2, 2))
        .build();
    let c = cast_named(&s, P0, "Cub", vec![]).unwrap();
    assert_eq!(c.stack.len(), 1, "a creature spell");
    let s2 = cast_named(&s, P0, "Nothing", vec![]).unwrap();
    for no in [bf(&s, P0, &FOREST), bf(&s, P1, &HILL_GIANT)] {
        assert!(refuses_targets(&s2, P0, on(no)));
    }
    let none = settle(&choose_targets(&s2, P0, vec![]));
    assert!(tapped(&none, bf(&none, P0, &SOL_RING)));
    // A stolen permanent goes back to its owner.
    let ring = bf(&s2, P0, &SOL_RING);
    let back = settle(&choose_targets(&s2, P0, on(ring)));
    let new = bf(&back, P0, &SOL_RING);
    assert!(new != ring && !tapped(&back, new));
}

/// Gale: the other type only, from your graveyard, from a spell cast from
/// your hand; paying its cost; exiled instead of going to the graveyard.
#[test]
fn gale_casts_the_other_type() {
    let named = |name: &str, sorcery: bool| {
        let c = if sorcery {
            CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, "{1}")
        } else {
            CardDefinition::instant(OracleId::new(format!("test-{name}")), name, "{1}")
        };
        c.spell(vec![], Effect::gain_life(1))
    };
    let s = Scenario::new()
        .battlefield(P0, &[GALE_WATERDEEP_PRODIGY])
        .card_in_hand(P0, named("Quick", false))
        .card_in_graveyard(P0, named("Old Quick", false))
        .card_in_graveyard(P0, named("Old Slow", true))
        .card_in_graveyard(P1, named("Their Slow", true))
        .mana(P0, ManaType::Blue, 2)
        .build();
    let g = |s: &GameState, p, name: &str| {
        s.player(p)
            .graveyard
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.name == name)
    };
    let quick = g(&s, P0, "Old Quick").unwrap();
    let slow = g(&s, P0, "Old Slow").unwrap();
    let theirs = g(&s, P1, "Their Slow").unwrap();
    let s = cast_named(&s, P0, "Quick", vec![]).unwrap();
    assert!(refuses_targets(&s, P0, on(quick)), "an instant too");
    assert!(refuses_targets(&s, P0, on(theirs)));
    let s = resolve_top(&choose_targets(&s, P0, on(slow)));
    assert!(s.pending.is_some(), "you may cast it");
    let no = settle(&option(&s, P0, 0));
    assert_eq!(no.player(P0).life, 21);
    assert!(g(&no, P0, "Old Slow").is_some());
    let s = cast_from(&s, P0, slow, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0, "its cost is paid");
    assert_eq!(s.stack.len(), 2, "cast from the graveyard: no new trigger");
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 22);
    assert!(g(&s, P0, "Old Slow").is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Old Slow")
    );
}

/// Juvenile Mist Dragon and Oceanus Dragon tap an opponent's creature; the
/// first keeps it tapped, the second goads it.
#[test]
fn dragons_that_tap() {
    let s = main_phase()
        .hand(P0, &[JUVENILE_MIST_DRAGON, OCEANUS_DRAGON])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let mist = play(&s, P0, &JUVENILE_MIST_DRAGON, vec![]);
    assert!(refuses_targets(&mist, P0, on(lions)));
    let mist = settle(&choose_targets(&mist, P0, on(bears)));
    assert!(tapped(&mist, bears));
    let s = settle(&choose_targets(
        &play(&mist, P0, &OCEANUS_DRAGON, vec![]),
        P0,
        on(giant),
    ));
    assert!(tapped(&s, giant));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. })) && s.turn.active_player == P1
    });
    assert!(tapped(&s, bears), "it doesn't untap");
    assert!(!tapped(&s, giant));
    let none = GameAction::declare_attackers(P1, vec![]).build();
    assert!(apply(&s, none, &ApplyFlags::NONE).is_err(), "goaded");
    let s = advance_until(&attack(&s, P1, &[giant], P0), |s| {
        s.turn.number == 6 && s.priority.is_some()
    });
    assert!(!tapped(&s, bears), "only the next untap step");
}

/// Kenku Artificer: a noncreature artifact becomes a 0/0 flying Homunculus
/// with three counters, for good; it keeps its other types.
#[test]
fn kenku_artificer() {
    let s = main_phase()
        .hand(P0, &[KENKU_ARTIFICER])
        .battlefield(P0, &[SOL_RING, ORNITHOPTER])
        .build();
    let ring = bf(&s, P0, &SOL_RING);
    let s = play(&s, P0, &KENKU_ARTIFICER, vec![]);
    assert!(refuses_targets(&s, P0, on(bf(&s, P0, &ORNITHOPTER))));
    assert!(settle(&choose_targets(&s, P0, vec![])).stack.is_empty());
    let s = settle(&choose_targets(&s, P0, on(ring)));
    let s = advance_until(&s, |s| s.turn.number == 4 && s.priority.is_some());
    assert_eq!(pt(&s, ring), (3, 3));
    let c = s.characteristics(ring).unwrap();
    assert_eq!(c.subtypes, ["Homunculus"]);
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert!(s.has_keyword(ring, Keyword::Flying));
    assert!(!c.abilities.is_empty(), "it still makes mana");
}

/// Mocking Doppelganger: copies an opponent's creature; other creatures with
/// that name attack if able, whoever controls them; not itself.
#[test]
fn mocking_doppelganger_goads() {
    let s = main_phase()
        .hand(P0, &[MOCKING_DOPPELGANGER])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &MOCKING_DOPPELGANGER, vec![]);
    let as_lions = GameAction::ChooseObjects {
        player: P0,
        objects: vec![lions],
    };
    assert!(apply(&s, as_lions, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![bears]);
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let goaded = |s: &GameState, id| {
        s.objects_matching(
            &ObjectFilter::creature().with(Predicate::Goaded(Who::Any)),
            P0,
            None,
        )
        .contains(&id)
    };
    for b in s.find_all_on_battlefield(P1, &GRIZZLY_BEARS) {
        assert!(goaded(&s, b));
    }
    assert!(!goaded(&s, mine) && !goaded(&s, lions));
    assert!(!goaded(&s, bf(&s, P1, &HILL_GIANT)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. })) && s.turn.active_player == P1
    });
    let one = GameAction::declare_attackers(
        P1,
        vec![AttackDeclaration {
            attacker: bears,
            target: AttackTarget::Player(P0),
        }],
    )
    .build();
    assert!(apply(&s, one, &ApplyFlags::NONE).is_err(), "both must");
    // Its copy enters as nothing: a 0/0 that dies.
    let s = main_phase().hand(P0, &[MOCKING_DOPPELGANGER]).build();
    let s = play(&s, P0, &MOCKING_DOPPELGANGER, vec![]);
    assert!(s.find_in_graveyard(P0, &MOCKING_DOPPELGANGER).is_some());
}

/// Moonshae Pixie draws a card if the opponent was dealt combat damage this
/// turn; Pixie Dust gives creatures flying.
#[test]
fn moonshae_pixie() {
    let s = main_phase()
        .hand(P0, &[MOONSHAE_PIXIE_PIXIE_DUST])
        .battlefield(P0, &[SAVANNAH_LIONS, FOREST, ISLAND, ISLAND, ISLAND])
        .build();
    let before = settle(&play(&s, P0, &MOONSHAE_PIXIE_PIXIE_DUST, vec![]));
    assert_eq!(hand(&before, P0), 0);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let hit = advance_until(&hit_unblocked(&s, lions), |s| {
        s.turn.step == Step::PostcombatMain
    });
    let lands: Vec<_> = hit
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| *id != lions)
        .collect();
    let s2 = settle(&cast(
        &hit,
        P0,
        &MOONSHAE_PIXIE_PIXIE_DUST,
        vec![],
        Payment::tap(&lands),
    ));
    assert_eq!(hand(&s2, P0), 1);
    let card = s.find_in_hand(P0, &MOONSHAE_PIXIE_PIXIE_DUST).unwrap();
    let dust = cast_adventure(&s, P0, card, on(lions), Payment::from_pool()).unwrap();
    let dust = resolve_top(&dust);
    assert!(dust.has_keyword(lions, Keyword::Flying));
    exiled(&dust, &MOONSHAE_PIXIE_PIXIE_DUST);
}

/// Nimbleclaw Adept: exactly two other permanents, once each turn even if
/// it untaps.
#[test]
fn nimbleclaw_adept() {
    let s = main_phase()
        .battlefield(P0, &[NIMBLECLAW_ADEPT])
        .battlefield_tapped(P0, &[SOL_RING, FOREST])
        .card_in_hand(
            P0,
            free_instant(
                "Untap It",
                vec![TargetSpec::permanent()],
                Effect::Untap(Objects::Target(0)),
            ),
        )
        .build();
    let adept = bf(&s, P0, &NIMBLECLAW_ADEPT);
    let two = [bf(&s, P0, &SOL_RING), bf(&s, P0, &FOREST)];
    let i = ability_index(&s, adept, "Untap two");
    let go = |s: &GameState, t: &[ObjectId]| {
        let t = t.iter().map(|id| Target::Object(*id)).collect();
        activate(s, P0, adept, i, t, Payment::from_pool())
    };
    assert!(go(&s, &two[..1]).is_err(), "two");
    assert!(go(&s, &[two[0], adept]).is_err(), "other");
    let s = settle(&go(&s, &two).unwrap());
    assert!(!tapped(&s, two[0]) && !tapped(&s, two[1]));
    let s = settle(&cast_named(&s, P0, "Untap It", on(adept)).unwrap());
    assert!(!tapped(&s, adept));
    assert!(go(&s, &two).is_err(), "once each turn");
}

/// Renari: Dragon spells and artifact spells at instant speed, others not.
#[test]
fn renari_gives_flash() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RENARI_MERCHANT_OF_MARVELS])
        .hand(P0, &[SOL_RING])
        .mana(P0, ManaType::Colorless, 1)
        .card_in_hand(P0, creature_of("Wyrm", &["Dragon"], 2, 2))
        .card_in_hand(P0, creature_of("Cub", &["Bear"], 2, 2))
        .build();
    let s = act(&s, GameAction::pass(P1));
    assert!(cast_named(&s, P0, "Wyrm", vec![]).is_ok());
    assert!(cast_named(&s, P0, "Sol Ring", vec![]).is_ok());
    assert!(cast_named(&s, P0, "Cub", vec![]).is_err());
}

/// Sailors' Bane and Candlekeep Inspiration count the instants, sorceries
/// and Adventure cards you own in exile and in your graveyard, each once.
#[test]
fn cards_in_exile_and_graveyard_counted() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SAILORS_BANE, CANDLEKEEP_INSPIRATION])
        .graveyard(P0, &[LIGHTNING_BOLT, HILL_GIANT, SEA_HAG_AQUATIC_INGRESS])
        .exile(P0, &[LIGHTNING_BOLT, YOUNG_BLUE_DRAGON_SAND_AUGURY, FOREST])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .exile(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bane = s.find_in_hand(P0, &SAILORS_BANE).unwrap();
    assert!(
        cast_from(&s, P0, bane, vec![], Payment::from_pool()).is_ok(),
        "{{4}} less"
    );
    let mut four = s.clone();
    four.player_mut(P0).mana_pool = ManaPool::default();
    let four = Scenario::new().mana(P0, ManaType::Blue, 4).add_to(&four);
    assert!(cast_from(&four, P0, bane, vec![], Payment::from_pool()).is_err());
    let s = play(&s, P0, &CANDLEKEEP_INSPIRATION, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &SAVANNAH_LIONS)), (4, 4), "not itself");
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (4, 4));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
    let mut more = s.clone();
    let hag = more
        .find_in_graveyard(P0, &SEA_HAG_AQUATIC_INGRESS)
        .unwrap();
    more = Scenario::new()
        .card_in_hand(
            P0,
            free_instant(
                "Bury It",
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Bottom,
                },
            ),
        )
        .add_to(&more);
    let more = play_named(&more, P0, "Bury It", on(hag));
    assert_eq!(
        pt(&more, bf(&more, P0, &SAVANNAH_LIONS)),
        (4, 4),
        "X is fixed"
    );
    let next = advance_until(&Scenario::new().unknown_library(P1, 5).add_to(&more), |s| {
        s.turn.number == 2 && s.priority.is_some()
    });
    assert_eq!(pt(&next, bf(&next, P0, &SAVANNAH_LIONS)), (2, 1));
}

/// Sapphire Dragon scries as it attacks and as it blocks; Psionic Pulse
/// counters only a noncreature spell.
#[test]
fn sapphire_dragon() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SAPPHIRE_DRAGON_PSIONIC_PULSE])
        .unknown_library(P0, 5)
        .build();
    let dragon = bf(&s, P0, &SAPPHIRE_DRAGON_PSIONIC_PULSE);
    let s = resolve_top(&attack(&s, P0, &[dragon], P1));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[SAPPHIRE_DRAGON_PSIONIC_PULSE])
        .unknown_library(P1, 5)
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let dragon = bf(&s, P1, &SAPPHIRE_DRAGON_PSIONIC_PULSE);
    let s = to_declare_blockers(&attack(&s, P0, &[lions], P1));
    let s = resolve_top(&block(&s, P1, dragon, lions));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P1, .. })
    ));
    let s = main_phase()
        .hand(
            P0,
            &[SAPPHIRE_DRAGON_PSIONIC_PULSE, SOL_RING, GRIZZLY_BEARS],
        )
        .build();
    let pulse = s.find_in_hand(P0, &SAPPHIRE_DRAGON_PSIONIC_PULSE).unwrap();
    let counter = |card: &OracleId| {
        let mut s = cast(&s, P0, card, vec![], Payment::from_pool());
        // Under it, the counterspell is cast by the same player.
        let spell = spell_at(&s, 0);
        s.priority = Some(P0);
        cast_adventure(&s, P0, pulse, on(spell), Payment::from_pool())
    };
    assert!(counter(&GRIZZLY_BEARS).is_err());
    let s = settle(&counter(&SOL_RING).unwrap());
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
}

/// Sea Hag: -4/-0 for the opponents' creatures there as it resolves;
/// Aquatic Ingress: up to two creatures.
#[test]
fn sea_hag() {
    let s = main_phase()
        .hand(P0, &[SEA_HAG_AQUATIC_INGRESS])
        .battlefield(P0, &[SAVANNAH_LIONS, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (lions, bears, giant) = (
        bf(&s, P0, &SAVANNAH_LIONS),
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P1, &HILL_GIANT),
    );
    let hag = settle(&play(&s, P0, &SEA_HAG_AQUATIC_INGRESS, vec![]));
    assert_eq!(pt(&hag, giant), (-1, 3));
    assert_eq!(pt(&hag, lions), (2, 1));
    let card = s.find_in_hand(P0, &SEA_HAG_AQUATIC_INGRESS).unwrap();
    let both = vec![Target::Object(lions), Target::Object(bears)];
    let s = resolve_top(&cast_adventure(&s, P0, card, both, Payment::from_pool()).unwrap());
    assert_eq!((pt(&s, lions), pt(&s, bears)), ((3, 1), (3, 2)));
    let s = to_declare_attackers(&s);
    let s = to_declare_blockers(&attack(&s, P0, &[lions, bears], P1));
    assert!(try_declare_blocks(&s, P1, &[(giant, lions)]).is_err());
    exiled(&s, &SEA_HAG_AQUATIC_INGRESS);
}

/// Sword Coast Serpent can't be blocked once you've cast a noncreature spell
/// this turn (its own Adventure included).
#[test]
fn sword_coast_serpent() {
    let s = main_phase()
        .battlefield(P0, &[SWORD_COAST_SERPENT_CAPSIZING_WAVE])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[SWORD_COAST_SERPENT_CAPSIZING_WAVE])
        .card_in_hand(P0, creature_of("Cub", &["Bear"], 2, 2))
        .build();
    let serpent = bf(&s, P0, &SWORD_COAST_SERPENT_CAPSIZING_WAVE);
    let giant = bf(&s, P1, &HILL_GIANT);
    let blocked = |s: &GameState| {
        let s = to_declare_blockers(&attack(&to_declare_attackers(s), P0, &[serpent], P1));
        try_declare_blocks(&s, P1, &[(giant, serpent)]).is_ok()
    };
    assert!(blocked(&play_named(&s, P0, "Cub", vec![])));
    let card = s
        .find_in_hand(P0, &SWORD_COAST_SERPENT_CAPSIZING_WAVE)
        .unwrap();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_adventure(&s, P0, card, on(bears), Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(!blocked(&s));
}

/// Vhal: {C} for each point of toughness, for anything but casting a spell
/// from hand: a spell from exile and an ability are fine.
#[test]
fn vhal_makes_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[VHAL_CANDLEKEEP_RESEARCHER, DRAGONBORN_LOOTER])
        .counters(
            P0,
            &VHAL_CANDLEKEEP_RESEARCHER,
            CounterKind::PlusOnePlusOne,
            2,
        )
        .hand(P0, &[SOL_RING])
        .mana(P0, ManaType::Blue, 0)
        .unknown_library(P0, 5)
        .build();
    let vhal = bf(&s, P0, &VHAL_CANDLEKEEP_RESEARCHER);
    let i = s
        .abilities_of(vhal)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate(&s, P0, vhal, i, vec![], Payment::default()).unwrap();
    assert!(s.stack.is_empty(), "a mana ability");
    assert_eq!(s.player(P0).mana_pool.total(), 5);
    let ring = s.find_in_hand(P0, &SOL_RING).unwrap();
    assert!(cast_from(&s, P0, ring, vec![], Payment::from_pool()).is_err());
    let s = settle(&use_ability(&s, P0, &DRAGONBORN_LOOTER, "Draw a card", vec![]).unwrap());
    assert_eq!(s.player(P0).mana_pool.total(), 4);
    let discard = s.player(P0).hand.iter().copied().find(|c| *c != ring);
    let s = choose(&s, P0, vec![discard.unwrap()]);
    assert_eq!(hand(&s, P0), 1, "drew, then discarded");
}

/// Winter Eladrin returns up to one other creature; Dragonborn Looter,
/// Pseudodragon Familiar and Tymora's Invoker do what they say.
#[test]
fn small_creatures() {
    let s = main_phase()
        .hand(P0, &[WINTER_ELADRIN])
        .battlefield(P0, &[PSEUDODRAGON_FAMILIAR, TYMORAS_INVOKER])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let fly = use_ability(&s, P0, &PSEUDODRAGON_FAMILIAR, "gains flying", on(giant));
    assert!(resolve_top(&fly.unwrap()).has_keyword(giant, Keyword::Flying));
    let two = use_ability(&s, P0, &TYMORAS_INVOKER, "Draw two", vec![]).unwrap();
    assert_eq!(hand(&resolve_top(&two), P0), 3);
    let s = play(&s, P0, &WINTER_ELADRIN, vec![]);
    assert!(refuses_targets(&s, P0, on(bf(&s, P0, &WINTER_ELADRIN))));
    let s = resolve_top(&choose_targets(&s, P0, on(giant)));
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

/// Young Blue Dragon: Sand Augury scries, then draws; then the Dragon is
/// cast from exile.
#[test]
fn young_blue_dragon() {
    let s = main_phase()
        .library(P0, &[FOREST, ISLAND])
        .hand(P0, &[YOUNG_BLUE_DRAGON_SAND_AUGURY])
        .build();
    let card = s.find_in_hand(P0, &YOUNG_BLUE_DRAGON_SAND_AUGURY).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(hand(&s, P0), 1);
    let card = exiled(&s, &YOUNG_BLUE_DRAGON_SAND_AUGURY);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &YOUNG_BLUE_DRAGON_SAND_AUGURY)
            .is_some()
    );
}

// ----- Spells ---------------------------------------------------------------

#[test]
fn blur_returns_it_and_draws() {
    let s = main_phase()
        .hand(P0, &[BLUR])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &BLUR,
            on(bf(&s, P1, &HILL_GIANT)),
            Payment::from_pool()
        )
        .is_err()
    );
    let s = play(&s, P0, &BLUR, on(bears));
    assert_ne!(bf(&s, P0, &GRIZZLY_BEARS), bears);
    assert_eq!(hand(&s, P0), 1);
}

/// Cone of Cold's three rows: tapped; and not untapping; and what enters
/// until your next turn enters tapped (without missing an untap step).
#[test]
fn cone_of_cold() {
    let s = main_phase()
        .hand(P0, &[CONE_OF_COLD])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .card_in_hand(P1, creature_of("Cub", &["Bear"], 2, 2))
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let run = |n| {
        let s = play(&rig(&s, n), P0, &CONE_OF_COLD, vec![]);
        assert!(tapped(&s, bears) && !tapped(&s, bf(&s, P0, &SAVANNAH_LIONS)));
        let s = advance_until(&s, |s| {
            s.turn.number == 4 && s.turn.step == Step::PrecombatMain && s.priority == Some(P1)
        });
        let cub = play_named(&s, P1, "Cub", vec![]);
        let enters_tapped = tapped(&cub, the(&cub, P1, "Cub"));
        assert_eq!(tapped(&s, bears), tapped(&s, giant), "tapped before, too");
        (tapped(&s, bears), enters_tapped)
    };
    assert_eq!(run(9), (false, false));
    assert_eq!(run(10), (true, false));
    assert_eq!(run(19), (true, false));
    assert_eq!(run(20), (true, true));
}

#[test]
fn draconic_lore_costs_less_with_a_dragon() {
    let s = |bf: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[DRACONIC_LORE])
            .battlefield(P0, bf)
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Blue, 4)
            .build()
    };
    let without = s(&[SAVANNAH_LIONS]);
    assert!(try_cast(&without, P0, &DRACONIC_LORE, vec![], Payment::from_pool()).is_err());
    let with = play(&s(&[DRAGONBORN_LOOTER]), P0, &DRACONIC_LORE, vec![]);
    assert_eq!(hand(&with, P0), 3);
}

/// Elminster's Simulacrum copies an opponent's creature (or none); Irenicus's
/// Vile Duplication yours, flying and not legendary.
#[test]
fn token_copies() {
    let s = main_phase()
        .hand(P0, &[ELMINSTERS_SIMULACRUM, IRENICUSS_VILE_DUPLICATION])
        .battlefield(P0, &[ZELLIX_SANITY_FLAYER])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let zellix = bf(&s, P0, &ZELLIX_SANITY_FLAYER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let pay = Payment::from_pool;
    assert!(try_cast(&s, P0, &ELMINSTERS_SIMULACRUM, on(zellix), pay()).is_err());
    assert!(try_cast(&s, P0, &ELMINSTERS_SIMULACRUM, vec![], pay()).is_ok());
    assert!(try_cast(&s, P0, &IRENICUSS_VILE_DUPLICATION, on(giant), pay()).is_err());
    let s = play(&s, P0, &ELMINSTERS_SIMULACRUM, on(giant));
    assert_eq!(pt(&s, bf(&s, P0, &HILL_GIANT)), (3, 3));
    let s = play(&s, P0, &IRENICUSS_VILE_DUPLICATION, on(zellix));
    let both = s.find_all_on_battlefield(P0, &ZELLIX_SANITY_FLAYER);
    assert_eq!(both.len(), 2, "no legend rule: {:?}", s.pending);
    let token = both.into_iter().find(|id| *id != zellix).unwrap();
    let c = s.characteristics(token).unwrap();
    assert!(!c.supertypes.contains(&Supertype::Legendary));
    assert!(s.has_keyword(token, Keyword::Flying));
    assert!(!s.has_keyword(zellix, Keyword::Flying));
}

/// Modify Memory: two creatures with different controllers change sides; you
/// draw only if you end up with neither (608.2c), which takes two opponents:
/// with a creature that left, or can't be targeted any more, who controls it
/// isn't known, so nothing is drawn (608.2b).
#[test]
fn modify_memory() {
    let s = main_phase()
        .hand(P0, &[MODIFY_MEMORY])
        .card_in_hand(P0, vindicate())
        .battlefield(P0, &[SAVANNAH_LIONS, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (lions, bears, giant) = (
        bf(&s, P0, &SAVANNAH_LIONS),
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P1, &HILL_GIANT),
    );
    let two = |a, b| vec![Target::Object(a), Target::Object(b)];
    let go = |t| try_cast(&s, P0, &MODIFY_MEMORY, t, Payment::from_pool());
    assert!(go(two(lions, bears)).is_err(), "different players");
    let cast = go(two(lions, giant)).unwrap();
    let done = resolve_top(&cast);
    assert_eq!(bf(&done, P0, &HILL_GIANT), giant);
    assert_eq!(bf(&done, P1, &SAVANNAH_LIONS), lions);
    assert_eq!(hand(&done, P0), 1, "you control the Giant");
    // Yours is gone: no exchange (701.12b).
    let gone = settle(&cast_named(&cast, P0, "Vindicate It", on(lions)).unwrap());
    assert_eq!(bf(&gone, P1, &HILL_GIANT), giant);
    assert_eq!(hand(&gone, P0), 0);
    // Theirs is gone.
    let gone = settle(&cast_named(&cast, P0, "Vindicate It", on(giant)).unwrap());
    assert_eq!(hand(&gone, P0), 0);
    // Yours can't be targeted any more: you still control it.
    let mut safe = cast.clone();
    let shroud = Ability::Keyword(Keyword::Shroud);
    std::sync::Arc::make_mut(&mut safe.object_mut(lions).unwrap().card)
        .abilities
        .push(shroud);
    let safe = settle(&safe);
    assert_eq!(bf(&safe, P1, &HILL_GIANT), giant);
    assert_eq!(hand(&safe, P0), 1, "only the other spell");
}

/// Gale's Redirection: the die plus the spell's mana value; 1-14 you pay,
/// with mana of any type as any color, 15 or more it's free; for as long as
/// it's exiled, at its own timing (601.3).
#[test]
fn gales_redirection() {
    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .hand(P0, &[GALES_REDIRECTION])
        .hand(P1, &[HILL_GIANT])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 5)
        .mana(P1, ManaType::Red, 4)
        .build();
    let s = cast(&s, P1, &HILL_GIANT, vec![], Payment::from_pool());
    let giant = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &GALES_REDIRECTION, on(giant), Payment::from_pool());
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let run = |n| {
        let s = resolve_top(&rig(&s, n));
        assert!(s.stack.is_empty());
        let card = exiled(&s, &HILL_GIANT);
        let now = cast_from(&s, P0, card, vec![], free());
        assert!(now.is_err(), "a creature card, on their turn");
        let s = advance_until(&s, |s| {
            s.turn.number == 5 && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
        });
        (
            cast_from(&s, P0, card, vec![], Payment::tap(&islands)).is_ok(),
            cast_from(&s, P0, card, vec![], free()).is_ok(),
        )
    };
    let paid = run(10);
    assert_eq!(paid, (true, false), "10 + 4 = 14, red from Islands");
    assert!(run(11).1, "11 + 4 = 15: free");
}

/// Psionic Ritual: copied for each Horror tapped; each copy casts its own
/// card's copy free; the card is exiled, not put into the graveyard.
#[test]
fn psionic_ritual() {
    let s = main_phase()
        .hand(P0, &[PSIONIC_RITUAL])
        .battlefield(P0, &[ZELLIX_SANITY_FLAYER, SAVANNAH_LIONS])
        .graveyard(P0, &[HILL_GIANT])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .card_in_graveyard(P0, free_sorcery("Salve", vec![], Effect::gain_life(3)))
        .build();
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let salve = *s.player(P0).graveyard.last().unwrap();
    let pay = |tap: ObjectId| Payment {
        additional: vec![
            AdditionalCost::Replicate {
                instance: 0,
                times: 1,
            },
            AdditionalCost::Tap(vec![tap]),
        ],
        ..Payment::from_pool()
    };
    let go = |t, p| try_cast(&s, P0, &PSIONIC_RITUAL, on(t), p);
    assert!(go(giant, Payment::from_pool()).is_err());
    assert!(go(bolt, pay(bf(&s, P0, &SAVANNAH_LIONS))).is_err());
    let zellix = bf(&s, P0, &ZELLIX_SANITY_FLAYER);
    let s = go(bolt, pay(zellix)).unwrap();
    assert!(tapped(&s, zellix));
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, on(salve));
    // The copy: Salve's copy, cast free.
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice { player: P0, .. }) = &s.pending else {
        panic!("{:?}", s.pending)
    };
    let copy_of = |s: &GameState, name: &str| {
        s.objects
            .values()
            .find(|o| o.is_copy && o.card.name == name && o.zone != Zone::Stack)
            .unwrap()
            .id
    };
    let s = cast_from(&s, P0, copy_of(&s, "Salve"), vec![], free()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    let s = resolve_top(&s);
    let s2 = cast_from(
        &s,
        P0,
        copy_of(&s, "Lightning Bolt"),
        vec![Target::Player(P1)],
        free(),
    )
    .unwrap();
    let s2 = settle(&s2);
    assert_eq!(s2.player(P1).life, 17);
    exiled(&s2, &PSIONIC_RITUAL);
    exiled(&s2, &LIGHTNING_BOLT);
    assert_eq!(s2.player(P0).graveyard.len(), 1, "the Giant");
    // Or don't cast it.
    let s = settle(&option(&s, P0, 0));
    assert_eq!(s.player(P1).life, 20);
    exiled(&s, &PSIONIC_RITUAL);
}

// ----- Artifacts and enchantments --------------------------------------------

/// Artificer Class: only the first artifact spell each turn costs less; level
/// 2 finds an artifact card; level 3 copies one each end step.
#[test]
fn artificer_class() {
    let one =
        |name: &str| CardDefinition::artifact(OracleId::new(format!("t-{name}")), name, "{1}");
    let s = Scenario::new()
        .battlefield(P0, &[ARTIFICER_CLASS])
        .card_in_hand(P0, one("First"))
        .card_in_hand(P0, one("Second"))
        .build();
    let s = play_named(&s, P0, "First", vec![]);
    assert!(cast_named(&s, P0, "Second", vec![]).is_err());
    let s = plenty(Scenario::new(), P0)
        .library(P0, &[FOREST, ISLAND, SOL_RING, SWAMP])
        .battlefield(P0, &[ARTIFICER_CLASS])
        .battlefield(P1, &[SOL_RING])
        .build();
    let class = bf(&s, P0, &ARTIFICER_CLASS);
    let i = ability_index(&s, class, "Level 2");
    let s = settle(&activate(&s, P0, class, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert_eq!(hand(&s, P0), 1);
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(
        s.player(P0).library[0],
        find_in_library(&s, P0, &SWAMP).unwrap()
    );
    let i = ability_index(&s, class, "Level 3");
    let s = settle(&activate(&s, P0, class, i, vec![], Payment::from_pool()).unwrap());
    let s = play(&s, P0, &SOL_RING, vec![]);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.pending.is_some());
    assert!(refuses_targets(&s, P0, on(bf(&s, P1, &SOL_RING))));
    let s = settle(&choose_targets(&s, P0, on(bf(&s, P0, &SOL_RING))));
    assert_eq!(s.find_all_on_battlefield(P0, &SOL_RING).len(), 2);
}

/// Endless Evil: a 1/1 copy each upkeep; it comes back only if the creature
/// that died was a Horror as it last existed (603.10a).
#[test]
fn endless_evil() {
    let run = |host: CardDefinition| {
        let id = host.name.clone();
        let s = Scenario::new()
            .permanent(P0, host)
            .hand(P0, &[ENDLESS_EVIL])
            .mana(P0, ManaType::Blue, 3)
            .card_in_hand(P0, vindicate())
            .unknown_library(P0, 9)
            .unknown_library(P1, 9)
            .build();
        let host = the(&s, P0, &id);
        let s = play(&s, P0, &ENDLESS_EVIL, on(host));
        let s = settle(&to_upkeep_trigger(&advance_until(&s, |s| {
            s.turn.number == 3 && s.turn.step == Step::Upkeep && s.priority.is_some()
        })));
        let both = all_named(&s, P0, &id);
        assert_eq!(both.len(), 2);
        let token = both.into_iter().find(|t| *t != host).unwrap();
        assert_eq!(pt(&s, token), (1, 1));
        assert_eq!(pt(&s, host), (3, 4));
        let s = settle(&cast_named(&s, P0, "Vindicate It", on(host)).unwrap());
        assert!(s.find_on_battlefield(P0, &ENDLESS_EVIL).is_none());
        s.find_in_hand(P0, &ENDLESS_EVIL).is_some()
    };
    assert!(run(creature_of("Lurker", &["Horror"], 3, 4)));
    assert!(!run(creature_of("Cub", &["Bear"], 3, 4)));
}

/// Goggles of Night scries, then draws; Mystery Key is sacrificed for three
/// cards, or nothing if it's gone; Robe of the Archmagi draws the damage.
#[test]
fn equipment_that_connects() {
    let armed = |equipment: OracleId| {
        let s = main_phase()
            .battlefield(P0, &[HILL_GIANT])
            .attached(P0, &equipment, P0, &HILL_GIANT)
            .card_in_hand(P0, vindicate())
            .build();
        let giant = bf(&s, P0, &HILL_GIANT);
        hit_unblocked(&s, giant)
    };
    let s = resolve_top(&armed(GOGGLES_OF_NIGHT));
    assert!(s.pending.is_some(), "scry 1 first");
    assert_eq!(hand(&s, P0), 1);
    assert_eq!(hand(&keep_all(&s), P0), 2);
    let hit = armed(MYSTERY_KEY);
    let s = resolve_top(&hit);
    assert!(s.find_in_graveyard(P0, &MYSTERY_KEY).is_some());
    assert_eq!(hand(&s, P0), 4);
    let key = bf(&hit, P0, &MYSTERY_KEY);
    let gone = settle(&cast_named(&hit, P0, "Vindicate It", on(key)).unwrap());
    assert_eq!(hand(&gone, P0), 0, "nothing was sacrificed");
    let s = resolve_top(&armed(ROBE_OF_THE_ARCHMAGI));
    assert_eq!(hand(&s, P0), 4, "three damage");
}

/// Robe of the Archmagi: {1} for a Shaman, Warlock or Wizard, {4} for any
/// other.
#[test]
fn robe_of_the_archmagi_equip_costs() {
    let cost = |types: &[&str], mana| {
        let s = Scenario::new()
            .battlefield(P0, &[ROBE_OF_THE_ARCHMAGI])
            .permanent(P0, creature_of("Host", types, 1, 1))
            .mana(P0, ManaType::Colorless, mana)
            .build();
        let robe = bf(&s, P0, &ROBE_OF_THE_ARCHMAGI);
        let host = the(&s, P0, "Host");
        (0..s.abilities_of(robe).len())
            .any(|i| activate(&s, P0, robe, i, on(host), Payment::from_pool()).is_ok())
    };
    for t in ["Shaman", "Warlock", "Wizard"] {
        assert!(cost(&[t], 1), "{t}");
    }
    assert!(!cost(&["Bear"], 3));
    assert!(cost(&["Bear"], 4));
}

/// Stunning Strike: taps the creature and takes it out of combat; it stays
/// tapped unless it's legendary.
#[test]
fn stunning_strike() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::DeclareAttackers)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .battlefield(P0, &[ZELLIX_SANITY_FLAYER, HILL_GIANT])
        .hand(P1, &[STUNNING_STRIKE, STUNNING_STRIKE])
        .battlefield(P1, &[ISLAND; 6])
        .build();
    let zellix = bf(&s, P0, &ZELLIX_SANITY_FLAYER);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = attack(&s, P0, &[zellix, giant], P1);
    let islands = s.find_all_on_battlefield(P1, &ISLAND);
    let mut s = s;
    for (at, lands) in [(zellix, &islands[..3]), (giant, &islands[3..])] {
        s = act(&s, GameAction::pass(P0));
        s = settle(&cast(&s, P1, &STUNNING_STRIKE, on(at), Payment::tap(lands)));
    }
    assert!(tapped(&s, giant) && tapped(&s, zellix));
    let s = advance_until(&s, |s| s.turn.number == 4 && s.priority.is_some());
    assert_eq!(s.player(P1).life, 20, "neither was attacking");
    let s = advance_until(&s, |s| s.turn.number == 5 && s.priority.is_some());
    assert!(tapped(&s, giant));
    assert!(!tapped(&s, zellix), "legendary");
}

/// Lapis Orb of Dragonkind: the scry comes with the mana, as you cast a
/// Dragon creature spell, not for another spell.
#[test]
fn lapis_orb() {
    let one = |name: &str, kind: &str| {
        CardDefinition::creature(
            OracleId::new(format!("test-{name}")),
            name,
            "{U}",
            &[kind],
            2,
            2,
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[LAPIS_ORB_OF_DRAGONKIND])
        .card_in_hand(P0, one("Wyrm", "Dragon"))
        .card_in_hand(P0, one("Cub", "Bear"))
        .unknown_library(P0, 5)
        .build();
    let orb = bf(&s, P0, &LAPIS_ORB_OF_DRAGONKIND);
    let s = activate(&s, P0, orb, 0, vec![], Payment::default()).unwrap();
    assert_eq!(cast_named(&s, P0, "Cub", vec![]).unwrap().stack.len(), 1);
    let s = cast_named(&s, P0, "Wyrm", vec![]).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

// ----- Cards with mechanics of their own ----------------------------------

/// Ancient Silver Dragon draws the d20's result; no maximum hand size for
/// good, even without it.
#[test]
fn ancient_silver_dragon() {
    let s = main_phase()
        .battlefield(P0, &[ANCIENT_SILVER_DRAGON])
        .card_in_hand(P0, vindicate())
        .build();
    let dragon = bf(&s, P0, &ANCIENT_SILVER_DRAGON);
    let s = resolve_top(&rig(&hit_unblocked(&s, dragon), 13));
    assert_eq!(hand(&s, P0), 14);
    let s = settle(&cast_named(&s, P0, "Vindicate It", on(dragon)).unwrap());
    let s = advance_until(&s, |s| s.turn.number == 4 && s.priority.is_some());
    assert_eq!(hand(&s, P0), 13, "none discarded");
}

/// Grell Philosopher: each Horror you control has the artifact's activated
/// abilities (keywords that are ones too) until end of turn, and blue pays
/// for them alone as any color; again each upkeep.
#[test]
fn grell_philosopher() {
    let ability = |cost: &str, n| {
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse(cost).unwrap())],
            vec![],
            Effect::gain_life(n),
        )
        .with_text("gains life")
    };
    let gizmo = CardDefinition::artifact(OracleId::new("test-gizmo"), "Gizmo", "{1}")
        .with_ability(ability("{R}{G}", 5))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        }));
    let s = Scenario::new()
        .hand(P0, &[GRELL_PHILOSOPHER])
        .permanent(
            P0,
            creature_of("Lurker", &["Horror"], 3, 4).with_ability(ability("{R}", 1)),
        )
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING])
        .permanent(P1, gizmo)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .mana(P0, ManaType::Blue, 7)
        .build();
    let gizmo = the(&s, P1, "Gizmo");
    let lurker = the(&s, P0, "Lurker");
    let s = play(&s, P0, &GRELL_PHILOSOPHER, vec![]);
    let grell = bf(&s, P0, &GRELL_PHILOSOPHER);
    assert!(refuses_targets(&s, P0, on(bf(&s, P0, &SOL_RING))));
    let s = settle(&choose_targets(&s, P0, on(gizmo)));
    assert_eq!(s.abilities_of(bf(&s, P0, &GRIZZLY_BEARS)).len(), 0);
    let go = |s: &GameState, id, i| activate(s, P0, id, i, vec![], Payment::from_pool());
    assert!(go(&s, lurker, 0).is_err(), "its own ability costs red");
    let n = s.abilities_of(lurker).len();
    assert_eq!(n, 2, "not the static ability");
    let s = resolve_top(&go(&s, lurker, 1).unwrap());
    let last = s.abilities_of(grell).len() - 1;
    let s = resolve_top(&go(&s, grell, last).unwrap());
    assert_eq!(s.player(P0).life, 30);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!(s.abilities_of(lurker).len(), 1, "until end of turn");
    let s = advance_until(&s, |s| s.turn.number == 3 && s.pending.is_some());
    assert_eq!(s.turn.step, Step::Upkeep);
}

/// Illithid Harvester turns tapped nontoken creatures face down as 2/2
/// Horrors; Plant Tadpoles taps exactly X, which stay tapped a turn.
#[test]
fn illithid_harvester() {
    let s = main_phase()
        .hand(P0, &[ILLITHID_HARVESTER_PLANT_TADPOLES])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let (lions, bears, giant) = (
        bf(&s, P0, &SAVANNAH_LIONS),
        bf(&s, P1, &GRIZZLY_BEARS),
        bf(&s, P1, &HILL_GIANT),
    );
    let card = s
        .find_in_hand(P0, &ILLITHID_HARVESTER_PLANT_TADPOLES)
        .unwrap();
    let tadpoles = |x, targets: &[ObjectId]| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets.iter().map(|t| Target::Object(*t)).collect())
                .payment(Payment::from_pool())
                .x(x)
                .adventure(true)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(tadpoles(3, &[bears, giant]).is_err(), "X targets");
    let s = resolve_top(&tadpoles(2, &[bears, giant]).unwrap());
    let card = exiled(&s, &ILLITHID_HARVESTER_PLANT_TADPOLES);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(refuses_targets(&s, P0, on(lions)), "untapped");
    let s = settle(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bears), Target::Object(giant)],
    ));
    for id in [bears, giant] {
        let c = s.characteristics(id).unwrap();
        assert!(s.object(id).unwrap().face_down && c.name.is_empty());
        assert_eq!(c.subtypes, ["Horror"]);
        assert_eq!(pt(&s, id), (2, 2));
    }
    let s = advance_until(&s, |s| s.turn.number == 4 && s.priority.is_some());
    assert!(tapped(&s, bears), "it doesn't untap");
    let s = advance_until(&s, |s| s.turn.number == 6 && s.priority.is_some());
    assert!(!tapped(&s, bears) && s.object(bears).unwrap().face_down);
}

/// Volo's Journal notes a new creature type for each creature spell; Volo
/// draws that many, for a permanent you control named Volo's Journal.
#[test]
fn volo_and_his_journal() {
    let s = main_phase()
        .hand(P0, &[VOLO_ITINERANT_SCHOLAR])
        .battlefield(P0, &[SOL_RING])
        .card_in_hand(P0, creature_of("Scout", &["Elf", "Scout"], 1, 1))
        .card_in_hand(P0, creature_of("Elder", &["Elf"], 1, 1))
        .card_in_hand(P0, creature_of("Cub", &["Bear"], 1, 1))
        .build();
    let s = settle(&play(&s, P0, &VOLO_ITINERANT_SCHOLAR, vec![]));
    let journal = the(&s, P0, "Volo's Journal");
    let c = s.characteristics(journal).unwrap();
    assert_eq!(c.supertypes, [Supertype::Legendary]);
    assert_eq!(c.subtypes, ["Book"]);
    assert!(s.has_keyword(journal, Keyword::Hexproof));
    let s = resolve_top(&cast_named(&s, P0, "Scout", vec![]).unwrap());
    let s = settle(&name(&s, P0, "Elf"));
    let s = settle(&cast_named(&s, P0, "Elder", vec![]).unwrap());
    let s = settle(&cast_named(&s, P0, "Cub", vec![]).unwrap());
    assert_eq!(s.object(journal).unwrap().noted_types, ["Elf", "Bear"]);
    let s = advance_until(&s, |s| {
        s.turn.number == 5 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let s = plenty(Scenario::new(), P0).add_to(&s);
    let before = hand(&s, P0);
    let draw = |t| use_ability(&s, P0, &VOLO_ITINERANT_SCHOLAR, "Draw a card", on(t));
    assert!(draw(bf(&s, P0, &SOL_RING)).is_err());
    let s = resolve_top(&draw(journal).unwrap());
    assert_eq!(hand(&s, P0), before + 2);
}

/// Zellix: one Horror for each mill with a creature card, whoever mills, and
/// none for lands.
#[test]
fn zellix_makes_horrors() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ZELLIX_SANITY_FLAYER])
        .library(P1, &[GRIZZLY_BEARS, HILL_GIANT, FOREST, FOREST])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .build();
    let mill = |p| {
        let i = use_ability(
            &s,
            P0,
            &ZELLIX_SANITY_FLAYER,
            "mills three",
            vec![Target::Player(p)],
        );
        settle(&i.unwrap())
    };
    let s1 = mill(P1);
    assert_eq!(s1.player(P1).graveyard.len(), 3);
    let horrors = all_named(&s1, P0, "Horror");
    assert_eq!(horrors.len(), 1);
    assert_eq!(pt(&s1, horrors[0]), (1, 1));
    assert!(all_named(&mill(P0), P0, "Horror").is_empty());
}

#[test]
fn wizards_of_thay_cast_sorceries_cheaper_and_at_any_time() {
    let s = Scenario::new()
        .battlefield(P0, &[WIZARDS_OF_THAY, ISLAND, ISLAND])
        .hand(P0, &[DIVINATION, BEAR_CUB])
        .unknown_library(P0, 3)
        .active_player(P1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let lands = s.find_all_on_battlefield(P0, &ISLAND);
    let divination = s.find_in_hand(P0, &DIVINATION).unwrap();
    let s = cast_from(&s, P0, divination, vec![], Payment::tap(&lands)).unwrap();
    assert_eq!(hand(&resolve_top(&s), P0), 3);
}

#[test]
fn wizards_of_thay_leave_creature_spells_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[WIZARDS_OF_THAY])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(cast_from(&s, P0, cub, vec![], Payment::from_pool()).is_err());
    let mut s = s;
    s.turn.active_player = P1;
    s.player_mut(P0).mana_pool = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .build()
        .player(P0)
        .mana_pool
        .clone();
    assert!(cast_from(&s, P0, cub, vec![], Payment::from_pool()).is_err());
}
