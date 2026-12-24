//! Behaviour tests for the green Commander 2018 (C18) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    let counters = &s.object(id).unwrap().counters;
    counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name.trim_end_matches(" Token") == name)
        .count()
}

fn on(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

#[test]
fn crash_of_rhino_beetles_grows_with_ten_lands() {
    let with = |lands: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[CRASH_OF_RHINO_BEETLES])
            .battlefield(P0, &vec![FOREST; lands])
            .battlefield(P1, &[FOREST, FOREST])
            .build();
        pt(&s, bf(&s, P0, &CRASH_OF_RHINO_BEETLES))
    };
    assert_eq!(with(9), (5, 5));
    assert_eq!(with(10), (15, 15));
}

/// Rule 903.3: with nobody's commander in the game, the lieutenant ability
/// never triggers.
#[test]
fn loyal_guardian_without_a_commander_does_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[LOYAL_GUARDIAN, GRIZZLY_BEARS])
        .build();
    let s = to_declare_attackers(&s);
    assert_eq!(plus_counters(&s, bf(&s, P0, &LOYAL_GUARDIAN)), 0);
    assert_eq!(plus_counters(&s, bf(&s, P0, &GRIZZLY_BEARS)), 0);
}

#[test]
fn nyleas_colossus_doubles_on_itself_and_other_enchantments() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[AIR_ELEMENTAL])
            .hand(P0, &[NYLEAS_COLOSSUS, HOLY_STRENGTH]),
        P0,
    )
    .build();
    let (bears, elemental) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &AIR_ELEMENTAL));
    let s = play(&s, P0, &NYLEAS_COLOSSUS, vec![]);
    // Any creature may be the target.
    let s = resolve_top(&choose_targets(&s, P0, on(elemental)));
    assert_eq!(pt(&s, elemental), (8, 8));
    let s = play(&s, P0, &HOLY_STRENGTH, on(bears));
    let s = resolve_top(&choose_targets(&s, P0, on(bears)));
    // Holy Strength made it 3/4 before the doubling.
    assert_eq!(pt(&s, bears), (6, 8));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(pt(&s, bears), (3, 4), "until end of turn");
}

#[test]
fn ravenous_slime_exiles_opponents_creatures_and_grows_by_their_power() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[RAVENOUS_SLIME, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .attached(P1, &HOLY_STRENGTH, P1, &HILL_GIANT)
            .hand(P0, &[DOOM_BLADE, DOOM_BLADE]),
        P0,
    )
    .build();
    let slime = bf(&s, P0, &RAVENOUS_SLIME);
    let s = play(&s, P0, &DOOM_BLADE, on(bf(&s, P1, &HILL_GIANT)));
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    assert_eq!(s.find_in_graveyard(P1, &HILL_GIANT), None);
    // Its power as it last existed on the battlefield: 3 and Holy Strength.
    assert_eq!(plus_counters(&s, slime), 4);
    // A creature of yours dies as usual.
    let s = play(&s, P0, &DOOM_BLADE, on(bf(&s, P0, &GRIZZLY_BEARS)));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(plus_counters(&s, slime), 4);
}

#[test]
fn ravenous_slime_grows_for_a_token() {
    let token = CardDefinition::creature_token("Beast", &[Color::Green], &["Beast"], 3, 3);
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[RAVENOUS_SLIME])
            .permanent(P1, token)
            .hand(P0, &[LIGHTNING_BOLT]),
        P0,
    )
    .build();
    let slime = bf(&s, P0, &RAVENOUS_SLIME);
    let beast = s.permanents_controlled_by(P1)[0];
    let s = play(&s, P0, &LIGHTNING_BOLT, on(beast));
    assert_eq!(plus_counters(&s, slime), 3);
    assert!(exiled_owned_by(&s, P1).is_empty(), "the token is gone");
}

#[test]
fn ravenous_slime_cant_be_blocked_by_small_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[RAVENOUS_SLIME])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let slime = bf(&s, P0, &RAVENOUS_SLIME);
    let s = attack(&to_declare_attackers(&s), P0, &[slime], P1);
    let s = to_declare_blockers(&s);
    let block = |card: &OracleId| try_declare_blocks(&s, P1, &[(bf(&s, P1, card), slime)]);
    assert!(block(&GRIZZLY_BEARS).is_err());
    assert!(block(&HILL_GIANT).is_ok());
}

/// Several lands put into the graveyard at once trigger it once, an
/// opponent's not at all.
#[test]
fn turntimber_sower_makes_one_plant_for_lands_together() {
    let s = Scenario::new()
        .battlefield(P0, &[TURNTIMBER_SOWER, ESTRID_THE_MASKED])
        .counters(P0, &ESTRID_THE_MASKED, CounterKind::Loyalty, 6)
        .library(
            P0,
            &[
                FOREST,
                FOREST,
                FOREST,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                FOREST,
                FOREST,
            ],
        )
        .unknown_library(P0, 3)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &ESTRID_THE_MASKED, "−7", vec![]).unwrap());
    let s = resolve_stack(&s);
    assert_eq!(count_named(&s, P0, "Plant"), 1);
}

#[test]
fn turntimber_sower_returns_a_land_for_three_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[TURNTIMBER_SOWER, GRIZZLY_BEARS, HILL_GIANT])
        .graveyard(P0, &[FOREST, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .build();
    let sower = bf(&s, P0, &TURNTIMBER_SOWER);
    let i = ability_index(&s, sower, "Return target land card");
    let all = [sower, bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT)];
    let pay = |n: usize| Payment {
        additional: all[..n]
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    };
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(activate(&s, P0, sower, i, on(bolt), pay(3)).is_err());
    assert!(activate(&s, P0, sower, i, on(forest), pay(2)).is_err());
    let s = resolve_top(&activate(&s, P0, sower, i, on(forest), pay(3)).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &TURNTIMBER_SOWER).is_some());
}

/// A flier an umbra saved isn't "destroyed this way", nor is the Aura.
#[test]
fn whiptongue_hydra_counts_only_what_it_destroyed() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[AIR_ELEMENTAL, GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL, BIRDS_OF_PARADISE])
            .attached(P1, &HYENA_UMBRA, P1, &SERRA_ANGEL)
            .hand(P0, &[WHIPTONGUE_HYDRA]),
        P0,
    )
    .build();
    let s = resolve_stack(&play(&s, P0, &WHIPTONGUE_HYDRA, vec![]));
    assert_eq!(s.find_on_battlefield(P0, &AIR_ELEMENTAL), None);
    assert_eq!(s.find_on_battlefield(P1, &BIRDS_OF_PARADISE), None);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.find_on_battlefield(P1, &HYENA_UMBRA), None);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let hydra = bf(&s, P0, &WHIPTONGUE_HYDRA);
    assert_eq!(plus_counters(&s, hydra), 2);
}

/// Genesis Storm: a copy for each time you've cast your commander from the
/// command zone; each finds a nonland permanent card, which may stay behind
/// and go to the bottom with the rest; a library without one is revealed.
#[test]
fn genesis_storm_finds_a_permanent_for_each_copy() {
    let s = plenty(
        Scenario::new()
            .card_in_command_zone(P0, four_mana_commander("test-legend"))
            .card_in_hand(P0, with_commanders(&GENESIS_STORM))
            .library(
                P0,
                &[
                    FOREST,
                    LIGHTNING_BOLT,
                    GRIZZLY_BEARS,
                    ISLAND,
                    HOLY_STRENGTH,
                    AIR_ELEMENTAL,
                ],
            ),
        P0,
    )
    .build();
    let storm = s.find_in_hand(P0, &GENESIS_STORM).unwrap();
    let s = cast_from(&s, P0, s.command[0], vec![], Payment::from_pool()).unwrap();
    let s = cast_from(&resolve_top(&s), P0, storm, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "its trigger, above it");
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 2, "one copy");
    let s = resolve_top(&s);
    let bears = library_card(&s, &GRIZZLY_BEARS);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // The Forest and the Bolt went to the bottom: Island, then the Aura.
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.stack.is_empty());
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 5);
    let last: Vec<ObjectId> = vec![library_card(&s, &ISLAND), library_card(&s, &HOLY_STRENGTH)];
    let at = |id: &ObjectId| library.iter().position(|c| c == id).unwrap();
    let elemental = at(&library_card(&s, &AIR_ELEMENTAL));
    let ends = [at(&last[0]), at(&last[1])];
    assert!(
        ends.iter().all(|i| *i < elemental) || ends.iter().all(|i| *i > elemental),
        "both beyond the untouched card"
    );
}

/// Without a commander there's no copy, and with no nonland permanent card
/// the whole library is put back.
#[test]
fn genesis_storm_without_a_permanent_card() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[GENESIS_STORM])
            .library(P0, &[FOREST, LIGHTNING_BOLT, ISLAND]),
        P0,
    )
    .build();
    let s = cast(&s, P0, &GENESIS_STORM, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(s.permanents().count(), 0);
}

fn library_card(s: &GameState, card: &OracleId) -> ObjectId {
    let library = &s.player(P0).library;
    let mut cards = library.iter().copied();
    cards
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
        .unwrap()
}

/// A {4} artifact with flash castable from the command zone.
fn four_mana_commander(name: &str) -> CardDefinition {
    CardDefinition::artifact(OracleId::new(name.to_string()), name, "{4}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::may_cast_this_from(FilterZone::Command))
}

/// What `player` pays from the pool to cast `card`, and the state once it
/// has resolved.
fn paid(s: &GameState, player: PlayerId, card: ObjectId) -> (u32, GameState) {
    let pool = |s: &GameState| s.player(player).mana_pool.total();
    let after = cast_from(s, player, card, vec![], Payment::from_pool()).unwrap();
    (pool(s) - pool(&after), resolve_top(&after))
}

/// Myth Unbound: {1} less for each time that commander (not another) was
/// cast from the command zone before, from whatever zone it's cast now.
#[test]
fn myth_unbound_reduces_by_the_times_it_was_cast() {
    let legend = || four_mana_commander("test-legend");
    let s = plenty(
        Scenario::new()
            .permanent(P0, with_commanders(&MYTH_UNBOUND))
            .card_in_command_zone(P0, legend())
            .card_in_command_zone(P0, legend())
            .card_in_command_zone(P0, four_mana_commander("test-partner"))
            .card_in_hand(P0, legend()),
        P0,
    )
    .build();
    let (first, second, partner) = (s.command[0], s.command[1], s.command[2]);
    let in_hand = s.player(P0).hand[0];
    let (cost, _) = paid(&s, P0, in_hand);
    assert_eq!(cost, 4, "never cast from the command zone");
    let (cost, s) = paid(&s, P0, first);
    assert_eq!(cost, 4);
    let (cost, s) = paid(&s, P0, second);
    assert_eq!(cost, 3);
    let (cost, s) = paid(&s, P0, partner);
    assert_eq!(cost, 4, "each counts its own casts");
    let (cost, _) = paid(&s, P0, in_hand);
    assert_eq!(cost, 2, "from the hand too");
}

/// Myth Unbound reduces your commander's cost for another player who casts
/// it, and not the cost of their own.
#[test]
fn myth_unbound_applies_to_whoever_casts_your_commander() {
    let s = plenty(
        plenty(
            Scenario::new()
                .active_player(P1)
                .permanent(P0, with_commanders(&MYTH_UNBOUND))
                .card_in_command_zone(P0, four_mana_commander("test-legend"))
                .card_in_command_zone(P1, four_mana_commander("test-rival"))
                .card_in_hand(P1, four_mana_commander("test-rival"))
                .hand(P1, &[HOSTAGE_TAKER]),
            P0,
        ),
        P1,
    )
    .build();
    let (legend, rival) = (s.command[0], s.command[1]);
    let another = s.find_in_hand_named(P1, "test-rival").unwrap();
    let (cost, s) = paid(&s, P1, rival);
    assert_eq!(cost, 4);
    let (cost, s) = paid(&s, P1, another);
    assert_eq!(cost, 4, "not your commander");
    let (cost, s) = paid(&act(&s, GameAction::pass(P1)), P0, legend);
    assert_eq!(cost, 4);
    let s = play(&s, P1, &HOSTAGE_TAKER, vec![]);
    let legend = s.find_on_battlefield_named(P0, "test-legend").unwrap();
    let s = resolve_top(&choose_targets(&s, P1, on(legend)));
    let (cost, s) = paid(&s, P1, s.exile[0]);
    assert_eq!(cost, 3);
    assert!(s.find_on_battlefield_named(P1, "test-legend").is_some());
}

/// Myth Unbound draws as your commander is put into the command zone, from
/// the battlefield or a graveyard; not for an opponent's.
#[test]
fn myth_unbound_draws_when_your_commander_goes_to_the_command_zone() {
    let retreat = || {
        CardDefinition::instant(OracleId::new("test-retreat"), "Test Retreat", "{0}").spell(
            vec![TargetSpec::object(ObjectFilter::in_zone(FilterZone::Any))],
            Effect::PutIntoCommandZone(Objects::Target(0)),
        )
    };
    let s = Scenario::new()
        .permanent(P0, with_commanders(&MYTH_UNBOUND))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[HILL_GIANT])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .card_in_hand(P0, retreat())
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let after = |target: ObjectId| {
        let spell = s.player(P0).hand[0];
        resolve_top(&cast_from(&s, P0, spell, on(target), Payment::default()).unwrap())
    };
    let theirs = after(bf(&s, P1, &AIR_ELEMENTAL));
    assert!(theirs.find_on_battlefield(P1, &AIR_ELEMENTAL).is_none());
    assert!(theirs.stack.is_empty(), "not yours");
    for yours in [bf(&s, P0, &GRIZZLY_BEARS), s.player(P0).graveyard[0]] {
        let s = after(yours);
        assert_eq!(s.stack.len(), 1);
        assert_eq!(resolve_top(&s).player(P0).hand.len(), 1);
    }
}

/// Loyal Guardian with your commander on the battlefield.
#[test]
fn loyal_guardian_with_your_commander_grows_your_creatures() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&LOYAL_GUARDIAN))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let s = resolve_top(&advance_until(&s, |s| s.stack.len() == 1));
    assert_eq!(plus_counters(&s, bf(&s, P0, &LOYAL_GUARDIAN)), 1);
    assert_eq!(plus_counters(&s, bf(&s, P0, &GRIZZLY_BEARS)), 1);
    assert_eq!(plus_counters(&s, bf(&s, P1, &AIR_ELEMENTAL)), 0);
}
