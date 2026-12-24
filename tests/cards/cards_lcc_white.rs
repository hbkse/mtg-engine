//! Behaviour tests for The Lost Caverns of Ixalan Commander (LCC) white
//! cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn creature(name: &str, types: &[&str], cost: &str, power: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        cost,
        types,
        power,
        4,
    )
}

fn count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

/// Bronzebeak Foragers: "When this creature enters, for each opponent,
/// exile up to one target nonland permanent that player controls until this
/// creature leaves the battlefield. {X}{W}: Put target card with mana value
/// X exiled with this creature into its owner's graveyard. You gain X life."
#[test]
fn bronzebeak_foragers_buries_what_it_exiled() {
    let s = Scenario::new()
        .hand(P0, &[BRONZEBEAK_FORAGERS, MURDER])
        .battlefield(P0, &[MIND_STONE])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .exile(P1, &[SILVERCOAT_LION])
        .mana(P0, ManaType::White, 4)
        .build();
    let entered = resolve_top(&cast(
        &s,
        P0,
        &BRONZEBEAK_FORAGERS,
        vec![],
        Payment::from_pool(),
    ));
    let target = |s: &GameState, id: ObjectId| {
        apply(
            s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(id)],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(target(&entered, bf(&s, P0, &MIND_STONE)).is_err());
    assert!(target(&entered, bf(&s, P1, &FOREST)).is_err(), "nonland");
    let none = resolve_stack(&choose_targets(&entered, P0, vec![]));
    assert_eq!(count(&none, P1, "Grizzly Bears"), 1, "up to one");
    let s = resolve_top(&target(&entered, bf(&s, P1, &GRIZZLY_BEARS)).unwrap());
    assert_eq!(count(&s, P1, "Grizzly Bears"), 0);

    // Leaving returns it to its owner.
    let foragers = bf(&s, P0, &BRONZEBEAK_FORAGERS);
    let murder = |s: &GameState| {
        let s = Scenario::new().mana(P0, ManaType::Black, 3).add_to(s);
        resolve_stack(&cast(
            &s,
            P0,
            &MURDER,
            vec![Target::Object(foragers)],
            Payment::from_pool(),
        ))
    };
    assert_eq!(count(&murder(&s), P1, "Grizzly Bears"), 1);

    let s = Scenario::new().mana(P0, ManaType::White, 3).add_to(&s);
    let i = ability_index(&s, foragers, "{X}{W}");
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let lion = exiled(&s, &SILVERCOAT_LION);
    let bury = |id: ObjectId, x: u32| {
        activate_x(
            &s,
            P0,
            foragers,
            i,
            vec![Target::Object(id)],
            Payment::from_pool(),
            x,
        )
    };
    assert!(bury(lion, 2).is_err(), "not exiled with it");
    assert!(bury(bears, 1).is_err(), "mana value X");
    let s = resolve_top(&bury(bears, 2).unwrap());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).life, 22);
    // It left exile: it doesn't come back.
    let s = murder(&s);
    assert_eq!(count(&s, P1, "Grizzly Bears"), 0);
}

/// Charismatic Conqueror: "Whenever an artifact or creature an opponent
/// controls enters untapped, they may tap that permanent. If they don't,
/// you create a 1/1 white Vampire creature token with lifelink."
#[test]
fn charismatic_conqueror_taps_or_recruits() {
    let build = |card: OracleId| {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[CHARISMATIC_CONQUEROR])
            .hand(P1, std::slice::from_ref(&card))
            .mana(P1, ManaType::Black, 2)
            .mana(P1, ManaType::Green, 2)
            .build()
    };
    let enters = |card: OracleId| {
        resolve_top(&cast(
            &build(card.clone()),
            P1,
            &card,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = resolve_top(&enters(GRIZZLY_BEARS));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let Some(Decision::EffectChoice { player, .. }) = &s.pending else {
        panic!("{:?}", s.pending);
    };
    assert_eq!(*player, P1, "they choose");
    let tapped = option(&s, P1, 0);
    assert!(tapped.object(bears).unwrap().tapped);
    assert_eq!(count(&tapped, P0, "Vampire Token"), 0);
    let declined = option(&s, P1, 1);
    assert!(!declined.object(bears).unwrap().tapped);
    let vampire = declined
        .find_on_battlefield_named(P0, "Vampire Token")
        .unwrap();
    assert!(declined.has_keyword(vampire, Keyword::Lifelink));

    // Tapped by the time the ability resolves: they can't tap it.
    let s = enters(MIND_STONE);
    let stone = bf(&s, P1, &MIND_STONE);
    assert_eq!(s.priority, Some(P1));
    let s = activate(&s, P1, stone, 0, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(count(&s, P0, "Vampire Token"), 1);

    // Enters tapped: no trigger.
    assert!(enters(DIREGRAF_GHOUL).stack.is_empty());
}

/// Your own creatures don't trigger it.
#[test]
fn charismatic_conqueror_ignores_your_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[CHARISMATIC_CONQUEROR])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
}

/// Elenda's Hierophant: "Whenever you gain life, put a +1/+1 counter on
/// this creature. When this creature dies, create X 1/1 white Vampire
/// creature tokens with lifelink, where X is its power."
#[test]
fn elendas_hierophant_grows_and_leaves_vampires() {
    let s = Scenario::new()
        .battlefield(P0, &[ELENDAS_HIEROPHANT])
        .hand(P0, &[REVITALIZE, MURDER])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let hierophant = bf(&s, P0, &ELENDAS_HIEROPHANT);
    let s = resolve_stack(&cast(&s, P0, &REVITALIZE, vec![], Payment::from_pool()));
    // Three life at once is one counter.
    assert_eq!(pt(&s, hierophant), (2, 2));
    let s = Scenario::new().mana(P0, ManaType::Black, 3).add_to(&s);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(hierophant)],
        Payment::from_pool(),
    ));
    assert_eq!(count(&s, P0, "Vampire Token"), 2);
}

/// From the Rubble: "At the beginning of your end step, return target
/// creature card of the chosen type from your graveyard to the battlefield
/// with a finality counter on it."
#[test]
fn from_the_rubble_returns_the_chosen_type() {
    let s = Scenario::new()
        .hand(P0, &[FROM_THE_RUBBLE])
        .graveyard(P0, &[VAMPIRE_INTERLOPER, VAMPIRE_NEONATE, GRIZZLY_BEARS])
        .graveyard(P1, &[VAMPIRE_INTERLOPER])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FROM_THE_RUBBLE,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Vampire");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.turn.step, Step::End);
    let target = |id: ObjectId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(id)],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(target(s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap()).is_err());
    assert!(target(s.find_in_graveyard(P1, &VAMPIRE_INTERLOPER).unwrap()).is_err());
    let s = resolve_top(&target(s.find_in_graveyard(P0, &VAMPIRE_INTERLOPER).unwrap()).unwrap());
    let interloper = bf(&s, P0, &VAMPIRE_INTERLOPER);
    assert_eq!(
        s.object(interloper)
            .unwrap()
            .counter(&CounterKind::finality()),
        1
    );
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(interloper)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &VAMPIRE_INTERLOPER).is_none());
    exiled(&s, &VAMPIRE_INTERLOPER);
}

/// Illustrious Wanderglyph: with the city's blessing, other artifact
/// creatures you control get +2/+2; a Gnome at the beginning of each upkeep.
#[test]
fn illustrious_wanderglyph_makes_and_grows_gnomes() {
    let scenario = |forests: usize| {
        Scenario::new()
            .battlefield(P0, &[ILLUSTRIOUS_WANDERGLYPH, GRIZZLY_BEARS])
            .battlefield(P0, &vec![FOREST; forests])
    };
    // Each upkeep, the opponent's too.
    let s = resolve_top(&at_upkeep_of(scenario(0), P0));
    let gnome = s.find_on_battlefield_named(P0, "Gnome Token").unwrap();
    assert_eq!(pt(&s, gnome), (1, 1), "three permanents");
    // The Gnome is the tenth permanent.
    let s = resolve_top(&at_upkeep_of(scenario(7), P1));
    let gnome = s.find_on_battlefield_named(P0, "Gnome Token").unwrap();
    assert_eq!(pt(&s, gnome), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &ILLUSTRIOUS_WANDERGLYPH)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
}

/// March of the Canonized: "When this enchantment enters, create X 1/1
/// white Vampire creature tokens with lifelink."
#[test]
fn march_of_the_canonized_makes_x_vampires() {
    let s = Scenario::new()
        .hand(P0, &[MARCH_OF_THE_CANONIZED])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = cast_x(
        &s,
        P0,
        &MARCH_OF_THE_CANONIZED,
        vec![],
        3,
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert_eq!(count(&s, P0, "Vampire Token"), 3);
}

/// "At the beginning of your upkeep, if your devotion to white and black is
/// seven or greater, create a 4/3 ... Vampire Demon": a white-black hybrid
/// symbol counts once.
#[test]
fn march_of_the_canonized_rewards_devotion() {
    let upkeep = |cost: &str| {
        at_upkeep_of(
            Scenario::new()
                .battlefield(P0, &[MARCH_OF_THE_CANONIZED])
                .permanent(P0, creature("Zealot", &["Human"], cost, 1)),
            P0,
        )
    };
    let s = resolve_top(&upkeep("{2}{W}{W/B}{W/B}{B}{B}"));
    let demon = s
        .find_on_battlefield_named(P0, "Vampire Demon Token")
        .unwrap();
    assert_eq!(pt(&s, demon), (4, 3));
    assert!(s.has_keyword(demon, Keyword::Flying));
    assert!(upkeep("{2}{W}{W/B}{W/B}{B}").stack.is_empty(), "six");
}

/// Redemption Choir: "Coven — Whenever this creature enters or attacks, if
/// you control three or more creatures with different powers, return target
/// permanent card with mana value 3 or less from your graveyard to the
/// battlefield."
#[test]
fn redemption_choir_returns_a_cheap_permanent() {
    let build = |power: i32| {
        Scenario::new()
            .permanent(P0, creature("Elder", &["Human"], "{1}", power))
            .permanent(P0, creature("Child", &["Human"], "{1}", 1))
            .graveyard(P0, &[MIND_STONE, SERRA_ANGEL, SHOCK])
    };
    let enter = |power: i32| {
        let s = build(power)
            .hand(P0, &[REDEMPTION_CHOIR])
            .mana(P0, ManaType::White, 4)
            .build();
        resolve_top(&cast(
            &s,
            P0,
            &REDEMPTION_CHOIR,
            vec![],
            Payment::from_pool(),
        ))
    };
    // Powers 3, 3 and 1: no coven.
    let s = enter(3);
    assert!(s.stack.is_empty() && s.pending.is_none());
    let s = enter(2);
    let target = |s: &GameState, card: &OracleId| {
        apply(
            s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(s.find_in_graveyard(P0, card).unwrap())],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(target(&s, &SERRA_ANGEL).is_err(), "mana value 5");
    assert!(target(&s, &SHOCK).is_err(), "not a permanent card");
    let s = resolve_top(&target(&s, &MIND_STONE).unwrap());
    assert_eq!(count(&s, P0, "Mind Stone"), 1);

    // Attacking too; without coven as it resolves, nothing returns.
    let s = build(2)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[REDEMPTION_CHOIR])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let choir = bf(&s, P0, &REDEMPTION_CHOIR);
    let s = target(&attack(&s, P0, &[choir], P1), &MIND_STONE).unwrap();
    assert_eq!(count(&resolve_top(&s), P0, "Mind Stone"), 1);
    let child = s.find_on_battlefield_named(P0, "Child").unwrap();
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(child)],
        Payment::from_pool(),
    );
    assert_eq!(count(&resolve_stack(&s), P0, "Mind Stone"), 0);
}

/// Ruling: with the permanent gone as the ability resolves, they can't
/// choose to tap it, so you create the Vampire.
#[test]
fn charismatic_conqueror_recruits_when_the_permanent_is_gone() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CHARISMATIC_CONQUEROR])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &SHOCK, vec![bears], Payment::from_pool()));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(count(&s, P0, "Vampire Token"), 1);
}
