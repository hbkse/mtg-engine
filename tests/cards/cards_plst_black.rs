//! The List (PLST): black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// How many permanents called `name` the player controls.
fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// A payment from the pool that also sacrifices these permanents.
fn sacrificing_all(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    }
}

fn token(id: &OracleId) -> CardDefinition {
    cards::token(id).unwrap()
}

// ----- Fain, the Broker --------------------------------------------------------------------

fn fain_scenario() -> GameState {
    Scenario::new()
        .battlefield(P0, &[FAIN_THE_BROKER, HILL_GIANT, SOL_RING])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &HILL_GIANT, CounterKind::Named("charge".into()), 1)
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Black, 4)
        .build()
}

#[test]
fn fain_trades_a_creature_for_counters() {
    let s = fain_scenario();
    let fain = bf(&s, P0, &FAIN_THE_BROKER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, fain, "Sacrifice a creature");
    let with = |sacrificed| activate(&s, P0, fain, i, vec![obj(bears)], sacrificing(sacrificed));
    assert!(with(bears).is_err());
    assert!(with(bf(&s, P0, &SOL_RING)).is_err());
    let s = resolve_top(&with(bf(&s, P0, &HILL_GIANT)).unwrap());
    assert_eq!(pt(&s, bears), (5, 5));
    assert!(s.object(fain).unwrap().tapped);
    // {3}{B} untaps him.
    let s = resolve_top(&use_ability(&s, P0, &FAIN_THE_BROKER, "Untap Fain", vec![]).unwrap());
    assert!(!s.object(fain).unwrap().tapped);
}

/// A counter of any kind, from a creature you control.
#[test]
fn fain_trades_a_counter_for_a_treasure() {
    let s = fain_scenario();
    let fain = bf(&s, P0, &FAIN_THE_BROKER);
    let i = ability_index(&s, fain, "Remove a counter");
    let with = |id: ObjectId, kind: CounterKind| {
        let payment = Payment {
            additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(id, kind, 1)])],
            ..Payment::from_pool()
        };
        activate(&s, P0, fain, i, vec![], payment)
    };
    assert!(with(bf(&s, P1, &GRIZZLY_BEARS), CounterKind::PlusOnePlusOne).is_err());
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&with(giant, CounterKind::Named("charge".into())).unwrap());
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
    assert_eq!(s.object(giant).unwrap().counters.values().sum::<u32>(), 0);
}

#[test]
fn fain_trades_an_artifact_for_an_inkling() {
    let s = fain_scenario();
    let fain = bf(&s, P0, &FAIN_THE_BROKER);
    let i = ability_index(&s, fain, "Sacrifice an artifact");
    let ring = bf(&s, P0, &SOL_RING);
    let s = resolve_top(&activate(&s, P0, fain, i, vec![], sacrificing(ring)).unwrap());
    let inkling = s
        .permanents()
        .find(|o| o.card.name == "Inkling Token")
        .unwrap()
        .id;
    assert_eq!(pt(&s, inkling), (2, 1));
    assert!(s.has_keyword(inkling, Keyword::Flying));
}

// ----- Grim Hireling -----------------------------------------------------------------------

#[test]
fn grim_hireling_is_paid_once_for_the_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIM_HIRELING, HILL_GIANT])
        .build();
    let attackers = [bf(&s, P0, &GRIM_HIRELING), bf(&s, P0, &HILL_GIANT)];
    let s = attack(&s, P0, &attackers, P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 1);
    assert_eq!(count_named(&resolve_top(&s), P0, "Treasure Token"), 2);
}

#[test]
fn grim_hireling_shrinks_by_treasures_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIM_HIRELING, SOL_RING])
        .permanent(P0, token(&cards::token_ids::TREASURE))
        .permanent(P0, token(&cards::token_ids::TREASURE))
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let hireling = bf(&s, P0, &GRIM_HIRELING);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, hireling, "Sacrifice X Treasures");
    let treasures: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Treasure Token")
        .map(|o| o.id)
        .collect();
    let with = |s: &GameState, ids: &[ObjectId]| {
        let x = ids.len() as u32;
        activate_x(
            s,
            P0,
            hireling,
            i,
            vec![obj(giant)],
            sacrificing_all(ids),
            x,
        )
    };
    assert!(with(&s, &[bf(&s, P0, &SOL_RING)]).is_err());
    let none = resolve_top(&with(&s, &[]).unwrap());
    assert_eq!(pt(&none, giant), (3, 3));
    let two = resolve_top(&with(&s, &treasures).unwrap());
    assert_eq!(pt(&two, giant), (1, 1));
    // Only as a sorcery.
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let s = Scenario::new().mana(P0, ManaType::Black, 1).add_to(&s);
    assert!(with(&s, &treasures).is_err());
}

/// An enchantment that gains its controller 1 life whenever a permanent of
/// this type enters.
fn watcher_for(subtype: &str) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype(subtype)),
            vec![],
            Effect::gain_life(1),
        ),
    )
}

#[test]
fn infernal_vessel_comes_back_a_demon_once() {
    // Rule 611.2e: "it's a Demon" applies as it enters; as a Demon it stays
    // dead the next time.
    let s = Scenario::new()
        .permanent(P0, watcher_for("Demon"))
        .battlefield(P0, &[INFERNAL_VESSEL])
        .hand(P0, &[MURDER, MURDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let kill = |s: &GameState| {
        let vessel = obj(bf(s, P0, &INFERNAL_VESSEL));
        resolve_stack(&cast(s, P0, &MURDER, vec![vessel], Payment::from_pool()))
    };
    let s = kill(&s);
    let vessel = bf(&s, P0, &INFERNAL_VESSEL);
    assert_eq!(pt(&s, vessel), (4, 3));
    assert_eq!(s.player(P0).life, 21);
    let s = kill(&s);
    assert!(s.find_in_graveyard(P0, &INFERNAL_VESSEL).is_some());
}

fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.controller == player && o.card.name == name
        })
        .collect()
}

fn armix_attacks() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[ARMIX_FILIGREE_THRASHER, SOL_RING])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT, ORNITHOPTER])
        .hand(P0, &[ORNITHOPTER, FOREST])
        .graveyard(P0, &[SOL_RING, SHOCK])
        .graveyard(P1, &[SOL_RING])
        .build();
    let armix = bf(&s, P0, &ARMIX_FILIGREE_THRASHER);
    let s = attack(&to_declare_attackers(&s), P0, &[armix], P1);
    assert!(s.pending.is_none(), "no target as it triggers");
    resolve_top(&s)
}

/// Two artifacts you control and two artifact cards in your graveyard, the
/// discarded one among them: -4/-4.
#[test]
fn armix_counts_the_discarded_artifact() {
    let s = armix_attacks();
    let thopter = s.find_in_hand(P0, &ORNITHOPTER).unwrap();
    let s = choose(&s, P0, vec![thopter]);
    let own = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bf(&s, P0, &ARMIX_FILIGREE_THRASHER))],
    };
    assert!(apply(&s, own, &ApplyFlags::NONE).is_err());
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    // A nonartifact card discarded: -3/-3.
    let s = armix_attacks();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert_eq!(pt(&s, angel), (1, 1));
}

#[test]
fn armix_may_discard_nothing() {
    let s = choose(&armix_attacks(), P0, vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// The reflexive trigger still has its target and its X when Armix has died
/// in between: one artifact fewer in play, one more in the graveyard.
#[test]
fn armix_can_die_before_the_second_ability_resolves() {
    let s = Scenario::new().hand(P1, &[MURDER]).add_to(&armix_attacks());
    let s = plenty(Scenario::new(), P1).add_to(&s);
    let thopter = s.find_in_hand(P0, &ORNITHOPTER).unwrap();
    let s = choose(&s, P0, vec![thopter]);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = choose_targets(&s, P0, vec![obj(angel)]);
    let s = act(&s, GameAction::pass(P0));
    let armix = bf(&s, P0, &ARMIX_FILIGREE_THRASHER);
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![obj(armix)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

#[test]
fn briarblade_adept_shrinks_an_opposing_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BRIARBLADE_ADEPT])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let adept = bf(&s, P0, &BRIARBLADE_ADEPT);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&to_declare_attackers(&s), P0, &[adept], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    assert_eq!(pt(&s, giant), (2, 2));
}

#[test]
fn exquisite_huntmaster_leaves_an_elf() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[EXQUISITE_HUNTMASTER])
            .hand(P0, &[MURDER]),
        P0,
    )
    .build();
    let huntmaster = bf(&s, P0, &EXQUISITE_HUNTMASTER);
    let s = resolve_top(&play(&s, P0, &MURDER, vec![obj(huntmaster)]));
    let elves = named(&s, P0, "Elf Warrior Token");
    assert_eq!(elves.len(), 1);
    assert_eq!(pt(&s, elves[0]), (1, 1));
}

/// Without a commander it gives nothing, not even to itself.
#[test]
fn falthis_gives_nothing_without_a_commander() {
    let s = Scenario::new()
        .battlefield(P0, &[FALTHIS_SHADOWCAT_FAMILIAR, GRIZZLY_BEARS])
        .build();
    for card in [FALTHIS_SHADOWCAT_FAMILIAR, GRIZZLY_BEARS] {
        let id = bf(&s, P0, &card);
        assert!(!s.has_keyword(id, Keyword::Menace));
        assert!(!s.has_keyword(id, Keyword::Deathtouch));
    }
}

/// Casts Profane Transfusion at both players with P0 at 5 life.
fn transfuse(scenario: Scenario) -> GameState {
    let s = plenty(scenario.life(P0, 5).hand(P0, &[PROFANE_TRANSFUSION]), P0).build();
    let same = vec![Target::Player(P0), Target::Player(P0)];
    let paid = Payment::from_pool;
    assert!(try_cast(&s, P0, &PROFANE_TRANSFUSION, same, paid()).is_err());
    let both = vec![Target::Player(P0), Target::Player(P1)];
    cast(&s, P0, &PROFANE_TRANSFUSION, both, paid())
}

fn horror(s: &GameState) -> Option<ObjectId> {
    named(s, P0, "Horror Token").first().copied()
}

#[test]
fn profane_transfusion_exchanges_life_and_makes_a_horror() {
    let s = resolve_top(&transfuse(Scenario::new()));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 5));
    let horror = horror(&s).unwrap();
    assert_eq!(pt(&s, horror), (15, 15));
    let c = s.characteristics(horror).unwrap();
    assert!(c.types.contains(&CardType::Artifact) && c.colors.is_empty());
    assert!(!c.has_subtype("Phyrexian"));
}

/// X is read after the exchange: P0's gain of 15 is doubled, 35 to 5.
#[test]
fn profane_transfusion_reads_the_difference_after_the_exchange() {
    let s = Scenario::new().battlefield(P0, &[BOON_REFLECTION]);
    let s = resolve_top(&transfuse(s));
    assert_eq!((s.player(P0).life, s.player(P1).life), (35, 5));
    assert_eq!(pt(&s, horror(&s).unwrap()), (30, 30));
}

/// A player who can't gain life can't exchange for a higher total; the
/// Horror still comes.
#[test]
fn profane_transfusion_without_an_exchange_still_makes_the_horror() {
    let s = Scenario::new().battlefield(P1, &[RAMPAGING_FEROCIDON]);
    let s = resolve_top(&transfuse(s));
    assert_eq!((s.player(P0).life, s.player(P1).life), (5, 20));
    assert_eq!(pt(&s, horror(&s).unwrap()), (15, 15));
}

/// Rule 608.2b: with one player an illegal target, nothing can be read of
/// their life total: no exchange, no X, no token.
#[test]
fn profane_transfusion_with_one_illegal_target_does_nothing() {
    let s = transfuse(plenty(Scenario::new().hand(P1, &[GILDED_LIGHT]), P1));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(&s, P1, &GILDED_LIGHT, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!((s.player(P0).life, s.player(P1).life), (5, 20));
    assert!(horror(&s).is_none());
}

fn szat_position() -> GameState {
    Scenario::new()
        .battlefield(
            P0,
            &[
                TEVESH_SZAT_DOOM_OF_FOOLS,
                GRIZZLY_BEARS,
                JACE_BELEREN,
                FOREST,
            ],
        )
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .counters(P0, &TEVESH_SZAT_DOOM_OF_FOOLS, CounterKind::Loyalty, 6)
        .build()
}

fn loyalty(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

#[test]
fn tevesh_szat_makes_two_thrulls() {
    let s = szat_position();
    let s = use_ability(&s, P0, &TEVESH_SZAT_DOOM_OF_FOOLS, "+2", vec![]).unwrap();
    let s = resolve_top(&s);
    let thrulls = named(&s, P0, "Thrull Token");
    assert_eq!(thrulls.len(), 2);
    assert_eq!(pt(&s, thrulls[0]), (0, 1));
    assert_eq!(loyalty(&s, bf(&s, P0, &TEVESH_SZAT_DOOM_OF_FOOLS)), 12);
}

/// Two cards for another creature or planeswalker of yours, no third one
/// (it was no commander), and none if you'd rather not.
#[test]
fn tevesh_szat_may_sacrifice_for_two_cards() {
    let s = szat_position();
    let s = use_ability(&s, P0, &TEVESH_SZAT_DOOM_OF_FOOLS, "+1", vec![]).unwrap();
    let s = resolve_top(&s);
    for wrong in [
        bf(&s, P0, &TEVESH_SZAT_DOOM_OF_FOOLS),
        bf(&s, P0, &FOREST),
        bf(&s, P1, &HILL_GIANT),
    ] {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: vec![wrong],
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    for card in [GRIZZLY_BEARS, JACE_BELEREN] {
        let paid = choose(&s, P0, vec![bf(&s, P0, &card)]);
        assert!(paid.find_in_graveyard(P0, &card).is_some());
        assert_eq!(paid.player(P0).hand.len(), 2);
    }
    let declined = choose(&s, P0, vec![]);
    assert!(declined.player(P0).hand.is_empty());
    assert!(declined.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Were everything a commander: the permanents and the cards in the command
/// zone, an opponent's too, are all yours.
#[test]
fn tevesh_szat_takes_all_commanders() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&TEVESH_SZAT_DOOM_OF_FOOLS))
        .battlefield(P1, &[HILL_GIANT])
        .card_in_command_zone(P1, registry::card(&GRIZZLY_BEARS).unwrap())
        .counters(P0, &TEVESH_SZAT_DOOM_OF_FOOLS, CounterKind::Loyalty, 6)
        .build();
    let s = use_ability(&s, P0, &TEVESH_SZAT_DOOM_OF_FOOLS, "−10", vec![]).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Nothing is a commander, so nothing changes hands.
#[test]
fn tevesh_szats_last_ability_finds_no_commander() {
    let s = szat_position();
    let before = s.battlefield.len();
    let s = use_ability(&s, P0, &TEVESH_SZAT_DOOM_OF_FOOLS, "−10", vec![]).unwrap();
    let s = resolve_top(&s);
    // Loyalty 4 and 6 more: spent, so Szat himself is gone.
    assert!(
        s.find_in_graveyard(P0, &TEVESH_SZAT_DOOM_OF_FOOLS)
            .is_some()
    );
    assert_eq!(s.battlefield.len(), before - 1);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

// ----- Rev, Tithe Extractor ------------------------------------------------------

/// "Whenever you attack, target creature gains deathtouch until end of turn."
#[test]
fn rev_tithe_extractor_makes_a_creature_deadly() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[REV_TITHE_EXTRACTOR, GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
}

/// "Whenever one or more creatures you control deal combat damage to a
/// player, create a Treasure token, then look at the top card of that
/// player's library and exile it face down. You may cast that card for as
/// long as it remains exiled.": once for all of them; a land can't be played
/// (its ruling); the permission outlasts Rev (its ruling).
#[test]
fn rev_tithe_extractor_takes_the_top_card() {
    let hit = |top: OracleId| {
        let s = plenty(
            Scenario::new()
                .step(Step::DeclareAttackers)
                .battlefield(P0, &[REV_TITHE_EXTRACTOR, GRIZZLY_BEARS, MOUNTAIN, SWAMP])
                .battlefield(P0, &[SWAMP, SWAMP])
                .hand(P0, &[MURDER])
                .library(P1, &[top, ISLAND]),
            P0,
        )
        .build();
        let rev = bf(&s, P0, &REV_TITHE_EXTRACTOR);
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = attack(&s, P0, &[rev, bears], P1);
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
        let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
        assert_eq!(s.stack.len(), 1, "once for both");
        let s = resolve_top(&s);
        assert_eq!(tokens_named(&s, P0, "Treasure Token").len(), 1);
        (s, rev)
    };
    let (s, rev) = hit(SHOCK);
    let taken = exiled_owned_by(&s, P1);
    assert_eq!(taken.len(), 1);
    let seen = |p| {
        let view = s.view_for(p);
        view.object(taken[0])
            .is_some_and(|o| o.card.name == "Shock")
    };
    assert!(seen(P0) && !seen(P1), "face down, and you may look at it");
    // Rev gone, the card can still be cast.
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(rev)],
        Payment::tap(
            &s.permanents()
                .filter(|o| o.card.name == "Swamp")
                .map(|o| o.id)
                .collect::<Vec<_>>(),
        ),
    ));
    assert!(s.find_on_battlefield(P0, &REV_TITHE_EXTRACTOR).is_none());
    let life = s.player(P1).life;
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = cast_from(
        &s,
        P0,
        taken[0],
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    )
    .unwrap();
    assert_eq!(resolve_top(&s).player(P1).life, life - 2);

    let (s, _) = hit(FOREST);
    let forest = exiled_owned_by(&s, P1)[0];
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let play = GameAction::play_land(P0, forest).build();
    assert!(apply(&s, play, &ApplyFlags::NONE).is_err());
}

/// Three life or a card; for the monarch, six or two cards, and a player
/// with one card can't discard two.
#[test]
fn court_of_ambition_takes_life_or_cards() {
    let court = |monarch: PlayerId, hand: &[OracleId]| {
        let scenario = Scenario::new()
            .battlefield(P0, &[COURT_OF_AMBITION])
            .hand(P1, hand)
            .monarch(monarch);
        resolve_top(&at_upkeep_of(scenario, P0))
    };
    let after = |s: &GameState, n: usize| {
        let cards = s.player(P1).hand.iter().copied().take(n).collect();
        let s = choose(s, P1, cards);
        (s.player(P1).life, s.player(P1).graveyard.len())
    };
    let s = court(P1, &[SHOCK, FOREST]);
    // The monarch draws at their end step.
    assert_eq!((after(&s, 1), after(&s, 0)), ((20, 1), (17, 0)));
    let s = court(P0, &[SHOCK, FOREST]);
    assert_eq!((after(&s, 2), after(&s, 0)), ((20, 2), (14, 0)));
    let s = court(P0, &[SHOCK]);
    assert_eq!((s.pending.is_none(), s.player(P1).life), (true, 14));
}

/// X dice: two -1/-1 counters for each even result, a Storm Crow for each odd
/// one.
#[test]
fn attempted_murder_rolls_x_dice() {
    let s = Scenario::new()
        .hand(P0, &[ATTEMPTED_MURDER])
        .mana(P0, ManaType::Black, 5)
        .battlefield(P1, &[CRAW_WURM])
        .build();
    let wurm = bf(&s, P1, &CRAW_WURM);
    let target = vec![Target::Object(wurm)];
    let s = cast_x(&s, P0, &ATTEMPTED_MURDER, target, 3, Payment::from_pool());
    let s = resolve_top(&next_rolls(&s, 6, &[4, 1, 5]));
    assert_eq!(pt(&s, wurm), (4, 2));
    let crows: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Storm Crow")
        .map(|o| o.id)
        .collect();
    assert_eq!(crows.len(), 2);
    assert_eq!(pt(&s, crows[0]), (1, 2));
    assert!(s.has_keyword(crows[0], Keyword::Flying));
}
