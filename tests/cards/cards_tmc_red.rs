//! Teenage Mutant Ninja Turtles Eternal (TMC) red cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn growth(name: &str, n: i32) -> CardDefinition {
    CardDefinition::instant(OracleId::new(format!("test-{name}")), name, "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(n),
        },
    )
}

/// Casts the runtime card with this name from the player's hand.
fn cast_named(s: &GameState, p: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let id = s.find_in_hand_named(p, name).unwrap();
    cast_from(s, p, id, targets, Payment::from_pool()).unwrap()
}

/// Answers a trigger's targets, if it asks for them.
fn aim(s: &GameState, p: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, p, targets)
    } else {
        s.clone()
    }
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn tokens(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn kill(name: &str) -> CardDefinition {
    CardDefinition::instant(OracleId::new(format!("test-{name}")), name, "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// Casey Jones, Back Alley Brute: attacking puts a +1/+1 counter on an
/// attacking creature, and each time you put +1/+1 counters on a creature
/// you control he deals that much damage to target opponent.
#[test]
fn casey_jones_back_alley_brute_turns_counters_into_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[CASEY_JONES_BACK_ALLEY_BRUTE, GRIZZLY_BEARS, HILL_GIANT],
        )
        .battlefield(P1, &[GIANT_SPIDER])
        .card_in_hand(P0, growth("Three", 3))
        .card_in_hand(P0, growth("Theirs", 2))
        .card_in_hand(P1, growth("Not Yours", 4))
        .build();
    let casey = bf(&s, P0, &CASEY_JONES_BACK_ALLEY_BRUTE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let spider = bf(&s, P1, &GIANT_SPIDER);
    assert!(s.has_keyword(casey, Keyword::Menace));
    let s = attack(&s, P0, &[casey, bears], P1);
    let at_giant = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(giant)],
    };
    assert!(
        apply(&s, at_giant, &ApplyFlags::NONE).is_err(),
        "the Giant isn't attacking"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 1);
    let s = resolve_top(&aim(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);

    // Three at once are one trigger for 3.
    let s = resolve_top(&cast_named(&s, P0, "Three", vec![Target::Object(giant)]));
    let s = aim(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);

    // On an opponent's creature, or put by an opponent: nothing.
    let s = resolve_top(&cast_named(&s, P0, "Theirs", vec![Target::Object(spider)]));
    assert!(s.stack.is_empty() && s.pending.is_none());
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast_named(
        &s,
        P1,
        "Not Yours",
        vec![Target::Object(giant)],
    ));
    assert_eq!(plus_counters(&s, giant), 7);
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.player(P1).life, 16);
}

/// Electric Seaweed: until the end of the turn it entered, each death of
/// another creature has it deal 1 damage to each non-Wall creature, even
/// once it has left; with haste it pings at once.
#[test]
fn electric_seaweed_shocks_the_table_when_others_die() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ELECTRIC_SEAWEED])
        .battlefield(P0, &[GIANT_SPIDER])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, WALL_OF_STONE])
        .card_in_hand(P0, kill("Kill Seaweed"))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &ELECTRIC_SEAWEED,
        vec![],
        Payment::from_pool(),
    ));
    let weed = bf(&s, P0, &ELECTRIC_SEAWEED);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let (spider, angel, wall) = (
        bf(&s, P0, &GIANT_SPIDER),
        bf(&s, P1, &SERRA_ANGEL),
        bf(&s, P1, &WALL_OF_STONE),
    );
    let damage = |s: &GameState, id: ObjectId| s.object(id).unwrap().damage;

    // Haste: {T} the turn it enters. The Bears survive 1 damage.
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &ELECTRIC_SEAWEED,
            "{T}",
            vec![Target::Object(bears)],
        )
        .unwrap(),
    );
    assert_eq!(damage(&s, bears), 1);

    // Its own death isn't another creature's.
    let s = resolve_top(&cast_named(
        &s,
        P0,
        "Kill Seaweed",
        vec![Target::Object(weed)],
    ));
    assert!(s.stack.is_empty());

    // The Bears die: 1 damage to the Spider and the Angel, not the Wall.
    let more = Scenario::new()
        .card_in_hand(P0, kill("Kill Bears"))
        .card_in_hand(P0, kill("Kill Angel"))
        .add_to(&s);
    let s = resolve_top(&cast_named(
        &more,
        P0,
        "Kill Bears",
        vec![Target::Object(bears)],
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(
        (damage(&s, spider), damage(&s, angel), damage(&s, wall)),
        (1, 1, 0)
    );

    // Each time, this turn only.
    let again = resolve_stack(&cast_named(
        &s,
        P0,
        "Kill Angel",
        vec![Target::Object(angel)],
    ));
    assert_eq!(damage(&again, spider), 2);
    let later = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let later = act(&later, GameAction::pass(P1));
    let later = resolve_top(&cast_named(
        &later,
        P0,
        "Kill Angel",
        vec![Target::Object(angel)],
    ));
    assert!(later.stack.is_empty(), "the turn is over");
}

fn shield() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-shield"), "Shield", "{0}").spell(
        vec![TargetSpec::creature()],
        DamageShield::to(DamageTo::Target(0)).effect(),
    )
}

/// Shellshock: X damage to up to one target creature the opponent controls,
/// and a Mutagen token if it was dealt damage.
#[test]
fn shellshock_makes_a_mutagen_for_a_damaged_creature() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SHELLSHOCK])
        .battlefield(P0, &[GIANT_SPIDER])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .card_in_hand(P0, shield())
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let spider = bf(&s, P0, &GIANT_SPIDER);
    let shellshock = |s: &GameState, x: u32, targets: Vec<Target>| {
        let card = s.find_in_hand(P0, &SHELLSHOCK).unwrap();
        apply(
            s,
            GameAction::cast(P0, card)
                .targets(targets)
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(shellshock(&s, 2, vec![Target::Object(spider)]).is_err());
    assert!(
        shellshock(&s, 2, vec![Target::Object(angel), Target::Object(bears)]).is_err(),
        "one for each opponent"
    );
    let hit = resolve_top(&shellshock(&s, 3, vec![Target::Object(angel)]).unwrap());
    assert_eq!(hit.object(angel).unwrap().damage, 3);
    assert_eq!(tokens(&hit, P0, "Mutagen Token").len(), 1, "one, not X");
    let died = resolve_top(&shellshock(&s, 3, vec![Target::Object(bears)]).unwrap());
    assert!(died.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(tokens(&died, P0, "Mutagen Token").len(), 1);

    // No target, no damage, or all of it prevented: no token.
    let none = resolve_top(&shellshock(&s, 3, vec![]).unwrap());
    assert!(tokens(&none, P0, "Mutagen Token").is_empty());
    let zero = resolve_top(&shellshock(&s, 0, vec![Target::Object(angel)]).unwrap());
    assert!(tokens(&zero, P0, "Mutagen Token").is_empty());
    let shielded = resolve_top(&cast_named(&s, P0, "Shield", vec![Target::Object(angel)]));
    let shielded = resolve_top(&shellshock(&shielded, 3, vec![Target::Object(angel)]).unwrap());
    assert!(tokens(&shielded, P0, "Mutagen Token").is_empty());
}

fn special_move(
    s: &GameState,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &SPECIAL_MOVE).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .modes(modes)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Special Move: exactly two of its three modes, in printed order.
#[test]
fn special_move_makes_two_moves() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SPECIAL_MOVE])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[MIND_STONE, GRIZZLY_BEARS])
        .build();
    let giant = Target::Object(bf(&s, P0, &HILL_GIANT));
    let stone = Target::Object(bf(&s, P1, &MIND_STONE));
    assert!(special_move(&s, vec![0], vec![stone]).is_err(), "two modes");
    assert!(
        special_move(&s, vec![0, 1], vec![stone, giant]).is_err(),
        "the Giant isn't attacking or blocking"
    );
    assert!(
        special_move(&s, vec![0, 2], vec![stone, giant, giant]).is_err(),
        "any other target"
    );
    // Jump Kick and Foot Toss: the Giant's 3 power to the face.
    let tossed =
        resolve_top(&special_move(&s, vec![0, 2], vec![stone, giant, Target::Player(P1)]).unwrap());
    assert!(tossed.find_on_battlefield(P1, &MIND_STONE).is_none());
    assert_eq!(tossed.player(P1).life, 17);
    assert!(tossed.find_on_battlefield(P0, &HILL_GIANT).is_none());

    // Dash Attack, then Foot Toss with the bigger creature.
    let s = plenty(Scenario::new().step(Step::DeclareAttackers), P0)
        .hand(P0, &[SPECIAL_MOVE])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let id = bf(&s, P0, &HILL_GIANT);
    let s = attack(&s, P0, &[id], P1);
    let giant = Target::Object(id);
    let s =
        resolve_top(&special_move(&s, vec![1, 2], vec![giant, giant, Target::Player(P1)]).unwrap());
    assert_eq!(s.player(P1).life, 15, "3 power and two counters");
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
}

/// Foot Toss sacrifices the creature even when its other target has gone.
#[test]
fn special_move_still_sacrifices_when_the_other_target_is_gone() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SPECIAL_MOVE])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[MIND_STONE, GRIZZLY_BEARS])
        .card_in_hand(P0, kill("Kill"))
        .build();
    let giant = Target::Object(bf(&s, P0, &HILL_GIANT));
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let stone = Target::Object(bf(&s, P1, &MIND_STONE));
    let s = special_move(&s, vec![0, 2], vec![stone, giant, bears]).unwrap();
    let s = resolve_top(&cast_named(&s, P0, "Kill", vec![bears]));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &MIND_STONE).is_none());
}

/// Tempestra, Dame of Games: a nonlegendary, hasty copy of another creature
/// you control, sacrificed at the beginning of the next end step.
#[test]
fn tempestra_copies_a_legend_until_the_end_step() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(
            P0,
            &[
                TEMPESTRA_DAME_OF_GAMES,
                MONA_LISA_EVER_ADAPTABLE,
                ORNITHOPTER,
            ],
        )
        .build();
    let tempestra = bf(&s, P0, &TEMPESTRA_DAME_OF_GAMES);
    let mona = bf(&s, P0, &MONA_LISA_EVER_ADAPTABLE);
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let i = ability_index(&s, tempestra, "Create a token");
    assert!(
        activate(
            &s,
            P0,
            tempestra,
            i,
            vec![Target::Object(tempestra)],
            sacrificing(thopter)
        )
        .is_err(),
        "another creature"
    );
    let s = activate(
        &s,
        P0,
        tempestra,
        i,
        vec![Target::Object(mona)],
        sacrificing(thopter),
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_none());
    let s = resolve_top(&s);
    let copies: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_token)
        .map(|o| o.id)
        .collect();
    assert_eq!(copies.len(), 1);
    let copy = copies[0];
    assert!(s.object(mona).is_some(), "no legend rule");
    assert_eq!(pt(&s, copy), (4, 4));
    let legendary = ObjectFilter::creature().supertype(Supertype::Legendary);
    assert!(!s.objects_matching(&legendary, P0, None).contains(&copy));
    assert!(s.has_keyword(copy, Keyword::Haste));
    assert!(!s.has_keyword(mona, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.object(copy).is_none());
    assert!(s.object(mona).is_some());
}

/// Tokka & Rahzar, Unsupervised: the first time each turn that another
/// nontoken creature you control leaves, a +1/+1 counter and a Treasure.
#[test]
fn tokka_and_rahzar_trigger_once_each_turn() {
    let bounce = |name: &str| {
        CardDefinition::instant(OracleId::new(format!("test-{name}")), name, "{0}").spell(
            vec![TargetSpec::permanent()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
    };
    let soldier = CardDefinition::creature_token("Soldier", &[], &["Soldier"], 1, 1);
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                TOKKA_RAHZAR_UNSUPERVISED,
                GRIZZLY_BEARS,
                HILL_GIANT,
                MIND_STONE,
            ],
        )
        .permanent(P0, soldier)
        .battlefield(P1, &[GIANT_SPIDER])
        .card_in_hand(P0, bounce("One"))
        .card_in_hand(P0, bounce("Two"))
        .card_in_hand(P0, bounce("Three"))
        .card_in_hand(P0, bounce("Four"))
        .card_in_hand(P0, kill("Kill"))
        .build();
    let tokka = bf(&s, P0, &TOKKA_RAHZAR_UNSUPERVISED);
    assert!(s.has_keyword(tokka, Keyword::FirstStrike));
    // A token, an opponent's creature or a noncreature: nothing.
    let token = tokens(&s, P0, "Soldier Token")[0];
    let mut s = s;
    for (name, what) in [
        ("One", token),
        ("Two", bf(&s, P1, &GIANT_SPIDER)),
        ("Three", bf(&s, P0, &MIND_STONE)),
    ] {
        s = resolve_top(&cast_named(&s, P0, name, vec![Target::Object(what)]));
        assert!(s.stack.is_empty(), "{name}");
    }
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_named(&s, P0, "Four", vec![Target::Object(bears)]));
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, tokka), 1);
    assert_eq!(tokens(&s, P0, "Treasure Token").len(), 1);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&cast_named(&s, P0, "Kill", vec![Target::Object(giant)]));
    assert!(s.stack.is_empty(), "only once each turn");
}

/// Casey Jones, Asphalt Hooligan: any player may double his power, as it is
/// when the ability resolves.
#[test]
fn casey_jones_asphalt_hooligan_is_doubled_by_anyone() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[CASEY_JONES_ASPHALT_HOOLIGAN])
        .build();
    let casey = bf(&s, P0, &CASEY_JONES_ASPHALT_HOOLIGAN);
    let i = ability_index(&s, casey, "Double");
    let s = activate(&s, P0, casey, i, vec![], Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = activate(&s, P1, casey, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(pt(&s, casey), (4, 2));
    let s = resolve_top(&s);
    assert_eq!(pt(&s, casey), (8, 2));
    assert!(s.has_keyword(casey, Keyword::DoubleStrike));
}

/// Raphael, Tag Team Tough: his first combat damage to a player each turn
/// untaps the attackers and adds a combat phase; the second does nothing.
#[test]
fn raphael_tag_team_tough_fights_two_rounds() {
    let s = Scenario::new()
        .battlefield(P0, &[RAPHAEL_TAG_TEAM_TOUGH, GRIZZLY_BEARS])
        .battlefield_tapped(P0, &[HILL_GIANT])
        .build();
    let raph = bf(&s, P0, &RAPHAEL_TAG_TEAM_TOUGH);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = attack(&to_declare_attackers(&s), P0, &[raph, bears], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    assert_eq!(s.player(P1).life, 13);
    assert_eq!(s.stack.len(), 1);
    assert!(s.object(raph).unwrap().tapped && s.object(bears).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(!s.object(raph).unwrap().tapped && !s.object(bears).unwrap().tapped);
    assert!(s.object(giant).unwrap().tapped, "it isn't attacking");

    let s = attack(&to_declare_attackers(&s), P0, &[raph, bears], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 6);
    assert!(s.stack.is_empty(), "not the first time this turn");
    let s = advance_until(&s, |s| {
        s.turn.step != Step::CombatDamage && s.priority.is_some()
    });
    let s = advance_until(&s, |s| s.turn.step != Step::EndOfCombat);
    assert_eq!(s.turn.step, Step::PostcombatMain);
}

/// Raph's Bravado: attacking creatures get +1/+0 during your turn only.
#[test]
fn raphs_bravado_pumps_attackers_on_your_turn() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAPHS_BRAVADO, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert_eq!(pt(&s, bears), (2, 2));
    let s = attack(&s, P0, &[bears], P1);
    assert_eq!(pt(&s, bears), (3, 2));
    assert_eq!(pt(&s, giant), (3, 3));

    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAPHS_BRAVADO])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P1, &[bears], P0);
    assert_eq!(pt(&s, bears), (2, 2));
}

/// Storm of Steel: 2 damage to each of one or two different targets.
#[test]
fn storm_of_steel_hits_one_or_two_targets() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[STORM_OF_STEEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let face = Target::Player(P1);
    let pool = Payment::from_pool;
    assert!(try_cast(&s, P0, &STORM_OF_STEEL, vec![], pool()).is_err());
    assert!(try_cast(&s, P0, &STORM_OF_STEEL, vec![face, face], pool()).is_err());
    let one = play(&s, P0, &STORM_OF_STEEL, vec![face]);
    assert_eq!(one.player(P1).life, 18);
    let two = play(&s, P0, &STORM_OF_STEEL, vec![bears, face]);
    assert_eq!(two.player(P1).life, 18);
    assert!(two.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Ticked Off: double strike until end of turn.
#[test]
fn ticked_off_gives_double_strike() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TICKED_OFF])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &TICKED_OFF, vec![Target::Object(bears)]);
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 16);
}

/// Raphael, the Muscle: creatures of yours with a counter of any kind deal
/// double damage; he brings a Mutagen.
#[test]
fn raphael_the_muscle_doubles_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("stun".into()), 1)
        .hand(P0, &[RAPHAEL_THE_MUSCLE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_stack(&play(&s, P0, &RAPHAEL_THE_MUSCLE, vec![]));
    assert_eq!(tokens(&s, P0, "Mutagen Token").len(), 1);
    let attackers = [bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT)];
    let s = attack(&to_declare_attackers(&s), P0, &attackers, P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20 - 4 - 3);
}

/// Fast Forward: {1} less for each opponent you attacked this turn (however
/// many creatures attacked), and goads their creatures.
#[test]
fn fast_forward_is_cheaper_after_an_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FAST_FORWARD])
        .unknown_library(P1, 5)
        .build();
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Mountain")
        .map(|o| o.id)
        .collect();
    let forward =
        |s: &GameState, n: usize| try_cast(s, P0, &FAST_FORWARD, vec![], Payment::tap(&lands[..n]));
    let before = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(forward(&before, 4).is_err());
    assert!(forward(&before, 5).is_ok());
    let attackers = [bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT)];
    let s = attack(&to_declare_attackers(&s), P0, &attackers, P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(forward(&s, 3).is_err());
    let s = resolve_top(&forward(&s, 4).unwrap());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P1, &[], P0).is_err(), "goaded");
}

/// Casey & Raph, Hotheads: one or both, each for a different player; the
/// exiled card may be played free until that player's next end step.
#[test]
fn casey_and_raph_share_the_loot() {
    let s = Scenario::new()
        .hand(P0, &[CASEY_RAPH_HOTHEADS])
        .library(P1, &[HILL_GIANT])
        .unknown_library(P1, 5)
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = play(&s, P0, &CASEY_RAPH_HOTHEADS, vec![]);
    let s = option(&option(&s, P0, 0), P0, 1);
    let both = |a, b| {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Player(a), Target::Player(b)],
        };
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(both(P1, P1).is_err(), "different players");
    let s = resolve_top(&both(P1, P0).unwrap());
    assert_eq!(tokens(&s, P0, "Treasure Token").len(), 2);
    let card = exiled(&s, &HILL_GIANT);
    assert!(cast_from(&s, P0, card, vec![], free()).is_err(), "theirs");
    // P0's end step isn't that player's.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let played = resolve_top(&cast_from(&s, P1, card, vec![], free()).unwrap());
    bf(&played, P1, &HILL_GIANT);
    let s = advance_until(&s, |s| s.turn.active_player == P0 && s.priority.is_some());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(cast_from(&s, P1, card, vec![], free()).is_err());
}
