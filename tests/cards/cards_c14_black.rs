//! Behaviour tests for the black Commander 2014 (C14) cards, checked
//! against their Oracle texts and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// `player`'s permanents named `name`.
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().name.starts_with(name))
        .collect()
}

/// Overseer of the Damned: may destroy a creature as it enters; a nontoken
/// creature of an opponent dying makes a tapped Zombie, a token or one of
/// yours doesn't.
#[test]
fn overseer_of_the_damned_raises_what_opponents_lose() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[OVERSEER_OF_THE_DAMNED]),
        P0,
    )
    .build();
    let (giant, bears) = (bf(&s, P0, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let s = play(&s, P0, &OVERSEER_OF_THE_DAMNED, vec![]);
    let at = |id| resolve_top(&choose_targets(&s, P0, vec![Target::Object(id)]));
    let killed = resolve_top(&option(&at(bears), P0, 1));
    let zombies = named(&killed, P0, "Zombie");
    assert_eq!(zombies.len(), 1);
    assert!(killed.object(zombies[0]).unwrap().tapped);
    assert_eq!(pt(&killed, zombies[0]), (2, 2));
    let mine = option(&at(giant), P0, 1);
    assert!(mine.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(mine.stack.is_empty());
    let kept = option(&at(bears), P0, 0);
    assert!(kept.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Overseer of the Damned: an opponent's token dying makes nothing.
#[test]
fn overseer_of_the_damned_ignores_tokens() {
    let s = plenty(
        plenty(
            Scenario::new()
                .active_player(P1)
                .battlefield(P0, &[OVERSEER_OF_THE_DAMNED])
                .battlefield(P1, &[FREYALISE_LLANOWARS_FURY])
                .hand(P0, &[MURDER]),
            P0,
        ),
        P1,
    )
    .build();
    let s = use_ability(&s, P1, &FREYALISE_LLANOWARS_FURY, "+2", vec![]).unwrap();
    let s = act(&resolve_top(&s), GameAction::pass(P1));
    let elf = named(&s, P1, "Elf Druid")[0];
    let s = play(&s, P0, &MURDER, vec![Target::Object(elf)]);
    assert!(named(&s, P1, "Elf Druid").is_empty());
    assert!(s.stack.is_empty());
}

/// Demon of Wailing Agonies: with no commander, a 4/4 flier whose damage
/// makes nobody sacrifice.
#[test]
fn demon_of_wailing_agonies_without_a_commander() {
    let s = Scenario::new()
        .battlefield(P0, &[DEMON_OF_WAILING_AGONIES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let demon = bf(&s, P0, &DEMON_OF_WAILING_AGONIES);
    assert!(s.has_keyword(demon, Keyword::Flying));
    let s = hit_unblocked(&s, demon);
    assert_eq!(s.player(P1).life, 16);
    assert!(s.stack.is_empty());
}

/// Flesh Carver: another creature for two +1/+1 counters; when it dies, a
/// Horror as big as it was (the ruling).
#[test]
fn flesh_carver_leaves_a_horror_of_its_power() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[FLESH_CARVER, GRIZZLY_BEARS])
            .hand(P0, &[MURDER]),
        P0,
    )
    .build();
    let (carver, bears) = (bf(&s, P0, &FLESH_CARVER), bf(&s, P0, &GRIZZLY_BEARS));
    assert!(s.has_keyword(carver, Keyword::Intimidate));
    let i = ability_index(&s, carver, "Sacrifice another creature");
    let carve = |with| activate(&s, P0, carver, i, vec![], sacrificing(with));
    assert!(carve(carver).is_err(), "another creature");
    let s = resolve_top(&carve(bears).unwrap());
    assert_eq!(pt(&s, carver), (4, 4));
    let s = resolve_top(&play(&s, P0, &MURDER, vec![Target::Object(carver)]));
    let horror = named(&s, P0, "Horror")[0];
    assert_eq!(pt(&s, horror), (4, 4));
}

/// Raving Dead must attack, and its hit takes half of what's left, rounded
/// down: 20, less 2 damage, less 9 (the ruling's order).
#[test]
fn raving_dead_attacks_and_halves_life() {
    let hit = |life| {
        let s = Scenario::new()
            .battlefield(P0, &[RAVING_DEAD])
            .life(P1, life)
            .build();
        let dead = bf(&s, P0, &RAVING_DEAD);
        let s = to_declare_attackers(&s);
        assert!(try_declare_attack(&s, P0, &[], P1).is_err());
        let s = attack(&s, P0, &[dead], P1);
        let s = advance_until(&s, |s| {
            s.turn.step == Step::CombatDamage && !s.stack.is_empty()
        });
        assert_eq!(s.player(P1).life, life - 2);
        resolve_top(&s).player(P1).life
    };
    assert_eq!(hit(20), 9);
    assert_eq!(hit(17), 8);
}

/// Malicious Affliction with morbid: a copy, with a new target if you want.
#[test]
fn malicious_affliction_copies_itself_if_a_creature_died() {
    let start = |died| {
        let s = Scenario::new()
            .creature_died_this_turn(died)
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, BLACK_KNIGHT])
            .hand(P0, &[MALICIOUS_AFFLICTION])
            .mana(P0, ManaType::Black, 2)
            .build();
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let at = |id| vec![Target::Object(id)];
        let knight = at(bf(&s, P1, &BLACK_KNIGHT));
        assert!(try_cast(&s, P0, &MALICIOUS_AFFLICTION, knight, Payment::from_pool()).is_err());
        cast(
            &s,
            P0,
            &MALICIOUS_AFFLICTION,
            at(bears),
            Payment::from_pool(),
        )
    };
    let s = start(false);
    assert_eq!(s.stack.len(), 1);
    let s = start(true);
    assert_eq!(s.stack.len(), 2);
    let asked = resolve_top(&s);
    let no = option(&asked, P0, 0);
    assert_eq!(no.stack.len(), 1);
    let giant = bf(&s, P1, &HILL_GIANT);
    let yes = option(&asked, P0, 1);
    let yes = resolve_stack(&choose_targets(&yes, P0, vec![Target::Object(giant)]));
    assert!(yes.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(yes.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(yes.find_on_battlefield(P1, &BLACK_KNIGHT).is_some());
}

/// Spoils of Blood counts the creatures that died this turn as it resolves,
/// the ones that died in response too (the ruling).
#[test]
fn spoils_of_blood_counts_on_resolution() {
    let s = plenty(
        Scenario::new()
            .creatures_died_this_turn(2)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[SPOILS_OF_BLOOD, MURDER]),
        P0,
    )
    .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &SPOILS_OF_BLOOD, vec![], Payment::from_pool());
    let two = resolve_top(&s);
    assert_eq!(pt(&two, named(&two, P0, "Horror")[0]), (2, 2));
    let three = resolve_top(&play(&s, P0, &MURDER, vec![Target::Object(bears)]));
    assert_eq!(pt(&three, named(&three, P0, "Horror")[0]), (3, 3));
}

/// Wake the Dead: only during combat on an opponent's turn; X creature
/// cards return, and are sacrificed at the next end step.
#[test]
fn wake_the_dead_returns_creatures_for_the_turn() {
    let start = |active, step| {
        plenty(
            Scenario::new()
                .active_player(active)
                .step(step)
                .battlefield(P1, &[SERRA_ANGEL])
                .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SOL_RING])
                .hand(P0, &[WAKE_THE_DEAD]),
            P0,
        )
        .build()
    };
    let wake = |s: &GameState, x: u32| {
        let card = s.find_in_hand(P0, &WAKE_THE_DEAD).unwrap();
        let targets = [GRIZZLY_BEARS, HILL_GIANT]
            .iter()
            .map(|c| Target::Object(s.find_in_graveyard(P0, c).unwrap()))
            .collect();
        let cast = GameAction::cast(P0, card)
            .targets(targets)
            .x(x)
            .payment(Payment::from_pool());
        apply(s, cast.build(), &ApplyFlags::NONE)
    };
    let s = start(P1, Step::PrecombatMain);
    assert!(
        wake(&act(&s, GameAction::pass(P1)), 2).is_err(),
        "not combat"
    );
    assert!(
        wake(&start(P0, Step::BeginningOfCombat), 2).is_err(),
        "your turn"
    );
    let s = start(P1, Step::DeclareAttackers);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = act(&attack(&s, P1, &[angel], P0), GameAction::pass(P1));
    assert!(wake(&s, 1).is_err(), "two targets for X = 1");
    let s = resolve_top(&wake(&s, 2).unwrap());
    let returned = s.permanents_controlled_by(P0);
    assert_eq!(returned.len(), 2);
    let s = through_end_step(&s);
    assert!(s.permanents_controlled_by(P0).is_empty());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

/// Ghoulcaller Gisa: as many Zombies as the sacrificed creature's power.
#[test]
fn ghoulcaller_gisa_makes_zombies_of_the_power() {
    let s = Scenario::new()
        .battlefield(P0, &[GHOULCALLER_GISA, HILL_GIANT])
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let (gisa, giant) = (bf(&s, P0, &GHOULCALLER_GISA), bf(&s, P0, &HILL_GIANT));
    let i = ability_index(&s, gisa, "Create X");
    let call = |with| activate(&s, P0, gisa, i, vec![], sacrificing(with));
    assert!(call(gisa).is_err(), "another creature");
    let s = resolve_top(&call(giant).unwrap());
    assert_eq!(named(&s, P0, "Zombie").len(), 4);
}

/// Ob Nixilis: +2 drains, −2 makes a Demon for 2 life, and −8's emblem
/// turns a creature's power into life and cards.
#[test]
fn ob_nixilis_of_the_black_oath() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[OB_NIXILIS_OF_THE_BLACK_OATH, HILL_GIANT])
            .counters(P0, &OB_NIXILIS_OF_THE_BLACK_OATH, CounterKind::Loyalty, 5)
            .unknown_library(P0, 5),
        P0,
    )
    .build();
    let oath =
        |t| resolve_top(&use_ability(&s, P0, &OB_NIXILIS_OF_THE_BLACK_OATH, t, vec![]).unwrap());
    let up = oath("+2");
    assert_eq!((up.player(P0).life, up.player(P1).life), (21, 19));
    let down = oath("−2");
    let demon = named(&down, P0, "Demon")[0];
    assert_eq!((pt(&down, demon), down.player(P0).life), ((5, 5), 18));
    assert!(down.has_keyword(demon, Keyword::Flying));
    let s = oath("−8");
    let emblem = *s.command.last().unwrap();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = activate(&s, P0, emblem, 0, vec![], sacrificing(giant)).unwrap();
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (23, 3));
}

/// Necromantic Selection: destroys every creature, returns one destroyed
/// this way under your control as a black Zombie too, and exiles itself.
#[test]
fn necromantic_selection_takes_one_of_the_dead() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, DARKSTEEL_MYR])
            .graveyard(P1, &[SERRA_ANGEL])
            .hand(P0, &[NECROMANTIC_SELECTION]),
        P0,
    )
    .build();
    let asked = play(&s, P0, &NECROMANTIC_SELECTION, vec![]);
    let angel = asked.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let before = GameAction::ChooseObjects {
        player: P0,
        objects: vec![angel],
    };
    assert!(
        apply(&asked, before, &ApplyFlags::NONE).is_err(),
        "dead already"
    );
    let giant = asked.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let s = choose(&asked, P0, vec![giant]);
    let giant = bf(&s, P0, &HILL_GIANT);
    let now = s.characteristics(giant).unwrap();
    assert_eq!(now.colors.len(), 2, "red and black");
    assert!(now.has_subtype("Zombie") && now.has_subtype("Giant"));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &DARKSTEEL_MYR).is_some());
    exiled(&s, &NECROMANTIC_SELECTION);
}

/// Infernal Offering: the players who sacrificed draw two; then each
/// returns a creature card of their own choice, you first.
#[test]
fn infernal_offering_sacrifices_draws_and_returns() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[SERRA_ANGEL])
            .graveyard(P0, &[GOBLIN_PIKER])
            .hand(P0, &[INFERNAL_OFFERING])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = choose(&play(&s, P0, &INFERNAL_OFFERING, vec![]), P0, vec![bears]);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (2, 2));
    let piker = s.find_in_graveyard(P0, &GOBLIN_PIKER).unwrap();
    // P1 sees that choice before theirs.
    let s = choose(&s, P0, vec![piker]);
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P1, vec![angel]);
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
    assert!(s.find_on_battlefield(P0, &GOBLIN_PIKER).is_some());
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_some(),
        "sacrificed and returned"
    );
}

/// Infernal Offering: with no creature you sacrifice none and draw none
/// (the ruling); the other half still happens.
#[test]
fn infernal_offering_draws_only_for_who_sacrificed() {
    let s = plenty(
        Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL])
            .graveyard(P0, &[GOBLIN_PIKER])
            .hand(P0, &[INFERNAL_OFFERING])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
    )
    .build();
    let s = play(&s, P0, &INFERNAL_OFFERING, vec![]);
    let piker = s.find_in_graveyard(P0, &GOBLIN_PIKER).unwrap();
    let s = choose(&s, P0, vec![piker]);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (0, 2));
    assert!(s.find_on_battlefield(P0, &GOBLIN_PIKER).is_some());
}
