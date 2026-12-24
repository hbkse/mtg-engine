//! Behaviour tests for the colorless Warhammer 40,000 (40K) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn plus_one(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Resolves the stack, answering each trigger's targets with `targets`.
fn settle(s: &GameState, targets: &[Target]) -> GameState {
    let mut s = s.clone();
    for _ in 0..60 {
        s = match s.pending.clone() {
            Some(Decision::TriggerTargets { player, .. }) => {
                choose_targets(&s, player, targets.to_vec())
            }
            Some(_) => return s,
            None if !s.stack.is_empty() => resolve_top(&s),
            None => return s,
        };
    }
    s
}

/// Crews `vehicle` by tapping `members`, and resolves the crew ability.
fn crew(s: &GameState, vehicle: ObjectId, members: &[ObjectId]) -> GameState {
    let i = ability_index(s, vehicle, "Crew");
    resolve_top(&activate(s, P0, vehicle, i, vec![], tapping(members)).unwrap())
}

/// P0's permanents with this name.
fn yours(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id).unwrap().controller == P0 && s.characteristics(*id).unwrap().name == name
        })
        .collect()
}

/// An artifact creature that isn't a token.
fn servo() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-servo"),
        "Test Servo",
        "{2}",
        &["Construct"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
}

fn servo_id() -> OracleId {
    OracleId::new("test-servo")
}

/// Canoptek Scarab Swarm: a flying Insect for each artifact or land card, one
/// for a card that's both.
#[test]
fn canoptek_scarab_swarm_makes_insects_of_artifacts_and_lands() {
    let both = CardDefinition::land(OracleId::new("test-citadel"), "Test Citadel")
        .also_type(CardType::Artifact);
    let s = Scenario::new()
        .hand(P0, &[CANOPTEK_SCARAB_SWARM])
        .graveyard(P0, &[FOREST])
        .graveyard(P1, &[SOL_RING, FOREST, GRIZZLY_BEARS])
        .card_in_graveyard(P1, both)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast(&s, P0, &CANOPTEK_SCARAB_SWARM, vec![], Payment::from_pool());
    let s = settle(&s, &[Target::Player(P1)]);
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 1);
    let insects = yours(&s, "Insect Token");
    assert_eq!(insects.len(), 3);
    assert_eq!(pt(&s, insects[0]), (1, 1));
    assert!(s.has_keyword(insects[0], Keyword::Flying));
}

/// Canoptek Spyder: another nontoken artifact creature or Vehicle; not a
/// creature, an artifact or a token.
#[test]
fn canoptek_spyder_draws_for_artifact_creatures_and_vehicles() {
    let drawn = |card: CardDefinition| {
        let id = card.oracle_id.clone().unwrap();
        let s = Scenario::new()
            .battlefield(P0, &[CANOPTEK_SPYDER])
            .card_in_hand(P0, card)
            .unknown_library(P0, 5);
        let s = plenty(s, P0).build();
        let s = cast(&s, P0, &id, vec![], Payment::from_pool());
        settle(&s, &[]).player(P0).hand.len()
    };
    assert_eq!(drawn(servo()), 1);
    let truck = CardDefinition::artifact(OracleId::new("test-truck"), "Test Truck", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(2, 2);
    assert_eq!(drawn(truck), 1);
    let rock = CardDefinition::artifact(OracleId::new("test-rock"), "Test Rock", "{2}");
    assert_eq!(drawn(rock), 0);
    let bear = CardDefinition::creature(OracleId::new("test-bear"), "Test Bear", "{2}", &[], 2, 2);
    assert_eq!(drawn(bear), 0);
    // A Vehicle that makes a token: one card for the Vehicle, none for the
    // Necron Warrior.
    let s = Scenario::new()
        .battlefield(P0, &[CANOPTEK_SPYDER])
        .hand(P0, &[NIGHT_SCYTHE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&play(&s, P0, &NIGHT_SCYTHE, vec![]), &[]);
    assert_eq!(s.player(P0).hand.len(), 1);
    let warriors = yours(&s, "Necron Warrior Token");
    assert_eq!(warriors.len(), 1);
    assert_eq!(pt(&s, warriors[0]), (2, 2));
}

/// Canoptek Tomb Sentinel: unearthed, it exiles a nonland permanent; cast
/// from hand, it doesn't trigger.
#[test]
fn canoptek_tomb_sentinel_exiles_only_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[CANOPTEK_TOMB_SENTINEL])
        .hand(P0, &[CANOPTEK_TOMB_SENTINEL])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Colorless, 11)
        .build();
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let forest = on(&s, P1, &FOREST);
    let cast = play(&s, P0, &CANOPTEK_TOMB_SENTINEL, vec![]);
    assert!(cast.pending.is_none() && cast.stack.is_empty());
    let s = activate_from_graveyard(
        &s,
        P0,
        &CANOPTEK_TOMB_SENTINEL,
        "Unearth",
        Payment::from_pool(),
    );
    let land = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(forest)],
    };
    assert!(apply(&s, land, &ApplyFlags::NONE).is_err());
    let s = settle(&s, &[Target::Object(bears)]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    exiled(&s, &GRIZZLY_BEARS);
    assert!(s.has_keyword(on(&s, P0, &CANOPTEK_TOMB_SENTINEL), Keyword::Haste));
}

/// Canoptek Wraith can't be blocked; paying {3} and sacrificing it finds two
/// basics named like the chosen land.
#[test]
fn canoptek_wraith_finds_two_lands_with_the_chosen_name() {
    let s = Scenario::new()
        .battlefield(P0, &[CANOPTEK_WRAITH, FOREST, SWAMP, SWAMP])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[SWAMP, FOREST, SWAMP, SWAMP, FOREST])
        .build();
    let wraith = on(&s, P0, &CANOPTEK_WRAITH);
    let forest = on(&s, P0, &FOREST);
    let lands: Vec<ObjectId> = [yours(&s, "Forest"), yours(&s, "Swamp")].concat();
    let at = to_declare_attackers(&s);
    let blocked = to_declare_blockers(&attack(&at, P0, &[wraith], P1));
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    assert!(try_declare_blocks(&blocked, P1, &[(bears, wraith)]).is_err());
    let s = settle(&hit_unblocked(&s, wraith), &[]);
    // Declining does nothing.
    let no = settle(&pay(&s, P0, None), &[]);
    assert!(no.object(wraith).is_some() && no.pending.is_none());
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(wraith)],
        ..Payment::tap(&lands)
    };
    let s = pay(&s, P0, Some(payment));
    assert!(s.find_in_graveyard(P0, &CANOPTEK_WRAITH).is_some());
    let s = choose(&s, P0, vec![forest]);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(candidates.len(), 2, "the Forests only");
    let s = choose(&s, P0, candidates);
    let forests = yours(&s, "Forest");
    assert_eq!(forests.len(), 3);
    assert!(forests.iter().all(|f| s.object(*f).unwrap().tapped));
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Convergence of Dominion mills three; without a commander (there is none
/// outside a Commander game) graveyard abilities cost what they say.
#[test]
fn convergence_of_dominion_mills_and_reduces_nothing_without_a_commander() {
    let s = Scenario::new()
        .battlefield(P0, &[CONVERGENCE_OF_DOMINION])
        .graveyard(P0, &[CANOPTEK_TOMB_SENTINEL])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let sentinel = s.find_in_graveyard(P0, &CANOPTEK_TOMB_SENTINEL).unwrap();
    let unearth = ability_index(&s, sentinel, "Unearth");
    assert!(activate(&s, P0, sentinel, unearth, vec![], Payment::from_pool()).is_err());
    let convergence = on(&s, P0, &CONVERGENCE_OF_DOMINION);
    let mill = ability_index(&s, convergence, "Mill three");
    let s = activate(&s, P0, convergence, mill, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 4);
}

/// Cryptothrall: your other artifact creatures have hexproof; it doesn't, nor
/// do your other creatures and artifacts.
#[test]
fn cryptothrall_protects_other_artifact_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[CRYPTOTHRALL, GRIZZLY_BEARS, SOL_RING])
        .permanent(P0, servo())
        .battlefield(P1, &[ORNITHOPTER])
        .build();
    let hexproof = |p, card: &OracleId| s.has_keyword(on(&s, p, card), Keyword::Hexproof);
    assert!(hexproof(P0, &servo_id()));
    assert!(!hexproof(P0, &CRYPTOTHRALL));
    assert!(!hexproof(P0, &GRIZZLY_BEARS));
    assert!(!hexproof(P0, &SOL_RING));
    assert!(!hexproof(P1, &ORNITHOPTER));
}

/// Ghost Ark: crewed, it gives unearth {3} to the artifact creature cards
/// already in your graveyard; the unearthed one is exiled at the end step.
#[test]
fn ghost_ark_gives_unearth_as_its_ability_resolves() {
    let s = Scenario::new()
        .battlefield(P0, &[GHOST_ARK, GRIZZLY_BEARS])
        .permanent(P0, servo())
        .graveyard(P0, &[ORNITHOPTER, HILL_GIANT, SOL_RING])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let has_unearth = |s: &GameState, card: &OracleId| {
        let id = s.find_in_graveyard(P0, card).unwrap();
        let filter =
            ObjectFilter::card_in_graveyard().with_keyword_ability(KeywordAbility::Unearth, true);
        s.objects_matching(&filter, P0, None).contains(&id)
    };
    let ark = on(&s, P0, &GHOST_ARK);
    let s = crew(&s, ark, &[on(&s, P0, &GRIZZLY_BEARS)]);
    let s = settle(&s, &[]);
    assert!(s.is_creature(ark));
    assert!(has_unearth(&s, &ORNITHOPTER));
    assert!(!has_unearth(&s, &HILL_GIANT));
    assert!(!has_unearth(&s, &SOL_RING));
    // A later arrival has none.
    let target = vec![Target::Object(on(&s, P0, &servo_id()))];
    let s = play(&s, P0, &MURDER, target);
    assert!(!has_unearth(&s, &servo_id()));
    let s = activate_from_graveyard(&s, P0, &ORNITHOPTER, "Unearth", Payment::from_pool());
    let thopter = on(&s, P0, &ORNITHOPTER);
    assert!(s.has_keyword(thopter, Keyword::Haste));
    let s = through_end_step(&s);
    exiled(&s, &ORNITHOPTER);
}

/// Goliath Truck: two +1/+1 counters on another attacking creature, not
/// itself.
#[test]
fn goliath_truck_stows_counters_on_another_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLIATH_TRUCK, GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .build();
    let truck = on(&s, P0, &GOLIATH_TRUCK);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let angel = on(&s, P0, &SERRA_ANGEL);
    let s = crew(&s, truck, &[on(&s, P0, &HILL_GIANT)]);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[truck, bears], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    for wrong in [truck, angel] {
        let t = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(wrong)],
        };
        assert!(apply(&s, t, &ApplyFlags::NONE).is_err());
    }
    let s = settle(&s, &[Target::Object(bears)]);
    assert_eq!((plus_one(&s, bears), plus_one(&s, truck)), (2, 0));
}

/// Inquisitorial Rosette: an Astartes Warrior enters attacking, and every
/// attacking creature gains menace, the new one too.
#[test]
fn inquisitorial_rosette_brings_a_warrior() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .attached(P0, &INQUISITORIAL_ROSETTE, P0, &GRIZZLY_BEARS)
        .build();
    let (bears, giant, angel) = (
        on(&s, P0, &GRIZZLY_BEARS),
        on(&s, P0, &HILL_GIANT),
        on(&s, P0, &SERRA_ANGEL),
    );
    let s = settle(&attack(&s, P0, &[bears, giant], P1), &[]);
    let warriors = yours(&s, "Astartes Warrior Token");
    assert_eq!(warriors.len(), 1);
    let warrior = warriors[0];
    assert_eq!(pt(&s, warrior), (2, 2));
    assert!(s.has_keyword(warrior, Keyword::Vigilance));
    assert!(!s.object(warrior).unwrap().tapped);
    for id in [bears, giant, warrior] {
        assert!(s.has_keyword(id, Keyword::Menace));
    }
    assert!(!s.has_keyword(angel, Keyword::Menace));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20 - 2 - 3 - 2);
}

/// Knight Paladin deals 4 on entering, and Thunderhawk Gunship brings two
/// Astartes Warriors.
#[test]
fn knight_paladin_and_thunderhawk_gunship_enter() {
    let s = Scenario::new().hand(P0, &[KNIGHT_PALADIN, THUNDERHAWK_GUNSHIP]);
    let s = plenty(plenty(s, P0), P0).build();
    let s = settle(&play(&s, P0, &KNIGHT_PALADIN, vec![]), &[]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 16));
    let s = settle(&play(&s, P0, &THUNDERHAWK_GUNSHIP, vec![]), &[]);
    let warriors = yours(&s, "Astartes Warrior Token");
    assert_eq!(warriors.len(), 2);
    assert!(s.has_keyword(warriors[0], Keyword::Vigilance));
}

/// Thunderhawk Gunship: your attacking creatures gain flying as it attacks.
#[test]
fn thunderhawk_gunship_lifts_the_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[THUNDERHAWK_GUNSHIP, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let ship = on(&s, P0, &THUNDERHAWK_GUNSHIP);
    let (bears, giant) = (on(&s, P0, &GRIZZLY_BEARS), on(&s, P0, &HILL_GIANT));
    let s = crew(&s, ship, &[giant]);
    let s = attack(&to_declare_attackers(&s), P0, &[ship, bears], P1);
    let s = settle(&s, &[]);
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(!s.has_keyword(giant, Keyword::Flying));
}

/// Necron Monolith: a Necron Warrior for each creature card milled.
#[test]
fn necron_monolith_raises_the_milled_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[NECRON_MONOLITH, SERRA_ANGEL])
        .library(P0, &[GRIZZLY_BEARS, FOREST, HILL_GIANT, HILL_GIANT])
        .build();
    let monolith = on(&s, P0, &NECRON_MONOLITH);
    let s = crew(&s, monolith, &[on(&s, P0, &SERRA_ANGEL)]);
    let s = attack(&to_declare_attackers(&s), P0, &[monolith], P1);
    let s = settle(&s, &[]);
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(yours(&s, "Necron Warrior Token").len(), 2);
}

/// Reaver Titan: protection from mana value 3 or less (spells and blockers),
/// and 5 damage as it attacks.
#[test]
fn reaver_titan_is_protected_from_cheap_things() {
    let s = Scenario::new()
        .battlefield(P0, &[REAVER_TITAN, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[MURDER]);
    let s = plenty(s, P0).build();
    let titan = on(&s, P0, &REAVER_TITAN);
    let s = crew(&s, titan, &[on(&s, P0, &SERRA_ANGEL)]);
    let at_titan = vec![Target::Object(titan)];
    assert!(try_cast(&s, P0, &MURDER, at_titan, Payment::from_pool()).is_err());
    let s = attack(&to_declare_attackers(&s), P0, &[titan], P1);
    let s = settle(&s, &[]);
    assert_eq!(s.player(P1).life, 15);
    let s = to_declare_blockers(&s);
    let (bears, giant) = (on(&s, P1, &GRIZZLY_BEARS), on(&s, P1, &HILL_GIANT));
    assert!(try_declare_blocks(&s, P1, &[(bears, titan)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, titan)]).is_ok());
}

/// Reaver Titan (the ruling): an {X}{R} spell can target it if X is 3 or
/// more, its mana value on the stack counting X (202.3e).
#[test]
fn reaver_titan_can_be_targeted_by_a_big_x_spell() {
    let spell = CardDefinition::instant(OracleId::new("test-x"), "Test X", "{X}{R}").spell(
        vec![TargetSpec::permanent()],
        Effect::Tap(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[REAVER_TITAN])
        .card_in_hand(P0, spell);
    let s = plenty(s, P0).build();
    let titan = on(&s, P0, &REAVER_TITAN);
    let card = s.find_in_hand(P0, &OracleId::new("test-x")).unwrap();
    let with_x = |x: u32| {
        let action = GameAction::cast(P0, card)
            .targets(vec![Target::Object(titan)])
            .x(x)
            .payment(Payment::from_pool())
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(with_x(2).is_err());
    let s = resolve_top(&with_x(3).unwrap_or_else(|e| panic!("{e}")));
    assert!(s.object(titan).unwrap().tapped);
}

/// Redemptor Dreadnought: with a creature card exiled for its cost, it gets
/// that card's power as it attacks; without, its ability doesn't trigger.
#[test]
fn redemptor_dreadnought_attacks_with_the_fallen_warrior() {
    let run = |pay_it: bool| {
        let s = Scenario::new()
            .turn(2)
            .hand(P0, &[REDEMPTOR_DREADNOUGHT])
            .graveyard(P0, &[HILL_GIANT, SHOCK])
            .mana(P0, ManaType::Colorless, 5)
            .unknown_library(P0, 9)
            .unknown_library(P1, 9)
            .build();
        let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
        let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
        let paying = |card| Payment {
            additional: vec![AdditionalCost::OptionalCost, AdditionalCost::Exile(card)],
            ..Payment::from_pool()
        };
        assert!(try_cast(&s, P0, &REDEMPTOR_DREADNOUGHT, vec![], paying(shock)).is_err());
        let payment = if pay_it {
            paying(giant)
        } else {
            Payment::from_pool()
        };
        let s = cast(&s, P0, &REDEMPTOR_DREADNOUGHT, vec![], payment);
        let s = resolve_top(&s);
        let dread = on(&s, P0, &REDEMPTOR_DREADNOUGHT);
        assert_eq!(s.find_in_graveyard(P0, &HILL_GIANT).is_none(), pay_it);
        let s = advance_until(&s, |s| {
            s.turn.number == 4 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[dread], P1);
        assert_eq!(s.stack.len(), usize::from(pay_it));
        pt(&settle(&s, &[]), dread)
    };
    assert_eq!(run(true), (7, 7));
    assert_eq!(run(false), (4, 4));
}

/// Resurrection Orb: the equipped creature's card returns at the next end
/// step under its owner's control, even with the Orb gone.
#[test]
fn resurrection_orb_returns_the_creature() {
    let smash = CardDefinition::instant(OracleId::new("test-smash"), "Test Smash", "{0}").spell(
        vec![TargetSpec::permanent()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &RESURRECTION_ORB, P0, &GRIZZLY_BEARS)
        .hand(P0, &[MURDER])
        .card_in_hand(P0, smash)
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    let s = play(&s, P0, &MURDER, vec![Target::Object(bears)]);
    let s = settle(&s, &[]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let orb = on(&s, P0, &RESURRECTION_ORB);
    let smash = OracleId::new("test-smash");
    let s = play(&s, P0, &smash, vec![Target::Object(orb)]);
    assert!(s.find_on_battlefield(P0, &RESURRECTION_ORB).is_none());
    let s = through_end_step(&s);
    on(&s, P0, &GRIZZLY_BEARS);
}

/// Sceptre of Eternal Glory: three mana of one color only with three lands
/// sharing a name.
#[test]
fn sceptre_of_eternal_glory_needs_three_lands_of_a_name() {
    let run = |lands: &[OracleId], ability: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[SCEPTRE_OF_ETERNAL_GLORY])
            .battlefield(P0, lands)
            .build();
        let sceptre = on(&s, P0, &SCEPTRE_OF_ETERNAL_GLORY);
        activate_for_mana(&s, P0, sceptre, ability, Payment::default(), ManaType::Blue)
            .map(|s| s.player(P0).mana_pool.get(ManaType::Blue))
            .ok()
    };
    assert_eq!(run(&[FOREST, FOREST, SWAMP], 0), Some(1));
    assert_eq!(run(&[FOREST, FOREST, SWAMP], 1), None);
    assert_eq!(run(&[FOREST, FOREST, FOREST], 1), Some(3));
}

/// The Golden Throne: losing the game is replaced by exiling it and a life
/// total of 1, for lethal damage and for an empty library; ten poison
/// counters still lose the game right after.
#[test]
fn the_golden_throne_saves_you_once() {
    let base = || {
        Scenario::new()
            .battlefield(P0, &[THE_GOLDEN_THRONE])
            .unknown_library(P1, 5)
    };
    let s = act(&base().life(P0, -4).build(), GameAction::pass(P0));
    assert_eq!(s.player(P0).life, 1);
    assert!(!s.is_finished());
    exiled(&s, &THE_GOLDEN_THRONE);
    let draw = CardDefinition::instant(OracleId::new("test-draw"), "Test Draw", "{0}")
        .spell(vec![], Effect::draw(1));
    let s = base().card_in_hand(P0, draw).build();
    let s = play(&s, P0, &OracleId::new("test-draw"), vec![]);
    assert_eq!(s.player(P0).life, 1);
    assert!(!s.is_finished());
    let poison = CardDefinition::instant(OracleId::new("test-poison"), "Test Poison", "{0}")
        .spell(vec![], Effect::poison_counters(PlayerRef::Controller, 10));
    let s = base().card_in_hand(P0, poison).build();
    let s = play(&s, P0, &OracleId::new("test-poison"), vec![]);
    assert_eq!(s.player(P0).life, 1);
    exiled(&s, &THE_GOLDEN_THRONE);
    assert!(s.is_finished());
}

/// The Golden Throne: a creature for three mana in any combination of
/// colors.
#[test]
fn the_golden_throne_takes_a_soul() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_GOLDEN_THRONE, GRIZZLY_BEARS])
        .build();
    let throne = on(&s, P0, &THE_GOLDEN_THRONE);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let payment = |creature: bool| Payment {
        additional: [
            creature.then_some(AdditionalCost::Sacrifice(bears)),
            Some(AdditionalCost::ManaCombination {
                source: throne,
                ability: 1,
                mana: vec![ManaType::White, ManaType::Black, ManaType::Black],
            }),
        ]
        .into_iter()
        .flatten()
        .collect(),
        ..Payment::default()
    };
    let i = 1;
    assert!(activate(&s, P0, throne, i, vec![], payment(false)).is_err());
    let s = activate(&s, P0, throne, i, vec![], payment(true)).unwrap();
    let pool = &s.player(P0).mana_pool;
    assert_eq!(
        (pool.get(ManaType::White), pool.get(ManaType::Black)),
        (1, 2)
    );
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Tomb Fortress: exiled, it mills four and returns a creature card, one
/// already in the graveyard or one just milled; only as a sorcery.
#[test]
fn tomb_fortress_returns_any_creature_card() {
    let position = |step: Step| {
        let s = Scenario::new()
            .step(step)
            .battlefield(P0, &[TOMB_FORTRESS])
            .graveyard(P0, &[SERRA_ANGEL])
            .library(P0, &[GRIZZLY_BEARS, FOREST, FOREST, FOREST, FOREST])
            .mana(P0, ManaType::Black, 5)
            .build();
        let fortress = on(&s, P0, &TOMB_FORTRESS);
        let i = ability_index(&s, fortress, "Mill four");
        activate(&s, P0, fortress, i, vec![], Payment::from_pool())
    };
    assert!(position(Step::BeginningOfCombat).is_err());
    let s = position(Step::PrecombatMain).unwrap();
    exiled(&s, &TOMB_FORTRESS);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 1);
    for card in [SERRA_ANGEL, GRIZZLY_BEARS] {
        let id = s.find_in_graveyard(P0, &card).unwrap();
        let s = choose(&s, P0, vec![id]);
        assert!(!s.object(on(&s, P0, &card)).unwrap().tapped);
    }
}

/// A {0} instant with these targets, for setting something up mid-game.
fn trick(targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(trick_id(), "Test Trick", "{0}").spell(targets, effect)
}

fn trick_id() -> OracleId {
    OracleId::new("test-trick")
}

/// Canoptek Spyder: an opponent's artifact creature, or itself, draws
/// nothing.
#[test]
fn canoptek_spyder_ignores_itself_and_the_opponents() {
    let s = Scenario::new()
        .hand(P0, &[CANOPTEK_SPYDER])
        .unknown_library(P0, 5);
    let s = plenty(s, P0).build();
    let s = settle(&play(&s, P0, &CANOPTEK_SPYDER, vec![]), &[]);
    assert_eq!(s.player(P0).hand.len(), 0);
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CANOPTEK_SPYDER])
        .card_in_hand(P1, servo())
        .unknown_library(P0, 5);
    let s = plenty(s, P1).build();
    let s = settle(&play(&s, P1, &servo_id(), vec![]), &[]);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Canoptek Tomb Sentinel may exile nothing, and is exiled at the end step.
#[test]
fn canoptek_tomb_sentinel_may_exile_nothing() {
    let s = Scenario::new()
        .graveyard(P0, &[CANOPTEK_TOMB_SENTINEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let s = activate_from_graveyard(
        &s,
        P0,
        &CANOPTEK_TOMB_SENTINEL,
        "Unearth",
        Payment::from_pool(),
    );
    let s = settle(&s, &[]);
    on(&s, P1, &GRIZZLY_BEARS);
    exiled(&through_end_step(&s), &CANOPTEK_TOMB_SENTINEL);
}

/// Canoptek Wraith: with no land to choose, or a nonbasic one chosen, there
/// is no card with its name to find.
#[test]
fn canoptek_wraith_without_a_basic_finds_nothing() {
    for lands in [&[][..], &[TOMB_FORTRESS][..]] {
        let s = Scenario::new()
            .battlefield(P0, &[CANOPTEK_WRAITH, SOL_RING, SOL_RING])
            .battlefield(P0, lands)
            .library(P0, &[SWAMP, TOMB_FORTRESS, FOREST])
            .build();
        let wraith = on(&s, P0, &CANOPTEK_WRAITH);
        let rings = yours(&s, "Sol Ring");
        let s = settle(&hit_unblocked(&s, wraith), &[]);
        let payment = Payment {
            additional: vec![AdditionalCost::Sacrifice(wraith)],
            ..Payment::tap(&rings)
        };
        let mut s = pay(&s, P0, Some(payment));
        if let Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) = &s.pending
        {
            assert!(candidates.is_empty(), "{candidates:?}");
            s = choose(&s, P0, vec![]);
        }
        assert!(s.pending.is_none(), "{:?}", s.pending);
        assert!(s.find_in_graveyard(P0, &CANOPTEK_WRAITH).is_some());
        assert_eq!(s.player(P0).library.len(), 3);
    }
}

/// Convergence of Dominion, were there commanders: abilities of cards in
/// your graveyard cost {2} less, never less than one mana, and those of
/// permanents what they say.
#[test]
fn convergence_of_dominion_reduces_graveyard_abilities_with_a_commander() {
    let with_unearth = |cost: &str| {
        CardDefinition::creature(OracleId::new("test-grave"), "Test Grave", "{2}", &[], 1, 1)
            .with_ability(Ability::unearth(cost))
    };
    let payable = |owner: PlayerId, cost: &str, mana: u32| {
        let s = Scenario::new()
            .active_player(owner)
            .permanent(P0, with_commanders(&CONVERGENCE_OF_DOMINION))
            .card_in_graveyard(owner, with_unearth(cost))
            .mana(owner, ManaType::Black, mana)
            .build();
        let card = s
            .find_in_graveyard(owner, &OracleId::new("test-grave"))
            .unwrap();
        let i = ability_index(&s, card, "Unearth");
        activate(&s, owner, card, i, vec![], Payment::from_pool()).is_ok()
    };
    assert!(payable(P0, "{7}", 5) && !payable(P0, "{7}", 4));
    assert!(payable(P0, "{2}", 1) && !payable(P0, "{2}", 0));
    assert!(payable(P0, "{1}", 1) && !payable(P0, "{1}", 0));
    assert!(payable(P0, "{1}{B}{B}", 2) && !payable(P0, "{1}{B}{B}", 1));
    assert!(payable(P1, "{7}", 7) && !payable(P1, "{7}", 6));
    let s = Scenario::new()
        .permanent(P0, with_commanders(&CONVERGENCE_OF_DOMINION))
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 2)
        .build();
    let convergence = on(&s, P0, &CONVERGENCE_OF_DOMINION);
    let mill = ability_index(&s, convergence, "Mill three");
    assert!(activate(&s, P0, convergence, mill, vec![], Payment::from_pool()).is_err());
}

/// Inquisitorial Rosette (the ruling): its controller chooses which player or
/// planeswalker the token attacks, and the menace comes after.
#[test]
fn inquisitorial_rosette_chooses_what_the_warrior_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &INQUISITORIAL_ROSETTE, P0, &GRIZZLY_BEARS)
        .permanent(P1, test_jace())
        .build();
    let jace = on(&s, P1, &test_jace().oracle_id.unwrap());
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&attack(&s, P0, &[bears], P1), &[]);
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::AttackTarget { options, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending)
    };
    let at = options
        .iter()
        .position(|t| *t == AttackTarget::Planeswalker(jace))
        .unwrap();
    let s = settle(&option(&s, P0, at), &[]);
    let warrior = yours(&s, "Astartes Warrior Token")[0];
    assert_eq!(
        s.object(warrior).unwrap().attacking,
        Some(AttackTarget::Planeswalker(jace))
    );
    assert!(s.has_keyword(warrior, Keyword::Menace));
    assert!(s.has_keyword(bears, Keyword::Menace));
}

/// Resurrection Orb: the card goes back to its owner, whoever has the Orb,
/// and even when the Orb is destroyed with the creature; a card that left the
/// graveyard isn't found.
#[test]
fn resurrection_orb_returns_it_to_its_owner() {
    let wipe = trick(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::permanent())),
    );
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &RESURRECTION_ORB, P1, &GRIZZLY_BEARS)
        .card_in_hand(P0, wipe)
        .hand(P0, &[CANOPTEK_SCARAB_SWARM])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&play(&s, P0, &trick_id(), vec![]), &[]);
    assert!(s.battlefield.is_empty());
    let back = through_end_step(&s);
    assert_eq!(
        back.object(on(&back, P1, &GRIZZLY_BEARS)).unwrap().owner,
        P1
    );
    let s = play(&s, P0, &CANOPTEK_SCARAB_SWARM, vec![]);
    let s = settle(&s, &[Target::Player(P1)]);
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    exiled(&s, &GRIZZLY_BEARS);
}

/// Sceptre of Eternal Glory: an opponent's land doesn't make three.
#[test]
fn sceptre_of_eternal_glory_counts_your_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[SCEPTRE_OF_ETERNAL_GLORY, FOREST, FOREST])
        .battlefield(P1, &[FOREST])
        .build();
    let sceptre = on(&s, P0, &SCEPTRE_OF_ETERNAL_GLORY);
    let three = activate_for_mana(&s, P0, sceptre, 1, Payment::default(), ManaType::Blue);
    assert!(three.is_err());
}

/// The Golden Throne: two losses at the same check are replaced together
/// (704.7).
#[test]
fn the_golden_throne_replaces_simultaneous_losses() {
    let ruin = trick(
        vec![],
        Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(25),
            },
            Effect::draw(1),
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[THE_GOLDEN_THRONE])
        .card_in_hand(P0, ruin)
        .build();
    let s = play(&s, P0, &trick_id(), vec![]);
    assert!(!s.is_finished());
    assert_eq!(s.player(P0).life, 1);
}

/// The Golden Throne (the rulings): destroyed by what deals the lethal
/// damage, it saves nobody; nor from an opponent's "you win the game".
#[test]
fn the_golden_throne_doesnt_always_save_you() {
    let lost = |effect: Effect| {
        let s = Scenario::new()
            .battlefield(P1, &[THE_GOLDEN_THRONE])
            .card_in_hand(P0, trick(vec![], effect))
            .build();
        play(&s, P0, &trick_id(), vec![]).is_finished()
    };
    let lethal = || Effect::damage(20, DamageTo::Players(PlayerRef::EachOpponent));
    assert!(lost(Effect::seq(vec![
        lethal(),
        Effect::Destroy(Objects::Matching(ObjectFilter::permanent())),
    ])));
    assert!(lost(Effect::WinGame {
        player: PlayerRef::Controller,
    }));
}

/// Tomb Fortress: with no creature card in the graveyard even after the
/// mill, nothing returns.
#[test]
fn tomb_fortress_may_find_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[TOMB_FORTRESS])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let fortress = on(&s, P0, &TOMB_FORTRESS);
    let i = ability_index(&s, fortress, "Mill four");
    let s = resolve_top(&activate(&s, P0, fortress, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.pending.is_none() && s.battlefield.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 4);
}
