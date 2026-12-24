//! Commander Legends: Battle for Baldur's Gate (CLB): black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Helpers ---------------------------------------------------------------------------

/// A free instant: "Destroy target permanent."
fn doom() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-doom"), "Test Doom", "{0}").spell(
        vec![TargetSpec::permanent()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// A free instant with no targets.
fn free_spell(name: &str, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(name), name, "{0}").spell(vec![], effect)
}

/// `player` casts the free card with this name from their hand; the stack
/// is left alone.
fn cast_named(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand_named(player, name).unwrap();
    cast_from(s, player, card, targets, Payment::from_pool()).unwrap()
}

/// P0 destroys the permanent, and everything resolves.
fn destroy(s: &GameState, what: ObjectId) -> GameState {
    resolve_stack(&cast_named(s, P0, "Test Doom", vec![Target::Object(what)]))
}

/// The state with its next d20 rolling `natural`.
fn rolling(mut s: GameState, natural: u64) -> GameState {
    let seed = (0..100_000u64)
        .find(|seed| mtg_engine::rng::Rng::new(*seed).below(20) + 1 == natural)
        .unwrap();
    s.rng = mtg_engine::rng::Rng::new(seed);
    s
}

fn named_count(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn treasures(s: &GameState, p: PlayerId) -> usize {
    named_count(s, p, "Treasure Token")
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

/// P0 has completed a dungeon (rule 309.7).
fn dungeon_done(mut s: GameState) -> GameState {
    s.player_mut(P0)
        .completed_dungeons
        .push(mechanics::dungeon::UNDERCITY);
    s
}

fn life(s: &GameState) -> (i32, i32) {
    (s.player(P0).life, s.player(P1).life)
}

/// From a main phase to P0's end step with its triggers on the stack.
fn at_end_step(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::End && s.priority.is_some())
}

fn cast_paid(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

// ----- Backgrounds -----------------------------------------------------------------------

/// Each artifact or creature of the commander's controller going to the
/// graveyard costs each opponent 1 life, the commander itself included;
/// an enchantment or an opponent's creature doesn't.
#[test]
fn agent_of_the_iron_throne_drains_for_artifacts_and_creatures() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&AGENT_OF_THE_IRON_THRONE))
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING, GLORIOUS_ANTHEM])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, doom())
        .card_in_hand(P0, doom())
        .card_in_hand(P0, doom())
        .card_in_hand(P0, doom())
        .build();
    let s = destroy(&s, bf(&s, P0, &GLORIOUS_ANTHEM));
    let s = destroy(&s, bf(&s, P1, &HILL_GIANT));
    assert_eq!(life(&s), (20, 20));
    let s = destroy(&s, bf(&s, P0, &SOL_RING));
    assert_eq!(life(&s), (20, 19));
    let s = destroy(&s, bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(life(&s), (20, 18));
}

/// No card is a commander in a two-player game: a Background gives nothing.
#[test]
fn backgrounds_do_nothing_without_a_commander() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                AGENT_OF_THE_IRON_THRONE,
                AGENT_OF_THE_SHADOW_THIEVES,
                CRIMINAL_PAST,
                CULTIST_OF_THE_ABSOLUTE,
                HAUNTED_ONE,
                SCION_OF_HALASTER,
                GRIZZLY_BEARS,
                SOL_RING,
            ],
        )
        .graveyard(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND])
        .card_in_hand(P0, doom())
        .card_in_hand(P0, free_spell("Test Draw", Effect::draw(1)))
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (2, 2));
    assert_eq!(s.abilities_of(bears).len(), 0);
    let s = destroy(&s, bf(&s, P0, &SOL_RING));
    assert_eq!(life(&s), (20, 20));
    let s = resolve_stack(&cast_named(&s, P0, "Test Draw", vec![]));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// The trigger when attacking a player: the counter, deathtouch and
/// indestructible.
#[test]
fn agent_of_the_shadow_thieves_rewards_attacking_the_leader() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&AGENT_OF_THE_SHADOW_THIEVES))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .life(P0, 40)
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    // P0's own life total isn't compared.
    let s = resolve_stack(&attack(&s, P0, &[bears], P1));
    assert_eq!(pt(&s, bears), (3, 3));
    assert_eq!(plus_counters(&s, bears), 1);
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
}

/// Attacking a planeswalker isn't attacking a player.
#[test]
fn attacking_a_planeswalker_is_not_attacking_a_player() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&AGENT_OF_THE_SHADOW_THIEVES))
        .battlefield(P0, &[ELDER_BRAIN])
        .permanent(P1, test_jace())
        .hand(P1, &[FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let brain = bf(&s, P0, &ELDER_BRAIN);
    let jace = s
        .permanents()
        .find(|o| o.controller == P1)
        .map(|o| o.id)
        .unwrap();
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: brain,
                target: AttackTarget::Planeswalker(jace),
            }],
        )
        .build(),
    );
    assert!(s.stack.is_empty());
}

/// Menace and +X/+0 for the creature cards in the creature's controller's
/// graveyard, which is the opponent's while they control it (the ruling).
#[test]
fn criminal_past_counts_its_controllers_graveyard() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&CRIMINAL_PAST))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .graveyard(P1, &[SERRA_ANGEL])
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!(pt(&s, bears), (4, 2));
    assert!(s.has_keyword(bears, Keyword::Menace));
    assert_eq!(pt(&s, giant), (3, 3), "not a creature you own");
    let s = give_away(&s, P0, bears);
    assert_eq!(pt(&s, bears), (3, 2));
    assert!(s.has_keyword(bears, Keyword::Menace));
}

/// +3/+3, flying, deathtouch, ward—pay 3 life, and the upkeep sacrifice,
/// which the creature itself may be.
#[test]
fn cultist_of_the_absolute_empowers_and_demands() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&CULTIST_OF_THE_ABSOLUTE))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .active_player(P1)
        .card_in_hand(P1, doom())
        .card_in_hand(P1, doom())
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (5, 5));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    let s = resolve_top(&cast_named(
        &s,
        P1,
        "Test Doom",
        vec![Target::Object(bears)],
    ));
    let unpaid = pay(&s, P1, None);
    assert!(unpaid.stack.is_empty());
    assert!(unpaid.object(bears).is_some());
    let paid = resolve_stack(&pay(&s, P1, Some(Payment::from_pool())));
    assert_eq!(paid.player(P1).life, 17);
    assert!(paid.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());

    let s = at_upkeep_of(
        Scenario::new()
            .permanent(P0, with_commanders(&CULTIST_OF_THE_ABSOLUTE))
            .battlefield(P0, &[GRIZZLY_BEARS]),
        P0,
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// The commander becoming tapped pumps it and your creatures sharing a type
/// with it, once each, and gives them undying; others get nothing. It works
/// out the types of the creature even if it has left by then (rule 608.2h).
#[test]
fn haunted_one_haunts_the_creatures_of_its_kind() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&HAUNTED_ONE))
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[ELVISH_MYSTIC])
        .add_not_owned();
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let index = s
        .abilities_of(elves)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate(&s, P0, elves, index, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 1);
    let theirs = bf(&s, P1, &ELVISH_MYSTIC);
    let friend = bf(&s, P0, &FYNDHORN_ELVES);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);

    let done = resolve_stack(&s);
    assert_eq!(pt(&done, elves), (3, 1));
    assert_eq!(pt(&done, friend), (3, 1));
    assert_eq!(pt(&done, bears), (2, 2));
    assert_eq!(pt(&done, theirs), (1, 1));
    // Undying brings it back with a counter.
    let back = destroy(&done, friend);
    let friend_again = bf(&back, P0, &FYNDHORN_ELVES);
    assert_eq!(plus_counters(&back, friend_again), 1);

    // The tapped creature dies in response.
    let s = resolve_top(&cast_named(
        &s,
        P0,
        "Test Doom",
        vec![Target::Object(elves)],
    ));
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, friend), (3, 1));
    assert_eq!(pt(&s, bears), (2, 2));
}

trait NotOwned {
    fn add_not_owned(self) -> GameState;
}

impl NotOwned for Scenario {
    /// Two more creatures of P0's, and a doom in hand.
    fn add_not_owned(self) -> GameState {
        self.battlefield(P0, &[FYNDHORN_ELVES, GRIZZLY_BEARS])
            .card_in_hand(P0, doom())
            .build()
    }
}

/// The first draw each turn looks at two cards, bins one, and draws; the
/// next draw is a plain one, and so is an opponent's.
#[test]
fn scion_of_halaster_improves_the_first_draw_each_turn() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&SCION_OF_HALASTER))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND, SWAMP, PLAINS])
        .card_in_hand(P0, free_spell("Test Draw Two", Effect::draw(2)))
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Test Draw Two", vec![]));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.pending.is_none(), "asked once: {:?}", s.pending);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Spells ----------------------------------------------------------------------------

/// Exile a creature you control (not an opponent's), only as a sorcery.
#[test]
fn altar_of_bhaal_trades_a_creature_for_one_in_the_graveyard() {
    let build = |step| {
        Scenario::new()
            .battlefield(P0, &[ALTAR_OF_BHAAL_BONE_OFFERING, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .graveyard(P0, &[SERRA_ANGEL, FOREST])
            .mana(P0, ManaType::Black, 3)
            .step(step)
            .build()
    };
    let try_it = |s: &GameState, exiled: ObjectId| {
        let altar = bf(s, P0, &ALTAR_OF_BHAAL_BONE_OFFERING);
        let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
        activate(
            s,
            P0,
            altar,
            ability_index(s, altar, "Exile a creature"),
            vec![Target::Object(angel)],
            Payment {
                additional: vec![AdditionalCost::Exile(exiled)],
                ..Payment::from_pool()
            },
        )
    };
    let s = build(Step::PrecombatMain);
    assert!(try_it(&s, bf(&s, P1, &HILL_GIANT)).is_err());
    let done = resolve_stack(&try_it(&s, bf(&s, P0, &GRIZZLY_BEARS)).unwrap());
    assert!(done.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(exiled_owned_by(&done, P0).len(), 1);
    let s = build(Step::Upkeep);
    assert!(try_it(&s, bf(&s, P0, &GRIZZLY_BEARS)).is_err());
}

/// The adventure makes a tapped 4/1 with menace, then the artifact may be
/// cast from exile.
#[test]
fn bone_offering_makes_a_tapped_skeleton() {
    let s = Scenario::new()
        .hand(P0, &[ALTAR_OF_BHAAL_BONE_OFFERING])
        .mana(P0, ManaType::Black, 5)
        .build();
    let card = s.find_in_hand(P0, &ALTAR_OF_BHAAL_BONE_OFFERING).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let skeleton = s.find_on_battlefield_named(P0, "Skeleton Token").unwrap();
    assert!(s.object(skeleton).unwrap().tapped);
    assert_eq!(pt(&s, skeleton), (4, 1));
    assert!(s.has_keyword(skeleton, Keyword::Menace));
    let card = exiled(&s, &ALTAR_OF_BHAAL_BONE_OFFERING);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &ALTAR_OF_BHAAL_BONE_OFFERING)
            .is_some()
    );
}

/// The roll limits the total mana value of the targets chosen after it,
/// from any graveyard; none may be chosen.
#[test]
fn ancient_brass_dragon_returns_creatures_up_to_the_roll() {
    let s = Scenario::new()
        .battlefield(P0, &[ANCIENT_BRASS_DRAGON])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .graveyard(P1, &[SERRA_ANGEL, FOREST])
        .build();
    let dragon = bf(&s, P0, &ANCIENT_BRASS_DRAGON);
    let s = hit_unblocked(&s, dragon);
    let s = resolve_top(&rolling(s, 7));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let mine = |s: &GameState, c: &OracleId| Target::Object(s.find_in_graveyard(P0, c).unwrap());
    let angel = Target::Object(s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap());
    let forest = Target::Object(s.find_in_graveyard(P1, &FOREST).unwrap());
    let (bears, giant) = (mine(&s, &GRIZZLY_BEARS), mine(&s, &HILL_GIANT));
    let try_targets = |targets: Vec<Target>| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(try_targets(vec![angel, giant]).is_err(), "9 is more than 7");
    assert!(try_targets(vec![forest]).is_err());
    let none = resolve_stack(&try_targets(vec![]).unwrap());
    assert_eq!(none.permanents_controlled_by(P0).len(), 1);
    let both = resolve_stack(&try_targets(vec![angel, bears]).unwrap());
    assert!(both.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(both.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Armor of Shadows; Arms of Hadar on one player's creatures; Myrkul's
/// Invoker and Entropic Cloud on yours.
#[test]
fn creature_boosts_and_shrinks() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ARMOR_OF_SHADOWS, ARMS_OF_HADAR])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, ELITE_VANGUARD])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast_paid(&s, &ARMOR_OF_SHADOWS, vec![Target::Object(bears)]);
    assert_eq!(pt(&s, bears), (3, 2));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    let s = cast_paid(&s, &ARMS_OF_HADAR, vec![Target::Player(P1)]);
    assert_eq!(pt(&s, bears), (3, 2));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (1, 1));
    assert!(s.find_in_graveyard(P1, &ELITE_VANGUARD).is_some());

    let s = Scenario::new()
        .hand(P0, &[TOPAZ_DRAGON_ENTROPIC_CLOUD])
        .battlefield(P0, &[MYRKULS_INVOKER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 10)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&use_ability(&s, P0, &MYRKULS_INVOKER, "Psychic Blades", vec![]).unwrap());
    assert_eq!(pt(&s, bears), (4, 2));
    assert!(s.has_keyword(bears, Keyword::Menace));
    assert_eq!(pt(&s, giant), (3, 3));
    let card = s.find_in_hand(P0, &TOPAZ_DRAGON_ENTROPIC_CLOUD).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    assert!(!s.has_keyword(giant, Keyword::Deathtouch));
}

/// Astarion's Thirst: the exiled creature's power in counters on a commander
/// you control; with no commander it only exiles.
#[test]
fn astarions_thirst_feeds_a_commander() {
    let build = |card: CardDefinition| {
        Scenario::new()
            .card_in_hand(P0, card)
            .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
            .battlefield(P1, &[HILL_GIANT])
            .attached(P1, &HOLY_STRENGTH, P1, &HILL_GIANT)
            .mana(P0, ManaType::Black, 4)
            .build()
    };
    let go = |s: &GameState| {
        let giant = bf(s, P1, &HILL_GIANT);
        resolve_top(&cast_named(
            s,
            P0,
            "Astarion's Thirst",
            vec![Target::Object(giant)],
        ))
    };
    let s = go(&build(with_commanders(&ASTARIONS_THIRST)));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = choose(&s, P0, vec![bears]);
    // Holy Strength gives +1/+2.
    assert_eq!(plus_counters(&s, bears), 4);
    assert_eq!(plus_counters(&s, bf(&s, P0, &SERRA_ANGEL)), 0);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);

    let s = go(&build(cards::card(&ASTARIONS_THIRST).unwrap()));
    assert!(s.pending.is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    assert_eq!(plus_counters(&s, bf(&s, P0, &GRIZZLY_BEARS)), 0);
}

/// Atrocious Experiment mills first; Eldritch Pact counts the target
/// player's graveyard once.
#[test]
fn card_draw_for_life() {
    let s = Scenario::new()
        .hand(P0, &[ATROCIOUS_EXPERIMENT])
        .library(P1, &[FOREST, FOREST, ISLAND, ISLAND, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast_paid(&s, &ATROCIOUS_EXPERIMENT, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(s.find_in_hand(P1, &FOREST).is_none());
    assert_eq!(life(&s), (20, 18));

    let s = Scenario::new()
        .hand(P0, &[ELDRITCH_PACT])
        .graveyard(P1, &[FOREST, ISLAND, SWAMP])
        .graveyard(P0, &[FOREST])
        .unknown_library(P1, 9)
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = cast_paid(&s, &ELDRITCH_PACT, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).hand.len(), 3);
    assert_eq!(life(&s), (20, 17));
}

/// Any number of the three deals, each once, at least one.
#[test]
fn black_market_connections_offers_three_deals() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .turn(2)
        .battlefield(P0, &[BLACK_MARKET_CONNECTIONS])
        .unknown_library(P0, 5)
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerMode { .. }))
    });
    assert_eq!(s.turn.step, Step::PrecombatMain);
    let hand = s.player(P0).hand.len();
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 3
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let mut all = option(&s, P0, 0);
    all = option(&all, P0, 1);
    all = resolve_stack(&option(&all, P0, 2));
    assert_eq!(life(&all), (14, 20));
    assert_eq!(treasures(&all, P0), 1);
    assert_eq!(all.player(P0).hand.len(), hand + 1);
    let shifter = all
        .find_on_battlefield_named(P0, "Shapeshifter Token")
        .unwrap();
    assert_eq!(pt(&all, shifter), (3, 2));
    assert!(all.characteristics(shifter).unwrap().has_subtype("Goblin"));
}

/// A tapped Treasure for each nontoken creature destroyed: not for a token
/// or an indestructible one.
#[test]
fn blood_money_pays_for_nontoken_creatures() {
    let s = Scenario::new()
        .hand(P0, &[BLOOD_MONEY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, DARKSTEEL_MYR])
        .permanent(P1, cards::token(&cards::token_ids::SAPROLING).unwrap())
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = cast_paid(&s, &BLOOD_MONEY, vec![]);
    assert_eq!(treasures(&s, P0), 2);
    assert!(
        s.permanents()
            .filter(|o| o.card.name == "Treasure Token")
            .all(|o| o.tapped)
    );
    assert_eq!(s.permanents_controlled_by(P1).len(), 1);
}

/// Its target is chosen before it's sacrificed, so it can't be itself.
#[test]
fn bonecaller_cleric_returns_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BONECALLER_CLERIC])
        .graveyard(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let cleric = bf(&s, P0, &BONECALLER_CLERIC);
    assert!(
        use_ability(
            &s,
            P0,
            &BONECALLER_CLERIC,
            "Return",
            vec![Target::Object(cleric)]
        )
        .is_err()
    );
    let giant = Target::Object(s.find_in_graveyard(P0, &HILL_GIANT).unwrap());
    let s = resolve_stack(&use_ability(&s, P0, &BONECALLER_CLERIC, "Return", vec![giant]).unwrap());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &BONECALLER_CLERIC).is_some());
}

/// The stolen creature is cast with mana of any color, and its owner loses
/// life for it; your own permanents cost nobody anything.
#[test]
fn brainstealer_dragon_plays_the_opponents_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAINSTEALER_DRAGON, SWAMP, SWAMP, SWAMP, SWAMP])
        .library(P1, &[HILL_GIANT, FOREST, FOREST])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_stack(&at_end_step(&s));
    let giant = exiled(&s, &HILL_GIANT);
    // It lasts: on P0's next turn.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&SWAMP))
        .map(|o| o.id)
        .collect();
    let s = cast_from(&s, P0, giant, vec![], Payment::tap(&lands)).unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert_eq!(life(&s), (20, 16));
}

/// Burakos alone is a party of one whatever its four types; a second
/// creature fills another slot.
#[test]
fn burakos_counts_the_party() {
    let run = |others: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[BURAKOS_PARTY_LEADER])
            .battlefield(P0, others)
            .step(Step::DeclareAttackers)
            .build();
        let burakos = bf(&s, P0, &BURAKOS_PARTY_LEADER);
        resolve_stack(&attack(&s, P0, &[burakos], P1))
    };
    let s = run(&[]);
    assert_eq!((life(&s), treasures(&s, P0)), ((20, 19), 1));
    let s = run(&[ZHENTARIM_BANDIT, GRIZZLY_BEARS]);
    assert_eq!((life(&s), treasures(&s, P0)), ((20, 18), 2));
}

/// Each player sacrifices a nontoken creature of their choice; Chain Devil
/// can be it.
#[test]
fn chain_devil_takes_a_creature_from_each_player() {
    let s = Scenario::new()
        .hand(P0, &[CHAIN_DEVIL])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .permanent(P1, cards::token(&cards::token_ids::SAPROLING).unwrap())
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast_paid(&s, &CHAIN_DEVIL, vec![]));
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = choose(&s, P1, vec![giant]);
    assert!(s.find_in_graveyard(P0, &CHAIN_DEVIL).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.permanents_controlled_by(P1).len(), 2);
}

/// Elder Brain exiles the hand face up, the player draws as many, and you
/// may play the cards with mana of any color for as long as they're exiled.
#[test]
fn elder_brain_steals_the_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[ELDER_BRAIN, SWAMP])
        .hand(P1, &[FOREST, LIGHTNING_BOLT])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .step(Step::DeclareAttackers)
        .build();
    let brain = bf(&s, P0, &ELDER_BRAIN);
    let s = resolve_stack(&attack(&s, P0, &[brain], P1));
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.player(P1).library.len(), 1);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let forest = exiled(&s, &FOREST);
    let swamp = bf(&s, P0, &SWAMP);
    let s = cast_from(
        &s,
        P0,
        bolt,
        vec![Target::Player(P1)],
        Payment::tap(&[swamp]),
    )
    .unwrap();
    let s = resolve_stack(&s);
    assert_eq!(life(&s), (20, 17));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority == Some(P0)
    });
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// The creature comes with a corpse counter and is exiled if it would leave,
/// counter or no counter; you take the initiative; the card escapes for
/// five others.
#[test]
fn from_the_catacombs_raises_a_creature_once() {
    let s = Scenario::new()
        .graveyard(
            P0,
            &[FROM_THE_CATACOMBS, FOREST, FOREST, FOREST, FOREST, FOREST],
        )
        .graveyard(P1, &[HILL_GIANT])
        .library(P0, &[FOREST, SWAMP])
        .card_in_hand(P0, doom())
        .mana(P0, ManaType::Black, 5)
        .build();
    let card = s.find_in_graveyard(P0, &FROM_THE_CATACOMBS).unwrap();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let forests: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| *id != card)
        .collect();
    let escape = |n: usize| {
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(giant)],
            Payment {
                alternative: Some(AlternativeCost::Escape),
                additional: forests[..n]
                    .iter()
                    .map(|id| AdditionalCost::Exile(*id))
                    .collect(),
                ..Payment::from_pool()
            },
        )
    };
    assert!(escape(4).is_err());
    let s = resolve_top(&escape(5).unwrap());
    let giant = bf(&s, P0, &HILL_GIANT);
    assert_eq!(
        s.object(giant)
            .unwrap()
            .counters
            .get(&CounterKind::Named("corpse".into())),
        Some(&1)
    );
    assert_eq!(s.initiative, Some(P0));
    assert!(s.find_in_graveyard(P0, &FROM_THE_CATACOMBS).is_some());
    let s = resolve_top(&cast_named(
        &s,
        P0,
        "Test Doom",
        vec![Target::Object(giant)],
    ));
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

/// Disintegration Ray costs life for the enchantment's mana value; Death Ray
/// gives your creatures deathtouch.
#[test]
fn ghastly_death_tyrant_has_two_rays() {
    let s = Scenario::new()
        .hand(P0, &[GHASTLY_DEATH_TYRANT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GLORIOUS_ANTHEM, HILL_GIANT])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = cast_paid(&s, &GHASTLY_DEATH_TYRANT, vec![]);
    let anthem = bf(&s, P1, &GLORIOUS_ANTHEM);
    let ray = choose_targets(&option(&s, P0, 0), P0, vec![Target::Object(anthem)]);
    let ray = resolve_stack(&ray);
    assert!(ray.find_in_graveyard(P1, &GLORIOUS_ANTHEM).is_some());
    assert_eq!(life(&ray), (17, 20));
    let death = resolve_stack(&option(&s, P0, 1));
    assert!(death.has_keyword(bf(&death, P0, &GRIZZLY_BEARS), Keyword::Deathtouch));
    assert!(!death.has_keyword(bf(&death, P1, &HILL_GIANT), Keyword::Deathtouch));
}

/// The equipped creature grows as another creature of yours dies, not an
/// opponent's; the adventure returns a creature card.
#[test]
fn ghost_lantern_feeds_on_your_dead() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &GHOST_LANTERN_BIND_SPIRIT, P0, &GRIZZLY_BEARS)
        .battlefield(P0, &[ELITE_VANGUARD])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, doom())
        .card_in_hand(P0, doom())
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = destroy(&s, bf(&s, P1, &HILL_GIANT));
    assert_eq!(plus_counters(&s, bears), 0);
    let s = destroy(&s, bf(&s, P0, &ELITE_VANGUARD));
    assert_eq!(plus_counters(&s, bears), 1);

    let s = Scenario::new()
        .hand(P0, &[GHOST_LANTERN_BIND_SPIRIT])
        .graveyard(P0, &[HILL_GIANT, FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s.find_in_hand(P0, &GHOST_LANTERN_BIND_SPIRIT).unwrap();
    let giant = Target::Object(s.find_in_graveyard(P0, &HILL_GIANT).unwrap());
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![giant], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
}

/// Four creature cards in your graveyard; the adventure mills four.
#[test]
fn gray_slaad_grows_dangerous_with_a_full_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAY_SLAAD_ENTROPIC_DECAY])
        .hand(P0, &[GRAY_SLAAD_ENTROPIC_DECAY])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .library(P0, &[GRIZZLY_BEARS, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let slaad = bf(&s, P0, &GRAY_SLAAD_ENTROPIC_DECAY);
    assert!(!s.has_keyword(slaad, Keyword::Menace));
    assert!(!s.has_keyword(slaad, Keyword::Deathtouch));
    let card = s.find_in_hand(P0, &GRAY_SLAAD_ENTROPIC_DECAY).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).library.len(), 1);
    assert!(s.has_keyword(slaad, Keyword::Menace));
    assert!(s.has_keyword(slaad, Keyword::Deathtouch));
}

/// Guildsworn Prowler draws unless it died while blocking.
#[test]
fn guildsworn_prowler_draws_unless_it_was_blocking() {
    let base = |p: PlayerId| {
        Scenario::new()
            .battlefield(p, &[GUILDSWORN_PROWLER])
            .unknown_library(p, 5)
            .card_in_hand(P0, doom())
    };
    let s = base(P0).build();
    let s = destroy(&s, bf(&s, P0, &GUILDSWORN_PROWLER));
    assert_eq!(s.player(P0).hand.len(), 1);

    // Attacking isn't blocking.
    let s = base(P0).step(Step::DeclareAttackers).build();
    let prowler = bf(&s, P0, &GUILDSWORN_PROWLER);
    let s = destroy(&attack(&s, P0, &[prowler], P1), prowler);
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = base(P1)
        .battlefield(P0, &[HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let s = attack(&s, P0, &[bf(&s, P0, &HILL_GIANT)], P1);
    let s = to_declare_blockers(&s);
    let prowler = bf(&s, P1, &GUILDSWORN_PROWLER);
    let s = block(&s, P1, prowler, bf(&s, P0, &HILL_GIANT));
    let s = destroy(&s, prowler);
    assert_eq!(s.player(P1).hand.len(), 0);
}

/// The opponent chooses the card; you may play it with mana of any color;
/// it goes back if it's still exiled when the Devourer leaves.
#[test]
fn intellect_devourer_borrows_a_card() {
    let s = Scenario::new()
        .hand(P0, &[INTELLECT_DEVOURER])
        .card_in_hand(P0, doom())
        .hand(P1, &[LIGHTNING_BOLT, FOREST])
        .battlefield(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 4)
        .build();
    let cast_it = cast_paid(&s, &INTELLECT_DEVOURER, vec![]);
    let s = resolve_top(&cast_it);
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P1, vec![bolt]);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let devourer = bf(&s, P0, &INTELLECT_DEVOURER);

    let back = destroy(&s, devourer);
    assert!(back.find_in_hand(P1, &LIGHTNING_BOLT).is_some());

    let swamp = bf(&s, P0, &SWAMP);
    let s = resolve_stack(
        &cast_from(
            &s,
            P0,
            bolt,
            vec![Target::Player(P1)],
            Payment::tap(&[swamp]),
        )
        .unwrap(),
    );
    assert_eq!(life(&s), (20, 17));
    let s = destroy(&s, devourer);
    assert_eq!(s.player(P1).hand.len(), 1, "the played card stays away");

    // It left before its ability resolved: nothing is exiled.
    let devourer = bf(&cast_it, P0, &INTELLECT_DEVOURER);
    let s = resolve_top(&cast_named(
        &cast_it,
        P0,
        "Test Doom",
        vec![Target::Object(devourer)],
    ));
    let mut s = resolve_stack(&s);
    if s.pending.is_some() {
        let forest = s.find_in_hand(P1, &FOREST).unwrap();
        s = choose(&s, P1, vec![forest]);
    }
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Another creature or an artifact, not itself.
#[test]
fn mold_folk_eats_creatures_and_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[MOLD_FOLK, GRIZZLY_BEARS, SOL_RING, FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let folk = bf(&s, P0, &MOLD_FOLK);
    let i = ability_index(&s, folk, "Mold Harvest");
    let eat = |s: &GameState, what: ObjectId| activate(s, P0, folk, i, vec![], sacrificing(what));
    assert!(eat(&s, folk).is_err());
    assert!(eat(&s, bf(&s, P0, &FOREST)).is_err());
    let s = resolve_top(&eat(&s, bf(&s, P0, &GRIZZLY_BEARS)).unwrap());
    let s = resolve_top(&eat(&s, bf(&s, P0, &SOL_RING)).unwrap());
    assert_eq!(pt(&s, folk), (3, 3));
}

/// 1-19: a creature of the opponent's choice; 20: one with the greatest
/// power.
#[test]
fn myrkuls_edict_on_each_row() {
    let s = Scenario::new()
        .hand(P0, &[MYRKULS_EDICT])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, ELITE_VANGUARD])
        .mana(P0, ManaType::Black, 2)
        .build();
    for natural in [9, 10, 19] {
        let s = cast_paid(&rolling(s.clone(), natural), &MYRKULS_EDICT, vec![]);
        let vanguard = bf(&s, P1, &ELITE_VANGUARD);
        let s = choose(&s, P1, vec![vanguard]);
        assert_eq!(s.permanents_controlled_by(P1).len(), 2);
        assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    }
    let s = cast_paid(&rolling(s, 20), &MYRKULS_EDICT, vec![]);
    assert!(s.pending.is_none(), "only one has the greatest power");
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Once for permanents leaving together, itself included, wherever they go;
/// not for an opponent's.
#[test]
fn nefarious_imp_scries_as_permanents_leave() {
    let s = Scenario::new()
        .battlefield(P0, &[NEFARIOUS_IMP, GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .card_in_hand(P0, doom())
        .card_in_hand(
            P0,
            free_spell(
                "Test Exile",
                Effect::exile(Objects::Matching(ObjectFilter::permanent())),
            ),
        )
        .build();
    let quiet = destroy(&s, bf(&s, P1, &HILL_GIANT));
    assert!(quiet.pending.is_none() && quiet.stack.is_empty());
    let s = resolve_top(&cast_named(&s, P0, "Test Exile", vec![]));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = keep_all(&s);
    assert!(s.stack.is_empty());
}

/// Nothic's three rows.
#[test]
fn nothic_rolls_for_insight() {
    for (natural, n) in [(1, 1), (9, 1), (10, 2), (19, 2), (20, 7)] {
        let s = Scenario::new()
            .battlefield(P0, &[NOTHIC])
            .unknown_library(P0, 10)
            .card_in_hand(P0, doom())
            .build();
        let s = destroy(&rolling(s.clone(), natural), bf(&s, P0, &NOTHIC));
        assert_eq!(s.player(P0).hand.len(), n as usize, "natural {natural}");
        assert_eq!(life(&s), (20 - n, 20));
    }
}

/// The equipped creature grows by the drawn card's mana value and you lose
/// that much life, but not the game while it's attached; a replaced draw
/// gives nothing.
#[test]
fn pact_weapon_keeps_you_alive_at_a_price() {
    let base = |extra: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &PACT_WEAPON, P0, &GRIZZLY_BEARS)
            .battlefield(P0, extra)
            .life(P0, 3)
            .library(P0, &[SERRA_ANGEL, HILL_GIANT, FOREST, FOREST])
            .card_in_hand(P0, doom())
            .step(Step::DeclareAttackers)
            .build()
    };
    let s = base(&[]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&attack(&s, P0, &[bears], P1));
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(pt(&s, bears), (7, 7));
    assert_eq!(s.player(P0).life, -2);
    assert!(!s.is_finished());
    // Once it's attached to nothing, the game is lost.
    let s = resolve_top(&cast_named(
        &s,
        P0,
        "Test Doom",
        vec![Target::Object(bears)],
    ));
    assert!(s.is_finished());

    // Two draws instead of one: neither is "that card".
    let s = base(&[THOUGHT_REFLECTION]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&attack(&s, P0, &[bears], P1));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(pt(&s, bears), (2, 2));
    assert_eq!(s.player(P0).life, 3);
}

/// Pact Weapon's equip cost is discarding a card.
#[test]
fn pact_weapon_equips_for_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, PACT_WEAPON])
        .hand(P0, &[FOREST])
        .life(P0, 1)
        .build();
    let weapon = bf(&s, P0, &PACT_WEAPON);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let equip = |payment| {
        activate(
            &s,
            P0,
            weapon,
            ability_index(&s, weapon, "Equip"),
            vec![Target::Object(bears)],
            payment,
        )
    };
    assert!(equip(Payment::from_pool()).is_err());
    let s = resolve_top(
        &equip(Payment {
            additional: vec![AdditionalCost::Discard(forest)],
            ..Payment::from_pool()
        })
        .unwrap(),
    );
    assert_eq!(s.object(weapon).unwrap().attached_to, Some(bears));
}

/// The end-step counter needs the initiative as it triggers.
#[test]
fn passageway_seer_grows_while_you_have_the_initiative() {
    let base = Scenario::new()
        .battlefield(P0, &[PASSAGEWAY_SEER])
        .unknown_library(P0, 5);
    let s = at_end_step(&base.clone().initiative(P0).build());
    let s = resolve_stack(&s);
    assert_eq!(plus_counters(&s, bf(&s, P0, &PASSAGEWAY_SEER)), 1);
    let s = at_end_step(&base.initiative(P1).build());
    assert!(s.stack.is_empty());
}

/// Underdark Explorer, Passageway Seer, Ravenloft Adventurer and Vicious
/// Battlerager each take the initiative as they enter.
#[test]
fn creatures_that_take_the_initiative() {
    for card in [
        UNDERDARK_EXPLORER,
        PASSAGEWAY_SEER,
        RAVENLOFT_ADVENTURER,
        VICIOUS_BATTLERAGER,
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::Black, 5)
            .initiative(P1)
            .build();
        let s = resolve_top(&cast_paid(&s, &card, vec![]));
        assert_eq!(s.initiative, Some(P0), "{card}");
    }
}

/// An opponent's creature that would die is exiled with a hit counter; the
/// attack trigger counts those the defending player owns, once a dungeon is
/// completed.
#[test]
fn ravenloft_adventurer_counts_its_hits() {
    let s = Scenario::new()
        .battlefield(P0, &[RAVENLOFT_ADVENTURER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, ELITE_VANGUARD])
        .permanent(P1, cards::token(&cards::token_ids::SAPROLING).unwrap())
        .exile(P1, &[FOREST])
        .card_in_hand(P0, doom())
        .card_in_hand(P0, doom())
        .card_in_hand(P0, doom())
        .card_in_hand(P0, doom())
        .build();
    let s = destroy(&s, bf(&s, P1, &HILL_GIANT));
    let s = destroy(&s, bf(&s, P1, &ELITE_VANGUARD));
    let s = destroy(
        &s,
        s.find_on_battlefield_named(P1, "Saproling Token").unwrap(),
    );
    let s = destroy(&s, bf(&s, P0, &GRIZZLY_BEARS));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let giant = exiled(&s, &HILL_GIANT);
    assert_eq!(
        s.object(giant)
            .unwrap()
            .counters
            .get(&CounterKind::Named("hit".into())),
        Some(&1)
    );
    let s = to_declare_attackers(&s);
    let adventurer = bf(&s, P0, &RAVENLOFT_ADVENTURER);
    let without = attack(&s, P0, &[adventurer], P1);
    assert!(without.stack.is_empty());
    let with = resolve_stack(&attack(&dungeon_done(s), P0, &[adventurer], P1));
    assert_eq!(life(&with), (20, 18));
}

/// One Treasure, or three with a dungeon completed; nothing without the
/// initiative, dungeon or not (the ruling).
#[test]
fn safana_collects_treasure() {
    let base = |p: PlayerId| {
        Scenario::new()
            .battlefield(P0, &[SAFANA_CALIMPORT_CUTTHROAT])
            .unknown_library(P0, 5)
            .initiative(p)
            .build()
    };
    let end = |s: &GameState| treasures(&resolve_stack(&at_end_step(s)), P0);
    assert_eq!(end(&base(P0)), 1);
    assert_eq!(end(&dungeon_done(base(P0))), 3);
    assert_eq!(end(&dungeon_done(base(P1))), 0);
}

/// Each player's end step, if nothing left the battlefield this turn.
#[test]
fn sarevok_punishes_a_quiet_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SAREVOK_DEATHBRINGER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, doom())
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let quiet = resolve_stack(&at_end_step(&s));
    assert_eq!(life(&quiet), (17, 20));
    let next = advance_until(&quiet, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End && s.priority.is_some()
    });
    assert_eq!(life(&resolve_stack(&next)), (17, 17));
    let s = destroy(&s, bf(&s, P1, &GRIZZLY_BEARS));
    assert!(at_end_step(&s).stack.is_empty());
}

/// X is the sacrificed creature's power as it was, counters included; not
/// Shadowheart herself.
#[test]
fn shadowheart_draws_for_the_sacrificed_power() {
    let s = Scenario::new()
        .battlefield(P0, &[SHADOWHEART_DARK_JUSTICIAR, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 2)
        .build();
    let her = bf(&s, P0, &SHADOWHEART_DARK_JUSTICIAR);
    let i = ability_index(&s, her, "Draw X");
    assert!(activate(&s, P0, her, i, vec![], sacrificing(her)).is_err());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&activate(&s, P0, her, i, vec![], sacrificing(bears)).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// The target is chosen after milling, when there are four creature cards,
/// the milled one included; with three nothing more happens, and with an
/// empty library nothing is milled.
#[test]
fn sigil_of_myrkul_mills_then_blesses() {
    let run = |library: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[SIGIL_OF_MYRKUL, GRIZZLY_BEARS])
            .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
            .library(P0, library)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.step == Step::BeginningOfCombat && s.stack.len() == 1
        });
        resolve_top(&s)
    };
    let s = run(&[ELITE_VANGUARD]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    let s = run(&[FOREST]);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 4);
}

/// With four creature cards already there but nothing to mill, "when you do"
/// doesn't happen.
#[test]
fn sigil_of_myrkul_needs_a_card_milled() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGIL_OF_MYRKUL, GRIZZLY_BEARS])
        .graveyard(
            P0,
            &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL, ELITE_VANGUARD],
        )
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.stack.len() == 1
    });
    let s = resolve_top(&s);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// The milled card comes to hand unless the opponent pays 3 life.
#[test]
fn sivriss_mills_and_bargains() {
    let s = Scenario::new()
        .battlefield(P0, &[SIVRISS_NIGHTMARE_SPEAKER, SOL_RING])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .graveyard(P0, &[HILL_GIANT])
        .build();
    let her = bf(&s, P0, &SIVRISS_NIGHTMARE_SPEAKER);
    let i = ability_index(&s, her, "For each opponent");
    assert!(activate(&s, P0, her, i, vec![], sacrificing(her)).is_err());
    let ring = bf(&s, P0, &SOL_RING);
    let s = resolve_top(&activate(&s, P0, her, i, vec![], sacrificing(ring)).unwrap());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    let no = pay(&s, P1, None);
    assert!(no.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(no.find_in_graveyard(P0, &HILL_GIANT).is_some());
    let yes = pay(&s, P1, Some(Payment::from_pool()));
    assert_eq!(yes.player(P1).life, 17);
    assert!(yes.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

/// Party creature cards in your graveyard have unearth {1}{B}; others don't.
#[test]
fn solemn_doomguide_unearths_the_party() {
    let s = Scenario::new()
        .battlefield(P0, &[SOLEMN_DOOMGUIDE])
        .graveyard(P0, &[ZHENTARIM_BANDIT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.abilities_of(bears).is_empty());
    let s = activate_from_graveyard(&s, P0, &ZHENTARIM_BANDIT, "Unearth", Payment::from_pool());
    let bandit = bf(&s, P0, &ZHENTARIM_BANDIT);
    assert!(s.has_keyword(bandit, Keyword::Haste));
}

/// Stirge can't block, and is drained for a card.
#[test]
fn stirge_drains_blood() {
    let s = Scenario::new()
        .battlefield(P0, &[STIRGE])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &STIRGE, "Blood Drain", vec![]).unwrap());
    assert_eq!((s.player(P0).hand.len(), life(&s)), (1, (19, 20)));
    assert!(s.find_in_graveyard(P0, &STIRGE).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[STORMFRONT_PEGASUS])
        .battlefield(P1, &[STIRGE])
        .step(Step::DeclareAttackers)
        .build();
    let pegasus = bf(&s, P0, &STORMFRONT_PEGASUS);
    let s = attack(&s, P0, &[pegasus], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step == Step::EndOfCombat
    });
    assert!(
        s.pending.is_none()
            || try_declare_blocks(&s, P1, &[(bf(&s, P1, &STIRGE), pegasus)]).is_err()
    );
}

/// Milling is optional, the return isn't; with fewer than three cards in
/// the library milling can't be chosen (the ruling).
#[test]
fn summon_undead_may_mill_first() {
    let run = |library: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[SUMMON_UNDEAD])
            .graveyard(P0, &[GRIZZLY_BEARS])
            .library(P0, library)
            .mana(P0, ManaType::Black, 5)
            .build();
        cast_paid(&s, &SUMMON_UNDEAD, vec![])
    };
    let s = run(&[SERRA_ANGEL, FOREST, FOREST]);
    let no = option(&s, P0, 0);
    let no = if no.pending.is_some() {
        let bears = no.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
        choose(&no, P0, vec![bears])
    } else {
        no
    };
    assert!(no.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let yes = option(&s, P0, 1);
    let angel = yes.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &yes,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let yes = choose(&yes, P0, vec![angel]);
    assert!(yes.find_on_battlefield(P0, &SERRA_ANGEL).is_some());

    let few = run(&[SERRA_ANGEL, FOREST]);
    assert!(
        apply(
            &few,
            GameAction::ChooseOption {
                player: P0,
                option: 1
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Its power counts each Crab, Ooze or Horror once, in every zone; exiling a
/// creature card from an opponent's graveyard copies it, exiling none
/// doesn't.
#[test]
fn uchuulon_multiplies() {
    let s = Scenario::new()
        .battlefield(P0, &[UCHUULON, INTELLECT_DEVOURER])
        .battlefield(P1, &[NOTHIC])
        .graveyard(P0, &[UCHUULON])
        .graveyard(P1, &[HILL_GIANT, FOREST])
        .build();
    let uchuulon = bf(&s, P0, &UCHUULON);
    assert_eq!(pt(&s, uchuulon), (2, 4));
    let buried = s.find_in_graveyard(P0, &UCHUULON).unwrap();
    assert_eq!(s.power(buried), Some(2));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert_eq!(named_count(&none, P0, "Uchuulon"), 1);
    let one = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(named_count(&one, P0, "Uchuulon"), 2);
    assert_eq!(pt(&one, uchuulon), (3, 4));
    assert_eq!(exiled_owned_by(&one, P1).len(), 1);
}

/// Once for each creature that blocks it.
#[test]
fn vicious_battlerager_punishes_each_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[VICIOUS_BATTLERAGER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let rager = bf(&s, P0, &VICIOUS_BATTLERAGER);
    let s = to_declare_blockers(&attack(&s, P0, &[rager], P1));
    let s = try_declare_blocks(
        &s,
        P1,
        &[
            (bf(&s, P1, &GRIZZLY_BEARS), rager),
            (bf(&s, P1, &HILL_GIANT), rager),
        ],
    )
    .unwrap();
    assert_eq!(life(&resolve_stack(&s)), (20, 10));
}

/// A creature card at random, with four or more in the graveyard.
#[test]
fn viconia_returns_a_creature_at_random() {
    let run = |graveyard: &[OracleId]| {
        at_upkeep_of(
            Scenario::new()
                .battlefield(P0, &[VICONIA_DROW_APOSTATE])
                .graveyard(P0, graveyard),
            P0,
        )
    };
    let three = run(&[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL, FOREST]);
    assert!(three.stack.is_empty());
    let s = resolve_stack(&run(&[
        GRIZZLY_BEARS,
        HILL_GIANT,
        SERRA_ANGEL,
        ELITE_VANGUARD,
        FOREST,
    ]));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 4);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Only a permanent you controlled counts.
#[test]
fn vrock_spreads_spores_when_you_lost_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[VROCK, SOL_RING])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, doom())
        .build();
    let theirs = destroy(&s, bf(&s, P1, &GRIZZLY_BEARS));
    assert!(at_end_step(&theirs).stack.is_empty());
    let mine = destroy(&s, bf(&s, P0, &SOL_RING));
    assert_eq!(life(&resolve_stack(&at_end_step(&mine))), (20, 17));
}

/// You may pay 1 life for a Treasure.
#[test]
fn zhentarim_bandit_buys_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[ZHENTARIM_BANDIT])
        .step(Step::DeclareAttackers)
        .build();
    let bandit = bf(&s, P0, &ZHENTARIM_BANDIT);
    let s = resolve_top(&attack(&s, P0, &[bandit], P1));
    let no = pay(&s, P0, None);
    assert_eq!((life(&no), treasures(&no, P0)), ((20, 20), 0));
    let yes = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!((life(&yes), treasures(&yes, P0)), ((19, 20), 1));
}

/// One trigger for the block, however many creatures became blocked; the
/// adventure hits what blocked this turn, not what didn't.
#[test]
fn hezrou_shrinks_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[HEZROU_DEMONIC_STENCH, HILL_GIANT, SWAMP])
        .battlefield(P1, &[AIR_ELEMENTAL, WALL_OF_STONE, BEAR_CUB])
        .hand(P0, &[HEZROU_DEMONIC_STENCH])
        .step(Step::DeclareAttackers)
        .build();
    let [hezrou, giant] = [HEZROU_DEMONIC_STENCH, HILL_GIANT].map(|c| bf(&s, P0, &c));
    let [air, wall, cub] = [AIR_ELEMENTAL, WALL_OF_STONE, BEAR_CUB].map(|c| bf(&s, P1, &c));
    let s = to_declare_blockers(&attack(&s, P0, &[hezrou, giant], P1));
    let unblocked = try_declare_blocks(&s, P1, &[]).unwrap();
    assert!(unblocked.stack.is_empty());
    let s = try_declare_blocks(&s, P1, &[(air, hezrou), (wall, giant)]).unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, air), (3, 3));
    assert_eq!(pt(&s, wall), (-1, 7));
    assert_eq!(pt(&s, cub), (2, 2));
    assert_eq!(pt(&s, giant), (3, 3));
    let card = s.find_in_hand(P0, &HEZROU_DEMONIC_STENCH).unwrap();
    let swamp = Payment::tap(&[bf(&s, P0, &SWAMP)]);
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], swamp).unwrap());
    assert_eq!(pt(&s, air), (2, 2));
    assert_eq!(pt(&s, wall), (-2, 6));
    assert_eq!(pt(&s, cub), (2, 2));
}

/// Each player chooses in turn, the choices kept from the other; a creature
/// chosen twice is destroyed once, so one shield counter saves it (the
/// ruling).
#[test]
fn call_to_the_void_destroys_the_chosen_creatures() {
    let s = Scenario::new()
        .hand(P0, &[CALL_TO_THE_VOID])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL, ELITE_VANGUARD, SOL_RING])
        .counters(P1, &SERRA_ANGEL, CounterKind::shield(), 1)
        .mana(P0, ManaType::Black, 5)
        .build();
    let [bears, giant] = [GRIZZLY_BEARS, HILL_GIANT].map(|c| bf(&s, P0, &c));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast_paid(&s, &CALL_TO_THE_VOID, vec![]);
    let s = choose(&s, P0, vec![bears]);
    let s = choose(&s, P0, vec![angel]);
    assert!(s.view_for(P1).under_way.is_none(), "kept from P1");
    let s = choose(&s, P1, vec![angel]);
    let s = choose(&s, P1, vec![giant]);
    assert!(s.pending.is_none());
    assert_eq!(s.permanents_controlled_by(P0).len(), 0);
    assert_eq!(s.permanents_controlled_by(P1).len(), 3);
    assert_eq!(s.object(angel).unwrap().counter(&CounterKind::shield()), 0);
}

/// X is the greatest mana value of a commander you own, on the battlefield
/// (even an opponent controlling it, the ruling) or in the command zone;
/// without one it's 0.
#[test]
fn cloudkill_kills_by_your_commander() {
    let base = |card: CardDefinition| {
        Scenario::new()
            .card_in_hand(P0, card)
            .hand(P0, &[HARMLESS_OFFERING, SERRA_ANGEL])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[AIR_ELEMENTAL])
            .mana(P0, ManaType::Black, 6)
            .mana(P0, ManaType::Red, 3)
            .build()
    };
    let kill = |s: &GameState| resolve_top(&cast_named(s, P0, "Cloudkill", vec![]));
    let s = kill(&base(cards::card(&CLOUDKILL).unwrap()));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));

    // The bears are P0's only one: the opponent's Air Elemental isn't.
    let s = base(with_commanders(&CLOUDKILL));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let air = bf(&s, P1, &AIR_ELEMENTAL);
    let one = kill(&s);
    assert_eq!(pt(&one, air), (2, 2));
    assert!(one.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let given = kill(&give_away(&s, P0, bears));
    assert_eq!(pt(&given, air), (2, 2));

    // Serra Angel in the command zone: X is 5.
    let mut s = s;
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    s.player_mut(P0).hand.retain(|id| *id != angel);
    s.command.push(angel);
    s.object_mut(angel).unwrap().zone = Zone::Command;
    assert!(kill(&s).object(air).is_none());
}

/// Rule 121.6c: when the draw is replaced, by draws too, nothing drawn is
/// "it": not revealed, even when one of two draws is itself replaced and a
/// single card is drawn.
#[test]
fn pact_weapon_ignores_a_replaced_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, THOUGHT_REFLECTION])
        .attached(P0, &PACT_WEAPON, P0, &GRIZZLY_BEARS)
        .graveyard(P0, &[STINKWEED_IMP])
        .library(
            P0,
            &[SERRA_ANGEL, FOREST, FOREST, FOREST, FOREST, HILL_GIANT],
        )
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let mut s = resolve_top(&attack(&s, P0, &[bears], P1));
    // Dredge the Imp for the first draw, draw a card for the second.
    let mut dredged = false;
    while s.pending.is_some() {
        s = option(&s, P0, usize::from(!dredged));
        dredged = true;
    }
    assert!(s.find_in_hand(P0, &STINKWEED_IMP).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!((pt(&s, bears), s.player(P0).life), ((2, 2), 20));
}

/// Rule 509.4: a creature put onto the battlefield blocking never "blocked".
#[test]
fn demonic_stench_spares_a_creature_that_entered_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, SWAMP])
        .battlefield(P1, &[FOREST, FOREST, FOREST])
        .hand(P0, &[HEZROU_DEMONIC_STENCH])
        .hand(P1, &[FLASH_FOLIAGE])
        .unknown_library(P1, 3)
        .step(Step::DeclareAttackers)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    let s = try_declare_blocks(&s, P1, &[]).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let forests = Payment::tap(&s.find_all_on_battlefield(P1, &FOREST));
    let s = resolve_top(&cast(
        &s,
        P1,
        &FLASH_FOLIAGE,
        vec![Target::Object(giant)],
        forests,
    ));
    let saproling = *s.battlefield.last().unwrap();
    assert_eq!(pt(&s, saproling), (1, 1));
    let card = s.find_in_hand(P0, &HEZROU_DEMONIC_STENCH).unwrap();
    let swamp = Payment::tap(&[bf(&s, P0, &SWAMP)]);
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], swamp).unwrap());
    assert_eq!(pt(&s, saproling), (1, 1));
}
