//! Behaviour tests for the white Star Trek Commander (TRC) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Starfleet Crew: a 2/3 with no rules text.
#[test]
fn starfleet_crew_is_a_2_3() {
    let s = Scenario::new().battlefield(P0, &[STARFLEET_CREW]).build();
    let crew = s.find_on_battlefield(P0, &STARFLEET_CREW).unwrap();
    assert_eq!((s.power(crew), s.toughness(crew)), (Some(2), Some(3)));
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The player's permanents with this name, tokens and copies included.
fn all_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn hand_size(s: &GameState, player: PlayerId) -> usize {
    s.player(player).hand.len()
}

/// Passes priority until a decision about targets or a triggered ability on
/// the stack in this step of the active player's turn.
fn to_trigger(s: &GameState, player: PlayerId, step: Step) -> GameState {
    advance_until(s, |s| {
        s.turn.active_player == player
            && s.turn.step == step
            && (!s.stack.is_empty() || matches!(s.pending, Some(Decision::TriggerTargets { .. })))
    })
}

/// Passes priority until this step of `player`'s turn.
fn to_step(s: &GameState, player: PlayerId, step: Step) -> GameState {
    advance_until(s, |s| s.turn.active_player == player && s.turn.step == step)
}

fn try_targets(
    s: &GameState,
    player: PlayerId,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseTargets { player, targets },
        &ApplyFlags::NONE,
    )
}

/// A creature the store doesn't have, with these keywords.
fn creature_with(name: &str, power: i32, toughness: i32, keywords: &[Keyword]) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(name),
        name,
        "{1}{G}",
        &["Beast"],
        power,
        toughness,
    )
    .with_keywords(keywords)
}

fn station(s: &GameState, ship: ObjectId, creature: ObjectId) -> GameState {
    let i = s
        .abilities_of(ship)
        .iter()
        .position(|a| *a == Ability::station())
        .unwrap();
    resolve_top(&activate(s, P0, ship, i, vec![], tapping(&[creature])).unwrap())
}

/// Declares attackers, each with what it attacks.
fn attack_each(
    s: &GameState,
    player: PlayerId,
    attackers: &[(ObjectId, AttackTarget)],
) -> GameState {
    let attackers = attackers
        .iter()
        .map(|(attacker, target)| AttackDeclaration {
            attacker: *attacker,
            target: *target,
        })
        .collect();
    act(s, GameAction::declare_attackers(player, attackers).build())
}

/// Ambassador K'Ehleyr: "each player reveals the top card of their library,
/// then draws a card. For each nonland card revealed this way, put a +1/+1
/// counter on Ambassador K'Ehleyr." Either player's nonland card counts, and
/// each draws the card they revealed.
#[test]
fn ambassador_kehleyr_counts_the_nonland_cards_both_players_reveal() {
    let run = |mine: &OracleId, theirs: &OracleId, more: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[AMBASSADOR_KEHLEYR])
            .battlefield(P0, more)
            .library(P0, &[mine.clone(), PLAINS])
            .library(P1, &[theirs.clone(), PLAINS])
            .build();
        let s = resolve_top(&to_trigger(&s, P0, Step::BeginningOfCombat));
        assert!(s.find_in_hand(P0, mine).is_some());
        assert!(s.find_in_hand(P1, theirs).is_some());
        assert_eq!((hand_size(&s, P0), hand_size(&s, P1)), (1, 1));
        plus(&s, bf(&s, P0, &AMBASSADOR_KEHLEYR))
    };
    assert_eq!(run(&GRIZZLY_BEARS, &SHOCK, &[]), 2);
    assert_eq!(run(&GRIZZLY_BEARS, &ISLAND, &[]), 1);
    assert_eq!(run(&ISLAND, &SHOCK, &[]), 1);
    assert_eq!(run(&ISLAND, &ISLAND, &[]), 0);
    assert_eq!(run(&GRIZZLY_BEARS, &SHOCK, &[HARDENED_SCALES]), 3);
}

/// Ambassador K'Ehleyr: "At the beginning of combat on your turn", not on an
/// opponent's.
#[test]
fn ambassador_kehleyr_does_nothing_on_the_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AMBASSADOR_KEHLEYR])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = to_step(&s, P1, Step::BeginningOfCombat);
    assert!(s.stack.is_empty());
    assert!(s.has_keyword(bf(&s, P0, &AMBASSADOR_KEHLEYR), Keyword::Vigilance));
}

/// Balance of Terror: "I — Destroy up to one other target artifact or
/// enchantment."
#[test]
fn balance_of_terror_destroys_another_artifact_or_enchantment() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BALANCE_OF_TERROR])
        .battlefield(P1, &[MIND_STONE, GRIZZLY_BEARS])
        .build();
    let s = play(&s, P0, &BALANCE_OF_TERROR, vec![]);
    let saga = bf(&s, P0, &BALANCE_OF_TERROR);
    let stone = bf(&s, P1, &MIND_STONE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(try_targets(&s, P0, vec![obj(saga)]).is_err());
    assert!(try_targets(&s, P0, vec![obj(bears)]).is_err());
    // "Up to one": it may be none.
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(none.find_on_battlefield(P1, &MIND_STONE).is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(stone)]));
    assert!(s.find_in_graveyard(P1, &MIND_STONE).is_some());
    assert!(s.find_on_battlefield(P0, &BALANCE_OF_TERROR).is_some());
}

/// Balance of Terror: "II, III — Exile up to one other target permanent you
/// control. Return that card to the battlefield under its owner's control at
/// the beginning of the next end step."
#[test]
fn balance_of_terror_flickers_your_permanents_and_is_sacrificed_after_three() {
    let s = Scenario::new()
        .turn(2)
        .battlefield(P0, &[BALANCE_OF_TERROR, THRABEN_INSPECTOR, PLAINS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let inspector = bf(&s, P0, &THRABEN_INSPECTOR);
    let s = to_trigger(&s, P0, Step::PrecombatMain);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let saga = bf(&s, P0, &BALANCE_OF_TERROR);
    assert!(try_targets(&s, P0, vec![obj(bears)]).is_err());
    assert!(try_targets(&s, P0, vec![obj(saga)]).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(inspector)]));
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert!(s.find_on_battlefield(P0, &THRABEN_INSPECTOR).is_none());
    let s = resolve_stack(&to_trigger(&s, P0, Step::End));
    assert!(s.find_on_battlefield(P0, &THRABEN_INSPECTOR).is_some());
    assert_eq!(all_named(&s, P0, "Clue Token").len(), 1, "it entered");
    // Chapter III: a land too; then the Saga is sacrificed.
    let s = to_trigger(&s, P0, Step::PrecombatMain);
    let plains = bf(&s, P0, &PLAINS);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(plains)]));
    assert!(s.find_on_battlefield(P0, &PLAINS).is_none());
    assert!(s.find_in_graveyard(P0, &BALANCE_OF_TERROR).is_some());
    let s = resolve_stack(&to_trigger(&s, P0, Step::End));
    assert!(s.find_on_battlefield(P0, &PLAINS).is_some());
}

/// Balance of Terror: the exiled card returns "under its owner's control",
/// even one an opponent owns.
#[test]
fn balance_of_terror_returns_a_borrowed_creature_to_its_owner() {
    let s = plenty(Scenario::new().active_player(P1).turn(2), P1)
        .hand(P1, &[HARMLESS_OFFERING])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[BALANCE_OF_TERROR])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = give_away(&s, P1, bears);
    let s = to_trigger(&s, P0, Step::PrecombatMain);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    let s = resolve_stack(&to_trigger(&s, P0, Step::End));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Balance of Terror, ruling: "If a token is exiled this way, it will cease
/// to exist and won't return to the battlefield."
#[test]
fn balance_of_terror_does_not_return_a_token() {
    let s = plenty(
        Scenario::new().active_player(P1).step(Step::End).turn(2),
        P0,
    )
    .hand(P0, &[BORG_INCURSION])
    .battlefield(P0, &[BALANCE_OF_TERROR])
    .unknown_library(P0, 5)
    .unknown_library(P1, 5)
    .build();
    let s = act(&s, GameAction::pass(P1));
    let s = option(&play(&s, P0, &BORG_INCURSION, vec![]), P0, 0);
    let borg = all_named(&s, P0, "Borg Token")[0];
    let s = to_trigger(&s, P0, Step::PrecombatMain);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(borg)]));
    assert_eq!(all_named(&s, P0, "Borg Token").len(), 1);
    let s = resolve_stack(&to_trigger(&s, P0, Step::End));
    assert_eq!(all_named(&s, P0, "Borg Token").len(), 1);
}

/// Beverly Crusher: "Whenever you draw your second card each turn, put a
/// +1/+1 counter on each of up to three target creatures."
#[test]
fn beverly_crusher_puts_counters_on_up_to_three_creatures() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DIVINATION, DIVINATION])
        .battlefield(
            P0,
            &[BEVERLY_CRUSHER_SHIPS_DOCTOR, GRIZZLY_BEARS, MIND_STONE],
        )
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .unknown_library(P0, 9)
        .build();
    let s = play(&s, P0, &DIVINATION, vec![]);
    let crusher = bf(&s, P0, &BEVERLY_CRUSHER_SHIPS_DOCTOR);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let stone = bf(&s, P0, &MIND_STONE);
    let four = vec![obj(crusher), obj(bears), obj(giant), obj(angel)];
    assert!(try_targets(&s, P0, four).is_err());
    assert!(try_targets(&s, P0, vec![obj(bears), obj(bears)]).is_err());
    assert!(try_targets(&s, P0, vec![obj(stone)]).is_err());
    assert!(try_targets(&s, P0, vec![]).is_ok());
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![obj(crusher), obj(bears), obj(giant)],
    ));
    let counters = [crusher, bears, giant, angel].map(|id| plus(&s, id));
    assert_eq!(counters, [1, 1, 1, 0]);
    // The third and fourth cards of the turn aren't the second.
    let s = play(&s, P0, &DIVINATION, vec![]);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Borg Incursion: "Create two 1/1 colorless Borg artifact creature tokens,
/// then artifact creatures you control gain protection from the color of
/// your choice until end of turn."
#[test]
fn borg_incursion_protects_your_artifact_creatures_the_tokens_included() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[BORG_INCURSION, MEMNITE])
        .hand(P1, &[SHOCK])
        .battlefield(P0, &[ORNITHOPTER, GRIZZLY_BEARS, MIND_STONE])
        .battlefield(P1, &[DARKSTEEL_MYR])
        .unknown_library(P1, 3)
        .build();
    let s = play(&s, P0, &BORG_INCURSION, vec![]);
    let borgs = all_named(&s, P0, "Borg Token");
    assert_eq!(borgs.len(), 2, "made before the color is chosen");
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = option(&s, P0, red);
    assert_eq!(pt(&s, borgs[0]), (1, 1));
    // An artifact creature that arrives later gains nothing (611.2c).
    let s = play(&s, P0, &MEMNITE, vec![]);
    let s = act(&s, GameAction::pass(P0));
    let shock = |id: ObjectId| try_cast(&s, P1, &SHOCK, vec![obj(id)], Payment::from_pool());
    assert!(shock(borgs[0]).is_err());
    assert!(shock(borgs[1]).is_err());
    assert!(shock(bf(&s, P0, &ORNITHOPTER)).is_err());
    assert!(shock(bf(&s, P0, &GRIZZLY_BEARS)).is_ok());
    assert!(shock(bf(&s, P0, &MEMNITE)).is_ok());
    assert!(shock(bf(&s, P1, &DARKSTEEL_MYR)).is_ok());
    let s = to_step(&s, P1, Step::Upkeep);
    let protected = |id| {
        s.abilities_of(id)
            .iter()
            .any(|a| matches!(a, Ability::ProtectionFrom(_)))
    };
    assert!(!protected(borgs[0]));
}

/// Dr. Pulaski: "Whenever you draw your second card each turn, you gain 4
/// life", once a turn, and only for her controller's draws.
#[test]
fn dr_pulaski_gains_four_life_on_your_second_draw() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[VISION_SKEINS, DIVINATION])
        .battlefield(P0, &[DR_PULASKI_CYNICAL_CLINICIAN])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = resolve_stack(&play(&s, P0, &VISION_SKEINS, vec![]));
    assert_eq!((s.players[0].life, s.players[1].life), (24, 20));
    let s = resolve_stack(&play(&s, P0, &DIVINATION, vec![]));
    assert_eq!(s.players[0].life, 24);
}

/// Dr. Pulaski, ruling: she "doesn't need to have been under your control
/// when the first card is drawn".
#[test]
fn dr_pulaski_counts_a_card_drawn_before_she_entered() {
    let s = plenty(Scenario::new(), P0)
        .hand(
            P0,
            &[THINK_TWICE, THINK_TWICE, DR_PULASKI_CYNICAL_CLINICIAN],
        )
        .unknown_library(P0, 5)
        .build();
    let s = play(&s, P0, &THINK_TWICE, vec![]);
    let s = play(&s, P0, &DR_PULASKI_CYNICAL_CLINICIAN, vec![]);
    assert_eq!(s.players[0].life, 20);
    let s = resolve_stack(&play(&s, P0, &THINK_TWICE, vec![]));
    assert_eq!(s.players[0].life, 24);
}

/// Emergency Regeneration: "Artifacts you control gain hexproof and
/// indestructible until end of turn."
#[test]
fn emergency_regeneration_protects_your_artifacts() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[EMERGENCY_REGENERATION])
        .battlefield(P0, &[MIND_STONE, ORNITHOPTER, GRIZZLY_BEARS])
        .battlefield(P1, &[MIND_STONE])
        .unknown_library(P1, 3)
        .build();
    let s = play(&s, P0, &EMERGENCY_REGENERATION, vec![]);
    let both = |s: &GameState, id| {
        (
            s.has_keyword(id, Keyword::Hexproof),
            s.has_keyword(id, Keyword::Indestructible),
        )
    };
    assert_eq!(both(&s, bf(&s, P0, &MIND_STONE)), (true, true));
    assert_eq!(both(&s, bf(&s, P0, &ORNITHOPTER)), (true, true));
    assert_eq!(both(&s, bf(&s, P0, &GRIZZLY_BEARS)), (false, false));
    assert_eq!(both(&s, bf(&s, P1, &MIND_STONE)), (false, false));
    let s = to_step(&s, P1, Step::Upkeep);
    assert_eq!(both(&s, bf(&s, P0, &MIND_STONE)), (false, false));
}

/// Ensign Harry Kim: "Whenever another creature you control enters, if it
/// has greater power than Ensign Kim, put a +1/+1 counter on Ensign Kim."
#[test]
fn ensign_harry_kim_grows_when_a_stronger_creature_enters() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[GRIZZLY_BEARS, MEMNITE, HILL_GIANT])
        .hand(P1, &[MURDER, GIANT_GROWTH])
        .battlefield(P0, &[ENSIGN_HARRY_KIM_OPERATIONS])
        .build();
    let kim = bf(&s, P0, &ENSIGN_HARRY_KIM_OPERATIONS);
    // Equal power (1): it doesn't trigger.
    let s = play(&s, P0, &MEMNITE, vec![]);
    assert!(s.stack.is_empty());
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, kim), (2, 3));
    let s = play(&s, P0, &HILL_GIANT, vec![]);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = act(&s, GameAction::pass(P0));
    // The creature left: its power as it last existed.
    let died = play(&s, P1, &MURDER, vec![obj(giant)]);
    assert_eq!(plus(&resolve_stack(&died), kim), 2);
    // Its power is no longer greater as the ability resolves (603.4).
    let grown = play(&s, P1, &GIANT_GROWTH, vec![obj(kim)]);
    assert_eq!(plus(&resolve_stack(&grown), kim), 1);
}

/// Ensign Harry Kim: "{2}, Remove two +1/+1 counters from among creatures
/// you control: Draw a card."
#[test]
fn ensign_harry_kim_turns_two_counters_into_a_card() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .battlefield(P0, &[ENSIGN_HARRY_KIM_OPERATIONS, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(
            P0,
            &ENSIGN_HARRY_KIM_OPERATIONS,
            CounterKind::PlusOnePlusOne,
            1,
        )
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .library(P0, &[PLAINS])
        .build();
    let kim = bf(&s, P0, &ENSIGN_HARRY_KIM_OPERATIONS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, kim, "Draw a card");
    let removing = |from: &[ObjectId]| Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(
            from.iter()
                .map(|id| (*id, CounterKind::PlusOnePlusOne, 1))
                .collect(),
        )],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, kim, i, vec![], removing(&[bears])).is_err());
    assert!(activate(&s, P0, kim, i, vec![], removing(&[bears, giant])).is_err());
    let s = activate(&s, P0, kim, i, vec![], removing(&[bears, kim])).unwrap();
    assert_eq!((plus(&s, kim), plus(&s, bears)), (0, 0));
    assert!(resolve_top(&s).find_in_hand(P0, &PLAINS).is_some());
}

/// Evasive Maneuvers: "Target blocking creature you control gets +2/+2 until
/// end of turn. Draw a card."
#[test]
fn evasive_maneuvers_grows_your_blocker_and_draws() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .hand(P0, &[EVASIVE_MANEUVERS, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS, ORNITHOPTER, PLAINS, MOUNTAIN])
        .battlefield(P1, &[MEMNITE])
        .library(P0, &[ISLAND])
        .build();
    let (bears, memnite) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &MEMNITE));
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let plains = Payment::tap(&[bf(&s, P0, &PLAINS)]);
    let mountain = Payment::tap(&[bf(&s, P0, &MOUNTAIN)]);
    let s = to_declare_blockers(&attack(&s, P1, &[memnite], P0));
    let s = act(&block(&s, P0, bears, memnite), GameAction::pass(P1));
    let on = |s: &GameState, t| try_cast(s, P0, &EVASIVE_MANEUVERS, vec![obj(t)], plains.clone());
    assert!(on(&s, memnite).is_err());
    assert!(on(&s, thopter).is_err());
    let grown = resolve_top(&on(&s, bears).unwrap());
    assert_eq!(pt(&grown, bears), (4, 4));
    assert!(grown.find_in_hand(P0, &ISLAND).is_some());
    // Rule 509.1g: it's still blocking once the attacker is gone.
    let s = resolve_top(&cast(&s, P0, &SHOCK, vec![obj(memnite)], mountain));
    assert!(s.find_on_battlefield(P1, &MEMNITE).is_none());
    let s = act(&s, GameAction::pass(P1));
    assert!(on(&s, bears).is_ok());
}

/// Ezri Dax: "You may have Ezri Dax enter as a copy of any creature card in
/// your graveyard that was put there from the battlefield this turn, except
/// her name is Ezri Dax, Newly Joined and she's a legendary Trill in addition
/// to her other types." The chosen card's enters ability works.
#[test]
fn ezri_dax_copies_a_creature_that_died_this_turn() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[EZRI_DAX_NEWLY_JOINED, SHOCK, SHOCK])
        .battlefield(P0, &[THRABEN_INSPECTOR])
        .battlefield(P1, &[MEMNITE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let inspector = bf(&s, P0, &THRABEN_INSPECTOR);
    let memnite = bf(&s, P1, &MEMNITE);
    let s = play(&s, P0, &SHOCK, vec![obj(inspector)]);
    let s = play(&s, P0, &SHOCK, vec![obj(memnite)]);
    let s = play(&s, P0, &EZRI_DAX_NEWLY_JOINED, vec![]);
    let died = s.find_in_graveyard(P0, &THRABEN_INSPECTOR).unwrap();
    let try_copy = |id| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![id],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(try_copy(s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap()).is_err());
    assert!(try_copy(s.find_in_graveyard(P1, &MEMNITE).unwrap()).is_err());
    let copied = resolve_stack(&try_copy(died).unwrap());
    let ezri = all_named(&copied, P0, "Ezri Dax, Newly Joined")[0];
    assert_eq!(pt(&copied, ezri), (1, 2));
    assert_eq!(all_named(&copied, P0, "Clue Token").len(), 1);
    let c = copied.characteristics(ezri).unwrap();
    assert!(c.supertypes.contains(&Supertype::Legendary));
    for subtype in ["Human", "Soldier", "Trill"] {
        assert!(c.has_subtype(subtype), "{subtype}");
    }
    assert!(!c.has_subtype("Advisor"));
    assert!(!copied.has_keyword(ezri, Keyword::Flash));
    // "You may": she can enter as herself.
    let s = choose(&s, P0, vec![]);
    let ezri = bf(&s, P0, &EZRI_DAX_NEWLY_JOINED);
    assert_eq!(pt(&s, ezri), (2, 2));
    assert!(s.characteristics(ezri).unwrap().has_subtype("Advisor"));
}

/// Ezri Dax has flash, and with no card to copy enters as a 2/2.
#[test]
fn ezri_dax_can_be_cast_on_the_opponents_turn_and_enters_as_herself() {
    let s = plenty(Scenario::new().active_player(P1), P0)
        .hand(P0, &[EZRI_DAX_NEWLY_JOINED])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &EZRI_DAX_NEWLY_JOINED, vec![]);
    assert!(s.pending.is_none());
    assert_eq!(pt(&s, bf(&s, P0, &EZRI_DAX_NEWLY_JOINED)), (2, 2));
}

/// Guinan: "Put a +1/+1 counter on each creature you control that entered
/// this turn. If you put two or more +1/+1 counters on creatures this way,
/// draw a card." It counts the counters, not the creatures.
#[test]
fn guinan_draws_when_two_or_more_counters_were_put() {
    let run = |creatures: &[OracleId], more: &[OracleId]| {
        let mut s = plenty(Scenario::new(), P0)
            .hand(P0, creatures)
            .battlefield(P0, &[GUINAN_ANCIENT_ADVISOR, GRIZZLY_BEARS])
            .battlefield(P0, more)
            .unknown_library(P0, 3)
            .build();
        for card in creatures {
            s = play(&s, P0, card, vec![]);
        }
        let s = use_ability(&s, P0, &GUINAN_ANCIENT_ADVISOR, "Put a +1/+1", vec![]).unwrap();
        let s = resolve_top(&s);
        assert_eq!(plus(&s, bf(&s, P0, &GRIZZLY_BEARS)), 0);
        let counters: u32 = creatures.iter().map(|c| plus(&s, bf(&s, P0, c))).sum();
        (counters, hand_size(&s, P0))
    };
    assert_eq!(run(&[], &[]), (0, 0));
    assert_eq!(run(&[MEMNITE], &[]), (1, 0));
    assert_eq!(run(&[MEMNITE, ORNITHOPTER], &[]), (2, 1));
    assert_eq!(run(&[MEMNITE], &[HARDENED_SCALES]), (2, 1));
}

/// Head of Security: "First strike".
#[test]
fn head_of_security_has_first_strike() {
    let s = Scenario::new().battlefield(P0, &[HEAD_OF_SECURITY]).build();
    let head = bf(&s, P0, &HEAD_OF_SECURITY);
    assert_eq!(pt(&s, head), (2, 2));
    assert!(s.has_keyword(head, Keyword::FirstStrike));
}

/// Indelicate Healer: "Whenever this creature or another Klingon or Warrior
/// you control enters, creatures you control gain lifelink until end of
/// turn."
#[test]
fn indelicate_healer_gives_lifelink_as_it_or_a_klingon_or_warrior_enters() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[INDELICATE_HEALER, GRIZZLY_BEARS])
        .battlefield(P0, &[ORNITHOPTER])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = play(&s, P0, &INDELICATE_HEALER, vec![]);
    assert_eq!(s.stack.len(), 1, "once for itself");
    let s = resolve_top(&s);
    let lifelink = |s: &GameState, id| s.has_keyword(id, Keyword::Lifelink);
    assert!(lifelink(&s, bf(&s, P0, &INDELICATE_HEALER)));
    assert!(lifelink(&s, bf(&s, P0, &ORNITHOPTER)));
    assert!(!lifelink(&s, bf(&s, P1, &HILL_GIANT)));
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(s.stack.is_empty());
    assert!(!lifelink(&s, bf(&s, P0, &GRIZZLY_BEARS)));

    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WORF_CHIEF_TACTICAL_OFFICER])
        .battlefield(P0, &[INDELICATE_HEALER])
        .unknown_library(P1, 3)
        .build();
    let s = play(&s, P0, &WORF_CHIEF_TACTICAL_OFFICER, vec![]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(lifelink(&s, bf(&s, P0, &WORF_CHIEF_TACTICAL_OFFICER)));
    let s = to_step(&s, P1, Step::Upkeep);
    assert!(!lifelink(&s, bf(&s, P0, &WORF_CHIEF_TACTICAL_OFFICER)));
}

/// Join the Collective: "Destroy all creatures. Create X 1/1 colorless Borg
/// artifact creature tokens, where X is the number of nonartifact creatures
/// destroyed this way." Indestructible ones don't count; ones put into exile
/// instead of a graveyard do.
#[test]
fn join_the_collective_makes_a_borg_for_each_nonartifact_creature_destroyed() {
    let run = |more: &[OracleId]| {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[JOIN_THE_COLLECTIVE])
            .battlefield(P0, &[GRIZZLY_BEARS, ORNITHOPTER, MIND_STONE])
            .battlefield(P0, more)
            .battlefield(P1, &[HILL_GIANT])
            .permanent(
                P1,
                creature_with("Unkillable", 2, 2, &[Keyword::Indestructible]),
            )
            .build();
        let s = play(&s, P0, &JOIN_THE_COLLECTIVE, vec![]);
        assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
        assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_none());
        assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
        assert_eq!(all_named(&s, P1, "Unkillable").len(), 1);
        all_named(&s, P0, "Borg Token").len()
    };
    assert_eq!(run(&[]), 2);
    assert_eq!(run(&[REST_IN_PEACE]), 2);
}

/// Julian Bashir: "Whenever you draw your second card each turn, put a +1/+1
/// counter on Julian Bashir."
#[test]
fn julian_bashir_grows_on_your_second_draw() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DIVINATION])
        .battlefield(P0, &[JULIAN_BASHIR_FRONTIER_DOCTOR])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_stack(&play(&s, P0, &DIVINATION, vec![]));
    assert_eq!(pt(&s, bf(&s, P0, &JULIAN_BASHIR_FRONTIER_DOCTOR)), (2, 2));
}

/// Julian Bashir: "Whenever Julian Bashir attacks, return target creature
/// card with mana value X or less from your graveyard to the battlefield,
/// where X is Julian Bashir's power." The power is checked again as it
/// resolves, as he last existed if he's gone.
#[test]
fn julian_bashir_returns_a_creature_up_to_his_power() {
    let s = plenty(Scenario::new().step(Step::DeclareAttackers), P1)
        .hand(P1, &[MURDER, DISFIGURE])
        .battlefield(P0, &[JULIAN_BASHIR_FRONTIER_DOCTOR])
        .counters(
            P0,
            &JULIAN_BASHIR_FRONTIER_DOCTOR,
            CounterKind::PlusOnePlusOne,
            1,
        )
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SHOCK])
        .graveyard(P1, &[MEMNITE])
        .build();
    let julian = bf(&s, P0, &JULIAN_BASHIR_FRONTIER_DOCTOR);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let theirs = s.find_in_graveyard(P1, &MEMNITE).unwrap();
    let s = attack(&s, P0, &[julian], P1);
    for refused in [giant, shock, theirs] {
        assert!(try_targets(&s, P0, vec![obj(refused)]).is_err());
    }
    let s = choose_targets(&s, P0, vec![obj(bears)]);
    let returned = resolve_top(&s);
    assert!(returned.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = act(&s, GameAction::pass(P0));
    // Destroyed with power 2: still enough.
    let murdered = resolve_stack(&play(&s, P1, &MURDER, vec![obj(julian)]));
    assert!(murdered.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // Last existed with power 0.
    let shrunk = resolve_stack(&play(&s, P1, &DISFIGURE, vec![obj(julian)]));
    assert!(shrunk.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(shrunk.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Korok: "Whenever Korok attacks, creatures you control get +X/+X until end
/// of turn, where X is the number of opponents you attacked this turn."
/// An opponent only whose planeswalker was attacked doesn't count.
#[test]
fn korok_counts_the_opponents_attacked_not_their_planeswalkers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KOROK_LIBERATED_RAGE, GRIZZLY_BEARS, ORNITHOPTER])
        .battlefield(P1, &[GIDEON_JURA, HILL_GIANT])
        .build();
    let korok = bf(&s, P0, &KOROK_LIBERATED_RAGE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let gideon = AttackTarget::Planeswalker(bf(&s, P1, &GIDEON_JURA));
    let player = AttackTarget::Player(P1);
    let sizes = |s: &GameState| [korok, bears, thopter, giant].map(|id| pt(s, id));
    let at_player = resolve_top(&attack_each(&s, P0, &[(korok, player)]));
    assert_eq!(sizes(&at_player), [(3, 3), (3, 3), (1, 3), (3, 3)]);
    let at_gideon = resolve_top(&attack_each(&s, P0, &[(korok, gideon)]));
    assert_eq!(sizes(&at_gideon), [(2, 2), (2, 2), (0, 2), (3, 3)]);
    // It counts opponents you attacked, with any creature.
    let both = resolve_top(&attack_each(&s, P0, &[(korok, gideon), (bears, player)]));
    assert_eq!(sizes(&both), [(3, 3), (3, 3), (1, 3), (3, 3)]);
    // Without Korok attacking, nothing.
    assert!(attack_each(&s, P0, &[(bears, player)]).stack.is_empty());
}

/// M'Ress: "Whenever a land you control enters, create two 1/1 red Officer
/// creature tokens."
#[test]
fn mress_makes_two_officers_for_each_land() {
    let s = Scenario::new()
        .battlefield(P0, &[MRESS_CREW_COORDINATOR])
        .hand(P0, &[PLAINS])
        .build();
    let s = resolve_top(&play_land(&s, P0, &PLAINS));
    let officers = all_named(&s, P0, "Officer Token");
    assert_eq!(officers.len(), 2);
    assert_eq!(pt(&s, officers[0]), (1, 1));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MRESS_CREW_COORDINATOR])
        .hand(P1, &[PLAINS])
        .build();
    assert!(play_land(&s, P1, &PLAINS).stack.is_empty());
}

/// Martok: "Whenever you attack, put a +1/+1 counter on each of up to X
/// target creatures you control, where X is the number of opponents you
/// attacked this turn."
#[test]
fn martok_puts_a_counter_for_each_opponent_attacked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MARTOK_HERO_OF_THE_EMPIRE, GRIZZLY_BEARS])
        .battlefield(P1, &[GIDEON_JURA, HILL_GIANT])
        .build();
    let martok = bf(&s, P0, &MARTOK_HERO_OF_THE_EMPIRE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let gideon = AttackTarget::Planeswalker(bf(&s, P1, &GIDEON_JURA));
    // Martok himself needn't attack.
    let at_player = attack_each(&s, P0, &[(bears, AttackTarget::Player(P1))]);
    assert!(try_targets(&at_player, P0, vec![obj(martok), obj(bears)]).is_err());
    assert!(try_targets(&at_player, P0, vec![obj(giant)]).is_err());
    assert!(try_targets(&at_player, P0, vec![]).is_ok());
    let done = resolve_top(&choose_targets(&at_player, P0, vec![obj(martok)]));
    assert_eq!((plus(&done, martok), plus(&done, bears)), (1, 0));
    // X is 0: no targets may be chosen.
    let at_gideon = attack_each(&s, P0, &[(bears, gideon)]);
    assert!(try_targets(&at_gideon, P0, vec![obj(martok)]).is_err());
    let done = resolve_stack(&choose_targets(&at_gideon, P0, vec![]));
    assert_eq!((plus(&done, martok), plus(&done, bears)), (0, 0));
}

/// Maturation Chamber: "Whenever you cast an artifact spell, put a charge
/// counter on this artifact." It resolves before the spell.
/// "{4}, {T}: Create a 1/1 colorless Borg artifact creature token for each
/// charge counter on this artifact. Activate only as a sorcery."
#[test]
fn maturation_chamber_stores_artifact_spells_as_borgs() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[MEMNITE, ORNITHOPTER, GRIZZLY_BEARS])
        .hand(P1, &[DISENCHANT])
        .battlefield(P0, &[MATURATION_CHAMBER])
        .unknown_library(P1, 3)
        .build();
    let chamber = bf(&s, P0, &MATURATION_CHAMBER);
    let charge = |s: &GameState| {
        s.object(chamber)
            .unwrap()
            .counter(&CounterKind::Named("charge".into()))
    };
    let s = play(&s, P0, &MEMNITE, vec![]);
    assert_eq!(charge(&s), 1);
    assert!(s.find_on_battlefield(P0, &MEMNITE).is_none());
    let s = resolve_stack(&play(&resolve_stack(&s), P0, &ORNITHOPTER, vec![]));
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert_eq!(charge(&s), 2);
    let activated = use_ability(&s, P0, &MATURATION_CHAMBER, "Create a 1/1", vec![]).unwrap();
    let done = resolve_top(&activated);
    let borgs = all_named(&done, P0, "Borg Token");
    assert_eq!(borgs.len(), 2);
    assert_eq!(charge(&done), 2, "the counters stay");
    let destroyed = act(&activated, GameAction::pass(P0));
    let destroyed = play(&destroyed, P1, &DISENCHANT, vec![obj(chamber)]);
    let destroyed = resolve_stack(&destroyed);
    assert!(
        destroyed
            .find_on_battlefield(P0, &MATURATION_CHAMBER)
            .is_none()
    );
    assert_eq!(all_named(&destroyed, P0, "Borg Token").len(), 2);
}

/// Maturation Chamber: "Activate only as a sorcery."
#[test]
fn maturation_chamber_is_only_for_your_main_phase() {
    let s = plenty(Scenario::new().step(Step::BeginningOfCombat), P0)
        .battlefield(P0, &[MATURATION_CHAMBER])
        .build();
    assert!(use_ability(&s, P0, &MATURATION_CHAMBER, "Create a 1/1", vec![]).is_err());
}

/// Operations Officer: "When this creature enters, draw a card. Whenever this
/// creature attacks, put a +1/+1 counter on it." and lifelink.
#[test]
fn operations_officer_draws_grows_and_gains_life() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[OPERATIONS_OFFICER])
        .library(P0, &[PLAINS])
        .build();
    let s = resolve_stack(&play(&s, P0, &OPERATIONS_OFFICER, vec![]));
    assert!(s.find_in_hand(P0, &PLAINS).is_some());

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OPERATIONS_OFFICER])
        .build();
    let officer = bf(&s, P0, &OPERATIONS_OFFICER);
    let s = resolve_top(&attack(&s, P0, &[officer], P1));
    assert_eq!(pt(&s, officer), (3, 3));
    let s = to_step(&s, P0, Step::EndOfCombat);
    assert_eq!((s.players[0].life, s.players[1].life), (23, 17));
}

/// Picard: "Whenever Picard enters or attacks, put two +1/+1 counters on
/// another target creature you control."
#[test]
fn picard_puts_two_counters_as_he_enters_and_attacks() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PICARD_STEADFAST_CAPTAIN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = play(&s, P0, &PICARD_STEADFAST_CAPTAIN, vec![]);
    let picard = bf(&s, P0, &PICARD_STEADFAST_CAPTAIN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(try_targets(&s, P0, vec![obj(picard)]).is_err());
    assert!(try_targets(&s, P0, vec![obj(bf(&s, P1, &HILL_GIANT))]).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(plus(&s, bears), 2);

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PICARD_STEADFAST_CAPTAIN, GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bf(&s, P0, &PICARD_STEADFAST_CAPTAIN)], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(plus(&s, bears), 2);
}

/// Right of Vengeance: "Until end of turn, whenever a creature deals combat
/// damage to you, destroy that creature and create a 2/1 red Klingon Warrior
/// creature token with haste." The token is made even if the creature isn't
/// destroyed, for the player who cast it.
#[test]
fn right_of_vengeance_destroys_each_creature_that_connects() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers),
        P0,
    )
    .hand(P0, &[RIGHT_OF_VENGEANCE])
    .battlefield(P0, &[ORNITHOPTER])
    .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
    .permanent(
        P1,
        creature_with("Unkillable", 2, 2, &[Keyword::Indestructible]),
    )
    .unknown_library(P0, 5)
    .unknown_library(P1, 5)
    .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let unkillable = all_named(&s, P1, "Unkillable")[0];
    let s = attack(&s, P1, &[bears, giant, unkillable], P0);
    let s = play(
        &act(&s, GameAction::pass(P1)),
        P0,
        &RIGHT_OF_VENGEANCE,
        vec![],
    );
    let s = block(
        &to_declare_blockers(&s),
        P0,
        bf(&s, P0, &ORNITHOPTER),
        giant,
    );
    let s = to_trigger(&s, P1, Step::CombatDamage);
    assert_eq!(s.players[0].life, 16);
    assert_eq!(s.stack.len(), 2, "once for each creature that hit you");
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert_eq!(all_named(&s, P1, "Unkillable").len(), 1);
    let warriors = all_named(&s, P0, "Klingon Warrior Token");
    assert_eq!(warriors.len(), 2);
    assert_eq!(pt(&s, warriors[0]), (2, 1));
    assert!(s.has_keyword(warriors[0], Keyword::Haste));
    // Only until end of turn.
    let s = to_step(&s, P0, Step::End);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[giant], P0);
    let s = to_step(&s, P1, Step::End);
    assert_eq!(s.players[0].life, 13);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Right of Vengeance: a creature gone before the ability resolves isn't
/// destroyed, and the token is still made.
#[test]
fn right_of_vengeance_makes_a_token_though_the_creature_is_gone() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers),
        P0,
    )
    .hand(P0, &[RIGHT_OF_VENGEANCE, SHOCK])
    .battlefield(P0, &[MOUNTAIN])
    .battlefield(P1, &[GRIZZLY_BEARS])
    .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let mountain = Payment::tap(&[bf(&s, P0, &MOUNTAIN)]);
    let s = act(&attack(&s, P1, &[bears], P0), GameAction::pass(P1));
    let s = play(&s, P0, &RIGHT_OF_VENGEANCE, vec![]);
    let s = act(
        &to_trigger(&s, P1, Step::CombatDamage),
        GameAction::pass(P1),
    );
    let s = resolve_stack(&cast(&s, P0, &SHOCK, vec![obj(bears)], mountain));
    assert_eq!(all_named(&s, P0, "Klingon Warrior Token").len(), 1);
}

/// Shuttle Crew: "When this creature enters, it deals 4 damage to target
/// tapped creature an opponent controls."
#[test]
fn shuttle_crew_hits_a_tapped_creature_an_opponent_controls() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SHUTTLE_CREW])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .build();
    let s = play(&s, P0, &SHUTTLE_CREW, vec![]);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(try_targets(&s, P0, vec![obj(bf(&s, P1, &HILL_GIANT))]).is_err());
    assert!(try_targets(&s, P0, vec![obj(bf(&s, P0, &GRIZZLY_BEARS))]).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.has_keyword(bf(&s, P0, &SHUTTLE_CREW), Keyword::Flying));
}

/// Shuttlecraft Galileo: "Whenever a land you control enters, create a 1/1
/// red Officer creature token." Stationed to 6, it's a 3/3 flier and
/// "Whenever Shuttlecraft Galileo attacks, up to seven target attacking
/// creatures gain flying until end of turn."
#[test]
fn shuttlecraft_galileo_makes_officers_and_lifts_attackers() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SHUTTLECRAFT_GALILEO,
                SERRA_ANGEL,
                GRIZZLY_BEARS,
                HILL_GIANT,
                MEMNITE,
            ],
        )
        .hand(P0, &[PLAINS])
        .unknown_library(P1, 3)
        .build();
    let ship = bf(&s, P0, &SHUTTLECRAFT_GALILEO);
    let s = resolve_top(&play_land(&s, P0, &PLAINS));
    assert_eq!(all_named(&s, P0, "Officer Token").len(), 1);
    let s = station(&s, ship, bf(&s, P0, &SERRA_ANGEL));
    assert!(!s.is_creature(ship) && !s.has_keyword(ship, Keyword::Flying));
    let s = station(&s, ship, bf(&s, P0, &GRIZZLY_BEARS));
    assert!(s.is_creature(ship) && s.has_keyword(ship, Keyword::Flying));
    assert_eq!(pt(&s, ship), (3, 3));
    let (giant, memnite) = (bf(&s, P0, &HILL_GIANT), bf(&s, P0, &MEMNITE));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P0, &[ship, giant, memnite], P1);
    assert!(
        try_targets(&s, P0, vec![obj(bears)]).is_err(),
        "not attacking"
    );
    assert!(try_targets(&s, P0, vec![]).is_ok());
    assert!(try_targets(&s, P0, vec![obj(ship), obj(giant), obj(memnite)]).is_ok());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    assert!(s.has_keyword(giant, Keyword::Flying));
    assert!(!s.has_keyword(memnite, Keyword::Flying));
    let s = to_step(&s, P1, Step::Upkeep);
    assert!(!s.has_keyword(giant, Keyword::Flying));
}

/// Sickbay Orderly: "Lifelink".
#[test]
fn sickbay_orderly_has_lifelink() {
    let s = Scenario::new().battlefield(P0, &[SICKBAY_ORDERLY]).build();
    let orderly = bf(&s, P0, &SICKBAY_ORDERLY);
    assert_eq!(pt(&s, orderly), (3, 2));
    assert!(s.has_keyword(orderly, Keyword::Lifelink));
}

/// Spot: "Whenever Spot or another nontoken legendary permanent you control
/// enters, create a Food token."
#[test]
fn spot_makes_food_for_himself_and_other_legends() {
    let s = plenty(Scenario::new(), P0)
        .hand(
            P0,
            &[SPOT_FELIS_CATUS, ISAMARU_HOUND_OF_KONDA, GRIZZLY_BEARS],
        )
        .build();
    let food = |s: &GameState| all_named(s, P0, "Food Token").len();
    let s = play(&s, P0, &SPOT_FELIS_CATUS, vec![]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_stack(&s);
    assert_eq!(food(&s), 1);
    let s = resolve_stack(&play(&s, P0, &ISAMARU_HOUND_OF_KONDA, vec![]));
    assert_eq!(food(&s), 2);
    let s = resolve_stack(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    assert_eq!(food(&s), 2);
}

/// Spot: "{4}, Sacrifice a Food: Destroy target artifact."
#[test]
fn spot_sacrifices_food_to_destroy_an_artifact() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ISAMARU_HOUND_OF_KONDA])
        .battlefield(P0, &[SPOT_FELIS_CATUS, MEMNITE])
        .battlefield(P1, &[MIND_STONE, GRIZZLY_BEARS])
        .build();
    let s = resolve_stack(&play(&s, P0, &ISAMARU_HOUND_OF_KONDA, vec![]));
    let spot = bf(&s, P0, &SPOT_FELIS_CATUS);
    let food = all_named(&s, P0, "Food Token")[0];
    let stone = bf(&s, P1, &MIND_STONE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, spot, "Destroy target artifact");
    let paid = |with, at| activate(&s, P0, spot, i, vec![obj(at)], sacrificing(with));
    assert!(paid(bf(&s, P0, &MEMNITE), stone).is_err());
    assert!(paid(food, bears).is_err());
    let s = resolve_top(&paid(food, stone).unwrap());
    assert!(s.find_in_graveyard(P1, &MIND_STONE).is_some());
    assert!(all_named(&s, P0, "Food Token").is_empty());
}

/// Stratagem Emulator: "When this creature dies, create X 1/1 colorless Borg
/// artifact creature tokens, where X is its power", as it last existed.
#[test]
fn stratagem_emulator_leaves_borgs_equal_to_its_power() {
    let run = |counters: u32, kill: &OracleId| {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, std::slice::from_ref(kill))
            .battlefield(P0, &[STRATAGEM_EMULATOR])
            .counters(
                P0,
                &STRATAGEM_EMULATOR,
                CounterKind::PlusOnePlusOne,
                counters,
            )
            .build();
        let emulator = bf(&s, P0, &STRATAGEM_EMULATOR);
        let s = resolve_stack(&play(&s, P0, kill, vec![obj(emulator)]));
        assert!(s.find_in_graveyard(P0, &STRATAGEM_EMULATOR).is_some());
        all_named(&s, P0, "Borg Token").len()
    };
    assert_eq!(run(0, &MURDER), 2);
    assert_eq!(run(2, &MURDER), 4);
    assert_eq!(run(0, &DISFIGURE), 0);
}

/// Supplementation Node: "Artifact creatures you control have 'Whenever this
/// creature deals combat damage to a player, put a +1/+1 counter on it.'"
#[test]
fn supplementation_node_grows_artifact_creatures_that_connect() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[SUPPLEMENTATION_NODE, MEMNITE, GRIZZLY_BEARS, DARKSTEEL_MYR],
        )
        .battlefield(P1, &[ORNITHOPTER])
        .build();
    let ids =
        [SUPPLEMENTATION_NODE, MEMNITE, GRIZZLY_BEARS, DARKSTEEL_MYR].map(|card| bf(&s, P0, &card));
    let s = to_declare_blockers(&attack(&s, P0, &ids, P1));
    let s = block(&s, P1, bf(&s, P1, &ORNITHOPTER), ids[1]);
    let s = to_step(&s, P0, Step::EndOfCombat);
    // Memnite was blocked, Grizzly Bears isn't an artifact, Darksteel Myr
    // has no power.
    assert_eq!(ids.map(|id| plus(&s, id)), [1, 0, 0, 0]);
}

/// Tribble Cluster: "At the beginning of combat on your turn, put a +1/+1
/// counter on this creature. When this creature dies, create X 1/1 white
/// Tribble creature tokens with "This token can't block," where X is this
/// creature's power."
#[test]
fn tribble_cluster_grows_each_combat_and_bursts() {
    let s = plenty(Scenario::new(), P1)
        .hand(P1, &[MURDER])
        .battlefield(P0, &[TRIBBLE_CLUSTER])
        .battlefield(P1, &[GRIZZLY_BEARS, SWAMP, SWAMP, SWAMP])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cluster = bf(&s, P0, &TRIBBLE_CLUSTER);
    let s = resolve_top(&to_trigger(&s, P0, Step::BeginningOfCombat));
    assert_eq!(pt(&s, cluster), (2, 2));
    // Not on the opponent's turn.
    let s = to_step(&s, P1, Step::BeginningOfCombat);
    assert!(s.stack.is_empty());
    let swamps: Vec<_> = all_named(&s, P1, "Swamp");
    let s = cast(&s, P1, &MURDER, vec![obj(cluster)], Payment::tap(&swamps));
    let s = resolve_stack(&s);
    let tribbles = all_named(&s, P0, "Tribble Token");
    assert_eq!(tribbles.len(), 2);
    assert_eq!(pt(&s, tribbles[0]), (1, 1));
    let s = to_declare_attackers(&s);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers
            || matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P0, &[(tribbles[0], bears)]).is_err());
}

/// Tribble Cluster: with negative power as it died, X is 0.
#[test]
fn tribble_cluster_with_negative_power_makes_nothing() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DISFIGURE])
        .battlefield(P0, &[TRIBBLE_CLUSTER])
        .build();
    let cluster = bf(&s, P0, &TRIBBLE_CLUSTER);
    let s = resolve_stack(&play(&s, P0, &DISFIGURE, vec![obj(cluster)]));
    assert!(s.find_in_graveyard(P0, &TRIBBLE_CLUSTER).is_some());
    assert!(all_named(&s, P0, "Tribble Token").is_empty());
}

/// Troi: "Whenever an opponent draws a card during your turn, create a 1/1
/// blue Faerie creature token with flying", once for each card.
#[test]
fn troi_makes_a_faerie_for_each_card_an_opponent_draws_on_your_turn() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[VISION_SKEINS])
        .battlefield(P0, &[TROI_WINGING_IT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_stack(&play(&s, P0, &VISION_SKEINS, vec![]));
    let faeries = all_named(&s, P0, "Faerie Token");
    assert_eq!(faeries.len(), 2);
    assert!(s.has_keyword(faeries[0], Keyword::Flying));
    // The opponent's own draw step isn't during your turn.
    let s = to_step(&s, P1, Step::PrecombatMain);
    assert_eq!(all_named(&s, P0, "Faerie Token").len(), 2);
}

/// Type-03 Borg Vessel: "Artifact spells you cast cost {1} less to cast."
#[test]
fn type_03_borg_vessel_makes_your_artifact_spells_cheaper() {
    let s = Scenario::new()
        .hand(P0, &[MIND_STONE, GRIZZLY_BEARS])
        .hand(P1, &[MIND_STONE])
        .battlefield(P0, &[TYPE_03_BORG_VESSEL])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert!(bears.is_err());
    let s = play(&s, P0, &MIND_STONE, vec![]);
    assert!(s.find_on_battlefield(P0, &MIND_STONE).is_some());
    assert!(
        all_named(&s, P0, "Borg Token").is_empty(),
        "not stationed to 7"
    );
}

/// Type-03 Borg Vessel: "7+ | Flying. Whenever you cast a spell, create a 1/1
/// colorless Borg artifact creature token."
#[test]
fn type_03_borg_vessel_makes_borgs_once_stationed_to_seven() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[TYPE_03_BORG_VESSEL, SERRA_ANGEL, HILL_GIANT])
        .build();
    let ship = bf(&s, P0, &TYPE_03_BORG_VESSEL);
    let s = station(&s, ship, bf(&s, P0, &SERRA_ANGEL));
    assert!(!s.is_creature(ship));
    let s = station(&s, ship, bf(&s, P0, &HILL_GIANT));
    assert_eq!(pt(&s, ship), (5, 5));
    assert!(s.is_creature(ship) && s.has_keyword(ship, Keyword::Flying));
    let s = resolve_stack(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    assert_eq!(all_named(&s, P0, "Borg Token").len(), 1);
}

/// U.S.S. Enterprise-E: "When U.S.S. Enterprise-E enters, destroy all tapped
/// creatures."
#[test]
fn uss_enterprise_e_destroys_all_tapped_creatures() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[U_S_S_ENTERPRISE_E_SOVEREIGN])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT, MIND_STONE])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let s = resolve_stack(&play(&s, P0, &U_S_S_ENTERPRISE_E_SOVEREIGN, vec![]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &MIND_STONE).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// U.S.S. Enterprise-E: "Station. 8+ | Flying, vigilance", a 7/7.
#[test]
fn uss_enterprise_e_flies_with_vigilance_at_eight() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[U_S_S_ENTERPRISE_E_SOVEREIGN, SERRA_ANGEL, COLOSSAL_DREADMAW],
        )
        .build();
    let ship = bf(&s, P0, &U_S_S_ENTERPRISE_E_SOVEREIGN);
    let s = station(&s, ship, bf(&s, P0, &COLOSSAL_DREADMAW));
    assert!(!s.is_creature(ship));
    let s = station(&s, ship, bf(&s, P0, &SERRA_ANGEL));
    assert!(s.is_creature(ship));
    assert_eq!(pt(&s, ship), (7, 7));
    assert!(s.has_keyword(ship, Keyword::Flying) && s.has_keyword(ship, Keyword::Vigilance));
}

/// Will Riker: "When Will Riker enters, put a +1/+1 counter on another target
/// creature you control."
#[test]
fn will_riker_puts_a_counter_on_another_of_your_creatures() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WILL_RIKER_ASSUMING_COMMAND])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = play(&s, P0, &WILL_RIKER_ASSUMING_COMMAND, vec![]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let riker = bf(&s, P0, &WILL_RIKER_ASSUMING_COMMAND);
    assert!(try_targets(&s, P0, vec![obj(riker)]).is_err());
    assert!(try_targets(&s, P0, vec![obj(bf(&s, P1, &HILL_GIANT))]).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!((plus(&s, bears), pt(&s, riker)), (1, (4, 5)));
}

/// Worf: "Vigilance".
#[test]
fn worf_attacks_without_tapping() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WORF_CHIEF_TACTICAL_OFFICER])
        .build();
    let worf = bf(&s, P0, &WORF_CHIEF_TACTICAL_OFFICER);
    let s = attack(&s, P0, &[worf], P1);
    assert_eq!(pt(&s, worf), (2, 3));
    assert!(s.has_keyword(worf, Keyword::Vigilance));
}

/// Imperial Hullbreachers: squad {2}, flying, battle cry.
#[test]
fn imperial_hullbreachers_bring_a_squad_and_cry_for_battle() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[IMPERIAL_HULLBREACHERS])
        .build();
    let payment = Payment {
        additional: vec![AdditionalCost::Repeatable {
            instance: 0,
            times: 2,
        }],
        ..Payment::from_pool()
    };
    let s = resolve_stack(&cast(&s, P0, &IMPERIAL_HULLBREACHERS, vec![], payment));
    let all = all_named(&s, P0, "Imperial Hullbreachers");
    assert_eq!(all.len(), 3, "two token copies");
    assert!(all.iter().all(|id| pt(&s, *id) == (2, 2)));

    let s = Scenario::new()
        .battlefield(P0, &[IMPERIAL_HULLBREACHERS, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let hull = bf(&s, P0, &IMPERIAL_HULLBREACHERS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(hull, Keyword::Flying));
    let s = attack(&to_declare_attackers(&s), P0, &[hull, bears], P1);
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, bears), (3, 2));
    assert_eq!(pt(&s, hull), (2, 2), "each other attacker");
    assert_eq!(pt(&s, bf(&s, P0, &HILL_GIANT)), (3, 3), "not attacking");
}

/// Merciful Mandate: "Untap all creatures you control. If it's a combat
/// phase, you may end the combat phase." (Rule 725.2.)
#[test]
fn merciful_mandate_untaps_and_may_end_the_combat_phase() {
    for ends in [true, false] {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield_tapped(P0, &[SERRA_ANGEL])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[MERCIFUL_MANDATE])
            .mana(P0, ManaType::White, 2)
            .hand(P1, &[SHOCK])
            .mana(P1, ManaType::Red, 1)
            .build();
        let giant = bf(&s, P1, &HILL_GIANT);
        let s = attack(&s, P1, &[giant], P0);
        let face = vec![Target::Player(P0)];
        let s = cast(&s, P1, &SHOCK, face, Payment::from_pool());
        let s = act(&s, GameAction::pass(P1));
        let s = play(&s, P0, &MERCIFUL_MANDATE, vec![]);
        assert!(!s.object(bf(&s, P0, &SERRA_ANGEL)).unwrap().tapped);
        let s = option(&s, P0, ends as usize);
        if ends {
            assert_eq!(s.turn.step, Step::PostcombatMain);
            assert!(s.stack.is_empty());
            assert!(exiled_owned_by(&s, P0).len() == 1 && exiled_owned_by(&s, P1).len() == 1);
            assert!(s.object(giant).unwrap().attacking.is_none());
            assert_eq!(s.player(P0).life, 20);
        } else {
            assert_eq!(s.turn.step, Step::DeclareAttackers);
            assert_eq!(s.stack.len(), 1, "Shock");
        }
    }
}

/// Merciful Mandate in a main phase only untaps, your creatures alone.
#[test]
fn merciful_mandate_only_untaps_outside_combat() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[SERRA_ANGEL])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .hand(P0, &[MERCIFUL_MANDATE])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = play(&s, P0, &MERCIFUL_MANDATE, vec![]);
    assert!(s.pending.is_none());
    assert!(!s.object(bf(&s, P0, &SERRA_ANGEL)).unwrap().tapped);
    assert!(s.object(bf(&s, P1, &HILL_GIANT)).unwrap().tapped);
    assert_eq!(s.turn.step, Step::PrecombatMain);
}

/// "Sulu stations Spacecraft and crews Vehicles as though his power were
/// tripled": a 2/2 counts for 6, a 3/3 for 9.
#[test]
fn sulu_stations_and_crews_with_triple_power() {
    let shuttle = |crew| {
        CardDefinition::artifact(OracleId::new("shuttle"), "Shuttle", "{2}")
            .with_subtypes(&["Vehicle"])
            .with_pt(3, 3)
            .with_ability(Ability::crew(crew))
    };
    for (crew, able) in [(6, true), (7, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[SULU_HEROIC_HELMSMAN])
            .permanent(P0, shuttle(crew))
            .build();
        let sulu = bf(&s, P0, &SULU_HEROIC_HELMSMAN);
        assert_eq!(pt(&s, sulu), (2, 2));
        let shuttle = all_named(&s, P0, "Shuttle")[0];
        let crewed = activate(&s, P0, shuttle, 0, vec![], tapping(&[sulu]));
        assert_eq!(crewed.is_ok(), able, "crew {crew}");
    }
    let s = Scenario::new()
        .battlefield(P0, &[U_S_S_ENTERPRISE_E_SOVEREIGN, SULU_HEROIC_HELMSMAN])
        .build();
    let ship = bf(&s, P0, &U_S_S_ENTERPRISE_E_SOVEREIGN);
    let s = station(&s, ship, bf(&s, P0, &SULU_HEROIC_HELMSMAN));
    let charge = CounterKind::Named("charge".into());
    assert_eq!(s.object(ship).unwrap().counter(&charge), 6);
}

/// Ensign Harry Kim: "if it has greater power than Ensign Kim": powers below
/// 0 are compared as they are (rule 107.1b).
#[test]
fn ensign_harry_kim_compares_a_negative_power() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DISORIENT, ORNITHOPTER])
        .battlefield(P0, &[ENSIGN_HARRY_KIM_OPERATIONS])
        .build();
    let kim = bf(&s, P0, &ENSIGN_HARRY_KIM_OPERATIONS);
    let s = resolve_stack(&play(&s, P0, &DISORIENT, vec![obj(kim)]));
    let s = resolve_stack(&play(&s, P0, &ORNITHOPTER, vec![]));
    assert_eq!(plus(&s, kim), 1, "0 is greater than -6");
}

/// Borg Incursion: each one's color stays its own.
#[test]
fn borg_incursion_twice_protects_from_both_colors() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[BORG_INCURSION, BORG_INCURSION])
        .hand(P1, &[SHOCK, UNSUMMON, DISFIGURE])
        .battlefield(P0, &[MEMNITE])
        .build();
    let index = |color| Color::ALL.iter().position(|c| *c == color).unwrap();
    let s = option(
        &play(&s, P0, &BORG_INCURSION, vec![]),
        P0,
        index(Color::Red),
    );
    let s = option(
        &play(&s, P0, &BORG_INCURSION, vec![]),
        P0,
        index(Color::Blue),
    );
    let s = act(&s, GameAction::pass(P0));
    let on =
        |card: &OracleId, id| try_cast(&s, P1, card, vec![obj(id)], Payment::from_pool()).is_ok();
    let memnite = bf(&s, P0, &MEMNITE);
    assert!(!on(&SHOCK, memnite) && !on(&UNSUMMON, memnite));
    assert!(on(&DISFIGURE, memnite));
}

/// Indelicate Healer: a creature that's both a Klingon and a Warrior triggers
/// it once; an opponent's doesn't.
#[test]
fn indelicate_healer_triggers_once_for_a_changeling() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WOODLAND_CHANGELING])
        .battlefield(P0, &[INDELICATE_HEALER])
        .build();
    assert_eq!(play(&s, P0, &WOODLAND_CHANGELING, vec![]).stack.len(), 1);
    let s = plenty(Scenario::new().active_player(P1), P1)
        .hand(P1, &[WOODLAND_CHANGELING])
        .battlefield(P0, &[INDELICATE_HEALER])
        .build();
    let s = play(&s, P1, &WOODLAND_CHANGELING, vec![]);
    assert!(s.stack.is_empty());
}

/// Join the Collective: a creature that regenerates wasn't destroyed
/// (701.19a), and doesn't count.
#[test]
fn join_the_collective_does_not_count_a_regenerated_creature() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[JOIN_THE_COLLECTIVE])
        .battlefield(P0, &[DRUDGE_SKELETONS, GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&use_ability(&s, P0, &DRUDGE_SKELETONS, "Regenerate", vec![]).unwrap());
    let s = play(&s, P0, &JOIN_THE_COLLECTIVE, vec![]);
    assert!(s.find_on_battlefield(P0, &DRUDGE_SKELETONS).is_some());
    assert_eq!(all_named(&s, P0, "Borg Token").len(), 1);
}

/// Korok: an opponent attacked this turn counts though the creature that
/// attacked them is gone, and in a later combat too.
#[test]
fn korok_counts_an_opponent_attacked_earlier_this_turn() {
    let s = plenty(Scenario::new().step(Step::DeclareAttackers), P1)
        .hand(P1, &[MURDER])
        .hand(P0, &[RELENTLESS_ASSAULT])
        .battlefield(P0, &[KOROK_LIBERATED_RAGE, GRIZZLY_BEARS])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[GIDEON_JURA])
        .build();
    let korok = bf(&s, P0, &KOROK_LIBERATED_RAGE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let gideon = AttackTarget::Planeswalker(bf(&s, P1, &GIDEON_JURA));
    let player = AttackTarget::Player(P1);
    let both = attack_each(&s, P0, &[(korok, gideon), (bears, player)]);
    let killed = play(
        &act(&both, GameAction::pass(P0)),
        P1,
        &MURDER,
        vec![obj(bears)],
    );
    assert!(killed.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(pt(&resolve_stack(&killed), korok), (3, 3));

    let s = attack_each(&s, P0, &[(bears, player)]);
    let s = to_step(&s, P0, Step::PostcombatMain);
    let lands = Payment::tap(&all_named(&s, P0, "Mountain"));
    let s = resolve_top(&cast(&s, P0, &RELENTLESS_ASSAULT, vec![], lands));
    let s = attack_each(&to_declare_attackers(&s), P0, &[(korok, gideon)]);
    assert_eq!(pt(&resolve_top(&s), korok), (3, 3));
}

/// Right of Vengeance: a creature that left and came back is a new object
/// (400.7), not "that creature".
#[test]
fn right_of_vengeance_spares_a_creature_that_left_and_returned() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers),
        P0,
    )
    .hand(P0, &[RIGHT_OF_VENGEANCE])
    .hand(P1, &[CLOUDSHIFT])
    .battlefield(P1, &[GRIZZLY_BEARS, PLAINS])
    .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let plains = Payment::tap(&[bf(&s, P1, &PLAINS)]);
    let s = act(&attack(&s, P1, &[bears], P0), GameAction::pass(P1));
    let s = play(&s, P0, &RIGHT_OF_VENGEANCE, vec![]);
    let s = to_trigger(&s, P1, Step::CombatDamage);
    let s = cast(&s, P1, &CLOUDSHIFT, vec![obj(bears)], plains);
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(all_named(&s, P0, "Klingon Warrior Token").len(), 1);
}

/// Ezri Dax: a creature card discarded this turn wasn't put into the
/// graveyard from the battlefield.
#[test]
fn ezri_dax_cannot_copy_a_discarded_creature_card() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[EZRI_DAX_NEWLY_JOINED, GRIZZLY_BEARS])
        .permanent(P0, discarder())
        .build();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_stack(&discard_for_life(&s, bears));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let s = play(&s, P0, &EZRI_DAX_NEWLY_JOINED, vec![]);
    assert!(s.pending.is_none());
    assert_eq!(pt(&s, bf(&s, P0, &EZRI_DAX_NEWLY_JOINED)), (2, 2));
}
