//! Behaviour tests for the multicolor Tarkir: Dragonstorm Commander (TDC)
//! cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// The permanents `player` controls with this name ("Goblin Token").
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Whether the player may choose this card now.
fn may_choose(s: &GameState, card: ObjectId) -> bool {
    let objects = vec![card];
    let pick = GameAction::ChooseObjects {
        player: P0,
        objects,
    };
    apply(s, pick, &ApplyFlags::NONE).is_ok()
}

// ----- Betor, Ancestor's Voice ------------------------------------------------

/// "You gain 4 life and lose 3 life."
fn swing() -> CardDefinition {
    CardDefinition::instant(swing_id(), "Test Swing", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(4),
            },
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(3),
            },
        ]),
    )
}

fn swing_id() -> OracleId {
    OracleId::new("test-tdc-multicolor-swing")
}

/// Betor: counters for the life gained, not the net change; a creature card
/// of mana value up to the life lost.
#[test]
fn betor_turns_life_gained_and_lost_into_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BETOR_ANCESTORS_VOICE, GRIZZLY_BEARS])
        .graveyard(P0, &[MEMNITE, GRIZZLY_BEARS, HILL_GIANT, SHOCK])
        .card_in_hand(P0, swing())
        .build();
    let betor = bf(&s, P0, &BETOR_ANCESTORS_VOICE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let card = |c: &OracleId| obj(s.find_in_graveyard(P0, c).unwrap());
    let s = resolve_top(&cast(&s, P0, &swing_id(), vec![], Payment::default()));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let targets = |t| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: t,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(
        targets(vec![obj(betor), card(&GRIZZLY_BEARS)]).is_err(),
        "other"
    );
    assert!(
        targets(vec![obj(bears), card(&HILL_GIANT)]).is_err(),
        "4 > 3"
    );
    let both = resolve_top(&targets(vec![obj(bears), card(&GRIZZLY_BEARS)]).unwrap());
    assert_eq!(plus_counters(&both, bears), 4);
    assert_eq!(both.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(), 2);
    let only = resolve_top(&targets(vec![Target::Unchosen, card(&MEMNITE)]).unwrap());
    assert_eq!(plus_counters(&only, bears), 0);
    assert!(only.find_on_battlefield(P0, &MEMNITE).is_some());
}

// ----- Colossal Grave-Reaver --------------------------------------------------

/// Colossal Grave-Reaver: one trigger for the creature cards milled
/// together, one of which it puts onto the battlefield.
#[test]
fn colossal_grave_reaver_reanimates_one_milled_creature() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[COLOSSAL_GRAVE_REAVER])
        .graveyard(P0, &[SHIVAN_DRAGON])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST, FOREST])
        .build();
    let s = resolve_top(&play(&s, P0, &COLOSSAL_GRAVE_REAVER, vec![]));
    assert_eq!(s.player(P0).graveyard.len(), 4);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let dragon = s.find_in_graveyard(P0, &SHIVAN_DRAGON).unwrap();
    assert!(!may_choose(&s, dragon), "wasn't milled");
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.stack.is_empty());
}

#[test]
fn colossal_grave_reaver_mills_as_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COLOSSAL_GRAVE_REAVER])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .build();
    let reaver = bf(&s, P0, &COLOSSAL_GRAVE_REAVER);
    let s = resolve_top(&attack(&s, P0, &[reaver], P1));
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert!(s.stack.is_empty(), "no creature card");
}

// ----- Elsha, Threefold Master ------------------------------------------------

/// Elsha makes as many Monks with prowess as the combat damage dealt.
#[test]
fn elsha_makes_that_many_monks() {
    let s = plenty(Scenario::new(), P0)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ELSHA_THREEFOLD_MASTER])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let elsha = bf(&s, P0, &ELSHA_THREEFOLD_MASTER);
    let s = attack(&s, P0, &[elsha], P1);
    let bolt = vec![Target::Player(P1)];
    let s = resolve_stack(&cast(&s, P0, &LIGHTNING_BOLT, bolt, Payment::from_pool()));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = resolve_top(&s);
    let monks = named(&s, P0, "Monk Token");
    assert_eq!(monks.len(), 2);
    assert!(!s.abilities_of(monks[0]).is_empty(), "prowess");
}

// ----- Eshki, Temur's Roar ----------------------------------------------------

/// Eshki: the thresholds are the spell's power, the damage Eshki's own power
/// with the new counter.
#[test]
fn eshki_rewards_big_creature_spells() {
    for (card, cards, life) in [
        (HILL_GIANT, 0, 20),
        (SERRA_ANGEL, 1, 20),
        (CRAW_WURM, 1, 17),
    ] {
        for countered in [false, true] {
            let s = plenty(plenty(Scenario::new(), P0), P1)
                .battlefield(P0, &[ESHKI_TEMURS_ROAR])
                .hand(P0, std::slice::from_ref(&card))
                .hand(P1, &[COUNTERSPELL])
                .unknown_library(P0, 3)
                .build();
            let eshki = bf(&s, P0, &ESHKI_TEMURS_ROAR);
            let s = cast(&s, P0, &card, vec![], Payment::from_pool());
            assert_eq!(s.stack.len(), 2);
            let s = if countered {
                let spell = obj(spell_at(&s, 0));
                play(
                    &act(&s, GameAction::pass(P0)),
                    P1,
                    &COUNTERSPELL,
                    vec![spell],
                )
            } else {
                s
            };
            let s = resolve_top(&s);
            assert_eq!(plus_counters(&s, eshki), 1);
            assert_eq!(s.player(P0).hand.len(), cards, "{card} {countered}");
            assert_eq!(s.player(P1).life, life, "{card} {countered}");
        }
    }
}

#[test]
fn eshki_ignores_noncreature_spells() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ESHKI_TEMURS_ROAR])
        .hand(P0, &[SHOCK])
        .build();
    let target = vec![Target::Player(P1)];
    let s = cast(&s, P0, &SHOCK, target, Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

// ----- Felothar the Steadfast -------------------------------------------------

/// Felothar: your defenders attack, and your creatures hit for toughness.
#[test]
fn felothar_sends_walls_to_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FELOTHAR_THE_STEADFAST, WALL_OF_STONE, CRAW_WURM])
        .build();
    let attackers = [
        bf(&s, P0, &FELOTHAR_THE_STEADFAST),
        bf(&s, P0, &WALL_OF_STONE),
        bf(&s, P0, &CRAW_WURM),
    ];
    let s = attack(&s, P0, &attackers, P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 20 - 5 - 8 - 4);
}

/// Its ability: cards for the sacrificed creature's toughness, then discards
/// for its power, counters included; not Felothar itself.
#[test]
fn felothar_draws_for_toughness_and_discards_for_power() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FELOTHAR_THE_STEADFAST, HILL_GIANT])
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[SHOCK])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .build();
    let felothar = bf(&s, P0, &FELOTHAR_THE_STEADFAST);
    let giant = bf(&s, P0, &HILL_GIANT);
    let i = ability_index(&s, felothar, "Sacrifice another creature");
    let with = |c| activate(&s, P0, felothar, i, vec![], sacrificing(c));
    assert!(with(felothar).is_err());
    let s = resolve_top(&with(giant).unwrap());
    assert_eq!(s.player(P0).library.len(), 1);
    let forests: Vec<ObjectId> = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .filter(|c| Some(*c) != s.find_in_hand(P0, &SHOCK))
        .collect();
    assert_eq!(forests.len(), 4);
    let s = choose(&s, P0, forests);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
}

// ----- Kotis, Sibsig Champion -------------------------------------------------

/// Kotis: once each of your turns, a creature spell from your graveyard,
/// exiling exactly three other cards; it grows for it.
#[test]
fn kotis_casts_a_creature_from_the_graveyard_each_turn() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[KOTIS_SIBSIG_CHAMPION])
        .graveyard(
            P0,
            &[
                GRIZZLY_BEARS,
                HILL_GIANT,
                SHOCK,
                SHOCK,
                SHOCK,
                SHOCK,
                SHOCK,
                SHOCK,
                SHOCK,
            ],
        )
        .build();
    let kotis = bf(&s, P0, &KOTIS_SIBSIG_CHAMPION);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let shocks: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|c| *c != bears && *c != giant)
        .collect();
    let exiling = |s: &GameState, card, cards: &[ObjectId]| {
        let payment = Payment {
            additional: cards.iter().map(|c| AdditionalCost::Exile(*c)).collect(),
            ..Payment::from_pool()
        };
        cast_from(s, P0, card, vec![], payment)
    };
    assert!(exiling(&s, bears, &[]).is_err());
    assert!(exiling(&s, bears, &shocks[..2]).is_err());
    assert!(exiling(&s, bears, &shocks[..4]).is_err());
    assert!(exiling(&s, bears, &[bears, shocks[0], shocks[1]]).is_err());
    assert!(
        cast_from(
            &s,
            P0,
            shocks[0],
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&exiling(&s, bears, &shocks[..3]).unwrap());
    assert_eq!(s.exile.len(), 3);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, kotis), 2);
    assert!(exiling(&s, giant, &shocks[3..6]).is_err(), "once a turn");
}

/// Kotis: a creature put onto the battlefield from a graveyard counts,
/// anyone's, itself too; one cast from hand doesn't.
#[test]
fn kotis_grows_for_creatures_from_graveyards() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[KOTIS_SIBSIG_CHAMPION])
        .hand(P0, &[RESURRECTION, REANIMATE, GRIZZLY_BEARS])
        .graveyard(P0, &[HILL_GIANT])
        .graveyard(P1, &[CRAW_WURM])
        .build();
    let kotis = bf(&s, P0, &KOTIS_SIBSIG_CHAMPION);
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(s.stack.is_empty());
    let giant = obj(s.find_in_graveyard(P0, &HILL_GIANT).unwrap());
    let s = resolve_top(&play(&s, P0, &RESURRECTION, vec![giant]));
    assert_eq!(plus_counters(&s, kotis), 2);
    let wurm = obj(s.find_in_graveyard(P1, &CRAW_WURM).unwrap());
    let s = resolve_top(&play(&s, P0, &REANIMATE, vec![wurm]));
    assert_eq!(plus_counters(&s, kotis), 4);

    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[RESURRECTION])
        .graveyard(P0, &[KOTIS_SIBSIG_CHAMPION])
        .build();
    let card = obj(s.find_in_graveyard(P0, &KOTIS_SIBSIG_CHAMPION).unwrap());
    let s = resolve_top(&play(&s, P0, &RESURRECTION, vec![card]));
    assert_eq!(plus_counters(&s, bf(&s, P0, &KOTIS_SIBSIG_CHAMPION)), 2);
}

// ----- Neriv, Crackling Vanguard ----------------------------------------------

#[test]
fn neriv_enters_with_two_goblins() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[NERIV_CRACKLING_VANGUARD])
        .build();
    let s = resolve_top(&play(&s, P0, &NERIV_CRACKLING_VANGUARD, vec![]));
    assert_eq!(named(&s, P0, "Goblin Token").len(), 2);
}

/// Neriv exiles a card for each different name among your tokens; without a
/// commander nobody attacked with one, so the cards can't be played.
#[test]
fn neriv_exiles_a_card_for_each_token_name() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[NERIV_CRACKLING_VANGUARD, MEMNITE])
        .hand(P0, &[KRENKOS_COMMAND, RAISE_THE_ALARM])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .build();
    let neriv = bf(&s, P0, &NERIV_CRACKLING_VANGUARD);
    let s = play(&s, P0, &KRENKOS_COMMAND, vec![]);
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[neriv], P1));
    let cards = exiled_owned_by(&s, P0);
    assert_eq!(cards.len(), 2);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let land = GameAction::play_land(P0, cards[0]).build();
    assert!(apply(&s, land, &ApplyFlags::NONE).is_err());
}

// ----- Shiko and Narset, Unified ----------------------------------------------

/// Shiko and Narset copy the second spell if it has a target, and draw if it
/// doesn't.
#[test]
fn shiko_and_narset_copy_a_targeted_second_spell() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SHIKO_AND_NARSET_UNIFIED])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, LIGHTNING_BOLT, LAVA_SPIKE, MEMNITE])
        .unknown_library(P0, 5)
        .build();
    let player = || vec![Target::Player(P1)];
    let first = cast(&s, P0, &SHOCK, player(), Payment::from_pool());
    assert_eq!(first.stack.len(), 1);
    let first = resolve_top(&first);
    // A second spell that targets a player: copied, with a new target.
    let s = cast(&first, P0, &LIGHTNING_BOLT, player(), Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = choose_targets(&s, P0, vec![obj(bears)]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert!(s.object(bears).is_none());
    assert_eq!(s.player(P1).life, 20 - 2 - 3);
    assert_eq!(s.player(P0).hand.len(), 2, "no card");
    // A third spell does nothing.
    let s = cast(&s, P0, &LAVA_SPIKE, player(), Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    // A second spell without a target: a card.
    let s = cast(&first, P0, &MEMNITE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Countered in response, the spell is copied as it last existed (608.2h);
/// a spell whose only target is a spell isn't, and draws.
#[test]
fn shiko_and_narset_copy_a_countered_spell() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[SHIKO_AND_NARSET_UNIFIED])
        .hand(P0, &[SHOCK, LIGHTNING_BOLT, COUNTERSPELL])
        .hand(P1, &[COUNTERSPELL])
        .unknown_library(P0, 5)
        .build();
    let player = || vec![Target::Player(P1)];
    let one = play(&s, P0, &SHOCK, player());
    let s = cast(&one, P0, &LIGHTNING_BOLT, player(), Payment::from_pool());
    let bolt = obj(spell_at(&s, 0));
    let s = play(
        &act(&s, GameAction::pass(P0)),
        P1,
        &COUNTERSPELL,
        vec![bolt],
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, player())
    } else {
        s
    };
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 15);
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = cast(&one, P0, &LIGHTNING_BOLT, player(), Payment::from_pool());
    drop(s);
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SHIKO_AND_NARSET_UNIFIED])
        .hand(P0, &[SHOCK, COUNTERSPELL])
        .unknown_library(P0, 5)
        .build();
    let s = cast(&s, P0, &SHOCK, player(), Payment::from_pool());
    let shock = obj(spell_at(&s, 0));
    let s = cast(&s, P0, &COUNTERSPELL, vec![shock], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.stack.len(), 2);
}

// ----- Teval, the Balanced Scale ----------------------------------------------

/// Teval mills three, may return any land card from your graveyard tapped,
/// and makes a Zombie Druid for a card leaving it.
#[test]
fn teval_mills_and_returns_a_land() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TEVAL_THE_BALANCED_SCALE])
        .graveyard(P0, &[ISLAND])
        .library(P0, &[SHOCK, FOREST, SHOCK, SHOCK])
        .build();
    let teval = bf(&s, P0, &TEVAL_THE_BALANCED_SCALE);
    let s = resolve_top(&attack(&s, P0, &[teval], P1));
    assert_eq!(s.player(P0).graveyard.len(), 4);
    assert!(!may_choose(&s, s.find_in_graveyard(P0, &SHOCK).unwrap()));
    assert!(may_choose(&s, s.find_in_graveyard(P0, &ISLAND).unwrap()));
    let declined = choose(&s, P0, vec![]);
    assert!(declined.stack.is_empty());
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
    let s = resolve_top(&s);
    let zombies = named(&s, P0, "Zombie Druid Token");
    assert_eq!(zombies.len(), 1);
    assert_eq!(pt(&s, zombies[0]), (2, 2));
}

/// Cards leaving together make one Zombie Druid.
#[test]
fn teval_makes_one_zombie_for_cards_leaving_together() {
    let id = OracleId::new("test-tdc-multicolor-sweep");
    let sweep = CardDefinition::instant(id.clone(), "Test Sweep", "{0}").spell(
        vec![],
        Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard())),
    );
    let s = Scenario::new()
        .battlefield(P0, &[TEVAL_THE_BALANCED_SCALE])
        .graveyard(P0, &[SHOCK, SHOCK, FOREST])
        .graveyard(P1, &[SHOCK])
        .card_in_hand(P0, sweep)
        .build();
    let s = resolve_top(&cast(&s, P0, &id, vec![], Payment::default()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Zombie Druid Token").len(), 1);
}

// ----- Ureni of the Unwritten -------------------------------------------------

/// Ureni: a Dragon creature card from the top eight, not one below; the rest
/// go to the bottom.
#[test]
fn ureni_finds_a_dragon_in_the_top_eight() {
    let library = [
        SHOCK,
        GRIZZLY_BEARS,
        FOREST,
        FOREST,
        FOREST,
        FOREST,
        FOREST,
        SHIVAN_DRAGON,
        CANOPY_GARGANTUAN,
    ];
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[URENI_OF_THE_UNWRITTEN])
        .library(P0, &library)
        .build();
    let s = resolve_top(&play(&s, P0, &URENI_OF_THE_UNWRITTEN, vec![]));
    let find = |s: &GameState, c: &OracleId| find_in_library(s, P0, c).unwrap();
    assert!(!may_choose(&s, find(&s, &GRIZZLY_BEARS)));
    assert!(!may_choose(&s, find(&s, &CANOPY_GARGANTUAN)));
    let declined = choose(&s, P0, vec![]);
    let gargantuan = find(&declined, &CANOPY_GARGANTUAN);
    assert_eq!(declined.player(P0).library.first(), Some(&gargantuan));
    let shivan = find(&s, &SHIVAN_DRAGON);
    let s = choose(&s, P0, vec![shivan]);
    assert!(s.find_on_battlefield(P0, &SHIVAN_DRAGON).is_some());
    assert_eq!(s.player(P0).library.len(), 8);
    let ureni = bf(&s, P0, &URENI_OF_THE_UNWRITTEN);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(s.object(ureni).is_some());
}

#[test]
fn ureni_looks_again_as_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[URENI_OF_THE_UNWRITTEN])
        .library(P0, &[SHIVAN_DRAGON, FOREST])
        .build();
    let ureni = bf(&s, P0, &URENI_OF_THE_UNWRITTEN);
    let s = resolve_top(&attack(&s, P0, &[ureni], P1));
    let shivan = find_in_library(&s, P0, &SHIVAN_DRAGON).unwrap();
    let s = choose(&s, P0, vec![shivan]);
    assert!(!s.object(bf(&s, P0, &SHIVAN_DRAGON)).unwrap().tapped);
}

// ----- Zurgo Stormrender ------------------------------------------------------

/// Zurgo: a card for a creature token that leaves while attacking, a life
/// from each opponent for one that wasn't.
#[test]
fn zurgo_rewards_tokens_that_leave() {
    let s = plenty(Scenario::new(), P0)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ZURGO_STORMRENDER, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, SHOCK])
        .unknown_library(P0, 5)
        .build();
    let zurgo = bf(&s, P0, &ZURGO_STORMRENDER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&attack(&s, P0, &[zurgo], P1));
    let warriors = named(&s, P0, "Warrior Token");
    assert_eq!(warriors.len(), 1);
    let nontoken = play(&s, P0, &SHOCK, vec![obj(bears)]);
    assert!(nontoken.stack.is_empty());
    let shot = resolve_top(&play(&s, P0, &SHOCK, vec![obj(warriors[0])]));
    assert_eq!(shot.player(P0).hand.len(), 2);
    assert_eq!(shot.player(P1).life, 20);
    // Sacrificed at the end step, long after combat.
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 16);
    let s = resolve_stack(&through_end_step(&s));
    assert!(named(&s, P0, "Warrior Token").is_empty());
    assert_eq!(s.player(P1).life, 15);
    assert_eq!(s.player(P0).hand.len(), 2);
}
