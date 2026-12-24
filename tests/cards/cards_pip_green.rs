//! Behaviour tests for the green Fallout (PIP) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings. (Break Down's home set is SLD.)

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Shared helpers ------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn rad(s: &GameState, p: PlayerId) -> u32 {
    s.player(p).counter(&CounterKind::rad())
}

fn with_counters(s: &GameState, p: PlayerId, kind: CounterKind, n: u32) -> GameState {
    let mut s = s.clone();
    s.player_mut(p).set_counter(kind, n);
    s
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The tokens of this name `p` controls.
fn tokens(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.card.is_token && o.card.name.starts_with(name)
        })
        .collect()
}

/// A {0} instant dealing `n` damage to any target.
fn zap(n: i32) -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-zap"), "Zap", "{0}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(n, 0))
}

fn cast_zap(s: &GameState, p: PlayerId, target: Target) -> GameState {
    let zap = s.find_in_hand_named(p, "Zap").unwrap();
    cast_from(s, p, zap, vec![target], Payment::default()).unwrap()
}

/// A {0} sorcery with this effect, named "Now".
fn now(effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-now"), "Now", "{0}").spell(vec![], effect)
}

/// `p` gets a `now` with this effect, casts it, and it resolves.
fn happens(s: &GameState, p: PlayerId, effect: Effect) -> GameState {
    let s = Scenario::new().card_in_hand(p, now(effect)).add_to(s);
    let card = s.find_in_hand_named(p, "Now").unwrap();
    resolve_top(&cast_from(&s, p, card, vec![], Payment::default()).unwrap())
}

fn mill(p: PlayerRef, n: i32) -> Effect {
    Effect::Mill {
        player: p,
        count: Amount::Fixed(n),
    }
}

// ----- Cards ---------------------------------------------------------------

/// Bighorner Rancher: {G} for the greatest power among your creatures; life
/// for the greatest toughness among the others.
#[test]
fn bighorner_rancher_adds_mana_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P0, &[BIGHORNER_RANCHER, HILL_GIANT, SERRA_ANGEL])
        .permanent(
            P1,
            CardDefinition::creature(OracleId::new("test-big"), "Big", "{0}", &["Giant"], 9, 9),
        )
        .build();
    let rancher = bf(&s, P0, &BIGHORNER_RANCHER);
    let mana = s
        .abilities_of(rancher)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.costs == vec![Cost::Tap]))
        .unwrap();
    let g = activate(&s, P0, rancher, mana, vec![], Payment::default()).unwrap();
    assert!(g.stack.is_empty());
    assert_eq!(g.player(P0).mana_pool.get(ManaType::Green), 4);
    let life = |s: &GameState| {
        let s = use_ability(s, P0, &BIGHORNER_RANCHER, "Sacrifice this", vec![]).unwrap();
        settle(&s).player(P0).life
    };
    assert_eq!(life(&s), 24);
    let alone = Scenario::new()
        .battlefield(P0, &[BIGHORNER_RANCHER])
        .build();
    assert_eq!(life(&alone), 20);
}

/// Cathedral Acolyte: your creatures with any counter have ward {1}; a
/// counter only for a creature that entered this turn.
#[test]
fn cathedral_acolyte_wards_creatures_with_counters() {
    let stun = CounterKind::Named("stun".into());
    let s = Scenario::new()
        .battlefield(P0, &[CATHEDRAL_ACOLYTE, GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, stun, 1)
        .active_player(P1)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let warded = |s: &GameState, c: &OracleId| {
        s.abilities_of(bf(s, P0, c))
            .iter()
            .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref().unwrap_or("").contains("Ward")))
    };
    assert!(warded(&s, &GRIZZLY_BEARS));
    assert!(!warded(&s, &HILL_GIANT));
    assert!(!warded(&s, &CATHEDRAL_ACOLYTE));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let shot = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert_eq!(shot.stack.len(), 2);
    let done = settle(&shot);
    let done = if done.pending.is_some() {
        settle(&pay(&done, P1, None))
    } else {
        done
    };
    assert!(done.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // The counter.
    let s = Scenario::new()
        .battlefield(P0, &[CATHEDRAL_ACOLYTE, HILL_GIANT])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let go = |c: &OracleId| {
        let t = vec![Target::Object(bf(&s, P0, c))];
        use_ability(&s, P0, &CATHEDRAL_ACOLYTE, "entered this turn", t)
    };
    assert!(go(&HILL_GIANT).is_err());
    let s = settle(&go(&GRIZZLY_BEARS).unwrap());
    assert_eq!(plus_ones(&s, bf(&s, P0, &GRIZZLY_BEARS)), 1);
    assert!(warded(&s, &GRIZZLY_BEARS));
}

/// Glowing One: four rad counters for the player it hits; 1 life for each
/// nonland card any player mills.
#[test]
fn glowing_one_irradiates_and_feeds_on_milled_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[GLOWING_ONE])
        .library(P0, &[SHOCK, FOREST])
        .library(P1, &[GRIZZLY_BEARS, SHOCK])
        .build();
    let hit = settle(&hit_unblocked(&s, bf(&s, P0, &GLOWING_ONE)));
    assert_eq!((rad(&hit, P0), rad(&hit, P1)), (0, 4));
    let s = happens(&s, P0, mill(PlayerRef::EachPlayer, 2));
    assert_eq!(s.stack.len(), 3);
    assert_eq!(settle(&s).player(P0).life, 23);
}

/// Gunner Conscript: +1/+1 for each Aura and Equipment; a Junk for having
/// been enchanted, another for equipped.
#[test]
fn gunner_conscript_leaves_junk_for_what_it_wore() {
    let setup = |aura: bool, equipment: bool| {
        let mut s = Scenario::new()
            .battlefield(P0, &[GUNNER_CONSCRIPT])
            .card_in_hand(P0, zap(9));
        if aura {
            s = s.attached(P1, &WELL_RESTED, P0, &GUNNER_CONSCRIPT);
        }
        if equipment {
            s = s.attached(P0, &POWER_FIST, P0, &GUNNER_CONSCRIPT);
        }
        s.build()
    };
    for (aura, equipment, junk) in [
        (false, false, 0),
        (true, false, 1),
        (false, true, 1),
        (true, true, 2),
    ] {
        let s = setup(aura, equipment);
        let gunner = bf(&s, P0, &GUNNER_CONSCRIPT);
        assert_eq!(pt(&s, gunner), (2 + junk, 2 + junk));
        let s = settle(&cast_zap(&s, P0, Target::Object(gunner)));
        assert_eq!(tokens(&s, P0, "Junk").len(), junk as usize);
    }
}

/// Harold and Bob: back as an Aura on a Forest you control, with nothing of
/// their own left; three mana of one color and two rad counters.
#[test]
fn harold_and_bob_return_as_an_aura_on_your_forest() {
    let s = Scenario::new()
        .battlefield(P0, &[HAROLD_AND_BOB_FIRST_NUMENS, FOREST])
        .card_in_hand(P0, zap(3))
        .build();
    let harold = Target::Object(bf(&s, P0, &HAROLD_AND_BOB_FIRST_NUMENS));
    let s = settle(&cast_zap(&s, P0, harold));
    let aura = bf(&s, P0, &HAROLD_AND_BOB_FIRST_NUMENS);
    let forest = bf(&s, P0, &FOREST);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(forest));
    let c = s.characteristics(aura).unwrap();
    assert_eq!(c.types, vec![CardType::Enchantment]);
    assert_eq!(c.subtypes, vec!["Aura".to_string()]);
    assert!(c.is_legendary());
    assert!(!s.has_keyword(aura, Keyword::Reach) && !s.has_keyword(aura, Keyword::Vigilance));
    // The land's own mana ability is its first.
    let s = activate_for_mana(&s, P0, forest, 1, Payment::default(), ManaType::Blue).unwrap();
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 3);
    assert_eq!(rad(&s, P0), 2);
    // The Aura dying isn't a creature dying.
    let s = settle(&happens(
        &s,
        P0,
        Effect::Destroy(Objects::Matching(ObjectFilter::permanent().subtype("Aura"))),
    ));
    assert!(
        s.find_in_graveyard(P0, &HAROLD_AND_BOB_FIRST_NUMENS)
            .is_some()
    );
}

/// Harold and Bob with no Forest of yours stays in the graveyard.
#[test]
fn harold_and_bob_without_a_forest_stay_dead() {
    let s = Scenario::new()
        .battlefield(P0, &[HAROLD_AND_BOB_FIRST_NUMENS])
        .battlefield(P1, &[FOREST])
        .card_in_hand(P0, zap(3))
        .build();
    let harold = Target::Object(bf(&s, P0, &HAROLD_AND_BOB_FIRST_NUMENS));
    let s = settle(&cast_zap(&s, P0, harold));
    assert!(
        s.find_in_graveyard(P0, &HAROLD_AND_BOB_FIRST_NUMENS)
            .is_some()
    );
}

/// Lily Bowen: enters with two counters; doubled at power 16 or less, else
/// all but one removed for as much life.
#[test]
fn lily_bowen_raging_grandma_doubles_or_settles_down() {
    let (s, lily) = cast_creature(&LILY_BOWEN_RAGING_GRANDMA, "{3}{G}");
    assert_eq!(pt(&s, lily), (2, 2));
    let upkeep = |n: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[LILY_BOWEN_RAGING_GRANDMA])
            .counters(
                P0,
                &LILY_BOWEN_RAGING_GRANDMA,
                CounterKind::PlusOnePlusOne,
                n,
            );
        let s = settle(&at_upkeep_of(s, P0));
        let lily = bf(&s, P0, &LILY_BOWEN_RAGING_GRANDMA);
        (plus_ones(&s, lily), s.player(P0).life)
    };
    assert_eq!(upkeep(3), (6, 20));
    assert_eq!(upkeep(16), (32, 20));
    assert_eq!(upkeep(17), (1, 36));
}

/// Power Fist: trample, and that many +1/+1 counters for combat damage to a
/// player.
#[test]
fn power_fist_grows_the_creature_by_its_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &POWER_FIST, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bears, Keyword::Trample));
    let s = settle(&hit_unblocked(&s, bears));
    assert_eq!(plus_ones(&s, bears), 2);
}

/// Rampaging Yao Guai: X counters, and any number of artifacts and
/// enchantments with total mana value X or less destroyed.
#[test]
fn rampaging_yao_guai_destroys_up_to_a_total_mana_value() {
    let s = Scenario::new()
        .hand(P0, &[RAMPAGING_YAO_GUAI])
        .battlefield(
            P1,
            &[
                SOL_RING,
                MILLSTONE,
                ORNITHOPTER,
                WILD_WASTELAND,
                GRIZZLY_BEARS,
            ],
        )
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = cast_x(&s, P0, &RAMPAGING_YAO_GUAI, vec![], 3, Payment::from_pool());
    let s = resolve_top(&s);
    let yao = bf(&s, P0, &RAMPAGING_YAO_GUAI);
    assert_eq!(pt(&s, yao), (5, 5));
    let at = |c: &OracleId| Target::Object(bf(&s, P1, c));
    let answer = |targets: Vec<Target>| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets,
            },
            &ApplyFlags::NONE,
        )
    };
    // 1 + 2 + 0 is 3; 1 + 3 is 4.
    assert!(answer(vec![at(&SOL_RING), at(&WILD_WASTELAND)]).is_err());
    assert!(answer(vec![at(&GRIZZLY_BEARS)]).is_err());
    let g = settle(&answer(vec![at(&SOL_RING), at(&MILLSTONE), at(&ORNITHOPTER)]).unwrap());
    for gone in [&SOL_RING, &MILLSTONE, &ORNITHOPTER] {
        assert!(g.find_on_battlefield(P1, gone).is_none());
    }
    let g = settle(&answer(vec![at(&WILD_WASTELAND)]).unwrap());
    assert!(g.find_on_battlefield(P1, &WILD_WASTELAND).is_none());
    assert!(answer(vec![]).is_ok(), "any number");
}

/// Strong Back: +2/+2 for each Aura and Equipment (itself too); Auras and
/// equip abilities of yours aimed at the creature cost {3} less.
#[test]
fn strong_back_makes_it_cheap_to_load_the_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, POWER_FIST])
        .attached(P0, &STRONG_BACK, P0, &GRIZZLY_BEARS)
        .hand(P0, &[WELL_RESTED, STRONG_BACK])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert_eq!(pt(&s, bears), (4, 4));
    let aura = |c: &OracleId, on: ObjectId| {
        try_cast(&s, P0, c, vec![Target::Object(on)], Payment::from_pool())
    };
    assert!(aura(&WELL_RESTED, giant).is_err());
    assert_eq!(
        pt(&settle(&aura(&WELL_RESTED, bears).unwrap()), bears),
        (6, 6)
    );
    assert!(
        aura(&STRONG_BACK, bears).is_ok(),
        "a second one is reduced by the first"
    );
    let fist = bf(&s, P0, &POWER_FIST);
    let i = ability_index(&s, fist, "Equip");
    let equip = |on: ObjectId| {
        activate(
            &s,
            P0,
            fist,
            i,
            vec![Target::Object(on)],
            Payment::default(),
        )
    };
    assert!(equip(giant).is_err());
    let s = settle(&equip(bears).unwrap());
    assert_eq!(s.player(P0).mana_pool.total(), 1, "equip {{2}} for nothing");
    assert_eq!(pt(&s, bears), (6, 6));
}

/// Strong Back: the opponent's Auras aren't cheaper, nor is Strong Back's
/// own cost.
#[test]
fn strong_back_reduces_only_your_costs() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &STRONG_BACK, P0, &GRIZZLY_BEARS)
        .hand(P1, &[WELL_RESTED])
        .mana(P1, ManaType::Green, 1)
        .build();
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    assert!(try_cast(&s, P1, &WELL_RESTED, vec![bears], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[STRONG_BACK])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    assert!(try_cast(&s, P0, &STRONG_BACK, vec![bears], Payment::from_pool()).is_err());
}

/// Strong, the Brutish Thespian: damage (once for several sources at a time)
/// gives you three rad counters and Strong three +1/+1 counters; killed by
/// it, still the rad counters.
#[test]
fn strong_the_brutish_thespian_is_enraged() {
    let s = Scenario::new()
        .battlefield(P0, &[STRONG_THE_BRUTISH_THESPIAN])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .card_in_hand(P0, zap(7))
        .build();
    let strong = bf(&s, P0, &STRONG_THE_BRUTISH_THESPIAN);
    let killed = settle(&cast_zap(&s, P0, Target::Object(strong)));
    assert!(
        killed
            .find_on_battlefield(P0, &STRONG_THE_BRUTISH_THESPIAN)
            .is_none()
    );
    assert_eq!(rad(&killed, P0), 3);
    let s = attack(&to_declare_attackers(&s), P0, &[strong], P1);
    let (giant, bears) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let blocks = [(giant, strong), (bears, strong)];
    let s = try_declare_blocks(&to_declare_blockers(&s), P1, &blocks).unwrap();
    let s = settle(&advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    }));
    assert_eq!((rad(&s, P0), plus_ones(&s, strong)), (3, 3));
}

/// Strong, the Brutish Thespian: you gain life from radiation instead of
/// losing it; the opponent still loses it.
#[test]
fn strong_the_brutish_thespian_thrives_on_radiation() {
    let radiated = |p: PlayerId| {
        let s = Scenario::new()
            .turn(3)
            .active_player(p)
            .step(Step::Draw)
            .battlefield(P0, &[STRONG_THE_BRUTISH_THESPIAN])
            .library(p, &[SHOCK, FOREST, GRIZZLY_BEARS])
            .build();
        let s = with_counters(&s, p, CounterKind::rad(), 3);
        let s = settle(&advance_until(&s, |s| s.turn.step == Step::PrecombatMain));
        assert_eq!(s.player(p).graveyard.len(), 3);
        (s.player(p).life, rad(&s, p))
    };
    assert_eq!(radiated(P0), (22, 1));
    assert_eq!(radiated(P1), (18, 1));
}

/// Super Mutant Scavenger: up to one Aura or Equipment card of yours as it
/// enters and again as it dies.
#[test]
fn super_mutant_scavenger_returns_auras_and_equipment() {
    let s = Scenario::new()
        .hand(P0, &[SUPER_MUTANT_SCAVENGER])
        .card_in_hand(P0, zap(5))
        .graveyard(P0, &[HOLY_STRENGTH, BONESPLITTER, SOL_RING])
        .graveyard(P1, &[LEONIN_SCIMITAR])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &SUPER_MUTANT_SCAVENGER,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let refused = |c: ObjectId| {
        let answer = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(c)],
        };
        apply(&s, answer, &ApplyFlags::NONE).is_err()
    };
    assert!(refused(s.find_in_graveyard(P0, &SOL_RING).unwrap()));
    assert!(refused(s.find_in_graveyard(P1, &LEONIN_SCIMITAR).unwrap()));
    let none = settle(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert_eq!(none.player(P0).graveyard.len(), 3);
    let aura = Target::Object(s.find_in_graveyard(P0, &HOLY_STRENGTH).unwrap());
    let s = settle(&choose_targets(&s, P0, vec![aura]));
    assert!(s.find_in_hand(P0, &HOLY_STRENGTH).is_some());
    let mutant = Target::Object(bf(&s, P0, &SUPER_MUTANT_SCAVENGER));
    let s = resolve_top(&cast_zap(&s, P0, mutant));
    let sword = Target::Object(s.find_in_graveyard(P0, &BONESPLITTER).unwrap());
    let s = settle(&choose_targets(&s, P0, vec![sword]));
    assert!(s.find_in_hand(P0, &BONESPLITTER).is_some());
}

/// Tato Farmer: landfall may give two rad counters; a land card milled this
/// turn, from any graveyard, comes to you tapped, and no other land card.
#[test]
fn tato_farmer_plants_milled_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[TATO_FARMER])
        .hand(P0, &[FOREST])
        .graveyard(P0, &[STRIP_MINE])
        .graveyard_this_turn(P0, &[MISHRAS_FACTORY])
        .library(P1, &[MOUNTAIN, SHOCK])
        .build();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    assert_eq!(rad(&option(&s, P0, 0), P0), 0);
    let s = option(&s, P0, 1);
    assert_eq!(rad(&s, P0), 2);
    let s = happens(&s, P0, mill(PlayerRef::EachOpponent, 2));
    let plant = |p: PlayerId, c: &OracleId| {
        let t = Target::Object(s.find_in_graveyard(p, c).unwrap());
        use_ability(&s, P0, &TATO_FARMER, "milled this turn", vec![t])
    };
    assert!(plant(P0, &STRIP_MINE).is_err());
    assert!(
        plant(P0, &MISHRAS_FACTORY).is_err(),
        "put there, not milled"
    );
    assert!(plant(P1, &SHOCK).is_err());
    let s = resolve_top(&plant(P1, &MOUNTAIN).unwrap());
    let land = bf(&s, P0, &MOUNTAIN);
    assert!(s.object(land).unwrap().tapped);
    assert_eq!(s.stack.len(), 1, "landfall");
}

/// Watchful Radstag: evolving makes a token copy, without its counters; a
/// +1/+1 counter from elsewhere doesn't, nor does a smaller creature.
#[test]
fn watchful_radstag_multiplies_as_it_evolves() {
    let setup = |card: &OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[WATCHFUL_RADSTAG])
            .hand(P0, std::slice::from_ref(card))
            .card_in_hand(P0, zap(3))
            .mana(P0, ManaType::Colorless, 3)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .build();
        resolve_top(&cast(&s, P0, card, vec![], Payment::from_pool()))
    };
    assert!(setup(&GRIZZLY_BEARS).stack.is_empty());
    let s = setup(&HILL_GIANT);
    let stag = bf(&s, P0, &WATCHFUL_RADSTAG);
    let evolved = resolve_top(&s);
    assert_eq!(plus_ones(&evolved, stag), 1);
    let g = resolve_top(&evolved);
    let copies = tokens(&g, P0, "Watchful Radstag");
    assert_eq!(copies.len(), 1);
    assert_eq!(pt(&g, copies[0]), (2, 2));
    // Gone before the copy: as it last was.
    let gone = settle(&cast_zap(&evolved, P0, Target::Object(stag)));
    assert_eq!(tokens(&gone, P0, "Watchful Radstag").len(), 1);
    // Gone before evolve resolves: no counter, no copy.
    let gone = settle(&cast_zap(&s, P0, Target::Object(stag)));
    assert!(tokens(&gone, P0, "Watchful Radstag").is_empty());
    // Another way of getting a counter.
    let s = Scenario::new().battlefield(P0, &[WATCHFUL_RADSTAG]).build();
    let s = happens(
        &s,
        P0,
        Effect::PutCounters {
            on: Objects::Matching(ObjectFilter::creature()),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        },
    );
    assert!(s.stack.is_empty());
}

/// Well Rested: untapping the creature the first time each turn gives it two
/// counters, 2 life and a card; from the untap step, the ability goes on
/// the stack in the upkeep.
#[test]
fn well_rested_rewards_the_first_untap_each_turn() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .attached(P0, &WELL_RESTED, P0, &GRIZZLY_BEARS);
    let s = at_upkeep_of(s, P0);
    assert_eq!(s.stack.len(), 1);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let hand = s.player(P0).hand.len();
    let s = settle(&s);
    assert_eq!(plus_ones(&s, bears), 2);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    let all = || Objects::Matching(ObjectFilter::creature());
    let s = happens(&s, P0, Effect::Tap(all()));
    let s = happens(&s, P0, Effect::Untap(all()));
    assert!(s.stack.is_empty());
    assert!(!s.object(bears).unwrap().tapped);
}

/// P0's Bears with Animal Friend, a Bonesplitter and an opponent's Holy
/// Strength, attacking: the trigger is on the stack.
fn animal_friend_attacks() -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &ANIMAL_FRIEND, P0, &GRIZZLY_BEARS)
        .attached(P0, &BONESPLITTER, P0, &GRIZZLY_BEARS)
        .attached(P1, &HOLY_STRENGTH, P0, &GRIZZLY_BEARS)
        .card_in_hand(P0, zap(9))
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    attack(&s, P0, &[bears], P1)
}

/// Animal Friend: a Squirrel with a +1/+1 counter for each other Aura and
/// Equipment on the creature.
#[test]
fn animal_friend_brings_a_squirrel_for_the_other_attachments() {
    let s = resolve_top(&animal_friend_attacks());
    let squirrel = tokens(&s, P0, "Squirrel");
    assert_eq!(squirrel.len(), 1);
    assert_eq!(plus_ones(&s, squirrel[0]), 2);
    assert_eq!(pt(&s, squirrel[0]), (3, 3));
}

/// Animal Friend, rule 608.2h: with the creature gone, what was last
/// attached to it, Animal Friend itself aside.
#[test]
fn animal_friend_counts_what_was_last_attached() {
    let s = animal_friend_attacks();
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let s = settle(&cast_zap(&s, P0, bears));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let squirrel = tokens(&s, P0, "Squirrel");
    assert_eq!(squirrel.len(), 1);
    assert_eq!(plus_ones(&s, squirrel[0]), 2);
}

/// Break Down: destroys an artifact or enchantment and makes a Junk token,
/// or neither once its target is gone.
#[test]
fn break_down_turns_a_permanent_into_junk() {
    let s = Scenario::new()
        .hand(P0, &[BREAK_DOWN])
        .card_in_hand(
            P0,
            now(Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            ))),
        )
        .battlefield(P1, &[SOL_RING, WILD_WASTELAND, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let at = |c: &OracleId| {
        let t = Target::Object(bf(&s, P1, c));
        try_cast(&s, P0, &BREAK_DOWN, vec![t], Payment::from_pool())
    };
    assert!(at(&GRIZZLY_BEARS).is_err());
    let g = settle(&at(&WILD_WASTELAND).unwrap());
    assert!(g.find_on_battlefield(P1, &WILD_WASTELAND).is_none());
    assert_eq!(tokens(&g, P0, "Junk").len(), 1);
    let g = at(&SOL_RING).unwrap();
    let card = g.find_in_hand_named(P0, "Now").unwrap();
    let g = settle(&cast_from(&g, P0, card, vec![], Payment::default()).unwrap());
    assert!(tokens(&g, P0, "Junk").is_empty());
}

/// Lumbering Megasloth: {1} less for each counter on players and permanents,
/// of any kind and anyone's; never less than {G}{G}. It enters tapped.
#[test]
fn lumbering_megasloth_costs_less_for_every_counter() {
    let start = |on_giant: u32, poison: u32, mana: u32| {
        let mut s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
            .counters(P1, &HILL_GIANT, CounterKind::shield(), on_giant)
            .hand(P0, &[LUMBERING_MEGASLOTH])
            .mana(P0, ManaType::Green, mana)
            .build();
        s.player_mut(P0).set_counter(CounterKind::rad(), 3);
        s.player_mut(P0).set_counter(CounterKind::energy(), 1);
        s.player_mut(P1).set_counter(CounterKind::poison(), poison);
        let card = s.player(P0).hand[0];
        cast_from(&s, P0, card, vec![], Payment::from_pool())
    };
    assert!(start(1, 1, 3).is_err(), "eight counters");
    let s = start(1, 1, 4).unwrap();
    let spell = s.stack[0].source_object();
    assert_eq!(s.characteristics(spell).unwrap().mana_value(), 12);
    let s = resolve_top(&s);
    let sloth = bf(&s, P0, &LUMBERING_MEGASLOTH);
    assert!(s.object(sloth).unwrap().tapped);
    assert!(start(9, 9, 1).is_err());
    assert!(start(9, 9, 2).is_ok());
}

/// Animal Friend: two on one creature each count the other; one that's gone
/// by then counts for nothing, and neither does the other Aura gone.
#[test]
fn animal_friend_counts_another_animal_friend() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &ANIMAL_FRIEND, P0, &GRIZZLY_BEARS)
        .attached(P0, &ANIMAL_FRIEND, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bears], P1);
    assert_eq!(s.stack.len(), 2);
    let sizes = |s: &GameState| -> Vec<u32> {
        let s = settle(s);
        tokens(&s, P0, "Squirrel")
            .into_iter()
            .map(|t| plus_ones(&s, t))
            .collect()
    };
    assert_eq!(sizes(&s), vec![1, 1]);
    let auras = Objects::Matching(ObjectFilter::permanent().subtype("Aura"));
    let s = happens(&s, P0, Effect::Destroy(auras));
    assert_eq!(sizes(&s), vec![0, 0]);
}

/// Bighorner Rancher: its own power may be the greatest; with none above 0,
/// no mana and no life.
#[test]
fn bighorner_rancher_with_nothing_positive() {
    let tap = |s: &GameState| {
        let rancher = bf(s, P0, &BIGHORNER_RANCHER);
        let mana = s
            .abilities_of(rancher)
            .iter()
            .position(|a| matches!(a, Ability::Activated(a) if a.costs == vec![Cost::Tap]))
            .unwrap();
        let s = activate(s, P0, rancher, mana, vec![], Payment::default()).unwrap();
        s.player(P0).mana_pool.get(ManaType::Green)
    };
    let s = Scenario::new()
        .battlefield(P0, &[BIGHORNER_RANCHER])
        .build();
    assert_eq!(tap(&s), 2);
    let all = || Objects::Matching(ObjectFilter::creature());
    let weak = happens(
        &s,
        P0,
        Effect::Pump {
            what: all(),
            power: Amount::Fixed(-4),
            toughness: Amount::Fixed(0),
        },
    );
    assert_eq!(tap(&weak), 0);
}

/// Ruling: once a creature's ward has triggered, Cathedral Acolyte leaving
/// doesn't stop it.
#[test]
fn cathedral_acolytes_ward_outlasts_it() {
    let s = Scenario::new()
        .battlefield(P0, &[CATHEDRAL_ACOLYTE, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .active_player(P1)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 2)
        .build();
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let red = Payment {
        pool: Some(vec![0]),
        ..Payment::default()
    };
    let s = cast(&s, P1, &SHOCK, vec![bears], red);
    assert_eq!(s.stack.len(), 2);
    let acolyte = Objects::Matching(ObjectFilter::creature().subtype("Cleric"));
    let s = happens(&s, P1, Effect::Destroy(acolyte));
    assert!(s.find_on_battlefield(P0, &CATHEDRAL_ACOLYTE).is_none());
    let s = resolve_top(&s);
    assert!(s.pending.is_some(), "{:?}", s.pending);
    let countered = settle(&pay(&s, P1, None));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(countered.object(bears).unwrap().damage, 0);
    let paid = settle(&pay(&s, P1, Some(Payment::from_pool())));
    assert_eq!(paid.object(bears).unwrap().damage, 2);
}

/// Glowing One: radiation's milled cards count too, one trigger for each
/// nonland card.
#[test]
fn glowing_one_feeds_on_radiation() {
    let s = Scenario::new()
        .turn(3)
        .active_player(P1)
        .step(Step::Draw)
        .battlefield(P0, &[GLOWING_ONE])
        .library(P1, &[SHOCK, FOREST, GRIZZLY_BEARS, SHOCK, SHOCK])
        .build();
    let s = with_counters(&s, P1, CounterKind::rad(), 4);
    let s = settle(&advance_until(&s, |s| s.turn.step == Step::PrecombatMain));
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 17));
    assert_eq!(rad(&s, P1), 1);
}

/// Ruling: Harold and Bob come back to whoever controlled them, whoever
/// owns the card, on the Forest of theirs they choose.
#[test]
fn harold_and_bob_return_under_their_last_controller() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[HAROLD_AND_BOB_FIRST_NUMENS, FOREST])
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P1, &[HARMLESS_OFFERING])
        .card_in_hand(P1, zap(3))
        .mana(P1, ManaType::Red, 3)
        .build();
    let harold = bf(&s, P1, &HAROLD_AND_BOB_FIRST_NUMENS);
    let s = give_away(&s, P1, harold);
    let theirs = bf(&s, P1, &FOREST);
    let mine: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| *id != harold)
        .collect();
    let s = settle(&cast_zap(&s, P1, Target::Object(harold)));
    assert!(s.pending.is_some(), "which Forest");
    let wrong = GameAction::ChooseObjects {
        player: P0,
        objects: vec![theirs],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    let s = settle(&choose(&s, P0, vec![mine[1]]));
    let aura = bf(&s, P0, &HAROLD_AND_BOB_FIRST_NUMENS);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(mine[1]));
    assert_eq!(s.object(aura).unwrap().owner, P1);
}

/// Ruling: a token copy of Harold and Bob doesn't come back, and neither
/// does the card if it wasn't a creature when it died.
#[test]
fn harold_and_bob_return_only_as_a_card_that_was_a_creature() {
    let token = Effect::CreateTokenCopies {
        attached_to: None,
        tapped: false,
        of: Objects::Matching(ObjectFilter::creature().subtype("Treefolk")),
        count: Amount::Fixed(1),
        extra: vec![],
        extra_subtypes: vec![],
        player: None,
        except: Default::default(),
    };
    let s = Scenario::new()
        .battlefield(P0, &[HAROLD_AND_BOB_FIRST_NUMENS, FOREST])
        .card_in_hand(P0, zap(3))
        .build();
    let card = bf(&s, P0, &HAROLD_AND_BOB_FIRST_NUMENS);
    let s = happens(&s, P0, token);
    let copy = tokens(&s, P0, "Harold and Bob")[0];
    // The legend rule keeps the token; the card returns as an Aura.
    let s = settle(&choose(&s, P0, vec![copy]));
    let aura = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| *id != copy && s.object(*id).unwrap().attached_to.is_some());
    assert!(aura.is_some_and(|a| a != card));
    // The legend rule again, and this time it wasn't a creature.
    let s = settle(&choose(&s, P0, vec![copy]));
    assert!(
        s.find_in_graveyard(P0, &HAROLD_AND_BOB_FIRST_NUMENS)
            .is_some()
    );
    let s = settle(&cast_zap(&s, P0, Target::Object(copy)));
    let left = s.permanents_controlled_by(P0);
    assert!(!left.contains(&copy));
    assert!(tokens(&s, P0, "Harold and Bob").is_empty());
    // Not a creature as it died.
    let s = Scenario::new()
        .battlefield(P0, &[HAROLD_AND_BOB_FIRST_NUMENS, FOREST])
        .build();
    let harold = bf(&s, P0, &HAROLD_AND_BOB_FIRST_NUMENS);
    let artifact = CharacteristicChanges {
        set_types: Some(vec![CardType::Artifact]),
        ..Default::default()
    };
    let s = happens(
        &s,
        P0,
        Effect::until_end_of_turn(
            Objects::Matching(ObjectFilter::creature()),
            ContinuousEffectKind::Characteristics(artifact),
        ),
    );
    assert!(!s.characteristics(harold).unwrap().is_creature());
    let artifacts = ObjectFilter::permanent().with_type(CardType::Artifact);
    let s = settle(&happens(
        &s,
        P0,
        Effect::Destroy(Objects::Matching(artifacts)),
    ));
    assert!(
        s.find_in_graveyard(P0, &HAROLD_AND_BOB_FIRST_NUMENS)
            .is_some()
    );
}

/// Lily Bowen gone before the upkeep ability resolves: no counters are
/// removed, so no life.
#[test]
fn lily_bowen_raging_grandma_gone_gives_no_life() {
    let s = Scenario::new()
        .battlefield(P0, &[LILY_BOWEN_RAGING_GRANDMA])
        .counters(
            P0,
            &LILY_BOWEN_RAGING_GRANDMA,
            CounterKind::PlusOnePlusOne,
            20,
        );
    let s = at_upkeep_of(s, P0);
    assert_eq!(s.stack.len(), 1);
    let all = Objects::Matching(ObjectFilter::creature());
    let s = settle(&happens(&s, P0, Effect::Destroy(all)));
    assert_eq!(s.player(P0).life, 20);
}

/// Rampaging Yao Guai put onto the battlefield without being cast: X is 0
/// (rule 107.3m), so only what has mana value 0, tokens among them.
#[test]
fn rampaging_yao_guai_without_x_destroys_only_zeros() {
    let s = Scenario::new()
        .graveyard(P0, &[RAMPAGING_YAO_GUAI])
        .battlefield(P1, &[SOL_RING, ORNITHOPTER])
        .build();
    let cards = Objects::Matching(ObjectFilter::card_in_graveyard().subtype("Bear"));
    let s = happens(&s, P0, Effect::put_onto_battlefield(cards));
    let yao = bf(&s, P0, &RAMPAGING_YAO_GUAI);
    assert_eq!(pt(&s, yao), (2, 2));
    let at = |c: &OracleId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bf(&s, P1, c))],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(at(&SOL_RING).is_err());
    let s = settle(&at(&ORNITHOPTER).unwrap());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
}

/// Rulings: Watchful Radstag with two 3/3s entering together evolves once
/// (the second time neither stat is greater); two counters from one evolve
/// are one copy; the copy can evolve too.
#[test]
fn watchful_radstag_evolves_once_for_two_equal_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[WATCHFUL_RADSTAG])
        .graveyard(P0, &[HILL_GIANT, HILL_GIANT, SERRA_ANGEL])
        .build();
    let stag = bf(&s, P0, &WATCHFUL_RADSTAG);
    let enter = |s: &GameState, kind: &str| {
        let cards = Objects::Matching(ObjectFilter::card_in_graveyard().subtype(kind));
        happens(s, P0, Effect::put_onto_battlefield(cards))
    };
    let s = enter(&s, "Giant");
    assert_eq!(s.stack.len(), 2);
    let s = settle(&s);
    assert_eq!(plus_ones(&s, stag), 1);
    assert_eq!(tokens(&s, P0, "Watchful Radstag").len(), 1);
    // The 4/4: the original (3/3) and the copy (2/2) both evolve, and each
    // new copy enters with nothing greater than what's there.
    let s = settle(&enter(&s, "Angel"));
    assert_eq!(plus_ones(&s, stag), 2);
    assert_eq!(tokens(&s, P0, "Watchful Radstag").len(), 3);
}

/// Well Rested: two on one creature trigger separately, each once.
#[test]
fn well_rested_twice_is_rewarded_twice() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .attached(P0, &WELL_RESTED, P0, &GRIZZLY_BEARS)
        .attached(P1, &WELL_RESTED, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let all = || Objects::Matching(ObjectFilter::creature());
    let s = settle(&happens(&s, P0, Effect::Untap(all())));
    assert_eq!(plus_ones(&s, bears), 4);
    // Whoever controls the Aura, the creature's controller gains and draws.
    assert_eq!((s.player(P0).life, s.player(P1).life), (24, 20));
}

/// Well Rested, rule 603.2h: a new one on the creature is a new ability,
/// which hasn't triggered this turn; the one that has still doesn't,
/// whatever else the creature lost since.
#[test]
fn well_rested_replaced_triggers_again() {
    let all = || Objects::Matching(ObjectFilter::creature());
    let cycle = |s: &GameState| {
        let s = happens(s, P0, Effect::Tap(all()));
        settle(&happens(&s, P0, Effect::Untap(all())))
    };
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &WELL_RESTED, P0, &GRIZZLY_BEARS)
        .hand(P0, &[WELL_RESTED])
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P0, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cycle(&s);
    assert_eq!(plus_ones(&s, bears), 2);
    let auras = Objects::Matching(ObjectFilter::permanent().subtype("Aura"));
    let s = happens(&s, P0, Effect::Destroy(auras));
    let on = vec![Target::Object(bears)];
    let s = settle(&cast(&s, P0, &WELL_RESTED, on, Payment::from_pool()));
    assert_eq!(plus_ones(&cycle(&s), bears), 4, "a new ability");
}

/// Well Rested after another ability the creature had is gone: still only
/// once each turn.
#[test]
fn well_rested_stays_spent_when_the_creature_loses_something_else() {
    let all = || Objects::Matching(ObjectFilter::creature());
    let cycle = |s: &GameState| {
        let s = happens(s, P0, Effect::Tap(all()));
        settle(&happens(&s, P0, Effect::Untap(all())))
    };
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &POWER_FIST, P0, &GRIZZLY_BEARS)
        .attached(P0, &WELL_RESTED, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cycle(&s);
    assert_eq!(plus_ones(&s, bears), 2);
    let fist = Objects::Matching(ObjectFilter::permanent().subtype("Equipment"));
    let s = happens(&s, P0, Effect::Destroy(fist));
    assert_eq!(plus_ones(&cycle(&s), bears), 2);
}
