//! Behaviour tests for the multicolor Star Trek Commander (TRC) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn charges(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named("charge".into()))
}

/// A creature with this name, these subtypes and no abilities.
fn dude(name: &str, types: &[&str], power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{2}", types, power, toughness)
}

/// A {0} sorcery with this effect.
fn sorcery(name: &str, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(name), name, "{0}").spell(vec![], effect)
}

/// "Draw two cards."
fn two_cards() -> CardDefinition {
    sorcery("Two Cards", Effect::draw(2))
}

/// The permanent with this name.
fn named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("no {name} on {player:?}'s battlefield"))
}

/// Casts the card of this name from hand, paid from the pool.
fn cast_named(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let card = s
        .find_in_hand_named(player, name)
        .unwrap_or_else(|| panic!("no {name} in hand"));
    cast_from(s, player, card, targets, Payment::from_pool()).unwrap_or_else(|e| panic!("{e}"))
}

/// Tokens `player` controls with this creature or artifact type.
fn tokens(s: &GameState, player: PlayerId, subtype: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.is_token)
        .map(|o| o.id)
        .filter(|id| s.characteristics(*id).unwrap().has_subtype(subtype))
        .collect()
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn hand(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

/// Whether choosing these targets for the pending decision is refused.
fn refused(s: &GameState, targets: Vec<Target>) -> bool {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "{:?}",
        s.pending
    );
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// The candidates of the pending choice of cards.
fn offered(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a choice of cards, got {other:?}"),
    }
}

/// Attacks with these creatures, the attack triggers left on the stack.
fn attacking(s: &GameState, attackers: &[ObjectId]) -> GameState {
    attack(&to_declare_attackers(s), P0, attackers, P1)
}

/// Attacks only the planeswalker.
fn attack_planeswalker(s: &GameState, attacker: ObjectId, walker: ObjectId) -> GameState {
    act(
        &to_declare_attackers(s),
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker,
                target: AttackTarget::Planeswalker(walker),
            }],
        )
        .build(),
    )
}

/// Declares no blocks and stops once combat damage has been dealt.
fn damage_dealt(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::CombatDamage && (s.priority.is_some() || s.pending.is_some())
    })
}

/// The top card of the player's library.
fn top(s: &GameState, p: PlayerId) -> ObjectId {
    *s.player(p).library.first().expect("a card in the library")
}

/// Alexander, Ship's Fool: "{T}: Each player reveals the top card of their
/// library, then draws a card. Alexander deals X damage to a random opponent,
/// where X is the greatest mana value among cards revealed this way."
#[test]
fn alexander_burns_for_the_greatest_mana_value_revealed() {
    let run = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[ALEXANDER_SHIPS_FOOL])
            .library(P0, mine)
            .library(P1, theirs)
            .build();
        let s = use_ability(&s, P0, &ALEXANDER_SHIPS_FOOL, "random opponent", vec![]).unwrap();
        let s = resolve_top(&s);
        assert_eq!((hand(&s, P0), hand(&s, P1)), (1, 1), "each draws");
        assert_eq!(life(&s, P0), 20);
        life(&s, P1)
    };
    // Serra Angel's 5, whoever revealed it; an {X} card counts X as 0.
    assert_eq!(run(&[SERRA_ANGEL, FOREST], &[BEAR_CUB, FOREST]), 15);
    assert_eq!(run(&[FOREST, SERRA_ANGEL], &[SERRA_ANGEL, FOREST]), 15);
    assert_eq!(run(&[FIREBALL, SERRA_ANGEL], &[FOREST, FOREST]), 19);
    assert_eq!(run(&[FOREST, SERRA_ANGEL], &[FOREST, SERRA_ANGEL]), 20);
}

/// B'Elanna Torres, Scrapper: "{2}, {T}: Surveil 2, then you may reveal the
/// top card of your library. If an artifact card is revealed this way, draw a
/// card. If you don't draw a card this way, put two +1/+1 counters on
/// B'Elanna Torres."
#[test]
fn belanna_torres_draws_an_artifact_or_grows() {
    let start = Scenario::new()
        .battlefield(P0, &[BELANNA_TORRES_SCRAPPER])
        .mana(P0, ManaType::Colorless, 2)
        .library(P0, &[SOL_RING, FOREST, FOREST, FOREST])
        .build();
    let torres = bf(&start, P0, &BELANNA_TORRES_SCRAPPER);
    let s =
        resolve_top(&use_ability(&start, P0, &BELANNA_TORRES_SCRAPPER, "Surveil", vec![]).unwrap());
    let ring = top(&s, P0);
    // The artifact card kept on top and revealed: draw it.
    let kept = keep_all(&s);
    let drew = option(&kept, P0, 1);
    assert!(drew.find_in_hand(P0, &SOL_RING).is_some());
    assert_eq!((hand(&drew, P0), plus(&drew, torres)), (1, 0));
    // Not revealed: no card, two counters.
    let declined = option(&kept, P0, 0);
    assert_eq!((hand(&declined, P0), plus(&declined, torres)), (0, 2));
    // Surveilled away, a land is revealed: no card, two counters.
    let land = option(&choose(&s, P0, vec![ring]), P0, 1);
    assert_eq!((hand(&land, P0), plus(&land, torres)), (0, 2));
    assert_eq!(land.player(P0).library.len(), 3);
}

/// Captain Janeway, Endgame: "Whenever one or more Officers you control deal
/// combat damage to a player, you draw a card and create a 1/1 red Officer
/// creature token."
#[test]
fn captain_janeway_draws_once_for_all_officers() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPTAIN_JANEWAY_ENDGAME, STARFLEET_CREW, BEAR_CUB])
        .unknown_library(P0, 5)
        .build();
    let [janeway, crew, bear] =
        [CAPTAIN_JANEWAY_ENDGAME, STARFLEET_CREW, BEAR_CUB].map(|c| bf(&s, P0, &c));
    let hit = damage_dealt(&attacking(&s, &[janeway, crew]));
    assert_eq!(hit.stack.len(), 1, "once for both");
    let hit = resolve_stack(&hit);
    assert_eq!(hand(&hit, P0), 1);
    let made = tokens(&hit, P0, "Officer");
    assert_eq!(made.len(), 1);
    assert_eq!(pt(&hit, made[0]), (1, 1));
    // Not for a creature that isn't an Officer.
    assert!(damage_dealt(&attacking(&s, &[bear])).stack.is_empty());
}

/// Captain Janeway, Endgame: "{2}, Tap an untapped creature you control:
/// Captain Janeway can't be blocked this turn." Ruling: any untapped
/// creature you control, one that just came under your control included.
#[test]
fn captain_janeway_becomes_unblockable_by_tapping_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPTAIN_JANEWAY_ENDGAME])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MEMNITE])
        .battlefield(P0, &[FOREST, FOREST])
        .build();
    let janeway = bf(&s, P0, &CAPTAIN_JANEWAY_ENDGAME);
    let lands = s.find_all_on_battlefield(P0, &FOREST);
    let s = play(&s, P0, &MEMNITE, vec![]);
    let memnite = bf(&s, P0, &MEMNITE);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, janeway, "can't be blocked");
    let paying = |tapped: ObjectId| Payment {
        additional: vec![AdditionalCost::Tap(vec![tapped])],
        ..Payment::tap(&lands)
    };
    assert!(
        activate(&s, P0, janeway, i, vec![], paying(theirs)).is_err(),
        "a creature you control"
    );
    let blocked = |s: &GameState| {
        let s = to_declare_blockers(&attacking(s, &[janeway]));
        try_declare_blocks(&s, P1, &[(theirs, janeway)]).is_ok()
    };
    assert!(blocked(&s), "without the ability she can be");
    let s = resolve_top(&activate(&s, P0, janeway, i, vec![], paying(memnite)).unwrap());
    assert!(s.object(memnite).unwrap().tapped);
    assert!(!blocked(&s));
}

/// Captain Kirk, Boldly Going: "Spacecraft creatures you control get +3/+3."
#[test]
fn captain_kirk_pumps_spacecraft_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPTAIN_KIRK_BOLDLY_GOING, ENTERPRISE_NX_01, BEAR_CUB])
        .counters(
            P0,
            &ENTERPRISE_NX_01,
            CounterKind::Named("charge".into()),
            6,
        )
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &ENTERPRISE_NX_01)), (7, 6));
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &CAPTAIN_KIRK_BOLDLY_GOING)), (3, 4));
}

/// Captain Kirk, Boldly Going: "Whenever Captain Kirk enters or attacks,
/// search your library and/or graveyard for a basic land card or a card named
/// Starship Enterprise, reveal it, and put it into your hand. If you search
/// your library this way, shuffle."
#[test]
fn captain_kirk_finds_a_basic_land_or_the_starship_enterprise() {
    let ship = || {
        CardDefinition::artifact(OracleId::new("ship"), "Starship Enterprise", "{5}")
            .with_subtypes(&["Spacecraft"])
    };
    let s = Scenario::new()
        .hand(P0, &[CAPTAIN_KIRK_BOLDLY_GOING])
        .library(P0, &[PLAINS, DRYAD_ARBOR, BEAR_CUB])
        .card_in_library(P0, ship())
        .graveyard(P0, &[ISLAND, SERRA_ANGEL])
        .unknown_library(P1, 5);
    let s = pool_for(s, P0, "{1}{G}{W}{U}").build();
    let entered = resolve_top(&play(&s, P0, &CAPTAIN_KIRK_BOLDLY_GOING, vec![]));
    // The library alone: the basic land or the ship, or nothing (701.23b).
    let library = option(&entered, P0, 0);
    let found = offered(&library);
    assert_eq!(found.len(), 2, "not the Dryad Arbor or the creature");
    for &card in &found {
        let s = choose(&library, P0, vec![card]);
        assert_eq!(hand(&s, P0), 1);
    }
    let nothing = choose(&library, P0, vec![]);
    assert_eq!(hand(&nothing, P0), 0);
    // The graveyard alone: a public zone, so the Island must be found.
    let graveyard = option(&entered, P0, 1);
    let island = graveyard.find_in_graveyard(P0, &ISLAND).unwrap();
    let graveyard = if graveyard.pending.is_some() {
        assert_eq!(offered(&graveyard), vec![island]);
        assert!(
            apply(
                &graveyard,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
        choose(&graveyard, P0, vec![island])
    } else {
        graveyard
    };
    assert!(graveyard.find_in_hand(P0, &ISLAND).is_some());
    // Both: any one of the three.
    let both = option(&entered, P0, 2);
    assert_eq!(offered(&both).len(), 3);
    let both = choose(&both, P0, vec![island]);
    assert_eq!((hand(&both, P0), both.player(P0).library.len()), (1, 4));
    // And when he attacks.
    let s = Scenario::new()
        .battlefield(P0, &[CAPTAIN_KIRK_BOLDLY_GOING])
        .library(P0, &[PLAINS])
        .build();
    let s = attacking(&s, &[bf(&s, P0, &CAPTAIN_KIRK_BOLDLY_GOING)]);
    assert_eq!(s.stack.len(), 1);
    // Nothing to find in the graveyard: nothing happens.
    let none = option(&resolve_top(&s), P0, 1);
    assert_eq!(hand(&none, P0), 0);
    assert!(none.stack.is_empty() && none.pending.is_none());
}

/// Chancellor Gorkon: "When Chancellor Gorkon dies, exile up to two target
/// creatures."
#[test]
fn chancellor_gorkon_exiles_up_to_two_creatures_as_he_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANCELLOR_GORKON, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .hand(P0, &[MURDER]);
    let s = pool_for(s, P0, "{1}{B}{B}").build();
    let gorkon = bf(&s, P0, &CHANCELLOR_GORKON);
    let bear = bf(&s, P0, &BEAR_CUB);
    let (angel, giant) = (bf(&s, P1, &SERRA_ANGEL), bf(&s, P1, &HILL_GIANT));
    let s = play(&s, P0, &MURDER, vec![obj(gorkon)]);
    assert!(refused(&s, vec![obj(angel), obj(giant), obj(bear)]));
    let two = resolve_top(&choose_targets(&s, P0, vec![obj(angel), obj(giant)]));
    assert_eq!(two.exile.len(), 2);
    assert!(two.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert!(none.exile.is_empty());
}

/// Chekov and McCoy: "Whenever you put one or more +1/+1 counters on Chekov
/// and McCoy, you may draw that many cards. Do this only once each turn."
#[test]
fn chekov_and_mccoy_draw_once_each_turn_for_the_counters() {
    let grow = |name: &str, n: i32| {
        CardDefinition::instant(OracleId::new(name), name, "{0}").spell(
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(n),
            },
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[CHEKOV_AND_MCCOY, BEAR_CUB])
        .card_in_hand(P0, grow("Three", 3))
        .card_in_hand(P0, grow("Two", 2))
        .card_in_hand(P1, grow("Theirs", 2))
        .unknown_library(P0, 9)
        .build();
    let duo = bf(&s, P0, &CHEKOV_AND_MCCOY);
    let other = resolve_top(&cast_named(
        &s,
        P0,
        "Three",
        vec![obj(bf(&s, P0, &BEAR_CUB))],
    ));
    assert!(other.stack.is_empty(), "only on Chekov and McCoy");
    // The opponent putting them there doesn't count.
    let passed = act(&s, GameAction::pass(P0));
    let theirs = resolve_top(&cast_named(&passed, P1, "Theirs", vec![obj(duo)]));
    assert_eq!(plus(&theirs, duo), 2);
    assert!(theirs.stack.is_empty(), "you put them");
    let three = resolve_top(&resolve_top(&cast_named(&s, P0, "Three", vec![obj(duo)])));
    let drew = option(&three, P0, 1);
    assert_eq!(hand(&drew, P0), 1 + 3);
    let again = resolve_top(&cast_named(&drew, P0, "Two", vec![obj(duo)]));
    assert!(again.stack.is_empty(), "once each turn");
    // Declining leaves it for the next counters.
    let declined = option(&three, P0, 0);
    let again = resolve_top(&resolve_top(&cast_named(
        &declined,
        P0,
        "Two",
        vec![obj(duo)],
    )));
    assert_eq!(hand(&option(&again, P0, 1), P0), 2);
}

/// Chief Kyle, Transporter Tech: "Landfall — Whenever a land you control
/// enters, exile up to one other target creature you control. Return that card
/// to the battlefield under its owner's control at the beginning of the next
/// end step."
#[test]
fn chief_kyle_beams_a_creature_out_until_the_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[CHIEF_KYLE_TRANSPORTER_TECH, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[FOREST])
        .build();
    let kyle = bf(&s, P0, &CHIEF_KYLE_TRANSPORTER_TECH);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = play_land(&s, P0, &FOREST);
    assert!(refused(&s, vec![obj(kyle)]), "another creature");
    assert!(
        refused(&s, vec![obj(bf(&s, P1, &SERRA_ANGEL))]),
        "you control"
    );
    assert!(
        resolve_stack(&choose_targets(&s, P0, vec![]))
            .exile
            .is_empty()
    );
    let gone = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert_eq!(gone.exile.len(), 1);
    let end = advance_until(&gone, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let back = resolve_top(&end);
    let new = bf(&back, P0, &BEAR_CUB);
    assert_ne!(new, bear);
    assert_eq!(plus(&back, new), 0);
}

/// Chief Kyle's rulings: a creature you control but don't own returns to its
/// owner; an exiled token doesn't return.
#[test]
fn chief_kyle_returns_a_creature_to_its_owner_and_no_token() {
    let s = Scenario::new()
        .battlefield(P0, &[CHIEF_KYLE_TRANSPORTER_TECH])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[ACT_OF_TREASON, FOREST])
        .permanent(P0, {
            let mut t = dude("Tokenling", &["Bird"], 1, 1);
            t.is_token = true;
            t
        });
    let s = pool_for(s, P0, "{2}{R}").build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = play(&s, P0, &ACT_OF_TREASON, vec![obj(angel)]);
    let landed = play_land(&s, P0, &FOREST);
    let finish = |target: ObjectId| {
        let s = resolve_top(&choose_targets(&landed, P0, vec![obj(target)]));
        resolve_top(&advance_until(&s, |s| {
            s.turn.step == Step::End && !s.stack.is_empty()
        }))
    };
    let s = finish(angel);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let s = finish(named(&landed, P0, "Tokenling"));
    assert!(s.find_on_battlefield_named(P0, "Tokenling").is_none());
}

/// Chief Montgomery Scott: "Strange new worlds — {6}, {T}: You may put a
/// creature or Spacecraft card from your hand onto the battlefield. It enters
/// with X additional +1/+1 counters on it if it's a creature and X additional
/// charge counters on it if it's a Spacecraft, where X is the number of
/// differently named lands you control."
#[test]
fn chief_montgomery_scott_beams_down_a_creature_or_spacecraft() {
    let both = CardDefinition::artifact(OracleId::new("Living Ship"), "Living Ship", "{7}")
        .with_subtypes(&["Spacecraft"])
        .also_type(CardType::Creature)
        .with_pt(1, 1);
    let s = Scenario::new()
        .battlefield(
            P0,
            &[CHIEF_MONTGOMERY_SCOTT, FOREST, FOREST, ISLAND, WASTES],
        )
        .hand(P0, &[SERRA_ANGEL, ENTERPRISE_NX_01, SOL_RING, PLAINS])
        .card_in_hand(P0, both)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s =
        resolve_top(&use_ability(&s, P0, &CHIEF_MONTGOMERY_SCOTT, "Strange new", vec![]).unwrap());
    assert_eq!(offered(&s).len(), 3, "not the Sol Ring or the Plains");
    let pick = |s: &GameState, card: ObjectId| resolve_stack(&choose(s, P0, vec![card]));
    let angel = pick(&s, s.find_in_hand(P0, &SERRA_ANGEL).unwrap());
    let id = bf(&angel, P0, &SERRA_ANGEL);
    assert_eq!((plus(&angel, id), charges(&angel, id)), (3, 0));
    let ship = pick(&s, s.find_in_hand(P0, &ENTERPRISE_NX_01).unwrap());
    let id = bf(&ship, P0, &ENTERPRISE_NX_01);
    assert_eq!((plus(&ship, id), charges(&ship, id)), (0, 3));
    let living = pick(&s, s.find_in_hand_named(P0, "Living Ship").unwrap());
    let id = named(&living, P0, "Living Ship");
    assert_eq!((plus(&living, id), charges(&living, id)), (3, 3));
    assert_eq!(hand(&choose(&s, P0, vec![]), P0), 5, "you may");
}

/// Cmdr. Troi, Outgoing Empath: "{T}: Target opponent whose turn it is may
/// cast a spell from their hand without paying its mana cost. If they do, you
/// copy that spell. You may choose new targets for the copy. If they don't,
/// you draw a card."
#[test]
fn cmdr_troi_copies_the_spell_or_draws() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CMDR_TROI_OUTGOING_EMPATH])
        .hand(P1, &[LIGHTNING_BOLT, SERRA_ANGEL, FOREST])
        .hand(P0, &[SHOCK])
        .unknown_library(P0, 3)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = use_ability(
        &s,
        P0,
        &CMDR_TROI_OUTGOING_EMPATH,
        "whose turn",
        vec![Target::Player(P1)],
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { player: P1, .. })),
        "{:?}",
        s.pending
    );
    // They cast Lightning Bolt at Troi's controller; the copy may be aimed
    // elsewhere, and resolves first.
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let chosen = choose(&s, P1, vec![bolt]);
    let cast = cast_from(&chosen, P1, bolt, vec![Target::Player(P0)], free()).unwrap();
    let copied = choose_targets(&cast, P0, vec![Target::Player(P1)]);
    assert_eq!(copied.stack.len(), 2);
    assert_eq!(hand(&copied, P0), 1, "no card");
    let first = resolve_top(&copied);
    assert_eq!((life(&first, P0), life(&first, P1)), (20, 17));
    let second = resolve_top(&first);
    assert_eq!((life(&second, P0), life(&second, P1)), (17, 17));
    // A creature spell: your copy becomes a token.
    let angel = s.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    let cast =
        resolve_stack(&cast_from(&choose(&s, P1, vec![angel]), P1, angel, vec![], free()).unwrap());
    assert!(cast.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(cast.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    // They don't.
    let declined = choose(&s, P1, vec![]);
    assert_eq!(hand(&declined, P0), 2);
    let declined = option(&chosen, P1, 0);
    assert_eq!(hand(&declined, P0), 2);
    assert!(declined.stack.is_empty());
}

/// Cmdr. Troi: only an opponent whose turn it is can be the target; with no
/// spell to cast, you draw.
#[test]
fn cmdr_troi_needs_the_opponents_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[CMDR_TROI_OUTGOING_EMPATH])
        .build();
    let on = |s: &GameState, p: PlayerId| {
        use_ability(
            s,
            P0,
            &CMDR_TROI_OUTGOING_EMPATH,
            "whose turn",
            vec![Target::Player(p)],
        )
    };
    assert!(on(&s, P1).is_err());
    assert!(on(&s, P0).is_err());
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CMDR_TROI_OUTGOING_EMPATH])
        .hand(P1, &[FOREST])
        .unknown_library(P0, 3)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&on(&s, P1).unwrap());
    let s = if s.pending.is_some() {
        option(&s, P1, 0)
    } else {
        s
    };
    assert_eq!(hand(&s, P0), 1);
}

/// Collective Override: "Choose one. If you control a commander as you cast
/// this spell, you may choose both instead. • Create a 1/1 colorless Borg
/// artifact creature token for each attacking creature. • Draw a card for each
/// attacking creature."
#[test]
fn collective_override_counts_attacking_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT, SERRA_ANGEL])
        .battlefield(P0, &[ISLAND, ISLAND, PLAINS, PLAINS])
        .hand(P0, &[COLLECTIVE_OVERRIDE])
        .unknown_library(P0, 5)
        .build();
    let attackers = [bf(&s, P1, &BEAR_CUB), bf(&s, P1, &HILL_GIANT)];
    let mut lands = s.find_all_on_battlefield(P0, &ISLAND);
    lands.extend(s.find_all_on_battlefield(P0, &PLAINS));
    let s = act(&attack(&s, P1, &attackers, P0), GameAction::pass(P1));
    let mode = |m| {
        resolve_top(&cast_mode(
            &s,
            P0,
            &COLLECTIVE_OVERRIDE,
            vec![],
            Payment::tap(&lands),
            Some(m),
        ))
    };
    let borg = mode(0);
    let made = tokens(&borg, P0, "Borg");
    assert_eq!((made.len(), hand(&borg, P0)), (2, 0));
    assert_eq!(pt(&borg, made[0]), (1, 1));
    let drew = mode(1);
    assert_eq!((tokens(&drew, P0, "Borg").len(), hand(&drew, P0)), (0, 2));
    // No commander: not both.
    let card = s.find_in_hand(P0, &COLLECTIVE_OVERRIDE).unwrap();
    let both = GameAction::cast(P0, card)
        .modes(vec![0, 1])
        .payment(Payment::tap(&lands))
        .build();
    assert!(apply(&s, both, &ApplyFlags::NONE).is_err());
}

/// Commander Spock: "Strange new worlds — Whenever Commander Spock enters or
/// attacks, reveal the top card of your library. You may cast that card
/// without paying its mana cost if that spell's mana value is equal to or less
/// than the number of differently named lands you control. If it's a land
/// card, you may put it onto the battlefield tapped. If that card is still on
/// top of your library, draw a card."
#[test]
fn commander_spock_plays_the_top_card_or_draws_it() {
    let position = |library: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[COMMANDER_SPOCK, FOREST, FOREST, ISLAND])
            .library(P0, library)
            .build();
        resolve_top(&attacking(&s, &[bf(&s, P0, &COMMANDER_SPOCK)]))
    };
    // Bear Cub costs 2, and two differently named lands: cast it.
    let s = position(&[BEAR_CUB, MOUNTAIN]);
    let cub = top(&s, P0);
    let cast = cast_from(&s, P0, cub, vec![], free()).unwrap();
    assert_eq!(cast.stack.len(), 1);
    assert_eq!(hand(&cast, P0), 0, "no longer on top: no card");
    let cast = resolve_top(&cast);
    assert!(cast.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // Not cast: draw it.
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(declined.player(P0).library.len(), 1);
    // Too expensive: drawn without a choice.
    let s = position(&[HILL_GIANT, MOUNTAIN]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    // A land: onto the battlefield tapped, or drawn.
    let s = position(&[MOUNTAIN, PLAINS]);
    let put = option(&s, P0, 1);
    let land = bf(&put, P0, &MOUNTAIN);
    assert!(put.object(land).unwrap().tapped);
    assert_eq!((hand(&put, P0), put.player(P0).library.len()), (0, 1));
    let kept = option(&s, P0, 0);
    assert!(kept.find_in_hand(P0, &MOUNTAIN).is_some());
    assert_eq!(kept.player(P0).library.len(), 1);
    // An empty library: no card to reveal or draw, so nobody loses.
    let s = position(&[]);
    let s = act(&s, GameAction::pass(P0));
    assert!(!s.is_finished());
}

/// Commander Spock's rulings: X is 0 in the revealed card's mana value and for
/// the spell; and the ability triggers as he enters.
#[test]
fn commander_spock_casts_an_x_spell_with_x_zero() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[COMMANDER_SPOCK])
        .library(P0, &[FIREBALL, FOREST]);
    let s = pool_for(s, P0, "{2}{G}{W}{U}").build();
    let s = resolve_top(&play(&s, P0, &COMMANDER_SPOCK, vec![]));
    let card = top(&s, P0);
    let with_x = |x| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Player(P1)])
                .x(x)
                .payment(free())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(with_x(3).is_err());
    let s = resolve_stack(&with_x(0).unwrap());
    assert_eq!(life(&s, P1), 20);
    assert!(s.find_in_graveyard(P0, &FIREBALL).is_some());
}

/// Commander William Riker: "Vigilance, haste. {1}, {T}: You and target
/// opponent each draw two cards."
#[test]
fn commander_william_riker_draws_for_both_players() {
    let s = Scenario::new()
        .hand(P0, &[COMMANDER_WILLIAM_RIKER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    let s = pool_for(s, P0, "{2}{R}{W}").build();
    let s = play(&s, P0, &COMMANDER_WILLIAM_RIKER, vec![]);
    let draw = |p| {
        use_ability(
            &s,
            P0,
            &COMMANDER_WILLIAM_RIKER,
            "each draw",
            vec![Target::Player(p)],
        )
    };
    assert!(draw(P0).is_err(), "an opponent");
    let s = resolve_top(&draw(P1).unwrap());
    assert_eq!((hand(&s, P0), hand(&s, P1)), (2, 2));
}

/// Curzon Dax, Bound by Blood: "Whenever another Klingon or Warrior you
/// control dies, Curzon Dax deals 1 damage to each opponent. When Curzon Dax
/// dies, you may put a creature card with mana value 3 or less from your hand
/// onto the battlefield."
#[test]
fn curzon_dax_avenges_klingons_and_brings_a_successor() {
    let s = Scenario::new()
        .battlefield(P0, &[CURZON_DAX_BOUND_BY_BLOOD, BEAR_CUB])
        .permanent(P0, dude("A Klingon", &["Klingon"], 1, 1))
        .permanent(P0, dude("A Warrior", &["Human", "Warrior"], 1, 1))
        .permanent(P1, dude("Their Klingon", &["Klingon"], 1, 1))
        .hand(P0, &[MURDER, GRIZZLY_BEARS, SERRA_ANGEL, SOL_RING]);
    let s = pool_for(s, P0, "{1}{B}{B}").build();
    let kill = |victim: ObjectId| play(&s, P0, &MURDER, vec![obj(victim)]);
    for (player, name, damage) in [
        (P0, "A Klingon", 1),
        (P0, "A Warrior", 1),
        (P0, "Bear Cub", 0),
        (P1, "Their Klingon", 0),
    ] {
        let s = resolve_stack(&kill(named(&s, player, name)));
        assert_eq!(life(&s, P1), 20 - damage, "{name}");
        assert_eq!(life(&s, P0), 20);
    }
    // His own death: only the second ability.
    let died = kill(bf(&s, P0, &CURZON_DAX_BOUND_BY_BLOOD));
    assert_eq!(died.stack.len(), 1);
    let died = resolve_top(&died);
    let bears = died.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(offered(&died), vec![bears]);
    let put = choose(&died, P0, vec![bears]);
    assert!(put.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(hand(&choose(&died, P0, vec![]), P0), 3, "you may");
}

/// Deliver from Chaos: "Exile target artifact or creature. Create X 1/1
/// colorless Borg artifact creature tokens, where X is that permanent's mana
/// value." Ruling: with an illegal target it creates nothing.
#[test]
fn deliver_from_chaos_makes_a_borg_for_each_mana() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, SOL_RING, FOREST])
        .hand(P0, &[DELIVER_FROM_CHAOS])
        .hand(P1, &[UNSUMMON])
        .mana(P1, ManaType::Blue, 1);
    let s = pool_for(s, P0, "{3}{W}{B}").build();
    let borgs = |target: ObjectId| {
        let s = play(&s, P0, &DELIVER_FROM_CHAOS, vec![obj(target)]);
        assert_eq!(s.exile.len(), 1);
        tokens(&s, P0, "Borg").len()
    };
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert_eq!(borgs(angel), 5);
    assert_eq!(borgs(bf(&s, P1, &SOL_RING)), 1);
    let land = bf(&s, P1, &FOREST);
    assert!(
        try_cast(
            &s,
            P0,
            &DELIVER_FROM_CHAOS,
            vec![obj(land)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast(
        &s,
        P0,
        &DELIVER_FROM_CHAOS,
        vec![obj(angel)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(
        &s,
        P1,
        &UNSUMMON,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(tokens(&s, P0, "Borg").is_empty());
}

/// Hugh, First of Many: "Artifact spells you cast have replicate {2}{U}."
/// Each copy becomes a token.
#[test]
fn hugh_replicates_artifact_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[HUGH_FIRST_OF_MANY])
        .hand(P0, &[SOL_RING, BEAR_CUB]);
    let s = plenty(s, P0).build();
    let paying = |times| Payment {
        additional: vec![AdditionalCost::Replicate { instance: 0, times }],
        ..Payment::from_pool()
    };
    let twice = cast(&s, P0, &SOL_RING, vec![], paying(2));
    let spent = s.player(P0).mana_pool.total() - twice.player(P0).mana_pool.total();
    assert_eq!(spent, 7, "{{1}} and {{2}}{{U}} twice");
    let twice = resolve_stack(&twice);
    let rings = twice.find_all_on_battlefield(P0, &SOL_RING);
    assert_eq!(rings.len(), 3);
    let made = rings
        .iter()
        .filter(|id| twice.object(**id).unwrap().card.is_token)
        .count();
    assert_eq!(made, 2);
    assert!(
        try_cast(&s, P0, &BEAR_CUB, vec![], paying(1)).is_err(),
        "an artifact spell"
    );
}

/// Jean-Luc Picard, Luminary: "Whenever another historic permanent you control
/// with mana value 3 or greater enters, draw a card."
#[test]
fn jean_luc_picard_draws_for_historic_permanents() {
    let position = |card: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[JEAN_LUC_PICARD_LUMINARY])
            .hand(P0, std::slice::from_ref(&card))
            .unknown_library(P0, 3);
        let s = plenty(s, P0).build();
        let s = resolve_stack(&play(&s, P0, &card, vec![]));
        hand(&s, P0)
    };
    // A legendary creature and a Saga of mana value 3 or more; not a
    // cheap artifact or a creature that's neither.
    assert_eq!(position(CHANCELLOR_GORKON), 1);
    assert_eq!(position(HISTORY_OF_BENALIA), 1);
    assert_eq!(position(SOL_RING), 0);
    assert_eq!(position(SERRA_ANGEL), 0);
    // Himself: not another.
    let s = Scenario::new()
        .hand(P0, &[JEAN_LUC_PICARD_LUMINARY])
        .unknown_library(P0, 3);
    let s = plenty(s, P0).build();
    assert!(
        play(&s, P0, &JEAN_LUC_PICARD_LUMINARY, vec![])
            .stack
            .is_empty()
    );
}

/// Jean-Luc Picard, Luminary: "Seek out — Whenever you draw your second card
/// each turn, put a +1/+1 counter on up to one other target creature and two
/// charge counters on up to one target Spacecraft."
#[test]
fn jean_luc_picard_rewards_the_second_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[JEAN_LUC_PICARD_LUMINARY, BEAR_CUB, ENTERPRISE_NX_01])
        .card_in_hand(P0, two_cards())
        .card_in_hand(P0, two_cards())
        .unknown_library(P0, 9)
        .counters(
            P0,
            &ENTERPRISE_NX_01,
            CounterKind::Named("charge".into()),
            6,
        )
        .build();
    let [picard, bear, ship] =
        [JEAN_LUC_PICARD_LUMINARY, BEAR_CUB, ENTERPRISE_NX_01].map(|c| bf(&s, P0, &c));
    let s = resolve_top(&cast_named(&s, P0, "Two Cards", vec![]));
    assert!(
        refused(&s, vec![obj(picard), obj(ship)]),
        "another creature"
    );
    assert!(refused(&s, vec![obj(bear), obj(bear)]), "a Spacecraft");
    let both = resolve_top(&choose_targets(&s, P0, vec![obj(bear), obj(ship)]));
    assert_eq!((plus(&both, bear), charges(&both, ship)), (1, 8));
    // The same Spacecraft creature for both.
    let one = resolve_top(&choose_targets(&s, P0, vec![obj(ship), obj(ship)]));
    assert_eq!((plus(&one, ship), charges(&one, ship)), (1, 8));
    // Only the Spacecraft.
    let one = resolve_top(&choose_targets(&s, P0, vec![Target::Unchosen, obj(ship)]));
    assert_eq!((plus(&one, ship), charges(&one, ship)), (0, 8));
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert_eq!((plus(&none, bear), charges(&none, ship)), (0, 6));
    // The third and fourth cards don't trigger it.
    let more = resolve_top(&cast_named(&none, P0, "Two Cards", vec![]));
    assert!(more.stack.is_empty());
}

/// Jean-Luc, Mon Capitaine: "Federation — Faeries you control enter with an
/// additional +1/+1 counter on them for each creature type among non-Borg
/// creatures you already control."
#[test]
fn jean_luc_mon_capitaine_grows_faeries() {
    let s = Scenario::new()
        .battlefield(P0, &[JEAN_LUC_MON_CAPITAINE])
        .permanent(P0, dude("Noble", &["Human", "Noble"], 1, 1))
        .permanent(P0, dude("Drone", &["Borg", "Pilot"], 1, 1))
        .permanent(P1, dude("Theirs", &["Elf"], 1, 1))
        .hand(P0, &[FAERIE_MISCREANT, BEAR_CUB]);
    let s = plenty(s, P0).build();
    // Human, Officer and Noble: not the Borg's types, not its own.
    let faerie = play(&s, P0, &FAERIE_MISCREANT, vec![]);
    assert_eq!(plus(&faerie, bf(&faerie, P0, &FAERIE_MISCREANT)), 3);
    let bear = play(&s, P0, &BEAR_CUB, vec![]);
    assert_eq!(plus(&bear, bf(&bear, P0, &BEAR_CUB)), 0);
}

/// Jean-Luc, Mon Capitaine's rulings: Faeries entering together don't count
/// each other, and if Jean-Luc himself enters as a Faerie his ability doesn't
/// apply to himself.
#[test]
fn jean_luc_mon_capitaine_ignores_what_enters_with_the_faerie_and_himself() {
    let fairies = Effect::CreateTokens {
        player: PlayerRef::Controller,
        token: Box::new({
            let mut t = dude("Fairy", &["Faerie", "Rogue"], 1, 1);
            t.is_token = true;
            t
        }),
        count: Amount::Fixed(2),
        tapped: false,
        counters: vec![],
        attached_to: None,
    };
    let s = Scenario::new()
        .battlefield(P0, &[JEAN_LUC_MON_CAPITAINE])
        .card_in_hand(P0, sorcery("Fairies", fairies))
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Fairies", vec![]));
    for id in tokens(&s, P0, "Faerie") {
        assert_eq!(plus(&s, id), 2, "Human and Officer");
    }
    let s = Scenario::new()
        .battlefield(P0, &[MASKWOOD_NEXUS, BEAR_CUB])
        .hand(P0, &[JEAN_LUC_MON_CAPITAINE]);
    let s = plenty(s, P0).build();
    let s = play(&s, P0, &JEAN_LUC_MON_CAPITAINE, vec![]);
    let picard = bf(&s, P0, &JEAN_LUC_MON_CAPITAINE);
    assert!(s.characteristics(picard).unwrap().has_subtype("Faerie"));
    assert_eq!(plus(&s, picard), 0);
}

/// Jurati, Cordial Queen: "Whenever one or more artifact creatures you control
/// deal combat damage to a player, create a token that's a copy of target
/// artifact token you control."
#[test]
fn jurati_copies_an_artifact_token() {
    let drone = || {
        let mut t = dude("Drone", &["Borg"], 1, 1).also_type(CardType::Artifact);
        t.is_token = true;
        t
    };
    let s = Scenario::new()
        .battlefield(P0, &[JURATI_CORDIAL_QUEEN, SOL_RING, BEAR_CUB])
        .permanent(P0, drone())
        .build();
    let jurati = bf(&s, P0, &JURATI_CORDIAL_QUEEN);
    let borg = named(&s, P0, "Drone");
    let hit = damage_dealt(&attacking(&s, &[jurati, borg]));
    assert!(refused(&hit, vec![obj(bf(&s, P0, &SOL_RING))]), "a token");
    let hit = resolve_top(&choose_targets(&hit, P0, vec![obj(borg)]));
    assert_eq!(tokens(&hit, P0, "Borg").len(), 2);
    assert!(hit.stack.is_empty(), "once for both");
    let bear = damage_dealt(&attacking(&s, &[bf(&s, P0, &BEAR_CUB)]));
    assert!(bear.stack.is_empty() && bear.pending.is_none());
}

/// Kirk, Man of Action: "Other Officers, Artificers, Doctors, Pilots,
/// Scientists, and Spacecraft creatures you control get +2/+2."
#[test]
fn kirk_man_of_action_pumps_his_crew() {
    let mut s = Scenario::new()
        .battlefield(P0, &[KIRK_MAN_OF_ACTION, BEAR_CUB])
        .permanent(P1, dude("Theirs", &["Officer"], 1, 1));
    let crew = [
        "Officer",
        "Artificer",
        "Doctor",
        "Pilot",
        "Scientist",
        "Spacecraft",
    ];
    for t in crew {
        s = s.permanent(P0, dude(t, &[t], 1, 1).also_type(CardType::Artifact));
    }
    let s = s
        .permanent(P0, dude("Two Jobs", &["Pilot", "Doctor"], 1, 1))
        .build();
    for t in crew {
        assert_eq!(pt(&s, named(&s, P0, t)), (3, 3), "{t}");
    }
    assert_eq!(pt(&s, named(&s, P0, "Two Jobs")), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &KIRK_MAN_OF_ACTION)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2));
    assert_eq!(pt(&s, named(&s, P1, "Theirs")), (1, 1));
}

/// Kor, Cause of Vengeance: "Whenever you attack, you may sacrifice another
/// creature. If you do, draw a card, then Klingons and Warriors you control
/// get +2/+2 until end of turn."
#[test]
fn kor_sacrifices_for_a_card_and_vengeance() {
    let s = Scenario::new()
        .battlefield(P0, &[KOR_CAUSE_OF_VENGEANCE, BEAR_CUB, HILL_GIANT])
        .permanent(P0, dude("A Warrior", &["Human", "Warrior"], 1, 1))
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let kor = bf(&s, P0, &KOR_CAUSE_OF_VENGEANCE);
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    let warrior = named(&s, P0, "A Warrior");
    // Kor needn't attack himself.
    let s = resolve_top(&attacking(&s, &[giant]));
    let try_sacrifice = |id| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![id],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(try_sacrifice(kor).is_err(), "another creature");
    let paid = try_sacrifice(bear).unwrap();
    assert!(paid.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(hand(&paid, P0), 1);
    assert_eq!(
        [kor, warrior, giant].map(|id| pt(&paid, id)),
        [(6, 6), (3, 3), (3, 3)]
    );
    let next = advance_until(&paid, |s| s.turn.active_player == P1);
    assert_eq!(pt(&next, kor), (4, 4));
    let declined = choose(&s, P0, vec![]);
    assert_eq!((hand(&declined, P0), pt(&declined, kor)), (0, (4, 4)));
}

/// Locutus of Borg: "Lifelink. Artifact creatures you control have 'Whenever
/// this creature deals combat damage to a player, create a 1/1 colorless Borg
/// artifact creature token.'"
#[test]
fn locutus_of_borg_multiplies_the_borg() {
    let s = Scenario::new()
        .battlefield(P0, &[LOCUTUS_OF_BORG, MEMNITE, BEAR_CUB])
        .build();
    let attackers = [LOCUTUS_OF_BORG, MEMNITE, BEAR_CUB].map(|c| bf(&s, P0, &c));
    let s = damage_dealt(&attacking(&s, &attackers));
    assert_eq!(life(&s, P0), 23, "lifelink");
    assert_eq!(s.stack.len(), 2, "Locutus and Memnite, not the Bear Cub");
    let s = resolve_stack(&s);
    assert_eq!(tokens(&s, P0, "Borg").len(), 2);
}

/// Lt. Arex, Ever-Adapting: "Lt. Arex's power and toughness are each equal to
/// the number of differently named lands you control. When Lt. Arex enters,
/// draw three cards. You may put up to three land cards from your hand onto
/// the battlefield tapped."
#[test]
fn lt_arex_draws_and_ramps() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[LT_AREX_EVER_ADAPTING, PLAINS])
        .library(P0, &[ISLAND, SWAMP, BEAR_CUB, MOUNTAIN]);
    let s = pool_for(s, P0, "{5}{G}{U}").build();
    let in_hand = s.find_in_hand(P0, &LT_AREX_EVER_ADAPTING).unwrap();
    assert_eq!(s.characteristics(in_hand).unwrap().power, Some(1));
    let s = play(&s, P0, &LT_AREX_EVER_ADAPTING, vec![]);
    let arex = bf(&s, P0, &LT_AREX_EVER_ADAPTING);
    assert_eq!(pt(&s, arex), (1, 1));
    let s = resolve_top(&s);
    let lands = offered(&s);
    assert_eq!(lands.len(), 3, "the Plains, Island and Swamp");
    let all = choose(&s, P0, lands);
    assert!(all.object(bf(&all, P0, &SWAMP)).unwrap().tapped);
    assert_eq!(pt(&all, arex), (4, 4));
    assert_eq!(hand(&all, P0), 1);
    let none = choose(&s, P0, vec![]);
    assert_eq!((hand(&none, P0), pt(&none, arex)), (4, (1, 1)));
}

/// McCoy, Not a Bricklayer: "Whenever McCoy or another Doctor you control
/// enters, put a +1/+1 counter on each creature you control. Creatures you
/// control with counters on them have lifelink."
#[test]
fn mccoy_grows_the_team_for_doctors() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MCCOY_NOT_A_BRICKLAYER, GRIZZLY_BEARS])
        .card_in_hand(P0, dude("Nurse", &["Doctor"], 1, 1));
    let s = plenty(s, P0).build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&play(&s, P0, &MCCOY_NOT_A_BRICKLAYER, vec![]));
    let mccoy = bf(&s, P0, &MCCOY_NOT_A_BRICKLAYER);
    assert_eq!((plus(&s, mccoy), plus(&s, bear)), (1, 1));
    let theirs = bf(&s, P1, &HILL_GIANT);
    assert_eq!(plus(&s, theirs), 0);
    assert!(s.has_keyword(bear, Keyword::Lifelink));
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(s.stack.is_empty(), "not a Doctor");
    let grizzly = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(!s.has_keyword(grizzly, Keyword::Lifelink));
    let s = resolve_top(&resolve_top(&cast_named(&s, P0, "Nurse", vec![])));
    assert_eq!((plus(&s, bear), plus(&s, grizzly)), (2, 1));
    assert_eq!(plus(&s, named(&s, P0, "Nurse")), 1);
}

/// One, Borg Evolved: "Artifact creatures you control have flying, double
/// strike, vigilance, menace, lifelink, and ward {2}."
#[test]
fn one_borg_evolved_shares_every_keyword() {
    let s = Scenario::new()
        .battlefield(P0, &[ONE_BORG_EVOLVED, MEMNITE, BEAR_CUB, SOL_RING])
        .hand(P1, &[SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let [one, memnite, bear] = [ONE_BORG_EVOLVED, MEMNITE, BEAR_CUB].map(|c| bf(&s, P0, &c));
    for k in [
        Keyword::Flying,
        Keyword::DoubleStrike,
        Keyword::Vigilance,
        Keyword::Menace,
        Keyword::Lifelink,
    ] {
        assert!(s.has_keyword(one, k) && s.has_keyword(memnite, k), "{k:?}");
        assert!(!s.has_keyword(bear, k));
    }
    let s = cast(&s, P1, &SHOCK, vec![obj(memnite)], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "ward");
    let s = resolve_stack(&s);
    let s = if s.pending.is_some() {
        resolve_stack(&pay(&s, P1, None))
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &MEMNITE).is_some());
}

/// Pavel Chekov, First Posting: "If you would draw a card, you may instead
/// choose land or nonland and reveal cards from the top of your library until
/// you reveal a card of the chosen kind. Put that card into your hand and put
/// all other cards revealed this way on the bottom of your library in a random
/// order." Ruling: each draw on its own.
#[test]
fn pavel_chekov_chooses_what_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[PAVEL_CHEKOV_FIRST_POSTING])
        .card_in_hand(P0, two_cards())
        .library(P0, &[BEAR_CUB, SERRA_ANGEL, FOREST, ISLAND, SOL_RING])
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Two Cards", vec![]));
    // The first draw: replaced, a land.
    let s = option(&option(&s, P0, 1), P0, 0);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(hand(&s, P0), 1);
    let bottom: Vec<_> = s.player(P0).library[2..]
        .iter()
        .map(|c| s.object(*c).unwrap().card.name.clone())
        .collect();
    assert!(bottom.contains(&"Bear Cub".to_string()));
    assert!(bottom.contains(&"Serra Angel".to_string()));
    // The second: drawn as usual, or a nonland.
    let usual = option(&s, P0, 0);
    assert!(usual.find_in_hand(P0, &ISLAND).is_some());
    let nonland = option(&option(&s, P0, 1), P0, 1);
    assert!(nonland.find_in_hand(P0, &SOL_RING).is_some());
}

/// Pavel Chekov's rulings: with an empty library a replaced draw doesn't lose
/// the game; with no card of the kind you get none.
#[test]
fn pavel_chekov_finds_nothing() {
    let position = |library: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[PAVEL_CHEKOV_FIRST_POSTING])
            .card_in_hand(P0, sorcery("One Card", Effect::draw(1)))
            .library(P0, library)
            .build();
        let s = resolve_top(&cast_named(&s, P0, "One Card", vec![]));
        option(&option(&s, P0, 1), P0, 0)
    };
    let s = act(&position(&[]), GameAction::pass(P0));
    assert!(!s.is_finished());
    let s = position(&[BEAR_CUB, SOL_RING]);
    assert_eq!((hand(&s, P0), s.player(P0).library.len()), (0, 2));
}

/// Q, Your Illustrious Host: "Tap three untapped Faeries you control: Exile
/// cards from the top of your library until you exile a nonland card. You may
/// cast that card without paying its mana cost." Rulings: Faeries that just
/// came under your control will do; what isn't cast stays in exile.
#[test]
fn q_casts_the_first_nonland_card() {
    let s = Scenario::new()
        .battlefield(P0, &[Q_YOUR_ILLUSTRIOUS_HOST])
        .permanent(P0, dude("Fairy", &["Faerie"], 1, 1))
        .permanent(P0, dude("Fairy", &["Faerie"], 1, 1))
        .hand(P0, &[FAERIE_MISCREANT])
        .mana(P0, ManaType::Blue, 1)
        .library(P0, &[FOREST, ISLAND, SERRA_ANGEL, SOL_RING])
        .unknown_library(P1, 1)
        .build();
    let s = play(&s, P0, &FAERIE_MISCREANT, vec![]);
    let q = bf(&s, P0, &Q_YOUR_ILLUSTRIOUS_HOST);
    let mut fairies = s.find_all_on_battlefield(P0, &OracleId::new("Fairy"));
    let i = ability_index(&s, q, "Tap three");
    let with = |ids: &[ObjectId]| activate(&s, P0, q, i, vec![], tapping(ids));
    assert!(with(&fairies).is_err(), "three of them");
    assert!(with(&[fairies[0], fairies[1], q]).is_err(), "Faeries");
    fairies.push(bf(&s, P0, &FAERIE_MISCREANT));
    let s = resolve_top(&with(&fairies).unwrap());
    let angel = exiled(&s, &SERRA_ANGEL);
    assert_eq!(s.exile.len(), 3);
    let cast = resolve_stack(&cast_from(&s, P0, angel, vec![], free()).unwrap());
    assert!(cast.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(cast.exile.len(), 2);
    let declined = option(&s, P0, 0);
    assert_eq!(declined.exile.len(), 3);
    assert!(
        cast_from(&declined, P0, angel, vec![], free()).is_err(),
        "only as it resolves"
    );
}

/// Reg Barclay, Fidgety Fantasist: "Seek out — Whenever you draw your second
/// card each turn, create a token that's a copy of another target creature you
/// control, except it isn't legendary, it's an Illusion artifact in addition to
/// its other types, and it has haste. Exile that token at the beginning of the
/// next end step."
#[test]
fn reg_barclay_makes_a_hologram() {
    let s = Scenario::new()
        .battlefield(P0, &[REG_BARCLAY_FIDGETY_FANTASIST, COMMANDER_SPOCK])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &COMMANDER_SPOCK, CounterKind::PlusOnePlusOne, 2)
        .card_in_hand(P0, two_cards())
        .unknown_library(P0, 9)
        .build();
    let reg = bf(&s, P0, &REG_BARCLAY_FIDGETY_FANTASIST);
    let spock = bf(&s, P0, &COMMANDER_SPOCK);
    let s = resolve_top(&cast_named(&s, P0, "Two Cards", vec![]));
    assert!(refused(&s, vec![obj(reg)]), "another creature");
    assert!(refused(&s, vec![obj(bf(&s, P1, &HILL_GIANT))]));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(spock)]));
    let made = tokens(&s, P0, "Illusion");
    assert_eq!(made.len(), 1);
    let c = s.characteristics(made[0]).unwrap();
    assert!(c.types.contains(&CardType::Artifact) && c.types.contains(&CardType::Creature));
    assert!(c.has_subtype("Vulcan") && c.has_subtype("Scientist"));
    assert!(!c.supertypes.contains(&Supertype::Legendary));
    assert!(s.has_keyword(made[0], Keyword::Haste));
    assert_eq!(pt(&s, made[0]), (3, 5), "no counters");
    assert_eq!(s.stack.len(), 1, "the copy's own enters ability");
    let s = resolve_stack(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    let end = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let end = resolve_top(&end);
    assert!(tokens(&end, P0, "Illusion").is_empty());
    assert!(end.find_on_battlefield(P0, &COMMANDER_SPOCK).is_some());
}

/// Rite of Ascension: "Battlefront — Whenever you attack, for each opponent you
/// attacked this turn, create a tapped and attacking 2/1 red Klingon Warrior
/// creature token with haste." Ruling: not for an opponent whose planeswalkers
/// alone were attacked.
#[test]
fn rite_of_ascension_sends_a_klingon_with_the_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[RITE_OF_ASCENSION, BEAR_CUB])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&attacking(&s, &[bear]));
    let made = tokens(&s, P0, "Klingon");
    assert_eq!(made.len(), 1);
    assert!(s.object(made[0]).unwrap().tapped);
    assert!(s.has_keyword(made[0], Keyword::Haste));
    assert_eq!(life(&damage_dealt(&s), P1), 20 - 2 - 2);
    // Only a planeswalker attacked.
    let s = Scenario::new()
        .battlefield(P0, &[RITE_OF_ASCENSION, BEAR_CUB])
        .battlefield(P1, &[JACE_BELEREN])
        .build();
    let jace = bf(&s, P1, &JACE_BELEREN);
    let s = attack_planeswalker(&s, bf(&s, P0, &BEAR_CUB), jace);
    assert_eq!(s.stack.len(), 1);
    assert!(tokens(&resolve_top(&s), P0, "Klingon").is_empty());
}

/// Rite of Ascension: with a planeswalker there, you choose what the token
/// attacks (rule 508.4).
#[test]
fn rite_of_ascensions_token_may_attack_a_planeswalker() {
    let s = Scenario::new()
        .battlefield(P0, &[RITE_OF_ASCENSION, BEAR_CUB])
        .battlefield(P1, &[JACE_BELEREN])
        .build();
    let jace = bf(&s, P1, &JACE_BELEREN);
    let s = resolve_top(&attacking(&s, &[bf(&s, P0, &BEAR_CUB)]));
    assert!(s.pending.is_some(), "a choice");
    let lives: Vec<_> = [0, 1]
        .map(|i| {
            let s = damage_dealt(&option(&s, P0, i));
            (
                life(&s, P1),
                s.object(jace)
                    .map_or(0, |o| o.counter(&CounterKind::Loyalty)),
            )
        })
        .to_vec();
    assert!(
        lives.contains(&(16, 3)) && lives.contains(&(18, 1)),
        "{lives:?}"
    );
}

/// Sins of the Father: "I — Each opponent sacrifices a nontoken creature of
/// their choice. II — For each opponent, you create a 2/1 red Klingon Warrior
/// creature token with haste. III — Exile target player's graveyard. Each
/// opponent loses life equal to the number of creature cards exiled this way."
#[test]
fn sins_of_the_father_tells_its_story() {
    let s = Scenario::new()
        .hand(P0, &[SINS_OF_THE_FATHER])
        .graveyard(P0, &[SERRA_ANGEL])
        .graveyard(P1, &[HILL_GIANT, DRYAD_ARBOR, SOL_RING])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .permanent(P1, {
            let mut t = dude("Tokenling", &["Bird"], 1, 1);
            t.is_token = true;
            t
        })
        .unknown_library(P0, 9)
        .unknown_library(P1, 9);
    let s = pool_for(s, P0, "{3}{B}{R}").build();
    let s = resolve_top(&play(&s, P0, &SINS_OF_THE_FATHER, vec![]));
    let token = named(&s, P1, "Tokenling");
    let give = |id| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![id],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(give(token).is_err(), "nontoken");
    let s = give(bf(&s, P1, &BEAR_CUB)).unwrap();
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    let mine = |s: &GameState| {
        s.turn.active_player == P0
            && s.turn.step == Step::PrecombatMain
            && (!s.stack.is_empty() || s.pending.is_some())
    };
    let s = resolve_top(&advance_until(&s, mine));
    assert_eq!(tokens(&s, P0, "Klingon").len(), 1);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, mine);
    // Three creature cards in the opponent's graveyard, one in yours.
    let theirs = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(theirs.player(P1).graveyard.is_empty());
    assert_eq!((life(&theirs, P0), life(&theirs, P1)), (20, 17));
    let own = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    assert_eq!((life(&own, P0), life(&own, P1)), (20, 19));
    assert_eq!(own.player(P1).graveyard.len(), 4);
}

/// T'Pring, Never Parted: "Kal-if-fee — When T'Pring enters, choose another
/// target creature you control and target creature an opponent controls. You may
/// have the chosen creatures fight each other. Whenever a creature that fought
/// this way dies this turn, you draw a card."
#[test]
fn tpring_draws_for_the_dead_of_the_fight() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P1, dude("Pacifist", &["Monk"], 0, 9))
        .hand(P0, &[TPRING_NEVER_PARTED, SHOCK, SHOCK, SHOCK])
        .unknown_library(P0, 9);
    let s = plenty(s, P0).build();
    let [giant, bear] = [HILL_GIANT, BEAR_CUB].map(|c| bf(&s, P0, &c));
    let grizzly = bf(&s, P1, &GRIZZLY_BEARS);
    let pacifist = named(&s, P1, "Pacifist");
    let s = play(&s, P0, &TPRING_NEVER_PARTED, vec![]);
    let tpring = bf(&s, P0, &TPRING_NEVER_PARTED);
    assert!(refused(&s, vec![obj(tpring), obj(grizzly)]), "another");
    assert!(refused(&s, vec![obj(giant), obj(bear)]), "an opponent's");
    // The Hill Giant kills the Grizzly Bears and survives: one card. Shocked
    // later this turn, it dies: another.
    let chosen = resolve_top(&choose_targets(&s, P0, vec![obj(giant), obj(grizzly)]));
    let shock = |s: &GameState, t: ObjectId| resolve_stack(&play(s, P0, &SHOCK, vec![obj(t)]));
    let fought = resolve_stack(&option(&chosen, P0, 1));
    assert_eq!(hand(&fought, P0), 3 + 1);
    assert_eq!(hand(&shock(&fought, giant), P0), 3 + 1);
    assert_eq!(hand(&shock(&fought, bear), P0), 3, "it didn't fight");
    // No fight: no cards.
    let peace = resolve_stack(&option(&chosen, P0, 0));
    assert_eq!(hand(&shock(&peace, grizzly), P0), 2);
    // Both die, dealt no damage or not: two cards.
    let both = resolve_top(&choose_targets(&s, P0, vec![obj(bear), obj(grizzly)]));
    assert_eq!(hand(&resolve_stack(&option(&both, P0, 1)), P0), 3 + 2);
    // A creature that fought one with no power fought all the same.
    let soft = resolve_top(&choose_targets(&s, P0, vec![obj(bear), obj(pacifist)]));
    let soft = resolve_stack(&option(&soft, P0, 1));
    assert_eq!(hand(&soft, P0), 3);
    assert_eq!(hand(&shock(&soft, bear), P0), 2 + 1);
}

/// The Best of Both Worlds: "I — Assimilate target nonartifact creature an
/// opponent controls. II — Artifact creatures you control get +2/+2 until end
/// of turn. III — Exile the Borg assimilated with this Saga, then return it to
/// the battlefield under its owner's control."
#[test]
fn the_best_of_both_worlds_assimilates_and_gives_back() {
    let s = Scenario::new()
        .hand(P0, &[THE_BEST_OF_BOTH_WORLDS])
        .battlefield(P0, &[MEMNITE, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, MEMNITE])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9);
    let s = pool_for(s, P0, "{4}{W}{U}").build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P0, &BEAR_CUB);
    let memnite = bf(&s, P0, &MEMNITE);
    let s = play(&s, P0, &THE_BEST_OF_BOTH_WORLDS, vec![]);
    assert!(refused(&s, vec![obj(bf(&s, P1, &MEMNITE))]), "nonartifact");
    assert!(refused(&s, vec![obj(bear)]), "an opponent's");
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert_eq!(s.object(angel).unwrap().controller, P0);
    assert_eq!(pt(&s, angel), (5, 5));
    let c = s.characteristics(angel).unwrap();
    assert!(c.types.contains(&CardType::Artifact));
    assert!(c.has_subtype("Borg") && !c.has_subtype("Angel"));
    let mine = |s: &GameState| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    };
    let s = resolve_top(&advance_until(&s, mine));
    assert_eq!(
        [angel, memnite, bear].map(|id| pt(&s, id)),
        [(7, 7), (3, 3), (2, 2)]
    );
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(pt(&s, angel), (5, 5));
    let third = advance_until(&s, mine);
    let back = resolve_top(&third);
    let returned = bf(&back, P1, &SERRA_ANGEL);
    assert_ne!(returned, angel);
    assert_eq!(pt(&back, returned), (4, 4));
    let c = back.characteristics(returned).unwrap();
    assert!(c.has_subtype("Angel") && !c.types.contains(&CardType::Artifact));
    assert!(
        back.find_in_graveyard(P0, &THE_BEST_OF_BOTH_WORLDS)
            .is_some()
    );
}

/// The Best of Both Worlds's rulings: the third chapter finds the creature even
/// if you no longer control it, and every creature assimilated with the Saga
/// (its chapter copied); but not one that left and came back.
#[test]
fn the_best_of_both_worlds_finds_every_creature_it_assimilated() {
    let start = |extra: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[THE_BEST_OF_BOTH_WORLDS])
            .hand(P0, extra)
            .battlefield(P0, &[STRIONIC_RESONATOR])
            .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
            .unknown_library(P0, 9)
            .unknown_library(P1, 9);
        let s = plenty(s, P0).build();
        let angel = bf(&s, P1, &SERRA_ANGEL);
        let s = play(&s, P0, &THE_BEST_OF_BOTH_WORLDS, vec![]);
        choose_targets(&s, P0, vec![obj(angel)])
    };
    let to_third = |s: &GameState| {
        let mine = |s: &GameState| {
            s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
        };
        let s = resolve_top(&advance_until(s, mine));
        let s = advance_until(&s, |s| s.turn.active_player == P1);
        resolve_top(&advance_until(&s, mine))
    };
    // Copied: both come back.
    let s = start(&[]);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let giant = bf(&s, P1, &HILL_GIANT);
    let chapter = s.stack[0].ability_id.expect("an ability");
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &STRIONIC_RESONATOR,
            "Copy target triggered",
            vec![obj(chapter)],
        )
        .unwrap(),
    );
    let s = resolve_stack(&choose_targets(&s, P0, vec![obj(giant)]));
    for id in [angel, giant] {
        assert_eq!(s.object(id).unwrap().controller, P0);
    }
    let s = to_third(&s);
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL)
            .is_some_and(|i| i != angel)
    );
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT)
            .is_some_and(|i| i != giant)
    );
    // Given away: still exiled and returned.
    let s = resolve_top(&start(&[HARMLESS_OFFERING]));
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = to_third(&give_away(&s, P0, angel));
    let back = bf(&s, P1, &SERRA_ANGEL);
    assert!(back != angel && s.characteristics(back).unwrap().has_subtype("Angel"));
    // Blinked: a new object, no longer the Saga's.
    let s = resolve_top(&start(&[CLOUDSHIFT]));
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = play(&s, P0, &CLOUDSHIFT, vec![obj(angel)]);
    let blinked = bf(&s, P0, &SERRA_ANGEL);
    let s = to_third(&s);
    assert_eq!(s.find_on_battlefield(P0, &SERRA_ANGEL), Some(blinked));
}

/// The Borg Queen: "Artifact creatures you control get +2/+2. Whenever The Borg
/// Queen enters or attacks, target opponent exiles cards from the top of their
/// library until they exile a creature card. Assimilate that card. They put the
/// rest on the bottom in a random order."
#[test]
fn the_borg_queen_assimilates_from_the_library() {
    let s = Scenario::new()
        .hand(P0, &[THE_BORG_QUEEN])
        .library(P1, &[FOREST, SOL_RING, DRYAD_ARBOR, SERRA_ANGEL]);
    let s = pool_for(s, P0, "{4}{W}{U}{B}").build();
    let s = play(&s, P0, &THE_BORG_QUEEN, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &THE_BORG_QUEEN)), (6, 6));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let arbor = bf(&s, P0, &DRYAD_ARBOR);
    let c = s.characteristics(arbor).unwrap();
    for t in [CardType::Artifact, CardType::Land, CardType::Creature] {
        assert!(c.types.contains(&t));
    }
    assert!(c.has_subtype("Forest") && c.has_subtype("Borg") && !c.has_subtype("Dryad"));
    assert_eq!(s.object(arbor).unwrap().owner, P1);
    assert_eq!((plus(&s, arbor), pt(&s, arbor)), (1, (4, 4)));
    assert!(s.exile.is_empty());
    let library = &s.player(P1).library;
    assert_eq!(library.len(), 3);
    assert_eq!(s.object(library[0]).unwrap().card.name, "Serra Angel");
    // No creature card: all of it goes back; and she does it attacking too.
    let s = Scenario::new()
        .battlefield(P0, &[THE_BORG_QUEEN])
        .library(P1, &[FOREST, SOL_RING])
        .build();
    let s = attacking(&s, &[bf(&s, P0, &THE_BORG_QUEEN)]);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.exile.is_empty());
    assert_eq!(s.player(P1).library.len(), 2);
}

/// Tom Paris, Risk-Taker: "Seek out — Whenever you draw your second card each
/// turn, creatures you control gain flying, double strike, vigilance, and haste
/// until end of turn."
#[test]
fn tom_paris_takes_the_whole_crew_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[TOM_PARIS_RISK_TAKER, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MEMNITE])
        .card_in_hand(P0, two_cards())
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let tom = bf(&s, P0, &TOM_PARIS_RISK_TAKER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_stack(&cast_named(&s, P0, "Two Cards", vec![]));
    let all = [
        Keyword::Flying,
        Keyword::DoubleStrike,
        Keyword::Vigilance,
        Keyword::Haste,
    ];
    for k in all {
        assert!(s.has_keyword(tom, k) && s.has_keyword(bear, k));
        assert!(!s.has_keyword(bf(&s, P1, &HILL_GIANT), k));
    }
    let later = play(&s, P0, &MEMNITE, vec![]);
    assert!(!later.has_keyword(bf(&later, P0, &MEMNITE), Keyword::Haste));
    let next = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!next.has_keyword(bear, Keyword::Flying));
}

/// Unification: "I — The owner of up to one target creature draws two cards,
/// then shuffles that creature into their library. II — You may put a
/// Spacecraft card from your hand or graveyard onto the battlefield. III — You
/// and target opponent each draw two cards." Ruling: with no target, no one
/// draws.
#[test]
fn unification_tells_its_story() {
    let s = Scenario::new()
        .hand(P0, &[UNIFICATION, ENTERPRISE_NX_01])
        .graveyard(P0, &[BORG_CUBE, SOL_RING])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9);
    let s = pool_for(s, P0, "{3}{W}{U}").build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = play(&s, P0, &UNIFICATION, vec![]);
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert_eq!((hand(&none, P0), hand(&none, P1)), (1, 0));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert_eq!((hand(&s, P0), hand(&s, P1)), (1, 2));
    assert!(
        s.find_in_hand(P1, &SERRA_ANGEL).is_none(),
        "drawn before it's shuffled in"
    );
    assert_eq!(s.player(P1).library.len(), 9 - 2 + 1);
    let mine = |s: &GameState| {
        s.turn.active_player == P0
            && s.turn.step == Step::PrecombatMain
            && (!s.stack.is_empty() || s.pending.is_some())
    };
    let s = resolve_top(&advance_until(&s, mine));
    assert_eq!(offered(&s).len(), 2, "both Spacecraft cards");
    let cube = s.find_in_graveyard(P0, &BORG_CUBE).unwrap();
    let put = choose(&s, P0, vec![cube]);
    assert!(put.find_on_battlefield(P0, &BORG_CUBE).is_some());
    let s = choose(&s, P0, vec![]);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, mine);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let before = (hand(&s, P0), hand(&s, P1));
    let s = resolve_top(&s);
    assert_eq!((hand(&s, P0), hand(&s, P1)), (before.0 + 2, before.1 + 2));
}

/// Vic Fontaine, One Night Only: "Seek out — Whenever you draw your second card
/// each turn, one or two target creatures each get +2/+0 and gain lifelink
/// until end of turn."
#[test]
fn vic_fontaine_sings_for_one_or_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[VIC_FONTAINE_ONE_NIGHT_ONLY, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, two_cards())
        .unknown_library(P0, 9)
        .build();
    let vic = bf(&s, P0, &VIC_FONTAINE_ONE_NIGHT_ONLY);
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast_named(&s, P0, "Two Cards", vec![]));
    assert!(refused(&s, vec![]), "at least one");
    assert!(refused(&s, vec![obj(bear), obj(bear)]), "two different");
    assert!(refused(&s, vec![obj(bear), obj(vic), obj(giant)]));
    let one = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert_eq!((pt(&one, bear), pt(&one, vic)), ((4, 2), (3, 3)));
    let two = resolve_top(&choose_targets(&s, P0, vec![obj(bear), obj(giant)]));
    assert_eq!((pt(&two, bear), pt(&two, giant)), ((4, 2), (5, 3)));
    assert!(two.has_keyword(giant, Keyword::Lifelink) && !two.has_keyword(vic, Keyword::Lifelink));
}

/// Worf, Defiant Commander: "When Worf enters, create a 2/1 red Klingon Warrior
/// creature token with haste. Battlefront — Whenever you attack, exile the top X
/// cards of your library, where X is the number of opponents you attacked this
/// turn. Until the end of your next turn, you may play those cards."
#[test]
fn worf_defiant_commander_exiles_a_card_to_play() {
    let s = Scenario::new()
        .hand(P0, &[WORF_DEFIANT_COMMANDER])
        .battlefield(P0, &[MOUNTAIN])
        .library(P0, &[SHOCK, FOREST, FOREST, FOREST])
        .unknown_library(P1, 5);
    let s = pool_for(s, P0, "{2}{R}{W}{B}").build();
    let s = resolve_top(&play(&s, P0, &WORF_DEFIANT_COMMANDER, vec![]));
    let made = tokens(&s, P0, "Klingon");
    assert_eq!(made.len(), 1);
    let s = resolve_top(&attacking(&s, &made));
    assert_eq!(s.exile.len(), 1);
    let shock = exiled(&s, &SHOCK);
    let mountain = Payment::tap(&[bf(&s, P0, &MOUNTAIN)]);
    let play_it =
        |s: &GameState| cast_from(s, P0, shock, vec![Target::Player(P1)], mountain.clone());
    assert!(cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).is_err());
    assert_eq!(life(&resolve_top(&play_it(&s).unwrap()), P1), 18);
    // During your next turn too, but not after it.
    let theirs = advance_until(&s, |s| s.turn.active_player == P1);
    let next = advance_until(&theirs, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::End
    });
    assert!(play_it(&next).is_ok());
    let after = advance_until(&next, |s| s.turn.active_player == P1);
    let after = advance_until(&after, |s| s.priority == Some(P0));
    assert!(play_it(&after).is_err());
}

/// Worf, Defiant Commander's ruling: attacking only a planeswalker exiles
/// nothing.
#[test]
fn worf_defiant_commander_counts_players_attacked() {
    let s = Scenario::new()
        .battlefield(P0, &[WORF_DEFIANT_COMMANDER])
        .battlefield(P1, &[JACE_BELEREN])
        .unknown_library(P0, 5)
        .build();
    let worf = bf(&s, P0, &WORF_DEFIANT_COMMANDER);
    let s = attack_planeswalker(&s, worf, bf(&s, P1, &JACE_BELEREN));
    assert_eq!(s.stack.len(), 1);
    assert!(resolve_top(&s).exile.is_empty());
}

/// Worf, Son of Mogh: "Menace. Other Officers you control get +1/+1. Seek out —
/// Whenever you draw your second card each turn, create a 1/1 red Officer
/// creature token."
#[test]
fn worf_son_of_mogh_leads_officers() {
    let s = Scenario::new()
        .battlefield(P0, &[WORF_SON_OF_MOGH, STARFLEET_CREW, BEAR_CUB])
        .battlefield(P1, &[STARFLEET_CREW])
        .card_in_hand(P0, sorcery("One Card", Effect::draw(1)))
        .card_in_hand(P0, sorcery("Another Card", Effect::draw(1)))
        .unknown_library(P0, 9)
        .build();
    let worf = bf(&s, P0, &WORF_SON_OF_MOGH);
    assert!(s.has_keyword(worf, Keyword::Menace));
    assert_eq!(pt(&s, worf), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &STARFLEET_CREW)), (3, 4));
    assert_eq!(pt(&s, bf(&s, P1, &STARFLEET_CREW)), (2, 3));
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2));
    let s = resolve_top(&cast_named(&s, P0, "One Card", vec![]));
    assert!(s.stack.is_empty(), "the first card");
    let s = resolve_stack(&cast_named(&s, P0, "Another Card", vec![]));
    let made = tokens(&s, P0, "Officer");
    assert_eq!(made.len(), 1);
    assert_eq!(pt(&s, made[0]), (2, 2));
}

/// Worf, Still Not Merry: "Whenever Worf attacks, for each attacking non-Faerie
/// creature, create a tapped and attacking 1/1 blue Faerie creature token with
/// flying."
#[test]
fn worf_still_not_merry_is_joined_by_faeries() {
    let s = Scenario::new()
        .battlefield(P0, &[WORF_STILL_NOT_MERRY, BEAR_CUB, HILL_GIANT])
        .permanent(P0, dude("Fairy", &["Faerie"], 1, 1))
        .build();
    let worf = bf(&s, P0, &WORF_STILL_NOT_MERRY);
    let bear = bf(&s, P0, &BEAR_CUB);
    let fairy = named(&s, P0, "Fairy");
    let joined = resolve_top(&attacking(&s, &[worf, bear, fairy]));
    let made = tokens(&joined, P0, "Faerie");
    assert_eq!(made.len(), 2, "Worf and the Bear Cub");
    for id in &made {
        assert!(joined.object(*id).unwrap().tapped);
        assert!(joined.has_keyword(*id, Keyword::Flying));
    }
    assert_eq!(life(&damage_dealt(&joined), P1), 20 - 5 - 2 - 1 - 2);
    assert!(attacking(&s, &[bear]).stack.is_empty(), "only when he does");
}

/// B'Elanna Torres, Scrapper: "If you don't draw a card this way": an artifact
/// card was revealed, but the draw was replaced or can't happen.
#[test]
fn belanna_torres_grows_when_the_draw_doesnt_happen() {
    let revealed = |other: &OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[BELANNA_TORRES_SCRAPPER, other.clone()])
            .mana(P0, ManaType::Colorless, 2)
            .library(P0, &[SOL_RING, FOREST, FOREST, FOREST])
            .build();
        let s =
            resolve_top(&use_ability(&s, P0, &BELANNA_TORRES_SCRAPPER, "Surveil", vec![]).unwrap());
        option(&keep_all(&s), P0, 1)
    };
    let grown = |s: &GameState| plus(s, bf(s, P0, &BELANNA_TORRES_SCRAPPER));
    let s = revealed(&MARALEN_OF_THE_MORNSONG);
    assert_eq!((hand(&s, P0), grown(&s)), (0, 2));
    // Abundance: the card put into the hand instead wasn't drawn.
    let s = revealed(&ABUNDANCE);
    let instead = option(&option(&s, P0, 1), P0, 1);
    assert_eq!((hand(&instead, P0), grown(&instead)), (1, 2));
    let drawn = option(&s, P0, 0);
    assert_eq!((hand(&drawn, P0), grown(&drawn)), (1, 0));
}

/// Chief Montgomery Scott: a Spacecraft that isn't a creature yet gets charge
/// counters alone, even enough of them to make it one: both kinds are given at
/// once (rule 614.12).
#[test]
fn chief_montgomery_scott_charges_a_ship_past_its_threshold() {
    let s = Scenario::new()
        .battlefield(P0, &[CHIEF_MONTGOMERY_SCOTT, FOREST, SWAMP, ISLAND, WASTES])
        .hand(P0, &[KVORT_CLASS_RAIDER])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s =
        resolve_top(&use_ability(&s, P0, &CHIEF_MONTGOMERY_SCOTT, "Strange new", vec![]).unwrap());
    let ship = s.find_in_hand(P0, &KVORT_CLASS_RAIDER).unwrap();
    let s = choose(&s, P0, vec![ship]);
    let ship = bf(&s, P0, &KVORT_CLASS_RAIDER);
    assert_eq!((plus(&s, ship), charges(&s, ship)), (0, 4));
    assert_eq!(pt(&s, ship), (5, 3));
}

/// Cmdr. Troi: "a spell from their hand" may be the Adventure of a land card.
#[test]
fn cmdr_troi_lets_them_cast_a_land_cards_adventure() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CMDR_TROI_OUTGOING_EMPATH, BEAR_CUB])
        .hand(P1, &[MIDGAR_CITY_OF_MAKO_REACTOR_RAID])
        .unknown_library(P0, 3)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &CMDR_TROI_OUTGOING_EMPATH,
            "whose turn",
            vec![Target::Player(P1)],
        )
        .unwrap(),
    );
    assert!(s.pending.is_some(), "Reactor Raid can be cast");
    let midgar = s
        .find_in_hand(P1, &MIDGAR_CITY_OF_MAKO_REACTOR_RAID)
        .unwrap();
    assert!(cast_from(&s, P1, midgar, vec![], free()).is_err(), "a land");
    let s = cast_adventure(&s, P1, midgar, vec![], free()).unwrap();
    assert_eq!(s.stack.len(), 2, "with your copy");
    // The copy: sacrifice the Bear Cub, draw two cards.
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bf(&s, P0, &BEAR_CUB)]);
    assert_eq!(hand(&s, P0), 2);
}

/// Commander Spock: a land card with an Adventure is still a land card you may
/// put onto the battlefield if you don't cast it.
#[test]
fn commander_spock_reveals_a_land_with_an_adventure() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, ISLAND, WASTES])
        .hand(P0, &[COMMANDER_SPOCK])
        .library(P0, &[MIDGAR_CITY_OF_MAKO_REACTOR_RAID, FOREST]);
    let s = plenty(s, P0).build();
    let s = resolve_top(&play(&s, P0, &COMMANDER_SPOCK, vec![]));
    let midgar = top(&s, P0);
    let cast = cast_adventure(&s, P0, midgar, vec![], free()).unwrap();
    assert_eq!(cast.stack.len(), 1);
    assert_eq!(hand(&cast, P0), 0, "no longer on top");
    let declined = option(&s, P0, 0);
    let put = option(&declined, P0, 1);
    let id = bf(&put, P0, &MIDGAR_CITY_OF_MAKO_REACTOR_RAID);
    assert!(put.object(id).unwrap().tapped);
    assert_eq!(hand(&put, P0), 0);
    assert_eq!(hand(&option(&declined, P0, 0), P0), 1, "still on top");
}

/// Kor, Cause of Vengeance: "Klingons and Warriors you control" are permanents
/// of those types, creatures or not: a Vehicle crewed later this turn too.
#[test]
fn kor_pumps_a_klingon_that_becomes_a_creature() {
    let raider = CardDefinition::artifact(OracleId::new("Old Raider"), "Old Raider", "{2}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Klingon", "Vehicle"])
        .with_pt(3, 3)
        .with_ability(Ability::crew(1));
    let s = Scenario::new()
        .battlefield(P0, &[KOR_CAUSE_OF_VENGEANCE, BEAR_CUB, HILL_GIANT])
        .permanent(P0, raider)
        .unknown_library(P0, 3)
        .build();
    let raider = named(&s, P0, "Old Raider");
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&attacking(&s, &[bf(&s, P0, &KOR_CAUSE_OF_VENGEANCE)]));
    let s = choose(&s, P0, vec![bf(&s, P0, &BEAR_CUB)]);
    let payment = Payment {
        additional: vec![AdditionalCost::Tap(vec![giant])],
        ..Payment::default()
    };
    let i = ability_index(&s, raider, "Crew");
    let s = resolve_top(&activate(&s, P0, raider, i, vec![], payment).unwrap());
    assert_eq!(pt(&s, raider), (5, 5));
}

/// T'Pring, Never Parted: with one of the two gone, nothing fights (rule
/// 701.14b), so the other's death draws nothing.
#[test]
fn tpring_with_a_creature_gone_draws_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[TPRING_NEVER_PARTED, SHOCK, MURDER])
        .unknown_library(P0, 9);
    let s = plenty(s, P0).build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let grizzly = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &TPRING_NEVER_PARTED, vec![]);
    let s = choose_targets(&s, P0, vec![obj(giant), obj(grizzly)]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![obj(grizzly)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![obj(giant)]));
    assert_eq!(hand(&s, P0), 0);
}

/// Unification: it's the creature's owner who draws, not its controller.
#[test]
fn unification_lets_the_owner_draw() {
    let s = Scenario::new()
        .hand(P0, &[UNIFICATION, HARMLESS_OFFERING])
        .battlefield(P0, &[SERRA_ANGEL])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9);
    let s = plenty(s, P0).build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = give_away(&s, P0, angel);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = play(&s, P0, &UNIFICATION, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert_eq!((hand(&s, P0), hand(&s, P1)), (2, 0));
    assert_eq!(s.player(P0).library.len(), 9 - 2 + 1);
}
